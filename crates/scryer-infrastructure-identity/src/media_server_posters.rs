//! Plex poster reads and uploads for poster overlays.
//!
//! Finds the selected server the way the catalog scan does: by asking
//! plex.tv for the address of the connection's server (preferring HTTPS),
//! cached for ten minutes. A connection without a selected server falls back
//! to its `base_url`. The stored token is sent as a header, so it never
//! appears in a URL or an error.
//! Read an item, read its selected poster, upload a poster, lock or unlock
//! the poster field, and add an item to or take it out of named collections.
//! Nothing here deletes anything on the server.
//!
//! An upload is confirmed by reading the item back: a changed `thumb` means
//! Plex shows the new image. When the `thumb` is unchanged, Plex may have
//! kept the earlier image selected, so the upload is found in the item's
//! poster list by its id, the SHA-1 of its bytes, and selected explicitly.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use async_trait::async_trait;
use reqwest::StatusCode;
use scryer_application::overlays::{
    PlexCollectionRef, PlexMaintenanceWindow, PlexMovieVersion, PlexPosterItem, PlexPosterUpload,
    PosterOverlayPlexClient, image_content_type, reasons,
};
use scryer_application::{AppError, AppResult};
use scryer_domain::MediaServerConnection;
use scryer_outbound_http::generic_reqwest_client;
use serde_json::Value;
use url::Url;

use crate::external_identity::{PLEX_BASE_URL, media_server_url, plex_server_url};
use crate::media_server_item_artwork::{
    ItemArtwork, ItemArtworkKind, ItemArtworkRead, ItemArtworkUpload, MAX_SERVER_IMAGE_BYTES,
    read_image_body,
};

/// How long a server address found through plex.tv is reused.
const SERVER_URL_CACHE_TTL: Duration = Duration::from_secs(10 * 60);

pub struct HttpPlexPosterClient {
    client: reqwest::Client,
    plex_base_url: Url,
    /// Server address per machine id, with when it was looked up.
    servers: Mutex<HashMap<String, (Instant, Url)>>,
}

impl HttpPlexPosterClient {
    pub fn new() -> Self {
        Self::with_plex_base_url(Url::parse(PLEX_BASE_URL).expect("valid Plex base URL"))
    }

    fn with_plex_base_url(plex_base_url: Url) -> Self {
        Self {
            client: generic_reqwest_client(),
            plex_base_url,
            servers: Mutex::new(HashMap::new()),
        }
    }

    /// The selected server's address: looked up on plex.tv by machine id,
    /// or the connection's `base_url` when no server is selected.
    async fn server(&self, connection: &MediaServerConnection) -> AppResult<Url> {
        let Some(machine_id) = connection
            .machine_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
        else {
            return media_server_url(&connection.base_url).map_err(|_| {
                AppError::Validation("the Plex connection has an invalid server URL".into())
            });
        };
        if let Ok(servers) = self.servers.lock()
            && let Some((at, url)) = servers.get(machine_id)
            && at.elapsed() < SERVER_URL_CACHE_TTL
        {
            return Ok(url.clone());
        }
        let resources = self
            .plex_base_url
            .join("api/resources?includeHttps=1")
            .map_err(|_| AppError::Repository("invalid Plex resources URL".into()))?;
        let response = self
            .client
            .get(resources)
            .header("Accept", "application/xml")
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("server lookup", error))?;
        if !response.status().is_success() {
            return Err(bad_status("server lookup", response.status()));
        }
        let xml = response
            .text()
            .await
            .map_err(|error| request_failed("server lookup", error))?;
        let url = plex_server_url(&xml, machine_id)?
            .ok_or_else(|| {
                AppError::Repository("the selected Plex server has no reachable address".into())
            })
            .and_then(|uri| media_server_url(&uri))?;
        if let Ok(mut servers) = self.servers.lock() {
            servers.insert(machine_id.to_string(), (Instant::now(), url.clone()));
        }
        Ok(url)
    }

    /// `path` resolved against the selected server, keeping any base path.
    async fn server_url(&self, connection: &MediaServerConnection, path: &str) -> AppResult<Url> {
        self.server(connection)
            .await?
            .join(path.trim_start_matches('/'))
            .map_err(|_| AppError::Validation("invalid Plex request path".into()))
    }
}

impl Default for HttpPlexPosterClient {
    fn default() -> Self {
        Self::new()
    }
}

fn token(connection: &MediaServerConnection) -> AppResult<&str> {
    connection
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| AppError::Validation("the Plex connection has no stored token".into()))
}

fn request_failed(action: &str, error: reqwest::Error) -> AppError {
    let reason = if error.is_timeout() {
        "timed out"
    } else if error.is_connect() {
        "could not connect"
    } else {
        "request failed"
    };
    AppError::Repository(format!("Plex {action}: {reason}"))
}

fn bad_status(action: &str, status: StatusCode) -> AppError {
    if status == StatusCode::UNSUPPORTED_MEDIA_TYPE {
        return AppError::validation_refused(
            reasons::PUSH_FORMAT_UNSUPPORTED,
            format!("Plex does not take this image format for a {action}"),
        );
    }
    AppError::Repository(format!(
        "Plex {action} failed with status {}",
        status.as_u16()
    ))
}

/// What an upload through [`HttpPlexPosterClient::upload_and_show`] did.
enum PlexUpload {
    /// The item shows the upload; this is the item as read after it.
    Shown(PlexPosterItem),
    /// Plex kept the earlier image, and the upload was selected explicitly.
    /// The item's new `thumb` has not been read.
    Selected,
    NotFound,
    /// Plex refused the image as too large (HTTP 413).
    TooLarge,
}

/// How Plex names an uploaded poster in an item's poster list.
const UPLOAD_POSTER_PREFIX: &str = "upload://posters/";

/// The id Plex files an uploaded poster under: the SHA-1 of its bytes, in
/// lowercase hex.
fn plex_upload_id(image: &[u8]) -> String {
    use std::fmt::Write as _;
    let digest = aws_lc_rs::digest::digest(&aws_lc_rs::digest::SHA1_FOR_LEGACY_USE_ONLY, image);
    digest
        .as_ref()
        .iter()
        .fold(String::with_capacity(40), |mut hex, byte| {
            let _ = write!(hex, "{byte:02x}");
            hex
        })
}

/// The entries of an item's poster list, which Plex sends as `Metadata` or
/// `Photo`.
fn poster_entries(list: &Value) -> impl Iterator<Item = &Value> {
    let container = list.get("MediaContainer");
    container
        .and_then(|container| container.get("Metadata"))
        .or_else(|| container.and_then(|container| container.get("Photo")))
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
}

/// The upload id of a poster list entry: from its `ratingKey`, else its
/// `key`, else the `url` parameter of its `key`. `None` for an entry that is
/// not an upload.
fn uploaded_poster_id(entry: &Value) -> Option<String> {
    let field = |name: &str| entry.get(name).and_then(Value::as_str).unwrap_or_default();
    for text in [field("ratingKey"), field("key")] {
        if let Some(id) = text.strip_prefix(UPLOAD_POSTER_PREFIX) {
            return Some(id.to_string());
        }
    }
    let (_, query) = field("key").split_once('?')?;
    url::form_urlencoded::parse(query.as_bytes())
        .find(|(name, _)| name == "url")
        .and_then(|(_, value)| value.strip_prefix(UPLOAD_POSTER_PREFIX).map(str::to_string))
}

/// Whether the item's `Field` list marks `name` locked. Plex lists only the
/// locked fields, as `{"name": "thumb", "locked": true}`.
fn field_locked(metadata: &Value, name: &str) -> bool {
    metadata
        .get("Field")
        .and_then(Value::as_array)
        .is_some_and(|fields| {
            fields.iter().any(|field| {
                field.get("name").and_then(Value::as_str) == Some(name)
                    && match field.get("locked") {
                        Some(Value::Bool(locked)) => *locked,
                        Some(Value::Number(number)) => number.as_i64() == Some(1),
                        Some(Value::String(text)) => text == "1" || text == "true",
                        _ => false,
                    }
            })
        })
}

fn json_string(value: Option<&Value>) -> Option<String> {
    match value? {
        Value::String(text) if !text.is_empty() => Some(text.clone()),
        Value::Number(number) => Some(number.to_string()),
        _ => None,
    }
}

#[async_trait]
impl PosterOverlayPlexClient for HttpPlexPosterClient {
    async fn item(
        &self,
        connection: &MediaServerConnection,
        rating_key: &str,
    ) -> AppResult<Option<PlexPosterItem>> {
        let url = self
            .server_url(connection, &format!("library/metadata/{rating_key}"))
            .await?;
        let response = self
            .client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("item read", error))?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(bad_status("item read", response.status()));
        }
        let body = response
            .json::<Value>()
            .await
            .map_err(|_| AppError::Repository("Plex item read returned unreadable JSON".into()))?;
        let Some(metadata) = body
            .get("MediaContainer")
            .and_then(|container| container.get("Metadata"))
            .and_then(Value::as_array)
            .and_then(|items| items.first())
        else {
            return Ok(None);
        };
        let item_type = json_string(metadata.get("type")).unwrap_or_default();
        let section_id = json_string(metadata.get("librarySectionID")).unwrap_or_default();
        Ok(Some(PlexPosterItem {
            rating_key: json_string(metadata.get("ratingKey"))
                .unwrap_or_else(|| rating_key.to_string()),
            item_type,
            section_id,
            thumb: json_string(metadata.get("thumb")),
            thumb_locked: field_locked(metadata, "thumb"),
        }))
    }

    async fn find_movie_versions(
        &self,
        connection: &MediaServerConnection,
        title: &str,
        tmdb_id: &str,
    ) -> AppResult<Vec<PlexMovieVersion>> {
        // Plex filters only on its own plex:// guid, so search by title and
        // confirm each hit by the TMDB id among its external ids.
        let mut url = self.server_url(connection, "library/all").await?;
        url.query_pairs_mut()
            .append_pair("type", "1")
            .append_pair("title", title)
            .append_pair("includeGuids", "1");
        let response = self
            .client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("version search", error))?;
        if !response.status().is_success() {
            return Err(bad_status("version search", response.status()));
        }
        let body = response.json::<Value>().await.map_err(|_| {
            AppError::Repository("Plex version search returned unreadable JSON".into())
        })?;
        let wanted = format!("tmdb://{}", tmdb_id.trim());
        let items = body
            .get("MediaContainer")
            .and_then(|container| container.get("Metadata"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        Ok(items
            .iter()
            .filter(|item| json_string(item.get("type")).as_deref() == Some("movie"))
            .filter(|item| {
                item.get("Guid")
                    .and_then(Value::as_array)
                    .is_some_and(|guids| {
                        guids
                            .iter()
                            .any(|guid| json_string(guid.get("id")).as_deref() == Some(&wanted))
                    })
            })
            .filter_map(|item| {
                let rating_key = json_string(item.get("ratingKey"))?;
                let files = item
                    .get("Media")
                    .and_then(Value::as_array)
                    .into_iter()
                    .flatten()
                    .flat_map(|media| {
                        media
                            .get("Part")
                            .and_then(Value::as_array)
                            .cloned()
                            .unwrap_or_default()
                    })
                    .filter_map(|part| json_string(part.get("file")))
                    .collect();
                Some(PlexMovieVersion {
                    item: PlexPosterItem {
                        rating_key,
                        item_type: "movie".into(),
                        section_id: json_string(item.get("librarySectionID")).unwrap_or_default(),
                        thumb: json_string(item.get("thumb")),
                        thumb_locked: field_locked(item, "thumb"),
                    },
                    edition_title: json_string(item.get("editionTitle")),
                    files,
                })
            })
            .collect())
    }

    async fn current_poster(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
    ) -> AppResult<Option<Vec<u8>>> {
        let Some(thumb) = item.thumb.as_deref() else {
            return Ok(None);
        };
        // Only the server's own image paths are followed.
        if !thumb.starts_with("/library/") {
            return Ok(None);
        }
        let response = self
            .client
            .get(self.server_url(connection, thumb).await?)
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("poster read", error))?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(None);
        }
        if !response.status().is_success() {
            return Err(bad_status("poster read", response.status()));
        }
        let bytes = scryer_outbound_http::read_body_bounded(response, MAX_SERVER_IMAGE_BYTES)
            .await
            .map_err(|error| match error {
                scryer_outbound_http::BoundedBodyError::TooLarge { limit } => {
                    AppError::Repository(format!(
                        "Plex poster read: the image is larger than {} MiB",
                        limit / (1024 * 1024)
                    ))
                }
                scryer_outbound_http::BoundedBodyError::Read(error) => {
                    request_failed("poster read", error)
                }
            })?;
        Ok(Some(bytes))
    }

    async fn upload_poster(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<PlexPosterUpload> {
        Ok(
            match self
                .upload_and_show(connection, item, image, "poster upload")
                .await?
            {
                PlexUpload::Shown(shown) => PlexPosterUpload::Shown(shown),
                // The select changed the thumb; read it once.
                PlexUpload::Selected => match self.item(connection, &item.rating_key).await? {
                    Some(shown) => PlexPosterUpload::Shown(shown),
                    None => PlexPosterUpload::NotFound,
                },
                PlexUpload::NotFound => PlexPosterUpload::NotFound,
                PlexUpload::TooLarge => PlexPosterUpload::TooLarge,
            },
        )
    }

    async fn read_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item: &PlexPosterItem,
    ) -> AppResult<ItemArtworkRead> {
        Self::read_item_artwork(self, connection, kind, item).await
    }

    async fn upload_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        Self::upload_item_artwork(self, connection, kind, item, image).await
    }

    async fn maintenance_window(
        &self,
        connection: &MediaServerConnection,
    ) -> AppResult<Option<PlexMaintenanceWindow>> {
        let response = self
            .client
            .get(self.server_url(connection, ":/prefs").await?)
            .header("Accept", "application/json")
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("settings read", error))?;
        if !response.status().is_success() {
            return Err(bad_status("settings read", response.status()));
        }
        let body = response.json::<Value>().await.map_err(|_| {
            AppError::Repository("Plex settings read returned unreadable JSON".into())
        })?;
        let settings = body
            .get("MediaContainer")
            .and_then(|container| container.get("Setting"))
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default();
        let hour = |id: &str| -> Option<u32> {
            settings
                .iter()
                .find(|setting| setting.get("id").and_then(Value::as_str) == Some(id))
                .and_then(|setting| json_string(setting.get("value")))
                .and_then(|value| value.trim().parse::<u32>().ok())
                .filter(|hour| *hour < 24)
        };
        Ok(match (hour("ButlerStartHour"), hour("ButlerEndHour")) {
            (Some(start_hour), Some(end_hour)) => Some(PlexMaintenanceWindow {
                start_hour,
                end_hour,
            }),
            _ => None,
        })
    }

    async fn set_poster_locked(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
        locked: bool,
    ) -> AppResult<()> {
        // Plex's metadata type numbers; seasons and episodes are edited
        // through their show's section like shows are.
        let item_type = match item.item_type.as_str() {
            "movie" => "1",
            "show" => "2",
            "season" => "3",
            "episode" => "4",
            "collection" => "18",
            other => {
                return Err(AppError::Validation(format!(
                    "Plex items of type \"{other}\" have no lockable poster here"
                )));
            }
        };
        if item.section_id.is_empty() {
            return Err(AppError::Validation(
                "the Plex item has no library section".into(),
            ));
        }
        let mut url = self
            .server_url(
                connection,
                &format!("library/sections/{}/all", item.section_id),
            )
            .await?;
        url.query_pairs_mut()
            .append_pair("type", item_type)
            .append_pair("id", &item.rating_key)
            .append_pair("thumb.locked", if locked { "1" } else { "0" });
        let response = self
            .client
            .put(url)
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("poster lock", error))?;
        if !response.status().is_success() {
            return Err(bad_status("poster lock", response.status()));
        }
        Ok(())
    }

    async fn add_item_collections(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
        names: &[String],
    ) -> AppResult<()> {
        if names.is_empty() {
            return Ok(());
        }
        let mut url = self.item_edit_url(connection, item).await?;
        {
            let mut query = url.query_pairs_mut();
            for (index, name) in names.iter().enumerate() {
                query.append_pair(&format!("collection[{index}].tag.tag"), name);
            }
            query.append_pair("collection.locked", "1");
        }
        self.send_edit(connection, url, "collection update").await
    }

    async fn remove_item_collections(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
        names: &[String],
    ) -> AppResult<()> {
        if names.is_empty() {
            return Ok(());
        }
        // Plex splits a removal on commas, so a name holding one would also
        // take the item out of other collections.
        if names.iter().any(|name| name.contains(',')) {
            return Err(AppError::Validation(
                "a collection name with a comma cannot be removed safely".into(),
            ));
        }
        let mut url = self.item_edit_url(connection, item).await?;
        url.query_pairs_mut()
            .append_pair("collection[].tag.tag-", &names.join(","))
            .append_pair("collection.locked", "1");
        self.send_edit(connection, url, "collection update").await
    }

    async fn find_collections(
        &self,
        connection: &MediaServerConnection,
        name: &str,
    ) -> AppResult<Vec<PlexCollectionRef>> {
        let sections = self
            .get_json(
                connection,
                self.server_url(connection, "library/sections").await?,
                "section list",
            )
            .await?;
        let section_ids = sections
            .get("MediaContainer")
            .and_then(|container| container.get("Directory"))
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter(|section| {
                matches!(
                    section.get("type").and_then(Value::as_str),
                    Some("movie" | "show")
                )
            })
            .filter_map(|section| json_string(section.get("key")))
            .collect::<Vec<_>>();
        let mut found = Vec::new();
        for section_id in section_ids {
            let mut url = self
                .server_url(
                    connection,
                    &format!("library/sections/{section_id}/collections"),
                )
                .await?;
            url.query_pairs_mut().append_pair("title", name);
            let body = self.get_json(connection, url, "collection search").await?;
            let matches = body
                .get("MediaContainer")
                .and_then(|container| container.get("Metadata"))
                .and_then(Value::as_array)
                .into_iter()
                .flatten()
                // Plex's title filter matches parts of titles too.
                .filter(|collection| collection.get("title").and_then(Value::as_str) == Some(name))
                .filter_map(|collection| json_string(collection.get("ratingKey")));
            for rating_key in matches {
                found.push(PlexCollectionRef {
                    section_id: section_id.clone(),
                    rating_key,
                });
            }
        }
        Ok(found)
    }

    async fn set_collection_sort_title(
        &self,
        connection: &MediaServerConnection,
        collection: &PlexCollectionRef,
        sort_title: &str,
    ) -> AppResult<()> {
        let mut url = self
            .server_url(
                connection,
                &format!("library/sections/{}/all", collection.section_id),
            )
            .await?;
        url.query_pairs_mut()
            .append_pair("type", "18")
            .append_pair("id", &collection.rating_key)
            .append_pair("titleSort.value", sort_title)
            .append_pair("titleSort.locked", "1");
        self.send_edit(connection, url, "collection sort title")
            .await
    }
}

/// Season posters and episode title cards. Plex keeps both as the item's
/// `thumb` and takes them through the same `posters` upload as titles; the
/// poster lock is [`PosterOverlayPlexClient::set_poster_locked`].
impl HttpPlexPosterClient {
    /// The image `item` shows, with its `thumb` as the tag. `item` is what
    /// [`PosterOverlayPlexClient::item`] read for the season or episode's
    /// rating key, so this is one request. An item of another type is
    /// `Missing`: the rating key no longer names that season or episode.
    pub async fn read_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item: &PlexPosterItem,
    ) -> AppResult<ItemArtworkRead> {
        if item.item_type != kind.as_str() {
            return Ok(ItemArtworkRead::Missing);
        }
        let Some(thumb) = item
            .thumb
            .as_deref()
            .filter(|thumb| thumb.starts_with("/library/"))
        else {
            return Ok(ItemArtworkRead::Missing);
        };
        let response = self
            .client
            .get(self.server_url(connection, thumb).await?)
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed("image read", error))?;
        if response.status() == StatusCode::NOT_FOUND {
            return Ok(ItemArtworkRead::Missing);
        }
        if !response.status().is_success() {
            return Err(bad_status("image read", response.status()));
        }
        Ok(ItemArtworkRead::Found(ItemArtwork {
            bytes: read_image_body("Plex", response).await?,
            tag: Some(thumb.to_string()),
        }))
    }

    /// Upload `image` as the season's poster or the episode's title card
    /// and make sure the item shows it. The tag is the item's `thumb` read
    /// back after the upload. `item` is the item as read before the upload:
    /// its `thumb` is what a changed `thumb` is compared with.
    pub async fn upload_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item: &PlexPosterItem,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        if item.item_type != kind.as_str() {
            return Ok(ItemArtworkUpload::NotFound);
        }
        let shown = match self
            .upload_and_show(connection, item, image, "image upload")
            .await?
        {
            PlexUpload::Shown(shown) => shown,
            PlexUpload::Selected => match self.item(connection, &item.rating_key).await? {
                Some(shown) => shown,
                None => return Ok(ItemArtworkUpload::NotFound),
            },
            PlexUpload::NotFound => return Ok(ItemArtworkUpload::NotFound),
            PlexUpload::TooLarge => return Ok(ItemArtworkUpload::TooLarge),
        };
        Ok(ItemArtworkUpload::Stored {
            tag: shown.thumb,
            locked: shown.thumb_locked,
        })
    }

    /// Put back the image read before the first overlay: its bytes are
    /// uploaded unchanged.
    pub async fn restore_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        item: &PlexPosterItem,
        original: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        self.upload_item_artwork(connection, kind, item, original)
            .await
    }

    /// Upload `image` to `item` and confirm the item shows it. One upload and
    /// one item read when Plex shows the upload; when the item's `thumb` is
    /// unchanged, one read of its poster list and, unless the upload is
    /// already the selected entry, one select. No call is repeated.
    async fn upload_and_show(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
        image: Vec<u8>,
        action: &str,
    ) -> AppResult<PlexUpload> {
        let content_type = image_content_type(&image).unwrap_or("image/jpeg");
        // The id is taken before the bytes move into the request, off the
        // async runtime since an image may be several MB.
        let (image, upload_id) = tokio::task::spawn_blocking(move || {
            let id = plex_upload_id(&image);
            (image, id)
        })
        .await
        .map_err(|_| AppError::Repository(format!("Plex {action}: hashing the image failed")))?;
        let url = self
            .server_url(
                connection,
                &format!("library/metadata/{}/posters", item.rating_key),
            )
            .await?;
        let response = self
            .client
            .post(url)
            .header("X-Plex-Token", token(connection)?)
            .header("Content-Type", content_type)
            .body(image)
            .send()
            .await
            .map_err(|error| request_failed(action, error))?;
        match response.status() {
            StatusCode::NOT_FOUND => return Ok(PlexUpload::NotFound),
            StatusCode::PAYLOAD_TOO_LARGE => return Ok(PlexUpload::TooLarge),
            status if !status.is_success() => return Err(bad_status(action, status)),
            _ => {}
        }
        let Some(shown) = self.item(connection, &item.rating_key).await? else {
            return Ok(PlexUpload::NotFound);
        };
        if shown.thumb.is_some() && shown.thumb != item.thumb {
            return Ok(PlexUpload::Shown(shown));
        }
        // The thumb did not change: Plex kept the earlier image selected, or
        // the upload was the image already shown.
        let posters = self
            .get_json(
                connection,
                self.server_url(
                    connection,
                    &format!("library/metadata/{}/posters", item.rating_key),
                )
                .await?,
                "poster list",
            )
            .await?;
        let entry = poster_entries(&posters)
            .find(|entry| uploaded_poster_id(entry).as_deref() == Some(upload_id.as_str()))
            .ok_or_else(|| {
                AppError::Repository(format!(
                    "Plex {action}: the item still shows its earlier image and its poster list has no entry for the upload"
                ))
            })?;
        if entry.get("selected").and_then(Value::as_bool) == Some(true) {
            return Ok(PlexUpload::Shown(shown));
        }
        let mut select = self
            .server_url(
                connection,
                &format!("library/metadata/{}/poster", item.rating_key),
            )
            .await?;
        select
            .query_pairs_mut()
            .append_pair("url", &format!("{UPLOAD_POSTER_PREFIX}{upload_id}"));
        self.send_edit(connection, select, "poster select").await?;
        Ok(PlexUpload::Selected)
    }

    /// The section edit URL for one movie or show, with its type and id.
    async fn item_edit_url(
        &self,
        connection: &MediaServerConnection,
        item: &PlexPosterItem,
    ) -> AppResult<Url> {
        let item_type = match item.item_type.as_str() {
            "movie" => "1",
            "show" => "2",
            other => {
                return Err(AppError::Validation(format!(
                    "Plex items of type \"{other}\" cannot be edited here"
                )));
            }
        };
        if item.section_id.is_empty() {
            return Err(AppError::Validation(
                "the Plex item has no library section".into(),
            ));
        }
        let mut url = self
            .server_url(
                connection,
                &format!("library/sections/{}/all", item.section_id),
            )
            .await?;
        url.query_pairs_mut()
            .append_pair("type", item_type)
            .append_pair("id", &item.rating_key);
        Ok(url)
    }

    async fn get_json(
        &self,
        connection: &MediaServerConnection,
        url: Url,
        action: &str,
    ) -> AppResult<Value> {
        let response = self
            .client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed(action, error))?;
        if !response.status().is_success() {
            return Err(bad_status(action, response.status()));
        }
        response
            .json::<Value>()
            .await
            .map_err(|_| AppError::Repository(format!("Plex {action} returned unreadable JSON")))
    }

    async fn send_edit(
        &self,
        connection: &MediaServerConnection,
        url: Url,
        action: &str,
    ) -> AppResult<()> {
        let response = self
            .client
            .put(url)
            .header("X-Plex-Token", token(connection)?)
            .send()
            .await
            .map_err(|error| request_failed(action, error))?;
        if !response.status().is_success() {
            return Err(bad_status(action, response.status()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::Utc;
    use scryer_domain::{AppPermissionMask, MediaServerProvider};
    use serde_json::json;
    use wiremock::matchers::{body_bytes, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn connection(base_url: &str) -> MediaServerConnection {
        MediaServerConnection {
            id: "plex-1".into(),
            provider: MediaServerProvider::Plex,
            display_name: "Plex".into(),
            base_url: base_url.into(),
            external_url: None,
            enabled: true,
            login_enabled: false,
            linking_enabled: false,
            auto_add_enabled: false,
            default_app_permissions: AppPermissionMask::default(),
            default_library_grants: Vec::new(),
            // No selected server: requests go to `base_url`.
            machine_id: None,
            api_key: Some("plex-token".into()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }
    }

    fn movie() -> PlexPosterItem {
        PlexPosterItem {
            rating_key: "42".into(),
            item_type: "movie".into(),
            section_id: "3".into(),
            thumb: Some("/library/metadata/42/thumb/1700".into()),
            thumb_locked: false,
        }
    }

    /// The item read back after an upload, showing `thumb`; it answers
    /// `times` reads.
    async fn item_shows(server: &MockServer, item: &PlexPosterItem, thumb: &str, times: u64) {
        Mock::given(method("GET"))
            .and(path(format!("/library/metadata/{}", item.rating_key)))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [{
                    "ratingKey": item.rating_key, "type": item.item_type,
                    "librarySectionID": item.section_id, "thumb": thumb
                }]}
            })))
            .up_to_n_times(times)
            .expect(times)
            .mount(server)
            .await;
    }

    /// The poster list and the select call, which an upload the item shows
    /// must never touch.
    async fn refuse_poster_select(server: &MockServer, item: &PlexPosterItem) {
        Mock::given(method("GET"))
            .and(path(format!(
                "/library/metadata/{}/posters",
                item.rating_key
            )))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(server)
            .await;
        Mock::given(method("PUT"))
            .and(path(format!(
                "/library/metadata/{}/poster",
                item.rating_key
            )))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn reads_an_item_with_its_section_and_poster() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/42"))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [{
                    "ratingKey": "42", "type": "movie", "librarySectionID": 3,
                    "thumb": "/library/metadata/42/thumb/1700"
                }]}
            })))
            .mount(&server)
            .await;
        let item = HttpPlexPosterClient::new()
            .item(&connection(&server.uri()), "42")
            .await
            .unwrap();
        assert_eq!(item, Some(movie()));
    }

    #[tokio::test]
    async fn an_upload_reports_the_poster_lock_the_read_back_shows() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/library/metadata/501/posters"))
            .respond_with(ResponseTemplate::new(200))
            .expect(2)
            .mount(&server)
            .await;
        // Plex lists only locked fields; the second read back lists none.
        Mock::given(method("GET"))
            .and(path("/library/metadata/501"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [{
                    "ratingKey": "501", "type": "season", "librarySectionID": 7,
                    "thumb": "/library/metadata/501/thumb/1801",
                    "Field": [{"locked": true, "name": "title"}, {"locked": true, "name": "thumb"}]
                }]}
            })))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/501"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [{
                    "ratingKey": "501", "type": "season", "librarySectionID": 7,
                    "thumb": "/library/metadata/501/thumb/1802",
                    "Field": [{"locked": true, "name": "title"}]
                }]}
            })))
            .expect(1)
            .mount(&server)
            .await;
        refuse_poster_select(&server, &season()).await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        let item = season();
        let upload = || {
            client.upload_item_artwork(&connection, ItemArtworkKind::Season, &item, JPEG.to_vec())
        };
        assert_eq!(
            upload().await.unwrap(),
            ItemArtworkUpload::Stored {
                tag: Some("/library/metadata/501/thumb/1801".into()),
                locked: true,
            }
        );
        assert_eq!(
            upload().await.unwrap(),
            ItemArtworkUpload::Stored {
                tag: Some("/library/metadata/501/thumb/1802".into()),
                locked: false,
            }
        );
    }

    #[tokio::test]
    async fn a_missing_item_is_none_and_other_failures_are_errors() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/404"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/401"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        assert_eq!(client.item(&connection, "404").await.unwrap(), None);
        let error = client.item(&connection, "401").await.unwrap_err();
        assert!(error.to_string().contains("401"), "{error}");
        assert!(
            !error.to_string().contains("plex-token"),
            "errors never carry the token"
        );
    }

    #[tokio::test]
    async fn uploads_the_poster_then_locks_and_unlocks_it() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/library/metadata/42/posters"))
            .and(header("x-plex-token", "plex-token"))
            .and(header("content-type", "image/webp"))
            .and(body_bytes(b"RIFF\0\0\0\0WEBPVP8L".to_vec()))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        // The item shows the upload: one read back, no poster list, no select.
        item_shows(&server, &movie(), "/library/metadata/42/thumb/1701", 1).await;
        refuse_poster_select(&server, &movie()).await;
        for locked in ["1", "0"] {
            Mock::given(method("PUT"))
                .and(path("/library/sections/3/all"))
                .and(query_param("type", "1"))
                .and(query_param("id", "42"))
                .and(query_param("thumb.locked", locked))
                .respond_with(ResponseTemplate::new(200))
                .expect(1)
                .mount(&server)
                .await;
        }
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        client
            .upload_poster(&connection, &movie(), b"RIFF\0\0\0\0WEBPVP8L".to_vec())
            .await
            .unwrap();
        client
            .set_poster_locked(&connection, &movie(), true)
            .await
            .unwrap();
        client
            .set_poster_locked(&connection, &movie(), false)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn an_unsupported_image_type_is_a_coded_refusal() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/library/metadata/42/posters"))
            .respond_with(ResponseTemplate::new(415))
            .expect(1)
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let error = client
            .upload_poster(&connection(&server.uri()), &movie(), vec![0xFF, 0xD8, 0xFF])
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(reasons::PUSH_FORMAT_UNSUPPORTED)
        );
    }

    #[tokio::test]
    async fn reads_the_selected_poster_only_from_server_paths() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/42/thumb/1700"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![9, 9]))
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        assert_eq!(
            client.current_poster(&connection, &movie()).await.unwrap(),
            Some(vec![9, 9])
        );
        let elsewhere = PlexPosterItem {
            thumb: Some("https://example.com/poster.jpg".into()),
            ..movie()
        };
        assert_eq!(
            client
                .current_poster(&connection, &elsewhere)
                .await
                .unwrap(),
            None
        );
    }

    const JPEG: &[u8] = b"\xff\xd8\xff\xe0 synthetic still";

    fn season() -> PlexPosterItem {
        PlexPosterItem {
            rating_key: "501".into(),
            item_type: "season".into(),
            section_id: "7".into(),
            thumb: Some("/library/metadata/501/thumb/1800".into()),
            thumb_locked: false,
        }
    }

    fn episode() -> PlexPosterItem {
        PlexPosterItem {
            rating_key: "601".into(),
            item_type: "episode".into(),
            section_id: "7".into(),
            thumb: Some("/library/metadata/601/thumb/1900".into()),
            thumb_locked: false,
        }
    }

    /// Title-type edits in the show section must never be sent for a season
    /// or an episode.
    async fn refuse_title_edits(server: &MockServer) {
        for title_type in ["1", "2"] {
            Mock::given(method("PUT"))
                .and(path("/library/sections/7/all"))
                .and(query_param("type", title_type))
                .respond_with(ResponseTemplate::new(200))
                .expect(0)
                .mount(server)
                .await;
        }
    }

    #[tokio::test]
    async fn season_and_episode_images_are_read_uploaded_restored_and_locked() {
        let server = MockServer::start().await;
        refuse_title_edits(&server).await;
        for (item, lock_type) in [(season(), "3"), (episode(), "4")] {
            let thumb = item.thumb.clone().unwrap();
            // Read back after the overlay upload, then after the restore.
            item_shows(&server, &item, &format!("{thumb}1"), 1).await;
            item_shows(&server, &item, &format!("{thumb}2"), 1).await;
            refuse_poster_select(&server, &item).await;
            Mock::given(method("GET"))
                .and(path(thumb.as_str()))
                .and(header("x-plex-token", "plex-token"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(JPEG.to_vec()))
                .expect(1)
                .mount(&server)
                .await;
            // One overlay upload, then the restore of the original bytes.
            Mock::given(method("POST"))
                .and(path(format!(
                    "/library/metadata/{}/posters",
                    item.rating_key
                )))
                .and(header("content-type", "image/webp"))
                .and(body_bytes(b"RIFF\0\0\0\0WEBPVP8L".to_vec()))
                .respond_with(ResponseTemplate::new(200))
                .expect(1)
                .mount(&server)
                .await;
            Mock::given(method("POST"))
                .and(path(format!(
                    "/library/metadata/{}/posters",
                    item.rating_key
                )))
                .and(header("content-type", "image/jpeg"))
                .and(body_bytes(JPEG.to_vec()))
                .respond_with(ResponseTemplate::new(200))
                .expect(1)
                .mount(&server)
                .await;
            for locked in ["1", "0"] {
                Mock::given(method("PUT"))
                    .and(path("/library/sections/7/all"))
                    .and(query_param("type", lock_type))
                    .and(query_param("id", item.rating_key.as_str()))
                    .and(query_param("thumb.locked", locked))
                    .respond_with(ResponseTemplate::new(200))
                    .expect(1)
                    .mount(&server)
                    .await;
            }
        }

        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        for (kind, item) in [
            (ItemArtworkKind::Season, season()),
            (ItemArtworkKind::Episode, episode()),
        ] {
            let read = client
                .read_item_artwork(&connection, kind, &item)
                .await
                .unwrap();
            let ItemArtworkRead::Found(original) = read else {
                panic!("expected the {kind:?} image, got {read:?}");
            };
            assert_eq!(original.bytes, JPEG);
            assert_eq!(original.tag, item.thumb);
            let thumb = item.thumb.clone().unwrap();
            assert_eq!(
                client
                    .upload_item_artwork(&connection, kind, &item, b"RIFF\0\0\0\0WEBPVP8L".to_vec())
                    .await
                    .unwrap(),
                ItemArtworkUpload::Stored {
                    tag: Some(format!("{thumb}1")),
                    locked: false,
                }
            );
            client
                .set_poster_locked(&connection, &item, true)
                .await
                .unwrap();
            // The restore starts from the item as the next pass reads it.
            let overlaid = PlexPosterItem {
                thumb: Some(format!("{thumb}1")),
                ..item.clone()
            };
            assert_eq!(
                client
                    .restore_item_artwork(&connection, kind, &overlaid, original.bytes)
                    .await
                    .unwrap(),
                ItemArtworkUpload::Stored {
                    tag: Some(format!("{thumb}2")),
                    locked: false,
                }
            );
            client
                .set_poster_locked(&connection, &item, false)
                .await
                .unwrap();
        }
    }

    #[tokio::test]
    async fn a_refused_season_image_type_is_a_coded_refusal() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/library/metadata/501/posters"))
            .respond_with(ResponseTemplate::new(415))
            .expect(1)
            .mount(&server)
            .await;
        let error = HttpPlexPosterClient::new()
            .upload_item_artwork(
                &connection(&server.uri()),
                ItemArtworkKind::Season,
                &season(),
                b"RIFF\0\0\0\0WEBPVP8L".to_vec(),
            )
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(reasons::PUSH_FORMAT_UNSUPPORTED)
        );
    }

    #[tokio::test]
    async fn a_gone_season_or_episode_is_missing_or_not_found() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/501/thumb/1800"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/library/metadata/501/posters"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        assert_eq!(
            client
                .read_item_artwork(&connection, ItemArtworkKind::Season, &season())
                .await
                .unwrap(),
            ItemArtworkRead::Missing
        );
        assert_eq!(
            client
                .upload_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    &season(),
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::NotFound
        );
        // A rating key that now names another type sends nothing.
        assert_eq!(
            client
                .read_item_artwork(&connection, ItemArtworkKind::Episode, &season())
                .await
                .unwrap(),
            ItemArtworkRead::Missing
        );
        assert_eq!(
            client
                .upload_item_artwork(
                    &connection,
                    ItemArtworkKind::Episode,
                    &movie(),
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::NotFound
        );
        let no_image = PlexPosterItem {
            thumb: None,
            ..season()
        };
        assert_eq!(
            client
                .read_item_artwork(&connection, ItemArtworkKind::Season, &no_image)
                .await
                .unwrap(),
            ItemArtworkRead::Missing
        );
    }

    #[tokio::test]
    async fn an_item_image_read_is_bounded_and_must_be_an_image() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/501/thumb/1800"))
            .respond_with(
                ResponseTemplate::new(200).set_body_bytes(vec![0xFF; MAX_SERVER_IMAGE_BYTES + 1]),
            )
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/601/thumb/1900"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<html>".to_vec()))
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        let error = client
            .read_item_artwork(&connection, ItemArtworkKind::Season, &season())
            .await
            .unwrap_err();
        assert!(error.to_string().contains("larger than"), "{error}");
        let error = client
            .read_item_artwork(&connection, ItemArtworkKind::Episode, &episode())
            .await
            .unwrap_err();
        assert!(error.to_string().contains("not a JPEG"), "{error}");
    }

    #[tokio::test]
    async fn reads_the_maintenance_hours_from_the_server_settings() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/:/prefs"))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Setting": [
                    {"id": "FriendlyName", "value": "Plex"},
                    {"id": "ButlerStartHour", "value": 3},
                    {"id": "ButlerEndHour", "value": "5"}
                ]}
            })))
            .mount(&server)
            .await;
        assert_eq!(
            HttpPlexPosterClient::new()
                .maintenance_window(&connection(&server.uri()))
                .await
                .unwrap(),
            Some(PlexMaintenanceWindow {
                start_hour: 3,
                end_hour: 5
            })
        );
    }

    #[tokio::test]
    async fn a_selected_server_is_found_through_plex_tv_not_base_url() {
        let plex_tv = MockServer::start().await;
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/resources"))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(ResponseTemplate::new(200).set_body_string(format!(
                r#"<MediaContainer><Device clientIdentifier="machine" provides="server"><Connection uri="{}"/></Device></MediaContainer>"#,
                server.uri()
            )))
            .expect(1)
            .mount(&plex_tv)
            .await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/42"))
            .respond_with(ResponseTemplate::new(404))
            .expect(2)
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::with_plex_base_url(Url::parse(&plex_tv.uri()).unwrap());
        // The stored base URL is unreachable; only the plex.tv address works.
        let connection = MediaServerConnection {
            machine_id: Some("machine".into()),
            ..connection("http://127.0.0.1:9")
        };
        assert_eq!(client.item(&connection, "42").await.unwrap(), None);
        // The address is reused rather than looked up again.
        assert_eq!(client.item(&connection, "42").await.unwrap(), None);
    }

    #[tokio::test]
    async fn finds_each_version_of_a_movie_by_title_and_tmdb_id() {
        let server = MockServer::start().await;
        let item = |key: &str, edition: &str, tmdb: &str, file: &str| {
            json!({
                "ratingKey": key, "type": "movie", "librarySectionID": 1,
                "editionTitle": edition, "thumb": format!("/library/metadata/{key}/thumb/1"),
                "Guid": [{"id": "imdb://tt0090605"}, {"id": format!("tmdb://{tmdb}")}],
                "Media": [{"Part": [{"file": file}]}]
            })
        };
        Mock::given(method("GET"))
            .and(path("/library/all"))
            .and(query_param("type", "1"))
            .and(query_param("title", "Aliens"))
            .and(query_param("includeGuids", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [
                    item("23485", "Special Edition", "679",
                         "/mnt/media/Movies/Aliens (1986)/Aliens - {edition-Special Edition} (1986).mp4"),
                    item("23486", "Theatrical Cut", "679",
                         "/mnt/media/Movies/Aliens (1986)/Aliens 1986 - {edition-Theatrical Cut}.mp4"),
                    // Same words in the title, a different movie.
                    item("23421", "Theatrical", "440",
                         "/mnt/media/Movies/Aliens vs Predator - Requiem (2007)/AVPR.mkv")
                ]}
            })))
            .mount(&server)
            .await;
        let versions = HttpPlexPosterClient::new()
            .find_movie_versions(&connection(&server.uri()), "Aliens", "679")
            .await
            .unwrap();
        assert_eq!(
            versions
                .iter()
                .map(|version| (
                    version.item.rating_key.as_str(),
                    version.edition_title.as_deref(),
                    version.item.section_id.as_str()
                ))
                .collect::<Vec<_>>(),
            vec![
                ("23485", Some("Special Edition"), "1"),
                ("23486", Some("Theatrical Cut"), "1")
            ]
        );
        assert!(versions[0].files[0].ends_with("{edition-Special Edition} (1986).mp4"));
    }

    #[tokio::test]
    async fn adds_and_removes_named_collections_on_an_item() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path("/library/sections/3/all"))
            .and(header("x-plex-token", "plex-token"))
            .and(query_param("type", "1"))
            .and(query_param("id", "42"))
            .and(query_param("collection[0].tag.tag", "IMDB Top 250 Movies"))
            .and(query_param("collection[1].tag.tag", "Oscar Winners"))
            .and(query_param("collection.locked", "1"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/library/sections/3/all"))
            .and(query_param("id", "42"))
            .and(query_param("collection[].tag.tag-", "Old Name"))
            .and(query_param("collection.locked", "1"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        client
            .add_item_collections(
                &connection,
                &movie(),
                &["IMDB Top 250 Movies".into(), "Oscar Winners".into()],
            )
            .await
            .unwrap();
        client
            .remove_item_collections(&connection, &movie(), &["Old Name".into()])
            .await
            .unwrap();
        let error = client
            .remove_item_collections(&connection, &movie(), &["A, B".into()])
            .await
            .unwrap_err();
        assert!(error.to_string().contains("comma"), "{error}");
    }

    #[tokio::test]
    async fn finds_collections_by_exact_title_and_sets_their_sort_title() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/sections"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Directory": [
                    {"key": "1", "type": "movie"},
                    {"key": "2", "type": "show"},
                    {"key": "3", "type": "artist"}
                ]}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/library/sections/1/collections"))
            .and(query_param("title", "IMDB Top 250 Movies"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [
                    {"ratingKey": "900", "title": "IMDB Top 250 Movies"},
                    {"ratingKey": "901", "title": "IMDB Top 250 Movies (Kometa)"}
                ]}
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/library/sections/2/collections"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"size": 0}
            })))
            .mount(&server)
            .await;
        Mock::given(method("PUT"))
            .and(path("/library/sections/1/all"))
            .and(query_param("type", "18"))
            .and(query_param("id", "900"))
            .and(query_param("titleSort.value", "!1010_IMDB Top 250 Movies"))
            .and(query_param("titleSort.locked", "1"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        let found = client
            .find_collections(&connection, "IMDB Top 250 Movies")
            .await
            .unwrap();
        assert_eq!(
            found,
            vec![PlexCollectionRef {
                section_id: "1".into(),
                rating_key: "900".into(),
            }]
        );
        client
            .set_collection_sort_title(&connection, &found[0], "!1010_IMDB Top 250 Movies")
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn uploads_and_locks_a_collection_poster() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/library/metadata/900/posters"))
            .and(body_bytes(vec![9, 9]))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        let shown = PlexPosterItem {
            rating_key: "900".into(),
            item_type: "collection".into(),
            section_id: "1".into(),
            thumb: None,
            thumb_locked: false,
        };
        item_shows(&server, &shown, "/library/metadata/900/thumb/1", 1).await;
        refuse_poster_select(&server, &shown).await;
        Mock::given(method("PUT"))
            .and(path("/library/sections/1/all"))
            .and(query_param("type", "18"))
            .and(query_param("id", "900"))
            .and(query_param("thumb.locked", "1"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        let collection = PlexPosterItem {
            rating_key: "900".into(),
            item_type: "collection".into(),
            section_id: "1".into(),
            thumb: None,
            thumb_locked: false,
        };
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        client
            .upload_poster(&connection, &collection, vec![9, 9])
            .await
            .unwrap();
        client
            .set_poster_locked(&connection, &collection, true)
            .await
            .unwrap();
    }

    #[test]
    fn the_upload_id_is_the_sha1_of_the_bytes_and_is_read_from_each_entry_form() {
        assert_eq!(
            plex_upload_id(b"abc"),
            "a9993e364706816aba3e25717850c26c9cd0d89d"
        );
        let id = |entry: Value| uploaded_poster_id(&entry);
        assert_eq!(
            id(json!({"ratingKey": "upload://posters/abc1", "key": "/x"})),
            Some("abc1".into())
        );
        assert_eq!(
            id(json!({"key": "upload://posters/abc2"})),
            Some("abc2".into())
        );
        assert_eq!(
            id(json!({
                "ratingKey": "metadata://posters/agent",
                "key": "/library/metadata/42/file?url=upload%3A%2F%2Fposters%2Fabc3"
            })),
            Some("abc3".into())
        );
        assert_eq!(
            id(
                json!({"ratingKey": "https://image.example.test/p.jpg", "key": "https://image.example.test/p.jpg"})
            ),
            None
        );
    }

    /// A poster list with an agent poster, another upload, and the upload of
    /// `ours`, selected or not.
    async fn poster_list(server: &MockServer, rating_key: &str, ours: &[u8], ours_selected: bool) {
        Mock::given(method("GET"))
            .and(path(format!("/library/metadata/{rating_key}/posters")))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {"Metadata": [
                    {"ratingKey": "metadata://posters/agent_1", "key": "/library/metadata/42/file?url=metadata%3A%2F%2Fposters%2Fagent_1", "selected": false},
                    {"ratingKey": "upload://posters/0000000000000000000000000000000000000000", "selected": !ours_selected},
                    {"key": format!("/library/metadata/{rating_key}/file?url=upload%3A%2F%2Fposters%2F{}", plex_upload_id(ours)), "selected": ours_selected}
                ]}
            })))
            .expect(1)
            .mount(server)
            .await;
    }

    #[tokio::test]
    async fn an_upload_plex_does_not_show_is_selected_from_the_poster_list() {
        let server = MockServer::start().await;
        refuse_title_edits(&server).await;
        // A title: the thumb is unchanged after the upload.
        Mock::given(method("POST"))
            .and(path("/library/metadata/42/posters"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        item_shows(&server, &movie(), movie().thumb.as_deref().unwrap(), 1).await;
        poster_list(&server, "42", JPEG, false).await;
        Mock::given(method("PUT"))
            .and(path("/library/metadata/42/poster"))
            .and(query_param(
                "url",
                format!("upload://posters/{}", plex_upload_id(JPEG)).as_str(),
            ))
            .and(header("x-plex-token", "plex-token"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        // A season restore: after the select, the new thumb is read once.
        Mock::given(method("POST"))
            .and(path("/library/metadata/501/posters"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        item_shows(&server, &season(), season().thumb.as_deref().unwrap(), 1).await;
        item_shows(&server, &season(), "/library/metadata/501/thumb/1802", 1).await;
        poster_list(&server, "501", JPEG, false).await;
        Mock::given(method("PUT"))
            .and(path("/library/metadata/501/poster"))
            .and(query_param(
                "url",
                format!("upload://posters/{}", plex_upload_id(JPEG)).as_str(),
            ))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;

        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        client
            .upload_poster(&connection, &movie(), JPEG.to_vec())
            .await
            .unwrap();
        assert_eq!(
            client
                .restore_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    &season(),
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::Stored {
                tag: Some("/library/metadata/501/thumb/1802".into()),
                locked: false,
            }
        );
    }

    #[tokio::test]
    async fn an_upload_already_selected_or_missing_from_the_list_is_not_selected() {
        let server = MockServer::start().await;
        // The image already shown was uploaded again: Plex lists it as the
        // selected entry, so nothing is selected.
        Mock::given(method("POST"))
            .and(path("/library/metadata/501/posters"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        item_shows(&server, &season(), season().thumb.as_deref().unwrap(), 1).await;
        poster_list(&server, "501", JPEG, true).await;
        // The list has no entry for this upload: nothing is guessed.
        Mock::given(method("POST"))
            .and(path("/library/metadata/42/posters"))
            .respond_with(ResponseTemplate::new(200))
            .expect(1)
            .mount(&server)
            .await;
        item_shows(&server, &movie(), movie().thumb.as_deref().unwrap(), 1).await;
        poster_list(&server, "42", b"other bytes", false).await;
        for rating_key in ["501", "42"] {
            Mock::given(method("PUT"))
                .and(path(format!("/library/metadata/{rating_key}/poster")))
                .respond_with(ResponseTemplate::new(200))
                .expect(0)
                .mount(&server)
                .await;
        }

        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        assert_eq!(
            client
                .upload_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    &season(),
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::Stored {
                tag: season().thumb,
                locked: false,
            }
        );
        let error = client
            .upload_poster(&connection, &movie(), JPEG.to_vec())
            .await
            .unwrap_err();
        assert!(
            error.to_string().contains("no entry for the upload"),
            "{error}"
        );
    }

    #[tokio::test]
    async fn an_image_plex_refuses_as_too_large_is_typed() {
        let server = MockServer::start().await;
        for rating_key in ["501", "42"] {
            Mock::given(method("POST"))
                .and(path(format!("/library/metadata/{rating_key}/posters")))
                .respond_with(ResponseTemplate::new(413))
                .expect(1)
                .mount(&server)
                .await;
        }
        refuse_poster_select(&server, &season()).await;
        let client = HttpPlexPosterClient::new();
        let connection = connection(&server.uri());
        assert_eq!(
            client
                .restore_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    &season(),
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::TooLarge
        );
        assert_eq!(
            client
                .upload_poster(&connection, &movie(), JPEG.to_vec())
                .await
                .unwrap(),
            PlexPosterUpload::TooLarge
        );
    }

    #[tokio::test]
    async fn a_server_under_a_base_path_keeps_it() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/plex/library/metadata/42"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        let connection = connection(&format!("{}/plex", server.uri()));
        assert_eq!(
            HttpPlexPosterClient::new()
                .item(&connection, "42")
                .await
                .unwrap(),
            None
        );
    }
}
