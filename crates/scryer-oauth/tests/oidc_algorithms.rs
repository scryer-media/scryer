mod support;

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{self, EcdsaKeyPair, Ed25519KeyPair, KeyPair as _};
use scryer_oauth::OAuthError;
use scryer_oauth::Secret;
use scryer_oauth::oidc::token::{IdTokenClaims, IdTokenExpectations};
use serde_json::{Value, json};
use support::*;
use wiremock::matchers::{method, path};
use wiremock::{Mock, ResponseTemplate};

const NONCE: &str = "nonce-value-0001";

/// A provider announcing every allowed algorithm, publishing `keys`.
async fn provider_with(keys: Vec<Value>) -> Idp {
    let idp = Idp::start().await;
    let mut document = idp.discovery();
    document["id_token_signing_alg_values_supported"] =
        json!(["RS256", "PS256", "ES256", "ES384", "EdDSA"]);
    idp.mount_discovery(document).await;
    Mock::given(method("GET"))
        .and(path("/jwks"))
        .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "keys": keys })))
        .mount(&idp.server)
        .await;
    idp
}

async fn verify(idp: &Idp, token: &str) -> Result<IdTokenClaims, OAuthError> {
    let nonce = Secret::new(NONCE);
    idp.provider()
        .verify_id_token(
            token,
            &IdTokenExpectations {
                nonce: &nonce,
                access_token: None,
                max_age: None,
                min_auth_time: None,
            },
            now(),
        )
        .await
}

fn rsa_jwk(pair: &aws_lc_rs::rsa::KeyPair, kid: &str, alg: Option<&str>) -> Value {
    let public = pair.public_key();
    let mut jwk = json!({
        "kty": "RSA", "use": "sig", "kid": kid,
        "n": b64(public.modulus().big_endian_without_leading_zero()),
        "e": b64(public.exponent().big_endian_without_leading_zero()),
    });
    if let Some(alg) = alg {
        jwk["alg"] = alg.into();
    }
    jwk
}

fn pss_token(pair: &aws_lc_rs::rsa::KeyPair, kid: &str, claims: &Value) -> String {
    jws(&json!({"alg": "PS256", "kid": kid}), claims, |input| {
        let mut signature = vec![0; pair.public_modulus_len()];
        pair.sign(
            &signature::RSA_PSS_SHA256,
            &SystemRandom::new(),
            input,
            &mut signature,
        )
        .unwrap();
        signature
    })
}

#[tokio::test]
async fn a_key_bound_to_rs256_does_not_verify_ps256() {
    let pair = aws_lc_rs::rsa::KeyPair::generate(aws_lc_rs::rsa::KeySize::Rsa2048).unwrap();

    let bound = provider_with(vec![rsa_jwk(&pair, "rsa-1", Some("RS256"))]).await;
    let token = pss_token(&pair, "rsa-1", &bound.id_claims(NONCE));
    assert_eq!(
        verify(&bound, &token).await.unwrap_err(),
        OAuthError::KeyUnknown
    );

    // The same key without an alg binding verifies the same kind of token.
    let unbound = provider_with(vec![rsa_jwk(&pair, "rsa-1", None)]).await;
    let token = pss_token(&pair, "rsa-1", &unbound.id_claims(NONCE));
    verify(&unbound, &token).await.unwrap();
}

#[tokio::test]
async fn an_es384_token_verifies() {
    let pair = EcdsaKeyPair::generate(&signature::ECDSA_P384_SHA384_FIXED_SIGNING).unwrap();
    let point = pair.public_key().as_ref();
    assert_eq!(point.len(), 97);
    let idp = provider_with(vec![json!({
        "kty": "EC", "crv": "P-384", "use": "sig", "alg": "ES384", "kid": "p384",
        "x": b64(&point[1..49]), "y": b64(&point[49..97]),
    })])
    .await;
    let claims = idp.id_claims(NONCE);
    let token = jws(&json!({"alg": "ES384", "kid": "p384"}), &claims, |input| {
        pair.sign(&SystemRandom::new(), input)
            .unwrap()
            .as_ref()
            .to_vec()
    });
    verify(&idp, &token).await.unwrap();
    // Labelled ES256, the same signature is not accepted.
    let relabelled = jws(&json!({"alg": "ES256", "kid": "p384"}), &claims, |input| {
        pair.sign(&SystemRandom::new(), input)
            .unwrap()
            .as_ref()
            .to_vec()
    });
    assert_eq!(
        verify(&idp, &relabelled).await.unwrap_err(),
        OAuthError::KeyUnknown
    );
}

#[tokio::test]
async fn an_eddsa_token_verifies() {
    let pair = Ed25519KeyPair::generate().unwrap();
    let idp = provider_with(vec![json!({
        "kty": "OKP", "crv": "Ed25519", "use": "sig", "alg": "EdDSA", "kid": "ed",
        "x": b64(pair.public_key().as_ref()),
    })])
    .await;
    let claims = idp.id_claims(NONCE);
    let token = jws(&json!({"alg": "EdDSA", "kid": "ed"}), &claims, |input| {
        pair.sign(input).as_ref().to_vec()
    });
    verify(&idp, &token).await.unwrap();
    let other = Ed25519KeyPair::generate().unwrap();
    let forged = jws(&json!({"alg": "EdDSA", "kid": "ed"}), &claims, |input| {
        other.sign(input).as_ref().to_vec()
    });
    assert_eq!(
        verify(&idp, &forged).await.unwrap_err(),
        OAuthError::TokenSignatureInvalid
    );
}
