//! The single import decision.
//!
//! One function, [`decide_import`], answers the only question the import gate
//! actually asks: *may these bytes take this scope, and if not, what happens to
//! the release?* Every completed-download path — episode, title, series-movie
//! link, and each member of a pack — goes through it.
//!
//! ## Where this sits in the loop
//!
//! ```text
//! Grabbed ──download completes──▶ ImportGate ──admit──▶ Occupied | Satisfied
//!                                            ──reject──▶ Rejected  (blocklist + reopen)
//!                                            ──hold────▶ Held      (operator decides)
//! ```
//!
//! `decide_import` *is* the ImportGate transition. Everything before
//! it is path-specific plumbing (which file, which destination, which rename
//! tokens); everything after it is carrying out the plan. The three paths used
//! to hand-assemble this sequence, which is how they drifted: the title path
//! had no rejected-admission branch at all and fell through to a plain insert,
//! writing a *second primary file* for a movie it had just refused.
//!
//! ## The sequence, in order
//!
//! 1. Build the [`crate::admission::AdmissionSubject`] for the scope — the same
//!    builder the grab lanes use, so both sides measure the incumbent with the
//!    same canonical bar.
//! 2. Score the landed evidence **once**, before the occupancy branch: the truth
//!    verdict is a fact about the release, not about the scope.
//! 3. Apply the verdict under the submission origin's guard policy, unless an
//!    explicit manual import asked for the bypass.
//! 4. Run [`crate::admission::evaluate_admission`] — the same comparator the
//!    grab used, under the import policy (ties accepted, no floor, no churn
//!    threshold).
//! 5. Resolve the displaced incumbent *rows* by id from the caller's list. A
//!    subject that says "occupied" against a list that has no matching row is a
//!    rejection, never a panic.
//!
//! ## What is deliberately not a rejection
//!
//! **`!analyzed.allowed` on its own.** A profile block that fires on the file's
//! evidence *and* on the release name is the profile refusing the release, which
//! is a grab-side decision; Sonarr has no import-time allow-list gate at all and
//! neither does this. Only [`crate::canonical_scoring::TruthVerdict`] speaks
//! here. Automatic lanes burn guard failures so convergence can find another
//! release; operator-queued lanes hold them for manual import. A file whose
//! vetoes fired on both passes imports with its honest bar.
//!
//! **A tie.** Import is never stricter than grab on the same facts: the
//! bytes are already on disk, and discarding a file that merely matches the
//! incumbent wastes the download.

use crate::AppUseCase;
use crate::post_download_gate::{
    ImportGateReason, ImportRejectionReason, ImportedFileAcceptance, ImportedFileRejection,
    PostDownloadAcquisitionDecision, compute_post_download_acquisition_decision,
    resolve_truth_verdict_action_for_origin,
};
use crate::quality::canonical_context::ResolvedScoringContext;
use scryer_domain::{ImportSkipReason, Title};

crate::reason_codes! {
    /// Why Scryer itself wrote a blocklist entry. Stored as the entry's reason.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum BlocklistReason {
        /// The grab finished, but import refused its file as no better than the
        /// one the title already has, so grabbing it again would only repeat the
        /// download. The entry names no indexer.
        ImportNotAnUpgrade => "BLOCKLIST_IMPORT_NOT_AN_UPGRADE",
    }
}

/// The origin determines what a failed import guard costs the release.
/// Explicit manual import keeps its separate `operator_intent` bypass; this
/// value describes normal post-download guard handling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ImportOrigin {
    Automatic,
    /// A grab an operator queued without choosing what it replaces: a
    /// release grabbed with no title, matched to one only at import. Guard
    /// failures are held for review, and it is compared with the library copy
    /// like an automatic grab.
    OperatorQueued,
    /// A release a person chose for a title: an interactive grab, a release
    /// handed over with the title it adds, a saved candidate queued by hand,
    /// or a chosen replacement. It wins against the library copy.
    OperatorChosen,
    /// A download Scryer never submitted: someone added it to the client by
    /// hand. Guard failures cost it what they cost an automatic grab, but a
    /// lost comparison with the library copy is held for manual import rather
    /// than settled, because nobody asked Scryer to judge it and a settled
    /// download leaves every surface.
    DownloaderObservation,
}

impl ImportOrigin {
    /// The origin a submission row records: its purpose says whether an
    /// operator queued it, and whether they did so for a title. Only the
    /// human-choice entry points write an operator purpose, so a row without
    /// one is never taken as chosen. A grab made without a title is never
    /// chosen, whatever title the row records later; rows written before that
    /// purpose existed are told apart by their empty title instead.
    pub(crate) fn from_submission(
        purpose: crate::DownloadSubmissionPurpose,
        scope: &crate::SubmissionScope,
    ) -> Self {
        if !(purpose.is_operator_queued() || purpose.is_manual_replacement()) {
            Self::Automatic
        } else if purpose.is_operator_unlinked() || matches!(scope, crate::SubmissionScope::Orphan)
        {
            Self::OperatorQueued
        } else {
            Self::OperatorChosen
        }
    }

    /// An operator put this download in the client through Scryer.
    pub(crate) fn is_operator_grab(self) -> bool {
        matches!(self, Self::OperatorQueued | Self::OperatorChosen)
    }

    /// A person chose this release for the title, so it wins against the
    /// library copy and any download still in the queue: admission compares
    /// no scores and the release replaces what it covers through the replace
    /// path. The structural guard against dropping coverage still binds.
    fn operator_grab_wins(self) -> bool {
        self == Self::OperatorChosen
    }

    fn rejection_disposition(self) -> RejectionDisposition {
        match self {
            Self::Automatic | Self::DownloaderObservation => RejectionDisposition::Blocklist,
            Self::OperatorQueued | Self::OperatorChosen => RejectionDisposition::Hold,
        }
    }

    /// Hold a download nobody grabbed through Scryer when the only thing
    /// against it is that the library copy is at least as good. Every other
    /// origin, and every other refusal, passes through unchanged.
    fn hold_lost_library_comparison(
        self,
        mut refusal: ImportAdmissionRefusal,
    ) -> ImportAdmissionRefusal {
        if self != Self::DownloaderObservation
            || refusal.disposition != RejectionDisposition::Skip
            || refusal.better_library_copy.is_none()
        {
            return refusal;
        }
        refusal.rejection.message = format!(
            "held for manual import because {}",
            refusal.rejection.message
        );
        refusal.rejection.recycle_reason = ImportGateReason::PolicyMismatch.into();
        refusal.rejection.skip_reason = Some(ImportSkipReason::PolicyMismatch);
        refusal.disposition = RejectionDisposition::Hold;
        refusal.better_library_copy = None;
        refusal
    }

    /// Whether a refusal blocks its release from being grabbed again. Only an
    /// automatic grab's file that lost the comparison with the library
    /// qualifies: a download added by hand was never Scryer's to repeat, an
    /// operator's grab is theirs to settle (a chosen one never loses that
    /// comparison), and an operator's explicit import decision says nothing
    /// about the release.
    fn blocks_release_that_lost_to_library(
        self,
        refusal: &ImportAdmissionRefusal,
        operator_intent: bool,
    ) -> bool {
        let automatic_grab = match self {
            Self::Automatic => true,
            Self::OperatorQueued | Self::OperatorChosen | Self::DownloaderObservation => false,
        };
        automatic_grab
            && !operator_intent
            && refusal.lost_library_comparison
            && refusal.disposition == RejectionDisposition::Skip
    }

    pub(crate) fn held_rejection(
        self,
        mut rejection: ImportedFileRejection,
    ) -> ImportedFileRejection {
        if self.is_operator_grab() {
            rejection.message = format!(
                "held for manual import because the file failed {}: {}",
                rejection.recycle_reason, rejection.message
            );
        }
        rejection
    }
}

/// Everything the decision needs, and nothing about where the bytes go.
///
/// Held by reference so the caller can re-use it after the decision — see
/// [`rescore_landed_size`], which re-runs the same scoring pass over the size
/// that actually landed.
pub(crate) struct ImportDecisionInput<'a> {
    pub title: &'a Title,
    /// Resolved once by the caller and shared with the post-transfer re-score,
    /// so a first import resolves the profile, weights, rules and language
    /// requirements a single time instead of twice.
    pub scoring_context: &'a ResolvedScoringContext,
    pub scope: &'a crate::SubmissionScope,
    /// The size basis for this scope: the episode span's runtime, the title's,
    /// or the linked movie's, together with the per-member runtime and member
    /// count a pack needs. Size scoring is runtime-derived, so this is what
    /// keeps the import's number comparable with the grab's.
    pub scope_size_basis: crate::quality_profile::CoverageSizeBasis,
    /// The **announced** evidence: the canonical import parse as it came off the
    /// release name, before the probe merged its findings in.
    ///
    /// This must not be `PreparedImportCandidate::parsed`, which every path used
    /// to hand over. That one is already
    /// [`crate::post_download_gate::rescore_from_mediainfo`]'d, so the announced
    /// and analyzed passes come out identical by construction: no release can be
    /// caught contradicting itself, `classify_truth` always reads `Consistent`,
    /// and the whole verdict machinery, including a hold for a quality
    /// mismatch, is unreachable. The prepared parse stays
    /// the right input for *paths and rename tokens*; scoring needs both halves
    /// of the evidence, and only the raw parse still has the announced half.
    ///
    /// Pinned end to end by
    /// `a_release_quality_mismatch_is_held_without_blocklisting_or_reopening`.
    pub parsed: &'a crate::ParsedReleaseMetadata,
    pub accepted: &'a ImportedFileAcceptance,
    pub prior_rescore_changes: &'a [String],
    pub landed_size_bytes: i64,
    /// The size the release announced (`DownloadSubmission.release_size_bytes`),
    /// when the grab recorded one. Inside the overhead band the landed pass
    /// scores the size term on it, so grab and import agree
    /// (`canonical_scoring::size_basis_bytes`); a real shortfall scores on what
    /// landed.
    pub announced_size_bytes: Option<i64>,
    /// The listing snapshot the grab persisted with the submission, when this
    /// import came from one. Scored with its age anchored at the grab.
    pub release_listing_json: Option<&'a str>,
    pub is_filler: bool,
    /// Guard-failure policy for the source that queued this download.
    pub origin: ImportOrigin,
    /// `operator_initiated_import(..)` — an operator picked this file by hand.
    /// Bypasses the verdict gate (blocklisting the release they chose would
    /// fight them) and selects [`crate::admission::AdmissionPolicy::manual`].
    pub operator_intent: bool,
    /// The superset the displaced rows are resolved from: every primary file of
    /// the title on the movie and link paths, the episode-scoped list on the
    /// episode path. Never a path-filtered list — a renamed incumbent lives at a
    /// path this import would never guess.
    pub incumbent_rows: IncumbentRows<'a>,
    /// How to name this scope in an operator-facing message ("this title",
    /// "this series-movie link", "this episode").
    pub scope_label: &'a str,
}

/// The caller's row list, in whichever shape its repository returns.
pub(crate) enum IncumbentRows<'a> {
    Title(&'a [crate::TitleMediaFile]),
    Episodes(&'a [crate::EpisodeScopedMediaFile]),
}

/// The rows this import displaces, best-first, in the caller's own row type.
#[derive(Debug, Clone)]
pub(crate) enum SupersededIncumbents {
    Title(Vec<crate::TitleMediaFile>),
    Episodes(Vec<crate::EpisodeScopedMediaFile>),
}

impl SupersededIncumbents {
    /// Empty means first import: nothing to recycle, nothing to supersede.
    pub(crate) fn is_empty(&self) -> bool {
        match self {
            Self::Title(rows) => rows.is_empty(),
            Self::Episodes(rows) => rows.is_empty(),
        }
    }
}

/// An import that must go ahead *and* burn its own release.
///
/// The quality-lie case for an unoccupied scope: an honest 720p beats no episode
/// at all, but the release must never be offered back as an "upgrade" to the
/// tier it claimed.
#[derive(Debug, Clone)]
pub(crate) struct BlocklistDirective {
    pub code: crate::reason_codes::CarriedReason,
    pub reason: String,
}

/// What happens to the release and the scope when the import is refused.
///
/// There is no "discard" outcome to choose from: `result_state.rs` maps every
/// non-`Imported` decision to `TrackedDownloadState::ImportBlocked`, so the
/// download sits waiting for an operator either way. What these three differ in
/// is the *side effects*.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum RejectionDisposition {
    /// Blocklist the release for this title and reopen the scope's search.
    ///
    /// Only for a release that provably lied — a truth verdict of
    /// [`crate::canonical_scoring::TruthVerdict::Blocked`], or a landed tier
    /// below the announced one. Reopening is safe precisely *because* the
    /// release is burned: the retry cannot fetch the same lie again.
    Blocklist,
    /// Record the decision and stop. No blocklist, no reopen.
    ///
    /// The release is fine, it simply is not better than what is already there.
    /// Blocklisting it would burn a good release; reopening the scope would ask
    /// convergence to re-fetch something it has already decided against.
    Skip,
    /// Record the decision and stop, and the reason is one an operator has to
    /// resolve: a runtime band miss, a replace guard, a broader incumbent span,
    /// a profile that forbids upgrades, an incumbent row that cannot be found.
    ///
    /// Same side effects as [`RejectionDisposition::Skip`]; kept distinct
    /// because the two answer different questions ("this release lost" versus
    /// "nobody can decide this automatically"), and because the operator surface
    /// should not have to infer which it is from a reason code.
    Hold,
}

/// The admitted plan: the number to persist, the parse to write, and the rows to
/// displace.
pub(crate) struct ImportAdmitPlan {
    pub score: i32,
    pub scoring_log: Option<String>,
    /// The parse after the analyzed pass merged its findings in — the row's
    /// quality, codecs and channels come from here, not from the announcement.
    pub parsed: crate::ParsedReleaseMetadata,
    /// Empty ⇒ first import. Non-empty ⇒ upgrade; the first entry leads.
    pub superseded: SupersededIncumbents,
    /// The bar this candidate cleared. `0` when the scope was empty.
    pub previous_best_score: i32,
    pub blocklist_after_import: Option<BlocklistDirective>,
}

pub(crate) enum ImportDecisionOutcome {
    Admit(Box<ImportAdmitPlan>),
    Reject {
        rejection: ImportedFileRejection,
        disposition: RejectionDisposition,
        /// The library file that already holds this scope at equal or better
        /// quality, when that is the whole reason for the refusal.
        better_library_copy: Option<BetterLibraryCopy>,
        /// The library file the archival cap kept this candidate from
        /// replacing. The library keeps that copy; see [`capped_library_copy`].
        /// Boxed: it is rare, and keeps the variant small.
        capped_library_copy: Option<Box<BetterLibraryCopy>>,
        /// A block on the release name, on every indexer, when a grab's file
        /// lost the comparison with the library: offered again, the same
        /// release would only be downloaded and refused again. Written by the
        /// caller, once per download, without recycling or reopening anything.
        blocklist: Option<BlocklistDirective>,
    },
}

/// A library file that already holds the scope at least as well as the
/// candidate: a higher score, a better quality tier, or a later revision.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct BetterLibraryCopy {
    pub file_id: String,
    pub path: String,
}

/// Why admission refused a candidate, and what the refusal costs the release.
#[derive(Debug)]
pub(crate) struct ImportAdmissionRefusal {
    pub rejection: ImportedFileRejection,
    pub disposition: RejectionDisposition,
    pub better_library_copy: Option<BetterLibraryCopy>,
    /// The library file the archival cap kept from being replaced.
    pub capped_library_copy: Option<BetterLibraryCopy>,
    /// The candidate lost a comparison with the library copy (see
    /// [`lost_library_comparison`]).
    pub lost_library_comparison: bool,
}

/// Decide whether this file may take this scope. **The one import decision.**
pub(crate) async fn decide_import(
    app: &AppUseCase,
    input: &ImportDecisionInput<'_>,
) -> ImportDecisionOutcome {
    let subject = app
        .admission_subject_for_scope(
            input.title,
            input.scope,
            input.scoring_context,
            input.scope_size_basis.total_runtime_minutes,
            crate::quality::canonical_context::SubjectIntent::Import,
        )
        .await;

    let scored = score_landed(input, input.landed_size_bytes);

    // The verdict is about the release, so it is resolved before admission.
    // Automatic failures burn; operator-queued failures are held for review.
    let mut blocklist_after_import = None;
    if !input.operator_intent
        || matches!(
            scored.truth_verdict,
            crate::canonical_scoring::TruthVerdict::ReviewRequired { .. }
        )
    {
        match resolve_truth_verdict_action_for_origin(
            &scored.truth_verdict,
            &input.scoring_context.profile().criteria,
            !subject.is_unoccupied(),
            input.origin,
        ) {
            crate::post_download_gate::TruthVerdictAction::Import => {}
            crate::post_download_gate::TruthVerdictAction::Hold(rejection) => {
                return ImportDecisionOutcome::Reject {
                    rejection,
                    disposition: RejectionDisposition::Hold,
                    better_library_copy: None,
                    capped_library_copy: None,
                    blocklist: None,
                };
            }
            crate::post_download_gate::TruthVerdictAction::ImportAndBlocklist { code, reason } => {
                blocklist_after_import = Some(BlocklistDirective {
                    code: code.into(),
                    reason,
                });
            }
            crate::post_download_gate::TruthVerdictAction::Reject(rejection) => {
                return ImportDecisionOutcome::Reject {
                    rejection: input.origin.held_rejection(rejection),
                    disposition: input.origin.rejection_disposition(),
                    better_library_copy: None,
                    capped_library_copy: None,
                    blocklist: None,
                };
            }
        }
    }

    let candidate =
        crate::admission::CandidateFacts::new(scored.tier_index, scored.revision, scored.score)
            .with_language(scored.language)
            .with_profile_policy(
                scored.parsed.release_group.as_deref(),
                &input.scoring_context.profile().criteria,
            );

    let operator_intent = input.operator_intent || input.origin.operator_grab_wins();
    // An automatic import keeps grab's archival cap: a pack admitted for its
    // missing members does not replace a held member from above it.
    let archival_tier_index = (!operator_intent && input.origin == ImportOrigin::Automatic)
        .then(|| {
            input
                .scoring_context
                .profile()
                .criteria
                .archival_tier_index()
        })
        .flatten();
    match evaluate_import_admission(
        &subject,
        candidate,
        operator_intent,
        archival_tier_index,
        &input.incumbent_rows,
        input.scope_label,
    ) {
        Err(refusal) => {
            let refusal = input.origin.hold_lost_library_comparison(*refusal);
            let blocklist = input
                .origin
                .blocks_release_that_lost_to_library(&refusal, input.operator_intent)
                .then(not_an_upgrade_blocklist);
            ImportDecisionOutcome::Reject {
                rejection: refusal.rejection,
                disposition: refusal.disposition,
                better_library_copy: refusal.better_library_copy,
                capped_library_copy: refusal.capped_library_copy.map(Box::new),
                blocklist,
            }
        }
        Ok(admitted) => ImportDecisionOutcome::Admit(Box::new(ImportAdmitPlan {
            score: scored.score,
            scoring_log: scored.scoring_log,
            parsed: scored.parsed,
            superseded: admitted.superseded,
            previous_best_score: admitted.previous_best_score,
            blocklist_after_import,
        })),
    }
}

/// What an admitted candidate displaces, and the bar it cleared.
pub(crate) struct AdmittedIncumbents {
    pub superseded: SupersededIncumbents,
    pub previous_best_score: i32,
}

/// The comparison half of the decision: the shared gate, plus resolving the rows
/// it names.
///
/// Split out from [`decide_import`] because it is pure and synchronous — no
/// clock, no database, no file system — so the dispositions table can be tested
/// exhaustively without building an app.
pub(crate) fn evaluate_import_admission(
    subject: &crate::admission::AdmissionSubject,
    candidate: crate::admission::CandidateFacts,
    operator_intent: bool,
    archival_tier_index: Option<usize>,
    rows: &IncumbentRows<'_>,
    scope_label: &str,
) -> Result<AdmittedIncumbents, Box<ImportAdmissionRefusal>> {
    let policy = if operator_intent {
        crate::admission::AdmissionPolicy::manual()
    } else {
        crate::admission::AdmissionPolicy {
            archival_tier_index,
            ..crate::admission::AdmissionPolicy::not_a_downgrade()
        }
    };

    let (ranked_superseded, previous_best_score) =
        match crate::admission::evaluate_admission(subject, candidate, &policy) {
            crate::admission::AdmissionVerdict::Reject(rejection) => {
                return Err(Box::new(ImportAdmissionRefusal {
                    rejection: admission_rejection_to_import(scope_label, &rejection),
                    disposition: disposition_for(&rejection.reason),
                    better_library_copy: better_library_copy(&rejection),
                    capped_library_copy: capped_library_copy(&rejection),
                    lost_library_comparison: lost_library_comparison(&rejection.reason),
                }));
            }
            crate::admission::AdmissionVerdict::Admit {
                ranked_superseded,
                previous_best_score,
                ..
            } => (ranked_superseded, previous_best_score),
        };

    let superseded = resolve_superseded_rows(rows, &ranked_superseded);

    // Admission says the scope is occupied and the row list disagrees. One
    // condition, one arm: it is the episode path's "no primary episode file to
    // replace" and the movie paths' `incumbent_record_for_verdict` returning
    // `None`, which used to be spelled two different ways — and on the episode
    // path used to *blocklist* the release for a bookkeeping mismatch that says
    // nothing about it.
    if !subject.is_unoccupied() && superseded.is_empty() {
        return Err(Box::new(ImportAdmissionRefusal {
            rejection: missing_incumbent_rejection(scope_label),
            disposition: RejectionDisposition::Hold,
            better_library_copy: None,
            capped_library_copy: None,
            lost_library_comparison: false,
        }));
    }

    Ok(AdmittedIncumbents {
        superseded,
        previous_best_score,
    })
}

/// Re-run the scoring pass over the size that actually landed.
///
/// The bytes written can differ from the source's size (a repaired par2 set, a
/// container remux at transfer), and the persisted bar has to be the score of
/// what is on disk or a later re-derivation will not reproduce it. This is
/// the same pipeline [`decide_import`] ran, over the same resolved context — no
/// profile lookup, no rules load, no database round trip; only the term
/// sequence, with one number changed.
pub(crate) fn rescore_landed_size(
    input: &ImportDecisionInput<'_>,
    landed_size_bytes: i64,
) -> PostDownloadAcquisitionDecision {
    score_landed(input, landed_size_bytes)
}

fn score_landed(
    input: &ImportDecisionInput<'_>,
    size_bytes: i64,
) -> PostDownloadAcquisitionDecision {
    compute_post_download_acquisition_decision(
        input.scoring_context,
        input.title,
        input.parsed,
        input.accepted,
        input.scope_size_basis,
        crate::canonical_scoring::size_basis_bytes(size_bytes, input.announced_size_bytes),
        input.prior_rescore_changes,
        input.is_filler,
        crate::canonical_scoring::ListingFacts::grabbed_from_json(input.release_listing_json),
    )
}

/// What an admission refusal costs the release.
///
/// Exhaustive on purpose: the enum is shared with the grab lanes, and a
/// wildcard arm here would silently give a future refusal the wrong disposition
/// — most likely `Skip`, which is the one that quietly does nothing.
///
/// The split is "did this release lose a comparison" (`Skip`) versus "can nobody
/// decide this without an operator" (`Hold`). **No admission refusal burns its
/// release**: nothing is recycled and no scope reopens. The one cost a lost
/// comparison carries is separate from the disposition: a grab's file that lost
/// to the library blocks its release name, so the same download is not fetched
/// and refused again (see [`lost_library_comparison`]).
pub(crate) fn disposition_for(
    reason: &crate::admission::AdmissionRejectionReason,
) -> RejectionDisposition {
    use crate::admission::AdmissionRejectionReason as Reason;

    match reason {
        // The candidate lost a fair comparison. Nothing to escalate.
        Reason::NotAnUpgrade { .. }
        | Reason::LowerQualityTier
        | Reason::LowerLanguagePreference { .. }
        | Reason::FewerOptionalLanguages { .. }
        | Reason::LowerRevision { .. }
        | Reason::LostAtStep { .. }
        | Reason::QueuedEqualOrBetter { .. }
        | Reason::QueuedSameRelease { .. }
        | Reason::HeldForOtherProfile { .. }
        // Grab-only: import never consults the queue. Skipping is the queued
        // refusals' answer, and it burns nothing.
        | Reason::QueuedItemBlocksUpgrade { .. } => RejectionDisposition::Skip,
        // Reopening a scope whose profile forbids upgrades is pure churn: the
        // search would find candidates the same guard refuses. The archival
        // cap is the same shape: candidates above it are refused by rule,
        // not by comparison.
        Reason::UpgradesDisabled
        | Reason::AboveArchivalQuality { .. }
        // The release is fine — it just cannot be placed here without dropping
        // coverage. A double-episode file can be admitted per-member at grab but
        // refused as a span at import. Queue-aware admission keeps it from being
        // re-grabbed while it sits held.
        | Reason::BroaderIncumbentSpan
        // Grab-only reasons, mapped honestly rather than left to a wildcard: an
        // import policy never sets `cutoff_score`, and a pack verdict cannot
        // reach a per-file import at all. If one ever does, holding is the
        // outcome that asks a human rather than the one that shrugs.
        | Reason::FormatCutoffReached { .. }
        | Reason::SeasonIncomplete => RejectionDisposition::Hold,
    }
}

/// The library file a refusal names, when the refusal says only that the file
/// already there is at least as good as the candidate.
///
/// Exhaustive on purpose, like [`disposition_for`]: a queued release, a cutoff,
/// a broader span or a profile rule is no proof that the library holds the
/// scope, so none of them may let a download settle as though it did.
pub(crate) fn better_library_copy(
    rejection: &crate::admission::AdmissionRejection,
) -> Option<BetterLibraryCopy> {
    use crate::admission::AdmissionRejectionReason as Reason;

    match rejection.reason {
        Reason::NotAnUpgrade { .. }
        | Reason::LowerQualityTier
        | Reason::LowerRevision { .. }
        | Reason::LowerLanguagePreference { .. }
        | Reason::FewerOptionalLanguages { .. }
        | Reason::LostAtStep { .. } => {}
        Reason::QueuedEqualOrBetter { .. }
        | Reason::QueuedSameRelease { .. }
        | Reason::HeldForOtherProfile { .. }
        | Reason::QueuedItemBlocksUpgrade { .. }
        | Reason::FormatCutoffReached { .. }
        | Reason::UpgradesDisabled
        | Reason::AboveArchivalQuality { .. }
        | Reason::BroaderIncumbentSpan
        | Reason::SeasonIncomplete => return None,
    }
    let file_id = rejection.incumbent_file_id.trim();
    let path = rejection.incumbent_file_path.trim();
    (!file_id.is_empty() && !path.is_empty()).then(|| BetterLibraryCopy {
        file_id: file_id.to_string(),
        path: path.to_string(),
    })
}

/// The library file an automatic import may not replace because the candidate
/// lands above the profile's archival quality.
///
/// The cap only refuses an occupied scope, so the refusal always names the
/// file that holds it. A season pack admitted for its missing members leaves
/// such a member to the library copy, as it does a member that lost the
/// comparison (see the episode import); a single file is held instead.
pub(crate) fn capped_library_copy(
    rejection: &crate::admission::AdmissionRejection,
) -> Option<BetterLibraryCopy> {
    if !matches!(
        rejection.reason,
        crate::admission::AdmissionRejectionReason::AboveArchivalQuality { .. }
    ) {
        return None;
    }
    let file_id = rejection.incumbent_file_id.trim();
    let path = rejection.incumbent_file_path.trim();
    (!file_id.is_empty() && !path.is_empty()).then(|| BetterLibraryCopy {
        file_id: file_id.to_string(),
        path: path.to_string(),
    })
}

/// Whether a refusal says the candidate lost a comparison with what the library
/// already holds: a lower score, quality tier, revision or language fit, or a
/// loss at one of the profile's steps.
///
/// Exhaustive on purpose. A release still in the queue is no verdict on this
/// one, so the queued refusals are not losses; nor are a cutoff, a profile that
/// forbids upgrades, a broader span or an incomplete season, which hold for an
/// operator instead.
pub(crate) fn lost_library_comparison(reason: &crate::admission::AdmissionRejectionReason) -> bool {
    use crate::admission::AdmissionRejectionReason as Reason;

    match reason {
        Reason::NotAnUpgrade { .. }
        | Reason::LowerQualityTier
        | Reason::LowerLanguagePreference { .. }
        | Reason::FewerOptionalLanguages { .. }
        | Reason::LowerRevision { .. }
        | Reason::LostAtStep { .. } => true,
        Reason::QueuedEqualOrBetter { .. }
        | Reason::QueuedSameRelease { .. }
        | Reason::HeldForOtherProfile { .. }
        | Reason::QueuedItemBlocksUpgrade { .. }
        | Reason::FormatCutoffReached { .. }
        | Reason::UpgradesDisabled
        | Reason::AboveArchivalQuality { .. }
        | Reason::BroaderIncumbentSpan
        | Reason::SeasonIncomplete => false,
    }
}

/// The block a grab's losing file earns. Its reason is the code alone; the
/// operator surfaces translate it.
fn not_an_upgrade_blocklist() -> BlocklistDirective {
    BlocklistDirective {
        code: BlocklistReason::ImportNotAnUpgrade.into(),
        reason: BlocklistReason::ImportNotAnUpgrade.code().to_string(),
    }
}

/// What a refusal raised *before* the decision — by `prepare_import_candidate`'s
/// probe gate — costs the release.
///
/// Source changes, inconclusive media/disc inspection, and runtime-band
/// rejections require review and preserve the source. Other refusals follow
/// the import origin's disposition. A
/// user/system **rule** BLOCK at the gate is the same event `classify_truth`
/// would classify as [`crate::canonical_scoring::TruthVerdict::Vetoed`] had
/// the gate not fired first — operator policy on the file, not a
/// misrepresentation — it is still an import failure. The release is
/// blocklisted and the scope reopens so the next search cannot retry it.
pub(crate) fn prepare_rejection_disposition_for_origin(
    rejection: &ImportedFileRejection,
    origin: ImportOrigin,
) -> RejectionDisposition {
    if rejection.requires_review() {
        return RejectionDisposition::Hold;
    }
    origin.rejection_disposition()
}

/// Translate a shared admission refusal into the import layer's rejection shape.
///
/// `scope_label` is what the operator sees ("existing episode file …" versus
/// "existing movie file …"); the judgement itself is the admission module's and
/// is not restated here.
pub(crate) fn admission_rejection_to_import(
    scope_label: &str,
    rejection: &crate::admission::AdmissionRejection,
) -> ImportedFileRejection {
    use crate::admission::AdmissionRejectionReason as Reason;

    let path = rejection.incumbent_file_path.as_str();
    let (recycle_reason, skip_reason, message): (ImportRejectionReason, _, _) = match rejection
        .reason
    {
        Reason::NotAnUpgrade {
            incumbent_score,
            candidate_score,
            ..
        } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            format!(
                "existing file {path} for {scope_label} is equal or better \
                 (score {incumbent_score} >= {candidate_score})"
            ),
        ),
        Reason::LowerQualityTier => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            format!("existing file {path} for {scope_label} is a better quality than this import"),
        ),
        // Same quality, but what is on disk is the PROPER/REPACK and this is
        // the original. "Already imported" is the honest reading: the fix is
        // already there, so this file has nothing to add.
        Reason::LowerRevision {
            incumbent_revision,
            candidate_revision,
        } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            format!(
                "existing file {path} for {scope_label} is a later revision \
                 (PROPER/REPACK {incumbent_revision} > {candidate_revision})"
            ),
        ),
        Reason::LowerLanguagePreference { .. } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            format!(
                "existing file {path} for {scope_label} carries a more preferred audio language \
                 than this import"
            ),
        ),
        Reason::FewerOptionalLanguages {
            incumbent_optional_hits,
            candidate_optional_hits,
        } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            format!(
                "existing file {path} for {scope_label} carries more of the optional audio \
                 languages ({incumbent_optional_hits} > {candidate_optional_hits})"
            ),
        ),
        Reason::LostAtStep { step } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            format!(
                "existing file {path} for {scope_label} is preferred at the profile's {step} step"
            ),
        ),
        Reason::BroaderIncumbentSpan => (
            ImportGateReason::PolicyMismatch.into(),
            ImportSkipReason::PolicyMismatch,
            format!(
                "existing file {path} spans a broader episode set and cannot be replaced by this import"
            ),
        ),
        Reason::UpgradesDisabled => (
            ImportGateReason::PolicyMismatch.into(),
            ImportSkipReason::PolicyMismatch,
            format!(
                "existing file {path} for {scope_label} cannot be replaced because the quality \
                 profile disallows upgrades"
            ),
        ),
        Reason::AboveArchivalQuality { .. } => (
            crate::GrabAdmissionReason::AboveArchivalQuality.into(),
            ImportSkipReason::PolicyMismatch,
            format!(
                "existing file {path} for {scope_label} cannot be replaced above the quality \
                 profile's archival quality"
            ),
        ),
        Reason::QueuedEqualOrBetter { .. }
        | Reason::QueuedSameRelease { .. }
        | Reason::HeldForOtherProfile { .. }
        | Reason::QueuedItemBlocksUpgrade { .. } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            rejection.message.clone(),
        ),
        Reason::FormatCutoffReached { .. } => (
            ImportGateReason::AlreadyImported.into(),
            ImportSkipReason::AlreadyImported,
            rejection.message.clone(),
        ),
        Reason::SeasonIncomplete => (
            ImportGateReason::PolicyMismatch.into(),
            ImportSkipReason::PolicyMismatch,
            rejection.message.clone(),
        ),
    };

    ImportedFileRejection {
        message,
        recycle_reason,
        skip_reason: Some(skip_reason),
        blocking_rule_codes: Vec::new(),
        declared_extent: None,
        source_fault: None,
    }
}

/// An occupied scope whose incumbent row cannot be found. Structural, not a
/// judgement about the release, so nothing is burned: the bytes stay where they
/// are and the operator can retry.
pub(crate) fn missing_incumbent_rejection(scope_label: &str) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "{scope_label} is occupied but its media file row could not be resolved; refusing to import over it"
        ),
        recycle_reason: ImportGateReason::PolicyMismatch.into(),
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        blocking_rule_codes: Vec::new(),
        declared_extent: None,
        source_fault: None,
    }
}

/// The library file this import would replace already holds the same bytes.
/// Nothing is wrong with the release and nothing is left to import.
pub(crate) fn identical_incumbent_rejection(
    scope_label: &str,
    incumbent_path: &str,
) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "existing file {incumbent_path} for {scope_label} already holds identical contents"
        ),
        recycle_reason: ImportGateReason::AlreadyImported.into(),
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        blocking_rule_codes: Vec::new(),
        declared_extent: None,
        source_fault: None,
    }
}

/// The settlement for a source whose would-be incumbent is a library file an
/// earlier pass of the same download placed. The library file stays as it is,
/// even when something outside the import has since rewritten its bytes.
pub(crate) fn placed_by_this_download_rejection(
    scope_label: &str,
    incumbent_path: &str,
) -> ImportedFileRejection {
    ImportedFileRejection {
        message: format!(
            "existing file {incumbent_path} for {scope_label} was placed by this download"
        ),
        recycle_reason: crate::ImportReason::IncumbentPlacedByThisDownload.into(),
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        blocking_rule_codes: Vec::new(),
        declared_extent: None,
        source_fault: None,
    }
}

/// Re-attach the full records, in the order admission ranked them.
///
/// By id, against the caller's *unfiltered* list. A path-scoped lookup here is
/// what used to panic the link path: rename the incumbent and the subject still
/// says "occupied" while the filtered list is empty.
fn resolve_superseded_rows(rows: &IncumbentRows<'_>, ranked: &[String]) -> SupersededIncumbents {
    match rows {
        IncumbentRows::Title(files) => SupersededIncumbents::Title(
            ranked
                .iter()
                .filter_map(|file_id| files.iter().find(|file| &file.id == file_id).cloned())
                .collect(),
        ),
        IncumbentRows::Episodes(files) => SupersededIncumbents::Episodes(
            ranked
                .iter()
                .filter_map(|file_id| {
                    files
                        .iter()
                        .find(|file| &file.media_file.id == file_id)
                        .cloned()
                })
                .collect(),
        ),
    }
}

#[cfg(all(test, unit_test_group = "2"))]
mod tests {
    use super::*;

    fn rejection() -> ImportedFileRejection {
        ImportedFileRejection {
            message: "required audio language is missing".to_string(),
            recycle_reason: ImportGateReason::LanguageMismatch.into(),
            skip_reason: Some(ImportSkipReason::PolicyMismatch),
            blocking_rule_codes: Vec::new(),
            declared_extent: None,
            source_fault: None,
        }
    }

    #[test]
    fn operator_queued_guard_rejections_are_held_with_an_actionable_message() {
        let held = ImportOrigin::OperatorQueued.held_rejection(rejection());
        assert_eq!(
            prepare_rejection_disposition_for_origin(&held, ImportOrigin::OperatorQueued),
            RejectionDisposition::Hold
        );
        assert!(held.message.contains("held for manual import"));
        assert!(held.message.contains("language_mismatch"));
    }

    #[test]
    fn automatic_guard_rejections_still_burn_the_release() {
        assert_eq!(
            prepare_rejection_disposition_for_origin(&rejection(), ImportOrigin::Automatic),
            RejectionDisposition::Blocklist
        );
    }

    /// A perfectly good download is refused because something *still sitting in
    /// the queue* is equal or better, and that refusal is reported as
    /// `AlreadyImported`. Downstream that reads as a successful import, so the
    /// client entry is cleaned up and no import/failure history is written.
    #[test]
    fn a_queued_equal_or_better_release_is_reported_as_already_imported() {
        let rejection = crate::admission::AdmissionRejection {
            reason: crate::admission::AdmissionRejectionReason::QueuedEqualOrBetter {
                queued_title: "Show.S01E01.1080p.WEB-DL".to_string(),
                queued_score: 100,
                candidate_score: 100,
            },
            message: "already downloading for this scope and is equal or better".to_string(),
            incumbent_file_id: String::new(),
            incumbent_file_path: String::new(),
        };

        let imported = admission_rejection_to_import("S01E01", &rejection);

        assert_eq!(
            imported.skip_reason,
            Some(ImportSkipReason::AlreadyImported),
            "a queued-equal-or-better refusal must not be laundered into AlreadyImported"
        );
        assert_eq!(imported.recycle_reason.code(), "already_imported");
    }

    fn admission_rejection(
        reason: crate::admission::AdmissionRejectionReason,
        incumbent_file_path: &str,
    ) -> crate::admission::AdmissionRejection {
        crate::admission::AdmissionRejection {
            reason,
            message: "refused".to_string(),
            incumbent_file_id: if incumbent_file_path.is_empty() {
                String::new()
            } else {
                "file-1".to_string()
            },
            incumbent_file_path: incumbent_file_path.to_string(),
        }
    }

    #[test]
    fn only_a_better_file_on_disk_counts_as_a_better_library_copy() {
        use crate::admission::AdmissionRejectionReason as Reason;
        let path = "/library/Harbor Pals/Season 01/Harbor Pals - S01E01.mkv";

        for reason in [
            Reason::NotAnUpgrade {
                incumbent_score: 120,
                candidate_score: 90,
                required_delta: 0,
            },
            Reason::LowerQualityTier,
            Reason::LowerRevision {
                incumbent_revision: 2,
                candidate_revision: 1,
            },
        ] {
            assert_eq!(
                better_library_copy(&admission_rejection(reason.clone(), path)),
                Some(BetterLibraryCopy {
                    file_id: "file-1".to_string(),
                    path: path.to_string(),
                }),
                "{reason:?}"
            );
            assert_eq!(
                better_library_copy(&admission_rejection(reason.clone(), "")),
                None,
                "a refusal naming no file is no proof: {reason:?}"
            );
        }

        for reason in [
            Reason::QueuedEqualOrBetter {
                queued_title: "Harbor.Pals.S01E01.1080p.WEB-DL".to_string(),
                queued_score: 100,
                candidate_score: 90,
            },
            Reason::QueuedSameRelease {
                queued_title: "Harbor.Pals.S01E01.1080p.WEB-DL".to_string(),
            },
            Reason::FormatCutoffReached {
                incumbent_score: 120,
                cutoff_score: 100,
            },
            Reason::UpgradesDisabled,
            Reason::BroaderIncumbentSpan,
            Reason::SeasonIncomplete,
        ] {
            assert_eq!(
                better_library_copy(&admission_rejection(reason.clone(), path)),
                None,
                "{reason:?}"
            );
        }
    }

    fn library_comparison_refusal(
        reason: crate::admission::AdmissionRejectionReason,
    ) -> ImportAdmissionRefusal {
        let rejection = admission_rejection(reason, "/library/Harbor Pals (2020)/Harbor Pals.mkv");
        ImportAdmissionRefusal {
            rejection: admission_rejection_to_import("this title", &rejection),
            disposition: disposition_for(&rejection.reason),
            better_library_copy: better_library_copy(&rejection),
            capped_library_copy: capped_library_copy(&rejection),
            lost_library_comparison: lost_library_comparison(&rejection.reason),
        }
    }

    /// Only a grab's file that lost the comparison blocks its release; a queued
    /// release, a cutoff or a profile rule says nothing about this one.
    #[test]
    fn only_a_grab_that_lost_to_the_library_blocks_its_release() {
        use crate::admission::AdmissionRejectionReason as Reason;
        let lost = [
            Reason::NotAnUpgrade {
                incumbent_score: 120,
                candidate_score: 90,
                required_delta: 0,
            },
            Reason::LowerQualityTier,
            Reason::LowerLanguagePreference {
                incumbent_preferred_rank: 0,
                candidate_preferred_rank: 1,
            },
            Reason::FewerOptionalLanguages {
                incumbent_optional_hits: 2,
                candidate_optional_hits: 1,
            },
            Reason::LowerRevision {
                incumbent_revision: 2,
                candidate_revision: 1,
            },
            Reason::LostAtStep {
                step: crate::decision_pipeline::DecisionGate::ALL[0],
            },
        ];
        let not_lost = [
            Reason::QueuedEqualOrBetter {
                queued_title: "Lantern.Cove.2026.1080p.WEB-DL".to_string(),
                queued_score: 120,
                candidate_score: 90,
            },
            Reason::QueuedSameRelease {
                queued_title: "Lantern.Cove.2026.1080p.WEB-DL".to_string(),
            },
            Reason::FormatCutoffReached {
                incumbent_score: 120,
                cutoff_score: 100,
            },
            Reason::UpgradesDisabled,
            Reason::BroaderIncumbentSpan,
            Reason::SeasonIncomplete,
        ];
        for reason in lost {
            assert!(lost_library_comparison(&reason), "{reason:?}");
            let origin = ImportOrigin::Automatic;
            let refusal =
                origin.hold_lost_library_comparison(library_comparison_refusal(reason.clone()));
            assert!(
                origin.blocks_release_that_lost_to_library(&refusal, false),
                "{reason:?}"
            );
            assert!(
                !origin.blocks_release_that_lost_to_library(&refusal, true),
                "an operator's import decision blocks nothing: {reason:?}"
            );
            for (origin, why) in [
                (
                    ImportOrigin::OperatorChosen,
                    "a chosen release never loses to the library",
                ),
                (
                    ImportOrigin::OperatorQueued,
                    "an operator's grab is theirs to settle",
                ),
                (
                    ImportOrigin::DownloaderObservation,
                    "a download added by hand was never grabbed",
                ),
            ] {
                let refusal =
                    origin.hold_lost_library_comparison(library_comparison_refusal(reason.clone()));
                assert!(
                    !origin.blocks_release_that_lost_to_library(&refusal, false),
                    "{why}: {reason:?}"
                );
            }
        }
        for reason in not_lost {
            assert!(!lost_library_comparison(&reason), "{reason:?}");
            let refusal = library_comparison_refusal(reason.clone());
            assert!(
                !ImportOrigin::Automatic.blocks_release_that_lost_to_library(&refusal, false),
                "{reason:?}"
            );
        }
    }

    /// Only a release a person chose for a title wins against the library
    /// copy. The submission's purpose says an operator queued it; a grab
    /// with no title (an orphan row) was not chosen for the title it lands
    /// on, and every automatic purpose is Scryer's own.
    #[test]
    fn only_a_release_chosen_for_its_title_wins() {
        use crate::{DownloadSubmissionPurpose as Purpose, SubmissionScope as Scope};
        let episode = || Scope::Episode {
            episode_id: "episode-1".to_string(),
        };
        let cases = [
            // Interactive grab and the routed search-result grab.
            (
                Purpose::OperatorQueued,
                episode(),
                ImportOrigin::OperatorChosen,
            ),
            // A release handed over with the title it adds.
            (
                Purpose::OperatorQueued,
                Scope::Title,
                ImportOrigin::OperatorChosen,
            ),
            // A chosen replacement for the library copy.
            (
                Purpose::ManualReplacement,
                Scope::Title,
                ImportOrigin::OperatorChosen,
            ),
            // A release grabbed with no title, matched only at import: never
            // chosen, even once its row records the title it landed on.
            (
                Purpose::OperatorUnlinked,
                Scope::Orphan,
                ImportOrigin::OperatorQueued,
            ),
            (
                Purpose::OperatorUnlinked,
                Scope::Title,
                ImportOrigin::OperatorQueued,
            ),
            // A row written before that purpose existed.
            (
                Purpose::OperatorQueued,
                Scope::Orphan,
                ImportOrigin::OperatorQueued,
            ),
            // Automatic grabs and additional files.
            (Purpose::Standard, Scope::Title, ImportOrigin::Automatic),
            (Purpose::Standard, Scope::Orphan, ImportOrigin::Automatic),
            (Purpose::AdditionalFile, episode(), ImportOrigin::Automatic),
        ];
        for (purpose, scope, expected) in cases {
            let origin = ImportOrigin::from_submission(purpose, &scope);
            assert_eq!(origin, expected, "{purpose:?} {scope:?}");
            assert_eq!(
                origin.operator_grab_wins(),
                expected == ImportOrigin::OperatorChosen,
                "{purpose:?} {scope:?}"
            );
        }
        // Rows read back from storage keep their purpose label.
        assert_eq!(
            Purpose::from_label(Purpose::OperatorQueued.as_str()),
            Purpose::OperatorQueued
        );
        assert_eq!(
            Purpose::from_label(Purpose::OperatorUnlinked.as_str()),
            Purpose::OperatorUnlinked
        );
        assert!(Purpose::OperatorUnlinked.is_operator_queued());
        assert_eq!(Purpose::from_label("unknown"), Purpose::Standard);
    }

    /// A download added to the client by hand that loses to the library copy
    /// must stay visible for manual import: settling it as already imported
    /// removes it from every surface without a word.
    #[test]
    fn a_downloader_observation_that_loses_to_the_library_copy_is_held() {
        use crate::admission::AdmissionRejectionReason as Reason;
        let not_an_upgrade = || Reason::NotAnUpgrade {
            incumbent_score: 120,
            candidate_score: 90,
            required_delta: 0,
        };

        let held = ImportOrigin::DownloaderObservation
            .hold_lost_library_comparison(library_comparison_refusal(not_an_upgrade()));
        assert_eq!(held.disposition, RejectionDisposition::Hold);
        assert_eq!(
            held.rejection.skip_reason,
            Some(ImportSkipReason::PolicyMismatch)
        );
        assert_eq!(held.rejection.recycle_reason.code(), "policy_mismatch");
        assert_eq!(held.better_library_copy, None);
        assert!(held.rejection.message.contains("Harbor Pals.mkv"));

        for origin in [ImportOrigin::Automatic, ImportOrigin::OperatorQueued] {
            let kept =
                origin.hold_lost_library_comparison(library_comparison_refusal(not_an_upgrade()));
            assert_eq!(kept.disposition, RejectionDisposition::Skip, "{origin:?}");
            assert_eq!(
                kept.rejection.skip_reason,
                Some(ImportSkipReason::AlreadyImported),
                "{origin:?}"
            );
            assert!(kept.better_library_copy.is_some(), "{origin:?}");
        }

        // A release still in the queue is no library copy, so that refusal is
        // not this rule's to change.
        let queued = ImportOrigin::DownloaderObservation.hold_lost_library_comparison(
            library_comparison_refusal(Reason::QueuedSameRelease {
                queued_title: "Harbor.Pals.2020.1080p.WEB-DL".to_string(),
            }),
        );
        assert_eq!(queued.disposition, RejectionDisposition::Skip);
        assert_eq!(
            queued.rejection.skip_reason,
            Some(ImportSkipReason::AlreadyImported)
        );
    }
}
