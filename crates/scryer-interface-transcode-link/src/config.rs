//! Where the link listens and the address workers are told to dial.
//!
//! With neither variable set the link listens on [`DEFAULT_LINK_PORT`] of the
//! interface the web app is served on, once transcoding is turned on, and a
//! worker is told the host the request that let it in was made to.

use std::net::{IpAddr, SocketAddr};

use scryer_application::transcoding::workers::listener::LinkHost;
use scryer_transcode_link::enrol::Enrolment;

/// The port the link listens on when the environment names no address.
pub const DEFAULT_LINK_PORT: u16 = 7975;
/// The socket address the link listens on, such as `0.0.0.0:7975`. Set, the
/// link listens from start-up, whether or not transcoding is turned on.
pub const LINK_BIND_ENV: &str = "SCRYER_TRANSCODE_LINK_BIND";
/// The `host:port` workers dial, written into each enrolment string. Needed
/// behind a forwarded port, or where workers reach Scryer at another host
/// than the web app is opened at. It is told as it is written: its port may
/// differ from the one the link listens on. It does not change when or where
/// the link listens.
pub const LINK_ADDRESS_ENV: &str = "SCRYER_TRANSCODE_LINK_ADDRESS";

/// The address workers are told to dial.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinkAddress {
    /// Always this `host:port`.
    Fixed(String),
    /// The host the request reached Scryer at, with the port the link
    /// listens on.
    RequestHost,
}

impl LinkAddress {
    pub(crate) fn for_request(&self, reached_by: Option<&LinkHost>, port: u16) -> Option<String> {
        match self {
            Self::Fixed(address) => Some(address.clone()),
            Self::RequestHost => reached_by
                .map(|host| host.with_port(port))
                .filter(|address| dialable(address)),
        }
    }
}

impl From<String> for LinkAddress {
    fn from(address: String) -> Self {
        Self::Fixed(address)
    }
}

/// When the link starts to listen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkStart {
    /// When Scryer starts.
    WithScryer,
    /// When transcoding is first on.
    WithTranscoding,
}

/// The link's listening socket, the address workers are given and when it
/// starts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkConfig {
    pub bind: SocketAddr,
    pub address: LinkAddress,
    pub start: LinkStart,
}

/// Why the link's settings were not taken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkConfigError {
    /// The listening address is not a socket address.
    BindInvalid,
    /// The worker address is not `host:port` with a nonzero port.
    AddressInvalid,
}

impl LinkConfigError {
    /// The variable the error is about.
    pub fn variable(&self) -> &'static str {
        match self {
            Self::BindInvalid => LINK_BIND_ENV,
            Self::AddressInvalid => LINK_ADDRESS_ENV,
        }
    }
}

impl std::fmt::Display for LinkConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::BindInvalid => write!(f, "{LINK_BIND_ENV} is not a socket address"),
            Self::AddressInvalid => write!(f, "{LINK_ADDRESS_ENV} is not host:port"),
        }
    }
}

impl LinkConfig {
    /// The link's settings from the environment, for a Scryer whose web app
    /// is served on `web`.
    pub fn from_env(web: IpAddr) -> Result<Self, LinkConfigError> {
        let read = |name: &str| std::env::var(name).ok();
        Self::from_values(
            read(LINK_BIND_ENV).as_deref(),
            read(LINK_ADDRESS_ENV).as_deref(),
            web,
        )
    }

    /// The link's settings from the two values.
    pub fn from_values(
        bind: Option<&str>,
        address: Option<&str>,
        web: IpAddr,
    ) -> Result<Self, LinkConfigError> {
        let given = |value: Option<&str>| {
            value
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string)
        };
        let (bind, start, default_address) = match given(bind) {
            Some(bind) => {
                let bind: SocketAddr = bind.parse().map_err(|_| LinkConfigError::BindInvalid)?;
                let address = if bind.ip().is_unspecified() {
                    LinkAddress::RequestHost
                } else {
                    LinkAddress::Fixed(bind.to_string())
                };
                (bind, LinkStart::WithScryer, address)
            }
            None => (
                SocketAddr::new(web, DEFAULT_LINK_PORT),
                LinkStart::WithTranscoding,
                LinkAddress::RequestHost,
            ),
        };
        let address = given(address).map_or(default_address, LinkAddress::Fixed);
        if let LinkAddress::Fixed(address) = &address
            && !dialable(address)
        {
            return Err(LinkConfigError::AddressInvalid);
        }
        Ok(Self {
            bind,
            address,
            start,
        })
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

    const WEB: IpAddr = IpAddr::V4(std::net::Ipv4Addr::new(192, 0, 2, 10));

    fn fixed(address: &str) -> LinkAddress {
        LinkAddress::Fixed(address.to_string())
    }

    #[test]
    fn with_nothing_set_the_link_starts_with_transcoding_where_the_web_app_is() {
        for unset in [None, Some("  ")] {
            assert_eq!(
                LinkConfig::from_values(unset, unset, WEB),
                Ok(LinkConfig {
                    bind: SocketAddr::new(WEB, DEFAULT_LINK_PORT),
                    address: LinkAddress::RequestHost,
                    start: LinkStart::WithTranscoding,
                })
            );
        }
    }

    #[test]
    fn a_worker_address_alone_is_told_as_written_and_changes_nothing_else() {
        // The port is another than the link's: something forwards it.
        let config = LinkConfig::from_values(None, Some("Host.test:443"), WEB).unwrap();
        assert_eq!(
            config,
            LinkConfig {
                bind: SocketAddr::new(WEB, DEFAULT_LINK_PORT),
                address: fixed("Host.test:443"),
                start: LinkStart::WithTranscoding,
            }
        );
        assert_eq!(
            config
                .address
                .for_request(None, DEFAULT_LINK_PORT)
                .as_deref(),
            Some("Host.test:443")
        );
    }

    #[test]
    fn a_specific_listening_address_is_the_default_worker_address() {
        for bind in ["192.0.2.20:7979", "[::1]:7979"] {
            assert_eq!(
                LinkConfig::from_values(Some(bind), None, WEB),
                Ok(LinkConfig {
                    bind: bind.parse().unwrap(),
                    address: fixed(bind),
                    start: LinkStart::WithScryer,
                })
            );
        }
    }

    #[test]
    fn an_unspecified_listening_address_takes_the_requests_host_unless_told_one() {
        let address = |address| {
            LinkConfig::from_values(Some("0.0.0.0:7979"), address, WEB)
                .unwrap()
                .address
        };
        assert_eq!(address(None), LinkAddress::RequestHost);
        assert_eq!(address(Some("scryer.test:7979")), fixed("scryer.test:7979"));
    }

    #[test]
    fn malformed_values_are_refused() {
        assert_eq!(
            LinkConfig::from_values(Some("scryer.test:7979"), None, WEB),
            Err(LinkConfigError::BindInvalid)
        );
        for address in ["scryer.test", "scryer.test:0", "a b:1", "x/y:1", "a@b:1"] {
            for bind in [None, Some("0.0.0.0:7979")] {
                assert_eq!(
                    LinkConfig::from_values(bind, Some(address), WEB),
                    Err(LinkConfigError::AddressInvalid),
                    "{bind:?} {address}"
                );
            }
        }
    }
}
