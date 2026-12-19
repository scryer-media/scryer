use scryer_domain::{LibraryGrant, LibraryPermission, LibraryPermissionMask, MediaFacet};
use serde_json::{Value, json};

use super::repair::tests::{api_key, get, library, test_router};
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
