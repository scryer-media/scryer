//! Signed JWT checks for ID tokens (OpenID Connect Core 1.0 section 3.1.3.7)
//! and logout tokens (Back-Channel Logout 1.0 section 2.6), following
//! RFC 8725.

use std::collections::HashSet;

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jsonwebtoken::DecodingKey;
use scryer_codec::json::lenient::StringOrNumber;

use crate::error::OAuthError;
use crate::oidc::keys::SigningAlgorithm;
use crate::secret::Secret;

pub(crate) type Object = serde_json::Map<String, serde_json::Value>;

/// The clock difference allowed between Scryer and the provider, in seconds.
pub const CLOCK_SKEW_SECS: i64 = 60;
/// The longest token accepted, in bytes; sized so a groups claim at the
/// count limit fits.
pub const MAX_TOKEN_LEN: usize = 2 * 1024 * 1024;
/// The longest `sub` accepted (OpenID Connect Core 1.0 section 2).
const MAX_SUBJECT_LEN: usize = 255;
/// The longest `sid` or `jti` accepted.
const MAX_IDENTIFIER_LEN: usize = 512;

/// The parts of a JWS header this client reads.
#[derive(Debug)]
pub(crate) struct Header {
    pub alg: SigningAlgorithm,
    pub kid: Option<String>,
    pub typ: Option<String>,
}

/// Reads and checks a compact JWS header before any key is looked up: three
/// segments, an allowed asymmetric algorithm the provider also uses, and no
/// critical extensions.
pub(crate) fn read_header(token: &str, allowed: &[SigningAlgorithm]) -> Result<Header, OAuthError> {
    if token.is_empty() || token.len() > MAX_TOKEN_LEN {
        return Err(OAuthError::TokenMalformed);
    }
    let segments: Vec<&str> = token.split('.').collect();
    if segments.len() != 3 || segments.iter().any(|segment| segment.is_empty()) {
        return Err(OAuthError::TokenMalformed);
    }
    let raw = URL_SAFE_NO_PAD
        .decode(segments[0])
        .map_err(|_| OAuthError::TokenMalformed)?;
    let header: HeaderWire =
        scryer_codec::json::from_slice(&raw).map_err(|_| OAuthError::TokenMalformed)?;
    let StringOrNumber::String(alg) = &header.alg else {
        return Err(OAuthError::TokenMalformed);
    };
    let alg = SigningAlgorithm::from_protocol(alg)
        .filter(|alg| allowed.contains(alg))
        .ok_or(OAuthError::TokenAlgorithmRejected)?;
    if header.crit {
        return Err(OAuthError::TokenHeaderUnsupported);
    }
    let optional_text = |member: StringOrNumber| match member {
        StringOrNumber::Absent => Ok(None),
        StringOrNumber::String(value) => Ok(Some(value)),
        StringOrNumber::Number(_) | StringOrNumber::Other => Err(OAuthError::TokenMalformed),
    };
    Ok(Header {
        alg,
        kid: optional_text(header.kid)?,
        typ: optional_text(header.typ)?,
    })
}

/// A JWS header as sent: an object with no repeated member name (so it
/// cannot be read one way here and another way elsewhere), holding the
/// members this client reads. `crit` is only noted as present, whatever its
/// value; every other member is skipped unread.
#[derive(Default)]
struct HeaderWire {
    alg: StringOrNumber,
    kid: StringOrNumber,
    typ: StringOrNumber,
    crit: bool,
}

impl<'de> serde::Deserialize<'de> for HeaderWire {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct HeaderVisitor;

        impl<'de> serde::de::Visitor<'de> for HeaderVisitor {
            type Value = HeaderWire;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a JSON object without repeated member names")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<HeaderWire, A::Error> {
                let mut header = HeaderWire::default();
                // Grows with the header's members; the token length bounds it.
                let mut seen = HashSet::new();
                while let Some(name) = map.next_key::<String>()? {
                    match name.as_str() {
                        "alg" => header.alg = map.next_value()?,
                        "kid" => header.kid = map.next_value()?,
                        "typ" => header.typ = map.next_value()?,
                        "crit" => {
                            map.next_value::<serde::de::IgnoredAny>()?;
                            header.crit = true;
                        }
                        _ => {
                            map.next_value::<serde::de::IgnoredAny>()?;
                        }
                    }
                    if !seen.insert(name) {
                        return Err(scryer_codec::json::refuse("repeated member name"));
                    }
                }
                Ok(header)
            }
        }

        deserializer.deserialize_map(HeaderVisitor)
    }
}

/// Verifies the signature with the first of `keys` that accepts it and
/// returns the claims. Every claim check is done by the caller, against a
/// clock it passes in.
pub(crate) fn verify_signature(
    token: &str,
    keys: &[DecodingKey],
    alg: SigningAlgorithm,
) -> Result<Object, OAuthError> {
    let mut validation = jsonwebtoken::Validation::new(alg.jwt());
    validation.required_spec_claims = HashSet::new();
    validation.validate_exp = false;
    validation.validate_nbf = false;
    validation.validate_aud = false;
    let mut outcome = Err(OAuthError::KeyUnknown);
    for key in keys {
        // Only the signature is wanted here; the claims are read once, below.
        outcome = jsonwebtoken::decode::<serde::de::IgnoredAny>(token, key, &validation)
            .map(|_| ())
            .map_err(|error| {
                use jsonwebtoken::errors::ErrorKind;
                match error.kind() {
                    ErrorKind::InvalidToken
                    | ErrorKind::Base64(_)
                    | ErrorKind::Json(_)
                    | ErrorKind::Utf8(_) => OAuthError::TokenMalformed,
                    ErrorKind::InvalidAlgorithm => OAuthError::TokenAlgorithmRejected,
                    _ => OAuthError::TokenSignatureInvalid,
                }
            });
        if !matches!(outcome, Err(OAuthError::TokenSignatureInvalid)) {
            break;
        }
    }
    outcome?;
    // The claims are read again, refusing duplicate member names that the
    // decoder above would settle silently (RFC 7519 section 4).
    let payload = token
        .split('.')
        .nth(1)
        .and_then(|segment| URL_SAFE_NO_PAD.decode(segment).ok())
        .ok_or(OAuthError::TokenMalformed)?;
    parse_strict_object(&payload).ok_or(OAuthError::TokenMalformed)
}

/// Parses a JSON object, refusing one that repeats a member name, so a
/// header or claim cannot be read one way here and another way elsewhere.
pub(crate) fn parse_strict_object(bytes: &[u8]) -> Option<Object> {
    scryer_codec::json::from_slice::<StrictObject>(bytes)
        .ok()
        .map(|object| object.0)
}

struct StrictObject(Object);

impl<'de> serde::Deserialize<'de> for StrictObject {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct ObjectVisitor;

        impl<'de> serde::de::Visitor<'de> for ObjectVisitor {
            type Value = StrictObject;

            fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                f.write_str("a JSON object without repeated member names")
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<StrictObject, A::Error> {
                let mut object = Object::new();
                while let Some(name) = map.next_key::<String>()? {
                    if object.contains_key(&name) {
                        return Err(scryer_codec::json::refuse("repeated member name"));
                    }
                    let value: serde_json::Value = map.next_value()?;
                    object.insert(name, value);
                }
                Ok(StrictObject(object))
            }
        }

        deserializer.deserialize_map(ObjectVisitor)
    }
}

/// The registered claims both token kinds carry, checked.
#[derive(Debug, Clone)]
pub(crate) struct Registered {
    pub issuer: String,
    pub audiences: Vec<String>,
    pub expires_at: i64,
    pub issued_at: i64,
}

/// `iss` is exactly the provider's issuer, `aud` names this client, `exp`
/// and `iat` are present, and `exp`, `iat` and `nbf` hold at `now` within
/// [`CLOCK_SKEW_SECS`].
pub(crate) fn check_registered(
    claims: &Object,
    issuer: &str,
    client_id: &str,
    now: i64,
) -> Result<Registered, OAuthError> {
    let iss = required_text(claims, "iss")?;
    if iss != issuer {
        return Err(OAuthError::TokenIssuerMismatch);
    }
    let audiences = match claims.get("aud") {
        None => return Err(OAuthError::TokenClaimMissing { claim: "aud" }),
        Some(serde_json::Value::String(aud)) => vec![aud.clone()],
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .map(|item| item.as_str().map(str::to_string))
            .collect::<Option<Vec<_>>>()
            .ok_or(OAuthError::TokenClaimInvalid { claim: "aud" })?,
        Some(_) => return Err(OAuthError::TokenClaimInvalid { claim: "aud" }),
    };
    if !audiences.iter().any(|aud| aud == client_id) {
        return Err(OAuthError::TokenAudienceMismatch);
    }
    let expires_at =
        numeric_date(claims, "exp")?.ok_or(OAuthError::TokenClaimMissing { claim: "exp" })?;
    let issued_at =
        numeric_date(claims, "iat")?.ok_or(OAuthError::TokenClaimMissing { claim: "iat" })?;
    if now >= expires_at.saturating_add(CLOCK_SKEW_SECS) {
        return Err(OAuthError::TokenExpired);
    }
    if issued_at > now.saturating_add(CLOCK_SKEW_SECS) {
        return Err(OAuthError::TokenNotYetValid);
    }
    if let Some(not_before) = numeric_date(claims, "nbf")?
        && not_before > now.saturating_add(CLOCK_SKEW_SECS)
    {
        return Err(OAuthError::TokenNotYetValid);
    }
    Ok(Registered {
        issuer: iss.to_string(),
        audiences,
        expires_at,
        issued_at,
    })
}

/// What an ID token must match besides the provider and client.
#[derive(Debug, Clone, Copy)]
pub struct IdTokenExpectations<'a> {
    /// The `nonce` sent in the authorization request.
    pub nonce: &'a Secret,
    /// The access token from the same response, for `at_hash`.
    pub access_token: Option<&'a Secret>,
    /// The `max_age` sent in the authorization request, if any.
    pub max_age: Option<u64>,
    /// The earliest acceptable `auth_time`, in Unix seconds, if the sign-in
    /// must have happened after a given moment. Checked with no clock skew
    /// allowance.
    pub min_auth_time: Option<i64>,
}

/// A verified ID token's claims.
#[derive(Clone)]
pub struct IdTokenClaims {
    pub issuer: String,
    pub subject: String,
    pub audiences: Vec<String>,
    pub expires_at: i64,
    pub issued_at: i64,
    pub auth_time: Option<i64>,
    /// The provider's session id (`sid`), when it sends one.
    pub session_id: Option<String>,
    /// Every claim of the token, for reading profile and group claims.
    pub claims: Object,
}

impl std::fmt::Debug for IdTokenClaims {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IdTokenClaims")
            .field("issuer", &self.issuer)
            .field("subject", &self.subject)
            .field("audiences", &self.audiences)
            .field("expires_at", &self.expires_at)
            .field("issued_at", &self.issued_at)
            .field("auth_time", &self.auth_time)
            .field("session_id", &self.session_id)
            .field("claim_names", &self.claims.keys().collect::<Vec<_>>())
            .finish()
    }
}

pub(crate) fn check_id_token(
    header: &Header,
    claims: Object,
    issuer: &str,
    client_id: &str,
    expected: &IdTokenExpectations<'_>,
    now: i64,
) -> Result<IdTokenClaims, OAuthError> {
    // An ID token is untyped or a plain JWT; any other type is another
    // kind of token.
    if header
        .typ
        .as_deref()
        .is_some_and(|typ| !typ.eq_ignore_ascii_case("JWT"))
    {
        return Err(OAuthError::TokenTypeRejected);
    }
    let registered = check_registered(&claims, issuer, client_id, now)?;

    // OpenID Connect Core 3.1.3.7 items 4 and 5, made strict: an azp must
    // be this client, and several audiences need one.
    match claims.get("azp") {
        None if registered.audiences.len() > 1 => return Err(OAuthError::TokenAzpMismatch),
        None => {}
        Some(serde_json::Value::String(azp)) if azp == client_id => {}
        Some(_) => return Err(OAuthError::TokenAzpMismatch),
    }

    let subject = subject(&claims)?.ok_or(OAuthError::TokenClaimMissing { claim: "sub" })?;

    match claims.get("nonce") {
        None => return Err(OAuthError::TokenClaimMissing { claim: "nonce" }),
        Some(serde_json::Value::String(nonce))
            if !expected.nonce.is_empty() && expected.nonce.matches(nonce) => {}
        Some(_) => return Err(OAuthError::NonceMismatch),
    }

    if let Some(at_hash) = claims.get("at_hash") {
        let at_hash = at_hash
            .as_str()
            .ok_or(OAuthError::TokenClaimInvalid { claim: "at_hash" })?;
        if let Some(access_token) = expected.access_token
            && !crate::secret::constant_time_eq(
                token_hash(header.alg, access_token.expose()).as_bytes(),
                at_hash.as_bytes(),
            )
        {
            return Err(OAuthError::AtHashMismatch);
        }
    }

    let auth_time = numeric_date(&claims, "auth_time")?;
    if let Some(max_age) = expected.max_age {
        let auth_time = auth_time.ok_or(OAuthError::TokenClaimMissing { claim: "auth_time" })?;
        let max_age = i64::try_from(max_age).unwrap_or(i64::MAX);
        if now.saturating_sub(auth_time) > max_age.saturating_add(CLOCK_SKEW_SECS) {
            return Err(OAuthError::AuthTimeTooOld);
        }
    }
    if let Some(min_auth_time) = expected.min_auth_time {
        let auth_time = auth_time.ok_or(OAuthError::TokenClaimMissing { claim: "auth_time" })?;
        if auth_time < min_auth_time {
            return Err(OAuthError::AuthTimeBeforeRequest);
        }
    }

    let session_id = identifier(&claims, "sid")?;
    Ok(IdTokenClaims {
        issuer: registered.issuer,
        subject,
        audiences: registered.audiences,
        expires_at: registered.expires_at,
        issued_at: registered.issued_at,
        auth_time,
        session_id,
        claims,
    })
}

/// The event a logout token must carry.
pub const BACKCHANNEL_LOGOUT_EVENT: &str = "http://schemas.openid.net/event/backchannel-logout";
/// How long after its `iat` a logout token is accepted, in seconds. The
/// specification asks providers for lifetimes of two minutes at most.
pub const LOGOUT_TOKEN_MAX_AGE_SECS: i64 = 300;

/// A verified back-channel logout request.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackChannelLogout {
    pub issuer: String,
    /// The provider's subject, when the token names one.
    pub subject: Option<String>,
    /// The provider session, when the token names one.
    pub session_id: Option<String>,
    /// The token's `jti`. Refuse a second token with the same value from
    /// the same issuer until [`Self::remember_until`].
    pub token_id: String,
    pub issued_at: i64,
    pub expires_at: i64,
}

impl BackChannelLogout {
    /// The subject, refusing a token that names only a provider session:
    /// without `sub` it cannot be tied to an account.
    pub fn require_subject(&self) -> Result<&str, OAuthError> {
        self.subject
            .as_deref()
            .ok_or(OAuthError::LogoutTokenSessionOnly)
    }

    /// The last moment, in Unix seconds, this token could be accepted; its
    /// `jti` must be remembered until then.
    pub fn remember_until(&self) -> i64 {
        self.expires_at
            .min(self.issued_at.saturating_add(LOGOUT_TOKEN_MAX_AGE_SECS))
            .saturating_add(CLOCK_SKEW_SECS)
    }
}

pub(crate) fn check_logout_token(
    header: &Header,
    claims: &Object,
    issuer: &str,
    client_id: &str,
    now: i64,
) -> Result<BackChannelLogout, OAuthError> {
    // Explicit typing is recommended, not required; an untyped or plain JWT
    // is accepted, any other type is not a logout token.
    if let Some(typ) = header.typ.as_deref()
        && !is_logout_type(typ)
        && !typ.eq_ignore_ascii_case("JWT")
    {
        return Err(OAuthError::TokenTypeRejected);
    }
    let registered = check_registered(claims, issuer, client_id, now)?;
    if now.saturating_sub(registered.issued_at) > LOGOUT_TOKEN_MAX_AGE_SECS {
        return Err(OAuthError::TokenTooOld);
    }
    let subject = subject(claims)?;
    let session_id = identifier(claims, "sid")?;
    if subject.is_none() && session_id.is_none() {
        return Err(OAuthError::LogoutTokenSubjectMissing);
    }
    let has_event = claims
        .get("events")
        .and_then(serde_json::Value::as_object)
        .and_then(|events| events.get(BACKCHANNEL_LOGOUT_EVENT))
        .is_some_and(serde_json::Value::is_object);
    if !has_event {
        return Err(OAuthError::LogoutTokenEventMissing);
    }
    if claims.contains_key("nonce") {
        return Err(OAuthError::LogoutTokenNoncePresent);
    }
    let token_id =
        identifier(claims, "jti")?.ok_or(OAuthError::TokenClaimMissing { claim: "jti" })?;
    Ok(BackChannelLogout {
        issuer: registered.issuer,
        subject,
        session_id,
        token_id,
        issued_at: registered.issued_at,
        expires_at: registered.expires_at,
    })
}

fn is_logout_type(typ: &str) -> bool {
    typ.eq_ignore_ascii_case("logout+jwt") || typ.eq_ignore_ascii_case("application/logout+jwt")
}

/// `at_hash` of `access_token`: base64url of the left half of its hash.
// OpenID Connect Core 1.0 section 3.1.3.6 fixes the hash to the one of the
// token's signature algorithm.
#[allow(clippy::disallowed_methods)]
fn token_hash(alg: SigningAlgorithm, access_token: &str) -> String {
    let digest = aws_lc_rs::digest::digest(alg.token_hash(), access_token.as_bytes());
    let bytes = digest.as_ref();
    URL_SAFE_NO_PAD.encode(&bytes[..bytes.len() / 2])
}

fn required_text<'a>(claims: &'a Object, claim: &'static str) -> Result<&'a str, OAuthError> {
    match claims.get(claim) {
        None => Err(OAuthError::TokenClaimMissing { claim }),
        Some(serde_json::Value::String(value)) => Ok(value),
        Some(_) => Err(OAuthError::TokenClaimInvalid { claim }),
    }
}

pub(crate) fn subject(claims: &Object) -> Result<Option<String>, OAuthError> {
    match claims.get("sub") {
        None => Ok(None),
        Some(serde_json::Value::String(sub)) if !sub.is_empty() && sub.len() <= MAX_SUBJECT_LEN => {
            Ok(Some(sub.clone()))
        }
        Some(_) => Err(OAuthError::TokenClaimInvalid { claim: "sub" }),
    }
}

fn identifier(claims: &Object, claim: &'static str) -> Result<Option<String>, OAuthError> {
    match claims.get(claim) {
        None => Ok(None),
        Some(serde_json::Value::String(value))
            if !value.is_empty() && value.len() <= MAX_IDENTIFIER_LEN =>
        {
            Ok(Some(value.clone()))
        }
        Some(_) => Err(OAuthError::TokenClaimInvalid { claim }),
    }
}

/// A NumericDate claim in whole seconds. Fractions are dropped.
fn numeric_date(claims: &Object, claim: &'static str) -> Result<Option<i64>, OAuthError> {
    match claims.get(claim) {
        None => Ok(None),
        Some(serde_json::Value::Number(number)) => {
            if let Some(value) = number.as_i64() {
                return Ok(Some(value));
            }
            match number.as_f64() {
                Some(value) if value.is_finite() && value.abs() < 1e15 =>
                {
                    #[allow(clippy::cast_possible_truncation)]
                    Ok(Some(value.floor() as i64))
                }
                _ => Err(OAuthError::TokenClaimInvalid { claim }),
            }
        }
        Some(_) => Err(OAuthError::TokenClaimInvalid { claim }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_repeated_member_name_is_the_reason_given() {
        use scryer_codec::json::{JsonCause, from_str};

        let reason = Some(&JsonCause::RefusedBecause("repeated member name"));
        let header = from_str::<HeaderWire>(r#"{"alg":"ES256","alg":"none"}"#)
            .map(|_| ())
            .unwrap_err();
        assert_eq!(header.cause(), reason);
        let claims = from_str::<StrictObject>(r#"{"sub":"a","sub":"b"}"#)
            .map(|_| ())
            .unwrap_err();
        assert_eq!(claims.cause(), reason);
    }

    #[test]
    fn at_hash_matches_the_core_specification_example() {
        // OpenID Connect Core 1.0 Appendix A.3.
        assert_eq!(
            token_hash(
                SigningAlgorithm::RS256,
                "jHkWEdUXMU1BwAsC4vtUsZwnNvTIxEl0z9K3vx5KF0Y"
            ),
            "77QmUPtjPfzWtF2AnpK9RQ"
        );
    }

    fn encode(value: &serde_json::Value) -> String {
        URL_SAFE_NO_PAD.encode(value.to_string())
    }

    #[test]
    fn header_rules() {
        let allowed = [SigningAlgorithm::RS256, SigningAlgorithm::ES256];
        let token = |header: serde_json::Value| format!("{}.e30.c2ln", encode(&header));
        assert_eq!(
            read_header(&token(serde_json::json!({"alg": "none"})), &allowed).unwrap_err(),
            OAuthError::TokenAlgorithmRejected
        );
        assert_eq!(
            read_header(&token(serde_json::json!({"alg": "HS256"})), &allowed).unwrap_err(),
            OAuthError::TokenAlgorithmRejected
        );
        assert_eq!(
            read_header(&token(serde_json::json!({"alg": "PS256"})), &allowed).unwrap_err(),
            OAuthError::TokenAlgorithmRejected
        );
        assert_eq!(
            read_header(
                &token(serde_json::json!({"alg": "ES256", "crit": ["exp"]})),
                &allowed
            )
            .unwrap_err(),
            OAuthError::TokenHeaderUnsupported
        );
        assert_eq!(
            read_header(
                &token(serde_json::json!({"alg": "ES256", "kid": 5})),
                &allowed
            )
            .unwrap_err(),
            OAuthError::TokenMalformed
        );
        let header = read_header(
            &token(serde_json::json!({"alg": "ES256", "kid": "k", "typ": "JWT"})),
            &allowed,
        )
        .unwrap();
        assert_eq!(header.alg, SigningAlgorithm::ES256);
        assert_eq!(header.kid.as_deref(), Some("k"));
        assert_eq!(header.typ.as_deref(), Some("JWT"));
        let bare = read_header(
            &token(serde_json::json!({"alg": "RS256", "x5t": {"a": [1]}})),
            &allowed,
        )
        .unwrap();
        assert_eq!((bare.kid, bare.typ), (None, None));
        for (header, expected) in [
            (r#"{"kid":"k"}"#, OAuthError::TokenMalformed),
            (r#"{"alg":null}"#, OAuthError::TokenMalformed),
            (r#"{"alg":256}"#, OAuthError::TokenMalformed),
            (r#"{"alg":"ES256","typ":null}"#, OAuthError::TokenMalformed),
            (r#"{"alg":"ES256","kid":null}"#, OAuthError::TokenMalformed),
            (
                r#"{"alg":"ES256","crit":null}"#,
                OAuthError::TokenHeaderUnsupported,
            ),
            (
                r#"{"alg":"none","crit":["exp"]}"#,
                OAuthError::TokenAlgorithmRejected,
            ),
            (
                r#"{"alg":"ES256","alg":"ES256"}"#,
                OAuthError::TokenMalformed,
            ),
            (r#"{"alg":"ES256","x":1,"x":1}"#, OAuthError::TokenMalformed),
            (
                r#"{"alg":"ES256","a\u006cg":"RS256"}"#,
                OAuthError::TokenMalformed,
            ),
            (r#"["alg","ES256"]"#, OAuthError::TokenMalformed),
            (r#"{"alg":"ES256""#, OAuthError::TokenMalformed),
        ] {
            assert_eq!(
                read_header(
                    &format!("{}.e30.c2ln", URL_SAFE_NO_PAD.encode(header)),
                    &allowed
                )
                .unwrap_err(),
                expected,
                "{header}"
            );
        }
        for bad in [
            "",
            "a.b",
            "a.b.c.d.e",
            "a..c",
            "!!.e30.c2ln",
            &"a".repeat(MAX_TOKEN_LEN + 1),
        ] {
            assert_eq!(
                read_header(bad, &allowed).unwrap_err(),
                OAuthError::TokenMalformed
            );
        }
    }

    #[test]
    fn numeric_dates_accept_fractions_and_refuse_strings() {
        let claims = serde_json::json!({"a": 10, "b": 10.9, "c": "10", "d": 1e300})
            .as_object()
            .cloned()
            .unwrap();
        assert_eq!(numeric_date(&claims, "a").unwrap(), Some(10));
        assert_eq!(numeric_date(&claims, "b").unwrap(), Some(10));
        assert!(numeric_date(&claims, "c").is_err());
        assert!(numeric_date(&claims, "d").is_err());
        assert_eq!(numeric_date(&claims, "e").unwrap(), None);
    }
}
