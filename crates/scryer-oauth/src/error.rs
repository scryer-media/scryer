//! The one error type of this crate, and the stable reason code of each
//! condition. Codes of the OAuth 2 layers (`pkce`, `client`) start with
//! `OAUTH_`; codes of the OpenID Connect layer start with `OIDC_`.
//!
//! A caller decides from [`OAuthError::reason`], never from the sentence. A
//! code names the condition, not the wording, and is API once released:
//! reword a sentence freely, but never rename, reuse or repurpose a code.
//!
//! No error carries a secret, a token, an authorization code or a response
//! body. The only provider text kept is the optional `error_description` of a
//! refusal, cut short and stripped of control characters, for logs only.

use std::fmt;

/// Stable reason codes, one per condition.
pub mod reason {
    /// The issuer is not an absolute `https` URL without query or fragment
    /// (plain `http` is accepted for loopback hosts only).
    pub const ISSUER_INVALID: &str = "OIDC_ISSUER_INVALID";
    /// The client id is empty or too long.
    pub const CLIENT_ID_INVALID: &str = "OAUTH_CLIENT_ID_INVALID";
    /// The client secret is empty.
    pub const CLIENT_SECRET_INVALID: &str = "OAUTH_CLIENT_SECRET_INVALID";
    /// The callback address is not an absolute `http` or `https` URL without
    /// credentials or fragment.
    pub const REDIRECT_URI_INVALID: &str = "OAUTH_REDIRECT_URI_INVALID";
    /// An extra scope is not a valid scope token.
    pub const SCOPE_INVALID: &str = "OAUTH_SCOPE_INVALID";
    /// The groups claim name is empty, too long, or names a claim that is not
    /// allowed to carry groups.
    pub const GROUPS_CLAIM_NAME_INVALID: &str = "OIDC_GROUPS_CLAIM_NAME_INVALID";
    /// A provider endpoint is not an absolute `https` URL (plain `http` is
    /// accepted for loopback hosts only), or carries credentials or a fragment.
    pub const ENDPOINT_INVALID: &str = "OAUTH_ENDPOINT_INVALID";
    /// A PKCE code verifier is not 43 to 128 unreserved characters.
    pub const PKCE_VERIFIER_INVALID: &str = "OAUTH_PKCE_VERIFIER_INVALID";
    /// A PKCE S256 code challenge is not 43 base64url characters.
    pub const PKCE_CHALLENGE_INVALID: &str = "OAUTH_PKCE_CHALLENGE_INVALID";
    /// The private CA certificate could not be read.
    pub const CA_CERTIFICATE_INVALID: &str = "OAUTH_CA_CERTIFICATE_INVALID";
    /// The provider could not be reached.
    pub const PROVIDER_UNREACHABLE: &str = "OAUTH_PROVIDER_UNREACHABLE";
    /// The provider did not answer in time.
    pub const PROVIDER_TIMEOUT: &str = "OAUTH_PROVIDER_TIMEOUT";
    /// A fetch from this endpoint failed moments ago; no new request is
    /// made until a short wait has passed.
    pub const PROVIDER_UNAVAILABLE: &str = "OAUTH_PROVIDER_UNAVAILABLE";
    /// The provider answered with an unexpected HTTP status.
    pub const PROVIDER_HTTP_STATUS: &str = "OAUTH_PROVIDER_HTTP_STATUS";
    /// The provider's answer is larger than the limit for that endpoint.
    pub const RESPONSE_TOO_LARGE: &str = "OAUTH_RESPONSE_TOO_LARGE";
    /// The provider's answer is not the JSON the protocol requires.
    pub const RESPONSE_MALFORMED: &str = "OAUTH_RESPONSE_MALFORMED";
    /// The discovery document lacks a required field or carries an invalid one.
    pub const DISCOVERY_INVALID: &str = "OIDC_DISCOVERY_INVALID";
    /// The discovery document names another issuer.
    pub const DISCOVERY_ISSUER_MISMATCH: &str = "OIDC_DISCOVERY_ISSUER_MISMATCH";
    /// The provider does not offer something this client needs.
    pub const DISCOVERY_UNSUPPORTED: &str = "OIDC_DISCOVERY_UNSUPPORTED";
    /// The provider's key set holds no usable signing key.
    pub const JWKS_INVALID: &str = "OIDC_JWKS_INVALID";
    /// No key of the provider matches the token.
    pub const KEY_UNKNOWN: &str = "OIDC_KEY_UNKNOWN";
    /// The callback is missing a parameter or repeats one.
    pub const CALLBACK_MALFORMED: &str = "OAUTH_CALLBACK_MALFORMED";
    /// The callback's `state` is not the one this sign-in was started with.
    pub const STATE_MISMATCH: &str = "OAUTH_STATE_MISMATCH";
    /// The provider announces the `iss` response parameter, and the callback
    /// lacks it.
    pub const ISS_PARAMETER_MISSING: &str = "OAUTH_ISS_PARAMETER_MISSING";
    /// The callback's `iss` parameter names another issuer.
    pub const ISS_PARAMETER_MISMATCH: &str = "OAUTH_ISS_PARAMETER_MISMATCH";
    /// The provider refused the authorization request.
    pub const AUTHORIZATION_REFUSED: &str = "OAUTH_AUTHORIZATION_REFUSED";
    /// The provider refused the code exchange.
    pub const TOKEN_REQUEST_REFUSED: &str = "OAUTH_TOKEN_REQUEST_REFUSED";
    /// The token response lacks the ID token or is not a Bearer response.
    pub const TOKEN_RESPONSE_INVALID: &str = "OAUTH_TOKEN_RESPONSE_INVALID";
    /// The token is not a well-formed signed JWT.
    pub const TOKEN_MALFORMED: &str = "OIDC_TOKEN_MALFORMED";
    /// The token's header carries a field this client does not process.
    pub const TOKEN_HEADER_UNSUPPORTED: &str = "OIDC_TOKEN_HEADER_UNSUPPORTED";
    /// The token's `typ` header is wrong for its use.
    pub const TOKEN_TYPE_REJECTED: &str = "OIDC_TOKEN_TYPE_REJECTED";
    /// The token's algorithm is not an allowed asymmetric one.
    pub const TOKEN_ALGORITHM_REJECTED: &str = "OIDC_TOKEN_ALGORITHM_REJECTED";
    /// The token's signature does not verify.
    pub const TOKEN_SIGNATURE_INVALID: &str = "OIDC_TOKEN_SIGNATURE_INVALID";
    /// The token's `iss` is not the provider's issuer.
    pub const TOKEN_ISSUER_MISMATCH: &str = "OIDC_TOKEN_ISSUER_MISMATCH";
    /// The token's `aud` does not include this client.
    pub const TOKEN_AUDIENCE_MISMATCH: &str = "OIDC_TOKEN_AUDIENCE_MISMATCH";
    /// The token's `azp` is missing where required, or is another client.
    pub const TOKEN_AZP_MISMATCH: &str = "OIDC_TOKEN_AZP_MISMATCH";
    /// The token has expired.
    pub const TOKEN_EXPIRED: &str = "OIDC_TOKEN_EXPIRED";
    /// The token's `iat` or `nbf` is in the future.
    pub const TOKEN_NOT_YET_VALID: &str = "OIDC_TOKEN_NOT_YET_VALID";
    /// The token was issued longer ago than its use allows.
    pub const TOKEN_TOO_OLD: &str = "OIDC_TOKEN_TOO_OLD";
    /// A claim the token must carry is missing.
    pub const TOKEN_CLAIM_MISSING: &str = "OIDC_TOKEN_CLAIM_MISSING";
    /// A claim has the wrong type or an out-of-range value.
    pub const TOKEN_CLAIM_INVALID: &str = "OIDC_TOKEN_CLAIM_INVALID";
    /// The ID token's `nonce` is not the one this sign-in was started with.
    pub const NONCE_MISMATCH: &str = "OIDC_NONCE_MISMATCH";
    /// The ID token's `at_hash` does not match the access token.
    pub const AT_HASH_MISMATCH: &str = "OIDC_AT_HASH_MISMATCH";
    /// `max_age` was requested and the provider's sign-in is older than it.
    pub const AUTH_TIME_TOO_OLD: &str = "OIDC_AUTH_TIME_TOO_OLD";
    /// A fresh sign-in was required and the provider's sign-in happened
    /// before the request began.
    pub const AUTH_TIME_BEFORE_REQUEST: &str = "OIDC_AUTH_TIME_BEFORE_REQUEST";
    /// The UserInfo `sub` is not the ID token's `sub`.
    pub const USERINFO_SUBJECT_MISMATCH: &str = "OIDC_USERINFO_SUBJECT_MISMATCH";
    /// The UserInfo answer is a signed or encrypted JWT, which this client
    /// does not request.
    pub const USERINFO_FORMAT_UNSUPPORTED: &str = "OIDC_USERINFO_FORMAT_UNSUPPORTED";
    /// The provider offers no RP-initiated logout.
    pub const LOGOUT_NOT_SUPPORTED: &str = "OIDC_LOGOUT_NOT_SUPPORTED";
    /// The post-logout address is not an absolute `http` or `https` URL.
    pub const POST_LOGOUT_REDIRECT_INVALID: &str = "OIDC_POST_LOGOUT_REDIRECT_INVALID";
    /// The logout token's `events` claim lacks the back-channel logout event.
    pub const LOGOUT_TOKEN_EVENT_MISSING: &str = "OIDC_LOGOUT_TOKEN_EVENT_MISSING";
    /// The logout token carries a `nonce`, which it must not.
    pub const LOGOUT_TOKEN_NONCE_PRESENT: &str = "OIDC_LOGOUT_TOKEN_NONCE_PRESENT";
    /// The logout token carries neither `sub` nor `sid`.
    pub const LOGOUT_TOKEN_SUBJECT_MISSING: &str = "OIDC_LOGOUT_TOKEN_SUBJECT_MISSING";
    /// The logout token names a provider session only, with no `sub`.
    pub const LOGOUT_TOKEN_SESSION_ONLY: &str = "OIDC_LOGOUT_TOKEN_SESSION_ONLY";
    /// Secure random bytes could not be drawn.
    pub const RANDOM_UNAVAILABLE: &str = "OAUTH_RANDOM_UNAVAILABLE";

    /// Every code, for tests and for clients that keep a translation table.
    pub const ALL: &[&str] = &[
        ISSUER_INVALID,
        CLIENT_ID_INVALID,
        CLIENT_SECRET_INVALID,
        REDIRECT_URI_INVALID,
        SCOPE_INVALID,
        ENDPOINT_INVALID,
        PKCE_VERIFIER_INVALID,
        PKCE_CHALLENGE_INVALID,
        GROUPS_CLAIM_NAME_INVALID,
        CA_CERTIFICATE_INVALID,
        PROVIDER_UNREACHABLE,
        PROVIDER_TIMEOUT,
        PROVIDER_UNAVAILABLE,
        PROVIDER_HTTP_STATUS,
        RESPONSE_TOO_LARGE,
        RESPONSE_MALFORMED,
        DISCOVERY_INVALID,
        DISCOVERY_ISSUER_MISMATCH,
        DISCOVERY_UNSUPPORTED,
        JWKS_INVALID,
        KEY_UNKNOWN,
        CALLBACK_MALFORMED,
        STATE_MISMATCH,
        ISS_PARAMETER_MISSING,
        ISS_PARAMETER_MISMATCH,
        AUTHORIZATION_REFUSED,
        TOKEN_REQUEST_REFUSED,
        TOKEN_RESPONSE_INVALID,
        TOKEN_MALFORMED,
        TOKEN_HEADER_UNSUPPORTED,
        TOKEN_TYPE_REJECTED,
        TOKEN_ALGORITHM_REJECTED,
        TOKEN_SIGNATURE_INVALID,
        TOKEN_ISSUER_MISMATCH,
        TOKEN_AUDIENCE_MISMATCH,
        TOKEN_AZP_MISMATCH,
        TOKEN_EXPIRED,
        TOKEN_NOT_YET_VALID,
        TOKEN_TOO_OLD,
        TOKEN_CLAIM_MISSING,
        TOKEN_CLAIM_INVALID,
        NONCE_MISMATCH,
        AT_HASH_MISMATCH,
        AUTH_TIME_TOO_OLD,
        AUTH_TIME_BEFORE_REQUEST,
        USERINFO_SUBJECT_MISMATCH,
        USERINFO_FORMAT_UNSUPPORTED,
        LOGOUT_NOT_SUPPORTED,
        POST_LOGOUT_REDIRECT_INVALID,
        LOGOUT_TOKEN_EVENT_MISSING,
        LOGOUT_TOKEN_NONCE_PRESENT,
        LOGOUT_TOKEN_SUBJECT_MISSING,
        LOGOUT_TOKEN_SESSION_ONLY,
        RANDOM_UNAVAILABLE,
    ];
}

/// The provider endpoint an HTTP failure happened at, so a settings check
/// can name the failing step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Endpoint {
    Discovery,
    Jwks,
    Token,
    UserInfo,
}

impl Endpoint {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Discovery => "discovery",
            Self::Jwks => "jwks",
            Self::Token => "token",
            Self::UserInfo => "userinfo",
        }
    }
}

impl fmt::Display for Endpoint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The registered OAuth 2.0 and OpenID Connect error codes a provider may
/// return in an authorization or token error response. These are protocol
/// values, not prose; anything else is [`ProviderErrorCode::Other`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProviderErrorCode {
    InvalidRequest,
    UnauthorizedClient,
    AccessDenied,
    UnsupportedResponseType,
    InvalidScope,
    ServerError,
    TemporarilyUnavailable,
    InteractionRequired,
    LoginRequired,
    AccountSelectionRequired,
    ConsentRequired,
    InvalidRequestUri,
    InvalidRequestObject,
    RequestNotSupported,
    RequestUriNotSupported,
    RegistrationNotSupported,
    InvalidClient,
    InvalidGrant,
    UnsupportedGrantType,
    Other,
}

impl ProviderErrorCode {
    pub fn from_protocol(value: &str) -> Self {
        match value {
            "invalid_request" => Self::InvalidRequest,
            "unauthorized_client" => Self::UnauthorizedClient,
            "access_denied" => Self::AccessDenied,
            "unsupported_response_type" => Self::UnsupportedResponseType,
            "invalid_scope" => Self::InvalidScope,
            "server_error" => Self::ServerError,
            "temporarily_unavailable" => Self::TemporarilyUnavailable,
            "interaction_required" => Self::InteractionRequired,
            "login_required" => Self::LoginRequired,
            "account_selection_required" => Self::AccountSelectionRequired,
            "consent_required" => Self::ConsentRequired,
            "invalid_request_uri" => Self::InvalidRequestUri,
            "invalid_request_object" => Self::InvalidRequestObject,
            "request_not_supported" => Self::RequestNotSupported,
            "request_uri_not_supported" => Self::RequestUriNotSupported,
            "registration_not_supported" => Self::RegistrationNotSupported,
            "invalid_client" => Self::InvalidClient,
            "invalid_grant" => Self::InvalidGrant,
            "unsupported_grant_type" => Self::UnsupportedGrantType,
            _ => Self::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::InvalidRequest => "invalid_request",
            Self::UnauthorizedClient => "unauthorized_client",
            Self::AccessDenied => "access_denied",
            Self::UnsupportedResponseType => "unsupported_response_type",
            Self::InvalidScope => "invalid_scope",
            Self::ServerError => "server_error",
            Self::TemporarilyUnavailable => "temporarily_unavailable",
            Self::InteractionRequired => "interaction_required",
            Self::LoginRequired => "login_required",
            Self::AccountSelectionRequired => "account_selection_required",
            Self::ConsentRequired => "consent_required",
            Self::InvalidRequestUri => "invalid_request_uri",
            Self::InvalidRequestObject => "invalid_request_object",
            Self::RequestNotSupported => "request_not_supported",
            Self::RequestUriNotSupported => "request_uri_not_supported",
            Self::RegistrationNotSupported => "registration_not_supported",
            Self::InvalidClient => "invalid_client",
            Self::InvalidGrant => "invalid_grant",
            Self::UnsupportedGrantType => "unsupported_grant_type",
            Self::Other => "other",
        }
    }
}

/// The longest provider `error_description` kept, in characters.
const MAX_DESCRIPTION_CHARS: usize = 200;

/// Keeps a provider's `error_description` safe to log: printable characters
/// only, cut to a fixed length. Never used to decide anything.
pub(crate) fn sanitize_description(raw: Option<&str>) -> Option<String> {
    let cleaned: String = raw?
        .chars()
        .filter(|c| !c.is_control())
        .take(MAX_DESCRIPTION_CHARS)
        .collect();
    let trimmed = cleaned.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

/// Every way this crate refuses. Match on the variant or on [`Self::reason`].
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum OAuthError {
    #[error("the issuer must be an absolute https URL without query or fragment")]
    IssuerInvalid,
    #[error("the client id is invalid")]
    ClientIdInvalid,
    #[error("the client secret is empty")]
    ClientSecretInvalid,
    #[error("the callback address is invalid")]
    RedirectUriInvalid,
    #[error("an extra scope is not a valid scope")]
    ScopeInvalid,
    #[error("a provider endpoint address is invalid")]
    EndpointInvalid,
    #[error("the PKCE code verifier is invalid")]
    PkceVerifierInvalid,
    #[error("the PKCE code challenge is invalid")]
    PkceChallengeInvalid,
    #[error("the groups claim name is not allowed")]
    GroupsClaimNameInvalid,
    #[error("the CA certificate could not be read")]
    CaCertificateInvalid,
    #[error("the provider's {endpoint} endpoint could not be reached")]
    ProviderUnreachable { endpoint: Endpoint },
    #[error("the provider's {endpoint} endpoint did not answer in time")]
    ProviderTimeout { endpoint: Endpoint },
    #[error("the provider's {endpoint} endpoint failed moments ago; retry shortly")]
    ProviderUnavailable { endpoint: Endpoint },
    #[error("the provider's {endpoint} endpoint answered with HTTP status {status}")]
    ProviderHttpStatus { endpoint: Endpoint, status: u16 },
    #[error("the provider's {endpoint} answer is larger than {limit} bytes")]
    ResponseTooLarge { endpoint: Endpoint, limit: usize },
    #[error("the provider's {endpoint} answer is malformed")]
    ResponseMalformed { endpoint: Endpoint },
    #[error("the discovery document has a missing or invalid {field}")]
    DiscoveryInvalid { field: &'static str },
    #[error("the discovery document names another issuer")]
    DiscoveryIssuerMismatch,
    #[error("the provider does not support {feature}")]
    DiscoveryUnsupported { feature: &'static str },
    #[error("the provider's key set holds no usable signing key")]
    JwksInvalid,
    #[error("no provider key matches the token")]
    KeyUnknown,
    #[error("the sign-in callback is malformed")]
    CallbackMalformed,
    #[error("the sign-in callback does not belong to this sign-in")]
    StateMismatch,
    #[error("the sign-in callback lacks the issuer parameter")]
    IssuerParameterMissing,
    #[error("the sign-in callback names another issuer")]
    IssuerParameterMismatch,
    #[error("the provider refused the sign-in ({})", code.as_str())]
    AuthorizationRefused {
        code: ProviderErrorCode,
        description: Option<String>,
    },
    #[error("the provider refused the code exchange ({})", code.as_str())]
    TokenRequestRefused {
        code: ProviderErrorCode,
        status: u16,
        description: Option<String>,
    },
    #[error("the token response is invalid")]
    TokenResponseInvalid,
    #[error("the token is malformed")]
    TokenMalformed,
    #[error("the token header carries an unsupported field")]
    TokenHeaderUnsupported,
    #[error("the token type is wrong for its use")]
    TokenTypeRejected,
    #[error("the token algorithm is not allowed")]
    TokenAlgorithmRejected,
    #[error("the token signature is invalid")]
    TokenSignatureInvalid,
    #[error("the token was issued by another issuer")]
    TokenIssuerMismatch,
    #[error("the token was issued for another client")]
    TokenAudienceMismatch,
    #[error("the token's authorized party is not this client")]
    TokenAzpMismatch,
    #[error("the token has expired")]
    TokenExpired,
    #[error("the token is not valid yet")]
    TokenNotYetValid,
    #[error("the token is too old")]
    TokenTooOld,
    #[error("the token lacks the {claim} claim")]
    TokenClaimMissing { claim: &'static str },
    #[error("the token's {claim} claim is invalid")]
    TokenClaimInvalid { claim: &'static str },
    #[error("the token does not belong to this sign-in")]
    NonceMismatch,
    #[error("the token's access token hash does not match")]
    AtHashMismatch,
    #[error("the provider sign-in is older than requested")]
    AuthTimeTooOld,
    #[error("the provider sign-in happened before the request began")]
    AuthTimeBeforeRequest,
    #[error("the user info belongs to another subject")]
    UserInfoSubjectMismatch,
    #[error("the user info answer is in an unsupported format")]
    UserInfoFormatUnsupported,
    #[error("the provider does not offer logout")]
    LogoutNotSupported,
    #[error("the post-logout address is invalid")]
    PostLogoutRedirectInvalid,
    #[error("the logout token lacks the back-channel logout event")]
    LogoutTokenEventMissing,
    #[error("the logout token carries a nonce")]
    LogoutTokenNoncePresent,
    #[error("the logout token names neither a subject nor a session")]
    LogoutTokenSubjectMissing,
    #[error("the logout token names a provider session only")]
    LogoutTokenSessionOnly,
    #[error("secure random bytes are unavailable")]
    RandomUnavailable,
}

impl OAuthError {
    /// The stable reason code for this condition.
    pub fn reason(&self) -> &'static str {
        use reason as r;
        match self {
            Self::IssuerInvalid => r::ISSUER_INVALID,
            Self::ClientIdInvalid => r::CLIENT_ID_INVALID,
            Self::ClientSecretInvalid => r::CLIENT_SECRET_INVALID,
            Self::RedirectUriInvalid => r::REDIRECT_URI_INVALID,
            Self::ScopeInvalid => r::SCOPE_INVALID,
            Self::EndpointInvalid => r::ENDPOINT_INVALID,
            Self::PkceVerifierInvalid => r::PKCE_VERIFIER_INVALID,
            Self::PkceChallengeInvalid => r::PKCE_CHALLENGE_INVALID,
            Self::GroupsClaimNameInvalid => r::GROUPS_CLAIM_NAME_INVALID,
            Self::CaCertificateInvalid => r::CA_CERTIFICATE_INVALID,
            Self::ProviderUnreachable { .. } => r::PROVIDER_UNREACHABLE,
            Self::ProviderTimeout { .. } => r::PROVIDER_TIMEOUT,
            Self::ProviderUnavailable { .. } => r::PROVIDER_UNAVAILABLE,
            Self::ProviderHttpStatus { .. } => r::PROVIDER_HTTP_STATUS,
            Self::ResponseTooLarge { .. } => r::RESPONSE_TOO_LARGE,
            Self::ResponseMalformed { .. } => r::RESPONSE_MALFORMED,
            Self::DiscoveryInvalid { .. } => r::DISCOVERY_INVALID,
            Self::DiscoveryIssuerMismatch => r::DISCOVERY_ISSUER_MISMATCH,
            Self::DiscoveryUnsupported { .. } => r::DISCOVERY_UNSUPPORTED,
            Self::JwksInvalid => r::JWKS_INVALID,
            Self::KeyUnknown => r::KEY_UNKNOWN,
            Self::CallbackMalformed => r::CALLBACK_MALFORMED,
            Self::StateMismatch => r::STATE_MISMATCH,
            Self::IssuerParameterMissing => r::ISS_PARAMETER_MISSING,
            Self::IssuerParameterMismatch => r::ISS_PARAMETER_MISMATCH,
            Self::AuthorizationRefused { .. } => r::AUTHORIZATION_REFUSED,
            Self::TokenRequestRefused { .. } => r::TOKEN_REQUEST_REFUSED,
            Self::TokenResponseInvalid => r::TOKEN_RESPONSE_INVALID,
            Self::TokenMalformed => r::TOKEN_MALFORMED,
            Self::TokenHeaderUnsupported => r::TOKEN_HEADER_UNSUPPORTED,
            Self::TokenTypeRejected => r::TOKEN_TYPE_REJECTED,
            Self::TokenAlgorithmRejected => r::TOKEN_ALGORITHM_REJECTED,
            Self::TokenSignatureInvalid => r::TOKEN_SIGNATURE_INVALID,
            Self::TokenIssuerMismatch => r::TOKEN_ISSUER_MISMATCH,
            Self::TokenAudienceMismatch => r::TOKEN_AUDIENCE_MISMATCH,
            Self::TokenAzpMismatch => r::TOKEN_AZP_MISMATCH,
            Self::TokenExpired => r::TOKEN_EXPIRED,
            Self::TokenNotYetValid => r::TOKEN_NOT_YET_VALID,
            Self::TokenTooOld => r::TOKEN_TOO_OLD,
            Self::TokenClaimMissing { .. } => r::TOKEN_CLAIM_MISSING,
            Self::TokenClaimInvalid { .. } => r::TOKEN_CLAIM_INVALID,
            Self::NonceMismatch => r::NONCE_MISMATCH,
            Self::AtHashMismatch => r::AT_HASH_MISMATCH,
            Self::AuthTimeTooOld => r::AUTH_TIME_TOO_OLD,
            Self::AuthTimeBeforeRequest => r::AUTH_TIME_BEFORE_REQUEST,
            Self::UserInfoSubjectMismatch => r::USERINFO_SUBJECT_MISMATCH,
            Self::UserInfoFormatUnsupported => r::USERINFO_FORMAT_UNSUPPORTED,
            Self::LogoutNotSupported => r::LOGOUT_NOT_SUPPORTED,
            Self::PostLogoutRedirectInvalid => r::POST_LOGOUT_REDIRECT_INVALID,
            Self::LogoutTokenEventMissing => r::LOGOUT_TOKEN_EVENT_MISSING,
            Self::LogoutTokenNoncePresent => r::LOGOUT_TOKEN_NONCE_PRESENT,
            Self::LogoutTokenSubjectMissing => r::LOGOUT_TOKEN_SUBJECT_MISSING,
            Self::LogoutTokenSessionOnly => r::LOGOUT_TOKEN_SESSION_ONLY,
            Self::RandomUnavailable => r::RANDOM_UNAVAILABLE,
        }
    }

    /// The endpoint an HTTP failure happened at, if this is one.
    pub fn endpoint(&self) -> Option<Endpoint> {
        match self {
            Self::ProviderUnreachable { endpoint }
            | Self::ProviderTimeout { endpoint }
            | Self::ProviderUnavailable { endpoint }
            | Self::ProviderHttpStatus { endpoint, .. }
            | Self::ResponseTooLarge { endpoint, .. }
            | Self::ResponseMalformed { endpoint } => Some(*endpoint),
            Self::TokenRequestRefused { .. } | Self::TokenResponseInvalid => Some(Endpoint::Token),
            Self::UserInfoSubjectMismatch | Self::UserInfoFormatUnsupported => {
                Some(Endpoint::UserInfo)
            }
            Self::DiscoveryInvalid { .. }
            | Self::DiscoveryIssuerMismatch
            | Self::DiscoveryUnsupported { .. } => Some(Endpoint::Discovery),
            Self::JwksInvalid => Some(Endpoint::Jwks),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::*;

    #[test]
    fn reason_codes_are_distinct_prefixed_and_screaming_snake() {
        let distinct = reason::ALL.iter().collect::<BTreeSet<_>>();
        assert_eq!(
            distinct.len(),
            reason::ALL.len(),
            "a reason is listed twice"
        );
        for code in reason::ALL {
            assert!(
                code.starts_with("OIDC_") || code.starts_with("OAUTH_"),
                "{code} lacks the OAUTH_ or OIDC_ prefix"
            );
            assert!(
                code.chars()
                    .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_'),
                "{code} is not SCREAMING_SNAKE"
            );
        }
    }

    #[test]
    fn descriptions_are_cut_and_stripped() {
        let long = "x".repeat(500);
        assert_eq!(
            sanitize_description(Some(&long)).map(|d| d.len()),
            Some(MAX_DESCRIPTION_CHARS)
        );
        assert_eq!(
            sanitize_description(Some("bad\r\nline\u{1b}[31m")).as_deref(),
            Some("badline[31m")
        );
        assert_eq!(sanitize_description(Some(" \n ")), None);
    }
}
