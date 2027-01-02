pub(crate) const SCENE_SUBTITLE_PENDING_WARNING: &str =
    "Video imported; archive or subtitle processing needs attention. Sources are preserved.";

#[expect(
    clippy::too_many_arguments,
    reason = "completed import orchestration carries durable evidence and retry context explicitly"
)]
async fn run_import(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    manual_title_id: Option<&str>,
    started_at: chrono::DateTime<Utc>,
    archive_password: Option<&str>,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
    resolved_title_authorization: Option<&User>,
) -> AppResult<ImportResult> {
    // The download's workspace is not removed while this pass reads it.
    let workspace_reader =
        crate::import::archive_extraction::read_download_workspace(app, completed)?;
    let mut preparation_permit = Some(match preparation_permit {
        Some(permit) => permit,
        None => {
            app.runtime
                .imports
                .execution_coordinator
                .acquire_preparation()
                .await
        }
    });
    let target = match Box::pin(resolve_completed_import_target(
        app,
        import_id,
        completed,
        release_evidence,
        manual_title_id,
        started_at,
        archive_password,
        &mut preparation_permit,
        resolved_title_authorization,
        workspace_reader.as_ref(),
    ))
    .await?
    {
        CompletedImportTargetResolution::Ready(target) => target,
        CompletedImportTargetResolution::Finished(result) => return Ok(*result),
    };

    let mut workspace_reference = crate::archive_extractor::ArchiveWorkspaceReference::default();
    workspace_reference.track(target.extracted_dir.as_deref());
    let source_hold = target.archive_preservation_acquired
        || target.extracted_dir.is_some()
        || target.archive_processing_pending;
    if source_hold {
        app.services
            .workflow
            .imports
            .set_archive_processing_pending(import_id, true)
            .await?;
    }

    let subtitle_roots = std::iter::once(PathBuf::from(&completed.dest_dir))
        .chain(target.extracted_dir.iter().cloned())
        .collect::<Vec<_>>();
    let subtitle_videos = target
        .video_files
        .iter()
        .map(|video| (video.path().to_path_buf(), video.parse_path().into_owned()))
        .collect::<Vec<_>>();
    let subtitle_plan = sidecars::SceneSubtitlePlan::discover_for_import(
        app,
        &target.title,
        import_id,
        &subtitle_videos,
        &subtitle_roots,
        &completed
            .subtitle_paths
            .iter()
            .map(PathBuf::from)
            .collect::<Vec<_>>(),
    )
    .await;
    let mut subtitle_failed = subtitle_plan.is_err() || target.archive_processing_pending;
    let subtitle_plan = match subtitle_plan {
        Ok(plan) => plan,
        Err(AppError::Canceled(message)) => return Err(AppError::Canceled(message)),
        Err(_) => {
            tracing::warn!(
                import_id,
                "scene subtitle discovery failed; preserving sources and continuing video import"
            );
            sidecars::SceneSubtitlePlan::default()
        }
    };
    drop(preparation_permit.take());
    // From here a video may be placed from the workspace, so its subtitles
    // stay with it whatever the outcome.
    workspace_reference.mark_video_imported();
    let mut subtitle_deliveries = Vec::new();
    let (mut result, source_cleanups) =
        collect_deferred_import_source_cleanup(dispatch_completed_import_target(
            app,
            actor,
            import_id,
            completed,
            release_evidence,
            started_at,
            &target,
            &mut subtitle_deliveries,
        ))
        .await;

    // Delivery uses the original names captured before a move import. A
    // failure retains extracted subtitles for inspection and a safe retry.
    let mut delivered_sources = Vec::new();
    for (source, destination) in &subtitle_deliveries {
        match subtitle_plan
            .deliver(app, &target.title.id, source, destination)
            .await
        {
            Ok(()) => delivered_sources.push(source.as_path()),
            Err(_) => {
                subtitle_failed = true;
                tracing::warn!(
                    import_id,
                    "scene subtitle delivery failed; imported video and subtitle sources preserved"
                );
            }
        }
    }
    let mut subtitles_pending =
        subtitle_failed || subtitle_plan.has_pending_sources(delivered_sources.into_iter());
    let subtitles_outstanding = subtitles_pending;
    // A cleanup refusal that needs reconciliation ends the import so, and
    // records no hold an operator could release.
    let mut cleanup_refused = false;
    if !subtitles_pending
        && result
            .as_ref()
            .is_ok_and(|result| result.decision == ImportDecision::Imported)
    {
        match complete_deferred_import_source_cleanup(app, import_id, source_cleanups, source_hold)
            .await
        {
            Ok(()) => {}
            Err(DeferredCleanupFailure::NeedsReconciliation(error)) => {
                tracing::error!(
                    import_id,
                    error = %error,
                    "verified source cleanup was refused; sources retained for reconciliation"
                );
                subtitles_pending = true;
                cleanup_refused = true;
                result = Err(error);
            }
            // No sources are held, so nothing waits for a release: the attempt
            // ends failed with the cleanup's own error and is retried. Its
            // files are placed and cataloged, so it is recorded as the retry
            // it waits for, never as a failed import: no failed event or
            // history entry is written for a file that was imported.
            Err(DeferredCleanupFailure::Failed(error)) => {
                tracing::warn!(
                    import_id,
                    error = %error,
                    "verified source cleanup could not finish; sources retained and the import retried"
                );
                subtitles_pending = true;
                cleanup_refused = true;
                let title_id = result
                    .as_ref()
                    .ok()
                    .and_then(|imported| imported.title_id.clone());
                let failed = ImportResult {
                    decision: ImportDecision::Failed,
                    skip_reason: completed_import_error_skip_reason(&error),
                    error_message: Some(error.to_string()),
                    reason_code: error.reason().map(str::to_string),
                    source_fault: error.import_source_fault(),
                    needs_reconciliation: false,
                    disc_copy_end: None,
                    source_cleanup_failed: true,
                    release_burned: false,
                    release_refused: false,
                    title_id,
                    ..base_completed_import_result(
                        import_id,
                        completed,
                        release_evidence,
                        started_at,
                    )
                };
                app.update_import_status_and_notify(
                    import_id,
                    completed_import_status_for_result(&failed, ImportStatus::Failed),
                    scryer_codec::json::to_string(&failed).ok(),
                )
                .await?;
                result = Ok(failed);
            }
            Err(DeferredCleanupFailure::Held(error)) => {
                subtitles_pending = true;
                tracing::warn!(
                    import_id,
                    error = %error,
                    "verified source cleanup could not finish; import remains successful and sources retained"
                );
            }
        }
    }
    if source_hold
        && !subtitles_pending
        && result
            .as_ref()
            .is_ok_and(|result| result.decision == ImportDecision::Imported)
        && app
            .services
            .workflow
            .imports
            .set_archive_processing_pending(import_id, false)
            .await
            .is_err()
    {
        subtitles_pending = true;
        tracing::warn!(
            import_id,
            "could not release archive preservation hold; sources retained"
        );
    }

    if subtitles_pending {
        workspace_reference.retain();
        if source_hold && !cleanup_refused {
            let reason = if target.archive_processing_pending {
                HeldSourcesReason::ArchiveExtractionFailed
            } else if subtitles_outstanding {
                HeldSourcesReason::SubtitlesPending
            } else {
                HeldSourcesReason::SourceCleanupIncomplete
            };
            if app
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
        if let Ok(result) = &mut result
            && result.decision == ImportDecision::Imported
        {
            result.skip_reason = Some(ImportSkipReason::SceneSubtitlePending);
            result.error_message = Some(SCENE_SUBTITLE_PENDING_WARNING.into());
            // Keep the placed video successful while persisting the cleanup hold.
            if app
                .update_import_status_and_notify(
                    import_id,
                    ImportStatus::Completed,
                    scryer_codec::json::to_string(result).ok(),
                )
                .await
                .is_err()
            {
                tracing::warn!(
                    import_id,
                    "could not persist scene subtitle warning; source cleanup remains held"
                );
            }
        }
    }

    // A pass-scoped extraction goes with the pass. A download's own workspace
    // outlives it: a pack imported in part is retried by later passes of the
    // same download, which reuse the workspace instead of extracting again.
    // It goes when the download settles.
    if result
        .as_ref()
        .is_ok_and(|result| result.decision == ImportDecision::Imported)
        && !subtitles_pending
        && let Some(ref dir) = target.extracted_dir
    {
        workspace_reference.retain();
        if !crate::import::archive_extraction::is_download_workspace_path(dir) {
            crate::archive_extractor::cleanup_extracted_dir(dir).await;
        }
    }

    result
}

/// Carry out a refused import.
///
/// One place, shared by the title and series-movie-link paths (the episode path
/// does the same thing through `EpisodeImportOutcome`), because *what a refusal
/// costs the release* is a property of the decision, not of the scope. The
/// judgement itself was made in [`crate::import_decide::decide_import`]; this
/// only executes the disposition it returned.
///
/// - [`RejectionDisposition::Blocklist`] recycles the bytes, burns the release
///   for this title and reopens the scope's search, so the retry seeks a
///   different candidate instead of the same lie.
/// - [`RejectionDisposition::Skip`] records `already_present`: the release lost
///   a fair comparison and there is nothing to look for. A grab's losing file
///   also blocks the release name, so it is not fetched again.
/// - [`RejectionDisposition::Hold`] records `skipped`: nobody can decide this
///   without an operator.
///
/// `Hold` leaves the download in `ImportBlocked`. `Skip` marks the result
/// `release_refused`, which fails a torrent of Scryer's own grab so it takes
/// the rejected-torrent cleanup; any other download is left `ImportBlocked`
/// too.
async fn carry_out_import_rejection(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    context: ImportRejectionContext<'_>,
    started_at: chrono::DateTime<Utc>,
) -> AppResult<ImportResult> {
    let ImportRejectionContext {
        rejection,
        disposition,
        blocklist,
        release_title,
        source_title,
        source_video,
        dest_path,
        source_size,
        quality,
        episode_ids,
        series_movie_link_id,
        episode_artifacts,
    } = context;

    tracing::info!(
        title_id = %title.id,
        code = rejection.recycle_reason.code(),
        ?disposition,
        "{}",
        rejection.message
    );

    let (artifact_result, decision) = match disposition {
        crate::import_decide::RejectionDisposition::Blocklist => {
            crate::post_download_gate::reject_source_file_before_import(
                app,
                crate::domain_events::DomainEventActor::from(actor),
                title,
                release_title,
                source_video,
                crate::post_download_gate::BlocklistAttribution {
                    episode_ids,
                    collection_id: None,
                    series_movie_link_id,
                },
                None,
                &rejection,
            )
            .await;
            ("rejected", ImportDecision::Rejected)
        }
        crate::import_decide::RejectionDisposition::Skip => {
            if let Some(directive) = blocklist.as_ref() {
                crate::post_download_gate::blocklist_release_for_title(
                    app,
                    title,
                    release_title,
                    Some(directive.reason.clone()),
                )
                .await;
            }
            ("already_present", ImportDecision::Skipped)
        }
        crate::import_decide::RejectionDisposition::Hold => ("skipped", ImportDecision::Skipped),
    };

    persist_file_import_artifact(
        app,
        import_id,
        completed,
        title.id.as_str(),
        source_video,
        "movie",
        artifact_result,
        Some(rejection.recycle_reason.code()),
        None,
        episode_artifacts,
    )
    .await?;
    let release_burned = decision == ImportDecision::Rejected;
    let release_refused = disposition == crate::import_decide::RejectionDisposition::Skip;
    let result = ImportResult {
        import_id: import_id.to_string(),
        decision,
        skip_reason: rejection.skip_reason.clone(),
        title_id: Some(title.id.clone()),
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: source_title.map(str::to_string),
        source_path: path_to_stored_string(source_video),
        dest_path: Some(path_to_stored_string(dest_path)),
        quality,
        episode_ids: episode_ids.to_vec(),
        file_size_bytes: Some(source_size),
        link_type: None,
        error_message: Some(rejection.message),
        // Only the `Blocklist` disposition burns the release (and is the only one
        // that yields `Rejected` here); the tracked download then fails instead
        // of parking as import-blocked.
        release_burned,
        release_refused,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    app.update_import_status_and_notify(import_id, ImportStatus::Skipped, result_json)
        .await?;
    Ok(result)
}

/// The per-import facts [`carry_out_import_rejection`] needs, bundled so the two
/// call sites cannot swap two `Option<&str>` arguments.
struct ImportRejectionContext<'a> {
    rejection: crate::post_download_gate::ImportedFileRejection,
    disposition: crate::import_decide::RejectionDisposition,
    /// A block on the release name the decision earned beside a `Skip`.
    blocklist: Option<crate::import_decide::BlocklistDirective>,
    release_title: &'a str,
    source_title: Option<&'a str>,
    source_video: &'a Path,
    dest_path: &'a Path,
    source_size: i64,
    quality: Option<String>,
    episode_ids: &'a [String],
    /// Set on the series-movie-link path, so a rejection files under the link
    /// rather than only under the episode it happens to be tied to.
    series_movie_link_id: Option<&'a str>,
    episode_artifacts: &'a [scryer_domain::Episode],
}

/// A refusal that would block the release because it lost to the library,
/// re-read against the files this download already placed.
///
/// Losing to a file an earlier pass of this same download placed says nothing
/// against the release: it already imported. That refusal becomes the
/// placed-by-this-download skip, with no block on the name. Every other refusal
/// passes through unchanged, and only a refusal that carries a block reads the
/// download's placed files.
async fn refusal_against_own_placed_file(
    app: &AppUseCase,
    import_id: &str,
    completed: &CompletedDownload,
    source_video: &Path,
    scope_label: &str,
    better_library_copy: Option<&crate::import_decide::BetterLibraryCopy>,
    refusal: (
        crate::post_download_gate::ImportedFileRejection,
        crate::import_decide::RejectionDisposition,
        Option<crate::import_decide::BlocklistDirective>,
    ),
) -> AppResult<(
    crate::post_download_gate::ImportedFileRejection,
    crate::import_decide::RejectionDisposition,
    Option<crate::import_decide::BlocklistDirective>,
)> {
    let (Some(copy), Some(_)) = (better_library_copy, refusal.2.as_ref()) else {
        return Ok(refusal);
    };
    let placed_files = DownloadPlacedFiles::load(app, import_id, Some(completed)).await?;
    if !placed_files.placed_incumbent(Some(completed), source_video, &copy.file_id) {
        return Ok(refusal);
    }
    Ok((
        crate::import_decide::placed_by_this_download_rejection(scope_label, &copy.path),
        crate::import_decide::RejectionDisposition::Skip,
        None,
    ))
}

struct CompletedImportTarget {
    title: scryer_domain::Title,
    is_series: bool,
    video_files: Vec<ImportVideoFile>,
    extracted_dir: Option<PathBuf>,
    archive_processing_pending: bool,
    archive_preservation_acquired: bool,
    series_movie_link_id: Option<String>,
}

enum CompletedImportTargetResolution {
    Ready(Box<CompletedImportTarget>),
    Finished(Box<ImportResult>),
}

/// Where the archives of an import for `title` are extracted: a tracked
/// download's own workspace in the title's library root when `download` names
/// one, else a fresh workspace in the title folder. Earlier workspaces left in
/// the title folder and the library root are swept by their usual age rule.
pub(super) async fn archive_extraction_destination_for_title(
    app: &AppUseCase,
    import_id: &str,
    download: Option<&crate::import::archive_extraction::DownloadExtractionKey>,
    title: &scryer_domain::Title,
) -> AppResult<crate::archive_extractor::ArchiveExtractionDestination> {
    let title = &app.title_for_naming(title).await;
    let ImportPathSettings {
        media_root,
        folder_template,
        ..
    } = resolve_import_paths(app, title).await?;
    let title_folder = effective_title_folder_path(&media_root, title, &folder_template, None);
    ensure_import_title_folder_available(app, title, &title_folder).await?;
    Ok(match download {
        Some(download) => download
            .destination(Path::new(&media_root))
            .with_stale_cleanup_parent(title_folder)
            .with_stale_cleanup_parent(media_root),
        None => {
            crate::archive_extractor::ArchiveExtractionDestination::new(title_folder, import_id)
                .with_stale_cleanup_parent(media_root)
        }
    })
}

/// Require `ResolveImports` on the library of the title an import resolved to.
///
/// History retries of a titleless import are admitted when the actor can
/// resolve imports in *some* library; the concrete title (and so its library)
/// is only known once target resolution matches one. `None` means the import
/// runs on the system's behalf and was already authorized by its trigger.
async fn authorize_resolved_import_title(
    app: &AppUseCase,
    actor: Option<&User>,
    title: &scryer_domain::Title,
) -> AppResult<()> {
    match actor {
        Some(actor) => {
            app.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ResolveImports,
            )
            .await
        }
        None => Ok(()),
    }
}

struct TitlelessArchiveMatch {
    title: scryer_domain::Title,
    extracted_dir: PathBuf,
}

enum TitlelessArchiveRelocation {
    Ready(PathBuf),
    ReextractUnderMatchedTitle,
}

async fn relocate_titleless_archive_workspace_for_title(
    title_name: &str,
    destination: crate::archive_extractor::ArchiveExtractionDestination,
    extracted_dir: PathBuf,
) -> AppResult<TitlelessArchiveRelocation> {
    let target_parent = destination.staging_parent().to_path_buf();
    if extracted_dir.parent() == Some(target_parent.as_path()) {
        return Ok(TitlelessArchiveRelocation::Ready(extracted_dir));
    }

    Disk::process()
        .create_dir(&target_parent, crate::disk::Parents::Create)
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to create archive staging parent {}: {error}",
                target_parent.display()
            ))
        })?;

    let target = target_parent.join(
        extracted_dir
            .file_name()
            .unwrap_or_else(|| std::ffi::OsStr::new(".scryer-ax-relocated")),
    );
    // Keep the name recorded by the ownership marker and never replace an
    // existing directory. Unsupported filesystems can extract under the title.
    let disk = crate::disk::Disk::process();
    match disk.move_onto_free_name(&extracted_dir, &target).await {
        Ok(crate::disk::FreeNameMove::NotOffered) => {
            crate::archive_extractor::abandon_extracted_dir(&extracted_dir).await;
            Ok(TitlelessArchiveRelocation::ReextractUnderMatchedTitle)
        }
        Ok(crate::disk::FreeNameMove::Moved) => Ok(TitlelessArchiveRelocation::Ready(target)),
        Err(error) => {
            crate::archive_extractor::abandon_extracted_dir(&extracted_dir).await;
            use crate::disk::reason;
            // Windows extracts under the title on any refusal, as it did
            // before it had this rename.
            if cfg!(windows)
                || matches!(
                    error.reason(),
                    reason::DISK_MOVE_NEEDS_COPY | reason::DISK_DESTINATION_EXISTS
                )
            {
                return Ok(TitlelessArchiveRelocation::ReextractUnderMatchedTitle);
            }
            Err(AppError::validation_refused(crate::ImportReason::ArchiveMatchedTitleButExtractedWorkspaceCouldNotMovedWithoutCopying, format!(
                "archive matched title '{}' but extracted workspace {} could not be moved to {} without copying: {}",
                title_name,
                extracted_dir.display(),
                target.display(),
                error.words()
            )))
        }
    }
}

async fn archive_extraction_destination_for_completed_facet(
    app: &AppUseCase,
    import_id: &str,
    download: Option<&crate::import::archive_extraction::DownloadExtractionKey>,
    completed: &CompletedDownload,
) -> AppResult<
    Option<(
        crate::archive_extractor::ArchiveExtractionDestination,
        MediaFacet,
    )>,
> {
    let Some(facet) = archive_probe_facet_from_completed(completed) else {
        return Ok(None);
    };
    let Some(library) = app
        .services
        .catalog
        .libraries
        .default_for_facet(facet.clone())
        .await?
    else {
        return Ok(None);
    };
    let Some(root_path) = library
        .roots
        .iter()
        .find(|root| root.is_default)
        .or_else(|| library.roots.first())
        .map(|root| root.path.clone())
    else {
        return Ok(None);
    };

    let destination = match download {
        Some(download) => download.destination(Path::new(&root_path)),
        None => crate::archive_extractor::ArchiveExtractionDestination::new(root_path, import_id),
    };
    Ok(Some((destination, facet)))
}

fn archive_probe_facet_from_completed(completed: &CompletedDownload) -> Option<MediaFacet> {
    extract_parameter(&completed.parameters, "*scryer_facet")
        .or_else(|| completed.category.clone())
        .and_then(|hint| media_facet_from_archive_hint(&hint))
}

fn media_facet_from_archive_hint(value: &str) -> Option<MediaFacet> {
    match value.trim().to_ascii_lowercase().as_str() {
        "movies" => Some(MediaFacet::Movie),
        "show" | "shows" | "tv" => Some(MediaFacet::Series),
        id => MediaFacet::parse(id),
    }
}

/// The sample rule the automatic import scan applies to a facet's download,
/// which archive planning must share. For every facet only a sample-named
/// video leaves a download still needing its archives. The series and anime
/// rule also logs a small video but keeps it: the post-download gate judges
/// it by its runtime and bitrate.
fn automatic_scan_sample_rule(facet: &MediaFacet) -> fn(&Path) -> bool {
    match crate::facet_definition(facet).sample_rule {
        crate::SampleRule::NameOrSize => is_sample_file,
        crate::SampleRule::Name => is_sample_named_file,
    }
}

/// Whether listing the videos of a facet's download already leaves out its
/// samples. A movie's stay in the list, for the caller to judge.
fn listing_leaves_out_samples(facet: &MediaFacet) -> bool {
    crate::facet_definition(facet).sample_rule == crate::SampleRule::NameOrSize
}

/// The sample rule for a download whose title is not known yet: the facet
/// hint the titleless archive probe itself uses, else the name-only rule every
/// facet agrees on.
fn titleless_sample_rule(completed: &CompletedDownload) -> fn(&Path) -> bool {
    archive_probe_facet_from_completed(completed)
        .map(|facet| automatic_scan_sample_rule(&facet))
        .unwrap_or(is_sample_named_file)
}

fn archive_extraction_would_be_needed_best_effort(
    source: &ImportSource,
    is_sample: fn(&Path) -> bool,
) -> bool {
    match crate::archive_extractor::archive_extraction_would_be_needed(source, is_sample) {
        Ok(needed) => needed,
        Err(error) => {
            tracing::warn!(
                error = %error,
                path = %source.root().display(),
                "failed to inspect archive need while building unmatched import detail"
            );
            false
        }
    }
}

async fn mark_import_extracting(app: &AppUseCase, import_id: &str) -> AppResult<()> {
    app.update_import_transfer_progress_and_notify(
        import_id,
        scryer_domain::ImportTransferPhase::Extracting,
        0,
        0,
    )
    .await
}

/// Password candidates for this download's archives, in the order they are
/// tried after a password-free attempt is refused: the operator's retry
/// password, the password the indexer announced for this grab, then one
/// carried in the client-reported release or job name.
///
/// The stored password is looked up only for a Scryer grab, by its title and
/// persisted release title, so it can only be the one announced for this
/// release. A failed lookup costs that candidate, never the import.
async fn archive_password_candidates(
    app: &AppUseCase,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    operator_password: Option<&str>,
) -> crate::import::archive_passwords::ArchivePasswordCandidates {
    let mut candidates = crate::import::archive_passwords::ArchivePasswordCandidates::default();
    candidates.push_operator(operator_password);
    if let Some(id) = completed
        .download_id
        .as_deref()
        .and_then(scryer_domain::download_identity::DownloadId::parse)
    {
        match app
            .services
            .workflow
            .download_submissions
            .password_candidates(&id)
            .await
        {
            Ok(values) => {
                for value in values.iter() {
                    candidates.push_response_header(value);
                }
            }
            Err(_) => tracing::warn!("stored download password candidates could not be loaded"),
        }
    }
    if let (Some(title_id), Some(source_title)) = (
        release_evidence.title_id(),
        release_evidence.submission_source_title(),
    ) {
        match app
            .services
            .workflow
            .release_attempts
            .get_latest_source_password(Some(title_id), None, Some(source_title))
            .await
        {
            Ok(password) => candidates.push_indexer(password.as_deref()),
            Err(error) => tracing::warn!(
                error = %error,
                title_id,
                "failed to read the stored indexer archive password; continuing without it"
            ),
        }
    }
    candidates.push_release_name(completed.release_name.as_deref());
    candidates.push_release_name(Some(&completed.name));
    candidates
}

#[expect(
    clippy::too_many_arguments,
    reason = "the titleless probe carries durable evidence and the pass's workspace reader explicitly"
)]
async fn try_match_titleless_archive_from_inner_video(
    app: &AppUseCase,
    import_id: &str,
    completed: &CompletedDownload,
    source: &ImportSource,
    release_evidence: &ReleaseEvidence,
    archive_password: Option<&str>,
    resolved_title_authorization: Option<&User>,
    workspace_reader: Option<&crate::import::archive_extraction::WorkspaceReader>,
) -> AppResult<Option<TitlelessArchiveMatch>> {
    let is_sample = titleless_sample_rule(completed);
    if !archive_extraction_would_be_needed_best_effort(source, is_sample) {
        return Ok(None);
    }
    let download =
        crate::import::archive_extraction::DownloadExtractionKey::for_completed(completed);
    let Some((destination, facet)) = archive_extraction_destination_for_completed_facet(
        app,
        import_id,
        download.as_ref(),
        completed,
    )
    .await?
    else {
        return Ok(None);
    };

    let passwords =
        archive_password_candidates(app, completed, release_evidence, archive_password).await;
    let archive_provider = app
        .services
        .integrations
        .archive_extractor_plugin_provider
        .available()
        .cloned();

    // Fence source cleanup before any set can produce pending subtitles,
    // including cancellation or a later set failing before target resolution.
    app.services
        .workflow
        .imports
        .set_archive_processing_pending(import_id, true)
        .await?;
    let reused = match &download {
        Some(download) => {
            crate::import::archive_extraction::completed_download_extraction(
                app, download, source,
            )
            .await?
        }
        None => None,
    };
    let extracted = match reused {
        Some(reused) => Some(reused),
        None => {
            mark_import_extracting(app, import_id).await?;
            let _archive_extraction_permit = app
                .runtime
                .imports
                .execution_coordinator
                .acquire_archive_extraction()
                .await;
            match &download {
                Some(download) => {
                    crate::import::archive_extraction::extract_download_archives(
                        app,
                        download,
                        source,
                        is_sample,
                        destination,
                        &passwords,
                        archive_provider.clone(),
                        workspace_reader,
                    )
                    .await?
                }
                None => {
                    crate::archive_extractor::extract_archives_if_needed(
                        source,
                        is_sample,
                        Some(destination),
                        &passwords,
                        archive_provider.clone(),
                    )
                    .await?
                }
            }
        }
    };
    let Some(extracted_dir) = extracted else {
        return Ok(None);
    };

    let mut workspace_reference = crate::archive_extractor::ArchiveWorkspaceReference::default();
    workspace_reference.track(Some(&extracted_dir));
    let filter_samples = listing_leaves_out_samples(&facet);
    let video_files = match (|| {
        let mut files = discover_video_files(&extracted_dir, filter_samples)?;
        let replaced = crate::archive_extractor::replaced_archive_sources(&extracted_dir)?;
        files.extend(
            discover_video_files(source, filter_samples)?
                .into_iter()
                .filter(|file| {
                    Disk::process()
                        .canonicalize_blocking(file.path())
                        .is_ok_and(|path| !replaced.contains(&path))
                }),
        );
        Ok::<_, AppError>(files)
    })() {
        Ok(video_files) => video_files,
        Err(error) => {
            crate::archive_extractor::abandon_extracted_dir(&extracted_dir).await;
            return Err(error);
        }
    };
    if video_files.is_empty() {
        crate::archive_extractor::abandon_extracted_dir(&extracted_dir).await;
        return Ok(None);
    }

    // The titleless-archive probe predates filename recovery and is untouched
    // by it: SAB and NZBGet unpack before Scryer sees the download, so the
    // gated clients never reach this path.
    let title_matcher = app.new_title_matcher();
    for candidate in title_evidence_candidates_from_video_files(&video_files) {
        if let Some(title) = resolve_title_from_release_candidate_via_port(
            &title_matcher,
            &candidate,
            Some(facet.as_str()),
        )
        .await
        {
            // Refuse before the workspace moves under (and records a folder
            // for) a title the actor cannot resolve imports for. The probe
            // workspace is left in the facet root rather than removed here.
            authorize_resolved_import_title(app, resolved_title_authorization, &title).await?;
            if download.is_some() {
                // A download's workspace stays where it was extracted; the
                // title folder is still checked before anything is placed.
                archive_extraction_destination_for_title(app, import_id, download.as_ref(), &title)
                    .await?;
                workspace_reference.retain();
                return Ok(Some(TitlelessArchiveMatch {
                    title,
                    extracted_dir,
                }));
            }
            let destination = match archive_extraction_destination_for_title(
                app, import_id, None, &title,
            )
            .await
            {
                Ok(destination) => destination,
                Err(error) => {
                    crate::archive_extractor::abandon_extracted_dir(&extracted_dir).await;
                    return Err(error);
                }
            };
            let relocation = relocate_titleless_archive_workspace_for_title(
                &title.name,
                destination,
                extracted_dir,
            )
            .await?;
            let extracted_dir = match relocation {
                TitlelessArchiveRelocation::Ready(extracted_dir) => extracted_dir,
                TitlelessArchiveRelocation::ReextractUnderMatchedTitle => {
                    // Without an extraction key every pass extracts again; the
                    // re-extraction under the matched title is what repeats,
                    // so it gets the same attempts a keyed extraction gets.
                    crate::import::archive_extraction::begin_keyless_reextraction(
                        app, completed,
                    )?;
                    let reextracted = async {
                        mark_import_extracting(app, import_id).await?;
                        let destination =
                            archive_extraction_destination_for_title(app, import_id, None, &title)
                                .await?;
                        ({
                            let _archive_extraction_permit = app
                                .runtime
                                .imports
                                .execution_coordinator
                                .acquire_archive_extraction()
                                .await;
                            crate::archive_extractor::extract_archives_if_needed(
                                source,
                                is_sample,
                                Some(destination),
                                &passwords,
                                archive_provider.clone(),
                            )
                            .await?
                        })
                        .ok_or_else(|| {
                            AppError::validation_refused(crate::ImportReason::ArchiveReextractionFailed, format!(
                                "archive matched title '{}' but could not be re-extracted under the matched title destination",
                                title.name
                            ))
                        })
                    }
                    .await;
                    crate::import::archive_extraction::finish_keyless_reextraction(
                        app,
                        completed,
                        &reextracted,
                    );
                    reextracted?
                }
            };
            workspace_reference.retain();
            return Ok(Some(TitlelessArchiveMatch {
                title,
                extracted_dir,
            }));
        }
    }

    crate::archive_extractor::abandon_extracted_dir(&extracted_dir).await;
    Ok(None)
}

/// A failed upgrade never falls through to a placement beside the file it
/// would have replaced: that file fails and the existing one stays. An error
/// that already names its condition, needs reconciliation or was cancelled
/// is returned as it is.
fn upgrade_preparation_failed(error: AppError) -> AppError {
    if error.reason().is_some()
        || error.requires_manual_reconciliation()
        || matches!(error, AppError::Canceled(_))
    {
        return error;
    }
    AppError::validation_refused(
        crate::ImportReason::UpgradePreparationFailed,
        format!("the existing file was kept because preparing its replacement failed: {error}"),
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "completed import target resolution carries explicit durable evidence and preparation ownership"
)]
async fn resolve_completed_import_target(
    app: &AppUseCase,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    manual_title_id: Option<&str>,
    started_at: chrono::DateTime<Utc>,
    archive_password: Option<&str>,
    preparation_permit: &mut Option<tokio::sync::OwnedSemaphorePermit>,
    resolved_title_authorization: Option<&User>,
    workspace_reader: Option<&crate::import::archive_extraction::WorkspaceReader>,
) -> AppResult<CompletedImportTargetResolution> {
    // 2. TITLE MATCHING
    let mut title = None;
    let source = ImportSource::of(completed);
    source.ensure_readable()?;
    let mut extracted_dir: Option<PathBuf> = None;
    let mut archive_processing_pending = false;
    let mut archive_preservation_acquired = extracted_dir.is_some();
    let mut workspace_reference = crate::archive_extractor::ArchiveWorkspaceReference::default();
    // One srrdb session for this whole `run_import` call: the setting is read
    // at most once, results are reused between the titleless probe below and
    // the final file list, and one outage stops the rest of this import.
    let mut srrdb = SrrdbFilenameRecovery::default();
    if let Some(manual_title_id) = manual_title_id.map(str::trim).filter(|id| !id.is_empty()) {
        if let Some(submission_title_id) = release_evidence.title_id()
            && submission_title_id != manual_title_id
        {
            return Err(AppError::validation_refused(crate::ImportReason::ManualTitleOutsideDurableScryerSubmissionTitle, format!(
                "manual title {manual_title_id:?} is outside the durable Scryer submission title {submission_title_id:?}"
            )));
        }
        title = app
            .services
            .catalog
            .titles
            .get_by_id(manual_title_id)
            .await?;
    } else if let Some(title_id) = release_evidence.title_id() {
        title = app.services.catalog.titles.get_by_id(title_id).await?;
    }

    let title_matcher = app.new_title_matcher();
    if title.is_none() {
        // Without a client-reported release name the largest non-sample video
        // (never an arbitrary first file) is the release claim.
        let release_title = release_evidence.release_title(None).or_else(|| {
            let files = find_video_files(&source, true)
                .ok()
                .filter(|files| !files.is_empty())
                .or_else(|| find_video_files(&source, false).ok())?;
            let file = pick_largest_file(&files).ok()?;
            release_evidence.release_title(Some(&file))
        });
        if let Some(release_title) = release_title {
            let parsed_release_title =
                normalize_release_title_signal(parse_release_metadata(&release_title));
            title = resolve_title_from_release_candidate_via_port(
                &title_matcher,
                &parsed_release_title,
                release_evidence.facet(),
            )
            .await;
        }
    }

    if title.is_none() {
        drop(preparation_permit.take());
        let archive_match = try_match_titleless_archive_from_inner_video(
            app,
            import_id,
            completed,
            &source,
            release_evidence,
            archive_password,
            resolved_title_authorization,
            workspace_reader,
        )
        .await;
        *preparation_permit = Some(
            app.runtime
                .imports
                .execution_coordinator
                .acquire_preparation()
                .await,
        );
        if let Some(archive_match) = archive_match? {
            title = Some(archive_match.title);
            extracted_dir = Some(archive_match.extracted_dir);
            workspace_reference.track(extracted_dir.as_deref());
        }
    }

    // Whether the release name Scryer already holds for this download parses
    // to a usable title. srrdb only ever helps a download whose own name says
    // nothing: a usable name that matched no library title is an adopted
    // download for something Scryer does not have, and the recovered scene
    // name would carry the same title, so hashing it would buy nothing.
    let release_evidence_title_unusable = release_evidence
        .release_title(None)
        .as_deref()
        .and_then(parse_usable_release_title)
        .is_none();

    if title.is_none() && release_evidence_title_unusable {
        // Last resort before giving up: neither the release name nor the
        // download's own video files carry a title signal, so ask srrdb for
        // their original names and try the ordinary release-candidate match
        // again with those. The results are memoized and reused by the file
        // list built further down.
        let probe_source = extracted_dir
            .as_deref()
            .map_or_else(|| source.clone(), ImportSource::from);
        let probe_files = discover_video_files(&probe_source, true)
            .ok()
            .filter(|files| !files.is_empty())
            .or_else(|| discover_video_files(&probe_source, false).ok())
            .unwrap_or_default();
        if !probe_files.is_empty() {
            // Nothing has identified the title, so every obfuscated-stem file
            // has to speak for itself.
            let enriched = srrdb.enrich(app, completed, probe_files, true).await;
            if enriched.iter().any(|file| file.logical_name.is_some()) {
                for candidate in title_evidence_candidates_from_video_files(&enriched) {
                    if let Some(matched) = resolve_title_from_release_candidate_via_port(
                        &title_matcher,
                        &candidate,
                        release_evidence.facet(),
                    )
                    .await
                    {
                        title = Some(matched);
                        break;
                    }
                }
            }
        }
    }

    let title = match title {
        Some(t) => t,
        None => {
            let archive_message = if archive_extraction_would_be_needed_best_effort(
                &source,
                titleless_sample_rule(completed),
            ) {
                "; archived downloads require a facet/category hint and configured library root before Scryer can stage extraction under the import destination"
            } else {
                ""
            };
            let result = ImportResult {
                decision: ImportDecision::Unmatched,
                skip_reason: Some(ImportSkipReason::UnresolvedIdentity),
                error_message: Some(format!(
                    "could not match download '{}' to any monitored title{}",
                    release_evidence
                        .release_title(None)
                        .unwrap_or_else(|| "unnamed download".to_string()),
                    archive_message
                )),
                release_burned: false,
                release_refused: false,
                ..base_completed_import_result(import_id, completed, release_evidence, started_at)
            };
            let result_json = scryer_codec::json::to_string(&result).ok();
            app.update_import_status_and_notify(import_id, ImportStatus::Skipped, result_json)
                .await?;

            return Ok(CompletedImportTargetResolution::Finished(Box::new(result)));
        }
    };

    authorize_resolved_import_title(app, resolved_title_authorization, &title).await?;

    // Validate supported facets
    if crate::facet_definition(&title.facet).media_class != crate::MediaClass::Video {
        let result = ImportResult {
            decision: ImportDecision::Skipped,
            skip_reason: Some(ImportSkipReason::PolicyMismatch),
            title_id: Some(title.id.clone()),
            error_message: Some(format!(
                "title '{}' has unsupported facet '{:?}', skipping import",
                title.name, title.facet
            )),
            release_burned: false,
            release_refused: false,
            ..base_completed_import_result(import_id, completed, release_evidence, started_at)
        };
        let result_json = scryer_codec::json::to_string(&result).ok();
        app.update_import_status_and_notify(import_id, ImportStatus::Skipped, result_json)
            .await?;
        return Ok(CompletedImportTargetResolution::Finished(Box::new(result)));
    }

    // 3. FIND VIDEO FILES (extract archives first if needed)
    let is_series = crate::facet_definition(&title.facet).has_episodes;
    let filter_samples = listing_leaves_out_samples(&title.facet);
    if extracted_dir.is_none() {
        let loose_video_available =
            find_video_files(&source, filter_samples).is_ok_and(|files| !files.is_empty());
        let archive_provider = app
            .services
            .integrations
            .archive_extractor_plugin_provider
            .available()
            .cloned();
        let needs_archives = archive_extraction_would_be_needed_best_effort(
            &source,
            automatic_scan_sample_rule(&title.facet),
        );
        if needs_archives {
            archive_preservation_acquired = true;
            app.services
                .workflow
                .imports
                .set_archive_processing_pending(import_id, true)
                .await?;
        }
        let download =
            crate::import::archive_extraction::DownloadExtractionKey::for_completed(completed);
        // An extraction an earlier pass of this download made is read again,
        // never redone.
        let reused = match &download {
            Some(download) if needs_archives => {
                crate::import::archive_extraction::completed_download_extraction(
                    app, download, &source,
                )
                .await
            }
            _ => Ok(None),
        };
        let extraction_destination = if matches!(reused, Ok(None))
            && needs_archives
            && !(loose_video_available && archive_provider.is_none())
        {
            Some(
                archive_extraction_destination_for_title(app, import_id, download.as_ref(), &title)
                    .await?,
            )
        } else {
            None
        };
        let passwords = if extraction_destination.is_some() {
            archive_password_candidates(app, completed, release_evidence, archive_password).await
        } else {
            Default::default()
        };
        if extraction_destination.is_some() {
            mark_import_extracting(app, import_id).await?;
        }
        let extraction_stream = if let Some(destination) = extraction_destination.as_ref() {
            Some(
                app.runtime
                    .imports
                    .active_streams
                    .register(
                        import_id,
                        &title.library_id,
                        title.facet.clone(),
                        source.root(),
                        destination.staging_parent(),
                    )
                    .await,
            )
        } else {
            None
        };
        let extraction = if !matches!(reused, Ok(None)) {
            reused
        } else {
            drop(preparation_permit.take());
            let extraction = async {
            let acquire = app.runtime.imports.execution_coordinator.acquire_archive_extraction();
            let cancellation = extraction_stream.as_ref().map(|stream| stream.cancellation_token());
            let _archive_extraction_permit = if let Some(token) = &cancellation {
                tokio::select! {
                    biased;
                    _ = token.cancelled() => return Err(AppError::Canceled("queued archive extraction was cancelled".into())),
                    permit = acquire => permit,
                }
            } else { acquire.await };
            if let Some(stream) = &extraction_stream {
                stream.mark_extracting().await;
            }
            if cancellation.as_ref().is_some_and(|token| token.is_cancelled()) {
                return Err(AppError::Canceled("queued archive extraction was cancelled".into()));
            }
            match (&download, extraction_destination) {
                (Some(download), Some(destination)) => {
                    crate::import::archive_extraction::extract_download_archives(
                        app,
                        download,
                        &source,
                        automatic_scan_sample_rule(&title.facet),
                        destination,
                        &passwords,
                        archive_provider,
                        workspace_reader,
                    )
                    .await
                }
                (_, destination) => {
                    crate::archive_extractor::extract_archives_if_needed(
                        &source,
                        automatic_scan_sample_rule(&title.facet),
                        destination,
                        &passwords,
                        archive_provider,
                    )
                    .await
                }
            }
        }.await;
            if let Some(stream) = extraction_stream {
                stream.finish().await;
            }
            *preparation_permit = Some(
                app.runtime
                    .imports
                    .execution_coordinator
                    .acquire_preparation()
                    .await,
            );
            extraction
        };
        extracted_dir = match extraction {
            Ok(dir) => dir,
            Err(AppError::Canceled(message)) => return Err(AppError::Canceled(message)),
            Err(_) if loose_video_available => {
                archive_processing_pending = true;
                tracing::warn!(
                    import_id,
                    "adjacent archive processing failed; continuing loose video import and preserving download"
                );
                None
            }
            Err(error) => return Err(error),
        };
        workspace_reference.track(extracted_dir.as_deref());
    }
    let effective_source = extracted_dir
        .as_deref()
        .map_or_else(|| source.clone(), ImportSource::from);
    let video_files = match (|| {
        let mut files = discover_video_files(&effective_source, filter_samples)?;
        if let Some(extracted_dir) = extracted_dir.as_deref() {
            let replaced = crate::archive_extractor::replaced_archive_sources(extracted_dir)?;
            files.extend(
                discover_video_files(&source, filter_samples)?
                    .into_iter()
                    .filter(|file| {
                        Disk::process()
                            .canonicalize_blocking(file.path())
                            .is_ok_and(|path| !replaced.contains(&path))
                    }),
            );
        }
        Ok::<_, AppError>(files)
    })() {
        Ok(video_files) => video_files,
        Err(error) => {
            if let Some(ref dir) = extracted_dir {
                crate::archive_extractor::abandon_extracted_dir(dir).await;
            }
            return Err(error);
        }
    };
    // Reuses anything the titleless probe already resolved; only files it never
    // saw are hashed and looked up here.
    //
    // Whether a file needs a name of its own is a property of this download,
    // not of its folder. A multi-file series pack always does: whatever named
    // the release says which title and season, never which member is which
    // episode, and `file_episode_identity_for_title` reads only the file stem.
    // Otherwise it needs one only when the release name itself is unusable:
    // with a single video file and a usable release name the release name
    // already carries the episode or the year and the quality, planning
    // proceeds on it today, and hashing plus a third-party request would buy
    // nothing.
    let needs_own_name = (is_series && video_files.len() > 1) || release_evidence_title_unusable;
    let video_files = srrdb
        .enrich(app, completed, video_files, needs_own_name)
        .await;

    if video_files.is_empty() {
        // A download whose only payload is executables is a bad grab, not a
        // download awaiting review; everything else keeps the no-video path.
        let unwanted_executable =
            unwanted_executable_in_download(&source, extracted_dir.as_deref());
        if let Some(ref dir) = extracted_dir {
            crate::archive_extractor::abandon_extracted_dir(dir).await;
        }
        let (skip_reason, error_message) = match unwanted_executable {
            Some(executable) => (
                ImportSkipReason::UnwantedExecutables,
                unwanted_executable_message(&executable),
            ),
            None => (
                ImportSkipReason::NoVideoFiles,
                format!("no video files found in {}", completed.dest_dir),
            ),
        };
        let result = ImportResult {
            decision: ImportDecision::Skipped,
            skip_reason: Some(skip_reason),
            title_id: Some(title.id.clone()),
            error_message: Some(error_message),
            release_burned: false,
            release_refused: false,
            ..base_completed_import_result(import_id, completed, release_evidence, started_at)
        };
        let result_json = scryer_codec::json::to_string(&result).ok();
        let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
        app.update_import_status_and_notify(import_id, status, result_json)
            .await?;
        return Ok(CompletedImportTargetResolution::Finished(Box::new(result)));
    }

    let series_movie_link_id = match release_evidence.scope() {
        Some(SubmissionScope::SeriesMovie {
            series_movie_link_id,
        }) => Some(series_movie_link_id.clone()),
        Some(SubmissionScope::Collection { collection_id }) => {
            match app
                .services
                .catalog
                .shows
                .find_series_movie_link_by_legacy_collection_id(collection_id)
                .await
            {
                Ok(Some(link)) => Some(link.id),
                Ok(None) => None,
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        collection_id,
                        "failed to resolve legacy series movie collection id"
                    );
                    None
                }
            }
        }
        _ => None,
    };

    workspace_reference.retain();
    Ok(CompletedImportTargetResolution::Ready(Box::new(
        CompletedImportTarget {
            title,
            is_series,
            video_files,
            extracted_dir,
            archive_processing_pending,
            archive_preservation_acquired,
            series_movie_link_id,
        },
    )))
}

#[expect(
    clippy::too_many_arguments,
    reason = "dispatch returns exact current source and destination mappings for sidecar delivery"
)]
async fn dispatch_completed_import_target(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    started_at: chrono::DateTime<Utc>,
    target: &CompletedImportTarget,
    subtitle_deliveries: &mut Vec<(PathBuf, PathBuf)>,
) -> AppResult<ImportResult> {
    // The target title is settled and nothing has been written yet: the last
    // point an import can be refused cleanly while an operation owns the title.
    // The refusal reaches the operator as a failed import record.
    let _location_guard = app
        .acquire_location_title_mutation(
            &crate::location::ownership_guard::COMPLETED_IMPORT_ENTRY,
            &target.title.id,
        )
        .await?;
    if let Some(held) = hold_import_for_profile_slot_not_on_title(
        app,
        &target.title,
        import_id,
        completed,
        release_evidence,
        started_at,
    )
    .await?
    {
        return Ok(held);
    }
    let sources_stay = match judge_download_sources(app, target).await? {
        reported_sources::ReportedSources::Download => false,
        reported_sources::ReportedSources::KeepInPlace => true,
        reported_sources::ReportedSources::Hold(code) => {
            return hold_import_for_reported_source(
                app,
                &target.title,
                import_id,
                completed,
                release_evidence,
                started_at,
                code,
            )
            .await;
        }
    };
    // Branch on facet: movies import the single largest file, series import all episode files.
    //
    // The automatic lane's operator-intent signal is the submission purpose; the
    // manual lane passes the bypass mode directly (see
    // `operator_initiated_import`).
    let runtime_sample_mode = if release_evidence.purpose().is_manual_replacement() {
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck
    } else {
        crate::post_download_gate::RuntimeSampleValidationMode::EnforceAutomatic
    };
    // Every file of this import is gated on one observation of the client.
    let import = crate::seeding_gate::with_import_seeding_observations(async {
        if let Some(ref series_movie_link_id) = target.series_movie_link_id {
            Box::pin(import_series_movie_download(
                app,
                actor,
                &target.title,
                import_id,
                completed,
                release_evidence,
                &target.video_files,
                started_at,
                series_movie_link_id,
                runtime_sample_mode,
            ))
            .await
        } else if target.is_series {
            let source_root = target
                .extracted_dir
                .as_deref()
                .unwrap_or_else(|| Path::new(&completed.dest_dir));
            Box::pin(import_series_download(
                app,
                actor,
                &target.title,
                import_id,
                completed,
                release_evidence,
                source_root,
                &target.video_files,
                started_at,
                subtitle_deliveries,
            ))
            .await
        } else {
            Box::pin(import_movie_download(
                app,
                actor,
                &target.title,
                import_id,
                completed,
                release_evidence,
                &target.video_files,
                started_at,
                runtime_sample_mode,
            ))
            .await
        }
    });
    let result = if sources_stay {
        crate::seeding_gate::with_import_sources_kept(import).await
    } else {
        import.await
    };
    if (target.series_movie_link_id.is_some() || !target.is_series)
        && let Ok(result) = &result
        && result.decision == ImportDecision::Imported
        && let Some(destination) = result.dest_path.as_deref()
    {
        subtitle_deliveries.push((
            stored_path_to_path_buf(&result.source_path),
            stored_path_to_path_buf(destination),
        ));
    }
    result
}

/// Hold a download grabbed for a quality profile the title no longer has, or
/// has switched off, for an operator. Nothing is placed and nothing is filed
/// under the main quality profile instead: main would be compared with main's
/// files and could replace one. Main costs no read.
async fn hold_import_for_profile_slot_not_on_title(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    started_at: DateTime<Utc>,
) -> AppResult<Option<ImportResult>> {
    let profile_slot = release_evidence.profile_slot();
    if profile_slot.is_main() {
        return Ok(None);
    }
    let slots = app
        .services
        .library
        .quality_profile_slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await?
        .remove(&title.id)
        .unwrap_or_default();
    if slots
        .iter()
        .any(|slot| &slot.profile_slot() == profile_slot)
    {
        return Ok(None);
    }
    let code = crate::ImportReason::QualityProfileNotOnTitle;
    tracing::info!(
        title_id = %title.id,
        profile_slot = %profile_slot,
        code = code.code(),
        "holding import for manual resolution: the title no longer has the quality profile it was grabbed for"
    );
    let result = ImportResult {
        decision: ImportDecision::Skipped,
        skip_reason: Some(crate::post_download_gate::review_hold_skip_reason_for(
            code,
        )),
        title_id: Some(title.id.clone()),
        error_message: Some(
            "This download was grabbed for a quality profile the title no longer has, so it is held for manual import."
                .to_string(),
        ),
        reason_code: Some(code.to_string()),
        ..base_completed_import_result(import_id, completed, release_evidence, started_at)
    };
    let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
    app.update_import_status_and_notify(import_id, status, scryer_codec::json::to_string(&result).ok())
        .await?;
    Ok(Some(result))
}

/// Judges the files the download client reported. Files Scryer made for this
/// import, and those it extracted, are its own and are not judged.
async fn judge_download_sources(
    app: &AppUseCase,
    target: &CompletedImportTarget,
) -> AppResult<reported_sources::ReportedSources> {
    let sources = target
        .video_files
        .iter()
        .filter(|video| !video.working_file)
        .map(ImportVideoFile::path)
        .filter(|path| {
            target
                .extracted_dir
                .as_deref()
                .is_none_or(|extracted| !path.starts_with(extracted))
        })
        .map(Path::to_path_buf)
        .collect();
    reported_sources::judge_reported_sources(app, &target.title.id, sources).await
}

/// Holds a download whose reported files are ones the library or the recycle
/// bin already has. Nothing is placed, and every file stays where it is.
async fn hold_import_for_reported_source(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    started_at: DateTime<Utc>,
    code: crate::ImportReason,
) -> AppResult<ImportResult> {
    tracing::info!(
        title_id = %title.id,
        code = code.code(),
        "holding import for manual resolution: the download client reported a file that is not the download's own"
    );
    let result = ImportResult {
        decision: ImportDecision::Skipped,
        skip_reason: Some(crate::post_download_gate::review_hold_skip_reason_for(
            code,
        )),
        title_id: Some(title.id.clone()),
        error_message: Some(
            "The download client reported a file the library or the recycle bin already has, so nothing was imported and the file was left where it is."
                .to_string(),
        ),
        reason_code: Some(code.to_string()),
        ..base_completed_import_result(import_id, completed, release_evidence, started_at)
    };
    let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
    app.update_import_status_and_notify(import_id, status, scryer_codec::json::to_string(&result).ok())
        .await?;
    Ok(result)
}

/// Did an operator choose this file, rather than the acquisition loop?
///
/// The runtime-sample bypass is that signal in practice — the manual lane has
/// always passed it, and it means exactly "a person picked this, do not apply
/// the automatic safety rails". The two paths that reach here read it from one
/// place so they cannot disagree about what "manual" means.
///
/// **What this actually changed**, stated precisely because the reading matters
/// for how much the predicate can be trusted: on the *automatic* lane it is
/// byte-identical to what it replaced. `dispatch_completed_import_target`
/// derives `runtime_sample_mode` from
/// `release_evidence.purpose().is_manual_replacement()`, and the movie and link
/// paths previously read `release_evidence.purpose()` themselves — the same bit,
/// spelled twice. The behaviour change is confined to the manual **movie** path
/// (`manual.rs`), which passes `BypassRuntimeSampleCheck` directly and whose
/// operator-chosen file was therefore eligible to be refused and its release
/// blocklisted for the title.
///
/// Manual links and additional files use the same manual preparation mode,
/// but do not enter automatic upgrade competition.
fn operator_initiated_import(
    runtime_sample_mode: crate::post_download_gate::RuntimeSampleValidationMode,
) -> bool {
    matches!(
        runtime_sample_mode,
        crate::post_download_gate::RuntimeSampleValidationMode::BypassRuntimeSampleCheck
    )
}
// ---------------------------------------------------------------------------
// Movie import: pick largest file, single import
// ---------------------------------------------------------------------------

#[derive(Clone, Copy)]
struct SeriesMovieAdditionalImportContext<'a> {
    series_movie_link_id: &'a str,
    linked_episode_id: Option<&'a str>,
    linked_episode_artifacts: &'a [scryer_domain::Episode],
}

/// Runtime-sample validation for a movie import, choosing the manual bypass mode
/// for a manual operator replacement (which always lands, like a manual file pick).
fn manual_aware_runtime_sample_validation(
    expected_runtime_seconds: Option<i32>,
    manual_replacement: bool,
) -> crate::post_download_gate::RuntimeSampleValidation {
    if manual_replacement {
        crate::post_download_gate::RuntimeSampleValidation::manual_override(
            expected_runtime_seconds,
        )
    } else {
        crate::post_download_gate::RuntimeSampleValidation::automatic(expected_runtime_seconds)
    }
}

/// Park an automatic movie-scoped replacement for manual resolution: nothing is
/// transferred, no media-file record changes, and the release is not burned into
/// the blocklist. The skipped result leaves the tracked download in the blocked
/// import queue so the operator decides.
#[expect(
    clippy::too_many_arguments,
    reason = "held replacements report the same source, sizing, and timing context as a normal movie import result"
)]
async fn hold_replacement_for_manual_resolution(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    source_video: &Path,
    source_size: i64,
    quality: Option<String>,
    code: impl Into<crate::post_download_gate::ImportRejectionReason>,
    message: String,
    declared_extent: Option<scryer_media_types::DeclaredExtent>,
    source_fault: Option<scryer_domain::ImportSourceFault>,
    started_at: DateTime<Utc>,
    // The narrower reason behind `code`, when the hold has one.
    detail: Option<&str>,
) -> AppResult<ImportResult> {
    let code = code.into();
    tracing::info!(
        title_id = %title.id,
        file = %source_video.display(),
        code = code.code(),
        detail,
        "holding movie import for manual resolution"
    );
    persist_file_import_artifact(
        app,
        import_id,
        completed,
        title.id.as_str(),
        source_video,
        "movie",
        "rejected",
        Some(code.code()),
        None,
        &[],
    )
    .await?;
    let result = ImportResult {
        import_id: import_id.to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(crate::post_download_gate::review_hold_skip_reason_for(
            code,
        )),
        title_id: Some(title.id.clone()),
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: release_evidence.release_title(Some(source_video)),
        source_path: path_to_stored_string(source_video),
        dest_path: None,
        quality,
        episode_ids: Vec::new(),
        file_size_bytes: Some(source_size),
        link_type: None,
        error_message: Some(message),
        release_burned: false,
        release_refused: false,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        // A truncated file's hold names its code, so the queue shows the
        // hold with its facts rather than only the sentence.
        reason_code: detail
            .or((code
                == crate::post_download_gate::ImportRejectionReason::Media(
                    crate::MediaReason::ProbeContainerTruncated,
                ))
            .then_some(code.code()))
            .map(str::to_owned),
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent,
        source_fault,
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
    app.update_import_status_and_notify(import_id, status, result_json)
        .await?;
    Ok(result)
}

/// The import source's size in bytes, read once. A source that is gone reads
/// as zero, as before, and the later steps settle it; a source whose reading
/// failed is a retryable error, never a zero that would skip the
/// identical-incumbent guard.
async fn import_source_size(source_video: &Path) -> AppResult<i64> {
    match Disk::process().read_target(source_video).await {
        Ok(read) => Ok(i64::try_from(read.size).unwrap_or(i64::MAX)),
        Err(fault) => match fault.cause() {
            PathFaultCause::Missing => Ok(0),
            cause => Err(AppError::RepositoryFailedWithFacts {
                message: format!(
                    "failed to read the size of import source {}: {fault}",
                    source_video.display()
                ),
                reason: if cause == PathFaultCause::TimedOut {
                    reason::DISK_TIMED_OUT
                } else {
                    reason::DISK_PATH_UNREACHABLE
                },
                facts: vec![crate::import_source_fault_fact(
                    crate::import_source_fault_of(cause),
                )],
            }),
        },
    }
}

/// The library row an earlier additional import created from these source
/// bytes, when that copy still exists and the disk service's check finds the
/// source's content in it.
///
/// `additional_import_dest_path` mints a fresh " (N)" name whenever the previous
/// one is taken, and `check_not_already_imported` only inspects the chosen
/// destination, so a retried copy import of the same source would otherwise
/// land as yet another numbered file every pass. Resolving the earlier copy as
/// the destination lets the duplicate check reject the retry instead.
///
/// The source path does not identify the bytes: an archived release is
/// extracted into a freshly named workspace on every pass. Candidates are the
/// title's additional copies of the same catalog size, those recorded from
/// the same source path first so the common retry costs one check. Size alone
/// would also match different bytes, so the disk service's check of the
/// source and the copy, at the operator's verification depth, has to agree
/// too: their sampled windows, or both read whole at full depth. The setting
/// is read only when a candidate is there to check. A copy that is gone is
/// simply no match; any
/// other failure to read the evidence is an error, so the caller backs off
/// instead of minting another destination on unverified state.
///
/// `placed_by_this_download` names the library file an earlier pass of the
/// same download placed from this source. That copy is the answer whatever its
/// bytes are now, so it is never proved, overwritten or copied again.
async fn existing_additional_import_media_file(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    source_video: &Path,
    source_size: i64,
    placed_by_this_download: Option<&str>,
    profile_slot: &scryer_domain::ProfileSlot,
) -> AppResult<Option<PriorAdditionalImport>> {
    let source_key = path_to_stored_string(source_video);
    // Only a copy kept for the same quality profile is this import's own: a
    // copy another profile keeps is never reused as its destination.
    let additional = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await?
        .into_iter()
        .filter(|file| {
            file.role == crate::MediaFileRole::Additional && file.profile_slot == *profile_slot
        });
    let mut candidates = Vec::new();
    for file in additional {
        if placed_by_this_download == Some(file.id.as_str()) {
            return Ok(Some(PriorAdditionalImport {
                file,
                placed_by_this_download: true,
            }));
        }
        if file.size_bytes == source_size {
            candidates.push(file);
        }
    }
    candidates.sort_by_key(|file| file.original_file_path.as_deref() != Some(source_key.as_str()));
    if candidates.is_empty() {
        return Ok(None);
    }

    let source_video = source_video.to_path_buf();
    let depth = crate::import_checks::verification_disk_depth(app).await;
    tokio::task::spawn_blocking(move || {
        for candidate in candidates {
            let copy_path = Path::new(&candidate.file_path);
            match Disk::process().follow_blocking(copy_path) {
                PathReading::Known { len: Some(len), .. } if len as i64 == source_size => {}
                PathReading::Known { .. } | PathReading::Missing { .. } => continue,
                reading => {
                    return Err(AppError::Repository(format!(
                        "failed to stat earlier additional import {}: {}",
                        copy_path.display(),
                        reading
                            .unknown_reason()
                            .unwrap_or(reason::DISK_PATH_UNREACHABLE)
                    )));
                }
            }
            match Disk::process().check_blocking(&source_video, copy_path, depth) {
                crate::disk::Check::Same => {
                    return Ok(Some(PriorAdditionalImport {
                        file: candidate,
                        placed_by_this_download: false,
                    }));
                }
                crate::disk::Check::Differs => {}
                crate::disk::Check::Changed => {
                    return Err(AppError::RepositoryFailed {
                        reason: crate::ImportReason::IoFailed.code(),
                        message: format!(
                            "{} or the earlier additional import {} changed while they were compared",
                            source_video.display(),
                            copy_path.display()
                        ),
                    });
                }
                crate::disk::Check::Unread(said) => {
                    return Err(AppError::RepositoryFailed {
                        reason: crate::ImportReason::IoFailed.code(),
                        message: format!(
                            "could not compare {} with the earlier additional import {}: {said}",
                            source_video.display(),
                            copy_path.display()
                        ),
                    });
                }
            }
        }
        Ok(None)
    })
    .await
    .map_err(|error| AppError::Repository(error.to_string()))?
}

/// An additional copy a retried import resolves instead of minting a new one.
struct PriorAdditionalImport {
    file: crate::TitleMediaFile,
    /// An earlier pass of this download placed it from this source; otherwise
    /// its sampled bytes match the source.
    placed_by_this_download: bool,
}

#[expect(
    clippy::too_many_arguments,
    reason = "additional movie imports share the normal movie path context without using the upgrade gate"
)]
async fn import_additional_movie_download(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    source_video: &Path,
    content_qualified: Option<ContentQualifiedVideo>,
    disc_selection: Option<&scryer_media_types::DiscSelection>,
    working_file: bool,
    source_size: i64,
    parsed: &ParsedReleaseMetadata,
    media_root: &str,
    rename_enabled: bool,
    rename_template: &str,
    folder_template: &str,
    canonical_dest_path: Option<&Path>,
    series_movie_context: Option<SeriesMovieAdditionalImportContext<'_>>,
    existing_files: &[crate::TitleMediaFile],
    all_title_files: &[crate::TitleMediaFile],
    started_at: chrono::DateTime<Utc>,
) -> AppResult<ImportResult> {
    let source_title = release_evidence.release_title(Some(source_video));
    let profile_slot = release_evidence.profile_slot().clone();
    let quality_profile = resolve_import_quality_profile(app, title, &profile_slot).await?;
    let prepared = match crate::post_download_gate::prepare_import_candidate_with_disc_selection(
        app,
        title,
        parsed,
        &quality_profile,
        source_video,
        source_size,
        !existing_files.is_empty(),
        None,
        false,
        crate::post_download_gate::RuntimeSampleValidation::manual_override(None),
        disc_selection,
        release_evidence.release_listing_json(),
        &crate::post_download_gate::TitleBadFiles::for_title(&title.id),
        &profile_slot,
    )
    .await
    {
        Ok(prepared) => prepared,
        Err(rejection) => {
            return hold_replacement_for_manual_resolution(
                app,
                title,
                import_id,
                completed,
                release_evidence,
                source_video,
                source_size,
                parsed.quality.clone(),
                rejection.recycle_reason,
                rejection.message,
                rejection.declared_extent,
                rejection.source_fault,
                started_at,
                rejection.blocking_rule_codes.first().map(String::as_str),
            )
            .await;
        }
    };
    let parsed = &prepared.parsed;
    let title = &app.title_for_naming(title).await;
    let full_folder_path =
        effective_title_folder_path(media_root, title, folder_template, parsed.year);
    ensure_import_title_folder_available(app, title, &full_folder_path).await?;
    let canonical_dest_path = if let Some(canonical_dest_path) = canonical_dest_path {
        canonical_dest_path.to_path_buf()
    } else {
        let ext = import_video_destination_extension(source_video, content_qualified).to_string();
        let mut tokens = build_rename_tokens(title, parsed, prepared.accepted.analysis.as_ref(), &ext);
        tokens.insert(
            crate::library::rename::QUALITY_PROFILE_RENAME_TOKEN.to_string(),
            crate::library::rename::quality_profile_rename_token(&profile_slot, &quality_profile.name),
        );
        let rendered_filename = if rename_enabled {
            render_rename_template(rename_template, &tokens)
        } else {
            preserved_import_filename(source_video)
        };
        full_folder_path.join(&rendered_filename)
    };
    let placed_files = DownloadPlacedFiles::load(app, import_id, Some(completed)).await?;
    let prior_additional_file = existing_additional_import_media_file(
        app,
        title,
        source_video,
        source_size,
        placed_files.placed_from_source(Some(completed), source_video),
        &profile_slot,
    )
    .await?;
    if let Some(prior) = prior_additional_file
        .as_ref()
        .filter(|prior| prior.placed_by_this_download)
    {
        let linked_episode_ids = series_movie_context
            .and_then(|context| context.linked_episode_id)
            .map_or_default(|episode_id| vec![episode_id.to_string()]);
        return carry_out_import_rejection(
            app,
            actor,
            title,
            import_id,
            completed,
            ImportRejectionContext {
                blocklist: None,
                rejection: crate::import_decide::placed_by_this_download_rejection(
                    "this title",
                    &prior.file.file_path,
                ),
                disposition: crate::import_decide::RejectionDisposition::Skip,
                release_title: &parsed.raw_title,
                source_title: source_title.as_deref(),
                source_video,
                dest_path: Path::new(&prior.file.file_path),
                source_size,
                quality: parsed.quality.clone(),
                episode_ids: &linked_episode_ids,
                series_movie_link_id: series_movie_context
                    .map(|context| context.series_movie_link_id),
                episode_artifacts: series_movie_context
                    .map_or_default(|context| context.linked_episode_artifacts),
            },
            started_at,
        )
        .await;
    }
    let prior_additional_file = prior_additional_file.map(|prior| prior.file);
    let dest_path = match prior_additional_file.as_ref() {
        Some(prior) => PathBuf::from(&prior.file_path),
        None => additional_import_dest_path(&canonical_dest_path, parsed),
    };
    if destination_kept_for_other_profile(all_title_files, &dest_path, &profile_slot).is_some() {
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            source_video,
            source_size,
            parsed.quality.clone(),
            crate::ImportReason::DestinationOtherQualityProfile,
            destination_other_profile_message(&dest_path),
            None,
            None,
            started_at,
            None,
        )
        .await;
    }
    // The duplicate check consults `existing_files` for move-mode ownership, and
    // the caller only passes primary rows; include the prior additional row so
    // a retry is refused as a duplicate under every import mode.
    let check_existing_files = prior_additional_file
        .as_ref()
        .map_or_default(|prior| {
            let mut files = existing_files.to_vec();
            files.push(prior.clone());
            files
        });
    let existing_files = if prior_additional_file.is_some() {
        check_existing_files.as_slice()
    } else {
        existing_files
    };
    let linked_episode_artifacts = series_movie_context
        .map_or_default(|context| context.linked_episode_artifacts);
    let linked_episode_ids = series_movie_context
        .and_then(|context| context.linked_episode_id)
        .map_or_default(|episode_id| vec![episode_id.to_string()]);

    let import_mode = movie_import_mode(app, title, completed, working_file).await?;
    let check_ctx = crate::import_checks::ImportCheckContext {
        import_mode,
        source_path: source_video,
        dest_path: &dest_path,
        source_size: source_size as u64,
        parsed,
        existing_files,
        content_qualified_video: content_qualified.is_some(),
    };
    if let crate::import_checks::ImportVerdict::Reject { reason, code } =
        crate::import_checks::run_import_checks_and_report(app, &check_ctx, Some(completed), title)
            .await
    {
        let artifact_result = if code.is_duplicate_file() {
            "already_present"
        } else {
            "rejected"
        };
        // Settled before the artifact that lets a later run call it imported.
        let skip_reason = Some(
            skip_reason_for_import_check_rejection(
                app,
                import_id,
                Some(completed),
                code,
                source_video,
                &dest_path,
            )
            .await?,
        );
        let present = present_file_at_destination(
            app,
            title,
            &profile_slot,
            code,
            &dest_path,
            &PresentFileRelease {
                parsed: parsed,
                grabbed_title: source_title.as_deref(),
                announced_size_bytes: release_evidence.announced_size_bytes(),
                release_listing_json: release_evidence.release_listing_json(),
                quality_profile: &quality_profile,
                episode_ids: &linked_episode_ids,
                size_basis: crate::quality_profile::CoverageSizeBasis::single(title.runtime_minutes),
                is_filler: false,
            },
        )
        .await?;
        persist_file_import_artifact(
            app,
            import_id,
            completed,
            title.id.as_str(),
            source_video,
            "movie",
            artifact_result,
            Some(code.as_str()),
            None,
            linked_episode_artifacts,
        )
        .await?;
        let result = ImportResult {
            import_id: import_id.to_string(),
            decision: ImportDecision::Skipped,
            skip_reason,
            title_id: Some(title.id.clone()),
            source_system: Some(completed.client_type.clone()),
            source_ref: Some(completed.download_client_item_id.clone()),
            source_title: release_evidence.release_title(Some(source_video)),
            source_path: path_to_stored_string(source_video),
            dest_path: Some(path_to_stored_string(&dest_path)),
            quality: parsed.quality.clone(),
            episode_ids: linked_episode_ids.clone(),
            file_size_bytes: Some(source_size),
            link_type: None,
            error_message: Some(reason),
            release_burned: false,
            release_refused: false,
            started_at,
            completed_at: Utc::now(),
            upgrade: false,
            upgrade_previous_path: None,
            reason_code: None,
            needs_reconciliation: false,
            disc_copy_end: None,
            source_cleanup_failed: false,
            declared_extent: None,
            source_fault: None,
        };
        let result_json = scryer_codec::json::to_string(&result).ok();
        let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
        app.update_import_status_and_notify(import_id, status, result_json)
            .await?;
        if let Some(present) = present.as_ref() {
            append_present_movie_recorded_event(
                app,
                actor,
                title,
                import_id,
                completed,
                source_title.as_deref(),
                source_video,
                present,
                result.quality.clone(),
                &linked_episode_ids,
                &profile_slot,
            )
            .await?;
        }
        return Ok(result);
    }

    persist_title_folder_path_if_missing(app, title, &full_folder_path).await?;
    let destination_ownership =
        series_movie_context
            .as_ref()
            .map_or_else(ImportDestinationOwnership::title, |context| {
                ImportDestinationOwnership::series_movie(
                    context.series_movie_link_id,
                    context.linked_episode_id,
                )
            })
            .in_profile_slot(&profile_slot);
    let file_result = import_file_with_record_progress(
        app,
        import_id,
        &title.library_id,
        &title.facet,
        &destination_ownership,
        source_video,
        &dest_path,
        import_mode,
        Some(&prepared.source_snapshot),
        Some(completed),
    )
    .await?;

    let media_file_input = crate::InsertMediaFileInput {
        title_id: title.id.clone(),
        file_path: path_to_stored_string(&dest_path),
        size_bytes: file_result.size_bytes as i64,
        announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
            file_result.size_bytes as i64,
            release_evidence.announced_size_bytes(),
        ),
        role: crate::MediaFileRole::Additional,
        quality_label: parsed.quality.clone(),
        scene_name: Some(parsed.raw_title.clone()),
        release_group: parsed.release_group.clone(),
        source_type: crate::release_parser::parsed_release_source_type(parsed),
        resolution: parsed.quality.clone(),
        video_codec_parsed: parsed.video_codec,
        audio_codec_parsed: parsed.audio.as_ref().map(ToString::to_string),
        audio_channels_parsed: parsed.audio_channels.clone(),
        original_file_path: Some(path_to_stored_string(source_video)),
        grabbed_release_title: source_title.clone(),
        grabbed_at: Some(started_at.to_rfc3339()),
        edition: parsed.edition.clone(),
        release_listing_json: release_evidence.release_listing_json().map(str::to_string),
        ..Default::default()
    };
    let imported_media_file_id = file_result
        .insert_or_reuse_media_file(app, &media_file_input)
        .await?
        .media_file_id;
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
            "failed to reconcile external subtitles after additional movie import"
        );
    }
    maybe_trigger_subtitle_search(app, &title.id, &imported_media_file_id);
    persist_file_import_artifact(
        app,
        import_id,
        completed,
        title.id.as_str(),
        source_video,
        "movie",
        "imported",
        Some("additional_file"),
        Some(imported_media_file_id.as_str()),
        linked_episode_artifacts,
    )
    .await?;

    let link_type =
        finalize_import_source_cleanup(app, import_mode, &file_result, &dest_path, Some(completed))
            .await?;

    let result = ImportResult {
        import_id: import_id.to_string(),
        decision: ImportDecision::Imported,
        skip_reason: None,
        title_id: Some(title.id.clone()),
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: source_title.clone(),
        source_path: path_to_stored_string(source_video),
        dest_path: Some(path_to_stored_string(&dest_path)),
        quality: parsed.quality.clone(),
        episode_ids: linked_episode_ids.clone(),
        file_size_bytes: Some(file_result.size_bytes as i64),
        link_type: Some(link_type),
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    app.update_import_status_and_notify(import_id, ImportStatus::Completed, result_json)
        .await?;

    let _ = app
        .append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                title: title_context_snapshot(title),
                media_updates: vec![created_media_update(path_to_stored_string(&dest_path))],
                imported_count: 1,
                import_id: Some(import_id.to_string()),
                source_system: Some(completed.client_type.clone()),
                source_ref: Some(completed.download_client_item_id.clone()),
                source_title,
                source_path: Some(path_to_stored_string(source_video)),
                dest_path: Some(path_to_stored_string(&dest_path)),
                quality: parsed.quality.clone(),
                episode_ids: linked_episode_ids,
                // Single-file import, so the file's size is also the total.
                size_bytes: Some(file_result.size_bytes as i64),
                upgrade: false,
                file_placements: vec![
                    file_result.file_placement(path_to_stored_string(&dest_path)),
                ],
                profile_slot: profile_slot.clone(),
            }),
        ))
        .await;

    Ok(result)
}

/// Whether `video` is a stream file inside a disc folder: a Blu-ray clip in
/// `BDMV/STREAM`, or a title set file directly in `VIDEO_TS` or `HVDVD_TS`.
/// Judged from the path alone.
fn is_disc_folder_clip(video: &Path) -> bool {
    let named = |dir: Option<&Path>, name: &str| {
        dir.and_then(Path::file_name)
            .and_then(|found| found.to_str())
            .is_some_and(|found| found.eq_ignore_ascii_case(name))
    };
    let parent = video.parent();
    let grandparent = parent.and_then(Path::parent);
    (named(parent, "STREAM") && named(grandparent, "BDMV"))
        || named(parent, "VIDEO_TS")
        || named(parent, "HVDVD_TS")
}


/// Two different episodes is already a series: a feature with a sample or an
/// extra names no episode at all.
const MOVIE_IMPORT_EPISODE_FILE_LIMIT: usize = 2;

/// How many different episodes the download's video files name. Read without
/// the movie's context, which would never project episode numbering.
fn distinct_episode_numbered_video_files(video_files: &[ImportVideoFile]) -> usize {
    video_files
        .iter()
        .filter_map(|video| {
            let parse_path = video.parse_path();
            let stem = parse_path.file_stem()?.to_string_lossy().into_owned();
            let episode = crate::parse_release_metadata(&stem).episode?;
            let numbers = if episode.episode_numbers.is_empty() {
                episode.absolute_episode_numbers.clone()
            } else {
                episode.episode_numbers.clone()
            };
            Some(numbers.into_iter().map(move |number| (episode.season, number)))
        })
        .flatten()
        .collect::<std::collections::HashSet<_>>()
        .len()
}

/// How a movie file goes into the library: a file Scryer made in its own
/// scratch is moved; a download's file follows the library's import mode and
/// the seeding gate.
async fn movie_import_mode(
    app: &AppUseCase,
    title: &scryer_domain::Title,
    completed: &CompletedDownload,
    working_file: bool,
) -> AppResult<scryer_domain::ImportMode> {
    if working_file {
        return Ok(scryer_domain::ImportMode::Move);
    }
    crate::seeding_gate::resolve_seeding_safe_import_mode(
        app,
        Some(&title.library_id),
        &title.facet,
        Some(completed),
    )
    .await
}

#[expect(
    clippy::too_many_arguments,
    reason = "movie import keeps operational completion and release evidence as separate inputs"
)]
async fn import_movie_download(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    video_files: &[ImportVideoFile],
    started_at: chrono::DateTime<Utc>,
    runtime_sample_mode: crate::post_download_gate::RuntimeSampleValidationMode,
) -> AppResult<ImportResult> {
    let title = &app.title_for_naming(title).await;
    let largest = pick_largest_import_video_file(video_files)?;
    // Only release parsing reads the recovered name; every path below is the
    // physical file.
    let parse_video = largest.parse_path().into_owned();
    let source_video = largest.physical;
    let source_title = release_evidence.release_title(Some(&parse_video));
    let source_size = import_source_size(&source_video).await?;

    let ImportPathSettings {
        media_root,
        rename_enabled,
        rename_template,
        folder_template,
        ..
    } = resolve_import_paths(app, title).await?;

    let parsed =
        build_augmented_movie_import_metadata_for_title(&parse_video, release_evidence, title);
    let profile_slot = release_evidence.profile_slot().clone();
    let all_title_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await?;
    // Only files kept for this import's quality profile are its incumbents;
    // another profile's files are never scored against, replaced or
    // completed by it.
    let existing_files = all_title_files
        .iter()
        .filter(|file| file.role.is_primary() && file.profile_slot == profile_slot)
        .cloned()
        .collect::<Vec<_>>();
    // A disc folder is not a movie file: its largest clip can be one part of
    // the film, an extra or a decoy. When the disc names its film, a disc job
    // copies that title into one file, which this import then places;
    // otherwise the download is held as it is, for the operator to review.
    // Either way nothing in the download is moved, changed or removed.
    if !largest.working_file && is_disc_folder_clip(&source_video) {
        let quality_profile = resolve_import_quality_profile(app, title, &profile_slot).await?;
        let started = disc_import::start_disc_import(
            app,
            actor,
            title,
            import_id,
            video_files,
            &source_video,
            largest.disc_selection.as_ref(),
            &quality_profile.id,
        )
        .await?;
        let (detail, message) = started.hold();
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            parsed.quality.clone(),
            crate::post_download_gate::ImportGateReason::DiscReviewRequired,
            message.to_string(),
            None,
            None,
            started_at,
            detail.map(crate::error_reasons::disc::DiscHoldReason::code),
        )
        .await;
    }
    let import_purpose = release_evidence.purpose();
    let origin = release_evidence.import_origin();
    if import_purpose.is_additional_file() {
        return import_additional_movie_download(
            app,
            actor,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            largest.content_qualified,
            largest.disc_selection.as_ref(),
            largest.working_file,
            source_size,
            &parsed,
            &media_root,
            rename_enabled,
            &rename_template,
            &folder_template,
            None,
            None,
            &existing_files,
            &all_title_files,
            started_at,
        )
        .await;
    }
    let manual_replacement = operator_initiated_import(runtime_sample_mode);
    // A movie grab that turned out to be a season of episodes must not land
    // its largest episode as the film. The download is held as it is, with
    // nothing moved or removed; an operator can still import it by hand.
    let episode_files = distinct_episode_numbered_video_files(video_files);
    if !manual_replacement && episode_files >= MOVIE_IMPORT_EPISODE_FILE_LIMIT {
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            None,
            crate::post_download_gate::ImportGateReason::MovieDownloadHoldsEpisodes,
            format!(
                "This download holds {episode_files} episode files, not a movie. Automatic import is held; use Manual Import if it is the right content."
            ),
            None,
            None,
            started_at,
            None,
        )
        .await;
    }
    let existing_files = existing_files
        .into_iter()
        .filter(|file| file.role.is_primary())
        .collect::<Vec<_>>();
    let quality_profile = resolve_import_quality_profile(app, title, &profile_slot).await?;
    let scoring_context = app
        .resolve_canonical_scoring_context(title, &quality_profile)
        .await
        .for_profile_slot(profile_slot.clone());
    let title_scope = crate::SubmissionScope::Title;
    // A movie is one member: its own runtime, and nothing to reinterpret.
    let scope_size_basis = crate::quality_profile::CoverageSizeBasis::single(title.runtime_minutes);
    let existing_score = app
        .current_incumbent_score_for_import_scope(
            title,
            &title_scope,
            &scoring_context,
            scope_size_basis.total_runtime_minutes,
        )
        .await;
    let runtime_sample_validation = manual_aware_runtime_sample_validation(
        title
            .runtime_minutes
            .filter(|runtime_minutes| *runtime_minutes > 0)
            .map(|runtime_minutes| runtime_minutes.saturating_mul(60)),
        manual_replacement,
    );
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&title.id);
    let prepared = match crate::post_download_gate::prepare_import_candidate_with_disc_selection(
        app,
        title,
        &parsed,
        &quality_profile,
        &source_video,
        source_size,
        !existing_files.is_empty(),
        existing_score,
        false,
        runtime_sample_validation,
        largest.disc_selection.as_ref(),
        release_evidence.release_listing_json(),
        &bad_files,
        &profile_slot,
    )
    .await
    {
        Ok(prepared) => prepared,
        Err(rejection) => {
            // A band miss is held for the operator, not burned: expected
            // runtimes are estimates and legitimate outliers (extended cuts,
            // double-length specials) must stay grabbable after review.
            if rejection.requires_review() {
                return hold_replacement_for_manual_resolution(
                    app,
                    title,
                    import_id,
                    completed,
                    release_evidence,
                    &source_video,
                    source_size,
                    parsed.quality.clone(),
                    rejection.recycle_reason,
                    rejection.message.clone(),
                    rejection.declared_extent,
                    rejection.source_fault,
                    started_at,
                    rejection.blocking_rule_codes.first().map(String::as_str),
                )
                .await;
            }
            if origin.is_operator_grab() {
                return hold_replacement_for_manual_resolution(
                    app,
                    title,
                    import_id,
                    completed,
                    release_evidence,
                    &source_video,
                    source_size,
                    parsed.quality.clone(),
                    rejection.recycle_reason,
                    format!(
                        "held for manual import because the file failed {}: {}",
                        rejection.recycle_reason, rejection.message
                    ),
                    rejection.declared_extent,
                    rejection.source_fault,
                    started_at,
                    rejection.blocking_rule_codes.first().map(String::as_str),
                )
                .await;
            }
            crate::post_download_gate::reject_source_file_before_import(
                app,
                crate::domain_events::DomainEventActor::from(actor),
                title,
                source_title.as_deref().unwrap_or(""),
                &source_video,
                crate::post_download_gate::BlocklistAttribution::default(),
                None,
                &rejection,
            )
            .await;
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                &source_video,
                "movie",
                "rejected",
                rejection.skip_reason.as_ref().map(ImportSkipReason::as_str),
                None,
                &[],
            )
            .await?;
            let result = ImportResult {
                import_id: import_id.to_string(),
                decision: ImportDecision::Rejected,
                skip_reason: rejection.skip_reason.clone(),
                title_id: Some(title.id.clone()),
                source_system: Some(completed.client_type.clone()),
                source_ref: Some(completed.download_client_item_id.clone()),
                source_title: source_title.clone(),
                source_path: path_to_stored_string(&source_video),
                dest_path: None,
                quality: parsed.quality.clone(),
                episode_ids: Vec::new(),
                file_size_bytes: Some(source_size),
                link_type: None,
                error_message: Some(rejection.message),
                release_burned: true,
                release_refused: false,
                started_at,
                completed_at: Utc::now(),
                upgrade: false,
                upgrade_previous_path: None,
                reason_code: None,
                needs_reconciliation: false,
                disc_copy_end: None,
                source_cleanup_failed: false,
                declared_extent: None,
                source_fault: None,
            };
            let result_json = scryer_codec::json::to_string(&result).ok();
            let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
            app.update_import_status_and_notify(import_id, status, result_json)
                .await?;
            return Ok(result);
        }
    };
    // An operator's import of a truncated file proceeds; its result names it.
    let container_truncation = prepared.accepted.container_truncation;
    let truncation_reason =
        container_truncation.map(|_| crate::MediaReason::ProbeContainerTruncated.code());
    let truncation_extent = container_truncation.and_then(|truncation| truncation.declared_extent);

    let ext =
        import_video_destination_extension(&source_video, largest.content_qualified).to_string();
    let mut tokens = build_rename_tokens(
        title,
        &prepared.parsed,
        prepared.accepted.analysis.as_ref(),
        &ext,
    );
    tokens.insert(
        crate::library::rename::QUALITY_PROFILE_RENAME_TOKEN.to_string(),
        crate::library::rename::quality_profile_rename_token(&profile_slot, &quality_profile.name),
    );
    let rendered_filename = if rename_enabled {
        render_rename_template(&rename_template, &tokens)
    } else {
        preserved_import_filename(&source_video)
    };

    let full_folder_path =
        effective_title_folder_path(&media_root, title, &folder_template, prepared.parsed.year);
    ensure_import_title_folder_available(app, title, &full_folder_path).await?;

    let dest_path = full_folder_path.join(&rendered_filename);
    if destination_kept_for_other_profile(&all_title_files, &dest_path, &profile_slot).is_some() {
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            prepared.parsed.quality.clone(),
            crate::ImportReason::DestinationOtherQualityProfile,
            destination_other_profile_message(&dest_path),
            None,
            None,
            started_at,
            None,
        )
        .await;
    }
    let import_mode = movie_import_mode(app, title, completed, largest.working_file).await?;
    let check_ctx = crate::import_checks::ImportCheckContext {
        import_mode,
        source_path: &source_video,
        dest_path: &dest_path,
        source_size: source_size as u64,
        parsed: &prepared.parsed,
        existing_files: &existing_files,
        content_qualified_video: largest.content_qualified.is_some(),
    };
    if let crate::import_checks::ImportVerdict::Reject { reason, code } =
        crate::import_checks::run_import_checks_and_report(app, &check_ctx, Some(completed), title)
            .await
    {
        let artifact_result = if code.is_duplicate_file() {
            "already_present"
        } else {
            "rejected"
        };
        // Settled before the artifact that lets a later run call it imported.
        let skip_reason = Some(
            skip_reason_for_import_check_rejection(
                app,
                import_id,
                Some(completed),
                code,
                &source_video,
                &dest_path,
            )
            .await?,
        );
        let present = present_file_at_destination(
            app,
            title,
            &profile_slot,
            code,
            &dest_path,
            &PresentFileRelease {
                parsed: &parsed,
                grabbed_title: source_title.as_deref(),
                announced_size_bytes: release_evidence.announced_size_bytes(),
                release_listing_json: prepared.release_listing_json.as_deref(),
                quality_profile: &quality_profile,
                episode_ids: &[],
                size_basis: scope_size_basis,
                is_filler: false,
            },
        )
        .await?;
        persist_file_import_artifact(
            app,
            import_id,
            completed,
            title.id.as_str(),
            &source_video,
            "movie",
            artifact_result,
            Some(code.as_str()),
            None,
            &[],
        )
        .await?;
        let result = ImportResult {
            import_id: import_id.to_string(),
            decision: ImportDecision::Skipped,
            skip_reason,
            title_id: Some(title.id.clone()),
            source_system: Some(completed.client_type.clone()),
            source_ref: Some(completed.download_client_item_id.clone()),
            source_title: source_title.clone(),
            source_path: path_to_stored_string(&source_video),
            dest_path: Some(path_to_stored_string(&dest_path)),
            quality: prepared.parsed.quality.clone(),
            episode_ids: Vec::new(),
            file_size_bytes: Some(source_size),
            link_type: None,
            error_message: Some(reason),
            release_burned: false,
            release_refused: false,
            started_at,
            completed_at: Utc::now(),
            upgrade: false,
            upgrade_previous_path: None,
            reason_code: None,
            needs_reconciliation: false,
            disc_copy_end: None,
            source_cleanup_failed: false,
            declared_extent: None,
            source_fault: None,
        };
        let result_json = scryer_codec::json::to_string(&result).ok();
        let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
        app.update_import_status_and_notify(import_id, status, result_json)
            .await?;
        if let Some(present) = present.as_ref() {
            append_present_movie_recorded_event(
                app,
                actor,
                title,
                import_id,
                completed,
                source_title.as_deref(),
                &source_video,
                present,
                result.quality.clone(),
                &[],
                &profile_slot,
            )
            .await?;
        }
        return Ok(result);
    }

    // Replace guard: with no catalog runtime the band could not run at the gate,
    // so an automatic overwrite is measured against the incumbent file instead.
    if let Some(replaced_file) = existing_files
        .iter()
        .max_by_key(|file| file.acquisition_score.unwrap_or(0))
        && let Some(message) = crate::post_download_gate::replace_runtime_band_block(
            runtime_sample_validation,
            prepared.accepted.as_ref(),
            crate::post_download_gate::incumbent_replace_runtime_seconds([
                replaced_file.duration_seconds
            ]),
        )
    {
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            prepared.parsed.quality.clone(),
            crate::post_download_gate::ImportGateReason::ReplaceBlockedRuntimeMismatch,
            message,
            None,
            None,
            started_at,
            None,
        )
        .await;
    }

    // **The one import decision**: subject, landed score, truth
    // verdict and admission in one call, over the same incumbents and the same
    // comparator the grab path consulted. This used to be a bare
    // `new_score > old_score` against a stored `acquisition_score`, and — until
    // `decide_import` made it unrepresentable — a *refused* admission here fell
    // straight through to the first-import insert below, writing a second
    // primary file for the movie it had just refused.
    let decision_input = crate::import_decide::ImportDecisionInput {
        title,
        scoring_context: &scoring_context,
        scope: &title_scope,
        scope_size_basis,
        // The announced half of the evidence: the parse as it came off the
        // release name. `prepared.parsed` already carries the probe's findings,
        // so passing it would make both scoring passes identical.
        parsed: &parsed,
        accepted: prepared.accepted.as_ref(),
        prior_rescore_changes: &prepared.rescore_changes,
        release_listing_json: prepared.release_listing_json.as_deref(),
        landed_size_bytes: source_size,
        announced_size_bytes: release_evidence.announced_size_bytes(),
        is_filler: false,
        origin,
        operator_intent: manual_replacement,
        incumbent_rows: crate::import_decide::IncumbentRows::Title(&existing_files),
        scope_label: "this title",
    };
    let plan = match crate::import_decide::decide_import(app, &decision_input).await {
        crate::import_decide::ImportDecisionOutcome::Admit(plan) => plan,
        crate::import_decide::ImportDecisionOutcome::Reject {
            rejection,
            disposition,
            better_library_copy,
            // A film is one file: the archival cap holds it for the operator.
            capped_library_copy: _,
            blocklist,
        } => {
            let (rejection, disposition, blocklist) = refusal_against_own_placed_file(
                app,
                import_id,
                completed,
                &source_video,
                "this title",
                better_library_copy.as_ref(),
                (rejection, disposition, blocklist),
            )
            .await?;
            return carry_out_import_rejection(
                app,
                actor,
                title,
                import_id,
                completed,
                ImportRejectionContext {
                    rejection,
                    disposition,
                    blocklist,
                    release_title: &prepared.parsed.raw_title,
                    source_title: source_title.as_deref(),
                    source_video: &source_video,
                    dest_path: &dest_path,
                    source_size,
                    quality: prepared.parsed.quality.clone(),
                    episode_ids: &[],
                    series_movie_link_id: None,
                    episode_artifacts: &[],
                },
                started_at,
            )
            .await;
        }
    };
    // A file an earlier pass of this same download placed is never an
    // incumbent to replace, whatever its bytes are now.
    if let crate::import_decide::SupersededIncumbents::Title(superseded) = &plan.superseded
        && !superseded.is_empty()
    {
        let placed_files = DownloadPlacedFiles::load(app, import_id, Some(completed)).await?;
        if let Some(own) = superseded.iter().find(|file| {
            placed_files.placed_incumbent(Some(completed), &source_video, &file.id)
        }) {
            return carry_out_import_rejection(
                app,
                actor,
                title,
                import_id,
                completed,
                ImportRejectionContext {
                    blocklist: None,
                    rejection: crate::import_decide::placed_by_this_download_rejection(
                        "this title",
                        &own.file_path,
                    ),
                    disposition: crate::import_decide::RejectionDisposition::Skip,
                    release_title: &prepared.parsed.raw_title,
                    source_title: source_title.as_deref(),
                    source_video: &source_video,
                    dest_path: &dest_path,
                    source_size,
                    quality: prepared.parsed.quality.clone(),
                    episode_ids: &[],
                    series_movie_link_id: None,
                    episode_artifacts: &[],
                },
                started_at,
            )
            .await;
        }
    }
    // A source that ties with its own earlier import is not an upgrade.
    // Replacing it would recycle the library copy and write the same bytes
    // again on every retried pass. Every superseded file is compared, and one
    // that could not be compared is never replaced.
    let superseded_identity = match &plan.superseded {
        crate::import_decide::SupersededIncumbents::Title(superseded) => {
            crate::upgrade::superseded_source_identity(
                superseded.iter().collect(),
                &source_video,
                source_size,
                crate::import_checks::verification_disk_depth(app),
                |_| true,
            )
            .await
        }
        _ => crate::upgrade::SupersededSourceIdentity::NoneIdentical,
    };
    if let crate::upgrade::SupersededSourceIdentity::Undecided(existing_file) = superseded_identity
    {
        return Err(crate::upgrade::incumbent_identity_undecided_error(
            existing_file,
            &source_video,
        ));
    }
    if let crate::upgrade::SupersededSourceIdentity::Identical(existing_file) = superseded_identity
    {
        let present = present_episode_file(
            app,
            title,
            existing_file,
            &PresentFileRelease {
                parsed: &parsed,
                grabbed_title: source_title.as_deref(),
                announced_size_bytes: release_evidence.announced_size_bytes(),
                release_listing_json: prepared.release_listing_json.as_deref(),
                quality_profile: &quality_profile,
                episode_ids: &[],
                size_basis: scope_size_basis,
                is_filler: false,
            },
        )
        .await?;
        let result = carry_out_import_rejection(
            app,
            actor,
            title,
            import_id,
            completed,
            ImportRejectionContext {
                rejection: crate::import_decide::identical_incumbent_rejection(
                    "this title",
                    &existing_file.file_path,
                ),
                disposition: crate::import_decide::RejectionDisposition::Skip,
                blocklist: None,
                release_title: &prepared.parsed.raw_title,
                source_title: source_title.as_deref(),
                source_video: &source_video,
                dest_path: &PathBuf::from(&existing_file.file_path),
                source_size,
                quality: prepared.parsed.quality.clone(),
                episode_ids: &[],
                series_movie_link_id: None,
                episode_artifacts: &[],
            },
            started_at,
        )
        .await?;
        append_present_movie_recorded_event(
            app,
            actor,
            title,
            import_id,
            completed,
            source_title.as_deref(),
            &source_video,
            &present,
            result.quality.clone(),
            &[],
            &profile_slot,
        )
        .await?;
        return Ok(result);
    }
    if let Some(directive) = plan.blocklist_after_import.as_ref() {
        tracing::info!(title_id = %title.id, code = directive.code.code(), "{}", directive.reason);
        crate::post_download_gate::blocklist_release_for_title(
            app,
            title,
            &prepared.parsed.raw_title,
            Some(directive.reason.clone()),
        )
        .await;
    }
    let new_score = plan.score;

    if let crate::import_decide::SupersededIncumbents::Title(superseded) = &plan.superseded
        && let Some(existing_file) = superseded.first()
    {
        let old_score = plan.previous_best_score;
        let old_file_recycle_context =
            crate::upgrade::resolve_old_file_recycle_context(app, title, existing_file).await?;

        persist_title_folder_path_if_missing(app, title, &full_folder_path).await?;
        match crate::upgrade::execute_upgrade(
            app,
            actor,
            import_id,
            title,
            existing_file,
            &profile_slot,
            &source_video,
            &dest_path,
            &prepared,
            plan.parsed.quality.as_deref(),
            new_score,
            old_score,
            plan.scoring_log.clone(),
            &[],
            &[],
            Some(&media_root),
            Some(old_file_recycle_context.media_root.as_str()),
            &old_file_recycle_context.recycle_config,
            import_mode,
            release_evidence.announced_size_bytes(),
            Some(completed),
            &bad_files,
        )
        .await
        {
            Ok(crate::upgrade::UpgradeResult::Upgraded(outcome)) => {
                persist_file_import_artifact(
                    app,
                    import_id,
                    completed,
                    title.id.as_str(),
                    &source_video,
                    "movie",
                    "imported",
                    Some("upgrade"),
                    Some(&outcome.new_file_id),
                    &[],
                )
                .await?;
                crate::upgrade::finalize_upgrade_source_cleanup(app, &outcome, Some(completed))
                    .await?;
                let result = ImportResult {
                    import_id: import_id.to_string(),
                    decision: ImportDecision::Imported,
                    skip_reason: None,
                    title_id: Some(title.id.clone()),
                    source_system: Some(completed.client_type.clone()),
                    source_ref: Some(completed.download_client_item_id.clone()),
                    source_title: source_title.clone(),
                    source_path: path_to_stored_string(&source_video),
                    dest_path: Some(path_to_stored_string(&dest_path)),
                    quality: prepared.parsed.quality.clone(),
                    episode_ids: Vec::new(),
                    file_size_bytes: Some(source_size),
                    link_type: (import_mode == scryer_domain::ImportMode::Move)
                        .then_some(scryer_domain::ImportStrategy::Move),
                    error_message: None,
                    release_burned: false,
                    release_refused: false,
                    started_at,
                    completed_at: Utc::now(),
                    upgrade: true,
                    upgrade_previous_path: outcome.previous_path.clone(),
                    reason_code: truncation_reason.map(str::to_string),
                    needs_reconciliation: false,
                    disc_copy_end: None,
                    source_cleanup_failed: false,
                    declared_extent: truncation_extent,
                    source_fault: None,
                };
                tracing::info!(
                    title = %title.name,
                    old_score = outcome.old_score,
                    new_score = outcome.new_score,
                    "movie file upgraded"
                );
                mark_wanted_completed_in_slot(app, &title.id, None, &profile_slot, true).await;
                let result_json = scryer_codec::json::to_string(&result).ok();
                app.update_import_status_and_notify(
                    import_id,
                    ImportStatus::Completed,
                    result_json,
                )
                .await?;
                let _ = app
                    .append_domain_event(new_title_domain_event(
                        actor,
                        title,
                        DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                            title: title_context_snapshot(title),
                            media_updates: crate::upgrade::upgrade_media_updates(
                                outcome.previous_path.as_deref(),
                                &outcome.final_path_string,
                            ),
                            imported_count: 1,
                            import_id: Some(import_id.to_string()),
                            source_system: Some(completed.client_type.clone()),
                            source_ref: Some(completed.download_client_item_id.clone()),
                            source_title,
                            source_path: Some(path_to_stored_string(&source_video)),
                            dest_path: Some(path_to_stored_string(&dest_path)),
                            quality: prepared.parsed.quality.clone(),
                            episode_ids: Vec::new(),
                            // Single-file import, so the file's size is also the total.
                            size_bytes: Some(outcome.new_size_bytes),
                            upgrade: true,
                            file_placements: vec![outcome.placement.clone()],
                            profile_slot: profile_slot.clone(),
                        }),
                    ))
                    .await;
                return Ok(result);
            }
            Ok(crate::upgrade::UpgradeResult::Rejected(rejection)) => {
                // The transfer itself failed a safety check; nothing was judged
                // about the release, so it is held rather than burned.
                return carry_out_import_rejection(
                    app,
                    actor,
                    title,
                    import_id,
                    completed,
                    ImportRejectionContext {
                        rejection,
                        disposition: crate::import_decide::RejectionDisposition::Hold,
                        blocklist: None,
                        release_title: &prepared.parsed.raw_title,
                        source_title: source_title.as_deref(),
                        source_video: &source_video,
                        dest_path: &dest_path,
                        source_size,
                        quality: prepared.parsed.quality.clone(),
                        episode_ids: &[],
                        series_movie_link_id: None,
                        episode_artifacts: &[],
                    },
                    started_at,
                )
                .await;
            }
            Err(err) => {
                tracing::error!(error = %err, "movie upgrade failed; keeping the existing file");
                return Err(upgrade_preparation_failed(err));
            }
        }
    }

    persist_title_folder_path_if_missing(app, title, &full_folder_path).await?;
    let destination_ownership = ImportDestinationOwnership::title().in_profile_slot(&profile_slot);
    let file_result = import_file_with_record_progress(
        app,
        import_id,
        &title.library_id,
        &title.facet,
        &destination_ownership,
        &source_video,
        &dest_path,
        import_mode,
        Some(&prepared.source_snapshot),
        Some(completed),
    )
    .await?;

    // The persisted bar must be the score of the bytes that actually landed
    // (I7), and the transfer can change the size. Same context, same pipeline,
    // one number different — no second profile resolution.
    let post_download_score =
        crate::import_decide::rescore_landed_size(&decision_input, file_result.size_bytes as i64);
    let acq_score = post_download_score.score;

    let media_file_input = crate::InsertMediaFileInput {
        title_id: title.id.clone(),
        file_path: path_to_stored_string(&dest_path),
        size_bytes: file_result.size_bytes as i64,
        announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
            file_result.size_bytes as i64,
            release_evidence.announced_size_bytes(),
        ),
        quality_label: post_download_score.parsed.quality.clone(),
        scene_name: Some(prepared.parsed.raw_title.clone()),
        release_group: post_download_score.parsed.release_group.clone(),
        source_type: crate::release_parser::parsed_release_source_type(&post_download_score.parsed),
        resolution: post_download_score.parsed.quality.clone(),
        video_codec_parsed: post_download_score.parsed.video_codec,
        audio_codec_parsed: post_download_score
            .parsed
            .audio
            .as_ref()
            .map(ToString::to_string),
        audio_channels_parsed: post_download_score.parsed.audio_channels.clone(),
        original_file_path: Some(path_to_stored_string(source_video.clone())),
        grabbed_release_title: source_title.clone(),
        grabbed_at: Some(started_at.to_rfc3339()),
        acquisition_score: Some(acq_score),
        scoring_log: post_download_score.scoring_log.clone(),
        release_listing_json: prepared.release_listing_json.clone(),
        ..Default::default()
    };
    let imported_media_file_id = match file_result
        .insert_or_reuse_media_file(app, &media_file_input)
        .await
    {
        Ok(persistence) => {
            let file_id = persistence.media_file_id;
            crate::post_download_gate::persist_media_analysis_result(
                &app.services.library.media_files,
                &file_id,
                prepared.accepted.as_ref(),
            )
            .await?;
            if let Err(error) = crate::subtitles::reconcile_external_subtitles_for_media_file(
                app, &title.id, &file_id, None, &dest_path,
            )
            .await
            {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    file_id = %file_id,
                    dest_path = %dest_path.display(),
                    "failed to reconcile external subtitles after import"
                );
            }
            maybe_trigger_subtitle_search(app, &title.id, &file_id);
            Some(file_id)
        }
        Err(err) => {
            tracing::warn!(
                error = %err,
                title_id = %title.id,
                dest_path = %dest_path.display(),
                "failed to insert media_files record (import will still succeed)"
            );
            // A placed source went back where it came from, so nothing was
            // imported.
            if import_mode == scryer_domain::ImportMode::Move || file_result.placed_the_source() {
                return Err(AppError::Repository(format!(
                    "move import source cleanup blocked because media file insert failed: {err}"
                )));
            }
            None
        }
    };

    // Written after the media file exists so the sidecar can carry the
    // analysis of the bytes that actually landed, rather than describing a
    // file nothing has looked at yet.
    write_imported_media_nfo(
        app,
        title,
        &dest_path,
        imported_media_file_id.as_deref(),
        ImportedSidecar::Movie,
        None,
    )
    .await;

    persist_file_import_artifact(
        app,
        import_id,
        completed,
        title.id.as_str(),
        &source_video,
        "movie",
        "imported",
        None,
        imported_media_file_id.as_deref(),
        &[],
    )
    .await?;

    let link_type =
        finalize_import_source_cleanup(app, import_mode, &file_result, &dest_path, Some(completed))
            .await?;

    let collection = Collection {
        id: Id::new().0,
        title_id: title.id.clone(),
        collection_type: CollectionType::Movie,
        collection_index: "1".to_string(),
        label: prepared.parsed.quality.clone(),
        ordered_path: Some(path_to_stored_string(&dest_path)),
        narrative_order: None,
        first_episode_number: None,
        last_episode_number: None,
        monitored: true,
        created_at: Utc::now(),
    };
    if let Err(err) = app
        .services
        .catalog
        .shows
        .create_collection(collection)
        .await
    {
        tracing::warn!(
            error = %err,
            title_id = %title.id,
            "failed to create collection record"
        );
    }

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
            .find(|e| e.source == "imdb")
            .map(|e| e.value.clone()),
        tvdb_id: title
            .external_ids
            .iter()
            .find(|e| e.source == "tvdb")
            .map(|e| e.value.clone()),
        season: None,
        episode: None,
        quality: prepared.parsed.quality.clone(),
    });

    mark_wanted_completed_in_slot(app, &title.id, None, &profile_slot, true).await;

    if let Some(file_id) = imported_media_file_id.as_deref() {
        film_link::follow_film_file_into_paired_title(app, actor, import_id, title, file_id)
            .await;
    }

    let result = ImportResult {
        import_id: import_id.to_string(),
        decision: ImportDecision::Imported,
        skip_reason: None,
        title_id: Some(title.id.clone()),
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: source_title.clone(),
        source_path: path_to_stored_string(&source_video),
        dest_path: Some(path_to_stored_string(&dest_path)),
        quality: prepared.parsed.quality.clone(),
        episode_ids: Vec::new(),
        file_size_bytes: Some(file_result.size_bytes as i64),
        link_type: Some(link_type),
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: truncation_reason.map(str::to_string),
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: truncation_extent,
        source_fault: None,
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    app.update_import_status_and_notify(import_id, ImportStatus::Completed, result_json)
        .await?;

    let _ = app
        .append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                title: title_context_snapshot(title),
                media_updates: vec![created_media_update(path_to_stored_string(&dest_path))],
                imported_count: 1,
                import_id: Some(import_id.to_string()),
                source_system: Some(completed.client_type.clone()),
                source_ref: Some(completed.download_client_item_id.clone()),
                source_title,
                source_path: Some(path_to_stored_string(&source_video)),
                dest_path: Some(path_to_stored_string(&dest_path)),
                quality: prepared.parsed.quality.clone(),
                episode_ids: Vec::new(),
                // Single-file import, so the file's size is also the total.
                size_bytes: Some(file_result.size_bytes as i64),
                upgrade: false,
                file_placements: vec![
                    file_result.file_placement(path_to_stored_string(&dest_path)),
                ],
                profile_slot: profile_slot.clone(),
            }),
        ))
        .await;

    Ok(result)
}
// ---------------------------------------------------------------------------
// Series movie import: movie-shaped item stored inside the owning series
// ---------------------------------------------------------------------------

#[expect(
    clippy::too_many_arguments,
    reason = "series movie imports coordinate title, source, and link state in a single workflow step"
)]
async fn import_series_movie_download(
    app: &AppUseCase,
    actor: &User,
    title: &scryer_domain::Title,
    import_id: &str,
    completed: &CompletedDownload,
    release_evidence: &ReleaseEvidence,
    video_files: &[ImportVideoFile],
    started_at: chrono::DateTime<Utc>,
    series_movie_link_id: &str,
    runtime_sample_mode: crate::post_download_gate::RuntimeSampleValidationMode,
) -> AppResult<ImportResult> {
    let link = match app
        .services
        .catalog
        .shows
        .get_series_movie_link_by_id(series_movie_link_id)
        .await?
    {
        Some(link) if link.series_title_id == title.id => link,
        Some(_) => {
            let result = ImportResult {
                decision: ImportDecision::Failed,
                skip_reason: None,
                title_id: Some(title.id.clone()),
                error_message: Some(format!(
                    "series movie link {series_movie_link_id} does not belong to title {}",
                    title.id
                )),
                release_burned: false,
                release_refused: false,
                ..base_completed_import_result(import_id, completed, release_evidence, started_at)
            };
            let result_json = scryer_codec::json::to_string(&result).ok();
            let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
            app.update_import_status_and_notify(import_id, status, result_json)
                .await?;
            return Ok(result);
        }
        None => {
            let result = ImportResult {
                decision: ImportDecision::Failed,
                skip_reason: None,
                title_id: Some(title.id.clone()),
                error_message: Some(format!(
                    "series movie link {series_movie_link_id} not found"
                )),
                release_burned: false,
                release_refused: false,
                ..base_completed_import_result(import_id, completed, release_evidence, started_at)
            };
            let result_json = scryer_codec::json::to_string(&result).ok();
            let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
            app.update_import_status_and_notify(import_id, status, result_json)
                .await?;
            return Ok(result);
        }
    };
    let movie = &link.movie;
    let title = &app.title_for_naming(title).await;

    let largest = pick_largest_import_video_file(video_files)?;
    // Only release parsing reads the recovered name; every path below is the
    // physical file.
    let parse_video = largest.parse_path().into_owned();
    let source_video = largest.physical;
    let source_title = release_evidence.release_title(Some(&parse_video));
    let source_size = import_source_size(&source_video).await?;

    let ImportPathSettings {
        media_root,
        rename_enabled,
        rename_template,
        folder_template,
        season_folder_template,
        specials_folder_template,
    } = resolve_import_paths(app, title).await?;

    // A series movie is searched and grabbed under the movie's identity
    // (`series_movie_search_title` swaps in the movie's name, facet, year and
    // ids), so the import parse must use that same identity for parity.
    let search_title = crate::acquisition_release_search::series_movie_search_title(title, &link);
    let parsed = build_augmented_movie_import_metadata_for_title(
        &parse_video,
        release_evidence,
        &search_title,
    );

    let ext = import_video_destination_extension(&source_video, largest.content_qualified).to_string();
    let profile_slot = release_evidence.profile_slot().clone();
    // An added profile's copy carries the profile's name in its fixed file
    // name; its profile is resolved once here and reused for scoring below.
    let added_quality_profile = if profile_slot.is_main() {
        None
    } else {
        Some(resolve_import_quality_profile(app, title, &profile_slot).await?)
    };

    let linked_episode = resolve_series_movie_linked_episode(app, title, &link).await?;
    // The resolved episode, not `link.linked_episode_id`, is this import's episode
    // everywhere below: when the fallback identified the special, the file must be
    // mapped, owned and promoted against it exactly as a real link would be.
    let linked_episode_id = linked_episode.as_ref().map(|episode| episode.id.clone());
    let linked_episode_ids = linked_episode
        .as_ref()
        .map_or_default(|episode| vec![episode.id.clone()]);
    let linked_episode_artifacts = linked_episode.iter().cloned().collect::<Vec<_>>();
    let season_episode = linked_episode
        .as_ref()
        .and_then(series_movie_season_episode_token);
    let rendered_filename = if rename_enabled {
        sanitize_filesystem_component(&series_movie_import_filename_for_profile(
            &title.name,
            season_episode.as_deref(),
            &movie.title,
            added_quality_profile.as_ref().map(|profile| profile.name.as_str()),
            &ext,
        ))
    } else {
        preserved_import_filename(&source_video)
    };

    let full_folder_path = effective_title_folder_path(&media_root, title, &folder_template, None);
    ensure_import_title_folder_available(app, title, &full_folder_path).await?;
    let use_season_folders = app.resolve_use_season_folders(title).await?;
    let dest_path = episodic_import_parent_path(
        title,
        use_season_folders,
        &full_folder_path,
        &season_folder_template,
        &specials_folder_template,
        0,
        None,
    )
    .join(&rendered_filename);

    // Pre-import checks (same as movie import)
    let all_title_files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await?;
    // Only this import's own quality profile's files are its incumbents.
    let existing_files = all_title_files
        .iter()
        .filter(|file| file.profile_slot == profile_slot)
        .cloned()
        .collect::<Vec<_>>();
    let series_movie_files: Vec<_> = existing_files
        .iter()
        .filter(|file| file.file_path == path_to_stored_string(&dest_path))
        .cloned()
        .collect();
    // What actually occupies this link, wherever it lives. The path-scoped list
    // above only ever sees a file already sitting at the name this import would
    // write; every other incumbent — rename disabled, a changed template, a
    // container change — was invisible to the gate that has to displace it.
    let series_movie_link_files: Vec<_> = existing_files
        .iter()
        .filter(|file| {
            file.role.is_primary()
                && file
                    .series_movie_link_ids
                    .iter()
                    .any(|link_id| link_id == series_movie_link_id)
        })
        .cloned()
        .collect();
    // A disc folder is not a movie file: its largest clip can be one part of
    // the film, an extra or a decoy. When the disc names its film, a disc job
    // copies that title into one file, which this import then places;
    // otherwise the download is held as it is, for the operator to review.
    // Either way nothing in the download is moved, changed or removed.
    if !largest.working_file && is_disc_folder_clip(&source_video) {
        let quality_profile = resolve_import_quality_profile(app, title, &profile_slot).await?;
        let started = disc_import::start_disc_import(
            app,
            actor,
            title,
            import_id,
            video_files,
            &source_video,
            largest.disc_selection.as_ref(),
            &quality_profile.id,
        )
        .await?;
        let (detail, message) = started.hold();
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            parsed.quality.clone(),
            crate::post_download_gate::ImportGateReason::DiscReviewRequired,
            message.to_string(),
            None,
            None,
            started_at,
            detail.map(crate::error_reasons::disc::DiscHoldReason::code),
        )
        .await;
    }
    let import_purpose = release_evidence.purpose();
    let origin = release_evidence.import_origin();
    if import_purpose.is_additional_file() {
        return import_additional_movie_download(
            app,
            actor,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            largest.content_qualified,
            largest.disc_selection.as_ref(),
            largest.working_file,
            source_size,
            &parsed,
            &media_root,
            rename_enabled,
            &rename_template,
            &folder_template,
            Some(&dest_path),
            Some(SeriesMovieAdditionalImportContext {
                series_movie_link_id,
                linked_episode_id: linked_episode_id.as_deref(),
                linked_episode_artifacts: &linked_episode_artifacts,
            }),
            &series_movie_files,
            &all_title_files,
            started_at,
        )
        .await;
    }
    if destination_kept_for_other_profile(&all_title_files, &dest_path, &profile_slot).is_some() {
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            parsed.quality.clone(),
            crate::ImportReason::DestinationOtherQualityProfile,
            destination_other_profile_message(&dest_path),
            None,
            None,
            started_at,
            None,
        )
        .await;
    }
    let manual_replacement = operator_initiated_import(runtime_sample_mode);
    let quality_profile = match added_quality_profile {
        Some(profile) => profile,
        None => resolve_import_quality_profile(app, title, &profile_slot).await?,
    };
    let scoring_context = app
        .resolve_canonical_scoring_context(title, &quality_profile)
        .await
        .for_profile_slot(profile_slot.clone());
    let link_scope = crate::SubmissionScope::SeriesMovie {
        series_movie_link_id: series_movie_link_id.to_string(),
    };
    // The linked movie is one member; see the title path above.
    let scope_size_basis = crate::quality_profile::CoverageSizeBasis::single(movie.runtime_minutes);
    let existing_score = app
        .current_incumbent_score_for_import_scope(
            title,
            &link_scope,
            &scoring_context,
            scope_size_basis.total_runtime_minutes,
        )
        .await;
    // No fallback to the owning series runtime: a 24-minute parent episode
    // expectation would put every normal-length linked film outside the band.
    // An unknown movie runtime means the band cannot run (permissive); the
    // incumbent replace guard still protects replacements.
    let runtime_sample_validation = manual_aware_runtime_sample_validation(
        movie
            .runtime_minutes
            .filter(|runtime_minutes| *runtime_minutes > 0)
            .map(|runtime_minutes| runtime_minutes.saturating_mul(60)),
        manual_replacement,
    );
    let bad_files = crate::post_download_gate::TitleBadFiles::for_title(&title.id);
    let prepared = match crate::post_download_gate::prepare_import_candidate(
        app,
        title,
        &parsed,
        &quality_profile,
        &source_video,
        source_size,
        !series_movie_link_files.is_empty(),
        existing_score,
        false,
        runtime_sample_validation,
        release_evidence.release_listing_json(),
        &bad_files,
        &profile_slot,
    )
    .await
    {
        Ok(prepared) => prepared,
        Err(rejection) => {
            // A band miss is held for the operator, not burned: expected
            // runtimes are estimates and legitimate outliers (extended cuts,
            // double-length specials) must stay grabbable after review.
            if rejection.requires_review() {
                return hold_replacement_for_manual_resolution(
                    app,
                    title,
                    import_id,
                    completed,
                    release_evidence,
                    &source_video,
                    source_size,
                    parsed.quality.clone(),
                    rejection.recycle_reason,
                    rejection.message.clone(),
                    rejection.declared_extent,
                    rejection.source_fault,
                    started_at,
                    rejection.blocking_rule_codes.first().map(String::as_str),
                )
                .await;
            }
            if origin.is_operator_grab() {
                return hold_replacement_for_manual_resolution(
                    app,
                    title,
                    import_id,
                    completed,
                    release_evidence,
                    &source_video,
                    source_size,
                    parsed.quality.clone(),
                    rejection.recycle_reason,
                    format!(
                        "held for manual import because the file failed {}: {}",
                        rejection.recycle_reason, rejection.message
                    ),
                    rejection.declared_extent,
                    rejection.source_fault,
                    started_at,
                    rejection.blocking_rule_codes.first().map(String::as_str),
                )
                .await;
            }
            crate::post_download_gate::reject_source_file_before_import(
                app,
                crate::domain_events::DomainEventActor::from(actor),
                title,
                source_title.as_deref().unwrap_or(""),
                &source_video,
                crate::post_download_gate::BlocklistAttribution {
                    series_movie_link_id: Some(series_movie_link_id),
                    ..Default::default()
                },
                None,
                &rejection,
            )
            .await;
            persist_file_import_artifact(
                app,
                import_id,
                completed,
                title.id.as_str(),
                &source_video,
                "movie",
                "rejected",
                rejection.skip_reason.as_ref().map(ImportSkipReason::as_str),
                None,
                &[],
            )
            .await?;
            let result = ImportResult {
                import_id: import_id.to_string(),
                decision: ImportDecision::Rejected,
                skip_reason: rejection.skip_reason.clone(),
                title_id: Some(title.id.clone()),
                source_system: Some(completed.client_type.clone()),
                source_ref: Some(completed.download_client_item_id.clone()),
                source_title: source_title.clone(),
                source_path: path_to_stored_string(&source_video),
                dest_path: Some(path_to_stored_string(&dest_path)),
                quality: parsed.quality.clone(),
                episode_ids: Vec::new(),
                file_size_bytes: Some(source_size),
                link_type: None,
                error_message: Some(rejection.message),
                release_burned: true,
                release_refused: false,
                started_at,
                completed_at: Utc::now(),
                upgrade: false,
                upgrade_previous_path: None,
                reason_code: None,
                needs_reconciliation: false,
                disc_copy_end: None,
                source_cleanup_failed: false,
                declared_extent: None,
                source_fault: None,
            };
            let result_json = scryer_codec::json::to_string(&result).ok();
            app.update_import_status_and_notify(import_id, ImportStatus::Skipped, result_json)
                .await?;
            return Ok(result);
        }
    };

    // Replace guard: with no catalog runtime the band could not run at the gate,
    // so an automatic overwrite is measured against the incumbent file instead.
    if let Some(replaced_file) = series_movie_link_files
        .iter()
        .max_by_key(|file| file.acquisition_score.unwrap_or(0))
        && let Some(message) = crate::post_download_gate::replace_runtime_band_block(
            runtime_sample_validation,
            prepared.accepted.as_ref(),
            crate::post_download_gate::incumbent_replace_runtime_seconds([
                replaced_file.duration_seconds
            ]),
        )
    {
        return hold_replacement_for_manual_resolution(
            app,
            title,
            import_id,
            completed,
            release_evidence,
            &source_video,
            source_size,
            prepared.parsed.quality.clone(),
            crate::post_download_gate::ImportGateReason::ReplaceBlockedRuntimeMismatch,
            message,
            None,
            None,
            started_at,
            None,
        )
        .await;
    }

    // Upgrade check: if there's an existing file for this series movie, score and compare.
    let import_mode = crate::seeding_gate::resolve_seeding_safe_import_mode(
        app,
        Some(&title.library_id),
        &title.facet,
        Some(completed),
    )
    .await?;

    // **The one import decision**. A linked movie is a scope like
    // any other; hand-rolling its comparison is what let it disagree with the
    // grab that fetched the file.
    let decision_input = crate::import_decide::ImportDecisionInput {
        title,
        scoring_context: &scoring_context,
        scope: &link_scope,
        scope_size_basis,
        // The announced half of the evidence; see the title path above.
        parsed: &parsed,
        accepted: prepared.accepted.as_ref(),
        prior_rescore_changes: &prepared.rescore_changes,
        release_listing_json: prepared.release_listing_json.as_deref(),
        landed_size_bytes: source_size,
        announced_size_bytes: release_evidence.announced_size_bytes(),
        is_filler: false,
        origin,
        operator_intent: manual_replacement,
        // Every primary file of the title, not the handful that happen to sit at
        // this import's destination path: the subject holds *every* file linked
        // to this series-movie link, wherever it lives, so a path filter here
        // used to leave the lookup empty and panic.
        incumbent_rows: crate::import_decide::IncumbentRows::Title(&existing_files),
        scope_label: "this series-movie link",
    };
    let plan = match crate::import_decide::decide_import(app, &decision_input).await {
        crate::import_decide::ImportDecisionOutcome::Admit(plan) => plan,
        crate::import_decide::ImportDecisionOutcome::Reject {
            rejection,
            disposition,
            better_library_copy,
            // A film is one file: the archival cap holds it for the operator.
            capped_library_copy: _,
            blocklist,
        } => {
            let (rejection, disposition, blocklist) = refusal_against_own_placed_file(
                app,
                import_id,
                completed,
                &source_video,
                "this series-movie link",
                better_library_copy.as_ref(),
                (rejection, disposition, blocklist),
            )
            .await?;
            return carry_out_import_rejection(
                app,
                actor,
                title,
                import_id,
                completed,
                ImportRejectionContext {
                    rejection,
                    disposition,
                    blocklist,
                    release_title: &prepared.parsed.raw_title,
                    source_title: source_title.as_deref(),
                    source_video: &source_video,
                    dest_path: &dest_path,
                    source_size,
                    quality: prepared.parsed.quality.clone(),
                    episode_ids: &linked_episode_ids,
                    series_movie_link_id: Some(series_movie_link_id),
                    episode_artifacts: &linked_episode_artifacts,
                },
                started_at,
            )
            .await;
        }
    };
    // Same guards as the title path: a file this download placed is never
    // replaced, and identical bytes are never an upgrade.
    if let crate::import_decide::SupersededIncumbents::Title(superseded) = &plan.superseded
        && !superseded.is_empty()
    {
        let placed_files = DownloadPlacedFiles::load(app, import_id, Some(completed)).await?;
        if let Some(own) = superseded.iter().find(|file| {
            placed_files.placed_incumbent(Some(completed), &source_video, &file.id)
        }) {
            return carry_out_import_rejection(
                app,
                actor,
                title,
                import_id,
                completed,
                ImportRejectionContext {
                    blocklist: None,
                    rejection: crate::import_decide::placed_by_this_download_rejection(
                        "this series-movie link",
                        &own.file_path,
                    ),
                    disposition: crate::import_decide::RejectionDisposition::Skip,
                    release_title: &prepared.parsed.raw_title,
                    source_title: source_title.as_deref(),
                    source_video: &source_video,
                    dest_path: &dest_path,
                    source_size,
                    quality: prepared.parsed.quality.clone(),
                    episode_ids: &linked_episode_ids,
                    series_movie_link_id: Some(series_movie_link_id),
                    episode_artifacts: &linked_episode_artifacts,
                },
                started_at,
            )
            .await;
        }
    }
    let superseded_identity = match &plan.superseded {
        crate::import_decide::SupersededIncumbents::Title(superseded) => {
            crate::upgrade::superseded_source_identity(
                superseded.iter().collect(),
                &source_video,
                source_size,
                crate::import_checks::verification_disk_depth(app),
                |_| true,
            )
            .await
        }
        _ => crate::upgrade::SupersededSourceIdentity::NoneIdentical,
    };
    if let crate::upgrade::SupersededSourceIdentity::Undecided(existing_file) = superseded_identity
    {
        return Err(crate::upgrade::incumbent_identity_undecided_error(
            existing_file,
            &source_video,
        ));
    }
    if let crate::upgrade::SupersededSourceIdentity::Identical(existing_file) = superseded_identity
    {
        let present = present_episode_file(
            app,
            title,
            existing_file,
            &PresentFileRelease {
                parsed: &parsed,
                grabbed_title: source_title.as_deref(),
                announced_size_bytes: release_evidence.announced_size_bytes(),
                release_listing_json: prepared.release_listing_json.as_deref(),
                quality_profile: &quality_profile,
                episode_ids: &linked_episode_ids,
                size_basis: scope_size_basis,
                is_filler: false,
            },
        )
        .await?;
        let result = carry_out_import_rejection(
            app,
            actor,
            title,
            import_id,
            completed,
            ImportRejectionContext {
                rejection: crate::import_decide::identical_incumbent_rejection(
                    "this series-movie link",
                    &existing_file.file_path,
                ),
                disposition: crate::import_decide::RejectionDisposition::Skip,
                blocklist: None,
                release_title: &prepared.parsed.raw_title,
                source_title: source_title.as_deref(),
                source_video: &source_video,
                dest_path: &dest_path,
                source_size,
                quality: prepared.parsed.quality.clone(),
                episode_ids: &linked_episode_ids,
                series_movie_link_id: Some(series_movie_link_id),
                episode_artifacts: &linked_episode_artifacts,
            },
            started_at,
        )
        .await?;
        append_present_movie_recorded_event(
            app,
            actor,
            title,
            import_id,
            completed,
            source_title.as_deref(),
            &source_video,
            &present,
            result.quality.clone(),
            &linked_episode_ids,
            &profile_slot,
        )
        .await?;
        return Ok(result);
    }
    if let Some(directive) = plan.blocklist_after_import.as_ref() {
        tracing::info!(title_id = %title.id, code = directive.code.code(), "{}", directive.reason);
        crate::post_download_gate::blocklist_release_for_title(
            app,
            title,
            &prepared.parsed.raw_title,
            Some(directive.reason.clone()),
        )
        .await;
    }
    let new_score = plan.score;

    if let crate::import_decide::SupersededIncumbents::Title(superseded) = &plan.superseded
        && let Some(existing_file) = superseded.first()
    {
        let old_score = plan.previous_best_score;
        {
            let old_file_recycle_context =
                crate::upgrade::resolve_old_file_recycle_context(app, title, existing_file).await?;

            persist_title_folder_path_if_missing(app, title, &full_folder_path).await?;
            match crate::upgrade::execute_upgrade(
                app,
                actor,
                import_id,
                title,
                existing_file,
                &profile_slot,
                &source_video,
                &dest_path,
                &prepared,
                plan.parsed.quality.as_deref(),
                new_score,
                old_score,
                plan.scoring_log.clone(),
                &[],
                &[],
                Some(&media_root),
                Some(old_file_recycle_context.media_root.as_str()),
                &old_file_recycle_context.recycle_config,
                import_mode,
                release_evidence.announced_size_bytes(),
                Some(completed),
                &bad_files,
            )
            .await
            {
                Ok(crate::upgrade::UpgradeResult::Upgraded(outcome)) => {
                    persist_file_import_artifact(
                        app,
                        import_id,
                        completed,
                        title.id.as_str(),
                        &source_video,
                        "movie",
                        "imported",
                        Some("upgrade"),
                        Some(&outcome.new_file_id),
                        &[],
                    )
                    .await?;
                    crate::upgrade::finalize_upgrade_source_cleanup(app, &outcome, Some(completed))
                        .await?;
                    tracing::info!(
                        title = %title.name,
                        movie = %movie.title,
                        old_score = outcome.old_score,
                        new_score = outcome.new_score,
                        "series movie file upgraded"
                    );
                    if let Some(linked_episode_id) = linked_episode_id.as_deref()
                        && let Err(error) = app
                            .services
                            .library
                            .media_files
                            .set_media_file_roles_for_episode(
                                &title.id,
                                linked_episode_id,
                                &outcome.new_file_id,
                                &[],
                            )
                            .await
                    {
                        tracing::warn!(
                            error = %error,
                            file_id = %outcome.new_file_id,
                            episode_id = %linked_episode_id,
                            series_movie_link_id = %series_movie_link_id,
                            "failed to promote upgraded series movie file for linked episode"
                        );
                    }
                    mark_wanted_completed_for_series_movie_link_in_slot(
                        app,
                        &title.id,
                        series_movie_link_id,
                        &profile_slot,
                        true,
                    )
                    .await;
                    let result = ImportResult {
                        import_id: import_id.to_string(),
                        decision: ImportDecision::Imported,
                        skip_reason: None,
                        title_id: Some(title.id.clone()),
                        source_system: Some(completed.client_type.clone()),
                        source_ref: Some(completed.download_client_item_id.clone()),
                        source_title: source_title.clone(),
                        source_path: path_to_stored_string(&source_video),
                        dest_path: Some(path_to_stored_string(&dest_path)),
                        quality: prepared.parsed.quality.clone(),
                        episode_ids: Vec::new(),
                        file_size_bytes: Some(source_size),
                        link_type: (import_mode == scryer_domain::ImportMode::Move)
                            .then_some(scryer_domain::ImportStrategy::Move),
                        error_message: None,
                        release_burned: false,
                        release_refused: false,
                        started_at,
                        completed_at: Utc::now(),
                        upgrade: true,
                        upgrade_previous_path: outcome.previous_path.clone(),
                        reason_code: None,
                        needs_reconciliation: false,
                        disc_copy_end: None,
                        source_cleanup_failed: false,
                        declared_extent: None,
                        source_fault: None,
                    };
                    let result_json = scryer_codec::json::to_string(&result).ok();
                    app.update_import_status_and_notify(
                        import_id,
                        ImportStatus::Completed,
                        result_json,
                    )
                    .await?;
                    let _ = app
                        .append_domain_event(new_title_domain_event(
                            actor,
                            title,
                            DomainEventPayload::ImportCompleted(ImportCompletedEventData {
                                title: title_context_snapshot(title),
                                media_updates: crate::upgrade::upgrade_media_updates(
                                    outcome.previous_path.as_deref(),
                                    &outcome.final_path_string,
                                ),
                                imported_count: 1,
                                import_id: Some(import_id.to_string()),
                                source_system: Some(completed.client_type.clone()),
                                source_ref: Some(completed.download_client_item_id.clone()),
                                source_title,
                                source_path: Some(path_to_stored_string(&source_video)),
                                dest_path: Some(path_to_stored_string(&dest_path)),
                                quality: prepared.parsed.quality.clone(),
                                episode_ids: linked_episode_ids.clone(),
                                // Single-file import, so the file's size is also the total.
                                size_bytes: Some(outcome.new_size_bytes),
                                upgrade: true,
                                file_placements: vec![outcome.placement.clone()],
                                profile_slot: profile_slot.clone(),
                            }),
                        ))
                        .await;
                    return Ok(result);
                }
                Ok(crate::upgrade::UpgradeResult::Rejected(rejection)) => {
                    persist_file_import_artifact(
                        app,
                        import_id,
                        completed,
                        title.id.as_str(),
                        &source_video,
                        "movie",
                        "rejected",
                        rejection.skip_reason.as_ref().map(ImportSkipReason::as_str),
                        None,
                        &[],
                    )
                    .await?;
                    let result = ImportResult {
                        import_id: import_id.to_string(),
                        decision: ImportDecision::Rejected,
                        skip_reason: rejection.skip_reason.clone(),
                        title_id: Some(title.id.clone()),
                        source_system: Some(completed.client_type.clone()),
                        source_ref: Some(completed.download_client_item_id.clone()),
                        source_title: source_title.clone(),
                        source_path: path_to_stored_string(&source_video),
                        dest_path: Some(path_to_stored_string(&dest_path)),
                        quality: prepared.parsed.quality.clone(),
                        episode_ids: Vec::new(),
                        file_size_bytes: Some(source_size),
                        link_type: None,
                        error_message: Some(rejection.message),
                        release_burned: false,
                        release_refused: false,
                        started_at,
                        completed_at: Utc::now(),
                        upgrade: false,
                        upgrade_previous_path: None,
                        reason_code: None,
                        needs_reconciliation: false,
                        disc_copy_end: None,
                        source_cleanup_failed: false,
                        declared_extent: None,
                        source_fault: None,
                    };
                    let result_json = scryer_codec::json::to_string(&result).ok();
                    let status = completed_import_status_for_result(&result, ImportStatus::Skipped);
                    app.update_import_status_and_notify(import_id, status, result_json)
                        .await?;
                    return Ok(result);
                }
                Err(err) => {
                    tracing::error!(
                        error = %err,
                        "series movie upgrade failed; keeping the existing file"
                    );
                    return Err(upgrade_preparation_failed(err));
                }
            }
        }
    }

    persist_title_folder_path_if_missing(app, title, &full_folder_path).await?;
    // Ensure the configured episodic destination directory exists.
    if let Some(parent) = dest_path.parent()
        && let Err(err) = Disk::process()
            .create_dir(parent, crate::disk::Parents::Create)
            .await
    {
        tracing::warn!(error = %err, path = %parent.display(), "failed to create episodic import directory");
    }

    // Import file (hardlink or copy)
    let destination_ownership = ImportDestinationOwnership::series_movie(
        series_movie_link_id,
        linked_episode_id.as_deref(),
    )
    .in_profile_slot(&profile_slot);
    let file_result = import_file_with_record_progress(
        app,
        import_id,
        &title.library_id,
        &title.facet,
        &destination_ownership,
        &source_video,
        &dest_path,
        import_mode,
        Some(&prepared.source_snapshot),
        Some(completed),
    )
    .await?;

    // The persisted bar must be the score of the bytes that actually landed
    // (I7), and the transfer can change the size. Same context, same pipeline,
    // one number different — no second profile resolution.
    let post_download_score =
        crate::import_decide::rescore_landed_size(&decision_input, file_result.size_bytes as i64);
    let acq_score = post_download_score.score;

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
                quality_label: post_download_score.parsed.quality.clone(),
                scene_name: Some(prepared.parsed.raw_title.clone()),
                release_group: post_download_score.parsed.release_group.clone(),
                source_type: crate::release_parser::parsed_release_source_type(
                    &post_download_score.parsed,
                ),
                resolution: post_download_score.parsed.quality.clone(),
                video_codec_parsed: post_download_score.parsed.video_codec,
                audio_codec_parsed: post_download_score
                    .parsed
                    .audio
                    .as_ref()
                    .map(ToString::to_string),
                audio_channels_parsed: post_download_score.parsed.audio_channels.clone(),
                original_file_path: Some(path_to_stored_string(&source_video)),
                grabbed_release_title: source_title.clone(),
                grabbed_at: Some(started_at.to_rfc3339()),
                acquisition_score: Some(acq_score),
                scoring_log: post_download_score.scoring_log.clone(),
                release_listing_json: prepared.release_listing_json.clone(),
                ..Default::default()
            },
        )
        .await
    {
        Ok(persistence) => {
            let file_id = persistence.media_file_id;
            crate::post_download_gate::persist_media_analysis_result(
                &app.services.library.media_files,
                &file_id,
                prepared.accepted.as_ref(),
            )
            .await?;
            if let Err(error) = crate::subtitles::reconcile_external_subtitles_for_media_file(
                app, &title.id, &file_id, None, &dest_path,
            )
            .await
            {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    file_id = %file_id,
                    dest_path = %dest_path.display(),
                    "failed to reconcile external subtitles after import"
                );
            }
            maybe_trigger_subtitle_search(app, &title.id, &file_id);
            Some(file_id)
        }
        Err(err) => {
            tracing::warn!(
                error = %err,
                title_id = %title.id,
                dest_path = %dest_path.display(),
                "failed to insert series movie media_files record"
            );
            // A placed source went back where it came from, so nothing was
            // imported.
            if import_mode == scryer_domain::ImportMode::Move || file_result.placed_the_source() {
                return Err(AppError::Repository(format!(
                    "move import source cleanup blocked because media file insert failed: {err}"
                )));
            }
            None
        }
    };

    persist_file_import_artifact(
        app,
        import_id,
        completed,
        title.id.as_str(),
        &source_video,
        "movie",
        "imported",
        None,
        imported_media_file_id.as_deref(),
        &linked_episode_artifacts,
    )
    .await?;

    let link_type =
        finalize_import_source_cleanup(app, import_mode, &file_result, &dest_path, Some(completed))
            .await?;

    if let Some(file_id) = imported_media_file_id.as_deref()
        && let Some(linked_episode_id) = linked_episode_id.as_deref()
        && let Err(err) = app
            .services
            .library
            .media_files
            .set_media_file_roles_for_episode(&title.id, linked_episode_id, file_id, &[])
            .await
    {
        tracing::warn!(
            error = %err,
            file_id = %file_id,
            episode_id = %linked_episode_id,
            series_movie_link_id = %series_movie_link_id,
            "failed to promote imported series movie file for linked episode"
        );
    }

    // Write the Jellyfin/Kodi-compatible season 0 special sidecar.
    write_imported_media_nfo(
        app,
        title,
        &dest_path,
        imported_media_file_id.as_deref(),
        ImportedSidecar::SeriesMovie {
            movie,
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
        true,
    )
    .await;

    if let Some(file_id) = imported_media_file_id.as_deref() {
        film_link::follow_film_file_into_paired_title(app, actor, import_id, title, file_id)
            .await;
    }

    // Spawn post-processing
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
            .find(|e| e.source == "imdb")
            .map(|e| e.value.clone()),
        tvdb_id: title
            .external_ids
            .iter()
            .find(|e| e.source == "tvdb")
            .map(|e| e.value.clone()),
        season: None,
        episode: None,
        quality: prepared.parsed.quality.clone(),
    });

    let result = ImportResult {
        import_id: import_id.to_string(),
        decision: ImportDecision::Imported,
        skip_reason: None,
        title_id: Some(title.id.clone()),
        source_system: Some(completed.client_type.clone()),
        source_ref: Some(completed.download_client_item_id.clone()),
        source_title: source_title.clone(),
        source_path: path_to_stored_string(&source_video),
        dest_path: Some(path_to_stored_string(&dest_path)),
        quality: prepared.parsed.quality.clone(),
        episode_ids: linked_episode_ids.clone(),
        file_size_bytes: Some(file_result.size_bytes as i64),
        link_type: Some(link_type),
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at,
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };
    let result_json = scryer_codec::json::to_string(&result).ok();
    app.update_import_status_and_notify(import_id, ImportStatus::Completed, result_json)
        .await?;

    app.append_domain_event(new_title_domain_event(
        actor,
        title,
        DomainEventPayload::ImportCompleted(ImportCompletedEventData {
            title: title_context_snapshot(title),
            media_updates: vec![created_media_update(path_to_stored_string(&dest_path))],
            imported_count: 1,
            import_id: Some(import_id.to_string()),
            source_system: Some(completed.client_type.clone()),
            source_ref: Some(completed.download_client_item_id.clone()),
            source_title,
            source_path: Some(path_to_stored_string(&source_video)),
            dest_path: Some(path_to_stored_string(&dest_path)),
            quality: prepared.parsed.quality.clone(),
            episode_ids: linked_episode_ids.clone(),
            // Single-file import, so the file's size is also the total.
            size_bytes: Some(file_result.size_bytes as i64),
            upgrade: false,
            file_placements: vec![file_result.file_placement(path_to_stored_string(&dest_path))],
            profile_slot: profile_slot.clone(),
        }),
    ))
    .await?;

    Ok(result)
}
/// Resolves the episode a series-movie import should be filed under.
///
/// The metadata link carries `linked_episode_id` whenever the gateway mapped the
/// film onto one of the series' TVDB specials. When it does not — the AniBridge
/// mapping only exists on source keys the projection dropped, or the show has no
/// special for this film at all — fall back to the series' own season-0 episodes
/// and accept a single unambiguous match. Anything less certain resolves to
/// `None`, and the caller then files the film with no episode token instead of
/// inventing one.
pub(crate) async fn resolve_series_movie_linked_episode(
    app: &AppUseCase,
    title: &Title,
    link: &scryer_domain::SeriesMovieLink,
) -> AppResult<Option<scryer_domain::Episode>> {
    if let Some(linked_episode_id) = link.linked_episode_id.as_deref() {
        return app
            .services
            .catalog
            .shows
            .get_episode_by_id(linked_episode_id)
            .await;
    }
    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await?;
    Ok(match_series_movie_special_episode(&link.movie, &episodes).cloned())
}

/// Picks the one season-0 episode that unambiguously stands for `movie`.
///
/// The film's name is tried first, as an exact match on the canonical lookup key
/// so case, punctuation and unicode form do not matter; the release date is the
/// fallback signal. Either rule only answers when it selects exactly one special
/// — two candidates mean the film is not identifiable and the import must not
/// guess which episode it satisfies.
pub(crate) fn match_series_movie_special_episode<'a>(
    movie: &scryer_domain::MovieEntity,
    episodes: &'a [scryer_domain::Episode],
) -> Option<&'a scryer_domain::Episode> {
    let specials = episodes
        .iter()
        .filter(|episode| series_movie_episode_season(episode) == Some(0))
        .collect::<Vec<_>>();

    let movie_key = crate::title_matching::canonical_lookup_key(&movie.title);
    if !movie_key.is_empty() {
        let by_name = specials
            .iter()
            .copied()
            .filter(|episode| {
                episode
                    .title
                    .as_deref()
                    .map(crate::title_matching::canonical_lookup_key)
                    .is_some_and(|key| key == movie_key)
            })
            .collect::<Vec<_>>();
        if by_name.len() == 1 {
            return by_name.first().copied();
        }
        if !by_name.is_empty() {
            return None;
        }
    }

    let release_day = series_movie_calendar_day(movie.digital_release_date.as_deref())?;
    let by_date = specials
        .iter()
        .copied()
        .filter(|episode| {
            series_movie_calendar_day(episode.air_date.as_deref())
                .is_some_and(|day| day == release_day)
        })
        .collect::<Vec<_>>();
    if by_date.len() == 1 {
        return by_date.first().copied();
    }
    None
}

fn series_movie_episode_season(episode: &scryer_domain::Episode) -> Option<i32> {
    episode.season_number.as_deref()?.trim().parse::<i32>().ok()
}

/// `S{season:02}E{episode:02}` for an episode whose season and episode numbers
/// are both known.
pub(crate) fn series_movie_season_episode_token(
    episode: &scryer_domain::Episode,
) -> Option<String> {
    let season = series_movie_episode_season(episode)?;
    let episode_number = episode
        .episode_number
        .as_deref()?
        .trim()
        .parse::<i32>()
        .ok()?;
    Some(format!("S{season:02}E{episode_number:02}"))
}

/// Reduces a stored date to its calendar day so a plain `YYYY-MM-DD` and a full
/// timestamp compare equal.
fn series_movie_calendar_day(value: Option<&str>) -> Option<String> {
    let day = value?.trim().get(..10)?;
    day.chars()
        .enumerate()
        .all(|(index, ch)| match index {
            4 | 7 => ch == '-',
            _ => ch.is_ascii_digit(),
        })
        .then(|| day.to_string())
}

/// Renders the destination filename for a series-movie import.
///
/// The episode token is omitted entirely when the film could not be resolved to a
/// special: a fabricated `S00E00` names an episode that does not exist, and every
/// scanner that reads the name then treats the film as the show's zeroth special.
#[cfg(test)]
pub(crate) fn series_movie_import_filename(
    series_name: &str,
    season_episode: Option<&str>,
    movie_title: &str,
    extension: &str,
) -> String {
    series_movie_import_filename_for_profile(series_name, season_episode, movie_title, None, extension)
}

/// The fixed series-movie file name, with ` - <profile name>` before the
/// extension for a file kept for an added quality profile, so the two copies
/// of the same film never share one name. The main profile's name is
/// unchanged.
pub(crate) fn series_movie_import_filename_for_profile(
    series_name: &str,
    season_episode: Option<&str>,
    movie_title: &str,
    added_profile_name: Option<&str>,
    extension: &str,
) -> String {
    let profile_suffix = added_profile_name
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .map(|name| format!(" - {name}"))
        .unwrap_or_default();
    match season_episode.filter(|token| !token.is_empty()) {
        Some(token) => {
            format!("{series_name} - {token} - {movie_title}{profile_suffix}.{extension}")
        }
        None => format!("{series_name} - {movie_title}{profile_suffix}.{extension}"),
    }
}

async fn mark_wanted_completed_for_series_movie_link(
    app: &AppUseCase,
    title_id: &str,
    series_movie_link_id: &str,
    landed_import: bool,
) {
    mark_wanted_completed_for_series_movie_link_in_slot(
        app,
        title_id,
        series_movie_link_id,
        &scryer_domain::ProfileSlot::main(),
        landed_import,
    )
    .await;
}

/// [`mark_wanted_completed_for_series_movie_link`] for the link's row of one
/// quality profile. The main profile writes exactly what it always did.
pub(crate) async fn mark_wanted_completed_for_series_movie_link_in_slot(
    app: &AppUseCase,
    title_id: &str,
    series_movie_link_id: &str,
    profile_slot: &scryer_domain::ProfileSlot,
    landed_import: bool,
) {
    // The link's own row, whatever its status, completed the way an episode's
    // row is: a landed import clears the in-flight grab, anything else keeps it.
    // One keyed write, so a transition between a read and the write cannot be
    // overwritten; a link with no row writes nothing.
    let now = Utc::now().to_rfc3339();
    if let Err(err) = app
        .services
        .workflow
        .acquisition_scope_states
        .complete_acquisition_scope_for_key_in_slot(
            title_id,
            crate::AcquisitionScopeKey::SeriesMovieLink(series_movie_link_id),
            profile_slot,
            Some(&now),
            landed_import,
        )
        .await
    {
        tracing::warn!(
            error = %err,
            title_id = title_id,
            series_movie_link_id = series_movie_link_id,
            profile_slot = %profile_slot,
            "failed to mark wanted item completed for series movie"
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod series_movie_link_completion_tests {
    use super::*;
    use crate::{AcquisitionScopeKey, AcquisitionScopeState, AcquisitionScopeStatus};

    const TITLE_ID: &str = "title-under-test";
    const LINK_ID: &str = "link-under-test";
    const RELEASE: &str = "Synthetic.Feature.2024.1080p-GROUP";

    fn link_scope(
        id: &str,
        link_id: &str,
        status: AcquisitionScopeStatus,
        grabbed_release: Option<&str>,
    ) -> AcquisitionScopeState {
        let now = Utc::now().to_rfc3339();
        AcquisitionScopeState {
            id: id.to_string(),
            title_id: TITLE_ID.to_string(),
            title_name: None,
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: Some(link_id.to_string()),
            season_number: None,
            episode_number: None,
            media_type: "series_movie".to_string(),
            last_search_at: None,
            status,
            grabbed_release: grabbed_release.map(str::to_string),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: now.clone(),
            updated_at: now,
        }
    }

    /// An app whose scope ledger holds a `grabbed` row for the link and more
    /// than a hundred other wanted link rows on the same title.
    async fn app_with_grabbed_link_scope() -> AppUseCase {
        let (mut app, _user) = crate::lib_tests::bootstrap();
        let scopes = crate::lib_tests::in_memory_acquisition_scope_states();
        app.services.workflow.acquisition_scope_states = scopes.clone();
        for index in 0..150 {
            scopes
                .upsert_acquisition_scope_state(&link_scope(
                    &format!("other-scope-{index:03}"),
                    &format!("other-link-{index:03}"),
                    AcquisitionScopeStatus::Wanted,
                    None,
                ))
                .await
                .expect("seed another link scope");
        }
        scopes
            .upsert_acquisition_scope_state(&link_scope(
                "scope-under-test",
                LINK_ID,
                AcquisitionScopeStatus::Grabbed,
                Some(RELEASE),
            ))
            .await
            .expect("seed the grabbed link scope");
        app
    }

    async fn scope_for_link(app: &AppUseCase, link_id: &str) -> AcquisitionScopeState {
        app.services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_for_scope(
                TITLE_ID,
                AcquisitionScopeKey::SeriesMovieLink(link_id),
            )
            .await
            .expect("read the link scope")
            .expect("the link scope exists")
    }

    #[tokio::test]
    async fn a_landed_import_completes_a_grabbed_link_scope_and_clears_its_grab() {
        let app = app_with_grabbed_link_scope().await;

        mark_wanted_completed_for_series_movie_link(&app, TITLE_ID, LINK_ID, true).await;

        let scope = scope_for_link(&app, LINK_ID).await;
        assert_eq!(scope.status, AcquisitionScopeStatus::Completed);
        assert_eq!(scope.grabbed_release, None);
        assert!(scope.last_search_at.is_some());
        for index in [0, 99, 100, 149] {
            assert_eq!(
                scope_for_link(&app, &format!("other-link-{index:03}"))
                    .await
                    .status,
                AcquisitionScopeStatus::Wanted,
                "another link's scope is untouched"
            );
        }
    }

    #[tokio::test]
    async fn a_manual_completion_completes_a_grabbed_link_scope_and_keeps_its_grab() {
        let app = app_with_grabbed_link_scope().await;

        mark_wanted_completed_for_series_movie_link(&app, TITLE_ID, LINK_ID, false).await;

        let scope = scope_for_link(&app, LINK_ID).await;
        assert_eq!(scope.status, AcquisitionScopeStatus::Completed);
        assert_eq!(scope.grabbed_release.as_deref(), Some(RELEASE));
    }

    #[tokio::test]
    async fn a_link_without_a_scope_row_gets_none() {
        let app = app_with_grabbed_link_scope().await;

        mark_wanted_completed_for_series_movie_link(&app, TITLE_ID, "link-without-row", true)
            .await;

        assert_eq!(
            scope_for_link(&app, LINK_ID).await.status,
            AcquisitionScopeStatus::Grabbed,
            "completing a link with no row leaves every other row alone"
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod archive_relocation_tests {
    #[cfg(all(
        feature = "runtime-archives",
        any(target_os = "linux", target_os = "macos")
    ))]
    #[tokio::test]
    async fn relocation_preserves_ownership_and_never_replaces_existing_directory() {
        use super::*;
        let root = tempfile::tempdir().unwrap();
        let source =
            crate::archive_extractor::create_test_archive_workspace(&root.path().join("source"));
        let destination = root.path().join("title");
        std::fs::write(source.join("out/episode.mkv"), b"video").unwrap();
        let outcome = relocate_titleless_archive_workspace_for_title(
            "Fixture",
            crate::archive_extractor::ArchiveExtractionDestination::new(
                &destination,
                "fixture-import",
            ),
            source.clone(),
        )
        .await
        .unwrap();
        let TitlelessArchiveRelocation::Ready(moved) = outcome else {
            panic!("exclusive move should succeed")
        };
        assert!(!source.exists());
        assert!(crate::archive_extractor::is_archive_workspace_output(
            &moved.join("out/episode.mkv"),
            &destination.join("episode.mkv")
        ));

        // Even an empty destination directory belongs to someone else.
        std::fs::create_dir_all(&source).unwrap();
        let outcome = relocate_titleless_archive_workspace_for_title(
            "Fixture",
            crate::archive_extractor::ArchiveExtractionDestination::new(
                source.parent().unwrap(),
                "fixture-import",
            ),
            moved.clone(),
        )
        .await
        .unwrap();
        assert!(matches!(
            outcome,
            TitlelessArchiveRelocation::ReextractUnderMatchedTitle
        ));
        assert!(source.is_dir());
        assert!(!moved.exists());
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod movie_episode_file_tests {
    use super::*;

    fn files(names: &[&str]) -> Vec<ImportVideoFile> {
        names
            .iter()
            .map(|name| ImportVideoFile::physical(PathBuf::from(format!("/fixture/{name}"))))
            .collect()
    }

    #[test]
    fn episodes_are_counted_once_each_and_a_feature_names_none() {
        assert_eq!(
            distinct_episode_numbered_video_files(&files(&[
                "Quillon.S01E01E02.1080p.WEB-DL-SYNTH.mkv",
            ])),
            2
        );
        assert_eq!(
            distinct_episode_numbered_video_files(&files(&[
                "Quillon.S01E01E02.1080p.WEB-DL-SYNTH.mkv",
                "Quillon.S01E02.1080p.WEB-DL-SYNTH.proof.mkv",
                "Quillon.S02E01.1080p.WEB-DL-SYNTH.mkv",
            ])),
            3
        );
        assert_eq!(
            distinct_episode_numbered_video_files(&files(&[
                "Quillon.S01E01.1080p.WEB-DL-SYNTH.mkv",
                "Quillon.S01E02.1080p.WEB-DL-SYNTH.mkv",
                "Quillon.S01E02.1080p.WEB-DL-SYNTH.proof.mkv",
            ])),
            2
        );
        assert_eq!(
            distinct_episode_numbered_video_files(&files(&[
                "[SynthSubs] Quillon - 01 [1080p].mkv",
                "[SynthSubs] Quillon - 02 [1080p].mkv",
            ])),
            2
        );
        assert_eq!(
            distinct_episode_numbered_video_files(&files(&[
                "Quillon.2028.1080p.WEB-DL-SYNTH.mkv",
                "Quillon.2028.1080p.WEB-DL-SYNTH.sample.mkv",
                "Quillon.Featurette.mkv",
            ])),
            0
        );
    }

    #[test]
    fn a_feature_split_across_discs_is_not_a_season() {
        for split in [
            ["Quillon.2028.CD1.DVDRip-SYNTH.avi", "Quillon.2028.CD2.DVDRip-SYNTH.avi"],
            ["Quillon.2028.Part.1.1080p-SYNTH.mkv", "Quillon.2028.Part.2.1080p-SYNTH.mkv"],
        ] {
            assert!(
                distinct_episode_numbered_video_files(&files(&split))
                    < MOVIE_IMPORT_EPISODE_FILE_LIMIT,
                "{split:?}"
            );
        }
    }
}
