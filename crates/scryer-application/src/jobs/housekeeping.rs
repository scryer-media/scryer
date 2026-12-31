use super::*;
use crate::disk::{Disk, EntryKind, PathReading};
use crate::domain_events::{
    DomainEventActor, created_media_update, deleted_media_update, new_title_domain_event,
    title_context_snapshot,
};
use crate::events::retention::{
    ACQUISITION_TELEMETRY_RETENTION_DAYS, OPERATIONAL_DOMAIN_EVENT_RETENTION_DAYS,
    acquisition_telemetry_domain_event_types, operational_domain_event_types,
    user_facing_domain_event_types,
};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use tracing::{info, warn};

pub(crate) mod free_space;

const RELEASE_DECISION_RETENTION_DAYS: i64 = 30;
const WORKFLOW_COMPLETED_RETENTION_DAYS: i64 = 7;
const WORKFLOW_WARNING_FAILED_RETENTION_DAYS: i64 = 30;
const RELEASE_ATTEMPT_RETENTION_DAYS: i64 = 90;
pub const INDEXER_ERROR_RETENTION_DAYS: i64 = 30;
const LIST_SYNC_RUN_RETENTION_DAYS: i64 = 7;
const DOWNLOAD_DELETE_RETENTION_DAYS: i64 = 7;
const DISCOVERY_SUCCESSFUL_GENERATIONS_TO_RETAIN: usize = 1;
const DISCOVERY_DIAGNOSTIC_RETENTION_DAYS: i64 = 30;
const TITLE_IMAGE_BLOB_GC_BATCH_SIZE: u32 = 100;
const RECYCLE_BIN_BATCH_MAX_ITEMS: usize = 250;
/// Warnings about single entries one purge pass logs for one bin. Any more are
/// reported as one count.
const RECYCLE_PURGE_WARNING_LIMIT: u32 = 10;
/// Pre-flight traces left by older builds, removed per transaction.
const PREFLIGHT_TRACE_PURGE_BATCH_SIZE: usize = 500;
/// Batches per housekeeping pass, so one pass holds the writer for a bounded
/// stretch; whatever is left goes on the next pass.
const PREFLIGHT_TRACE_PURGE_MAX_BATCHES: usize = 100;
/// Request rule traces each rule set keeps; older ones are removed.
pub(crate) const REQUEST_RULE_TRACES_KEPT_PER_RULE_SET: usize = 3;
/// Superseded request rule traces named per store call.
const SUPERSEDED_TRACE_PURGE_BATCH_SIZE: usize = 5_000;
/// Store calls per housekeeping pass; whatever is left goes on the next pass.
const SUPERSEDED_TRACE_PURGE_MAX_BATCHES: usize = 20;
/// Staged request metadata records removed per transaction.
const STAGED_REQUEST_METADATA_PURGE_BATCH_SIZE: usize = 500;
/// Batches per housekeeping pass; whatever is left goes on the next pass.
const STAGED_REQUEST_METADATA_PURGE_MAX_BATCHES: usize = 100;

/// How long a deleted title's recycle-cleanup record is kept: the history
/// retention period, or forever when history is kept forever.
pub(crate) fn recycle_purge_record_retention_days(
    settings: &crate::GeneralSettings,
) -> Option<i64> {
    (!settings.keep_history_forever).then_some(i64::from(settings.history_retention_days))
}

fn normalize_recycle_batch_ids(entry_ids: Vec<String>) -> AppResult<Vec<String>> {
    if entry_ids.is_empty() {
        return Err(AppError::validation_refused(
            crate::JobsReason::RecycleBinItemRequired,
            "select at least one recycle-bin item".to_string(),
        ));
    }
    if entry_ids.len() > RECYCLE_BIN_BATCH_MAX_ITEMS {
        return Err(AppError::validation_refused(
            crate::JobsReason::RecycleBinBatchesLimitedItems,
            format!("recycle-bin batches are limited to {RECYCLE_BIN_BATCH_MAX_ITEMS} items"),
        ));
    }

    let requested_count = entry_ids.len();
    let mut normalized = entry_ids;
    normalized.sort();
    normalized.dedup();
    if normalized.len() != requested_count {
        return Err(AppError::validation_refused(
            crate::JobsReason::RecycleBinBatchesCannotIncludeSameItemMoreOnce,
            "recycle-bin batches cannot include the same item more than once".to_string(),
        ));
    }
    for entry_id in &normalized {
        crate::recycle_bin::validate_recycle_entry_id(entry_id)?;
    }
    Ok(normalized)
}

/// What is at a restore destination now, present or missing, never from a
/// cache: the reading decides whether a file there is replaced.
async fn restore_target(path: &Path) -> AppResult<PathReading> {
    let reading = Disk::process().uncached(path).await;
    reading.exists().map(|_| reading).ok_or_else(|| {
        AppError::Repository(format!(
            "failed to inspect restore destination {}: {}",
            path.display(),
            reading.describe_absence()
        ))
    })
}

fn restore_target_fingerprint(reading: PathReading) -> String {
    scryer_disk::restore_target_state(reading)
}

/// Whether the file `reading` shows at `path` may be replaced. A link is
/// replaced like a file: the recycle bin takes it as the same link, and never
/// reads or touches what it names.
fn validate_replace_existing_restore_target(
    path: &Path,
    reading: PathReading,
    recycle_config: &crate::recycle_bin::RecycleBinConfig,
) -> AppResult<()> {
    let Some(kind) = reading.kind() else {
        return Ok(());
    };

    if kind != EntryKind::File && kind != EntryKind::Symlink {
        return Err(AppError::validation_refused(
            crate::JobsReason::RegularFileRequired,
            format!(
                "refusing to replace restore destination {} because it is not a regular file",
                path.display()
            ),
        ));
    }
    if !recycle_config.enabled || !recycle_config.cleanup_enabled {
        return Err(AppError::validation_refused(
            crate::JobsReason::ReplaceRecycleBinUnavailable,
            format!(
                "refusing to replace {} because the recycle bin is unavailable",
                path.display()
            ),
        ));
    }

    Ok(())
}

#[derive(Clone, Debug)]
struct RecycleEntryLibrary {
    id: String,
    name: String,
}

#[derive(Clone, Debug)]
struct RecycleRootLibrary {
    media_root: String,
    normalized_media_root: String,
    library: RecycleEntryLibrary,
}

/// Where a recycled file goes back to; see
/// [`AppUseCase::recycle_restore_destination`].
struct RecycleRestoreDestination {
    path: PathBuf,
    /// Set when the destination's name came from the entry's episodes.
    manifest_episode_ids: Option<Vec<String>>,
}

/// Whether a layout gives any of `episodes` a season or episode number other
/// than its official one, so a name carrying the official numbers would name
/// other episodes.
fn layout_renumbers_episodes(episodes: &[scryer_domain::Episode]) -> bool {
    let official = |value: Option<&str>| value.and_then(|value| value.trim().parse::<i64>().ok());
    episodes.iter().any(|episode| {
        episode.layout.as_ref().is_some_and(|layout| {
            official(episode.season_number.as_deref()) != Some(i64::from(layout.season_number))
                || official(episode.episode_number.as_deref())
                    != Some(i64::from(layout.episode_number))
        })
    })
}

struct RestoreRecycledItemContext {
    entry_dir: PathBuf,
    manifest: crate::recycle_bin::RecycleManifest,
    /// Where the file goes back to; see
    /// [`AppUseCase::recycle_restore_destination`].
    restore_destination: PathBuf,
    /// The episodes the restored file must be linked to, when its destination
    /// was chosen by them rather than by its old name.
    manifest_episode_ids: Option<Vec<String>>,
    /// The recycled payload's size from the regular-file check, when known.
    payload_size: Option<u64>,
    library_id: String,
    library_roots: Vec<PathBuf>,
    /// The bin as configured, for the file a restore replaces.
    recycle_config: crate::recycle_bin::RecycleBinConfig,
}

/// The bad-file content identities of each title a unit of restore work has
/// read, keyed by title id.
type RestoreBadFileIdentities =
    HashMap<String, Vec<(String, scryer_domain::BlocklistContentIdentity)>>;

/// Whether a restore still has to look for a bad-file match, or a start
/// already did and settled which entry, if any, the restore clears.
enum RestoreBadFileCheck {
    Unchecked { clear: bool },
    Checked { clear_entry: Option<String> },
}

#[derive(Clone, Debug)]
pub struct RestoreRecycledItemJobAccepted {
    pub job_run: JobRun,
}

fn recycle_path_is_under_root(path: &str, root: &str) -> bool {
    let path = crate::stored_paths::stored_path_to_path_buf(path);
    let root = crate::stored_paths::stored_path_to_path_buf(root);
    crate::recycle_bin::path_is_under_configured_root(&path, &root)
}

fn recycle_library_root_paths(
    library: &RecycleEntryLibrary,
    roots: &[RecycleRootLibrary],
) -> Vec<PathBuf> {
    roots
        .iter()
        .filter(|root| root.library.id == library.id)
        .map(|root| crate::stored_paths::stored_path_to_path_buf(&root.media_root))
        .collect()
}

fn recycle_restore_destination_is_under_library_roots(
    path: &Path,
    library_roots: &[PathBuf],
) -> bool {
    crate::recycle_bin::restore_destination_is_under_configured_roots(path, library_roots)
}

fn recycled_item_from_entry(
    entry: crate::recycle_bin::RecycleEntry,
    library: &RecycleEntryLibrary,
    title_name: Option<String>,
    title_facet: Option<scryer_domain::MediaFacet>,
    retention_days: u32,
) -> RecycledItem {
    let original_path = entry.manifest.original_path_buf();
    let file_name = original_path
        .file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default();
    let scheduled_deletion_at = chrono::DateTime::parse_from_rfc3339(&entry.manifest.recycled_at)
        .map(|recycled_at| {
            (recycled_at.with_timezone(&chrono::Utc)
                + chrono::Duration::days(i64::from(retention_days)))
            .to_rfc3339()
        })
        .unwrap_or_else(|_| entry.manifest.recycled_at.clone());

    RecycledItem {
        id: entry.entry_id,
        original_path: entry.manifest.original_path,
        file_name,
        size_bytes: entry.manifest.size_bytes,
        title_id: entry.manifest.title_id,
        title_name,
        title_facet,
        episode_id: None,
        original_file_id: entry.manifest.original_file_id,
        replacement_file_id: entry.manifest.replacement_file_id,
        reason: entry.manifest.reason,
        recycled_at: entry.manifest.recycled_at,
        scheduled_deletion_at,
        media_root: entry.media_root,
        library_id: library.id.clone(),
        library_name: library.name.clone(),
    }
}

impl AppUseCase {
    /// Finishes or undoes the file swaps an earlier run left part way, in
    /// every recycle bin. Runs once at start-up.
    pub(crate) async fn settle_interrupted_file_swaps(&self) {
        for (media_root, config) in self.resolve_all_recycle_configs().await {
            if let Err(error) = crate::recycle_bin::settle_interrupted_swaps(&config).await {
                warn!(
                    error = %error,
                    media_root = %media_root,
                    "could not look for interrupted file swaps in the recycle bin"
                );
            }
        }
    }

    /// Resolve media root paths and their recycle configs.
    async fn resolve_all_recycle_configs(
        &self,
    ) -> Vec<(String, crate::recycle_bin::RecycleBinConfig)> {
        self.resolve_all_recycle_configs_with_libraries()
            .await
            .0
            .into_iter()
            .map(|(media_root, config, _)| (media_root, config))
            .collect()
    }

    /// [`Self::resolve_all_recycle_configs`], with the libraries whose roots
    /// each bin serves: every library for a custom bin, the libraries of its
    /// root otherwise. The flag is false when the roots could not be read.
    async fn resolve_all_recycle_configs_with_libraries(
        &self,
    ) -> (
        Vec<(
            String,
            crate::recycle_bin::RecycleBinConfig,
            HashSet<String>,
        )>,
        bool,
    ) {
        let mut media_roots = Vec::new();
        let mut seen_roots = HashSet::new();
        let mut libraries_by_root = HashMap::<String, HashSet<String>>::new();
        let mut all_libraries = HashSet::new();

        let resolved = match self.recycle_root_libraries().await {
            Ok(roots) => {
                for root in roots {
                    all_libraries.insert(root.library.id.clone());
                    libraries_by_root
                        .entry(root.normalized_media_root.clone())
                        .or_default()
                        .insert(root.library.id);
                    if seen_roots.insert(root.normalized_media_root) {
                        media_roots.push(root.media_root);
                    }
                }
                true
            }
            Err(error) => {
                warn!(
                    error = %error,
                    "failed to resolve library roots for recycle bin housekeeping"
                );
                false
            }
        };

        let configs = self
            .recycle_bin_configs_for_media_roots(media_roots)
            .await
            .into_iter()
            .map(|(media_root, config)| {
                let libraries = if media_root.is_empty() {
                    all_libraries.clone()
                } else {
                    libraries_by_root
                        .get(&crate::catalog_workflow::normalize_library_root_path(
                            &media_root,
                        ))
                        .cloned()
                        .unwrap_or_default()
                };
                (media_root, config, libraries)
            })
            .collect();
        (configs, resolved)
    }

    async fn recycle_root_libraries(&self) -> AppResult<Vec<RecycleRootLibrary>> {
        Ok(self
            .all_library_root_folders()
            .await?
            .into_iter()
            .map(|root| RecycleRootLibrary {
                media_root: root.path,
                normalized_media_root: root.normalized_path,
                library: RecycleEntryLibrary {
                    id: root.library_id,
                    name: root.library_name,
                },
            })
            .collect())
    }

    async fn resolve_recycle_entry_library(
        &self,
        entry: &crate::recycle_bin::RecycleEntry,
        roots: &[RecycleRootLibrary],
    ) -> AppResult<Option<RecycleEntryLibrary>> {
        let title_library_id = match entry.manifest.title_id.as_deref() {
            Some(title_id) => self
                .services
                .catalog
                .titles
                .list_library_ids_for_titles(&[title_id.to_string()])
                .await?
                .into_iter()
                .next()
                .map(|(_, library_id)| library_id),
            None => None,
        };

        Ok(resolve_recycle_entry_library_with_title(
            entry,
            roots,
            title_library_id.as_deref(),
        ))
    }
}

/// The names in the recycle bin directory that are among `wanted`, from one
/// read of the directory. Only names are read: no entry is opened or probed.
/// A failed read of any part of the directory fails the whole bin, as the
/// listing it stands in for does.
async fn selected_names_in_recycle_bin(
    base_path: &std::path::Path,
    wanted: &HashSet<&str>,
) -> AppResult<Vec<String>> {
    let wanted: HashSet<String> = wanted.iter().map(|name| (*name).to_string()).collect();
    let disk = Disk::process();
    let names = disk.visit(base_path, Ok(Vec::new()), move |names, entry| {
        let name = entry.map(|entry| entry.name().to_str().map(str::to_string));
        match (name, names.as_mut()) {
            (Ok(Some(name)), Ok(names)) if wanted.contains(&name) => names.push(name),
            (Ok(_), _) => {}
            (Err(error), _) => *names = Err(error),
        }
        match names {
            Ok(_) => std::ops::ControlFlow::Continue(()),
            Err(_) => std::ops::ControlFlow::Break(()),
        }
    });
    let names = names.await.map_err(|error| {
        AppError::Repository(format!(
            "failed to read recycle bin directory {}: {}",
            base_path.display(),
            error.words()
        ))
    })?;
    names.map_err(|error| {
        let error = error.words();
        AppError::Repository(format!("failed to read recycle bin entry: {error}"))
    })
}

fn resolve_recycle_entry_library_with_title(
    entry: &crate::recycle_bin::RecycleEntry,
    roots: &[RecycleRootLibrary],
    title_library_id: Option<&str>,
) -> Option<RecycleEntryLibrary> {
    if let Some(title_library_id) = title_library_id
        && let Some(root) = roots
            .iter()
            .find(|root| root.library.id == title_library_id)
    {
        return Some(root.library.clone());
    }

    if let Some(root) = roots.iter().find(|root| {
        recycle_path_is_under_root(&entry.manifest.original_path, root.media_root.as_str())
    }) {
        return Some(root.library.clone());
    }

    let normalized_media_root =
        crate::catalog_workflow::normalize_library_root_path(&entry.media_root);
    if normalized_media_root.is_empty() {
        return None;
    }

    roots
        .iter()
        .find(|root| root.normalized_media_root == normalized_media_root)
        .map(|root| root.library.clone())
}

impl AppUseCase {
    async fn require_recycle_bin_page_access(&self, actor: &User) -> AppResult<()> {
        if self
            .has_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?
            || self
                .has_any_library_permission(actor, scryer_domain::LibraryPermission::ManageTitles)
                .await?
        {
            return Ok(());
        }

        Err(AppError::unauthorized_reason(
            crate::JobsReason::ViewRecycleBinPermissionDenied,
            "You do not have permission to view the recycle bin".to_string(),
        ))
    }

    async fn selected_recycle_library_ids(
        &self,
        actor: &User,
        library_ids: Option<Vec<String>>,
    ) -> AppResult<HashSet<String>> {
        let allowed = self
            .authorized_library_ids(actor, None, scryer_domain::LibraryPermission::ManageTitles)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();

        let Some(library_ids) = library_ids else {
            return Ok(allowed);
        };

        let requested = library_ids
            .into_iter()
            .map(|library_id| library_id.trim().to_string())
            .filter(|library_id| !library_id.is_empty())
            .collect::<HashSet<_>>();

        if requested.is_empty() {
            return Ok(allowed);
        }

        Ok(allowed
            .into_iter()
            .filter(|library_id| requested.contains(library_id))
            .collect())
    }

    /// Purge the expired entries of one bin, and every entry of a recorded
    /// deleted title whose library the bin serves. The bin is listed once.
    /// An entry that cannot be removed stays for a later pass and does not
    /// hold up the others.
    async fn purge_expired_recycle_entries(
        &self,
        media_root: &str,
        config: &crate::recycle_bin::RecycleBinConfig,
        bin_libraries: &HashSet<String>,
        recorded: &mut crate::title_delete::RecordedTitleRecyclePurges,
    ) -> AppResult<u32> {
        if config.validation_error.is_some() {
            recorded.keep_libraries(bin_libraries);
        }
        let cutoff = crate::recycle_bin::expiry_cutoff(config);
        let crate::recycle_bin::RecycleRootListing {
            committed: entries,
            withheld_titles: withheld,
            upgrade_links,
            quarantined_upgrades,
        } = crate::recycle_bin::list_committed_entries_with_upgrade_links(config).await?;
        let mut upgrades = UpgradePurgeContext::listed(upgrade_links);
        for title_id in &withheld {
            if recorded.claims(title_id, bin_libraries) {
                recorded.keep(title_id);
            }
        }
        let mut purged = 0u32;
        let mut warnings = RecyclePurgeWarnings::default();
        for entry in entries {
            if let Some(title_id) = entry
                .manifest
                .title_id
                .clone()
                .filter(|title_id| recorded.claims(title_id, bin_libraries))
            {
                let mut outcome = crate::title_delete::RecyclePurgeOutcome::default();
                self.purge_listed_title_recycle_entry(
                    config,
                    &title_id,
                    entry,
                    DomainEventActor::system(),
                    &mut outcome,
                    &mut warnings,
                )
                .await;
                purged += outcome.purged as u32;
                if outcome.incomplete() {
                    recorded.keep(&title_id);
                }
                continue;
            }
            if !crate::recycle_bin::recycled_before(&entry, cutoff) {
                continue;
            }
            let Some(entry_id) = entry.manifest.entry_id.as_deref() else {
                if warnings.admit() {
                    warn!(
                        path = %entry.entry_dir.display(),
                        "skipping recycle entry with no identifier during expiry sweep"
                    );
                }
                continue;
            };
            let guard_key = format!("recycle-entry:{entry_id}");
            let Some(_move_guard) = self
                .runtime
                .jobs
                .interactive_operation_guards
                .try_acquire(&guard_key)
                .await
            else {
                info!(
                    entry_id,
                    "skipping recycle entry while an interactive recycle operation is moving it"
                );
                continue;
            };
            match self
                .purge_recycle_entry_after_validation(
                    media_root,
                    config,
                    &entry,
                    DomainEventActor::system(),
                    &mut upgrades,
                    &mut warnings,
                )
                .await
            {
                Ok(true) => purged += 1,
                Ok(false) => {}
                Err(error) => {
                    if warnings.admit() {
                        warn!(
                            media_root = %media_root,
                            path = %entry.entry_dir.display(),
                            error = %error,
                            "failed to purge an expired recycle entry"
                        );
                    }
                }
            }
        }
        // An entry quarantined because nothing in the library covered what
        // it held is asked again once it has expired: a later import, or a
        // rule this version reads that the quarantining one did not, may
        // cover it now. One still uncovered is left exactly as it is.
        for entry in quarantined_upgrades {
            if !entry.manifest.recycled_before(cutoff) {
                continue;
            }
            match self
                .purge_quarantined_upgrade_entry_once_covered(config, &entry, &mut upgrades)
                .await
            {
                Ok(true) => purged += 1,
                Ok(false) => {}
                Err(error) => {
                    if warnings.admit() {
                        warn!(
                            media_root = %media_root,
                            path = %entry.entry_dir.display(),
                            error = %error,
                            "failed to purge a quarantined recycle entry the library now covers"
                        );
                    }
                }
            }
        }
        warnings.finish(media_root);
        Ok(purged)
    }

    /// Purges a quarantined upgrade entry when the checks every upgrade
    /// entry passes before its purge now pass for it. One that still fails
    /// them is not rewritten or moved.
    async fn purge_quarantined_upgrade_entry_once_covered(
        &self,
        config: &crate::recycle_bin::RecycleBinConfig,
        entry: &crate::recycle_bin::QuarantinedUpgradeEntry,
        upgrades: &mut UpgradePurgeContext,
    ) -> AppResult<bool> {
        if entry.manifest.recycled_reason() != "upgrade_replaced" {
            return Ok(false);
        }
        if let Err(reason) = self
            .validate_recycle_entry_before_permanent_delete(&entry.manifest, upgrades)
            .await
        {
            tracing::debug!(
                path = %entry.entry_dir.display(),
                reason = %reason,
                "quarantined recycle entry is still not covered by the library"
            );
            return Ok(false);
        }
        let purged = crate::recycle_bin::purge_quarantined_upgrade_entry(config, entry).await?;
        if purged {
            info!(
                path = %entry.entry_dir.display(),
                "purged a quarantined recycle entry the library now covers"
            );
            self.record_recycle_entry_purged_event(DomainEventActor::system(), &entry.manifest)
                .await;
        }
        Ok(purged)
    }

    /// [`Self::purge_recycle_bins_with_record_retention`] with the history
    /// retention the general settings give, as the scheduled pass runs it.
    #[cfg(test)]
    pub(crate) async fn purge_recycle_bins_for_housekeeping(&self) -> u32 {
        let settings = self
            .general_settings()
            .await
            .expect("general settings should load");
        self.purge_recycle_bins_with_record_retention(recycle_purge_record_retention_days(
            &settings,
        ))
        .await
    }

    /// The housekeeping recycle pass: each bin is listed once, its expired
    /// entries are purged, and so is every entry of a deleted title recorded
    /// for cleanup. First, records older than `record_retention_days` are
    /// dropped and their entries left to the bin's own retention; with `None`
    /// (history kept forever) no record is dropped that way. Returns how many
    /// entries were purged.
    pub(crate) async fn purge_recycle_bins_with_record_retention(
        &self,
        record_retention_days: Option<i64>,
    ) -> u32 {
        if let Some(days) = record_retention_days {
            self.drop_expired_title_recycle_purges(days).await;
        }
        let mut recycled_purged = 0u32;
        let mut recorded = self.load_recorded_title_recycle_purges().await;
        let (recycle_bins, bins_resolved) = self.resolve_all_recycle_configs_with_libraries().await;
        recorded.set_bins_resolved(bins_resolved);
        for (media_root, config, bin_libraries) in recycle_bins {
            match self
                .purge_expired_recycle_entries(&media_root, &config, &bin_libraries, &mut recorded)
                .await
            {
                Ok(n) => recycled_purged += n,
                Err(e) => {
                    recorded.keep_libraries(&bin_libraries);
                    warn!(error = %e, media_root = %media_root, "recycle bin purge failed")
                }
            }
        }
        if !recorded.is_empty() {
            self.finish_recorded_title_recycle_purges(recorded).await;
        }
        recycled_purged
    }

    pub(crate) async fn purge_recycle_entry_after_validation(
        &self,
        media_root: &str,
        config: &crate::recycle_bin::RecycleBinConfig,
        entry: &crate::recycle_bin::CommittedRecycleEntry,
        actor: impl Into<DomainEventActor>,
        upgrades: &mut UpgradePurgeContext,
        warnings: &mut RecyclePurgeWarnings,
    ) -> AppResult<bool> {
        let actor = actor.into();
        if let Err(reason) = self
            .validate_recycle_entry_before_permanent_delete(&entry.manifest, upgrades)
            .await
        {
            if warnings.admit() {
                warn!(
                    media_root = %media_root,
                    path = %entry.entry_dir.display(),
                    reason = %reason,
                    "quarantining recycle entry that failed purge validation"
                );
            }
            if let Err(error) =
                crate::recycle_bin::quarantine_entry(&entry.entry_dir, &entry.manifest, &reason)
                    .await
                && warnings.admit()
            {
                warn!(
                    media_root = %media_root,
                    path = %entry.entry_dir.display(),
                    error = %error,
                    "failed to quarantine unsafe recycle entry"
                );
            }
            return Ok(false);
        }

        let purged = crate::recycle_bin::purge_committed_entry(config, entry).await?;
        if purged {
            self.record_recycle_entry_purged_event(actor, &entry.manifest)
                .await;
        }
        Ok(purged)
    }

    pub(crate) async fn record_recycle_entry_purged_event(
        &self,
        actor: DomainEventActor,
        manifest: &crate::recycle_bin::RecycleManifest,
    ) {
        let Some(title_id) = manifest.title_id.as_deref() else {
            return;
        };
        let title = match self.services.catalog.titles.get_by_id(title_id).await {
            Ok(Some(title)) => title,
            Ok(None) => return,
            Err(error) => {
                warn!(
                    title_id = %title_id,
                    error = %error,
                    "recycle entry purged but title could not be loaded for audit event"
                );
                return;
            }
        };
        let event = new_title_domain_event(
            actor,
            &title,
            scryer_domain::DomainEventPayload::MediaFileDeleted(
                scryer_domain::MediaFileDeletedEventData {
                    title: title_context_snapshot(&title),
                    media_updates: vec![deleted_media_update(manifest.original_path.clone())],
                    file_id: manifest.original_file_id.clone(),
                    reason: Self::purged_recycle_reason(manifest),
                    episode_ids: Vec::new(),
                    profile_slot: manifest
                        .media_row
                        .as_ref()
                        .map(|row| row.profile_slot.clone())
                        .unwrap_or_default(),
                },
            ),
        );
        if let Err(error) = self.append_domain_event(event).await {
            warn!(
                title_id = %title_id,
                error = %error,
                "recycle entry purged but audit event could not be recorded"
            );
        }
    }

    /// Why a recycled entry was purged, preserving the reason it was recycled.
    ///
    /// A copy recycled because an upgrade replaced it is still an upgrade
    /// cleanup as far as subscribers are concerned: "File Deleted for Upgrade"
    /// is the toggle that describes it, and a subscriber to plain deletions did
    /// not ask about it. Discarding that origin here is what made every purge
    /// arrive as an ordinary deletion.
    ///
    /// Quarantined entries carry their original reason with a `; quarantine: …`
    /// suffix, so compare against the reason itself rather than the whole
    /// string.
    fn purged_recycle_reason(
        manifest: &crate::recycle_bin::RecycleManifest,
    ) -> scryer_domain::MediaFileDeletedReason {
        if manifest.recycled_reason() == "upgrade_replaced" {
            scryer_domain::MediaFileDeletedReason::RecycleBinPurgedAfterUpgrade
        } else {
            scryer_domain::MediaFileDeletedReason::RecycleBinPurged
        }
    }

    async fn validate_recycle_entry_before_permanent_delete(
        &self,
        manifest: &crate::recycle_bin::RecycleManifest,
        upgrades: &mut UpgradePurgeContext,
    ) -> Result<(), String> {
        if manifest.recycled_reason() != "upgrade_replaced" {
            return Ok(());
        }

        let title_id = manifest
            .title_id
            .as_deref()
            .ok_or_else(|| "missing title id".to_string())?;
        let original_file_id = manifest
            .original_file_id
            .as_deref()
            .ok_or_else(|| "missing original media file id".to_string())?;
        let media_root = manifest
            .media_root
            .as_deref()
            .ok_or_else(|| "missing media root".to_string())?;
        if media_root.trim().is_empty() {
            return Err("missing media root".to_string());
        }
        let media_root_path = crate::stored_paths::stored_path_to_path_buf(media_root);
        let original_path = crate::stored_paths::stored_path_to_path_buf(&manifest.original_path);
        if !crate::recycle_bin::path_is_under_configured_root(&original_path, &media_root_path) {
            return Err(format!(
                "original path is outside manifest media root: original={} root={}",
                manifest.original_path, media_root
            ));
        }

        if self
            .upgrade_purge_row(upgrades, original_file_id)
            .await?
            .is_some()
        {
            return Err("original media file row is still active".to_string());
        }
        if let Some(active_at_original_path) = self
            .services
            .library
            .media_files
            .get_media_file_by_path(&manifest.original_path)
            .await
            .map_err(|error| error.to_string())?
            && (active_at_original_path.id == original_file_id
                || active_at_original_path.title_id != title_id)
        {
            return Err(format!(
                "original path is active for a different media file: {}",
                active_at_original_path.id
            ));
        }

        let (live_file_id, live_path) = self
            .recycled_unit_live_file(
                upgrades,
                manifest,
                title_id,
                original_file_id,
                &media_root_path,
            )
            .await?;
        let live_path_buf = crate::stored_paths::stored_path_to_path_buf(&live_path);
        if !crate::recycle_bin::path_is_under_configured_root(&live_path_buf, &media_root_path) {
            return Err(format!(
                "replacement path is outside manifest media root: replacement={} root={}",
                live_path, media_root
            ));
        }
        if !library_file_path_is_live(&live_path_buf) {
            return Err(format!(
                "replacement path is a recycled or staged file, not a library file: {live_path}"
            ));
        }
        // The pass shares what it learned about the chain, but the file that
        // proves this entry redundant is read again for this entry alone, just
        // before the purge, so a file removed earlier in a long pass is seen.
        let live_row = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&live_file_id)
            .await
            .map_err(|error| error.to_string())?;
        match live_row {
            Some(row) if row.title_id == title_id && row.file_path == live_path => {}
            Some(_) => {
                return Err(format!(
                    "replacement media file changed during the purge pass: {live_file_id}"
                ));
            }
            None => {
                return Err(format!(
                    "replacement media file row is gone: {live_file_id}"
                ));
            }
        }
        if !live_file_exists(&live_path_buf).await {
            return Err(format!(
                "replacement media file does not exist on disk: {live_path}"
            ));
        }

        Ok(())
    }

    /// The media file row `file_id` names, read once per purge pass.
    async fn upgrade_purge_row(
        &self,
        upgrades: &mut UpgradePurgeContext,
        file_id: &str,
    ) -> Result<Option<crate::TitleMediaFile>, String> {
        if let Some(row) = upgrades.rows.get(file_id) {
            return Ok(row.clone());
        }
        let row = self
            .services
            .library
            .media_files
            .get_media_file_by_id(file_id)
            .await
            .map_err(|error| error.to_string())?;
        upgrades.rows.insert(file_id.to_string(), row.clone());
        Ok(row)
    }

    /// The id and catalog path of the library file that now covers what an
    /// upgrade-recycled file covered, narrowest evidence first:
    ///
    /// 1. the replacement row the manifest names, wherever it now lives, so a
    ///    rename or move of the replacement is followed;
    /// 2. when the manifest records the episodes the file covered, a live
    ///    primary file of the title covering all of them;
    /// 3. for a movie, its newest live primary file;
    /// 4. for an episode entry that records no episodes, the replacement chain
    ///    the bin's own entries record, followed to a row that still exists.
    ///
    /// Anything else is refused.
    async fn recycled_unit_live_file(
        &self,
        upgrades: &mut UpgradePurgeContext,
        manifest: &crate::recycle_bin::RecycleManifest,
        title_id: &str,
        original_file_id: &str,
        media_root_path: &Path,
    ) -> Result<(String, String), String> {
        let replacement_file_id = manifest
            .replacement_file_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty());
        if let Some(replacement_file_id) = replacement_file_id
            && let Some(replacement) = self
                .upgrade_purge_row(upgrades, replacement_file_id)
                .await?
        {
            if replacement.title_id != title_id {
                return Err(format!(
                    "replacement title mismatch: manifest={} db={}",
                    title_id, replacement.title_id
                ));
            }
            return Ok((replacement.id, replacement.file_path));
        }

        if let Some(episode_ids) = manifest
            .episode_ids
            .as_ref()
            .filter(|episode_ids| !episode_ids.is_empty())
        {
            return self
                .live_primary_covering_episodes(
                    upgrades,
                    title_id,
                    episode_ids,
                    original_file_id,
                    media_root_path,
                )
                .await;
        }

        let facet = match upgrades.facets.get(title_id) {
            Some(facet) => facet.clone(),
            None => {
                let facet = self
                    .services
                    .catalog
                    .titles
                    .get_by_id(title_id)
                    .await
                    .map_err(|error| error.to_string())?
                    .map(|title| title.facet);
                upgrades.facets.insert(title_id.to_string(), facet.clone());
                facet
            }
        };
        let facet = facet.ok_or_else(|| {
            "replacement media file row is missing and the title is gone".to_string()
        })?;
        if crate::facet_definition(&facet).title_files == crate::TitleFiles::OnePrimary {
            return self
                .newest_live_movie_file(upgrades, title_id, original_file_id, media_root_path)
                .await;
        }

        let replacement_file_id = replacement_file_id.ok_or_else(|| {
            "replacement media file row is missing and the entry records neither its replacement nor the episodes it covered"
                .to_string()
        })?;
        let terminal = self
            .resolve_upgrade_chain(upgrades, title_id, replacement_file_id)
            .await?;
        Ok((terminal.id, terminal.file_path))
    }

    /// A live primary file of `title_id` covering every one of `episode_ids`,
    /// under the media root and not the recycled file. When several do, the
    /// newest is chosen, then the lowest id.
    async fn live_primary_covering_episodes(
        &self,
        upgrades: &mut UpgradePurgeContext,
        title_id: &str,
        episode_ids: &[String],
        original_file_id: &str,
        media_root_path: &Path,
    ) -> Result<(String, String), String> {
        let key = (title_id.to_string(), episode_ids.to_vec());
        if !upgrades.episode_files.contains_key(&key) {
            let files = self
                .services
                .library
                .media_files
                .list_live_media_files_for_episode_ids(title_id, episode_ids)
                .await
                .map_err(|error| error.to_string())?;
            upgrades.episode_files.insert(key.clone(), files);
        }
        upgrades.episode_files[&key]
            .iter()
            .filter(|file| {
                file.title_role.is_primary()
                    && file.media_file.title_id == title_id
                    && file.media_file.id != original_file_id
                    && episode_ids
                        .iter()
                        .all(|episode_id| file.primary_episode_ids.contains(episode_id))
                    && crate::recycle_bin::path_is_under_configured_root(
                        &crate::stored_paths::stored_path_to_path_buf(&file.media_file.file_path),
                        media_root_path,
                    )
            })
            .max_by(|left, right| {
                left.media_file
                    .created_at
                    .cmp(&right.media_file.created_at)
                    .then_with(|| right.media_file.id.cmp(&left.media_file.id))
            })
            .map(|file| (file.media_file.id.clone(), file.media_file.file_path.clone()))
            .ok_or_else(|| {
                "replacement media file row is missing and no live primary file covers the episodes the entry covered"
                    .to_string()
            })
    }

    /// The newest live primary file of a movie under the media root that is
    /// not the recycled file.
    async fn newest_live_movie_file(
        &self,
        upgrades: &mut UpgradePurgeContext,
        title_id: &str,
        original_file_id: &str,
        media_root_path: &Path,
    ) -> Result<(String, String), String> {
        if !upgrades.movie_files.contains_key(title_id) {
            let files = self
                .services
                .library
                .media_files
                .list_primary_file_cutoffs_for_title(title_id)
                .await
                .map_err(|error| error.to_string())?;
            upgrades.movie_files.insert(title_id.to_string(), files);
        }
        upgrades.movie_files[title_id]
            .iter()
            .find(|file| {
                file.id != original_file_id
                    && crate::recycle_bin::path_is_under_configured_root(
                        &crate::stored_paths::stored_path_to_path_buf(&file.file_path),
                        media_root_path,
                    )
            })
            .map(|file| (file.id.clone(), file.file_path.clone()))
            .ok_or_else(|| {
                "replacement media file row is missing and the movie has no live primary file"
                    .to_string()
            })
    }

    /// Follows the upgrades the bin's entries record from `start`, a file
    /// whose row is gone, to the first file whose row still exists. Each step
    /// must be recorded by exactly one upgrade of `title_id`; a missing or
    /// ambiguous step, a step of another title, a loop, or a terminal row of
    /// another title is refused. Every file on the walk keeps the outcome, so
    /// one pass walks each chain once however many of its entries it purges.
    async fn resolve_upgrade_chain(
        &self,
        upgrades: &mut UpgradePurgeContext,
        title_id: &str,
        start: &str,
    ) -> Result<crate::TitleMediaFile, String> {
        upgrades.ensure_links().await?;
        let mut walked: Vec<String> = Vec::new();
        let mut visited: HashSet<String> = HashSet::new();
        let mut current = start.to_string();
        let outcome: Result<String, String> = loop {
            if let Some(known) = upgrades
                .chains
                .get(&(title_id.to_string(), current.clone()))
            {
                break known.clone();
            }
            if !visited.insert(current.clone()) {
                break Err(format!("replacement chain loops at media file {current}"));
            }
            walked.push(current.clone());
            if let Some(row) = self.upgrade_purge_row(upgrades, &current).await? {
                if row.title_id != title_id {
                    break Err(format!(
                        "replacement chain ends at a media file of another title: {}",
                        row.id
                    ));
                }
                break Ok(row.id);
            }
            match upgrades.links().step(&current) {
                crate::recycle_bin::UpgradeLinkStep::Missing => {
                    break Err(format!(
                        "replacement chain breaks: no recycle entry records what replaced media file {current}"
                    ));
                }
                crate::recycle_bin::UpgradeLinkStep::Ambiguous => {
                    break Err(format!(
                        "replacement chain breaks: recycle entries disagree on what replaced media file {current}"
                    ));
                }
                crate::recycle_bin::UpgradeLinkStep::Link(link) => {
                    if link.title_id != title_id {
                        break Err(format!(
                            "replacement chain crosses to another title at media file {current}"
                        ));
                    }
                    current = link.replacement_file_id.clone();
                }
            }
        };
        for file_id in walked {
            upgrades
                .chains
                .insert((title_id.to_string(), file_id), outcome.clone());
        }
        let terminal_id = outcome?;
        self.upgrade_purge_row(upgrades, &terminal_id)
            .await?
            .ok_or_else(|| format!("replacement chain ends at a missing media file: {terminal_id}"))
    }

    pub async fn run_housekeeping(&self, actor: &User) -> AppResult<HousekeepingReport> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageSystemSettings)
            .await?;
        self.run_scheduled_housekeeping().await
    }

    pub(crate) async fn run_scheduled_housekeeping(&self) -> AppResult<HousekeepingReport> {
        self.run_scheduled_housekeeping_until(None).await
    }

    /// Housekeeping that stops early when `stop` is cancelled. It stops only
    /// between whole steps, and between files of the orphan sweep, so every
    /// step it began has finished the way it would have without a cancel. A
    /// stopped pass returns the report of the steps it finished.
    pub(crate) async fn run_scheduled_housekeeping_until(
        &self,
        stop: Option<&tokio_util::sync::CancellationToken>,
    ) -> AppResult<HousekeepingReport> {
        let stopped = || stop.is_some_and(|stop| stop.is_cancelled());
        info!("starting housekeeping");
        let mut report = HousekeepingReport {
            orphaned_media_files: 0,
            stale_release_decisions: 0,
            stale_release_attempts: 0,
            stale_indexer_errors: 0,
            stale_history_events: 0,
            stale_history_records: 0,
            expired_pending_imports: 0,
            staged_nzb_artifacts_pruned: 0,
            recycled_purged: 0,
            recycled_pending_reconciled: 0,
            discovery_pruned_runs: 0,
            title_image_blobs_pruned: 0,
            ran_at: String::new(),
        };
        let orphaned_media_files = {
            let _same_path_upgrade_guard = self
                .runtime
                .imports
                .same_path_upgrade_guard_lock
                .lock()
                .await;
            match crate::import::upgrade::reconcile_same_path_upgrade_guards_locked(self).await {
                Ok(reconciled) if reconciled > 0 => {
                    info!(reconciled, "reconciled same-path upgrade guards")
                }
                Ok(_) => {}
                Err(error) => warn!(
                    error = %error,
                    "failed to reconcile same-path upgrade guards"
                ),
            }

            let protected_upgrade_file_ids =
                match crate::import::upgrade::same_path_upgrade_guard_media_file_ids_locked(self)
                    .await
                {
                    Ok(ids) => ids,
                    Err(error) => {
                        warn!(
                            error = %error,
                            "failed to collect same-path upgrade guard protected media files"
                        );
                        HashSet::new()
                    }
                };

            // 1. Orphaned media files (file_path no longer exists on disk).
            // Root availability is checked before probing the file path so a
            // disconnected media root cannot make every row look orphaned.
            let all_files = self
                .services
                .workflow
                .housekeeping
                .list_media_files_with_roots()
                .await?;
            let mut orphaned_media_files = 0u32;
            let mut unprobed = all_files
                .into_iter()
                .filter(|media_file| {
                    !protected_upgrade_file_ids.contains(&media_file.media_file_id)
                })
                .collect::<std::collections::VecDeque<_>>();
            let mut root_checks = OrphanSweepRootChecks::new();
            while !unprobed.is_empty() {
                if stop.is_some_and(|stop| stop.is_cancelled()) {
                    break;
                }
                // The probes are blocking filesystem calls, so they run off the
                // runtime. Each blocking pass stops at the first orphan it
                // finds, so every row is still removed straight after its own
                // file probe. A root's availability is proven once per window
                // of rows and re-proven when the next window starts.
                let (rest, checks, orphan) = tokio::task::spawn_blocking(move || {
                    let orphan = next_orphan_media_file(
                        &mut unprobed,
                        ORPHAN_SWEEP_PROBES_PER_PASS,
                        &mut root_checks,
                    );
                    (unprobed, root_checks, orphan)
                })
                .await
                .map_err(|error| {
                    AppError::Repository(format!("orphan media-file probe task failed: {error}"))
                })?;
                unprobed = rest;
                root_checks = checks;
                let Some(media_file) = orphan else {
                    continue;
                };

                if let Err(error) = self
                    .delete_media_file_record_with_dependents(&media_file.media_file_id)
                    .await
                {
                    warn!(
                        error = %error,
                        file_id = %media_file.media_file_id,
                        "skipping orphan media-file cleanup because row cleanup failed"
                    );
                    continue;
                }
                orphaned_media_files = orphaned_media_files.saturating_add(1);
            }
            orphaned_media_files
        };
        report.orphaned_media_files = orphaned_media_files;
        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }

        let general_settings = self.general_settings().await?;
        let history_retention_days = general_settings.history_retention_days as i64;
        let user_facing_domain_event_types = user_facing_domain_event_types();
        let operational_domain_event_types = operational_domain_event_types();

        let stale_workflow_operations = self
            .services
            .workflow
            .housekeeping
            .delete_stale_workflow_operations(
                WORKFLOW_COMPLETED_RETENTION_DAYS,
                WORKFLOW_WARNING_FAILED_RETENTION_DAYS,
            )
            .await?;
        if let Err(error) = self.prune_arr_compat_queue_ids().await {
            tracing::warn!(%error, "dropping compatibility ids of finished downloads failed");
        }
        let stale_release_decisions = self
            .services
            .workflow
            .housekeeping
            .delete_release_decisions_older_than(RELEASE_DECISION_RETENTION_DAYS)
            .await?;
        let stale_release_attempts = self
            .services
            .workflow
            .housekeeping
            .delete_release_attempts_older_than(RELEASE_ATTEMPT_RETENTION_DAYS)
            .await?;
        let stale_indexer_errors = self
            .services
            .integrations
            .indexer_errors
            .delete_older_than(
                self.runtime.environment.now()
                    - chrono::Duration::days(INDEXER_ERROR_RETENTION_DAYS),
            )
            .await?;
        let stale_list_sync_runs = self
            .services
            .lists
            .subscriptions
            .delete_sync_runs_older_than(
                self.runtime.environment.now()
                    - chrono::Duration::days(LIST_SYNC_RUN_RETENTION_DAYS),
            )
            .await?;
        report.stale_release_decisions = stale_release_decisions;
        report.stale_release_attempts = stale_release_attempts;
        report.stale_indexer_errors = stale_indexer_errors;
        report.stale_history_records = stale_release_decisions
            + stale_workflow_operations
            + stale_release_attempts
            + stale_list_sync_runs;

        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }
        let preflight_traces_purged = self.purge_preflight_request_rule_traces().await;
        self.purge_expired_transcode_worker_enrolments().await;
        self.expire_optical_imports().await;
        self.purge_ended_transcode_jobs(
            general_settings.keep_history_forever,
            history_retention_days,
        )
        .await;
        let superseded_traces_purged = self.purge_superseded_request_rule_traces().await;
        let staged_request_metadata_purged =
            self.purge_stale_staged_request_metadata(Utc::now()).await;

        // Before the import history goes, so an import expired now is kept
        // as history for a full retention period.
        if !general_settings.keep_history_forever {
            report.expired_pending_imports = self
                .expire_untracked_pending_imports(history_retention_days)
                .await?;
        }

        let (
            stale_history_events,
            stale_domain_events,
            stale_download_import_artifacts,
            stale_import_history,
            stale_download_queue_deletes,
            stale_rule_set_history,
            stale_lifecycle_evaluation_runs,
            stale_held_action_runs,
        ) = if general_settings.keep_history_forever {
            (0, 0, 0, 0, 0, 0, 0, 0)
        } else {
            (
                self.services
                    .workflow
                    .housekeeping
                    .delete_history_events_older_than(history_retention_days)
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_domain_events_older_than_for_types(
                        history_retention_days,
                        &user_facing_domain_event_types,
                    )
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_download_import_artifacts_older_than(history_retention_days)
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_terminal_imports_older_than(history_retention_days)
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_terminal_download_queue_commands_older_than(
                        DOWNLOAD_DELETE_RETENTION_DAYS,
                    )
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_rule_set_history_older_than(history_retention_days)
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_lifecycle_evaluation_runs_older_than(history_retention_days)
                    .await?,
                self.services
                    .workflow
                    .housekeeping
                    .delete_held_lifecycle_action_runs_older_than(history_retention_days)
                    .await?,
            )
        };
        let stale_operational_domain_events = self
            .services
            .workflow
            .housekeeping
            .delete_domain_events_older_than_for_types(
                OPERATIONAL_DOMAIN_EVENT_RETENTION_DAYS,
                &operational_domain_event_types,
            )
            .await?;
        let stale_acquisition_telemetry = self
            .services
            .workflow
            .housekeeping
            .delete_domain_events_older_than_for_types(
                ACQUISITION_TELEMETRY_RETENTION_DAYS,
                &acquisition_telemetry_domain_event_types(),
            )
            .await?;

        let stale_history_records = stale_release_decisions
            + stale_workflow_operations
            + stale_release_attempts
            + stale_operational_domain_events
            + stale_acquisition_telemetry
            + stale_history_events
            + stale_domain_events
            + stale_download_import_artifacts
            + stale_import_history
            + stale_download_queue_deletes
            + stale_rule_set_history
            + stale_lifecycle_evaluation_runs
            + stale_held_action_runs
            + stale_list_sync_runs;
        report.stale_history_events = stale_history_events;
        report.stale_history_records = stale_history_records;

        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }
        // 3. Stale staged NZB artifacts (> 1 hour old)
        let now = self.runtime.environment.now();
        let staged_nzb_artifacts_pruned = self
            .services
            .workflow
            .staged_nzb_store
            .prune_staged_nzbs_older_than(now - chrono::Duration::hours(1))
            .await?;
        report.staged_nzb_artifacts_pruned = staged_nzb_artifacts_pruned;

        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }
        // 4. Purge expired recycle bin entries, and the entries of deleted
        // titles (per media root)
        let recycled_purged = self
            .purge_recycle_bins_with_record_retention(recycle_purge_record_retention_days(
                &general_settings,
            ))
            .await;

        // 5. Commit stale pending recycle entries orphaned by interrupted move
        // transactions, and settle unfinished file swaps (per media root). This deliberately runs after the
        // expiry purge: an entry committed here stays restorable for at least
        // one housekeeping interval before any sweep can expire it.
        let mut recycled_pending_reconciled = 0u32;
        for (media_root, config) in self.resolve_all_recycle_configs().await {
            match crate::recycle_bin::reconcile_stale_pending_entries(&config).await {
                Ok(n) => recycled_pending_reconciled += n,
                Err(e) => info!(
                    error = %e,
                    media_root = %media_root,
                    "recycle bin pending reconciliation failed"
                ),
            }
        }
        report.recycled_purged = recycled_purged;
        report.recycled_pending_reconciled = recycled_pending_reconciled;

        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }
        // 6. Discovery history retention.
        let discovery_pruned_runs = match self
            .services
            .library
            .discovery
            .prune_discovery_history(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                DISCOVERY_SUCCESSFUL_GENERATIONS_TO_RETAIN,
                now - chrono::Duration::days(DISCOVERY_DIAGNOSTIC_RETENTION_DAYS),
            )
            .await
        {
            Ok(report) => report.runs_deleted as u32,
            Err(error) => {
                warn!(
                    error = %error,
                    "failed to prune discovery history during housekeeping"
                );
                0
            }
        };
        report.discovery_pruned_runs = discovery_pruned_runs;

        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }
        // 7. Archive workspaces: downloads no longer tracked settle, settled
        // downloads' workspaces go, and so do orphaned and stale ones.
        let workspaces =
            crate::import::archive_extraction::archive_workspace_housekeeping(self).await;
        if workspaces != Default::default() {
            info!(
                untracked_settled = workspaces.untracked_settled,
                settled_removed = workspaces.settled.removed,
                settled_left_foreign = workspaces.settled.left_foreign,
                settled_deferred = workspaces.settled.deferred,
                orphans_removed = workspaces.orphans.removed,
                orphans_waiting = workspaces.orphans.waiting,
                unmarked = workspaces.orphans.unmarked,
                pass_workspaces_removed = workspaces.pass_workspaces_removed,
                noted_pass_workspaces_removed = workspaces.noted_pass_workspaces_removed,
                "archive workspace upkeep"
            );
        }

        // 8. Poster masters and rendered copies of titles whose library had
        // overlays turned off, once nothing needs them.
        if let Some(overlays) = self.poster_overlays()
            && let Err(error) = overlays.purge_marked_posters().await
        {
            warn!(
                error = %error,
                "failed to remove unused poster overlay files during housekeeping"
            );
        }
        // Episode masters and their copies in libraries whose episode
        // overlays were turned off.
        if let Some(overlays) = self.poster_overlays()
            && let Err(error) = overlays.purge_marked_episode_masters().await
        {
            warn!(
                error = %error,
                "failed to remove unused episode overlay files during housekeeping"
            );
        }

        // 9. Image blobs no title image variant uses any more. A blob and the
        // variant that uses it are stored in one transaction, so a blob seen
        // without one is unused, however new it is. Artwork writes wait for
        // one batch at a time.
        let mut after: Option<String> = None;
        loop {
            let batch = {
                let _title_image_maintenance_guard = self
                    .runtime
                    .catalog
                    .title_image_maintenance_lock
                    .write()
                    .await;
                self.services
                    .workflow
                    .housekeeping
                    .prune_unreferenced_title_image_blobs(
                        after.as_deref(),
                        TITLE_IMAGE_BLOB_GC_BATCH_SIZE,
                    )
                    .await?
            };
            report.title_image_blobs_pruned =
                report.title_image_blobs_pruned.saturating_add(batch.pruned);
            if batch.next_after.is_none() || stopped() {
                break;
            }
            after = batch.next_after;
        }

        if stopped() {
            return Ok(self.stopped_housekeeping_report(report));
        }
        self.services
            .workflow
            .housekeeping
            .run_database_maintenance()
            .await?;

        report.ran_at = self.runtime.environment.now().to_rfc3339();

        info!(
            orphaned_media_files,
            stale_release_decisions,
            stale_release_attempts,
            stale_workflow_operations,
            stale_indexer_errors,
            stale_history_events,
            stale_operational_domain_events,
            stale_domain_events,
            stale_download_import_artifacts,
            stale_import_history,
            stale_download_queue_deletes,
            stale_rule_set_history,
            stale_list_sync_runs,
            preflight_traces_purged,
            superseded_traces_purged,
            staged_request_metadata_purged,
            stale_history_records,
            expired_pending_imports = report.expired_pending_imports,
            staged_nzb_artifacts_pruned,
            recycled_purged,
            recycled_pending_reconciled,
            discovery_pruned_runs,
            title_image_blobs_pruned = report.title_image_blobs_pruned,
            "housekeeping completed"
        );

        Ok(report)
    }

    /// The report of a housekeeping pass a cancel stopped: the counts of the
    /// steps it finished.
    fn stopped_housekeeping_report(&self, mut report: HousekeepingReport) -> HousekeepingReport {
        report.ran_at = self.runtime.environment.now().to_rfc3339();
        info!(
            orphaned_media_files = report.orphaned_media_files,
            stale_history_records = report.stale_history_records,
            expired_pending_imports = report.expired_pending_imports,
            staged_nzb_artifacts_pruned = report.staged_nzb_artifacts_pruned,
            recycled_purged = report.recycled_purged,
            discovery_pruned_runs = report.discovery_pruned_runs,
            title_image_blobs_pruned = report.title_image_blobs_pruned,
            "housekeeping stopped by a cancel"
        );
        report
    }

    /// Remove the request rule traces older builds wrote for every pre-flight
    /// preview. They explain no request, so they are junk rather than
    /// history and go whatever the history retention says. Each batch is its
    /// own transaction; a batch that finds none ends the pass without a write.
    pub(crate) async fn purge_preflight_request_rule_traces(&self) -> usize {
        let store = &self.services.customization.request_rule_decisions;
        let mut purged = 0usize;
        for _ in 0..PREFLIGHT_TRACE_PURGE_MAX_BATCHES {
            match store
                .delete_preflight_traces(PREFLIGHT_TRACE_PURGE_BATCH_SIZE)
                .await
            {
                Ok(removed) => {
                    purged = purged.saturating_add(removed);
                    if removed < PREFLIGHT_TRACE_PURGE_BATCH_SIZE {
                        break;
                    }
                }
                Err(error) => {
                    warn!(%error, "failed to remove pre-flight request rule traces");
                    break;
                }
            }
        }
        purged
    }

    /// Keep each request rule set's newest traces, and the newest traces no
    /// rule set voted in, and remove the rest. A
    /// trace explains one decision on the request page and in the recent
    /// decisions list; nothing decides from it. A batch that finds none ends
    /// the pass without a write.
    pub(crate) async fn purge_superseded_request_rule_traces(&self) -> usize {
        let store = &self.services.customization.request_rule_decisions;
        let mut purged = 0usize;
        for _ in 0..SUPERSEDED_TRACE_PURGE_MAX_BATCHES {
            match store
                .delete_traces_beyond_latest_per_rule_set(
                    REQUEST_RULE_TRACES_KEPT_PER_RULE_SET,
                    SUPERSEDED_TRACE_PURGE_BATCH_SIZE,
                )
                .await
            {
                Ok(removed) => {
                    purged = purged.saturating_add(removed);
                    if removed < SUPERSEDED_TRACE_PURGE_BATCH_SIZE {
                        break;
                    }
                }
                Err(error) => {
                    warn!(%error, "failed to remove superseded request rule traces");
                    break;
                }
            }
        }
        purged
    }

    /// Remove staged request metadata older than its retention. A staged
    /// record is the cached SMG answer for a subject somebody opened the
    /// request dialog on; a request row keeps its own copy, so nothing reads
    /// a record this old. Each batch is its own transaction; a batch that
    /// finds none ends the pass without a write.
    pub(crate) async fn purge_stale_staged_request_metadata(&self, now: DateTime<Utc>) -> usize {
        let store = &self.services.catalog.media_requests;
        let cutoff = now - crate::media_requests::STAGED_REQUEST_METADATA_RETENTION;
        let mut purged = 0usize;
        for _ in 0..STAGED_REQUEST_METADATA_PURGE_MAX_BATCHES {
            match store
                .delete_staged_metadata_before(cutoff, STAGED_REQUEST_METADATA_PURGE_BATCH_SIZE)
                .await
            {
                Ok(removed) => {
                    purged = purged.saturating_add(removed);
                    if removed < STAGED_REQUEST_METADATA_PURGE_BATCH_SIZE {
                        break;
                    }
                }
                Err(error) => {
                    warn!(%error, "failed to remove stale staged request metadata");
                    break;
                }
            }
        }
        purged
    }

    /// List all items across all recycle bins, sorted newest first.
    pub async fn list_recycled_items(
        &self,
        actor: &scryer_domain::User,
        library_ids: Option<Vec<String>>,
    ) -> AppResult<Vec<RecycledItem>> {
        self.require_recycle_bin_page_access(actor).await?;
        let selected_library_ids = self
            .selected_recycle_library_ids(actor, library_ids)
            .await?;
        if selected_library_ids.is_empty() {
            return Ok(Vec::new());
        }

        let roots = self.recycle_root_libraries().await?;

        let mut all_entries = Vec::new();
        let mut list_tasks = tokio::task::JoinSet::new();
        for (media_root, config) in self.resolve_all_recycle_configs().await {
            list_tasks.spawn(async move {
                let retention_days = config.retention_days;
                let entries =
                    crate::recycle_bin::list_entries(&config.for_existing_entries(), &media_root)
                        .await;
                (media_root, retention_days, entries)
            });
        }

        while let Some(result) = list_tasks.join_next().await {
            match result {
                Ok((_media_root, retention_days, Ok(entries))) => {
                    all_entries.extend(entries.into_iter().map(|entry| (entry, retention_days)));
                }
                Ok((media_root, _, Err(e))) => {
                    info!(error = %e, media_root = %media_root, "failed to list recycle entries")
                }
                Err(error) => {
                    info!(error = %error, "recycle entry list task failed")
                }
            }
        }

        let mut title_ids = all_entries
            .iter()
            .filter_map(|(entry, _)| entry.manifest.title_id.clone())
            .collect::<Vec<_>>();
        title_ids.sort();
        title_ids.dedup();
        let titles_by_id = self.recycle_entry_titles_by_id(title_ids.clone()).await?;
        // A title whose facet cannot be read is missing above but still has a
        // library, which decides who may see and purge its entries.
        title_ids.retain(|title_id| !titles_by_id.contains_key(title_id));
        let unread_title_libraries = if title_ids.is_empty() {
            HashMap::new()
        } else {
            self.services
                .catalog
                .titles
                .list_library_ids_for_titles(&title_ids)
                .await?
                .into_iter()
                .collect::<HashMap<_, _>>()
        };

        let mut items = Vec::new();
        for (entry, retention_days) in all_entries {
            let title = entry
                .manifest
                .title_id
                .as_deref()
                .and_then(|title_id| titles_by_id.get(title_id));
            let Some(library) = resolve_recycle_entry_library_with_title(
                &entry,
                &roots,
                title
                    .map(|(library_id, _, _)| library_id)
                    .or_else(|| unread_title_libraries.get(entry.manifest.title_id.as_deref()?))
                    .map(String::as_str),
            ) else {
                continue;
            };
            if selected_library_ids.contains(&library.id) {
                items.push(recycled_item_from_entry(
                    entry,
                    &library,
                    title.map(|(_, title_name, _)| title_name.clone()),
                    title
                        .filter(|(library_id, _, _)| library_id == &library.id)
                        .map(|(_, _, facet)| facet.clone()),
                    retention_days,
                ));
            }
        }

        items.sort_by(|a, b| b.recycled_at.cmp(&a.recycled_at));
        Ok(items)
    }

    /// List files due by the requested horizon (including overdue files), soonest first.
    /// Disabled or invalid recycle bins cannot schedule automatic deletion.
    pub async fn list_recycled_items_deleting_within(
        &self,
        actor: &scryer_domain::User,
        library_ids: Option<Vec<String>>,
        hours: i32,
    ) -> AppResult<Vec<RecycledItem>> {
        let items = self.list_recycled_items(actor, library_ids).await?;
        let active_roots: HashSet<String> = self
            .resolve_all_recycle_configs()
            .await
            .into_iter()
            .filter(|(_, config)| config.enabled && config.cleanup_enabled)
            .map(|(root, _)| root)
            .collect();
        let deadline =
            self.runtime.environment.now() + chrono::Duration::hours(i64::from(hours.clamp(1, 72)));
        let mut due = items
            .into_iter()
            .filter(|item| active_roots.contains(&item.media_root))
            .filter_map(|item| {
                let scheduled =
                    chrono::DateTime::parse_from_rfc3339(&item.scheduled_deletion_at).ok()?;
                (scheduled <= deadline).then_some((scheduled, item))
            })
            .collect::<Vec<_>>();
        due.sort_by(|(left_time, left), (right_time, right)| {
            left_time
                .cmp(right_time)
                .then_with(|| left.id.cmp(&right.id))
        });
        Ok(due.into_iter().map(|(_, item)| item).collect())
    }

    /// Read the acquisition/import history tied to one authorized recycle entry.
    pub async fn recycled_item_history(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
    ) -> AppResult<crate::RecycledItemHistory> {
        self.require_recycle_bin_page_access(actor).await?;
        crate::recycle_bin::validate_recycle_entry_id(entry_id)?;
        let roots = self.recycle_root_libraries().await?;
        for (media_root, config) in self.resolve_all_recycle_configs().await {
            let Some((_, manifest)) =
                crate::recycle_bin::find_entry(&config.for_existing_entries(), entry_id).await?
            else {
                continue;
            };
            let entry = crate::recycle_bin::RecycleEntry {
                entry_id: entry_id.to_string(),
                manifest,
                media_root,
            };
            let library = self
                .resolve_recycle_entry_library(&entry, &roots)
                .await?
                .ok_or_else(|| {
                    AppError::unauthorized_reason(
                        crate::JobsReason::LibraryAccessDenied,
                        "You do not have access to this library",
                    )
                })?;
            self.require_library_permission(
                actor,
                &library.id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
            // A mounted bin may belong to another catalog. Never substitute a
            // similarly named title or read events from a title that moved libraries.
            if let Some(title_id) = entry.manifest.title_id.as_deref()
                && let Some(title) = self.services.catalog.titles.get_by_id(title_id).await?
                && title.library_id == library.id
            {
                return super::recycle_history::load_summary(self, &entry.manifest, title_id).await;
            }
            return Ok(crate::RecycledItemHistory {
                records: Vec::new(),
                truncated: false,
            });
        }
        Err(AppError::not_found_reason(
            crate::JobsReason::RecycleEntryNotFound,
            format!("recycle entry {entry_id}"),
        ))
    }

    async fn recycle_entry_titles_by_id(
        &self,
        mut title_ids: Vec<String>,
    ) -> AppResult<HashMap<String, (String, String, scryer_domain::MediaFacet)>> {
        const MAX_CONCURRENT_TITLE_LOOKUPS: usize = 16;

        title_ids.sort();
        title_ids.dedup();
        let mut remaining_ids = title_ids.into_iter();
        let mut lookups = tokio::task::JoinSet::new();
        let mut titles_by_id = HashMap::new();

        for _ in 0..MAX_CONCURRENT_TITLE_LOOKUPS {
            let Some(title_id) = remaining_ids.next() else {
                break;
            };
            let titles = self.services.catalog.titles.clone();
            lookups.spawn(async move {
                let title = titles.get_by_id(&title_id).await;
                (title_id, title)
            });
        }

        while let Some(result) = lookups.join_next().await {
            let (title_id, title) = result.map_err(|error| {
                AppError::Repository(format!("recycle-bin title lookup task failed: {error}"))
            })?;
            if let Some(title) = title? {
                titles_by_id.insert(title_id, (title.library_id, title.name, title.facet));
            }

            if let Some(next_title_id) = remaining_ids.next() {
                let titles = self.services.catalog.titles.clone();
                lookups.spawn(async move {
                    let title = titles.get_by_id(&next_title_id).await;
                    (next_title_id, title)
                });
            }
        }

        Ok(titles_by_id)
    }

    pub async fn start_restore_recycled_item_job(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
        clear_bad_file: bool,
    ) -> AppResult<RestoreRecycledItemJobAccepted> {
        let guard_key = format!("recycle-entry:{entry_id}");
        let restore_guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&guard_key)
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::JobsReason::RecycleRestoreAlreadyRunning,
                    format!("a recycle restore is already running for {entry_id}"),
                )
            })?;
        let context = self.resolve_restore_recycled_item(actor, entry_id).await?;
        let library_id = context.library_id.clone();
        let clear_entry = self
            .require_restore_bad_file_confirmation(
                actor,
                &context,
                clear_bad_file,
                &mut RestoreBadFileIdentities::new(),
            )
            .await?;

        let actor_event = DomainEventActor::from(actor);
        // Not cancellable: a restore moves files back, and stopping partway can leave less consistent state than finishing.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::RecycleBinRestore,
                    JobTriggerSource::Manual,
                    actor_event.clone(),
                )
                .operation_type(format!("recycle_bin_restore:{library_id}:{entry_id}"))
                .owner(Some(actor.id.clone()))
                .progress_json(Some(
                    serde_json::json!({
                        "status": JobRunStatus::Running.as_str(),
                        "phase": "queued",
                        "entryId": entry_id,
                    })
                    .to_string(),
                )),
            )
            .await?;
        let job_run = self.registered_run_payload(&handle).await;
        let run = handle.record().clone();
        // The job ends its own run. One stopped before that stays open for
        // the next start to end, as before.
        handle.release();

        let app = self.clone();
        let actor = actor.clone();
        let entry_id = entry_id.to_string();
        self.restore_coordinator().spawn_task(async move {
            app.run_restore_recycled_item_job(
                run,
                actor_event,
                actor,
                entry_id,
                clear_entry,
                restore_guard,
            )
            .await;
        });

        Ok(RestoreRecycledItemJobAccepted { job_run })
    }

    pub async fn preview_restore_recycled_items(
        &self,
        actor: &scryer_domain::User,
        entry_ids: Vec<String>,
    ) -> AppResult<crate::RecycleRestorePreview> {
        let entry_ids = normalize_recycle_batch_ids(entry_ids)?;
        let mut items = Vec::with_capacity(entry_ids.len());
        let mut fingerprint_parts = Vec::with_capacity(entry_ids.len());
        let mut identities = RestoreBadFileIdentities::new();
        for entry_id in entry_ids {
            let context = self.resolve_restore_recycled_item(actor, &entry_id).await?;
            let original_path = context.restore_destination.clone();
            let target_state = restore_target_fingerprint(restore_target(&original_path).await?);
            let bad_file_entry_id = self
                .restore_bad_file_match(&context, &mut identities)
                .await?;
            fingerprint_parts.push(format!(
                "{}:{}:{}",
                entry_id,
                crate::stored_paths::path_to_stored_string(&original_path),
                target_state
            ));
            items.push(crate::RecycleRestorePreviewItem {
                id: entry_id,
                original_path: context.manifest.original_path,
                destination_path: crate::stored_paths::path_to_stored_string(&original_path),
                destination_occupied: target_state != "missing",
                bad_file_entry_id,
            });
        }
        Ok(crate::RecycleRestorePreview {
            fingerprint: fingerprint_parts.join("\n"),
            items,
        })
    }

    pub async fn start_restore_recycled_items_job(
        &self,
        actor: &scryer_domain::User,
        entry_ids: Vec<String>,
        conflict_policy: crate::RecycleRestoreConflictPolicy,
        preview_fingerprint: &str,
        clear_bad_files: bool,
    ) -> AppResult<crate::RecycleBinBatchJobAccepted> {
        let entry_ids = normalize_recycle_batch_ids(entry_ids)?;
        let mut guards = self.acquire_recycle_entry_guards(&entry_ids).await?;

        let mut fingerprint_parts = Vec::with_capacity(entry_ids.len());
        let mut destination_keys = HashSet::new();
        let mut expected_target_states = HashMap::with_capacity(entry_ids.len());
        let mut clear_entries = HashMap::new();
        let mut library_ids = HashSet::new();
        let mut identities = RestoreBadFileIdentities::new();
        for entry_id in &entry_ids {
            let context = self.resolve_restore_recycled_item(actor, entry_id).await?;
            if let Some(clear_entry) = self
                .require_restore_bad_file_confirmation(
                    actor,
                    &context,
                    clear_bad_files,
                    &mut identities,
                )
                .await?
            {
                clear_entries.insert(entry_id.clone(), clear_entry);
            }
            let original_path = context.restore_destination.clone();
            let target = restore_target(&original_path).await?;
            let target_state = restore_target_fingerprint(target);
            if conflict_policy == crate::RecycleRestoreConflictPolicy::ReplaceExisting {
                validate_replace_existing_restore_target(
                    &original_path,
                    target,
                    &context.recycle_config,
                )?;
            }
            fingerprint_parts.push(format!(
                "{}:{}:{}",
                entry_id,
                crate::stored_paths::path_to_stored_string(&original_path),
                target_state
            ));
            if !destination_keys.insert(format!(
                "recycle-destination:{}",
                crate::stored_paths::path_to_stored_string(&original_path)
            )) {
                return Err(AppError::validation_refused(
                    crate::JobsReason::SelectedRecycleEntriesCannotShareSameRestoreDestination,
                    "selected recycle entries cannot share the same restore destination"
                        .to_string(),
                ));
            }
            expected_target_states.insert(entry_id.clone(), target_state);
            library_ids.insert(context.library_id);
        }
        let fingerprint = fingerprint_parts.join("\n");
        if preview_fingerprint != fingerprint {
            return Err(AppError::validation_refused(
                crate::JobsReason::RecycleRestorePreviewStale,
                "recycle restore preview is stale; review the conflict choice again".to_string(),
            ));
        }

        let mut destination_keys = destination_keys.into_iter().collect::<Vec<_>>();
        destination_keys.sort();
        for guard_key in destination_keys {
            let guard = self
                .runtime
                .jobs
                .interactive_operation_guards
                .try_acquire(&guard_key)
                .await
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::JobsReason::RecycleRestoreAlreadyRunningOneSelectedDestinations,
                        "a recycle restore is already running for one of the selected destinations"
                            .to_string(),
                    )
                })?;
            guards.push(guard);
        }

        for entry_id in &entry_ids {
            let context = self.resolve_restore_recycled_item(actor, entry_id).await?;
            let current = restore_target(&context.restore_destination).await?;
            let current_state = restore_target_fingerprint(current);
            if expected_target_states.get(entry_id) != Some(&current_state) {
                return Err(AppError::validation_refused(
                    crate::JobsReason::RecycleRestorePreviewStale,
                    "recycle restore preview is stale; review the conflict choice again"
                        .to_string(),
                ));
            }
        }

        let mut library_ids = library_ids.into_iter().collect::<Vec<_>>();
        library_ids.sort();
        let (run, job_run, actor_event) = self
            .create_recycle_batch_job_run(
                actor,
                JobKey::RecycleBinRestore,
                format!(
                    "recycle_bin_restore_batch:{}:{}",
                    library_ids.join(","),
                    entry_ids.len()
                ),
                &entry_ids,
            )
            .await?;
        let app = self.clone();
        let actor = actor.clone();
        let job_entry_ids = entry_ids.clone();
        self.restore_coordinator().spawn_task(async move {
            app.run_restore_recycled_items_job(
                run,
                actor_event,
                actor,
                job_entry_ids,
                conflict_policy,
                clear_entries,
                expected_target_states,
                guards,
            )
            .await;
        });

        Ok(crate::RecycleBinBatchJobAccepted { entry_ids, job_run })
    }

    pub async fn start_purge_recycled_items_job(
        &self,
        actor: &scryer_domain::User,
        entry_ids: Vec<String>,
    ) -> AppResult<crate::RecycleBinBatchJobAccepted> {
        let entry_ids = normalize_recycle_batch_ids(entry_ids)?;
        let guards = self.acquire_recycle_entry_guards(&entry_ids).await?;
        let library_ids = self.recycle_purge_selection(actor, &entry_ids).await?;
        let (run, job_run, actor_event) = self
            .create_recycle_batch_job_run(
                actor,
                JobKey::RecycleBinPurge,
                format!(
                    "recycle_bin_purge_batch:{}:{}",
                    library_ids.join(","),
                    entry_ids.len()
                ),
                &entry_ids,
            )
            .await?;
        let app = self.clone();
        let actor = actor.clone();
        let job_entry_ids = entry_ids.clone();
        self.restore_coordinator().spawn_task(async move {
            app.run_purge_recycled_items_job(run, actor_event, actor, job_entry_ids, guards)
                .await;
        });

        Ok(crate::RecycleBinBatchJobAccepted { entry_ids, job_run })
    }

    /// The sorted libraries of the selected entries, refusing the batch when
    /// any selected entry is not a trusted committed entry of a library the
    /// actor may manage. This is exactly the answer the full recycle-bin
    /// listing gives for those ids.
    ///
    /// Only the selected entries are opened: each bin's directory names are
    /// read once and only the names that were selected are inspected, and
    /// their titles' libraries are read in one batched statement. A damaged
    /// entry that was not selected is therefore quarantined by the next
    /// listing or expiry sweep rather than by this request; a selected one is
    /// still quarantined here, by the same inspection.
    pub(crate) async fn recycle_purge_selection(
        &self,
        actor: &scryer_domain::User,
        entry_ids: &[String],
    ) -> AppResult<Vec<String>> {
        let not_found = |entry_id: &str| {
            AppError::not_found_reason(
                crate::JobsReason::RecycleEntryNotFound,
                format!("recycle entry {entry_id}"),
            )
        };
        self.require_recycle_bin_page_access(actor).await?;
        let selected_library_ids = self.selected_recycle_library_ids(actor, None).await?;
        if selected_library_ids.is_empty() {
            return Err(not_found(entry_ids.first().map_or("", String::as_str)));
        }
        let roots = self.recycle_root_libraries().await?;
        let wanted = entry_ids.iter().map(String::as_str).collect::<HashSet<_>>();

        let mut found = Vec::new();
        for (media_root, config) in self.resolve_all_recycle_configs().await {
            // A bin whose path was refused lists nothing; the readiness of
            // any other is checked again by the lookup of each selected entry.
            if !config.cleanup_enabled {
                continue;
            }
            let config = config.for_existing_entries();
            let names = match selected_names_in_recycle_bin(&config.base_path, &wanted).await {
                Ok(names) => names,
                Err(error) => {
                    info!(error = %error, media_root = %media_root, "failed to list recycle entries");
                    continue;
                }
            };
            for name in names {
                if let Some(entry) =
                    crate::recycle_bin::find_committed_entry(&config, &name).await?
                {
                    found.push(crate::recycle_bin::RecycleEntry {
                        entry_id: name,
                        manifest: entry.manifest,
                        media_root: media_root.clone(),
                    });
                }
            }
        }

        let mut title_ids = found
            .iter()
            .filter_map(|entry| entry.manifest.title_id.clone())
            .collect::<Vec<_>>();
        title_ids.sort();
        title_ids.dedup();
        let title_libraries = if title_ids.is_empty() {
            HashMap::new()
        } else {
            self.services
                .catalog
                .titles
                .list_library_ids_for_titles(&title_ids)
                .await?
                .into_iter()
                .collect::<HashMap<_, _>>()
        };

        let mut library_by_entry = HashMap::new();
        for entry in &found {
            let title_library_id = entry
                .manifest
                .title_id
                .as_deref()
                .and_then(|title_id| title_libraries.get(title_id))
                .map(String::as_str);
            if let Some(library) =
                resolve_recycle_entry_library_with_title(entry, &roots, title_library_id)
                && selected_library_ids.contains(&library.id)
            {
                library_by_entry
                    .entry(entry.entry_id.as_str())
                    .or_insert(library.id);
            }
        }

        let mut library_ids = HashSet::new();
        for entry_id in entry_ids {
            let library_id = library_by_entry
                .get(entry_id.as_str())
                .ok_or_else(|| not_found(entry_id))?;
            library_ids.insert(library_id.clone());
        }
        let mut library_ids = library_ids.into_iter().collect::<Vec<_>>();
        library_ids.sort();
        Ok(library_ids)
    }

    /// The selection as the full recycle-bin listing answers it, kept to
    /// compare the narrow lookup against.
    #[cfg(test)]
    pub(crate) async fn recycle_purge_selection_by_listing(
        &self,
        actor: &scryer_domain::User,
        entry_ids: &[String],
    ) -> AppResult<Vec<String>> {
        let available = self.list_recycled_items(actor, None).await?;
        let available_by_id = available
            .into_iter()
            .map(|item| (item.id, item.library_id))
            .collect::<HashMap<_, _>>();
        let mut library_ids = HashSet::new();
        for entry_id in entry_ids {
            let library_id = available_by_id.get(entry_id).ok_or_else(|| {
                AppError::not_found_reason(
                    crate::JobsReason::RecycleEntryNotFound,
                    format!("recycle entry {entry_id}"),
                )
            })?;
            library_ids.insert(library_id.clone());
        }
        let mut library_ids = library_ids.into_iter().collect::<Vec<_>>();
        library_ids.sort();
        Ok(library_ids)
    }

    async fn acquire_recycle_entry_guards(
        &self,
        entry_ids: &[String],
    ) -> AppResult<Vec<tokio::sync::OwnedMutexGuard<()>>> {
        let mut guards = Vec::with_capacity(entry_ids.len());
        for entry_id in entry_ids {
            let guard_key = format!("recycle-entry:{entry_id}");
            let guard = self
                .runtime
                .jobs
                .interactive_operation_guards
                .try_acquire(&guard_key)
                .await
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::JobsReason::RecycleOperationAlreadyRunning,
                        format!("a recycle operation is already running for {entry_id}"),
                    )
                })?;
            guards.push(guard);
        }
        Ok(guards)
    }

    async fn create_recycle_batch_job_run(
        &self,
        actor: &scryer_domain::User,
        job_key: JobKey,
        operation_type: String,
        entry_ids: &[String],
    ) -> AppResult<(JobRunRecord, JobRun, DomainEventActor)> {
        let actor_event = DomainEventActor::from(actor);
        // Not cancellable: restores and purges move and remove files, and
        // stopping partway can leave less consistent state than finishing.
        let handle = self
            .register_job_run(
                JobRunRegistration::new(job_key, JobTriggerSource::Manual, actor_event.clone())
                    .operation_type(operation_type)
                    .owner(Some(actor.id.clone()))
                    .progress_json(Some(
                        serde_json::json!({
                            "status": JobRunStatus::Running.as_str(),
                            "phase": "queued",
                            "total": entry_ids.len(),
                            "completed": 0,
                            "entryIds": entry_ids,
                        })
                        .to_string(),
                    )),
            )
            .await?;
        let job_run = self.registered_run_payload(&handle).await;
        let run = handle.record().clone();
        // The job ends its own run. One stopped before that stays open for
        // the next start to end, as before.
        handle.release();
        Ok((run, job_run, actor_event))
    }

    /// Restore a single recycled item back to its original path. An item that
    /// matches one of its title's bad files is refused.
    pub async fn restore_recycled_item(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
    ) -> AppResult<bool> {
        self.restore_recycled_item_clearing_bad_file(actor, entry_id, false)
            .await
    }

    /// [`Self::restore_recycled_item`], where `clear_bad_file` confirms
    /// restoring an item that matches one of its title's bad files and clears
    /// that entry.
    pub async fn restore_recycled_item_clearing_bad_file(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
        clear_bad_file: bool,
    ) -> AppResult<bool> {
        let context = self.resolve_restore_recycled_item(actor, entry_id).await?;
        self.restore_recycled_item_from_context(
            actor,
            context,
            crate::RecycleRestoreConflictPolicy::KeepBoth,
            RestoreBadFileCheck::Unchecked {
                clear: clear_bad_file,
            },
        )
        .await
    }

    /// The title bad-file entry a recycled item matches, if any.
    ///
    /// One indexed read of each title's bad-file identities per unit of work,
    /// kept in `identities` across the items of a batch. The recycled copy is
    /// sampled only when an identity has its size, so a restore on a title
    /// with no bad file of that size reads nothing more from disk.
    async fn restore_bad_file_match(
        &self,
        context: &RestoreRecycledItemContext,
        identities: &mut RestoreBadFileIdentities,
    ) -> AppResult<Option<String>> {
        let Some(title_id) = context.manifest.title_id.as_deref() else {
            return Ok(None);
        };
        // A recycled link holds no content of its own, and what it names is
        // never read.
        if context.manifest.link_target.is_some() {
            return Ok(None);
        }
        if !identities.contains_key(title_id) {
            let loaded = self
                .services
                .workflow
                .blocklist_repo
                .list_content_identities_for_title(title_id)
                .await?;
            identities.insert(title_id.to_string(), loaded);
        }
        let identities = &identities[title_id];
        let size_can_match = |size: u64| {
            identities
                .iter()
                .any(|(_, identity)| identity.size_bytes == size)
        };
        if identities.is_empty()
            || context
                .payload_size
                .is_some_and(|size| !size_can_match(size))
        {
            return Ok(None);
        }
        let recycled_file =
            crate::recycle_bin::recycled_payload_path(&context.entry_dir, &context.manifest)
                .await?;
        let contents: Vec<_> = identities.iter().map(|(_, identity)| identity).collect();
        Ok(
            crate::media_issues::reported_content_among(&recycled_file, &contents)
                .await?
                .map(|at| identities[at].0.clone()),
        )
    }

    /// Refuse restoring an item that matches a bad file unless the operator
    /// confirmed clearing it. Returns the entry to clear.
    async fn require_restore_bad_file_confirmation(
        &self,
        actor: &scryer_domain::User,
        context: &RestoreRecycledItemContext,
        clear_bad_file: bool,
        identities: &mut RestoreBadFileIdentities,
    ) -> AppResult<Option<String>> {
        let Some(entry_id) = self.restore_bad_file_match(context, identities).await? else {
            return Ok(None);
        };
        if !clear_bad_file {
            return Err(AppError::validation_refused_with_facts(
                crate::MediaReason::RestoreMatchesBadFile,
                "this recycled file was marked bad for its title; confirm to restore it and clear the mark",
                vec![crate::RefusalFact::new(
                    crate::media_issues::BAD_FILE_ENTRY_ID_FACT,
                    entry_id,
                )],
            ));
        }
        // Clearing the mark is a title change as well as a restore.
        self.require_library_permission(
            actor,
            &context.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        Ok(Some(entry_id))
    }

    /// Where a recycled file goes back to.
    ///
    /// An episode file of a title laid out by community seasons returns to its
    /// layout season's folder under the title folder, when it was recycled
    /// from a season folder of that title folder: the folder it left may no
    /// longer be where that season sits. When its episodes' layout numbers
    /// differ from their official ones, it is also given the name rename gives
    /// it for the episodes the entry recorded, and those episodes are what the
    /// restored file must be linked to. It keeps its name when the template
    /// renders none, or the same one. Every other file, and any entry whose
    /// title, episodes or settings cannot be read, returns to its original
    /// path.
    async fn recycle_restore_destination(
        &self,
        manifest: &crate::recycle_bin::RecycleManifest,
    ) -> RecycleRestoreDestination {
        let original_path = manifest.original_path_buf();
        let unchanged = |path: PathBuf| RecycleRestoreDestination {
            path,
            manifest_episode_ids: None,
        };
        let (Some(title_id), Some(episode_ids)) = (
            manifest.title_id.as_deref(),
            manifest
                .episode_ids
                .as_deref()
                .filter(|episode_ids| !episode_ids.is_empty()),
        ) else {
            return unchanged(original_path);
        };
        let Some(file_name) = original_path.file_name().map(ToOwned::to_owned) else {
            return unchanged(original_path);
        };
        let Ok(Some(title)) = self.services.catalog.titles.get_by_id(title_id).await else {
            return unchanged(original_path);
        };
        let numbering = title.options.effective_library_numbering();
        if numbering != scryer_domain::LibraryNumbering::Community {
            return unchanged(original_path);
        }
        let Ok(episodes) = self
            .services
            .catalog
            .shows
            .get_episodes_by_ids(episode_ids)
            .await
        else {
            return unchanged(original_path);
        };
        if episodes.len() != episode_ids.len()
            || episodes.iter().any(|episode| episode.title_id != title.id)
        {
            return unchanged(original_path);
        }
        let episode_refs = episodes.iter().collect::<Vec<_>>();
        let Some(placement) = scryer_domain::layout_placement(numbering, &episode_refs) else {
            return unchanged(original_path);
        };
        if !matches!(self.resolve_use_season_folders(&title).await, Ok(true)) {
            return unchanged(original_path);
        }
        let Ok(paths) = crate::import_workflow::resolve_import_paths(self, &title).await else {
            return unchanged(original_path);
        };
        let title_folder = crate::library::rename::effective_title_folder_path(
            &paths.media_root,
            &title,
            &paths.folder_template,
            None,
        );
        if original_path.parent().and_then(Path::parent) != Some(title_folder.as_path()) {
            return unchanged(original_path);
        }
        let season_folder = crate::import_workflow::episodic_import_parent_path(
            &title,
            true,
            &title_folder,
            &paths.season_folder_template,
            &paths.specials_folder_template,
            placement.season_number,
            placement.season_name,
        );
        if !layout_renumbers_episodes(&episodes) {
            return unchanged(season_folder.join(file_name));
        }
        // The old name carries the official numbers, which name other
        // episodes under the layout; the episodes the entry recorded decide
        // the new one.
        let file_name = self
            .restored_episode_file_name(&title, manifest, &original_path, &episodes, &paths)
            .await
            .map_or(file_name, Into::into);
        RecycleRestoreDestination {
            path: season_folder.join(file_name),
            manifest_episode_ids: Some(episode_ids.to_vec()),
        }
    }

    /// The name rename gives a restored episode file for `episodes`, or
    /// `None` when the template renders none.
    async fn restored_episode_file_name(
        &self,
        title: &scryer_domain::Title,
        manifest: &crate::recycle_bin::RecycleManifest,
        original_path: &Path,
        episodes: &[scryer_domain::Episode],
        paths: &crate::import_workflow::ImportPathSettings,
    ) -> Option<String> {
        let collections = match crate::library::rename::multi_episode_rename_collections(
            self, episodes,
        )
        .await
        {
            Ok(collections) => collections,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    "restored episode file keeps its name: its episodes' collections could not be read"
                );
                return None;
            }
        };
        let naming_title = self.title_for_naming(title).await;
        let media_row = manifest.media_row.clone().unwrap_or_default();
        // A file of an added quality profile is named with that profile, so
        // it never takes the main profile's name in a shared folder.
        let quality_profile_names = if media_row.profile_slot.is_main() {
            crate::library::rename::RenameQualityProfileNames::new()
        } else {
            match self
                .rename_quality_profile_names(std::slice::from_ref(title))
                .await
            {
                Ok(mut names) => names.remove(&title.id).unwrap_or_default(),
                Err(error) => {
                    tracing::warn!(
                        error = %error,
                        title_id = %title.id,
                        "restored episode file keeps its name: its quality profile names could not be read"
                    );
                    return None;
                }
            }
        };
        // A profile the title no longer has would render the file under the
        // main profile's name and could take a main file's place.
        if !media_row.profile_slot.is_main()
            && !quality_profile_names.contains_key(&media_row.profile_slot)
        {
            tracing::warn!(
                title_id = %title.id,
                original_path = %original_path.display(),
                "restored episode file keeps its name: its quality profile is no longer on the title"
            );
            return None;
        }
        let media_file = crate::TitleMediaFile {
            id: manifest.original_file_id.clone().unwrap_or_default(),
            title_id: title.id.clone(),
            file_path: crate::stored_paths::path_to_stored_string(original_path),
            size_bytes: i64::try_from(manifest.size_bytes).unwrap_or(i64::MAX),
            release_group: media_row.release_group,
            edition: media_row.edition,
            profile_slot: media_row.profile_slot,
            ..crate::TitleMediaFile::default()
        };
        let rendered = crate::library::rename::series_file_name_for_episodes(
            &naming_title,
            &media_file,
            episodes,
            &collections,
            &paths.rename_template,
            &quality_profile_names,
        );
        if rendered.is_none() {
            tracing::warn!(
                title_id = %title.id,
                original_path = %original_path.display(),
                "restored episode file keeps its name: the rename template renders none"
            );
        }
        rendered
    }

    async fn resolve_restore_recycled_item(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
    ) -> AppResult<RestoreRecycledItemContext> {
        let roots = self.recycle_root_libraries().await?;

        for (media_root, config) in self.resolve_all_recycle_configs().await {
            if let Some((entry_dir, manifest)) =
                crate::recycle_bin::find_entry(&config.for_existing_entries(), entry_id).await?
            {
                let entry = crate::recycle_bin::RecycleEntry {
                    entry_id: entry_id.to_string(),
                    manifest: manifest.clone(),
                    media_root,
                };
                let library = self
                    .resolve_recycle_entry_library(&entry, &roots)
                    .await?
                    .ok_or_else(|| {
                        AppError::unauthorized_reason(
                            crate::JobsReason::LibraryAccessDenied,
                            "You do not have access to this library".to_string(),
                        )
                    })?;
                self.require_library_permission(
                    actor,
                    &library.id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await?;
                let destination = self.recycle_restore_destination(&manifest).await;
                let original_path = destination.path;
                let library_roots = recycle_library_root_paths(&library, &roots);
                if !recycle_restore_destination_is_under_library_roots(
                    &original_path,
                    &library_roots,
                ) {
                    return Err(AppError::validation_refused(
                        crate::JobsReason::PathOutsideLibraryRoot,
                        format!(
                            "refusing to restore recycle entry {} because original path is outside the resolved library roots: {}",
                            entry_id, manifest.original_path
                        ),
                    ));
                }

                crate::folder_ownership::ensure_restore_ownership(
                    self,
                    manifest.title_id.as_deref(),
                    &original_path,
                )
                .await?;
                let recycled_file =
                    crate::recycle_bin::recycled_payload_path(&entry_dir, &manifest).await?;
                let payload_size =
                    crate::recycle_bin::ensure_recycled_restore_source(&recycled_file).await?;

                return Ok(RestoreRecycledItemContext {
                    entry_dir,
                    manifest,
                    restore_destination: original_path,
                    manifest_episode_ids: destination.manifest_episode_ids,
                    payload_size,
                    library_id: library.id,
                    library_roots,
                    // As configured: a file the restore replaces only goes
                    // into a bin that is switched on.
                    recycle_config: config,
                });
            }
        }

        Err(AppError::not_found_reason(
            crate::JobsReason::RecycleEntryNotFound,
            format!("recycle entry {}", entry_id),
        ))
    }

    async fn restore_recycled_item_from_context(
        &self,
        actor: &scryer_domain::User,
        context: RestoreRecycledItemContext,
        conflict_policy: crate::RecycleRestoreConflictPolicy,
        bad_file: RestoreBadFileCheck,
    ) -> AppResult<bool> {
        // Restoring writes a file back into the title's folder, which an
        // in-flight operation is copying out of (FR-084).
        if let Some(title_id) = context.manifest.title_id.as_deref() {
            self.ensure_location_ownership_allows_title(
                &crate::location::ownership_guard::RECYCLE_RESTORE_ENTRY,
                title_id,
            )
            .await?;
        }
        // The confirmation is checked before anything moves. The mark itself
        // is cleared only once the file is back, so a restore that fails
        // leaves the file in the bin and still marked bad.
        let clear_entry = match bad_file {
            RestoreBadFileCheck::Unchecked { clear } => {
                self.require_restore_bad_file_confirmation(
                    actor,
                    &context,
                    clear,
                    &mut RestoreBadFileIdentities::new(),
                )
                .await?
            }
            RestoreBadFileCheck::Checked { clear_entry } => clear_entry,
        };
        let original_path = context.restore_destination.clone();
        crate::folder_ownership::ensure_restore_ownership(
            self,
            context.manifest.title_id.as_deref(),
            &original_path,
        )
        .await?;
        let recycled_file =
            crate::recycle_bin::recycled_payload_path(&context.entry_dir, &context.manifest)
                .await?;

        let restored_to = match conflict_policy {
            crate::RecycleRestoreConflictPolicy::KeepBoth => {
                let depth = self.resolve_verification_depth().await;
                crate::recycle_bin::restore_from_recycle_with_roots(
                    &recycled_file,
                    &original_path,
                    false,
                    &context.library_roots,
                    depth,
                )
                .await?
            }
            crate::RecycleRestoreConflictPolicy::ReplaceExisting => {
                self.restore_recycled_item_replacing_existing(
                    &context,
                    &recycled_file,
                    &original_path,
                )
                .await?
            }
        };
        if let Err(error) =
            crate::fs_safety::remove_dir_all_safely_if_exists(&context.entry_dir).await
        {
            tracing::warn!(
                error = %error,
                entry_dir = %context.entry_dir.display(),
                restored_to = %restored_to.display(),
                "failed to remove recycle entry directory after restore"
            );
        }
        // Cleared before the title is rescanned, so the restored file is not
        // stamped bad again. A failed clear keeps the mark and is returned
        // once the file is tracked.
        let cleared = self.clear_restored_bad_file(actor, clear_entry).await;
        if let Some(title_id) = context.manifest.title_id.as_deref() {
            self.track_restored_recycled_file(
                actor,
                title_id,
                &context.manifest,
                &context.entry_dir,
                &original_path,
                &restored_to,
                context.manifest_episode_ids.as_deref(),
            )
            .await;
        }
        cleared.map(|()| true)
    }

    /// Clear the bad-file entry a confirmed restore matched, recording
    /// `MediaIssueUnmarked` through the blocklist clear's own path.
    async fn clear_restored_bad_file(
        &self,
        actor: &scryer_domain::User,
        clear_entry: Option<String>,
    ) -> AppResult<()> {
        let Some(blocklist_id) = clear_entry else {
            return Ok(());
        };
        let Some(entry) = self
            .services
            .workflow
            .blocklist_repo
            .get(&blocklist_id)
            .await?
        else {
            return Ok(());
        };
        self.remove_blocklist_entry_and_unmark(
            actor,
            &entry,
            scryer_domain::MediaIssueUnmarkRoute::RecycleRestore,
        )
        .await
    }

    /// Rescans a restored file's title so the file is tracked again, puts back
    /// the acquisition-time columns the rescan cannot recompute, and records
    /// the restore. Failures here are logged, not returned: the file is already
    /// back on disk and the recycle entry is gone, so failing the restore would
    /// only misreport what happened.
    #[allow(clippy::too_many_arguments)]
    async fn track_restored_recycled_file(
        &self,
        actor: &scryer_domain::User,
        title_id: &str,
        manifest: &crate::recycle_bin::RecycleManifest,
        entry_dir: &Path,
        original_path: &Path,
        restored_to: &Path,
        manifest_episode_ids: Option<&[String]>,
    ) {
        let restored_path = crate::stored_paths::path_to_stored_string(restored_to);
        let restored_library_file = crate::LibraryFile {
            path: restored_path.clone(),
            display_name: original_path
                .file_stem()
                .map(|value| value.to_string_lossy().into_owned())
                .unwrap_or_default(),
            nfo_path: None,
            // The row carries the size of the file a restored link names, as
            // an imported link's row does; a dead link has none.
            size_bytes: (Disk::process().follow(restored_to).await.size())
                .and_then(|len| i64::try_from(len).ok()),
            source_signature_scheme: None,
            source_signature_value: None,
        };
        let title = match self.services.catalog.titles.get_by_id(title_id).await {
            Ok(Some(title)) => title,
            Ok(None) => {
                tracing::warn!(
                    title_id,
                    restored_to = %restored_to.display(),
                    "skipping restored file scan because the title no longer exists"
                );
                return;
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id,
                    restored_to = %restored_to.display(),
                    "failed to load title before restored file scan"
                );
                return;
            }
        };
        self.catalog_restored_file_in_added_profile(&title, manifest, &restored_library_file)
            .await;
        if let Err(error) = self
            .scan_title_library_with_restored_files(
                actor,
                title.clone(),
                vec![restored_library_file],
            )
            .await
        {
            tracing::warn!(
                error = %error,
                title_id,
                restored_to = %restored_to.display(),
                "failed to scan title after restoring recycled file"
            );
        }

        let restored_row = match self
            .services
            .library
            .media_files
            .get_media_file_by_path(&restored_path)
            .await
        {
            Ok(row) => row,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    restored_to = %restored_to.display(),
                    "failed to load the media row of a restored file"
                );
                None
            }
        };
        if let Some(row) = restored_row.as_ref() {
            self.restore_recycled_media_row_snapshot(manifest, row)
                .await;
        }
        let mut episode_ids = match restored_row.as_ref() {
            Some(row) => self.restored_file_episode_ids(&title.id, row).await,
            None => Vec::new(),
        };
        if let (Some(row), Some(expected)) = (restored_row.as_ref(), manifest_episode_ids)
            && row.title_id == title.id
        {
            episode_ids = self
                .link_restored_file_to_manifest_episodes(row, episode_ids, expected)
                .await;
        }

        let recycle_entry_id = manifest.entry_id.clone().or_else(|| {
            entry_dir
                .file_name()
                .map(|name| name.to_string_lossy().to_string())
        });
        let event = new_title_domain_event(
            DomainEventActor::from(actor),
            &title,
            scryer_domain::DomainEventPayload::MediaFileRestored(
                scryer_domain::MediaFileRestoredEventData {
                    title: title_context_snapshot(&title),
                    media_updates: vec![created_media_update(restored_path)],
                    file_id: restored_row.map(|row| row.id),
                    original_path: Some(manifest.original_path.clone()),
                    recycle_entry_id,
                    episode_ids,
                },
            ),
        );
        if let Err(error) = self.append_domain_event(event).await {
            tracing::warn!(
                title_id,
                error = %error,
                restored_to = %restored_to.display(),
                "recycled file restored but the restore event could not be recorded"
            );
        }
    }

    /// Files a restored file recycled from an added quality profile back
    /// under that profile. The row is catalogued before the rescan, which
    /// reuses a catalogued row by path and never changes its quality profile,
    /// so the file is judged only against its own profile's files. It starts
    /// with the role a scan gives a new file. A main file, a manifest written
    /// before quality profiles, or a quality profile the title no longer has
    /// leaves the rescan to catalogue the file under main, as before.
    async fn catalog_restored_file_in_added_profile(
        &self,
        title: &scryer_domain::Title,
        manifest: &crate::recycle_bin::RecycleManifest,
        restored_file: &crate::LibraryFile,
    ) {
        let Some(snapshot) = manifest
            .media_row
            .as_ref()
            .filter(|snapshot| !snapshot.profile_slot.is_main())
        else {
            return;
        };
        let profile_slot = &snapshot.profile_slot;
        let title_keeps_profile = match self
            .services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
            .await
        {
            Ok(mut slots) => slots
                .remove(&title.id)
                .unwrap_or_default()
                .iter()
                .any(|slot| &slot.profile_slot() == profile_slot),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    "failed to read the title's quality profiles before restoring a file"
                );
                false
            }
        };
        if !title_keeps_profile {
            tracing::warn!(
                title_id = %title.id,
                profile_slot = %profile_slot,
                restored_to = %restored_file.path,
                "the restored file's quality profile is no longer on the title; cataloguing it under main"
            );
            return;
        }
        let role = if snapshot
            .edition
            .as_deref()
            .is_some_and(scryer_release_parser::is_alternate_cut_edition)
        {
            crate::MediaFileRole::Additional
        } else {
            crate::MediaFileRole::Primary
        };
        let input = crate::InsertMediaFileInput {
            title_id: title.id.clone(),
            file_path: restored_file.path.clone(),
            size_bytes: restored_file.size_bytes.unwrap_or_default(),
            role,
            profile_slot: profile_slot.clone(),
            ..Default::default()
        };
        if let Err(error) = self
            .services
            .library
            .media_files
            .insert_scanned_media_file_if_missing(&input, &[])
            .await
        {
            tracing::warn!(
                error = %error,
                title_id = %title.id,
                restored_to = %restored_file.path,
                "failed to catalogue a restored file under its quality profile"
            );
        }
    }

    /// Make a restored file's episode links the episodes its recycle entry
    /// recorded, when the scan linked it to others. Returns the links it is
    /// left with; a link that cannot be corrected is logged.
    async fn link_restored_file_to_manifest_episodes(
        &self,
        row: &crate::TitleMediaFile,
        linked: Vec<String>,
        expected: &[String],
    ) -> Vec<String> {
        let mut wanted = expected.to_vec();
        wanted.sort();
        wanted.dedup();
        let mut current = linked.clone();
        current.sort();
        current.dedup();
        if current == wanted {
            return linked;
        }
        match self
            .services
            .library
            .media_files
            .replace_file_episode_links(&row.id, &current, &wanted)
            .await
        {
            Ok(crate::EpisodeLinkReplacement::Replaced) => wanted,
            Ok(outcome) => {
                tracing::warn!(
                    file_id = %row.id,
                    ?outcome,
                    linked = ?current,
                    recorded = ?wanted,
                    "restored file is linked to other episodes than its recycle entry recorded"
                );
                linked
            }
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    file_id = %row.id,
                    linked = ?current,
                    recorded = ?wanted,
                    "restored file is linked to other episodes than its recycle entry recorded"
                );
                linked
            }
        }
    }

    /// Copies the recycled row's acquisition-time columns onto the row the
    /// rescan recreated. The manifest snapshot is authoritative; entries
    /// without one fall back to the original row when it still exists (a
    /// location operation recycles a redundant source copy while its row
    /// follows the file to the destination).
    async fn restore_recycled_media_row_snapshot(
        &self,
        manifest: &crate::recycle_bin::RecycleManifest,
        restored_row: &crate::TitleMediaFile,
    ) {
        let snapshot = match manifest.media_row.clone() {
            Some(snapshot) => Some(snapshot),
            None => match manifest.original_file_id.as_deref() {
                Some(original_file_id) if original_file_id != restored_row.id => match self
                    .services
                    .library
                    .media_files
                    .get_media_file_by_id(original_file_id)
                    .await
                {
                    Ok(original) => original
                        .as_ref()
                        .map(crate::recycle_bin::RecycledMediaRowSnapshot::from_media_file),
                    Err(error) => {
                        tracing::warn!(
                            error = %error,
                            original_file_id,
                            "failed to load the original media row of a restored file"
                        );
                        None
                    }
                },
                _ => None,
            },
        };
        let Some(snapshot) = snapshot.filter(|snapshot| !snapshot.is_empty()) else {
            return;
        };
        if let Err(error) = self
            .services
            .library
            .media_files
            .restore_media_file_acquisition_metadata(&restored_row.id, &snapshot)
            .await
        {
            tracing::warn!(
                error = %error,
                file_id = %restored_row.id,
                "failed to restore acquisition metadata onto a restored media row"
            );
        }
    }

    /// The episodes a restored file of the title holds, read from its own
    /// episode links. A row that belongs to another title holds none of this
    /// title's episodes.
    async fn restored_file_episode_ids(
        &self,
        title_id: &str,
        row: &crate::TitleMediaFile,
    ) -> Vec<String> {
        if row.title_id != title_id {
            return Vec::new();
        }
        match self
            .services
            .library
            .media_files
            .score_evaluation_episode_ids(row)
            .await
        {
            Ok(episode_ids) => episode_ids,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    title_id,
                    file_id = %row.id,
                    "failed to load episode links of a restored file"
                );
                Vec::new()
            }
        }
    }

    async fn restore_recycled_item_replacing_existing(
        &self,
        context: &RestoreRecycledItemContext,
        recycled_file: &Path,
        original_path: &Path,
    ) -> AppResult<PathBuf> {
        let depth = self.resolve_verification_depth().await;
        let occupant = restore_target(original_path).await?;
        if occupant.exists() != Some(true) {
            crate::recycle_bin::restore_recycled_file_exact(recycled_file, original_path, depth)
                .await?;
            return Ok(original_path.to_path_buf());
        }

        if !context.recycle_config.enabled || !context.recycle_config.cleanup_enabled {
            return Err(AppError::validation_refused(
                crate::JobsReason::ReplaceRecycleBinUnavailable,
                format!(
                    "refusing to replace {} because the recycle bin is unavailable",
                    original_path.display()
                ),
            ));
        }

        let original_path_text = crate::stored_paths::path_to_stored_string(original_path);
        let incumbent = self
            .services
            .library
            .media_files
            .get_media_file_by_path(&original_path_text)
            .await?;
        let displaced_manifest = crate::recycle_bin::RecycleManifest {
            schema: None,
            entry_id: None,
            source_operation_id: None,
            recycled_at: chrono::Utc::now().to_rfc3339(),
            original_path: original_path_text,
            original_file_id: incumbent.as_ref().map(|file| file.id.clone()),
            size_bytes: occupant.size().unwrap_or(0),
            title_id: incumbent
                .as_ref()
                .map(|file| file.title_id.clone())
                .or_else(|| context.manifest.title_id.clone()),
            media_root: context.manifest.media_root.clone(),
            reason: "restore_replaced".to_string(),
            status: None,
            replacement_file_id: None,
            replacement_path: None,
            episode_ids: None,
            media_row: incumbent
                .as_ref()
                .map(crate::recycle_bin::RecycledMediaRowSnapshot::from_media_file),
            link_target: None,
            swap: None,
        };
        let displaced = crate::recycle_bin::recycle_file_pending(
            &context.recycle_config,
            original_path,
            displaced_manifest,
            depth,
        )
        .await?
        .ok_or_else(|| {
            AppError::Repository(format!(
                "restore destination {} disappeared before it could be recycled",
                original_path.display()
            ))
        })?;

        if let Err(error) = crate::recycle_bin::link_recycled_file_to_exact_destination(
            recycled_file,
            original_path,
            depth,
        )
        .await
        {
            match crate::recycle_bin::restore_recycled_file_exact(
                &displaced.recycled_path,
                original_path,
                depth,
            )
            .await
            {
                Ok(()) => {
                    let _ = crate::fs_safety::remove_dir_all_safely_if_exists(&displaced.entry_dir)
                        .await;
                }
                Err(rollback_error) => {
                    return Err(AppError::Repository(format!(
                        "failed to restore recycled file after moving the current file aside: {error}; rollback also failed: {rollback_error}"
                    )));
                }
            }
            return Err(error);
        }

        if let Some(incumbent) = incumbent
            && let Err(error) = self
                .delete_media_file_record_with_dependents(&incumbent.id)
                .await
        {
            if let Err(remove_error) = crate::fs_safety::remove_file_safely(original_path).await {
                return Err(AppError::Repository(format!(
                    "failed to clean up the replaced media record after restoring {}: {error}; the restored file could not be removed for rollback: {remove_error}",
                    original_path.display()
                )));
            }

            match crate::recycle_bin::restore_recycled_file_exact(
                &displaced.recycled_path,
                original_path,
                depth,
            )
            .await
            {
                Ok(()) => {
                    let _ = crate::fs_safety::remove_dir_all_safely_if_exists(&displaced.entry_dir)
                        .await;
                }
                Err(rollback_error) => {
                    return Err(AppError::Repository(format!(
                        "failed to clean up the replaced media record after restoring {}: {error}; rollback also failed: {rollback_error}",
                        original_path.display()
                    )));
                }
            }

            return Err(error);
        }

        if let Err(error) = crate::fs_safety::remove_file_safely(recycled_file).await {
            tracing::warn!(
                error = %error,
                recycled_file = %recycled_file.display(),
                original_path = %original_path.display(),
                "restored file is linked in place but its recycle source could not be removed"
            );
        }
        if let Err(error) =
            crate::recycle_bin::commit_recycle_entry_without_replacement(&displaced).await
        {
            tracing::warn!(
                error = %error,
                entry_id = %displaced.entry_id,
                "replacement recycle entry remains pending after a completed restore"
            );
        }
        Ok(original_path.to_path_buf())
    }

    #[allow(clippy::too_many_arguments)] // The spawned job boundary owns its inputs explicitly.
    async fn run_restore_recycled_items_job(
        &self,
        mut run: JobRunRecord,
        actor_event: DomainEventActor,
        actor: scryer_domain::User,
        entry_ids: Vec<String>,
        conflict_policy: crate::RecycleRestoreConflictPolicy,
        clear_entries: HashMap<String, String>,
        expected_target_states: HashMap<String, String>,
        _guards: Vec<tokio::sync::OwnedMutexGuard<()>>,
    ) {
        let total = entry_ids.len();
        let mut results = Vec::with_capacity(total);
        let mut succeeded = 0usize;
        for (index, entry_id) in entry_ids.iter().enumerate() {
            let result = async {
                let context = self.resolve_restore_recycled_item(&actor, entry_id).await?;
                let current = restore_target(&context.restore_destination).await?;
                let current_state = restore_target_fingerprint(current);
                if expected_target_states.get(entry_id) != Some(&current_state) {
                    return Err(AppError::validation_refused(crate::JobsReason::RestoreDestinationChangedAfterConfirmation, "restore destination changed after confirmation; preview and retry this item"
                            .to_string()));
                }
                self.restore_recycled_item_from_context(
                    &actor,
                    context,
                    conflict_policy,
                    RestoreBadFileCheck::Checked {
                        clear_entry: clear_entries.get(entry_id).cloned(),
                    },
                )
                .await
            }
            .await;
            match result {
                Ok(_) => {
                    succeeded += 1;
                    results.push(serde_json::json!({ "id": entry_id, "status": "completed" }));
                }
                Err(error) => results.push(serde_json::json!({
                    "id": entry_id,
                    "status": "failed",
                    "error": error.to_string(),
                })),
            }
            if let Err(error) = self
                .update_recycle_batch_progress(&mut run, index + 1, total, succeeded, &results)
                .await
            {
                warn!(error = %error, run_id = %run.id, "failed to update recycle restore batch progress");
            }
        }
        if let Err(error) = self
            .finish_recycle_batch_job(run, actor_event, "restore", total, succeeded, results)
            .await
        {
            warn!(error = %error, "failed to finish recycle restore batch job");
        }
    }

    async fn run_purge_recycled_items_job(
        &self,
        mut run: JobRunRecord,
        actor_event: DomainEventActor,
        actor: scryer_domain::User,
        entry_ids: Vec<String>,
        _guards: Vec<tokio::sync::OwnedMutexGuard<()>>,
    ) {
        let total = entry_ids.len();
        let mut results = Vec::with_capacity(total);
        let mut succeeded = 0usize;
        // One context per bin for the whole batch, so a bin is listed at most
        // once however many of its entries follow a chain.
        let mut upgrades = HashMap::new();
        for (index, entry_id) in entry_ids.iter().enumerate() {
            match self
                .delete_recycled_item_sharing(&actor, entry_id, &mut upgrades)
                .await
            {
                Ok(true) => {
                    succeeded += 1;
                    results.push(serde_json::json!({ "id": entry_id, "status": "completed" }));
                }
                Ok(false) => results.push(serde_json::json!({
                    "id": entry_id,
                    "status": "quarantined",
                    "error": "the recycle entry could not be safely purged",
                })),
                Err(error) => results.push(serde_json::json!({
                    "id": entry_id,
                    "status": "failed",
                    "error": error.to_string(),
                })),
            }
            if let Err(error) = self
                .update_recycle_batch_progress(&mut run, index + 1, total, succeeded, &results)
                .await
            {
                warn!(error = %error, run_id = %run.id, "failed to update recycle purge batch progress");
            }
        }
        if let Err(error) = self
            .finish_recycle_batch_job(run, actor_event, "purge", total, succeeded, results)
            .await
        {
            warn!(error = %error, "failed to finish recycle purge batch job");
        }
    }

    async fn update_recycle_batch_progress(
        &self,
        run: &mut JobRunRecord,
        completed: usize,
        total: usize,
        succeeded: usize,
        results: &[serde_json::Value],
    ) -> AppResult<()> {
        run.progress_json = Some(
            serde_json::json!({
                "status": JobRunStatus::Running.as_str(),
                "phase": "running",
                "completed": completed,
                "total": total,
                "succeeded": succeeded,
                "failed": completed.saturating_sub(succeeded),
                "items": results,
            })
            .to_string(),
        );
        run.updated_at = chrono::Utc::now();
        let updated = self.services.events.job_runs.update_job_run(run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        *run = updated;
        Ok(())
    }

    async fn finish_recycle_batch_job(
        &self,
        mut run: JobRunRecord,
        actor: DomainEventActor,
        action: &str,
        total: usize,
        succeeded: usize,
        results: Vec<serde_json::Value>,
    ) -> AppResult<()> {
        let failed = total.saturating_sub(succeeded);
        let status = if failed == 0 {
            JobRunStatus::Completed
        } else if succeeded == 0 {
            JobRunStatus::Failed
        } else {
            JobRunStatus::Warning
        };
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = Some(
            serde_json::json!({
                "status": status.as_str(),
                "phase": "completed",
                "completed": total,
                "total": total,
                "succeeded": succeeded,
                "failed": failed,
                "items": results,
            })
            .to_string(),
        );
        run.summary_text = Some(format!(
            "Recycle-bin {action}: {succeeded} of {total} item{} completed",
            if total == 1 { "" } else { "s" }
        ));
        run.summary_json = Some(
            serde_json::json!({
                "action": action,
                "total": total,
                "succeeded": succeeded,
                "failed": failed,
                "items": results,
            })
            .to_string(),
        );
        run.error_text = (failed > 0).then(|| format!("{failed} recycle-bin item(s) failed"));
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = self.services.events.job_runs.update_job_run(&run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        let payload = if status == JobRunStatus::Failed {
            scryer_domain::DomainEventPayload::JobRunFailed(scryer_domain::JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            scryer_domain::DomainEventPayload::JobRunCompleted(
                scryer_domain::JobRunCompletedEventData {
                    run_id: updated.id.clone(),
                    job_key: updated.job_key.as_str().to_string(),
                    summary_text: updated.summary_text.clone(),
                },
            )
        };
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                actor,
                updated.id.clone(),
                payload,
            ))
            .await;
        Ok(())
    }

    async fn run_restore_recycled_item_job(
        &self,
        run: JobRunRecord,
        actor_event: DomainEventActor,
        actor: scryer_domain::User,
        entry_id: String,
        clear_entry: Option<String>,
        _restore_guard: tokio::sync::OwnedMutexGuard<()>,
    ) {
        let result = async {
            let context = self
                .resolve_restore_recycled_item(&actor, &entry_id)
                .await?;
            self.restore_recycled_item_from_context(
                &actor,
                context,
                crate::RecycleRestoreConflictPolicy::KeepBoth,
                RestoreBadFileCheck::Checked { clear_entry },
            )
            .await
        }
        .await;
        let (status, summary_text, error_text) = match result {
            Ok(_) => (
                JobRunStatus::Completed,
                "Restored recycled item".to_string(),
                None,
            ),
            Err(error) => (
                JobRunStatus::Failed,
                "Failed to restore recycled item".to_string(),
                Some(error.to_string()),
            ),
        };
        if let Err(error) = self
            .finish_restore_recycled_item_job(
                run,
                actor_event,
                status,
                &entry_id,
                summary_text,
                error_text,
            )
            .await
        {
            warn!(error = %error, entry_id = %entry_id, "failed to finish recycle restore job");
        }
    }

    async fn finish_restore_recycled_item_job(
        &self,
        mut run: JobRunRecord,
        actor: DomainEventActor,
        status: JobRunStatus,
        entry_id: &str,
        summary_text: String,
        error_text: Option<String>,
    ) -> AppResult<()> {
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = Some(
            serde_json::json!({
                "status": status.as_str(),
                "phase": "completed",
                "entryId": entry_id,
            })
            .to_string(),
        );
        run.summary_text = Some(summary_text);
        run.summary_json = Some(serde_json::json!({ "entryId": entry_id }).to_string());
        run.error_text = error_text;
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = self.services.events.job_runs.update_job_run(&run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&updated, None))
            .await;
        let payload = if status == JobRunStatus::Failed {
            scryer_domain::DomainEventPayload::JobRunFailed(scryer_domain::JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            scryer_domain::DomainEventPayload::JobRunCompleted(
                scryer_domain::JobRunCompletedEventData {
                    run_id: updated.id.clone(),
                    job_key: updated.job_key.as_str().to_string(),
                    summary_text: updated.summary_text.clone(),
                },
            )
        };
        let _ = self
            .append_domain_event(crate::domain_events::new_job_run_domain_event(
                actor,
                updated.id.clone(),
                payload,
            ))
            .await;
        Ok(())
    }

    /// Permanently delete a single recycled item.
    pub async fn delete_recycled_item(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
    ) -> AppResult<bool> {
        self.delete_recycled_item_sharing(actor, entry_id, &mut HashMap::new())
            .await
    }

    /// [`Self::delete_recycled_item`], with what earlier entries of the same
    /// batch learned about each bin, keyed by the bin's path.
    async fn delete_recycled_item_sharing(
        &self,
        actor: &scryer_domain::User,
        entry_id: &str,
        upgrades: &mut HashMap<PathBuf, UpgradePurgeContext>,
    ) -> AppResult<bool> {
        let roots = self.recycle_root_libraries().await?;

        for (media_root, config) in self.resolve_all_recycle_configs().await {
            let config = config.for_existing_entries();
            if let Some(committed_entry) =
                crate::recycle_bin::find_committed_entry(&config, entry_id).await?
            {
                let entry = crate::recycle_bin::RecycleEntry {
                    entry_id: entry_id.to_string(),
                    manifest: committed_entry.manifest.clone(),
                    media_root: media_root.clone(),
                };
                let library = self
                    .resolve_recycle_entry_library(&entry, &roots)
                    .await?
                    .ok_or_else(|| {
                        AppError::unauthorized_reason(
                            crate::JobsReason::LibraryAccessDenied,
                            "You do not have access to this library".to_string(),
                        )
                    })?;
                self.require_library_permission(
                    actor,
                    &library.id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await?;

                return self
                    .purge_recycle_entry_after_validation(
                        &media_root,
                        &config,
                        &committed_entry,
                        actor,
                        upgrades
                            .entry(config.base_path.clone())
                            .or_insert_with(|| UpgradePurgeContext::unlisted(&config)),
                        &mut RecyclePurgeWarnings::default(),
                    )
                    .await;
            }
        }

        Err(AppError::not_found_reason(
            crate::JobsReason::RecycleEntryNotFound,
            format!("recycle entry {}", entry_id),
        ))
    }

    /// Accept a tracked background purge without scanning recycle directories in the request.
    pub async fn start_empty_recycle_bin_job(
        &self,
        actor: &scryer_domain::User,
        library_ids: Option<Vec<String>>,
    ) -> AppResult<JobRun> {
        self.require_recycle_bin_page_access(actor).await?;
        // Resolve "all accessible" now so a later grant cannot expand this request.
        let mut library_ids = self
            .selected_recycle_library_ids(actor, library_ids)
            .await?
            .into_iter()
            .collect::<Vec<_>>();
        library_ids.sort();
        let guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire("recycle-bin-empty")
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::JobsReason::EmptyingRecycleBinAlreadyRunning,
                    "emptying the recycle bin is already running",
                )
            })?;
        let (run, job_run, actor_event) = self
            .create_recycle_batch_job_run(
                actor,
                JobKey::RecycleBinPurge,
                format!("recycle_bin_empty:{}", library_ids.join(",")),
                &[],
            )
            .await?;
        let app = self.clone();
        let actor = actor.clone();
        self.restore_coordinator().spawn_task(async move {
            let _guard = guard;
            // An empty explicit scope must not become "all accessible" on revalidation.
            let result = if library_ids.is_empty() {
                Ok(0)
            } else {
                app.empty_recycle_bin(&actor, Some(library_ids)).await
            };
            let (total, succeeded, results) = match result {
                Ok(count) => (count as usize, count as usize, Vec::new()),
                Err(error) => (
                    1,
                    0,
                    vec![serde_json::json!({
                        "status": "failed",
                        "error": error.to_string(),
                    })],
                ),
            };
            if let Err(error) = app
                .finish_recycle_batch_job(run, actor_event, "empty", total, succeeded, results)
                .await
            {
                warn!(error = %error, "failed to finish empty recycle bin job");
            }
        });
        Ok(job_run)
    }

    /// Empty all recycle bins across all media roots.
    pub async fn empty_recycle_bin(
        &self,
        actor: &scryer_domain::User,
        library_ids: Option<Vec<String>>,
    ) -> AppResult<u32> {
        self.require_recycle_bin_page_access(actor).await?;
        let selected_library_ids = self
            .selected_recycle_library_ids(actor, library_ids)
            .await?;
        if selected_library_ids.is_empty() {
            return Ok(0);
        }

        let roots = self.recycle_root_libraries().await?;

        let mut total = 0u32;
        for (media_root, config) in self.resolve_all_recycle_configs().await {
            let config = config.for_existing_entries();
            match crate::recycle_bin::list_committed_entries_with_upgrade_links(&config).await {
                Ok(listing) => {
                    let mut upgrades = UpgradePurgeContext::listed(listing.upgrade_links);
                    let mut warnings = RecyclePurgeWarnings::default();
                    for entry in listing.committed {
                        let entry_id = entry
                            .entry_dir
                            .file_name()
                            .map(|name| name.to_string_lossy().to_string())
                            .unwrap_or_default();
                        let recycle_entry = crate::recycle_bin::RecycleEntry {
                            entry_id,
                            manifest: entry.manifest.clone(),
                            media_root: media_root.clone(),
                        };
                        let Some(library) = self
                            .resolve_recycle_entry_library(&recycle_entry, &roots)
                            .await?
                        else {
                            continue;
                        };
                        if !selected_library_ids.contains(&library.id) {
                            continue;
                        }
                        match self
                            .purge_recycle_entry_after_validation(
                                &media_root,
                                &config,
                                &entry,
                                actor,
                                &mut upgrades,
                                &mut warnings,
                            )
                            .await
                        {
                            Ok(true) => total += 1,
                            Ok(false) => {}
                            Err(error) => {
                                if warnings.admit() {
                                    warn!(
                                        path = %entry.entry_dir.display(),
                                        error = %error,
                                        "failed to empty recycle entry"
                                    );
                                }
                            }
                        }
                    }
                    warnings.finish(&media_root);
                }
                Err(e) => {
                    info!(error = %e, media_root = %media_root, "failed to empty recycle bin")
                }
            }
        }
        Ok(total)
    }
}

/// Bounds the warnings one purge pass logs about the entries of one bin.
/// Logging only: nothing about an entry is decided from it.
#[derive(Debug, Default)]
pub(crate) struct RecyclePurgeWarnings {
    raised: u32,
}

impl RecyclePurgeWarnings {
    /// Counts a warning, and says whether it is still one to log.
    pub(crate) fn admit(&mut self) -> bool {
        self.raised = self.raised.saturating_add(1);
        self.raised <= RECYCLE_PURGE_WARNING_LIMIT
    }

    /// Reports how many warnings were counted but not logged, if any were.
    pub(crate) fn finish(self, media_root: &str) {
        let unlogged = self.raised.saturating_sub(RECYCLE_PURGE_WARNING_LIMIT);
        if unlogged > 0 {
            warn!(
                media_root = %media_root,
                unlogged,
                "more recycle purge warnings were raised than were logged"
            );
        }
    }
}

/// Where one purge pass finds the upgrades its bin's entries record.
enum UpgradeLinkSource {
    /// Read from the listing the pass already holds.
    Listed(crate::recycle_bin::UpgradeLinks),
    /// Not read yet: the bin is listed once, the first time an entry needs
    /// to follow a chain.
    Unlisted(crate::recycle_bin::RecycleBinConfig),
}

/// What one recycle purge pass has learned while validating upgrade entries,
/// so each media file row on a chain, each chain, title and candidate list is
/// read at most once per pass however many entries lead to it. Each entry is
/// still validated, and still under its own guard; the live file that settles
/// an entry is read and probed again for that entry just before its purge.
pub(crate) struct UpgradePurgeContext {
    links: UpgradeLinkSource,
    rows: HashMap<String, Option<crate::TitleMediaFile>>,
    chains: HashMap<(String, String), Result<String, String>>,
    facets: HashMap<String, Option<scryer_domain::MediaFacet>>,
    movie_files: HashMap<String, Vec<crate::MediaFileCutoffSummary>>,
    episode_files: HashMap<(String, Vec<String>), Vec<crate::EpisodeScopedMediaFile>>,
}

impl UpgradePurgeContext {
    fn with_links(links: UpgradeLinkSource) -> Self {
        Self {
            links,
            rows: HashMap::new(),
            chains: HashMap::new(),
            facets: HashMap::new(),
            movie_files: HashMap::new(),
            episode_files: HashMap::new(),
        }
    }

    /// A pass over entries a listing returned, with the upgrades that listing
    /// read.
    pub(crate) fn listed(links: crate::recycle_bin::UpgradeLinks) -> Self {
        Self::with_links(UpgradeLinkSource::Listed(links))
    }

    /// A pass over entries found without a listing of `config`'s bin.
    pub(crate) fn unlisted(config: &crate::recycle_bin::RecycleBinConfig) -> Self {
        Self::with_links(UpgradeLinkSource::Unlisted(config.clone()))
    }

    async fn ensure_links(&mut self) -> Result<(), String> {
        if let UpgradeLinkSource::Unlisted(config) = &self.links {
            let listing = crate::recycle_bin::list_committed_entries_with_upgrade_links(config)
                .await
                .map_err(|error| error.to_string())?;
            self.links = UpgradeLinkSource::Listed(listing.upgrade_links);
        }
        Ok(())
    }

    fn links(&self) -> &crate::recycle_bin::UpgradeLinks {
        static NONE: std::sync::LazyLock<crate::recycle_bin::UpgradeLinks> =
            std::sync::LazyLock::new(crate::recycle_bin::UpgradeLinks::default);
        match &self.links {
            UpgradeLinkSource::Listed(links) => links,
            UpgradeLinkSource::Unlisted(_) => &NONE,
        }
    }
}

/// Whether the live file `path` is on disk now. Probed for every entry, never
/// answered from earlier in the pass.
async fn live_file_exists(path: &Path) -> bool {
    #[cfg(test)]
    test_upgrade_purge_probes::record(path);
    Disk::process().follow(path).await.exists() == Some(true)
}

/// Whether `path` names a library file rather than a recycled copy or an
/// upgrade's staged replacement.
fn library_file_path_is_live(path: &Path) -> bool {
    !path.components().any(|component| {
        component.as_os_str().to_str().is_some_and(|name| {
            name == crate::recycle_bin::RECYCLE_DIR_NAME
                || crate::import::upgrade::is_upgrade_replacement_name(name)
        })
    })
}

/// Each on-disk probe an upgrade purge validation makes, so tests can bound
/// them.
#[cfg(test)]
pub(crate) mod test_upgrade_purge_probes {
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    static PROBES: Mutex<Vec<PathBuf>> = Mutex::new(Vec::new());

    pub(super) fn record(path: &Path) {
        PROBES.lock().unwrap().push(path.to_path_buf());
    }

    /// The probes of paths under `root`.
    pub(crate) fn count_under(root: &Path) -> usize {
        PROBES
            .lock()
            .unwrap()
            .iter()
            .filter(|path| path.starts_with(root))
            .count()
    }
}

/// How many catalog rows one blocking orphan-sweep pass may probe before it
/// hands control back, so a large library does not hold one blocking thread
/// for the whole sweep. It is also how many rows one media-root availability
/// verdict is reused for before the root is proven again.
const ORPHAN_SWEEP_PROBES_PER_PASS: usize = 256;

/// Media-root availability verdicts for the orphan sweep, each reused for at
/// most [`ORPHAN_SWEEP_PROBES_PER_PASS`] rows.
///
/// Proving a root available costs an lstat, an opendir and a readdir, which
/// on a network share are round trips. The verdict is taken once per root per
/// window of rows instead of once per row, and every window starts over, so a
/// root that disconnects mid-sweep is seen again within one window.
struct OrphanSweepRootChecks {
    verdicts: std::collections::HashMap<PathBuf, crate::AppResult<()>>,
    rows_in_window: usize,
}

impl OrphanSweepRootChecks {
    fn new() -> Self {
        Self {
            verdicts: std::collections::HashMap::new(),
            rows_in_window: 0,
        }
    }

    /// The root verdict for one row: the same answer
    /// [`crate::fs_safety::resolve_available_root_for_path`] gives, with the
    /// filesystem part taken at most once per root per window.
    fn check(&mut self, path: &Path, roots: &[PathBuf]) -> crate::AppResult<()> {
        if self.rows_in_window >= ORPHAN_SWEEP_PROBES_PER_PASS {
            self.verdicts.clear();
            self.rows_in_window = 0;
        }
        self.rows_in_window += 1;
        let root = crate::fs_safety::containing_root_for_path(path, roots)?;
        self.verdicts
            .entry(root)
            .or_insert_with_key(|root| crate::fs_safety::ensure_root_available(root))
            .clone()
    }
}

/// What the sweep decided about one catalog row.
#[derive(Debug)]
enum OrphanProbe {
    /// The file is on disk; the row stays.
    Present,
    /// The root is available and the file is proven missing.
    Orphan,
    /// The root could not be proven available; the row is skipped.
    RootRefused(crate::AppError),
    /// The file's status could not be read; the row is skipped.
    StatusUnreadable(&'static str),
}

/// Decides one catalog row. Root availability is checked before probing the
/// file path so a disconnected media root cannot make every row look
/// orphaned. Adds one lstat of the file per row; the root probes come from
/// `root_checks`.
///
/// Blocking: call it from a blocking thread.
fn probe_orphan_media_file(
    media_file: &crate::HousekeepingMediaFileRootRow,
    root_checks: &mut OrphanSweepRootChecks,
) -> OrphanProbe {
    let file_path = crate::stored_paths::stored_path_to_path_buf(&media_file.file_path);
    let roots = media_file
        .root_paths
        .iter()
        .map(|root| crate::stored_paths::stored_path_to_path_buf(root))
        .collect::<Vec<_>>();
    if let Err(error) = root_checks.check(&file_path, &roots) {
        return OrphanProbe::RootRefused(error);
    }
    let reading = Disk::process().uncached_blocking(&file_path);
    match reading.exists() {
        Some(true) => OrphanProbe::Present,
        Some(false) => OrphanProbe::Orphan,
        None => OrphanProbe::StatusUnreadable(reading.describe_absence()),
    }
}

/// Probes catalog rows from the front of `files` until one is proven missing
/// on disk, and returns it. Rows whose root is unavailable, or whose status
/// cannot be read, are skipped with a warning; rows that exist are dropped.
/// Stops after `budget` rows without an orphan and returns `None`.
///
/// Blocking: call it from a blocking thread.
fn next_orphan_media_file(
    files: &mut std::collections::VecDeque<crate::HousekeepingMediaFileRootRow>,
    budget: usize,
    root_checks: &mut OrphanSweepRootChecks,
) -> Option<crate::HousekeepingMediaFileRootRow> {
    for _ in 0..budget {
        let media_file = files.pop_front()?;
        match probe_orphan_media_file(&media_file, root_checks) {
            OrphanProbe::Present => continue,
            OrphanProbe::Orphan => return Some(media_file),
            OrphanProbe::RootRefused(error) => {
                warn!(
                    error = %error,
                    file_id = %media_file.media_file_id,
                    path = %crate::stored_paths::stored_path_to_path_buf(&media_file.file_path).display(),
                    "skipping orphan media-file cleanup because media root is unavailable"
                );
                continue;
            }
            OrphanProbe::StatusUnreadable(error) => {
                warn!(
                    error = %error,
                    file_id = %media_file.media_file_id,
                    path = %crate::stored_paths::stored_path_to_path_buf(&media_file.file_path).display(),
                    "skipping orphan media-file cleanup because file status could not be read"
                );
                continue;
            }
        }
    }
    None
}

#[cfg(all(test, unit_test_group = "1"))]
mod tests {
    use super::*;

    /// The sweep's decisions as they were made inline, row by row, before the
    /// probes moved to a blocking thread.
    fn inline_orphan_decisions(files: &[crate::HousekeepingMediaFileRootRow]) -> Vec<String> {
        let mut orphans = Vec::new();
        for media_file in files {
            let file_path = crate::stored_paths::stored_path_to_path_buf(&media_file.file_path);
            let roots = media_file
                .root_paths
                .iter()
                .map(|root| crate::stored_paths::stored_path_to_path_buf(root))
                .collect::<Vec<_>>();
            if crate::fs_safety::resolve_available_root_for_path(&file_path, &roots).is_err() {
                continue;
            }
            match std::fs::symlink_metadata(&file_path) {
                Ok(_) => continue,
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(_) => continue,
            }
            orphans.push(media_file.media_file_id.clone());
        }
        orphans
    }

    #[test]
    fn blocking_orphan_probe_decides_exactly_like_the_inline_sweep() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mounted = temp.path().join("mounted");
        let empty = temp.path().join("empty");
        let unmounted = temp.path().join("unmounted");
        std::fs::create_dir_all(mounted.join("Sample Show")).expect("mounted root");
        std::fs::create_dir_all(&empty).expect("empty root");
        std::fs::write(mounted.join("Sample Show").join("present.mkv"), b"x").expect("present");
        std::fs::write(mounted.join("Sample Show").join("kept.mkv"), b"x").expect("kept");

        let row = |id: &str, path: std::path::PathBuf, roots: &[&std::path::Path]| {
            crate::HousekeepingMediaFileRootRow {
                media_file_id: id.to_string(),
                title_id: format!("title-{id}"),
                file_path: path.to_string_lossy().into_owned(),
                library_id: "library-1".to_string(),
                root_paths: roots
                    .iter()
                    .map(|root| root.to_string_lossy().into_owned())
                    .collect(),
            }
        };
        let mut files = Vec::new();
        for index in 0..40 {
            let id = format!("file-{index:03}");
            let (path, roots): (std::path::PathBuf, Vec<&std::path::Path>) = match index % 6 {
                0 => (
                    mounted.join("Sample Show").join("present.mkv"),
                    vec![&mounted],
                ),
                1 => (
                    mounted
                        .join("Sample Show")
                        .join(format!("gone-{index}.mkv")),
                    vec![&mounted],
                ),
                2 => (empty.join(format!("gone-{index}.mkv")), vec![&empty]),
                3 => (
                    unmounted.join(format!("gone-{index}.mkv")),
                    vec![&unmounted],
                ),
                4 => (
                    temp.path().join(format!("outside-{index}.mkv")),
                    vec![&mounted],
                ),
                _ => (
                    mounted.join("Sample Show").join("kept.mkv"),
                    vec![&empty, &mounted],
                ),
            };
            files.push(row(&id, path, &roots));
        }

        let expected = inline_orphan_decisions(&files);
        assert!(!expected.is_empty(), "the fixture must contain orphans");

        for budget in [1, 3, ORPHAN_SWEEP_PROBES_PER_PASS] {
            let mut pending = files
                .iter()
                .cloned()
                .collect::<std::collections::VecDeque<_>>();
            let mut root_checks = OrphanSweepRootChecks::new();
            let mut found = Vec::new();
            while !pending.is_empty() {
                if let Some(orphan) = next_orphan_media_file(&mut pending, budget, &mut root_checks)
                {
                    found.push(orphan.media_file_id);
                }
            }
            assert_eq!(found, expected, "budget {budget}");
        }
    }

    /// One row's decision as a comparable value: the kind, and for a refused
    /// root the refusal's reason code.
    fn probe_label(probe: &OrphanProbe) -> String {
        match probe {
            OrphanProbe::Present => "present".to_string(),
            OrphanProbe::Orphan => "orphan".to_string(),
            OrphanProbe::RootRefused(error) => {
                format!("refused:{}", error.validation_reason().unwrap_or("none"))
            }
            OrphanProbe::StatusUnreadable(_) => "unreadable".to_string(),
        }
    }

    /// The per-row check the sweep made before root verdicts were reused.
    fn per_row_probe_label(media_file: &crate::HousekeepingMediaFileRootRow) -> String {
        let file_path = crate::stored_paths::stored_path_to_path_buf(&media_file.file_path);
        let roots = media_file
            .root_paths
            .iter()
            .map(|root| crate::stored_paths::stored_path_to_path_buf(root))
            .collect::<Vec<_>>();
        if let Err(error) = crate::fs_safety::resolve_available_root_for_path(&file_path, &roots) {
            return format!("refused:{}", error.validation_reason().unwrap_or("none"));
        }
        match std::fs::symlink_metadata(&file_path) {
            Ok(_) => "present".to_string(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => "orphan".to_string(),
            Err(_) => "unreadable".to_string(),
        }
    }

    fn sweep_row(
        id: &str,
        path: &std::path::Path,
        roots: &[&std::path::Path],
    ) -> crate::HousekeepingMediaFileRootRow {
        crate::HousekeepingMediaFileRootRow {
            media_file_id: id.to_string(),
            title_id: format!("title-{id}"),
            file_path: path.to_string_lossy().into_owned(),
            library_id: "library-1".to_string(),
            root_paths: roots
                .iter()
                .map(|root| root.to_string_lossy().into_owned())
                .collect(),
        }
    }

    #[test]
    fn reused_root_verdicts_sweep_and_refuse_the_same_rows_as_per_row_checks() {
        let temp = tempfile::tempdir().expect("temp dir");
        let mounted = temp.path().join("Emberfall");
        let empty = temp.path().join("Cinderwake");
        let unmounted = temp.path().join("Ashgrove");
        let linked = temp.path().join("Ashgrove Link");
        std::fs::create_dir_all(mounted.join("Season 01")).expect("mounted root");
        std::fs::create_dir_all(&empty).expect("empty root");
        std::fs::write(mounted.join("Season 01").join("present.mkv"), b"x").expect("present");
        #[cfg(unix)]
        std::os::unix::fs::symlink(&mounted, &linked).expect("symlinked root");

        // More rows than one window, so verdicts are both reused and renewed.
        let mut files = Vec::new();
        for index in 0..(ORPHAN_SWEEP_PROBES_PER_PASS * 2 + 37) {
            let id = format!("file-{index:04}");
            let row = match index % 7 {
                0 => sweep_row(
                    &id,
                    &mounted.join("Season 01").join("present.mkv"),
                    &[&mounted],
                ),
                1 => sweep_row(
                    &id,
                    &mounted.join("Season 01").join(format!("gone-{index}.mkv")),
                    &[&mounted],
                ),
                2 => sweep_row(&id, &empty.join(format!("gone-{index}.mkv")), &[&empty]),
                3 => sweep_row(
                    &id,
                    &unmounted.join(format!("gone-{index}.mkv")),
                    &[&unmounted],
                ),
                4 => sweep_row(
                    &id,
                    &temp.path().join(format!("outside-{index}.mkv")),
                    &[&mounted],
                ),
                5 => sweep_row(&id, &linked.join(format!("gone-{index}.mkv")), &[&linked]),
                _ => sweep_row(
                    &id,
                    &mounted.join("Season 01").join("present.mkv"),
                    &[&empty, &mounted],
                ),
            };
            files.push(row);
        }

        let expected = files.iter().map(per_row_probe_label).collect::<Vec<_>>();
        let mut root_checks = OrphanSweepRootChecks::new();
        let actual = files
            .iter()
            .map(|row| probe_label(&probe_orphan_media_file(row, &mut root_checks)))
            .collect::<Vec<_>>();
        assert_eq!(actual, expected);
        let empty_reason = crate::FsSafetyReason::ConfiguredMediaRootEmpty;
        let mut required = vec![
            "present".to_string(),
            "orphan".to_string(),
            format!("refused:{empty_reason}"),
            format!(
                "refused:{}",
                crate::FsSafetyReason::ConfiguredMediaRootUnavailable
            ),
            format!(
                "refused:{}",
                crate::delete_refusal::DeleteRefusal::PathOutsideRoots
            ),
        ];
        if cfg!(unix) {
            required.push(format!(
                "refused:{}",
                crate::FsSafetyReason::ConfiguredMediaRootSymlink
            ));
        }
        for label in &required {
            assert!(
                expected.iter().any(|seen| seen == label),
                "the fixture must produce {label}: {expected:?}"
            );
        }
    }

    #[test]
    fn a_root_that_empties_mid_sweep_is_refused_from_the_next_window() {
        let temp = tempfile::tempdir().expect("temp dir");
        let root = temp.path().join("Emberfall");
        std::fs::create_dir_all(&root).expect("root");
        let marker = root.join("mounted");
        std::fs::write(&marker, b"x").expect("marker");

        // Every row's file is missing, so a row is an orphan exactly while its
        // root is believed available.
        let files = (0..(ORPHAN_SWEEP_PROBES_PER_PASS * 2 + 10))
            .map(|index| {
                sweep_row(
                    &format!("file-{index:04}"),
                    &root.join(format!("gone-{index}.mkv")),
                    &[&root],
                )
            })
            .collect::<Vec<_>>();

        let disconnect_after = 10;
        let mut root_checks = OrphanSweepRootChecks::new();
        let mut labels = Vec::new();
        for (index, row) in files.iter().enumerate() {
            if index == disconnect_after {
                // The share drops: the mount point is left as an empty folder.
                std::fs::remove_file(&marker).expect("unmount");
            }
            labels.push(probe_label(&probe_orphan_media_file(row, &mut root_checks)));
        }

        let first_refused = labels
            .iter()
            .position(|label| label != "orphan")
            .expect("the emptied root must be refused");
        assert_eq!(
            first_refused, ORPHAN_SWEEP_PROBES_PER_PASS,
            "the root is re-proven when the next window starts"
        );
        let refused_empty = format!(
            "refused:{}",
            crate::FsSafetyReason::ConfiguredMediaRootEmpty
        );
        assert!(
            labels[first_refused..]
                .iter()
                .all(|label| *label == refused_empty),
            "{labels:?}"
        );
    }

    fn test_library() -> RecycleEntryLibrary {
        RecycleEntryLibrary {
            id: "library-1".to_string(),
            name: "Library".to_string(),
        }
    }

    #[test]
    fn recycle_library_root_paths_use_raw_media_root_for_filesystem_policy() {
        let library = test_library();
        let roots = vec![RecycleRootLibrary {
            media_root: r"/tmp/media\raw".to_string(),
            normalized_media_root: "/tmp/media/raw".to_string(),
            library: library.clone(),
        }];

        let policy_roots = recycle_library_root_paths(&library, &roots);
        assert_eq!(policy_roots, vec![PathBuf::from(r"/tmp/media\raw")]);

        #[cfg(not(windows))]
        assert!(
            !recycle_restore_destination_is_under_library_roots(
                Path::new("/tmp/media/raw/Movie.mkv"),
                &policy_roots
            ),
            "non-Windows restore validation must fail closed for ambiguous raw roots"
        );
    }

    #[test]
    fn recycle_restore_destination_accepts_normal_raw_root() {
        let library = test_library();
        let roots = vec![RecycleRootLibrary {
            media_root: "/tmp/media".to_string(),
            normalized_media_root: "/tmp/media".to_string(),
            library: library.clone(),
        }];

        let policy_roots = recycle_library_root_paths(&library, &roots);
        assert!(
            recycle_restore_destination_is_under_library_roots(
                Path::new("/tmp/media/Movie.mkv"),
                &policy_roots
            ),
            "normal raw roots should still allow file destinations under the root"
        );
    }
}
