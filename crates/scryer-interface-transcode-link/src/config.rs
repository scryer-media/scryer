//! Where the link listens and the address workers are told to dial.

use std::net::SocketAddr;

use scryer_transcode_link::enrol::Enrolment;

/// The socket address the link listens on, such as `0.0.0.0:7979`. Unset,
/// the link is off.
pub const LINK_BIND_ENV: &str = "SCRYER_TRANSCODE_LINK_BIND";
/// The `host:port` workers dial, written into each enrolment string. Needed
/// when the link listens on an unspecified address (`0.0.0.0`, `[::]`) or
/// behind a forwarded port; otherwise the listening address is used.
pub const LINK_ADDRESS_ENV: &str = "SCRYER_TRANSCODE_LINK_ADDRESS";

/// The link's listening socket and the address workers are given.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkConfig {
    pub bind: SocketAddr,
    pub address: String,
}

/// Why the link's settings were not taken.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkConfigError {
    /// The listening address is not a socket address.
    BindInvalid,
    /// The worker address is not `host:port` with a nonzero port.
    AddressInvalid,
    /// The link listens on an unspecified address and no worker address
    /// was given.
    AddressRequired,
}

impl LinkConfigError {
    /// The variable the error is about.
    pub fn variable(&self) -> &'static str {
        match self {
            Self::BindInvalid => LINK_BIND_ENV,
            Self::AddressInvalid | Self::AddressRequired => LINK_ADDRESS_ENV,
        }
    }
}

impl std::fmt::Display for LinkConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BindInvalid => write!(f, "{LINK_BIND_ENV} is not a socket address"),
            Self::AddressInvalid => write!(f, "{LINK_ADDRESS_ENV} is not host:port"),
            Self::AddressRequired => write!(
                f,
                "{LINK_ADDRESS_ENV} is required when {LINK_BIND_ENV} is an unspecified address"
            ),
        }
    }
}

impl LinkConfig {
    /// The link's settings from the environment; `None` when the link is
    /// off.
    pub fn from_env() -> Result<Option<Self>, LinkConfigError> {
        let read = |name: &str| std::env::var(name).ok();
        Self::from_values(
            read(LINK_BIND_ENV).as_deref(),
            read(LINK_ADDRESS_ENV).as_deref(),
        )
    }

    /// The link's settings from the two values; `None` when no listening
    /// address is given.
    pub fn from_values(
        bind: Option<&str>,
        address: Option<&str>,
    ) -> Result<Option<Self>, LinkConfigError> {
        let Some(bind) = bind.map(str::trim).filter(|value| !value.is_empty()) else {
            return Ok(None);
        };
        let bind: SocketAddr = bind.parse().map_err(|_| LinkConfigError::BindInvalid)?;
        let address = match address.map(str::trim).filter(|value| !value.is_empty()) {
            Some(address) => address.to_string(),
            None if bind.ip().is_unspecified() => return Err(LinkConfigError::AddressRequired),
            None => bind.to_string(),
        };
        if !dialable(&address) {
            return Err(LinkConfigError::AddressInvalid);
        }
        Ok(Some(Self { bind, address }))
    }
}

/// Whether an enrolment string carrying `address` parses back, so a worker
/// can take it.
fn dialable(address: &str) -> bool {
    let probe = Enrolment {
        address: address.to_string(),
        fingerprint: "0".repeat(64),
        token: "t".to_string(),
    };
    Enrolment::parse(&probe.encode()).is_some_and(|parsed| parsed.address == address)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_listening_address_leaves_the_link_off() {
        assert_eq!(
            LinkConfig::from_values(None, Some("host.test:7979")),
            Ok(None)
        );
        assert_eq!(LinkConfig::from_values(Some("  "), None), Ok(None));
    }

    #[test]
    fn a_specific_listening_address_is_the_default_worker_address() {
        assert_eq!(
            LinkConfig::from_values(Some("192.0.2.10:7979"), None),
            Ok(Some(LinkConfig {
                bind: "192.0.2.10:7979".parse().unwrap(),
                address: "192.0.2.10:7979".to_string(),
            }))
        );
        assert_eq!(
            LinkConfig::from_values(Some("[::1]:7979"), None)
                .unwrap()
                .unwrap()
                .address,
            "[::1]:7979"
        );
    }

    #[test]
    fn an_unspecified_listening_address_needs_a_worker_address() {
        assert_eq!(
            LinkConfig::from_values(Some("0.0.0.0:7979"), None),
            Err(LinkConfigError::AddressRequired)
        );
        assert_eq!(
            LinkConfig::from_values(Some("0.0.0.0:7979"), Some("scryer.test:7979"))
                .unwrap()
                .unwrap()
                .address,
            "scryer.test:7979"
        );
    }

    #[test]
    fn malformed_values_are_refused() {
        assert_eq!(
            LinkConfig::from_values(Some("scryer.test:7979"), None),
            Err(LinkConfigError::BindInvalid)
        );
        for address in ["scryer.test", "scryer.test:0", "a b:1", "x/y:1", "a@b:1"] {
            assert_eq!(
                LinkConfig::from_values(Some("0.0.0.0:7979"), Some(address)),
                Err(LinkConfigError::AddressInvalid),
                "{address}"
            );
        }
    }
}
