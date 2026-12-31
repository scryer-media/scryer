//! The download clients of the Sonarr/Radarr compatibility API.
//!
//! A client that registers Scryer as its Arr reads this list to find the
//! Arr download clients that point at it. Each configured client is reported
//! with the address it is reached at and the category Scryer files the
//! flavor's downloads under. Keys, passwords and other secrets in a client's
//! configuration are never reported.
//!
//! A client may also be tested, as Sonarr's own test does: Scryer dials the
//! client with its saved settings. The test may change only the URL base, so
//! it reaches only the host the client is configured with. InfiniDysk proves
//! a client is itself this way, by testing it under a URL base of its own.

use std::collections::HashMap;

use scryer_domain::{DownloadClientConfig, MediaFacet};
use serde_json::Value;

use super::queue::client_protocol;
use super::refusal;
use super::{ArrIdKind, ArrQueueProtocol, arr_id_of};
use crate::catalog_helpers::{
    DownloadClientRoutingEntry, default_download_client_routing_entry,
    parse_download_client_routing_entry, parse_download_client_routing_map,
};
use crate::{AppError, AppResult, AppUseCase};

/// A download client as the compatibility API reports it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ArrDownloadClientView {
    pub arr_id: i64,
    pub name: String,
    pub enabled: bool,
    /// The client's place in the order a grab tries clients, lowest first.
    pub priority: i64,
    pub protocol: ArrQueueProtocol,
    /// The Sonarr/Radarr implementation name of the client's type.
    pub implementation: String,
    pub host: Option<String>,
    pub port: Option<i64>,
    pub use_ssl: bool,
    pub url_base: Option<String>,
    /// The category the flavor's downloads are filed under: the routing
    /// entry's, else the facet's default category, as a grab chooses it.
    pub category: Option<String>,
    pub remove_completed: bool,
    pub remove_failed: bool,
}

/// Whose routing entries a list is read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ArrRoutingScope {
    Library,
    Facet,
}

/// The routing entries a grab would read, by client id.
#[derive(Debug)]
struct ArrClientRouting {
    scope: ArrRoutingScope,
    entries: HashMap<String, ArrRoutedClient>,
}

/// One client's routing entry and its 1-based place in the routing, whose key
/// order is the order a grab tries the clients in.
#[derive(Debug)]
struct ArrRoutedClient {
    position: i64,
    entry: DownloadClientRoutingEntry,
}

impl ArrClientRouting {
    fn parse(scope: ArrRoutingScope, raw_json: &str) -> Option<Self> {
        let entries = parse_download_client_routing_map(raw_json)?
            .into_iter()
            .zip(1..)
            .map(|((client_id, config), position)| {
                let entry = parse_download_client_routing_entry(&config);
                (client_id, ArrRoutedClient { position, entry })
            })
            .collect();
        Some(Self { scope, entries })
    }

    /// The entry a grab uses for `client_id`. A client a facet's routing does
    /// not name takes grabs; one a library's own routing does not name takes
    /// none.
    fn entry(&self, client_id: &str) -> DownloadClientRoutingEntry {
        self.entries
            .get(client_id)
            .map(|routed| routed.entry.clone())
            .unwrap_or_else(|| DownloadClientRoutingEntry {
                enabled: match self.scope {
                    ArrRoutingScope::Library => false,
                    ArrRoutingScope::Facet => true,
                },
                ..default_download_client_routing_entry()
            })
    }

    /// The priority a grab gives a client: its place in the routing, with the
    /// clients the routing does not name after every one it does. Routing that
    /// names no client leaves the order to `client_priority`, the client's own.
    fn priority(&self, client_id: &str, client_priority: i64) -> i64 {
        if self.entries.is_empty() {
            return client_priority;
        }
        self.entries.get(client_id).map_or_else(
            || i64::try_from(self.entries.len()).map_or(i64::MAX, |named| named.saturating_add(1)),
            |routed| routed.position,
        )
    }
}

/// A download client test as an Arr posts it: the client and the address it
/// asks to dial.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ArrDownloadClientTest {
    pub arr_id: i64,
    pub host: Option<String>,
    pub port: Option<i64>,
    pub use_ssl: bool,
    pub url_base: Option<String>,
}

impl AppUseCase {
    /// Dials the configured client `test` names, with its saved settings and
    /// the URL base `test` gives. Any other difference from the saved
    /// settings is refused, so the test reaches only the client's own host.
    /// The caller has checked the actor may use the compatibility API here.
    pub async fn arr_compat_test_download_client(
        &self,
        test: ArrDownloadClientTest,
    ) -> AppResult<()> {
        let unknown = || {
            AppError::validation_refused(
                refusal::ArrCompatRefusal::DownloadClientUnknown,
                format!("Download client {} does not exist", test.arr_id),
            )
        };
        let client_id = self
            .arr_compat()
            .scryer_id(ArrIdKind::DownloadClient, test.arr_id)
            .await?
            .ok_or_else(unknown)?;
        let config = self
            .services
            .integrations
            .download_client_configs
            .get_by_id(&client_id)
            .await?
            .ok_or_else(unknown)?;
        let client_type = config.client_type.trim().to_lowercase();
        let mut settings: Value =
            scryer_codec::json::from_str(&config.config_json).unwrap_or(Value::Null);
        let saved = client_address(&settings);
        if !crate::NATIVE_DOWNLOAD_CLIENT_TYPES.contains(&client_type.as_str())
            || !settings.is_object()
            || setting_string(&settings, &["host"]).is_none()
        {
            return Err(AppError::validation_refused(
                refusal::ArrCompatRefusal::DownloadClientTestUnsupported,
                format!("Download client {} cannot be tested here", config.name),
            ));
        }
        if !same_address(&saved, &test) {
            return Err(AppError::validation_refused(
                refusal::ArrCompatRefusal::DownloadClientAddressMismatch,
                "Only the URL base of a download client may change in a test",
            ));
        }
        let object = settings.as_object_mut().expect("settings are an object");
        object.remove("urlBase");
        object.insert(
            "url_base".to_string(),
            test.url_base.clone().map_or(Value::Null, Value::String),
        );
        let proxy = self
            .resolve_download_client_test_proxy(config.proxy_config_id.as_deref())
            .await?;
        self.dial_native_download_client(&client_type, &settings.to_string(), proxy.as_ref())
            .await
    }

    /// Every configured download client, as the compatibility API of `facet`
    /// reports it. Routing is read as a grab reads it: the library's own
    /// override when `library_id` names a library that has one, else the
    /// facet's. The list is in the order a grab tries the clients. Costs one client list read, the routing and default category
    /// settings, and one id read (with one allocation when a client is new).
    pub async fn arr_compat_download_clients(
        &self,
        facet: &MediaFacet,
        library_id: Option<&str>,
    ) -> AppResult<Vec<ArrDownloadClientView>> {
        let mut configs = self
            .services
            .integrations
            .download_client_configs
            .list(None)
            .await?;
        configs.sort_by(|left, right| {
            left.client_priority
                .cmp(&right.client_priority)
                .then_with(|| left.id.cmp(&right.id))
        });
        let routing = self.arr_compat_routing(facet, library_id).await?;
        let default_category = self.derive_download_category(facet).await;
        let client_ids: Vec<String> = configs.iter().map(|config| config.id.clone()).collect();
        let ids = self
            .arr_compat()
            .arr_ids(ArrIdKind::DownloadClient, &client_ids)
            .await?;
        let provider = self
            .services
            .integrations
            .download_client_plugin_provider
            .available();
        let mut protocols: HashMap<String, ArrQueueProtocol> = HashMap::new();
        let mut views = configs
            .into_iter()
            .map(|config| {
                let protocol = *protocols
                    .entry(config.client_type.clone())
                    .or_insert_with(|| {
                        client_protocol(&crate::accepted_inputs_for_client(
                            &config.client_type,
                            provider,
                        ))
                    });
                let entry = routing.entry(&config.id);
                let priority = routing.priority(&config.id, config.client_priority);
                Ok(client_view(
                    arr_id_of(&ids, &config.id)?,
                    config,
                    protocol,
                    priority,
                    entry,
                    &default_category,
                ))
            })
            .collect::<AppResult<Vec<_>>>()?;
        views.sort_by_key(|view| view.priority);
        Ok(views)
    }

    /// The routing entries a grab for `facet` in `library_id` would read. A
    /// library's routing that cannot be read is passed over for the facet's.
    async fn arr_compat_routing(
        &self,
        facet: &MediaFacet,
        library_id: Option<&str>,
    ) -> AppResult<ArrClientRouting> {
        if let Some(library_id) = library_id
            && let Some(raw) = self
                .load_explicit_download_client_routing_json(library_id)
                .await?
        {
            if let Some(routing) = ArrClientRouting::parse(ArrRoutingScope::Library, &raw) {
                return Ok(routing);
            }
            tracing::warn!(
                library_id,
                "ignoring invalid library-scoped download client routing override"
            );
        }
        if let Some(raw) = self
            .load_download_client_routing_json(facet.as_str())
            .await?
        {
            if let Some(routing) = ArrClientRouting::parse(ArrRoutingScope::Facet, &raw) {
                return Ok(routing);
            }
            tracing::warn!(
                facet = facet.as_str(),
                "ignoring invalid facet-scoped download client routing settings"
            );
        }
        Ok(ArrClientRouting {
            scope: ArrRoutingScope::Facet,
            entries: HashMap::new(),
        })
    }
}

fn client_view(
    arr_id: i64,
    config: DownloadClientConfig,
    protocol: ArrQueueProtocol,
    priority: i64,
    routing: DownloadClientRoutingEntry,
    default_category: &str,
) -> ArrDownloadClientView {
    let settings: Value = scryer_codec::json::from_str(&config.config_json).unwrap_or(Value::Null);
    let address = client_address(&settings);
    ArrDownloadClientView {
        arr_id,
        implementation: implementation_name(&config.client_type),
        name: config.name,
        enabled: config.is_enabled && routing.enabled,
        priority,
        protocol,
        host: address.host,
        port: address.port,
        use_ssl: address.use_ssl,
        url_base: address.url_base,
        category: routing
            .category
            .or_else(|| Some(default_category.to_string())),
        remove_completed: routing.remove_completed,
        remove_failed: routing.remove_failed,
    }
}

/// The Sonarr/Radarr implementation a client type corresponds to. InfiniDysk
/// serves SABnzbd's API, so an Arr adds it as SABnzbd. A type with no Arr
/// counterpart is reported as its own name.
fn implementation_name(client_type: &str) -> String {
    match client_type {
        "sabnzbd" | "infinidysk" => "Sabnzbd",
        "nzbget" => "Nzbget",
        "qbittorrent" => "QBittorrent",
        "transmission" => "Transmission",
        "deluge" => "Deluge",
        "rtorrent" => "RTorrent",
        other => return other.to_string(),
    }
    .to_string()
}

#[derive(Default)]
struct ClientAddress {
    host: Option<String>,
    port: Option<i64>,
    use_ssl: bool,
    url_base: Option<String>,
}

/// Where a client is reached: its host, port, TLS and path settings, else
/// the parts of the base URL it was saved with.
fn client_address(settings: &Value) -> ClientAddress {
    if let Some(host) = setting_string(settings, &["host"]) {
        return ClientAddress {
            host: Some(host),
            port: setting_port(settings),
            use_ssl: setting_bool(settings, &["use_ssl", "useSsl"]),
            url_base: setting_string(settings, &["url_base", "urlBase"]),
        };
    }
    let Some(url) = setting_string(settings, &["base_url", "baseUrl"])
        .and_then(|raw| url::Url::parse(&raw).ok())
    else {
        return ClientAddress::default();
    };
    let path = url.path().trim_end_matches('/');
    ClientAddress {
        host: url.host_str().map(str::to_string),
        port: url.port_or_known_default().map(i64::from),
        use_ssl: url.scheme() == "https",
        url_base: (!path.is_empty()).then(|| path.to_string()),
    }
}

/// Whether a test names the host, port and TLS setting the client is saved
/// with. Host names are compared without regard to case.
fn same_address(saved: &ClientAddress, test: &ArrDownloadClientTest) -> bool {
    let host = |value: Option<&str>| value.map(|host| host.trim().to_ascii_lowercase());
    host(saved.host.as_deref()) == host(test.host.as_deref())
        && saved.port == test.port
        && saved.use_ssl == test.use_ssl
}

fn setting_string(settings: &Value, keys: &[&str]) -> Option<String> {
    keys.iter()
        .find_map(|key| settings.get(*key).and_then(Value::as_str))
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn setting_bool(settings: &Value, keys: &[&str]) -> bool {
    keys.iter()
        .find_map(|key| settings.get(*key))
        .and_then(|value| match value {
            Value::Bool(value) => Some(*value),
            Value::String(value) => value.trim().parse().ok(),
            _ => None,
        })
        .unwrap_or(false)
}

fn setting_port(settings: &Value) -> Option<i64> {
    match settings.get("port")? {
        Value::Number(value) => value.as_i64(),
        Value::String(value) => value.trim().parse().ok(),
        _ => None,
    }
}

#[cfg(all(test, unit_test_group = "1"))]
#[path = "download_clients_tests.rs"]
mod tests;
