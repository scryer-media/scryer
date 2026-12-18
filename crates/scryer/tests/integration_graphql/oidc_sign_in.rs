//! Single sign-on against an in-process mock OpenID Connect provider:
//! sign-in, group sync, refusals, sign-out and back-channel logout.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{self, EcdsaKeyPair, KeyPair};
use scryer_application::identity::oidc::{OidcStartRequest, refusal};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use super::*;

const CLIENT_ID: &str = "scryer-client";
const SUBJECT: &str = "subject-0001";
const PROVIDER_GROUP: &str = "scryer-viewers";

fn b64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] =
        b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [chunk[0], *chunk.get(1).unwrap_or(&0), *chunk.get(2).unwrap_or(&0)];
        let n = (u32::from(b[0]) << 16) | (u32::from(b[1]) << 8) | u32::from(b[2]);
        for i in 0..=chunk.len() {
            out.push(ALPHABET[((n >> (18 - 6 * i)) & 63) as usize] as char);
        }
    }
    out
}

fn now_secs() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs() as i64
}

struct Idp {
    server: MockServer,
    issuer: String,
    key: EcdsaKeyPair,
}

impl Idp {
    async fn start() -> Self {
        let server = MockServer::start().await;
        let issuer = format!("{}/app/", server.uri());
        let key = EcdsaKeyPair::generate(&signature::ECDSA_P256_SHA256_FIXED_SIGNING).unwrap();
        let point = key.public_key().as_ref().to_vec();
        Mock::given(method("GET"))
            .and(path("/app/.well-known/openid-configuration"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "issuer": issuer,
                "authorization_endpoint": format!("{}/authorize", server.uri()),
                "token_endpoint": format!("{}/token", server.uri()),
                "jwks_uri": format!("{}/jwks", server.uri()),
                "end_session_endpoint": format!("{}/end-session", server.uri()),
                "response_types_supported": ["code"],
                "subject_types_supported": ["public"],
                "id_token_signing_alg_values_supported": ["ES256"],
                "code_challenge_methods_supported": ["S256"],
                "token_endpoint_auth_methods_supported": ["client_secret_basic"],
                "backchannel_logout_supported": true,
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/jwks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({"keys": [{
                "kty": "EC", "crv": "P-256", "use": "sig", "alg": "ES256", "kid": "k1",
                "x": b64(&point[1..33]), "y": b64(&point[33..65]),
            }]})))
            .mount(&server)
            .await;
        Self {
            server,
            issuer,
            key,
        }
    }

    fn sign(&self, claims: &Value) -> String {
        let header = b64(&serde_json::to_vec(&json!({"alg": "ES256", "kid": "k1", "typ": "JWT"})).unwrap());
        let body = b64(&serde_json::to_vec(claims).unwrap());
        let input = format!("{header}.{body}");
        let signature = self
            .key
            .sign(&SystemRandom::new(), input.as_bytes())
            .unwrap();
        format!("{input}.{}", b64(signature.as_ref()))
    }

    /// The next token request answers with an ID token for `nonce`
    /// carrying `groups` (omitted when `None`).
    async fn answer_next_token(&self, nonce: &str, subject: &str, groups: Option<Value>) {
        let mut claims = json!({
            "iss": self.issuer,
            "aud": CLIENT_ID,
            "sub": subject,
            "exp": now_secs() + 300,
            "iat": now_secs(),
            "nonce": nonce,
            "name": "Synthetic Person",
            "preferred_username": "synthetic",
            "email": "synthetic@example.test",
            "email_verified": false,
        });
        if let Some(groups) = groups {
            claims["groups"] = groups;
        }
        Mock::given(method("POST"))
            .and(path("/token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "access_token": "access-token-0001",
                "token_type": "Bearer",
                "expires_in": 300,
                "id_token": self.sign(&claims),
            })))
            .up_to_n_times(1)
            .mount(&self.server)
            .await;
    }

    fn logout_token(&self, jti: &str) -> String {
        self.sign(&json!({
            "iss": self.issuer,
            "aud": CLIENT_ID,
            "sub": SUBJECT,
            "iat": now_secs(),
            "exp": now_secs() + 120,
            "jti": jti,
            "events": {"http://schemas.openid.net/event/backchannel-logout": {}},
        }))
    }
}

#[derive(Default)]
struct CountingRevoker(AtomicUsize);

impl scryer_application::ConnectionRevoker for CountingRevoker {
    fn revoke_user_connections(&self, _user_id: &str) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

async fn exec(ctx: &TestContext, user: &scryer_domain::User, query: String) -> Value {
    let body = schema_exec(ctx, &query, Some(user.clone())).await;
    assert_no_errors(&body);
    body["data"].clone()
}

/// Sign in at the provider and return the callback's fragment parameters.
async fn sign_in(ctx: &TestContext, idp: &Idp, groups: Option<Value>) -> Vec<(String, String)> {
    let request = OidcStartRequest::SignIn {
        return_to: Some("/movies".into()),
    };
    sign_in_with(ctx, idp, request, SUBJECT, groups).await
}

async fn sign_in_with(
    ctx: &TestContext,
    idp: &Idp,
    request: OidcStartRequest,
    subject: &str,
    groups: Option<Value>,
) -> Vec<(String, String)> {
    let start = ctx.app.start_oidc_flow(request).await.expect("start");
    let url = url::Url::parse(&start.provider_url).unwrap();
    let query: std::collections::HashMap<String, String> =
        url.query_pairs().into_owned().collect();
    assert!(!query.contains_key("id_token_hint"));
    idp.answer_next_token(&query["nonce"], subject, groups).await;
    let outcome = ctx
        .app
        .finish_oidc_flow(
            &[
                ("code".into(), "authorization-code-0001".into()),
                ("state".into(), query["state"].clone()),
                ("iss".into(), idp.issuer.clone()),
            ],
            Some(&start.browser_binding),
        )
        .await;
    assert_eq!(outcome.path, "/login");
    outcome
        .query
        .into_iter()
        .chain(outcome.fragment)
        .map(|(name, value)| (name.to_string(), value))
        .collect()
}

fn fragment_value<'a>(fragment: &'a [(String, String)], name: &str) -> Option<&'a str> {
    fragment
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
}

async fn member_ids(ctx: &TestContext, admin: &scryer_domain::User, group: &str) -> Vec<String> {
    let data = exec(
        ctx,
        admin,
        format!(
            r#"query {{ permissionGroupMembers(groupId: "{group}") {{ members {{ userId }} }} }}"#
        ),
    )
    .await;
    data["permissionGroupMembers"]["members"]
        .as_array()
        .unwrap()
        .iter()
        .map(|member| member["userId"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn single_sign_on_signs_in_syncs_groups_and_ends_sessions() {
    let ctx = TestContext::new().await;
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    let revoker = Arc::new(CountingRevoker::default());
    ctx.app.set_connection_revoker(revoker.clone());
    let idp = Idp::start().await;

    // Saving needs the public URL for the callback address.
    let body = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{ saveOidcProvider(input: {{
                displayName: "Provider", enabled: true, issuer: "{}",
                clientId: "{CLIENT_ID}", clientSecret: "client-secret-value",
                addNewUsers: true, requireSecondFactor: false
            }}) {{ id }} }}"#,
            idp.issuer
        ),
        Some(admin.clone()),
    )
    .await;
    assert_eq!(
        body["errors"][0]["extensions"]["reason"].as_str(),
        Some(refusal::PUBLIC_URL_REQUIRED),
        "{body}"
    );
    ctx.app.install_public_url(
        scryer_application::public_url::PublicUrlPolicy::new(
            None,
            Some("https://scryer.example.test"),
        ),
        ctx.app.public_url_runtime().addressing().as_ref().clone(),
    );
    let group = exec(
        &ctx,
        &admin,
        r#"mutation { createPermissionGroup(input: {
            name: "Viewers", appPermissions: [], allLibrariesPermissions: [VIEW], libraryPermissions: []
        }) { id } }"#
            .into(),
    )
    .await["createPermissionGroup"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    // The form's settings are tested before anything is saved, and an
    // issuer whose discovery document names another issuer is refused.
    Mock::given(method("GET"))
        .and(path("/elsewhere/.well-known/openid-configuration"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "issuer": idp.issuer,
            "authorization_endpoint": format!("{}/authorize", idp.server.uri()),
            "token_endpoint": format!("{}/token", idp.server.uri()),
            "jwks_uri": format!("{}/jwks", idp.server.uri()),
            "response_types_supported": ["code"],
            "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["ES256"],
        })))
        .mount(&idp.server)
        .await;
    let tested = exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ testOidcProvider(input: {{
                displayName: "Provider", enabled: true, issuer: "{}",
                clientId: "{CLIENT_ID}", clientSecret: "client-secret-value",
                addNewUsers: true, requireSecondFactor: false
            }}) {{ ok reason }} }}"#,
            idp.issuer
        ),
    )
    .await;
    assert_eq!(tested["testOidcProvider"]["ok"], true, "{tested}");
    let tested = exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ testOidcProvider(input: {{
                displayName: "Provider", enabled: true, issuer: "{}/elsewhere/",
                clientId: "{CLIENT_ID}", clientSecret: "client-secret-value",
                addNewUsers: true, requireSecondFactor: false
            }}) {{ ok reason }} }}"#,
            idp.server.uri()
        ),
    )
    .await;
    assert_eq!(tested["testOidcProvider"]["ok"], false, "{tested}");
    assert_eq!(
        tested["testOidcProvider"]["reason"],
        "OIDC_DISCOVERY_ISSUER_MISMATCH",
        "{tested}"
    );
    let unsaved = schema_exec(
        &ctx,
        "query { oidcSettings { provider { id } } }",
        Some(admin.clone()),
    )
    .await;
    assert!(unsaved["data"]["oidcSettings"]["provider"].is_null(), "{unsaved}");
    let saved = exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ saveOidcProvider(input: {{
                displayName: "Provider", enabled: true, issuer: "{}",
                clientId: "{CLIENT_ID}", clientSecret: "client-secret-value",
                addNewUsers: true, requireSecondFactor: false
            }}) {{ clientSecretSet callbackUrl }} }}"#,
            idp.issuer
        ),
    )
    .await;
    assert_eq!(saved["saveOidcProvider"]["clientSecretSet"], true);
    assert_eq!(
        saved["saveOidcProvider"]["callbackUrl"],
        "https://scryer.example.test/auth/oidc/callback"
    );
    exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ addOidcGroupMapping(input: {{
                providerGroup: "{PROVIDER_GROUP}", groupId: "{group}"
            }}) {{ id }} }}"#
        ),
    )
    .await;
    let public = schema_exec(&ctx, "query { singleSignOnSignIn { displayName } }", None).await;
    assert_eq!(public["data"]["singleSignOnSignIn"]["displayName"], "Provider");

    // First sign-in adds the user and their mapped group.
    let fragment = sign_in(&ctx, &idp, Some(json!([PROVIDER_GROUP, "unmapped"]))).await;
    assert_eq!(fragment_value(&fragment, "return_to"), Some("/movies"));
    let code = fragment_value(&fragment, "oidc_code").expect("code").to_string();
    let login = schema_exec(
        &ctx,
        &format!(
            r#"mutation {{ completeOidcSignIn(input: {{ code: "{code}" }}) {{ token user {{ id username }} }} }}"#
        ),
        None,
    )
    .await;
    assert_no_errors(&login);
    let user_id = login["data"]["completeOidcSignIn"]["user"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(login["data"]["completeOidcSignIn"]["user"]["username"], "synthetic");
    let token = login["data"]["completeOidcSignIn"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(member_ids(&ctx, &admin, &group).await, vec![user_id.clone()]);

    // A code works once.
    let again = schema_exec(
        &ctx,
        &format!(r#"mutation {{ completeOidcSignIn(input: {{ code: "{code}" }}) {{ token }} }}"#),
        None,
    )
    .await;
    assert_eq!(
        again["errors"][0]["extensions"]["reason"].as_str(),
        Some(refusal::CODE_INVALID)
    );

    // The session knows it came from the provider; sign-out sends no hint.
    let session_user = ctx
        .app
        .identify_websocket_token_caller(&token)
        .await
        .unwrap()
        .user;
    let sign_out = ctx
        .app
        .oidc_sign_out_url(&session_user)
        .await
        .expect("sign-out address");
    assert!(sign_out.contains("/end-session"), "{sign_out}");
    assert!(sign_out.contains("post_logout_redirect_uri="), "{sign_out}");
    assert!(!sign_out.contains("id_token_hint"), "{sign_out}");
    assert!(ctx.app.oidc_sign_out_url(&admin).await.is_none());

    // The same groups again: nothing written, nothing closed.
    let before = revoker.0.load(Ordering::SeqCst);
    let fragment = sign_in(&ctx, &idp, Some(json!([PROVIDER_GROUP]))).await;
    assert!(fragment_value(&fragment, "oidc_code").is_some(), "{fragment:?}");
    assert_eq!(revoker.0.load(Ordering::SeqCst), before);

    // No groups claim leaves the provider's memberships as they are.
    let fragment = sign_in(&ctx, &idp, None).await;
    assert!(fragment_value(&fragment, "oidc_code").is_some(), "{fragment:?}");
    assert_eq!(member_ids(&ctx, &admin, &group).await, vec![user_id.clone()]);

    // A claim that is not a list of strings is treated as missing.
    let fragment = sign_in(&ctx, &idp, Some(json!({"not": "a list"}))).await;
    assert!(fragment_value(&fragment, "oidc_code").is_some(), "{fragment:?}");
    assert_eq!(member_ids(&ctx, &admin, &group).await, vec![user_id.clone()]);

    // An empty claim removes the provider's membership.
    let fragment = sign_in(&ctx, &idp, Some(json!([]))).await;
    assert!(fragment_value(&fragment, "oidc_code").is_some(), "{fragment:?}");
    assert!(member_ids(&ctx, &admin, &group).await.is_empty());
    assert!(revoker.0.load(Ordering::SeqCst) > before);

    // Back-channel logout ends the session; a replayed token is refused.
    let logout = idp.logout_token("jti-0001");
    ctx.app.oidc_back_channel_logout(&logout).await.unwrap();
    assert!(ctx.app.authenticate_token(&token).await.is_err());
    let replay = ctx.app.oidc_back_channel_logout(&logout).await.unwrap_err();
    assert_eq!(replay.reason(), Some(refusal::LOGOUT_TOKEN_REPLAYED));

    // A callback from another browser is refused.
    let start = ctx
        .app
        .start_oidc_flow(OidcStartRequest::SignIn { return_to: None })
        .await
        .unwrap();
    let state = url::Url::parse(&start.provider_url)
        .unwrap()
        .query_pairs()
        .find(|(name, _)| name == "state")
        .unwrap()
        .1
        .into_owned();
    let outcome = ctx
        .app
        .finish_oidc_flow(&[("state".into(), state)], Some("other-browser"))
        .await;
    assert_eq!(
        outcome.query,
        vec![("oidc_error", refusal::SIGN_IN_EXPIRED.to_string())]
    );
    assert!(outcome.fragment.is_empty());

    // A claim link opens the sign-in page, joins another identity to an
    // existing user, and works once.
    let claimer = exec(
        &ctx,
        &admin,
        r#"mutation { createUser(input: {
            username: "claimer", password: "s3cr3t!!s3cr3t", appPermissions: [], libraryPermissions: []
        }) { id } }"#
            .into(),
    )
    .await["createUser"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let link = exec(
        &ctx,
        &admin,
        format!(r#"mutation {{ createOidcClaimLink(userId: "{claimer}") {{ url }} }}"#),
    )
    .await["createOidcClaimLink"]["url"]
        .as_str()
        .unwrap()
        .to_string();
    let token = link
        .strip_prefix("https://scryer.example.test/login#oidc_claim=")
        .unwrap_or_else(|| panic!("{link}"))
        .to_string();
    let claim = || OidcStartRequest::Claim {
        token: token.clone(),
    };
    let fragment = sign_in_with(&ctx, &idp, claim(), "subject-0002", Some(json!([]))).await;
    let code = fragment_value(&fragment, "oidc_code").expect("code").to_string();
    let signed_in = ctx.app.complete_oidc_sign_in(&code).await.unwrap();
    assert_eq!(signed_in.user.id, claimer);
    let fragment = sign_in_with(&ctx, &idp, claim(), "subject-0002", Some(json!([]))).await;
    assert_eq!(
        fragment_value(&fragment, "oidc_error"),
        Some(refusal::CLAIM_LINK_INVALID)
    );

    // Removing the provider removes its links but keeps the user.
    exec(&ctx, &admin, "mutation { deleteOidcProvider }".into()).await;
    let after = schema_exec(&ctx, "query { singleSignOnSignIn { displayName } }", None).await;
    assert!(after["data"]["singleSignOnSignIn"].is_null());
}
