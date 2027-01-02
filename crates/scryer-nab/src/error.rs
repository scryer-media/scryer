//! The engine's typed failures and their one conversion to a plugin error.

use std::fmt;

use scryer_plugin_sdk::{PluginError, PluginErrorCode, PluginErrorDetails};

use crate::NewznabHitBudgetSnapshot;
use crate::context::{ReadFailure, ReadStop, TransportError};

/// Codes beyond the SDK's seven well-known ones that this engine reports.
///
/// Each converts to its released wire string through [`NabErrorCode::wire`],
/// and only there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NabErrorCode {
    /// The service rejected the configured API key.
    InvalidApiKey,
    /// The service says the account is banned.
    AccountBanned,
    /// The service says the account is disabled, suspended or not activated.
    AccountDisabled,
    /// The service answered with something the engine cannot read.
    InvalidResponse,
    /// A daily or monthly allowance is used up.
    QuotaExceeded,
    /// The referenced item no longer exists on the service.
    ItemNotFound,
    /// The configured URL does not serve the API.
    EndpointNotFound,
    /// The operation's deadline passed. The host names its own timer's
    /// failure the same, so one timeout has one reason whichever notices.
    TimedOut,
}

impl NabErrorCode {
    /// The released wire string.
    pub const fn wire(self) -> &'static str {
        match self {
            Self::InvalidApiKey => "invalid_api_key",
            Self::AccountBanned => "account_banned",
            Self::AccountDisabled => "account_disabled",
            Self::InvalidResponse => "invalid_response",
            Self::QuotaExceeded => "quota_exceeded",
            Self::ItemNotFound => "item_not_found",
            Self::EndpointNotFound => "endpoint_not_found",
            Self::TimedOut => "timed_out",
        }
    }
}

impl From<NabErrorCode> for PluginErrorCode {
    fn from(code: NabErrorCode) -> Self {
        PluginErrorCode::from(code.wire())
    }
}

/// Which stored engine state could not be read or written.
#[derive(Debug)]
pub enum StateError {
    /// The stored hit-budget window is not valid JSON of the expected shape.
    DecodeHitBudget(scryer_codec::json::JsonError),
    /// The hit-budget window could not be encoded.
    EncodeHitBudget(scryer_codec::json::JsonError),
    /// The host kept refusing to store the hit-budget window, so the request
    /// could not be counted.
    HitBudgetWriteRefused,
    /// The host kept refusing to store a request start, so the request could
    /// not be spaced from the others.
    RequestStartWriteRefused,
}

/// A request the engine refused or could not complete.
#[derive(Debug)]
pub enum NabError {
    /// Fully classified; delivered to the host unchanged.
    Plugin(Box<PluginError>),
    /// The host did not complete an HTTP attempt.
    Transport(TransportError),
    /// The connection probe's feed request failed with an unclassified HTTP
    /// status.
    ConnectionFeedStatus { status: u16 },
    /// The capabilities request did not answer with a success status.
    CapabilitiesStatus { status: u16 },
    /// The local hit budget has no room for another request.
    HitBudgetExhausted(NewznabHitBudgetSnapshot),
    /// Engine state could not be read or written.
    State(StateError),
    /// The search endpoint could not be built into a URL.
    InvalidEndpoint(url::ParseError),
    /// The caller abandoned the operation, before a further request or
    /// during a read.
    Cancelled,
    /// The operation's deadline passed while an answer was being read.
    ReadTimedOut,
    /// Reading an answer panicked: a fault in this engine, not in the
    /// service or the caller. Unwinding builds only: see
    /// [`ReadFailure::Panicked`].
    ReadPanicked,
}

impl NabError {
    /// Whether the local hit budget refused the request.
    pub fn is_hit_budget_exhausted(&self) -> bool {
        matches!(self, Self::HitBudgetExhausted(_))
    }

    /// Whether the operation ends here whatever pages it already holds: the
    /// failure is not the service's, so it is never reported as a partial
    /// answer and never followed by another request.
    pub(crate) fn ends_operation(&self) -> bool {
        match self {
            Self::Cancelled | Self::ReadTimedOut | Self::ReadPanicked => true,
            Self::Plugin(_)
            | Self::Transport(_)
            | Self::ConnectionFeedStatus { .. }
            | Self::CapabilitiesStatus { .. }
            | Self::HitBudgetExhausted(_)
            | Self::State(_)
            | Self::InvalidEndpoint(_) => false,
        }
    }

    /// The classified plugin error this failure carries, if it is one.
    pub fn as_plugin_error(&self) -> Option<&PluginError> {
        match self {
            Self::Plugin(error) => Some(error),
            Self::Transport(_)
            | Self::ConnectionFeedStatus { .. }
            | Self::CapabilitiesStatus { .. }
            | Self::HitBudgetExhausted(_)
            | Self::State(_)
            | Self::InvalidEndpoint(_)
            | Self::Cancelled
            | Self::ReadTimedOut
            | Self::ReadPanicked => None,
        }
    }

    /// The plugin error the host receives for this failure.
    ///
    /// The classification matches what the plugin development kit gives the
    /// same failure in a component, so both backends report one cause the
    /// same way.
    pub fn into_plugin_error(self) -> PluginError {
        let debug = self.to_string();
        match self {
            Self::Plugin(error) => *error,
            Self::Transport(error) => match error {
                TransportError::Transport => plugin_error(
                    PluginErrorCode::UpstreamUnavailable,
                    "the service could not be reached",
                ),
                TransportError::Timeout => plugin_error(
                    PluginErrorCode::Temporary,
                    "the request to the service timed out",
                ),
                TransportError::InvalidRequest
                | TransportError::ForbiddenOrigin
                | TransportError::Cancelled
                | TransportError::ResponseTooLarge
                | TransportError::Capacity => plugin_error(
                    PluginErrorCode::Temporary,
                    "the request to the service failed",
                ),
            }
            .debug(debug)
            .build(),
            Self::ConnectionFeedStatus { status } => match status {
                429 => plugin_error(
                    PluginErrorCode::RateLimited,
                    "the service is rate limiting requests",
                ),
                401 => plugin_error(
                    PluginErrorCode::AuthFailed,
                    "the service rejected the credentials",
                ),
                500..=599 => plugin_error(
                    PluginErrorCode::UpstreamUnavailable,
                    "the service answered with a server error",
                ),
                _ => plugin_error(
                    PluginErrorCode::Temporary,
                    "the request to the service failed",
                ),
            }
            .debug(debug)
            .build(),
            Self::Cancelled => {
                plugin_error(PluginErrorCode::Temporary, "the request was cancelled")
                    .debug(debug)
                    .build()
            }
            Self::ReadTimedOut => plugin_error(
                NabErrorCode::TimedOut,
                "the request to the service timed out",
            )
            .debug(debug)
            .build(),
            Self::ReadPanicked => plugin_error(
                PluginErrorCode::Temporary,
                "reading the service's answer failed inside Scryer",
            )
            .debug(debug)
            .build(),
            Self::CapabilitiesStatus { .. }
            | Self::HitBudgetExhausted(_)
            | Self::State(_)
            | Self::InvalidEndpoint(_) => plugin_error(
                PluginErrorCode::Temporary,
                "the plugin could not complete the request",
            )
            .debug(debug)
            .build(),
        }
    }
}

impl fmt::Display for NabError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Plugin(error) => formatter.write_str(&error.public_message),
            Self::Transport(error) => write!(formatter, "HTTP request failed: {error}"),
            Self::ConnectionFeedStatus { status } => write!(
                formatter,
                "Newznab connection feed failed: the service answered HTTP {status}"
            ),
            Self::CapabilitiesStatus { status } => {
                write!(
                    formatter,
                    "Newznab capabilities request failed: HTTP {status}"
                )
            }
            Self::HitBudgetExhausted(snapshot) => write!(
                formatter,
                "indexer hit budget exhausted: hourly={}/{} daily={}/{}",
                snapshot.hourly_count,
                snapshot.hourly_limit,
                snapshot.daily_count,
                snapshot.daily_limit
            ),
            Self::State(StateError::DecodeHitBudget(error)) => {
                write!(formatter, "failed to parse hit budget state: {error}")
            }
            Self::State(StateError::EncodeHitBudget(error)) => {
                write!(formatter, "failed to encode hit budget state: {error}")
            }
            Self::State(StateError::HitBudgetWriteRefused) => {
                formatter.write_str("the host refused to store the hit budget state")
            }
            Self::State(StateError::RequestStartWriteRefused) => {
                formatter.write_str("the host refused to store the request start")
            }
            Self::InvalidEndpoint(error) => write!(formatter, "invalid endpoint: {error}"),
            Self::Cancelled => formatter.write_str("the operation was cancelled"),
            Self::ReadTimedOut => {
                formatter.write_str("the operation timed out while its answer was being read")
            }
            Self::ReadPanicked => {
                formatter.write_str("reading the answer stopped on an internal fault")
            }
        }
    }
}

impl std::error::Error for NabError {}

impl From<ReadStop> for NabError {
    fn from(stop: ReadStop) -> Self {
        match stop {
            ReadStop::Cancelled => Self::Cancelled,
            ReadStop::DeadlinePassed => Self::ReadTimedOut,
        }
    }
}

impl From<ReadFailure> for NabError {
    fn from(failure: ReadFailure) -> Self {
        match failure {
            ReadFailure::Panicked => Self::ReadPanicked,
            ReadFailure::Cancelled => Self::Cancelled,
        }
    }
}

impl From<PluginError> for NabError {
    fn from(error: PluginError) -> Self {
        Self::Plugin(Box::new(error))
    }
}

/// Start a [`PluginError`]. `public_message` is shown to the operator.
pub(crate) fn plugin_error(
    code: impl Into<PluginErrorCode>,
    public_message: impl Into<String>,
) -> PluginErrorBuilder {
    PluginErrorBuilder {
        error: PluginError {
            code: code.into(),
            public_message: public_message.into(),
            debug_message: None,
            retry_after_seconds: None,
            details: None,
        },
    }
}

/// A [`PluginError`] under construction.
pub(crate) struct PluginErrorBuilder {
    error: PluginError,
}

impl PluginErrorBuilder {
    /// Detail for the host log only, with every secret a URL in it carries
    /// replaced. Every engine debug text passes through here.
    pub(crate) fn debug(mut self, message: impl fmt::Display) -> Self {
        self.error.debug_message = Some(crate::redact::redact_secrets(&message.to_string()));
        self
    }

    pub(crate) fn retry_after_seconds(mut self, seconds: i64) -> Self {
        self.error.retry_after_seconds = Some(seconds);
        self
    }

    pub(crate) fn details(mut self, details: PluginErrorDetails) -> Self {
        self.error.details = Some(details);
        self
    }

    pub(crate) fn build(self) -> PluginError {
        self.error
    }

    pub(crate) fn into_error(self) -> NabError {
        NabError::Plugin(Box::new(self.error))
    }

    pub(crate) fn err<T>(self) -> Result<T, NabError> {
        Err(self.into_error())
    }
}
