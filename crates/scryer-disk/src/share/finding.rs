//! Finding SMB servers on the local network.
//!
//! One short run asks by mDNS and by WS-Discovery, over IPv4, on every
//! network this machine is on. The sockets use a free port each, so servers
//! answer straight to it and nothing else on this machine is disturbed. That
//! is also what lets it work on Android, whose Wi-Fi drops what is sent to a
//! group but not what is sent to the device. What comes back is a suggestion
//! to show: any machine on the network can claim any name.
//!
//! "Nobody answered" is only said when a question went out. A search that
//! could not ask fails with the reason.

use std::collections::BTreeMap;
use std::io;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use smb_share::discovery::{
    Discovery, DiscoveryOptions, DiscoverySocket, Found, MULTICAST_HOPS, Membership, ServerId,
    SocketKind, SocketRefused,
};
use tokio::net::UdpSocket;
use tokio::time::Instant;

use super::driver::run;
use crate::network::{FoundServer, ShareProblem};

/// The most networks one search asks on.
const MOST_NETWORKS: usize = 8;
/// The most servers one search reports.
const MOST_SERVERS: usize = 256;
/// Lost questions are asked once more after this long (RFC 6762, 5.2).
const ASK_AGAIN_AFTER: Duration = Duration::from_secs(1);
/// What the run is given past its listening time before it is dropped.
const SLACK: Duration = Duration::from_secs(2);

/// Why a search asked nobody.
#[derive(Debug, thiserror::Error)]
enum NotSearched {
    #[error("this machine's networks could not be listed")]
    Networks(#[source] io::Error),
    #[error("this machine is on no IPv4 network")]
    NoNetwork,
    /// The last refusal, when every network refused.
    #[error("no network took a socket")]
    NoSocket(#[source] io::Error),
    /// No question went out, or every socket failed with nothing heard. The
    /// first cause a socket gave, when one did.
    #[error("the network refused the search")]
    Refused(#[source] Option<SocketRefused>),
}

impl From<NotSearched> for ShareProblem {
    fn from(cause: NotSearched) -> Self {
        match cause {
            NotSearched::Networks(_) => Self::Other,
            NotSearched::NoNetwork | NotSearched::NoSocket(_) | NotSearched::Refused(_) => {
                Self::Unreachable
            }
        }
    }
}

/// One network this machine is on: its own address there and the mask.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Network {
    address: Ipv4Addr,
    mask: Ipv4Addr,
}

impl Network {
    /// Whether an answer can have come from this network. The sockets hear
    /// unicast answers, so the sender is checked here (RFC 6762 section 11).
    fn holds(self, sender: IpAddr) -> bool {
        let IpAddr::V4(sender) = sender else {
            return false;
        };
        let mask = u32::from(self.mask);
        sender.is_link_local() || u32::from(sender) & mask == u32::from(self.address) & mask
    }
}

/// The IPv4 networks to search: every interface with an address that is not
/// this machine talking to itself, at most [`MOST_NETWORKS`]. Android lets an
/// app list addresses this way; it hides only the hardware addresses.
fn networks() -> io::Result<Vec<Network>> {
    let mut networks: Vec<Network> = if_addrs::get_if_addrs()?
        .into_iter()
        .filter(|interface| !interface.is_loopback())
        .filter_map(|interface| match interface.addr {
            if_addrs::IfAddr::V4(v4) => Some(Network {
                address: v4.ip,
                mask: v4.netmask,
            }),
            if_addrs::IfAddr::V6(_) => None,
        })
        .collect();
    networks.dedup();
    networks.truncate(MOST_NETWORKS);
    Ok(networks)
}

struct Socket {
    socket: UdpSocket,
    network: Network,
    /// Set once any socket of the search has sent a question.
    asked: Arc<AtomicBool>,
}

#[async_trait::async_trait]
impl DiscoverySocket for Socket {
    async fn send_to(&mut self, datagram: &[u8], to: SocketAddr) -> Result<(), SocketRefused> {
        match self.socket.send_to(datagram, to).await {
            Ok(_) => {
                self.asked.store(true, Ordering::Relaxed);
                Ok(())
            }
            Err(error) => Err(refused(&error)),
        }
    }

    async fn recv_from(&mut self, buf: &mut [u8]) -> Result<(usize, SocketAddr), SocketRefused> {
        loop {
            match self.socket.recv_from(buf).await {
                Ok((length, from)) if self.network.holds(from.ip()) => return Ok((length, from)),
                Ok(_) => {}
                // These report an earlier send, not this socket.
                Err(error)
                    if matches!(
                        error.kind(),
                        io::ErrorKind::ConnectionRefused | io::ErrorKind::ConnectionReset
                    ) => {}
                Err(error) => return Err(refused(&error)),
            }
        }
    }
}

fn refused(error: &io::Error) -> SocketRefused {
    match error.kind() {
        io::ErrorKind::PermissionDenied => SocketRefused::NotPermitted,
        io::ErrorKind::NetworkDown => SocketRefused::NetworkDown,
        io::ErrorKind::NetworkUnreachable | io::ErrorKind::HostUnreachable => {
            SocketRefused::Unreachable
        }
        _ => SocketRefused::Closed,
    }
}

/// A socket on a free port of the network's own address. Binding to that
/// address is what sends its multicast out of that interface; neither that
/// nor the hop limit takes a privilege.
async fn open(network: Network, asked: Arc<AtomicBool>) -> io::Result<Socket> {
    let socket = UdpSocket::bind((network.address, 0)).await?;
    socket.set_multicast_ttl_v4(u32::from(MULTICAST_HOPS))?;
    Ok(Socket {
        socket,
        network,
        asked,
    })
}

/// The addresses with IPv4 first, each kind in the order it was learned. An
/// IPv4 address needs no interface named to be dialled.
fn dial_order(mut addresses: Vec<IpAddr>) -> Vec<IpAddr> {
    addresses.sort_by_key(|address| !address.is_ipv4());
    addresses
}

/// The servers of a run, by the run's own ids: news of a server replaces
/// what was known, and a server that turned out to be another is dropped.
#[derive(Default)]
struct Servers(BTreeMap<ServerId, Found>);

impl Servers {
    fn learn(&mut self, found: Found) {
        for absorbed in &found.absorbed {
            self.0.remove(absorbed);
        }
        self.0.insert(found.id, found);
    }

    fn listed(self) -> Vec<FoundServer> {
        let mut servers: Vec<FoundServer> = self
            .0
            .into_values()
            .map(|found| {
                let (workgroup, domain) = match found.workgroup {
                    Some(Membership::Workgroup(name)) => (Some(name.as_str().to_string()), None),
                    Some(Membership::Domain(name)) => (None, Some(name.as_str().to_string())),
                    None => (None, None),
                };
                FoundServer {
                    name: found.name.map(|name| name.as_str().to_string()),
                    addresses: dial_order(found.addresses),
                    port: found.port,
                    workgroup,
                    domain,
                }
            })
            .filter(|server| !server.addresses.is_empty())
            .collect();
        // Named servers first, by name; the rest by address.
        servers.sort_by(|a, b| {
            let key = |server: &FoundServer| {
                (
                    server.name.is_none(),
                    server.name.as_deref().map(str::to_lowercase),
                    server.addresses.first().copied(),
                )
            };
            key(a).cmp(&key(b))
        });
        servers.truncate(MOST_SERVERS);
        servers
    }
}

type Sockets = Vec<(SocketKind, Box<dyn DiscoverySocket>)>;

/// Asks on every network, and listens for as long as it is told to.
async fn search(networks: Vec<Network>, listen: Duration) -> Result<Vec<FoundServer>, NotSearched> {
    let asked = Arc::new(AtomicBool::new(false));
    let mut sockets: Sockets = Vec::new();
    let mut refusal = None;
    for network in networks {
        for kind in [SocketKind::MdnsV4, SocketKind::WsDiscoveryV4] {
            // An interface that takes no socket is left out of the search.
            match open(network, Arc::clone(&asked)).await {
                Ok(socket) => sockets.push((kind, Box::new(socket))),
                Err(error) => refusal = Some(error),
            }
        }
    }
    if sockets.is_empty() {
        return Err(refusal.map_or(NotSearched::NoNetwork, NotSearched::NoSocket));
    }
    ask(sockets, &asked, listen).await
}

/// Runs one search over open sockets, which set `asked` when they send.
async fn ask(
    sockets: Sockets,
    asked: &AtomicBool,
    listen: Duration,
) -> Result<Vec<FoundServer>, NotSearched> {
    let opened = sockets.len();
    let seed = *uuid::Uuid::new_v4().as_bytes();
    let mut discovery = Discovery::run(sockets, DiscoveryOptions::new(seed));
    let started = Instant::now();
    let ends = started + listen;
    let mut asks_again = Some(started + ASK_AGAIN_AFTER);
    let mut servers = Servers::default();
    let mut every_socket_failed = false;
    loop {
        let until = asks_again.map_or(ends, |again| again.min(ends));
        match tokio::time::timeout_at(until, discovery.next()).await {
            Ok(Some(found)) => servers.learn(found),
            // What was heard so far is the answer.
            Ok(None) => {
                every_socket_failed = true;
                break;
            }
            Err(_) if until >= ends => break,
            Err(_) => {
                asks_again = None;
                discovery.resend();
            }
        }
    }
    let servers = servers.listed();
    let faults = &discovery.notes().socket_faults;
    tracing::info!(
        sockets = opened,
        servers = servers.len(),
        ?faults,
        "searched the local network for file servers"
    );
    if servers.is_empty() && (every_socket_failed || !asked.load(Ordering::Relaxed)) {
        return Err(NotSearched::Refused(faults.first().map(|fault| fault.why)));
    }
    Ok(servers)
}

/// [`crate::Disk::find_network_servers`].
pub(crate) fn find_servers(listen: Duration) -> Result<Vec<FoundServer>, ShareProblem> {
    let searched = match networks() {
        Ok(networks) => {
            run(listen + SLACK, search(networks, listen)).map_err(|_| ShareProblem::Other)?
        }
        Err(error) => Err(NotSearched::Networks(error)),
    };
    searched.map_err(|cause| {
        tracing::warn!(
            ?cause,
            "the local network was not searched for file servers"
        );
        cause.into()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_senders_on_the_searched_network_are_heard() {
        let network = Network {
            address: "172.16.4.10".parse().unwrap(),
            mask: "255.255.255.0".parse().unwrap(),
        };
        assert!(network.holds("172.16.4.254".parse().unwrap()));
        assert!(network.holds("169.254.3.4".parse().unwrap()));
        assert!(!network.holds("172.16.5.1".parse().unwrap()));
        assert!(!network.holds("8.8.8.8".parse().unwrap()));
        assert!(!network.holds("fe80::1".parse().unwrap()));
    }

    #[test]
    fn ipv4_addresses_are_dialled_first() {
        let learned: Vec<IpAddr> = ["fe80::1", "172.16.4.100", "fe80::2", "10.0.0.1"]
            .iter()
            .map(|address| address.parse().unwrap())
            .collect();
        let ordered: Vec<String> = dial_order(learned)
            .iter()
            .map(ToString::to_string)
            .collect();
        assert_eq!(ordered, ["172.16.4.100", "10.0.0.1", "fe80::1", "fe80::2"]);
    }

    #[test]
    fn socket_errors_keep_their_cause() {
        let of = |kind: io::ErrorKind| refused(&io::Error::from(kind));
        assert_eq!(
            of(io::ErrorKind::PermissionDenied),
            SocketRefused::NotPermitted
        );
        assert_eq!(of(io::ErrorKind::NetworkDown), SocketRefused::NetworkDown);
        assert_eq!(
            of(io::ErrorKind::NetworkUnreachable),
            SocketRefused::Unreachable
        );
        assert_eq!(of(io::ErrorKind::BrokenPipe), SocketRefused::Closed);
    }

    /// A socket no server ever answers.
    struct Silent {
        sends: Result<(), SocketRefused>,
        hears: Option<SocketRefused>,
        asked: Arc<AtomicBool>,
    }

    #[async_trait::async_trait]
    impl DiscoverySocket for Silent {
        async fn send_to(&mut self, _: &[u8], _: SocketAddr) -> Result<(), SocketRefused> {
            if self.sends.is_ok() {
                self.asked.store(true, Ordering::Relaxed);
            }
            self.sends
        }

        async fn recv_from(&mut self, _: &mut [u8]) -> Result<(usize, SocketAddr), SocketRefused> {
            match self.hears {
                Some(why) => Err(why),
                None => std::future::pending().await,
            }
        }
    }

    /// Runs on a clock that moves by itself, so nothing is waited for.
    fn on_a_moving_clock<T>(search: impl Future<Output = T>) -> T {
        tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .start_paused(true)
            .build()
            .unwrap()
            .block_on(search)
    }

    fn ask_silence(
        sends: Result<(), SocketRefused>,
        hears: Option<SocketRefused>,
    ) -> Result<Vec<FoundServer>, NotSearched> {
        let asked = Arc::new(AtomicBool::new(false));
        let socket = Silent {
            sends,
            hears,
            asked: Arc::clone(&asked),
        };
        on_a_moving_clock(ask(
            vec![(SocketKind::MdnsV4, Box::new(socket))],
            &asked,
            Duration::from_secs(3),
        ))
    }

    #[test]
    fn silence_after_a_question_is_no_servers() {
        assert_eq!(ask_silence(Ok(()), None).unwrap(), []);
    }

    #[test]
    fn a_question_that_never_went_out_is_a_failure() {
        assert!(matches!(
            ask_silence(Err(SocketRefused::NotPermitted), None),
            Err(NotSearched::Refused(Some(SocketRefused::NotPermitted)))
        ));
    }

    #[test]
    fn losing_every_socket_with_nothing_heard_is_a_failure() {
        assert!(matches!(
            ask_silence(Ok(()), Some(SocketRefused::NetworkDown)),
            Err(NotSearched::Refused(Some(SocketRefused::NetworkDown)))
        ));
    }

    #[test]
    fn a_machine_on_no_ipv4_network_did_not_search() {
        let searched = on_a_moving_clock(search(Vec::new(), Duration::from_secs(3)));
        assert!(matches!(searched, Err(NotSearched::NoNetwork)));
        assert_eq!(
            ShareProblem::from(NotSearched::NoNetwork),
            ShareProblem::Unreachable
        );
    }
}
