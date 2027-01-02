//! Announcing Scryer on the local network.
//!
//! A worker's desktop app asks for Scryer's address. While transcoding is on,
//! the instance setting allows it and workers can connect, so that one can
//! pair, Scryer announces its web address over mDNS for the app to offer. It
//! is a convenience only: what the app finds this way is not trusted, and the
//! worker still has to pair.
//!
//! [`run_local_network_announcement`] owns the announcement. It follows the
//! two switches and the worker link as they change, withdraws the announcement on
//! shutdown, and waits for a change in between. The responder is behind
//! [`LocalNetworkAnnouncer`].

use std::sync::Arc;

use async_trait::async_trait;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

use crate::settings::keys::{HIDDEN_SUBSYSTEMS_KEY, LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY};
use crate::transcoding::availability::next_settings_change;
use crate::{AppResult, AppUseCase};

/// The DNS-SD service type Scryer announces.
pub const SERVICE_TYPE: &str = "_scryer._tcp.local.";
/// The longest instance name DNS-SD carries, in bytes.
const MAX_INSTANCE_NAME_BYTES: usize = 63;
/// The instance name of a host that does not say its own.
const DEFAULT_INSTANCE_NAME: &str = "Scryer";

/// Where this process serves the web app, fixed for its lifetime.
#[derive(Clone, Debug)]
pub struct WebAddress {
    pub port: u16,
    /// The base path as configured; empty when there is none.
    pub base_path: String,
    pub tls: bool,
    /// The host's own name, when it says one.
    pub host_name: Option<String>,
}

/// What is announced: a name, a port and the text records, nothing else.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Announcement {
    pub instance_name: String,
    pub port: u16,
    pub text: Vec<(&'static str, String)>,
}

impl Announcement {
    pub fn new(address: &WebAddress) -> Self {
        let path = match address.base_path.as_str() {
            "" => "/".to_string(),
            path => path.to_string(),
        };
        Self {
            instance_name: instance_name(address.host_name.as_deref()),
            port: address.port,
            text: vec![
                ("v", "1".to_string()),
                ("path", path),
                ("tls", if address.tls { "1" } else { "0" }.to_string()),
                ("pair", "1".to_string()),
            ],
        }
    }
}

/// The host's short name, cut to what DNS-SD carries.
fn instance_name(host_name: Option<&str>) -> String {
    let short = host_name
        .and_then(|name| name.trim().split('.').next())
        .unwrap_or_default();
    let mut name = String::new();
    for c in short.chars().filter(|c| !c.is_control()) {
        if name.len() + c.len_utf8() > MAX_INSTANCE_NAME_BYTES {
            break;
        }
        name.push(c);
    }
    if name.is_empty() {
        name.push_str(DEFAULT_INSTANCE_NAME);
    }
    name
}

/// Why nothing could be announced.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum AnnounceError {
    /// The multicast sockets could not be opened.
    #[error("the multicast sockets could not be opened")]
    SocketUnavailable,
    /// The web app answers on this computer only.
    #[error("Scryer listens on this computer only")]
    OnlyThisComputer,
    /// The responder did not take the service.
    #[error("the service could not be registered")]
    NotRegistered,
}

/// An mDNS responder that announces at most one service.
#[async_trait]
pub trait LocalNetworkAnnouncer: Send + Sync {
    /// Start announcing. On an error nothing is announced and nothing is
    /// left running.
    async fn announce(&self, announcement: &Announcement) -> Result<(), AnnounceError>;
    /// Say goodbye and stop. Does nothing while nothing is announced.
    async fn withdraw(&self);
}

impl AppUseCase {
    /// Whether Scryer announces itself on the local network now: a worker
    /// that finds it could pair, because transcoding is on and the link
    /// is open, and the setting is on.
    async fn announces_on_local_network(&self) -> AppResult<bool> {
        let open = self
            .services
            .config
            .transcode_worker_connections
            .link_state()
            .borrow()
            .is_open();
        Ok(open
            && self.transcoding_turned_on().await?
            && self.local_network_announce_enabled().await?)
    }
}

/// Announce Scryer on the local network whenever both switches are on and
/// workers can connect, until `shutdown`. A host that cannot announce is
/// logged once; it is tried again only when one of them goes off and on.
pub async fn run_local_network_announcement(
    app: AppUseCase,
    announcer: Arc<dyn LocalNetworkAnnouncer>,
    address: WebAddress,
    shutdown: CancellationToken,
) {
    let announcement = Announcement::new(&address);
    let mut settings_changed = app.runtime.events.settings_changed_broadcast.subscribe();
    let mut link = app
        .services
        .config
        .transcode_worker_connections
        .link_state();
    // What the switches last said, whether or not announcing then worked.
    let mut wanted = false;
    let mut failure_logged = false;
    loop {
        let now_wanted = match app.announces_on_local_network().await {
            Ok(now_wanted) => now_wanted,
            Err(error) => {
                warn!(%error, "could not read whether to announce Scryer on the local network");
                wanted
            }
        };
        if now_wanted != wanted {
            wanted = now_wanted;
            if wanted {
                match announcer.announce(&announcement).await {
                    Ok(()) => info!("announcing Scryer on the local network"),
                    Err(error) if !failure_logged => {
                        failure_logged = true;
                        warn!(%error, "Scryer cannot announce itself on the local network; its address has to be typed");
                    }
                    Err(_) => {}
                }
            } else {
                announcer.withdraw().await;
                info!("no longer announcing Scryer on the local network");
            }
        }
        let more = tokio::select! {
            () = shutdown.cancelled() => false,
            more = next_settings_change(&mut settings_changed, |key| {
                key == HIDDEN_SUBSYSTEMS_KEY || key == LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY
            }) => more,
            Ok(()) = link.changed() => true,
        };
        if !more {
            announcer.withdraw().await;
            return;
        }
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;
