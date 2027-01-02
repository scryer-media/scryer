//! The mDNS responder that announces Scryer on the local network.
//!
//! When and what to announce is the application's
//! ([`scryer_application::transcoding::local_network`]); this is the socket
//! side, over the `mdns-sd` crate, which runs one thread of its own while
//! something is announced and none otherwise.

use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;

use scryer_application::transcoding::local_network::LocalNetworkAnnouncer;

/// The announcer of this platform. Android delivers no multicast to an app
/// without a permission and a lock Scryer does not ask for, so nothing is
/// announced there.
pub(crate) fn announcer(listening: SocketAddr) -> Option<Arc<dyn LocalNetworkAnnouncer>> {
    #[cfg(not(target_os = "android"))]
    {
        Some(Arc::new(responder::MdnsAnnouncer::new(listening)))
    }
    #[cfg(target_os = "android")]
    {
        let _ = listening;
        None
    }
}

/// Which of the host's addresses the listener answers on.
#[cfg_attr(target_os = "android", allow(dead_code))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Reach {
    /// This computer only: there is nothing to announce.
    ThisComputer,
    One(IpAddr),
    EveryIpv4,
    Every,
}

#[cfg_attr(target_os = "android", allow(dead_code))]
fn reach(listening: IpAddr) -> Reach {
    match listening.to_canonical() {
        ip if ip.is_loopback() => Reach::ThisComputer,
        ip if !ip.is_unspecified() => Reach::One(ip),
        IpAddr::V4(_) => Reach::EveryIpv4,
        IpAddr::V6(_) => Reach::Every,
    }
}

#[cfg(not(target_os = "android"))]
mod responder {
    use std::net::{IpAddr, SocketAddr};
    use std::sync::{Mutex, PoisonError};
    use std::time::Duration;

    use async_trait::async_trait;
    use mdns_sd::{IfKind, ServiceDaemon, ServiceInfo};
    use scryer_application::transcoding::local_network::{
        AnnounceError, Announcement, LocalNetworkAnnouncer, SERVICE_TYPE,
    };

    use super::{Reach, reach};

    /// How often the responder looks whether the host's addresses changed.
    /// Its own default is every five seconds.
    const ADDRESS_CHECK_SECS: u32 = 60;
    /// How long stopping waits for the goodbye to be sent.
    const STOP_TIMEOUT: Duration = Duration::from_secs(2);

    struct Announced {
        daemon: ServiceDaemon,
        full_name: String,
    }

    pub(super) struct MdnsAnnouncer {
        listening: SocketAddr,
        announced: Mutex<Option<Announced>>,
    }

    impl MdnsAnnouncer {
        pub(super) fn new(listening: SocketAddr) -> Self {
            Self {
                listening,
                announced: Mutex::new(None),
            }
        }

        fn take(&self) -> Option<Announced> {
            self.announced
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .take()
        }
    }

    /// The service as the responder publishes it.
    pub(super) fn service(
        announcement: &Announcement,
        reach: Reach,
    ) -> Result<ServiceInfo, AnnounceError> {
        // A name of its own for this run: the host's `.local` name belongs to
        // the system's responder, which would take ours for a conflict.
        let host = format!("scryer-{}.local.", uuid::Uuid::new_v4().simple());
        let addresses: Vec<IpAddr> = match reach {
            Reach::ThisComputer => return Err(AnnounceError::OnlyThisComputer),
            Reach::One(ip) => vec![ip],
            Reach::EveryIpv4 | Reach::Every => Vec::new(),
        };
        let text: Vec<(&str, &str)> = announcement
            .text
            .iter()
            .map(|(key, value)| (*key, value.as_str()))
            .collect();
        let info = ServiceInfo::new(
            SERVICE_TYPE,
            &announcement.instance_name,
            &host,
            addresses.as_slice(),
            announcement.port,
            text.as_slice(),
        )
        .map_err(|_| AnnounceError::NotRegistered)?;
        Ok(match reach {
            Reach::ThisComputer | Reach::One(_) => info,
            Reach::EveryIpv4 | Reach::Every => info.enable_addr_auto(),
        })
    }

    fn start(info: ServiceInfo, reach: Reach) -> Result<Announced, AnnounceError> {
        let daemon = ServiceDaemon::new().map_err(|_| AnnounceError::SocketUnavailable)?;
        // A loopback address is of no use to another computer, and neither is
        // an IPv6 one while Scryer listens on IPv4.
        let mut left_out = vec![IfKind::LoopbackV4, IfKind::LoopbackV6];
        match reach {
            Reach::EveryIpv4 | Reach::One(IpAddr::V4(_)) => left_out.push(IfKind::IPv6),
            Reach::One(IpAddr::V6(_)) => left_out.push(IfKind::IPv4),
            Reach::ThisComputer | Reach::Every => {}
        }
        let full_name = info.get_fullname().to_string();
        let registered = daemon
            .set_ip_check_interval(ADDRESS_CHECK_SECS)
            .and_then(|()| daemon.disable_interface(left_out))
            .and_then(|()| daemon.register(info));
        let announced = Announced { daemon, full_name };
        match registered {
            Ok(()) => Ok(announced),
            Err(_) => {
                stop(&announced);
                Err(AnnounceError::NotRegistered)
            }
        }
    }

    /// Send the goodbye and end the responder's thread. Blocks for up to
    /// twice [`STOP_TIMEOUT`].
    fn stop(announced: &Announced) {
        if let Ok(done) = announced.daemon.unregister(&announced.full_name) {
            let _ = done.recv_timeout(STOP_TIMEOUT);
        }
        if let Ok(done) = announced.daemon.shutdown() {
            let _ = done.recv_timeout(STOP_TIMEOUT);
        }
    }

    #[async_trait]
    impl LocalNetworkAnnouncer for MdnsAnnouncer {
        async fn announce(&self, announcement: &Announcement) -> Result<(), AnnounceError> {
            self.withdraw().await;
            let reach = reach(self.listening.ip());
            let info = service(announcement, reach)?;
            let announced = tokio::task::spawn_blocking(move || start(info, reach))
                .await
                .map_err(|_| AnnounceError::SocketUnavailable)??;
            *self
                .announced
                .lock()
                .unwrap_or_else(PoisonError::into_inner) = Some(announced);
            Ok(())
        }

        async fn withdraw(&self) {
            let Some(announced) = self.take() else {
                return;
            };
            if tokio::task::spawn_blocking(move || stop(&announced))
                .await
                .is_err()
            {
                tracing::warn!("the local network announcement did not stop cleanly");
            }
        }
    }
}

#[cfg(all(test, not(target_os = "android")))]
mod tests {
    use super::*;
    use scryer_application::transcoding::local_network::{
        AnnounceError, Announcement, SERVICE_TYPE, WebAddress,
    };

    fn announcement() -> Announcement {
        Announcement::new(&WebAddress {
            port: 8080,
            base_path: "/scryer".to_string(),
            tls: true,
            host_name: Some("media-box.example".to_string()),
        })
    }

    #[test]
    fn a_listener_is_announced_only_where_it_answers() {
        for (listening, expected) in [
            ("127.0.0.1", Reach::ThisComputer),
            ("::1", Reach::ThisComputer),
            ("0.0.0.0", Reach::EveryIpv4),
            ("::", Reach::Every),
            ("192.0.2.7", Reach::One("192.0.2.7".parse().expect("ip"))),
        ] {
            assert_eq!(reach(listening.parse().expect("ip")), expected);
        }
    }

    #[test]
    fn the_service_carries_the_announcement_and_nothing_else() {
        let info = responder::service(&announcement(), Reach::EveryIpv4).expect("service");
        assert_eq!(info.get_type(), SERVICE_TYPE);
        assert_eq!(
            info.get_fullname(),
            format!("media-box.{SERVICE_TYPE}"),
            "the instance is named after the host"
        );
        assert_eq!(info.get_port(), 8080);
        assert!(info.is_addr_auto());
        assert!(!info.get_hostname().contains("media-box"));
        let mut text: Vec<(String, String)> = info
            .get_properties()
            .iter()
            .map(|property| (property.key().to_string(), property.val_str().to_string()))
            .collect();
        text.sort();
        assert_eq!(
            text,
            [("pair", "1"), ("path", "/scryer"), ("tls", "1"), ("v", "1")]
                .map(|(key, value)| (key.to_string(), value.to_string()))
        );
    }

    #[test]
    fn a_listener_on_this_computer_only_is_not_announced() {
        assert_eq!(
            responder::service(&announcement(), Reach::ThisComputer).err(),
            Some(AnnounceError::OnlyThisComputer)
        );
        let ip = "192.0.2.7".parse().expect("ip");
        let one = responder::service(&announcement(), Reach::One(ip)).expect("service");
        assert!(!one.is_addr_auto());
        assert_eq!(one.get_addresses().iter().count(), 1);
    }
}
