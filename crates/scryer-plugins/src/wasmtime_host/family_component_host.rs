//! The parts of a family component host that are genuinely family-neutral.
//!
//! Three worlds now share the same shape — `scryer:subtitle`,
//! `scryer:download-client` and `scryer:notification` all import
//! `scryer:host/services@1.0.0` and export the command ABI's `describe` /
//! `process` — and each host file is otherwise a near-copy of the last. This
//! module holds the pieces where copying would be a hazard rather than merely
//! repetition:
//!
//! * [`dispatch_host_call`], which decides where a host call runs and how its
//!   failure is classified. That is the authority-bearing half of the shared
//!   import, and three independently drifting copies of it is exactly the bug
//!   this factoring prevents.
//! * the describe budget and the guest-stderr tail, whose *values* are the
//!   contract ("every backing gets the same 10s describe budget").
//!
//! Deliberately NOT factored: the `bindgen!` block, the `Ctx`, the `Runtime`,
//! the `describe`/`process` drivers. Those differ only in generated type names
//! and log targets, so a macro could absorb them — but they are also where each
//! family documents *why* it has the authority it has (a download client's
//! session cookie outliving its instance, a notification channel's socket
//! grant), and a macro would replace that prose with parameters. The
//! duplication there is legible and per-family; the duplication here was not.
//!
//! The archive world is not a client of this module: it imports family-specific
//! crypto rather than the shared services interface, so it has no host call to
//! dispatch.

use std::time::Duration;

use crate::plugin_http_host::PluginHttpRequest;
use bytes::Bytes;
use wasmtime_wasi::p2::pipe::MemoryOutputPipe;

use crate::plugin_http_host::{HostHttpError, HostHttpErrorKind};
use crate::wasmtime_host::command_host::{CommandHost, CommandHostError};
use crate::wasmtime_host::held_payload::{ComposedHttpError, GuestBodyPart, compose_body};
use crate::wasmtime_host::host_call_wire::{GuestHttpRequest, GuestHttpResponse};

/// Describe runs reuse the 10s describe budget of every other backing.
pub(crate) const DESCRIBE_TIMEOUT: Duration = Duration::from_secs(10);

/// Amount of guest stderr forwarded to tracing / attached to error messages.
const STDERR_TAIL_BYTES: usize = 8 * 1024;

/// Why a `scryer:host/services@1.0.0` host call could not produce a response.
///
/// Both variants mean the guest never reached the service layer, which is what
/// the world's `host-error` enum is for; an unconfigured *service* is not one of
/// these, because that answers in-band with a typed `Unsupported`.
pub(crate) enum HostCallFailure {
    /// The guest sent something that is not a decodable `PluginHostRequest`, or
    /// exceeded the encoded-request cap. Recoverable: a different request may
    /// well work.
    InvalidRequest,
    /// The host could not run the service or encode its response.
    Failed,
}

/// Run one encoded host request against a family host's [`CommandHost`].
///
/// The service layer is synchronous and can block — `ArchiveExtract` drives a
/// nested extractor invocation through a runtime handle, and a socket read
/// blocks on the wire — so it runs on the blocking pool rather than on the async
/// worker that is servicing the guest, exactly as the core-module
/// `scryer_host_call` shim does. A `CommandHost` is a cheap `Arc` clone, so the
/// move costs nothing and every piece of shared state it holds — the plugin
/// state map, the socket handle table — stays shared.
///
/// The failure carries its own diagnostic rather than logging it: a `tracing`
/// target has to be a literal at the callsite, so each family keeps its own
/// (`scryer_plugins::subtitle`, `scryer_plugins::notification`, …) and logs the
/// string this returns.
pub(crate) async fn dispatch_host_call(
    command_host: &CommandHost,
    request: Vec<u8>,
) -> Result<Vec<u8>, HostCallError> {
    let command_host = command_host.clone();
    match tokio::task::spawn_blocking(move || command_host.call_bytes(request)).await {
        Ok(Ok(response)) => Ok(response),
        Ok(Err(error)) => {
            let failure = match &error {
                CommandHostError::InvalidRequest(_) => HostCallFailure::InvalidRequest,
                CommandHostError::Failed(_) => HostCallFailure::Failed,
            };
            Err(HostCallError::Service {
                failure,
                error: error.to_string(),
            })
        }
        Err(error) => Err(HostCallError::Task(error.to_string())),
    }
}

/// Execute the common HTTP service without flattening its typed host failure.
pub(crate) async fn dispatch_http_request(
    command_host: &CommandHost,
    request: GuestHttpRequest,
) -> Result<GuestHttpResponse, HostHttpErrorKind> {
    let command_host = command_host.clone();
    run_http(move || command_host.http_request(request)).await
}

/// Service one typed guest HTTP request whose body the host puts together from
/// the guest's own bytes and the payload held for this command.
pub(crate) async fn dispatch_composed_http_request(
    command_host: &CommandHost,
    payload: Option<&Bytes>,
    mut request: PluginHttpRequest,
    parts: Vec<GuestBodyPart>,
) -> Result<GuestHttpResponse, ComposedHttpError> {
    let head_bytes = request
        .headers
        .iter()
        .map(|(name, value)| name.len().saturating_add(value.len()))
        .chain([
            request.url.len(),
            request.method.as_deref().map_or(0, str::len),
        ])
        .fold(0, usize::saturating_add);
    let body = compose_body(payload, head_bytes, parts).inspect_err(|error| match error {
        ComposedHttpError::PartsTooLarge { supplied_bytes } => {
            command_host.note_request_too_large(*supplied_bytes);
        }
        ComposedHttpError::NoPayload
        | ComposedHttpError::RepeatedPayload
        | ComposedHttpError::Transport(_) => {}
    })?;
    // The host frames the body from its exact size.
    request.headers.retain(|name, _| {
        !name.eq_ignore_ascii_case("content-length")
            && !name.eq_ignore_ascii_case("transfer-encoding")
    });
    let command_host = command_host.clone();
    run_http(move || command_host.send_http(request, body))
        .await
        .map_err(ComposedHttpError::Transport)
}

/// Run one blocking request off the async worker.
async fn run_http(
    send: impl FnOnce() -> Result<GuestHttpResponse, HostHttpError> + Send + 'static,
) -> Result<GuestHttpResponse, HostHttpErrorKind> {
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

/// A host call that did not produce response bytes, and where it went wrong.
pub(crate) enum HostCallError {
    /// The service layer ran and refused, or could not encode its answer.
    Service {
        failure: HostCallFailure,
        error: String,
    },
    /// The blocking task carrying the call never completed.
    Task(String),
}

/// Size-capped, lossy tail of a captured output pipe.
pub(crate) fn tail_of(pipe: &MemoryOutputPipe) -> String {
    let bytes = pipe.contents();
    let start = bytes.len().saturating_sub(STDERR_TAIL_BYTES);
    // The cut can split a character; lossy is the intent for a diagnostic.
    scryer_codec::text::utf8_lossy(&bytes[start..]).into_owned()
}

pub(crate) fn stderr_suffix(stderr_tail: &str) -> String {
    if stderr_tail.is_empty() {
        String::new()
    } else {
        format!("; guest stderr: {stderr_tail}")
    }
}
