//! The read side of the Arr API that streaming-mount repair tools use to find
//! the record that owns a broken file: root folders, single titles, a
//! title's files and a series' episodes, all addressed by the integer ids the
//! title list hands out.

use std::collections::{HashMap, HashSet};

use axum::{
    Json,
    extract::{RawQuery, State},
    http::{HeaderMap, StatusCode},
    response::{IntoResponse, Response},
};
use scryer_application::arr_compat::{ArrCompatScope, ArrEpisodeView, ArrFileView};
use scryer_application::{AppError, AppResult};
use scryer_domain::{LibraryPermission, Title, User};
use serde_json::{Value, json};

use super::{CompatState, Flavor, LibraryPath, actor, scoped_libraries, title_json};
use crate::middleware::map_app_error;

pub(super) fn not_found() -> Response {
    (
        StatusCode::NOT_FOUND,
        Json(json!({ "message": "NotFound" })),
    )
        .into_response()
}

fn bad_request(message: &str) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!({ "message": message }))).into_response()
}

/// An application error in the Arr shape. A refusal that names a reason is
/// an Arr validation failure with the reason as its `errorCode`; a caller
/// whose key lacks the permission an action needs is refused with 403 and
/// the reason beside the message. Anything else maps as elsewhere.
pub(super) fn arr_error(error: AppError) -> Response {
    match error {
        AppError::ValidationRefused {
            message, reason, ..
        }
        | AppError::ValidationRefusedWithCount {
            message, reason, ..
        } => (
            StatusCode::BAD_REQUEST,
            Json(json!([{
                "propertyName": "",
                "errorMessage": message,
                "errorCode": reason,
                "severity": "error",
            }])),
        )
            .into_response(),
        AppError::UnauthorizedReason { reason, message } => (
            StatusCode::FORBIDDEN,
            Json(json!({ "message": message, "reason": reason })),
        )
            .into_response(),
        error => map_app_error(error),
    }
}

/// An Arr integer id; anything that is not a positive integer names nothing.
fn parse_id(raw: Option<&str>) -> Option<i64> {
    raw.and_then(|raw| raw.trim().parse::<i64>().ok())
        .filter(|id| *id > 0)
}

pub(super) fn path_id(path: &LibraryPath) -> Option<i64> {
    parse_id(
        path.as_ref()
            .ok()
            .and_then(|path| path.get("id"))
            .map(String::as_str),
    )
}

/// The query parameters by name; a repeated name keeps its first value.
pub(super) fn query_params(query: Option<&str>) -> HashMap<String, String> {
    let mut params = HashMap::new();
    for (name, value) in url::form_urlencoded::parse(query.unwrap_or("").as_bytes()) {
        params
            .entry(name.into_owned())
            .or_insert_with(|| value.into_owned());
    }
    params
}

/// An optional integer query parameter. `Err` carries the 400 for a value
/// that is present but not an integer.
pub(super) fn query_int(
    params: &HashMap<String, String>,
    name: &str,
) -> Result<Option<i64>, Response> {
    match params.get(name) {
        None => Ok(None),
        Some(raw) if raw.trim().is_empty() => Ok(None),
        Some(raw) => raw
            .trim()
            .parse::<i64>()
            .map(Some)
            .map_err(|_| bad_request(&format!("{name} must be an integer"))),
    }
}

/// Every distinct integer an id list parameter carries, repeated
/// (`?ids=1&ids=2`), comma-separated (`?ids=1,2`) or both, in the order each
/// is first named. `Err` carries the 400 for a value that is not an integer or
/// for a list of more than `max` distinct ids.
pub(super) fn query_ids(query: Option<&str>, name: &str, max: usize) -> Result<Vec<i64>, Response> {
    let mut ids = Vec::new();
    let mut seen = HashSet::new();
    for (key, value) in url::form_urlencoded::parse(query.unwrap_or("").as_bytes()) {
        if key != name {
            continue;
        }
        for raw in value
            .split(',')
            .map(str::trim)
            .filter(|raw| !raw.is_empty())
        {
            let id = raw
                .parse::<i64>()
                .map_err(|_| bad_request(&format!("{name} must be integers")))?;
            if !seen.insert(id) {
                continue;
            }
            if ids.len() == max {
                return Err(bad_request(&format!("{name} may name at most {max} ids")));
            }
            ids.push(id);
        }
    }
    Ok(ids)
}

/// Authenticates the caller and resolves what this endpoint may read.
pub(super) async fn read_scope(
    state: &CompatState,
    headers: &HeaderMap,
    path: LibraryPath,
) -> Result<(User, Vec<scryer_domain::Library>, ArrCompatScope), Response> {
    let actor = actor(state, headers).await.map_err(|error| *error)?;
    let (_, libraries) = scoped_libraries(state, &actor, path, LibraryPermission::View)
        .await
        .map_err(|error| *error)?;
    let scope = ArrCompatScope {
        library_ids: libraries.iter().map(|library| library.id.clone()).collect(),
        facets: state.flavor.facets().to_vec(),
    };
    Ok((actor, libraries, scope))
}

pub(super) fn file_json(file: &ArrFileView, flavor: Flavor) -> Value {
    match flavor {
        Flavor::Radarr => json!({
            "id": file.arr_id,
            "movieId": file.title_arr_id,
            "path": file.path,
            "relativePath": file.relative_path,
            "size": file.size_bytes,
        }),
        Flavor::Sonarr => json!({
            "id": file.arr_id,
            "seriesId": file.title_arr_id,
            "seasonNumber": file.season_number,
            "path": file.path,
            "relativePath": file.relative_path,
            "size": file.size_bytes,
        }),
    }
}

fn episode_json(episode: &ArrEpisodeView) -> Value {
    json!({
        "id": episode.arr_id,
        "seriesId": episode.series_arr_id,
        "seasonNumber": episode.season_number,
        "episodeNumber": episode.episode_number,
        "episodeFileId": episode.file_arr_id.unwrap_or(0),
        "hasFile": episode.file_arr_id.is_some(),
        "monitored": episode.monitored,
    })
}

/// `GET /api/v3/rootfolder`: the roots of every library the endpoint may read.
pub(super) async fn root_folders(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let (_, libraries, _) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    match state.auth.app.arr_compat_root_folders(&libraries).await {
        Ok(roots) => Json(
            roots
                .iter()
                .map(|root| json!({ "id": root.arr_id, "path": root.path }))
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(error) => map_app_error(error),
    }
}

/// The title a series or movie id names within `scope`, or the 404.
async fn scoped_title(
    state: &CompatState,
    arr_id: Option<i64>,
    scope: &ArrCompatScope,
) -> Result<(i64, Title), Response> {
    let Some(arr_id) = arr_id else {
        return Err(not_found());
    };
    match state.auth.app.arr_compat_title(arr_id, scope).await {
        Ok(Some(title)) => Ok((arr_id, title)),
        Ok(None) => Err(not_found()),
        Err(error) => Err(map_app_error(error)),
    }
}

/// `GET /api/v3/series/{id}` and `GET /api/v3/movie/{id}`.
pub(super) async fn title(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let id = path_id(&path);
    let (_, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let (_, title) = match scoped_title(&state, id, &scope).await {
        Ok(title) => title,
        Err(response) => return response,
    };
    match state
        .auth
        .app
        .arr_compat_titles(vec![title], state.flavor == Flavor::Radarr)
        .await
    {
        Ok(mut views) => match views.pop() {
            Some(view) => Json(title_json(view, state.flavor)).into_response(),
            None => not_found(),
        },
        Err(error) => map_app_error(error),
    }
}

/// The most movies one `movieId` file read may name.
const MOVIE_FILE_IDS_MAX: usize = 1_000;

/// `GET /api/v3/episodefile?seriesId=` and `GET /api/v3/moviefile?movieId=`.
///
/// `movieId` may name several movies, repeated or comma-separated. One movie
/// named more than once is a single id, not a list. Movies of
/// such a list that do not exist or lie outside the endpoint's scope are left
/// out; a single id that names nothing readable is a 404.
pub(super) async fn title_files(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let (_, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let title_id = match state.flavor {
        Flavor::Sonarr => match query_int(&query_params(query.as_deref()), "seriesId") {
            Ok(Some(id)) => id,
            Ok(None) => return bad_request("seriesId must be provided"),
            Err(response) => return response,
        },
        Flavor::Radarr => {
            let ids = match query_ids(query.as_deref(), "movieId", MOVIE_FILE_IDS_MAX) {
                Ok(ids) => ids,
                Err(response) => return response,
            };
            match ids.as_slice() {
                [] => return bad_request("movieId must be provided"),
                [id] => *id,
                ids => {
                    let files = state
                        .auth
                        .app
                        .arr_compat_files_by_title_arr_ids(ids, &scope)
                        .await;
                    return files_response(files, state.flavor);
                }
            }
        }
    };
    let (title_arr_id, title) = match scoped_title(&state, Some(title_id), &scope).await {
        Ok(title) => title,
        Err(response) => return response,
    };
    let files = state
        .auth
        .app
        .arr_compat_title_files(&title, title_arr_id, state.flavor == Flavor::Sonarr)
        .await;
    files_response(files, state.flavor)
}

fn files_response(files: AppResult<Vec<ArrFileView>>, flavor: Flavor) -> Response {
    match files {
        Ok(files) => Json(
            files
                .iter()
                .map(|file| file_json(file, flavor))
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(error) => map_app_error(error),
    }
}

/// `GET /api/v3/episodefile/{id}` and `GET /api/v3/moviefile/{id}`.
pub(super) async fn file(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let id = path_id(&path);
    let (_, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Some(id) = id else {
        return not_found();
    };
    match state
        .auth
        .app
        .arr_compat_file(id, &scope, state.flavor == Flavor::Sonarr)
        .await
    {
        Ok(Some((_, file))) => Json(file_json(&file, state.flavor)).into_response(),
        Ok(None) => not_found(),
        Err(error) => map_app_error(error),
    }
}

/// The most episodes one `episodeIds` read may name.
const EPISODE_IDS_MAX: usize = 1_000;

/// `GET /api/v3/episode/{id}`.
pub(super) async fn episode(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let id = path_id(&path);
    let (_, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let Some(id) = id else {
        return not_found();
    };
    match state
        .auth
        .app
        .arr_compat_episodes_by_arr_ids(&[id], &scope)
        .await
    {
        Ok(mut episodes) => match episodes.pop() {
            Some(episode) => Json(episode_json(&episode.view)).into_response(),
            None => not_found(),
        },
        Err(error) => map_app_error(error),
    }
}

/// `GET /api/v3/episode?episodeIds=`,
/// `GET /api/v3/episode?seriesId=[&seasonNumber=][&episodeFileId=]` and
/// `GET /api/v3/episode?episodeFileId=`. Episodes `episodeIds` names that do
/// not exist or lie outside the endpoint's scope are left out.
pub(super) async fn episodes(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let (_, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let episode_ids = match query_ids(query.as_deref(), "episodeIds", EPISODE_IDS_MAX) {
        Ok(ids) => ids,
        Err(response) => return response,
    };
    if !episode_ids.is_empty() {
        return match state
            .auth
            .app
            .arr_compat_episodes_by_arr_ids(&episode_ids, &scope)
            .await
        {
            Ok(episodes) => Json(
                episodes
                    .iter()
                    .map(|episode| episode_json(&episode.view))
                    .collect::<Vec<_>>(),
            )
            .into_response(),
            Err(error) => map_app_error(error),
        };
    }
    let params = query_params(query.as_deref());
    let (series_id, season, file_id) = match (
        query_int(&params, "seriesId"),
        query_int(&params, "seasonNumber"),
        query_int(&params, "episodeFileId"),
    ) {
        (Ok(series), Ok(season), Ok(file)) => (series, season, file),
        (Err(response), _, _) | (_, Err(response), _) | (_, _, Err(response)) => return response,
    };
    let (series_arr_id, title) = match (series_id, file_id) {
        (Some(series_id), _) => match scoped_title(&state, Some(series_id), &scope).await {
            Ok(title) => title,
            Err(response) => return response,
        },
        (None, Some(file_id)) => {
            match state.auth.app.arr_compat_file(file_id, &scope, false).await {
                Ok(Some((title, file))) => (file.title_arr_id, title),
                Ok(None) => return not_found(),
                Err(error) => return map_app_error(error),
            }
        }
        (None, None) => return bad_request("seriesId or episodeFileId must be provided"),
    };
    match state
        .auth
        .app
        .arr_compat_episodes(&title, series_arr_id)
        .await
    {
        Ok(episodes) => Json(
            episodes
                .iter()
                .filter(|episode| {
                    season.is_none_or(|season| {
                        i64::from(episode.season_number.unwrap_or(-1)) == season
                    })
                })
                .filter(|episode| {
                    file_id.is_none_or(|file_id| episode.file_arr_id == Some(file_id))
                })
                .map(episode_json)
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(error) => map_app_error(error),
    }
}

#[cfg(test)]
#[path = "repair_tests.rs"]
pub(super) mod tests;
