//! Where the worker link stands, and the web address an enrolment names.
//!
//! Workers reach the link at Scryer's web address. That address comes from
//! one of three places: the public URL, when one is configured; else what the
//! administrator's request said; and for a worker that pairs, the address the
//! worker says it reached Scryer at, which only its own enrolment carries.

pub use scryer_transcode_link::enrol::WebAddress;

use crate::AppUseCase;
use crate::local_trust::{normalize_allowed_host, request_host_name};
use crate::public_url::RequestAddress;

crate::reason_codes! {
    /// Why Scryer does not let workers connect.
    pub enum LinkFailure {
        /// Scryer's link key could not be loaded or created.
        IdentityUnavailable => "TRANSCODE_LINK_IDENTITY_UNAVAILABLE",
    }
}

/// Whether enrolled workers can connect.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum LinkState {
    /// Not opened: transcoding has not been on since Scryer started.
    #[default]
    Off,
    Open,
    Failed(LinkFailure),
}

impl LinkState {
    pub fn is_open(self) -> bool {
        match self {
            Self::Open => true,
            Self::Off | Self::Failed(_) => false,
        }
    }
}

/// The web address a worker is told to connect to, at a host the allowed-host
/// list lets it name. Made by [`AppUseCase::reached_link_address`] and
/// [`AppUseCase::worker_link_address`] alone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LinkAddress(WebAddress);

impl LinkAddress {
    pub fn web(&self) -> &WebAddress {
        &self.0
    }

    #[cfg(test)]
    pub(crate) fn for_test(address: &str) -> Self {
        Self(address.parse().expect("a web address"))
    }
}

impl AppUseCase {
    /// Scryer's web address, for a worker an administrator adds with
    /// `request`: the configured public URL, else where the request reached
    /// Scryer, under the base path in both. A public URL that names this
    /// computer alone gives way to a request that came in at another address.
    /// `None` when neither says one, the
    /// configured one is not valid, or the host is not a plain one or one the
    /// allowed-host list refuses, so that no enrolment carries it.
    pub fn reached_link_address(&self, request: Option<&RequestAddress>) -> Option<LinkAddress> {
        let public_url = self.public_url_runtime();
        let reached = |request: &RequestAddress| {
            let RequestAddress { scheme, authority } = request;
            // What follows a host in a URL is not part of one.
            normalize_allowed_host(&request_host_name(authority)?)?;
            url::Url::parse(&format!("{}://{authority}", scheme.as_str())).ok()
        };
        let url = match public_url.snapshot().resolve().ok()? {
            // A public URL on this computer alone is no address for a worker
            // on another one, where the request came in at one that is.
            Some(url) if this_computer_alone(&url) => request
                .and_then(reached)
                .filter(|reached| !this_computer_alone(reached))
                .unwrap_or(url),
            Some(url) => url,
            None => reached(request?)?,
        };
        let host = normalize_allowed_host(&request_host_name(url.host_str()?)?)?;
        let host = match host.parse::<std::net::Ipv6Addr>() {
            Ok(ip) => format!("[{ip}]"),
            Err(_) => host,
        };
        let port = url
            .port()
            .map(|port| format!(":{port}"))
            .unwrap_or_default();
        let base_path = &public_url.addressing().base_path;
        let address = format!("{}://{host}{port}{base_path}", url.scheme());
        self.worker_link_address(address.parse().ok()?)
    }

    /// `address`, where a waiting worker says it reached Scryer, for that
    /// worker's own enrolment. `None` when the allowed-host list refuses its
    /// host.
    pub fn worker_link_address(&self, address: WebAddress) -> Option<LinkAddress> {
        let public_url_host = self
            .public_url_runtime()
            .snapshot()
            .url()
            .and_then(|url| url.host_str().map(str::to_string));
        self.local_trust_runtime()
            .snapshot()
            .allows_host(Some(address.host()), public_url_host.as_deref())
            .then_some(LinkAddress(address))
    }
}

/// Whether `url` names this computer and no other: `localhost` or a loopback
/// address.
fn this_computer_alone(url: &url::Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(name)) => {
            let name = name.trim_end_matches('.');
            name.eq_ignore_ascii_case("localhost")
                || name.to_ascii_lowercase().ends_with(".localhost")
        }
        Some(url::Host::Ipv4(ip)) => ip.is_loopback(),
        Some(url::Host::Ipv6(ip)) => ip.is_loopback(),
        None => false,
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;
    use crate::lib_tests::bootstrap;
    use crate::local_trust::{LocalTrustPolicy, LocalTrustRuntime};
    use crate::public_url::{InstanceAddressing, PublicUrlPolicy, WebScheme};

    fn request(scheme: WebScheme, authority: &str) -> RequestAddress {
        RequestAddress {
            scheme,
            authority: authority.to_string(),
        }
    }

    fn told(app: &AppUseCase, scheme: WebScheme, authority: &str) -> Option<String> {
        app.reached_link_address(Some(&request(scheme, authority)))
            .map(|address| address.web().to_string())
    }

    fn install(app: &AppUseCase, public_url: Option<&str>, base_path: &str) {
        app.install_public_url(
            PublicUrlPolicy::new(None, public_url),
            InstanceAddressing {
                base_path: base_path.to_string(),
                ..Default::default()
            },
        );
    }

    #[tokio::test]
    async fn the_address_is_the_one_the_request_was_made_to() {
        use WebScheme::{Http, Https};
        let (app, _) = bootstrap();
        for (scheme, authority, expected) in [
            (Http, "scryer.example", "http://scryer.example"),
            (Http, "Scryer.Example.:8080", "http://scryer.example:8080"),
            (Https, "scryer.example:443", "https://scryer.example"),
            (Https, "192.0.2.4:8443", "https://192.0.2.4:8443"),
            (Http, "[2001:db8::4]:8080", "http://[2001:db8::4]:8080"),
            (Http, "[::1]", "http://[::1]"),
        ] {
            assert_eq!(told(&app, scheme, authority).as_deref(), Some(expected));
        }
        install(&app, None, "/scryer");
        assert_eq!(
            told(&app, Http, "scryer.example:8080").as_deref(),
            Some("http://scryer.example:8080/scryer")
        );
    }

    #[tokio::test]
    async fn the_public_url_wins_over_the_request() {
        let (app, _) = bootstrap();
        for (public_url, base_path, expected) in [
            ("https://media.example", "", "https://media.example"),
            (
                "http://media.example:81",
                "/scryer",
                "http://media.example:81/scryer",
            ),
            (
                "https://media.example/scryer",
                "/scryer",
                "https://media.example/scryer",
            ),
        ] {
            install(&app, Some(public_url), base_path);
            assert_eq!(
                told(&app, WebScheme::Http, "192.0.2.4:8080").as_deref(),
                Some(expected)
            );
            let without_request = app.reached_link_address(None);
            assert_eq!(
                without_request.map(|address| address.web().to_string()),
                Some(expected.to_string())
            );
        }
        // One that cannot be used is not passed over for a guess.
        install(&app, Some("media.example"), "");
        assert_eq!(told(&app, WebScheme::Http, "192.0.2.4:8080"), None);
    }

    #[tokio::test]
    async fn a_public_url_on_this_computer_gives_way_to_a_request_from_elsewhere() {
        use WebScheme::Http;
        let (app, _) = bootstrap();
        for public_url in [
            "http://localhost:3000",
            "http://127.0.0.1:3000",
            "http://[::1]:3000",
            "http://dev.localhost:3000",
        ] {
            install(&app, Some(public_url), "");
            for (authority, expected) in [
                ("192.0.2.4:8080", "http://192.0.2.4:8080"),
                ("scryer.example:8080", "http://scryer.example:8080"),
                // Asked on this computer too: the public URL stands.
                ("localhost:8080", public_url),
                ("127.0.0.1:8080", public_url),
            ] {
                assert_eq!(
                    told(&app, Http, authority).as_deref(),
                    Some(expected),
                    "{public_url} {authority}"
                );
            }
            // With no request, or one that names no plain host, it stands.
            let alone = app.reached_link_address(None);
            assert_eq!(
                alone.map(|a| a.web().to_string()).as_deref(),
                Some(public_url)
            );
            assert_eq!(told(&app, Http, "a b").as_deref(), Some(public_url));
        }
        install(&app, Some("http://localhost:3000"), "/scryer");
        assert_eq!(
            told(&app, Http, "192.0.2.4:8080").as_deref(),
            Some("http://192.0.2.4:8080/scryer")
        );
    }

    #[tokio::test]
    async fn what_is_not_a_plain_host_gives_no_address() {
        let (app, _) = bootstrap();
        assert_eq!(app.reached_link_address(None), None);
        for authority in [
            "",
            ":8080",
            "a b",
            "a/b",
            "user@scryer.example",
            "scryer.example:port",
            "scryer.example:70000",
            "[scryer.example]:8080",
            "scryer.example#x",
            "scryer.example?x",
            "scryer..example",
        ] {
            assert_eq!(
                told(&app, WebScheme::Http, authority),
                None,
                "{authority:?}"
            );
        }
    }

    #[tokio::test]
    async fn a_host_the_allowed_list_refuses_gives_no_address() {
        let (mut app, _) = bootstrap();
        app.runtime.security.local_trust = LocalTrustRuntime::new(LocalTrustPolicy {
            allowed_hosts: vec!["scryer.example".to_string()],
            restrict_to_trusted_proxies: false,
        });
        assert_eq!(told(&app, WebScheme::Http, "other.example:8080"), None);
        let said = |address: &str| app.worker_link_address(address.parse().expect("an address"));
        assert_eq!(said("https://other.example/scryer"), None);
        for allowed in ["scryer.example:8080", "192.0.2.4:8080", "[2001:db8::4]"] {
            assert!(told(&app, WebScheme::Http, allowed).is_some(), "{allowed}");
            assert!(said(&format!("http://{allowed}")).is_some(), "{allowed}");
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
