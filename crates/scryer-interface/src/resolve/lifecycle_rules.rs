use crate::context::to_gql_error;
use crate::mutation::lifecycle_rules::*;
use crate::types::*;
use graphql_turbo::Result as GqlResult;
use scryer_application::AppError;
use scryer_application::lifecycle_rules::{LifecyclePreviewSelection, LifecyclePreviewSource};

/// A schedule input in domain form, refused with the same code a scheduled
/// script uses when its kind is missing a field.

pub(crate) fn rule_schedule(
    input: Option<ScriptScheduleInput>,
) -> GqlResult<Option<scryer_domain::ScriptSchedule>> {
    input
        .map(|input| {
            input.into_domain().map_err(|field| {
                to_gql_error(AppError::validation_refused(
                    scryer_interface_core::refusal::InterfaceReason::ScriptScheduleIncomplete,
                    format!("schedule is missing {field} for its kind"),
                ))
            })
        })
        .transpose()
}

pub(crate) fn diagnostic_payload(
    diagnostic: scryer_application::RuleValidationDiagnostic,
) -> RuleValidationDiagnosticPayload {
    RuleValidationDiagnosticPayload {
        code: diagnostic.code.into(),
        message: diagnostic.message,
        line: diagnostic.line.and_then(|v| i32::try_from(v).ok()),
        column: diagnostic.column.and_then(|v| i32::try_from(v).ok()),
        path: diagnostic.path,
    }
}

/// Resolve the matcher a preview should run.
///
/// The two forms are mutually exclusive by construction: previewing a stored
/// rule set and previewing an unsaved draft answer different questions, and
/// accepting both at once would make it ambiguous which source produced the
/// outcomes the caller is about to act on.

pub(crate) fn preview_source(
    input: &mut PreviewLifecycleRuleInput,
) -> GqlResult<LifecyclePreviewSource> {
    let rule_set_id = input.rule_set_id.take();
    let rego_source = input.rego_source.take();

    match (rule_set_id, rego_source) {
        (Some(rule_set_id), None) => Ok(LifecyclePreviewSource::Stored {
            rule_set_id: String::from(rule_set_id),
        }),
        (None, Some(rego_source)) => Ok(LifecyclePreviewSource::Inline {
            library_ids: input.library_ids.take().unwrap_or_default(),
            rego_source,
            grace_days: grace_days(input.grace_days),
        }),
        (None, None) => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::RulePreviewTargetRequired,
            "preview requires either 'ruleSetId' or 'regoSource'",
        ))),
        (Some(_), Some(_)) => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::RulePreviewTargetConflict,
            "preview accepts either 'ruleSetId' or an unsaved matcher, not both",
        ))),
    }
}

/// Resolve which titles a preview should evaluate. Exactly one selection form
/// is accepted so the caller always knows what the returned rows cover.

pub(crate) fn preview_selection(
    input: &mut PreviewLifecycleRuleInput,
) -> GqlResult<LifecyclePreviewSelection> {
    if let Some(subject_ids) = input.subject_ids.take() {
        if input.library_id.is_some() || input.title_ids.is_none() {
            return Err(to_gql_error(AppError::validation_refused(
                scryer_interface_core::refusal::InterfaceReason::RuleSubjectSelectionInvalid,
                "subjectIds requires titleIds and cannot be combined with libraryId",
            )));
        }
        return Ok(LifecyclePreviewSelection::Subjects {
            title_ids: input
                .title_ids
                .take()
                .unwrap_or_default()
                .into_iter()
                .map(String::from)
                .collect(),
            subject_ids: subject_ids.into_iter().map(String::from).collect(),
        });
    }
    match (input.title_ids.take(), input.library_id.take()) {
        (Some(title_ids), None) => Ok(LifecyclePreviewSelection::Titles(
            title_ids.into_iter().map(String::from).collect(),
        )),
        (None, Some(library_id)) => Ok(LifecyclePreviewSelection::Library {
            library_id: String::from(library_id),
            limit: input
                .limit
                .map(|limit| usize::try_from(limit).unwrap_or_default()),
        }),
        (Some(_), Some(_)) => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::RuleScopeConflict,
            "preview accepts either 'titleIds' or 'libraryId', not both",
        ))),
        (None, None) => Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::RuleScopeRequired,
            "preview requires either 'titleIds' or 'libraryId'",
        ))),
    }
}

#[cfg(test)]
mod lifecycle_scope_tests {
    use super::*;
    use graphql_turbo::{InputType, value};
    use std::assert_matches;

    #[test]
    fn lifecycle_preview_of_titles_selects_those_titles() {
        let mut input = PreviewLifecycleRuleInput::parse(Some(
            value!({ "ruleSetId": "rule", "titleIds": ["title"] }),
        ))
        .unwrap_or_else(|_| panic!("fixture preview input must parse"));
        assert_matches!(
            preview_selection(&mut input).unwrap(), LifecyclePreviewSelection::Titles(ids) if ids == vec!["title"]
        );
    }

    #[test]
    fn lifecycle_scope_exact_subject_requires_owning_titles() {
        let mut input = PreviewLifecycleRuleInput::parse(Some(
            value!({ "ruleSetId": "rule", "titleIds": ["title"], "subjectIds": ["episode"] }),
        ))
        .unwrap_or_else(|_| panic!("fixture preview input must parse"));
        assert_matches!(
            preview_selection(&mut input).unwrap(), LifecyclePreviewSelection::Subjects { title_ids, subject_ids } if title_ids == vec!["title"] && subject_ids == vec!["episode"]
        );
        for value in [
            value!({ "ruleSetId": "rule", "subjectIds": ["episode"] }),
            value!({ "ruleSetId": "rule", "subjectIds": ["episode"], "libraryId": "library" }),
        ] {
            let mut input = PreviewLifecycleRuleInput::parse(Some(value))
                .unwrap_or_else(|_| panic!("fixture preview input must parse"));
            assert!(preview_selection(&mut input).is_err());
        }
    }
}
