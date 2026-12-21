//! The built-in Newznab and Torznab indexers run in-process.
//!
//! The engine is the one the built-in components are compiled from. It runs
//! against [`NativeNabContext`], which reaches the same [`ComponentHost`]
//! capabilities a component's imports do, so egress policy, proxies,
//! accounting, error capture, state and limits do not depend on the backend.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use scryer_nab::providers::NabProvider;
use scryer_nab::{
    InvalidProviderProfile, LogLevel, NabContext, PluginNewznabProfile, TransportError,
};
use scryer_plugin_sdk::host::{PluginHttpRequest, PluginHttpResponse};

use crate::wasmtime_host::component_host::ComponentHost;

/// Which runtime serves one configured indexer.
pub(crate) enum IndexerBackend {
    /// The indexer's `scryer:indexer` component.
    Component(std::sync::Arc<crate::wasmtime_host::component_host::ComponentRuntime>),
    /// The in-process engine of an embedded built-in artifact.
    Native(NativeIndexer),
}

impl IndexerBackend {
    pub(crate) const fn kind(&self) -> IndexerBackendKind {
        match self {
            Self::Component(_) => IndexerBackendKind::Component,
            Self::Native(_) => IndexerBackendKind::Native,
        }
    }
}

/// The backend's metric label: two values, never anything configured.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum IndexerBackendKind {
    Component,
    Native,
}

impl IndexerBackendKind {
    pub(crate) const fn as_str(self) -> &'static str {
        match self {
            Self::Component => "component",
            Self::Native => "native",
        }
    }
}

/// A built-in indexer run in-process, with the provider profile already
/// resolved for its configuration.
pub(crate) struct NativeIndexer {
    pub(crate) provider: NabProvider,
    pub(crate) profile: Option<PluginNewznabProfile>,
}

impl NativeIndexer {
    /// The context one operation of this indexer runs against.
    pub(crate) fn context<'a>(&'a self, host: &'a ComponentHost) -> NativeNabContext<'a> {
        NativeNabContext {
            host,
            profile: self.profile.as_ref(),
            feed_bytes: AtomicUsize::new(0),
        }
    }
}

/// One operation's view of the host. Holds nothing of its own but the bytes
/// of the response bodies it has read: two indexers never share a context,
/// and nothing outlives the operation.
pub(crate) struct NativeNabContext<'a> {
    host: &'a ComponentHost,
    profile: Option<&'a PluginNewznabProfile>,
    /// Sum of the response bodies this operation read, for its completion
    /// log. Concurrent strategies of one plan share the context.
    feed_bytes: AtomicUsize,
}

impl NativeNabContext<'_> {
    /// Bytes of every response body the operation has read so far.
    pub(crate) fn feed_bytes(&self) -> usize {
        self.feed_bytes.load(Ordering::Relaxed)
    }
}

impl NabContext for NativeNabContext<'_> {
    fn http(
        &self,
        request: PluginHttpRequest,
    ) -> impl Future<Output = Result<PluginHttpResponse, TransportError>> {
        self.host.native_http(request)
    }

    fn sleep(&self, duration_ms: u64) -> impl Future<Output = ()> {
        self.host.native_sleep(duration_ms)
    }

    fn monotonic_now_ms(&self) -> u64 {
        self.host.native_monotonic_now_ms()
    }

    fn operation_deadline_monotonic_ms(&self) -> u64 {
        self.host.native_operation_deadline_monotonic_ms()
    }

    fn wall_now_ms(&self) -> u64 {
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_millis()
            .try_into()
            .unwrap_or(u64::MAX)
    }

    fn config_get(&self, key: &str) -> Option<String> {
        self.host.native_config_get(key)
    }

    fn provider_profile(&self) -> Result<Option<&PluginNewznabProfile>, InvalidProviderProfile> {
        Ok(self.profile)
    }

    fn state_get(&self, key: &str) -> Option<Vec<u8>> {
        self.host.native_state_get(key)
    }

    fn state_cas(&self, key: &str, expected: Option<&[u8]>, replacement: Option<&[u8]>) -> bool {
        self.host.native_state_cas(key, expected, replacement)
    }

    fn log(&self, level: LogLevel, message: &str) {
        self.host.native_log(level, message);
    }

    fn is_cancelled(&self) -> bool {
        self.host.native_is_cancelled()
    }

    fn observe_feed_read<T>(&self, response_bytes: usize, read: impl FnOnce() -> T) -> T {
        self.feed_bytes
            .fetch_add(response_bytes, Ordering::Relaxed);
        let started = Instant::now();
        let output = off_the_async_runtime(response_bytes, read);
        metrics::histogram!("scryer_indexer_feed_parse_seconds", "backend" => IndexerBackendKind::Native.as_str())
            .record(started.elapsed().as_secs_f64());
        metrics::counter!("scryer_indexer_feed_response_bytes_total", "backend" => IndexerBackendKind::Native.as_str())
            .increment(u64::try_from(response_bytes).unwrap_or(u64::MAX));
        output
    }
}

/// A body at least this large is read with the worker handed off.
const BLOCKING_READ_BYTES: usize = 64 * 1024;

/// Run one feed read without holding an async worker for a large body.
///
/// The read borrows the body, so it cannot move to the blocking pool without
/// a copy; on the multi-threaded runtime Scryer runs on, `block_in_place`
/// hands this worker's other tasks to another worker for the read instead.
/// A current-thread runtime (tests, or any caller without a multi-threaded
/// runtime) has no other worker to hand them to and reads inline, as does a
/// small body, where the hand-off would cost more than the read.
fn off_the_async_runtime<T>(response_bytes: usize, read: impl FnOnce() -> T) -> T {
    let multi_threaded = tokio::runtime::Handle::try_current().is_ok_and(|handle| {
        matches!(
            handle.runtime_flavor(),
            tokio::runtime::RuntimeFlavor::MultiThread
        )
    });
    if multi_threaded && response_bytes >= BLOCKING_READ_BYTES {
        tokio::task::block_in_place(read)
    } else {
        read()
    }
}

/// Count one operation by the backend that ran it.
pub(crate) fn record_operation(backend: IndexerBackendKind, operation: &'static str) {
    metrics::counter!(
        "scryer_indexer_backend_operations_total",
        "backend" => backend.as_str(),
        "operation" => operation,
    )
    .increment(1);
}
