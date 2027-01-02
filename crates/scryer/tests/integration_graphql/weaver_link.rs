//! Linking a Weaver download client through GraphQL, against an in-process
//! model of Weaver's authorization server.

use scryer_application::weaver_link::{LINK_COOKIE, WeaverLinkReason};
use scryer_domain::AppPermission;
use scryer_interface::context::RequestPublicOrigin;
use wiremock::MockServer;

use super::*;

const ORIGIN: &str = "https://scryer.example.test";

async fn weaver() -> MockServer {
    let server = MockServer::start().await;
    let at = |path: &str| format!("{}{path}", server.uri());
    for (verb, route, answer) in [
        (
            "GET",
            "/.well-known/oauth-authorization-server",
            ResponseTemplate::new(200).set_body_json(json!({
                "issuer": server.uri(),
                "authorization_endpoint": at("/oauth/authorize"),
                "token_endpoint": at("/oauth/token"),
                "registration_endpoint": at("/oauth/register"),
                "revocation_endpoint": at("/oauth/revoke"),
                "response_types_supported": ["code"],
                "code_challenge_methods_supported": ["S256"],
            })),
        ),
        (
            "POST",
            "/oauth/register",
            ResponseTemplate::new(201).set_body_json(json!({"client_id": "app-1"})),
        ),
        (
            "POST",
            "/oauth/token",
            ResponseTemplate::new(200).set_body_json(json!({
                "access_token": "access-1",
                "token_type": "Bearer",
                "expires_in": 900,
                "refresh_token": "refresh-1",
                "scope": "control",
            })),
        ),
        ("POST", "/oauth/revoke", ResponseTemplate::new(200)),
    ] {
        Mock::given(method(verb))
            .and(path(route))
            .respond_with(answer)
            .mount(&server)
            .await;
    }
    server
}

/// Runs an operation as `actor`, from Scryer's public address when `origin`
/// is given. Returns the body and the cookie the answer sets.
async fn run(
    ctx: &TestContext,
    actor: Option<&User>,
    origin: Option<&str>,
    query: String,
) -> (Value, Option<String>) {
    let mut request =
        graphql_turbo::Request::new(query).data(RequestPublicOrigin(origin.map(str::to_string)));
    if let Some(actor) = actor {
        request = request.data(actor.clone());
    }
    let response = ctx.schema.execute(request).await;
    let cookie = response
        .http_headers
        .get("set-cookie")
        .map(|value| value.to_str().unwrap().to_string());
    (serde_json::to_value(&response).unwrap(), cookie)
}

async fn create_client(ctx: &TestContext, admin: &User, client_type: &str, uri: &str) -> String {
    let address = url::Url::parse(uri).unwrap();
    let (body, _) = run(
        ctx,
        Some(admin),
        None,
        format!(
            r#"mutation {{ createDownloadClientConfig(input: {{
                name: "{client_type}", clientType: "{client_type}", isEnabled: false,
                config: [
                    {{ key: "host", stringValue: "{}" }},
                    {{ key: "port", stringValue: "{}" }},
                    {{ key: "browser_url", stringValue: "https://weaver.example.test/w" }}
                ]
            }}) {{ id config {{ key value {{ ... on StringConfigValuePayload {{ value }} }} }} }} }}"#,
            address.host_str().unwrap(),
            address.port().unwrap(),
        ),
    )
    .await;
    assert_no_errors(&body);
    let saved = body["data"]["createDownloadClientConfig"]["config"]
        .as_array()
        .unwrap();
    assert!(
        saved.contains(&json!({
            "key": "browser_url",
            "value": {"value": "https://weaver.example.test/w"}
        })),
        "{body}"
    );
    body["data"]["createDownloadClientConfig"]["id"]
        .as_str()
        .unwrap()
        .to_string()
}

fn reason(body: &Value) -> &str {
    body["errors"][0]["extensions"]["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("no reason: {body}"))
}

fn operations(client: &str) -> [String; 4] {
    [
        format!(
            r#"{{ weaverLink(clientId: "{client}") {{ scope linkedAt problem {{ reason }} }} }}"#
        ),
        format!(r#"{{ weaverLinkAvailability(clientId: "{client}") }}"#),
        format!(r#"mutation {{ startWeaverLink(clientId: "{client}") {{ authorizationUrl }} }}"#),
        format!(r#"mutation {{ unlinkWeaver(clientId: "{client}") {{ clientId }} }}"#),
    ]
}

#[tokio::test]
async fn a_weaver_client_is_linked_by_the_browser_that_asked_and_unlinked() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let weaver = weaver().await;
    let client = create_client(&ctx, &admin, "weaver", &weaver.uri()).await;
    let [read, availability, start, unlink] = operations(&client);

    let (body, _) = run(&ctx, Some(&admin), None, availability).await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["weaverLinkAvailability"], "AVAILABLE");
    let (body, _) = run(&ctx, Some(&admin), None, read.clone()).await;
    assert_no_errors(&body);
    assert!(body["data"]["weaverLink"].is_null());

    let (body, cookie) = run(&ctx, Some(&admin), Some(ORIGIN), start).await;
    assert_no_errors(&body);
    let cookie = cookie.expect("the answer binds the browser");
    for attribute in ["HttpOnly", "SameSite=Lax", "Secure", "Path=/auth/weaver"] {
        assert!(cookie.contains(attribute), "{cookie}");
    }
    let binding = cookie
        .split(';')
        .next()
        .and_then(|pair| pair.strip_prefix(LINK_COOKIE))
        .and_then(|value| value.strip_prefix('='))
        .unwrap();
    let authorize = url::Url::parse(
        body["data"]["startWeaverLink"]["authorizationUrl"]
            .as_str()
            .unwrap(),
    )
    .unwrap();
    assert!(!body.to_string().contains(binding));
    let query: std::collections::HashMap<String, String> =
        authorize.query_pairs().into_owned().collect();
    assert!(
        authorize
            .as_str()
            .starts_with("https://weaver.example.test/w/oauth/authorize?"),
        "{authorize}"
    );
    assert_eq!(query["scope"], "control");
    assert_eq!(
        query["redirect_uri"],
        format!("{ORIGIN}/auth/weaver/callback")
    );

    let answer = [
        ("code".to_string(), "code-1".to_string()),
        ("state".to_string(), query["state"].clone()),
    ];
    let outcome = ctx.app.finish_weaver_link(&answer, Some(binding)).await;
    assert_eq!(outcome.result, Ok(()));

    let (body, _) = run(&ctx, Some(&admin), None, read.clone()).await;
    assert_no_errors(&body);
    assert_eq!(body["data"]["weaverLink"]["scope"], "CONTROL");
    assert!(body["data"]["weaverLink"]["problem"].is_null());

    let (body, _) = run(&ctx, Some(&admin), None, unlink).await;
    assert_no_errors(&body);
    let (body, _) = run(&ctx, Some(&admin), None, read).await;
    assert!(body["data"]["weaverLink"].is_null());
    let revoked = weaver.received_requests().await.unwrap();
    assert!(
        revoked
            .iter()
            .any(|request| request.url.path() == "/oauth/revoke")
    );
}

#[tokio::test]
async fn linking_needs_the_download_client_permission_and_a_weaver_client() {
    let ctx = TestContext::new().await;
    seed_typed_settings_definitions(&ctx).await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let weaver = weaver().await;
    let client = create_client(&ctx, &admin, "weaver", &weaver.uri()).await;
    let other = create_client(&ctx, &admin, "sabnzbd", &weaver.uri()).await;
    let mut catalog_only = admin.clone();
    catalog_only.authorization = UserAuthorization {
        app: AppPermissionMask::from_permissions([AppPermission::ManageCatalogSettings]),
        loaded: true,
        ..Default::default()
    };

    for operation in operations(&client) {
        let (body, cookie) = run(&ctx, None, Some(ORIGIN), operation.clone()).await;
        assert!(body["errors"][0].is_object(), "{operation}: {body}");
        assert_eq!(cookie, None);
        let (body, cookie) = run(&ctx, Some(&catalog_only), Some(ORIGIN), operation.clone()).await;
        assert_eq!(
            reason(&body),
            scryer_application::AuthorizationReason::ActionPermissionDenied.code(),
            "{operation}"
        );
        assert_eq!(cookie, None);
    }
    let [_, availability, start, _] = operations(&other);
    for operation in [availability, start] {
        let (body, _) = run(&ctx, Some(&admin), Some(ORIGIN), operation).await;
        assert_eq!(reason(&body), WeaverLinkReason::ClientNotWeaver.code());
    }
    let [_, _, start, _] = operations(&client);
    let (body, cookie) = run(&ctx, Some(&admin), None, start).await;
    assert_eq!(
        reason(&body),
        WeaverLinkReason::PublicAddressRequired.code()
    );
    assert_eq!(cookie, None);
    assert!(weaver.received_requests().await.unwrap().is_empty());
}
