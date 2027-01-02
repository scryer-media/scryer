//! GraphQL surface for location operations: the shared move preview, the
//! confirmed operation row, and the inputs that start, cancel, or resume one
//! (US2, FR-010 to FR-017, FR-030, FR-080 to FR-083).
//!
//! Every payload here is a faithful projection of an application type. Where the
//! application does not know something the preview leaves it null rather than
//! guessing: an unprobed free-space estimate reports unknown, and a plan that
//! moves nothing states a verification depth that applies to no files.

use super::{Long, MediaFacetValue, VerificationDepthValue};
use chrono::{DateTime, Utc};
use graphql_turbo::{Enum, ID, InputObject, Json, SimpleObject};

/// Why one title in a location transfer did not simply finish: the sentence,
/// and beside it the stable reason code and facts of the error that failed it.
#[derive(SimpleObject, Clone)]
pub struct LocationTransferTitleOutcomePayload {
    /// The title's detail sentence, as `locationTransferTitleDetail` gives it.
    pub detail: Option<String>,
    /// Stable reason code of the error that failed the title, when it carried
    /// one. Clients translate known codes and fall back to `detail`.
    pub refusal_reason: Option<String>,
    /// Facts that error carried, as one object keyed by fact name whose values
    /// are a string or a list of strings, in the shape a GraphQL error
    /// extension gives them. Null when the error carried none.
    // graphql-turbo's JSON scalar is built on serde_json::Value.
    pub refusal_facts: Option<Json<serde_json::Value>>,
}

/// One title's live progress inside a location transfer, as Activity shows it.
#[derive(SimpleObject, Clone)]
pub struct LocationTransferTitlePayload {
    /// Identity of the title this row tracks.
    pub title_id: ID,
    /// Display name of the title.
    pub name: String,
    /// The title's checkpoint state at the time of the snapshot.
    pub state: LocationTitleCheckpointStateValue,
    /// Number of files the plan walks for this title.
    pub files_total: Long,
    /// Files verified at the destination so far.
    pub files_done: Long,
    /// Bytes the title's files add up to.
    pub bytes_total: Long,
    /// Bytes copied so far across the title's files.
    pub copy_bytes: Long,
    /// Bytes read back and compared so far across the title's files.
    pub verification_bytes: Long,
    /// Files currently being copied.
    pub copying: i32,
    /// Files currently being verified.
    pub verifying: i32,
    /// Files whose verification has finished and that wait for the runner to
    /// record the result.
    pub recording: i32,
    /// Path of the file the runner is working on, when one is in flight.
    pub current_file: Option<String>,
    /// True when the title carries a detail worth reading; fetch it with
    /// `locationTransferTitleDetail`.
    pub has_exception: bool,
}

/// One file's progress inside a location transfer, listed per title.
#[derive(SimpleObject, Clone)]
pub struct LocationTransferFilePayload {
    /// Machine-readable reason for a file that did not simply move: a conflict
    /// resolution or a transfer failure.
    pub reason_code: Option<String>,
    /// Destination path the plan assigned before any conflict resolution
    /// renamed it.
    pub original_destination_path: String,
    /// Bytes the current comparison has to read; the file size unless a
    /// comparison is in flight.
    pub verification_total_bytes: Long,
    /// Path the file is read from.
    pub source_path: String,
    /// Path the file lands at, after any conflict resolution.
    pub destination_path: String,
    /// Size of the file in bytes.
    pub size_bytes: Long,
    /// Lifecycle of this file: QUEUED, MOVING, VERIFYING, COMPARING,
    /// RECORDING, WAITING_FOR_STORAGE, DONE, DUPLICATE, FAILED, BLOCKED, CANCELED, or
    /// NOT_PROCESSED.
    pub state: String,
    /// Bytes copied so far.
    pub copy_bytes: Long,
    /// Bytes read back and compared so far.
    pub verification_bytes: Long,
    /// Operator-facing explanation of an exception on this file, when there
    /// is one.
    pub detail: Option<String>,
}

/// A bounded view of a running or finished transfer: the operation, its
/// aggregate progress, and one page of titles or files.
#[derive(SimpleObject, Clone)]
pub struct LocationTransferSnapshotPayload {
    /// Server generation the revision counts within; a restart starts a new
    /// one.
    pub generation: Long,
    /// Monotonic change counter within the generation. Reads never advance
    /// it; progress does.
    pub revision: Long,
    /// The operation the snapshot describes.
    pub operation: LocationOperationPayload,
    /// Overall progress in hundredths of a percent, 0 to 10000.
    pub progress_basis_points: i32,
    /// Estimated seconds until completion, once enough progress exists to
    /// estimate.
    pub eta_seconds: Option<Long>,
    /// The page of titles requested; empty for a summary read.
    pub titles: Vec<LocationTransferTitlePayload>,
    /// The page of files requested for one title; empty otherwise.
    pub files: Vec<LocationTransferFilePayload>,
    /// Total number of rows the page is drawn from.
    pub total_count: Long,
    /// True when rows beyond this page remain.
    pub has_more: bool,
}

/// Which location workflow an operation belongs to.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::model::LocationOperationType",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationOperationTypeValue {
    /// Correct which folder a title owns; file content is never touched.
    FolderReassignment,
    /// Repair invalid title ownership while retaining original files.
    TitleFolderRecovery,
    /// Move selected titles to another root inside the same library.
    RootMove,
    /// Replace one root's path with a new, unconfigured path.
    RootChange,
    /// Fold one root's managed contents into another root in the same library.
    RootConsolidation,
    /// Move titles into a different library, with or without a merge.
    CrossLibraryTransfer,
    /// Consolidate conflicting folders into the title's selected survivor.
    FolderConsolidation,
    /// Retain the best media and recycle inferior files in conflicting folders.
    FolderKeepOne,
}

/// How the filesystem side of an operation is performed.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::model::LocationExecutionMode",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationExecutionModeValue {
    /// Scryer performs and verifies the filesystem operation.
    MoveWithScryer,
    /// Internal recovery copies verified files and preserves their sources.
    CopyPreserveSources,
    /// The user moved the files themselves; Scryer trusts that move and
    /// updates the catalog mappings only.
    UserMovedFiles,
    /// No filesystem work at all: fileless titles and folder-match correction.
    CatalogOnly,
}

/// The filesystem side a client may ask for when previewing or starting a
/// location operation (FR-011).
///
/// Deliberately narrower than the reported `LocationExecutionModeValue`:
/// `CATALOG_ONLY` is derived by the server for a selection with no files on
/// disk (FR-076), so it is reported and never requested. Omitting the field
/// asks for `MOVE_WITH_SCRYER`.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum LocationExecutionModeInput {
    /// Scryer performs and verifies the filesystem operation.
    MoveWithScryer,
    /// The user moved the files themselves; Scryer trusts that move and
    /// updates the catalog mappings only.
    UserMovedFiles,
}

/// Lifecycle state of a confirmed location operation, as shown in Activity.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::model::LocationOperationState",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationOperationStateValue {
    /// Accepted and persisted; not yet started.
    Queued,
    /// Validating paths, ownership, permissions, and free space.
    Preparing,
    /// Renaming or copying title content.
    Moving,
    /// Verifying destination content at the applicable depth.
    Verifying,
    /// Applying catalog changes: ownership flips, merges, role resolution.
    Reconciling,
    /// Recycling redundant sources and removing empty source directories.
    CleaningUp,
    /// Finished with every item as previewed.
    Completed,
    /// Finished, but with warnings the user must see.
    CompletedWithWarnings,
    /// Stopped at a safe title checkpoint on user request.
    Canceled,
    /// Stopped on an error; completed titles remain consistent.
    Failed,
}

/// The single class a selected title falls into for a requested destination.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::classify::TitleLocationClass",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum TitleLocationClassValue {
    /// Destination is in another library and the transfer is supported.
    CrossLibraryTransfer,
    /// Destination is another root inside the title's current library.
    RootMove,
    /// The title already lives at the requested destination; nothing to do.
    NoOp,
    /// Monitored title with no tracked files: catalog reassignment only.
    CatalogOnly,
    /// The destination can never accept this title.
    Incompatible,
    /// The title could go, but a user decision is still outstanding.
    NeedsResolution,
}

/// What destination-title detection concluded for a title crossing into another
/// library. Matching is by stable metadata identity, never by title text.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::merge::DestinationIdentityMatch",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationDestinationIdentityMatchValue {
    /// Exactly one destination title shares the identity, so this is a merge.
    Unique,
    /// No destination title shares the identity, so this is a plain transfer.
    None,
    /// Several destination titles share an identity and the user must choose.
    Ambiguous,
    /// A destination title has the same name but shares no identity. It is never
    /// merged into automatically.
    SameNameNoIdentity,
}

/// Every kind of change a location plan can contain.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::preview::PlanItemKind",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationPlanItemKindValue {
    /// Content moves from a source path to a destination path.
    Move,
    /// Content keeps its directory but changes name.
    Rename,
    /// A source title folds into an existing destination title.
    Merge,
    /// A proven-duplicate file is recycled rather than moved.
    Dedup,
    /// Catalog-only change; no bytes move.
    CatalogChange,
    /// A media file's role for its logical slot changes.
    RoleChange,
    /// The title already satisfies the request; nothing happens.
    NoOp,
    /// The title cannot enter the operation until the user resolves something.
    Blocked,
    /// Content at the source that Scryer does not manage.
    UnmanagedContent,
    /// Something the user must see before confirming.
    Warning,
}

/// Progress of one title inside an operation.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::model::TitleCheckpointState",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationTitleCheckpointStateValue {
    /// Planned but not started.
    Pending,
    /// Content is being renamed or copied.
    Moving,
    /// Destination content is being proven at the applicable depth.
    Verifying,
    /// Destination verified; catalog ownership and merge unions are running.
    Reconciling,
    /// Sources recycled and empty source directories cleaned up.
    CleaningUp,
    /// Title finished exactly as previewed.
    Completed,
    /// Title finished, but the user must see something about it.
    CompletedWithWarnings,
    /// Deliberately not processed.
    Skipped,
    /// Could not enter the operation.
    Blocked,
    /// Processing failed; the source is intact.
    Failed,
}

/// How much consent an operation demands before it may start.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::preview::ConfirmationRequirement",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationConfirmationRequirementValue {
    /// Confirming the fingerprinted plan is enough.
    Simple,
    /// A root-wide operation that also requires the typed phrase.
    Typed,
}

#[derive(SimpleObject, Clone)]
/// One previewed change, in the vocabulary every location workflow shares.
pub struct LocationPlanItemPayload {
    /// What kind of change this item describes.
    pub kind: LocationPlanItemKindValue,
    /// Title this item belongs to, or null when it belongs to none.
    pub title_id: Option<ID>,
    /// Media file this item acts on, or null for untracked content.
    pub media_file_id: Option<ID>,
    /// Source path, or null when the item has no source.
    pub source_path: Option<String>,
    /// Destination path, or null when the item has no destination.
    pub destination_path: Option<String>,
    /// Bytes this item accounts for; zero for catalog-only items.
    pub size_bytes: Long,
    /// Whether source and destination share a volume, or null when undetermined.
    pub same_volume: Option<bool>,
    /// Machine-readable reason, for grouping and translation.
    pub reason_code: Option<String>,
    /// Human-readable explanation, always present for blocking and warning items.
    pub detail: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// One section of a plan: the complete count for a kind plus a sample of its items.
pub struct LocationPlanSectionPayload {
    /// Kind every item in this section shares.
    pub kind: LocationPlanItemKindValue,
    /// Complete count for this section across the whole plan.
    pub items_total: Long,
    /// Complete byte total for this section, not just the sampled items.
    pub bytes_total: Long,
    /// Whether the sampled items are the complete section.
    pub complete: bool,
    /// The sampled items the client renders.
    pub items: Vec<LocationPlanItemPayload>,
}

#[derive(SimpleObject, Clone)]
/// Complete item count for one plan-item kind.
pub struct LocationPlanKindCountPayload {
    /// The kind being counted.
    pub kind: LocationPlanItemKindValue,
    /// How many items of that kind the whole plan contains.
    pub count: Long,
}

#[derive(SimpleObject, Clone)]
/// Complete counts across the whole plan, independent of sampling.
pub struct LocationPlanCountsPayload {
    /// Every plan item, of every kind.
    pub items_total: Long,
    /// Titles the plan covers.
    pub titles_total: Long,
    /// Files the plan covers.
    pub files_total: Long,
    /// Bytes the plan covers.
    pub bytes_total: Long,
    /// Per-kind complete counts, including kinds with no sampled items.
    pub by_kind: Vec<LocationPlanKindCountPayload>,
}

#[derive(SimpleObject, Clone)]
/// One selected title and the class it was previewed as.
pub struct LocationClassifiedTitlePayload {
    /// Selected title identity.
    pub title_id: ID,
    /// Class this title falls into for the requested destination.
    pub class: TitleLocationClassValue,
    /// Library this title lives in today.
    pub source_library_id: ID,
    /// Root this title lives on today.
    pub source_root_id: ID,
    /// Folder this title owns today, or null when it owns none.
    pub source_folder_path: Option<String>,
    /// Library this title would end up in.
    pub destination_library_id: ID,
    /// Root this title would end up on.
    pub destination_root_id: ID,
    /// Machine-readable reason for the class, for grouping and translation.
    pub reason_code: Option<String>,
    /// Human-readable explanation, always present for blocking classes.
    pub reason: Option<String>,
    /// Whether this title stops the operation from starting.
    pub blocks_start: bool,
    /// What destination-title detection concluded, or null when the title stays
    /// in its own library and no detection was run.
    pub destination_identity_match: Option<LocationDestinationIdentityMatchValue>,
    /// The existing destination title this title merges into, or null for a
    /// transfer into a title the destination library does not have yet.
    pub merge_target_title_id: Option<ID>,
    /// Name of that destination title, so the preview can say "merges into “X”"
    /// rather than printing an id. Null whenever `mergeTargetTitleId` is.
    pub merge_target_title_name: Option<String>,
    /// A destination title carrying the same name but no shared identity, or
    /// null when there is none. It is never merged into automatically.
    pub same_named_destination_title_id: Option<ID>,
    /// Name of that same-named destination title, when there is one.
    pub same_named_destination_title_name: Option<String>,
    /// The destination titles the user is choosing between, for an ambiguous
    /// identity. Empty for every other outcome.
    pub ambiguous_destination_title_ids: Vec<ID>,
    /// The same titles with the names and shared identities the user needs to
    /// tell them apart. Empty for every outcome that is not ambiguous.
    pub ambiguous_destination_candidates: Vec<LocationAmbiguousDestinationCandidatePayload>,
    /// The series↔anime facet conversion this destination performs, or null when
    /// the destination library's facet is the title's own (FR-057).
    pub facet_conversion: Option<LocationFacetConversionPayload>,
}

#[derive(SimpleObject, Clone)]
/// One destination title an ambiguous identity points at, with what it shares.
///
/// The ids alone cannot be chosen between; the name is what the user reads and
/// the shared identities are why the candidate is on the list at all (FR-055).
pub struct LocationAmbiguousDestinationCandidatePayload {
    /// The candidate destination title.
    pub title_id: ID,
    /// Its name in the destination library.
    pub title_name: String,
    /// The identities both titles carry, as `source:external_id`, sorted.
    pub shared_identities: Vec<String>,
}

/// What a facet conversion does to one title-level setting (FR-057).
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::transfer_effects::SettingDisposition",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationFacetSettingDispositionValue {
    /// The value stays on the title, but nothing reads it under the new facet.
    BecomesInvalid,
    /// The value does not survive the conversion.
    Resets,
    /// The value is still read, and decides something different than it did.
    ChangesMeaning,
}

#[derive(SimpleObject, Clone)]
/// One title-level setting the facet conversion affects, named individually so
/// the client lists them rather than showing a blanket sentence (FR-057).
pub struct LocationFacetConvertedSettingPayload {
    /// Stable machine key for the setting, for grouping and translation.
    pub setting: String,
    /// Human-readable name of the setting.
    pub label: String,
    /// The value the title carries today, or null when it carries none
    /// explicitly and the conversion changes which default applies.
    pub value: Option<String>,
    /// Whether the setting becomes invalid, resets, or changes meaning.
    pub disposition: LocationFacetSettingDispositionValue,
    /// The sentence explaining the consequence.
    pub detail: String,
}

#[derive(SimpleObject, Clone)]
/// The series↔anime conversion a cross-library transfer performs, with every
/// setting it affects (FR-057) and the folder-only scope of the rename
/// (FR-058).
pub struct LocationFacetConversionPayload {
    /// The facet the title carries today.
    pub from_facet: MediaFacetValue,
    /// The facet it carries after the transfer.
    pub to_facet: MediaFacetValue,
    /// Every affected setting, in a stable order. Empty when the conversion
    /// touches nothing the title has set.
    pub settings: Vec<LocationFacetConvertedSettingPayload>,
    /// FR-058, as the sentence the preview shows: the conversion recalculates
    /// the folder name only.
    pub files_keep_their_names: String,
}

#[derive(SimpleObject, Clone)]
/// One classification group: a class, its count, and the titles in it.
pub struct LocationClassificationGroupPayload {
    /// Class shared by every title in this group.
    pub class: TitleLocationClassValue,
    /// How many selected titles fall into this class.
    pub count: Long,
    /// Whether `titles` holds every title in this class.
    pub complete: bool,
    /// The titles in this class, sampled like plan sections: every title that
    /// blocks the start or has a destination-title match comes first, then a
    /// sample of the rest, each part in selection order.
    pub titles: Vec<LocationClassifiedTitlePayload>,
}

#[derive(SimpleObject, Clone)]
/// Every selected title grouped by class, with no title omitted.
pub struct LocationSelectionClassificationPayload {
    /// One group per class, always all six, including empty ones.
    pub groups: Vec<LocationClassificationGroupPayload>,
    /// Selected titles across every group.
    pub titles_total: Long,
    /// Whether any title in the selection blocks the start.
    pub blocks_start: bool,
}

#[derive(SimpleObject, Clone)]
/// Estimated free space the operation needs, including recycle-copy cost.
pub struct LocationFreeSpaceEstimatePayload {
    /// Bytes that must be free on the destination volume.
    pub destination_required_bytes: Long,
    /// Destination requirement including the recycle cost when the bin shares that volume.
    pub destination_total_required_bytes: Long,
    /// Bytes free on the destination volume, or null when it was not probed.
    pub destination_available_bytes: Option<Long>,
    /// Bytes that must be free wherever the recycle bin lives.
    pub recycle_required_bytes: Long,
    /// Bytes free on the recycle volume, or null when it was not probed.
    pub recycle_available_bytes: Option<Long>,
    /// Whether the move is a same-volume rename that needs no destination space.
    pub same_volume_move: bool,
    /// Whether recycling copies bytes because the bin is on another volume.
    pub recycle_on_other_volume: bool,
    /// Whether the recycle bin shares the destination volume.
    pub recycle_shares_destination_volume: bool,
    /// Whether recycling is configured and available for this operation.
    pub recycling_available: bool,
    /// Whether the volumes behind this estimate were actually probed.
    pub probed: bool,
    /// Whether the space suffices, or null when it could not be determined.
    pub sufficient: Option<bool>,
}

#[derive(SimpleObject, Clone)]
/// The verification depth this plan will apply, stated before anything moves.
pub struct LocationVerificationStatementPayload {
    /// Depth resolved from the user preference at preview time.
    pub depth: VerificationDepthValue,
    /// Files this depth will be applied to.
    pub files: Long,
    /// Bytes this depth will be applied to.
    pub bytes: Long,
    /// Whether any file in this plan will actually be verified.
    pub applies: bool,
}

#[derive(SimpleObject, Clone)]
/// The confirmation this plan demands before it may start.
pub struct LocationPlanConfirmationPayload {
    /// How much consent the operation demands.
    pub requirement: LocationConfirmationRequirementValue,
    /// The phrase the user must type, when typed confirmation applies.
    pub typed_phrase: Option<String>,
    /// The prompt shown beside the typed-confirmation field.
    pub typed_prompt: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// A read-only preview of a location operation; nothing is changed.
pub struct LocationOperationPreviewPayload {
    /// Source and destination folder per previewed title that has a plan entry
    /// or stays where it is, in selection order. Complete, not sampled: the
    /// user-moved-files table lists every selected title.
    pub folders: Vec<LocationTitleFoldersPayload>,
    /// Fingerprint over the full plan, echoed back to confirm it.
    pub plan_fingerprint: String,
    /// Which location workflow this plan belongs to.
    pub operation_type: LocationOperationTypeValue,
    /// How the filesystem side would be performed.
    pub mode: LocationExecutionModeValue,
    /// Source library, when the whole selection shares one.
    pub source_library_id: Option<ID>,
    /// Destination library for the selection.
    pub destination_library_id: Option<ID>,
    /// Source root, when the whole selection shares one.
    pub source_root_id: Option<ID>,
    /// Destination root, when the request named one.
    pub destination_root_id: Option<ID>,
    /// The selection this plan was built for, in a stable order.
    pub selection: Vec<ID>,
    /// Complete counts across the whole plan.
    pub counts: LocationPlanCountsPayload,
    /// Plan sections in a stable kind order, each a complete count plus a sample.
    pub sections: Vec<LocationPlanSectionPayload>,
    /// Every selected title grouped by class.
    pub classification: LocationSelectionClassificationPayload,
    /// Estimated free space the operation needs.
    pub free_space: LocationFreeSpaceEstimatePayload,
    /// The verification depth that will apply.
    pub verification: LocationVerificationStatementPayload,
    /// The confirmation this plan demands.
    pub confirmation: LocationPlanConfirmationPayload,
    /// Warnings the user must see before confirming.
    pub warnings: Vec<String>,
    /// Whether blocking items or classes stop this plan from starting.
    pub blocks_start: bool,
    /// One summary per title that merges into an existing destination title.
    /// Empty for every plan with no merge in it.
    pub merges: Vec<LocationMergePreviewPayload>,
}

/// Where one previewed title's folder is now and where the plan puts it.
#[derive(SimpleObject, Clone)]
pub struct LocationTitleFoldersPayload {
    /// Identity of the previewed title.
    pub title_id: ID,
    /// The folder the title occupies today, when it owns one.
    pub source: Option<String>,
    /// The folder the plan moves or adopts the title into, when it has one.
    pub destination: Option<String>,
}

/// Why one record stops a merge from running (FR-066).
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::merge::map::MergeBlockReason",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationMergeBlockReasonValue {
    /// No destination episode carries the source episode's identity.
    UnmappedEpisode,
    /// More than one destination episode carries it.
    AmbiguousDestinationEpisode,
    /// Two source episodes carry the same identity.
    AmbiguousSourceEpisode,
    /// The source episode has no season/episode pair and no absolute number.
    UnidentifiableEpisode,
    /// No destination collection carries the source collection's identity.
    UnmappedCollection,
    /// More than one destination collection carries it.
    AmbiguousDestinationCollection,
    /// Two source collections carry the same identity.
    AmbiguousSourceCollection,
    /// No destination series-movie link carries the source link's identity.
    UnmappedSeriesMovieLink,
    /// More than one destination link carries it.
    AmbiguousDestinationSeriesMovieLink,
    /// Two source links carry the same identity.
    AmbiguousSourceSeriesMovieLink,
    /// Another resumable location operation still holds the source title.
    ResumableOperationHoldsSource,
    /// An unconsumed manual-import selection is an active import on the source.
    ActiveManualImportSelection,
    /// A queued or in-flight download on the source title, which the merge would
    /// retire along with it.
    ActiveAcquisitionWork,
}

/// The role a media file holds for one logical slot after a merge (FR-068).
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::merge::MergedMediaRole",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationMergeMediaRoleValue {
    /// The file that represents the slot.
    Primary,
    /// A further file kept alongside the primary.
    Additional,
}

/// Why a media file's role changed in a merge (FR-070).
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::merge::roles::RoleChangeReason",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationMergeRoleChangeReasonValue {
    /// The destination already had a primary for the slot, and a move never
    /// demotes one.
    DestinationPrimaryRetained,
    /// Another source file already claimed primary for that destination slot.
    SourcePrimaryAlreadyClaimed,
    /// Two source episodes collapsed onto one destination episode.
    CollapsedSourceEpisodes,
}

#[derive(SimpleObject, Clone)]
/// One record the merge engine could not map, so the merge cannot run (FR-066).
pub struct LocationMergeBlockedRecordPayload {
    /// The table whose source rows cannot be carried.
    pub table: String,
    /// Why the record blocks the merge.
    pub reason: LocationMergeBlockReasonValue,
    /// The source identity that could not be mapped.
    pub source_id: ID,
    /// The sentence explaining what would otherwise be guessed at.
    pub detail: String,
}

#[derive(SimpleObject, Clone)]
/// One media-file role the merge resolves, never silently (FR-068 to FR-070).
pub struct LocationMergeRoleChangePayload {
    /// The media file whose role changes.
    pub file_id: ID,
    /// The source episode the file was attached to. Null for a movie, whose
    /// only slot is the title itself.
    pub source_episode_id: Option<ID>,
    /// The destination episode it is attached to after the merge. Null for a
    /// movie.
    pub destination_episode_id: Option<ID>,
    /// The role it held.
    pub previous_role: LocationMergeMediaRoleValue,
    /// The role it holds after the merge.
    pub new_role: LocationMergeMediaRoleValue,
    /// Why the role changed.
    pub reason: LocationMergeRoleChangeReasonValue,
    /// The sentence the preview shows for this change.
    pub detail: String,
    /// The destination episode as a person would say it (`S01E03`, or `#12` for
    /// an absolute-numbered catalog). Null for a movie, or when the episode
    /// carries no usable number.
    pub episode_label: Option<String>,
    /// The file's name on disk, without its folder. Null when the catalog row
    /// could not name it.
    pub file_name: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// What merging one title into an existing destination title would do (FR-071).
///
/// The destination wins everything except the merging title's media file
/// records and its history; every other row recorded against it retires with it.
/// This is the same decision the merge itself is built from, so the preview can
/// never describe a merge the engine would not perform.
pub struct LocationMergePreviewPayload {
    /// The title that merges away.
    pub source_title_id: ID,
    /// The title that survives.
    pub destination_title_id: ID,
    /// Name of the surviving title, read with the rest of its catalog row when
    /// the merge was planned. Null only when that row could not name it.
    pub destination_title_name: Option<String>,
    /// Library the merging title comes from.
    pub source_library_id: Option<ID>,
    /// Library the surviving title lives in.
    pub destination_library_id: Option<ID>,
    /// Whether unmappable records stop this merge from running.
    pub blocked: bool,
    /// The records that block it, one per line the user can act on.
    pub blocked_records: Vec<LocationMergeBlockedRecordPayload>,
    /// Media file records repointed onto the surviving title.
    pub media_files_repointed: Long,
    /// Every media-file role the merge changes.
    pub role_changes: Vec<LocationMergeRoleChangePayload>,
    /// How many of those role changes demote an incoming primary.
    pub role_demotions: Long,
    /// History rows carried onto the surviving title.
    pub history_rows_carried: Long,
    /// Everything else recorded against the merging title, as one count. Those
    /// rows retire with it.
    pub source_records_dropped: Long,
    /// Files of the merging title kept for an added quality profile the
    /// surviving title does not have. Each one blocks the merge.
    pub quality_profile_blocks: Vec<LocationMergeQualityProfileBlockPayload>,
}

#[derive(SimpleObject, Clone)]
/// A file of the merging title kept for an added quality profile the
/// surviving title does not have.
pub struct LocationMergeQualityProfileBlockPayload {
    /// The blocking media file.
    pub file_id: ID,
    /// The file's name on disk, or null when the catalog could not name it.
    pub file_name: Option<String>,
    /// Key of the merging title's quality profile the file is kept for.
    pub quality_profile_key: String,
    /// Stable reason code: `LOCATION_MERGE_QUALITY_PROFILE_NOT_ON_DESTINATION`.
    pub reason_code: String,
}

#[derive(SimpleObject, Clone)]
/// Aggregate counters for a running or finished operation.
pub struct LocationOperationCountersPayload {
    /// Titles the confirmed plan covers.
    pub titles_total: Long,
    /// Titles the operation has finished processing.
    pub titles_processed: Long,
    /// Titles that could not enter the operation.
    pub titles_blocked: Long,
    /// Files the confirmed plan covers.
    pub files_total: Long,
    /// Files the operation has finished processing.
    pub files_processed: Long,
    /// Bytes the confirmed plan covers.
    pub bytes_total: Long,
    /// Bytes the operation has finished processing.
    pub bytes_processed: Long,
    /// Titles merged into an existing destination title.
    pub merges: Long,
    /// Files recycled as proven duplicates.
    pub dedups: Long,
    /// Files renamed to avoid a collision.
    pub renames: Long,
    /// Titles that needed no change.
    pub no_ops: Long,
    /// Items still needing a user decision.
    pub unresolved: Long,
}

#[derive(SimpleObject, Clone)]
/// Per-title progress inside an operation; the unit a resume restarts from.
pub struct LocationTitleCheckpointPayload {
    /// Title this checkpoint tracks.
    pub title_id: ID,
    /// Position of this title in the confirmed plan.
    pub sequence: Long,
    /// How far this title has progressed.
    pub state: LocationTitleCheckpointStateValue,
    /// Class this title was previewed as, or null for workflows that do not classify.
    pub classification: Option<TitleLocationClassValue>,
    /// Library the title started in.
    pub source_library_id: Option<ID>,
    /// Root the title started on.
    pub source_root_id: Option<ID>,
    /// Folder the title started in.
    pub source_folder_path: Option<String>,
    /// Library the title ends up in.
    pub destination_library_id: Option<ID>,
    /// Root the title ends up on.
    pub destination_root_id: Option<ID>,
    /// Folder the title ends up in.
    pub destination_folder_path: Option<String>,
    /// Destination title this one merges into, when it merges.
    pub merged_into_title_id: Option<ID>,
    /// Name of that surviving title, resolved from the catalog when the
    /// checkpoint is read. Null when it merged into a title that has since been
    /// deleted, in which case the id still identifies it.
    pub merged_into_title_name: Option<String>,
    /// Files planned for this title.
    pub files_total: Long,
    /// Files whose destination is verified.
    pub files_verified: Long,
    /// Bytes planned for this title.
    pub bytes_total: Long,
    /// Bytes whose destination is verified.
    pub bytes_verified: Long,
    /// Warning or failure explanation for this title.
    pub detail: Option<String>,
    /// Machine-readable reason the title failed, for guidance and translation:
    /// `storage_error`, `verification_mismatch`, `stale_plan`,
    /// `merge_unavailable`, `catalog_write_failed`, or `source_cleanup_failed`.
    /// Null while the title is still working or when it finished.
    pub reason_code: Option<String>,
    /// When this title entered the operation.
    pub started_at: Option<DateTime<Utc>>,
    /// When this checkpoint was last written.
    pub updated_at: DateTime<Utc>,
    /// When this title settled.
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(SimpleObject, Clone)]
/// A confirmed location operation and everything Activity shows about it.
pub struct LocationOperationPayload {
    /// Operation identity.
    pub id: ID,
    /// Which location workflow this operation belongs to.
    pub operation_type: LocationOperationTypeValue,
    /// How the filesystem side is performed.
    pub mode: LocationExecutionModeValue,
    /// Lifecycle state.
    pub state: LocationOperationStateValue,
    /// User who confirmed the operation, or null once that user is deleted.
    pub initiated_by_user_id: Option<ID>,
    /// Source library, when the operation is scoped to one.
    pub source_library_id: Option<ID>,
    /// Destination library; differs from the source only for transfers.
    pub destination_library_id: Option<ID>,
    /// Source root, for root-scoped operations.
    pub source_root_id: Option<ID>,
    /// Destination root.
    pub destination_root_id: Option<ID>,
    /// Fingerprint of the full confirmed plan.
    pub plan_fingerprint: String,
    /// Depth the user's preference asked for at confirmation time.
    pub verification_depth: VerificationDepthValue,
    /// Files that could only be proven at the quick floor.
    pub verification_fallback_count: Long,
    /// Aggregate counters shown in Activity.
    pub counters: LocationOperationCountersPayload,
    /// Concise failure or warning explanation.
    pub detail: Option<String>,
    /// Machine-readable reason the operation stopped short, for guidance and
    /// translation: `ownership_conflict`, `storage_error`,
    /// `verification_mismatch`, `stale_plan`, `merge_unavailable`,
    /// `catalog_write_failed`, `source_cleanup_failed`, `stranded`, `canceled`,
    /// `abandoned`, `root_unavailable`, or `root_holds_unreadable_titles`. Null
    /// while it is running or when it finished.
    pub reason_code: Option<String>,
    /// The Activity job run this operation reports through, when it has one.
    pub job_run_id: Option<ID>,
    /// The workflow-operation row this operation reports through, when it has one.
    pub workflow_operation_id: Option<ID>,
    /// Whether a cancel was requested.
    pub cancel_requested: bool,
    /// When the cancel was requested.
    pub cancel_requested_at: Option<DateTime<Utc>>,
    /// When the user confirmed the fingerprinted plan.
    pub confirmed_at: Option<DateTime<Utc>>,
    /// When the runner first left the queued state.
    pub started_at: Option<DateTime<Utc>>,
    /// When the operation row was created.
    pub created_at: DateTime<Utc>,
    /// When the operation row was last written.
    pub updated_at: DateTime<Utc>,
    /// When the operation reached a terminal state.
    pub completed_at: Option<DateTime<Utc>>,
    /// Per-title checkpoints in plan order.
    pub title_checkpoints: Vec<LocationTitleCheckpointPayload>,
}

#[derive(SimpleObject, Clone)]
/// One file the operation lands under a different name so destination content
/// keeps its own.
pub struct LocationOperationRenamedAssetPayload {
    /// Path the file is read from, or null when the stored plan no longer
    /// carries the file this destination came from.
    pub source_path: Option<String>,
    /// File name at the source.
    pub source_name: Option<String>,
    /// Path the file lands under.
    pub destination_path: String,
    /// File name it lands under.
    pub destination_name: String,
    /// Source library named inside the rename suffix, or null when the rename
    /// only had a number appended.
    pub provenance_label: Option<String>,
    /// Tracked media file, or null for a companion asset.
    pub media_file_id: Option<ID>,
    /// Size of the file being renamed.
    pub size_bytes: Long,
    /// Whether this rename has happened. False means the title carrying it has
    /// not settled yet, so the rename is still only planned.
    pub done: bool,
}

#[derive(SimpleObject, Clone)]
/// One source file proven identical to destination content, so it is recycled
/// instead of copied.
pub struct LocationOperationDeduplicatedAssetPayload {
    /// Path of the redundant source copy.
    pub source_path: String,
    /// Its file name.
    pub source_name: String,
    /// Path of the destination copy that survives, or null when the plan does
    /// not carry enough placement to name it.
    pub surviving_path: Option<String>,
    /// File name of that survivor.
    pub surviving_name: Option<String>,
    /// Whether this deduplication has happened. False means the title carrying
    /// it has not settled yet, so the source copy is still in place.
    pub done: bool,
}

#[derive(SimpleObject, Clone)]
/// One title's renamed and deduplicated files inside an operation.
pub struct LocationOperationTitleAssetsPayload {
    /// Title these assets belong to.
    pub title_id: ID,
    /// Title name as the confirmed plan recorded it.
    pub title_name: String,
    /// Position of this title in the confirmed plan.
    pub sequence: Long,
    /// Whether this title finished, which is what turns its planned renames and
    /// deduplications into things that actually happened.
    pub settled: bool,
    /// The title's checkpoint state, or null when it has not entered the run.
    pub checkpoint_state: Option<LocationTitleCheckpointStateValue>,
    /// Files renamed around a destination collision.
    pub renames: Vec<LocationOperationRenamedAssetPayload>,
    /// Source files recycled as proven duplicates.
    pub dedups: Vec<LocationOperationDeduplicatedAssetPayload>,
}

#[derive(SimpleObject, Clone)]
/// Which files an operation renames and deduplicates, split per title and by
/// whether the work has happened yet.
///
/// Read from the plan the user confirmed, so a canceled or failed title still
/// reports what it would have done rather than dropping the files from view.
pub struct LocationOperationAssetListingPayload {
    /// Operation this listing describes.
    pub operation_id: ID,
    /// Titles carrying at least one rename or deduplication, in confirmed-plan
    /// order. A title with neither is not listed.
    pub titles: Vec<LocationOperationTitleAssetsPayload>,
    /// Renames the confirmed plan carries across every title.
    pub renames_total: Long,
    /// How many of those have happened.
    pub renames_done: Long,
    /// Deduplications the confirmed plan carries across every title.
    pub dedups_total: Long,
    /// How many of those have happened.
    pub dedups_done: Long,
}

#[derive(SimpleObject, Clone)]
/// Acceptance of a confirmed location operation; the work runs in the background.
pub struct StartLocationOperationPayload {
    /// The accepted operation, as persisted.
    pub operation: LocationOperationPayload,
    /// Fingerprint of the plan the server rebuilt and accepted.
    pub plan_fingerprint: String,
}

#[derive(SimpleObject, Clone)]
/// Result of requesting cancellation; the runner stops at the next title checkpoint.
pub struct CancelLocationOperationPayload {
    /// Operation the cancel was requested for.
    pub id: ID,
    /// Whether the request was recorded; false when the operation already finished.
    pub cancel_requested: bool,
}

#[derive(SimpleObject, Clone)]
/// The start-dialog prefill for planning an operation's unfinished work again:
/// the same destination, mode and verification depth, and the titles the
/// operation did not finish. Finished titles are left out; a fresh preview
/// reclassifies the rest.
pub struct LocationRetrySelectionPayload {
    /// Operation the selection was read from.
    pub operation_id: ID,
    /// Who moved the files last time.
    pub mode: LocationExecutionModeValue,
    /// Verification depth the operation ran at.
    pub verification_depth: VerificationDepthValue,
    /// Library the unfinished titles were headed for, when the operation had one.
    pub destination_library_id: Option<ID>,
    /// Root the unfinished titles were headed for, when the operation had one.
    pub destination_root_id: Option<ID>,
    /// Titles a fresh plan should select, in plan order.
    pub titles: Vec<LocationRetryTitlePayload>,
    /// Unfinished titles a fresh plan must not select: their files were verified
    /// on the destination but the catalog update failed, and only a retry of
    /// this operation finishes that.
    pub catalog_blocked_title_ids: Vec<ID>,
}

#[derive(SimpleObject, Clone)]
/// One title a fresh plan should select, with where it is now.
pub struct LocationRetryTitlePayload {
    /// Title identity.
    pub title_id: ID,
    /// Title name as the plan recorded it.
    pub title_name: String,
    /// Library the title is in.
    pub source_library_id: ID,
    /// Root the title is in.
    pub source_root_id: ID,
    /// Folder the title owns, when the plan recorded one.
    pub source_folder_path: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Result of giving up on an operation nobody is running.
pub struct AbandonLocationOperationPayload {
    /// Operation the abandon was requested for.
    pub id: ID,
    /// Whether the operation was marked failed and its titles and roots
    /// released. False when it had already stopped on its own.
    pub abandoned: bool,
    /// Why it was left alone, when it was.
    pub detail: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Result of asking an interrupted operation to pick up from its checkpoints.
pub struct ResumeLocationOperationPayload {
    /// Operation the resume or retry was requested for.
    pub id: ID,
    /// Whether the operation was picked back up. A failed or canceled
    /// operation is reopened and retried from its last verified checkpoint; a
    /// finished one is never restarted.
    pub resumed: bool,
    /// Why it was not picked back up, when it was not.
    pub detail: Option<String>,
}

#[derive(InputObject, Clone)]
/// Destination for a location operation. Both fields are optional: naming only a
/// root keeps each title in its own library, and naming only a library lets that
/// library's root selection decide.
pub struct LocationDestinationInput {
    /// Destination library, or null to keep each title in its own library.
    pub library_id: Option<ID>,
    /// Destination root, or null to keep each title on its own root.
    pub root_id: Option<ID>,
}

#[derive(InputObject, Clone)]
/// Selection and destination to preview; nothing is changed.
pub struct LocationOperationPreviewInput {
    /// Titles to move, in the order the client submitted them.
    pub title_ids: Vec<ID>,
    /// Where the selection would go.
    pub destination: LocationDestinationInput,
    /// How the files would get there; omitted asks Scryer to do the moving.
    pub mode: Option<LocationExecutionModeInput>,
}

#[derive(InputObject, Clone)]
/// Confirmation of a previewed location operation.
///
/// Exactly one destination form is confirmed: a title selection with its
/// destination, or a root-scoped target. `titleIds` and `destination` stayed
/// where they were and are still what a selection sends; they are nullable only
/// so a root-scoped confirmation does not have to claim an empty selection
/// going nowhere.
pub struct StartLocationOperationInput {
    /// Titles to move, matching the previewed selection. Omitted for a
    /// root-scoped confirmation, which has no selection to express.
    pub title_ids: Option<Vec<ID>>,
    /// Where the selection goes, matching the previewed destination. Omitted
    /// for a root-scoped confirmation, which names its roots below instead.
    pub destination: Option<LocationDestinationInput>,
    /// Confirms a previewed root-scoped operation (US4 + US5): one root's path
    /// is replaced, or one root is folded into another root of the same
    /// library.
    pub root_scope: Option<LocationRootScopeTargetInput>,
    /// The mode the plan was previewed under; a different mode is a different
    /// plan, so it produces a different fingerprint and is refused.
    pub mode: Option<LocationExecutionModeInput>,
    /// Fingerprint of the previewed plan; a stale fingerprint is refused.
    pub plan_fingerprint: String,
    /// Phrase the user typed, for operations that require typed confirmation.
    pub typed_confirmation: Option<String>,
}

// ── US4 and US5: the two root-scoped workflows (FR-020 to FR-029) ────────────

#[derive(InputObject, Clone)]
/// The root and the destination a **Change root** would move it to (US4 + US5,
/// FR-020).
///
/// FR-020 is one settings action with two destinations, so it is one input with
/// two destinations. Exactly one of `destinationPath` and `destinationRootId`
/// is named; the server decides which branch that is.
pub struct LocationRootScopePreviewInput {
    /// Library the root belongs to. A root-scoped operation never crosses
    /// libraries.
    pub library_id: ID,
    /// The root being moved. Its synthetic id survives either destination
    /// (FR-021, FR-078).
    pub root_id: ID,
    /// A new path for the root. A path that lexically matches a configured root
    /// of this library is the same request as naming that root below, and is
    /// planned as a fold.
    pub destination_path: Option<String>,
    /// Another configured root of this library, which absorbs the source root's
    /// content. Its configuration survives; the source root's is retired.
    pub destination_root_id: Option<ID>,
    /// How the files get there; omitted asks Scryer to do the moving.
    pub mode: Option<LocationExecutionModeInput>,
}

#[derive(InputObject, Clone)]
/// The root and the destination it moves to, as confirmed by a start.
///
/// The same exactly-one-destination shape the preview took, so a confirmation
/// says back exactly what was previewed.
pub struct LocationRootScopeTargetInput {
    /// Library the root belongs to.
    pub library_id: ID,
    /// The root being moved.
    pub root_id: ID,
    /// The previewed destination path, when the preview named one.
    pub destination_path: Option<String>,
    /// The previewed destination root, when the preview named one.
    pub destination_root_id: Option<ID>,
}

/// What the catalog can say about one entry found beneath a root (FR-027).
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(
    remote = "scryer_application::location::root_scope::RootContentClass",
    rename_items = "SCREAMING_SNAKE_CASE"
)]
pub enum LocationRootContentClassValue {
    /// A file the catalog tracks as media for a title assigned to this root.
    Managed,
    /// An untracked file inside a title's owned folder: sidecars, artwork,
    /// subtitles, trickplay. It travels with its title.
    Companion,
    /// Anything else. Never deleted, never abandoned, and it keeps the old
    /// location standing (FR-027, FR-028).
    Unknown,
}

#[derive(SimpleObject, Clone)]
/// One title that cannot enter a root-scoped operation, named rather than
/// silently dropped (FR-023).
pub struct LocationBlockedTitlePayload {
    /// The title that is blocked.
    pub title_id: ID,
    /// Its name, so the ledger reads as titles rather than as ids.
    pub title_name: String,
    /// The sentence explaining what has to be repaired.
    pub reason: String,
    /// Machine-readable reason, for grouping and translation.
    pub reason_code: Option<String>,
}

#[derive(SimpleObject, Clone)]
/// Every title assigned to the root being changed or consolidated, in one
/// closed ledger (FR-023).
///
/// There is no way to exclude a title from a root-scoped operation, so this is
/// an accounting rather than a selection: the four counts close against
/// `assignedTotal`, and a blocked title stops the operation until it is
/// repaired.
pub struct LocationTitleAccountingPayload {
    /// Every title assigned to the root.
    pub assigned_total: Long,
    /// Titles whose files move.
    pub relocating: Long,
    /// Titles with no tracked files: catalog reassignment only (FR-076).
    pub catalog_only: Long,
    /// Titles that cannot enter the operation.
    pub blocked: Long,
    /// Whether the three counts close against `assignedTotal`.
    pub accounts_for_every_title: bool,
    /// Whether any blocked title stops the operation from starting.
    pub blocks_start: bool,
    /// Every blocked title, named. Rendered with no exclude affordance.
    pub blocked_titles: Vec<LocationBlockedTitlePayload>,
}

#[derive(SimpleObject, Clone)]
/// What the root keeps when its path changes or it absorbs another root
/// (FR-021, FR-022, FR-078).
///
/// For a root change this describes the changed root; for a consolidation it
/// describes the destination root, the one that survives.
pub struct LocationRootIdentityRetentionPayload {
    /// The root whose identity is retained.
    pub root_id: ID,
    /// Whether the synthetic root id survives. It always does.
    pub keeps_root_id: bool,
    /// Whether the root was the library default before the operation.
    pub was_library_default: bool,
    /// Whether it is the library default after the operation.
    pub remains_library_default: bool,
    /// The role the root carried, when it carries one. Roots have no role
    /// concept yet, so this is always null today.
    pub retained_role: Option<String>,
    /// Title assignments the root keeps pointing at it.
    pub retained_title_assignments: Long,
}

#[derive(SimpleObject, Clone)]
/// One file found beneath the root, with what the catalog could say about it.
pub struct LocationRootContentEntryPayload {
    /// Where the file is today.
    pub path: String,
    /// Its size.
    pub size_bytes: Long,
    /// Which of FR-027's three buckets it fell into.
    pub class: LocationRootContentClassValue,
    /// Whether it is a canonical folder-level sidecar such as `movie.nfo`.
    pub canonical_sidecar: bool,
}

#[derive(SimpleObject, Clone)]
/// One of FR-027's three content buckets: the complete counts plus a sample.
pub struct LocationRootContentBucketPayload {
    /// Which bucket this is.
    pub class: LocationRootContentClassValue,
    /// Complete count of files in this bucket, not just the sampled ones.
    pub total: Long,
    /// Complete byte total for this bucket.
    pub bytes_total: Long,
    /// Whether the sampled entries are the complete bucket.
    pub complete: bool,
    /// The sampled entries the client lists.
    pub entries: Vec<LocationRootContentEntryPayload>,
}

#[derive(SimpleObject, Clone)]
/// A complete count of paths beside the sample the client renders.
pub struct LocationSampledPathsPayload {
    /// How many paths there are in total.
    pub total: Long,
    /// Whether the sampled paths are the complete list.
    pub complete: bool,
    /// The sampled paths.
    pub paths: Vec<String>,
}

#[derive(SimpleObject, Clone)]
/// Everything found beneath the source root, in FR-027's three buckets, plus
/// the directory facts cleanup is allowed to act on (FR-028).
pub struct LocationRootContentInventoryPayload {
    /// Files the catalog tracks for titles assigned to this root.
    pub managed: LocationRootContentBucketPayload,
    /// Untracked files inside a title's folder; they travel with their title.
    pub companions: LocationRootContentBucketPayload,
    /// Everything else. Listed separately because it is what keeps the old
    /// location standing.
    pub unknown: LocationRootContentBucketPayload,
    /// Bytes of unexplained content.
    pub unknown_bytes: Long,
    /// Whether unexplained content stops the source location from being removed.
    pub blocks_source_removal: bool,
    /// Every scanned file across the three buckets.
    pub entry_count: Long,
    /// Directories outside every title folder that hold nothing unexplained, so
    /// cleanup may remove them once they are empty.
    pub prunable_directories: LocationSampledPathsPayload,
    /// Directories that hold unexplained content and are therefore left
    /// standing, with their contents.
    pub retained_directories: LocationSampledPathsPayload,
}

#[derive(SimpleObject, Clone)]
/// One reason the source location cannot be retired (FR-028).
pub struct LocationRootRetirementBlockerPayload {
    /// Machine-readable code, for grouping and translation.
    pub code: String,
    /// The sentence explaining what has to be resolved.
    pub detail: String,
}

#[derive(SimpleObject, Clone)]
/// What happens to the old location after every title has settled (FR-028,
/// FR-031, FR-087).
pub struct LocationRootRetirementContractPayload {
    /// The path being retired.
    pub source_root_path: String,
    /// The path the root points at afterwards. For a consolidation this is the
    /// destination root's own configured path.
    pub destination_root_path: String,
    /// Whether the source configuration is retired only after all recycling for
    /// the operation completes.
    pub retire_configuration_after_recycling: bool,
    /// Paths that stay allowlisted for recycling while the retirement runs.
    pub recycle_allowlist_paths: LocationSampledPathsPayload,
    /// Whether verification has to succeed before anything at the source is
    /// removed.
    pub requires_verification_before_source_removal: bool,
    /// Whether only empty directories may be removed automatically.
    pub empty_directories_only: bool,
    /// Directories cleanup may remove once they are empty, deepest first.
    pub removable_directories: LocationSampledPathsPayload,
    /// Directories that are left standing with their contents.
    pub retained_directories: LocationSampledPathsPayload,
    /// Whether the source location may be removed at all.
    pub permits_source_removal: bool,
    /// Every reason it may not be, when there are any.
    pub blockers: Vec<LocationRootRetirementBlockerPayload>,
}

#[derive(SimpleObject, Clone)]
/// FR-024's seven groups, counted off the same decisions that built the plan
/// items. This is the consolidation preview (US5.1).
pub struct LocationConsolidationClassificationPayload {
    /// Titles moving into destination folders nothing occupies.
    pub moving_into_unused_folders: Long,
    /// Titles merging with a destination title they share an identity with.
    pub merging_with_destination_titles: Long,
    /// Folder names already taken at the destination, so the incoming folder
    /// gets a unique previewed name.
    pub folder_name_collisions: Long,
    /// Media files whose destination name is already taken.
    pub media_collisions: Long,
    /// Source files proven identical to destination content, so they are
    /// recycled rather than copied.
    pub dedup_eligible_files: Long,
    /// Companion assets whose destination name is already taken.
    pub companion_collisions: Long,
    /// Entries beneath the source root that no title accounts for.
    pub untracked_source_entries: Long,
    /// Titles with no tracked files: catalog reassignment only (FR-076).
    pub catalog_only: Long,
    /// Titles that cannot enter the operation.
    pub blocked: Long,
}

#[derive(SimpleObject, Clone)]
/// Which root new content lands on after a consolidation (FR-022).
pub struct LocationDefaultRootTransferPayload {
    /// Whether the root being folded away was the library default.
    pub source_was_default: bool,
    /// Whether the destination root was already the library default.
    pub destination_was_default: bool,
    /// Whether the destination root is the library default afterwards.
    pub destination_becomes_default: bool,
    /// Whether the default actually moves. Say so out loud when it does.
    pub transfers_the_default: bool,
}

#[derive(SimpleObject, Clone)]
/// A read-only preview of a root-scoped operation: replacing one root's path,
/// or folding one root into another (US4 + US5, FR-020 to FR-029).
///
/// One payload for both branches of **Change root**. The sections both branches
/// share are always present; the variant-only ones are null for the other
/// branch.
pub struct LocationRootScopePreviewPayload {
    /// The fingerprinted plan, in the vocabulary every location workflow
    /// shares. Root-scoped plans have no title selection, so the plan's
    /// classification carries per-class counts with no per-title entries; the
    /// titles that need naming are in `accounting.blockedTitles`, and every
    /// changed folder name is a `RENAME` plan item.
    pub plan: LocationOperationPreviewPayload,
    /// Every title assigned to the source root, with no way to exclude one.
    pub accounting: LocationTitleAccountingPayload,
    /// What the root keeps when only its path changes. Null when the root is
    /// being folded into another root instead.
    pub retention: Option<LocationRootIdentityRetentionPayload>,
    /// FR-024's seven groups with their counts. Null for a change to a new,
    /// unconfigured path, whose destination holds nothing to classify against.
    pub classification: Option<LocationConsolidationClassificationPayload>,
    /// Which root new content lands on afterwards. Null for a path change,
    /// which never moves the library default.
    pub default_transfer: Option<LocationDefaultRootTransferPayload>,
    /// Everything found beneath the source root, in three buckets.
    pub content: LocationRootContentInventoryPayload,
    /// What happens to the old location afterwards.
    pub retirement: LocationRootRetirementContractPayload,
}

/// How conflicting movie folders are settled.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PendingImportConflictPolicy {
    /// Keep every movie file in the survivor folder.
    AdoptAll,
    /// Keep the best movie file and recycle inferior media.
    KeepOne,
}

/// Disposition of files remaining after the media is safe.
#[derive(Enum, Copy, Clone, Eq, PartialEq)]
#[graphql(rename_items = "SCREAMING_SNAKE_CASE")]
pub enum PendingImportConflictLeftovers {
    /// Move every remaining file into the survivor folder.
    PreserveAll,
    /// Recycle the previewed non-media remainder.
    MediaOnly,
}

/// A selected set of title-bound folder conflicts and the requested policy.
#[derive(InputObject)]
pub struct PendingImportConflictInput {
    /// Pending-import identities to preview.
    pub pending_import_ids: Vec<ID>,
    /// Media disposition applied independently to each conflict.
    pub policy: PendingImportConflictPolicy,
    /// Disposition of the remaining non-media files.
    pub leftovers: PendingImportConflictLeftovers,
}

/// Confirm a preview, including separate consent when no recycle bin exists.
#[derive(InputObject)]
pub struct ResolvePendingImportConflictsInput {
    /// Pending-import identities confirmed by the preview.
    pub pending_import_ids: Vec<ID>,
    /// Media disposition applied independently to each conflict.
    pub policy: PendingImportConflictPolicy,
    /// Disposition of the remaining non-media files.
    pub leftovers: PendingImportConflictLeftovers,
    /// Fingerprint of the complete preview being confirmed.
    pub plan_fingerprint: String,
    /// Explicit consent to the previewed permanent deletion when no bin exists.
    #[graphql(default)]
    pub confirm_permanent_delete: bool,
}

/// One collision rename, sampled alongside its conflict's complete count.
#[derive(SimpleObject, Clone)]
pub struct PendingImportConflictRenamePayload {
    /// File before consolidation.
    pub source_path: String,
    /// File's disambiguated destination in the survivor folder.
    pub destination_path: String,
}

/// One conflict's survivor, file dispositions and any refusal.
#[derive(SimpleObject, Clone)]
pub struct PendingImportConflictRowPayload {
    /// Pending-import identity represented by this row.
    pub pending_import_id: ID,
    /// Title whose folders are being settled.
    pub title_id: ID,
    /// Display name of the title.
    pub title_name: String,
    /// Folder that survives, independently of which file becomes primary.
    pub survivor_path: String,
    /// Best movie file chosen by the quality ladder.
    pub primary_path: String,
    /// Complete bytes that must move into the survivor.
    pub move_bytes: Long,
    /// Complete bytes selected for recycling or confirmed permanent deletion.
    pub recycle_bytes: Long,
    /// Complete count selected for recycling or confirmed permanent deletion.
    pub recycle_count: i32,
    /// Count of collision renames needed in the survivor folder.
    pub collision_renames: i32,
    /// Bounded sample of the source and destination of collision renames.
    pub collision_rename_samples: Vec<PendingImportConflictRenamePayload>,
    /// Complete count of non-media files remaining after media handling.
    pub leftover_count: i32,
    /// Complete bytes in the non-media remainder.
    pub leftover_bytes: Long,
    /// Sample of the non-media remainder's paths.
    pub leftover_paths: Vec<String>,
    /// Sample of paths selected for recycling or permanent deletion.
    pub recycle_paths: Vec<String>,
    /// True when the path lists are samples rather than complete enumerations.
    pub files_sampled: bool,
    /// Stable refusal reason when this conflict cannot be settled.
    pub error_reason: Option<String>,
    /// Operator-facing explanation of the refusal.
    pub error_message: Option<String>,
}

/// Complete conflict counts and a bounded sample of per-conflict plans.
#[derive(SimpleObject, Clone)]
pub struct PendingImportConflictPreviewPayload {
    /// Fingerprint covering every selected conflict and all file dispositions.
    pub plan_fingerprint: String,
    /// Complete number of selected conflicts.
    pub total_count: i32,
    /// Selected conflicts with valid plans, including rows outside the sample.
    pub actionable_count: i32,
    /// Selected conflicts that could not be planned, including rows outside the sample.
    pub failed_count: i32,
    /// True when the rows are a sample of the complete selection.
    pub sampled: bool,
    /// Per-conflict survivor and disposition summary.
    pub rows: Vec<PendingImportConflictRowPayload>,
    /// Complete file count requiring permanent-deletion consent.
    pub permanent_delete_count: i32,
    /// Complete bytes requiring permanent-deletion consent.
    pub permanent_delete_bytes: Long,
    /// Paths requiring permanent-deletion consent, bounded independently of rows.
    pub permanent_delete_paths: Vec<String>,
    /// True when permanent-deletion paths are a sample.
    pub permanent_delete_sampled: bool,
    /// True only when the preview requires the additional no-bin confirmation.
    pub requires_permanent_delete_confirmation: bool,
}

/// Progress of the background task that starts one operation per conflict.
#[derive(SimpleObject, Clone)]
pub struct PendingImportConflictTaskPayload {
    /// Background job identity used to read progress.
    pub job_run_id: ID,
    /// Number of conflicts in the task.
    pub total_count: i32,
    /// Number of conflicts whose individual operation has settled.
    pub settled_count: i32,
    /// Number of conflicts that failed without stopping the remaining walk.
    pub failed_count: i32,
    /// Individual location-operation identities, in selection order.
    pub operation_ids: Vec<ID>,
    /// True once every selected conflict has settled.
    pub completed: bool,
}
