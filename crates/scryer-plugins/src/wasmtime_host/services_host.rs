//! The two interfaces the families share, served once.
//!
//! `scryer:host/services@1.0.0` is the encoded door, one `host-call` carrying
//! the SDK's postcard `PluginHostRequest`. `scryer:runtime/host@1.0.0` is the
//! typed runtime: clocks, configuration, state, logging, HTTP and sleep. Both
//! answer from the [`HostServices`] of the instance, so there is one
//! implementation of every service: allowed-host enforcement, the response
//! cap, the assigned proxy and the invocation's deadline are applied by the
//! same code whichever door a guest uses, and `config-get`, `state-get` and
//! `state-cas` read and write the maps the encoded requests do.
//!
//! What an instance may do is decided by the `HostServices` it is given, never
//! here. A family that offers only the encoded door links only that one, and
//! a guest that imports the other then does not load.

use std::time::{Duration, Instant};

use wasmtime::component::{Accessor, HasSelf, Linker};

use super::error::{HostInterface, HostLoadError};
use super::family_host::{ComponentFamily, InstanceCtx, InstanceFamily};
use super::guest_http::dispatch_http_request;
use super::host_call_wire::{GuestHttpRequest, GuestHttpResponse};
use super::host_services::{HostServices, HostServicesError};
use crate::plugin_http_host::HostHttpErrorKind;

mod contract {
    wasmtime::component::bindgen!({
        inline: "
            package scryer:shared-host;

            world shared-host {
                import scryer:host/services@1.0.0;
                import scryer:runtime/host@1.0.0;
            }
        ",
        path: ["wit/host-v1.0.0", "wit/runtime-v1.0.0"],
        // Most functions are synchronous in WIT, so that a guest needs no
        // async runtime to call them, while the host may await: the service
        // layer reaches HTTP and archive extraction. `http` and `sleep` are
        // `async func`s and are bound through `HostWithStore`.
        imports: { default: async },
    });
}

use contract::scryer::host::services;
/// Public, because a binding that shares these types re-exports them.
pub use contract::scryer::runtime::host as runtime;

/// Offer the encoded door to the guests of `F`.
pub(super) fn add_services_to_linker<F>(
    linker: &mut Linker<InstanceCtx<F>>,
) -> Result<(), HostLoadError>
where
    F: InstanceFamily + ComponentFamily,
{
    services::add_to_linker::<InstanceCtx<F>, HasSelf<InstanceCtx<F>>>(linker, |ctx| ctx).map_err(
        |error| HostLoadError::Register {
            family: F::FLAVOR,
            interface: HostInterface::Services,
            error,
        },
    )
}

/// Offer the typed runtime to the guests of `F`.
pub(super) fn add_runtime_to_linker<F>(
    linker: &mut Linker<InstanceCtx<F>>,
) -> Result<(), HostLoadError>
where
    F: InstanceFamily + ComponentFamily,
{
    runtime::add_to_linker::<InstanceCtx<F>, HasSelf<InstanceCtx<F>>>(linker, |ctx| ctx).map_err(
        |error| HostLoadError::Register {
            family: F::FLAVOR,
            interface: HostInterface::Runtime,
            error,
        },
    )
}

impl<F: InstanceFamily> services::Host for InstanceCtx<F> {
    /// One encoded host request.
    ///
    /// The service layer is synchronous and can block — `ArchiveExtract`
    /// drives a nested extractor invocation through a runtime handle, and a
    /// socket read waits on the wire — so it runs on the blocking pool rather
    /// than on the async worker that is servicing the guest. A `HostServices`
    /// is a cheap `Arc` clone, so the move costs nothing and every piece of
    /// shared state it holds — the plugin state map, the socket handle table —
    /// stays shared.
    ///
    /// Both error cases mean the guest never reached a service. One that is
    /// not configured is not such a case: it answers in-band, with a typed
    /// `Unsupported`.
    async fn host_call(&mut self, request: Vec<u8>) -> Result<Vec<u8>, services::HostError> {
        let host_services = self.host_services.clone();
        match tokio::task::spawn_blocking(move || host_services.call_bytes(request)).await {
            Ok(Ok(response)) => Ok(response),
            Ok(Err(error)) => {
                F::host_call_failed(&error);
                Err(match error {
                    HostServicesError::InvalidRequest(_) => services::HostError::InvalidRequest,
                    HostServicesError::Failed(_) => services::HostError::Failed,
                })
            }
            Err(error) => {
                F::host_call_task_failed(&error);
                Err(services::HostError::Failed)
            }
        }
    }
}

fn millis(duration: Duration) -> u64 {
    duration.as_millis().try_into().unwrap_or(u64::MAX)
}

impl<F: InstanceFamily> runtime::Host for InstanceCtx<F> {
    async fn monotonic_now_ms(&mut self) -> u64 {
        millis(self.clock_origin.elapsed())
    }

    async fn operation_deadline_monotonic_ms(&mut self) -> u64 {
        millis(self.deadline.saturating_duration_since(self.clock_origin))
    }

    async fn wall_now_ms(&mut self) -> u64 {
        millis(
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default(),
        )
    }

    async fn config_get(&mut self, key: String) -> Option<String> {
        self.host_services.config_get(&key)
    }

    /// Only indexers have a provider profile; `none` means "use your
    /// defaults" to shared engine code.
    async fn provider_profile(&mut self) -> Option<Vec<u8>> {
        None
    }

    async fn state_get(&mut self, key: String) -> Option<Vec<u8>> {
        self.host_services.state_get(&key)
    }

    async fn state_cas(
        &mut self,
        key: String,
        expected: Option<Vec<u8>>,
        replacement: Option<Vec<u8>>,
    ) -> bool {
        self.host_services.state_cas(key, expected, replacement)
    }

    async fn log(&mut self, level: runtime::LogLevel, message: String) {
        F::guest_log(level, &message);
    }
}

impl<F: InstanceFamily> runtime::HostWithStore<InstanceCtx<F>> for HasSelf<InstanceCtx<F>> {
    /// One HTTP request, through the service layer the encoded door uses.
    async fn http(
        accessor: &Accessor<InstanceCtx<F>, Self>,
        request: runtime::HttpRequest,
    ) -> Result<runtime::HttpResponse, runtime::TransportError> {
        let host_services: HostServices =
            accessor.with(|mut access| access.get().host_services.clone());
        dispatch_http_request(
            &host_services,
            GuestHttpRequest {
                url: request.url,
                method: Some(request.method),
                headers: request
                    .headers
                    .into_iter()
                    .map(|header| (header.name, header.value))
                    .collect(),
                body: request.body.into(),
            },
        )
        .await
        .map(http_response)
        .map_err(F::transport_error)
    }

    /// A sleep that cannot outlive the invocation.
    ///
    /// Cancellation is structural rather than a token: the guest's `process`
    /// future — and this future with it — is dropped when the host abandons the
    /// invocation, and the epoch deadline still interrupts a guest that never
    /// yields. The deadline cap is what stops a plugin from parking past its
    /// own budget and turning a pacing decision into a timeout.
    async fn sleep(accessor: &Accessor<InstanceCtx<F>, Self>, duration_ms: u64) {
        let deadline = accessor.with(|mut access| access.get().deadline);
        let remaining = deadline.saturating_duration_since(Instant::now());
        tokio::time::sleep(Duration::from_millis(duration_ms).min(remaining)).await;
    }
}

/// A response in the runtime's own type. The body is moved: nothing else holds
/// it by now.
pub(super) fn http_response(response: GuestHttpResponse) -> runtime::HttpResponse {
    runtime::HttpResponse {
        status: response.status,
        headers: response
            .headers
            .into_iter()
            .map(|(name, value)| runtime::Header { name, value })
            .collect(),
        body: response.body.into(),
    }
}

/// A failed request in the runtime's own type.
pub(super) fn transport_error(kind: HostHttpErrorKind) -> runtime::TransportError {
    use runtime::TransportError;
    match kind {
        HostHttpErrorKind::ForbiddenOrigin => TransportError::ForbiddenOrigin,
        // The contract has one case for these, and released guests import it.
        HostHttpErrorKind::InvalidRequest
        | HostHttpErrorKind::RequestTooLarge
        | HostHttpErrorKind::RouteUnavailable
        | HostHttpErrorKind::RedirectFailed => TransportError::InvalidRequest,
        HostHttpErrorKind::Timeout => TransportError::Timeout,
        HostHttpErrorKind::ResponseTooLarge => TransportError::ResponseTooLarge,
        HostHttpErrorKind::Cancelled | HostHttpErrorKind::QuotaRefused => TransportError::Cancelled,
        HostHttpErrorKind::Capacity => TransportError::Capacity,
        HostHttpErrorKind::Transport => TransportError::Transport,
    }
}
