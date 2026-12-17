mod support;

use std::sync::{Arc, Mutex as StdMutex};
use std::time::Duration;

use scryer_oauth::oidc::OidcProvider;
use scryer_oauth::oidc::token::{IdTokenClaims, IdTokenExpectations};
use scryer_oauth::{Endpoint, OAuthError, Secret};
use serde_json::json;
use support::*;
use tokio::sync::oneshot;
use wiremock::matchers::{method, path};
use wiremock::{Mock, Request, Respond, ResponseTemplate};

const NONCE: &str = "nonce-value-0001";

async fn verify(
    provider: &OidcProvider,
    key: &EcKey,
    idp: &Idp,
    offset: i64,
) -> Result<IdTokenClaims, OAuthError> {
    let token = key.sign(&shifted(idp.id_claims(NONCE), offset));
    let nonce = Secret::new(NONCE);
    provider
        .verify_id_token(
            &token,
            &IdTokenExpectations {
                nonce: &nonce,
                access_token: None,
                max_age: None,
                min_auth_time: None,
            },
            at(offset),
        )
        .await
}

async fn mount_keys_once(idp: &Idp, priority: u8, keys: &[&EcKey]) {
    Mock::given(method("GET"))
        .and(path("/jwks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(Idp::jwks(keys)))
        .up_to_n_times(1)
        .with_priority(priority)
        .mount(&idp.server)
        .await;
}

async fn mount_keys_failing(idp: &Idp, priority: u8) {
    Mock::given(method("GET"))
        .and(path("/jwks"))
        .respond_with(ResponseTemplate::new(503))
        .with_priority(priority)
        .mount(&idp.server)
        .await;
}

#[tokio::test]
async fn a_failed_key_fetch_is_not_stored_and_holds_off_the_next_one() {
    let idp = Idp::start().await;
    let key = EcKey::new("k1");
    idp.mount_discovery(idp.discovery()).await;
    Mock::given(method("GET"))
        .and(path("/jwks"))
        .respond_with(ResponseTemplate::new(503))
        .up_to_n_times(1)
        .with_priority(1)
        .mount(&idp.server)
        .await;
    idp.mount_jwks(&[&key]).await;
    let provider = idp.provider();

    assert_eq!(
        verify(&provider, &key, &idp, 0).await.unwrap_err(),
        OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Jwks,
            status: 503
        }
    );
    assert_eq!(
        verify(&provider, &key, &idp, 4).await.unwrap_err(),
        OAuthError::ProviderUnavailable {
            endpoint: Endpoint::Jwks
        }
    );
    assert_eq!(idp.requests_to("/jwks").await, 1);
    // The wait is a retry limit, not a stored result.
    verify(&provider, &key, &idp, 5).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 2);
}

#[tokio::test]
async fn held_keys_keep_verifying_through_an_outage_for_a_day() {
    let idp = Idp::start().await;
    let key = EcKey::new("k1");
    idp.mount_discovery(idp.discovery()).await;
    mount_keys_once(&idp, 1, &[&key]).await;
    mount_keys_failing(&idp, 2).await;
    let provider = idp.provider();

    verify(&provider, &key, &idp, 0).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 1);
    // Past its lifetime the set is refetched; the failure leaves it in use.
    verify(&provider, &key, &idp, 3600).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 2);
    // Inside the wait no request is made, and the held keys still answer.
    verify(&provider, &key, &idp, 3604).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 2);
    verify(&provider, &key, &idp, 3605).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 3);
    // A day after the fetch the held set is no longer trusted.
    verify(&provider, &key, &idp, 86_399).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 4);
    assert_eq!(
        verify(&provider, &key, &idp, 86_400).await.unwrap_err(),
        OAuthError::ProviderUnavailable {
            endpoint: Endpoint::Jwks
        }
    );
    assert_eq!(
        verify(&provider, &key, &idp, 86_404).await.unwrap_err(),
        OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Jwks,
            status: 503
        }
    );
    assert_eq!(idp.requests_to("/jwks").await, 5);
}

#[tokio::test]
async fn an_unknown_key_during_the_wait_makes_no_request() {
    let idp = Idp::start().await;
    let key = EcKey::new("k1");
    let rotated = EcKey::new("k2");
    idp.mount_discovery(idp.discovery()).await;
    mount_keys_once(&idp, 1, &[&key]).await;
    mount_keys_failing(&idp, 2).await;
    let provider = idp.provider();

    verify(&provider, &key, &idp, 0).await.unwrap();
    assert_eq!(
        verify(&provider, &rotated, &idp, 60).await.unwrap_err(),
        OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Jwks,
            status: 503
        }
    );
    assert_eq!(idp.requests_to("/jwks").await, 2);
    // The held key still verifies; the unknown one is not fetched for.
    verify(&provider, &key, &idp, 61).await.unwrap();
    assert_eq!(
        verify(&provider, &rotated, &idp, 64).await.unwrap_err(),
        OAuthError::KeyUnknown
    );
    assert_eq!(idp.requests_to("/jwks").await, 2);
}

/// Answers once after telling the test the request arrived, and never
/// finishes the answer.
struct Hang(StdMutex<Option<oneshot::Sender<()>>>);

impl Respond for Hang {
    fn respond(&self, _: &Request) -> ResponseTemplate {
        if let Some(arrived) = self.0.lock().unwrap().take() {
            let _ = arrived.send(());
        }
        ResponseTemplate::new(200).set_delay(Duration::from_secs(24 * 60 * 60))
    }
}

#[tokio::test]
async fn a_cancelled_key_fetch_does_not_hold_off_the_next_refresh() {
    let idp = Idp::start().await;
    let old = EcKey::new("old");
    let new = EcKey::new("new");
    idp.mount_discovery(idp.discovery()).await;
    mount_keys_once(&idp, 1, &[&old]).await;
    let (arrived_tx, arrived) = oneshot::channel();
    Mock::given(method("GET"))
        .and(path("/jwks"))
        .respond_with(Hang(StdMutex::new(Some(arrived_tx))))
        .up_to_n_times(1)
        .with_priority(2)
        .mount(&idp.server)
        .await;
    mount_keys_once(&idp, 3, &[&old, &new]).await;
    let provider = Arc::new(idp.provider());

    verify(&provider, &old, &idp, 0).await.unwrap();
    // A token under a new kid starts a refresh, which is then dropped.
    let token = new.sign(&shifted(idp.id_claims(NONCE), 60));
    let pending = {
        let provider = Arc::clone(&provider);
        tokio::spawn(async move {
            let nonce = Secret::new(NONCE);
            provider
                .verify_id_token(
                    &token,
                    &IdTokenExpectations {
                        nonce: &nonce,
                        access_token: None,
                        max_age: None,
                        min_auth_time: None,
                    },
                    at(60),
                )
                .await
        })
    };
    tokio::time::timeout(Duration::from_secs(60), arrived)
        .await
        .expect("the refresh reached the provider")
        .unwrap();
    pending.abort();
    assert!(pending.await.unwrap_err().is_cancelled());

    // One second later the dropped attempt does not count against the
    // refresh interval.
    verify(&provider, &new, &idp, 61).await.unwrap();
    assert_eq!(idp.requests_to("/jwks").await, 3);
}

#[tokio::test]
async fn every_key_under_a_shared_kid_is_tried() {
    let idp = Idp::start().await;
    let first = EcKey::new("shared");
    let second = EcKey::new("shared");
    idp.mount_discovery(idp.discovery()).await;
    idp.mount_jwks(&[&first, &second]).await;
    let provider = idp.provider();
    verify(&provider, &first, &idp, 0).await.unwrap();
    verify(&provider, &second, &idp, 0).await.unwrap();
    let stranger = EcKey::new("shared");
    assert_eq!(
        verify(&provider, &stranger, &idp, 0).await.unwrap_err(),
        OAuthError::TokenSignatureInvalid
    );
}

#[tokio::test]
async fn logout_tokens_during_a_discovery_outage_make_no_request() {
    let idp = Idp::start().await;
    Mock::given(method("GET"))
        .and(path("/app/.well-known/openid-configuration"))
        .respond_with(ResponseTemplate::new(503))
        .mount(&idp.server)
        .await;
    let provider = idp.provider();
    let token = json!("a.b.c").as_str().unwrap().to_string();
    assert!(matches!(
        provider
            .verify_logout_token(&token, now())
            .await
            .unwrap_err(),
        OAuthError::ProviderHttpStatus { .. }
    ));
    for offset in 1..5 {
        assert_eq!(
            provider
                .verify_logout_token(&token, at(offset))
                .await
                .unwrap_err(),
            OAuthError::ProviderUnavailable {
                endpoint: Endpoint::Discovery
            }
        );
    }
    assert_eq!(
        idp.requests_to("/app/.well-known/openid-configuration")
            .await,
        1
    );
}
