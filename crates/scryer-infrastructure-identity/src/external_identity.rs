use std::collections::HashSet;

use async_trait::async_trait;
use quick_xml::events::{BytesStart, Event};
use reqwest::StatusCode;
use scryer_application::{
    AppError, AppResult, EmbyApiKeyExchange, EmbyApiKeyExchangeCleanup, EmbyAvatar,
    EmbyConnectIdentityVerification, EmbyConnectServer, EmbyServerIdentity, EmbyServerUser,
    ExternalIdentityVerifier, JellyfinServerUser, MediaServerCatalogItem,
    MediaServerCatalogItemKind, PlexServerDiscovery, PlexServerUser, VerifiedExternalIdentity,
    canonicalize_jellyfin_user_id,
};
use scryer_codec::json::lenient::{Id, List, Object, OptionalObject, Signed, Text};
use scryer_codec::lenient_object;
use scryer_codec::xml;
use scryer_domain::{
    ExternalAccountProvider, ExternalId, MediaServerConnection, MediaServerProvider,
};
use scryer_outbound_http::{generic_reqwest_client, no_redirect_reqwest_client};

use crate::catalog_paging::{CatalogPager, CatalogScanLimits, read_catalog_json};
use crate::jellyfin::{self, JellyfinAuth};
use serde::Deserialize;
use url::Url;

pub(crate) const PLEX_BASE_URL: &str = "https://plex.tv";
const SCRYER_PRODUCT: &str = "Scryer";
/// An authentication reply, server info, an account or an API key list: each
/// is kilobytes.
const SMALL_JSON_RESPONSE_MAX_BYTES: usize = 4 * 1024 * 1024;
/// A server's user list: a few KiB per user with policy and configuration,
/// so this holds thousands of users.
const USER_LIST_RESPONSE_MAX_BYTES: usize = 32 * 1024 * 1024;
/// Plex resource and user listings: one element per server, device or user.
const PLEX_XML_RESPONSE_MAX_BYTES: usize = 32 * 1024 * 1024;

pub struct HttpExternalIdentityVerifier {
    client: reqwest::Client,
    plex_base_url: Url,
    emby_connect_base_url: Url,
}

impl HttpExternalIdentityVerifier {
    pub fn new() -> Self {
        Self {
            client: generic_reqwest_client(),
            plex_base_url: Url::parse(PLEX_BASE_URL).expect("valid Plex base URL"),
            emby_connect_base_url: Url::parse("https://connect.emby.media/service/")
                .expect("valid Emby Connect base URL"),
        }
    }
}

impl Default for HttpExternalIdentityVerifier {
    fn default() -> Self {
        Self::new()
    }
}

impl HttpExternalIdentityVerifier {
    #[cfg(test)]
    fn with_plex_base_url(plex_base_url: Url) -> Self {
        Self {
            client: generic_reqwest_client(),
            plex_base_url,
            emby_connect_base_url: Url::parse("https://connect.emby.media/service/")
                .expect("valid Emby Connect base URL"),
        }
    }

    fn plex_url(&self, path: &str) -> AppResult<Url> {
        self.plex_base_url
            .join(path.trim_start_matches('/'))
            .map_err(|error| AppError::Repository(format!("invalid Plex endpoint URL: {error}")))
    }

    async fn find_jellyfin_api_key(
        &self,
        keys_url: &Url,
        admin_token: &str,
        device_id: &str,
        app_name: &str,
    ) -> AppResult<Option<String>> {
        let response = self
            .client
            .get(keys_url.clone())
            .header("Accept", "application/json")
            .jellyfin_auth(admin_token, Some(device_id))
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to list Jellyfin API keys: {error}"))
            })?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::JellyfinReason::ApiKeyListAccessDenied,
                    "Jellyfin admin token cannot list API keys",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Jellyfin API key listing failed with status {status}"
                )));
            }
        }

        let keys: JellyfinApiKeyQueryResult =
            scryer_outbound_http::read_json(response, SMALL_JSON_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| {
                    AppError::Repository(format!("invalid Jellyfin API key list response: {error}"))
                })?;
        Ok(keys
            .items
            .into_iter()
            .filter(|key| {
                key.app_name
                    .as_deref()
                    .is_some_and(|name| name.eq_ignore_ascii_case(app_name))
            })
            .filter_map(|key| {
                let token = key.access_token?.trim().to_string();
                (!token.is_empty()).then_some((key.date_created.unwrap_or_default(), token))
            })
            .max_by(|left, right| left.0.cmp(&right.0))
            .map(|(_, token)| token))
    }
}

#[async_trait]
impl ExternalIdentityVerifier for HttpExternalIdentityVerifier {
    async fn scan_media_server_catalog(
        &self,
        connection: &MediaServerConnection,
    ) -> AppResult<Vec<MediaServerCatalogItem>> {
        scan_media_server_catalog(self, connection, false).await
    }

    async fn scan_media_server_catalog_incremental(
        &self,
        connection: &MediaServerConnection,
    ) -> AppResult<Vec<MediaServerCatalogItem>> {
        scan_media_server_catalog(self, connection, true).await
    }

    async fn refresh_media_server_paths(
        &self,
        connection: &MediaServerConnection,
        paths: &[String],
    ) -> AppResult<()> {
        refresh_media_server_paths(self, connection, paths).await
    }

    async fn verify_plex(
        &self,
        connection_id: &str,
        machine_id: Option<&str>,
        plex_auth_token: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        let connection_id = connection_id.trim();
        let token = plex_auth_token.trim();
        if token.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::PlexReason::AuthTokenRequired,
                "Plex auth token is required",
            ));
        }

        let account_response = self
            .client
            .get(self.plex_url("users/account.json")?)
            .header("Accept", "application/json")
            .header("X-Plex-Token", token)
            .send()
            .await
            .map_err(|error| AppError::Repository(format!("failed to reach Plex: {error}")))?;

        match account_response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::PlexReason::AuthTokenInvalid,
                    "invalid Plex auth token",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Plex account validation failed with status {status}"
                )));
            }
        }

        let account: Object<PlexAccountResponse> =
            scryer_outbound_http::read_json(account_response, SMALL_JSON_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| {
                    AppError::Repository(format!("invalid Plex account response: {error}"))
                })?;
        let user = account.into_inner().user.into_inner().ok_or_else(|| {
            AppError::Repository("Plex account response did not include a user".into())
        })?;
        let title = scalar_text(user.title);
        let external_user_id = scalar_text(user.id)
            .or_else(|| scalar_text(user.uuid))
            .ok_or_else(|| {
                AppError::Repository("Plex account response did not include a user id".into())
            })?;
        let username = scalar_text(user.username)
            .or_else(|| title.clone())
            .or_else(|| scalar_text(user.email))
            .unwrap_or_else(|| external_user_id.clone());
        let display_name = title.or_else(|| Some(username.clone()));
        let avatar_url = scalar_text(user.thumb);

        if let Some(machine_id) = machine_id.map(str::trim).filter(|value| !value.is_empty()) {
            let resources_response = self
                .client
                .get(self.plex_url("api/resources?includeHttps=1")?)
                .header("Accept", "application/xml")
                .header("X-Plex-Token", token)
                .send()
                .await
                .map_err(|error| {
                    AppError::Repository(format!("failed to reach Plex resources: {error}"))
                })?;
            match resources_response.status() {
                StatusCode::OK => {}
                StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                    return Err(AppError::unauthorized_reason(
                        crate::error_reasons::PlexReason::AuthTokenInvalid,
                        "invalid Plex auth token",
                    ));
                }
                status => {
                    return Err(AppError::Repository(format!(
                        "Plex resources validation failed with status {status}"
                    )));
                }
            }
            let resources_xml =
                scryer_outbound_http::read_text(resources_response, PLEX_XML_RESPONSE_MAX_BYTES)
                    .await
                    .map_err(|error| {
                        AppError::Repository(format!("invalid Plex resources response: {error}"))
                    })?;
            if !plex_resources_include_machine(&resources_xml, machine_id)? {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::PlexReason::ServerAccessDenied,
                    "Plex account does not have access to the configured server",
                ));
            }
        }

        Ok(VerifiedExternalIdentity {
            provider: ExternalAccountProvider::Plex,
            connection_id: connection_id.to_string(),
            external_user_id,
            username,
            display_name,
            avatar_url,
            // Plex verifies through a PIN exchange, so no password fact exists.
            remote_password_configured: None,
        })
    }

    async fn discover_plex_servers(
        &self,
        plex_auth_token: &str,
    ) -> AppResult<Vec<PlexServerDiscovery>> {
        let token = plex_auth_token.trim();
        if token.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::PlexReason::AuthTokenRequired,
                "Plex auth token is required",
            ));
        }
        let resources_response = self
            .client
            .get(self.plex_url("api/resources?includeHttps=1")?)
            .header("Accept", "application/xml")
            .header("X-Plex-Token", token)
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to reach Plex resources: {error}"))
            })?;
        match resources_response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::PlexReason::AuthTokenInvalid,
                    "invalid Plex auth token",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Plex resources discovery failed with status {status}"
                )));
            }
        }
        let resources_xml =
            scryer_outbound_http::read_text(resources_response, PLEX_XML_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| {
                    AppError::Repository(format!("invalid Plex resources response: {error}"))
                })?;
        plex_server_discoveries(&resources_xml)
    }

    async fn verify_jellyfin(
        &self,
        connection_id: &str,
        base_url: &str,
        username: &str,
        password: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        let base_url = jellyfin_base_url(base_url)?;
        let auth_url = base_url.join("Users/AuthenticateByName").map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::JellyfinReason::AuthenticationUrlInvalid,
                format!("Jellyfin authentication URL is invalid: {error}"),
            )
        })?;

        let response = self
            .client
            .post(auth_url)
            .header(
                "Authorization",
                jellyfin::login_authorization(connection_id),
            )
            .header("Accept", "application/json")
            .json(&JellyfinAuthRequest { username, password })
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to reach Jellyfin connection: {error}"))
            })?;

        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::JellyfinReason::CredentialsInvalid,
                    "invalid Jellyfin credentials",
                ));
            }
            StatusCode::BAD_REQUEST => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::JellyfinReason::CredentialsInvalid,
                    "invalid Jellyfin credentials",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Jellyfin authentication failed with status {status}"
                )));
            }
        }

        let auth: JellyfinAuthResponse =
            scryer_outbound_http::read_json(response, SMALL_JSON_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| {
                    AppError::Repository(format!(
                        "invalid Jellyfin authentication response: {error}"
                    ))
                })?;
        // Read before `auth.user.name` is moved out below.
        // Reported, not enforced: linking a passwordless Jellyfin account is
        // allowed. Only the login use case refuses one.
        let remote_password_configured = jellyfin_remote_password_configured(&auth.user);
        let remote_username = auth
            .user
            .name
            .unwrap_or_else(|| username.trim().to_string());
        let avatar_url = jellyfin_user_avatar_url(
            &base_url,
            &auth.user.id,
            auth.user.primary_image_tag.as_deref(),
        );

        Ok(VerifiedExternalIdentity {
            provider: ExternalAccountProvider::Jellyfin,
            connection_id: connection_id.trim().to_string(),
            external_user_id: auth.user.id,
            username: remote_username.clone(),
            display_name: Some(remote_username),
            avatar_url,
            remote_password_configured,
        })
    }

    async fn detect_silo_server(&self, silo_api_url: &str) -> AppResult<Option<String>> {
        #[derive(Deserialize)]
        struct SiloSystemInfo {
            #[serde(default)]
            api_major: Option<i64>,
        }
        #[derive(Deserialize)]
        struct SiloIdentity {
            #[serde(default)]
            server_id: Option<String>,
        }
        let base = silo_api_url.trim().trim_end_matches('/');
        let Some(info) =
            silo_get_json::<SiloSystemInfo>(&self.client, base, "/api/v2/system/info").await?
        else {
            return Ok(None);
        };
        if info.api_major != Some(2) {
            return Ok(None);
        }
        let Some(identity) =
            silo_get_json::<SiloIdentity>(&self.client, base, "/api/v2/system/identity").await?
        else {
            return Ok(None);
        };
        Ok(identity
            .server_id
            .as_deref()
            .map(str::trim)
            .filter(|id| !id.is_empty())
            .map(str::to_string))
    }

    async fn test_jellyfin_connection(&self, base_url: &str) -> AppResult<()> {
        let base_url = jellyfin_base_url(base_url)?;
        let info_url = base_url.join("System/Info/Public").map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::JellyfinReason::SystemInfoUrlInvalid,
                format!("Jellyfin system info URL is invalid: {error}"),
            )
        })?;
        let response = self
            .client
            .get(info_url)
            .header("Accept", "application/json")
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to reach Jellyfin connection: {error}"))
            })?;

        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "Jellyfin connection test failed with status {}",
                response.status()
            )));
        }

        let info: JellyfinPublicInfo =
            scryer_outbound_http::read_json(response, SMALL_JSON_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| {
                    AppError::Repository(format!("invalid Jellyfin system info response: {error}"))
                })?;
        let product_name = info
            .product_name
            .as_deref()
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::JellyfinReason::ServerNotRecognized,
                    "the supplied URL did not identify itself as a Jellyfin server",
                )
            })?;
        if !product_name.to_ascii_lowercase().contains("jellyfin") {
            return Err(AppError::validation_refused(
                crate::error_reasons::JellyfinReason::ServerNotRecognized,
                "the supplied URL did not identify itself as a Jellyfin server",
            ));
        }
        Ok(())
    }

    async fn test_jellyfin_api_key(&self, base_url: &str, api_key: &str) -> AppResult<()> {
        let base_url = jellyfin_base_url(base_url)?;
        let users_url = base_url.join("Users").map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::JellyfinReason::UsersUrlInvalid,
                format!("Jellyfin users URL is invalid: {error}"),
            )
        })?;
        let response = self
            .client
            .get(users_url)
            .header("Accept", "application/json")
            .jellyfin_auth(api_key.trim(), None)
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to validate Jellyfin API key: {error}"))
            })?;

        match response.status() {
            StatusCode::OK => Ok(()),
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(AppError::unauthorized_reason(
                crate::error_reasons::JellyfinReason::ApiKeyUserListAccessDenied,
                "Jellyfin API key is invalid or does not have user-list access",
            )),
            status => Err(AppError::Repository(format!(
                "Jellyfin API key validation failed with status {status}"
            ))),
        }
    }

    async fn exchange_jellyfin_admin_api_key(
        &self,
        connection_id: &str,
        base_url: &str,
        username: &str,
        password: &str,
    ) -> AppResult<String> {
        let base_url = jellyfin_base_url(base_url)?;
        let device_id = jellyfin::device_id(connection_id);
        let auth_url = base_url.join("Users/AuthenticateByName").map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::JellyfinReason::AuthenticationUrlInvalid,
                format!("Jellyfin authentication URL is invalid: {error}"),
            )
        })?;
        let response = self
            .client
            .post(auth_url)
            .header(
                "Authorization",
                jellyfin::login_authorization(connection_id),
            )
            .header("Accept", "application/json")
            .json(&JellyfinAuthRequest { username, password })
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to reach Jellyfin connection: {error}"))
            })?;

        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::JellyfinReason::AdminCredentialsInvalid,
                    "invalid Jellyfin admin credentials",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Jellyfin admin authentication failed with status {status}"
                )));
            }
        }

        let auth: JellyfinAuthResponse =
            scryer_outbound_http::read_json(response, SMALL_JSON_RESPONSE_MAX_BYTES)
                .await
                .map_err(|error| {
                    AppError::Repository(format!(
                        "invalid Jellyfin authentication response: {error}"
                    ))
                })?;
        if !auth
            .user
            .policy
            .as_ref()
            .is_some_and(|policy| policy.is_administrator)
        {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::JellyfinReason::AdministratorRequired,
                "Jellyfin account must be an administrator to create a Scryer API key",
            ));
        }
        let Some(token) = auth
            .access_token
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
        else {
            return Err(AppError::Repository(
                "Jellyfin did not return an admin access token; paste an API key manually".into(),
            ));
        };

        let keys_url = base_url.join("Auth/Keys").map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::JellyfinReason::ApiKeyUrlInvalid,
                format!("Jellyfin API key URL is invalid: {error}"),
            )
        })?;
        if let Some(existing) = self
            .find_jellyfin_api_key(&keys_url, token, &device_id, SCRYER_PRODUCT)
            .await?
        {
            return Ok(existing);
        }

        let response = self
            .client
            .post(keys_url.clone())
            .header("Accept", "application/json")
            .jellyfin_auth(token, Some(&device_id))
            .query(&[("app", SCRYER_PRODUCT)])
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to create Jellyfin API key: {error}"))
            })?;
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "Jellyfin did not create a usable API key (status {}); paste an API key manually",
                response.status()
            )));
        }

        self.find_jellyfin_api_key(&keys_url, token, &device_id, SCRYER_PRODUCT)
            .await?
            .ok_or_else(|| {
                AppError::Repository(
                    "Jellyfin created an API key but did not expose it through Auth/Keys; paste an API key manually".into(),
                )
            })
    }

    async fn list_jellyfin_users(
        &self,
        base_url: &str,
        api_key: &str,
        search: Option<&str>,
    ) -> AppResult<Vec<JellyfinServerUser>> {
        let base_url = jellyfin_base_url(base_url)?;
        let users_url = base_url.join("Users").map_err(|error| {
            AppError::validation_refused(
                crate::error_reasons::JellyfinReason::UsersUrlInvalid,
                format!("Jellyfin users URL is invalid: {error}"),
            )
        })?;
        let response = self
            .client
            .get(users_url)
            .header("Accept", "application/json")
            .jellyfin_auth(api_key.trim(), None)
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to list Jellyfin users: {error}"))
            })?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::JellyfinReason::UserListAccessDenied,
                    "Jellyfin API key is invalid or cannot list users",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Jellyfin user listing failed with status {status}"
                )));
            }
        }

        let mut users = scryer_outbound_http::read_json::<Vec<JellyfinUser>>(
            response,
            USER_LIST_RESPONSE_MAX_BYTES,
        )
        .await
        .map_err(|error| {
            AppError::Repository(format!("invalid Jellyfin user list response: {error}"))
        })?
        .into_iter()
        .map(|user| {
            let avatar_url =
                jellyfin_user_avatar_url(&base_url, &user.id, user.primary_image_tag.as_deref());
            let username = user.name.unwrap_or_else(|| user.id.clone());
            JellyfinServerUser {
                id: user.id,
                username: username.clone(),
                display_name: Some(username),
                avatar_url,
            }
        })
        .collect::<Vec<_>>();
        if let Some(search) = search.map(str::trim).filter(|value| !value.is_empty()) {
            let search = search.to_ascii_lowercase();
            users.retain(|user| {
                user.username.to_ascii_lowercase().contains(&search)
                    || user.id.to_ascii_lowercase().contains(&search)
            });
        }
        Ok(users)
    }

    async fn verify_jellyfin_user_with_api_key(
        &self,
        connection_id: &str,
        base_url: &str,
        api_key: &str,
        canonical_user_id: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        const MAX_RESPONSE_BYTES: usize = 64 * 1024;
        const TIMEOUT: std::time::Duration = std::time::Duration::from_secs(10);

        let canonical_user_id =
            canonicalize_jellyfin_user_id(canonical_user_id).ok_or_else(|| {
                AppError::validation_refused(
                    crate::error_reasons::JellyfinReason::UserIdInvalid,
                    "Jellyfin user ID is invalid",
                )
            })?;
        let api_key = api_key.trim();
        if api_key.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::JellyfinReason::ApiKeyUnavailable,
                "Jellyfin API key is unavailable",
            ));
        }
        let base_url = jellyfin_base_url(base_url)?;
        let user_url = base_url
            .join(&format!("Users/{canonical_user_id}"))
            .map_err(|error| {
                AppError::validation_refused(
                    crate::error_reasons::JellyfinReason::UserUrlInvalid,
                    format!("Jellyfin user URL is invalid: {error}"),
                )
            })?;
        let response = tokio::time::timeout(
            TIMEOUT,
            no_redirect_reqwest_client()
                .get(user_url)
                .header("Accept", "application/json")
                .jellyfin_auth(api_key, Some(&jellyfin::device_id(connection_id)))
                .send(),
        )
        .await
        .map_err(|_| AppError::Repository("Jellyfin identity request timed out".into()))?
        .map_err(|error| {
            AppError::Repository(format!("failed to reach Jellyfin connection: {error}"))
        })?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::JellyfinReason::UserVerificationFailed,
                    "Jellyfin user verification failed",
                ));
            }
            status if status.is_redirection() => {
                return Err(AppError::Repository(
                    "Jellyfin identity response redirected".into(),
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Jellyfin user verification failed with status {status}"
                )));
            }
        }
        let body = tokio::time::timeout(
            TIMEOUT,
            scryer_outbound_http::read_body_bounded(response, MAX_RESPONSE_BYTES),
        )
        .await
        .map_err(|_| AppError::Repository("Jellyfin identity response timed out".into()))?
        .map_err(|error| match error {
            scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                AppError::Repository("Jellyfin identity response is too large".into())
            }
            scryer_outbound_http::BoundedBodyError::Read(error) => AppError::Repository(format!(
                "failed to read Jellyfin identity response: {error}"
            )),
        })?;
        let user = scryer_codec::json::from_slice::<JellyfinUser>(&body).map_err(|error| {
            AppError::Repository(format!("invalid Jellyfin identity response: {error}"))
        })?;
        let verified_user_id = canonicalize_jellyfin_user_id(&user.id).ok_or_else(|| {
            AppError::unauthorized_reason(
                crate::error_reasons::JellyfinReason::UserVerificationFailed,
                "Jellyfin user verification failed",
            )
        })?;
        if verified_user_id != canonical_user_id {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::JellyfinReason::UserVerificationFailed,
                "Jellyfin user verification failed",
            ));
        }
        let username = user.name.clone().unwrap_or_else(|| user.id.clone());
        Ok(VerifiedExternalIdentity {
            provider: ExternalAccountProvider::Jellyfin,
            connection_id: connection_id.trim().to_string(),
            external_user_id: verified_user_id,
            display_name: Some(username.clone()),
            username,
            avatar_url: jellyfin_user_avatar_url(
                &base_url,
                &user.id,
                user.primary_image_tag.as_deref(),
            ),
            remote_password_configured: jellyfin_remote_password_configured(&user),
        })
    }

    async fn resolve_emby_api_base(
        &self,
        connection_id: &str,
        base_url: &str,
    ) -> AppResult<EmbyServerIdentity> {
        super::emby::resolve_api_base(&self.client, connection_id, base_url).await
    }

    async fn test_emby_api_key(
        &self,
        connection_id: &str,
        base_url: &str,
        api_key: &str,
        expected_server_id: Option<&str>,
    ) -> AppResult<EmbyServerIdentity> {
        super::emby::test_api_key(
            &self.client,
            connection_id,
            base_url,
            api_key,
            expected_server_id,
        )
        .await
    }

    async fn exchange_emby_local_admin_api_key(
        &self,
        connection_id: &str,
        base_url: &str,
        username: &str,
        password: &str,
    ) -> AppResult<EmbyApiKeyExchange> {
        super::emby::exchange_local_admin_api_key(
            &self.client,
            connection_id,
            base_url,
            username,
            password,
        )
        .await
    }

    async fn discover_emby_connect_servers(
        &self,
        username_or_email: &str,
        password: &str,
    ) -> AppResult<Vec<EmbyConnectServer>> {
        super::emby::discover_connect_servers(
            &self.client,
            &self.emby_connect_base_url,
            username_or_email,
            password,
        )
        .await
    }

    async fn exchange_emby_connect_admin_api_key(
        &self,
        connection_id: &str,
        base_url: &str,
        server_id: &str,
        username_or_email: &str,
        password: &str,
    ) -> AppResult<EmbyApiKeyExchange> {
        super::emby::exchange_connect_admin_api_key(
            &self.client,
            &self.emby_connect_base_url,
            connection_id,
            base_url,
            server_id,
            username_or_email,
            password,
        )
        .await
    }

    async fn finish_emby_api_key_exchange(
        &self,
        connection_id: &str,
        cleanup: EmbyApiKeyExchangeCleanup,
        compensate_created_key: bool,
    ) {
        super::emby::finish_api_key_exchange(
            &self.client,
            connection_id,
            cleanup,
            compensate_created_key,
        )
        .await;
    }

    async fn verify_emby_local_identity(
        &self,
        connection_id: &str,
        base_url: &str,
        expected_server_id: &str,
        username: &str,
        password: &str,
    ) -> AppResult<VerifiedExternalIdentity> {
        super::emby::verify_local_identity(
            &self.client,
            connection_id,
            base_url,
            expected_server_id,
            username,
            password,
        )
        .await
    }

    async fn verify_emby_connect_identity(
        &self,
        connection_id: &str,
        base_url: &str,
        expected_server_id: &str,
        username_or_email: &str,
        password: &str,
    ) -> AppResult<EmbyConnectIdentityVerification> {
        super::emby::verify_connect_identity(
            &self.client,
            &self.emby_connect_base_url,
            connection_id,
            base_url,
            expected_server_id,
            username_or_email,
            password,
        )
        .await
    }

    async fn test_emby_connect_identity(
        &self,
        connection_id: &str,
        base_url: &str,
        expected_server_id: &str,
        username_or_email: &str,
        password: &str,
    ) -> AppResult<EmbyConnectIdentityVerification> {
        self.verify_emby_connect_identity(
            connection_id,
            base_url,
            expected_server_id,
            username_or_email,
            password,
        )
        .await
    }

    async fn list_emby_users(
        &self,
        connection_id: &str,
        base_url: &str,
        api_key: &str,
        search: Option<&str>,
    ) -> AppResult<Vec<EmbyServerUser>> {
        super::emby::list_users(&self.client, connection_id, base_url, api_key, search).await
    }

    async fn fetch_emby_user_avatar(
        &self,
        _connection_id: &str,
        base_url: &str,
        api_key: &str,
        user_id: &str,
        image_tag: &str,
    ) -> AppResult<Option<EmbyAvatar>> {
        super::emby::fetch_avatar(&self.client, base_url, api_key, user_id, image_tag).await
    }

    async fn list_plex_users(
        &self,
        plex_auth_token: &str,
        search: Option<&str>,
    ) -> AppResult<Vec<PlexServerUser>> {
        let token = plex_auth_token.trim();
        if token.is_empty() {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::PlexReason::AuthTokenRequired,
                "Plex auth token is required",
            ));
        }
        let response = self
            .client
            .get(self.plex_url("api/users/")?)
            .header("Accept", "application/xml")
            .header("X-Plex-Token", token)
            .send()
            .await
            .map_err(|error| AppError::Repository(format!("failed to list Plex users: {error}")))?;
        match response.status() {
            StatusCode::OK => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::PlexReason::UserListAccessDenied,
                    "Plex token is invalid or cannot list users",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Plex user listing failed with status {status}"
                )));
            }
        }

        let users_xml = scryer_outbound_http::read_text(response, PLEX_XML_RESPONSE_MAX_BYTES)
            .await
            .map_err(|error| {
                AppError::Repository(format!("invalid Plex user list response: {error}"))
            })?;
        plex_server_users(&users_xml, search)
    }
}

#[derive(serde::Serialize)]
struct JellyfinAuthRequest<'a> {
    #[serde(rename = "Username")]
    username: &'a str,
    #[serde(rename = "Pw")]
    password: &'a str,
}

#[derive(Deserialize)]
struct JellyfinPublicInfo {
    #[serde(rename = "ProductName")]
    product_name: Option<String>,
}

#[derive(Deserialize)]
struct JellyfinAuthResponse {
    #[serde(rename = "User")]
    user: JellyfinUser,
    #[serde(rename = "AccessToken")]
    access_token: Option<String>,
}

#[derive(Deserialize)]
struct JellyfinApiKeyQueryResult {
    #[serde(rename = "Items")]
    items: Vec<JellyfinApiKeyInfo>,
}

#[derive(Deserialize)]
struct JellyfinApiKeyInfo {
    #[serde(rename = "AccessToken")]
    access_token: Option<String>,
    #[serde(rename = "AppName")]
    app_name: Option<String>,
    #[serde(rename = "DateCreated")]
    date_created: Option<String>,
}

#[derive(Deserialize)]
struct JellyfinUser {
    #[serde(rename = "Id")]
    id: String,
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "PrimaryImageTag")]
    primary_image_tag: Option<String>,
    #[serde(rename = "Policy")]
    policy: Option<JellyfinUserPolicy>,
    #[serde(rename = "HasPassword")]
    has_password: Option<bool>,
    #[serde(rename = "HasConfiguredPassword")]
    has_configured_password: Option<bool>,
}

/// Jellyfin reports both flags as `false` for an account with no password, and
/// both as `true` once one is set. Treat an explicit `false` from either as
/// "no password", and absence of both as unknown so servers that omit the
/// fields keep working.
fn jellyfin_remote_password_configured(user: &JellyfinUser) -> Option<bool> {
    match (user.has_password, user.has_configured_password) {
        (None, None) => None,
        (has_password, has_configured_password) => {
            Some(has_password.unwrap_or(true) && has_configured_password.unwrap_or(true))
        }
    }
}

#[derive(Deserialize)]
struct JellyfinUserPolicy {
    #[serde(rename = "IsAdministrator")]
    is_administrator: bool,
}

fn jellyfin_base_url(base_url: &str) -> AppResult<Url> {
    let mut base_url = Url::parse(base_url).map_err(|error| {
        AppError::validation_refused(
            crate::error_reasons::JellyfinReason::BaseUrlInvalid,
            format!("Jellyfin base URL is invalid: {error}"),
        )
    })?;
    if base_url.query().is_some() || base_url.fragment().is_some() {
        return Err(AppError::validation_refused(
            crate::error_reasons::JellyfinReason::BaseUrlQueryFragmentForbidden,
            "Jellyfin connection base URL must not include a query or fragment",
        ));
    }
    if !base_url.path().ends_with('/') {
        base_url.set_path(&format!("{}/", base_url.path()));
    }
    Ok(base_url)
}

fn jellyfin_user_avatar_url(
    base_url: &Url,
    user_id: &str,
    primary_image_tag: Option<&str>,
) -> Option<String> {
    let tag = primary_image_tag
        .map(str::trim)
        .filter(|value| !value.is_empty())?;
    let mut image_url = base_url
        .join(&format!("Users/{user_id}/Images/Primary"))
        .ok()?;
    image_url.query_pairs_mut().append_pair("tag", tag);
    Some(image_url.to_string())
}

/// Reads one Silo API document; an unreachable status or an answer of
/// another shape means the URL is not a Silo server.
async fn silo_get_json<T: serde::de::DeserializeOwned + Send + 'static>(
    client: &reqwest::Client,
    base: &str,
    path: &str,
) -> AppResult<Option<T>> {
    let response = client
        .get(format!("{base}{path}"))
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|error| AppError::Repository(format!("failed to reach the Silo API: {error}")))?;
    if !response.status().is_success() {
        return Ok(None);
    }
    Ok(
        scryer_outbound_http::read_json(response, SMALL_JSON_RESPONSE_MAX_BYTES)
            .await
            .ok(),
    )
}

lenient_object! {
    /// `users/account.json`: only the user fields Scryer reads. A `user` that is
    /// not an object is reported as missing.
    struct PlexAccountResponse (exact) {
        user: OptionalObject<PlexAccountUser> = "user",
    }
}

lenient_object! {
    /// Plex sends ids as numbers and names as strings; each field takes either.
    struct PlexAccountUser (exact) {
        id: Id = "id",
        uuid: Id = "uuid",
        username: Id = "username",
        title: Id = "title",
        email: Id = "email",
        thumb: Id = "thumb",
    }
}

/// A Plex string (trimmed, non-empty) or number as text.
fn scalar_text(value: Id) -> Option<String> {
    let value = value.into_inner()?;
    let trimmed = value.trim();
    if trimmed.len() == value.len() {
        return (!value.is_empty()).then_some(value);
    }
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}

struct ParsedPlexServerUser {
    user: PlexServerUser,
    email: Option<String>,
}

fn plex_server_users(users_xml: &str, search: Option<&str>) -> AppResult<Vec<PlexServerUser>> {
    let mut users = Vec::new();
    let mut reader = xml::reader_bounded(users_xml.as_bytes(), plex_xml_limits())
        .map_err(|error| AppError::Repository(format!("invalid Plex users XML: {error}")))?;
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) | Ok(Event::Empty(element)) => {
                if element.name().as_ref() != "User" {
                    continue;
                }
                let mut id = None;
                let mut username = None;
                let mut title = None;
                let mut email = None;
                let mut thumb = None;
                for attribute in element.attributes() {
                    let attribute = attribute.map_err(|error| {
                        AppError::Repository(format!("invalid Plex users XML: {error}"))
                    })?;
                    // Every value is decoded, so a malformed one anywhere on
                    // the element fails the listing.
                    let value = xml::attr_value(&attribute).map_err(|error| {
                        AppError::Repository(format!("invalid Plex users XML: {error}"))
                    })?;
                    let value = value.trim();
                    if value.is_empty() {
                        continue;
                    }
                    let slot = match attribute.key.as_ref() {
                        "id" => &mut id,
                        "username" => &mut username,
                        "title" => &mut title,
                        "email" => &mut email,
                        "thumb" => &mut thumb,
                        _ => continue,
                    };
                    *slot = Some(value.to_string());
                }

                let Some(id) = id else {
                    continue;
                };
                let username = username
                    .or_else(|| title.clone())
                    .or_else(|| email.clone())
                    .unwrap_or_else(|| id.clone());
                let display_name = title.clone().or_else(|| Some(username.clone()));
                users.push(ParsedPlexServerUser {
                    user: PlexServerUser {
                        id,
                        username,
                        display_name,
                        avatar_url: thumb,
                    },
                    email,
                });
            }
            Ok(Event::Eof) => {
                if let Some(search) = search.map(str::trim).filter(|value| !value.is_empty()) {
                    let search = search.to_ascii_lowercase();
                    users.retain(|entry| {
                        [
                            entry.user.id.as_str(),
                            entry.user.username.as_str(),
                            entry.user.display_name.as_deref().unwrap_or_default(),
                            entry.email.as_deref().unwrap_or_default(),
                        ]
                        .into_iter()
                        .any(|value| value.to_ascii_lowercase().contains(&search))
                    });
                }
                let mut users = users
                    .into_iter()
                    .map(|entry| entry.user)
                    .collect::<Vec<_>>();
                users.sort_by(|left, right| {
                    left.username
                        .to_ascii_lowercase()
                        .cmp(&right.username.to_ascii_lowercase())
                        .then_with(|| left.id.cmp(&right.id))
                });
                return Ok(users);
            }
            Err(error) => {
                return Err(AppError::Repository(format!(
                    "invalid Plex users XML: {error}"
                )));
            }
            _ => {}
        }
    }
}

fn plex_server_discoveries(resources_xml: &str) -> AppResult<Vec<PlexServerDiscovery>> {
    let mut servers = Vec::new();
    let mut reader = xml::reader_bounded(resources_xml.as_bytes(), plex_xml_limits())
        .map_err(|error| AppError::Repository(format!("invalid Plex resources XML: {error}")))?;
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) | Ok(Event::Empty(element)) => {
                if element.name().as_ref() == "Device"
                    && let Some(device) = parse_plex_device(&element)?
                {
                    servers.push(device.into_discovery());
                }
            }
            Ok(Event::Eof) => {
                servers.sort_by(|left, right| {
                    left.name
                        .to_ascii_lowercase()
                        .cmp(&right.name.to_ascii_lowercase())
                        .then_with(|| left.id.cmp(&right.id))
                });
                servers.dedup_by(|left, right| left.id == right.id);
                return Ok(servers);
            }
            Err(error) => {
                return Err(AppError::Repository(format!(
                    "invalid Plex resources XML: {error}"
                )));
            }
            _ => {}
        }
    }
}

struct PendingPlexServerDiscovery {
    id: String,
    name: String,
}

impl PendingPlexServerDiscovery {
    fn into_discovery(self) -> PlexServerDiscovery {
        PlexServerDiscovery {
            id: self.id,
            name: self.name,
        }
    }
}

fn parse_plex_device(element: &BytesStart<'_>) -> AppResult<Option<PendingPlexServerDiscovery>> {
    let mut machine_id = None;
    let mut name = None;
    let mut product = None;
    let mut provides = None;
    for attribute in element.attributes() {
        let attribute = attribute.map_err(|error| {
            AppError::Repository(format!("invalid Plex resources XML: {error}"))
        })?;
        let value = xml::attr_value(&attribute).map_err(|error| {
            AppError::Repository(format!("invalid Plex resources XML: {error}"))
        })?;
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        let slot = match attribute.key.as_ref() {
            "machineIdentifier" | "clientIdentifier" => &mut machine_id,
            "name" => &mut name,
            "product" => &mut product,
            "provides" => &mut provides,
            _ => continue,
        };
        *slot = Some(value.to_string());
    }
    if provides
        .as_deref()
        .is_some_and(|value| !value.split(',').any(|part| part.trim() == "server"))
    {
        return Ok(None);
    }
    let Some(machine_id) = machine_id else {
        return Ok(None);
    };
    let name = name.or(product).unwrap_or_else(|| machine_id.clone());
    Ok(Some(PendingPlexServerDiscovery {
        id: machine_id,
        name,
    }))
}

fn plex_resources_include_machine(resources_xml: &str, machine_id: &str) -> AppResult<bool> {
    let mut reader = xml::reader_bounded(resources_xml.as_bytes(), plex_xml_limits())
        .map_err(|error| AppError::Repository(format!("invalid Plex resources XML: {error}")))?;
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) | Ok(Event::Empty(element)) => {
                for attribute in element.attributes() {
                    let attribute = attribute.map_err(|error| {
                        AppError::Repository(format!("invalid Plex resources XML: {error}"))
                    })?;
                    if matches!(
                        attribute.key.as_ref(),
                        "machineIdentifier" | "clientIdentifier"
                    ) {
                        let value = xml::attr_value(&attribute).map_err(|error| {
                            AppError::Repository(format!("invalid Plex resources XML: {error}"))
                        })?;
                        if value == machine_id {
                            return Ok(true);
                        }
                    }
                }
            }
            Ok(Event::Eof) => return Ok(false),
            Err(error) => {
                return Err(AppError::Repository(format!(
                    "invalid Plex resources XML: {error}"
                )));
            }
            _ => {}
        }
    }
}

/// FR-088: ask one media server to re-read specific folders.
///
/// Targeted, never a full library scan. Every provider here has a first-class
/// API for "this path changed", and that is the only thing this uses:
///
/// | Provider | Call |
/// |---|---|
/// | Jellyfin / Emby | `POST /Library/Media/Updated` with one `MediaUpdateInfo` per path — the same notification the servers' own filesystem watchers raise. Each server is called through its own module with its own credential header. |
/// | Plex | `GET /library/sections/{key}/refresh?path=…`, Plex's partial scan, against the section whose configured location contains the path. |
///
/// A Plex path that falls outside every section is skipped rather than widened
/// into a section-wide scan: a folder no section covers is a folder that server
/// does not serve.
async fn refresh_media_server_paths(
    verifier: &HttpExternalIdentityVerifier,
    connection: &MediaServerConnection,
    paths: &[String],
) -> AppResult<()> {
    let paths = paths
        .iter()
        .map(|path| path.trim())
        .filter(|path| !path.is_empty())
        .collect::<Vec<_>>();
    if paths.is_empty() {
        return Ok(());
    }

    let api_key = connection
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::MediaServerReason::RefreshApiKeyRequired,
                "media server refresh requires an API key",
            )
        })?;

    match connection.provider {
        MediaServerProvider::Jellyfin => {
            jellyfin::refresh_paths(&verifier.client, &connection.base_url, api_key, &paths).await
        }
        MediaServerProvider::Emby => {
            super::emby::refresh_paths(
                &verifier.client,
                &connection.id,
                &connection.base_url,
                api_key,
                &paths,
            )
            .await
        }
        MediaServerProvider::Plex => {
            let machine_id = connection
                .machine_id
                .as_deref()
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::PlexReason::RefreshServerRequired,
                        "Plex refresh requires a selected server",
                    )
                })?;
            refresh_plex_paths(verifier, machine_id, api_key, &paths).await
        }
    }
}

/// Plex has no "these paths changed" endpoint, but it does have a per-section
/// partial scan, which is the same thing once the section is known.
async fn refresh_plex_paths(
    verifier: &HttpExternalIdentityVerifier,
    machine_id: &str,
    token: &str,
    paths: &[&str],
) -> AppResult<()> {
    let server_url = plex_server_base_url(verifier, machine_id, token).await?;
    let sections: PlexAnswer<PlexSections> = plex_json(
        &verifier.client,
        server_url
            .join("library/sections")
            .map_err(|error| AppError::Repository(error.to_string()))?,
        token,
        CatalogScanLimits::STANDARD,
    )
    .await?;
    let locations = plex_section_locations(sections.into_container());

    for path in paths {
        let Some(section_key) = plex_section_for_path(&locations, path) else {
            tracing::debug!(
                path,
                "no Plex library section covers this folder; nothing to refresh"
            );
            continue;
        };
        let mut endpoint = server_url
            .join(&format!("library/sections/{section_key}/refresh"))
            .map_err(|error| AppError::Repository(error.to_string()))?;
        endpoint.query_pairs_mut().append_pair("path", path);
        let response = verifier
            .client
            .get(endpoint)
            .header("Accept", "application/json")
            .header("X-Plex-Token", token)
            .send()
            .await
            .map_err(|error| AppError::Repository(format!("Plex partial scan failed: {error}")))?;
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "Plex partial scan failed with status {}",
                response.status()
            )));
        }
    }
    Ok(())
}

/// `(section key, configured location)` for every movie or show section.
fn plex_section_locations(sections: PlexSections) -> Vec<(String, String)> {
    let mut locations = Vec::new();
    for section in sections.directories.into_inner() {
        let section = section.into_inner();
        if !section.is_video_library() {
            continue;
        }
        let Some(key) = section.key.into_inner() else {
            continue;
        };
        for location in section.locations.into_inner() {
            if let Some(path) = location.into_inner().path.as_deref() {
                locations.push((key.clone(), path.trim().to_string()));
            }
        }
    }
    locations
}

/// The most specific section whose location contains `path`.
fn plex_section_for_path(locations: &[(String, String)], path: &str) -> Option<String> {
    locations
        .iter()
        .filter(|(_, location)| {
            let location = location.trim_end_matches(['/', '\\']);
            !location.is_empty()
                && (path == location
                    || path
                        .strip_prefix(location)
                        .is_some_and(|rest| rest.starts_with(['/', '\\'])))
        })
        .max_by_key(|(_, location)| location.len())
        .map(|(key, _)| key.clone())
}

/// The reachable base URL of the configured Plex server, via plex.tv's resource
/// list. Shared by the catalog scan and the FR-088 partial scan.
async fn plex_server_base_url(
    verifier: &HttpExternalIdentityVerifier,
    machine_id: &str,
    token: &str,
) -> AppResult<Url> {
    discover_plex_server_base_url(
        &verifier.client,
        &verifier.plex_base_url,
        machine_id,
        token,
        None,
    )
    .await
    .map_err(|failure| match failure {
        PlexServerDiscoveryFailure::Transport(error) => {
            AppError::Repository(format!("failed to reach Plex resources: {error}"))
        }
        PlexServerDiscoveryFailure::Status(status) => AppError::Repository(format!(
            "Plex resources discovery failed with status {status}"
        )),
        PlexServerDiscoveryFailure::Unreadable(error) => error,
        PlexServerDiscoveryFailure::NoServerUri => {
            AppError::Repository("configured Plex server has no reachable URI".into())
        }
    })
}

/// Why plex.tv could not name a reachable URL for one server, kept typed so
/// each caller classifies it in its own terms.
#[derive(Debug)]
pub(crate) enum PlexServerDiscoveryFailure {
    /// The resource list request got no answer.
    Transport(reqwest::Error),
    /// plex.tv answered with a non-success status.
    Status(reqwest::StatusCode),
    /// The answer, or the server URI in it, could not be read.
    Unreadable(AppError),
    /// The account's resource list has no connection for this server.
    NoServerUri,
}

/// The reachable base URL of the Plex server `machine_id`, from the resource
/// list on `plex_service` read with the owner's token. Prefers an https URI.
pub(crate) async fn discover_plex_server_base_url(
    client: &reqwest::Client,
    plex_service: &Url,
    machine_id: &str,
    token: &str,
    timeout: Option<std::time::Duration>,
) -> Result<Url, PlexServerDiscoveryFailure> {
    let url = plex_service
        .join("api/resources?includeHttps=1")
        .map_err(|error| {
            PlexServerDiscoveryFailure::Unreadable(AppError::Repository(format!(
                "invalid Plex endpoint URL: {error}"
            )))
        })?;
    let mut request = client
        .get(url)
        .header("Accept", "application/xml")
        .header("X-Plex-Token", token);
    if let Some(timeout) = timeout {
        request = request.timeout(timeout);
    }
    let response = request
        .send()
        .await
        .map_err(PlexServerDiscoveryFailure::Transport)?;
    if !response.status().is_success() {
        return Err(PlexServerDiscoveryFailure::Status(response.status()));
    }
    let resources = scryer_outbound_http::read_text(response, PLEX_XML_RESPONSE_MAX_BYTES)
        .await
        .map_err(|error| {
            PlexServerDiscoveryFailure::Unreadable(AppError::Repository(format!(
                "invalid Plex resources response: {error}"
            )))
        })?;
    let server_url = plex_server_url(&resources, machine_id)
        .map_err(PlexServerDiscoveryFailure::Unreadable)?
        .ok_or(PlexServerDiscoveryFailure::NoServerUri)?;
    media_server_url(&server_url).map_err(PlexServerDiscoveryFailure::Unreadable)
}

async fn scan_media_server_catalog(
    verifier: &HttpExternalIdentityVerifier,
    connection: &MediaServerConnection,
    recent_only: bool,
) -> AppResult<Vec<MediaServerCatalogItem>> {
    let api_key = connection
        .api_key
        .as_deref()
        .map(str::trim)
        .filter(|key| !key.is_empty())
        .ok_or_else(|| {
            AppError::validation_refused(
                crate::error_reasons::MediaServerReason::ScanApiKeyRequired,
                "media server catalog scan requires an API key",
            )
        })?;
    match connection.provider {
        MediaServerProvider::Jellyfin => {
            jellyfin::scan_catalog(
                &verifier.client,
                &connection.base_url,
                api_key,
                recent_only,
                CatalogScanLimits::STANDARD,
            )
            .await
        }
        MediaServerProvider::Emby => {
            super::emby::scan_catalog(
                &verifier.client,
                &connection.id,
                &connection.base_url,
                api_key,
                recent_only,
                CatalogScanLimits::STANDARD,
            )
            .await
        }
        MediaServerProvider::Plex => {
            let machine_id = connection
                .machine_id
                .as_deref()
                .map(str::trim)
                .filter(|id| !id.is_empty())
                .ok_or_else(|| {
                    AppError::validation_refused(
                        crate::error_reasons::PlexReason::ScanServerRequired,
                        "Plex catalog scan requires a selected server",
                    )
                })?;
            scan_plex_catalog(
                verifier,
                machine_id,
                api_key,
                recent_only,
                CatalogScanLimits::STANDARD,
            )
            .await
        }
    }
}

async fn scan_plex_catalog(
    verifier: &HttpExternalIdentityVerifier,
    machine_id: &str,
    token: &str,
    recent_only: bool,
    limits: CatalogScanLimits,
) -> AppResult<Vec<MediaServerCatalogItem>> {
    let server_url = plex_server_base_url(verifier, machine_id, token).await?;
    let sections: PlexAnswer<PlexSections> = plex_json(
        &verifier.client,
        server_url
            .join("library/sections")
            .map_err(|error| AppError::Repository(error.to_string()))?,
        token,
        limits,
    )
    .await?;
    let mut catalog = Vec::new();
    let mut catalog_keys = HashSet::new();
    for section in sections.into_container().directories.into_inner() {
        let section = section.into_inner();
        if !section.is_video_library() {
            continue;
        }
        let Some(key) = section.key.as_deref() else {
            continue;
        };
        let endpoint_name = if recent_only { "recentlyAdded" } else { "all" };
        let endpoint = server_url
            .join(&format!("library/sections/{key}/{endpoint_name}"))
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let values =
            plex_paginated_entries(&verifier.client, endpoint, token, recent_only, limits).await?;
        for value in values {
            let Some(item) =
                hydrate_plex_catalog_item(&verifier.client, &server_url, token, value, limits)
                    .await?
            else {
                continue;
            };
            if item.kind == MediaServerCatalogItemKind::Episode
                && let Some(series_id) = item.series_provider_item_id.as_deref()
            {
                let series_key = (MediaServerCatalogItemKind::Series, series_id.to_string());
                if !catalog_keys.contains(&series_key)
                    && let Some(series) = plex_metadata_catalog_item(
                        &verifier.client,
                        &server_url,
                        token,
                        series_id,
                        limits,
                    )
                    .await?
                {
                    catalog_keys.insert(series_key);
                    catalog.push(series);
                }
            }
            let is_series = item.kind == MediaServerCatalogItemKind::Series;
            let series_id = item.provider_item_id.clone();
            if catalog_keys.insert((item.kind, item.provider_item_id.clone())) {
                catalog.push(item);
            }
            if is_series {
                let endpoint = server_url
                    .join(&format!("library/metadata/{series_id}/allLeaves"))
                    .map_err(|error| AppError::Repository(error.to_string()))?;
                for episode in
                    plex_paginated_entries(&verifier.client, endpoint, token, false, limits)
                        .await?
                        .into_iter()
                        .filter_map(plex_catalog_item)
                {
                    if catalog_keys.insert((episode.kind, episode.provider_item_id.clone())) {
                        catalog.push(episode);
                    }
                }
            }
        }
    }
    Ok(catalog)
}

async fn hydrate_plex_catalog_item(
    client: &reqwest::Client,
    server_url: &Url,
    token: &str,
    value: PlexEntry,
    limits: CatalogScanLimits,
) -> AppResult<Option<MediaServerCatalogItem>> {
    let Some(item) = plex_catalog_item(value) else {
        return Ok(None);
    };
    if item.kind == MediaServerCatalogItemKind::Episode || !item.external_ids.is_empty() {
        return Ok(Some(item));
    }
    Ok(
        plex_metadata_catalog_item(client, server_url, token, &item.provider_item_id, limits)
            .await?
            .or(Some(item)),
    )
}

async fn plex_metadata_catalog_item(
    client: &reqwest::Client,
    server_url: &Url,
    token: &str,
    provider_item_id: &str,
    limits: CatalogScanLimits,
) -> AppResult<Option<MediaServerCatalogItem>> {
    let endpoint = server_url
        .join(&format!("library/metadata/{provider_item_id}"))
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let metadata: PlexAnswer<PlexMetadataPage> = plex_json(client, endpoint, token, limits).await?;
    Ok(metadata
        .into_container()
        .metadata
        .into_inner()
        .into_iter()
        .next()
        .and_then(|entry| plex_catalog_item(entry.into_inner())))
}

async fn plex_paginated_entries(
    client: &reqwest::Client,
    url: Url,
    token: &str,
    single_page: bool,
    limits: CatalogScanLimits,
) -> AppResult<Vec<PlexEntry>> {
    const PAGE_SIZE: usize = 500;
    let mut start = 0usize;
    let mut entries = Vec::new();
    let mut pager = CatalogPager::new("Plex", limits);
    loop {
        let mut page_url = url.clone();
        page_url
            .query_pairs_mut()
            .append_pair("X-Plex-Container-Start", &start.to_string())
            .append_pair("X-Plex-Container-Size", &PAGE_SIZE.to_string())
            // Plex omits external identifiers unless this opt-in is present.
            // Request them with each catalog page so full scans avoid one
            // metadata request per movie or series just to obtain GUIDs.
            .append_pair("includeGuids", "1");
        let page: PlexAnswer<PlexMetadataPage> = plex_json(client, page_url, token, limits).await?;
        let page = page.into_container();
        let page_entries = page.metadata.into_inner();
        let page_len = page_entries.len();
        let offset = plex_count(page.offset).unwrap_or(start);
        let total = plex_count(page.total_size);
        if start > 0 && offset < start {
            return Ok(entries);
        }
        pager.record_page(
            page_entries
                .iter()
                .map(|entry| scalar_text(entry.0.rating_key.clone())),
        )?;
        entries.extend(page_entries.into_iter().map(Object::into_inner));
        let next = offset.saturating_add(page_len);
        if single_page
            || page_len == 0
            || page_len < PAGE_SIZE
            || total.is_some_and(|total| next >= total)
        {
            return Ok(entries);
        }
        pager.ensure_another_page_allowed()?;
        start = next;
    }
}

/// A Plex count sent as a non-negative integer or as its decimal text.
fn plex_count(value: Id) -> Option<usize> {
    value.into_inner()?.parse().ok()
}

async fn plex_json<T>(
    client: &reqwest::Client,
    url: Url,
    token: &str,
    limits: CatalogScanLimits,
) -> AppResult<PlexAnswer<T>>
where
    T: serde::de::DeserializeOwned + Default + Send + 'static,
{
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .header("X-Plex-Token", token)
        .send()
        .await
        .map_err(|error| AppError::Repository(format!("Plex catalog scan failed: {error}")))?;
    if !response.status().is_success() {
        return Err(AppError::Repository(format!(
            "Plex catalog scan failed with status {}",
            response.status()
        )));
    }
    read_catalog_json::<Object<PlexAnswer<T>>>(response, limits)
        .await
        .map(Object::into_inner)
        .map_err(|error| AppError::Repository(format!("invalid Plex catalog response: {error}")))
}

/// A Plex JSON answer: everything sits under `MediaContainer`. An answer or
/// container of another shape reads as empty.
#[derive(Default)]
pub(crate) struct PlexAnswer<T> {
    container: Object<T>,
}

impl<'de, T: Deserialize<'de> + Default> Deserialize<'de> for PlexAnswer<T> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Ok(Self {
            container: scryer_codec::json::lenient::only_key(deserializer, "MediaContainer")?
                .unwrap_or_default(),
        })
    }
}

impl<T> PlexAnswer<T> {
    pub(crate) fn into_container(self) -> T {
        self.container.into_inner()
    }
}

lenient_object! {
    /// `library/sections`: the server's libraries.
    struct PlexSections (exact) {
        directories: List<Object<PlexSection>> = "Directory",
    }
}

lenient_object! {
    struct PlexSection (exact) {
        kind: Text = "type",
        key: Text = "key",
        locations: List<Object<PlexLocation>> = "Location",
    }
}

impl PlexSection {
    /// Movie and show sections; music and photo libraries are not scanned.
    fn is_video_library(&self) -> bool {
        matches!(self.kind.as_deref(), Some("movie" | "show"))
    }
}

lenient_object! {
    struct PlexLocation (exact) {
        path: Text = "path",
    }
}

lenient_object! {
    /// One page of a section listing, `allLeaves`, or one item's metadata.
    struct PlexMetadataPage (exact) {
        metadata: List<Object<PlexEntry>> = "Metadata",
        offset: Id = "offset",
        total_size: Id = "totalSize",
    }
}

lenient_object! {
    /// One catalog entry with only the fields the scan reads.
    #[derive(Debug)]
    struct PlexEntry (exact) {
        kind: Text = "type",
        rating_key: Id = "ratingKey",
        guids: List<Object<PlexGuid>> = "Guid",
        guid: Text = "guid",
        grandparent_rating_key: Id = "grandparentRatingKey",
        parent_rating_key: Id = "parentRatingKey",
        parent_index: Signed = "parentIndex",
        index: Signed = "index",
        media: List<Object<PlexMedia>> = "Media",
    }
}

lenient_object! {
    /// One version of an entry: a quality of the same edition.
    #[derive(Debug)]
    struct PlexMedia (exact) {
        parts: List<Object<PlexPart>> = "Part",
    }
}

lenient_object! {
    #[derive(Debug)]
    struct PlexPart (exact) {
        file: Text = "file",
    }
}

lenient_object! {
    #[derive(Debug)]
    struct PlexGuid (exact) {
        id: Text = "id",
    }
}

/// The catalog kind of an entry's `type`; any other type is not catalogued.
fn plex_catalog_kind(kind: &str) -> Option<MediaServerCatalogItemKind> {
    match kind {
        "movie" => Some(MediaServerCatalogItemKind::Movie),
        "show" => Some(MediaServerCatalogItemKind::Series),
        "episode" => Some(MediaServerCatalogItemKind::Episode),
        _ => None,
    }
}

fn plex_catalog_item(entry: PlexEntry) -> Option<MediaServerCatalogItem> {
    let kind = plex_catalog_kind(entry.kind.as_deref()?)?;
    Some(MediaServerCatalogItem {
        kind,
        provider_item_id: scalar_text(entry.rating_key)?,
        external_ids: plex_provider_ids(entry.guids)
            .into_iter()
            .chain(entry.guid.as_deref().and_then(plex_external_id))
            .collect(),
        series_provider_item_id: scalar_text(entry.grandparent_rating_key),
        season_provider_item_id: (kind == MediaServerCatalogItemKind::Episode)
            .then(|| scalar_text(entry.parent_rating_key))
            .flatten(),
        season_number: entry.parent_index.get().map(|value| value as i32),
        episode_number: entry.index.get().map(|value| value as i32),
        episode_number_end: None,
        file_names: if kind == MediaServerCatalogItemKind::Movie {
            plex_file_names(entry.media)
        } else {
            Vec::new()
        },
    })
}

/// The server may run on Windows, so either separator ends a folder.
fn plex_file_names(media: List<Object<PlexMedia>>) -> Vec<String> {
    media
        .into_inner()
        .into_iter()
        .flat_map(|version| version.into_inner().parts.into_inner())
        .filter_map(|part| part.into_inner().file.into_inner())
        .filter_map(|path| path.rsplit(['/', '\\']).next().map(str::to_string))
        .collect()
}

fn plex_provider_ids(guids: List<Object<PlexGuid>>) -> Vec<ExternalId> {
    guids
        .into_inner()
        .into_iter()
        .filter_map(|guid| guid.into_inner().id.into_inner())
        .filter_map(|id| plex_external_id(&id))
        .collect()
}

pub(crate) fn plex_external_id(value: &str) -> Option<ExternalId> {
    let (raw_source, raw_value) = value.trim().split_once("://")?;
    let source = match raw_source.trim().to_ascii_lowercase().as_str() {
        "tmdb" | "themoviedb" | "com.plexapp.agents.tmdb" | "com.plexapp.agents.themoviedb" => {
            "tmdb"
        }
        "tvdb" | "thetvdb" | "com.plexapp.agents.thetvdb" => "tvdb",
        "imdb" | "com.plexapp.agents.imdb" => "imdb",
        _ => return None,
    };
    let external_id = raw_value
        .split('?')
        .next()
        .unwrap_or_default()
        .split('/')
        .next()
        .unwrap_or_default()
        .trim();
    if external_id.is_empty() {
        return None;
    }
    Some(ExternalId::new(source, external_id))
}

pub(crate) fn media_server_url(value: &str) -> AppResult<Url> {
    let mut url = Url::parse(value.trim())
        .map_err(|error| AppError::Repository(format!("invalid media server URL: {error}")))?;
    if !url.path().ends_with('/') {
        url.set_path(&format!("{}/", url.path()));
    }
    Ok(url)
}

/// The XML bounds for a plex.tv answer: the body limit it was read within,
/// and the standard depth.
fn plex_xml_limits() -> xml::Limits {
    xml::Limits {
        max_bytes: PLEX_XML_RESPONSE_MAX_BYTES,
        ..xml::Limits::DEFAULT
    }
}

/// `uri` of a `<Connection>` element; an unreadable value is skipped.
fn plex_connection_uri(element: &BytesStart<'_>) -> Option<String> {
    element
        .attributes()
        .flatten()
        .find(|attribute| attribute.key.as_ref() == "uri")
        .and_then(|attribute| xml::attr_value(&attribute).ok())
        .map(|value| value.into_owned())
}

pub(crate) fn plex_server_url(resources_xml: &str, machine_id: &str) -> AppResult<Option<String>> {
    let mut reader = xml::reader_bounded(resources_xml.as_bytes(), plex_xml_limits())
        .map_err(|error| AppError::Repository(format!("invalid Plex resources XML: {error}")))?;
    let mut selected = false;
    let mut uris = Vec::new();
    loop {
        match reader.read_event() {
            Ok(Event::Start(element)) => {
                if element.name().as_ref() == "Device" {
                    selected = element.attributes().flatten().any(|attribute| {
                        matches!(
                            attribute.key.as_ref(),
                            "machineIdentifier" | "clientIdentifier"
                        ) && xml::attr_value(&attribute).ok().as_deref() == Some(machine_id)
                    });
                } else if selected
                    && element.name().as_ref() == "Connection"
                    && let Some(uri) = plex_connection_uri(&element)
                {
                    uris.push(uri);
                }
            }
            Ok(Event::Empty(element)) if selected && element.name().as_ref() == "Connection" => {
                if let Some(uri) = plex_connection_uri(&element) {
                    uris.push(uri);
                }
            }
            Ok(Event::End(element)) if element.name().as_ref() == "Device" => selected = false,
            Ok(Event::Eof) => {
                let https_uri = uris.iter().find(|uri| uri.starts_with("https://")).cloned();
                return Ok(https_uri.or_else(|| uris.into_iter().next()));
            }
            Err(error) => {
                return Err(AppError::Repository(format!(
                    "invalid Plex resources XML: {error}"
                )));
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;
    use std::sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    };

    use serde_json::json;
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    fn verifier_with_plex(plex_base_url: Url) -> HttpExternalIdentityVerifier {
        HttpExternalIdentityVerifier::with_plex_base_url(plex_base_url)
    }

    #[test]
    fn plex_episode_catalog_item_accepts_string_parent_rating_key() {
        let item = plex_catalog_item(plex_entry(json!({
            "type": "episode",
            "ratingKey": "episode-12",
            "grandparentRatingKey": "series-7",
            "parentRatingKey": "season-3",
            "parentIndex": 2,
            "index": 4
        })))
        .expect("episode should parse");

        assert_eq!(item.series_provider_item_id.as_deref(), Some("series-7"));
        assert_eq!(item.season_provider_item_id.as_deref(), Some("season-3"));
        assert_eq!(item.season_number, Some(2));
        assert_eq!(item.episode_number, Some(4));
    }

    #[test]
    fn a_plex_movie_names_the_files_of_every_version() {
        let item = plex_catalog_item(plex_entry(json!({
            "type": "movie",
            "ratingKey": "42",
            "Media": [
                { "Part": [{ "file": "/movies/Sample Film/Sample Film - 1080p.mkv" }] },
                { "Part": [{ "file": "D:\\Movies\\Sample Film\\Sample Film - 2160p.mkv" }] },
                { "Part": [{}] }
            ]
        })))
        .expect("movie should parse");

        assert_eq!(
            item.file_names,
            ["Sample Film - 1080p.mkv", "Sample Film - 2160p.mkv"]
        );
    }

    #[test]
    fn plex_episode_without_a_parent_rating_key_carries_no_season_item() {
        let item = plex_catalog_item(plex_entry(json!({
            "type": "episode",
            "ratingKey": "episode-13",
            "grandparentRatingKey": "series-7",
            "parentIndex": 1,
            "index": 1
        })))
        .expect("episode should parse");
        assert!(item.season_provider_item_id.is_none());
    }

    #[test]
    fn plex_legacy_guids_map_only_compatible_external_ids() {
        assert_eq!(
            plex_external_id("com.plexapp.agents.themoviedb://550?lang=en"),
            Some(ExternalId::new("tmdb", "550"))
        );
        assert_eq!(plex_external_id("plex://movie/internal-id"), None);
        assert_eq!(
            plex_provider_ids(decode(json!([
                { "id": "plex://movie/internal-id" },
                { "id": "tmdb://550" }
            ]))),
            vec![ExternalId::new("tmdb", "550")]
        );
    }

    #[test]
    fn plex_sections_are_matched_by_their_configured_locations() {
        let sections = json!({
            "MediaContainer": {
                "Directory": [
                    {
                        "key": "1",
                        "type": "movie",
                        "Location": [{ "path": "/data/movies" }]
                    },
                    {
                        "key": "2",
                        "type": "show",
                        "Location": [{ "path": "/data/tv" }, { "path": "/data/tv-4k" }]
                    },
                    {
                        "key": "3",
                        "type": "artist",
                        "Location": [{ "path": "/data/music" }]
                    }
                ]
            }
        });
        let sections: PlexAnswer<PlexSections> = decode(sections);
        let locations = plex_section_locations(sections.into_container());
        assert_eq!(locations.len(), 3, "music sections are not video libraries");

        assert_eq!(
            plex_section_for_path(&locations, "/data/tv/Some Show").as_deref(),
            Some("2")
        );
        assert_eq!(
            plex_section_for_path(&locations, "/data/tv-4k/Some Show").as_deref(),
            Some("2")
        );
        assert_eq!(
            plex_section_for_path(&locations, "/data/movies").as_deref(),
            Some("1")
        );
        assert_eq!(
            plex_section_for_path(&locations, "/data/music/Some Band"),
            None,
            "a non-video section is never partially scanned"
        );
        assert_eq!(
            plex_section_for_path(&locations, "/elsewhere/Some Show"),
            None,
            "a folder no section covers is skipped, never widened into a full scan"
        );
    }

    #[test]
    fn the_most_specific_plex_section_wins() {
        let locations = vec![
            ("1".to_string(), "/data".to_string()),
            ("2".to_string(), "/data/tv".to_string()),
        ];
        assert_eq!(
            plex_section_for_path(&locations, "/data/tv/Some Show").as_deref(),
            Some("2")
        );
    }

    #[tokio::test]
    async fn plex_catalog_pagination_reads_every_page() {
        let server = MockServer::start().await;
        let first_page = Vec::from_fn(500, |index| json!({ "ratingKey": index.to_string() }));
        Mock::given(method("GET"))
            .and(path("/library"))
            .and(query_param("X-Plex-Container-Start", "0"))
            .and(query_param("X-Plex-Container-Size", "500"))
            .and(query_param("includeGuids", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {
                    "offset": 0,
                    "size": 500,
                    "totalSize": 501,
                    "Metadata": first_page
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/library"))
            .and(query_param("X-Plex-Container-Start", "500"))
            .and(query_param("X-Plex-Container-Size", "500"))
            .and(query_param("includeGuids", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {
                    "offset": 500,
                    "size": 1,
                    "totalSize": 501,
                    "Metadata": [{ "ratingKey": "500" }]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;

        let entries = plex_paginated_entries(
            &generic_reqwest_client(),
            Url::parse(&format!("{}/library", server.uri())).expect("mock URL"),
            "token",
            false,
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect("paginate Plex library");

        assert_eq!(entries.len(), 501);
        assert_eq!(
            entries.last().and_then(|item| item.rating_key.as_deref()),
            Some("500")
        );
    }

    #[tokio::test]
    async fn plex_catalog_hydrates_missing_external_guids_from_metadata() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/10"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "MediaContainer": {
                    "Metadata": [{
                        "type": "movie",
                        "ratingKey": "10",
                        "guid": "plex://movie/internal",
                        "Guid": [{ "id": "tmdb://550" }]
                    }]
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let server_url = media_server_url(&server.uri()).expect("server URL");

        let item = hydrate_plex_catalog_item(
            &generic_reqwest_client(),
            &server_url,
            "token",
            plex_entry(json!({
                "type": "movie",
                "ratingKey": "10",
                "guid": "plex://movie/internal",
                "Guid": [{ "id": "plex://movie/internal" }]
            })),
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect("hydrate metadata")
        .expect("movie should parse");

        assert_eq!(item.external_ids, vec![ExternalId::new("tmdb", "550")]);
    }

    /// Decodes a test fixture the way an answer body is decoded.
    fn decode<T: serde::de::DeserializeOwned>(value: serde_json::Value) -> T {
        let bytes = serde_json::to_vec(&value).expect("encode a fixture");
        scryer_codec::json::from_slice(&bytes).expect("a lenient shape always decodes")
    }

    fn plex_entry(value: serde_json::Value) -> PlexEntry {
        decode(value)
    }

    #[test]
    fn a_plex_entry_keeps_todays_loose_shapes() {
        // Keys as numbers or padded strings, indexes as text, guids of
        // another shape: each is read exactly as before.
        let item = plex_catalog_item(plex_entry(json!({
            "type": "episode",
            "ratingKey": 12,
            "grandparentRatingKey": " 7 ",
            "parentRatingKey": "  ",
            "parentIndex": "2",
            "index": 4,
            "guid": 5,
            "Guid": [{ "id": "tvdb://99" }, { "id": 3 }, "tmdb://1"]
        })))
        .expect("episode should parse");
        assert_eq!(item.provider_item_id, "12");
        assert_eq!(item.series_provider_item_id.as_deref(), Some("7"));
        assert_eq!(item.season_provider_item_id, None);
        assert_eq!(item.season_number, None);
        assert_eq!(item.episode_number, Some(4));
        assert_eq!(item.external_ids, vec![ExternalId::new("tvdb", "99")]);
        assert!(
            plex_catalog_item(plex_entry(json!({"type": "movie", "ratingKey": " "}))).is_none()
        );
        assert!(
            plex_catalog_item(plex_entry(json!({"type": "artist", "ratingKey": "1"}))).is_none()
        );
    }

    #[test]
    fn plex_counts_take_an_integer_or_its_text() {
        let page: PlexAnswer<PlexMetadataPage> = decode(json!({
            "MediaContainer": { "offset": "500", "totalSize": 501, "Metadata": {} }
        }));
        let page = page.into_container();
        assert_eq!(plex_count(page.offset), Some(500));
        assert_eq!(plex_count(page.total_size), Some(501));
        assert!(page.metadata.into_inner().is_empty());
        for value in [json!(-1), json!(3.0), json!(" 5"), json!(true)] {
            let page: PlexAnswer<PlexMetadataPage> =
                decode(json!({ "MediaContainer": { "offset": value } }));
            assert_eq!(plex_count(page.into_container().offset), None);
        }
        let not_a_container: PlexAnswer<PlexSections> = decode(json!({ "MediaContainer": [] }));
        assert!(
            not_a_container
                .into_container()
                .directories
                .into_inner()
                .is_empty()
        );
    }

    #[test]
    fn a_plex_account_user_takes_numbers_and_padded_strings() {
        let account: Object<PlexAccountResponse> = decode(json!({
            "user": { "id": 42, "uuid": "u", "username": "  ", "title": " Name ", "thumb": [] }
        }));
        let user = account.into_inner().user.into_inner().expect("user");
        assert_eq!(scalar_text(user.id).as_deref(), Some("42"));
        assert_eq!(scalar_text(user.username), None);
        assert_eq!(scalar_text(user.title).as_deref(), Some("Name"));
        assert_eq!(scalar_text(user.thumb), None);
        let account: Object<PlexAccountResponse> = decode(json!({ "user": "x" }));
        assert!(account.into_inner().user.into_inner().is_none());
        let account: Object<PlexAccountResponse> = decode(json!([1]));
        assert!(account.into_inner().user.into_inner().is_none());
    }

    /// A full Plex catalog page of synthetic movies, keyed from `first_key`.
    fn plex_catalog_page(offset: Option<usize>, first_key: usize) -> serde_json::Value {
        let metadata = (first_key..first_key + 500)
            .map(|key| json!({ "type": "movie", "ratingKey": key.to_string() }))
            .collect::<Vec<_>>();
        let mut container = json!({ "size": 500, "Metadata": metadata });
        if let Some(offset) = offset {
            container["offset"] = json!(offset);
        }
        json!({ "MediaContainer": container })
    }

    #[tokio::test]
    async fn plex_catalog_that_ignores_the_start_fails_instead_of_looping() {
        let server = MockServer::start().await;
        // No offset and no total: only the repeated keys show the server is
        // answering every page from the top.
        Mock::given(method("GET"))
            .and(path("/library"))
            .respond_with(ResponseTemplate::new(200).set_body_json(plex_catalog_page(None, 0)))
            .expect(2)
            .mount(&server)
            .await;

        let error = plex_paginated_entries(
            &generic_reqwest_client(),
            Url::parse(&format!("{}/library", server.uri())).expect("mock URL"),
            "token",
            false,
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect_err("a repeated page is not a complete catalog");
        assert_matches!(error, AppError::Repository(_), "{error:?}");
    }

    #[tokio::test]
    async fn plex_catalog_that_never_signals_its_end_fails_at_the_page_ceiling() {
        struct EndlessPages;
        impl wiremock::Respond for EndlessPages {
            fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
                let start = request
                    .url
                    .query_pairs()
                    .find(|(key, _)| key == "X-Plex-Container-Start")
                    .and_then(|(_, value)| value.parse::<usize>().ok())
                    .expect("start requested");
                ResponseTemplate::new(200).set_body_json(plex_catalog_page(Some(start), start))
            }
        }
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library"))
            .respond_with(EndlessPages)
            .expect(3)
            .mount(&server)
            .await;

        let error = plex_paginated_entries(
            &generic_reqwest_client(),
            Url::parse(&format!("{}/library", server.uri())).expect("mock URL"),
            "token",
            false,
            CatalogScanLimits {
                page_ceiling: 3,
                ..CatalogScanLimits::STANDARD
            },
        )
        .await
        .expect_err("a listing with no end is not a complete catalog");
        assert_matches!(error, AppError::Repository(_), "{error:?}");
    }

    #[tokio::test]
    async fn plex_catalog_answer_past_the_byte_limit_is_unreadable() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/library/metadata/10"))
            .respond_with(ResponseTemplate::new(200).set_body_json(plex_catalog_page(Some(0), 0)))
            .expect(2)
            .mount(&server)
            .await;
        let server_url = media_server_url(&server.uri()).expect("server URL");

        let item = plex_metadata_catalog_item(
            &generic_reqwest_client(),
            &server_url,
            "token",
            "10",
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect("the same answer reads within the standard limit");
        assert!(item.is_some());

        let error = plex_metadata_catalog_item(
            &generic_reqwest_client(),
            &server_url,
            "token",
            "10",
            CatalogScanLimits {
                response_max_bytes: 1024,
                ..CatalogScanLimits::STANDARD
            },
        )
        .await
        .expect_err("an answer past the limit is refused");
        assert_matches!(error, AppError::Repository(_), "{error:?}");
    }

    #[tokio::test]
    async fn jellyfin_verification_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "User": {
                    "Id": "jf-user",
                    "Name": "Jelly User",
                    "PrimaryImageTag": "tag"
                }
            })))
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let verified = verifier
            .verify_jellyfin("jellyfin-main", &server.uri(), "jelly", "secret")
            .await
            .expect("verify jellyfin");

        assert_eq!(verified.provider, ExternalAccountProvider::Jellyfin);
        assert_eq!(verified.external_user_id, "jf-user");
        assert_eq!(verified.username, "Jelly User");
        let expected_avatar_url = format!("{}/Users/jf-user/Images/Primary?tag=tag", server.uri());
        assert_eq!(
            verified.avatar_url.as_deref(),
            Some(expected_avatar_url.as_str())
        );
        // Payload omits the password flags, so the fact is unknown rather than
        // "no password" — a server that never reports it must stay usable.
        assert_eq!(verified.remote_password_configured, None);
    }

    #[tokio::test]
    async fn jellyfin_verification_reports_whether_the_account_has_a_password() {
        // Field names and values here match what Jellyfin 10.11.5 actually
        // returns from Users/AuthenticateByName.
        for (has_password, has_configured_password, expected) in
            [(false, false, Some(false)), (true, true, Some(true))]
        {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/Users/AuthenticateByName"))
                .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                    "User": {
                        "Id": "jf-user",
                        "Name": "Jelly User",
                        "HasPassword": has_password,
                        "HasConfiguredPassword": has_configured_password
                    }
                })))
                .mount(&server)
                .await;
            let verifier = HttpExternalIdentityVerifier::new();

            let verified = verifier
                .verify_jellyfin("jellyfin-main", &server.uri(), "jelly", "secret")
                .await
                .expect("verify jellyfin");

            // The verifier reports the fact and never refuses on it; refusing is
            // the login use case's job, so linking keeps working either way.
            assert_eq!(
                verified.remote_password_configured, expected,
                "HasPassword={has_password} HasConfiguredPassword={has_configured_password}"
            );
        }
    }

    #[tokio::test]
    async fn jellyfin_user_listing_returns_avatar_urls() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users"))
            .and(header("x-emby-token", "api-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
                "Id": "jf-user",
                "Name": "Jelly User",
                "PrimaryImageTag": "avatar-tag"
            }])))
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let users = verifier
            .list_jellyfin_users(&server.uri(), "api-key", None)
            .await
            .expect("list jellyfin users");

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].username, "Jelly User");
        let expected_avatar_url = format!(
            "{}/Users/jf-user/Images/Primary?tag=avatar-tag",
            server.uri()
        );
        assert_eq!(
            users[0].avatar_url.as_deref(),
            Some(expected_avatar_url.as_str())
        );
    }

    #[tokio::test]
    async fn jellyfin_connection_test_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/System/Info/Public"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "ProductName": "Jellyfin Server"
            })))
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        verifier
            .test_jellyfin_connection(&server.uri())
            .await
            .expect("test jellyfin connection");
    }

    #[tokio::test]
    async fn jellyfin_connection_test_reports_failure_status() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/System/Info/Public"))
            .respond_with(ResponseTemplate::new(404))
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let result = verifier.test_jellyfin_connection(&server.uri()).await;

        assert_matches!(
            result,
            Err(AppError::Repository(_) | AppError::RepositoryFailure { .. })
        );
    }

    #[tokio::test]
    async fn jellyfin_invalid_credentials_are_unauthorized() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let result = verifier
            .verify_jellyfin("jellyfin-main", &server.uri(), "jelly", "bad")
            .await;

        assert_matches!(
            result,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        );
    }

    #[tokio::test]
    async fn jellyfin_admin_exchange_creates_key_then_reads_keys() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "AccessToken": "admin-token",
                "User": {
                    "Id": "admin-user",
                    "Name": "Admin User",
                    "Policy": { "IsAdministrator": true }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        let key_list_calls = Arc::new(AtomicUsize::new(0));
        let key_list_calls_for_mock = Arc::clone(&key_list_calls);
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .and(header("x-emby-token", "admin-token"))
            .respond_with(move |_request: &wiremock::Request| {
                if key_list_calls_for_mock.fetch_add(1, Ordering::SeqCst) == 0 {
                    ResponseTemplate::new(200).set_body_json(json!({
                        "Items": [],
                        "TotalRecordCount": 0
                    }))
                } else {
                    ResponseTemplate::new(200).set_body_json(json!({
                        "Items": [{
                            "AppName": "Scryer",
                            "AccessToken": "generated-token",
                            "DateCreated": "2026-05-30T00:00:00.0000000Z"
                        }],
                        "TotalRecordCount": 1
                    }))
                }
            })
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Auth/Keys"))
            .and(header("x-emby-token", "admin-token"))
            .and(query_param("app", SCRYER_PRODUCT))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let api_key = verifier
            .exchange_jellyfin_admin_api_key("jellyfin-main", &server.uri(), "admin", "secret")
            .await
            .expect("exchange jellyfin admin credentials for api key");

        assert_eq!(api_key, "generated-token");
        assert_eq!(key_list_calls.load(Ordering::SeqCst), 2);
    }

    /// Match one exact `Authorization` value.
    ///
    /// wiremock's own `header` matcher reads a comma-separated value as a list
    /// of values, so a `MediaBrowser` header never compares equal through it.
    fn authorization(expected: String) -> impl Fn(&wiremock::Request) -> bool {
        move |request: &wiremock::Request| {
            request
                .headers
                .get("authorization")
                .and_then(|value| value.to_str().ok())
                == Some(expected.as_str())
        }
    }

    /// Jellyfin 12 reads no legacy credential channel, so these mocks match on
    /// `Authorization` alone. The sibling tests that match on `x-emby-token`
    /// alone are the Jellyfin 10.x/Emby oracle; together they hold Scryer to
    /// serving both server generations from one request.
    #[tokio::test]
    async fn jellyfin_12_user_listing_authorizes_without_the_legacy_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users"))
            .and(authorization(jellyfin::authorization(
                Some("api-key"),
                None,
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
                "Id": "jf-user",
                "Name": "Jelly User"
            }])))
            .expect(1)
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let users = verifier
            .list_jellyfin_users(&server.uri(), "api-key", None)
            .await
            .expect("list jellyfin users on a server that ignores X-Emby-Token");

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].username, "Jelly User");
    }

    #[tokio::test]
    async fn jellyfin_12_api_key_test_authorizes_without_the_legacy_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users"))
            .and(authorization(jellyfin::authorization(
                Some("api-key"),
                None,
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([])))
            .expect(1)
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        verifier
            .test_jellyfin_api_key(&server.uri(), "api-key")
            .await
            .expect("validate an api key on a server that ignores X-Emby-Token");
    }

    #[tokio::test]
    async fn jellyfin_12_admin_exchange_authorizes_without_the_legacy_header() {
        let server = MockServer::start().await;
        // The key calls ride the session the login opened, so they present the
        // same DeviceId the login did.
        let session_auth = jellyfin::authorization(Some("admin-token"), Some("SCRYER_jf-12"));
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .and(authorization(jellyfin::login_authorization("jf-12")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "AccessToken": "admin-token",
                "User": {
                    "Id": "admin-user",
                    "Name": "Admin User",
                    "Policy": { "IsAdministrator": true }
                }
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .and(authorization(session_auth))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "Items": [{
                    "AppName": "Scryer",
                    "AccessToken": "generated-token",
                    "DateCreated": "2026-09-11T00:00:00.0000000Z"
                }],
                "TotalRecordCount": 1
            })))
            .expect(1)
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let api_key = verifier
            .exchange_jellyfin_admin_api_key("jf-12", &server.uri(), "admin", "secret")
            .await
            .expect("exchange admin credentials on a server that ignores X-Emby-Token");

        assert_eq!(api_key, "generated-token");
    }

    #[tokio::test]
    async fn jellyfin_12_user_verification_authorizes_without_the_legacy_header() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users/2c1b0a3d4e5f60718293a4b5c6d7e8f9"))
            .and(authorization(jellyfin::authorization(
                Some("api-key"),
                Some("SCRYER_jf-12"),
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "Id": "2c1b0a3d4e5f60718293a4b5c6d7e8f9",
                "Name": "Jelly User"
            })))
            .expect(1)
            .mount(&server)
            .await;
        let verifier = HttpExternalIdentityVerifier::new();

        let identity = verifier
            .verify_jellyfin_user_with_api_key(
                "jf-12",
                &server.uri(),
                "api-key",
                "2c1b0a3d4e5f60718293a4b5c6d7e8f9",
            )
            .await
            .expect("verify a user on a server that ignores X-Emby-Token");

        assert_eq!(identity.username, "Jelly User");
    }

    #[tokio::test]
    async fn plex_token_verification_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .and(header("x-plex-token", "token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "user": {
                    "id": 123,
                    "username": "plexuser",
                    "title": "Plex User",
                    "thumb": "https://plex.tv/avatar.jpg"
                }
            })))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        let verified = verifier
            .verify_plex("plex-main", None, "token")
            .await
            .expect("verify plex");

        assert_eq!(verified.provider, ExternalAccountProvider::Plex);
        assert_eq!(verified.external_user_id, "123");
        assert_eq!(verified.username, "plexuser");
        assert_eq!(verified.display_name.as_deref(), Some("Plex User"));
        assert_eq!(
            verified.avatar_url.as_deref(),
            Some("https://plex.tv/avatar.jpg")
        );
    }

    #[tokio::test]
    async fn plex_invalid_token_is_unauthorized() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        let result = verifier.verify_plex("plex-main", None, "bad-token").await;

        assert_matches!(
            result,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        );
    }

    #[tokio::test]
    async fn plex_user_listing_returns_shared_users() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/users/"))
            .and(header("x-plex-token", "token"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"<MediaContainer>
                    <User id="42" username="plexfriend" title="Plex Friend" thumb="https://plex.tv/friend.jpg" email="friend@example.test" />
                    <User id="99" title="Title Fallback" />
                </MediaContainer>"#,
            ))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        let users = verifier
            .list_plex_users("token", Some("friend@example"))
            .await
            .expect("list plex users");

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].id, "42");
        assert_eq!(users[0].username, "plexfriend");
        assert_eq!(users[0].display_name.as_deref(), Some("Plex Friend"));
        assert_eq!(
            users[0].avatar_url.as_deref(),
            Some("https://plex.tv/friend.jpg")
        );
    }

    #[tokio::test]
    async fn plex_user_listing_invalid_token_is_unauthorized() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/api/users/"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        let result = verifier.list_plex_users("bad-token", None).await;

        assert_matches!(
            result,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        );
    }

    #[tokio::test]
    async fn plex_machine_match_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "user": { "id": "plex-user", "username": "plexuser" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/resources"))
            .and(query_param("includeHttps", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"<MediaContainer><Device machineIdentifier="machine-1" /></MediaContainer>"#,
            ))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        verifier
            .verify_plex("plex-main", Some("machine-1"), "token")
            .await
            .expect("machine should match");
    }

    #[tokio::test]
    async fn plex_client_identifier_machine_match_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "user": { "id": "plex-user", "username": "plexuser" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/resources"))
            .and(query_param("includeHttps", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"<MediaContainer><Device clientIdentifier="machine-1" provides="server" /></MediaContainer>"#,
            ))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        verifier
            .verify_plex("plex-main", Some("machine-1"), "token")
            .await
            .expect("client identifier should match");
    }

    #[test]
    fn plex_server_discovery_uses_client_identifier() {
        let servers = plex_server_discoveries(
            r#"<MediaContainer><Device clientIdentifier="machine-1" name="E2E Plex" provides="server"><Connection protocol="http" address="plex-auth" port="32400" uri="http://plex-auth:32400" local="0" /><Connection protocol="https" address="172.21.0.2" port="32400" uri="https://172-21-0-2.example.plex.direct:32400" local="1" /></Device></MediaContainer>"#,
        )
        .expect("resources should parse");

        assert_eq!(servers.len(), 1);
        assert_eq!(servers[0].id, "machine-1");
        assert_eq!(servers[0].name, "E2E Plex");
    }

    #[tokio::test]
    async fn plex_machine_mismatch_is_unauthorized() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/users/account.json"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "user": { "id": "plex-user", "username": "plexuser" }
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/api/resources"))
            .and(query_param("includeHttps", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_string(
                r#"<MediaContainer><Device machineIdentifier="other-machine" /></MediaContainer>"#,
            ))
            .mount(&server)
            .await;
        let verifier = verifier_with_plex(Url::parse(&server.uri()).expect("mock URL"));

        let result = verifier
            .verify_plex("plex-main", Some("machine-1"), "token")
            .await;

        assert_matches!(
            result,
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. })
        );
    }

    #[test]
    fn a_plex_answer_keeps_the_last_value_of_a_repeated_key() {
        let answer: PlexAnswer<PlexSections> = scryer_codec::json::from_str(
            r#"{"MediaContainer":{"Directory":[]},"MediaContainer":{"Directory":[{"type":"movie","key":"1","key":"2"}]}}"#,
        )
        .unwrap();
        let sections = answer.into_container().directories.into_inner();
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].0.key.as_deref(), Some("2"));
    }
}
