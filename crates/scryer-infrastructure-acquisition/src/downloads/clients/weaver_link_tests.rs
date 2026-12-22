//! A linked Weaver client: the token its requests carry, and what it does
//! when Weaver refuses one.

use std::collections::HashSet;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use scryer_application::weaver_link::{
    Secret, WeaverLink, WeaverLinkReason, WeaverLinkRepository, WeaverLinkScope, WeaverLinkState,
    WeaverLinks, weaver_issuer,
};
use scryer_application::{AppError, AppResult, DownloadClient, PluginFailureReason};
use serde_json::json;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, Request, Respond, ResponseTemplate};

use super::weaver::WeaverDownloadClient;

pub(super) const CLIENT: &str = "weaver-client";
const API_KEY: &str = "wvr_test";

struct OneLink(Mutex<Option<WeaverLink>>);

#[async_trait]
impl WeaverLinkRepository for OneLink {
    async fn get(&self, _: &str) -> AppResult<Option<WeaverLink>> {
        Ok(self.0.lock().unwrap().clone())
    }

    async fn save(&self, link: &WeaverLink) -> AppResult<()> {
        *self.0.lock().unwrap() = Some(link.clone());
        Ok(())
    }

    async fn rotate(&self, _: &str, _: &str, refresh_token: &Secret) -> AppResult<bool> {
        let mut link = self.0.lock().unwrap();
        let Some(link) = link.as_mut() else {
            return Ok(false);
        };
        link.refresh_token = refresh_token.clone();
        Ok(true)
    }

    async fn set_state(&self, _: &str, _: &str, state: WeaverLinkState) -> AppResult<()> {
        if let Some(link) = self.0.lock().unwrap().as_mut() {
            link.state = state;
        }
        Ok(())
    }

    async fn delete(&self, _: &str) -> AppResult<()> {
        *self.0.lock().unwrap() = None;
        Ok(())
    }
}

/// What Weaver takes and has seen. Refresh `n` gives `access-n`.
#[derive(Default)]
struct Weaver {
    issued: usize,
    ended: bool,
    refused: HashSet<String>,
    refuse_all: bool,
    seen: Vec<String>,
}

struct Tokens(Arc<Mutex<Weaver>>);

impl Respond for Tokens {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let mut weaver = self.0.lock().unwrap();
        let body = String::from_utf8_lossy(&request.body).into_owned();
        let expected = format!("refresh_token=refresh-{}", weaver.issued);
        if weaver.ended || !body.split('&').any(|field| field == expected) {
            return ResponseTemplate::new(400).set_body_json(json!({"error": "invalid_grant"}));
        }
        weaver.issued += 1;
        ResponseTemplate::new(200).set_body_json(json!({
            "access_token": format!("access-{}", weaver.issued),
            "token_type": "Bearer",
            "expires_in": 900,
            "refresh_token": format!("refresh-{}", weaver.issued),
            "scope": "control",
        }))
    }
}

struct Graphql(Arc<Mutex<Weaver>>);

impl Respond for Graphql {
    fn respond(&self, request: &Request) -> ResponseTemplate {
        let mut weaver = self.0.lock().unwrap();
        let bearer = request
            .headers
            .get("authorization")
            .and_then(|value| value.to_str().ok())
            .and_then(|value| value.strip_prefix("Bearer "))
            .unwrap_or_default()
            .to_string();
        weaver.seen.push(bearer.clone());
        if weaver.refuse_all || weaver.refused.contains(&bearer) {
            return ResponseTemplate::new(401).set_body_json(json!({
                "code": "INVALID_API_KEY",
                "error": "invalid API key",
            }));
        }
        let body = String::from_utf8_lossy(&request.body);
        ResponseTemplate::new(200).set_body_json(if body.contains("categories") {
            json!({"errors": [{
                "message": "admin scope required",
                "extensions": {"code": "FORBIDDEN"},
            }]})
        } else if body.contains("submitNzb") {
            json!({"data": {"submitNzb": {
                "accepted": true, "status": "ACCEPTED", "jobId": 77, "item": {"id": 77},
            }}})
        } else {
            json!({"data": {"version": "0.18.2"}})
        })
    }
}

/// A Weaver that is linked, a clock the test moves, and the link's store.
pub(super) struct LinkedWeaver {
    pub(super) server: MockServer,
    pub(super) links: WeaverLinks,
    weaver: Arc<Mutex<Weaver>>,
    now: Arc<Mutex<DateTime<Utc>>>,
}

impl LinkedWeaver {
    pub(super) async fn start() -> Self {
        let server = MockServer::start().await;
        let weaver = Arc::new(Mutex::new(Weaver::default()));
        let issuer = weaver_issuer(&server.uri()).unwrap();
        let at = |path: &str| format!("{issuer}{path}");
        Mock::given(method("GET"))
            .and(path("/.well-known/oauth-authorization-server"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "issuer": issuer,
                "authorization_endpoint": at("/oauth/authorize"),
                "token_endpoint": at("/oauth/token"),
                "registration_endpoint": at("/oauth/register"),
                "revocation_endpoint": at("/oauth/revoke"),
                "response_types_supported": ["code"],
                "code_challenge_methods_supported": ["S256"],
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/oauth/token"))
            .respond_with(Tokens(weaver.clone()))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/graphql"))
            .respond_with(Graphql(weaver.clone()))
            .mount(&server)
            .await;
        let now = Arc::new(Mutex::new(
            Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap(),
        ));
        let clock = now.clone();
        let links = WeaverLinks::new(
            Arc::new(OneLink(Mutex::new(Some(WeaverLink {
                download_client_id: CLIENT.into(),
                issuer: issuer.clone(),
                oauth_client_id: "app".into(),
                scope: WeaverLinkScope::Control,
                refresh_token: Secret::new("refresh-0"),
                linked_at: *now.lock().unwrap(),
                state: WeaverLinkState::Linked,
            })))),
            Arc::new(move || *clock.lock().unwrap()),
        );
        Self {
            server,
            links,
            weaver,
            now,
        }
    }

    pub(super) fn pass(&self, seconds: i64) {
        *self.now.lock().unwrap() += TimeDelta::seconds(seconds);
    }

    pub(super) fn refuse(&self, access_token: &str) {
        let mut weaver = self.weaver.lock().unwrap();
        weaver.refused.insert(access_token.to_string());
    }

    /// A client that also has an API key saved.
    fn client(&self) -> WeaverDownloadClient {
        WeaverDownloadClient::new(self.server.uri(), Some(API_KEY.into()))
            .linked_through(&self.links, CLIENT, None)
            .unwrap()
    }

    fn seen(&self) -> Vec<String> {
        self.weaver.lock().unwrap().seen.clone()
    }
}

fn auth_failure(error: &AppError) -> bool {
    error
        .plugin_failure()
        .is_some_and(|failure| failure.reason == PluginFailureReason::AuthFailed)
}

#[tokio::test]
async fn a_linked_client_sends_its_access_token() {
    let weaver = LinkedWeaver::start().await;
    let client = weaver.client();
    client.refresh_takes_torrents().await.unwrap();
    client.refresh_takes_torrents().await.unwrap();
    assert_eq!(weaver.seen(), ["access-1", "access-1"]);

    // Fifteen minutes less the margin: the next request refreshes first.
    weaver.pass(840);
    client.refresh_takes_torrents().await.unwrap();
    assert_eq!(weaver.seen()[2], "access-2");
}

#[tokio::test]
async fn a_refused_token_is_refreshed_and_the_request_repeated_once() {
    let weaver = LinkedWeaver::start().await;
    let client = weaver.client();
    client.refresh_takes_torrents().await.unwrap();
    weaver.refuse("access-1");
    client.refresh_takes_torrents().await.unwrap();
    assert_eq!(weaver.seen(), ["access-1", "access-1", "access-2"]);

    weaver.weaver.lock().unwrap().refuse_all = true;
    let error = client.refresh_takes_torrents().await.unwrap_err();
    assert!(auth_failure(&error), "{error:?}");
    assert_eq!(weaver.seen()[3..], ["access-2", "access-3"]);
}

#[tokio::test]
async fn an_ended_link_never_falls_back_to_the_saved_api_key() {
    let weaver = LinkedWeaver::start().await;
    weaver.weaver.lock().unwrap().ended = true;
    let client = weaver.client();
    for _ in 0..2 {
        let error = client.refresh_takes_torrents().await.unwrap_err();
        assert!(auth_failure(&error), "{error:?}");
    }
    assert!(weaver.seen().is_empty());
}

#[tokio::test]
async fn a_client_without_a_link_sends_its_api_key() {
    let weaver = LinkedWeaver::start().await;
    let unlinked = WeaverLinks::new(Arc::new(OneLink(Mutex::new(None))), Arc::new(Utc::now));
    let client = WeaverDownloadClient::new(weaver.server.uri(), Some(API_KEY.into()))
        .linked_through(&unlinked, CLIENT, None)
        .unwrap();
    client.refresh_takes_torrents().await.unwrap();
    assert_eq!(weaver.seen(), [API_KEY]);
}

#[tokio::test]
async fn a_weaver_that_lists_categories_only_for_an_administrator_says_so_typed() {
    let weaver = LinkedWeaver::start().await;
    let error = weaver
        .client()
        .discover_categories(CLIENT)
        .await
        .unwrap_err();
    assert_eq!(
        error.reason(),
        Some(WeaverLinkReason::AccessInsufficient.code()),
        "{error:?}"
    );

    // An API key without the scope is reported as before.
    let client = WeaverDownloadClient::new(weaver.server.uri(), Some(API_KEY.into()));
    let error = client.discover_categories(CLIENT).await.unwrap_err();
    assert!(matches!(error, AppError::Repository(_)), "{error:?}");
}
