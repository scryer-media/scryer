//! Signing algorithms and the provider's key set (JWKS).

use base64_simd::URL_SAFE_NO_PAD;
use jsonwebtoken::DecodingKey;
use scryer_codec::json::lenient::{Array, OptionalObject, StringOrNumber, Text};
use scryer_codec::lenient_object;

use crate::error::{Endpoint, OAuthError};

/// The largest key set accepted.
pub const JWKS_LIMIT: usize = 256 * 1024;
/// The most keys of one set that are looked at.
const MAX_KEYS: usize = 100;
/// The smallest RSA modulus accepted (RFC 7518 section 3.3).
const MIN_RSA_MODULUS_BITS: usize = 2048;

/// The asymmetric algorithms an ID token or logout token may be signed
/// with. `none` and every HMAC algorithm are absent on purpose: an HMAC
/// token would be keyed with the client secret (RFC 8725 section 3.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SigningAlgorithm {
    RS256,
    RS384,
    RS512,
    PS256,
    PS384,
    PS512,
    ES256,
    ES384,
    EdDSA,
}

impl SigningAlgorithm {
    pub const ALL: [Self; 9] = [
        Self::RS256,
        Self::RS384,
        Self::RS512,
        Self::PS256,
        Self::PS384,
        Self::PS512,
        Self::ES256,
        Self::ES384,
        Self::EdDSA,
    ];

    /// The algorithm a JOSE `alg` value names, if it is an allowed one.
    pub fn from_protocol(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|alg| alg.as_str() == value)
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::RS256 => "RS256",
            Self::RS384 => "RS384",
            Self::RS512 => "RS512",
            Self::PS256 => "PS256",
            Self::PS384 => "PS384",
            Self::PS512 => "PS512",
            Self::ES256 => "ES256",
            Self::ES384 => "ES384",
            Self::EdDSA => "EdDSA",
        }
    }

    pub(crate) fn jwt(self) -> jsonwebtoken::Algorithm {
        use jsonwebtoken::Algorithm as A;
        match self {
            Self::RS256 => A::RS256,
            Self::RS384 => A::RS384,
            Self::RS512 => A::RS512,
            Self::PS256 => A::PS256,
            Self::PS384 => A::PS384,
            Self::PS512 => A::PS512,
            Self::ES256 => A::ES256,
            Self::ES384 => A::ES384,
            Self::EdDSA => A::EdDSA,
        }
    }

    fn key_kind(self) -> KeyKind {
        match self {
            Self::RS256 | Self::RS384 | Self::RS512 | Self::PS256 | Self::PS384 | Self::PS512 => {
                KeyKind::Rsa
            }
            Self::ES256 => KeyKind::EcP256,
            Self::ES384 => KeyKind::EcP384,
            Self::EdDSA => KeyKind::Ed25519,
        }
    }

    /// The hash behind `at_hash` (OpenID Connect Core 3.1.3.6): the one the
    /// signature uses. Ed25519 signs with SHA-512.
    pub(crate) fn token_hash(self) -> &'static aws_lc_rs::digest::Algorithm {
        use aws_lc_rs::digest::{SHA256, SHA384, SHA512};
        match self {
            Self::RS256 | Self::PS256 | Self::ES256 => &SHA256,
            Self::RS384 | Self::PS384 | Self::ES384 => &SHA384,
            Self::RS512 | Self::PS512 | Self::EdDSA => &SHA512,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum KeyKind {
    Rsa,
    EcP256,
    EcP384,
    Ed25519,
}

#[derive(Clone)]
struct VerificationKey {
    kid: Option<String>,
    alg: Option<SigningAlgorithm>,
    kind: KeyKind,
    key: DecodingKey,
}

/// The usable signing keys of one fetched key set.
#[derive(Clone, Default)]
pub(crate) struct KeySet {
    keys: Vec<VerificationKey>,
}

impl std::fmt::Debug for KeySet {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_list()
            .entries(self.keys.iter().map(|key| (&key.kid, key.kind)))
            .finish()
    }
}

impl KeySet {
    /// Parses a JWKS document, keeping the public signature keys of an
    /// allowed kind and skipping the rest. A set with no usable key is
    /// refused.
    pub(crate) fn parse(body: &[u8]) -> Result<Self, OAuthError> {
        let malformed = OAuthError::ResponseMalformed {
            endpoint: Endpoint::Jwks,
        };
        // The body is at most `JWKS_LIMIT` bytes; each entry decodes into the
        // few fields a key is judged by, the rest skipped unread.
        let document: JwksWire =
            scryer_codec::json::from_slice(body).map_err(|_| malformed.clone())?;
        let Some(entries) = document.keys.into_items() else {
            return Err(malformed);
        };
        let keys: Vec<VerificationKey> = entries
            .into_iter()
            .take(MAX_KEYS)
            .filter_map(|entry| entry.into_inner().and_then(parse_key))
            .collect();
        if keys.is_empty() {
            return Err(OAuthError::JwksInvalid);
        }
        Ok(Self { keys })
    }

    /// The keys a token signed with `alg` under `kid` may be checked
    /// against: every compatible key with that `kid`, since a provider can
    /// publish several under one id. Without a `kid`, only a set with
    /// exactly one compatible key answers.
    pub(crate) fn candidates(&self, kid: Option<&str>, alg: SigningAlgorithm) -> Vec<DecodingKey> {
        let compatible: Vec<&VerificationKey> = self
            .keys
            .iter()
            .filter(|key| key.kind == alg.key_kind() && key.alg.is_none_or(|own| own == alg))
            .collect();
        match kid {
            Some(kid) => compatible
                .into_iter()
                .filter(|key| key.kid.as_deref() == Some(kid))
                .map(|key| key.key.clone())
                .collect(),
            None if compatible.len() == 1 => vec![compatible[0].key.clone()],
            None => Vec::new(),
        }
    }
}

lenient_object! {
    /// A JWKS document: an object whose `keys` must be an array.
    struct JwksWire (exact) {
        keys: Array<OptionalObject<JwkWire>> = "keys",
    }
}

lenient_object! {
    /// One JWK, as sent. `use`, `key_ops`, `alg` and `kid` keep whether they
    /// were sent at all, since a present value of the wrong type rules the
    /// key out; the key material reads as absent unless it is a string.
    struct JwkWire (exact) {
        key_use: StringOrNumber = "use",
        key_ops: Array<StringOrNumber> = "key_ops",
        alg: StringOrNumber = "alg",
        kid: StringOrNumber = "kid",
        kty: Text = "kty",
        n: Text = "n",
        e: Text = "e",
        crv: Text = "crv",
        x: Text = "x",
        y: Text = "y",
    }
}

fn parse_key(jwk: JwkWire) -> Option<VerificationKey> {
    if jwk.key_use != StringOrNumber::Absent && jwk.key_use.as_str() != Some("sig") {
        return None;
    }
    match &jwk.key_ops {
        Array::Absent => {}
        Array::Items(ops) => {
            if !ops.iter().any(|op| op.as_str() == Some("verify")) {
                return None;
            }
        }
        Array::Other => return None,
    }
    // A key that names an algorithm we do not allow is not ours to use.
    let alg = match &jwk.alg {
        StringOrNumber::Absent => None,
        value => Some(SigningAlgorithm::from_protocol(value.as_str()?)?),
    };
    let kid = match jwk.kid {
        StringOrNumber::Absent => None,
        StringOrNumber::String(kid) => Some(kid),
        StringOrNumber::Number(_) | StringOrNumber::Other => return None,
    };
    let (kind, key) = match jwk.kty.as_deref()? {
        "RSA" => {
            let n = jwk.n.as_deref()?;
            let modulus = URL_SAFE_NO_PAD.decode_to_vec(n).ok()?;
            let significant = modulus.iter().skip_while(|byte| **byte == 0).count();
            if significant * 8 < MIN_RSA_MODULUS_BITS {
                return None;
            }
            (
                KeyKind::Rsa,
                DecodingKey::from_rsa_components(n, jwk.e.as_deref()?).ok()?,
            )
        }
        "EC" => {
            let (kind, len) = match jwk.crv.as_deref()? {
                "P-256" => (KeyKind::EcP256, 32),
                "P-384" => (KeyKind::EcP384, 48),
                _ => return None,
            };
            let (x, y) = (jwk.x.as_deref()?, jwk.y.as_deref()?);
            if URL_SAFE_NO_PAD.decode_to_vec(x).ok()?.len() != len
                || URL_SAFE_NO_PAD.decode_to_vec(y).ok()?.len() != len
            {
                return None;
            }
            (kind, DecodingKey::from_ec_components(x, y).ok()?)
        }
        "OKP" => {
            if jwk.crv.as_deref()? != "Ed25519" {
                return None;
            }
            let x = jwk.x.as_deref()?;
            if URL_SAFE_NO_PAD.decode_to_vec(x).ok()?.len() != 32 {
                return None;
            }
            (KeyKind::Ed25519, DecodingKey::from_ed_components(x).ok()?)
        }
        // Symmetric ("oct") and unknown key types are never used.
        _ => return None,
    };
    if alg.is_some_and(|alg| alg.key_kind() != kind) {
        return None;
    }
    Some(VerificationKey {
        kid,
        alg,
        kind,
        key,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ec_key(kid: &str) -> serde_json::Value {
        serde_json::json!({
            "kty": "EC", "crv": "P-256", "kid": kid, "use": "sig",
            "x": URL_SAFE_NO_PAD.encode_to_string([1_u8; 32]),
            "y": URL_SAFE_NO_PAD.encode_to_string([2_u8; 32]),
        })
    }

    #[test]
    fn unusable_keys_are_skipped() {
        let mut enc = ec_key("enc");
        enc["use"] = "enc".into();
        let mut hs = ec_key("hs");
        hs["alg"] = "HS256".into();
        let oct = serde_json::json!({"kty": "oct", "k": "c2VjcmV0", "kid": "oct"});
        let small_rsa = serde_json::json!({
            "kty": "RSA", "kid": "small",
            "n": URL_SAFE_NO_PAD.encode_to_string([0xff_u8; 128]), "e": "AQAB"
        });
        let mut mismatched = ec_key("mismatch");
        mismatched["alg"] = "RS256".into();
        let body = serde_json::json!({"keys": [enc, hs, oct, small_rsa, mismatched]});
        assert_eq!(
            KeySet::parse(body.to_string().as_bytes()).unwrap_err(),
            OAuthError::JwksInvalid
        );
    }

    #[test]
    fn a_key_must_allow_verification() {
        let mut sign_only = ec_key("sign-only");
        sign_only["key_ops"] = serde_json::json!(["sign"]);
        let mut not_a_list = ec_key("not-a-list");
        not_a_list["key_ops"] = "verify".into();
        let mut verifies = ec_key("verifies");
        verifies["key_ops"] = serde_json::json!(["sign", "verify"]);
        let body = serde_json::json!({"keys": [sign_only, not_a_list, verifies]});
        let set = KeySet::parse(body.to_string().as_bytes()).unwrap();
        assert!(
            set.candidates(Some("sign-only"), SigningAlgorithm::ES256)
                .is_empty()
        );
        assert!(
            set.candidates(Some("not-a-list"), SigningAlgorithm::ES256)
                .is_empty()
        );
        assert_eq!(
            set.candidates(Some("verifies"), SigningAlgorithm::ES256)
                .len(),
            1
        );
    }

    #[test]
    fn only_the_first_keys_of_a_set_are_read() {
        let junk = || serde_json::json!({"kty": "oct", "k": "c2VjcmV0"});
        let mut past_cap: Vec<serde_json::Value> = (0..MAX_KEYS).map(|_| junk()).collect();
        past_cap.push(ec_key("late"));
        assert_eq!(
            KeySet::parse(serde_json::json!({"keys": past_cap}).to_string().as_bytes())
                .unwrap_err(),
            OAuthError::JwksInvalid
        );
        let mut at_cap: Vec<serde_json::Value> = (0..MAX_KEYS - 1).map(|_| junk()).collect();
        at_cap.push(ec_key("last"));
        let set =
            KeySet::parse(serde_json::json!({"keys": at_cap}).to_string().as_bytes()).unwrap();
        assert_eq!(
            set.candidates(Some("last"), SigningAlgorithm::ES256).len(),
            1
        );
    }

    #[test]
    fn selection_by_kid_and_kind() {
        let body = serde_json::json!({"keys": [ec_key("a"), ec_key("b")]});
        let set = KeySet::parse(body.to_string().as_bytes()).unwrap();
        assert_eq!(set.candidates(Some("a"), SigningAlgorithm::ES256).len(), 1);
        assert!(
            set.candidates(Some("c"), SigningAlgorithm::ES256)
                .is_empty()
        );
        assert!(
            set.candidates(Some("a"), SigningAlgorithm::RS256)
                .is_empty()
        );
        assert!(
            set.candidates(Some("a"), SigningAlgorithm::ES384)
                .is_empty()
        );
        // Two candidates and no kid: refuse rather than guess.
        assert!(set.candidates(None, SigningAlgorithm::ES256).is_empty());
        let single = KeySet::parse(
            serde_json::json!({"keys": [ec_key("a")]})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(single.candidates(None, SigningAlgorithm::ES256).len(), 1);
        // Several keys under one kid are all candidates.
        let shared = KeySet::parse(
            serde_json::json!({"keys": [ec_key("a"), ec_key("a"), ec_key("b")]})
                .to_string()
                .as_bytes(),
        )
        .unwrap();
        assert_eq!(
            shared.candidates(Some("a"), SigningAlgorithm::ES256).len(),
            2
        );
    }

    #[test]
    fn a_present_field_of_the_wrong_type_rules_a_key_out() {
        let mut null_use = ec_key("null-use");
        null_use["use"] = serde_json::Value::Null;
        let mut null_ops = ec_key("null-ops");
        null_ops["key_ops"] = serde_json::Value::Null;
        let mut number_kid = ec_key("number-kid");
        number_kid["kid"] = 7.into();
        let mut null_alg = ec_key("null-alg");
        null_alg["alg"] = serde_json::Value::Null;
        let body = serde_json::json!({
            "keys": [null_use, null_ops, number_kid, null_alg, "not a key", null, ec_key("good")]
        });
        let set = KeySet::parse(body.to_string().as_bytes()).unwrap();
        for kid in ["null-use", "null-ops", "null-alg"] {
            assert!(
                set.candidates(Some(kid), SigningAlgorithm::ES256)
                    .is_empty(),
                "{kid}"
            );
        }
        // Only the good key is left, so it answers a token without a kid.
        assert_eq!(set.candidates(None, SigningAlgorithm::ES256).len(), 1);
        assert_eq!(
            set.candidates(Some("good"), SigningAlgorithm::ES256).len(),
            1
        );
    }

    #[test]
    fn malformed_documents() {
        for body in ["", "[]", "{\"keys\": 1}", "{}"] {
            assert_eq!(
                KeySet::parse(body.as_bytes()).unwrap_err(),
                OAuthError::ResponseMalformed {
                    endpoint: Endpoint::Jwks
                }
            );
        }
    }

    #[test]
    fn only_asymmetric_algorithms_are_known() {
        for rejected in ["none", "HS256", "HS384", "HS512", "ES512", "RSA-OAEP", ""] {
            assert_eq!(
                SigningAlgorithm::from_protocol(rejected),
                None,
                "{rejected}"
            );
        }
        for alg in SigningAlgorithm::ALL {
            assert_eq!(SigningAlgorithm::from_protocol(alg.as_str()), Some(alg));
        }
    }
}
