//! HTTP for the guests of every family, off the async worker.
//!
//! The service layer is synchronous: a request blocks its thread until the
//! answer is in. Each function here runs one on the blocking pool and gives
//! back the host's typed failure, which each contract maps to its own cases.

use crate::http_body::HttpBody;
use crate::plugin_http_host::{HostHttpError, HostHttpErrorKind, PluginHttpRequest};
use crate::wasmtime_host::held_payload::{
    ComposedHead, ComposedHttpError, GuestBodyPart, HeldPayloads,
};
use crate::wasmtime_host::host_call_wire::{GuestHttpRequest, GuestHttpResponse};
use crate::wasmtime_host::host_services::HostServices;

/// Execute the common HTTP service without flattening its typed host failure.
pub(crate) async fn dispatch_http_request(
    host_services: &HostServices,
    request: GuestHttpRequest,
) -> Result<GuestHttpResponse, HostHttpErrorKind> {
    let host_services = host_services.clone();
    run_http(move || host_services.http_request(request)).await
}

/// Service one typed guest HTTP request whose body the host puts together from
/// the guest's own bytes and the payloads held for this command. `send` runs on
/// the blocking pool.
pub(crate) async fn dispatch_composed_http_request<R: Send + 'static>(
    host_services: &HostServices,
    payloads: &HeldPayloads,
    mut head: ComposedHead,
    parts: Vec<GuestBodyPart>,
    send: impl FnOnce(&HostServices, PluginHttpRequest, Option<HttpBody>) -> Result<R, HostHttpError>
    + Send
    + 'static,
) -> Result<R, ComposedHttpError> {
    let body = head.compose_body(payloads, parts).inspect_err(|error| {
        if let ComposedHttpError::PartsTooLarge { supplied_bytes } = error {
            host_services.note_request_too_large(*supplied_bytes);
        }
    })?;
    let request = PluginHttpRequest {
        url: head.url,
        method: Some(head.method),
        headers: head.headers.into_iter().collect(),
    };
    let host_services = host_services.clone();
    run_http(move || send(&host_services, request, body))
        .await
        .map_err(ComposedHttpError::Transport)
}

/// Run one blocking request off the async worker.
async fn run_http<R: Send + 'static>(
    send: impl FnOnce() -> Result<R, HostHttpError> + Send + 'static,
) -> Result<R, HostHttpErrorKind> {
    tokio::task::spawn_blocking(send)
        .await
        .map_err(|_| HostHttpErrorKind::Transport)?
        .map_err(|error| {
            if let Some(reason) = error.reason {
                tracing::debug!(reason, "plugin HTTP request refused by local indexer quota");
            }
            error.kind
        })
}
