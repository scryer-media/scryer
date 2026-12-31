//! Making and ending a link: whether a Weaver supports one, the trip through
//! the browser that makes it, and removing it.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Utc};
use scryer_domain::{AppPermission, ConfigurationChangeAction, DownloadClientConfig, User};
use scryer_media_auth::client::{self, ClientConfig};
use scryer_media_auth::linking::{self, RegistrationRequest, ServerMetadata};
use scryer_media_auth::{Error as OAuthError, HttpTransport, OsRandom, Secret};
use url::Url;

use super::tokens::revoke_link;
use super::{
    WEAVER_CLIENT_TYPE, WeaverLink, WeaverLinkReason, WeaverLinkScope, WeaverLinkState,
    WeaverLinkToken, weaver_issuer, weaver_link_transport,
};
use crate::identity::oidc::random_token;
use crate::{AppError, AppResult, AppUseCase};

/// Where Weaver sends the browser back to, after the base path.
pub const LINK_CALLBACK_PATH: &str = "/auth/weaver/callback";
/// The cookie that ties a started connection to the browser that started it.
pub const LINK_COOKIE: &str = "scryer_weaver_link";
/// How long that cookie lives, matching how long a connection may wait.
pub const LINK_COOKIE_MAX_AGE_SECS: u64 = crate::identity::oidc::FLOW_TTL_SECS as u64;
/// The page the callback returns to.
const DOWNLOAD_CLIENTS_PATH: &str = "/integrations/download-clients";
/// The name Weaver shows the person who approves the link.
const CLIENT_NAME: &str = "Scryer";
/// How long Weaver has for each answer.
const EXCHANGE_TIMEOUT: Duration = Duration::from_secs(10);
/// How long Weaver has for each answer when a link is given up, which does
/// not depend on it.
const REVOKE_TIMEOUT: Duration = Duration::from_secs(5);

/// Whether a Weaver can be linked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaverLinkAvailability {
    Available,
    /// This Weaver offers no linking; only an API key works.
    NotAvailable,
    /// Weaver did not answer, so whether it offers linking is unknown.
    Unreachable,
}

/// A download client's link as its settings show it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaverLinkView {
    pub scope: WeaverLinkScope,
    pub linked_at: DateTime<Utc>,
    /// Why the link cannot be used as it is.
    pub problem: Option<WeaverLinkReason>,
}

/// A started connection: where to send the browser, and the value its
/// [`LINK_COOKIE`] must hold until the callback.
#[derive(Debug)]
pub struct WeaverLinkStart {
    pub authorization_url: String,
    pub browser_binding: String,
    /// Whether the callback is reached over https, and so may the cookie be.
    pub secure: bool,
}

/// How a connection ended, for the browser that brought Weaver's answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeaverLinkCallbackOutcome {
    /// `None` when the connection is not known.
    pub download_client_id: Option<String>,
    pub result: Result<(), WeaverLinkReason>,
}

impl WeaverLinkCallbackOutcome {
    pub fn path(&self) -> &'static str {
        DOWNLOAD_CLIENTS_PATH
    }

    pub fn query(&self) -> Vec<(&'static str, String)> {
        let mut query = vec![match self.result {
            Ok(()) => ("weaver_link", "connected".to_string()),
            Err(reason) => ("weaver_link_error", reason.code().to_string()),
        }];
        if let Some(id) = &self.download_client_id {
            query.push(("weaver_link_client", id.clone()));
        }
        query
    }
}

/// A connection waiting for Weaver's answer.
pub(crate) struct PendingWeaverLink {
    pub user_id: String,
    pub download_client_id: String,
    pub created_at: i64,
    state: Secret,
    code_verifier: Secret,
    browser_binding: Secret,
    issuer: String,
    server: ServerMetadata,
    client: ClientConfig,
}

fn log_failure(download_client_id: &str, error: &OAuthError) {
    tracing::warn!(
        download_client_id,
        reason = error.reason().code(),
        "an exchange with Weaver's authorization server failed"
    );
}

fn client_issuer(config: &DownloadClientConfig) -> Result<String, WeaverLinkReason> {
    crate::resolve_download_client_base_url_from_config_json(&config.config_json)
        .as_deref()
        .and_then(weaver_issuer)
        .ok_or(WeaverLinkReason::ClientAddressInvalid)
}

/// Moves Weaver's authorization address to where the browser reaches Weaver:
/// scheme, host, port and base path change, the rest stays.
fn at_browser_address(
    authorization: &Url,
    issuer: &str,
    browser_address: &str,
) -> Result<Url, WeaverLinkReason> {
    let browser = weaver_issuer(browser_address).ok_or(WeaverLinkReason::BrowserAddressInvalid)?;
    let base_path = Url::parse(issuer)
        .map_err(|_| WeaverLinkReason::ClientAddressInvalid)?
        .path()
        .trim_end_matches('/')
        .to_string();
    let path = authorization.path();
    let path = path.strip_prefix(&base_path).unwrap_or(path);
    let mut url = Url::parse(&format!("{browser}{path}"))
        .map_err(|_| WeaverLinkReason::BrowserAddressInvalid)?;
    url.set_query(authorization.query());
    Ok(url)
}

impl AppUseCase {
    /// The links every part of this process shares.
    pub fn weaver_links(&self) -> &super::WeaverLinks {
        &self.services.integrations.weaver_links
    }

    async fn weaver_client_config(
        &self,
        download_client_id: &str,
    ) -> AppResult<DownloadClientConfig> {
        let config = self
            .services
            .integrations
            .download_client_configs
            .get_by_id(download_client_id)
            .await?
            .ok_or_else(|| {
                AppError::not_found_reason(
                    crate::IntegrationReason::DownloadClientConfigNotFound,
                    format!("download client config '{download_client_id}' not found"),
                )
            })?;
        if config.client_type != WEAVER_CLIENT_TYPE {
            return Err(WeaverLinkReason::ClientNotWeaver.refused());
        }
        Ok(config)
    }

    async fn weaver_transport(
        &self,
        config: &DownloadClientConfig,
        timeout: Duration,
    ) -> AppResult<Arc<dyn HttpTransport>> {
        let proxy = self.proxy_config_for_download_client(config).await?;
        weaver_link_transport(proxy.as_ref(), timeout)
    }

    /// The download client's link, `None` when it has none.
    pub async fn weaver_link(
        &self,
        actor: &User,
        download_client_id: &str,
    ) -> AppResult<Option<WeaverLinkView>> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let config = self.weaver_client_config(download_client_id).await?;
        self.weaver_link_of(&config).await
    }

    /// [`Self::weaver_link`] for callers that hold the configuration and no
    /// actor.
    pub(crate) async fn weaver_link_of(
        &self,
        config: &DownloadClientConfig,
    ) -> AppResult<Option<WeaverLinkView>> {
        if config.client_type != WEAVER_CLIENT_TYPE {
            return Ok(None);
        }
        let Some(link) = self.weaver_links().current(&config.id).await? else {
            return Ok(None);
        };
        let problem = match link.state {
            WeaverLinkState::Broken(cause) => Some(cause.into()),
            WeaverLinkState::Linked => (client_issuer(config).as_ref() != Ok(&link.issuer))
                .then_some(WeaverLinkReason::AddressChanged),
        };
        Ok(Some(WeaverLinkView {
            scope: link.scope,
            linked_at: link.linked_at,
            problem,
        }))
    }

    /// Asks the download client's Weaver whether it can be linked. Its
    /// metadata document is the answer; nothing is remembered.
    pub async fn weaver_link_availability(
        &self,
        actor: &User,
        download_client_id: &str,
    ) -> AppResult<WeaverLinkAvailability> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let config = self.weaver_client_config(download_client_id).await?;
        let issuer = client_issuer(&config).map_err(WeaverLinkReason::refused)?;
        let http = self.weaver_transport(&config, EXCHANGE_TIMEOUT).await?;
        match linking::fetch_server_metadata(http.as_ref(), &issuer).await {
            Ok(server) if server.registration_endpoint.is_some() => {
                Ok(WeaverLinkAvailability::Available)
            }
            Ok(_) => Ok(WeaverLinkAvailability::NotAvailable),
            Err(error) => match WeaverLinkReason::from_metadata(&error) {
                WeaverLinkReason::Unreachable => Ok(WeaverLinkAvailability::Unreachable),
                WeaverLinkReason::NotAvailable => Ok(WeaverLinkAvailability::NotAvailable),
                reason => {
                    log_failure(&config.id, &error);
                    Err(reason.refused())
                }
            },
        }
    }

    /// Registers Scryer at the download client's Weaver and starts a
    /// connection. `public_origin` is Scryer's public scheme, host and port,
    /// given only when the browser asked from there: the cookie set with this
    /// answer must reach the callback.
    pub async fn start_weaver_link(
        &self,
        actor: &User,
        download_client_id: &str,
        public_origin: Option<&str>,
    ) -> AppResult<WeaverLinkStart> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let config = self.weaver_client_config(download_client_id).await?;
        let public_origin =
            public_origin.ok_or_else(|| WeaverLinkReason::PublicAddressRequired.refused())?;
        let issuer = client_issuer(&config).map_err(WeaverLinkReason::refused)?;
        let browser_address = crate::download_client_browser_url(&config.config_json);
        if browser_address
            .as_deref()
            .is_some_and(|address| weaver_issuer(address).is_none())
        {
            return Err(WeaverLinkReason::BrowserAddressInvalid.refused());
        }
        let redirect_uri = format!(
            "{}{}{LINK_CALLBACK_PATH}",
            public_origin.trim_end_matches('/'),
            self.public_url_runtime()
                .addressing()
                .base_path
                .trim_end_matches('/'),
        );
        let http = self.weaver_transport(&config, EXCHANGE_TIMEOUT).await?;

        let server = linking::fetch_server_metadata(http.as_ref(), &issuer)
            .await
            .map_err(|error| {
                log_failure(&config.id, &error);
                WeaverLinkReason::from_metadata(&error).refused()
            })?;
        let refused = |error: OAuthError| {
            log_failure(&config.id, &error);
            WeaverLinkReason::from_oauth(&error).refused()
        };
        let registered = linking::register_client(
            http.as_ref(),
            &server,
            &RegistrationRequest {
                client_name: CLIENT_NAME,
                redirect_uris: &[&redirect_uri],
                client_uri: None,
                software_id: None,
            },
        )
        .await
        .map_err(refused)?;
        let client = ClientConfig::public(&registered.client_id, &redirect_uri).map_err(refused)?;
        let start = client::authorization_url(
            &server.authorization_server(),
            &client,
            &[WeaverLinkScope::REQUIRED.as_str().to_string()],
            &[],
            &OsRandom,
        )
        .map_err(refused)?;
        let authorization_url = match browser_address.as_deref() {
            Some(address) => at_browser_address(&start.url, &issuer, address)
                .map_err(WeaverLinkReason::refused)?,
            None => start.url,
        };

        let browser_binding = random_token()?;
        let secure = client.redirect_uri().scheme() == "https";
        let now = self.weaver_links().now().timestamp();
        self.runtime
            .security
            .oidc
            .keep_weaver_link(
                start.state.expose().to_string(),
                PendingWeaverLink {
                    user_id: actor.id.clone(),
                    download_client_id: config.id,
                    created_at: now,
                    state: start.state,
                    code_verifier: start.code_verifier,
                    browser_binding: Secret::new(browser_binding.clone()),
                    issuer,
                    server,
                    client,
                },
                now,
            )
            .map_err(|_| WeaverLinkReason::Busy.refused())?;
        Ok(WeaverLinkStart {
            authorization_url: authorization_url.into(),
            browser_binding,
            secure,
        })
    }

    /// Finishes the connection Weaver answered with `params`. Only the
    /// browser that started it, which holds `browser_binding`, can.
    pub async fn finish_weaver_link(
        &self,
        params: &[(String, String)],
        browser_binding: Option<&str>,
    ) -> WeaverLinkCallbackOutcome {
        let unknown = WeaverLinkCallbackOutcome {
            download_client_id: None,
            result: Err(WeaverLinkReason::FlowExpired),
        };
        let Some((_, state)) = params.iter().find(|(name, _)| name == "state") else {
            return unknown;
        };
        let now = self.weaver_links().now();
        let Some(pending) = self
            .runtime
            .security
            .oidc
            .take_weaver_link(state, now.timestamp())
        else {
            return unknown;
        };
        if !browser_binding.is_some_and(|value| pending.browser_binding.matches(value)) {
            return unknown;
        }
        let download_client_id = pending.download_client_id.clone();
        WeaverLinkCallbackOutcome {
            result: self.complete_weaver_link(pending, params).await,
            download_client_id: Some(download_client_id),
        }
    }

    async fn complete_weaver_link(
        &self,
        pending: PendingWeaverLink,
        params: &[(String, String)],
    ) -> Result<(), WeaverLinkReason> {
        let id = pending.download_client_id.as_str();
        let refused = |error: OAuthError| {
            log_failure(id, &error);
            WeaverLinkReason::from_oauth(&error)
        };
        let failed = |error: AppError| {
            tracing::warn!(download_client_id = id, error = %error, "a Weaver link could not be finished");
            WeaverLinkReason::Failed
        };
        let code = client::read_callback(
            &pending.server.authorization_server(),
            params,
            &pending.state,
        )
        .map_err(refused)?;

        // Minutes may have passed at Weaver: what allowed the start must
        // still hold.
        let actor = self
            .services
            .identity
            .users
            .get_by_id(&pending.user_id)
            .await
            .map_err(failed)?
            .filter(|user| user.login_status().is_enabled())
            .ok_or(WeaverLinkReason::PermissionLost)?;
        match self
            .require_app_permission(&actor, AppPermission::ManageSystemSettings)
            .await
        {
            Ok(()) => {}
            Err(AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }) => {
                return Err(WeaverLinkReason::PermissionLost);
            }
            Err(error) => return Err(failed(error)),
        }
        let config = self.weaver_client_config(id).await.map_err(failed)?;
        if client_issuer(&config)? != pending.issuer {
            return Err(WeaverLinkReason::AddressChanged);
        }
        let http = self
            .weaver_transport(&config, EXCHANGE_TIMEOUT)
            .await
            .map_err(|_| WeaverLinkReason::Unreachable)?;

        let response = linking::exchange_code(
            http.as_ref(),
            &pending.server,
            &pending.client,
            &code,
            &pending.code_verifier,
        )
        .await
        .map_err(refused)?;
        let now = self.weaver_links().now();
        let token = WeaverLinkToken::from_response(&response, now);
        let refresh_token = response
            .refresh_token
            .ok_or(WeaverLinkReason::AnswerInvalid)?;
        // A server names the scope only when it differs from the request.
        let scope = match response.scope.as_deref() {
            None => WeaverLinkScope::REQUIRED,
            Some(scope) => {
                WeaverLinkScope::from_name(scope).ok_or(WeaverLinkReason::AnswerInvalid)?
            }
        };
        let link = WeaverLink {
            download_client_id: config.id.clone(),
            issuer: pending.issuer.clone(),
            oauth_client_id: pending.client.client_id().to_string(),
            scope,
            refresh_token,
            linked_at: now,
            state: WeaverLinkState::Linked,
        };
        let previous = match self
            .weaver_links()
            .replace(link.clone(), token, pending.server.clone())
            .await
        {
            Ok(previous) => previous,
            Err(error) => {
                revoke_link(http.as_ref(), &link).await;
                return Err(failed(error));
            }
        };
        if let Some(previous) = previous
            && previous.state == WeaverLinkState::Linked
        {
            revoke_link(http.as_ref(), &previous).await;
        }
        // As a save does: the client is routed again at once.
        self.end_download_client_failure_run(&config.id).await;
        self.emit_configuration_changed_event(
            &actor,
            "download_client",
            Some(config.id),
            ConfigurationChangeAction::Updated,
        )
        .await;
        Ok(())
    }

    /// The link a connection test of the saved client must use, `None` when
    /// it has none. A link that cannot be used is refused by its own reason.
    pub(crate) async fn linked_weaver_access(
        &self,
        download_client_id: &str,
        config_json: &str,
        proxy: Option<&scryer_domain::ProxyConfig>,
    ) -> AppResult<Option<super::WeaverLinkAccess>> {
        if self
            .weaver_links()
            .current(download_client_id)
            .await?
            .is_none()
        {
            return Ok(None);
        }
        let base_url = crate::resolve_download_client_base_url_from_config_json(config_json)
            .ok_or_else(|| WeaverLinkReason::ClientAddressInvalid.refused())?;
        let http = weaver_link_transport(proxy, EXCHANGE_TIMEOUT)?;
        let access = self
            .weaver_links()
            .access(download_client_id, &base_url, http);
        match access.token().await {
            Ok(_) => Ok(Some(access)),
            Err(super::WeaverTokenFailure::Storage(error)) => Err(error),
            Err(failure) => Err(failure.reason().refused()),
        }
    }

    /// Removes the download client's link, at Weaver when it answers and here
    /// in any case. An API key saved with the client is used again.
    pub async fn unlink_weaver(&self, actor: &User, download_client_id: &str) -> AppResult<()> {
        self.require_app_permission(actor, AppPermission::ManageSystemSettings)
            .await?;
        let config = self.weaver_client_config(download_client_id).await?;
        if self.end_weaver_link(&config).await? {
            self.emit_configuration_changed_event(
                actor,
                "download_client",
                Some(config.id),
                ConfigurationChangeAction::Updated,
            )
            .await;
        }
        Ok(())
    }

    /// Ends the link of a client that is unlinked, deleted, or no longer a
    /// Weaver. False when it had none.
    pub(crate) async fn end_weaver_link(&self, config: &DownloadClientConfig) -> AppResult<bool> {
        if self.weaver_links().current(&config.id).await?.is_none() {
            return Ok(false);
        }
        let http = self.weaver_transport(config, REVOKE_TIMEOUT).await.ok();
        self.weaver_links().end(&config.id, http.as_deref()).await
    }

    pub(crate) async fn end_weaver_link_best_effort(&self, config: &DownloadClientConfig) {
        if let Err(error) = self.end_weaver_link(config).await {
            tracing::warn!(
                download_client_id = %config.id,
                error = %error,
                "the download client's Weaver link could not be removed"
            );
        }
    }

    /// [`Self::end_weaver_link_best_effort`] for a client that is gone.
    pub(crate) async fn forget_weaver_link(&self, config: &DownloadClientConfig) {
        self.end_weaver_link_best_effort(config).await;
        self.weaver_links().forget(&config.id);
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod tests {
    use super::*;

    #[test]
    fn the_browser_address_replaces_everything_before_weavers_own_path() {
        for (issuer, endpoint, browser, expected) in [
            (
                "http://weaver:9090",
                "http://weaver:9090/oauth/authorize?a=b%20c",
                "https://weaver.example/",
                "https://weaver.example/oauth/authorize?a=b%20c",
            ),
            (
                "http://weaver:9090/w",
                "http://weaver:9090/w/oauth/authorize?a=b",
                "https://home.example:8443/apps/weaver",
                "https://home.example:8443/apps/weaver/oauth/authorize?a=b",
            ),
        ] {
            assert_eq!(
                at_browser_address(&endpoint.parse().unwrap(), issuer, browser)
                    .unwrap()
                    .as_str(),
                expected
            );
        }
        assert_eq!(
            at_browser_address(
                &"http://weaver/oauth/authorize".parse().unwrap(),
                "http://weaver",
                "weaver.example"
            ),
            Err(WeaverLinkReason::BrowserAddressInvalid)
        );
    }
}
