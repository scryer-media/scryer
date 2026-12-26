use std::net::Ipv4Addr;

use axum::http::Request;
use serde_json::{Value, json};
use tower::ServiceExt as _;

use super::*;
use crate::middleware::integration_test_common as common;
use crate::middleware::{
    AuthState, AuthlessWebClientProofState, WebSocketOriginPolicy, rate_limit_http_api,
};
use crate::rate_limit::ScryerRateLimiter;
use scryer_interface_transcode_link::LinkAddress;
use scryer_interface_transcode_link::link::enrol::Enrolment;

/// The first of the fixed vectors the application's own tests hold; the
/// commitment does not depend on Scryer's side.
const WORKER_KEY: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
const WORKER_NONCE: &str = "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f";
const COMMITMENT: &str = "917447d7c1467df720f77c582ca64046aa8eecec8f45c1dfd27c43958a932f6a";

struct Rig {
    context: common::TestContext,
    router: Router,
}

/// The routes as Scryer mounts them, behind the shared rate limiter, with
/// the worker link listening. Transcoding is off, as installed.
async fn rig() -> Rig {
    rig_telling(LinkAddress::Fixed("scryer.example:7000".to_string())).await
}

/// [`rig`], with workers told to connect to `address`.
async fn rig_telling(address: LinkAddress) -> Rig {
    let context = common::TestContext::new().await;
    crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
        .await
        .expect("the settings are defined");
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
    let serving = context
        .transcode_link
        .start_on(
            context.app.clone(),
            listener,
            address,
            scryer_interface_transcode_link::link::accept::ServeLimits::default(),
        )
        .await
        .expect("the link listens");
    tokio::spawn(serving);
    let state = AuthState {
        app: context.app.clone(),
        schema: context.schema.clone(),
        auth_runtime: context.auth_runtime.clone(),
        rate_limiter: ScryerRateLimiter::for_authentication_test(1_000, 1_000, 1_000, 1_000),
        ws_origin_policy: WebSocketOriginPolicy::default(),
        list_account_origin_policy: Default::default(),
        authless_web_client_proof: AuthlessWebClientProofState::new(),
    };
    let router = router(context.app.clone(), CancellationToken::new()).layer(
        axum::middleware::from_fn_with_state(state, rate_limit_http_api),
    );
    Rig { context, router }
}

impl Rig {
    async fn turn_transcoding_on(&self) -> scryer_domain::User {
        let admin = self
            .context
            .app
            .find_or_create_default_user()
            .await
            .expect("administrator");
        self.context
            .app
            .update_general_settings(
                &admin,
                scryer_application::UpdateGeneralSettings {
                    api_explorer_enabled: None,
                    experimental_features_enabled: None,
                    disabled_facets: None,
                    hidden_subsystems: Some(Vec::new()),
                    personalized_discovery_enabled: None,
                    discovery_country: None,
                    srrdb_filename_recovery_enabled: None,
                    thediscdb_lookup_enabled: None,
                    adult_content_allowed: None,
                    local_network_announce_enabled: None,
                    keep_history_forever: None,
                    history_retention_days: None,
                    image_cache_max_size_mb: None,
                    plugin_http_ca_bundle_pem: None,
                },
            )
            .await
            .expect("transcoding is turned on");
        admin
    }

    async fn post(&self, from: Ipv4Addr, path: &str, body: String) -> (StatusCode, Value) {
        self.post_to(None, from, path, body).await
    }

    /// Post to Scryer reached at `host`.
    async fn post_to(
        &self,
        host: Option<&str>,
        from: Ipv4Addr,
        path: &str,
        body: String,
    ) -> (StatusCode, Value) {
        let mut request = Request::builder().method("POST").uri(path);
        if let Some(host) = host {
            request = request.header(header::HOST, host);
        }
        let mut request = request
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(body))
            .expect("request");
        request
            .extensions_mut()
            .insert(ConnectInfo(SocketAddr::from((from, 3000))));
        let response = self
            .router
            .clone()
            .oneshot(request)
            .await
            .expect("response");
        let status = response.status();
        assert_eq!(response.headers()[header::CACHE_CONTROL], "no-store");
        assert_eq!(response.headers()[header::CONTENT_TYPE], "application/json");
        let bytes = axum::body::to_bytes(response.into_body(), MAX_BODY_BYTES)
            .await
            .expect("a bounded body");
        (status, serde_json::from_slice(&bytes).expect("json"))
    }
}

const HERE: Ipv4Addr = Ipv4Addr::new(192, 0, 2, 4);

fn start_body() -> Value {
    json!({
        "protocol": 1, "name": "", "platform": "windows", "version": "1.2.3",
        "worker_key": WORKER_KEY, "commitment": COMMITMENT,
    })
}

fn code(answer: &(StatusCode, Value)) -> (u16, &str) {
    (
        answer.0.as_u16(),
        answer.1["code"].as_str().unwrap_or_default(),
    )
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_call_is_refused_while_transcoding_is_off() {
    let rig = rig().await;
    for (path, body) in [
        ("/api/transcode/pairing", start_body()),
        (
            "/api/transcode/pairing/unknown/reveal",
            json!({"poll": "p", "worker_nonce": WORKER_NONCE}),
        ),
        ("/api/transcode/pairing/unknown/wait", json!({"poll": "p"})),
    ] {
        let answer = rig.post(HERE, path, body.to_string()).await;
        assert_eq!(code(&answer), (403, "TRANSCODE_PAIRING_DISABLED"), "{path}");
        assert!(answer.1["message"].is_string());
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worker_pairs_and_collects_its_enrolment_once() {
    let rig = rig().await;
    let admin = rig.turn_transcoding_on().await;
    let (status, started) = rig
        .post(HERE, "/api/transcode/pairing", start_body().to_string())
        .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_eq!(started["expires_in_s"], 300);
    assert_eq!(
        started["core_key"].as_str(),
        rig.context.transcode_link.fingerprint().as_deref()
    );
    assert_eq!(started["core_nonce"].as_str().map(str::len), Some(64));
    let id = started["pairing"].as_str().expect("id");
    let poll = started["poll"].as_str().expect("secret");
    let reveal = format!("/api/transcode/pairing/{id}/reveal");
    let wait = format!("/api/transcode/pairing/{id}/wait");

    let wrong = rig
        .post(HERE, &wait, json!({"poll": "wrong"}).to_string())
        .await;
    assert_eq!(code(&wrong), (404, "TRANSCODE_PAIRING_NOT_FOUND"));

    let revealed = rig
        .post(
            HERE,
            &reveal,
            json!({"poll": poll, "worker_nonce": WORKER_NONCE}).to_string(),
        )
        .await;
    assert_eq!(revealed, (StatusCode::OK, json!({})));
    let listed = rig
        .context
        .app
        .list_transcode_worker_pairings(&admin)
        .await
        .expect("listed");
    assert_eq!(listed[0].address, Some(HERE.into()));
    assert_eq!(listed[0].name, None);

    rig.context
        .app
        .approve_transcode_worker_pairing(&admin, id, Some("Desk"))
        .await
        .expect("approved");
    let body = json!({"poll": poll}).to_string();
    let (status, approved) = rig.post(HERE, &wait, body.clone()).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(approved["state"], "APPROVED");
    // The app compares the two: the string names the key it was told of.
    let enrolment = Enrolment::parse(approved["enrolment"].as_str().expect("string"))
        .expect("an enrolment string");
    assert_eq!(
        Some(enrolment.fingerprint.as_str()),
        started["core_key"].as_str()
    );
    let again = rig.post(HERE, &wait, body).await;
    assert_eq!(code(&again), (404, "TRANSCODE_PAIRING_NOT_FOUND"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn bodies_the_exchange_does_not_know_are_refused() {
    let rig = rig().await;
    rig.turn_transcoding_on().await;
    let with = |key: &str, value: Value| {
        let mut body = start_body();
        body[key] = value;
        body.to_string()
    };
    let malformed = "TRANSCODE_PAIRING_MALFORMED";
    let start = "/api/transcode/pairing";
    // Each from its own address, so that the limit on starting stays out.
    for (host, (body, expected)) in [
        (
            json!({"protocol": 2}).to_string(),
            "TRANSCODE_PAIRING_UNSUPPORTED_PROTOCOL",
        ),
        ("not json".to_string(), malformed),
        (String::new(), malformed),
        (json!({"protocol": 1}).to_string(), malformed),
        (with("platform", json!("amiga")), malformed),
        (with("worker_key", json!("00")), malformed),
        (with("name", json!("x".repeat(65))), malformed),
        (with("name", json!("x".repeat(5_000))), malformed),
    ]
    .into_iter()
    .enumerate()
    {
        let from = Ipv4Addr::new(192, 0, 2, 10 + u8::try_from(host).expect("few"));
        let answer = rig.post(from, start, body).await;
        assert_eq!(code(&answer), (400, expected), "case {host}");
    }

    let (_, started) = rig.post(HERE, start, start_body().to_string()).await;
    let reveal = format!(
        "/api/transcode/pairing/{}/reveal",
        started["pairing"].as_str().expect("id")
    );
    let other_nonce = json!({"poll": started["poll"], "worker_nonce": WORKER_KEY}).to_string();
    let answer = rig.post(HERE, &reveal, other_nonce).await;
    assert_eq!(
        code(&answer),
        (400, "TRANSCODE_PAIRING_COMMITMENT_MISMATCH")
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_address_cannot_take_every_place() {
    let rig = rig().await;
    rig.turn_transcoding_on().await;
    let path = "/api/transcode/pairing";
    let worker = |number: u8| {
        let mut body = start_body();
        body["worker_key"] = json!(format!("{number:064x}"));
        body.to_string()
    };
    for number in 0..6 {
        let (status, _) = rig.post(HERE, path, worker(number)).await;
        assert_eq!(status, StatusCode::CREATED);
    }
    let refused = rig.post(HERE, path, start_body().to_string()).await;
    assert_eq!(code(&refused), (429, "TRANSCODE_PAIRING_RATE_LIMITED"));
    assert!(refused.1["retry_after_s"].as_u64().is_some_and(|s| s > 0));

    // Another address still finds the last two, and then none.
    let other = Ipv4Addr::new(192, 0, 2, 5);
    for (number, expected) in [(6, 201), (7, 201), (8, 429)] {
        let answer = rig.post(other, path, worker(number)).await;
        assert_eq!(answer.0.as_u16(), expected);
        if expected == 429 {
            assert_eq!(code(&answer).1, "TRANSCODE_PAIRING_BUSY");
            assert!(answer.1.get("retry_after_s").is_none());
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_worker_is_told_to_connect_to_the_host_it_reached_scryer_at() {
    let rig = rig_telling(LinkAddress::RequestHost).await;
    let admin = rig.turn_transcoding_on().await;
    let scryer_application::transcoding::workers::listener::LinkListener::Listening { port } =
        *scryer_application::transcoding::workers::TranscodeWorkerConnections::listener(
            rig.context.transcode_link.as_ref(),
        )
        .borrow()
    else {
        panic!("the link listens");
    };
    let start = "/api/transcode/pairing";
    for (host, told) in [
        ("Scryer.example:8080", format!("scryer.example:{port}")),
        ("[2001:db8::4]:8080", format!("[2001:db8::4]:{port}")),
    ] {
        let (status, started) = rig
            .post_to(Some(host), HERE, start, start_body().to_string())
            .await;
        assert_eq!(status, StatusCode::CREATED, "{host}");
        let id = started["pairing"].as_str().expect("id");
        let poll = &started["poll"];
        let path = |call: &str| format!("/api/transcode/pairing/{id}/{call}");
        rig.post(
            HERE,
            &path("reveal"),
            json!({"poll": poll, "worker_nonce": WORKER_NONCE}).to_string(),
        )
        .await;
        let worker = rig
            .context
            .app
            .approve_transcode_worker_pairing(&admin, id, Some("Desk"))
            .await
            .expect("approved");
        // The administrator's own address plays no part, nor does the host
        // of the call that collects.
        let (_, approved) = rig
            .post_to(
                Some("other.example"),
                HERE,
                &path("wait"),
                json!({"poll": poll}).to_string(),
            )
            .await;
        let enrolment = Enrolment::parse(approved["enrolment"].as_str().expect("string"))
            .expect("an enrolment string");
        assert_eq!(enrolment.address, told);
        rig.context
            .app
            .remove_transcode_worker(&admin, &worker.worker.id)
            .await
            .expect("removed");
    }

    for host in [None, Some("user@scryer.example"), Some("a/b")] {
        let refused = rig
            .post_to(host, HERE, start, start_body().to_string())
            .await;
        assert_eq!(
            code(&refused),
            (403, "TRANSCODE_PAIRING_HOST_REFUSED"),
            "{host:?}"
        );
    }
}
