//! The shared host-service layer behind `scryer:host/services@1.0.0`.
//!
//! One postcard request in, one postcard response out — every family world's
//! `host-call` import binds straight to [`CommandHost::call_bytes`]. The host
//! starts fail-closed: adapters opt services in only with their existing
//! descriptor policy and configuration rather than artifacts inheriting ambient
//! WASI authority.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

use bytes::Bytes;

use super::held_payload::{HeldPayloads, PayloadError};
use super::host_call_wire::{
    EncodeReplyError, ExtractedFile, ExtractedReply, GuestArchiveRequest, GuestCall,
    GuestHttpRequest, GuestHttpResponse, HostReply, decode_call, encode_reply,
    encoded_request_size, encoded_response_size,
};
use crate::http_body::HttpBody;
use crate::plugin_http_host::{
    HostHttpError, HostHttpErrorKind, PluginHttpHost, PluginHttpRequest, PluginHttpResponse,
};
use crate::process_host::ProcessHost;
use crate::socket_host::{SocketCallError, SocketHost, socket_plugin_error};
use scryer_application::disk::{
    Access, Disk, EntryKind, Open, Parents, PathReading, Replace, ScratchDir,
};
use scryer_application::{AppError, ArchiveExtractorPluginProvider};
use scryer_plugin_sdk::host::{
    PluginConfigGetResponse, PluginHostRequest, PluginHostResponse, PluginStateGetResponse,
    PluginStateMutationResponse,
};
use scryer_plugin_sdk::{
    ArchivePluginFormat, ArchivePluginOperation, ArchivePluginProcessRequest, ArchivePluginStatus,
    PluginError, PluginErrorCode, PluginResult,
};

const MAX_RESPONSE_BYTES: usize = 16 * 1024 * 1024;
/// The encoded request may include a small postcard envelope in addition to a
/// bounded artifact payload. Reject it before copying guest memory.
pub(crate) const MAX_HOST_REQUEST_BYTES: usize = 17 * 1024 * 1024;
const MAX_STATE_BYTES: usize = 1024 * 1024;
/// The largest archive a guest may hand the host-owned extraction service.
const MAX_ARCHIVE_ARTIFACT_BYTES: usize = 16 * 1024 * 1024;
/// The largest total payload the service returns, summed across members. This
/// sits under `MAX_RESPONSE_BYTES` so the postcard envelope still fits.
const MAX_ARCHIVE_RESPONSE_BYTES: usize = 15 * 1024 * 1024;
/// A bound on member count, so a zip bomb of empty entries cannot exhaust the
/// host through the per-member envelope alone.
pub(crate) const MAX_ARCHIVE_RESPONSE_FILES: usize = 4096;
const STAGED_ARCHIVE_OUTPUT_DIR: &str = "output";
#[derive(Debug)]
pub(crate) enum CommandHostError {
    InvalidRequest(String),
    Failed(String),
}

impl std::fmt::Display for CommandHostError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidRequest(message) | Self::Failed(message) => message.fmt(formatter),
        }
    }
}

#[derive(Clone)]
pub(crate) struct CommandHost {
    services: Option<Arc<CommandHostServices>>,
    read_only_config: Option<Arc<BTreeMap<String, String>>>,
    request_deadline: Option<Instant>,
    size_refusal: Option<RequestSizeRefusal>,
}

/// A guest request the host did not send because of its size.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct RefusedRequestSize {
    pub(crate) request_bytes: u64,
    pub(crate) limit_bytes: u64,
}

/// Where a host notes that it refused a guest's request for its size, so the
/// caller learns it from the host and not from what the guest made of it. It
/// keeps the first refusal of the invocation it is made for.
#[derive(Clone, Debug, Default)]
pub(crate) struct RequestSizeRefusal(Arc<OnceLock<RefusedRequestSize>>);

impl RequestSizeRefusal {
    pub(crate) fn refused(&self) -> Option<RefusedRequestSize> {
        self.0.get().copied()
    }
}

struct CommandHostServices {
    plugin_id: String,
    config: BTreeMap<String, String>,
    state: Mutex<CommandState>,
    http: PluginHttpHost,
    timeout: Duration,
    archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    runtime: Option<tokio::runtime::Handle>,
    /// Raw sockets, held only by notification hosts.
    ///
    /// `None` — every other family — is not the same as a [`SocketHost`] with
    /// an empty permission set. `None` means this host has no socket service at
    /// all and answers `Unsupported`, exactly as it does for an uninstalled
    /// archive extractor; a present-but-empty host means the service exists and
    /// denied *this* request against the plugin's descriptor permissions. A
    /// guest can act on the difference, so the layer keeps it.
    sockets: Option<SocketHost>,
    /// Host process execution, held only by notification hosts, and gated a
    /// second time by the loader to first-party plugins. Same `None` reading as
    /// `sockets`.
    processes: Option<ProcessHost>,
}

#[derive(Default)]
struct CommandState {
    values: BTreeMap<String, Vec<u8>>,
    bytes: usize,
}

impl CommandHost {
    pub(crate) fn disabled() -> Self {
        Self {
            services: None,
            read_only_config: None,
            request_deadline: None,
            size_refusal: None,
        }
    }

    pub(crate) fn with_read_only_config(mut self, config: BTreeMap<String, String>) -> Self {
        self.read_only_config = Some(Arc::new(config));
        self
    }

    /// Build the host services for a command plugin whose egress needs no
    /// indexer-specific shaping — download clients, subtitle providers,
    /// notification channels, and every other non-indexer family.
    ///
    /// `archive_provider` backs the `ArchiveExtract` service. Every command
    /// family receives it when an extractor is installed: a container is a
    /// container regardless of which plugin found it, and the alternative is
    /// each family shipping its own decoder inside the sandbox. Archive
    /// extractors themselves stay on `disabled()` — they are the terminal
    /// delegation boundary.
    pub(crate) fn with_archive_provider(
        plugin_id: String,
        config: BTreeMap<String, String>,
        allowed_hosts: Vec<String>,
        egress_policy: scryer_outbound_http::PluginEgressPolicy,
        timeout: Duration,
        max_http_response_bytes: Option<u64>,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
    ) -> Self {
        Self {
            read_only_config: None,
            services: Some(Arc::new(CommandHostServices {
                plugin_id,
                config,
                state: Mutex::new(CommandState::default()),
                http: PluginHttpHost::new(
                    allowed_hosts,
                    egress_policy,
                    None,
                    None,
                    max_http_response_bytes,
                ),
                timeout,
                archive_provider,
                runtime: tokio::runtime::Handle::try_current().ok(),
                sockets: None,
                processes: None,
            })),
            request_deadline: None,
            size_refusal: None,
        }
    }

    /// Build the host services for a download client, with the proxy the
    /// operator assigned to it (if any).
    ///
    /// This exists rather than a seventh positional argument on
    /// [`Self::with_archive_provider`] for the same reason
    /// [`Self::for_notification`] does: every other command family would pass
    /// `None`, and "who may have their egress rerouted" should be a question
    /// with one answer in the source — whoever calls this or
    /// [`Self::for_indexer`].
    ///
    /// The policy goes straight into [`PluginHttpHost`], which already knows
    /// how to branch a solver from a transport hop, so a download client gets
    /// the identical egress treatment an indexer does.
    #[expect(
        clippy::too_many_arguments,
        reason = "download-client host construction includes its explicit proxy policy"
    )]
    pub(crate) fn for_download_client(
        plugin_id: String,
        config: BTreeMap<String, String>,
        allowed_hosts: Vec<String>,
        egress_policy: scryer_outbound_http::PluginEgressPolicy,
        timeout: Duration,
        max_http_response_bytes: Option<u64>,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
        proxy_policy: Option<crate::plugin_http_host::ProxyPolicy>,
    ) -> Self {
        Self {
            read_only_config: None,
            services: Some(Arc::new(CommandHostServices {
                plugin_id,
                config,
                state: Mutex::new(CommandState::default()),
                http: PluginHttpHost::new(
                    allowed_hosts,
                    egress_policy,
                    proxy_policy,
                    None,
                    max_http_response_bytes,
                ),
                timeout,
                archive_provider,
                runtime: tokio::runtime::Handle::try_current().ok(),
                sockets: None,
                processes: None,
            })),
            request_deadline: None,
            size_refusal: None,
        }
    }

    /// Build the host services for a notification channel.
    ///
    /// Notifications are the one family that holds authority beyond HTTP: an
    /// SMTP notifier drives a raw TCP stream itself, and a first-party script
    /// notifier spawns an allowlisted executable. This constructor exists
    /// rather than two more `None` arguments on
    /// [`Self::with_archive_provider`] for the same reason [`Self::for_indexer`]
    /// does — every other caller would pass `None` — and so that "who can open a
    /// socket" is a question with exactly one answer in the source: whoever
    /// calls this.
    ///
    /// Both hosts are handed in already resolved: the loader decides what the
    /// descriptor's `socket_permissions` and process allowlist come to for this
    /// channel, and this layer only enforces that decision. Because both are
    /// cheap `Arc` clones over shared state, every invocation of the channel
    /// sees the same resolved permission set and the same socket handle table.
    // Pre-existing: eight arguments, one per authority this family holds. The
    // alternative is a parameter struct that exists only to satisfy the lint.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn for_notification(
        plugin_id: String,
        config: BTreeMap<String, String>,
        allowed_hosts: Vec<String>,
        egress_policy: scryer_outbound_http::PluginEgressPolicy,
        timeout: Duration,
        max_http_response_bytes: Option<u64>,
        archive_provider: Option<Arc<dyn ArchiveExtractorPluginProvider>>,
        socket_host: SocketHost,
        process_host: ProcessHost,
    ) -> Self {
        Self {
            read_only_config: None,
            services: Some(Arc::new(CommandHostServices {
                plugin_id,
                config,
                state: Mutex::new(CommandState::default()),
                http: PluginHttpHost::new(
                    allowed_hosts,
                    egress_policy,
                    None,
                    None,
                    max_http_response_bytes,
                ),
                timeout,
                archive_provider,
                runtime: tokio::runtime::Handle::try_current().ok(),
                sockets: Some(socket_host),
                processes: Some(process_host),
            })),
            request_deadline: None,
            size_refusal: None,
        }
    }

    /// Clone this host for one command invocation and bind HTTP calls to the
    /// invocation's remaining wall-clock budget.
    pub(crate) fn for_invocation(&self, timeout: Duration) -> Self {
        let now = Instant::now();
        Self {
            services: self.services.clone(),
            read_only_config: self.read_only_config.clone(),
            request_deadline: Some(now.checked_add(timeout).unwrap_or(now)),
            size_refusal: self.size_refusal.clone(),
        }
    }

    /// Clone this host and have it note a request it refuses for its size.
    pub(crate) fn noting_size_refusal(&self, refusal: &RequestSizeRefusal) -> Self {
        Self {
            size_refusal: Some(refusal.clone()),
            ..self.clone()
        }
    }

    /// The guest asked for a request of `request_bytes`, and the host sends at
    /// most [`MAX_HOST_REQUEST_BYTES`].
    pub(crate) fn note_request_too_large(&self, request_bytes: usize) {
        if let Some(refusal) = &self.size_refusal {
            // A later refusal of the same invocation adds nothing.
            let _ = refusal.0.set(RefusedRequestSize {
                request_bytes: request_bytes as u64,
                limit_bytes: MAX_HOST_REQUEST_BYTES as u64,
            });
        }
    }

    fn remaining_http_timeout(&self, maximum: Duration) -> Result<Duration, String> {
        let Some(deadline) = self.request_deadline else {
            return Ok(maximum);
        };
        let remaining = deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero() {
            return Err("command plugin HTTP deadline exhausted".to_string());
        }
        Ok(remaining.min(maximum))
    }

    /// Service one encoded host request and return the encoded response.
    ///
    /// This is the whole service layer as a pure byte exchange. A component
    /// guest returns `list<u8>` by value, so `scryer:host/services@1.0.0`'s
    /// `host-call` binds straight to this — there is no response-handle
    /// bookkeeping left, because the raw pointer ABI that needed it is gone.
    ///
    /// A payload in the request stays in the buffer the guest call arrived in,
    /// and the response is encoded once at its exact size.
    pub(crate) fn call_bytes(&self, encoded_request: Vec<u8>) -> Result<Vec<u8>, CommandHostError> {
        if encoded_request.len() > MAX_HOST_REQUEST_BYTES {
            self.note_request_too_large(encoded_request.len());
            return Err(CommandHostError::InvalidRequest(format!(
                "encoded host request exceeds {MAX_HOST_REQUEST_BYTES} bytes"
            )));
        }
        let call = decode_call(&Bytes::from(encoded_request)).map_err(|error| {
            CommandHostError::InvalidRequest(format!("invalid postcard host request: {error}"))
        })?;
        let reply = match call {
            GuestCall::Http(request) => HostReply::Http(self.http_answer(request)),
            GuestCall::ArchiveExtract(request) => {
                HostReply::ArchiveExtract(self.archive_answer(request))
            }
            GuestCall::Plain(request) => HostReply::Plain(self.service_request(request)),
        };
        encode_reply(reply, MAX_RESPONSE_BYTES).map_err(|error| match error {
            EncodeReplyError::TooLarge => CommandHostError::Failed(format!(
                "encoded host response exceeds {MAX_RESPONSE_BYTES} bytes"
            )),
            EncodeReplyError::Encoding(error) => {
                CommandHostError::Failed(format!("failed to encode host response: {error}"))
            }
        })
    }

    fn http_answer(&self, request: GuestHttpRequest) -> PluginResult<GuestHttpResponse> {
        if self.services.is_none() {
            return unsupported();
        }
        self.http_request(request)
            .map_or_else(http_service_error, PluginResult::Ok)
    }

    fn archive_answer(&self, request: GuestArchiveRequest) -> Result<ExtractedReply, PluginError> {
        let services = self.services.as_ref().ok_or_else(unsupported_error)?;
        let format = parse_archive_format(&request.format);
        format
            .and_then(|format| {
                extract_archive(
                    services,
                    ArchiveToExtract {
                        content: request.content,
                        format,
                        filename: request.filename,
                        password: request.password,
                    },
                    &GUEST_REPLY_BOUNDS,
                )
            })
            .and_then(|extraction| {
                let encoding_failed = |error| {
                    ArchiveExtractFailure::new(
                        ArchiveRefusal::Failed,
                        format!("failed to encode the extracted files: {error}"),
                    )
                };
                let reply = ExtractedReply::of(extraction.files.len(), extraction.listed_bytes())
                    .map_err(encoding_failed)?;
                extraction.read_files(reply, |reply, file| {
                    reply.push(&file).map_err(encoding_failed)
                })
            })
            .map_err(ArchiveExtractFailure::into_plugin_error)
    }

    /// Extract an archive the host holds and hold its files. The files fit in
    /// what `payloads` has left, or none of them is held. Blocks.
    pub(crate) fn extract_held(
        &self,
        payloads: &HeldPayloads,
        archive: ArchiveToExtract,
    ) -> Result<Vec<HeldFile>, HeldExtractError> {
        let room = payloads.room().map_err(HeldExtractError::Payload)?;
        let refused = |failure: ArchiveExtractFailure| {
            let error = failure.refusal;
            let message = failure.into_plugin_error().public_message;
            tracing::debug!(target: "scryer_plugins::archive", %message, "extraction of a held archive failed");
            match error {
                ArchiveRefusal::OutputTooLarge => HeldExtractError::Payload(payloads.too_large()),
                refusal => HeldExtractError::Refused(refusal),
            }
        };
        let services = self
            .services
            .as_ref()
            .ok_or(HeldExtractError::Refused(ArchiveRefusal::Unsupported))?;
        let bounds = ExtractionBounds {
            // The archive was within the store's bound when it was held.
            input_bytes: archive.content.len(),
            output_bytes: room,
            files: MAX_ARCHIVE_RESPONSE_FILES,
        };
        let extraction = extract_archive(services, archive, &bounds).map_err(refused)?;
        let mut held = Vec::with_capacity(extraction.files.len());
        let mut not_held = None;
        let outcome = extraction.read_files((), |(), file| {
            let length = file.content.len();
            match payloads.supply(file.content.into()) {
                Ok(content) => {
                    held.push(HeldFile {
                        path: file.relative_path,
                        content,
                        length,
                    });
                    Ok(())
                }
                Err(error) => {
                    not_held = Some(error);
                    Err(ArchiveExtractFailure::new(
                        ArchiveRefusal::OutputTooLarge,
                        "an extracted file could not be held",
                    ))
                }
            }
        });
        match outcome {
            Ok(()) => Ok(held),
            Err(failure) => {
                for file in held {
                    payloads.release(file.content);
                }
                Err(not_held.map_or_else(|| refused(failure), HeldExtractError::Payload))
            }
        }
    }

    /// Service one decoded host request against this host's configured services.
    ///
    /// The `match` is exhaustive on purpose — there is no catch-all arm. Every
    /// `PluginHostRequest` variant the SDK defines now has a service arm, so a
    /// new capability arriving in the SDK fails to compile here rather than
    /// silently reporting `Unsupported` for a service the host may well have.
    /// Fail-closed still holds for the services themselves: an arm whose
    /// service is absent answers `Unsupported` in-band.
    fn service_request(&self, request: PluginHostRequest) -> PluginHostResponse {
        if let PluginHostRequest::ConfigGet(request) = &request
            && let Some(config) = &self.read_only_config
        {
            return PluginHostResponse::ConfigGet(PluginResult::Ok(PluginConfigGetResponse {
                value: config.get(&request.key).cloned(),
            }));
        }
        let Some(services) = &self.services else {
            return unsupported_response(request);
        };
        match request {
            PluginHostRequest::ConfigGet(request) => {
                PluginHostResponse::ConfigGet(PluginResult::Ok(PluginConfigGetResponse {
                    value: services.config.get(&request.key).cloned(),
                }))
            }
            PluginHostRequest::StateGet(request) => {
                let result = services
                    .state
                    .lock()
                    .map_err(|error| error.to_string())
                    .map(|state| PluginStateGetResponse {
                        value: state.values.get(&request.key).cloned(),
                    });
                PluginHostResponse::StateGet(result.map_or_else(service_error, PluginResult::Ok))
            }
            PluginHostRequest::StateSet(request) => {
                let result = services
                    .state
                    .lock()
                    .map_err(|error| error.to_string())
                    .and_then(|mut state| set_state_value(&mut state, request.key, request.value));
                PluginHostResponse::StateSet(result.map_or_else(service_error, |changed| {
                    PluginResult::Ok(PluginStateMutationResponse { changed })
                }))
            }
            PluginHostRequest::StateDelete(request) => {
                let result = services
                    .state
                    .lock()
                    .map_err(|error| error.to_string())
                    .map(|mut state| remove_state_value(&mut state, &request.key));
                PluginHostResponse::StateDelete(result.map_or_else(service_error, |changed| {
                    PluginResult::Ok(PluginStateMutationResponse { changed })
                }))
            }
            // Both carry a payload, so `decode_call` hands them to their own
            // answers and neither reaches this match.
            PluginHostRequest::Http(_) => PluginHostResponse::Http(unsupported()),
            PluginHostRequest::ArchiveExtract(_) => {
                PluginHostResponse::ArchiveExtract(unsupported())
            }
            PluginHostRequest::ReservedHttpBatch(_) => {
                PluginHostResponse::ReservedHttpBatch(unsupported())
            }
            // The socket family. Each arm hands the request straight to the
            // `SocketHost` typed entry points, so the permission check, the
            // handle table, the 64 KiB per-call read/write bounds and the 2 MiB
            // total read bound live in one place. Those bounds sit far below the
            // host-call envelope's own caps, so no second limit is introduced
            // here.
            PluginHostRequest::SocketOpen(request) => PluginHostResponse::SocketOpen(
                socket_result(services.sockets.as_ref().map(|host| host.open(request))),
            ),
            PluginHostRequest::SocketRead(request) => PluginHostResponse::SocketRead(
                socket_result(services.sockets.as_ref().map(|host| host.read(request))),
            ),
            PluginHostRequest::SocketWrite(request) => PluginHostResponse::SocketWrite(
                socket_result(services.sockets.as_ref().map(|host| host.write(request))),
            ),
            PluginHostRequest::SocketStartTls(request) => PluginHostResponse::SocketStartTls(
                socket_result(services.sockets.as_ref().map(|host| host.starttls(request))),
            ),
            PluginHostRequest::SocketClose(request) => PluginHostResponse::SocketClose(
                socket_result(services.sockets.as_ref().map(|host| host.close(request))),
            ),
            PluginHostRequest::ProcessExec(request) => PluginHostResponse::ProcessExec(
                match services.processes.as_ref().map(|host| host.exec(request)) {
                    // No process service on this host at all.
                    None => unsupported(),
                    Some(Ok(result)) => result,
                    // A poisoned host lock is a host fault, not an answer about
                    // the command, so it reports the way every other service
                    // failure in this layer does.
                    Some(Err(message)) => service_error(message),
                },
            ),
        }
    }

    fn http_services(&self) -> Result<&CommandHostServices, HostHttpError> {
        self.services.as_deref().ok_or_else(|| {
            HostHttpError::new(
                HostHttpErrorKind::ForbiddenOrigin,
                "HTTP service is unavailable",
            )
        })
    }

    /// The typed and encoded guest doors share this policy and transport path.
    pub(crate) fn http_request(
        &self,
        request: GuestHttpRequest,
    ) -> Result<GuestHttpResponse, HostHttpError> {
        self.http_services()?;
        let encoded_size = encoded_request_size(&request).map_err(|error| {
            HostHttpError::new(HostHttpErrorKind::InvalidRequest, error.to_string())
        })?;
        if encoded_size > MAX_HOST_REQUEST_BYTES {
            self.note_request_too_large(encoded_size);
            return Err(HostHttpError::new(
                HostHttpErrorKind::RequestTooLarge,
                "HTTP request exceeds the host request envelope limit",
            ));
        }
        self.send_http(
            PluginHttpRequest {
                url: request.url,
                method: request.method,
                headers: request.headers,
            },
            (!request.body.is_empty()).then_some(request.body.into()),
        )
    }

    /// Send one request, under this host's policy and what is left of the
    /// invocation's time. The caller has bounded what the guest supplied.
    ///
    /// The answer belongs to this request: a guest may have several in flight.
    /// `max_response_bytes` can only tighten the plugin's own bound.
    pub(crate) fn exchange(
        &self,
        request: PluginHttpRequest,
        body: Option<HttpBody>,
        max_response_bytes: Option<u64>,
    ) -> Result<PluginHttpResponse, HostHttpError> {
        let services = self.http_services()?;
        let timeout = self
            .remaining_http_timeout(services.timeout)
            .map_err(|message| HostHttpError::new(HostHttpErrorKind::Timeout, message))?;
        services.http.exchange(
            &services.plugin_id,
            request,
            body,
            timeout,
            max_response_bytes,
        )
    }

    /// The largest response body this plugin may receive, whoever holds it.
    pub(crate) fn max_http_response_bytes(&self) -> Result<u64, HostHttpError> {
        Ok(self.http_services()?.http.max_response_bytes())
    }

    /// [`Self::exchange`] for a response that goes to the guest.
    pub(crate) fn send_http(
        &self,
        request: PluginHttpRequest,
        body: Option<HttpBody>,
    ) -> Result<GuestHttpResponse, HostHttpError> {
        let answer = self.exchange(request, body, None)?;
        if answer.body.len() > MAX_RESPONSE_BYTES {
            return Err(HostHttpError::new(
                HostHttpErrorKind::ResponseTooLarge,
                "HTTP response exceeds the host response envelope limit",
            ));
        }
        let response = GuestHttpResponse {
            status: answer.status,
            headers: answer.headers,
            body: answer.body,
        };
        let encoded_size = encoded_response_size(&response)
            .map_err(|error| HostHttpError::new(HostHttpErrorKind::Transport, error.to_string()))?;
        if encoded_size > MAX_RESPONSE_BYTES {
            return Err(HostHttpError::new(
                HostHttpErrorKind::ResponseTooLarge,
                "HTTP response exceeds the host response envelope limit",
            ));
        }
        Ok(response)
    }

    /// Atomically compare-and-swap one plugin-state value, returning whether
    /// the swap happened.
    ///
    /// Deliberately NOT a `PluginHostRequest` variant. The encoded door carries
    /// one request per call, so a CAS expressed there would have to be a
    /// `StateGet` followed by a `StateSet` with the comparison made in the
    /// guest — two host calls with a window between them, which is exactly the
    /// race a compare-and-swap exists to close. The typed
    /// `scryer:runtime/host@1.0.0` binding calls this instead, and the read,
    /// the comparison and the write all happen under the one `state` lock that
    /// `StateGet`, `StateSet` and `StateDelete` already share, against the same
    /// map and the same `MAX_STATE_BYTES` accounting.
    ///
    /// `None` means absent on either side, so this expresses insert-if-absent
    /// and delete-if-unchanged as well as replace.
    ///
    /// A host with no services configured answers `false`: the fail-closed
    /// reading every other service in this layer gives, rather than reporting a
    /// swap that never happened.
    pub(crate) fn state_cas(
        &self,
        key: String,
        expected: Option<Vec<u8>>,
        replacement: Option<Vec<u8>>,
    ) -> bool {
        let Some(services) = &self.services else {
            return false;
        };
        let Ok(mut state) = services.state.lock() else {
            return false;
        };
        if state.values.get(&key).map(Vec::as_slice) != expected.as_deref() {
            return false;
        }
        match replacement {
            Some(value) => set_state_value(&mut state, key, value).is_ok(),
            None => {
                remove_state_value(&mut state, &key);
                true
            }
        }
    }

    /// Read one plugin-state value, for the typed
    /// `scryer:runtime/host@1.0.0` binding.
    ///
    /// The encoded `StateGet` arm reads the same map under the same lock; this
    /// exists so the typed binding does not have to encode a postcard envelope
    /// to answer a `BTreeMap` lookup.
    pub(crate) fn state_get(&self, key: &str) -> Option<Vec<u8>> {
        let services = self.services.as_ref()?;
        let state = services.state.lock().ok()?;
        state.values.get(key).cloned()
    }

    /// One descriptor-bound configuration value, for the typed
    /// `scryer:runtime/host@1.0.0` binding. Same map as the encoded
    /// `ConfigGet` arm.
    pub(crate) fn config_get(&self, key: &str) -> Option<String> {
        if let Some(config) = &self.read_only_config {
            return config.get(key).cloned();
        }
        self.services.as_ref()?.config.get(key).cloned()
    }
}

/// Remove one plugin-state value and re-derive the byte accounting.
///
/// The total is recomputed from the surviving entries rather than subtracted,
/// so a delete can never leave `bytes` above the real footprint and slowly
/// starve a plugin out of its `MAX_STATE_BYTES` budget.
fn remove_state_value(state: &mut CommandState, key: &str) -> bool {
    let changed = state.values.remove(key).is_some();
    state.bytes = state
        .values
        .iter()
        .map(|(key, value)| key.len() + value.len())
        .sum();
    changed
}

fn set_state_value(state: &mut CommandState, key: String, value: Vec<u8>) -> Result<bool, String> {
    let prior = state
        .values
        .get(&key)
        .map_or_default(|value| key.len() + value.len());
    let next = state
        .bytes
        .checked_sub(prior)
        .and_then(|bytes| bytes.checked_add(key.len() + value.len()))
        .ok_or_else(|| "command plugin state byte accounting overflow".to_string())?;
    if next > MAX_STATE_BYTES {
        return Err(format!(
            "command plugin state exceeds {MAX_STATE_BYTES} bytes"
        ));
    }
    state.values.insert(key, value);
    state.bytes = next;
    Ok(true)
}

fn unsupported_error() -> PluginError {
    PluginError {
        code: PluginErrorCode::Unsupported,
        public_message: "this command plugin host service is not configured".to_string(),
        // `PluginError` predates the postcard host ABI and omits `None` fields
        // during serialization. Keep its optional fields present on this ABI.
        debug_message: Some(String::new()),
        retry_after_seconds: Some(0),
        details: None,
    }
}

fn unsupported<T>() -> PluginResult<T> {
    PluginResult::Err(unsupported_error())
}

/// Fold one typed socket call into the host-call response envelope.
///
/// Three outcomes, three different statements to the guest: `None` — this host
/// has no socket service — is the fail-closed `Unsupported` every unconfigured
/// service in this layer gives; a [`SocketError`] is the socket layer's own
/// answer, projected onto `PluginError` by [`socket_plugin_error`] with its
/// original code preserved in `debug_message`; and a poisoned lock is a host
/// fault reported as a temporary service failure.
fn socket_result<T>(outcome: Option<Result<T, SocketCallError>>) -> PluginResult<T> {
    match outcome {
        None => unsupported(),
        Some(Ok(value)) => PluginResult::Ok(value),
        Some(Err(SocketCallError::Socket(error))) => PluginResult::Err(socket_plugin_error(&error)),
        Some(Err(SocketCallError::Poisoned(message))) => service_error(message),
    }
}

fn service_error<T>(message: String) -> PluginResult<T> {
    PluginResult::Err(PluginError {
        code: PluginErrorCode::Temporary,
        public_message: "command plugin host service failed".to_string(),
        debug_message: Some(message),
        retry_after_seconds: Some(0),
        details: None,
    })
}

fn http_service_error<T>(error: HostHttpError) -> PluginResult<T> {
    if error.kind == HostHttpErrorKind::QuotaRefused
        && let Some(reason) = error.reason
    {
        return PluginResult::Err(PluginError {
            code: PluginErrorCode::from(reason),
            public_message: error.to_string(),
            debug_message: None,
            retry_after_seconds: None,
            details: None,
        });
    }
    service_error(error.to_string())
}

/// Why the host-owned archive-extraction service has no files to give.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum ArchiveRefusal {
    /// No installed extractor handles the format, or not this archive of it.
    Unsupported,
    /// The archive is larger than the caller may hand over.
    ArchiveTooLarge,
    /// The files are larger than the caller may receive.
    OutputTooLarge,
    TooManyFiles,
    PasswordRequired,
    PasswordInvalid,
    /// The request or the archive is itself bad.
    Refused,
    /// Anything that may go better on another attempt.
    Failed,
}

/// An [`ArchiveRefusal`] with its explanation. A plugin decides on the code: it
/// tells "install an extractor" (`Unsupported`) from "this artifact is bad"
/// (`Permanent`, including a wrong or missing password), and everything else
/// (`Temporary`).
#[derive(Debug)]
struct ArchiveExtractFailure {
    refusal: ArchiveRefusal,
    message: String,
}

impl ArchiveExtractFailure {
    fn new(refusal: ArchiveRefusal, message: impl Into<String>) -> Self {
        Self {
            refusal,
            message: message.into(),
        }
    }

    fn failed(message: impl Into<String>) -> Self {
        Self::new(ArchiveRefusal::Failed, message)
    }

    fn output_too_large(bounds: &ExtractionBounds) -> Self {
        Self::new(
            ArchiveRefusal::OutputTooLarge,
            format!("archive expands beyond {} bytes", bounds.output_bytes),
        )
    }

    fn from_app_error(error: AppError) -> Self {
        let refusal = match &error {
            AppError::ArchiveExtractionPluginRequired { .. } => ArchiveRefusal::Unsupported,
            AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. } => ArchiveRefusal::Refused,
            _ => ArchiveRefusal::Failed,
        };
        Self::new(refusal, error.to_string())
    }

    fn into_plugin_error(self) -> PluginError {
        let code = match self.refusal {
            ArchiveRefusal::Unsupported => PluginErrorCode::Unsupported,
            ArchiveRefusal::ArchiveTooLarge
            | ArchiveRefusal::OutputTooLarge
            | ArchiveRefusal::TooManyFiles
            | ArchiveRefusal::PasswordRequired
            | ArchiveRefusal::PasswordInvalid
            | ArchiveRefusal::Refused => PluginErrorCode::Permanent,
            ArchiveRefusal::Failed => PluginErrorCode::Temporary,
        };
        let message = scryer_application::redact_archive_diagnostic(&self.message);
        PluginError {
            code,
            public_message: message.clone(),
            debug_message: Some(message),
            retry_after_seconds: Some(0),
            details: None,
        }
    }
}

/// What one extraction may take and give.
struct ExtractionBounds {
    input_bytes: usize,
    output_bytes: usize,
    files: usize,
}

/// The bounds of an extraction whose files go back in one encoded reply.
const GUEST_REPLY_BOUNDS: ExtractionBounds = ExtractionBounds {
    input_bytes: MAX_ARCHIVE_ARTIFACT_BYTES,
    output_bytes: MAX_ARCHIVE_RESPONSE_BYTES,
    files: MAX_ARCHIVE_RESPONSE_FILES,
};

pub(crate) struct ArchiveToExtract {
    pub(crate) content: Bytes,
    pub(crate) format: ArchivePluginFormat,
    pub(crate) filename: Option<String>,
    pub(crate) password: Option<String>,
}

/// An extracted file whose content the host holds.
#[derive(Debug, Eq, PartialEq)]
pub(crate) struct HeldFile {
    pub(crate) path: String,
    pub(crate) content: u32,
    pub(crate) length: usize,
}

/// Why an extraction into held payloads has no files.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HeldExtractError {
    Payload(PayloadError),
    Refused(ArchiveRefusal),
}

fn parse_archive_format(format: &str) -> Result<ArchivePluginFormat, ArchiveExtractFailure> {
    match format.trim().to_ascii_lowercase().as_str() {
        "rar" => Ok(ArchivePluginFormat::Rar),
        "zip" => Ok(ArchivePluginFormat::Zip),
        "7z" => Ok(ArchivePluginFormat::SevenZip),
        "xz" => Ok(ArchivePluginFormat::Xz),
        other => Err(ArchiveExtractFailure::new(
            ArchiveRefusal::Refused,
            format!("'{other}' is not an archive format the host recognizes"),
        )),
    }
}

fn archive_format_name(format: ArchivePluginFormat) -> &'static str {
    match format {
        ArchivePluginFormat::Rar => "rar",
        ArchivePluginFormat::Zip => "zip",
        ArchivePluginFormat::SevenZip => "7z",
        ArchivePluginFormat::Xz => "xz",
    }
}

/// Name the staged archive so extractors that sniff by extension still work,
/// without letting a guest-supplied name escape the workspace.
fn staged_archive_name(filename: Option<&str>, format: ArchivePluginFormat) -> String {
    let extension = archive_format_name(format);
    let candidate = filename
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .and_then(|name| std::path::Path::new(name).file_name())
        .and_then(|name| name.to_str())
        .filter(|name| {
            !name.is_empty()
                && *name != "."
                && *name != ".."
                && !name.contains(|ch: char| ch.is_control())
        });
    match candidate {
        Some(name) if std::path::Path::new(name).extension().is_some() => name.to_string(),
        Some(name) => format!("{name}.{extension}"),
        None => format!("archive.{extension}"),
    }
}

fn extract_archive(
    services: &CommandHostServices,
    request: ArchiveToExtract,
    bounds: &ExtractionBounds,
) -> Result<Extraction, ArchiveExtractFailure> {
    if request.content.len() > bounds.input_bytes {
        return Err(ArchiveExtractFailure::new(
            ArchiveRefusal::ArchiveTooLarge,
            format!("archive artifact exceeds {} bytes", bounds.input_bytes),
        ));
    }
    let format = request.format;
    let selection = services
        .archive_provider
        .as_ref()
        .map(|provider| provider.select_for_format(format))
        .transpose()
        .map_err(ArchiveExtractFailure::from_app_error)?
        .flatten()
        .ok_or_else(|| {
            ArchiveExtractFailure::new(
                ArchiveRefusal::Unsupported,
                format!(
                    "no installed archive extractor plugin handles '{}'",
                    archive_format_name(format)
                ),
            )
        })?;
    let client = selection.client;
    // A captured handle is the normal case; falling back to the ambient one
    // keeps the service working on hosts that build their CommandHost outside a
    // runtime context.
    let runtime = services
        .runtime
        .clone()
        .or_else(|| tokio::runtime::Handle::try_current().ok())
        .ok_or_else(|| {
            ArchiveExtractFailure::failed("archive extraction runtime is unavailable")
        })?;

    // The workspace removes itself when it drops: on every path out of this
    // function including the `?` returns below, and with the extraction.
    let disk = Disk::process();
    let workspace = disk.scratch_dir_blocking("scry-ex-").map_err(|error| {
        ArchiveExtractFailure::failed(format!(
            "failed to create archive extraction workspace: {}",
            error.words()
        ))
    })?;
    let archive_path = workspace
        .path()
        .join(staged_archive_name(request.filename.as_deref(), format));
    disk.write_blocking(
        &archive_path,
        &request.content,
        Replace::Allowed,
        Access::Default,
    )
    .map_err(|error| {
        ArchiveExtractFailure::failed(format!(
            "failed to stage archive artifact: {}",
            error.words()
        ))
    })?;
    // The extractor reads the staged file, so the call's own bytes can go.
    drop(request.content);
    let output_dir = workspace.path().join(STAGED_ARCHIVE_OUTPUT_DIR);
    disk.create_dir_blocking(&output_dir, Parents::Create)
        .map_err(|error| {
            ArchiveExtractFailure::failed(format!(
                "failed to create archive extraction output directory: {}",
                error.words()
            ))
        })?;

    let response = runtime
        .block_on(client.process_with_limits(
            ArchivePluginProcessRequest {
                operation: ArchivePluginOperation::ExtractArchive {
                    archive_path: archive_path.to_string_lossy().into_owned(),
                    output_dir: output_dir.to_string_lossy().into_owned(),
                    format,
                    password: request.password,
                },
            },
            scryer_plugin_sdk::ArchiveExtractionLimits {
                max_input_bytes: bounds.input_bytes as u64,
                max_output_bytes: bounds.output_bytes as u64,
                max_entries: bounds.files as u64,
                max_directories: bounds.files as u64,
                max_scratch_bytes: bounds.output_bytes as u64,
            },
        ))
        .map_err(ArchiveExtractFailure::from_app_error)?;

    match response.status {
        ArchivePluginStatus::Ok => {}
        ArchivePluginStatus::UnsupportedFormat => {
            return Err(ArchiveExtractFailure::new(
                ArchiveRefusal::Unsupported,
                format!(
                    "the installed archive extractor does not support '{}'",
                    archive_format_name(format)
                ),
            ));
        }
        ArchivePluginStatus::PasswordRequired => {
            return Err(ArchiveExtractFailure::new(
                ArchiveRefusal::PasswordRequired,
                "archive requires a password",
            ));
        }
        ArchivePluginStatus::PasswordInvalid => {
            return Err(ArchiveExtractFailure::new(
                ArchiveRefusal::PasswordInvalid,
                "archive password is invalid",
            ));
        }
        ArchivePluginStatus::Failed => {
            return Err(ArchiveExtractFailure::failed(
                response
                    .message
                    .or(response.error_code)
                    .unwrap_or_else(|| "archive extraction failed".to_string()),
            ));
        }
    }

    let files = list_extracted_files(&output_dir, bounds)?;
    Ok(Extraction {
        files,
        output_bytes: bounds.output_bytes,
        _workspace: workspace,
    })
}

/// The files of an extracted archive, still on disk.
#[derive(Debug)]
struct Extraction {
    /// Ordered by path.
    files: Vec<ListedFile>,
    /// What the contents may add up to.
    output_bytes: usize,
    _workspace: ScratchDir,
}

#[derive(Debug)]
struct ListedFile {
    on_disk: std::path::PathBuf,
    relative_path: String,
    length: usize,
}

impl Extraction {
    /// What the listing says the paths and contents take.
    fn listed_bytes(&self) -> usize {
        self.files
            .iter()
            .map(|file| file.relative_path.len().saturating_add(file.length))
            .fold(0, usize::saturating_add)
    }

    /// Hand the files to `take` one at a time.
    fn read_files<S>(
        self,
        state: S,
        take: impl FnMut(S, ExtractedFile) -> Result<S, ArchiveExtractFailure>,
    ) -> Result<S, ArchiveExtractFailure> {
        read_listed_files(self.files, self.output_bytes, state, take)
    }
}

fn read_listed_files<S>(
    files: Vec<ListedFile>,
    output_bytes: usize,
    mut state: S,
    mut take: impl FnMut(S, ExtractedFile) -> Result<S, ArchiveExtractFailure>,
) -> Result<S, ArchiveExtractFailure> {
    let mut left = output_bytes;
    for file in files {
        let content = read_without_following(&file, left).map_err(|error| {
            ArchiveExtractFailure::failed(format!(
                "failed to read extracted file '{}': {error}",
                file.relative_path
            ))
        })?;
        left = left.checked_sub(content.len()).ok_or_else(|| {
            ArchiveExtractFailure::new(
                ArchiveRefusal::OutputTooLarge,
                format!("archive expands beyond {output_bytes} bytes"),
            )
        })?;
        state = take(
            state,
            ExtractedFile {
                relative_path: file.relative_path,
                content,
            },
        )?;
    }
    Ok(state)
}

/// Open and read a regular file, refusing a link at the final component.
///
/// The classification above already rejects links, but the entry can be swapped
/// between the listing and the open; the open itself refuses a planted link or
/// anything that is not a regular file instead of handing the plugin host-side
/// bytes.
///
/// Reads one byte past `limit` at most, which tells the caller it was exceeded.
fn read_without_following(file: &ListedFile, limit: usize) -> std::io::Result<Vec<u8>> {
    use std::io::Read as _;

    let reader =
        Disk::process().open_blocking(&file.on_disk, Open::read().without_following_links())?;
    let mut content = Vec::with_capacity(file.length.min(limit));
    reader
        .take((limit as u64).saturating_add(1))
        .read_to_end(&mut content)?;
    Ok(content)
}

/// List the regular files of the extraction output, within `bounds`.
///
/// The walk stays inside `output_dir` by construction: it only descends into
/// entries whose own metadata says they are directories, and it refuses
/// symlinks outright rather than following them out of the workspace.
fn list_extracted_files(
    output_dir: &std::path::Path,
    bounds: &ExtractionBounds,
) -> Result<Vec<ListedFile>, ArchiveExtractFailure> {
    let mut files = Vec::new();
    let mut total_bytes = 0usize;
    let mut pending = vec![(output_dir.to_path_buf(), String::new())];
    let disk = Disk::process();

    while let Some((dir, prefix)) = pending.pop() {
        let entries = disk.list_blocking(&dir).map_err(|error| {
            ArchiveExtractFailure::failed(format!(
                "failed to read archive extraction output: {}",
                error.words()
            ))
        })?;
        for entry in entries {
            // The listing's kind does not traverse a link, so a link planted by
            // the archive is skipped rather than read, or recursed into, as
            // whatever it points at outside the WASI preopens. A file's length
            // comes from its own reading when the listing did not carry it.
            let reading = match entry.reading {
                PathReading::Known {
                    kind: EntryKind::File,
                    len: None,
                    ..
                } => disk.fresh_blocking(&entry.path),
                listed => listed,
            };
            let PathReading::Known { kind, len, .. } = reading else {
                return Err(ArchiveExtractFailure::failed(format!(
                    "failed to inspect archive extraction output entry: {}",
                    match reading.exists() {
                        Some(false) => "it does not exist",
                        _ => "it could not be inspected",
                    }
                )));
            };
            if kind == EntryKind::Symlink {
                continue;
            }
            let Some(name) = entry.path.file_name() else {
                continue;
            };
            let name = name.to_string_lossy().into_owned();
            let relative_path = if prefix.is_empty() {
                name
            } else {
                format!("{prefix}/{name}")
            };
            if kind == EntryKind::Directory {
                pending.push((entry.path, relative_path));
                continue;
            }
            if kind != EntryKind::File {
                continue;
            }
            if files.len() >= bounds.files {
                return Err(ArchiveExtractFailure::new(
                    ArchiveRefusal::TooManyFiles,
                    format!("archive expands to more than {} files", bounds.files),
                ));
            }
            let length = usize::try_from(len.unwrap_or_default()).unwrap_or(usize::MAX);
            total_bytes = total_bytes.saturating_add(length);
            if total_bytes > bounds.output_bytes {
                return Err(ArchiveExtractFailure::output_too_large(bounds));
            }
            files.push(ListedFile {
                on_disk: entry.path,
                relative_path,
                length,
            });
        }
    }

    files.sort_by(|left, right| left.relative_path.cmp(&right.relative_path));
    Ok(files)
}

fn unsupported_response(request: PluginHostRequest) -> PluginHostResponse {
    match request {
        PluginHostRequest::ConfigGet(_) => PluginHostResponse::ConfigGet(unsupported()),
        PluginHostRequest::StateGet(_) => PluginHostResponse::StateGet(unsupported()),
        PluginHostRequest::StateSet(_) => PluginHostResponse::StateSet(unsupported()),
        PluginHostRequest::StateDelete(_) => PluginHostResponse::StateDelete(unsupported()),
        PluginHostRequest::Http(_) => PluginHostResponse::Http(unsupported()),
        PluginHostRequest::ReservedHttpBatch(_) => {
            PluginHostResponse::ReservedHttpBatch(unsupported())
        }
        PluginHostRequest::SocketOpen(_) => PluginHostResponse::SocketOpen(unsupported()),
        PluginHostRequest::SocketRead(_) => PluginHostResponse::SocketRead(unsupported()),
        PluginHostRequest::SocketWrite(_) => PluginHostResponse::SocketWrite(unsupported()),
        PluginHostRequest::SocketStartTls(_) => PluginHostResponse::SocketStartTls(unsupported()),
        PluginHostRequest::SocketClose(_) => PluginHostResponse::SocketClose(unsupported()),
        PluginHostRequest::ProcessExec(_) => PluginHostResponse::ProcessExec(unsupported()),
        PluginHostRequest::ArchiveExtract(_) => PluginHostResponse::ArchiveExtract(unsupported()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_plugin_sdk::host::PluginArchiveExtractRequest;
    use std::assert_matches;

    /// One call the way a guest makes it: SDK bytes in, SDK bytes out.
    fn serve(host: &CommandHost, request: PluginHostRequest) -> PluginHostResponse {
        let reply = host
            .call_bytes(postcard::to_allocvec(&request).expect("the call encodes"))
            .expect("the call is served");
        postcard::from_bytes(&reply).expect("the reply decodes")
    }

    #[test]
    fn blocking_http_quota_reason_survives_the_plugin_host_abi() {
        let reason =
            scryer_application::error_reasons::indexer_monthly_quota::REQUEST_LIMIT_REACHED;
        let response = http_service_error::<()>(HostHttpError::monthly_quota(
            AppError::validation_refused(reason, "monthly request limit reached"),
        ));
        let PluginResult::Err(error) = response else {
            panic!("a quota refusal must remain an error response");
        };

        assert_eq!(error.code.as_str(), reason);
        assert_eq!(
            error.public_message,
            "validation: monthly request limit reached"
        );
    }

    #[test]
    fn archive_host_errors_redact_password_bearing_names() {
        for name in [
            "member{{synthetic-secret}}.srt",
            "release password=synthetic-secret",
            "release / synthetic-secret",
        ] {
            let error = ArchiveExtractFailure::failed(format!("could not decode {name}"))
                .into_plugin_error();
            assert!(!error.public_message.contains("synthetic-secret"));
            assert!(!error.debug_message.unwrap().contains("synthetic-secret"));
        }
    }

    #[test]
    fn read_only_plugin_settings_do_not_grant_host_services() {
        use scryer_plugin_sdk::host::{PluginConfigGetRequest, PluginStateSetRequest};
        let host = CommandHost::disabled()
            .with_read_only_config(BTreeMap::from([(
                "plugin.settings.synthetic".into(),
                "fixture-value".into(),
            )]))
            .for_invocation(Duration::from_secs(30));
        assert_eq!(
            host.config_get("plugin.settings.synthetic").as_deref(),
            Some("fixture-value")
        );
        assert_eq!(host.config_get("unrelated.secret"), None);
        let request = PluginHostRequest::ConfigGet(PluginConfigGetRequest {
            key: "plugin.settings.synthetic".into(),
        });
        let response: PluginHostResponse = postcard::from_bytes(
            &host
                .call_bytes(postcard::to_allocvec(&request).unwrap())
                .unwrap(),
        )
        .unwrap();
        assert_matches!(
            response, PluginHostResponse::ConfigGet(PluginResult::Ok(value)) if value.value.as_deref() == Some("fixture-value")
        );
        let response = serve(
            &host,
            PluginHostRequest::StateSet(PluginStateSetRequest {
                key: "synthetic".into(),
                value: b"fixture".to_vec(),
            }),
        );
        assert_matches!(
            response, PluginHostResponse::StateSet(PluginResult::Err(error)) if error.code == PluginErrorCode::Unsupported
        );
        assert!(!host.state_cas("synthetic".into(), None, Some(b"fixture".to_vec())));
        assert_eq!(host.state_get("synthetic"), None);
    }

    /// A symlink planted by the archive must not be followed out of the
    /// extraction workspace, neither as a file to read nor as a directory to
    /// descend into.
    #[cfg(unix)]
    #[test]
    fn extraction_output_never_follows_a_planted_symlink() {
        let outside = tempfile::tempdir().expect("secret workspace");
        std::fs::write(outside.path().join("host-secret.txt"), b"host only")
            .expect("write the file the sandbox must not reach");
        let output = tempfile::tempdir().expect("extraction workspace");
        std::fs::write(output.path().join("real.txt"), b"archive content")
            .expect("write the archive's own file");
        std::os::unix::fs::symlink(
            outside.path().join("host-secret.txt"),
            output.path().join("leak.txt"),
        )
        .expect("plant a file symlink");
        std::os::unix::fs::symlink(outside.path(), output.path().join("leak-dir"))
            .expect("plant a directory symlink");

        let response = list_extracted_files(output.path(), &GUEST_REPLY_BOUNDS)
            .and_then(|files| {
                read_listed_files(files, 1024, Vec::new(), |mut read, file| {
                    read.push(file);
                    Ok(read)
                })
            })
            .expect("collecting the extraction output must succeed");
        let names = response
            .iter()
            .map(|file| file.relative_path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            names,
            vec!["real.txt"],
            "only the archive's own file is returned: {names:?}"
        );
        assert!(
            !response.iter().any(|file| file.content == b"host only"),
            "no host bytes escape through the symlink"
        );
    }

    #[test]
    fn invocation_http_budget_uses_only_remaining_time() {
        let host = CommandHost::disabled();
        assert_eq!(
            host.remaining_http_timeout(Duration::from_secs(5))
                .expect("unbound host uses its configured maximum"),
            Duration::from_secs(5)
        );

        let active = host.for_invocation(Duration::from_secs(30));
        let remaining = active
            .remaining_http_timeout(Duration::from_secs(5))
            .expect("active invocation retains a request budget");
        assert!(!remaining.is_zero());
        assert!(remaining <= Duration::from_secs(5));

        let expired = host.for_invocation(Duration::ZERO);
        assert_eq!(
            expired
                .remaining_http_timeout(Duration::from_secs(5))
                .unwrap_err(),
            "command plugin HTTP deadline exhausted"
        );
    }

    #[test]
    fn reserved_batch_slot_is_rejected_without_shifting_later_operations() {
        use scryer_plugin_sdk::host::{
            PluginConfigGetRequest, PluginHttpRequest, PluginProcessExecRequest,
            PluginStateDeleteRequest, PluginStateGetRequest, PluginStateSetRequest,
        };
        use scryer_plugin_sdk::{
            SocketCloseRequest, SocketOpenRequest, SocketReadRequest, SocketStartTlsRequest,
            SocketWriteRequest,
        };
        use serde::Serialize;

        #[derive(Serialize)]
        struct PreReleaseHttpBatchStartRate {
            starts: u32,
            interval_ms: u64,
        }

        #[derive(Serialize)]
        struct PreReleaseHttpBatchRequest {
            requests: Vec<PluginHttpRequest>,
            desired_start_rate: PreReleaseHttpBatchStartRate,
        }

        #[allow(dead_code)]
        #[derive(Serialize)]
        enum PreReleasePluginHostRequest {
            ConfigGet(PluginConfigGetRequest),
            StateGet(PluginStateGetRequest),
            StateSet(PluginStateSetRequest),
            StateDelete(PluginStateDeleteRequest),
            Http(PluginHttpRequest),
            HttpBatch(PreReleaseHttpBatchRequest),
            SocketOpen(SocketOpenRequest),
            SocketRead(SocketReadRequest),
            SocketWrite(SocketWriteRequest),
            SocketStartTls(SocketStartTlsRequest),
            SocketClose(SocketCloseRequest),
            ProcessExec(PluginProcessExecRequest),
        }

        let host = CommandHost::disabled();
        let batch = postcard::to_allocvec(&PreReleasePluginHostRequest::HttpBatch(
            PreReleaseHttpBatchRequest {
                requests: Vec::new(),
                desired_start_rate: PreReleaseHttpBatchStartRate {
                    starts: 1,
                    interval_ms: 1_000,
                },
            },
        ))
        .expect("pre-release batch request serializes");
        let response: PluginHostResponse = postcard::from_bytes(
            &host
                .call_bytes(batch)
                .expect("reserved request receives a response"),
        )
        .expect("reserved response decodes");
        assert_matches!(
            response,
            PluginHostResponse::ReservedHttpBatch(PluginResult::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                ..
            }))
        );

        let legacy_later_operation = postcard::to_allocvec(
            &PreReleasePluginHostRequest::SocketClose(SocketCloseRequest { handle: 1 }),
        )
        .expect("pre-release later request serializes");
        let response: PluginHostResponse = postcard::from_bytes(
            &host
                .call_bytes(legacy_later_operation)
                .expect("pre-release later request receives a response"),
        )
        .expect("later response decodes");
        assert_matches!(
            response,
            PluginHostResponse::SocketClose(PluginResult::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                ..
            }))
        );
    }

    #[test]
    fn disabled_host_returns_typed_unsupported_response() {
        let host = CommandHost::disabled();
        let request = postcard::to_allocvec(&PluginHostRequest::ConfigGet(
            scryer_plugin_sdk::host::PluginConfigGetRequest {
                key: "base_url".to_string(),
            },
        ))
        .unwrap();
        let response: PluginHostResponse =
            postcard::from_bytes(&host.call_bytes(request).unwrap()).unwrap();
        assert_matches!(
            response,
            PluginHostResponse::ConfigGet(PluginResult::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                ..
            }))
        );
    }

    #[test]
    fn typed_http_reports_deadline_and_request_failures_without_parsing_text() {
        let host = CommandHost::with_archive_provider(
            "typed-http".into(),
            BTreeMap::new(),
            vec!["allowed.example".into()],
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(5),
            None,
            None,
        )
        .for_invocation(Duration::ZERO);
        let mut request = GuestHttpRequest {
            url: "https://allowed.example/path".into(),
            method: Some("GET".into()),
            headers: BTreeMap::new(),
            body: Bytes::new(),
        };
        assert_eq!(
            host.http_request(request.clone()).unwrap_err().kind,
            HostHttpErrorKind::Timeout
        );
        request.body = vec![0; MAX_HOST_REQUEST_BYTES + 1].into();
        assert_eq!(
            host.http_request(request).unwrap_err().kind,
            HostHttpErrorKind::RequestTooLarge
        );
        assert_matches!(
            CommandHost::disabled().call_bytes(vec![255]),
            Err(CommandHostError::InvalidRequest(_))
        );
    }

    /// The largest torrent or NZB a contract 1.0 client can send in one
    /// request, for each way clients put one in a body. The framing is that of
    /// a plain add; more fields take their own size off these numbers.
    #[test]
    fn the_request_cap_bounds_the_payload_a_1_0_client_can_send() {
        // (transport, content type, bytes around the payload, base64, largest payload)
        let transports: [(&str, &str, usize, bool, usize); 3] = [
            (
                "multipart",
                "multipart/form-data; boundary=scryer-boundary",
                "--scryer-boundary\r\ncontent-disposition: form-data; name=\"torrents\"; \
                 filename=\"a.torrent\"\r\n\r\n\r\n--scryer-boundary--\r\n"
                    .len(),
                false,
                17_825_564,
            ),
            (
                "base64 in JSON",
                "application/json",
                r#"{"method":"torrent-add","arguments":{"metainfo":""}}"#.len(),
                true,
                13_369_242,
            ),
            (
                "XML-RPC",
                "text/xml",
                "<?xml version=\"1.0\"?><methodCall><methodName>load.raw_start</methodName><params>\
                 <param><value><string></string></value></param><param><value><base64></base64>\
                 </value></param></params></methodCall>"
                    .len(),
                true,
                13_369_140,
            ),
        ];
        let host = CommandHost::disabled();
        for (transport, content_type, framing, base64, largest) in transports {
            let accepted = |raw: usize| {
                let carried = if base64 { raw.div_ceil(3) * 4 } else { raw };
                let request = PluginHostRequest::Http(scryer_plugin_sdk::host::PluginHttpRequest {
                    url: "http://127.0.0.1:8080/api/v2/torrents/add".into(),
                    method: Some("POST".into()),
                    headers: BTreeMap::from([("content-type".into(), content_type.into())]),
                    body: vec![0; framing + carried],
                });
                let encoded = postcard::to_allocvec(&request).expect("the request encodes");
                match host.call_bytes(encoded) {
                    Ok(_) => true,
                    Err(CommandHostError::InvalidRequest(_)) => false,
                    Err(error) => panic!("{transport}: {error}"),
                }
            };
            assert!(accepted(largest), "{transport}: {largest}");
            assert!(!accepted(largest + 1), "{transport}: {largest} + 1");
        }
    }

    #[test]
    fn host_rejects_oversized_encoded_request_before_decoding() {
        let request = vec![0; MAX_HOST_REQUEST_BYTES + 1];
        let error = CommandHost::disabled()
            .call_bytes(request)
            .expect_err("oversized encoded request must be rejected");
        assert_matches!(error, CommandHostError::InvalidRequest(_));
    }

    struct StubArchiveProvider {
        formats: Vec<ArchivePluginFormat>,
        outputs: Vec<(String, Vec<u8>)>,
        status: ArchivePluginStatus,
    }

    struct StubArchiveClient {
        outputs: Vec<(String, Vec<u8>)>,
        status: ArchivePluginStatus,
    }

    #[async_trait::async_trait]
    impl scryer_application::ArchiveExtractorClient for StubArchiveClient {
        async fn process(
            &self,
            request: ArchivePluginProcessRequest,
        ) -> Result<scryer_plugin_sdk::ArchivePluginProcessResponse, AppError> {
            let ArchivePluginOperation::ExtractArchive { output_dir, .. } = &request.operation
            else {
                panic!("host archive extraction must issue an ExtractArchive operation");
            };
            if matches!(self.status, ArchivePluginStatus::Ok) {
                for (relative_path, content) in &self.outputs {
                    let path = std::path::Path::new(output_dir).join(relative_path);
                    if let Some(parent) = path.parent() {
                        std::fs::create_dir_all(parent).unwrap();
                    }
                    std::fs::write(path, content).unwrap();
                }
            }
            Ok(scryer_plugin_sdk::ArchivePluginProcessResponse {
                status: self.status,
                files: Vec::new(),
                replaced_source_paths: Vec::new(),
                processed_recovery_paths: Vec::new(),
                expanded_bytes: None,
                copied_bytes: None,
                staged_bytes: None,
                error_code: None,
                message: None,
            })
        }
    }

    impl ArchiveExtractorPluginProvider for StubArchiveProvider {
        fn client_for_format(
            &self,
            format: ArchivePluginFormat,
        ) -> Option<Arc<dyn scryer_application::ArchiveExtractorClient>> {
            self.formats.contains(&format).then(|| {
                Arc::new(StubArchiveClient {
                    outputs: self.outputs.clone(),
                    status: self.status,
                }) as Arc<dyn scryer_application::ArchiveExtractorClient>
            })
        }

        fn available_provider_types(&self) -> Vec<String> {
            vec!["stub".to_string()]
        }
    }

    fn host_with_stub_provider(provider: StubArchiveProvider) -> CommandHost {
        CommandHost::with_archive_provider(
            "archive-host-test".to_string(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(5),
            None,
            Some(Arc::new(provider)),
        )
    }

    fn archive_request(format: &str) -> PluginHostRequest {
        PluginHostRequest::ArchiveExtract(PluginArchiveExtractRequest {
            content: b"not really an archive".to_vec(),
            format: format.to_string(),
            filename: Some("subs.zip".to_string()),
            password: None,
        })
    }

    #[tokio::test]
    async fn archive_host_service_returns_bounded_extracted_files() {
        let host = host_with_stub_provider(StubArchiveProvider {
            formats: vec![ArchivePluginFormat::Zip],
            outputs: vec![
                ("Show.S01E17.eng.srt".to_string(), b"hello".to_vec()),
                ("nested/Show.S01E17.spa.srt".to_string(), b"hola".to_vec()),
            ],
            status: ArchivePluginStatus::Ok,
        });
        let response = tokio::task::spawn_blocking(move || serve(&host, archive_request("zip")))
            .await
            .expect("archive host task completes");

        let PluginHostResponse::ArchiveExtract(PluginResult::Ok(response)) = response else {
            panic!("archive host service did not return a successful typed response");
        };
        let paths = response
            .files
            .iter()
            .map(|file| file.relative_path.as_str())
            .collect::<Vec<_>>();
        assert_eq!(
            paths,
            vec!["Show.S01E17.eng.srt", "nested/Show.S01E17.spa.srt"]
        );
        assert_eq!(response.files[0].content, b"hello");
        assert_eq!(response.files[1].content, b"hola");
    }

    /// Extract payload 0 with an extractor for zip that answers `status` and
    /// two files of five and four bytes.
    async fn extract_from(
        payloads: &HeldPayloads,
        status: ArchivePluginStatus,
        format: ArchivePluginFormat,
    ) -> Result<Vec<HeldFile>, HeldExtractError> {
        let host = host_with_stub_provider(StubArchiveProvider {
            formats: vec![ArchivePluginFormat::Zip],
            outputs: vec![
                ("nested/b.srt".to_string(), b"hola".to_vec()),
                ("a.srt".to_string(), b"hello".to_vec()),
            ],
            status,
        });
        let payloads = payloads.clone();
        tokio::task::spawn_blocking(move || {
            host.extract_held(
                &payloads,
                ArchiveToExtract {
                    content: payloads.share(0).map_err(HeldExtractError::Payload)?,
                    format,
                    filename: Some("pack.zip".to_string()),
                    password: None,
                },
            )
        })
        .await
        .expect("the extraction finishes")
    }

    #[tokio::test]
    async fn a_held_archive_is_extracted_into_held_files() {
        let payloads = HeldPayloads::open(16);
        payloads
            .supply(Bytes::from_static(b"archive"))
            .expect("fits");
        let files = extract_from(&payloads, ArchivePluginStatus::Ok, ArchivePluginFormat::Zip)
            .await
            .expect("the files");
        assert_eq!(
            files,
            [
                HeldFile {
                    path: "a.srt".to_string(),
                    content: 1,
                    length: 5,
                },
                HeldFile {
                    path: "nested/b.srt".to_string(),
                    content: 2,
                    length: 4,
                },
            ]
        );
        assert_eq!(payloads.take(1).expect("held"), "hello");
        assert_eq!(payloads.take(2).expect("held"), "hola");
        assert_eq!(payloads.take(0).expect("the archive stays"), "archive");
    }

    #[tokio::test]
    async fn a_held_extraction_that_fails_says_why_and_holds_nothing() {
        // Seven bytes of archive leave eight, and the files take nine.
        let payloads = HeldPayloads::open(15);
        payloads
            .supply(Bytes::from_static(b"archive"))
            .expect("fits");
        assert_eq!(
            extract_from(&payloads, ArchivePluginStatus::Ok, ArchivePluginFormat::Zip).await,
            Err(HeldExtractError::Payload(PayloadError::TooLarge {
                limit: 15
            }))
        );
        assert_eq!(payloads.room(), Ok(8), "no file is left behind");

        for (status, format, refusal) in [
            (
                ArchivePluginStatus::Ok,
                ArchivePluginFormat::Rar,
                ArchiveRefusal::Unsupported,
            ),
            (
                ArchivePluginStatus::UnsupportedFormat,
                ArchivePluginFormat::Zip,
                ArchiveRefusal::Unsupported,
            ),
            (
                ArchivePluginStatus::PasswordRequired,
                ArchivePluginFormat::Zip,
                ArchiveRefusal::PasswordRequired,
            ),
            (
                ArchivePluginStatus::PasswordInvalid,
                ArchivePluginFormat::Zip,
                ArchiveRefusal::PasswordInvalid,
            ),
            (
                ArchivePluginStatus::Failed,
                ArchivePluginFormat::Zip,
                ArchiveRefusal::Failed,
            ),
        ] {
            assert_eq!(
                extract_from(&payloads, status, format).await,
                Err(HeldExtractError::Refused(refusal))
            );
        }
        assert_eq!(
            extract_from(
                &HeldPayloads::default(),
                ArchivePluginStatus::Ok,
                ArchivePluginFormat::Zip
            )
            .await,
            Err(HeldExtractError::Payload(PayloadError::NotAvailable))
        );
    }

    #[tokio::test]
    async fn archive_host_service_rejects_an_oversized_artifact() {
        let host = host_with_stub_provider(StubArchiveProvider {
            formats: vec![ArchivePluginFormat::Zip],
            outputs: Vec::new(),
            status: ArchivePluginStatus::Ok,
        });
        let response = tokio::task::spawn_blocking(move || {
            serve(
                &host,
                PluginHostRequest::ArchiveExtract(PluginArchiveExtractRequest {
                    content: vec![0; MAX_ARCHIVE_ARTIFACT_BYTES + 1],
                    format: "zip".to_string(),
                    filename: None,
                    password: None,
                }),
            )
        })
        .await
        .expect("archive host task completes");

        let PluginHostResponse::ArchiveExtract(PluginResult::Err(error)) = response else {
            panic!("oversized archive artifact must be rejected");
        };
        assert_eq!(error.code, PluginErrorCode::Permanent);
        assert!(
            error.public_message.contains("exceeds"),
            "{}",
            error.public_message
        );
    }

    #[tokio::test]
    async fn archive_host_service_reports_unsupported_formats_as_unsupported() {
        let host = host_with_stub_provider(StubArchiveProvider {
            formats: vec![ArchivePluginFormat::Zip],
            outputs: Vec::new(),
            status: ArchivePluginStatus::Ok,
        });
        let response = tokio::task::spawn_blocking(move || serve(&host, archive_request("rar")))
            .await
            .expect("archive host task completes");

        let PluginHostResponse::ArchiveExtract(PluginResult::Err(error)) = response else {
            panic!("an unhandled format must fail");
        };
        assert_eq!(error.code, PluginErrorCode::Unsupported);
    }

    #[tokio::test]
    async fn archive_host_service_surfaces_password_status_permanently() {
        let host = host_with_stub_provider(StubArchiveProvider {
            formats: vec![ArchivePluginFormat::Zip],
            outputs: Vec::new(),
            status: ArchivePluginStatus::PasswordRequired,
        });
        let response = tokio::task::spawn_blocking(move || serve(&host, archive_request("zip")))
            .await
            .expect("archive host task completes");

        let PluginHostResponse::ArchiveExtract(PluginResult::Err(error)) = response else {
            panic!("a password-required archive must fail");
        };
        assert_eq!(error.code, PluginErrorCode::Permanent);
        assert!(
            error.public_message.contains("password"),
            "{}",
            error.public_message
        );
    }

    #[test]
    fn host_without_an_archive_provider_reports_unsupported() {
        let host = CommandHost::with_archive_provider(
            "archive-host-test".to_string(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(5),
            None,
            None,
        );
        let PluginHostResponse::ArchiveExtract(PluginResult::Err(error)) =
            serve(&host, archive_request("zip"))
        else {
            panic!("a host with no extractor installed must fail");
        };
        assert_eq!(error.code, PluginErrorCode::Unsupported);
    }

    #[test]
    fn disabled_host_rejects_archive_extraction() {
        let response = serve(&CommandHost::disabled(), archive_request("xz"));

        assert_matches!(
            response,
            PluginHostResponse::ArchiveExtract(PluginResult::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                ..
            }))
        );
    }

    // ------------------------------------------------------------------
    // Socket and process service arms.
    //
    // These are the arms that carry authority no other family holds, so the
    // assertions are about *parity with the legacy pointer ABI*, not merely
    // about the arms answering: the same denial, the same message, the same
    // handle table.
    // ------------------------------------------------------------------

    use scryer_codec::base64::STANDARD as BASE64;

    use crate::process_host::ProcessHost;
    use crate::socket_host::SocketHost;
    use scryer_plugin_sdk::host::PluginProcessExecRequest;
    use scryer_plugin_sdk::{
        NotificationCapabilities, NotificationDescriptor, PluginDescriptor, ProviderDescriptor,
        SocketCloseRequest, SocketOpenRequest, SocketPermission, SocketReadRequest, SocketTlsMode,
        SocketWriteRequest,
    };
    use std::io::{Read, Write};
    use std::net::TcpListener;

    const SOCKET_PROBE: &[u8] = b"EHLO scryer\r\n";
    const SOCKET_REPLY: &[u8] = b"250 OK\r\n";

    fn notification_descriptor(
        socket_permissions: Vec<SocketPermission>,
        requires_host_process: bool,
    ) -> PluginDescriptor {
        PluginDescriptor {
            settings: Vec::new(),
            id: "socket-host-test".to_string(),
            name: "Socket Host Test".to_string(),
            version: "1.0.0".to_string(),
            sdk_version: scryer_plugin_sdk::SDK_VERSION.to_string(),
            sdk_constraint: scryer_plugin_sdk::current_sdk_constraint(),
            socket_permissions,
            provider: ProviderDescriptor::Notification(NotificationDescriptor {
                provider_type: "socket-host-test".to_string(),
                provider_aliases: Vec::new(),
                config_fields: Vec::new(),
                default_base_url: None,
                allowed_hosts: Vec::new(),
                capabilities: NotificationCapabilities {
                    requires_host_process,
                    ..Default::default()
                },
            }),
        }
    }

    fn loopback_permission(port: u16) -> SocketPermission {
        SocketPermission {
            host_pattern: "127.0.0.1".to_string(),
            ports: vec![port],
            tls_modes: vec![SocketTlsMode::Plain],
        }
    }

    fn echo_listener() -> (u16, std::thread::JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").expect("loopback listener must bind");
        let port = listener
            .local_addr()
            .expect("listener must report its address")
            .port();
        let handle = std::thread::spawn(move || {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut probe = vec![0_u8; SOCKET_PROBE.len()];
            let _ = stream.read_exact(&mut probe);
            let _ = stream.write_all(SOCKET_REPLY);
            let _ = stream.flush();
            // Hold the connection open until the peer closes it, so a read can
            // never race a FIN from this side. The read timeout is a hang guard.
            let _ = stream.set_read_timeout(Some(Duration::from_secs(30)));
            let mut rest = [0_u8; 64];
            while matches!(stream.read(&mut rest), Ok(n) if n > 0) {}
        });
        (port, handle)
    }

    fn notification_host(descriptor: &PluginDescriptor, config_json: Option<&str>) -> CommandHost {
        let config = config_json.map(crate::loader::saved_config);
        CommandHost::for_notification(
            descriptor.id.clone(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(5),
            None,
            None,
            SocketHost::from_descriptor(descriptor, config.as_ref()),
            ProcessHost::from_descriptor(descriptor, config.as_ref()),
        )
    }

    fn open_request(port: u16) -> PluginHostRequest {
        PluginHostRequest::SocketOpen(SocketOpenRequest {
            host: "127.0.0.1".to_string(),
            port,
            tls_mode: SocketTlsMode::Plain,
            connect_timeout_ms: Some(5_000),
            read_timeout_ms: Some(5_000),
            write_timeout_ms: Some(5_000),
        })
    }

    /// The whole socket lifecycle through the one host-call door: open a real
    /// loopback listener, write to it, read its answer back, close.
    #[test]
    fn socket_service_arms_drive_a_real_loopback_connection() {
        let (port, listener) = echo_listener();
        let descriptor = notification_descriptor(vec![loopback_permission(port)], false);
        let host = notification_host(&descriptor, None);

        let PluginHostResponse::SocketOpen(PluginResult::Ok(opened)) =
            serve(&host, open_request(port))
        else {
            panic!("a granted socket must open");
        };

        let PluginHostResponse::SocketWrite(PluginResult::Ok(written)) = serve(
            &host,
            PluginHostRequest::SocketWrite(SocketWriteRequest {
                handle: opened.handle,
                data_base64: BASE64.encode(SOCKET_PROBE),
            }),
        ) else {
            panic!("an open socket must accept a bounded write");
        };
        assert_eq!(written.bytes_written, SOCKET_PROBE.len());

        let PluginHostResponse::SocketRead(PluginResult::Ok(read)) = serve(
            &host,
            PluginHostRequest::SocketRead(SocketReadRequest {
                handle: opened.handle,
                max_bytes: 64,
            }),
        ) else {
            panic!("an open socket must read the listener reply back");
        };
        assert_eq!(read.data_base64, BASE64.encode(SOCKET_REPLY));
        assert!(!read.eof);

        let PluginHostResponse::SocketClose(PluginResult::Ok(closed)) = serve(
            &host,
            PluginHostRequest::SocketClose(SocketCloseRequest {
                handle: opened.handle,
            }),
        ) else {
            panic!("an open socket must close");
        };
        assert!(closed.closed);
        listener.join().ok();
    }

    /// A descriptor with no socket permissions is denied on the host-call door
    /// with the socket layer's own message, and the socket layer's own
    /// `SocketErrorCode` carried through in `debug_message` because
    /// `PluginError` has nowhere else to put it.
    #[test]
    fn a_descriptor_without_socket_permissions_is_denied_with_the_socket_layers_own_message() {
        let descriptor = notification_descriptor(Vec::new(), false);
        let socket_host = SocketHost::from_descriptor(&descriptor, None);
        let host = CommandHost::for_notification(
            descriptor.id.clone(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(5),
            None,
            None,
            socket_host.clone(),
            ProcessHost::disabled(),
        );

        // The typed entry point the door calls, invoked directly, is the
        // reference answer: the door must not reshape it.
        let denial = socket_host
            .open(SocketOpenRequest {
                host: "127.0.0.1".to_string(),
                port: 25,
                tls_mode: scryer_plugin_sdk::SocketTlsMode::Plain,
                connect_timeout_ms: Some(1),
                read_timeout_ms: Some(1),
                write_timeout_ms: Some(1),
            })
            .expect_err("an ungranted socket must be denied");
        let SocketCallError::Socket(denial) = denial else {
            panic!("a permission denial is a socket answer, not a host fault");
        };

        let PluginHostResponse::SocketOpen(PluginResult::Err(error)) =
            serve(&host, open_request(25))
        else {
            panic!("an ungranted socket must be denied");
        };

        assert_eq!(
            error.public_message, denial.message,
            "the host-call door must report the socket layer's own message verbatim",
        );
        assert_eq!(
            error.code,
            PluginErrorCode::Permanent,
            "a permission denial is not an absent capability",
        );
        assert!(
            error
                .debug_message
                .as_deref()
                .is_some_and(|debug| debug.contains("permission_denied")),
            "{:?}",
            error.debug_message,
        );
    }

    /// A denial and an absent service are different answers, and a guest can
    /// tell them apart: `Unsupported` means no host here has sockets at all.
    #[test]
    fn a_host_without_the_socket_service_reports_unsupported() {
        let host = CommandHost::with_archive_provider(
            "no-sockets".to_string(),
            BTreeMap::new(),
            Vec::new(),
            scryer_outbound_http::PluginEgressPolicy::default(),
            Duration::from_secs(5),
            None,
            None,
        );

        for request in [
            open_request(25),
            PluginHostRequest::SocketRead(SocketReadRequest {
                handle: 1,
                max_bytes: 16,
            }),
            PluginHostRequest::SocketWrite(SocketWriteRequest {
                handle: 1,
                data_base64: String::new(),
            }),
            PluginHostRequest::SocketStartTls(scryer_plugin_sdk::SocketStartTlsRequest {
                handle: 1,
                host: "127.0.0.1".to_string(),
            }),
            PluginHostRequest::SocketClose(SocketCloseRequest { handle: 1 }),
        ] {
            let code = match serve(&host, request) {
                PluginHostResponse::SocketOpen(PluginResult::Err(error))
                | PluginHostResponse::SocketRead(PluginResult::Err(error))
                | PluginHostResponse::SocketWrite(PluginResult::Err(error))
                | PluginHostResponse::SocketStartTls(PluginResult::Err(error))
                | PluginHostResponse::SocketClose(PluginResult::Err(error)) => error.code,
                other => panic!("a host with no socket service must refuse: {other:?}"),
            };
            assert_eq!(code, PluginErrorCode::Unsupported);
        }
    }

    #[test]
    fn a_disabled_host_reports_unsupported_for_sockets_and_processes() {
        let host = CommandHost::disabled();

        assert_matches!(
            serve(&host, open_request(25)),
            PluginHostResponse::SocketOpen(PluginResult::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                ..
            }))
        );
        assert_matches!(
            serve(
                &host,
                PluginHostRequest::ProcessExec(PluginProcessExecRequest {
                    command: "/bin/echo".to_string(),
                    args: Vec::new(),
                    env: BTreeMap::new(),
                    cwd: None,
                    stdin: Vec::new(),
                    timeout_ms: None,
                })
            ),
            PluginHostResponse::ProcessExec(PluginResult::Err(PluginError {
                code: PluginErrorCode::Unsupported,
                ..
            }))
        );
    }

    /// STARTTLS is refused for a socket that was not opened in STARTTLS mode,
    /// through the host-call door exactly as through the legacy one — the check
    /// lives in the socket host, not in either transport.
    #[test]
    fn starttls_on_a_plain_socket_is_refused() {
        let (port, listener) = echo_listener();
        let descriptor = notification_descriptor(vec![loopback_permission(port)], false);
        let host = notification_host(&descriptor, None);

        let PluginHostResponse::SocketOpen(PluginResult::Ok(opened)) =
            serve(&host, open_request(port))
        else {
            panic!("a granted socket must open");
        };
        let PluginHostResponse::SocketStartTls(PluginResult::Err(error)) = serve(
            &host,
            PluginHostRequest::SocketStartTls(scryer_plugin_sdk::SocketStartTlsRequest {
                handle: opened.handle,
                host: "127.0.0.1".to_string(),
            }),
        ) else {
            panic!("STARTTLS on a plain-mode socket must be refused");
        };
        assert_eq!(error.code, PluginErrorCode::Permanent);
        drop(listener);
    }

    /// The process arm spawns through the same allowlist the legacy
    /// registration uses, and projects the legacy response onto the SDK shape.
    #[test]
    fn the_process_arm_runs_an_allowlisted_command() {
        let descriptor = notification_descriptor(Vec::new(), true);
        // The test executable is available without assuming an FHS layout or
        // an external utility. Listing a test does not execute it recursively.
        let executable = std::env::current_exe().expect("test executable path");
        let command = executable.to_str().expect("UTF-8 test executable path");
        let config = serde_json::json!({ "path": command }).to_string();
        let host = notification_host(&descriptor, Some(&config));
        let test_name =
            "wasmtime_host::command_host::tests::the_process_arm_runs_an_allowlisted_command";

        let PluginHostResponse::ProcessExec(PluginResult::Ok(response)) = serve(
            &host,
            PluginHostRequest::ProcessExec(PluginProcessExecRequest {
                command: command.to_string(),
                args: vec![
                    "--list".to_string(),
                    "--exact".to_string(),
                    test_name.to_string(),
                ],
                env: BTreeMap::new(),
                cwd: None,
                stdin: Vec::new(),
                timeout_ms: Some(5_000),
            }),
        ) else {
            panic!("an allowlisted command must run");
        };
        assert_eq!(response.exit_code, 0);
        let stdout = String::from_utf8(response.stdout).expect("UTF-8 test listing");
        let expected = format!("{test_name}: test");
        assert!(stdout.lines().any(|line| line == expected), "{stdout}");
        assert!(response.stderr.is_empty());
    }

    /// A command outside the descriptor's allowlist is denied with the legacy
    /// `permission_denied` code carried through, and never spawns.
    #[test]
    fn the_process_arm_denies_a_command_outside_the_allowlist() {
        let descriptor = notification_descriptor(Vec::new(), true);
        let host = notification_host(&descriptor, Some(r#"{"path":"/bin/echo"}"#));

        let PluginHostResponse::ProcessExec(PluginResult::Err(error)) = serve(
            &host,
            PluginHostRequest::ProcessExec(PluginProcessExecRequest {
                command: "/bin/sh".to_string(),
                args: vec!["-c".to_string(), "echo pwned".to_string()],
                env: BTreeMap::new(),
                cwd: None,
                stdin: Vec::new(),
                timeout_ms: Some(5_000),
            }),
        ) else {
            panic!("a command outside the allowlist must be denied");
        };
        assert_eq!(error.code, PluginErrorCode::Permanent);
        assert!(
            error
                .debug_message
                .as_deref()
                .is_some_and(|debug| debug.contains("permission_denied")),
            "{:?}",
            error.debug_message,
        );
    }

    /// A notification plugin that never declared `requires_host_process` — and
    /// every non-first-party one, which the loader hands `ProcessHost::disabled`
    /// — has an empty allowlist, so the arm exists and denies rather than
    /// reporting the service missing.
    #[test]
    fn a_notification_host_without_a_process_allowlist_denies_rather_than_reporting_unsupported() {
        let descriptor = notification_descriptor(Vec::new(), false);
        let host = notification_host(&descriptor, Some(r#"{"path":"/bin/echo"}"#));

        let PluginHostResponse::ProcessExec(PluginResult::Err(error)) = serve(
            &host,
            PluginHostRequest::ProcessExec(PluginProcessExecRequest {
                command: "/bin/echo".to_string(),
                args: Vec::new(),
                env: BTreeMap::new(),
                cwd: None,
                stdin: Vec::new(),
                timeout_ms: Some(5_000),
            }),
        ) else {
            panic!("an empty allowlist must deny");
        };
        assert_eq!(error.code, PluginErrorCode::Permanent);
    }

    /// The socket layer's own read bound survives the trip through the
    /// host-call envelope: a guest asking for more than the per-call maximum is
    /// clamped by the socket host, not by anything this layer adds.
    #[test]
    fn socket_reads_stay_inside_the_socket_layers_own_bounds() {
        let (port, listener) = echo_listener();
        let descriptor = notification_descriptor(vec![loopback_permission(port)], false);
        let host = notification_host(&descriptor, None);

        let PluginHostResponse::SocketOpen(PluginResult::Ok(opened)) =
            serve(&host, open_request(port))
        else {
            panic!("a granted socket must open");
        };
        serve(
            &host,
            PluginHostRequest::SocketWrite(SocketWriteRequest {
                handle: opened.handle,
                data_base64: BASE64.encode(SOCKET_PROBE),
            }),
        );
        let PluginHostResponse::SocketRead(PluginResult::Ok(read)) = serve(
            &host,
            PluginHostRequest::SocketRead(SocketReadRequest {
                handle: opened.handle,
                // Far beyond the socket host's 64 KiB per-call cap.
                max_bytes: MAX_HOST_REQUEST_BYTES,
            }),
        ) else {
            panic!("an oversized max_bytes must be clamped, not refused");
        };
        assert_eq!(
            BASE64
                .decode(read.data_base64.as_bytes())
                .expect("the host encodes its own base64"),
            SOCKET_REPLY,
        );
        // Dropping the host closes the socket, which releases the listener.
        drop(host);
        listener.join().ok();
    }

    #[test]
    fn staged_archive_name_never_escapes_the_workspace() {
        assert_eq!(
            staged_archive_name(Some("../../etc/passwd"), ArchivePluginFormat::Zip),
            "passwd.zip"
        );
        assert_eq!(
            staged_archive_name(Some("/tmp/subs.rar"), ArchivePluginFormat::Rar),
            "subs.rar"
        );
        assert_eq!(
            staged_archive_name(Some(".."), ArchivePluginFormat::Xz),
            "archive.xz"
        );
        assert_eq!(
            staged_archive_name(None, ArchivePluginFormat::SevenZip),
            "archive.7z"
        );
    }
}
