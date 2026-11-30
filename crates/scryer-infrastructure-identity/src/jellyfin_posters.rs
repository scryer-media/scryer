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
use scryer_application::overlays::{self, PosterOverlayJellyfinClient, reasons};
use scryer_application::{AppError, AppResult};
use scryer_domain::{MediaServerConnection, MediaServerProvider};
use scryer_outbound_http::generic_reqwest_client;
use serde::Deserialize;
use serde_json::Value;
use url::Url;

use crate::emby::client_authorization;
use crate::jellyfin::JellyfinAuth;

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
    overlays::image_content_type(image).unwrap_or("image/jpeg")
}

/// The primary image tag of each item in a Jellyfin or Emby `Items` answer.
fn primary_tags_from(page: &Value, wanted: &HashSet<&str>) -> HashMap<String, Option<String>> {
    page.get("Items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|item| {
            let id = item.get("Id").and_then(Value::as_str)?;
            wanted.contains(id).then(|| {
                let tag = item
                    .get("ImageTags")
                    .and_then(|tags| tags.get("Primary"))
                    .and_then(Value::as_str)
                    .filter(|tag| !tag.is_empty())
                    .map(str::to_string);
                (id.to_string(), tag)
            })
        })
        .collect()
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
    let text = response.text().await.ok()?;
    serde_json::from_str::<Problem>(&text)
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
    let filename = match content_type {
        "image/png" => "poster.png",
        "image/webp" => "poster.webp",
        "image/avif" => "poster.avif",
        _ => "poster.jpg",
    };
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
        let profiles: Profiles = response
            .json()
            .await
            .map_err(|error| request_error("Silo", error))?;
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
    ) -> AppResult<reqwest::Response> {
        self.client
            .get(silo_endpoint(address, &["catalog", "items", content_id])?)
            .bearer_auth(key)
            .header("Accept", "application/json")
            .header("X-Profile-Id", profile)
            .timeout(REQUEST_TIMEOUT)
            .send()
            .await
            .map_err(|error| request_error("Silo", error))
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
            let page = response
                .json::<Value>()
                .await
                .map_err(|error| request_error(name, error))?;
            let wanted = chunk.iter().map(String::as_str).collect::<HashSet<_>>();
            tags.extend(primary_tags_from(&page, &wanted));
        }
        Ok(tags)
    }

    async fn upload_primary(
        &self,
        connection: &MediaServerConnection,
        item_id: &str,
        image: Vec<u8>,
    ) -> AppResult<()> {
        let name = server_name(connection);
        let key = api_key(connection)?;
        let url = upload_url(&server_base(connection)?, item_id)?;
        let response = authorize(self.client.post(url), connection, key)
            .header("Content-Type", image_content_type(&image))
            .timeout(UPLOAD_TIMEOUT)
            .body(base64::engine::general_purpose::STANDARD.encode(&image))
            .send()
            .await
            .map_err(|error| request_error(name, error))?;
        let status = response.status();
        if !status.is_success() {
            return Err(status_error(name, "store a poster", status));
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
            let page: CatalogItems = response
                .json()
                .await
                .map_err(|error| request_error("Silo", error))?;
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
        let profile = self.silo_profile(address, key).await?;
        let mut response = self.silo_item(address, key, content_id, &profile).await?;
        if response.status() == StatusCode::UNPROCESSABLE_ENTITY {
            // The cached profile may be gone; read the profiles again once.
            self.forget_silo_profile(address, key);
            let profile = self.silo_profile(address, key).await?;
            response = self.silo_item(address, key, content_id, &profile).await?;
        }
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
        let detail: ItemDetail = response
            .json()
            .await
            .map_err(|error| request_error("Silo", error))?;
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
        let (content_type, body) = poster_form(&image);
        let response = self
            .client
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
            .map_err(|error| request_error("Silo", error))?;
        let status = response.status();
        if !status.is_success() {
            return Err(silo_status_error(
                "store a poster",
                status,
                problem_detail(response).await,
            ));
        }
        let applied: Applied = response
            .json()
            .await
            .map_err(|error| request_error("Silo", error))?;
        Ok(Some(applied.thumbhash).filter(|hash| !hash.is_empty()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{body_string, header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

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
