use scryer_application::{AppError, MetadataGateway, TitleExternalRef};
use scryer_domain::ExternalId;
use serde_json::json;
use std::assert_matches;
use wiremock::matchers::{method, path, query_param};
use wiremock::{Mock, MockServer, Request, ResponseTemplate};

use super::super::{MetadataGatewayClient, SmgEnrollmentConfig};
use super::{OP_LIST_CHART_CATALOG, OP_LIST_CHART_ITEMS};

fn unsigned_client(endpoint: String) -> MetadataGatewayClient {
    MetadataGatewayClient::new_without_enrollment_store(
        endpoint,
        SmgEnrollmentConfig {
            registration_secret: None,
        },
    )
}

fn query_variables(request: &Request) -> serde_json::Value {
    let raw = request
        .url
        .query_pairs()
        .find(|(key, _)| key == "variables")
        .map(|(_, value)| value.into_owned())
        .expect("APQ GET carries variables");
    serde_json::from_str(&raw).expect("variables are JSON")
}

fn chart_entry(rank: i64, title_id: Option<i64>, imdb: &str) -> serde_json::Value {
    json!({
        "rank": rank,
        "title_id": title_id,
        "resolved": title_id.is_some(),
        "kind": if title_id.is_some() { "movie" } else { "unknown" },
        "external_ids": [
            {"source": "imdb", "kind": "title", "id": imdb, "key": format!("imdb:title:{imdb}")}
        ],
        "display_title": format!("Fixture Ranked Title {rank}"),
        "year": 2031,
        "poster_url": if rank == 1 { json!("https://images.invalid/one.jpg") } else { json!("") }
    })
}

#[tokio::test]
async fn chart_catalog_reads_every_public_chart() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/graphql"))
        .and(query_param("operationName", OP_LIST_CHART_CATALOG))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"listChartCatalog": [{
                "provider": "tmdb",
                "chart_key": "tmdb.popular.movie",
                "scope": "global",
                "label": "Popular movies",
                "kinds": ["movie"],
                "refreshed_at": "2031-01-01T00:00:00Z",
                "item_count": 100
            }]}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let client = unsigned_client(format!("{}/graphql", server.uri()));

    let catalog = client.list_chart_catalog("eng").await.expect("catalog");

    assert_eq!(catalog.len(), 1);
    assert_eq!(catalog[0].chart_key, "tmdb.popular.movie");
    assert_eq!(catalog[0].kinds, vec!["movie".to_string()]);
    assert_eq!(catalog[0].item_count, 100);
    let requests = server.received_requests().await.expect("captured");
    assert_eq!(query_variables(&requests[0]), json!({"language": "eng"}));
}

#[tokio::test]
async fn chart_items_keep_chart_order_and_map_ids() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/graphql"))
        .and(query_param("operationName", OP_LIST_CHART_ITEMS))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"listChartItems": [
                chart_entry(1, Some(7001), "tt0000701"),
                chart_entry(2, Some(7002), "tt0000702")
            ]}
        })))
        .expect(1)
        .mount(&server)
        .await;
    let client = unsigned_client(format!("{}/graphql", server.uri()));

    let items = client
        .list_chart_items("tmdb", "tmdb.popular.movie", "global", 250, "eng")
        .await
        .expect("chart items");

    assert_eq!(
        items.iter().map(|item| item.rank).collect::<Vec<_>>(),
        vec![1, 2]
    );
    assert_eq!(items[0].title_id, Some(7001));
    assert_eq!(
        items[0].poster_url.as_deref(),
        Some("https://images.invalid/one.jpg")
    );
    assert_eq!(items[1].poster_url, None, "a blank poster is no poster");
    assert_eq!(items[0].external_ids[0].source, "imdb");
    assert_eq!(items[0].external_ids[0].value, "tt0000701");
    let requests = server.received_requests().await.expect("captured");
    assert_eq!(
        query_variables(&requests[0]),
        json!({
            "provider": "tmdb",
            "chartKey": "tmdb.popular.movie",
            "scope": "global",
            "limit": 250,
            "language": "eng"
        })
    );
}

#[tokio::test]
async fn an_unknown_chart_is_an_error_not_an_empty_list() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/graphql"))
        .and(query_param("operationName", OP_LIST_CHART_ITEMS))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "errors": [{"message": "unknown chart"}]
        })))
        .mount(&server)
        .await;
    let client = unsigned_client(format!("{}/graphql", server.uri()));

    let error = client
        .list_chart_items("tmdb", "tmdb.missing", "global", 250, "eng")
        .await
        .expect_err("unknown chart");
    assert_matches!(
        &error, AppError::Repository(message) | AppError::RepositoryFailure { message, .. } if message == "unknown chart"
    );
}

fn alias_ref(source: &str, value: &str) -> TitleExternalRef {
    TitleExternalRef {
        smg_id: None,
        external_ids: vec![ExternalId {
            source: source.to_string(),
            kind: None,
            value: value.to_string(),
        }],
    }
}

#[tokio::test]
async fn list_movie_targets_deduplicate_and_use_bounded_http_batches() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(query_param("operationName", "ListMovieTargets"))
        .respond_with(|request: &Request| {
            let variables = query_variables(request);
            let ids = variables["movieIds"].as_array().unwrap();
            assert!(ids.len() <= 50);
            ResponseTemplate::new(200).set_body_json(json!({"data": {"listMovieTargets":
                ids.iter().map(|id| json!({"movie_id": id, "parents": []})).collect::<Vec<_>>()
            }}))
        })
        .expect(3)
        .mount(&server)
        .await;
    let client = unsigned_client(format!("{}/graphql", server.uri()));
    let ids = (1..=101).chain(1..=101).collect::<Vec<i64>>();
    assert_eq!(client.list_movie_targets(&ids).await.unwrap().len(), 101);
    let requests = server.received_requests().await.unwrap();
    assert_eq!(
        requests
            .iter()
            .map(|request| query_variables(request)["movieIds"]
                .as_array()
                .unwrap()
                .len())
            .collect::<Vec<_>>(),
        [50, 50, 1]
    );
}

#[tokio::test]
async fn a_parent_series_without_a_tvdb_id_does_not_fail_the_batch() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(query_param("operationName", "ListMovieTargets"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "data": {"listMovieTargets": [
                {"movie_id": 1, "parents": [{"title_id": 41, "tvdb_id": null, "name": "Fixture A"}]},
                {"movie_id": 2, "parents": [{"title_id": 42, "tvdb_id": 0, "name": "Fixture B"}]},
                {"movie_id": 3, "parents": [{"title_id": 43, "tvdb_id": 900003, "name": "Fixture C"}]}
            ]}
        })))
        .mount(&server)
        .await;
    let client = unsigned_client(format!("{}/graphql", server.uri()));
    let targets = client.list_movie_targets(&[1, 2, 3]).await.unwrap();
    assert_eq!(targets.len(), 3);
    assert_eq!(targets[0].parents[0].tvdb_id, None);
    assert_eq!(targets[2].parents[0].tvdb_id, Some(900003));
}

#[tokio::test]
async fn list_movie_targets_never_treat_incomplete_or_failed_responses_as_standalone() {
    for body in [
        json!({"data": {"listMovieTargets": []}}),
        json!({"data": {"listMovieTargets": [{"movie_id": 2, "parents": []}]}}),
        json!({"data": {"listMovieTargets": [{"movie_id": 1, "parents": [{"title_id": 0, "tvdb_id": 4, "name": "Parent"}]}]}}),
        json!({"errors": [{"message": "relationship service unavailable"}]}),
    ] {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(query_param("operationName", "ListMovieTargets"))
            .respond_with(ResponseTemplate::new(200).set_body_json(body))
            .mount(&server)
            .await;
        let client = unsigned_client(format!("{}/graphql", server.uri()));
        assert!(client.list_movie_targets(&[1]).await.is_err());
    }
}

#[tokio::test]
async fn resolve_titles_sends_alias_sources_and_rebases_batches() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/graphql"))
        .and(query_param(
            "operationName",
            super::super::OP_RESOLVE_TITLES,
        ))
        .respond_with(|request: &Request| {
            let variables = query_variables(request);
            let count = variables["refs"].as_array().map_or_default(Vec::len);
            let items = Vec::from_fn(count, |index| {
                json!({
                    "ref_index": index,
                    "resolved": true,
                    "title_id": 9000 + index as i64,
                    "kind": variables["kind"],
                    "primary_source": "anilist",
                    "redirected_from": null,
                    "created": false,
                    "external_ids": [],
                    "reason": ""
                })
            });
            ResponseTemplate::new(200).set_body_json(json!({"data": {"resolveTitles": items}}))
        })
        .expect(2)
        .mount(&server)
        .await;
    let client = unsigned_client(format!("{}/graphql", server.uri()));
    let mut refs = Vec::from_fn(super::METADATA_GATEWAY_MAX_TITLE_BULK_BATCH + 2, |n| {
        alias_ref("anilist", &format!("{}", 100 + n))
    });
    refs[0].smg_id = Some(55);

    let resolutions = client
        .resolve_titles(&refs, "anime", true)
        .await
        .expect("resolve");

    assert_eq!(resolutions.len(), refs.len());
    assert_eq!(
        resolutions.last().map(|resolution| resolution.ref_index),
        Some(refs.len() - 1)
    );
    let requests = server.received_requests().await.expect("captured");
    let first = query_variables(&requests[0]);
    assert_eq!(first["kind"], "anime");
    assert_eq!(first["createMissing"], true);
    assert_eq!(
        first["refs"][0],
        json!({"id": 55, "externalIds": [{"source": "anilist", "id": "100"}]})
    );
}
