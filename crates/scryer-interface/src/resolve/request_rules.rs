use crate::context::to_gql_error;
use crate::types::*;
use graphql_turbo::{Context, Result as GqlResult};
use scryer_application::AppError;
use scryer_application::request_rules::RequestRulePreviewSource;

/// Resolve the rule source a preview should run.
///
/// The two forms are mutually exclusive by construction: previewing a stored
/// rule set and previewing an unsaved draft answer different questions, and
/// accepting both at once would make it ambiguous which source produced the
/// verdict the author is about to act on.

pub(crate) fn request_preview_source(
    input: &mut PreviewRequestRuleInput,
) -> GqlResult<RequestRulePreviewSource> {
    match (input.rule_set_id.take(), input.rego_source.take()) {
        (Some(rule_set_id), None) => Ok(RequestRulePreviewSource::Stored {
            rule_set_id: String::from(rule_set_id),
        }),
        (None, Some(rego_source)) => Ok(RequestRulePreviewSource::Inline { rego_source }),
        (Some(_), Some(_)) => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::RulePreviewTargetConflict,
            "preview accepts either 'ruleSetId' or 'regoSource', not both",
        ))),
        (None, None) => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::RulePreviewTargetRequired,
            "preview requires either 'ruleSetId' or 'regoSource'",
        ))),
    }
}

/// A rule set returned without its revision, with declared actions read only
/// when the selection asks for them.

pub(crate) async fn rule_set_payload(
    ctx: &Context<'_>,
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    rule_set: &scryer_domain::RequestRuleSet,
) -> GqlResult<RequestRuleSet> {
    let count = if ctx.look_ahead().field("decisionCount").exists() {
        decision_count(app, actor, &rule_set.id).await?
    } else {
        0
    };
    let declared_actions = if ctx.look_ahead().field("declaredActions").exists() {
        app.request_rule_declared_actions(actor, rule_set)
            .await
            .map_err(to_gql_error)?
            .map(crate::mappers::from_request_declared_actions)
    } else {
        None
    };
    Ok(crate::mappers::from_request_rule_set(
        rule_set,
        count,
        declared_actions,
    ))
}

/// How many decisions one rule took part in.
///
/// Read after a mutation that returns a rule set, when the selection asks for
/// the count, so the payload a client stores is the same shape the list query
/// hands it.

pub(crate) async fn decision_count(
    app: &scryer_application::AppUseCase,
    actor: &scryer_domain::User,
    rule_set_id: &str,
) -> GqlResult<u64> {
    let counts = app
        .request_rule_decision_counts(actor, std::slice::from_ref(&rule_set_id.to_string()))
        .await
        .map_err(to_gql_error)?;
    Ok(counts.get(rule_set_id).copied().unwrap_or_default())
}
