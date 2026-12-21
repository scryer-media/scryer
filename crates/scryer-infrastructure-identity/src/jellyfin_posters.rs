//! Poster reads and uploads on Jellyfin and Emby connections, and on the Silo
//! servers among the Jellyfin connections.
//!
//! Items are found through the catalog match the media-server sync already
//! keeps, so nothing here reads a whole library. A poster is stored with
//! `POST /Items/{id}/Images/Primary` (a base64 body), which Jellyfin and Emby
//! both accept, and the item's primary image tag tells a later pass whether
//! the poster was changed on the server: each stored image gets a new tag.
//!
//! A Jellyfin connection detected as Silo is reached through Silo's native
//! v2 API at the connection's Silo address, since Silo's Jellyfin-compatible
//! listener cannot receive images. The connection's API key is sent as a
//! bearer token. Silo's catalog reads are profile scoped: even an API key must
//! name a household profile in `X-Profile-Id`, or Silo answers 422, so the
//! client reads the key's profiles once per server and uses the household
//! parent.
//!
//! Keys travel in headers, never in a URL, and errors carry statuses only.
//! Nothing here deletes anything on a server.

use std::collections::{HashMap, HashSet};
use std::sync::Mutex;
use std::time::Duration;

use async_trait::async_trait;
use base64::Engine as _;
use reqwest::StatusCode;
pub use scryer_application::overlays::silo_season_content_id;
use scryer_application::overlays::{self, PosterOverlayJellyfinClient, reasons};
use scryer_application::{AppError, AppResult, ImageFormat};
use scryer_domain::{MediaServerConnection, MediaServerProvider};
use scryer_outbound_http::generic_reqwest_client;
use scryer_outbound_http::lenient_object;
use scryer_outbound_http::lenient::{List, Object, Text};
use serde::Deserialize;
use url::Url;

use crate::emby::client_authorization;
use crate::jellyfin::JellyfinAuth;
use crate::media_server_item_artwork::{
    ItemArtwork, ItemArtworkKind, ItemArtworkRead, ItemArtworkUpload, SILO_MAX_UPLOAD_BYTES,
    read_image_body, read_image_body_within,
};

const REQUEST_TIMEOUT: Duration = Duration::from_secs(30);
/// An upload carries a few MB.
const UPLOAD_TIMEOUT: Duration = Duration::from_secs(120);
/// Item ids per Jellyfin or Emby read, to keep the query string short.
pub const JELLYFIN_POSTER_IDS_PER_READ: usize = 50;
/// Content ids per Silo catalog read: the most Silo accepts.
pub const SILO_CONTENT_IDS_PER_READ: usize = 200;

pub struct HttpJellyfinPosterClient {
    client: reqwest::Client,
    /// The profile each Silo server's reads use, keyed by address and key.
    profiles: Mutex<HashMap<(String, String), String>>,
}

impl HttpJellyfinPosterClient {
    pub fn new() -> Self {
        Self::with_client(generic_reqwest_client())
    }

    pub fn with_client(client: reqwest::Client) -> Self {
        Self {
            client,
            profiles: Mutex::new(HashMap::new()),
        }
    }
}

impl Default for HttpJellyfinPosterClient {
    fn default() -> Self {
        Self::new()
    }
}

fn server_name(connection: &MediaServerConnection) -> &'static str {
    match connection.provider {
        MediaServerProvider::Emby => "Emby",
        _ => "Jellyfin",
    }
}

fn api_key(connection: &MediaServerConnection) -> AppResult<&str> {
    connection
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| {
            AppError::Repository(format!(
                "the {} connection has no API key",
                server_name(connection)
            ))
        })
}

/// Attach the connection's credential the way its server expects it.
fn authorize(
    request: reqwest::RequestBuilder,
    connection: &MediaServerConnection,
    key: &str,
) -> reqwest::RequestBuilder {
    match connection.provider {
        MediaServerProvider::Emby => request.header("X-Emby-Token", key).header(
            "X-Emby-Authorization",
            client_authorization(&connection.id, None),
        ),
        _ => request.jellyfin_auth(key, None),
    }
}

fn server_base(connection: &MediaServerConnection) -> AppResult<Url> {
    let name = server_name(connection);
    let mut url = Url::parse(connection.base_url.trim())
        .map_err(|_| AppError::Repository(format!("{name}'s address is not a valid URL")))?;
    if url.cannot_be_a_base() {
        return Err(AppError::Repository(format!(
            "{name}'s address cannot take a path"
        )));
    }
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    Ok(url)
}

fn items_url(base: &Url, item_ids: &[String]) -> AppResult<Url> {
    let mut url = base
        .join("Items")
        .map_err(|_| AppError::Repository("the server's address cannot take a path".into()))?;
    url.query_pairs_mut()
        .append_pair("Ids", &item_ids.join(","))
        .append_pair("Recursive", "true")
        .append_pair("EnableImageTypes", "Primary")
        .append_pair("Limit", &item_ids.len().to_string());
    Ok(url)
}

fn upload_url(base: &Url, item_id: &str) -> AppResult<Url> {
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| AppError::Repository("the server's address cannot take a path".into()))?
        .pop_if_empty()
        .push("Items")
        .push(item_id)
        .push("Images")
        .push("Primary");
    Ok(url)
}

/// The image's type read from its bytes, else `image/jpeg`.
fn image_content_type(image: &[u8]) -> &'static str {
    overlays::image_content_type(image).unwrap_or(ImageFormat::Jpeg.content_type())
}

lenient_object! {
    /// A Jellyfin or Emby `Items` answer: each item's id and image tags. Any
    /// field of another shape reads as absent.
    struct PrimaryTagPage (exact) {
        items: List<Object<PrimaryTagItem>> = "Items",
    }
}

lenient_object! {
    struct PrimaryTagItem (exact) {
        id: Text = "Id",
        image_tags: Object<ImageTags> = "ImageTags",
    }
}

lenient_object! {
    struct ImageTags (exact) {
        primary: Text = "Primary",
    }
}

/// The primary image tag of each item in a Jellyfin or Emby `Items` answer.
fn primary_tags_from(
    page: PrimaryTagPage,
    wanted: &HashSet<&str>,
) -> HashMap<String, Option<String>> {
    page.items
        .into_inner()
        .into_iter()
        .filter_map(|item| {
            let item = item.into_inner();
            let id = item.id.into_inner()?;
            wanted.contains(id.as_str()).then(|| {
                let tag = item
                    .image_tags
                    .into_inner()
                    .primary
                    .into_inner()
                    .filter(|tag| !tag.is_empty());
                (id, tag)
            })
        })
        .collect()
}

/// A Jellyfin or Silo answer read here: a profile list, an item, a page of
/// up to a few hundred items, or a stored-image reply. Far below this.
const RESPONSE_MAX_BYTES: usize = 32 * 1024 * 1024;
/// A problem response is a short JSON object.
const PROBLEM_MAX_BYTES: usize = 64 * 1024;

/// Reads one JSON answer within [`RESPONSE_MAX_BYTES`].
async fn read_answer<T: serde::de::DeserializeOwned + Send + 'static>(
    name: &str,
    response: reqwest::Response,
) -> AppResult<T> {
    scryer_outbound_http::read_json(response, RESPONSE_MAX_BYTES)
        .await
        .map_err(|error| match error {
            scryer_outbound_http::BodyDecodeError::Read(error) => request_error(name, error),
            scryer_outbound_http::BodyDecodeError::TooLarge { .. }
            | scryer_outbound_http::BodyDecodeError::InvalidUtf8
            | scryer_outbound_http::BodyDecodeError::Json(_)
            | scryer_outbound_http::BodyDecodeError::DecodeAborted => {
                AppError::Repository(format!("{name} sent an unreadable answer"))
            }
        })
}

fn request_error(name: &str, error: reqwest::Error) -> AppError {
    // Drop the URL to keep item ids and query strings out of stored errors.
    let reason = if error.is_timeout() {
        "timed out"
    } else if error.is_connect() {
        "could not connect"
    } else if error.is_decode() {
        "sent an unreadable answer"
    } else {
        "request failed"
    };
    AppError::Repository(format!("{name} {reason}"))
}

fn status_error(name: &str, action: &str, status: StatusCode) -> AppError {
    match status {
        StatusCode::UNSUPPORTED_MEDIA_TYPE => AppError::validation_refused(
            reasons::PUSH_FORMAT_UNSUPPORTED,
            format!("{name} does not take this image format to {action}"),
        ),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => AppError::Repository(format!(
            "{name} refused to {action}: the connection's API key must be an admin API key"
        )),
        _ => AppError::Repository(format!("{name} could not {action}: HTTP {status}")),
    }
}

// ── Silo ──────────────────────────────────────────────────────────────────

/// The Silo address and key of a connection detected as Silo.
fn silo(connection: &MediaServerConnection) -> AppResult<(&str, &str)> {
    let address = connection
        .silo_api_url
        .as_deref()
        .filter(|_| connection.is_silo())
        .ok_or_else(|| {
            AppError::Repository("the Jellyfin connection is not a detected Silo server".into())
        })?;
    Ok((address, api_key(connection)?))
}

/// `{address}/api/v2/<segments...>`, each segment escaped.
fn silo_endpoint(address: &str, segments: &[&str]) -> AppResult<Url> {
    let mut url = Url::parse(address.trim())
        .map_err(|_| AppError::Repository("Silo's address is not a valid URL".into()))?;
    {
        let mut path = url
            .path_segments_mut()
            .map_err(|_| AppError::Repository("Silo's address cannot take a path".into()))?;
        path.pop_if_empty().push("api").push("v2");
        for segment in segments {
            path.push(segment);
        }
    }
    Ok(url)
}

fn silo_status_error(action: &str, status: StatusCode, detail: Option<String>) -> AppError {
    let detail = detail.map(|d| format!(" ({d})")).unwrap_or_default();
    match status {
        StatusCode::UNSUPPORTED_MEDIA_TYPE => AppError::validation_refused(
            reasons::PUSH_FORMAT_UNSUPPORTED,
            format!("Silo does not take this image format to {action}{detail}"),
        ),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => AppError::Repository(format!(
            "Silo refused to {action}: the Jellyfin connection's API key must be a Silo admin key{detail}"
        )),
        _ => AppError::Repository(format!("Silo could not {action}: HTTP {status}{detail}")),
    }
}

/// The `detail` of Silo's problem response, when it sent one.
async fn problem_detail(response: reqwest::Response) -> Option<String> {
    #[derive(Deserialize)]
    struct Problem {
        detail: Option<String>,
    }
    scryer_outbound_http::read_body_with(response, PROBLEM_MAX_BYTES, |body| {
        scryer_outbound_http::decode_json::<Problem>(body)
    })
    .await
    .ok()?
    .ok()?
    .detail
    .filter(|d| !d.is_empty())
    .map(|d| d.chars().take(200).collect())
}

#[derive(Deserialize)]
struct Profiles {
    #[serde(default)]
    items: Vec<ProfileEntry>,
}

#[derive(Deserialize)]
struct ProfileEntry {
    id: String,
    #[serde(default)]
    is_primary: bool,
    #[serde(default)]
    is_child: bool,
}

/// The household parent, else the first adult, else the first profile.
fn pick_profile(profiles: &[ProfileEntry]) -> Option<String> {
    profiles
        .iter()
        .find(|p| p.is_primary)
        .or_else(|| profiles.iter().find(|p| !p.is_child))
        .or_else(|| profiles.first())
        .map(|p| p.id.clone())
}

#[derive(Deserialize)]
struct CatalogItems {
    #[serde(default)]
    items: Vec<CatalogItem>,
}

#[derive(Deserialize)]
struct CatalogItem {
    content_id: String,
}

#[derive(Deserialize)]
struct ItemDetail {
    #[serde(default)]
    poster_thumbhash: Option<String>,
}

#[derive(Deserialize)]
struct Applied {
    #[serde(default)]
    thumbhash: String,
}

/// A multipart body with the poster as `image` and its slot as `type`.
fn poster_form(poster: &[u8]) -> (String, Vec<u8>) {
    let boundary = format!("scryer-{:032x}", boundary_suffix());
    let content_type = image_content_type(poster);
    // A JPEG keeps the usual `jpg` extension.
    let extension = match ImageFormat::from_content_type(content_type) {
        Some(ImageFormat::Jpeg) | None => "jpg",
        Some(format) => format.as_str(),
    };
    let filename = format!("poster.{extension}");
    let mut body = Vec::with_capacity(poster.len() + 512);
    body.extend_from_slice(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"type\"\r\n\r\nposter\r\n\
             --{boundary}\r\nContent-Disposition: form-data; name=\"image\"; filename=\"{filename}\"\r\n\
             Content-Type: {content_type}\r\n\r\n"
        )
        .as_bytes(),
    );
    body.extend_from_slice(poster);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    (format!("multipart/form-data; boundary={boundary}"), body)
}

/// Enough variation to keep a boundary out of any image's bytes.
fn boundary_suffix() -> u128 {
    use std::time::{SystemTime, UNIX_EPOCH};
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    nanos ^ (u128::from(std::process::id()) << 64)
}

impl HttpJellyfinPosterClient {
    /// The profile to read Silo's catalog as, from the cache or from Silo.
    async fn silo_profile(&self, address: &str, key: &str) -> AppResult<String> {
        let cache_key = (address.to_string(), key.to_string());
        if let Some(id) = self
            .profiles
            .lock()
            .ok()
            .and_then(|cache| cache.get(&cache_key).cloned())
        {
            return Ok(id);
        }
        let response = self
            .client
            .get(silo_endpoint(address, &["profiles"])?)
            .bearer_auth(key)
            .header("Accept", "application/json")
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| request_error("Silo", error))?;
        let status = response.status();
        if !status.is_success() {
            return Err(silo_status_error(
                "list its profiles",
                status,
                problem_detail(response).await,
            ));
        }
        let profiles: Profiles = read_answer("Silo", response).await?;
        let id = pick_profile(&profiles.items).ok_or_else(|| {
            AppError::Repository(
                "Silo has no profile on the API key's account to read the catalog as".into(),
            )
        })?;
        if let Ok(mut cache) = self.profiles.lock() {
            cache.insert(cache_key, id.clone());
        }
        Ok(id)
    }

    fn forget_silo_profile(&self, address: &str, key: &str) {
        if let Ok(mut cache) = self.profiles.lock() {
            cache.remove(&(address.to_string(), key.to_string()));
        }
    }

    async fn silo_item(
        &self,
        address: &str,
        key: &str,
        content_id: &str,
        profile: &str,
        image_size: Option<&str>,
    ) -> AppResult<reqwest::Response> {
        let mut url = silo_endpoint(address, &["catalog", "items", content_id])?;
        if let Some(size) = image_size {
            url.query_pairs_mut().append_pair("image_size", size);
        }
        self.client
            .get(url)
            .bearer_auth(key)
            .header("Accept", "application/json")
            .header("X-Profile-Id", profile)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| request_error("Silo", error))
    }

    /// Silo's detail of one item, read as the household profile; the
    /// profile is read again once when Silo no longer knows the cached one.
    async fn silo_item_detail(
        &self,
        address: &str,
        key: &str,
        content_id: &str,
        image_size: Option<&str>,
    ) -> AppResult<reqwest::Response> {
        let profile = self.silo_profile(address, key).await?;
        let response = self
            .silo_item(address, key, content_id, &profile, image_size)
            .await?;
        if response.status() != StatusCode::UNPROCESSABLE_ENTITY {
            return Ok(response);
        }
        self.forget_silo_profile(address, key);
        let profile = self.silo_profile(address, key).await?;
        self.silo_item(address, key, content_id, &profile, image_size)
            .await
    }

    /// Send `image` to Silo's item image upload as the item's poster.
    async fn silo_post_poster(
        &self,
        address: &str,
        key: &str,
        content_id: &str,
        image: &[u8],
    ) -> AppResult<reqwest::Response> {
        let (content_type, body) = poster_form(image);
        self.client
            .post(silo_endpoint(
                address,
                &["admin", "items", content_id, "images", "upload"],
            )?)
            .bearer_auth(key)
            .header("Accept", "application/json")
            .header("Content-Type", content_type)
            .timeout(UPLOAD_TIMEOUT)
            .body(body)
            .send()
            .await
            .map_err(|error| request_error("Silo", error))
    }

    /// Send `image` as the item's primary image on Jellyfin or Emby.
    async fn post_primary(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        image: &[u8],
    ) -> AppResult<reqwest::Response> {
        let key = api_key(connection)?;
        let url = upload_url(&server_base(connection)?, item_id)?;
        authorize(self.client.post(url), connection, key)
            .header("Content-Type", image_content_type(image))
            .timeout(UPLOAD_TIMEOUT)
            .body(base64::engine::general_purpose::STANDARD.encode(image))
            .send()
            .await
            .map_err(|error| request_error(server_name(connection), error))
    }
}

#[derive(Deserialize)]
struct ItemPoster {
    #[serde(default)]
    poster_url: Option<String>,
    #[serde(default)]
    poster_thumbhash: Option<String>,
}

/// Season posters and episode title cards. Jellyfin and Emby keep both as
/// the item's primary image; Silo takes uploads for seasons only.
impl HttpJellyfinPosterClient {
    /// The primary image the item shows, as stored, under `tag`: the tag
    /// [`PosterOverlayJellyfinClient::primary_tags`] read for the item in the
    /// pass's batched read, so this is one request.
    pub async fn read_primary_artwork(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        tag: &str,
    ) -> AppResult<ItemArtworkRead> {
        let name = server_name(connection);
        let key = api_key(connection)?;
        let mut url = upload_url(&server_base(connection)?, item_id)?;
        url.query_pairs_mut().append_pair("tag", tag);
        // With no size, quality or effect asked for, the server sends the
        // stored file as it is whenever the Accept list holds its format.
        let response = authorize(self.client.get(url), connection, key)
            .header("Accept", "image/webp,image/jpeg,image/png,*/*")
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| request_error(name, error))?;
        let status = response.status();
        if status == StatusCode::NOT_FOUND {
            return Ok(ItemArtworkRead::Missing);
        }
        if !status.is_success() {
            return Err(status_error(name, "read an image", status));
        }
        Ok(ItemArtworkRead::Found(ItemArtwork {
            bytes: read_image_body(name, response).await?,
            tag: Some(tag.to_string()),
        }))
    }

    /// Store `image` as the season's poster or the episode's title card.
    /// The new tag is read back with
    /// [`PosterOverlayJellyfinClient::primary_tags`].
    pub async fn upload_primary_artwork(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        let response = self.post_primary(connection, item_id, &image).await?;
        let status = response.status();
        match status {
            StatusCode::NOT_FOUND => return Ok(ItemArtworkUpload::NotFound),
            StatusCode::PAYLOAD_TOO_LARGE => return Ok(ItemArtworkUpload::TooLarge),
            _ => {}
        }
        if !status.is_success() {
            return Err(status_error(
                server_name(connection),
                "store an image",
                status,
            ));
        }
        Ok(ItemArtworkUpload::Stored {
            tag: None,
            locked: false,
        })
    }

    /// Put back the image read before the first overlay, bytes unchanged.
    pub async fn restore_primary_artwork(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        original: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        self.upload_primary_artwork(connection, item_id, original)
            .await
    }

    /// The poster a Silo season shows, at its original size, with its
    /// thumbhash. Silo takes no uploads for episodes, so an episode's image
    /// is not read and the answer is `Unsupported`. A poster larger than
    /// Silo takes in an upload could not be put back, so it is `TooLarge`
    /// and its bytes past that limit are not read.
    pub async fn silo_read_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        if kind == ItemArtworkKind::Episode {
            return Ok(ItemArtworkRead::Unsupported);
        }
        self.silo_read_poster_artwork(connection, content_id).await
    }

    /// The poster Silo shows for a title or season content id, at its
    /// original size, with its thumbhash. A poster larger than Silo takes in
    /// an upload could not be put back, so it is `TooLarge` and its bytes
    /// past that limit are not read.
    pub async fn silo_read_poster_artwork(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        let (address, key) = silo(connection)?;
        let response = self
            .silo_item_detail(address, key, content_id, Some("original"))
            .await?;
        match response.status() {
            StatusCode::NOT_FOUND => return Ok(ItemArtworkRead::Missing),
            status if !status.is_success() => {
                return Err(silo_status_error(
                    "read an item",
                    status,
                    problem_detail(response).await,
                ));
            }
            _ => {}
        }
        let detail: ItemPoster = read_answer("Silo", response).await?;
        let Some(poster_url) = detail.poster_url.filter(|url| !url.is_empty()) else {
            return Ok(ItemArtworkRead::Missing);
        };
        // Silo answers with a short-lived signed URL: a root-relative one on
        // its own public artwork route, or a presigned one on its artwork
        // store. Neither takes the key, so none is sent. The client follows
        // no redirects, so the request goes to this URL only.
        let image_url = Url::parse(address.trim())
            .and_then(|base| base.join(&poster_url))
            .ok()
            .filter(|url| matches!(url.scheme(), "http" | "https"))
            .ok_or_else(|| AppError::Repository("Silo sent an unusable poster URL".into()))?;
        let image = self
            .client
            .get(image_url)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| request_error("Silo", error))?;
        match image.status() {
            StatusCode::NOT_FOUND => return Ok(ItemArtworkRead::Missing),
            status if !status.is_success() => {
                return Err(silo_status_error("read a poster", status, None));
            }
            _ => {}
        }
        let Some(bytes) = read_image_body_within("Silo", image, SILO_MAX_UPLOAD_BYTES).await?
        else {
            return Ok(ItemArtworkRead::TooLarge);
        };
        Ok(ItemArtworkRead::Found(ItemArtwork {
            bytes,
            tag: detail.poster_thumbhash.filter(|hash| !hash.is_empty()),
        }))
    }

    /// Store `image` as a Silo season's poster, which locks it, and return
    /// the stored image's thumbhash as the tag. Silo's v2 upload refuses
    /// episodes, so nothing is sent for one and the answer is `Unsupported`.
    pub async fn silo_upload_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        content_id: &str,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        if kind == ItemArtworkKind::Episode {
            return Ok(ItemArtworkUpload::Unsupported);
        }
        let (address, key) = silo(connection)?;
        let response = self
            .silo_post_poster(address, key, content_id, &image)
            .await?;
        let status = response.status();
        match status {
            StatusCode::NOT_FOUND => return Ok(ItemArtworkUpload::NotFound),
            StatusCode::PAYLOAD_TOO_LARGE => return Ok(ItemArtworkUpload::TooLarge),
            _ => {}
        }
        if !status.is_success() {
            return Err(silo_status_error(
                "store a season poster",
                status,
                problem_detail(response).await,
            ));
        }
        let applied: Applied = read_answer("Silo", response).await?;
        Ok(ItemArtworkUpload::Stored {
            tag: Some(applied.thumbhash).filter(|hash| !hash.is_empty()),
            locked: false,
        })
    }

    /// Put back a Silo season's poster read before the first overlay,
    /// bytes unchanged.
    pub async fn silo_restore_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        content_id: &str,
        original: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        self.silo_upload_item_artwork(connection, kind, content_id, original)
            .await
    }
}

#[async_trait]
impl PosterOverlayJellyfinClient for HttpJellyfinPosterClient {
    async fn primary_tags(
        &self,
        connection: &MediaServerConnection,
        item_ids: &[String],
    ) -> AppResult<HashMap<String, Option<String>>> {
        let name = server_name(connection);
        let key = api_key(connection)?;
        let base = server_base(connection)?;
        let mut tags = HashMap::new();
        for chunk in item_ids.chunks(JELLYFIN_POSTER_IDS_PER_READ) {
            let response = authorize(self.client.get(items_url(&base, chunk)?), connection, key)
                .header("Accept", "application/json")
                .timeout(REQUEST_TIMEOUT)
                .send()
                .await
                .map_err(|error| request_error(name, error))?;
            let status = response.status();
            if !status.is_success() {
                return Err(status_error(name, "read its items", status));
            }
            let page: Object<PrimaryTagPage> = read_answer(name, response).await?;
            let wanted = chunk.iter().map(String::as_str).collect::<HashSet<_>>();
            tags.extend(primary_tags_from(page.into_inner(), &wanted));
        }
        Ok(tags)
    }

    async fn upload_primary(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<()> {
        let response = self.post_primary(connection, item_id, &image).await?;
        let status = response.status();
        if !status.is_success() {
            return Err(status_error(
                server_name(connection),
                "store a poster",
                status,
            ));
        }
        Ok(())
    }

    async fn silo_existing(
        &self,
        connection: &MediaServerConnection,
        content_ids: &[String],
    ) -> AppResult<HashSet<String>> {
        let (address, key) = silo(connection)?;
        let mut found = HashSet::new();
        for chunk in content_ids.chunks(SILO_CONTENT_IDS_PER_READ) {
            let mut url = silo_endpoint(address, &["admin", "catalog", "items"])?;
            {
                let mut query = url.query_pairs_mut();
                query.append_pair("limit", &SILO_CONTENT_IDS_PER_READ.to_string());
                for content_id in chunk {
                    query.append_pair("content_ids", content_id);
                }
            }
            let response = self
                .client
                .get(url)
                .bearer_auth(key)
                .header("Accept", "application/json")
                .timeout(REQUEST_TIMEOUT)
                .send()
                .await
                .map_err(|error| request_error("Silo", error))?;
            let status = response.status();
            if !status.is_success() {
                return Err(silo_status_error(
                    "list its catalog",
                    status,
                    problem_detail(response).await,
                ));
            }
            let page: CatalogItems = read_answer("Silo", response).await?;
            found.extend(page.items.into_iter().map(|item| item.content_id));
        }
        Ok(found)
    }

    async fn silo_poster_thumbhash(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
    ) -> AppResult<Option<Option<String>>> {
        let (address, key) = silo(connection)?;
        let response = self
            .silo_item_detail(address, key, content_id, None)
            .await?;
        match response.status() {
            StatusCode::NOT_FOUND => return Ok(None),
            status if !status.is_success() => {
                return Err(silo_status_error(
                    "read a title",
                    status,
                    problem_detail(response).await,
                ));
            }
            _ => {}
        }
        let detail: ItemDetail = read_answer("Silo", response).await?;
        Ok(Some(
            detail.poster_thumbhash.filter(|hash| !hash.is_empty()),
        ))
    }

    async fn silo_upload_poster(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
        image: Vec<u8>,
    ) -> AppResult<Option<String>> {
        let (address, key) = silo(connection)?;
        let response = self
            .silo_post_poster(address, key, content_id, &image)
            .await?;
        let status = response.status();
        if !status.is_success() {
            return Err(silo_status_error(
                "store a poster",
                status,
                problem_detail(response).await,
            ));
        }
        let applied: Applied = read_answer("Silo", response).await?;
        Ok(Some(applied.thumbhash).filter(|hash| !hash.is_empty()))
    }

    async fn read_primary_artwork(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        tag: Option<&str>,
    ) -> AppResult<ItemArtworkRead> {
        // An item without a primary tag shows no image.
        match tag {
            Some(tag) => Self::read_primary_artwork(self, connection, item_id, tag).await,
            None => Ok(ItemArtworkRead::Missing),
        }
    }

    async fn upload_primary_artwork(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        Self::upload_primary_artwork(self, connection, item_id, image).await
    }

    async fn silo_read_poster_artwork(
        &self,
        connection: &MediaServerConnection,
        content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        Self::silo_read_poster_artwork(self, connection, content_id).await
    }

    async fn silo_read_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        content_id: &str,
    ) -> AppResult<ItemArtworkRead> {
        Self::silo_read_item_artwork(self, connection, kind, content_id).await
    }

    async fn silo_upload_item_artwork(
        &self,
        connection: &MediaServerConnection,
        kind: ItemArtworkKind,
        content_id: &str,
        image: Vec<u8>,
    ) -> AppResult<ItemArtworkUpload> {
        Self::silo_upload_item_artwork(self, connection, kind, content_id, image).await
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_string, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    #[test]
    fn primary_tags_keep_todays_loose_shapes() {
        let body = serde_json::to_vec(&json!({ "Items": [
            { "Id": "a", "ImageTags": { "Primary": "tag-a" } },
            { "Id": "b", "ImageTags": { "Primary": "" } },
            { "Id": "c", "ImageTags": [] },
            { "Id": 4, "ImageTags": { "Primary": "tag-4" } },
            { "Id": "z", "ImageTags": { "Primary": "tag-z" } },
            "not an item"
        ]}))
        .expect("encode a fixture");
        let page: Object<PrimaryTagPage> =
            scryer_codec::json::from_slice(&body).expect("a tag page always decodes");
        let wanted = ["a", "b", "c", "4"].into_iter().collect::<HashSet<_>>();
        let tags = primary_tags_from(page.into_inner(), &wanted);
        assert_eq!(tags.len(), 3);
        assert_eq!(tags["a"].as_deref(), Some("tag-a"));
        assert_eq!(tags["b"], None);
        assert_eq!(tags["c"], None);
    }

    fn connection(provider: MediaServerProvider, base_url: &str) -> MediaServerConnection {
        MediaServerConnection {
            id: "conn-1".into(),
            provider,
            display_name: "Synthetic server".into(),
            base_url: base_url.into(),
            external_url: None,
            enabled: true,
            login_enabled: false,
            linking_enabled: false,
            auto_add_enabled: false,
            default_app_permissions: scryer_domain::AppPermissionMask::default(),
            default_library_grants: Vec::new(),
            machine_id: None,
            api_key: Some("key-1".into()),
            emby_server_id: None,
            emby_connect_enabled: false,
            silo_api_url: None,
            silo_server_id: None,
            path_mappings: Vec::new(),
            created_at: chrono::Utc::now(),
            updated_at: chrono::Utc::now(),
        }
    }

    fn silo_connection(silo_url: &str) -> MediaServerConnection {
        let mut connection = connection(MediaServerProvider::Jellyfin, "http://compat.invalid");
        connection.silo_api_url = Some(silo_url.into());
        connection.silo_server_id = Some("silo-1".into());
        connection
    }

    fn client() -> HttpJellyfinPosterClient {
        HttpJellyfinPosterClient::with_client(generic_reqwest_client())
    }

    #[test]
    fn urls_keep_a_base_path_and_escape_ids() {
        let base = server_base(&connection(
            MediaServerProvider::Jellyfin,
            "https://example.org/jellyfin",
        ))
        .unwrap();
        assert_eq!(
            upload_url(&base, "a/b").unwrap().as_str(),
            "https://example.org/jellyfin/Items/a%2Fb/Images/Primary"
        );
        assert_eq!(
            silo_endpoint("https://example.org/silo/", &["admin", "items", "a/b"])
                .unwrap()
                .as_str(),
            "https://example.org/silo/api/v2/admin/items/a%2Fb"
        );
    }

    #[test]
    fn reads_use_the_household_parent_else_an_adult() {
        let p = |id: &str, is_primary, is_child| ProfileEntry {
            id: id.into(),
            is_primary,
            is_child,
        };
        let cases = [
            (
                vec![
                    p("1", false, true),
                    p("2", true, false),
                    p("3", false, false),
                ],
                Some("2"),
            ),
            (vec![p("1", false, true), p("3", false, false)], Some("3")),
            (vec![p("1", false, true)], Some("1")),
            (vec![], None),
        ];
        for (profiles, want) in cases {
            assert_eq!(pick_profile(&profiles).as_deref(), want);
        }
    }

    #[test]
    fn the_form_carries_the_slot_and_the_image() {
        let (content_type, body) = poster_form(b"\xff\xd8\xffJPEGBYTES");
        let boundary = content_type.split("boundary=").nth(1).unwrap();
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains("name=\"type\"\r\n\r\nposter\r\n"));
        assert!(text.contains("name=\"image\"; filename=\"poster.jpg\""));
        assert!(text.contains("Content-Type: image/jpeg"));
        assert!(text.contains("JPEGBYTES"));
        assert!(text.ends_with(&format!("--{boundary}--\r\n")));
    }

    #[test]
    fn a_webp_poster_is_named_and_typed_as_webp() {
        let (_, body) = poster_form(b"RIFF\0\0\0\0WEBPVP8L");
        let text = String::from_utf8_lossy(&body);
        assert!(text.contains("filename=\"poster.webp\""));
        assert!(text.contains("Content-Type: image/webp"));
    }

    #[tokio::test]
    async fn an_unsupported_image_type_is_a_coded_refusal() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Items/item-1/Images/Primary"))
            .and(header("Content-Type", "image/webp"))
            .respond_with(ResponseTemplate::new(415))
            .expect(1)
            .mount(&server)
            .await;
        let emby = connection(MediaServerProvider::Emby, &server.uri());
        let error = client()
            .upload_primary(&emby, "item-1", b"RIFF\0\0\0\0WEBPVP8L".to_vec())
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(reasons::PUSH_FORMAT_UNSUPPORTED)
        );
    }

    #[tokio::test]
    async fn reads_tags_in_one_request_and_uploads_a_base64_poster() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Items"))
            .and(query_param("Ids", "item-1,item-2,item-3"))
            .and(header("X-Emby-Token", "key-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "Items": [
                { "Id": "item-1", "ImageTags": { "Primary": "tag-1" } },
                { "Id": "item-2", "ImageTags": {} },
                { "Id": "stranger", "ImageTags": { "Primary": "tag-x" } }
            ]})))
            .expect(1)
            .mount(&server)
            .await;
        let poster = b"\xff\xd8\xff poster".to_vec();
        Mock::given(method("POST"))
            .and(path("/Items/item-1/Images/Primary"))
            .and(header("Content-Type", "image/jpeg"))
            .and(header("X-Emby-Token", "key-1"))
            .and(body_string(
                base64::engine::general_purpose::STANDARD.encode(&poster),
            ))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let client = client();
        let jellyfin = connection(MediaServerProvider::Jellyfin, &server.uri());
        let ids = ["item-1", "item-2", "item-3"].map(String::from);
        let tags = client.primary_tags(&jellyfin, &ids).await.unwrap();
        assert_eq!(tags.len(), 2, "{tags:?}");
        assert_eq!(tags["item-1"].as_deref(), Some("tag-1"));
        assert_eq!(tags["item-2"], None);
        client
            .upload_primary(&jellyfin, "item-1", poster)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn emby_gets_its_own_client_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Items"))
            .and(header("X-Emby-Token", "key-1"))
            .and(wiremock::matchers::header_exists("X-Emby-Authorization"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({ "Items": [
                { "Id": "item-1", "ImageTags": { "Primary": "tag-1" } }
            ]})))
            .expect(1)
            .mount(&server)
            .await;
        let emby = connection(MediaServerProvider::Emby, &server.uri());
        let tags = client()
            .primary_tags(&emby, &["item-1".to_string()])
            .await
            .unwrap();
        assert_eq!(tags["item-1"].as_deref(), Some("tag-1"));
    }

    #[tokio::test]
    async fn a_refused_key_is_an_error_without_the_key() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let error = client()
            .primary_tags(
                &connection(MediaServerProvider::Jellyfin, &server.uri()),
                &["item-1".to_string()],
            )
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("admin API key"), "{error}");
        assert!(!error.contains("key-1"), "{error}");
    }

    #[tokio::test]
    async fn silo_calls_use_the_v2_api_at_the_silo_address() {
        let silo = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/admin/catalog/items"))
            .and(query_param("content_ids", "movie-tmdb-1001"))
            .and(query_param("content_ids", "movie-tmdb-1002"))
            .and(header("Authorization", "Bearer key-1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{ "content_id": "movie-tmdb-1001", "type": "movie" }]
            })))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/profiles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [
                    { "id": "p-child", "is_child": true },
                    { "id": "p-parent", "is_primary": true }
                ]
            })))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/catalog/items/movie-tmdb-1001"))
            .and(header("X-Profile-Id", "p-parent"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "poster_thumbhash": "hash-1" })),
            )
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/catalog/items/movie-tmdb-1002"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&silo)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/movie-tmdb-1001/images/upload"))
            .and(header("Authorization", "Bearer key-1"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "thumbhash": "hash-2" })),
            )
            .expect(1)
            .mount(&silo)
            .await;

        let client = client();
        let connection = silo_connection(&silo.uri());
        let ids = ["movie-tmdb-1001", "movie-tmdb-1002"].map(String::from);
        let existing = client.silo_existing(&connection, &ids).await.unwrap();
        assert_eq!(existing, HashSet::from(["movie-tmdb-1001".to_string()]));
        assert_eq!(
            client
                .silo_poster_thumbhash(&connection, "movie-tmdb-1001")
                .await
                .unwrap(),
            Some(Some("hash-1".to_string()))
        );
        assert_eq!(
            client
                .silo_poster_thumbhash(&connection, "movie-tmdb-1002")
                .await
                .unwrap(),
            None
        );
        assert_eq!(
            client
                .silo_upload_poster(&connection, "movie-tmdb-1001", b"\xff\xd8\xff".to_vec())
                .await
                .unwrap()
                .as_deref(),
            Some("hash-2")
        );
    }

    const JPEG: &[u8] = b"\xff\xd8\xff\xe0 synthetic still";
    const WEBP: &[u8] = b"RIFF\0\0\0\0WEBPVP8L";

    /// Matches a request whose body holds these bytes.
    struct BodyContains(Vec<u8>);

    impl wiremock::Match for BodyContains {
        fn matches(&self, request: &wiremock::Request) -> bool {
            request
                .body
                .windows(self.0.len())
                .any(|window| window == self.0.as_slice())
        }
    }

    /// Matches a request that does not carry the header `0`.
    struct NoHeader(&'static str);

    impl wiremock::Match for NoHeader {
        fn matches(&self, request: &wiremock::Request) -> bool {
            !request.headers.contains_key(self.0)
        }
    }

    #[tokio::test]
    async fn an_unchanged_tag_after_an_upload_is_read_back_as_the_items_tag() {
        for provider in [MediaServerProvider::Jellyfin, MediaServerProvider::Emby] {
            let server = MockServer::start().await;
            // The server stores both images but keeps the item's tag.
            Mock::given(method("POST"))
                .and(path("/Items/season-1/Images/Primary"))
                .respond_with(ResponseTemplate::new(204))
                .expect(2)
                .mount(&server)
                .await;
            Mock::given(method("GET"))
                .and(path("/Items"))
                .and(query_param("Ids", "season-1"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "Items": [{ "Id": "season-1", "ImageTags": { "Primary": "tag-same" } }]
                })))
                .expect(2)
                .mount(&server)
                .await;
            let client = client();
            let connection = connection(provider, &server.uri());
            let ids = ["season-1".to_string()];
            let expected = HashMap::from([("season-1".to_string(), Some("tag-same".to_string()))]);
            // After the overlay upload, the tag read back is the one the
            // push records, so the next pass reads the same tag as ours.
            assert_eq!(
                client
                    .upload_primary_artwork(&connection, "season-1", WEBP.to_vec())
                    .await
                    .unwrap(),
                ItemArtworkUpload::Stored {
                    tag: None,
                    locked: false
                }
            );
            assert_eq!(
                client.primary_tags(&connection, &ids).await.unwrap(),
                expected
            );
            assert_eq!(
                client
                    .restore_primary_artwork(&connection, "season-1", JPEG.to_vec())
                    .await
                    .unwrap(),
                ItemArtworkUpload::Stored {
                    tag: None,
                    locked: false
                }
            );
            assert_eq!(
                client.primary_tags(&connection, &ids).await.unwrap(),
                expected
            );
        }
    }

    #[tokio::test]
    async fn an_image_the_server_refuses_as_too_large_is_typed() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Items/season-1/Images/Primary"))
            .respond_with(ResponseTemplate::new(413))
            .expect(1)
            .mount(&server)
            .await;
        let silo = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/season-tvdb-3003-2/images/upload"))
            .respond_with(ResponseTemplate::new(413).set_body_json(json!({
                "detail": "The image exceeds 10 MiB."
            })))
            .expect(1)
            .mount(&silo)
            .await;
        let client = client();
        assert_eq!(
            client
                .restore_primary_artwork(
                    &connection(MediaServerProvider::Jellyfin, &server.uri()),
                    "season-1",
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::TooLarge
        );
        assert_eq!(
            client
                .silo_restore_item_artwork(
                    &silo_connection(&silo.uri()),
                    ItemArtworkKind::Season,
                    "season-tvdb-3003-2",
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::TooLarge
        );
    }

    /// A Silo season whose detail points at `poster_url`.
    async fn silo_season_detail(silo: &MockServer, content_id: &str, poster_url: &str) {
        Mock::given(method("GET"))
            .and(path(format!("/api/v2/catalog/items/{content_id}")))
            .and(query_param("image_size", "original"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "content_id": content_id,
                "poster_url": poster_url,
                "poster_thumbhash": "hash-original"
            })))
            .expect(1)
            .mount(silo)
            .await;
    }

    #[tokio::test]
    async fn a_silo_poster_is_read_from_its_store_without_the_key_and_within_the_upload_limit() {
        let silo = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/profiles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{ "id": "p-parent", "is_primary": true }]
            })))
            .mount(&silo)
            .await;
        // Silo's artwork store, on another host, answers presigned URLs.
        let store = MockServer::start().await;
        let mut at_limit = JPEG.to_vec();
        at_limit.resize(SILO_MAX_UPLOAD_BYTES, 0);
        let mut over_limit = JPEG.to_vec();
        over_limit.resize(SILO_MAX_UPLOAD_BYTES + 1, 0);
        for (name, bytes) in [("at-limit", at_limit.clone()), ("over-limit", over_limit)] {
            silo_season_detail(
                &silo,
                &format!("season-tvdb-3003-{name}"),
                &format!("{}/posters/{name}.jpg?X-Amz-Signature=sig", store.uri()),
            )
            .await;
            Mock::given(method("GET"))
                .and(path(format!("/posters/{name}.jpg")))
                .and(query_param("X-Amz-Signature", "sig"))
                .and(NoHeader("authorization"))
                .and(NoHeader("x-profile-id"))
                .and(NoHeader("x-emby-token"))
                .respond_with(ResponseTemplate::new(200).set_body_bytes(bytes))
                .expect(1)
                .mount(&store)
                .await;
        }
        // A poster URL that redirects is not followed.
        silo_season_detail(
            &silo,
            "season-tvdb-3003-moved",
            &format!("{}/posters/moved.jpg", store.uri()),
        )
        .await;
        Mock::given(method("GET"))
            .and(path("/posters/moved.jpg"))
            .respond_with(
                ResponseTemplate::new(302)
                    .insert_header("Location", format!("{}/posters/elsewhere.jpg", store.uri())),
            )
            .expect(1)
            .mount(&store)
            .await;
        Mock::given(method("GET"))
            .and(path("/posters/elsewhere.jpg"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(JPEG.to_vec()))
            .expect(0)
            .mount(&store)
            .await;
        // A poster that could not be put back is never uploaded over.
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&silo)
            .await;

        let client = client();
        let connection = silo_connection(&silo.uri());
        let read = |content_id: &'static str| {
            let client = &client;
            let connection = &connection;
            async move {
                client
                    .silo_read_item_artwork(connection, ItemArtworkKind::Season, content_id)
                    .await
            }
        };
        assert_eq!(
            read("season-tvdb-3003-at-limit").await.unwrap(),
            ItemArtworkRead::Found(ItemArtwork {
                bytes: at_limit,
                tag: Some("hash-original".into())
            })
        );
        assert_eq!(
            read("season-tvdb-3003-over-limit").await.unwrap(),
            ItemArtworkRead::TooLarge
        );
        let error = read("season-tvdb-3003-moved").await.unwrap_err();
        assert!(error.to_string().contains("302"), "{error}");
    }

    #[tokio::test]
    async fn season_and_episode_images_are_read_uploaded_and_restored() {
        for provider in [MediaServerProvider::Jellyfin, MediaServerProvider::Emby] {
            let server = MockServer::start().await;
            // Title items are never touched.
            Mock::given(method("POST"))
                .and(path("/Items/movie-1/Images/Primary"))
                .respond_with(ResponseTemplate::new(204))
                .expect(0)
                .mount(&server)
                .await;
            for item in ["season-1", "episode-1"] {
                Mock::given(method("GET"))
                    .and(path(format!("/Items/{item}/Images/Primary")))
                    .and(query_param("tag", format!("tag-{item}")))
                    .and(header("X-Emby-Token", "key-1"))
                    .respond_with(ResponseTemplate::new(200).set_body_bytes(JPEG.to_vec()))
                    .expect(1)
                    .mount(&server)
                    .await;
                for (content_type, bytes) in [("image/webp", WEBP), ("image/jpeg", JPEG)] {
                    Mock::given(method("POST"))
                        .and(path(format!("/Items/{item}/Images/Primary")))
                        .and(header("Content-Type", content_type))
                        .and(body_string(
                            base64::engine::general_purpose::STANDARD.encode(bytes),
                        ))
                        .respond_with(ResponseTemplate::new(204))
                        .expect(1)
                        .mount(&server)
                        .await;
                }
            }

            let client = client();
            let connection = connection(provider, &server.uri());
            for item in ["season-1", "episode-1"] {
                let read = client
                    .read_primary_artwork(&connection, item, &format!("tag-{item}"))
                    .await
                    .unwrap();
                let ItemArtworkRead::Found(original) = read else {
                    panic!("expected {item}'s image, got {read:?}");
                };
                assert_eq!(original.bytes, JPEG);
                assert_eq!(original.tag, Some(format!("tag-{item}")));
                assert_eq!(
                    client
                        .upload_primary_artwork(&connection, item, WEBP.to_vec())
                        .await
                        .unwrap(),
                    ItemArtworkUpload::Stored {
                        tag: None,
                        locked: false
                    }
                );
                assert_eq!(
                    client
                        .restore_primary_artwork(&connection, item, original.bytes)
                        .await
                        .unwrap(),
                    ItemArtworkUpload::Stored {
                        tag: None,
                        locked: false
                    }
                );
            }
        }
    }

    #[tokio::test]
    async fn a_refused_item_image_type_is_coded_and_a_gone_item_is_typed() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Items/season-1/Images/Primary"))
            .respond_with(ResponseTemplate::new(415))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Items/season-gone/Images/Primary"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Items/season-gone/Images/Primary"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Items/season-html/Images/Primary"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(b"<html>".to_vec()))
            .mount(&server)
            .await;
        let client = client();
        let jellyfin = connection(MediaServerProvider::Jellyfin, &server.uri());
        let error = client
            .upload_primary_artwork(&jellyfin, "season-1", WEBP.to_vec())
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(reasons::PUSH_FORMAT_UNSUPPORTED)
        );
        assert_eq!(
            client
                .upload_primary_artwork(&jellyfin, "season-gone", JPEG.to_vec())
                .await
                .unwrap(),
            ItemArtworkUpload::NotFound
        );
        assert_eq!(
            client
                .read_primary_artwork(&jellyfin, "season-gone", "tag-1")
                .await
                .unwrap(),
            ItemArtworkRead::Missing
        );
        let error = client
            .read_primary_artwork(&jellyfin, "season-html", "tag-1")
            .await
            .unwrap_err();
        assert!(error.to_string().contains("not a JPEG"), "{error}");
    }

    #[test]
    fn silo_season_ids_are_built_from_anchored_series_ids_only() {
        assert_eq!(
            silo_season_content_id("series-tvdb-3003", 2).as_deref(),
            Some("season-tvdb-3003-2")
        );
        assert_eq!(
            silo_season_content_id("series-imdb-tt4004", 0).as_deref(),
            Some("season-imdb-tt4004-0")
        );
        for unanchored in [
            "movie-tmdb-1001",
            "series-local-abc",
            "series-tvdb-",
            "series-tvdb-12a",
            "series-imdb-4004",
            "series-tvdb-3003-1",
            "local-0123abcd",
        ] {
            assert_eq!(silo_season_content_id(unanchored, 1), None, "{unanchored}");
        }
    }

    #[tokio::test]
    async fn silo_season_posters_are_read_uploaded_and_restored_through_v2() {
        let silo = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/profiles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{ "id": "p-parent", "is_primary": true }]
            })))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/catalog/items/season-tvdb-3003-2"))
            .and(query_param("image_size", "original"))
            .and(header("X-Profile-Id", "p-parent"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "content_id": "season-tvdb-3003-2",
                "poster_url": "/api/v2/artwork/s3-key?sig=abc",
                "poster_thumbhash": "hash-original"
            })))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/artwork/s3-key"))
            .and(query_param("sig", "abc"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(JPEG.to_vec()))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/season-tvdb-3003-2/images/upload"))
            .and(header("Authorization", "Bearer key-1"))
            .and(wiremock::matchers::body_string_contains(
                "Content-Type: image/webp",
            ))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "thumbhash": "hash-ours" })),
            )
            .up_to_n_times(1)
            .expect(1)
            .mount(&silo)
            .await;
        // The restore: the original JPEG bytes, sent unchanged. The body is
        // not UTF-8, so it is matched by its bytes.
        let mut restore_body = b"Content-Type: image/jpeg\r\n\r\n".to_vec();
        restore_body.extend_from_slice(JPEG);
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/season-tvdb-3003-2/images/upload"))
            .and(BodyContains(restore_body))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(json!({ "thumbhash": "hash-back" })),
            )
            .expect(1)
            .mount(&silo)
            .await;
        // The series' own poster is never written.
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/series-tvdb-3003/images/upload"))
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&silo)
            .await;

        let client = client();
        let connection = silo_connection(&silo.uri());
        let season = silo_season_content_id("series-tvdb-3003", 2).unwrap();
        let read = client
            .silo_read_item_artwork(&connection, ItemArtworkKind::Season, &season)
            .await
            .unwrap();
        let ItemArtworkRead::Found(original) = read else {
            panic!("expected the season poster, got {read:?}");
        };
        assert_eq!(original.bytes, JPEG);
        assert_eq!(original.tag.as_deref(), Some("hash-original"));
        assert_eq!(
            client
                .silo_upload_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    &season,
                    WEBP.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::Stored {
                tag: Some("hash-ours".into()),
                locked: false,
            }
        );
        assert_eq!(
            client
                .silo_restore_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    &season,
                    original.bytes
                )
                .await
                .unwrap(),
            ItemArtworkUpload::Stored {
                tag: Some("hash-back".into()),
                locked: false,
            }
        );
    }

    #[tokio::test]
    async fn silo_episodes_are_unsupported_and_send_nothing() {
        let silo = MockServer::start().await;
        Mock::given(wiremock::matchers::any())
            .respond_with(ResponseTemplate::new(200))
            .expect(0)
            .mount(&silo)
            .await;
        let client = client();
        let connection = silo_connection(&silo.uri());
        assert_eq!(
            client
                .silo_read_item_artwork(
                    &connection,
                    ItemArtworkKind::Episode,
                    "episode-tvdb-3003-2-1"
                )
                .await
                .unwrap(),
            ItemArtworkRead::Unsupported
        );
        assert_eq!(
            client
                .silo_upload_item_artwork(
                    &connection,
                    ItemArtworkKind::Episode,
                    "episode-tvdb-3003-2-1",
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::Unsupported
        );
    }

    #[tokio::test]
    async fn a_gone_or_refused_silo_season_is_typed() {
        let silo = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/v2/profiles"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "items": [{ "id": "p-parent", "is_primary": true }]
            })))
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/catalog/items/season-tvdb-3003-9"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/v2/catalog/items/season-tvdb-3003-3"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "content_id": "season-tvdb-3003-3"
            })))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/season-tvdb-3003-9/images/upload"))
            .respond_with(ResponseTemplate::new(404).set_body_json(json!({
                "detail": "Item not found"
            })))
            .expect(1)
            .mount(&silo)
            .await;
        Mock::given(method("POST"))
            .and(path("/api/v2/admin/items/season-tvdb-3003-3/images/upload"))
            .respond_with(ResponseTemplate::new(415))
            .expect(1)
            .mount(&silo)
            .await;
        let client = client();
        let connection = silo_connection(&silo.uri());
        assert_eq!(
            client
                .silo_read_item_artwork(&connection, ItemArtworkKind::Season, "season-tvdb-3003-9")
                .await
                .unwrap(),
            ItemArtworkRead::Missing
        );
        // A season without a poster has nothing to keep.
        assert_eq!(
            client
                .silo_read_item_artwork(&connection, ItemArtworkKind::Season, "season-tvdb-3003-3")
                .await
                .unwrap(),
            ItemArtworkRead::Missing
        );
        assert_eq!(
            client
                .silo_upload_item_artwork(
                    &connection,
                    ItemArtworkKind::Season,
                    "season-tvdb-3003-9",
                    JPEG.to_vec()
                )
                .await
                .unwrap(),
            ItemArtworkUpload::NotFound
        );
        let error = client
            .silo_upload_item_artwork(
                &connection,
                ItemArtworkKind::Season,
                "season-tvdb-3003-3",
                WEBP.to_vec(),
            )
            .await
            .unwrap_err();
        assert_eq!(
            error.validation_reason(),
            Some(reasons::PUSH_FORMAT_UNSUPPORTED)
        );
    }

    #[tokio::test]
    async fn a_connection_not_detected_as_silo_makes_no_silo_call() {
        let plain = connection(MediaServerProvider::Jellyfin, "http://127.0.0.1:9");
        assert!(
            client()
                .silo_existing(&plain, &["movie-tmdb-1001".to_string()])
                .await
                .is_err()
        );
    }
}
