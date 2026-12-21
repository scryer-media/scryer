//! Proof Key for Code Exchange (RFC 7636), S256 only. The one PKCE
//! implementation in Scryer, for its clients and for its own authorization
//! server.

use base64::Engine as _;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

use crate::error::OAuthError;
use crate::secret::Secret;

/// Random bytes behind a generated verifier: 32 bytes give the 43-character
/// minimum length with 256 bits of entropy (RFC 7636 section 7.1).
const VERIFIER_RANDOM_BYTES: usize = 32;
const VERIFIER_MIN_LEN: usize = 43;
const VERIFIER_MAX_LEN: usize = 128;
/// Length of an S256 challenge: base64url of a SHA-256 digest, unpadded.
const S256_CHALLENGE_LEN: usize = 43;

/// The `code_challenge_method` value for S256.
pub const S256: &str = "S256";

/// Draws a new code verifier: 43 base64url characters.
pub fn generate_verifier() -> Result<Secret, OAuthError> {
    random_urlsafe(VERIFIER_RANDOM_BYTES).map(Secret::new)
}

/// The S256 challenge of `verifier`: base64url(SHA-256(verifier)).
// RFC 7636 section 4.2 fixes SHA-256 for the S256 method.
#[allow(clippy::disallowed_methods)]
pub fn s256_challenge(verifier: &str) -> String {
    let digest = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA256, verifier.as_bytes());
    URL_SAFE_NO_PAD.encode(digest.as_ref())
}

/// Accepts a verifier of 43 to 128 unreserved characters
/// (`A-Z a-z 0-9 - . _ ~`), as RFC 7636 section 4.1 defines it.
pub fn validate_verifier(verifier: &str) -> Result<(), OAuthError> {
    let len = verifier.len();
    if !(VERIFIER_MIN_LEN..=VERIFIER_MAX_LEN).contains(&len)
        || !verifier.bytes().all(is_unreserved_byte)
    {
        return Err(OAuthError::PkceVerifierInvalid);
    }
    Ok(())
}

/// Accepts an S256 challenge: exactly 43 base64url characters.
pub fn validate_s256_challenge(challenge: &str) -> Result<(), OAuthError> {
    if challenge.len() != S256_CHALLENGE_LEN || !challenge.bytes().all(is_base64url_byte) {
        return Err(OAuthError::PkceChallengeInvalid);
    }
    Ok(())
}

/// Whether `verifier` produces `challenge` under S256, compared in constant
/// time.
pub fn verify_s256(verifier: &str, challenge: &str) -> bool {
    crate::secret::constant_time_eq(s256_challenge(verifier).as_bytes(), challenge.as_bytes())
}

/// `bytes` secure random bytes, base64url without padding.
pub(crate) fn random_urlsafe(bytes: usize) -> Result<String, OAuthError> {
    let mut buffer = vec![0_u8; bytes];
    aws_lc_rs::rand::fill(&mut buffer).map_err(|_| OAuthError::RandomUnavailable)?;
    Ok(URL_SAFE_NO_PAD.encode(buffer))
}

fn is_base64url_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')
}

fn is_unreserved_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'.' | b'_' | b'~')
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rfc7636_appendix_b_example() {
        let verifier = "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk";
        let challenge = "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM";
        assert_eq!(s256_challenge(verifier), challenge);
        assert!(verify_s256(verifier, challenge));
        assert!(!verify_s256(
            "dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXl",
            challenge
        ));
        validate_verifier(verifier).unwrap();
        validate_s256_challenge(challenge).unwrap();
    }

    #[test]
    fn generated_verifiers_are_valid_and_distinct() {
        let a = generate_verifier().unwrap();
        let b = generate_verifier().unwrap();
        assert_eq!(a.expose().len(), 43);
        validate_verifier(a.expose()).unwrap();
        assert_ne!(a.expose(), b.expose());
    }

    #[test]
    fn verifier_bounds_and_alphabet() {
        assert_eq!(
            validate_verifier(&"a".repeat(42)),
            Err(OAuthError::PkceVerifierInvalid)
        );
        validate_verifier(&"a".repeat(43)).unwrap();
        validate_verifier(&"a".repeat(128)).unwrap();
        assert_eq!(
            validate_verifier(&"a".repeat(129)),
            Err(OAuthError::PkceVerifierInvalid)
        );
        validate_verifier(&format!("{}-._~", "A".repeat(40))).unwrap();
        for bad in ['+', '/', '=', ' ', 'é'] {
            let value = format!("{}{bad}", "a".repeat(43));
            assert_eq!(
                validate_verifier(&value),
                Err(OAuthError::PkceVerifierInvalid)
            );
        }
    }

    #[test]
    fn challenge_length_and_alphabet() {
        validate_s256_challenge(&"a".repeat(43)).unwrap();
        validate_s256_challenge(&format!("{}-_", "a".repeat(41))).unwrap();
        assert_eq!(
            validate_s256_challenge(&"a".repeat(42)),
            Err(OAuthError::PkceChallengeInvalid)
        );
        assert_eq!(
            validate_s256_challenge(&"a".repeat(44)),
            Err(OAuthError::PkceChallengeInvalid)
        );
        assert_eq!(
            validate_s256_challenge(&format!("{}.", "a".repeat(42))),
            Err(OAuthError::PkceChallengeInvalid)
        );
        assert_eq!(
            validate_s256_challenge(&format!("{}=", "a".repeat(42))),
            Err(OAuthError::PkceChallengeInvalid)
        );
    }
}
