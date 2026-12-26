//! `GET /api/v3/queue` and `GET /api/v3/queue/details`: the downloads still
//! in a client's queue, from the in-memory download queue. As in Sonarr, a
//! series download is one record per episode, all with the same `downloadId`.

use axum::{
    Json,
    extract::{RawQuery, State},
    http::HeaderMap,
    response::{IntoResponse, Response},
};
use scryer_application::arr_compat::{
    ARR_QUEUE_MAX_EPISODE_IDS, ArrQueueDetailsFilter, ArrQueueProtocol, ArrQueueRequest,
    ArrQueueView,
};
use serde_json::{Value, json};

use super::repair::{arr_error, query_ids, query_int, query_params, read_scope};
use super::{CompatState, Flavor, LibraryPath};

fn record_json(record: &ArrQueueView, flavor: Flavor) -> Value {
    let status_messages = if record.status_messages.is_empty() {
        json!([])
    } else {
        json!([{ "title": record.title, "messages": record.status_messages }])
    };
    let mut value = json!({
        "id": record.arr_id,
        "title": record.title,
        "downloadId": record.download_id,
        "downloadClient": record.download_client,
        "protocol": record.protocol.wire_name(),
        "status": record.states.status.wire_name(),
        "trackedDownloadState": record.states.tracked_download_state.wire_name(),
        "trackedDownloadStatus": record.states.tracked_download_status.wire_name(),
        "statusMessages": status_messages,
    });
    if let Some(message) = &record.error_message {
        value["errorMessage"] = json!(message);
    }
    match flavor {
        Flavor::Sonarr => {
            value["seriesId"] = json!(record.title_arr_id);
            if let Some(episode_id) = record.episode_arr_id {
                value["episodeId"] = json!(episode_id);
            }
        }
        Flavor::Radarr => value["movieId"] = json!(record.title_arr_id),
    }
    value
}

/// `GET /api/v3/queue`, in Sonarr's paging envelope: `page` and `pageSize`
/// (default 10, at most 5000), soonest to finish first. `protocol` (`usenet`
/// or `torrent`, by name or number) narrows the records; an unknown value is
/// ignored, as are all other parameters. `totalRecords` is exact; a page past
/// the end is empty.
pub(super) async fn list(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let (actor, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let params = query_params(query.as_deref());
    let (page, page_size) = match (query_int(&params, "page"), query_int(&params, "pageSize")) {
        (Ok(page), Ok(page_size)) => (page, page_size),
        (Err(response), _) | (_, Err(response)) => return response,
    };
    let request = ArrQueueRequest {
        page,
        page_size,
        protocol: params
            .get("protocol")
            .and_then(|raw| ArrQueueProtocol::parse(raw)),
    };
    match state
        .auth
        .app
        .arr_compat_queue(&actor, &request, &scope)
        .await
    {
        Ok(page) => Json(json!({
            "page": page.page,
            "pageSize": page.page_size,
            "sortKey": "timeleft",
            "sortDirection": "ascending",
            "totalRecords": page.total,
            "records": page
                .records
                .iter()
                .map(|record| record_json(record, state.flavor))
                .collect::<Vec<_>>(),
        }))
        .into_response(),
        Err(error) => arr_error(error),
    }
}

/// `GET /api/v3/queue/details`: the records, as a bare array, of the series
/// (`seriesId`) or episodes (`episodeIds`, repeated or comma-separated, at
/// most 1000) on Sonarr, or of the movie (`movieId`) on Radarr. `seriesId`
/// wins over `episodeIds`, as in Sonarr; with neither, every record. Ids that
/// name nothing give no records. Other parameters are ignored.
pub(super) async fn details(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    RawQuery(query): RawQuery,
) -> Response {
    let (actor, _, scope) = match read_scope(&state, &headers, path).await {
        Ok(scope) => scope,
        Err(response) => return response,
    };
    let params = query_params(query.as_deref());
    let filter = match state.flavor {
        Flavor::Sonarr => match query_int(&params, "seriesId") {
            Err(response) => return response,
            Ok(Some(series)) => ArrQueueDetailsFilter::Title(series),
            Ok(None) => {
                match query_ids(query.as_deref(), "episodeIds", ARR_QUEUE_MAX_EPISODE_IDS) {
                    Err(response) => return response,
                    Ok(ids) if ids.is_empty() => ArrQueueDetailsFilter::All,
                    Ok(ids) => ArrQueueDetailsFilter::Episodes(ids),
                }
            }
        },
        Flavor::Radarr => match query_int(&params, "movieId") {
            Err(response) => return response,
            Ok(Some(movie)) => ArrQueueDetailsFilter::Title(movie),
            Ok(None) => ArrQueueDetailsFilter::All,
        },
    };
    match state
        .auth
        .app
        .arr_compat_queue_details(&actor, &filter, &scope)
        .await
    {
        Ok(records) => Json(
            records
                .iter()
                .map(|record| record_json(record, state.flavor))
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(error) => arr_error(error),
    }
}

#[cfg(test)]
#[path = "queue_tests.rs"]
mod tests;
