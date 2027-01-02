//! The built-in Newznab and Torznab indexers run in-process.
//!
//! They have no component. The engine runs against [`NativeNabContext`], which
//! reaches the same [`ComponentHost`] capabilities a component's imports do, so
//! egress policy, proxies, accounting, error capture, state and limits do not
//! depend on the backend.

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use scryer_application::{MetadataEntity, facet_definition_by_id};
use scryer_nab::providers::NabProvider;
use scryer_nab::{
    FacetSearch, FeedBody, InvalidProviderProfile, LogLevel, NabContext, PluginNewznabProfile,
    ReadFailure, ReadStop, SharedHttpResponse, TransportError,
};
use scryer_plugin_sdk::host::{PluginHttpRequest, PluginHttpResponse};

use crate::wasmtime_host::component_host::ComponentHost;

/// Which runtime serves one configured indexer.
pub(crate) enum IndexerBackend {
    /// The indexer's `scryer:indexer` component.
    Component(std::sync::Arc<crate::wasmtime_host::component_host::ComponentRuntime>),
    /// The in-process engine of a built-in.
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
    /// Shared with every large read, which runs away from the operation's
    /// task and so cannot borrow it.
    pub(crate) profile: Option<Arc<PluginNewznabProfile>>,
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
    profile: Option<&'a Arc<PluginNewznabProfile>>,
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
        let response = self.host.native_http(request);
        async move { response.await.map(PluginHttpResponse::from) }
    }

    /// The body is the buffer the host read, which error capture keeps too.
    fn http_shared(
        &self,
        request: PluginHttpRequest,
    ) -> impl Future<Output = Result<SharedHttpResponse, TransportError>> {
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
        Ok(self.profile.map(Arc::as_ref))
    }

    fn state_get(&self, key: &str) -> Option<Vec<u8>> {
        self.host.native_state_get(key)
    }

    fn state_cas(&self, key: &str, expected: Option<&[u8]>, replacement: Option<&[u8]>) -> bool {
        self.host.native_state_cas(key, expected, replacement)
    }

    fn facet_search(&self, facet: &str) -> Option<FacetSearch> {
        let definition = facet_definition_by_id(facet)?;
        Some(match definition.metadata_entity {
            MetadataEntity::Movie => FacetSearch::Movie,
            MetadataEntity::Series if definition.uses_absolute_numbering => FacetSearch::Anime,
            MetadataEntity::Series => FacetSearch::Tv,
        })
    }

    fn log(&self, level: LogLevel, message: &str) {
        self.host.native_log(level, message);
    }

    fn is_cancelled(&self) -> bool {
        self.host.native_is_cancelled()
    }

    /// A body of at least [`BLOCKING_READ_BYTES`] is moved to the blocking
    /// pool and read there, so the operation's task, and every strategy of
    /// its plan polled on that task, keeps running meanwhile. A smaller body
    /// is read here, where the hand-off would cost more than the read.
    ///
    /// Cancel safety: dropping the returned future (the operation's
    /// cancellation or timeout wins its `select!`) abandons the blocking
    /// read without waiting for it. The read holds only owned values: the
    /// body, a shared profile and the operation's [`NativeReadStop`], which
    /// it asks every few hundred items, so an abandoned read ends at its next
    /// check rather than running the body to the end. Nothing it produces is
    /// kept.
    ///
    /// A read that panics on the pool is reported as
    /// [`ReadFailure::Panicked`], never as a cancel.
    ///
    /// [`NativeReadStop`]: crate::wasmtime_host::component_host::NativeReadStop
    fn read_feed_body<T: Send + 'static>(
        &self,
        body: FeedBody,
        read: impl FnOnce(&str, Option<&PluginNewznabProfile>, &dyn Fn() -> Option<ReadStop>) -> T
        + Send
        + 'static,
    ) -> impl Future<Output = Result<T, ReadFailure>> {
        let response_bytes = body.len();
        self.feed_bytes.fetch_add(response_bytes, Ordering::Relaxed);
        let profile = self.profile.cloned();
        let stop = self.host.native_read_stop();
        async move {
            let started = Instant::now();
            let job = move || read(&body, profile.as_deref(), &|| stop.reason());
            let output = if response_bytes >= BLOCKING_READ_BYTES {
                tokio::task::spawn_blocking(job)
                    .await
                    .map_err(|error| read_failure(&error))
            } else {
                Ok(job())
            };
            metrics::histogram!("scryer_indexer_feed_parse_seconds", "backend" => IndexerBackendKind::Native.as_str())
                .record(started.elapsed().as_secs_f64());
            metrics::counter!("scryer_indexer_feed_response_bytes_total", "backend" => IndexerBackendKind::Native.as_str())
                .increment(u64::try_from(response_bytes).unwrap_or(u64::MAX));
            output
        }
    }
}

/// Why the blocking pool has no outcome for a read. A panic reaches here only
/// in a build that unwinds, such as a test or development build: release
/// builds set `panic = "abort"`, so there the process ends. Either way the
/// process panic hook has already logged its message and place, so it is not
/// logged here.
fn read_failure(error: &tokio::task::JoinError) -> ReadFailure {
    if error.is_panic() {
        ReadFailure::Panicked
    } else {
        ReadFailure::Cancelled
    }
}

/// A body at least this large is read on the blocking pool.
pub(crate) const BLOCKING_READ_BYTES: usize = 64 * 1024;

/// Count one operation by the backend that ran it.
pub(crate) fn record_operation(backend: IndexerBackendKind, operation: &'static str) {
    metrics::counter!(
        "scryer_indexer_backend_operations_total",
        "backend" => backend.as_str(),
        "operation" => operation,
    )
    .increment(1);
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::time::Duration;

    use tokio_util::sync::CancellationToken;

    use super::*;

    fn host(timeout: Duration) -> ComponentHost {
        let host = ComponentHost::for_indexer(BTreeMap::new(), Vec::new(), None, timeout, None)
            .expect("component host should build");
        host.begin_native_operation();
        host
    }

    fn context(host: &ComponentHost) -> NativeNabContext<'_> {
        NativeNabContext {
            host,
            profile: None,
            feed_bytes: AtomicUsize::new(0),
        }
    }

    #[test]
    fn each_facet_keeps_its_search_function() {
        let host = host(Duration::from_secs(600));
        let ctx = context(&host);
        for (facet, answer) in [
            ("movie", Some(FacetSearch::Movie)),
            ("series", Some(FacetSearch::Tv)),
            ("anime", Some(FacetSearch::Anime)),
            (" movie ", None),
            ("Movie", None),
            ("music", None),
        ] {
            assert_eq!(ctx.facet_search(facet), answer, "{facet:?}");
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_large_body_is_read_off_the_task_while_its_siblings_run() {
        let host = host(Duration::from_secs(600));
        let ctx = context(&host);
        let caller = std::thread::current().id();
        let (signal, signalled) = std::sync::mpsc::channel::<()>();
        let read = ctx.read_feed_body("x".repeat(BLOCKING_READ_BYTES).into(), move |body, _, _| {
            // The sibling signals only while this task is still polled; a read
            // that held the task would wait out the bound and see nothing.
            let heard = signalled.recv_timeout(Duration::from_secs(60)).is_ok();
            (body.len(), heard, std::thread::current().id() != caller)
        });
        let sibling = async move { signal.send(()).expect("the read is listening") };
        let (output, ()) = tokio::join!(read, sibling);
        assert_eq!(output, Ok((BLOCKING_READ_BYTES, true, true)));
        assert_eq!(ctx.feed_bytes(), BLOCKING_READ_BYTES);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_small_body_is_read_in_place() {
        let host = host(Duration::from_secs(600));
        let ctx = context(&host);
        let caller = std::thread::current().id();
        let output = ctx
            .read_feed_body(
                "x".repeat(BLOCKING_READ_BYTES - 1).into(),
                move |body, _, _| (body.len(), std::thread::current().id() == caller),
            )
            .await;
        assert_eq!(output, Ok((BLOCKING_READ_BYTES - 1, true)));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_read_off_the_task_sees_its_operation_cancelled() {
        let host = host(Duration::from_secs(600));
        let token = CancellationToken::new();
        host.bind_cancellation(token.clone());
        let ctx = context(&host);
        let output = ctx
            .read_feed_body("x".repeat(BLOCKING_READ_BYTES).into(), move |_, _, stop| {
                let before = stop();
                token.cancel();
                (before, stop())
            })
            .await;
        assert_eq!(output, Ok((None, Some(ReadStop::Cancelled))));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_read_past_its_operation_deadline_is_told_to_stop() {
        let host = host(Duration::ZERO);
        let ctx = context(&host);
        let output = ctx
            .read_feed_body("x".repeat(BLOCKING_READ_BYTES).into(), |_, _, stop| stop())
            .await;
        assert_eq!(output, Ok(Some(ReadStop::DeadlinePassed)));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn a_cancel_is_named_even_past_the_deadline() {
        let host = host(Duration::ZERO);
        let token = CancellationToken::new();
        host.bind_cancellation(token.clone());
        token.cancel();
        let output = context(&host)
            .read_feed_body("x".repeat(BLOCKING_READ_BYTES).into(), |_, _, stop| stop())
            .await;
        assert_eq!(output, Ok(Some(ReadStop::Cancelled)));
    }

    /// Covers unwinding builds only, as this test build is. In a release build
    /// the panic aborts the process and no failure is returned.
    #[tokio::test(flavor = "current_thread")]
    async fn a_read_that_panics_off_the_task_is_not_a_cancel() {
        let host = host(Duration::from_secs(600));
        let output = context(&host)
            .read_feed_body("x".repeat(BLOCKING_READ_BYTES).into(), |_, _, _| -> usize {
                panic!("the read broke")
            })
            .await;
        assert_eq!(output, Err(ReadFailure::Panicked));
        let error = scryer_nab::NabError::from(ReadFailure::Panicked);
        assert!(matches!(error, scryer_nab::NabError::ReadPanicked));
        assert_eq!(
            error.into_plugin_error().public_message,
            "reading the service's answer failed inside Scryer"
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn the_profile_travels_with_a_read_off_the_task() {
        let host = host(Duration::from_secs(600));
        let profile = Arc::new(crate::newznab_profiles::generic_profile());
        let indexer_profile = Some(Arc::clone(&profile));
        let ctx = NativeNabContext {
            host: &host,
            profile: indexer_profile.as_ref(),
            feed_bytes: AtomicUsize::new(0),
        };
        let output = ctx
            .read_feed_body(
                "x".repeat(BLOCKING_READ_BYTES).into(),
                |_, read_profile, _| {
                    read_profile
                        .map(|read_profile| read_profile as *const PluginNewznabProfile as usize)
                },
            )
            .await;
        // The read is handed the indexer's own profile, not a copy.
        assert_eq!(output, Ok(Some(Arc::as_ptr(&profile) as usize)));
    }
}
