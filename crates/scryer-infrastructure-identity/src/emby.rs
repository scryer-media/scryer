use std::collections::{HashMap, HashSet};

use futures_util::{StreamExt, stream};
use reqwest::{Client, Response, StatusCode};
use scryer_application::{
    AppError, AppResult, EmbyApiKeyExchange, EmbyApiKeyExchangeCleanup, EmbyAvatar,
    EmbyConnectAddressStatus, EmbyConnectIdentityVerification, EmbyConnectServer,
    EmbyConnectUserType, EmbyServerIdentity, EmbyServerUser, MediaServerCatalogItem,
    MediaServerCatalogItemKind, VerifiedExternalIdentity,
};
use scryer_codec::json::lenient::{Entries, List, Object, Signed, Text, Unsigned};
use scryer_codec::lenient_object;
use scryer_domain::{ExternalAccountProvider, ExternalId};
use serde::{Deserialize, Serialize};
use url::Url;

use crate::catalog_paging::{CatalogPager, CatalogScanLimits, read_catalog_json};

const SCRYER_PRODUCT: &str = "Scryer";
const SCRYER_VERSION: &str = env!("CARGO_PKG_VERSION");
const JSON_LIMIT: usize = 1024 * 1024;
const AVATAR_LIMIT: usize = 2 * 1024 * 1024;
const PAGE_LIMIT: usize = 100;
const RECORD_LIMIT: usize = 10_000;
const CONNECT_DISCOVERY_TIMEOUT: std::time::Duration = scryer_outbound_http::STANDARD_HTTP_TIMEOUT;
const CONNECT_PROBE_CONCURRENCY: usize = 8;
const CATALOG_PAGE_SIZE: usize = 500;
const CATALOG_FIELDS: &str =
    "ProviderIds,SeriesId,SeasonId,ParentIndexNumber,IndexNumber,IndexNumberEnd";

#[derive(Clone)]
struct ConnectSession {
    user_id: String,
    access_token: String,
}

#[derive(Clone)]
struct ConnectServerSecret {
    system_id: String,
    access_key: String,
    name: String,
    user_type: EmbyConnectUserType,
    local_address: Option<String>,
    remote_address: Option<String>,
}

#[derive(Debug, Deserialize)]
struct PublicSystemInfo {
    #[serde(rename = "Id", alias = "id")]
    id: Option<String>,
    #[serde(rename = "ServerName", alias = "serverName")]
    server_name: Option<String>,
    #[serde(rename = "Version", alias = "version")]
    version: Option<String>,
}

#[derive(Debug, Deserialize)]
struct SystemInfo {
    #[serde(rename = "Id", alias = "id")]
    id: Option<String>,
    #[serde(rename = "ServerName", alias = "serverName")]
    server_name: Option<String>,
    #[serde(rename = "Version", alias = "version")]
    version: Option<String>,
}

#[derive(Serialize)]
struct AuthRequest<'a> {
    #[serde(rename = "Username")]
    username: &'a str,
    #[serde(rename = "Pw")]
    password: &'a str,
}

#[derive(Clone, Debug, Deserialize)]
struct UserDto {
    #[serde(rename = "Id", alias = "id")]
    id: String,
    #[serde(rename = "Name", alias = "name")]
    name: Option<String>,
    #[serde(rename = "ConnectUserName", alias = "connectUserName")]
    connect_user_name: Option<String>,
    #[serde(rename = "PrimaryImageTag", alias = "primaryImageTag")]
    primary_image_tag: Option<String>,
    #[serde(rename = "Policy", alias = "policy")]
    policy: Option<UserPolicy>,
    #[serde(rename = "HasPassword", alias = "hasPassword")]
    has_password: Option<bool>,
    #[serde(rename = "HasConfiguredPassword", alias = "hasConfiguredPassword")]
    has_configured_password: Option<bool>,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct UserPolicy {
    #[serde(rename = "IsAdministrator", alias = "isAdministrator", default)]
    is_administrator: bool,
    #[serde(rename = "IsDisabled", alias = "isDisabled", default)]
    is_disabled: bool,
}

#[derive(Deserialize)]
struct AuthResponse {
    #[serde(rename = "User", alias = "user")]
    user: UserDto,
    #[serde(rename = "AccessToken", alias = "accessToken")]
    access_token: Option<String>,
    #[serde(rename = "ServerId", alias = "serverId")]
    server_id: Option<String>,
}

#[derive(Deserialize)]
struct KeyQueryResult {
    #[serde(rename = "Items", alias = "items", default)]
    items: Vec<KeyInfo>,
    #[serde(rename = "TotalRecordCount", alias = "totalRecordCount", default)]
    total_record_count: usize,
}

#[derive(Clone, Deserialize)]
struct KeyInfo {
    #[serde(rename = "AppName", alias = "appName")]
    app_name: Option<String>,
    #[serde(rename = "AccessToken", alias = "accessToken")]
    access_token: Option<String>,
    #[serde(rename = "DateCreated", alias = "dateCreated")]
    date_created: Option<String>,
}

#[derive(Deserialize)]
struct ConnectAuthResponse {
    #[serde(rename = "AccessToken", alias = "ConnectAccessToken")]
    access_token: Option<String>,
    #[serde(rename = "ConnectUserId")]
    connect_user_id: Option<String>,
    #[serde(rename = "User")]
    user: Option<ConnectUser>,
}

#[derive(Debug, Deserialize)]
struct ConnectUser {
    #[serde(rename = "Id")]
    id: Option<String>,
}

#[derive(Deserialize)]
struct ConnectServerWire {
    #[serde(rename = "SystemId")]
    system_id: Option<String>,
    #[serde(rename = "AccessKey")]
    access_key: Option<String>,
    #[serde(rename = "Name")]
    name: Option<String>,
    #[serde(rename = "Url")]
    url: Option<String>,
    #[serde(rename = "LocalAddress")]
    local_address: Option<String>,
    #[serde(rename = "UserType")]
    user_type: Option<String>,
}

#[derive(Deserialize)]
struct ConnectExchangeResponse {
    #[serde(rename = "LocalUserId")]
    local_user_id: Option<String>,
    #[serde(rename = "AccessToken")]
    access_token: Option<String>,
}

#[derive(Debug, Deserialize)]
struct UserQueryResult {
    #[serde(rename = "Items", alias = "items", default)]
    items: Vec<UserDto>,
    #[serde(rename = "TotalRecordCount", alias = "totalRecordCount", default)]
    total_record_count: usize,
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub(super) fn client_authorization(connection_id: &str, user_id: Option<&str>) -> String {
    let connection_id = connection_id.replace(['"', '\\'], "");
    let user = user_id.map_or_default(|id| format!(" UserId=\"{}\",", id.replace(['"', '\\'], "")));
    format!(
        "Emby{user} Client=\"{SCRYER_PRODUCT}\", Device=\"{SCRYER_PRODUCT}\", DeviceId=\"scryer-{connection_id}\", Version=\"{SCRYER_VERSION}\""
    )
}

fn normalized_candidate(value: &str) -> AppResult<Url> {
    let value = value.trim().trim_end_matches('/');
    let mut url = Url::parse(value).map_err(|_| {
        AppError::validation_refused(
            crate::error_reasons::EmbyReason::BaseUrlInvalid,
            "Emby base URL is invalid",
        )
    })?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(AppError::validation_refused(
            crate::error_reasons::EmbyReason::BaseUrlUnsafe,
            "Emby base URL must be an absolute HTTP(S) URL without credentials, query, or fragment",
        ));
    }
    if !url.path().ends_with('/') {
        let path = format!("{}/", url.path());
        url.set_path(&path);
    }
    Ok(url)
}

fn endpoint(base: &Url, path: &str) -> AppResult<Url> {
    base.join(path.trim_start_matches('/')).map_err(|_| {
        AppError::validation_refused(
            crate::error_reasons::EmbyReason::EndpointUrlInvalid,
            "Emby endpoint URL is invalid",
        )
    })
}

async fn limited_bytes(response: Response, limit: usize, operation: &str) -> AppResult<Vec<u8>> {
    scryer_outbound_http::read_body_bounded(response, limit)
        .await
        .map_err(|error| match error {
            scryer_outbound_http::BoundedBodyError::TooLarge { .. } => {
                AppError::Repository(format!("Emby {operation} response was too large"))
            }
            scryer_outbound_http::BoundedBodyError::Read(_) => {
                AppError::Repository(format!("invalid Emby {operation} response"))
            }
        })
}

async fn json_response<T: serde::de::DeserializeOwned + Send + 'static>(
    response: Response,
    operation: &str,
) -> AppResult<T> {
    scryer_outbound_http::read_json(response, JSON_LIMIT)
        .await
        .map_err(|error| match error {
            scryer_outbound_http::BodyDecodeError::TooLarge { .. } => {
                AppError::Repository(format!("Emby {operation} response was too large"))
            }
            scryer_outbound_http::BodyDecodeError::Read(_)
            | scryer_outbound_http::BodyDecodeError::InvalidUtf8
            | scryer_outbound_http::BodyDecodeError::Json(_)
            | scryer_outbound_http::BodyDecodeError::DecodeAborted => {
                AppError::Repository(format!("invalid Emby {operation} response"))
            }
        })
}

fn identity_from_public(
    api_base_url: &Url,
    info: PublicSystemInfo,
) -> AppResult<EmbyServerIdentity> {
    let server_id = non_empty(info.id).ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::EmbyReason::ServerNotRecognized,
            "the supplied URL is not an Emby server",
        )
    })?;
    let server_name = non_empty(info.server_name).ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::EmbyReason::ServerNotRecognized,
            "the supplied URL is not an Emby server",
        )
    })?;
    let version = non_empty(info.version).ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::EmbyReason::ServerNotRecognized,
            "the supplied URL is not an Emby server",
        )
    })?;
    Ok(EmbyServerIdentity {
        api_base_url: api_base_url.as_str().trim_end_matches('/').to_string(),
        server_id,
        server_name,
        version,
    })
}

async fn probe_public(client: &Client, base: &Url) -> AppResult<Option<EmbyServerIdentity>> {
    let response = client
        .get(endpoint(base, "System/Info/Public")?)
        .header("Accept", "application/json")
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to reach Emby server".into()))?;
    if response.status() == StatusCode::NOT_FOUND {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(AppError::Repository(format!(
            "Emby public system-info request failed with status {}",
            response.status()
        )));
    }
    let bytes = limited_bytes(response, JSON_LIMIT, "public system info").await?;
    let Ok(info) = scryer_codec::json::from_slice::<PublicSystemInfo>(&bytes) else {
        return Ok(None);
    };
    Ok(identity_from_public(base, info).ok())
}

pub(super) async fn resolve_api_base(
    client: &Client,
    _connection_id: &str,
    base_url: &str,
) -> AppResult<EmbyServerIdentity> {
    let base = normalized_candidate(base_url)?;
    if let Some(identity) = probe_public(client, &base).await? {
        return Ok(identity);
    }
    let trimmed_path = base.path().trim_end_matches('/');
    if trimmed_path
        .rsplit('/')
        .next()
        .is_some_and(|part| part.eq_ignore_ascii_case("emby"))
    {
        return Err(AppError::validation_refused(
            crate::error_reasons::EmbyReason::ServerNotRecognized,
            "the supplied URL is not an Emby server",
        ));
    }
    let fallback = endpoint(&base, "emby/")?;
    probe_public(client, &fallback).await?.ok_or_else(|| {
        AppError::validation_refused(
            crate::error_reasons::EmbyReason::ServerNotRecognized,
            "the supplied URL is not an Emby server",
        )
    })
}

async fn authenticated_system_info(
    client: &Client,
    connection_id: &str,
    base: &Url,
    token: &str,
    user_id: Option<&str>,
) -> AppResult<EmbyServerIdentity> {
    let mut request = client
        .get(endpoint(base, "System/Info")?)
        .header("Accept", "application/json")
        .header("X-Emby-Token", token);
    if let Some(user_id) = user_id {
        request = request.header(
            "X-Emby-Authorization",
            client_authorization(connection_id, Some(user_id)),
        );
    }
    let response = request
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to reach Emby server".into()))?;
    match response.status() {
        status if status.is_success() => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::CredentialInvalid,
                "Emby credential is invalid",
            ));
        }
        status => {
            return Err(AppError::Repository(format!(
                "Emby system info failed with status {status}"
            )));
        }
    }
    let info: SystemInfo = json_response(response, "system info").await?;
    let identity = EmbyServerIdentity {
        api_base_url: base.as_str().trim_end_matches('/').to_string(),
        server_id: non_empty(info.id)
            .ok_or_else(|| AppError::Repository("Emby system info omitted Id".into()))?,
        server_name: non_empty(info.server_name)
            .ok_or_else(|| AppError::Repository("Emby system info omitted ServerName".into()))?,
        version: non_empty(info.version)
            .ok_or_else(|| AppError::Repository("Emby system info omitted Version".into()))?,
    };
    Ok(identity)
}

fn require_server_id(identity: &EmbyServerIdentity, expected: Option<&str>) -> AppResult<()> {
    if expected
        .map(str::trim)
        .filter(|v| !v.is_empty())
        .is_some_and(|expected| expected != identity.server_id)
    {
        return Err(AppError::validation_refused(
            crate::error_reasons::EmbyReason::ServerIdentityMismatch,
            "Emby server identity does not match the saved connection",
        ));
    }
    Ok(())
}

pub(super) async fn test_api_key(
    client: &Client,
    connection_id: &str,
    base_url: &str,
    api_key: &str,
    expected_server_id: Option<&str>,
) -> AppResult<EmbyServerIdentity> {
    let public = resolve_api_base(client, connection_id, base_url).await?;
    require_server_id(&public, expected_server_id)?;
    let base = normalized_candidate(&public.api_base_url)?;
    let authenticated =
        authenticated_system_info(client, connection_id, &base, api_key.trim(), None).await?;
    require_server_id(&authenticated, Some(&public.server_id))?;
    let mut users = endpoint(&base, "Users/Query")?;
    users
        .query_pairs_mut()
        .append_pair("IsDisabled", "false")
        .append_pair("StartIndex", "0")
        .append_pair("Limit", "1");
    let response = client
        .get(users)
        .header("Accept", "application/json")
        .header("X-Emby-Token", api_key.trim())
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to validate Emby user-list access".into()))?;
    match response.status() {
        status if status.is_success() => Ok(authenticated),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => Err(AppError::unauthorized_reason(
            crate::error_reasons::EmbyReason::UserListAccessDenied,
            "Emby API key is invalid or cannot list users",
        )),
        status => Err(AppError::Repository(format!(
            "Emby user-list validation failed with status {status}"
        ))),
    }
}

async fn authenticate_local(
    client: &Client,
    connection_id: &str,
    base: &Url,
    username: &str,
    password: &str,
) -> AppResult<AuthResponse> {
    let response = client
        .post(endpoint(base, "Users/AuthenticateByName")?)
        .header("Accept", "application/json")
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, None),
        )
        .json(&AuthRequest { username, password })
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to reach Emby server".into()))?;
    match response.status() {
        StatusCode::OK => {}
        StatusCode::BAD_REQUEST | StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::CredentialsInvalid,
                "invalid Emby credentials",
            ));
        }
        status => {
            return Err(AppError::Repository(format!(
                "Emby authentication failed with status {status}"
            )));
        }
    }
    let auth: AuthResponse = json_response(response, "authentication").await?;
    if auth.user.id.trim().is_empty()
        || auth
            .user
            .name
            .as_deref()
            .map_or_default(str::trim)
            .is_empty()
        || non_empty(auth.access_token.clone()).is_none()
        || non_empty(auth.server_id.clone()).is_none()
    {
        return Err(AppError::Repository(
            "Emby authentication response omitted required fields".into(),
        ));
    }
    if auth
        .user
        .policy
        .as_ref()
        .is_some_and(|policy| policy.is_disabled)
    {
        return Err(AppError::unauthorized_reason(
            crate::error_reasons::EmbyReason::AccountDisabled,
            "Emby account is disabled",
        ));
    }
    Ok(auth)
}

async fn logout(client: &Client, connection_id: &str, base: &Url, user_id: &str, token: &str) {
    if let Err(error) = client
        .post(endpoint(base, "Sessions/Logout").expect("static Emby logout path"))
        .header("Accept", "application/json")
        .header("X-Emby-Token", token)
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, Some(user_id)),
        )
        .send()
        .await
    {
        let error_class = if error.is_timeout() {
            "timeout"
        } else if error.is_connect() {
            "connect"
        } else {
            "transport"
        };
        tracing::warn!(
            connection_id,
            operation = "emby_logout",
            error_class,
            "Emby logout failed"
        );
    }
}

async fn delete_api_key(
    client: &Client,
    connection_id: &str,
    base: &Url,
    user_id: &str,
    admin_token: &str,
    api_key: &str,
) -> AppResult<()> {
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::EmbyReason::BaseUrlPathForbidden,
                "Emby base URL cannot contain path segments",
            )
        })?
        .push("Auth")
        .push("Keys")
        .push(api_key);
    let response = client
        .delete(url)
        .header("Accept", "application/json")
        .header("X-Emby-Token", admin_token)
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, Some(user_id)),
        )
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to compensate Emby API key".into()))?;
    if response.status().is_success() || response.status() == StatusCode::NOT_FOUND {
        Ok(())
    } else {
        Err(AppError::Repository(format!(
            "Emby API key compensation failed with status {}",
            response.status()
        )))
    }
}

pub(super) async fn finish_api_key_exchange(
    client: &Client,
    connection_id: &str,
    cleanup: EmbyApiKeyExchangeCleanup,
    compensate_created_key: bool,
) {
    let Ok(base) = normalized_candidate(cleanup.api_base_url()) else {
        tracing::warn!(
            connection_id,
            operation = "emby_exchange_cleanup",
            error_class = "invalid_internal_url",
            "Emby API-key exchange cleanup failed"
        );
        return;
    };
    if compensate_created_key
        && let Some(api_key) = cleanup.created_api_key()
        && delete_api_key(
            client,
            connection_id,
            &base,
            cleanup.local_user_id(),
            cleanup.session_access_token(),
            api_key,
        )
        .await
        .is_err()
    {
        tracing::warn!(
            connection_id,
            operation = "emby_key_compensation",
            error_class = "upstream_failure",
            "Emby API-key compensation failed"
        );
    }
    logout(
        client,
        connection_id,
        &base,
        cleanup.local_user_id(),
        cleanup.session_access_token(),
    )
    .await;
}

async fn get_user(
    client: &Client,
    connection_id: &str,
    base: &Url,
    user_id: &str,
    token: &str,
) -> AppResult<UserDto> {
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::EmbyReason::BaseUrlPathForbidden,
                "Emby base URL cannot contain path segments",
            )
        })?
        .push("Users")
        .push(user_id);
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .header("X-Emby-Token", token)
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, Some(user_id)),
        )
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to verify Emby user".into()))?;
    match response.status() {
        status if status.is_success() => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::UserVerificationFailed,
                "Emby user verification failed",
            ));
        }
        status => {
            return Err(AppError::Repository(format!(
                "Emby user verification failed with status {status}"
            )));
        }
    }
    let user: UserDto = json_response(response, "user").await?;
    if user.id != user_id
        || user
            .policy
            .as_ref()
            .is_some_and(|policy| policy.is_disabled)
    {
        return Err(AppError::unauthorized_reason(
            crate::error_reasons::EmbyReason::UserVerificationFailed,
            "Emby user verification failed",
        ));
    }
    Ok(user)
}

async fn list_keys(
    client: &Client,
    connection_id: &str,
    base: &Url,
    user_id: &str,
    token: &str,
) -> AppResult<Vec<KeyInfo>> {
    let mut start = 0usize;
    let mut keys = Vec::new();
    let mut seen_pages = HashSet::new();
    loop {
        let mut url = endpoint(base, "Auth/Keys")?;
        url.query_pairs_mut()
            .append_pair("StartIndex", &start.to_string())
            .append_pair("Limit", &PAGE_LIMIT.to_string());
        let response = client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Emby-Token", token)
            .header(
                "X-Emby-Authorization",
                client_authorization(connection_id, Some(user_id)),
            )
            .send()
            .await
            .map_err(|_| AppError::Repository("failed to list Emby API keys".into()))?;
        match response.status() {
            status if status.is_success() => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::EmbyReason::ApiKeyListAccessDenied,
                    "Emby administrator cannot list API keys",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Emby API key listing failed with status {status}"
                )));
            }
        }
        let page: KeyQueryResult = json_response(response, "API key list").await?;
        let fingerprint = page
            .items
            .iter()
            .filter_map(|key| key.access_token.as_deref())
            .collect::<Vec<_>>()
            .join("\0");
        if !seen_pages.insert(fingerprint) && !page.items.is_empty() {
            return Err(AppError::Repository("Emby repeated an API key page".into()));
        }
        let count = page.items.len();
        let remaining = RECORD_LIMIT.saturating_sub(keys.len());
        keys.extend(page.items.into_iter().take(remaining));
        start += count;
        if count == 0 || start >= page.total_record_count || keys.len() >= RECORD_LIMIT {
            break;
        }
    }
    Ok(keys)
}

async fn exchange_admin_session(
    client: &Client,
    connection_id: &str,
    base: &Url,
    auth: &AuthResponse,
) -> AppResult<EmbyApiKeyExchange> {
    if !auth
        .user
        .policy
        .as_ref()
        .is_some_and(|policy| policy.is_administrator)
    {
        return Err(AppError::unauthorized_reason(
            crate::error_reasons::EmbyReason::LocalAdministratorRequired,
            "Emby account must be a local administrator",
        ));
    }
    let token = non_empty(auth.access_token.clone())
        .ok_or_else(|| AppError::Repository("Emby did not return an access token".into()))?;
    let server_id = non_empty(auth.server_id.clone())
        .ok_or_else(|| AppError::Repository("Emby did not return a server id".into()))?;
    let identity =
        authenticated_system_info(client, connection_id, base, &token, Some(&auth.user.id)).await?;
    require_server_id(&identity, Some(&server_id))?;
    let mut keys = list_keys(client, connection_id, base, &auth.user.id, &token).await?;
    keys.sort_by(|left, right| right.date_created.cmp(&left.date_created));
    for key in keys.iter().filter(|key| {
        key.app_name
            .as_deref()
            .is_some_and(|name| name.eq_ignore_ascii_case(SCRYER_PRODUCT))
    }) {
        if let Some(candidate) = non_empty(key.access_token.clone())
            && test_api_key(
                client,
                connection_id,
                identity.api_base_url.as_str(),
                &candidate,
                Some(&server_id),
            )
            .await
            .is_ok()
        {
            return Ok(EmbyApiKeyExchange {
                api_key: candidate,
                server_identity: identity,
                created_new_key: false,
                cleanup: Some(EmbyApiKeyExchangeCleanup::new(
                    base.as_str().trim_end_matches('/').to_string(),
                    auth.user.id.clone(),
                    token.clone(),
                    None,
                )),
            });
        }
    }
    let before = keys
        .into_iter()
        .filter_map(|key| non_empty(key.access_token))
        .collect::<HashSet<_>>();
    let mut create_url = endpoint(base, "Auth/Keys")?;
    create_url
        .query_pairs_mut()
        .append_pair("App", SCRYER_PRODUCT);
    let response = client
        .post(create_url)
        .header("Accept", "application/json")
        .header("X-Emby-Token", &token)
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, Some(&auth.user.id)),
        )
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to create Emby API key".into()))?;
    if !response.status().is_success() {
        return Err(AppError::Repository(format!(
            "Emby API key creation failed with status {}",
            response.status()
        )));
    }
    let mut keys = list_keys(client, connection_id, base, &auth.user.id, &token).await?;
    keys.sort_by(|left, right| right.date_created.cmp(&left.date_created));
    let api_key = keys
        .into_iter()
        .filter(|key| {
            key.app_name
                .as_deref()
                .is_some_and(|name| name.eq_ignore_ascii_case(SCRYER_PRODUCT))
        })
        .filter_map(|key| non_empty(key.access_token))
        .find(|key| !before.contains(key))
        .ok_or_else(|| {
            AppError::Repository(
                "Emby created an API key but did not expose it through Auth/Keys".into(),
            )
        })?;
    if let Err(error) = test_api_key(
        client,
        connection_id,
        identity.api_base_url.as_str(),
        &api_key,
        Some(&server_id),
    )
    .await
    {
        let cleanup = EmbyApiKeyExchangeCleanup::new(
            base.as_str().trim_end_matches('/').to_string(),
            auth.user.id.clone(),
            token.clone(),
            Some(api_key),
        );
        finish_api_key_exchange(client, connection_id, cleanup, true).await;
        return Err(error);
    }
    Ok(EmbyApiKeyExchange {
        api_key: api_key.clone(),
        server_identity: identity,
        created_new_key: true,
        cleanup: Some(EmbyApiKeyExchangeCleanup::new(
            base.as_str().trim_end_matches('/').to_string(),
            auth.user.id.clone(),
            token,
            Some(api_key),
        )),
    })
}

pub(super) async fn exchange_local_admin_api_key(
    client: &Client,
    connection_id: &str,
    base_url: &str,
    username: &str,
    password: &str,
) -> AppResult<EmbyApiKeyExchange> {
    let identity = resolve_api_base(client, connection_id, base_url).await?;
    let base = normalized_candidate(&identity.api_base_url)?;
    let auth = authenticate_local(client, connection_id, &base, username.trim(), password).await?;
    let result = async {
        require_server_id(&identity, auth.server_id.as_deref())?;
        exchange_admin_session(client, connection_id, &base, &auth).await
    }
    .await;
    if result.is_err()
        && let Some(token) = non_empty(auth.access_token.clone())
    {
        logout(client, connection_id, &base, &auth.user.id, &token).await;
    }
    result
}

async fn authenticate_connect(
    client: &Client,
    connect_base: &Url,
    username_or_email: &str,
    password: &str,
) -> AppResult<ConnectSession> {
    let body = url::form_urlencoded::Serializer::new(String::new())
        .append_pair("nameOrEmail", username_or_email)
        .append_pair("rawpw", password)
        .finish();
    let response = client
        .post(endpoint(connect_base, "user/authenticate")?)
        .header("Accept", "application/json")
        .header(
            "X-Application",
            format!("{SCRYER_PRODUCT}/{SCRYER_VERSION}"),
        )
        .header(
            "Content-Type",
            "application/x-www-form-urlencoded; charset=UTF-8",
        )
        .body(body)
        .send()
        .await
        .map_err(|error| {
            AppError::Repository(if error.is_timeout() {
                "Emby Connect discovery timed out during authentication".into()
            } else {
                "failed to reach Emby Connect".into()
            })
        })?;
    match response.status() {
        status if status.is_success() => {}
        StatusCode::BAD_REQUEST
        | StatusCode::UNAUTHORIZED
        | StatusCode::FORBIDDEN
        | StatusCode::NOT_FOUND => {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::ConnectCredentialsInvalid,
                "invalid Emby Connect credentials",
            ));
        }
        status => {
            return Err(AppError::Repository(format!(
                "Emby Connect authentication failed with status {status}"
            )));
        }
    }
    let auth: ConnectAuthResponse = json_response(response, "Connect authentication").await?;
    let user_id = non_empty(auth.connect_user_id)
        .or_else(|| auth.user.and_then(|user| non_empty(user.id)))
        .ok_or_else(|| AppError::Repository("Emby Connect response omitted user id".into()))?;
    let access_token = non_empty(auth.access_token)
        .ok_or_else(|| AppError::Repository("Emby Connect response omitted access token".into()))?;
    Ok(ConnectSession {
        user_id,
        access_token,
    })
}

async fn connect_servers(
    client: &Client,
    connect_base: &Url,
    session: &ConnectSession,
) -> AppResult<Vec<ConnectServerSecret>> {
    let mut url = endpoint(connect_base, "servers")?;
    url.query_pairs_mut()
        .append_pair("userId", &session.user_id);
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .header(
            "X-Application",
            format!("{SCRYER_PRODUCT}/{SCRYER_VERSION}"),
        )
        .header("X-Connect-UserToken", &session.access_token)
        .send()
        .await
        .map_err(|error| {
            AppError::Repository(if error.is_timeout() {
                "Emby Connect discovery timed out while loading servers".into()
            } else {
                "failed to discover Emby Connect servers".into()
            })
        })?;
    match response.status() {
        status if status.is_success() => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::ConnectCredentialsInvalid,
                "invalid Emby Connect credentials",
            ));
        }
        status => {
            return Err(AppError::Repository(format!(
                "Emby Connect server discovery failed with status {status}"
            )));
        }
    }
    let entries: Vec<ConnectServerWire> = json_response(response, "Connect server list").await?;
    let mut dedup = HashMap::new();
    for entry in entries {
        let Some(system_id) = non_empty(entry.system_id) else {
            continue;
        };
        let Some(access_key) = non_empty(entry.access_key) else {
            continue;
        };
        let Some(name) = non_empty(entry.name) else {
            continue;
        };
        let user_type = match entry
            .user_type
            .as_deref()
            .unwrap_or_default()
            .trim()
            .to_ascii_lowercase()
            .as_str()
        {
            "linkeduser" | "linked_user" => EmbyConnectUserType::LinkedUser,
            "guest" => EmbyConnectUserType::Guest,
            _ => EmbyConnectUserType::Unknown,
        };
        dedup
            .entry(system_id.clone())
            .or_insert(ConnectServerSecret {
                system_id,
                access_key,
                name,
                user_type,
                local_address: non_empty(entry.local_address),
                remote_address: non_empty(entry.url),
            });
    }
    Ok(dedup.into_values().collect())
}

async fn probe_connect_address(
    client: &Client,
    connection_id: &str,
    address: Option<&str>,
    expected_id: &str,
) -> (Option<String>, EmbyConnectAddressStatus) {
    let Some(address) = address else {
        return (None, EmbyConnectAddressStatus::InvalidUrl);
    };
    if normalized_candidate(address).is_err() {
        return (None, EmbyConnectAddressStatus::InvalidUrl);
    }
    match resolve_api_base(client, connection_id, address).await {
        Ok(identity) if identity.server_id == expected_id => (
            Some(identity.api_base_url),
            EmbyConnectAddressStatus::Reachable,
        ),
        Ok(_) => (None, EmbyConnectAddressStatus::ServerIdMismatch),
        Err(
            AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. },
        ) => (None, EmbyConnectAddressStatus::InvalidUrl),
        Err(_) => (None, EmbyConnectAddressStatus::Unreachable),
    }
}

pub(super) async fn discover_connect_servers(
    client: &Client,
    connect_base: &Url,
    username_or_email: &str,
    password: &str,
) -> AppResult<Vec<EmbyConnectServer>> {
    discover_connect_servers_with_timeout(
        client,
        connect_base,
        username_or_email,
        password,
        CONNECT_DISCOVERY_TIMEOUT,
    )
    .await
}

async fn discover_connect_servers_with_timeout(
    client: &Client,
    connect_base: &Url,
    username_or_email: &str,
    password: &str,
    timeout: std::time::Duration,
) -> AppResult<Vec<EmbyConnectServer>> {
    discover_connect_servers_until(
        client,
        connect_base,
        username_or_email,
        password,
        tokio::time::sleep(timeout),
        || {},
    )
    .await
}

/// Discovery bounded by `deadline`: authentication and the server list fail
/// when it fires first, and address probes still in flight then report
/// unreachable. Like `tokio::time::timeout`, each step is polled before the
/// deadline. `on_probe_recorded` runs after each probe result lands, so a
/// test can end discovery at a known point instead of racing a timer.
async fn discover_connect_servers_until(
    client: &Client,
    connect_base: &Url,
    username_or_email: &str,
    password: &str,
    deadline: impl std::future::Future<Output = ()>,
    mut on_probe_recorded: impl FnMut(),
) -> AppResult<Vec<EmbyConnectServer>> {
    let timed_out = || AppError::Repository("Emby Connect discovery timed out".into());
    tokio::pin!(deadline);
    let session = tokio::select! {
        biased;
        session = authenticate_connect(client, connect_base, username_or_email.trim(), password) => session?,
        () = &mut deadline => return Err(timed_out()),
    };
    let secrets = tokio::select! {
        biased;
        secrets = connect_servers(client, connect_base, &session) => secrets?,
        () = &mut deadline => return Err(timed_out()),
    };

    let mut servers = secrets
        .iter()
        .map(|secret| EmbyConnectServer {
            server_id: secret.system_id.clone(),
            name: secret.name.clone(),
            user_type: secret.user_type,
            local_address: secret.local_address.clone(),
            remote_address: secret.remote_address.clone(),
            local_api_base_url: None,
            remote_api_base_url: None,
            local_status: EmbyConnectAddressStatus::Unreachable,
            remote_status: EmbyConnectAddressStatus::Unreachable,
            suggested_base_url: None,
        })
        .collect::<Vec<_>>();

    let probes = secrets
        .iter()
        .enumerate()
        .flat_map(|(index, secret)| {
            [
                (
                    index,
                    true,
                    secret.local_address.clone(),
                    secret.system_id.clone(),
                ),
                (
                    index,
                    false,
                    secret.remote_address.clone(),
                    secret.system_id.clone(),
                ),
            ]
        })
        .collect::<Vec<_>>();
    let mut probes = stream::iter(probes)
        .map(|(index, is_local, address, system_id)| {
            let client = client.clone();
            async move {
                let result = probe_connect_address(
                    &client,
                    "connect-discovery",
                    address.as_deref(),
                    &system_id,
                )
                .await;
                (index, is_local, result)
            }
        })
        .buffer_unordered(CONNECT_PROBE_CONCURRENCY);

    loop {
        let next = tokio::select! {
            biased;
            next = probes.next() => next,
            () = &mut deadline => break,
        };
        let Some((index, is_local, (api_base_url, status))) = next else {
            break;
        };
        let server = &mut servers[index];
        if is_local {
            server.local_api_base_url = api_base_url;
            server.local_status = status;
        } else {
            server.remote_api_base_url = api_base_url;
            server.remote_status = status;
        }
        on_probe_recorded();
    }

    for server in &mut servers {
        server.suggested_base_url = server
            .local_api_base_url
            .clone()
            .or_else(|| server.remote_api_base_url.clone());
    }
    servers.sort_by(|a, b| {
        a.name
            .to_ascii_lowercase()
            .cmp(&b.name.to_ascii_lowercase())
            .then_with(|| a.server_id.cmp(&b.server_id))
    });
    Ok(servers)
}

async fn exchange_connect_session(
    client: &Client,
    connection_id: &str,
    base: &Url,
    connect_user_id: &str,
    access_key: &str,
) -> AppResult<AuthResponse> {
    let mut url = endpoint(base, "Connect/Exchange")?;
    url.query_pairs_mut()
        .append_pair("format", "json")
        .append_pair("ConnectUserId", connect_user_id);
    let response = client
        .get(url)
        .header("Accept", "application/json")
        .header("X-Emby-Token", access_key)
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, None),
        )
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to exchange Emby Connect session".into()))?;
    match response.status() {
        status if status.is_success() => {}
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND => {
            return Err(AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::ConnectSignInFailed,
                "Emby Connect sign-in failed",
            ));
        }
        status => {
            return Err(AppError::Repository(format!(
                "Emby Connect exchange failed with status {status}"
            )));
        }
    }
    let exchange: ConnectExchangeResponse = json_response(response, "Connect exchange").await?;
    let user_id = non_empty(exchange.local_user_id)
        .ok_or_else(|| AppError::Repository("Emby Connect exchange omitted LocalUserId".into()))?;
    let token = non_empty(exchange.access_token)
        .ok_or_else(|| AppError::Repository("Emby Connect exchange omitted AccessToken".into()))?;
    let user = get_user(client, connection_id, base, &user_id, &token).await?;
    let info =
        authenticated_system_info(client, connection_id, base, &token, Some(&user_id)).await?;
    Ok(AuthResponse {
        user,
        access_token: Some(token),
        server_id: Some(info.server_id),
    })
}

async fn connect_auth_for_server(
    client: &Client,
    connect_base: &Url,
    connection_id: &str,
    base_url: &str,
    expected_server_id: &str,
    username_or_email: &str,
    password: &str,
) -> AppResult<(Url, AuthResponse)> {
    let session =
        authenticate_connect(client, connect_base, username_or_email.trim(), password).await?;
    let secret = connect_servers(client, connect_base, &session)
        .await?
        .into_iter()
        .find(|server| server.system_id == expected_server_id)
        .ok_or_else(|| {
            AppError::unauthorized_reason(
                crate::error_reasons::EmbyReason::ConnectServerAccessDenied,
                "Emby Connect account cannot access the configured server",
            )
        })?;
    let mut candidates = vec![base_url.to_string()];
    if let Some(local) = secret.local_address.clone() {
        candidates.push(local);
    }
    if let Some(remote) = secret.remote_address.clone() {
        candidates.push(remote);
    }
    let mut last_error = None;
    for candidate in candidates {
        match resolve_api_base(client, connection_id, &candidate).await {
            Ok(identity) if identity.server_id == expected_server_id => {
                let base = normalized_candidate(&identity.api_base_url)?;
                match exchange_connect_session(
                    client,
                    connection_id,
                    &base,
                    &session.user_id,
                    &secret.access_key,
                )
                .await
                {
                    Ok(auth) => {
                        require_server_id(&identity, auth.server_id.as_deref())?;
                        return Ok((base, auth));
                    }
                    Err(error) => last_error = Some(error),
                }
            }
            Ok(_) => {
                last_error = Some(AppError::validation_refused(
                    crate::error_reasons::EmbyReason::ServerIdentityMismatch,
                    "Emby server identity does not match the saved connection",
                ))
            }
            Err(error) => last_error = Some(error),
        }
    }
    Err(last_error
        .unwrap_or_else(|| AppError::Repository("no reachable Emby Connect address".into())))
}

pub(super) async fn exchange_connect_admin_api_key(
    client: &Client,
    connect_base: &Url,
    connection_id: &str,
    base_url: &str,
    server_id: &str,
    username_or_email: &str,
    password: &str,
) -> AppResult<EmbyApiKeyExchange> {
    let (base, auth) = connect_auth_for_server(
        client,
        connect_base,
        connection_id,
        base_url,
        server_id,
        username_or_email,
        password,
    )
    .await?;
    let result = exchange_admin_session(client, connection_id, &base, &auth).await;
    if result.is_err()
        && let Some(token) = non_empty(auth.access_token.clone())
    {
        logout(client, connection_id, &base, &auth.user.id, &token).await;
    }
    result
}

fn avatar_proxy_url(connection_id: &str, user_id: &str, tag: Option<&str>) -> Option<String> {
    let tag = tag.map(str::trim).filter(|value| !value.is_empty())?;
    let encode =
        |value: &str| url::form_urlencoded::byte_serialize(value.as_bytes()).collect::<String>();
    Some(format!(
        "/api/media-server-avatars/{}/{}/{}",
        encode(connection_id),
        encode(user_id),
        encode(tag)
    ))
}

fn verified_identity(connection_id: &str, user: &UserDto) -> VerifiedExternalIdentity {
    let username = user
        .name
        .clone()
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| user.id.clone());
    let remote_password_configured = match (user.has_password, user.has_configured_password) {
        (None, None) => None,
        (a, b) => Some(a.unwrap_or(true) && b.unwrap_or(true)),
    };
    VerifiedExternalIdentity {
        provider: ExternalAccountProvider::Emby,
        connection_id: connection_id.to_string(),
        external_user_id: user.id.clone(),
        username: username.clone(),
        display_name: Some(username),
        avatar_url: avatar_proxy_url(connection_id, &user.id, user.primary_image_tag.as_deref()),
        remote_password_configured,
    }
}

pub(super) async fn verify_local_identity(
    client: &Client,
    connection_id: &str,
    base_url: &str,
    expected_server_id: &str,
    username: &str,
    password: &str,
) -> AppResult<VerifiedExternalIdentity> {
    let identity = resolve_api_base(client, connection_id, base_url).await?;
    require_server_id(&identity, Some(expected_server_id))?;
    let base = normalized_candidate(&identity.api_base_url)?;
    let auth = authenticate_local(client, connection_id, &base, username.trim(), password).await?;
    let token = non_empty(auth.access_token.clone()).ok_or_else(|| {
        AppError::Repository("Emby authentication response omitted AccessToken".into())
    })?;
    let result = async {
        require_server_id(&identity, auth.server_id.as_deref())?;
        let authenticated =
            authenticated_system_info(client, connection_id, &base, &token, Some(&auth.user.id))
                .await?;
        require_server_id(&authenticated, Some(expected_server_id))?;
        let user = get_user(client, connection_id, &base, &auth.user.id, &token).await?;
        Ok(verified_identity(connection_id, &user))
    }
    .await;
    logout(client, connection_id, &base, &auth.user.id, &token).await;
    result
}

pub(super) async fn verify_connect_identity(
    client: &Client,
    connect_base: &Url,
    connection_id: &str,
    base_url: &str,
    expected_server_id: &str,
    username_or_email: &str,
    password: &str,
) -> AppResult<EmbyConnectIdentityVerification> {
    let (base, auth) = connect_auth_for_server(
        client,
        connect_base,
        connection_id,
        base_url,
        expected_server_id,
        username_or_email,
        password,
    )
    .await?;
    let token = non_empty(auth.access_token.clone())
        .ok_or_else(|| AppError::Repository("Emby Connect exchange omitted AccessToken".into()))?;
    let result = Ok(EmbyConnectIdentityVerification {
        identity: verified_identity(connection_id, &auth.user),
        resolved_api_base_url: base.as_str().trim_end_matches('/').to_string(),
    });
    logout(client, connection_id, &base, &auth.user.id, &token).await;
    result
}

pub(super) async fn list_users(
    client: &Client,
    connection_id: &str,
    base_url: &str,
    api_key: &str,
    search: Option<&str>,
) -> AppResult<Vec<EmbyServerUser>> {
    let base = normalized_candidate(base_url)?;
    let mut start = 0usize;
    let mut users = Vec::new();
    let mut seen_pages = HashSet::new();
    loop {
        let mut url = endpoint(&base, "Users/Query")?;
        url.query_pairs_mut()
            .append_pair("IsDisabled", "false")
            .append_pair("StartIndex", &start.to_string())
            .append_pair("Limit", &PAGE_LIMIT.to_string())
            .append_pair("SortOrder", "Ascending");
        let response = client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Emby-Token", api_key.trim())
            .send()
            .await
            .map_err(|_| AppError::Repository("failed to list Emby users".into()))?;
        match response.status() {
            status if status.is_success() => {}
            StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN => {
                return Err(AppError::unauthorized_reason(
                    crate::error_reasons::EmbyReason::UserListAccessDenied,
                    "Emby API key is invalid or cannot list users",
                ));
            }
            status => {
                return Err(AppError::Repository(format!(
                    "Emby user listing failed with status {status}"
                )));
            }
        }
        let page: UserQueryResult = json_response(response, "user list").await?;
        let fingerprint = page
            .items
            .iter()
            .map(|user| user.id.as_str())
            .collect::<Vec<_>>()
            .join("\0");
        if !seen_pages.insert(fingerprint) && !page.items.is_empty() {
            return Err(AppError::Repository(
                "Emby repeated a user-list page".into(),
            ));
        }
        let count = page.items.len();
        let remaining = RECORD_LIMIT.saturating_sub(start);
        users.extend(page.items.into_iter().take(remaining).filter(|user| {
            !user
                .policy
                .as_ref()
                .is_some_and(|policy| policy.is_disabled)
        }));
        start += count;
        if count == 0 || start >= page.total_record_count || start >= RECORD_LIMIT {
            break;
        }
    }
    let search = search
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase);
    let mut users = users
        .into_iter()
        .filter(|user| {
            search.as_ref().is_none_or(|search| {
                [
                    Some(user.id.as_str()),
                    user.name.as_deref(),
                    user.connect_user_name.as_deref(),
                ]
                .into_iter()
                .flatten()
                .any(|value| value.to_ascii_lowercase().contains(search))
            })
        })
        .map(|user| {
            let username = user
                .name
                .clone()
                .filter(|name| !name.trim().is_empty())
                .unwrap_or_else(|| user.id.clone());
            EmbyServerUser {
                id: user.id.clone(),
                username: username.clone(),
                display_name: Some(username),
                avatar_url: avatar_proxy_url(
                    connection_id,
                    &user.id,
                    user.primary_image_tag.as_deref(),
                ),
            }
        })
        .collect::<Vec<_>>();
    users.sort_by(|a, b| {
        a.username
            .to_ascii_lowercase()
            .cmp(&b.username.to_ascii_lowercase())
            .then_with(|| a.id.cmp(&b.id))
    });
    Ok(users)
}

/// The image types an avatar may have: pictures only, no document a browser
/// would run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum AvatarImageType {
    Png,
    Jpeg,
    Webp,
    Gif,
}

impl AvatarImageType {
    /// The type a `Content-Type` header names, whatever its casing and
    /// parameters.
    fn parse(content_type: &str) -> Option<Self> {
        let essence = content_type.split(';').next().unwrap_or_default().trim();
        [
            ("image/png", Self::Png),
            ("image/jpeg", Self::Jpeg),
            // Not a registered name, but servers send it.
            ("image/jpg", Self::Jpeg),
            ("image/webp", Self::Webp),
            ("image/gif", Self::Gif),
        ]
        .into_iter()
        .find_map(|(name, image_type)| essence.eq_ignore_ascii_case(name).then_some(image_type))
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Png => "image/png",
            Self::Jpeg => "image/jpeg",
            Self::Webp => "image/webp",
            Self::Gif => "image/gif",
        }
    }
}

pub(super) async fn fetch_avatar(
    client: &Client,
    base_url: &str,
    api_key: &str,
    user_id: &str,
    image_tag: &str,
) -> AppResult<Option<EmbyAvatar>> {
    if user_id.is_empty() || image_tag.is_empty() || user_id.len() > 256 || image_tag.len() > 256 {
        return Err(AppError::validation_refused(
            crate::error_reasons::EmbyReason::AvatarIdInvalid,
            "invalid Emby avatar identifier",
        ));
    }
    let base = normalized_candidate(base_url)?;
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| {
            AppError::validation_refused(
                crate::error_reasons::EmbyReason::BaseUrlPathForbidden,
                "Emby base URL cannot contain path segments",
            )
        })?
        .push("Users")
        .push(user_id)
        .push("Images")
        .push("Primary");
    url.query_pairs_mut()
        .append_pair("Tag", image_tag)
        .append_pair("MaxWidth", "256")
        .append_pair("MaxHeight", "256")
        .append_pair("Quality", "90");
    let response = client
        .get(url)
        .header("X-Emby-Token", api_key.trim())
        .send()
        .await
        .map_err(|_| AppError::Repository("failed to fetch Emby avatar".into()))?;
    if matches!(
        response.status(),
        StatusCode::UNAUTHORIZED | StatusCode::FORBIDDEN | StatusCode::NOT_FOUND
    ) {
        return Ok(None);
    }
    if !response.status().is_success() {
        return Err(AppError::Repository(format!(
            "Emby avatar request failed with status {}",
            response.status()
        )));
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(AvatarImageType::parse)
        .ok_or_else(|| {
            AppError::Repository("Emby avatar response was not an image of an accepted type".into())
        })?;
    let etag = response
        .headers()
        .get(reqwest::header::ETAG)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let last_modified = response
        .headers()
        .get(reqwest::header::LAST_MODIFIED)
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let bytes = limited_bytes(response, AVATAR_LIMIT, "avatar").await?;
    Ok(Some(EmbyAvatar {
        content_type: content_type.as_str().to_string(),
        bytes,
        etag,
        last_modified,
    }))
}

/// Walk the Emby catalog with Emby's own credential path (`X-Emby-Token`
/// plus the `Emby` client header). Jellyfin has its own scan; the two
/// servers share no request code.
pub(super) async fn scan_catalog(
    client: &Client,
    connection_id: &str,
    base_url: &str,
    api_key: &str,
    recent_only: bool,
    limits: CatalogScanLimits,
) -> AppResult<Vec<MediaServerCatalogItem>> {
    let base = normalized_candidate(base_url)?;
    let api_key = api_key.trim();
    let mut start = 0usize;
    let mut catalog = Vec::new();
    let mut pager = CatalogPager::new("Emby", limits);
    loop {
        let mut url = endpoint(&base, "Items")?;
        url.query_pairs_mut()
            .append_pair("Recursive", "true")
            .append_pair("IncludeItemTypes", "Movie,Series,Episode")
            .append_pair("Fields", CATALOG_FIELDS)
            .append_pair("StartIndex", &start.to_string())
            .append_pair("Limit", &CATALOG_PAGE_SIZE.to_string());
        if recent_only {
            url.query_pairs_mut()
                .append_pair("SortBy", "DateCreated,DateLastContentAdded")
                .append_pair("SortOrder", "Descending");
        }
        let response = client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Emby-Token", api_key)
            .header(
                "X-Emby-Authorization",
                client_authorization(connection_id, None),
            )
            .send()
            .await
            .map_err(|error| AppError::Repository(format!("Emby catalog scan failed: {error}")))?;
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "Emby catalog scan failed with status {}",
                response.status()
            )));
        }
        let page: Object<CatalogPage> =
            read_catalog_json(response, limits).await.map_err(|error| {
                AppError::Repository(format!("invalid Emby catalog response: {error}"))
            })?;
        let CatalogPage { items, total } = page.into_inner();
        let items = items.into_inner();
        let page_len = items.len();
        pager.record_page(items.iter().map(|row| row.0.id.0.clone()))?;
        catalog.extend(
            items
                .into_iter()
                .filter_map(|row| catalog_item(row.into_inner())),
        );
        start += page_len;
        let total = total.get().unwrap_or(0) as usize;
        if recent_only || page_len < CATALOG_PAGE_SIZE || (total > 0 && start >= total) {
            return hydrate_parent_series(client, connection_id, &base, api_key, catalog, limits)
                .await;
        }
        pager.ensure_another_page_allowed()?;
    }
}

async fn hydrate_parent_series(
    client: &Client,
    connection_id: &str,
    base: &Url,
    api_key: &str,
    mut catalog: Vec<MediaServerCatalogItem>,
    limits: CatalogScanLimits,
) -> AppResult<Vec<MediaServerCatalogItem>> {
    let mut known_series_ids = catalog
        .iter()
        .filter(|item| item.kind == MediaServerCatalogItemKind::Series)
        .map(|item| item.provider_item_id.clone())
        .collect::<HashSet<_>>();
    let missing_series_ids = catalog
        .iter()
        .filter(|item| item.kind == MediaServerCatalogItemKind::Episode)
        .filter_map(|item| item.series_provider_item_id.clone())
        .filter(|series_id| known_series_ids.insert(series_id.clone()))
        .collect::<Vec<_>>();

    for series_id in missing_series_ids {
        // The list endpoint's `Ids=` filter, as the scan above uses: it needs
        // no resolved user, so an API-key caller is served on every version.
        let mut url = endpoint(base, "Items")?;
        url.query_pairs_mut()
            .append_pair("Ids", &series_id)
            .append_pair("Fields", CATALOG_FIELDS);
        let response = client
            .get(url)
            .header("Accept", "application/json")
            .header("X-Emby-Token", api_key)
            .header(
                "X-Emby-Authorization",
                client_authorization(connection_id, None),
            )
            .send()
            .await
            .map_err(|error| {
                AppError::Repository(format!("Emby parent-series lookup failed: {error}"))
            })?;
        if response.status() == StatusCode::NOT_FOUND {
            continue;
        }
        if !response.status().is_success() {
            return Err(AppError::Repository(format!(
                "Emby parent-series lookup failed with status {}",
                response.status()
            )));
        }
        let page: Object<CatalogPage> =
            read_catalog_json(response, limits).await.map_err(|error| {
                AppError::Repository(format!("invalid Emby parent-series response: {error}"))
            })?;
        // A series that no longer exists yields an empty page rather than a 404.
        let Some(series) = page
            .into_inner()
            .items
            .into_inner()
            .into_iter()
            .next()
            .and_then(|row| catalog_item(row.into_inner()))
        else {
            continue;
        };
        if series.kind == MediaServerCatalogItemKind::Series {
            catalog.push(series);
        }
    }
    Ok(catalog)
}

/// Ask Emby to re-read specific folders: `POST /Library/Media/Updated` with
/// one `MediaUpdateInfo` per path, the notification its own filesystem
/// watcher raises. Targeted, never a full library scan.
pub(super) async fn refresh_paths(
    client: &Client,
    connection_id: &str,
    base_url: &str,
    api_key: &str,
    paths: &[&str],
) -> AppResult<()> {
    let base = normalized_candidate(base_url)?;
    let url = endpoint(&base, "Library/Media/Updated")?;
    let body = scryer_codec::json::to_vec(&MediaUpdates {
        updates: paths
            .iter()
            .map(|path| MediaUpdate {
                path,
                update_type: "Modified",
            })
            .collect(),
    })
    .map_err(|error| AppError::Repository(format!("Emby refresh failed: {error}")))?;
    let response = client
        .post(url)
        .header("Accept", "application/json")
        .header("X-Emby-Token", api_key.trim())
        .header(
            "X-Emby-Authorization",
            client_authorization(connection_id, None),
        )
        .header("Content-Type", "application/json")
        .body(body)
        .send()
        .await
        .map_err(|error| AppError::Repository(format!("Emby refresh failed: {error}")))?;
    if !response.status().is_success() {
        return Err(AppError::Repository(format!(
            "Emby refresh failed with status {}",
            response.status()
        )));
    }
    Ok(())
}

/// The `Library/Media/Updated` body: one `MediaUpdateInfo` per path.
#[derive(Serialize)]
struct MediaUpdates<'a> {
    #[serde(rename = "Updates")]
    updates: Vec<MediaUpdate<'a>>,
}

#[derive(Serialize)]
struct MediaUpdate<'a> {
    #[serde(rename = "Path")]
    path: &'a str,
    #[serde(rename = "UpdateType")]
    update_type: &'static str,
}

lenient_object! {
    /// One page of `GET /Items`: only the fields the scan reads. Any field of
    /// another shape reads as absent, as a row that is not an object reads as a
    /// row with nothing in it.
    struct CatalogPage (exact) {
        items: List<Object<CatalogRow>> = "Items",
        total: Unsigned = "TotalRecordCount",
    }
}

lenient_object! {
    /// One `BaseItemDto` row with the `CATALOG_FIELDS` the scan asks for.
    struct CatalogRow (exact) {
        kind: Text = "Type",
        id: Text = "Id",
        provider_ids: Entries<Text> = "ProviderIds",
        series_id: Text = "SeriesId",
        season_id: Text = "SeasonId",
        parent_index_number: Signed = "ParentIndexNumber",
        index_number: Signed = "IndexNumber",
        index_number_end: Signed = "IndexNumberEnd",
    }
}

/// The catalog kind of a row's `Type`; any other type is not catalogued.
fn catalog_kind(kind: &str) -> Option<MediaServerCatalogItemKind> {
    match kind {
        "Movie" => Some(MediaServerCatalogItemKind::Movie),
        "Series" => Some(MediaServerCatalogItemKind::Series),
        "Episode" => Some(MediaServerCatalogItemKind::Episode),
        _ => None,
    }
}

fn catalog_item(row: CatalogRow) -> Option<MediaServerCatalogItem> {
    let kind = catalog_kind(row.kind.as_deref()?)?;
    Some(MediaServerCatalogItem {
        kind,
        provider_item_id: row.id.as_deref()?.trim().to_string(),
        external_ids: provider_ids(row.provider_ids),
        series_provider_item_id: row.series_id.into_inner(),
        season_provider_item_id: (kind == MediaServerCatalogItemKind::Episode)
            .then_some(row.season_id)
            .and_then(Text::into_inner)
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty()),
        season_number: row.parent_index_number.get().map(|value| value as i32),
        episode_number: row.index_number.get().map(|value| value as i32),
        episode_number_end: row.index_number_end.get().map(|value| value as i32),
        file_names: Vec::new(),
    })
}

/// `ProviderIds` in the order sent; a value that is not a string is skipped.
fn provider_ids(values: Entries<Text>) -> Vec<ExternalId> {
    values
        .into_inner()
        .into_iter()
        .filter_map(|(source, value)| {
            value
                .into_inner()
                .map(|value| ExternalId::new(source, value))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::assert_matches;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use wiremock::matchers::{header, method, path, query_param};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    /// An Emby public-info endpoint that holds every request until all
    /// `barrier` parties have one in flight, then answers as `server_id`.
    /// wiremock can only delay a response for a fixed time, so it cannot
    /// prove requests overlap.
    async fn spawn_gated_public_info_server(
        server_id: &'static str,
        barrier: Arc<tokio::sync::Barrier>,
    ) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind gated Emby server");
        let uri = format!(
            "http://{}",
            listener.local_addr().expect("gated server address")
        );
        tokio::spawn(async move {
            loop {
                let Ok((mut stream, _)) = listener.accept().await else {
                    return;
                };
                let barrier = barrier.clone();
                tokio::spawn(async move {
                    let mut request = Vec::new();
                    let mut chunk = [0_u8; 1024];
                    while !request
                        .array_windows::<4>()
                        .any(|window| window == b"\r\n\r\n")
                    {
                        match stream.read(&mut chunk).await {
                            Ok(0) | Err(_) => return,
                            Ok(read) => request.extend_from_slice(&chunk[..read]),
                        }
                    }
                    barrier.wait().await;
                    let body = serde_json::json!({
                        "Id": server_id,
                        "ServerName": "Test Emby",
                        "Version": "4.9.5.0"
                    })
                    .to_string();
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                        body.len()
                    );
                    let _ = stream.write_all(response.as_bytes()).await;
                    let _ = stream.shutdown().await;
                });
            }
        });
        uri
    }

    fn test_client() -> Client {
        scryer_outbound_http::install_default_rustls_provider();
        Client::builder()
            .redirect(reqwest::redirect::Policy::none())
            .build()
            .expect("test HTTP client")
    }

    #[tokio::test]
    async fn catalog_scan_uses_the_emby_credential_path_only() {
        let server = MockServer::start().await;
        let no_media_browser_header =
            |request: &wiremock::Request| request.headers.get("authorization").is_none();
        // wiremock's `header` matcher splits a comma-separated value into a
        // list, so the `Emby` client header has to be compared whole.
        let emby_client_header = |request: &wiremock::Request| {
            request
                .headers
                .get("x-emby-authorization")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value == client_authorization("emby-main", None))
        };
        Mock::given(method("GET"))
            .and(path("/Items"))
            .and(query_param("StartIndex", "0"))
            .and(header("X-Emby-Token", "api-key"))
            .and(emby_client_header)
            .and(no_media_browser_header)
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [
                    {"Type": "Movie", "Id": "movie-1", "ProviderIds": {"Tmdb": "1001"}},
                    {"Type": "Episode", "Id": "episode-1", "SeriesId": "series-1",
                     "SeasonId": "season-1", "ParentIndexNumber": 2, "IndexNumber": 3}
                ],
                "TotalRecordCount": 2
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Items"))
            .and(query_param("Ids", "series-1"))
            .and(header("X-Emby-Token", "api-key"))
            .and(emby_client_header)
            .and(no_media_browser_header)
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [
                    {"Type": "Series", "Id": "series-1", "ProviderIds": {"Tvdb": "2002"}}
                ],
                "TotalRecordCount": 1
            })))
            .expect(1)
            .mount(&server)
            .await;

        let catalog = scan_catalog(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
            false,
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect("scan Emby catalog");

        assert_eq!(catalog.len(), 3);
        assert_eq!(catalog[0].kind, MediaServerCatalogItemKind::Movie);
        assert_eq!(catalog[0].external_ids[0].source, "Tmdb");
        assert_eq!(
            catalog[1].series_provider_item_id.as_deref(),
            Some("series-1")
        );
        assert_eq!(
            catalog[1].season_provider_item_id.as_deref(),
            Some("season-1")
        );
        assert_eq!(catalog[2].kind, MediaServerCatalogItemKind::Series);
        assert_eq!(catalog[2].provider_item_id, "series-1");
    }

    #[test]
    fn an_emby_episode_without_a_season_item_carries_none() {
        let item = catalog_item(catalog_row(serde_json::json!({
            "Type": "Episode", "Id": "episode-2", "SeriesId": "series-1",
            "ParentIndexNumber": 1, "IndexNumber": 1
        })))
        .expect("episode should parse");
        assert!(item.season_provider_item_id.is_none());
    }

    fn catalog_row(value: serde_json::Value) -> CatalogRow {
        let bytes = serde_json::to_vec(&value).expect("encode a test row");
        scryer_codec::json::from_slice(&bytes).expect("a catalog row always decodes")
    }

    #[test]
    fn an_emby_catalog_row_keeps_todays_loose_shapes() {
        let item = catalog_item(catalog_row(serde_json::json!({
            "Type": "Episode", "Id": " 41 ", "SeriesId": 9, "SeasonId": 7,
            "ParentIndexNumber": "1", "IndexNumber": 3, "IndexNumberEnd": null,
            "ProviderIds": {"Tvdb": "3003", "Tmdb": 4004}
        })))
        .expect("episode should parse");
        assert_eq!(item.provider_item_id, "41");
        assert_eq!(item.series_provider_item_id, None);
        assert_eq!(item.season_provider_item_id, None);
        assert_eq!(item.season_number, None);
        assert_eq!(item.episode_number, Some(3));
        assert_eq!(item.episode_number_end, None);
        assert_eq!(item.external_ids.len(), 1);
        assert_eq!(item.external_ids[0].source, "Tvdb");
        assert!(
            catalog_item(catalog_row(serde_json::json!({"Type": "Movie", "Id": 41}))).is_none()
        );
        assert!(
            catalog_item(catalog_row(
                serde_json::json!({"Type": "BoxSet", "Id": "1"})
            ))
            .is_none()
        );
    }

    /// A full page of synthetic movies whose ids start at `first`.
    fn full_catalog_page(first: usize) -> serde_json::Value {
        let items = (first..first + CATALOG_PAGE_SIZE)
            .map(|index| serde_json::json!({"Type": "Movie", "Id": index.to_string()}))
            .collect::<Vec<_>>();
        serde_json::json!({ "Items": items })
    }

    #[tokio::test]
    async fn catalog_scan_that_ignores_the_start_fails_instead_of_looping() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Items"))
            .respond_with(ResponseTemplate::new(200).set_body_json(full_catalog_page(0)))
            .expect(2)
            .mount(&server)
            .await;

        let error = scan_catalog(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
            false,
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect_err("a repeated page is not a complete catalog");
        assert_matches!(error, AppError::Repository(_), "{error:?}");
    }

    #[tokio::test]
    async fn catalog_scan_that_never_signals_its_end_fails_at_the_page_ceiling() {
        struct EndlessPages;
        impl wiremock::Respond for EndlessPages {
            fn respond(&self, request: &wiremock::Request) -> ResponseTemplate {
                let start = request
                    .url
                    .query_pairs()
                    .find(|(key, _)| key == "StartIndex")
                    .and_then(|(_, value)| value.parse::<usize>().ok())
                    .expect("start requested");
                ResponseTemplate::new(200).set_body_json(full_catalog_page(start))
            }
        }
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Items"))
            .respond_with(EndlessPages)
            .expect(3)
            .mount(&server)
            .await;

        let error = scan_catalog(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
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
    async fn catalog_answer_past_the_byte_limit_fails_the_scan() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Items"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [{"Type": "Movie", "Id": "1", "Name": "x".repeat(4096)}],
                "TotalRecordCount": 1
            })))
            .expect(2)
            .mount(&server)
            .await;

        let catalog = scan_catalog(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
            false,
            CatalogScanLimits::STANDARD,
        )
        .await
        .expect("the answer fits the standard limit");
        assert_eq!(catalog.len(), 1);
        let error = scan_catalog(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
            false,
            CatalogScanLimits {
                response_max_bytes: 1024,
                ..CatalogScanLimits::STANDARD
            },
        )
        .await
        .expect_err("an answer past the limit fails the scan");
        assert_matches!(error, AppError::Repository(_), "{error:?}");
    }

    /// FR-088 on the Emby side: one library-update notification carrying
    /// exactly the folders that changed, on Emby's own credential path.
    #[tokio::test]
    async fn refresh_posts_the_changed_paths_as_a_library_update() {
        let server = MockServer::start().await;
        let no_media_browser_header =
            |request: &wiremock::Request| request.headers.get("authorization").is_none();
        let emby_client_header = |request: &wiremock::Request| {
            request
                .headers
                .get("x-emby-authorization")
                .and_then(|value| value.to_str().ok())
                .is_some_and(|value| value == client_authorization("emby-main", None))
        };
        Mock::given(method("POST"))
            .and(path("/Library/Media/Updated"))
            .and(header("X-Emby-Token", "api-key"))
            .and(emby_client_header)
            .and(no_media_browser_header)
            .and(wiremock::matchers::body_json(serde_json::json!({
                "Updates": [
                    { "Path": "/data/tv/Some Show", "UpdateType": "Modified" },
                    { "Path": "/data/tv/Other Show", "UpdateType": "Modified" },
                ]
            })))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        refresh_paths(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
            &["/data/tv/Some Show", "/data/tv/Other Show"],
        )
        .await
        .expect("refresh");
    }

    #[tokio::test]
    async fn refresh_surfaces_a_rejected_notification() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/Library/Media/Updated"))
            .respond_with(ResponseTemplate::new(401))
            .mount(&server)
            .await;

        let error = refresh_paths(
            &test_client(),
            "emby-main",
            &server.uri(),
            "api-key",
            &["/data/tv/Some Show"],
        )
        .await
        .expect_err("a rejected notification is not a success");
        assert!(error.to_string().contains("401"), "{error}");
    }

    async fn mount_public_info(server: &MockServer, server_id: &str) {
        Mock::given(method("GET"))
            .and(path("/System/Info/Public"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": server_id,
                "ServerName": "Test Emby",
                "Version": "4.9.5.0"
            })))
            .mount(server)
            .await;
    }

    #[test]
    fn configured_url_preserves_reverse_proxy_path() {
        let url = normalized_candidate(" https://media.example.test/reverse/emby/ ")
            .expect("valid Emby URL");
        assert_eq!(url.as_str(), "https://media.example.test/reverse/emby/");
        assert_eq!(
            endpoint(&url, "System/Info/Public")
                .expect("system info URL")
                .as_str(),
            "https://media.example.test/reverse/emby/System/Info/Public"
        );
    }

    #[test]
    fn configured_url_rejects_credentials_query_and_fragment() {
        for value in [
            "https://user:pass@media.example.test",
            "https://media.example.test?token=secret",
            "https://media.example.test/#fragment",
            "file:///tmp/emby",
            "media.example.test",
        ] {
            assert!(normalized_candidate(value).is_err(), "accepted {value}");
        }
    }

    #[test]
    fn authenticated_client_header_has_stable_device_identity() {
        let header = client_authorization("connection 1", Some("local-user"));
        assert!(header.contains("Emby UserId=\"local-user\""));
        assert!(header.contains("Client=\"Scryer\""));
        assert!(header.contains("DeviceId=\"scryer-connection 1\""));
        assert!(header.contains(&format!("Version=\"{SCRYER_VERSION}\"")));
        assert!(!header.contains("Token"));
    }

    #[tokio::test]
    async fn emby_api_root_falls_back_after_404_and_preserves_reverse_proxy_path() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/reverse/System/Info/Public"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/reverse/emby/System/Info/Public"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .expect(1)
            .mount(&server)
            .await;

        let identity = resolve_api_base(
            &test_client(),
            "connection-1",
            &format!("{}/reverse", server.uri()),
        )
        .await
        .expect("fallback API root");

        assert_eq!(
            identity.api_base_url,
            format!("{}/reverse/emby", server.uri())
        );
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_api_root_falls_back_after_non_emby_success_but_never_doubles_emby() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/System/Info/Public"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "product": "not Emby"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/emby/System/Info/Public"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .expect(1)
            .mount(&server)
            .await;

        let identity = resolve_api_base(&test_client(), "connection-1", &server.uri())
            .await
            .expect("fallback API root");
        assert_eq!(identity.api_base_url, format!("{}/emby", server.uri()));

        let error = resolve_api_base(
            &test_client(),
            "connection-1",
            &format!("{}/missing/emby", server.uri()),
        )
        .await
        .expect_err("an existing emby suffix must not be appended twice");
        assert_matches!(
            error,
            AppError::Validation(_) | AppError::ValidationRefused { .. }
        );
        assert!(
            server
                .received_requests()
                .await
                .expect("recorded requests")
                .iter()
                .all(|request| !request.url.path().contains("/emby/emby/"))
        );
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_api_root_does_not_fallback_or_follow_redirects_for_upstream_failures() {
        for status in [301, 401, 403, 500] {
            let server = MockServer::start().await;
            let response = if status == 301 {
                ResponseTemplate::new(status).insert_header("Location", "/emby/System/Info/Public")
            } else {
                ResponseTemplate::new(status)
            };
            Mock::given(method("GET"))
                .and(path("/System/Info/Public"))
                .respond_with(response)
                .expect(1)
                .mount(&server)
                .await;

            let error = resolve_api_base(&test_client(), "connection-1", &server.uri())
                .await
                .expect_err("upstream failure must be returned");
            assert_matches!(
                error,
                AppError::Repository(_) | AppError::RepositoryFailure { .. },
                "status {status}: {error}"
            );
            let requests = server.received_requests().await.expect("recorded requests");
            assert_eq!(requests.len(), 1, "status {status} triggered a fallback");
            assert_eq!(requests[0].url.path(), "/System/Info/Public");
            server.verify().await;
        }
    }

    #[test]
    fn avatar_proxy_url_does_not_contain_upstream_credentials() {
        let url =
            avatar_proxy_url("connection id", "user/id", Some("tag value")).expect("avatar URL");
        assert_eq!(
            url,
            "/api/media-server-avatars/connection+id/user%2Fid/tag+value"
        );
        assert!(!url.contains("api_key"));
        assert!(!url.contains("token"));
    }

    #[test]
    fn api_key_exchange_debug_redacts_every_secret() {
        let exchange = EmbyApiKeyExchange {
            api_key: "static-secret".into(),
            server_identity: EmbyServerIdentity {
                api_base_url: "https://emby.example.test".into(),
                server_id: "server-id".into(),
                server_name: "Emby".into(),
                version: "4.9.5.0".into(),
            },
            created_new_key: true,
            cleanup: Some(EmbyApiKeyExchangeCleanup::new(
                "https://emby.example.test".into(),
                "local-user-secret".into(),
                "session-secret".into(),
                Some("created-secret".into()),
            )),
        };
        let debug = format!("{exchange:?}");
        for secret in [
            "static-secret",
            "local-user-secret",
            "session-secret",
            "created-secret",
        ] {
            assert!(!debug.contains(secret));
        }
        assert!(debug.contains("[REDACTED]"));
    }

    #[tokio::test]
    async fn local_identity_uses_exact_auth_wire_and_logs_out() {
        let server = MockServer::start().await;
        mount_public_info(&server, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "User": {"Id": "user-1", "Name": "Alice", "Policy": {"IsDisabled": false}},
                "AccessToken": "temporary-token",
                "ServerId": "server-1"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "temporary-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Test Emby", "Version": "4.9.5.0"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Users/user-1"))
            .and(header("X-Emby-Token", "temporary-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "user-1", "Name": "Alice", "HasPassword": true,
                "Policy": {"IsDisabled": false}
            })))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .and(header("X-Emby-Token", "temporary-token"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let verified = verify_local_identity(
            &test_client(),
            "connection-1",
            &server.uri(),
            "server-1",
            "alice",
            "correct horse",
        )
        .await
        .expect("local identity");

        assert_eq!(verified.external_user_id, "user-1");
        assert_eq!(verified.remote_password_configured, Some(true));
        let requests = server.received_requests().await.expect("recorded requests");
        let authentication = requests
            .iter()
            .find(|request| request.url.path() == "/Users/AuthenticateByName")
            .expect("authentication request");
        assert_eq!(
            authentication
                .headers
                .get("X-Emby-Authorization")
                .expect("authorization header")
                .to_str()
                .expect("authorization header text"),
            client_authorization("connection-1", None)
        );
        assert_eq!(
            serde_json::from_slice::<serde_json::Value>(&authentication.body)
                .expect("authentication JSON"),
            serde_json::json!({"Username": "alice", "Pw": "correct horse"})
        );
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_local_auth_maps_credential_and_upstream_statuses() {
        for (status, unauthorized) in [(400, true), (401, true), (403, true), (429, false)] {
            let server = MockServer::start().await;
            Mock::given(method("POST"))
                .and(path("/Users/AuthenticateByName"))
                .respond_with(ResponseTemplate::new(status))
                .expect(1)
                .mount(&server)
                .await;
            let base = normalized_candidate(&server.uri()).expect("base URL");
            let result =
                authenticate_local(&test_client(), "connection-1", &base, "alice", "password")
                    .await;
            let error = match result {
                Ok(_) => panic!("authentication must fail"),
                Err(error) => error,
            };
            assert_eq!(
                matches!(
                    error,
                    AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
                ),
                unauthorized,
                "unexpected mapping for {status}: {error}"
            );
            server.verify().await;
        }
    }

    #[tokio::test]
    async fn emby_local_auth_rejects_disabled_and_admin_setup_rejects_non_admin() {
        for (disabled, administrator, expected_text) in
            [(true, true, "disabled"), (false, false, "administrator")]
        {
            let server = MockServer::start().await;
            mount_public_info(&server, "server-1").await;
            Mock::given(method("POST"))
                .and(path("/Users/AuthenticateByName"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "User": {
                        "Id": "admin-1", "Name": "Admin",
                        "Policy": {"IsDisabled": disabled, "IsAdministrator": administrator}
                    },
                    "AccessToken": "temporary-token", "ServerId": "server-1"
                })))
                .expect(1)
                .mount(&server)
                .await;
            if !disabled {
                Mock::given(method("POST"))
                    .and(path("/Sessions/Logout"))
                    .respond_with(ResponseTemplate::new(204))
                    .expect(1)
                    .mount(&server)
                    .await;
            }

            let error = exchange_local_admin_api_key(
                &test_client(),
                "connection-1",
                &server.uri(),
                "admin",
                "password",
            )
            .await
            .expect_err("invalid administrator must fail");
            assert!(error.to_string().contains(expected_text), "{error}");
            server.verify().await;
        }
    }

    #[tokio::test]
    async fn emby_local_identity_rejects_server_id_mismatch_and_always_logs_out() {
        let server = MockServer::start().await;
        mount_public_info(&server, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "User": {"Id": "user-1", "Name": "Alice"},
                "AccessToken": "temporary-token", "ServerId": "server-other"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .and(header("X-Emby-Token", "temporary-token"))
            .respond_with(ResponseTemplate::new(500))
            .expect(1)
            .mount(&server)
            .await;

        let error = verify_local_identity(
            &test_client(),
            "connection-1",
            &server.uri(),
            "server-1",
            "alice",
            "password",
        )
        .await
        .expect_err("server mismatch must fail");

        assert!(error.to_string().contains("identity"), "{error}");
        server.verify().await;
    }

    #[test]
    fn emby_passwordless_state_uses_both_compatibility_fields() {
        let make_user = |has_password, has_configured_password| UserDto {
            id: "user-1".into(),
            name: Some("Alice".into()),
            connect_user_name: None,
            primary_image_tag: None,
            policy: None,
            has_password,
            has_configured_password,
        };
        assert_eq!(
            verified_identity("connection-1", &make_user(Some(false), None))
                .remote_password_configured,
            Some(false)
        );
        assert_eq!(
            verified_identity("connection-1", &make_user(None, Some(false)))
                .remote_password_configured,
            Some(false)
        );
        assert_eq!(
            verified_identity("connection-1", &make_user(None, None)).remote_password_configured,
            None
        );
    }

    #[tokio::test]
    async fn emby_api_key_pages_accept_both_casings_and_reuse_newest_valid_scryer_key() {
        let server = MockServer::start().await;
        mount_public_info(&server, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "User": {"Id": "admin-1", "Name": "Admin", "Policy": {"IsAdministrator": true}},
                "AccessToken": "admin-token", "ServerId": "server-1"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .and(query_param("StartIndex", "0"))
            .and(query_param("Limit", "100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [
                    {"AppName": "sCrYeR", "AccessToken": "invalid-newest", "DateCreated": "2026-08-13T12:00:00Z"},
                    {"AppName": "unrelated", "AccessToken": "other", "DateCreated": "2026-08-12T12:00:00Z"}
                ],
                "TotalRecordCount": 3
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .and(query_param("StartIndex", "2"))
            .and(query_param("Limit", "100"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "items": [
                    {"appName": "Scryer", "accessToken": "valid-older", "dateCreated": "2026-08-11T12:00:00Z"}
                ],
                "totalRecordCount": 3
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "invalid-newest"))
            .respond_with(ResponseTemplate::new(401))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "valid-older"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Users/Query"))
            .and(header("X-Emby-Token", "valid-older"))
            .and(query_param("IsDisabled", "false"))
            .and(query_param("StartIndex", "0"))
            .and(query_param("Limit", "1"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [], "TotalRecordCount": 0
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let mut exchange = exchange_local_admin_api_key(
            &test_client(),
            "connection-1",
            &server.uri(),
            "admin",
            "password",
        )
        .await
        .expect("reused API key");
        assert_eq!(exchange.api_key, "valid-older");
        assert!(!exchange.created_new_key);
        finish_api_key_exchange(
            &test_client(),
            "connection-1",
            exchange.cleanup.take().expect("cleanup"),
            false,
        )
        .await;
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_created_key_is_relisted_verified_and_percent_encoded_when_compensated() {
        let server = MockServer::start().await;
        mount_public_info(&server, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "User": {"Id": "admin-1", "Name": "Admin", "Policy": {"IsAdministrator": true}},
                "AccessToken": "admin-token", "ServerId": "server-1"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .mount(&server)
            .await;
        let list_calls = Arc::new(AtomicUsize::new(0));
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .and(query_param("StartIndex", "0"))
            .respond_with({
                let list_calls = Arc::clone(&list_calls);
                move |_: &wiremock::Request| {
                    if list_calls.fetch_add(1, Ordering::SeqCst) == 0 {
                        ResponseTemplate::new(200).set_body_json(serde_json::json!({
                            "Items": [], "TotalRecordCount": 0
                        }))
                    } else {
                        ResponseTemplate::new(200).set_body_json(serde_json::json!({
                            "Items": [{
                                "AppName": "Scryer", "AccessToken": "created/key ?#",
                                "DateCreated": "2026-08-13T12:00:00Z"
                            }],
                            "TotalRecordCount": 1
                        }))
                    }
                }
            })
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Auth/Keys"))
            .and(query_param("App", "Scryer"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "created/key ?#"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Users/Query"))
            .and(header("X-Emby-Token", "created/key ?#"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [], "TotalRecordCount": 0
            })))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path("/Auth/Keys/created%2Fkey%20%3F%23"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let mut exchange = exchange_local_admin_api_key(
            &test_client(),
            "connection-1",
            &server.uri(),
            "admin",
            "password",
        )
        .await
        .expect("created API key");
        assert!(exchange.created_new_key);
        assert_eq!(exchange.api_key, "created/key ?#");
        finish_api_key_exchange(
            &test_client(),
            "connection-1",
            exchange.cleanup.take().expect("cleanup"),
            true,
        )
        .await;
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_api_key_list_truncates_oversized_page_at_record_cap() {
        let server = MockServer::start().await;
        let items = (0..=RECORD_LIMIT)
            .map(|index| serde_json::json!({"AccessToken": format!("key-{index}")}))
            .collect::<Vec<_>>();
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .and(query_param("StartIndex", "0"))
            .and(query_param("Limit", "100"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": items,
                "TotalRecordCount": RECORD_LIMIT + PAGE_LIMIT
            })))
            .expect(1)
            .mount(&server)
            .await;

        let keys = list_keys(
            &test_client(),
            "connection-1",
            &normalized_candidate(&server.uri()).expect("base URL"),
            "admin-1",
            "admin-token",
        )
        .await
        .expect("capped key list");

        assert_eq!(keys.len(), RECORD_LIMIT);
        assert_eq!(keys[0].access_token.as_deref(), Some("key-0"));
        assert_eq!(
            keys[RECORD_LIMIT - 1].access_token.as_deref(),
            Some("key-9999")
        );
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_api_key_create_without_discoverable_key_is_protocol_failure_and_logs_out() {
        let server = MockServer::start().await;
        mount_public_info(&server, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/Users/AuthenticateByName"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "User": {"Id": "admin-1", "Name": "Admin", "Policy": {"IsAdministrator": true}},
                "AccessToken": "admin-token", "ServerId": "server-1"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "admin-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Auth/Keys"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [], "TotalRecordCount": 0
            })))
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Auth/Keys"))
            .and(query_param("App", "Scryer"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .respond_with(ResponseTemplate::new(204))
            .expect(1)
            .mount(&server)
            .await;

        let error = exchange_local_admin_api_key(
            &test_client(),
            "connection-1",
            &server.uri(),
            "admin",
            "password",
        )
        .await
        .expect_err("missing created key must fail");
        assert!(error.to_string().contains("did not expose"), "{error}");
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_connect_primary_auth_shape_uses_exact_form_wire() {
        let connect = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/user/authenticate"))
            .and(header("Accept", "application/json"))
            .and(header("X-Application", format!("Scryer/{SCRYER_VERSION}")))
            .and(header(
                "Content-Type",
                "application/x-www-form-urlencoded; charset=UTF-8",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "AccessToken": "connect-token", "User": {"Id": "connect-user", "Name": "Alice"}
            })))
            .expect(1)
            .mount(&connect)
            .await;

        let session = authenticate_connect(
            &test_client(),
            &normalized_candidate(&connect.uri()).expect("Connect base"),
            "alice+tag@example.test",
            "spaces & symbols=work",
        )
        .await
        .expect("Connect authentication");

        assert_eq!(session.user_id, "connect-user");
        let requests = connect
            .received_requests()
            .await
            .expect("recorded requests");
        assert_eq!(
            std::str::from_utf8(&requests[0].body).expect("form body"),
            "nameOrEmail=alice%2Btag%40example.test&rawpw=spaces+%26+symbols%3Dwork"
        );
        connect.verify().await;
    }

    #[tokio::test]
    async fn connect_discovery_probes_all_addresses_concurrently() {
        let connect = MockServer::start().await;
        // Both servers hold their answers until all four probes (local and
        // remote for each) are in flight, so sequential probing never finishes.
        let all_probes = Arc::new(tokio::sync::Barrier::new(4));
        let first = spawn_gated_public_info_server("server-a", all_probes.clone()).await;
        let second = spawn_gated_public_info_server("server-b", all_probes).await;
        Mock::given(method("POST"))
            .and(path("/user/authenticate"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "ConnectAccessToken": "connect-token",
                "ConnectUserId": "connect-user"
            })))
            .mount(&connect)
            .await;
        Mock::given(method("GET"))
            .and(path("/servers"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"SystemId": "server-a", "AccessKey": "key-a", "Name": "Alpha", "LocalAddress": first, "Url": first},
                {"SystemId": "server-b", "AccessKey": "key-b", "Name": "Beta", "LocalAddress": second, "Url": second}
            ])))
            .mount(&connect)
            .await;

        let servers = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            discover_connect_servers_until(
                &test_client(),
                &normalized_candidate(&connect.uri()).expect("Connect base"),
                "alice",
                "password",
                std::future::pending(),
                || {},
            ),
        )
        .await
        .expect("all four probes should be in flight at once")
        .expect("discovery should succeed");

        assert_eq!(servers.len(), 2);
        assert!(servers.iter().all(|server| {
            server.local_status == EmbyConnectAddressStatus::Reachable
                && server.remote_status == EmbyConnectAddressStatus::Reachable
        }));
    }

    #[tokio::test]
    async fn connect_discovery_preserves_completed_probes_at_deadline() {
        let connect = MockServer::start().await;
        let fast = MockServer::start().await;
        mount_public_info(&fast, "server-fast").await;
        // The barrier's second party never arrives, so the slow server never
        // answers and its probe is still in flight when the deadline fires.
        let slow =
            spawn_gated_public_info_server("server-slow", Arc::new(tokio::sync::Barrier::new(2)))
                .await;
        Mock::given(method("POST"))
            .and(path("/user/authenticate"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "ConnectAccessToken": "connect-token",
                "ConnectUserId": "connect-user"
            })))
            .mount(&connect)
            .await;
        Mock::given(method("GET"))
            .and(path("/servers"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"SystemId": "server-fast", "AccessKey": "key-fast", "Name": "Fast", "LocalAddress": fast.uri()},
                {"SystemId": "server-slow", "AccessKey": "key-slow", "Name": "Slow", "LocalAddress": slow}
            ])))
            .mount(&connect)
            .await;

        // Fire the deadline once every probe but the slow local one has
        // landed: the fast local probe and both missing remote addresses.
        let (recorded_tx, mut recorded_rx) = tokio::sync::watch::channel(0_usize);
        let deadline = async move {
            recorded_rx
                .wait_for(|recorded| *recorded >= 3)
                .await
                .expect("discovery keeps the probe counter alive");
        };
        let servers = tokio::time::timeout(
            std::time::Duration::from_secs(30),
            discover_connect_servers_until(
                &test_client(),
                &normalized_candidate(&connect.uri()).expect("Connect base"),
                "alice",
                "password",
                deadline,
                move || recorded_tx.send_modify(|recorded| *recorded += 1),
            ),
        )
        .await
        .expect("discovery should stop at the deadline")
        .expect("probe deadline should return partial discovery results");

        assert_eq!(servers.len(), 2);
        let fast = servers
            .iter()
            .find(|server| server.server_id == "server-fast")
            .expect("fast server");
        let slow = servers
            .iter()
            .find(|server| server.server_id == "server-slow")
            .expect("slow server");
        assert_eq!(fast.local_status, EmbyConnectAddressStatus::Reachable);
        assert_eq!(slow.local_status, EmbyConnectAddressStatus::Unreachable);
        assert!(slow.local_api_base_url.is_none());
    }

    #[tokio::test]
    async fn connect_discovery_reports_authentication_and_server_list_timeouts() {
        for delay_authentication in [true, false] {
            let connect = MockServer::start().await;
            let auth = ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "ConnectAccessToken": "connect-token",
                "ConnectUserId": "connect-user"
            }));
            Mock::given(method("POST"))
                .and(path("/user/authenticate"))
                .respond_with(if delay_authentication {
                    auth.set_delay(std::time::Duration::from_millis(200))
                } else {
                    auth
                })
                .mount(&connect)
                .await;
            Mock::given(method("GET"))
                .and(path("/servers"))
                .respond_with(
                    ResponseTemplate::new(200)
                        .set_delay(if delay_authentication {
                            std::time::Duration::ZERO
                        } else {
                            std::time::Duration::from_millis(200)
                        })
                        .set_body_json(serde_json::json!([])),
                )
                .mount(&connect)
                .await;

            let error = discover_connect_servers_with_timeout(
                &test_client(),
                &normalized_candidate(&connect.uri()).expect("Connect base"),
                "alice",
                "password",
                std::time::Duration::from_millis(25),
            )
            .await
            .expect_err("discovery phase should time out");
            assert!(error.to_string().contains("discovery timed out"), "{error}");
        }
    }

    #[tokio::test]
    async fn emby_connect_empty_404_is_invalid_credentials() {
        let connect = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/user/authenticate"))
            .respond_with(ResponseTemplate::new(404))
            .expect(1)
            .mount(&connect)
            .await;

        let result = authenticate_connect(
            &test_client(),
            &normalized_candidate(&connect.uri()).expect("Connect base"),
            "alice",
            "wrong",
        )
        .await;
        let error = match result {
            Ok(_) => panic!("empty 404 must be invalid credentials"),
            Err(error) => error,
        };
        assert_matches!(
            error,
            AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
        );
        connect.verify().await;
    }

    #[tokio::test]
    async fn emby_connect_uses_stored_then_fresh_local_candidate_and_rejects_stored_id_mismatch() {
        let connect = MockServer::start().await;
        let stored = MockServer::start().await;
        let local = MockServer::start().await;
        mount_public_info(&stored, "wrong-server").await;
        mount_public_info(&local, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/user/authenticate"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "AccessToken": "connect-token", "User": {"Id": "connect-user"}
            })))
            .mount(&connect)
            .await;
        Mock::given(method("GET"))
            .and(path("/servers"))
            .respond_with(
                ResponseTemplate::new(200).set_body_json(serde_json::json!([{
                    "SystemId": "server-1", "AccessKey": "server-access-key", "Name": "Emby",
                    "LocalAddress": local.uri()
                }])),
            )
            .mount(&connect)
            .await;
        Mock::given(method("GET"))
            .and(path("/Connect/Exchange"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "LocalUserId": "local-user", "AccessToken": "local-token"
            })))
            .expect(1)
            .mount(&local)
            .await;
        Mock::given(method("GET"))
            .and(path("/Users/local-user"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "local-user", "Name": "Alice", "Policy": {"IsDisabled": false}
            })))
            .mount(&local)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "local-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Emby", "Version": "4.9.5.0"
            })))
            .mount(&local)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&local)
            .await;

        let verification = verify_connect_identity(
            &test_client(),
            &normalized_candidate(&connect.uri()).expect("Connect base"),
            "connection-1",
            &stored.uri(),
            "server-1",
            "alice",
            "password",
        )
        .await
        .expect("fresh local candidate");

        assert_eq!(
            verification.resolved_api_base_url,
            local.uri().trim_end_matches('/')
        );
        assert_eq!(
            stored
                .received_requests()
                .await
                .expect("stored requests")
                .len(),
            1,
            "stored candidate must be tried first"
        );
        let local_requests = local.received_requests().await.expect("local requests");
        let exchange_request = local_requests
            .iter()
            .find(|request| request.url.path() == "/Connect/Exchange")
            .expect("Connect exchange request");
        let query = exchange_request
            .url
            .query_pairs()
            .collect::<HashMap<_, _>>();
        assert_eq!(
            query.get("format").map(|value| value.as_ref()),
            Some("json")
        );
        assert_eq!(
            query.get("ConnectUserId").map(|value| value.as_ref()),
            Some("connect-user")
        );
        assert_eq!(
            exchange_request
                .headers
                .get("X-Emby-Token")
                .expect("server access key header")
                .to_str()
                .expect("header text"),
            "server-access-key"
        );
        assert_eq!(
            exchange_request
                .headers
                .get("X-Emby-Authorization")
                .expect("client authorization")
                .to_str()
                .expect("header text"),
            client_authorization("connection-1", None)
        );
        stored.verify().await;
        local.verify().await;
    }

    #[tokio::test]
    async fn emby_connect_exchange_rejects_disabled_user_and_server_id_mismatch() {
        for (disabled, system_id, expected_text) in [
            (true, "server-1", "verification"),
            (false, "server-other", "identity"),
        ] {
            let emby = MockServer::start().await;
            Mock::given(method("GET"))
                .and(path("/Connect/Exchange"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "LocalUserId": "local-user", "AccessToken": "local-token"
                })))
                .mount(&emby)
                .await;
            Mock::given(method("GET"))
                .and(path("/Users/local-user"))
                .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "Id": "local-user", "Name": "Alice", "Policy": {"IsDisabled": disabled}
                })))
                .mount(&emby)
                .await;
            if !disabled {
                Mock::given(method("GET"))
                    .and(path("/System/Info"))
                    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                        "Id": system_id, "ServerName": "Emby", "Version": "4.9.5.0"
                    })))
                    .mount(&emby)
                    .await;
            }
            let base = normalized_candidate(&emby.uri()).expect("Emby base");
            let result = exchange_connect_session(
                &test_client(),
                "connection-1",
                &base,
                "connect-user",
                "server-access-key",
            )
            .await;
            let error = match result {
                Ok(auth) => require_server_id(
                    &EmbyServerIdentity {
                        api_base_url: emby.uri(),
                        server_id: "server-1".into(),
                        server_name: "Emby".into(),
                        version: "4.9.5.0".into(),
                    },
                    auth.server_id.as_deref(),
                )
                .expect_err("server mismatch must fail"),
                Err(error) => error,
            };
            assert!(error.to_string().contains(expected_text), "{error}");
        }
    }

    #[tokio::test]
    async fn emby_connect_admin_setup_rejects_non_admin_local_user() {
        let base = normalized_candidate("https://emby.example.test").expect("base URL");
        let auth = AuthResponse {
            user: UserDto {
                id: "user-1".into(),
                name: Some("Alice".into()),
                connect_user_name: None,
                primary_image_tag: None,
                policy: Some(UserPolicy {
                    is_administrator: false,
                    is_disabled: false,
                }),
                has_password: Some(true),
                has_configured_password: None,
            },
            access_token: Some("temporary-token".into()),
            server_id: Some("server-1".into()),
        };
        let error = exchange_admin_session(&test_client(), "connection-1", &base, &auth)
            .await
            .expect_err("non-admin Connect user must fail setup");
        assert!(error.to_string().contains("administrator"), "{error}");
    }

    #[tokio::test]
    async fn connect_compat_shape_deduplicates_servers_and_uses_matching_candidate() {
        let connect = MockServer::start().await;
        let emby = MockServer::start().await;
        mount_public_info(&emby, "server-1").await;
        Mock::given(method("POST"))
            .and(path("/user/authenticate"))
            .and(header("X-Application", format!("Scryer/{SCRYER_VERSION}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "ConnectAccessToken": "connect-token",
                "ConnectUserId": "connect-user"
            })))
            .mount(&connect)
            .await;
        Mock::given(method("GET"))
            .and(path("/servers"))
            .and(query_param("userId", "connect-user"))
            .and(header("X-Connect-UserToken", "connect-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!([
                {"SystemId": "server-1", "AccessKey": "access-key", "Name": "Emby", "LocalAddress": emby.uri(), "UserType": "LinkedUser"},
                {"SystemId": "server-1", "AccessKey": "other-key", "Name": "Duplicate", "Url": "https://unused.invalid", "UserType": "Guest"}
            ])))
            .mount(&connect)
            .await;
        Mock::given(method("GET"))
            .and(path("/Connect/Exchange"))
            .and(query_param("ConnectUserId", "connect-user"))
            .and(header("X-Emby-Token", "access-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "LocalUserId": "local-user", "AccessToken": "local-token"
            })))
            .expect(1)
            .mount(&emby)
            .await;
        Mock::given(method("GET"))
            .and(path("/Users/local-user"))
            .and(header("X-Emby-Token", "local-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "local-user", "Name": "Alice", "Policy": {"IsDisabled": false}
            })))
            .mount(&emby)
            .await;
        Mock::given(method("GET"))
            .and(path("/System/Info"))
            .and(header("X-Emby-Token", "local-token"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Id": "server-1", "ServerName": "Test Emby", "Version": "4.9.5.0"
            })))
            .mount(&emby)
            .await;
        Mock::given(method("POST"))
            .and(path("/Sessions/Logout"))
            .respond_with(ResponseTemplate::new(204))
            .mount(&emby)
            .await;

        let verification = verify_connect_identity(
            &test_client(),
            &normalized_candidate(&connect.uri()).expect("Connect base"),
            "connection-1",
            "http://127.0.0.1:1",
            "server-1",
            "alice@example.test",
            "password",
        )
        .await
        .expect("Connect identity");

        assert_eq!(verification.identity.external_user_id, "local-user");
        assert_eq!(
            verification.resolved_api_base_url,
            emby.uri().trim_end_matches('/')
        );
        emby.verify().await;
    }

    #[tokio::test]
    async fn emby_users_paginate_include_hidden_exclude_disabled_and_filter_all_local_fields() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users/Query"))
            .and(query_param("IsDisabled", "false"))
            .and(query_param("StartIndex", "0"))
            .and(query_param("Limit", "100"))
            .and(query_param("SortOrder", "Ascending"))
            .and(header("X-Emby-Token", "static-key"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [
                    {"Id": "hidden-id", "Name": "Hidden User", "ConnectUserName": "connect-alias", "PrimaryImageTag": "image-tag", "Policy": {"IsHidden": true, "IsDisabled": false}},
                    {"Id": "disabled-id", "Name": "Disabled", "ConnectUserName": "connect-alias", "Policy": {"IsDisabled": true}}
                ],
                "TotalRecordCount": 3
            })))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/Users/Query"))
            .and(query_param("StartIndex", "2"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [{"Id": "other-id", "Name": "Other", "Policy": {"IsDisabled": false}}],
                "TotalRecordCount": 3
            })))
            .expect(1)
            .mount(&server)
            .await;

        let users = list_users(
            &test_client(),
            "connection id",
            &server.uri(),
            "static-key",
            Some("CONNECT-ALIAS"),
        )
        .await
        .expect("user list");

        assert_eq!(users.len(), 1);
        assert_eq!(users[0].id, "hidden-id");
        assert_eq!(users[0].username, "Hidden User");
        assert_eq!(
            users[0].avatar_url.as_deref(),
            Some("/api/media-server-avatars/connection+id/hidden-id/image-tag")
        );
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_users_reject_repeated_pages_and_stop_at_record_cap() {
        let repeated = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users/Query"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "Items": [{"Id": "same-user", "Name": "Same"}], "TotalRecordCount": 3
            })))
            .expect(2)
            .mount(&repeated)
            .await;
        let error = list_users(
            &test_client(),
            "connection-1",
            &repeated.uri(),
            "static-key",
            None,
        )
        .await
        .expect_err("repeated page must fail");
        assert!(error.to_string().contains("repeated"), "{error}");
        repeated.verify().await;

        let capped = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users/Query"))
            .respond_with(|request: &wiremock::Request| {
                let start = request
                    .url
                    .query_pairs()
                    .find_map(|(name, value)| (name == "StartIndex").then(|| value.into_owned()))
                    .expect("StartIndex")
                    .parse::<usize>()
                    .expect("numeric StartIndex");
                let page_size = if start == 0 { RECORD_LIMIT - 1 } else { 5 };
                let items = (start..start + page_size)
                    .map(|index| serde_json::json!({"Id": format!("user-{index}"), "Name": format!("User {index}")}))
                    .collect::<Vec<_>>();
                ResponseTemplate::new(200).set_body_json(serde_json::json!({
                    "Items": items, "TotalRecordCount": RECORD_LIMIT + PAGE_LIMIT
                }))
            })
            .expect(2)
            .mount(&capped)
            .await;
        let users = list_users(
            &test_client(),
            "connection-1",
            &capped.uri(),
            "static-key",
            None,
        )
        .await
        .expect("capped users");
        assert_eq!(users.len(), RECORD_LIMIT);
        assert!(users.iter().any(|user| user.id == "user-9999"));
        assert!(users.iter().all(|user| user.id != "user-10000"));
        capped.verify().await;
    }

    #[tokio::test]
    async fn emby_avatar_uses_static_key_safe_query_and_forwards_cache_metadata() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users/user%2Fid/Images/Primary"))
            .and(query_param("Tag", "tag value"))
            .and(query_param("MaxWidth", "256"))
            .and(query_param("MaxHeight", "256"))
            .and(query_param("Quality", "90"))
            .and(header("X-Emby-Token", "static-key"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Content-Type", "image/png")
                    .insert_header("ETag", "\"etag-value\"")
                    .insert_header("Last-Modified", "Wed, 13 Aug 2026 12:00:00 GMT")
                    .set_body_bytes(vec![1, 2, 3]),
            )
            .expect(1)
            .mount(&server)
            .await;

        let avatar = fetch_avatar(
            &test_client(),
            &server.uri(),
            "static-key",
            "user/id",
            "tag value",
        )
        .await
        .expect("avatar request")
        .expect("avatar");

        assert_eq!(avatar.content_type, "image/png");
        assert_eq!(avatar.bytes, vec![1, 2, 3]);
        assert_eq!(avatar.etag.as_deref(), Some("\"etag-value\""));
        assert_eq!(
            avatar.last_modified.as_deref(),
            Some("Wed, 13 Aug 2026 12:00:00 GMT")
        );
        let request = &server.received_requests().await.expect("requests")[0];
        assert!(!request.url.as_str().contains("static-key"));
        server.verify().await;
    }

    #[tokio::test]
    async fn emby_avatar_maps_missing_statuses_and_rejects_non_image_content() {
        for status in [401, 403, 404] {
            let server = MockServer::start().await;
            Mock::given(method("GET"))
                .respond_with(ResponseTemplate::new(status))
                .mount(&server)
                .await;
            assert!(
                fetch_avatar(&test_client(), &server.uri(), "static-key", "user", "tag")
                    .await
                    .expect("missing avatar response")
                    .is_none(),
                "status {status}"
            );
        }
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Content-Type", "text/plain")
                    .set_body_string("not an image"),
            )
            .mount(&server)
            .await;
        let error = fetch_avatar(&test_client(), &server.uri(), "static-key", "user", "tag")
            .await
            .expect_err("non-image avatar must fail");
        assert!(error.to_string().contains("not an image"), "{error}");
    }

    #[test]
    fn emby_avatar_accepts_only_picture_types() {
        for (header, expected) in [
            ("image/png", Some("image/png")),
            ("IMAGE/PNG", Some("image/png")),
            (" Image/Jpeg ; charset=binary", Some("image/jpeg")),
            ("image/jpg", Some("image/jpeg")),
            ("image/webp", Some("image/webp")),
            ("image/gif;q=1", Some("image/gif")),
            ("image/svg+xml", None),
            ("Image/SVG+XML; charset=utf-8", None),
            ("image/", None),
            ("image/pngx", None),
            ("text/html; image/png", None),
            ("", None),
        ] {
            assert_eq!(
                AvatarImageType::parse(header).map(AvatarImageType::as_str),
                expected,
                "{header:?}"
            );
        }
    }

    #[tokio::test]
    async fn emby_avatar_refuses_svg_content() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Content-Type", "image/svg+xml")
                    .set_body_string("<svg xmlns=\"http://www.w3.org/2000/svg\"/>"),
            )
            .mount(&server)
            .await;
        fetch_avatar(&test_client(), &server.uri(), "static-key", "user", "tag")
            .await
            .expect_err("an SVG avatar is refused");
    }

    #[tokio::test]
    async fn avatar_rejects_oversized_content_length_without_buffering_body() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/Users/user/Images/Primary"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("Content-Type", "image/png")
                    .set_body_bytes(vec![0; AVATAR_LIMIT + 1]),
            )
            .mount(&server)
            .await;

        let error = fetch_avatar(&test_client(), &server.uri(), "api-key", "user", "tag")
            .await
            .expect_err("oversized avatar must fail");

        assert!(error.to_string().contains("too large"));
    }
}
