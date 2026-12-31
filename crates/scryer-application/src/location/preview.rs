//! Shared preview core: every location workflow builds the same fingerprinted
//! plan (D6, FR-080–082).
//!
//! Large previews return complete counts with a sampled item list, following the
//! established `LibraryRenamePlan` pattern; the fingerprint always covers the
//! full plan, not the sample (FR-081).
//!
//! This module is deliberately workflow-agnostic. It owns:
//!
//! - the typed plan-item vocabulary every workflow expresses its plan in,
//! - the builder that turns a full item list into complete counts plus samples,
//! - the full-plan fingerprint and the confirmation check that validates it,
//! - free-space estimation, including the extra copy cost when the recycle bin
//!   lives on another volume (FR-080),
//! - the verification-depth statement (FR-042/043),
//! - the typed-confirmation hook for root-wide operations (FR-029/082).
//!
//! The per-workflow planners (root move, root change, consolidation, transfer)
//! build [`PlanItem`]s and hand them to [`LocationPlanBuilder`]; they
//! never invent their own fingerprint or confirmation rules.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::helpers::{HashDomain, IdentityEncodeError, blake3_identity_hex};
use crate::location::classify::ClassificationCounts;
use crate::location::merge::summary::MergePreviewSummary;
use crate::location::model::{LocationExecutionMode, LocationOperationType, VerificationDepth};

/// How many items of each section a preview returns alongside the complete
/// count. Mirrors the rename-plan/delete-preview sampling contract (FR-081).
pub const PLAN_SECTION_SAMPLE_LIMIT: usize = 25;

/// The word a user types to confirm a root-wide operation (FR-029, FR-082),
/// following the `user_delete.rs` typed-confirmation contract.
pub const LOCATION_TYPED_CONFIRMATION_PHRASE: &str = "MOVE";

/// The prompt shown beside the typed-confirmation field.
pub const LOCATION_TYPED_CONFIRMATION_PROMPT: &str =
    "Type MOVE to confirm this root-wide operation.";

/// Fingerprint over the complete plan. A changed filesystem, catalog, selection,
/// or destination produces a different fingerprint and voids the confirmation
/// (FR-081, C2).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct PlanFingerprint(pub String);

impl PlanFingerprint {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

/// A bounded window over a plan section: the complete count plus the items the
/// UI actually renders.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SampledPlanItems<T> {
    /// Complete count for this section across the whole plan.
    pub total: i64,
    /// The sampled subset returned to the caller.
    pub items: Vec<T>,
}

impl<T> SampledPlanItems<T> {
    /// True when `items` holds every item in the section.
    pub fn is_complete(&self) -> bool {
        self.items.len() as i64 == self.total
    }
}

/// How much consent an operation demands, scaling with blast radius (C2, FR-082).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ConfirmationRequirement {
    /// A simple confirm suffices.
    Simple,
    /// Root-wide operations require typed confirmation (FR-029), reusing the
    /// established `requires_typed_confirmation` pattern.
    Typed,
}

/// Every kind of change a location plan can contain (FR-080). One vocabulary for
/// all six workflows, so Activity and the preview UI are written once.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PlanItemKind {
    /// Content moves from a source path to a destination path.
    Move,
    /// Content keeps its directory but changes name (folder-name repair,
    /// collision disambiguation, sidecar follow-renames).
    Rename,
    /// A source title folds into an existing destination title (US7).
    Merge,
    /// A proven-duplicate file is recycled rather than moved (FR-073).
    Dedup,
    /// Catalog-only change: ownership flip, folder-match correction, root
    /// reference update — no bytes move (FR-014, FR-076).
    CatalogChange,
    /// A media file's role for its logical slot changes (FR-068–070).
    RoleChange,
    /// The title already satisfies the request; nothing happens.
    NoOp,
    /// The title cannot enter the operation until the user resolves something
    /// (FR-016, FR-086).
    Blocked,
    /// Content at the source that Scryer does not manage, surfaced rather than
    /// abandoned (FR-027).
    UnmanagedContent,
    /// Something the user must see before confirming: hardlinked sources
    /// (FR-085), preserve-instead-of-recycle (FR-073), broken seeding copies.
    Warning,
}

impl PlanItemKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Move => "move",
            Self::Rename => "rename",
            Self::Merge => "merge",
            Self::Dedup => "dedup",
            Self::CatalogChange => "catalog_change",
            Self::RoleChange => "role_change",
            Self::NoOp => "no_op",
            Self::Blocked => "blocked",
            Self::UnmanagedContent => "unmanaged_content",
            Self::Warning => "warning",
        }
    }

    /// Kinds whose presence stops the operation from starting until the user
    /// resolves them (FR-016).
    pub fn blocks_start(&self) -> bool {
        matches!(self, Self::Blocked)
    }

    /// Whether an item of this kind *can* be one file's worth of work.
    ///
    /// Paths alone are not the test. A root change opens its plan with a
    /// root-level statement carrying the old and new *root* paths (FR-021), and
    /// a warning about a file already covered by a `Move` carries that file's
    /// two paths a second time — counting either would tell the user their
    /// three-file move touches four or six files. A title-level item (`Merge`,
    /// `NoOp`, `Blocked`, `CatalogChange`) is not a file at all, and unmanaged
    /// content is content the operation deliberately does *not* touch, counted
    /// in its own section (FR-027).
    ///
    /// `Rename` is the kind this question cannot answer on its own: a collision
    /// rename acts on one file, while a naming-policy repair (FR-013) or a
    /// consolidation uniquing (FR-025) renames a whole *folder*. The item, not
    /// the kind, settles that — see [`PlanItem::describes_a_file`].
    pub fn may_describe_a_file(&self) -> bool {
        matches!(
            self,
            Self::Move | Self::Rename | Self::Dedup | Self::RoleChange
        )
    }
}

/// One previewed change. Item bodies are what the fingerprint is taken over, so
/// every field here is part of "the plan changed" (FR-081).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanItem {
    pub kind: PlanItemKind,
    /// Title this item belongs to, when it belongs to one.
    pub title_id: Option<String>,
    /// Media file this item acts on, when it acts on tracked media.
    pub media_file_id: Option<String>,
    pub source_path: Option<String>,
    pub destination_path: Option<String>,
    /// Bytes this item accounts for; zero for catalog-only items.
    pub size_bytes: u64,
    /// Whether source and destination share a volume, where the planner knows
    /// (FR-080). `None` means "not determined".
    pub same_volume: Option<bool>,
    /// Machine-readable reason, for grouping and i18n.
    pub reason_code: Option<String>,
    /// Human-readable explanation, required for blocking and warning kinds (C3).
    pub detail: Option<String>,
    /// This item acts on a *directory*, not on a file.
    ///
    /// Only [`PlanItemKind::Rename`] is ambiguous: a collision rename gives one
    /// incoming file a new name (FR-074/075) and is one file's worth of work,
    /// while a naming-policy repair (FR-013) or a consolidation uniquing
    /// (FR-025) renames the title's folder and moves no additional bytes.
    /// Counting the second as a file told the user a two-file consolidation
    /// touched three, and that count is what the typed confirmation confirms.
    ///
    /// Defaulted so a plan serialized before the field existed still reads back
    /// as file-scoped, which is what every pre-existing item was.
    #[serde(default)]
    pub folder_scoped: bool,
}

impl PlanItem {
    /// A plain item of `kind` with everything else empty.
    pub fn new(kind: PlanItemKind) -> Self {
        Self {
            kind,
            title_id: None,
            media_file_id: None,
            source_path: None,
            destination_path: None,
            size_bytes: 0,
            same_volume: None,
            reason_code: None,
            detail: None,
            folder_scoped: false,
        }
    }

    /// Mark this item as acting on a directory rather than on a file, so
    /// [`PlanCounts::files_total`] does not count it (see [`Self::folder_scoped`]).
    pub fn for_folder(mut self) -> Self {
        self.folder_scoped = true;
        self
    }

    /// Whether this item is one file's worth of work, which is what
    /// [`PlanCounts::files_total`] counts.
    pub fn describes_a_file(&self) -> bool {
        self.kind.may_describe_a_file()
            && !self.folder_scoped
            && (self.media_file_id.is_some() || self.source_path.is_some())
    }

    pub fn with_title(mut self, title_id: impl Into<String>) -> Self {
        self.title_id = Some(title_id.into());
        self
    }

    pub fn with_paths(
        mut self,
        source: Option<impl Into<String>>,
        destination: Option<impl Into<String>>,
    ) -> Self {
        self.source_path = source.map(Into::into);
        self.destination_path = destination.map(Into::into);
        self
    }

    pub fn with_size(mut self, size_bytes: u64) -> Self {
        self.size_bytes = size_bytes;
        self
    }

    pub fn with_same_volume(mut self, same_volume: bool) -> Self {
        self.same_volume = Some(same_volume);
        self
    }

    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    pub fn with_reason_code(mut self, reason_code: impl Into<String>) -> Self {
        self.reason_code = Some(reason_code.into());
        self
    }
}

/// One section of a plan: every item of one kind, as a complete count with a
/// sample (FR-081).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanSection {
    pub kind: PlanItemKind,
    pub items: SampledPlanItems<PlanItem>,
    /// Complete byte total for the section, not just the sampled items.
    pub bytes_total: i64,
}

/// The scope-defining header of a plan: what is being done, from where, to
/// where. Part of the fingerprint, so changing the destination invalidates the
/// confirmation (FR-081).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocationPlanHeader {
    pub operation_type: LocationOperationType,
    pub mode: LocationExecutionMode,
    pub source_library_id: Option<String>,
    pub destination_library_id: Option<String>,
    pub source_root_id: Option<String>,
    pub destination_root_id: Option<String>,
    /// The selection this plan was built for, in a stable order. A changed
    /// selection must change the fingerprint even when the resulting items
    /// happen to coincide (FR-081).
    pub selection: Vec<String>,
}

impl LocationPlanHeader {
    pub fn new(operation_type: LocationOperationType, mode: LocationExecutionMode) -> Self {
        Self {
            operation_type,
            mode,
            source_library_id: None,
            destination_library_id: None,
            source_root_id: None,
            destination_root_id: None,
            selection: Vec::new(),
        }
    }

    pub fn with_source(mut self, library_id: Option<String>, root_id: Option<String>) -> Self {
        self.source_library_id = library_id;
        self.source_root_id = root_id;
        self
    }

    pub fn with_destination(mut self, library_id: Option<String>, root_id: Option<String>) -> Self {
        self.destination_library_id = library_id;
        self.destination_root_id = root_id;
        self
    }

    /// Records the selection, sorted and de-duplicated so the fingerprint does
    /// not depend on the order the caller happened to collect ids in.
    pub fn with_selection(mut self, selection: impl IntoIterator<Item = String>) -> Self {
        let mut selection: Vec<String> = selection.into_iter().collect();
        selection.sort();
        selection.dedup();
        self.selection = selection;
        self
    }
}

/// Complete counts across the whole plan (FR-080/081).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
pub struct PlanCounts {
    pub items_total: i64,
    pub titles_total: i64,
    pub files_total: i64,
    pub bytes_total: i64,
    /// Per-kind complete counts, including kinds with no sampled items.
    pub by_kind: BTreeMap<String, i64>,
}

impl PlanCounts {
    pub fn for_kind(&self, kind: PlanItemKind) -> i64 {
        self.by_kind.get(kind.as_str()).copied().unwrap_or(0)
    }
}

/// The depth statement the preview makes before anything moves (FR-042/043).
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub struct VerificationStatement {
    /// Depth resolved from the user preference at preview time.
    pub depth: VerificationDepth,
    /// Files this depth will be applied to.
    pub files: i64,
    /// Bytes this depth will be applied to.
    pub bytes: i64,
}

impl VerificationStatement {
    /// A statement for a plan that copies nothing: same-volume renames and
    /// catalog-only work need no verification pass (FR-032).
    pub fn none(depth: VerificationDepth) -> Self {
        Self {
            depth,
            files: 0,
            bytes: 0,
        }
    }

    /// Whether any file in this plan will actually be verified.
    pub fn applies(&self) -> bool {
        self.files > 0
    }
}

/// The confirmation this plan demands (FR-029, FR-082).
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanConfirmation {
    pub requirement: ConfirmationRequirement,
    /// The phrase the user must type, when typed confirmation applies.
    pub typed_phrase: Option<String>,
    /// The prompt shown beside the field, when typed confirmation applies.
    pub typed_prompt: Option<String>,
}

impl PlanConfirmation {
    /// Derives the requirement from the operation type, reusing
    /// [`LocationOperationType::requires_typed_confirmation`] so root-wide
    /// operations can never lose their stronger gate (FR-029).
    pub fn for_operation(operation_type: LocationOperationType) -> Self {
        if operation_type.requires_typed_confirmation() {
            Self {
                requirement: ConfirmationRequirement::Typed,
                typed_phrase: Some(LOCATION_TYPED_CONFIRMATION_PHRASE.to_string()),
                typed_prompt: Some(LOCATION_TYPED_CONFIRMATION_PROMPT.to_string()),
            }
        } else {
            Self {
                requirement: ConfirmationRequirement::Simple,
                typed_phrase: None,
                typed_prompt: None,
            }
        }
    }

    pub fn requires_typed_confirmation(&self) -> bool {
        matches!(self.requirement, ConfirmationRequirement::Typed)
    }
}

/// The complete preview handed to the user and echoed back on confirmation.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocationPlan {
    pub header: LocationPlanHeader,
    /// Fingerprint over the **full** plan — header, selection, and every item —
    /// never over the sampled subset (FR-081).
    pub fingerprint: PlanFingerprint,
    pub counts: PlanCounts,
    /// Sections in a stable kind order, each a complete count plus a sample.
    pub sections: Vec<PlanSection>,
    /// Per-class title counts for the selection (FR-015).
    pub classification: ClassificationCounts,
    pub free_space: FreeSpaceEstimate,
    pub verification: VerificationStatement,
    pub confirmation: PlanConfirmation,
    /// The FR-071 merge summary for every title in this plan that merges into
    /// an existing destination title (US7), in plan order. Empty for every plan
    /// with no merge in it, which is every plan outside a cross-library
    /// transfer.
    ///
    /// This is part of the fingerprinted material (see
    /// [`build_plan_fingerprint`]) because the merge decision is derived from
    /// catalog state — the destination title's episodes, collections, links,
    /// tags, and episode-scoped rows — that no plan *item* mentions. Leaving it
    /// out would let the destination gain an episode between preview and start
    /// and still confirm a fingerprint that no longer describes the merge.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub merges: Vec<MergePreviewSummary>,
}

impl LocationPlan {
    /// Section for one kind, if the plan has any items of it.
    pub fn section(&self, kind: PlanItemKind) -> Option<&PlanSection> {
        self.sections.iter().find(|section| section.kind == kind)
    }

    /// Blocking items or blocking classifications stop the operation from
    /// starting until the user resolves or deselects them (FR-016).
    pub fn blocks_start(&self) -> bool {
        self.counts.for_kind(PlanItemKind::Blocked) > 0 || self.classification.blocks_start()
    }

    /// Validates a confirmation against this plan (FR-081, FR-082, FR-080).
    ///
    /// Order matters: a stale plan is reported before a missing typed phrase, so
    /// a user is never asked to retype a confirmation for a plan that is about
    /// to be regenerated anyway — and the same reasoning puts the space check
    /// ahead of the typed phrase.
    pub fn confirm(&self, request: &PlanConfirmationRequest) -> Result<(), PlanConfirmationError> {
        if request.fingerprint != self.fingerprint {
            return Err(PlanConfirmationError::Stale);
        }
        if self.blocks_start() {
            return Err(PlanConfirmationError::Blocked);
        }
        // FR-080: a measured shortfall is a refusal, because starting would fill
        // the destination volume and then fail partway through a title. An
        // *unmeasured* volume is not — `sufficient()` answers `None` when it was
        // never probed or could not be read, and refusing on "unknown" would
        // block every move onto a volume Scryer cannot stat.
        if self.free_space.sufficient() == Some(false) {
            return Err(PlanConfirmationError::InsufficientSpace);
        }
        if self.confirmation.requires_typed_confirmation() {
            let phrase = request
                .typed_confirmation
                .as_deref()
                .map_or_default(str::trim);
            if phrase.is_empty() {
                return Err(PlanConfirmationError::TypedConfirmationRequired);
            }
            if phrase != LOCATION_TYPED_CONFIRMATION_PHRASE {
                return Err(PlanConfirmationError::TypedConfirmationMismatch);
            }
        }
        Ok(())
    }
}

/// What a caller sends back when confirming a previewed plan.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct PlanConfirmationRequest {
    pub fingerprint: PlanFingerprint,
    /// The phrase the user typed, for root-wide operations (FR-029).
    pub typed_confirmation: Option<String>,
}

/// Why a confirmation was refused.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PlanConfirmationError {
    /// The plan no longer describes reality; the user must re-preview (FR-081).
    Stale,
    /// Items still need a user decision (FR-016).
    Blocked,
    /// The destination — or the recycle bin's volume — was measured and does
    /// not have room for what the plan would write (FR-080). Unlike a stale
    /// plan, re-previewing does not fix this: the user has to free space or
    /// move less.
    InsufficientSpace,
    /// A root-wide operation was confirmed without the typed phrase.
    TypedConfirmationRequired,
    /// The typed phrase did not match.
    TypedConfirmationMismatch,
}

impl PlanConfirmationError {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Stale => "stale_plan",
            Self::Blocked => "blocked_items",
            Self::InsufficientSpace => "insufficient_space",
            Self::TypedConfirmationRequired => "typed_confirmation_required",
            Self::TypedConfirmationMismatch => "typed_confirmation_mismatch",
        }
    }
}

/// A change observed underneath a running or confirmed plan.
///
/// This is the vocabulary behind FR-089's carve-out: the staleness check covers
/// **catalog inputs and items the operation has not processed yet**; expected
/// partial destination state left by an interrupted copy is the operation's own
/// work in progress and is resumable, not stale.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum PlanInputChange {
    /// A catalog input the plan was built from changed (title moved, files
    /// added or removed, folder ownership reassigned).
    CatalogInput,
    /// A source item the operation has not reached yet changed on disk.
    UnprocessedSourceItem,
    /// The selection changed.
    Selection,
    /// The destination library, root, or path configuration changed.
    Destination,
    /// Destination content this operation itself wrote and verified.
    VerifiedDestinationFile,
    /// Destination content this operation itself started writing and did not
    /// finish — the interrupted-copy partial FR-089 explicitly allows.
    ExpectedDestinationPartial,
    /// Source content this operation already processed and settled.
    SettledSourceItem,
}

impl PlanInputChange {
    /// Whether this change invalidates the plan.
    ///
    /// The two destination-side variants and settled source items are the
    /// operation's own footprint: treating them as staleness would make every
    /// interrupted operation unresumable, which is exactly what FR-089 forbids.
    pub fn is_stale(&self) -> bool {
        match self {
            Self::CatalogInput
            | Self::UnprocessedSourceItem
            | Self::Selection
            | Self::Destination => true,
            Self::VerifiedDestinationFile
            | Self::ExpectedDestinationPartial
            | Self::SettledSourceItem => false,
        }
    }
}

/// Builds a [`LocationPlan`] from the full item list.
///
/// The builder never samples before fingerprinting: the fingerprint is taken
/// over the complete list, and only then are sections sampled (FR-081).
pub struct LocationPlanBuilder {
    header: LocationPlanHeader,
    items: Vec<PlanItem>,
    classification: ClassificationCounts,
    free_space: FreeSpaceEstimate,
    verification: VerificationStatement,
    merges: Vec<MergePreviewSummary>,
    sample_limit: usize,
}

impl LocationPlanBuilder {
    pub fn new(header: LocationPlanHeader) -> Self {
        let depth = VerificationDepth::default();
        Self {
            header,
            items: Vec::new(),
            classification: ClassificationCounts::default(),
            free_space: FreeSpaceEstimate::unknown(),
            verification: VerificationStatement::none(depth),
            merges: Vec::new(),
            sample_limit: PLAN_SECTION_SAMPLE_LIMIT,
        }
    }

    /// Record one title's FR-071 merge summary. Order is the caller's, and it
    /// is the order the fingerprint is taken over.
    pub fn merge(&mut self, summary: MergePreviewSummary) -> &mut Self {
        self.merges.push(summary);
        self
    }

    pub fn push(&mut self, item: PlanItem) -> &mut Self {
        self.items.push(item);
        self
    }

    pub fn extend(&mut self, items: impl IntoIterator<Item = PlanItem>) -> &mut Self {
        self.items.extend(items);
        self
    }

    pub fn classification(&mut self, counts: ClassificationCounts) -> &mut Self {
        self.classification = counts;
        self
    }

    pub fn free_space(&mut self, estimate: FreeSpaceEstimate) -> &mut Self {
        self.free_space = estimate;
        self
    }

    /// Sets the depth statement (FR-042/043).
    ///
    /// The planning workflow resolves the configured depth, keeping this
    /// module free of settings access. The file and
    /// byte totals are derived from the plan's copied content, which is the
    /// only content a verification pass applies to.
    pub fn verification_depth(&mut self, depth: VerificationDepth) -> &mut Self {
        self.verification = VerificationStatement::none(depth);
        self
    }

    pub fn sample_limit(&mut self, limit: usize) -> &mut Self {
        self.sample_limit = limit;
        self
    }

    /// Builds the plan. Fails only when the plan cannot be encoded for its
    /// fingerprint; such a plan can never be confirmed, see
    /// [`unconfirmable_plan`].
    pub fn build(&self) -> Result<LocationPlan, IdentityEncodeError> {
        let fingerprint = build_plan_fingerprint(
            &self.header,
            &self.items,
            &self.merges,
            self.verification.depth,
        )?;
        let counts = build_counts(&self.items);
        let sections = build_sections(&self.items, self.sample_limit);
        let verification = VerificationStatement {
            depth: self.verification.depth,
            files: verified_file_count(&self.items),
            bytes: verified_byte_count(&self.items),
        };

        Ok(LocationPlan {
            confirmation: PlanConfirmation::for_operation(self.header.operation_type),
            header: self.header.clone(),
            fingerprint,
            counts,
            sections,
            classification: self.classification,
            free_space: self.free_space.clone(),
            verification,
            merges: self.merges.clone(),
        })
    }
}

/// A plan whose fingerprint cannot be taken is refused the way a plan that
/// changed under the operator is: it can never be confirmed, so nothing it
/// describes is moved or removed.
pub(crate) fn unconfirmable_plan(_: IdentityEncodeError) -> crate::AppError {
    super::operations::confirmation_error(PlanConfirmationError::Stale)
}

/// Fingerprint over the complete plan: header, selection, every item in the
/// order the planner produced them, every merge summary, and the promised
/// verification depth (FR-081).
///
/// Domain-separated through [`HashDomain::LocationPlan`], the same way the
/// rename plan and delete preview are, so a plan fingerprint can never be
/// substituted for another kind of identity.
///
/// # Why the merge summaries are hashed and not only the items
///
/// Everything else a plan decides is visible in an item: a path, a size, a
/// reason code. A merge is decided from catalog state on *both* sides — the
/// destination's episodes, collections, links, tags, and every episode-scoped
/// row referencing the source — and the plan items can only ever carry a
/// readable digest of that. Hashing [`MergePreviewSummary`] itself is what
/// makes FR-081's guarantee hold for US7: if a destination episode appears
/// between preview and start, the identity map changes, the summary changes,
/// and the confirmation the user is holding is refused as stale rather than
/// executing a merge nobody previewed.
#[expect(
    clippy::disallowed_methods,
    reason = "hashed; the bytes are pinned by a golden test"
)]
pub fn build_plan_fingerprint(
    header: &LocationPlanHeader,
    items: &[PlanItem],
    merges: &[MergePreviewSummary],
    verification_depth: VerificationDepth,
) -> Result<PlanFingerprint, IdentityEncodeError> {
    // serde_json on purpose: hashed; the bytes are pinned by a golden test.
    let payload = serde_json::to_string(&(header, items, merges, verification_depth))?;
    Ok(PlanFingerprint(blake3_identity_hex(
        HashDomain::LocationPlan,
        payload,
    )))
}

/// `files_total` counts **files**, not items that mention one.
///
/// Two things make that a set rather than a tally. A collided file is described
/// twice — once by the `Rename` that gives it its new name (FR-074/075) and
/// once by the `Move` that carries it there — and a folder rename (FR-013's
/// naming repair, FR-025's uniquing) describes no file at all. Counting items
/// told the user a two-file consolidation touched three, and that number is
/// what the typed confirmation confirms (FR-029, SC-004).
///
/// A file is identified by its source path, falling back to its media-file id
/// for the tracked file whose path a planner did not carry.
///
/// `bytes_total` follows the same rule: both items describing a collided file
/// carry that file's size (each section states its own bytes), so the plan
/// total adds a file's bytes only the first time its key is seen. Items that
/// describe no file keep contributing directly, as before.
fn build_counts(items: &[PlanItem]) -> PlanCounts {
    let mut by_kind: BTreeMap<String, i64> = BTreeMap::new();
    let mut titles: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let mut files: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    let mut bytes_total = 0_i64;

    for item in items {
        *by_kind.entry(item.kind.as_str().to_string()).or_insert(0) += 1;
        if let Some(title_id) = item.title_id.as_deref() {
            titles.insert(title_id);
        }
        let file_key = if item.describes_a_file() {
            item.source_path
                .as_deref()
                .or(item.media_file_id.as_deref())
        } else {
            None
        };
        let bytes_already_counted = match file_key {
            Some(key) => !files.insert(key),
            None => false,
        };
        if !bytes_already_counted {
            bytes_total = bytes_total.saturating_add(item.size_bytes as i64);
        }
    }

    PlanCounts {
        items_total: items.len() as i64,
        titles_total: titles.len() as i64,
        files_total: files.len() as i64,
        bytes_total,
        by_kind,
    }
}

fn build_sections(items: &[PlanItem], sample_limit: usize) -> Vec<PlanSection> {
    let mut grouped: BTreeMap<PlanItemKind, (i64, i64, Vec<PlanItem>)> = BTreeMap::new();
    for item in items {
        let entry = grouped
            .entry(item.kind)
            .or_insert_with(|| (0, 0, Vec::new()));
        entry.0 += 1;
        entry.1 = entry.1.saturating_add(item.size_bytes as i64);
        if entry.2.len() < sample_limit {
            entry.2.push(item.clone());
        }
    }

    grouped
        .into_iter()
        .map(|(kind, (total, bytes_total, sample))| PlanSection {
            kind,
            items: SampledPlanItems {
                total,
                items: sample,
            },
            bytes_total,
        })
        .collect()
}

/// Files a verification pass will actually run over: content that is copied to
/// a different volume. Same-volume renames need no pass (FR-032).
fn verified_file_count(items: &[PlanItem]) -> i64 {
    items.iter().filter(|item| item_is_copied(item)).count() as i64
}

fn verified_byte_count(items: &[PlanItem]) -> i64 {
    items
        .iter()
        .filter(|item| item_is_copied(item))
        .fold(0_i64, |total, item| {
            total.saturating_add(item.size_bytes as i64)
        })
}

fn item_is_copied(item: &PlanItem) -> bool {
    matches!(item.kind, PlanItemKind::Move) && item.same_volume != Some(true)
}

/// Identity of the filesystem backing a path, for same-volume decisions.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VolumeId(pub String);

/// Reads volume identity and free space. A seam so previews are testable without
/// real mounts, and so a platform that cannot answer degrades to "unknown"
/// rather than to a wrong answer.
pub trait VolumeProbe: Send + Sync {
    /// Volume backing `path`, or the nearest existing ancestor when the path is
    /// not created yet. `None` when the platform cannot say.
    fn volume_id(&self, path: &Path) -> Option<VolumeId>;

    /// Bytes an unprivileged writer can still use on that volume.
    fn available_bytes(&self, path: &Path) -> Option<u64>;
}

/// The real probe: the disk service's volume, with the drive or share on
/// Windows, and the canonical [`crate::disk::capacity::StorageCapacity`] for
/// free space. It answers for a root or folder as a whole, as the free-space
/// estimate needs. Whether one file is linked or copied is the move's own
/// per-file answer: a file on a volume whose reads cannot tell its files
/// apart, or a symbolic link on Windows, is copied even where this probe
/// names one volume for both roots.
#[derive(Debug, Clone, Copy, Default)]
pub struct SystemVolumeProbe;

impl VolumeProbe for SystemVolumeProbe {
    fn volume_id(&self, path: &Path) -> Option<VolumeId> {
        // The volume a move's execution reads to choose a rename: one that
        // names no volume is no answer, and the estimate counts a copy.
        let volume = crate::disk::Disk::process()
            .landing_volume_blocking(path)
            .filter(crate::disk::Mark::names_volume)?;
        #[cfg(windows)]
        {
            // Two drives or shares are two volumes whatever serials they
            // read as, compared in the form the move compares them.
            let prefix = crate::disk::Disk::drive_or_share(path)?;
            Some(VolumeId(format!("prefix:{prefix}|{}", volume.to_stored())))
        }
        #[cfg(not(windows))]
        Some(VolumeId(volume.to_stored()))
    }

    fn available_bytes(&self, path: &Path) -> Option<u64> {
        let existing = crate::disk::Disk::process().nearest_existing_blocking(path)?;
        crate::disk::capacity::StorageCapacity::process()
            .refresh_blocking(existing)
            .ok()
            .map(|space| space.available_bytes)
    }
}

/// What a free-space estimate needs to know.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FreeSpaceRequest {
    /// A path on the source volume.
    pub source_path: PathBuf,
    /// A path on the destination volume.
    pub destination_path: PathBuf,
    /// Bytes the operation will write at the destination.
    pub moved_bytes: u64,
    /// Bytes of source content the operation will recycle once its destination
    /// copy is verified.
    pub recycled_bytes: u64,
    /// The configured recycle-bin root (`recycle_bin.rs`'s `base_path`), or
    /// `None` when recycling is disabled or unavailable for this operation.
    pub recycle_base_path: Option<PathBuf>,
}

/// Free-space expectation stated in the preview.
///
/// Recycling is the subtle part: recycling a file on the *same* volume is a
/// rename and costs nothing, but a recycle bin configured on another volume
/// makes every recycled file a second full copy. That cost is part of what the
/// user must be told before confirming.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct FreeSpaceEstimate {
    /// Bytes that must be free on the destination volume.
    pub destination_required_bytes: u64,
    pub destination_available_bytes: Option<u64>,
    /// Bytes that must be free wherever the recycle bin lives. Zero when
    /// recycling is a same-volume rename or is unavailable.
    pub recycle_required_bytes: u64,
    pub recycle_available_bytes: Option<u64>,
    /// The move is a same-volume rename, so it needs no destination space.
    pub same_volume_move: bool,
    /// The recycle bin is on a different volume from the source, so recycling
    /// copies bytes instead of renaming them.
    pub recycle_on_other_volume: bool,
    /// The recycle bin's volume is the destination volume, so its cost adds to
    /// the destination requirement rather than standing on its own.
    pub recycle_shares_destination_volume: bool,
    /// Recycling is configured and available for this operation.
    pub recycling_available: bool,
    /// The volumes behind this estimate were actually probed. An unprobed
    /// estimate reports "unknown", never "enough space".
    pub probed: bool,
}

impl FreeSpaceEstimate {
    /// The estimate for a plan whose volumes have not been probed. Everything is
    /// unknown rather than optimistic: [`Self::sufficient`] answers `None`, and
    /// the caller must surface "could not determine" instead of "enough space".
    pub fn unknown() -> Self {
        Self {
            destination_required_bytes: 0,
            destination_available_bytes: None,
            recycle_required_bytes: 0,
            recycle_available_bytes: None,
            same_volume_move: false,
            recycle_on_other_volume: false,
            recycle_shares_destination_volume: false,
            recycling_available: false,
            probed: false,
        }
    }

    /// Total bytes that must be free on the destination volume, including the
    /// recycle-copy cost when the bin shares that volume.
    pub fn destination_total_required_bytes(&self) -> u64 {
        if self.recycle_shares_destination_volume {
            self.destination_required_bytes
                .saturating_add(self.recycle_required_bytes)
        } else {
            self.destination_required_bytes
        }
    }

    /// `None` when the estimate was never probed, or when any volume the plan
    /// needs could not be measured — never a guess in either direction.
    pub fn sufficient(&self) -> Option<bool> {
        if !self.probed {
            return None;
        }
        let destination_required = self.destination_total_required_bytes();
        let destination_ok = if destination_required == 0 {
            true
        } else {
            self.destination_available_bytes? >= destination_required
        };

        let recycle_ok =
            if self.recycle_required_bytes == 0 || self.recycle_shares_destination_volume {
                true
            } else {
                self.recycle_available_bytes? >= self.recycle_required_bytes
            };

        Some(destination_ok && recycle_ok)
    }
}

/// Longer than this and the volume is hung, which for a preview is the same as
/// unprobeable: the estimate reads back unknown and the blocked thread finishes
/// on its own later. The same bound the executor's storage watch uses.
pub const FREE_SPACE_PROBE_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

/// [`estimate_free_space`] off the async runtime.
///
/// The system probe stats and `statvfs`es the real filesystem, and a hung
/// network mount answers neither. That must stall a blocking thread, bounded by
/// [`FREE_SPACE_PROBE_TIMEOUT`], never the worker rendering the preview.
pub async fn estimate_free_space_off_runtime<P>(
    request: FreeSpaceRequest,
    probe: P,
) -> FreeSpaceEstimate
where
    P: VolumeProbe + 'static,
{
    estimate_free_space_within(request, probe, FREE_SPACE_PROBE_TIMEOUT).await
}

/// [`estimate_free_space_off_runtime`] with the bound injectable for tests.
async fn estimate_free_space_within<P>(
    request: FreeSpaceRequest,
    probe: P,
    timeout: std::time::Duration,
) -> FreeSpaceEstimate
where
    P: VolumeProbe + 'static,
{
    let probe_task = tokio::task::spawn_blocking(move || estimate_free_space(&request, &probe));
    match tokio::time::timeout(timeout, probe_task).await {
        Ok(Ok(estimate)) => estimate,
        Ok(Err(error)) => {
            tracing::warn!(error = %error, "free-space probe task failed; the preview reports free space as unknown");
            FreeSpaceEstimate::unknown()
        }
        Err(_) => {
            tracing::warn!(
                timeout_ms = timeout.as_millis() as u64,
                "free-space probe did not answer in time; the preview reports free space as unknown"
            );
            FreeSpaceEstimate::unknown()
        }
    }
}

/// Estimates the free space an operation needs, including the recycle-bin cost
/// when the bin is on another volume.
pub fn estimate_free_space(
    request: &FreeSpaceRequest,
    probe: &dyn VolumeProbe,
) -> FreeSpaceEstimate {
    let source_volume = probe.volume_id(&request.source_path);
    let destination_volume = probe.volume_id(&request.destination_path);
    let same_volume_move = match (&source_volume, &destination_volume) {
        (Some(source), Some(destination)) => source == destination,
        _ => false,
    };

    let destination_required_bytes = if same_volume_move {
        0
    } else {
        request.moved_bytes
    };

    let recycle_volume = request
        .recycle_base_path
        .as_ref()
        .and_then(|path| probe.volume_id(path));
    let recycling_available = request.recycle_base_path.is_some();
    let recycle_on_other_volume = match (&source_volume, &recycle_volume) {
        (Some(source), Some(recycle)) => source != recycle,
        // An unprobeable recycle path is treated as a separate volume: the
        // pessimistic reading is the safe one for a space warning.
        (_, None) => recycling_available,
        (None, Some(_)) => recycling_available,
    };
    let recycle_required_bytes = if recycle_on_other_volume {
        request.recycled_bytes
    } else {
        0
    };
    let recycle_shares_destination_volume = match (&destination_volume, &recycle_volume) {
        (Some(destination), Some(recycle)) => recycle_on_other_volume && destination == recycle,
        _ => false,
    };

    FreeSpaceEstimate {
        destination_required_bytes,
        destination_available_bytes: if destination_required_bytes == 0 {
            None
        } else {
            probe.available_bytes(&request.destination_path)
        },
        recycle_required_bytes,
        recycle_available_bytes: if recycle_required_bytes == 0 {
            None
        } else {
            request
                .recycle_base_path
                .as_ref()
                .and_then(|path| probe.available_bytes(path))
        },
        same_volume_move,
        recycle_on_other_volume,
        recycle_shares_destination_volume,
        recycling_available,
        probed: true,
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use super::*;

    use std::collections::HashMap;

    fn header() -> LocationPlanHeader {
        LocationPlanHeader::new(
            LocationOperationType::RootMove,
            LocationExecutionMode::MoveWithScryer,
        )
        .with_source(Some("library-a".to_string()), Some("root-1".to_string()))
        .with_destination(Some("library-a".to_string()), Some("root-2".to_string()))
        .with_selection(["title-2".to_string(), "title-1".to_string()])
    }

    fn move_item(title: &str, source: &str, destination: &str, size: u64) -> PlanItem {
        PlanItem::new(PlanItemKind::Move)
            .with_title(title)
            .with_paths(Some(source), Some(destination))
            .with_size(size)
    }

    /// A probe whose answers are dictated by the test, so volume relationships
    /// are exercised without real mounts.
    struct FakeProbe {
        volumes: HashMap<PathBuf, &'static str>,
        available: HashMap<PathBuf, u64>,
    }

    impl VolumeProbe for FakeProbe {
        fn volume_id(&self, path: &Path) -> Option<VolumeId> {
            self.volumes
                .get(path)
                .map(|value| VolumeId((*value).to_string()))
        }

        fn available_bytes(&self, path: &Path) -> Option<u64> {
            self.available.get(path).copied()
        }
    }

    fn fake_probe(volumes: &[(&str, &'static str)], available: &[(&str, u64)]) -> FakeProbe {
        FakeProbe {
            volumes: volumes
                .iter()
                .map(|(path, volume)| (PathBuf::from(path), *volume))
                .collect(),
            available: available
                .iter()
                .map(|(path, bytes)| (PathBuf::from(path), *bytes))
                .collect(),
        }
    }

    #[test]
    fn the_same_plan_always_fingerprints_the_same_way() {
        let items = vec![
            move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10),
            move_item("title-2", "/src/b.mkv", "/dst/b.mkv", 20),
        ];
        let mut builder = LocationPlanBuilder::new(header());
        builder.extend(items.clone());
        let first = builder.build().unwrap();

        let mut rebuilt = LocationPlanBuilder::new(header());
        rebuilt.extend(items);
        assert_eq!(first.fingerprint, rebuilt.build().unwrap().fingerprint);
    }

    /// FR-081 for US7: the merge decision is catalog state no plan item spells
    /// out, so it is hashed in its own right. A destination that gains an
    /// episode between preview and start changes the identity map, changes the
    /// summary, and voids the confirmation.
    #[test]
    fn a_changed_merge_summary_invalidates_the_confirmation() {
        let items = vec![move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10)];
        let summary = |history_rows: i64| MergePreviewSummary {
            source_title_id: "title-1".to_string(),
            destination_title_id: "destination".to_string(),
            history_rows_carried: history_rows,
            ..MergePreviewSummary::default()
        };

        let mut without = LocationPlanBuilder::new(header());
        without.extend(items.clone());
        let without = without.build().unwrap();

        let mut with = LocationPlanBuilder::new(header());
        with.extend(items.clone());
        with.merge(summary(9));
        let with = with.build().unwrap();

        let mut changed = LocationPlanBuilder::new(header());
        changed.extend(items);
        changed.merge(summary(11));
        let changed = changed.build().unwrap();

        assert_ne!(without.fingerprint, with.fingerprint);
        assert_ne!(with.fingerprint, changed.fingerprint);
        assert_eq!(with.merges.len(), 1);
        assert!(without.merges.is_empty());
    }

    #[test]
    fn a_changed_destination_or_selection_invalidates_the_confirmation() {
        let items = vec![move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10)];
        let mut builder = LocationPlanBuilder::new(header());
        builder.extend(items.clone());
        let plan = builder.build().unwrap();

        let mut moved_destination = LocationPlanBuilder::new(
            header().with_destination(Some("library-a".to_string()), Some("root-3".to_string())),
        );
        moved_destination.extend(items.clone());
        assert_ne!(
            plan.fingerprint,
            moved_destination.build().unwrap().fingerprint
        );

        let mut changed_selection =
            LocationPlanBuilder::new(header().with_selection(["title-1".to_string()]));
        changed_selection.extend(items.clone());
        assert_ne!(
            plan.fingerprint,
            changed_selection.build().unwrap().fingerprint
        );

        let mut changed_item = LocationPlanBuilder::new(header());
        changed_item.push(move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 11));
        assert_ne!(plan.fingerprint, changed_item.build().unwrap().fingerprint);
    }

    #[test]
    fn selection_order_is_not_part_of_the_plan_identity() {
        let items = vec![move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10)];
        let mut forward = LocationPlanBuilder::new(
            header().with_selection(["title-1".to_string(), "title-2".to_string()]),
        );
        forward.extend(items.clone());
        let mut reversed = LocationPlanBuilder::new(
            header().with_selection(["title-2".to_string(), "title-1".to_string()]),
        );
        reversed.extend(items);
        assert_eq!(
            forward.build().unwrap().fingerprint,
            reversed.build().unwrap().fingerprint
        );
    }

    #[test]
    fn sampling_never_changes_the_fingerprint_or_the_counts() {
        let items: Vec<PlanItem> = Vec::from_fn(80, |index| {
            move_item(
                &format!("title-{index}"),
                &format!("/src/{index}.mkv"),
                &format!("/dst/{index}.mkv"),
                100,
            )
        });

        let mut full = LocationPlanBuilder::new(header());
        full.extend(items.clone());
        let full_plan = full.build().unwrap();

        let mut sampled = LocationPlanBuilder::new(header());
        sampled.extend(items).sample_limit(5);
        let sampled_plan = sampled.build().unwrap();

        assert_eq!(full_plan.fingerprint, sampled_plan.fingerprint);
        assert_eq!(sampled_plan.counts.items_total, 80);
        assert_eq!(sampled_plan.counts.titles_total, 80);
        assert_eq!(sampled_plan.counts.bytes_total, 8_000);

        let section = sampled_plan
            .section(PlanItemKind::Move)
            .expect("the plan should have a move section");
        assert_eq!(section.items.total, 80);
        assert_eq!(section.items.items.len(), 5);
        assert!(!section.items.is_complete());
        assert_eq!(section.bytes_total, 8_000);

        let complete_section = full_plan
            .section(PlanItemKind::Move)
            .expect("the plan should have a move section");
        assert_eq!(complete_section.items.items.len(), 25);
    }

    #[test]
    fn every_kind_is_counted_even_when_it_is_not_sampled() {
        let mut builder = LocationPlanBuilder::new(header());
        builder.extend([
            move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10),
            PlanItem::new(PlanItemKind::Dedup).with_title("title-1"),
            PlanItem::new(PlanItemKind::Blocked)
                .with_title("title-2")
                .with_detail("an import is running"),
        ]);
        let plan = builder.build().unwrap();

        assert_eq!(plan.counts.for_kind(PlanItemKind::Move), 1);
        assert_eq!(plan.counts.for_kind(PlanItemKind::Dedup), 1);
        assert_eq!(plan.counts.for_kind(PlanItemKind::Blocked), 1);
        assert_eq!(plan.counts.for_kind(PlanItemKind::Merge), 0);
        assert!(plan.blocks_start());
    }

    #[test]
    fn only_cross_volume_moves_are_stated_as_verified() {
        let mut builder = LocationPlanBuilder::new(header());
        builder
            .verification_depth(VerificationDepth::Quick)
            .extend([
                move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10).with_same_volume(false),
                move_item("title-2", "/src/b.mkv", "/dst/b.mkv", 20).with_same_volume(true),
                PlanItem::new(PlanItemKind::CatalogChange).with_title("title-3"),
            ]);
        let plan = builder.build().unwrap();

        assert_eq!(plan.verification.depth, VerificationDepth::Quick);
        assert_eq!(plan.verification.files, 1);
        assert_eq!(plan.verification.bytes, 10);
        assert!(plan.verification.applies());
    }

    #[test]
    fn changing_verification_depth_refuses_the_previewed_confirmation() {
        let mut builder = LocationPlanBuilder::new(header());
        builder.push(move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10).with_same_volume(false));
        builder.verification_depth(VerificationDepth::Full);
        let previewed = builder.build().unwrap();
        let confirmation = PlanConfirmationRequest {
            fingerprint: previewed.fingerprint.clone(),
            typed_confirmation: None,
        };
        assert_eq!(previewed.confirm(&confirmation), Ok(()));

        builder.verification_depth(VerificationDepth::Quick);
        let changed = builder.build().unwrap();
        assert_ne!(previewed.fingerprint, changed.fingerprint);
        assert_eq!(
            changed.confirm(&confirmation),
            Err(PlanConfirmationError::Stale)
        );
        assert_eq!(
            previewed.counts, changed.counts,
            "only the verification promise changed"
        );
        assert_eq!(previewed.header, changed.header);
    }

    #[test]
    fn root_wide_operations_demand_the_typed_phrase() {
        let mut builder = LocationPlanBuilder::new(LocationPlanHeader::new(
            LocationOperationType::RootChange,
            LocationExecutionMode::MoveWithScryer,
        ));
        builder.push(move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10));
        let plan = builder.build().unwrap();

        assert!(plan.confirmation.requires_typed_confirmation());
        assert_eq!(
            plan.confirmation.typed_phrase.as_deref(),
            Some(LOCATION_TYPED_CONFIRMATION_PHRASE)
        );

        let missing = PlanConfirmationRequest {
            fingerprint: plan.fingerprint.clone(),
            typed_confirmation: None,
        };
        assert_eq!(
            plan.confirm(&missing),
            Err(PlanConfirmationError::TypedConfirmationRequired)
        );

        let wrong = PlanConfirmationRequest {
            fingerprint: plan.fingerprint.clone(),
            typed_confirmation: Some("move".to_string()),
        };
        assert_eq!(
            plan.confirm(&wrong),
            Err(PlanConfirmationError::TypedConfirmationMismatch)
        );

        let right = PlanConfirmationRequest {
            fingerprint: plan.fingerprint.clone(),
            typed_confirmation: Some(format!("  {LOCATION_TYPED_CONFIRMATION_PHRASE}  ")),
        };
        assert_eq!(plan.confirm(&right), Ok(()));

        let stale = PlanConfirmationRequest {
            fingerprint: PlanFingerprint("something-else".to_string()),
            typed_confirmation: Some(LOCATION_TYPED_CONFIRMATION_PHRASE.to_string()),
        };
        assert_eq!(plan.confirm(&stale), Err(PlanConfirmationError::Stale));
    }

    #[test]
    fn a_plain_operation_confirms_without_a_phrase_but_not_while_blocked() {
        let mut builder = LocationPlanBuilder::new(header());
        builder.push(move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10));
        let plan = builder.build().unwrap();
        let request = PlanConfirmationRequest {
            fingerprint: plan.fingerprint.clone(),
            typed_confirmation: None,
        };
        assert_eq!(plan.confirm(&request), Ok(()));

        let mut blocked_builder = LocationPlanBuilder::new(header());
        blocked_builder.extend([
            move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10),
            PlanItem::new(PlanItemKind::Blocked)
                .with_title("title-2")
                .with_detail("a download is active"),
        ]);
        let blocked = blocked_builder.build().unwrap();
        let blocked_request = PlanConfirmationRequest {
            fingerprint: blocked.fingerprint.clone(),
            typed_confirmation: None,
        };
        assert_eq!(
            blocked.confirm(&blocked_request),
            Err(PlanConfirmationError::Blocked)
        );
    }

    /// FR-080: a measured shortfall refuses the confirmation. Starting anyway
    /// would fill the destination volume and strand a title halfway through it,
    /// which is exactly the state the whole subsystem exists to avoid.
    #[test]
    fn a_measured_shortfall_refuses_the_confirmation_but_an_unknown_one_does_not() {
        let probe = fake_probe(&[("/src", "vol-a"), ("/dst", "vol-b")], &[("/dst", 9)]);
        let short = estimate_free_space(
            &FreeSpaceRequest {
                source_path: PathBuf::from("/src"),
                destination_path: PathBuf::from("/dst"),
                moved_bytes: 10,
                recycled_bytes: 0,
                recycle_base_path: None,
            },
            &probe,
        );
        assert_eq!(short.sufficient(), Some(false));

        let mut builder = LocationPlanBuilder::new(header());
        builder.push(move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10));
        builder.free_space(short);
        let plan = builder.build().unwrap();
        assert_eq!(
            plan.confirm(&PlanConfirmationRequest {
                fingerprint: plan.fingerprint.clone(),
                typed_confirmation: None,
            }),
            Err(PlanConfirmationError::InsufficientSpace)
        );
        assert_eq!(
            PlanConfirmationError::InsufficientSpace.as_str(),
            "insufficient_space"
        );

        // An unprobed volume answers "unknown", and unknown is startable: a
        // destination Scryer cannot stat is not a destination it may refuse.
        let mut unknown_builder = LocationPlanBuilder::new(header());
        unknown_builder.push(move_item("title-1", "/src/a.mkv", "/dst/a.mkv", 10));
        unknown_builder.free_space(FreeSpaceEstimate::unknown());
        let unknown = unknown_builder.build().unwrap();
        assert_eq!(unknown.free_space.sufficient(), None);
        assert_eq!(
            unknown.confirm(&PlanConfirmationRequest {
                fingerprint: unknown.fingerprint.clone(),
                typed_confirmation: None,
            }),
            Ok(())
        );
    }

    #[test]
    fn a_same_volume_move_needs_no_destination_space() {
        let probe = fake_probe(&[("/src", "vol-a"), ("/dst", "vol-a")], &[("/dst", 1_000)]);
        let estimate = estimate_free_space(
            &FreeSpaceRequest {
                source_path: PathBuf::from("/src"),
                destination_path: PathBuf::from("/dst"),
                moved_bytes: 5_000,
                recycled_bytes: 0,
                recycle_base_path: None,
            },
            &probe,
        );

        assert!(estimate.same_volume_move);
        assert_eq!(estimate.destination_required_bytes, 0);
        assert_eq!(estimate.sufficient(), Some(true));
    }

    #[test]
    fn a_cross_volume_move_requires_the_moved_bytes_at_the_destination() {
        let probe = fake_probe(&[("/src", "vol-a"), ("/dst", "vol-b")], &[("/dst", 4_999)]);
        let request = FreeSpaceRequest {
            source_path: PathBuf::from("/src"),
            destination_path: PathBuf::from("/dst"),
            moved_bytes: 5_000,
            recycled_bytes: 0,
            recycle_base_path: None,
        };
        let estimate = estimate_free_space(&request, &probe);

        assert!(!estimate.same_volume_move);
        assert_eq!(estimate.destination_required_bytes, 5_000);
        assert_eq!(estimate.sufficient(), Some(false));

        let roomy = fake_probe(&[("/src", "vol-a"), ("/dst", "vol-b")], &[("/dst", 5_000)]);
        assert_eq!(
            estimate_free_space(&request, &roomy).sufficient(),
            Some(true)
        );
    }

    #[test]
    fn a_recycle_bin_on_another_volume_adds_a_second_copy_cost() {
        let probe = fake_probe(
            &[("/src", "vol-a"), ("/dst", "vol-b"), ("/recycle", "vol-c")],
            &[("/dst", 10_000), ("/recycle", 100)],
        );
        let estimate = estimate_free_space(
            &FreeSpaceRequest {
                source_path: PathBuf::from("/src"),
                destination_path: PathBuf::from("/dst"),
                moved_bytes: 5_000,
                recycled_bytes: 2_000,
                recycle_base_path: Some(PathBuf::from("/recycle")),
            },
            &probe,
        );

        assert!(estimate.recycle_on_other_volume);
        assert!(!estimate.recycle_shares_destination_volume);
        assert_eq!(estimate.recycle_required_bytes, 2_000);
        assert_eq!(estimate.recycle_available_bytes, Some(100));
        // The destination has room; the recycle volume does not.
        assert_eq!(estimate.sufficient(), Some(false));
    }

    #[test]
    fn a_same_volume_recycle_bin_costs_nothing_extra() {
        let probe = fake_probe(
            &[
                ("/src", "vol-a"),
                ("/dst", "vol-b"),
                ("/src/.recycle", "vol-a"),
            ],
            &[("/dst", 10_000)],
        );
        let estimate = estimate_free_space(
            &FreeSpaceRequest {
                source_path: PathBuf::from("/src"),
                destination_path: PathBuf::from("/dst"),
                moved_bytes: 5_000,
                recycled_bytes: 2_000,
                recycle_base_path: Some(PathBuf::from("/src/.recycle")),
            },
            &probe,
        );

        assert!(!estimate.recycle_on_other_volume);
        assert_eq!(estimate.recycle_required_bytes, 0);
        assert_eq!(estimate.sufficient(), Some(true));
    }

    #[test]
    fn a_recycle_bin_on_the_destination_volume_adds_to_the_destination_requirement() {
        let probe = fake_probe(
            &[
                ("/src", "vol-a"),
                ("/dst", "vol-b"),
                ("/dst/.recycle", "vol-b"),
            ],
            &[("/dst", 6_000), ("/dst/.recycle", 6_000)],
        );
        let estimate = estimate_free_space(
            &FreeSpaceRequest {
                source_path: PathBuf::from("/src"),
                destination_path: PathBuf::from("/dst"),
                moved_bytes: 5_000,
                recycled_bytes: 2_000,
                recycle_base_path: Some(PathBuf::from("/dst/.recycle")),
            },
            &probe,
        );

        assert!(estimate.recycle_on_other_volume);
        assert!(estimate.recycle_shares_destination_volume);
        assert_eq!(estimate.destination_total_required_bytes(), 7_000);
        assert_eq!(estimate.sufficient(), Some(false));
    }

    #[test]
    fn an_unmeasurable_volume_answers_unknown_rather_than_enough() {
        let probe = fake_probe(&[("/src", "vol-a"), ("/dst", "vol-b")], &[]);
        let estimate = estimate_free_space(
            &FreeSpaceRequest {
                source_path: PathBuf::from("/src"),
                destination_path: PathBuf::from("/dst"),
                moved_bytes: 5_000,
                recycled_bytes: 0,
                recycle_base_path: None,
            },
            &probe,
        );
        assert_eq!(estimate.sufficient(), None);
        assert_eq!(FreeSpaceEstimate::unknown().sufficient(), None);
    }

    #[test]
    fn expected_partials_are_resumable_while_foreign_changes_are_stale() {
        for change in [
            PlanInputChange::CatalogInput,
            PlanInputChange::UnprocessedSourceItem,
            PlanInputChange::Selection,
            PlanInputChange::Destination,
        ] {
            assert!(change.is_stale(), "{change:?} should invalidate the plan");
        }
        for change in [
            PlanInputChange::VerifiedDestinationFile,
            PlanInputChange::ExpectedDestinationPartial,
            PlanInputChange::SettledSourceItem,
        ] {
            assert!(!change.is_stale(), "{change:?} should stay resumable");
        }
    }

    /// A probe blocked inside a hung mount answers nothing; the preview must
    /// say "unknown" and move on rather than wait on it. It stays blocked until
    /// the test drops the sender, so a late answer can never race the bound.
    struct HungProbe(std::sync::Mutex<std::sync::mpsc::Receiver<()>>);

    impl VolumeProbe for HungProbe {
        fn volume_id(&self, _path: &Path) -> Option<VolumeId> {
            let _ = self.0.lock().expect("hung probe gate").recv();
            Some(VolumeId("late".to_string()))
        }

        fn available_bytes(&self, _path: &Path) -> Option<u64> {
            Some(1)
        }
    }

    #[tokio::test]
    async fn a_hung_volume_probe_reports_free_space_as_unknown_within_the_bound() {
        let request = FreeSpaceRequest {
            source_path: PathBuf::from("/src"),
            destination_path: PathBuf::from("/dst"),
            moved_bytes: 10,
            recycled_bytes: 10,
            recycle_base_path: None,
        };
        let (release_probe, probe_gate) = std::sync::mpsc::channel();
        // The probe never answers while the estimate runs, so only the bound
        // can end it; a preview that waited on the probe would hang here.
        let estimate = crate::test_wait::within_deadline(
            "the preview to give up on the hung probe",
            estimate_free_space_within(
                request.clone(),
                HungProbe(std::sync::Mutex::new(probe_gate)),
                std::time::Duration::from_millis(20),
            ),
        )
        .await;
        drop(release_probe);
        assert_eq!(estimate, FreeSpaceEstimate::unknown());

        // A probe that answers in time is the ordinary estimate, unchanged.
        let quick = FakeProbe {
            volumes: HashMap::from([(PathBuf::from("/src"), "a"), (PathBuf::from("/dst"), "b")]),
            available: HashMap::from([(PathBuf::from("/dst"), 100)]),
        };
        let expected = estimate_free_space(&request, &quick);
        let bounded =
            estimate_free_space_within(request, quick, crate::test_wait::TEST_WAIT_DEADLINE).await;
        assert_eq!(bounded, expected);
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod fingerprint_golden_tests {
    use super::*;

    use crate::location::merge::MergedMediaRole;
    use crate::location::merge::map::{MergeBlockReason, MergeBlockedRecord};
    use crate::location::merge::roles::{MediaRoleChange, RoleChangeReason};
    use crate::location::merge::summary::MergeQualityProfileBlock;

    fn full_header() -> LocationPlanHeader {
        LocationPlanHeader::new(
            LocationOperationType::CrossLibraryTransfer,
            LocationExecutionMode::MoveWithScryer,
        )
        .with_source(Some("library-a".to_string()), Some("root-1".to_string()))
        .with_destination(Some("library-b".to_string()), Some("root-2".to_string()))
        .with_selection(["title-2".to_string(), "title-1".to_string()])
    }

    fn full_item() -> PlanItem {
        PlanItem {
            kind: PlanItemKind::Rename,
            title_id: Some("title-1".to_string()),
            media_file_id: Some("file-1".to_string()),
            source_path: Some("/src/Show/a.mkv".to_string()),
            destination_path: Some("/dst/Show/a (2).mkv".to_string()),
            size_bytes: 9_007_199_254_740_993,
            same_volume: Some(false),
            reason_code: Some("collision_rename".to_string()),
            detail: Some("quote \" and \u{e9}".to_string()),
            folder_scoped: true,
        }
    }

    fn full_merge() -> MergePreviewSummary {
        MergePreviewSummary {
            source_title_id: "title-1".to_string(),
            destination_title_id: "title-9".to_string(),
            destination_title_name: Some("Destination".to_string()),
            source_library_id: Some("library-a".to_string()),
            destination_library_id: None,
            media_files_repointed: 4,
            role_changes: vec![
                MediaRoleChange {
                    file_id: "file-in".to_string(),
                    source_episode_id: Some("s-e1".to_string()),
                    destination_episode_id: Some("d-e1".to_string()),
                    previous_role: MergedMediaRole::Primary,
                    new_role: MergedMediaRole::Additional,
                    reason: RoleChangeReason::DestinationPrimaryRetained,
                    file_name: Some("Sample.S01E01.mkv".to_string()),
                    episode_label: Some("S01E01".to_string()),
                },
                MediaRoleChange {
                    file_id: "file-two".to_string(),
                    source_episode_id: None,
                    destination_episode_id: None,
                    previous_role: MergedMediaRole::Additional,
                    new_role: MergedMediaRole::Primary,
                    reason: RoleChangeReason::CollapsedSourceEpisodes,
                    file_name: None,
                    episode_label: None,
                },
            ],
            role_demotions: 1,
            history_rows_carried: -3,
            source_records_dropped: 2,
            blocked: vec![MergeBlockedRecord {
                table: "episodes".to_string(),
                reason: MergeBlockReason::UnmappedEpisode,
                source_id: "s-e2".to_string(),
                detail: "no match".to_string(),
            }],
            quality_profile_blocks: vec![MergeQualityProfileBlock {
                file_id: "file-q".to_string(),
                file_name: Some("q.mkv".to_string()),
                profile_slot: scryer_domain::ProfileSlot::parse_added("q0123456789abcdef")
                    .expect("generated key form"),
            }],
        }
    }

    /// The plan fingerprint confirms a preview before files move or are
    /// recycled. Pinned over a plan that sets every field, and over one that
    /// leaves every optional field out.
    #[test]
    fn location_plan_fingerprint_is_pinned() {
        let items = vec![full_item(), PlanItem::new(PlanItemKind::NoOp)];
        let merges = vec![full_merge(), MergePreviewSummary::default()];
        assert_eq!(
            serde_json::to_string(&(&full_header(), &items, &merges, VerificationDepth::Full))
                .unwrap(),
            r#"[{"operation_type":"cross_library_transfer","mode":"move_with_scryer","source_library_id":"library-a","destination_library_id":"library-b","source_root_id":"root-1","destination_root_id":"root-2","selection":["title-1","title-2"]},[{"kind":"rename","title_id":"title-1","media_file_id":"file-1","source_path":"/src/Show/a.mkv","destination_path":"/dst/Show/a (2).mkv","size_bytes":9007199254740993,"same_volume":false,"reason_code":"collision_rename","detail":"quote \" and é","folder_scoped":true},{"kind":"no_op","title_id":null,"media_file_id":null,"source_path":null,"destination_path":null,"size_bytes":0,"same_volume":null,"reason_code":null,"detail":null,"folder_scoped":false}],[{"source_title_id":"title-1","destination_title_id":"title-9","destination_title_name":"Destination","source_library_id":"library-a","destination_library_id":null,"media_files_repointed":4,"role_changes":[{"file_id":"file-in","source_episode_id":"s-e1","destination_episode_id":"d-e1","previous_role":"primary","new_role":"additional","reason":"destination_primary_retained","file_name":"Sample.S01E01.mkv","episode_label":"S01E01"},{"file_id":"file-two","source_episode_id":null,"destination_episode_id":null,"previous_role":"additional","new_role":"primary","reason":"collapsed_source_episodes","file_name":null,"episode_label":null}],"role_demotions":1,"history_rows_carried":-3,"source_records_dropped":2,"blocked":[{"table":"episodes","reason":"unmapped_episode","source_id":"s-e2","detail":"no match"}],"quality_profile_blocks":[{"file_id":"file-q","file_name":"q.mkv","profile_slot":"q0123456789abcdef"}]},{"source_title_id":"","destination_title_id":"","destination_title_name":null,"source_library_id":null,"destination_library_id":null,"media_files_repointed":0,"role_changes":[],"role_demotions":0,"history_rows_carried":0,"source_records_dropped":0,"blocked":[]}],"full"]"#
        );
        assert_eq!(
            build_plan_fingerprint(&full_header(), &items, &merges, VerificationDepth::Full)
                .unwrap()
                .0,
            "48063573556b8db74ead4223f5c400d46f557be3b70acb36d61db1f93c7e2270"
        );
        let bare = LocationPlanHeader::new(
            LocationOperationType::FolderConsolidation,
            LocationExecutionMode::CatalogOnly,
        );
        assert_eq!(
            build_plan_fingerprint(&bare, &[], &[], VerificationDepth::Quick)
                .unwrap()
                .0,
            "726541905e494b9a25a6756351535a408007df9782429cf166167b07b2215654"
        );
    }

    /// Every enum variant that reaches the fingerprint is pinned to its token.
    #[test]
    fn location_plan_enum_tokens_are_pinned() {
        fn token<T: Serialize>(value: T) -> String {
            serde_json::to_string(&value).unwrap()
        }
        let operations = [
            (
                LocationOperationType::FolderConsolidation,
                "folder_consolidation",
            ),
            (LocationOperationType::FolderKeepOne, "folder_keep_one"),
            (
                LocationOperationType::FolderReassignment,
                "folder_reassignment",
            ),
            (
                LocationOperationType::TitleFolderRecovery,
                "title_folder_recovery",
            ),
            (LocationOperationType::RootMove, "root_move"),
            (LocationOperationType::RootChange, "root_change"),
            (
                LocationOperationType::RootConsolidation,
                "root_consolidation",
            ),
            (
                LocationOperationType::CrossLibraryTransfer,
                "cross_library_transfer",
            ),
        ];
        for (value, expected) in operations {
            assert_eq!(token(value), format!("\"{expected}\""));
        }
        let modes = [
            (LocationExecutionMode::MoveWithScryer, "move_with_scryer"),
            (
                LocationExecutionMode::CopyPreserveSources,
                "copy_preserve_sources",
            ),
            (LocationExecutionMode::UserMovedFiles, "user_moved_files"),
            (LocationExecutionMode::CatalogOnly, "catalog_only"),
        ];
        for (value, expected) in modes {
            assert_eq!(token(value), format!("\"{expected}\""));
        }
        let kinds = [
            (PlanItemKind::Move, "move"),
            (PlanItemKind::Rename, "rename"),
            (PlanItemKind::Merge, "merge"),
            (PlanItemKind::Dedup, "dedup"),
            (PlanItemKind::CatalogChange, "catalog_change"),
            (PlanItemKind::RoleChange, "role_change"),
            (PlanItemKind::NoOp, "no_op"),
            (PlanItemKind::Blocked, "blocked"),
            (PlanItemKind::UnmanagedContent, "unmanaged_content"),
            (PlanItemKind::Warning, "warning"),
        ];
        for (value, expected) in kinds {
            assert_eq!(token(value), format!("\"{expected}\""));
        }
        assert_eq!(token(VerificationDepth::Full), "\"full\"");
        assert_eq!(token(VerificationDepth::Quick), "\"quick\"");
        assert_eq!(token(MergedMediaRole::Primary), "\"primary\"");
        assert_eq!(token(MergedMediaRole::Additional), "\"additional\"");
        let reasons = [
            (
                RoleChangeReason::DestinationPrimaryRetained,
                "destination_primary_retained",
            ),
            (
                RoleChangeReason::SourcePrimaryAlreadyClaimed,
                "source_primary_already_claimed",
            ),
            (
                RoleChangeReason::CollapsedSourceEpisodes,
                "collapsed_source_episodes",
            ),
        ];
        for (value, expected) in reasons {
            assert_eq!(token(value), format!("\"{expected}\""));
        }
        let blocks = [
            MergeBlockReason::UnmappedEpisode,
            MergeBlockReason::AmbiguousDestinationEpisode,
            MergeBlockReason::AmbiguousSourceEpisode,
            MergeBlockReason::UnidentifiableEpisode,
            MergeBlockReason::UnmappedCollection,
            MergeBlockReason::AmbiguousDestinationCollection,
            MergeBlockReason::AmbiguousSourceCollection,
            MergeBlockReason::UnmappedSeriesMovieLink,
            MergeBlockReason::AmbiguousDestinationSeriesMovieLink,
            MergeBlockReason::AmbiguousSourceSeriesMovieLink,
            MergeBlockReason::ResumableOperationHoldsSource,
            MergeBlockReason::ActiveManualImportSelection,
            MergeBlockReason::ActiveAcquisitionWork,
        ];
        let block_tokens = [
            "unmapped_episode",
            "ambiguous_destination_episode",
            "ambiguous_source_episode",
            "unidentifiable_episode",
            "unmapped_collection",
            "ambiguous_destination_collection",
            "ambiguous_source_collection",
            "unmapped_series_movie_link",
            "ambiguous_destination_series_movie_link",
            "ambiguous_source_series_movie_link",
            "resumable_operation_holds_source",
            "active_manual_import_selection",
            "active_acquisition_work",
        ];
        for (value, expected) in blocks.into_iter().zip(block_tokens) {
            assert_eq!(token(value), format!("\"{expected}\""));
        }
    }
}
