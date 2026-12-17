mod support;

use std::collections::HashMap;

use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use scryer_oauth::oidc::claims::{GroupsClaim, GroupsClaimName, GroupsClaimProblem};
use scryer_oauth::oidc::{OidcProvider, PendingSignIn, Prompt, SignIn, SignInOptions};
use scryer_oauth::{Endpoint, OAuthError, ProviderErrorCode};
use serde_json::{Value, json};
use support::*;
use wiremock::matchers::{body_string_contains, header, method, path};
use wiremock::{Mock, ResponseTemplate};

const ACCESS_TOKEN: &str = "access-token-0001";
const CODE: &str = "authorization-code-0001";

async fn started(provider: &OidcProvider) -> (HashMap<String, String>, PendingSignIn) {
    let start = provider
        .start_sign_in(SignInOptions::default(), now())
        .await
        .unwrap();
    let query = start.url.query_pairs().into_owned().collect();
    (query, start.pending)
}

fn callback(pending: &PendingSignIn, iss: Option<&str>) -> Vec<(String, String)> {
    let mut pairs = vec![
        ("code".to_string(), CODE.to_string()),
        ("state".to_string(), pending.state.expose().to_string()),
    ];
    if let Some(iss) = iss {
        pairs.push(("iss".into(), iss.into()));
    }
    pairs
}

async fn mount_token(idp: &Idp, body: Value) {
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&idp.server)
        .await;
}

fn token_body(id_token: &str) -> Value {
    json!({"access_token": ACCESS_TOKEN, "token_type": "Bearer", "expires_in": 300, "id_token": id_token})
}

async fn mount_userinfo(idp: &Idp, body: Value) {
    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .and(header(
            "authorization",
            format!("Bearer {ACCESS_TOKEN}").as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(body))
        .mount(&idp.server)
        .await;
}

async fn sign_in_with(
    idp: &Idp,
    key: &EcKey,
    edit: impl FnOnce(&mut serde_json::Map<String, Value>),
) -> Result<SignIn, OAuthError> {
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;
    let mut claims = idp.id_claims(pending.nonce.expose());
    edit(claims.as_object_mut().unwrap());
    mount_token(idp, token_body(&key.sign(&claims))).await;
    provider
        .finish_sign_in(&callback(&pending, None), &pending, now())
        .await
}

#[tokio::test]
async fn the_authorization_request_carries_pkce_state_nonce_and_scopes() {
    let idp = Idp::start().await;
    idp.ready(&EcKey::new("k")).await;
    let mut settings = idp.settings();
    settings.extra_scopes = vec!["offline_access".into(), "email".into()];
    let provider = OidcProvider::new(settings, http()).unwrap();
    let start = provider
        .start_sign_in(
            SignInOptions {
                prompt: Some(Prompt::Login),
                max_age: Some(0),
                min_auth_time: Some(now_secs()),
            },
            now(),
        )
        .await
        .unwrap();
    let query: HashMap<String, String> = start.url.query_pairs().into_owned().collect();
    assert_eq!(start.url.path(), "/authorize");
    assert_eq!(query["response_type"], "code");
    assert_eq!(query["client_id"], CLIENT_ID);
    assert_eq!(query["redirect_uri"], REDIRECT_URI);
    assert_eq!(query["scope"], "openid profile email groups offline_access");
    assert_eq!(query["state"], start.pending.state.expose());
    assert_eq!(query["nonce"], start.pending.nonce.expose());
    assert_eq!(query["code_challenge_method"], "S256");
    assert_eq!(
        query["code_challenge"],
        scryer_oauth::pkce::s256_challenge(start.pending.code_verifier.expose())
    );
    assert_eq!(query["prompt"], "login");
    assert_eq!(query["max_age"], "0");
    assert_eq!(start.pending.max_age, Some(0));
    assert_eq!(start.pending.min_auth_time, Some(now_secs()));
    assert_ne!(start.pending.state.expose(), start.pending.nonce.expose());
    let debug = format!("{start:?}");
    for value in [
        start.pending.state.expose(),
        start.pending.nonce.expose(),
        start.pending.code_verifier.expose(),
        query["code_challenge"].as_str(),
    ] {
        assert!(!debug.contains(value), "{debug}");
    }
    assert!(debug.contains("/authorize?<redacted>"), "{debug}");
}

#[tokio::test]
async fn a_sign_in_from_before_the_request_is_refused() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    let provider = idp.provider();
    let start = provider
        .start_sign_in(
            SignInOptions {
                prompt: Some(Prompt::Login),
                max_age: Some(0),
                min_auth_time: Some(now_secs()),
            },
            now(),
        )
        .await
        .unwrap();
    let pending = start.pending;
    let mut claims = idp.id_claims(pending.nonce.expose());
    // Within max_age and its skew allowance, but before the request.
    claims["auth_time"] = (now_secs() - 5).into();
    claims["groups"] = json!([]);
    mount_token(&idp, token_body(&key.sign(&claims))).await;
    assert_eq!(
        provider
            .finish_sign_in(&callback(&pending, None), &pending, now())
            .await
            .unwrap_err(),
        OAuthError::AuthTimeBeforeRequest
    );
}

#[tokio::test]
async fn groups_scope_is_only_asked_for_when_listed() {
    let idp = Idp::start().await;
    let mut document = idp.discovery();
    document["scopes_supported"] = json!(["openid", "profile", "email"]);
    idp.mount_discovery(document).await;
    let (query, _) = started(&idp.provider()).await;
    assert_eq!(query["scope"], "openid profile email");
}

#[tokio::test]
async fn a_full_sign_in_with_groups_from_userinfo() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;

    let id_token = key.sign(&idp.id_claims(pending.nonce.expose()));
    let basic = STANDARD.encode(format!("{CLIENT_ID}:{CLIENT_SECRET}"));
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(header("authorization", format!("Basic {basic}").as_str()))
        .and(body_string_contains("grant_type=authorization_code"))
        .and(body_string_contains(format!("code={CODE}").as_str()))
        .and(body_string_contains(
            format!("code_verifier={}", pending.code_verifier.expose()).as_str(),
        ))
        .and(body_string_contains(
            "redirect_uri=https%3A%2F%2Fscryer.example.test%2Fauth%2Foidc%2Fcallback",
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(token_body(&id_token)))
        .expect(1)
        .mount(&idp.server)
        .await;
    mount_userinfo(&idp, json!({"sub": SUBJECT, "groups": ["media", "admins"]})).await;

    let sign_in = provider
        .finish_sign_in(&callback(&pending, None), &pending, now())
        .await
        .unwrap();
    let identity = &sign_in.identity;
    assert_eq!(identity.issuer, idp.issuer);
    assert_eq!(identity.subject, SUBJECT);
    assert_eq!(identity.username.as_deref(), Some("synthetic"));
    assert_eq!(identity.name.as_deref(), Some("Synthetic Person"));
    assert_eq!(identity.email.as_deref(), Some("synthetic@example.test"));
    assert_eq!(identity.email_verified, Some(false));
    assert_eq!(
        identity.groups,
        GroupsClaim::Present {
            groups: vec!["media".into(), "admins".into()],
            skipped: 0
        }
    );
    assert!(identity.used_userinfo);
    assert_eq!(sign_in.id_token.expose(), id_token);
    assert!(!format!("{sign_in:?}").contains(&id_token));
    idp.server.verify().await;
}

#[tokio::test]
async fn client_secret_post_puts_the_credentials_in_the_body() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    let mut document = idp.discovery();
    document["token_endpoint_auth_methods_supported"] = json!(["client_secret_post"]);
    idp.mount_discovery(document).await;
    idp.mount_jwks(&[&key]).await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;
    let claims = with_groups(idp.id_claims(pending.nonce.expose()), json!([]));
    Mock::given(method("POST"))
        .and(path("/token"))
        .and(body_string_contains(
            format!("client_id={CLIENT_ID}").as_str(),
        ))
        .and(body_string_contains(
            format!("client_secret={CLIENT_SECRET}").as_str(),
        ))
        .respond_with(ResponseTemplate::new(200).set_body_json(token_body(&key.sign(&claims))))
        .expect(1)
        .mount(&idp.server)
        .await;
    provider
        .finish_sign_in(&callback(&pending, None), &pending, now())
        .await
        .unwrap();
    let requests = idp.server.received_requests().await.unwrap();
    let token_request = requests.iter().find(|r| r.url.path() == "/token").unwrap();
    assert!(!token_request.headers.contains_key("authorization"));
}

fn with_groups(mut claims: Value, groups: Value) -> Value {
    claims["groups"] = groups;
    claims
}

#[tokio::test]
async fn an_empty_groups_claim_is_present_and_userinfo_is_not_asked() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    let sign_in = sign_in_with(&idp, &key, |c| {
        c.insert("groups".into(), json!([]));
    })
    .await
    .unwrap();
    assert_eq!(
        sign_in.identity.groups,
        GroupsClaim::Present {
            groups: vec![],
            skipped: 0
        }
    );
    assert!(!sign_in.identity.used_userinfo);
    assert_eq!(idp.requests_to("/userinfo").await, 0);
}

#[tokio::test]
async fn absent_groups_stay_absent_when_userinfo_lacks_them_too() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    mount_userinfo(&idp, json!({"sub": SUBJECT})).await;
    let sign_in = sign_in_with(&idp, &key, |_| {}).await.unwrap();
    assert_eq!(sign_in.identity.groups, GroupsClaim::Absent);
    assert!(sign_in.identity.used_userinfo);
}

#[tokio::test]
async fn malformed_groups_claims_are_reported_not_fatal() {
    let cases = [
        (
            json!("admins"),
            "scryer_groups",
            GroupsClaimProblem::SingleStringNotAllowed,
        ),
        (
            json!({"admins": true}),
            "groups",
            GroupsClaimProblem::NotAList,
        ),
        (
            json!(["admins", 3]),
            "groups",
            GroupsClaimProblem::EntryNotAString,
        ),
    ];
    for (value, claim, problem) in cases {
        let idp = Idp::start().await;
        let key = EcKey::new("k");
        idp.ready(&key).await;
        let mut settings = idp.settings();
        settings.groups_claim = GroupsClaimName::new(claim).unwrap();
        let provider = OidcProvider::new(settings, http()).unwrap();
        let (_, pending) = started(&provider).await;
        let mut claims = idp.id_claims(pending.nonce.expose());
        claims[claim] = value;
        mount_token(&idp, token_body(&key.sign(&claims))).await;
        let sign_in = provider
            .finish_sign_in(&callback(&pending, None), &pending, now())
            .await
            .unwrap();
        assert_eq!(sign_in.identity.groups, GroupsClaim::Malformed(problem));
        assert_eq!(idp.requests_to("/userinfo").await, 0, "{claim}");
    }
}

#[tokio::test]
async fn unusable_group_entries_are_skipped_and_an_oversized_list_is_reported() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    let long = "x".repeat(513);
    let sign_in = sign_in_with(&idp, &key, |c| {
        c.insert("groups".into(), json!(["admins", "", long]));
    })
    .await
    .unwrap();
    assert_eq!(
        sign_in.identity.groups,
        GroupsClaim::Present {
            groups: vec!["admins".into()],
            skipped: 2
        }
    );

    let too_many: Vec<String> = (0..=scryer_oauth::oidc::claims::MAX_GROUPS)
        .map(|i| format!("g{i}"))
        .collect();
    let other = Idp::start().await;
    other.ready(&key).await;
    let sign_in = sign_in_with(&other, &key, |c| {
        c.insert("groups".into(), json!(too_many));
    })
    .await
    .unwrap();
    assert_eq!(
        sign_in.identity.groups,
        GroupsClaim::TooMany {
            count: scryer_oauth::oidc::claims::MAX_GROUPS + 1
        }
    );
    assert_eq!(other.requests_to("/userinfo").await, 0);
}

#[tokio::test]
async fn userinfo_for_another_subject_is_refused() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    mount_userinfo(&idp, json!({"sub": "someone-else", "groups": ["admins"]})).await;
    assert_eq!(
        sign_in_with(&idp, &key, |_| {}).await.unwrap_err(),
        OAuthError::UserInfoSubjectMismatch
    );
}

#[tokio::test]
async fn userinfo_without_sub_is_refused() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    mount_userinfo(&idp, json!({"groups": ["admins"]})).await;
    assert_eq!(
        sign_in_with(&idp, &key, |_| {}).await.unwrap_err(),
        OAuthError::UserInfoSubjectMismatch
    );
}

#[tokio::test]
async fn a_signed_userinfo_answer_is_refused() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .respond_with(ResponseTemplate::new(200).set_body_raw("a.b.c", "application/jwt"))
        .mount(&idp.server)
        .await;
    assert_eq!(
        sign_in_with(&idp, &key, |_| {}).await.unwrap_err(),
        OAuthError::UserInfoFormatUnsupported
    );
}

#[tokio::test]
async fn oversized_token_and_userinfo_answers_are_refused() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    Mock::given(method("GET"))
        .and(path("/userinfo"))
        .respond_with(ResponseTemplate::new(200).set_body_string(" ".repeat(2 * 1024 * 1024 + 1)))
        .mount(&idp.server)
        .await;
    assert_eq!(
        sign_in_with(&idp, &key, |_| {}).await.unwrap_err(),
        OAuthError::ResponseTooLarge {
            endpoint: Endpoint::UserInfo,
            limit: scryer_oauth::oidc::USERINFO_LIMIT
        }
    );

    let other = Idp::start().await;
    other.ready(&key).await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(200).set_body_string(" ".repeat(2 * 1024 * 1024 + 1)))
        .mount(&other.server)
        .await;
    let provider = other.provider();
    let (_, pending) = started(&provider).await;
    assert_eq!(
        provider
            .finish_sign_in(&callback(&pending, None), &pending, now())
            .await
            .unwrap_err(),
        OAuthError::ResponseTooLarge {
            endpoint: Endpoint::Token,
            limit: scryer_oauth::client::TOKEN_RESPONSE_LIMIT
        }
    );
}

#[tokio::test]
async fn the_iss_parameter_is_required_when_announced() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    let mut document = idp.discovery();
    document["authorization_response_iss_parameter_supported"] = true.into();
    idp.mount_discovery(document).await;
    idp.mount_jwks(&[&key]).await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;

    assert_eq!(
        provider
            .finish_sign_in(&callback(&pending, None), &pending, now())
            .await
            .unwrap_err(),
        OAuthError::IssuerParameterMissing
    );
    assert_eq!(
        provider
            .finish_sign_in(
                &callback(&pending, Some("https://evil.example.test/app/")),
                &pending,
                now()
            )
            .await
            .unwrap_err(),
        OAuthError::IssuerParameterMismatch
    );
    // Nothing reached the token endpoint for either.
    assert_eq!(idp.requests_to("/token").await, 0);

    let claims = with_groups(idp.id_claims(pending.nonce.expose()), json!([]));
    mount_token(&idp, token_body(&key.sign(&claims))).await;
    provider
        .finish_sign_in(&callback(&pending, Some(&idp.issuer)), &pending, now())
        .await
        .unwrap();
}

#[tokio::test]
async fn a_mismatched_iss_parameter_is_refused_even_when_not_announced() {
    let idp = Idp::start().await;
    idp.ready(&EcKey::new("k")).await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;
    assert_eq!(
        provider
            .finish_sign_in(
                &callback(&pending, Some("https://evil.example.test/")),
                &pending,
                now()
            )
            .await
            .unwrap_err(),
        OAuthError::IssuerParameterMismatch
    );
}

#[tokio::test]
async fn a_callback_from_another_sign_in_is_refused() {
    let idp = Idp::start().await;
    idp.ready(&EcKey::new("k")).await;
    let provider = idp.provider();
    let (_, first) = started(&provider).await;
    let (_, second) = started(&provider).await;
    assert_eq!(
        provider
            .finish_sign_in(&callback(&first, None), &second, now())
            .await
            .unwrap_err(),
        OAuthError::StateMismatch
    );
}

#[tokio::test]
async fn the_nonce_of_another_sign_in_is_refused() {
    let idp = Idp::start().await;
    let key = EcKey::new("k");
    idp.ready(&key).await;
    let provider = idp.provider();
    let (_, first) = started(&provider).await;
    let (_, second) = started(&provider).await;
    // A token minted for the first sign-in, replayed into the second.
    mount_token(
        &idp,
        token_body(&key.sign(&idp.id_claims(first.nonce.expose()))),
    )
    .await;
    assert_eq!(
        provider
            .finish_sign_in(&callback(&second, None), &second, now())
            .await
            .unwrap_err(),
        OAuthError::NonceMismatch
    );
}

#[tokio::test]
async fn provider_refusals_keep_the_protocol_code() {
    let idp = Idp::start().await;
    idp.ready(&EcKey::new("k")).await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;
    let denied = vec![
        ("error".to_string(), "access_denied".to_string()),
        ("state".to_string(), pending.state.expose().to_string()),
    ];
    assert!(matches!(
        provider
            .finish_sign_in(&denied, &pending, now())
            .await
            .unwrap_err(),
        OAuthError::AuthorizationRefused {
            code: ProviderErrorCode::AccessDenied,
            ..
        }
    ));

    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(400).set_body_json(
            json!({"error": "invalid_grant", "error_description": "code was already used"}),
        ))
        .mount(&idp.server)
        .await;
    let error = provider
        .finish_sign_in(&callback(&pending, None), &pending, now())
        .await
        .unwrap_err();
    assert_eq!(
        error,
        OAuthError::TokenRequestRefused {
            code: ProviderErrorCode::InvalidGrant,
            status: 400,
            description: Some("code was already used".into()),
        }
    );
    assert_eq!(error.reason(), "OAUTH_TOKEN_REQUEST_REFUSED");
    assert!(!format!("{error:?} {error}").contains(CLIENT_SECRET));
}

#[tokio::test]
async fn a_token_response_without_an_id_token_is_refused() {
    let idp = Idp::start().await;
    idp.ready(&EcKey::new("k")).await;
    mount_token(
        &idp,
        json!({"access_token": ACCESS_TOKEN, "token_type": "Bearer"}),
    )
    .await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;
    assert_eq!(
        provider
            .finish_sign_in(&callback(&pending, None), &pending, now())
            .await
            .unwrap_err(),
        OAuthError::TokenResponseInvalid
    );
}

#[tokio::test]
async fn token_endpoint_errors_without_a_protocol_body_are_http_status_errors() {
    let idp = Idp::start().await;
    idp.ready(&EcKey::new("k")).await;
    Mock::given(method("POST"))
        .and(path("/token"))
        .respond_with(ResponseTemplate::new(500).set_body_string("upstream broke"))
        .mount(&idp.server)
        .await;
    let provider = idp.provider();
    let (_, pending) = started(&provider).await;
    assert_eq!(
        provider
            .finish_sign_in(&callback(&pending, None), &pending, now())
            .await
            .unwrap_err(),
        OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Token,
            status: 500
        }
    );
}

#[test]
fn provider_debug_hides_the_client_secret() {
    let settings = scryer_oauth::oidc::ProviderSettings {
        issuer: "https://idp.example.test/".into(),
        client_id: CLIENT_ID.into(),
        client_secret: scryer_oauth::Secret::new(CLIENT_SECRET),
        redirect_uri: REDIRECT_URI.into(),
        extra_scopes: vec![],
        groups_claim: Default::default(),
    };
    assert!(!format!("{settings:?}").contains(CLIENT_SECRET));
    let provider = OidcProvider::new(settings, http()).unwrap();
    assert!(!format!("{provider:?}").contains(CLIENT_SECRET));
}
