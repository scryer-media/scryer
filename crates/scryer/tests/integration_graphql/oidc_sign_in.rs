//! Single sign-on against an in-process mock OpenID Connect provider:
//! sign-in, group sync, linking, claim links, step-up, refusals, sign-out
//! and back-channel logout.

use std::net::{IpAddr, Ipv4Addr};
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
const ADMIN_GROUP: &str = "scryer-admins";
/// The address sign-ins start from in these tests.
const CLIENT: IpAddr = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 1));

fn b64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let b = [
            chunk[0],
            *chunk.get(1).unwrap_or(&0),
            *chunk.get(2).unwrap_or(&0),
        ];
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
        let header =
            b64(&serde_json::to_vec(&json!({"alg": "ES256", "kid": "k1", "typ": "JWT"})).unwrap());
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
            "auth_time": now_secs(),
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

/// Where the callback sent the browser, and the code binding cookie it set.
struct Callback {
    path: String,
    params: Vec<(String, String)>,
    binding: Option<String>,
}

impl Callback {
    fn get(&self, name: &str) -> Option<&str> {
        fragment_value(&self.params, name)
    }

    fn code(&self) -> String {
        self.get("oidc_code")
            .unwrap_or_else(|| panic!("no code: {:?}", self.params))
            .to_string()
    }
}

async fn sign_in_as(
    ctx: &TestContext,
    idp: &Idp,
    subject: &str,
    groups: Option<Value>,
) -> Callback {
    let request = OidcStartRequest::SignIn {
        return_to: Some("/movies".into()),
    };
    let callback = callback(ctx, idp, request, subject, groups).await;
    assert_eq!(callback.path, "/login");
    callback
}

/// Run one flow through the provider and return where the callback sent
/// the browser.
async fn callback(
    ctx: &TestContext,
    idp: &Idp,
    request: OidcStartRequest,
    subject: &str,
    groups: Option<Value>,
) -> Callback {
    let start = ctx
        .app
        .start_oidc_flow(request, CLIENT)
        .await
        .expect("start");
    let url = url::Url::parse(&start.provider_url).unwrap();
    let query: std::collections::HashMap<String, String> = url.query_pairs().into_owned().collect();
    assert!(!query.contains_key("id_token_hint"));
    idp.answer_next_token(&query["nonce"], subject, groups)
        .await;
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
    Callback {
        path: outcome.path,
        params: outcome
            .query
            .into_iter()
            .chain(outcome.fragment)
            .map(|(name, value)| (name.to_string(), value))
            .collect(),
        binding: outcome.code_binding,
    }
}

/// Trade a sign-in code through GraphQL, from a browser holding `binding`.
async fn complete_sign_in(
    ctx: &TestContext,
    code: &str,
    binding: Option<&str>,
    totp_code: Option<&str>,
) -> Value {
    let totp = totp_code
        .map(|code| format!(r#", totpCode: "{code}""#))
        .unwrap_or_default();
    let request = graphql_turbo::Request::new(format!(
        r#"mutation {{ completeOidcSignIn(input: {{ code: "{code}"{totp} }}) {{ token user {{ id username }} }} }}"#
    ))
    .data(scryer_interface::context::RequestOidcCodeBinding(
        binding.map(str::to_string),
    ));
    serde_json::to_value(ctx.schema.execute(request).await).expect("serialize gql response")
}

/// Sign in at the provider and trade the code; returns the session's user.
async fn signed_in_user(
    ctx: &TestContext,
    idp: &Idp,
    subject: &str,
    groups: Option<Value>,
) -> scryer_domain::User {
    let callback = sign_in_as(ctx, idp, subject, groups).await;
    let login = complete_sign_in(ctx, &callback.code(), callback.binding.as_deref(), None).await;
    assert_no_errors(&login);
    let token = login["data"]["completeOidcSignIn"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    ctx.app
        .identify_websocket_token_caller(&token, true)
        .await
        .unwrap()
        .user
}

fn reason_of(body: &Value) -> Option<&str> {
    body["errors"][0]["extensions"]["reason"].as_str()
}

fn provider_input(issuer: &str, require_second_factor: bool, extra: &str) -> String {
    format!(
        r#"{{ displayName: "Provider", enabled: true, issuer: "{issuer}",
            clientId: "{CLIENT_ID}", clientSecret: "client-secret-value",
            addNewUsers: true, requireSecondFactor: {require_second_factor}{extra} }}"#
    )
}

/// A provider saved for `idp`, a Viewers group mapped from
/// [`PROVIDER_GROUP`], and the administrator. Returns the administrator
/// and the Viewers group.
async fn set_up(
    ctx: &TestContext,
    idp: &Idp,
    require_second_factor: bool,
    extra: &str,
) -> (scryer_domain::User, String) {
    let admin = ctx.app.find_or_create_default_user().await.unwrap();
    ctx.app.install_public_url(
        scryer_application::public_url::PublicUrlPolicy::new(
            None,
            Some("https://scryer.example.test"),
        ),
        ctx.app.public_url_runtime().addressing().as_ref().clone(),
    );
    exec(
        ctx,
        &admin,
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(&idp.issuer, require_second_factor, extra)
        ),
    )
    .await;
    let group = create_group(ctx, &admin, "Viewers", PROVIDER_GROUP).await;
    (admin, group)
}

async fn create_group(
    ctx: &TestContext,
    admin: &scryer_domain::User,
    name: &str,
    provider_group: &str,
) -> String {
    let group = exec(
        ctx,
        admin,
        format!(
            r#"mutation {{ createPermissionGroup(input: {{
                name: "{name}", appPermissions: [], allLibrariesPermissions: [VIEW], libraryPermissions: []
            }}) {{ id }} }}"#
        ),
    )
    .await["createPermissionGroup"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    exec(
        ctx,
        admin,
        format!(
            r#"mutation {{ addOidcGroupMapping(input: {{
                providerGroup: "{provider_group}", groupId: "{group}"
            }}) {{ id }} }}"#
        ),
    )
    .await;
    group
}

async fn create_local_user(
    ctx: &TestContext,
    admin: &scryer_domain::User,
    name: &str,
) -> scryer_domain::User {
    let id = exec(
        ctx,
        admin,
        format!(
            r#"mutation {{ createUser(input: {{
                username: "{name}", password: "s3cr3t!!s3cr3t", appPermissions: [], libraryPermissions: []
            }}) {{ id }} }}"#
        ),
    )
    .await["createUser"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    ctx.app.get_user(admin, &id).await.unwrap().expect("user")
}

/// The single sign-on links of one user, as `(link id, user id)`.
async fn oidc_links(ctx: &TestContext, admin: &scryer_domain::User, user_id: &str) -> Vec<String> {
    let data = exec(
        ctx,
        admin,
        format!(r#"query {{ linkedAccounts(userId: "{user_id}") {{ id provider }} }}"#),
    )
    .await;
    data["linkedAccounts"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|account| account["provider"] == "OIDC")
        .map(|account| account["id"].as_str().unwrap().to_string())
        .collect()
}

async fn is_member(ctx: &TestContext, group: &str, user_id: &str) -> bool {
    let count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM permission_group_members WHERE group_id = ? AND user_id = ?",
    )
    .bind(group)
    .bind(user_id)
    .fetch_one(ctx.db.pool())
    .await
    .unwrap();
    count > 0
}

/// Set the app permissions stored for a user or a group directly.
async fn set_app_mask(
    ctx: &TestContext,
    column: &str,
    id: &str,
    mask: scryer_domain::AppPermissionMask,
) {
    let statement = match column {
        "user_id" => "UPDATE permission_sets SET app_permission_mask = ? WHERE user_id = ?",
        "group_id" => "UPDATE permission_sets SET app_permission_mask = ? WHERE group_id = ?",
        other => panic!("no permission set column {other}"),
    };
    let changed = sqlx::query(statement)
        .bind(mask.bits() as i64)
        .bind(id)
        .execute(ctx.db.pool())
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(changed, 1, "{column} {id}");
    ctx.app.forget_loaded_accounts();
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
        Some(refusal::OidcRefusal::PublicUrlRequired.code()),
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
        tested["testOidcProvider"]["reason"], "OIDC_DISCOVERY_ISSUER_MISMATCH",
        "{tested}"
    );
    let unsaved = schema_exec(
        &ctx,
        "query { oidcSettings { provider { id } } }",
        Some(admin.clone()),
    )
    .await;
    assert!(
        unsaved["data"]["oidcSettings"]["provider"].is_null(),
        "{unsaved}"
    );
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
    assert_eq!(
        public["data"]["singleSignOnSignIn"]["displayName"],
        "Provider"
    );

    // First sign-in adds the user and their mapped group.
    let first = sign_in_as(
        &ctx,
        &idp,
        SUBJECT,
        Some(json!([PROVIDER_GROUP, "unmapped"])),
    )
    .await;
    assert_eq!(first.get("return_to"), Some("/movies"));
    let code = first.code();
    let login = complete_sign_in(&ctx, &code, first.binding.as_deref(), None).await;
    assert_no_errors(&login);
    let user_id = login["data"]["completeOidcSignIn"]["user"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        login["data"]["completeOidcSignIn"]["user"]["username"],
        "synthetic"
    );
    let token = login["data"]["completeOidcSignIn"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    assert_eq!(
        member_ids(&ctx, &admin, &group).await,
        vec![user_id.clone()]
    );

    // A code works once.
    let again = complete_sign_in(&ctx, &code, first.binding.as_deref(), None).await;
    assert_eq!(
        again["errors"][0]["extensions"]["reason"].as_str(),
        Some(refusal::OidcRefusal::CodeInvalid.code())
    );

    // The session knows it came from the provider; sign-out sends no hint.
    let session_user = ctx
        .app
        .identify_websocket_token_caller(&token, true)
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
    signed_in_user(&ctx, &idp, SUBJECT, Some(json!([PROVIDER_GROUP]))).await;
    assert_eq!(revoker.0.load(Ordering::SeqCst), before);

    // No groups claim leaves the provider's memberships as they are.
    signed_in_user(&ctx, &idp, SUBJECT, None).await;
    assert_eq!(
        member_ids(&ctx, &admin, &group).await,
        vec![user_id.clone()]
    );

    // A claim that is not a list of strings is treated as missing.
    signed_in_user(&ctx, &idp, SUBJECT, Some(json!({"not": "a list"}))).await;
    assert_eq!(
        member_ids(&ctx, &admin, &group).await,
        vec![user_id.clone()]
    );

    // An empty claim removes the provider's membership.
    signed_in_user(&ctx, &idp, SUBJECT, Some(json!([]))).await;
    assert!(member_ids(&ctx, &admin, &group).await.is_empty());
    assert!(revoker.0.load(Ordering::SeqCst) > before);

    // Back-channel logout ends the session; a replayed token is refused.
    let logout = idp.logout_token("jti-0001");
    ctx.app.oidc_back_channel_logout(&logout).await.unwrap();
    assert!(ctx.app.authenticate_token(&token).await.is_err());
    let replay = ctx.app.oidc_back_channel_logout(&logout).await.unwrap_err();
    assert_eq!(
        replay.reason(),
        Some(refusal::OidcRefusal::LogoutTokenReplayed.code())
    );

    // A callback from another browser is refused.
    let start = ctx
        .app
        .start_oidc_flow(OidcStartRequest::SignIn { return_to: None }, CLIENT)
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
        vec![(
            "oidc_error",
            refusal::OidcRefusal::SignInExpired.code().to_string()
        )]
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
    let ticket = ctx.app.start_oidc_claim(&token).await.unwrap();
    let claimed = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        "subject-0002",
        Some(json!([])),
    )
    .await;
    assert_eq!(claimed.path, "/login");
    let signed_in = ctx
        .app
        .complete_oidc_sign_in(&claimed.code(), claimed.binding.as_deref())
        .await
        .unwrap();
    assert_eq!(signed_in.user.id, claimer);
    let used = ctx.app.start_oidc_claim(&token).await.unwrap_err();
    assert_eq!(
        used.reason(),
        Some(refusal::OidcRefusal::ClaimLinkInvalid.code())
    );

    // Removing the provider removes its links but keeps the user.
    exec(&ctx, &admin, "mutation { deleteOidcProvider }".into()).await;
    let after = schema_exec(&ctx, "query { singleSignOnSignIn { displayName } }", None).await;
    assert!(after["data"]["singleSignOnSignIn"].is_null());
}

/// A signed-in session of a local user with a password.
async fn local_session_user(
    ctx: &TestContext,
    admin: &scryer_domain::User,
    name: &str,
) -> scryer_domain::User {
    let user = create_local_user(ctx, admin, name).await;
    // A user an administrator made must pick a new password first; this
    // one already has.
    sqlx::query("UPDATE users SET password_change_required = 0 WHERE id = ?")
        .bind(&user.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    let login = schema_exec(
        ctx,
        &format!(
            r#"mutation {{ login(input: {{ username: "{name}", password: "s3cr3t!!s3cr3t" }}) {{ token }} }}"#
        ),
        None,
    )
    .await;
    assert_no_errors(&login);
    let token = login["data"]["login"]["token"]
        .as_str()
        .unwrap()
        .to_string();
    ctx.app
        .identify_websocket_token_caller(&token, true)
        .await
        .unwrap()
        .user
}

/// Link `user` to `subject` the way the profile page does: a ticket, the
/// provider, then the code back from the same signed-in user.
async fn link(ctx: &TestContext, idp: &Idp, user: &scryer_domain::User, subject: &str) {
    let ticket = ctx.app.start_oidc_link(user).await.unwrap();
    let back = callback(ctx, idp, OidcStartRequest::Ticket { ticket }, subject, None).await;
    let code = back.get("oidc_link").expect("link code").to_string();
    ctx.app.complete_oidc_link(user, &code).await.unwrap();
}

#[tokio::test]
async fn a_sign_in_code_works_only_in_the_browser_that_finished_signing_in() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    set_up(&ctx, &idp, false, "").await;

    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    let binding = back.binding.clone().expect("binding cookie");
    assert_ne!(binding, back.code());
    let without = complete_sign_in(&ctx, &back.code(), None, None).await;
    assert_eq!(
        reason_of(&without),
        Some(refusal::OidcRefusal::SignInOtherBrowser.code()),
        "{without}"
    );

    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    let other = complete_sign_in(&ctx, &back.code(), Some(&binding), None).await;
    assert_eq!(
        reason_of(&other),
        Some(refusal::OidcRefusal::SignInOtherBrowser.code()),
        "{other}"
    );

    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    let signed_in = complete_sign_in(&ctx, &back.code(), back.binding.as_deref(), None).await;
    assert_no_errors(&signed_in);
}

#[tokio::test]
async fn linking_is_written_only_for_the_user_who_started_it() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, viewers) = set_up(&ctx, &idp, false, "").await;
    let starter = local_session_user(&ctx, &admin, "linker-a").await;
    let other = local_session_user(&ctx, &admin, "linker-b").await;

    // The callback writes nothing: it hands a code to the profile page.
    let ticket = ctx.app.start_oidc_link(&starter).await.unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        "subject-0005",
        None,
    )
    .await;
    assert_eq!(back.path, "/settings/profile");
    assert!(back.binding.is_none());
    let code = back.get("oidc_link").expect("link code").to_string();
    assert!(oidc_links(&ctx, &admin, &starter.id).await.is_empty());

    // Someone else who opens the address cannot finish it, and nothing is
    // linked to either account; the code is used up.
    let refused = ctx.app.complete_oidc_link(&other, &code).await.unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::CodeInvalid.code())
    );
    assert!(oidc_links(&ctx, &admin, &starter.id).await.is_empty());
    assert!(oidc_links(&ctx, &admin, &other.id).await.is_empty());
    let reused = ctx
        .app
        .complete_oidc_link(&starter, &code)
        .await
        .unwrap_err();
    assert_eq!(
        reused.reason(),
        Some(refusal::OidcRefusal::CodeInvalid.code())
    );

    // The user who started it links, and signs in through the provider.
    link(&ctx, &idp, &starter, "subject-0005").await;
    let links = oidc_links(&ctx, &admin, &starter.id).await;
    assert_eq!(links.len(), 1);
    let signed_in = signed_in_user(&ctx, &idp, "subject-0005", Some(json!([PROVIDER_GROUP]))).await;
    assert_eq!(signed_in.id, starter.id);
    assert!(is_member(&ctx, &viewers, &starter.id).await);

    // Unlinking removes the memberships the provider set with the link.
    ctx.app
        .unlink_external_account(&starter, &links[0])
        .await
        .unwrap();
    assert!(oidc_links(&ctx, &admin, &starter.id).await.is_empty());
    assert!(!is_member(&ctx, &viewers, &starter.id).await);
}

#[tokio::test]
async fn a_claim_link_is_used_up_only_by_a_successful_link_and_expires() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let taken = signed_in_user(&ctx, &idp, SUBJECT, Some(json!([]))).await;
    let claimer = create_local_user(&ctx, &admin, "claimer-two").await;
    let claim_token = |url: &str| {
        url.strip_prefix("https://scryer.example.test/login#oidc_claim=")
            .unwrap_or_else(|| panic!("{url}"))
            .to_string()
    };
    let url = exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ createOidcClaimLink(userId: "{}") {{ url }} }}"#,
            claimer.id
        ),
    )
    .await["createOidcClaimLink"]["url"]
        .as_str()
        .unwrap()
        .to_string();
    let token = claim_token(&url);

    // A link that fails leaves the claim link usable.
    let ticket = ctx.app.start_oidc_claim(&token).await.unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        SUBJECT,
        None,
    )
    .await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::IdentityAlreadyLinked.code())
    );
    assert!(oidc_links(&ctx, &admin, &claimer.id).await.is_empty());
    assert_eq!(oidc_links(&ctx, &admin, &taken.id).await.len(), 1);

    let ticket = ctx.app.start_oidc_claim(&token).await.unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        "subject-0006",
        None,
    )
    .await;
    let signed_in = ctx
        .app
        .complete_oidc_sign_in(&back.code(), back.binding.as_deref())
        .await
        .unwrap();
    assert_eq!(signed_in.user.id, claimer.id);
    let used = ctx.app.start_oidc_claim(&token).await.unwrap_err();
    assert_eq!(
        used.reason(),
        Some(refusal::OidcRefusal::ClaimLinkInvalid.code())
    );

    // An expired link and an unknown token are refused the same way.
    let late = create_local_user(&ctx, &admin, "claimer-three").await;
    let url = exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ createOidcClaimLink(userId: "{}") {{ url }} }}"#,
            late.id
        ),
    )
    .await["createOidcClaimLink"]["url"]
        .as_str()
        .unwrap()
        .to_string();
    let expired = sqlx::query("UPDATE oidc_claim_links SET expires_at = ? WHERE user_id = ?")
        .bind("2000-01-01T00:00:00+00:00")
        .bind(&late.id)
        .execute(ctx.db.pool())
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(expired, 1);
    let refused = ctx
        .app
        .start_oidc_claim(&claim_token(&url))
        .await
        .unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::ClaimLinkInvalid.code())
    );
    let unknown = ctx
        .app
        .start_oidc_claim("not-a-claim-token")
        .await
        .unwrap_err();
    assert_eq!(
        unknown.reason(),
        Some(refusal::OidcRefusal::ClaimLinkInvalid.code())
    );
}

#[tokio::test]
async fn single_sign_on_does_not_ask_to_replace_a_temporary_password() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    // An administrator made this account with a password of their choosing,
    // which whoever signs in with it must replace.
    let claimer = create_local_user(&ctx, &admin, "temporary-password").await;
    assert!(claimer.password_change_required);
    let url = exec(
        &ctx,
        &admin,
        format!(
            r#"mutation {{ createOidcClaimLink(userId: "{}") {{ url }} }}"#,
            claimer.id
        ),
    )
    .await["createOidcClaimLink"]["url"]
        .as_str()
        .unwrap()
        .to_string();
    let token = url
        .strip_prefix("https://scryer.example.test/login#oidc_claim=")
        .unwrap_or_else(|| panic!("{url}"));
    let ticket = ctx.app.start_oidc_claim(token).await.unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        "subject-0009",
        None,
    )
    .await;

    // Signing in at the provider never typed that password: the session is
    // a full one, and the password still waits to be replaced.
    let request = graphql_turbo::Request::new(format!(
        r#"mutation {{ completeOidcSignIn(input: {{ code: "{}" }}) {{ token passwordChangeRequired }} }}"#,
        back.code()
    ))
    .data(scryer_interface::context::RequestOidcCodeBinding(
        back.binding.clone(),
    ));
    let login = serde_json::to_value(ctx.schema.execute(request).await).unwrap();
    assert_no_errors(&login);
    let payload = &login["data"]["completeOidcSignIn"];
    assert_eq!(payload["passwordChangeRequired"], json!(false), "{login}");
    let caller = ctx
        .app
        .identify_websocket_token_caller(payload["token"].as_str().unwrap(), true)
        .await
        .unwrap();
    assert_eq!(caller.user.id, claimer.id);
    let stored = ctx
        .app
        .get_user(&admin, &claimer.id)
        .await
        .unwrap()
        .expect("user");
    assert!(stored.password_change_required);
}

#[tokio::test]
async fn confirming_with_the_provider_never_replaces_a_second_factor() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let person = signed_in_user(&ctx, &idp, SUBJECT, None).await;
    let other = signed_in_user(&ctx, &idp, "subject-0007", None).await;
    let return_to = "/settings/security?tab=keys";

    // An ordinary sign-in confirms nothing.
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::SignIn { return_to: None },
        SUBJECT,
        None,
    )
    .await;
    let ordinary = ctx
        .app
        .complete_oidc_sign_in(&back.code(), back.binding.as_deref())
        .await
        .unwrap();
    assert_eq!(ordinary.confirmed_until, None);

    // Success: a confirmation is a sign-in of its own, so it still works
    // when the provider's logout for its old session ends this user's
    // sessions before the browser is back. The session it starts carries
    // the confirmation and opens the page that asked.
    assert!(ctx.app.oidc_step_up_offered(&person).await.unwrap());
    let ticket = ctx
        .app
        .start_oidc_step_up(&person, Some(return_to))
        .await
        .unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        SUBJECT,
        None,
    )
    .await;
    assert_eq!(back.path, "/login");
    assert_eq!(back.get("return_to"), Some(return_to));
    assert_eq!(back.get("oidc_step_up"), None);
    ctx.app
        .oidc_back_channel_logout(&idp.logout_token("step-up-logout"))
        .await
        .unwrap();
    let confirmed = ctx
        .app
        .complete_oidc_sign_in(&back.code(), back.binding.as_deref())
        .await
        .unwrap();
    assert_eq!(confirmed.user.id, person.id);
    assert!(confirmed.confirmed_until.is_some());

    // Another browser cannot use the code, and the refusal uses it up.
    let ticket = ctx
        .app
        .start_oidc_step_up(&person, Some(return_to))
        .await
        .unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        SUBJECT,
        None,
    )
    .await;
    let refused = ctx
        .app
        .complete_oidc_sign_in(&back.code(), Some("another-browser"))
        .await
        .unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::SignInOtherBrowser.code())
    );
    let used = ctx
        .app
        .complete_oidc_sign_in(&back.code(), back.binding.as_deref())
        .await
        .unwrap_err();
    assert_eq!(
        used.reason(),
        Some(refusal::OidcRefusal::CodeInvalid.code())
    );

    // Confirming as someone else at the provider is refused, and the
    // refusal joins the page's own query.
    let ticket = ctx
        .app
        .start_oidc_step_up(&person, Some(return_to))
        .await
        .unwrap();
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        "subject-0007",
        None,
    )
    .await;
    assert_eq!(back.path, return_to);
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::StepUpSubjectMismatch.code())
    );

    // A passkey takes over from the provider.
    seed_test_passkey(&ctx, &other.id, "oidc-step-up-passkey").await;
    let refused = ctx.app.start_oidc_step_up(&other, None).await.unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::StepUpNotAllowed.code())
    );
    assert!(!ctx.app.oidc_step_up_offered(&other).await.unwrap());

    // So does an authenticator, also one enrolled while a confirmation was
    // already under way.
    let ticket = ctx
        .app
        .start_oidc_step_up(&person, Some(return_to))
        .await
        .unwrap();
    enroll_totp_for_test(&ctx, &person).await;
    let back = callback(
        &ctx,
        &idp,
        OidcStartRequest::Ticket { ticket },
        SUBJECT,
        None,
    )
    .await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::StepUpNotAllowed.code())
    );
    let refused = ctx.app.start_oidc_step_up(&person, None).await.unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::StepUpNotAllowed.code())
    );
    assert!(!ctx.app.oidc_step_up_offered(&person).await.unwrap());

    // And the provider's settings can ask for Scryer's own factor.
    let plain = signed_in_user(&ctx, &idp, "subject-0008", None).await;
    ctx.app.start_oidc_step_up(&plain, None).await.unwrap();
    exec(
        &ctx,
        &admin,
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(&idp.issuer, true, "")
        ),
    )
    .await;
    let refused = ctx.app.start_oidc_step_up(&plain, None).await.unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::StepUpNotAllowed.code())
    );
    assert!(!ctx.app.oidc_step_up_offered(&plain).await.unwrap());
}

#[tokio::test]
async fn sign_in_refusals_and_group_claims() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (_, viewers) = set_up(&ctx, &idp, false, r#", requiredGroup: "scryer-allowed""#).await;

    // The required group must be in the claim.
    let back = sign_in_as(&ctx, &idp, SUBJECT, Some(json!([PROVIDER_GROUP]))).await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::RequiredGroupMissing.code())
    );
    assert!(back.get("oidc_code").is_none());
    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::RequiredGroupMissing.code())
    );

    let person = signed_in_user(
        &ctx,
        &idp,
        SUBJECT,
        Some(json!(["scryer-allowed", PROVIDER_GROUP])),
    )
    .await;
    assert!(is_member(&ctx, &viewers, &person.id).await);

    // Too many groups refuses the sign-in and changes nothing.
    // One more than the 16,384 groups a claim may carry.
    let many: Vec<String> = (0..=16_384).map(|index| format!("g{index}")).collect();
    let back = sign_in_as(&ctx, &idp, SUBJECT, Some(json!(many))).await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::GroupsClaimTooMany.code())
    );
    assert!(is_member(&ctx, &viewers, &person.id).await);

    // A claim that is not a list of strings counts as missing, so the
    // required group is not there either.
    let back = sign_in_as(&ctx, &idp, SUBJECT, Some(json!({"scryer-allowed": true}))).await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::RequiredGroupMissing.code())
    );
    assert!(is_member(&ctx, &viewers, &person.id).await);

    // A disabled Scryer user cannot sign in through the provider.
    sqlx::query("UPDATE users SET status = 'disabled' WHERE id = ?")
        .bind(&person.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    let back = sign_in_as(
        &ctx,
        &idp,
        SUBJECT,
        Some(json!(["scryer-allowed", PROVIDER_GROUP])),
    )
    .await;
    assert_eq!(
        back.get("oidc_error"),
        Some(refusal::OidcRefusal::AccountDisabled.code())
    );
}

#[tokio::test]
async fn a_malformed_groups_claim_keeps_memberships() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (_, viewers) = set_up(&ctx, &idp, false, "").await;
    let person = signed_in_user(&ctx, &idp, SUBJECT, Some(json!([PROVIDER_GROUP]))).await;
    signed_in_user(&ctx, &idp, SUBJECT, Some(json!([PROVIDER_GROUP, 7]))).await;
    assert!(is_member(&ctx, &viewers, &person.id).await);
}

#[tokio::test]
async fn a_provider_user_with_a_taken_name_gets_their_own_account() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let local = create_local_user(&ctx, &admin, "synthetic").await;
    let first = signed_in_user(&ctx, &idp, SUBJECT, None).await;
    let second = signed_in_user(&ctx, &idp, "subject-0009", None).await;
    assert_ne!(first.id, local.id);
    assert_ne!(second.id, local.id);
    assert_ne!(second.id, first.id);
    assert_ne!(first.username, "synthetic");
    assert_ne!(second.username, first.username);
    assert!(oidc_links(&ctx, &admin, &local.id).await.is_empty());
}

#[tokio::test]
async fn require_second_factor_stops_at_the_code_prompt() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let person = signed_in_user(&ctx, &idp, SUBJECT, None).await;
    let (_, recovery_code) = enroll_totp_for_test_credentials(&ctx, &person).await;
    exec(
        &ctx,
        &admin,
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(&idp.issuer, true, "")
        ),
    )
    .await;

    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    let prompt = complete_sign_in(&ctx, &back.code(), back.binding.as_deref(), None).await;
    assert_eq!(
        prompt["errors"][0]["extensions"]["code"].as_str(),
        Some("MFA_STEP_UP_REQUIRED"),
        "{prompt}"
    );
    assert_eq!(
        prompt["errors"][0]["extensions"]["hasTotp"], true,
        "{prompt}"
    );
    assert!(prompt["data"]["completeOidcSignIn"].is_null(), "{prompt}");

    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    let signed_in = complete_sign_in(
        &ctx,
        &back.code(),
        back.binding.as_deref(),
        Some(&recovery_code),
    )
    .await;
    assert_no_errors(&signed_in);
    assert_eq!(
        signed_in["data"]["completeOidcSignIn"]["user"]["id"],
        person.id.as_str()
    );
}

/// Signing in at the provider alone changes nobody's groups. A person who
/// owes a second factor gets what the provider asks for, and loses what it
/// takes away, only once the factor has passed.
#[tokio::test]
async fn provider_groups_wait_for_the_second_factor() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (_, viewers) = set_up(&ctx, &idp, false, "").await;
    let person = signed_in_user(&ctx, &idp, SUBJECT, None).await;
    let (totp_code, recovery_code) = enroll_totp_for_test_credentials(&ctx, &person).await;
    assert!(!is_member(&ctx, &viewers, &person.id).await);

    // The callback and the prompt write nothing.
    let back = sign_in_as(&ctx, &idp, SUBJECT, Some(json!([PROVIDER_GROUP]))).await;
    assert!(!is_member(&ctx, &viewers, &person.id).await);
    let prompt = complete_sign_in(&ctx, &back.code(), back.binding.as_deref(), None).await;
    let extensions = &prompt["errors"][0]["extensions"];
    assert_eq!(
        extensions["code"].as_str(),
        Some("MFA_STEP_UP_REQUIRED"),
        "{prompt}"
    );
    assert!(!is_member(&ctx, &viewers, &person.id).await);

    // Answering the prompt lets the sign-in through, and the group with it.
    let challenge = extensions["loginChallengeId"].as_str().unwrap();
    ctx.app
        .complete_login_verification_totp(challenge, &recovery_code)
        .await
        .expect("second factor");
    assert!(is_member(&ctx, &viewers, &person.id).await);

    // Losing the group waits the same way, and a later sign-in that says
    // nothing about groups drops what the earlier one asked for.
    sign_in_as(&ctx, &idp, SUBJECT, Some(json!([]))).await;
    assert!(is_member(&ctx, &viewers, &person.id).await);
    let back = sign_in_as(&ctx, &idp, SUBJECT, None).await;
    let prompt = complete_sign_in(&ctx, &back.code(), back.binding.as_deref(), None).await;
    let challenge = prompt["errors"][0]["extensions"]["loginChallengeId"]
        .as_str()
        .unwrap();
    ctx.app
        .complete_login_verification_totp(challenge, &totp_code)
        .await
        .expect("second factor");
    assert!(is_member(&ctx, &viewers, &person.id).await);
}

/// A second issuer the test provider also answers for.
async fn other_issuer(idp: &Idp) -> String {
    let issuer = format!("{}/other/", idp.server.uri());
    Mock::given(method("GET"))
        .and(path("/other/.well-known/openid-configuration"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({
            "issuer": issuer,
            "authorization_endpoint": format!("{}/authorize", idp.server.uri()),
            "token_endpoint": format!("{}/token", idp.server.uri()),
            "jwks_uri": format!("{}/jwks", idp.server.uri()),
            "response_types_supported": ["code"],
            "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["ES256"],
        })))
        .mount(&idp.server)
        .await;
    issuer
}

#[tokio::test]
async fn the_administrator_guard_holds_sign_in_unlink_and_issuer_changes() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let admins = create_group(&ctx, &admin, "Admins", ADMIN_GROUP).await;
    let full = scryer_domain::UserAuthorization::full_admin().app;
    set_app_mask(&ctx, "group_id", &admins, full).await;

    // A password user, linked, who is an administrator only through the
    // provider's group.
    let person = local_session_user(&ctx, &admin, "provider-admin").await;
    link(&ctx, &idp, &person, "subject-0010").await;
    let signed_in = signed_in_user(&ctx, &idp, "subject-0010", Some(json!([ADMIN_GROUP]))).await;
    assert_eq!(signed_in.id, person.id);
    assert!(is_member(&ctx, &admins, &person.id).await);
    set_app_mask(
        &ctx,
        "user_id",
        &admin.id,
        scryer_domain::AppPermissionMask::from_permissions([
            scryer_domain::AppPermission::ManageUsers,
            scryer_domain::AppPermission::ManagePermissions,
        ]),
    )
    .await;

    // Losing the group at the provider would leave no administrator: the
    // sign-in goes on and the membership stays.
    signed_in_user(&ctx, &idp, "subject-0010", Some(json!([]))).await;
    assert!(is_member(&ctx, &admins, &person.id).await);

    // Unlinking would take the membership with it, so it is refused.
    let links = oidc_links(&ctx, &admin, &person.id).await;
    assert_eq!(links.len(), 1);
    // The one asking still holds the permissions their request came with;
    // with less than the account they act on, that is refused first.
    let refused = ctx
        .app
        .unlink_external_account(&admin, &links[0])
        .await
        .unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(scryer_application::SecurityReason::TargetOutranksActor.code())
    );
    let mut still_admin = admin.clone();
    still_admin.authorization = scryer_domain::UserAuthorization::full_admin();
    let refused = ctx
        .app
        .unlink_external_account(&still_admin, &links[0])
        .await
        .unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(scryer_application::identity::refusal::GroupRefusal::LastAdministrator.code())
    );
    assert_eq!(oidc_links(&ctx, &admin, &person.id).await.len(), 1);
    assert!(is_member(&ctx, &admins, &person.id).await);

    // So is a new issuer, which removes every link and provider membership.
    let other_issuer = other_issuer(&idp).await;
    let count = exec(
        &ctx,
        &admin,
        "query { oidcSettings { linkedAccountCount } }".into(),
    )
    .await;
    assert_eq!(count["oidcSettings"]["linkedAccountCount"], 1);
    let save_other = format!(
        "mutation {{ saveOidcProvider(input: {}) {{ issuer }} }}",
        provider_input(&other_issuer, false, "")
    );
    let refused = schema_exec(&ctx, &save_other, Some(admin.clone())).await;
    assert_eq!(
        reason_of(&refused),
        Some(scryer_application::SecurityReason::GrantExceedsActor.code()),
        "{refused}"
    );
    let refused = schema_exec(&ctx, &save_other, Some(still_admin)).await;
    assert_eq!(
        reason_of(&refused),
        Some(scryer_application::identity::refusal::GroupRefusal::LastAdministrator.code()),
        "{refused}"
    );
    assert_eq!(oidc_links(&ctx, &admin, &person.id).await.len(), 1);
    let unchanged = exec(
        &ctx,
        &admin,
        "query { oidcSettings { provider { issuer } } }".into(),
    )
    .await;
    assert_eq!(
        unchanged["oidcSettings"]["provider"]["issuer"],
        idp.issuer.as_str()
    );

    // With another administrator, the new issuer is saved and the old
    // issuer's people are unlinked.
    set_app_mask(&ctx, "user_id", &admin.id, full).await;
    exec(&ctx, &admin, save_other).await;
    assert!(oidc_links(&ctx, &admin, &person.id).await.is_empty());
    assert!(!is_member(&ctx, &admins, &person.id).await);
    let count = exec(
        &ctx,
        &admin,
        "query { oidcSettings { linkedAccountCount } }".into(),
    )
    .await;
    assert_eq!(count["oidcSettings"]["linkedAccountCount"], 0);
}

/// A code works only while the identity is still linked, the provider's
/// settings are the ones it was made under, and the user's sessions have
/// not been ended since. An untouched one signs in.
#[tokio::test]
async fn a_sign_in_code_ends_with_what_it_was_made_under() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let person = local_session_user(&ctx, &admin, "code-holder").await;
    let subject = SUBJECT;
    link(&ctx, &idp, &person, subject).await;
    let redeem = async |back: &Callback| {
        ctx.app
            .complete_oidc_sign_in(&back.code(), back.binding.as_deref())
            .await
    };
    let refused = async |back: &Callback, why: &str| {
        let error = redeem(back).await.err().unwrap_or_else(|| panic!("{why}"));
        assert_eq!(
            error.reason(),
            Some(refusal::OidcRefusal::CodeInvalid.code()),
            "{why}"
        );
    };

    let untouched = sign_in_as(&ctx, &idp, subject, None).await;
    assert_eq!(redeem(&untouched).await.unwrap().user.id, person.id);

    // The user's sessions are ended.
    let held = sign_in_as(&ctx, &idp, subject, None).await;
    ctx.app
        .oidc_back_channel_logout(&idp.logout_token("held-code-logout"))
        .await
        .unwrap();
    refused(&held, "sessions ended").await;

    // The provider's settings change, here to ask for a second factor.
    let held = sign_in_as(&ctx, &idp, subject, None).await;
    exec(
        &ctx,
        &admin,
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(&idp.issuer, true, "")
        ),
    )
    .await;
    refused(&held, "provider changed").await;

    // The identity is unlinked; then linked to someone else. The session
    // version is put back so that only the link is missing.
    let held = sign_in_as(&ctx, &idp, subject, None).await;
    let held_for_other = sign_in_as(&ctx, &idp, subject, None).await;
    let version: Option<String> =
        sqlx::query_scalar("SELECT auth_session_version FROM users WHERE id = ?")
            .bind(&person.id)
            .fetch_one(ctx.db.pool())
            .await
            .unwrap();
    let links = oidc_links(&ctx, &admin, &person.id).await;
    ctx.app
        .unlink_external_account(&admin, &links[0])
        .await
        .unwrap();
    sqlx::query("UPDATE users SET auth_session_version = ? WHERE id = ?")
        .bind(&version)
        .bind(&person.id)
        .execute(ctx.db.pool())
        .await
        .unwrap();
    ctx.app.forget_loaded_accounts();
    refused(&held, "unlinked").await;
    let other = local_session_user(&ctx, &admin, "new-holder").await;
    link(&ctx, &idp, &other, subject).await;
    refused(&held_for_other, "linked to someone else").await;
}

/// A confirmation outlives the ending of the user's sessions, but not its
/// link.
#[tokio::test]
async fn a_confirmation_code_ends_with_its_link() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let person = signed_in_user(&ctx, &idp, SUBJECT, None).await;
    let ticket = ctx.app.start_oidc_step_up(&person, None).await.unwrap();
    let request = OidcStartRequest::Ticket { ticket };
    let back = callback(&ctx, &idp, request, SUBJECT, None).await;
    let removed = sqlx::query("DELETE FROM user_external_accounts WHERE user_id = ?")
        .bind(&person.id)
        .execute(ctx.db.pool())
        .await
        .unwrap()
        .rows_affected();
    assert_eq!(removed, 1);
    let refused = ctx
        .app
        .complete_oidc_sign_in(&back.code(), back.binding.as_deref())
        .await
        .unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(refusal::OidcRefusal::CodeInvalid.code())
    );
    assert!(oidc_links(&ctx, &admin, &person.id).await.is_empty());
}

/// Someone managing users makes claim links and removes links only for
/// accounts holding no more than they do, and nobody's settings lead people
/// into a group that carries more than the person saving them holds.
#[tokio::test]
async fn single_sign_on_administration_stays_within_the_callers_permissions() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let outranks = Some(scryer_application::SecurityReason::TargetOutranksActor.code());
    let exceeds = Some(scryer_application::SecurityReason::GrantExceedsActor.code());
    let claim = |user: &scryer_domain::User| {
        format!(
            r#"mutation {{ createOidcClaimLink(userId: "{}") {{ url }} }}"#,
            user.id
        )
    };

    let above = local_session_user(&ctx, &admin, "above").await;
    link(&ctx, &idp, &above, "subject-0012").await;
    let below = local_session_user(&ctx, &admin, "below").await;
    link(&ctx, &idp, &below, "subject-0013").await;
    let unlinked = create_local_user(&ctx, &admin, "unlinked").await;
    let unlinked_above = create_local_user(&ctx, &admin, "unlinked-above").await;
    let full = scryer_domain::UserAuthorization::full_admin().app;
    ctx.store_app_permissions(&above.id, full).await;
    ctx.store_app_permissions(&unlinked_above.id, full).await;

    let manager = manage_users_actor("manager");
    let refused = schema_exec(&ctx, &claim(&unlinked_above), Some(manager.clone())).await;
    assert_eq!(reason_of(&refused), outranks, "{refused}");
    exec(&ctx, &manager, claim(&unlinked)).await;
    exec(&ctx, &admin, claim(&unlinked_above)).await;

    let link_of =
        async |user: &scryer_domain::User| oidc_links(&ctx, &admin, &user.id).await.remove(0);
    let above_link = link_of(&above).await;
    let refused = ctx
        .app
        .unlink_external_account(&manager, &above_link)
        .await
        .unwrap_err();
    assert_eq!(refused.reason(), outranks);
    assert_eq!(link_of(&above).await, above_link);
    ctx.app
        .unlink_external_account(&manager, &link_of(&below).await)
        .await
        .unwrap();
    ctx.app
        .unlink_external_account(&admin, &above_link)
        .await
        .unwrap();

    // Groups the provider's settings lead to.
    let admins = create_group(&ctx, &admin, "Admins", ADMIN_GROUP).await;
    set_app_mask(&ctx, "group_id", &admins, full).await;
    let mut editor = manage_users_actor("editor");
    editor.authorization.app = scryer_domain::AppPermissionMask::from_permissions([
        scryer_domain::AppPermission::ManageUsers,
        scryer_domain::AppPermission::ManagePermissions,
        scryer_domain::AppPermission::ManageSystemSettings,
    ]);
    let save = |extra: &str| {
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(&idp.issuer, false, extra)
        )
    };
    let starting = format!(r#", startingGroupIds: ["{admins}"]"#);
    let refused = schema_exec(&ctx, &save(&starting), Some(editor.clone())).await;
    assert_eq!(reason_of(&refused), exceeds, "{refused}");
    // The mapping an administrator made stays when the editor saves the rest.
    exec(&ctx, &editor, save("")).await;
    exec(&ctx, &admin, save(&starting)).await;
    exec(&ctx, &editor, save(&starting)).await;
}

/// Someone who may edit users and permissions, holding every library
/// permission as an account loaded with these does, and nothing else.
fn provider_editor() -> scryer_domain::User {
    let mut editor = manage_users_actor("editor");
    editor.authorization.app = scryer_domain::AppPermissionMask::from_permissions([
        scryer_domain::AppPermission::ManageUsers,
        scryer_domain::AppPermission::ManagePermissions,
    ]);
    editor.authorization.default_library =
        scryer_domain::UserAuthorization::full_admin().default_library;
    editor
}

fn mapping_mutation(name: &str, provider_group: &str, group: &str) -> String {
    format!(
        r#"mutation {{ {name}(input: {{
            providerGroup: "{provider_group}", groupId: "{group}"
        }}) {{ id }} }}"#
    )
}

/// The provider's issuer and mappings as stored.
async fn stored_provider(ctx: &TestContext) -> Option<(String, Vec<(String, String)>)> {
    let issuer: Option<String> = sqlx::query_scalar("SELECT issuer FROM oidc_providers")
        .fetch_optional(ctx.db.pool())
        .await
        .unwrap();
    let mappings = sqlx::query_as(
        "SELECT provider_group, group_id FROM oidc_group_mappings ORDER BY provider_group, group_id",
    )
    .fetch_all(ctx.db.pool())
    .await
    .unwrap();
    issuer.map(|issuer| (issuer, mappings))
}

/// Removing a mapping takes memberships away; changing the issuer and
/// removing the provider take the links away too. A person without every
/// permission may do so only while they hold everything the people losing
/// one hold.
#[tokio::test]
async fn provider_changes_that_remove_ties_need_everything_their_holders_hold() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, viewers) = set_up(&ctx, &idp, false, "").await;
    let editor = provider_editor();
    let outranks = Some(scryer_application::SecurityReason::TargetOutranksActor.code());

    let above = local_session_user(&ctx, &admin, "above").await;
    link(&ctx, &idp, &above, "subject-0020").await;
    signed_in_user(&ctx, &idp, "subject-0020", Some(json!([PROVIDER_GROUP]))).await;
    assert!(is_member(&ctx, &viewers, &above.id).await);
    let full = scryer_domain::UserAuthorization::full_admin().app;
    ctx.store_app_permissions(&above.id, full).await;
    let links = oidc_links(&ctx, &admin, &above.id).await;
    assert_eq!(links.len(), 1);

    let other_issuer = other_issuer(&idp).await;
    let remove_mapping = mapping_mutation("removeOidcGroupMapping", PROVIDER_GROUP, &viewers);
    let change_issuer = format!(
        "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
        provider_input(&other_issuer, false, "")
    );
    let delete_provider = "mutation { deleteOidcProvider }".to_string();

    let before = stored_provider(&ctx).await;
    assert_eq!(
        before,
        Some((
            idp.issuer.clone(),
            vec![(PROVIDER_GROUP.to_string(), viewers.clone())]
        ))
    );
    for change in [&remove_mapping, &change_issuer, &delete_provider] {
        let refused = schema_exec(&ctx, change, Some(editor.clone())).await;
        assert_eq!(reason_of(&refused), outranks, "{change}: {refused}");
        assert_eq!(stored_provider(&ctx).await, before, "{change}");
        assert!(is_member(&ctx, &viewers, &above.id).await, "{change}");
        assert_eq!(oidc_links(&ctx, &admin, &above.id).await, links, "{change}");
    }

    // Settings that take no membership away are saved as before, and so is
    // a mapping whose group another mapping still leads to.
    let second = mapping_mutation("addOidcGroupMapping", "scryer-viewers-2", &viewers);
    exec(&ctx, &editor, second).await;
    exec(&ctx, &editor, remove_mapping.clone()).await;
    assert!(is_member(&ctx, &viewers, &above.id).await);

    // An administrator holding everything is not held back.
    let last = mapping_mutation("removeOidcGroupMapping", "scryer-viewers-2", &viewers);
    let refused = schema_exec(&ctx, &last, Some(editor.clone())).await;
    assert_eq!(reason_of(&refused), outranks, "{refused}");
    exec(&ctx, &admin, last).await;
    assert!(!is_member(&ctx, &viewers, &above.id).await);

    // A link alone still counts: both changes would remove it.
    let unmapped = Some((idp.issuer.clone(), Vec::new()));
    let link_only = async || {
        let links = oidc_links(&ctx, &admin, &above.id).await;
        assert_eq!(links.len(), 1);
        for change in [&change_issuer, &delete_provider] {
            let refused = schema_exec(&ctx, change, Some(editor.clone())).await;
            assert_eq!(reason_of(&refused), outranks, "{change}: {refused}");
            assert_eq!(stored_provider(&ctx).await, unmapped, "{change}");
            assert_eq!(oidc_links(&ctx, &admin, &above.id).await, links, "{change}");
        }
    };
    link_only().await;

    // Settings and mappings that remove no link are saved.
    let same_issuer = format!(
        "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
        provider_input(&idp.issuer, false, r#", extraScopes: ["roles"]"#)
    );
    exec(&ctx, &editor, same_issuer.clone()).await;
    let add = mapping_mutation("addOidcGroupMapping", PROVIDER_GROUP, &viewers);
    exec(&ctx, &editor, add).await;
    exec(&ctx, &editor, remove_mapping).await;
    assert_eq!(oidc_links(&ctx, &admin, &above.id).await.len(), 1);

    // An administrator holding everything may make both changes.
    exec(&ctx, &admin, change_issuer.clone()).await;
    assert!(oidc_links(&ctx, &admin, &above.id).await.is_empty());
    exec(&ctx, &admin, same_issuer).await;
    link(&ctx, &idp, &above, "subject-0020").await;
    link_only().await;
    exec(&ctx, &admin, delete_provider.clone()).await;
    assert_eq!(stored_provider(&ctx).await, None);
    assert!(oidc_links(&ctx, &admin, &above.id).await.is_empty());
}

/// A person's own link never holds them back, even when their account holds
/// more than the request they make does.
#[tokio::test]
async fn provider_changes_may_remove_the_callers_own_link() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let own = local_session_user(&ctx, &admin, "own").await;
    link(&ctx, &idp, &own, "subject-0023").await;
    let full = scryer_domain::UserAuthorization::full_admin().app;
    ctx.store_app_permissions(&own.id, full).await;
    let mut caller = own.clone();
    caller.authorization = provider_editor().authorization;

    let other_issuer = other_issuer(&idp).await;
    let save = |issuer: &str| {
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(issuer, false, "")
        )
    };
    exec(&ctx, &caller, save(&other_issuer)).await;
    assert!(oidc_links(&ctx, &admin, &own.id).await.is_empty());

    exec(&ctx, &caller, save(&idp.issuer)).await;
    link(&ctx, &idp, &own, "subject-0023").await;
    exec(&ctx, &caller, "mutation { deleteOidcProvider }".into()).await;
    assert_eq!(stored_provider(&ctx).await, None);
    assert!(oidc_links(&ctx, &admin, &own.id).await.is_empty());
}

/// The same three changes go through when everyone losing a link or a
/// membership holds no more than the person making them.
#[tokio::test]
async fn provider_changes_reach_people_holding_no_more_than_the_caller() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, viewers) = set_up(&ctx, &idp, false, "").await;
    let editor = provider_editor();
    let person = local_session_user(&ctx, &admin, "person").await;
    let equal = local_session_user(&ctx, &admin, "equal").await;
    ctx.store_app_permissions(&equal.id, editor.authorization.app)
        .await;
    let people = [(&person, "subject-0021"), (&equal, "subject-0022")];
    let other_issuer = other_issuer(&idp).await;

    let join = async || {
        for (user, subject) in people {
            if oidc_links(&ctx, &admin, &user.id).await.is_empty() {
                link(&ctx, &idp, user, subject).await;
            }
            signed_in_user(&ctx, &idp, subject, Some(json!([PROVIDER_GROUP]))).await;
            assert!(is_member(&ctx, &viewers, &user.id).await);
        }
    };
    let nobody_left = async || {
        for (user, _) in people {
            assert!(!is_member(&ctx, &viewers, &user.id).await);
        }
    };

    join().await;
    let remove = mapping_mutation("removeOidcGroupMapping", PROVIDER_GROUP, &viewers);
    exec(&ctx, &editor, remove).await;
    nobody_left().await;

    let add = mapping_mutation("addOidcGroupMapping", PROVIDER_GROUP, &viewers);
    exec(&ctx, &editor, add.clone()).await;
    join().await;
    let save = |issuer: &str| {
        format!(
            "mutation {{ saveOidcProvider(input: {}) {{ id }} }}",
            provider_input(issuer, false, "")
        )
    };
    exec(&ctx, &editor, save(&other_issuer)).await;
    nobody_left().await;
    for (user, _) in people {
        assert!(oidc_links(&ctx, &admin, &user.id).await.is_empty());
    }

    exec(&ctx, &editor, save(&idp.issuer)).await;
    join().await;
    exec(&ctx, &editor, "mutation { deleteOidcProvider }".into()).await;
    nobody_left().await;
    for (user, _) in people {
        assert!(oidc_links(&ctx, &admin, &user.id).await.is_empty());
    }
    assert_eq!(stored_provider(&ctx).await, None);
}

/// A new mapping may lead only to a group granting nothing the person
/// saving it lacks.
#[tokio::test]
async fn a_new_mapping_leads_only_to_groups_within_the_callers_permissions() {
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let admins = create_group(&ctx, &admin, "Admins", ADMIN_GROUP).await;
    let full = scryer_domain::UserAuthorization::full_admin().app;
    set_app_mask(&ctx, "group_id", &admins, full).await;
    let before = stored_provider(&ctx).await;

    let add = mapping_mutation("addOidcGroupMapping", "another-group", &admins);
    let refused = schema_exec(&ctx, &add, Some(provider_editor())).await;
    assert_eq!(
        reason_of(&refused),
        Some(scryer_application::SecurityReason::GrantExceedsActor.code()),
        "{refused}"
    );
    assert_eq!(stored_provider(&ctx).await, before);
    exec(&ctx, &admin, add).await;
    assert_ne!(stored_provider(&ctx).await, before);
}

/// Settings that start admitting other people count every group the provider
/// leads to, the saved ones included; other edits leave those as they are.
#[tokio::test]
async fn widening_who_the_provider_admits_counts_every_group_it_leads_to() {
    #[derive(Clone)]
    struct Saved {
        name: &'static str,
        enabled: bool,
        add_new_users: bool,
        required_group: &'static str,
        groups_claim: &'static str,
        client_id: &'static str,
    }
    let ctx = TestContext::new().await;
    let idp = Idp::start().await;
    let (admin, _) = set_up(&ctx, &idp, false, "").await;
    let admins = create_group(&ctx, &admin, "Admins", ADMIN_GROUP).await;
    let full = scryer_domain::UserAuthorization::full_admin().app;
    set_app_mask(&ctx, "group_id", &admins, full).await;
    let save = |saved: &Saved| {
        let Saved {
            name,
            enabled,
            add_new_users,
            required_group,
            groups_claim,
            client_id,
        } = saved;
        format!(
            r#"mutation {{ saveOidcProvider(input: {{
                displayName: "{name}", enabled: {enabled}, issuer: "{}",
                clientId: "{client_id}", clientSecret: "client-secret-value",
                addNewUsers: {add_new_users}, requireSecondFactor: false,
                requiredGroup: "{required_group}", groupsClaim: "{groups_claim}",
                startingGroupIds: ["{admins}"]
            }}) {{ id }} }}"#,
            idp.issuer
        )
    };
    let narrow = Saved {
        name: "Provider",
        enabled: true,
        add_new_users: false,
        required_group: "staff",
        groups_claim: "groups",
        client_id: CLIENT_ID,
    };
    let off = Saved {
        enabled: false,
        ..narrow.clone()
    };
    let open = Saved {
        add_new_users: true,
        required_group: "",
        ..narrow.clone()
    };
    let editor = provider_editor();
    let exceeds = Some(scryer_application::SecurityReason::GrantExceedsActor.code());

    for (change, from, to) in [
        ("sign-in on", &off, &narrow),
        (
            "adding users on",
            &narrow,
            &Saved {
                add_new_users: true,
                ..narrow.clone()
            },
        ),
        (
            "required group cleared",
            &narrow,
            &Saved {
                required_group: "",
                ..narrow.clone()
            },
        ),
        (
            "required group changed",
            &narrow,
            &Saved {
                required_group: "everyone",
                ..narrow.clone()
            },
        ),
        (
            "groups claim changed",
            &narrow,
            &Saved {
                groups_claim: "roles",
                ..narrow.clone()
            },
        ),
        (
            "client changed",
            &narrow,
            &Saved {
                client_id: "another-client",
                ..narrow.clone()
            },
        ),
    ] {
        exec(&ctx, &admin, save(from)).await;
        let refused = schema_exec(&ctx, &save(to), Some(editor.clone())).await;
        assert_eq!(reason_of(&refused), exceeds, "{change}: {refused}");
        exec(&ctx, &admin, save(to)).await;
    }

    for (change, from, to) in [
        (
            "renamed",
            &narrow,
            &Saved {
                name: "Renamed",
                ..narrow.clone()
            },
        ),
        ("sign-in off", &narrow, &off),
        ("adding users off, a group required", &open, &narrow),
    ] {
        exec(&ctx, &admin, save(from)).await;
        let saved = schema_exec(&ctx, &save(to), Some(editor.clone())).await;
        assert!(saved["errors"].is_null(), "{change}: {saved}");
    }
}
