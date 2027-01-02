use graphql_turbo::Result as GqlResult;
use scryer_application::AppError;
use scryer_domain::{ExecutionMode, ScriptSchedule, ScriptType};
use scryer_interface_core::to_gql_error;
use scryer_interface_media::types::*;
use std::path::Path;

pub(crate) fn parse_script_type(value: &str) -> GqlResult<ScriptType> {
    ScriptType::parse(value).ok_or_else(|| {
        to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ScriptTypeInvalid,
            format!("invalid post-processing script type: {value}"),
        ))
    })
}

pub(crate) fn parse_execution_mode(value: Option<ExecutionModeValue>) -> ExecutionMode {
    value.map_or_default(ExecutionMode::from)
}

pub(crate) fn parse_schedule(input: ScriptScheduleInput) -> GqlResult<ScriptSchedule> {
    input.into_domain().map_err(|field| {
        to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ScriptScheduleIncomplete,
            format!("schedule is missing {field} for its kind"),
        ))
    })
}

pub(crate) fn require_inline_shell_acknowledgement(acknowledged: Option<bool>) -> GqlResult<()> {
    if acknowledged == Some(true) {
        return Ok(());
    }
    Err(to_gql_error(AppError::validation_refused(
        scryer_interface_core::refusal::InterfaceReason::ScriptAcknowledgementRequired,
        "inline shell scripts require explicit acknowledgement",
    )))
}

pub(crate) fn validate_file_script_content(script_content: &str) -> GqlResult<()> {
    let path = script_content.trim();
    if path.is_empty() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ScriptPathRequired,
            "file post-processing script path is required",
        )));
    }
    if !Path::new(path).is_absolute() {
        return Err(to_gql_error(AppError::validation_refused(
            scryer_interface_core::refusal::InterfaceReason::ScriptPathNotAbsolute,
            "file post-processing script path must be absolute",
        )));
    }
    Ok(())
}
