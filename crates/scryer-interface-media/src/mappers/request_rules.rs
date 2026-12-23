//! Projections for the request-rule surface.
//!
//! Three of these are load-bearing rather than mechanical:
//!
//! - [`from_request_rule_decision`] takes a `redacted` flag and, when it is set,
//!   returns the trace **without its votes**. That is the same rule the
//!   pre-flight enforces by having no vote field at all, applied to a
//!   stored decision read back by the person it was about. `reasons` survives
//!   the redaction, because a requester who is told "denied" and nothing else
//!   has been told nothing.
//! - [`stored_votes`] parses `votes_json`. The recorded shape is written by the
//!   application layer with `&'static str` discriminants, so it cannot derive
//!   `Deserialize`; the mirror here is the one place that knows the wire names,
//!   and a `mode` or `vote` string this build does not recognize degrades to the
//!   safe reading rather than dropping the row.
//! - [`from_media_request_metadata`] reads the submit-time snapshot back through
//!   the *same* helpers the fact builder uses, so what an approver sees and what
//!   the rule saw cannot drift.

use super::*;

use scryer_application::request_rules::{
    MediaRequestPolicyFacts, RequestFallback, RequestHoldReason, RequestReasonOrigin,
    RequestRuleDecisionView, RequestRulePreviewResult as AppPreviewResult,
    RequestRuleSetDetail as AppRuleSetDetail, snapshot_age_rating, us_certification_label,
};
use scryer_application::{MediaRequestMetadataSnapshot, RequestPreflight};
use scryer_domain::{
    LifecycleClaim, LifecycleClaimKind, LifecycleClaimProducer, LifecycleClaimState,
    RequestDecisionOutcome, RequestRuleDecisionRecord,
};
use scryer_rules::request::{
    REQUEST_INPUT_SCHEMA_VERSION, RequestVote, certification_rank_for_label,
};
use scryer_rules::request_actions::{RequestActionHead, RequestHeadValue};

/// Revision numbers, lease windows, and counts are stored as `i64` but are small
/// by construction; saturating keeps a corrupt row from panicking a read.
fn to_graphql_int(value: i64) -> i32 {
    i32::try_from(value).unwrap_or(i32::MAX)
}

// ── Enum projections ────────────────────────────────────────────────────────

pub fn request_decision_outcome_value(
    outcome: RequestDecisionOutcome,
) -> RequestDecisionOutcomeValue {
    match outcome {
        RequestDecisionOutcome::AutoApprove => RequestDecisionOutcomeValue::AutoApprove,
        RequestDecisionOutcome::ManualReview => RequestDecisionOutcomeValue::ManualReview,
        RequestDecisionOutcome::Deny => RequestDecisionOutcomeValue::Deny,
    }
}

fn request_hold_reason_value(value: RequestHoldReason) -> RequestHoldReasonValue {
    match value {
        RequestHoldReason::MetadataUnavailable => RequestHoldReasonValue::MetadataUnavailable,
        RequestHoldReason::NotYetCollected => RequestHoldReasonValue::NotYetCollected,
        RequestHoldReason::CatalogUnavailable => RequestHoldReasonValue::CatalogUnavailable,
        RequestHoldReason::RequesterTitlesUnavailable => {
            RequestHoldReasonValue::RequesterTitlesUnavailable
        }
        RequestHoldReason::RequestHistoryUnavailable => {
            RequestHoldReasonValue::RequestHistoryUnavailable
        }
        RequestHoldReason::LifecycleClaimsUnavailable => {
            RequestHoldReasonValue::LifecycleClaimsUnavailable
        }
        RequestHoldReason::QualityProfileUnavailable => {
            RequestHoldReasonValue::QualityProfileUnavailable
        }
        RequestHoldReason::WatchlistNotSynced => RequestHoldReasonValue::WatchlistNotSynced,
        RequestHoldReason::WatchlistStale => RequestHoldReasonValue::WatchlistStale,
        RequestHoldReason::ListStoreUnreadable => RequestHoldReasonValue::ListStoreUnreadable,
        RequestHoldReason::ListExclusionsUnavailable => {
            RequestHoldReasonValue::ListExclusionsUnavailable
        }
        RequestHoldReason::StorageRootUnavailable => RequestHoldReasonValue::StorageRootUnavailable,
        RequestHoldReason::StorageNotSampled => RequestHoldReasonValue::StorageNotSampled,
        RequestHoldReason::StorageSampleStale => RequestHoldReasonValue::StorageSampleStale,
        RequestHoldReason::StorageCapacityUnavailable => {
            RequestHoldReasonValue::StorageCapacityUnavailable
        }
    }
}

fn request_fallback_value(value: RequestFallback) -> RequestFallbackValue {
    match value {
        RequestFallback::RuleManual => RequestFallbackValue::RuleManual,
        RequestFallback::Held => RequestFallbackValue::Held,
        RequestFallback::Error => RequestFallbackValue::Error,
        RequestFallback::NoRuleMatched => RequestFallbackValue::NoRuleMatched,
        RequestFallback::LibraryPermission => RequestFallbackValue::LibraryPermission,
        RequestFallback::ShapingConflict => RequestFallbackValue::ShapingConflict,
        RequestFallback::ShapingInvalid => RequestFallbackValue::ShapingInvalid,
        RequestFallback::ReportConflict => RequestFallbackValue::ReportConflict,
    }
}

/// The typed form of a recorded fallback code, unknown ones left out.
fn request_fallback(code: Option<&str>) -> Option<RequestFallbackValue> {
    code.and_then(RequestFallback::parse)
        .map(request_fallback_value)
}

fn request_reason(
    code: String,
    origin: RequestReasonOrigin,
    rule_name: String,
) -> RequestPreflightReason {
    let (kind, hold_reason) = match origin {
        RequestReasonOrigin::Rule => (RequestReasonKindValue::Rule, None),
        RequestReasonOrigin::Hold(reason) => (
            RequestReasonKindValue::Hold,
            reason.map(request_hold_reason_value),
        ),
    };
    RequestPreflightReason {
        code,
        kind,
        hold_reason,
        rule_name,
    }
}

pub fn request_decision_outcome_into_application(
    outcome: RequestDecisionOutcomeValue,
) -> RequestDecisionOutcome {
    match outcome {
        RequestDecisionOutcomeValue::AutoApprove => RequestDecisionOutcome::AutoApprove,
        RequestDecisionOutcomeValue::ManualReview => RequestDecisionOutcome::ManualReview,
        RequestDecisionOutcomeValue::Deny => RequestDecisionOutcome::Deny,
    }
}

pub fn request_vote_value(vote: RequestVote) -> RequestVoteValue {
    match vote {
        RequestVote::Approve => RequestVoteValue::Approve,
        RequestVote::Deny => RequestVoteValue::Deny,
        RequestVote::Manual => RequestVoteValue::Manual,
        RequestVote::Abstain => RequestVoteValue::Abstain,
    }
}

pub fn request_action_head_value(head: RequestActionHead) -> RequestActionHeadValue {
    match head {
        RequestActionHead::Approve => RequestActionHeadValue::Approve,
        RequestActionHead::Deny => RequestActionHeadValue::Deny,
        RequestActionHead::Manual => RequestActionHeadValue::Manual,
        RequestActionHead::SetQualityProfile => RequestActionHeadValue::SetQualityProfile,
        RequestActionHead::SetLeaseDays => RequestActionHeadValue::SetLeaseDays,
        RequestActionHead::SetMonitor => RequestActionHeadValue::SetMonitor,
        RequestActionHead::SetMonitorSeasons => RequestActionHeadValue::SetMonitorSeasons,
        RequestActionHead::SetRequiredAudioLanguages => {
            RequestActionHeadValue::SetRequiredAudioLanguages
        }
        RequestActionHead::SetPreferredAudioLanguages => {
            RequestActionHeadValue::SetPreferredAudioLanguages
        }
        RequestActionHead::DisableQualityProfiles => RequestActionHeadValue::DisableQualityProfiles,
        RequestActionHead::AddTags => RequestActionHeadValue::AddTags,
        RequestActionHead::Notify => RequestActionHeadValue::Notify,
        RequestActionHead::MarkBad => RequestActionHeadValue::MarkBad,
        RequestActionHead::RejectReport => RequestActionHeadValue::RejectReport,
    }
}

fn lifecycle_claim_producer_value(producer: LifecycleClaimProducer) -> LifecycleClaimProducerValue {
    match producer {
        LifecycleClaimProducer::RequestLease => LifecycleClaimProducerValue::RequestLease,
    }
}

fn lifecycle_claim_kind_value(kind: LifecycleClaimKind) -> LifecycleClaimKindValue {
    match kind {
        LifecycleClaimKind::RetainUntil => LifecycleClaimKindValue::RetainUntil,
    }
}

fn lifecycle_claim_state_value(state: LifecycleClaimState) -> LifecycleClaimStateValue {
    match state {
        LifecycleClaimState::Dormant => LifecycleClaimStateValue::Dormant,
        LifecycleClaimState::Active => LifecycleClaimStateValue::Active,
        LifecycleClaimState::Expired => LifecycleClaimStateValue::Expired,
        LifecycleClaimState::Released => LifecycleClaimStateValue::Released,
        LifecycleClaimState::Converted => LifecycleClaimStateValue::Converted,
    }
}

// ── Rule sets and revisions ─────────────────────────────────────────────────

/// `decision_count` is supplied by the caller rather than read here: the list
/// view wants one count per rule, and a mapper has no repository.
pub fn from_request_rule_set(
    rule_set: &scryer_domain::RequestRuleSet,
    decision_count: u64,
    declared_actions: Option<RequestDeclaredActions>,
) -> RequestRuleSet {
    RequestRuleSet {
        declared_actions,
        id: ID::from(rule_set.id.clone()),
        name: rule_set.name.clone(),
        description: rule_set.description.clone(),
        enabled: rule_set.enabled,
        library_ids: rule_set.library_ids.clone(),
        current_revision_number: to_graphql_int(rule_set.current_revision_number),
        decision_count: to_graphql_int(i64::try_from(decision_count).unwrap_or(i64::MAX)),
        created_at: rule_set.created_at,
        updated_at: rule_set.updated_at,
    }
}

/// The stored source always carries the system-assigned package declaration and
/// the rego.v1 import; both are stripped here so what the editor shows is what
/// the author wrote.
pub fn from_request_rule_revision(
    revision: scryer_domain::RequestRuleRevision,
) -> RequestRuleRevision {
    RequestRuleRevision {
        id: ID::from(revision.id),
        rule_set_id: ID::from(revision.rule_set_id),
        revision_number: to_graphql_int(revision.revision_number),
        rego_source: scryer_rules::strip_editor_source(&revision.rego_source),
        source_content_hash: revision.source_content_hash,
        created_by: revision.created_by.map(ID::from),
        created_at: revision.created_at,
    }
}

/// What a source can do, projected. Lease days saturate like every other
/// small stored integer.
pub fn from_request_declared_actions(
    declared: scryer_rules::request_actions::RequestDeclaredActions,
) -> RequestDeclaredActions {
    RequestDeclaredActions {
        heads: declared
            .heads
            .into_iter()
            .map(request_action_head_value)
            .collect(),
        quality_profiles: declared.quality_profiles,
        lease_days: declared
            .lease_days
            .into_iter()
            .map(to_graphql_int)
            .collect(),
        monitors: declared.monitors,
        monitor_seasons: declared
            .monitor_seasons
            .into_iter()
            .map(to_graphql_int)
            .collect(),
        required_audio_languages: declared.required_audio_languages,
        preferred_audio_languages: declared.preferred_audio_languages,
        disabled_quality_profiles: declared.disabled_quality_profiles,
        add_tags: declared.add_tags,
        notifications: declared.notifications,
    }
}

/// `with_declared_actions` is the caller's look-ahead: the scan parses the
/// source, so it runs only when a selection asks for the rule set's.
pub fn from_request_rule_set_detail(
    detail: AppRuleSetDetail,
    decision_count: u64,
    with_declared_actions: bool,
) -> RequestRuleSetDetail {
    let declared_actions = with_declared_actions
        .then(|| detail.declared_actions())
        .flatten()
        .map(from_request_declared_actions);
    RequestRuleSetDetail {
        rule_set: from_request_rule_set(&detail.rule_set, decision_count, declared_actions),
        revision: from_request_rule_revision(detail.revision),
        builder_model: detail.builder_model.map(async_graphql::Json),
    }
}

// ── Shaping ─────────────────────────────────────────────────────────────────

fn shaped_text(shaped: &scryer_application::ShapedValue) -> Option<RequestShapedText> {
    match &shaped.value {
        RequestHeadValue::Text(value) => Some(RequestShapedText {
            value: value.clone(),
            rule_set_name: shaped.rule_set_name.clone(),
        }),
        _ => None,
    }
}

fn shaped_number(shaped: &scryer_application::ShapedValue) -> Option<RequestShapedNumber> {
    match &shaped.value {
        RequestHeadValue::Number(value) => Some(RequestShapedNumber {
            value: to_graphql_int(*value),
            rule_set_name: shaped.rule_set_name.clone(),
        }),
        _ => None,
    }
}

fn shaped_text_list(shaped: &scryer_application::ShapedValue) -> Option<RequestShapedTextList> {
    match &shaped.value {
        RequestHeadValue::List(value) => Some(RequestShapedTextList {
            value: value.clone(),
            rule_set_name: shaped.rule_set_name.clone(),
        }),
        _ => None,
    }
}

fn shaped_number_list(shaped: &scryer_application::ShapedValue) -> Option<RequestShapedNumberList> {
    match &shaped.value {
        RequestHeadValue::Numbers(value) => Some(RequestShapedNumberList {
            value: value.iter().copied().map(to_graphql_int).collect(),
            rule_set_name: shaped.rule_set_name.clone(),
        }),
        _ => None,
    }
}

/// Project arbitrated shaping, or `None` when the rules changed nothing.
///
/// `with_notifications` is false on every requester surface: a notification
/// is written for the people told about the request, not the requester.
pub fn from_arbitrated_shaping(
    shaping: &scryer_application::ArbitratedShaping,
    with_notifications: bool,
) -> Option<RequestShaping> {
    let value = |head| shaping.value(head);
    let projected = RequestShaping {
        quality_profile: value(RequestActionHead::SetQualityProfile).and_then(shaped_text),
        lease_days: value(RequestActionHead::SetLeaseDays).and_then(shaped_number),
        monitor: value(RequestActionHead::SetMonitor).and_then(shaped_text),
        monitor_seasons: value(RequestActionHead::SetMonitorSeasons).and_then(shaped_number_list),
        required_audio_languages: value(RequestActionHead::SetRequiredAudioLanguages)
            .and_then(shaped_text_list),
        preferred_audio_languages: value(RequestActionHead::SetPreferredAudioLanguages)
            .and_then(shaped_text_list),
        disabled_quality_profiles: value(RequestActionHead::DisableQualityProfiles)
            .and_then(shaped_text_list),
        notifications: if with_notifications {
            shaping
                .notifications
                .iter()
                .filter_map(shaped_text)
                .collect()
        } else {
            Vec::new()
        },
        conflicts: shaping
            .conflicts
            .iter()
            .map(|refusal| request_action_head_value(refusal.head))
            .collect(),
        invalid: shaping
            .invalid
            .iter()
            .map(|refusal| request_action_head_value(refusal.head))
            .collect(),
    };
    (projected != RequestShaping::default()).then_some(projected)
}

/// The shaping a stored trace recorded. An unreadable document reads as no
/// shaping, like an unreadable vote table: the outcome columns stay true.
fn stored_shaping(shaping_json: Option<&str>) -> Option<scryer_application::ArbitratedShaping> {
    shaping_json.and_then(|json| scryer_codec::json::from_str(json).ok())
}

/// One rule's shaping, attributed to that rule, as a preview shows it.
fn preview_shaping(
    result: &AppPreviewResult,
    rule_set_name: &str,
) -> scryer_application::ArbitratedShaping {
    let attributed = |value: RequestHeadValue| scryer_application::ShapedValue {
        value,
        rule_set_id: result.rule_set_id.clone(),
        rule_set_name: rule_set_name.to_string(),
    };
    let mut shaping = scryer_application::ArbitratedShaping::default();
    for head in RequestActionHead::shaping() {
        if let Some(value) = result.shaping.get(head) {
            shaping.values.insert(head, attributed(value));
        }
    }
    if let Some(text) = &result.notify {
        shaping
            .notifications
            .push(attributed(RequestHeadValue::Text(text.clone())));
    }
    shaping
}

// ── Decision traces ─────────────────────────────────────────────────────────

/// The `votes_json` row shape, mirrored for reading.
///
/// Every field is defaulted: a trace written by a newer build with extra fields
/// still reads, and one written by an older build without `tags` reads as
/// untagged rather than failing the whole decision.
#[derive(serde::Deserialize)]
struct StoredVote {
    #[serde(default)]
    rule_set_id: String,
    #[serde(default)]
    rule_set_name: String,
    #[serde(default)]
    revision_number: i64,
    #[serde(default)]
    vote: Option<String>,
    #[serde(default)]
    held: bool,
    #[serde(default)]
    reason_codes: Vec<String>,
    #[serde(default)]
    tags: Vec<String>,
    #[serde(default)]
    error: Option<String>,
}

fn request_vote_from_storage(value: &str) -> Option<RequestVoteValue> {
    match value {
        "approve" => Some(RequestVoteValue::Approve),
        "deny" => Some(RequestVoteValue::Deny),
        "manual" => Some(RequestVoteValue::Manual),
        "abstain" => Some(RequestVoteValue::Abstain),
        _ => None,
    }
}

/// Parse the stored vote table. An unparseable document reads as *no votes*,
/// never as an error: the outcome and the fallback reason are stored in their
/// own columns and stay true even when the trace's detail cannot be read.
fn stored_votes(votes_json: &str) -> Vec<RequestRuleVote> {
    scryer_codec::json::from_str::<Vec<StoredVote>>(votes_json)
        .unwrap_or_default()
        .into_iter()
        .map(|vote| RequestRuleVote {
            rule_set_id: ID::from(vote.rule_set_id),
            rule_set_name: vote.rule_set_name,
            revision_number: to_graphql_int(vote.revision_number),
            vote: vote.vote.as_deref().and_then(request_vote_from_storage),
            held: vote.held,
            reason_codes: vote.reason_codes,
            tags: vote.tags,
            error: vote.error,
        })
        .collect()
}

fn reasons_from_votes(votes: &[RequestRuleVote]) -> Vec<RequestPreflightReason> {
    votes
        .iter()
        .flat_map(|vote| {
            vote.reason_codes.iter().map(|code| {
                request_reason(
                    code.clone(),
                    RequestReasonOrigin::of(code, vote.held),
                    vote.rule_set_name.clone(),
                )
            })
        })
        .collect()
}

/// Project one stored decision.
///
/// `redacted` is the requester view: the reasons and the verdict survive, the
/// vote table does not. It is a parameter rather than a second function so no
/// caller can reach the unredacted projection by forgetting to ask.
pub fn from_request_rule_decision(
    record: RequestRuleDecisionRecord,
    redacted: bool,
) -> RequestRuleDecision {
    let votes = stored_votes(&record.votes_json);
    let reasons = reasons_from_votes(&votes);
    let shaping = stored_shaping(record.shaping_json.as_deref())
        .and_then(|shaping| from_arbitrated_shaping(&shaping, !redacted));
    RequestRuleDecision {
        shaping,
        id: Some(ID::from(record.id)),
        request_id: Some(ID::from(record.request_id)),
        evaluated_at: record.evaluated_at,
        effective_outcome: request_decision_outcome_value(record.effective_outcome),
        policy_outcome: request_decision_outcome_value(record.policy_outcome),
        fallback: request_fallback(record.fallback_reason.as_deref()),
        fallback_reason: record.fallback_reason,
        votes: if redacted { Vec::new() } else { votes },
        reasons,
        tags: record.tags,
        input_schema_version: to_graphql_int(record.input_schema_version),
    }
}

pub fn from_request_rule_decision_view(view: RequestRuleDecisionView) -> RequestRuleDecision {
    from_request_rule_decision(view.record, view.redacted)
}

// ── Author-side preview ─────────────────────────────────────────────────────

/// The outcome one rule's vote contributes, on its own.
///
/// A preview runs a single matcher, so there is no arbitration across rules: an
/// approve previews as an auto-approval, a deny as a
/// denial, and everything uncertain — a manual, an abstain, a hold, a failure —
/// as manual review, which is the direction the real arbitration also takes.
fn preview_outcome(vote: Option<RequestVote>) -> RequestDecisionOutcome {
    match vote {
        Some(RequestVote::Approve) => RequestDecisionOutcome::AutoApprove,
        Some(RequestVote::Deny) => RequestDecisionOutcome::Deny,
        _ => RequestDecisionOutcome::ManualReview,
    }
}

/// Why a preview did not follow a vote, in the same vocabulary the stored
/// traces use.
fn preview_fallback_reason(result: &AppPreviewResult) -> Option<String> {
    if result.error.is_some() {
        return Some(scryer_application::FALLBACK_ERROR.to_string());
    }
    match result.vote {
        Some(RequestVote::Manual) if result.held => {
            Some(scryer_application::FALLBACK_HELD.to_string())
        }
        Some(RequestVote::Manual) => Some(scryer_application::FALLBACK_RULE_MANUAL.to_string()),
        Some(RequestVote::Abstain) => {
            Some(scryer_application::FALLBACK_NO_RULE_MATCHED.to_string())
        }
        _ => None,
    }
}

pub fn from_request_rule_preview_result(
    result: AppPreviewResult,
    rule_set_name: String,
) -> RequestRulePreviewPayload {
    let outcome = request_decision_outcome_value(preview_outcome(result.vote));
    let fallback_reason = preview_fallback_reason(&result);
    let shaping = from_arbitrated_shaping(&preview_shaping(&result, &rule_set_name), true);
    let reasons: Vec<RequestPreflightReason> = result
        .reasons
        .iter()
        .map(|reason| request_reason(reason.code.clone(), reason.origin, reason.rule_name.clone()))
        .collect();
    let vote = RequestRuleVote {
        rule_set_id: ID::from(result.rule_set_id.clone()),
        rule_set_name,
        // A preview always runs the revision currently in force; the trace's
        // revision number is not part of the preview result, and reporting a
        // guess would be worse than reporting nothing.
        revision_number: 0,
        vote: result.vote.map(request_vote_value),
        held: result.held,
        reason_codes: result
            .reasons
            .iter()
            .map(|reason| reason.code.clone())
            .collect(),
        tags: result.tags.clone(),
        error: result.error.clone(),
    };

    RequestRulePreviewPayload {
        rule_set_id: result.rule_set_id,
        source_content_hash: result.source_content_hash,
        decision: RequestRuleDecision {
            id: None,
            request_id: None,
            evaluated_at: result.evaluated_at,
            effective_outcome: outcome,
            policy_outcome: outcome,
            fallback: request_fallback(fallback_reason.as_deref()),
            fallback_reason,
            votes: vec![vote],
            reasons,
            tags: result.tags,
            input_schema_version: to_graphql_int(i64::from(REQUEST_INPUT_SCHEMA_VERSION)),
            shaping,
        },
        metadata_partial: result.metadata_partial,
        undefined_tags: result.undefined_tags,
        input_document: async_graphql::Json(
            scryer_codec::json::from_str(&result.input_json).unwrap_or(serde_json::Value::Null),
        ),
        report_vote: result.report_vote.map(|vote| match vote {
            scryer_rules::request::RequestReportVote::Abstain => RequestReportVoteValue::Abstain,
            scryer_rules::request::RequestReportVote::MarkBad => RequestReportVoteValue::MarkBad,
            scryer_rules::request::RequestReportVote::Reject => RequestReportVoteValue::Reject,
            scryer_rules::request::RequestReportVote::Conflict => RequestReportVoteValue::Conflict,
        }),
        report_outcome: result.report_outcome.map(|outcome| match outcome {
            scryer_application::request_rules::ReportVerdict::Review => {
                RequestReportOutcomeValue::Review
            }
            scryer_application::request_rules::ReportVerdict::Reject => {
                RequestReportOutcomeValue::Reject
            }
            scryer_application::request_rules::ReportVerdict::MarkBad => {
                RequestReportOutcomeValue::MarkBad
            }
        }),
    }
}

// ── Requester-side pre-flight ───────────────────────────────────────────────

pub fn from_request_preflight(preflight: RequestPreflight) -> RequestPreflightPayload {
    RequestPreflightPayload {
        outcome: request_decision_outcome_value(preflight.outcome),
        reasons: preflight
            .reasons
            .into_iter()
            .map(|reason| request_reason(reason.code, reason.origin, reason.rule_name))
            .collect(),
        tags: preflight.tags,
        metadata_partial: preflight.metadata_partial,
        fallback: request_fallback(preflight.fallback_reason.as_deref()),
        fallback_reason: preflight.fallback_reason,
        // The requester's own surface: values and conflicts, never a
        // notification.
        shaping: from_arbitrated_shaping(&preflight.shaping, false),
    }
}

// ── Claims ──────────────────────────────────────────────────────────────────

pub fn from_title_claim(claim: LifecycleClaim) -> TitleClaim {
    TitleClaim {
        id: ID::from(claim.id),
        title_id: ID::from(claim.title_id),
        library_id: ID::from(claim.library_id),
        producer: lifecycle_claim_producer_value(claim.producer),
        producer_ref: claim.producer_ref,
        kind: lifecycle_claim_kind_value(claim.kind),
        state: lifecycle_claim_state_value(claim.state),
        duration_days: claim.duration_days.map(to_graphql_int),
        starts_at: claim.starts_at,
        expires_at: claim.expires_at,
        created_by: claim.created_by.map(ID::from),
        created_at: claim.created_at,
        updated_at: claim.updated_at,
        released_reason: claim.released_reason,
    }
}

/// The lease view of a request: the days from the request row, the window from
/// the claim that actually holds the title.
pub fn from_media_request_lease(
    claim: &LifecycleClaim,
    requested_lease_days: Option<i64>,
    approved_lease_days: Option<i64>,
) -> MediaRequestLease {
    MediaRequestLease {
        requested_days: requested_lease_days.map(to_graphql_int),
        approved_days: approved_lease_days.map(to_graphql_int),
        state: lifecycle_claim_state_value(claim.state),
        starts_at: claim.starts_at,
        expires_at: claim.expires_at,
    }
}

// ── Submit-time metadata snapshot ───────────────────────────────────────────

/// Content ratings as the API shows them, for a request snapshot and a library
/// title alike.
pub fn content_rating_payloads(
    content_ratings: &[scryer_application::ContentRating],
) -> Vec<DiscoveryContentRatingPayload> {
    content_ratings
        .iter()
        .map(|rating| DiscoveryContentRatingPayload {
            country: rating.country.clone(),
            certifications: rating
                .certifications
                .iter()
                .map(|certification| DiscoveryContentCertificationPayload {
                    value: certification.value.clone(),
                    source: certification.source.clone(),
                    release_type: certification.release_type,
                })
                .collect(),
            age_rating: rating.age_rating,
            age_rating_source: rating.age_rating_source.clone(),
        })
        .collect()
}

pub fn from_media_request_metadata(
    snapshot: &MediaRequestMetadataSnapshot,
) -> MediaRequestMetadataPayload {
    let certification_label = us_certification_label(snapshot);
    MediaRequestMetadataPayload {
        partial: snapshot.partial,
        missing: snapshot.missing.clone(),
        genres: snapshot.genres.clone(),
        content_ratings: content_rating_payloads(&snapshot.content_ratings),
        age_rating: snapshot_age_rating(snapshot).map(to_graphql_int),
        certification_rank: certification_label
            .as_deref()
            .and_then(certification_rank_for_label)
            .map(to_graphql_int),
        certification_label,
        is_adult: snapshot.is_adult,
        tmdb_vote_average: snapshot.tmdb_vote_average,
        tmdb_vote_count: snapshot.tmdb_vote_count.map(to_graphql_int),
        popularity: snapshot.popularity,
        award_count: to_graphql_int(snapshot.awards.len() as i64),
    }
}

/// The policy half of a media-request payload.
///
/// Split out so `from_media_request` keeps one shape whether or not the caller
/// pre-loaded the facts: a caller that did not ask for them projects a request
/// with no lease and no decision, which is exactly what a request that was never
/// evaluated looks like.
pub(crate) struct MediaRequestPolicyProjection {
    pub lease: Option<MediaRequestLease>,
    pub decision: Option<RequestRuleDecision>,
}

pub(crate) fn project_media_request_policy(
    request: &MediaRequest,
    facts: Option<&MediaRequestPolicyFacts>,
) -> MediaRequestPolicyProjection {
    let Some(facts) = facts else {
        return MediaRequestPolicyProjection {
            lease: None,
            decision: None,
        };
    };
    MediaRequestPolicyProjection {
        lease: facts.lease_claim.as_ref().map(|claim| {
            from_media_request_lease(
                claim,
                request.requested_lease_days,
                request.approved_lease_days,
            )
        }),
        decision: facts
            .decision
            .clone()
            .map(|record| from_request_rule_decision(record, facts.decision_redacted)),
    }
}

/// The one conversion from the submit input to the application's draft.
///
/// The pre-flight query and the submit mutation both go through this, which is
/// what makes "identical drafts yield identical decisions" a property
/// of the code: the two cannot disagree about what a draft *is*.
pub fn submit_media_request_input_into_application(
    input: SubmitMediaRequestInput,
) -> scryer_application::SubmitMediaRequestInput {
    scryer_application::SubmitMediaRequestInput {
        library_id: String::from(input.library_id),
        facet: input.facet.into_domain(),
        title: input.title,
        sort_title: input.sort_title,
        slug: input.slug,
        year: input.year,
        overview: input.overview,
        runtime_minutes: input.runtime_minutes,
        language: input.language,
        content_status: input.content_status,
        rating_summary: TitleRatingSummary {
            rating: input.rating,
            rating_sources: input.rating_sources.unwrap_or_default(),
            external_ratings: input
                .external_ratings
                .unwrap_or_default()
                .into_iter()
                .map(|rating| scryer_domain::TitleExternalRating {
                    source: rating.source,
                    value: rating.value,
                    score: rating.score,
                    normalized: rating.normalized,
                    votes: rating.votes,
                    url: rating.url,
                })
                .collect(),
        },
        requested_quality_profile_id: input.requested_quality_profile_id.map(String::from),
        requested_monitor_type: input
            .requested_monitor_type
            .map(|value| value.as_tag_value().to_string()),
        requested_monitor_selection: input
            .requested_monitor_selection
            .map(super::monitor_selection_from_input),
        // Omitted means forever, which is what Scryer granted before leases
        // existed. The service validates the range.
        requested_lease_days: input.requested_lease_days.map(i64::from),
        requested_required_audio_languages: input.requested_required_audio_languages,
        requested_preferred_audio_languages: input.requested_preferred_audio_languages,
        external_ids: input
            .external_ids
            .into_iter()
            .map(|external_id| external_id.into_domain())
            .collect(),
        // A person's submission is always manual and always evaluated.
        origin: scryer_domain::MediaRequestOrigin::Manual,
        list_rank: None,
        admission: scryer_application::MediaRequestAdmission::Evaluate,
    }
}

/// The sample an author-side preview is evaluated against.
pub fn request_rule_sample_into_application(
    sample: RequestRuleSampleInput,
) -> Result<scryer_application::RequestRuleSample, scryer_application::AppError> {
    let lease_days = match (sample.lease_days, sample.lease_forever.unwrap_or(false)) {
        (Some(_), true) => {
            return Err(scryer_application::AppError::validation_refused(
                scryer_interface_core::refusal::INTERFACE_REQUEST_SAMPLE_LEASE_CONFLICT,
                "a preview sample accepts either 'leaseDays' or 'leaseForever', not both",
            ));
        }
        (Some(days), false) => Some(Some(i64::from(days))),
        (None, true) => Some(None),
        (None, false) => None,
    };
    Ok(scryer_application::RequestRuleSample {
        user_id: String::from(sample.user_id),
        library_id: String::from(sample.library_id),
        external_ids: sample
            .external_ids
            .into_iter()
            .map(|external_id| external_id.into_domain())
            .collect(),
        quality_profile_id: sample.quality_profile_id.map(String::from),
        monitor_type: sample
            .monitor_type
            .map(|value| value.as_tag_value().to_string()),
        lease_days,
        required_audio_languages: sample.required_audio_languages,
        preferred_audio_languages: sample.preferred_audio_languages,
        report: sample
            .report
            .map(|report| -> Result<_, scryer_application::AppError> {
                Ok(scryer_application::RequestRuleReportSample {
                    reason: scryer_application::media_issues::parse_media_issue_reason(
                        &report.reason_code,
                    )?,
                    remediation: report.remediation.into(),
                    grabbed: report.grabbed.unwrap_or(true),
                    has_details: report.has_details.unwrap_or(true),
                    reporter_requested_media: report.reporter_requested_media,
                })
            })
            .transpose()?,
    })
}

/// The Rules Context Reference document, as the `JSON` scalar.
///
/// Aliased so resolver crates can name the return type without taking a
/// `serde_json` dependency of their own.
// async-graphql's JSON scalar is built on serde_json::Value.
pub type RequestRuleInputReference = async_graphql::Json<serde_json::Value>;

/// The request family's Rules Context Reference, served from the crate's own
/// copy of the contract.
pub fn request_rule_input_reference() -> RequestRuleInputReference {
    async_graphql::Json(
        scryer_codec::json::from_str(scryer_rules::validation::request_input_contract_json())
            .unwrap_or(serde_json::Value::Null),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(votes_json: &str) -> RequestRuleDecisionRecord {
        RequestRuleDecisionRecord {
            id: "decision-1".to_string(),
            request_id: "request-1".to_string(),
            evaluated_at: Utc::now(),
            effective_outcome: RequestDecisionOutcome::Deny,
            policy_outcome: RequestDecisionOutcome::Deny,
            fallback_reason: None,
            votes_json: votes_json.to_string(),
            tags: vec!["kids".to_string()],
            shaping_json: None,
            input_hash: "hash".to_string(),
            input_schema_version: 1,
            created_at: Utc::now(),
        }
    }

    // Recorded by an earlier build, when each vote still carried a `mode`;
    // such rows must keep loading.
    const VOTES: &str = r#"[
        {"rule_set_id":"a","rule_set_name":"Family ratings only","revision_number":3,
         "content_hash":"h","mode":"enforce","vote":"deny","held":false,
         "reason_codes":["policy_denied"],"tags":["kids"]},
        {"rule_set_id":"b","rule_set_name":"Quota","revision_number":1,
         "content_hash":"h","mode":"enforce","held":false,
         "reason_codes":[],"tags":[],"error":"policy evaluation exceeded its time budget"}
    ]"#;

    #[test]
    fn a_manager_sees_the_votes_and_a_requester_sees_only_the_reasons() {
        let full = from_request_rule_decision(record(VOTES), false);
        assert_eq!(full.votes.len(), 2);
        assert_eq!(full.votes[0].vote, Some(RequestVoteValue::Deny));
        // A rule that failed produced no vote; rendering that as an abstain
        // would say it looked and had no opinion.
        assert_eq!(full.votes[1].vote, None);
        assert_eq!(
            full.votes[1].error.as_deref(),
            Some("policy evaluation exceeded its time budget")
        );

        let redacted = from_request_rule_decision(record(VOTES), true);
        assert!(redacted.votes.is_empty(), "a requester sees no vote table");
        assert_eq!(redacted.reasons.len(), 1);
        assert_eq!(redacted.reasons[0].code, "policy_denied");
        assert_eq!(redacted.reasons[0].rule_name, "Family ratings only");
        assert_eq!(redacted.tags, vec!["kids".to_string()]);
        assert_eq!(redacted.policy_outcome, RequestDecisionOutcomeValue::Deny);
    }

    #[test]
    fn a_reason_says_who_wrote_it_and_what_scryer_could_not_read() {
        // The author's rule and Scryer's hold carry the same text; only the
        // vote's own flag tells them apart.
        let decision = from_request_rule_decision(
            record(
                r#"[
                {"rule_set_id":"a","rule_set_name":"Author","vote":"manual","held":false,
                 "reason_codes":["storage_not_sampled","adult_content"]},
                {"rule_set_id":"b","rule_set_name":"Held","vote":"manual","held":true,
                 "reason_codes":["storage_not_sampled","retired_code"]}
            ]"#,
            ),
            true,
        );
        let reasons: Vec<_> = decision
            .reasons
            .iter()
            .map(|reason| (reason.code.as_str(), reason.kind, reason.hold_reason))
            .collect();
        assert_eq!(
            reasons,
            vec![
                ("storage_not_sampled", RequestReasonKindValue::Rule, None),
                ("adult_content", RequestReasonKindValue::Rule, None),
                (
                    "storage_not_sampled",
                    RequestReasonKindValue::Hold,
                    Some(RequestHoldReasonValue::StorageNotSampled)
                ),
                ("retired_code", RequestReasonKindValue::Hold, None),
            ]
        );
    }

    /// Every typed value is the stored code in the API's spelling, so a client
    /// may read either one.
    #[test]
    fn typed_request_codes_are_the_stored_codes_in_capitals() {
        fn name<T: async_graphql::resolver_utils::EnumType>(value: T) -> String {
            match async_graphql::resolver_utils::enum_value(value) {
                async_graphql::Value::Enum(name) => name.to_string(),
                other => panic!("not an enum: {other}"),
            }
        }
        for reason in RequestHoldReason::ALL {
            assert_eq!(RequestHoldReason::parse(reason.as_str()), Some(reason));
            assert_eq!(
                name(request_hold_reason_value(reason)),
                reason.as_str().to_uppercase()
            );
        }
        for code in scryer_application::ALL_FALLBACKS {
            let value = request_fallback(Some(code)).expect("a known fallback");
            assert_eq!(name(value), code.to_uppercase());
        }
        assert_eq!(request_fallback(Some("something_newer")), None);
        assert_eq!(request_fallback(None), None);
    }

    #[test]
    fn an_unreadable_vote_table_leaves_the_verdict_intact() {
        let decision = from_request_rule_decision(record("not json"), false);
        assert!(decision.votes.is_empty());
        assert!(decision.reasons.is_empty());
        assert_eq!(
            decision.effective_outcome,
            RequestDecisionOutcomeValue::Deny
        );
    }

    #[test]
    fn a_vote_this_build_does_not_know_reads_as_no_vote() {
        let decision = from_request_rule_decision(
            record(r#"[{"rule_set_id":"a","rule_set_name":"n","vote":"veto"}]"#),
            false,
        );
        assert_eq!(decision.votes.len(), 1);
        assert_eq!(decision.votes[0].vote, None);
    }

    #[test]
    fn preview_outcomes_never_approve_on_uncertainty() {
        assert_eq!(
            preview_outcome(Some(RequestVote::Approve)),
            RequestDecisionOutcome::AutoApprove
        );
        assert_eq!(
            preview_outcome(Some(RequestVote::Deny)),
            RequestDecisionOutcome::Deny
        );
        for vote in [Some(RequestVote::Manual), Some(RequestVote::Abstain), None] {
            assert_eq!(preview_outcome(vote), RequestDecisionOutcome::ManualReview);
        }
    }

    #[test]
    fn the_contract_reference_is_a_json_document() {
        let reference = request_rule_input_reference();
        assert!(
            reference.0.get("sections").is_some(),
            "the request contract should expose its sections"
        );
    }

    /// The API names every head exactly as the head table does, so the web
    /// can key its builder descriptors and its translations on either.
    #[test]
    fn every_head_is_named_as_the_head_table_names_it() {
        use async_graphql::resolver_utils::EnumType;
        for head in RequestActionHead::ALL {
            let value = request_action_head_value(head);
            let item = RequestActionHeadValue::items()
                .iter()
                .find(|item| item.value == value)
                .expect("every head has an API value");
            assert_eq!(item.name, head.spec().id, "{head:?}");
        }
        assert_eq!(
            RequestActionHeadValue::items().len(),
            RequestActionHead::ALL.len()
        );
    }

    fn arbitrated() -> scryer_application::ArbitratedShaping {
        let mut shaping = scryer_application::ArbitratedShaping::default();
        shaping.values.insert(
            RequestActionHead::SetLeaseDays,
            scryer_application::ShapedValue {
                value: RequestHeadValue::Number(30),
                rule_set_id: "a".to_string(),
                rule_set_name: "Short leases".to_string(),
            },
        );
        shaping.conflicts.push(scryer_application::ShapingRefusal {
            head: RequestActionHead::SetQualityProfile,
            rule_set_ids: vec!["a".to_string(), "b".to_string()],
        });
        shaping.notifications.push(scryer_application::ShapedValue {
            value: RequestHeadValue::Text("Kids' library request".to_string()),
            rule_set_id: "a".to_string(),
            rule_set_name: "Short leases".to_string(),
        });
        shaping
    }

    #[test]
    fn a_stored_shaping_reads_back_and_a_requester_never_sees_a_notification() {
        let mut stored = record(VOTES);
        stored.shaping_json = Some(serde_json::to_string(&arbitrated()).unwrap());

        let full = from_request_rule_decision(stored.clone(), false)
            .shaping
            .expect("shaping recorded");
        assert_eq!(
            full.lease_days,
            Some(RequestShapedNumber {
                value: 30,
                rule_set_name: "Short leases".to_string(),
            })
        );
        assert_eq!(
            full.conflicts,
            vec![RequestActionHeadValue::SetQualityProfile]
        );
        assert_eq!(full.notifications.len(), 1);

        let redacted = from_request_rule_decision(stored, true)
            .shaping
            .expect("values survive redaction");
        assert!(redacted.notifications.is_empty());
        assert!(redacted.lease_days.is_some());
    }

    #[test]
    fn no_shaping_and_unreadable_shaping_both_read_as_null() {
        assert!(
            from_request_rule_decision(record(VOTES), false)
                .shaping
                .is_none()
        );
        let mut unreadable = record(VOTES);
        unreadable.shaping_json = Some("{not json".to_string());
        assert!(
            from_request_rule_decision(unreadable, false)
                .shaping
                .is_none()
        );
        assert!(
            from_arbitrated_shaping(&scryer_application::ArbitratedShaping::default(), true)
                .is_none()
        );
    }
}
