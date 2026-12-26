//! Refusals of discovery requests and context changes.
//!
//! Each one travels beside the English sentence as `extensions.reason`, so a
//! client can say the same thing in its own language instead of showing or
//! matching the sentence. A name states the condition, never the wording, and
//! is API once released: reword a sentence freely, but do not rename or reuse
//! its reason.

crate::reason_codes! {
    /// Every reason a discovery refusal can name.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum DiscoveryReason {
        /// A pending discovery removal is missing its subject key.
        PendingDiscoveryRemovalMissingSubjectKey => "DISCOVERY_PENDING_DISCOVERY_REMOVAL_MISSING_SUBJECT_KEY",
        /// A pending discovery rematch is missing its previous subject key.
        PendingDiscoveryRematchMissingPreviousSubjectKey => "DISCOVERY_PENDING_DISCOVERY_REMATCH_MISSING_PREVIOUS_SUBJECT_KEY",
        /// A pending discovery change is missing its subject key.
        PendingDiscoveryChangeMissingSubjectKey => "DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_SUBJECT_KEY",
        /// A pending discovery change is missing its raw subject JSON.
        PendingDiscoveryChangeMissingRawSubjectJson => "DISCOVERY_PENDING_DISCOVERY_CHANGE_MISSING_RAW_SUBJECT_JSON",
        /// A pending discovery change has invalid raw subject JSON.
        PendingDiscoveryChangeInvalidRawSubjectJson => "DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_RAW_SUBJECT_JSON",
        /// A pending discovery change has invalid previous subject JSON.
        PendingDiscoveryChangeInvalidPreviousSubjectJson => "DISCOVERY_PENDING_DISCOVERY_CHANGE_INVALID_PREVIOUS_SUBJECT_JSON",
        /// A discovery context change type is not supported.
        ContextChangeTypeUnsupported => "DISCOVERY_CONTEXT_CHANGE_TYPE_UNSUPPORTED",
        /// Discovery home hero was not found.
        HomeHeroNotFound => "DISCOVERY_HOME_HERO_NOT_FOUND",
        /// The discovery incremental reload resolves to more than 250 changed subjects, above the SMG limit.
        IncrementalReloadResolvesChangedSubjectsAboveSmgLimit => "DISCOVERY_INCREMENTAL_RELOAD_RESOLVES_CHANGED_SUBJECTS_ABOVE_SMG_LIMIT",
        /// A neighbours anchor is not a discovery target key the server knows.
        NeighborTargetKeyUnsupported => "DISCOVERY_NEIGHBOR_TARGET_KEY_UNSUPPORTED",
        /// A neighbours anchor names a movie for a series facet, or a series for
        /// the movie facet.
        NeighborTargetKeyFacetMismatch => "DISCOVERY_NEIGHBOR_TARGET_KEY_FACET_MISMATCH",
    }
}
