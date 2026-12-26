//! `DELETE /api/v3/episodefile/{id}`, `DELETE /api/v3/moviefile/{id}` and
//! `DELETE /api/v3/moviefile/bulk`: the file deletes repair tools send before
//! searching for a replacement. Only the named media file leaves the disk.

use axum::{
    Json,
    extract::{State, rejection::JsonRejection},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use scryer_application::arr_compat::{ArrFileDeleteOutcome, refusal};
use scryer_application::{AppError, CatalogReason, FilmLinkReason};
use serde_json::{Value, json};

use super::repair::{arr_error, not_found, path_id, read_scope};
use super::{CompatState, Flavor, LibraryPath, validation};

/// Refusals the Arr reports as a conflict with the file's state.
const CONFLICTS: &[&str] = &[
    FilmLinkReason::FileOnlyDeleteSharedFile.code(),
    CatalogReason::MediaFileDeletionAlreadyRunning.code(),
    scryer_application::LibraryReason::RecordedMediaPathOutsideTitleSOwnedFolder.code(),
];

fn coded(status: StatusCode, reason: &str, message: impl Into<String>) -> Response {
    (
        status,
        Json(json!({ "message": message.into(), "reason": reason })),
    )
        .into_response()
}

fn delete_error(error: AppError) -> Response {
    let Some(reason) = error.reason() else {
        return arr_error(error);
    };
    if CatalogReason::parse(reason) == Some(CatalogReason::MediaFileNotFound) {
        return not_found();
    }
    if CONFLICTS.contains(&reason) {
        let message = match &error {
            AppError::ValidationRefused { message, .. }
            | AppError::ValidationRefusedWithCount { message, .. } => message.clone(),
            other => other.to_string(),
        };
        return coded(StatusCode::CONFLICT, reason, message);
    }
    arr_error(error)
}

/// Runs the deletes of `ids` and answers in the Arr's terms: `ok` once every
/// file is gone.
async fn remove(
    state: &CompatState,
    headers: &HeaderMap,
    path: LibraryPath,
    ids: &[i64],
    ids_field: &str,
    ok: Response,
) -> Response {
    let (actor, _, scope) = match read_scope(state, headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    match state
        .auth
        .app
        .arr_compat_remove_files(&actor, ids, ids_field, &scope)
        .await
    {
        Ok(Some(ArrFileDeleteOutcome::Removed)) => ok,
        Ok(Some(ArrFileDeleteOutcome::Failed { message })) => coded(
            StatusCode::INTERNAL_SERVER_ERROR,
            refusal::ArrCompatRefusal::FileDeleteFailed.code(),
            message.unwrap_or_else(|| "Unable to delete the file".to_owned()),
        ),
        Ok(Some(ArrFileDeleteOutcome::Unfinished)) => coded(
            StatusCode::INTERNAL_SERVER_ERROR,
            refusal::ArrCompatRefusal::FileDeleteUnfinished.code(),
            "The file delete is still running",
        ),
        Ok(None) => not_found(),
        Err(error) => delete_error(error),
    }
}

fn ids_field(flavor: Flavor) -> &'static str {
    match flavor {
        Flavor::Sonarr => "episodeFileIds",
        Flavor::Radarr => "movieFileIds",
    }
}

/// `DELETE /api/v3/episodefile/{id}` and `DELETE /api/v3/moviefile/{id}`:
/// 200 with an empty body, as the Arr answers.
pub(super) async fn one(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let id = path_id(&path);
    let Some(id) = id else {
        // Authenticate first, so an unauthenticated caller learns nothing.
        return match read_scope(&state, &headers, path).await {
            Ok(_) => not_found(),
            Err(response) => response,
        };
    };
    remove(
        &state,
        &headers,
        path,
        &[id],
        ids_field(state.flavor),
        StatusCode::OK.into_response(),
    )
    .await
}

/// `DELETE /api/v3/moviefile/bulk` with `{"movieFileIds": [...]}`: 200 with
/// `{}`, as Radarr answers.
pub(super) async fn bulk(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let field = ids_field(state.flavor);
    let ids = match body {
        Ok(Json(body)) => match body.get(field) {
            None | Some(Value::Null) => Vec::new(),
            Some(Value::Array(values)) => match values
                .iter()
                .map(Value::as_i64)
                .collect::<Option<Vec<i64>>>()
            {
                Some(ids) => ids,
                None => return validation(field, "Ids must be integers"),
            },
            Some(_) => return validation(field, "Ids must be a list"),
        },
        Err(_) => return validation(field, "A body is required"),
    };
    remove(
        &state,
        &headers,
        path,
        &ids,
        field,
        (StatusCode::OK, Json(json!({}))).into_response(),
    )
    .await
}

#[cfg(test)]
#[path = "deletes_tests.rs"]
mod tests;
