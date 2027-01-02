use super::*;

use crate::acquisition_decision_helpers::is_download_submit_unavailable_error;
use crate::catalog::workflow::queue_item_matches_submission;
use crate::download_identity::{
    AcceptedDownloadIdentityInput, accepted_download_submission_identity,
};
use crate::services::{CanonicalSubmissionTitleState, UncertainDownloadSubmissionClaim};

#[derive(Clone)]
pub(crate) struct CanonicalDownloadSubmissionIntent {
    /// Automatic submissions must recheck recent missing-download history under the title lock.
    pub automatic: bool,
    pub request: DownloadClientAddRequest,
    pub scope: SubmissionScope,
    pub conflict_policy: SubmissionConflictPolicy,
    pub request_signature: Option<String>,
    pub source_provider_name: Option<String>,
    pub release_size_bytes: Option<i64>,
    /// Frozen indexer listing snapshot (opaque JSON) persisted on the submission.
    pub release_listing_json: Option<String>,
    /// The HTTP-family release the indexer attached to the grabbed result.
    /// Submission resolves it and builds the client `http` block from it.
    pub http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    /// The quality profile the release is grabbed for.
    pub profile_slot: scryer_domain::ProfileSlot,
}

pub(crate) enum CanonicalDownloadSubmissionOutcome {
    Accepted(CanonicalDownloadSubmission),
    Conflict(SubmissionScopeConflict),
    /// Admission could not establish that another automatic grab is safe.
    Deferred,
    /// The same release is already submitted for this scope under another of
    /// the title's quality profiles. One release is never fetched twice for a
    /// title, and that download is not this profile's grab.
    HeldForOtherProfile,
}

pub(crate) struct CanonicalDownloadSubmission {
    pub grab: DownloadGrabResult,
    pub newly_submitted: bool,
}

fn accepted_existing(submission: DownloadSubmission) -> CanonicalDownloadSubmissionOutcome {
    let grab = DownloadGrabResult {
        job_id: submission.download_client_item_id.clone(),
        client_id: submission.download_client_id.clone(),
        client_type: submission.download_client_type.clone(),
        info_hash: None,
        download_id: Some(submission.download_id),
        seed_goals: None,
        grabbed_file_names: Vec::new(),
    };
    CanonicalDownloadSubmissionOutcome::Accepted(CanonicalDownloadSubmission {
        grab,
        newly_submitted: false,
    })
}

fn submission_for_grab(
    intent: &CanonicalDownloadSubmissionIntent,
    request: &DownloadClientAddRequest,
    download_id: scryer_domain::download_identity::DownloadId,
    grab: &DownloadGrabResult,
) -> DownloadSubmission {
    DownloadSubmission {
        download_id,
        title_id: request.title.id.clone(),
        facet: request.title.facet.as_str().to_string(),
        download_client_id: grab.client_id.clone(),
        download_client_type: grab.client_type.clone(),
        download_client_item_id: grab.job_id.clone(),
        source_hint: normalize_release_attempt_hint(intent.request.source_hint.as_deref()),
        source_provider_id: request.indexer_id.clone(),
        source_provider_name: intent.source_provider_name.clone(),
        source_kind: intent.request.source_kind,
        source_title: request.source_title_without_password(),
        info_hash: submission_info_hash(request, grab),
        release_size_bytes: intent.release_size_bytes,
        release_listing_json: intent.release_listing_json.clone(),
        request_signature: intent.request_signature.clone(),
        purpose: request.purpose,
        scope: intent.scope.clone(),
        profile_slot: intent.profile_slot.clone(),
    }
}

/// The content hash a grab's submission records.
///
/// The hash the client accepted is the torrent's true identity, so it wins
/// over the indexer's hint. Many indexers publish no hash, and a hint can be
/// stale or wrong; the client's answer is what terminal cleanup later proves
/// the entry against. The hint stands only when the client reported none.
fn submission_info_hash(
    request: &DownloadClientAddRequest,
    grab: &DownloadGrabResult,
) -> Option<String> {
    crate::normalize_torrent_info_hash(grab.info_hash.as_deref())
        .or_else(|| request.info_hash_hint.clone())
}

fn accepted_identity_for_grab(
    intent: &CanonicalDownloadSubmissionIntent,
    request: &DownloadClientAddRequest,
    download_id: scryer_domain::download_identity::DownloadId,
    grab: &DownloadGrabResult,
) -> DownloadSubmissionIdentity {
    let download_id_wire = download_id.to_wire();
    accepted_download_submission_identity(AcceptedDownloadIdentityInput {
        initial_download_id: Some(download_id_wire.as_str()),
        source_kind: intent.request.source_kind,
        source_hint: intent.request.source_hint.as_deref(),
        info_hash_hint: request.info_hash_hint.as_deref(),
        client_type: Some(grab.client_type.as_str()),
        client_item_id: Some(grab.job_id.as_str()),
        accepted_info_hash: grab.info_hash.as_deref(),
    })
}

fn submission_client_state_is_authoritative(
    snapshot: &DownloadClientSnapshotOutcome,
    submission: &DownloadSubmission,
) -> bool {
    submission
        .download_client_id
        .as_deref()
        .map(str::trim)
        .filter(|client_id| !client_id.is_empty())
        .is_some_and(|client_id| snapshot.authoritative_client_ids.contains(client_id))
}

/// The client a submission runs on, when that client is currently in failure
/// backoff, together with the moment it comes back.
///
/// A submission that names no client (a row written before per-client
/// attribution) can never be blocked: migration 0242 attributed or ended those,
/// and one that survives names nothing to wait for.
fn blocked_download_client_for_submission<'a>(
    blocked_clients: &'a std::collections::HashMap<String, DateTime<Utc>>,
    submission: &'a DownloadSubmission,
) -> Option<(&'a str, DateTime<Utc>)> {
    let client_id = submission
        .download_client_id
        .as_deref()
        .map(str::trim)
        .filter(|client_id| !client_id.is_empty())?;
    blocked_clients
        .get(client_id)
        .map(|until| (client_id, *until))
}

fn submission_matches_intent(
    submission: &DownloadSubmission,
    intent: &CanonicalDownloadSubmissionIntent,
) -> bool {
    intent.request_signature.is_some()
        && submission.request_signature == intent.request_signature
        && submission.purpose == intent.request.purpose
        && submission.scope == intent.scope
        && submission.profile_slot == intent.profile_slot
}

/// Whether an accepted grab that landed on a job the tracker only observed may
/// take that job over.
///
/// A client that already holds the release reports the job it has instead of a
/// new one, so the grab resolves to the job's foreign canonical identity, whose
/// only submission row is the tracker's title-less observation stub. That stub
/// belongs to no title, so it is not another title's grab: the grab claims it,
/// and the store then records the job as a Scryer submission under the
/// identity it already had.
enum ObservationStubAdoption {
    /// This call is the grab's own client mutation; claim the stub and freeze
    /// the grab's seed goals on it.
    ClaimForGrab(Option<crate::PersistedSeedGoals>),
    /// Leave a stub owner rejected like any other title mismatch.
    Refuse,
}

impl AppUseCase {
    /// Download clients whose failure backoff is still open, mapped to the
    /// moment each comes back.
    ///
    /// Sonarr consults `DownloadClientStatus` and nothing else to decide that a
    /// client's silence is not evidence. A status read that fails leaves the
    /// map empty: the client listing stays the authority, which is the
    /// pre-status behaviour.
    async fn blocked_download_clients(&self) -> std::collections::HashMap<String, DateTime<Utc>> {
        let statuses = match self
            .services
            .integrations
            .download_client_status
            .list()
            .await
        {
            Ok(statuses) => statuses,
            Err(error) => {
                tracing::warn!(
                    error = %error,
                    "download client status could not be read; treating every client as available"
                );
                return std::collections::HashMap::new();
            }
        };
        let now = Utc::now();
        statuses
            .into_iter()
            .filter(|(_, status)| status.is_blocked(now))
            .filter_map(|(client_id, status)| status.disabled_until.map(|until| (client_id, until)))
            .collect()
    }
}

impl AppUseCase {
    /// Keep the long file names the grab carried with its submission. Best
    /// effort: without them an import reads a cut name as the client wrote it.
    pub(crate) async fn record_grabbed_file_names(
        &self,
        download_id: &scryer_domain::download_identity::DownloadId,
        grab: &DownloadGrabResult,
    ) {
        if grab.grabbed_file_names.is_empty() {
            return;
        }
        if let Err(error) = self
            .services
            .workflow
            .download_submissions
            .record_grabbed_file_names(download_id, &grab.grabbed_file_names)
            .await
        {
            tracing::warn!(
                download_id = %download_id,
                error = %error,
                "could not keep the grab's long file names"
            );
        }
    }

    /// Resolve a grab to the download its client job already belongs to.
    ///
    /// `unsettled` is the accepted grab as it was recorded. It fences the title
    /// when the owning submission cannot be read back: the next attempt records
    /// it again, and the store then answers who owns the job.
    async fn adopt_canonical_download(
        &self,
        intent: &CanonicalDownloadSubmissionIntent,
        request: &DownloadClientAddRequest,
        effective_download_id: scryer_domain::download_identity::DownloadId,
        adopted_grab: DownloadGrabResult,
        stub_adoption: ObservationStubAdoption,
        unsettled: UncertainDownloadSubmissionClaim,
    ) -> AppResult<CanonicalDownloadSubmissionOutcome> {
        let title_id = request.title.id.as_str();
        let Some(existing) = self
            .services
            .workflow
            .download_submissions
            .find_by_canonical_download_id(&effective_download_id)
            .await?
        else {
            // Adoption may already have withdrawn our pending intent. Keep
            // the title fenced until this acceptance is reconciled.
            self.runtime
                .acquisition
                .download_submission_guards
                .mark_uncertain(title_id, unsettled);
            return Err(AppError::DownloadSubmitAmbiguous(format!(
                "download client reused canonical identity {effective_download_id}, but its submission could not be loaded"
            )));
        };
        let claimed_stub_seed_goals = match stub_adoption {
            ObservationStubAdoption::ClaimForGrab(seed_goals) if existing.is_observation_stub() => {
                Some(seed_goals)
            }
            _ => None,
        };
        let claims_observation_stub = claimed_stub_seed_goals.is_some();
        if !claims_observation_stub && existing.title_id != title_id {
            return Err(AppError::DownloadSubmitRejected(format!(
                "download client reused canonical identity {effective_download_id} owned by title {}, not {title_id}",
                existing.title_id
            )));
        }

        let accepted_identity =
            accepted_identity_for_grab(intent, request, effective_download_id, &adopted_grab);
        if existing.request_signature.is_none()
            && existing.source_hint.is_none()
            && existing.source_title.is_none()
        {
            let submission =
                submission_for_grab(intent, request, effective_download_id, &adopted_grab);
            let seed_goals = claimed_stub_seed_goals.flatten();
            let disposition = match self
                .services
                .workflow
                .download_submissions
                .record_submission_with_identity(
                    submission.clone(),
                    accepted_identity.clone(),
                    seed_goals.clone(),
                )
                .await
            {
                Ok(disposition) => disposition,
                Err(error) => {
                    self.runtime
                        .acquisition
                        .download_submission_guards
                        .mark_uncertain(
                            title_id,
                            UncertainDownloadSubmissionClaim::accepted(
                                submission,
                                accepted_identity,
                                seed_goals,
                            ),
                        );
                    return Err(AppError::DownloadSubmitAmbiguous(format!(
                        "adopted download submission {effective_download_id} could not be made durable for title {title_id}: {error}"
                    )));
                }
            };
            // The store may have retired a stale terminal binding and minted a
            // new one inside its own transaction, so every memoized observation
            // resolution taken against the old registry state is retired.
            self.runtime
                .acquisition
                .invalidate_download_registry_observations();
            if let CanonicalDownloadIdentityDisposition::AdoptedExisting { download_id } =
                disposition
                && download_id != effective_download_id
            {
                let Some(rebound) = self
                    .services
                    .workflow
                    .download_submissions
                    .find_by_canonical_download_id(&download_id)
                    .await?
                else {
                    self.runtime
                        .acquisition
                        .download_submission_guards
                        .mark_uncertain(title_id, unsettled);
                    return Err(AppError::DownloadSubmitAmbiguous(format!(
                        "download client reused canonical identity {download_id}, but its submission could not be loaded"
                    )));
                };
                if rebound.title_id != title_id {
                    return Err(AppError::DownloadSubmitRejected(format!(
                        "download client reused canonical identity {download_id} owned by title {}, not {title_id}",
                        rebound.title_id
                    )));
                }
                return Ok(accepted_existing(rebound));
            }
            if let CanonicalDownloadIdentityDisposition::ClaimedObserved { download_id } =
                disposition
            {
                return Ok(CanonicalDownloadSubmissionOutcome::Accepted(
                    CanonicalDownloadSubmission {
                        grab: DownloadGrabResult {
                            download_id: Some(download_id),
                            ..adopted_grab
                        },
                        newly_submitted: true,
                    },
                ));
            }
        }
        Ok(CanonicalDownloadSubmissionOutcome::Accepted(
            CanonicalDownloadSubmission {
                grab: adopted_grab,
                // Claiming an observed job is this grab's submission, not a
                // reuse of an earlier Scryer one.
                newly_submitted: claims_observation_stub,
            },
        ))
    }

    pub(crate) async fn submit_canonical_download(
        &self,
        intent: CanonicalDownloadSubmissionIntent,
    ) -> AppResult<CanonicalDownloadSubmissionOutcome> {
        let _title_guard = self
            .runtime
            .acquisition
            .download_submission_guards
            .acquire_title(&intent.request.title.id)
            .await;
        self.submit_canonical_download_locked(intent, false).await
    }

    /// The caller holds the title submission guard. Standby operator grabs
    /// resolve title-wide conflicts under that same guard before entering here.
    pub(crate) async fn submit_canonical_download_locked(
        &self,
        intent: CanonicalDownloadSubmissionIntent,
        allow_concurrent: bool,
    ) -> AppResult<CanonicalDownloadSubmissionOutcome> {
        super::http_grab::require_http_release_for_http_source(
            intent.request.source_kind,
            intent.http_release.as_ref(),
        )?;
        if let Some(listed) = intent.http_release.as_ref() {
            super::http_grab::refuse_unavailable_http_release(listed)?;
        }
        let title_id = intent.request.title.id.clone();

        if intent.automatic
            && let Err(error) = self.require_recent_missing_grab_admission(&intent).await
        {
            tracing::warn!(title_id = %title_id, reason = ?error.validation_reason(), error = %error,
                "automatic submission deferred by recent-grab admission");
            return Ok(CanonicalDownloadSubmissionOutcome::Deferred);
        }

        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_DOWNLOAD_ENTRY,
                &title_id,
            )
            .await?;
        tracing::debug!(
            title_id = %title_id,
            download_id = ?intent.request.download_id,
            stage = "guards_acquired",
            "grab submission stage"
        );

        if let Some(claim) = self
            .runtime
            .acquisition
            .download_submission_guards
            .uncertain_claim(&title_id)
        {
            match claim {
                UncertainDownloadSubmissionClaim::Ambiguous { submission } => {
                    let download_id = submission.download_id;
                    if self
                        .services
                        .workflow
                        .download_submissions
                        .record_ambiguous_submission(submission)
                        .await
                        .is_ok()
                    {
                        // The store inserts an active binding for the ambiguous
                        // submission, so memoized resolutions are retired.
                        self.runtime
                            .acquisition
                            .invalidate_download_registry_observations();
                        let guards = &self.runtime.acquisition.download_submission_guards;
                        guards.clear_uncertain(&title_id);
                        // From here the recorded intent holds the title, and
                        // state read before it does not show that.
                        guards.clear_title_state(&title_id);
                    }
                    return Err(AppError::DownloadSubmitAmbiguous(format!(
                        "download submission {download_id} is still uncertain for title {title_id}"
                    )));
                }
                UncertainDownloadSubmissionClaim::Accepted {
                    submission,
                    accepted_identity,
                    seed_goals,
                } => {
                    let disposition = match self
                        .services
                        .workflow
                        .download_submissions
                        .record_submission_with_identity(
                            submission.clone(),
                            accepted_identity.clone(),
                            seed_goals.clone(),
                        )
                        .await
                    {
                        Ok(disposition) => disposition,
                        Err(error) => {
                            tracing::warn!(
                                error = %error,
                                title_id = %title_id,
                                download_id = %submission.download_id,
                                "accepted download submission is still not durable"
                            );
                            return Err(AppError::DownloadSubmitAmbiguous(format!(
                                "download submission {} is still uncertain for title {title_id}",
                                submission.download_id
                            )));
                        }
                    };
                    // A binding was created or re-bound inside the store.
                    self.runtime
                        .acquisition
                        .invalidate_download_registry_observations();
                    self.runtime
                        .acquisition
                        .download_submission_guards
                        .clear_uncertain(&title_id);
                    match disposition {
                        CanonicalDownloadIdentityDisposition::Requested
                        | CanonicalDownloadIdentityDisposition::ClaimedObserved { .. } => {
                            let submission = DownloadSubmission {
                                download_id: disposition
                                    .recorded_download_id(submission.download_id),
                                ..submission
                            };
                            // State read before the grab was recorded would
                            // leave its scope free for a second one.
                            let guards = &self.runtime.acquisition.download_submission_guards;
                            if let Some(mut state) = guards.cached_title_state(&title_id) {
                                state.remember(submission.clone());
                                guards.store_title_state(&title_id, state);
                            }
                            if submission_matches_intent(&submission, &intent) {
                                return Ok(accepted_existing(submission));
                            }
                        }
                        CanonicalDownloadIdentityDisposition::AdoptedExisting { download_id } => {
                            let unsettled = UncertainDownloadSubmissionClaim::accepted(
                                submission.clone(),
                                accepted_identity,
                                seed_goals.clone(),
                            );
                            let adopted_grab = DownloadGrabResult {
                                job_id: submission.download_client_item_id,
                                client_id: submission.download_client_id,
                                client_type: submission.download_client_type,
                                info_hash: seed_goals.and_then(|goals| goals.info_hash),
                                download_id: Some(download_id),
                                seed_goals: None,
                                grabbed_file_names: Vec::new(),
                            };
                            // The recovered claim is an earlier grab, possibly of
                            // a different release than this intent, so the intent
                            // cannot stand in for it on an observed job.
                            return self
                                .adopt_canonical_download(
                                    &intent,
                                    &intent.request,
                                    download_id,
                                    adopted_grab,
                                    ObservationStubAdoption::Refuse,
                                    unsettled,
                                )
                                .await;
                        }
                    }
                }
            }
        }

        let mut state = if let Some(state) = self
            .runtime
            .acquisition
            .download_submission_guards
            .cached_title_state(&title_id)
        {
            state
        } else {
            if !self
                .services
                .workflow
                .download_submissions
                .list_active_unbound_for_title(&title_id)
                .await?
                .is_empty()
            {
                return Err(AppError::DownloadSubmitAmbiguous(format!(
                    "download submission acceptance is unresolved for title {title_id}"
                )));
            }
            let submissions = self
                .services
                .workflow
                .download_submissions
                .list_for_title(&title_id)
                .await?;
            let episodes = self
                .services
                .catalog
                .shows
                .list_episodes_for_title(&title_id)
                .await?;
            let state = CanonicalSubmissionTitleState::new(submissions, episodes);
            self.runtime
                .acquisition
                .download_submission_guards
                .store_title_state(&title_id, state.clone());
            state
        };
        let matches_intent = |submission: &&DownloadSubmission| {
            intent
                .request_signature
                .as_deref()
                .is_some_and(|signature| {
                    submission.request_signature.as_deref() == Some(signature)
                        && (submission.purpose == intent.request.purpose
                            || (allow_concurrent
                                && matches!(
                                    submission.purpose,
                                    DownloadSubmissionPurpose::Standard
                                        | DownloadSubmissionPurpose::OperatorQueued
                                        | DownloadSubmissionPurpose::OperatorUnlinked
                                )))
                        && submission.scope == intent.scope
                })
        };
        let existing = state
            .submissions
            .iter()
            .filter(matches_intent)
            .find(|submission| submission.profile_slot == intent.profile_slot)
            .cloned();
        // The same release for the same scope under another quality profile
        // is that profile's download: it is neither reused nor replaced here.
        if existing.is_none() && state.submissions.iter().any(|s| matches_intent(&s)) {
            tracing::debug!(
                title_id = %title_id,
                "release already submitted for another quality profile of the title"
            );
            return Ok(CanonicalDownloadSubmissionOutcome::HeldForOtherProfile);
        }
        let snapshot = if state.submissions.is_empty() {
            None
        } else {
            let guards = &self.runtime.acquisition.download_submission_guards;
            let snapshot_is_authoritative = |snapshot: &DownloadClientSnapshotOutcome| {
                state.submissions.iter().all(|submission| {
                    state
                        .accepted_download_ids
                        .contains(&submission.download_id)
                        || submission_client_state_is_authoritative(snapshot, submission)
                })
            };
            let cached = guards
                .cached_client_snapshot()
                .filter(snapshot_is_authoritative);
            if let Some(snapshot) = cached {
                Some(snapshot)
            } else {
                let _snapshot_guard = guards.acquire_client_snapshot().await;
                let snapshot = if let Some(snapshot) = guards
                    .cached_client_snapshot()
                    .filter(snapshot_is_authoritative)
                {
                    snapshot
                } else {
                    loop {
                        let generation = guards.client_snapshot_generation();
                        let snapshot = self
                            .services
                            .integrations
                            .download_client
                            .list_snapshot_outcome_excluding_client_types(100, &[])
                            .await
                            .map_err(|error| {
                                AppError::DownloadSubmitUnavailable(error.to_string())
                            })?;
                        if guards.store_client_snapshot(generation, snapshot.clone()) {
                            break snapshot;
                        }
                    }
                };
                Some(snapshot)
            }
        };

        // Clients in failure backoff, with the moment each comes back. A
        // client that is answering is the authority on what it is running: a
        // submission with no queue row is simply gone. Only while a client is
        // blocked is its silence uninformative, and only then does an
        // overlapping row hold the scope.
        let blocked_clients = self.blocked_download_clients().await;

        // The earlier submission of this same release that this retry
        // replaces. Its row is removed only once the retry is admitted, or
        // once it is known not to go ahead, so a refused grab keeps it.
        let mut replaced: Option<DownloadSubmission> = None;
        if let Some(existing) = existing {
            let snapshot = snapshot
                .as_ref()
                .expect("persisted submission has a snapshot");
            let item = snapshot
                .items
                .iter()
                .find(|item| queue_item_matches_submission(item, &existing));
            // A brief absence can be client visibility lag, but an explicit
            // failure overrides the recent-acceptance cache and allows retry.
            if allow_concurrent
                && item.is_none()
                && state.accepted_download_ids.contains(&existing.download_id)
            {
                return Ok(accepted_existing(existing));
            }
            if let Some(item) = item
                && item.state != DownloadQueueState::Failed
            {
                return Ok(accepted_existing(existing));
            }
            // The row is gone, or the client reported it Failed: either way this
            // retry replaces it. Only a client that is in failure backoff can
            // stop that, because only then is its listing not evidence.
            if let Some((client_id, until)) =
                blocked_download_client_for_submission(&blocked_clients, &existing)
            {
                return Err(AppError::DownloadSubmitUnavailable(format!(
                    "download client {client_id} is in failure backoff until {until}; submission {} on title {title_id} cannot be resolved yet",
                    existing.download_id
                )));
            }
            state.forget(existing.download_id);
            replaced = Some(existing);
        }

        let conflicts = if allow_concurrent || intent.request.purpose.is_additional_file() {
            Ok(Vec::new())
        } else if let Some(snapshot) = snapshot.as_ref() {
            Self::find_blocking_download_submissions_in_state(
                &intent.request.title,
                &intent.scope,
                &intent.profile_slot,
                &state.submissions,
                snapshot,
                &state.episodes,
                &state.accepted_download_ids,
                &blocked_clients,
            )
        } else {
            Ok(Vec::new())
        };
        let conflicts = match conflicts {
            Ok(conflicts) => conflicts,
            Err(error) => {
                self.retire_replaced_submission(&mut replaced, &title_id, &state)
                    .await?;
                return Err(error);
            }
        };
        // Admission spends a grab slot, so it waits until this submission is
        // known to go ahead; but it must come before anything is cancelled or
        // removed to make room for it, or a refused grab loses the download it
        // replaces.
        let mut grab_admitted = false;
        if !conflicts.is_empty() {
            match intent.conflict_policy {
                SubmissionConflictPolicy::Abort | SubmissionConflictPolicy::Skip => {
                    self.retire_replaced_submission(&mut replaced, &title_id, &state)
                        .await?;
                    return Ok(CanonicalDownloadSubmissionOutcome::Conflict(
                        conflicts[0].clone(),
                    ));
                }
                SubmissionConflictPolicy::ReplaceEarly
                    if conflicts.iter().all(|conflict| conflict.replaceable) =>
                {
                    self.admit_indexer_monthly_grab(intent.request.indexer_id.as_deref())
                        .await?;
                    grab_admitted = true;
                    self.retire_replaced_submission(&mut replaced, &title_id, &state)
                        .await?;
                    self.replace_blocking_download_submissions(&conflicts)
                        .await?;
                    state.submissions = self
                        .services
                        .workflow
                        .download_submissions
                        .list_for_title(&title_id)
                        .await?;
                    state.accepted_download_ids.clear();
                }
                SubmissionConflictPolicy::ReplaceEarly => {
                    let conflict = conflicts
                        .into_iter()
                        .find(|conflict| !conflict.replaceable)
                        .expect("non-empty conflicts should contain a non-replaceable item");
                    self.retire_replaced_submission(&mut replaced, &title_id, &state)
                        .await?;
                    return Ok(CanonicalDownloadSubmissionOutcome::Conflict(conflict));
                }
            }
        }

        let Some(download_id) = intent.request.download_id else {
            self.retire_replaced_submission(&mut replaced, &title_id, &state)
                .await?;
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::CanonicalDownloadSubmissionRequiresDownloadId,
                "canonical download submission requires a download id".to_string(),
            ));
        };
        let source_kind = intent.request.source_kind;
        let source_hint = normalize_release_attempt_hint(intent.request.source_hint.as_deref());
        let mut request = DownloadClientAddRequest {
            download_id: Some(download_id),
            ..intent.request.clone()
        };
        if !grab_admitted {
            self.admit_indexer_monthly_grab(request.indexer_id.as_deref())
                .await?;
        }
        self.retire_replaced_submission(&mut replaced, &title_id, &state)
            .await?;
        // An HTTP release is resolved by its indexer and described to the
        // client as a structured block; there is no artifact to fetch.
        if let Some(listed) = intent.http_release.as_ref() {
            request.source_kind = Some(DownloadSourceKind::HttpResource);
            request.http = Some(
                self.build_http_download_source(
                    &request,
                    listed,
                    &download_id,
                    intent.release_size_bytes,
                )
                .await?,
            );
        }
        // Keep the staged file active through submission and every client
        // failover; the request contains only a reference to the lease.
        let _prepared_artifact = self
            .prepare_indexer_artifact_for_submission(&mut request, Some(title_id.clone()))
            .await?;
        tracing::debug!(
            title_id = %title_id,
            download_id = %download_id,
            staged_nzb = request.staged_nzb.is_some(),
            stage = "artifact_prepared",
            "grab submission stage"
        );
        // Nothing reaches a client until the grab's intent is durable. A
        // client can finish a job before it answers the submit, and that job
        // must already resolve to this title, purpose and scope rather than
        // reading as a download nobody asked for.
        self.services
            .workflow
            .download_submissions
            .record_pending_submission(DownloadSubmission {
                download_id,
                title_id: title_id.clone(),
                facet: request.title.facet.as_str().to_string(),
                download_client_id: request.pinned_download_client_id.clone(),
                download_client_type: String::new(),
                download_client_item_id: String::new(),
                source_hint: source_hint.clone(),
                source_provider_id: request.indexer_id.clone(),
                source_provider_name: intent.source_provider_name.clone(),
                source_kind,
                source_title: request.source_title_without_password(),
                info_hash: request.info_hash_hint.clone(),
                release_size_bytes: intent.release_size_bytes,
                release_listing_json: intent.release_listing_json.clone(),
                request_signature: intent.request_signature.clone(),
                purpose: request.purpose,
                scope: intent.scope.clone(),
                profile_slot: intent.profile_slot.clone(),
            })
            .await?;
        // Retire cached ownership before any subsequent fallible write.
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();
        self.services
            .workflow
            .download_submissions
            .set_password_candidates(&download_id, &request.password_candidates())
            .await?;
        tracing::debug!(
            title_id = %title_id,
            download_id = %download_id,
            stage = "intent_recorded",
            "grab submission stage"
        );
        let grab_result = self
            .services
            .integrations
            .download_client
            .submit_download(&request)
            .await;
        tracing::debug!(
            title_id = %title_id,
            download_id = %download_id,
            accepted = grab_result.is_ok(),
            stage = "client_submit_returned",
            "grab submission stage"
        );
        // The clients now hold something they did not hold a moment ago — or,
        // on an ambiguous error, may hold it. Either way the cached client
        // snapshots have stopped describing them, and the next subject this
        // walk evaluates must not be told the scope is free on their word.
        self.runtime
            .acquisition
            .download_submission_guards
            .invalidate_client_snapshots();
        let grab = match grab_result {
            Ok(grab) => grab,
            Err(error) => {
                if error.is_download_submit_ambiguous() {
                    // An error that names no client adds nothing to the recorded
                    // intent, which a client job or the release of an
                    // unconfirmed submission settles. The claim only holds the
                    // title until the next attempt reads that intent.
                    let named_client = error.ambiguous_download_submission_client();
                    let names_client = named_client.is_some();
                    let (client_id, client_type) = named_client.map_or_else(
                        || (request.pinned_download_client_id.clone(), String::new()),
                        |(client_id, client_type)| {
                            (client_id.map(str::to_string), client_type.to_string())
                        },
                    );
                    let ambiguous = DownloadSubmission {
                        download_id,
                        title_id: title_id.clone(),
                        facet: request.title.facet.as_str().to_string(),
                        download_client_id: client_id,
                        download_client_type: client_type,
                        download_client_item_id: String::new(),
                        source_hint: source_hint.clone(),
                        source_provider_id: request.indexer_id.clone(),
                        source_provider_name: intent.source_provider_name.clone(),
                        source_kind,
                        source_title: request.source_title_without_password(),
                        info_hash: request.info_hash_hint.clone(),
                        release_size_bytes: intent.release_size_bytes,
                        release_listing_json: intent.release_listing_json.clone(),
                        request_signature: intent.request_signature.clone(),
                        purpose: request.purpose,
                        scope: intent.scope.clone(),
                        profile_slot: intent.profile_slot.clone(),
                    };
                    let persisted = names_client
                        && self
                            .services
                            .workflow
                            .download_submissions
                            .record_ambiguous_submission(ambiguous.clone())
                            .await
                            .is_ok();
                    // The cached state was read before the intent was recorded,
                    // so it does not show the title held by it.
                    self.runtime
                        .acquisition
                        .download_submission_guards
                        .clear_title_state(&title_id);
                    if persisted {
                        // The store inserted an active binding for it.
                        self.runtime
                            .acquisition
                            .invalidate_download_registry_observations();
                    }
                    if !persisted {
                        self.runtime
                            .acquisition
                            .download_submission_guards
                            .mark_uncertain(
                                &title_id,
                                UncertainDownloadSubmissionClaim::ambiguous(ambiguous),
                            );
                    }
                } else {
                    // Every client refused it, so no job will ever bind the
                    // intent; it must not hold the title or a retry.
                    self.withdraw_pending_submission(&title_id, download_id)
                        .await;
                }
                return Err(error);
            }
        };

        if grab
            .download_id
            .is_some_and(|returned_download_id| returned_download_id != download_id)
        {
            let ambiguous = DownloadSubmission {
                download_id,
                title_id: title_id.clone(),
                facet: request.title.facet.as_str().to_string(),
                download_client_id: grab.client_id.clone(),
                download_client_type: grab.client_type.clone(),
                download_client_item_id: String::new(),
                source_hint: source_hint.clone(),
                source_provider_id: request.indexer_id.clone(),
                source_provider_name: intent.source_provider_name.clone(),
                source_kind,
                source_title: request.source_title_without_password(),
                info_hash: submission_info_hash(&request, &grab),
                release_size_bytes: intent.release_size_bytes,
                release_listing_json: intent.release_listing_json.clone(),
                request_signature: intent.request_signature.clone(),
                purpose: request.purpose,
                scope: intent.scope.clone(),
                profile_slot: intent.profile_slot.clone(),
            };
            if self
                .services
                .workflow
                .download_submissions
                .record_ambiguous_submission(ambiguous.clone())
                .await
                .is_err()
            {
                self.runtime
                    .acquisition
                    .download_submission_guards
                    .mark_uncertain(
                        &title_id,
                        UncertainDownloadSubmissionClaim::ambiguous(ambiguous),
                    );
            } else {
                // The store inserted an active binding for it, which state
                // read before the grab does not show.
                self.runtime
                    .acquisition
                    .invalidate_download_registry_observations();
                self.runtime
                    .acquisition
                    .download_submission_guards
                    .clear_title_state(&title_id);
            }
            return Err(AppError::DownloadSubmitAmbiguous(format!(
                "download client returned a different canonical identity for title {title_id}"
            ))
            .with_ambiguous_download_submission_client(
                grab.client_id.clone(),
                grab.client_type.clone(),
            ));
        }

        let accepted_identity = accepted_identity_for_grab(&intent, &request, download_id, &grab);
        let submission = submission_for_grab(&intent, &request, download_id, &grab);
        let seed_goals = grab.seed_goals.clone();
        let identity_disposition = match self
            .services
            .workflow
            .download_submissions
            .record_submission_with_identity(
                submission.clone(),
                accepted_identity.clone(),
                seed_goals.clone(),
            )
            .await
        {
            Ok(disposition) => {
                self.runtime
                    .acquisition
                    .invalidate_download_registry_observations();
                tracing::debug!(
                    title_id = %title_id,
                    download_id = %download_id,
                    stage = "acceptance_recorded",
                    "grab submission stage"
                );
                self.record_grabbed_file_names(
                    &disposition.recorded_download_id(download_id),
                    &grab,
                )
                .await;
                disposition
            }
            Err(error) => {
                self.runtime
                    .acquisition
                    .download_submission_guards
                    .mark_uncertain(
                        &title_id,
                        UncertainDownloadSubmissionClaim::accepted(
                            submission,
                            accepted_identity,
                            seed_goals,
                        ),
                    );
                return Err(AppError::DownloadSubmitAmbiguous(format!(
                    "accepted download submission {download_id} could not be made durable for title {title_id}: {error}"
                ))
                .with_ambiguous_download_submission_client(
                    grab.client_id.clone(),
                    grab.client_type.clone(),
                ));
            }
        };
        if let CanonicalDownloadIdentityDisposition::AdoptedExisting {
            download_id: effective_download_id,
        } = identity_disposition
        {
            let unsettled = UncertainDownloadSubmissionClaim::accepted(
                submission,
                accepted_identity,
                seed_goals.clone(),
            );
            let adopted_grab = DownloadGrabResult {
                download_id: Some(effective_download_id),
                seed_goals: None,
                ..grab
            };
            let outcome = self
                .adopt_canonical_download(
                    &intent,
                    &request,
                    effective_download_id,
                    adopted_grab,
                    ObservationStubAdoption::ClaimForGrab(seed_goals),
                    unsettled,
                )
                .await?;
            if let Some(adopted) = self
                .services
                .workflow
                .download_submissions
                .find_by_canonical_download_id(&effective_download_id)
                .await?
            {
                state.remember(adopted);
                self.runtime
                    .acquisition
                    .download_submission_guards
                    .store_title_state(&title_id, state);
            }
            return Ok(outcome);
        }

        let download_id = identity_disposition.recorded_download_id(download_id);
        state.remember(DownloadSubmission {
            download_id,
            ..submission
        });
        self.runtime
            .acquisition
            .download_submission_guards
            .store_title_state(&title_id, state);

        Ok(CanonicalDownloadSubmissionOutcome::Accepted(
            CanonicalDownloadSubmission {
                grab: DownloadGrabResult {
                    download_id: Some(download_id),
                    ..grab
                },
                newly_submitted: true,
            },
        ))
    }

    /// Removes the row of the earlier submission a retry replaces, if one is
    /// still waiting to be removed. `state` already forgets it; it is cached
    /// for the title once the row is gone.
    async fn retire_replaced_submission(
        &self,
        replaced: &mut Option<DownloadSubmission>,
        title_id: &str,
        state: &CanonicalSubmissionTitleState,
    ) -> AppResult<()> {
        let Some(existing) = replaced.take() else {
            return Ok(());
        };
        self.services
            .workflow
            .download_submissions
            .delete_by_client_item_id(&ClientJobLocator::from_submission(&existing))
            .await?;
        // The delete ends the submission's binding inside the store.
        self.runtime
            .acquisition
            .invalidate_download_registry_observations();
        self.runtime
            .acquisition
            .download_submission_guards
            .store_title_state(title_id, state.clone());
        Ok(())
    }

    /// Withdraw the intent a refused grab recorded before submitting.
    async fn withdraw_pending_submission(
        &self,
        title_id: &str,
        download_id: scryer_domain::download_identity::DownloadId,
    ) {
        match self
            .services
            .workflow
            .download_submissions
            .withdraw_pending_submission(&download_id)
            .await
        {
            Ok(()) => self
                .runtime
                .acquisition
                .invalidate_download_registry_observations(),
            Err(error) => tracing::warn!(
                error = %error,
                title_id = %title_id,
                download_id = %download_id,
                "refused download submission intent could not be withdrawn"
            ),
        }
    }

    /// Resolve an indexer-hosted source into the artifact the download-client
    /// router requires; the router no longer fetches indexer URLs itself.
    ///
    /// Rewrites `request` to carry the staged NZB or resolved artifact in
    /// place of the indexer URL, and applies the NZB category gate to buffered
    /// NZB bytes. The returned lease owns the staged file: the caller must hold
    /// it until the download client has accepted the request, across every
    /// client failover. A request that already carries an artifact, has no
    /// source, or runs without a resolver is left untouched.
    pub(crate) async fn prepare_indexer_artifact_for_submission(
        &self,
        request: &mut DownloadClientAddRequest,
        title_id: Option<String>,
    ) -> AppResult<Option<PreparedIndexerArtifact>> {
        if request.resolved_download_artifact.is_some()
            || request.staged_nzb.is_some()
            || request.http.is_some()
            || !request
                .source_hint
                .as_deref()
                .is_some_and(|source| !source.trim().is_empty())
        {
            return Ok(None);
        }
        let Some(resolver) = self
            .services
            .integrations
            .indexer_artifact_resolver
            .as_ref()
        else {
            return Ok(None);
        };
        let source_url = request.source_hint.clone().expect("checked above");
        let artifact = resolver
            .resolve_artifact(&IndexerArtifactResolutionRequest {
                indexer_id: request.indexer_id.clone(),
                source_url,
                source_kind: request.source_kind,
                info_hash_hint: request.info_hash_hint.clone(),
                title_id,
                search_facet: request
                    .search_facet
                    .clone()
                    .or_else(|| Some(request.title.facet.clone())),
                cancellation: tokio_util::sync::CancellationToken::new(),
            })
            .await?;
        match &artifact {
            PreparedIndexerArtifact::StagedNzb(staged_nzb) => {
                request.source_kind = Some(DownloadSourceKind::NzbFile);
                request.source_hint = None;
                request.staged_nzb = Some(staged_nzb.staged_nzb().clone());
            }
            PreparedIndexerArtifact::Resolved(artifact) => {
                match &artifact {
                    ResolvedDownloadArtifact::Nzb { bytes, .. } => {
                        let head_len = bytes.len().min(NZB_HEAD_PROBE_BYTES);
                        enforce_nzb_category_gate(
                            &bytes[..head_len],
                            request
                                .search_facet
                                .as_ref()
                                .unwrap_or(&request.title.facet),
                        )?;
                        request.source_kind = Some(DownloadSourceKind::NzbFile);
                        request.source_hint = None;
                    }
                    ResolvedDownloadArtifact::Magnet {
                        uri,
                        info_hash_hint,
                    } => {
                        request.source_kind = Some(DownloadSourceKind::MagnetUri);
                        request.source_hint = Some(uri.clone());
                        request.info_hash_hint =
                            info_hash_hint.clone().or(request.info_hash_hint.clone());
                    }
                    ResolvedDownloadArtifact::TorrentFile { info_hash_hint, .. } => {
                        request.source_kind = Some(DownloadSourceKind::TorrentFile);
                        request.source_hint = None;
                        request.info_hash_hint =
                            info_hash_hint.clone().or(request.info_hash_hint.clone());
                    }
                }
                request.resolved_download_artifact = Some(artifact.clone());
            }
        }
        Ok(Some(artifact))
    }
}

// ── Grab submission metrics ────────────────────────────────────────────────
//
// Every title-owned grab funnels through `submit_canonical_download`, and the
// one direct submission (the operator's unlinked grab) reports through
// `record_direct_grab_outcome`, so each outcome is counted once with the same
// label vocabulary. Counting only successes (what the call sites used to do
// inline) made a download client that rejects everything look like "no grabs
// happened" instead of "every grab failed", and let each site invent its own
// `indexer` label.
//
// Label discipline: every value is a `&'static str` from a bounded set, except
// `indexer`, which is a configured indexer name (bounded by the configured
// indexers) with an `unknown` fallback. Titles, URLs, ids and error text never
// reach a label.

const GRAB_SUBMISSIONS_TOTAL: &str = "scryer_grab_submissions_total";
const GRABS_TOTAL: &str = "scryer_grabs_total";
const RSS_SYNC_TOTAL: &str = "scryer_rss_sync_total";
const UNKNOWN_INDEXER: &str = "unknown";

const RESULT_GRABBED: &str = "grabbed";
const RESULT_REUSED: &str = "reused";
const RESULT_CONFLICT: &str = "conflict";
const RESULT_DEFERRED: &str = "deferred";
const RESULT_FAILED: &str = "failed";

/// Which product loop asked for a grab. This is the *trigger*, deliberately
/// separate from the indexer that supplied the release — conflating the two is
/// exactly what the old `indexer="manual"` label did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum GrabTrigger {
    /// RSS sync grabbed a matched release.
    Rss,
    /// Background acquisition grabbed a searched candidate.
    Auto,
    /// Background acquisition grabbed a season pack.
    SeasonPack,
    /// A parked pending release came due and was grabbed.
    Pending,
    /// An operator or API client queued a specific release.
    Manual,
}

impl GrabTrigger {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Rss => "rss",
            Self::Auto => "auto",
            Self::SeasonPack => "season_pack",
            Self::Pending => "pending",
            Self::Manual => "manual",
        }
    }
}

/// Classifies one submission outcome into the fixed `result` label set.
///
/// `deferred` uses the same predicate pair the RSS path uses to choose
/// `ReleaseDownloadAttemptOutcome::Pending` over `Failed`, so the metric and
/// the release-attempt store can never disagree about whether a release was
/// burned.
fn grab_submission_result_label(
    result: &AppResult<CanonicalDownloadSubmissionOutcome>,
) -> &'static str {
    match result {
        Ok(CanonicalDownloadSubmissionOutcome::Accepted(submission)) => {
            if submission.newly_submitted {
                RESULT_GRABBED
            } else {
                RESULT_REUSED
            }
        }
        Ok(
            CanonicalDownloadSubmissionOutcome::Conflict(_)
            | CanonicalDownloadSubmissionOutcome::HeldForOtherProfile,
        ) => RESULT_CONFLICT,
        Ok(CanonicalDownloadSubmissionOutcome::Deferred) => RESULT_DEFERRED,
        Err(err) => grab_error_result_label(err),
    }
}

/// The `result` label for a submission that errored, shared by the canonical
/// and the direct grab paths so the two can never classify the same error
/// differently.
fn grab_error_result_label(err: &AppError) -> &'static str {
    if is_download_submit_unavailable_error(err) || err.is_download_submit_ambiguous() {
        RESULT_DEFERRED
    } else {
        RESULT_FAILED
    }
}

/// Records the outcome of one `submit_canonical_download` call.
///
/// Call this at every grab site immediately after the submission returns and
/// before the outcome is matched, passing the same indexer name the site hands
/// to `record_indexer_grab` — the *configured* indexer name resolved through
/// `AppUseCase::grab_indexer_name`, so the `indexer` label matches the one
/// `scryer_indexer_queries_total` carries. `scryer_grabs_total` is incremented
/// only for a genuinely new submission.
pub(crate) fn record_grab_submission_outcome(
    trigger: GrabTrigger,
    facet: &MediaFacet,
    indexer: Option<&str>,
    result: &AppResult<CanonicalDownloadSubmissionOutcome>,
) {
    record_grab_outcome_labels(
        trigger,
        facet,
        indexer,
        grab_submission_result_label(result),
    );
}

/// Records a grab that went straight to a download client without passing
/// through `submit_canonical_download` — today only the operator's unlinked
/// grab from the Indexers page. A direct submission has no scope to reuse or
/// conflict with, so success is always `grabbed`; a failure is classified by
/// the same predicate the canonical path uses.
pub(crate) fn record_direct_grab_outcome(
    trigger: GrabTrigger,
    facet: &MediaFacet,
    indexer: Option<&str>,
    result: &AppResult<DownloadGrabResult>,
) {
    let result_label = match result {
        Ok(_) => RESULT_GRABBED,
        Err(err) => grab_error_result_label(err),
    };
    record_grab_outcome_labels(trigger, facet, indexer, result_label);
}

fn record_grab_outcome_labels(
    trigger: GrabTrigger,
    facet: &MediaFacet,
    indexer: Option<&str>,
    result_label: &'static str,
) {
    metrics::counter!(
        GRAB_SUBMISSIONS_TOTAL,
        "trigger" => trigger.as_str(),
        "facet" => facet.as_str(),
        "result" => result_label,
    )
    .increment(1);

    if result_label == RESULT_GRABBED {
        let indexer = indexer
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .unwrap_or(UNKNOWN_INDEXER)
            .to_string();
        metrics::counter!(
            GRABS_TOTAL,
            "indexer" => indexer,
            "facet" => facet.as_str(),
            "trigger" => trigger.as_str(),
        )
        .increment(1);
    }
}

/// Registers HELP/UNIT metadata for the acquisition metric families this crate
/// emits.
///
/// Crate-public because the binary's metrics setup calls it once at startup, so
/// the scrape surface is self-describing even while a family is still empty.
pub fn describe_acquisition_metrics() {
    metrics::describe_counter!(
        GRAB_SUBMISSIONS_TOTAL,
        "Grab submissions attempted, labelled by trigger (rss, auto, season_pack, pending, manual), media facet, and result (grabbed, reused, conflict, deferred, failed)."
    );
    metrics::describe_counter!(
        GRABS_TOTAL,
        "Releases newly sent to a download client, labelled by the configured name of the indexer that supplied the release (the same value scryer_indexer_queries_total uses), the media facet, and the trigger that asked for the grab. Reused submissions and indexer-file downloads handed to the operator are not grabs."
    );

    metrics::describe_counter!(
        RSS_SYNC_TOTAL,
        "RSS sync cycles that finished, labelled by outcome (completed, or an early exit: no_titles, no_clients)."
    );
    metrics::describe_histogram!(
        "scryer_rss_sync_duration_seconds",
        metrics::Unit::Seconds,
        "Wall-clock duration of one RSS sync cycle, including early exits."
    );
    metrics::describe_counter!(
        "scryer_rss_releases_fetched_total",
        "Releases returned by indexer RSS feeds across all completed RSS sync cycles."
    );
    metrics::describe_counter!(
        "scryer_rss_releases_matched_total",
        "Fetched RSS releases that matched a monitored title or episode."
    );
    metrics::describe_counter!(
        "scryer_rss_releases_grabbed_total",
        "Matched RSS releases that were actually grabbed."
    );

    metrics::describe_counter!(
        "scryer_background_acquisition_title_work_total",
        "Background title-level acquisition units of work, labelled by outcome (completed or failed)."
    );
    metrics::describe_counter!(
        "scryer_background_acquisition_target_work_total",
        "Background target-level acquisition units of work, labelled by outcome (completed or failed)."
    );
    metrics::describe_counter!(
        "scryer_background_acquisition_scan_owned_yields_total",
        "Times background acquisition yielded because a library scan owned the facet it wanted to work on."
    );

    crate::acquisition::walk_metrics::describe_walk_metrics();

    metrics::describe_counter!(
        "scryer_wanted_projection_cache_total",
        "Wanted-projection cache lookups, labelled by result (hit or miss)."
    );
    metrics::describe_histogram!(
        "scryer_wanted_projection_rebuild_duration_seconds",
        metrics::Unit::Seconds,
        "Time taken to rebuild a wanted projection, labelled by the projection kind."
    );
    metrics::describe_gauge!(
        "scryer_wanted_projection_items",
        "Number of rows in the most recently rebuilt wanted projection, labelled by the projection kind."
    );
}

#[cfg(all(test, unit_test_group = "5"))]
mod grab_metrics_tests {
    use std::collections::BTreeMap;

    use metrics::with_local_recorder;
    use metrics_util::debugging::{DebugValue, DebuggingRecorder};

    use super::*;

    /// One recorded counter series: name, sorted labels, value.
    type CounterSeries = (String, BTreeMap<String, String>, u64);

    fn recorded_counters(record: impl FnOnce()) -> Vec<CounterSeries> {
        let recorder = DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        with_local_recorder(&recorder, record);
        snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .filter_map(|(key, _, _, value)| match value {
                DebugValue::Counter(count) => Some((
                    key.key().name().to_string(),
                    key.key()
                        .labels()
                        .map(|label| (label.key().to_string(), label.value().to_string()))
                        .collect::<BTreeMap<String, String>>(),
                    count,
                )),
                _ => None,
            })
            .collect()
    }

    fn series<'a>(counters: &'a [CounterSeries], name: &str) -> Vec<&'a CounterSeries> {
        counters
            .iter()
            .filter(|(series_name, _, _)| series_name == name)
            .collect()
    }

    fn grab_result() -> DownloadGrabResult {
        DownloadGrabResult {
            job_id: "job-1".to_string(),
            client_id: Some("client-1".to_string()),
            client_type: "sabnzbd".to_string(),
            info_hash: None,
            download_id: None,
            seed_goals: None,
            grabbed_file_names: Vec::new(),
        }
    }

    fn accepted(newly_submitted: bool) -> AppResult<CanonicalDownloadSubmissionOutcome> {
        Ok(CanonicalDownloadSubmissionOutcome::Accepted(
            CanonicalDownloadSubmission {
                grab: grab_result(),
                newly_submitted,
            },
        ))
    }

    fn conflict() -> AppResult<CanonicalDownloadSubmissionOutcome> {
        Ok(CanonicalDownloadSubmissionOutcome::Conflict(
            SubmissionScopeConflict {
                title_id: "title-1".to_string(),
                title_name: "Example".to_string(),
                download_client_id: Some("client-1".to_string()),
                download_client_type: "sabnzbd".to_string(),
                download_client_item_id: "job-1".to_string(),
                source_title: None,
                source_kind: None,
                scope: SubmissionScope::Title,
                state: None,
                replaceable: false,
                profile_slot: scryer_domain::ProfileSlot::main(),
            },
        ))
    }

    fn failure(error: AppError) -> AppResult<CanonicalDownloadSubmissionOutcome> {
        Err(error)
    }

    fn result_label_for(result: &AppResult<CanonicalDownloadSubmissionOutcome>) -> String {
        let counters = recorded_counters(|| {
            record_grab_submission_outcome(
                GrabTrigger::Rss,
                &MediaFacet::Series,
                Some("nzb"),
                result,
            )
        });
        let submissions = series(&counters, GRAB_SUBMISSIONS_TOTAL);
        assert_eq!(
            submissions.len(),
            1,
            "exactly one submission series per call: {counters:?}"
        );
        submissions[0]
            .1
            .get("result")
            .expect("result label present")
            .clone()
    }

    #[test]
    fn every_submission_outcome_maps_to_its_result_label() {
        assert_eq!(result_label_for(&accepted(true)), RESULT_GRABBED);
        assert_eq!(result_label_for(&accepted(false)), RESULT_REUSED);
        assert_eq!(result_label_for(&conflict()), RESULT_CONFLICT);
        // The two deferrable failures: the client was unavailable, and the
        // request may have been accepted with the response lost. Both are
        // retried without burning the release, so neither may read as `failed`.
        assert_eq!(
            result_label_for(&failure(AppError::DownloadSubmitUnavailable(
                "client offline".to_string()
            ))),
            RESULT_DEFERRED
        );
        assert_eq!(
            result_label_for(&failure(AppError::DownloadSubmitFailoverExhausted(
                "every client failed".to_string()
            ))),
            RESULT_DEFERRED
        );
        assert_eq!(
            result_label_for(&failure(AppError::DownloadSubmitAmbiguous(
                "response lost".to_string()
            ))),
            RESULT_DEFERRED
        );
        assert_eq!(
            result_label_for(&failure(AppError::Validation("bad request".to_string()))),
            RESULT_FAILED
        );
        assert_eq!(
            result_label_for(&failure(AppError::DownloadSubmitRejected(
                "client said no".to_string()
            ))),
            RESULT_FAILED
        );
    }

    #[test]
    fn submission_counter_carries_trigger_and_facet() {
        let counters = recorded_counters(|| {
            record_grab_submission_outcome(
                GrabTrigger::SeasonPack,
                &MediaFacet::Anime,
                Some("nzbgeek"),
                &conflict(),
            );
        });

        let submissions = series(&counters, GRAB_SUBMISSIONS_TOTAL);
        assert_eq!(submissions.len(), 1);
        let (_, labels, value) = submissions[0];
        assert_eq!(*value, 1);
        assert_eq!(
            labels.get("trigger").map(String::as_str),
            Some("season_pack")
        );
        assert_eq!(labels.get("facet").map(String::as_str), Some("anime"));
        assert_eq!(labels.get("result").map(String::as_str), Some("conflict"));
    }

    #[test]
    fn grabs_total_is_emitted_only_for_a_new_submission() {
        for result in [
            accepted(false),
            conflict(),
            failure(AppError::DownloadSubmitUnavailable("offline".to_string())),
            failure(AppError::Validation("bad".to_string())),
        ] {
            let counters = recorded_counters(|| {
                record_grab_submission_outcome(
                    GrabTrigger::Auto,
                    &MediaFacet::Movie,
                    Some("nzbgeek"),
                    &result,
                );
            });
            assert!(
                series(&counters, GRABS_TOTAL).is_empty(),
                "non-grabbed outcome must not count as a grab: {counters:?}"
            );
        }

        let counters = recorded_counters(|| {
            record_grab_submission_outcome(
                GrabTrigger::Auto,
                &MediaFacet::Movie,
                Some("nzbgeek"),
                &accepted(true),
            );
        });
        let grabs = series(&counters, GRABS_TOTAL);
        assert_eq!(grabs.len(), 1);
        let (_, labels, value) = grabs[0];
        assert_eq!(*value, 1);
        assert_eq!(labels.get("indexer").map(String::as_str), Some("nzbgeek"));
        assert_eq!(labels.get("facet").map(String::as_str), Some("movie"));
        assert_eq!(labels.get("trigger").map(String::as_str), Some("auto"));
    }

    #[test]
    fn a_direct_grab_is_grabbed_on_success_and_classified_like_a_canonical_failure() {
        let counters = recorded_counters(|| {
            record_direct_grab_outcome(
                GrabTrigger::Manual,
                &MediaFacet::Series,
                Some("nzbgeek"),
                &Ok(grab_result()),
            );
        });
        let submissions = series(&counters, GRAB_SUBMISSIONS_TOTAL);
        assert_eq!(submissions.len(), 1, "{counters:?}");
        assert_eq!(
            submissions[0].1.get("result").map(String::as_str),
            Some(RESULT_GRABBED)
        );
        let grabs = series(&counters, GRABS_TOTAL);
        assert_eq!(grabs.len(), 1, "{counters:?}");
        let (_, labels, value) = grabs[0];
        assert_eq!(*value, 1);
        assert_eq!(labels.get("indexer").map(String::as_str), Some("nzbgeek"));
        assert_eq!(labels.get("facet").map(String::as_str), Some("series"));
        assert_eq!(labels.get("trigger").map(String::as_str), Some("manual"));

        for (error, expected) in [
            (
                AppError::DownloadSubmitUnavailable("offline".to_string()),
                RESULT_DEFERRED,
            ),
            (
                AppError::DownloadSubmitRejected("client said no".to_string()),
                RESULT_FAILED,
            ),
        ] {
            let counters = recorded_counters(|| {
                record_direct_grab_outcome(
                    GrabTrigger::Manual,
                    &MediaFacet::Series,
                    Some("nzbgeek"),
                    &Err(error),
                );
            });
            let submissions = series(&counters, GRAB_SUBMISSIONS_TOTAL);
            assert_eq!(submissions.len(), 1, "{counters:?}");
            assert_eq!(
                submissions[0].1.get("result").map(String::as_str),
                Some(expected)
            );
            assert!(
                series(&counters, GRABS_TOTAL).is_empty(),
                "a failed direct grab must not count as a grab: {counters:?}"
            );
        }
    }

    #[test]
    fn missing_or_blank_indexer_falls_back_to_unknown() {
        for indexer in [None, Some(""), Some("   ")] {
            let counters = recorded_counters(|| {
                record_grab_submission_outcome(
                    GrabTrigger::Manual,
                    &MediaFacet::Movie,
                    indexer,
                    &accepted(true),
                );
            });
            let grabs = series(&counters, GRABS_TOTAL);
            assert_eq!(grabs.len(), 1);
            assert_eq!(
                grabs[0].1.get("indexer").map(String::as_str),
                Some(UNKNOWN_INDEXER),
                "indexer {indexer:?} should fall back to unknown"
            );
        }
    }

    #[test]
    fn trigger_labels_are_unique_snake_case() {
        let triggers = [
            GrabTrigger::Rss,
            GrabTrigger::Auto,
            GrabTrigger::SeasonPack,
            GrabTrigger::Pending,
            GrabTrigger::Manual,
        ];
        let labels: std::collections::BTreeSet<&str> =
            triggers.iter().map(|trigger| trigger.as_str()).collect();
        assert_eq!(
            labels.len(),
            triggers.len(),
            "trigger labels must be unique"
        );
        for label in labels {
            assert!(
                !label.is_empty()
                    && label.chars().all(|c| c.is_ascii_lowercase() || c == '_')
                    && !label.starts_with('_')
                    && !label.ends_with('_'),
                "trigger label {label:?} is not snake_case"
            );
        }
    }
}
