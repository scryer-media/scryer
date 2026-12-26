use scryer_domain::{LibraryGrant, LibraryPermission, LibraryPermissionMask, MediaFacet};
use serde_json::{Value, json};

use super::repair::tests::{api_key, get, library, post, test_router};
use crate::middleware::integration_test_common::TestContext;

const BOUND: std::time::Duration = std::time::Duration::from_secs(120);

fn field<'a>(client: &'a Value, name: &str) -> &'a Value {
    client["fields"]
        .as_array()
        .unwrap()
        .iter()
        .find(|field| field["name"] == name)
        .map(|field| &field["value"])
        .unwrap_or_else(|| panic!("no {name} field in {client}"))
}

#[tokio::test]
async fn arr_compat_lists_download_clients_without_secrets() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let series = library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
        library(&context, &admin, MediaFacet::Movie, "/fixture/movies").await;
        context
            .app
            .create_download_client_config(
                &admin,
                scryer_domain::NewDownloadClientConfig {
                    name: "Fixture Dysk".into(),
                    client_type: "infinidysk".into(),
                    config_json: json!({
                        "host": "dysk.invalid",
                        "port": "8080",
                        "use_ssl": false,
                        "api_key": "fixture-secret-key",
                    })
                    .to_string(),
                    client_priority: 1,
                    is_enabled: true,
                    proxy_config_id: None,
                },
            )
            .await
            .unwrap();
        let key = api_key(&context, &admin).await;
        let router = test_router(&context);

        for (flavor, category_field, category) in [
            ("sonarr", "tvCategory", "series"),
            ("radarr", "movieCategory", "movie"),
        ] {
            let (status, body) = get(
                &router,
                &key,
                &format!("/compat/{flavor}/api/v3/downloadclient"),
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            let clients = body.as_array().unwrap();
            assert_eq!(clients.len(), 1, "{body}");
            let client = &clients[0];
            assert_eq!(client["name"], "Fixture Dysk");
            assert_eq!(client["implementation"], "Sabnzbd");
            assert_eq!(client["protocol"], "usenet");
            assert_eq!(client["enable"], true);
            assert!(client["id"].as_i64().is_some());
            assert_eq!(field(client, "host"), "dysk.invalid");
            assert_eq!(field(client, "port"), 8080);
            assert_eq!(field(client, "useSsl"), false);
            assert_eq!(field(client, category_field), category);
            assert!(!body.to_string().contains("fixture-secret-key"), "{body}");
        }

        // The same client keeps its id across reads and flavors.
        let (_, sonarr) = get(&router, &key, "/compat/sonarr/api/v3/downloadclient").await;
        let (_, radarr) = get(&router, &key, "/compat/radarr/api/v3/downloadclient").await;
        assert_eq!(sonarr[0]["id"], radarr[0]["id"]);

        let (status, body) = get(
            &router,
            &key,
            &format!("/compat/sonarr/library/{}/api/v3/downloadclient", series.id),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(field(&body[0], "tvCategory"), "series");
    })
    .await
    .expect("bounded download client list");
}

#[tokio::test]
async fn arr_compat_download_clients_need_manage_titles() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let series = library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
        let viewer = context
            .app
            .create_user(
                &admin,
                "download-client-fixture-viewer".into(),
                "download-client-fixture-viewer-password".into(),
                scryer_domain::AppPermissionMask::NONE,
                vec![LibraryGrant {
                    user_id: String::new(),
                    library_id: series.id.clone(),
                    permissions: LibraryPermissionMask::from_permissions([LibraryPermission::View]),
                }],
            )
            .await
            .unwrap();
        let key = api_key(&context, &viewer).await;
        let router = test_router(&context);

        let (status, body) = get(&router, &key, "/compat/sonarr/api/v3/downloadclient").await;
        assert_eq!(status, axum::http::StatusCode::FORBIDDEN, "{body}");
        assert_eq!(
            body["reason"],
            scryer_application::error_reasons::authorization::LIBRARY_ACCESS_DENIED
        );
    })
    .await
    .expect("bounded download client refusal");
}

/// A stand-in InfiniDysk on a loopback port that answers the SABnzbd calls a
/// connection test makes and records the path of each.
async fn fake_infinidysk() -> (u16, std::sync::Arc<std::sync::Mutex<Vec<String>>>) {
    use axum::extract::{OriginalUri, Query};
    let seen = std::sync::Arc::new(std::sync::Mutex::new(Vec::<String>::new()));
    let recorded = seen.clone();
    let app = axum::Router::new().fallback(
        move |OriginalUri(uri): OriginalUri,
              Query(query): Query<std::collections::HashMap<String, String>>| {
            let recorded = recorded.clone();
            async move {
                recorded.lock().unwrap().push(uri.path().to_string());
                match query.get("mode").map(String::as_str) {
                    Some("version") => axum::Json(json!({ "version": "4.5.1" })),
                    _ => axum::Json(json!({ "categories": ["*", "tv"] })),
                }
            }
        },
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    tokio::spawn(async move { axum::serve(listener, app).await.unwrap() });
    (port, seen)
}

fn test_body(id: i64, host: &str, port: u16, url_base: &str) -> Value {
    json!({
        "id": id,
        "implementation": "Sabnzbd",
        "configContract": "SabnzbdSettings",
        "fields": [
            { "order": 0, "name": "host", "value": host },
            { "order": 1, "name": "port", "value": port },
            { "order": 2, "name": "useSsl", "value": false },
            { "order": 3, "name": "urlBase", "value": url_base },
            { "order": 4, "name": "tvCategory", "value": "tv" },
        ],
    })
}

#[tokio::test]
async fn arr_compat_tests_a_listed_client_under_another_url_base_only() {
    tokio::time::timeout(BOUND, async {
        let (port, seen) = fake_infinidysk().await;
        let context = TestContext::new().await;
        let admin = context.app.find_or_create_default_user().await.unwrap();
        library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
        context
            .app
            .create_download_client_config(
                &admin,
                scryer_domain::NewDownloadClientConfig {
                    name: "Fixture Dysk".into(),
                    client_type: "infinidysk".into(),
                    config_json: json!({
                        "host": "127.0.0.1",
                        "port": port.to_string(),
                        "use_ssl": false,
                        "api_key": "fixture-secret-key",
                    })
                    .to_string(),
                    client_priority: 1,
                    is_enabled: true,
                    proxy_config_id: None,
                },
            )
            .await
            .unwrap();
        let key = api_key(&context, &admin).await;
        let router = test_router(&context);

        let (status, body) = get(&router, &key, "/compat/sonarr/api").await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        assert_eq!(body["current"], "v3");

        let (_, list) = get(&router, &key, "/compat/sonarr/api/v3/downloadclient").await;
        let id = list[0]["id"].as_i64().unwrap();
        let (status, one) = get(
            &router,
            &key,
            &format!("/compat/sonarr/api/v3/downloadclient/{id}"),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{one}");
        assert_eq!(one, list[0]);
        let (status, _) = get(
            &router,
            &key,
            &format!("/compat/sonarr/api/v3/downloadclient/{}", id + 1000),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::NOT_FOUND);

        // The client is dialled at its own address under the posted URL base.
        let (status, body) = post(
            &router,
            &key,
            "/compat/sonarr/api/v3/downloadclient/test",
            test_body(id, "127.0.0.1", port, "/fixture-probe"),
        )
        .await;
        assert_eq!(status, axum::http::StatusCode::OK, "{body}");
        let dialled = seen.lock().unwrap().clone();
        assert!(!dialled.is_empty(), "the client was dialled");
        assert!(
            dialled.iter().all(|path| path == "/fixture-probe/api"),
            "{dialled:?}"
        );

        // Any other address is refused before anything is dialled.
        seen.lock().unwrap().clear();
        for (body, reason) in [
            (
                test_body(id, "elsewhere.invalid", port, "/fixture-probe"),
                "ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH",
            ),
            (
                test_body(id, "127.0.0.1", port.wrapping_add(1), "/fixture-probe"),
                "ARR_COMPAT_DOWNLOAD_CLIENT_ADDRESS_MISMATCH",
            ),
            (
                test_body(id + 1000, "127.0.0.1", port, "/fixture-probe"),
                "ARR_COMPAT_DOWNLOAD_CLIENT_UNKNOWN",
            ),
        ] {
            let (status, refused) = post(
                &router,
                &key,
                "/compat/sonarr/api/v3/downloadclient/test",
                body,
            )
            .await;
            assert_eq!(status, axum::http::StatusCode::BAD_REQUEST, "{refused}");
            assert_eq!(refused[0]["errorCode"], reason, "{refused}");
        }
        assert!(
            seen.lock().unwrap().is_empty(),
            "a refused test dials nothing"
        );
    })
    .await
    .expect("bounded download client test");
}

#[tokio::test]
async fn arr_compat_download_clients_follow_the_routing_a_grab_uses() {
    tokio::time::timeout(BOUND, async {
        let context = TestContext::new().await;
        crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
            .await
            .unwrap();
        let admin = context.app.find_or_create_default_user().await.unwrap();
        let series = library(&context, &admin, MediaFacet::Series, "/fixture/series").await;
        let mut client_ids = Vec::new();
        for (priority, name) in [(1, "Fixture Dysk"), (2, "Fixture Spare")] {
            let created = context
                .app
                .create_download_client_config(
                    &admin,
                    scryer_domain::NewDownloadClientConfig {
                        name: name.into(),
                        client_type: "infinidysk".into(),
                        config_json: json!({
                            "host": "dysk.invalid",
                            "port": "8080",
                            "use_ssl": false,
                            "api_key": "fixture-secret-key",
                        })
                        .to_string(),
                        client_priority: priority,
                        is_enabled: true,
                        proxy_config_id: None,
                    },
                )
                .await
                .unwrap();
            client_ids.push(created.id);
        }
        let set = async |key: &str, scope_id: &str, value: String| {
            context
                .settings_store
                .upsert_setting_value(
                    "system",
                    key,
                    Some(scope_id.to_string()),
                    value,
                    "integration_test",
                    None,
                )
                .await
                .unwrap();
        };
        let only_first = json!({
            client_ids[0].as_str(): { "enabled": true, "category": "tv-first" },
        })
        .to_string();
        set(
            "download_client.default_category",
            "series",
            json!("tv-default").to_string(),
        )
        .await;
        set("download_client.routing", "series", only_first.clone()).await;
        let key = api_key(&context, &admin).await;
        let router = test_router(&context);
        let clients = async |uri: String| {
            let (status, body) = get(&router, &key, &uri).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            body.as_array()
                .unwrap()
                .iter()
                .map(|client| {
                    (
                        client["name"].as_str().unwrap().to_string(),
                        client["enable"].as_bool().unwrap(),
                        field(client, "tvCategory").as_str().unwrap().to_string(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let row = |name: &str, enabled: bool, category: &str| {
            (name.to_string(), enabled, category.to_string())
        };
        let facet_uri = || "/compat/sonarr/api/v3/downloadclient".to_string();
        let library_uri = || format!("/compat/sonarr/library/{}/api/v3/downloadclient", series.id);

        // A client the facet's routing does not name takes grabs, under the
        // facet's default category. A library with no routing of its own reads
        // the facet's.
        let from_facet = [
            row("Fixture Dysk", true, "tv-first"),
            row("Fixture Spare", true, "tv-default"),
        ];
        assert_eq!(clients(facet_uri()).await, from_facet);
        assert_eq!(clients(library_uri()).await, from_facet);

        // A client the library's own routing does not name takes none.
        set("download_client.routing", &series.id, only_first).await;
        assert_eq!(
            clients(library_uri()).await,
            [
                row("Fixture Dysk", true, "tv-first"),
                row("Fixture Spare", false, "tv-default"),
            ]
        );
        assert_eq!(clients(facet_uri()).await, from_facet);

        // Library routing that cannot be read is passed over for the facet's.
        set("download_client.routing", &series.id, "[]".to_string()).await;
        assert_eq!(clients(library_uri()).await, from_facet);

        // The routing's order is the order a grab tries clients in, whatever
        // priority the clients themselves carry.
        let order = async || {
            let (status, body) = get(&router, &key, &facet_uri()).await;
            assert_eq!(status, axum::http::StatusCode::OK, "{body}");
            body.as_array()
                .unwrap()
                .iter()
                .map(|client| {
                    (
                        client["name"].as_str().unwrap().to_string(),
                        client["priority"].as_i64().unwrap(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let place = |name: &str, priority: i64| (name.to_string(), priority);
        let spare_first = format!(
            r#"{{"{}":{{"enabled":true}},"{}":{{"enabled":true}}}}"#,
            client_ids[1], client_ids[0]
        );
        set("download_client.routing", "series", spare_first).await;
        assert_eq!(
            order().await,
            [place("Fixture Spare", 1), place("Fixture Dysk", 2)]
        );

        // Facet routing that cannot be read leaves each client its own.
        set("download_client.routing", "series", "[]".to_string()).await;
        assert_eq!(
            order().await,
            [place("Fixture Dysk", 1), place("Fixture Spare", 2)]
        );
    })
    .await
    .expect("bounded download client routing");
}
