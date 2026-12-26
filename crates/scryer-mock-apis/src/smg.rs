use axum::extract::State;
use axum::routing::get;
use axum::{Json, Router};
use serde_json::Value;
use std::sync::Arc;

use crate::ScenarioState;
use crate::fixtures::load_fixture;

/// Build the SMG (Scryer Metadata Gateway) GraphQL mock router.
///
/// Handles:
/// - GET `/graphql` — APQ (Automatic Persisted Query) cache hit path
/// - POST `/graphql` — full query fallback path
pub fn router() -> Router<Arc<ScenarioState>> {
    Router::new().route(
        "/graphql",
        get(graphql_get_handler).post(graphql_post_handler),
    )
}

/// APQ GET handler — parses the extensions to determine the query type.
async fn graphql_get_handler(
    State(state): State<Arc<ScenarioState>>,
    axum::extract::Query(params): axum::extract::Query<std::collections::HashMap<String, String>>,
) -> Json<Value> {
    let scenario = state.current_scenario();
    let operation_name = params.get("operationName").map_or_default(String::as_str);
    tracing::debug!(scenario = %scenario, "smg graphql GET (APQ)");

    let variables = params
        .get("variables")
        .and_then(|variables| scryer_codec::json::from_str(variables).ok())
        .unwrap_or(Value::Null);
    fixture_response(operation_name, "", &variables)
}

/// POST handler — parses the query body to determine response.
async fn graphql_post_handler(
    State(state): State<Arc<ScenarioState>>,
    Json(body): Json<Value>,
) -> Json<Value> {
    let scenario = state.current_scenario();
    let query = body.get("query").and_then(Value::as_str).unwrap_or("");
    let operation_name = body
        .get("operationName")
        .and_then(Value::as_str)
        .unwrap_or_default();

    tracing::debug!(scenario = %scenario, query_len = query.len(), "smg graphql POST");

    fixture_response(operation_name, query, &body["variables"])
}

fn fixture_response(operation_name: &str, query: &str, variables: &Value) -> Json<Value> {
    let operation = if query.is_empty() {
        operation_name
    } else {
        query
    };
    let fixture =
        if operation.contains("searchTitlesBatch") || operation.contains("SearchTitlesBatch") {
            "smg/search_titles_batch.json"
        } else if operation.contains("searchTitles(") || operation.contains("SearchTitles") {
            "smg/search_titles.json"
        } else if operation.contains("resolveTitles(") || operation.contains("ResolveTitles") {
            if let Some(resolutions) = anime_resolutions(query, variables) {
                return Json(resolutions);
            }
            "smg/resolve_titles.json"
        } else if operation.contains("titles(") || operation.contains("Titles") {
            "smg/titles_movie.json"
        } else if operation.contains("metadataBulk(") || operation.contains("MetadataBulk") {
            "smg/metadata_bulk_movie.json"
        } else if operation.contains("searchTvdbBatch") || operation.contains("SearchTvdbBatch") {
            "smg/search_tvdb_batch.json"
        } else if operation.contains("searchTvdbMulti") || operation.contains("SearchTvdbMulti") {
            "smg/search_tvdb_multi.json"
        } else if operation.contains("series(") || operation.contains("GetSeries") {
            "smg/get_series.json"
        } else if operation.contains("movie(") || operation.contains("GetMovie") {
            "smg/get_movie.json"
        } else {
            "smg/search_tvdb_rich.json"
        };
    let fixture = load_fixture(fixture);
    let mut parsed: Value = scryer_codec::json::from_str(&fixture).expect("valid fixture");
    for (primary_source, capability) in [
        ("tmdb", "TMDB_PRIMARY_SERIES"),
        ("anime", "ANIME_PRIMARY_SERIES"),
    ] {
        if !declares(query, capability) {
            withhold_series(&mut parsed, primary_source);
        }
    }
    Json(parsed)
}

/// Whether the caller declares a client capability. A POSTed document carries
/// its text, so the mock can honour that; an APQ GET carries only the hash,
/// which the mock treats as Scryer's own (capable) documents.
fn declares(query: &str, capability: &str) -> bool {
    query.is_empty() || query.contains(capability)
}

/// SMG serves a series whose primary source is not TVDB only to documents that
/// declare the capability for that source.
fn withhold_series(response: &mut Value, primary_source: &str) {
    if let Some(series) = response
        .pointer_mut("/data/titles/series")
        .and_then(Value::as_array_mut)
    {
        series.retain(|item| item["primary_source"] != primary_source);
    }
}

/// The answers to refs named by an AniDB or MyAnimeList id: a filled series,
/// one SMG is still filling, and ids it cannot serve. `None` when no ref names
/// one, which leaves the request to the fixed answers.
fn anime_resolutions(query: &str, variables: &Value) -> Option<Value> {
    let refs = variables["refs"].as_array()?;
    let anime_id = |title_ref: &Value| {
        title_ref["externalIds"]
            .as_array()?
            .iter()
            .find_map(|external_id| {
                let source = external_id["source"].as_str()?;
                let id = external_id["id"].as_str()?;
                matches!(source, "anidb" | "mal").then(|| format!("{source}:{id}"))
            })
    };
    if !refs.iter().any(|title_ref| anime_id(title_ref).is_some()) {
        return None;
    }
    let answers: Value =
        scryer_codec::json::from_str(&load_fixture("smg/resolve_titles_anime.json"))
            .expect("valid fixture");
    let capable = declares(query, "ANIME_PRIMARY_SERIES");
    let resolutions = refs
        .iter()
        .enumerate()
        .map(|(ref_index, title_ref)| {
            let mut answer = anime_id(title_ref)
                .filter(|_| capable)
                .and_then(|id| answers.get(&id).cloned())
                .unwrap_or_else(|| answers["not_found"].clone());
            answer["ref_index"] = ref_index.into();
            answer
        })
        .collect::<Vec<_>>();
    Some(serde_json::json!({ "data": { "resolveTitles": resolutions } }))
}

#[cfg(test)]
mod tests {
    use super::fixture_response;
    use serde_json::{Value, json};

    fn served_series(query: &str) -> Vec<i64> {
        fixture_response("Titles", query, &Value::Null)["data"]["titles"]["series"]
            .as_array()
            .map_or_default(|series| {
                series
                    .iter()
                    .filter_map(|item| item["id"].as_i64())
                    .collect()
            })
    }

    #[test]
    fn routes_title_id_operations_by_operation_name() {
        let response = fixture_response("Titles", "", &Value::Null);
        assert!(response["data"]["titles"].is_object());

        let response = fixture_response(
            "",
            "query { searchTitles(query: \"x\") { results { title_id } } }",
            &Value::Null,
        );
        assert!(response["data"]["searchTitles"].is_object());
    }

    #[test]
    fn serves_each_primary_source_only_to_documents_that_declare_it() {
        assert_eq!(served_series(""), vec![303, 404]);
        for (capabilities, expected) in [
            (
                "[TMDB_PRIMARY_SERIES, ANIME_PRIMARY_SERIES]",
                vec![303, 404],
            ),
            ("[TMDB_PRIMARY_SERIES]", vec![303]),
            ("[ANIME_PRIMARY_SERIES]", vec![404]),
            ("[]", vec![]),
        ] {
            assert_eq!(
                served_series(&format!(
                    "query Titles {{ titles(ids: [303, 404], clientCapabilities: {capabilities}) \
                     {{ series {{ id }} }} }}"
                )),
                expected,
                "{capabilities}"
            );
        }
    }

    #[test]
    fn answers_anime_ids_with_the_series_or_why_it_is_not_there_yet() {
        let variables = json!({ "refs": [
            { "externalIds": [{ "source": "anidb", "kind": "series", "id": "4040" }] },
            { "externalIds": [{ "source": "anidb", "kind": "series", "id": "4041" }] },
            { "externalIds": [{ "source": "anidb", "kind": "series", "id": "4042" }] },
            { "externalIds": [{ "source": "anidb", "kind": "series", "id": "4043" }] },
            { "externalIds": [{ "source": "mal", "kind": "series", "id": "5043" }] },
            { "externalIds": [{ "source": "tvdb", "kind": "series", "id": "5151" }] },
        ] });
        let reasons = |query: &str| {
            let response = fixture_response("ResolveTitles", query, &variables);
            response["data"]["resolveTitles"]
                .as_array()
                .expect("resolutions")
                .iter()
                .enumerate()
                .map(|(index, item)| {
                    assert_eq!(item["ref_index"], json!(index));
                    item["reason"].as_str().expect("reason").to_string()
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(
            reasons(""),
            [
                "external_id",
                "anime_pending",
                "anidb_record_unavailable",
                "anidb_unknown",
                "mal_unknown",
                "not_found",
            ]
        );
        assert_eq!(
            reasons("query ResolveTitles { resolveTitles(refs: $refs) { reason } }"),
            ["not_found"; 6],
            "a document that does not declare the capability is not told of them"
        );
    }
}
