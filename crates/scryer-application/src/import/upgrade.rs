//! Quality-upgrade workflow for media files.
//!
//! When a new import scores higher than an existing file for the same title,
//! the replacement is imported and validated before the old file is recycled
//! or deleted.

use crate::disk::{
    Access, Disk, EntryKind, Parents, PathFault, PathFaultCause, Remove, Replace, reason,
};
use crate::domain_events::{
    DomainEventActor, created_media_update, deleted_media_update, modified_media_update,
    new_title_domain_event, title_context_snapshot,
};
use crate::import_workflow::PlacedFileUndo;
use crate::location::model::VerificationDepth;
use crate::recycle_bin::{self, RecycleBinConfig};
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::types::TitleMediaFile;
use crate::{AppError, AppResult, AppUseCase, InsertMediaFileInput};
use chrono::{DateTime, Duration, Utc};
use scryer_domain::{
    DomainEventPayload, ImportMode, ImportSourceCleanupGuard, MediaFileDeletedEventData,
    MediaFileDeletedReason, MediaFileUpgradedEventData, Title, User,
};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// Result of a successful upgrade operation.
#[derive(Debug)]
pub struct UpgradeOutcome {
    pub old_score: i32,
    pub new_score: i32,
    pub new_file_id: String,
    /// Size of the replacement file, so callers can report imported bytes
    /// without re-reading the media file row.
    pub new_size_bytes: i64,
    pub recycle_entry_committed: bool,
    pub source_cleanup: Option<Box<ImportSourceCleanupGuard>>,
    pub final_path_string: String,
    /// Path of the replaced file when the replacement landed at a different
    /// path; `None` when the old file was replaced in place.
    pub previous_path: Option<String>,
    /// How the replacement file was placed, for the import's record.
    pub placement: scryer_domain::ImportFilePlacement,
    pub(crate) destination_permit: crate::import_workflow::ImportDestinationPermit,
}

/// Media path updates describing a replacement: the old file deleted and the
/// new one created when the path changed, or a single in-place modification
/// when `previous_path` is `None`.
pub(crate) fn upgrade_media_updates(
    previous_path: Option<&str>,
    dest_path: &str,
) -> Vec<scryer_domain::MediaPathUpdate> {
    match previous_path {
        Some(previous_path) => vec![
            deleted_media_update(previous_path.to_string()),
            created_media_update(dest_path.to_string()),
        ],
        None => vec![modified_media_update(dest_path.to_string())],
    }
}

pub enum UpgradeResult {
    Upgraded(UpgradeOutcome),
    Rejected(crate::post_download_gate::ImportedFileRejection),
}

pub(crate) struct UpgradeRecycleContext {
    pub(crate) media_root: String,
    pub(crate) recycle_config: RecycleBinConfig,
}

pub(crate) async fn resolve_old_file_recycle_context(
    app: &AppUseCase,
    title: &Title,
    existing_file: &TitleMediaFile,
) -> AppResult<UpgradeRecycleContext> {
    let old_path = stored_path_to_path_buf(&existing_file.file_path);
    let media_roots = app
        .all_library_root_folders_for_facet(&title.facet)
        .await?
        .into_iter()
        .filter(|root| root.library_id == title.library_id)
        .map(|root| root.path.trim().to_string())
        .filter(|path| !path.is_empty())
        .collect::<Vec<_>>();

    if media_roots.is_empty() {
        return Err(AppError::validation_refused(
            crate::ImportReason::MediaRootRequired,
            format!(
                "refusing to upgrade {} because library {} has no configured media roots for old-file cleanup",
                title.name, title.library_id
            ),
        ));
    }

    let source_roots = media_roots
        .iter()
        .map(|root| stored_path_to_path_buf(root))
        .collect::<Vec<_>>();
    let old_file_media_root =
        crate::fs_safety::most_specific_containing_root(&old_path, &source_roots).ok_or_else(
            || {
                AppError::validation_refused(crate::ImportReason::PathOutsideLibraryRoot, format!(
                    "refusing to upgrade {} because old file {} is outside the current media roots for library {}; keep the old root configured until existing files are moved, replaced, or deleted",
                    title.name,
                    old_path.display(),
                    title.library_id
                ))
            },
        )?;
    let root_to_check = old_file_media_root.clone();
    tokio::task::spawn_blocking(move || crate::fs_safety::ensure_root_available(&root_to_check))
        .await
        .map_err(|error| AppError::Repository(format!("media root check failed: {error}")))??;

    let recycle_config = app
        .recycle_bin_configs_for_recycling(media_roots)
        .await
        .into_iter()
        .find_map(|(media_root, config)| {
            if media_root.trim().is_empty()
                || configured_roots_match(&stored_path_to_path_buf(&media_root), &old_file_media_root)
            {
                Some(config)
            } else {
                None
            }
        })
        .ok_or_else(|| {
            AppError::validation_refused(crate::ImportReason::RecycleBinConfigRequired, format!(
                "refusing to upgrade {} because no recycle bin config could be resolved for old file root {}",
                title.name,
                old_file_media_root.display()
            ))
        })?;

    Ok(UpgradeRecycleContext {
        media_root: path_to_stored_string(&old_file_media_root),
        recycle_config,
    })
}

fn configured_roots_match(left: &Path, right: &Path) -> bool {
    recycle_bin::path_is_under_configured_root(left, right)
        && recycle_bin::path_is_under_configured_root(right, left)
}

/// Whether the library file an import would replace already holds the source's
/// bytes.
///
/// Import admission accepts a tie, so a source that is imported a second time
/// (a retried pass over a download whose files stay in the client's folder)
/// ties with its own earlier copy and would replace it: the copy goes to the
/// recycle bin and the same bytes are written again, once per retry. Identical
/// bytes are never an upgrade, so callers settle such a source as already
/// imported instead.
///
/// The catalog size gates the probe: a replacement of a different size, which
/// is every real upgrade, reads nothing. Only an equal size costs the disk
/// service's check of both files at `depth`, the operator's verification
/// setting: both read whole at full depth, their sampled windows otherwise.
/// A file that changed while it was read leaves the answer undecided. A
/// file that could not be read is read once more, a link followed: one that
/// is gone holds nothing, so it is different; anything else leaves the
/// answer undecided, and the caller must not replace the library file on it.
pub(crate) async fn incumbent_source_identity(
    existing_file: &TitleMediaFile,
    source_path: &Path,
    source_size: i64,
    depth: crate::disk::Depth,
) -> IncumbentIdentity {
    if !incumbent_size_may_match(existing_file, source_size) {
        return IncumbentIdentity::Different;
    }
    let incumbent_path = stored_path_to_path_buf(&existing_file.file_path);
    let disk = crate::disk::Disk::process();
    match disk
        .check(
            crate::disk::CheckSide::new(source_path),
            crate::disk::CheckSide::new(incumbent_path.as_path()),
            depth,
        )
        .await
    {
        crate::disk::Check::Same => IncumbentIdentity::Identical,
        crate::disk::Check::Differs => IncumbentIdentity::Different,
        crate::disk::Check::Changed => IncumbentIdentity::Undecided,
        crate::disk::Check::Unread(_) => {
            // The check opens each name through its links, so a dead link
            // reads as gone, as the file it names is.
            for path in [source_path, incumbent_path.as_path()] {
                if disk.follow(path).await.exists() == Some(false) {
                    return IncumbentIdentity::Different;
                }
            }
            IncumbentIdentity::Undecided
        }
    }
}

/// Whether the catalog size lets a library file hold the source's bytes.
fn incumbent_size_may_match(existing_file: &TitleMediaFile, source_size: i64) -> bool {
    source_size > 0 && existing_file.size_bytes == source_size
}

/// Whether a library file holds an import source's bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IncumbentIdentity {
    /// The sampled proofs of both files agree.
    Identical,
    /// The sizes or the sampled proofs differ, or one of the files is gone.
    Different,
    /// A file could not be read, so nothing is known.
    Undecided,
}

/// Which superseded library file, if any, already holds the source's bytes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum SupersededSourceIdentity<'a> {
    /// No superseded file holds them; the import may replace them.
    NoneIdentical,
    /// This superseded file holds them; the source is not imported over it.
    Identical(&'a TitleMediaFile),
    /// A same-size superseded file could not be compared; nothing is replaced.
    Undecided(&'a TitleMediaFile),
}

/// Compares the source with every superseded library file. Only same-size
/// files are read, at the depth `depth` resolves to, which is awaited once
/// and only when a same-size file is there to compare. Any identical file
/// that `settles` accepts settles the answer; an identical file it refuses
/// counts as different. Otherwise any file that could not be compared leaves
/// it undecided.
pub(crate) async fn superseded_source_identity<'a>(
    superseded: Vec<&'a TitleMediaFile>,
    source_path: &Path,
    source_size: i64,
    depth: impl std::future::Future<Output = crate::disk::Depth>,
    settles: impl Fn(&TitleMediaFile) -> bool,
) -> SupersededSourceIdentity<'a> {
    let mut undecided = None;
    let mut depth = Some(depth);
    let mut resolved = None;
    for existing_file in superseded {
        if !incumbent_size_may_match(existing_file, source_size) {
            continue;
        }
        let depth = match (resolved, depth.take()) {
            (Some(depth), _) => depth,
            (None, Some(pending)) => *resolved.insert(pending.await),
            (None, None) => unreachable!("the depth is resolved on its first use"),
        };
        match incumbent_source_identity(existing_file, source_path, source_size, depth).await {
            IncumbentIdentity::Identical if settles(existing_file) => {
                return SupersededSourceIdentity::Identical(existing_file);
            }
            IncumbentIdentity::Identical => {}
            IncumbentIdentity::Undecided => {
                undecided.get_or_insert(existing_file);
            }
            IncumbentIdentity::Different => {}
        }
    }
    match undecided {
        Some(existing_file) => SupersededSourceIdentity::Undecided(existing_file),
        None => SupersededSourceIdentity::NoneIdentical,
    }
}

/// The retryable failure for a source that could not be compared with the
/// library file it would replace. The library file stays in place.
pub(crate) fn incumbent_identity_undecided_error(
    existing_file: &TitleMediaFile,
    source_path: &Path,
) -> AppError {
    AppError::temporary_unavailable_reason(
        crate::ImportReason::IncumbentIdentityUndecided,
        format!(
            "could not compare {} with the library file {} it would replace; the library file was left in place and the import will be retried",
            source_path.display(),
            existing_file.file_path
        ),
        None,
    )
}

/// The refusal for an upgrade whose incumbent is kept for another quality
/// profile of the title. Nothing about the release was judged, so it is held,
/// never burned.
pub(crate) fn incumbent_other_profile_rejection(
    existing_file: &TitleMediaFile,
) -> crate::post_download_gate::ImportedFileRejection {
    crate::post_download_gate::ImportedFileRejection {
        message: format!(
            "the library file {} is kept for another quality profile of this title and is not replaced by this import",
            existing_file.file_path
        ),
        recycle_reason: crate::ImportReason::IncumbentOtherQualityProfile.into(),
        skip_reason: Some(scryer_domain::ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: Vec::new(),
        declared_extent: None,
        source_fault: None,
    }
}

/// Execute a guarded file upgrade: import and validate replacement, then retire old.
///
/// The old file is not recycled or deleted until the replacement file is on disk,
/// represented in storage, linked, and validated.
#[expect(
    clippy::too_many_arguments,
    reason = "upgrade execution coordinates file movement, scoring, and persistence state in one transaction"
)]
pub(crate) async fn execute_upgrade(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    title: &Title,
    existing_file: &TitleMediaFile,
    import_profile_slot: &scryer_domain::ProfileSlot,
    source_path: &std::path::Path,
    dest_path: &std::path::Path,
    prepared: &crate::post_download_gate::PreparedImportCandidate,
    stored_quality_label: Option<&str>,
    final_score: i32,
    old_score: i32,
    post_download_scoring_log: Option<String>,
    target_episode_ids: &[String],
    superseded_file_ids: &[String],
    replacement_media_root: Option<&str>,
    old_file_media_root: Option<&str>,
    recycle_config: &RecycleBinConfig,
    import_mode: ImportMode,
    announced_size_bytes: Option<i64>,
    completed: Option<&scryer_domain::CompletedDownload>,
    bad_files: &crate::post_download_gate::TitleBadFiles,
) -> AppResult<UpgradeResult> {
    // An import only ever replaces a file kept for its own quality profile.
    // This is checked before anything touches the disk, so another profile's
    // file is never recycled, overwritten or demoted by it.
    if existing_file.profile_slot != *import_profile_slot {
        return Ok(UpgradeResult::Rejected(incumbent_other_profile_rejection(
            existing_file,
        )));
    }
    // A file marked bad leaves the library only through the operator's
    // confirmed recycle, never as an upgrade's incumbent.
    if let Some(rejection) = bad_files.upgrade_refusal(app, &[existing_file]).await {
        return Ok(UpgradeResult::Rejected(rejection));
    }
    let audit_actor = DomainEventActor::from(actor);

    let old_path = stored_path_to_path_buf(&existing_file.file_path);
    ensure_old_file_disposition_ready(recycle_config, &old_path)?;
    let dest_path_string = path_to_stored_string(dest_path);
    let source_path_string = path_to_stored_string(source_path);

    let scoring_log = upgrade_scoring_log(
        old_score,
        final_score,
        post_download_scoring_log,
        &prepared.rescore_changes,
    );

    let same_final_path = old_path == dest_path;
    let import_path = if same_final_path {
        sibling_guard_path(dest_path, UPGRADE_REPLACEMENT_PREFIX)
    } else {
        dest_path.to_path_buf()
    };

    let replacement = prepare_replacement_before_old_removal(
        app,
        import_id,
        title,
        existing_file,
        source_path,
        &import_path,
        dest_path_string.clone(),
        same_final_path,
        prepared,
        stored_quality_label,
        final_score,
        target_episode_ids,
        superseded_file_ids,
        replacement_media_root,
        &scoring_log,
        &source_path_string,
        import_mode,
        announced_size_bytes,
        completed,
    )
    .await?;

    let finalized = finalize_prepared_upgrade(
        app,
        title,
        existing_file,
        &replacement,
        recycle_config,
        &old_path,
        replacement_media_root,
        old_file_media_root,
    )
    .await?;
    let recycle_entry_committed = finalized.recycled;

    append_upgrade_event(
        app,
        audit_actor.clone(),
        title,
        existing_file,
        UpgradeEventDetails {
            new_file_id: &replacement.new_file_id,
            new_size_bytes: replacement.new_size_bytes,
            dest_path_string: &replacement.final_path_string,
            old_score,
            final_score,
            episode_ids: target_episode_ids,
            import_id,
            source_ref: completed.map(|download| download.download_client_item_id.as_str()),
        },
    )
    .await?;

    if recycle_entry_committed {
        append_upgrade_recycle_event(
            app,
            audit_actor.clone(),
            title,
            existing_file,
            target_episode_ids,
        )
        .await;
    }

    crate::import_workflow::film_link::follow_placed_film_file_with_proof(
        app,
        actor,
        import_id,
        title,
        &finalized.replacement,
        prepared.paired_link_proof.as_ref(),
    )
    .await;

    let previous_path = (existing_file.file_path != replacement.final_path_string)
        .then(|| existing_file.file_path.clone());

    // Every upgrade import ends here, so this is where the new file gets the
    // search a first import starts. A transcode that replaced its original is
    // the same release, not an import, and starts none.
    if prepared.produced_from.is_none() {
        crate::import_workflow::maybe_trigger_subtitle_search(
            app,
            &title.id,
            &replacement.new_file_id,
        );
    }

    Ok(UpgradeResult::Upgraded(UpgradeOutcome {
        old_score,
        new_score: final_score,
        new_file_id: replacement.new_file_id,
        new_size_bytes: replacement.new_size_bytes,
        recycle_entry_committed,
        source_cleanup: replacement.source_cleanup.map(Box::new),
        final_path_string: replacement.final_path_string,
        previous_path,
        placement: replacement.placement,
        destination_permit: replacement.destination_permit,
    }))
}

/// Replace `paired_old`, the film file of the paired title `other`, with a
/// hard link to `new_file`, under the old name with the new file's extension,
/// and name it by `other`'s library when its renamer is on. Returns the new
/// row's id.
///
/// The link is placed, proven and recorded before the old name is touched,
/// and the old name then goes through the same finalization and recycle an
/// upgrade uses. A link that cannot be made leaves `other` as it was.
pub(crate) async fn replace_paired_film_file(
    app: &AppUseCase,
    actor: &User,
    import_id: &str,
    other: &Title,
    paired_old: &TitleMediaFile,
    new_file: &TitleMediaFile,
) -> AppResult<String> {
    let final_score = new_file.acquisition_score.unwrap_or_default();
    use crate::import_workflow::film_link;
    let _title_guard = film_link::admit_follow_into(app, other).await?;
    let new_source = stored_path_to_path_buf(&new_file.file_path);
    let old_path = stored_path_to_path_buf(&paired_old.file_path);
    let recycle = resolve_old_file_recycle_context(app, other, paired_old).await?;
    ensure_old_file_disposition_ready(&recycle.recycle_config, &old_path)?;
    let dest_path = match new_source.extension() {
        Some(extension) => old_path.with_extension(extension),
        None => old_path.clone(),
    };
    let same_final_path = dest_path == old_path;
    let import_path = if same_final_path {
        sibling_guard_path(&dest_path, UPGRADE_REPLACEMENT_PREFIX)
    } else {
        dest_path.clone()
    };
    let destination_permit =
        std::sync::Arc::new(film_link::try_follow_destination(app, &dest_path).await?);
    // Placed and proven before anything is written or recycled: a link that
    // cannot be made leaves the paired title exactly as it was.
    let depth = app.resolve_verification_depth().await;
    film_link::place_film_link(&new_source, &import_path, depth).await?;

    let input = film_link::linked_row_input(new_file, &other.id, &import_path);
    let associations = crate::MediaFileAssociations {
        episode_ids: paired_old.episode_id.iter().cloned().collect(),
        series_movie_link_ids: paired_old.series_movie_link_ids.clone(),
    };
    let claimed = app
        .services
        .library
        .media_files
        .claim_import_destination(&input, &associations, None)
        .await
        .map_err(|error| {
            AppError::validation_refused_with_facts(
                crate::FilmLinkReason::RecordFailed,
                format!(
                    "the link at {} was made but could not be recorded: {error}",
                    import_path.display()
                ),
                vec![crate::RefusalFact::new(
                    crate::error_reasons::location::LEFT_BEHIND_PATH_FACT,
                    path_to_stored_string(&import_path),
                )],
            )
        })?;
    let final_path_string = path_to_stored_string(&dest_path);
    let replacement = PreparedUpgradeReplacement {
        new_file_id: claimed.media_file_id,
        reused_existing: matches!(
            claimed.disposition,
            crate::MediaFileCatalogDisposition::Reused
        ),
        destination_created: true,
        // The other title still holds the file this one is linked to.
        undo: PlacedFileUndo::Remove,
        new_size_bytes: new_file.size_bytes,
        import_path,
        placement: scryer_domain::ImportFilePlacement {
            path: final_path_string.clone(),
            placement: scryer_domain::ImportPlacement::HardLink,
            link_fallback: None,
        },
        final_path_string,
        same_final_path,
        source_cleanup: None,
        destination_permit,
        replaced_episode_ids: replaced_episode_ids(&[], paired_old),
        superseded_file_ids: Vec::new(),
    };
    let recycled = finalize_prepared_upgrade(
        app,
        other,
        paired_old,
        &replacement,
        &recycle.recycle_config,
        &old_path,
        Some(&recycle.media_root),
        Some(&recycle.media_root),
    )
    .await?
    .recycled;

    let audit_actor = DomainEventActor::from(actor);
    if let Err(error) = append_upgrade_event(
        app,
        audit_actor.clone(),
        other,
        paired_old,
        UpgradeEventDetails {
            new_file_id: &replacement.new_file_id,
            new_size_bytes: replacement.new_size_bytes,
            dest_path_string: &replacement.final_path_string,
            old_score: paired_old.acquisition_score.unwrap_or_default(),
            final_score,
            episode_ids: &replacement.replaced_episode_ids,
            import_id,
            source_ref: None,
        },
    )
    .await
    {
        tracing::warn!(error = %error, file_id = %replacement.new_file_id, "the paired film file was replaced but its upgrade event could not be recorded");
    }
    if recycled {
        append_upgrade_recycle_event(
            app,
            audit_actor,
            other,
            paired_old,
            &replacement.replaced_episode_ids,
        )
        .await;
    }
    if app.resolve_rename_enabled(&other.facet).await? {
        match app
            .rename_reassigned_episode_file_without_follow(actor, other, &replacement.new_file_id)
            .await
        {
            Ok(crate::library::rename::ReassignedFileRename::Placed { .. }) => {}
            Ok(outcome) => {
                tracing::warn!(file_id = %replacement.new_file_id, outcome = ?outcome, "the paired film file kept the name it was linked under");
            }
            Err(error) => {
                tracing::warn!(error = %error, file_id = %replacement.new_file_id, "the paired film file kept the name it was linked under");
            }
        }
    }
    Ok(replacement.new_file_id)
}

pub async fn finalize_upgrade_source_cleanup(
    app: &AppUseCase,
    outcome: &UpgradeOutcome,
    completed: Option<&scryer_domain::CompletedDownload>,
) -> AppResult<()> {
    let Some(guard) = outcome.source_cleanup.as_deref().cloned() else {
        return Ok(());
    };
    if crate::import::workflow::defer_import_source_cleanup(
        &guard,
        &stored_path_to_path_buf(&outcome.final_path_string),
        completed,
    ) {
        return Ok(());
    }
    let execution_context = crate::ImportFileExecutionContext::new(
        completed.map_or_default(|item| item.client_id.as_str()),
        completed.map_or_default(|item| item.client_type.as_str()),
    );
    app.services
        .workflow
        .file_importer
        .remove_import_source_after_verified_import_with_context(
            guard,
            &stored_path_to_path_buf(&outcome.final_path_string),
            &execution_context,
        )
        .await
}

/// A finalized upgrade: whether the old file's recycle entry was committed,
/// and the replacement row as validated after the swap.
struct FinalizedUpgrade {
    recycled: bool,
    replacement: TitleMediaFile,
}

struct PreparedUpgradeReplacement {
    new_file_id: String,
    reused_existing: bool,
    destination_created: bool,
    /// What a failed upgrade does with the replacement file.
    undo: PlacedFileUndo,
    /// Size of the replacement file, captured from the import result so the
    /// upgrade event can report it without a second stat or media-file read.
    new_size_bytes: i64,
    import_path: PathBuf,
    final_path_string: String,
    same_final_path: bool,
    source_cleanup: Option<ImportSourceCleanupGuard>,
    /// How the replacement file was placed.
    placement: scryer_domain::ImportFilePlacement,
    destination_permit: crate::import_workflow::ImportDestinationPermit,
    /// The episodes the replaced file covered, as its recycle entry records
    /// them; empty for a movie.
    replaced_episode_ids: Vec<String>,
    /// The other files the same upgrade replaces, cleaned up after it. The
    /// replacement takes their role for the episodes it holds in the swap.
    superseded_file_ids: Vec<String>,
}

/// The episodes an upgrade replaced: its targets, or the replaced file's own
/// episode when no target was given. The same set the upgrade's events carry.
fn replaced_episode_ids(
    target_episode_ids: &[String],
    existing_file: &TitleMediaFile,
) -> Vec<String> {
    let mut episode_ids = target_episode_ids.to_vec();
    if episode_ids.is_empty()
        && let Some(episode_id) = existing_file.episode_id.clone()
    {
        episode_ids.push(episode_id);
    }
    episode_ids.sort();
    episode_ids.dedup();
    episode_ids
}

enum OldFileDisposition {
    Noop,
    PendingRecycle(recycle_bin::RecycleResult),
    Backup(PathBuf),
    /// With the recycle bin off, the old library file was a symbolic link,
    /// set aside at this path. Only the link is ever removed; what it names
    /// belongs to whoever made it. With the bin on, a link is recycled as a
    /// link instead.
    LinkSetAside(PathBuf),
}

const SAME_PATH_UPGRADE_GUARD_SCHEMA: &str = "scryer.same-path-upgrade-guard.v1";
const UPGRADE_GUARD_PHASE_PLANNED: &str = "planned";
const UPGRADE_GUARD_PHASE_OLD_MOVED: &str = "old_moved";
const UPGRADE_GUARD_PHASE_REPLACEMENT_MOVED: &str = "replacement_moved";
const UPGRADE_GUARD_PHASE_DB_SWAPPED: &str = "db_swapped";
const UPGRADE_GUARD_PHASE_DISPOSED: &str = "disposed";
const SAME_PATH_UPGRADE_GUARD_DIR: &str = ".scryer-upgrade-guards";
const SAME_PATH_UPGRADE_GUARD_STALE_AFTER_SECONDS: i64 = 15 * 60;
const SAME_PATH_UPGRADE_GUARD_SUFFIX: &str = ".guard.json";

/// Sibling name prefix of the file a same-path upgrade moves aside.
pub const UPGRADE_OLD_PREFIX: &str = ".scry-uo-";
/// What releases before [`UPGRADE_OLD_PREFIX`] wrote; still recognised.
pub const LEGACY_UPGRADE_OLD_PREFIX: &str = ".scryer-upgrade-old-";
/// Sibling name prefix of the verified replacement a same-path upgrade stages.
pub const UPGRADE_REPLACEMENT_PREFIX: &str = ".scry-ur-";
/// What releases before [`UPGRADE_REPLACEMENT_PREFIX`] wrote; still recognised.
pub const LEGACY_UPGRADE_REPLACEMENT_PREFIX: &str = ".scryer-upgrade-replacement-";
/// Sibling name prefix of an occupant a rollback moves off the final path.
const UPGRADE_ROLLBACK_OCCUPANT_PREFIX: &str = ".scry-ub-";

fn is_upgrade_old_name(name: &str) -> bool {
    name.starts_with(UPGRADE_OLD_PREFIX) || name.starts_with(LEGACY_UPGRADE_OLD_PREFIX)
}

/// Whether `name` is a staged same-path upgrade replacement, under the current
/// or the legacy prefix.
pub fn is_upgrade_replacement_name(name: &str) -> bool {
    name.starts_with(UPGRADE_REPLACEMENT_PREFIX)
        || name.starts_with(LEGACY_UPGRADE_REPLACEMENT_PREFIX)
}

/// Where the replacement file of a same-path upgrade came from, as its guard
/// records it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum UpgradeReplacementOrigin {
    /// The import placed a link or a copy, so removing the replacement loses
    /// nothing.
    #[default]
    SourceKept,
    /// The import placed the source itself, so the replacement is the only
    /// copy.
    SourceItself,
}

impl From<&PlacedFileUndo> for UpgradeReplacementOrigin {
    fn from(undo: &PlacedFileUndo) -> Self {
        match undo {
            PlacedFileUndo::Remove => Self::SourceKept,
            PlacedFileUndo::PutBack(_) | PlacedFileUndo::Leave => Self::SourceItself,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SamePathUpgradeGuardManifest {
    schema: String,
    phase: String,
    title_id: String,
    old_file_id: String,
    old_size_bytes: u64,
    replacement_file_id: String,
    final_path: String,
    backup_path: String,
    staged_replacement_path: String,
    replacement_path: String,
    /// Whether the replacement is a copy or the download's own file. Absent
    /// from guards of releases that never placed the download's own file.
    #[serde(default)]
    replacement_origin: UpgradeReplacementOrigin,
    media_root: String,
    created_at: String,
    updated_at: String,
}

impl SamePathUpgradeGuardManifest {
    fn new(
        title: &Title,
        existing_file: &TitleMediaFile,
        replacement: &PreparedUpgradeReplacement,
        final_path: &Path,
        backup_path: &Path,
        media_root: &Path,
    ) -> Self {
        let now = Utc::now().to_rfc3339();
        Self {
            schema: SAME_PATH_UPGRADE_GUARD_SCHEMA.to_string(),
            phase: UPGRADE_GUARD_PHASE_PLANNED.to_string(),
            title_id: title.id.clone(),
            old_file_id: existing_file.id.clone(),
            old_size_bytes: existing_file.size_bytes as u64,
            replacement_file_id: replacement.new_file_id.clone(),
            final_path: path_to_stored_string(final_path),
            backup_path: path_to_stored_string(backup_path),
            staged_replacement_path: path_to_stored_string(&replacement.import_path),
            replacement_path: replacement.final_path_string.clone(),
            replacement_origin: UpgradeReplacementOrigin::from(&replacement.undo),
            media_root: path_to_stored_string(media_root),
            created_at: now.clone(),
            updated_at: now,
        }
    }
}

fn same_path_upgrade_guard_dir(media_root: &Path) -> PathBuf {
    media_root.join(SAME_PATH_UPGRADE_GUARD_DIR)
}

fn same_path_upgrade_guard_path(media_root: &Path, backup_path: &Path) -> PathBuf {
    let file_name = backup_path
        .file_name()
        // Without its trailing dash, so a nameless path never reads as a guard.
        .unwrap_or_else(|| std::ffi::OsStr::new(UPGRADE_OLD_PREFIX.trim_end_matches('-')));
    same_path_upgrade_guard_dir(media_root).join(format!(
        "{}{SAME_PATH_UPGRADE_GUARD_SUFFIX}",
        file_name.to_string_lossy()
    ))
}

async fn write_same_path_upgrade_guard(
    guard_path: &Path,
    manifest: &SamePathUpgradeGuardManifest,
) -> AppResult<()> {
    if let Some(parent) = guard_path.parent() {
        Disk::process()
            .create_dir(parent, Parents::Create)
            .await
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to create same-path upgrade guard directory {}: {}",
                    parent.display(),
                    error
                ))
            })?;
    }
    let bytes = scryer_codec::json::to_vec_pretty(manifest).map_err(|error| {
        AppError::Repository(format!(
            "failed to encode same-path upgrade guard {}: {}",
            guard_path.display(),
            error
        ))
    })?;
    Disk::process()
        .write(guard_path, bytes, Replace::Allowed, Access::Default)
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to write same-path upgrade guard {}: {}",
                guard_path.display(),
                error
            ))
        })
}

async fn remove_same_path_upgrade_guard_file(guard_path: &Path) {
    if let Err(error) = crate::fs_safety::remove_file_safely_if_exists(guard_path).await {
        tracing::warn!(
            error = %error,
            guard = %guard_path.display(),
            "failed to remove same-path upgrade guard manifest"
        );
        return;
    }

    if let Some(parent) = guard_path.parent()
        && parent.file_name().and_then(|name| name.to_str()) == Some(SAME_PATH_UPGRADE_GUARD_DIR)
        && let Err(error) = Disk::process().remove(parent, Remove::EmptyDir).await
        && error.reason() != reason::DISK_DIRECTORY_NOT_EMPTY
    {
        tracing::debug!(
            error = %error,
            dir = %parent.display(),
            "same-path upgrade guard directory could not be removed after cleanup"
        );
    }
}

async fn read_same_path_upgrade_guard(
    guard_path: &Path,
) -> AppResult<SamePathUpgradeGuardManifest> {
    let bytes = Disk::process().read(guard_path).await.map_err(|error| {
        AppError::Repository(format!(
            "failed to read same-path upgrade guard {}: {}",
            guard_path.display(),
            error
        ))
    })?;
    scryer_codec::json::from_slice(&bytes).map_err(|error| {
        AppError::Repository(format!(
            "failed to decode same-path upgrade guard {}: {}",
            guard_path.display(),
            error
        ))
    })
}

async fn update_same_path_upgrade_guard_phase(guard_path: &Path, phase: &str) -> AppResult<()> {
    let mut manifest = read_same_path_upgrade_guard(guard_path).await?;
    manifest.phase = phase.to_string();
    manifest.updated_at = Utc::now().to_rfc3339();
    write_same_path_upgrade_guard(guard_path, &manifest).await
}

struct ValidatedSamePathUpgradeGuard {
    manifest: SamePathUpgradeGuardManifest,
    updated_at: DateTime<Utc>,
    final_path: PathBuf,
    backup_path: PathBuf,
}

pub(crate) async fn reconcile_same_path_upgrade_guards_locked(app: &AppUseCase) -> AppResult<u32> {
    let mut reconciled = 0u32;
    for root in app.all_library_root_folders().await? {
        let root_path = stored_path_to_path_buf(&root.path);
        reconciled += reconcile_same_path_upgrade_guards_under_root(app, &root_path).await?;
    }
    Ok(reconciled)
}

pub(crate) async fn same_path_upgrade_guard_media_file_ids_locked(
    app: &AppUseCase,
) -> AppResult<HashSet<String>> {
    let mut protected = HashSet::new();
    for root in app.all_library_root_paths().await? {
        let root_path = stored_path_to_path_buf(&root);
        let guard_dir = same_path_upgrade_guard_dir(&root_path);
        let entries = match Disk::process().list(&guard_dir).await {
            Ok(entries) => entries,
            Err(error) if error.reason() == reason::DISK_PATH_MISSING => continue,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    dir = %guard_dir.display(),
                    "failed to collect same-path upgrade guard protected ids"
                );
                continue;
            }
        };
        for entry in entries {
            let path = entry.path;
            if entry.reading.kind() != Some(EntryKind::File)
                || !is_same_path_upgrade_guard_file(&path)
            {
                continue;
            }
            let Ok(manifest) = read_same_path_upgrade_guard(&path).await else {
                continue;
            };
            if manifest.schema == SAME_PATH_UPGRADE_GUARD_SCHEMA {
                protected.insert(manifest.old_file_id.clone());
                protected.insert(manifest.replacement_file_id.clone());
            }
            if validate_same_path_upgrade_guard(&root_path, &guard_dir, &path, manifest.clone())
                .is_err()
            {
                continue;
            }
        }
    }
    Ok(protected)
}

async fn reconcile_same_path_upgrade_guards_under_root(
    app: &AppUseCase,
    root: &Path,
) -> AppResult<u32> {
    let mut reconciled = 0u32;
    let guard_dir = same_path_upgrade_guard_dir(root);
    let entries = match Disk::process().list(&guard_dir).await {
        Ok(entries) => entries,
        Err(error) if error.reason() == reason::DISK_PATH_MISSING => return Ok(0),
        Err(error) => {
            tracing::warn!(
                error = %error,
                dir = %guard_dir.display(),
                "failed to scan same-path upgrade guard directory"
            );
            return Ok(0);
        }
    };

    for entry in entries {
        let path = entry.path;
        if entry.reading.kind() != Some(EntryKind::File) || !is_same_path_upgrade_guard_file(&path)
        {
            continue;
        }
        match reconcile_same_path_upgrade_guard(app, root, &guard_dir, &path).await {
            Ok(true) => reconciled += 1,
            Ok(false) => {}
            Err(error) => tracing::warn!(
                error = %error,
                guard = %path.display(),
                "failed to reconcile same-path upgrade guard"
            ),
        }
    }

    Ok(reconciled)
}

fn is_same_path_upgrade_guard_file(path: &Path) -> bool {
    path.file_name()
        .and_then(|name| name.to_str())
        .map_or_default(|name| {
            is_upgrade_old_name(name) && name.ends_with(SAME_PATH_UPGRADE_GUARD_SUFFIX)
        })
}

fn validate_same_path_upgrade_guard(
    root: &Path,
    guard_dir: &Path,
    guard_path: &Path,
    manifest: SamePathUpgradeGuardManifest,
) -> Result<ValidatedSamePathUpgradeGuard, String> {
    if manifest.schema != SAME_PATH_UPGRADE_GUARD_SCHEMA {
        return Err(format!("unknown schema {}", manifest.schema));
    }
    if guard_path.parent() != Some(guard_dir) || !is_same_path_upgrade_guard_file(guard_path) {
        return Err("guard path is not in the dedicated guard directory".to_string());
    }

    let updated_at = DateTime::parse_from_rfc3339(&manifest.updated_at)
        .map_err(|error| format!("invalid updated_at timestamp: {error}"))?
        .with_timezone(&Utc);
    let manifest_root = stored_path_to_path_buf(&manifest.media_root);
    if manifest_root != root {
        return Err(format!(
            "manifest media root {} does not match scanned root {}",
            manifest_root.display(),
            root.display()
        ));
    }

    let final_path = stored_path_to_path_buf(&manifest.final_path);
    let backup_path = stored_path_to_path_buf(&manifest.backup_path);
    let staged_replacement_path = stored_path_to_path_buf(&manifest.staged_replacement_path);
    let replacement_path = stored_path_to_path_buf(&manifest.replacement_path);

    for (role, path) in [
        ("final", &final_path),
        ("backup", &backup_path),
        ("staged replacement", &staged_replacement_path),
        ("replacement", &replacement_path),
    ] {
        if !recycle_bin::restore_destination_is_under_configured_root(path, root) {
            return Err(format!(
                "{role} path is outside the scanned media root: {}",
                path.display()
            ));
        }
    }
    if replacement_path != final_path {
        return Err("replacement path does not match final path".to_string());
    }
    let final_parent = final_path
        .parent()
        .ok_or_else(|| "final path has no parent".to_string())?;
    if backup_path.parent() != Some(final_parent) {
        return Err("backup path is not a sibling of the final path".to_string());
    }
    if staged_replacement_path.parent() != Some(final_parent) {
        return Err("staged replacement path is not a sibling of the final path".to_string());
    }
    if !backup_path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_upgrade_old_name)
    {
        return Err("backup filename is not an upgrade-old guard filename".to_string());
    }
    if !staged_replacement_path
        .file_name()
        .and_then(|name| name.to_str())
        .is_some_and(is_upgrade_replacement_name)
    {
        return Err(
            "staged replacement filename is not an upgrade-replacement guard filename".to_string(),
        );
    }
    if same_path_upgrade_guard_path(root, &backup_path) != guard_path {
        return Err("guard filename does not match backup path".to_string());
    }

    Ok(ValidatedSamePathUpgradeGuard {
        manifest,
        updated_at,
        final_path,
        backup_path,
    })
}

fn same_path_upgrade_guard_is_recent(updated_at: DateTime<Utc>) -> bool {
    Utc::now().signed_duration_since(updated_at)
        < Duration::seconds(SAME_PATH_UPGRADE_GUARD_STALE_AFTER_SECONDS)
}

/// What is at `path` now, without following a link; `None` only when the disk,
/// or the share the path is on, answered that nothing is. A share that is not
/// connected or does not answer is an error. Never a reused reading: each one
/// decides whether a file is moved aside, restored over a path or later
/// removed, so it must see what another process put there a moment ago.
async fn current_upgrade_entry_kind(path: &Path) -> Result<Option<EntryKind>, PathFault> {
    match Disk::process().read_name(path).await {
        Ok(read) => Ok(Some(read.kind)),
        Err(fault) if fault.cause() == PathFaultCause::Missing => Ok(None),
        Err(fault) => Err(fault),
    }
}

/// Whether a same-path upgrade's `role` entry is at `path`: a regular file,
/// or a library link, which is moved, recycled and removed as the link
/// alone, never followed. Anything else is refused.
async fn same_path_guard_entry_exists(path: &Path, role: &str) -> AppResult<bool> {
    let kind = match current_upgrade_entry_kind(path).await {
        Ok(Some(kind)) => kind,
        Ok(None) => return Ok(false),
        Err(error) => {
            return Err(AppError::Repository(format!(
                "failed to stat same-path upgrade {role} {}: {}",
                path.display(),
                error
            )));
        }
    };
    if kind != EntryKind::File && kind != EntryKind::Symlink {
        return Err(AppError::validation_refused(
            crate::ImportReason::RegularFileRequired,
            format!(
                "refusing same-path upgrade recovery because {role} is not a regular file: {}",
                path.display()
            ),
        ));
    }
    Ok(true)
}

async fn old_media_row_active(
    app: &AppUseCase,
    manifest: &SamePathUpgradeGuardManifest,
) -> AppResult<bool> {
    Ok(app
        .services
        .library
        .media_files
        .get_media_file_by_id(&manifest.old_file_id)
        .await?
        .is_some())
}

async fn reconcile_same_path_upgrade_guard(
    app: &AppUseCase,
    root: &Path,
    guard_dir: &Path,
    guard_path: &Path,
) -> AppResult<bool> {
    let manifest = read_same_path_upgrade_guard(guard_path).await?;
    let validated = match validate_same_path_upgrade_guard(root, guard_dir, guard_path, manifest) {
        Ok(validated) => validated,
        Err(reason) => {
            tracing::warn!(
                guard = %guard_path.display(),
                reason = %reason,
                "leaving untrusted same-path upgrade guard in place"
            );
            return Ok(false);
        }
    };
    if same_path_upgrade_guard_is_recent(validated.updated_at) {
        tracing::debug!(
            guard = %guard_path.display(),
            updated_at = %validated.updated_at,
            "skipping recent same-path upgrade guard"
        );
        return Ok(false);
    }

    match validated.manifest.phase.as_str() {
        UPGRADE_GUARD_PHASE_PLANNED => {
            if !same_path_guard_entry_exists(&validated.backup_path, "backup").await? {
                remove_same_path_upgrade_guard_file(guard_path).await;
                return Ok(true);
            }
            if old_media_row_active(app, &validated.manifest).await? {
                return restore_same_path_guard_before_db_swap(
                    app,
                    &validated.manifest,
                    guard_path,
                    &validated.final_path,
                    &validated.backup_path,
                )
                .await;
            }
            tracing::warn!(
                guard = %guard_path.display(),
                old_file_id = %validated.manifest.old_file_id,
                "same-path upgrade guard is planned with backup present but old row is inactive; leaving in place"
            );
            Ok(false)
        }
        UPGRADE_GUARD_PHASE_OLD_MOVED => {
            if old_media_row_active(app, &validated.manifest).await? {
                restore_same_path_guard_before_db_swap(
                    app,
                    &validated.manifest,
                    guard_path,
                    &validated.final_path,
                    &validated.backup_path,
                )
                .await
            } else {
                tracing::warn!(
                    guard = %guard_path.display(),
                    old_file_id = %validated.manifest.old_file_id,
                    "same-path upgrade guard is old_moved but old row is inactive; leaving in place"
                );
                Ok(false)
            }
        }
        UPGRADE_GUARD_PHASE_REPLACEMENT_MOVED => {
            if old_media_row_active(app, &validated.manifest).await? {
                restore_same_path_guard_before_db_swap(
                    app,
                    &validated.manifest,
                    guard_path,
                    &validated.final_path,
                    &validated.backup_path,
                )
                .await
            } else {
                dispose_same_path_guard_after_confirmed_db_swap(
                    app,
                    &validated.manifest,
                    guard_path,
                    &validated.backup_path,
                )
                .await
            }
        }
        UPGRADE_GUARD_PHASE_DB_SWAPPED => {
            dispose_same_path_guard_after_confirmed_db_swap(
                app,
                &validated.manifest,
                guard_path,
                &validated.backup_path,
            )
            .await
        }
        UPGRADE_GUARD_PHASE_DISPOSED => {
            remove_same_path_upgrade_guard_file(guard_path).await;
            Ok(true)
        }
        other => {
            tracing::warn!(
                guard = %guard_path.display(),
                phase = %other,
                "leaving same-path upgrade guard with unknown phase in place"
            );
            Ok(false)
        }
    }
}

/// What recovery does with the replacement a guard names. The path a download's
/// own file came from is read from the replacement's catalog row, never from
/// the guard, which lies in the library folder. Without it the file stays.
async fn guarded_replacement_undo(
    app: &AppUseCase,
    manifest: &SamePathUpgradeGuardManifest,
) -> AppResult<PlacedFileUndo> {
    match manifest.replacement_origin {
        UpgradeReplacementOrigin::SourceKept => Ok(PlacedFileUndo::Remove),
        UpgradeReplacementOrigin::SourceItself => Ok(app
            .services
            .library
            .media_files
            .get_media_file_by_id(&manifest.replacement_file_id)
            .await?
            .and_then(|file| file.original_file_path)
            .map_or(PlacedFileUndo::Leave, |source| {
                PlacedFileUndo::PutBack(stored_path_to_path_buf(&source))
            })),
    }
}

async fn restore_same_path_guard_before_db_swap(
    app: &AppUseCase,
    manifest: &SamePathUpgradeGuardManifest,
    guard_path: &Path,
    final_path: &Path,
    backup_path: &Path,
) -> AppResult<bool> {
    if !same_path_guard_entry_exists(backup_path, "backup").await? {
        tracing::warn!(
            guard = %guard_path.display(),
            backup = %backup_path.display(),
            "same-path upgrade guard cannot restore because backup is missing"
        );
        return Ok(false);
    }

    let undo = guarded_replacement_undo(app, manifest).await?;
    restore_same_path_backup(final_path, backup_path, &undo).await?;

    let staged_replacement_path = stored_path_to_path_buf(&manifest.staged_replacement_path);
    undo.undo(&staged_replacement_path).await;

    if let Err(error) = app
        .delete_media_file_record_with_dependents(&manifest.replacement_file_id)
        .await
    {
        tracing::warn!(
            error = %error,
            file_id = %manifest.replacement_file_id,
            "same-path upgrade guard restored old file but replacement DB row cleanup failed"
        );
    }
    remove_same_path_upgrade_guard_file(guard_path).await;
    Ok(true)
}

async fn dispose_same_path_guard_after_confirmed_db_swap(
    app: &AppUseCase,
    manifest: &SamePathUpgradeGuardManifest,
    guard_path: &Path,
    backup_path: &Path,
) -> AppResult<bool> {
    let old_row_active = app
        .services
        .library
        .media_files
        .get_media_file_by_id(&manifest.old_file_id)
        .await?
        .is_some();
    if old_row_active {
        tracing::warn!(
            guard = %guard_path.display(),
            old_file_id = %manifest.old_file_id,
            "same-path upgrade guard says DB swapped but old row is still active; leaving in place"
        );
        return Ok(false);
    }

    let replacement = match app
        .services
        .library
        .media_files
        .get_media_file_by_id(&manifest.replacement_file_id)
        .await?
    {
        Some(replacement) => replacement,
        None => {
            tracing::warn!(
                guard = %guard_path.display(),
                replacement_file_id = %manifest.replacement_file_id,
                "same-path upgrade guard cannot dispose backup because replacement row is missing"
            );
            return Ok(false);
        }
    };
    if replacement.file_path != manifest.replacement_path
        || Disk::process()
            .follow(stored_path_to_path_buf(&replacement.file_path))
            .await
            .exists()
            != Some(true)
        || replacement.title_id != manifest.title_id
    {
        tracing::warn!(
            guard = %guard_path.display(),
            replacement_file_id = %manifest.replacement_file_id,
            "same-path upgrade guard replacement validation failed; leaving backup in place"
        );
        return Ok(false);
    }
    if !same_path_guard_entry_exists(backup_path, "backup").await? {
        remove_same_path_upgrade_guard_file(guard_path).await;
        return Ok(true);
    }

    let manifest_media_root = stored_path_to_path_buf(&manifest.media_root);
    let recycle_config = app
        .recycle_bin_config_for_media_root_path(Some(&manifest_media_root))
        .await;
    if recycle_config.enabled {
        let recycle_metadata = recycle_bin::ReplacedMediaRecycleMetadata {
            original_path: &manifest.final_path,
            original_file_id: &manifest.old_file_id,
            size_bytes: manifest.old_size_bytes,
            title_id: &manifest.title_id,
            media_root: Some(&manifest.media_root),
            // The same-path guard manifest does not record the old row, which
            // is already gone by the time the guard disposes of the backup,
            // nor the episodes it covered.
            media_row: None,
            episode_ids: Vec::new(),
        };
        let recycle_result = recycle_bin::recycle_replaced_media_file(
            &recycle_config,
            backup_path,
            recycle_metadata,
            true,
            app.resolve_verification_depth().await,
        )
        .await?;
        let replacement_path = stored_path_to_path_buf(&manifest.replacement_path);
        recycle_bin::commit_recycle_entry(
            &recycle_result,
            &manifest.replacement_file_id,
            &replacement_path,
        )
        .await?;
    } else {
        recycle_bin::ensure_source_within_roots(&recycle_config, backup_path)?;
        remove_old_file_after_verified_upgrade(backup_path).await?;
    }
    update_same_path_upgrade_guard_phase(guard_path, UPGRADE_GUARD_PHASE_DISPOSED).await?;
    remove_same_path_upgrade_guard_file(guard_path).await;
    Ok(true)
}

fn ensure_old_file_disposition_ready(
    recycle_config: &RecycleBinConfig,
    old_path: &Path,
) -> AppResult<()> {
    if recycle_config.source_roots.is_empty() {
        return Err(AppError::validation_refused(crate::ImportReason::MediaRootRequired, "refusing to upgrade because no configured media roots are available for old-file cleanup"
                .to_string()));
    }
    if recycle_config.enabled && !recycle_config.cleanup_enabled {
        return Err(AppError::validation_refused(
            crate::ImportReason::UpgradeRecycleBinPathUnsafe,
            format!(
                "refusing to upgrade because the recycle bin path is unsafe: {}",
                recycle_config
                    .validation_error
                    .as_deref()
                    .unwrap_or("invalid recycle bin configuration")
            ),
        ));
    }
    recycle_bin::ensure_source_within_roots(recycle_config, old_path)?;
    Ok(())
}

fn upgrade_scoring_log(
    old_score: i32,
    final_score: i32,
    post_download_scoring_log: Option<String>,
    rescore_changes: &[String],
) -> String {
    if let Some(log) = post_download_scoring_log {
        let post_download = scryer_codec::json::from_str::<serde_json::Value>(&log)
            .unwrap_or_else(|_| serde_json::Value::String(log));
        return scryer_codec::json::to_string(&serde_json::json!({
            "kind": "post_download_upgrade_score",
            "old_score": old_score,
            "new_score": final_score,
            "delta": final_score - old_score,
            "post_download": post_download,
        }))
        .unwrap_or_else(|_| {
            format!(
                "upgrade {} -> {} (delta {})",
                old_score,
                final_score,
                final_score - old_score
            )
        });
    }

    format!(
        "upgrade {} -> {} (delta {}){}",
        old_score,
        final_score,
        final_score - old_score,
        if rescore_changes.is_empty() {
            String::new()
        } else {
            format!("; rescore: {}", rescore_changes.join(", "))
        }
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "preparing a replacement needs import, metadata, scoring, and episode-link context"
)]
async fn prepare_replacement_before_old_removal(
    app: &AppUseCase,
    import_id: &str,
    title: &Title,
    existing_file: &TitleMediaFile,
    source_path: &Path,
    import_path: &Path,
    final_path_string: String,
    same_final_path: bool,
    prepared: &crate::post_download_gate::PreparedImportCandidate,
    stored_quality_label: Option<&str>,
    final_score: i32,
    target_episode_ids: &[String],
    superseded_file_ids: &[String],
    replacement_media_root: Option<&str>,
    scoring_log: &str,
    source_path_string: &str,
    import_mode: ImportMode,
    announced_size_bytes: Option<i64>,
    completed: Option<&scryer_domain::CompletedDownload>,
) -> AppResult<PreparedUpgradeReplacement> {
    let import_path_string = path_to_stored_string(import_path);
    // The replacement is transferred exactly like a first import: through the
    // record-progress importer, so the copy reports `import_transfer_*` on the
    // import record (the row shows "Copying x / y" instead of nothing — every
    // upgrade used the raw importer and never wrote progress) and the
    // library's resolved file permissions are applied instead of the
    // importer defaults.
    let destination_ownership = crate::import_workflow::ImportDestinationOwnership::upgrade(
        target_episode_ids,
        existing_file,
    );
    let file_result = crate::import_workflow::import_file_with_record_progress(
        app,
        import_id,
        &title.library_id,
        &title.facet,
        &destination_ownership,
        source_path,
        import_path,
        import_mode,
        Some(&prepared.source_snapshot),
        completed,
    )
    .await
    .map_err(|err| {
        let message = format!("upgrade import failed before old file removal: {err}");
        // A title folder still a link keeps its reason, so the import waits
        // for a scan to convert it instead of retrying.
        // A destination folder that moved under the import keeps its reason,
        // so the hold names it.
        let kept = err.reason().filter(|reason| {
            *reason == crate::disk::reason::DISK_LINK_NOT_FOLLOWED
                || crate::ImportReason::parse(reason)
                    == Some(crate::ImportReason::DestinationParentChanged)
        });
        match kept {
            Some(reason) => AppError::RepositoryFailed { message, reason },
            None => AppError::Repository(message),
        }
    })?;

    let media_file_input = InsertMediaFileInput {
        title_id: title.id.clone(),
        file_path: import_path_string.clone(),
        size_bytes: file_result.size_bytes as i64,
        announced_size_bytes: crate::canonical_scoring::persisted_announced_size_bytes(
            file_result.size_bytes as i64,
            announced_size_bytes,
        ),
        quality_label: stored_quality_label
            .map(str::to_string)
            .or_else(|| prepared.parsed.quality.clone()),
        scene_name: Some(prepared.parsed.raw_title.clone()),
        release_group: prepared.parsed.release_group.clone(),
        source_type: crate::release_parser::parsed_release_source_type(&prepared.parsed),
        resolution: stored_quality_label
            .map(str::to_string)
            .or_else(|| prepared.parsed.quality.clone()),
        video_codec_parsed: prepared.parsed.video_codec,
        audio_codec_parsed: prepared.parsed.audio.as_ref().map(ToString::to_string),
        audio_channels_parsed: prepared.parsed.audio_channels.clone(),
        original_file_path: Some(source_path_string.to_string()),
        acquisition_score: Some(final_score),
        scoring_log: Some(scoring_log.to_string()),
        release_listing_json: prepared.release_listing_json.clone(),
        // The replacement is kept for the profile of the file it replaces.
        profile_slot: existing_file.profile_slot.clone(),
        // Only the operator promotes a file. The new file is additional
        // until it replaces the existing one: the swap hands it that file's
        // role in the same transaction, and a file placed beside the
        // existing one stays additional.
        role: crate::MediaFileRole::Additional,
        // What a transcode was made from goes on the row as it is written,
        // before the row takes a role or replaces a file, so no read of it
        // judges an encode as a download.
        produced_from: prepared.produced_from.clone(),
        ..Default::default()
    };
    let persistence = match file_result
        .insert_or_reuse_media_file(app, &media_file_input)
        .await
    {
        Ok(persistence) => persistence,
        Err(err) => {
            if matches!(
                file_result.destination_disposition,
                scryer_domain::ImportDestinationDisposition::Created
            ) {
                file_result.undo().undo(import_path).await;
            }
            return Err(AppError::Repository(format!(
                "failed to insert replacement media file before old file removal: {err}"
            )));
        }
    };
    let new_file_id = persistence.media_file_id;
    let reused_existing = persistence.reused_existing;
    let destination_created = persistence.destination_created;
    crate::post_download_gate::persist_media_analysis_result(
        &app.services.library.media_files,
        &new_file_id,
        prepared.accepted.as_ref(),
    )
    .await?;

    if let Err(reason) = validate_replacement_media_file(
        app,
        &new_file_id,
        &import_path_string,
        &title.id,
        replacement_media_root,
    )
    .await
    {
        rollback_new_replacement(
            app,
            &new_file_id,
            import_path,
            reused_existing,
            destination_created,
            file_result.undo(),
        )
        .await;
        return Err(AppError::Repository(format!(
            "replacement validation failed before old file removal: {reason}"
        )));
    }

    Ok(PreparedUpgradeReplacement {
        new_file_id,
        reused_existing,
        destination_created,
        undo: file_result.undo().clone(),
        new_size_bytes: file_result.size_bytes as i64,
        import_path: import_path.to_path_buf(),
        placement: file_result.file_placement(final_path_string.clone()),
        final_path_string,
        same_final_path,
        source_cleanup: file_result.source_cleanup.clone(),
        destination_permit: file_result.destination_permit(),
        replaced_episode_ids: replaced_episode_ids(target_episode_ids, existing_file),
        superseded_file_ids: superseded_file_ids.to_vec(),
    })
}

/// A verified file placed next to the file it was made from.
pub(crate) struct PlacedBesideOriginal {
    pub new_file_id: String,
}

/// Place a verified file next to `original` as another file of the title,
/// through the same import, ownership and validation steps as an upgrade's
/// replacement, and leave `original`, its row and its episode links as they
/// are. Nothing is recycled or deleted, so a failure leaves only the
/// original. `dest_path` must differ from the original's path.
#[expect(
    clippy::too_many_arguments,
    reason = "placement carries the import's candidate and root context"
)]
pub(crate) async fn place_beside_original(
    app: &AppUseCase,
    import_id: &str,
    title: &Title,
    original: &TitleMediaFile,
    source_path: &Path,
    dest_path: &Path,
    prepared: &crate::post_download_gate::PreparedImportCandidate,
    target_episode_ids: &[String],
    media_root: Option<&str>,
    scoring_log: &str,
) -> AppResult<PlacedBesideOriginal> {
    if stored_path_to_path_buf(&original.file_path) == dest_path {
        return Err(AppError::Repository(format!(
            "refusing to place a file over the original it sits beside: {}",
            dest_path.display()
        )));
    }
    let score = original.acquisition_score.unwrap_or(0);
    let replacement = prepare_replacement_before_old_removal(
        app,
        import_id,
        title,
        original,
        source_path,
        dest_path,
        path_to_stored_string(dest_path),
        false,
        prepared,
        original.quality_label.as_deref(),
        score,
        target_episode_ids,
        // Placed beside the original: no file is superseded.
        &[],
        media_root,
        scoring_log,
        &path_to_stored_string(source_path),
        ImportMode::HardlinkOrCopy,
        None,
        None,
    )
    .await?;
    // The import linked every target episode when it claimed the
    // destination, in that one transaction, as it does for an upgrade.
    // The import's own announcement of a new library file: media servers
    // refresh and the title's file facts are re-read from it, exactly as
    // after an import. The file is placed either way.
    let dest_string = path_to_stored_string(dest_path);
    let event = new_title_domain_event(
        DomainEventActor::from(&crate::identity::scryer_caller()),
        title,
        DomainEventPayload::ImportCompleted(scryer_domain::ImportCompletedEventData {
            title: title_context_snapshot(title),
            media_updates: vec![created_media_update(dest_string.clone())],
            imported_count: 1,
            import_id: Some(import_id.to_string()),
            source_system: None,
            source_ref: None,
            source_title: original.scene_name.clone(),
            source_path: Some(path_to_stored_string(source_path)),
            dest_path: Some(dest_string.clone()),
            quality: prepared.parsed.quality.clone(),
            episode_ids: target_episode_ids.to_vec(),
            size_bytes: Some(replacement.new_size_bytes),
            upgrade: false,
            file_placements: vec![replacement.placement.clone()],
            profile_slot: original.profile_slot.clone(),
        }),
    );
    if let Err(error) = app.append_domain_event(event).await {
        tracing::warn!(error = %error, file_id = %replacement.new_file_id, "a file placed beside its original could not be announced");
    }
    Ok(PlacedBesideOriginal {
        new_file_id: replacement.new_file_id,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "finalizing an upgrade needs replacement and old-file root context"
)]
async fn finalize_prepared_upgrade(
    app: &AppUseCase,
    title: &Title,
    existing_file: &TitleMediaFile,
    replacement: &PreparedUpgradeReplacement,
    recycle_config: &RecycleBinConfig,
    old_path: &Path,
    replacement_media_root: Option<&str>,
    old_file_media_root: Option<&str>,
) -> AppResult<FinalizedUpgrade> {
    if replacement.same_final_path {
        finalize_same_path_upgrade(
            app,
            title,
            existing_file,
            replacement,
            recycle_config,
            old_path,
            replacement_media_root,
            old_file_media_root,
        )
        .await
    } else {
        finalize_distinct_path_upgrade(
            app,
            title,
            existing_file,
            replacement,
            recycle_config,
            old_path,
            replacement_media_root,
            old_file_media_root,
        )
        .await
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "distinct-path finalization needs replacement and old-file root context"
)]
async fn finalize_distinct_path_upgrade(
    app: &AppUseCase,
    title: &Title,
    existing_file: &TitleMediaFile,
    replacement: &PreparedUpgradeReplacement,
    recycle_config: &RecycleBinConfig,
    old_path: &Path,
    replacement_media_root: Option<&str>,
    old_file_media_root: Option<&str>,
) -> AppResult<FinalizedUpgrade> {
    // The user's depth, read once for this upgrade's recycle and rollback.
    let depth = app.resolve_verification_depth().await;
    let old_disposition = match prepare_old_file_disposition_for_upgrade(
        recycle_config,
        existing_file,
        old_path,
        &existing_file.file_path,
        title,
        old_file_media_root,
        &replacement.replaced_episode_ids,
        depth,
    )
    .await
    {
        Ok(disposition) => disposition,
        Err(error) => {
            rollback_new_replacement(
                app,
                &replacement.new_file_id,
                &replacement.import_path,
                replacement.reused_existing,
                replacement.destination_created,
                &replacement.undo,
            )
            .await;
            return Err(error);
        }
    };

    if let Err(error) = app
        .services
        .library
        .media_files
        .replace_media_file_for_upgrade(
            &existing_file.id,
            &replacement.new_file_id,
            &replacement.final_path_string,
            &replacement.superseded_file_ids,
        )
        .await
    {
        let rollback_result =
            rollback_old_file_disposition(&old_disposition, old_path, depth).await;
        rollback_new_replacement(
            app,
            &replacement.new_file_id,
            &replacement.import_path,
            replacement.reused_existing,
            replacement.destination_created,
            &replacement.undo,
        )
        .await;
        return match rollback_result {
            Ok(()) => Err(AppError::Repository(format!(
                "failed to replace media file record after old-file disposition; restored old file: {error}"
            ))),
            Err(rollback_error) => Err(AppError::Repository(format!(
                "failed to replace media file record after old-file disposition: {error}; failed to restore old file {}: {rollback_error}",
                old_path.display()
            ))),
        };
    }
    let validated = validate_replacement_media_file(
        app,
        &replacement.new_file_id,
        &replacement.final_path_string,
        &title.id,
        replacement_media_root,
    )
    .await
    .map_err(|reason| {
        AppError::Repository(format!(
            "replacement validation failed after old row removal; old-file disposition left guarded: {reason}"
        ))
    })?;
    validate_original_inactive_for_delete(
        app,
        &existing_file.id,
        &existing_file.file_path,
        &replacement.new_file_id,
    )
    .await
    .map_err(|reason| {
        AppError::Repository(format!(
            "old file deletion blocked after replacement validation: {reason}"
        ))
    })?;

    let replacement_physical_path = stored_path_to_path_buf(&replacement.final_path_string);
    let recycled = commit_old_file_disposition_after_db_success(
        old_disposition,
        &replacement.new_file_id,
        &replacement_physical_path,
    )
    .await?;
    Ok(FinalizedUpgrade {
        recycled,
        replacement: validated,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "old-file disposition needs the original, its episodes, and recycle context"
)]
async fn prepare_old_file_disposition_for_upgrade(
    recycle_config: &RecycleBinConfig,
    existing_file: &TitleMediaFile,
    old_file_source_path: &Path,
    manifest_original_path: &str,
    title: &Title,
    media_root: Option<&str>,
    replaced_episode_ids: &[String],
    depth: VerificationDepth,
) -> AppResult<OldFileDisposition> {
    if recycle_config.enabled {
        let metadata = recycle_bin::ReplacedMediaRecycleMetadata {
            original_path: manifest_original_path,
            original_file_id: &existing_file.id,
            size_bytes: existing_file.size_bytes as u64,
            title_id: &title.id,
            media_root,
            media_row: Some(recycle_bin::RecycledMediaRowSnapshot::from_media_file(
                existing_file,
            )),
            episode_ids: replaced_episode_ids.to_vec(),
        };
        // The bin takes a library link as a link, so a rollback puts the
        // identical link back.
        return recycle_bin::recycle_replaced_media_file(
            recycle_config,
            old_file_source_path,
            metadata,
            false,
            depth,
        )
        .await
        .map(|result| {
            result
                .map(OldFileDisposition::PendingRecycle)
                .unwrap_or(OldFileDisposition::Noop)
        });
    }

    recycle_bin::ensure_source_within_roots(recycle_config, old_file_source_path)?;
    let kind = match current_upgrade_entry_kind(old_file_source_path).await {
        Ok(Some(kind)) => kind,
        Ok(None) => return Ok(OldFileDisposition::Noop),
        Err(error) => {
            return Err(AppError::Repository(format!(
                "failed to stat old file {} before upgrade disposition: {}",
                old_file_source_path.display(),
                error
            )));
        }
    };
    if kind == EntryKind::Symlink {
        return set_old_link_aside(old_file_source_path)
            .await
            .map(OldFileDisposition::LinkSetAside);
    }
    if kind != EntryKind::File {
        return Err(AppError::validation_refused(
            crate::ImportReason::RegularFileRequired,
            format!(
                "refusing to dispose old upgrade file {} because it is not a regular file",
                old_file_source_path.display()
            ),
        ));
    }

    let backup_path = sibling_guard_path(old_file_source_path, UPGRADE_OLD_PREFIX);
    Disk::process()
        .move_replacing(old_file_source_path, &backup_path)
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to move old file into upgrade guard before DB swap: {} -> {}: {}",
                old_file_source_path.display(),
                backup_path.display(),
                error
            ))
        })?;
    Ok(OldFileDisposition::Backup(backup_path))
}

async fn commit_old_file_disposition_after_db_success(
    disposition: OldFileDisposition,
    replacement_file_id: &str,
    replacement_path: &Path,
) -> AppResult<bool> {
    match disposition {
        OldFileDisposition::Noop => Ok(false),
        OldFileDisposition::PendingRecycle(result) => {
            recycle_bin::commit_recycle_entry(&Some(result), replacement_file_id, replacement_path)
                .await?;
            Ok(true)
        }
        OldFileDisposition::Backup(backup_path) => {
            remove_old_file_after_verified_upgrade(&backup_path).await?;
            Ok(false)
        }
        OldFileDisposition::LinkSetAside(aside) => {
            remove_set_aside_link(&aside).await?;
            Ok(false)
        }
    }
}

/// Move the symbolic link at `path` to an upgrade guard name beside it. The
/// rename moves the link itself and never follows it. What landed at the
/// guard name is read once: if another writer replaced the link with
/// something else in between, that is put back and the upgrade refused.
async fn set_old_link_aside(path: &Path) -> AppResult<PathBuf> {
    let aside = sibling_guard_path(path, UPGRADE_OLD_PREFIX);
    Disk::process()
        .move_replacing(path, &aside)
        .await
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to set old library link aside before upgrade: {} -> {}: {}",
                path.display(),
                aside.display(),
                error
            ))
        })?;
    if set_aside_entry_is_link(&aside).await? {
        return Ok(aside);
    }
    let restored = restore_link_to_absent_path(path, &aside).await;
    Err(AppError::Repository(format!(
        "old library file {} stopped being a symlink while it was set aside for an upgrade{}",
        path.display(),
        match restored {
            Ok(()) => String::new(),
            Err(error) => format!("; it is kept at {}: {error}", aside.display()),
        }
    )))
}

async fn set_aside_entry_is_link(aside: &Path) -> AppResult<bool> {
    match current_upgrade_entry_kind(aside).await {
        Ok(kind) => Ok(kind == Some(EntryKind::Symlink)),
        Err(error) => Err(AppError::Repository(format!(
            "failed to stat set-aside library link {}: {}",
            aside.display(),
            error
        ))),
    }
}

/// Remove a link [`set_old_link_aside`] moved, and only a link: anything
/// else found at the name is left where it is.
async fn remove_set_aside_link(aside: &Path) -> AppResult<()> {
    match current_upgrade_entry_kind(aside).await {
        Ok(Some(EntryKind::Symlink)) => {}
        Ok(None) => return Ok(()),
        Ok(Some(_)) => {
            return Err(AppError::validation_refused(
                crate::ImportReason::RegularFileRequired,
                format!(
                    "refusing to remove set-aside library link {} because it is no longer a symlink",
                    aside.display()
                ),
            ));
        }
        Err(error) => {
            return Err(AppError::Repository(format!(
                "failed to stat set-aside library link {}: {}",
                aside.display(),
                error
            )));
        }
    }
    remove_old_file_after_verified_upgrade(aside).await
}

/// Put a set-aside link back at `final_path`, which must be free.
async fn restore_link_to_absent_path(final_path: &Path, aside: &Path) -> AppResult<()> {
    match current_upgrade_entry_kind(final_path).await {
        Ok(None) => {}
        Ok(Some(_)) => {
            return Err(AppError::validation_refused(
                crate::ImportReason::DestinationOccupied,
                format!(
                    "refusing to restore old library link {} because destination is occupied: {}",
                    aside.display(),
                    final_path.display()
                ),
            ));
        }
        Err(error) => {
            return Err(AppError::Repository(format!(
                "failed to stat old library link restore destination {}: {}",
                final_path.display(),
                error
            )));
        }
    }
    Disk::process()
        .move_replacing(aside, final_path)
        .await
        .map(drop)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to restore old library link: {} -> {}: {}",
                aside.display(),
                final_path.display(),
                error
            ))
        })
}

/// Remove a superseded library file that is a symbolic link: the link only,
/// never what it names. For a caller whose recycle bin is off, which refuses
/// to delete a link inside the media roots itself.
pub(crate) async fn remove_superseded_library_link(path: &Path) -> AppResult<()> {
    let aside = set_old_link_aside(path).await?;
    remove_set_aside_link(&aside).await
}

async fn rollback_old_file_disposition(
    disposition: &OldFileDisposition,
    original_path: &Path,
    depth: VerificationDepth,
) -> AppResult<()> {
    match disposition {
        OldFileDisposition::Noop => Ok(()),
        OldFileDisposition::PendingRecycle(result) => {
            recycle_bin::restore_recycled_file_exact(&result.recycled_path, original_path, depth)
                .await?;
            if let Err(error) =
                crate::fs_safety::remove_dir_all_safely_if_exists(&result.entry_dir).await
            {
                tracing::warn!(
                    error = %error,
                    entry_dir = %result.entry_dir.display(),
                    "old file restored but pending recycle entry directory could not be removed"
                );
            }
            Ok(())
        }
        OldFileDisposition::Backup(backup_path) => {
            restore_backup_to_absent_path(original_path, backup_path).await
        }
        OldFileDisposition::LinkSetAside(aside) => {
            restore_link_to_absent_path(original_path, aside).await
        }
    }
}

fn resolve_same_path_upgrade_guard_root(
    recycle_config: &RecycleBinConfig,
    media_root: Option<&str>,
    old_path: &Path,
) -> AppResult<PathBuf> {
    if let Some(media_root) = media_root.map(str::trim).filter(|root| !root.is_empty()) {
        let root = stored_path_to_path_buf(media_root);
        if recycle_bin::restore_destination_is_under_configured_root(old_path, &root) {
            return Ok(root);
        }
        return Err(AppError::validation_refused(
            crate::ImportReason::PathOutsideLibraryRoot,
            format!(
                "refusing same-path upgrade guard because old file {} is outside media root {}",
                old_path.display(),
                root.display()
            ),
        ));
    }

    recycle_config
        .source_roots
        .iter()
        .find(|root| recycle_bin::restore_destination_is_under_configured_root(old_path, root))
        .cloned()
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::ImportReason::MediaRootRequired,
                format!(
                    "refusing same-path upgrade guard because no configured media root contains {}",
                    old_path.display()
                ),
            )
        })
}

#[expect(
    clippy::too_many_arguments,
    reason = "same-path finalization needs replacement and old-file root context"
)]
async fn finalize_same_path_upgrade(
    app: &AppUseCase,
    title: &Title,
    existing_file: &TitleMediaFile,
    replacement: &PreparedUpgradeReplacement,
    recycle_config: &RecycleBinConfig,
    old_path: &Path,
    replacement_media_root: Option<&str>,
    old_file_media_root: Option<&str>,
) -> AppResult<FinalizedUpgrade> {
    let _guard = app
        .runtime
        .imports
        .same_path_upgrade_guard_lock
        .lock()
        .await;
    let guard_root =
        resolve_same_path_upgrade_guard_root(recycle_config, old_file_media_root, old_path)?;
    let backup_path = sibling_guard_path(old_path, UPGRADE_OLD_PREFIX);
    let guard_path = same_path_upgrade_guard_path(&guard_root, &backup_path);
    let guard = SamePathUpgradeGuardManifest::new(
        title,
        existing_file,
        replacement,
        old_path,
        &backup_path,
        &guard_root,
    );
    write_same_path_upgrade_guard(&guard_path, &guard).await?;

    if let Err(error) = Disk::process().move_replacing(old_path, &backup_path).await {
        remove_same_path_upgrade_guard_file(&guard_path).await;
        rollback_new_replacement(
            app,
            &replacement.new_file_id,
            &replacement.import_path,
            replacement.reused_existing,
            replacement.destination_created,
            &replacement.undo,
        )
        .await;
        return Err(AppError::Repository(format!(
            "failed to move old file aside before same-path upgrade: {} -> {}: {}",
            old_path.display(),
            backup_path.display(),
            error
        )));
    }
    update_same_path_upgrade_guard_phase(&guard_path, UPGRADE_GUARD_PHASE_OLD_MOVED).await?;

    if let Err(error) = Disk::process()
        .move_replacing(&replacement.import_path, old_path)
        .await
    {
        if let Err(restore_error) =
            restore_same_path_backup(old_path, &backup_path, &replacement.undo).await
        {
            tracing::error!(
                error = %restore_error,
                backup = %backup_path.display(),
                final_path = %old_path.display(),
                "failed to restore old file after same-path replacement move failure; the original is preserved at the backup path"
            );
            rollback_new_replacement(
                app,
                &replacement.new_file_id,
                &replacement.import_path,
                replacement.reused_existing,
                replacement.destination_created,
                &replacement.undo,
            )
            .await;
            return Err(AppError::Repository(format!(
                "failed to move verified replacement into final path: {} -> {}: {}; failed to restore old file from backup {} to {}: {restore_error}",
                replacement.import_path.display(),
                old_path.display(),
                error,
                backup_path.display(),
                old_path.display()
            )));
        }
        remove_same_path_upgrade_guard_file(&guard_path).await;
        rollback_new_replacement(
            app,
            &replacement.new_file_id,
            &replacement.import_path,
            replacement.reused_existing,
            replacement.destination_created,
            &replacement.undo,
        )
        .await;
        return Err(AppError::Repository(format!(
            "failed to move verified replacement into final path: {} -> {}: {}",
            replacement.import_path.display(),
            old_path.display(),
            error
        )));
    }
    update_same_path_upgrade_guard_phase(&guard_path, UPGRADE_GUARD_PHASE_REPLACEMENT_MOVED)
        .await?;

    if let Err(error) = app
        .services
        .library
        .media_files
        .replace_media_file_for_upgrade(
            &existing_file.id,
            &replacement.new_file_id,
            &replacement.final_path_string,
            &replacement.superseded_file_ids,
        )
        .await
    {
        if let Err(restore_error) =
            restore_same_path_backup(old_path, &backup_path, &replacement.undo).await
        {
            tracing::error!(
                error = %restore_error,
                backup = %backup_path.display(),
                final_path = %old_path.display(),
                "failed to restore old file after same-path DB swap failure; the original is preserved at the backup path"
            );
            rollback_new_replacement(
                app,
                &replacement.new_file_id,
                &replacement.import_path,
                replacement.reused_existing,
                replacement.destination_created,
                &replacement.undo,
            )
            .await;
            return Err(AppError::Repository(format!(
                "failed to replace same-path media file record after guarded swap: {error}; failed to restore old file from backup {} to {}: {restore_error}",
                backup_path.display(),
                old_path.display()
            )));
        }
        remove_same_path_upgrade_guard_file(&guard_path).await;
        rollback_new_replacement(
            app,
            &replacement.new_file_id,
            &replacement.import_path,
            replacement.reused_existing,
            replacement.destination_created,
            &replacement.undo,
        )
        .await;
        return Err(AppError::Repository(format!(
            "failed to replace same-path media file record after guarded swap: {error}"
        )));
    }
    update_same_path_upgrade_guard_phase(&guard_path, UPGRADE_GUARD_PHASE_DB_SWAPPED).await?;

    let validated = match validate_replacement_media_file(
        app,
        &replacement.new_file_id,
        &replacement.final_path_string,
        &title.id,
        replacement_media_root,
    )
    .await
    {
        Ok(validated) => validated,
        Err(reason) => {
            return Err(AppError::Repository(format!(
                "replacement validation failed after same-path swap; old file kept at {}: {reason}",
                backup_path.display()
            )));
        }
    };
    validate_original_inactive_for_delete(
        app,
        &existing_file.id,
        &existing_file.file_path,
        &replacement.new_file_id,
    )
    .await
    .map_err(|reason| {
        AppError::Repository(format!(
            "same-path old file deletion blocked after replacement validation; old file kept at {}: {reason}",
            backup_path.display()
        ))
    })?;

    let replacement_physical_path = stored_path_to_path_buf(&replacement.final_path_string);
    let recycled = dispose_old_file_after_verified_upgrade(
        recycle_config,
        existing_file,
        &backup_path,
        &existing_file.file_path,
        title,
        old_file_media_root,
        &replacement.new_file_id,
        &replacement_physical_path,
        &replacement.replaced_episode_ids,
        app.resolve_verification_depth().await,
    )
    .await?;
    update_same_path_upgrade_guard_phase(&guard_path, UPGRADE_GUARD_PHASE_DISPOSED).await?;
    remove_same_path_upgrade_guard_file(&guard_path).await;
    Ok(FinalizedUpgrade {
        recycled,
        replacement: validated,
    })
}

#[expect(
    clippy::too_many_arguments,
    reason = "old-file disposition needs original, replacement, and recycle context"
)]
async fn dispose_old_file_after_verified_upgrade(
    recycle_config: &RecycleBinConfig,
    existing_file: &TitleMediaFile,
    old_file_source_path: &Path,
    manifest_original_path: &str,
    title: &Title,
    media_root: Option<&str>,
    replacement_file_id: &str,
    replacement_path: &Path,
    replaced_episode_ids: &[String],
    depth: VerificationDepth,
) -> AppResult<bool> {
    if !recycle_config.enabled {
        recycle_bin::ensure_source_within_roots(recycle_config, old_file_source_path)?;
        remove_old_file_after_verified_upgrade(old_file_source_path).await?;
        return Ok(false);
    }

    let metadata = recycle_bin::ReplacedMediaRecycleMetadata {
        original_path: manifest_original_path,
        original_file_id: &existing_file.id,
        size_bytes: existing_file.size_bytes as u64,
        title_id: &title.id,
        media_root,
        media_row: Some(recycle_bin::RecycledMediaRowSnapshot::from_media_file(
            existing_file,
        )),
        episode_ids: replaced_episode_ids.to_vec(),
    };
    let recycle_result = recycle_bin::recycle_replaced_media_file(
        recycle_config,
        old_file_source_path,
        metadata,
        true,
        depth,
    )
    .await?;

    if recycle_result.is_none() {
        return Ok(false);
    }

    if let Err(error) =
        recycle_bin::commit_recycle_entry(&recycle_result, replacement_file_id, replacement_path)
            .await
    {
        tracing::warn!(
            error = %error,
            file_id = %replacement_file_id,
            "replacement imported but recycle entry could not be committed; it will not auto-purge"
        );
        return Ok(false);
    }

    Ok(true)
}

/// Why an upgrade's replacement, or the original it replaces, failed the
/// checks made before the original is disposed of. Each cause is its own
/// variant; the sentence is derived from it where the error is reported.
#[derive(Debug, thiserror::Error)]
pub(crate) enum UpgradeValidationFailure {
    /// The catalog could not be read.
    #[error("{0}")]
    Lookup(AppError),
    /// The replacement's catalog row is gone.
    #[error("replacement media file row is missing")]
    ReplacementRowMissing,
    /// The replacement's row names another path than the one placed.
    #[error("replacement media file path mismatch: expected={expected} db={stored}")]
    ReplacementPathMismatch { expected: String, stored: String },
    /// Nothing is known to be at the replacement's path.
    #[error("replacement media file does not exist on disk: {path}")]
    ReplacementNotOnDisk { path: String },
    /// The replacement's row belongs to another title.
    #[error("replacement title mismatch: expected={expected} db={stored}")]
    ReplacementTitleMismatch { expected: String, stored: String },
    /// The replacement lies outside the media root.
    #[error("replacement path is outside media root: replacement={path} root={root}")]
    ReplacementOutsideRoot { path: String, root: String },
    /// The original's catalog row still exists.
    #[error("original media file row is still active")]
    OriginalRowStillActive,
    /// Another row than the replacement holds the original's path.
    #[error("original path is active for a different media file: {holder_id}")]
    OriginalPathHeldByOther { holder_id: String },
}

pub(crate) async fn validate_replacement_media_file(
    app: &AppUseCase,
    replacement_file_id: &str,
    replacement_path: &str,
    title_id: &str,
    media_root: Option<&str>,
) -> Result<TitleMediaFile, UpgradeValidationFailure> {
    let replacement = app
        .services
        .library
        .media_files
        .get_media_file_by_id(replacement_file_id)
        .await
        .map_err(UpgradeValidationFailure::Lookup)?
        .ok_or(UpgradeValidationFailure::ReplacementRowMissing)?;

    if replacement.file_path != replacement_path {
        return Err(UpgradeValidationFailure::ReplacementPathMismatch {
            expected: replacement_path.to_string(),
            stored: replacement.file_path,
        });
    }
    let replacement_path_buf = stored_path_to_path_buf(&replacement.file_path);
    if Disk::process().follow(&replacement_path_buf).await.exists() != Some(true) {
        return Err(UpgradeValidationFailure::ReplacementNotOnDisk {
            path: replacement.file_path,
        });
    }
    if replacement.title_id != title_id {
        return Err(UpgradeValidationFailure::ReplacementTitleMismatch {
            expected: title_id.to_string(),
            stored: replacement.title_id,
        });
    }
    if let Some(media_root) = media_root.map(str::trim).filter(|root| !root.is_empty())
        && !recycle_bin::path_is_under_configured_root(
            &replacement_path_buf,
            &stored_path_to_path_buf(media_root),
        )
    {
        return Err(UpgradeValidationFailure::ReplacementOutsideRoot {
            path: replacement.file_path,
            root: media_root.to_string(),
        });
    }

    Ok(replacement)
}

pub(crate) async fn validate_original_inactive_for_delete(
    app: &AppUseCase,
    original_file_id: &str,
    original_path: &str,
    replacement_file_id: &str,
) -> Result<(), UpgradeValidationFailure> {
    if app
        .services
        .library
        .media_files
        .get_media_file_by_id(original_file_id)
        .await
        .map_err(UpgradeValidationFailure::Lookup)?
        .is_some()
    {
        return Err(UpgradeValidationFailure::OriginalRowStillActive);
    }

    if let Some(active_at_original_path) = app
        .services
        .library
        .media_files
        .get_media_file_by_path(original_path)
        .await
        .map_err(UpgradeValidationFailure::Lookup)?
        && active_at_original_path.id != replacement_file_id
    {
        return Err(UpgradeValidationFailure::OriginalPathHeldByOther {
            holder_id: active_at_original_path.id,
        });
    }

    Ok(())
}

async fn rollback_new_replacement(
    app: &AppUseCase,
    new_file_id: &str,
    path: &Path,
    reused_existing: bool,
    destination_created: bool,
    undo: &PlacedFileUndo,
) {
    if !reused_existing {
        let _ = app
            .delete_media_file_record_with_dependents(new_file_id)
            .await;
    }
    if !reused_existing && destination_created {
        undo.undo(path).await;
    }
}

fn sibling_guard_path(path: &Path, kind: &str) -> PathBuf {
    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let file_name = path
        .file_name()
        .unwrap_or_else(|| std::ffi::OsStr::new("media"));
    let prefix = format!("{kind}{}-", scryer_domain::Id::new().0);
    // The id keeps the name unique; the file name only says what it guards,
    // so it is shortened to keep the whole name, and the guard file named
    // after it, within the filesystem limit.
    let file_name = crate::library::rename::truncate_utf8_bytes(
        &file_name.to_string_lossy(),
        crate::location::verify::FILE_NAME_MAX_BYTES
            .saturating_sub(prefix.len() + SAME_PATH_UPGRADE_GUARD_SUFFIX.len()),
    );
    parent.join(format!("{prefix}{file_name}"))
}

/// Puts the old file set aside at `backup_path` back at `final_path`. A
/// replacement already moved there is taken off the name first and undone as
/// `undo` says.
async fn restore_same_path_backup(
    final_path: &Path,
    backup_path: &Path,
    undo: &PlacedFileUndo,
) -> AppResult<()> {
    let disk = Disk::process();
    if !same_path_guard_entry_exists(backup_path, "backup").await? {
        return Err(AppError::Repository(format!(
            "failed to restore old file after guarded same-path upgrade failure because backup is missing: {}",
            backup_path.display()
        )));
    }

    let moved_occupant = if same_path_guard_entry_exists(final_path, "final occupant").await? {
        let moved_aside = sibling_guard_path(final_path, UPGRADE_ROLLBACK_OCCUPANT_PREFIX);
        disk.move_replacing(final_path, &moved_aside)
            .await
            .map_err(|error| {
                AppError::Repository(format!(
                    "failed to move occupied final path aside before restoring backup: {} -> {}: {}",
                    final_path.display(),
                    moved_aside.display(),
                    error
                ))
            })?;
        Some(moved_aside)
    } else {
        None
    };

    if let Err(error) = disk.move_replacing(backup_path, final_path).await {
        if let Some(moved_aside) = moved_occupant.as_ref() {
            match disk.move_replacing(moved_aside, final_path).await {
                Ok(_) => {
                    return Err(AppError::Repository(format!(
                        "failed to restore old file after guarded same-path upgrade failure: {} -> {}: {}; moved-aside occupant {} was restored",
                        backup_path.display(),
                        final_path.display(),
                        error,
                        moved_aside.display()
                    )));
                }
                Err(restore_error) => {
                    return Err(AppError::Repository(format!(
                        "failed to restore old file after guarded same-path upgrade failure: {} -> {}: {}; moved-aside occupant {} could not be restored to {}: {}",
                        backup_path.display(),
                        final_path.display(),
                        error,
                        moved_aside.display(),
                        final_path.display(),
                        restore_error
                    )));
                }
            }
        }
        return Err(AppError::Repository(format!(
            "failed to restore old file after guarded same-path upgrade failure: {} -> {}: {}",
            backup_path.display(),
            final_path.display(),
            error
        )));
    }

    if let Some(moved_aside) = moved_occupant {
        undo.undo(&moved_aside).await;
    }

    Ok(())
}

async fn restore_backup_to_absent_path(final_path: &Path, backup_path: &Path) -> AppResult<()> {
    match current_upgrade_entry_kind(final_path).await {
        Ok(Some(_)) => {
            return Err(AppError::validation_refused(
                crate::ImportReason::DestinationOccupied,
                format!(
                    "refusing to restore old upgrade backup {} because destination is occupied: {}",
                    backup_path.display(),
                    final_path.display()
                ),
            ));
        }
        Ok(None) => {}
        Err(error) => {
            return Err(AppError::Repository(format!(
                "failed to stat old upgrade restore destination {}: {}",
                final_path.display(),
                error
            )));
        }
    }
    if !same_path_guard_entry_exists(backup_path, "backup").await? {
        return Err(AppError::Repository(format!(
            "failed to restore old upgrade backup because backup is missing: {}",
            backup_path.display()
        )));
    }
    Disk::process()
        .move_replacing(backup_path, final_path)
        .await
        .map(drop)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to restore old upgrade backup: {} -> {}: {}",
                backup_path.display(),
                final_path.display(),
                error
            ))
        })
}

async fn remove_old_file_after_verified_upgrade(path: &Path) -> AppResult<()> {
    if let Err(error) = crate::fs_safety::remove_file_safely_if_exists(path).await {
        return Err(AppError::Repository(format!(
            "failed to remove old file after replacement validation {}: {}",
            path.display(),
            error
        )));
    }
    Ok(())
}

pub(crate) struct UpgradeEventDetails<'a> {
    pub(crate) new_file_id: &'a str,
    pub(crate) new_size_bytes: i64,
    pub(crate) dest_path_string: &'a str,
    pub(crate) old_score: i32,
    pub(crate) final_score: i32,
    pub(crate) episode_ids: &'a [String],
    /// Identity of the import that caused the upgrade, carried onto the event
    /// exactly as the matching import-complete event records it.
    pub(crate) import_id: &'a str,
    pub(crate) source_ref: Option<&'a str>,
}

async fn append_upgrade_event(
    app: &AppUseCase,
    actor: DomainEventActor,
    title: &Title,
    existing_file: &TitleMediaFile,
    details: UpgradeEventDetails<'_>,
) -> AppResult<()> {
    app.append_domain_event(new_title_domain_event(
        actor,
        title,
        media_file_upgraded_payload(title, existing_file, &details),
    ))
    .await
    .map(|_| ())
}

/// The upgraded event for `existing_file` replaced as `details` describes.
pub(crate) fn media_file_upgraded_payload(
    title: &Title,
    existing_file: &TitleMediaFile,
    details: &UpgradeEventDetails<'_>,
) -> DomainEventPayload {
    let media_updates = upgrade_media_updates(
        (existing_file.file_path != details.dest_path_string)
            .then_some(existing_file.file_path.as_str()),
        details.dest_path_string,
    );
    let mut episode_ids = details.episode_ids.to_vec();
    if episode_ids.is_empty()
        && let Some(episode_id) = existing_file.episode_id.clone()
    {
        episode_ids.push(episode_id);
    }
    episode_ids.sort();
    episode_ids.dedup();
    DomainEventPayload::MediaFileUpgraded(MediaFileUpgradedEventData {
        title: title_context_snapshot(title),
        media_updates,
        episode_ids,
        previous_file_id: Some(existing_file.id.clone()),
        current_file_id: Some(details.new_file_id.to_string()),
        old_score: Some(details.old_score),
        new_score: Some(details.final_score),
        size_bytes: Some(details.new_size_bytes),
        import_id: Some(details.import_id.to_string()),
        source_ref: details.source_ref.map(str::to_string),
        profile_slot: existing_file.profile_slot.clone(),
    })
}

async fn append_upgrade_recycle_event(
    app: &AppUseCase,
    actor: DomainEventActor,
    title: &Title,
    existing_file: &TitleMediaFile,
    target_episode_ids: &[String],
) {
    let mut episode_ids = target_episode_ids.to_vec();
    if episode_ids.is_empty()
        && let Some(episode_id) = existing_file.episode_id.clone()
    {
        episode_ids.push(episode_id);
    }
    episode_ids.sort();
    episode_ids.dedup();
    let _ = app
        .append_domain_event(new_title_domain_event(
            actor,
            title,
            DomainEventPayload::MediaFileDeleted(MediaFileDeletedEventData {
                title: title_context_snapshot(title),
                media_updates: vec![deleted_media_update(existing_file.file_path.clone())],
                file_id: Some(existing_file.id.clone()),
                reason: MediaFileDeletedReason::UpgradeCleanup,
                episode_ids,
                profile_slot: existing_file.profile_slot.clone(),
            }),
        ))
        .await
        .inspect_err(|error| {
            tracing::warn!(
                error = %error,
                file_id = %existing_file.id,
                "old media file recycled during upgrade but audit event could not be recorded"
            );
        });
}

#[cfg(all(test, unit_test_group = "2"))]
mod share_guard_tests {
    use super::*;
    use crate::disk::test_support::{ConnectRefusal, TestShare};

    #[tokio::test]
    async fn a_guard_entry_on_a_share_is_present_absent_or_not_known() {
        let share = TestShare::mount();
        share.put_file("library/Fixture Movie/backup.mkv", b"synthetic video");
        let present = share.path("library/Fixture Movie/backup.mkv");
        let absent = share.path("library/Fixture Movie/absent.mkv");

        assert!(
            same_path_guard_entry_exists(&present, "backup")
                .await
                .unwrap()
        );
        assert!(
            !same_path_guard_entry_exists(&absent, "backup")
                .await
                .unwrap()
        );

        share.refuse_connections(Some(ConnectRefusal::HostUnreachable));
        for path in [&present, &absent] {
            assert_eq!(
                current_upgrade_entry_kind(path).await.unwrap_err().cause(),
                PathFaultCause::HostUnreachable
            );
            assert!(same_path_guard_entry_exists(path, "backup").await.is_err());
        }

        drop(share);
        assert_eq!(
            current_upgrade_entry_kind(&present)
                .await
                .unwrap_err()
                .cause(),
            PathFaultCause::ShareNotConnected
        );
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod long_name_tests {
    use super::*;

    /// The longest name the renamer generates must still leave room for the
    /// same-path upgrade's staging name.
    #[test]
    fn same_path_upgrade_staging_name_fits_a_generated_name() {
        let generated = format!("{}.mkv", "a".repeat(212));
        assert_eq!(generated.len(), 216);
        let staged = sibling_guard_path(
            &Path::new("/library/Show").join(generated),
            UPGRADE_REPLACEMENT_PREFIX,
        );
        let staged_len = staged.file_name().unwrap().len();
        assert!(
            staged_len <= 255,
            "staging name is {staged_len} bytes; filesystems allow 255"
        );
    }

    /// The guard file is named after the backup plus a suffix, so a backup of a
    /// name at the limit must still leave room for it.
    #[test]
    fn the_guard_file_of_a_backup_at_the_name_limit_fits() {
        let root = Path::new("/library");
        let longest = format!("{}.mkv", "a".repeat(251));
        let backup = sibling_guard_path(&root.join("Show").join(longest), UPGRADE_OLD_PREFIX);
        let guard = same_path_upgrade_guard_path(root, &backup);
        let guard_len = guard.file_name().unwrap().len();
        assert!(guard_len <= 255, "guard name is {guard_len} bytes");
        assert!(is_same_path_upgrade_guard_file(&guard));
    }

    #[test]
    fn upgrades_write_the_short_names() {
        let final_path = Path::new("/library/Show/Episode.mkv");
        for (prefix, expected) in [
            (UPGRADE_OLD_PREFIX, ".scry-uo-"),
            (UPGRADE_REPLACEMENT_PREFIX, ".scry-ur-"),
            (UPGRADE_ROLLBACK_OCCUPANT_PREFIX, ".scry-ub-"),
        ] {
            let name = sibling_guard_path(final_path, prefix);
            let name = name.file_name().unwrap().to_str().unwrap();
            assert!(name.starts_with(expected), "{name}");
            assert!(name.ends_with("-Episode.mkv"), "{name}");
        }
    }

    #[test]
    fn current_and_legacy_upgrade_names_are_both_recognised() {
        assert!(is_upgrade_old_name(".scry-uo-1-Episode.mkv"));
        assert!(is_upgrade_old_name(".scryer-upgrade-old-1-Episode.mkv"));
        assert!(is_upgrade_replacement_name(".scry-ur-1-Episode.mkv"));
        assert!(is_upgrade_replacement_name(
            ".scryer-upgrade-replacement-1-Episode.mkv"
        ));
        for unrelated in [
            ".scry-ub-1-Episode.mkv",
            ".scry-u-1-Episode.mkv",
            ".scryer-upgrade-1-Episode.mkv",
            ".scryer-upgrade-rollback-occupant-1-Episode.mkv",
            "scry-uo-1-Episode.mkv",
            ".scryer-ax-0123456789abcdef",
        ] {
            assert!(!is_upgrade_old_name(unrelated), "{unrelated}");
            assert!(!is_upgrade_replacement_name(unrelated), "{unrelated}");
        }
        assert!(!is_upgrade_old_name(".scry-ur-1-Episode.mkv"));
        assert!(!is_upgrade_replacement_name(".scry-uo-1-Episode.mkv"));
    }

    #[test]
    fn guard_files_are_recognised_under_either_backup_prefix_only() {
        let guards = Path::new("/library").join(SAME_PATH_UPGRADE_GUARD_DIR);
        for name in [
            ".scry-uo-1-Episode.mkv.guard.json",
            ".scryer-upgrade-old-1-Episode.mkv.guard.json",
        ] {
            assert!(
                is_same_path_upgrade_guard_file(&guards.join(name)),
                "{name}"
            );
        }
        for name in [
            ".scry-uo-1-Episode.mkv",
            ".scry-ur-1-Episode.mkv.guard.json",
            ".scryer-upgrade-replacement-1-Episode.mkv.guard.json",
            ".scry-uo.guard.json",
        ] {
            assert!(
                !is_same_path_upgrade_guard_file(&guards.join(name)),
                "{name}"
            );
        }
    }
}

#[cfg(all(test, unix, unit_test_group = "2"))]
mod old_link_tests {
    use super::*;

    /// A library folder holding `name` as a link to a payload outside it.
    fn linked_fixture(name: &str) -> (tempfile::TempDir, PathBuf, PathBuf) {
        let dir = tempfile::tempdir().expect("tempdir");
        let library = dir.path().join("library");
        let mount = dir.path().join("mount");
        std::fs::create_dir_all(&library).expect("library");
        std::fs::create_dir_all(&mount).expect("mount");
        let payload = mount.join("payload.mkv");
        std::fs::write(&payload, b"quiet harbour payload").expect("payload");
        let link = library.join(name);
        std::os::unix::fs::symlink(&payload, &link).expect("link");
        (dir, link, payload)
    }

    fn is_link(path: &Path) -> bool {
        std::fs::symlink_metadata(path).is_ok_and(|metadata| metadata.file_type().is_symlink())
    }

    #[tokio::test]
    async fn a_set_aside_link_is_removed_without_touching_its_target() {
        let (_dir, link, payload) = linked_fixture("Quiet Harbour.mkv");

        let aside = set_old_link_aside(&link).await.expect("set aside");
        assert!(std::fs::symlink_metadata(&link).is_err());
        assert!(is_link(&aside));
        remove_set_aside_link(&aside).await.expect("remove link");

        assert!(std::fs::symlink_metadata(&aside).is_err());
        assert_eq!(
            std::fs::read(&payload).expect("payload"),
            b"quiet harbour payload"
        );
    }

    #[tokio::test]
    async fn a_set_aside_link_is_restored_as_the_same_link() {
        let (_dir, link, payload) = linked_fixture("Quiet Harbour.mkv");

        let aside = set_old_link_aside(&link).await.expect("set aside");
        rollback_old_file_disposition(
            &OldFileDisposition::LinkSetAside(aside.clone()),
            &link,
            VerificationDepth::Full,
        )
        .await
        .expect("restore link");

        assert!(std::fs::symlink_metadata(&aside).is_err());
        assert_eq!(std::fs::read_link(&link).expect("link"), payload);
    }

    #[tokio::test]
    async fn a_regular_file_at_the_set_aside_name_is_kept() {
        let (_dir, link, _payload) = linked_fixture("Quiet Harbour.mkv");
        let aside = sibling_guard_path(&link, UPGRADE_OLD_PREFIX);
        std::fs::write(&aside, b"someone else's file").expect("file");

        let error = remove_set_aside_link(&aside)
            .await
            .expect_err("only a link is removed");

        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::RegularFileRequired)
        );
        assert_eq!(std::fs::read(&aside).expect("kept"), b"someone else's file");
    }

    #[tokio::test]
    async fn a_link_is_not_restored_over_an_occupied_path() {
        let (_dir, link, _payload) = linked_fixture("Quiet Harbour.mkv");
        let aside = set_old_link_aside(&link).await.expect("set aside");
        std::fs::write(&link, b"new occupant").expect("occupant");

        let error = restore_link_to_absent_path(&link, &aside)
            .await
            .expect_err("an occupied path is not replaced");

        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::DestinationOccupied)
        );
        assert_eq!(std::fs::read(&link).expect("occupant"), b"new occupant");
        assert!(is_link(&aside));
    }

    fn assert_payload_untouched(payload: &Path, bytes: &[u8]) {
        let metadata = std::fs::symlink_metadata(payload).expect("payload kept");
        assert!(metadata.is_file(), "the payload is still a regular file");
        assert_eq!(std::fs::read(payload).expect("payload"), bytes);
    }

    fn assert_no_upgrade_names(folder: &Path) {
        let leftovers: Vec<_> = std::fs::read_dir(folder)
            .expect("read folder")
            .map(|entry| entry.expect("entry").file_name())
            .filter(|name| name.to_string_lossy().starts_with(".scry-u"))
            .collect();
        assert!(leftovers.is_empty(), "{leftovers:?}");
    }

    /// A same-path upgrade of a link over a link that fails after the swap
    /// puts the old link back and removes only the new one; neither payload
    /// is touched.
    #[tokio::test]
    async fn a_same_path_rollback_of_a_link_over_a_link_restores_the_old_link() {
        let (dir, link, payload) = linked_fixture("Quiet Harbour.mkv");
        let new_payload = dir.path().join("mount").join("new-payload.mkv");
        std::fs::write(&new_payload, b"new harbour payload").expect("new payload");
        let backup = sibling_guard_path(&link, UPGRADE_OLD_PREFIX);
        Disk::process()
            .move_replacing(&link, &backup)
            .await
            .expect("set the old link aside");
        std::os::unix::fs::symlink(&new_payload, &link).expect("the replacement link lands");

        restore_same_path_backup(&link, &backup, &PlacedFileUndo::Remove)
            .await
            .expect("the old link is restored");

        assert_eq!(std::fs::read_link(&link).expect("old link back"), payload);
        assert!(std::fs::symlink_metadata(&backup).is_err());
        assert_no_upgrade_names(link.parent().expect("library"));
        assert_payload_untouched(&payload, b"quiet harbour payload");
        assert_payload_untouched(&new_payload, b"new harbour payload");
    }

    /// Guard recovery puts a link backup back at an empty final path as the
    /// same link, dead or alive.
    #[tokio::test]
    async fn a_dead_link_backup_is_restored_to_an_absent_final_path() {
        let (_dir, link, payload) = linked_fixture("Quiet Harbour.mkv");
        std::fs::remove_file(&payload).expect("the mount drops the payload");
        let backup = sibling_guard_path(&link, UPGRADE_OLD_PREFIX);
        Disk::process()
            .move_replacing(&link, &backup)
            .await
            .expect("set the old link aside");

        restore_backup_to_absent_path(&link, &backup)
            .await
            .expect("the backup link is restored");

        assert_eq!(std::fs::read_link(&link).expect("link back"), payload);
        assert!(std::fs::symlink_metadata(&backup).is_err());
        assert!(std::fs::symlink_metadata(&payload).is_err());
    }

    /// Guard recovery accepts a file or a link at a guarded name and refuses
    /// anything else.
    #[tokio::test]
    async fn guard_entries_are_files_or_links_only() {
        let (dir, link, payload) = linked_fixture("Quiet Harbour.mkv");
        std::fs::remove_file(&payload).expect("the mount drops the payload");
        let folder = dir.path().join("library").join("a folder.mkv");
        std::fs::create_dir(&folder).expect("folder");

        assert!(
            same_path_guard_entry_exists(&link, "backup")
                .await
                .expect("a dead link")
        );
        assert!(
            !same_path_guard_entry_exists(&dir.path().join("absent.mkv"), "backup")
                .await
                .expect("an absent name")
        );
        let error = same_path_guard_entry_exists(&folder, "backup")
            .await
            .expect_err("a folder is refused");
        assert_eq!(
            error
                .validation_reason()
                .and_then(crate::ImportReason::parse),
            Some(crate::ImportReason::RegularFileRequired)
        );
        assert!(folder.is_dir());
    }

    /// The same-path backup of a relative link goes into the bin under the
    /// library file's own name and still names its payload; restoring it
    /// puts the identical link back at the library path.
    #[tokio::test]
    async fn a_same_path_backup_link_is_recycled_under_the_library_name() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join("library").join("Quiet Harbour");
        let mount = dir.path().join("mount");
        std::fs::create_dir_all(&folder).expect("folder");
        std::fs::create_dir_all(&mount).expect("mount");
        let payload = mount.join("payload.mkv");
        std::fs::write(&payload, b"quiet harbour payload").expect("payload");
        let link_text = PathBuf::from("../../mount/payload.mkv");
        let library_file = folder.join("Quiet Harbour.mkv");
        let backup = sibling_guard_path(&library_file, UPGRADE_OLD_PREFIX);
        std::os::unix::fs::symlink(&link_text, &backup).expect("backup link");
        let config = RecycleBinConfig {
            enabled: true,
            base_path: dir.path().join("bin"),
            retention_days: 7,
            cleanup_enabled: true,
            validation_error: None,
            source_roots: vec![dir.path().join("library")],
        };
        let original_path = library_file.to_string_lossy().into_owned();

        let recycled = recycle_bin::recycle_replaced_media_file(
            &config,
            &backup,
            recycle_bin::ReplacedMediaRecycleMetadata {
                original_path: &original_path,
                original_file_id: "old-file",
                size_bytes: 21,
                title_id: "title",
                media_root: None,
                media_row: None,
                episode_ids: Vec::new(),
            },
            true,
            VerificationDepth::Full,
        )
        .await
        .expect("the backup link is recycled")
        .expect("the backup link was there");

        assert!(std::fs::symlink_metadata(&backup).is_err());
        assert_eq!(recycled.recycled_path.file_name(), library_file.file_name());
        assert_eq!(
            std::fs::read(&recycled.recycled_path).expect("the bin link names the payload"),
            b"quiet harbour payload"
        );
        assert_eq!(recycled.link_target.as_deref(), Some(link_text.as_path()));
        assert_payload_untouched(&payload, b"quiet harbour payload");

        recycle_bin::restore_recycled_file_exact(
            &recycled.recycled_path,
            &library_file,
            VerificationDepth::Full,
        )
        .await
        .expect("the link is restored");
        assert_eq!(
            std::fs::read_link(&library_file).expect("restored link"),
            link_text
        );
        assert!(std::fs::symlink_metadata(&recycled.recycled_path).is_err());
        assert_payload_untouched(&payload, b"quiet harbour payload");
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod incumbent_identity_tests {
    use super::*;
    use crate::disk::Depth;

    fn quick() -> std::future::Ready<Depth> {
        std::future::ready(Depth::Quick)
    }

    fn library_row(id: &str, path: &Path, size_bytes: i64) -> TitleMediaFile {
        TitleMediaFile {
            id: id.to_string(),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes,
            ..Default::default()
        }
    }

    fn write_fixture(path: &Path, bytes: &[u8]) -> i64 {
        std::fs::write(path, bytes).expect("write fixture");
        bytes.len() as i64
    }

    #[tokio::test]
    async fn identity_is_identical_only_when_the_disk_check_agrees() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        let same = dir.path().join("same.mkv");
        write_fixture(&same, b"quiet harbour episode bytes");
        let other = dir.path().join("other.mkv");
        write_fixture(&other, b"quiet harbour episode BYTES");

        for depth in [Depth::Quick, Depth::Full] {
            assert_eq!(
                incumbent_source_identity(&library_row("same", &same, size), &source, size, depth)
                    .await,
                IncumbentIdentity::Identical
            );
            assert_eq!(
                incumbent_source_identity(
                    &library_row("other", &other, size),
                    &source,
                    size,
                    depth
                )
                .await,
                IncumbentIdentity::Different
            );
        }
    }

    /// Two files that differ only between the sampled windows tie at quick
    /// depth and differ at full depth, which reads both whole.
    #[tokio::test]
    async fn identity_at_full_depth_reads_the_whole_of_both_files() {
        let dir = tempfile::tempdir().expect("tempdir");
        let bytes = vec![b'q'; crate::disk::CONTENT_SAMPLE_BYTES * 3];
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, &bytes);
        let mut middle = bytes.clone();
        middle[crate::disk::CONTENT_SAMPLE_BYTES + 17] = b'z';
        let other = dir.path().join("other.mkv");
        write_fixture(&other, &middle);
        let row = library_row("other", &other, size);

        assert_eq!(
            incumbent_source_identity(&row, &source, size, Depth::Quick).await,
            IncumbentIdentity::Identical
        );
        assert_eq!(
            incumbent_source_identity(&row, &source, size, Depth::Full).await,
            IncumbentIdentity::Different
        );
    }

    #[tokio::test]
    async fn identity_of_a_gone_incumbent_is_different() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        let gone = dir.path().join("gone.mkv");

        assert_eq!(
            incumbent_source_identity(
                &library_row("gone", &gone, size),
                &source,
                size,
                Depth::Quick
            )
            .await,
            IncumbentIdentity::Different
        );
    }

    #[tokio::test]
    async fn identity_of_an_unreadable_incumbent_is_undecided() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        // A folder where the library file should be cannot be read as one.
        let unreadable = dir.path().join("unreadable.mkv");
        std::fs::create_dir(&unreadable).expect("create folder in the file's place");

        assert_eq!(
            incumbent_source_identity(
                &library_row("unreadable", &unreadable, size),
                &source,
                size,
                Depth::Quick
            )
            .await,
            IncumbentIdentity::Undecided
        );
    }

    #[tokio::test]
    async fn identity_of_a_different_catalog_size_reads_nothing() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        // Unreadable, so any read would make it undecided.
        let unreadable = dir.path().join("unreadable.mkv");
        std::fs::create_dir(&unreadable).expect("create folder in the file's place");

        assert_eq!(
            incumbent_source_identity(
                &library_row("unreadable", &unreadable, size + 1),
                &source,
                size,
                Depth::Quick
            )
            .await,
            IncumbentIdentity::Different
        );
    }

    #[tokio::test]
    async fn an_identical_second_ranked_incumbent_settles_the_superseded_set() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        let first = dir.path().join("first.mkv");
        write_fixture(&first, b"quiet harbour episode BYTES");
        let second = dir.path().join("second.mkv");
        write_fixture(&second, b"quiet harbour episode bytes");
        let first_row = library_row("first", &first, size);
        let second_row = library_row("second", &second, size);

        match superseded_source_identity(
            vec![&first_row, &second_row],
            &source,
            size,
            quick(),
            |_| true,
        )
        .await
        {
            SupersededSourceIdentity::Identical(file) => assert_eq!(file.id, "second"),
            other => panic!("expected the second incumbent to be identical, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn an_identical_incumbent_wins_over_an_undecided_one() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        let unreadable = dir.path().join("unreadable.mkv");
        std::fs::create_dir(&unreadable).expect("create folder in the file's place");
        let same = dir.path().join("same.mkv");
        write_fixture(&same, b"quiet harbour episode bytes");
        let unreadable_row = library_row("unreadable", &unreadable, size);
        let same_row = library_row("same", &same, size);

        match superseded_source_identity(
            vec![&unreadable_row, &same_row],
            &source,
            size,
            quick(),
            |_| true,
        )
        .await
        {
            SupersededSourceIdentity::Identical(file) => assert_eq!(file.id, "same"),
            other => panic!("expected the readable twin to settle it, got {other:?}"),
        }
    }

    #[tokio::test]
    async fn an_undecided_incumbent_with_no_identical_one_is_undecided() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        let other = dir.path().join("other.mkv");
        write_fixture(&other, b"quiet harbour episode BYTES");
        let unreadable = dir.path().join("unreadable.mkv");
        std::fs::create_dir(&unreadable).expect("create folder in the file's place");
        let other_row = library_row("other", &other, size);
        let unreadable_row = library_row("unreadable", &unreadable, size);

        match superseded_source_identity(
            vec![&other_row, &unreadable_row],
            &source,
            size,
            quick(),
            |_| true,
        )
        .await
        {
            SupersededSourceIdentity::Undecided(file) => assert_eq!(file.id, "unreadable"),
            other => panic!("expected an undecided answer, got {other:?}"),
        }
        let error = incumbent_identity_undecided_error(&unreadable_row, &source);
        assert_eq!(
            crate::ImportReason::of(&error),
            Some(crate::ImportReason::IncumbentIdentityUndecided)
        );
    }

    /// An identical file covering only some target episodes does not settle
    /// the source; the import goes on as an upgrade.
    #[tokio::test]
    async fn an_identical_incumbent_that_does_not_settle_is_not_identical() {
        let dir = tempfile::tempdir().expect("tempdir");
        let source = dir.path().join("source.mkv");
        let size = write_fixture(&source, b"quiet harbour episode bytes");
        let partial = dir.path().join("partial.mkv");
        write_fixture(&partial, b"quiet harbour episode bytes");
        let partial_row = library_row("partial", &partial, size);

        match superseded_source_identity(vec![&partial_row], &source, size, quick(), |file| {
            file.id != "partial"
        })
        .await
        {
            SupersededSourceIdentity::NoneIdentical => {}
            other => panic!("expected the partial twin not to settle it, got {other:?}"),
        }
    }
}
