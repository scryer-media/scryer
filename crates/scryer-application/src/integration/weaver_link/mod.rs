//! Scryer's link to a Weaver download client: the OAuth credential an
//! operator may give the client in place of an API key.
//!
//! [`flow`] asks a Weaver whether it supports linking and makes and removes
//! links, [`tokens`] hands out the access token a request carries, and
//! [`reason`] names every way either can fail.

mod flow;
mod reason;
mod tokens;

#[cfg(all(test, unit_test_group = "8"))]
mod tests;

use chrono::{DateTime, Utc};
pub use scryer_media_auth::Secret;

pub(crate) use flow::PendingWeaverLink;
pub use flow::{
    LINK_CALLBACK_PATH, LINK_COOKIE, LINK_COOKIE_MAX_AGE_SECS, WeaverLinkAvailability,
    WeaverLinkCallbackOutcome, WeaverLinkStart, WeaverLinkView,
};
pub use reason::WeaverLinkReason;
pub use tokens::{
    WeaverLinkAccess, WeaverLinkClock, WeaverLinkToken, WeaverLinks, WeaverTokenFailure,
    weaver_link_transport,
};

use crate::AppResult;

/// The download client type a link belongs to.
pub const WEAVER_CLIENT_TYPE: &str = "weaver";

/// What a link may do at Weaver. Each one includes those before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaverLinkScope {
    Read,
    Control,
    Admin,
}

impl WeaverLinkScope {
    pub const ALL: [Self; 3] = [Self::Read, Self::Control, Self::Admin];

    /// The scope Scryer asks for: the lowest one that covers every operation
    /// its Weaver client sends.
    pub const REQUIRED: Self = Self::Control;

    /// The name Weaver's authorization server uses, also the stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Read => "read",
            Self::Control => "control",
            Self::Admin => "admin",
        }
    }

    /// `None` for a scope this build does not know.
    pub fn from_name(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|scope| scope.as_str() == value)
    }
}

/// Why a link stopped working until the operator connects again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaverLinkBreak {
    /// Weaver refused the refresh token: the link was removed there, left
    /// unused too long, or its token was used twice.
    Ended,
    /// Weaver no longer knows Scryer as a registered app.
    ClientRejected,
}

/// Whether a stored link can still be used.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WeaverLinkState {
    Linked,
    Broken(WeaverLinkBreak),
}

impl WeaverLinkState {
    pub const ALL: [Self; 3] = [
        Self::Linked,
        Self::Broken(WeaverLinkBreak::Ended),
        Self::Broken(WeaverLinkBreak::ClientRejected),
    ];

    /// The stored form.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Linked => "linked",
            Self::Broken(WeaverLinkBreak::Ended) => "ended",
            Self::Broken(WeaverLinkBreak::ClientRejected) => "client_rejected",
        }
    }

    /// `None` for a state this build does not know.
    pub fn from_name(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|state| state.as_str() == value)
    }
}

/// One download client's link to its Weaver.
#[derive(Clone, Debug)]
pub struct WeaverLink {
    pub download_client_id: String,
    /// The Weaver that issued the link, as [`weaver_issuer`] writes it. The
    /// link's tokens are sent nowhere else.
    pub issuer: String,
    /// Scryer's client id at that Weaver.
    pub oauth_client_id: String,
    pub scope: WeaverLinkScope,
    pub refresh_token: Secret,
    pub linked_at: DateTime<Utc>,
    pub state: WeaverLinkState,
}

/// Where links are kept. Only [`WeaverLinks`] calls it, so what it holds in
/// memory and what is stored cannot part ways.
#[async_trait::async_trait]
pub trait WeaverLinkRepository: Send + Sync {
    async fn get(&self, download_client_id: &str) -> AppResult<Option<WeaverLink>>;
    /// Stores the link in place of any the client had.
    async fn save(&self, link: &WeaverLink) -> AppResult<()>;
    /// Replaces the refresh token of the link Scryer holds as
    /// `oauth_client_id`. False when there is no such link.
    async fn rotate(
        &self,
        download_client_id: &str,
        oauth_client_id: &str,
        refresh_token: &Secret,
    ) -> AppResult<bool>;
    async fn set_state(
        &self,
        download_client_id: &str,
        oauth_client_id: &str,
        state: WeaverLinkState,
    ) -> AppResult<()>;
    async fn delete(&self, download_client_id: &str) -> AppResult<()>;
}

/// A Weaver's address in the one form links compare: scheme and host in
/// lower case, no default port, no trailing slash. `None` when it is not an
/// http(s) address, or carries a user name, query or fragment.
pub fn weaver_issuer(base_url: &str) -> Option<String> {
    let url = url::Url::parse(base_url.trim()).ok()?;
    let usable = matches!(url.scheme(), "http" | "https")
        && url.has_host()
        && url.username().is_empty()
        && url.password().is_none()
        && url.query().is_none()
        && url.fragment().is_none();
    usable.then(|| url.as_str().trim_end_matches('/').to_string())
}
