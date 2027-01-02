//! The three calls a waiting transcode worker pairs with.
//!
//! The caller has no session and no key; nothing here reads one. What a call
//! can reach is one entry of the application's short list of waiting workers,
//! and only with the secret that entry was given: it acts as nobody, reads
//! nothing else and grants nothing. An administrator who compared the code
//! decides, over GraphQL. Every call is refused while transcoding is turned
//! off or workers cannot connect to Scryer, starting is metered per address
//! by the shared rate limiter, and bodies are bounded before they are parsed.

use std::net::SocketAddr;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::extract::{ConnectInfo, Path, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, Uri, header};
use axum::response::Response;
use axum::routing::post;
use scryer_application::transcoding::workers::link::{LinkAddress, WebAddress};
use scryer_application::transcoding::workers::pairing::{
    PAIRING_PROTOCOL, PairingBytes, PairingOutcome, PairingPlatform, PairingReason, PairingRequest,
};
use scryer_application::{AppError, AppUseCase};
use scryer_codec::json::Limits;
use serde::{Deserialize, Serialize};
use tokio_util::sync::CancellationToken;

use crate::error_reasons::HttpReason;
use crate::middleware::{LocalTrustContext, request_client_ip, request_host};

pub(crate) const TRANSCODE_PAIRING_PATH: &str = "/api/transcode/pairing";
const REVEAL_PATH: &str = "/api/transcode/pairing/{pairing}/reveal";
const WAIT_PATH: &str = "/api/transcode/pairing/{pairing}/wait";

/// The largest body a call may carry.
const MAX_BODY_BYTES: usize = 4 * 1024;
/// How long a caller has to send its body.
const BODY_TIMEOUT: Duration = Duration::from_secs(10);
/// A flat object of a few fields.
const LIMITS: Limits = Limits::DEFAULT
    .with_max_bytes(MAX_BODY_BYTES)
    .with_max_depth(4)
    .with_max_items(32)
    .with_max_nodes(64);

#[derive(Clone)]
struct PairingRouteState {
    app: AppUseCase,
    shutdown: CancellationToken,
}

pub(crate) fn router(app: AppUseCase, shutdown: CancellationToken) -> Router {
    Router::new()
        .route(TRANSCODE_PAIRING_PATH, post(start))
        .route(REVEAL_PATH, post(reveal))
        .route(WAIT_PATH, post(wait))
        .with_state(PairingRouteState { app, shutdown })
}

/// Whether `path` is one of these calls.
pub(crate) fn is_endpoint(path: &str) -> bool {
    path.strip_prefix(TRANSCODE_PAIRING_PATH)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// What a worker sends to begin. All but `protocol` are optional so that a
/// later version of the exchange is told it is not supported, whatever else
/// it sends.
#[derive(Deserialize)]
struct StartBody {
    protocol: u32,
    name: Option<String>,
    platform: Option<String>,
    version: Option<String>,
    worker_key: Option<String>,
    commitment: Option<String>,
    /// The web address the worker reached Scryer at, base path included, as
    /// workers from 0.2.6 say it. It goes into this worker's own enrolment
    /// and nowhere else.
    web_address: Option<String>,
}

#[derive(Serialize)]
struct StartReply<'a> {
    pairing: &'a str,
    poll: &'a str,
    core_key: String,
    core_nonce: String,
    expires_in_s: u64,
}

#[derive(Deserialize)]
struct RevealBody {
    poll: String,
    worker_nonce: String,
}

#[derive(Serialize)]
struct RevealReply {}

#[derive(Deserialize)]
struct WaitBody {
    poll: String,
}

#[derive(Serialize)]
#[serde(tag = "state", rename_all = "SCREAMING_SNAKE_CASE")]
enum WaitReply<'a> {
    Waiting,
    Approved { enrolment: &'a str },
    Denied,
    Expired,
}

#[derive(Serialize)]
struct Refusal<'a> {
    code: &'static str,
    message: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    retry_after_s: Option<u64>,
}

async fn start(
    State(state): State<PairingRouteState>,
    ConnectInfo(remote_addr): ConnectInfo<SocketAddr>,
    uri: Uri,
    headers: HeaderMap,
    body: Body,
) -> Response {
    // Shown to the administrator; nothing is decided by it.
    let address = request_client_ip(&headers, Some(remote_addr));
    let seen_at = || {
        let request = LocalTrustContext::from_app(&state.app).request_address(
            request_host(&headers, &uri),
            &headers,
            remote_addr,
        );
        state.app.reached_link_address(request.as_ref())
    };
    let started = async {
        let bytes = read_body(body).await?;
        let reached_by = |said: Option<WebAddress>| match said {
            Some(said) => state.app.worker_link_address(said),
            None => seen_at(),
        };
        let request = pairing_request(decode::<StartBody>(&bytes)?, address, reached_by)?;
        state.app.start_transcode_worker_pairing(request).await
    };
    match started.await {
        Ok(started) => reply(
            StatusCode::CREATED,
            &StartReply {
                pairing: &started.id,
                poll: started.poll.expose(),
                core_key: started.core_key.to_hex(),
                core_nonce: started.core_nonce.to_hex(),
                expires_in_s: started.expires_in.as_secs(),
            },
        ),
        Err(error) => refused(&error),
    }
}

async fn reveal(
    State(state): State<PairingRouteState>,
    Path(pairing): Path<String>,
    body: Body,
) -> Response {
    let revealed = async {
        let bytes = read_body(body).await?;
        let body: RevealBody = decode(&bytes)?;
        let nonce = PairingBytes::parse(&body.worker_nonce).ok_or_else(malformed)?;
        state
            .app
            .reveal_transcode_worker_pairing(&pairing, &body.poll, nonce)
            .await
    };
    match revealed.await {
        Ok(()) => reply(StatusCode::OK, &RevealReply {}),
        Err(error) => refused(&error),
    }
}

async fn wait(
    State(state): State<PairingRouteState>,
    Path(pairing): Path<String>,
    body: Body,
) -> Response {
    let waited = async {
        let bytes = read_body(body).await?;
        let body: WaitBody = decode(&bytes)?;
        state
            .app
            .wait_for_transcode_worker_pairing(&pairing, &body.poll, &state.shutdown)
            .await
    };
    match waited.await {
        Ok(outcome) => {
            let body = match &outcome {
                PairingOutcome::Waiting => WaitReply::Waiting,
                PairingOutcome::Approved(enrolment) => WaitReply::Approved {
                    enrolment: enrolment.expose(),
                },
                PairingOutcome::Denied => WaitReply::Denied,
                PairingOutcome::Expired => WaitReply::Expired,
            };
            reply(StatusCode::OK, &body)
        }
        Err(error) => refused(&error),
    }
}

fn malformed() -> AppError {
    PairingReason::Malformed.refusal()
}

async fn read_body(body: Body) -> Result<axum::body::Bytes, AppError> {
    tokio::time::timeout(BODY_TIMEOUT, axum::body::to_bytes(body, MAX_BODY_BYTES))
        .await
        .map_err(|_| malformed())?
        .map_err(|_| malformed())
}

fn decode<'a, T: Deserialize<'a>>(bytes: &'a [u8]) -> Result<T, AppError> {
    scryer_codec::json::from_slice_bounded(bytes, LIMITS).map_err(|_| malformed())
}

fn pairing_request(
    body: StartBody,
    address: Option<std::net::IpAddr>,
    reached_by: impl FnOnce(Option<WebAddress>) -> Option<LinkAddress>,
) -> Result<PairingRequest, AppError> {
    if body.protocol != PAIRING_PROTOCOL {
        return Err(PairingReason::UnsupportedProtocol.refusal());
    }
    let said = body
        .web_address
        .map(|address| address.parse::<WebAddress>())
        .transpose()
        .map_err(|_| malformed())?;
    let bytes = |hex: Option<String>| hex.as_deref().and_then(PairingBytes::parse);
    Ok(PairingRequest {
        protocol: body.protocol,
        name: body.name.ok_or_else(malformed)?,
        platform: body
            .platform
            .as_deref()
            .and_then(PairingPlatform::parse)
            .ok_or_else(malformed)?,
        version: body.version.ok_or_else(malformed)?,
        worker_key: bytes(body.worker_key).ok_or_else(malformed)?,
        commitment: bytes(body.commitment).ok_or_else(malformed)?,
        address,
        reached_by: reached_by(said),
    })
}

fn status(reason: PairingReason) -> StatusCode {
    match reason {
        PairingReason::Disabled | PairingReason::HostRefused => StatusCode::FORBIDDEN,
        PairingReason::Busy | PairingReason::RateLimited => StatusCode::TOO_MANY_REQUESTS,
        PairingReason::NotFound => StatusCode::NOT_FOUND,
        PairingReason::UnsupportedProtocol
        | PairingReason::Malformed
        | PairingReason::CommitmentMismatch
        | PairingReason::AlreadyRegistered => StatusCode::BAD_REQUEST,
    }
}

fn refused(error: &AppError) -> Response {
    if let Some(reason) = PairingReason::of(error) {
        return refusal(reason, None);
    }
    tracing::warn!(%error, "a transcode worker's pairing call failed");
    reply(
        StatusCode::INTERNAL_SERVER_ERROR,
        &Refusal {
            code: HttpReason::TranscodePairingFailed.code(),
            message: "The pairing request could not be handled.",
            retry_after_s: None,
        },
    )
}

fn refusal(reason: PairingReason, retry_after: Option<Duration>) -> Response {
    reply(
        status(reason),
        &Refusal {
            code: reason.code(),
            message: reason.message(),
            // Rounded up: a caller that waits this long is let in.
            retry_after_s: retry_after
                .map(|after| after.as_secs() + u64::from(after.subsec_nanos() > 0)),
        },
    )
}

/// The refusal of a call the shared rate limiter turned away.
pub(crate) fn rate_limited(retry_after: Option<Duration>) -> Response {
    refusal(PairingReason::RateLimited, retry_after)
}

fn reply(status: StatusCode, body: &impl Serialize) -> Response {
    let (status, body) = match scryer_codec::json::to_vec(body) {
        Ok(body) => (status, Body::from(body)),
        // The callers' types always encode; an empty reply names no code.
        Err(error) => {
            tracing::warn!(%error, "a reply to a waiting transcode worker could not be encoded");
            (StatusCode::INTERNAL_SERVER_ERROR, Body::empty())
        }
    };
    let mut response = Response::new(body);
    *response.status_mut() = status;
    let headers = response.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/json"),
    );
    headers.insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
    headers.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    response
}

#[cfg(test)]
mod tests;
