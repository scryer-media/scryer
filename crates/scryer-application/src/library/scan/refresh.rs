use super::*;
use crate::library::linked_adoption::{
    LinkedFolder, ResolvedRoots, adopt_pending, adopting, convert_adopted,
};
use crate::library_scan_helpers::require_directory_library_path;
use crate::stored_paths::path_to_stored_string;

async fn title_ready_for_background_refresh(app: &AppUseCase, title: &Title) -> AppResult<bool> {
    let metadata_language = app.resolve_metadata_language_for_title(title).await;
    if title.metadata_fetched_at.is_none()
        || title.metadata_language.as_deref() != Some(metadata_language.as_str())
    {
        return Ok(false);
    }

    let Some(handler) = app.facet_registry.get(&title.facet) else {
        return Ok(false);
    };
    if !handler.has_episodes() {
        return Ok(true);
    }

    let episodes = app
        .services
        .catalog
        .shows
        .list_episodes_for_title(&title.id)
        .await?;
    Ok(!episodes.is_empty())
}

fn movie_refresh_entry_to_library_file(entry: &MovieTopLevelEntry) -> LibraryFile {
    LibraryFile {
        path: path_to_stored_string(&entry.path),
        display_name: entry
            .path
            .file_stem()
            .map_or_default(|value| value.to_string_lossy().into_owned()),
        nfo_path: matching_movie_nfo_path(&entry.path),
        size_bytes: None,
        source_signature_scheme: None,
        source_signature_value: None,
    }
}

/// `files` of the changed movie folder `folder` without links that lead
/// nowhere: where the folder's listings hide links the walk lists those as
/// files, and the refresh compares paths alone, so each file is read there
/// once. Elsewhere the walk already dropped them and nothing is read.
async fn without_dead_links(folder: &Path, files: Vec<LibraryFile>) -> Vec<LibraryFile> {
    let disk = crate::disk::Disk::process();
    if files.is_empty() || !disk.listings_hide_links_at(folder).await {
        return files;
    }
    let mut kept = Vec::with_capacity(files.len());
    for file in files {
        let path = crate::stored_paths::stored_path_to_path_buf(&file.path);
        if disk.follow(path).await.exists() != Some(false) {
            kept.push(file);
        }
    }
    kept
}

fn movie_refresh_entry_contains_path(entry: &MovieTopLevelEntry, path: &str) -> bool {
    let entry_path = path_to_stored_string(&entry.path);
    if entry.is_dir {
        path.starts_with(format!("{entry_path}/").as_str()) || path == entry_path
    } else {
        path == entry_path
    }
}

pub(super) async fn maybe_probe_existing_series_title_for_background_refresh(
    app: &AppUseCase,
    title: &mut Title,
    folder_path: &Path,
    session_id: &str,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    summary: &mut LibraryScanSummary,
) -> AppResult<()> {
    if !title_ready_for_background_refresh(app, title).await? {
        summary.skipped += 1;
        return Ok(());
    }

    let mut links_converted = false;
    let probe_outcome =
        run_background_refresh_probe_with_delta(app, &title.id, folder_path, async {
            let file_scan = app
                .services
                .library
                .library_scanner
                .scan_directory_for_progress_with_metrics(
                    path_to_stored_string(folder_path).as_str(),
                )
                .await?;
            // The files keep their paths when a linked folder they are in
            // becomes a real folder of links.
            links_converted = super::scan_title_scan::adopt_title_folder_links(
                app,
                title,
                folder_path,
                file_scan.linked_folders.clone(),
                super::scan_title_scan::TitleFolderLinks::background(Some(session_id)),
            )
            .await?;
            let discovered_paths = file_scan
                .files
                .iter()
                .map(|file| file.path.clone())
                .collect::<HashSet<_>>();
            let existing_paths = app
                .services
                .library
                .media_files
                .list_media_file_summaries_for_title(&title.id)
                .await?
                .into_iter()
                .map(|file| file.file_path)
                .collect::<HashSet<_>>();
            Ok::<_, AppError>((file_scan.files, discovered_paths, existing_paths))
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "background series refresh: failed to probe existing title {} at {}: {error}",
                title.id,
                folder_path.display()
            ))
        })?;

    summary.other_changes += usize::from(links_converted);
    match probe_outcome {
        BackgroundRefreshProbeOutcome::Unchanged => {
            summary.skipped += 1;
        }
        BackgroundRefreshProbeOutcome::Changed(discovered_files) => {
            executor.enqueue(super::scan_candidates::episodic_title_work(
                title.clone(),
                discovered_files,
                LibraryScanTitleWalkMode::Additive,
                false,
            ));
            summary.matched += 1;
        }
    }

    Ok(())
}

async fn maybe_probe_existing_movie_title_for_background_refresh(
    app: &AppUseCase,
    title: &Title,
    collections: &[Collection],
    entry: &MovieTopLevelEntry,
    session_id: &str,
    executor: &mut dyn LibraryScanTitleWorkQueue,
    summary: &mut LibraryScanSummary,
) -> AppResult<()> {
    if !title_ready_for_background_refresh(app, title).await? {
        summary.skipped += 1;
        return Ok(());
    }

    let mut links_converted = false;
    let probe_outcome =
        run_background_refresh_probe_with_delta(app, &title.id, &entry.path, async {
            let discovered_files = if entry.is_dir {
                let scan = app
                    .services
                    .library
                    .library_scanner
                    .scan_directory_for_progress_with_metrics(
                        path_to_stored_string(&entry.path).as_str(),
                    )
                    .await?;
                links_converted = super::scan_title_scan::adopt_title_folder_links(
                    app,
                    title,
                    &entry.path,
                    scan.linked_folders,
                    super::scan_title_scan::TitleFolderLinks::background(Some(session_id)),
                )
                .await?;
                without_dead_links(&entry.path, scan.files).await
            } else {
                vec![movie_refresh_entry_to_library_file(entry)]
            };

            let discovered_paths = discovered_files
                .iter()
                .map(|file| file.path.clone())
                .collect::<HashSet<_>>();
            let existing_paths = collections
                .iter()
                .filter_map(|collection| collection.ordered_path.clone())
                .filter(|path| movie_refresh_entry_contains_path(entry, path))
                .collect::<HashSet<_>>();

            Ok::<_, AppError>((discovered_files, discovered_paths, existing_paths))
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "background movie refresh: failed to probe existing title {} at {}: {error}",
                title.id,
                entry.path.display()
            ))
        })?;

    summary.other_changes += usize::from(links_converted);
    match probe_outcome {
        BackgroundRefreshProbeOutcome::Unchanged => {
            summary.skipped += 1;
        }
        BackgroundRefreshProbeOutcome::Changed(discovered_files) => {
            let discovered_paths = discovered_files
                .iter()
                .map(|file| file.path.clone())
                .collect::<HashSet<_>>();
            let scan_folder_path = Some(path_to_stored_string(&entry.path));
            let mut cleanup = LibraryScanMovieCleanupContext {
                canonical_folder_path: title
                    .folder_path
                    .as_deref()
                    .map(str::trim)
                    .filter(|path| !path.is_empty())
                    .map(ToString::to_string)
                    .or_else(|| scan_folder_path.clone()),
                scan_folder_path,
                ..Default::default()
            };
            for collection in collections {
                let Some(ordered_path) = collection.ordered_path.as_deref() else {
                    continue;
                };
                if movie_refresh_entry_contains_path(entry, ordered_path)
                    && !discovered_paths.contains(ordered_path)
                {
                    cleanup.stale_collection_ids.push(collection.id.clone());
                }
            }

            executor.enqueue(super::scan_candidates::movie_title_work(
                title.clone(),
                discovered_files,
                LibraryScanTitleWalkMode::Additive,
                cleanup,
                false,
            ));
            summary.matched += 1;
        }
    }

    Ok(())
}

async fn load_titles_for_background_refresh(
    app: &AppUseCase,
    facet: MediaFacet,
    library_ids: &[String],
    summary: &mut LibraryScanSummary,
) -> AppResult<Vec<Title>> {
    let mut existing_titles = app
        .services
        .catalog
        .titles
        .list_for_libraries(Some(facet.clone()), library_ids, None)
        .await?;
    let forced_metadata_refresh_ids = app
        .services
        .catalog
        .titles
        .list_title_ids_with_metadata_hydration_due(Some(facet), library_ids)
        .await?
        .into_iter()
        .collect::<HashSet<_>>();
    let metadata = super::scan_metadata_refresh::refresh_titles_metadata_for_scan_policy(
        app,
        &mut existing_titles,
        &forced_metadata_refresh_ids,
        super::scan_metadata_refresh::LibraryScanMetadataRefreshMode::BackgroundRefresh,
    )
    .await?;
    let recommendations =
        super::scan_metadata_refresh::queue_title_recommendations_for_background_refresh(
            app,
            &existing_titles,
        )
        .await;
    summary.other_changes += metadata.refreshed + recommendations.queued;
    Ok(existing_titles)
}

/// Where each title's files are said to be, as one hash a title, for telling
/// afterwards which titles a refresh set right.
fn title_locations(titles: &[Title]) -> Vec<u64> {
    use std::hash::BuildHasher;
    let hasher = std::hash::BuildHasherDefault::<std::collections::hash_map::DefaultHasher>::new();
    titles
        .iter()
        .map(|title| hasher.hash_one((&title.folder_path, &title.root_folder_id)))
        .collect()
}

/// How many titles are recorded somewhere other than `before` said. Titles
/// added since are counted as matches already.
fn moved_title_count(before: &[u64], titles: &[Title]) -> usize {
    before
        .iter()
        .zip(title_locations(titles))
        .filter(|(before, after)| **before != *after)
        .count()
}

/// The title folders a refresh found under one root.
struct RefreshBoundaries {
    folders: Vec<PathBuf>,
    linked: LinkedFolders,
    /// The counts the root starts with: folders refused as a title, and
    /// linked folders left alone after an earlier refusal.
    summary: LibraryScanSummary,
}

async fn refresh_title_boundaries(
    app: &AppUseCase,
    facet: &MediaFacet,
    library_id: &str,
    root: &Path,
    session_id: &str,
    cancel_token: Option<tokio_util::sync::CancellationToken>,
) -> AppResult<RefreshBoundaries> {
    let policy =
        crate::library_discovery::TitleFolderBoundaryPolicy::load(app, facet, library_id, root)
            .await?;
    let mut receiver = crate::library_discovery::stream_title_folder_boundaries(
        root.into(),
        policy,
        64,
        cancel_token.unwrap_or_default(),
    );
    let mut accepted = Vec::new();
    let mut linked = LinkedFolders::new();
    let mut rejected = 0;
    // The root's rejected boundaries are recorded together once the walk
    // ends; a refresh that finds the same rejections as the last one writes
    // nothing.
    let mut rejected_items = Vec::new();
    let library_path = path_to_stored_string(root);
    while let Some(batch) = receiver.recv().await {
        let batch = batch?;
        if !batch.is_empty() {
            app.transcode_queue().library_root_listed(root);
        }
        for boundary in batch {
            if let Some(reason) = boundary.rejection {
                let path = path_to_stored_string(&boundary.path);
                let name = boundary
                    .path
                    .file_name()
                    .unwrap_or_default()
                    .to_string_lossy();
                rejected_items.push(
                    crate::library_scan_unmatched::build_ignored_library_scan_item(
                        facet,
                        library_id,
                        crate::library_scan_unmatched::IgnoredLibraryScanItemArgs {
                            title_id: None,
                            session_id: Some(session_id),
                            library_path: &library_path,
                            item_path: &path,
                            display_name: &name,
                            query: &name,
                            year_hint: None,
                            reason_code: boundary.rejection_code.map_or_else(
                                || crate::LibraryScanReason::InvalidTitleBoundary.into(),
                                Into::into,
                            ),
                            error_message: Some(reason),
                            size_bytes: None,
                        },
                    ),
                );
                rejected += 1;
            } else {
                if !boundary.linked.is_empty() {
                    linked.insert(boundary.path.clone(), boundary.linked);
                }
                accepted.push(boundary.path);
            }
        }
    }
    let newly_rejected =
        crate::library_scan_unmatched::persist_changed_library_scan_unmatched_items(
            app,
            rejected_items,
        )
        .await?;
    // A boundary whose linked folder a scan already refused to convert, for a
    // reason that lasts while the links read as they did, is left alone.
    let refused = recorded_linked_folder_refusals(app, facet, library_id, &linked).await;
    if !refused.is_empty() {
        accepted.retain(|path| !refused.contains(path));
        linked.retain(|path, _| !refused.contains(path));
    }
    let coordinator = LibraryScanCoordinator::new(app.clone(), session_id.to_string());
    coordinator
        .register_discovery_batch(rejected + refused.len(), false)
        .await;
    coordinator
        .mark_title_match_completed(rejected + refused.len())
        .await;
    Ok(RefreshBoundaries {
        folders: accepted,
        linked,
        summary: LibraryScanSummary {
            unmatched: rejected,
            skipped: refused.len(),
            other_changes: newly_rejected,
            ..Default::default()
        },
    })
}

/// The boundaries among `linked` whose linked folder conversion a scan
/// already refused for a lasting reason, while their links read as they did
/// then: one catalog read for all of them.
pub(super) async fn recorded_linked_folder_refusals(
    app: &AppUseCase,
    facet: &MediaFacet,
    library_id: &str,
    linked: &LinkedFolders,
) -> HashSet<PathBuf> {
    if linked.is_empty() {
        return HashSet::new();
    }
    let ids = linked
        .keys()
        .map(|path| {
            let path = path_to_stored_string(path);
            crate::library_scan_unmatched::build_ignored_library_scan_item(
                facet,
                library_id,
                crate::library_scan_unmatched::IgnoredLibraryScanItemArgs {
                    title_id: None,
                    session_id: None,
                    library_path: "",
                    item_path: &path,
                    display_name: "",
                    query: "",
                    year_hint: None,
                    reason_code: crate::StoredPendingImportReason::parse(""),
                    error_message: None,
                    size_bytes: None,
                },
            )
            .id
        })
        .collect::<Vec<_>>();
    let stored = match app
        .services
        .library
        .library_scan_unmatched_items
        .get_library_scan_unmatched_items(&ids)
        .await
    {
        Ok(stored) => stored,
        Err(error) => {
            debug!(%error, "could not read recorded linked folder refusals");
            return HashSet::new();
        }
    };
    // Only a refusal that lasts is skipped, and only while every link of the
    // boundary still reads as it did when it was refused: one link read per
    // link of a boundary with such a refusal.
    let lasting = stored
        .into_iter()
        .filter(|item| {
            matches!(
                item.reason_code.known(),
                Some(crate::PendingImportReason::LinkedFolder(reason)) if reason.is_lasting()
            )
        })
        .filter_map(|item| {
            Some((
                crate::library_scan_unmatched::normalize_library_scan_item_path(&item.item_path),
                item.linked_target?,
            ))
        })
        .collect::<HashMap<_, _>>();
    let mut refused = HashSet::new();
    for (path, folders) in linked {
        let key = crate::library_scan_unmatched::normalize_library_scan_item_path(
            &path_to_stored_string(path),
        );
        let Some(recorded) = lasting.get(&key) else {
            continue;
        };
        if crate::library::linked_adoption::link_targets(folders)
            .await
            .is_some_and(|now| now == *recorded)
        {
            refused.insert(path.clone());
        }
    }
    refused
}

/// Linked folders discovery found, by the accepted boundary they belong to.
pub(super) type LinkedFolders = HashMap<PathBuf, Vec<LinkedFolder>>;

/// The linked folders of the boundary holding `path`, if any.
fn linked_folders_for(linked: &LinkedFolders, path: &Path) -> Vec<LinkedFolder> {
    if linked.is_empty() {
        return Vec::new();
    }
    path.ancestors()
        .find_map(|folder| linked.get(folder))
        .cloned()
        .unwrap_or_default()
}

/// The accepted boundary holding `path` that has linked folders, under which
/// a refused conversion is recorded; `path` itself when there is none.
fn linked_boundary_for(linked: &LinkedFolders, path: &Path) -> PathBuf {
    path.ancestors()
        .find(|folder| linked.contains_key(*folder))
        .unwrap_or(path)
        .to_path_buf()
}

/// Where a refresh, or a title scan, records a linked folder it could not
/// convert.
pub(super) struct RefreshRefusals<'a> {
    pub(super) facet: &'a MediaFacet,
    pub(super) library_id: &'a str,
    pub(super) library_path: &'a str,
    pub(super) session_id: Option<&'a str>,
}

impl RefreshRefusals<'_> {
    /// A linked folder a refresh could not convert is recorded as an ignored
    /// item under the refusal's code, as a full scan records it, and its
    /// candidate is skipped; the refresh goes on with the rest of the library.
    ///
    /// A conversion that went through clears the refusal recorded for `path`
    /// by an earlier scan.
    async fn skip<T>(
        &self,
        app: &AppUseCase,
        (result, adopted): (AppResult<T>, crate::library::linked_adoption::Adopted),
        path: &Path,
        linked: &[LinkedFolder],
        summary: &mut LibraryScanSummary,
    ) -> AppResult<Option<T>> {
        summary.other_changes += usize::from(adopted.converted);
        let error = match result {
            // A folder its title recorded that stays a link is recorded as
            // refused; the title's work goes on.
            Ok(value) => {
                if let Some(error) = adopted.refused {
                    self.record(app, &error, path, linked).await;
                } else if adopted.converted {
                    clear_linked_folder_refusal(app, self.facet, self.library_id, path).await;
                }
                return Ok(Some(value));
            }
            Err(error) if crate::library::linked_adoption::is_refusal(&error) => error,
            Err(error) => return Err(error),
        };
        self.record(app, &error, path, linked).await;
        summary.skipped += 1;
        Ok(None)
    }

    /// Bring the refusal recorded for `path` up to what became of its linked
    /// folders, the way [`Self::skip`] does, for work that goes on either
    /// way: a refusal is recorded and the folders stay links. Returns whether
    /// any was converted.
    pub(super) async fn settle(
        &self,
        app: &AppUseCase,
        (result, adopted): (AppResult<()>, crate::library::linked_adoption::Adopted),
        path: &Path,
        linked: &[LinkedFolder],
    ) -> AppResult<bool> {
        let converted = adopted.converted;
        match result {
            Ok(()) => {
                if let Some(error) = adopted.refused {
                    self.record(app, &error, path, linked).await;
                } else if converted {
                    clear_linked_folder_refusal(app, self.facet, self.library_id, path).await;
                }
                Ok(converted)
            }
            Err(error) if crate::library::linked_adoption::is_refusal(&error) => {
                self.record(app, &error, path, linked).await;
                Ok(converted)
            }
            Err(error) => Err(error),
        }
    }

    /// Record the refusal `error` of the linked folders of `path`.
    async fn record(
        &self,
        app: &AppUseCase,
        error: &AppError,
        path: &Path,
        linked: &[LinkedFolder],
    ) {
        warn!(
            path = %path.display(),
            error = %error,
            "linked title folder was not converted"
        );
        let item_path = path_to_stored_string(path);
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        let mut item = crate::library_scan_unmatched::build_ignored_library_scan_item(
            self.facet,
            self.library_id,
            crate::library_scan_unmatched::IgnoredLibraryScanItemArgs {
                title_id: None,
                session_id: self.session_id,
                library_path: self.library_path,
                item_path: &item_path,
                display_name: &name,
                query: &name,
                year_hint: None,
                reason_code: error.validation_reason().map_or_else(
                    || crate::LinkedFolderReason::ConversionFailed.into(),
                    crate::StoredPendingImportReason::parse,
                ),
                error_message: Some(error.to_string()),
                size_bytes: None,
            },
        );
        item.linked_target = crate::library::linked_adoption::link_targets(linked).await;
        if let Err(persist_error) =
            crate::library_scan_unmatched::persist_library_scan_unmatched_item(app, &item).await
        {
            warn!(
                path = %path.display(),
                error = %persist_error,
                "failed to persist linked folder refusal"
            );
        }
    }
}

/// Remove the refusal a scan recorded for the boundary `path`, now that its
/// linked folders were converted.
pub(super) async fn clear_linked_folder_refusal(
    app: &AppUseCase,
    facet: &MediaFacet,
    library_id: &str,
    path: &Path,
) {
    let item_path = crate::library_scan_unmatched::normalize_library_scan_item_path(
        &path_to_stored_string(path),
    );
    if let Err(error) = app
        .services
        .library
        .library_scan_unmatched_items
        .delete_library_scan_unmatched_item(library_id, facet.clone(), &item_path)
        .await
    {
        debug!(%error, path = %path.display(), "could not clear a linked folder refusal");
    }
}

/// Convert the linked folders in `folder`, which `title` already records,
/// once the folder still reads as that title's alone. A folder that no
/// longer does keeps its links: the refresh probes it as it is.
pub(super) async fn adopt_owned(
    app: &AppUseCase,
    title: &Title,
    folder: &Path,
    linked: &[LinkedFolder],
    roots: &ResolvedRoots,
) -> (AppResult<()>, crate::library::linked_adoption::Adopted) {
    if linked.is_empty() {
        return (Ok(()), Default::default());
    }
    adopting(linked.to_vec(), roots, async {
        if let Err(error) =
            crate::library::discovery::ensure_scanned_folder_holds_no_child_titles(folder, title)
                .await
        {
            warn!(
                folder = %folder.display(),
                error = %error,
                "background refresh: a title's folder holding linked folders does not read as that title's alone; they stay links"
            );
            return Ok(());
        }
        adopt_pending(app, None).await?;
        // A folder that stays a link is recorded as refused; the title is
        // probed either way.
        let _ = convert_adopted(None).await;
        Ok(())
    })
    .await
}

pub(super) async fn background_refresh_series(
    app: &AppUseCase,
    actor: &User,
    facet: &MediaFacet,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    cancel_token: Option<tokio_util::sync::CancellationToken>,
) -> AppResult<LibraryScanSummary> {
    let started_at = Instant::now();
    let coordinator = LibraryScanCoordinator::new(app.clone(), session_id.to_string());
    let root = require_directory_library_path(library_path)?;

    let RefreshBoundaries {
        folders,
        linked: linked_folders,
        mut summary,
    } = refresh_title_boundaries(app, facet, library_id, root, session_id, cancel_token).await?;
    let refusals = RefreshRefusals {
        facet,
        library_id,
        library_path,
        session_id: Some(session_id),
    };
    let linked_roots = ResolvedRoots::default();
    coordinator
        .register_discovery_batch(folders.len(), false)
        .await;
    coordinator.publish_progress().await;

    let mut metadata_lookup_stats = MetadataLookupBatchStats::default();
    let pool_policy =
        LibraryScanMediaAnalysisPolicy::background_refresh(app, session_id, None).await;
    let mut executor = LibraryScanMediaAnalysisPool::for_policy(app, actor, pool_policy).await?;
    let metadata_language = app.metadata_language().await;

    // Loaded once per refresh run so the per-title root heal (#224) costs no
    // query when a title's root id is already correct.
    let library = app
        .library_by_id_for_scan_root_heal(library_id)
        .await
        .unwrap_or(None);
    let library_ids = vec![library_id.to_string()];
    let mut existing_titles =
        load_titles_for_background_refresh(app, facet.clone(), &library_ids, &mut summary).await?;
    let locations = title_locations(&existing_titles);
    let (
        mut existing_titles_by_name,
        mut existing_titles_by_tvdb_id,
        mut existing_titles_by_imdb_id,
        mut existing_titles_by_tmdb_id,
        mut existing_titles_by_provider_id,
    ) = build_series_title_indexes(&existing_titles);
    let mut existing_titles_by_folder_path = build_series_title_folder_path_index(&existing_titles);

    let mut unknown_folders = Vec::new();
    for folder in folders {
        summary.scanned += 1;
        let folder_key = path_to_stored_string(&folder);
        let owner_index = crate::stored_paths::folder_path_identity_key(&folder_key)
            .and_then(|key| existing_titles_by_folder_path.get(&key).copied());
        if let Some(index) = owner_index {
            let linked = linked_folders_for(&linked_folders, &folder);
            let adopted = refusals
                .skip(
                    app,
                    adopt_owned(
                        app,
                        &existing_titles[index],
                        &folder,
                        &linked,
                        &linked_roots,
                    )
                    .await,
                    &folder,
                    &linked,
                    &mut summary,
                )
                .await?;
            if adopted.is_none() {
                coordinator.mark_title_match_completed(1).await;
                continue;
            }
            let title = &mut existing_titles[index];
            heal_scanned_title_root_folder_id(app, library.as_ref(), title).await?;
            maybe_probe_existing_series_title_for_background_refresh(
                app,
                title,
                &folder,
                session_id,
                &mut executor,
                &mut summary,
            )
            .await?;
        } else {
            unknown_folders.push(folder);
        }
        coordinator.mark_title_match_completed(1).await;
        executor.pump().await?;
    }

    for folder_batch in unknown_folders.chunks(LIBRARY_SCAN_SERIES_BATCH_SIZE) {
        let prepared_candidates =
            prepare_series_library_scan_candidates(folder_batch, None).await?;
        let mut unresolved_candidates = Vec::new();

        for mut candidate in prepared_candidates {
            candidate.linked_folders = linked_folders_for(&linked_folders, &candidate.folder_path);
            let candidate_path = candidate.folder_path.clone();
            let linked = candidate.linked_folders.clone();
            let result = adopting(
                linked,
                &linked_roots,
                process_series_refresh_candidate(
                    app,
                    library.as_ref(),
                    facet,
                    library_id,
                    library_path,
                    session_id,
                    candidate,
                    &mut executor,
                    &mut existing_titles,
                    &mut existing_titles_by_name,
                    &mut existing_titles_by_tvdb_id,
                    &mut existing_titles_by_imdb_id,
                    &mut existing_titles_by_tmdb_id,
                    &mut existing_titles_by_provider_id,
                    &mut existing_titles_by_folder_path,
                    &mut summary,
                ),
            )
            .await;
            let candidate = refusals
                .skip(
                    app,
                    result,
                    &linked_boundary_for(&linked_folders, &candidate_path),
                    &linked_folders_for(&linked_folders, &candidate_path),
                    &mut summary,
                )
                .await?
                .flatten();
            if let Some(candidate) = candidate {
                unresolved_candidates.push(candidate);
            } else {
                coordinator.mark_title_match_completed(1).await;
            }
        }
        executor.pump().await?;

        let (ready_candidate_batches, batch_search_results) = resolve_refresh_metadata_batches(
            app.services.library.metadata_gateway.clone(),
            &metadata_language,
            &coordinator,
            unresolved_candidates,
            &mut metadata_lookup_stats,
            build_series_metadata_batch_stats,
            series_candidate_batch_search_keys,
            "background series metadata search chunk unexpectedly empty",
            None,
        )
        .await?;

        for ready_candidates in ready_candidate_batches {
            for candidate in ready_candidates {
                let candidate_path = candidate.folder_path.clone();
                let linked = candidate.linked_folders.clone();
                let result = adopting(
                    linked,
                    &linked_roots,
                    process_resolved_series_refresh_candidate(
                        app,
                        library.as_ref(),
                        actor,
                        facet,
                        library_id,
                        library_path,
                        session_id,
                        candidate,
                        &batch_search_results,
                        &mut executor,
                        &mut existing_titles,
                        &mut existing_titles_by_name,
                        &mut existing_titles_by_tvdb_id,
                        &mut existing_titles_by_imdb_id,
                        &mut existing_titles_by_tmdb_id,
                        &mut existing_titles_by_provider_id,
                        &mut existing_titles_by_folder_path,
                        &mut summary,
                    ),
                )
                .await;
                refusals
                    .skip(
                        app,
                        result,
                        &linked_boundary_for(&linked_folders, &candidate_path),
                        &linked_folders_for(&linked_folders, &candidate_path),
                        &mut summary,
                    )
                    .await?;
                coordinator.mark_title_match_completed(1).await;
            }

            coordinator.publish_progress().await;
            executor.pump().await?;
        }
    }

    executor.close_input();
    summary.absorb(&executor.finish().await?);
    summary.other_changes += moved_title_count(&locations, &existing_titles);
    coordinator.publish_progress().await;

    debug!(
        path = %library_path,
        facet = facet.as_str(),
        scanned = summary.scanned,
        imported = summary.imported,
        matched = summary.matched,
        skipped = summary.skipped,
        unmatched = summary.unmatched,
        metadata_lookups = metadata_lookup_stats.logical_lookups,
        metadata_lookup_requests_executed = metadata_lookup_stats.executed_requests,
        metadata_lookup_requests_coalesced = metadata_lookup_stats.coalesced_requests,
        elapsed_ms = elapsed_ms_u64(started_at),
        "background library refresh completed"
    );

    match app.refresh_stale_media_analysis(library_id).await {
        Ok(analysed) => summary.other_changes += analysed as usize,
        Err(error) => warn!(%error, library_id, "stale media analysis refresh failed"),
    }

    Ok(summary)
}

pub(super) async fn background_refresh_movies(
    app: &AppUseCase,
    actor: &User,
    library_id: &str,
    library_path: &str,
    session_id: &str,
    cancel_token: Option<tokio_util::sync::CancellationToken>,
) -> AppResult<LibraryScanSummary> {
    let started_at = Instant::now();
    let coordinator = LibraryScanCoordinator::new(app.clone(), session_id.to_string());
    let root = require_directory_library_path(library_path)?;

    let RefreshBoundaries {
        folders,
        linked: linked_folders,
        mut summary,
    } = refresh_title_boundaries(
        app,
        &MediaFacet::Movie,
        library_id,
        root,
        session_id,
        cancel_token,
    )
    .await?;
    let refusals = RefreshRefusals {
        facet: &MediaFacet::Movie,
        library_id,
        library_path,
        session_id: Some(session_id),
    };
    let linked_roots = ResolvedRoots::default();
    let entries = folders
        .into_iter()
        .map(|path| MovieTopLevelEntry { path, is_dir: true })
        .collect::<Vec<_>>();
    coordinator
        .register_discovery_batch(entries.len(), false)
        .await;
    coordinator.publish_progress().await;

    let mut metadata_lookup_stats = MetadataLookupBatchStats::default();
    let pool_policy =
        LibraryScanMediaAnalysisPolicy::background_refresh(app, session_id, None).await;
    let mut executor = LibraryScanMediaAnalysisPool::for_policy(app, actor, pool_policy).await?;
    // Loaded once per refresh run so the per-title root heal (#224) costs no
    // query when a title's root id is already correct.
    let library = app
        .library_by_id_for_scan_root_heal(library_id)
        .await
        .unwrap_or(None);
    let library_ids = vec![library_id.to_string()];
    let mut existing_titles =
        load_titles_for_background_refresh(app, MediaFacet::Movie, &library_ids, &mut summary)
            .await?;
    let locations = title_locations(&existing_titles);
    let (
        mut existing_titles_by_name,
        mut existing_titles_by_smg_id,
        mut existing_titles_by_tvdb_id,
        mut existing_titles_by_imdb_id,
        mut existing_titles_by_tmdb_id,
    ) = build_movie_title_indexes(&existing_titles);
    let existing_title_ids = existing_titles
        .iter()
        .map(|title| title.id.clone())
        .collect::<Vec<_>>();
    let collections_by_title = app
        .services
        .catalog
        .shows
        .list_collections_for_titles(&existing_title_ids)
        .await
        .unwrap_or_default();

    let mut existing_titles_by_probe_path =
        build_movie_probe_path_indexes(root, &existing_titles, &collections_by_title);

    let mut unknown_entries = Vec::new();
    let metadata_language = app.metadata_language().await;
    for entry in entries {
        summary.scanned += 1;
        let owner_index =
            crate::stored_paths::folder_path_identity_key(&path_to_stored_string(&entry.path))
                .and_then(|key| existing_titles_by_probe_path.get(&key).copied());
        if let Some(index) = owner_index {
            let linked = linked_folders_for(&linked_folders, &entry.path);
            let adopted = refusals
                .skip(
                    app,
                    adopt_owned(
                        app,
                        &existing_titles[index],
                        &entry.path,
                        &linked,
                        &linked_roots,
                    )
                    .await,
                    &entry.path,
                    &linked,
                    &mut summary,
                )
                .await?;
            if adopted.is_none() {
                coordinator.mark_title_match_completed(1).await;
                continue;
            }
            let title = &mut existing_titles[index];
            heal_scanned_title_root_folder_id(app, library.as_ref(), title).await?;
            let title = &*title;
            let collections = collections_by_title
                .get(&title.id)
                .cloned()
                .unwrap_or_default();
            maybe_probe_existing_movie_title_for_background_refresh(
                app,
                title,
                &collections,
                &entry,
                session_id,
                &mut executor,
                &mut summary,
            )
            .await?;
        } else {
            unknown_entries.push(entry);
        }
        coordinator.mark_title_match_completed(1).await;
        executor.pump().await?;
    }

    for entry_chunk in unknown_entries.chunks(LIBRARY_SCAN_MOVIE_BATCH_SIZE) {
        let prepared_entries = prepare_movie_library_scan_entries(
            app.services.library.library_scanner.clone(),
            entry_chunk,
            library_path,
            None,
        )
        .await?;
        let mut unresolved_candidates = Vec::new();

        for mut candidate in prepared_entries {
            candidate.linked_folders =
                linked_folders_for(&linked_folders, Path::new(&candidate.file.path));
            let candidate_path = PathBuf::from(&candidate.file.path);
            let linked = candidate.linked_folders.clone();
            let result = adopting(
                linked,
                &linked_roots,
                process_movie_refresh_candidate(
                    app,
                    library.as_ref(),
                    actor,
                    library_id,
                    candidate,
                    &mut executor,
                    &mut existing_titles,
                    &mut existing_titles_by_name,
                    &mut existing_titles_by_tvdb_id,
                    &mut existing_titles_by_imdb_id,
                    &mut existing_titles_by_tmdb_id,
                    root,
                    &mut existing_titles_by_probe_path,
                    &mut summary,
                ),
            )
            .await;
            let candidate = refusals
                .skip(
                    app,
                    result,
                    &linked_boundary_for(&linked_folders, &candidate_path),
                    &linked_folders_for(&linked_folders, &candidate_path),
                    &mut summary,
                )
                .await?
                .flatten();
            if let Some(candidate) = candidate {
                unresolved_candidates.push(candidate);
            } else {
                coordinator.mark_title_match_completed(1).await;
            }
        }
        executor.pump().await?;

        let (ready_candidate_batches, batch_search_results) = resolve_refresh_metadata_batches(
            app.services.library.metadata_gateway.clone(),
            &metadata_language,
            &coordinator,
            unresolved_candidates,
            &mut metadata_lookup_stats,
            build_movie_metadata_batch_stats,
            movie_candidate_batch_search_keys,
            "background movie metadata search chunk unexpectedly empty",
            None,
        )
        .await?;

        for ready_candidates in ready_candidate_batches {
            for candidate in ready_candidates {
                let candidate_path = PathBuf::from(&candidate.file.path);
                let linked = candidate.linked_folders.clone();
                let result = adopting(
                    linked,
                    &linked_roots,
                    process_resolved_movie_refresh_candidate(
                        app,
                        library.as_ref(),
                        actor,
                        library_id,
                        candidate,
                        &batch_search_results,
                        &mut executor,
                        &mut existing_titles,
                        &mut existing_titles_by_name,
                        &mut existing_titles_by_smg_id,
                        &mut existing_titles_by_tvdb_id,
                        &mut existing_titles_by_imdb_id,
                        &mut existing_titles_by_tmdb_id,
                        root,
                        &mut existing_titles_by_probe_path,
                        &mut summary,
                    ),
                )
                .await;
                refusals
                    .skip(
                        app,
                        result,
                        &linked_boundary_for(&linked_folders, &candidate_path),
                        &linked_folders_for(&linked_folders, &candidate_path),
                        &mut summary,
                    )
                    .await?;
                coordinator.mark_title_match_completed(1).await;
            }

            coordinator.publish_progress().await;
            executor.pump().await?;
        }
    }

    executor.close_input();
    summary.absorb(&executor.finish().await?);
    summary.other_changes += moved_title_count(&locations, &existing_titles);
    coordinator.publish_progress().await;

    debug!(
        path = %library_path,
        scanned = summary.scanned,
        imported = summary.imported,
        matched = summary.matched,
        skipped = summary.skipped,
        unmatched = summary.unmatched,
        metadata_lookups = metadata_lookup_stats.logical_lookups,
        metadata_lookup_requests_executed = metadata_lookup_stats.executed_requests,
        metadata_lookup_requests_coalesced = metadata_lookup_stats.coalesced_requests,
        elapsed_ms = elapsed_ms_u64(started_at),
        "background movie refresh completed"
    );

    match app.refresh_stale_media_analysis(library_id).await {
        Ok(analysed) => summary.other_changes += analysed as usize,
        Err(error) => warn!(%error, library_id, "stale media analysis refresh failed"),
    }

    Ok(summary)
}

#[cfg(all(test, unit_test_group = "4"))]
mod tests {
    #[cfg(unix)]
    use crate::library_discovery::list_child_directories;

    #[cfg(unix)]
    #[tokio::test]
    async fn list_child_directories_deduplicates_symlinked_show_folders() {
        use std::os::unix::fs::symlink;

        let dir = tempfile::tempdir().expect("tempdir");
        let target = dir.path().join("Real Show");
        let link = dir.path().join("Linked Show");
        std::fs::create_dir_all(&target).expect("target dir");
        symlink(&target, &link).expect("symlink");

        let child_dirs = list_child_directories(dir.path())
            .await
            .expect("child dirs");

        assert_eq!(child_dirs, vec![link]);
    }
}

#[cfg(all(test, unix, unit_test_group = "4"))]
mod dead_link_tests {
    use super::*;

    /// A movie folder with a file, a live link and a dead one: the files the
    /// refresh compares, and the reads made for them.
    async fn compared(hides_links: bool) -> (Vec<String>, usize) {
        let root_dir = tempfile::tempdir().unwrap();
        let outside_dir = tempfile::tempdir().unwrap();
        let root = root_dir.path().canonicalize().unwrap();
        let outside = outside_dir.path().canonicalize().unwrap();
        let folder = root.join("Example Film Alpha (2026)");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("file.mkv"), b"film").unwrap();
        std::fs::write(outside.join("target.mkv"), b"film").unwrap();
        for (target, name) in [("target.mkv", "live.mkv"), ("gone.mkv", "dead.mkv")] {
            std::os::unix::fs::symlink(outside.join(target), folder.join(name)).unwrap();
        }
        let disk = crate::disk::Disk::process();
        let _roots = crate::disk::test_support::install_volumes(
            &disk,
            [(root.clone(), crate::disk::VolumeClass::LibraryRoot)],
        );
        let reads = if hides_links {
            crate::disk::test_support::list_links_as_files(&disk, &root)
        } else {
            crate::disk::test_support::count_reads(&disk, &root)
        }
        .unwrap();
        let files = ["file.mkv", "live.mkv", "dead.mkv"]
            .map(|name| LibraryFile {
                path: path_to_stored_string(folder.join(name)),
                display_name: name.to_string(),
                nfo_path: None,
                size_bytes: None,
                source_signature_scheme: None,
                source_signature_value: None,
            })
            .to_vec();
        let kept = without_dead_links(&folder, files).await;
        let names = kept.into_iter().map(|file| file.display_name).collect();
        (names, reads.followed_reads())
    }

    #[tokio::test]
    async fn a_refresh_compares_no_dead_link_where_listings_hide_links() {
        let (names, reads) = compared(true).await;
        assert_eq!(names, ["file.mkv", "live.mkv"]);
        assert_eq!(reads, 3);
    }

    #[tokio::test]
    async fn a_refresh_reads_no_file_again_where_listings_show_links() {
        if crate::disk::Disk::process()
            .listings_hide_links_at(std::env::temp_dir())
            .await
        {
            return;
        }
        assert_eq!(compared(false).await.1, 0);
    }
}
