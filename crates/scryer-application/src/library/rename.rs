use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::ops::ControlFlow;
use std::path::{Path, PathBuf};

use async_trait::async_trait;
use scryer_domain::{
    Collection, DomainEventPayload, Episode, ImportType, MediaFacet, MediaFileRenamedEventData,
    Title, User,
};
use serde::{Deserialize, Serialize};
use tracing::warn;

use crate::disk::{Disk, EntryKind, Removal, Remove};

use futures_util::stream::{StreamExt, TryStreamExt};

use crate::activity::NotificationMediaUpdate;
use crate::catalog_workflow::{HydrationSource, HydrationTarget};
use crate::catalog_workflow::{
    LibraryRootFolder, library_path_is_under_root, library_root_id_containing_path,
};
use crate::domain_events::{
    created_media_update, deleted_media_update, new_title_domain_event, title_context_snapshot,
};
use crate::facet_handler::{RenameFacetSettings, rename_facet_settings};
use crate::media::release_labels::resolve_release_labels_from_analysis;
use crate::reason_codes::StoredReason;
use crate::stored_paths::{path_to_stored_string, stored_path_to_path_buf};
use crate::{
    AppError, AppResult, AppUseCase, ClientJobLocator, CollectionUpdate,
    DEFAULT_FOLDER_TEMPLATE_MOVIE, DEFAULT_SEASON_FOLDER_TEMPLATE,
    DEFAULT_SPECIALS_FOLDER_TEMPLATE, FOLDER_TEMPLATE_KEY, ParsedEpisodeMetadata,
    ParsedReleaseMetadata, SEASON_FOLDER_TEMPLATE_KEY, SPECIALS_FOLDER_TEMPLATE_KEY,
    TitleMediaFile, parse_release_metadata,
};

/// Every library root's path, read when a check first needs it and then shared
/// by the checks of one plan.
type ProtectedRoots = tokio::sync::OnceCell<Vec<String>>;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RenameWriteAction {
    Noop,
    Move,
    Replace,
    Skip,
    Error,
}

impl RenameWriteAction {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Noop => "noop",
            Self::Move => "move",
            Self::Replace => "replace",
            Self::Skip => "skip",
            Self::Error => "error",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum RenameApplyStatus {
    Applied,
    Skipped,
    Failed,
}

impl RenameApplyStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Skipped => "skipped",
            Self::Failed => "failed",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum RenameCollisionPolicy {
    #[default]
    Skip,
    Error,
    ReplaceIfBetter,
}

impl RenameCollisionPolicy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::Error => "error",
            Self::ReplaceIfBetter => "replace_if_better",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
#[derive(Default)]
pub enum RenameMissingMetadataPolicy {
    Skip,
    #[default]
    FallbackTitle,
}

impl RenameMissingMetadataPolicy {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Skip => "skip",
            Self::FallbackTitle => "fallback_title",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenamePlanItem {
    pub collection_id: Option<String>,
    pub media_file_id: Option<String>,
    pub series_movie_link_ids: Vec<String>,
    pub current_path: String,
    pub proposed_path: Option<String>,
    pub normalized_filename: Option<String>,
    pub collision: bool,
    pub reason_code: StoredRenameReason,
    pub write_action: RenameWriteAction,
    pub source_size_bytes: Option<u64>,
    pub source_mtime_unix_ms: Option<i64>,
    /// Set on a sidecar that follows a media file: the `current_path` of the
    /// primary item it belongs to. `None` on the media items themselves.
    ///
    /// Optional and defaulted so a plan serialized before companions existed
    /// still round-trips.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub companion_of: Option<String>,
    /// Set when the item is skipped because its destination is where another
    /// episode's file of the same title sits: the episodes of each file.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub episode_collision: Option<RenameEpisodeCollision>,
    /// Set on a move whose destination is where another file of the same plan
    /// sits today and that file moves elsewhere first: the occupant's
    /// `current_path`. The plan lists the occupant earlier, and apply moves
    /// this item only once the occupant has moved.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub moves_after: Option<String>,
}

/// The two files of a destination collision between episodes of one title.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenameEpisodeCollision {
    /// The episodes of the file that was to move.
    pub episode_ids: Vec<String>,
    /// The episodes of the file already at the destination.
    pub occupant_episode_ids: Vec<String>,
}

crate::reason_codes! {
    /// Why a rename plan item moves or keeps its name, and how applying it
    /// ended.
    pub enum RenameReason {
        /// Another episode's file of the same title sits at the destination.
        CollisionWithOtherEpisode => "collision_with_other_episode",
        /// Another item of the same plan claimed the destination.
        CollisionWithinPlan => "collision_within_plan",
        /// A file the catalog tracks sits at the destination.
        CollisionExistingTracked => "collision_existing_tracked",
        /// The title's files are under no configured root of its library, so there
        /// is no root to rename inside. Change Folder or a root move is the way
        /// back.
        TitleOutsideLibraryRoots => "title_outside_library_roots",
        /// The destination left the root the source is under. Always a planning
        /// bug; never executed.
        CrossRootRefused => "cross_root_rename_refused",
        /// The file moved, but its title's new folder could not be recorded: the
        /// title still records its previous folder.
        FolderRecordFailed => "folder_record_failed",
        /// A sidecar (external subtitle, `.nfo`) follows its media file.
        CompanionMove => "rename_companion_move",
        /// The title holds a file under an added quality profile, and the names of
        /// its quality profiles could not be read, so its files keep their names.
        QualityProfileNamesUnavailable => "quality_profile_names_unavailable",
        /// The file holds an episode of a type this version does not know, so it
        /// keeps its name.
        EpisodeTypeUnknown => "RENAME_EPISODE_TYPE_UNKNOWN",
        /// The file holds an episode the episode order its series follows has
        /// no number for, so it keeps its name.
        EpisodeOutsideOrder => "RENAME_EPISODE_OUTSIDE_ORDER",
        /// The title's folder cannot move while it holds an additional file the
        /// rename does not move.
        AdditionalFolderMoveBlocked => "LIBRARY_RENAME_ADDITIONAL_FOLDER_MOVE_BLOCKED",
        /// The title folder template renders no usable folder.
        InvalidTitleFolderTemplate => "invalid_title_folder_template",
        /// The catalog records no path for the file.
        NoSourcePath => "no_source_path",
        /// The template renders nothing for the file, and the policy is to skip it.
        MissingMetadata => "missing_metadata",
        /// The file already has its name.
        SamePath => "same_path",
        /// The file moves to its new name.
        Move => "rename_move",
        /// The title's rename plan has no item for the file, such as a movie's
        /// additional file.
        NotPlanned => "not_planned",
        /// The rename could not be planned.
        PlanFailed => "rename_plan_failed",
        /// The apply was refused as a whole.
        Refused => "rename_refused",
        /// The renamer reported nothing for the file.
        MissingResult => "missing_result",
        /// The file moved, but the catalog could not record its new path.
        DbUpdateFailed => "db_update_failed",
        /// A sidecar stayed because its media file did not move.
        CompanionPrimaryNotApplied => "companion_primary_not_applied",
        /// A sidecar went back with its media file.
        CompanionRolledBackWithPrimary => "companion_rolled_back_with_primary",
        /// A sidecar could not be put back beside its media file.
        CompanionRollbackFailed => "companion_rollback_failed",
        /// The plan asks for a replacement, which the renamer does not do.
        ReplaceNotSupported => "replace_not_supported",
        /// A planned move names no destination.
        MissingTarget => "missing_target",
        /// Another file is at the destination.
        TargetExists => "target_exists",
        /// The destination's folder could not be created.
        TargetParentUnwritable => "target_parent_unwritable",
        /// The file to rename could not be read.
        SourceMissing => "source_missing",
        /// The path to rename is a folder.
        SourceNotFile => "source_not_file",
        /// The move failed.
        IoFailed => "rename_io_failed",
        /// A folder on the way is still a link. The rename waits for a library scan
        /// or refresh to convert it.
        LinkNotFollowed => "DISK_LINK_NOT_FOLLOWED",
    }
}

/// A rename item's reason as a plan or result carries it.
pub type StoredRenameReason = StoredReason<RenameReason>;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenamePlan {
    pub facet: MediaFacet,
    pub title_id: Option<String>,
    pub template: String,
    pub collision_policy: RenameCollisionPolicy,
    pub missing_metadata_policy: RenameMissingMetadataPolicy,
    pub fingerprint: String,
    pub total: usize,
    pub renamable: usize,
    pub noop: usize,
    pub conflicts: usize,
    pub errors: usize,
    pub items: Vec<RenamePlanItem>,
    /// The folder each planned title's files are placed under, resolved once
    /// from the title, its root and the folder template when the plan was
    /// built. Applying records this value rather than reconstructing a folder
    /// from individual file moves.
    ///
    /// Optional and defaulted so a plan serialized before it existed still
    /// round-trips; such a plan leaves the recorded folders alone.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub title_folders: Vec<RenamePlanTitleFolder>,
    /// Titles with nothing to move whose record is not a title folder (a
    /// library root, say) while every one of their media files already sits
    /// inside the planned folder. Applying records that folder for them.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub folder_repairs: Vec<RenamePlanTitleFolder>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub naming_context: Vec<RenameNamingContext>,
    /// The Community titles of the plan whose files are not yet known to
    /// follow their layout. Never serialized and never part of the
    /// fingerprint: it only decides, once the plan is applied, which titles
    /// now follow their layout.
    #[serde(skip)]
    pub layout_checks: Vec<RenameLayoutCheck>,
}

/// Episode layouts a plan is built from in place of the stored ones, by
/// episode id: the layout a Library numbering switch would write. An episode
/// missing from the map has no layout.
pub(crate) type ProposedEpisodeLayouts = HashMap<String, Option<scryer_domain::EpisodeLayout>>;

/// What a Library numbering switch did: the saved title, and the rename that
/// moved its files. `rename` is `None` for a title without files, which is
/// saved directly.
#[derive(Debug, Clone)]
pub struct LibraryNumberingSwitchResult {
    pub title: Title,
    pub rename: Option<RenameApplyResult>,
}

/// The change that chooses `numbering` and nothing else.
pub(crate) fn library_numbering_patch(
    numbering: scryer_domain::LibraryNumbering,
) -> scryer_domain::TitleSettingsPatch {
    scryer_domain::TitleSettingsPatch {
        library_numbering: Some(Some(numbering)),
        ..Default::default()
    }
}

/// Whether a plan item keeps a numbering switch from going ahead: a file the
/// rename cannot place, a destination another file holds, or a chain of moves
/// that cannot settle.
fn rename_item_blocks_numbering_switch(item: &RenamePlanItem) -> bool {
    item.write_action == RenameWriteAction::Error
        || item.collision
        || item.episode_collision.is_some()
}

/// What a plan was built from for one Community title, so applying it can
/// tell whether the title's files now follow its layout.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RenameLayoutCheck {
    pub title_id: String,
    /// Every episode of the title with the layout it had, by episode id.
    pub layouts: Vec<(String, Option<scryer_domain::EpisodeLayout>)>,
    /// The current paths of the title's files that hold a laid-out episode.
    pub layout_file_paths: HashSet<String>,
}

impl RenameLayoutCheck {
    fn from_episodes(title_id: &str, episodes: &[Episode], media_files: &[TitleMediaFile]) -> Self {
        let mut layouts = episodes
            .iter()
            .map(|episode| (episode.id.clone(), episode.layout.clone()))
            .collect::<Vec<_>>();
        layouts.sort_by(|left, right| left.0.cmp(&right.0));
        let laid_out = episodes
            .iter()
            .filter(|episode| episode.layout.is_some())
            .map(|episode| episode.id.as_str())
            .collect::<HashSet<_>>();
        let layout_file_paths = media_files
            .iter()
            .filter(|file| {
                file.episode_id
                    .as_deref()
                    .is_some_and(|episode_id| laid_out.contains(episode_id))
            })
            .map(|file| file.file_path.clone())
            .collect();
        Self {
            title_id: title_id.to_string(),
            layouts,
            layout_file_paths,
        }
    }

    /// Whether every file holding a laid-out episode now sits where the
    /// layout puts it: moved there by this apply, or already there.
    /// `placement` is [`rename_results_in_place`] of the apply's results.
    fn files_follow_layout(&self, placement: &HashMap<&str, bool>) -> bool {
        self.layout_file_paths
            .iter()
            .all(|path| placement.get(path.as_str()) == Some(&true))
    }
}

/// Whether each current path of an apply's results ended in place: every
/// result for it applied, or a no-op that did not fail. Built once per apply,
/// so checking many titles never rescans the results.
fn rename_results_in_place(results: &[RenameApplyItemResult]) -> HashMap<&str, bool> {
    let mut placement = HashMap::with_capacity(results.len());
    for result in results {
        let in_place = result.status == RenameApplyStatus::Applied
            || (result.write_action == RenameWriteAction::Noop
                && result.status != RenameApplyStatus::Failed);
        placement
            .entry(result.current_path.as_str())
            .and_modify(|placed: &mut bool| *placed &= in_place)
            .or_insert(in_place);
    }
    placement
}

impl RenameLayoutCheck {
    fn layouts_unchanged(&self, episodes: &[Episode]) -> bool {
        let mut current = episodes
            .iter()
            .map(|episode| (episode.id.as_str(), episode.layout.as_ref()))
            .collect::<Vec<_>>();
        current.sort_by(|left, right| left.0.cmp(right.0));
        current.len() == self.layouts.len()
            && current
                .iter()
                .zip(&self.layouts)
                .all(|(current, planned)| current.0 == planned.0 && current.1 == planned.1.as_ref())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenameNamingContext {
    pub title_id: String,
    pub language: String,
    pub current_relative_path: Option<String>,
    pub proposed_relative_path: String,
    pub organizing_folder_changed: bool,
}

/// The destination folder a rename plan places one title's files under.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct RenamePlanTitleFolder {
    pub title_id: String,
    pub folder_path: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameApplyItemResult {
    pub collection_id: Option<String>,
    pub media_file_id: Option<String>,
    pub series_movie_link_ids: Vec<String>,
    pub current_path: String,
    pub proposed_path: Option<String>,
    pub final_path: Option<String>,
    pub write_action: RenameWriteAction,
    pub status: RenameApplyStatus,
    pub reason_code: StoredRenameReason,
    pub error_message: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RenameApplyResult {
    pub plan_fingerprint: String,
    pub total: usize,
    pub applied: usize,
    pub skipped: usize,
    pub failed: usize,
    pub items: Vec<RenameApplyItemResult>,
}

#[async_trait]
pub trait LibraryRenamer: Send + Sync {
    async fn validate_targets(&self, plan: &RenamePlan) -> AppResult<()>;
    /// Applies the plan, then puts the configured permissions on each moved
    /// file. Permissions are resolved by the caller because only it can read
    /// settings; a mover that guessed from the source would let a move change
    /// access that an operator deliberately configured.
    async fn apply_plan(
        &self,
        plan: &RenamePlan,
        permissions: &crate::ImportFilePermissions,
    ) -> AppResult<Vec<RenameApplyItemResult>>;
    async fn rollback(
        &self,
        applied_items: &[RenameApplyItemResult],
    ) -> AppResult<Vec<RenameApplyItemResult>>;
}

#[derive(Default)]
pub struct NullLibraryRenamer;

#[async_trait]
impl LibraryRenamer for NullLibraryRenamer {
    async fn validate_targets(&self, _plan: &RenamePlan) -> AppResult<()> {
        Err(AppError::Repository(
            "library renamer is not configured".into(),
        ))
    }

    async fn apply_plan(
        &self,
        _plan: &RenamePlan,
        _permissions: &crate::ImportFilePermissions,
    ) -> AppResult<Vec<RenameApplyItemResult>> {
        Err(AppError::Repository(
            "library renamer is not configured".into(),
        ))
    }

    async fn rollback(
        &self,
        _applied_items: &[RenameApplyItemResult],
    ) -> AppResult<Vec<RenameApplyItemResult>> {
        Ok(Vec::new())
    }
}

const RENAME_COLLISION_POLICY_KEY: &str = "rename.collision_policy";
const RENAME_COLLISION_POLICY_GLOBAL_KEY: &str = "rename.collision_policy.global";
const RENAME_MISSING_METADATA_POLICY_KEY: &str = "rename.missing_metadata_policy";
const RENAME_MISSING_METADATA_POLICY_GLOBAL_KEY: &str = "rename.missing_metadata_policy.global";
const DEFAULT_COLLISION_POLICY: RenameCollisionPolicy = RenameCollisionPolicy::Skip;
const DEFAULT_MISSING_METADATA_POLICY: RenameMissingMetadataPolicy =
    RenameMissingMetadataPolicy::FallbackTitle;
/// Applied media-file paths recorded per write transaction.
const RENAME_PATH_WRITE_CHUNK: usize = 500;
const GENERATED_COMPONENT_MAX_BYTES: usize = 240;
const GENERATED_COMPONENT_SUFFIX_RESERVE_BYTES: usize = 24;
const MAX_RENAME_TEMPLATE_PADDING_WIDTH: usize = 240;

#[derive(Default)]
struct RenamePersistenceState {
    media_file_updated: bool,
}

struct RenamePersistenceFailure {
    error: AppError,
    state: RenamePersistenceState,
}

struct RenameRollbackOutcome {
    fully_restored: bool,
    detail: String,
}

/// The title each item of one rename plan belongs to, read once per apply.
///
/// A media file is attributed to the title its row names and a collection to
/// its title, exactly as a per-item lookup would; an item whose file or
/// collection has no row belongs to no title. Applying a plan rewrites paths
/// but never which title owns a file or collection, so the answer holds for
/// the whole apply. `None` when the batched read failed: callers then look
/// each item up on its own, as before.
struct RenameItemTitleIds {
    by_media_file: HashMap<String, String>,
    by_collection: HashMap<String, String>,
}

impl RenameItemTitleIds {
    fn title_id(&self, media_file_id: Option<&str>, collection_id: Option<&str>) -> Option<&str> {
        match (media_file_id, collection_id) {
            (Some(file_id), _) => self.by_media_file.get(file_id).map(String::as_str),
            (None, Some(collection_id)) => {
                self.by_collection.get(collection_id).map(String::as_str)
            }
            (None, None) => None,
        }
    }

    fn title_id_for_result(&self, item: &RenameApplyItemResult) -> Option<&str> {
        self.title_id(item.media_file_id.as_deref(), item.collection_id.as_deref())
    }
}

/// Facet-level rename settings, resolved once per plan.
///
/// Every field here is constant across the titles in one plan, so reading them
/// per title only repeats the same settings queries. The media root is the one
/// path input that genuinely varies, and it stays a per-title lookup.
/// Titles planned at once inside one batched preview.
///
/// The per-title fan-out this batch replaced ran four requests at a time, so
/// the batch has to overlap at least as much to stay faster than it. The cap
/// keeps a large selection from monopolizing the database pool.
const RENAME_PREVIEW_TITLE_CONCURRENCY: usize = 8;

/// Where the rename half of an episode reassignment left the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum ReassignedFileRename {
    /// The file is at the name its new episodes render. `file_path` equals
    /// `previous_path` when it already was.
    Placed {
        previous_path: String,
        file_path: String,
    },
    /// The renamer would not move the file; it is where it was. `occupied`
    /// means another file holds the target name.
    Refused {
        reason_code: StoredRenameReason,
        occupied: bool,
    },
    /// The move was attempted and failed; the renamer put the file back.
    Failed {
        reason_code: StoredRenameReason,
        message: String,
    },
}

/// Where an apply left `file_id`, which was at `previous_path` before it.
fn reassigned_file_outcome(
    result: &RenameApplyResult,
    file_id: &str,
    previous_path: String,
) -> ReassignedFileRename {
    let Some(applied) = result
        .items
        .iter()
        .find(|applied| applied.media_file_id.as_deref() == Some(file_id))
    else {
        return ReassignedFileRename::Failed {
            reason_code: RenameReason::MissingResult.into(),
            message: "the renamer reported nothing for the file".into(),
        };
    };
    match (&applied.status, applied.final_path.as_deref()) {
        (RenameApplyStatus::Applied, Some(final_path)) => ReassignedFileRename::Placed {
            previous_path,
            file_path: final_path.to_string(),
        },
        _ if applied.reason_code.is(RenameReason::TargetExists) => ReassignedFileRename::Refused {
            reason_code: applied.reason_code.clone(),
            occupied: true,
        },
        _ => ReassignedFileRename::Failed {
            reason_code: applied.reason_code.clone(),
            message: applied
                .error_message
                .clone()
                .unwrap_or_else(|| format!("rename {}", applied.status.as_str())),
        },
    }
}

/// Move a planned target from the folder a full rename would use into the
/// folder the title records, keeping everything below the title folder.
fn rebase_rename_item_into_folder(item: &mut RenamePlanItem, planned: &Path, recorded: &Path) {
    let Some(proposed) = item.proposed_path.as_deref().map(stored_path_to_path_buf) else {
        return;
    };
    let Ok(relative) = proposed.strip_prefix(planned) else {
        return;
    };
    let rebased = path_to_stored_string(recorded.join(relative));
    if stored_path_to_path_buf(&rebased) == stored_path_to_path_buf(&item.current_path) {
        item.write_action = RenameWriteAction::Noop;
    }
    item.proposed_path = Some(rebased);
}

#[derive(Clone)]
struct RenamePlanSettings {
    template: String,
    folder_template: String,
    season_folder_template: String,
    specials_folder_template: String,
    collision_policy: RenameCollisionPolicy,
    missing_metadata_policy: RenameMissingMetadataPolicy,
}

/// The name of each added quality profile of one title, by key. Empty for a
/// title kept under its main quality profile only.
pub(crate) type RenameQualityProfileNames = BTreeMap<scryer_domain::ProfileSlot, String>;

impl AppUseCase {
    pub async fn preview_rename_for_title(
        &self,
        actor: &User,
        title_id: &str,
        facet: MediaFacet,
    ) -> AppResult<RenamePlan> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;

        if title.facet != facet {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RequestedFacetDoesNotMatchTitleFacet,
                "requested facet does not match title facet",
            ));
        }
        if !self.resolve_rename_enabled(&facet).await? {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenamerDisabled,
                "renamer_disabled",
            ));
        }

        let settings = self.read_rename_plan_settings(&facet).await?;
        let effective_languages = self
            .resolve_metadata_languages_for_titles(std::slice::from_ref(&title))
            .await;
        self.build_rename_plan_for_titles(
            title.facet.clone(),
            std::slice::from_ref(&title),
            Some(title.id.clone()),
            settings,
            &effective_languages,
            None,
        )
        .await
    }

    /// Previews each title's rename plan, resolving shared settings once.
    ///
    /// Titles keep their own plan (and their own fingerprint, which apply still
    /// validates per title); batching only removes the per-request title load,
    /// permission check, and settings reads that a preview-per-title fan-out
    /// repeats for every title.
    pub async fn preview_rename_for_titles(
        &self,
        actor: &User,
        title_ids: &[String],
        facet: MediaFacet,
    ) -> AppResult<Vec<RenamePlan>> {
        // Authorize every title before reading any settings, so an actor who
        // cannot see these titles learns nothing about the facet's renamer.
        // This keeps the single-title ordering: load, authorize, then check.
        let mut titles = Vec::with_capacity(title_ids.len());
        for title_id in title_ids {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {}", title_id),
                    )
                })?;
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
            if title.facet != facet {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::RequestedFacetDoesNotMatchTitleFacet,
                    "requested facet does not match title facet",
                ));
            }
            titles.push(title);
        }

        if !self.resolve_rename_enabled(&facet).await? {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenamerDisabled,
                "renamer_disabled",
            ));
        }
        let settings = self.read_rename_plan_settings(&facet).await?;
        let effective_languages = self.resolve_metadata_languages_for_titles(&titles).await;

        // Each title plans against its own state, so they are independent and
        // run concurrently. Planning one title at a time would serialize work
        // the per-title callers used to overlap, making the batch slower than
        // the fan-out it replaced however little per-title work it saves.
        futures_util::stream::iter(titles.into_iter().map(|title| {
            let settings = settings.clone();
            let effective_languages = effective_languages.clone();
            async move {
                self.build_rename_plan_for_titles(
                    title.facet.clone(),
                    std::slice::from_ref(&title),
                    Some(title.id.clone()),
                    settings,
                    &effective_languages,
                    None,
                )
                .await
            }
        }))
        .buffered(RENAME_PREVIEW_TITLE_CONCURRENCY)
        .try_collect::<Vec<_>>()
        .await
    }

    pub async fn preview_rename_for_facet(
        &self,
        actor: &User,
        facet: MediaFacet,
    ) -> AppResult<RenamePlan> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        if !self.resolve_rename_enabled(&facet).await? {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenamerDisabled,
                "renamer_disabled",
            ));
        }

        let settings = self.read_rename_plan_settings(&facet).await?;
        let mut titles = self.facet_rename_manageable_titles(actor, &facet).await?;
        titles.sort_by(|left, right| left.id.cmp(&right.id));
        let effective_languages = self.resolve_metadata_languages_for_titles(&titles).await;
        self.build_rename_plan_for_titles(
            facet,
            &titles,
            None,
            settings,
            &effective_languages,
            None,
        )
        .await
    }

    /// The facet's titles the actor may manage, in catalog list order.
    ///
    /// A facet plan must never reach into a library the actor cannot manage:
    /// holding a catalog-settings permission is not the same as being allowed
    /// to rewrite someone else's library. The answer is the same for every
    /// title of one library, so each library is checked once.
    async fn facet_rename_manageable_titles(
        &self,
        actor: &User,
        facet: &MediaFacet,
    ) -> AppResult<Vec<Title>> {
        let titles = self
            .services
            .catalog
            .titles
            .list(Some(facet.clone()), None)
            .await?;
        let mut library_allowed = HashMap::<String, bool>::new();
        let mut manageable = Vec::with_capacity(titles.len());
        for title in titles {
            let allowed = match library_allowed.get(&title.library_id) {
                Some(allowed) => *allowed,
                None => {
                    let allowed = self
                        .require_library_permission(
                            actor,
                            &title.library_id,
                            scryer_domain::LibraryPermission::ManageTitles,
                        )
                        .await
                        .is_ok();
                    library_allowed.insert(title.library_id.clone(), allowed);
                    allowed
                }
            };
            if allowed {
                manageable.push(title);
            }
        }
        Ok(manageable)
    }

    pub async fn apply_rename_for_title(
        &self,
        actor: &User,
        title_id: &str,
        facet: MediaFacet,
        plan_fingerprint: &str,
    ) -> AppResult<RenameApplyResult> {
        // Keep preview read-only. The execution endpoint is the only place a
        // stale language selection may refresh and persist catalog metadata.
        let preview = self
            .preview_rename_for_title(actor, title_id, facet.clone())
            .await?;
        self.apply_rename_for_title_after_preview(actor, title_id, facet, preview, plan_fingerprint)
            .await
    }

    /// Apply a title's rename given the preview the caller just built for it
    /// with no write in between. That preview has already authorized the
    /// actor and refused a plan that cannot be built, so it is not built a
    /// second time for that. It is built again only after a metadata refresh
    /// was attempted, since a refresh can change every name in it.
    async fn apply_rename_for_title_after_preview(
        &self,
        actor: &User,
        title_id: &str,
        facet: MediaFacet,
        preview: RenamePlan,
        plan_fingerprint: &str,
    ) -> AppResult<RenameApplyResult> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", title_id),
                )
            })?;
        let effective_languages = self
            .resolve_metadata_languages_for_titles(std::slice::from_ref(&title))
            .await;
        let effective_language = effective_languages
            .get(&title.id)
            .map(String::as_str)
            .unwrap_or("eng");
        let preview = if rename_title_metadata_is_stale(&title, effective_language) {
            self.refresh_rename_title_metadata_if_stale(&title, effective_language)
                .await;
            self.preview_rename_for_title(actor, title_id, facet)
                .await?
        } else {
            preview
        };
        self.apply_previewed_rename_plan(actor, preview, plan_fingerprint)
            .await
    }

    /// The rename a switch of the title's Library numbering to `numbering`
    /// would apply, planned against the layout that numbering would leave.
    /// Reads only; the setting and the layout stay as they are.
    pub async fn preview_library_numbering_switch(
        &self,
        actor: &User,
        title_id: &str,
        facet: MediaFacet,
        numbering: scryer_domain::LibraryNumbering,
    ) -> AppResult<RenamePlan> {
        let (_, plan) = self
            .library_numbering_switch_plan(actor, title_id, facet, numbering)
            .await?;
        Ok(plan)
    }

    /// Change a title's Library numbering together with the rename that moves
    /// its files to it.
    ///
    /// The plan is rebuilt for `numbering` and must match `plan_fingerprint`,
    /// or the switch is refused with `LIBRARY_RENAME_STALE_PLAN`. A plan with
    /// a file it cannot move, a destination collision or a chain that cannot
    /// settle is refused with `LIBRARY_NUMBERING_SWITCH_PLAN_BLOCKED`. Either
    /// way nothing changes.
    ///
    /// Otherwise the setting and its layout are saved first; a layout that
    /// cannot be written puts the previous setting back and is refused with
    /// `LIBRARY_LAYOUT_NOT_WRITTEN`. The rename is then built from the stored state and applied against the same
    /// fingerprint. A rename that fails or is refused at that point leaves the
    /// setting saved and the title not marked as following its layout; a later
    /// rename finishes it. A title without files is saved with no rename.
    pub async fn apply_library_numbering_switch(
        &self,
        actor: &User,
        title_id: &str,
        facet: MediaFacet,
        numbering: scryer_domain::LibraryNumbering,
        plan_fingerprint: &str,
    ) -> AppResult<LibraryNumberingSwitchResult> {
        let title = self
            .load_title_for_numbering_switch(actor, title_id, &facet)
            .await?;
        if !self
            .services
            .library
            .media_files
            .title_has_media_files(&title.id)
            .await?
        {
            // Not the switch's allowance: a file linked since the read above
            // makes the store refuse, rather than leave it named for the old
            // numbering.
            let title = self
                .update_title_metadata_checked(
                    actor,
                    &title.id,
                    None,
                    None,
                    Some(library_numbering_patch(numbering)),
                    None,
                    false,
                    false,
                )
                .await?;
            self.clear_library_layout_choice(&title.id).await;
            return Ok(LibraryNumberingSwitchResult {
                title,
                rename: None,
            });
        }
        // Held for the whole switch, so no rename job moves this title's files
        // between the plan and the apply.
        let _rename_guard = self
            .runtime
            .jobs
            .interactive_operation_guards
            .try_acquire(&title_rename_guard_key(&title.id))
            .await
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::LibraryReason::RenameAlreadyRunning,
                    format!("a rename is already running for {}", title.name),
                )
            })?;
        let (title, proposed) = self
            .library_numbering_switch_plan(actor, title_id, facet.clone(), numbering)
            .await?;
        if proposed.fingerprint != plan_fingerprint {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenameStalePlan,
                "rename_stale_plan",
            ));
        }
        if proposed
            .items
            .iter()
            .any(rename_item_blocks_numbering_switch)
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::NumberingSwitchPlanBlocked,
                "the rename for this numbering has files it cannot move; the numbering was not changed",
            ));
        }
        let previous = title;
        let title = self
            .update_title_metadata_checked(
                actor,
                &previous.id,
                None,
                None,
                Some(library_numbering_patch(numbering)),
                None,
                true,
                true,
            )
            .await?;
        // Renaming to a layout that is not there would move the files to the
        // old numbering and record them as following the new one. A refusal
        // puts the previous numbering back.
        self.require_library_layout_written(actor, &title, &previous)
            .await?;
        self.clear_library_layout_choice(&title.id).await;
        let preview = self
            .preview_rename_for_title(actor, &title.id, facet.clone())
            .await?;
        let rename = self
            .apply_rename_for_title_after_preview(
                actor,
                &title.id,
                facet,
                preview,
                plan_fingerprint,
            )
            .await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await?
            .unwrap_or(title);
        Ok(LibraryNumberingSwitchResult {
            title,
            rename: Some(rename),
        })
    }

    async fn load_title_for_numbering_switch(
        &self,
        actor: &User,
        title_id: &str,
        facet: &MediaFacet,
    ) -> AppResult<Title> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {}", title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        if &title.facet != facet {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RequestedFacetDoesNotMatchTitleFacet,
                "requested facet does not match title facet",
            ));
        }
        Ok(title)
    }

    /// The title as it stands and the rename plan for it under `numbering`.
    async fn library_numbering_switch_plan(
        &self,
        actor: &User,
        title_id: &str,
        facet: MediaFacet,
        numbering: scryer_domain::LibraryNumbering,
    ) -> AppResult<(Title, RenamePlan)> {
        let title = self
            .load_title_for_numbering_switch(actor, title_id, &facet)
            .await?;
        // A title without files switches with no rename, so the renamer being
        // off does not stand in its way; its plan is simply empty.
        if !self.resolve_rename_enabled(&facet).await?
            && self
                .services
                .library
                .media_files
                .title_has_media_files(&title.id)
                .await?
        {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenamerDisabled,
                "renamer_disabled",
            ));
        }
        let mut proposed_title = title.clone();
        proposed_title.options.set_library_numbering(numbering);
        // A switch drops the mark, so the plan is the one a title without it
        // gets.
        proposed_title.options.library_layout_applied = false;
        let layouts = self.proposed_library_layouts(&title, numbering).await?;
        let settings = self.read_rename_plan_settings(&facet).await?;
        let effective_languages = self
            .resolve_metadata_languages_for_titles(std::slice::from_ref(&title))
            .await;
        let plan = self
            .build_rename_plan_for_titles(
                facet,
                std::slice::from_ref(&proposed_title),
                Some(title.id.clone()),
                settings,
                &effective_languages,
                Some(&layouts),
            )
            .await?;
        Ok((title, plan))
    }

    pub async fn apply_rename_for_facet(
        &self,
        actor: &User,
        facet: MediaFacet,
        plan_fingerprint: &str,
    ) -> AppResult<RenameApplyResult> {
        // Authorize and build the read-only plan before issuing any execution
        // refreshes, then only refresh titles the actor may actually rename.
        // This is the same work `preview_rename_for_facet` does, kept here so
        // its titles and plan serve the rest of the apply.
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;
        if !self.resolve_rename_enabled(&facet).await? {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenamerDisabled,
                "renamer_disabled",
            ));
        }
        let settings = self.read_rename_plan_settings(&facet).await?;
        let manageable = self.facet_rename_manageable_titles(actor, &facet).await?;
        let mut sorted = manageable.clone();
        sorted.sort_by(|left, right| left.id.cmp(&right.id));
        let effective_languages = self.resolve_metadata_languages_for_titles(&sorted).await;
        let preview = self
            .build_rename_plan_for_titles(
                facet.clone(),
                &sorted,
                None,
                settings,
                &effective_languages,
                None,
            )
            .await?;

        let effective_language_of = |title: &Title| {
            effective_languages
                .get(&title.id)
                .map(String::as_str)
                .unwrap_or("eng")
                .to_string()
        };
        let stale = manageable
            .iter()
            .filter(|title| rename_title_metadata_is_stale(title, &effective_language_of(title)))
            .collect::<Vec<_>>();
        // A refresh can change any name in the plan, so the plan is built
        // again only when one was attempted.
        let preview = if stale.is_empty() {
            preview
        } else {
            for title in stale {
                self.refresh_rename_title_metadata_if_stale(title, &effective_language_of(title))
                    .await;
            }
            self.preview_rename_for_facet(actor, facet).await?
        };
        self.apply_previewed_rename_plan(actor, preview, plan_fingerprint)
            .await
    }

    pub async fn record_rename_apply_audit(
        &self,
        actor: &User,
        operation: &str,
        facet: &str,
        title_id: Option<&str>,
        idempotency_key: Option<&str>,
        result: &RenameApplyResult,
    ) -> AppResult<()> {
        if let Some(title_id) = title_id {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::CatalogReason::TitleNotFound,
                        format!("title {}", title_id),
                    )
                })?;
            self.require_library_permission(
                actor,
                &title.library_id,
                scryer_domain::LibraryPermission::ManageTitles,
            )
            .await?;
        } else {
            self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
                .await?;
        }

        let now = chrono::Utc::now().to_rfc3339();
        let plan_fingerprint = result.plan_fingerprint.clone();
        let progress_json = serde_json::json!({
            "operation": operation,
            "facet": facet,
            "title_id": title_id,
            "idempotency_key": idempotency_key,
            "plan_fingerprint": plan_fingerprint.clone(),
            "total": result.total,
            "applied": result.applied,
            "skipped": result.skipped,
            "failed": result.failed,
        })
        .to_string();

        let _ = self
            .services
            .workflow
            .workflow_operations
            .create_workflow_operation(
                operation.to_string(),
                "completed".to_string(),
                Some(actor.id.clone()),
                Some(progress_json),
                Some(now.clone()),
                Some(now),
            )
            .await?;

        let source_ref = if let Some(key) = idempotency_key {
            format!("{operation}:{key}")
        } else if let Some(title_id) = title_id {
            format!("{operation}:title:{title_id}:{plan_fingerprint}")
        } else {
            format!("{operation}:facet:{facet}:{plan_fingerprint}")
        };
        // Stored for display only; the idempotency key is `source_ref`, never these bytes.
        let payload_json = scryer_codec::json::to_string(result).unwrap_or_else(|_| {
            "{\"error\":\"failed_to_serialize_rename_apply_result\"}".to_string()
        });

        let _ = self
            .services
            .workflow
            .imports
            .queue_import_request(
                ClientJobLocator::new(None, "scryer_rename", source_ref),
                ImportType::RenameApplyResult.as_str().to_string(),
                payload_json,
            )
            .await?;

        Ok(())
    }

    pub(crate) async fn title_for_naming(&self, title: &Title) -> Title {
        let mut naming_title = title.clone();
        if naming_title
            .metadata_language
            .as_deref()
            .is_none_or(|language| language.trim().is_empty())
        {
            naming_title.metadata_language =
                Some(self.resolve_metadata_language_for_title(title).await);
        }
        naming_title
    }

    async fn read_rename_plan_settings(&self, facet: &MediaFacet) -> AppResult<RenamePlanSettings> {
        let facet_settings = rename_facet_settings(facet);
        Ok(RenamePlanSettings {
            template: self.resolve_rename_template(facet).await?,
            folder_template: self.read_folder_template(facet_settings).await?,
            season_folder_template: normalize_season_folder_template_or_default(
                self.read_setting_string_value(
                    SEASON_FOLDER_TEMPLATE_KEY,
                    Some(facet_settings.scope_id),
                )
                .await?,
            ),
            specials_folder_template: normalize_specials_folder_template_or_default(
                self.read_setting_string_value(
                    SPECIALS_FOLDER_TEMPLATE_KEY,
                    Some(facet_settings.scope_id),
                )
                .await?,
            ),
            collision_policy: self.read_collision_policy(facet_settings).await?,
            missing_metadata_policy: self.read_missing_metadata_policy(facet_settings).await?,
        })
    }

    async fn apply_previewed_rename_plan(
        &self,
        actor: &User,
        preview: RenamePlan,
        plan_fingerprint: &str,
    ) -> AppResult<RenameApplyResult> {
        if preview.fingerprint != plan_fingerprint {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenameStalePlan,
                "rename_stale_plan",
            ));
        }

        let layout_checks = preview.layout_checks.clone();
        let result = self.apply_rename_plan(actor, preview).await?;
        self.record_layouts_applied(&layout_checks, &result.items)
            .await;
        Ok(result)
    }

    /// Tag each Community title whose files this apply left following its
    /// layout: every file holding a laid-out episode moved or already sat in
    /// place, and no episode's layout changed since the plan was built. The
    /// layout check and the tag write hold the layout write lock, so a layout
    /// written meanwhile either shows up in the check or clears the tag after
    /// it. Reads the episodes of every such title in one read and tags them
    /// in one write, replayed title by title only when that write fails;
    /// touches no file.
    async fn record_layouts_applied(
        &self,
        checks: &[RenameLayoutCheck],
        results: &[RenameApplyItemResult],
    ) {
        let placement = rename_results_in_place(results);
        let candidates = checks
            .iter()
            .filter(|check| check.files_follow_layout(&placement))
            .collect::<Vec<_>>();
        if candidates.is_empty() {
            return;
        }
        let _layout_writes = crate::catalog::workflow::library_layout_write_lock()
            .lock()
            .await;
        let title_ids = candidates
            .iter()
            .map(|check| check.title_id.clone())
            .collect::<Vec<_>>();
        let episodes = match self
            .services
            .catalog
            .shows
            .list_episodes_for_titles(&title_ids)
            .await
        {
            Ok(episodes) => episodes,
            Err(error) => {
                warn!(titles = title_ids.len(), %error, "could not re-read the layouts after a rename");
                return;
            }
        };
        let mut episodes_by_title = HashMap::<String, Vec<Episode>>::new();
        for episode in episodes {
            episodes_by_title
                .entry(episode.title_id.clone())
                .or_default()
                .push(episode);
        }
        let applied = candidates
            .iter()
            .filter(|check| {
                let episodes = episodes_by_title
                    .get(check.title_id.as_str())
                    .map(Vec::as_slice)
                    .unwrap_or_default();
                check.layouts_unchanged(episodes)
            })
            .map(|check| check.title_id.clone())
            .collect::<Vec<_>>();
        if applied.is_empty() {
            return;
        }
        let titles = &self.services.catalog.titles;
        if let Err(error) = titles.set_library_layout_applied_for_titles(&applied).await {
            warn!(titles = applied.len(), %error, "could not record the applied layouts together; recording them one by one");
            for title_id in &applied {
                if let Err(error) = titles.set_library_layout_applied(title_id).await {
                    warn!(title_id = %title_id, %error, "could not record that the files follow the layout");
                }
            }
        }
    }

    /// Give one media file the name its current episode links render, the way
    /// a fresh import of it into those episodes would place it, and move it
    /// there through the library renamer.
    ///
    /// This is the rename half of an episode reassignment, so it runs whether
    /// or not the renamer is switched on for the facet. Only this file and its
    /// sidecars move. The file lands in the title's recorded folder (season
    /// folder included when the title uses them), beside its siblings, even
    /// when a full rename would also rename the title folder. A refused or
    /// failed move leaves the file where it was.
    pub(crate) async fn rename_reassigned_episode_file(
        &self,
        actor: &User,
        title: &Title,
        file_id: &str,
    ) -> AppResult<ReassignedFileRename> {
        self.rename_one_file_with(actor, title, file_id, true).await
    }

    /// [`Self::rename_reassigned_episode_file`] for a file that shares its
    /// bytes with the paired title of the same film: only this title's name
    /// moves, and the paired title is not renamed in turn.
    pub(crate) async fn rename_reassigned_episode_file_without_follow(
        &self,
        actor: &User,
        title: &Title,
        file_id: &str,
    ) -> AppResult<ReassignedFileRename> {
        self.rename_one_file_with(actor, title, file_id, false)
            .await
    }

    /// Give one media file the name it renders under the quality profile it
    /// is kept for now, and move it there through the library renamer. Only
    /// this file and its sidecars move, within the title's recorded folder; a
    /// film file never takes its paired title along. A refused or failed move
    /// leaves the file where it was.
    pub(crate) async fn rename_file_moved_to_quality_profile(
        &self,
        actor: &User,
        title: &Title,
        file_id: &str,
    ) -> AppResult<ReassignedFileRename> {
        self.rename_one_file_with(actor, title, file_id, false)
            .await
    }

    async fn rename_one_file_with(
        &self,
        actor: &User,
        title: &Title,
        file_id: &str,
        follow_film_links: bool,
    ) -> AppResult<ReassignedFileRename> {
        let mut outcomes = self
            .rename_files_with(actor, title, &[file_id], follow_film_links)
            .await?;
        Ok(outcomes.remove(0))
    }

    /// [`Self::rename_one_file_with`] for several files of one title: the
    /// title's rename is planned once and every file that moves is moved in
    /// one apply. Returns one outcome per entry of `file_ids`, in order.
    pub(crate) async fn rename_files_with(
        &self,
        actor: &User,
        title: &Title,
        file_ids: &[&str],
        follow_film_links: bool,
    ) -> AppResult<Vec<ReassignedFileRename>> {
        let settings = self.read_rename_plan_settings(&title.facet).await?;
        let effective_languages = self
            .resolve_metadata_languages_for_titles(std::slice::from_ref(title))
            .await;
        let plan = self
            .build_rename_plan_for_titles(
                title.facet.clone(),
                std::slice::from_ref(title),
                Some(title.id.clone()),
                settings,
                &effective_languages,
                None,
            )
            .await?;

        let recorded_folder = title
            .folder_path
            .as_deref()
            .map(str::trim)
            .filter(|folder| !folder.is_empty())
            .map(stored_path_to_path_buf);
        let planned_folder = plan
            .title_folders
            .iter()
            .find(|planned| planned.title_id == title.id)
            .map(|planned| stored_path_to_path_buf(&planned.folder_path));
        let mut title_folders = plan.title_folders.clone();
        let rebase = match recorded_folder {
            Some(recorded) => {
                // The title keeps the folder it records; only a full rename
                // moves it.
                title_folders.clear();
                planned_folder
                    .filter(|planned| *planned != recorded)
                    .map(|planned| (planned, recorded))
            }
            None => None,
        };

        let mut outcomes = Vec::<Option<ReassignedFileRename>>::with_capacity(file_ids.len());
        // Each moving file's index in `file_ids` and its path before the move.
        let mut moving = Vec::<(usize, String)>::new();
        let mut items = Vec::new();
        // A file named twice is planned once and shares its first outcome.
        let mut seen = HashMap::<&str, usize>::new();
        let mut repeats = Vec::<(usize, usize)>::new();
        for (index, file_id) in file_ids.iter().enumerate() {
            if let Some(first) = seen.get(file_id) {
                repeats.push((index, *first));
                outcomes.push(None);
                continue;
            }
            seen.insert(file_id, index);
            let Some(mut item) = plan
                .items
                .iter()
                .find(|item| {
                    item.companion_of.is_none() && item.media_file_id.as_deref() == Some(*file_id)
                })
                .cloned()
            else {
                outcomes.push(Some(ReassignedFileRename::Refused {
                    reason_code: RenameReason::NotPlanned.into(),
                    occupied: false,
                }));
                continue;
            };
            match item.write_action {
                RenameWriteAction::Noop => {
                    outcomes.push(Some(ReassignedFileRename::Placed {
                        previous_path: item.current_path.clone(),
                        file_path: item.current_path,
                    }));
                    continue;
                }
                RenameWriteAction::Move => {}
                RenameWriteAction::Replace | RenameWriteAction::Skip | RenameWriteAction::Error => {
                    outcomes.push(Some(ReassignedFileRename::Refused {
                        occupied: item.collision
                            || matches!(item.write_action, RenameWriteAction::Replace),
                        reason_code: item.reason_code,
                    }));
                    continue;
                }
            }
            let mut companions = plan
                .items
                .iter()
                .filter(|companion| companion.companion_of.as_deref() == Some(&item.current_path))
                .cloned()
                .collect::<Vec<_>>();
            if let Some((planned, recorded)) = &rebase {
                for planned_item in std::iter::once(&mut item).chain(companions.iter_mut()) {
                    rebase_rename_item_into_folder(planned_item, planned, recorded);
                }
            }
            if item.write_action == RenameWriteAction::Noop {
                outcomes.push(Some(ReassignedFileRename::Placed {
                    previous_path: item.current_path.clone(),
                    file_path: item.current_path,
                }));
                continue;
            }
            outcomes.push(None);
            moving.push((index, item.current_path.clone()));
            items.push(item);
            items.extend(companions);
        }

        if !items.is_empty() {
            let applied = match build_rename_plan_from_items(
                plan.facet.clone(),
                plan.title_id.clone(),
                plan.template.clone(),
                plan.collision_policy.clone(),
                plan.missing_metadata_policy.clone(),
                items,
            ) {
                Ok(mut reduced) => {
                    reduced.title_folders = title_folders;
                    self.apply_rename_plan_with(actor, reduced, follow_film_links)
                        .await
                }
                Err(error) => Err(rename_plan_unconfirmable(error)),
            };
            for (index, previous_path) in moving {
                let file_id = file_ids[index];
                outcomes[index] = Some(match &applied {
                    Ok(result) => reassigned_file_outcome(result, file_id, previous_path),
                    Err(error) => ReassignedFileRename::Failed {
                        reason_code: RenameReason::Refused.into(),
                        message: error.to_string(),
                    },
                });
            }
        }
        for (index, first) in repeats {
            outcomes[index] = outcomes[first].clone();
        }
        Ok(outcomes
            .into_iter()
            .map(|outcome| {
                outcome.unwrap_or_else(|| ReassignedFileRename::Failed {
                    reason_code: RenameReason::MissingResult.into(),
                    message: "the renamer reported nothing for the file".into(),
                })
            })
            .collect())
    }

    pub(crate) async fn apply_rename_plan(
        &self,
        actor: &User,
        preview: RenamePlan,
    ) -> AppResult<RenameApplyResult> {
        self.apply_rename_plan_with(actor, preview, true).await
    }

    /// Apply a rename plan. With `follow_film_links`, a renamed file that
    /// shares its bytes with the paired title of the same film has that
    /// title's name renamed too, by that title's own library format and only
    /// when its renamer is on.
    async fn apply_rename_plan_with(
        &self,
        actor: &User,
        preview: RenamePlan,
        follow_film_links: bool,
    ) -> AppResult<RenameApplyResult> {
        // A rename rewrites the very paths an in-flight operation is copying
        // from (FR-084). A title-scoped plan names its title; a facet-wide plan
        // names none, so the facet variant intersects the open claims instead.
        match preview.title_id.as_deref() {
            Some(title_id) => {
                self.ensure_location_ownership_allows_title(
                    &crate::location::ownership_guard::RENAME_APPLY_ENTRY,
                    title_id,
                )
                .await?
            }
            None => {
                self.ensure_location_ownership_allows_facet(
                    &crate::location::ownership_guard::RENAME_APPLY_ENTRY,
                    &preview.facet,
                )
                .await?
            }
        }
        self.preflight_additional_movie_folder_moves(&preview)
            .await?;
        // Applying is the point at which a title whose root id disagreed with
        // its folder is corrected: the plan was built against the root the
        // files are really under, so the record catches up with it (#224).
        // Preview stays read-only.
        let item_title_ids = self.load_rename_item_title_ids(&preview.items).await;
        let item_title_ids = item_title_ids.as_ref();
        let planned_title_folders = self
            .heal_rename_plan_title_roots(&preview, item_title_ids)
            .await;
        self.preflight_rename_folder_ownership(&preview).await?;
        self.services
            .library
            .library_renamer
            .validate_targets(&preview)
            .await?;

        // Configured permissions win over whatever the files carried before, the
        // way Sonarr applies ChmodFolder/ChownGroup after every transfer rather
        // than preserving the source's mode.
        // Plans are per title, so the library override that applies is the one
        // on the title being renamed rather than the facet default.
        let library_id = match preview.title_id.as_deref() {
            Some(title_id) => self
                .services
                .catalog
                .titles
                .get_by_id(title_id)
                .await?
                .map(|title| title.library_id),
            None => first_library_id_in_plan(self, &preview).await,
        };
        let permissions = self
            .resolve_import_file_permissions(library_id.as_deref(), &preview.facet)
            .await?;

        // Which planned companions belong to which media file, so a media file
        // that has to be rolled back takes its sidecars back with it (#224).
        let companions_by_primary = rename_companions_by_primary(&preview);

        // A move onto the path another file of the plan holds runs in a later
        // stage than that file, and only once that file has moved and its new
        // path is recorded. An occupant whose path could not be recorded is
        // still where its rollback can put it back, because nothing has taken
        // its old path. A plan without such moves is one stage.
        let primary_paths = preview
            .items
            .iter()
            .filter(|item| item.companion_of.is_none())
            .map(|item| item.current_path.as_str())
            .collect::<HashSet<_>>();
        let stages = rename_apply_stages(&preview.items);
        let mut slots: Vec<Option<RenameApplyItemResult>> =
            (0..preview.items.len()).map(|_| None).collect();
        let mut settled_occupants = HashSet::<String>::new();
        let stage_template = RenamePlan {
            items: Vec::new(),
            ..preview.clone()
        };
        for stage in stages {
            let mut stage_plan = stage_template.clone();
            let mut indexes = Vec::with_capacity(stage.len());
            stage_plan.items = Vec::with_capacity(stage.len());
            for index in stage {
                let item = &preview.items[index];
                match item.moves_after.as_deref() {
                    Some(occupant) if primary_paths.contains(occupant) => {
                        if !settled_occupants.contains(occupant) {
                            slots[index] = Some(rename_item_left_for_occupant(item));
                            continue;
                        }
                        let mut item = item.clone();
                        item.moves_after = None;
                        stage_plan.items.push(item);
                    }
                    _ => stage_plan.items.push(item.clone()),
                }
                indexes.push(index);
            }
            if stage_plan.items.is_empty() {
                continue;
            }
            let mut stage_results = self
                .services
                .library
                .library_renamer
                .apply_plan(&stage_plan, &permissions)
                .await?;
            self.persist_rename_stage_paths(&mut stage_results, &companions_by_primary)
                .await;
            for (index, result) in indexes.into_iter().zip(stage_results) {
                if preview.items[index].companion_of.is_none()
                    && result.status == RenameApplyStatus::Applied
                {
                    settled_occupants.insert(result.current_path.clone());
                }
                slots[index] = Some(result);
            }
        }
        let mut item_results = slots.into_iter().flatten().collect::<Vec<_>>();

        let unrecorded_titles = self
            .persist_rename_title_folders(&preview, &item_results, item_title_ids)
            .await;

        // The files did move and their rows say so, so subtitle rows and
        // notifications follow them before the items are reported failed.
        self.repoint_rename_external_subtitles(&item_results).await;
        self.emit_rename_notifications(actor, &item_results, item_title_ids)
            .await;
        self.fail_rename_items_of_unrecorded_titles(
            &preview,
            &mut item_results,
            &unrecorded_titles,
            item_title_ids,
        )
        .await;

        // A title whose folder could not be recorded still records its old
        // folder, which may now be empty: none of its folders are cleaned up.
        let (cleanup_folders, kept_folders): (Vec<_>, Vec<_>) = planned_title_folders
            .into_iter()
            .partition(|folder| !unrecorded_titles.contains(&folder.title_id));
        let cleanup_folders = cleanup_folders
            .into_iter()
            .map(|folder| folder.folder_path)
            .collect::<Vec<_>>();
        let kept_folders = kept_folders
            .into_iter()
            .map(|folder| folder.folder_path)
            .chain(
                preview
                    .title_folders
                    .iter()
                    .filter(|folder| unrecorded_titles.contains(&folder.title_id))
                    .map(|folder| folder.folder_path.clone()),
            )
            .collect::<Vec<_>>();

        let mut applied = 0usize;
        let mut skipped = 0usize;
        let mut failed = 0usize;
        for item in &item_results {
            match item.status {
                RenameApplyStatus::Applied => applied += 1,
                RenameApplyStatus::Skipped => skipped += 1,
                RenameApplyStatus::Failed => failed += 1,
            }
        }

        let result = RenameApplyResult {
            plan_fingerprint: preview.fingerprint.clone(),
            total: item_results.len(),
            applied,
            skipped,
            failed,
            items: item_results,
        };

        self.remove_emptied_rename_source_folders(&result.items, &cleanup_folders, &kept_folders)
            .await;

        if follow_film_links {
            self.follow_renames_into_paired_titles(actor, &result.items, item_title_ids)
                .await;
        }

        Ok(result)
    }

    /// Record the new paths of one stage's applied media files. The paths are
    /// written a chunk at a time, each chunk in one transaction. A chunk that
    /// fails keeps nothing and its items go through the item-by-item write,
    /// which handles a failure by rolling that item back.
    async fn persist_rename_stage_paths(
        &self,
        stage_results: &mut [RenameApplyItemResult],
        companions_by_primary: &HashMap<&str, Vec<String>>,
    ) {
        let persisted = self.persist_rename_media_paths_batched(stage_results).await;

        // Indexed rather than iterated: rolling a primary back also rewrites
        // its companions' results, which sit elsewhere in the same vector.
        for index in 0..stage_results.len() {
            if stage_results[index].status != RenameApplyStatus::Applied || persisted[index] {
                continue;
            }
            let Some(final_path) = stage_results[index].final_path.clone() else {
                continue;
            };
            let Err(failure) = self
                .persist_rename_item_paths(&stage_results[index], &final_path)
                .await
            else {
                continue;
            };

            let rollback = self
                .rollback_rename_item_after_db_failure(&stage_results[index], &failure.state)
                .await;
            let current_path = stage_results[index].current_path.clone();
            let companion_detail = self
                .rollback_rename_companions_for_primary(
                    &current_path,
                    companions_by_primary.get(current_path.as_str()),
                    stage_results,
                )
                .await;

            let item = &mut stage_results[index];
            item.status = RenameApplyStatus::Failed;
            item.reason_code = RenameReason::DbUpdateFailed.into();
            item.error_message = Some(format!(
                "{}; {}{companion_detail}",
                failure.error, rollback.detail
            ));
            if rollback.fully_restored {
                item.final_path = Some(item.current_path.clone());
            }
        }
    }

    /// Rename the paired title's name of every renamed file that shares its
    /// bytes with the paired title of the same film. One read of the pairs of
    /// the renamed titles, and nothing more when none is paired.
    ///
    /// Boxed with a stated `Send` future: the paired title is renamed through
    /// the same apply path, which would otherwise make this future's type
    /// depend on itself.
    fn follow_renames_into_paired_titles<'a>(
        &'a self,
        actor: &'a User,
        items: &'a [RenameApplyItemResult],
        item_title_ids: Option<&'a RenameItemTitleIds>,
    ) -> std::pin::Pin<Box<dyn std::future::Future<Output = ()> + Send + 'a>> {
        Box::pin(self.follow_renames_into_paired_titles_inner(actor, items, item_title_ids))
    }

    async fn follow_renames_into_paired_titles_inner(
        &self,
        actor: &User,
        items: &[RenameApplyItemResult],
        item_title_ids: Option<&RenameItemTitleIds>,
    ) {
        use crate::import_workflow::film_link::FilmSide;
        let Some(item_title_ids) = item_title_ids else {
            return;
        };
        let renamed = items
            .iter()
            .filter(|item| item.status == RenameApplyStatus::Applied)
            .filter_map(|item| {
                let final_path = item.final_path.as_deref()?;
                if final_path == item.current_path {
                    return None;
                }
                let file_id = item.media_file_id.as_deref()?;
                let title_id = item_title_ids.by_media_file.get(file_id)?;
                Some((file_id, title_id.as_str(), final_path))
            })
            .collect::<Vec<_>>();
        if renamed.is_empty() {
            return;
        }
        let title_ids = renamed
            .iter()
            .map(|(_, title_id, _)| title_id.to_string())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let records = match self
            .services
            .catalog
            .shows
            .list_film_file_links_for_titles(&title_ids)
            .await
        {
            Ok(records) => records,
            Err(error) => {
                tracing::warn!(error = %error, "could not read the film links of renamed titles");
                return;
            }
        };
        let records = records
            .into_iter()
            .filter(|record| record.state == crate::FilmFileLinkState::Linked)
            .collect::<Vec<_>>();
        if records.is_empty() {
            return;
        }
        // One read of the renamed files of paired titles, at their new paths.
        let paired_titles = records
            .iter()
            .flat_map(|record| {
                [
                    record.series_title_id.as_str(),
                    record.movie_title_id.as_str(),
                ]
            })
            .collect::<HashSet<_>>();
        let paths = renamed
            .iter()
            .filter(|(_, title_id, _)| paired_titles.contains(title_id))
            .map(|(_, _, final_path)| final_path.to_string())
            .collect::<Vec<_>>();
        let files = match self
            .services
            .library
            .media_files
            .list_media_files_by_paths(&paths)
            .await
        {
            Ok(files) => files
                .into_iter()
                .map(|(_, file)| (file.id.clone(), file))
                .collect::<HashMap<_, _>>(),
            Err(error) => {
                tracing::warn!(error = %error, "could not read the renamed files of paired titles");
                return;
            }
        };
        // Each title's renamed files, in the order they were renamed.
        let mut renamed_by_title = HashMap::<&str, Vec<(usize, &str)>>::new();
        for (index, (file_id, title_id, _)) in renamed.iter().enumerate() {
            renamed_by_title
                .entry(*title_id)
                .or_default()
                .push((index, *file_id));
        }
        // Each record's first renamed film file, on either side.
        let followed = records
            .iter()
            .filter_map(|record| {
                [
                    (record.series_title_id.as_str(), FilmSide::Series),
                    (record.movie_title_id.as_str(), FilmSide::Movie),
                ]
                .into_iter()
                .flat_map(|(title_id, side)| {
                    renamed_by_title
                        .get(title_id)
                        .into_iter()
                        .flatten()
                        .map(move |(index, file_id)| (*index, side, *file_id))
                })
                .filter(|(_, side, file_id)| {
                    files.get(*file_id).is_some_and(|file| {
                        crate::import_workflow::film_link::is_film_file(
                            *side,
                            &record.series_movie_link_id,
                            file,
                        )
                    })
                })
                .min_by_key(|(index, _, _)| *index)
                .map(|(_, side, file_id)| (record, side, file_id))
            })
            .collect::<Vec<_>>();
        if followed.is_empty() {
            return;
        }
        let pairs = crate::import_workflow::film_link::load_film_pairs(
            self,
            &followed
                .iter()
                .map(|(record, _, _)| *record)
                .collect::<Vec<_>>(),
        )
        .await;
        // Whether each facet's library renames, read once per facet.
        let mut rename_enabled = HashMap::<MediaFacet, bool>::new();
        // The paired film files to rename, grouped by the title holding them
        // so each title's rename is planned once.
        let mut destinations = Vec::<(Title, Vec<String>)>::new();
        let mut destination_index = HashMap::<String, usize>::new();
        for ((_, side, file_id), pair) in followed.into_iter().zip(pairs) {
            match self
                .paired_film_file_to_rename(pair, side, &mut rename_enabled)
                .await
            {
                Ok(Some((other, paired_id))) => match destination_index.get(&other.id) {
                    Some(index) => destinations[*index].1.push(paired_id),
                    None => {
                        destination_index.insert(other.id.clone(), destinations.len());
                        destinations.push((other, vec![paired_id]));
                    }
                },
                Ok(None) => {}
                Err(error) => {
                    tracing::warn!(error = %error, file_id = %file_id, "could not rename the paired film file");
                }
            }
        }
        for (other, paired_ids) in destinations {
            let ids = paired_ids.iter().map(String::as_str).collect::<Vec<_>>();
            match self.rename_files_with(actor, &other, &ids, false).await {
                Ok(outcomes) => {
                    for (paired_id, outcome) in paired_ids.iter().zip(outcomes) {
                        if !matches!(outcome, ReassignedFileRename::Placed { .. }) {
                            tracing::warn!(file_id = %paired_id, outcome = ?outcome, "the paired film file kept its name");
                        }
                    }
                }
                Err(error) => {
                    for paired_id in &paired_ids {
                        tracing::warn!(error = %error, file_id = %paired_id, "could not rename the paired film file");
                    }
                }
            }
        }
    }

    /// The paired title and its film file a rename on `side` of `pair` is
    /// carried to, when that title's library renames and it holds exactly
    /// one film file.
    async fn paired_film_file_to_rename(
        &self,
        pair: AppResult<crate::import_workflow::film_link::FilmPair>,
        side: crate::import_workflow::film_link::FilmSide,
        rename_enabled: &mut HashMap<MediaFacet, bool>,
    ) -> AppResult<Option<(Title, String)>> {
        use crate::import_workflow::film_link::{self, SideFile};
        let pair = pair?;
        let other = pair.title(side.other());
        let enabled = match rename_enabled.get(&other.facet) {
            Some(enabled) => *enabled,
            None => {
                let enabled = self.resolve_rename_enabled(&other.facet).await?;
                rename_enabled.insert(other.facet.clone(), enabled);
                enabled
            }
        };
        if !enabled {
            return Ok(None);
        }
        let SideFile::One(paired) = film_link::side_film_file(self, &pair, side.other()).await?
        else {
            return Ok(None);
        };
        Ok(Some((other.clone(), paired.id)))
    }

    /// Report every applied item of a title whose folder could not be
    /// recorded as failed. Its files moved, but the title still records its
    /// old folder, so the next scan would not find them there.
    async fn fail_rename_items_of_unrecorded_titles(
        &self,
        preview: &RenamePlan,
        item_results: &mut [RenameApplyItemResult],
        unrecorded_titles: &HashSet<String>,
        item_title_ids: Option<&RenameItemTitleIds>,
    ) {
        if unrecorded_titles.is_empty() {
            return;
        }
        // Companions carry no identity of their own; they belong to the
        // title of the media file they travel with.
        let primary_of_companion = preview
            .items
            .iter()
            .filter_map(|item| Some((item.current_path.as_str(), item.companion_of.as_deref()?)))
            .collect::<HashMap<_, _>>();
        let mut title_by_path: HashMap<String, Option<String>> = HashMap::new();
        for item in item_results.iter() {
            if item.status != RenameApplyStatus::Applied
                || primary_of_companion.contains_key(item.current_path.as_str())
            {
                continue;
            }
            let title_id = self.rename_item_title_id(item, item_title_ids).await;
            title_by_path.insert(item.current_path.clone(), title_id);
        }

        for item in item_results.iter_mut() {
            if item.status != RenameApplyStatus::Applied {
                continue;
            }
            let owning_path = primary_of_companion
                .get(item.current_path.as_str())
                .copied()
                .unwrap_or(item.current_path.as_str());
            let Some(Some(title_id)) = title_by_path.get(owning_path) else {
                continue;
            };
            if !unrecorded_titles.contains(title_id) {
                continue;
            }
            item.status = RenameApplyStatus::Failed;
            item.reason_code = RenameReason::FolderRecordFailed.into();
            item.error_message = Some(
                "the file moved, but the title's new folder could not be recorded; its previous folder is kept"
                    .to_string(),
            );
        }
    }

    /// Take a rolled-back media file's already-moved companions back with it.
    /// Each restored companion becomes its own Failed item so the operator sees
    /// that it was moved and put back rather than silently left behind (#224).
    async fn rollback_rename_companions_for_primary(
        &self,
        primary_current_path: &str,
        companions: Option<&Vec<String>>,
        item_results: &mut [RenameApplyItemResult],
    ) -> String {
        let Some(companions) = companions else {
            return String::new();
        };
        let mut restored = 0usize;
        let mut failures = 0usize;
        for companion_path in companions {
            let Some(index) = item_results.iter().position(|item| {
                item.current_path == *companion_path && item.status == RenameApplyStatus::Applied
            }) else {
                continue;
            };
            let rollback = self
                .services
                .library
                .library_renamer
                .rollback(std::slice::from_ref(&item_results[index]))
                .await;
            let item = &mut item_results[index];
            item.status = RenameApplyStatus::Failed;
            match rollback {
                Ok(_) => {
                    restored += 1;
                    item.reason_code = RenameReason::CompanionRolledBackWithPrimary.into();
                    item.error_message = Some(
                        "companion restored because its media file was rolled back".to_string(),
                    );
                    item.final_path = Some(item.current_path.clone());
                }
                Err(error) => {
                    failures += 1;
                    warn!(
                        companion_path = %companion_path,
                        primary_path = %primary_current_path,
                        error = %error,
                        "failed to roll back a companion alongside its media file"
                    );
                    // The companion is still where the rename put it, so the
                    // result keeps that destination as its final path.
                    item.reason_code = RenameReason::CompanionRollbackFailed.into();
                    item.error_message = Some(format!(
                        "its media file was rolled back but this companion could not be restored: {error}"
                    ));
                }
            }
        }

        if restored == 0 && failures == 0 {
            String::new()
        } else if failures == 0 {
            format!("; {restored} companion(s) restored")
        } else {
            format!("; {restored} companion(s) restored, {failures} could not be restored")
        }
    }

    /// Bring every title in the plan's root id in line with the root its folder
    /// is under. Best effort: a failure here must not stop the rename, which is
    /// planned entirely inside the containing root either way.
    ///
    /// Returns each planned title's folder path as it stood *before* the rename,
    /// which bounds the emptied-folder cleanup below.
    async fn heal_rename_plan_title_roots(
        &self,
        preview: &RenamePlan,
        item_title_ids: Option<&RenameItemTitleIds>,
    ) -> Vec<RenamePlanTitleFolder> {
        let probes = preview
            .items
            .iter()
            .map(rename_apply_probe_for_item)
            .collect::<Vec<_>>();
        // Healing one title writes only that title's row, so every title is
        // read up front in one statement instead of once per item.
        let titles = self
            .rename_titles_for_items(probes.iter(), item_title_ids)
            .await;
        let mut healed = HashSet::new();
        let mut title_folders = Vec::new();
        for probe in &probes {
            let Ok(Some(mut title)) = self
                .rename_item_title(probe, item_title_ids, titles.as_ref())
                .await
            else {
                continue;
            };
            if !healed.insert(title.id.clone()) {
                continue;
            }
            if let Some(folder_path) = title
                .folder_path
                .as_deref()
                .map(str::trim)
                .filter(|folder_path| !folder_path.is_empty())
            {
                title_folders.push(RenamePlanTitleFolder {
                    title_id: title.id.clone(),
                    folder_path: folder_path.to_string(),
                });
            }
            if let Err(error) = self
                .heal_title_root_folder_id_for_owned_folder(
                    &crate::location::ownership_guard::RENAME_APPLY_ENTRY,
                    &mut title,
                )
                .await
            {
                warn!(
                    title_id = %title.id,
                    error = %error,
                    "failed to heal the title root folder id before applying a rename"
                );
            }
        }
        title_folders
    }

    /// Remove the folders a rename emptied, deepest first.
    ///
    /// A folder-renaming plan moves every tracked file out of the old title (or
    /// season) folder and leaves the husk behind (#224). Only directories that
    /// are genuinely empty and strictly *inside* a configured library root are
    /// removed — never a root itself, that of a library whose facet cannot be
    /// read included, and never a directory still holding anything this rename
    /// did not move. Nothing in or under `kept_folders`
    /// is removed.
    async fn remove_emptied_rename_source_folders(
        &self,
        items: &[RenameApplyItemResult],
        planned_title_folders: &[String],
        kept_folders: &[String],
    ) {
        if planned_title_folders.is_empty() {
            return;
        }
        let roots = match self.all_library_root_folders().await {
            Ok(roots) => roots,
            Err(error) => {
                warn!(error = %error, "skipping rename source-folder cleanup: roots unavailable");
                return;
            }
        };
        if roots.is_empty() {
            return;
        }
        // Wider than the roots above, and only ever a reason to keep a folder.
        let protected_roots = match self.all_library_root_paths().await {
            Ok(paths) => paths
                .iter()
                .map(|path| crate::stored_paths::folder_path_identity_key(path))
                .collect::<HashSet<_>>(),
            Err(error) => {
                warn!(error = %error, "skipping rename source-folder cleanup: protected roots unavailable");
                return;
            }
        };

        let mut directories = BTreeSet::new();
        for item in items {
            if !matches!(item.status, RenameApplyStatus::Applied) {
                continue;
            }
            let Some(final_path) = item.final_path.as_deref() else {
                continue;
            };
            let source = stored_path_to_path_buf(&item.current_path);
            let target = stored_path_to_path_buf(final_path);
            let (Some(source_dir), Some(target_dir)) = (source.parent(), target.parent()) else {
                continue;
            };
            if source_dir != target_dir {
                directories.insert(path_to_stored_string(source_dir));
            }
        }

        let mut ordered = directories.into_iter().collect::<Vec<_>>();
        ordered.sort_by_key(|directory| {
            std::cmp::Reverse(stored_path_to_path_buf(directory).components().count())
        });

        for directory in ordered {
            let mut current = stored_path_to_path_buf(&directory);
            loop {
                if !path_is_inside_any_library_root(&current, &roots) {
                    break;
                }
                // One root can sit inside another, and so inside a title folder.
                if protected_roots.contains(&crate::stored_paths::folder_path_identity_key(
                    &path_to_stored_string(&current),
                )) {
                    break;
                }
                // The climb stops at the title folder: an operator's empty
                // organising directory above it is not ours to remove (#224).
                if !path_is_within_a_planned_title_folder(&current, planned_title_folders) {
                    break;
                }
                if path_is_within_a_planned_title_folder(&current, kept_folders) {
                    break;
                }
                if !directory_is_empty(&current).await {
                    break;
                }
                let removal = Disk::process().remove(&current, Remove::EmptyDir).await;
                if !matches!(removal, Ok(Removal::Removed)) {
                    warn!(
                        directory = %current.display(),
                        error = ?removal,
                        "could not remove the folder a rename emptied"
                    );
                    break;
                }
                tracing::info!(
                    directory = %current.display(),
                    "removed the folder a rename emptied"
                );
                match current.parent() {
                    Some(parent) => current = parent.to_path_buf(),
                    None => break,
                }
            }
        }
    }

    /// Refuse a plan whose destination folder another title owns, or that is
    /// not a folder any title may own. Checked once per title that has a file
    /// to move, against the folder the plan resolved for it.
    async fn preflight_rename_folder_ownership(&self, preview: &RenamePlan) -> AppResult<()> {
        self.preflight_rename_title_folder_overlap(preview).await?;
        let mut checked = HashSet::new();
        let all_roots = ProtectedRoots::default();
        for item in &preview.items {
            if !matches!(
                item.write_action,
                RenameWriteAction::Move | RenameWriteAction::Replace
            ) || item.proposed_path.is_none()
            {
                continue;
            }
            let probe = rename_apply_probe_for_item(item);
            let Some(title) = self.resolve_title_for_rename_item(&probe).await? else {
                continue;
            };
            if !checked.insert(title.id.clone()) {
                continue;
            }
            let Some(folder_path) = planned_rename_title_folder(preview, &title.id) else {
                continue;
            };
            if let Some(violation) = self
                .rename_title_folder_root_violation(&title, folder_path, &all_roots)
                .await?
            {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::FolderNotTitleBoundary,
                    format!(
                        "refusing to rename {}: its destination folder {} is not a title folder ({})",
                        title.name,
                        folder_path,
                        violation.as_str()
                    ),
                ));
            }
            crate::folder_ownership::ensure_folder_move_available_to_title(
                self,
                &title,
                &stored_path_to_path_buf(folder_path),
            )
            .await?;
            // The record written after the move runs these checks too; asking
            // now refuses a folder the title cannot own before a file moves.
            if !title.folder_path.as_deref().is_some_and(|current| {
                crate::stored_paths::folder_paths_match(current, folder_path)
            }) {
                self.services
                    .catalog
                    .titles
                    .check_title_folder_writes(&[crate::TitleFolderWrite::assign(
                        &title.id,
                        folder_path,
                    )
                    .expecting(title.folder_path.clone())])
                    .await?;
            }
        }
        Ok(())
    }

    /// Refuse a plan that would leave two titles sharing a folder, or one
    /// title's folder inside another's. Only titles the rename puts files in
    /// are judged, against each other and against the folders the titles it
    /// leaves alone are recorded at; two untouched titles that already overlap
    /// are not this rename's doing and do not hold it back.
    async fn preflight_rename_title_folder_overlap(&self, preview: &RenamePlan) -> AppResult<()> {
        if preview.title_folders.is_empty() {
            return Ok(());
        }
        // Every title of the facet, not only those in the plan: a rename of a
        // single title can still land in or around another title's folder.
        // A bulk rename shares these, and what it learned from disk, between
        // its titles.
        let context = rename_overlap::current_rename_overlap_context();
        let recorded = context.recorded_title_folders(self, &preview.facet).await?;
        let roots = self.all_library_root_paths().await?;
        let spellings = context
            .comparison_spellings(&preview.title_folders, &recorded, roots.clone())
            .await;
        let recorded_folders = |include: &dyn Fn(&str) -> bool| {
            recorded
                .iter()
                .filter(|folder| include(&folder.title_id))
                .map(|folder| RenamePlanTitleFolder {
                    title_id: folder.title_id.clone(),
                    folder_path: folder.folder_path.clone(),
                })
                .collect::<Vec<_>>()
        };
        // Counting every title as moving can only find more overlaps, so a
        // plan clear on that count needs no per-item lookups.
        if title_folder_overlap_in(
            &preview.title_folders,
            &recorded_folders(&|_| true),
            &spellings,
        )
        .is_none()
        {
            return Ok(());
        }
        let libraries = recorded
            .iter()
            .map(|folder| (folder.title_id.as_str(), folder.library_id.as_str()))
            .collect::<HashMap<_, _>>();
        let planned = match self.rename_plan_titles_with_work(preview).await? {
            Some(moving) => preview
                .title_folders
                .iter()
                .filter(|folder| moving.contains(&folder.title_id))
                .cloned()
                .collect::<Vec<_>>(),
            None => preview.title_folders.clone(),
        };
        if planned.is_empty() {
            return Ok(());
        }
        let planned_ids = planned
            .iter()
            .map(|folder| folder.title_id.clone())
            .collect::<HashSet<_>>();
        let mut standing = recorded_folders(&|title_id| !planned_ids.contains(title_id));
        loop {
            let Some(overlap) = title_folder_overlap_in(&planned, &standing, &spellings) else {
                return Ok(());
            };
            // A record at or above a library root is not a title folder at
            // all; every title folder in the library sits under it, so it
            // cannot be what a planned folder collides with.
            let mut not_a_title_folder = None;
            for claim in [overlap.outer, overlap.inner] {
                if claim.planned {
                    continue;
                }
                if let Some(library_id) = libraries.get(claim.folder.title_id.as_str())
                    && self
                        .rename_title_folder_root_violation_in_library(
                            library_id,
                            &claim.folder.folder_path,
                            &roots,
                        )
                        .await?
                        .is_some()
                {
                    not_a_title_folder = Some(claim.folder.title_id.clone());
                }
            }
            if let Some(title_id) = not_a_title_folder {
                standing.retain(|folder| folder.title_id != title_id);
                continue;
            }
            let describe = |claim: TitleFolderClaim<'_>, name: &str| {
                if claim.planned {
                    format!("the folder planned for {name}")
                } else {
                    format!("the current folder of {name}")
                }
            };
            let outer = describe(
                overlap.outer,
                &self
                    .rename_title_display_name(&overlap.outer.folder.title_id)
                    .await,
            );
            let inner = describe(
                overlap.inner,
                &self
                    .rename_title_display_name(&overlap.inner.folder.title_id)
                    .await,
            );
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenameFoldersOverlap,
                if overlap.nested {
                    format!(
                        "refusing to rename: {inner} ({}) is inside {outer} ({})",
                        overlap.inner.folder.folder_path, overlap.outer.folder.folder_path
                    )
                } else {
                    format!(
                        "refusing to rename: {outer} and {inner} are the same folder ({})",
                        overlap.outer.folder.folder_path
                    )
                },
            ));
        }
    }

    /// The titles a plan moves or replaces files of, or would but for another
    /// title in the plan taking the destination, or `None` when a moving
    /// item's title cannot be told; the caller then counts every title in the
    /// plan as moving.
    async fn rename_plan_titles_with_work(
        &self,
        preview: &RenamePlan,
    ) -> AppResult<Option<HashSet<String>>> {
        let media_items = preview
            .items
            .iter()
            .filter(|item| item.companion_of.is_none())
            .map(|item| (item.current_path.as_str(), item))
            .collect::<HashMap<_, _>>();
        let mut owners = Vec::new();
        let mut seen = HashSet::new();
        // An item skipped because another title in this plan claimed its
        // destination wants that folder just as much as the item that got it.
        for item in preview.items.iter().filter(|item| {
            matches!(
                item.write_action,
                RenameWriteAction::Move | RenameWriteAction::Replace
            ) || (item.write_action == RenameWriteAction::Skip
                && item.reason_code.is(RenameReason::CollisionWithinPlan))
        }) {
            // A sidecar belongs to the title of the media file it follows.
            let owner = match item.companion_of.as_deref() {
                Some(primary) => media_items.get(primary).copied(),
                None => Some(item),
            };
            let Some(owner) = owner else {
                return Ok(None);
            };
            if seen.insert(owner.current_path.as_str()) {
                owners.push(owner);
            }
        }
        let mut moving = HashSet::new();
        for owner in owners {
            let title_id = if let Some(media_file_id) = owner.media_file_id.as_deref() {
                self.services
                    .library
                    .media_files
                    .get_media_file_summary_by_id(media_file_id)
                    .await?
                    .map(|file| file.title_id)
            } else if let Some(collection_id) = owner.collection_id.as_deref() {
                self.services
                    .catalog
                    .shows
                    .get_collection_by_id(collection_id)
                    .await?
                    .map(|collection| collection.title_id)
            } else {
                None
            };
            let Some(title_id) = title_id else {
                return Ok(None);
            };
            moving.insert(title_id);
        }
        // A folder repair records the planned folder, claiming it as surely as
        // a move into it would.
        moving.extend(
            preview
                .folder_repairs
                .iter()
                .map(|repair| repair.title_id.clone()),
        );
        Ok(Some(moving))
    }

    /// A title's name for a refusal message, or its id when it cannot be read.
    async fn rename_title_display_name(&self, title_id: &str) -> String {
        match self.services.catalog.titles.get_by_id(title_id).await {
            Ok(Some(title)) => title.name,
            _ => title_id.to_string(),
        }
    }

    /// Check a planned title folder against the configured roots.
    async fn rename_title_folder_root_violation(
        &self,
        title: &Title,
        folder_path: &str,
        all_roots: &ProtectedRoots,
    ) -> AppResult<Option<crate::title_folder_rules::TitleFolderRootViolation>> {
        let all_roots = all_roots
            .get_or_try_init(|| self.all_library_root_paths())
            .await?;
        self.rename_title_folder_root_violation_in_library(
            &title.library_id,
            folder_path,
            all_roots,
        )
        .await
    }

    /// [`Self::rename_title_folder_root_violation`] for a title of the library
    /// `library_id`.
    async fn rename_title_folder_root_violation_in_library(
        &self,
        library_id: &str,
        folder_path: &str,
        all_roots: &[String],
    ) -> AppResult<Option<crate::title_folder_rules::TitleFolderRootViolation>> {
        let mut library_roots = self
            .services
            .catalog
            .libraries
            .get_by_id(library_id)
            .await?
            .map(|library| {
                library
                    .roots
                    .into_iter()
                    .map(|root| root.path)
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();
        if library_roots.is_empty() {
            // A library without roots planned against the facet default root,
            // which is the folder's parent by construction; only the checks
            // against configured roots apply.
            if let Some(parent) = stored_path_to_path_buf(folder_path).parent() {
                library_roots.push(path_to_stored_string(parent));
            }
        }
        Ok(crate::title_folder_rules::title_folder_root_violation(
            folder_path,
            &library_roots,
            all_roots,
        ))
    }

    /// Record each renamed title's planned folder, once, after its files moved.
    ///
    /// The record follows the title's files: the folder is recorded when at
    /// least as many of them sit inside it as outside it. A scan treats files
    /// outside the recorded folder as a second copy and detaches them, so after
    /// a partial apply (skipped, failed or rolled-back items) the record goes
    /// wherever that costs the fewest. Files left behind are logged. A folder that cannot be
    /// determined leaves the record unchanged.
    ///
    /// Returns the titles whose folder could not be recorded because the
    /// attempt failed.
    async fn persist_rename_title_folders(
        &self,
        preview: &RenamePlan,
        item_results: &[RenameApplyItemResult],
        item_title_ids: Option<&RenameItemTitleIds>,
    ) -> HashSet<String> {
        if preview.title_folders.is_empty() {
            return HashSet::new();
        }
        let mut moved_titles = HashSet::new();
        for item in item_results {
            if item.status != RenameApplyStatus::Applied
                || !matches!(
                    item.write_action,
                    RenameWriteAction::Move | RenameWriteAction::Replace
                )
            {
                continue;
            }
            if let Some(title_id) = self.rename_item_title_id(item, item_title_ids).await {
                moved_titles.insert(title_id);
            }
        }

        let mut unrecorded = HashSet::new();
        for planned in &preview.title_folders {
            if !moved_titles.contains(&planned.title_id) {
                continue;
            }
            if let Err(error) = self.persist_rename_title_folder(planned).await {
                warn!(
                    title_id = %planned.title_id,
                    folder_path = %planned.folder_path,
                    error = %error,
                    "failed to record the renamed title's folder; the previous folder is kept"
                );
                unrecorded.insert(planned.title_id.clone());
            }
        }
        for planned in &preview.folder_repairs {
            if moved_titles.contains(&planned.title_id) {
                continue;
            }
            if let Err(error) = self.repair_rename_title_folder(planned).await {
                warn!(
                    title_id = %planned.title_id,
                    folder_path = %planned.folder_path,
                    error = %error,
                    "failed to repair the title's folder record; the previous folder is kept"
                );
                unrecorded.insert(planned.title_id.clone());
            }
        }
        unrecorded
    }

    /// Record the planned folder for a title none of whose files moved, when
    /// its current record is not a title folder and every one of its files
    /// and collection paths is already inside the planned one, so a later scan
    /// detaches nothing. Checked again here because the plan
    /// may have been built a while ago.
    async fn repair_rename_title_folder(&self, planned: &RenamePlanTitleFolder) -> AppResult<()> {
        let Some(title) = self
            .services
            .catalog
            .titles
            .get_by_id(&planned.title_id)
            .await?
        else {
            return Ok(());
        };
        if !self
            .rename_folder_repair_applies(&title, planned, &ProtectedRoots::default())
            .await?
        {
            return Ok(());
        }
        if let Some(owner) =
            crate::folder_ownership::find_other_folder_owner(self, &title, &planned.folder_path)
                .await?
        {
            warn!(
                title_id = %title.id,
                folder_path = %planned.folder_path,
                owner_title_id = %owner.title_id,
                "not repairing the title's folder record: another title owns the planned folder"
            );
            return Ok(());
        }
        tracing::info!(
            title_id = %title.id,
            previous_folder = %title.folder_path.as_deref().unwrap_or_default(),
            folder_path = %planned.folder_path,
            "repaired a title folder record that was not a title folder"
        );
        // None of this title's files moved, so a write lost to a concurrent
        // change leaves the record where its files still are.
        match self
            .record_renamed_title_folder(&title, &planned.folder_path)
            .await
        {
            Err(error) if crate::folder_ownership::title_folder_write_lost(&error) => {
                warn!(
                    title_id = %title.id,
                    folder_path = %planned.folder_path,
                    reason = error.validation_reason().unwrap_or_default(),
                    "keeping the title's previous folder: the folder record changed before the write"
                );
                Ok(())
            }
            result => result,
        }
    }

    /// Record a title folder chosen by rename. A write refused because the
    /// catalog moved on since the caller's checks is returned as the refusal.
    async fn record_renamed_title_folder(&self, title: &Title, folder_path: &str) -> AppResult<()> {
        let write = crate::TitleFolderWrite::assign(&title.id, folder_path)
            .expecting(title.folder_path.clone());
        self.services
            .catalog
            .titles
            .assign_title_folders(&[write])
            .await
    }

    async fn persist_rename_title_folder(&self, planned: &RenamePlanTitleFolder) -> AppResult<()> {
        let Some(title) = self
            .services
            .catalog
            .titles
            .get_by_id(&planned.title_id)
            .await?
        else {
            return Ok(());
        };
        let planned_path = stored_path_to_path_buf(&planned.folder_path);
        let folder_path = if Self::rename_folder_differs_only_by_case(
            title.folder_path.as_deref(),
            &planned.folder_path,
        ) {
            Self::resolve_existing_path_spelling(&planned_path).await
        } else {
            planned_path
        };
        let folder_path = path_to_stored_string(&folder_path);
        let folder_path = folder_path.as_str();
        if title
            .folder_path
            .as_deref()
            .is_some_and(|current| crate::stored_paths::folder_paths_match(current, folder_path))
        {
            return Ok(());
        }
        if let Some(violation) = self
            .rename_title_folder_root_violation(&title, folder_path, &ProtectedRoots::default())
            .await?
        {
            warn!(
                title_id = %title.id,
                folder_path = %folder_path,
                violation = violation.as_str(),
                "not recording a renamed title folder that is not a title folder"
            );
            return Ok(());
        }
        // A file linked to several episodes is listed once per episode; it is
        // still one file, so it is counted once.
        let mut counted_files = HashSet::new();
        let (inside, outside): (Vec<_>, Vec<_>) = self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_title(&title.id)
            .await?
            .into_iter()
            .filter(|file| file.role.is_primary() && counted_files.insert(file.id.clone()))
            .partition(|file| {
                crate::title_folder_rules::stored_path_is_inside_folder(
                    folder_path,
                    &file.file_path,
                )
            });
        if inside.len() < outside.len() || inside.is_empty() {
            warn!(
                title_id = %title.id,
                folder_path = %folder_path,
                moved = inside.len(),
                left_behind = outside.len(),
                "keeping the title's previous folder: most of its media files are not in the renamed folder"
            );
            return Ok(());
        }
        if let Some(left_behind) = outside.first() {
            warn!(
                title_id = %title.id,
                folder_path = %folder_path,
                left_behind = outside.len(),
                file_path = %left_behind.file_path,
                "recording the renamed title folder although some media files did not move into it"
            );
        }
        // From here most of the title's files are in the renamed folder, so a
        // record left on the previous folder no longer matches them: both
        // refusals below are returned, and the caller keeps every folder of
        // this title on disk.
        if let Some(owner) =
            crate::folder_ownership::find_other_folder_owner(self, &title, folder_path).await?
        {
            return Err(AppError::validation_refused(
                crate::error_reasons::folder_ownership::FolderOwnershipReason::FolderAlreadyOwnedTitle,
                format!(
                    "the renamed folder {folder_path} is owned by title {}; the previous folder is kept",
                    owner.title_id
                ),
            ));
        }
        self.record_renamed_title_folder(&title, folder_path).await
    }

    /// The on-disk spelling lookup scans the planned folder's parent, which is
    /// the library root for a bulk rename. Only a planned folder that differs
    /// from the recorded one by letter case alone needs it.
    pub(crate) fn rename_folder_differs_only_by_case(current: Option<&str>, planned: &str) -> bool {
        current.is_some_and(|current| {
            current != planned && crate::stored_paths::paths_match_ignoring_case(current, planned)
        })
    }

    async fn resolve_existing_path_spelling(path: &Path) -> PathBuf {
        let (Some(parent), Some(file_name)) = (path.parent(), path.file_name()) else {
            return path.to_path_buf();
        };
        // The exact name ends the scan; an entry the listing failed on ends
        // it with what was found so far.
        let (wanted, name) = (path_to_stored_string(path), file_name.to_os_string());
        let disk = Disk::process();
        let found = disk.visit(parent, None, move |found, entry| {
            let Ok(entry) = entry else {
                return ControlFlow::Break(());
            };
            let exact = entry.name() == name;
            if exact
                || crate::stored_paths::paths_match_ignoring_case(
                    &path_to_stored_string(entry.path()),
                    &wanted,
                )
            {
                *found = Some(entry.into_path());
            }
            if exact {
                return ControlFlow::Break(());
            }
            ControlFlow::Continue(())
        });
        found
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| path.to_path_buf())
    }

    async fn library_id_for_rename_item(&self, item: &RenameApplyItemResult) -> Option<String> {
        self.resolve_title_for_rename_item(item)
            .await
            .ok()
            .flatten()
            .map(|title| title.library_id)
    }

    /// Re-point external subtitle records at the files a rename just moved.
    ///
    /// Sidecars move as companion items, which carry no database identity, so
    /// `persist_rename_item_paths` never touches them: their rows kept the old
    /// path and the title listed subtitles under names that no longer existed.
    /// No refresh could fix that, because the stale value was in the database
    /// rather than any cache (#226).
    ///
    /// Each row is rewritten in place rather than rediscovered. Rediscovery
    /// would drop a downloaded subtitle's provider, score and sync state, and
    /// would skip a sidecar whose name carries no language tag outright. The
    /// plan already says exactly where every file went; this only records it.
    /// It runs once the whole plan is persisted, and only applied items count,
    /// so a companion rolled back with its media file keeps its old row.
    async fn repoint_rename_external_subtitles(&self, items: &[RenameApplyItemResult]) {
        let moved = items
            .iter()
            .filter(|item| matches!(item.status, RenameApplyStatus::Applied))
            .filter_map(|item| Some((item.current_path.as_str(), item.final_path.as_deref()?)))
            .filter(|(from, to)| !crate::stored_paths::paths_match(from, to))
            .collect::<Vec<_>>();
        if moved.is_empty() {
            return;
        }
        // Keyed by the identity `paths_match` compares; the first moved item
        // with a key wins, as a front-to-back search finds it.
        let mut moved_by_key = HashMap::<String, &str>::with_capacity(moved.len());
        for (from, to) in &moved {
            if let Some(key) = crate::stored_paths::path_identity_key(from) {
                moved_by_key.entry(key).or_insert(*to);
            }
        }

        let media_file_ids = items
            .iter()
            .filter(|item| matches!(item.status, RenameApplyStatus::Applied))
            .filter_map(|item| item.media_file_id.as_deref())
            .collect::<BTreeSet<_>>();
        for media_file_id in media_file_ids {
            let subtitles = match self
                .services
                .workflow
                .subtitle_downloads
                .list_for_media_file(media_file_id)
                .await
            {
                Ok(subtitles) => subtitles,
                Err(error) => {
                    warn!(
                        error = %error,
                        file_id = media_file_id,
                        "failed to list external subtitles for a renamed media file"
                    );
                    continue;
                }
            };
            for mut subtitle in subtitles {
                let Some(final_path) = crate::stored_paths::path_identity_key(&subtitle.file_path)
                    .and_then(|key| moved_by_key.get(&key).copied())
                else {
                    continue;
                };
                subtitle.file_path = final_path.to_string();
                if let Err(error) = self
                    .services
                    .workflow
                    .subtitle_downloads
                    .insert(&subtitle)
                    .await
                {
                    warn!(
                        error = %error,
                        subtitle_id = subtitle.id.as_str(),
                        file_id = media_file_id,
                        final_path,
                        "failed to re-point an external subtitle after rename"
                    );
                }
            }
        }
    }

    async fn emit_rename_notifications(
        &self,
        actor: &User,
        items: &[RenameApplyItemResult],
        item_title_ids: Option<&RenameItemTitleIds>,
    ) {
        let mut grouped: HashMap<String, (Title, Vec<NotificationMediaUpdate>, Vec<String>)> =
            HashMap::new();
        let mut cached_episode_ids_by_file: HashMap<String, Vec<String>> = HashMap::new();
        // Each title's file list is read once; it answers every file of it.
        let mut listed_titles = HashSet::<String>::new();
        // Read after the title folders were recorded, so each event carries
        // the title as it now stands.
        let titles = self
            .rename_titles_for_items(
                items.iter().filter(|item| {
                    matches!(item.status, RenameApplyStatus::Applied) && item.final_path.is_some()
                }),
                item_title_ids,
            )
            .await;

        for item in items {
            if !matches!(item.status, RenameApplyStatus::Applied) {
                continue;
            }

            let Some(final_path) = item.final_path.clone() else {
                continue;
            };

            let title = match self
                .rename_item_title(item, item_title_ids, titles.as_ref())
                .await
            {
                Ok(Some(title)) => title,
                Ok(None) => continue,
                Err(error) => {
                    warn!(
                        error = %error,
                        current_path = item.current_path.as_str(),
                        "failed to resolve title for rename notification"
                    );
                    continue;
                }
            };

            let episode_ids = if let Some(media_file_id) = item.media_file_id.as_deref() {
                if !cached_episode_ids_by_file.contains_key(media_file_id)
                    && listed_titles.insert(title.id.clone())
                {
                    // Every file of the title gets its entry, in list order,
                    // as a read filtered to that one file would give it. A
                    // failed read leaves the file with no episodes, as before.
                    for media_file in self
                        .services
                        .library
                        .media_files
                        .list_media_file_summaries_for_title(&title.id)
                        .await
                        .unwrap_or_default()
                    {
                        let ids = cached_episode_ids_by_file.entry(media_file.id).or_default();
                        if let Some(episode_id) = media_file.episode_id {
                            ids.push(episode_id);
                        }
                    }
                }
                cached_episode_ids_by_file
                    .get(media_file_id)
                    .cloned()
                    .unwrap_or_default()
            } else {
                Vec::new()
            };

            let entry = grouped
                .entry(title.id.clone())
                .or_insert_with(|| (title.clone(), Vec::new(), Vec::new()));
            entry
                .1
                .push(NotificationMediaUpdate::deleted(item.current_path.clone()));
            entry.1.push(NotificationMediaUpdate::created(final_path));
            for episode_id in episode_ids {
                if !entry.2.contains(&episode_id) {
                    entry.2.push(episode_id);
                }
            }
        }

        for (_title_id, (title, updates, episode_ids)) in grouped {
            if updates.is_empty() {
                continue;
            }

            if let Err(error) = self
                .append_domain_event(new_title_domain_event(
                    actor,
                    &title,
                    media_file_renamed_payload(&title, &updates, episode_ids),
                ))
                .await
            {
                warn!(
                    error = %error,
                    title = title.name.as_str(),
                    "failed to append media file renamed domain event"
                );
            }
        }
    }

    async fn resolve_title_for_rename_item(
        &self,
        item: &RenameApplyItemResult,
    ) -> AppResult<Option<Title>> {
        let title_id = if let Some(media_file_id) = item.media_file_id.as_deref() {
            self.services
                .library
                .media_files
                .get_media_file_summary_by_id(media_file_id)
                .await?
                .map(|file| file.title_id)
        } else if let Some(collection_id) = item.collection_id.as_deref() {
            self.services
                .catalog
                .shows
                .get_collection_by_id(collection_id)
                .await?
                .map(|collection| collection.title_id)
        } else {
            None
        };

        match title_id {
            Some(title_id) => self.services.catalog.titles.get_by_id(&title_id).await,
            None => Ok(None),
        }
    }

    /// Which title owns each plan item's media file or collection, in two
    /// reads for the whole plan. `None` when a read failed.
    async fn load_rename_item_title_ids(
        &self,
        items: &[RenamePlanItem],
    ) -> Option<RenameItemTitleIds> {
        let file_ids = items
            .iter()
            .filter_map(|item| item.media_file_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let collection_ids = items
            .iter()
            .filter(|item| item.media_file_id.is_none())
            .filter_map(|item| item.collection_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        let by_media_file = if file_ids.is_empty() {
            HashMap::new()
        } else {
            match self
                .services
                .library
                .media_files
                .list_media_file_title_ids(&file_ids)
                .await
            {
                Ok(owners) => owners.into_iter().collect(),
                Err(error) => {
                    warn!(error = %error, "reading rename item owners failed; resolving per item");
                    return None;
                }
            }
        };
        let by_collection = if collection_ids.is_empty() {
            HashMap::new()
        } else {
            match self
                .services
                .catalog
                .shows
                .get_collections_by_ids(&collection_ids)
                .await
            {
                Ok(collections) => collections
                    .into_iter()
                    .map(|collection| (collection.id, collection.title_id))
                    .collect(),
                Err(error) => {
                    warn!(error = %error, "reading rename item owners failed; resolving per item");
                    return None;
                }
            }
        };
        Some(RenameItemTitleIds {
            by_media_file,
            by_collection,
        })
    }

    /// The titles owning `items`, keyed by id, in one read. `None` when the
    /// owners are not known or the read failed; callers then look each item
    /// up on its own.
    async fn rename_titles_for_items<'a>(
        &self,
        items: impl Iterator<Item = &'a RenameApplyItemResult>,
        item_title_ids: Option<&RenameItemTitleIds>,
    ) -> Option<HashMap<String, Title>> {
        let item_title_ids = item_title_ids?;
        let title_ids = items
            .filter_map(|item| item_title_ids.title_id_for_result(item))
            .map(str::to_owned)
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();
        if title_ids.is_empty() {
            return Some(HashMap::new());
        }
        match self.services.catalog.titles.get_by_ids(&title_ids).await {
            Ok(titles) => Some(
                titles
                    .into_iter()
                    .map(|title| (title.id.clone(), title))
                    .collect(),
            ),
            Err(error) => {
                warn!(error = %error, "reading renamed titles failed; resolving per item");
                None
            }
        }
    }

    /// [`Self::resolve_title_for_rename_item`] answered from the reads made
    /// once for the apply, when they succeeded.
    async fn rename_item_title(
        &self,
        item: &RenameApplyItemResult,
        item_title_ids: Option<&RenameItemTitleIds>,
        titles: Option<&HashMap<String, Title>>,
    ) -> AppResult<Option<Title>> {
        match (item_title_ids, titles) {
            (Some(item_title_ids), Some(titles)) => Ok(item_title_ids
                .title_id_for_result(item)
                .and_then(|title_id| titles.get(title_id))
                .cloned()),
            _ => self.resolve_title_for_rename_item(item).await,
        }
    }

    /// The id of the title owning `item`. A per-item lookup that fails counts
    /// as no title, as it always has.
    async fn rename_item_title_id(
        &self,
        item: &RenameApplyItemResult,
        item_title_ids: Option<&RenameItemTitleIds>,
    ) -> Option<String> {
        match item_title_ids {
            Some(item_title_ids) => item_title_ids.title_id_for_result(item).map(str::to_owned),
            None => self
                .resolve_title_for_rename_item(item)
                .await
                .ok()
                .flatten()
                .map(|title| title.id),
        }
    }

    /// Record the new path of every applied media-file item that has no
    /// collection, [`RENAME_PATH_WRITE_CHUNK`] items per transaction. Returns,
    /// per item, whether its path is now recorded; an item left `false` is
    /// written by [`Self::persist_rename_item_paths`].
    async fn persist_rename_media_paths_batched(
        &self,
        item_results: &[RenameApplyItemResult],
    ) -> Vec<bool> {
        let mut persisted = vec![false; item_results.len()];
        let batchable = item_results
            .iter()
            .enumerate()
            .filter(|(_, item)| {
                item.status == RenameApplyStatus::Applied && item.collection_id.is_none()
            })
            .filter_map(|(index, item)| {
                Some((index, item.media_file_id.clone()?, item.final_path.clone()?))
            })
            .collect::<Vec<_>>();
        // One item gains nothing from a batch; it is written on its own path.
        if batchable.len() < 2 {
            return persisted;
        }
        for chunk in batchable.chunks(RENAME_PATH_WRITE_CHUNK) {
            let paths = chunk
                .iter()
                .map(|(_, file_id, final_path)| (file_id.clone(), final_path.clone()))
                .collect::<Vec<_>>();
            match self
                .services
                .library
                .media_files
                .update_media_file_paths(&paths)
                .await
            {
                Ok(()) => {
                    for (index, _, _) in chunk {
                        persisted[*index] = true;
                    }
                }
                Err(error) => warn!(
                    error = %error,
                    items = chunk.len(),
                    "batched rename path write failed; writing the items one by one"
                ),
            }
        }
        persisted
    }

    async fn persist_rename_item_paths(
        &self,
        item: &RenameApplyItemResult,
        final_path: &str,
    ) -> Result<(), RenamePersistenceFailure> {
        let mut state = RenamePersistenceState::default();

        if let Some(media_file_id) = item.media_file_id.as_deref()
            && let Err(error) = self
                .services
                .library
                .media_files
                .update_media_file_path(media_file_id, final_path)
                .await
        {
            return Err(RenamePersistenceFailure { error, state });
        } else if item.media_file_id.is_some() {
            state.media_file_updated = true;
        }

        if let Some(collection_id) = item.collection_id.as_deref()
            && let Err(error) = self
                .services
                .catalog
                .shows
                .update_collection(
                    collection_id,
                    CollectionUpdate {
                        ordered_path: Some(final_path.to_string()),
                        ..Default::default()
                    },
                )
                .await
        {
            return Err(RenamePersistenceFailure { error, state });
        }

        // The title's folder is recorded once per title after every item has
        // been applied (`persist_rename_title_folders`), never from a single
        // file's move.
        Ok(())
    }

    async fn rollback_rename_item_after_db_failure(
        &self,
        item: &RenameApplyItemResult,
        state: &RenamePersistenceState,
    ) -> RenameRollbackOutcome {
        let mut details = Vec::new();
        let mut fully_restored = true;
        let mut filesystem_restored = false;

        match item.write_action {
            RenameWriteAction::Move => match self
                .services
                .library
                .library_renamer
                .rollback(std::slice::from_ref(item))
                .await
            {
                Ok(_) => {
                    filesystem_restored = true;
                }
                Err(error) => {
                    fully_restored = false;
                    details.push(format!("filesystem rollback failed: {error}"));
                }
            },
            _ => {
                fully_restored = false;
                details.push("filesystem rollback unavailable for this write action".to_string());
            }
        }

        if filesystem_restored
            && state.media_file_updated
            && let Some(media_file_id) = item.media_file_id.as_deref()
            && let Err(error) = self
                .services
                .library
                .media_files
                .update_media_file_path(media_file_id, &item.current_path)
                .await
        {
            fully_restored = false;
            details.push(format!("media file rollback failed: {error}"));
        }

        if details.is_empty() {
            RenameRollbackOutcome {
                fully_restored,
                detail: "rollback succeeded".to_string(),
            }
        } else {
            RenameRollbackOutcome {
                fully_restored,
                detail: format!("rollback failed: {}", details.join("; ")),
            }
        }
    }

    async fn build_rename_plan_for_titles(
        &self,
        facet: MediaFacet,
        titles: &[Title],
        title_id: Option<String>,
        settings: RenamePlanSettings,
        effective_languages: &HashMap<String, String>,
        proposed_layouts: Option<&ProposedEpisodeLayouts>,
    ) -> AppResult<RenamePlan> {
        let mut planning = RenamePlanningState::default();
        let mut items = Vec::new();
        let mut title_folders = Vec::new();
        let mut folder_repairs = Vec::new();
        let repair_roots = ProtectedRoots::default();
        let mut layout_checks = Vec::new();
        // A failed read costs only the titles that hold an added quality
        // profile's file; the rest plan as they always have.
        let mut quality_profile_names = match self.rename_quality_profile_names(titles).await {
            Ok(names) => Some(names),
            Err(error) => {
                tracing::warn!(%error, "quality profile names for a rename could not be read");
                None
            }
        };
        for title in titles {
            let effective_language = effective_languages
                .get(&title.id)
                .map(String::as_str)
                .unwrap_or("eng");
            let (mut title_items, title_folder) = self
                .build_rename_plan_items_for_title(
                    title,
                    effective_language,
                    &settings,
                    &mut planning,
                    &mut layout_checks,
                    proposed_layouts,
                    quality_profile_names
                        .as_mut()
                        .map(|names| names.remove(&title.id).unwrap_or_default()),
                )
                .await?;
            // A movie whose folder move would strand an Additional is blocked
            // here, per title, so the preview names it and applying leaves it
            // alone while the rest of the plan goes ahead.
            if crate::facet_definition(&facet).title_files == crate::TitleFiles::OnePrimary
                && let Some(planned) = title_folder.as_ref()
                && self
                    .additional_movie_folder_move_blocked(planned, &title_items)
                    .await?
            {
                for item in title_items.iter_mut().filter(|item| {
                    matches!(
                        item.write_action,
                        RenameWriteAction::Move | RenameWriteAction::Replace
                    )
                }) {
                    item.write_action = RenameWriteAction::Error;
                    item.reason_code = RenameReason::AdditionalFolderMoveBlocked.into();
                }
            }
            if let Some(planned) = title_folder.as_ref()
                && !title_items.is_empty()
                && title_items
                    .iter()
                    .all(|item| item.write_action == RenameWriteAction::Noop)
                && self
                    .rename_folder_repair_applies(title, planned, &repair_roots)
                    .await?
            {
                folder_repairs.push(planned.clone());
            }
            items.append(&mut title_items);
            title_folders.extend(title_folder);
        }

        let mut plan = build_rename_plan_from_items(
            facet,
            title_id,
            settings.template,
            settings.collision_policy,
            settings.missing_metadata_policy,
            items,
        )
        .map_err(rename_plan_unconfirmable)?;
        plan.title_folders = title_folders;
        plan.folder_repairs = folder_repairs;
        plan.layout_checks = layout_checks;
        // First title wins for a repeated id, as a linear search would.
        let mut titles_by_id = HashMap::with_capacity(titles.len());
        for title in titles {
            titles_by_id.entry(title.id.as_str()).or_insert(title);
        }
        let mut roots_by_library = HashMap::<(String, MediaFacet), Vec<_>>::new();
        for planned in &plan.title_folders {
            let Some(title) = titles_by_id.get(planned.title_id.as_str()).copied() else {
                continue;
            };
            let roots_key = (title.library_id.clone(), title.facet.clone());
            if !roots_by_library.contains_key(&roots_key) {
                let roots = self
                    .root_folders_for_library(&title.library_id, &title.facet)
                    .await?;
                roots_by_library.insert(roots_key.clone(), roots);
            }
            let roots = &roots_by_library[&roots_key];
            let proposed = stored_path_to_path_buf(&planned.folder_path);
            let root = roots
                .iter()
                .map(|root| stored_path_to_path_buf(&root.path))
                .filter(|root| proposed != *root && proposed.starts_with(root))
                .max_by_key(|root| root.components().count())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::LibraryReason::PathOutsideLibraryRoot,
                        "planned title folder is outside its library roots",
                    )
                })?;
            let after = proposed.strip_prefix(&root).map_err(|error| {
                AppError::validation_refused(
                    crate::LibraryReason::RenamePathOutsideRoot,
                    error.to_string(),
                )
            })?;
            let before = title
                .folder_path
                .as_deref()
                .map(stored_path_to_path_buf)
                .and_then(|path| path.strip_prefix(&root).ok().map(Path::to_path_buf));
            let language = title
                .metadata_language
                .as_deref()
                .filter(|language| !language.trim().is_empty())
                .or_else(|| effective_languages.get(&title.id).map(String::as_str))
                .unwrap_or("eng")
                .to_string();
            plan.naming_context.push(RenameNamingContext {
                title_id: title.id.clone(),
                language,
                organizing_folder_changed: before.as_deref().and_then(Path::parent)
                    != after.parent(),
                current_relative_path: before.map(path_to_stored_string),
                proposed_relative_path: path_to_stored_string(after),
            });
        }
        plan.fingerprint = rename_plan_context_fingerprint(
            &plan.fingerprint,
            &plan.naming_context,
            &plan.title_folders,
        )
        .map_err(rename_plan_unconfirmable)?;
        Ok(plan)
    }

    /// Whether a title's record should be replaced by its planned folder even
    /// though none of its files move: the record is not a title folder, the
    /// planned folder is, and every one of the title's media files, of any
    /// role, and every collection path already sits strictly inside the
    /// planned folder.
    async fn rename_folder_repair_applies(
        &self,
        title: &Title,
        planned: &RenamePlanTitleFolder,
        all_roots: &ProtectedRoots,
    ) -> AppResult<bool> {
        let Some(recorded) = title
            .folder_path
            .as_deref()
            .map(str::trim)
            .filter(|recorded| !recorded.is_empty())
        else {
            return Ok(false);
        };
        // The common case, a record that already is the planned folder, needs
        // no lookups.
        if crate::stored_paths::folder_paths_match(recorded, &planned.folder_path) {
            return Ok(false);
        }
        if self
            .rename_title_folder_root_violation(title, recorded, all_roots)
            .await?
            .is_none()
        {
            return Ok(false);
        }
        if self
            .rename_title_folder_root_violation(title, &planned.folder_path, all_roots)
            .await?
            .is_some()
        {
            return Ok(false);
        }
        // Once the record names the planned folder, a scan detaches every media
        // row and collection whose path is outside it, whatever its role. The
        // repair may only happen when that detaches nothing.
        let inside = |path: &str| {
            crate::title_folder_rules::path_is_strictly_within(path, &planned.folder_path)
        };
        let files = self
            .services
            .library
            .media_files
            .list_media_file_summaries_for_title(&title.id)
            .await?;
        if !files.iter().any(|file| file.role.is_primary())
            || !files.iter().all(|file| inside(&file.file_path))
        {
            return Ok(false);
        }
        let collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await?;
        Ok(collections
            .iter()
            .filter_map(|collection| collection.ordered_path.as_deref())
            .filter(|path| !path.trim().is_empty())
            .all(inside))
    }

    /// The name of each added quality profile of each title in a rename
    /// batch, for the `quality_profile` token. One read of the titles'
    /// quality profiles for the whole batch, and none while no library adds
    /// a quality profile.
    pub(crate) async fn rename_quality_profile_names(
        &self,
        titles: &[Title],
    ) -> AppResult<HashMap<String, RenameQualityProfileNames>> {
        if titles.is_empty() || self.added_profile_keys().await?.is_empty() {
            return Ok(HashMap::new());
        }
        let title_ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let slots_by_title = self
            .services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(&title_ids)
            .await?;
        let catalog = self.load_quality_profiles().await?;
        Ok(slots_by_title
            .into_iter()
            .map(|(title_id, slots)| {
                let names = slots
                    .into_iter()
                    .filter_map(|slot| match slot {
                        scryer_domain::EffectiveProfileSlot::Added {
                            profile_slot,
                            quality_profile_id,
                            ..
                        } => crate::settings::runtime::quality_profile_by_id(
                            &catalog,
                            &quality_profile_id,
                        )
                        .ok()
                        .flatten()
                        .map(|profile| (profile_slot, profile.name.clone())),
                        scryer_domain::EffectiveProfileSlot::Main => None,
                    })
                    .collect();
                (title_id, names)
            })
            .collect())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "per-title rename planning takes the batch's shared state explicitly"
    )]
    async fn build_rename_plan_items_for_title(
        &self,
        title: &Title,
        effective_language: &str,
        settings: &RenamePlanSettings,
        planning: &mut RenamePlanningState,
        layout_checks: &mut Vec<RenameLayoutCheck>,
        proposed_layouts: Option<&ProposedEpisodeLayouts>,
        quality_profile_names: Option<RenameQualityProfileNames>,
    ) -> AppResult<(Vec<RenamePlanItem>, Option<RenamePlanTitleFolder>)> {
        let mut title = title.clone();
        if title
            .metadata_language
            .as_deref()
            .is_none_or(|language| language.trim().is_empty())
        {
            title.metadata_language = Some(effective_language.to_string());
        }
        let rendering_error =
            validate_title_folder_rendering(&title, &settings.folder_template).err();
        let use_season_folders = self.resolve_use_season_folders(&title).await?;
        let collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await?;
        let all_media_files = self
            .services
            .library
            .media_files
            .list_media_files_for_title(&title.id)
            .await?;
        // `None` when the names could not be read: a title holding an added
        // quality profile's file keeps every name rather than renaming that
        // file to the main profile's name.
        let quality_profile_names = match quality_profile_names {
            Some(names) => names,
            None if all_media_files
                .iter()
                .all(|file| file.profile_slot.is_main()) =>
            {
                RenameQualityProfileNames::new()
            }
            None => {
                let mut items = rename_items_outside_library_roots(
                    &all_media_files
                        .into_iter()
                        .filter(|file| rename_plans_file(&title.facet, file.role))
                        .collect::<Vec<_>>(),
                );
                for item in &mut items {
                    item.reason_code = RenameReason::QualityProfileNamesUnavailable.into();
                }
                return Ok((items, None));
            }
        };
        // A file kept under a quality profile the title no longer has keeps
        // its name: rendering it would give it the main profile's name.
        let all_media_files = all_media_files
            .into_iter()
            .filter(|file| {
                file.profile_slot.is_main()
                    || quality_profile_names.contains_key(&file.profile_slot)
            })
            .collect::<Vec<_>>();
        let media_files = all_media_files
            .iter()
            .filter(|file| rename_plans_file(&title.facet, file.role))
            .cloned()
            .collect::<Vec<_>>();
        if let Some(error) = rendering_error {
            tracing::warn!(title_id = %title.id, %error, "title skipped by rename template validation");
            let mut items = rename_items_outside_library_roots(&media_files);
            for item in &mut items {
                item.reason_code = RenameReason::InvalidTitleFolderTemplate.into();
            }
            return Ok((items, None));
        }
        // Only the media root varies per title; every template and policy came
        // from `settings`, which was resolved once for the whole plan. It is
        // resolved from where the files actually are rather than from the
        // title's recorded root id, so a rename can never plan a cross-root
        // move (#224).
        let Some(media_root) = self
            .rename_media_root_for_title(&title, &media_files)
            .await?
        else {
            return Ok((rename_items_outside_library_roots(&media_files), None));
        };
        // Every Move/Replace target of this title lands under this one folder
        // (see `episode_parent_path_for_renamed_file` and
        // `title_folder_path_for_renamed_file`), so it is the folder the title
        // owns once the plan is applied.
        let title_folder = RenamePlanTitleFolder {
            title_id: title.id.clone(),
            folder_path: path_to_stored_string(configured_title_folder_path(
                &media_root,
                &title,
                &settings.folder_template,
                title.year,
            )),
        };
        let mut episodes = if crate::facet_definition(&title.facet).has_episodes {
            self.services
                .catalog
                .shows
                .list_episodes_for_title(&title.id)
                .await?
        } else {
            Vec::new()
        };
        // A numbering switch plans against the layout it would write.
        if let Some(proposed) = proposed_layouts {
            for episode in &mut episodes {
                episode.layout = proposed.get(&episode.id).cloned().flatten();
            }
        }

        // The episodes of each file, for a move that waits on another file and
        // has to be skipped once the plan settles. Any series plan can chain
        // moves: a numbering switch in either direction, or names that swap.
        let community = title.options.effective_library_numbering()
            == scryer_domain::LibraryNumbering::Community;
        let chain_episode_ids = episode_ids_by_media_file(&media_files);
        if community && !title.options.library_layout_applied {
            layout_checks.push(RenameLayoutCheck::from_episodes(
                &title.id,
                &episodes,
                &media_files,
            ));
        }

        // Item building stats every source file and probes every destination,
        // so it runs on the blocking pool instead of stalling a runtime worker
        // for the whole title.
        let items = {
            let title = title.clone();
            let settings = settings.clone();
            let mut owned_planning = std::mem::take(planning);
            let (built, returned_planning) = tokio::task::spawn_blocking(move || {
                let items = match crate::facet_definition(&title.facet).title_files {
                    crate::TitleFiles::OnePrimary => {
                        let mut options = MovieRenamePlanOptions {
                            media_root: &media_root,
                            folder_template: &settings.folder_template,
                            template: &settings.template,
                            missing_metadata_policy: &settings.missing_metadata_policy,
                            quality_profile_names: &quality_profile_names,
                            planning: &mut owned_planning,
                        };
                        build_movie_rename_plan_items(
                            &title,
                            collections,
                            all_media_files,
                            &mut options,
                        )
                    }
                    crate::TitleFiles::OnePerEpisode => {
                        build_series_rename_plan_items_from_media_files(
                            &title,
                            use_season_folders,
                            collections,
                            episodes,
                            media_files,
                            &media_root,
                            &settings.folder_template,
                            &settings.season_folder_template,
                            &settings.specials_folder_template,
                            &settings.template,
                            &settings.missing_metadata_policy,
                            &quality_profile_names,
                            &mut owned_planning,
                        )
                    }
                };
                (items, owned_planning)
            })
            .await
            .map_err(|error| {
                AppError::Repository(format!("rename plan build task failed to join: {error}"))
            })?;
            *planning = returned_planning;
            built
        };

        let items = self.normalize_existing_rename_collisions(items).await?;
        let mut items = self.refuse_cross_root_rename_items(&title, items).await?;
        settle_chained_moves(&mut items, &chain_episode_ids);
        let items = self.plan_rename_companions(items, planning).await?;
        Ok((items, Some(title_folder)))
    }

    /// The root a rename must plan inside: the configured root of the title's
    /// library that contains the folder the title's files actually live in.
    ///
    /// Renaming is a naming operation; moving a title between roots belongs to
    /// the location engine, which owns collision, hardlink and cleanup
    /// handling. Planning from `title.root_folder_id` alone meant a title whose
    /// id disagreed with its folder — every title a scan discovered outside the
    /// library default root before #224 — got a cross-root move proposed by a
    /// *rename*.
    ///
    /// `Ok(None)` means the title's files are under no configured root at all,
    /// which is a Change Folder / root move for the operator to drive, not
    /// something a rename may quietly correct by moving to the default root.
    async fn rename_media_root_for_title(
        &self,
        title: &Title,
        media_files: &[TitleMediaFile],
    ) -> AppResult<Option<String>> {
        let anchor = title
            .folder_path
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .or_else(|| {
                media_files
                    .iter()
                    .map(|file| file.file_path.clone())
                    .find(|path| !path.trim().is_empty())
            });
        let Some(anchor) = anchor else {
            // Nothing on disk to locate the title by; keep the recorded root.
            return self.title_root_folder_path_override(title).await.map(Some);
        };
        let Some(library) = self
            .services
            .catalog
            .libraries
            .get_by_id(&title.library_id)
            .await?
        else {
            return self.title_root_folder_path_override(title).await.map(Some);
        };
        let Some(root_folder_id) = library_root_id_containing_path(&library, &anchor) else {
            warn!(
                title_id = %title.id,
                anchor = %anchor,
                "rename skipped: the title's files are under no configured root of its library"
            );
            return Ok(None);
        };
        Ok(library
            .roots
            .into_iter()
            .find(|root| root.id == root_folder_id)
            .map(|root| root.path))
    }

    /// Defensive backstop: a Move/Replace whose proposed path leaves the root
    /// its current path is under is a planning bug, never something to execute.
    async fn refuse_cross_root_rename_items(
        &self,
        title: &Title,
        mut items: Vec<RenamePlanItem>,
    ) -> AppResult<Vec<RenamePlanItem>> {
        let Some(library) = self
            .services
            .catalog
            .libraries
            .get_by_id(&title.library_id)
            .await?
        else {
            return Ok(items);
        };

        for item in &mut items {
            if !matches!(
                item.write_action,
                RenameWriteAction::Move | RenameWriteAction::Replace
            ) {
                continue;
            }
            let Some(proposed_path) = item.proposed_path.as_deref() else {
                continue;
            };
            let current_root = library_root_id_containing_path(&library, &item.current_path);
            let proposed_root = library_root_id_containing_path(&library, proposed_path);
            if current_root == proposed_root {
                continue;
            }
            warn!(
                title_id = %title.id,
                current_path = %item.current_path,
                proposed_path = %proposed_path,
                "refusing a rename item that would move a file across library roots"
            );
            item.write_action = RenameWriteAction::Skip;
            item.reason_code = RenameReason::CrossRootRefused.into();
        }

        Ok(items)
    }

    /// Plan the sidecars that belong to each renamed media file.
    ///
    /// External subtitles are not catalog rows at all — they are discovered by
    /// listing the video's parent directory — so a rename that changes the
    /// directory or the stem stranded them, and `.nfo` sidecars with them
    /// (#224). Only stem-matched sidecars and the canonical folder `.nfo`s
    /// follow; extras and anything else stay put, because moving those is a
    /// folder move rather than a rename.
    async fn plan_rename_companions(
        &self,
        mut items: Vec<RenamePlanItem>,
        planning: &mut RenamePlanningState,
    ) -> AppResult<Vec<RenamePlanItem>> {
        let mut directory_cache: HashMap<PathBuf, RenameCompanionListing> = HashMap::new();
        let mut planned_sources: HashSet<String> = HashSet::new();
        let mut companions = Vec::new();

        for item in &items {
            if item.companion_of.is_some() || !matches!(item.write_action, RenameWriteAction::Move)
            {
                continue;
            }
            let Some(proposed_path) = item.proposed_path.as_deref() else {
                continue;
            };
            let source = stored_path_to_path_buf(&item.current_path);
            let target = stored_path_to_path_buf(proposed_path);
            let (Some(source_dir), Some(target_dir)) = (source.parent(), target.parent()) else {
                continue;
            };
            let (Some(source_stem), Some(target_stem)) =
                (path_file_stem(&source), path_file_stem(&target))
            else {
                continue;
            };
            let source_name = source
                .file_name()
                .and_then(|name| name.to_str())
                .unwrap_or_default()
                .to_string();
            let directory_changed = source_dir != target_dir;
            if !directory_changed && source_stem == target_stem {
                continue;
            }

            // (current path, proposed path, proposed name) of each companion.
            let mut moves = Vec::<(PathBuf, PathBuf, String)>::new();
            let listing = rename_companion_listing(&mut directory_cache, source_dir).await;
            let links_accepted = listing.links.contains(&source_name);
            let only_video = listing.standalone_videos() == 1;
            let subs_folders = listing
                .folders
                .iter()
                .filter(|name| crate::subtitles::external::is_subtitle_folder_name(name))
                .cloned()
                .collect::<Vec<_>>();
            for name in listing.companion_names(links_accepted) {
                if *name == source_name {
                    continue;
                }
                if let Some(new_name) = rename_companion_target_name(
                    name,
                    &source_stem,
                    &target_stem,
                    directory_changed,
                ) {
                    moves.push((source_dir.join(name), target_dir.join(&new_name), new_name));
                }
            }

            // Subtitles in the `Subs` folder beside the file: those named
            // after it, those named by language alone when the file is the
            // only one in its folder and the folder changes, and those in the
            // folder named after it.
            for subs_name in subs_folders {
                let subs_dir = source_dir.join(&subs_name);
                let target_subs = target_dir.join(&subs_name);
                let subs = rename_companion_listing(&mut directory_cache, &subs_dir).await;
                let own_folder = subs
                    .folders
                    .iter()
                    .find(|name| name.eq_ignore_ascii_case(&source_stem))
                    .cloned();
                for name in subs.companion_names(links_accepted) {
                    if let Some(new_name) =
                        rename_companion_target_name(name, &source_stem, &target_stem, false)
                    {
                        moves.push((subs_dir.join(name), target_subs.join(&new_name), new_name));
                    } else if directory_changed
                        && only_video
                        && crate::subtitles::external::is_language_named_subtitle(Path::new(name))
                    {
                        moves.push((subs_dir.join(name), target_subs.join(name), name.clone()));
                    }
                }
                if let Some(own_folder) = own_folder {
                    let stem_dir = subs_dir.join(&own_folder);
                    let target_stem_dir = target_subs.join(&target_stem);
                    let stem_listing =
                        rename_companion_listing(&mut directory_cache, &stem_dir).await;
                    for name in stem_listing.companion_names(links_accepted) {
                        if crate::subtitles::external::path_has_subtitle_extension(Path::new(name))
                        {
                            // One named after the file takes its new name,
                            // as it does beside the file; the others keep
                            // theirs.
                            let new_name = rename_companion_target_name(
                                name,
                                &source_stem,
                                &target_stem,
                                false,
                            )
                            .unwrap_or_else(|| name.clone());
                            moves.push((
                                stem_dir.join(name),
                                target_stem_dir.join(&new_name),
                                new_name,
                            ));
                        }
                    }
                }
            }

            for (current, proposed, new_name) in moves {
                let companion_current = path_to_stored_string(current);
                let companion_proposed = path_to_stored_string(proposed);
                if crate::stored_paths::paths_match(&companion_current, &companion_proposed) {
                    continue;
                }
                // One sidecar belongs to one media file: a folder `.nfo` beside
                // several files follows the first one and is not planned twice.
                if !planned_sources.insert(companion_current.clone()) {
                    continue;
                }
                let write_action =
                    if planning.claim_target(rename_planning_path_key(&companion_proposed)) {
                        RenameWriteAction::Move
                    } else {
                        RenameWriteAction::Skip
                    };
                let collision = matches!(write_action, RenameWriteAction::Skip);
                let reason = if collision {
                    RenameReason::CollisionWithinPlan
                } else {
                    RenameReason::CompanionMove
                };
                let mut companion = rename_plan_item(
                    RenamePlanItemIds {
                        collection_id: None,
                        media_file_id: None,
                        series_movie_link_ids: Vec::new(),
                    },
                    companion_current,
                    Some(companion_proposed),
                    Some(new_name),
                    collision,
                    reason,
                    write_action,
                    None,
                    None,
                );
                companion.companion_of = Some(item.current_path.clone());
                companions.push(companion);
            }
        }

        items.append(&mut companions);
        Ok(items)
    }

    async fn refresh_rename_title_metadata_if_stale(
        &self,
        title: &Title,
        effective_language: &str,
    ) -> Title {
        if !rename_title_metadata_is_stale(title, effective_language) {
            return title.clone();
        }
        let metadata_language = title
            .metadata_language
            .as_deref()
            .and_then(crate::normalize_metadata_language_code);

        match self
            .hydrate_title_single_apq_with_language(
                HydrationTarget {
                    title: title.clone(),
                    requested_tvdb_id: None,
                    requested_movie_ref: None,
                    sync_wanted_after_completion: false,
                    source: HydrationSource::Interactive,
                },
                effective_language,
            )
            .await
        {
            Ok(refreshed) => refreshed,
            Err(error) => {
                warn!(
                    title_id = %title.id,
                    title_name = %title.name,
                    effective_language,
                    persisted_metadata_language = ?metadata_language,
                    error = %error,
                    "rename metadata refresh failed; using persisted title metadata"
                );
                title.clone()
            }
        }
    }

    /// Folder relocation cannot strand an Additional while the ordinary
    /// renamer applies media items independently. Filename-only renames remain
    /// safe because all movie variants keep their established folder.
    ///
    /// Preview already marks such a title's moving items blocked, so this only
    /// refuses a plan that predates an Additional appearing outside the folder.
    async fn preflight_additional_movie_folder_moves(&self, plan: &RenamePlan) -> AppResult<()> {
        if crate::facet_definition(&plan.facet).title_files != crate::TitleFiles::OnePrimary {
            return Ok(());
        }
        let moving_paths = rename_items_moving_to_another_folder(&plan.items);
        for planned in &plan.title_folders {
            if self
                .additional_movie_folder_move_blocked_by(planned, &moving_paths)
                .await?
            {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::RenameAdditionalFolderMoveBlocked,
                    "This folder rename would leave an additional movie file outside the title folder. Keep the folder name or move the title with its additional files before renaming.",
                ));
            }
        }
        Ok(())
    }

    /// Whether applying `items` would move a movie's Primary to another folder
    /// while one of its Additionals stays outside the planned title folder.
    async fn additional_movie_folder_move_blocked(
        &self,
        planned: &RenamePlanTitleFolder,
        items: &[RenamePlanItem],
    ) -> AppResult<bool> {
        self.additional_movie_folder_move_blocked_by(
            planned,
            &rename_items_moving_to_another_folder(items),
        )
        .await
    }

    /// [`Self::additional_movie_folder_move_blocked`] given the current paths
    /// of the items that move a file into another folder.
    async fn additional_movie_folder_move_blocked_by(
        &self,
        planned: &RenamePlanTitleFolder,
        moving_paths: &HashSet<&str>,
    ) -> AppResult<bool> {
        let files = self
            .services
            .library
            .media_files
            .list_media_files_for_title(&planned.title_id)
            .await?;
        let moves_primary = files
            .iter()
            .filter(|file| file.role.is_primary())
            .any(|file| moving_paths.contains(file.file_path.as_str()));
        // An added quality profile's Primary that does not move, such as one
        // kept under a key the title no longer has, stays behind like an
        // Additional.
        let stays = |file: &TitleMediaFile| {
            !file.role.is_primary()
                || (!file.profile_slot.is_main() && !moving_paths.contains(file.file_path.as_str()))
        };
        Ok(moves_primary
            && files.iter().any(|file| {
                stays(file)
                    && !crate::title_folder_rules::path_is_strictly_within(
                        &file.file_path,
                        &planned.folder_path,
                    )
            }))
    }

    async fn normalize_existing_rename_collisions(
        &self,
        items: Vec<RenamePlanItem>,
    ) -> AppResult<Vec<RenamePlanItem>> {
        // One lookup per store for the whole title instead of two point queries
        // per item; the destination probes were already memoized while building.
        let lookup_paths = items
            .iter()
            .filter_map(|item| {
                let proposed_path = item.proposed_path.as_ref()?;
                (!crate::stored_paths::paths_match(proposed_path, &item.current_path))
                    .then(|| proposed_path.clone())
            })
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>();

        let media_file_cache = self
            .services
            .library
            .media_files
            .list_media_files_by_paths(&lookup_paths)
            .await?
            .into_iter()
            .collect::<HashMap<String, TitleMediaFile>>();
        let mut collection_cache = HashMap::<String, Collection>::new();
        for collection in self
            .services
            .catalog
            .shows
            .list_collections_by_ordered_paths(&lookup_paths)
            .await?
        {
            // `ordered_path` has no unique constraint, and the per-path query
            // this replaced resolved duplicates with `ORDER BY id ASC LIMIT 1`.
            // Rows arrive id-ascending, so keep the first and ignore the rest.
            if let Some(ordered_path) = collection.ordered_path.clone() {
                collection_cache.entry(ordered_path).or_insert(collection);
            }
        }

        // A move that waits on its occupant lands where the catalog tracks
        // that occupant today; the occupant moves first, so it is no conflict.
        let occupant_file_ids = items
            .iter()
            .filter_map(|item| item.moves_after.clone())
            .collect::<HashSet<_>>();
        let occupant_file_ids = items
            .iter()
            .filter(|item| occupant_file_ids.contains(&item.current_path))
            .filter_map(|item| Some((item.current_path.clone(), item.media_file_id.clone()?)))
            .collect::<HashMap<_, _>>();

        let mut out = Vec::with_capacity(items.len());

        for mut item in items {
            let Some(proposed_path) = item.proposed_path.clone() else {
                out.push(item);
                continue;
            };

            if crate::stored_paths::paths_match(&proposed_path, &item.current_path) {
                out.push(item);
                continue;
            }

            let tracked_media_file = media_file_cache.get(&proposed_path);
            let tracked_collection = collection_cache.get(&proposed_path);

            let tracked_media_conflict = tracked_media_file.as_ref().is_some_and(|media_file| {
                item.media_file_id.as_deref() != Some(media_file.id.as_str())
                    && item
                        .moves_after
                        .as_ref()
                        .and_then(|occupant| occupant_file_ids.get(occupant))
                        != Some(&media_file.id)
            });
            let tracked_collection_conflict =
                tracked_collection.as_ref().is_some_and(|collection| {
                    item.collection_id.as_deref() != Some(collection.id.as_str())
                });

            // A destination the catalog already owns is a conflict the plan can
            // report on its own. One the catalog has never seen is only visible
            // on disk, and apply refuses those in `validate_targets` rather than
            // making every previewed file pay for a stat.
            if tracked_media_conflict || tracked_collection_conflict {
                item.collision = true;
                item.reason_code = RenameReason::CollisionExistingTracked.into();
                item.write_action = RenameWriteAction::Error;
            }

            out.push(item);
        }

        Ok(out)
    }

    async fn read_folder_template(&self, facet_settings: RenameFacetSettings) -> AppResult<String> {
        let default_template = crate::facet_definition_by_id(facet_settings.scope_id)
            .map_or(DEFAULT_FOLDER_TEMPLATE_MOVIE, |definition| {
                definition.settings.default_folder_template
            });
        Ok(normalize_title_folder_template_or_default(
            self.read_setting_string_value(FOLDER_TEMPLATE_KEY, Some(facet_settings.scope_id))
                .await?,
            default_template,
            facet_settings.scope_id,
        ))
    }

    async fn read_collision_policy(
        &self,
        facet_settings: RenameFacetSettings,
    ) -> AppResult<RenameCollisionPolicy> {
        self.read_rename_policy(
            facet_settings,
            RENAME_COLLISION_POLICY_KEY,
            RENAME_COLLISION_POLICY_GLOBAL_KEY,
            facet_settings.collision_policy_key,
            parse_collision_policy,
            DEFAULT_COLLISION_POLICY,
        )
        .await
    }

    async fn read_missing_metadata_policy(
        &self,
        facet_settings: RenameFacetSettings,
    ) -> AppResult<RenameMissingMetadataPolicy> {
        self.read_rename_policy(
            facet_settings,
            RENAME_MISSING_METADATA_POLICY_KEY,
            RENAME_MISSING_METADATA_POLICY_GLOBAL_KEY,
            facet_settings.missing_metadata_policy_key,
            parse_missing_metadata_policy,
            DEFAULT_MISSING_METADATA_POLICY,
        )
        .await
    }

    async fn read_rename_policy<T>(
        &self,
        facet_settings: RenameFacetSettings,
        scoped_key: &str,
        global_key: &str,
        handler_key: &str,
        parse: impl Fn(&str) -> Option<T>,
        default: T,
    ) -> AppResult<T> {
        let scoped = self
            .read_setting_string_value(scoped_key, Some(facet_settings.scope_id))
            .await?;
        if let Some(value) = scoped
            && let Some(parsed) = parse(&value)
        {
            return Ok(parsed);
        }

        let global = self.read_setting_string_value(global_key, None).await?;
        if let Some(value) = global
            && let Some(parsed) = parse(&value)
        {
            return Ok(parsed);
        }

        let handler_value = self.read_setting_string_value(handler_key, None).await?;
        if let Some(value) = handler_value
            && let Some(parsed) = parse(&value)
        {
            return Ok(parsed);
        }

        Ok(default)
    }
}

/// Whether applying a rename first refreshes the title's metadata in the
/// language the rename renders: true when the stored metadata is in another
/// language, or in none.
fn rename_title_metadata_is_stale(title: &Title, effective_language: &str) -> bool {
    title
        .metadata_language
        .as_deref()
        .and_then(crate::normalize_metadata_language_code)
        .as_deref()
        != Some(effective_language)
}

/// Current paths of the plan items that move or replace a file into a
/// different folder than the one it is in.
fn rename_items_moving_to_another_folder(items: &[RenamePlanItem]) -> HashSet<&str> {
    items
        .iter()
        .filter(|item| {
            matches!(
                item.write_action,
                RenameWriteAction::Move | RenameWriteAction::Replace
            ) && item.proposed_path.as_deref().is_some_and(|target| {
                stored_path_to_path_buf(target).parent()
                    != stored_path_to_path_buf(&item.current_path).parent()
            })
        })
        .map(|item| item.current_path.as_str())
        .collect()
}

fn parse_collision_policy(raw: &str) -> Option<RenameCollisionPolicy> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "skip" => Some(RenameCollisionPolicy::Skip),
        "error" => Some(RenameCollisionPolicy::Error),
        "replace_if_better" => Some(RenameCollisionPolicy::ReplaceIfBetter),
        _ => None,
    }
}

fn parse_missing_metadata_policy(raw: &str) -> Option<RenameMissingMetadataPolicy> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "skip" => Some(RenameMissingMetadataPolicy::Skip),
        "fallback_title" => Some(RenameMissingMetadataPolicy::FallbackTitle),
        _ => None,
    }
}

fn build_movie_rename_plan_items(
    title: &Title,
    mut collections: Vec<Collection>,
    media_files: Vec<TitleMediaFile>,
    options: &mut MovieRenamePlanOptions<'_>,
) -> Vec<RenamePlanItem> {
    let media_files_by_path = media_files.into_iter().fold(
        HashMap::<String, TitleMediaFile>::new(),
        |mut acc, media_file| {
            acc.entry(media_file.file_path.clone())
                .or_insert(media_file);
            acc
        },
    );
    // Main files claim their names first, so a file kept for an added quality
    // profile never takes a main file's name when the template does not tell
    // the two apart.
    collections.sort_by_cached_key(|collection| {
        let profile_slot = collection
            .ordered_path
            .as_deref()
            .and_then(|path| media_files_by_path.get(path))
            .map(|media_file| media_file.profile_slot.clone())
            .unwrap_or_default();
        (profile_slot, collection.id.clone())
    });

    collections
        .into_iter()
        .filter_map(|collection| {
            let matched_media_file = collection
                .ordered_path
                .as_deref()
                .and_then(|path| media_files_by_path.get(path));
            // A scan may give each movie variant its own collection. Keep the
            // role lookup even though only Primary contributes rename actions.
            if matched_media_file.is_some_and(|file| !file.role.is_primary()) {
                return None;
            }
            let mut item =
                build_movie_rename_plan_item(title, &collection, matched_media_file, options);
            if item.media_file_id.is_none() {
                item.media_file_id = matched_media_file.map(|media_file| media_file.id.clone());
            }
            Some(item)
        })
        .collect()
}

struct MovieRenamePlanOptions<'a> {
    media_root: &'a str,
    folder_template: &'a str,
    template: &'a str,
    missing_metadata_policy: &'a RenameMissingMetadataPolicy,
    quality_profile_names: &'a RenameQualityProfileNames,
    planning: &'a mut RenamePlanningState,
}

const RENAME_LITERAL_PIPE_SENTINEL: char = '\u{E000}';
const RENAME_LITERAL_COLON_SENTINEL: char = '\u{E001}';

enum RenameTemplateOptionalGroupParseError {
    UnmatchedOpen,
    InvalidGuard,
    NestedOptionalGroup,
    UnsupportedFallback,
}

struct RenameTemplateOptionalGroup {
    guard: String,
    body: String,
    end_index: usize,
}

fn parse_rename_template_optional_group(
    chars: &[char],
    start_index: usize,
) -> Result<RenameTemplateOptionalGroup, RenameTemplateOptionalGroupParseError> {
    let mut cursor = start_index + 2;
    let guard_start = cursor;
    while cursor < chars.len() && chars[cursor] != ':' {
        if matches!(chars[cursor], '{' | '}') {
            return Err(RenameTemplateOptionalGroupParseError::InvalidGuard);
        }
        cursor += 1;
    }
    if cursor == chars.len() {
        return Err(RenameTemplateOptionalGroupParseError::UnmatchedOpen);
    }

    let guard_spec: String = chars[guard_start..cursor].iter().collect();
    let Some(parsed_guard) = parse_rename_template_token_spec(guard_spec.trim()) else {
        return Err(RenameTemplateOptionalGroupParseError::InvalidGuard);
    };
    if parsed_guard.pad_width.is_some() || !parsed_guard.filters.is_empty() {
        return Err(RenameTemplateOptionalGroupParseError::InvalidGuard);
    }

    let body_start = cursor + 1;
    cursor = body_start;
    let mut escaped_literal_open_count = 0usize;
    while cursor < chars.len() {
        match chars[cursor] {
            '{' if chars.get(cursor + 1).is_some_and(|next| *next == '{') => {
                escaped_literal_open_count += 1;
                cursor += 2;
            }
            '{' if chars.get(cursor + 1).is_some_and(|next| *next == '?') => {
                return Err(RenameTemplateOptionalGroupParseError::NestedOptionalGroup);
            }
            '{' => {
                let Some(end) = chars[cursor + 1..].iter().position(|value| *value == '}') else {
                    return Err(RenameTemplateOptionalGroupParseError::UnmatchedOpen);
                };
                let end_index = cursor + 1 + end;
                if chars[cursor + 1..end_index].contains(&'{') {
                    return Err(RenameTemplateOptionalGroupParseError::UnmatchedOpen);
                }
                cursor = end_index + 1;
            }
            '}' if escaped_literal_open_count > 0 => {
                if chars.get(cursor + 1).is_some_and(|next| *next == '}') {
                    cursor += 2;
                } else {
                    cursor += 1;
                }
                escaped_literal_open_count -= 1;
            }
            '|' if escaped_literal_open_count == 0
                && (chars[cursor + 1..].starts_with(&['e', 'l', 's', 'e', ':'])
                    || chars.get(cursor + 1).is_some_and(|next| *next == '?')) =>
            {
                return Err(RenameTemplateOptionalGroupParseError::UnsupportedFallback);
            }
            '}' => {
                let body: String = chars[body_start..cursor].iter().collect();
                return Ok(RenameTemplateOptionalGroup {
                    guard: parsed_guard.name,
                    body,
                    end_index: cursor,
                });
            }
            _ => cursor += 1,
        }
    }

    Err(RenameTemplateOptionalGroupParseError::UnmatchedOpen)
}

fn render_rename_template_tokens(template: &str, tokens: &BTreeMap<String, String>) -> String {
    render_rename_template_tokens_with_folder_path(template, tokens, false)
}

fn render_rename_template_tokens_with_folder_path(
    template: &str,
    tokens: &BTreeMap<String, String>,
    folder_path: bool,
) -> String {
    let mut out = String::new();
    let chars: Vec<char> = template.chars().collect();
    let mut cursor = 0usize;
    let mut escaped_literal_open_count = 0usize;

    while cursor < chars.len() {
        let ch = chars[cursor];
        if ch == '{' {
            if chars.get(cursor + 1).is_some_and(|next| *next == '{') {
                out.push('{');
                escaped_literal_open_count += 1;
                cursor += 2;
                continue;
            }

            if chars.get(cursor + 1).is_some_and(|next| *next == '?')
                && let Ok(group) = parse_rename_template_optional_group(&chars, cursor)
            {
                if tokens
                    .get(&group.guard)
                    .is_some_and(|value| !value.trim().is_empty())
                {
                    out.push_str(&render_rename_template_tokens_with_folder_path(
                        &group.body,
                        tokens,
                        folder_path,
                    ));
                }
                cursor = group.end_index + 1;
                continue;
            }

            if let Some(end) = chars[cursor + 1..].iter().position(|c| *c == '}') {
                let end_index = cursor + 1 + end;
                let token_spec: String = chars[cursor + 1..end_index].iter().collect();
                let resolved = resolve_template_token(tokens, token_spec.trim());
                if folder_path {
                    if resolved == "_" {
                        out.push('_');
                    } else {
                        out.push_str(&sanitize_filesystem_component(&resolved));
                    }
                } else {
                    out.push_str(&resolved);
                }
                cursor = end_index + 1;
                continue;
            }
        } else if ch == '}' {
            if chars.get(cursor + 1).is_some_and(|next| *next == '}') {
                out.push('}');
                escaped_literal_open_count = escaped_literal_open_count.saturating_sub(1);
                cursor += 2;
                continue;
            }
            if escaped_literal_open_count > 0 {
                out.push('}');
                escaped_literal_open_count -= 1;
                cursor += 1;
                continue;
            }
        }

        push_rename_literal_text_char(&mut out, ch, escaped_literal_open_count);
        cursor += 1;
    }

    out
}

pub fn render_rename_template(template: &str, tokens: &BTreeMap<String, String>) -> String {
    finalize_generated_filename_component(&restore_rename_literal_sentinels(
        &render_rename_template_tokens(template, tokens),
    ))
}

fn push_rename_literal_text_char(out: &mut String, ch: char, escaped_literal_open_count: usize) {
    if escaped_literal_open_count == 0 {
        out.push(ch);
        return;
    }

    match ch {
        '|' => out.push(RENAME_LITERAL_PIPE_SENTINEL),
        ':' => out.push(RENAME_LITERAL_COLON_SENTINEL),
        _ => out.push(ch),
    }
}

fn restore_rename_literal_sentinels(value: &str) -> String {
    value
        .chars()
        .map(|ch| match ch {
            RENAME_LITERAL_PIPE_SENTINEL => '|',
            RENAME_LITERAL_COLON_SENTINEL => ':',
            _ => ch,
        })
        .collect()
}

fn finalize_generated_filename_component(value: &str) -> String {
    truncate_generated_filename_component(&sanitize_filesystem_component(value))
}

pub fn render_title_folder_template(template: &str, tokens: &BTreeMap<String, String>) -> String {
    render_title_folder_template_components(template, tokens)
        .split('/')
        .map(|component| if component.is_empty() { "_" } else { component })
        .collect::<Vec<_>>()
        .join("/")
}

fn render_title_folder_template_components(
    template: &str,
    tokens: &BTreeMap<String, String>,
) -> String {
    let raw = restore_rename_literal_sentinels(&render_rename_template_tokens_with_folder_path(
        template, tokens, true,
    ));
    let cleaned = strip_empty_folder_template_groups(&raw);
    cleaned
        .trim()
        .split('/')
        .map(|component| {
            let component = component.trim();
            let sanitized = if component == "_" {
                "_".to_string()
            } else {
                sanitize_filesystem_component(component)
            };
            let sanitized = truncate_generated_folder_component(&sanitized);
            if matches!(sanitized.as_str(), "." | "..") {
                "_".to_string()
            } else {
                sanitized
            }
        })
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn validate_title_folder_rendering(title: &Title, template: &str) -> AppResult<()> {
    validate_title_folder_template(template)?;
    // Validation establishes structural separators before token substitution;
    // separators in metadata are sanitized and cannot change this depth.
    let rendered = render_title_folder_template_components(
        template,
        &build_title_folder_tokens(title, title.year),
    );
    let components = rendered.split('/').collect::<Vec<_>>();
    if components.len() != template.split('/').count()
        || components
            .iter()
            .any(|component| component.trim().is_empty())
    {
        return Err(AppError::validation_refused(
            crate::LibraryReason::PathComponentInvalid,
            "title folder template renders an empty path component; supply the missing metadata or choose another template",
        ));
    }
    Ok(())
}

pub(crate) fn validate_title_folder_template(template: &str) -> AppResult<()> {
    let trimmed = template.trim();
    if trimmed.starts_with('/')
        || trimmed.ends_with('/')
        || trimmed
            .split('/')
            .any(|component| matches!(component.trim(), "." | ".."))
    {
        return Err(AppError::validation_refused(
            crate::LibraryReason::PathComponentInvalid,
            "folder template must contain only relative, non-empty path components".to_string(),
        ));
    }

    validate_folder_component_template(
        trimmed,
        "folder",
        is_supported_title_folder_token,
        None,
        true,
        is_illegal_title_folder_template_literal,
        true,
    )?;

    // Organizing folders may group titles by letter or year, but the last
    // folder must name one title so siblings never share it.
    let leaf = trimmed.rsplit('/').next().unwrap_or_default().trim();
    let mut state = RenameTemplateValidationState::default();
    validate_rename_template_fragment(
        leaf,
        "folder",
        &is_supported_title_folder_token,
        Some(is_illegal_title_folder_template_literal),
        None,
        &mut state,
    )?;
    if !state.saw_identity_token {
        return Err(AppError::validation_refused(
            crate::LibraryReason::TemplateIdentityTokenRequired,
            "folder template's last folder must include a title or external ID token".to_string(),
        ));
    }
    Ok(())
}

pub(crate) fn validate_season_folder_template(template: &str) -> AppResult<()> {
    validate_folder_component_template(
        template,
        "season folder",
        is_supported_season_folder_token,
        Some("season"),
        false,
        is_illegal_folder_template_literal,
        false,
    )
}

pub(crate) fn validate_specials_folder_template(template: &str) -> AppResult<()> {
    validate_folder_component_template(
        template,
        "specials folder",
        is_supported_season_folder_token,
        None,
        false,
        is_illegal_folder_template_literal,
        false,
    )
}

pub(crate) fn episode_folder_discovery_pattern(template: &str) -> AppResult<regex::Regex> {
    fn fragment(template: &str) -> AppResult<(String, bool)> {
        let chars: Vec<char> = template.chars().collect();
        let mut cursor = 0;
        let mut pattern = String::new();
        let mut has_boundary_evidence = false;
        let mut literal_braces = 0usize;
        while cursor < chars.len() {
            let ch = chars[cursor];
            if ch == '{' && chars.get(cursor + 1) == Some(&'{') {
                pattern.push_str(r"\{");
                literal_braces += 1;
                cursor += 2;
            } else if ch == '{' && chars.get(cursor + 1) == Some(&'?') {
                let group = parse_rename_template_optional_group(&chars, cursor).map_err(|_| {
                    AppError::validation_refused(
                        crate::LibraryReason::EpisodeFolderOptionalGroupInvalid,
                        "invalid episode folder optional group",
                    )
                })?;
                // Optional text cannot establish a folder boundary when absent.
                pattern.push_str(&format!("(?:{})?", fragment(&group.body)?.0));
                cursor = group.end_index + 1;
            } else if ch == '{' {
                let end = chars[cursor + 1..]
                    .iter()
                    .position(|ch| *ch == '}')
                    .ok_or_else(|| {
                        AppError::validation_refused(
                            crate::LibraryReason::UnclosedEpisodeFolderToken,
                            "unclosed episode folder token",
                        )
                    })?
                    + cursor
                    + 1;
                let token: String = chars[cursor + 1..end].iter().collect();
                let name = token.split([':', '|']).next().unwrap_or_default().trim();
                has_boundary_evidence |= name == "season";
                pattern.push_str(if name == "season" {
                    r"[0-9]+"
                } else {
                    r"[^/\\]*"
                });
                cursor = end + 1;
            } else if ch == '}' && literal_braces > 0 {
                pattern.push_str(r"\}");
                literal_braces -= 1;
                cursor += if chars.get(cursor + 1) == Some(&'}') {
                    2
                } else {
                    1
                };
            } else {
                pattern.push_str(&regex::escape(&ch.to_string()));
                has_boundary_evidence |= ch.is_alphanumeric();
                cursor += 1;
            }
        }
        Ok((pattern, has_boundary_evidence))
    }
    let (pattern, has_boundary_evidence) = fragment(template)?;
    // Metadata-only names remain valid for rendering and owned titles, but
    // cannot identify an unowned episode folder. Match nothing in that case.
    let pattern = if has_boundary_evidence {
        format!("(?i)^{pattern}$")
    } else {
        r"\b\B".to_owned()
    };
    regex::Regex::new(&pattern).map_err(|error| {
        AppError::validation_refused(
            crate::LibraryReason::EpisodeFolderPatternInvalid,
            format!("invalid episode folder pattern: {error}"),
        )
    })
}

fn is_illegal_folder_template_literal(ch: char) -> bool {
    matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch.is_control()
}

fn is_illegal_title_folder_template_literal(ch: char) -> bool {
    matches!(ch, '<' | '>' | ':' | '"' | '\\' | '|' | '?' | '*') || ch.is_control()
}

#[derive(Default)]
struct RenameTemplateValidationState {
    saw_token: bool,
    saw_required_token: bool,
    /// An unconditional title or external-ID token, outside any optional group.
    saw_identity_token: bool,
    optional_depth: usize,
}

fn is_title_identity_token(token: &str) -> bool {
    matches!(
        token,
        "title" | "title_with_year" | "title_without_year" | "title_with_article"
    ) || TITLE_EXTERNAL_ID_TOKENS
        .iter()
        .any(|(token_name, _)| *token_name == token)
}

fn invalid_optional_group_error(
    template_label: &str,
    error: RenameTemplateOptionalGroupParseError,
) -> AppError {
    let message = match error {
        RenameTemplateOptionalGroupParseError::UnmatchedOpen => {
            format!("{template_label} template contains an unmatched '{{'")
        }
        RenameTemplateOptionalGroupParseError::InvalidGuard => {
            format!("{template_label} template contains an invalid optional group")
        }
        RenameTemplateOptionalGroupParseError::NestedOptionalGroup => {
            format!("{template_label} template does not support nested optional groups")
        }
        RenameTemplateOptionalGroupParseError::UnsupportedFallback => {
            format!("{template_label} template does not support optional-group fallback branches")
        }
    };
    AppError::validation_refused(crate::LibraryReason::TemplateOptionalGroupInvalid, message)
}

fn validate_rename_template_fragment<F>(
    template: &str,
    template_label: &str,
    is_supported_token: &F,
    is_illegal_literal: Option<fn(char) -> bool>,
    required_token: Option<&str>,
    state: &mut RenameTemplateValidationState,
) -> AppResult<()>
where
    F: Fn(&str) -> bool,
{
    let chars: Vec<char> = template.chars().collect();
    let mut cursor = 0usize;
    let mut escaped_literal_open_count = 0usize;

    while cursor < chars.len() {
        let ch = chars[cursor];
        if ch == '{' && chars.get(cursor + 1).is_some_and(|next| *next == '{') {
            escaped_literal_open_count += 1;
            cursor += 2;
            continue;
        }
        if ch == '}' {
            if chars.get(cursor + 1).is_some_and(|next| *next == '}') {
                escaped_literal_open_count = escaped_literal_open_count.saturating_sub(1);
                cursor += 2;
                continue;
            }
            if escaped_literal_open_count > 0 {
                escaped_literal_open_count -= 1;
                cursor += 1;
                continue;
            }
            return Err(AppError::validation_refused(
                crate::LibraryReason::TemplateBracesUnbalanced,
                format!("{template_label} template contains an unmatched '}}'"),
            ));
        }
        if ch != '{' {
            if is_illegal_literal.is_some_and(|is_illegal| is_illegal(ch)) {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::PathComponentInvalid,
                    format!(
                        "{template_label} template contains an illegal filesystem character: {ch:?}"
                    ),
                ));
            }
            cursor += 1;
            continue;
        }

        if chars.get(cursor + 1).is_some_and(|next| *next == '?') {
            let group = parse_rename_template_optional_group(&chars, cursor)
                .map_err(|error| invalid_optional_group_error(template_label, error))?;
            if !is_supported_token(&group.guard) {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::TemplateTokenUnsupported,
                    format!(
                        "unsupported {template_label} template token: {{{}}}",
                        group.guard
                    ),
                ));
            }
            state.saw_token = true;
            if required_token.is_some_and(|required| group.guard == required) {
                state.saw_required_token = true;
            }
            state.optional_depth += 1;
            let body = validate_rename_template_fragment(
                &group.body,
                template_label,
                is_supported_token,
                is_illegal_literal,
                required_token,
                state,
            );
            state.optional_depth -= 1;
            body?;
            cursor = group.end_index + 1;
            continue;
        }

        let Some(end) = chars[cursor + 1..].iter().position(|value| *value == '}') else {
            return Err(AppError::validation_refused(
                crate::LibraryReason::TemplateBracesUnbalanced,
                format!("{template_label} template contains an unmatched '{{'"),
            ));
        };
        let end_index = cursor + 1 + end;
        let token_spec: String = chars[cursor + 1..end_index].iter().collect();
        if token_spec.contains('{') {
            return Err(AppError::validation_refused(
                crate::LibraryReason::TemplateBracesUnbalanced,
                format!("{template_label} template contains an unmatched '{{'"),
            ));
        }
        let Some(parsed_token) = parse_rename_template_token_spec(token_spec.trim()) else {
            return Err(AppError::validation_refused(
                crate::LibraryReason::TemplateTokenUnsupported,
                format!(
                    "unsupported {template_label} template token: {{{}}}",
                    token_spec.trim()
                ),
            ));
        };
        if !is_supported_token(&parsed_token.name) {
            return Err(AppError::validation_refused(
                crate::LibraryReason::TemplateTokenUnsupported,
                format!(
                    "unsupported {template_label} template token: {{{}}}",
                    token_spec.trim()
                ),
            ));
        }
        state.saw_token = true;
        if state.optional_depth == 0 && is_title_identity_token(&parsed_token.name) {
            state.saw_identity_token = true;
        }
        if required_token.is_some_and(|required| parsed_token.name == required) {
            state.saw_required_token = true;
        }
        cursor = end_index + 1;
    }

    Ok(())
}

fn validate_folder_component_template(
    template: &str,
    template_label: &str,
    is_supported_token: impl Fn(&str) -> bool,
    required_token: Option<&str>,
    require_any_token: bool,
    is_illegal_literal: fn(char) -> bool,
    allow_path: bool,
) -> AppResult<()> {
    let trimmed = template.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation_refused(
            crate::LibraryReason::TemplateRequired,
            format!("{template_label} template is required"),
        ));
    }

    let mut state = RenameTemplateValidationState {
        saw_required_token: required_token.is_none(),
        ..Default::default()
    };
    let components = if allow_path {
        trimmed.split('/').collect::<Vec<_>>()
    } else {
        vec![trimmed]
    };
    for component in components {
        let component = component.trim();
        if component.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::PathComponentInvalid,
                format!(
                    "{template_label} template must contain only relative, non-empty path components"
                ),
            ));
        }
        validate_rename_template_fragment(
            component,
            template_label,
            &is_supported_token,
            Some(is_illegal_literal),
            required_token,
            &mut state,
        )?;
    }

    if require_any_token && !state.saw_token {
        return Err(AppError::validation_refused(
            crate::LibraryReason::TemplateIdentityTokenRequired,
            format!("{template_label} template must include at least one supported token"),
        ));
    }
    if !state.saw_required_token {
        return Err(AppError::validation_refused(
            crate::LibraryReason::TemplateIdentityTokenRequired,
            format!(
                "{template_label} template must include {{{}}}",
                required_token.unwrap_or_default()
            ),
        ));
    }

    Ok(())
}

#[cfg(test)]
pub(crate) fn validate_rename_template(template: &str) -> AppResult<()> {
    validate_rename_template_with_token_checker(template, is_supported_rename_template_token)
}

pub(crate) fn validate_rename_template_for_facet(
    template: &str,
    facet: &MediaFacet,
) -> AppResult<()> {
    validate_rename_template_with_token_checker(template, |token| {
        is_supported_rename_template_token_for_facet(token, facet)
    })
}

/// Whether a rename template names the `quality_profile` token, directly or
/// as an optional group's guard.
pub(crate) fn rename_template_names_quality_profile(template: &str) -> bool {
    let named = std::cell::Cell::new(false);
    let _ = validate_rename_template_with_token_checker(template, |token| {
        if token == QUALITY_PROFILE_RENAME_TOKEN {
            named.set(true);
        }
        true
    });
    named.get()
}

/// Whether the `quality_profile` token, or an optional group it guards,
/// starts directly after a `.`. An added quality profile's file would then be
/// named `<main file's stem>.<profile name>`, which subtitle and companion
/// matching read as the main file's own `.<suffix>` sibling.
pub(crate) fn rename_template_quality_profile_follows_dot(template: &str) -> bool {
    let chars: Vec<char> = template.trim().chars().collect();
    let mut cursor = 0usize;
    while cursor < chars.len() {
        if chars[cursor] != '{' {
            cursor += 1;
            continue;
        }
        if chars.get(cursor + 1) == Some(&'{') {
            cursor += 2;
            continue;
        }
        let name_start = cursor + 1 + usize::from(chars.get(cursor + 1) == Some(&'?'));
        let name: String = chars[name_start.min(chars.len())..]
            .iter()
            .take_while(|ch| ch.is_ascii_alphanumeric() || **ch == '_' || **ch == ' ')
            .collect();
        if name.trim() == QUALITY_PROFILE_RENAME_TOKEN && cursor > 0 && chars[cursor - 1] == '.' {
            return true;
        }
        cursor += 1;
    }
    false
}

fn validate_rename_template_with_token_checker(
    template: &str,
    is_supported_token: impl Fn(&str) -> bool,
) -> AppResult<()> {
    let trimmed = template.trim();
    if trimmed.is_empty() {
        return Err(AppError::validation_refused(
            crate::LibraryReason::TemplateRequired,
            "rename template is required".to_string(),
        ));
    }

    validate_rename_template_fragment(
        trimmed,
        "rename",
        &is_supported_token,
        None,
        None,
        &mut RenameTemplateValidationState::default(),
    )?;

    Ok(())
}

pub(crate) fn normalize_title_folder_template_or_default(
    raw: Option<String>,
    default_template: &str,
    scope: &str,
) -> String {
    let Some(template) = raw
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return default_template.to_string();
    };

    match validate_title_folder_template(&template) {
        Ok(()) => template,
        Err(error) => {
            warn!(
                error = %error,
                scope,
                template = %template,
                "invalid stored folder template; using default"
            );
            default_template.to_string()
        }
    }
}

pub(crate) fn normalize_season_folder_template_or_default(raw: Option<String>) -> String {
    normalize_episode_folder_template_or_default(
        raw,
        DEFAULT_SEASON_FOLDER_TEMPLATE,
        validate_season_folder_template,
        "season",
    )
}

pub(crate) fn normalize_specials_folder_template_or_default(raw: Option<String>) -> String {
    normalize_episode_folder_template_or_default(
        raw,
        DEFAULT_SPECIALS_FOLDER_TEMPLATE,
        validate_specials_folder_template,
        "specials",
    )
}

fn normalize_episode_folder_template_or_default(
    raw: Option<String>,
    default_template: &str,
    validate: impl Fn(&str) -> AppResult<()>,
    template_kind: &str,
) -> String {
    let Some(template) = raw
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return default_template.to_string();
    };

    match validate(&template) {
        Ok(()) => template,
        Err(error) => {
            warn!(
                error = %error,
                template = %template,
                template_kind,
                "invalid stored episode folder template; using default"
            );
            default_template.to_string()
        }
    }
}

fn strip_empty_folder_template_groups(raw: &str) -> String {
    let mut cleaned = raw.to_string();
    loop {
        let updated = cleaned
            .replace("()", " ")
            .replace("[]", " ")
            .replace("{}", " ");
        if updated == cleaned {
            return updated;
        }
        cleaned = updated;
    }
}

pub(crate) fn build_title_folder_tokens(
    title: &Title,
    _parsed_year: Option<i32>,
) -> BTreeMap<String, String> {
    let (title_token, title_year_hint) = split_title_and_year_hint(&title.name);
    let resolved_year = title_year_hint
        .or_else(|| title.year.map(|value| value.to_string()))
        .unwrap_or_default();
    let title_order_source = title_token.clone();
    let mut tokens = BTreeMap::from([
        ("title".to_string(), title_token),
        ("year".to_string(), resolved_year),
    ]);
    insert_title_year_variant_tokens(&mut tokens, title);
    insert_title_order_tokens(
        &mut tokens,
        &title_order_source,
        title.metadata_language.as_deref(),
    );
    insert_title_external_id_tokens(&mut tokens, title);
    tokens
}

fn insert_title_order_tokens(
    tokens: &mut BTreeMap<String, String>,
    title: &str,
    language: Option<&str>,
) {
    tokens.insert(
        "title_with_article".into(),
        scryer_domain::title_naming::title_with_article(title, language),
    );
    tokens.insert(
        "title_first_character".into(),
        scryer_domain::title_naming::title_first_character(title, language),
    );
}

pub(crate) fn render_episode_folder_name(
    title: &Title,
    season: u32,
    season_name: Option<&str>,
    season_template: &str,
    specials_template: &str,
) -> String {
    let (template, default_template) = if season == 0 {
        (specials_template, DEFAULT_SPECIALS_FOLDER_TEMPLATE)
    } else {
        (season_template, DEFAULT_SEASON_FOLDER_TEMPLATE)
    };
    let mut tokens = build_title_folder_tokens(title, title.year);
    tokens.insert("season".to_string(), season.to_string());
    tokens.insert(
        "season_name".to_string(),
        season_name.unwrap_or_default().to_string(),
    );
    let rendered = render_title_folder_template_components(template, &tokens);
    if rendered.is_empty() {
        render_title_folder_template(default_template, &tokens)
    } else {
        rendered
    }
}

pub(crate) fn configured_title_folder_path(
    media_root: &str,
    title: &Title,
    folder_template: &str,
    parsed_year: Option<i32>,
) -> PathBuf {
    let tokens = build_title_folder_tokens(title, parsed_year);
    let folder_name = render_title_folder_template(folder_template, &tokens);
    // A template that renders to nothing (empty, or a single placeholder with
    // no metadata) falls back to the title name rather than a lone `_` folder.
    PathBuf::from(media_root).join(if folder_name.is_empty() || folder_name == "_" {
        tokens
            .get("title")
            .map(|value| sanitize_filesystem_component(value))
            .map(|value| truncate_generated_folder_component(&value))
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| "untitled".to_string())
    } else {
        folder_name
    })
}

pub(crate) fn effective_title_folder_path(
    media_root: &str,
    title: &Title,
    folder_template: &str,
    parsed_year: Option<i32>,
) -> PathBuf {
    title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(stored_path_to_path_buf)
        .unwrap_or_else(|| {
            configured_title_folder_path(media_root, title, folder_template, parsed_year)
        })
}

pub(crate) fn title_folder_path_for_renamed_file(
    title: &Title,
    current_file: &Path,
    media_root: &str,
    folder_template: &str,
) -> PathBuf {
    let desired_root = configured_title_folder_path(media_root, title, folder_template, title.year);
    let current_parent = current_file
        .parent()
        .map(Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."));
    let Some(existing_root) = title
        .folder_path
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        // A recorded folder that is the root itself (or above it) is not a
        // title folder; keeping a file's path relative to it would carry the
        // old title folder's name into the new one.
        .filter(|value| crate::title_folder_rules::path_is_strictly_within(value, media_root))
        .map(stored_path_to_path_buf)
    else {
        return desired_root;
    };
    let Ok(relative_parent) = current_parent.strip_prefix(&existing_root) else {
        return desired_root;
    };
    if relative_parent.as_os_str().is_empty() {
        desired_root
    } else {
        desired_root.join(relative_parent)
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "episode rename placement needs its title, resolved layout, and template inputs explicitly"
)]
fn episode_parent_path_for_renamed_file(
    title: &Title,
    use_season_folders: bool,
    current_file: &Path,
    media_root: &str,
    folder_template: &str,
    season: Option<u32>,
    season_name: Option<&str>,
    season_folder_template: &str,
    specials_folder_template: &str,
) -> PathBuf {
    let desired_root = configured_title_folder_path(media_root, title, folder_template, title.year);
    if !use_season_folders {
        return desired_root;
    }
    let Some(season) = season else {
        return title_folder_path_for_renamed_file(
            title,
            current_file,
            media_root,
            folder_template,
        );
    };
    desired_root.join(render_episode_folder_name(
        title,
        season,
        season_name,
        season_folder_template,
        specials_folder_template,
    ))
}

/// The folder a plan resolved for `title_id`, if it resolved one.
fn planned_rename_title_folder<'a>(plan: &'a RenamePlan, title_id: &str) -> Option<&'a str> {
    plan.title_folders
        .iter()
        .find(|planned| planned.title_id == title_id)
        .map(|planned| planned.folder_path.as_str())
        .filter(|folder_path| !folder_path.trim().is_empty())
}

/// Plan-wide state shared by every title in one preview.
///
/// Planning is deliberately database-only: the catalog already knows every
/// tracked file's path and size, and libraries commonly sit on network mounts
/// where a per-file stat costs a round trip. Physical truth is established at
/// apply time instead, where `validate_targets` stats each source and refuses
/// a destination that already exists before anything moves.
#[derive(Debug, Default)]
pub(crate) struct RenamePlanningState {
    planned_targets: HashSet<String>,
}

impl RenamePlanningState {
    /// Claims `key` as a plan target, returning false when it is already taken.
    fn claim_target(&mut self, key: String) -> bool {
        self.planned_targets.insert(key)
    }
}

/// The fingerprint of a rename plan's items under its template and policies.
///
/// An item that cannot be encoded is an error, never an empty input: two
/// plans must not share a fingerprint because neither could be encoded.
#[expect(
    clippy::disallowed_methods,
    reason = "hashed; the bytes are pinned by a golden test"
)]
pub fn build_rename_plan_fingerprint(
    items: &[RenamePlanItem],
    template: &str,
    collision_policy: &RenameCollisionPolicy,
    missing_metadata_policy: &RenameMissingMetadataPolicy,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    // serde_json on purpose: hashed; the bytes are pinned by a golden test.
    let bytes = serde_json::to_vec(&(
        template,
        collision_policy.as_str(),
        missing_metadata_policy.as_str(),
        items,
    ))?;
    Ok(crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::RenamePlan,
        String::from_utf8_lossy(&bytes),
    ))
}

/// Folds a plan's naming context and title folders into its item
/// fingerprint, so a plan whose folders or naming change is a different plan.
#[expect(
    clippy::disallowed_methods,
    reason = "hashed; the bytes are pinned by a golden test"
)]
pub(crate) fn rename_plan_context_fingerprint(
    item_fingerprint: &str,
    naming_context: &[RenameNamingContext],
    title_folders: &[RenamePlanTitleFolder],
) -> Result<String, crate::helpers::IdentityEncodeError> {
    // serde_json on purpose: hashed; the bytes are pinned by a golden test.
    let context = serde_json::to_string(&(item_fingerprint, naming_context, title_folders))?;
    Ok(crate::helpers::blake3_identity_hex(
        crate::helpers::HashDomain::RenamePlan,
        &context,
    ))
}

/// A plan whose fingerprint cannot be taken is refused the way a plan that
/// changed under the operator is: it can never be confirmed.
fn rename_plan_unconfirmable(_: crate::helpers::IdentityEncodeError) -> AppError {
    AppError::validation_refused(crate::LibraryReason::RenameStalePlan, "rename_stale_plan")
}

struct GroupedTitleMediaFile {
    file: TitleMediaFile,
    episode_ids: Vec<String>,
}

struct ResolvedSeriesRenameMetadata {
    collection_id: Option<String>,
    season: String,
    season_order: String,
    episode: String,
    absolute_episode: String,
    episode_title: String,
    /// The layout season's name, when the file sits in a community layout
    /// season that has one; empty otherwise.
    season_name: String,
}

#[derive(Clone)]
struct RenamePlanItemIds {
    collection_id: Option<String>,
    media_file_id: Option<String>,
    series_movie_link_ids: Vec<String>,
}

struct RenamePlanSource {
    current_path: String,
    current_file: PathBuf,
    extension: String,
    /// A transcode kept beside its original: its name carries the
    /// [`KEPT_TRANSCODE_MARK`] before the extension through every rename.
    kept_transcode: bool,
    source_size_bytes: Option<u64>,
    source_mtime_unix_ms: Option<i64>,
}

struct RenameCommonTokens {
    title: String,
    year: String,
    quality: String,
    source: String,
    dynamic_range: String,
    revision: String,
    is_3d: String,
    video_codec: String,
    audio_codec: String,
    audio_channels: String,
    audio_languages: String,
    video_bit_depth: String,
    group: String,
    extension: String,
}

struct ResolvedRenameCommonMetadata {
    common: RenameCommonTokens,
    edition: String,
}

impl RenamePlanSource {
    fn build_item(
        &self,
        item_ids: RenamePlanItemIds,
        proposed_path: Option<String>,
        normalized_filename: Option<String>,
        collision: bool,
        reason: RenameReason,
        write_action: RenameWriteAction,
    ) -> RenamePlanItem {
        rename_plan_item(
            item_ids,
            self.current_path.clone(),
            proposed_path,
            normalized_filename,
            collision,
            reason,
            write_action,
            self.source_size_bytes,
            self.source_mtime_unix_ms,
        )
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "rename plan items mirror the persisted planning record fields explicitly"
)]
fn rename_plan_item(
    item_ids: RenamePlanItemIds,
    current_path: String,
    proposed_path: Option<String>,
    normalized_filename: Option<String>,
    collision: bool,
    reason: RenameReason,
    write_action: RenameWriteAction,
    source_size_bytes: Option<u64>,
    source_mtime_unix_ms: Option<i64>,
) -> RenamePlanItem {
    RenamePlanItem {
        collection_id: item_ids.collection_id,
        media_file_id: item_ids.media_file_id,
        series_movie_link_ids: item_ids.series_movie_link_ids,
        current_path,
        proposed_path,
        normalized_filename,
        collision,
        reason_code: reason.into(),
        write_action,
        source_size_bytes,
        source_mtime_unix_ms,
        companion_of: None,
        episode_collision: None,
        moves_after: None,
    }
}

/// Strictly inside a configured root — the root directory itself is never a
/// folder a rename may remove.
fn path_is_inside_any_library_root(path: &Path, roots: &[LibraryRootFolder]) -> bool {
    let stored = path_to_stored_string(path);
    roots.iter().any(|root| {
        library_path_is_under_root(&stored, &root.path)
            && crate::stored_paths::folder_path_identity_key(&stored)
                != crate::stored_paths::folder_path_identity_key(&root.path)
    })
}

async fn directory_is_empty(path: &Path) -> bool {
    matches!(Disk::process().has_entries(path).await, Ok(false))
}

/// Whether `path` is one of the renamed titles' own folders, or sits inside one
/// (a season folder, say). Anything above a title folder is out of bounds for
/// the emptied-folder cleanup.
fn path_is_within_a_planned_title_folder(path: &Path, planned_title_folders: &[String]) -> bool {
    let candidate = path_to_stored_string(path);
    planned_title_folders
        .iter()
        .any(|folder| library_path_is_under_root(&candidate, folder))
}

/// One title's claim on a folder: the folder a rename is about to put its files
/// in (`planned`), or the folder it is recorded at and keeps because the
/// rename moves none of its files.
#[derive(Debug, Clone, Copy)]
struct TitleFolderClaim<'a> {
    folder: &'a RenamePlanTitleFolder,
    planned: bool,
}

/// Two titles claiming the same folder, or one folder inside the other.
/// `outer` holds `inner`; when `nested` is false they are equal. At least one
/// of the two is a planned folder.
#[derive(Debug)]
struct PlannedTitleFolderOverlap<'a> {
    outer: TitleFolderClaim<'a>,
    inner: TitleFolderClaim<'a>,
    nested: bool,
}

/// [`title_folder_overlap_in`] with every folder spelled by resolving it on
/// disk on its own, case included, the way the guard did before it shared
/// disk facts between folders; tests compare the guard's spellings against
/// this.
#[cfg(test)]
fn planned_title_folder_overlap<'a>(
    planned: &'a [RenamePlanTitleFolder],
    standing: &'a [RenamePlanTitleFolder],
) -> Option<PlannedTitleFolderOverlap<'a>> {
    let spellings = planned
        .iter()
        .chain(standing)
        .map(|folder| {
            (
                folder.folder_path.clone(),
                rename_overlap::per_folder_spelling(&folder.folder_path),
            )
        })
        .collect::<HashMap<_, _>>();
    title_folder_overlap_in(planned, standing, &spellings)
}

/// The first pair of different titles that would end up sharing a folder, or
/// with one's folder inside the other's, once a rename puts files in the
/// `planned` folders. `standing` folders are where titles the rename does not
/// move stay; two of them overlapping already is left alone, since this
/// rename changes nothing there.
///
/// Each folder is compared by its spelling in `spellings`, keyed by stored
/// folder; a folder missing from it is compared as stored.
fn title_folder_overlap_in<'a>(
    planned: &'a [RenamePlanTitleFolder],
    standing: &'a [RenamePlanTitleFolder],
    spellings: &HashMap<String, String>,
) -> Option<PlannedTitleFolderOverlap<'a>> {
    use crate::title_folder_rules::{
        containing_folder_keys, folder_containment_key, stored_path_is_inside_folder,
    };

    let spelling_of = |raw: &str| -> String {
        spellings
            .get(raw)
            .cloned()
            .unwrap_or_else(|| raw.to_string())
    };
    let claims = planned
        .iter()
        .map(|folder| TitleFolderClaim {
            folder,
            planned: true,
        })
        .chain(standing.iter().map(|folder| TitleFolderClaim {
            folder,
            planned: false,
        }))
        .collect::<Vec<_>>();
    let mut by_key: HashMap<String, Vec<TitleFolderClaim<'a>>> = HashMap::new();
    let comparison_paths = claims
        .iter()
        .map(|claim| {
            let raw = &claim.folder.folder_path;
            (raw.clone(), spelling_of(raw))
        })
        .collect::<HashMap<_, _>>();
    let mut keyed = Vec::new();
    let mut unkeyed = Vec::new();
    for claim in &claims {
        match folder_containment_key(&comparison_paths[&claim.folder.folder_path]) {
            Some(key) => {
                by_key.entry(key.clone()).or_default().push(*claim);
                keyed.push((key, *claim));
            }
            None => unkeyed.push(*claim),
        }
    }
    let conflicting = |a: &TitleFolderClaim<'_>, b: &TitleFolderClaim<'_>| {
        (a.planned || b.planned) && a.folder.title_id != b.folder.title_id
    };
    for (key, claim) in &keyed {
        if let Some(other) = by_key[key].iter().find(|other| conflicting(claim, other)) {
            return Some(PlannedTitleFolderOverlap {
                outer: *other,
                inner: *claim,
                nested: false,
            });
        }
    }
    for (own_key, claim) in &keyed {
        for key in containing_folder_keys(&comparison_paths[&claim.folder.folder_path]) {
            if &key == own_key {
                continue;
            }
            if let Some(outer) = by_key
                .get(&key)
                .and_then(|outers| outers.iter().find(|outer| conflicting(claim, outer)))
            {
                return Some(PlannedTitleFolderOverlap {
                    outer: *outer,
                    inner: *claim,
                    nested: true,
                });
            }
        }
    }
    // A folder without a comparison key is compared against every other.
    for claim in unkeyed {
        for other in &claims {
            if !conflicting(&claim, other) {
                continue;
            }
            let claim_inside =
                stored_path_is_inside_folder(&other.folder.folder_path, &claim.folder.folder_path);
            let other_inside =
                stored_path_is_inside_folder(&claim.folder.folder_path, &other.folder.folder_path);
            match (claim_inside, other_inside) {
                (true, true) => {
                    return Some(PlannedTitleFolderOverlap {
                        outer: *other,
                        inner: claim,
                        nested: false,
                    });
                }
                (true, false) => {
                    return Some(PlannedTitleFolderOverlap {
                        outer: *other,
                        inner: claim,
                        nested: true,
                    });
                }
                (false, true) => {
                    return Some(PlannedTitleFolderOverlap {
                        outer: claim,
                        inner: *other,
                        nested: true,
                    });
                }
                (false, false) => {}
            }
        }
    }
    None
}

/// The plan's items in the stages they apply in, each in plan order. A move
/// that waits on another primary of the plan applies one stage after it; a
/// companion applies with its media file; everything else is stage zero.
fn rename_apply_stages(items: &[RenamePlanItem]) -> Vec<Vec<usize>> {
    let primaries = items
        .iter()
        .enumerate()
        .filter(|(_, item)| item.companion_of.is_none())
        .map(|(index, item)| (item.current_path.as_str(), index))
        .collect::<HashMap<_, _>>();
    let mut stage_of = vec![None::<usize>; items.len()];
    let mut walk = Vec::new();
    for start in 0..items.len() {
        if items[start].companion_of.is_some() || stage_of[start].is_some() {
            continue;
        }
        // Walk to the first occupant whose stage is known or that waits on
        // nothing, then number the walk back up. Planning breaks cycles, and
        // a revisit on this walk is treated as waiting on nothing.
        let mut current = start;
        let base = loop {
            if let Some(stage) = stage_of[current] {
                break stage + 1;
            }
            if walk.contains(&current) {
                break 0;
            }
            walk.push(current);
            match items[current]
                .moves_after
                .as_deref()
                .and_then(|occupant| primaries.get(occupant))
            {
                Some(&occupant) => current = occupant,
                None => break 0,
            }
        };
        let mut stage = base;
        while let Some(index) = walk.pop() {
            if stage_of[index].is_none() {
                stage_of[index] = Some(stage);
            }
            stage = stage_of[index].unwrap_or(stage) + 1;
        }
    }
    let mut stages = Vec::<Vec<usize>>::new();
    for (index, item) in items.iter().enumerate() {
        let stage = match item.companion_of.as_deref() {
            Some(primary) => primaries
                .get(primary)
                .and_then(|&primary| stage_of[primary])
                .unwrap_or(0),
            None => stage_of[index].unwrap_or(0),
        };
        if stages.len() <= stage {
            stages.resize_with(stage + 1, Vec::new);
        }
        stages[stage].push(index);
    }
    stages
}

/// The result of a move left in place because the file at its destination
/// did not move, or moved without its new path being recorded.
fn rename_item_left_for_occupant(item: &RenamePlanItem) -> RenameApplyItemResult {
    RenameApplyItemResult {
        collection_id: item.collection_id.clone(),
        media_file_id: item.media_file_id.clone(),
        series_movie_link_ids: item.series_movie_link_ids.clone(),
        current_path: item.current_path.clone(),
        proposed_path: item.proposed_path.clone(),
        final_path: None,
        write_action: item.write_action.clone(),
        status: RenameApplyStatus::Skipped,
        reason_code: RenameReason::CollisionWithOtherEpisode.into(),
        error_message: Some(
            "left in place because the file at its destination did not move".to_string(),
        ),
    }
}

/// Planned companions grouped by the `current_path` of the media file they
/// belong to.
fn rename_companions_by_primary(plan: &RenamePlan) -> HashMap<&str, Vec<String>> {
    let mut grouped: HashMap<&str, Vec<String>> = HashMap::new();
    for item in &plan.items {
        if let Some(primary) = item.companion_of.as_deref() {
            grouped
                .entry(primary)
                .or_default()
                .push(item.current_path.clone());
        }
    }
    grouped
}

fn rename_apply_probe_for_item(item: &RenamePlanItem) -> RenameApplyItemResult {
    RenameApplyItemResult {
        collection_id: item.collection_id.clone(),
        media_file_id: item.media_file_id.clone(),
        series_movie_link_ids: item.series_movie_link_ids.clone(),
        current_path: item.current_path.clone(),
        proposed_path: item.proposed_path.clone(),
        final_path: None,
        write_action: item.write_action.clone(),
        status: RenameApplyStatus::Skipped,
        reason_code: StoredRenameReason::parse(""),
        error_message: None,
    }
}

fn path_file_stem(path: &Path) -> Option<String> {
    path.file_stem()
        .and_then(|stem| stem.to_str())
        .filter(|stem| !stem.is_empty())
        .map(str::to_string)
}

/// The entries of one folder that rename planning reads, each sorted by
/// name. An unreadable folder lists nothing.
#[derive(Debug, Default)]
struct RenameCompanionListing {
    files: Vec<String>,
    links: Vec<String>,
    folders: Vec<String>,
}

impl RenameCompanionListing {
    /// The names a companion can have: plain files, and links too when the
    /// media file is itself a link, as in a linked library. A link is moved
    /// as a link; what it names is never touched.
    fn companion_names(&self, links_accepted: bool) -> impl Iterator<Item = &String> {
        self.files
            .iter()
            .chain(self.links.iter().filter(move |_| links_accepted))
    }

    /// How many standalone videos the folder holds, linked or not.
    fn standalone_videos(&self) -> usize {
        self.files
            .iter()
            .chain(&self.links)
            .filter(|name| scryer_domain::is_standalone_video_file(Path::new(name)))
            .count()
    }
}

/// Plain files, links and folders in `directory`. Planning is otherwise
/// database-only, but external subtitles have no catalog rows at all, so the
/// folder is the only place they exist. Names read before an entry the
/// listing failed on are kept.
async fn rename_companion_directory_entries(directory: &Path) -> RenameCompanionListing {
    let disk = Disk::process();
    let listing = disk.visit(
        directory,
        RenameCompanionListing::default(),
        |listing, entry| {
            let Ok(entry) = entry else {
                return ControlFlow::Break(());
            };
            if let Some(name) = entry.name().to_str() {
                match entry.kind() {
                    Ok(EntryKind::File) => listing.files.push(name.to_string()),
                    Ok(EntryKind::Symlink) => listing.links.push(name.to_string()),
                    Ok(EntryKind::Directory) => listing.folders.push(name.to_string()),
                    _ => {}
                }
            }
            ControlFlow::Continue(())
        },
    );
    let mut listing = listing.await.unwrap_or_default();
    listing.files.sort();
    listing.links.sort();
    listing.folders.sort();
    listing
}

/// The cached listing of `directory`, read once per plan.
async fn rename_companion_listing<'a>(
    cache: &'a mut HashMap<PathBuf, RenameCompanionListing>,
    directory: &Path,
) -> &'a RenameCompanionListing {
    if !cache.contains_key(directory) {
        let listing = rename_companion_directory_entries(directory).await;
        cache.insert(directory.to_path_buf(), listing);
    }
    &cache[directory]
}

/// The name `name` takes when the media file `<source_stem>.<ext>` becomes
/// `<target_stem>.<ext>`, or `None` when it is not a companion of that file.
///
/// Stem-matched sidecars keep every suffix they carry, so
/// `<stem>.en.forced.srt` and `<stem>.hi.srt` stay recognisable to the same
/// language/forced/hearing-impaired parsing that discovered them. The canonical
/// folder sidecars belong to the folder rather than to one file, so they follow
/// a folder change under their own name.
fn rename_companion_target_name(
    name: &str,
    source_stem: &str,
    target_stem: &str,
    directory_changed: bool,
) -> Option<String> {
    if let Some(suffix) = name.strip_prefix(&format!("{source_stem}.")) {
        return is_rename_companion_suffix(suffix).then(|| format!("{target_stem}.{suffix}"));
    }
    if directory_changed && crate::location::collisions::is_canonical_sidecar_name(name) {
        return Some(name.to_string());
    }
    None
}

fn is_rename_companion_suffix(suffix: &str) -> bool {
    let extension = suffix
        .rsplit('.')
        .next()
        .unwrap_or_default()
        .to_ascii_lowercase();
    !extension.is_empty()
        && (scryer_domain::SUBTITLE_EXTENSIONS.contains(&extension.as_str()) || extension == "nfo")
}

/// Skip items for a title whose files sit under no configured root: the plan
/// says why rather than proposing a move into the library's default root.
fn rename_items_outside_library_roots(media_files: &[TitleMediaFile]) -> Vec<RenamePlanItem> {
    media_files
        .iter()
        .map(|file| {
            rename_plan_item(
                RenamePlanItemIds {
                    collection_id: None,
                    media_file_id: Some(file.id.clone()),
                    series_movie_link_ids: Vec::new(),
                },
                file.file_path.clone(),
                None,
                None,
                false,
                RenameReason::TitleOutsideLibraryRoots,
                RenameWriteAction::Skip,
                u64::try_from(file.size_bytes).ok(),
                None,
            )
        })
        .collect()
}

fn prepare_rename_plan_source(
    item_ids: RenamePlanItemIds,
    current_path: Option<String>,
    known_size_bytes: Option<u64>,
    media_file: Option<&TitleMediaFile>,
) -> Result<RenamePlanSource, Box<RenamePlanItem>> {
    let current_path = current_path.unwrap_or_default();
    if current_path.trim().is_empty() {
        return Err(Box::new(rename_plan_item(
            item_ids,
            current_path,
            None,
            None,
            false,
            RenameReason::NoSourcePath,
            RenameWriteAction::Skip,
            None,
            None,
        )));
    }

    let current_file = stored_path_to_path_buf(&current_path);
    // Size comes from the catalog row; planning never stats the library.
    let source_size_bytes = known_size_bytes;
    let source_mtime_unix_ms = None;
    let source = RenamePlanSource {
        extension: current_file
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| value.trim().to_ascii_lowercase())
            .filter(|value| !value.is_empty())
            .unwrap_or_default(),
        current_path,
        current_file,
        kept_transcode: media_file.is_some_and(is_kept_transcode),
        source_size_bytes,
        source_mtime_unix_ms,
    };

    Ok(source)
}

/// The mark a transcode kept beside its original carries before its
/// extension, so the two never render the same name.
pub(crate) const KEPT_TRANSCODE_MARK: &str = "enc";

/// Whether `file` is a transcode kept beside its original, by its recorded
/// source, never by its name.
pub(crate) fn is_kept_transcode(file: &TitleMediaFile) -> bool {
    file.source
        .as_deref()
        .is_some_and(|source| source.kind == crate::MediaFileSourceKind::KeptTranscode)
}

/// The rename token naming the quality profile a file is kept for.
pub(crate) const QUALITY_PROFILE_RENAME_TOKEN: &str = "quality_profile";

/// The `quality_profile` token's value: the quality profile's name for a file
/// kept for an added quality profile, empty for the main one, so a
/// `{?quality_profile:…}` group drops out of a main file's name.
pub(crate) fn quality_profile_rename_token(
    profile_slot: &scryer_domain::ProfileSlot,
    quality_profile_name: &str,
) -> String {
    if profile_slot.is_main() {
        String::new()
    } else {
        quality_profile_name.to_string()
    }
}

/// The `quality_profile` token of a file a rename plans: the name of the
/// title's quality profile the file is kept for, empty for the main one. A
/// file under a key the title no longer has is left out of the plan before
/// it gets here.
fn rename_quality_profile_token(
    profile_slot: &scryer_domain::ProfileSlot,
    names: &RenameQualityProfileNames,
) -> String {
    names.get(profile_slot).cloned().unwrap_or_default()
}

fn insert_common_rename_tokens(tokens: &mut BTreeMap<String, String>, common: RenameCommonTokens) {
    tokens.insert("title".to_string(), common.title);
    tokens.insert("year".to_string(), common.year);
    tokens.insert("quality".to_string(), common.quality);
    tokens.insert("source".to_string(), common.source);
    tokens.insert("dynamic_range".to_string(), common.dynamic_range);
    tokens.insert("revision".to_string(), common.revision);
    tokens.insert("is_3d".to_string(), common.is_3d);
    tokens.insert("video_codec".to_string(), common.video_codec);
    tokens.insert("audio_codec".to_string(), common.audio_codec);
    tokens.insert("audio_channels".to_string(), common.audio_channels);
    tokens.insert("audio_languages".to_string(), common.audio_languages);
    tokens.insert("video_bit_depth".to_string(), common.video_bit_depth);
    tokens.insert("group".to_string(), common.group);
    tokens.insert("ext".to_string(), common.extension);
}

const TITLE_EXTERNAL_ID_TOKENS: [(&str, &str); 6] = [
    ("imdb_id", "imdb"),
    ("tmdb_id", "tmdb"),
    ("tvdb_id", "tvdb"),
    ("anidb_id", "anidb"),
    ("mal_id", "mal"),
    ("anilist_id", "anilist"),
];

#[cfg(test)]
fn is_supported_rename_template_token(token: &str) -> bool {
    matches!(
        token,
        "title"
            | "title_with_year"
            | "title_without_year"
            | "title_with_article"
            | "title_first_character"
            | "year"
            | "quality"
            | "edition"
            | "source"
            | "dynamic_range"
            | "revision"
            | "is_3d"
            | "video_codec"
            | "audio_codec"
            | "audio_channels"
            | "audio_languages"
            | "video_bit_depth"
            | "group"
            | "ext"
            | "season"
            | "season_order"
            | "episode"
            | "episode_title"
            | "absolute_episode"
            | "season_name"
            | "quality_profile"
    ) || TITLE_EXTERNAL_ID_TOKENS
        .iter()
        .any(|(token_name, _)| *token_name == token)
}

/// Whether a rename plan of a title of the facet takes a file of the role. A
/// title with one primary file renames only that one.
fn rename_plans_file(facet: &MediaFacet, role: crate::MediaFileRole) -> bool {
    crate::facet_definition(facet).title_files != crate::TitleFiles::OnePrimary || role.is_primary()
}

fn is_supported_rename_template_token_for_facet(token: &str, facet: &MediaFacet) -> bool {
    let common = matches!(
        token,
        "title"
            | "title_with_year"
            | "title_without_year"
            | "year"
            | "quality"
            | "source"
            | "dynamic_range"
            | "revision"
            | "is_3d"
            | "video_codec"
            | "audio_codec"
            | "audio_channels"
            | "audio_languages"
            | "video_bit_depth"
            | "group"
            | "ext"
            | "quality_profile"
    ) || TITLE_EXTERNAL_ID_TOKENS
        .iter()
        .any(|(token_name, _)| *token_name == token);

    common
        || matches!(token, "title_with_article" | "title_first_character")
        || match crate::facet_definition(facet).naming {
            crate::NamingFamily::Edition => token == "edition",
            crate::NamingFamily::Episode => matches!(
                token,
                "season"
                    | "season_order"
                    | "episode"
                    | "episode_title"
                    | "absolute_episode"
                    | "season_name"
            ),
        }
}

fn is_supported_title_folder_token(token: &str) -> bool {
    matches!(
        token,
        "title"
            | "title_with_year"
            | "title_without_year"
            | "title_with_article"
            | "title_first_character"
            | "year"
    ) || TITLE_EXTERNAL_ID_TOKENS
        .iter()
        .any(|(token_name, _)| *token_name == token)
}

fn is_supported_season_folder_token(token: &str) -> bool {
    matches!(token, "season" | "season_name") || is_supported_title_folder_token(token)
}

fn insert_title_external_id_tokens(tokens: &mut BTreeMap<String, String>, title: &Title) {
    for (token_name, source) in TITLE_EXTERNAL_ID_TOKENS {
        let value = if source == "imdb" {
            imdb_id_from_title(title)
        } else {
            title_external_id_value(title, source)
        }
        .unwrap_or_default();
        tokens.insert(token_name.to_string(), value);
    }
}

fn imdb_id_from_title(title: &Title) -> Option<String> {
    title
        .imdb_id
        .as_deref()
        .and_then(crate::normalize::normalize_imdb_id)
        .or_else(|| {
            title_external_id_value(title, "imdb")
                .and_then(|id| crate::normalize::normalize_imdb_id(&id))
        })
}

fn title_external_id_value(title: &Title, source: &str) -> Option<String> {
    title
        .external_ids
        .iter()
        .find(|id| {
            id.source.eq_ignore_ascii_case(source)
                && crate::normalize::external_id_kind_fits_facet(id, &title.facet)
                && !id.value.trim().is_empty()
        })
        .map(|id| id.value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// What a media file's rename tokens are read from: the probe's labels first,
/// then what was recorded for the file, then its parsed name.
///
/// Import and library rename both build this, so a file renders the same name
/// whichever pass names it.
#[derive(Debug, Clone, Default)]
pub(crate) struct RenameMediaEvidence {
    analyzed: crate::media::release_labels::ResolvedAnalysisReleaseLabels,
    has_audio_stream_evidence: bool,
    quality_label: Option<String>,
    source_type: Option<String>,
    video_hdr_format: Option<String>,
    dovi_profile: Option<u8>,
    dovi_bl_compat_id: Option<u8>,
    video_codec_parsed: Option<crate::release_parser::VideoCodec>,
    audio_codec_parsed: Option<String>,
    audio_channels_parsed: Option<String>,
    audio_languages: Vec<String>,
    video_bit_depth: Option<i32>,
    release_group: Option<String>,
    edition: Option<String>,
}

impl RenameMediaEvidence {
    pub(crate) fn from_media_file(media_file: &TitleMediaFile) -> Self {
        Self {
            has_audio_stream_evidence: !media_file.audio_streams.is_empty(),
            analyzed: resolve_release_labels_from_analysis(
                media_file.video_width,
                media_file.video_height,
                media_file.video_codec.as_ref(),
                media_file.audio_codec.as_deref(),
                media_file.audio_profile.as_deref(),
                media_file.audio_channels,
                &media_file.audio_streams,
                &media_file.analysis_details,
            ),
            quality_label: non_empty_owned(media_file.quality_label.clone()),
            source_type: non_empty_owned(media_file.source_type.clone()),
            video_hdr_format: non_empty_owned(media_file.video_hdr_format.clone()),
            dovi_profile: media_file.dovi_profile,
            dovi_bl_compat_id: media_file.dovi_bl_compat_id,
            video_codec_parsed: media_file.video_codec_parsed,
            audio_codec_parsed: non_empty_owned(media_file.audio_codec_parsed.clone()),
            audio_channels_parsed: non_empty_owned(media_file.audio_channels_parsed.clone()),
            audio_languages: media_file.audio_languages.clone(),
            video_bit_depth: media_file.video_bit_depth,
            release_group: non_empty_owned(media_file.release_group.clone()),
            edition: non_empty_owned(media_file.edition.clone()),
        }
    }

    /// A file still being imported has its probe but no recorded row yet; the
    /// parsed release name supplies missing facts, except unknown fields of
    /// an explicitly analyzed primary audio track.
    pub(crate) fn from_analysis(analysis: &crate::MediaFileAnalysis) -> Self {
        Self {
            has_audio_stream_evidence: !analysis.audio_streams.is_empty(),
            analyzed: resolve_release_labels_from_analysis(
                analysis.video_width,
                analysis.video_height,
                analysis.video_codec.as_ref(),
                analysis.audio_codec.as_deref(),
                analysis.audio_profile.as_deref(),
                analysis.audio_channels,
                &analysis.audio_streams,
                &analysis.details,
            ),
            video_hdr_format: non_empty_owned(analysis.video_hdr_format.clone()),
            dovi_profile: analysis.dovi_profile,
            dovi_bl_compat_id: analysis.dovi_bl_compat_id,
            audio_languages: analysis.audio_languages.clone(),
            video_bit_depth: analysis.video_bit_depth,
            ..Self::default()
        }
    }
}

#[cfg(test)]
fn resolve_rename_common_metadata(
    media_file: Option<&TitleMediaFile>,
    parsed_current: &ParsedReleaseMetadata,
    title_token: &str,
    year_token: Option<&str>,
    extension: &str,
) -> ResolvedRenameCommonMetadata {
    let evidence = media_file
        .map(RenameMediaEvidence::from_media_file)
        .unwrap_or_default();
    resolve_rename_common_metadata_from_evidence(
        evidence,
        parsed_current,
        title_token,
        year_token,
        extension,
    )
}

fn resolve_rename_common_metadata_from_evidence(
    evidence: RenameMediaEvidence,
    parsed_current: &ParsedReleaseMetadata,
    title_token: &str,
    year_token: Option<&str>,
    extension: &str,
) -> ResolvedRenameCommonMetadata {
    let RenameMediaEvidence {
        analyzed,
        has_audio_stream_evidence,
        quality_label,
        source_type,
        video_hdr_format,
        dovi_profile,
        dovi_bl_compat_id,
        video_codec_parsed,
        audio_codec_parsed,
        audio_channels_parsed,
        audio_languages,
        video_bit_depth,
        release_group,
        edition,
    } = evidence;

    let quality = analyzed
        .quality
        .or(quality_label)
        .or_else(|| parsed_current.quality.clone())
        .unwrap_or_default();
    let source = source_type
        .or_else(|| parsed_current.source.as_ref().map(ToString::to_string))
        .unwrap_or_default();
    let dynamic_range = dynamic_range_label(
        video_hdr_format.as_deref(),
        dovi_profile,
        dovi_bl_compat_id,
        parsed_current,
    );
    let revision = if parsed_current.revision <= 0 {
        String::new()
    } else if parsed_current.is_repack {
        "REPACK".to_string()
    } else {
        "Proper".to_string()
    };
    let is_3d = parsed_current
        .stereoscopy
        .is_some_and(|stereoscopy| stereoscopy.has_3d());
    let video_codec = analyzed
        .video_codec
        .or_else(|| video_codec_parsed.map(|codec| codec.to_string()))
        .or_else(|| parsed_current.video_codec.map(|codec| codec.to_string()))
        .unwrap_or_default();
    let audio_codec = analyzed
        .audio_codec
        .or_else(|| {
            (!has_audio_stream_evidence)
                .then(|| {
                    audio_codec_parsed
                        .or_else(|| parsed_current.audio.as_ref().map(ToString::to_string))
                })
                .flatten()
        })
        .unwrap_or_default();
    let audio_channels = analyzed
        .audio_channels
        .or_else(|| {
            (!has_audio_stream_evidence)
                .then(|| audio_channels_parsed.or_else(|| parsed_current.audio_channels.clone()))
                .flatten()
        })
        .unwrap_or_default();
    let audio_languages = crate::media::language::normalize_detected_audio_languages(
        audio_languages.iter().map(String::as_str),
    )
    .iter()
    .map(|code| code.to_ascii_uppercase())
    .collect::<Vec<_>>()
    .join("+");
    let video_bit_depth = video_bit_depth
        .filter(|depth| *depth > 0)
        .map(|depth| depth.to_string())
        .unwrap_or_default();
    let group = release_group
        .or_else(|| parsed_current.release_group.clone())
        .unwrap_or_default();
    // Parse hints are parser diagnostics, never an edition label.
    let edition = edition
        .or_else(|| non_empty_owned(parsed_current.edition.clone()))
        .unwrap_or_default();

    ResolvedRenameCommonMetadata {
        common: RenameCommonTokens {
            title: title_token.to_string(),
            year: year_token.unwrap_or_default().to_string(),
            quality,
            source,
            dynamic_range,
            revision,
            is_3d: if is_3d { "3D" } else { "" }.to_string(),
            video_codec,
            audio_codec,
            audio_channels,
            audio_languages,
            video_bit_depth,
            group,
            extension: extension.to_string(),
        },
        edition,
    }
}

fn dynamic_range_label(
    video_hdr_format: Option<&str>,
    dovi_profile: Option<u8>,
    dovi_bl_compat_id: Option<u8>,
    parsed: &ParsedReleaseMetadata,
) -> String {
    if let Some(format) = video_hdr_format {
        let compact = format
            .chars()
            .filter(|character| !character.is_whitespace() && !matches!(character, '-' | '_'))
            .collect::<String>()
            .to_ascii_uppercase();
        if compact == "SDR" {
            return String::new();
        }
        if compact == "DV" || compact.contains("DOLBYVISION") || compact.contains("DOVI") {
            return dolby_vision_label(dovi_profile, dovi_bl_compat_id, parsed);
        }
        if compact.contains("HDR10+") || compact.contains("HDR10PLUS") || compact.contains("HDR10P")
        {
            return "HDR10+".to_string();
        }
        if compact.contains("HDR10") {
            return "HDR10".to_string();
        }
        if compact.contains("HLG") {
            return "HLG".to_string();
        }
        if compact == "HDR" {
            return "HDR".to_string();
        }
        return format.trim().to_string();
    }
    if dovi_profile.is_some() {
        return dolby_vision_label(dovi_profile, dovi_bl_compat_id, parsed);
    }

    let mut labels = Vec::new();
    if parsed.is_dolby_vision {
        labels.push("DV");
    }
    if parsed.is_hdr10plus {
        labels.push("HDR10+");
    } else if parsed.has_hdr_fallback {
        labels.push("HDR10");
    }
    if parsed.is_hlg {
        labels.push("HLG");
    }
    if labels.is_empty() && parsed.detected_hdr {
        labels.push("HDR");
    }
    labels.join(" ")
}

/// "DV" plus the base layer a non-Dolby-Vision player falls back to, the way
/// the release-name path spells it ("DV HDR10", "DV HDR10+", "DV HLG").
///
/// The probe's BL-compatibility id decides when it is present: 1 and 6 are an
/// HDR10 base layer, 4 is HLG, and 0 or 2 (none, SDR) leave plain "DV". Without
/// it, profiles 7 and 8 carry an HDR10-compatible base layer. The release name
/// fills in what the probe cannot tell, including HDR10+ dynamic metadata on
/// an HDR10 base layer.
fn dolby_vision_label(
    dovi_profile: Option<u8>,
    dovi_bl_compat_id: Option<u8>,
    parsed: &ParsedReleaseMetadata,
) -> String {
    let parsed_base = if parsed.is_hdr10plus {
        Some("HDR10+")
    } else if parsed.has_hdr_fallback {
        Some("HDR10")
    } else if parsed.is_hlg {
        Some("HLG")
    } else {
        None
    };
    let base = match dovi_bl_compat_id {
        Some(1 | 6) => Some(if parsed.is_hdr10plus {
            "HDR10+"
        } else {
            "HDR10"
        }),
        Some(4) => Some("HLG"),
        Some(0 | 2) => None,
        _ => match dovi_profile {
            Some(7 | 8) => Some(if parsed.is_hdr10plus {
                "HDR10+"
            } else {
                "HDR10"
            }),
            _ => parsed_base,
        },
    };
    match base {
        Some(base) => format!("DV {base}"),
        None => "DV".to_string(),
    }
}

/// The tokens every rename template can use for `title`'s file: title, year,
/// media labels, extension, and the title's external ids.
///
/// The second value is the file's edition, which only movie templates render.
///
/// A series or anime file's `title` keeps the title name as the catalog spells
/// it, including a disambiguating year such as "Name (2018)"; movie templates
/// render `{year}` themselves, so a movie's `title` drops that year hint.
/// `year` is populated either way.
pub(crate) fn title_rename_tokens(
    title: &Title,
    evidence: Option<RenameMediaEvidence>,
    parsed_current: &ParsedReleaseMetadata,
    extension: &str,
) -> (BTreeMap<String, String>, String) {
    let (split_title, year_token) = split_title_and_year_hint(&title.name);
    let title_token = if crate::facet_definition(&title.facet).title_token_drops_year {
        split_title
    } else {
        title.name.trim().to_string()
    };
    let fallback_year = title.year.map(|value| value.to_string());
    let common = resolve_rename_common_metadata_from_evidence(
        evidence.unwrap_or_default(),
        parsed_current,
        &title_token,
        year_token.as_deref().or(fallback_year.as_deref()),
        extension,
    );
    let mut tokens = BTreeMap::new();
    insert_common_rename_tokens(&mut tokens, common.common);
    insert_title_year_variant_tokens(&mut tokens, title);
    let title_token = tokens.get("title").cloned().unwrap_or_default();
    insert_title_order_tokens(
        &mut tokens,
        &title_token,
        title.metadata_language.as_deref(),
    );
    insert_title_external_id_tokens(&mut tokens, title);
    (tokens, common.edition)
}

/// `title_with_year` and `title_without_year` read the same way for every
/// facet and for folders, whatever `title` itself renders.
///
/// `title_with_year` is the title name followed by ` (year)`, unless the name
/// already ends with a year hint such as "Name (2018)", so the year is never
/// written twice. `title_without_year` drops such a trailing year hint.
fn insert_title_year_variant_tokens(tokens: &mut BTreeMap<String, String>, title: &Title) {
    let name = title.name.trim();
    let (with_year, without_year) = match trailing_title_year_hint(name) {
        Some(base) => (name.to_string(), base.to_string()),
        None => (
            match title.year {
                Some(year) => format!("{name} ({year})"),
                None => name.to_string(),
            },
            name.to_string(),
        ),
    };
    tokens.insert("title_with_year".to_string(), with_year);
    tokens.insert("title_without_year".to_string(), without_year);
}

/// The name before a four-digit year hint in parentheses or brackets that
/// ends `name`, when there is one.
fn trailing_title_year_hint(name: &str) -> Option<&str> {
    let (open, inner) = if let Some(inner) = name.strip_suffix(')') {
        ('(', inner)
    } else {
        ('[', name.strip_suffix(']')?)
    };
    let open_pos = inner.rfind(open)?;
    let candidate = inner[open_pos + 1..].trim();
    if candidate.len() != 4 || !candidate.chars().all(|value| value.is_ascii_digit()) {
        return None;
    }
    Some(inner[..open_pos].trim()).filter(|base| !base.is_empty())
}

/// The episode-numbering tokens of a series file.
pub(crate) struct SeriesRenameNumbering<'a> {
    pub(crate) season: &'a str,
    pub(crate) season_order: &'a str,
    pub(crate) episode: &'a str,
    pub(crate) absolute_episode: &'a str,
    pub(crate) episode_title: &'a str,
    /// The layout season's name; empty for a file under official numbers.
    pub(crate) season_name: &'a str,
}

pub(crate) fn insert_series_rename_tokens(
    tokens: &mut BTreeMap<String, String>,
    numbering: SeriesRenameNumbering<'_>,
) {
    tokens.insert("season".to_string(), numbering.season.to_string());
    tokens.insert(
        "season_order".to_string(),
        numbering.season_order.to_string(),
    );
    tokens.insert("episode".to_string(), numbering.episode.to_string());
    tokens.insert(
        "absolute_episode".to_string(),
        numbering.absolute_episode.to_string(),
    );
    tokens.insert(
        "episode_title".to_string(),
        numbering.episode_title.to_string(),
    );
    tokens.insert("season_name".to_string(), numbering.season_name.to_string());
}

fn resolve_rendered_rename_filename(
    source: &RenamePlanSource,
    item_ids: RenamePlanItemIds,
    template: &str,
    tokens: &BTreeMap<String, String>,
    fallback_title: &str,
    missing_metadata_policy: &RenameMissingMetadataPolicy,
) -> Result<String, Box<RenamePlanItem>> {
    let mut rendered = render_rename_template(template, tokens);
    if rendered.is_empty() {
        if matches!(missing_metadata_policy, RenameMissingMetadataPolicy::Skip) {
            return Err(Box::new(source.build_item(
                item_ids,
                None,
                None,
                false,
                RenameReason::MissingMetadata,
                RenameWriteAction::Skip,
            )));
        }
        rendered = fallback_title.to_string();
    }

    if !source.extension.is_empty()
        && !rendered
            .to_ascii_lowercase()
            .ends_with(&format!(".{}", source.extension))
    {
        rendered = format!("{rendered}.{}", source.extension);
    }
    if source.kept_transcode {
        rendered = with_kept_transcode_mark(&rendered, &source.extension);
    }

    rendered = finalize_generated_filename_component(&rendered);

    Ok(rendered)
}

/// `name` (ending in `.extension`) with the kept-transcode mark before the
/// extension, unless it already carries it.
fn with_kept_transcode_mark(name: &str, extension: &str) -> String {
    let suffix_len = if extension.is_empty() {
        0
    } else {
        extension.len() + 1
    };
    let (stem, suffix) = name.split_at(name.len().saturating_sub(suffix_len));
    let mark = format!(".{KEPT_TRANSCODE_MARK}");
    if stem.to_ascii_lowercase().ends_with(&mark) {
        name.to_string()
    } else {
        format!("{stem}{mark}{suffix}")
    }
}

fn rename_planning_path_key(stored_path: &str) -> String {
    let normalized =
        crate::stored_paths::lexically_normalize(&stored_path_to_path_buf(stored_path));
    let key = {
        #[cfg(windows)]
        {
            normalized
                .to_string_lossy()
                .replace('/', "\\")
                .to_lowercase()
        }
        #[cfg(not(windows))]
        {
            normalized.to_string_lossy().into_owned()
        }
    };
    // SMB hands back decomposed names for files written precomposed, so the two
    // spellings have to key the same or every accented title plans a rename
    // that changes nothing.
    crate::stored_paths::path_identity_key(&key).unwrap_or(key)
}

fn finalize_rename_plan_item(
    source: &RenamePlanSource,
    item_ids: RenamePlanItemIds,
    target_parent: PathBuf,
    rendered: String,
    planning: &mut RenamePlanningState,
) -> RenamePlanItem {
    let proposed_path_str = path_to_stored_string(target_parent.join(&rendered));
    let proposed_path_key = rename_planning_path_key(&proposed_path_str);

    if crate::stored_paths::paths_match(&proposed_path_str, &source.current_path) {
        return source.build_item(
            item_ids,
            Some(proposed_path_str),
            Some(rendered),
            false,
            RenameReason::SamePath,
            RenameWriteAction::Noop,
        );
    }

    if !planning.claim_target(proposed_path_key.clone()) {
        return source.build_item(
            item_ids,
            Some(proposed_path_str),
            Some(rendered),
            true,
            RenameReason::CollisionWithinPlan,
            RenameWriteAction::Skip,
        );
    }

    source.build_item(
        item_ids,
        Some(proposed_path_str),
        Some(rendered),
        false,
        RenameReason::Move,
        RenameWriteAction::Move,
    )
}

#[expect(
    clippy::too_many_arguments,
    reason = "series rename planning needs the full title, template, and collision context together"
)]
pub(crate) fn build_series_rename_plan_items_from_media_files(
    title: &Title,
    use_season_folders: bool,
    mut collections: Vec<Collection>,
    episodes: Vec<Episode>,
    media_files: Vec<TitleMediaFile>,
    media_root: &str,
    folder_template: &str,
    season_folder_template: &str,
    specials_folder_template: &str,
    template: &str,
    missing_metadata_policy: &RenameMissingMetadataPolicy,
    quality_profile_names: &RenameQualityProfileNames,
    planning: &mut RenamePlanningState,
) -> Vec<RenamePlanItem> {
    collections.sort_by(|left, right| left.id.cmp(&right.id));

    let collections_by_id = collections
        .iter()
        .cloned()
        .map(|collection| (collection.id.clone(), collection))
        .collect::<HashMap<_, _>>();
    let episodes_by_id = episodes
        .into_iter()
        .map(|episode| (episode.id.clone(), episode))
        .collect::<HashMap<_, _>>();

    // Main files claim their names first, so a file kept for an added quality
    // profile never takes a main file's name when the template does not tell
    // the two apart.
    let mut grouped_files = group_title_media_files(media_files);
    grouped_files.sort_by(|left, right| {
        left.file
            .profile_slot
            .cmp(&right.file.profile_slot)
            .then_with(|| left.file.file_path.cmp(&right.file.file_path))
            .then_with(|| left.file.id.cmp(&right.file.id))
    });

    // A file's destination can be where another episode's file sits today:
    // under a layout, after a numbering switch in either direction, or when
    // names swap. The move waits on that file when it moves away; otherwise
    // that file's episodes are recorded beside the skip so the collision can
    // be shown.
    let source_episode_ids = grouped_files
        .iter()
        .map(|source| source.episode_ids.clone())
        .collect::<Vec<_>>();

    let mut items = grouped_files
        .into_iter()
        .map(|source| {
            build_series_media_file_rename_plan_item(
                title,
                use_season_folders,
                &collections,
                &collections_by_id,
                &episodes_by_id,
                source,
                media_root,
                folder_template,
                season_folder_template,
                specials_folder_template,
                template,
                missing_metadata_policy,
                quality_profile_names,
                planning,
            )
        })
        .collect::<Vec<_>>();
    mark_episode_destination_collisions(&mut items, &source_episode_ids);
    items
}

/// Resolve each move whose destination is the current path of another file in
/// the same title's plan. When that occupant itself moves elsewhere, the move
/// waits for it: it records the occupant in `moves_after`, and the plan is
/// reordered so every occupant comes before the moves that wait on it. When
/// the occupant stays, is skipped, or the moves form a cycle, the move is
/// skipped with the episodes of both files. The disk never overwrites, so a
/// destination still taken at apply fails on its own.
fn mark_episode_destination_collisions(
    items: &mut Vec<RenamePlanItem>,
    episode_ids: &[Vec<String>],
) {
    let current_paths = items
        .iter()
        .enumerate()
        .map(|(index, item)| (rename_planning_path_key(&item.current_path), index))
        .collect::<HashMap<_, _>>();
    let occupants = items
        .iter()
        .enumerate()
        .map(|(index, item)| {
            if item.write_action != RenameWriteAction::Move {
                return None;
            }
            let proposed = item.proposed_path.as_deref()?;
            current_paths
                .get(&rename_planning_path_key(proposed))
                .copied()
                .filter(|&occupant| occupant != index)
        })
        .collect::<Vec<_>>();
    if occupants.iter().all(Option::is_none) {
        return;
    }

    let moves = resolve_chained_moves(items, &occupants);
    for (index, occupant) in occupants.iter().enumerate() {
        let Some(occupant) = *occupant else {
            continue;
        };
        if moves[index] {
            items[index].moves_after = Some(items[occupant].current_path.clone());
            continue;
        }
        let collision = RenameEpisodeCollision {
            episode_ids: episode_ids.get(index).cloned().unwrap_or_default(),
            occupant_episode_ids: episode_ids.get(occupant).cloned().unwrap_or_default(),
        };
        skip_for_episode_collision(&mut items[index], collision);
    }

    order_occupants_first(items, &occupants);
}

fn skip_for_episode_collision(item: &mut RenamePlanItem, collision: RenameEpisodeCollision) {
    item.collision = true;
    item.reason_code = RenameReason::CollisionWithOtherEpisode.into();
    item.write_action = RenameWriteAction::Skip;
    item.episode_collision = Some(collision);
    item.moves_after = None;
}

fn episode_ids_by_media_file(media_files: &[TitleMediaFile]) -> HashMap<String, Vec<String>> {
    let mut episode_ids = HashMap::<String, Vec<String>>::new();
    for file in media_files {
        let ids = episode_ids.entry(file.id.clone()).or_default();
        if let Some(episode_id) = file.episode_id.as_ref()
            && !ids.contains(episode_id)
        {
            ids.push(episode_id.clone());
        }
    }
    episode_ids
}

/// Re-check every move that waits on an occupant once the later planning
/// steps have run: an occupant those steps refused no longer moves, so the
/// moves waiting on it are skipped as a collision too. Occupants precede the
/// moves that wait on them, so one forward pass settles whole chains.
fn settle_chained_moves(
    items: &mut [RenamePlanItem],
    episode_ids_by_file: &HashMap<String, Vec<String>>,
) {
    if items.iter().all(|item| item.moves_after.is_none()) {
        return;
    }
    let positions = items
        .iter()
        .enumerate()
        .map(|(index, item)| (item.current_path.clone(), index))
        .collect::<HashMap<_, _>>();
    for index in 0..items.len() {
        let Some(occupant_path) = items[index].moves_after.clone() else {
            continue;
        };
        if items[index].write_action != RenameWriteAction::Move {
            items[index].moves_after = None;
            continue;
        }
        let occupant = positions.get(&occupant_path).copied();
        if occupant.is_some_and(|occupant| {
            occupant < index && items[occupant].write_action == RenameWriteAction::Move
        }) {
            continue;
        }
        let episodes_of = |item: Option<&RenamePlanItem>| {
            item.and_then(|item| item.media_file_id.as_ref())
                .and_then(|file_id| episode_ids_by_file.get(file_id))
                .cloned()
                .unwrap_or_default()
        };
        let collision = RenameEpisodeCollision {
            episode_ids: episodes_of(Some(&items[index])),
            occupant_episode_ids: episodes_of(occupant.map(|occupant| &items[occupant])),
        };
        skip_for_episode_collision(&mut items[index], collision);
    }
}

/// Whether each item will move: a move with no occupant does, and a move
/// whose occupant moves does too. An occupant that stays, and every member of
/// a cycle, blocks the moves that wait on it. Each item is walked once.
fn resolve_chained_moves(items: &[RenamePlanItem], occupants: &[Option<usize>]) -> Vec<bool> {
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum State {
        Unknown,
        Visiting,
        Done(bool),
    }
    let mut states = vec![State::Unknown; items.len()];
    let mut stack = Vec::new();
    for start in 0..items.len() {
        let mut current = start;
        let outcome = loop {
            match states[current] {
                State::Done(outcome) => break outcome,
                // Back at a move already on this walk: every move from there
                // on is in the cycle and none of them can go first.
                State::Visiting => break false,
                State::Unknown => {}
            }
            if items[current].write_action != RenameWriteAction::Move {
                states[current] = State::Done(false);
                break false;
            }
            states[current] = State::Visiting;
            stack.push(current);
            match occupants[current] {
                Some(occupant) => current = occupant,
                None => break true,
            }
        };
        // The last move on the walk is free when it has no occupant; every
        // move before it follows the outcome of the one it waits on.
        let mut next_outcome = outcome;
        while let Some(index) = stack.pop() {
            let outcome = if occupants[index].is_none() {
                true
            } else {
                next_outcome
            };
            states[index] = State::Done(outcome);
            next_outcome = outcome;
        }
    }
    states
        .into_iter()
        .map(|state| matches!(state, State::Done(true)))
        .collect()
}

/// Reorder the plan so each occupant comes before the move that waits on it,
/// keeping every other item where it was relative to the rest.
fn order_occupants_first(items: &mut Vec<RenamePlanItem>, occupants: &[Option<usize>]) {
    let waits_on = |index: usize, items: &[RenamePlanItem]| {
        items[index]
            .moves_after
            .is_some()
            .then(|| occupants[index])
            .flatten()
    };
    let mut emitted = vec![false; items.len()];
    let mut order = Vec::with_capacity(items.len());
    let mut chain = Vec::new();
    for start in 0..items.len() {
        let mut current = Some(start);
        while let Some(index) = current {
            if emitted[index] {
                break;
            }
            emitted[index] = true;
            chain.push(index);
            current = waits_on(index, items);
        }
        order.extend(chain.drain(..).rev());
    }
    let mut slots = std::mem::take(items)
        .into_iter()
        .map(Some)
        .collect::<Vec<_>>();
    items.extend(order.into_iter().filter_map(|index| slots[index].take()));
}

fn group_title_media_files(media_files: Vec<TitleMediaFile>) -> Vec<GroupedTitleMediaFile> {
    let mut grouped: Vec<GroupedTitleMediaFile> = Vec::new();
    let mut indexes: HashMap<String, usize> = HashMap::new();

    for media_file in media_files {
        if let Some(index) = indexes.get(&media_file.id).copied() {
            if let Some(episode_id) = media_file.episode_id.as_ref()
                && !grouped[index]
                    .episode_ids
                    .iter()
                    .any(|value| value == episode_id)
            {
                grouped[index].episode_ids.push(episode_id.clone());
            }
            continue;
        }

        let episode_ids = media_file
            .episode_id
            .clone()
            .into_iter()
            .collect::<Vec<_>>();
        indexes.insert(media_file.id.clone(), grouped.len());
        grouped.push(GroupedTitleMediaFile {
            file: media_file,
            episode_ids,
        });
    }

    grouped
}

#[expect(
    clippy::too_many_arguments,
    reason = "single-file rename planning combines media, collection, and collision context in one decision point"
)]
fn build_series_media_file_rename_plan_item(
    title: &Title,
    use_season_folders: bool,
    collections: &[Collection],
    collections_by_id: &HashMap<String, Collection>,
    episodes_by_id: &HashMap<String, Episode>,
    source: GroupedTitleMediaFile,
    media_root: &str,
    folder_template: &str,
    season_folder_template: &str,
    specials_folder_template: &str,
    template: &str,
    missing_metadata_policy: &RenameMissingMetadataPolicy,
    quality_profile_names: &RenameQualityProfileNames,
    planning: &mut RenamePlanningState,
) -> RenamePlanItem {
    let source_item_ids = RenamePlanItemIds {
        collection_id: None,
        media_file_id: Some(source.file.id.clone()),
        series_movie_link_ids: source.file.series_movie_link_ids.clone(),
    };
    let kept_name = source
        .episode_ids
        .iter()
        .filter_map(|id| episodes_by_id.get(id))
        .find_map(|episode| {
            if !episode.episode_type.is_known() {
                Some(RenameReason::EpisodeTypeUnknown)
            } else if episode.is_outside_episode_order() {
                Some(RenameReason::EpisodeOutsideOrder)
            } else {
                None
            }
        });
    if let Some(reason) = kept_name {
        return rename_plan_item(
            source_item_ids,
            source.file.file_path.clone(),
            None,
            None,
            false,
            reason,
            RenameWriteAction::Skip,
            u64::try_from(source.file.size_bytes).ok(),
            None,
        );
    }
    let source_file = match prepare_rename_plan_source(
        source_item_ids.clone(),
        Some(source.file.file_path.clone()),
        u64::try_from(source.file.size_bytes).ok(),
        Some(&source.file),
    ) {
        Ok(source_file) => source_file,
        Err(item) => return *item,
    };

    let (rename_metadata, item_ids, rendered) = match render_series_media_file_name(
        title,
        collections,
        collections_by_id,
        episodes_by_id,
        &source,
        &source_file,
        source_item_ids,
        template,
        missing_metadata_policy,
        quality_profile_names,
    ) {
        Ok(rendered) => rendered,
        Err(item) => return *item,
    };
    let target_parent = episode_parent_path_for_renamed_file(
        title,
        use_season_folders,
        &source_file.current_file,
        media_root,
        folder_template,
        rename_metadata.season.parse::<u32>().ok(),
        Some(rename_metadata.season_name.as_str()).filter(|name| !name.is_empty()),
        season_folder_template,
        specials_folder_template,
    );

    finalize_rename_plan_item(&source_file, item_ids, target_parent, rendered, planning)
}

/// The file name rename renders for `source`: the numbers of its episodes
/// (their layout's under Community numbering), the file's media facts, and
/// the template. Returns the numbering it used and the plan item ids beside
/// the name, or the skipped item when the template renders nothing.
#[expect(
    clippy::too_many_arguments,
    reason = "naming one file combines its episodes, collections, media facts and template in one step"
)]
fn render_series_media_file_name(
    title: &Title,
    collections: &[Collection],
    collections_by_id: &HashMap<String, Collection>,
    episodes_by_id: &HashMap<String, Episode>,
    source: &GroupedTitleMediaFile,
    source_file: &RenamePlanSource,
    source_item_ids: RenamePlanItemIds,
    template: &str,
    missing_metadata_policy: &RenameMissingMetadataPolicy,
    quality_profile_names: &RenameQualityProfileNames,
) -> Result<(ResolvedSeriesRenameMetadata, RenamePlanItemIds, String), Box<RenamePlanItem>> {
    let current_stem = source_file
        .current_file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let parsed = parse_release_metadata(current_stem);
    let rename_metadata = resolve_series_rename_metadata(
        collections,
        collections_by_id,
        episodes_by_id,
        source,
        &parsed,
        title.options.effective_library_numbering(),
    );
    let mut tokens = series_media_file_rename_tokens(
        title,
        &source.file,
        &parsed,
        &source_file.extension,
        &rename_metadata,
    );
    tokens.insert(
        QUALITY_PROFILE_RENAME_TOKEN.to_string(),
        rename_quality_profile_token(&source.file.profile_slot, quality_profile_names),
    );
    let title_token = tokens.get("title").cloned().unwrap_or_default();

    let item_ids = RenamePlanItemIds {
        collection_id: rename_metadata.collection_id.clone(),
        media_file_id: source_item_ids.media_file_id,
        series_movie_link_ids: source_item_ids.series_movie_link_ids,
    };
    let rendered = resolve_rendered_rename_filename(
        source_file,
        item_ids.clone(),
        template,
        &tokens,
        &title_token,
        missing_metadata_policy,
    )?;
    Ok((rename_metadata, item_ids, rendered))
}

/// The name a rename gives `media_file` once it is linked to exactly
/// `episodes`, rendered by the same steps as a rename plan, so a rename right
/// after changes nothing. `quality_profile_names` names the title's added
/// quality profiles. `None` when the file has no path or the template renders
/// no name.
pub(crate) fn series_file_name_for_episodes(
    title: &Title,
    media_file: &TitleMediaFile,
    episodes: &[Episode],
    collections_by_id: &HashMap<String, Collection>,
    template: &str,
    quality_profile_names: &RenameQualityProfileNames,
) -> Option<String> {
    let source = GroupedTitleMediaFile {
        file: media_file.clone(),
        episode_ids: episodes.iter().map(|episode| episode.id.clone()).collect(),
    };
    let episodes_by_id = episodes
        .iter()
        .map(|episode| (episode.id.clone(), episode.clone()))
        .collect::<HashMap<_, _>>();
    let item_ids = RenamePlanItemIds {
        collection_id: None,
        media_file_id: Some(media_file.id.clone()),
        series_movie_link_ids: Vec::new(),
    };
    let source_file = prepare_rename_plan_source(
        item_ids.clone(),
        Some(media_file.file_path.clone()),
        u64::try_from(media_file.size_bytes).ok(),
        Some(media_file),
    )
    .ok()?;
    render_series_media_file_name(
        title,
        &[],
        collections_by_id,
        &episodes_by_id,
        &source,
        &source_file,
        item_ids,
        template,
        &RenameMissingMetadataPolicy::Skip,
        quality_profile_names,
    )
    .ok()
    .map(|(_, _, name)| name)
}

fn series_media_file_rename_tokens(
    title: &Title,
    media_file: &TitleMediaFile,
    parsed: &ParsedReleaseMetadata,
    extension: &str,
    rename_metadata: &ResolvedSeriesRenameMetadata,
) -> BTreeMap<String, String> {
    let (mut tokens, _) = title_rename_tokens(
        title,
        Some(RenameMediaEvidence::from_media_file(media_file)),
        parsed,
        extension,
    );
    insert_series_rename_tokens(
        &mut tokens,
        SeriesRenameNumbering {
            season: &rename_metadata.season,
            season_order: &rename_metadata.season_order,
            episode: &rename_metadata.episode,
            absolute_episode: &rename_metadata.absolute_episode,
            episode_title: &rename_metadata.episode_title,
            season_name: &rename_metadata.season_name,
        },
    );
    tokens
}

fn resolve_series_rename_metadata(
    _collections: &[Collection],
    collections_by_id: &HashMap<String, Collection>,
    episodes_by_id: &HashMap<String, Episode>,
    source: &GroupedTitleMediaFile,
    parsed: &ParsedReleaseMetadata,
    numbering: scryer_domain::LibraryNumbering,
) -> ResolvedSeriesRenameMetadata {
    let linked_episodes =
        select_sorted_episodes(&source.episode_ids, episodes_by_id, collections_by_id);
    if let Some(placement) = scryer_domain::layout_placement(numbering, &linked_episodes) {
        // The layout season is the file's season and its order alike, so a
        // template on either token places the file in the layout season.
        let season = placement.season_number.to_string();
        let episode = layout_episode_token(&placement);
        return ResolvedSeriesRenameMetadata {
            collection_id: None,
            season_order: season.clone(),
            absolute_episode: format_number_token(
                collect_absolute_episode_numbers(&linked_episodes),
                3,
                true,
            )
            .or_else(|| {
                parsed
                    .episode
                    .as_ref()
                    .and_then(parsed_absolute_episode_token)
            })
            .unwrap_or_else(|| episode.clone()),
            episode_title: join_episode_titles(&linked_episodes).unwrap_or_default(),
            season_name: placement.season_name.unwrap_or_default().to_string(),
            season,
            episode,
        };
    }
    if let Some(primary_episode) = linked_episodes.first().copied() {
        let collection = primary_episode
            .collection_id
            .as_deref()
            .and_then(|collection_id| collections_by_id.get(collection_id));
        let parsed_episode = parsed.episode.as_ref();
        let season = non_empty_owned(primary_episode.season_number.clone())
            .or_else(|| collection.and_then(|value| non_empty_string(&value.collection_index)))
            .or_else(|| {
                parsed_episode
                    .and_then(|value| value.season)
                    .map(|value| value.to_string())
            })
            .unwrap_or_default();
        let span = linked_episode_span_tokens(&linked_episodes);
        let episode = span
            .episode
            .or_else(|| non_empty_owned(primary_episode.episode_number.clone()))
            .or_else(|| parsed_episode.and_then(parsed_episode_token))
            .unwrap_or_default();

        return ResolvedSeriesRenameMetadata {
            collection_id: None,
            season_order: collection
                .and_then(|value| non_empty_owned(value.narrative_order.clone()))
                .or_else(|| collection.and_then(|value| non_empty_string(&value.collection_index)))
                .or_else(|| non_empty_owned(primary_episode.season_number.clone()))
                .unwrap_or_else(|| season.clone()),
            absolute_episode: span
                .absolute_episode
                .or_else(|| {
                    normalize_absolute_episode_token(primary_episode.absolute_number.clone())
                })
                .or_else(|| parsed_episode.and_then(parsed_absolute_episode_token))
                .unwrap_or_else(|| episode.clone()),
            episode_title: span.episode_title.unwrap_or_default(),
            season_name: String::new(),
            season,
            episode,
        };
    }

    let parsed_episode = parsed.episode.as_ref();
    let season = parsed_episode
        .and_then(|value| value.season)
        .map(|value| value.to_string())
        .unwrap_or_default();
    let episode = parsed_episode
        .and_then(parsed_episode_token)
        .unwrap_or_default();

    ResolvedSeriesRenameMetadata {
        collection_id: None,
        season_order: if season.is_empty() {
            String::new()
        } else {
            season.clone()
        },
        absolute_episode: parsed_episode
            .and_then(parsed_absolute_episode_token)
            .unwrap_or_else(|| episode.clone()),
        episode_title: String::new(),
        season_name: String::new(),
        season,
        episode,
    }
}

fn select_sorted_episodes<'a>(
    episode_ids: &[String],
    episodes_by_id: &'a HashMap<String, Episode>,
    collections_by_id: &HashMap<String, Collection>,
) -> Vec<&'a Episode> {
    let mut episodes = episode_ids
        .iter()
        .filter_map(|episode_id| episodes_by_id.get(episode_id))
        .collect::<Vec<_>>();
    episodes.sort_by_key(|episode| episode_sort_key(episode, collections_by_id));
    episodes
}

/// The numbering tokens a file linked to several catalog episodes is named
/// with: the episode and absolute numbers as a range (`01-02`) and the
/// episode titles joined. A field is `None` when no linked episode carries
/// that value, and the caller keeps its own fallback.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct LinkedEpisodeSpanTokens {
    pub(crate) episode: Option<String>,
    pub(crate) absolute_episode: Option<String>,
    pub(crate) episode_title: Option<String>,
}

/// The span tokens of episodes already in rename order.
fn linked_episode_span_tokens(episodes: &[&Episode]) -> LinkedEpisodeSpanTokens {
    LinkedEpisodeSpanTokens {
        episode: format_number_token(collect_episode_numbers(episodes), 2, false),
        absolute_episode: format_number_token(collect_absolute_episode_numbers(episodes), 3, true),
        episode_title: join_episode_titles(episodes),
    }
}

/// The collections `episodes` must be ordered by to match rename, by id.
///
/// Rename orders a file's episodes by their collections' narrative order
/// first, which only tells episodes apart when they sit in different
/// collections. This reads those collections in one statement, and reads
/// nothing for one episode or episodes that share a collection.
pub(crate) async fn multi_episode_rename_collections(
    app: &AppUseCase,
    episodes: &[Episode],
) -> AppResult<HashMap<String, Collection>> {
    let collection_ids = episodes
        .iter()
        .filter_map(|episode| episode.collection_id.clone())
        .collect::<BTreeSet<_>>();
    if episodes.len() < 2 || collection_ids.len() < 2 {
        return Ok(HashMap::new());
    }
    let collection_ids = collection_ids.into_iter().collect::<Vec<_>>();
    Ok(app
        .services
        .catalog
        .shows
        .get_collections_by_ids(&collection_ids)
        .await?
        .into_iter()
        .map(|collection| (collection.id.clone(), collection))
        .collect())
}

/// The span tokens rename gives a file linked to every one of `episodes`, for
/// an import that places one file for several episodes, ordered by
/// `collections_by_id` the way rename orders them. `None` for one episode or
/// none: a single-episode file keeps the tokens of that episode.
pub(crate) fn multi_episode_rename_tokens(
    episodes: &[Episode],
    collections_by_id: &HashMap<String, Collection>,
) -> Option<LinkedEpisodeSpanTokens> {
    if episodes.len() < 2 {
        return None;
    }
    let episodes_by_id = episodes
        .iter()
        .map(|episode| (episode.id.clone(), episode.clone()))
        .collect::<HashMap<_, _>>();
    let episode_ids = episodes
        .iter()
        .map(|episode| episode.id.clone())
        .collect::<Vec<_>>();
    let sorted = select_sorted_episodes(&episode_ids, &episodes_by_id, collections_by_id);
    (sorted.len() > 1).then(|| linked_episode_span_tokens(&sorted))
}

fn collect_episode_numbers(episodes: &[&Episode]) -> Vec<u32> {
    episodes
        .iter()
        .filter_map(|episode| parse_sort_number(episode.episode_number.as_deref()))
        .collect()
}

fn collect_absolute_episode_numbers(episodes: &[&Episode]) -> Vec<u32> {
    episodes
        .iter()
        .filter_map(|episode| parse_sort_number(episode.absolute_number.as_deref()))
        .collect()
}

fn join_episode_titles(episodes: &[&Episode]) -> Option<String> {
    let mut seen = HashSet::new();
    let mut titles = Vec::new();

    for episode in episodes {
        let Some(title) = episode
            .title
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            continue;
        };

        let normalized = title.to_ascii_lowercase();
        if seen.insert(normalized) {
            titles.push(title.to_string());
        }
    }

    if titles.is_empty() {
        None
    } else {
        Some(titles.join(" + "))
    }
}

/// The `{episode}` token of a file placed by the library layout: its layout
/// episode numbers, rendered the way rename renders official ones.
pub(crate) fn layout_episode_token(placement: &scryer_domain::LayoutPlacement<'_>) -> String {
    format_number_token(placement.episode_numbers.clone(), 2, false).unwrap_or_default()
}

fn format_number_token(mut numbers: Vec<u32>, width: usize, pad_single: bool) -> Option<String> {
    if numbers.is_empty() {
        return None;
    }

    numbers.sort_unstable();
    numbers.dedup();

    if numbers.len() == 1 {
        let value = numbers[0];
        return Some(if pad_single {
            format!("{value:0width$}")
        } else {
            value.to_string()
        });
    }

    Some(
        numbers
            .into_iter()
            .map(|value| format!("{value:0width$}"))
            .collect::<Vec<_>>()
            .join("-"),
    )
}

fn parsed_episode_token(parsed_episode: &ParsedEpisodeMetadata) -> Option<String> {
    if !parsed_episode.episode_numbers.is_empty() {
        format_number_token(parsed_episode.episode_numbers.clone(), 2, false)
    } else {
        parsed_episode
            .first_episode()
            .map(|value| value.to_string())
    }
}

fn parsed_absolute_episode_token(parsed_episode: &ParsedEpisodeMetadata) -> Option<String> {
    if !parsed_episode.absolute_episode_numbers.is_empty() {
        format_number_token(parsed_episode.absolute_episode_numbers.clone(), 3, true)
    } else {
        parsed_episode
            .absolute_episode
            .map(|value| format!("{value:03}"))
    }
}

fn episode_sort_key(
    episode: &Episode,
    collections_by_id: &HashMap<String, Collection>,
) -> (u32, u32, u32, u32, String) {
    let collection = episode
        .collection_id
        .as_deref()
        .and_then(|collection_id| collections_by_id.get(collection_id));

    (
        collection
            .and_then(|value| {
                parse_sort_number(
                    value
                        .narrative_order
                        .as_deref()
                        .or(Some(value.collection_index.as_str())),
                )
            })
            .unwrap_or(u32::MAX),
        parse_sort_number(episode.season_number.as_deref()).unwrap_or(u32::MAX),
        parse_sort_number(episode.episode_number.as_deref()).unwrap_or(u32::MAX),
        parse_sort_number(episode.absolute_number.as_deref()).unwrap_or(u32::MAX),
        episode.id.clone(),
    )
}

fn parse_sort_number(value: Option<&str>) -> Option<u32> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u32>().ok())
}

fn non_empty_owned(value: Option<String>) -> Option<String> {
    value.filter(|value| !value.trim().is_empty())
}

/// Absolute episode numbers render zero-padded to three digits in every pass,
/// matching the names existing libraries already hold.
pub(crate) fn normalize_absolute_episode_token(value: Option<String>) -> Option<String> {
    non_empty_owned(value).map(|value| match value.parse::<u32>() {
        Ok(number) => format!("{number:03}"),
        Err(_) => value,
    })
}

fn non_empty_string(value: &str) -> Option<String> {
    if value.trim().is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

pub(crate) fn build_rename_plan_from_items(
    facet: MediaFacet,
    title_id: Option<String>,
    template: String,
    collision_policy: RenameCollisionPolicy,
    missing_metadata_policy: RenameMissingMetadataPolicy,
    items: Vec<RenamePlanItem>,
) -> Result<RenamePlan, crate::helpers::IdentityEncodeError> {
    let total = items.len();
    let renamable = items
        .iter()
        .filter(|item| matches!(item.write_action, RenameWriteAction::Move))
        .count();
    let noop = items
        .iter()
        .filter(|item| matches!(item.write_action, RenameWriteAction::Noop))
        .count();
    let conflicts = items.iter().filter(|item| item.collision).count();
    let errors = items
        .iter()
        .filter(|item| matches!(item.write_action, RenameWriteAction::Error))
        .count();

    let fingerprint = build_rename_plan_fingerprint(
        &items,
        &template,
        &collision_policy,
        &missing_metadata_policy,
    )?;

    Ok(RenamePlan {
        facet,
        title_id,
        template,
        collision_policy,
        missing_metadata_policy,
        fingerprint,
        total,
        renamable,
        noop,
        conflicts,
        errors,
        items,
        title_folders: Vec::new(),
        folder_repairs: Vec::new(),
        naming_context: Vec::new(),
        layout_checks: Vec::new(),
    })
}

fn build_movie_rename_plan_item(
    title: &Title,
    collection: &Collection,
    media_file: Option<&TitleMediaFile>,
    options: &mut MovieRenamePlanOptions<'_>,
) -> RenamePlanItem {
    let item_ids = RenamePlanItemIds {
        collection_id: Some(collection.id.clone()),
        media_file_id: media_file.map(|media_file| media_file.id.clone()),
        series_movie_link_ids: Vec::new(),
    };
    let source_file = match prepare_rename_plan_source(
        item_ids.clone(),
        collection.ordered_path.clone(),
        media_file.and_then(|media_file| u64::try_from(media_file.size_bytes).ok()),
        media_file,
    ) {
        Ok(source_file) => source_file,
        Err(item) => return *item,
    };
    let current_stem = source_file
        .current_file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default();
    let parsed = parse_release_metadata(current_stem);
    let (title_token, _) = split_title_and_year_hint(&title.name);
    let (mut tokens, edition) = title_rename_tokens(
        title,
        media_file.map(RenameMediaEvidence::from_media_file),
        &parsed,
        &source_file.extension,
    );
    if tokens.get("quality").is_none_or(String::is_empty) {
        tokens.insert(
            "quality".to_string(),
            collection
                .label
                .clone()
                .or(parsed.quality.clone())
                .unwrap_or_default(),
        );
    }
    tokens.insert("edition".to_string(), edition);
    tokens.insert(
        QUALITY_PROFILE_RENAME_TOKEN.to_string(),
        media_file
            .map(|media_file| {
                rename_quality_profile_token(
                    &media_file.profile_slot,
                    options.quality_profile_names,
                )
            })
            .unwrap_or_default(),
    );
    let rendered = match resolve_rendered_rename_filename(
        &source_file,
        item_ids.clone(),
        options.template,
        &tokens,
        &title_token,
        options.missing_metadata_policy,
    ) {
        Ok(rendered) => rendered,
        Err(item) => return *item,
    };
    let target_parent = title_folder_path_for_renamed_file(
        title,
        &source_file.current_file,
        options.media_root,
        options.folder_template,
    );

    finalize_rename_plan_item(
        &source_file,
        item_ids,
        target_parent,
        rendered,
        options.planning,
    )
}

pub(crate) fn split_title_and_year_hint(raw_title: &str) -> (String, Option<String>) {
    let trimmed = raw_title.trim();
    for (open, close) in [('(', ')'), ('[', ']')] {
        if let Some(close_pos) = trimmed.rfind(close)
            && let Some(open_pos) = trimmed[..close_pos].rfind(open)
        {
            let candidate = trimmed[open_pos + 1..close_pos].trim();
            if candidate.len() == 4 && candidate.chars().all(|value| value.is_ascii_digit()) {
                let title = trimmed[..open_pos].trim().to_string();
                if !title.is_empty() {
                    return (title, Some(candidate.to_string()));
                }
            }
        }
    }

    (trimmed.to_string(), None)
}

enum RenameTemplateTokenFilter {
    Space(String),
    Truncate(usize),
}

struct RenameTemplateTokenSpec {
    name: String,
    pad_width: Option<usize>,
    filters: Vec<RenameTemplateTokenFilter>,
}

fn resolve_template_token(tokens: &BTreeMap<String, String>, token_spec: &str) -> String {
    let Some(spec) = parse_rename_template_token_spec(token_spec) else {
        return String::new();
    };
    let raw = tokens.get(&spec.name).cloned().unwrap_or_default();
    let mut rendered = match spec.pad_width {
        Some(width) if width > 0 => {
            if raw.chars().all(|c| c.is_ascii_digit()) && !raw.is_empty() {
                format!("{:0>width$}", raw, width = width)
            } else {
                raw
            }
        }
        _ => raw,
    };

    for filter in spec.filters {
        match filter {
            RenameTemplateTokenFilter::Space(replacement) => {
                rendered = replace_token_whitespace(&rendered, &replacement);
            }
            RenameTemplateTokenFilter::Truncate(limit) => {
                rendered = truncate_token_chars(&rendered, limit);
            }
        }
    }

    rendered
}

fn parse_rename_template_token_spec(token_spec: &str) -> Option<RenameTemplateTokenSpec> {
    let mut parts = token_spec.split('|');
    let token_core = parts.next().unwrap_or("").trim();
    if token_core.is_empty() {
        return None;
    }
    let (name, pad_width) = match token_core.split_once(':') {
        Some((n, fmt)) => {
            let fmt = fmt.trim();
            if fmt.is_empty() || !fmt.chars().all(|ch| ch.is_ascii_digit()) {
                return None;
            }
            let pad_width = fmt.parse::<usize>().ok()?;
            if pad_width > MAX_RENAME_TEMPLATE_PADDING_WIDTH {
                return None;
            }
            (n.trim().to_lowercase(), Some(pad_width))
        }
        None => (token_core.trim().to_lowercase(), None),
    };
    if name.is_empty() {
        return None;
    }
    let mut filters = Vec::new();
    for filter_spec in parts {
        filters.push(parse_rename_template_token_filter(filter_spec)?);
    }

    Some(RenameTemplateTokenSpec {
        name,
        pad_width,
        filters,
    })
}

fn parse_rename_template_token_filter(filter_spec: &str) -> Option<RenameTemplateTokenFilter> {
    let filter_spec = filter_spec.trim();
    if let Some(replacement) = filter_spec.strip_prefix("space:") {
        return match replacement {
            "_" | "." | "-" | "" => Some(RenameTemplateTokenFilter::Space(replacement.to_string())),
            _ => None,
        };
    }

    let raw_limit = filter_spec.strip_prefix("truncate:")?;
    if !raw_limit.chars().all(|ch| ch.is_ascii_digit()) {
        return None;
    }
    let limit = raw_limit.parse::<usize>().ok()?;
    (limit > 0).then_some(RenameTemplateTokenFilter::Truncate(limit))
}

fn replace_token_whitespace(value: &str, replacement: &str) -> String {
    let mut rendered = String::with_capacity(value.len());
    for ch in value.chars() {
        if ch.is_whitespace() {
            rendered.push_str(replacement);
        } else {
            rendered.push(ch);
        }
    }
    rendered
}

fn truncate_token_chars(value: &str, limit: usize) -> String {
    if value.chars().count() <= limit {
        return value.to_string();
    }
    value.chars().take(limit).collect()
}

pub fn sanitize_filesystem_component(raw: &str) -> String {
    let mut sanitized = String::with_capacity(raw.len());
    for ch in raw.chars() {
        if matches!(ch, '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*') || ch <= '\u{1f}' {
            sanitized.push(' ');
        } else {
            sanitized.push(ch);
        }
    }

    disarm_windows_reserved_device_name(&collapse_separators(&sanitized))
}

fn truncate_generated_filename_component(component: &str) -> String {
    truncate_generated_component(component, true)
}

fn truncate_generated_folder_component(component: &str) -> String {
    truncate_generated_component(component, false)
}

fn truncate_generated_component(component: &str, preserve_extension: bool) -> String {
    let budget =
        GENERATED_COMPONENT_MAX_BYTES.saturating_sub(GENERATED_COMPONENT_SUFFIX_RESERVE_BYTES);
    if component.len() <= budget {
        return component.to_string();
    }

    if preserve_extension {
        let path = Path::new(component);
        if let Some(extension) = path.extension().and_then(|value| value.to_str())
            && !extension.is_empty()
        {
            let extension_with_dot = format!(".{extension}");
            if extension_with_dot.len() < budget {
                let stem = path
                    .file_stem()
                    .and_then(|value| value.to_str())
                    .unwrap_or(component);
                let stem_budget = budget - extension_with_dot.len();
                let stem = trim_truncated_component_end(&truncate_utf8_bytes(stem, stem_budget));
                if !stem.is_empty() {
                    return disarm_windows_reserved_device_name(&format!(
                        "{stem}{extension_with_dot}"
                    ));
                }
            }
        }
    }

    let truncated = trim_truncated_component_end(&truncate_utf8_bytes(component, budget));
    if truncated.is_empty() {
        String::new()
    } else {
        disarm_windows_reserved_device_name(&truncated)
    }
}

pub(crate) fn truncate_utf8_bytes(value: &str, budget: usize) -> String {
    if value.len() <= budget {
        return value.to_string();
    }

    let mut end = 0usize;
    for (index, ch) in value.char_indices() {
        let next = index + ch.len_utf8();
        if next > budget {
            break;
        }
        end = next;
    }
    value[..end].to_string()
}

fn trim_truncated_component_end(value: &str) -> String {
    value
        .trim_end_matches(|ch: char| ch.is_whitespace() || matches!(ch, '.' | '-' | '_'))
        .to_string()
}

fn disarm_windows_reserved_device_name(component: &str) -> String {
    let Some((prefix_len, suffix_start)) = windows_reserved_device_name_bounds(component) else {
        return component.to_string();
    };

    let mut disarmed = String::with_capacity(component.len() + 1);
    disarmed.push_str(&component[..prefix_len]);
    disarmed.push('_');
    disarmed.push_str(&component[suffix_start..]);
    disarmed
}

fn windows_reserved_device_name_bounds(component: &str) -> Option<(usize, usize)> {
    const RESERVED_DEVICE_NAMES: &[&str] = &[
        "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7", "COM8",
        "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
    ];

    RESERVED_DEVICE_NAMES.iter().find_map(|reserved| {
        let prefix = component.get(..reserved.len())?;
        if !prefix.eq_ignore_ascii_case(reserved) {
            return None;
        }
        let suffix = &component[reserved.len()..];
        let Some(first) = suffix.chars().next() else {
            return Some((reserved.len(), reserved.len()));
        };
        if first == '.' {
            return Some((reserved.len(), reserved.len()));
        }
        if first == '-' || first.is_whitespace() {
            let separator_len = suffix
                .char_indices()
                .take_while(|(_, ch)| *ch == '-' || ch.is_whitespace())
                .map(|(index, ch)| index + ch.len_utf8())
                .last()
                .unwrap_or(first.len_utf8());
            return Some((reserved.len(), reserved.len() + separator_len));
        }
        None
    })
}

fn collapse_separators(raw: &str) -> String {
    let mut collapsed = String::with_capacity(raw.len());
    let mut previous: Option<char> = None;

    for ch in raw.chars() {
        let normalized = if ch.is_whitespace() { ' ' } else { ch };
        let is_separator = matches!(normalized, ' ' | '.' | '-' | '_');
        if is_separator && previous.is_some_and(|prev| prev == normalized) {
            continue;
        }
        collapsed.push(normalized);
        previous = Some(normalized);
    }

    collapsed
        .trim_matches(|value: char| value.is_whitespace() || matches!(value, '.' | '-' | '_'))
        .to_string()
}

#[path = "rename_overlap.rs"]
mod rename_overlap;

#[cfg(all(test, unit_test_group = "4"))]
#[path = "library_rename_tests.rs"]
mod library_rename_tests;

/// The library a plan's files belong to, for plans that do not name a title.
///
/// Every plan the API can produce today is scoped to one title, so this only
/// keeps the permission lookup honest if that ever changes.
async fn first_library_id_in_plan(app: &AppUseCase, preview: &RenamePlan) -> Option<String> {
    for item in &preview.items {
        let probe = RenameApplyItemResult {
            collection_id: item.collection_id.clone(),
            media_file_id: item.media_file_id.clone(),
            series_movie_link_ids: item.series_movie_link_ids.clone(),
            current_path: item.current_path.clone(),
            proposed_path: item.proposed_path.clone(),
            final_path: None,
            write_action: item.write_action.clone(),
            status: RenameApplyStatus::Skipped,
            reason_code: StoredRenameReason::parse(""),
            error_message: None,
        };
        if let Some(library_id) = app.library_id_for_rename_item(&probe).await {
            return Some(library_id);
        }
    }
    None
}

// ── Rename as a background job ───────────────────────────────────────────────
//
// Renaming walks every file of every selected title and moves them on disk, so
// it does not belong on a request. It runs as a job, and each title it touches
// is locked for the duration so a second rename cannot start moving the same
// files underneath the first.

#[derive(Clone, Debug)]
pub struct RenameTitlesJobAccepted {
    pub job_run: crate::JobRun,
    pub accepted_title_ids: Vec<String>,
}

/// Writes a job status as its stored text.
fn job_status_text<S: serde::Serializer>(
    status: &crate::JobRunStatus,
    serializer: S,
) -> Result<S::Ok, S::Error> {
    serializer.serialize_str(status.as_str())
}

/// Where a title rename job is, as its progress reports it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub(crate) enum TitleRenamePhase {
    /// Accepted; no title was started.
    Queued,
    /// Renaming title after title.
    Renaming,
    /// Stopped before every title was done.
    Cancelled,
    /// Every title was tried.
    Completed,
}

/// How often a running title rename job writes its progress row.
const TITLE_RENAME_PROGRESS_PERSIST_INTERVAL: std::time::Duration =
    std::time::Duration::from_secs(1);

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct TitleRenameProgress {
    #[serde(serialize_with = "job_status_text")]
    pub(crate) status: crate::JobRunStatus,
    pub(crate) phase: TitleRenamePhase,
    pub(crate) total: usize,
    pub(crate) processed: usize,
    pub(crate) succeeded: usize,
    pub(crate) failed: usize,
    pub(crate) files_renamed: usize,
    pub(crate) current_title: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleRenameSummary {
    total: usize,
    succeeded: usize,
    failed: usize,
    files_renamed: usize,
    failures: Vec<TitleRenameFailure>,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
struct TitleRenameFailure {
    title_id: String,
    message: String,
}

/// The guard key reserving one title against concurrent renames.
fn title_rename_guard_key(title_id: &str) -> String {
    format!("title-rename:{title_id}")
}

impl AppUseCase {
    /// Accepts a rename for the given titles and returns immediately.
    ///
    /// Every title is authorized and locked before the job starts, so a caller
    /// either gets the whole set reserved or a clear failure naming the title
    /// that is already being renamed.
    pub async fn start_rename_titles_job(
        &self,
        actor: &User,
        title_ids: &[String],
        facet: MediaFacet,
    ) -> AppResult<RenameTitlesJobAccepted> {
        if title_ids.is_empty() {
            return Err(AppError::validation_refused(
                crate::LibraryReason::TitleRequired,
                "at least one title is required for renaming",
            ));
        }
        if !self.resolve_rename_enabled(&facet).await? {
            return Err(AppError::validation_refused(
                crate::LibraryReason::RenamerDisabled,
                "renamer_disabled",
            ));
        }

        // One read for the whole request; each title is still checked in
        // request order, so the first refusal is the one reported.
        let distinct_ids = title_ids
            .iter()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .cloned()
            .collect::<Vec<_>>();
        let mut loaded = self
            .services
            .catalog
            .titles
            .get_by_ids(&distinct_ids)
            .await?
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>();
        let mut seen = HashSet::new();
        let mut permitted_libraries = HashSet::new();
        let mut titles = Vec::with_capacity(title_ids.len());
        for title_id in title_ids {
            if !seen.insert(title_id.clone()) {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::TitleIdRenameRequestDuplicated,
                    format!("duplicate title id in rename request: {title_id}"),
                ));
            }
            let title = loaded.remove(title_id).ok_or_else(|| {
                AppError::not_found_reason(
                    crate::CatalogReason::TitleNotFound,
                    format!("title {title_id}"),
                )
            })?;
            if !permitted_libraries.contains(&title.library_id) {
                self.require_library_permission(
                    actor,
                    &title.library_id,
                    scryer_domain::LibraryPermission::ManageTitles,
                )
                .await?;
                permitted_libraries.insert(title.library_id.clone());
            }
            if title.facet != facet {
                return Err(AppError::validation_refused(
                    crate::LibraryReason::RequestedFacetDoesNotMatchTitleFacet,
                    "requested facet does not match title facet",
                ));
            }
            titles.push(title);
        }

        // Hold a guard per title for the life of the job. Acquiring them all up
        // front means a partially reserved set never starts moving files.
        let mut guards = Vec::with_capacity(titles.len());
        for title in &titles {
            let guard = self
                .runtime
                .jobs
                .interactive_operation_guards
                .try_acquire(&title_rename_guard_key(&title.id))
                .await
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::LibraryReason::RenameAlreadyRunning,
                        format!("a rename is already running for {}", title.name),
                    )
                })?;
            guards.push(guard);
        }

        let accepted_title_ids = titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>();
        let actor_event = crate::domain_events::DomainEventActor::from(actor);
        // Cancellable between titles: a title's rename finishes before the
        // cancel is seen, and later titles are left as they are.
        let handle = self
            .register_job_run(
                crate::JobRunRegistration::new(
                    crate::JobKey::TitleRename,
                    crate::JobTriggerSource::Manual,
                    actor_event.clone(),
                )
                .operation_type(format!("title_rename:{}", accepted_title_ids.len()))
                .owner(Some(actor.id.clone()))
                .progress_json(
                    scryer_codec::json::to_string(&TitleRenameProgress {
                        status: crate::JobRunStatus::Running,
                        phase: TitleRenamePhase::Queued,
                        total: accepted_title_ids.len(),
                        processed: 0,
                        succeeded: 0,
                        failed: 0,
                        files_renamed: 0,
                        current_title: None,
                    })
                    .ok(),
                )
                .cancellable(),
            )
            .await?;
        let run_payload = self.registered_run_payload(&handle).await;

        let app = self.clone();
        let job_actor = actor.clone();
        tokio::spawn(async move {
            app.run_rename_titles_job(handle, job_actor, actor_event, titles, guards)
                .await;
        });

        Ok(RenameTitlesJobAccepted {
            job_run: run_payload,
            accepted_title_ids,
        })
    }

    async fn run_rename_titles_job(
        &self,
        handle: crate::JobRunHandle,
        actor: User,
        actor_event: crate::domain_events::DomainEventActor,
        titles: Vec<Title>,
        _guards: Vec<tokio::sync::OwnedMutexGuard<()>>,
    ) {
        let mut run = handle.record().clone();
        let cancel = handle.cancellation();
        let total = titles.len();
        let mut succeeded = 0usize;
        let mut files_renamed = 0usize;
        let mut failures = Vec::new();
        let mut progress_persisted_at: Option<std::time::Instant> = None;
        // The folder-overlap guard's facts, shared by this job's titles and
        // dropped with the job.
        let overlap_context = std::sync::Arc::new(rename_overlap::RenameOverlapContext::default());

        for (index, title) in titles.iter().enumerate() {
            if cancel.is_cancelled() {
                break;
            }
            let progress = TitleRenameProgress {
                status: crate::JobRunStatus::Running,
                phase: TitleRenamePhase::Renaming,
                total,
                processed: index,
                succeeded,
                failed: failures.len(),
                files_renamed,
                current_title: Some(title.name.clone()),
            };
            // Live progress follows every title; the row is written at a
            // bounded rate, and the finish write records the final counts.
            if progress_persisted_at
                .is_none_or(|at| at.elapsed() >= TITLE_RENAME_PROGRESS_PERSIST_INTERVAL)
            {
                progress_persisted_at = Some(std::time::Instant::now());
                let _ = self.update_title_rename_progress(&mut run, progress).await;
            } else {
                self.publish_title_rename_progress(&mut run, progress).await;
            }

            // Each title is previewed and applied inside the job so the plan is
            // built against what is on disk now, not what the caller saw.
            let outcome =
                rename_overlap::with_rename_overlap_context(overlap_context.clone(), async {
                    let preview = self
                        .preview_rename_for_title(&actor, &title.id, title.facet.clone())
                        .await?;
                    let fingerprint = preview.fingerprint.clone();
                    self.apply_rename_for_title_after_preview(
                        &actor,
                        &title.id,
                        title.facet.clone(),
                        preview,
                        &fingerprint,
                    )
                    .await
                })
                .await;

            match outcome {
                Ok(result) => {
                    succeeded += 1;
                    files_renamed += result.applied;
                }
                Err(error) => failures.push(TitleRenameFailure {
                    title_id: title.id.clone(),
                    message: error.to_string(),
                }),
            }
        }

        let failed = failures.len();
        let cancelled = handle.is_cancel_requested() && succeeded + failed < total;
        // The job writes its own end below.
        handle.release();
        let status = if cancelled {
            run.activity.outcome_reason = Some(crate::JobsReason::RunCancelled.code().to_string());
            crate::JobRunStatus::Cancelled
        } else if succeeded == 0 && failed > 0 {
            crate::JobRunStatus::Failed
        } else if failed > 0 {
            crate::JobRunStatus::Warning
        } else {
            crate::JobRunStatus::Completed
        };
        let summary_text = if cancelled {
            format!(
                "Cancelled after renaming {files_renamed} file(s) across {succeeded} title(s); {failed} failed."
            )
        } else {
            format!("Renamed {files_renamed} file(s) across {succeeded} title(s); {failed} failed.")
        };
        let _ = self
            .finish_title_rename_job(
                run,
                actor_event,
                status,
                summary_text,
                TitleRenameSummary {
                    total,
                    succeeded,
                    failed,
                    files_renamed,
                    failures,
                },
            )
            .await;
    }

    pub(crate) async fn update_title_rename_progress(
        &self,
        run: &mut crate::JobRunRecord,
        progress: TitleRenameProgress,
    ) -> AppResult<()> {
        run.progress_json = scryer_codec::json::to_string(&progress).ok();
        run.updated_at = chrono::Utc::now();
        // A cancel or pause in effect holds over the work's own write.
        run.status = self
            .runtime
            .jobs
            .job_run_tracker
            .status_for_job_write(&run.id, run.status)
            .await;
        let updated = self.services.events.job_runs.update_job_run(run).await?;
        *run = updated.clone();
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(crate::JobRun::from_record(&updated, None))
            .await;
        Ok(())
    }

    /// Show progress on the live job run without writing the row.
    async fn publish_title_rename_progress(
        &self,
        run: &mut crate::JobRunRecord,
        progress: TitleRenameProgress,
    ) {
        run.progress_json = scryer_codec::json::to_string(&progress).ok();
        run.updated_at = chrono::Utc::now();
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(crate::JobRun::from_record(run, None))
            .await;
    }

    async fn finish_title_rename_job(
        &self,
        mut run: crate::JobRunRecord,
        actor: crate::domain_events::DomainEventActor,
        status: crate::JobRunStatus,
        summary_text: String,
        summary: TitleRenameSummary,
    ) -> AppResult<()> {
        let completed_at = chrono::Utc::now();
        run.status = status;
        run.progress_json = Some(
            serde_json::json!({
                "status": status.as_str(),
                "phase": if status == crate::JobRunStatus::Cancelled { TitleRenamePhase::Cancelled } else { TitleRenamePhase::Completed },
                "total": summary.total,
                "processed": summary.succeeded + summary.failed,
                "succeeded": summary.succeeded,
                "failed": summary.failed,
                "filesRenamed": summary.files_renamed,
                "currentTitle": null,
            })
            .to_string(),
        );
        run.summary_text = Some(summary_text);
        run.summary_json = scryer_codec::json::to_string(&summary).ok();
        run.error_text =
            (status == crate::JobRunStatus::Failed).then(|| "all title renames failed".to_string());
        run.completed_at = Some(completed_at);
        run.updated_at = completed_at;
        let updated = self.services.events.job_runs.update_job_run(&run).await?;
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(crate::JobRun::from_record(&updated, None))
            .await;
        let payload = if status == crate::JobRunStatus::Failed {
            DomainEventPayload::JobRunFailed(scryer_domain::JobRunFailedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                error_text: updated.error_text.clone(),
            })
        } else {
            DomainEventPayload::JobRunCompleted(scryer_domain::JobRunCompletedEventData {
                run_id: updated.id.clone(),
                job_key: updated.job_key.as_str().to_string(),
                summary_text: updated.summary_text.clone(),
            })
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
}

/// The renamed event for one title's applied renames: each file's old path
/// as deleted and its new path as created, in the order they were applied.
pub(crate) fn media_file_renamed_payload(
    title: &Title,
    updates: &[NotificationMediaUpdate],
    episode_ids: Vec<String>,
) -> DomainEventPayload {
    let renamed_files = updates
        .iter()
        .filter(|u| u.update_type == "created")
        .count();
    let media_updates = updates
        .iter()
        .map(|update| match update.update_type {
            "deleted" => deleted_media_update(update.path.clone()),
            _ => created_media_update(update.path.clone()),
        })
        .collect();
    DomainEventPayload::MediaFileRenamed(MediaFileRenamedEventData {
        title: title_context_snapshot(title),
        media_updates,
        renamed_count: renamed_files as i32,
        episode_ids,
    })
}
