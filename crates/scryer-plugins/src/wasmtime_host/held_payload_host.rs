//! `scryer:payload/held@1.0.0`: the one interface through which a plugin of any
//! family works on content the host keeps.
//!
//! The payloads are in [`HeldPayloads`]; requests leave through the HTTP path
//! the family already has, so allowed hosts, the assigned proxy, redirects,
//! request accounting and the operation's deadline are applied by the same code
//! as for the family's other `http` function. A store that was not opened
//! answers `not-available` to every call.
//!
//! `scryer:payload/archive@1.0.0` beside it opens a held archive with the
//! extraction service of the family's [`HostServices`].

use std::sync::Arc;

use bytes::Bytes;
use scryer_application::{AppError, AppResult};
use scryer_plugin_sdk::{ArchivePluginFormat, PluginDescriptor};
use wasmtime::component::{Accessor, HasData, Linker};

use super::component_host::ComponentHost;
use super::guest_http;
use super::held_payload::{
    ComposedHead, ComposedHttpError, GuestBodyPart, HeldPayloads, HeldReservation, PayloadError,
};
use super::host_services::{
    ArchiveRefusal, ArchiveToExtract, HeldExtractError, HostServices, MAX_ARCHIVE_RESPONSE_FILES,
    MAX_HOST_REQUEST_BYTES,
};
use crate::plugin_http_host::HostHttpErrorKind;

mod contract {
    wasmtime::component::bindgen!({
        world: "scryer:payload/held-payloads@1.0.0",
        path: "wit/payload-v1.0.0",
        // The functions are synchronous for the guest; `http` is async in the
        // contract itself.
        imports: { default: async },
    });
}

use contract::scryer::payload::{archive, held};

/// How the requests of one family leave the host.
#[derive(Clone)]
pub(crate) enum PayloadEgress {
    Services(HostServices),
    Indexer(ComponentHost),
}

/// A response on the host.
pub(crate) struct HeldAnswer {
    pub(crate) status: u16,
    pub(crate) headers: Vec<(String, String)>,
    pub(crate) body: Bytes,
}

/// What one instance reaches through the interface. Clones share it.
#[derive(Clone)]
pub(crate) struct HeldAccess {
    pub(crate) payloads: HeldPayloads,
    pub(crate) egress: PayloadEgress,
}

pub(crate) trait HoldsPayloads {
    fn held_access(&self) -> HeldAccess;
}

/// The store for one operation that has content: what the host supplies beside
/// at most one HTTP response's worth of the plugin's own. Closed for a plugin
/// that does not declare `host_held_payload`.
pub(crate) fn open_payloads(
    descriptor: &PluginDescriptor,
    host_services: &HostServices,
    supplied_bytes: usize,
) -> AppResult<HeldPayloads> {
    if !descriptor.host_held_payload() {
        return Ok(HeldPayloads::default());
    }
    let own = host_services
        .max_http_response_bytes()
        .map_err(|error| AppError::Repository(error.to_string()))?;
    Ok(HeldPayloads::open(
        usize::try_from(own)
            .unwrap_or(usize::MAX)
            .saturating_add(supplied_bytes),
    ))
}

struct HeldInterface;

impl HasData for HeldInterface {
    type Data<'a> = HeldAccess;
}

pub(crate) fn add_to_linker<T: HoldsPayloads + Send + 'static>(
    linker: &mut Linker<T>,
) -> wasmtime::Result<()> {
    held::add_to_linker::<T, HeldInterface>(linker, |ctx| ctx.held_access())
}

impl PayloadEgress {
    fn max_response_bytes(&self) -> Result<usize, HostHttpErrorKind> {
        match self {
            Self::Services(host) => host
                .max_http_response_bytes()
                .map(|max| usize::try_from(max).unwrap_or(usize::MAX))
                .map_err(|error| error.kind),
            Self::Indexer(host) => Ok(host.max_response_bytes()),
        }
    }

    async fn send(
        &self,
        payloads: &HeldPayloads,
        mut head: ComposedHead,
        parts: Vec<GuestBodyPart>,
        room: &Arc<HeldReservation>,
    ) -> Result<HeldAnswer, ComposedHttpError> {
        let max_response_bytes = room.bytes();
        match self {
            Self::Services(host) => {
                // The request runs on a thread of its own, which goes on
                // receiving when the guest gives the request up.
                let receiving = Arc::clone(room);
                guest_http::dispatch_composed_http_request(
                    host,
                    payloads,
                    head,
                    parts,
                    move |host, request, body| {
                        let answer = host.exchange(request, body, Some(max_response_bytes as u64));
                        drop(receiving);
                        answer
                    },
                )
                .await
                .map(|response| HeldAnswer {
                    status: response.status,
                    headers: response.headers.into_iter().collect(),
                    body: response.body,
                })
            }
            Self::Indexer(host) => {
                let body = head.compose_body(payloads, parts)?;
                host.http_held(head, body, max_response_bytes)
                    .await
                    .map_err(ComposedHttpError::Transport)
            }
        }
    }
}

impl HeldAccess {
    /// Send one request and hold its answer.
    async fn exchange(
        &self,
        request: held::HttpRequest,
    ) -> Result<held::HttpResponse, held::HttpError> {
        // Refused before anything is sent when the answer has no place to go.
        self.payloads
            .room()
            .map_err(|error| held::HttpError::Payload(payload_error(error)))?;
        let wanted = self
            .egress
            .max_response_bytes()
            .map_err(|kind| transport_error(kind, 0))?
            .min(
                request
                    .max_response_bytes
                    .and_then(|max| usize::try_from(max).ok())
                    .unwrap_or(usize::MAX),
            );
        // A guest may have several requests in flight. Each takes its room
        // before it is sent, so their answers fit together.
        let room = Arc::new(
            self.payloads
                .reserve(wanted)
                .await
                .map_err(|error| held::HttpError::Payload(payload_error(error)))?,
        );
        let limit = room.bytes();
        let parts = request
            .body
            .into_iter()
            .map(|part| match part {
                held::Part::Bytes(bytes) => GuestBodyPart::Bytes(bytes),
                held::Part::Payload(id) => GuestBodyPart::Payload(id),
                held::Part::PayloadBase64(id) => GuestBodyPart::PayloadBase64(id),
            })
            .collect();
        let head = ComposedHead {
            method: request.method,
            url: request.url,
            headers: request
                .headers
                .into_iter()
                .map(|header| (header.name, header.value))
                .collect(),
        };
        let answer = self
            .egress
            .send(&self.payloads, head, parts, &room)
            .await
            .map_err(|error| match error {
                ComposedHttpError::Payload(error) => held::HttpError::Payload(payload_error(error)),
                ComposedHttpError::RepeatedPayload => held::HttpError::RepeatedPayload,
                ComposedHttpError::PartsTooLarge { supplied_bytes } => {
                    held::HttpError::RequestTooLarge(held::SizeRefusal {
                        size: supplied_bytes as u64,
                        limit: MAX_HOST_REQUEST_BYTES as u64,
                    })
                }
                ComposedHttpError::Transport(kind) => transport_error(kind, limit),
            })?;
        let length = answer.body.len() as u64;
        let body = room
            .hold(answer.body)
            .map_err(|error| held::HttpError::Payload(payload_error(error)))?;
        Ok(held::HttpResponse {
            status: answer.status,
            headers: answer
                .headers
                .into_iter()
                .map(|(name, value)| held::Header { name, value })
                .collect(),
            body,
            length,
        })
    }
}

fn payload_error(error: PayloadError) -> held::PayloadError {
    match error {
        PayloadError::NotAvailable => held::PayloadError::NotAvailable,
        PayloadError::UnknownPayload => held::PayloadError::UnknownPayload,
        PayloadError::ReadOnly => held::PayloadError::ReadOnly,
        PayloadError::TooLarge { limit } => held::PayloadError::TooLarge(limit as u64),
        PayloadError::TooMany => held::PayloadError::TooMany,
    }
}

/// `limit` is what the response was allowed to be.
fn transport_error(kind: HostHttpErrorKind, limit: usize) -> held::HttpError {
    match kind {
        HostHttpErrorKind::ForbiddenOrigin => held::HttpError::ForbiddenOrigin,
        // The size of a request is judged where its body is put together.
        HostHttpErrorKind::InvalidRequest | HostHttpErrorKind::RequestTooLarge => {
            held::HttpError::InvalidRequest
        }
        HostHttpErrorKind::RouteUnavailable => held::HttpError::RouteUnavailable,
        HostHttpErrorKind::RedirectFailed => held::HttpError::RedirectFailed,
        HostHttpErrorKind::Timeout => held::HttpError::Timeout,
        HostHttpErrorKind::ResponseTooLarge => held::HttpError::ResponseTooLarge(limit as u64),
        HostHttpErrorKind::QuotaRefused => held::HttpError::QuotaRefused,
        HostHttpErrorKind::Cancelled => held::HttpError::Cancelled,
        HostHttpErrorKind::Capacity => held::HttpError::Capacity,
        HostHttpErrorKind::Transport => held::HttpError::Transport,
    }
}

impl held::Host for HeldAccess {
    async fn length(&mut self, payload: u32) -> Result<u64, held::PayloadError> {
        self.payloads
            .length(payload)
            .map(|length| length as u64)
            .map_err(payload_error)
    }

    async fn read(
        &mut self,
        payload: u32,
        offset: u64,
        length: u32,
    ) -> Result<Vec<u8>, held::PayloadError> {
        self.payloads
            .read(payload, offset, length)
            .map_err(payload_error)
    }

    async fn create(&mut self) -> Result<u32, held::PayloadError> {
        self.payloads.create().map_err(payload_error)
    }

    async fn append(&mut self, payload: u32, bytes: Vec<u8>) -> Result<(), held::PayloadError> {
        self.payloads.append(payload, &bytes).map_err(payload_error)
    }

    async fn release(&mut self, payload: u32) {
        self.payloads.release(payload);
    }
}

impl<T: Send + 'static> held::HostWithStore<T> for HeldInterface {
    async fn http(
        accessor: &Accessor<T, Self>,
        request: held::HttpRequest,
    ) -> Result<held::HttpResponse, held::HttpError> {
        let access = accessor.with(|mut access| access.get());
        access.exchange(request).await
    }
}

/// What one instance reaches through `scryer:payload/archive`.
#[derive(Clone)]
pub(crate) struct ArchiveAccess {
    pub(crate) payloads: HeldPayloads,
    pub(crate) host_services: HostServices,
}

pub(crate) trait ExtractsArchives {
    fn archive_access(&self) -> ArchiveAccess;
}

struct ArchiveInterface;

impl HasData for ArchiveInterface {
    type Data<'a> = ArchiveAccess;
}

pub(crate) fn add_archive_to_linker<T: ExtractsArchives + Send + 'static>(
    linker: &mut Linker<T>,
) -> wasmtime::Result<()> {
    archive::add_to_linker::<T, ArchiveInterface>(linker, |ctx| ctx.archive_access())
}

impl ArchiveAccess {
    async fn extract(
        self,
        request: archive::ExtractRequest,
    ) -> Result<Vec<archive::ExtractedFile>, archive::ExtractError> {
        let content = self
            .payloads
            .share(request.archive)
            .map_err(|error| archive::ExtractError::Payload(payload_error(error)))?;
        let to_extract = ArchiveToExtract {
            content,
            format: match request.format {
                archive::Format::Rar => ArchivePluginFormat::Rar,
                archive::Format::Zip => ArchivePluginFormat::Zip,
                archive::Format::SevenZip => ArchivePluginFormat::SevenZip,
                archive::Format::Xz => ArchivePluginFormat::Xz,
            },
            filename: request.filename,
            password: request.password,
        };
        // Staging, the extractor and the listing all block.
        tokio::task::spawn_blocking(move || {
            self.host_services.extract_held(&self.payloads, to_extract)
        })
        .await
        .map_err(|_| archive::ExtractError::Failed)?
        .map(|files| {
            files
                .into_iter()
                .map(|file| archive::ExtractedFile {
                    path: file.path,
                    content: file.content,
                    length: file.length as u64,
                })
                .collect()
        })
        .map_err(|error| match error {
            HeldExtractError::Payload(error) => {
                archive::ExtractError::Payload(payload_error(error))
            }
            HeldExtractError::Refused(refusal) => match refusal {
                ArchiveRefusal::Unsupported => archive::ExtractError::Unsupported,
                ArchiveRefusal::TooManyFiles => {
                    archive::ExtractError::TooManyFiles(MAX_ARCHIVE_RESPONSE_FILES as u32)
                }
                ArchiveRefusal::PasswordRequired => archive::ExtractError::PasswordRequired,
                ArchiveRefusal::PasswordInvalid => archive::ExtractError::PasswordInvalid,
                ArchiveRefusal::ArchiveTooLarge
                | ArchiveRefusal::OutputTooLarge
                | ArchiveRefusal::Refused => archive::ExtractError::Refused,
                ArchiveRefusal::Failed => archive::ExtractError::Failed,
            },
        })
    }
}

impl archive::Host for ArchiveAccess {}

impl<T: Send + 'static> archive::HostWithStore<T> for ArchiveInterface {
    async fn extract(
        accessor: &Accessor<T, Self>,
        request: archive::ExtractRequest,
    ) -> Result<Vec<archive::ExtractedFile>, archive::ExtractError> {
        let access = accessor.with(|mut access| access.get());
        access.extract(request).await
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::time::Duration;

    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    use super::*;

    /// Two answers that each fit alone and not together: the second request
    /// is only allowed what the first one left.
    #[tokio::test(flavor = "multi_thread")]
    async fn requests_in_flight_together_share_the_room_that_is_left() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(vec![7; 60]))
            .mount(&server)
            .await;
        let access = HeldAccess {
            payloads: HeldPayloads::open(100),
            egress: PayloadEgress::Services(HostServices::with_archive_provider(
                "fixture".to_string(),
                BTreeMap::new(),
                vec!["127.0.0.1".to_string()],
                scryer_outbound_http::PluginEgressPolicy::default(),
                Duration::from_mins(5),
                None,
                None,
            )),
        };
        let get = || held::HttpRequest {
            method: "GET".to_string(),
            url: server.uri(),
            headers: Vec::new(),
            body: Vec::new(),
            max_response_bytes: Some(90),
        };
        let (first, second) = tokio::time::timeout(Duration::from_mins(5), async {
            tokio::join!(access.exchange(get()), access.exchange(get()))
        })
        .await
        .expect("both requests end");
        assert_eq!(first.expect("the first answer fits").length, 60);
        assert!(
            matches!(second, Err(held::HttpError::ResponseTooLarge(40))),
            "{second:?}"
        );
    }
}
