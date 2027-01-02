//! Sign-in through the single sign-on provider (OpenID Connect): its
//! settings, the sign-in itself, linking an identity to an account, group
//! sync, confirming a protected change, and back-channel logout.
//!
//! The protocol is `scryer_media_auth`'s: it returns verified facts about a
//! person. This module decides what those facts mean for a Scryer account,
//! and every membership change it makes goes through
//! [`AppUseCase::apply_access_change`](crate::AppUseCase) under the
//! administrator guard.

mod flows;
pub mod refusal;
mod settings;
mod sign_in;

use async_trait::async_trait;
use chrono::{DateTime, Utc};

use crate::{AppError, AppResult};

pub use flows::{FLOW_TTL_SECS, OidcFlowPurpose, OidcRuntime};
pub use settings::{OidcProviderInput, OidcProviderTest, OidcSignInOption};
pub(crate) use sign_in::random_token;
pub use sign_in::{
    CODE_BINDING_COOKIE, OidcCallbackOutcome, OidcSignedIn, OidcStart, OidcStartRequest,
};

/// The most group mappings, or starting groups, one provider holds.
pub const MAX_OIDC_GROUP_ITEMS: usize = 1_000;
/// The longest display name, in characters.
pub const MAX_OIDC_DISPLAY_NAME_CHARS: usize = 100;
/// How long an administrator's claim link stays usable, in hours.
pub const CLAIM_LINK_TTL_HOURS: i64 = 72;

/// One provider group name leading to one Scryer group. Names are compared
/// exactly.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct OidcGroupMapping {
    pub provider_group: String,
    pub group_id: String,
}

/// The single sign-on provider as stored. `client_secret` is held in the
/// clear only in memory; the repository encrypts it at rest, and nothing
/// returns it to a client.
#[derive(Clone)]
pub struct OidcProviderRecord {
    pub id: String,
    pub display_name: String,
    pub enabled: bool,
    pub issuer: String,
    pub client_id: String,
    pub client_secret: String,
    pub extra_scopes: Vec<String>,
    pub groups_claim: String,
    pub required_group: Option<String>,
    pub add_new_users: bool,
    pub ca_certificate_pem: Option<String>,
    pub require_second_factor: bool,
    /// The callback address registered at the provider when the settings
    /// were last saved.
    pub callback_url: String,
    pub starting_group_ids: Vec<String>,
    pub mappings: Vec<OidcGroupMapping>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl std::fmt::Debug for OidcProviderRecord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("OidcProviderRecord")
            .field("id", &self.id)
            .field("display_name", &self.display_name)
            .field("enabled", &self.enabled)
            .field("issuer", &self.issuer)
            .field("client_id", &self.client_id)
            .field("client_secret", &"<redacted>")
            .finish_non_exhaustive()
    }
}

impl OidcProviderRecord {
    /// Changes whenever the settings do, so a client and the sign-ins built
    /// from old settings are let go.
    pub(crate) fn version(&self) -> String {
        format!("{}:{}", self.id, self.updated_at.timestamp_micros())
    }
}

/// A single-use link an administrator makes so one user can join their
/// provider identity to their account.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OidcClaimLink {
    pub id: String,
    pub provider_id: String,
    pub user_id: String,
    pub token_hash: String,
    pub created_at: DateTime<Utc>,
    pub expires_at: DateTime<Utc>,
}

/// Storage for the provider's settings and claim links. Mappings and the
/// provider's removal change access, so they go through
/// [`crate::identity::AccessChange`] instead.
#[async_trait]
pub trait OidcRepository: Send + Sync {
    /// The provider with its starting groups and mappings, if one is set up.
    async fn get_provider(&self) -> AppResult<Option<OidcProviderRecord>>;

    /// Insert or update the provider and replace its starting groups.
    /// Mappings are left as they are.
    async fn save_provider(&self, provider: &OidcProviderRecord) -> AppResult<()>;

    /// Store a claim link, deleting expired ones and any other unused link
    /// for the same user.
    async fn create_claim_link(&self, link: &OidcClaimLink, now: DateTime<Utc>) -> AppResult<()>;

    /// How many accounts are linked to an identity at this provider.
    async fn count_linked_accounts(&self, provider_id: &str) -> AppResult<i64>;

    /// The claim link with this hash, if it has not expired. It stays
    /// stored.
    async fn get_claim_link(
        &self,
        token_hash: &str,
        now: DateTime<Utc>,
    ) -> AppResult<Option<OidcClaimLink>>;

    /// Delete and return the claim link with this hash, if it has not
    /// expired.
    async fn take_claim_link(
        &self,
        token_hash: &str,
        now: DateTime<Utc>,
    ) -> AppResult<Option<OidcClaimLink>>;
}

/// The repository of an assembly with no single sign-on storage: no
/// provider is set up, and none can be saved.
pub struct NullOidcRepository;

#[async_trait]
impl OidcRepository for NullOidcRepository {
    async fn get_provider(&self) -> AppResult<Option<OidcProviderRecord>> {
        Ok(None)
    }

    async fn save_provider(&self, _provider: &OidcProviderRecord) -> AppResult<()> {
        Err(AppError::Repository(
            "single sign-on storage is not configured".into(),
        ))
    }

    async fn create_claim_link(&self, _link: &OidcClaimLink, _now: DateTime<Utc>) -> AppResult<()> {
        Err(AppError::Repository(
            "single sign-on storage is not configured".into(),
        ))
    }

    async fn count_linked_accounts(&self, _provider_id: &str) -> AppResult<i64> {
        Ok(0)
    }

    async fn get_claim_link(
        &self,
        _token_hash: &str,
        _now: DateTime<Utc>,
    ) -> AppResult<Option<OidcClaimLink>> {
        Ok(None)
    }

    async fn take_claim_link(
        &self,
        _token_hash: &str,
        _now: DateTime<Utc>,
    ) -> AppResult<Option<OidcClaimLink>> {
        Ok(None)
    }
}

impl crate::reason_codes::ReasonCode for scryer_media_auth::Reason {
    fn code(self) -> &'static str {
        self.code()
    }

    fn parse(code: &str) -> Option<Self> {
        Self::from_code(code)
    }
}

/// A refusal from the protocol layer, with its reason.
pub(crate) fn protocol_refusal(error: &scryer_media_auth::Error) -> AppError {
    AppError::validation_refused(error.reason(), error.to_string())
}
