use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio_util::sync::CancellationToken;

use super::*;
use crate::disk::{Disk, EntryKind, PathFaultCause};
use crate::domain_events::DomainEventActor;
use crate::library_discovery::{
    BackgroundRefreshProbeOutcome, MovieTopLevelEntry, elapsed_ms_u64, matching_movie_nfo_path,
    run_background_refresh_probe_with_delta,
};
use crate::library_scan::LibraryDirectoryScanResult;
use crate::library_scan_coordinator::LibraryScanCoordinator;
use crate::library_scan_helpers::{
    LibraryScanSessionDropGuard, spawn_library_discovery_queue,
    wait_for_projected_library_scan_session,
};
use crate::library_scan_metadata::{
    LIBRARY_SCAN_METADATA_SEARCH_BATCH_SIZE, MetadataLookupBatchStats, MetadataSearchResults,
    PreparedMovieLibraryScanCandidate, PreparedSeriesLibraryScanCandidate,
    build_movie_metadata_batch_stats, build_series_metadata_batch_stats,
    movie_candidate_batch_search_keys, prepare_movie_library_scan_entries,
    prepare_series_library_scan_candidates, resolve_refresh_metadata_batches,
    select_movie_metadata_from_batch_results, select_series_metadata_from_batch_results,
    series_candidate_batch_search_keys,
};
use crate::library_scan_titles::{
    TitleNameIndex, append_movie_title, append_series_title, build_movie_probe_path_indexes,
    build_movie_title_indexes, build_new_title_from_metadata_match,
    build_series_title_folder_path_index, build_series_title_indexes, title_year_compatible,
    update_movie_probe_path_index, update_series_title_folder_path_index,
};
use crate::library_scan_unmatched::{
    build_movie_unmatched_scan_item, build_series_unmatched_scan_item,
    clear_library_scan_unmatched_item, format_library_scan_unmatched_search_attempts,
    normalize_library_scan_item_path, persist_library_scan_unmatched_item,
    reconcile_library_scan_unmatched_items, reconcile_title_scan_unmatched_items,
};
use crate::settings::settings::{
    effective_scan_roots_from_root_folders, root_folder_entries_from_library_roots,
};
use scryer_domain::{DomainEventPayload, JobRunCompletedEventData, JobRunFailedEventData};
use tracing::{debug, warn};

const LIBRARY_SCAN_MOVIE_BATCH_SIZE: usize = 32;
const LIBRARY_SCAN_SERIES_BATCH_SIZE: usize = 8;
const TITLE_SCAN_FILE_BATCH_SIZE: usize = 128;

crate::reason_codes! {
    /// How far a library deletion has got.
    enum LibraryDeletionPhase {
        /// The deletion was accepted and has not started.
        Queued => "queued",
        /// The titles are being deleted, a chunk at a time.
        Deleting => "deleting",
        /// The library and its titles are gone.
        Completed => "completed",
    }
}

#[derive(serde::Serialize)]
#[serde(rename_all = "camelCase")]
struct LibraryDeletionProgress<'a> {
    status: &'static str,
    phase: LibraryDeletionPhase,
    library_id: &'a str,
    /// Titles the library had when the job listed them.
    total: usize,
    /// Titles this phase has finished.
    processed: usize,
}

/// The run a library deletion job reports its progress to.
pub(crate) struct LibraryDeletionTracker {
    run: JobRunRecord,
    library_id: String,
    total: usize,
}

#[path = "scan/candidates.rs"]
mod scan_candidates;
#[path = "scan/full.rs"]
mod scan_full;
#[path = "scan/layout_evidence.rs"]
mod scan_layout_evidence;
#[path = "scan/metadata_refresh.rs"]
mod scan_metadata_refresh;
#[path = "scan/pipeline.rs"]
mod scan_pipeline;
#[path = "scan/refresh.rs"]
mod scan_refresh;
#[path = "scan/title_files.rs"]
pub(crate) mod scan_title_files;
#[path = "scan/title_finalize.rs"]
mod scan_title_finalize;
#[path = "scan/title_scan.rs"]
mod scan_title_scan;

#[cfg(all(test, unix))]
pub(crate) use scan_candidates::create_title_without_hydration_for_library_scan;
use scan_candidates::{
    heal_scanned_title_root_folder_id, process_movie_full_scan_candidate,
    process_movie_refresh_candidate, process_resolved_movie_full_scan_candidate,
    process_resolved_movie_refresh_candidate, process_resolved_series_full_scan_candidate,
    process_resolved_series_refresh_candidate, process_series_full_scan_candidate,
    process_series_refresh_candidate, scan_episodic_title_directory_for_progress_metrics,
};
use scan_full::{scan_library_movies, scan_library_series};
use scan_pipeline::{
    LibraryScanPipelineKind, LibraryScanPipelineRequest, run_library_scan_pipeline,
};
use scan_refresh::{
    background_refresh_movies, background_refresh_series,
    maybe_probe_existing_series_title_for_background_refresh,
};
pub(crate) use scan_title_files::{
    FileSourceSnapshot, PlannedTitleScanFile, PlannedTitleScanRecord,
    file_source_snapshot_from_library_file, file_source_snapshot_from_path,
};
use scan_title_files::{
    TitleScanLayoutSummary, classify_title_scan_layout, file_source_snapshot_and_volume_from_path,
    title_media_file_matches_snapshot, title_media_file_quick_proof_changed,
};
use scan_title_finalize::finalize_movie_scan_file;
pub(crate) use scan_title_finalize::{ScannedEpisodeCompletions, finalize_title_scan_file};
#[cfg(test)]
pub(crate) use scan_title_scan::movie_role_scoring_context;
pub(crate) use scan_title_scan::{LibraryRootState, library_root_state};
use scan_title_scan::{LibraryScanMediaAnalysisPolicy, LibraryScanMediaAnalysisPool};

/// Destination for matched title work. Implemented by the media-analysis pool
/// (direct dispatch for background refresh and one-off scans) and by the full-scan
/// pipeline's staging sink (rendezvous with candidate inventory).
trait LibraryScanTitleWorkQueue: Send {
    fn enqueue(&mut self, work: LibraryScanTitleWork) -> bool;
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum LibraryScanTitleWalkMode {
    Full,
    Additive,
    OneOff,
    FolderReconciliation,
}

impl LibraryScanTitleWalkMode {
    fn as_file_finalize_mode(self) -> LibraryScanMode {
        match self {
            Self::Additive => LibraryScanMode::Additive,
            Self::Full | Self::OneOff | Self::FolderReconciliation => LibraryScanMode::Full,
        }
    }
}

#[derive(Clone, Debug, Default)]
struct LibraryScanMovieCleanupContext {
    canonical_folder_path: Option<String>,
    scan_folder_path: Option<String>,
    stale_collection_ids: Vec<String>,
}

#[derive(Clone, Debug)]
enum LibraryScanTitleFacetPlan {
    Movie(LibraryScanMovieCleanupContext),
    Episodic,
}

#[derive(Clone, Debug)]
pub(crate) struct LibraryScanTitleWork {
    title: Title,
    facet_plan: LibraryScanTitleFacetPlan,
    scope: LibraryScanTitleWorkScope,
    mode: LibraryScanTitleWalkMode,
    created_in_scan: bool,
    /// Whether a first scan of the title judges which Library numbering its
    /// files were named in. Off only where the files' names are Scryer's own.
    judge_library_layout: bool,
    /// Linked folders the walk that listed this work's files found in the
    /// title's folder; the title walk converts them.
    linked_folders: Vec<std::path::PathBuf>,
}

impl LibraryScanTitleWork {
    fn discovered_file_count(&self) -> usize {
        self.scope.discovered_file_count()
    }

    fn discovered_files(&self) -> Option<&Vec<LibraryFile>> {
        self.scope.discovered_files()
    }

    fn discovered_files_mut(&mut self) -> Option<&mut Vec<LibraryFile>> {
        self.scope.discovered_files_mut()
    }

    fn has_full_folder_coverage(&self) -> bool {
        self.scope.has_full_folder_coverage()
    }

    fn requires_folder_enumeration(&self) -> bool {
        matches!(self.scope, LibraryScanTitleWorkScope::FullFolder)
    }
}

#[derive(Clone, Debug)]
enum LibraryScanTitleWorkScope {
    FullFolder,
    PreEnumeratedFullFolder(Vec<LibraryFile>),
    ScopedFiles(Vec<LibraryFile>),
}

impl LibraryScanTitleWorkScope {
    fn discovered_file_count(&self) -> usize {
        self.discovered_files().map_or_default(Vec::len)
    }

    fn discovered_files(&self) -> Option<&Vec<LibraryFile>> {
        match self {
            Self::FullFolder => None,
            Self::PreEnumeratedFullFolder(files) | Self::ScopedFiles(files) => Some(files),
        }
    }

    fn discovered_files_mut(&mut self) -> Option<&mut Vec<LibraryFile>> {
        match self {
            Self::FullFolder => None,
            Self::PreEnumeratedFullFolder(files) | Self::ScopedFiles(files) => Some(files),
        }
    }

    fn has_full_folder_coverage(&self) -> bool {
        matches!(self, Self::FullFolder | Self::PreEnumeratedFullFolder(_))
    }

    fn into_discovered_files(self) -> Option<Vec<LibraryFile>> {
        match self {
            Self::FullFolder => None,
            Self::PreEnumeratedFullFolder(files) | Self::ScopedFiles(files) => Some(files),
        }
    }

    fn merge(&mut self, other: Self) {
        let current = std::mem::replace(self, Self::ScopedFiles(Vec::new()));
        *self = match (current, other) {
            (Self::FullFolder, _) | (_, Self::FullFolder) => Self::FullFolder,
            (Self::PreEnumeratedFullFolder(mut existing), Self::PreEnumeratedFullFolder(files))
            | (Self::PreEnumeratedFullFolder(mut existing), Self::ScopedFiles(files)) => {
                append_unique_library_files(&mut existing, files);
                Self::PreEnumeratedFullFolder(existing)
            }
            (Self::ScopedFiles(mut existing), Self::ScopedFiles(files)) => {
                append_unique_library_files(&mut existing, files);
                Self::ScopedFiles(existing)
            }
            (Self::ScopedFiles(mut existing), Self::PreEnumeratedFullFolder(files)) => {
                append_unique_library_files(&mut existing, files);
                Self::PreEnumeratedFullFolder(existing)
            }
        };
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct LibraryTitleWalkResult {
    summary: LibraryScanSummary,
}

fn append_unique_library_files(target: &mut Vec<LibraryFile>, files: Vec<LibraryFile>) -> usize {
    let mut added = 0usize;

    for file in files {
        if target.iter().any(|existing| existing.path == file.path) {
            continue;
        }

        target.push(file);
        added = added.saturating_add(1);
    }

    added
}

fn normalized_movie_work_folder(path: Option<&str>) -> Option<String> {
    path.map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToString::to_string)
}

fn movie_work_folders_match(left: Option<&str>, right: Option<&str>) -> bool {
    match (
        normalized_movie_work_folder(left),
        normalized_movie_work_folder(right),
    ) {
        (Some(left), Some(right)) => crate::stored_paths::folder_paths_match(&left, &right),
        (None, None) => true,
        _ => false,
    }
}

fn merge_library_scan_title_work(
    workset: &mut HashMap<String, LibraryScanTitleWork>,
    work: LibraryScanTitleWork,
) -> bool {
    let title_id = work.title.id.clone();
    match workset.get_mut(&title_id) {
        Some(existing) => {
            if let (
                LibraryScanTitleFacetPlan::Movie(existing_cleanup),
                LibraryScanTitleFacetPlan::Movie(new_cleanup),
            ) = (&mut existing.facet_plan, &work.facet_plan)
            {
                let existing_folder_path = existing_cleanup
                    .canonical_folder_path
                    .as_deref()
                    .or(existing_cleanup.scan_folder_path.as_deref());
                if !movie_work_folders_match(
                    existing_folder_path,
                    new_cleanup.scan_folder_path.as_deref(),
                ) {
                    for collection_id in &new_cleanup.stale_collection_ids {
                        if !existing_cleanup
                            .stale_collection_ids
                            .contains(collection_id)
                        {
                            existing_cleanup
                                .stale_collection_ids
                                .push(collection_id.clone());
                        }
                    }
                    return false;
                }

                if existing_cleanup.canonical_folder_path.is_none() {
                    existing_cleanup.canonical_folder_path =
                        new_cleanup.canonical_folder_path.clone();
                }
            }

            existing.scope.merge(work.scope);
            for linked in work.linked_folders {
                if !existing.linked_folders.contains(&linked) {
                    existing.linked_folders.push(linked);
                }
            }

            if let (
                LibraryScanTitleFacetPlan::Movie(existing_cleanup),
                LibraryScanTitleFacetPlan::Movie(new_cleanup),
            ) = (&mut existing.facet_plan, work.facet_plan)
            {
                for collection_id in new_cleanup.stale_collection_ids {
                    if !existing_cleanup
                        .stale_collection_ids
                        .contains(&collection_id)
                    {
                        existing_cleanup.stale_collection_ids.push(collection_id);
                    }
                }
            }

            existing.title = work.title;
            existing.mode = work.mode;
            existing.created_in_scan |= work.created_in_scan;
            existing.judge_library_layout &= work.judge_library_layout;
            true
        }
        None => {
            if let LibraryScanTitleFacetPlan::Movie(cleanup) = &work.facet_plan {
                let canonical_folder_path = cleanup
                    .canonical_folder_path
                    .as_deref()
                    .or(cleanup.scan_folder_path.as_deref());
                if !movie_work_folders_match(
                    canonical_folder_path,
                    cleanup.scan_folder_path.as_deref(),
                ) {
                    return false;
                }
            }
            workset.insert(title_id, work);
            true
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
struct TitleScanProgressDelta {
    completed: usize,
    failed: usize,
}

impl TitleScanProgressDelta {
    fn completed(count: usize) -> Self {
        Self {
            completed: count,
            failed: 0,
        }
    }

    fn failed(count: usize) -> Self {
        Self {
            completed: 0,
            failed: count,
        }
    }

    fn total(self) -> usize {
        self.completed.saturating_add(self.failed)
    }

    fn absorb(&mut self, other: Self) {
        self.completed = self.completed.saturating_add(other.completed);
        self.failed = self.failed.saturating_add(other.failed);
    }
}

#[derive(Clone, Debug, Default)]
pub(crate) struct TitleScanFinalizeOutcome {
    progress: TitleScanProgressDelta,
    title_updated: bool,
    file_id: Option<String>,
}

#[derive(Clone, Debug)]
enum StartedLibraryScanOutcome {
    Completed(LibraryScanSummary),
    Canceled(LibraryScanSummary),
}

struct StartedLibraryScanRequest {
    actor: User,
    facet: MediaFacet,
    library_id: String,
    library_paths: Vec<String>,
    session_id: String,
    started_at: chrono::DateTime<chrono::Utc>,
    mode: LibraryScanMode,
    scan_hints: Option<LibraryScanHintSet>,
}

#[derive(Debug)]
struct InvalidLibraryRoot {
    path: String,
    reason: String,
    /// Why nothing is known of a root on a network share. `None` for a root
    /// the disk answered about.
    refusal: Option<AppError>,
}

pub(crate) fn library_scan_cancel_requested(token: Option<&CancellationToken>) -> bool {
    token.is_some_and(CancellationToken::is_cancelled)
}

/// Folds the pending file progress into the live session now; the event log
/// gets it every few hundred files or quarter second, and at the walk's
/// final flush.
async fn flush_title_scan_progress_batch(
    app: &AppUseCase,
    session_id: Option<&str>,
    pending_progress: &mut TitleScanProgressDelta,
) {
    flush_title_scan_progress(app, session_id, pending_progress, false).await;
}

/// [`flush_title_scan_progress_batch`] that also appends any file progress
/// the event log has not caught up on yet.
async fn flush_title_scan_progress_final(
    app: &AppUseCase,
    session_id: Option<&str>,
    pending_progress: &mut TitleScanProgressDelta,
) {
    flush_title_scan_progress(app, session_id, pending_progress, true).await;
}

async fn flush_title_scan_progress(
    app: &AppUseCase,
    session_id: Option<&str>,
    pending_progress: &mut TitleScanProgressDelta,
    force: bool,
) {
    let Some(session_id) = session_id else {
        *pending_progress = TitleScanProgressDelta::default();
        return;
    };
    if pending_progress.total() == 0 && !force {
        return;
    }

    let delta = std::mem::take(pending_progress);
    let coordinator = LibraryScanCoordinator::new(app.clone(), session_id.to_string());
    // One flush is one transaction: the completed/failed deltas and the
    // coalesced progress event are the same events in the same order, they
    // just no longer each pay a commit (and two fsyncs) of their own.
    coordinator
        .mark_file_progress_and_publish_when_due(delta.completed, delta.failed, force)
        .await;
}

fn slug_from_library_name(name: &str) -> String {
    let mut slug = String::new();
    let mut previous_dash = false;
    for ch in name.trim().chars() {
        if ch.is_ascii_alphanumeric() {
            slug.push(ch.to_ascii_lowercase());
            previous_dash = false;
        } else if !previous_dash && !slug.is_empty() {
            slug.push('-');
            previous_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "library".to_string()
    } else {
        slug
    }
}

pub(crate) fn normalize_library_root_drafts(
    mut roots: Vec<LibraryRootDraft>,
) -> AppResult<Vec<LibraryRootDraft>> {
    let mut normalized = Vec::new();
    let mut seen = HashSet::new();
    let mut seen_ids = HashSet::new();
    let mut saw_default = false;
    for mut root in roots.drain(..) {
        root.path = scryer_domain::trim_library_root_path(&root.path);
        if root.path.is_empty() {
            continue;
        }
        let key = normalize_library_root_path(&root.path);
        if !seen.insert(key) {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootDuplicated,
                "library roots must be unique within a library",
            ));
        }
        // One stored root is one entry: naming its id twice would read as
        // repointing it and adding a new root in the same edit.
        if let Some(id) = root.id.as_deref()
            && !seen_ids.insert(id.to_string())
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootIdDuplicated,
                format!("library root id '{id}' is listed more than once"),
            ));
        }
        if root.is_default {
            if saw_default {
                root.is_default = false;
            } else {
                saw_default = true;
            }
        }
        normalized.push(root);
    }
    if !saw_default && let Some(first) = normalized.first_mut() {
        first.is_default = true;
    }
    Ok(normalized)
}

fn normalize_library_root_path(path: &str) -> String {
    scryer_domain::normalize_library_root_path(path)
}

/// The stored roots an edit drops. Stored roots are identified by id only: a
/// draft naming a stored root's id keeps that root, and every stored root no
/// draft names is removed.
fn removed_library_root_ids(
    existing: &[scryer_domain::LibraryRoot],
    drafts: &[LibraryRootDraft],
) -> Vec<String> {
    let kept = drafts
        .iter()
        .filter_map(|draft| draft.id.as_deref())
        .collect::<HashSet<_>>();
    existing
        .iter()
        .filter(|root| !kept.contains(root.id.as_str()))
        .map(|root| root.id.clone())
        .collect()
}

/// Refuse an edit whose list of removed roots does not match the roots it
/// actually drops. A client names every root it means to remove, so a stale
/// or partial root list cannot take titles out of the catalog by omission.
fn refuse_unacknowledged_root_removals(
    existing: &[scryer_domain::LibraryRoot],
    removed_root_ids: &[String],
    acknowledged_root_ids: &[String],
) -> AppResult<()> {
    let removed = removed_root_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let mut mismatched = Vec::new();
    for id in acknowledged_root_ids {
        if !removed.contains(id.as_str()) && !mismatched.contains(id) {
            mismatched.push(id.clone());
        }
    }
    if !mismatched.is_empty() {
        return Err(AppError::validation_refused_with_facts(
            crate::LibraryReason::RootRemovalMismatch,
            "the roots listed as removed are not the roots this edit drops",
            vec![crate::RefusalFact::list(
                crate::error_reasons::library::ROOT_REMOVAL_MISMATCHED_IDS_FACT,
                mismatched,
            )],
        ));
    }
    let acknowledged = acknowledged_root_ids
        .iter()
        .map(String::as_str)
        .collect::<HashSet<_>>();
    let unacknowledged = existing
        .iter()
        .filter(|root| removed.contains(root.id.as_str()))
        .filter(|root| !acknowledged.contains(root.id.as_str()))
        .collect::<Vec<_>>();
    if !unacknowledged.is_empty() {
        return Err(AppError::validation_refused_with_facts(
            crate::LibraryReason::RootRemovalNotAcknowledged,
            "this edit removes library roots it does not list as removed",
            vec![
                crate::RefusalFact::list(
                    crate::error_reasons::library::ROOT_REMOVAL_UNACKNOWLEDGED_IDS_FACT,
                    unacknowledged.iter().map(|root| root.id.clone()).collect(),
                ),
                crate::RefusalFact::list(
                    crate::error_reasons::library::ROOT_REMOVAL_UNACKNOWLEDGED_PATHS_FACT,
                    unacknowledged
                        .iter()
                        .map(|root| root.path.clone())
                        .collect(),
                ),
            ],
        ));
    }
    Ok(())
}

/// Refuse a draft that sits at a stored root's path without naming that
/// root's id. A path never identifies a stored root, so such a draft would
/// otherwise read as removing the root and adding a new one at the same place.
fn refuse_stored_roots_without_ids(
    existing: &[scryer_domain::LibraryRoot],
    drafts: &[LibraryRootDraft],
) -> AppResult<()> {
    let known_ids = existing
        .iter()
        .map(|root| root.id.as_str())
        .collect::<HashSet<_>>();
    let stored_paths = existing
        .iter()
        .map(|root| normalize_library_root_path(&root.path))
        .collect::<HashSet<_>>();
    for draft in drafts {
        if draft.id.as_deref().is_some_and(|id| known_ids.contains(id)) {
            continue;
        }
        if stored_paths.contains(&normalize_library_root_path(&draft.path)) {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootIdRequired,
                format!(
                    "library root '{}' is already configured; send its id to keep it",
                    draft.path
                ),
            ));
        }
    }
    Ok(())
}

fn conflicting_library_names_for_roots(
    libraries: &[Library],
    current_library_id: Option<&str>,
    roots: &[LibraryRootDraft],
) -> HashMap<String, Vec<String>> {
    let mut other_libraries_by_root = HashMap::<String, Vec<String>>::new();
    for library in libraries {
        if current_library_id.is_some_and(|library_id| library.id == library_id) {
            continue;
        }

        for root in &library.roots {
            let normalized_path = normalize_library_root_path(&root.path);
            if normalized_path.is_empty() {
                continue;
            }

            let names = other_libraries_by_root.entry(normalized_path).or_default();
            if !names.contains(&library.name) {
                names.push(library.name.clone());
            }
        }
    }

    let mut conflicts = HashMap::<String, Vec<String>>::new();
    for root in roots {
        let normalized_path = normalize_library_root_path(&root.path);
        if normalized_path.is_empty() {
            continue;
        }
        if let Some(names) = other_libraries_by_root.get(&normalized_path) {
            conflicts.insert(root.path.clone(), names.clone());
        }
    }

    conflicts
}

impl AppUseCase {
    pub(crate) async fn validate_library_root_conflicts(
        &self,
        current_library_id: Option<&str>,
        roots: &[LibraryRootDraft],
    ) -> AppResult<()> {
        let libraries = self.services.catalog.libraries.list(None).await?;
        let conflicts = conflicting_library_names_for_roots(&libraries, current_library_id, roots);
        if let Some((path, library_names)) = conflicts.into_iter().next() {
            let libraries = library_names.join(", ");
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootAlreadyAssigned,
                format!("library root '{path}' is already used by {libraries}"),
            ));
        }
        let current_paths = roots
            .iter()
            .map(|root| (normalize_library_root_path(&root.path), root.path.as_str()))
            .filter(|(normalized, _)| !normalized.is_empty())
            .collect::<HashMap<_, _>>();
        for library in self.services.catalog.libraries.list_unreadable().await? {
            if let Some(path) = library
                .root_paths
                .iter()
                .find_map(|path| current_paths.get(&normalize_library_root_path(path)))
            {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::RootAlreadyAssigned,
                    format!("library root '{path}' is already used by {}", library.name),
                ));
            }
        }
        Ok(())
    }

    /// Refuse a new or changed root that would hold, be, or sit inside the
    /// custom recycle bin. `existing_roots` are the library's roots before the
    /// edit; those are never checked, so an edit that keeps them still saves.
    pub(crate) async fn validate_library_roots_against_recycle_bin(
        &self,
        existing_roots: &[scryer_domain::LibraryRoot],
        roots: &[LibraryRootDraft],
    ) -> AppResult<()> {
        if let Some((path, reason)) = self
            .recycle_bin_conflict_for_library_roots(
                existing_roots.iter().map(|root| root.path.as_str()),
                roots.iter().map(|root| root.path.as_str()),
            )
            .await
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootCannotUsed,
                format!("library root '{path}' cannot be used: {reason}"),
            ));
        }
        Ok(())
    }

    pub(crate) async fn require_library_management_permission(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<()> {
        if self
            .require_library_permission(
                actor,
                library_id,
                scryer_domain::LibraryPermission::ManageLibrary,
            )
            .await
            .is_ok()
        {
            return Ok(());
        }
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await
    }

    /// How many titles sit under each library root, keyed by root id. Callers
    /// pair it with libraries they already resolved for the actor, so it
    /// exposes nothing a library listing does not.
    pub async fn library_root_title_counts(&self) -> AppResult<HashMap<String, i64>> {
        self.services.catalog.libraries.root_title_counts().await
    }

    /// Whether the background full-hash backfill reads each library's files,
    /// keyed by library id. Like [`Self::library_root_title_counts`], callers
    /// pass libraries they already resolved for the actor.
    pub async fn library_full_hash_backfill_enabled(
        &self,
        library_ids: &[String],
    ) -> AppResult<HashMap<String, bool>> {
        self.services
            .catalog
            .libraries
            .full_hash_backfill_enabled(library_ids)
            .await
    }

    /// Turn the background full-hash backfill on or off for one library.
    /// Off, the job never reads that library's files; anything that needs a
    /// file's full hash reads that one file when it needs it. A run already in
    /// progress drops the page it holds before its next file.
    pub async fn set_library_full_hash_backfill(
        &self,
        actor: &User,
        library_id: &str,
        enabled: bool,
    ) -> AppResult<Library> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        if !self
            .services
            .catalog
            .libraries
            .set_full_hash_backfill_enabled(&library.id, enabled)
            .await?
        {
            return Err(AppError::not_found_reason(
                crate::LibraryReason::ResourceNotFound,
                format!("library {library_id}"),
            ));
        }
        self.runtime
            .jobs
            .full_hash_library_generation
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
        tracing::info!(
            library_id = %library.id,
            enabled,
            "library full-hash backfill setting changed"
        );
        Ok(library)
    }

    pub async fn external_import_library(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<Library> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        self.services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })
    }

    pub async fn create_library(
        &self,
        actor: &User,
        facet: MediaFacet,
        name: String,
        roots: Vec<LibraryRootDraft>,
        settings: Option<LibrarySettingsOverrideDraft>,
    ) -> AppResult<Library> {
        self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
            .await?;
        let name = name.trim().to_string();
        if name.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::NameRequired,
                "library name is required",
            ));
        }
        let roots = normalize_library_root_drafts(roots)?;
        if roots.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootRequired,
                "libraries require at least one root folder",
            ));
        }
        self.validate_library_root_conflicts(None, &roots).await?;
        self.validate_library_roots_against_recycle_bin(&[], &roots)
            .await?;
        let slug = slug_from_library_name(&name);
        self.refuse_taken_library_slug(&facet, None, &slug).await?;
        let now = Utc::now();
        let library = Library {
            id: Id::new().0,
            facet,
            slug,
            name,
            is_default: false,
            roots: Vec::new(),
            created_at: now,
            updated_at: now,
        };
        let library = self
            .services
            .catalog
            .libraries
            .create(library, roots)
            .await?;
        self.install_disk_volumes().await;
        // The badge filters pending imports by the library list it holds.
        self.refresh_navigation_badge_library_facts().await;
        if let Some(settings) = settings {
            self.update_library_settings(actor, &library.id, settings)
                .await?;
        }
        self.services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {}", library.id),
                )
            })
    }

    pub async fn update_library(
        &self,
        actor: &User,
        library_id: &str,
        name: Option<String>,
        roots: Option<Vec<LibraryRootDraft>>,
        settings: Option<LibrarySettingsOverrideDraft>,
    ) -> AppResult<Library> {
        self.update_library_with_outcome(actor, library_id, name, roots, None, settings)
            .await
            .map(|updated| updated.library)
    }

    /// Update a library and report what the edit took out of the catalog.
    /// Dropping a root removes the titles under it from the catalog; their
    /// files on disk are never touched. When `roots` is given, every stored
    /// root it drops must be named in `removed_root_ids`, and every id named
    /// there must be one it drops; `removed_root_ids` is ignored otherwise.
    pub async fn update_library_with_outcome(
        &self,
        actor: &User,
        library_id: &str,
        name: Option<String>,
        roots: Option<Vec<LibraryRootDraft>>,
        removed_root_ids: Option<Vec<String>>,
        settings: Option<LibrarySettingsOverrideDraft>,
    ) -> AppResult<UpdatedLibrary> {
        let existing = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })?;
        self.require_library_management_permission(actor, &existing.id)
            .await?;
        let name = name
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| existing.name.clone());
        let roots_were_provided = roots.is_some();
        if roots_were_provided {
            // Retiring or repointing a root under a running operation would move
            // the ground out from under it; a name-only edit is harmless
            // (FR-084).
            self.ensure_location_ownership_allows_library_roots(
                &crate::location::ownership_guard::LIBRARY_ROOTS_UPDATE_ENTRY,
                &existing.id,
            )
            .await?;
        }
        let roots = match roots {
            Some(roots) => normalize_library_root_drafts(roots)?,
            None => existing
                .roots
                .iter()
                .map(|root| LibraryRootDraft {
                    id: Some(root.id.clone()),
                    path: root.path.clone(),
                    is_default: root.is_default,
                })
                .collect(),
        };
        if roots_were_provided && roots.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootRequired,
                "libraries require at least one root folder",
            ));
        }
        let previous_roots = if roots_were_provided {
            let root_folders = root_folder_entries_from_library_roots(&existing.roots);
            Some(effective_scan_roots_from_root_folders(&root_folders))
        } else {
            None
        };
        self.validate_library_root_conflicts(Some(&existing.id), &roots)
            .await?;
        if roots_were_provided {
            self.validate_library_roots_against_recycle_bin(&existing.roots, &roots)
                .await?;
        }
        let dropped_root_ids = if roots_were_provided {
            refuse_stored_roots_without_ids(&existing.roots, &roots)?;
            let dropped = removed_library_root_ids(&existing.roots, &roots);
            refuse_unacknowledged_root_removals(
                &existing.roots,
                &dropped,
                removed_root_ids.as_deref().unwrap_or_default(),
            )?;
            dropped
        } else {
            Vec::new()
        };
        let slug = if existing.is_default {
            scryer_domain::default_library_slug_for_facet(&existing.facet).to_string()
        } else {
            slug_from_library_name(&name)
        };
        self.refuse_taken_library_slug(&existing.facet, Some(&existing.id), &slug)
            .await?;
        if !dropped_root_ids.is_empty() {
            self.refuse_removal_over_unreadable_titles(&existing.id, Some(&dropped_root_ids))
                .await?;
        }
        // Every check above runs before anything is removed. A root dropped
        // from the list takes the titles under it out of the catalog; their
        // files stay where they are. The store still refuses a removal that
        // leaves a title behind, so this runs before it.
        let removed_title_count = if dropped_root_ids.is_empty() {
            0
        } else {
            self.cancel_library_scan_sessions(&existing.id).await;
            self.delete_titles_under_removed_roots(actor, &existing, &dropped_root_ids)
                .await?
        };
        let library = self
            .services
            .catalog
            .libraries
            .update(&existing.id, name.clone(), slug, roots)
            .await?;
        if roots_were_provided {
            self.install_disk_volumes().await;
        }
        if let Some(settings) = settings {
            self.update_library_settings(actor, &library.id, settings)
                .await?;
        }
        if roots_were_provided && library.is_default {
            let root_folders = root_folder_entries_from_library_roots(&library.roots);
            self.mirror_default_library_roots_to_legacy_settings(
                &library.facet,
                &root_folders,
                SETTINGS_SOURCE_TYPED_GRAPHQL,
                Some(actor.id.clone()),
            )
            .await?;
        }
        if let Some(previous_roots) = previous_roots {
            let root_folders = root_folder_entries_from_library_roots(&library.roots);
            let current_roots = effective_scan_roots_from_root_folders(&root_folders);
            self.clear_pending_imports_for_removed_roots(
                &library.facet,
                &previous_roots,
                &current_roots,
            )
            .await?;
        }
        if roots_were_provided {
            // Retiring a root clears its pending imports and the titles under
            // it; the badge counts must not keep listing them.
            self.refresh_navigation_badge_library_facts().await;
        }
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(&library.id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {}", library.id),
                )
            })?;
        Ok(UpdatedLibrary {
            library,
            removed_title_count,
        })
    }

    /// The checks a library delete makes before it changes anything: the
    /// library exists, the actor may manage it, it is not a default library,
    /// and no location operation holds its roots.
    async fn admit_library_delete(&self, actor: &User, library_id: &str) -> AppResult<Library> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        if library.is_default {
            return Err(AppError::validation_refused(
                crate::LibraryReason::DefaultLibrariesCannotDeleted,
                "default libraries cannot be deleted",
            ));
        }
        // Deleting the library retires every root it configures (FR-084).
        self.ensure_location_ownership_allows_library_roots(
            &crate::location::ownership_guard::LIBRARY_DELETE_ENTRY,
            &library.id,
        )
        .await?;
        self.refuse_removal_over_unreadable_titles(&library.id, None)
            .await?;
        Ok(library)
    }

    /// Refuses to remove a library, or the roots `root_ids` names, while it
    /// holds a title whose facet cannot be read. No title read returns such a
    /// title, so the removal would leave it naming a library or root that is
    /// gone.
    async fn refuse_removal_over_unreadable_titles(
        &self,
        library_id: &str,
        root_ids: Option<&[String]>,
    ) -> AppResult<()> {
        let held = self
            .services
            .catalog
            .libraries
            .unreadable_title_counts_by_root(library_id)
            .await?
            .into_iter()
            .filter(|(root_id, _)| root_ids.is_none_or(|root_ids| root_ids.contains(root_id)))
            .map(|(_, count)| count)
            .sum::<i64>();
        if held == 0 {
            return Ok(());
        }
        Err(AppError::validation_refused(
            crate::error_reasons::library::HeldLibraryReason::UnreadableTitles,
            format!(
                "{held} title(s) in this library or root have a media type this version of Scryer cannot read, so it cannot be removed"
            ),
        ))
    }

    /// Everything a library delete changes, in order, once it is admitted.
    /// Catalog rows only: files on disk and the recycle bin are left alone.
    /// The library row goes last, so a delete that stops partway leaves the
    /// library in place with the titles it had not reached, and deleting it
    /// again finishes the job.
    async fn delete_admitted_library(
        &self,
        library: &Library,
        actor: &User,
        tracker: &mut LibraryDeletionTracker,
    ) -> AppResult<bool> {
        self.cancel_library_scan_sessions(&library.id).await;

        self.services
            .library
            .library_scan_unmatched_items
            .delete_for_library(&library.id)
            .await?;

        let titles = self
            .services
            .catalog
            .titles
            .list_for_libraries(
                Some(library.facet.clone()),
                std::slice::from_ref(&library.id),
                None,
            )
            .await?;
        self.delete_library_titles_in_chunks(&titles, DomainEventActor::from(actor), tracker)
            .await?;

        self.services
            .config
            .settings
            .delete_values_for_scope_id(&library.id)
            .await?;

        let deleted = self
            .services
            .catalog
            .libraries
            .delete_library(&library.id)
            .await?;
        if deleted {
            self.install_disk_volumes().await;
            self.refresh_navigation_badge_library_facts().await;
            self.refresh_download_client_category_admission_best_effort()
                .await;
            // The library's overlay switches went with it.
            if let Some(overlays) = self.poster_overlays()
                && let Err(error) = overlays.refresh_enabled_flag().await
            {
                tracing::warn!(%error, "failed to re-read overlay switches after a library delete");
            }
            // The delete drops this library from every delay profile scope and
            // disables a profile left with none, so the settings page reloads.
            let _ = self.runtime.events.settings_changed_broadcast.send(vec![
                crate::delay_profile::DELAY_PROFILE_CATALOG_KEY.to_string(),
            ]);
        }
        Ok(deleted)
    }

    /// Admit a library delete and run it as a background job. The request
    /// returns once the job is accepted; the job reports how many titles it
    /// has worked through. A delete of a library already being deleted is
    /// refused. A job stopped by a restart is failed at startup like any
    /// other run, and the library stays listed until a delete finishes.
    pub async fn start_delete_library_job(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<DeleteLibraryJobAccepted> {
        let (accepted, _job) = self
            .start_delete_library_job_task(actor, library_id)
            .await?;
        Ok(accepted)
    }

    /// [`Self::start_delete_library_job`], also handing back the job's task.
    pub(crate) async fn start_delete_library_job_task(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<(DeleteLibraryJobAccepted, tokio::task::JoinHandle<()>)> {
        let library = self.admit_library_delete(actor, library_id).await?;
        let deletion_guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&format!("library-delete:{}", library.id))
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::LibraryReason::DeletionAlreadyRunning,
                    format!("library {} is already being deleted", library.id),
                )
            })?;

        // Not cancellable: the delete has no point where stopping leaves
        // less behind than finishing.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::LibraryDeletion,
                    JobTriggerSource::Manual,
                    DomainEventActor::from(actor),
                )
                .operation_type(format!("library_deletion:{}", library.id))
                .owner(Some(actor.id.clone()))
                .progress_json(
                    scryer_codec::json::to_string(&LibraryDeletionProgress {
                        status: JobRunStatus::Running.as_str(),
                        phase: LibraryDeletionPhase::Queued,
                        library_id: &library.id,
                        total: 0,
                        processed: 0,
                    })
                    .ok(),
                ),
            )
            .await?;
        let job_run = self.registered_run_payload(&handle).await;
        let run = handle.record().clone();
        // The job ends its own run. One stopped before that stays open for
        // the next start to end, as before.
        handle.release();

        let app = self.clone();
        let actor = actor.clone();
        let job = self.restore_coordinator().spawn_task(async move {
            app.run_delete_library_job(run, actor, library, deletion_guard)
                .await;
        });

        Ok((DeleteLibraryJobAccepted { job_run }, job))
    }

    /// The body of a library deletion job: the delete itself, then the run's
    /// outcome. Dropping it partway is what a restart does to it.
    async fn run_delete_library_job(
        &self,
        run: JobRunRecord,
        actor: User,
        library: Library,
        _deletion_guard: tokio::sync::OwnedMutexGuard<()>,
    ) {
        let mut tracker = LibraryDeletionTracker {
            run,
            library_id: library.id.clone(),
            total: 0,
        };
        let result = self
            .delete_admitted_library(&library, &actor, &mut tracker)
            .await;
        let LibraryDeletionTracker { mut run, total, .. } = tracker;
        let completed_at = chrono::Utc::now();
        let (status, summary_text) = match &result {
            Ok(_) => (
                JobRunStatus::Completed,
                format!("Deleted library {} and {total} title(s)", library.name),
            ),
            Err(_) => (
                JobRunStatus::Failed,
                format!("Failed to delete library {}", library.name),
            ),
        };
        run.status = status;
        run.progress_json = scryer_codec::json::to_string(&LibraryDeletionProgress {
            status: status.as_str(),
            phase: LibraryDeletionPhase::Completed,
            library_id: &library.id,
            total,
            processed: if result.is_ok() {
                total
            } else {
                // How far it got is in the last progress written.
                run.progress_json
                    .as_deref()
                    .and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
                    .and_then(|value| value["processed"].as_u64())
                    .map_or_default(|value| value as usize)
            },
        })
        .ok();
        run.summary_json = Some(
            serde_json::json!({
                "libraryId": library.id,
                "titleCount": total,
                "deleted": matches!(result, Ok(true)),
                "reason": result.as_ref().err().and_then(|error| error.reason()),
            })
            .to_string(),
        );
        run.summary_text = Some(summary_text);
        run.error_text = result.as_ref().err().map(ToString::to_string);
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = match self.services.events.job_runs.update_job_run(&run).await {
            Ok(updated) => updated,
            Err(error) => {
                warn!(error = %error, library_id = %library.id, "failed to finish library deletion job");
                run
            }
        };
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        let payload = if status == JobRunStatus::Failed {
            DomainEventPayload::JobRunFailed(JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            DomainEventPayload::JobRunCompleted(JobRunCompletedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                summary_text: updated.summary_text.clone(),
            })
        };
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                DomainEventActor::from(&actor),
                updated.id.clone(),
                payload,
            ))
            .await;
    }

    /// Record how far a library deletion job has got: in memory for the live
    /// view, and in its run row so a restart shows where it stopped.
    async fn report_library_deletion_progress(
        &self,
        tracker: &mut LibraryDeletionTracker,
        phase: LibraryDeletionPhase,
        processed: usize,
    ) {
        tracker.run.progress_json = scryer_codec::json::to_string(&LibraryDeletionProgress {
            status: JobRunStatus::Running.as_str(),
            phase,
            library_id: &tracker.library_id,
            total: tracker.total,
            processed,
        })
        .ok();
        tracker.run.updated_at = chrono::Utc::now();
        match self
            .services
            .events
            .job_runs
            .update_job_run(&tracker.run)
            .await
        {
            Ok(updated) => tracker.run = updated,
            Err(error) => {
                warn!(error = %error, "failed to record library deletion progress")
            }
        }
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&tracker.run, None))
            .await;
    }

    /// Cancel every running scan of `library_id`. Retiring a root, or the
    /// whole library, takes away ground the scan would otherwise keep
    /// importing into.
    async fn cancel_library_scan_sessions(&self, library_id: &str) {
        for session in self
            .active_library_scan_sessions()
            .await
            .into_iter()
            .filter(|session| session.library_id.as_deref() == Some(library_id))
        {
            if let Some(token) = self
                .library_scan_cancellation_token(&session.session_id)
                .await
            {
                token.cancel();
            }
            self.runtime
                .library
                .library_scan_tracker
                .cancel_session(&session.session_id)
                .await;
            self.clear_library_scan_cancellation_token(&session.session_id)
                .await;
        }
    }

    /// Refuse a library name whose slug another library of the facet already
    /// has. The store's unique `(facet, slug)` index would refuse it anyway,
    /// but only after a root edit had already removed titles.
    async fn refuse_taken_library_slug(
        &self,
        facet: &MediaFacet,
        current_library_id: Option<&str>,
        slug: &str,
    ) -> AppResult<()> {
        let taken = self
            .services
            .catalog
            .libraries
            .list(Some(facet.clone()))
            .await?
            .into_iter()
            .any(|library| {
                current_library_id.is_none_or(|id| library.id != id) && library.slug == slug
            });
        if taken {
            return Err(AppError::validation_refused(
                crate::LibraryReason::NameTaken,
                "another library already uses this name",
            ));
        }
        Ok(())
    }

    /// Remove titles from the catalog: their dependents, history, events and
    /// rows. Catalog rows only; files on disk are never touched, and the
    /// recycle bin is left alone unless `clear_recycle_bin` is set.
    pub(crate) async fn delete_titles_logically(
        &self,
        titles: &[scryer_domain::Title],
        actor: DomainEventActor,
        clear_recycle_bin: bool,
    ) -> AppResult<usize> {
        let title_ids: Vec<String> = titles.iter().map(|title| title.id.clone()).collect();
        let mut recycle_index = crate::recycle_bin::TitleRecycleEntryIndex::default();
        for title in titles {
            self.purge_title_logical_dependents(
                title,
                clear_recycle_bin,
                actor.clone(),
                &mut recycle_index,
            )
            .await?;
        }

        self.delete_title_history_records(&title_ids).await?;

        let mut deleted = Vec::with_capacity(titles.len());
        let mut outcome = Ok(());
        for title in titles {
            if let Err(error) = self
                .delete_title_row_keeping_settings(title, actor.clone(), true, Vec::new(), false)
                .await
            {
                outcome = Err(error);
                break;
            }
            deleted.push(title.id.clone());
            self.release_lifecycle_claims_for_deleted_title(&title.id)
                .await;
        }
        // One prune for the titles whose rows went, failed or not.
        self.prune_title_scoped_settings(&deleted).await;
        outcome?;

        Ok(titles.len())
    }

    /// The deleted titles' domain events (all but their title-deleted
    /// events), history events, import artifacts and release attempts.
    pub(crate) async fn delete_title_history_records(&self, title_ids: &[String]) -> AppResult<()> {
        if title_ids.is_empty() {
            return Ok(());
        }
        self.services
            .events
            .domain_events
            .delete_for_title_ids(title_ids)
            .await?;
        let housekeeping = &self.services.workflow.housekeeping;
        housekeeping
            .delete_history_events_for_title_ids(title_ids)
            .await?;
        housekeeping
            .delete_download_import_artifacts_for_title_ids(title_ids)
            .await?;
        housekeeping
            .delete_release_attempts_for_title_ids(title_ids)
            .await?;
        Ok(())
    }

    /// The titles of a library deletion job, in chunks of
    /// [`crate::catalog::workflow::LIBRARY_DELETE_CHUNK`], reporting after
    /// each chunk. Each chunk is
    /// deleted completely before the next starts, so a job stopped partway
    /// leaves only whole titles behind.
    async fn delete_library_titles_in_chunks(
        &self,
        titles: &[scryer_domain::Title],
        actor: DomainEventActor,
        tracker: &mut LibraryDeletionTracker,
    ) -> AppResult<()> {
        tracker.total = titles.len();
        let mut processed = 0;
        for chunk in titles.chunks(crate::catalog::workflow::LIBRARY_DELETE_CHUNK) {
            self.delete_library_title_chunk(chunk, actor.clone())
                .await?;
            processed += chunk.len();
            self.report_library_deletion_progress(
                tracker,
                LibraryDeletionPhase::Deleting,
                processed,
            )
            .await;
        }
        Ok(())
    }

    /// Take the titles under the removed roots out of the catalog, leaving
    /// their files where they are. Refuses, before removing anything, when
    /// one of those titles is being deleted or held by a location operation.
    async fn delete_titles_under_removed_roots(
        &self,
        actor: &User,
        library: &Library,
        removed_root_ids: &[String],
    ) -> AppResult<usize> {
        if removed_root_ids.is_empty() {
            return Ok(0);
        }
        let removed_root_ids = removed_root_ids.iter().cloned().collect::<HashSet<_>>();
        let titles = self
            .services
            .catalog
            .titles
            .list_for_libraries(
                Some(library.facet.clone()),
                std::slice::from_ref(&library.id),
                None,
            )
            .await?
            .into_iter()
            .filter(|title| removed_root_ids.contains(&title.root_folder_id))
            .collect::<Vec<_>>();

        let mut _location_guards = Vec::with_capacity(titles.len());
        for title in &titles {
            if self.title_is_being_deleted(&title.id) {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::RootTitlesBusy,
                    format!(
                        "title '{}' under a removed root is already being deleted",
                        title.name
                    ),
                ));
            }
            let guard = self
                .acquire_location_title_mutation(
                    &crate::location::ownership_guard::TITLE_DELETE_ENTRY,
                    &title.id,
                )
                .await
                .map_err(|error| match error {
                    AppError::LocationOperationBusy(message) => {
                        AppError::validation_refused(crate::LibraryReason::RootTitlesBusy, message)
                    }
                    other => other,
                })?;
            _location_guards.push(guard);
        }

        // Files stay on disk and so does the recycle bin: removing a root
        // only forgets what the catalog knew about it.
        self.delete_titles_logically(&titles, DomainEventActor::from(actor), false)
            .await
    }

    pub(crate) async fn ensure_library_scan_cancellation_token(
        &self,
        session_id: &str,
        mode: LibraryScanMode,
    ) -> Option<CancellationToken> {
        if mode != LibraryScanMode::Full {
            return None;
        }

        let mut tokens = self
            .runtime
            .library
            .library_scan_cancellation_tokens
            .lock()
            .await;
        if let Some(existing) = tokens.get(session_id).cloned() {
            return Some(existing);
        }

        let token = CancellationToken::new();
        tokens.insert(session_id.to_string(), token.clone());
        Some(token)
    }

    async fn library_scan_cancellation_token(&self, session_id: &str) -> Option<CancellationToken> {
        self.runtime
            .library
            .library_scan_cancellation_tokens
            .lock()
            .await
            .get(session_id)
            .cloned()
    }

    pub(crate) async fn clear_library_scan_cancellation_token(&self, session_id: &str) {
        self.runtime
            .library
            .library_scan_cancellation_tokens
            .lock()
            .await
            .remove(session_id);
    }

    pub async fn cancel_library_scan(
        &self,
        actor: &User,
        session_id: &str,
    ) -> AppResult<CancelLibraryScanResult> {
        let session = self
            .runtime
            .library
            .library_scan_tracker
            .get_session(session_id)
            .await
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ScanSessionNotFound,
                    format!("library scan session {session_id}"),
                )
            })?;
        if let Some(library_id) = session.library_id.as_deref() {
            self.require_library_management_permission(actor, library_id)
                .await?;
        } else {
            self.require_app_permission(actor, AppPermission::ManageCatalogSettings)
                .await?;
        }

        if session.mode != LibraryScanMode::Full {
            return Err(AppError::validation_refused(
                crate::LibraryReason::ScanCancelUnavailable,
                "only full library scans can be canceled",
            ));
        }

        let token = self
            .library_scan_cancellation_token(session_id)
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::LibraryReason::ScanCancelUnavailable,
                    "library scan session is not cancelable",
                )
            })?;
        // A scan a job run started shares the run's token; cancel through the
        // run so it shows as cancelling. Other scans have only the token.
        if !self.request_job_run_cancel(session_id).await? {
            token.cancel();
        }

        Ok(CancelLibraryScanResult {
            session_id: session_id.to_string(),
            accepted: true,
        })
    }

    pub async fn scan_library(
        &self,
        actor: &User,
        facet: MediaFacet,
    ) -> AppResult<LibraryScanSummary> {
        self.scan_library_with_tracking(actor, facet, None, LibraryScanMode::Full)
            .await
    }

    pub async fn trigger_library_scan(
        &self,
        actor: &User,
        facet: MediaFacet,
    ) -> AppResult<LibraryScanSession> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        self.ensure_facet_enabled(&facet, "Library scan").await?;

        let library_paths = self.read_library_paths_for_scan_facet(&facet).await?;
        let library_id = self
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await?
            .map(|library| library.id)
            .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet));
        let (_coordinator, session) = LibraryScanCoordinator::start_for_library(
            self.clone(),
            facet.clone(),
            Some(library_id.clone()),
            LibraryScanMode::Full,
            None,
        )
        .await?;
        self.ensure_library_scan_cancellation_token(&session.session_id, LibraryScanMode::Full)
            .await;
        let mut session_guard =
            LibraryScanSessionDropGuard::new(self.clone(), session.session_id.clone());

        let app = self.clone();
        let actor = actor.clone();
        let session_id = session.session_id.clone();
        self.restore_coordinator().spawn_task(async move {
            let request = StartedLibraryScanRequest {
                actor,
                facet: facet.clone(),
                library_id: library_id.clone(),
                library_paths: library_paths.clone(),
                session_id: session_id.clone(),
                started_at: session.started_at,
                mode: LibraryScanMode::Full,
                scan_hints: None,
            };
            let result = app.run_started_library_scan_session(&request).await;
            if let Err(error) = result {
                warn!(
                    error = %error,
                    session_id = %session_id,
                    facet = facet.as_str(),
                    "library scan task failed"
                );
                LibraryScanCoordinator::new(app.clone(), session_id.clone())
                    .fail(error.reason())
                    .await;
            }
        });

        session_guard.disarm();
        Ok(session)
    }

    pub async fn trigger_library_scan_by_id(
        &self,
        actor: &User,
        library_id: &str,
    ) -> AppResult<LibraryScanSession> {
        self.trigger_library_scan_by_id_with_hints(actor, library_id, None)
            .await
    }

    pub async fn trigger_library_scan_by_id_with_hints(
        &self,
        actor: &User,
        library_id: &str,
        scan_hints: Option<LibraryScanHintSet>,
    ) -> AppResult<LibraryScanSession> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        self.ensure_facet_enabled(&library.facet, "Library scan")
            .await?;
        let library_paths = configured_library_scan_paths(&library)?;

        let (_coordinator, session) = LibraryScanCoordinator::start_for_library(
            self.clone(),
            library.facet.clone(),
            Some(library.id.clone()),
            LibraryScanMode::Full,
            None,
        )
        .await?;
        self.ensure_library_scan_cancellation_token(&session.session_id, LibraryScanMode::Full)
            .await;
        let mut session_guard =
            LibraryScanSessionDropGuard::new(self.clone(), session.session_id.clone());

        let app = self.clone();
        let actor = actor.clone();
        let session_id = session.session_id.clone();
        let facet = library.facet.clone();
        let library_id = library.id.clone();
        self.restore_coordinator().spawn_task(async move {
            let request = StartedLibraryScanRequest {
                actor,
                facet: facet.clone(),
                library_id: library_id.clone(),
                library_paths: library_paths.clone(),
                session_id: session_id.clone(),
                started_at: session.started_at,
                mode: LibraryScanMode::Full,
                scan_hints,
            };
            let result = app.run_started_library_scan_session(&request).await;
            match result {
                Ok(_) => {}
                Err(error) => {
                    warn!(error = %error, session_id = %session_id, "library scan task failed");
                    LibraryScanCoordinator::new(app.clone(), session_id.clone())
                        .fail(error.reason())
                        .await;
                }
            }
        });

        session_guard.disarm();
        Ok(session)
    }

    pub(crate) async fn scan_library_with_tracking(
        &self,
        actor: &User,
        facet: MediaFacet,
        session_id_override: Option<String>,
        mode: LibraryScanMode,
    ) -> AppResult<LibraryScanSummary> {
        let session_library_id = self
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await?
            .map(|library| library.id)
            .unwrap_or_else(|| scryer_domain::default_library_id_for_facet(&facet));
        self.require_library_management_permission(actor, &session_library_id)
            .await?;
        let library_paths = self.read_library_paths_for_scan_facet(&facet).await?;
        self.scan_library_paths_with_tracking(
            actor,
            facet,
            session_library_id,
            library_paths,
            session_id_override,
            mode,
        )
        .await
    }

    /// Scan one concrete library end to end under a tracked session, the way
    /// a scheduled per-library scan run does.
    pub(crate) async fn scan_library_by_id_with_tracking(
        &self,
        actor: &User,
        library_id: &str,
        session_id_override: Option<String>,
        mode: LibraryScanMode,
    ) -> AppResult<LibraryScanSummary> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })?;
        self.require_library_management_permission(actor, &library.id)
            .await?;
        let library_paths = configured_library_scan_paths(&library)?;
        self.scan_library_paths_with_tracking(
            actor,
            library.facet,
            library.id,
            library_paths,
            session_id_override,
            mode,
        )
        .await
    }

    async fn scan_library_paths_with_tracking(
        &self,
        actor: &User,
        facet: MediaFacet,
        session_library_id: String,
        library_paths: Vec<String>,
        session_id_override: Option<String>,
        mode: LibraryScanMode,
    ) -> AppResult<LibraryScanSummary> {
        let (_coordinator, session) = LibraryScanCoordinator::start_for_library(
            self.clone(),
            facet.clone(),
            Some(session_library_id.clone()),
            mode.clone(),
            session_id_override,
        )
        .await?;
        let mut session_guard =
            LibraryScanSessionDropGuard::new(self.clone(), session.session_id.clone());

        self.ensure_library_scan_cancellation_token(&session.session_id, mode.clone())
            .await;
        let request = StartedLibraryScanRequest {
            actor: actor.clone(),
            facet,
            library_id: session_library_id,
            library_paths,
            session_id: session.session_id.clone(),
            started_at: session.started_at,
            mode,
            scan_hints: None,
        };
        let result = self.run_started_library_scan_session(&request).await;

        if let Err(error) = &result {
            LibraryScanCoordinator::new(self.clone(), session.session_id.clone())
                .fail(error.reason())
                .await;
        }

        session_guard.disarm();

        match result {
            Ok(StartedLibraryScanOutcome::Completed(summary))
            | Ok(StartedLibraryScanOutcome::Canceled(summary)) => {
                let projected_session =
                    wait_for_projected_library_scan_session(self, &session.session_id).await?;

                match projected_session.status {
                    LibraryScanStatus::Failed => {
                        Err(AppError::Repository("library scan failed".into()))
                    }
                    LibraryScanStatus::Unknown => Err(AppError::Repository(
                        "library scan ended with an outcome this version cannot read".into(),
                    )),
                    LibraryScanStatus::Discovering
                    | LibraryScanStatus::Running
                    | LibraryScanStatus::Completed
                    | LibraryScanStatus::Canceled
                    | LibraryScanStatus::Warning => {
                        Ok(projected_session.summary.unwrap_or(summary))
                    }
                }
            }
            Err(error) => Err(error),
        }
    }

    async fn run_started_library_scan_session(
        &self,
        request: &StartedLibraryScanRequest,
    ) -> AppResult<StartedLibraryScanOutcome> {
        // Every scan trigger funnels here, so one check covers them all: a scan
        // must not walk a root a location operation is moving files under
        // (FR-084).
        self.ensure_location_ownership_allows_library_roots(
            &crate::location::ownership_guard::LIBRARY_SCAN_ENTRY,
            &request.library_id,
        )
        .await?;
        let cancel_token = self
            .library_scan_cancellation_token(&request.session_id)
            .await;
        let mut should_apply_import_monitor_snapshot = request.mode == LibraryScanMode::Full;
        let mut scan_hints = request.scan_hints.clone();
        let arr_files = if should_apply_import_monitor_snapshot {
            match self
                .load_pending_arr_file_snapshot(
                    &request.library_id,
                    &request.facet,
                    cancel_token.as_ref(),
                )
                .await
            {
                Ok(arr_files) => arr_files,
                Err(error) => {
                    warn!(library_id = %request.library_id, %error, "skipping unreadable Arr import snapshot");
                    should_apply_import_monitor_snapshot = false;
                    None
                }
            }
        } else {
            None
        };
        let arr_run_id = arr_files
            .as_ref()
            .map(|snapshot| snapshot.run_id().to_owned());
        if let Some(arr_files) = arr_files {
            scan_hints
                .get_or_insert_with(LibraryScanHintSet::new)
                .arr_files = Some(arr_files);
        }
        let summary = self
            .execute_started_library_scan_session(
                &request.actor,
                &request.facet,
                &request.library_id,
                &request.library_paths,
                &request.session_id,
                request.mode.clone(),
                cancel_token.clone(),
                scan_hints,
            )
            .await?;
        if library_scan_cancel_requested(cancel_token.as_ref()) {
            self.cancel_started_library_scan_session(&request.session_id, &summary)
                .await;
            Ok(StartedLibraryScanOutcome::Canceled(summary))
        } else {
            if should_apply_import_monitor_snapshot {
                let warning_message = match self
                    .consume_external_import_monitor_snapshot_after_scan(
                        &request.actor, &request.facet, &request.library_id,
                        arr_run_id.as_deref(), request.started_at, cancel_token.as_ref(),
                    ).await {
                    Ok(report) if report.has_failures() => Some(format!(
                        "Imported monitoring state had failures ({} entries failed, {} chunks unprocessed{}{}). Failed or interrupted items will not be retried.",
                        report.failed_entries, report.unprocessed_chunks,
                        if report.cleanup_failed { "; snapshot cleanup failed" } else { "" },
                        if report.record_failed { "; the import was not recorded and the next one will set monitoring again" } else { "" },
                    )),
                    Err(_) => Some("Imported monitoring state could not be consumed; no monitoring changes were attempted.".to_string()),
                    Ok(_) => None,
                };
                if warning_message.is_some() {
                    let _ = self
                        .runtime
                        .library
                        .library_scan_tracker
                        .set_warning_message(&request.session_id, warning_message)
                        .await;
                }
                // Adding imported titles can take a while, and stops on a cancel.
                if library_scan_cancel_requested(cancel_token.as_ref()) {
                    self.cancel_started_library_scan_session(&request.session_id, &summary)
                        .await;
                    return Ok(StartedLibraryScanOutcome::Canceled(summary));
                }
            }
            self.finalize_started_library_scan_session(&request.session_id, &summary)
                .await;
            Ok(StartedLibraryScanOutcome::Completed(summary))
        }
    }

    async fn read_library_paths_for_scan_facet(
        &self,
        facet: &MediaFacet,
    ) -> AppResult<Vec<String>> {
        let configured_roots = self.root_folders_for_facet(facet).await?;
        let mut roots = Vec::with_capacity(configured_roots.len());
        let mut seen_roots = HashSet::new();

        for root in configured_roots {
            let path = root.path.trim().to_string();
            if path.is_empty() || !seen_roots.insert(path.clone()) {
                continue;
            }
            roots.push(path);
        }

        if roots.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootsNotConfigured,
                format!("{} library roots are not configured", facet.as_str()),
            ));
        }

        Ok(roots)
    }

    /// The path of a library's only root when that root is not a real folder,
    /// which is how a facet nobody uses looks: its default path was never
    /// created. Any other unreadable root, or a library with several roots, is
    /// `None`, so the job runs and reports the problem.
    pub(crate) async fn sole_missing_library_root(
        &self,
        facet: &MediaFacet,
        library_id: Option<&str>,
    ) -> AppResult<Option<String>> {
        let library_paths = match library_id {
            Some(library_id) => {
                let Some(library) = self
                    .services
                    .catalog
                    .libraries
                    .get_by_id(library_id)
                    .await?
                else {
                    return Ok(None);
                };
                library
                    .roots
                    .iter()
                    .map(|root| root.path.trim().to_string())
                    .filter(|path| !path.is_empty())
                    .collect()
            }
            None => self.read_library_paths_for_scan_facet(facet).await?,
        };
        let [library_path] = library_paths.as_slice() else {
            return Ok(None);
        };
        // A share that is not connected or did not answer is not a root that
        // was never created: only the answer that nothing is there is.
        let missing = match Disk::process()
            .read_target(crate::stored_paths::stored_path_to_path_buf(library_path))
            .await
        {
            Ok(root) => root.kind != EntryKind::Directory,
            Err(fault) => fault.cause() == PathFaultCause::Missing || fault.is_below_a_file(),
        };
        Ok(missing.then(|| library_path.clone()))
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "library scan sessions carry explicit runtime, permission, and cancellation context"
    )]
    async fn execute_started_library_scan_session(
        &self,
        actor: &User,
        facet: &MediaFacet,
        library_id: &str,
        library_paths: &[String],
        session_id: &str,
        mode: LibraryScanMode,
        cancel_token: Option<CancellationToken>,
        scan_hints: Option<LibraryScanHintSet>,
    ) -> AppResult<LibraryScanSummary> {
        let coordinator = LibraryScanCoordinator::new(self.clone(), session_id.to_string());
        let mut valid_roots = Vec::new();
        let mut invalid_roots = Vec::new();

        for library_path in library_paths {
            let root = crate::stored_paths::stored_path_to_path_buf(library_path);
            match Disk::process().read_target(&root).await {
                Ok(read) if read.kind == EntryKind::Directory => {
                    valid_roots.push(library_path.as_str())
                }
                Ok(_) => invalid_roots.push(InvalidLibraryRoot {
                    path: library_path.clone(),
                    reason: "path exists but is not a directory".to_string(),
                    refusal: None,
                }),
                Err(fault) => {
                    let reason = fault.words().to_string();
                    invalid_roots.push(InvalidLibraryRoot {
                        path: library_path.clone(),
                        reason,
                        refusal: crate::fs_safety::share_fault(&root, fault)
                            .ok()
                            .map(AppError::from),
                    });
                }
            }
        }

        if valid_roots.is_empty() {
            // What a network share said is a better reason than a path that
            // is no folder, whichever root it is about.
            if let Some(refusal) = invalid_roots
                .iter_mut()
                .find_map(|invalid_root| invalid_root.refusal.take())
            {
                return Err(refusal);
            }
            if let Some(invalid_root) = invalid_roots.first() {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::PathNotDirectory,
                    format!("library path is not a directory: {}", invalid_root.path),
                ));
            }

            return Err(AppError::validation_refused(
                crate::LibraryReason::RootsNotConfigured,
                format!("{} library roots are not configured", facet.as_str()),
            ));
        }

        let mut summary = LibraryScanSummary::default();

        if !invalid_roots.is_empty() {
            warn!(
                session_id = %session_id,
                facet = facet.as_str(),
                invalid_root_count = invalid_roots.len(),
                valid_root_count = valid_roots.len(),
                "skipping invalid library roots during scan"
            );
            for invalid_root in &invalid_roots {
                warn!(
                    session_id = %session_id,
                    facet = facet.as_str(),
                    library_path = %invalid_root.path,
                    reason = %invalid_root.reason,
                    "skipping invalid library root"
                );
            }

            summary.skipped = summary.skipped.saturating_add(invalid_roots.len());
            coordinator.add_metadata_total(invalid_roots.len()).await;
            coordinator.mark_metadata_failed(invalid_roots.len()).await;
            coordinator.publish_progress().await;
        }

        let valid_root_count = valid_roots.len();
        let ownership_context = crate::folder_ownership::ScanOwnershipContext::new();
        let metadata_entity = crate::facet_definition(facet).metadata_entity;

        for (root_index, library_path) in valid_roots.into_iter().enumerate() {
            if library_scan_cancel_requested(cancel_token.as_ref()) {
                break;
            }
            let finalize_discovery_on_drain =
                mode == LibraryScanMode::Full && root_index + 1 == valid_root_count;
            let root_summary = crate::folder_ownership::with_scan_ownership(
                Some(ownership_context.clone()),
                async {
                    Ok::<_, AppError>(match (mode.clone(), metadata_entity) {
                        (LibraryScanMode::Full, crate::MetadataEntity::Movie) => {
                            scan_library_movies(
                                self,
                                actor,
                                facet,
                                library_id,
                                library_path,
                                session_id,
                                finalize_discovery_on_drain,
                                cancel_token.clone(),
                                scan_hints.as_ref(),
                            )
                            .await?
                        }
                        (LibraryScanMode::Full, crate::MetadataEntity::Series) => {
                            // Both Series and Anime route through scan_library_series and
                            // look up hints under LibraryScanHintFacet::Series, which is how
                            // BOTH Sonarr series and Sonarr anime import hints are stamped.
                            // Previously Anime was passed None here, so anime imports lost
                            // their arr identity and fell back to the filesystem parser.
                            scan_library_series(
                                self,
                                actor,
                                facet,
                                library_id,
                                library_path,
                                session_id,
                                finalize_discovery_on_drain,
                                cancel_token.clone(),
                                scan_hints.as_ref(),
                            )
                            .await?
                        }
                        (LibraryScanMode::Additive, crate::MetadataEntity::Movie) => {
                            background_refresh_movies(
                                self,
                                actor,
                                library_id,
                                library_path,
                                session_id,
                                cancel_token.clone(),
                            )
                            .await?
                        }
                        (LibraryScanMode::Additive, crate::MetadataEntity::Series) => {
                            background_refresh_series(
                                self,
                                actor,
                                facet,
                                library_id,
                                library_path,
                                session_id,
                                cancel_token.clone(),
                            )
                            .await?
                        }
                        (LibraryScanMode::Unknown, _) => {
                            return Err(AppError::Validation(
                                "a library scan needs a known mode".into(),
                            ));
                        }
                    })
                },
            )
            .await?;
            summary.absorb(&root_summary);
        }

        if mode == LibraryScanMode::Additive || library_scan_cancel_requested(cancel_token.as_ref())
        {
            coordinator.mark_discovery_complete(false).await;
            coordinator.publish_progress().await;
        }

        Ok(summary)
    }

    async fn finalize_started_library_scan_session(
        &self,
        session_id: &str,
        summary: &LibraryScanSummary,
    ) {
        let coordinator = LibraryScanCoordinator::new(self.clone(), session_id.to_string());
        coordinator.set_summary(summary.clone()).await;
        coordinator.publish_progress().await;
        coordinator.maybe_complete().await;
    }

    async fn cancel_started_library_scan_session(
        &self,
        session_id: &str,
        summary: &LibraryScanSummary,
    ) {
        let coordinator = LibraryScanCoordinator::new(self.clone(), session_id.to_string());
        coordinator.set_summary(summary.clone()).await;
        coordinator.cancel().await;
    }

    pub(crate) async fn background_library_refresh_with_tracking(
        &self,
        actor: &User,
        facet: MediaFacet,
        session_id: &str,
    ) -> AppResult<LibraryScanSummary> {
        let library = self
            .services
            .catalog
            .libraries
            .default_for_facet(facet.clone())
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::DefaultLibraryNotFound,
                    format!("default {} library", facet.as_str()),
                )
            })?;
        self.background_library_refresh_single_library_with_tracking(actor, &library, session_id)
            .await
    }

    pub(crate) async fn background_library_refresh_by_id_with_tracking(
        &self,
        actor: &User,
        library_id: &str,
        session_id: &str,
    ) -> AppResult<LibraryScanSummary> {
        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::LibraryReason::ResourceNotFound,
                    format!("library {library_id}"),
                )
            })?;
        self.background_library_refresh_single_library_with_tracking(actor, &library, session_id)
            .await
    }

    async fn background_library_refresh_single_library_with_tracking(
        &self,
        actor: &User,
        library: &Library,
        session_id: &str,
    ) -> AppResult<LibraryScanSummary> {
        self.require_library_management_permission(actor, &library.id)
            .await?;
        let library_paths = library
            .roots
            .iter()
            .map(|root| root.path.trim().to_string())
            .filter(|path| !path.is_empty())
            .collect::<Vec<_>>();
        if library_paths.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RootsNotConfigured,
                format!("{} library roots are not configured", library.name),
            ));
        }

        let (_coordinator, session) = LibraryScanCoordinator::start_for_library(
            self.clone(),
            library.facet.clone(),
            Some(library.id.clone()),
            LibraryScanMode::Additive,
            Some(session_id.to_string()),
        )
        .await?;

        let result = self
            .execute_started_library_scan_session(
                actor,
                &library.facet,
                &library.id,
                &library_paths,
                &session.session_id,
                LibraryScanMode::Additive,
                None,
                None,
            )
            .await;

        match result {
            Ok(mut summary) => {
                // A refresh that ends with a warning has something to show.
                if self
                    .runtime
                    .library
                    .library_scan_tracker
                    .get_session(&session.session_id)
                    .await
                    .is_some_and(|session| {
                        session.completion_status() == crate::LibraryScanStatus::Warning
                    })
                {
                    summary.other_changes += 1;
                }
                self.finalize_started_library_scan_session(&session.session_id, &summary)
                    .await;
                Ok(summary)
            }
            Err(error) => {
                LibraryScanCoordinator::new(self.clone(), session.session_id.clone())
                    .fail(error.reason())
                    .await;
                Err(error)
            }
        }
    }
}

/// The trimmed, non-empty root paths a scan of `library` walks.
fn configured_library_scan_paths(library: &scryer_domain::Library) -> AppResult<Vec<String>> {
    let library_paths = library
        .roots
        .iter()
        .map(|root| root.path.trim().to_string())
        .filter(|path| !path.is_empty())
        .collect::<Vec<_>>();
    if library_paths.is_empty() {
        return Err(AppError::validation_refused(
            crate::LibraryReason::RootsNotConfigured,
            "library roots are not configured",
        ));
    }
    Ok(library_paths)
}
