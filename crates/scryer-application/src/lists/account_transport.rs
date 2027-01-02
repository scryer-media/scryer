//! Host-owned account authentication transport. Tokens never cross public APIs.
use super::refusal::{ListReason, refused};
use crate::{AppError, AppResult};
use async_trait::async_trait;
use scryer_domain::ListAccountCredential;

const AUTH_FAILURE_PREFIX: &str = "list account authentication failed: ";

crate::reason_codes! {
    /// Every code an account authentication failure can carry. Adding or
    /// renaming one changes the failure's message, so it must be deliberate.
    pub enum AuthFailureCode {
        /// The provider refused the user's consent or the grant's use.
        AccessDenied => "access_denied",
        /// The provider ended the authorization without granting it.
        AuthorizationFailed => "authorization_failed",
        /// Every local request slot is taken.
        Busy => "busy",
        /// The relay asked this instance to enroll again.
        InstanceAuthRequired => "instance_auth_required",
        /// This instance's own enrollment with the relay is not available.
        InstanceAuthUnavailable => "instance_auth_unavailable",
        /// The provider refused the member's own app credentials.
        InvalidProviderApp => "invalid_provider_app",
        /// The provider answered with something that could not be read.
        InvalidProviderResponse => "invalid_provider_response",
        /// The request was malformed.
        InvalidRequest => "invalid_request",
        /// The provider has no app to authorize with.
        ProviderNotConfigured => "provider_not_configured",
        /// The provider refused the request without a recognised error code.
        ProviderRejected => "provider_rejected",
        /// The provider is briefly unavailable.
        ProviderUnavailable => "provider_unavailable",
        /// The provider or relay asked Scryer to slow down.
        RateLimited => "rate_limited",
        /// The provider or relay answered that the stored grant is no longer usable.
        ReconnectRequired => "reconnect_required",
        /// The relay is busy or down.
        RelayUnavailable => "relay_unavailable",
        /// The connection never got an HTTP answer.
        TransportUnavailable => "transport_unavailable",
        /// The provider has no code exchange.
        UnsupportedExchange => "unsupported_exchange",
        /// The provider has no approval to poll.
        UnsupportedPoll => "unsupported_poll",
        /// The provider is not one Scryer can link.
        UnsupportedProvider => "unsupported_provider",
        /// The provider cannot be used with the member's own app.
        UnsupportedProviderApp => "unsupported_provider_app",
    }
}

/// How a caller should treat an account authentication failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AuthFailureClass {
    /// The provider or the path to it is briefly unavailable; retry.
    Transient,
    /// Retry after the pause carried by the error, if any.
    RateLimited,
    /// Retrying the same request will not succeed.
    Final,
}

/// The stable reason a client is told for an account authentication failure
/// code. A client explains the failure from this, never from the message.
pub fn auth_failure_reason(code: AuthFailureCode) -> ListReason {
    match code {
        AuthFailureCode::AccessDenied => ListReason::AccountAuthAccessDenied,
        AuthFailureCode::AuthorizationFailed => ListReason::AccountAuthAuthorizationFailed,
        AuthFailureCode::Busy => ListReason::AccountAuthBusy,
        AuthFailureCode::InstanceAuthRequired => ListReason::AccountAuthInstanceAuthRequired,
        AuthFailureCode::InstanceAuthUnavailable => ListReason::AccountAuthInstanceAuthUnavailable,
        AuthFailureCode::InvalidProviderApp => ListReason::AccountAuthInvalidProviderApp,
        AuthFailureCode::InvalidProviderResponse => ListReason::AccountAuthInvalidProviderResponse,
        AuthFailureCode::InvalidRequest => ListReason::AccountAuthInvalidRequest,
        AuthFailureCode::ProviderNotConfigured => ListReason::AccountAuthProviderNotConfigured,
        AuthFailureCode::ProviderRejected => ListReason::AccountAuthProviderRejected,
        AuthFailureCode::ProviderUnavailable => ListReason::AccountAuthProviderUnavailable,
        AuthFailureCode::RateLimited => ListReason::AccountAuthRateLimited,
        AuthFailureCode::ReconnectRequired => ListReason::AccountAuthReconnectRequired,
        AuthFailureCode::RelayUnavailable => ListReason::AccountAuthRelayUnavailable,
        AuthFailureCode::TransportUnavailable => ListReason::AccountAuthTransportUnavailable,
        AuthFailureCode::UnsupportedExchange => ListReason::AccountAuthUnsupportedExchange,
        AuthFailureCode::UnsupportedPoll => ListReason::AccountAuthUnsupportedPoll,
        AuthFailureCode::UnsupportedProvider => ListReason::AccountAuthUnsupportedProvider,
        AuthFailureCode::UnsupportedProviderApp => ListReason::AccountAuthUnsupportedProviderApp,
    }
}

/// A failed account authentication carrying a bounded, server-owned code and
/// the reason that names it to clients.
pub fn auth_failure(code: AuthFailureCode) -> AppError {
    refused(
        auth_failure_reason(code),
        format!("{AUTH_FAILURE_PREFIX}{code}"),
    )
}

/// A `rate_limited` failure. It keeps the same message as every other
/// `auth_failure` but carries the provider's requested pause.
pub fn rate_limited_failure(retry_after: Option<std::time::Duration>) -> AppError {
    AppError::temporary_unavailable_reason(
        ListReason::AccountAuthRateLimited,
        format!("{AUTH_FAILURE_PREFIX}{}", AuthFailureCode::RateLimited),
        retry_after,
    )
}

/// The code of an `auth_failure` or `rate_limited_failure`, or `None` for any
/// other error.
pub fn auth_failure_code(error: &AppError) -> Option<AuthFailureCode> {
    let reason = ListReason::of(error)?;
    AuthFailureCode::ALL
        .iter()
        .copied()
        .find(|code| auth_failure_reason(*code) == reason)
}

/// The reason a temporarily unavailable answer names, when it is a
/// `rate_limited_failure`. That error is not a validation refusal, so the API
/// layer asks here for the reason to send beside its own code.
pub fn temporary_failure_reason(error: &AppError) -> Option<&'static str> {
    match error {
        AppError::TemporaryUnavailable { .. } => {
            auth_failure_code(error).map(|code| auth_failure_reason(code).code())
        }
        _ => None,
    }
}

/// The class of an account authentication failure code.
pub fn auth_failure_class(code: AuthFailureCode) -> AuthFailureClass {
    match code {
        AuthFailureCode::ProviderUnavailable
        | AuthFailureCode::RelayUnavailable
        | AuthFailureCode::Busy
        | AuthFailureCode::TransportUnavailable => AuthFailureClass::Transient,
        AuthFailureCode::RateLimited => AuthFailureClass::RateLimited,
        AuthFailureCode::AccessDenied
        | AuthFailureCode::AuthorizationFailed
        | AuthFailureCode::InstanceAuthRequired
        | AuthFailureCode::InstanceAuthUnavailable
        | AuthFailureCode::InvalidProviderApp
        | AuthFailureCode::InvalidProviderResponse
        | AuthFailureCode::InvalidRequest
        | AuthFailureCode::ProviderNotConfigured
        | AuthFailureCode::ProviderRejected
        | AuthFailureCode::ReconnectRequired
        | AuthFailureCode::UnsupportedExchange
        | AuthFailureCode::UnsupportedPoll
        | AuthFailureCode::UnsupportedProvider
        | AuthFailureCode::UnsupportedProviderApp => AuthFailureClass::Final,
    }
}

/// Whether a failed renew means the stored grant is no longer usable: the
/// provider refused it, or refused the renew request outright. Relay and
/// configuration faults are excluded, since a reconnect would not fix them.
pub fn renew_requires_reconnect(code: AuthFailureCode) -> bool {
    match code {
        AuthFailureCode::ReconnectRequired
        | AuthFailureCode::ProviderRejected
        | AuthFailureCode::AccessDenied => true,
        AuthFailureCode::AuthorizationFailed
        | AuthFailureCode::Busy
        | AuthFailureCode::InstanceAuthRequired
        | AuthFailureCode::InstanceAuthUnavailable
        | AuthFailureCode::InvalidProviderApp
        | AuthFailureCode::InvalidProviderResponse
        | AuthFailureCode::InvalidRequest
        | AuthFailureCode::ProviderNotConfigured
        | AuthFailureCode::ProviderUnavailable
        | AuthFailureCode::RateLimited
        | AuthFailureCode::RelayUnavailable
        | AuthFailureCode::TransportUnavailable
        | AuthFailureCode::UnsupportedExchange
        | AuthFailureCode::UnsupportedPoll
        | AuthFailureCode::UnsupportedProvider
        | AuthFailureCode::UnsupportedProviderApp => false,
    }
}

#[derive(Clone, Default, serde::Serialize, serde::Deserialize)]
pub struct ListProviderAppConfig {
    pub client_id: String,
    pub client_secret: String,
    pub redirect_uri: String,
    pub access_token: Option<String>,
}

#[derive(Clone)]
pub struct ListAccountStartRequest {
    pub provider: String,
    pub origin: String,
    pub state: String,
    pub code_challenge: String,
    pub app: Option<ListProviderAppConfig>,
}

#[derive(Clone)]
pub struct ListAccountStartResponse {
    pub authorize_url: String,
    /// Opaque provider request token or PIN; retained only in the host session.
    pub poll_token: Option<String>,
    pub expires_in: u64,
}

#[derive(Clone)]
pub struct ListAccountCompleteRequest {
    pub provider: String,
    pub code: String,
    pub code_verifier: String,
    pub origin: String,
    pub app: Option<ListProviderAppConfig>,
    pub poll_token: Option<String>,
}

#[async_trait]
pub trait ListAccountAuthGateway: Send + Sync {
    async fn start(&self, request: ListAccountStartRequest) -> AppResult<ListAccountStartResponse>;
    async fn poll(
        &self,
        provider: &str,
        poll_token: &str,
        app: Option<&ListProviderAppConfig>,
    ) -> AppResult<Option<ListAccountCredential>>;
    async fn complete(
        &self,
        request: ListAccountCompleteRequest,
    ) -> AppResult<ListAccountCredential>;
    async fn renew(
        &self,
        provider: &str,
        credential: &ListAccountCredential,
        app: Option<&ListProviderAppConfig>,
    ) -> AppResult<ListAccountCredential>;
    async fn revoke(
        &self,
        provider: &str,
        credential: &ListAccountCredential,
        app: Option<&ListProviderAppConfig>,
    ) -> AppResult<()>;
}

pub struct NullListAccountAuthGateway;
#[async_trait]
impl ListAccountAuthGateway for NullListAccountAuthGateway {
    async fn start(&self, _: ListAccountStartRequest) -> AppResult<ListAccountStartResponse> {
        Err(unavailable())
    }
    async fn poll(
        &self,
        _: &str,
        _: &str,
        _: Option<&ListProviderAppConfig>,
    ) -> AppResult<Option<ListAccountCredential>> {
        Err(unavailable())
    }
    async fn complete(&self, _: ListAccountCompleteRequest) -> AppResult<ListAccountCredential> {
        Err(unavailable())
    }
    async fn renew(
        &self,
        _: &str,
        _: &ListAccountCredential,
        _: Option<&ListProviderAppConfig>,
    ) -> AppResult<ListAccountCredential> {
        Err(unavailable())
    }
    async fn revoke(
        &self,
        _: &str,
        _: &ListAccountCredential,
        _: Option<&ListProviderAppConfig>,
    ) -> AppResult<()> {
        Err(unavailable())
    }
}
fn unavailable() -> AppError {
    refused(
        ListReason::AccountAuthUnavailable,
        "list account authentication is unavailable",
    )
}
