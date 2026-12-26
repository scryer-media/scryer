//! The OAuth 2 authorization code client (RFC 6749) with PKCE (RFC 7636)
//! and the `iss` response parameter (RFC 9207).
//!
//! It knows nothing of OpenID Connect. It builds the authorization address,
//! reads the callback, exchanges the code and parses the token response. It
//! stores nothing: the values the caller must keep for the callback come back
//! in [`AuthorizationStart`].

use std::collections::HashMap;
use std::fmt;

use reqwest::Url;
use scryer_codec::json::lenient::{Text, Unsigned};
use scryer_codec::lenient_object;

use crate::error::{Endpoint, OAuthError, ProviderErrorCode, sanitize_description};
use crate::http::{HttpClient, parse_client_url};
use crate::pkce;
use crate::secret::Secret;

/// The largest token response accepted. ID tokens with many groups are the
/// largest thing it carries; sized so a claim at the group count limit fits.
pub const TOKEN_RESPONSE_LIMIT: usize = 2 * 1024 * 1024;
/// The longest client id accepted.
const MAX_CLIENT_ID_LEN: usize = 1024;
/// The longest authorization code accepted from a callback.
const MAX_CODE_LEN: usize = 4096;
/// Random bytes behind a `state` value.
const STATE_RANDOM_BYTES: usize = 32;

/// How the client proves itself at the token endpoint.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientAuthMethod {
    /// HTTP Basic with the form-encoded id and secret (RFC 6749 section 2.3.1).
    ClientSecretBasic,
    /// The id and secret in the request body.
    ClientSecretPost,
}

impl ClientAuthMethod {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ClientSecretBasic => "client_secret_basic",
            Self::ClientSecretPost => "client_secret_post",
        }
    }
}

/// This client as registered at the provider.
#[derive(Debug, Clone)]
pub struct ClientConfig {
    client_id: String,
    client_secret: Secret,
    redirect_uri: Url,
}

impl ClientConfig {
    pub fn new(
        client_id: &str,
        client_secret: Secret,
        redirect_uri: &str,
    ) -> Result<Self, OAuthError> {
        let client_id = client_id.trim();
        if client_id.is_empty()
            || client_id.len() > MAX_CLIENT_ID_LEN
            || client_id.chars().any(char::is_control)
        {
            return Err(OAuthError::ClientIdInvalid);
        }
        if client_secret.expose().trim().is_empty() {
            return Err(OAuthError::ClientSecretInvalid);
        }
        let redirect_uri = parse_client_url(redirect_uri, OAuthError::RedirectUriInvalid)?;
        Ok(Self {
            client_id: client_id.to_string(),
            client_secret,
            redirect_uri,
        })
    }

    pub fn client_id(&self) -> &str {
        &self.client_id
    }

    pub fn redirect_uri(&self) -> &Url {
        &self.redirect_uri
    }
}

/// The provider as the client needs it.
#[derive(Debug, Clone)]
pub struct AuthorizationServer {
    /// The provider's issuer, compared exactly with a callback's `iss`
    /// parameter (RFC 9207). `None` when the provider has no issuer.
    pub issuer: Option<String>,
    /// The provider announced that every callback carries `iss`.
    pub iss_parameter_required: bool,
    pub authorization_endpoint: Url,
    pub token_endpoint: Url,
    pub auth_method: ClientAuthMethod,
}

/// Parameters this client sets itself; extra parameters may not repeat them.
const RESERVED_PARAMETERS: &[&str] = &[
    "response_type",
    "client_id",
    "redirect_uri",
    "scope",
    "state",
    "code_challenge",
    "code_challenge_method",
];

/// A started authorization: the address to send the browser to, and what the
/// caller keeps, server-side and single use, until the callback.
pub struct AuthorizationStart {
    pub url: Url,
    pub state: Secret,
    pub code_verifier: Secret,
}

impl fmt::Debug for AuthorizationStart {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("AuthorizationStart")
            .field("url", &crate::http::RedactedUrl(&self.url))
            .finish_non_exhaustive()
    }
}

/// Validates one scope token (RFC 6749 section 3.3).
pub fn validate_scope(scope: &str) -> Result<(), OAuthError> {
    if scope.is_empty()
        || !scope
            .bytes()
            .all(|b| b == 0x21 || (0x23..=0x5B).contains(&b) || (0x5D..=0x7E).contains(&b))
    {
        return Err(OAuthError::ScopeInvalid);
    }
    Ok(())
}

/// Builds the authorization code request with PKCE S256 and a fresh `state`.
/// `scopes` are sent in order, without duplicates. `extra` adds parameters
/// such as `nonce`; it may not set one this client sets itself.
pub fn authorization_url(
    server: &AuthorizationServer,
    client: &ClientConfig,
    scopes: &[String],
    extra: &[(&str, &str)],
) -> Result<AuthorizationStart, OAuthError> {
    let mut unique: Vec<&str> = Vec::with_capacity(scopes.len());
    for scope in scopes {
        validate_scope(scope)?;
        if !unique.contains(&scope.as_str()) {
            unique.push(scope);
        }
    }
    if extra
        .iter()
        .any(|(name, _)| RESERVED_PARAMETERS.contains(name))
    {
        return Err(OAuthError::ScopeInvalid);
    }
    let state = Secret::new(pkce::random_urlsafe(STATE_RANDOM_BYTES)?);
    let code_verifier = pkce::generate_verifier()?;
    let challenge = pkce::s256_challenge(code_verifier.expose());

    let mut url = server.authorization_endpoint.clone();
    {
        let mut query = url.query_pairs_mut();
        query
            .append_pair("response_type", "code")
            .append_pair("client_id", &client.client_id)
            .append_pair("redirect_uri", client.redirect_uri.as_str());
        if !unique.is_empty() {
            query.append_pair("scope", &unique.join(" "));
        }
        query
            .append_pair("state", state.expose())
            .append_pair("code_challenge", &challenge)
            .append_pair("code_challenge_method", pkce::S256);
        for (name, value) in extra {
            query.append_pair(name, value);
        }
    }
    Ok(AuthorizationStart {
        url,
        state,
        code_verifier,
    })
}

/// Reads the authorization response from the callback's query parameters,
/// already percent-decoded, in the order received.
///
/// Checked in this order: no repeated protocol parameter, `state` is the
/// stored one, `iss` is the provider's (RFC 9207: required when announced,
/// compared whenever present, error responses included), then an error
/// response is refused, then the code is returned.
pub fn read_callback(
    server: &AuthorizationServer,
    params: &[(String, String)],
    expected_state: &Secret,
) -> Result<Secret, OAuthError> {
    let mut seen: HashMap<&str, &str> = HashMap::new();
    for (name, value) in params {
        let name = name.as_str();
        if matches!(
            name,
            "state" | "code" | "iss" | "error" | "error_description" | "error_uri"
        ) && seen.insert(name, value.as_str()).is_some()
        {
            return Err(OAuthError::CallbackMalformed);
        }
    }

    let Some(state) = seen.get("state") else {
        return Err(OAuthError::CallbackMalformed);
    };
    if expected_state.is_empty() || !expected_state.matches(state) {
        return Err(OAuthError::StateMismatch);
    }

    match (seen.get("iss"), server.issuer.as_deref()) {
        (Some(iss), Some(issuer)) if *iss == issuer => {}
        (Some(_), _) => return Err(OAuthError::IssuerParameterMismatch),
        (None, _) if server.iss_parameter_required => {
            return Err(OAuthError::IssuerParameterMissing);
        }
        (None, _) => {}
    }

    if let Some(error) = seen.get("error") {
        return Err(OAuthError::AuthorizationRefused {
            code: ProviderErrorCode::from_protocol(error),
            description: sanitize_description(seen.get("error_description").copied()),
        });
    }

    match seen.get("code") {
        Some(code) if !code.is_empty() && code.len() <= MAX_CODE_LEN => Ok(Secret::new(*code)),
        _ => Err(OAuthError::CallbackMalformed),
    }
}

/// A successful token response (RFC 6749 section 5.1), with the OpenID
/// Connect `id_token` when the provider sent one as a string.
pub struct TokenResponse {
    pub access_token: Secret,
    pub token_type: String,
    pub expires_in: Option<u64>,
    pub refresh_token: Option<Secret>,
    pub scope: Option<String>,
    id_token: Option<Secret>,
}

impl TokenResponse {
    /// The OpenID Connect `id_token`, taken out of the response.
    pub fn take_id_token(&mut self) -> Option<Secret> {
        self.id_token.take()
    }
}

lenient_object! {
    /// A token endpoint answer as sent. A field of another JSON type reads
    /// as absent, so [`parse_token_response`] judges each one itself; any
    /// other field is skipped without being decoded.
    struct TokenResponseWire (exact) {
        access_token: Text = "access_token",
        token_type: Text = "token_type",
        expires_in: Unsigned = "expires_in",
        refresh_token: Text = "refresh_token",
        scope: Text = "scope",
        id_token: Text = "id_token",
    }
}

lenient_object! {
    /// A token endpoint refusal (RFC 6749 section 5.2).
    struct TokenErrorWire (exact) {
        error: Text = "error",
        error_description: Text = "error_description",
    }
}

impl fmt::Debug for TokenResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("TokenResponse")
            .field("access_token", &self.access_token)
            .field("token_type", &self.token_type)
            .field("expires_in", &self.expires_in)
            .field("refresh_token", &self.refresh_token)
            .field("scope", &self.scope)
            .field("id_token", &self.id_token)
            .finish()
    }
}

/// Exchanges `code` at the token endpoint with the PKCE verifier, the
/// callback address and the client's credentials.
pub async fn exchange_code(
    http: &HttpClient,
    server: &AuthorizationServer,
    client: &ClientConfig,
    code: &Secret,
    code_verifier: &Secret,
) -> Result<TokenResponse, OAuthError> {
    let mut form: Vec<(&str, &str)> = vec![
        ("grant_type", "authorization_code"),
        ("code", code.expose()),
        ("redirect_uri", client.redirect_uri.as_str()),
        ("code_verifier", code_verifier.expose()),
    ];
    let basic = match server.auth_method {
        ClientAuthMethod::ClientSecretBasic => {
            Some((client.client_id.as_str(), &client.client_secret))
        }
        ClientAuthMethod::ClientSecretPost => {
            form.push(("client_id", &client.client_id));
            form.push(("client_secret", client.client_secret.expose()));
            None
        }
    };
    let response = http
        .post_form(
            &server.token_endpoint,
            Endpoint::Token,
            TOKEN_RESPONSE_LIMIT,
            &form,
            basic,
        )
        .await?;

    if response.status != 200 {
        if matches!(response.status, 400 | 401)
            && let Ok(body) = response.json::<TokenErrorWire>(Endpoint::Token)
            && let Some(error) = body.error.as_deref()
        {
            return Err(OAuthError::TokenRequestRefused {
                code: ProviderErrorCode::from_protocol(error),
                status: response.status,
                description: sanitize_description(body.error_description.as_deref()),
            });
        }
        return Err(OAuthError::ProviderHttpStatus {
            endpoint: Endpoint::Token,
            status: response.status,
        });
    }

    parse_token_response(response.json(Endpoint::Token)?)
}

fn parse_token_response(body: TokenResponseWire) -> Result<TokenResponse, OAuthError> {
    let access_token = match body.access_token.into_inner() {
        Some(token) if !token.is_empty() => Secret::new(token),
        _ => return Err(OAuthError::TokenResponseInvalid),
    };
    let token_type = match body.token_type.into_inner() {
        Some(kind) if kind.eq_ignore_ascii_case("bearer") => kind,
        _ => return Err(OAuthError::TokenResponseInvalid),
    };
    let refresh_token = match body.refresh_token.into_inner() {
        Some(token) if !token.is_empty() => Some(Secret::new(token)),
        _ => None,
    };
    Ok(TokenResponse {
        access_token,
        token_type,
        expires_in: body.expires_in.get(),
        refresh_token,
        scope: body.scope.into_inner(),
        id_token: body.id_token.into_inner().map(Secret::new),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn server(iss_required: bool) -> AuthorizationServer {
        AuthorizationServer {
            issuer: Some("https://idp.example.com".into()),
            iss_parameter_required: iss_required,
            authorization_endpoint: Url::parse("https://idp.example.com/authorize?tenant=a")
                .unwrap(),
            token_endpoint: Url::parse("https://idp.example.com/token").unwrap(),
            auth_method: ClientAuthMethod::ClientSecretBasic,
        }
    }

    fn client() -> ClientConfig {
        ClientConfig::new(
            "client-1",
            Secret::new("s3cret"),
            "https://scryer.example.com/auth/oidc/callback",
        )
        .unwrap()
    }

    fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
        items
            .iter()
            .map(|(k, v)| ((*k).to_string(), (*v).to_string()))
            .collect()
    }

    #[test]
    fn authorization_url_carries_pkce_state_and_keeps_existing_query() {
        let start = authorization_url(
            &server(false),
            &client(),
            &["openid".into(), "email".into(), "openid".into()],
            &[("nonce", "n-1")],
        )
        .unwrap();
        let query: HashMap<_, _> = start.url.query_pairs().into_owned().collect();
        assert_eq!(query["tenant"], "a");
        assert_eq!(query["response_type"], "code");
        assert_eq!(query["client_id"], "client-1");
        assert_eq!(
            query["redirect_uri"],
            "https://scryer.example.com/auth/oidc/callback"
        );
        assert_eq!(query["scope"], "openid email");
        assert_eq!(query["state"], start.state.expose());
        assert_eq!(query["code_challenge_method"], "S256");
        assert_eq!(
            query["code_challenge"],
            pkce::s256_challenge(start.code_verifier.expose())
        );
        assert_eq!(query["nonce"], "n-1");
        assert!(!start.url.as_str().contains(start.code_verifier.expose()));
        let debug = format!("{start:?}");
        for value in [
            start.state.expose(),
            start.code_verifier.expose(),
            "n-1",
            query["code_challenge"].as_str(),
        ] {
            assert!(!debug.contains(value), "{debug}");
        }
        assert!(debug.contains("https://idp.example.com"), "{debug}");
    }

    #[test]
    fn authorization_url_refuses_bad_scopes_and_reserved_extras() {
        for scope in ["", "a b", "a\"b", "a\\b"] {
            assert_eq!(
                authorization_url(&server(false), &client(), &[scope.into()], &[]).unwrap_err(),
                OAuthError::ScopeInvalid
            );
        }
        assert!(authorization_url(&server(false), &client(), &[], &[("state", "x")]).is_err());
    }

    #[test]
    fn client_config_validation() {
        assert_eq!(
            ClientConfig::new(" ", Secret::new("s"), "https://a.example/cb").unwrap_err(),
            OAuthError::ClientIdInvalid
        );
        assert_eq!(
            ClientConfig::new("id", Secret::new(" "), "https://a.example/cb").unwrap_err(),
            OAuthError::ClientSecretInvalid
        );
        assert_eq!(
            ClientConfig::new("id", Secret::new("s"), "https://a.example/cb#frag").unwrap_err(),
            OAuthError::RedirectUriInvalid
        );
        ClientConfig::new("id", Secret::new("s"), "http://192.168.1.5:8080/cb").unwrap();
    }

    #[test]
    fn callback_returns_the_code() {
        let state = Secret::new("st");
        let code = read_callback(
            &server(true),
            &pairs(&[
                ("code", "c-1"),
                ("state", "st"),
                ("iss", "https://idp.example.com"),
            ]),
            &state,
        )
        .unwrap();
        assert_eq!(code.expose(), "c-1");
    }

    #[test]
    fn callback_refusals() {
        let state = Secret::new("st");
        let iss = ("iss", "https://idp.example.com");
        /// The callback's query pairs, whether the issuer must be named, and
        /// the refusal expected.
        type Case<'a> = (Vec<(&'a str, &'a str)>, bool, OAuthError);
        let cases: Vec<Case<'_>> = vec![
            (vec![("code", "c")], false, OAuthError::CallbackMalformed),
            (
                vec![("code", "c"), ("state", "st"), ("state", "st")],
                false,
                OAuthError::CallbackMalformed,
            ),
            // A repeated code, iss or error could be read one way here and
            // another way by whatever else sees the address.
            (
                vec![("code", "c"), ("code", "d"), ("state", "st")],
                false,
                OAuthError::CallbackMalformed,
            ),
            (
                vec![("code", "c"), ("state", "st"), iss, iss],
                true,
                OAuthError::CallbackMalformed,
            ),
            (
                vec![
                    ("state", "st"),
                    ("error", "access_denied"),
                    ("error", "server_error"),
                ],
                false,
                OAuthError::CallbackMalformed,
            ),
            (
                vec![("code", "c"), ("state", "other")],
                false,
                OAuthError::StateMismatch,
            ),
            (
                vec![("code", "c"), ("state", "st")],
                true,
                OAuthError::IssuerParameterMissing,
            ),
            (
                vec![
                    ("code", "c"),
                    ("state", "st"),
                    ("iss", "https://evil.example.com"),
                ],
                false,
                OAuthError::IssuerParameterMismatch,
            ),
            (
                vec![
                    ("code", "c"),
                    ("state", "st"),
                    ("iss", "https://idp.example.com/"),
                ],
                true,
                OAuthError::IssuerParameterMismatch,
            ),
            (
                vec![("state", "st"), iss],
                true,
                OAuthError::CallbackMalformed,
            ),
            (
                vec![("code", ""), ("state", "st"), iss],
                true,
                OAuthError::CallbackMalformed,
            ),
        ];
        for (params, required, expected) in cases {
            assert_eq!(
                read_callback(&server(required), &pairs(&params), &state).unwrap_err(),
                expected,
                "{params:?}"
            );
        }
    }

    #[test]
    fn callback_error_response_is_checked_for_state_and_iss_first() {
        let state = Secret::new("st");
        let refused = read_callback(
            &server(true),
            &pairs(&[
                ("error", "access_denied"),
                ("error_description", "User said\nno"),
                ("state", "st"),
                ("iss", "https://idp.example.com"),
            ]),
            &state,
        )
        .unwrap_err();
        assert_eq!(
            refused,
            OAuthError::AuthorizationRefused {
                code: ProviderErrorCode::AccessDenied,
                description: Some("User saidno".into()),
            }
        );
        assert_eq!(
            read_callback(
                &server(true),
                &pairs(&[("error", "access_denied"), ("state", "st")]),
                &state,
            )
            .unwrap_err(),
            OAuthError::IssuerParameterMissing
        );
        assert_eq!(
            read_callback(
                &server(false),
                &pairs(&[("error", "access_denied"), ("state", "x")]),
                &state,
            )
            .unwrap_err(),
            OAuthError::StateMismatch
        );
    }

    #[test]
    fn token_response_parsing() {
        let parse = |value: serde_json::Value| {
            let body = serde_json::to_vec(&value).unwrap();
            parse_token_response(scryer_codec::json::from_slice(&body).unwrap())
        };
        let mut ok = parse(serde_json::json!({
            "access_token": "at", "token_type": "bearer", "expires_in": 300,
            "id_token": "a.b.c", "refresh_token": "rt"
        }))
        .unwrap();
        assert_eq!(ok.expires_in, Some(300));
        let debug = format!("{ok:?}");
        assert!(!debug.contains("a.b.c") && !debug.contains("rt\"") && debug.contains("id_token"));
        assert_eq!(ok.take_id_token().unwrap().expose(), "a.b.c");
        assert!(ok.take_id_token().is_none());

        // A field of another type reads as absent; an unknown one is skipped.
        let ok = parse(serde_json::json!({
            "access_token": "at", "token_type": "Bearer", "expires_in": "300",
            "refresh_token": 5, "scope": ["a"], "id_token": 1, "other": {"x": 1}
        }))
        .unwrap();
        assert_eq!(ok.expires_in, None);
        assert!(ok.refresh_token.is_none() && ok.scope.is_none());
        let mut ok = ok;
        assert!(ok.take_id_token().is_none());

        for bad in [
            serde_json::json!({"token_type": "Bearer"}),
            serde_json::json!({"access_token": "", "token_type": "Bearer"}),
            serde_json::json!({"access_token": "at"}),
            serde_json::json!({"access_token": "at", "token_type": "mac"}),
            serde_json::json!({"access_token": 7, "token_type": "Bearer"}),
        ] {
            assert_eq!(parse(bad).unwrap_err(), OAuthError::TokenResponseInvalid);
        }
    }
}
