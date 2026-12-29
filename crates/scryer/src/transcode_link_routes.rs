//! The worker link on the web server, the one way in for enrolled workers.
//!
//! A worker opens a WebSocket at [`TRANSCODE_LINK_PATH`] offering
//! [`SUBPROTOCOL`]. The link's bytes then travel as binary messages, in order;
//! where one message ends means nothing. The link crate's [`Carrier`] makes
//! them a stream, and [`TranscodeLink::serve_stream`] serves it.
//!
//! # Access
//!
//! No session, key or cookie is read here. The guard is the link's handshake,
//! run by [`TranscodeLink::serve_stream`] on the first bytes: the worker proves
//! that it holds the key of a registered worker that was not revoked, or an
//! enrolment token not yet used, and is otherwise refused. Being on the local
//! network, or sign-in being turned off, grants nothing. Until the handshake
//! is over, a connection holds one of the few places all handshakes share, for
//! as long as their deadlines allow.
//! The route reaches nothing but the link, counts against the API rate limit,
//! and is an unknown path while the link is closed.

use std::net::SocketAddr;
use std::sync::Arc;
use std::task::{Context, Poll, ready};

use axum::body::Bytes;
use axum::extract::ws::{Message, WebSocket, WebSocketUpgrade};
use axum::extract::{ConnectInfo, FromRequestParts as _, Request, State};
use axum::handler::Handler;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use axum::routing::{any, get};
use axum::{Json, Router};
use futures_util::{SinkExt as _, StreamExt as _};
use scryer_interface_transcode_link::TranscodeLink;
use scryer_interface_transcode_link::link::carrier::{
    Carrier, Ended, Incoming, MAX_MESSAGE, MAX_WRITE_BUFFER, MessageSocket, READ_BUFFER,
    SUBPROTOCOL, WRITE_BUFFER,
};

use crate::error_reasons::HttpReason;
use crate::middleware::{AuthState, rate_limit_http_api};
use crate::ui_assets::ui_fallback;

pub(crate) const TRANSCODE_LINK_PATH: &str = "/transcode-link";

/// Whether `path` is the worker link's.
pub(crate) fn is_endpoint(path: &str) -> bool {
    path == TRANSCODE_LINK_PATH
}

/// The route, with its rate limit. Mounted outside compression, which breaks
/// an upgrade.
pub(crate) fn router(link: Arc<TranscodeLink>, auth_state: AuthState) -> Router {
    Router::new()
        // Guarded by the link's handshake; see the module's own words.
        .route(TRANSCODE_LINK_PATH, any(transcode_link_handler))
        .with_state(link)
        .layer(axum::middleware::from_fn_with_state(
            auth_state,
            rate_limit_http_api,
        ))
}

async fn transcode_link_handler(
    State(link): State<Arc<TranscodeLink>>,
    ConnectInfo(peer): ConnectInfo<SocketAddr>,
    request: Request,
) -> Response {
    if !link.is_open() {
        // The router's own answer to an unknown path, for every method.
        return Handler::call(get(ui_fallback), request, ()).await;
    }
    let (mut parts, _) = request.into_parts();
    let upgrade = match WebSocketUpgrade::from_request_parts(&mut parts, &()).await {
        Ok(upgrade) => upgrade.protocols([SUBPROTOCOL]),
        Err(rejection) => return rejection.into_response(),
    };
    if upgrade.selected_protocol().is_none() {
        return (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({
                "error": format!("This address takes only the {SUBPROTOCOL} WebSocket subprotocol"),
                "reason": HttpReason::TranscodeLinkSubprotocolRequired.code(),
            })),
        )
            .into_response();
    }
    upgrade
        .read_buffer_size(READ_BUFFER)
        .write_buffer_size(WRITE_BUFFER)
        .max_write_buffer_size(MAX_WRITE_BUFFER)
        .max_message_size(MAX_MESSAGE)
        .max_frame_size(MAX_MESSAGE)
        // The task this starts ends with the connection, which the link ends
        // at its deadlines and when Scryer ends.
        .on_upgrade(move |socket| async move {
            link.serve_stream(Carrier::new(LinkMessages(socket)), peer.to_string())
                .await;
        })
}

/// The web server's WebSocket, as the link crate's carrier takes it.
struct LinkMessages(WebSocket);

fn ended(error: axum::Error) -> Ended {
    error.into_inner().into()
}

impl MessageSocket for LinkMessages {
    fn poll_message(&mut self, cx: &mut Context<'_>) -> Poll<Option<Result<Incoming, Ended>>> {
        let message = ready!(self.0.poll_next_unpin(cx));
        Poll::Ready(message.map(|message| match message {
            Ok(Message::Binary(bytes)) => Ok(Incoming::Binary(bytes)),
            Ok(Message::Text(_)) => Ok(Incoming::Text),
            // The library answers a ping itself.
            Ok(Message::Ping(_) | Message::Pong(_)) => Ok(Incoming::Control),
            Ok(Message::Close(_)) => Ok(Incoming::Close),
            Err(error) => Err(ended(error)),
        }))
    }

    fn poll_ready(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Ended>> {
        self.0.poll_ready_unpin(cx).map_err(ended)
    }

    fn start_send(&mut self, bytes: Bytes) -> Result<(), Ended> {
        self.0
            .start_send_unpin(Message::Binary(bytes))
            .map_err(ended)
    }

    fn poll_flush(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Ended>> {
        self.0.poll_flush_unpin(cx).map_err(ended)
    }

    fn poll_close(&mut self, cx: &mut Context<'_>) -> Poll<Result<(), Ended>> {
        self.0.poll_close_unpin(cx).map_err(ended)
    }
}

#[cfg(test)]
mod tests;
