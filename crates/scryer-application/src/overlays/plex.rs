//! The Plex side of poster push and list collections: the Plex connections
//! Scryer can change, and Plex's scheduled maintenance hours.
//!
//! Nothing is changed in Plex during its maintenance hours: the work is
//! deferred and a pass runs again when the window ends.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use chrono::{Local, NaiveTime, Timelike};
use scryer_domain::{MediaServerConnection, MediaServerProvider};

use super::ports::{PlexMaintenanceWindow, PosterOverlayPlexClient};
use crate::{AppResult, MediaServerConnectionRepository};

/// How long the list of Plex connections is reused within a pass.
const CONNECTION_CACHE_TTL: Duration = Duration::from_secs(60);
/// How long a server's maintenance hours are reused before asking again.
const MAINTENANCE_CACHE_TTL: Duration = Duration::from_secs(10 * 60);
/// Margin after the maintenance window before work resumes.
const MAINTENANCE_RESUME_MARGIN: Duration = Duration::from_secs(60);

type MaintenanceCache = HashMap<String, (Instant, Option<PlexMaintenanceWindow>)>;

/// Plex's account service. A connection made by signing in to Plex keeps
/// this address and names its server by machine id; one pointing here with
/// no server selected has nothing to push to.
const PLEX_SERVICE_HOST: &str = "plex.tv";

/// The connections last read, and when.
type CachedConnections = (Instant, Vec<MediaServerConnection>);

#[derive(Clone)]
pub(crate) struct PlexPush {
    pub(super) connections: Arc<dyn MediaServerConnectionRepository>,
    pub(super) client: Arc<dyn PosterOverlayPlexClient>,
    cache: Arc<Mutex<Option<CachedConnections>>>,
    maintenance: Arc<Mutex<MaintenanceCache>>,
    /// When deferred work should run: the end of the earliest maintenance
    /// window that held work back.
    resume_at: Arc<Mutex<Option<Instant>>>,
}

impl PlexPush {
    pub(crate) fn new(
        connections: Arc<dyn MediaServerConnectionRepository>,
        client: Arc<dyn PosterOverlayPlexClient>,
    ) -> Self {
        Self {
            connections,
            client,
            cache: Arc::new(Mutex::new(None)),
            maintenance: Arc::new(Mutex::new(HashMap::new())),
            resume_at: Arc::new(Mutex::new(None)),
        }
    }

    /// Whether `connection` is inside its maintenance hours now. If it is,
    /// the end of the window is remembered so the worker can run a pass
    /// then. A server whose hours cannot be read is treated as available.
    pub(super) async fn in_maintenance(&self, connection: &MediaServerConnection) -> bool {
        let cached = self
            .maintenance
            .lock()
            .ok()
            .and_then(|cache| cache.get(&connection.id).copied())
            .filter(|(at, _)| at.elapsed() < MAINTENANCE_CACHE_TTL)
            .map(|(_, window)| window);
        let window = match cached {
            Some(window) => window,
            None => {
                let window = match self.client.maintenance_window(connection).await {
                    Ok(window) => window,
                    Err(error) => {
                        tracing::debug!(
                            connection_id = %connection.id,
                            %error,
                            "could not read Plex maintenance hours"
                        );
                        None
                    }
                };
                if let Ok(mut cache) = self.maintenance.lock() {
                    cache.insert(connection.id.clone(), (Instant::now(), window));
                }
                window
            }
        };
        let Some(remaining) =
            window.and_then(|window| maintenance_remaining(window, Local::now().time()))
        else {
            return false;
        };
        let resume = Instant::now() + remaining + MAINTENANCE_RESUME_MARGIN;
        if let Ok(mut resume_at) = self.resume_at.lock() {
            *resume_at = Some(resume_at.map_or(resume, |current| current.min(resume)));
        }
        true
    }
}

/// Time left in `window` at local time `now`, or `None` outside it. Plex
/// keeps its maintenance hours in the server's local time; this uses
/// Scryer's, so both should run in the same time zone.
pub fn maintenance_remaining(window: PlexMaintenanceWindow, now: NaiveTime) -> Option<Duration> {
    let start = window.start_hour % 24;
    let end = window.end_hour % 24;
    if start == end {
        return None;
    }
    let hour = now.hour();
    let inside = if start < end {
        (start..end).contains(&hour)
    } else {
        hour >= start || hour < end
    };
    if !inside {
        return None;
    }
    let now_seconds = i64::from(now.num_seconds_from_midnight());
    let end_seconds = i64::from(end) * 3600;
    let left = (end_seconds - now_seconds).rem_euclid(24 * 3600);
    Some(Duration::from_secs(left.unsigned_abs()))
}

impl PlexPush {
    /// Take the time deferred work should run, if any.
    pub(crate) fn take_resume_at(&self) -> Option<Instant> {
        self.resume_at
            .lock()
            .ok()
            .and_then(|mut resume| resume.take())
    }

    /// The time deferred work should run, without taking it.
    pub(crate) fn resume_at(&self) -> Option<Instant> {
        self.resume_at.lock().ok().and_then(|resume| *resume)
    }

    /// Enabled Plex connections with a token and a server to reach.
    pub(super) async fn connections(&self) -> AppResult<Vec<MediaServerConnection>> {
        if let Ok(cache) = self.cache.lock()
            && let Some((at, connections)) = cache.as_ref()
            && at.elapsed() < CONNECTION_CACHE_TTL
        {
            return Ok(connections.clone());
        }
        let connections = self
            .connections
            .list(Some(MediaServerProvider::Plex))
            .await?
            .into_iter()
            .filter(is_pushable)
            .collect::<Vec<_>>();
        if let Ok(mut cache) = self.cache.lock() {
            *cache = Some((Instant::now(), connections.clone()));
        }
        Ok(connections)
    }
}

/// Whether posters can be pushed to a Plex connection: it is on, has a
/// token, and names a server, by the machine id of the one selected or by
/// an address of its own.
pub(super) fn is_pushable(connection: &MediaServerConnection) -> bool {
    let server_selected = connection
        .machine_id
        .as_deref()
        .is_some_and(|id| !id.trim().is_empty());
    connection.enabled
        && connection.provider == MediaServerProvider::Plex
        && connection
            .api_key
            .as_deref()
            .is_some_and(|key| !key.trim().is_empty())
        && (server_selected
            || url::Url::parse(&connection.base_url)
                .ok()
                .and_then(|url| url.host_str().map(str::to_ascii_lowercase))
                .is_some_and(|host| host != PLEX_SERVICE_HOST && !host.ends_with(".plex.tv")))
}

#[cfg(all(test, unit_test_group = "6"))]
mod pushable_tests {
    use super::*;

    fn plex(base_url: &str, machine_id: Option<&str>) -> MediaServerConnection {
        let now = chrono::Utc::now();
        MediaServerConnection {
            id: "plex".into(),
            provider: MediaServerProvider::Plex,
            display_name: "Fixture Plex".into(),
            base_url: base_url.into(),
            external_url: None,
            enabled: true,
            login_enabled: false,
            linking_enabled: false,
            auto_add_enabled: false,
            default_app_permissions: Default::default(),
            default_library_grants: Vec::new(),
            machine_id: machine_id.map(str::to_string),
            api_key: Some("fixture-token".into()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    #[test]
    fn a_plex_connection_with_a_selected_server_takes_posters_at_the_account_address() {
        // Signing in to Plex leaves the account address and selects a server.
        assert!(is_pushable(&plex("https://plex.tv", Some("machine"))));
        assert!(is_pushable(&plex("http://plex.fixture:32400", None)));

        assert!(!is_pushable(&plex("https://plex.tv", None)));
        assert!(!is_pushable(&plex("https://plex.tv", Some(" "))));
        assert!(!is_pushable(&MediaServerConnection {
            enabled: false,
            ..plex("https://plex.tv", Some("machine"))
        }));
        assert!(!is_pushable(&MediaServerConnection {
            api_key: None,
            ..plex("https://plex.tv", Some("machine"))
        }));
    }
}
