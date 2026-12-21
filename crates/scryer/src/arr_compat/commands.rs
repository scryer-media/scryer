//! `POST /api/v3/command`, `GET /api/v3/command` and `GET /api/v3/command/{id}`:
//! the search commands repair tools send after removing a broken file.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use axum::{
    Json,
    extract::{OriginalUri, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use chrono::SecondsFormat;
use scryer_application::AppError;
use scryer_application::arr_compat::{ArrCommandName, ArrCommandRecord, ArrCommandView, refusal};
use serde_json::{Value, json};

use super::repair::{arr_error, not_found, path_id, read_scope};
use super::{CompatState, Flavor, LibraryPath, validation};

/// The commands this process started, by Arr id, with who posted each and the
/// runs it started. Only consulted to list the commands whose runs are still
/// active; a command read by id is read from the database.
pub(super) type CommandIndex = Arc<Mutex<HashMap<i64, ArrCommandRecord>>>;

fn command_json(view: &ArrCommandView) -> Value {
    let time =
        |value: chrono::DateTime<chrono::Utc>| value.to_rfc3339_opts(SecondsFormat::Millis, true);
    let mut command = json!({
        "id": view.arr_id,
        "name": view.name.as_str(),
        "commandName": view.name.display_name(),
        "body": {
            view.name.ids_field(): view.ids,
            "name": view.name.as_str(),
            "trigger": "manual",
        },
        "priority": "normal",
        "status": view.status.as_str(),
        "result": view.status.result(),
        "queued": time(view.queued),
        "trigger": "manual",
    });
    if let Some(started) = view.started {
        command["started"] = json!(time(started));
    }
    if let Some(ended) = view.ended {
        command["ended"] = json!(time(ended));
    }
    command
}

/// Forget commands none of whose runs is active any more.
async fn retain_active(state: &CompatState) {
    let active = state.auth.app.arr_compat_active_search_run_ids().await;
    if let Ok(mut index) = state.commands.lock() {
        index.retain(|_, command| command.run_ids.iter().any(|id| active.contains(id)));
    }
}

fn unsupported(name: &str) -> Response {
    arr_error(AppError::validation_refused(
        refusal::ArrCompatRefusal::CommandUnsupported.code(),
        format!("Unsupported command: {name}"),
    ))
}

/// Where a started command is read back: under the path the command was
/// posted to, as the client addressed it, so a base path, the flavor's
/// mount and a library scope are all kept.
fn command_location(posted: &axum::http::Uri, arr_id: i64) -> Option<HeaderValue> {
    let path = posted.path().trim_end_matches('/');
    HeaderValue::try_from(format!("{path}/{arr_id}")).ok()
}

/// `POST /api/v3/command`.
pub(super) async fn start(
    State(state): State<CompatState>,
    OriginalUri(posted): OriginalUri,
    path: LibraryPath,
    headers: HeaderMap,
    body: Result<Json<Value>, JsonRejection>,
) -> Response {
    let (actor, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Ok(Json(body)) = body else {
        return validation("name", "A command body is required");
    };
    let Some(requested) = body
        .get("name")
        .and_then(Value::as_str)
        .filter(|name| !name.trim().is_empty())
    else {
        return validation("name", "'Name' must not be empty.");
    };
    let name = match (ArrCommandName::parse(requested), state.flavor) {
        (Some(name @ ArrCommandName::EpisodeSearch), Flavor::Sonarr)
        | (Some(name @ ArrCommandName::MoviesSearch), Flavor::Radarr) => name,
        _ => return unsupported(requested),
    };
    let ids = match body.get(name.ids_field()) {
        None | Some(Value::Null) => Vec::new(),
        Some(Value::Array(values)) => {
            match values
                .iter()
                .map(Value::as_i64)
                .collect::<Option<Vec<i64>>>()
            {
                Some(ids) => ids,
                None => {
                    return validation(name.ids_field(), "Ids must be integers");
                }
            }
        }
        Some(_) => return validation(name.ids_field(), "Ids must be a list"),
    };
    retain_active(&state).await;
    match state
        .auth
        .app
        .arr_compat_start_command(&actor, name, &ids, &scope)
        .await
    {
        Ok(Some(started)) => {
            if let Ok(mut index) = state.commands.lock() {
                index.insert(
                    started.view.arr_id,
                    ArrCommandRecord {
                        actor_user_id: actor.id.clone(),
                        run_ids: started.run_ids,
                    },
                );
            }
            let mut response =
                (StatusCode::CREATED, Json(command_json(&started.view))).into_response();
            if let Some(location) = command_location(&posted, started.view.arr_id) {
                response.headers_mut().insert(header::LOCATION, location);
            }
            response
        }
        Ok(None) => not_found(),
        Err(error) => arr_error(error),
    }
}

/// `GET /api/v3/command/{id}`.
pub(super) async fn get_one(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let id = path_id(&path);
    let (actor, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Some(id) = id else {
        return not_found();
    };
    match state.auth.app.arr_compat_command(&actor, id, &scope).await {
        Ok(Some(view)) => Json(command_json(&view)).into_response(),
        Ok(None) => not_found(),
        Err(error) => arr_error(error),
    }
}

/// `GET /api/v3/command`: the commands whose searches are waiting or running.
pub(super) async fn list(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let (actor, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    retain_active(&state).await;
    let index: HashMap<i64, ArrCommandRecord> = match state.commands.lock() {
        Ok(index) => index
            .iter()
            .filter(|(_, command)| command.actor_user_id == actor.id)
            .map(|(id, command)| (*id, command.clone()))
            .collect(),
        Err(_) => HashMap::new(),
    };
    match state
        .auth
        .app
        .arr_compat_active_commands(&actor, &index, &scope)
        .await
    {
        Ok(views) => Json(views.iter().map(command_json).collect::<Vec<_>>()).into_response(),
        Err(error) => arr_error(error),
    }
}
