pub(crate) mod disc_import;
pub(crate) mod film_link;
pub(crate) mod job_run;
mod reported_sources;
mod sidecars;

pub(crate) use sidecars::language_suffix as subtitle_language_suffix;

use crate::disk::{Disk, EntryKind, PathFaultCause, PathReading, Removal, Remove, reason};
use crate::download_output_share::{HeldShareOutcome, ShareCleanupRefusal};
use crate::helpers::parse_usable_release_title;
use crate::import::source::ImportSource;
use crate::import::source_fault::more_pressing_fault;
use crate::import::srrdb::{crc32_iso_hdlc_of_file, srrdb_lookup_applies};
#[cfg(test)]
use crate::import_title_resolution::normalize_imdb_id;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{
    AppError, AppResult, AppUseCase, ClientJobLocator, DownloadSubmission,
    DownloadSubmissionIdentity, ImportArtifact, ParsedReleaseMetadata, SubmissionScope,
    app_usecase_post_processing::{PostProcessingContext, spawn_post_processing},
    apply_remote_path_mappings_to_completed_download,
    domain_events::{
        created_media_update, deleted_media_update, modified_media_update, new_title_domain_event,
        title_context_snapshot,
    },
    effective_title_folder_path,
    helpers::{has_usable_release_title_signal, normalize_release_title_signal},
    import_parameters::{extract_parameter, submission_has_scryer_origin},
    nfo::{render_plexmatch, render_tvshow_nfo},
    parse_download_client_remote_path_mappings, parse_release_metadata,
    polling_worker::PollingWorker,
    render_rename_template, sanitize_filesystem_component,
};
use chrono::{DateTime, Utc};
use scryer_domain::{
    Collection, CollectionType, CompletedDownload, DestDirOrigin, DomainEventPayload,
    DownloadQueueItem, Id, ImportCompletedEventData, ImportDecision, ImportErrorCode, ImportRecord,
    ImportResult, ImportSkipReason, ImportStatus, ImportType, MediaFacet,
    MediaFileReleaseRecordedEventData, PostedFileName, Title, TrackedDownloadState, User,
};
// Only a standalone library suffix makes an import candidate, the same list
// library scans catalog; probe-only suffixes and disc companions never do.
use scryer_domain::is_standalone_video_file as is_video_file;
use std::borrow::Cow;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// The name an import writes its copy under, beside `dest`, until the copy
/// is whole: the destination's whole file name with `.tmp_import` added, so
/// two imports into one folder whose names differ only in their extension
/// never share it, and a destination is never its own staged name.
pub fn import_staging_path(dest: &Path) -> PathBuf {
    let mut name = dest.file_name().unwrap_or_default().to_os_string();
    name.push(".tmp_import");
    dest.with_file_name(name)
}

/// The staged names a cancelled import clears: the one it writes now, and
/// the one imports wrote before, the destination's extension replaced by
/// `tmp_import`, which may be left from an import cancelled under that
/// spelling. A name that is the destination itself is never one of them.
fn cancelled_import_staging_paths(dest: &Path) -> Vec<PathBuf> {
    let mut paths = vec![import_staging_path(dest)];
    let earlier = dest.with_extension("tmp_import");
    if earlier != dest && !paths.contains(&earlier) {
        paths.push(earlier);
    }
    paths
}
use std::time::{Duration, Instant};

const IMPORT_TRANSFER_PROGRESS_MIN_INTERVAL: Duration = Duration::from_secs(1);
const IMPORT_TRANSFER_PROGRESS_MIN_BYTES: u64 = 64 * 1024 * 1024;
const IMPORT_TRANSFER_HEARTBEAT_INTERVAL: Duration = Duration::from_secs(30);
/// How long a running import may go without writing anything before it counts
/// as cut off. A transfer writes its progress far more often.
pub const IMPORT_STALE_RECOVERY_SECONDS: i64 = 45 * 60;

fn should_persist_import_transfer_progress(
    progress: &crate::ImportFileTransferProgress,
    last_phase: Option<scryer_domain::ImportTransferPhase>,
    last_bytes: u64,
    last_emit: Option<Instant>,
) -> bool {
    if last_phase != Some(progress.phase) {
        return true;
    }
    if progress.bytes == 0 || progress.bytes >= progress.total_bytes {
        return true;
    }
    if progress.bytes.saturating_sub(last_bytes) >= IMPORT_TRANSFER_PROGRESS_MIN_BYTES {
        return true;
    }
    last_emit.is_none_or(|instant| instant.elapsed() >= IMPORT_TRANSFER_PROGRESS_MIN_INTERVAL)
}

fn should_persist_import_transfer_heartbeat(last_emit: Option<Instant>) -> bool {
    last_emit.is_none_or(|instant| instant.elapsed() >= IMPORT_TRANSFER_HEARTBEAT_INTERVAL)
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct ImportDestinationOwnership {
    episode_ids: Vec<String>,
    series_movie_link_ids: Vec<String>,
    /// The quality profile of the title the placed file is kept for. Every
    /// import catalog write goes through
    /// [`CoordinatedImportFileResult::insert_or_reuse_media_file`], which
    /// files the row under this key.
    profile_slot: scryer_domain::ProfileSlot,
}

impl ImportDestinationOwnership {
    pub(crate) fn title() -> Self {
        Self {
            episode_ids: Vec::new(),
            series_movie_link_ids: Vec::new(),
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    pub(crate) fn episodes(episode_ids: &[String]) -> Self {
        Self {
            episode_ids: episode_ids.to_vec(),
            series_movie_link_ids: Vec::new(),
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    pub(crate) fn series_movie(
        series_movie_link_id: &str,
        linked_episode_id: Option<&str>,
    ) -> Self {
        Self {
            episode_ids: linked_episode_id.map(str::to_string).into_iter().collect(),
            series_movie_link_ids: vec![series_movie_link_id.to_string()],
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    pub(crate) fn upgrade(episode_ids: &[String], existing_file: &crate::TitleMediaFile) -> Self {
        let episode_ids = if episode_ids.is_empty() {
            existing_file.episode_id.iter().cloned().collect()
        } else {
            episode_ids.to_vec()
        };
        Self {
            episode_ids,
            series_movie_link_ids: existing_file.series_movie_link_ids.clone(),
            profile_slot: existing_file.profile_slot.clone(),
        }
    }

    /// The same ownership for one quality profile of the title.
    pub(crate) fn in_profile_slot(mut self, profile_slot: &scryer_domain::ProfileSlot) -> Self {
        self.profile_slot = profile_slot.clone();
        self
    }

    fn associations(&self) -> crate::MediaFileAssociations {
        crate::MediaFileAssociations {
            episode_ids: self.episode_ids.clone(),
            series_movie_link_ids: self.series_movie_link_ids.clone(),
        }
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "import progress wiring carries source, destination, library, and source validation context"
)]
pub(crate) async fn import_file_with_record_progress(
    app: &AppUseCase,
    import_id: &str,
    library_id: &str,
    facet: &scryer_domain::MediaFacet,
    ownership: &ImportDestinationOwnership,
    source: &Path,
    dest: &Path,
    mode: scryer_domain::ImportMode,
    expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    completed: Option<&scryer_domain::CompletedDownload>,
) -> AppResult<CoordinatedImportFileResult> {
    // Read before anything is placed: where a hard link is not possible, a
    // source nothing needs afterwards is placed itself instead of copied.
    let source_after_import = match mode {
        scryer_domain::ImportMode::Move => crate::ImportSourceAfterImport::Disposable,
        scryer_domain::ImportMode::HardlinkOrCopy => {
            crate::seeding_gate::source_after_download_import(app, library_id, facet, completed)
                .await
        }
    };
    let archive_workspace_source =
        crate::archive_extractor::is_archive_workspace_output(source, dest);
    let destination_permit = app
        .runtime
        .imports
        .execution_coordinator
        .acquire_destination(dest)
        .await;
    let permissions = app
        .resolve_import_file_permissions(Some(library_id), facet)
        .await?;
    let active_stream = app
        .runtime
        .imports
        .active_streams
        .register(import_id, library_id, facet.clone(), source, dest)
        .await;
    let (progress_tx, mut progress_rx) =
        tokio::sync::mpsc::unbounded_channel::<crate::ImportFileTransferProgress>();
    let progress_app = app.clone();
    let progress_import_id = import_id.to_string();
    let progress_stream = active_stream.clone();
    let progress_task = tokio::spawn(async move {
        let mut last_phase = None;
        let mut last_bytes = 0u64;
        let mut last_emit = None;
        let mut last_progress: Option<crate::ImportFileTransferProgress> = None;
        let mut heartbeat = tokio::time::interval(IMPORT_TRANSFER_HEARTBEAT_INTERVAL);
        heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);

        loop {
            tokio::select! {
                maybe_progress = progress_rx.recv() => {
                    let Some(progress) = maybe_progress else {
                        break;
                    };
                    progress_stream
                        .update_transfer(progress.phase, progress.bytes, progress.total_bytes)
                        .await;
                    // Read-back offsets are transient telemetry, never restart
                    // checkpoints. Persist the phase once with a zero offset.
                    let mut progress = progress;
                    if progress.phase == scryer_domain::ImportTransferPhase::Verifying {
                        progress.bytes = 0;
                    }
                    last_progress = Some(progress.clone());
                    if !should_persist_import_transfer_progress(
                        &progress, last_phase, last_bytes, last_emit,
                    ) {
                        continue;
                    }

                    match progress_app
                        .update_import_transfer_progress_and_notify(
                            &progress_import_id,
                            progress.phase,
                            progress.bytes,
                            progress.total_bytes,
                        )
                        .await
                    {
                        Ok(()) => {
                            last_phase = Some(progress.phase);
                            last_bytes = progress.bytes;
                            last_emit = Some(Instant::now());
                        }
                        Err(error) => {
                            tracing::warn!(
                                import_id = %progress_import_id,
                                error = %error,
                                "failed to persist import transfer progress"
                            );
                        }
                    }
                }
                _ = heartbeat.tick() => {
                    if !should_persist_import_transfer_heartbeat(last_emit) {
                        continue;
                    }
                    let Some(progress) = last_progress.clone() else {
                        continue;
                    };

                    match progress_app
                        .update_import_transfer_progress_and_notify(
                            &progress_import_id,
                            progress.phase,
                            progress.bytes,
                            progress.total_bytes,
                        )
                        .await
                    {
                        Ok(()) => {
                            last_phase = Some(progress.phase);
                            last_bytes = progress.bytes;
                            last_emit = Some(Instant::now());
                        }
                        Err(error) => {
                            tracing::warn!(
                                import_id = %progress_import_id,
                                error = %error,
                                "failed to persist import transfer heartbeat"
                            );
                        }
                    }
                }
            }
        }
    });

    let execution_context = crate::ImportFileExecutionContext::new(
        completed.map_or_default(|item| item.client_id.as_str()),
        completed.map_or_default(|item| item.client_type.as_str()),
    )
    .with_active_import_stream(active_stream.clone())
    .with_archive_workspace_source(archive_workspace_source)
    .with_source_after_import(source_after_import);
    // FR-045: the depth is resolved *at import time*, not at process start, so
    // a preference change takes effect on the next import rather than the next
    // restart.
    let verification_depth = app.resolve_verification_depth().await;
    let result = app
        .services
        .workflow
        .file_importer
        .import_file_verified_with_execution_context(
            source,
            dest,
            mode,
            expected_source,
            Some(progress_tx),
            &permissions,
            &execution_context,
            verification_depth,
        )
        .await;

    // A stream cancelled before it left its queued point placed nothing, so
    // the staged names beside its destination are not its own: leave them.
    if matches!(&result, Err(AppError::Canceled(_))) && active_stream.started().await {
        for temporary_destination in cancelled_import_staging_paths(dest) {
            if let Err(error) = Disk::process()
                .remove(&temporary_destination, Remove::File)
                .await
            {
                tracing::warn!(
                    import_id,
                    path = %temporary_destination.display(),
                    error = %error,
                    "failed to remove cancelled import temporary destination"
                );
            }
        }
    }

    if let Err(error) = progress_task.await {
        tracing::warn!(import_id, error = %error, "import transfer progress task failed");
    }

    active_stream.finish().await;

    let result = result?;
    if result.source_disposition == scryer_domain::ImportSourceDisposition::IsLibraryFile
        && completed.is_some()
    {
        record_library_file_for_download(app, import_id, source, dest).await?;
    }
    if result.library_file_unsettled && completed.is_some() {
        record_library_files_unsettled(
            app,
            import_id,
            &[crate::UnsettledLibraryFile::new(source, dest)],
        )
        .await?;
    }
    let finalization_permit = app
        .runtime
        .imports
        .execution_coordinator
        .acquire_finalization()
        .await;
    let undo = PlacedFileUndo::for_import(&result, archive_workspace_source);
    Ok(CoordinatedImportFileResult {
        result,
        undo,
        ownership: ownership.clone(),
        _finalization_permit: finalization_permit,
        destination_permit: Arc::new(destination_permit),
    })
}

/// The import's file is the library file, and a download client still holds
/// an entry for it. The import's row records that the client may remove its
/// entry but never its data; a terminal cleanup reads that with the download's
/// holds. With no download identity to record it under, or a record that does
/// not land, the import refuses as the destination being its own source, so
/// nothing is left for a client to remove with its data.
pub(crate) async fn record_library_file_for_download(
    app: &AppUseCase,
    import_id: &str,
    source: &Path,
    dest: &Path,
) -> AppResult<()> {
    let recorded = app
        .services
        .workflow
        .imports
        .record_library_holds_download_payload(import_id)
        .await;
    match recorded {
        Ok(true) => Ok(()),
        outcome => {
            if let Err(error) = &outcome {
                tracing::warn!(import_id, error = %error,
                    "could not record that the download's file is the library file");
            }
            Err(AppError::ManualReconciliationRefused {
                message: format!(
                    "import destination {} is the source {} itself, and the download's data could not be kept from its client; nothing was removed",
                    dest.display(),
                    source.display()
                ),
                reason: crate::ImportReason::DestinationIsSource.code(),
                facts: Vec::new(),
            })
        }
    }
}

/// The import left the download's files `files` on library files without
/// telling whether each is the library file itself, and a download client
/// still holds an entry for them. The import's row records them, so a
/// cleanup about to remove the download's data settles them first. With no
/// download identity to record them under, or a record that does not land,
/// the import refuses as an unknown alias, so nothing is left for a client to
/// remove with its data.
pub(crate) async fn record_library_files_unsettled(
    app: &AppUseCase,
    import_id: &str,
    files: &[crate::UnsettledLibraryFile],
) -> AppResult<()> {
    if files.is_empty() {
        return Ok(());
    }
    let recorded = app
        .services
        .workflow
        .imports
        .record_library_files_unsettled(import_id, files)
        .await;
    match recorded {
        Ok(true) => Ok(()),
        outcome => {
            if let Err(error) = &outcome {
                tracing::warn!(import_id, error = %error,
                    "could not record that a library file may be the download's file");
            }
            let file = &files[0];
            Err(AppError::RepositoryFailed {
                message: format!(
                    "could not tell whether library file {} is the download's file {} itself, and the question could not be kept for the download's cleanup; nothing was removed",
                    file.library().display(),
                    file.source().display()
                ),
                reason: crate::ImportReason::DestinationAliasUnknown.code(),
            })
        }
    }
}

/// An import of the download's file `source` that ends on the library file
/// at `library_path` without placing anything, as a re-run that finds the
/// file already imported: whether the two are one entry is asked here before
/// a client may remove the download with its data. A row with no
/// library-holds mark has not been checked, so this runs whether or not one
/// is recorded. One entry records the mark, so the client removes its entry
/// only; separate entries, or a file that is gone, record nothing. Where the
/// cheap reads cannot tell, the download's file is never set aside, since
/// the import keeps it and it may be seeding: the answer is
/// [`LibraryFileSameness::Unsettled`], which the caller records for the
/// download's cleanup. A check that fails refuses as an unknown alias,
/// keeping everything.
///
/// The check runs through the file importer, in the source's turn, since it
/// may put back a source an earlier check set aside.
///
/// A source that reads missing may be the download's file an earlier check
/// set aside and could not put back: a nonempty regular file at its
/// set-aside name is renamed back, never replacing anything, and the check
/// goes on with it; an empty one there is removed. One that cannot go back
/// refuses with the name it is kept at.
///
/// Probes: one read of each file; where the source reads missing, one read of
/// its set-aside name, and, when a file is put back, its rename and the
/// source's read again.
pub(crate) async fn settle_already_imported_source(
    app: &AppUseCase,
    import_id: &str,
    source: &Path,
    library_path: &Path,
) -> AppResult<LibraryFileSameness> {
    let depth = app.resolve_verification_depth().await;
    let sameness = app
        .services
        .workflow
        .file_importer
        .library_file_sameness_without_set_aside(source, library_path, depth)
        .await?;
    if sameness == LibraryFileSameness::Same {
        record_library_file_for_download(app, import_id, source, library_path).await?;
    }
    Ok(sameness)
}

/// Whether a library file is the download's file itself, as far as reads
/// that never move the download's file can tell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LibraryFileSameness {
    /// One entry: the library file is the download's file.
    Same,
    /// Separate entries, or one of the two is gone.
    Apart,
    /// The reads could not tell; only setting the download's file aside can.
    Unsettled,
}

/// Whether the library file at `library_path` is the download's file
/// `source` itself, as [`settle_already_imported_source`] asks, content
/// checked at `depth`, the operator's setting. The caller keeps any other
/// work on `source` in this process from running meanwhile: the set-aside
/// test moves the source for a moment.
pub fn library_file_is_import_source_blocking(
    source: &Path,
    library_path: &Path,
    depth: crate::VerificationDepth,
) -> AppResult<bool> {
    library_file_sameness_blocking(source, library_path, depth, true)
        .map(|sameness| sameness == LibraryFileSameness::Same)
}

/// Whether the library file at `library_path` is the download's file
/// `source` itself, as far as reads that never set the download's file aside
/// can tell; [`LibraryFileSameness::Unsettled`] where only the set-aside test
/// of [`library_file_is_import_source_blocking`] could. The caller keeps any
/// other work on `source` in this process from running meanwhile: a source an
/// earlier check set aside is put back first.
pub fn library_file_sameness_without_set_aside_blocking(
    source: &Path,
    library_path: &Path,
    depth: crate::VerificationDepth,
) -> AppResult<LibraryFileSameness> {
    library_file_sameness_blocking(source, library_path, depth, false)
}

/// The two files told apart in the order of evidence: numbers that say one
/// file with no other name are one entry; otherwise their content at
/// `depth`, where content that differs proves two files with no rename;
/// only a pair whose content matches goes on to the set-aside test.
///
/// Probes: one read of each file; where the numbers do not say, one open and
/// two handle stats of each, read whole at full depth and sampled otherwise;
/// for a matched pair, the set-aside test's two renames, one read and one
/// listing.
fn library_file_sameness_blocking(
    source: &Path,
    library_path: &Path,
    depth: crate::VerificationDepth,
    set_aside: bool,
) -> AppResult<LibraryFileSameness> {
    use crate::disk::{AsideRemoval, Pair, PutBackAside, Sameness};
    use LibraryFileSameness::{Apart, Same, Unsettled};
    let unknown = |why: &str| AppError::RepositoryFailed {
        message: format!(
            "could not tell whether library file {} is the download's file {} itself: {why}; nothing was removed",
            library_path.display(),
            source.display()
        ),
        reason: crate::ImportReason::DestinationAliasUnknown.code(),
    };
    // The download's file waits at `at` for an operator; nothing was removed.
    let kept_aside = |at: &Path, why: String| AppError::ManualReconciliationRefused {
        message: format!(
            "the download's file {} was set aside at {} while telling whether library file {} is it, and could not be put back{why}; nothing was removed",
            source.display(),
            at.display(),
            library_path.display()
        ),
        reason: crate::ImportReason::DestinationAliasUnknown.code(),
        facts: vec![crate::RefusalFact {
            key: crate::error_reasons::import::KEPT_PATH_FACT,
            value: crate::RefusalFactValue::Text(at.display().to_string()),
        }],
    };
    if source == library_path {
        return Ok(Same);
    }
    let disk = Disk::process();
    let read_source = || match disk.fingerprint_blocking(source) {
        Ok(mark) => Ok(Some(mark)),
        Err(reading) if reading.exists() == Some(false) => Ok(None),
        Err(_) => Err(unknown("the download's file did not read")),
    };
    let source_mark = match read_source()? {
        Some(mark) => mark,
        // An earlier check may have left the download's file at its
        // set-aside name: it goes back first, as an import's start does.
        None => match disk.put_back_set_aside_source_blocking(source) {
            PutBackAside::PutBack => match read_source()? {
                Some(mark) => mark,
                None => return Ok(Apart),
            },
            PutBackAside::Nothing => return Ok(Apart),
            PutBackAside::SourceNameTaken { at } => {
                return Err(kept_aside(
                    &at,
                    ", because the source's name holds something again".into(),
                ));
            }
            PutBackAside::Failed { at, error } => {
                tracing::error!(
                    source = %source.display(),
                    at = %at.display(),
                    error = %error,
                    "a download's file left at its set-aside name could not be put back"
                );
                return Err(kept_aside(&at, format!(": {error}")));
            }
        },
    };
    let kept = match disk.fingerprint_blocking(library_path) {
        Ok(mark) => mark,
        Err(reading) if reading.exists() == Some(false) => return Ok(Apart),
        Err(_) => return Err(unknown("the library file did not read")),
    };
    if !kept.has_other_names() && source_mark.same_file(&kept) == Sameness::Same {
        return Ok(Same);
    }
    let depth = crate::location::verify::disk_depth(depth);
    match disk.tell_pair_blocking(source, &source_mark, library_path, &kept, depth) {
        Pair::Differs => return Ok(Apart),
        Pair::Unsettled(why) => return Err(unknown(&why)),
        Pair::OneFile | Pair::Matched => {}
    }
    if !set_aside {
        return Ok(Unsettled);
    }
    match disk.tell_apart_by_set_aside_checked_blocking(
        source,
        &source_mark,
        library_path,
        &kept,
        depth,
    ) {
        AsideRemoval::Apart => Ok(Apart),
        AsideRemoval::SameEntry => Ok(Same),
        AsideRemoval::PutBackFailed { at, .. } | AsideRemoval::SetAsideMoved { at, .. } => {
            Err(kept_aside(&at, String::new()))
        }
        _ => Err(unknown("the set-aside test did not tell")),
    }
}

impl AppUseCase {
    pub async fn list_active_import_streams(
        &self,
        actor: &User,
    ) -> AppResult<Vec<crate::ActiveImportStream>> {
        let allowed_library_ids = self.require_privileged_library_ids(actor, None).await?;
        Ok(self
            .runtime
            .imports
            .active_streams
            .snapshot()
            .await
            .into_iter()
            .filter(|stream| allowed_library_ids.contains(&stream.library_id))
            .collect())
    }

    pub async fn subscribe_active_import_streams(
        &self,
        actor: &User,
    ) -> AppResult<tokio::sync::watch::Receiver<crate::ActiveImportStreamSync>> {
        if self.privileged_library_ids(actor, None).await?.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::ImportReason::DoNotAccessAnyLibraries,
                "You do not have access to any libraries".to_string(),
            ));
        }
        Ok(self.runtime.imports.active_streams.subscribe())
    }

    pub async fn cancel_active_import_stream(
        &self,
        actor: &User,
        stream_id: &str,
    ) -> AppResult<()> {
        let stream = self
            .runtime
            .imports
            .active_streams
            .get(stream_id)
            .await
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::ImportReason::ActiveImportStreamNotFound,
                    format!("active import stream {stream_id}"),
                )
            })?;
        self.require_library_permission(
            actor,
            &stream.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        self.runtime
            .imports
            .active_streams
            .request_cancel(stream_id)
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::ImportReason::Unavailable,
                    "The import is no longer cancellable".to_string(),
                )
            })?;
        Ok(())
    }
}

/// What an import that fails after placing its file does with that file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PlacedFileUndo {
    /// The import still has its source, or made it itself, so the placed file
    /// is removed.
    Remove,
    /// The placed file is the source itself, renamed: it is the only copy, so
    /// it goes back to the path it came from.
    PutBack(PathBuf),
    /// The placed file is the source itself and where it came from is not
    /// known, so it stays where it is.
    Leave,
}

impl PlacedFileUndo {
    fn for_import(
        result: &scryer_domain::ImportFileResult,
        archive_workspace_source: bool,
    ) -> Self {
        match result.source_disposition {
            // Extraction output is Scryer's own scratch; the archive is still
            // there to extract again.
            scryer_domain::ImportSourceDisposition::RenamedIntoPlace
                if !archive_workspace_source =>
            {
                Self::PutBack(result.source_path.clone())
            }
            scryer_domain::ImportSourceDisposition::RenamedIntoPlace
            | scryer_domain::ImportSourceDisposition::Retained
            | scryer_domain::ImportSourceDisposition::IsLibraryFile => Self::Remove,
        }
    }

    /// Undoes the placement of the file now at `placed`. A file that is the
    /// only copy is never removed: when it cannot go back to its own path,
    /// which it never takes from another file, it stays at `placed`.
    pub(crate) async fn undo(&self, placed: &Path) {
        match self {
            Self::Remove => {
                if let Err(error) = crate::fs_safety::remove_file_safely_if_exists(placed).await {
                    tracing::error!(
                        error = %error,
                        path = %placed.display(),
                        "failed to remove the placed file of an import that did not finish"
                    );
                }
            }
            Self::PutBack(source) => {
                match Disk::process().move_exclusive(placed, source.clone()).await {
                    Ok(_) => {}
                    // Already undone, or moved on by a later step that keeps it.
                    Err(error) if error.reason() == crate::disk::reason::DISK_PATH_MISSING => {}
                    Err(error) => tracing::error!(
                        error = %error,
                        path = %placed.display(),
                        source = %source.display(),
                        "an import that did not finish could not put its file back where it came from; the file was left in place"
                    ),
                }
            }
            Self::Leave => tracing::warn!(
                path = %placed.display(),
                "the placed file of an import that did not finish is the only copy and was left in place"
            ),
        }
    }
}

pub(crate) struct CoordinatedImportFileResult {
    result: scryer_domain::ImportFileResult,
    undo: PlacedFileUndo,
    ownership: ImportDestinationOwnership,
    _finalization_permit: tokio::sync::OwnedSemaphorePermit,
    destination_permit: ImportDestinationPermit,
}

pub(crate) type ImportDestinationPermit = Arc<tokio::sync::OwnedMutexGuard<()>>;

pub(crate) struct CoordinatedMediaFilePersistence {
    pub(crate) media_file_id: String,
    pub(crate) reused_existing: bool,
    pub(crate) destination_created: bool,
}

impl CoordinatedImportFileResult {
    /// How this import's placed file is undone when a later step fails.
    pub(crate) fn undo(&self) -> &PlacedFileUndo {
        &self.undo
    }

    /// Whether the file placed is the source itself, so an import that does
    /// not finish has nothing left at its source to fall back on.
    pub(crate) fn placed_the_source(&self) -> bool {
        match &self.undo {
            PlacedFileUndo::Remove => false,
            PlacedFileUndo::PutBack(_) | PlacedFileUndo::Leave => true,
        }
    }

    /// Records the placed file in the catalog. When that fails and the file is
    /// the source itself, it is put back at its source first, so the import
    /// can run again.
    pub(crate) async fn insert_or_reuse_media_file(
        &self,
        app: &AppUseCase,
        input: &crate::InsertMediaFileInput,
    ) -> AppResult<CoordinatedMediaFilePersistence> {
        let associations = self.ownership.associations();
        let destination_created = matches!(
            self.result.destination_disposition,
            scryer_domain::ImportDestinationDisposition::Created
        );
        let (mut input, hashes) = self.with_landed_facts(input);
        input.profile_slot = self.ownership.profile_slot.clone();
        let claimed = app
            .services
            .library
            .media_files
            .claim_import_destination(&input, &associations, hashes.as_ref())
            .await;
        let claimed = match claimed {
            Ok(claimed) => claimed,
            Err(error) => {
                if self.placed_the_source() {
                    self.undo.undo(&self.result.dest_path).await;
                }
                return Err(error);
            }
        };
        if hashes.is_some() {
            tracing::debug!(
                media_file_id = %claimed.media_file_id,
                "recorded import content hashes with the destination's size and signature"
            );
        }
        Ok(CoordinatedMediaFilePersistence {
            media_file_id: claimed.media_file_id,
            reused_existing: matches!(
                claimed.disposition,
                crate::MediaFileCatalogDisposition::Reused
            ),
            destination_created,
        })
    }

    /// The row as the copy left the file: the destination's signature read
    /// from the mark taken once it landed, and what the copy proved about its
    /// bytes. The claim writes the size, the signature and the hashes
    /// together, so a row never pairs a hash with another file's signature.
    ///
    /// Only a proven copy that read the whole file has hashes: a hardlink, a
    /// same-filesystem rename and a copy the file server made at quick depth
    /// read no bytes to hash, and leave the columns for the backfill job to
    /// fill.
    /// A destination with no mark keeps no signature, so its hash is read
    /// again before the disk owner answers with it.
    fn with_landed_facts(
        &self,
        input: &crate::InsertMediaFileInput,
    ) -> (
        crate::InsertMediaFileInput,
        Option<crate::location::model::PersistedContentHashes>,
    ) {
        let mut input = input.clone();
        let Some(verification) = self.result.verification.as_ref() else {
            return (input, None);
        };
        let mark = verification
            .destination_mark
            .as_deref()
            .and_then(crate::disk::Mark::from_stored)
            .filter(|mark| {
                mark.len()
                    .is_some_and(|len| i64::try_from(len).ok() == Some(input.size_bytes))
            });
        let signature = mark
            .as_ref()
            .and_then(crate::disk::Mark::modified)
            .and_then(crate::file_source_signature::file_source_signature_from_modified);
        input.source_signature_scheme = signature.as_ref().map(|s| s.scheme.clone());
        input.source_signature_value = signature.map(|s| s.value);
        let hashes = verification
            .hashes
            .as_ref()
            .filter(|_| verification.permits_source_removal())
            .map(|hashes| {
                crate::location::model::PersistedContentHashes::from_verified(
                    hashes,
                    &verification.depth,
                    mark.as_ref(),
                    Utc::now(),
                )
            });
        (input, hashes)
    }

    pub(crate) fn destination_permit(&self) -> ImportDestinationPermit {
        Arc::clone(&self.destination_permit)
    }
}

impl std::ops::Deref for CoordinatedImportFileResult {
    type Target = scryer_domain::ImportFileResult;

    fn deref(&self) -> &Self::Target {
        &self.result
    }
}

/// The download folder a completed-download import read its files from, with
/// the client's remote path mappings applied. `None` for a manual import or a
/// payload this version cannot read.
pub(crate) async fn completed_import_download_dir(
    app: &AppUseCase,
    record: &ImportRecord,
) -> Option<PathBuf> {
    let payload =
        scryer_codec::json::from_str::<StoredCompletedImportRequestPayload>(&record.payload_json)
            .ok()?;
    let mut completed = match payload {
        StoredCompletedImportRequestPayload::Current(payload) => payload.completed,
        StoredCompletedImportRequestPayload::Legacy(completed) => completed,
    };
    crate::download_client_path_mappings::settle_completed_download_location(app, &mut completed)
        .await;
    let dir = completed.dest_dir.trim();
    (!dir.is_empty()).then(|| stored_path_to_path_buf(dir))
}

// This facade keeps the previous module scope while the former junk drawer is
// mechanically split into functional source files.
include!("poller.rs");
include!("completed.rs");
include!("movie.rs");
include!("series_movie.rs");
include!("series_plan.rs");
include!("series.rs");
include!("paths.rs");
include!("metadata.rs");
include!("wanted.rs");
include!("manual.rs");
include!("manual_verdict.rs");
include!("results.rs");
include!("retry.rs");
include!("held_sources.rs");
include!("burned_source.rs");
include!("tests.rs");
