use std::sync::LazyLock;

use axum::{
    Json, Router,
    body::Body,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderMap, HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
    routing::{delete, get, post},
};
use futures_util::stream;
use scryer_application::arr_compat::{ARR_COMPAT_TITLE_PROJECTION, ArrTitleView};
use scryer_application::{
    AppError, ExternalReleaseInput, ExternalReleaseProtocol, ExternalReleaseStatus,
    IndexerResponseAttributes, MetadataEntity, facet_definition, facet_definitions,
};
use scryer_domain::{Library, MediaFacet, User};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::middleware::{AuthState, map_app_error, resolve_actor};

mod commands;
mod deletes;
mod history;
mod queue;
mod repair;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Flavor {
    Sonarr,
    Radarr,
}

fn served_by(flavor: Flavor) -> Vec<MediaFacet> {
    facet_definitions()
        .iter()
        .filter(|definition| flavor.serves(&definition.facet))
        .map(|definition| definition.facet.clone())
        .collect()
}

#[derive(Clone)]
struct CompatState {
    auth: AuthState,
    flavor: Flavor,
    scoped: bool,
    commands: commands::CommandIndex,
}

pub(crate) fn router(auth: AuthState) -> Router {
    let commands = commands::CommandIndex::default();
    let routes = |flavor, scoped| {
        let router = Router::new()
            .route("/api/v3/system/status", get(status))
            .route("/api/v3/release/push", post(push))
            .route("/api/v3/tag", get(tags))
            .route("/api", get(api_versions))
            .route("/api/v3/downloadclient", get(download_clients))
            .route("/api/v3/downloadclient/test", post(test_download_client))
            .route("/api/v3/downloadclient/{id}", get(download_client))
            .route("/api/v3/rootfolder", get(repair::root_folders))
            .route("/api/v3/rootFolder", get(repair::root_folders))
            .route("/api/v3/command", get(commands::list).post(commands::start))
            .route("/api/v3/command/{id}", get(commands::get_one))
            .route("/api/v3/history", get(history::list))
            .route("/api/v3/history/failed/{id}", post(history::failed))
            .route("/api/v3/queue", get(queue::list))
            .route("/api/v3/queue/details", get(queue::details));
        let router = match flavor {
            Flavor::Sonarr => router
                .route("/api/v3/series", get(titles))
                .route("/api/v3/series/{id}", get(repair::title))
                .route("/api/v3/episodefile", get(repair::title_files))
                .route("/api/v3/episodeFile", get(repair::title_files))
                .route(
                    "/api/v3/episodefile/{id}",
                    get(repair::file).delete(deletes::one),
                )
                .route(
                    "/api/v3/episodeFile/{id}",
                    get(repair::file).delete(deletes::one),
                )
                .route("/api/v3/episode", get(repair::episodes))
                .route("/api/v3/episode/{id}", get(repair::episode)),
            Flavor::Radarr => router
                .route("/api/v3/movie", get(titles))
                .route("/api/v3/movie/{id}", get(repair::title))
                .route("/api/v3/moviefile", get(repair::title_files))
                .route("/api/v3/moviefile/bulk", delete(deletes::bulk))
                .route(
                    "/api/v3/moviefile/{id}",
                    get(repair::file).delete(deletes::one),
                ),
        };
        router
            .layer(DefaultBodyLimit::max(64 * 1024))
            .with_state(CompatState {
                auth: auth.clone(),
                flavor,
                scoped,
                commands: commands.clone(),
            })
    };
    Router::new()
        .nest("/compat/sonarr", routes(Flavor::Sonarr, false))
        .nest("/compat/radarr", routes(Flavor::Radarr, false))
        .nest(
            "/compat/sonarr/library/{library_id}",
            routes(Flavor::Sonarr, true),
        )
        .nest(
            "/compat/radarr/library/{library_id}",
            routes(Flavor::Radarr, true),
        )
}

impl Flavor {
    /// The kind of entity the emulated application manages.
    fn metadata_entity(self) -> MetadataEntity {
        match self {
            Self::Sonarr => MetadataEntity::Series,
            Self::Radarr => MetadataEntity::Movie,
        }
    }

    fn serves(self, facet: &MediaFacet) -> bool {
        facet_definition(facet).metadata_entity == self.metadata_entity()
    }

    fn facets(self) -> &'static [MediaFacet] {
        static SONARR: LazyLock<Vec<MediaFacet>> = LazyLock::new(|| served_by(Flavor::Sonarr));
        static RADARR: LazyLock<Vec<MediaFacet>> = LazyLock::new(|| served_by(Flavor::Radarr));
        match self {
            Self::Sonarr => &SONARR,
            Self::Radarr => &RADARR,
        }
    }
}

type LibraryPath = Result<
    axum::extract::Path<std::collections::HashMap<String, String>>,
    axum::extract::rejection::PathRejection,
>;

async fn library_scope(
    state: &CompatState,
    actor: &User,
    path: LibraryPath,
    permission: scryer_domain::LibraryPermission,
) -> Result<Option<String>, Box<Response>> {
    if !state.scoped {
        return Ok(None);
    }
    scoped_libraries(state, actor, path, permission)
        .await
        .map(|(id, _)| id)
}

/// The libraries this endpoint may read for `actor`: the selected library on
/// a library-scoped endpoint, otherwise every library of the flavor's facets
/// the actor holds `permission` on.
async fn scoped_libraries(
    state: &CompatState,
    actor: &User,
    path: LibraryPath,
    permission: scryer_domain::LibraryPermission,
) -> Result<(Option<String>, Vec<Library>), Box<Response>> {
    let id = if state.scoped {
        Some(
            path.ok()
                .and_then(|mut path| path.remove("library_id"))
                .ok_or_else(|| validation("libraryId", "Invalid library scope"))?,
        )
    } else {
        None
    };
    let libraries: Vec<Library> = state
        .auth
        .app
        .list_libraries_for_permission(actor, None, permission)
        .await
        .map_err(map_app_error)?
        .into_iter()
        .filter(|library| state.flavor.serves(&library.facet))
        .filter(|library| id.as_ref().is_none_or(|id| *id == library.id))
        .collect();
    if id.is_some() && libraries.is_empty() {
        return Err(Box::new(validation(
            "libraryId",
            "The selected library is unavailable or incompatible with this endpoint",
        )));
    }
    Ok((id, libraries))
}

async fn actor(state: &CompatState, headers: &HeaderMap) -> Result<User, Box<Response>> {
    let key = headers
        .get("x-api-key")
        .and_then(|value| value.to_str().ok())
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| StatusCode::UNAUTHORIZED.into_response())?;
    let mut auth_headers = HeaderMap::new();
    auth_headers.insert(
        header::AUTHORIZATION,
        HeaderValue::from_str(&format!("Bearer {key}"))
            .map_err(|_| StatusCode::UNAUTHORIZED.into_response())?,
    );
    let resolved = resolve_actor(&state.auth, &auth_headers, None)
        .await
        .map_err(map_app_error)?
        .filter(|actor| actor.is_api_key())
        .ok_or_else(|| StatusCode::UNAUTHORIZED.into_response())?;
    Ok(resolved.user)
}

async fn status(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let actor = match actor(&state, &headers).await {
        Ok(actor) => actor,
        Err(error) => return *error,
    };
    if let Err(error) = library_scope(
        &state,
        &actor,
        path,
        scryer_domain::LibraryPermission::ManageTitles,
    )
    .await
    {
        return *error;
    }
    // Clients check `appName` to confirm which Arr they are talking to.
    let app_name = match state.flavor {
        Flavor::Sonarr => "Sonarr",
        Flavor::Radarr => "Radarr",
    };
    Json(json!({ "appName": app_name, "version": crate::VERSION })).into_response()
}

async fn tags(State(state): State<CompatState>, path: LibraryPath, headers: HeaderMap) -> Response {
    let actor = match actor(&state, &headers).await {
        Ok(actor) => actor,
        Err(error) => return *error,
    };
    if let Err(error) =
        library_scope(&state, &actor, path, scryer_domain::LibraryPermission::View).await
    {
        return *error;
    }
    Json(json!([])).into_response()
}

/// `GET /api`: the API versions this endpoint serves, as Sonarr and Radarr
/// answer it.
async fn api_versions(State(state): State<CompatState>, headers: HeaderMap) -> Response {
    if let Err(error) = actor(&state, &headers).await {
        return *error;
    }
    Json(json!({ "current": "v3", "deprecated": [] })).into_response()
}

/// The configured download clients, in Sonarr's and Radarr's shape. A
/// client that registers Scryer as its Arr reads this to find the clients
/// that point at it. Reported settings are the address and the category;
/// secrets are never sent.
async fn download_clients(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    match listed_download_clients(&state, path, &headers).await {
        Ok(clients) => Json(
            clients
                .into_iter()
                .map(|client| download_client_json(state.flavor, client))
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(response) => *response,
    }
}

/// `GET /api/v3/downloadclient/{id}`: one client of the list.
async fn download_client(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let id = repair::path_id(&path);
    let clients = match listed_download_clients(&state, path, &headers).await {
        Ok(clients) => clients,
        Err(response) => return *response,
    };
    match clients.into_iter().find(|client| Some(client.arr_id) == id) {
        Some(client) => Json(download_client_json(state.flavor, client)).into_response(),
        None => repair::not_found(),
    }
}

#[derive(Deserialize, Default)]
struct DownloadClientTestInput {
    #[serde(default)]
    id: i64,
    #[serde(default)]
    fields: Vec<DownloadClientField>,
}

#[derive(Deserialize)]
struct DownloadClientField {
    name: String,
    #[serde(default)]
    value: Value,
}

/// `POST /api/v3/downloadclient/test`: dial a listed client, as Sonarr's own
/// test does. The test may change only the URL base, so it reaches only the
/// host the client is saved with; Scryer dials it with the saved settings and
/// key. A client that registers Scryer as its Arr tests itself this way under
/// a URL base of its own, to learn which listed client it is.
async fn test_download_client(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    body: Result<Json<DownloadClientTestInput>, JsonRejection>,
) -> Response {
    let clients = match listed_download_clients(&state, path, &headers).await {
        Ok(clients) => clients,
        Err(response) => return *response,
    };
    let Json(input) = match body {
        Ok(body) => body,
        Err(_) => return validation("", "A download client body is required"),
    };
    if !clients.iter().any(|client| client.arr_id == input.id) {
        return repair::arr_error(AppError::validation_refused(
            scryer_application::arr_compat::refusal::ArrCompatRefusal::DownloadClientUnknown.code(),
            format!("Download client {} does not exist", input.id),
        ));
    }
    let field = |name: &str| {
        input
            .fields
            .iter()
            .find(|field| field.name.eq_ignore_ascii_case(name))
            .map(|field| &field.value)
    };
    let text = |value: Option<&Value>| match value {
        Some(Value::String(text)) => Some(text.trim().to_string()).filter(|text| !text.is_empty()),
        Some(Value::Number(number)) => Some(number.to_string()),
        _ => None,
    };
    let test = scryer_application::arr_compat::ArrDownloadClientTest {
        arr_id: input.id,
        host: text(field("host")),
        port: match field("port") {
            Some(Value::Number(number)) => number.as_i64(),
            Some(Value::String(text)) => text.trim().parse().ok(),
            _ => None,
        },
        use_ssl: field("useSsl").and_then(Value::as_bool).unwrap_or(false),
        url_base: text(field("urlBase")),
    };
    match state.auth.app.arr_compat_test_download_client(test).await {
        Ok(()) => Json(json!({})).into_response(),
        Err(error) => repair::arr_error(error),
    }
}

/// The download clients a key may see on this endpoint. The list names where
/// downloads land, so it is for a key that may manage titles in a library of
/// the flavor; any other key is refused.
async fn listed_download_clients(
    state: &CompatState,
    path: LibraryPath,
    headers: &HeaderMap,
) -> Result<Vec<scryer_application::arr_compat::ArrDownloadClientView>, Box<Response>> {
    let actor = actor(state, headers).await?;
    let (library_id, libraries) = scoped_libraries(
        state,
        &actor,
        path,
        scryer_domain::LibraryPermission::ManageTitles,
    )
    .await?;
    if libraries.is_empty() {
        return Err(Box::new(repair::arr_error(AppError::unauthorized_reason(
            scryer_application::error_reasons::authorization::LIBRARY_ACCESS_DENIED,
            "This key may not manage titles in any library of this endpoint".to_string(),
        ))));
    }
    // A library endpoint files downloads under its own facet's category.
    let facet = match (&library_id, state.flavor) {
        (Some(_), _) => libraries[0].facet.clone(),
        (None, Flavor::Sonarr) => MediaFacet::Series,
        (None, Flavor::Radarr) => MediaFacet::Movie,
    };
    state
        .auth
        .app
        .arr_compat_download_clients(&facet, library_id.as_deref())
        .await
        .map_err(|error| Box::new(map_app_error(error)))
}

fn download_client_json(
    flavor: Flavor,
    client: scryer_application::arr_compat::ArrDownloadClientView,
) -> Value {
    let category_field = match flavor {
        Flavor::Sonarr => "tvCategory",
        Flavor::Radarr => "movieCategory",
    };
    let fields = [
        ("host", json!(client.host)),
        ("port", json!(client.port)),
        ("useSsl", json!(client.use_ssl)),
        ("urlBase", json!(client.url_base)),
        (category_field, json!(client.category)),
    ]
    .into_iter()
    .enumerate()
    .map(|(order, (name, value))| json!({ "order": order, "name": name, "value": value }))
    .collect::<Vec<_>>();
    json!({
        "id": client.arr_id,
        "name": client.name,
        "enable": client.enabled,
        "protocol": client.protocol.wire_name(),
        "priority": client.priority,
        "removeCompletedDownloads": client.remove_completed,
        "removeFailedDownloads": client.remove_failed,
        "implementation": client.implementation,
        "implementationName": client.implementation,
        "configContract": format!("{}Settings", client.implementation),
        "fields": fields,
        "tags": [],
    })
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct PushInput {
    title: String,
    #[serde(default)]
    download_url: Option<String>,
    #[serde(default)]
    magnet_url: Option<String>,
    #[serde(default)]
    size: Option<i64>,
    indexer: String,
    #[serde(default)]
    protocol: Option<String>,
    #[serde(default)]
    download_protocol: Option<String>,
    #[serde(default)]
    publish_date: Option<chrono::DateTime<chrono::Utc>>,
    #[serde(default)]
    imdb_id: Option<Value>,
    #[serde(default)]
    tmdb_id: Option<u64>,
    #[serde(default)]
    tvdb_id: Option<u64>,
    #[serde(default)]
    indexer_flags: u32,
    #[serde(default)]
    download_client_id: Option<i64>,
    #[serde(default)]
    download_client: Option<String>,
}

fn validation(property: &str, message: impl Into<String>) -> Response {
    (StatusCode::BAD_REQUEST, Json(json!([{ "propertyName": property, "errorMessage": message.into(), "errorCode": "Invalid", "severity": "error" }]))).into_response()
}

impl PushInput {
    fn into_release(self, flavor: Flavor) -> Result<ExternalReleaseInput, Box<Response>> {
        if self.download_client_id.is_some_and(|id| id != 0)
            || self
                .download_client
                .as_deref()
                .is_some_and(|name| !name.trim().is_empty())
        {
            return Err(Box::new(validation(
                "downloadClientId",
                "Download-client overrides are unsupported; Scryer uses its configured routing",
            )));
        }
        let parse_protocol = |value: &str| match value.to_ascii_lowercase().as_str() {
            "usenet" => Ok(ExternalReleaseProtocol::Usenet),
            "torrent" => Ok(ExternalReleaseProtocol::Torrent),
            _ => Err(Box::new(validation(
                "protocol",
                "Protocol must be usenet or torrent",
            ))),
        };
        let protocol = parse_protocol(
            self.protocol
                .as_deref()
                .or(self.download_protocol.as_deref())
                .unwrap_or(""),
        )?;
        if let Some(other) = self.download_protocol.as_deref()
            && parse_protocol(other)? != protocol
        {
            return Err(Box::new(validation(
                "downloadProtocol",
                "Protocol fields disagree",
            )));
        }
        let download_url = if protocol == ExternalReleaseProtocol::Torrent {
            self.magnet_url
                .filter(|value| !value.is_empty())
                .or(self.download_url)
        } else {
            self.download_url
        }
        .ok_or_else(|| {
            Box::new(validation(
                "downloadUrl",
                "A download URL or magnet is required",
            ))
        })?;
        let imdb_id = match (flavor, self.imdb_id) {
            (_, None | Some(Value::Null)) => None,
            (Flavor::Sonarr, Some(Value::String(value))) if value.is_empty() => None,
            (Flavor::Sonarr, Some(Value::String(value)))
                if value.strip_prefix("tt").is_some_and(|digits| {
                    !digits.is_empty() && digits.bytes().all(|c| c.is_ascii_digit())
                }) =>
            {
                Some(value)
            }
            (Flavor::Radarr, Some(Value::Number(value))) if value.as_u64().is_some() => value
                .as_u64()
                .filter(|value| *value > 0)
                .map(|value| format!("tt{value:07}")),
            _ => {
                return Err(Box::new(validation(
                    "imdbId",
                    "IMDb identity has the wrong format for this adapter",
                )));
            }
        };
        let flag_bits: &[(u32, &str)] = match flavor {
            Flavor::Sonarr => &[
                (1, "freeleech"),
                (2, "halfleech"),
                (4, "double_upload"),
                (8, "internal"),
                (16, "scene"),
                (32, "freeleech_75"),
                (64, "freeleech_25"),
                (128, "nuked"),
                (256, "subtitles"),
            ],
            Flavor::Radarr => &[
                (1, "freeleech"),
                (2, "halfleech"),
                (4, "double_upload"),
                (8, "golden"),
                (16, "approved"),
                (32, "internal"),
                (128, "scene"),
                (256, "freeleech_75"),
                (512, "freeleech_25"),
                (2048, "nuked"),
            ],
        };
        let supported = flag_bits.iter().fold(0, |mask, (bit, _)| mask | bit);
        if self.indexer_flags & !supported != 0 {
            return Err(Box::new(validation(
                "indexerFlags",
                "Unsupported release flags",
            )));
        }
        Ok(ExternalReleaseInput {
            name: self.title,
            download_url,
            protocol,
            source: self.indexer,
            size_bytes: self.size,
            published_at: self.publish_date,
            external_ids: IndexerResponseAttributes {
                tvdb_id: self.tvdb_id.filter(|id| *id > 0).map(|id| id.to_string()),
                tmdb_id: self.tmdb_id.filter(|id| *id > 0).map(|id| id.to_string()),
                imdb_id,
                categories: vec![],
                ..Default::default()
            },
            flags: flag_bits
                .iter()
                .filter(|(bit, _)| self.indexer_flags & bit != 0)
                .map(|(_, flag)| (*flag).to_owned())
                .collect(),
        })
    }
}

async fn push(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
    body: Result<Json<PushInput>, JsonRejection>,
) -> Response {
    let actor = match actor(&state, &headers).await {
        Ok(actor) => actor,
        Err(error) => return *error,
    };
    let body = match body {
        Ok(Json(body)) => body,
        Err(error) => return validation("release", error.body_text()),
    };
    let input = match body.into_release(state.flavor) {
        Ok(input) => input,
        Err(error) => return *error,
    };
    let library_id = match library_scope(
        &state,
        &actor,
        path,
        scryer_domain::LibraryPermission::ManageTitles,
    )
    .await
    {
        Ok(id) => id,
        Err(error) => return *error,
    };
    match state.auth.app.submit_arr_compat_release(&actor, input, state.flavor.facets(), library_id.as_deref()).await {
        Ok(outcome) => Json(json!([{
            "approved": outcome.status == ExternalReleaseStatus::Queued,
            "rejected": matches!(outcome.status, ExternalReleaseStatus::Rejected | ExternalReleaseStatus::Duplicate),
            "temporarilyRejected": outcome.status == ExternalReleaseStatus::Held,
            "rejections": outcome.reasons,
        }])).into_response(),
        Err(AppError::Validation(message) | AppError::ValidationRefused { message, .. } | AppError::ValidationRefusedWithCount { message, .. }) => validation("release", message),
        Err(error) => map_app_error(error),
    }
}

fn title_json(view: ArrTitleView, flavor: Flavor) -> Value {
    let ArrTitleView {
        arr_id,
        title,
        movie_file,
    } = view;
    let external = |source: &str| {
        title
            .external_ids
            .iter()
            .find(|id| id.source == source)
            .and_then(|id| id.value.parse::<u64>().ok())
    };
    let mut value = json!({
        "id": arr_id,
        "title": title.name, "monitored": title.monitored,
        "alternateTitles": title.aliases.iter().map(|alias| json!({"title": alias})).collect::<Vec<_>>(),
        "tvdbId": external("tvdb"), "tmdbId": external("tmdb"), "imdbId": title.imdb_id,
        "path": title.folder_path,
        "tags": [],
    });
    if flavor == Flavor::Radarr {
        value["hasFile"] = json!(movie_file.is_some());
        value["movieFileId"] = json!(movie_file.as_ref().map_or(0, |file| file.arr_id));
        if let Some(file) = movie_file {
            value["movieFile"] = repair::file_json(&file, flavor);
        }
    }
    value
}

async fn titles(
    State(state): State<CompatState>,
    path: LibraryPath,
    headers: HeaderMap,
) -> Response {
    let actor = match actor(&state, &headers).await {
        Ok(actor) => actor,
        Err(error) => return *error,
    };
    let library_ids = match scoped_libraries(
        &state,
        &actor,
        path,
        scryer_domain::LibraryPermission::View,
    )
    .await
    {
        Ok((_, libraries)) => libraries
            .into_iter()
            .map(|library| library.id)
            .collect::<Vec<_>>(),
        Err(error) => return *error,
    };
    if library_ids.is_empty() {
        return Json(json!([])).into_response();
    }
    let library_ids = Some(library_ids);
    // Each body chunk contains at most one bounded catalog page. A read error
    // aborts the stream rather than returning a silently truncated JSON array.
    let pages = stream::try_unfold(
        (state, actor, library_ids, 0usize, false, false),
        |(state, actor, library_ids, offset, started, done)| async move {
            if done {
                return Ok::<_, std::io::Error>(None);
            }
            let page = state
                .auth
                .app
                .list_titles(
                    &actor,
                    (state.flavor == Flavor::Radarr).then_some(MediaFacet::Movie),
                    library_ids.clone(),
                    None,
                    Default::default(),
                    Default::default(),
                    300,
                    offset,
                    ARR_COMPAT_TITLE_PROJECTION,
                    Default::default(),
                )
                .await
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let has_more = page.has_more;
            let items = page
                .items
                .into_iter()
                .filter(|title| state.flavor.serves(&title.facet))
                .collect();
            let views = state
                .auth
                .app
                .arr_compat_titles(items, state.flavor == Flavor::Radarr)
                .await
                .map_err(|error| std::io::Error::other(error.to_string()))?;
            let mut chunk = if offset == 0 {
                "[".to_owned()
            } else {
                String::new()
            };
            let mut started = started;
            for view in views {
                if started {
                    chunk.push(',');
                }
                chunk.push_str(&title_json(view, state.flavor).to_string());
                started = true;
            }
            if !has_more {
                chunk.push(']');
            }
            Ok(Some((
                chunk,
                (state, actor, library_ids, offset + 300, started, !has_more),
            )))
        },
    );
    (
        [(header::CONTENT_TYPE, "application/json")],
        Body::from_stream(pages),
    )
        .into_response()
}

#[cfg(test)]
#[path = "arr_compat/download_clients_tests.rs"]
mod download_clients_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::middleware::{
        AuthlessWebClientProofState, WebSocketOriginPolicy, integration_test_common::TestContext,
    };
    use crate::rate_limit::ScryerRateLimiter;
    use axum::{body::to_bytes, http::Request};
    use std::assert_matches;
    use tower::ServiceExt;

    fn input(flags: u32, imdb_id: Value) -> PushInput {
        serde_json::from_value(json!({"title":"Example.2024.1080p.WEB-DL", "downloadUrl":"https://releases.invalid/example.nzb", "protocol":"usenet", "indexer":"External feed", "indexerFlags":flags, "imdbId":imdb_id})).unwrap()
    }

    #[test]
    fn arr_compat_translates_distinct_flags_and_imdb_formats() {
        let sonarr = input(8 | 16 | 128, json!("tt0123456"))
            .into_release(Flavor::Sonarr)
            .unwrap();
        let radarr = input(32 | 128 | 2048, json!(123456))
            .into_release(Flavor::Radarr)
            .unwrap();
        assert_eq!(sonarr.flags, radarr.flags);
        assert_eq!(sonarr.external_ids, radarr.external_ids);
        assert_eq!(
            input(8, Value::Null)
                .into_release(Flavor::Radarr)
                .unwrap()
                .flags,
            ["golden"]
        );
        assert!(
            input(1024, Value::Null)
                .into_release(Flavor::Sonarr)
                .is_err()
        );
        assert!(
            input(0, json!(123456))
                .into_release(Flavor::Sonarr)
                .is_err()
        );
        assert!(
            input(0, json!("tt0123456"))
                .into_release(Flavor::Radarr)
                .is_err()
        );
    }

    #[test]
    fn arr_compat_rejects_client_overrides_and_conflicting_protocols() {
        let mut request = input(0, Value::Null);
        request.download_client_id = Some(1);
        assert!(request.into_release(Flavor::Sonarr).is_err());
        let mut request = input(0, Value::Null);
        request.download_protocol = Some("torrent".into());
        assert!(request.into_release(Flavor::Sonarr).is_err());
    }

    fn test_router(context: &TestContext) -> Router {
        router(AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: context.auth_runtime.clone(),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        })
    }

    #[tokio::test]
    async fn arr_compat_requires_keys_in_authless_mode_and_honors_revocation() {
        tokio::time::timeout(std::time::Duration::from_mins(2), async {
            let context = TestContext::new().await;
            let router = test_router(&context);
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let key = context
                .app
                .create_api_key(
                    &admin,
                    scryer_application::CreateApiKey::with_everything_offered(
                        "Fixture",
                        scryer_application::ApiKeyExpiryPreset::Never,
                    ),
                )
                .await
                .unwrap();
            let request = |key: Option<&str>| {
                let mut request = Request::builder().uri("/compat/sonarr/api/v3/system/status");
                if let Some(key) = key {
                    request = request.header("X-Api-Key", key);
                }
                request.body(Body::empty()).unwrap()
            };
            assert_eq!(
                router
                    .clone()
                    .oneshot(request(None))
                    .await
                    .unwrap()
                    .status(),
                StatusCode::UNAUTHORIZED
            );
            let response = router
                .clone()
                .oneshot(request(Some(&key.raw_key)))
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let value: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap())
                    .unwrap();
            assert_eq!(value["version"], crate::VERSION);
            assert_eq!(value["appName"], "Sonarr");
            let radarr = Request::builder()
                .uri("/compat/radarr/api/v3/system/status")
                .header("X-Api-Key", &key.raw_key)
                .body(Body::empty())
                .unwrap();
            let response = router.clone().oneshot(radarr).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let value: Value =
                serde_json::from_slice(&to_bytes(response.into_body(), 4096).await.unwrap())
                    .unwrap();
            assert_eq!(value["appName"], "Radarr");
            context
                .app
                .revoke_api_key(&admin, &key.api_key.id)
                .await
                .unwrap();
            assert_eq!(
                router
                    .oneshot(request(Some(&key.raw_key)))
                    .await
                    .unwrap()
                    .status(),
                StatusCode::UNAUTHORIZED
            );
        })
        .await
        .expect("bounded compatibility fixture");
    }

    #[tokio::test]
    async fn arr_compat_library_scope_and_conflicts() {
        tokio::time::timeout(std::time::Duration::from_mins(2), async {
            use scryer_application::PendingReleaseRepository;
            let context = TestContext::new().await;
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let (scopes, _) = duplicate_library_fixture(&context, &admin).await;
            let key = context.app.create_api_key(&admin, scryer_application::CreateApiKey::with_everything_offered("Scoped fixture", scryer_application::ApiKeyExpiryPreset::Never)).await.unwrap();
            let router = test_router(&context);
            for (flavor, scope, list) in [("radarr", "RADARR_PRIMARY", "movie"), ("sonarr", "SONARR_PRIMARY", "series")] {
                let id = scopes[scope].as_str().unwrap();
                for endpoint in ["system/status", "tag", list] {
                    let response = router.clone().oneshot(Request::builder()
                        .uri(format!("/compat/{flavor}/library/{id}/api/v3/{endpoint}"))
                        .header("X-Api-Key", &key.raw_key).body(Body::empty()).unwrap()).await.unwrap();
                    assert_eq!(response.status(), StatusCode::OK);
                    let value: Value = serde_json::from_slice(&to_bytes(response.into_body(), 65536).await.unwrap()).unwrap();
                    if endpoint == list {
                        let rows = value.as_array().unwrap();
                        assert_eq!(rows.len(), 2);
                        assert!(rows.iter().any(|row| row["title"].as_str().unwrap().starts_with("PRIMARY Only")));
                        assert!(rows.iter().all(|row| !row["title"].as_str().unwrap().contains("SECONDARY")));
                    }
                }
                let wrong = scopes[if flavor == "radarr" { "SONARR_PRIMARY" } else { "RADARR_PRIMARY" }].as_str().unwrap();
                for invalid in ["missing", wrong] {
                    for endpoint in ["system/status", "tag", list, "release/push"] {
                        let mut request = Request::builder().uri(format!("/compat/{flavor}/library/{invalid}/api/v3/{endpoint}"))
                            .header("X-Api-Key", &key.raw_key);
                        let body = if endpoint == "release/push" {
                            request = request.method("POST").header(header::CONTENT_TYPE, "application/json");
                            Body::from(json!({"title":"Library.Movie.2024.1080p.WEB-DL", "downloadUrl":"https://releases.invalid/file.nzb", "indexer":"Fixture", "protocol":"usenet"}).to_string())
                        } else { Body::empty() };
                        let response = router.clone().oneshot(request.body(body).unwrap()).await.unwrap();
                        assert_eq!(response.status(), StatusCode::BAD_REQUEST);
                    }
                }
                let name = if flavor == "radarr" { "Library.Movie.2024.1080p.WEB-DL" } else { "Library.Series.2024.S01E01.1080p.WEB-DL" };
                let response = router.clone().oneshot(Request::builder().method("POST")
                    .uri(format!("/compat/{flavor}/api/v3/release/push"))
                    .header("X-Api-Key", &key.raw_key).header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(json!({"title":name,"downloadUrl":"https://releases.invalid/file.nzb","indexer":"Fixture","protocol":"usenet"}).to_string())).unwrap()).await.unwrap();
                assert_eq!(response.status(), StatusCode::OK);
                let value: Value = serde_json::from_slice(&to_bytes(response.into_body(),8192).await.unwrap()).unwrap();
                assert_eq!(value[0]["rejected"], true);
                assert!(value[0]["rejections"].to_string().contains("multiple catalog entries"), "{value}");
            }
            let primary = scopes["RADARR_PRIMARY"].as_str().unwrap();
            let secondary = scopes["RADARR_SECONDARY"].as_str().unwrap();
            let mut restricted = admin.clone();
            restricted.authorization = scryer_domain::UserAuthorization { loaded: true, ..Default::default() };
            let release = || input(0, Value::Null).into_release(Flavor::Radarr).unwrap();
            assert_matches!(context.app.submit_arr_compat_release(&restricted, release(), &[MediaFacet::Movie], Some(primary)).await, Err(scryer_application::AppError::Validation(_) | scryer_application::AppError::ValidationRefused { .. }));
            restricted.authorization.libraries.insert(primary.into(), scryer_domain::LibraryPermissionMask::from_permissions([scryer_domain::LibraryPermission::View]));
            assert_matches!(context.app.submit_arr_compat_release(&restricted, release(), &[MediaFacet::Movie], Some(primary)).await, Err(scryer_application::AppError::Validation(_) | scryer_application::AppError::ValidationRefused { .. }));
            restricted.authorization.libraries.insert(primary.into(), scryer_domain::LibraryPermissionMask::from_permissions([scryer_domain::LibraryPermission::View, scryer_domain::LibraryPermission::ManageTitles]));
            assert_matches!(context.app.submit_arr_compat_release(&restricted, release(), &[MediaFacet::Movie], Some(secondary)).await, Err(scryer_application::AppError::Validation(_) | scryer_application::AppError::ValidationRefused { .. }));
            let outcome = context.app.submit_arr_compat_release(&restricted, release(), &[MediaFacet::Movie], Some(primary)).await.unwrap();
            assert_eq!(outcome.status, ExternalReleaseStatus::Rejected);
            assert!(outcome.title_id.is_none());
            assert!(context.library_state.list_waiting_pending_releases().await.unwrap().is_empty());
            assert!(context.nzbget_server.received_requests().await.unwrap().is_empty());
        }).await.expect("bounded scope fixture");
    }

    async fn duplicate_library_fixture(
        context: &TestContext,
        admin: &User,
    ) -> (Value, Vec<scryer_domain::Title>) {
        let mut scopes = serde_json::Map::new();
        let mut copies = Vec::new();
        for (flavor, facet, name) in [
            ("RADARR", MediaFacet::Movie, "Library Movie"),
            ("SONARR", MediaFacet::Series, "Library Series"),
        ] {
            for label in ["PRIMARY", "SECONDARY"] {
                let library = context
                    .app
                    .create_library(
                        admin,
                        facet.clone(),
                        format!("{flavor} {label}"),
                        vec![scryer_application::LibraryRootDraft {
                            id: None,
                            path: format!("/fixture/{flavor}/{label}"),
                            is_default: true,
                        }],
                        None,
                    )
                    .await
                    .unwrap();
                scopes.insert(format!("{flavor}_{label}"), json!(library.id));
                let title = context
                    .app
                    .add_title_with_outcome_in_library(
                        admin,
                        scryer_domain::NewTitle {
                            name: name.into(),
                            facet: facet.clone(),
                            monitored: true,
                            year: Some(2024),
                            min_availability: Some("announced".into()),
                            ..Default::default()
                        },
                        library.id.clone(),
                    )
                    .await
                    .unwrap()
                    .title;
                if facet == MediaFacet::Series {
                    let season = context
                        .app
                        .create_collection(
                            admin,
                            title.id.clone(),
                            "season".into(),
                            "1".into(),
                            Some("Season 1".into()),
                            None,
                            Some("1".into()),
                            Some("1".into()),
                        )
                        .await
                        .unwrap();
                    context
                        .app
                        .create_episode(
                            admin,
                            title.id.clone(),
                            Some(season.id),
                            "standard".into(),
                            Some("1".into()),
                            Some("1".into()),
                            Some("S01E01".into()),
                            Some("Fixture episode".into()),
                            Some("2024-01-01".into()),
                            Some(1440),
                            false,
                            false,
                        )
                        .await
                        .unwrap();
                }
                copies.push(title);
                context
                    .app
                    .add_title_with_outcome_in_library(
                        admin,
                        scryer_domain::NewTitle {
                            name: format!("{label} Only {name}"),
                            facet: facet.clone(),
                            monitored: true,
                            ..Default::default()
                        },
                        library.id,
                    )
                    .await
                    .unwrap();
            }
        }
        (Value::Object(scopes), copies)
    }

    #[tokio::test]
    #[ignore = "requires an explicitly supplied isolated autobrr application driver"]
    async fn arr_compat_real_autobrr_application() {
        use scryer_application::{DownloadSubmissionRepository, PendingReleaseRepository};
        use scryer_infrastructure_workflow::workflow::stores::DownloadSubmissionStore;
        use std::sync::{Arc, Mutex};
        use wiremock::{
            Mock, ResponseTemplate,
            matchers::{method, path},
        };

        tokio::time::timeout(std::time::Duration::from_mins(4), async {
            let driver = std::env::var_os("SCRYER_AUTOBRR_APPLICATION_DRIVER")
                .expect("supply the isolated application driver");
            let context = TestContext::new().await;
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let key = context.app.create_api_key(&admin, scryer_application::CreateApiKey::with_everything_offered("Autobrr fixture", scryer_application::ApiKeyExpiryPreset::Never)).await.unwrap();
            let jobs = Arc::new(Mutex::new(Vec::<Value>::new()));
            let jobs_rpc = jobs.clone();
            let unexpected_rpc = Arc::new(Mutex::new(Vec::<String>::new()));
            let unexpected_rpc_handler = unexpected_rpc.clone();
            Mock::given(method("POST")).and(path("/jsonrpc")).respond_with(move |request: &wiremock::Request| {
                let body: Value = request.body_json().unwrap();
                let result = match body["method"].as_str().unwrap() {
                    "version" => json!("25.3"),
                    "status" => json!({"DownloadPaused":false,"DownloadRate":0}),
                    "listgroups" => json!(jobs_rpc.lock().unwrap().clone()),
                    "history" | "postqueue" => json!([]),
                    "append" => {
                        let mut jobs = jobs_rpc.lock().unwrap();
                        let id = jobs.len() + 1;
                        jobs.push(json!({"NZBID":id,"NZBName":body["params"][0],"Status":"DOWNLOADING","FileSizeMB":2000,"RemainingSizeMB":2000}));
                        json!(id)
                    }
                    other => {
                        unexpected_rpc_handler.lock().unwrap().push(other.to_owned());
                        return ResponseTemplate::new(500);
                    }
                };
                ResponseTemplate::new(200).set_body_json(json!({"version":"1.1","result":result}))
            }).mount(&context.nzbget_server).await;
            context.app.create_download_client_config(&admin, scryer_domain::NewDownloadClientConfig {
                name:"Fixture NZBGet".into(), client_type:"nzbget".into(),
                config_json:json!({"base_url":context.nzbget_server.uri()}).to_string(),
                client_priority:1,is_enabled:true,proxy_config_id:None,
            }).await.unwrap();
            context.app.create_title_tag_definition(&admin,"external-delay",None).await.unwrap();
            let mut title_ids = Vec::new();
            for (name, facet, monitored, tags) in [
                ("Fixture Movie",MediaFacet::Movie,true,vec![]),
                ("Fixture Delayed",MediaFacet::Movie,true,vec!["external-delay".to_owned()]),
                ("Fixture Series",MediaFacet::Series,true,vec![]),
                ("Fixture Unmonitored",MediaFacet::Movie,false,vec![]),
            ] {
                let series = facet == MediaFacet::Series;
                let title = context.app.add_title(&admin,scryer_domain::NewTitle {
                    name:name.into(),facet,monitored,tags,..Default::default()
                }).await.unwrap();
                if series {
                    let season = context.app.create_collection(&admin,title.id.clone(),"season".into(),"1".into(),Some("Season 1".into()),None,Some("1".into()),Some("1".into())).await.unwrap();
                    context.app.create_episode(&admin,title.id.clone(),Some(season.id),"standard".into(),Some("1".into()),Some("1".into()),Some("S01E01".into()),Some("Fixture episode".into()),Some("2024-01-01".into()),Some(1440),false,false).await.unwrap();
                }
                title_ids.push(title.id);
            }
            for number in 0..301 {
                context.app.add_title(&admin,scryer_domain::NewTitle {
                    name:format!("Catalog Movie {number:04}"),facet:MediaFacet::Movie,monitored:number % 2 == 0,..Default::default()
                }).await.unwrap();
            }
            crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone()).await.unwrap();
            context.app.upsert_delay_profile(&admin, scryer_application::DelayProfile {
                id:"external-delay".into(),name:"Fixture delay".into(),usenet_delay_minutes:120,tags:vec!["external-delay".into()],..Default::default()
            }).await.unwrap();
            let (scopes, copies) = duplicate_library_fixture(&context, &admin).await;
            let metadata_before = context.smg_server.received_requests().await.unwrap().len();
            let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
            let address = listener.local_addr().unwrap();
            let router = test_router(&context);
            let server = tokio::spawn(async move { axum::serve(listener,router).await });
            let result = tokio::process::Command::new(driver)
                .env("INTAKE_HOST",format!("http://{address}"))
                .env("INTAKE_LIBRARY_SCOPES", scopes.to_string())
                .env("INTAKE_KEY",&key.raw_key).kill_on_drop(true).output().await.unwrap();
            server.abort();
            assert!(result.status.success(),"{}\n{}",String::from_utf8_lossy(&result.stdout),String::from_utf8_lossy(&result.stderr));
            eprintln!("{}",String::from_utf8_lossy(&result.stdout));
            assert!(unexpected_rpc.lock().unwrap().is_empty(),"unexpected RPCs: {:?}",unexpected_rpc.lock().unwrap());
            assert_eq!(jobs.lock().unwrap().len(),6,"only uniquely accepted movie and episode copies reach the client");
            let submissions = DownloadSubmissionStore::new(context.db.datastore());
            for (id, expected) in title_ids.iter().zip([1,0,1,0]) {
                assert_eq!(submissions.list_for_title(id).await.unwrap().len(),expected,"submission count for {id}");
            }
            for title in copies {
                assert_eq!(submissions.list_for_title(&title.id).await.unwrap().len(), 1);
            }
            let pending = context.library_state.list_waiting_pending_releases().await.unwrap();
            assert_eq!(pending.len(),1);
            assert_eq!(pending[0].title_id,title_ids[1]);
            assert_eq!(context.smg_server.received_requests().await.unwrap().len(),metadata_before,"intake must not hydrate metadata");
        }).await.expect("bounded real autobrr fixture");
    }

    #[tokio::test]
    async fn arr_compat_streams_multiple_catalog_pages_and_rejects_unknown_pushes() {
        tokio::time::timeout(std::time::Duration::from_mins(2), async {
            let context = TestContext::new().await;
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let key = context.app.create_api_key(&admin, scryer_application::CreateApiKey::with_everything_offered("Fixture", scryer_application::ApiKeyExpiryPreset::Never)).await.unwrap();
            for number in 0..301 {
                context.app.add_title(&admin, scryer_domain::NewTitle { name:format!("Catalog Movie {number:04}"), facet:MediaFacet::Movie, monitored:number % 2 == 0, ..Default::default() }).await.unwrap();
            }
            let router = test_router(&context);
            let response = router.clone().oneshot(Request::builder().uri("/compat/radarr/api/v3/movie").header("X-Api-Key", &key.raw_key).body(Body::empty()).unwrap()).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let values: Vec<Value> = serde_json::from_slice(&to_bytes(response.into_body(), 1_000_000).await.unwrap()).unwrap();
            assert_eq!(values.len(), 301);
            assert_eq!(values.iter().filter(|value| value["monitored"] == true).count(), 151);
            let ids: Vec<i64> = values.iter().map(|value| value["id"].as_i64().unwrap()).collect();
            assert_eq!(ids.iter().collect::<std::collections::HashSet<_>>().len(), 301);
            let response = router.clone().oneshot(Request::builder().uri("/compat/radarr/api/v3/movie").header("X-Api-Key", &key.raw_key).body(Body::empty()).unwrap()).await.unwrap();
            let again: Vec<Value> = serde_json::from_slice(&to_bytes(response.into_body(), 1_000_000).await.unwrap()).unwrap();
            assert_eq!(again.iter().map(|value| value["id"].as_i64().unwrap()).collect::<Vec<_>>(), ids);
            let response = router.clone().oneshot(Request::builder().method("POST").uri("/compat/radarr/api/v3/release/push").header("X-Api-Key", &key.raw_key).header(header::CONTENT_TYPE, "application/json").body(Body::from(json!({"title":"Unknown.2024.1080p.WEB-DL", "downloadUrl":"https://releases.invalid/unknown.nzb", "indexer":"Fixture", "protocol":"usenet"}).to_string())).unwrap()).await.unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let value: Value = serde_json::from_slice(&to_bytes(response.into_body(), 8192).await.unwrap()).unwrap();
            assert_eq!(value[0]["rejected"], true);
            assert!(!value[0]["rejections"].as_array().unwrap().is_empty());
            let native = context.graphql_json(r#"mutation { submitExternalRelease(input: { name: "Unknown.2024.1080p.WEB-DL", downloadUrl: "https://releases.invalid/unknown.nzb", source: "Fixture", protocol: USENET }) { status reasons } }"#, json!({}), None).await;
            assert_eq!(native["data"]["submitExternalRelease"]["status"], "REJECTED", "{native}");
            assert_eq!(native["data"]["submitExternalRelease"]["reasons"], value[0]["rejections"]);
            // An optional external driver exercises the unmodified upstream
            // clients without adding Go or autobrr to Scryer's dependencies.
            if let Some(driver) = std::env::var_os("SCRYER_AUTOBRR_CONTRACT_DRIVER") {
                let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
                let address = listener.local_addr().unwrap();
                let server = tokio::spawn(async move { axum::serve(listener, router).await });
                let result = tokio::process::Command::new(driver)
                    .env("INTAKE_HOST", format!("http://{address}"))
                    .env("INTAKE_KEY", &key.raw_key)
                    .kill_on_drop(true).output().await.unwrap();
                server.abort();
                assert!(result.status.success(), "{}", String::from_utf8_lossy(&result.stderr));
            }
        }).await.expect("bounded catalog fixture");
    }

    #[tokio::test]
    async fn arr_compat_series_without_a_tvdb_id_reports_null_not_zero() {
        tokio::time::timeout(std::time::Duration::from_mins(2), async {
            let context = TestContext::new().await;
            let admin = context.app.find_or_create_default_user().await.unwrap();
            let key = context
                .app
                .create_api_key(
                    &admin,
                    scryer_application::CreateApiKey::with_everything_offered(
                        "Fixture",
                        scryer_application::ApiKeyExpiryPreset::Never,
                    ),
                )
                .await
                .unwrap();
            context
                .app
                .add_title(
                    &admin,
                    scryer_domain::NewTitle {
                        name: "Paper Lantern Bay".into(),
                        facet: MediaFacet::Series,
                        monitored: true,
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            context
                .app
                .add_title(
                    &admin,
                    scryer_domain::NewTitle {
                        name: "Harbor Signal Line".into(),
                        facet: MediaFacet::Series,
                        monitored: true,
                        external_ids: vec![scryer_domain::ExternalId {
                            source: "tvdb".into(),
                            kind: None,
                            value: "424242".into(),
                        }],
                        ..Default::default()
                    },
                )
                .await
                .unwrap();
            let response = test_router(&context)
                .oneshot(
                    Request::builder()
                        .uri("/compat/sonarr/api/v3/series")
                        .header("X-Api-Key", &key.raw_key)
                        .body(Body::empty())
                        .unwrap(),
                )
                .await
                .unwrap();
            assert_eq!(response.status(), StatusCode::OK);
            let values: Vec<Value> =
                serde_json::from_slice(&to_bytes(response.into_body(), 1_000_000).await.unwrap())
                    .unwrap();
            let tvdb_id = |name: &str| {
                values
                    .iter()
                    .find(|value| value["title"] == name)
                    .map(|value| value["tvdbId"].clone())
                    .unwrap_or_else(|| panic!("{name} listed"))
            };
            assert_eq!(tvdb_id("Paper Lantern Bay"), Value::Null);
            assert_eq!(tvdb_id("Harbor Signal Line"), json!(424242));
        })
        .await
        .expect("bounded series fixture");
    }

    #[test]
    fn each_flavor_serves_the_facets_its_application_manages() {
        assert_eq!(Flavor::Radarr.facets(), [MediaFacet::Movie]);
        assert_eq!(
            Flavor::Sonarr.facets(),
            [MediaFacet::Series, MediaFacet::Anime]
        );
        for (facet, radarr, sonarr) in [
            (MediaFacet::Movie, true, false),
            (MediaFacet::Series, false, true),
            (MediaFacet::Anime, false, true),
        ] {
            assert_eq!(Flavor::Radarr.serves(&facet), radarr);
            assert_eq!(Flavor::Sonarr.serves(&facet), sonarr);
        }
    }
}
