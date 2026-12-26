//! Links against a model of Weaver's authorization server, with the clock in
//! the tests' hands.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use scryer_domain::{DownloadClientConfig, User};
use scryer_media_auth::http::{
    HttpRequest, HttpResponse, HttpTransport, RequestBody, TransportError,
};
use serde_json::json;
use tokio::sync::Semaphore;
use url::Url;

use super::*;
use crate::{AppError, AppResult, AppUseCase, HealthCheckReason};

const CLIENT: &str = "weaver-1";
const ORIGIN: &str = "https://scryer.example";

#[derive(Clone)]
struct TestClock(Arc<Mutex<DateTime<Utc>>>);

impl TestClock {
    fn new() -> Self {
        Self(Arc::new(Mutex::new(
            Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap(),
        )))
    }

    fn advance(&self, seconds: i64) {
        *self.0.lock().unwrap() += TimeDelta::seconds(seconds);
    }

    fn reader(&self) -> WeaverLinkClock {
        let time = Arc::clone(&self.0);
        Arc::new(move || *time.lock().unwrap())
    }
}

/// One link row, and whether storing a rotated token fails.
#[derive(Default)]
struct MemoryLinks {
    rows: Mutex<HashMap<String, WeaverLink>>,
    refuse_rotation: Mutex<bool>,
}

impl MemoryLinks {
    fn row(&self) -> Option<WeaverLink> {
        self.rows.lock().unwrap().get(CLIENT).cloned()
    }

    fn stored_token(&self) -> String {
        self.row().unwrap().refresh_token.expose().to_string()
    }
}

#[async_trait]
impl WeaverLinkRepository for MemoryLinks {
    async fn get(&self, id: &str) -> AppResult<Option<WeaverLink>> {
        Ok(self.rows.lock().unwrap().get(id).cloned())
    }

    async fn save(&self, link: &WeaverLink) -> AppResult<()> {
        self.rows
            .lock()
            .unwrap()
            .insert(link.download_client_id.clone(), link.clone());
        Ok(())
    }

    async fn rotate(&self, id: &str, app: &str, token: &Secret) -> AppResult<bool> {
        if *self.refuse_rotation.lock().unwrap() {
            return Err(AppError::Repository("the disk is full".into()));
        }
        let mut rows = self.rows.lock().unwrap();
        let Some(row) = rows.get_mut(id).filter(|row| row.oauth_client_id == app) else {
            return Ok(false);
        };
        row.refresh_token = token.clone();
        Ok(true)
    }

    async fn set_state(&self, id: &str, app: &str, state: WeaverLinkState) -> AppResult<()> {
        if let Some(row) = self
            .rows
            .lock()
            .unwrap()
            .get_mut(id)
            .filter(|row| row.oauth_client_id == app)
        {
            row.state = state;
        }
        Ok(())
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        self.rows.lock().unwrap().remove(id);
        Ok(())
    }
}

/// Weaver's authorization server as Scryer sees it.
struct Model {
    issuer: String,
    /// False is a Weaver from before linking.
    links: bool,
    registered: HashMap<String, String>,
    /// The code challenge and client of the code handed out last.
    code: Option<(String, String)>,
    refresh_token: Option<String>,
    issued: u32,
    /// The answer of every token request, in place of the real one.
    refuse_tokens: Option<(u16, &'static str)>,
    token_requests: Vec<HashMap<String, String>>,
    revoked: Vec<String>,
}

impl Model {
    fn new(issuer: &str) -> Self {
        Self {
            issuer: issuer.to_string(),
            links: true,
            registered: HashMap::new(),
            code: None,
            refresh_token: Some("refresh-0".into()),
            issued: 0,
            refuse_tokens: None,
            token_requests: Vec::new(),
            revoked: Vec::new(),
        }
    }

    fn answer(&mut self, path: &str, body: &str) -> (u16, serde_json::Value) {
        let form: HashMap<String, String> = url::form_urlencoded::parse(body.as_bytes())
            .into_owned()
            .collect();
        match path {
            "/.well-known/oauth-authorization-server" if self.links => {
                let at = |path: &str| format!("{}{path}", self.issuer);
                (
                    200,
                    json!({
                        "issuer": self.issuer,
                        "authorization_endpoint": at("/oauth/authorize"),
                        "token_endpoint": at("/oauth/token"),
                        "registration_endpoint": at("/oauth/register"),
                        "revocation_endpoint": at("/oauth/revoke"),
                        "response_types_supported": ["code"],
                        "code_challenge_methods_supported": ["S256"],
                    }),
                )
            }
            "/oauth/register" => {
                let request: serde_json::Value = serde_json::from_str(body).unwrap();
                assert_eq!(request["client_name"], "Scryer");
                let id = format!("app-{}", self.registered.len());
                self.registered.insert(
                    id.clone(),
                    request["redirect_uris"][0].as_str().unwrap().to_string(),
                );
                (201, json!({ "client_id": id }))
            }
            "/oauth/token" => self.tokens(form),
            "/oauth/revoke" => {
                self.revoked.push(form["token"].clone());
                (200, json!({}))
            }
            _ => (404, json!({ "error": "not found" })),
        }
    }

    fn tokens(&mut self, form: HashMap<String, String>) -> (u16, serde_json::Value) {
        self.token_requests.push(form.clone());
        if let Some((status, error)) = self.refuse_tokens {
            return (status, json!({ "error": error }));
        }
        let allowed = if form["grant_type"] == "refresh_token" {
            self.refresh_token.as_deref() == Some(&form["refresh_token"])
        } else {
            self.code.take().is_some_and(|(challenge, client)| {
                form["code"] == "code-1"
                    && client == form["client_id"]
                    && self.registered[&client] == form["redirect_uri"]
                    && scryer_media_auth::pkce::verify_s256(&form["code_verifier"], &challenge)
            })
        };
        if !allowed {
            self.refresh_token = None;
            return (400, json!({ "error": "invalid_grant" }));
        }
        self.issued += 1;
        let refresh_token = format!("refresh-{}", self.issued);
        self.refresh_token = Some(refresh_token.clone());
        (
            200,
            json!({
                "access_token": format!("access-{}", self.issued),
                "token_type": "Bearer",
                "expires_in": 900,
                "refresh_token": refresh_token,
                "scope": "control",
            }),
        )
    }

    /// The person at Weaver agrees: Weaver's callback answer to `url`.
    fn approve(&mut self, url: &str) -> Vec<(String, String)> {
        let query: HashMap<String, String> = Url::parse(url)
            .unwrap()
            .query_pairs()
            .into_owned()
            .collect();
        assert_eq!(query["response_type"], "code");
        assert_eq!(query["scope"], "control");
        assert_eq!(query["code_challenge_method"], "S256");
        assert_eq!(self.registered[&query["client_id"]], query["redirect_uri"]);
        self.code = Some((query["code_challenge"].clone(), query["client_id"].clone()));
        vec![
            ("code".into(), "code-1".into()),
            ("state".into(), query["state"].clone()),
        ]
    }
}

/// The model behind the transport itself. Every request waits for a permit,
/// so a test decides when Weaver answers.
struct ModelTransport {
    model: Mutex<Model>,
    permits: Semaphore,
    unreachable: Mutex<bool>,
}

impl ModelTransport {
    fn new() -> Arc<Self> {
        Arc::new(Self {
            model: Mutex::new(Model::new("http://weaver:9090")),
            permits: Semaphore::new(1000),
            unreachable: Mutex::new(false),
        })
    }

    fn refreshes(&self) -> usize {
        self.model.lock().unwrap().token_requests.len()
    }
}

#[async_trait]
impl HttpTransport for ModelTransport {
    async fn send(&self, request: HttpRequest) -> Result<HttpResponse, TransportError> {
        self.permits.acquire().await.unwrap().forget();
        if *self.unreachable.lock().unwrap() {
            return Err(TransportError::Unreachable);
        }
        let body = match &request.body {
            RequestBody::None => "",
            RequestBody::Form(form) => form.expose(),
            RequestBody::Json(json) => json,
        };
        let (status, answer) = self.model.lock().unwrap().answer(request.url.path(), body);
        Ok(HttpResponse {
            status,
            content_type: Some("application/json".into()),
            body: answer.to_string().into_bytes(),
        })
    }
}

/// A linked client over the model, its access token not yet fetched.
struct Linked {
    clock: TestClock,
    rows: Arc<MemoryLinks>,
    weaver: Arc<ModelTransport>,
    links: WeaverLinks,
    access: WeaverLinkAccess,
}

fn linked() -> Linked {
    let clock = TestClock::new();
    let rows = Arc::new(MemoryLinks::default());
    rows.rows.lock().unwrap().insert(
        CLIENT.into(),
        WeaverLink {
            download_client_id: CLIENT.into(),
            issuer: "http://weaver:9090".into(),
            oauth_client_id: "app-0".into(),
            scope: WeaverLinkScope::Control,
            refresh_token: Secret::new("refresh-0"),
            linked_at: *clock.0.lock().unwrap(),
            state: WeaverLinkState::Linked,
        },
    );
    let weaver = ModelTransport::new();
    let links = WeaverLinks::new(rows.clone(), clock.reader());
    let access = links.access(CLIENT, "http://weaver:9090/", weaver.clone());
    Linked {
        clock,
        rows,
        weaver,
        links,
        access,
    }
}

async fn token(access: &WeaverLinkAccess) -> WeaverLinkToken {
    access.token().await.unwrap().expect("the client is linked")
}

#[tokio::test]
async fn a_client_without_a_link_has_no_token() {
    let Linked { links, weaver, .. } = linked();
    let access = links.access("another", "http://weaver:9090", weaver);
    assert!(access.token().await.unwrap().is_none());
}

#[tokio::test]
async fn an_access_token_is_refreshed_a_minute_before_it_ends() {
    let Linked {
        clock,
        rows,
        weaver,
        access,
        ..
    } = linked();
    let first = token(&access).await;
    assert_eq!(first.expose(), "access-1");
    assert_eq!(rows.stored_token(), "refresh-1");

    clock.advance(900 - 61);
    assert!(!access.is_spent(&first));
    assert_eq!(token(&access).await.expose(), "access-1");

    clock.advance(1);
    assert!(access.is_spent(&first));
    assert_eq!(token(&access).await.expose(), "access-2");
    assert_eq!(rows.stored_token(), "refresh-2");
    assert_eq!(weaver.refreshes(), 2);
}

#[tokio::test]
async fn callers_at_the_same_time_share_one_refresh() {
    let Linked { weaver, access, .. } = linked();
    let callers: Vec<_> = (0..16)
        .map(|_| {
            let access = access.clone();
            tokio::spawn(async move { token(&access).await })
        })
        .collect();
    for caller in callers {
        assert_eq!(caller.await.unwrap().expose(), "access-1");
    }
    assert_eq!(weaver.refreshes(), 1);
}

#[tokio::test]
async fn a_refused_token_is_replaced_once_however_many_report_it() {
    let Linked { weaver, access, .. } = linked();
    let used = token(&access).await;
    let callers: Vec<_> = (0..8)
        .map(|_| {
            let (access, used) = (access.clone(), used.clone());
            tokio::spawn(async move { access.token_after(&used).await.unwrap().unwrap() })
        })
        .collect();
    for caller in callers {
        assert_eq!(caller.await.unwrap().expose(), "access-2");
    }
    assert_eq!(weaver.refreshes(), 2);
}

#[tokio::test]
async fn a_rotated_token_that_cannot_be_stored_is_not_used_until_it_is() {
    let Linked {
        rows,
        weaver,
        access,
        ..
    } = linked();
    *rows.refuse_rotation.lock().unwrap() = true;
    for _ in 0..2 {
        assert!(matches!(
            access.token().await,
            Err(WeaverTokenFailure::Storage(_))
        ));
    }
    assert_eq!(rows.stored_token(), "refresh-0");
    // The spent token never goes out again: only the storing is repeated.
    assert_eq!(weaver.refreshes(), 1);

    *rows.refuse_rotation.lock().unwrap() = false;
    assert_eq!(token(&access).await.expose(), "access-1");
    assert_eq!(rows.stored_token(), "refresh-1");
    assert_eq!(weaver.refreshes(), 1);
}

#[tokio::test]
async fn a_refresh_ends_even_when_its_caller_is_gone() {
    let Linked {
        rows,
        weaver,
        access,
        ..
    } = linked();
    let all = weaver.permits.available_permits();
    weaver.permits.forget_permits(all);
    {
        let mut waiting = std::pin::pin!(access.token());
        // One poll takes the lock and starts the exchange; then the caller
        // gives up while Weaver still thinks.
        assert!(futures_util::poll!(waiting.as_mut()).is_pending());
    }
    weaver.permits.add_permits(all);
    assert_eq!(token(&access).await.expose(), "access-1");
    assert_eq!(rows.stored_token(), "refresh-1");
    assert_eq!(weaver.refreshes(), 1);
}

#[tokio::test]
async fn weavers_refusals_mark_the_link_broken_and_stop_asking() {
    for (error, cause) in [
        ("invalid_grant", WeaverLinkBreak::Ended),
        ("invalid_client", WeaverLinkBreak::ClientRejected),
    ] {
        let Linked {
            clock,
            rows,
            weaver,
            links,
            access,
        } = linked();
        weaver.model.lock().unwrap().refuse_tokens = Some((400, error));
        for _ in 0..2 {
            assert!(
                matches!(access.token().await, Err(WeaverTokenFailure::Broken(broken)) if broken == cause),
                "{error}"
            );
        }
        assert_eq!(weaver.refreshes(), 1);
        assert_eq!(rows.row().unwrap().state, WeaverLinkState::Broken(cause));
        drop(links);

        // The state is stored: a restart does not ask either.
        let access = WeaverLinks::new(rows, clock.reader()).access(
            CLIENT,
            "http://weaver:9090",
            weaver.clone(),
        );
        assert!(matches!(
            access.token().await,
            Err(WeaverTokenFailure::Broken(_))
        ));
        assert_eq!(weaver.refreshes(), 1);
    }
}

#[tokio::test]
async fn a_weaver_that_does_not_answer_leaves_the_link_as_it_is() {
    let Linked {
        rows,
        weaver,
        access,
        ..
    } = linked();
    *weaver.unreachable.lock().unwrap() = true;
    assert!(matches!(
        access.token().await,
        Err(WeaverTokenFailure::Refresh(WeaverLinkReason::Unreachable))
    ));
    assert_eq!(rows.row().unwrap().state, WeaverLinkState::Linked);
    *weaver.unreachable.lock().unwrap() = false;
    assert_eq!(token(&access).await.expose(), "access-1");
}

#[tokio::test]
async fn a_links_tokens_go_to_no_other_address() {
    let Linked { weaver, links, .. } = linked();
    let access = links.access(CLIENT, "http://other:9090", weaver.clone());
    assert!(matches!(
        access.token().await,
        Err(WeaverTokenFailure::AddressChanged)
    ));
    assert_eq!(weaver.refreshes(), 0);
}

#[test]
fn stored_names_read_back() {
    for scope in WeaverLinkScope::ALL {
        assert_eq!(WeaverLinkScope::from_name(scope.as_str()), Some(scope));
    }
    for state in WeaverLinkState::ALL {
        assert_eq!(WeaverLinkState::from_name(state.as_str()), Some(state));
    }
    assert_eq!(WeaverLinkScope::from_name("root"), None);
    assert_eq!(WeaverLinkState::from_name(""), None);
}

/// The model behind a real address, for the parts that dial.
struct Served(Arc<Mutex<Model>>);

impl wiremock::Respond for Served {
    fn respond(&self, request: &wiremock::Request) -> wiremock::ResponseTemplate {
        let (status, answer) = self.0.lock().unwrap().answer(
            request.url.path(),
            std::str::from_utf8(&request.body).unwrap(),
        );
        wiremock::ResponseTemplate::new(status).set_body_json(answer)
    }
}

struct Installation {
    app: AppUseCase,
    admin: User,
    clock: TestClock,
    rows: Arc<MemoryLinks>,
    model: Arc<Mutex<Model>>,
    server: wiremock::MockServer,
}

impl Installation {
    async fn new() -> Self {
        let clock = TestClock::new();
        let rows = Arc::new(MemoryLinks::default());
        let (app, admin) = crate::lib_tests::bootstrap();
        let links = WeaverLinks::new(rows.clone(), clock.reader());
        let app = app.with_test_overrides(|services| services.with_weaver_links(links));
        app.services
            .identity
            .users
            .create(admin.clone(), Default::default())
            .await
            .unwrap();
        let server = wiremock::MockServer::start().await;
        let model = Arc::new(Mutex::new(Model::new(&server.uri())));
        wiremock::Mock::given(wiremock::matchers::any())
            .respond_with(Served(model.clone()))
            .mount(&server)
            .await;
        let installation = Self {
            app,
            admin,
            clock,
            rows,
            model,
            server,
        };
        let address = installation.server.uri();
        installation
            .add_client(CLIENT, "weaver", &address, None)
            .await;
        installation
    }

    async fn add_client(&self, id: &str, kind: &str, address: &str, browser_url: Option<&str>) {
        let address = Url::parse(address).unwrap();
        let now = Utc::now();
        let mut config = json!({
            "host": address.host_str(),
            "port": address.port().unwrap_or(80).to_string(),
            "use_ssl": false,
            "api_key": "wvr_saved",
        });
        if let Some(browser_url) = browser_url {
            config["browser_url"] = browser_url.into();
        }
        self.app
            .services
            .integrations
            .download_client_configs
            .create(DownloadClientConfig {
                id: id.into(),
                name: id.into(),
                client_type: kind.into(),
                config_json: config.to_string(),
                client_priority: 0,
                is_enabled: true,
                status: scryer_domain::DownloadClientStatus::Healthy,
                last_error: None,
                last_seen_at: None,
                proxy_config_id: None,
                created_at: now,
                updated_at: now,
            })
            .await
            .unwrap();
    }

    async fn start(&self) -> WeaverLinkStart {
        self.app
            .start_weaver_link(&self.admin, CLIENT, Some(ORIGIN))
            .await
            .unwrap()
    }

    fn approve(&self, start: &WeaverLinkStart) -> Vec<(String, String)> {
        self.model.lock().unwrap().approve(&start.authorization_url)
    }

    async fn connect(&self) {
        let start = self.start().await;
        let answer = self.approve(&start);
        let outcome = self
            .app
            .finish_weaver_link(&answer, Some(&start.browser_binding))
            .await;
        assert_eq!(outcome.result, Ok(()));
        assert_eq!(outcome.download_client_id.as_deref(), Some(CLIENT));
    }
}

fn refusal(error: &AppError) -> Option<&'static str> {
    error.reason()
}

#[tokio::test]
async fn a_weaver_is_asked_whether_it_can_be_linked() {
    let it = Installation::new().await;
    let ask = || it.app.weaver_link_availability(&it.admin, CLIENT);
    assert_eq!(ask().await.unwrap(), WeaverLinkAvailability::Available);
    // An older Weaver has no document. Nothing is remembered either way.
    it.model.lock().unwrap().links = false;
    assert_eq!(ask().await.unwrap(), WeaverLinkAvailability::NotAvailable);
    it.model.lock().unwrap().links = true;
    assert_eq!(ask().await.unwrap(), WeaverLinkAvailability::Available);

    // A port nothing listens on.
    let closed = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let address = format!("http://{}", closed.local_addr().unwrap());
    drop(closed);
    it.add_client("off", "weaver", &address, None).await;
    assert_eq!(
        it.app
            .weaver_link_availability(&it.admin, "off")
            .await
            .unwrap(),
        WeaverLinkAvailability::Unreachable
    );

    it.add_client("sab", "sabnzbd", &address, None).await;
    let error = it
        .app
        .weaver_link_availability(&it.admin, "sab")
        .await
        .unwrap_err();
    assert_eq!(refusal(&error), Some("WEAVER_LINK_CLIENT_NOT_WEAVER"));
}

#[tokio::test]
async fn a_connection_ends_in_a_stored_link_that_is_used() {
    let it = Installation::new().await;
    it.connect().await;

    let row = it.rows.row().unwrap();
    assert_eq!(row.issuer, it.server.uri());
    assert_eq!(row.oauth_client_id, "app-0");
    assert_eq!(row.scope, WeaverLinkScope::Control);
    assert_eq!(row.refresh_token.expose(), "refresh-1");
    assert_eq!(row.linked_at, *it.clock.0.lock().unwrap());
    let view = it
        .app
        .weaver_link(&it.admin, CLIENT)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(view.problem, None);
    assert_eq!(
        it.model.lock().unwrap().registered["app-0"],
        format!("{ORIGIN}{LINK_CALLBACK_PATH}")
    );

    // The exchanged access token is used as it is.
    let access = it.app.weaver_links().access(
        CLIENT,
        &it.server.uri(),
        weaver_link_transport(None, std::time::Duration::from_secs(5)).unwrap(),
    );
    assert_eq!(token(&access).await.expose(), "access-1");
    assert_eq!(it.model.lock().unwrap().token_requests.len(), 1);
}

#[tokio::test]
async fn the_browser_goes_to_its_own_weaver_address() {
    let it = Installation::new().await;
    it.add_client(
        "proxied",
        "weaver",
        &it.server.uri(),
        Some("https://home.example/weaver"),
    )
    .await;
    let start = it
        .app
        .start_weaver_link(&it.admin, "proxied", Some(ORIGIN))
        .await
        .unwrap();
    assert!(
        start
            .authorization_url
            .starts_with("https://home.example/weaver/oauth/authorize?"),
        "{}",
        start.authorization_url
    );
    // The query is Weaver's own, and the code is exchanged at the address
    // Scryer reaches.
    let answer = it.approve(&start);
    let outcome = it
        .app
        .finish_weaver_link(&answer, Some(&start.browser_binding))
        .await;
    assert_eq!(outcome.result, Ok(()));
}

#[tokio::test]
async fn an_answer_is_taken_only_from_the_browser_that_started_and_once() {
    let it = Installation::new().await;
    let unknown = WeaverLinkCallbackOutcome {
        download_client_id: None,
        result: Err(WeaverLinkReason::FlowExpired),
    };

    let start = it.start().await;
    let answer = it.approve(&start);
    let mut wrong_state = answer.clone();
    wrong_state[1].1 = "another".into();
    let binding = Some(start.browser_binding.as_str());
    assert_eq!(
        it.app.finish_weaver_link(&wrong_state, binding).await,
        unknown
    );
    // Another session's cookie, or none.
    assert_eq!(
        it.app.finish_weaver_link(&answer, Some("another")).await,
        unknown
    );
    let start = it.start().await;
    let answer = it.approve(&start);
    assert_eq!(it.app.finish_weaver_link(&answer, None).await, unknown);

    // Ten minutes are the limit.
    let start = it.start().await;
    let answer = it.approve(&start);
    it.clock.advance(600);
    let binding = Some(start.browser_binding.as_str());
    assert_eq!(it.app.finish_weaver_link(&answer, binding).await, unknown);
    assert!(it.rows.row().is_none());
    assert!(it.model.lock().unwrap().token_requests.is_empty());

    let start = it.start().await;
    let answer = it.approve(&start);
    let binding = Some(start.browser_binding.as_str());
    assert_eq!(
        it.app.finish_weaver_link(&answer, binding).await.result,
        Ok(())
    );
    assert_eq!(it.app.finish_weaver_link(&answer, binding).await, unknown);
}

#[tokio::test]
async fn a_refusal_at_weaver_keeps_its_reason_and_stores_nothing() {
    let it = Installation::new().await;
    for (error, reason) in [
        ("access_denied", WeaverLinkReason::Denied),
        ("invalid_scope", WeaverLinkReason::AuthorizationRefused),
        ("invalid_request", WeaverLinkReason::AuthorizationRefused),
    ] {
        let start = it.start().await;
        let state = it.approve(&start).pop().unwrap();
        let answer = vec![("error".to_string(), error.to_string()), state];
        let outcome = it
            .app
            .finish_weaver_link(&answer, Some(&start.browser_binding))
            .await;
        assert_eq!(outcome.result, Err(reason), "{error}");
        assert_eq!(
            outcome.query()[0],
            ("weaver_link_error", reason.code().to_string())
        );
    }
    assert!(it.rows.row().is_none());
}

#[tokio::test]
async fn a_start_needs_the_permission_and_the_public_address() {
    let it = Installation::new().await;
    let mut viewer = User::new_admin("viewer");
    viewer.authorization.loaded = true;
    viewer.authorization.app = scryer_domain::AppPermissionMask::NONE;
    for result in [
        it.app
            .start_weaver_link(&viewer, CLIENT, Some(ORIGIN))
            .await
            .map(|_| ()),
        it.app.weaver_link(&viewer, CLIENT).await.map(|_| ()),
        it.app
            .weaver_link_availability(&viewer, CLIENT)
            .await
            .map(|_| ()),
        it.app.unlink_weaver(&viewer, CLIENT).await,
    ] {
        assert!(matches!(
            result,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        ));
    }
    let error = it
        .app
        .start_weaver_link(&it.admin, CLIENT, None)
        .await
        .unwrap_err();
    assert_eq!(refusal(&error), Some("WEAVER_LINK_PUBLIC_ADDRESS_REQUIRED"));
    assert!(it.model.lock().unwrap().registered.is_empty());
}

#[tokio::test]
async fn someone_who_lost_the_permission_cannot_finish() {
    let it = Installation::new().await;
    let start = it.start().await;
    let answer = it.approve(&start);
    it.app
        .services
        .identity
        .users
        .delete(&it.admin.id)
        .await
        .unwrap();
    let outcome = it
        .app
        .finish_weaver_link(&answer, Some(&start.browser_binding))
        .await;
    assert_eq!(outcome.result, Err(WeaverLinkReason::PermissionLost));
    assert!(it.model.lock().unwrap().token_requests.is_empty());
}

#[tokio::test]
async fn unlinking_revokes_and_deletes_and_leaves_the_api_key() {
    let it = Installation::new().await;
    it.connect().await;
    it.app.unlink_weaver(&it.admin, CLIENT).await.unwrap();
    assert_eq!(it.model.lock().unwrap().revoked, ["refresh-1"]);
    assert!(it.rows.row().is_none());
    assert!(
        it.app
            .weaver_link(&it.admin, CLIENT)
            .await
            .unwrap()
            .is_none()
    );
    let config = it
        .app
        .services
        .integrations
        .download_client_configs
        .get_by_id(CLIENT)
        .await
        .unwrap()
        .unwrap();
    assert!(config.config_json.contains("wvr_saved"));

    // Weaver being gone does not keep the link here.
    it.connect().await;
    it.model.lock().unwrap().links = false;
    it.app.unlink_weaver(&it.admin, CLIENT).await.unwrap();
    assert!(it.rows.row().is_none());
}

#[tokio::test]
async fn deleting_the_download_client_revokes_and_deletes_its_link() {
    let it = Installation::new().await;
    it.connect().await;
    it.app
        .delete_download_client_config(&it.admin, CLIENT)
        .await
        .unwrap();
    assert_eq!(it.model.lock().unwrap().revoked, ["refresh-1"]);
    assert!(it.rows.row().is_none());
}

#[tokio::test]
async fn connecting_again_replaces_the_link_and_revokes_the_old_one() {
    let it = Installation::new().await;
    it.connect().await;
    it.connect().await;
    assert_eq!(it.rows.row().unwrap().oauth_client_id, "app-1");
    assert_eq!(it.rows.stored_token(), "refresh-2");
    assert_eq!(it.model.lock().unwrap().revoked, ["refresh-1"]);
}

#[tokio::test]
async fn a_link_that_stopped_working_is_reported_by_the_health_check() {
    let it = Installation::new().await;
    it.connect().await;
    let reasons = |results: Vec<crate::HealthCheckResult>| {
        results
            .into_iter()
            .filter_map(|result| match result.reason {
                Some(HealthCheckReason::WeaverLink(reason)) => Some(reason),
                _ => None,
            })
            .collect::<HashSet<_>>()
    };
    assert!(reasons(it.app.run_health_checks().await).is_empty());

    it.clock.advance(900);
    it.model.lock().unwrap().refuse_tokens = Some((400, "invalid_grant"));
    let access = it.app.weaver_links().access(
        CLIENT,
        &it.server.uri(),
        weaver_link_transport(None, std::time::Duration::from_secs(5)).unwrap(),
    );
    assert!(access.token().await.is_err());
    let view = it
        .app
        .weaver_link(&it.admin, CLIENT)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(view.problem, Some(WeaverLinkReason::Ended));
    assert_eq!(
        reasons(it.app.run_health_checks().await),
        HashSet::from([WeaverLinkReason::Ended])
    );
}
