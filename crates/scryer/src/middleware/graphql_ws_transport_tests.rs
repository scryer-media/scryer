use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use axum::Router;
use axum::http::{HeaderValue, StatusCode, header};
use axum::routing::get;
use futures_util::{SinkExt as _, StreamExt as _};
use scryer_infrastructure_acquisition::tokio_tungstenite as ws;
use scryer_interface::context::AuthRuntimeStateHandle;
use tokio::net::{TcpListener, TcpStream};
use ws::tungstenite::{self, Message, client::IntoClientRequest as _};

use crate::middleware::integration_test_common::TestContext;
use crate::middleware::{
    AuthState, AuthlessWebClientProofState, WebSocketOriginPolicy, graphql_ws_handler,
};
use crate::rate_limit::ScryerRateLimiter;

/// Only a failure bound: every wait below is for something the server sends.
const BOUND: Duration = Duration::from_mins(1);

type Client = ws::WebSocketStream<TcpStream>;

struct Rig {
    _context: TestContext,
    auth_runtime: AuthRuntimeStateHandle,
    address: SocketAddr,
    serving: tokio::task::JoinHandle<()>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

async fn rig() -> Rig {
    let context = TestContext::new().await;
    let auth_runtime =
        AuthRuntimeStateHandle::new(crate::middleware::tests::auth_enabled_snapshot());
    let router = Router::new()
        .route("/graphql/ws", get(graphql_ws_handler))
        .with_state(AuthState {
            app: context.app.clone(),
            schema: context.schema.clone(),
            auth_runtime: auth_runtime.clone(),
            rate_limiter: ScryerRateLimiter::from_env(Default::default()),
            ws_origin_policy: WebSocketOriginPolicy::default(),
            list_account_origin_policy: Default::default(),
            authless_web_client_proof: AuthlessWebClientProofState::new(),
        });
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind");
    let address = listener.local_addr().expect("address");
    let serving = tokio::spawn(async move {
        axum::serve(
            listener,
            router.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .expect("serve");
    });
    Rig {
        _context: context,
        auth_runtime,
        address,
        serving,
    }
}

impl Rig {
    async fn dial(
        &self,
        protocols: Option<&'static str>,
    ) -> Result<(Client, tungstenite::handshake::client::Response), tungstenite::Error> {
        let mut request = format!("ws://{}/graphql/ws", self.address)
            .into_client_request()
            .expect("request");
        if let Some(protocols) = protocols {
            request.headers_mut().insert(
                header::SEC_WEBSOCKET_PROTOCOL,
                HeaderValue::from_static(protocols),
            );
        }
        let stream = TcpStream::connect(self.address).await.expect("connect");
        tokio::time::timeout(BOUND, ws::client_async(request, stream))
            .await
            .expect("answered in time")
    }
}

async fn receive(client: &mut Client) -> Option<Message> {
    tokio::time::timeout(BOUND, client.next())
        .await
        .expect("answered in time")
        .and_then(Result::ok)
}

async fn receive_json(client: &mut Client) -> serde_json::Value {
    let message = receive(client).await.expect("the connection is open");
    serde_json::from_str(message.to_text().expect("text")).expect("JSON")
}

async fn send_json(client: &mut Client, message: serde_json::Value) {
    client
        .send(Message::text(message.to_string()))
        .await
        .expect("sent");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_upgrade_without_a_graphql_protocol_is_refused() {
    let rig = rig().await;
    for protocols in [None, Some("another.v1")] {
        match rig.dial(protocols).await {
            Err(tungstenite::Error::Http(response)) => {
                assert_eq!(response.status(), StatusCode::BAD_REQUEST, "{protocols:?}");
            }
            Err(error) => panic!("{protocols:?}: {error}"),
            Ok(_) => panic!("{protocols:?} upgraded"),
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_operation_runs_and_a_moved_auth_epoch_ends_the_connection() {
    let rig = rig().await;
    let (mut client, response) = rig
        .dial(Some("graphql-ws, graphql-transport-ws"))
        .await
        .expect("the route upgrades");
    assert_eq!(
        response.headers()[header::SEC_WEBSOCKET_PROTOCOL],
        "graphql-transport-ws"
    );

    send_json(
        &mut client,
        serde_json::json!({ "type": "connection_init" }),
    )
    .await;
    assert_eq!(receive_json(&mut client).await["type"], "connection_ack");

    send_json(
        &mut client,
        serde_json::json!({
            "id": "1",
            "type": "subscribe",
            "payload": { "query": "{ __typename }" },
        }),
    )
    .await;
    let next = receive_json(&mut client).await;
    assert_eq!(next["type"], "next", "{next}");
    assert_eq!(next["id"], "1", "{next}");
    assert!(next["payload"]["data"]["__typename"].is_string(), "{next}");
    let complete = receive_json(&mut client).await;
    assert_eq!(complete["type"], "complete", "{complete}");

    send_json(&mut client, serde_json::json!({ "type": "ping" })).await;
    assert_eq!(receive_json(&mut client).await["type"], "pong");

    rig.auth_runtime.invalidate_connections();
    // The socket ends without a close code, so the client connects again.
    assert!(receive(&mut client).await.is_none());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_message_the_protocol_does_not_know_closes_the_connection_with_its_code() {
    let rig = rig().await;
    let (mut client, _) = rig
        .dial(Some("graphql-transport-ws"))
        .await
        .expect("the route upgrades");
    client.send(Message::text("not JSON")).await.expect("sent");
    let Some(Message::Close(Some(close))) = receive(&mut client).await else {
        panic!("the connection is closed with a code");
    };
    assert_eq!(u16::from(close.code), 4400);
}
