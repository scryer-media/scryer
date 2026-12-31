//! The secret an app shares with the server it runs on a phone or TV.
//!
//! On those devices every installed app can open a connection to the loopback
//! address, so the address proves nothing. The app that starts this server
//! makes a random secret at each launch, hands it over in the environment and
//! puts it in its own screen as a cookie. A request that carries it comes from
//! that screen. The middleware decides what that admits; this module only
//! holds the secret and compares it.

use std::ffi::OsString;
use std::sync::Arc;

use axum::http::{HeaderMap, header};

/// The variable the app sets for the server it starts.
pub(crate) const ENVIRONMENT: &str = "SCRYER_DEVICE_SESSION_SECRET";

/// The cookie the app sets in its own screen.
pub(crate) const COOKIE: &str = "scryer_device_session";

/// The line this server writes to its standard output once it holds its
/// address. The app hands its screen the secret only after reading it from the
/// process it started, because any app on the device can answer on that
/// address. The app's `ServerOutput.BOUND` is the same text.
const BOUND_LINE: &str = "SCRYER_DEVICE_SERVER_BOUND";

/// Tell the app that started this server that its address is held.
pub(crate) fn announce_bound(output: &mut impl std::io::Write) -> std::io::Result<()> {
    output.write_all(format!("{BOUND_LINE}\n").as_bytes())?;
    output.flush()
}

const MIN_SECRET_BYTES: usize = 32;
const MAX_SECRET_BYTES: usize = 128;

/// Why the value in the environment cannot be used as the secret.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum SecretRefusal {
    /// Shorter than a secret may be.
    TooShort,
    /// Longer than a secret may be.
    TooLong,
    /// Holds a byte a cookie value cannot carry unchanged.
    NotCookieSafe,
}

impl std::fmt::Display for SecretRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::TooShort => write!(f, "shorter than {MIN_SECRET_BYTES} characters"),
            Self::TooLong => write!(f, "longer than {MAX_SECRET_BYTES} characters"),
            Self::NotCookieSafe => {
                f.write_str("holds a character other than a letter, a digit, '-' or '_'")
            }
        }
    }
}

/// The secret of one launch. Never printed: `Debug` hides it.
#[derive(Clone)]
pub(crate) struct DeviceSession {
    secret: Arc<[u8]>,
}

impl std::fmt::Debug for DeviceSession {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("DeviceSession(..)")
    }
}

impl DeviceSession {
    /// Accepts a secret of letters, digits, `-` and `_` only, so the cookie
    /// carries it byte for byte.
    pub(crate) fn from_secret(value: &[u8]) -> Result<Self, SecretRefusal> {
        if value.len() < MIN_SECRET_BYTES {
            return Err(SecretRefusal::TooShort);
        }
        if value.len() > MAX_SECRET_BYTES {
            return Err(SecretRefusal::TooLong);
        }
        if !value
            .iter()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_'))
        {
            return Err(SecretRefusal::NotCookieSafe);
        }
        Ok(Self {
            secret: Arc::from(value),
        })
    }

    /// True when the request's cookies carry this launch's secret. Every
    /// cookie of the name is compared, in constant time for its length.
    pub(crate) fn carried_by(&self, headers: &HeaderMap) -> bool {
        headers
            .get_all(header::COOKIE)
            .iter()
            .filter_map(|value| value.to_str().ok())
            .flat_map(|value| value.split(';'))
            .filter_map(|part| part.trim().split_once('='))
            .filter(|(name, _)| *name == COOKIE)
            .fold(false, |found, (_, value)| {
                found | constant_time_eq(value.trim().as_bytes(), &self.secret)
            })
    }
}

fn constant_time_eq(left: &[u8], right: &[u8]) -> bool {
    if left.len() != right.len() {
        return false;
    }
    left.iter()
        .zip(right)
        .fold(0_u8, |difference, (a, b)| difference | (a ^ b))
        == 0
}

/// Reads the secret the app handed over, from a value already taken out of
/// the environment. No variable means this server was not started by such an
/// app.
pub(crate) fn from_environment_value(
    value: Option<OsString>,
) -> Result<Option<DeviceSession>, SecretRefusal> {
    match value {
        None => Ok(None),
        Some(value) => DeviceSession::from_secret(value.as_encoded_bytes()).map(Some),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    const SECRET: &str = "0123456789abcdefghijklmnopqrstuv-_";

    fn session() -> DeviceSession {
        DeviceSession::from_secret(SECRET.as_bytes()).expect("valid secret")
    }

    fn cookies(values: &[&str]) -> HeaderMap {
        let mut headers = HeaderMap::new();
        for value in values {
            headers.append(
                header::COOKIE,
                HeaderValue::from_str(value).expect("header value"),
            );
        }
        headers
    }

    #[test]
    fn the_app_reads_the_line_this_server_writes() {
        let mut output = Vec::new();
        super::announce_bound(&mut output).unwrap();
        let line = String::from_utf8(output).unwrap();
        let line = line.strip_suffix('\n').expect("a whole line");
        let app = include_str!(
            "../../../apps/scryer-android/app/src/main/kotlin/media/scryer/app/core/ServerOutput.kt"
        );
        assert!(app.contains(&format!("const val BOUND = \"{line}\"")));
    }

    #[test]
    fn a_request_with_the_secret_is_recognised() {
        let session = session();
        assert!(session.carried_by(&cookies(&[&format!("{COOKIE}={SECRET}")])));
        assert!(session.carried_by(&cookies(&[&format!("other=1; {COOKIE}={SECRET}; more=2")])));
        assert!(session.carried_by(&cookies(&["other=1", &format!("{COOKIE}={SECRET}")])));
    }

    #[test]
    fn anything_else_is_not() {
        let session = session();
        assert!(!session.carried_by(&HeaderMap::new()));
        assert!(!session.carried_by(&cookies(&[&format!("{COOKIE}=")])));
        assert!(!session.carried_by(&cookies(&[&format!("{COOKIE}={SECRET}x")])));
        assert!(!session.carried_by(&cookies(&[&format!("{COOKIE}={}", &SECRET[1..])])));
        assert!(!session.carried_by(&cookies(&[&format!("{COOKIE}x={SECRET}")])));
        assert!(!session.carried_by(&cookies(&[&format!("scryer_authless_client={SECRET}")])));
    }

    #[test]
    fn a_secret_must_be_long_and_cookie_safe() {
        assert_eq!(
            DeviceSession::from_secret(&[b'a'; MIN_SECRET_BYTES - 1]).err(),
            Some(SecretRefusal::TooShort)
        );
        assert_eq!(
            DeviceSession::from_secret(&[b'a'; MAX_SECRET_BYTES + 1]).err(),
            Some(SecretRefusal::TooLong)
        );
        for bad in [b';', b' ', b'=', b'"', 0xff] {
            let mut value = [b'a'; MIN_SECRET_BYTES];
            value[3] = bad;
            assert_eq!(
                DeviceSession::from_secret(&value).err(),
                Some(SecretRefusal::NotCookieSafe)
            );
        }
        assert!(DeviceSession::from_secret(&[b'a'; MIN_SECRET_BYTES]).is_ok());
        assert!(DeviceSession::from_secret(&[b'a'; MAX_SECRET_BYTES]).is_ok());
    }

    #[test]
    fn no_variable_means_no_device_session() {
        assert!(from_environment_value(None).expect("absent").is_none());
        assert!(
            from_environment_value(Some(OsString::from(SECRET)))
                .expect("valid")
                .is_some()
        );
        assert!(from_environment_value(Some(OsString::from("short"))).is_err());
    }

    #[test]
    fn the_secret_is_never_printed() {
        assert!(!format!("{:?}", session()).contains(SECRET));
    }
}
