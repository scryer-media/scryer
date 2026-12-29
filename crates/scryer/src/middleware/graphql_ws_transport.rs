//! Carries the frames of an axum WebSocket to the GraphQL connection and back.
//!
//! The library's own axum handler runs the connection in a task it owns. Scryer
//! ends a connection on shutdown, revocation and a failed sign-in by dropping
//! it, so it serves the connection itself and only needs the frames converted.

use axum::extract::ws::{CloseFrame, Message, WebSocket};
use futures_util::{SinkExt as _, Stream, StreamExt as _, future, stream::SplitSink};
use graphql_turbo::http::{MessageTransport, WsClosed, WsFrame, WsMessage};

pub(super) fn transport(socket: WebSocket) -> MessageTransport {
    let (sink, messages) = socket.split();
    MessageTransport::new(frames(messages), sink, send)
}

/// A read error means that the client is gone, and ends the stream.
fn frames(
    messages: impl Stream<Item = Result<Message, axum::Error>>,
) -> impl Stream<Item = WsFrame> {
    messages
        .take_while(|message| future::ready(message.is_ok()))
        .filter_map(|message| future::ready(message.ok().map(frame)))
}

/// The server answers a ping and a close frame itself.
fn frame(message: Message) -> WsFrame {
    match message {
        Message::Text(_) | Message::Binary(_) => WsFrame::Message(message.into_data()),
        Message::Ping(_) | Message::Pong(_) | Message::Close(_) => WsFrame::Alive,
    }
}

async fn send(
    mut sink: SplitSink<WebSocket, Message>,
    message: WsMessage,
) -> Result<SplitSink<WebSocket, Message>, WsClosed> {
    let message = to_socket(message)?;
    sink.send(message).await.map_err(|_| WsClosed)?;
    Ok(sink)
}

fn to_socket(message: WsMessage) -> Result<Message, WsClosed> {
    match message {
        WsMessage::Text(text) => Ok(Message::Text(text.into())),
        WsMessage::Close(code, reason) => Ok(Message::Close(Some(CloseFrame {
            code: code.code(),
            reason: reason.into(),
        }))),
        WsMessage::Ping => Ok(Message::Ping(Default::default())),
        WsMessage::Pong(payload) => Ok(Message::Pong(payload)),
        // `MessageTransport` asks for whole messages only.
        WsMessage::Part { .. } => Err(WsClosed),
    }
}

#[cfg(test)]
#[path = "graphql_ws_transport_tests.rs"]
mod tests;
