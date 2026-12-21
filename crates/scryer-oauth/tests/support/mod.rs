//! An in-process mock OpenID Connect provider with keys made in the test.

#![allow(dead_code)]

use std::time::{Duration, SystemTime, UNIX_EPOCH};

use aws_lc_rs::rand::SystemRandom;
use aws_lc_rs::signature::{self, EcdsaKeyPair, KeyPair};
use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use scryer_oauth::oidc::claims::GroupsClaimName;
use scryer_oauth::oidc::{OidcProvider, ProviderSettings};
use scryer_oauth::{HttpClient, Secret};
use serde_json::{Value, json};
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

pub const CLIENT_ID: &str = "scryer-client";
pub const CLIENT_SECRET: &str = "client-secret-value-0123456789";
pub const REDIRECT_URI: &str = "https://scryer.example.test/auth/oidc/callback";
pub const SUBJECT: &str = "subject-0001";
pub const NOW_SECS: u64 = 1_800_000_000;

pub fn now() -> SystemTime {
    at(0)
}

pub fn at(offset_secs: i64) -> SystemTime {
    let secs = NOW_SECS.checked_add_signed(offset_secs).unwrap();
    UNIX_EPOCH + Duration::from_secs(secs)
}

pub fn now_secs() -> i64 {
    i64::try_from(NOW_SECS).unwrap()
}

pub fn b64(bytes: &[u8]) -> String {
    URL_SAFE_NO_PAD.encode(bytes)
}

/// A compact JWS with `header` and `claims`, signed by `sign` over the
/// signing input.
pub fn jws(header: &Value, claims: &Value, sign: impl Fn(&[u8]) -> Vec<u8>) -> String {
    let input = format!(
        "{}.{}",
        b64(header.to_string().as_bytes()),
        b64(claims.to_string().as_bytes())
    );
    let signature = sign(input.as_bytes());
    format!("{input}.{}", b64(&signature))
}

/// A compact JWS from raw header and claims JSON text, for members a
/// `serde_json::Value` cannot hold twice.
pub fn jws_raw(header: &str, claims: &str, sign: impl Fn(&[u8]) -> Vec<u8>) -> String {
    let input = format!("{}.{}", b64(header.as_bytes()), b64(claims.as_bytes()));
    let signature = sign(input.as_bytes());
    format!("{input}.{}", b64(&signature))
}

/// A P-256 signing key with a key id.
pub struct EcKey {
    pub kid: String,
    pair: EcdsaKeyPair,
}

impl EcKey {
    pub fn new(kid: &str) -> Self {
        Self {
            kid: kid.to_string(),
            pair: EcdsaKeyPair::generate(&signature::ECDSA_P256_SHA256_FIXED_SIGNING).unwrap(),
        }
    }

    pub fn jwk(&self) -> Value {
        let point = self.pair.public_key().as_ref();
        assert_eq!(point.len(), 65);
        json!({
            "kty": "EC", "crv": "P-256", "use": "sig", "alg": "ES256", "kid": self.kid,
            "x": b64(&point[1..33]), "y": b64(&point[33..65]),
        })
    }

    pub fn raw_sign(&self, input: &[u8]) -> Vec<u8> {
        self.pair
            .sign(&SystemRandom::new(), input)
            .unwrap()
            .as_ref()
            .to_vec()
    }

    pub fn sign(&self, claims: &Value) -> String {
        self.sign_with_header(
            &json!({"alg": "ES256", "kid": self.kid, "typ": "JWT"}),
            claims,
        )
    }

    pub fn sign_with_header(&self, header: &Value, claims: &Value) -> String {
        jws(header, claims, |input| self.raw_sign(input))
    }
}

/// HMAC-SHA256 of `input` keyed with `key`, for algorithm-confusion tokens.
// The attack under test uses HS256, which fixes HMAC-SHA256.
#[allow(clippy::disallowed_methods)]
pub fn hs256(key: &[u8], input: &[u8]) -> Vec<u8> {
    let key = aws_lc_rs::hmac::Key::new(aws_lc_rs::hmac::HMAC_SHA256, key);
    aws_lc_rs::hmac::sign(&key, input).as_ref().to_vec()
}

/// `at_hash` of an access token under an SHA-256 algorithm.
// OpenID Connect Core fixes the hash to the signature's, SHA-256 for ES256.
#[allow(clippy::disallowed_methods)]
pub fn at_hash(access_token: &str) -> String {
    let digest = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, access_token.as_bytes());
    b64(&digest.as_ref()[..16])
}

pub struct Idp {
    pub server: MockServer,
    /// The issuer as the provider reports it.
    pub issuer: String,
}

impl Idp {
    pub async fn start() -> Self {
        let server = MockServer::start().await;
        let issuer = format!("{}/app/", server.uri());
        Self { server, issuer }
    }

    pub fn url(&self, route: &str) -> String {
        format!("{}{route}", self.server.uri())
    }

    pub fn discovery(&self) -> Value {
        json!({
            "issuer": self.issuer,
            "authorization_endpoint": self.url("/authorize"),
            "token_endpoint": self.url("/token"),
            "jwks_uri": self.url("/jwks"),
            "userinfo_endpoint": self.url("/userinfo"),
            "end_session_endpoint": self.url("/end-session"),
            "response_types_supported": ["code"],
            "subject_types_supported": ["public"],
            "id_token_signing_alg_values_supported": ["RS256", "ES256"],
            "code_challenge_methods_supported": ["S256"],
            "scopes_supported": ["openid", "profile", "email", "groups"],
            "token_endpoint_auth_methods_supported": ["client_secret_basic", "client_secret_post"],
            "backchannel_logout_supported": true,
        })
    }

    pub async fn mount_discovery(&self, document: Value) {
        Mock::given(method("GET"))
            .and(path("/app/.well-known/openid-configuration"))
            .respond_with(ResponseTemplate::new(200).set_body_json(document))
            .mount(&self.server)
            .await;
    }

    pub fn jwks(keys: &[&EcKey]) -> Value {
        json!({"keys": keys.iter().map(|key| key.jwk()).collect::<Vec<_>>()})
    }

    pub async fn mount_jwks(&self, keys: &[&EcKey]) {
        Mock::given(method("GET"))
            .and(path("/jwks"))
            .respond_with(ResponseTemplate::new(200).set_body_json(Self::jwks(keys)))
            .mount(&self.server)
            .await;
    }

    /// Discovery and keys with the defaults.
    pub async fn ready(&self, key: &EcKey) {
        self.mount_discovery(self.discovery()).await;
        self.mount_jwks(&[key]).await;
    }

    pub fn settings(&self) -> ProviderSettings {
        ProviderSettings {
            issuer: self.issuer.clone(),
            client_id: CLIENT_ID.into(),
            client_secret: Secret::new(CLIENT_SECRET),
            redirect_uri: REDIRECT_URI.into(),
            extra_scopes: vec![],
            groups_claim: GroupsClaimName::default(),
        }
    }

    pub fn provider(&self) -> OidcProvider {
        OidcProvider::new(self.settings(), http()).unwrap()
    }

    /// ID token claims valid at [`now`] for `nonce`.
    pub fn id_claims(&self, nonce: &str) -> Value {
        json!({
            "iss": self.issuer,
            "aud": CLIENT_ID,
            "sub": SUBJECT,
            "exp": now_secs() + 300,
            "iat": now_secs(),
            "nonce": nonce,
            "name": "Synthetic Person",
            "preferred_username": "synthetic",
            "email": "synthetic@example.test",
            "email_verified": false,
        })
    }

    /// Logout token claims valid at [`now`].
    pub fn logout_claims(&self) -> Value {
        json!({
            "iss": self.issuer,
            "aud": CLIENT_ID,
            "sub": SUBJECT,
            "sid": "session-1",
            "iat": now_secs(),
            "exp": now_secs() + 120,
            "jti": "jti-0001",
            "events": {"http://schemas.openid.net/event/backchannel-logout": {}},
        })
    }

    pub async fn requests_to(&self, route: &str) -> usize {
        self.server
            .received_requests()
            .await
            .unwrap()
            .iter()
            .filter(|request| request.url.path() == route)
            .count()
    }
}

/// `claims` with every time claim moved by `offset` seconds, so a token
/// built for [`now`] is valid at `at(offset)`.
pub fn shifted(mut claims: Value, offset: i64) -> Value {
    for name in ["iat", "exp", "nbf", "auth_time"] {
        if let Some(value) = claims.get(name).and_then(Value::as_i64) {
            claims[name] = (value + offset).into();
        }
    }
    claims
}

pub fn http() -> HttpClient {
    HttpClient::new(None, Duration::from_secs(10)).unwrap()
}
