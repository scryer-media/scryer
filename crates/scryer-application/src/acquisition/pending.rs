use super::*;
use crate::acquisition_decision_helpers::is_download_submit_unavailable_error;
use crate::domain_events::{DomainEventActor, new_title_domain_event, title_context_snapshot};
use chrono::{Duration, Utc};
use scryer_domain::{DomainEventPayload, ReleaseGrabbedEventData};
use tracing::{info, warn};

use crate::acquisition::seed_goals::ReleaseSeedMinimums;
use crate::acquisition::submission::{
    CanonicalDownloadSubmissionIntent, CanonicalDownloadSubmissionOutcome, GrabTrigger,
    record_grab_submission_outcome,
};
use crate::delay_profile::DelayProfile;
use crate::quality::release_listing::ReleaseListingSnapshot;
use crate::types::{
    PendingRelease, PendingReleaseObservation, PendingReleaseRole, PendingReleaseStatus,
};
use std::collections::HashSet;

mod standby;
pub use standby::StandbyReason;

#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum PendingGrabOutcome {
    Grabbed {
        scope: SubmissionScope,
        /// The client job holding the release: a new one, or the existing job
        /// the submission reused.
        job: ClientJobLocator,
    },
    /// The release remains the best choice, but its delay profile still holds
    /// it. The caller must not try a lower-ranked release.
    Parked,
    /// The indexer no longer serves this artifact. The standby walk and the
    /// delay-expiry promoter expire only that row and try the next candidate;
    /// nothing is blocklisted.
    SourceGone,
    Rejected,
    /// Admission refused the release because a release already queued or
    /// grabbed for the same scope is equal or better, or is a worse one the
    /// client is still downloading, which no automatic grab is sent beside.
    /// Nothing is wrong with the release itself: the standby walk keeps it for
    /// the queued release's failure. The delay-expiry promoter keeps it
    /// untouched while a worse release is still downloading
    /// (`QueuedItemBlocksUpgrade`), and treats an equal or better queued
    /// release (`QueuedEqualOrBetter`, `QueuedSameRelease`) as `Rejected`.
    QueueCovered {
        queued_release: String,
        reason: crate::admission::AdmissionRejectionReason,
        message: String,
    },
    Deferred,
    /// The submission was made and refused in a way that must not burn the
    /// release — an unavailable client, an ambiguous submit, a title briefly
    /// locked by a location operation. The release is kept exactly as for
    /// `Deferred`; the refusal is reported separately because, unlike a
    /// deferral that never reached a download client, it is a failed
    /// submission that an acquisition job's accounting has to count.
    SubmitRefused(RefusedSubmission),
    /// The indexer's monthly limit refused the grab before anything was sent.
    /// That is no verdict on the release and no failed submission: the row is
    /// kept as it was, and the caller moves on to a release from another
    /// indexer, leaving this indexer's rows alone for the rest of its pass.
    IndexerLimitRefused,
}

/// The read-only half of promoting a pending release: every check up to and
/// including admission, none of which writes. A caller that has to claim the
/// row before acting can judge first and claim only when the answer calls for
/// a write.
pub(crate) enum PendingJudgement {
    /// Settled without submitting anything.
    Decided(PendingGrabOutcome),
    /// Admitted: grabbing it is the next step. Boxed: the admitted title
    /// dwarfs a decided outcome.
    Admitted(Box<AdmittedPendingRelease>),
}

/// What the grab half needs from a judgement that admitted the release.
pub(crate) struct AdmittedPendingRelease {
    scoring: scryer_domain::GrabScoringSnapshot,
    title: Title,
    pending_scope: SubmissionScope,
    candidate_score: i32,
    incumbent_best_score: Option<i32>,
}

#[cfg(test)]
impl AdmittedPendingRelease {
    pub(crate) fn scoring(&self) -> &scryer_domain::GrabScoringSnapshot {
        &self.scoring
    }
}

/// A submission refused without burning its release, reduced to what failure
/// accounting and refusal logging read (the error itself is not `Clone`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RefusedSubmission {
    /// The refusal was a retryable download-submission failure: the download
    /// client was unavailable, as a mapped client that is globally disabled is.
    pub(crate) submit_unavailable: bool,
}

/// Which path is promoting a pending release.
///
/// The two are not interchangeable: the automatic path re-judges the release
/// against current policy before grabbing it, while an operator's explicit
/// grab-now has already overruled that verdict. Sonarr draws the same line — its
/// RSS sync re-runs every specification over the pending list, and its manual
/// grab runs none.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum PendingGrabTrigger {
    Automatic,
    /// An operator search retains automatic eligibility and delay policy,
    /// but bypasses the missing-download history guard.
    InteractiveSearch,
    Operator,
    /// Explicit saved-candidate override; the caller holds the submission guard.
    StandbyOperator,
}

/// Whether a `waiting` row is the delay lane's claim on its scope.
///
/// A row parked because its download client refused it — the RSS lane keeps a
/// refused promotion as `waiting` under `download_client_unavailable` so the
/// release survives until the client returns — is not a delay decision:
/// nothing is going to promote it on a timer, and the only way to learn
/// whether the client is back is to submit again. A title walk that treats
/// such a row as "already claimed" never submits, never records the refusal,
/// and reports a job COMPLETED with nothing grabbed and nothing failed. The
/// walk must instead run the scope as if the row were not there: the
/// submission either succeeds or is refused and counted.
pub(crate) fn pending_release_claims_scope(release: &PendingRelease) -> bool {
    release.last_decision_code.as_deref()
        != Some(
            crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable
                .as_str(),
        )
}

/// The shortest wait before a release no download client could take is tried
/// again.
const DOWNLOAD_CLIENT_UNAVAILABLE_MIN_BACKOFF_MINUTES: i64 = 15;
/// The longest wait before a release no download client could take is tried
/// again.
const DOWNLOAD_CLIENT_UNAVAILABLE_MAX_BACKOFF_HOURS: i64 = 6;

/// When a release parked because no download client could take it is tried
/// again.
///
/// Every retry fetches the release's artifact from its indexer before the
/// client is asked, so retries are spaced out: the wait is the time since the
/// release was first seen, kept between 15 minutes and 6 hours. A release that
/// keeps being refused therefore waits about twice as long each time.
pub(crate) fn download_client_unavailable_retry_at(
    first_seen_at: chrono::DateTime<Utc>,
    now: chrono::DateTime<Utc>,
) -> chrono::DateTime<Utc> {
    let backoff = (now - first_seen_at).clamp(
        Duration::minutes(DOWNLOAD_CLIENT_UNAVAILABLE_MIN_BACKOFF_MINUTES),
        Duration::hours(DOWNLOAD_CLIENT_UNAVAILABLE_MAX_BACKOFF_HOURS),
    );
    now + backoff
}

/// The retry time of a row that was parked because no download client could
/// take it and is still waiting out that backoff; `None` for any other row.
/// Until then the row is not submitted again, so its artifact is not fetched.
pub(crate) fn pending_release_client_backoff_until(
    release: &PendingRelease,
    now: &chrono::DateTime<Utc>,
) -> Option<chrono::DateTime<Utc>> {
    let parked_for_client = release
        .last_decision_code
        .as_deref()
        .and_then(crate::acquisition_release_search::ReleaseAutoDecisionCode::parse)
        == Some(
            crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable,
        );
    if !parked_for_client {
        return None;
    }
    chrono::DateTime::parse_from_rfc3339(&release.delay_until)
        .ok()
        .map(|eligible_at| eligible_at.with_timezone(&Utc))
        .filter(|eligible_at| eligible_at > now)
}

/// The pending lane's numbering translation. The parked release's posted date
/// is the reference date, exactly as the RSS and search lanes read theirs, so a
/// community reading that is also a valid literal one can be corroborated by
/// when the release went up.
pub(crate) fn translate_pending_release_numbering(
    bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    title: &scryer_domain::Title,
    catalog_episodes: &[scryer_domain::Episode],
    parsed: &mut crate::ParsedReleaseMetadata,
    published_at: Option<&str>,
) -> crate::anime_numbering::NumberingResolution {
    crate::anime_numbering::translate_release_numbering(
        bridge,
        title,
        catalog_episodes,
        parsed,
        published_at
            .and_then(crate::quality_profile::parse_published_at)
            .map(|published| published.date_naive()),
    )
}

impl AppUseCase {
    /// Load delay profiles from settings.
    pub(crate) async fn load_delay_profiles(&self) -> Vec<DelayProfile> {
        match self.delay_profiles().await {
            Ok(profiles) => profiles,
            Err(error) => {
                warn!(error = %error, "failed to load delay profile catalog");
                vec![]
            }
        }
    }

    /// Insert a pending release when a delay profile holds back a grab.
    #[expect(
        clippy::too_many_arguments,
        reason = "pending-release orchestration persists the full delayed grab context explicitly"
    )]
    #[cfg(test)]
    pub(crate) async fn insert_pending_release(
        &self,
        wanted: &AcquisitionScopeState,
        title: &scryer_domain::Title,
        release_title: &str,
        release_url: Option<&str>,
        source_kind: Option<DownloadSourceKind>,
        release_size_bytes: Option<i64>,
        release_score: i32,
        scoring_log_json: Option<String>,
        indexer_source: Option<&str>,
        indexer_id: Option<&str>,
        release_guid: Option<&str>,
        delay_minutes: i64,
        source_password: Option<&str>,
        published_at: Option<&str>,
        info_hash: Option<&str>,
        seed_minimums: ReleaseSeedMinimums,
        seeders: Option<i64>,
    ) {
        let now = Utc::now();
        let delay_until = now + Duration::minutes(delay_minutes);

        let pending = PendingRelease {
            http_release: None,
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: release_title.to_string(),
            release_url: release_url.map(str::to_string),
            source_kind,
            release_size_bytes,
            release_score,
            scoring_log_json,
            indexer_source: indexer_source.map(str::to_string),
            indexer_id: indexer_id.map(str::to_string),
            release_guid: release_guid.map(str::to_string),
            added_at: now.to_rfc3339(),
            last_observed_at: now.to_rfc3339(),
            delay_until: delay_until.to_rfc3339(),
            status: PendingReleaseStatus::Waiting,
            grabbed_at: None,
            source_password: crate::normalize_release_password(source_password),
            published_at: published_at.map(str::to_string),
            info_hash: info_hash.map(str::to_string),
            seed_minimums,
            seeders,
            release_identity: String::new(),
            coverage_identity: String::new(),
            role: PendingReleaseRole::Primary,
            last_decision_code: None,
            release_age_unknown: false,
            // Test-only helper built from loose fields: no listing in hand.
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };

        match self
            .services
            .workflow
            .pending_releases
            .insert_pending_release(&pending)
            .await
        {
            Ok(_) => {
                info!(
                    title = title.name.as_str(),
                    release = release_title,
                    score = release_score,
                    delay_until = %delay_until,
                    "pending release: held for delay profile"
                );
            }
            Err(e) => {
                warn!(
                    error = %e,
                    title = title.name.as_str(),
                    release = release_title,
                    "pending release: failed to insert"
                );
            }
        }
    }

    /// Persist an explicitly derived indexer observation. This path preserves
    /// the caller's eligibility instant and identity facts verbatim.
    pub(crate) async fn insert_pending_release_observation(
        &self,
        pending: &PendingRelease,
        observation: &PendingReleaseObservation,
    ) -> AppResult<String> {
        self.services
            .workflow
            .pending_releases
            .insert_pending_release_observation(pending, observation)
            .await
    }

    /// Order one scope's expired pending releases best-first, on facts derived
    /// now rather than remembered from when they were parked.
    ///
    /// The key is `RankHead`'s: refused releases last, then the profile's
    /// decision order (tier, revision and the audio language steps it lists),
    /// then score, with size fit breaking otherwise equal search preferences.
    /// The admission ladder remains unchanged. A scope whose title
    /// or profile cannot be resolved keeps the stored order: an unorderable
    /// group is still worth trying, and the gate refuses whatever it should.
    pub(crate) async fn order_expired_releases_by_rank(
        &self,
        wanted: &AcquisitionScopeState,
        releases: &mut [PendingRelease],
        now: chrono::DateTime<Utc>,
    ) {
        if releases.len() < 2 {
            return;
        }
        let Ok(Some(title)) = self
            .services
            .catalog
            .titles
            .get_by_id(&wanted.title_id)
            .await
        else {
            releases.sort_by_key(|release| std::cmp::Reverse(release.release_score));
            return;
        };
        // The rows rank under the profile they wait for.
        let Ok(profile) = self
            .resolve_quality_profile_for_title_in_slot(&title, None, &wanted.profile_slot)
            .await
        else {
            releases.sort_by_key(|release| std::cmp::Reverse(release.release_score));
            return;
        };
        let context = self
            .resolve_canonical_scoring_context(&title, &profile)
            .await
            .for_profile_slot(wanted.profile_slot.clone());
        let catalog_episodes = self
            .services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await
            .unwrap_or_default();
        let catalog_collections = self
            .services
            .catalog
            .shows
            .list_collections_for_title(&title.id)
            .await
            .unwrap_or_default();

        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        let dl_snapshot = super::acquisition_workflow::DownloadClientSnapshot::fetch(self).await;
        let mut keys: std::collections::HashMap<String, crate::acquisition::scoring::RankHeadKey> =
            std::collections::HashMap::with_capacity(releases.len());
        for release in releases.iter() {
            let facts = crate::quality::canonical_context::score_parked_release_title(
                &title,
                &release.release_title,
                release.release_size_bytes,
                Some(crate::canonical_scoring::ListingFacts::parked(release, now)),
                &catalog_episodes,
                &catalog_collections,
                &context,
            );
            let scope = facts
                .coverage
                .submission_scope_or(&wanted.submission_scope());
            let admission = self
                .admission_subject_for_scope_with_reads(
                    &title,
                    &scope,
                    &context,
                    facts.size_basis.total_runtime_minutes,
                    crate::quality::canonical_context::SubjectIntent::Grab,
                    &reads,
                )
                .await;
            let Ok(queued) = self
                .pending_queued_releases(
                    &title,
                    &scope,
                    &context,
                    &reads,
                    &dl_snapshot,
                    &catalog_episodes,
                    &catalog_collections,
                    true,
                )
                .await
            else {
                return;
            };
            let admission = admission.with_queued(queued);
            let candidate = crate::admission::CandidateFacts::new(
                facts.tier_index,
                facts.revision,
                facts.score,
            )
            .with_profile_policy(facts.release_group.as_deref(), &profile.criteria)
            .with_language(facts.language);
            let revision_preference = crate::admission::revision_preference(candidate, &admission);
            let rank = crate::acquisition::scoring::RankHead {
                blocked: !facts.allowed,
                side: candidate.facts().side,
                negated_revision: revision_preference.saturating_neg(),
                negated_score: facts.score.saturating_neg(),
                size_fit_penalty: facts.size_fit_penalty,
                pipeline: profile.criteria.decision_pipeline,
            };
            keys.insert(release.id.clone(), rank.key());
        }
        releases.sort_by(|left, right| {
            keys.get(&left.id)
                .cmp(&keys.get(&right.id))
                .then_with(|| left.id.cmp(&right.id))
        });
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "uses the caller's batched catalog and queue snapshots"
    )]
    async fn pending_queued_releases(
        &self,
        title: &Title,
        scope: &SubmissionScope,
        context: &crate::quality::canonical_context::ResolvedScoringContext,
        reads: &crate::acquisition::title_reads::TitleCatalogReads,
        dl_snapshot: &crate::acquisition_workflow::DownloadClientSnapshot,
        catalog_episodes: &[scryer_domain::Episode],
        catalog_collections: &[scryer_domain::Collection],
        include_recent_missing: bool,
    ) -> AppResult<Vec<crate::admission::QueuedRelease>> {
        // D18: whatever is already downloading for this scope is a
        // pseudo-incumbent. A parked release has no submission of its own yet,
        // so nothing here can self-block.
        let mut queued = Vec::new();
        if !dl_snapshot.queue_listing_failed() {
            let submissions = self
                .services
                .workflow
                .download_submissions
                .list_for_title(&title.id)
                .await
                .unwrap_or_default();
            if !submissions.is_empty() {
                let identities = submissions
                    .iter()
                    .map(crate::contracts::ClientJobLocator::from_submission)
                    .collect::<Vec<_>>();
                let tracked_states = self
                    .services
                    .workflow
                    .download_submissions
                    .list_identity_tracked_states_for_client_items(&identities)
                    .await
                    .unwrap_or_default()
                    .into_iter()
                    .filter_map(|(identity, state)| {
                        scryer_domain::TrackedDownloadState::from_str_opt(&state)
                            .map(|state| (identity, state))
                    })
                    .collect();
                let membership = self
                    .scope_membership_for_with_reads(title, scope, reads)
                    .await;
                queued = self
                    .queued_releases_for_scope(
                        title,
                        &membership.view(),
                        context,
                        &submissions,
                        &tracked_states,
                        dl_snapshot,
                        catalog_episodes,
                        catalog_collections,
                    )
                    .await;
            }
        }
        // The ledger's recorded grab claims the scope even when the client
        // shows nothing for it this pass.
        let membership = self
            .scope_membership_for_with_reads(title, scope, reads)
            .await;
        self.queued_releases_with_grabbed_claims_with_reads(
            queued,
            title,
            &membership.view(),
            context,
            crate::quality::canonical_context::ReleaseCoverageCatalog {
                episodes: catalog_episodes,
                collections: catalog_collections,
            },
            include_recent_missing,
            reads,
        )
        .await
    }

    /// Park the best candidate of a scope for human review: the
    /// auto path rejected it as `ambiguous_identity`, so it is neither grabbed
    /// nor silently dropped. The row carries no delay semantics — the expiry
    /// processor only reads `waiting` rows — and is resolved by the existing
    /// grab-now / dismiss actions on the pending-releases view.
    ///
    /// Idempotent per scope: an already-parked row for the same wanted item
    /// short-circuits, so repeated cycles do not pile up review rows.
    pub(crate) async fn park_pending_release_for_review(
        &self,
        wanted: &AcquisitionScopeState,
        title: &scryer_domain::Title,
        candidate: &IndexerSearchResult,
        release_score: i32,
        scoring_log_json: Option<String>,
        now: DateTime<Utc>,
    ) {
        let existing = self
            .services
            .workflow
            .pending_releases
            .list_pending_releases_for_title(&title.id)
            .await
            .unwrap_or_default();
        // One review row per TITLE, not per wanted item: identity ambiguity is
        // a title-level condition, and a 24-episode ambiguous season must not
        // flood the review queue with 24 identical rows.
        if existing
            .iter()
            .any(|release| release.status == PendingReleaseStatus::NeedsReview)
        {
            return;
        }

        let canonical_source = candidate.canonical_download_source();
        let pending = PendingRelease {
            http_release: candidate.http.clone(),
            id: Id::new().0,
            wanted_item_id: wanted.id.clone(),
            title_id: title.id.clone(),
            release_title: candidate.title.clone(),
            release_url: canonical_source.as_ref().map(|(source, _)| source.clone()),
            source_kind: canonical_source
                .as_ref()
                .map(|(_, kind)| *kind)
                .or(candidate.source_kind),
            release_size_bytes: candidate.size_bytes,
            release_score,
            scoring_log_json,
            indexer_source: Some(candidate.source.clone()),
            indexer_id: candidate.indexer_id.clone(),
            release_guid: candidate.guid.clone(),
            added_at: now.to_rfc3339(),
            last_observed_at: now.to_rfc3339(),
            // No timer applies; the column is NOT NULL, so the parked row simply
            // records when review was requested.
            delay_until: now.to_rfc3339(),
            status: PendingReleaseStatus::NeedsReview,
            grabbed_at: None,
            source_password: crate::normalize_release_password(candidate.password_hint.as_deref()),
            published_at: candidate.published_at.clone(),
            info_hash: candidate
                .extra
                .get("info_hash")
                .and_then(|value| value.as_str())
                .map(str::to_string),
            seed_minimums: ReleaseSeedMinimums::from_release_extra(&candidate.extra),
            // Same map the admission gate read when the candidate was offered,
            // so promotion can re-judge the swarm against the current threshold.
            seeders: crate::acquisition::seed_goals::seeders_from_extra(&candidate.extra),
            release_identity: String::new(),
            coverage_identity: String::new(),
            role: PendingReleaseRole::Primary,
            // Every caller parks for exactly one reason, so the row names it and
            // the Pending view can say why the release is waiting on a human.
            last_decision_code: Some(
                crate::acquisition_release_search::ReleaseAutoDecisionCode::AmbiguousIdentity
                    .as_str()
                    .to_string(),
            ),
            release_age_unknown: false,
            release_listing_json: ReleaseListingSnapshot::json_for_candidate(candidate, now),
            profile_slot: wanted.profile_slot.clone(),
        };

        match self
            .services
            .workflow
            .pending_releases
            .insert_pending_release(&pending)
            .await
        {
            Ok(_) => info!(
                title = title.name.as_str(),
                release = candidate.title.as_str(),
                score = release_score,
                "pending release: parked for review — canonical title is ambiguous"
            ),
            Err(error) => warn!(
                error = %error,
                title = title.name.as_str(),
                release = candidate.title.as_str(),
                "pending release: failed to park ambiguous-identity candidate"
            ),
        }
    }

    /// Process pending releases whose delay has expired.
    /// Called periodically from the acquisition poller.
    pub async fn process_expired_pending_releases(&self) -> AppResult<u32> {
        let now = self.runtime.environment.now();
        let now_str = now.to_rfc3339();

        let expired = self
            .services
            .workflow
            .pending_releases
            .list_expired_pending_releases(&now_str)
            .await?;

        if expired.is_empty() {
            return Ok(0);
        }

        // Group by wanted_item_id — pick the highest score per group
        let mut by_wanted: std::collections::HashMap<String, Vec<PendingRelease>> =
            std::collections::HashMap::new();
        for pr in expired {
            by_wanted
                .entry(pr.wanted_item_id.clone())
                .or_default()
                .push(pr);
        }

        let mut grabbed_count = 0u32;
        // Indexers whose monthly limit refused a grab in this pass. Their
        // remaining rows are left pending and untried until a later pass.
        let mut limit_refused_indexers: HashSet<String> = HashSet::new();

        for (wanted_item_id, mut releases) in by_wanted {
            let Some(wanted) = self
                .services
                .workflow
                .acquisition_scope_states
                .get_acquisition_scope_state_by_id(&wanted_item_id)
                .await?
            else {
                // Wanted item gone — mark all as expired
                for pr in &releases {
                    let _ = self
                        .services
                        .workflow
                        .pending_releases
                        .expire_pending_release(
                            &pr.id,
                            crate::RecordedReleaseDecisionCode::WantedItemMissing.as_str(),
                        )
                        .await;
                }
                continue;
            };

            // Skip if already grabbed or completed
            if wanted.status == AcquisitionScopeStatus::Grabbed
                || wanted.status == AcquisitionScopeStatus::Completed
            {
                // A successful grab retires only freshly judged lower-or-equal
                // overlaps. Keep unresolved candidates here; a higher-quality
                // fallback remains eligible for a later upgrade.
                continue;
            }

            // **Which release gets grabbed is a decision, so it is made on
            // freshly-derived facts** (D13/D20, BL3). The stored
            // `release_score` is what the release scored when it was parked —
            // under whatever profile, persona and rule packs were live then,
            // and on the pre-Chunk-1 scale for anything parked before the
            // upgrade — and it does not carry the tier at all, so ordering by
            // it grabbed a 720p release at a stale 900 ahead of a 2160p one at
            // 400 and marked the 2160p `Superseded` without ever scoring it.
            //
            // Ordered by the search rank's own key, which is the same ladder
            // admission compares on, then size fit breaks equal preferences.
            self.order_expired_releases_by_rank(&wanted, &mut releases, now)
                .await;

            // Try to grab the best release
            let mut grabbed = false;
            for pr in &releases {
                if pr
                    .indexer_id
                    .as_deref()
                    .is_some_and(|id| limit_refused_indexers.contains(id))
                {
                    continue;
                }
                // Already known to be at its limit: left pending with no
                // attempt and no status write.
                if let Some(indexer_id) = pr.indexer_id.as_ref()
                    && self.indexer_monthly_grab_refused_now(Some(indexer_id))
                {
                    limit_refused_indexers.insert(indexer_id.clone());
                    continue;
                }
                match self
                    .try_grab_pending_release(
                        &wanted,
                        pr,
                        &now,
                        PendingGrabTrigger::Automatic,
                        &DomainEventActor::system(),
                    )
                    .await
                {
                    Ok(PendingGrabOutcome::IndexerLimitRefused) => {
                        // Kept pending, untouched; a release from another
                        // indexer may still be grabbed below.
                        if let Some(indexer_id) = pr.indexer_id.as_ref() {
                            limit_refused_indexers.insert(indexer_id.clone());
                        }
                    }
                    Ok(PendingGrabOutcome::Grabbed { .. }) => {
                        // Mark this one as grabbed
                        let _ = self
                            .services
                            .workflow
                            .pending_releases
                            .update_pending_release_status(
                                &pr.id,
                                PendingReleaseStatus::Grabbed,
                                Some(&now.to_rfc3339()),
                            )
                            .await;
                        grabbed = true;
                        grabbed_count += 1;
                        break;
                    }
                    Ok(PendingGrabOutcome::QueueCovered {
                        reason:
                            crate::admission::AdmissionRejectionReason::QueuedItemBlocksUpgrade {
                                ..
                            },
                        ..
                    }) => {
                        // A worse release is still downloading for the scope.
                        // That is no verdict on this one: it waits for the
                        // download to settle, untouched, like a deferral.
                        info!(
                            release = pr.release_title.as_str(),
                            "pending release: a queued download still blocks the upgrade, keeping release pending"
                        );
                        break;
                    }
                    Ok(PendingGrabOutcome::Rejected | PendingGrabOutcome::QueueCovered { .. }) => {
                        // This release couldn't be grabbed (blocklisted, etc) — try next
                        let _ = self
                            .services
                            .workflow
                            .pending_releases
                            .expire_pending_release(
                                &pr.id,
                                crate::RecordedReleaseDecisionCode::PendingReleaseRejected.as_str(),
                            )
                            .await;
                    }
                    Ok(PendingGrabOutcome::SubmitRefused(RefusedSubmission {
                        submit_unavailable: true,
                    })) => {
                        // Each retry fetches the artifact again, so the row
                        // waits out a backoff instead of coming due next tick.
                        let retry_at = download_client_unavailable_retry_at(
                            crate::quality_profile::parse_published_at(&pr.added_at).unwrap_or(now),
                            now,
                        );
                        info!(
                            release = pr.release_title.as_str(),
                            retry_at = %retry_at,
                            "pending release: download client unavailable, keeping release pending"
                        );
                        if let Err(error) = self
                            .services
                            .workflow
                            .pending_releases
                            .defer_waiting_pending_release(
                                &pr.id,
                                &retry_at.to_rfc3339(),
                                crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadClientUnavailable
                                    .as_str(),
                            )
                            .await
                        {
                            warn!(
                                error = %error,
                                release = pr.release_title.as_str(),
                                "pending release: failed to record download client backoff"
                            );
                        }
                        break;
                    }
                    Ok(PendingGrabOutcome::Deferred | PendingGrabOutcome::SubmitRefused(_)) => {
                        info!(
                            release = pr.release_title.as_str(),
                            "pending release: download client unavailable, keeping release pending"
                        );
                        break;
                    }
                    Ok(PendingGrabOutcome::SourceGone) => {
                        // Not blocklisted, but the indexer will not serve it
                        // again: retire the row and try the next one.
                        info!(
                            release = pr.release_title.as_str(),
                            "pending release: download source is gone, expiring it"
                        );
                        let _ = self
                            .services
                            .workflow
                            .pending_releases
                            .expire_pending_release(
                                &pr.id,
                                crate::acquisition_release_search::ReleaseAutoDecisionCode::DownloadSourceGone
                                    .as_str(),
                            )
                            .await;
                    }
                    Ok(PendingGrabOutcome::Parked) => {
                        info!(
                            release = pr.release_title.as_str(),
                            "pending release: delay profile still holds the best release"
                        );
                        break;
                    }
                    Err(e) => {
                        warn!(
                            error = %e,
                            release = pr.release_title.as_str(),
                            "pending release: grab attempt failed"
                        );
                        let _ = self
                            .services
                            .workflow
                            .pending_releases
                            .expire_pending_release(
                                &pr.id,
                                crate::RecordedReleaseDecisionCode::PendingReleaseProcessingError
                                    .as_str(),
                            )
                            .await;
                    }
                }
            }

            if !grabbed {
                info!(
                    wanted_item_id = wanted_item_id.as_str(),
                    "pending release: no viable release to grab after delay expired"
                );
            }
        }

        Ok(grabbed_count)
    }

    /// List all pending releases that are waiting to be grabbed.
    pub async fn list_pending_releases(&self, actor: &User) -> AppResult<Vec<PendingRelease>> {
        let authorized_library_ids = self
            .require_privileged_library_ids(actor, None)
            .await?
            .into_iter()
            .collect::<HashSet<_>>();

        let releases = self
            .services
            .workflow
            .pending_releases
            .list_waiting_pending_releases()
            .await?;
        let mut allowed = Vec::with_capacity(releases.len());
        for release in releases {
            let Some(title) = self
                .services
                .catalog
                .titles
                .get_by_id(&release.title_id)
                .await?
            else {
                continue;
            };
            if authorized_library_ids.contains(&title.library_id) {
                allowed.push(release);
            }
        }
        Ok(allowed)
    }

    /// Paged, storage-side counterpart to [`Self::list_pending_releases`]. The
    /// `waiting` base set, the optional `title_id` / `wanted_item_id` / `statuses`
    /// filters, library authorization, ordering, limit/offset, and the total
    /// count are all resolved in SQL. Returns `(page, total_matching)`.
    pub async fn list_pending_releases_page(
        &self,
        actor: &User,
        title_id: Option<String>,
        wanted_item_id: Option<String>,
        statuses: Vec<PendingReleaseStatus>,
        limit: i64,
        offset: i64,
    ) -> AppResult<(Vec<PendingRelease>, i64)> {
        let authorized_library_ids = self.require_privileged_library_ids(actor, None).await?;
        let sort = if wanted_item_id.is_some()
            && !statuses.is_empty()
            && statuses
                .iter()
                .all(|status| *status == PendingReleaseStatus::Standby)
        {
            PendingReleasePageSort::ReleaseScoreDesc
        } else {
            PendingReleasePageSort::DelayUntilAsc
        };
        let query = PendingReleasesPageQuery {
            library_ids: authorized_library_ids,
            title_id,
            wanted_item_id,
            statuses: statuses
                .into_iter()
                .map(|status| status.as_str().to_string())
                .collect(),
            limit,
            offset,
            sort,
        };
        self.services
            .workflow
            .pending_releases
            .list_pending_releases_page(query)
            .await
    }

    pub async fn get_pending_release(
        &self,
        actor: &User,
        id: &str,
    ) -> AppResult<Option<PendingRelease>> {
        let release = self
            .services
            .workflow
            .pending_releases
            .get_pending_release(id)
            .await?;
        if let Some(release) = release.as_ref() {
            let title = self
                .services
                .catalog
                .titles
                .get_by_id(&release.title_id)
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::catalog::TITLE_NOT_FOUND,
                        format!("title {}", release.title_id),
                    )
                })?;
            self.require_privileged_library_access(actor, &title.library_id)
                .await?;
        }
        Ok(release)
    }

    /// Require privileged access to the library owning `wanted_item_id`, resolving the
    /// library from the wanted item (falling back to its title). Shared by the
    /// per-wanted-item pending-release reads.
    async fn require_wanted_item_view(&self, actor: &User, wanted_item_id: &str) -> AppResult<()> {
        let wanted = self
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id(wanted_item_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::acquisition::WANTED_ITEM_NOT_FOUND,
                    format!("wanted item {wanted_item_id}"),
                )
            })?;
        let library_id = if let Some(library_id) = wanted.library_id.as_deref() {
            library_id.to_string()
        } else {
            self.services
                .catalog
                .titles
                .get_by_id(&wanted.title_id)
                .await?
                .map(|title| title.library_id)
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::catalog::TITLE_NOT_FOUND,
                        format!("title {}", wanted.title_id),
                    )
                })?
        };
        self.require_privileged_library_access(actor, &library_id)
            .await
    }

    pub async fn list_pending_releases_for_wanted_item(
        &self,
        actor: &User,
        wanted_item_id: &str,
    ) -> AppResult<Vec<PendingRelease>> {
        self.require_wanted_item_view(actor, wanted_item_id).await?;
        self.services
            .workflow
            .pending_releases
            .list_pending_releases_for_wanted_item(wanted_item_id)
            .await
    }

    /// Paged, storage-side counterpart to
    /// [`Self::list_pending_releases_for_wanted_item`]. Authorization is scoped to
    /// the single wanted item, so no library filter is pushed to the query.
    pub async fn list_pending_releases_for_wanted_item_page(
        &self,
        actor: &User,
        wanted_item_id: &str,
        limit: i64,
        offset: i64,
    ) -> AppResult<(Vec<PendingRelease>, i64)> {
        self.require_wanted_item_view(actor, wanted_item_id).await?;
        let query = PendingReleasesPageQuery {
            library_ids: Vec::new(),
            title_id: None,
            wanted_item_id: Some(wanted_item_id.to_string()),
            statuses: Vec::new(),
            limit,
            offset,
            sort: PendingReleasePageSort::ReleaseScoreDesc,
        };
        self.services
            .workflow
            .pending_releases
            .list_pending_releases_page(query)
            .await
    }

    /// Force-grab a pending release immediately, ignoring the delay.
    pub async fn force_grab_pending_release(&self, actor: &User, id: &str) -> AppResult<bool> {
        let pr = self
            .services
            .workflow
            .pending_releases
            .get_pending_release(id)
            .await?;
        let Some(pr) = pr else {
            return Err(AppError::Repository(format!(
                "pending release {id} not found"
            )));
        };
        if !pr.status.is_open_for_review() {
            return Err(AppError::Repository(format!(
                "pending release {id} is not in waiting status"
            )));
        }
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&pr.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {}", pr.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let now = Utc::now();
        let wanted = self
            .services
            .workflow
            .acquisition_scope_states
            .get_acquisition_scope_state_by_id(&pr.wanted_item_id)
            .await?
            .ok_or_else(|| {
                AppError::Repository(format!("wanted item {} not found", pr.wanted_item_id))
            })?;
        let trigger = PendingGrabTrigger::Operator;
        let outcome = match self
            .judge_pending_release_for_title(&wanted, &pr, &now, trigger, Some(title))
            .await?
        {
            PendingJudgement::Decided(outcome) => outcome,
            PendingJudgement::Admitted(admitted) => {
                self.grab_admitted_pending_release(
                    &wanted,
                    &pr,
                    &now,
                    trigger,
                    *admitted,
                    &DomainEventActor::system(),
                )
                .await?
            }
        };
        Ok(matches!(outcome, PendingGrabOutcome::Grabbed { .. }))
    }

    /// Dismiss a pending release (set status to dismissed).
    pub async fn dismiss_pending_release(&self, actor: &User, id: &str) -> AppResult<bool> {
        let pr = self
            .services
            .workflow
            .pending_releases
            .get_pending_release(id)
            .await?;
        let Some(pr) = pr else {
            return Err(AppError::Repository(format!(
                "pending release {id} not found"
            )));
        };
        if !pr.status.is_open_for_review() {
            return Err(AppError::Repository(format!(
                "pending release {id} is not in waiting status"
            )));
        }
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&pr.title_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::error_reasons::catalog::TITLE_NOT_FOUND,
                    format!("title {}", pr.title_id),
                )
            })?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        // Dismissing a review row is a verdict, not a deferral: burn the release
        // so the same ambiguous release cannot be re-offered and the scope
        // converges on a different candidate. The per-title
        // blocklist entry is what search-time exclusion consults (and what the
        // operator can remove); the Failed attempt is the audit record.
        if pr.status == PendingReleaseStatus::NeedsReview {
            let reason = "dismissed from review: ambiguous identity".to_string();
            let _ = self
                .services
                .workflow
                .release_attempts
                .record_release_attempt(
                    Some(title.id.clone()),
                    pr.release_url.clone(),
                    Some(pr.release_title.clone()),
                    ReleaseDownloadAttemptOutcome::Failed,
                    Some(reason.clone()),
                    crate::normalize_release_password(pr.source_password.as_deref()),
                )
                .await;
            if let Err(error) = self
                .services
                .workflow
                .blocklist_repo
                .block(&NewBlocklistEntry {
                    title_id: title.id.clone(),
                    release_name: pr.release_title.clone(),
                    indexer_id: pr.indexer_id.clone().unwrap_or_default(),
                    info_hash: pr.info_hash.clone(),
                    reason: Some(reason),
                })
                .await
            {
                warn!(
                    error = %error,
                    title_id = title.id.as_str(),
                    release = pr.release_title.as_str(),
                    "failed to persist blocklist entry for dismissed review release"
                );
            }
        }
        self.services
            .workflow
            .pending_releases
            .update_pending_release_status(id, PendingReleaseStatus::Dismissed, None)
            .await?;
        Ok(true)
    }

    /// Whether this release's route names one specific download client.
    ///
    /// A pinned route is an indexer-to-client mapping: the operator said *this*
    /// indexer's grabs go to *that* client, so there is no fallback to pick and
    /// no blind double-submit to protect against — an unreadable queue cannot
    /// hide a second client that already has the release. Sonarr treats a fresh
    /// search grab the same way (`DownloadService` only block-filters when it is
    /// re-processing pending releases), and letting the grab reach the router
    /// turns an invisible "keeping release pending" into a recorded attempt the
    /// operator can read.
    pub(crate) async fn release_route_is_pinned(&self, indexer_id: Option<&str>) -> bool {
        let Some(indexer_id) = indexer_id.map(str::trim).filter(|value| !value.is_empty()) else {
            return false;
        };
        self.services
            .integrations
            .indexer_configs
            .get_by_id(indexer_id)
            .await
            .ok()
            .flatten()
            .and_then(|config| config.download_client_id)
            .is_some_and(|client_id| !client_id.trim().is_empty())
    }

    /// Attempt to grab a single pending release. `initiated_by` is who the
    /// grab event is recorded against; it plays no part in the judgement.
    pub(crate) async fn try_grab_pending_release(
        &self,
        wanted: &AcquisitionScopeState,
        pr: &PendingRelease,
        now: &chrono::DateTime<Utc>,
        trigger: PendingGrabTrigger,
        initiated_by: &DomainEventActor,
    ) -> AppResult<PendingGrabOutcome> {
        match self.judge_pending_release(wanted, pr, now, trigger).await? {
            PendingJudgement::Decided(outcome) => Ok(outcome),
            PendingJudgement::Admitted(admitted) => {
                self.grab_admitted_pending_release(
                    wanted,
                    pr,
                    now,
                    trigger,
                    *admitted,
                    initiated_by,
                )
                .await
            }
        }
    }

    /// Judge a pending release against current policy without writing
    /// anything: ownership, blocklist, the client queue, swarm health,
    /// coverage, the cutoff gate and admission.
    pub(crate) async fn judge_pending_release(
        &self,
        wanted: &AcquisitionScopeState,
        pr: &PendingRelease,
        now: &chrono::DateTime<Utc>,
        trigger: PendingGrabTrigger,
    ) -> AppResult<PendingJudgement> {
        self.judge_pending_release_for_title(wanted, pr, now, trigger, None)
            .await
    }

    /// [`Self::judge_pending_release`] with the title the caller already
    /// loaded; `None` reads it here.
    async fn judge_pending_release_for_title(
        &self,
        wanted: &AcquisitionScopeState,
        pr: &PendingRelease,
        now: &chrono::DateTime<Utc>,
        trigger: PendingGrabTrigger,
        loaded_title: Option<Title>,
    ) -> AppResult<PendingJudgement> {
        if let Some(denial) = self
            .location_ownership_denial_for_title(
                &crate::location::ownership_guard::TITLE_DOWNLOAD_ENTRY,
                &pr.title_id,
            )
            .await?
        {
            if matches!(
                trigger,
                PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
            ) {
                return Err(denial.into_app_error());
            }
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
        }
        // Load title
        let title = match loaded_title {
            Some(title) => title,
            None => {
                let Some(title) = self.services.catalog.titles.get_by_id(&pr.title_id).await?
                else {
                    return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
                };
                title
            }
        };

        // Check the per-title blocklist (the single, removable exclusion source).
        let db_blocklist = self
            .load_title_release_blocklist_signatures(
                &title.id,
                [(pr.release_title.as_str(), pr.info_hash.as_deref())],
            )
            .await;

        // An operator override still honours the blocklist, like Sonarr's
        // `BlocklistSpecification` (a permanent rejection) and the operator
        // force-grab here; the operator removes the entry to override it.
        if crate::app_usecase_discovery::is_release_blocklisted(
            pr.indexer_id.as_deref(),
            &pr.release_title,
            pr.info_hash.as_deref(),
            &db_blocklist,
        ) {
            if trigger == PendingGrabTrigger::StandbyOperator {
                return Err(AppError::validation_refused(
                    crate::StandbyReason::ReleaseBlocklisted,
                    "This release is on the title's blocklist",
                ));
            }
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }

        // Check if this release is already active in the download client.
        // Without this check, the pending processor could retry a release
        // that's currently downloading (e.g. grabbed via background search
        // while this pending release was waiting).
        let dl_snapshot = super::acquisition_workflow::DownloadClientSnapshot::fetch(self).await;
        // An unreadable queue makes `is_active` answer "possibly" for every
        // release. That blind "yes" must not burn a pinned release: the pinned
        // client is the only place the release could be, and the router will
        // find out by asking it.
        let route_pinned = dl_snapshot.queue_listing_failed()
            && self.release_route_is_pinned(pr.indexer_id.as_deref()).await;
        if trigger == PendingGrabTrigger::StandbyOperator {
            // An unreadable queue is "unknown", not "active": a client that
            // cannot be read never blocks the operator's queue.
            if dl_snapshot.is_known_active(&pr.release_title) {
                return Err(AppError::validation_refused(
                    crate::StandbyReason::AlreadyActive,
                    "This release is already in the download queue",
                ));
            }
        } else if !route_pinned && dl_snapshot.is_active(&pr.release_title) {
            info!(
                release = pr.release_title.as_str(),
                "pending release: skipping, already active in download client"
            );
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }

        // Swarm health, re-judged against the threshold in force *now*. The row
        // carries the count the indexer reported when it was parked (migration
        // 0169) and the threshold may have moved since — a raised floor, a new
        // profile, a fresh Prowlarr import. A delayed grab must not land in a
        // swarm too small to finish it just because it was healthy an hour ago.
        // Same shape as Sonarr's RSS sync, which re-runs every specification
        // over the pending list against the release's originally stored seeders;
        // an unknown count stays eligible there and here.
        if !matches!(
            trigger,
            PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
        ) {
            let minimum_seeders = self
                .minimum_seeders_for_indexer(pr.indexer_id.as_deref())
                .await;
            if !crate::acquisition::seed_goals::meets_minimum_seeders(
                pr.source_kind,
                pr.indexer_id.as_deref(),
                pr.seeders,
                minimum_seeders,
            ) {
                info!(
                    release = pr.release_title.as_str(),
                    indexer_id = pr.indexer_id.as_deref().unwrap_or("unknown"),
                    seeders = ?pr.seeders,
                    minimum_seeders,
                    reason =
                        crate::acquisition_release_search::ReleaseAutoDecisionCode::MinimumSeeders
                            .as_str(),
                    "pending release: rejecting, too few seeders for this indexer's seeding profile"
                );
                return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
            }
        }

        // What the parked release actually covers, re-derived from its own title
        // against the catalog — the same derivation the search lane does.
        //
        // The anchor state row is not the answer: the RSS pack lane parks a
        // season pack against its *first monitored member's* row, so
        // `wanted.submission_scope()` reports `Episode { anchor }` and the whole
        // pack would be judged against one episode when the delay elapsed — no
        // per-member gate, no `unaired_members`, no `SeasonIncomplete`. D8's
        // "one pack gate" had a hole exactly the size of the delay lane.
        // The episode list and collections are read again by the admission
        // subject and the scope membership below; one memo serves them all.
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&title.id);
        let catalog_episodes = reads.episodes(self).await.unwrap_or_default();
        let catalog_collections = reads.collections(self).await.unwrap_or_default();
        // Resolved **once**, and the answer is the one that gets submitted (MA3).
        // The submit block used to parse and resolve coverage a second time with
        // a different parse context (an episode anchor rather than the title's
        // catalog), so a season pack whose collection did not resolve was gated
        // as a single episode and then submitted as a season pack: no per-member
        // subject, no `unaired_members`, no `SeasonIncomplete`, and a download
        // record describing something the gate never judged.
        //
        // Scoring waits for the profile below; only the coverage is needed here.
        let pending_scope_fallback = wanted.submission_scope();
        let pending_parse_context = crate::release_parser::build_release_parse_context_for_title(
            &title,
            &catalog_episodes,
            Some(title.facet.as_str()),
        );
        let mut pending_parsed = crate::release_parser::parse_release_metadata_for_target(
            &pr.release_title,
            &pending_parse_context,
        );
        // A parked release is very often parked for exactly this reason: it was
        // numbered by an order the catalog does not follow, matched nothing,
        // and sat here. Translate it into the catalog's numbering before
        // coverage and the numbering veto read it, exactly as the search and
        // RSS lanes do. Inert for every title without a stored bridge.
        let pending_numbering_bridge = self
            .services
            .catalog
            .shows
            .get_anime_numbering_bridge(&title.id)
            .await
            .unwrap_or_default();
        let pending_numbering = translate_pending_release_numbering(
            pending_numbering_bridge.as_ref(),
            &title,
            &catalog_episodes,
            &mut pending_parsed,
            pr.published_at.as_deref(),
        );
        if pending_numbering.is_ambiguous() {
            info!(
                release = pr.release_title.as_str(),
                readings = pending_numbering.ambiguity_summary().unwrap_or_default(),
                reason = crate::acquisition_release_search::ReleaseAutoDecisionCode::AnimeNumberingAmbiguous
                    .as_str(),
                "pending release: rejecting, anime numbering has several equally-good readings"
            );
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }
        if pending_parsed
            .parse_hints
            .iter()
            .any(|hint| hint == "identity:unresolved_pack_scope")
        {
            info!(
                release = pr.release_title.as_str(),
                "pending release: rejecting unresolved pack coverage"
            );
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }
        let pending_coverage = crate::acquisition_coverage::resolve_release_coverage(
            &pending_parsed,
            &catalog_episodes,
            &catalog_collections,
            None,
        );
        let pending_scope = pending_coverage.submission_scope_or(&pending_scope_fallback);

        // A parked release adopted onto an episode scope must not contradict
        // that episode's numbering. The Unknown-coverage fallback above
        // otherwise stamps a release numbered for a *different* episode (an
        // absolute-numbered anime release, most commonly) as covering the
        // wanted one, and the standby walk then burns the whole parked
        // sequence — grab, import mismatch, next — one release per pass.
        if let SubmissionScope::Episode { episode_id } = &pending_scope
            && let Some(requested) = catalog_episodes
                .iter()
                .find(|episode| &episode.id == episode_id)
            && crate::acquisition_coverage::parsed_release_contradicts_requested_episode(
                &pending_parsed,
                requested,
                scryer_domain::AbsoluteScale::for_catalog(catalog_episodes.iter()),
            )
        {
            info!(
                release = pr.release_title.as_str(),
                episode_id = episode_id.as_str(),
                reason =
                    crate::acquisition_release_search::ReleaseAutoDecisionCode::EpisodeMismatch
                        .as_str(),
                "pending release: rejecting, parsed numbering contradicts the wanted episode"
            );
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }

        let is_series_pack = pending_parsed
            .episode
            .as_ref()
            .is_some_and(|episode| episode.is_series_pack);
        let existing_files = match reads.media_files(self).await {
            Ok(files) => files
                .iter()
                .filter(|file| file.role.is_primary())
                .cloned()
                .collect::<Vec<_>>(),
            Err(error) if is_series_pack => {
                warn!(
                    title_id = title.id.as_str(),
                    error = %error,
                    "pending series pack: media ownership is unavailable; deferring retry"
                );
                return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
            }
            Err(_) => Vec::new(),
        };
        let cutoff_scope = self.cutoff_scope_for(&pending_scope).await;
        // A resolution failure defers rather than errors: the callers expire
        // parked releases on Err, and a possibly transient settings problem
        // must not permanently burn delayed or standby candidates. The profile
        // is resolved before the series-pack check so that check reads its
        // missing-share threshold from the same profile the grab scores under.
        let upgrade_context = match self
            .resolve_upgrade_context_for_scope_in_slot(
                &title,
                None,
                &existing_files,
                &cutoff_scope,
                &wanted.profile_slot,
                Some(&reads),
            )
            .await
        {
            Ok(context) => context,
            Err(error) => {
                warn!(
                    error = %error,
                    title_id = title.id.as_str(),
                    "pending release: failed to resolve quality profile; keeping release pending"
                );
                return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
            }
        };
        if is_series_pack && trigger != PendingGrabTrigger::StandbyOperator {
            // Only this profile's own files and downloads own an episode.
            let mut owned_episode_ids = existing_files
                .iter()
                .filter(|file| file.profile_slot == wanted.profile_slot)
                .filter_map(|file| file.episode_id.clone())
                .collect::<std::collections::HashSet<_>>();
            let submissions = match self
                .services
                .workflow
                .download_submissions
                .list_for_title(&title.id)
                .await
            {
                Ok(submissions) => submissions,
                Err(error) => {
                    warn!(
                        title_id = title.id.as_str(),
                        error = %error,
                        "pending series pack: submission ownership is unavailable; deferring retry"
                    );
                    return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
                }
            };
            let identities = submissions
                .iter()
                .map(crate::contracts::ClientJobLocator::from_submission)
                .collect::<Vec<_>>();
            let tracked_states = match self
                .services
                .workflow
                .download_submissions
                .list_identity_tracked_states_for_client_items(&identities)
                .await
            {
                Ok(states) => states
                    .into_iter()
                    .filter_map(|(identity, state)| {
                        scryer_domain::TrackedDownloadState::from_str_opt(&state)
                            .map(|state| (identity, state))
                    })
                    .collect(),
                Err(error) => {
                    warn!(
                        title_id = title.id.as_str(),
                        error = %error,
                        "pending series pack: tracked submission ownership is unavailable; deferring retry"
                    );
                    return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
                }
            };
            owned_episode_ids.extend(
                crate::acquisition_coverage::in_flight_series_pack_episode_ids(
                    &catalog_episodes,
                    &wanted.profile_slot,
                    &submissions,
                    &tracked_states,
                    &dl_snapshot,
                ),
            );
            if !crate::acquisition_coverage::series_pack_missing_ratio_qualifies(
                &pending_parsed,
                &catalog_episodes,
                &owned_episode_ids,
                upgrade_context
                    .thresholds
                    .min_missing_percent_for_series_pack,
            ) {
                return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
            }
        }

        // A delayed release faces the same gate as an immediate one, against what
        // is on disk now rather than what the ledger remembered when it was
        // queued — the wait is exactly when the library can have moved on.
        let scoring_context = self
            .resolve_canonical_scoring_context(&title, &upgrade_context.profile)
            .await
            .for_profile_slot(wanted.profile_slot.clone());

        // **Re-scored, not remembered** (D13/D20). The stored `release_score` was
        // written when the release was parked, under whatever profile, persona,
        // rule packs and scoring algorithm were live then — a delay profile can
        // hold a release for hours and an operator can edit a profile in the
        // meantime. Sonarr re-runs its whole decision engine over pending
        // releases on every sync; so do we, from the two facts the row keeps.
        //
        // The column stays for display and history. It is not an input.
        let facts = crate::quality::canonical_context::score_parked_release_title(
            &title,
            &pr.release_title,
            pr.release_size_bytes,
            // Not yet grabbed: aged at this pass's `now`.
            Some(crate::canonical_scoring::ListingFacts::parked(pr, *now)),
            &catalog_episodes,
            &catalog_collections,
            &scoring_context,
        );
        if !facts.allowed && trigger != PendingGrabTrigger::StandbyOperator {
            // A profile edit while the release waited now vetoes it. Expired,
            // not grabbed: there is nothing to wait for.
            info!(
                release = pr.release_title.as_str(),
                codes = ?facts.block_codes,
                "pending release: rejected by the current profile on re-scoring"
            );
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }
        let candidate_runtime_minutes = facts.size_basis.total_runtime_minutes;
        let candidate_score = facts.score;

        let mut admission = self
            .admission_subject_for_scope_with_reads(
                &title,
                &pending_scope,
                &scoring_context,
                candidate_runtime_minutes,
                crate::quality::canonical_context::SubjectIntent::Grab,
                &reads,
            )
            .await;
        if trigger == PendingGrabTrigger::StandbyOperator {
            return Ok(PendingJudgement::Admitted(Box::new(
                AdmittedPendingRelease {
                    scoring: crate::quality::grab_scoring::capture_values(
                        candidate_score,
                        &facts.scoring_log,
                        &admission,
                        "manual_override",
                        // An operator's standby grab is compared with nothing.
                        None,
                    ),
                    title,
                    pending_scope,
                    candidate_score,
                    incumbent_best_score: admission.best_score(),
                },
            )));
        }
        let queued = match self
            .pending_queued_releases(
                &title,
                &pending_scope,
                &scoring_context,
                &reads,
                &dl_snapshot,
                &catalog_episodes,
                &catalog_collections,
                trigger == PendingGrabTrigger::Automatic,
            )
            .await
        {
            Ok(queued) => queued,
            Err(error) => {
                tracing::warn!(error = %error, "pending admission history unavailable; deferring");
                return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
            }
        };
        let has_missing_history = queued.iter().any(|claim| claim.missing_history);
        admission = admission.with_queued(queued);
        let policy = crate::admission::AdmissionPolicy {
            allow_upgrades: upgrade_context.profile.criteria.allow_upgrades,
            min_delta: upgrade_context.thresholds.same_tier_min_delta,
            // Sonarr reads `UpgradeAllowed ? CutoffFormatScore : MinFormatScore`
            // here; the `else` arm is unreachable in this ladder, because a
            // no-upgrade profile returns `UpgradesDisabled` before either gate
            // consults the cutoff. So this is just the cutoff (D19).
            cutoff_score: upgrade_context.profile.criteria.cutoff_score,
            manual_override: false,
            // D18: the grab lanes, and only the grab lanes, treat in-flight
            // submissions as pseudo-incumbents.
            applies_to_queue: true,
            archival_tier_index: upgrade_context.profile.criteria.archival_tier_index(),
        };
        // Tier, revision and score all out of the one derivation, so the parked
        // release cannot be compared by facts that disagree with each other.
        let candidate_facts = crate::admission::CandidateFacts::new(
            facts.tier_index,
            facts.revision,
            candidate_score,
        )
        .with_language(facts.language)
        .with_release_title(&pr.release_title)
        .with_profile_policy(
            facts.release_group.as_deref(),
            &upgrade_context.profile.criteria,
        );
        // The same candidate-aware cutoff gate the search and RSS lanes run
        // (D15). It used to be a scope-level `if cutoff_reached { return }`
        // above the score, which meant a PROPER parked behind a delay profile
        // was thrown away when the delay elapsed. A parked release is
        // reconsidered outside an active search — Sonarr's
        // `SearchCriteria == null` — so the old-file guard binds here too.
        if let Some(code) = crate::acquisition_release_search::cutoff_refusal(
            candidate_facts,
            &admission,
            crate::acquisition_release_search::incumbent_at_cutoff(
                upgrade_context.cutoff_reached,
                &admission,
                upgrade_context.profile.criteria.cutoff_score,
                &upgrade_context.profile.criteria.decision_pipeline,
            ),
            true,
            now,
        ) {
            info!(
                release = pr.release_title.as_str(),
                decision = code.as_str(),
                "pending release: refused by the cutoff gate"
            );
            return Ok(PendingJudgement::Decided(PendingGrabOutcome::Rejected));
        }

        let verdict = crate::admission::evaluate_admission(&admission, candidate_facts, &policy);
        if let Some(rejection) = verdict.rejection() {
            // A missing grab's history is temporary. Keep saved candidates
            // available for the normal cadence after its protection expires.
            if has_missing_history {
                return Ok(PendingJudgement::Decided(PendingGrabOutcome::Deferred));
            }
            return Ok(PendingJudgement::Decided(match &rejection.reason {
                crate::admission::AdmissionRejectionReason::QueuedEqualOrBetter {
                    queued_title,
                    ..
                }
                | crate::admission::AdmissionRejectionReason::QueuedSameRelease { queued_title }
                | crate::admission::AdmissionRejectionReason::QueuedItemBlocksUpgrade {
                    queued_title,
                } => PendingGrabOutcome::QueueCovered {
                    queued_release: queued_title.clone(),
                    reason: rejection.reason.clone(),
                    message: rejection.message.clone(),
                },
                _ => PendingGrabOutcome::Rejected,
            }));
        }
        Ok(PendingJudgement::Admitted(Box::new(
            AdmittedPendingRelease {
                scoring: crate::quality::grab_scoring::capture_values(
                    candidate_score,
                    &facts.scoring_log,
                    &admission,
                    "eligible",
                    verdict.decided_by(&admission, candidate_facts),
                ),
                title,
                pending_scope,
                candidate_score,
                incumbent_best_score: admission.best_score(),
            },
        )))
    }

    /// The grab half of [`Self::try_grab_pending_release`]: the delay hold and
    /// the submission for a release its judgement admitted. A caller that
    /// judged before claiming the row calls this once the claim is held.
    pub(crate) async fn grab_admitted_pending_release(
        &self,
        wanted: &AcquisitionScopeState,
        pr: &PendingRelease,
        now: &chrono::DateTime<Utc>,
        trigger: PendingGrabTrigger,
        admitted: AdmittedPendingRelease,
        initiated_by: &DomainEventActor,
    ) -> AppResult<PendingGrabOutcome> {
        let AdmittedPendingRelease {
            mut scoring,
            title,
            pending_scope,
            candidate_score,
            incumbent_best_score,
        } = admitted;
        let source_hint = pr.release_url.clone();
        let source_kind = pr
            .source_kind
            .or_else(|| DownloadSourceKind::infer_from_hint(source_hint.as_deref()));

        // A pending row is not grandfathered into the old delay decision. The
        // row may have waited because of a different profile, and an operator
        // may lengthen that profile before the promotion or standby walk gets
        // here. Evaluate only after admission/cooldown so a held row is one
        // that would otherwise be grabbed.
        if !matches!(
            trigger,
            PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
        ) {
            let delay_profiles = self.load_delay_profiles().await;
            if let Some(delay_decision) = crate::delay_profile::grab_time_delay_decision(
                &delay_profiles,
                &title.legacy_tag_bag(),
                &title.facet,
                &title.library_id,
                source_kind,
                pr.published_at
                    .as_deref()
                    .and_then(crate::quality_profile::parse_published_at),
                candidate_score,
                crate::quality_profile::parse_published_at(&pr.added_at),
                now,
            ) && delay_decision.should_hold()
            {
                let delay_until = *now + Duration::minutes(delay_decision.effective_delay_minutes);
                if let Err(error) = self
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_delay_until(&pr.id, &delay_until.to_rfc3339())
                    .await
                {
                    warn!(
                        error = %error,
                        release = pr.release_title.as_str(),
                        "pending release: failed to extend delay; keeping current row intact"
                    );
                    return Ok(PendingGrabOutcome::Deferred);
                }
                if let Err(error) = self
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(&pr.id, PendingReleaseStatus::Waiting, None)
                    .await
                {
                    warn!(
                        error = %error,
                        release = pr.release_title.as_str(),
                        "pending release: failed to park delayed release"
                    );
                    return Ok(PendingGrabOutcome::Deferred);
                }
                crate::acquisition_workflow::record_pending_release_decision(
                    self,
                    wanted,
                    &title,
                    pr,
                    candidate_score,
                    crate::acquisition_release_search::ReleaseAutoDecisionCode::PendingDelay,
                    incumbent_best_score,
                    now,
                )
                .await;
                return Ok(PendingGrabOutcome::Parked);
            }
        }

        // Submit to download client
        let source_title = Some(pr.release_title.clone());
        let request_signature = normalize_release_selection_signature(
            source_hint.as_deref(),
            source_title.as_deref(),
            source_kind,
        );
        let source_password = crate::normalize_release_password(pr.source_password.as_deref());

        // The row stands for this submission until it resolves; its outcome
        // is written onto it below instead of beside it.
        let attempt_id = self
            .services
            .workflow
            .release_attempts
            .begin_release_attempt(
                Some(title.id.clone()),
                source_hint.clone(),
                source_title.clone(),
                source_password.clone(),
            )
            .await
            .ok()
            .flatten();

        let download_cat = self.derive_download_category(&title.facet).await;
        let is_recent = self.is_recent_for_queue_priority(
            pr.published_at
                .as_deref()
                .or(title.first_aired.as_deref())
                .or(title.digital_release_date.as_deref()),
        );

        info!(
            title = title.name.as_str(),
            release = pr.release_title.as_str(),
            score = pr.release_score,
            status = pr.status.as_str(),
            "persisted candidate: grabbing"
        );

        let download_id = scryer_domain::download_identity::DownloadId::new();

        // Season-pack detection for the seeding-goal resolver. The submission
        // scope this function derives later needs catalog lookups that only run
        // once the grab succeeds, so the pack signal comes straight off the
        // release title parse (Sonarr's `ParsedEpisodeInfo.FullSeason`).
        let is_season_pack = parse_release_metadata_for_target(
            &pr.release_title,
            &build_release_parse_context(&title, None, None, Some(title.facet.as_str())),
        )
        .episode
        .is_some_and(|episode| episode.full_season);

        let release_listing_json = ReleaseListingSnapshot::json_for_pending_release(pr, *now);
        if matches!(
            trigger,
            PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
        ) {
            scoring.decision_code = "manual_override".into();
        }
        let release_listing_json = crate::quality::grab_scoring::with_snapshot(
            release_listing_json,
            Some(scoring.clone()),
        );
        let intent = CanonicalDownloadSubmissionIntent {
            automatic: trigger == PendingGrabTrigger::Automatic,
            http_release: pr.http_release.clone(),
            request: DownloadClientAddRequest {
                http: None,
                title: title.clone(),
                search_facet: (wanted.media_type == "series_movie")
                    .then_some(scryer_domain::MediaFacet::Movie),
                // The operator's force and the saved-candidate override are
                // releases a person chose; every other trigger is Scryer's.
                purpose: if matches!(
                    trigger,
                    PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
                ) {
                    crate::DownloadSubmissionPurpose::OperatorQueued
                } else {
                    crate::DownloadSubmissionPurpose::Standard
                },
                download_id: Some(download_id),
                source_hint: source_hint.clone(),
                staged_nzb: None,
                resolved_download_artifact: None,
                source_kind,
                source_title: source_title.clone(),
                source_password: source_password.clone(),
                category: Some(download_cat),
                queue_priority: None,
                download_directory: None,
                release_title: Some(pr.release_title.clone()),
                indexer_name: pr.indexer_source.clone(),
                indexer_id: pr.indexer_id.clone(),
                info_hash_hint: pr.info_hash.clone(),
                seed_goal_ratio: None,
                seed_goal_seconds: None,
                seed_never_remove: false,
                // Captured off the release `extra` map when the row was parked
                // (migration 0165), so a delayed grab gets the same tracker
                // clamp as an immediate one. Rows parked before that migration
                // carry `None` and simply fall back to the profile's own goals.
                tracker_min_seed_ratio: pr.seed_minimums.min_seed_ratio,
                tracker_min_seed_time_minutes: pr.seed_minimums.min_seed_time_minutes,
                season_pack_seed_ratio: pr.seed_minimums.season_pack_seed_ratio,
                season_pack_seed_time_minutes: pr.seed_minimums.season_pack_seed_time_minutes,
                is_recent,
                season_pack: is_season_pack.then_some(true),
                pinned_download_client_id: None,
            },
            scope: pending_scope.clone(),
            conflict_policy: SubmissionConflictPolicy::Skip,
            request_signature: request_signature.clone(),
            source_provider_name: pr.indexer_source.clone(),
            release_size_bytes: pr.release_size_bytes,
            release_listing_json: release_listing_json.clone(),
            profile_slot: wanted.profile_slot.clone(),
        };
        let canonical_result = if trigger == PendingGrabTrigger::StandbyOperator {
            self.submit_canonical_download_locked(intent, true).await
        } else {
            self.submit_canonical_download(intent).await
        };

        let grab_indexer = self
            .grab_indexer_name(pr.indexer_id.as_deref(), pr.indexer_source.as_deref())
            .await;
        record_grab_submission_outcome(
            GrabTrigger::Pending,
            &title.facet,
            grab_indexer.as_deref(),
            &canonical_result,
        );

        let canonical_submission = match canonical_result {
            Ok(CanonicalDownloadSubmissionOutcome::Accepted(submission)) => Ok(submission),
            Ok(
                CanonicalDownloadSubmissionOutcome::Conflict(_)
                | CanonicalDownloadSubmissionOutcome::Deferred,
            ) => {
                return Ok(PendingGrabOutcome::Deferred);
            }
            Ok(CanonicalDownloadSubmissionOutcome::HeldForOtherProfile) => {
                // Another quality profile is downloading this release; that
                // is not this profile's grab, so the row moves on.
                crate::acquisition_workflow::record_pending_release_decision(
                    self,
                    wanted,
                    &title,
                    pr,
                    candidate_score,
                    crate::acquisition_release_search::ReleaseAutoDecisionCode::HeldForOtherProfile,
                    incumbent_best_score,
                    now,
                )
                .await;
                return Ok(PendingGrabOutcome::Rejected);
            }
            Err(error) => Err(error),
        };

        match canonical_submission {
            Ok(canonical_submission) => {
                let newly_submitted = canonical_submission.newly_submitted;
                let grab = canonical_submission.grab;
                let grabbed_job = ClientJobLocator::new(
                    grab.client_id.as_deref(),
                    &grab.client_type,
                    &grab.job_id,
                );
                if newly_submitted {
                    self.record_indexer_grab(pr.indexer_id.as_deref(), grab_indexer.as_deref());
                    if trigger == PendingGrabTrigger::StandbyOperator {
                        let identity = ClientJobLocator::new(
                            grab.client_id.as_deref(),
                            &grab.client_type,
                            &grab.job_id,
                        );
                        if let Err(error) = self
                            .services
                            .workflow
                            .download_submissions
                            .record_submission_actor_snapshot(
                                &identity,
                                initiated_by
                                    .clone()
                                    .into_download_submission_actor_snapshot(),
                            )
                            .await
                        {
                            tracing::warn!(error = %error, "standby submission actor snapshot persistence failed");
                        }
                    }
                }

                settle_or_record_release_attempt(
                    self.services.workflow.release_attempts.as_ref(),
                    attempt_id.as_deref(),
                    Some(title.id.clone()),
                    source_hint,
                    source_title.clone(),
                    ReleaseDownloadAttemptOutcome::Success,
                    None,
                    source_password.clone(),
                )
                .await;

                // **The scope that was gated is the scope that is submitted**
                // (MA3). This block used to resolve coverage a second time,
                // against a different parse context, and could land on a
                // different answer than the gate above.
                let submission_scope = pending_scope.clone();
                let grabbed_json = serde_json::json!({
                    "title": pr.release_title,
                    "score": pr.release_score,
                    "grabbed_at": now.to_rfc3339(),
                    "download_id": grab.download_id,
                    "source": "pending_release",
                    "source_provider": pr.indexer_source.clone(),
                    "release_listing_json": release_listing_json,
                })
                .to_string();
                let download_job_id = grab.job_id.clone();
                let covered_wanted_item_ids = self
                    .covered_wanted_item_ids_for_submission_scope(
                        &title.id,
                        &submission_scope,
                        &wanted.profile_slot,
                        &wanted.id,
                    )
                    .await?;

                self.services
                    .workflow
                    .acquisition_state
                    .commit_successful_grab(&SuccessfulGrabCommit {
                        wanted_item_id: wanted.id.clone(),
                        covered_wanted_item_ids,
                        grabbed_release: grabbed_json,
                        last_search_at: Some(now.to_rfc3339()),
                        grabbed_pending_release_id: Some(pr.id.clone()),
                        grabbed_at: Some(now.to_rfc3339()),
                    })
                    .await?;
                let release_facts = self
                    .grabbed_release_facts(
                        &pr.release_title,
                        None,
                        pr.release_size_bytes,
                        source_kind,
                        grab_indexer.clone(),
                        grab.client_id.as_deref(),
                    )
                    .await
                    .with_scoring(Some(scoring));
                let _ = self
                    .append_domain_event(new_title_domain_event(
                        initiated_by.clone(),
                        &title,
                        DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                            title: title_context_snapshot(&title),
                            source_title: Some(pr.release_title.clone()),
                            source_hint: None,
                            source_provider: None,
                            download_id: Some(download_job_id),
                            episode_ids: wanted.episode_id.iter().cloned().collect(),
                            release_facts: Some(release_facts),
                            profile_slot: wanted.profile_slot.clone(),
                        }),
                    ))
                    .await;

                Ok(PendingGrabOutcome::Grabbed {
                    scope: pending_scope,
                    job: grabbed_job,
                })
            }
            Err(err) if err.is_indexer_monthly_limit_refusal() => {
                // Nothing was sent, so this says nothing about the release:
                // no failed attempt, no blocklist entry, no status change. An
                // operator's own grab gets the coded refusal back; an
                // automatic walk moves on to another indexer.
                info!(
                    title = title.name.as_str(),
                    release = pr.release_title.as_str(),
                    indexer_id = ?pr.indexer_id,
                    reason = err.reason().unwrap_or_default(),
                    "pending release: grab refused by the indexer's monthly limit"
                );
                if matches!(
                    trigger,
                    PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
                ) {
                    return Err(err);
                }
                Ok(PendingGrabOutcome::IndexerLimitRefused)
            }
            Err(err) => {
                // An ambiguous submit (the request may have been accepted but
                // the response was lost) is deferred exactly like an
                // unavailable client. A gone source is similarly never a
                // blocklist reason, although a standby walk may skip that row.
                let defer = is_download_submit_unavailable_error(&err)
                    || err.is_download_submit_ambiguous();
                let source_gone = err.is_download_source_gone();

                // Only the branch that actually burns the release warns. A
                // deferral is a retry the lane schedules for itself, and a gone
                // source logs its own line below, so neither is a failure worth
                // waking an operator for.
                if defer {
                    info!(
                        title = title.name.as_str(),
                        release = pr.release_title.as_str(),
                        error = %err,
                        "pending release: download submission deferred"
                    );
                } else if !source_gone {
                    warn!(
                        title = title.name.as_str(),
                        release = pr.release_title.as_str(),
                        error = %err,
                        "pending release: download submission failed"
                    );
                }

                settle_or_record_release_attempt(
                    self.services.workflow.release_attempts.as_ref(),
                    attempt_id.as_deref(),
                    Some(title.id.clone()),
                    source_hint.clone(),
                    source_title.clone(),
                    if defer || source_gone {
                        ReleaseDownloadAttemptOutcome::Pending
                    } else {
                        ReleaseDownloadAttemptOutcome::Failed
                    },
                    Some(err.to_string()),
                    source_password.clone(),
                )
                .await;

                // An operator's own grab gets the failure back and keeps its
                // row: the release they chose is not burned behind them.
                if matches!(
                    trigger,
                    PendingGrabTrigger::Operator | PendingGrabTrigger::StandbyOperator
                ) {
                    return Err(err);
                }

                if source_gone {
                    info!(
                        release = pr.release_title.as_str(),
                        "pending release: download source is gone"
                    );
                    return Ok(PendingGrabOutcome::SourceGone);
                }

                if defer {
                    return Ok(PendingGrabOutcome::SubmitRefused(RefusedSubmission {
                        submit_unavailable: err.is_retryable_download_submit_failure(),
                    }));
                }

                // A definitive submit failure burns the release for this title:
                // the per-title blocklist entry is what search-time exclusion
                // consults (and what the operator can remove); the Failed
                // attempt above is the audit record.
                if let Some(release_name) = source_title.clone()
                    && let Err(error) = self
                        .services
                        .workflow
                        .blocklist_repo
                        .block(&NewBlocklistEntry {
                            title_id: title.id.clone(),
                            release_name,
                            indexer_id: pr.indexer_id.clone().unwrap_or_default(),
                            info_hash: pr.info_hash.clone(),
                            reason: Some(format!("grab failed: {err}")),
                        })
                        .await
                {
                    warn!(
                        error = %error,
                        title_id = title.id.as_str(),
                        release = pr.release_title.as_str(),
                        "failed to persist blocklist entry for failed pending release grab"
                    );
                }
                Ok(PendingGrabOutcome::Rejected)
            }
        }
    }
}

/// Writes a submission's outcome onto the attempt row recorded before it, or,
/// when no such row was kept, records the outcome as a row of its own.
/// Attempts are history only, so a failed write is logged and never fails the
/// grab.
#[allow(clippy::too_many_arguments)]
async fn settle_or_record_release_attempt(
    attempts: &dyn ReleaseAttemptRepository,
    attempt_id: Option<&str>,
    title_id: Option<String>,
    source_hint: Option<String>,
    source_title: Option<String>,
    outcome: ReleaseDownloadAttemptOutcome,
    error_message: Option<String>,
    source_password: Option<String>,
) {
    let result = match attempt_id {
        Some(attempt_id) => {
            attempts
                .settle_release_attempt(attempt_id, outcome, error_message)
                .await
        }
        None => {
            attempts
                .record_release_attempt(
                    title_id,
                    source_hint,
                    source_title,
                    outcome,
                    error_message,
                    source_password,
                )
                .await
        }
    };
    if let Err(error) = result {
        tracing::debug!(error = %error, "pending release: failed to record the attempt outcome");
    }
}
