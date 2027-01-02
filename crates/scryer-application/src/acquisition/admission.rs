//! The single admission gate.
//!
//! One predicate decides whether a release may replace what is already in the
//! library — and both the grab path and the import path call it. That is the
//! whole point: Scryer must never queue a download it already knows it will
//! refuse, and the only way to guarantee that rather than tune for it is for
//! the two decisions to be the same function over the same facts.
//!
//! ## What belongs here, and what does not
//!
//! Admission owns everything that depends on **what is currently on disk**:
//! the profile's upgrade guard, the required delta, the broader-span guard, and
//! the manual override. None of it belongs in a release's score — a file's
//! persisted bar must not depend on what happened to be beside it the day it
//! landed. See [`crate::canonical_scoring`].
//!
//! **Upgrade cooldown is deliberately absent.** A cooldown rate-limits
//! *starting* work; admission decides whether to *accept* a file that already
//! exists. Time passes between grab and import, so a cooldown evaluated at both
//! ends would let the two gates disagree about an identical release — exactly
//! the divergence this module exists to remove. It stays on the grab path.
//!
//! ## Why the incumbent set is plural
//!
//! Not because several files stack on one episode — only `primary` files are
//! ever upgrade targets, and this module filters to them. The plurality comes
//! from the *candidate's* span: a season pack covering E01–E12 faces up to
//! twelve incumbents, one primary file per episode, and may only land if it
//! beats all of them.
//!
//! ## Where this sits in the loop
//!
//! ```text
//! Missing  ──grab (announced beats nothing)────────▶ Grabbed
//! Occupied ──grab (announced beats bar, policy ok)─▶ Grabbed
//! Grabbed  ──completes──▶ ImportGate ──admit──▶ Occupied | Satisfied
//! ```
//!
//! Both arrows marked "grab" and the admit arm of the import gate are this
//! module. It walks the profile's decision pipeline — by default tier, then
//! related-release revision, then the audio language rungs — and compares
//! scores only when every gate ties: see [`crate::decision_pipeline`]. The
//! [`AdmissionPolicy`]: grab applies churn thresholds, the upgrade guard, the
//! format cutoff and the queue; import accepts ties and refuses only
//! downgrades; manual bypasses the score entirely while the structural span
//! guard still binds.

use std::collections::HashSet;

use crate::decision_pipeline::{
    DecisionGate, DecisionPipeline, Facts, LadderOutcome, ReleaseDecidingStep, SideFacts,
};

crate::reason_codes! {
    /// Why automatic grab admission refused a candidate, where the refusal has a
    /// code of its own.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum GrabAdmissionReason {
        /// The candidate beats the release already downloading for its scope, but
        /// an automatic grab is never submitted beside a download the client is
        /// still working, so it is refused before it is parked or sent.
        QueuedItemBlocksUpgrade => "ADMISSION_QUEUED_ITEM_BLOCKS_UPGRADE",
        /// The candidate is the very release the title already holds, downloads
        /// or keeps waiting for another of its quality profiles, so it is not
        /// fetched a second time.
        HeldForOtherProfile => "ADMISSION_HELD_FOR_OTHER_PROFILE",
        /// The candidate sits in a better tier than the quality profile's
        /// archival quality, and the scope already holds a file, so the
        /// replacement is refused: replacements never go above the archival
        /// quality.
        AboveArchivalQuality => "ADMISSION_ABOVE_ARCHIVAL_QUALITY",
    }
}

/// What the candidate is trying to occupy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AdmissionScope {
    /// A title-scoped file (a movie).
    Title,
    /// One series-movie link.
    SeriesMovieLink(String),
    /// The episode span the candidate covers.
    Episodes(Vec<String>),
}

/// A primary file already occupying part of the target scope.
#[derive(Debug, Clone)]
pub(crate) struct Incumbent {
    /// Position of this file's quality in the profile's ordering; lower is
    /// better, `None` when the quality is not one the profile lists.
    pub tier_index: Option<usize>,
    /// PROPER/REPACK rank of the release this file came from, re-derived from
    /// the row exactly like its bar.
    ///
    /// A row with no `grabbed_release_title` and no `scene_name` falls back to
    /// the file *stem*, and a renamed file (`Show - S01E01 - Title.mkv`) carries
    /// no PROPER/REPACK token — so its revision reads `0` even if the release
    /// was a PROPER, and the first PROPER after a rename looks like a revision
    /// upgrade over itself. There is no cheap fix; what stops the loop is the
    /// exact-identity check in `evaluate_auto_candidate`, which still recognises
    /// a re-grab of the identical release.
    pub revision: i32,
    pub file_id: String,
    pub file_path: String,
    /// The release group that produced this file. A REPACK is a group
    /// re-releasing its own encode, so the comparison needs the incumbent's
    /// group and not just its score.
    pub release_group: Option<String>,
    /// The incumbent's canonical landed score — its bar.
    pub score: i32,
    /// Standing against the title's audio language preferences, from the same
    /// derivation as `score`: the probed tracks, or the remembered release name
    /// when the tracks are untagged.
    pub language: crate::AudioLanguageRank,
    /// Episode ids this file covers. Empty for title and link scopes.
    pub covers: Vec<String>,
    pub created_at: String,
}

/// A release for this scope that is already in the download client's queue.
///
/// Sonarr's `QueueSpecification` treats a queued item exactly as it treats a
/// file on disk, and so do we: it is a pseudo-incumbent on the same
/// tier → revision → score ladder. The alternative — Scryer's old scope-level
/// "something is in flight, skip" — could not tell "the same release is already
/// downloading" from "a 2160p release is available and a 720p one is
/// downloading", so it refused both.
///
/// Its facts are always **re-derived from the submission's release title**, never
/// read out of the `grabbed_release` JSON. That number was computed under
/// whatever profile, persona and rule packs were live at grab time; using it
/// would reintroduce stale decisions instead of applying the current profile,
/// and it does not exist at all for pre-0.18 rows.
#[derive(Debug, Clone)]
pub(crate) struct QueuedRelease {
    /// This claim is retained recent-grab history rather than a live client job.
    pub missing_history: bool,
    /// The client is still working this job, so an automatic submission that
    /// overlaps its scope is refused as a conflict. Admission refuses a
    /// candidate beside it for the same reason rather than admit a grab that
    /// cannot be submitted.
    pub blocks_submission: bool,
    /// A recent missing grab has met both the quality and score cutoffs.
    /// Live client jobs do not use the history cutoff.
    pub history_cutoff_reached: bool,
    pub release_group: Option<String>,
    /// The release name, for the operator-facing message.
    pub title: String,
    /// Episode members covered by the queued submission. Empty for title and
    /// series-movie-link scopes, which are evaluated as single-file subjects.
    pub covers: Vec<String>,
    pub tier_index: Option<usize>,
    pub revision: i32,
    pub score: i32,
    pub language: crate::AudioLanguageRank,
    /// [`release_key`] of `title`, so the gate can tell "the very release that
    /// is already in flight" from "an equal one". `None` when the queued
    /// title is unknown.
    pub release_key: Option<u64>,
    /// Set when the release is held for another of the title's quality
    /// profiles. Such a release is never compared with the candidate; it only
    /// stops the same release being fetched a second time.
    pub held_for_profile: Option<scryer_domain::ProfileSlot>,
}

/// The identity a release name carries for the "already grabbed" refusal:
/// case-folded, with every separator dropped, so `Desert.Warrior.2025.1080p`
/// and `desert warrior 2025 1080p` name the same download. `None` for an empty
/// name, which must never match anything.
pub(crate) fn release_key(title: &str) -> Option<u64> {
    use std::hash::{Hash, Hasher};
    let normalized = title
        .chars()
        .filter(|ch| ch.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect::<String>();
    if normalized.is_empty() {
        return None;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    normalized.hash(&mut hasher);
    Some(hasher.finish())
}

/// Incumbent-aware policy. Both callers build one; only the numbers differ.
///
/// Grab is deliberately the stricter of the two: it applies the persona's churn
/// thresholds, while import asks only that the file be better than what it
/// replaces. Strictness in that direction is safe — anything grab declines was
/// never downloaded — and it is what lets the two share a gate without import
/// second-guessing a download it already authorised.
///
/// There is no "cross-tier" relaxation any more. It existed because the quality
/// tier used to be worth 3200/900/300 *inside* the score, so a whole-tier
/// upgrade showed up as a delta above 1000 and the churn threshold had to be
/// relaxed for it. Tier is now compared before score and a better tier admits
/// outright above this code, so the only thing a delta threshold ever sees is a
/// same-tier comparison — and there is exactly one number for that.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AdmissionPolicy {
    pub allow_upgrades: bool,
    /// Minimum improvement required to displace a same-tier incumbent.
    pub min_delta: i32,
    /// Once an incumbent has reached this score, same-tier improvements stop
    /// being worth the bandwidth. A better *tier* still admits, because it never
    /// reaches this comparison.
    ///
    /// Sonarr's `CutoffFormatScore`, and it is a **ceiling on the incumbent**,
    /// not a floor on the candidate. The two used to be the same profile field
    /// (`min_score_to_grab`), which meant "never grab anything under 100" also
    /// said "stop upgrading once you have 100". The floor is now a veto in
    /// the scorer (`apply_min_score_gate`) and never reaches this module; the
    /// grab lanes fill this from `criteria.cutoff_score`, falling back to
    /// `min_score_to_grab` when the profile forbids upgrades — which is exactly
    /// Sonarr's `profile.UpgradeAllowed ? CutoffFormatScore : MinFormatScore`.
    pub cutoff_score: Option<i32>,
    /// An operator asked for this explicitly. Bypasses every score comparison;
    /// the structural span guard still applies.
    pub manual_override: bool,
    /// Whether the scope's in-flight submissions count as pseudo-incumbents.
    ///
    /// **Grab only.** Import must never re-litigate the queue: the bytes
    /// are already on disk, and refusing them because something else is still
    /// downloading would discard a finished download in favour of one that may
    /// never finish. Queued downloads coexist rather than being canceled;
    /// whichever lands worse is skipped at its own import.
    pub applies_to_queue: bool,
    /// Tier index of the profile's archival quality. A candidate in a better
    /// tier than this never replaces a file already held: the archival
    /// quality is the level kept for long-term retention, and replacements
    /// do not go above it. An unoccupied scope is not capped — the first
    /// grab may land above archival quality. `None` when the profile sets
    /// no archival quality, on the manual policy, and on imports an operator
    /// asked for. An automatic import keeps the cap, so a pack admitted for
    /// its missing members does not replace a held member from above it.
    pub archival_tier_index: Option<usize>,
}

impl AdmissionPolicy {
    pub(crate) fn manual() -> Self {
        Self {
            allow_upgrades: true,
            min_delta: 0,
            cutoff_score: None,
            manual_override: true,
            applies_to_queue: false,
            archival_tier_index: None,
        }
    }

    /// Import's policy: refuse a downgrade, accept anything else.
    ///
    /// Deliberately more permissive than grab, and deliberately *not* strictly
    /// better. The bytes are already on disk; discarding a file that merely ties
    /// the incumbent wastes the download and produces exactly the "existing file
    /// is equal or better" refusal that this change set exists to remove. The
    /// churn thresholds, the profile's upgrade guard and the score floor are
    /// acquisition policy and already ran at grab — re-applying them here would
    /// have import second-guess a download Scryer itself authorised.
    ///
    /// This is how Sonarr splits it: `UpgradableSpecification` (grab) rejects on
    /// `newFormatScore <= currentFormatScore` and applies `UpgradeAllowed`,
    /// `CutoffFormatScore` and `MinUpgradeFormatScore`; the import spec rejects
    /// only `newFormatScore < currentFormatScore` and applies none of them.
    pub(crate) fn not_a_downgrade() -> Self {
        Self {
            allow_upgrades: true,
            min_delta: 0,
            cutoff_score: None,
            manual_override: false,
            applies_to_queue: false,
            archival_tier_index: None,
        }
    }

    /// The improvement this candidate must show over a same-tier incumbent.
    ///
    /// A `min_delta` of `0` means "a tie is good enough" — import's stance. No
    /// floor is imposed here: grab's personas all set a positive same-tier
    /// delta, so the only policy that reaches zero is the one that means to.
    fn required_delta(&self) -> i32 {
        self.min_delta
    }

    /// Whether an incumbent has already reached the profile's format cutoff,
    /// past which same-tier trimmings stop earning bandwidth.
    ///
    /// This is only ever consulted for a same-tier comparison: a better tier has
    /// already admitted by the time control reaches here.
    fn incumbent_at_format_cutoff(&self, incumbent_score: i32) -> bool {
        self.cutoff_score
            .is_some_and(|cutoff| incumbent_score >= cutoff)
    }

    /// The candidate and archival tier indices when the candidate sits in a
    /// better tier than the profile's archival quality. Tier indices run
    /// best-first, so above archival is a smaller index. A candidate with
    /// no known tier is never above the cap: unknown quality is the
    /// profile's `allow_unknown_quality` decision, made in the scorer.
    fn above_archival_quality(&self, candidate: CandidateFacts) -> Option<(usize, usize)> {
        let archival_tier_index = self.archival_tier_index?;
        let candidate_tier_index = candidate.tier_index?;
        (candidate_tier_index < archival_tier_index)
            .then_some((candidate_tier_index, archival_tier_index))
    }
}

/// What a candidate is, for admission purposes: where it sits in the profile's
/// quality ordering, whether it is a re-release of that quality, and what it
/// scores within that tier — compared in exactly that order.
///
/// Three separate values rather than one number. Sonarr compares
/// `QualityModelComparer` (quality, then revision) first and only consults the
/// custom-format score when both are equal; folding any of it into the score is
/// what let a size cliff outweigh a resolution step here.
#[derive(Debug, Clone, Copy)]
pub(crate) struct CandidateFacts<'a> {
    pub release_group: Option<&'a str>,
    pub ignore_proper_repack: bool,
    pub tier_index: Option<usize>,
    /// PROPER/REPACK rank; [`crate::acquisition::scoring::revision_rank`].
    pub revision: i32,
    pub score: i32,
    /// Standing against the title's audio language preferences. Neutral unless
    /// the caller attaches one with [`CandidateFacts::with_language`].
    pub language: crate::AudioLanguageRank,
    /// [`release_key`] of the candidate's release name, when the caller knows
    /// it. Only the queue comparison reads it: a candidate that *is* the
    /// queued release is refused before any ladder runs.
    pub release_key: Option<u64>,
    /// The order the profile judging this candidate compares releases in. The
    /// default order unless the caller attaches the profile's own with
    /// [`CandidateFacts::with_pipeline`].
    pub pipeline: DecisionPipeline,
}

impl<'a> CandidateFacts<'a> {
    pub(crate) fn new(tier_index: Option<usize>, revision: i32, score: i32) -> Self {
        Self {
            tier_index,
            revision,
            score,
            language: crate::AudioLanguageRank::default(),
            release_key: None,
            release_group: None,
            ignore_proper_repack: false,
            pipeline: DecisionPipeline::default_order(),
        }
    }

    pub(crate) fn with_pipeline(mut self, pipeline: DecisionPipeline) -> Self {
        self.pipeline = pipeline;
        self
    }

    pub(crate) fn with_revision_policy(mut self, group: Option<&'a str>, ignore: bool) -> Self {
        self.release_group = group;
        self.ignore_proper_repack = ignore;
        self
    }

    /// The release group, the profile's revision switch and its decision
    /// order, all read off one profile.
    pub(crate) fn with_profile_policy(
        self,
        group: Option<&'a str>,
        criteria: &crate::QualityProfileCriteria,
    ) -> Self {
        self.with_revision_policy(group, criteria.ignore_proper_repack)
            .with_pipeline(criteria.decision_pipeline)
    }

    /// Whether PROPER/REPACK ranks are ignored: the profile's switch is on, or
    /// its pipeline has no revision gate; see
    /// [`DecisionPipeline::ignores_revisions`].
    pub(crate) fn ignores_revision(self) -> bool {
        self.pipeline.ignores_revisions(self.ignore_proper_repack)
    }

    /// The candidate as the decision steps read it. The one builder for a
    /// candidate; see [`SideFacts`].
    pub(crate) fn facts(&self) -> Facts<'a> {
        Facts {
            side: SideFacts {
                tier_sort_key: tier_sort_key(self.tier_index),
                language: self.language,
            },
            release_group: self.release_group,
            revision: self.revision,
            ignores_revision: self.ignores_revision(),
        }
    }

    pub(crate) fn with_language(mut self, language: crate::AudioLanguageRank) -> Self {
        self.language = language;
        self
    }

    /// Attach the candidate's release identity; see [`release_key`].
    pub(crate) fn with_release_title(mut self, title: &str) -> Self {
        self.release_key = release_key(title);
        self
    }
}

/// A stable rank within one scope, never a comparison between unrelated candidates.
pub(crate) fn revision_preference(
    candidate: CandidateFacts<'_>,
    subject: &AdmissionSubject,
) -> i32 {
    let mut improves = false;
    let facts = candidate.facts();
    let occupied = subject
        .incumbents
        .iter()
        .map(Incumbent::facts)
        .chain(subject.queued.iter().map(QueuedRelease::facts));
    for held in occupied {
        if !facts.is_related_to(&held) || candidate.revision < held.revision {
            return 0;
        }
        improves |= candidate.revision > held.revision;
    }
    if improves { candidate.revision } else { 0 }
}

/// The quality tier as an ascending sort key: best tier first, unlisted
/// qualities last.
///
/// Anywhere that has to *order* files or releases by tier rather than compare
/// two of them — the search rank head, the scan's primary-role election —
/// reaches for this, so no sort can quietly disagree with the gate about which
/// of two qualities is better.
pub(crate) fn tier_sort_key(tier_index: Option<usize>) -> usize {
    tier_index.unwrap_or(usize::MAX)
}

/// Where a held file sits on the profile's ladder before its score; lower is
/// better. The gates of `pipeline`, in its order.
pub(crate) fn incumbent_ladder_key(
    pipeline: &DecisionPipeline,
    side: SideFacts,
) -> crate::decision_pipeline::GateKey {
    crate::decision_pipeline::held_key(pipeline, side)
}

impl Incumbent {
    /// The file as the decision steps read it. The one builder for a file
    /// on disk; see [`SideFacts`].
    pub(crate) fn facts(&self) -> Facts<'_> {
        Facts {
            side: SideFacts {
                tier_sort_key: tier_sort_key(self.tier_index),
                language: self.language,
            },
            release_group: self.release_group.as_deref(),
            revision: self.revision,
            ignores_revision: false,
        }
    }
}

impl QueuedRelease {
    /// The queued release as the decision steps read it. The one builder for
    /// a queued release; see [`SideFacts`].
    pub(crate) fn facts(&self) -> Facts<'_> {
        Facts {
            side: SideFacts {
                tier_sort_key: tier_sort_key(self.tier_index),
                language: self.language,
            },
            release_group: self.release_group.as_deref(),
            revision: self.revision,
            ignores_revision: false,
        }
    }
}

/// The profile's ladder between the candidate and one held file.
fn ladder_against_incumbent(candidate: CandidateFacts, incumbent: &Incumbent) -> LadderOutcome {
    crate::decision_pipeline::walk(&candidate.pipeline, &candidate.facts(), &incumbent.facts())
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AdmissionRejectionReason {
    /// The candidate sits in a lower quality tier than the incumbent. No score
    /// rescues this: a 720p file does not replace a 1080p one because it has a
    /// better release group.
    LowerQualityTier,
    /// The incumbent carries a better preferred audio language, and every gate
    /// ahead of the preferred-language gate tied.
    LowerLanguagePreference {
        incumbent_preferred_rank: u16,
        candidate_preferred_rank: u16,
    },
    /// Every gate ahead of the optional-language gate tied, and the incumbent
    /// carries more of the optional audio languages.
    FewerOptionalLanguages {
        incumbent_optional_hits: u16,
        candidate_optional_hits: u16,
    },
    /// An incumbent covers episodes the candidate does not, so replacing it
    /// would silently drop coverage.
    BroaderIncumbentSpan,
    /// Same tier, but the incumbent is the later revision — the candidate is a
    /// plain release facing a PROPER or a REPACK. Sonarr's `BetterRevision`.
    LowerRevision {
        incumbent_revision: i32,
        candidate_revision: i32,
    },
    /// The profile forbids upgrades and something is already there.
    UpgradesDisabled,
    /// The candidate sits in a better tier than the profile's archival
    /// quality, and something is already there. Replacements never go above
    /// the archival quality; only the first grab into an unoccupied scope
    /// may land above it.
    AboveArchivalQuality {
        candidate_tier_index: usize,
        archival_tier_index: usize,
    },
    /// A monitored member of this collection has not aired yet, so no pack can
    /// contain it. Sonarr's `FullSeasonSpecification`: fetching a "season pack"
    /// mid-season buys a partial season at pack bandwidth and then blocks the
    /// per-episode searches that would actually fill it.
    SeasonIncomplete,
    NotAnUpgrade {
        incumbent_score: i32,
        candidate_score: i32,
        required_delta: i32,
    },
    /// A release already in the download queue for this scope is equal or
    /// better, so fetching this one buys nothing. Sonarr's `QueueSpecification`.
    QueuedEqualOrBetter {
        queued_title: String,
        queued_score: i32,
        candidate_score: i32,
    },
    /// The candidate *is* the release already grabbed for this scope — same
    /// name, still in flight or still unresolved. Never fetched twice, whatever
    /// the scores say: a second copy of the same bytes is never an upgrade.
    QueuedSameRelease { queued_title: String },
    /// The candidate would otherwise be admitted, but its scope overlaps a
    /// download the client is still working. An automatic grab is never
    /// submitted beside such a download, so it is not admitted either. A pack
    /// that would fill other missing members waits too: submission refuses any
    /// overlap, not only an overlap the pack would improve.
    QueuedItemBlocksUpgrade { queued_title: String },
    /// Every step ahead of `step` tied and what is held wins at `step`: the
    /// refusal of a preference step that does not raise a reason of its own
    /// (see [`crate::acquisition::decision_steps::PreferenceStep::refusal`]).
    LostAtStep { step: DecisionGate },
    /// The incumbent has already reached the profile's `cutoff_score`, so no
    /// same-tier candidate is worth the bandwidth however far ahead it scores.
    /// Sonarr's `CustomFormatCutoff`, kept distinct from `NotAnUpgrade` because
    /// reporting a `required_delta` the candidate could never have cleared reads
    /// as a threshold an operator can tune, and it is not one.
    FormatCutoffReached {
        incumbent_score: i32,
        cutoff_score: i32,
    },
    /// The candidate is the very release the title already holds, downloads
    /// or keeps waiting for another of its quality profiles. One release is
    /// never fetched twice for one title.
    HeldForOtherProfile {
        held_title: String,
        profile_slot: scryer_domain::ProfileSlot,
    },
}

impl AdmissionRejectionReason {
    /// The step of the profile's decision pipeline this refusal came from.
    /// `None` for a refusal that is policy or structure rather than a
    /// comparison: the upgrade guard, the queue, the span, the season.
    pub(crate) fn deciding_step(&self) -> Option<ReleaseDecidingStep> {
        match self {
            Self::LostAtStep { step } => Some(ReleaseDecidingStep::Gate(*step)),
            // A step's own refusal: the step that claims it raised it.
            Self::LowerQualityTier
            | Self::LowerRevision { .. }
            | Self::LowerLanguagePreference { .. }
            | Self::FewerOptionalLanguages { .. } => crate::acquisition::decision_steps::STEPS
                .iter()
                .find(|step| step.claims(self))
                .map(|step| ReleaseDecidingStep::Gate(step.id())),
            Self::NotAnUpgrade { .. } | Self::FormatCutoffReached { .. } => {
                Some(ReleaseDecidingStep::Score)
            }
            Self::BroaderIncumbentSpan
            | Self::UpgradesDisabled
            | Self::AboveArchivalQuality { .. }
            | Self::SeasonIncomplete
            | Self::QueuedEqualOrBetter { .. }
            | Self::QueuedSameRelease { .. }
            | Self::QueuedItemBlocksUpgrade { .. }
            | Self::HeldForOtherProfile { .. } => None,
        }
    }

    /// The stable code of a refusal that has one of its own.
    pub(crate) fn reason_code(&self) -> Option<GrabAdmissionReason> {
        match self {
            Self::QueuedItemBlocksUpgrade { .. } => {
                Some(GrabAdmissionReason::QueuedItemBlocksUpgrade)
            }
            Self::HeldForOtherProfile { .. } => Some(GrabAdmissionReason::HeldForOtherProfile),
            Self::AboveArchivalQuality { .. } => Some(GrabAdmissionReason::AboveArchivalQuality),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
pub(crate) struct AdmissionRejection {
    pub reason: AdmissionRejectionReason,
    pub message: String,
    pub incumbent_file_id: String,
    pub incumbent_file_path: String,
}

#[derive(Debug, Clone)]
pub(crate) enum AdmissionVerdict {
    Admit {
        /// Incumbent file ids the candidate displaces, best-first. Empty when
        /// the scope was unoccupied.
        ranked_superseded: Vec<String>,
        previous_best_score: i32,
    },
    Reject(AdmissionRejection),
}

impl AdmissionVerdict {
    /// Assertions only; production reads [`AdmissionVerdict::rejection`].
    #[cfg(test)]
    pub(crate) fn is_admitted(&self) -> bool {
        matches!(self, Self::Admit { .. })
    }

    /// Incumbent file ids this candidate displaces, best-first. Empty on a
    /// rejection and on an unoccupied scope.
    ///
    /// **Assertions only.** Production destructures the verdict — `decide_import`
    /// needs `previous_best_score` off the same arm — so this exists to keep the
    /// tests reading like the contract rather than like a match.
    #[cfg(test)]
    pub(crate) fn superseded(&self) -> &[String] {
        match self {
            Self::Admit {
                ranked_superseded, ..
            } => ranked_superseded,
            Self::Reject(_) => &[],
        }
    }

    pub(crate) fn rejection(&self) -> Option<&AdmissionRejection> {
        match self {
            Self::Admit { .. } => None,
            Self::Reject(rejection) => Some(rejection),
        }
    }

    /// Which step of the candidate's decision pipeline settled this verdict.
    ///
    /// A refusal names the step it came from, when it came from one. An
    /// admission names the step the candidate beat the best held file on;
    /// an unoccupied scope, or a scope admitted only because a member is
    /// missing, was settled by no comparison at all.
    pub(crate) fn decided_by(
        &self,
        subject: &AdmissionSubject,
        candidate: CandidateFacts,
    ) -> Option<ReleaseDecidingStep> {
        match self {
            Self::Reject(rejection) => rejection.reason.deciding_step(),
            Self::Admit { .. } => {
                let best = subject.best_incumbent_record(&candidate.pipeline)?;
                match ladder_against_incumbent(candidate, best) {
                    LadderOutcome::Won(gate) => Some(ReleaseDecidingStep::Gate(gate)),
                    LadderOutcome::ReachedScore => Some(ReleaseDecidingStep::Score),
                    LadderOutcome::Lost(_) => None,
                }
            }
        }
    }
}

/// The target scope together with the primary files currently occupying it.
///
/// Holding both means callers cannot pair a scope with the wrong incumbent list,
/// and the primary-only filter happens once here instead of in each gate.
#[derive(Debug, Clone)]
pub(crate) struct AdmissionSubject {
    /// Whether this scope is filled by one file per member rather than a single
    /// file spanning all of them.
    ///
    /// This is the difference between grabbing a season pack and importing one
    /// file that covers a season. A pack arrives as one file per episode, each
    /// gated on its own at import, so one improvable episode is reason enough to
    /// fetch it — Sonarr's `SeasonPackUpgrade::Any`. A single file replacing a
    /// whole span must beat everything it displaces, or the episodes it does not
    /// improve are silently downgraded.
    per_member: bool,
    /// Monitored members of this scope whose air date is still far enough in the
    /// future that no release can contain them. Only meaningful for a
    /// per-member (season pack) subject; see [`AdmissionSubject::with_unaired_members`].
    unaired_members: usize,
    scope: AdmissionScope,
    incumbents: Vec<Incumbent>,
    /// In-flight submissions covering this scope; see [`QueuedRelease`]. Only
    /// the grab policy consults them.
    queued: Vec<QueuedRelease>,
    /// Releases the title holds for its other quality profiles over this
    /// scope; see [`QueuedRelease::held_for_profile`].
    other_profile_holds: Vec<QueuedRelease>,
}

impl AdmissionSubject {
    /// Build a subject, keeping only files that are genuinely upgrade targets.
    ///
    /// `is_primary` is supplied by the caller because the two sides derive the
    /// role differently in the store — the point is that both end up filtering.
    pub(crate) fn new(
        scope: AdmissionScope,
        incumbents: impl IntoIterator<Item = (Incumbent, bool)>,
    ) -> Self {
        let mut incumbents: Vec<Incumbent> = incumbents
            .into_iter()
            .filter_map(|(incumbent, is_primary)| is_primary.then_some(incumbent))
            .collect();

        // Best-first: highest bar, then newest, then id — a total order, so the
        // verdict never depends on the order rows came back from the store.
        incumbents.sort_by(|left, right| {
            right
                .score
                .cmp(&left.score)
                .then_with(|| right.created_at.cmp(&left.created_at))
                .then_with(|| right.file_id.cmp(&left.file_id))
        });

        Self {
            per_member: false,
            unaired_members: 0,
            scope,
            incumbents,
            queued: Vec::new(),
            other_profile_holds: Vec::new(),
        }
    }

    /// Attach the scope's in-flight submissions as pseudo-incumbents. A
    /// release held for another quality profile is kept apart: it only stops
    /// the same release being fetched twice.
    pub(crate) fn with_queued(mut self, queued: Vec<QueuedRelease>) -> Self {
        let (other_profile_holds, queued) = queued
            .into_iter()
            .partition(|queued| queued.held_for_profile.is_some());
        self.queued = queued;
        self.other_profile_holds = other_profile_holds;
        self
    }

    /// Mark this scope as filled by one file per member — a season pack grab.
    /// See [`AdmissionSubject::per_member`].
    pub(crate) fn per_member(mut self) -> Self {
        self.per_member = true;
        self
    }

    /// How many monitored members have not aired yet.
    ///
    /// A pack cannot contain an episode that does not exist, so any positive
    /// count makes a pack grab a guaranteed partial fetch —
    /// [`AdmissionRejectionReason::SeasonIncomplete`]. Counted by the caller,
    /// which is where the clock and the catalog live.
    pub(crate) fn with_unaired_members(mut self, unaired_members: usize) -> Self {
        self.unaired_members = unaired_members;
        self
    }

    pub(crate) fn is_unoccupied(&self) -> bool {
        self.incumbents.is_empty()
    }

    pub(crate) fn incumbents(&self) -> &[Incumbent] {
        &self.incumbents
    }

    pub(crate) fn best_score(&self) -> Option<i32> {
        self.incumbents
            .iter()
            .map(|incumbent| incumbent.score)
            .max()
    }

    /// The tier and score of the best file in scope — the bar a candidate has to
    /// clear, in the order admission compares them: **tier first, then score**.
    /// `None` when nothing occupies the scope.
    ///
    /// Deliberately not [`AdmissionSubject::best_score`] plus that file's tier.
    /// `best_score` sorts on the number alone, so in a scope holding a 2160p file
    /// scoring 100 and a 1080p one scoring 900 it names the 1080p file — and a
    /// 1080p candidate compared against it would look like a tier upgrade. The
    /// bar is the best *file*, judged the way the gate judges files.
    #[cfg(test)]
    pub(crate) fn best_incumbent(&self) -> Option<(Option<usize>, i32)> {
        self.best_incumbent_record(&DecisionPipeline::default_order())
            .map(|incumbent| (incumbent.tier_index, incumbent.score))
    }

    /// The whole record behind [`AdmissionSubject::best_incumbent`].
    ///
    /// The cutoff gate needs more than the pair: the incumbent's revision (to
    /// decide whether a candidate is a revision upgrade over it) and its
    /// `created_at` (for the old-file guard). Reading them off the same record
    /// the bar came from is what stops the two answers describing different
    /// files. Files are ordered by [`incumbent_ladder_key`] under the judging
    /// profile's pipeline, then by score.
    pub(crate) fn best_incumbent_record(&self, pipeline: &DecisionPipeline) -> Option<&Incumbent> {
        self.incumbents.iter().min_by(|left, right| {
            let rank =
                |incumbent: &Incumbent| incumbent_ladder_key(pipeline, incumbent.facts().side);
            rank(left)
                .cmp(&rank(right))
                .then_with(|| right.score.cmp(&left.score))
        })
    }
}

/// Refuse when a release already in the queue for this scope is equal or better.
///
/// The same pipeline an incumbent gets, with two deliberate omissions: no
/// format cutoff (nothing has landed, so "this scope is already good enough" is
/// not the question being asked). The churn delta *does* apply, matching
/// Sonarr's `MinUpgradeFormatScore` inside `QueueSpecification`: two
/// near-identical releases downloading in parallel is the waste this rule
/// exists to prevent.
///
/// `Some` names the step the candidate won on.
fn queued_candidate_win(
    candidate: CandidateFacts,
    queued: &QueuedRelease,
    policy: &AdmissionPolicy,
) -> Option<ReleaseDecidingStep> {
    let candidate_facts = candidate.facts();
    let held = queued.facts();
    // A recent grab that already met the cutoffs yields only to what a file
    // on disk at its cutoff yields to, by the same rule.
    if queued.history_cutoff_reached
        && !candidate
            .pipeline
            .passes_reached_cutoff(&candidate_facts, &held)
    {
        return None;
    }
    match crate::decision_pipeline::walk(&candidate.pipeline, &candidate_facts, &held) {
        LadderOutcome::Won(gate) => Some(ReleaseDecidingStep::Gate(gate)),
        LadderOutcome::Lost(_) => None,
        // A tie is never a win over a download already in flight: with a zero
        // churn threshold the old `>=` admitted an identical score, and the
        // scope fetched the same release again every pass.
        LadderOutcome::ReachedScore => (candidate.score.saturating_sub(queued.score)
            >= policy.required_delta().max(1))
        .then_some(ReleaseDecidingStep::Score),
    }
}

fn queued_blocks_candidate(
    queued: &QueuedRelease,
    candidate: CandidateFacts,
    policy: &AdmissionPolicy,
) -> bool {
    policy.applies_to_queue
        && !policy.manual_override
        && queued_candidate_win(candidate, queued, policy).is_none()
}

fn queued_equal_or_better_rejection(
    queued: &QueuedRelease,
    candidate: CandidateFacts,
) -> AdmissionRejection {
    AdmissionRejection {
        reason: AdmissionRejectionReason::QueuedEqualOrBetter {
            queued_title: queued.title.clone(),
            queued_score: queued.score,
            candidate_score: candidate.score,
        },
        message: format!(
            "{} is already downloading for this scope and is equal or better (score {} >= {})",
            queued.title, queued.score, candidate.score
        ),
        incumbent_file_id: String::new(),
        incumbent_file_path: String::new(),
    }
}

/// The refusal for a candidate that would be admitted beside a download the
/// client is still working. One construction for the single-scope ladder and
/// the per-member pack path, so the two cannot drift.
fn queued_item_blocks_upgrade(queued: &QueuedRelease) -> AdmissionRejection {
    AdmissionRejection {
        reason: AdmissionRejectionReason::QueuedItemBlocksUpgrade {
            queued_title: queued.title.clone(),
        },
        message: format!(
            "{} is still downloading for this scope; a better release is not fetched beside it",
            queued.title
        ),
        incumbent_file_id: String::new(),
        incumbent_file_path: String::new(),
    }
}

/// The refusal for a release another quality profile of the title already
/// holds, whether it is still downloading or has landed as that profile's
/// file. Checked by [`evaluate_admission`] first, and by the grab classifier
/// before its own "already in the queue" check, so the hold is what the
/// decision names.
pub(crate) fn held_for_other_profile_rejection(
    subject: &AdmissionSubject,
    candidate: CandidateFacts,
) -> Option<AdmissionRejection> {
    let release_key = candidate.release_key?;
    let held = subject
        .other_profile_holds
        .iter()
        .find(|held| held.release_key == Some(release_key))?;
    let profile_slot = held.held_for_profile.clone()?;
    Some(AdmissionRejection {
        message: format!(
            "{} is already held for another quality profile of this title; the same release is not fetched twice",
            held.title
        ),
        reason: AdmissionRejectionReason::HeldForOtherProfile {
            held_title: held.title.clone(),
            profile_slot,
        },
        incumbent_file_id: String::new(),
        incumbent_file_path: String::new(),
    })
}

fn queued_rejection(
    subject: &AdmissionSubject,
    candidate: CandidateFacts,
    policy: &AdmissionPolicy,
) -> Option<AdmissionRejection> {
    if !policy.applies_to_queue || policy.manual_override {
        return None;
    }
    subject.queued.iter().find_map(|queued| {
        // The very release that is already grabbed is refused before any
        // comparison: no score, size or profile change makes a second copy
        // of the same download worth fetching. This is the guard that stops
        // a scope re-grabbing one release every sync while the first copy
        // is still working its way through the client.
        if candidate.release_key.is_some() && candidate.release_key == queued.release_key {
            return Some(AdmissionRejection {
                reason: AdmissionRejectionReason::QueuedSameRelease {
                    queued_title: queued.title.clone(),
                },
                message: format!(
                    "{} is already grabbed for this scope; the same release is not fetched twice",
                    queued.title
                ),
                incumbent_file_id: String::new(),
                incumbent_file_path: String::new(),
            });
        }
        // The same pipeline an incumbent gets.
        let win = queued_candidate_win(candidate, queued, policy);
        match win {
            // Winning does not make room: the submission that follows refuses
            // any automatic grab whose scope overlaps a download the client is
            // still working. Admitting it would park a grab that can never be
            // sent, retried every pass.
            Some(_) if queued.blocks_submission => Some(queued_item_blocks_upgrade(queued)),
            // A revision upgrade admits regardless of `allow_upgrades`, exactly
            // as it does over a file on disk.
            Some(step) if step.admits_despite_upgrade_guard() => None,
            // Sonarr's `QueueUpgradesNotAllowed`: the candidate would only be
            // an *upgrade* over what is already downloading, and the profile
            // forbids upgrades — so it is not fetched beside it either.
            Some(_) if !policy.allow_upgrades => {
                Some(AdmissionRejection {
                    reason: AdmissionRejectionReason::UpgradesDisabled,
                    message: format!(
                        "{} is already downloading for this scope and the quality profile disallows upgrades",
                        queued.title
                    ),
                    incumbent_file_id: String::new(),
                    incumbent_file_path: String::new(),
                })
            }
            Some(_) => None,
            None => Some(queued_equal_or_better_rejection(queued, candidate)),
        }
    })
}

/// "The profile forbids upgrades and this file is in the way." One
/// construction because three branches of the ladder reach it and their wording
/// must not drift.
pub(crate) fn upgrades_disabled(incumbent: &Incumbent) -> AdmissionRejection {
    AdmissionRejection {
        reason: AdmissionRejectionReason::UpgradesDisabled,
        message: format!(
            "existing file {} cannot be replaced because the quality profile disallows upgrades",
            incumbent.file_path
        ),
        incumbent_file_id: incumbent.file_id.clone(),
        incumbent_file_path: incumbent.file_path.clone(),
    }
}

/// Whether a revision win repairs the file in its own tier: only then does it
/// escape the archival cap.
fn repairs_held_tier(candidate: CandidateFacts, incumbent: &Incumbent) -> bool {
    candidate.tier_index == incumbent.tier_index
}

/// "The candidate is above the profile's archival quality and this file is
/// in the way." One construction because the single-file ladder and the pack
/// summary both reach it and their wording must not drift.
fn above_archival_quality(
    incumbent: &Incumbent,
    candidate_tier_index: usize,
    archival_tier_index: usize,
) -> AdmissionRejection {
    AdmissionRejection {
        reason: AdmissionRejectionReason::AboveArchivalQuality {
            candidate_tier_index,
            archival_tier_index,
        },
        message: format!(
            "existing file {} cannot be replaced above the quality profile's archival quality",
            incumbent.file_path
        ),
        incumbent_file_id: incumbent.file_id.clone(),
        incumbent_file_path: incumbent.file_path.clone(),
    }
}

/// The incumbent has reached the profile's format cutoff, when it has.
fn format_cutoff_reached(
    incumbent: &Incumbent,
    policy: &AdmissionPolicy,
) -> Option<AdmissionRejection> {
    let cutoff_score = policy
        .cutoff_score
        .filter(|cutoff| incumbent.score >= *cutoff)?;
    Some(AdmissionRejection {
        reason: AdmissionRejectionReason::FormatCutoffReached {
            incumbent_score: incumbent.score,
            cutoff_score,
        },
        message: format!(
            "existing file {} has reached the profile's score cutoff ({} >= {})",
            incumbent.file_path, incumbent.score, cutoff_score
        ),
        incumbent_file_id: incumbent.file_id.clone(),
        incumbent_file_path: incumbent.file_path.clone(),
    })
}

fn not_an_upgrade(
    incumbent: &Incumbent,
    candidate: CandidateFacts,
    policy: &AdmissionPolicy,
) -> AdmissionRejection {
    AdmissionRejection {
        reason: AdmissionRejectionReason::NotAnUpgrade {
            incumbent_score: incumbent.score,
            candidate_score: candidate.score,
            required_delta: policy.required_delta(),
        },
        message: format!(
            "existing file {} is equal or better (score {} >= {})",
            incumbent.file_path, incumbent.score, candidate.score
        ),
        incumbent_file_id: incumbent.file_id.clone(),
        incumbent_file_path: incumbent.file_path.clone(),
    }
}

/// The refusal for losing to an incumbent at `gate`: the step builds it.
fn lost_at_gate(
    gate: DecisionGate,
    incumbent: &Incumbent,
    candidate: CandidateFacts,
    policy: &AdmissionPolicy,
) -> AdmissionRejection {
    gate.step().refusal(incumbent, candidate, policy)
}

/// Admit when at least one member of the scope would be improved.
///
/// An unoccupied member counts as an improvement — it is missing, and fetching
/// it is the whole point. A member held by a file the candidate cannot beat is
/// simply not a reason to fetch; it is not a reason to refuse either, because
/// the members that *would* improve still justify the download and each member
/// is gated again on its own at import.
///
/// The one refusal that overrides all of that is [`AdmissionRejectionReason::SeasonIncomplete`]:
/// a pack cannot contain an episode that has not aired, so a pack fetched while
/// the season is still airing is guaranteed to be partial. Sonarr's
/// `FullSeasonSpecification`.
fn evaluate_any_member(
    subject: &AdmissionSubject,
    candidate: CandidateFacts,
    policy: &AdmissionPolicy,
) -> AdmissionVerdict {
    let candidate_score = candidate.score;
    let occupied: usize = subject.incumbents.len();

    // A pack scope with no members is a season nobody monitors. There is
    // nothing to fill and nothing to improve, so falling through to the
    // unoccupied "admit" below would fetch a whole season on the strength of
    // having no reason not to. Refused, with its own message so the decision log
    // does not read as an airing-season refusal.
    if matches!(&subject.scope, AdmissionScope::Episodes(ids) if ids.is_empty()) {
        return AdmissionVerdict::Reject(AdmissionRejection {
            reason: AdmissionRejectionReason::SeasonIncomplete,
            message: "no monitored episodes in this season, so there is nothing a pack could fill"
                .to_string(),
            incumbent_file_id: String::new(),
            incumbent_file_path: String::new(),
        });
    }

    if subject.unaired_members > 0 {
        let blocker = subject.incumbents.first();
        return AdmissionVerdict::Reject(AdmissionRejection {
            reason: AdmissionRejectionReason::SeasonIncomplete,
            message: format!(
                "{} monitored episode(s) in this season have not aired yet, so no pack can be complete",
                subject.unaired_members
            ),
            incumbent_file_id: blocker.map_or_default(|i| i.file_id.clone()),
            incumbent_file_path: blocker.map_or_default(|i| i.file_path.clone()),
        });
    }

    // An operator asked for this pack by hand, so no score is consulted (m11) —
    // the same exemption `evaluate_admission` gives a manual replacement. The
    // structural refusals above stay binding: `SeasonIncomplete` is not a
    // preference, and a pack that cannot contain half its episodes is still a
    // partial fetch however it was requested.
    if policy.manual_override {
        return AdmissionVerdict::Admit {
            ranked_superseded: subject
                .incumbents
                .iter()
                .map(|incumbent| incumbent.file_id.clone())
                .collect(),
            previous_best_score: subject.best_score().unwrap_or(0),
        };
    }

    if policy.applies_to_queue
        && let Some(queued) = subject.queued.iter().find(|queued| {
            candidate.release_key.is_some() && candidate.release_key == queued.release_key
        })
    {
        return AdmissionVerdict::Reject(AdmissionRejection {
            reason: AdmissionRejectionReason::QueuedSameRelease {
                queued_title: queued.title.clone(),
            },
            message: format!(
                "{} is already grabbed for this scope; the same release is not fetched twice",
                queued.title
            ),
            incumbent_file_id: String::new(),
            incumbent_file_path: String::new(),
        });
    }

    let (members, incumbent_covered_members, queued_covered_members) = match &subject.scope {
        AdmissionScope::Episodes(ids) => {
            let members: HashSet<&str> = ids.iter().map(String::as_str).collect();
            let incumbent_covered_members: HashSet<&str> = subject
                .incumbents
                .iter()
                .flat_map(|incumbent| incumbent.covers.iter())
                .map(String::as_str)
                .filter(|episode_id| members.contains(episode_id))
                .collect();
            let queued_covered_members: HashSet<&str> = subject
                .queued
                .iter()
                .filter(|queued| queued_blocks_candidate(queued, candidate, policy))
                .flat_map(|queued| queued.covers.iter())
                .map(String::as_str)
                .filter(|episode_id| members.contains(episode_id))
                .collect();
            (ids.len(), incumbent_covered_members, queued_covered_members)
        }
        AdmissionScope::Title | AdmissionScope::SeriesMovieLink(_) => {
            (occupied, HashSet::new(), HashSet::new())
        }
    };

    let improvable: Vec<String> = subject
        .incumbents
        .iter()
        .filter(|incumbent| {
            let covered_members: Vec<&str> = incumbent
                .covers
                .iter()
                .map(String::as_str)
                .filter(|episode_id| incumbent_covered_members.contains(episode_id))
                .collect();
            if !covered_members.is_empty()
                && covered_members
                    .iter()
                    .all(|episode_id| queued_covered_members.contains(episode_id))
            {
                return false;
            }
            // Same pipeline as `evaluate_admission`, per member. A revision
            // win improves the member whatever the profile says about
            // upgrades — see the note at the single-file ladder. A member
            // the candidate would replace from above the archival quality
            // is not improved; missing members still admit the pack, as
            // the first grab into an unoccupied scope may land above it.
            match ladder_against_incumbent(candidate, incumbent) {
                LadderOutcome::Lost(_) => false,
                LadderOutcome::Won(gate) => {
                    let within_cap = policy.above_archival_quality(candidate).is_none();
                    if gate.step().admits_despite_upgrade_guard() {
                        within_cap || repairs_held_tier(candidate, incumbent)
                    } else {
                        policy.allow_upgrades && within_cap
                    }
                }
                LadderOutcome::ReachedScore => {
                    policy.allow_upgrades
                        && policy.above_archival_quality(candidate).is_none()
                        && !policy.incumbent_at_format_cutoff(incumbent.score)
                        && candidate_score.saturating_sub(incumbent.score)
                            >= policy.required_delta()
                }
            }
        })
        .map(|incumbent| incumbent.file_id.clone())
        .collect();

    let covered_members = incumbent_covered_members
        .union(&queued_covered_members)
        .count();
    let has_missing_member = members > covered_members;

    if has_missing_member || !improvable.is_empty() {
        return AdmissionVerdict::Admit {
            ranked_superseded: improvable,
            previous_best_score: subject.best_score().unwrap_or(0),
        };
    }

    if members > 0
        && queued_covered_members.len() == members
        && let Some(queued) = subject
            .queued
            .iter()
            .find(|queued| queued_blocks_candidate(queued, candidate, policy))
    {
        return AdmissionVerdict::Reject(queued_equal_or_better_rejection(queued, candidate));
    }

    // No missing member, nothing improvable — and, when the member set is empty
    // (every episode unmonitored), nothing to refuse *for* either. An empty
    // subject is unoccupied, not a panic: the monitored/unaired filtering above
    // this function can legitimately produce one.
    let Some(blocker) = subject
        .incumbents
        .iter()
        .max_by_key(|incumbent| incumbent.score)
    else {
        return AdmissionVerdict::Admit {
            ranked_superseded: Vec::new(),
            previous_best_score: 0,
        };
    };

    // The pipeline's leading gates first. A pack every member of which is held
    // by a *better quality* file was refused as `NotAnUpgrade` with a
    // `required_delta` the candidate could never have cleared — a threshold an
    // operator might go and tune, when the honest answer is that no score
    // crosses a tier.
    let lost_to_every_member = candidate.pipeline.pack_summary_gates().find_map(|gate| {
        let candidate_facts = candidate.facts();
        subject
            .incumbents
            .iter()
            .all(|incumbent| {
                crate::decision_pipeline::compare_at(gate, &candidate_facts, &incumbent.facts())
                    == std::cmp::Ordering::Less
            })
            .then(|| gate.step().pack_refusal(blocker, candidate))
            .flatten()
    });

    let (reason, message) = if let Some(summary) = lost_to_every_member {
        summary
    } else if !policy.allow_upgrades {
        (
            AdmissionRejectionReason::UpgradesDisabled,
            "this pack cannot replace anything because the quality profile disallows upgrades"
                .to_string(),
        )
    } else if let Some((candidate_tier_index, archival_tier_index)) =
        policy.above_archival_quality(candidate)
    {
        (
            AdmissionRejectionReason::AboveArchivalQuality {
                candidate_tier_index,
                archival_tier_index,
            },
            "this pack cannot replace anything above the quality profile's archival quality"
                .to_string(),
        )
    } else if let Some(cutoff_score) = policy
        .cutoff_score
        .filter(|cutoff| blocker.score >= *cutoff)
    {
        (
            AdmissionRejectionReason::FormatCutoffReached {
                incumbent_score: blocker.score,
                cutoff_score,
            },
            format!(
                "every episode in this pack has reached the profile's score cutoff ({} >= {cutoff_score})",
                blocker.score
            ),
        )
    } else {
        (
            AdmissionRejectionReason::NotAnUpgrade {
                incumbent_score: blocker.score,
                candidate_score,
                required_delta: policy.required_delta(),
            },
            format!(
                "every episode in this pack is already held by an equal or better file (best score {} >= {candidate_score})",
                blocker.score
            ),
        )
    };

    AdmissionVerdict::Reject(AdmissionRejection {
        reason,
        message,
        incumbent_file_id: blocker.file_id.clone(),
        incumbent_file_path: blocker.file_path.clone(),
    })
}

/// Decide whether a candidate may take the scope.
///
/// `candidate.score` is the canonical **release score** — announced evidence
/// only — on both sides. An incumbent's `score` is its landed total. That
/// asymmetry is intended: a candidate that merely *claims* to match a file which
/// measured well must clear what that file actually turned out to be.
pub(crate) fn evaluate_admission(
    subject: &AdmissionSubject,
    candidate: CandidateFacts,
    policy: &AdmissionPolicy,
) -> AdmissionVerdict {
    // The same release is never fetched twice for one title, whichever of its
    // quality profiles asks, and an operator's choice does not change that.
    if policy.applies_to_queue
        && let Some(rejection) = held_for_other_profile_rejection(subject, candidate)
    {
        return AdmissionVerdict::Reject(rejection);
    }

    // Before anything about the library: a scope with a better release already
    // downloading has nothing to gain from this one, whatever is on disk.
    if !subject.per_member
        && let Some(rejection) = queued_rejection(subject, candidate, policy)
    {
        return AdmissionVerdict::Reject(rejection);
    }

    let candidate_score = candidate.score;
    let target_span: HashSet<&str> = match &subject.scope {
        AdmissionScope::Episodes(ids) => ids.iter().map(String::as_str).collect(),
        AdmissionScope::Title | AdmissionScope::SeriesMovieLink(_) => HashSet::new(),
    };
    let span_scoped = matches!(subject.scope, AdmissionScope::Episodes(_));

    if subject.per_member {
        let verdict = evaluate_any_member(subject, candidate, policy);
        // A pack the members would admit still cannot be submitted while any
        // download it overlaps is in the client's working queue: submission
        // refuses every overlap, whichever members the pack would fill. A
        // refusal the members already reached keeps its own reason. The queued
        // list holds only submissions whose scope intersects this one, so
        // `blocks_submission` is the submission conflict test itself.
        if verdict.rejection().is_none()
            && policy.applies_to_queue
            && !policy.manual_override
            && let Some(queued) = subject
                .queued
                .iter()
                .find(|queued| queued.blocks_submission)
        {
            return AdmissionVerdict::Reject(queued_item_blocks_upgrade(queued));
        }
        return verdict;
    }

    for incumbent in &subject.incumbents {
        // Structural guard first, and it binds even a manual replacement:
        // dropping coverage is data loss, not a preference.
        if span_scoped {
            let covered: HashSet<&str> = incumbent.covers.iter().map(String::as_str).collect();
            if !covered.is_subset(&target_span) {
                return AdmissionVerdict::Reject(AdmissionRejection {
                    reason: AdmissionRejectionReason::BroaderIncumbentSpan,
                    message: format!(
                        "existing file {} spans a broader episode set and cannot be replaced by this import",
                        incumbent.file_path
                    ),
                    incumbent_file_id: incumbent.file_id.clone(),
                    incumbent_file_path: incumbent.file_path.clone(),
                });
            }
        }

        // An operator asked for this by hand. No score is consulted.
        if policy.manual_override {
            continue;
        }

        // The profile's gates, in its order; the first that tells the two
        // apart decides. Only when every gate ties does the score get a say.
        //
        // A gate win admits over this incumbent outright — the churn
        // thresholds exist to stop trimmings, not genuine upgrades — but only
        // when the profile allows upgrades. The revision gate is the
        // exception: a PROPER or a REPACK of the quality already on disk is a
        // re-release of the *same* thing, so it wins regardless of
        // `allow_upgrades`, which is Sonarr's order (`UpgradableSpecification`
        // returns on the revision before it consults `UpgradeAllowed`). "Do
        // not upgrade" means "do not chase better quality"; it does not mean
        // "keep the broken copy". A re-encode fixing a sync fault can easily
        // score a few points worse than the broken original, and a churn
        // threshold would refuse exactly the fix the release exists to
        // deliver.
        //
        // Tiers are coarser than Sonarr's exact `Quality`, so "same tier" for a
        // revision is "same resolution": a WEB-DL PROPER counts as a revision of
        // a Bluray release of the same resolution from the same group.
        match ladder_against_incumbent(candidate, incumbent) {
            LadderOutcome::Won(gate) => {
                let revision = gate.step().admits_despite_upgrade_guard();
                if !revision && !policy.allow_upgrades {
                    return AdmissionVerdict::Reject(upgrades_disabled(incumbent));
                }
                // The archival cap binds a gate win the same way the upgrade
                // guard does. A revision of the tier already held escapes it:
                // a PROPER repairs that file rather than chasing better
                // quality, even when the held tier is itself above the
                // archival quality. A revision in another tier does not.
                if !(revision && repairs_held_tier(candidate, incumbent))
                    && let Some((candidate_tier_index, archival_tier_index)) =
                        policy.above_archival_quality(candidate)
                {
                    return AdmissionVerdict::Reject(above_archival_quality(
                        incumbent,
                        candidate_tier_index,
                        archival_tier_index,
                    ));
                }
                continue;
            }
            LadderOutcome::Lost(gate) => {
                return AdmissionVerdict::Reject(lost_at_gate(gate, incumbent, candidate, policy));
            }
            LadderOutcome::ReachedScore => {}
        }

        if !policy.allow_upgrades {
            return AdmissionVerdict::Reject(upgrades_disabled(incumbent));
        }

        if let Some((candidate_tier_index, archival_tier_index)) =
            policy.above_archival_quality(candidate)
        {
            return AdmissionVerdict::Reject(above_archival_quality(
                incumbent,
                candidate_tier_index,
                archival_tier_index,
            ));
        }

        // An incumbent already past the profile's format cutoff is only worth
        // displacing by a gate, not by trimmings — and a gate win admitted
        // above, without reaching this line. Reported on its own because a
        // `NotAnUpgrade` naming a `required_delta` the candidate could never
        // have cleared reads as a tunable threshold, and it is not one.
        if let Some(rejection) = format_cutoff_reached(incumbent, policy) {
            return AdmissionVerdict::Reject(rejection);
        }

        let delta = candidate_score.saturating_sub(incumbent.score);
        if delta < policy.required_delta() {
            return AdmissionVerdict::Reject(not_an_upgrade(incumbent, candidate, policy));
        }
    }

    AdmissionVerdict::Admit {
        ranked_superseded: subject
            .incumbents
            .iter()
            .map(|incumbent| incumbent.file_id.clone())
            .collect(),
        previous_best_score: subject.best_score().unwrap_or(0),
    }
}
