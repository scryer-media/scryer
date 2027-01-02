//! Resolving the inputs canonical scoring needs.
//!
//! [`crate::canonical_scoring::score_release`] is pure and synchronous so its
//! invariants can be property-tested. Everything it needs that lives in the
//! database — the quality profile,
//! required-language set, the library name, the active rule engine — is
//! gathered here once and then handed to it by reference.
//!
//! Resolving once per title also means the grab path and the import path score
//! against *identical* context, which is the other half of making their verdicts
//! agree.

use crate::canonical_scoring::ScoringContext;
use crate::quality_profile::CoverageSizeBasis;
use crate::{AppUseCase, QualityProfile};
use scryer_domain::Title;

/// Catalog rows used to resolve and score a release's coverage.
pub(crate) struct ReleaseCoverageCatalog<'a> {
    pub episodes: &'a [scryer_domain::Episode],
    pub collections: &'a [scryer_domain::Collection],
}

/// Owned scoring inputs for one title. Borrow a [`ScoringContext`] from it with
/// [`ResolvedScoringContext::view`].
pub(crate) struct ResolvedScoringContext {
    profile: QualityProfile,
    required_audio_languages: Vec<String>,
    language_preferences: crate::AudioLanguagePreferences,
    category: String,
    title_id: String,
    library_name: Option<String>,
    original_language: Option<String>,
    original_country: Option<String>,
    title_tags: Vec<String>,
    rules: scryer_rules::UserRulesEngine,
    default_runtime_minutes: Option<i32>,
    /// One rule evaluator over `rules`, created on first use and reused by
    /// every score taken through this context. Building an evaluator clones
    /// the compiled engine, so a lane that scores many files or releases
    /// against one context pays for it once, as the search lane does.
    rule_batch: std::sync::Mutex<Option<crate::canonical_scoring::RuleEvaluationBatch>>,
    /// The quality profile key this context judges for. Only files and
    /// releases under this key are compared with a candidate; main by default.
    profile_slot: scryer_domain::ProfileSlot,
}

impl ResolvedScoringContext {
    /// Judge for one of the title's added quality profiles: only its own
    /// files and releases are incumbents.
    pub(crate) fn for_profile_slot(mut self, profile_slot: scryer_domain::ProfileSlot) -> Self {
        self.profile_slot = profile_slot;
        self
    }

    /// The quality profile key this context judges for.
    pub(crate) fn profile_slot(&self) -> &scryer_domain::ProfileSlot {
        &self.profile_slot
    }

    /// Run `score` with this context's rule batch.
    ///
    /// Scoring is synchronous, so the lock is held only for one score. A
    /// context shared by tasks that score at the same moment, or one whose
    /// batch was poisoned by a panic mid-score, scores on a fresh batch
    /// instead: the single-shot path, never a half-used evaluator.
    pub(crate) fn with_rule_batch<R>(
        &self,
        score: impl FnOnce(&mut crate::canonical_scoring::RuleEvaluationBatch) -> R,
    ) -> R {
        let fresh = || crate::canonical_scoring::RuleEvaluationBatch::from_rules(Some(&self.rules));
        let Ok(mut slot) = self.rule_batch.try_lock() else {
            return score(&mut fresh());
        };
        let batch = slot.get_or_insert_with(fresh);
        debug_assert!(batch.carries_no_diagnostics());
        score(batch)
    }

    pub(crate) fn evaluation_reads_clock(&self) -> bool {
        self.rules.reads_clock()
    }

    pub(crate) fn evaluation_fingerprint(
        &self,
        file: &crate::TitleMediaFile,
        basis: CoverageSizeBasis,
        episode_ids: &[String],
    ) -> String {
        use crate::quality::landed_bar_memo::hash_debug;
        let mut hasher = blake3::Hasher::new();
        self.hash_memo_inputs(&mut hasher);
        // RuleHandle includes the compiled source digest and execution metadata.
        hash_debug(&mut hasher, &self.rules.rules());
        hash_debug(&mut hasher, &self.rules.limits());
        hash_debug(&mut hasher, file);
        hash_debug(&mut hasher, &basis);
        hash_debug(&mut hasher, &episode_ids);
        hasher.finalize().to_hex().to_string()
    }

    /// Borrow scoring inputs.
    ///
    /// `size_basis` overrides the title's own runtime for scopes that know
    /// better (an episode's length rather than the series average, a pack's
    /// total and per-member runtimes); pass
    /// [`CoverageSizeBasis::default`] to keep the title default as a
    /// single-member basis. Size scoring is runtime-derived, so getting this
    /// wrong moves the size bucket.
    pub(crate) fn view(
        &self,
        size_basis: CoverageSizeBasis,
        is_filler: bool,
    ) -> ScoringContext<'_> {
        ScoringContext {
            profile: &self.profile,
            required_audio_languages: &self.required_audio_languages,
            language_preferences: &self.language_preferences,
            category: &self.category,
            size_basis: size_basis.or_runtime(self.default_runtime_minutes),
            rules: (!self.rules.is_empty()).then_some(&self.rules),
            title_id: Some(&self.title_id),
            library_name: self.library_name.as_deref(),
            original_language: self.original_language.as_deref(),
            original_country: self.original_country.as_deref(),
            title_tags: &self.title_tags,
            is_filler,
            profile_main: self.profile_slot.is_main(),
        }
    }

    pub(crate) fn profile(&self) -> &QualityProfile {
        &self.profile
    }

    /// The title's own runtime, used as the per-episode fallback when the
    /// catalog has no duration for an episode.
    pub(crate) fn default_runtime_minutes(&self) -> Option<i32> {
        self.default_runtime_minutes
    }

    /// Hashes every scoring input this context carries, except the rules
    /// engine, into a landed-bar memo key.
    ///
    /// The destructure is exhaustive on purpose: a field added to this struct
    /// does not compile here until someone decides whether it belongs in the
    /// key. Leaving a scoring input out would let the memo return a bar derived
    /// under a different input. The engine is fenced by the memo's generation
    /// instead (see [`crate::quality::landed_bar_memo`]).
    pub(crate) fn hash_memo_inputs(&self, hasher: &mut blake3::Hasher) {
        use crate::quality::landed_bar_memo::{SCORER_VERSION, hash_debug, hash_json};

        let Self {
            profile,
            required_audio_languages,
            language_preferences,
            category,
            title_id,
            library_name,
            original_language,
            original_country,
            title_tags,
            rules: _,
            default_runtime_minutes,
            // Derived from `rules`; it carries no scoring input of its own.
            rule_batch: _,
            profile_slot,
        } = self;
        hasher.update(&SCORER_VERSION.to_le_bytes());
        // Main hashes as it always has; an added key keeps its own bars.
        if !profile_slot.is_main() {
            hasher.update(profile_slot.as_str().as_bytes());
        }
        // The whole profile, ranking fields included, with the persona this
        // context resolved already substituted into it.
        hash_json(
            hasher,
            &serde_json::to_value(profile).unwrap_or(serde_json::Value::Null),
        );
        hash_debug(hasher, required_audio_languages);
        hash_debug(hasher, language_preferences);
        hash_debug(hasher, category);
        hash_debug(hasher, title_id);
        hash_debug(hasher, library_name);
        hash_debug(hasher, original_language);
        hash_debug(hasher, original_country);
        hash_debug(hasher, title_tags);
        hash_debug(hasher, default_runtime_minutes);
    }
}

/// Everything a lane needs about a release it only knows by name.
///
/// The three lanes that judge a release from a stored title rather than from a
/// live search result — a parked pending release (D13/D20), a pending group
/// being ordered (BL3), and an in-flight submission read as a pseudo-incumbent
/// (D18) — all need the same derivation, and it is the derivation that has to
/// agree with the search lane or the whole design is undone.
pub(crate) struct ParkedReleaseFacts {
    pub scoring_log: Vec<crate::quality_profile::ScoringEntry>,
    pub coverage: crate::acquisition_coverage::ReleaseCoverage,
    pub release_group: Option<String>,
    /// The D4 runtime basis for what the release covers: total runtime, one
    /// member's, and how many members.
    pub size_basis: CoverageSizeBasis,
    /// The complete numeric score ([`crate::canonical_scoring::ScoredRelease::total`]),
    /// including penalties. Mandatory requirements contribute zero points.
    /// Lanes that require eligibility read `allowed` before comparing scores.
    pub score: i32,
    pub tier_index: Option<usize>,
    pub revision: i32,
    /// Search-only size preference, rederived alongside the numeric score.
    pub size_fit_penalty: i32,
    /// Whether the *current* profile still allows it. A profile edit while a
    /// release waited can veto it (D20).
    pub allowed: bool,
    pub block_codes: Vec<String>,
    /// Standing against the title's audio language preferences, announced.
    pub language: crate::AudioLanguageRank,
}

/// Score a release Scryer knows only as a title and a size.
///
/// Pure and synchronous: the caller supplies the catalog rows and the resolved
/// scoring context, so a lane that already has them (the pending processor, the
/// RSS batch) pays for one parse and one term pipeline per release and nothing
/// else. Passing an empty catalog is legitimate for a caller that only needs the
/// tier, the revision and the score — the parse degrades to numbering-only,
/// which none of those depend on.
///
/// `listing` is the release's frozen listing snapshot with its age anchor: a
/// parked row is aged at the lane's `now`, a queued submission or a ledger
/// claim at its grab.
/// `None` scores with every listing fact unknown.
pub(crate) fn score_parked_release_title(
    title: &Title,
    release_title: &str,
    size_bytes: Option<i64>,
    listing: Option<crate::canonical_scoring::ListingFacts>,
    catalog_episodes: &[scryer_domain::Episode],
    catalog_collections: &[scryer_domain::Collection],
    context: &ResolvedScoringContext,
) -> ParkedReleaseFacts {
    let parse_context = crate::release_parser::build_release_parse_context_for_title(
        title,
        catalog_episodes,
        Some(title.facet.as_str()),
    );
    let raw_parsed =
        crate::release_parser::parse_release_metadata_for_target(release_title, &parse_context);
    let coverage = crate::acquisition_coverage::resolve_release_coverage(
        &raw_parsed,
        catalog_episodes,
        catalog_collections,
        None,
    );
    let parsed = raw_parsed.clone();
    let size_basis = crate::acquisition_coverage::coverage_size_basis(
        &coverage,
        &parsed,
        catalog_episodes,
        context.default_runtime_minutes(),
    );
    let tier_index = crate::quality_profile::quality_tier_index(
        &context.profile().criteria,
        parsed.quality.as_deref(),
    );
    let release_group = parsed.release_group.clone();
    let evidence = crate::canonical_scoring::ReleaseEvidence::announced(parsed, size_bytes)
        .with_listing(listing);
    let view = context.view(size_basis, false).without_rules();
    let scored = context.with_rule_batch(|rules| {
        crate::canonical_scoring::score_release_in_batch(&evidence, &view, rules)
    });

    ParkedReleaseFacts {
        scoring_log: scored.announced_decision.scoring_log.clone(),
        coverage,
        release_group,
        size_basis,
        // Like the incumbent bar, retain every numeric contribution and carry
        // eligibility separately from the score.
        score: scored.total,
        tier_index,
        revision: scored.revision,
        size_fit_penalty: scored.announced_decision.size_fit_penalty,
        allowed: scored.announced_decision.allowed,
        block_codes: scored.announced_decision.block_codes.clone(),
        language: scored.language,
    }
}

/// Admission facts for a file Scryer knows only by its parsed name and size,
/// scored the way [`score_parked_release_title`] scores an announced release.
///
/// Pure and synchronous: no clock, no store and no file system. The caller
/// supplies the parse, the size basis of the episodes the file would take, and
/// the resolved context.
pub(crate) fn score_announced_candidate<'a>(
    parsed: &'a crate::ParsedReleaseMetadata,
    size_bytes: i64,
    size_basis: CoverageSizeBasis,
    context: &'a ResolvedScoringContext,
) -> crate::admission::CandidateFacts<'a> {
    let tier_index = crate::quality_profile::quality_tier_index(
        &context.profile().criteria,
        parsed.quality.as_deref(),
    );
    let evidence =
        crate::canonical_scoring::ReleaseEvidence::announced(parsed.clone(), Some(size_bytes));
    let view = context.view(size_basis, false).without_rules();
    let scored = context.with_rule_batch(|rules| {
        crate::canonical_scoring::score_release_in_batch(&evidence, &view, rules)
    });
    crate::admission::CandidateFacts::new(tier_index, scored.revision, scored.total)
        .with_language(scored.language)
        .with_profile_policy(parsed.release_group.as_deref(), &context.profile().criteria)
}

/// Who is asking for a subject, and therefore what a multi-episode scope means.
///
/// Exactly one scope shape reads differently on the two sides, and it is the
/// one that caused the defect: [`crate::SubmissionScope::EpisodeSet`].
///
/// - At **grab** an `EpisodeSet` is a *candidate's coverage* — a batch release
///   that will arrive as one file per episode, each gated again on its own at
///   import. So it is judged per member: worth fetching when any monitored
///   member it covers is missing or improvable, refused when a member it covers
///   has not aired. That is D8's "one pack gate", and it applies to both pack
///   shapes (a full season is a `Collection`, a batch is an `EpisodeSet`) — a
///   batch that fills four missing episodes must not be refused because the
///   fifth already holds a better file.
/// - At **import** an `EpisodeSet` is *one landed file* spanning several
///   episodes. It has to beat everything it displaces, or the episodes it does
///   not improve are silently downgraded. Per-member semantics there would be
///   data loss.
///
/// **The bounded I4 exception.** Grab is normally at least as strict as import,
/// and here it is not: a double-episode release admitted per member can be
/// refused as a span at import. That is deliberate and it terminates — the
/// import records a `Skip` (D17: no blocklist, no reopen, the download stays
/// ImportBlocked for the operator) and D18's queue-aware admission stops the
/// scope re-grabbing the same release while it sits there. The alternative,
/// span semantics at grab, is the defect this exception exists to remove.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SubjectIntent {
    Grab,
    Import,
}

/// The monitored members of a pack scope, and how many of them cannot exist yet.
///
/// **Monitored only.** An unmonitored episode is not wanted: counting it as a
/// missing member made every partially-monitored season admit any pack, and
/// counting it as an occupied one would let an episode nobody asked for veto a
/// pack that fills the ones they did. It is simply not part of the scope.
///
/// One clock reading for the whole scope, so two members cannot be judged
/// against different "now"s. An id the catalog does not know is kept as a
/// monitored, aired member — dropping it would silently shrink the scope.
fn monitored_pack_members(
    episode_ids: &[String],
    catalog: &[scryer_domain::Episode],
) -> (Vec<String>, usize) {
    let now = chrono::Utc::now();
    let mut members = Vec::with_capacity(episode_ids.len());
    let mut unaired = 0usize;
    for episode_id in episode_ids {
        let Some(episode) = catalog.iter().find(|episode| &episode.id == episode_id) else {
            members.push(episode_id.clone());
            continue;
        };
        if !episode.monitored {
            continue;
        }
        if crate::acquisition_policy::episode_is_unaired(episode.air_date.as_deref(), &now) {
            unaired += 1;
        }
        members.push(episode.id.clone());
    }
    (members, unaired)
}

/// The episodes a file is the **primary** occupant of.
///
/// Not its whole `episode_ids` span. A file can be primary for E02 and merely
/// additional for E03 — a second copy of E03 that some other file already holds
/// — and counting E03 as covered makes a season whose E03 has no primary file
/// read as full, so the pack that would fill it is refused. `covers` feeds
/// exactly two questions, "which members are still empty" and "would replacing
/// this file drop coverage", and the honest answer to both is the primary span.
fn primary_span(file: &crate::EpisodeScopedMediaFile) -> Vec<String> {
    file.primary_episode_ids.clone()
}

impl AppUseCase {
    /// Gather everything canonical scoring needs for one title.
    ///
    /// The caller supplies the profile because profile resolution is strict and
    /// its failure modes (a dangling reference needs operator action; a
    /// transient store error should be retried) belong to the caller's flow
    /// rather than to scoring.
    pub(crate) async fn resolve_canonical_scoring_context(
        &self,
        title: &Title,
        profile: &QualityProfile,
    ) -> ResolvedScoringContext {
        self.resolve_canonical_scoring_context_impl(title, profile, true, None)
            .await
    }

    /// [`Self::resolve_canonical_scoring_context`] for a pass over many titles:
    /// `library_names` carries each library's name between calls, so the
    /// library row is read once per library instead of once per title. Hold
    /// the map for one pass only. A failed read is not recorded, so the next
    /// title of that library reads again.
    pub(crate) async fn resolve_canonical_scoring_context_with_library_names(
        &self,
        title: &Title,
        profile: &QualityProfile,
        library_names: &mut std::collections::HashMap<String, Option<String>>,
    ) -> ResolvedScoringContext {
        self.resolve_canonical_scoring_context_impl(title, profile, true, Some(library_names))
            .await
    }

    /// Preview compilation supplies its own temporary engine, so it does not
    /// need to clone the active engine only to replace it before evaluation.
    pub(crate) async fn resolve_canonical_scoring_context_without_rules(
        &self,
        title: &Title,
        profile: &QualityProfile,
    ) -> ResolvedScoringContext {
        self.resolve_canonical_scoring_context_impl(title, profile, false, None)
            .await
    }

    /// The library name rules see, or `None` with a warning when it cannot be
    /// read. `Err` marks the failed read so a caller's memo can skip it.
    async fn scoring_library_name(&self, library_id: &str) -> Result<Option<String>, ()> {
        match self.services.catalog.libraries.get_by_id(library_id).await {
            Ok(Some(library)) => Ok(Some(library.name)),
            Ok(None) => Ok(None),
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    library_id = %library_id,
                    "canonical scoring: library name unresolved; rules see no library"
                );
                Err(())
            }
        }
    }

    async fn resolve_canonical_scoring_context_impl(
        &self,
        title: &Title,
        profile: &QualityProfile,
        include_rules: bool,
        library_names: Option<&mut std::collections::HashMap<String, Option<String>>>,
    ) -> ResolvedScoringContext {
        let category = crate::post_download_gate::facet_to_category_hint(&title.facet).to_string();

        let required_audio_languages = self
            .resolve_required_audio_languages_for_title(title)
            .await
            .unwrap_or_default();
        let language_preferences = self
            .resolve_audio_language_preferences_for_title(title)
            .await
            .unwrap_or_else(|error| {
                tracing::warn!(
                    error = %error,
                    title_id = %title.id,
                    "canonical scoring: audio language preferences unresolved; ranking without them"
                );
                crate::AudioLanguagePreferences::default()
            });
        let persona = self
            .resolve_scoring_persona(Some(title.library_id.as_str()), Some(category.as_str()))
            .await
            .unwrap_or_default();
        let mut profile = profile.clone();
        profile.criteria.scoring_persona = persona;
        profile.criteria.facet_persona_overrides.clear();

        let library_name = match library_names {
            Some(names) => match names.get(&title.library_id) {
                Some(name) => name.clone(),
                None => match self.scoring_library_name(&title.library_id).await {
                    Ok(name) => names
                        .entry(title.library_id.clone())
                        .or_insert(name)
                        .clone(),
                    Err(()) => None,
                },
            },
            None => self
                .scoring_library_name(&title.library_id)
                .await
                .unwrap_or(None),
        };

        let rules = if include_rules {
            use crate::rules::metrics::{Purpose, StageTimer};
            let mut wait = StageTimer::new("snapshot_wait", Purpose::Live);
            let guard = self.services.customization.user_rules.read();
            if guard.is_err() {
                wait.outcome("error");
            }
            drop(wait);
            let _clone = StageTimer::new("snapshot_clone", Purpose::Live);
            guard
                .map(|guard| guard.clone())
                .unwrap_or_else(|_| scryer_rules::UserRulesEngine::empty())
        } else {
            scryer_rules::UserRulesEngine::empty()
        };

        ResolvedScoringContext {
            profile,
            required_audio_languages,
            language_preferences,
            category,
            title_id: title.id.clone(),
            library_name,
            original_language: title.language.clone(),
            original_country: title.country.clone(),
            title_tags: title.tags.clone(),
            rules,
            default_runtime_minutes: title.runtime_minutes,
            rule_batch: std::sync::Mutex::new(None),
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// The primary files occupying a submission scope, each carrying a canonical
    /// bar, ready for [`crate::admission::evaluate_admission`].
    ///
    /// Episode scopes resolve through the file-episode link table — the same
    /// lookup the import gate uses. The grab path used to read a scalar
    /// `episode_id` off a title-wide listing instead, which is part of how the
    /// two gates ended up disagreeing about what was even in the way.
    pub(crate) async fn admission_subject_for_scope(
        &self,
        title: &Title,
        scope: &crate::SubmissionScope,
        context: &ResolvedScoringContext,
        runtime_minutes: Option<i32>,
        intent: SubjectIntent,
    ) -> crate::admission::AdmissionSubject {
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        self.admission_subject_for_scope_with_reads(
            title,
            scope,
            context,
            runtime_minutes,
            intent,
            &reads,
        )
        .await
    }

    /// [`Self::admission_subject_for_scope`] reading the title's catalog and
    /// media files through the caller's per-operation memo, so a walk that
    /// asks for many scopes of one title reads each of them once.
    pub(crate) async fn admission_subject_for_scope_with_reads(
        &self,
        title: &Title,
        scope: &crate::SubmissionScope,
        context: &ResolvedScoringContext,
        runtime_minutes: Option<i32>,
        intent: SubjectIntent,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> crate::admission::AdmissionSubject {
        use crate::SubmissionScope;
        use crate::admission::{AdmissionScope, AdmissionSubject, Incumbent};

        let fresh;
        let reads = if reads.covers(&title.id) {
            reads
        } else {
            fresh = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
            &fresh
        };

        // **One runtime basis per scope** (D4). Size scoring is runtime-derived,
        // so an incumbent's bar has to be computed against the length of what
        // *that file* holds — a double-length premiere, a 7-minute special, a
        // two-episode file — not the series average. Fetched once for the whole
        // subject; title and link scopes have no episodes and keep the caller's
        // runtime (the movie's).
        let episodes: std::sync::Arc<Vec<scryer_domain::Episode>> = match scope {
            SubmissionScope::Episode { .. }
            | SubmissionScope::EpisodeSet { .. }
            | SubmissionScope::Collection { .. } => reads.episodes(self).await.unwrap_or_default(),
            SubmissionScope::Title
            | SubmissionScope::SeriesMovie { .. }
            | SubmissionScope::Orphan => std::sync::Arc::default(),
        };

        let to_incumbent = |file: &crate::TitleMediaFile, covers: Vec<String>| {
            // The per-episode default is the **title's** runtime, never the
            // candidate's. `runtime_minutes` is the span the candidate covers —
            // a two-episode release passes ~90 minutes — and using it as the
            // fallback for an incumbent whose episodes carry no duration would
            // score a single-episode file as if it were twice as long, moving
            // its size term and therefore its bar. The candidate's span is only
            // a last resort, for a scope with no episodes at all (title and
            // link scopes, where it *is* the movie's runtime).
            let incumbent_basis = crate::acquisition_coverage::episode_span_size_basis(
                &episodes,
                &covers,
                context.default_runtime_minutes(),
            )
            .or_runtime(runtime_minutes);
            let scoring_episodes = covers
                .iter()
                .filter(|id| match scope {
                    SubmissionScope::Episode { episode_id } => *id == episode_id,
                    SubmissionScope::EpisodeSet { episode_ids } => episode_ids.contains(id),
                    _ => true,
                })
                .cloned()
                .collect::<Vec<_>>();
            let bar =
                self.incumbent_bar_for_episodes(file, context, incumbent_basis, &scoring_episodes);
            (
                Incumbent {
                    tier_index: bar.tier_index,
                    revision: bar.revision,
                    file_id: file.id.clone(),
                    file_path: file.file_path.clone(),
                    release_group: crate::canonical_scoring::announced_parse_from_media_file(file)
                        .release_group,
                    score: bar.score,
                    language: bar.language,
                    covers,
                    created_at: file.created_at.clone(),
                },
                file.role.is_primary(),
            )
        };

        // A file awaiting review is still the file the scope holds, so a grab
        // must beat it like any other. Import keeps it out: an import admitted
        // over an incumbent replaces that file, and a file awaiting review is
        // not replaced by an import.
        // A file under another quality profile is never this one's incumbent.
        let counts_as_incumbent = |file: &crate::TitleMediaFile| {
            file.profile_slot == context.profile_slot
                && (intent == SubjectIntent::Grab
                    || file.scan_status != crate::MediaFileScanStatus::ReviewRequired)
        };

        match scope {
            SubmissionScope::Episode { .. } | SubmissionScope::EpisodeSet { .. } => {
                let episode_ids = match scope {
                    SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
                    SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
                    _ => unreachable!("outer match restricts this arm to episode scopes"),
                };
                // A batch being *grabbed* is a pack: one file per episode, each
                // gated again at import. See [`SubjectIntent`] for why the same
                // scope shape is span-scoped at import.
                let is_pack_grab = intent == SubjectIntent::Grab
                    && matches!(scope, SubmissionScope::EpisodeSet { .. });
                let (episode_ids, unaired_members) = if is_pack_grab {
                    monitored_pack_members(&episode_ids, &episodes)
                } else {
                    (episode_ids, 0)
                };
                let incumbents = reads
                    .live_media_files_for_episode_ids(self, &episode_ids)
                    .await
                    .unwrap_or_default();

                let subject = AdmissionSubject::new(
                    AdmissionScope::Episodes(episode_ids),
                    incumbents
                        .iter()
                        .filter(|incumbent| counts_as_incumbent(&incumbent.media_file))
                        .map(|incumbent| {
                            to_incumbent(&incumbent.media_file, primary_span(incumbent))
                        }),
                );
                if is_pack_grab {
                    subject.per_member().with_unaired_members(unaired_members)
                } else {
                    subject
                }
            }
            SubmissionScope::SeriesMovie {
                series_movie_link_id,
            } => {
                let files = reads.media_files(self).await.unwrap_or_default();
                AdmissionSubject::new(
                    AdmissionScope::SeriesMovieLink(series_movie_link_id.clone()),
                    files
                        .iter()
                        .filter(|file| {
                            file.series_movie_link_ids
                                .iter()
                                .any(|link_id| link_id == series_movie_link_id)
                        })
                        .filter(|file| counts_as_incumbent(file))
                        .map(|file| to_incumbent(file, Vec::new())),
                )
            }
            SubmissionScope::Title => {
                let files = reads.media_files(self).await.unwrap_or_default();
                AdmissionSubject::new(
                    AdmissionScope::Title,
                    files
                        .iter()
                        // A title-scoped file is one bound to neither an episode
                        // nor a series-movie link.
                        .filter(|file| {
                            file.episode_id.is_none() && file.series_movie_link_ids.is_empty()
                        })
                        .filter(|file| counts_as_incumbent(file))
                        .map(|file| to_incumbent(file, Vec::new())),
                )
            }
            // A season pack is its member episodes. Returning an empty subject
            // here made every pack look like a first grab, so a season whose
            // episodes were all occupied by equal-or-better files was still
            // queued — then refused member by member at import, at pack
            // bandwidth. Sonarr resolves the pack to its episodes and checks the
            // file on disk for each; so do we.
            //
            // Members and the unaired count come from `monitored_pack_members`,
            // shared with the batch shape so the two pack gates cannot drift.
            SubmissionScope::Collection { collection_id } => {
                let members = reads
                    .episodes_for_collection(self, collection_id)
                    .await
                    .unwrap_or_default();
                let all_member_ids: Vec<String> =
                    members.iter().map(|episode| episode.id.clone()).collect();
                let (episode_ids, unaired_members) =
                    monitored_pack_members(&all_member_ids, &members);

                if episode_ids.is_empty() {
                    // Nothing resolved, or nothing monitored. A plain empty
                    // subject would be neither per-member nor occupied, which
                    // `evaluate_admission` reads as "unoccupied, admit" — so a
                    // season nobody monitors would accept any pack. There is
                    // nothing here to fill, so it is a refusal. The pack-lane
                    // entry points normally return before this (they anchor on a
                    // monitored member), but a stale wanted row surviving an
                    // unmonitor reaches it.
                    return AdmissionSubject::new(AdmissionScope::Episodes(Vec::new()), [])
                        .per_member();
                }

                let incumbents = reads
                    .live_media_files_for_episode_ids(self, &episode_ids)
                    .await
                    .unwrap_or_default();

                AdmissionSubject::new(
                    AdmissionScope::Episodes(episode_ids),
                    incumbents
                        .iter()
                        .filter(|incumbent| counts_as_incumbent(&incumbent.media_file))
                        .map(|incumbent| {
                            to_incumbent(&incumbent.media_file, primary_span(incumbent))
                        }),
                )
                .per_member()
                .with_unaired_members(unaired_members)
            }
            // An orphan grab has no scope to occupy.
            SubmissionScope::Orphan => AdmissionSubject::new(AdmissionScope::Title, []),
        }
    }

    #[cfg(test)]
    pub(crate) async fn scope_membership_for(
        &self,
        title: &Title,
        scope: &crate::SubmissionScope,
    ) -> crate::acquisition::acquisition::OwnedScopeMembership {
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        self.scope_membership_for_with_reads(title, scope, &reads)
            .await
    }

    /// Resolve a submission scope to the members scope-intersection needs.
    ///
    /// One catalog read at most, and only for scopes that have episodes. The
    /// collection ids matter because a season pack downloading for the season an
    /// episode belongs to is in flight *for that episode*, and the reverse: a
    /// single episode downloading blocks nothing else in its season. The read
    /// goes through the caller's per-operation memo.
    pub(crate) async fn scope_membership_for_with_reads(
        &self,
        title: &Title,
        scope: &crate::SubmissionScope,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> crate::acquisition::acquisition::OwnedScopeMembership {
        use crate::SubmissionScope;
        use crate::acquisition::acquisition::OwnedScopeMembership;

        let fresh;
        let reads = if reads.covers(&title.id) {
            reads
        } else {
            fresh = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
            &fresh
        };

        let episode_ids: Vec<String> = match scope {
            SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
            SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
            SubmissionScope::Collection { .. }
            | SubmissionScope::Title
            | SubmissionScope::SeriesMovie { .. }
            | SubmissionScope::Orphan => Vec::new(),
        };

        match scope {
            SubmissionScope::Title | SubmissionScope::Orphan => OwnedScopeMembership::default(),
            SubmissionScope::SeriesMovie {
                series_movie_link_id,
            } => OwnedScopeMembership {
                series_movie_link_id: Some(series_movie_link_id.clone()),
                ..OwnedScopeMembership::default()
            },
            SubmissionScope::Collection { collection_id } => {
                let episode_ids = reads
                    .episodes_for_collection(self, collection_id)
                    .await
                    .unwrap_or_default()
                    .iter()
                    .map(|episode| episode.id.clone())
                    .collect();
                OwnedScopeMembership {
                    episode_ids,
                    collection_ids: vec![collection_id.clone()],
                    series_movie_link_id: None,
                }
            }
            SubmissionScope::Episode { .. } | SubmissionScope::EpisodeSet { .. } => {
                let catalog = reads.episodes(self).await.unwrap_or_default();
                let mut collection_ids: Vec<String> = catalog
                    .iter()
                    .filter(|episode| episode_ids.contains(&episode.id))
                    .filter_map(|episode| episode.collection_id.clone())
                    .collect();
                collection_ids.sort();
                collection_ids.dedup();
                OwnedScopeMembership {
                    episode_ids,
                    collection_ids,
                    series_movie_link_id: None,
                }
            }
        }
    }

    /// The scope's in-flight submissions, as pseudo-incumbents (D18).
    ///
    /// Sonarr's `QueueSpecification`. Liveness is deliberate, not incidental:
    ///
    /// - `Downloading | ImportPending | Importing`, or active in the client
    ///   snapshot: in flight, so it counts.
    /// - `ImportBlocked` **counts too**. A held import is a real claim on the
    ///   scope — the bytes exist — so an equal or worse release must not be
    ///   fetched beside it. A *better* one still may, which is the difference
    ///   from the old hard skip: a stuck import used to make its scope
    ///   permanently unsearchable.
    /// - `FailedPending` is excluded, exactly as Sonarr excludes it, so a
    ///   replacement can be grabbed while the failure handler runs. The lane
    ///   keeps its own hard skip for that state until the handler has run.
    /// - `Imported | ImportedSeeding | Failed | Ignored` are over.
    ///
    /// Every fact is re-derived from `source_title` and the size the submission
    /// recorded; see [`crate::admission::QueuedRelease`]. Pass the title's
    /// catalog rows where the lane already has them, so the queued release gets
    /// the same D4 runtime basis the candidate does — the size term is
    /// runtime-derived, and comparing a pack against a per-episode runtime would
    /// undo the parity this exists for.
    #[expect(
        clippy::too_many_arguments,
        reason = "the queued comparison needs the scope, the scoring context, the submissions, \
                  their tracked states and the client snapshot, and every one of them is \
                  already in the caller's hand"
    )]
    pub(crate) async fn queued_releases_for_scope(
        &self,
        title: &Title,
        membership: &crate::acquisition::acquisition::ScopeMembership<'_>,
        context: &ResolvedScoringContext,
        submissions: &[crate::DownloadSubmission],
        tracked_states: &std::collections::HashMap<
            crate::contracts::ClientJobLocator,
            scryer_domain::TrackedDownloadState,
        >,
        dl_snapshot: &crate::acquisition_workflow::DownloadClientSnapshot,
        catalog_episodes: &[scryer_domain::Episode],
        catalog_collections: &[scryer_domain::Collection],
    ) -> Vec<crate::admission::QueuedRelease> {
        submissions
            .iter()
            .filter(|submission| {
                crate::acquisition::acquisition::submission_scope_intersects(
                    &submission.scope,
                    membership,
                )
            })
            .filter(|submission| {
                let identity = crate::contracts::ClientJobLocator::from_submission(submission);
                crate::acquisition_workflow::submission_is_live_claim(
                    submission,
                    tracked_states.get(&identity).copied(),
                    dl_snapshot,
                )
            })
            .filter_map(|submission| {
                let release_title = submission
                    .source_title
                    .as_deref()
                    .map(str::trim)
                    .filter(|value| !value.is_empty())
                    .map(str::to_string)?;
                let facts = score_parked_release_title(
                    title,
                    &release_title,
                    // The size the release announced at grab time. A queued
                    // release scored without it carries no size term while the
                    // candidate beside it does, so any candidate in a larger
                    // band reads as an upgrade over an identical download
                    // already in flight. `None` on pre-0.18 rows, which then
                    // compare size-less on both sides of the term.
                    submission.release_size_bytes,
                    // Already grabbed: aged at the grab, never the clock.
                    crate::canonical_scoring::ListingFacts::grabbed_from_json(
                        submission.release_listing_json.as_deref(),
                    ),
                    catalog_episodes,
                    catalog_collections,
                    context,
                );
                // A release held for another quality profile only stops the
                // same release being fetched twice.
                let held_for_profile = (submission.profile_slot != context.profile_slot)
                    .then(|| submission.profile_slot.clone());
                Some(crate::admission::QueuedRelease {
                    held_for_profile,
                    missing_history: false,
                    // The job is still in the client's working queue, the same
                    // test the submission conflict check applies.
                    blocks_submission: crate::acquisition_workflow::submission_is_active(
                        submission,
                        dl_snapshot,
                    ),
                    history_cutoff_reached: false,
                    release_group: facts.release_group.clone(),
                    release_key: crate::admission::release_key(&release_title),
                    title: release_title,
                    covers: match &submission.scope {
                        crate::SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
                        crate::SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
                        crate::SubmissionScope::Collection { .. } => {
                            membership.episode_ids.to_vec()
                        }
                        crate::SubmissionScope::Title
                        | crate::SubmissionScope::Orphan
                        | crate::SubmissionScope::SeriesMovie { .. } => Vec::new(),
                    },
                    tier_index: facts.tier_index,
                    revision: facts.revision,
                    language: facts.language,
                    score: facts.score,
                })
            })
            .collect()
    }

    /// The grab the ledger remembers for this scope, as a pseudo-incumbent.
    ///
    /// [`Self::queued_releases_for_scope`] sees only what the download client
    /// shows *right now*. A SABnzbd job spends minutes in history
    /// post-processing, a slow poller has not yet written a tracked state,
    /// a history page rolls over — and in each of those windows the client
    /// view says "nothing in flight" while Scryer's own scope row still says
    /// `grabbed` and names the release. Sonarr's `HistorySpecification`
    /// closes the same gap from its grab history; here the scope row is that
    /// history. The claim lasts exactly as long as the row stays `grabbed`:
    /// an import, a failure, a blocklist, or an operator remove/ignore moves
    /// it out. Missing jobs retain their grab facts for twelve hours in automatic
    /// admission, following Sonarr's recent-history guard without declaring failure.
    #[cfg(test)]
    pub(crate) async fn grabbed_release_claims_for_scope(
        &self,
        title: &Title,
        membership: &crate::acquisition::acquisition::ScopeMembership<'_>,
        context: &ResolvedScoringContext,
        catalog_episodes: &[scryer_domain::Episode],
        catalog_collections: &[scryer_domain::Collection],
        include_recent_missing: bool,
    ) -> crate::AppResult<Vec<crate::admission::QueuedRelease>> {
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        self.grabbed_release_claims_for_scope_with_reads(
            title,
            membership,
            context,
            catalog_episodes,
            catalog_collections,
            include_recent_missing,
            &reads,
        )
        .await
    }

    /// [`Self::grabbed_release_claims_for_scope`] through the caller's
    /// per-operation reads, so the holds of the title's other quality
    /// profiles are read once for every scope of the operation.
    #[expect(
        clippy::too_many_arguments,
        reason = "the ledger claims plus the operation's memoized title reads"
    )]
    pub(crate) async fn grabbed_release_claims_for_scope_with_reads(
        &self,
        title: &Title,
        membership: &crate::acquisition::acquisition::ScopeMembership<'_>,
        context: &ResolvedScoringContext,
        catalog_episodes: &[scryer_domain::Episode],
        catalog_collections: &[scryer_domain::Collection],
        include_recent_missing: bool,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> crate::AppResult<Vec<crate::admission::QueuedRelease>> {
        let fresh;
        let reads = if reads.covers(&title.id) {
            reads
        } else {
            fresh = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
            &fresh
        };
        let states = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(
                &title.id,
            ))
            .await?;
        let now = chrono::Utc::now();
        // Releases waiting for, or already kept as files of, another of the
        // title's quality profiles. Only a title with a wanted row under
        // another key can hold one, so a title with main alone reads nothing
        // more.
        let other_profile_pending = if states
            .iter()
            .any(|state| state.profile_slot != context.profile_slot)
        {
            let mut holds = self
                .other_profile_pending_holds(membership, context, &states, reads)
                .await?;
            let pending_keys = holds
                .iter()
                .map(|held| held.release_key)
                .collect::<std::collections::HashSet<_>>();
            let file_holds = reads
                .other_profile_file_holds(self, &context.profile_slot)
                .await?;
            holds.extend(
                file_holds
                    .iter()
                    .filter(|held| !pending_keys.contains(&held.release_key))
                    .cloned(),
            );
            holds
        } else {
            Vec::new()
        };
        let mut claims = Vec::new();
        for state in &states {
            if !crate::acquisition::acquisition::submission_scope_intersects(
                &submission_scope_for_acquisition_scope_state(state),
                membership,
            ) {
                continue;
            }
            let record = if let Some(record) = grabbed_release_record(state) {
                Some(record)
            } else if include_recent_missing {
                recent_missing_grab_record(state, now)?
            } else {
                None
            };
            if let Some(record) = record {
                claims.push((state, record));
            }
        }
        Ok(claims
            .into_iter()
            .map(|(state, record)| {
                // The claim scores with the facts its grab froze, as the
                // candidate beside it does; a record written before grabs kept
                // their snapshot scores with every listing fact unknown.
                let listing = crate::canonical_scoring::ListingFacts::grabbed_from_json(
                    record.release_listing_json.as_deref(),
                );
                let facts = score_parked_release_title(
                    title,
                    &record.title,
                    None,
                    listing,
                    catalog_episodes,
                    catalog_collections,
                    context,
                );
                let criteria = &context.profile.criteria;
                let history_cutoff_reached = state.status == crate::AcquisitionScopeStatus::Wanted
                    && criteria.quality_cutoff_met(
                        facts
                            .tier_index
                            .and_then(|index| criteria.quality_tiers.get(index))
                            .map(String::as_str),
                    )
                    && criteria
                        .cutoff_score
                        .is_none_or(|cutoff| facts.score >= cutoff);
                crate::admission::QueuedRelease {
                    held_for_profile: (state.profile_slot != context.profile_slot)
                        .then(|| state.profile_slot.clone()),
                    missing_history: state.status == crate::AcquisitionScopeStatus::Wanted,
                    // The ledger's memory of a grab; a job the client is still
                    // working appears as its own submission claim.
                    blocks_submission: false,
                    history_cutoff_reached,
                    release_group: facts.release_group.clone(),
                    covers: match submission_scope_for_acquisition_scope_state(state) {
                        crate::SubmissionScope::Episode { episode_id } => vec![episode_id],
                        crate::SubmissionScope::Collection { .. } => {
                            membership.episode_ids.to_vec()
                        }
                        _ => Vec::new(),
                    },
                    tier_index: facts.tier_index,
                    revision: facts.revision,
                    language: facts.language,
                    // The grab-time score is what the ledger has, but the
                    // re-derivation is what the candidate beside it gets; use
                    // the same derivation unless the title no longer parses.
                    score: if facts.tier_index.is_some() {
                        facts.score
                    } else {
                        record.score
                    },
                    release_key: crate::admission::release_key(&record.title),
                    title: record.title,
                }
            })
            .chain(other_profile_pending)
            .collect())
    }

    /// Releases waiting in the pending queue for another of the title's
    /// quality profiles over `membership`, as holds that only stop the same
    /// release being fetched twice.
    async fn other_profile_pending_holds(
        &self,
        membership: &crate::acquisition::acquisition::ScopeMembership<'_>,
        context: &ResolvedScoringContext,
        states: &[crate::AcquisitionScopeState],
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> crate::AppResult<Vec<crate::admission::QueuedRelease>> {
        let pending = reads.pending_releases(self).await?;
        let states_by_id = states
            .iter()
            .map(|state| (state.id.as_str(), state))
            .collect::<std::collections::HashMap<_, _>>();
        Ok(pending
            .into_iter()
            .filter(|release| release.status.is_open_for_review())
            .filter_map(|release| {
                let state = states_by_id.get(release.wanted_item_id.as_str())?;
                if state.profile_slot == context.profile_slot
                    || !crate::acquisition::acquisition::submission_scope_intersects(
                        &submission_scope_for_acquisition_scope_state(state),
                        membership,
                    )
                {
                    return None;
                }
                Some(crate::admission::QueuedRelease {
                    held_for_profile: Some(state.profile_slot.clone()),
                    missing_history: false,
                    blocks_submission: false,
                    history_cutoff_reached: false,
                    release_group: None,
                    covers: Vec::new(),
                    tier_index: None,
                    revision: 0,
                    score: release.release_score,
                    language: Default::default(),
                    release_key: crate::admission::release_key(&release.release_title),
                    title: release.release_title,
                })
            })
            .collect())
    }

    /// The client's live view plus the ledger's recorded grabs, one entry per
    /// release. A grab the client still shows is already in `queued`; the
    /// ledger only adds what the client cannot see this pass.
    #[cfg(test)]
    pub(crate) async fn queued_releases_with_grabbed_claims(
        &self,
        queued: Vec<crate::admission::QueuedRelease>,
        title: &Title,
        membership: &crate::acquisition::acquisition::ScopeMembership<'_>,
        context: &ResolvedScoringContext,
        catalog: ReleaseCoverageCatalog<'_>,
        include_recent_missing: bool,
    ) -> crate::AppResult<Vec<crate::admission::QueuedRelease>> {
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        self.queued_releases_with_grabbed_claims_with_reads(
            queued,
            title,
            membership,
            context,
            catalog,
            include_recent_missing,
            &reads,
        )
        .await
    }

    /// [`Self::queued_releases_with_grabbed_claims`] through the caller's
    /// per-operation reads.
    #[expect(
        clippy::too_many_arguments,
        reason = "the queued claims plus the operation's memoized title reads"
    )]
    pub(crate) async fn queued_releases_with_grabbed_claims_with_reads(
        &self,
        mut queued: Vec<crate::admission::QueuedRelease>,
        title: &Title,
        membership: &crate::acquisition::acquisition::ScopeMembership<'_>,
        context: &ResolvedScoringContext,
        catalog: ReleaseCoverageCatalog<'_>,
        include_recent_missing: bool,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
    ) -> crate::AppResult<Vec<crate::admission::QueuedRelease>> {
        let recorded = self
            .grabbed_release_claims_for_scope_with_reads(
                title,
                membership,
                context,
                catalog.episodes,
                catalog.collections,
                include_recent_missing,
                reads,
            )
            .await?;
        for claim in recorded {
            if let Some(existing) = claim.release_key.and_then(|release_key| {
                queued
                    .iter_mut()
                    .find(|queued| queued.release_key == Some(release_key))
            }) {
                existing.covers.extend(claim.covers);
                existing.covers.sort();
                existing.covers.dedup();
            } else {
                queued.push(claim);
            }
        }
        Ok(queued)
    }

    /// Final automatic admission, called while the submission title lock is held.
    pub(crate) async fn require_recent_missing_grab_admission(
        &self,
        intent: &crate::acquisition::submission::CanonicalDownloadSubmissionIntent,
    ) -> crate::AppResult<()> {
        let title = &intent.request.title;
        let states = self
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(
                &title.id,
            ))
            .await?;
        let now = chrono::Utc::now();
        let mut recent_states = Vec::new();
        // Only this quality profile's own vanished grab defers its grab; the
        // others' are held apart by the other-profile holds.
        for state in states
            .iter()
            .filter(|state| state.profile_slot == intent.profile_slot)
        {
            if recent_missing_grab_record(state, now)?.is_some() {
                recent_states.push(state);
            }
        }
        if recent_states.is_empty() {
            return Ok(());
        }
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        // Membership must not silently collapse when a catalog read fails.
        let episodes = reads.episodes(self).await?;
        let collections = reads.collections(self).await?;
        let membership = self
            .scope_membership_for_with_reads(title, &intent.scope, &reads)
            .await;
        let mut has_recent_missing = false;
        for state in recent_states {
            if crate::acquisition::acquisition::submission_scope_intersects(
                &submission_scope_for_acquisition_scope_state(state),
                &membership.view(),
            ) {
                has_recent_missing = true;
            }
        }
        if !has_recent_missing {
            return Ok(());
        }
        let upgrade = self
            .resolve_upgrade_context_for_title_in_slot(
                title,
                intent.request.category.as_deref(),
                &intent.profile_slot,
                &reads,
            )
            .await?;
        let context = self
            .resolve_canonical_scoring_context(title, &upgrade.profile)
            .await
            .for_profile_slot(intent.profile_slot.clone());
        let queued = self
            .grabbed_release_claims_for_scope_with_reads(
                title,
                &membership.view(),
                &context,
                &episodes,
                &collections,
                true,
                &reads,
            )
            .await?;
        let release_title = intent.request.release_title.as_deref()
            .or(intent.request.source_title.as_deref())
            .ok_or_else(|| crate::AppError::validation_refused(
                crate::error_reasons::downloads::DownloadItemReason::ClientItemMissing,
                "A recent download is missing and this candidate has no comparable release title"))?;
        let facts = score_parked_release_title(
            title,
            release_title,
            intent.release_size_bytes,
            crate::canonical_scoring::ListingFacts::grabbed_from_json(
                intent.release_listing_json.as_deref(),
            ),
            &episodes,
            &collections,
            &context,
        );
        let admission = self
            .admission_subject_for_scope_with_reads(
                title,
                &intent.scope,
                &context,
                facts.size_basis.total_runtime_minutes,
                SubjectIntent::Grab,
                &reads,
            )
            .await
            .with_queued(queued);
        let candidate =
            crate::admission::CandidateFacts::new(facts.tier_index, facts.revision, facts.score)
                .with_language(facts.language)
                .with_release_title(release_title)
                .with_profile_policy(facts.release_group.as_deref(), &upgrade.profile.criteria);
        let policy = crate::admission::AdmissionPolicy {
            allow_upgrades: upgrade.profile.criteria.allow_upgrades,
            min_delta: upgrade.thresholds.same_tier_min_delta,
            cutoff_score: upgrade.profile.criteria.cutoff_score,
            manual_override: false,
            applies_to_queue: true,
            archival_tier_index: upgrade.profile.criteria.archival_tier_index(),
        };
        if crate::acquisition_release_search::cutoff_refusal(
            candidate,
            &admission,
            crate::acquisition_release_search::incumbent_at_cutoff(
                upgrade.cutoff_reached,
                &admission,
                upgrade.profile.criteria.cutoff_score,
                &upgrade.profile.criteria.decision_pipeline,
            ),
            // Lane-specific old-file rules were already checked by the
            // caller. This final history guard must not impose RSS policy on searches.
            false,
            &now,
        )
        .is_some()
            || crate::admission::evaluate_admission(&admission, candidate, &policy)
                .rejection()
                .is_some()
        {
            return Err(crate::AppError::validation_refused(
                crate::error_reasons::downloads::DownloadItemReason::ClientItemMissing,
                "A recent download is missing from its client; automatic replacement is deferred",
            ));
        }
        Ok(())
    }

    /// The best bar among the primary files occupying an import scope, scored
    /// under the rules in force now. This is the `existing_score` the import
    /// probe hands to rules: the stored `acquisition_score` is what the file
    /// scored when it landed, and a rule edited since must see the file as the
    /// current rules judge it, exactly as admission does.
    pub(crate) async fn current_incumbent_score_for_import_scope(
        &self,
        title: &Title,
        scope: &crate::SubmissionScope,
        context: &ResolvedScoringContext,
        runtime_minutes: Option<i32>,
    ) -> Option<i32> {
        self.admission_subject_for_scope(
            title,
            scope,
            context,
            runtime_minutes,
            SubjectIntent::Import,
        )
        .await
        .best_score()
    }

    /// The bar a candidate must clear to displace `file`.
    ///
    /// Always re-derived from the row, never read back from
    /// `media_files.acquisition_score`. A stored number is only valid while the
    /// profile, persona, rule packs and algorithm that produced it are all
    /// unchanged, and re-deriving is one parse plus the term pipeline over
    /// columns already in memory — cheaper than proving the stored one is still
    /// true. The persisted score stays for display and history; it is not a bar.
    ///
    /// All three facts come out of the same re-derivation because admission
    /// compares them in one ladder (tier → revision → score, I3/D9); splitting
    /// them across two derivations is how the sides drift.
    ///
    /// The background cutoff pass memoises this derivation's score by its
    /// inputs; a change to how it scores the same inputs must bump
    /// [`crate::quality::landed_bar_memo::SCORER_VERSION`].
    pub(crate) fn incumbent_bar(
        &self,
        file: &crate::TitleMediaFile,
        context: &ResolvedScoringContext,
        size_basis: CoverageSizeBasis,
    ) -> IncumbentFacts {
        self.incumbent_bar_for_episodes(file, context, size_basis, &[])
    }

    pub(crate) fn incumbent_bar_for_episodes(
        &self,
        file: &crate::TitleMediaFile,
        context: &ResolvedScoringContext,
        size_basis: CoverageSizeBasis,
        episode_ids: &[String],
    ) -> IncumbentFacts {
        incumbent_facts(file, context, size_basis, episode_ids)
    }

    /// Whether `context`'s profile allows `file`: the profile decision a grab
    /// of the file's release would get, from the file's analyzed facts when
    /// it has them. Scored through the same derivation as
    /// [`Self::incumbent_bar`].
    pub(crate) fn profile_allows_file(
        &self,
        file: &crate::TitleMediaFile,
        context: &ResolvedScoringContext,
        size_basis: CoverageSizeBasis,
    ) -> bool {
        let view = context.view(size_basis, false).without_rules();
        let scored = context.with_rule_batch(|rules| {
            crate::canonical_scoring::score_media_file_in_batch(file, &[], &view, rules)
        });
        scored
            .analyzed_decision
            .as_ref()
            .unwrap_or(&scored.announced_decision)
            .allowed
    }
}

/// The body of [`AppUseCase::incumbent_bar_for_episodes`], which reads nothing
/// but its arguments.
fn incumbent_facts(
    file: &crate::TitleMediaFile,
    context: &ResolvedScoringContext,
    size_basis: CoverageSizeBasis,
    episode_ids: &[String],
) -> IncumbentFacts {
    let view = context.view(size_basis, false).without_rules();
    let scored = context.with_rule_batch(|rules| {
        crate::canonical_scoring::score_media_file_in_batch(file, episode_ids, &view, rules)
    });
    let ladder = file.ladder_view();
    let tier_index = crate::quality_profile::quality_tier_index(
        &context.profile().criteria,
        scored
            .parsed_quality
            .as_deref()
            .or(ladder.resolution.as_deref())
            .or(ladder.quality_label.as_deref()),
    );
    IncumbentFacts {
        score: scored.total,
        tier_index,
        revision: scored.revision,
        language: scored.language,
    }
}

/// One stored file, judged the way the gate judges it.
///
/// A struct rather than a tuple because it is exactly the incumbent half of
/// [`crate::admission::CandidateFacts`], and a three-element tuple of
/// `(i32, Option<usize>, i32)` is two swappable `i32`s waiting to happen.
#[derive(Debug, Clone, Copy)]
pub(crate) struct IncumbentFacts {
    /// The file's canonical landed score — its bar.
    pub score: i32,
    /// Position in the profile's quality ordering; lower is better.
    pub tier_index: Option<usize>,
    /// PROPER/REPACK rank of the release the row remembers.
    pub revision: i32,
    /// Standing against the title's audio language preferences.
    pub language: crate::AudioLanguageRank,
}

impl IncumbentFacts {
    /// The stored file as the decision steps read it. The one builder for a
    /// re-derived bar; see [`crate::decision_pipeline::SideFacts`].
    pub(crate) fn side(&self) -> crate::decision_pipeline::SideFacts {
        crate::decision_pipeline::SideFacts {
            tier_sort_key: crate::admission::tier_sort_key(self.tier_index),
            language: self.language,
        }
    }

    /// Where the file sits on `pipeline`'s ladder before its score, lower
    /// first: [`crate::admission::incumbent_ladder_key`] over [`Self::side`],
    /// the same key admission ranks held files by. Choosing between files
    /// already on disk goes through this, then the score, so no such choice
    /// names a step.
    pub(crate) fn ladder_key(
        &self,
        pipeline: &crate::DecisionPipeline,
    ) -> crate::decision_pipeline::GateKey {
        crate::admission::incumbent_ladder_key(pipeline, self.side())
    }
}

/// What a scope row remembers about its last grab.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GrabbedReleaseRecord {
    pub title: String,
    pub score: i32,
    pub grabbed_at: chrono::DateTime<chrono::Utc>,
    /// The listing snapshot the grab submitted. `None` on records written
    /// before grabs kept one.
    pub release_listing_json: Option<String>,
}

/// The scope a state row anchors, in the vocabulary the queue comparison uses.
/// Mirrors the wanted-item mapping the grab lanes submit under.
pub(crate) fn submission_scope_for_acquisition_scope_state(
    state: &crate::AcquisitionScopeState,
) -> crate::SubmissionScope {
    match (
        state.media_type.as_str(),
        state.episode_id.as_deref(),
        state.series_movie_link_id.as_deref(),
    ) {
        ("episode", Some(episode_id), _) => crate::SubmissionScope::Episode {
            episode_id: episode_id.to_string(),
        },
        ("series_movie", _, Some(series_movie_link_id)) => crate::SubmissionScope::SeriesMovie {
            series_movie_link_id: series_movie_link_id.to_string(),
        },
        _ => crate::SubmissionScope::Title,
    }
}

/// The grab a scope row still stands behind: the row is `grabbed` and names a
/// release. There is no age bound; a release is never fetched again until the
/// row leaves `grabbed`. A row without a grab timestamp falls back to its
/// `updated_at`; a row with neither parseable claims nothing.
pub(crate) fn grabbed_release_record(
    state: &crate::AcquisitionScopeState,
) -> Option<GrabbedReleaseRecord> {
    if state.status != crate::AcquisitionScopeStatus::Grabbed {
        return None;
    }
    let raw = state.grabbed_release.as_deref()?;
    let value: serde_json::Value = scryer_codec::json::from_str(raw).ok()?;
    let title = value
        .get("title")
        .and_then(serde_json::Value::as_str)
        .map(str::trim)
        .filter(|title| !title.is_empty())?
        .to_string();
    let score = value
        .get("score")
        .and_then(serde_json::Value::as_i64)
        .and_then(|score| i32::try_from(score).ok())
        .unwrap_or(0);
    let grabbed_at = value
        .get("grabbed_at")
        .and_then(serde_json::Value::as_str)
        .and_then(crate::quality_profile::parse_published_at)
        .or_else(|| crate::quality_profile::parse_published_at(&state.updated_at))?;
    let release_listing_json = value
        .get("release_listing_json")
        .and_then(serde_json::Value::as_str)
        .map(str::to_string);
    Some(GrabbedReleaseRecord {
        title,
        score,
        grabbed_at,
        release_listing_json,
    })
}

pub(crate) fn recent_missing_grab_record(
    state: &crate::AcquisitionScopeState,
    now: chrono::DateTime<chrono::Utc>,
) -> crate::AppResult<Option<GrabbedReleaseRecord>> {
    if state.status != crate::AcquisitionScopeStatus::Wanted {
        return Ok(None);
    }
    let Some(raw) = state.grabbed_release.as_deref() else {
        return Ok(None);
    };
    let value: serde_json::Value = scryer_codec::json::from_str(raw)
        .map_err(|error| crate::AppError::Repository(error.to_string()))?;
    if value.get("missing_download_id").is_none() {
        return Ok(None);
    }
    if value
        .get("grabbed_at")
        .and_then(serde_json::Value::as_str)
        .and_then(crate::quality_profile::parse_published_at)
        .is_none()
    {
        return Err(crate::AppError::Repository(
            "missing download has no original grab time".into(),
        ));
    }
    let mut grabbed = state.clone();
    grabbed.status = crate::AcquisitionScopeStatus::Grabbed;
    let record = grabbed_release_record(&grabbed).ok_or_else(|| {
        crate::AppError::Repository("missing download has invalid grab history".into())
    })?;
    Ok((now < record.grabbed_at + chrono::Duration::hours(12)).then_some(record))
}

#[cfg(all(test, unit_test_group = "6"))]
mod grabbed_release_claim_tests {
    use super::*;
    use crate::{AcquisitionScopeState, AcquisitionScopeStatus, SubmissionScope};

    fn state(
        status: AcquisitionScopeStatus,
        grabbed_release: Option<&str>,
    ) -> AcquisitionScopeState {
        AcquisitionScopeState {
            id: "scope-1".to_string(),
            title_id: "title-1".to_string(),
            title_name: None,
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".to_string(),
            last_search_at: None,
            status,
            grabbed_release: grabbed_release.map(str::to_string),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: "2026-08-29T14:00:00Z".to_string(),
            updated_at: "2026-08-29T14:42:00Z".to_string(),
        }
    }

    fn at(rfc3339: &str) -> chrono::DateTime<chrono::Utc> {
        crate::quality_profile::parse_published_at(rfc3339).expect("fixture timestamp parses")
    }

    const REMUX: &str = "Desert.Warrior.2025.1080p.BluRay.REMUX.AVC.DTS-HD.MA.5.1-GRP";

    #[test]
    fn missing_grab_history_expires_at_twelve_hours_without_refreshing() {
        let grabbed_at = at("2026-08-29T14:42:00Z");
        let mut row = state(
            AcquisitionScopeStatus::Wanted,
            Some(&format!(
                r#"{{"title":"{REMUX}","score":497,"grabbed_at":"2026-08-29T14:42:00Z","missing_download_id":"attempt-1"}}"#
            )),
        );
        row.updated_at = "2026-08-30T02:41:59Z".into();
        assert!(
            recent_missing_grab_record(
                &row,
                grabbed_at + chrono::Duration::hours(12) - chrono::Duration::milliseconds(1)
            )
            .unwrap()
            .is_some()
        );
        assert!(
            recent_missing_grab_record(&row, grabbed_at + chrono::Duration::hours(12))
                .unwrap()
                .is_none()
        );
        row.status = AcquisitionScopeStatus::Paused;
        assert!(
            recent_missing_grab_record(&row, grabbed_at)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn malformed_missing_history_defers_instead_of_removing_the_guard() {
        let row = state(
            AcquisitionScopeStatus::Wanted,
            Some(r#"{"missing_download_id":"attempt-1"}"#),
        );
        assert!(recent_missing_grab_record(&row, at("2026-08-29T14:42:00Z")).is_err());
    }

    /// The Desert Warrior window: the Remux was grabbed at 14:42, SABnzbd was
    /// post-processing it at 16:49 with nothing in the queue leg, and the scope
    /// row still said `grabbed`. That row is the claim.
    #[test]
    fn a_grabbed_scope_row_claims_its_release_while_the_grab_is_recent() {
        let row = state(
            AcquisitionScopeStatus::Grabbed,
            Some(&format!(
                r#"{{"title":"{REMUX}","score":497,"grabbed_at":"2026-08-29T14:42:00Z","source":"rss_sync"}}"#
            )),
        );
        let record = grabbed_release_record(&row).expect("a recent grab claims the scope");
        assert_eq!(record.title, REMUX);
        assert_eq!(record.score, 497);
        assert_eq!(record.grabbed_at, at("2026-08-29T14:42:00Z"));
    }

    /// The claim has no clock: a grab from days ago still claims the scope as
    /// long as the row says `grabbed`. Only an outcome (import, failure,
    /// blocklist, operator remove/ignore) releases it, never elapsed time.
    #[test]
    fn a_grab_claims_for_as_long_as_the_row_stays_grabbed() {
        let row = state(
            AcquisitionScopeStatus::Grabbed,
            Some(&format!(
                r#"{{"title":"{REMUX}","score":497,"grabbed_at":"2026-08-01T14:42:00Z"}}"#
            )),
        );
        let record = grabbed_release_record(&row).expect("an old grab still claims");
        assert_eq!(record.title, REMUX);
        assert_eq!(record.grabbed_at, at("2026-08-01T14:42:00Z"));
    }

    /// Any outcome that moves the row out of `grabbed` (import, failure,
    /// blocklist, operator reset) releases the claim immediately.
    #[test]
    fn only_a_grabbed_row_claims() {
        let json =
            format!(r#"{{"title":"{REMUX}","score":497,"grabbed_at":"2026-08-29T14:42:00Z"}}"#);
        for status in [
            AcquisitionScopeStatus::Wanted,
            AcquisitionScopeStatus::Paused,
            AcquisitionScopeStatus::Completed,
        ] {
            let row = state(status, Some(&json));
            assert!(
                grabbed_release_record(&row).is_none(),
                "{status:?} must not claim"
            );
        }
    }

    /// Rows written before the grab timestamp existed fall back to the row's
    /// own `updated_at`; rows with no usable release name never claim.
    #[test]
    fn a_row_without_a_grab_timestamp_falls_back_to_updated_at() {
        let row = state(
            AcquisitionScopeStatus::Grabbed,
            Some(&format!(r#"{{"title":"{REMUX}","score":497}}"#)),
        );
        let record = grabbed_release_record(&row).expect("updated_at stands in for grabbed_at");
        assert_eq!(record.grabbed_at, at("2026-08-29T14:42:00Z"));

        for raw in [
            None,
            Some("not json"),
            Some(r#"{"score":1}"#),
            Some(r#"{"title":"  "}"#),
        ] {
            let row = state(AcquisitionScopeStatus::Grabbed, raw);
            assert!(
                grabbed_release_record(&row).is_none(),
                "{raw:?} carries no release to claim"
            );
        }
    }

    #[test]
    fn scope_rows_map_to_the_submission_scope_the_lanes_grab_under() {
        let mut row = state(AcquisitionScopeStatus::Grabbed, None);
        assert_eq!(
            submission_scope_for_acquisition_scope_state(&row),
            SubmissionScope::Title
        );
        row.media_type = "episode".to_string();
        row.episode_id = Some("ep-1".to_string());
        assert_eq!(
            submission_scope_for_acquisition_scope_state(&row),
            SubmissionScope::Episode {
                episode_id: "ep-1".to_string()
            }
        );
        row.media_type = "series_movie".to_string();
        row.series_movie_link_id = Some("link-1".to_string());
        assert_eq!(
            submission_scope_for_acquisition_scope_state(&row),
            SubmissionScope::SeriesMovie {
                series_movie_link_id: "link-1".to_string()
            }
        );
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod reused_rule_batch_tests {
    use super::*;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// Counts how many evaluators the engine hands out and how many input
    /// documents it prepares.
    #[derive(Default)]
    struct Counter {
        evaluators: AtomicUsize,
        inputs: AtomicUsize,
    }

    impl scryer_rules::policy::telemetry::PolicyObserver for Counter {
        fn observe(&self, observation: scryer_rules::policy::telemetry::PolicyObservation<'_>) {
            match observation.stage {
                "evaluator_create" => self.evaluators.fetch_add(1, Ordering::SeqCst),
                "input_prepare" => self.inputs.fetch_add(1, Ordering::SeqCst),
                _ => 0,
            };
        }
    }

    /// The bundled baseline (so evaluation runs in two phases), a rule keyed
    /// on the release name, and one that fails at runtime on every input.
    fn engine(counter: &Arc<Counter>) -> scryer_rules::UserRulesEngine {
        let user = |id: &str, source: &str| scryer_rules::UserPolicy {
            id: id.to_string(),
            name: id.to_string(),
            rego_source: scryer_rules::rewrite_package_declaration(source, id),
            origin: scryer_rules::PolicyOrigin::User,
            applied_facets: vec!["movie".to_string()],
        };
        let mut policies = crate::rules::builtin_trash::baseline_policies();
        let baseline_ids = policies
            .iter()
            .map(|policy| policy.id.clone())
            .collect::<std::collections::HashSet<_>>();
        policies.push(user(
            "marked_bonus",
            r#"score_entry["marked"] := 300 if {
    contains(lower(input.release.raw_title), "marked")
}
score_entry["seen_subtotal"] := 1 if {
    input.builtin_score.total > 0
}"#,
        ));
        policies.push(user(
            "always_broken",
            r#"score_entry["broken"] := lower(input.release.year)"#,
        ));
        let observer: Arc<dyn scryer_rules::policy::telemetry::PolicyObserver> = counter.clone();
        scryer_rules::UserRulesEngine::build_observed(
            &policies,
            &baseline_ids,
            &std::collections::HashMap::new(),
            Some(observer),
        )
        .expect("rule fixture compiles")
    }

    fn title() -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: "title-quill".to_string(),
            name: "Quill Harbor".to_string(),
            facet: scryer_domain::MediaFacet::Movie,
            library_id: scryer_domain::default_library_id_for_facet(
                &scryer_domain::MediaFacet::Movie,
            ),
            root_folder_id: scryer_domain::root_folder_id_for_path("/data/test"),
            monitored: true,
            tags: vec!["fixture".to_string()],
            canonical_tags: vec![],
            external_ids: vec![],
            created_by: None,
            created_at: chrono::Utc::now(),
            year: Some(2024),
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: Some(110),
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn context(title: &Title, rules: scryer_rules::UserRulesEngine) -> ResolvedScoringContext {
        ResolvedScoringContext {
            profile: QualityProfile::parse(
                r#"{"id":"t","name":"T","criteria":{"quality_tiers":["2160P","1080P","720P"],"allow_upgrades":true}}"#,
            )
            .expect("profile fixture parses"),
            required_audio_languages: Vec::new(),
            language_preferences: crate::AudioLanguagePreferences::default(),
            category: "movie".to_string(),
            title_id: title.id.clone(),
            library_name: Some("Fixture Library".to_string()),
            original_language: None,
            original_country: None,
            title_tags: title.tags.clone(),
            rules,
            default_runtime_minutes: title.runtime_minutes,
            rule_batch: std::sync::Mutex::new(None),
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    const RELEASES: &[(&str, i64)] = &[
        ("Quill.Harbor.2024.1080p.WEB-DL.H.264-MARKED", 8_000_000_000),
        ("Quill.Harbor.2024.2160p.WEB-DL.H.265-PLAIN", 21_000_000_000),
        ("Quill.Harbor.2024.720p.HDTV.x264-OTHER", 2_000_000_000),
        (
            "Quill.Harbor.2024.PROPER.1080p.BluRay.x264-MARKED",
            12_000_000_000,
        ),
        ("Quill.Harbor.2024.1080p.WEB-DL.H.264-MARKED", 8_000_000_000),
    ];

    fn file(index: usize, release: &str, size: i64) -> crate::TitleMediaFile {
        let parsed = crate::release_parser::parse_release_metadata(release);
        crate::TitleMediaFile {
            id: format!("file-{index}"),
            title_id: "title-quill".into(),
            file_path: format!("/data/Movies/Quill Harbor (2024)/file-{index}.mkv"),
            size_bytes: size,
            role: crate::MediaFileRole::Primary,
            scan_status: crate::MediaFileScanStatus::Imported,
            created_at: "2026-01-01T00:00:00Z".into(),
            scene_name: Some(release.to_string()),
            quality_label: parsed.quality.clone(),
            resolution: parsed.quality.clone(),
            release_group: parsed.release_group.clone(),
            ..Default::default()
        }
    }

    #[test]
    fn a_reused_rule_batch_scores_incumbents_exactly_like_fresh_evaluators() {
        let title = title();
        let reused_counter = Arc::new(Counter::default());
        let reused = context(&title, engine(&reused_counter));
        let fresh_counter = Arc::new(Counter::default());
        let fresh_engine = engine(&fresh_counter);

        let basis = CoverageSizeBasis::default();
        for (index, (release, size)) in RELEASES.iter().enumerate() {
            let file = file(index, release, *size);
            for episode_ids in [Vec::new(), vec!["episode-one".to_string()]] {
                let before = format!(
                    "{:?}",
                    if episode_ids.is_empty() {
                        crate::canonical_scoring::score_media_file(
                            &file,
                            &context(&title, fresh_engine.clone()).view(basis, false),
                        )
                    } else {
                        crate::canonical_scoring::score_media_file_for_episodes(
                            &file,
                            &episode_ids,
                            &context(&title, fresh_engine.clone()).view(basis, false),
                        )
                    }
                );
                let view = reused.view(basis, false).without_rules();
                let after = format!(
                    "{:?}",
                    reused.with_rule_batch(|rules| {
                        crate::canonical_scoring::score_media_file_in_batch(
                            &file,
                            &episode_ids,
                            &view,
                            rules,
                        )
                    })
                );
                assert_eq!(after, before, "file {index} scored differently on reuse");
                assert!(
                    before.contains("\"marked\"") == release.contains("MARKED"),
                    "the name-keyed rule must see each file's own input"
                );
                assert!(before.contains("user_rule_error"));

                let fresh = format!(
                    "{:?}",
                    incumbent_facts(
                        &file,
                        &context(&title, fresh_engine.clone()),
                        basis,
                        &episode_ids
                    )
                );
                assert_eq!(
                    format!("{:?}", incumbent_facts(&file, &reused, basis, &episode_ids)),
                    fresh
                );
            }
        }

        let scored = RELEASES.len() * 2 * 2;
        assert_eq!(
            reused_counter.evaluators.load(Ordering::SeqCst),
            1,
            "one context, one evaluator"
        );
        assert_eq!(fresh_counter.evaluators.load(Ordering::SeqCst), scored);
        assert!(
            reused
                .rule_batch
                .lock()
                .expect("batch lock")
                .as_ref()
                .is_some_and(crate::canonical_scoring::RuleEvaluationBatch::carries_no_diagnostics)
        );
    }

    #[test]
    fn a_reused_rule_batch_scores_parked_releases_exactly_like_fresh_evaluators() {
        let title = title();
        let reused_counter = Arc::new(Counter::default());
        let reused = context(&title, engine(&reused_counter));
        let fresh_counter = Arc::new(Counter::default());
        let fresh_engine = engine(&fresh_counter);

        let facts = |facts: ParkedReleaseFacts| {
            format!(
                "{:?}",
                (
                    facts.scoring_log,
                    facts.release_group,
                    facts.size_basis,
                    facts.score,
                    facts.tier_index,
                    facts.revision,
                    facts.size_fit_penalty,
                    facts.allowed,
                    facts.block_codes,
                    facts.language,
                )
            )
        };
        for (release, size) in RELEASES {
            let fresh = facts(score_parked_release_title(
                &title,
                release,
                Some(*size),
                None,
                &[],
                &[],
                &context(&title, fresh_engine.clone()),
            ));
            let reused = facts(score_parked_release_title(
                &title,
                release,
                Some(*size),
                None,
                &[],
                &[],
                &reused,
            ));
            assert_eq!(reused, fresh, "{release} scored differently on reuse");
        }
        assert_eq!(reused_counter.evaluators.load(Ordering::SeqCst), 1);
        assert_eq!(
            fresh_counter.evaluators.load(Ordering::SeqCst),
            RELEASES.len()
        );
    }

    #[test]
    fn a_contended_rule_batch_scores_on_a_fresh_evaluator() {
        let title = title();
        let counter = Arc::new(Counter::default());
        let context = context(&title, engine(&counter));
        let file = file(0, RELEASES[0].0, RELEASES[0].1);
        let expected = format!(
            "{:?}",
            incumbent_facts(&file, &context, CoverageSizeBasis::default(), &[])
        );
        let held = context.rule_batch.lock().expect("batch lock");
        let contended = format!(
            "{:?}",
            incumbent_facts(&file, &context, CoverageSizeBasis::default(), &[])
        );
        drop(held);
        assert_eq!(contended, expected);
        assert_eq!(counter.evaluators.load(Ordering::SeqCst), 2);
    }

    fn memo_key(context: &ResolvedScoringContext) -> String {
        let mut hasher = blake3::Hasher::new();
        context.hash_memo_inputs(&mut hasher);
        hasher.finalize().to_hex().to_string()
    }

    fn added_key() -> scryer_domain::ProfileSlot {
        scryer_domain::ProfileSlot::parse_added("q00000000000000a1").expect("generated form")
    }

    /// Main's key is the sequence it was before quality profile keys existed:
    /// nothing about the key is hashed for main, so every bar memoised for
    /// main stays valid.
    #[test]
    fn main_memo_key_is_unchanged_by_the_quality_profile_key() {
        use crate::quality::landed_bar_memo::{SCORER_VERSION, hash_debug, hash_json};
        let title = title();
        let context = context(&title, scryer_rules::UserRulesEngine::empty());
        assert!(
            context
                .view(CoverageSizeBasis::default(), false)
                .profile_main
        );

        let mut reference = blake3::Hasher::new();
        reference.update(&SCORER_VERSION.to_le_bytes());
        hash_json(
            &mut reference,
            &serde_json::to_value(&context.profile).unwrap_or(serde_json::Value::Null),
        );
        hash_debug(&mut reference, &context.required_audio_languages);
        hash_debug(&mut reference, &context.language_preferences);
        hash_debug(&mut reference, &context.category);
        hash_debug(&mut reference, &context.title_id);
        hash_debug(&mut reference, &context.library_name);
        hash_debug(&mut reference, &context.original_language);
        hash_debug(&mut reference, &context.original_country);
        hash_debug(&mut reference, &context.title_tags);
        hash_debug(&mut reference, &context.default_runtime_minutes);
        assert_eq!(
            memo_key(&context),
            reference.finalize().to_hex().to_string()
        );
    }

    /// The same quality profile judged for main and for an added key reads a
    /// different `input.profile.main`, so the two never share a memo entry.
    #[test]
    fn main_and_an_added_quality_profile_do_not_share_a_memo_entry() {
        let title = title();
        let rules = || {
            scryer_rules::UserRulesEngine::build(&[scryer_rules::UserPolicy {
                id: "added_bonus".to_string(),
                name: "added_bonus".to_string(),
                rego_source: scryer_rules::rewrite_package_declaration(
                    "import rego.v1\nscore_entry[\"added\"] := 250 if { not input.profile.main }\n",
                    "added_bonus",
                ),
                origin: scryer_rules::PolicyOrigin::User,
                applied_facets: vec!["movie".to_string()],
            }])
            .expect("rule builds")
        };
        let main = context(&title, rules());
        let added = context(&title, rules()).for_profile_slot(added_key());
        assert!(!added.view(CoverageSizeBasis::default(), false).profile_main);
        assert_ne!(memo_key(&main), memo_key(&added));

        let file = file(0, RELEASES[0].0, RELEASES[0].1);
        let main_bar = incumbent_facts(&file, &main, CoverageSizeBasis::default(), &[]);
        let added_bar = incumbent_facts(&file, &added, CoverageSizeBasis::default(), &[]);
        assert_eq!(added_bar.score, main_bar.score + 250);
    }
}

/// The releases the title already keeps as files under another quality
/// profile, as holds: the same release is never fetched a second time for
/// this one. A file names its release by the release it was grabbed as, and
/// by its scene name when that differs.
pub(crate) fn other_profile_file_holds(
    files: &[crate::TitleMediaFile],
    profile_slot: &scryer_domain::ProfileSlot,
) -> Vec<crate::admission::QueuedRelease> {
    let mut holds: Vec<crate::admission::QueuedRelease> = Vec::new();
    let mut held_keys = std::collections::HashSet::new();
    for file in files
        .iter()
        .filter(|file| &file.profile_slot != profile_slot)
    {
        for name in [
            file.grabbed_release_title.as_deref(),
            file.scene_name.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        {
            let Some(key) = crate::admission::release_key(name) else {
                continue;
            };
            if !held_keys.insert(key) {
                continue;
            }
            let release_key = Some(key);
            holds.push(crate::admission::QueuedRelease {
                held_for_profile: Some(file.profile_slot.clone()),
                missing_history: false,
                blocks_submission: false,
                history_cutoff_reached: false,
                release_group: None,
                covers: Vec::new(),
                tier_index: None,
                revision: 0,
                score: 0,
                language: Default::default(),
                release_key,
                title: name.to_string(),
            });
        }
    }
    holds
}
