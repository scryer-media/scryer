//! Live playback observation across configured media servers.
//!
//! One [`MediaServerPlaybackProbe`] implementation that fans out over every
//! **enabled** media-server connection and asks each one what it is streaming
//! right now. These are the cheap server-local session endpoints:
//! Plex `/status/sessions`, Jellyfin and Emby `/Sessions`.
//!
//! Each playing session is reported as what it plays, normalized by the same
//! functions the watch-signal adapters use ([`normalize_jellyfin_item`],
//! [`normalize_plex_item`]): the provider's item id, the series' item id and
//! episode numbers of an episode, external ids, and file paths. Attributing
//! that to a Scryer title is the lifecycle safety check's job, not this one's.
//!
//! Two rules shape everything here:
//!
//! * **No connection may take down the probe.** A server that is offline,
//!   mis-credentialed, slow, or returning garbage becomes
//!   [`PlaybackProbeStatus::Unreachable`] for that connection alone; the others
//!   still report what they truthfully observed. The probe returns `Err` only
//!   when the connection list itself cannot be read.
//! * **Reasons are terse and credential-free.** An `Unreachable` reason is a
//!   short classification ("request timed out", "status 401"), never a raw
//!   error string that could carry a URL with an embedded token.
//!
//! Nothing here writes anything: no store, no cache, no migration.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppResult, ConnectionPlaybackActivity, MediaServerConnectionRepository,
    MediaServerPlaybackProbe, PlaybackActivitySnapshot, PlaybackProbeStatus, PlayingMedia,
};
use scryer_domain::{MediaServerConnection, MediaServerProvider};
use scryer_codec::json::lenient::{Array, Id, Keyed, Object, StringOrNumber};
use scryer_codec::lenient_object;
use scryer_outbound_http::{generic_reqwest_client, read_json};
use serde::de::DeserializeOwned;
use url::Url;

use crate::jellyfin::JellyfinAuth;
use crate::media_server_signals::{
    JellyfinItem, PlexAccountAnswer, PlexAnswer, PlexItem, normalize_jellyfin_item,
    normalize_plex_item, plex_file_paths,
};

lenient_object! {
    /// One Jellyfin or Emby session.
    struct Session (exact) {
        now_playing_item: Option<Object<JellyfinItem>> = "NowPlayingItem",
        user_id: StringOrNumber = "UserId",
    }
}

/// Per-connection budget for a session read.
///
/// Deliberately far below [`scryer_outbound_http::STANDARD_HTTP_TIMEOUT`]: this
/// is a LAN call to a server that answers from memory, and it sits in front of
/// a lifecycle action. A slow server should be reported as unknown quickly,
/// not block the sweep for a minute.
const PLAYBACK_PROBE_TIMEOUT: Duration = Duration::from_secs(5);

/// The most bytes a session answer may decode to. A session list is usually a
/// few kilobytes per client, but a server can attach each client's whole play
/// queue to its session, so a busy shared server answers in megabytes. The
/// limit only stops an answer that never ends, which reads as an unreadable
/// response.
const PLAYBACK_RESPONSE_MAX_BYTES: usize = 32 * 1024 * 1024;

/// Plex's own service host. A Plex connection whose base URL is still this has
/// no selected server, so there is no session endpoint to ask.
const PLEX_SERVICE_HOST: &str = "plex.tv";

/// The plex.tv account endpoint that names a token's owner.
const PLEX_ACCOUNT_URL: &str = "https://plex.tv/users/account.json";

/// The account id Plex sessions give the server's owner: the server's own
/// local account, never the owner's plex.tv id.
const PLEX_LOCAL_OWNER_ACCOUNT: &str = "1";

pub struct HttpMediaServerPlaybackProbe {
    connections: Arc<dyn MediaServerConnectionRepository>,
    client: reqwest::Client,
    plex_account_url: Url,
    /// Each Plex connection's owner plex.tv id, by connection id and token,
    /// read once the first time an owner session is seen. Kept in memory
    /// only: a changed token reads it again.
    plex_owners: tokio::sync::Mutex<HashMap<(String, String), String>>,
}

impl HttpMediaServerPlaybackProbe {
    pub fn new(connections: Arc<dyn MediaServerConnectionRepository>) -> Self {
        Self::with_plex_account_url(
            connections,
            Url::parse(PLEX_ACCOUNT_URL).expect("valid Plex account URL"),
        )
    }

    fn with_plex_account_url(
        connections: Arc<dyn MediaServerConnectionRepository>,
        plex_account_url: Url,
    ) -> Self {
        Self {
            connections,
            client: generic_reqwest_client(),
            plex_account_url,
            plex_owners: tokio::sync::Mutex::new(HashMap::new()),
        }
    }

    /// Reads a Plex owner's sessions back under their plex.tv id, the id
    /// their linked account uses. The owner is looked up at most once per
    /// connection and token; when it cannot be, those sessions name no
    /// account.
    async fn attribute_plex_owner(
        &self,
        connection: &MediaServerConnection,
        status: &mut PlaybackProbeStatus,
    ) {
        let PlaybackProbeStatus::Playing(sessions) = status else {
            return;
        };
        let owner_sessions = sessions
            .iter_mut()
            .filter_map(|media| match media {
                PlayingMedia::Video { account_id, .. }
                    if account_id.as_deref() == Some(PLEX_LOCAL_OWNER_ACCOUNT) =>
                {
                    Some(account_id)
                }
                _ => None,
            })
            .collect::<Vec<_>>();
        if owner_sessions.is_empty() {
            return;
        }
        let token = connection.api_key.as_deref().map_or_default(str::trim);
        let key = (connection.id.clone(), token.to_string());
        let owner = {
            let mut owners = self.plex_owners.lock().await;
            match owners.get(&key) {
                Some(owner) => Some(owner.clone()),
                None => {
                    let read = plex_owner_id(&self.client, &self.plex_account_url, token).await;
                    if let Some(owner) = &read {
                        owners.retain(|(connection_id, _), _| connection_id != &connection.id);
                        owners.insert(key, owner.clone());
                    }
                    read
                }
            }
        };
        for account_id in owner_sessions {
            *account_id = owner.clone();
        }
    }
}

/// The plex.tv id of `token`'s owner, or `None` when plex.tv does not say:
/// `id`, else `uuid`, as the account link records it.
async fn plex_owner_id(client: &reqwest::Client, url: &Url, token: &str) -> Option<String> {
    let request = client.get(url.clone()).header("X-Plex-Token", token);
    let body: Object<PlexAccountAnswer> = fetch_json(request).await.ok()?;
    let user = body.into_inner().user.into_inner()?;
    [user.id, user.uuid].into_iter().find_map(id_text)
}

#[async_trait]
impl MediaServerPlaybackProbe for HttpMediaServerPlaybackProbe {
    async fn active_playback(&self) -> AppResult<PlaybackActivitySnapshot> {
        // An error here is the one thing that fails the whole probe: without
        // the connection list there is nothing to fan out over, and reporting
        // "no connections" would read as Clear.
        let connections = self.connections.list(None).await?;
        let enabled = connections
            .into_iter()
            .filter(|connection| connection.enabled)
            .collect::<Vec<_>>();

        let mut activity = Vec::with_capacity(enabled.len());
        for connection in &enabled {
            let mut status = probe_connection(&self.client, connection).await;
            if connection.provider == MediaServerProvider::Plex {
                self.attribute_plex_owner(connection, &mut status).await;
            }
            activity.push(ConnectionPlaybackActivity {
                connection_id: connection.id.clone(),
                provider: connection.provider.clone(),
                path_mappings: connection.path_mappings.clone(),
                status,
            });
        }

        Ok(PlaybackActivitySnapshot {
            connections: activity,
            observed_at: Utc::now(),
        })
    }
}

/// Asks one connection what it is streaming. Never returns an error: every
/// failure mode is an `Unreachable` status for this connection.
pub(crate) async fn probe_connection(
    client: &reqwest::Client,
    connection: &MediaServerConnection,
) -> PlaybackProbeStatus {
    let Some(api_key) = connection
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
    else {
        return PlaybackProbeStatus::Unreachable("no credential stored".into());
    };

    match connection.provider {
        MediaServerProvider::Plex => probe_plex(client, &connection.base_url, api_key).await,
        MediaServerProvider::Jellyfin => {
            probe_jellyfin(client, &connection.base_url, api_key).await
        }
        MediaServerProvider::Emby => {
            probe_emby(client, &connection.id, &connection.base_url, api_key).await
        }
    }
}

/// Plex: `GET /status/sessions` with the stored token. Each `Metadata` entry
/// is one playing session.
async fn probe_plex(client: &reqwest::Client, base_url: &str, token: &str) -> PlaybackProbeStatus {
    let url = match session_url(base_url, "status/sessions") {
        Ok(url) => url,
        Err(reason) => return PlaybackProbeStatus::Unreachable(reason),
    };
    if url
        .host_str()
        .is_some_and(|host| host.eq_ignore_ascii_case(PLEX_SERVICE_HOST))
    {
        // plex.tv is the account service, not a media server: this connection
        // has no server selected, so its sessions cannot be observed.
        return PlaybackProbeStatus::Unreachable("no Plex server selected".into());
    }

    let request = client.get(url).header("X-Plex-Token", token);
    match fetch_json::<Object<PlexAnswer>>(request).await {
        Ok(body) => plex_sessions_status(body.into_inner()),
        Err(status) => status,
    }
}

/// A `/status/sessions` body. Plex answers
/// `{"MediaContainer": {"size": N, "Metadata": [...]}}`, with `Metadata`
/// absent entirely when idle.
///
/// A container whose `size` counts more sessions than its `Metadata` lists
/// reports the rest as unreadable sessions, so they hold as unattributed
/// rather than vanish.
fn plex_sessions_status(body: PlexAnswer) -> PlaybackProbeStatus {
    let Some(container) = body.container.into_inner() else {
        return PlaybackProbeStatus::Unreachable("unreadable response".into());
    };
    let listed = container.metadata.into_items();
    let size = playback_count(container.size.get());
    if listed.is_none() && size.is_none() {
        return PlaybackProbeStatus::Unreachable("unreadable response".into());
    }
    let mut sessions = listed
        .into_iter()
        .flatten()
        .map(|entry| plex_playing_media(&entry.0))
        .collect::<Vec<_>>();
    let counted = size.map_or_default(|size| size as usize);
    while sessions.len() < counted {
        sessions.push(PlayingMedia::Other {
            provider_item_id: None,
            name: None,
            file_paths: Vec::new(),
        });
    }
    if sessions.is_empty() {
        PlaybackProbeStatus::Idle
    } else {
        PlaybackProbeStatus::Playing(sessions)
    }
}

/// One Plex session's item: a movie or episode by `ratingKey`,
/// `grandparentRatingKey`, `Guid` and `Media.Part.file`, played by the
/// session's `User.id`; a music track as audio; anything else by its rating
/// key and files.
///
/// `User.id` is the server's account id, as history gives it: the plex.tv id
/// of a shared or home user, and the local account `1` for the server's
/// owner. [`HttpMediaServerPlaybackProbe`] reads the owner's back as their
/// plex.tv id.
fn plex_playing_media(entry: &PlexItem) -> PlayingMedia {
    if let Some(item) = normalize_plex_item(entry) {
        let account_id = id_text(entry.user.0.id.clone());
        return PlayingMedia::video_by(blank_play_state(item), account_id);
    }
    if entry.kind.as_deref() == Some("track") {
        return PlayingMedia::Audio;
    }
    PlayingMedia::Other {
        provider_item_id: entry.rating_key_text(),
        name: scalar_text(&entry.title),
        file_paths: plex_file_paths(entry),
    }
}

/// Jellyfin: `GET /Sessions` with the stored API key on Jellyfin's own
/// credential header.
async fn probe_jellyfin(
    client: &reqwest::Client,
    base_url: &str,
    api_key: &str,
) -> PlaybackProbeStatus {
    let url = match session_url(base_url, "Sessions") {
        Ok(url) => url,
        Err(reason) => return PlaybackProbeStatus::Unreachable(reason),
    };
    let request = client.get(url).jellyfin_auth(api_key, None);
    match fetch_json::<Array<Object<Session>>>(request).await {
        Ok(body) => sessions_status(body),
        Err(status) => status,
    }
}

/// Emby: `GET /Sessions` with the stored API key on Emby's own credential
/// headers. Emby and Jellyfin share no request path.
async fn probe_emby(
    client: &reqwest::Client,
    connection_id: &str,
    base_url: &str,
    api_key: &str,
) -> PlaybackProbeStatus {
    let url = match session_url(base_url, "Sessions") {
        Ok(url) => url,
        Err(reason) => return PlaybackProbeStatus::Unreachable(reason),
    };
    let request = client.get(url).header("X-Emby-Token", api_key).header(
        "X-Emby-Authorization",
        crate::emby::client_authorization(connection_id, None),
    );
    match fetch_json::<Array<Object<Session>>>(request).await {
        Ok(body) => sessions_status(body),
        Err(status) => status,
    }
}

/// A `/Sessions` body, as Jellyfin and Emby both shape it. A session counts
/// as playing only when it carries a `NowPlayingItem`; idle clients stay
/// connected and are listed regardless.
fn sessions_status(body: Array<Object<Session>>) -> PlaybackProbeStatus {
    let Some(sessions) = body.into_items() else {
        return PlaybackProbeStatus::Unreachable("unreadable response".into());
    };
    let playing = sessions
        .into_iter()
        .filter_map(|session| {
            let session = session.into_inner();
            // `null` reads as no item; any other value is one.
            let item = session.now_playing_item?.into_inner();
            // The session, not its item, names the user playing it.
            let account_id = scalar_text(&session.user_id);
            Some(jellyfin_playing_media(&item, account_id))
        })
        .collect::<Vec<_>>();
    if playing.is_empty() {
        PlaybackProbeStatus::Idle
    } else {
        PlaybackProbeStatus::Playing(playing)
    }
}

/// One `NowPlayingItem`: a movie or episode by `Id`, `SeriesId`,
/// `ProviderIds`, the episode numbers and `Path`; an audio item as audio;
/// anything else by its id and path.
/// These fallbacks read only the exact keys, where the normalizer also takes
/// a key that differs in case.
fn jellyfin_playing_media(item: &JellyfinItem, account_id: Option<String>) -> PlayingMedia {
    if let Some(normalized) = normalize_jellyfin_item(item) {
        return PlayingMedia::video_by(blank_play_state(normalized), account_id);
    }
    let audio = [&item.media_type, &item.kind].into_iter().any(|field| {
        field
            .exact()
            .and_then(StringOrNumber::as_str)
            .is_some_and(|value| value.eq_ignore_ascii_case("audio"))
    });
    if audio {
        return PlayingMedia::Audio;
    }
    let exact_text = |field: &Keyed<StringOrNumber>| {
        field.exact().and_then(scalar_text)
    };
    PlayingMedia::Other {
        provider_item_id: exact_text(&item.id),
        name: exact_text(&item.name),
        file_paths: exact_text(&item.path).into_iter().collect(),
    }
}

/// A session's item carries no play state: the normalizers read user data a
/// session item does not have, and nothing downstream may read it as a play.
fn blank_play_state(
    mut item: scryer_application::ProviderPlayedItem,
) -> scryer_application::ProviderPlayedItem {
    item.played = false;
    item.play_count = 0;
    item.last_played_at = None;
    item.is_favorite = false;
    item
}

/// A trimmed, non-empty string or number.
fn scalar_text(value: &StringOrNumber) -> Option<String> {
    let text = value.as_text()?.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// [`scalar_text`] for an id field.
fn id_text(value: Id) -> Option<String> {
    let text = value.into_inner()?;
    let text = text.trim();
    (!text.is_empty()).then(|| text.to_string())
}

/// Sends a session request that already carries its credential and decodes
/// its body into `T`, mapping every failure to an `Unreachable` status
/// carrying a terse, credential-free reason.
async fn fetch_json<T: DeserializeOwned + Send + 'static>(
    request: reqwest::RequestBuilder,
) -> Result<T, PlaybackProbeStatus> {
    fetch_json_bounded(request, PLAYBACK_RESPONSE_MAX_BYTES).await
}

/// [`fetch_json`] with the body limit given, so tests can reach it with a
/// small one.
async fn fetch_json_bounded<T: DeserializeOwned + Send + 'static>(
    request: reqwest::RequestBuilder,
    limit: usize,
) -> Result<T, PlaybackProbeStatus> {
    let response = request
        .header("Accept", "application/json")
        .timeout(PLAYBACK_PROBE_TIMEOUT)
        .send()
        .await
        .map_err(|error| PlaybackProbeStatus::Unreachable(transport_reason(&error)))?;
    let status = response.status();
    if !status.is_success() {
        return Err(PlaybackProbeStatus::Unreachable(format!(
            "status {}",
            status.as_u16()
        )));
    }
    let unreadable = || PlaybackProbeStatus::Unreachable("unreadable response".into());
    read_json::<T>(response, limit)
        .await
        .map_err(|_| unreadable())
}

/// The session endpoint for a stored base URL. Mirrors the media-server URL
/// handling in [`crate::external_identity`]: a base URL without a trailing
/// slash would otherwise drop its last path segment on `join`.
fn session_url(base_url: &str, path: &str) -> Result<Url, String> {
    let mut base = Url::parse(base_url.trim()).map_err(|_| "invalid base URL".to_string())?;
    if !base.path().ends_with('/') {
        base.set_path(&format!("{}/", base.path()));
    }
    base.join(path).map_err(|_| "invalid base URL".to_string())
}

/// A session count as reported by a server that may answer with a number or a
/// numeric string (Plex's XML-derived JSON does the latter on some versions).
fn playback_count(count: Option<u64>) -> Option<u32> {
    count.map(|count| u32::try_from(count).unwrap_or(u32::MAX))
}

/// A short classification of a transport failure. Never the raw error: it can
/// carry the request URL.
fn transport_reason(error: &reqwest::Error) -> String {
    if error.is_timeout() {
        "request timed out".into()
    } else if error.is_connect() {
        "connection failed".into()
    } else if error.is_decode() {
        "unreadable response".into()
    } else {
        "request failed".into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use scryer_application::{AppError, MediaServerPlaybackProbe};
    use scryer_domain::{AppPermissionMask, MediaServerConnection};
    use serde_json::json;
    use std::assert_matches;
    use wiremock::matchers::{header, method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn decode<T: DeserializeOwned>(body: &serde_json::Value) -> T {
        let bytes = serde_json::to_vec(body).expect("encode a fixture");
        scryer_codec::json::from_slice(&bytes).expect("a session answer always decodes")
    }

    /// [`super::sessions_status`] over a fixture, decoded as a probe reads it.
    fn sessions_status(body: &serde_json::Value) -> PlaybackProbeStatus {
        super::sessions_status(decode(body))
    }

    /// [`super::plex_sessions_status`] over a fixture, decoded as a probe
    /// reads it.
    fn plex_sessions_status(body: &serde_json::Value) -> PlaybackProbeStatus {
        super::plex_sessions_status(decode::<Object<PlexAnswer>>(body).into_inner())
    }

    #[test]
    fn sessions_keep_todays_loose_shapes() {
        let status = sessions_status(&json!([
            {"NowPlayingItem": null},
            {"NowPlayingItem": 5},
            {"nowPlayingItem": {"Id": "camel-cased session key"}},
            {"NowPlayingItem": {"id": "lower", "type": "audio", "name": "n", "path": "/p"}},
            {"NowPlayingItem": {"Id": 42, "Type": "Video", "Name": 7}},
            "not a session"
        ]));
        let unnamed = PlayingMedia::Other {
            provider_item_id: None,
            name: None,
            file_paths: Vec::new(),
        };
        assert_eq!(
            status,
            PlaybackProbeStatus::Playing(vec![
                unnamed.clone(),
                // The fallback reads exact keys only.
                unnamed,
                PlayingMedia::Other {
                    provider_item_id: Some("42".to_string()),
                    name: Some("7".to_string()),
                    file_paths: Vec::new(),
                },
            ])
        );
        assert_eq!(
            sessions_status(&json!({"Items": []})),
            PlaybackProbeStatus::Unreachable("unreadable response".to_string())
        );
        assert_eq!(
            plex_sessions_status(&json!({"MediaContainer": {"Metadata": {}, "size": "x"}})),
            PlaybackProbeStatus::Unreachable("unreadable response".to_string())
        );
        assert_eq!(
            plex_sessions_status(&json!({"MediaContainer": null})),
            PlaybackProbeStatus::Unreachable("unreadable response".to_string())
        );
    }

    fn connection(
        id: &str,
        provider: MediaServerProvider,
        base_url: &str,
        api_key: Option<&str>,
    ) -> MediaServerConnection {
        let now = Utc::now();
        MediaServerConnection {
            id: id.to_string(),
            provider,
            display_name: id.to_string(),
            base_url: base_url.to_string(),
            external_url: None,
            enabled: true,
            login_enabled: false,
            linking_enabled: false,
            auto_add_enabled: false,
            default_app_permissions: AppPermissionMask::NONE,
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: api_key.map(str::to_string),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: now,
            updated_at: now,
        }
    }

    /// Connection repository stub: the probe only ever calls `list`.
    struct StubConnections {
        connections: Vec<MediaServerConnection>,
        fail: bool,
    }

    impl StubConnections {
        fn new(connections: Vec<MediaServerConnection>) -> Self {
            Self {
                connections,
                fail: false,
            }
        }

        fn failing() -> Self {
            Self {
                connections: Vec::new(),
                fail: true,
            }
        }
    }

    #[async_trait]
    impl MediaServerConnectionRepository for StubConnections {
        async fn list(
            &self,
            _: Option<MediaServerProvider>,
        ) -> AppResult<Vec<MediaServerConnection>> {
            if self.fail {
                return Err(AppError::Repository("datastore offline".into()));
            }
            Ok(self.connections.clone())
        }

        async fn get_by_id(&self, _: &str) -> AppResult<Option<MediaServerConnection>> {
            Ok(None)
        }

        async fn create(&self, _: MediaServerConnection) -> AppResult<MediaServerConnection> {
            unreachable!("the playback probe never writes")
        }

        async fn update(&self, _: MediaServerConnection) -> AppResult<MediaServerConnection> {
            unreachable!("the playback probe never writes")
        }

        async fn list_playback_items_for_entities(
            &self,
            _: &[(scryer_domain::MediaServerPlaybackEntityKind, String)],
        ) -> AppResult<Vec<scryer_domain::MediaServerPlaybackItem>> {
            Ok(Vec::new())
        }

        async fn replace_playback_items_for_connection(
            &self,
            _: &str,
            _: Vec<scryer_domain::MediaServerPlaybackItem>,
        ) -> AppResult<()> {
            unreachable!("the playback probe never writes")
        }

        async fn delete(&self, _: &str) -> AppResult<()> {
            unreachable!("the playback probe never writes")
        }

        async fn has_external_accounts(&self, _: &str) -> AppResult<bool> {
            Ok(false)
        }

        async fn has_notification_channels(&self, _: &str) -> AppResult<bool> {
            Ok(false)
        }
    }

    async fn mount_plex_sessions(server: &MockServer, response: ResponseTemplate) {
        Mock::given(method("GET"))
            .and(path("/status/sessions"))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(response)
            .mount(server)
            .await;
    }

    async fn mount_emby_sessions(server: &MockServer, response: ResponseTemplate) {
        Mock::given(method("GET"))
            .and(path("/Sessions"))
            .and(header("x-emby-token", "api-key"))
            .respond_with(response)
            .mount(server)
            .await;
    }

    /// Match one exact `Authorization` value; wiremock's `header` matcher
    /// splits a comma-separated value into a list, so `MediaBrowser` never
    /// compares equal through it.
    fn media_browser_header(expected: String) -> impl Fn(&wiremock::Request) -> bool {
        move |request: &wiremock::Request| {
            request
                .headers
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value == expected)
        }
    }

    #[tokio::test]
    async fn jellyfin_sessions_are_read_with_the_media_browser_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Sessions"))
            .and(media_browser_header(crate::jellyfin::authorization(
                Some("api-key"),
                None,
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"Id": "watching", "NowPlayingItem": {"Id": "item-1"}}
            ])))
            .expect(1)
            .mount(&server)
            .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(status.playing_sessions(), 1, "{status:?}");
    }

    #[tokio::test]
    async fn emby_sessions_are_read_on_the_emby_credential_path_only() {
        let server = MockServer::start().await;
        let no_media_browser_header =
            |request: &wiremock::Request| request.headers.get("authorization").is_none();
        let emby_client_header = |request: &wiremock::Request| {
            request
                .headers
                .get("x-emby-authorization")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value == crate::emby::client_authorization("emby", None))
        };
        Mock::given(method("GET"))
            .and(path("/Sessions"))
            .and(header("x-emby-token", "api-key"))
            .and(emby_client_header)
            .and(no_media_browser_header)
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"Id": "watching", "NowPlayingItem": {"Id": "item-1"}}
            ])))
            .expect(1)
            .mount(&server)
            .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "emby",
                MediaServerProvider::Emby,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(status.playing_sessions(), 1, "{status:?}");
    }

    // ── Plex ────────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn plex_reports_active_sessions_from_the_container_size() {
        let server = MockServer::start().await;
        mount_plex_sessions(
            &server,
            ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {
                    "size": 2,
                    "Metadata": [{"title": "A"}, {"title": "B"}]
                }
            })),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(status.playing_sessions(), 2, "{status:?}");
    }

    #[tokio::test]
    async fn plex_reports_idle_when_the_container_is_empty() {
        let server = MockServer::start().await;
        mount_plex_sessions(
            &server,
            ResponseTemplate::new(200).set_body_json(json!({"MediaContainer": {"size": 0}})),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(status, PlaybackProbeStatus::Idle);
    }

    #[tokio::test]
    async fn plex_accepts_a_string_size() {
        let server = MockServer::start().await;
        mount_plex_sessions(
            &server,
            ResponseTemplate::new(200).set_body_json(json!({"MediaContainer": {"size": "1"}})),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(status.playing_sessions(), 1, "{status:?}");
    }

    #[tokio::test]
    async fn plex_auth_failure_is_unreachable_not_idle() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/status/sessions"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("status 401".to_string())
        );
    }

    #[tokio::test]
    async fn plex_malformed_body_is_unreachable() {
        let server = MockServer::start().await;
        mount_plex_sessions(
            &server,
            ResponseTemplate::new(200).set_body_string("<MediaContainer size=\"1\"/>"),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("unreadable response".to_string())
        );
    }

    #[tokio::test]
    async fn plex_json_without_a_container_is_unreachable() {
        let server = MockServer::start().await;
        mount_plex_sessions(&server, ResponseTemplate::new(200).set_body_json(json!({}))).await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("unreadable response".to_string())
        );
    }

    #[tokio::test]
    async fn a_plex_connection_without_a_selected_server_is_unreachable() {
        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "plex",
                MediaServerProvider::Plex,
                "https://plex.tv",
                Some("plex-token"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("no Plex server selected".to_string())
        );
    }

    // ── Jellyfin / Emby ─────────────────────────────────────────────────────

    #[tokio::test]
    async fn jellyfin_counts_only_sessions_with_a_now_playing_item() {
        let server = MockServer::start().await;
        mount_emby_sessions(
            &server,
            ResponseTemplate::new(200).set_body_json(json!([
                {"Id": "idle-client"},
                {"Id": "watching", "NowPlayingItem": {"Id": "item-1"}},
                {"Id": "null-item", "NowPlayingItem": null},
                {"Id": "also-watching", "NowPlayingItem": {"Id": "item-2"}}
            ])),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(status.playing_sessions(), 2, "{status:?}");
    }

    #[tokio::test]
    async fn jellyfin_connected_but_idle_clients_are_idle() {
        let server = MockServer::start().await;
        mount_emby_sessions(
            &server,
            ResponseTemplate::new(200).set_body_json(json!([{"Id": "idle-1"}, {"Id": "idle-2"}])),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(status, PlaybackProbeStatus::Idle);
    }

    #[tokio::test]
    async fn emby_uses_the_same_session_endpoint() {
        let server = MockServer::start().await;
        mount_emby_sessions(
            &server,
            ResponseTemplate::new(200)
                .set_body_json(json!([{"Id": "watching", "NowPlayingItem": {"Id": "x"}}])),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "emby",
                MediaServerProvider::Emby,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(status.playing_sessions(), 1, "{status:?}");
    }

    #[tokio::test]
    async fn emby_family_auth_failure_is_unreachable() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Sessions"))
            .respond_with(ResponseTemplate::new(403))
            .mount(&server)
            .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "emby",
                MediaServerProvider::Emby,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("status 403".to_string())
        );
    }

    #[tokio::test]
    async fn emby_family_malformed_body_is_unreachable() {
        let server = MockServer::start().await;
        mount_emby_sessions(
            &server,
            ResponseTemplate::new(200).set_body_json(json!({"Items": []})),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("unreadable response".to_string())
        );
    }

    #[tokio::test]
    async fn a_slow_server_times_out_as_unreachable() {
        let server = MockServer::start().await;
        mount_emby_sessions(
            &server,
            ResponseTemplate::new(200)
                .set_body_json(json!([]))
                .set_delay(PLAYBACK_PROBE_TIMEOUT + Duration::from_secs(2)),
        )
        .await;

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &server.uri(),
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("request timed out".to_string())
        );
    }

    #[tokio::test]
    async fn a_dead_server_is_unreachable() {
        // Bound and immediately dropped: the port has no listener.
        let dead_uri = {
            let server = MockServer::start().await;
            server.uri()
        };

        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &dead_uri,
                Some("api-key"),
            ),
        )
        .await;

        assert_matches!(
            status,
            PlaybackProbeStatus::Unreachable(_),
            "expected unreachable, got {status:?}"
        );
    }

    #[tokio::test]
    async fn a_connection_without_a_credential_is_unreachable() {
        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                "http://127.0.0.1:1",
                None,
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("no credential stored".to_string())
        );
    }

    #[tokio::test]
    async fn an_invalid_base_url_is_unreachable() {
        let status = probe_connection(
            &generic_reqwest_client(),
            &connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                "not a url",
                Some("api-key"),
            ),
        )
        .await;

        assert_eq!(
            status,
            PlaybackProbeStatus::Unreachable("invalid base URL".to_string())
        );
    }

    // ── What each session plays ─────────────────────────────────────────────

    #[test]
    fn a_jellyfin_episode_session_reports_its_item_series_numbers_and_path() {
        // The shape Jellyfin 10.x gives a `NowPlayingItem` for an episode.
        let status = sessions_status(&json!([
            {"Id": "idle-client"},
            {"Id": "watching", "UserId": "jf-user-1", "NowPlayingItem": {
                "Id": "ep-1",
                "Type": "Episode",
                "MediaType": "Video",
                "Name": "Pilot",
                "SeriesId": "series-1",
                "ParentIndexNumber": 1,
                "IndexNumber": 2,
                "ProviderIds": {"Tvdb": "555"},
                "Path": "/tv/Show/S01E02.mkv"
            }}
        ]));
        let PlaybackProbeStatus::Playing(sessions) = status else {
            panic!("expected one playing session, got {status:?}");
        };
        let [PlayingMedia::Video { item, account_id }] = sessions.as_slice() else {
            panic!("expected a video session, got {sessions:?}");
        };
        assert_eq!(account_id.as_deref(), Some("jf-user-1"));
        assert_eq!(item.provider_item_id, "ep-1");
        assert_eq!(item.kind, scryer_domain::MediaServerSignalKind::Episode);
        assert_eq!(item.series_provider_item_id.as_deref(), Some("series-1"));
        assert_eq!(
            (item.season_number, item.episode_number),
            (Some(1), Some(2))
        );
        assert_eq!(item.file_paths, vec!["/tv/Show/S01E02.mkv".to_string()]);
        assert!(!item.played && item.play_count == 0 && item.last_played_at.is_none());
    }

    #[test]
    fn a_jellyfin_movie_session_reports_its_provider_ids() {
        let status = sessions_status(&json!([
            {"NowPlayingItem": {"Id": "m-1", "Type": "Movie", "ProviderIds": {"Tmdb": "13595"}}}
        ]));
        let PlaybackProbeStatus::Playing(sessions) = status else {
            panic!("expected playing");
        };
        let [PlayingMedia::Video { item, account_id }] = sessions.as_slice() else {
            panic!("expected a video session, got {sessions:?}");
        };
        // A session that names no user carries no account.
        assert_eq!(account_id, &None);
        assert_eq!(
            item.external_ids.get("tmdb").map(String::as_str),
            Some("13595")
        );
    }

    #[test]
    fn audio_and_unrecognised_jellyfin_sessions_are_told_apart() {
        let status = sessions_status(&json!([
            {"NowPlayingItem": {"Id": "song", "Type": "Audio", "MediaType": "Audio"}},
            {"NowPlayingItem": {"Id": "home", "Type": "Video", "Name": "Clip", "Path": "/v/clip.mp4"}},
            {"NowPlayingItem": {"Name": "no id at all"}}
        ]));
        let PlaybackProbeStatus::Playing(sessions) = status else {
            panic!("expected playing");
        };
        assert_eq!(sessions.len(), 3);
        assert_eq!(sessions[0], PlayingMedia::Audio);
        assert_eq!(
            sessions[1],
            PlayingMedia::Other {
                provider_item_id: Some("home".to_string()),
                name: Some("Clip".to_string()),
                file_paths: vec!["/v/clip.mp4".to_string()],
            }
        );
        assert_matches!(
            &sessions[2],
            PlayingMedia::Other {
                provider_item_id: None,
                ..
            }
        );
    }

    #[test]
    fn a_plex_episode_session_reports_its_rating_keys_and_file() {
        let status = plex_sessions_status(&json!({
            "MediaContainer": {"size": 2, "Metadata": [
                {
                    "type": "episode",
                    "ratingKey": "101",
                    "grandparentRatingKey": "100",
                    "parentIndex": 3,
                    "index": 4,
                    "title": "Episode Four",
                    "User": {"id": "5551234", "title": "shared-user"},
                    "Guid": [{"id": "tvdb://777"}],
                    "Media": [{"Part": [{"file": "/data/tv/Show/S03E04.mkv"}]}]
                },
                {"type": "track", "ratingKey": "9", "title": "Song"}
            ]}
        }));
        let PlaybackProbeStatus::Playing(sessions) = status else {
            panic!("expected playing");
        };
        let [
            PlayingMedia::Video { item, account_id },
            PlayingMedia::Audio,
        ] = sessions.as_slice()
        else {
            panic!("expected an episode and a track, got {sessions:?}");
        };
        assert_eq!(account_id.as_deref(), Some("5551234"));
        assert_eq!(item.provider_item_id, "101");
        assert_eq!(item.series_provider_item_id.as_deref(), Some("100"));
        assert_eq!(
            (item.season_number, item.episode_number),
            (Some(3), Some(4))
        );
        assert_eq!(
            item.file_paths,
            vec!["/data/tv/Show/S03E04.mkv".to_string()]
        );
    }

    #[test]
    fn a_plex_size_beyond_the_listed_sessions_reports_unreadable_sessions() {
        // A session Plex counts but does not describe still holds.
        let status = plex_sessions_status(&json!({"MediaContainer": {"size": "2", "Metadata": [
            {"type": "movie", "ratingKey": "5", "title": "A"}
        ]}}));
        let PlaybackProbeStatus::Playing(sessions) = status else {
            panic!("expected playing");
        };
        assert_eq!(sessions.len(), 2);
        assert_matches!(sessions[0], PlayingMedia::Video { .. });
        assert_matches!(
            sessions[1],
            PlayingMedia::Other {
                provider_item_id: None,
                ..
            }
        );
    }

    // ── Fan-out ─────────────────────────────────────────────────────────────

    #[tokio::test]
    async fn no_configured_connections_yields_an_empty_snapshot() {
        let probe = HttpMediaServerPlaybackProbe::new(Arc::new(StubConnections::new(Vec::new())));

        let snapshot = probe.active_playback().await.expect("probe");

        assert!(snapshot.connections.is_empty());
    }

    #[tokio::test]
    async fn disabled_connections_are_never_asked() {
        let mut disabled = connection(
            "plex",
            MediaServerProvider::Plex,
            "http://127.0.0.1:1",
            Some("plex-token"),
        );
        disabled.enabled = false;
        let probe =
            HttpMediaServerPlaybackProbe::new(Arc::new(StubConnections::new(vec![disabled])));

        let snapshot = probe.active_playback().await.expect("probe");

        assert!(
            snapshot.connections.is_empty(),
            "a disabled connection must not appear as unreachable: {:?}",
            snapshot.connections
        );
    }

    #[tokio::test]
    async fn multiple_connections_report_independently() {
        let active = MockServer::start().await;
        mount_emby_sessions(
            &active,
            ResponseTemplate::new(200)
                .set_body_json(json!([{"Id": "watching", "NowPlayingItem": {"Id": "x"}}])),
        )
        .await;
        let idle = MockServer::start().await;
        mount_plex_sessions(
            &idle,
            ResponseTemplate::new(200).set_body_json(json!({"MediaContainer": {"size": 0}})),
        )
        .await;
        let broken = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Sessions"))
            .respond_with(ResponseTemplate::new(500))
            .mount(&broken)
            .await;

        let probe = HttpMediaServerPlaybackProbe::new(Arc::new(StubConnections::new(vec![
            connection(
                "jellyfin",
                MediaServerProvider::Jellyfin,
                &active.uri(),
                Some("api-key"),
            ),
            connection(
                "plex",
                MediaServerProvider::Plex,
                &idle.uri(),
                Some("plex-token"),
            ),
            connection(
                "emby",
                MediaServerProvider::Emby,
                &broken.uri(),
                Some("api-key"),
            ),
        ])));

        let snapshot = probe.active_playback().await.expect("probe");

        assert_eq!(snapshot.connections.len(), 3);
        assert_eq!(snapshot.connections[0].status.playing_sessions(), 1);
        assert_eq!(snapshot.connections[1].status, PlaybackProbeStatus::Idle);
        assert_eq!(
            snapshot.connections[2].status,
            PlaybackProbeStatus::Unreachable("status 500".to_string())
        );
        // Identity is preserved so the fold can name the connection it held on.
        assert_eq!(snapshot.connections[2].connection_id, "emby");
        assert_eq!(snapshot.connections[2].provider, MediaServerProvider::Emby);
    }

    #[tokio::test]
    async fn a_plex_owner_session_is_read_under_the_owner_plex_tv_id_once() {
        let server = MockServer::start().await;
        let owner_entry = json!({"type": "movie", "ratingKey": "5", "title": "A",
            "User": {"id": "1", "title": "owner"}});
        let shared_entry = json!({"type": "movie", "ratingKey": "6", "title": "B",
            "User": {"id": "777", "title": "friend"}});
        Mock::given(method("GET"))
            .and(path("/status/sessions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"size": 2, "Metadata": [owner_entry, shared_entry]}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_json(json!({"user": {"id": 424242, "uuid": "abc"}})),
            )
            .expect(1)
            .mount(&server)
            .await;
        let probe = HttpMediaServerPlaybackProbe::with_plex_account_url(
            Arc::new(StubConnections::new(vec![connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            )])),
            Url::parse(&format!("{}/users/account.json", server.uri())).expect("url"),
        );

        for _ in 0..2 {
            let snapshot = probe.active_playback().await.expect("probe");
            let PlaybackProbeStatus::Playing(sessions) = &snapshot.connections[0].status else {
                panic!("expected playing");
            };
            let accounts = sessions
                .iter()
                .map(|media| match media {
                    PlayingMedia::Video { account_id, .. } => account_id.clone(),
                    other => panic!("expected video, got {other:?}"),
                })
                .collect::<Vec<_>>();
            assert_eq!(
                accounts,
                vec![Some("424242".to_string()), Some("777".to_string())]
            );
        }
    }

    #[tokio::test]
    async fn a_plex_owner_session_names_no_account_when_plex_tv_does_not_answer() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/status/sessions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"size": 1, "Metadata": [
                    {"type": "movie", "ratingKey": "5", "title": "A", "User": {"id": "1"}}
                ]}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .respond_with(ResponseTemplate::new(503))
            // A failed lookup is not kept: the next probe asks again.
            .expect(2)
            .mount(&server)
            .await;
        let probe = HttpMediaServerPlaybackProbe::with_plex_account_url(
            Arc::new(StubConnections::new(vec![connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            )])),
            Url::parse(&format!("{}/users/account.json", server.uri())).expect("url"),
        );

        for _ in 0..2 {
            let snapshot = probe.active_playback().await.expect("probe");
            // The session still holds; it just cannot be read as anyone's reach.
            assert_matches!(
                &snapshot.connections[0].status,
                PlaybackProbeStatus::Playing(sessions)
                    if matches!(sessions.as_slice(), [PlayingMedia::Video { account_id: None, .. }])
            );
        }
    }

    #[tokio::test]
    async fn a_plex_owner_with_only_a_uuid_is_read_under_it() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/status/sessions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"size": 1, "Metadata": [
                    {"type": "movie", "ratingKey": "5", "title": "A", "User": {"id": "1"}}
                ]}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({"user": {"uuid": "owner-uuid"}})),
            )
            .mount(&server)
            .await;
        let probe = HttpMediaServerPlaybackProbe::with_plex_account_url(
            Arc::new(StubConnections::new(vec![connection(
                "plex",
                MediaServerProvider::Plex,
                &server.uri(),
                Some("plex-token"),
            )])),
            Url::parse(&format!("{}/users/account.json", server.uri())).expect("url"),
        );

        let snapshot = probe.active_playback().await.expect("probe");
        assert_matches!(
            &snapshot.connections[0].status,
            PlaybackProbeStatus::Playing(sessions)
                if matches!(
                    sessions.as_slice(),
                    [PlayingMedia::Video { account_id: Some(id), .. }] if id == "owner-uuid"
                )
        );
    }

    #[tokio::test]
    async fn an_unreadable_connection_list_fails_the_whole_probe() {
        let probe = HttpMediaServerPlaybackProbe::new(Arc::new(StubConnections::failing()));

        // Reporting "no connections" here would read as Clear, so this is the
        // one failure the probe must surface as an error.
        assert!(probe.active_playback().await.is_err());
    }

    #[tokio::test]
    async fn a_session_answer_past_the_byte_limit_is_unreadable() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Sessions"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                { "NowPlayingItem": { "Name": "x".repeat(4096) } }
            ])))
            .mount(&server)
            .await;
        let url = session_url(&server.uri(), "Sessions").expect("session URL");
        let client = generic_reqwest_client();

        let body: Array<Object<Session>> =
            fetch_json_bounded(client.get(url.clone()), PLAYBACK_RESPONSE_MAX_BYTES)
                .await
                .expect("the answer fits the standard limit");
        assert_eq!(super::sessions_status(body).playing_sessions(), 1);
        assert_eq!(
            fetch_json_bounded::<Array<Object<Session>>>(client.get(url), 1024)
                .await
                .err(),
            Some(PlaybackProbeStatus::Unreachable(
                "unreadable response".to_string()
            ))
        );
    }
}
