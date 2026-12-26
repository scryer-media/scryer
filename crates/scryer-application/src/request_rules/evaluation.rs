//! Evaluating one request draft, and recording why.
//!
//! This is the only path that turns rules into a verdict. Submit, edit, and
//! pre-flight all come through here with different [`RequestEvaluationPurpose`]s
//! and identical everything else, which is what makes "identical drafts yield
//! identical decisions" a property of the code rather than a promise.
//!
//! # Nothing here may fail the caller
//!
//! A request rule is a convenience layered over a flow that worked without it.
//! With no enabled rule covering the library, the library's existing
//! Auto-Approve permission decides. Once an enabled rule covers the library,
//! anything that keeps the rules from speaking (facts that cannot be
//! assembled, an engine that fails, an engine generation that could not be
//! rebuilt) holds the request for a human: a rule that might have denied it
//! must not be skipped. Trace persistence is best effort: a failed trace write
//! must not change the verdict already reached by policy.

use chrono::Utc;
use scryer_domain::{
    Id, Library, LibraryPermission, RequestDecisionOutcome, RequestRuleDecisionRecord, User,
};
use scryer_rules::request::{REQUEST_INPUT_SCHEMA_VERSION, RequestReportVote, RequestVote};
use serde::Serialize;

use crate::helpers::{HashDomain, blake3_identity_hex};
use crate::media_requests::snapshot::MediaRequestMetadataSnapshot;
use crate::request_rules::RequestHoldReason;
use crate::request_rules::arbitration::{
    ArbitratedShaping, Arbitration, RequestFallback, ScopedError, ScopedVote, arbitrate,
};
use crate::request_rules::facts::{RequestDraft, build_request_input};
use crate::{AppResult, AppUseCase};
use scryer_rules::request_actions::{RequestActionHead, RequestHeadValue, RequestShaping};

/// Prefix on the `request_id` of a trace that an older build wrote for a
/// pre-flight preview.
///
/// Pre-flight no longer writes a trace. Rows carrying this prefix are left over
/// from builds that did, and housekeeping removes them.
pub const PREFLIGHT_REQUEST_ID_PREFIX: &str = "preflight:";

/// Which call is asking.
#[derive(Clone, Debug)]
pub enum RequestEvaluationPurpose {
    /// A preview: nothing is persisted, not even a trace. The dialog runs it
    /// on every debounced change, and no request row exists to explain.
    Preflight,
    /// The request has just been submitted.
    Submit { request_id: String },
    /// A pending request was edited and is being re-judged.
    Resubmit { request_id: String },
}

impl RequestEvaluationPurpose {
    /// The request the trace explains, or `None` when this evaluation keeps
    /// no trace.
    fn trace_request_id(&self) -> Option<&str> {
        match self {
            Self::Preflight => None,
            Self::Submit { request_id } | Self::Resubmit { request_id } => Some(request_id),
        }
    }
}

/// One reason, as it is safe to show a requester: a stable code and the name of
/// the rule that produced it. Rule bodies never leave this layer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RequestDecisionReason {
    pub code: String,
    pub origin: RequestReasonOrigin,
    pub rule_name: String,
}

/// Who a reason comes from. Both kinds travel as one list of codes, and an
/// author may write any text, one of Scryer's own codes included.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RequestReasonOrigin {
    /// The rule's author wrote the code.
    Rule,
    /// Scryer held the rule. `None` for a code this build does not know, which
    /// a stored decision may carry.
    Hold(Option<RequestHoldReason>),
}

impl RequestReasonOrigin {
    /// `held` is the vote's own flag; the code alone does not tell.
    pub fn of(code: &str, held: bool) -> Self {
        if held {
            Self::Hold(RequestHoldReason::parse(code))
        } else {
            Self::Rule
        }
    }
}

/// The answer, plus everything the caller needs to act on it and everything the
/// trace already recorded.
#[derive(Clone, Debug)]
pub struct RequestEvaluation {
    /// The recorded trace's id, when one was written.
    pub decision_id: Option<String>,
    /// What the rules concluded.
    pub policy_outcome: RequestDecisionOutcome,
    /// What actually happens.
    pub effective_outcome: RequestDecisionOutcome,
    pub fallback_reason: Option<String>,
    pub deciding_rule_set_ids: Vec<String>,
    /// Tags that can actually land: the subset of [`Self::emitted_tags`] the
    /// title tag registry defines. Filtering happens once, here, so the pending
    /// row, the pre-flight banner, the resolution event and the approval all
    /// read the same list and none of them can promise a label that will be
    /// dropped later. Empty on a denial, which no approval can follow.
    pub tags: Vec<String>,
    /// Every tag the rules emitted, defined or not.
    ///
    /// The decision trace keeps this list rather than [`Self::tags`] so an
    /// operator reading the trace can see the label they have not defined yet;
    /// that is the only way to find out why a rule's tag never appeared.
    pub emitted_tags: Vec<String>,
    pub reasons: Vec<RequestDecisionReason>,
    /// False when no enabled rule covers the library, so the Auto-Approve
    /// permission alone decided and no trace was written. True whenever
    /// enabled rules were to be consulted, including when they could not be.
    pub rules_consulted: bool,
    /// True when the metadata snapshot could not be fully established, so some
    /// facts were unknown.
    pub metadata_partial: bool,
    /// What the rules set for the approval to write, each value attributed to
    /// its rule set. On manual review it is what the approver form prefills.
    pub shaping: ArbitratedShaping,
    /// [`Self::shaping`] checked against this request and resolved to what an
    /// approval writes. Applied only on an automatic approval.
    pub resolved_shaping: ResolvedShaping,
}

/// Shaping values checked against one request, in the form an approval
/// writes them. Each `None` keeps what the requester asked for.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ResolvedShaping {
    /// The quality profile id and name the rule named.
    pub quality_profile: Option<(String, String)>,
    /// `Some(None)` keeps the title forever.
    pub lease_days: Option<Option<i64>>,
    /// The normalized monitor type.
    pub monitor_type: Option<String>,
    /// The seasons to monitor, sorted and without repeats. An approval writes
    /// them as an `advanced` selection in place of the requester's own pick.
    pub monitor_seasons: Option<Vec<i32>>,
    pub required_audio_languages: Option<Vec<String>>,
    pub preferred_audio_languages: Option<Vec<String>>,
    /// The keys of the library's added quality profiles the rules switch off
    /// for the title the approval creates, each once.
    pub disabled_quality_profiles: Option<Vec<scryer_domain::ProfileSlot>>,
}

impl RequestEvaluation {
    /// Held for a human because enabled rules should have been consulted and
    /// could not be.
    fn held_on_error(metadata_partial: bool) -> Self {
        Self {
            decision_id: None,
            policy_outcome: RequestDecisionOutcome::ManualReview,
            effective_outcome: RequestDecisionOutcome::ManualReview,
            fallback_reason: Some(RequestFallback::Error.as_str().to_string()),
            deciding_rule_set_ids: Vec::new(),
            tags: Vec::new(),
            emitted_tags: Vec::new(),
            reasons: Vec::new(),
            rules_consulted: true,
            metadata_partial,
            shaping: ArbitratedShaping::default(),
            resolved_shaping: ResolvedShaping::default(),
        }
    }
}

// ── The recorded vote shape ─────────────────────────────────────────────────

/// One row of `request_rule_decisions.votes_json`.
///
/// `vote` is `null` exactly when `error` is set: a rule that failed produced no
/// vote, and rendering that as an abstain would tell an approver the rule looked
/// and had no opinion. The rule's name and revision ride along so the trace can
/// be read without joining back to the rule sets, which may have been edited or
/// deleted since: the trace outlives the rule.
#[derive(Clone, Debug, Serialize)]
pub struct RecordedVote {
    pub rule_set_id: String,
    pub rule_set_name: String,
    pub revision_number: i64,
    pub content_hash: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vote: Option<&'static str>,
    pub held: bool,
    pub reason_codes: Vec<String>,
    pub tags: Vec<String>,
    /// What the rule's shaping heads set.
    #[serde(skip_serializing_if = "RequestShaping::is_empty")]
    pub shaping: RequestShaping,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub notify: Option<String>,
    /// What a report rule said about a bad-file report: `mark_bad`,
    /// `reject_report` or `conflict`. Absent when it said nothing.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub report_vote: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

const fn report_vote_name(vote: RequestReportVote) -> Option<&'static str> {
    match vote {
        RequestReportVote::Abstain => None,
        RequestReportVote::MarkBad => Some("mark_bad"),
        RequestReportVote::Reject => Some("reject_report"),
        RequestReportVote::Conflict => Some("conflict"),
    }
}

const fn vote_name(vote: RequestVote) -> &'static str {
    match vote {
        RequestVote::Approve => "approve",
        RequestVote::Deny => "deny",
        RequestVote::Manual => "manual",
        RequestVote::Abstain => "abstain",
    }
}

/// The hash a rule trace records of the input its rules saw. An input that
/// cannot be encoded is an error, never the hash of an empty input.
#[expect(clippy::disallowed_methods, reason = "hashed")]
pub(crate) fn request_rule_input_hash(
    input: &scryer_rules::request::RequestInput,
) -> Result<String, crate::helpers::IdentityEncodeError> {
    // serde_json on purpose: hashed.
    Ok(blake3_identity_hex(
        HashDomain::RequestRuleInput,
        serde_json::to_string(input)?,
    ))
}

pub(crate) fn recorded_votes(votes: &[ScopedVote], errors: &[ScopedError]) -> Vec<RecordedVote> {
    let mut recorded: Vec<RecordedVote> = votes
        .iter()
        .map(|vote| RecordedVote {
            rule_set_id: vote.rule_set_id.clone(),
            rule_set_name: vote.rule_set_name.clone(),
            revision_number: vote.revision_number,
            content_hash: vote.content_hash.clone(),
            vote: Some(vote_name(vote.decision.vote)),
            held: vote.decision.held,
            reason_codes: vote.decision.reason_codes.clone(),
            tags: vote.decision.tags.clone(),
            shaping: vote.decision.shaping.clone(),
            notify: vote.decision.notify.clone(),
            report_vote: report_vote_name(vote.decision.report_vote),
            error: None,
        })
        .collect();
    recorded.extend(errors.iter().map(|error| RecordedVote {
        rule_set_id: error.rule_set_id.clone(),
        rule_set_name: error.rule_set_name.clone(),
        revision_number: error.revision_number,
        content_hash: error.content_hash.clone(),
        vote: None,
        held: false,
        reason_codes: Vec::new(),
        tags: Vec::new(),
        shaping: RequestShaping::default(),
        notify: None,
        report_vote: None,
        error: Some(error.message.clone()),
    }));
    recorded
}

// ── Evaluation ──────────────────────────────────────────────────────────────

impl AppUseCase {
    /// Evaluate a draft and record the trace.
    ///
    /// The caller passes the *enrichment's* snapshot rather than a request row,
    /// so pre-flight and submit share one metadata read — the caller
    /// obtained it from the staged record, so this read is shared.
    pub(crate) async fn evaluate_request_draft(
        &self,
        actor: &User,
        library: &Library,
        draft: &RequestDraft,
        snapshot: &MediaRequestMetadataSnapshot,
        purpose: RequestEvaluationPurpose,
    ) -> AppResult<RequestEvaluation> {
        let metadata_partial = snapshot.partial;
        let permission = self
            .has_library_permission(actor, &library.id, LibraryPermission::AutoApproveRequests)
            .await
            .unwrap_or(false);
        let cache = self.request_rules_engine_snapshot();
        if cache.unavailable {
            tracing::warn!(
                library_id = library.id.as_str(),
                "request rules engine generation is unavailable; holding the request"
            );
            return Ok(self.record_error_fallback(&purpose, metadata_partial).await);
        }
        let consulted: Vec<(String, crate::request_rules::engine::RequestRuleScope)> = cache
            .scopes_for_library(&library.id)
            .into_iter()
            .map(|(id, scope)| (id.clone(), scope.clone()))
            .collect();

        // No rule can speak about this library, so the Auto-Approve permission
        // decides. Building the fact document would cost a dozen repository
        // reads to reach the same verdict, so short-circuit without a trace:
        // no rule took part.
        if consulted.is_empty() {
            let arbitration = arbitrate(&[], &[], permission);
            return Ok(RequestEvaluation {
                decision_id: None,
                policy_outcome: arbitration.policy_outcome,
                effective_outcome: arbitration.policy_outcome,
                fallback_reason: arbitration
                    .fallback_reason
                    .map(|reason| reason.as_str().to_string()),
                deciding_rule_set_ids: arbitration.deciding_rule_set_ids.clone(),
                tags: Vec::new(),
                emitted_tags: Vec::new(),
                reasons: Vec::new(),
                rules_consulted: false,
                metadata_partial,
                shaping: ArbitratedShaping::default(),
                resolved_shaping: ResolvedShaping::default(),
            });
        }

        let evaluation_time = Utc::now();
        let context = match self
            .assemble_request_input_context(
                actor,
                library,
                draft,
                snapshot.clone(),
                evaluation_time,
                match &purpose {
                    RequestEvaluationPurpose::Resubmit { request_id } => Some(request_id.as_str()),
                    _ => None,
                },
                // Every loaded rule is evaluated; a fact family none of them
                // can read stays unread.
                cache.fact_reads,
            )
            .await
        {
            Ok(context) => context,
            Err(error) => {
                tracing::warn!(
                    library_id = library.id.as_str(),
                    error = %error,
                    "could not assemble request rule facts; holding the request"
                );
                return Ok(self.record_error_fallback(&purpose, metadata_partial).await);
            }
        };
        let input = build_request_input(context);
        // The hash exists for the trace alone, so an evaluation that keeps no
        // trace does not serialize the input to compute it.
        let input_hash = if purpose.trace_request_id().is_some() {
            match request_rule_input_hash(&input) {
                Ok(hash) => hash,
                Err(error) => {
                    tracing::warn!(
                        library_id = library.id.as_str(),
                        error = %error,
                        "could not encode request rule input; holding the request"
                    );
                    return Ok(self.record_error_fallback(&purpose, metadata_partial).await);
                }
            }
        } else {
            String::new()
        };

        let mut evaluator = cache.engine.evaluator();
        // Only the rules whose scope covers the library run: the votes and
        // errors of the rest would be dropped below anyway.
        let outcome = match evaluator.evaluate_in_scope(&input, |rule_set_id| {
            cache
                .scopes
                .get(rule_set_id)
                .is_some_and(|scope| scope.covers(&library.id))
        }) {
            Ok(outcome) => outcome,
            Err(error) => {
                tracing::warn!(
                    library_id = library.id.as_str(),
                    error = %error,
                    "request rule evaluation failed; holding the request"
                );
                return Ok(self.record_error_fallback(&purpose, metadata_partial).await);
            }
        };

        // Library scoping is applied here, on the votes, not on the engine:
        // see `request_rules::engine`.
        let mut votes: Vec<ScopedVote> = Vec::new();
        for record in &outcome.records {
            let Some(scope) = cache.scopes.get(&record.rule_set_id) else {
                continue;
            };
            if !scope.covers(&library.id) {
                continue;
            }
            votes.push(ScopedVote {
                rule_set_id: record.rule_set_id.clone(),
                rule_set_name: record.rule_set_name.clone(),
                revision_number: scope.revision_number,
                content_hash: scope.content_hash.clone(),
                decision: record.decision.clone(),
            });
        }
        let mut errors: Vec<ScopedError> = Vec::new();
        for (rule_set_id, scope) in &consulted {
            if let Some(message) = cache.load_errors.get(rule_set_id) {
                errors.push(ScopedError {
                    rule_set_id: rule_set_id.clone(),
                    rule_set_name: scope.name.clone(),
                    revision_number: scope.revision_number,
                    content_hash: scope.content_hash.clone(),
                    message: message.clone(),
                });
            }
        }
        for failure in &outcome.errors {
            let Some(scope) = cache.scopes.get(&failure.rule_set_id) else {
                continue;
            };
            if !scope.covers(&library.id) {
                continue;
            }
            errors.push(ScopedError {
                rule_set_id: failure.rule_set_id.clone(),
                rule_set_name: failure.rule_set_name.clone(),
                revision_number: scope.revision_number,
                content_hash: scope.content_hash.clone(),
                message: failure.message.clone(),
            });
        }

        let mut arbitration = arbitrate(&votes, &errors, permission);
        let resolved_shaping = self
            .resolve_request_shaping(draft, &library.id, &cache.scopes, &mut arbitration)
            .await;
        let mut effective_outcome = arbitration.policy_outcome;
        let mut fallback_reason = arbitration
            .fallback_reason
            .map(|reason| reason.as_str().to_string());
        // Tags land only through an approval, automatic or by a person later,
        // so a denial needs no registry read: its tags stay in the trace.
        let applicable_tags = if arbitration.policy_outcome == RequestDecisionOutcome::Deny {
            Vec::new()
        } else {
            match self
                .applicable_policy_tags(&purpose, &arbitration.tags)
                .await
            {
                Ok(tags) => tags,
                Err(error) => {
                    // An approval that cannot check its tags is held, so it
                    // cannot stamp a label the registry does not define. A
                    // request already waiting for a person keeps its own
                    // reason and waits without the tags.
                    if arbitration.policy_outcome == RequestDecisionOutcome::AutoApprove {
                        tracing::warn!(%error, "request rule tag registry unavailable; holding request");
                        effective_outcome = RequestDecisionOutcome::ManualReview;
                        fallback_reason = Some(RequestFallback::Error.as_str().to_string());
                    } else {
                        tracing::warn!(%error, "request rule tag registry unavailable; the request waits without its tags");
                    }
                    Vec::new()
                }
            }
        };

        let mut evaluation = RequestEvaluation {
            decision_id: None,
            policy_outcome: arbitration.policy_outcome,
            effective_outcome,
            fallback_reason,
            deciding_rule_set_ids: arbitration.deciding_rule_set_ids.clone(),
            tags: applicable_tags,
            emitted_tags: arbitration.tags.clone(),
            reasons: reason_views(&arbitration),
            rules_consulted: true,
            metadata_partial,
            shaping: arbitration.shaping.clone(),
            resolved_shaping,
        };
        evaluation.decision_id = self
            .record_request_decision(&purpose, &evaluation, &votes, &errors, &input_hash)
            .await;
        Ok(evaluation)
    }

    /// Check every agreed shaping value against this request, through the
    /// same validators an approver's override goes through, and resolve it to
    /// what an approval writes. A value that cannot apply is refused on the
    /// arbitration, which turns an approval into manual review.
    pub(crate) async fn resolve_request_shaping(
        &self,
        draft: &RequestDraft,
        library_id: &str,
        scopes: &std::collections::HashMap<String, crate::request_rules::engine::RequestRuleScope>,
        arbitration: &mut Arbitration,
    ) -> ResolvedShaping {
        let mut resolved = ResolvedShaping::default();
        let mut invalid: Vec<RequestActionHead> = Vec::new();
        let values: Vec<(RequestActionHead, RequestHeadValue, String)> = arbitration
            .shaping
            .values
            .iter()
            .map(|(head, shaped)| (*head, shaped.value.clone(), shaped.rule_set_id.clone()))
            .collect();
        for (head, value, rule_set_id) in values {
            let applied = match (head, value) {
                (RequestActionHead::SetQualityProfile, RequestHeadValue::Text(name)) => {
                    match self.quality_profile_by_name(&name).await {
                        Some(profile) => {
                            resolved.quality_profile = Some(profile);
                            true
                        }
                        None => false,
                    }
                }
                (RequestActionHead::SetLeaseDays, RequestHeadValue::Number(days)) => {
                    let days = (days != 0).then_some(days);
                    match crate::request_rules::validate_lease_days(days) {
                        Ok(days) => {
                            resolved.lease_days = Some(days);
                            true
                        }
                        Err(_) => false,
                    }
                }
                (RequestActionHead::SetMonitor, RequestHeadValue::Text(monitor)) => {
                    match shaped_monitor_type(draft, &monitor) {
                        Some(monitor) => {
                            resolved.monitor_type = Some(monitor);
                            true
                        }
                        None => false,
                    }
                }
                (RequestActionHead::SetMonitorSeasons, RequestHeadValue::Numbers(seasons)) => {
                    match shaped_monitor_seasons(draft, &seasons) {
                        Some(seasons) => {
                            resolved.monitor_seasons = Some(seasons);
                            true
                        }
                        None => false,
                    }
                }
                (RequestActionHead::SetRequiredAudioLanguages, RequestHeadValue::List(list)) => {
                    match crate::settings::runtime::validated_preference_languages(
                        "required audio language",
                        list,
                    ) {
                        Ok(list) => {
                            resolved.required_audio_languages = Some(list);
                            true
                        }
                        Err(_) => false,
                    }
                }
                (RequestActionHead::SetPreferredAudioLanguages, RequestHeadValue::List(list)) => {
                    match crate::settings::runtime::validated_preference_languages(
                        "preferred audio language",
                        list,
                    ) {
                        Ok(list) => {
                            resolved.preferred_audio_languages = Some(list);
                            true
                        }
                        Err(_) => false,
                    }
                }
                (RequestActionHead::DisableQualityProfiles, RequestHeadValue::List(names)) => {
                    let scope = scopes
                        .get(&rule_set_id)
                        .map(|scope| scope.library_ids.as_slice())
                        .unwrap_or_default();
                    match self
                        .added_quality_profiles_named(library_id, scope, &names)
                        .await
                    {
                        Some(keys) => {
                            resolved.disabled_quality_profiles = Some(keys);
                            true
                        }
                        None => false,
                    }
                }
                _ => false,
            };
            if !applied {
                invalid.push(head);
            }
        }
        arbitration.refuse_invalid_shaping(&invalid);
        resolved
    }

    /// The keys of the library's added quality profiles called `names`, or
    /// `None` when a name is not one the rule can switch off here, or the
    /// profiles cannot be read. The main quality profile is never one of
    /// them: it cannot be switched off.
    ///
    /// A name the library adds once gives its key. A name the library does
    /// not add, but another library in the rule's scope (`scope`, empty for
    /// every library) does, has nothing to switch off here and is skipped. A
    /// name no library in scope adds, or one two of this library's added
    /// profiles share, cannot apply. One read of every library's added
    /// profiles and the cached profile catalog, and none for an empty list.
    async fn added_quality_profiles_named(
        &self,
        library_id: &str,
        scope: &[String],
        names: &[String],
    ) -> Option<Vec<scryer_domain::ProfileSlot>> {
        if names.is_empty() {
            return Some(Vec::new());
        }
        let slots = match self
            .services
            .library
            .quality_profile_slots
            .list_all_library_profile_slots()
            .await
        {
            Ok(slots) => slots,
            Err(error) => {
                tracing::warn!(%error, "added quality profiles unavailable; holding a shaped request");
                return None;
            }
        };
        let settings = match self.load_quality_profile_settings().await {
            Ok(settings) => settings,
            Err(error) => {
                tracing::warn!(%error, "quality profiles unavailable; holding a shaped request");
                return None;
            }
        };
        let in_scope = |slot: &scryer_domain::LibraryProfileSlot| {
            scope.is_empty() || scope.iter().any(|id| id == &slot.library_id)
        };
        let mut keys: Vec<scryer_domain::ProfileSlot> = Vec::with_capacity(names.len());
        for name in names {
            let profile_ids: std::collections::HashSet<&str> =
                crate::request_rules::service::quality_profiles_named(&settings.profiles, name)
                    .map(|profile| profile.id.as_str())
                    .collect();
            let named = |slot: &&scryer_domain::LibraryProfileSlot| {
                profile_ids.contains(slot.quality_profile_id.as_str())
            };
            let mut here = slots
                .iter()
                .filter(|slot| slot.library_id == library_id)
                .filter(named);
            match (here.next(), here.next()) {
                (Some(slot), None) => {
                    if !keys.contains(&slot.profile_slot) {
                        keys.push(slot.profile_slot.clone());
                    }
                }
                (Some(_), Some(_)) => {
                    tracing::warn!(
                        profile = name.as_str(),
                        "more than one added quality profile has the name a rule switches off; holding a shaped request"
                    );
                    return None;
                }
                (None, _) => {
                    if !slots
                        .iter()
                        .filter(|slot| in_scope(slot))
                        .any(|slot| named(&slot))
                    {
                        return None;
                    }
                }
            }
        }
        Some(keys)
    }

    /// The id and name of the one quality profile called `name`, or `None`
    /// when none is, more than one is, or the profiles cannot be read.
    async fn quality_profile_by_name(&self, name: &str) -> Option<(String, String)> {
        let settings = match self.load_quality_profile_settings().await {
            Ok(settings) => settings,
            Err(error) => {
                tracing::warn!(%error, "quality profiles unavailable; holding a shaped request");
                return None;
            }
        };
        let mut matches =
            crate::request_rules::service::quality_profiles_named(&settings.profiles, name);
        let profile = matches.next()?;
        if matches.next().is_some() {
            tracing::warn!(
                profile = name,
                "more than one quality profile has the name a rule set; holding a shaped request"
            );
            return None;
        }
        Some((profile.id.clone(), profile.name.clone()))
    }

    /// The subset of `emitted` the title tag registry defines.
    ///
    /// Rules may name any label within the family's bounds, but a title only
    /// ever carries labels an administrator defined (the same gate
    /// `updateTitleTags` enforces). Dropping the rest here — once, at the
    /// source — is what keeps the pending row's "would be tagged" chip, the
    /// pre-flight banner, the resolution event and the approve dialog's prefill
    /// from promising a label that the approval would silently discard.
    ///
    /// The full list survives in the decision trace, which is where an operator
    /// goes to find out that the label needs defining.
    async fn applicable_policy_tags(
        &self,
        purpose: &RequestEvaluationPurpose,
        emitted: &[String],
    ) -> AppResult<Vec<String>> {
        if emitted.is_empty() {
            return Ok(Vec::new());
        }
        let undefined = self.undefined_title_tag_labels(emitted).await?;
        if undefined.is_empty() {
            return Ok(emitted.to_vec());
        }
        // Pre-flight runs on every debounced change in the request dialog, so
        // its copy of the same news is a debug line; a submit or an edit
        // happens once and deserves the operator's attention. Pre-flight has no
        // request id and keeps no trace, so its line carries no id.
        match purpose {
            RequestEvaluationPurpose::Preflight => tracing::debug!(
                dropped = ?undefined,
                "request rule tags are not defined in the tag registry; the preview shows the rest"
            ),
            RequestEvaluationPurpose::Submit { request_id }
            | RequestEvaluationPurpose::Resubmit { request_id } => {
                tracing::warn!(
                    request_id = request_id.as_str(),
                    dropped = ?undefined,
                    "request rule tags are not defined in the tag registry; applying the rest"
                )
            }
        }
        Ok(emitted
            .iter()
            .filter(|tag| !undefined.contains(tag))
            .cloned()
            .collect())
    }

    /// The trace write, best effort.
    ///
    /// A store that refuses the write must not fail a submission that has
    /// already happened; the warning is the operator's signal that traces are
    /// being lost. Returns the id of the record when it landed. A pre-flight
    /// writes nothing and returns `None`.
    async fn record_request_decision(
        &self,
        purpose: &RequestEvaluationPurpose,
        evaluation: &RequestEvaluation,
        votes: &[ScopedVote],
        errors: &[ScopedError],
        input_hash: &str,
    ) -> Option<String> {
        let request_id = purpose.trace_request_id()?;
        let now = Utc::now();
        let record = RequestRuleDecisionRecord {
            id: Id::new().0,
            request_id: request_id.to_string(),
            evaluated_at: now,
            effective_outcome: evaluation.effective_outcome,
            policy_outcome: evaluation.policy_outcome,
            fallback_reason: evaluation.fallback_reason.clone(),
            votes_json: scryer_codec::json::to_string(&recorded_votes(votes, errors))
                .unwrap_or_else(|_| "[]".to_string()),
            // The trace keeps everything the rules asked for, including labels
            // the registry does not define: it is the audit record, and an
            // operator hunting a tag that never appeared has nowhere else to
            // look. What actually lands is `evaluation.tags`.
            tags: evaluation.emitted_tags.clone(),
            shaping_json: (!evaluation.shaping.is_empty())
                .then(|| scryer_codec::json::to_string(&evaluation.shaping).ok())
                .flatten(),
            input_hash: input_hash.to_string(),
            input_schema_version: i64::from(REQUEST_INPUT_SCHEMA_VERSION),
            created_at: now,
        };
        match self
            .services
            .customization
            .request_rule_decisions
            .record(&record)
            .await
        {
            Ok(()) => Some(record.id),
            Err(error) => {
                tracing::warn!(
                    request_id = record.request_id.as_str(),
                    error = %error,
                    "could not record a request rule decision trace"
                );
                None
            }
        }
    }

    /// The path taken when enabled rules should have been consulted and could
    /// not be: the facts could not be assembled, the engine failed, or the
    /// engine generation could not be rebuilt after a rule mutation. The
    /// request is held for a human whatever the Auto-Approve permission says,
    /// because a rule that might have denied it never ran, and the trace says
    /// policy never got to speak.
    async fn record_error_fallback(
        &self,
        purpose: &RequestEvaluationPurpose,
        metadata_partial: bool,
    ) -> RequestEvaluation {
        let mut evaluation = RequestEvaluation::held_on_error(metadata_partial);
        evaluation.decision_id = self
            .record_request_decision(purpose, &evaluation, &[], &[], "")
            .await;
        evaluation
    }
}

/// The normalized monitor type a rule's `set_monitor` value gives this draft,
/// or `None` when it cannot apply: a value the facet does not have,
/// `advanced`, which needs a selection a rule cannot write, or any value on a
/// list movie, whose approval must keep the movie it selected.
pub(crate) fn shaped_monitor_type(draft: &RequestDraft, monitor: &str) -> Option<String> {
    if draft.origin.subscription_id().is_some()
        && draft.identity_fingerprint.starts_with("list-movie:")
    {
        return None;
    }
    crate::request_rules::service::shaping_monitor_for_facet(&draft.facet, monitor)
}

/// The seasons a rule's `set_monitor_seasons` value gives this draft, or
/// `None` when it cannot apply: a movie has no seasons, and a list movie's
/// approval must keep the movie it selected. Season numbers the title does
/// not have are kept; monitoring simply never matches them.
pub(crate) fn shaped_monitor_seasons(draft: &RequestDraft, seasons: &[i64]) -> Option<Vec<i32>> {
    if !crate::facet_definition(&draft.facet).has_episodes
        || (draft.origin.subscription_id().is_some()
            && draft.identity_fingerprint.starts_with("list-movie:"))
    {
        return None;
    }
    let mut seasons = seasons
        .iter()
        .map(|season| i32::try_from(*season).ok().filter(|season| *season >= 0))
        .collect::<Option<Vec<i32>>>()?;
    seasons.sort_unstable();
    seasons.dedup();
    (!seasons.is_empty()).then_some(seasons)
}

/// Reasons, narrowed to what a requester may see. Pre-flight returns exactly
/// this; the trace keeps the rule ids.
fn reason_views(arbitration: &Arbitration) -> Vec<RequestDecisionReason> {
    arbitration
        .reasons
        .iter()
        .map(|reason| RequestDecisionReason {
            code: reason.code.clone(),
            origin: RequestReasonOrigin::of(&reason.code, reason.held),
            rule_name: reason.rule_set_name.clone(),
        })
        .collect()
}
