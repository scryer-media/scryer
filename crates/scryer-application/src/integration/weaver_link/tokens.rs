//! The access token of each link: one source per download client, shared by
//! everything that talks to that Weaver.
//!
//! Weaver rotates the refresh token on every use and ends the link when a
//! spent one comes back. So one refresh runs at a time, the new refresh token
//! is stored before its access token is handed out, and a refresh runs to its
//! end even when the request that asked for it is gone.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use chrono::{DateTime, TimeDelta, Utc};
use scryer_domain::ProxyConfig;
use scryer_media_auth::client::{ClientConfig, TokenResponse};
use scryer_media_auth::linking::{self, ServerMetadata};
use scryer_media_auth::{Error as OAuthError, HttpTransport, Secret};
use scryer_outbound_http::OAuthTransport;
use tokio::sync::OwnedMutexGuard;

use super::{
    WeaverLink, WeaverLinkBreak, WeaverLinkReason, WeaverLinkRepository, WeaverLinkState,
    weaver_issuer,
};
use crate::plugin_failure::PluginFailureReason;
use crate::{AppError, AppResult};

/// A token this close to its end is refreshed before it is used.
const REFRESH_MARGIN: TimeDelta = TimeDelta::seconds(60);
/// The lifetime of a token whose answer does not say.
const ASSUMED_LIFETIME_SECS: u64 = 5 * 60;
/// The longest lifetime believed.
const MAX_LIFETIME_SECS: u64 = 24 * 60 * 60;

/// The time links are judged by.
pub type WeaverLinkClock = Arc<dyn Fn() -> DateTime<Utc> + Send + Sync>;

/// The transport for a Weaver's authorization server, over the route the
/// download client's own requests take.
pub fn weaver_link_transport(
    proxy: Option<&ProxyConfig>,
    timeout: Duration,
) -> AppResult<Arc<dyn HttpTransport>> {
    let client = match proxy {
        // A challenge solver is not a route: native clients dial past it.
        None => scryer_outbound_http::no_redirect_reqwest_client(),
        Some(proxy) if proxy.is_challenge_solver() => {
            scryer_outbound_http::no_redirect_reqwest_client()
        }
        Some(proxy) => {
            crate::transport_proxy::transport_proxied_reqwest_client_with_redirect_policy(
                proxy,
                "",
                reqwest::redirect::Policy::none(),
            )
            .map_err(|message| {
                crate::transport_proxy::record_transport_proxy_failure(proxy, &message);
                AppError::validation_refused(WeaverLinkReason::Unreachable.code(), message)
            })?
        }
    };
    Ok(Arc::new(OAuthTransport::over(client, timeout)))
}

/// An access token, in memory only.
#[derive(Clone, Debug)]
pub struct WeaverLinkToken {
    secret: Secret,
    expires_at: DateTime<Utc>,
}

impl WeaverLinkToken {
    pub(super) fn from_response(response: &TokenResponse, now: DateTime<Utc>) -> Self {
        let seconds = response
            .expires_in
            .unwrap_or(ASSUMED_LIFETIME_SECS)
            .min(MAX_LIFETIME_SECS);
        Self {
            secret: response.access_token.clone(),
            expires_at: now + Duration::from_secs(seconds),
        }
    }

    pub fn expose(&self) -> &str {
        self.secret.expose()
    }

    fn is_fresh(&self, now: DateTime<Utc>) -> bool {
        self.expires_at - now > REFRESH_MARGIN
    }

    fn is(&self, other: Option<&Self>) -> bool {
        other.is_some_and(|other| self.secret.matches(other.expose()))
    }
}

/// Why a link has no access token to give.
#[derive(Debug)]
pub enum WeaverTokenFailure {
    /// The link stopped working; the operator must connect again.
    Broken(WeaverLinkBreak),
    /// The download client points at another Weaver than the link's.
    AddressChanged,
    /// The refresh failed in a way that says nothing about the link.
    Refresh(WeaverLinkReason),
    /// The link, or its rotated token, could not be read or stored.
    Storage(AppError),
}

impl WeaverTokenFailure {
    pub fn reason(&self) -> WeaverLinkReason {
        match self {
            Self::Broken(cause) => (*cause).into(),
            Self::AddressChanged => WeaverLinkReason::AddressChanged,
            Self::Refresh(reason) => *reason,
            Self::Storage(_) => WeaverLinkReason::Failed,
        }
    }

    /// The same failure kinds a refused API key and an unreachable Weaver
    /// raise, so routing and backoff treat a linked client no differently.
    pub fn into_app_error(self) -> AppError {
        let sentence = self.reason().sentence();
        match self {
            Self::Broken(_) | Self::AddressChanged => {
                AppError::native_client_failed(PluginFailureReason::AuthFailed, sentence)
            }
            Self::Refresh(_) => {
                AppError::native_client_failed(PluginFailureReason::UpstreamUnavailable, sentence)
            }
            Self::Storage(error) => error,
        }
    }
}

/// A rotated pair whose refresh token is not stored yet.
struct UnsavedPair {
    refresh_token: Secret,
    token: WeaverLinkToken,
}

#[derive(Default)]
struct SourceState {
    /// `None` until read from the store, then what the store holds.
    link: Option<Option<WeaverLink>>,
    token: Option<WeaverLinkToken>,
    server: Option<ServerMetadata>,
    unsaved: Option<UnsavedPair>,
    /// How the last exchange failed, for the callers that waited for it.
    last_failure: Option<WeaverLinkReason>,
}

impl SourceState {
    async fn load(
        &mut self,
        repository: &dyn WeaverLinkRepository,
        download_client_id: &str,
    ) -> AppResult<Option<WeaverLink>> {
        if self.link.is_none() {
            self.link = Some(repository.get(download_client_id).await?);
        }
        Ok(self.link.clone().flatten())
    }

    fn hold(link: Option<WeaverLink>) -> Self {
        Self {
            link: Some(link),
            ..Self::default()
        }
    }
}

#[derive(Default)]
struct Source {
    state: Arc<tokio::sync::Mutex<SourceState>>,
    /// Exchanges with Weaver that have ended.
    exchanges: AtomicU64,
}

struct Registry {
    repository: Arc<dyn WeaverLinkRepository>,
    clock: WeaverLinkClock,
    /// One per saved download client that was asked about; removed with it.
    sources: Mutex<HashMap<String, Arc<Source>>>,
}

/// Every link of this process. Clones share the same sources; a second
/// instance over the same store would spend refresh tokens behind this one's
/// back, so exactly one is made at startup.
#[derive(Clone)]
pub struct WeaverLinks {
    registry: Arc<Registry>,
}

impl WeaverLinks {
    pub fn new(repository: Arc<dyn WeaverLinkRepository>, clock: WeaverLinkClock) -> Self {
        Self {
            registry: Arc::new(Registry {
                repository,
                clock,
                sources: Mutex::default(),
            }),
        }
    }

    pub fn now(&self) -> DateTime<Utc> {
        (self.registry.clock)()
    }

    /// Access to the link of a download client whose configuration names
    /// `base_url`, exchanging tokens over `http`.
    pub fn access(
        &self,
        download_client_id: &str,
        base_url: &str,
        http: Arc<dyn HttpTransport>,
    ) -> WeaverLinkAccess {
        WeaverLinkAccess {
            links: self.clone(),
            download_client_id: download_client_id.to_string(),
            issuer: weaver_issuer(base_url),
            http,
        }
    }

    fn source(&self, download_client_id: &str) -> Arc<Source> {
        let mut sources = self
            .registry
            .sources
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        Arc::clone(sources.entry(download_client_id.to_string()).or_default())
    }

    async fn lock(&self, download_client_id: &str) -> OwnedMutexGuard<SourceState> {
        Arc::clone(&self.source(download_client_id).state)
            .lock_owned()
            .await
    }

    pub(crate) async fn current(&self, download_client_id: &str) -> AppResult<Option<WeaverLink>> {
        self.lock(download_client_id)
            .await
            .load(self.registry.repository.as_ref(), download_client_id)
            .await
    }

    /// Stores a new link in place of the client's old one, which is returned.
    pub(super) async fn replace(
        &self,
        link: WeaverLink,
        token: WeaverLinkToken,
        server: ServerMetadata,
    ) -> AppResult<Option<WeaverLink>> {
        let repository = self.registry.repository.as_ref();
        let mut state = self.lock(&link.download_client_id).await;
        let mut previous = state.load(repository, &link.download_client_id).await?;
        if let (Some(previous), Some(unsaved)) = (&mut previous, &state.unsaved) {
            previous.refresh_token = unsaved.refresh_token.clone();
        }
        repository.save(&link).await?;
        *state = SourceState {
            token: Some(token),
            server: Some(server),
            ..SourceState::hold(Some(link))
        };
        Ok(previous)
    }

    /// Ends the client's link: revokes it at Weaver when that works, then
    /// deletes it here either way.
    pub(super) async fn end(
        &self,
        download_client_id: &str,
        http: Option<&dyn HttpTransport>,
    ) -> AppResult<bool> {
        let repository = self.registry.repository.as_ref();
        let mut state = self.lock(download_client_id).await;
        let Some(mut link) = state.load(repository, download_client_id).await? else {
            return Ok(false);
        };
        if let Some(unsaved) = &state.unsaved {
            link.refresh_token = unsaved.refresh_token.clone();
        }
        match http {
            Some(http) => revoke_link(http, &link).await,
            None => tracing::warn!(
                download_client_id,
                "the Weaver link could not be revoked at Weaver: no route to it"
            ),
        }
        repository.delete(download_client_id).await?;
        *state = SourceState::hold(None);
        Ok(true)
    }

    /// Drops what is held in memory for a deleted download client.
    pub(super) fn forget(&self, download_client_id: &str) {
        self.registry
            .sources
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .remove(download_client_id);
    }
}

/// Asks the link's Weaver to remove it. A failure is logged only: the link is
/// given up here whatever Weaver says, and Weaver drops it once it goes unused.
pub(super) async fn revoke_link(http: &dyn HttpTransport, link: &WeaverLink) {
    let result = async {
        let server = linking::fetch_server_metadata(http, &link.issuer).await?;
        let client = client_of(link)?;
        linking::revoke(http, &server, &client, &link.refresh_token).await
    }
    .await;
    if let Err(error) = result {
        tracing::warn!(
            download_client_id = %link.download_client_id,
            reason = error.reason().code(),
            "the Weaver link could not be revoked at Weaver"
        );
    }
}

fn client_of(link: &WeaverLink) -> Result<ClientConfig, OAuthError> {
    // Refreshing and revoking send no redirect address, but the client
    // configuration asks for one.
    ClientConfig::public(&link.oauth_client_id, &link.issuer)
}

/// One download client's way to its link's access token.
#[derive(Clone)]
pub struct WeaverLinkAccess {
    links: WeaverLinks,
    download_client_id: String,
    /// The issuer the client's configured address names.
    issuer: Option<String>,
    http: Arc<dyn HttpTransport>,
}

impl WeaverLinkAccess {
    /// The access token to send now, refreshed when it is about to end.
    /// `None` when the client has no link.
    pub async fn token(&self) -> Result<Option<WeaverLinkToken>, WeaverTokenFailure> {
        self.obtain(None).await
    }

    /// The access token to send after Weaver refused `used`. Another caller
    /// may have refreshed it already; then that one is returned.
    pub async fn token_after(
        &self,
        used: &WeaverLinkToken,
    ) -> Result<Option<WeaverLinkToken>, WeaverTokenFailure> {
        self.obtain(Some(used)).await
    }

    /// Whether a token has reached the point where Scryer replaces it.
    pub fn is_spent(&self, token: &WeaverLinkToken) -> bool {
        !token.is_fresh(self.links.now())
    }

    async fn obtain(
        &self,
        refused: Option<&WeaverLinkToken>,
    ) -> Result<Option<WeaverLinkToken>, WeaverTokenFailure> {
        let source = self.links.source(&self.download_client_id);
        let seen = source.exchanges.load(Ordering::Acquire);
        let mut state = Arc::clone(&source.state).lock_owned().await;
        let Some(link) = state
            .load(
                self.links.registry.repository.as_ref(),
                &self.download_client_id,
            )
            .await
            .map_err(WeaverTokenFailure::Storage)?
        else {
            return Ok(None);
        };
        match link.state {
            WeaverLinkState::Linked => {}
            WeaverLinkState::Broken(cause) => return Err(WeaverTokenFailure::Broken(cause)),
        }
        if self.issuer.as_deref() != Some(link.issuer.as_str()) {
            return Err(WeaverTokenFailure::AddressChanged);
        }
        if state.unsaved.is_none()
            && let Some(token) = &state.token
            && token.is_fresh(self.links.now())
            && !token.is(refused)
        {
            return Ok(Some(token.clone()));
        }
        // An exchange that ended while this call waited for it answers it too:
        // a Weaver that is down is asked once, not once per waiting request.
        if source.exchanges.load(Ordering::Acquire) != seen
            && let Some(reason) = state.last_failure
        {
            return Err(WeaverTokenFailure::Refresh(reason));
        }

        let exchange = Exchange {
            repository: Arc::clone(&self.links.registry.repository),
            clock: Arc::clone(&self.links.registry.clock),
            http: Arc::clone(&self.http),
            source,
            refused: refused.cloned(),
        };
        // Its own task: a rotated refresh token that nobody stores ends the
        // link, so the exchange must not stop with the request that began it.
        // The transport bounds how long it can take.
        tokio::spawn(exchange.run(state, link))
            .await
            .unwrap_or_else(|_| {
                Err(WeaverTokenFailure::Storage(AppError::Repository(
                    "refreshing the Weaver link stopped unexpectedly".into(),
                )))
            })
            .map(Some)
    }
}

struct Exchange {
    repository: Arc<dyn WeaverLinkRepository>,
    clock: WeaverLinkClock,
    http: Arc<dyn HttpTransport>,
    source: Arc<Source>,
    refused: Option<WeaverLinkToken>,
}

impl Exchange {
    async fn run(
        self,
        mut state: OwnedMutexGuard<SourceState>,
        mut link: WeaverLink,
    ) -> Result<WeaverLinkToken, WeaverTokenFailure> {
        if state.unsaved.is_some() {
            let token = self.store(&mut state, &mut link).await?;
            if token.is_fresh((self.clock)()) && !token.is(self.refused.as_ref()) {
                return Ok(token);
            }
        }

        let result = self.refresh(&mut state, &link).await;
        self.source.exchanges.fetch_add(1, Ordering::Release);
        state.last_failure = match &result {
            Ok(_) => None,
            Err(error) => Some(WeaverLinkReason::from_oauth(error)),
        };
        match result {
            Ok(response) => {
                let token = WeaverLinkToken::from_response(&response, (self.clock)());
                state.unsaved = Some(UnsavedPair {
                    refresh_token: response
                        .refresh_token
                        .unwrap_or_else(|| link.refresh_token.clone()),
                    token,
                });
                self.store(&mut state, &mut link).await
            }
            Err(OAuthError::GrantInvalid { .. }) => {
                self.break_link(&mut state, link, WeaverLinkBreak::Ended)
                    .await
            }
            Err(OAuthError::ClientRejected { .. }) => {
                self.break_link(&mut state, link, WeaverLinkBreak::ClientRejected)
                    .await
            }
            Err(error) => {
                tracing::warn!(
                    download_client_id = %link.download_client_id,
                    reason = error.reason().code(),
                    "refreshing the Weaver link failed"
                );
                // The endpoints may have moved.
                state.server = None;
                Err(WeaverTokenFailure::Refresh(WeaverLinkReason::from_oauth(
                    &error,
                )))
            }
        }
    }

    async fn refresh(
        &self,
        state: &mut SourceState,
        link: &WeaverLink,
    ) -> Result<TokenResponse, OAuthError> {
        let http = self.http.as_ref();
        let server = match &state.server {
            Some(server) => server.clone(),
            None => {
                let server = linking::fetch_server_metadata(http, &link.issuer).await?;
                state.server.insert(server).clone()
            }
        };
        linking::refresh(http, &server, &client_of(link)?, &link.refresh_token).await
    }

    /// Stores the unsaved pair and hands out its access token. When storing
    /// fails the pair stays unsaved: the next call tries again before it does
    /// anything else, because the stored refresh token is already spent.
    async fn store(
        &self,
        state: &mut SourceState,
        link: &mut WeaverLink,
    ) -> Result<WeaverLinkToken, WeaverTokenFailure> {
        let Some(pair) = state.unsaved.take() else {
            return Err(WeaverTokenFailure::Refresh(WeaverLinkReason::Failed));
        };
        let stored = self
            .repository
            .rotate(
                &link.download_client_id,
                &link.oauth_client_id,
                &pair.refresh_token,
            )
            .await;
        match stored {
            Ok(true) => {
                link.refresh_token = pair.refresh_token;
                state.link = Some(Some(link.clone()));
                state.token = Some(pair.token.clone());
                Ok(pair.token)
            }
            Ok(false) => {
                *state = SourceState::default();
                Err(WeaverTokenFailure::Storage(AppError::Repository(
                    "the Weaver link was removed while it was being refreshed".into(),
                )))
            }
            Err(error) => {
                state.token = None;
                state.unsaved = Some(pair);
                Err(WeaverTokenFailure::Storage(error))
            }
        }
    }

    async fn break_link(
        &self,
        state: &mut SourceState,
        mut link: WeaverLink,
        cause: WeaverLinkBreak,
    ) -> Result<WeaverLinkToken, WeaverTokenFailure> {
        link.state = WeaverLinkState::Broken(cause);
        tracing::warn!(
            download_client_id = %link.download_client_id,
            reason = WeaverLinkReason::from(cause).code(),
            "the Weaver link stopped working"
        );
        if let Err(error) = self
            .repository
            .set_state(&link.download_client_id, &link.oauth_client_id, link.state)
            .await
        {
            // Weaver gives the same answer after a restart, so nothing is lost.
            tracing::warn!(error = %error, "the state of the Weaver link could not be stored");
        }
        *state = SourceState::hold(Some(link));
        Err(WeaverTokenFailure::Broken(cause))
    }
}
