mod support;

use std::sync::Arc;

use scryer_oauth::client::ClientAuthMethod;
use scryer_oauth::oidc::OidcProvider;
use scryer_oauth::{Endpoint, OAuthError};
use serde_json::json;
use support::*;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

#[tokio::test]
async fn discovery_accepts_one_trailing_slash_difference_and_endpoints_on_other_hosts() {
    let idp = Idp::start().await;
    let keys_host = MockServer::start().await;
    let mut document = idp.discovery();
    // The provider reports the issuer without the slash the operator typed.
    let reported = idp.issuer.trim_end_matches('/').to_string();
    document["issuer"] = reported.clone().into();
    document["jwks_uri"] = format!("{}/keys", keys_host.uri()).into();
    idp.mount_discovery(document).await;

    let metadata = idp.provider().metadata(now()).await.unwrap();
    assert_eq!(metadata.issuer, reported);
    assert_eq!(
        metadata.jwks_uri.as_str(),
        format!("{}/keys", keys_host.uri())
    );
    assert_eq!(
        metadata.token_endpoint_auth_method,
        ClientAuthMethod::ClientSecretBasic
    );
}

#[tokio::test]
async fn discovery_refuses_another_issuer() {
    let idp = Idp::start().await;
    let mut document = idp.discovery();
    document["issuer"] = format!("{}/other/", idp.server.uri()).into();
    idp.mount_discovery(document).await;
    assert_eq!(
        idp.provider().metadata(now()).await.unwrap_err(),
        OAuthError::DiscoveryIssuerMismatch
    );
}

#[tokio::test]
async fn discovery_refuses_an_oversized_document() {
    let idp = Idp::start().await;
    Mock::given(method("GET"))
        .and(path("/app/.well-known/openid-configuration"))
        .respond_with(ResponseTemplate::new(200).set_body_string(" ".repeat(300 * 1024)))
        .mount(&idp.server)
        .await;
    assert_eq!(
        idp.provider().metadata(now()).await.unwrap_err(),
        OAuthError::ResponseTooLarge {
            endpoint: Endpoint::Discovery,
            limit: 256 * 1024
        }
    );
}

#[tokio::test]
async fn discovery_refuses_a_redirect_and_a_non_json_body() {
    let idp = Idp::start().await;
    Mock::given(method("GET"))
        .and(path("/app/.well-known/openid-configuration"))
        .respond_with(
            ResponseTemplate::new(302).insert_header("location", "https://elsewhere.example.test/"),
        )
        .mount(&idp.server)
        .await;
    assert_eq!(
        idp.provider().metadata(now()).await.unwrap_err(),
        OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Discovery,
            status: 302
        }
    );

    let other = Idp::start().await;
    Mock::given(method("GET"))
        .and(path("/app/.well-known/openid-configuration"))
        .respond_with(ResponseTemplate::new(200).set_body_string("<html>"))
        .mount(&other.server)
        .await;
    assert_eq!(
        other.provider().metadata(now()).await.unwrap_err(),
        OAuthError::ResponseMalformed {
            endpoint: Endpoint::Discovery
        }
    );
}

#[tokio::test]
async fn a_failed_fetch_is_not_cached_and_a_good_one_is() {
    let idp = Idp::start().await;
    Mock::given(method("GET"))
        .and(path("/app/.well-known/openid-configuration"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&idp.server)
        .await;
    idp.mount_discovery(idp.discovery()).await;
    let provider = idp.provider();

    assert_eq!(
        provider.metadata(now()).await.unwrap_err(),
        OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Discovery,
            status: 503
        }
    );
    let discovery = "/app/.well-known/openid-configuration";
    // For a short wait after the failure, no request is made.
    assert_eq!(
        provider.metadata(at(4)).await.unwrap_err(),
        OAuthError::ProviderUnavailable {
            endpoint: Endpoint::Discovery
        }
    );
    assert_eq!(idp.requests_to(discovery).await, 1);
    // After it, a real fetch, and the good answer is kept.
    provider.metadata(at(5)).await.unwrap();
    provider.metadata(at(3604)).await.unwrap();
    assert_eq!(idp.requests_to(discovery).await, 2);
    // Past its lifetime the document is fetched again.
    provider.metadata(at(3605)).await.unwrap();
    assert_eq!(idp.requests_to(discovery).await, 3);
    // A clock that went backwards does not keep a document forever.
    provider.metadata(at(-10)).await.unwrap();
    assert_eq!(idp.requests_to(discovery).await, 4);
}

#[tokio::test]
async fn concurrent_callers_share_one_fetch() {
    let idp = Idp::start().await;
    idp.mount_discovery(idp.discovery()).await;
    let provider = Arc::new(idp.provider());
    let calls = (0..8).map(|_| {
        let provider = Arc::clone(&provider);
        tokio::spawn(async move { provider.metadata(now()).await })
    });
    for call in calls {
        call.await.unwrap().unwrap();
    }
    assert_eq!(
        idp.requests_to("/app/.well-known/openid-configuration")
            .await,
        1
    );
}

#[tokio::test]
async fn check_fetches_discovery_and_keys_and_names_the_failing_step() {
    let idp = Idp::start().await;
    idp.mount_discovery(idp.discovery()).await;
    Mock::given(method("GET"))
        .and(path("/jwks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({"keys": [
            {"kty": "oct", "k": "c2VjcmV0", "kid": "hmac"}
        ]})))
        .mount(&idp.server)
        .await;
    let error = idp.provider().check(now()).await.unwrap_err();
    assert_eq!(error, OAuthError::JwksInvalid);
    assert_eq!(error.endpoint(), Some(Endpoint::Jwks));
    assert_eq!(error.reason(), "OIDC_JWKS_INVALID");

    let good = Idp::start().await;
    good.ready(&EcKey::new("k1")).await;
    good.provider().check(now()).await.unwrap();
}

#[tokio::test]
async fn an_unreachable_provider_is_named_as_such() {
    let idp = Idp::start().await;
    let mut settings = idp.settings();
    // Nothing listens on port 9 of the loopback address in the test.
    settings.issuer = "http://127.0.0.1:9/app/".into();
    let provider = OidcProvider::new(settings, http()).unwrap();
    assert_eq!(
        provider.metadata(now()).await.unwrap_err(),
        OAuthError::ProviderUnreachable {
            endpoint: Endpoint::Discovery
        }
    );
}

#[test]
fn settings_are_validated() {
    let base = || {
        let mut settings = scryer_oauth::oidc::ProviderSettings {
            issuer: "https://idp.example.test/app/".into(),
            client_id: CLIENT_ID.into(),
            client_secret: scryer_oauth::Secret::new(CLIENT_SECRET),
            redirect_uri: REDIRECT_URI.into(),
            extra_scopes: vec!["offline_access".into()],
            groups_claim: Default::default(),
        };
        settings.extra_scopes.push("custom:scope".into());
        settings
    };
    OidcProvider::new(base(), http()).unwrap();
    let refuse = |edit: &dyn Fn(&mut scryer_oauth::oidc::ProviderSettings), error: OAuthError| {
        let mut settings = base();
        edit(&mut settings);
        assert_eq!(OidcProvider::new(settings, http()).unwrap_err(), error);
    };
    refuse(
        &|s| s.issuer = "http://idp.example.test".into(),
        OAuthError::IssuerInvalid,
    );
    refuse(
        &|s| s.issuer = "https://idp.example.test/?a=1".into(),
        OAuthError::IssuerInvalid,
    );
    refuse(
        &|s| s.client_id = String::new(),
        OAuthError::ClientIdInvalid,
    );
    refuse(
        &|s| s.client_secret = scryer_oauth::Secret::new(""),
        OAuthError::ClientSecretInvalid,
    );
    refuse(
        &|s| s.redirect_uri = "/callback".into(),
        OAuthError::RedirectUriInvalid,
    );
    refuse(
        &|s| s.extra_scopes = vec!["two words".into()],
        OAuthError::ScopeInvalid,
    );
}

#[test]
fn a_ca_bundle_that_is_not_pem_is_refused() {
    assert_eq!(
        scryer_oauth::HttpClient::new(Some("not a certificate"), std::time::Duration::from_secs(1))
            .unwrap_err(),
        OAuthError::CaCertificateInvalid
    );
    assert_eq!(
        scryer_oauth::HttpClient::new(Some("  "), std::time::Duration::from_secs(1)).unwrap_err(),
        OAuthError::CaCertificateInvalid
    );
}
