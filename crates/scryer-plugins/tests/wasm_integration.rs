// disk-guard: test, example and build-script code may call the filesystem directly.
#![allow(clippy::disallowed_methods)]

use std::assert_matches;
use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::mpsc;
use std::sync::{Arc, Once};
use std::time::{Duration, Instant};

use chrono::Utc;
use scryer_application::{IndexerPluginProvider, SubtitlePluginProvider};
use scryer_domain::IndexerConfig;

static TEST_WASM_RUNTIME: Once = Once::new();

fn initialize_wasm_runtime_for_tests() {
    TEST_WASM_RUNTIME.call_once(|| {
        let _ = tracing_subscriber::fmt().with_test_writer().try_init();
        // Nextest gives each test a process, so this test-only cache is shared
        // across the suite instead of recompiling the same modules per test.
        // It lives under the build directory, not the system temp dir, which
        // macOS clears on reboot; CI points the root at a restored cache.
        let root = match std::env::var_os("SCRYER_WASMTIME_TEST_CACHE_ROOT") {
            Some(root) if !root.is_empty() => std::path::PathBuf::from(root),
            _ => std::path::PathBuf::from(env!("CARGO_TARGET_TMPDIR")),
        };
        let cache_dir = root.join("scryer-wasmtime-integration-cache");
        scryer_plugins::initialize_wasm_runtime_at(cache_dir)
            .expect("test Wasmtime cache must initialize");
    });
}

fn fixtures_dir() -> std::path::PathBuf {
    initialize_wasm_runtime_for_tests();
    std::env::var_os("SCRYER_TEST_PLUGIN_FIXTURES_DIR")
        .map(std::path::PathBuf::from)
        .expect("cargo nextest must generate the test plugin fixture before running this binary")
}

fn test_config(provider_type: &str) -> IndexerConfig {
    initialize_wasm_runtime_for_tests();
    IndexerConfig {
        last_error_code: None,
        id: "idx-1".to_string(),
        name: "Test".to_string(),
        provider_type: provider_type.to_string(),
        base_url: "https://example.com".to_string(),
        api_key_encrypted: None,
        rate_limit_seconds: None,
        rate_limit_burst: None,
        max_queries_per_minute: None,
        max_requests_per_month: None,
        max_grabs_per_month: None,
        max_requests_per_day: None,
        max_grabs_per_day: None,
        disabled_until: None,
        is_enabled: true,
        enable_interactive_search: true,
        enable_auto_search: true,
        proxy_config_id: None,
        download_client_id: None,
        seeding_profile_id: None,
        managed_parent_config_id: None,
        managed_child_key: None,
        managed_metadata_json: None,
        caps_snapshot_json: None,
        last_health_status: None,
        last_error_message: None,
        last_error_at: None,
        config_json: None,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    }
}

#[test]
fn load_test_indexer_plugin() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();

    let types = provider.available_provider_types();
    assert_eq!(types, vec!["test"]);
}

#[test]
fn test_indexer_creates_client() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();

    let client = provider.client_for_provider(&test_config("test"));
    assert!(
        client.is_some(),
        "should create a client for provider_type 'test'"
    );
}

#[test]
fn unknown_provider_returns_none() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();

    assert!(
        provider
            .client_for_provider(&test_config("nonexistent"))
            .is_none()
    );
}

#[tokio::test]
async fn test_indexer_search() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();

    let client = provider.client_for_provider(&test_config("test")).unwrap();

    use scryer_application::SearchMode;
    let results = client
        .search(
            "Glass Harbor Part Two".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            SearchMode::Auto,
            scryer_application::IndexerErrorOperation::AutomaticSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap()
        .results;

    assert_eq!(results.len(), 1);
    let r = &results[0];
    assert!(r.title.contains("Glass Harbor Part Two"));
    assert_eq!(r.size_bytes, Some(8_000_000_000));
    assert!(r.source.contains("Test"));
}

fn challenge_config(base_url: &str, answer: &str) -> IndexerConfig {
    IndexerConfig {
        last_error_code: None,
        config_json: Some(
            serde_json::json!({ "base_url": base_url, "challenge_answer": answer }).to_string(),
        ),
        ..test_config("test")
    }
}

async fn search_title(client: &dyn scryer_application::IndexerClient) -> String {
    client
        .search(
            "Lantern Row".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap()
        .results
        .remove(0)
        .title
}

/// The login challenge is fetched under the draft settings, and the session
/// that showed it is the one the answer reaches: a connection test with the
/// answer starts from it, and the saved indexer after that starts from the
/// session the test signed in. Different settings never see it.
#[tokio::test]
async fn login_challenge_session_carries_to_clients_of_the_same_settings() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();

    let draft = provider
        .client_for_provider(&challenge_config("https://tracker.example", ""))
        .unwrap();
    let challenge = draft.login_challenge().await.unwrap().unwrap();
    assert_eq!(challenge.answer_field_key, "challenge_answer");
    assert_eq!(challenge.content_type, "image/png");
    assert_eq!(challenge.image_base64, "iVBORw==");

    let answered_test = provider
        .client_for_provider(&challenge_config("https://tracker.example", "solved"))
        .unwrap();
    assert!(
        search_title(answered_test.as_ref())
            .await
            .ends_with("session-challenge-session")
    );

    let saved = provider
        .client_for_provider(&challenge_config("https://tracker.example", "solved"))
        .unwrap();
    assert!(
        search_title(saved.as_ref())
            .await
            .ends_with("session-signed-in")
    );

    let elsewhere = provider
        .client_for_provider(&challenge_config("https://other-tracker.example", "solved"))
        .unwrap();
    assert!(!search_title(elsewhere.as_ref()).await.contains("session-"));
}

/// This is intentionally opt-in: the component artifact is built in the plugin
/// worktree, while this suite owns only the normal Scryer host path. When both
/// are available it proves the artifact registers as a WASIp2 indexer component
/// and reaches the assigned Trawl proxy through the ordinary indexer
/// provider/client route, for search and for the indexer-owned grab.
///
/// Point `CARDIGANN_COMPONENT_WASM` at
/// `indexers/cardigann-engine/target/variants/baseline/wasm32-wasip2/plugin-release/cardigann_engine.wasm`.
#[tokio::test(flavor = "multi_thread")]
async fn real_cardigann_component_wasm_searches_through_assigned_trawl_proxy() {
    use scryer_application::PluginDescriptorLoader;
    use wiremock::matchers::{body_json, header_regex, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let Some(wasm_path) = std::env::var_os("CARDIGANN_COMPONENT_WASM") else {
        return;
    };
    initialize_wasm_runtime_for_tests();
    let wasm = std::fs::read(wasm_path).expect("CARDIGANN_COMPONENT_WASM must be readable");
    let target = MockServer::start().await;
    let proxy = MockServer::start().await;
    let target_url = format!("{}/search?q=debian", target.uri());
    let download_url = format!("{}/download/1", target.uri());
    let result_html = "<table><tr class=result><td><a class=title href='/details/1'>Debian 13</a><a class=download href='/download/1'>DL</a></td><td class=size>2 GiB</td><td class=seeders>42</td></tr></table>";
    let torrent_body = "d4:infod4:name4:testee";

    // The tracker challenges anything without clearance, and serves the real
    // page once the solver's cookie is present. That is the shape the component
    // host expects: it solves, then replays against the origin so the guest sees
    // raw tracker bytes rather than browser-rendered solver content.
    Mock::given(method("GET"))
        .and(path("/search"))
        .and(query_param("q", "debian"))
        .and(header_regex("cookie", "cf_clearance=ready"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "text/html")
                .set_body_string(result_html),
        )
        .with_priority(1)
        .mount(&target)
        .await;
    Mock::given(method("GET"))
        .and(path("/download/1"))
        .and(header_regex("cookie", "cf_clearance=ready"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("content-type", "application/x-bittorrent")
                .set_body_string(torrent_body),
        )
        .with_priority(1)
        .mount(&target)
        .await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(403)
                .insert_header("content-type", "text/html")
                .set_body_string("<title>Just a moment...</title><div>cf-chl</div>"),
        )
        .with_priority(100)
        .mount(&target)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1"))
        .and(body_json(serde_json::json!({
            "cmd": "request.get",
            "url": target_url,
            "maxTimeout": 60_000,
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "ok",
            "solution": {
                "url": target_url,
                "status": 200,
                "headers": { "content-type": "text/html" },
                "cookies": [{ "name": "cf_clearance", "value": "ready" }],
                "userAgent": "Trawl test",
                "response": result_html,
            }
        })))
        .with_priority(1)
        .mount(&proxy)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1"))
        .and(body_json(serde_json::json!({
            "cmd": "request.get",
            "url": download_url,
            "maxTimeout": 60_000,
        })))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "status": "ok",
            "solution": {
                "url": download_url,
                "status": 200,
                "headers": { "content-type": "application/x-bittorrent" },
                "cookies": [{ "name": "cf_clearance", "value": "ready" }],
                "userAgent": "Trawl test",
                "response": torrent_body,
            }
        })))
        .with_priority(1)
        .mount(&proxy)
        .await;
    Mock::given(method("POST"))
        .and(path("/v1"))
        .respond_with(ResponseTemplate::new(500).set_body_string("unexpected Trawl request"))
        .with_priority(100)
        .mount(&proxy)
        .await;

    let descriptor = scryer_plugins::WasmPluginDescriptorLoader
        .load_descriptor_from_wasm_bytes(&wasm)
        .expect("the component artifact must pass the normal descriptor loader");
    let provider = scryer_plugins::build_indexer_plugin_provider(
        &[scryer_application::ExternalPluginWasm {
            bytes: &wasm,
            first_party: true,
        }],
        &[],
    );
    assert!(
        provider
            .available_provider_types()
            .contains(&descriptor.provider_type().to_string()),
        "the component artifact must register through the normal external indexer provider"
    );
    assert_eq!(descriptor.provider_type(), "cardigann");
    let mut config = test_config("cardigann");
    let definition_yaml = format!(
        r#"
id: fixture
name: Fixture
type: public
links: ["{}/"]
caps:
  categorymappings:
    - {{ id: 7, cat: Movies }}
search:
  paths:
    - path: search
      inputs: {{ q: "{{{{ .Keywords }}}}" }}
  rows:
    selector: tr.result
  fields:
    title: {{ selector: a.title }}
    details: {{ selector: a.title, attribute: href }}
    download: {{ selector: a.download, attribute: href }}
    size: {{ selector: td.size }}
    seeders: {{ selector: td.seeders }}
"#,
        target.uri(),
    );
    config.config_json = Some(
        serde_json::json!({
            "base_url": target.uri(),
            "definition_yaml": definition_yaml,
        })
        .to_string(),
    );
    let now = Utc::now();
    let proxy_config = scryer_domain::ProxyConfig {
        reach_through_proxy_config_id: None,
        reach_through: None,
        id: "trawl-cardigann".to_string(),
        name: "Trawl".to_string(),
        provider_type: scryer_domain::ProxyProviderType::Trawl,
        protocol: Some(scryer_domain::ChallengeSolverProtocol::RequestSolutionV1),
        username_encrypted: None,
        password_encrypted: None,
        remote_dns: false,
        base_url: proxy.uri(),
        request_timeout_seconds: 60,
        is_enabled: true,
        last_health_status: None,
        last_error_message: None,
        last_error_at: None,
        created_at: now,
        updated_at: now,
        host_key_fingerprint: None,
        host_key_pinned_at: None,
        private_key_encrypted: None,
        private_key_passphrase_encrypted: None,
        peer_public_key: None,
        preshared_key_encrypted: None,
        tunnel_public_key: None,
        tunnel_addresses: Vec::new(),
        tunnel_dns_servers: Vec::new(),
        tunnel_mtu: None,
        tunnel_keepalive_seconds: None,
    };

    let client = provider
        .client_for_provider_with_proxy(&config, Some(&proxy_config))
        .expect("normal provider path must build a component client");
    let response = client
        .search(
            "debian".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .expect("proxied component search should complete");

    assert_eq!(response.results.len(), 1);
    let result = &response.results[0];
    assert_eq!(result.title, "Debian 13");
    assert_eq!(result.size_bytes, Some(2 * 1024 * 1024 * 1024));
    assert_eq!(
        result.download_url.as_deref(),
        Some(format!("{}/download/1", target.uri()).as_str())
    );
    let artifact = client
        .resolve_download(&download_url)
        .await
        .expect("proxied component grab should complete")
        .expect("the component implements grab");
    match artifact {
        scryer_application::ResolvedDownloadArtifact::TorrentFile { bytes, .. } => {
            assert_eq!(bytes, torrent_body.as_bytes());
        }
        other => panic!("expected torrent artifact, got {other:?}"),
    }
    // The tracker sees exactly one cleared request per operation and never an
    // unproxied one. Only the search needed a solve: the grab reused the stored
    // clearance session, so the proxy was asked once.
    assert_eq!(target.received_requests().await.unwrap().len(), 2);
    assert_eq!(proxy.received_requests().await.unwrap().len(), 1);
}

#[test]
fn empty_dir_loads_no_plugins() {
    let tmp = tempfile::tempdir().unwrap();
    let provider = scryer_plugins::load_indexer_plugins(tmp.path()).unwrap();
    assert!(provider.available_provider_types().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn real_cardigann_network_endpoints_authorize_only_configured_instance() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};
    let Some(wasm_path) = std::env::var_os("CARDIGANN_COMPONENT_WASM") else {
        return;
    };
    initialize_wasm_runtime_for_tests();
    let wasm = std::fs::read(wasm_path).unwrap();
    let descriptor = scryer_application::PluginDescriptorLoader::load_descriptor_from_wasm_bytes(
        &scryer_plugins::WasmPluginDescriptorLoader,
        &wasm,
    )
    .expect("endpoint component descriptor must load");
    assert!(
        descriptor
            .indexer()
            .unwrap()
            .capabilities
            .resolve_network_endpoints
    );
    let api = MockServer::start().await;
    let api_url = api.uri().replace("127.0.0.1", "localhost");
    Mock::given(method("POST"))
        .and(path("/login"))
        .respond_with(ResponseTemplate::new(200))
        .mount(&api)
        .await;
    let html = format!(
        "<table><tr class=result><td><a class=title>Fixture</a><a class=download href='{api_url}/download/1'>DL</a></td></tr></table>"
    );
    Mock::given(method("GET"))
        .and(path("/search"))
        .respond_with(ResponseTemplate::new(200).set_body_string(html))
        .mount(&api)
        .await;
    let torrent = "d4:infod4:name4:testee";
    Mock::given(method("GET"))
        .and(path("/download/1"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(torrent)
                .insert_header("Content-Type", "application/x-bittorrent"),
        )
        .mount(&api)
        .await;
    let definition = format!(
        r#"
id: endpoint-fixture
name: Endpoint Fixture
type: public
links: ["http://127.0.0.1/"]
caps: {{}}
settings:
  - name: apiurl
    type: text
    default: "{api_url}"
login:
  method: post
  path: "{{{{ .Config.apiurl }}}}/login"
search:
  paths:
    - path: "{{{{ .Config.apiurl }}}}/search"
  rows:
    selector: tr.result
  fields:
    title: {{ selector: a.title }}
    details: {{ selector: a.download, attribute: href }}
    download: {{ text: "{{{{ .Result.details }}}}" }}
"#
    );
    let untrusted = scryer_plugins::WasmIndexerPluginProvider::empty().with_external_bytes(&wasm);
    let provider =
        scryer_plugins::DynamicPluginProvider::new(scryer_plugins::build_indexer_plugin_provider(
            &[scryer_application::ExternalPluginWasm {
                bytes: &wasm,
                first_party: true,
            }],
            &[],
        ));
    let mut config = test_config("cardigann");
    config.base_url = "http://127.0.0.1/".into();
    config.config_json = Some(
        serde_json::json!({"base_url": config.base_url, "definition_yaml": definition}).to_string(),
    );
    // The identical artifact and self-declared identity cannot authorize a
    // resolver when loaded without host-verified first-party provenance.
    assert!(untrusted.client_for_provider(&config).is_none());
    assert!(api.received_requests().await.unwrap().is_empty());
    assert!(provider.client_for_provider(&config).is_some());
    let mut replacement = scryer_application::RuntimePluginLoad {
        installation_id: Some("cardigann-fixture".into()),
        descriptor: descriptor.clone(),
        wasm_bytes: wasm.clone(),
        first_party: false,
        settings: Default::default(),
    };
    provider
        .reload_runtime_plugins(&[replacement.clone()], &[])
        .unwrap();
    assert!(provider.client_for_provider(&config).is_none());
    assert!(api.received_requests().await.unwrap().is_empty());
    replacement.first_party = true;
    provider
        .reload_runtime_plugins(&[replacement], &[])
        .unwrap();
    let client = provider.client_for_provider(&config).unwrap();
    for operation in [
        scryer_application::IndexerErrorOperation::ConnectionTest,
        scryer_application::IndexerErrorOperation::InteractiveSearch,
    ] {
        let response = tokio::time::timeout(
            Duration::from_mins(1),
            client.search(
                "fixture".into(),
                Default::default(),
                None,
                None,
                None,
                None,
                None,
                scryer_application::SearchMode::Interactive,
                operation,
                None,
                None,
                None,
                None,
                vec![],
                None,
                tokio_util::sync::CancellationToken::new(),
            ),
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(response.results.len(), 1);
    }
    let artifact = tokio::time::timeout(
        Duration::from_mins(1),
        client.resolve_download(&format!("{api_url}/download/1")),
    )
    .await
    .unwrap()
    .unwrap()
    .unwrap();
    assert_matches!(
        artifact, scryer_application::ResolvedDownloadArtifact::TorrentFile { bytes, .. } if bytes == torrent.as_bytes()
    );

    let denied = tokio::time::timeout(
        Duration::from_mins(1),
        client.resolve_download("http://unrelated.invalid/private?credential=secret"),
    )
    .await
    .unwrap()
    .unwrap_err()
    .to_string();
    assert!(
        denied.contains("indexer_host_not_allowed") && denied.contains("unrelated.invalid"),
        "{denied}"
    );
    assert!(
        !denied.contains("credential")
            && !denied.contains("secret")
            && !denied.contains("/private")
    );

    // Changing this instance's config rebuilds its permissions; another instance
    // with no alternate API endpoint cannot inherit the first one's authority.
    let mut values: serde_json::Value =
        serde_json::from_str(config.config_json.as_ref().unwrap()).unwrap();
    values["extra_field_data_json"] = serde_json::json!({"apiurl": "http://127.0.0.1"})
        .to_string()
        .into();
    let definition = values["definition_yaml"].as_str().unwrap().replace(
        "login:\n  method: post\n  path: \"{{ .Config.apiurl }}/login\"\n",
        "",
    );
    values["definition_yaml"] = definition.into();
    config.config_json = Some(values.to_string());
    // Persisted edits advance the revision used by the dynamic client cache.
    config.updated_at += chrono::Duration::seconds(1);
    for id in ["idx-1", "idx-2"] {
        config.id = id.into();
        let other = provider.client_for_provider(&config).unwrap();
        let error = tokio::time::timeout(
            Duration::from_mins(1),
            other.resolve_download(&format!("{api_url}/download/1")),
        )
        .await
        .unwrap()
        .unwrap_err()
        .to_string();
        assert!(
            error.contains("indexer_host_not_allowed") && error.contains("localhost"),
            "{error}"
        );
    }
    values["definition_yaml"] = values["definition_yaml"]
        .as_str()
        .unwrap()
        .replace(
            "{{ .Config.apiurl }}/search",
            "https://{{ .Result.host }}/search",
        )
        .into();
    config.config_json = Some(values.to_string());
    config.updated_at += chrono::Duration::seconds(1);
    let invalid = provider.client_for_provider(&config).unwrap();
    let before = api.received_requests().await.unwrap().len();
    let error = tokio::time::timeout(
        Duration::from_mins(1),
        invalid.resolve_download(&format!("{api_url}/download/1")),
    )
    .await
    .unwrap()
    .unwrap_err()
    .to_string();
    assert!(
        error.contains("network_endpoint_resolution_failed"),
        "{error}"
    );
    let requests = api.received_requests().await.unwrap();
    assert_eq!(requests.len(), before);
    assert!(
        requests
            .iter()
            .any(|request| request.url.path() == "/login")
    );
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.url.path() == "/search")
            .count(),
        2
    );
    assert_eq!(
        requests
            .iter()
            .filter(|request| request.url.path() == "/download/1")
            .count(),
        1
    );
}

#[test]
fn scoring_policies_empty_for_test_plugin() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();
    // The test-indexer fixture has no scoring policies
    assert!(provider.scoring_policies().is_empty());
}

// ── WasmIndexerPluginProvider builder tests ──────────────────────────────────

#[test]
fn builtin_provider_exposes_expected_metadata_and_supports_removal() {
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB)
        .with_builtin_asset(scryer_plugins::builtins::TORZNAB);

    let mut types = provider.available_provider_types();
    types.sort();
    assert!(
        types.contains(&"newznab".to_string()),
        "newznab should register"
    );
    assert!(
        types.contains(&"torznab".to_string()),
        "torznab should register"
    );

    assert!(
        provider.plugin_name_for_provider("torznab").is_some(),
        "torznab should have a plugin name"
    );
    assert!(
        provider.plugin_name_for_provider("newznab").is_some(),
        "newznab should have a plugin name"
    );
    assert_eq!(
        provider.default_base_url_for_provider("newznab").as_deref(),
        None,
        "newznab should not expose a default base URL"
    );
    let newznab_fields = provider.config_fields_for_provider("newznab");
    assert_eq!(
        newznab_fields
            .iter()
            .find(|field| field.key == "base_url")
            .and_then(|field| field.default_value.as_deref()),
        None,
        "newznab base_url field should not carry a builtin default URL"
    );
    assert!(
        provider.default_base_url_for_provider("torznab").is_none(),
        "torznab should not expose a default base URL"
    );

    let newznab_capabilities = provider.capabilities_for_provider("newznab");
    assert_eq!(
        newznab_capabilities.protocols,
        vec![scryer_domain::IndexerProtocolCapability::Usenet]
    );
    assert!(
        newznab_capabilities
            .feed_modes
            .contains(&scryer_domain::IndexerFeedModeCapability::Recent),
        "newznab builtin should expose recent-feed capability metadata"
    );
    assert!(
        newznab_capabilities
            .response_features
            .as_ref()
            .is_some_and(|features| features.grabs && features.comments),
        "newznab builtin should expose nested response feature metadata"
    );

    let trimmed = provider.without_provider_type("newznab");
    let trimmed_types = trimmed.available_provider_types();
    assert!(
        !trimmed_types.contains(&"newznab".to_string()),
        "without_provider_type should drop newznab"
    );
    assert!(
        trimmed_types.contains(&"torznab".to_string()),
        "without_provider_type should leave torznab intact"
    );
}

#[test]
fn external_overrides_builtin_same_provider() {
    initialize_wasm_runtime_for_tests();
    let wasm_bytes =
        scryer_plugins::builtins::decode_builtin_wasm(scryer_plugins::builtins::NEWZNAB)
            .expect("builtin WASM should decode");
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_external_bytes(&wasm_bytes)
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    // Only one entry for "newznab", not duplicated.
    let types = provider.available_provider_types();
    assert_eq!(
        types.iter().filter(|t| *t == "newznab").count(),
        1,
        "builtin should not duplicate external"
    );
}

#[test]
fn invalid_wasm_bytes_silently_skipped() {
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_external_bytes(b"this is not valid wasm");

    assert!(
        provider.available_provider_types().is_empty(),
        "invalid WASM should be skipped"
    );
}

#[test]
fn invalid_bytes_dont_affect_valid() {
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB)
        .with_external_bytes(b"garbage");

    let types = provider.available_provider_types();
    assert!(
        types.contains(&"newznab".to_string()),
        "valid builtin should survive despite garbage external"
    );
}

#[test]
fn subtitle_builtins_are_empty() {
    let provider = scryer_plugins::WasmSubtitlePluginProvider::empty();
    assert!(
        provider.builtin_provider_types().is_empty(),
        "subtitle builtins should now be catalog-only"
    );
}

#[test]
fn newznab_family_builtins_include_rss_search_path() {
    for (name, asset) in [
        ("newznab", scryer_plugins::builtins::NEWZNAB),
        ("torznab", scryer_plugins::builtins::TORZNAB),
    ] {
        let wasm_bytes = scryer_plugins::builtins::decode_builtin_wasm(asset)
            .expect("builtin WASM should decode");
        assert!(
            bytes_contain(&wasm_bytes, b"rss_search: fetching recent releases"),
            "{name} builtin WASM is missing the RSS search path"
        );
    }
}

#[tokio::test]
async fn newznab_builtin_rss_search_uses_category_only_request() {
    let (base_url, request_rx) = spawn_newznab_response_server();
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    let mut config = test_config("newznab");
    config.config_json = Some(
        serde_json::json!({
            "base_url": base_url,
            "api_key": "test-key",
        })
        .to_string(),
    );

    let client = provider.client_for_provider(&config).unwrap();
    let response = client
        .search(
            String::new(),
            std::collections::HashMap::new(),
            None,
            Some("series".to_string()),
            None,
            Some(vec!["5000".to_string()]),
            None,
            scryer_application::SearchMode::Auto,
            scryer_application::IndexerErrorOperation::AutomaticSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap();

    assert_eq!(response.results.len(), 1);
    assert_eq!(
        response.results[0].title,
        "Example.Show.S01E01.1080p.WEB-DL"
    );

    let request = recv_newznab_search_request(&request_rx);
    assert!(request.contains("GET /api?"), "request was {request}");
    assert!(request.contains("t=tvsearch"), "request was {request}");
    assert!(request.contains("cat=5000"), "request was {request}");
    assert!(
        !request.contains("&q=") && !request.contains("?q="),
        "RSS request should not include q=: {request}"
    );
}

#[tokio::test]
async fn concurrent_newznab_component_searches_count_each_saved_indexer_dispatch() {
    use scryer_application::IndexerStatsTracker;
    use std::sync::atomic::{AtomicU32, Ordering};
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[derive(Default)]
    struct Stats(AtomicU32);

    impl IndexerStatsTracker for Stats {
        fn record_query(&self, _indexer_id: &str, _indexer_name: &str, _success: bool) {}
        fn record_grab(&self, _indexer_id: &str, _indexer_name: &str) {}
        fn record_api_limits(
            &self,
            _indexer_id: &str,
            _api_current: Option<u32>,
            _api_max: Option<u32>,
            _grab_current: Option<u32>,
            _grab_max: Option<u32>,
        ) {
        }
        fn record_api_request_sent(&self, _indexer_id: &str, _indexer_name: &str) {
            self.0.fetch_add(1, Ordering::SeqCst);
        }
        fn all_stats(&self) -> Vec<scryer_application::IndexerQueryStats> {
            Vec::new()
        }
    }

    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .respond_with(
            ResponseTemplate::new(200)
                .insert_header("Content-Type", "application/json")
                .set_body_string(
                    r#"{"channel":{"item":[{"title":"Example.Show.S01E01.1080p.WEB-DL","guid":"guid-1","link":"http://example.test/info","enclosure":{"@attributes":{"url":"http://example.test/download.nzb","length":"12345","type":"application/x-nzb"}},"attr":[{"@attributes":{"name":"grabs","value":"4"}}]}]}}"#,
                )
                .set_delay(Duration::from_millis(100)),
        )
        .mount(&server)
        .await;
    let stats = Arc::new(Stats::default());
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB)
        .with_indexer_stats_tracker(stats.clone());
    let mut config = test_config("newznab");
    config.id = "saved-indexer".to_string();
    config.name = "Saved indexer".to_string();
    config.config_json =
        Some(serde_json::json!({"base_url": server.uri(), "api_key": "test-key"}).to_string());
    let client = provider
        .client_for_provider(&config)
        .expect("Newznab client");
    let first = client.search(
        "first".to_string(),
        std::collections::HashMap::new(),
        None,
        None,
        None,
        None,
        None,
        scryer_application::SearchMode::Interactive,
        scryer_application::IndexerErrorOperation::InteractiveSearch,
        None,
        None,
        None,
        None,
        vec![],
        None,
        tokio_util::sync::CancellationToken::new(),
    );
    let second = client.search(
        "second".to_string(),
        std::collections::HashMap::new(),
        None,
        None,
        None,
        None,
        None,
        scryer_application::SearchMode::Interactive,
        scryer_application::IndexerErrorOperation::InteractiveSearch,
        None,
        None,
        None,
        None,
        vec![],
        None,
        tokio_util::sync::CancellationToken::new(),
    );
    let (first, second) = tokio::join!(first, second);
    first.expect("first search should succeed");
    second.expect("second search should succeed");

    // Newznab 2.2.2 reads `t=caps` before searching, and how many of those two
    // concurrent searches send depends on which one caches it first. So assert
    // the two things that do not depend on that race: both searches reached the
    // indexer, and the saved indexer was credited with every request the
    // indexer actually received — the concurrency claim this test is named for.
    let requests = server.received_requests().await.unwrap();
    let searches = requests
        .iter()
        .filter(|request| {
            request
                .url
                .query_pairs()
                .all(|(key, value)| key != "t" || value != "caps")
        })
        .count();
    assert_eq!(searches, 2);
    assert_eq!(stats.0.load(Ordering::SeqCst) as usize, requests.len());
}

#[tokio::test]
async fn newznab_component_preserves_only_quota_codes_as_typed_errors() {
    for (code, description, quota) in [
        (500, "Request limit reached", true),
        (501, "Download limit reached", true),
        (910, "Generic temporary failure", false),
    ] {
        let body = Box::leak(
            format!(r#"<?xml version="1.0"?><error code="{code}" description="{description}"/>"#)
                .into_boxed_str(),
        );
        let (base_url, request_rx) = spawn_newznab_raw_response_server(
            "200 OK",
            &["Content-Type: application/rss+xml"],
            body,
        );
        let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
            .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);
        let mut config = test_config("newznab");
        config.config_json =
            Some(serde_json::json!({"base_url": base_url, "api_key": "test-key"}).to_string());
        let client = provider
            .client_for_provider(&config)
            .expect("Newznab client");

        let error = client
            .search(
                "quota test".to_string(),
                std::collections::HashMap::new(),
                None,
                None,
                None,
                None,
                None,
                scryer_application::SearchMode::Interactive,
                scryer_application::IndexerErrorOperation::InteractiveSearch,
                None,
                None,
                None,
                None,
                vec![],
                None,
                tokio_util::sync::CancellationToken::new(),
            )
            .await
            .expect_err("Newznab error document should fail the search");
        recv_newznab_search_request(&request_rx);

        assert_eq!(
            matches!(
                error,
                scryer_application::AppError::NewznabQuotaExceeded { code: actual, .. }
                    if actual == code
            ),
            quota,
            "Newznab code {code} should {} be a typed quota error",
            if quota { "" } else { "not" },
        );
    }
}

#[tokio::test]
async fn newznab_builtin_defers_prowlarr_429_with_retry_after() {
    let body = r#"<?xml version="1.0" encoding="UTF-8"?>
<error code="429" description="User configurable Indexer Query Limit of 100 in last 1 hour(s) reached." />"#;
    let (base_url, request_rx) = spawn_newznab_raw_response_server(
        "429 Too Many Requests",
        &["Content-Type: application/rss+xml", "Retry-After: 321"],
        body,
    );
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    let mut config = test_config("newznab");
    config.managed_parent_config_id = Some("prowlarr-parent".to_string());
    config.managed_child_key = Some("42".to_string());
    config.config_json = Some(
        serde_json::json!({
            "base_url": base_url,
            "api_key": "test-key",
        })
        .to_string(),
    );

    let client = provider.client_for_provider(&config).unwrap();
    let error = client
        .search(
            "scryer connection test".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .expect_err("Prowlarr's 429 should remain a failed child search");

    // A 429 is a typed deferral that carries the upstream Retry-After. The
    // indexer's own description is untrusted upstream text: the plugin keeps
    // it in its debug message, so it never reaches the operator-facing error.
    match &error {
        scryer_application::AppError::TemporaryUnavailable { retry_after, .. } => assert_eq!(
            *retry_after,
            Some(std::time::Duration::from_secs(321)),
            "error was {error}"
        ),
        other => panic!("expected a temporary deferral, got {other:?}"),
    }
    let error = error.to_string();
    assert!(
        error.contains("the indexer is rate limiting requests"),
        "error was {error}"
    );
    assert!(error.contains("retry after 321s"), "error was {error}");
    assert!(
        !error.contains("User configurable Indexer Query Limit"),
        "upstream error text must stay out of the operator-facing error: {error}"
    );
    assert!(
        !error.contains("stopped after"),
        "the host should report the rate-limit deferral instead of the guest's generic error: {error}"
    );
    recv_newznab_search_request(&request_rx);
}

#[tokio::test]
async fn newznab_builtin_search_extracts_password_hints() {
    let body = r#"{"channel":{"item":[{"title":"Protected.Release.1080p.WEB-DL","guid":"guid-1","link":"http://example.test/info","enclosure":{"@attributes":{"url":"http://example.test/download.nzb","length":"12345","type":"application/x-nzb"}},"attr":[{"@attributes":{"name":"password","value":" archive-password "}}]}]}}"#;
    let (base_url, request_rx) = spawn_newznab_response_server_with_body(body);
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    let mut config = test_config("newznab");
    config.config_json = Some(
        serde_json::json!({
            "base_url": base_url,
            "api_key": "test-key",
        })
        .to_string(),
    );

    let client = provider.client_for_provider(&config).unwrap();
    let response = client
        .search(
            "protected release".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap();

    assert_eq!(response.results.len(), 1);
    assert_eq!(
        response.results[0].password_hint.as_deref(),
        Some("archive-password")
    );
    assert_eq!(
        response.results[0]
            .extra
            .get("password")
            .and_then(|value| value.as_str()),
        Some("archive-password")
    );

    recv_newznab_search_request(&request_rx);
}

#[tokio::test]
async fn newznab_builtin_search_treats_password_flags_as_protected_only() {
    let body = r#"{"channel":{"item":[{"title":"Flagged.Release.1080p.WEB-DL","guid":"guid-flag","link":"http://example.test/info","enclosure":{"@attributes":{"url":"http://example.test/download.nzb","length":"12345","type":"application/x-nzb"}},"attr":[{"@attributes":{"name":"password","value":"1"}}]}]}}"#;
    let (base_url, request_rx) = spawn_newznab_response_server_with_body(body);
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    let mut config = test_config("newznab");
    config.config_json = Some(
        serde_json::json!({
            "base_url": base_url,
            "api_key": "test-key",
        })
        .to_string(),
    );

    let client = provider.client_for_provider(&config).unwrap();
    let response = client
        .search(
            "flagged release".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap();

    assert_eq!(response.results.len(), 1);
    assert_eq!(response.results[0].password_hint, None);
    assert!(!response.results[0].extra.contains_key("password"));
    assert_eq!(
        response.results[0]
            .extra
            .get("password_protected")
            .and_then(|value| value.as_bool()),
        Some(true)
    );

    recv_newznab_search_request(&request_rx);
}

#[tokio::test]
async fn newznab_builtin_full_search_trims_whitespace_padded_config_values() {
    let request = run_newznab_builtin_full_search(Some(" ?foo=bar baz&zap=1 ")).await;

    assert!(request.starts_with("GET /api?"), "request was {request}");
    assert_eq!(
        request_query_value(&request, "apikey").as_deref(),
        Some("test-key")
    );
    assert_eq!(
        request_query_value(&request, "q").as_deref(),
        Some("scryer connection test")
    );
    assert_eq!(
        request_query_value(&request, "foo").as_deref(),
        Some("bar baz")
    );
    assert_eq!(request_query_value(&request, "zap").as_deref(), Some("1"));
}

#[tokio::test]
async fn newznab_builtin_full_search_succeeds_without_additional_params() {
    let request = run_newznab_builtin_full_search(None).await;

    assert!(request.starts_with("GET /api?"), "request was {request}");
    assert_eq!(
        request_query_value(&request, "apikey").as_deref(),
        Some("test-key")
    );
    assert_eq!(
        request_query_value(&request, "q").as_deref(),
        Some("scryer connection test")
    );
    assert_eq!(request_query_value(&request, "foo").as_deref(), None);
    assert_eq!(request_query_value(&request, "zap").as_deref(), None);
}

#[tokio::test]
async fn newznab_builtin_full_search_accepts_percent_encoded_additional_params() {
    let request = run_newznab_builtin_full_search(Some(" ?foo=bar%20baz&zap=1 ")).await;

    assert!(request.starts_with("GET /api?"), "request was {request}");
    assert_eq!(
        request_query_value(&request, "apikey").as_deref(),
        Some("test-key")
    );
    assert_eq!(
        request_query_value(&request, "q").as_deref(),
        Some("scryer connection test")
    );
    assert_eq!(
        request_query_value(&request, "foo").as_deref(),
        Some("bar baz"),
        "request was {request}"
    );
    assert_eq!(
        request_query_value(&request, "zap").as_deref(),
        Some("1"),
        "request was {request}"
    );
}

#[tokio::test]
async fn newznab_builtin_full_search_accepts_ampersand_prefixed_additional_params() {
    let request = run_newznab_builtin_full_search(Some(" &foo=bar%20baz&zap=1 ")).await;

    assert!(request.starts_with("GET /api?"), "request was {request}");
    assert_eq!(
        request_query_value(&request, "apikey").as_deref(),
        Some("test-key")
    );
    assert_eq!(
        request_query_value(&request, "q").as_deref(),
        Some("scryer connection test")
    );
    assert_eq!(
        request_query_value(&request, "foo").as_deref(),
        Some("bar baz"),
        "request was {request}"
    );
    assert_eq!(
        request_query_value(&request, "zap").as_deref(),
        Some("1"),
        "request was {request}"
    );
}

#[tokio::test]
async fn newznab_builtin_full_search_accepts_unprefixed_additional_params() {
    let request = run_newznab_builtin_full_search(Some(" foo=bar%20baz&zap=1 ")).await;

    assert!(request.starts_with("GET /api?"), "request was {request}");
    assert_eq!(
        request_query_value(&request, "apikey").as_deref(),
        Some("test-key")
    );
    assert_eq!(
        request_query_value(&request, "q").as_deref(),
        Some("scryer connection test")
    );
    assert_eq!(
        request_query_value(&request, "foo").as_deref(),
        Some("bar baz"),
        "request was {request}"
    );
    assert_eq!(
        request_query_value(&request, "zap").as_deref(),
        Some("1"),
        "request was {request}"
    );
}

#[tokio::test]
async fn newznab_builtin_full_search_canonicalizes_query_bearing_connection_urls() {
    let (base_url, request_rx) = spawn_newznab_response_server();
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    let mut config = test_config("newznab");
    config.config_json = Some(
        serde_json::json!({
            "base_url": format!(
                "{}/api?t=search&q=legacy+query&attrs=poster&apikey=test-key",
                base_url
            ),
            "api_key": "test-key",
            "api_path": "/api",
        })
        .to_string(),
    );

    let client = provider.client_for_provider(&config).unwrap();
    let response = client
        .search(
            "scryer connection test".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap();

    assert_eq!(response.results.len(), 1);

    let request = recv_newznab_search_request(&request_rx);
    assert!(request.starts_with("GET /api?"), "request was {request}");
    assert_eq!(
        request_query_value(&request, "q").as_deref(),
        Some("scryer connection test"),
        "request was {request}"
    );
    assert_eq!(
        request_query_value(&request, "attrs").as_deref(),
        Some("poster"),
        "request was {request}"
    );
    assert!(
        !request.contains("legacy+query") && !request.contains("legacy%20query"),
        "request was {request}"
    );
}

async fn run_newznab_builtin_full_search(additional_params: Option<&str>) -> String {
    let (base_url, request_rx) = spawn_newznab_response_server();
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    let mut config = test_config("newznab");
    let mut config_json = serde_json::Map::from_iter([
        (
            "base_url".to_string(),
            serde_json::Value::String(format!("  {base_url}/  ")),
        ),
        (
            "api_key".to_string(),
            serde_json::Value::String(" test-key \n".to_string()),
        ),
        (
            "api_path".to_string(),
            serde_json::Value::String(" /api ".to_string()),
        ),
    ]);
    if let Some(additional_params) = additional_params {
        config_json.insert(
            "additional_params".to_string(),
            serde_json::Value::String(additional_params.to_string()),
        );
    }
    config.config_json = Some(serde_json::Value::Object(config_json).to_string());

    let client = provider.client_for_provider(&config).unwrap();
    let response = client
        .search(
            "scryer connection test".to_string(),
            std::collections::HashMap::new(),
            None,
            None,
            None,
            None,
            None,
            scryer_application::SearchMode::Interactive,
            scryer_application::IndexerErrorOperation::InteractiveSearch,
            None,
            None,
            None,
            None,
            vec![],
            None,
            tokio_util::sync::CancellationToken::new(),
        )
        .await
        .unwrap();

    assert_eq!(response.results.len(), 1);

    recv_newznab_search_request(&request_rx)
}

fn bytes_contain(haystack: &[u8], needle: &[u8]) -> bool {
    haystack
        .windows(needle.len())
        .any(|window| window == needle)
}

fn request_query_value(request: &str, key: &str) -> Option<String> {
    let request_line = request.lines().next()?;
    let path = request_line.split_whitespace().nth(1)?;
    let url = url::Url::parse(&format!("http://example.test{path}")).ok()?;
    url.query_pairs()
        .find_map(|(candidate, value)| (candidate == key).then(|| value.into_owned()))
}

/// What the mock answers a `t=caps` probe with. It carries no `<searching>`
/// block, which is the documented signal for "keep the permissive request
/// shape" — so the search request these tests assert on is the one the plugin
/// would send to a server that advertises nothing.
const NEWZNAB_PERMISSIVE_CAPS_BODY: &str =
    r#"<?xml version="1.0" encoding="UTF-8"?><caps><server title="Mock"/><categories/></caps>"#;

fn newznab_request_is_capabilities(request: &str) -> bool {
    request_query_value(request, "t").as_deref() == Some("caps")
}

/// The first request that is not the capabilities probe.
///
/// Newznab 2.2.2 reads `t=caps` before searching, so the search request these
/// tests care about is no longer the first one to arrive.
fn recv_newznab_search_request(requests: &mpsc::Receiver<String>) -> String {
    // A hang guard only: the first request waits on a wasm compile.
    let deadline = Instant::now() + Duration::from_secs(30);
    loop {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let request = requests
            .recv_timeout(remaining)
            .expect("mock Newznab server should receive a search request");
        if !newznab_request_is_capabilities(&request) {
            return request;
        }
    }
}

fn spawn_newznab_response_server() -> (String, mpsc::Receiver<String>) {
    let body = r#"{"channel":{"item":[{"title":"Example.Show.S01E01.1080p.WEB-DL","guid":"guid-1","link":"http://example.test/info","enclosure":{"@attributes":{"url":"http://example.test/download.nzb","length":"12345","type":"application/x-nzb"}},"attr":[{"@attributes":{"name":"grabs","value":"4"}}]}]}}"#;
    spawn_newznab_response_server_with_body(body)
}

fn spawn_newznab_response_server_with_body(body: &'static str) -> (String, mpsc::Receiver<String>) {
    spawn_newznab_raw_response_server("200 OK", &["Content-Type: application/json"], body)
}

fn spawn_newznab_raw_response_server(
    status: &'static str,
    headers: &'static [&'static str],
    body: &'static str,
) -> (String, mpsc::Receiver<String>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let (request_tx, request_rx) = mpsc::channel();

    // The server answers until the test process exits, however long the
    // plugin takes to compile before its first request.
    std::thread::spawn(move || {
        while let Ok((mut stream, _)) = listener.accept() {
            stream
                .set_read_timeout(Some(Duration::from_secs(30)))
                .unwrap();
            let mut buffer = [0_u8; 8192];
            let bytes_read = stream.read(&mut buffer).unwrap_or(0);
            let request = String::from_utf8_lossy(&buffer[..bytes_read]).to_string();
            let is_capabilities = newznab_request_is_capabilities(&request);
            let _ = request_tx.send(request);

            let response = if is_capabilities {
                format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/xml\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{NEWZNAB_PERMISSIVE_CAPS_BODY}",
                    NEWZNAB_PERMISSIVE_CAPS_BODY.len()
                )
            } else {
                let headers = headers.join("\r\n");
                format!(
                    "HTTP/1.1 {status}\r\n{headers}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                )
            };
            let _ = stream.write_all(response.as_bytes());
        }
    });

    (format!("http://{address}"), request_rx)
}

// ── DynamicPluginProvider tests ──────────────────────────────────────────────

#[test]
fn dynamic_delegates_available_types() {
    let inner = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);
    let dynamic = scryer_plugins::DynamicPluginProvider::new(inner);

    let types = dynamic.available_provider_types();
    assert!(types.contains(&"newznab".to_string()));
}

#[test]
fn dynamic_provider_reload_behaviour() {
    let inner = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB)
        .with_builtin_asset(scryer_plugins::builtins::TORZNAB);
    let dynamic = scryer_plugins::DynamicPluginProvider::new(inner);

    assert_eq!(
        dynamic.available_provider_types().len(),
        2,
        "dynamic should initially expose both builtins"
    );

    // reload_plugins disables a single provider while keeping the rest.
    dynamic
        .reload_plugins(&[], &["newznab".to_string()])
        .unwrap();
    let after_disable = dynamic.available_provider_types();
    assert!(
        !after_disable.contains(&"newznab".to_string()),
        "newznab should be disabled after reload_plugins"
    );
    assert!(
        after_disable.contains(&"torznab".to_string()),
        "torznab should remain after reload_plugins"
    );

    // reload swaps the inner provider entirely; an empty provider clears all.
    dynamic.reload(scryer_plugins::WasmIndexerPluginProvider::empty());
    assert!(
        dynamic.available_provider_types().is_empty(),
        "after reload with empty provider, no types should remain"
    );
}

#[test]
fn dynamic_client_cache_hit() {
    let inner = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);
    let dynamic = scryer_plugins::DynamicPluginProvider::new(inner);

    let config = test_config("newznab");
    let c1 = dynamic.client_for_provider(&config).unwrap();
    let c2 = dynamic.client_for_provider(&config).unwrap();
    assert!(
        Arc::ptr_eq(&c1, &c2),
        "same config should return cached client"
    );
}

#[test]
fn dynamic_client_cache_miss_on_updated_at() {
    let inner = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);
    let dynamic = scryer_plugins::DynamicPluginProvider::new(inner);

    let mut config1 = test_config("newznab");
    let c1 = dynamic.client_for_provider(&config1).unwrap();

    // Change updated_at to simulate a config update
    config1.updated_at = Utc::now() + chrono::Duration::seconds(10);
    let c2 = dynamic.client_for_provider(&config1).unwrap();
    let c3 = dynamic.client_for_provider(&config1).unwrap();

    assert!(
        !Arc::ptr_eq(&c1, &c2),
        "different updated_at should produce a new client"
    );
    assert!(
        Arc::ptr_eq(&c2, &c3),
        "rebuilt revision should become the cached client"
    );
}

// ── Builder validation tests ─────────────────────────────────────────────────

#[test]
fn builtin_with_valid_descriptor_loads() {
    let provider = scryer_plugins::WasmIndexerPluginProvider::empty()
        .with_builtin_asset(scryer_plugins::builtins::NEWZNAB);

    assert!(
        provider
            .available_provider_types()
            .contains(&"newznab".to_string()),
        "NEWZNAB builtin should register as 'newznab'"
    );
}

#[test]
fn plugin_capabilities_accessible() {
    let fixtures_dir = fixtures_dir();
    let provider = scryer_plugins::load_indexer_plugins(&fixtures_dir).unwrap();

    let caps = provider.capabilities_for_provider("test");
    assert!(caps.rss, "rss capability should default to true");
    // The test plugin should have some capabilities declared
    // (the default is all-true, so at minimum search should be true)
    assert!(caps.search, "search capability should be true");
}
