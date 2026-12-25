use async_graphql::Lookahead;
use scryer_application::AppError;
use scryer_application::overlays::EpisodeMasterCountParts;

/// A refusal shown inside a payload: its sentence and its reason code.

pub(crate) fn refusal(error: &AppError) -> Option<(String, Option<String>)> {
    match error {
        AppError::Validation(message) => Some((message.clone(), None)),
        AppError::ValidationRefused {
            message, reason, ..
        } => Some((message.clone(), Some((*reason).to_string()))),
        _ => None,
    }
}

/// The parts of the episode master counts a selection needs: the episode
/// walk only for `withFile`, `ready` or `pending`.

pub(crate) fn episode_master_parts(selected: &Lookahead<'_>) -> EpisodeMasterCountParts {
    EpisodeMasterCountParts {
        episodes: ["withFile", "ready", "pending"]
            .into_iter()
            .any(|field| selected.field(field).exists()),
        failures: ["failed", "topFailureReason"]
            .into_iter()
            .any(|field| selected.field(field).exists()),
    }
}
