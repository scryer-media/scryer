//! Where the worker link stands, and the host an enrolment string names when
//! the environment does not say one.

use crate::AppUseCase;
use crate::local_trust::{normalize_allowed_host, request_host_name};

crate::reason_codes! {
    /// Why Scryer does not listen for workers.
    pub enum LinkFailure {
        /// Another program has the port.
        PortInUse => "TRANSCODE_LINK_PORT_IN_USE",
        /// The system does not let Scryer open the port.
        NotPermitted => "TRANSCODE_LINK_NOT_PERMITTED",
        /// The address to listen on is not one of this host's.
        AddressUnavailable => "TRANSCODE_LINK_ADDRESS_UNAVAILABLE",
        /// The environment's link settings cannot be used.
        SettingInvalid => "TRANSCODE_LINK_SETTING_INVALID",
        /// Scryer's link key could not be loaded or created.
        IdentityUnavailable => "TRANSCODE_LINK_IDENTITY_UNAVAILABLE",
        /// The port could not be opened for another reason.
        NotOpened => "TRANSCODE_LINK_NOT_OPENED",
        /// The listener ended while Scryer runs.
        Stopped => "TRANSCODE_LINK_STOPPED",
    }
}

/// The listener workers connect to.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkListener {
    /// Not started: transcoding has not been on since Scryer started.
    #[default]
    Off,
    Listening {
        port: u16,
    },
    Failed {
        failure: LinkFailure,
        /// The port that was to be opened, when one was known.
        port: Option<u16>,
    },
}

impl LinkListener {
    pub fn is_listening(self) -> bool {
        match self {
            Self::Listening { .. } => true,
            Self::Off | Self::Failed { .. } => false,
        }
    }
}

/// The host a request reached Scryer at: a DNS name or an IP address without
/// brackets, taken from the request only when the allowed-host list lets it.
/// Made by [`AppUseCase::reached_link_host`] alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkHost(String);

impl LinkHost {
    /// The `host:port` a worker dials, an IPv6 address in brackets.
    pub fn with_port(&self, port: u16) -> String {
        if self.0.parse::<std::net::Ipv6Addr>().is_ok() {
            format!("[{}]:{port}", self.0)
        } else {
            format!("{}:{port}", self.0)
        }
    }
}

impl AppUseCase {
    /// The host `request_host`, a request's `Host` or authority, names. `None`
    /// when it names none, is not a plain host, or is one the allowed-host
    /// list refuses, so no enrolment string carries it.
    pub fn reached_link_host(&self, request_host: Option<&str>) -> Option<LinkHost> {
        let public_url_host = self
            .public_url_runtime()
            .snapshot()
            .url()
            .and_then(|url| url.host_str().map(str::to_string));
        if !self
            .local_trust_runtime()
            .snapshot()
            .allows_host(request_host, public_url_host.as_deref())
        {
            return None;
        }
        request_host
            .and_then(request_host_name)
            .and_then(|host| normalize_allowed_host(&host))
            .map(LinkHost)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lib_tests::bootstrap;
    use crate::local_trust::LocalTrustPolicy;

    fn address(app: &AppUseCase, host: Option<&str>) -> Option<String> {
        app.reached_link_host(host).map(|host| host.with_port(7000))
    }

    #[tokio::test]
    async fn the_address_is_the_requests_host_with_the_link_port() {
        let (app, _) = bootstrap();
        for (host, expected) in [
            ("scryer.example", "scryer.example:7000"),
            ("Scryer.Example.:8080", "scryer.example:7000"),
            ("192.0.2.4:8080", "192.0.2.4:7000"),
            ("[2001:db8::4]:8080", "[2001:db8::4]:7000"),
            ("[::1]", "[::1]:7000"),
        ] {
            assert_eq!(address(&app, Some(host)).as_deref(), Some(expected));
        }
    }

    #[tokio::test]
    async fn what_is_not_a_plain_host_gives_no_address() {
        let (app, _) = bootstrap();
        assert_eq!(address(&app, None), None);
        for host in [
            "",
            ":8080",
            "a b",
            "a/b",
            "user@scryer.example",
            "scryer.example:port",
            "[scryer.example]:8080",
            "scryer.example#x",
            "scryer..example",
        ] {
            assert_eq!(address(&app, Some(host)), None, "{host:?}");
        }
    }

    #[tokio::test]
    async fn a_host_the_allowed_list_refuses_gives_no_address() {
        let (mut app, _) = bootstrap();
        app.runtime.security.local_trust =
            crate::local_trust::LocalTrustRuntime::new(LocalTrustPolicy {
                allowed_hosts: vec!["scryer.example".to_string()],
                restrict_to_trusted_proxies: false,
            });
        assert_eq!(address(&app, Some("other.example:8080")), None);
        for allowed in ["scryer.example:8080", "192.0.2.4:8080", "[2001:db8::4]"] {
            assert!(address(&app, Some(allowed)).is_some(), "{allowed}");
        }
    }

    #[test]
    fn every_failure_has_its_own_code() {
        let codes: std::collections::BTreeSet<_> = LinkFailure::CODES.iter().collect();
        assert_eq!(codes.len(), LinkFailure::ALL.len());
        for failure in LinkFailure::ALL {
            assert_eq!(LinkFailure::parse(failure.code()), Some(*failure));
        }
    }
}
