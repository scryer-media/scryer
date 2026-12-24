//! What one engine operation may ask of the host that runs it.
//!
//! The engine never reaches a process-global runtime. Every operation takes a
//! [`NabContext`] borrowed for its duration, so two configured indexers with
//! different profiles, credentials and endpoints can run at the same time in
//! one process without sharing anything but the code.

use std::fmt;
use std::future::Future;

use scryer_plugin_sdk::PluginNewznabProfile;
use scryer_plugin_sdk::host::{PluginHttpRequest, PluginHttpResponse};

use crate::body::{FeedBody, SharedHttpResponse};

/// Severity of one engine diagnostic.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum LogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}

/// Why the host did not complete one HTTP attempt.
///
/// One variant per `transport-error` case of the indexer and runtime host
/// interfaces.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TransportError {
    InvalidRequest,
    ForbiddenOrigin,
    Timeout,
    Cancelled,
    ResponseTooLarge,
    Capacity,
    Transport,
}

impl fmt::Display for TransportError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::InvalidRequest => "host rejected the HTTP request",
            Self::ForbiddenOrigin => "host denied the HTTP origin",
            Self::Timeout => "host HTTP request timed out",
            Self::Cancelled => "host HTTP request was cancelled",
            Self::ResponseTooLarge => "host HTTP response exceeded its limit",
            Self::Capacity => "host HTTP capacity is exhausted",
            Self::Transport => "host HTTP transport failed",
        })
    }
}

impl std::error::Error for TransportError {}

/// Why a running read of a response body should stop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadStop {
    /// The caller abandoned the operation.
    Cancelled,
    /// The operation is past its deadline.
    DeadlinePassed,
}

/// Why the host has no outcome for a read it was asked to run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReadFailure {
    /// The read panicked. Only a build that unwinds reports this; Scryer's
    /// release builds abort the process on a panic, once the panic hook has
    /// logged it.
    Panicked,
    /// The host dropped the read before it ran, as it does when it shuts
    /// down.
    Cancelled,
}

/// The configured provider profile could not be decoded.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InvalidProviderProfile {
    /// The decoder's own description, kept for the debug message only.
    pub detail: String,
}

/// How a facet's titles are searched for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FacetSearch {
    /// With the movie function.
    Movie,
    /// With the TV function, by season and episode.
    Tv,
    /// With the TV function, by the number across the whole title.
    Anime,
}

impl FacetSearch {
    /// How the facets the plugin contract names are searched for. Only the
    /// exact name counts.
    pub(crate) fn of_contract_name(facet: &str) -> Option<Self> {
        match facet {
            "movie" => Some(Self::Movie),
            "series" => Some(Self::Tv),
            "anime" => Some(Self::Anime),
            _ => None,
        }
    }
}

/// The host capabilities one engine operation runs against.
///
/// Implemented once by the plugin adapter over the component imports and once
/// by Scryer over its native indexer host. Every capability answers for the
/// configured indexer the context was built for and nothing else.
pub trait NabContext {
    /// Perform one policy-checked HTTP attempt through the host's egress.
    fn http(
        &self,
        request: PluginHttpRequest,
    ) -> impl Future<Output = Result<PluginHttpResponse, TransportError>>;

    /// [`NabContext::http`], answering with a body the host may still hold.
    /// This is what the engine calls. The default moves the body `http`
    /// returned; a host that keeps a response of its own overrides it so both
    /// read one buffer.
    fn http_shared(
        &self,
        request: PluginHttpRequest,
    ) -> impl Future<Output = Result<SharedHttpResponse, TransportError>> {
        let response = self.http(request);
        async move { response.await.map(SharedHttpResponse::from) }
    }

    /// Yield until `duration_ms` of monotonic time has passed.
    fn sleep(&self, duration_ms: u64) -> impl Future<Output = ()>;

    /// Monotonic milliseconds on the same origin as the operation deadline.
    fn monotonic_now_ms(&self) -> u64;

    /// The absolute monotonic deadline of the current operation.
    fn operation_deadline_monotonic_ms(&self) -> u64;

    /// UTC Unix milliseconds, for provider headers that carry an instant.
    fn wall_now_ms(&self) -> u64;

    /// One descriptor-bound configuration value.
    fn config_get(&self, key: &str) -> Option<String>;

    /// The provider profile bound to the configured indexer, if it has one.
    fn provider_profile(&self) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile>;

    /// One value of the configured indexer's own state.
    fn state_get(&self, key: &str) -> Option<Vec<u8>>;

    /// Replace one state value if it still holds `expected`, atomically.
    fn state_cas(&self, key: &str, expected: Option<&[u8]>, replacement: Option<&[u8]>) -> bool;

    /// How the titles of `facet`, as a search request names it, are searched
    /// for, or `None` for a name the host does not know. Only the exact name
    /// counts. Scryer answers from its own description of the facet; the
    /// default, which a plugin runs with, knows the names of the contract it
    /// was built against.
    fn facet_search(&self, facet: &str) -> Option<FacetSearch> {
        FacetSearch::of_contract_name(facet)
    }

    /// Emit one diagnostic.
    fn log(&self, level: LogLevel, message: &str);

    /// Whether the caller has abandoned the operation. The engine stops before
    /// starting further upstream work once this is true.
    fn is_cancelled(&self) -> bool {
        false
    }

    /// Run one read of a response body and return what it found, or why the
    /// host has no outcome for it.
    ///
    /// `read` gets the body, the indexer's provider profile, and a check it
    /// asks as it goes that names a reason to stop once the operation is
    /// abandoned or past its deadline; the read then stops. A host that can runs a large
    /// read where it does not hold the caller's task, moving `body` there,
    /// and may measure it. The default runs it here, stopping it on
    /// [`NabContext::is_cancelled`].
    fn read_feed_body<T: Send + 'static>(
        &self,
        body: FeedBody,
        read: impl FnOnce(&str, Option<&PluginNewznabProfile>, &dyn Fn() -> Option<ReadStop>) -> T
        + Send
        + 'static,
    ) -> impl Future<Output = Result<T, ReadFailure>> {
        let profile = self.provider_profile().ok().flatten();
        std::future::ready(Ok(read(&body, profile, &|| {
            self.is_cancelled().then_some(ReadStop::Cancelled)
        })))
    }
}
