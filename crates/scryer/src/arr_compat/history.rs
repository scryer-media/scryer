//! `GET /api/v3/history`: grabs, failed downloads and imports, newest first,
//! in Sonarr's paging envelope.

use axum::{
    Json,
    extract::{RawQuery, State},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use scryer_application::arr_compat::{
    ARR_HISTORY_MAX_MOVIE_IDS, ArrHistoryRequest, ArrHistoryView,
};
use serde_json::{Map, Value, json};

use super::repair::{
    arr_error, not_found, path_id, query_ids, query_int, query_params, read_scope,
};
use super::{CompatState, Flavor, LibraryPath};
use crate::middleware::map_app_error;

/// The most event types one read may name.
const EVENT_TYPES_MAX: usize = 32;

fn record_json(record: &ArrHistoryView, flavor: Flavor) -> Value {
    let mut data = Map::new();
    if let Some(file_id) = record.file_arr_id {
        data.insert("fileId".into(), json!(file_id.to_string()));
    }
    if let Some(path) = &record.dropped_path {
        data.insert("droppedPath".into(), json!(path));
    }
    if let Some(path) = &record.imported_path {
        data.insert("importedPath".into(), json!(path));
    }
    let mut value = json!({
        "id": record.arr_id,
        "eventType": record.event.wire_name(),
        "downloadId": record.download_id,
        "sourceTitle": record.source_title,
        "date": record.date,
        "data": data,
    });
    match flavor {
        Flavor::Sonarr => {
            if let Some(episode_id) = record.episode_arr_id {
                value["episodeId"] = json!(episode_id);
            }
        }
        Flavor::Radarr => value["movieId"] = json!(record.title_arr_id),
    }
    value
}

/// `GET /api/v3/history`. Filters: `downloadId` (the id the download client
/// reports for the job), `eventType` (1 grabbed, 3 imported, 4 failed; other
/// types read as nothing), `episodeId` on Sonarr and `movieIds` on Radarr;
/// paged by `page` and `pageSize` (default 10, at most 1000), newest first.
/// Other parameters are ignored.
///
/// `totalRecords` is exact when a download, episode or movie filter is given.
/// Without one the rows are not counted: it is the records before and on this
/// page, plus one when more follow, so it is exact on the last page; a page
/// past the end reports 0.
pub(super) async fn list(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let (_, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let params = query_params(query.as_deref());
    let (page, page_size) = match (query_int(&params, "page"), query_int(&params, "pageSize")) {
        (Ok(page), Ok(page_size)) => (page, page_size),
        (Err(response), _) | (_, Err(response)) => return response,
    };
    let event_codes = match query_ids(query.as_deref(), "eventType", EVENT_TYPES_MAX) {
        Ok(codes) if codes.is_empty() => None,
        Ok(codes) => Some(codes),
        Err(response) => return response,
    };
    let episode_arr_id = match state.flavor {
        Flavor::Sonarr => match query_int(&params, "episodeId") {
            Ok(id) => id,
            Err(response) => return response,
        },
        Flavor::Radarr => None,
    };
    let movie_arr_ids = match state.flavor {
        Flavor::Radarr => {
            match query_ids(query.as_deref(), "movieIds", ARR_HISTORY_MAX_MOVIE_IDS) {
                Ok(ids) if ids.is_empty() => None,
                Ok(ids) => Some(ids),
                Err(response) => return response,
            }
        }
        Flavor::Sonarr => None,
    };
    let request = ArrHistoryRequest {
        event_codes,
        download_id: params
            .get("downloadId")
            .map(|id| id.trim().to_owned())
            .filter(|id| !id.is_empty()),
        episode_arr_id,
        movie_arr_ids,
        page,
        page_size,
    };
    match state.auth.app.arr_compat_history(&request, &scope).await {
        Ok(page) => Json(json!({
            "page": page.page,
            "pageSize": page.page_size,
            "sortKey": "date",
            "sortDirection": "descending",
            "totalRecords": page.total,
            "records": page
                .records
                .iter()
                .map(|record| record_json(record, state.flavor))
                .collect::<Vec<_>>(),
        }))
        .into_response(),
        Err(error) => map_app_error(error),
    }
}

/// `POST /api/v3/history/failed/{id}`: blocklists the release the grab behind
/// a grab, failed-download or import record recorded, and answers 200 with
/// `{}` as Sonarr does. Any body is ignored. Nothing is removed from a
/// download client, no file or record is touched, and no search starts.
///
/// A record with no grab Scryer submitted is refused with 400 and
/// `ARR_COMPAT_HISTORY_NO_GRAB`, where Sonarr's
/// `FailedDownloadService.MarkAsFailed` throws an `InvalidOperationException`
/// that its error pipeline answers with 400. An id that names no history
/// record this endpoint may read is 404.
pub(super) async fn failed(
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
    match state
        .auth
        .app
        .arr_compat_mark_history_failed(&actor, id, &scope)
        .await
    {
        Ok(true) => Json(json!({})).into_response(),
        Ok(false) => not_found(),
        Err(error) => arr_error(error),
    }
}

#[cfg(test)]
#[path = "history_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "history_failed_tests.rs"]
mod failed_tests;
