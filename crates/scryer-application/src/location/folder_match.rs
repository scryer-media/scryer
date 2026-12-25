//! Folder-match correction: change which existing folder a title owns (US1).
//!
//! This is the one location workflow that never touches file content. It moves
//! catalog ownership of a directory from one title to another (or from nobody to
//! a title) and rebuilds the media associations derived from that ownership by
//! rescanning. Nothing on disk is created, renamed, moved, or deleted
//! (FR-002, FR-014, SC-001).
//!
//! The workflow is built on the folder-ownership seams in
//! [`crate::folder_ownership`]: a title's owned folder is a single stored path on
//! the title row, and every media association is derived from what a scan finds
//! under it. That makes the correction two commits and a rebuild rather than a
//! file operation.
//!
//! ## Atomicity (FR-008)
//!
//! The repositories are per-entity and expose no cross-entity transaction, so
//! swap and takeover are made atomic *from the user's perspective* by a
//! compensating transaction rather than a database one:
//!
//! 1. **Validate** everything that can be checked before any write.
//! 2. **Commit ownership** — one `folder_path` write per title. If the second
//!    write fails, the first is reverted, so no title is left holding a folder
//!    the other still claims.
//! 3. **Rebuild** — detach the associations that came from each title's former
//!    folder, then rescan. A failure here restores both `folder_path` values and
//!    rescans the original folders, which rebuilds the detached associations
//!    from the files still sitting untouched on disk.
//!
//! The rebuild is reversible precisely because associations are derived: the
//! files never moved, so rescanning the original folder reproduces the rows the
//! detach removed.

use std::path::Path;

use scryer_domain::{Library, LibraryRoot, MediaFacet, Title, User};
use serde::{Deserialize, Serialize};

use crate::catalog_workflow::library_path_is_under_root;
use crate::folder_ownership::{
    detach_title_media_in_folder, detach_title_media_in_folder_except, title_folder_path,
    title_owns_folder,
};
use crate::library_scan_unmatched::{
    LibraryScanReason, build_title_bound_unmatched_scan_item, clear_library_scan_unmatched_item,
    persist_library_scan_unmatched_item,
};
use crate::stored_paths::{
    path_to_stored_string, stored_path_is_within_folder, stored_path_to_path_buf,
};
use crate::{AppError, AppResult, AppUseCase, LibraryScanSummary};

/// How the selected folder relates to the title being edited (FR-002).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FolderMatchOwnership {
    /// No title in the library claims the folder.
    Unowned,
    /// The title being edited already owns it; selecting it is a no-op (FR-005).
    OwnedByThisTitle,
    /// Another title owns it; it is never taken silently (FR-006).
    OwnedByAnotherTitle,
}

impl FolderMatchOwnership {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Unowned => "unowned",
            Self::OwnedByThisTitle => "owned_by_this_title",
            Self::OwnedByAnotherTitle => "owned_by_another_title",
        }
    }
}

/// How the user chose to settle the selected folder's ownership.
///
/// Modeled as one input rather than separate mutations so the caller sends the
/// same request shape in every case and the backend, not the client, decides
/// which resolutions a given folder actually admits. [`Self::Assign`] is the
/// default and is *rejected* against an owned folder, which is what makes
/// "reject" the default outcome of a conflict (FR-006).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "snake_case")]
pub enum FolderMatchResolution {
    /// Claim an unowned folder.
    #[default]
    Assign,
    /// Trade folders with the current owner; each title ends up with the other's
    /// former folder (FR-006).
    Swap,
    /// Take the folder; the former owner becomes unmatched and needs repair
    /// (FR-007).
    TakeOver,
}

impl FolderMatchResolution {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Assign => "assign",
            Self::Swap => "swap",
            Self::TakeOver => "take_over",
        }
    }
}

/// What actually happened when the change was applied.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FolderMatchOutcome {
    /// The title already owned the folder; nothing was submitted (FR-005).
    AlreadyOwned,
    /// An unowned folder became the title's folder (FR-003).
    Assigned,
    /// Two titles traded folders (FR-006).
    Swapped,
    /// The folder changed hands and the former owner is now unmatched (FR-007).
    TakenOver,
}

impl FolderMatchOutcome {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AlreadyOwned => "already_owned",
            Self::Assigned => "assigned",
            Self::Swapped => "swapped",
            Self::TakenOver => "taken_over",
        }
    }
}

/// Minimal identification of a title involved in the change.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FolderMatchTitleRef {
    pub title_id: String,
    pub title_name: String,
    /// The folder this title owns, or `None` when it owns none.
    pub folder_path: Option<String>,
}

impl FolderMatchTitleRef {
    fn from_title(title: &Title) -> Self {
        Self {
            title_id: title.id.clone(),
            title_name: title.name.clone(),
            folder_path: title_folder_path(title).map(str::to_string),
        }
    }
}

/// The title left without a folder by a takeover, and how it surfaces for repair
/// (FR-007, SC-008).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct DisplacedTitleRepair {
    pub title_id: String,
    pub title_name: String,
    /// The folder it no longer owns.
    pub previous_folder_path: String,
    /// Reason code recorded on its unmatched-discovery item.
    pub repair_reason_code: crate::StoredPendingImportReason,
}

/// Everything the **Change folder** dialog must state before the user confirms
/// (FR-002).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ChangeTitleFolderPreview {
    pub title: FolderMatchTitleRef,
    pub facet: MediaFacet,
    pub library_id: String,
    pub library_name: String,
    /// Root containing the title's current folder, when it has one.
    pub current_root_id: Option<String>,
    pub current_root_path: Option<String>,
    pub selected_folder_path: String,
    /// Root containing the selected folder. Always one of the title's current
    /// library roots — candidates outside them are rejected (FR-001).
    pub selected_root_id: String,
    pub selected_root_path: String,
    pub ownership: FolderMatchOwnership,
    /// The other title holding the selected folder, when there is one.
    pub current_owner: Option<FolderMatchTitleRef>,
    /// Tracked media rows the title currently has inside its existing folder.
    pub current_folder_tracked_media_count: u32,
    /// Tracked media rows inside the selected folder, counted across the title
    /// being edited and the selected folder's owner.
    pub selected_folder_tracked_media_count: u32,
    /// Always `false`. Stated explicitly because the dialog must say so
    /// (FR-002) and because every other location workflow can move files.
    pub files_will_move: bool,
    /// True when the selected folder is the one the title already owns; the UI
    /// explains and submits nothing (FR-005).
    pub no_op: bool,
    /// The resolutions this exact selection admits.
    pub available_resolutions: Vec<FolderMatchResolution>,
}

/// The applied result, including anything the user must now go repair.
///
/// Not serialized: this is a response, never a persisted record, and it carries
/// [`LibraryScanSummary`] straight through.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangeTitleFolderResult {
    pub outcome: FolderMatchOutcome,
    /// The edited title after the change.
    pub title: FolderMatchTitleRef,
    /// The folder the edited title owned before, when it owned one.
    pub previous_folder_path: Option<String>,
    /// Media associations detached because they came from a folder a title gave
    /// up. Counts both titles in a swap.
    pub detached_media_file_count: u32,
    /// Rescan of the edited title's new folder; `None` for a no-op.
    pub scan: Option<LibraryScanSummary>,
    /// The other title after a swap, with the folder it received.
    pub swapped_title: Option<FolderMatchTitleRef>,
    /// Rescan of the swapped title's new folder.
    pub swapped_title_scan: Option<LibraryScanSummary>,
    /// The title left unmatched by a takeover.
    pub displaced_title: Option<DisplacedTitleRepair>,
}

/// Everything both the preview and the apply need, resolved and validated once.
struct FolderMatchContext {
    title: Title,
    library: Library,
    selected_folder: String,
    selected_root: LibraryRoot,
    current_root: Option<LibraryRoot>,
    /// The other title owning `selected_folder`, when there is one.
    owner: Option<Title>,
    /// The title's recorded folder is a library root or holds one. Such a
    /// record is damage to correct, not a folder another title can be given.
    current_folder_spans_a_library_root: bool,
}

impl FolderMatchContext {
    fn ownership(&self) -> FolderMatchOwnership {
        if title_owns_folder(&self.title, &stored_path_to_path_buf(&self.selected_folder)) {
            FolderMatchOwnership::OwnedByThisTitle
        } else if self.owner.is_some() {
            FolderMatchOwnership::OwnedByAnotherTitle
        } else {
            FolderMatchOwnership::Unowned
        }
    }

    fn current_folder(&self) -> Option<&str> {
        title_folder_path(&self.title)
    }

    fn available_resolutions(&self) -> Vec<FolderMatchResolution> {
        match self.ownership() {
            // Nothing to submit, so nothing to offer (FR-005).
            FolderMatchOwnership::OwnedByThisTitle => Vec::new(),
            FolderMatchOwnership::Unowned => vec![FolderMatchResolution::Assign],
            // Cancel is the third option and lives in the client: it is the
            // absence of a request, not a resolution the backend performs.
            FolderMatchOwnership::OwnedByAnotherTitle => {
                let mut resolutions = Vec::new();
                // Trading folders needs a folder to trade.
                if self.current_folder().is_some() && !self.current_folder_spans_a_library_root {
                    resolutions.push(FolderMatchResolution::Swap);
                }
                resolutions.push(FolderMatchResolution::TakeOver);
                resolutions
            }
        }
    }
}

/// Count the media rows of `title_id` that live inside `folder`.
async fn tracked_media_count_in_folder(
    app: &AppUseCase,
    title_id: &str,
    folder: &str,
) -> AppResult<u32> {
    let count = app
        .services
        .library
        .media_files
        .list_media_file_summaries_for_title(title_id)
        .await?
        .into_iter()
        .filter(|media_file| stored_path_is_within_folder(folder, &media_file.file_path))
        .count();
    Ok(count as u32)
}

impl AppUseCase {
    async fn resolve_folder_match_context(
        &self,
        actor: &User,
        title_id: &str,
        folder_path: &str,
    ) -> AppResult<FolderMatchContext> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })?;
        // FR-083: management permission on the library that owns the title. Both
        // titles in a swap or takeover live in that same library, so one check
        // covers the whole operation.
        self.require_library_management_permission(actor, &title.library_id)
            .await?;

        let library = self
            .services
            .catalog
            .libraries
            .get_by_id(&title.library_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::location::LIBRARY_NOT_FOUND,
                    format!("library {}", title.library_id),
                )
            })?;

        let selected_folder = folder_path.trim();
        if selected_folder.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::location::FOLDER_PATH_REQUIRED,
                "folder path is required",
            ));
        }
        // The root check below compares spellings, so `root/../elsewhere`
        // would pass for a folder inside the root.
        if crate::title_folder_rules::path_has_dot_segments(selected_folder) {
            return Err(AppError::validation_refused(
                crate::error_reasons::location::PATH_COMPONENT_INVALID,
                format!("folder {selected_folder} must not contain . or .. components"),
            ));
        }
        let selected_folder = path_to_stored_string(stored_path_to_path_buf(selected_folder));

        // FR-001: candidates are restricted to the title's current library roots.
        let selected_root = library
            .roots
            .iter()
            .find(|root| library_path_is_under_root(&selected_folder, &root.path))
            .cloned()
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::location::FOLDER_NOT_INSIDE_ROOT_LIBRARY,
                    format!(
                        "folder {} is not inside a root of library {}",
                        crate::stored_paths::stored_path_to_display_string(&selected_folder),
                        library.name
                    ),
                )
            })?;

        if crate::folder_ownership::folder_spans_a_library_root(self, &selected_folder).await? {
            return Err(AppError::validation_refused(
                crate::error_reasons::location::FOLDER_NOT_TITLE_BOUNDARY,
                format!(
                    "folder {} is a library root, not a title folder",
                    crate::stored_paths::stored_path_to_display_string(&selected_folder)
                ),
            ));
        }

        let selected_path = stored_path_to_path_buf(&selected_folder);
        let root_path = stored_path_to_path_buf(&selected_root.path);
        let resolved = crate::folder_ownership::resolved_folder_identity(&selected_path)?;
        let resolved_root = crate::folder_ownership::resolved_folder_identity(&root_path)?;
        if resolved == resolved_root || !resolved.starts_with(&resolved_root) {
            return Err(AppError::validation_refused(
                crate::error_reasons::location::PATH_OUTSIDE_LIBRARY_ROOT,
                "selected folder resolves outside its library root",
            ));
        }
        // A title left recorded outside its library with no files cannot get
        // any into a new folder, because imports refuse that record. It may
        // take an empty folder, as long as nobody else's folder is involved.
        let mut empty_folder_repair = false;
        if !title_owns_folder(&title, &selected_path) {
            let empty_allowed = self
                .title_may_take_an_empty_folder(&title, &library)
                .await?;
            let patterns =
                crate::library_discovery::episode_folder_patterns(self, &title.facet).await?;
            let holds_media = crate::library_discovery::ensure_title_boundary_holding_media_unless(
                &selected_path,
                &patterns,
                empty_allowed,
            )
            .await?;
            empty_folder_repair = !holds_media;
        }
        let candidates = self
            .services
            .catalog
            .titles
            .list_delete_preview_info()
            .await?;
        let selected_folder = {
            let title_id = title.id.clone();
            crate::folder_ownership::run_folder_check_blocking(move || {
                let mut checked = crate::folder_ownership::OverlapLeft::new(&selected_folder);
                for candidate in candidates {
                    if candidate.title_id == title_id {
                        continue;
                    }
                    if let Some(folder) = candidate.folder_path
                        && !crate::stored_paths::folder_paths_match(&selected_folder, &folder)
                        && checked.overlaps(&folder)?
                    {
                        // An empty folder is only taken when it touches no
                        // other title's folder; otherwise it is refused as
                        // any empty folder is.
                        if empty_folder_repair {
                            return Err(crate::library_discovery::existing_title_boundary_refusal());
                        }
                        return Err(AppError::validation_refused(
                            crate::error_reasons::location::SELECTED_FOLDER_OVERLAPS_ANOTHER_TITLE_S_FOLDER,
                            "selected folder overlaps another title's folder; no ownership was changed",
                        ));
                    }
                }
                Ok(selected_folder)
            })
            .await?
        };

        let current_root = title_folder_path(&title).and_then(|current| {
            library
                .roots
                .iter()
                .find(|root| library_path_is_under_root(current, &root.path))
                .cloned()
        });

        let owner =
            crate::folder_ownership::find_other_folder_owner(self, &title, &selected_folder)
                .await?;
        let owner = match owner {
            Some(owner) => Some(
                self.services
                    .catalog
                    .titles
                    .get_by_id_without_external_ids(&owner.title_id)
                    .await?
                    // Its facet cannot be read, so it can neither trade
                    // folders nor be made to give this one up.
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            crate::error_reasons::folder_ownership::FOLDER_ALREADY_OWNED_TITLE,
                            format!(
                                "folder {selected_folder} is already owned by title {}",
                                owner.title_name
                            ),
                        )
                    })?,
            ),
            None => None,
        };
        if empty_folder_repair && owner.is_some() {
            return Err(crate::library_discovery::existing_title_boundary_refusal());
        }
        let current_folder_spans_a_library_root =
            crate::folder_ownership::title_folder_spans_a_library_root(self, &title).await?;

        Ok(FolderMatchContext {
            title,
            library,
            selected_folder,
            selected_root,
            current_root,
            owner,
            current_folder_spans_a_library_root,
        })
    }

    /// Whether `title` may be given a selected folder that holds no media:
    /// its recorded folder is outside every root of its library and it has no
    /// tracked media files. The selected folder is already known to be inside
    /// one of those roots.
    async fn title_may_take_an_empty_folder(
        &self,
        title: &Title,
        library: &Library,
    ) -> AppResult<bool> {
        let Some(current) = title_folder_path(title) else {
            return Ok(false);
        };
        if !crate::folder_ownership::folder_is_outside_roots(
            current,
            library.roots.iter().map(|root| root.path.as_str()),
        ) {
            return Ok(false);
        }
        Ok(!self
            .services
            .library
            .media_files
            .title_has_media_files(&title.id)
            .await?)
    }

    /// Describe what changing this title's folder match would do (FR-002).
    ///
    /// Reads only; no ownership is changed and no work is submitted.
    pub async fn change_title_folder_preview(
        &self,
        actor: &User,
        title_id: &str,
        folder_path: &str,
    ) -> AppResult<ChangeTitleFolderPreview> {
        let context = self
            .resolve_folder_match_context(actor, title_id, folder_path)
            .await?;
        let ownership = context.ownership();

        let current_folder_tracked_media_count = match context.current_folder() {
            Some(current) => {
                tracked_media_count_in_folder(self, &context.title.id, current).await?
            }
            None => 0,
        };

        // Counted over the edited title and the selected folder's owner. Those
        // are the only two titles whose associations this workflow can touch;
        // sweeping the whole library would mean loading every media row in it to
        // fill in a dialog.
        let mut selected_folder_tracked_media_count =
            tracked_media_count_in_folder(self, &context.title.id, &context.selected_folder)
                .await?;
        if let Some(owner) = context.owner.as_ref() {
            selected_folder_tracked_media_count +=
                tracked_media_count_in_folder(self, &owner.id, &context.selected_folder).await?;
        }

        Ok(ChangeTitleFolderPreview {
            title: FolderMatchTitleRef::from_title(&context.title),
            facet: context.title.facet.clone(),
            library_id: context.library.id.clone(),
            library_name: context.library.name.clone(),
            current_root_id: context.current_root.as_ref().map(|root| root.id.clone()),
            current_root_path: context.current_root.as_ref().map(|root| root.path.clone()),
            selected_folder_path: context.selected_folder.clone(),
            selected_root_id: context.selected_root.id.clone(),
            selected_root_path: context.selected_root.path.clone(),
            ownership,
            current_owner: context.owner.as_ref().map(FolderMatchTitleRef::from_title),
            current_folder_tracked_media_count,
            selected_folder_tracked_media_count,
            // FR-002/FR-014: folder-match correction adopts an existing folder.
            files_will_move: false,
            no_op: ownership == FolderMatchOwnership::OwnedByThisTitle,
            available_resolutions: context.available_resolutions(),
        })
    }

    /// Apply a folder-match correction (FR-003, FR-005–FR-008).
    ///
    /// Only folder ownership and the media associations derived from it change:
    /// metadata identity, monitoring, quality settings, tags, history, and
    /// requests are never read or written here (FR-004).
    pub async fn apply_title_folder_change(
        &self,
        actor: &User,
        title_id: &str,
        folder_path: &str,
        resolution: FolderMatchResolution,
    ) -> AppResult<ChangeTitleFolderResult> {
        let started = std::time::Instant::now();
        let context = self
            .resolve_folder_match_context(actor, title_id, folder_path)
            .await?;

        // FR-084: a running location operation's plan is built against the very
        // folder ownership this workflow rewrites. Both the edited title and,
        // in a conflict, the candidate folder's owner must be unowned.
        let mut guarded_titles = vec![crate::location::ownership_guard::OwnedEntity::Title(
            title_id.to_string(),
        )];
        if let Some(owner) = context.owner.as_ref() {
            guarded_titles.push(crate::location::ownership_guard::OwnedEntity::Title(
                owner.id.clone(),
            ));
        }
        self.ensure_location_ownership_allows(
            &crate::location::ownership_guard::FOLDER_MATCH_ENTRY,
            &guarded_titles,
        )
        .await?;

        let mut affected_ids = vec![title_id.to_string()];
        if let Some(owner) = context.owner.as_ref() {
            affected_ids.push(owner.id.clone());
        }
        let cached_media = if context.ownership() != FolderMatchOwnership::OwnedByThisTitle {
            self.services
                .library
                .media_files
                .list_media_files_for_titles(&affected_ids)
                .await?
        } else {
            Vec::new()
        };
        tracing::info!(
            title_id,
            elapsed_ms = started.elapsed().as_millis() as u64,
            "folder change validation completed"
        );
        let result = match (context.ownership(), resolution) {
            // FR-005: an explicit no-op with an explanation, whatever the caller
            // asked for. Nothing is submitted.
            (FolderMatchOwnership::OwnedByThisTitle, _) => Ok(ChangeTitleFolderResult {
                outcome: FolderMatchOutcome::AlreadyOwned,
                title: FolderMatchTitleRef::from_title(&context.title),
                previous_folder_path: context.current_folder().map(str::to_string),
                detached_media_file_count: 0,
                scan: None,
                swapped_title: None,
                swapped_title_scan: None,
                displaced_title: None,
            }),
            (FolderMatchOwnership::Unowned, FolderMatchResolution::Assign) => {
                self.apply_folder_assignment(actor, context).await
            }
            (FolderMatchOwnership::Unowned, resolution) => Err(AppError::validation_refused(
                crate::error_reasons::location::FOLDER_NOT_OWNED_ANOTHER_TITLE,
                format!(
                    "folder {} is not owned by another title; resolution {} does not apply",
                    crate::stored_paths::stored_path_to_display_string(&context.selected_folder),
                    resolution.as_str()
                ),
            )),
            // FR-006: never silently stolen. The default resolution refuses and
            // names the owner so the caller can offer swap or take over.
            (FolderMatchOwnership::OwnedByAnotherTitle, FolderMatchResolution::Assign) => {
                let owner = context.owner.as_ref().expect("owner present");
                Err(AppError::validation_refused(
                    crate::error_reasons::location::FOLDER_ALREADY_OWNED_TITLE,
                    format!(
                        "folder {} is already owned by title {}; choose swap or take over",
                        crate::stored_paths::stored_path_to_display_string(
                            &context.selected_folder
                        ),
                        owner.name
                    ),
                ))
            }
            (FolderMatchOwnership::OwnedByAnotherTitle, FolderMatchResolution::Swap) => {
                self.apply_folder_swap(actor, context).await
            }
            (FolderMatchOwnership::OwnedByAnotherTitle, FolderMatchResolution::TakeOver) => {
                self.apply_folder_takeover(actor, context).await
            }
        };
        if !cached_media.is_empty()
            && let Err(error) = self
                .restore_folder_reconciliation_analysis(&affected_ids, &cached_media)
                .await
        {
            tracing::warn!(title_id, %error, "could not restore cached folder analysis; normal scan can rebuild it");
        }
        tracing::info!(
            title_id,
            elapsed_ms = started.elapsed().as_millis() as u64,
            succeeded = result.is_ok(),
            "folder change completed"
        );
        result
    }

    /// Write (or clear) titles' owned folders, all or none. The single commit
    /// primitive every path below uses, so compensation is always the same
    /// call in reverse.
    async fn commit_title_folders(&self, writes: &[crate::TitleFolderWrite]) -> AppResult<()> {
        let started = std::time::Instant::now();
        let result = self
            .services
            .catalog
            .titles
            .assign_title_folders(writes)
            .await;
        let title_ids = writes
            .iter()
            .map(|write| write.title_id.as_str())
            .collect::<Vec<_>>();
        tracing::info!(
            title_ids = ?title_ids,
            elapsed_ms = started.elapsed().as_millis() as u64,
            succeeded = result.is_ok(),
            "folder ownership write completed"
        );
        result
    }

    /// Put titles' folders back and rebuild what the failed attempt detached.
    ///
    /// Each restore is `(title, folder to put back, folder this flow
    /// assigned)`. A write expects the folder this flow assigned, so a title
    /// whose folder something else changed while the attempt ran is left as
    /// it now is.
    ///
    /// Best-effort by construction: it runs while another error is already on
    /// its way to the caller, so a second failure is logged rather than
    /// replacing the original cause.
    async fn restore_title_folders(
        &self,
        actor: &User,
        restores: &[(&str, Option<&str>, Option<&str>)],
    ) {
        let writes = restores
            .iter()
            .map(|(title_id, folder, assigned)| {
                match folder {
                    Some(folder) => crate::TitleFolderWrite::assign(*title_id, *folder),
                    None => crate::TitleFolderWrite::clear(*title_id),
                }
                .expecting(assigned.map(str::to_string))
            })
            .collect::<Vec<_>>();
        let title_ids = restores
            .iter()
            .map(|(title_id, _, _)| *title_id)
            .collect::<Vec<_>>();
        match self.commit_title_folders(&writes).await {
            Ok(()) => {}
            Err(error) if crate::folder_ownership::title_folder_write_lost(&error) => {
                tracing::warn!(
                    title_ids = ?title_ids,
                    reason = error.validation_reason().unwrap_or_default(),
                    "not restoring title folders after a folder-match failure: they changed since this attempt assigned them"
                );
                return;
            }
            Err(error) => {
                tracing::error!(
                    title_ids = ?title_ids,
                    %error,
                    "failed to restore title folder ownership after a folder-match failure"
                );
                return;
            }
        }
        for (title_id, folder, _) in restores {
            if folder.is_none() {
                continue;
            }
            if let Err(error) = self.reconcile_title_folder(actor, title_id).await {
                tracing::error!(
                    title_id = %title_id,
                    %error,
                    "restored title folder ownership but could not rebuild its media associations"
                );
            }
        }
    }

    /// FR-003: an unowned destination.
    async fn apply_folder_assignment(
        &self,
        actor: &User,
        context: FolderMatchContext,
    ) -> AppResult<ChangeTitleFolderResult> {
        let previous_folder = context.current_folder().map(str::to_string);
        let title_id = context.title.id.clone();

        self.commit_title_folders(&[crate::TitleFolderWrite::assign(
            &title_id,
            &context.selected_folder,
        )
        .expecting(previous_folder.clone())])
            .await?;
        let restore = [(
            title_id.as_str(),
            previous_folder.as_deref(),
            Some(context.selected_folder.as_str()),
        )];

        let mut detached = 0;
        if let Some(previous) = previous_folder.as_deref() {
            detached = match detach_title_media_in_folder_except(
                self,
                &title_id,
                &stored_path_to_path_buf(previous),
                Some(&context.selected_folder),
            )
            .await
            {
                Ok(detached) => detached,
                Err(error) => {
                    self.restore_title_folders(actor, &restore).await;
                    return Err(error);
                }
            };
        }

        // The folder now has an owner, so it is no longer awaiting a match. The
        // old folder is left unowned, which is what puts it back in front of
        // unmatched discovery on the next scan (FR-003).
        if let Err(error) = self
            .clear_folder_match_unmatched_item(&context, &context.selected_folder)
            .await
        {
            self.restore_title_folders(actor, &restore).await;
            return Err(error);
        }

        let scan = match self.reconcile_title_folder(actor, &title_id).await {
            Ok(scan) => scan,
            Err(error) => {
                self.restore_title_folders(actor, &restore).await;
                return Err(error);
            }
        };

        let title = self.reload_folder_match_title(&title_id).await?;
        Ok(ChangeTitleFolderResult {
            outcome: FolderMatchOutcome::Assigned,
            title: FolderMatchTitleRef::from_title(&title),
            previous_folder_path: previous_folder,
            detached_media_file_count: detached,
            scan: Some(scan),
            swapped_title: None,
            swapped_title_scan: None,
            displaced_title: None,
        })
    }

    /// FR-006 + FR-008: both titles end up owning the other's former folder, or
    /// neither changes.
    async fn apply_folder_swap(
        &self,
        actor: &User,
        context: FolderMatchContext,
    ) -> AppResult<ChangeTitleFolderResult> {
        let owner = context.owner.as_ref().expect("owner present").clone();
        let title_folder = context
            .current_folder()
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::location::TITLE_OWNS_NO_FOLDER_SWAP,
                    format!(
                        "title {} owns no folder to swap; take over the folder instead",
                        context.title.name
                    ),
                )
            })?
            .to_string();
        // Swapping would hand the library root to the other title, whose
        // rescan would then read every file under it as its own.
        if context.current_folder_spans_a_library_root {
            return Err(AppError::validation_refused(
                crate::error_reasons::location::RECORDED_FOLDER_LIBRARY_ROOT_NOT_FOLDER_SWAP,
                format!(
                    "the recorded folder for {} ({}) is a library root, not a folder to swap; take over the folder instead",
                    context.title.name,
                    crate::stored_paths::stored_path_to_display_string(&title_folder)
                ),
            ));
        }
        let owner_folder = title_folder_path(&owner)
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "title {} was reported as the owner of {} but owns no folder",
                    owner.name, context.selected_folder
                ))
            })?
            .to_string();

        let title_id = context.title.id.clone();
        let owner_id = owner.id.clone();

        // Both sides commit in one write, so the two titles never both claim
        // one folder and never end up with only half of the swap.
        self.commit_title_folders(&[
            crate::TitleFolderWrite::assign(&title_id, &owner_folder)
                .expecting(Some(title_folder.clone())),
            crate::TitleFolderWrite::assign(&owner_id, &title_folder)
                .expecting(Some(owner_folder.clone())),
        ])
        .await?;

        let rebuild = self
            .rebuild_swapped_titles(actor, &title_id, &title_folder, &owner_id, &owner_folder)
            .await;
        let (detached, scan, owner_scan) = match rebuild {
            Ok(rebuilt) => rebuilt,
            Err(error) => {
                self.restore_title_folders(
                    actor,
                    &[
                        (
                            title_id.as_str(),
                            Some(title_folder.as_str()),
                            Some(owner_folder.as_str()),
                        ),
                        (
                            owner_id.as_str(),
                            Some(owner_folder.as_str()),
                            Some(title_folder.as_str()),
                        ),
                    ],
                )
                .await;
                return Err(error);
            }
        };

        let title = self.reload_folder_match_title(&title_id).await?;
        let owner = self.reload_folder_match_title(&owner_id).await?;
        Ok(ChangeTitleFolderResult {
            outcome: FolderMatchOutcome::Swapped,
            title: FolderMatchTitleRef::from_title(&title),
            previous_folder_path: Some(title_folder),
            detached_media_file_count: detached,
            scan: Some(scan),
            swapped_title: Some(FolderMatchTitleRef::from_title(&owner)),
            swapped_title_scan: Some(owner_scan),
            displaced_title: None,
        })
    }

    /// Detach both titles' associations to the folders they gave up, then rescan
    /// both. Any error aborts before the caller commits to the new state.
    async fn rebuild_swapped_titles(
        &self,
        actor: &User,
        title_id: &str,
        title_folder: &str,
        owner_id: &str,
        owner_folder: &str,
    ) -> AppResult<(u32, LibraryScanSummary, LibraryScanSummary)> {
        let mut detached =
            detach_title_media_in_folder(self, title_id, &stored_path_to_path_buf(title_folder))
                .await?;
        detached +=
            detach_title_media_in_folder(self, owner_id, &stored_path_to_path_buf(owner_folder))
                .await?;
        let scan = self.reconcile_title_folder(actor, title_id).await?;
        let owner_scan = self.reconcile_title_folder(actor, owner_id).await?;
        Ok((detached, scan, owner_scan))
    }

    /// FR-007 + FR-008: the edited title takes the folder; the former owner is
    /// left unmatched and surfaced for repair.
    async fn apply_folder_takeover(
        &self,
        actor: &User,
        context: FolderMatchContext,
    ) -> AppResult<ChangeTitleFolderResult> {
        let owner = context.owner.as_ref().expect("owner present").clone();
        let owner_folder = title_folder_path(&owner)
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "title {} was reported as the owner of {} but owns no folder",
                    owner.name, context.selected_folder
                ))
            })?
            .to_string();
        let previous_folder = context.current_folder().map(str::to_string);
        let title_id = context.title.id.clone();
        let owner_id = owner.id.clone();

        // The release and the claim are one write: there is no moment when
        // two titles own the folder, or when nobody does.
        self.commit_title_folders(&[
            crate::TitleFolderWrite::clear(&owner_id).expecting(Some(owner_folder.clone())),
            crate::TitleFolderWrite::assign(&title_id, &context.selected_folder)
                .expecting(previous_folder.clone()),
        ])
        .await?;

        let rebuild = self
            .rebuild_taken_over_title(
                actor,
                &title_id,
                previous_folder.as_deref(),
                &owner_id,
                &owner_folder,
            )
            .await;
        let (detached, scan) = match rebuild {
            Ok(rebuilt) => rebuilt,
            Err(error) => {
                self.restore_title_folders(
                    actor,
                    &[
                        (
                            title_id.as_str(),
                            previous_folder.as_deref(),
                            Some(context.selected_folder.as_str()),
                        ),
                        (owner_id.as_str(), Some(owner_folder.as_str()), None),
                    ],
                )
                .await;
                return Err(error);
            }
        };

        // Clearing first is load-bearing, not tidying: the unmatched store keeps
        // an existing row's `ignored` status when a pending row is upserted over
        // it, so a folder someone had previously ignored would swallow the
        // repair item the displaced title needs.
        self.clear_folder_match_unmatched_item(&context, &context.selected_folder)
            .await?;
        self.record_displaced_title_repair(&context, &owner, &owner_folder)
            .await?;

        let title = self.reload_folder_match_title(&title_id).await?;
        Ok(ChangeTitleFolderResult {
            outcome: FolderMatchOutcome::TakenOver,
            title: FolderMatchTitleRef::from_title(&title),
            previous_folder_path: previous_folder,
            detached_media_file_count: detached,
            scan: Some(scan),
            swapped_title: None,
            swapped_title_scan: None,
            displaced_title: Some(DisplacedTitleRepair {
                title_id: owner.id,
                title_name: owner.name,
                previous_folder_path: owner_folder,
                repair_reason_code: LibraryScanReason::FolderOwnershipChangedByUser.into(),
            }),
        })
    }

    async fn rebuild_taken_over_title(
        &self,
        actor: &User,
        title_id: &str,
        previous_folder: Option<&str>,
        displaced_id: &str,
        taken_folder: &str,
    ) -> AppResult<(u32, LibraryScanSummary)> {
        // The displaced title's rows point into a folder it no longer owns.
        let mut detached = detach_title_media_in_folder(
            self,
            displaced_id,
            &stored_path_to_path_buf(taken_folder),
        )
        .await?;
        if let Some(previous) = previous_folder {
            detached += detach_title_media_in_folder_except(
                self,
                title_id,
                &stored_path_to_path_buf(previous),
                Some(taken_folder),
            )
            .await?;
        }
        let scan = self.reconcile_title_folder(actor, title_id).await?;
        Ok((detached, scan))
    }

    async fn reload_folder_match_title(&self, title_id: &str) -> AppResult<Title> {
        self.services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {title_id}"),
                )
            })
    }

    async fn clear_folder_match_unmatched_item(
        &self,
        context: &FolderMatchContext,
        folder: &str,
    ) -> AppResult<()> {
        clear_library_scan_unmatched_item(self, &context.title.facet, &context.library.id, folder)
            .await
    }

    /// Put the displaced title into the unmatched/repair experience with the
    /// documented reason (FR-007, SC-008).
    async fn record_displaced_title_repair(
        &self,
        context: &FolderMatchContext,
        displaced: &Title,
        displaced_folder: &str,
    ) -> AppResult<()> {
        let display_name =
            folder_display_name(displaced_folder).unwrap_or_else(|| displaced.name.clone());
        let item = build_title_bound_unmatched_scan_item(
            &displaced.facet,
            &context.library.id,
            &displaced.id,
            None,
            &context.selected_root.path,
            displaced_folder,
            &display_name,
            &displaced.name,
            displaced.year.map(|year| year as u32),
            LibraryScanReason::FolderOwnershipChangedByUser,
            // Folder-shaped, so there is no single file size to record.
            None,
        );
        persist_library_scan_unmatched_item(self, &item).await?;
        tracing::info!(
            title_id = %displaced.id,
            folder_path = %displaced_folder,
            reason_code = %LibraryScanReason::FolderOwnershipChangedByUser,
            "title displaced by a folder takeover now needs repair"
        );
        Ok(())
    }
}

fn folder_display_name(folder: &str) -> Option<String> {
    Path::new(&stored_path_to_path_buf(folder))
        .file_name()
        .and_then(|name| name.to_str())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assign_is_the_default_resolution_so_owned_folders_reject_by_default() {
        assert_eq!(
            FolderMatchResolution::default(),
            FolderMatchResolution::Assign
        );
    }

    #[test]
    fn resolution_and_outcome_wire_values_are_stable() {
        assert_eq!(FolderMatchResolution::Swap.as_str(), "swap");
        assert_eq!(FolderMatchResolution::TakeOver.as_str(), "take_over");
        assert_eq!(FolderMatchOutcome::AlreadyOwned.as_str(), "already_owned");
        assert_eq!(
            FolderMatchOwnership::OwnedByAnotherTitle.as_str(),
            "owned_by_another_title"
        );
    }

    #[test]
    fn folder_display_name_uses_the_leaf_directory() {
        assert_eq!(
            folder_display_name("/library/Movies/Some Movie (2024)"),
            Some("Some Movie (2024)".to_string())
        );
    }
}
