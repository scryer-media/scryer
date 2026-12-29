//! The worker link over the web server's own port.
//!
//! A worker opens a WebSocket at [`TRANSCODE_LINK_PATH`] offering
//! [`SUBPROTOCOL`]. The link's bytes then travel as binary messages, in order;
//! where one message ends means nothing. The stream goes to
//! [`TranscodeLink::serve_stream`], which serves a worker that dialled the
//! link's own port as well.
//!
//! # Access
//!
//! No session, key or cookie is read here. The guard is the link's handshake,
//! run by [`TranscodeLink::serve_stream`] on the first bytes: the worker proves
//! that it holds the key of a registered worker that was not revoked, or an
//! enrolment token not yet used, and is refused with what it would be told on
//! the port. Being on the local network, or sign-in being turned off, grants
//! nothing. Until the handshake is over, a connection holds one of the few
//! places the port's handshakes share, for as long as their deadlines allow.
//! The route reaches nothing but the link, counts against the API rate limit,
//! and is an unknown path while the link is closed.

use std::io;
use std::net::SocketAddr;
use std::pin::Pin;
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
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};

use crate::error_reasons::HttpReason;
use crate::middleware::{AuthState, rate_limit_http_api};
use crate::ui_assets::ui_fallback;

pub(crate) const TRANSCODE_LINK_PATH: &str = "/transcode-link";
pub(crate) const SUBPROTOCOL: &str = "scryer-transcode-link.v1";

/// The largest message, and frame, taken from a worker. The link writes
/// records of 64 KiB; a worker that joins them may send a whole 4 MiB upload
/// chunk with its framing at once.
const MAX_MESSAGE: usize = 8 << 20;
/// What one read from the socket may bring.
const READ_BUFFER: usize = 64 << 10;
/// The largest message sent: one record of the link and its framing.
const MAX_SENT: usize = 128 << 10;
/// The most that waits to be sent: one message, and answers to pings. A
/// worker that pings on without reading fills it and is cut off.
const MAX_WAITING: usize = 2 * MAX_SENT;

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
        // Each message goes to the socket as it is written.
        .write_buffer_size(0)
        .max_write_buffer_size(MAX_WAITING)
        .max_message_size(MAX_MESSAGE)
        .max_frame_size(MAX_MESSAGE)
        // The task this starts ends with the connection, which the link ends
        // at its deadlines and when Scryer ends.
        .on_upgrade(move |socket| async move {
            link.serve_stream(LinkSocket::new(socket), peer.to_string())
                .await;
        })
}

/// A worker's message that is not part of the link's bytes.
#[derive(Debug)]
struct TextMessage;

impl std::fmt::Display for TextMessage {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("a text message on the worker link")
    }
}

impl std::error::Error for TextMessage {}

fn broken(error: axum::Error) -> io::Error {
    io::Error::new(io::ErrorKind::ConnectionAborted, error)
}

/// A WebSocket as the byte stream its binary messages make up.
///
/// It holds at most one received message, and takes the next from the socket
/// only when that one is read, so a slow reader stops the worker through TCP.
/// Written bytes are accepted only once what was written before has gone to
/// the socket, so a slow worker stops the writer the same way.
struct LinkSocket {
    socket: WebSocket,
    /// What is left of the message being read.
    message: Bytes,
    ended: bool,
}

impl LinkSocket {
    fn new(socket: WebSocket) -> Self {
        Self {
            socket,
            message: Bytes::new(),
            ended: false,
        }
    }
}

impl AsyncRead for LinkSocket {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        let this = self.get_mut();
        loop {
            if !this.message.is_empty() {
                let taken = this.message.len().min(buf.remaining());
                buf.put_slice(&this.message.split_to(taken));
                return Poll::Ready(Ok(()));
            }
            if this.ended {
                return Poll::Ready(Ok(()));
            }
            match ready!(this.socket.poll_next_unpin(cx)) {
                Some(Ok(Message::Binary(message))) => this.message = message,
                // The library answers a ping itself.
                Some(Ok(Message::Ping(_) | Message::Pong(_))) => {}
                Some(Ok(Message::Close(_))) | None => this.ended = true,
                Some(Ok(Message::Text(_))) => {
                    this.ended = true;
                    return Poll::Ready(Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        TextMessage,
                    )));
                }
                Some(Err(error)) => {
                    this.ended = true;
                    return Poll::Ready(Err(broken(error)));
                }
            }
        }
    }
}

impl AsyncWrite for LinkSocket {
    fn poll_write(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<io::Result<usize>> {
        let taken = &buf[..buf.len().min(MAX_SENT)];
        if taken.is_empty() {
            return Poll::Ready(Ok(0));
        }
        let socket = &mut self.get_mut().socket;
        ready!(socket.poll_ready_unpin(cx)).map_err(broken)?;
        socket
            .start_send_unpin(Message::Binary(Bytes::copy_from_slice(taken)))
            .map_err(broken)?;
        Poll::Ready(Ok(taken.len()))
    }

    fn poll_flush(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().socket.poll_flush_unpin(cx).map_err(broken)
    }

    fn poll_shutdown(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<io::Result<()>> {
        self.get_mut().socket.poll_close_unpin(cx).map_err(broken)
    }
}

#[cfg(test)]
mod tests;
