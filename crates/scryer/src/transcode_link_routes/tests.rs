use std::net::Ipv4Addr;
use std::time::Duration;

use axum::body::Body;
use axum::extract::connect_info::MockConnectInfo;
use axum::http::{Method, Request, header};
use scryer_application::transcoding::workers::{TranscodeWorkerConnections, WorkerStatus};
use scryer_domain::User;
use scryer_infrastructure_acquisition::tokio_tungstenite as ws;
use scryer_interface::context::{AuthRuntimeStateHandle, AuthRuntimeStateSnapshot};
use scryer_interface_transcode_link::link::accept::ServeLimits;
use scryer_interface_transcode_link::link::api::Route;
use scryer_interface_transcode_link::link::checkin::Heartbeat;
use scryer_interface_transcode_link::link::handshake::CorePin;
use scryer_interface_transcode_link::link::{ErrorKind, Identity};
use scryer_interface_transcode_link::{LinkAddress, LinkConfig, LinkStart, LinkStartError};
use tokio::io::DuplexStream;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::mpsc;
use tokio_util::io::{CopyToBytes, SinkWriter, StreamReader};
use tower::ServiceExt as _;
use ws::WebSocketStream;
use ws::tungstenite;

use super::*;
use crate::base_path::{BasePath, mount_router};
use crate::middleware::integration_test_common as common;
use crate::middleware::{
    AuthlessAccessAllowlist, AuthlessAccessGuardState, AuthlessAccessPolicy,
    AuthlessWebClientProofState, WebSocketOriginPolicy, enforce_authless_access_guard,
};
use crate::rate_limit::ScryerRateLimiter;

#[path = "../../tests/transcode_link/synthetic_worker.rs"]
mod synthetic_worker;

use synthetic_worker::{BOUND, Connected, call, check_in, connect_over, status};

/// An address outside every local network.
const FAR: Ipv4Addr = Ipv4Addr::new(8, 8, 8, 8);
/// Far past any wait of a test, so that no deadline explains what it sees.
const NEVER: Duration = Duration::from_secs(60 * 60);

type Client = WebSocketStream<DuplexStream>;

/// Hands the web server streams made in memory.
struct Streams(mpsc::Receiver<DuplexStream>);

impl axum::serve::Listener for Streams {
    type Io = DuplexStream;
    type Addr = ();

    async fn accept(&mut self) -> (DuplexStream, ()) {
        match self.0.recv().await {
            Some(stream) => (stream, ()),
            None => std::future::pending().await,
        }
    }

    fn local_addr(&self) -> io::Result<()> {
        Ok(())
    }
}

struct Rig {
    context: common::TestContext,
    router: Router,
    dial: mpsc::Sender<DuplexStream>,
    serving: tokio::task::JoinHandle<()>,
}

impl Drop for Rig {
    fn drop(&mut self) {
        self.serving.abort();
    }
}

fn sign_in(on: bool) -> AuthRuntimeStateSnapshot {
    AuthRuntimeStateSnapshot {
        form_login_enabled: on,
        skip_login_for_local_ips: false,
        effective_form_login_enabled: on,
        webauthn_configured: false,
        passkey_enabled: false,
        env_override_active: false,
        env_override_description: None,
        epoch: 1,
    }
}

/// The route beside an unknown path's answer, behind the guard for a Scryer
/// without sign-in, as main mounts them. Every client comes from `from`. The
/// link is closed.
async fn rig(from: Ipv4Addr, base_path: &str) -> Rig {
    let context = common::TestContext::new().await;
    let auth_runtime = AuthRuntimeStateHandle::new(sign_in(false));
    let state = AuthState {
        app: context.app.clone(),
        schema: context.schema.clone(),
        auth_runtime: auth_runtime.clone(),
        rate_limiter: ScryerRateLimiter::for_api_test(100),
        ws_origin_policy: WebSocketOriginPolicy::default(),
        list_account_origin_policy: Default::default(),
        authless_web_client_proof: AuthlessWebClientProofState::new(),
    };
    let guard = AuthlessAccessGuardState {
        auth_runtime,
        policy: AuthlessAccessPolicy {
            allow_unauthenticated_public_access: false,
        },
        allowlist: AuthlessAccessAllowlist::default(),
        local_trust: Default::default(),
        transcode_link: context.transcode_link.clone(),
    };
    let router = router(context.transcode_link.clone(), state)
        .merge(Router::new().fallback(get(ui_fallback)))
        .layer(axum::middleware::from_fn_with_state(
            guard,
            enforce_authless_access_guard,
        ))
        .layer(MockConnectInfo(SocketAddr::from((from, 3000))));
    let router = mount_router(router, &BasePath::from_raw(Some(base_path)));
    let (dial, streams) = mpsc::channel(8);
    let served = router.clone();
    let serving = tokio::spawn(async move {
        let _ = axum::serve(Streams(streams), served).await;
    });
    Rig {
        context,
        router,
        dial,
        serving,
    }
}

/// Limits no test reaches.
fn patient() -> ServeLimits {
    ServeLimits {
        handshake: NEVER,
        handshake_frame: NEVER,
        ..ServeLimits::default()
    }
}

fn websocket_request(path: &str, protocol: Option<&str>) -> Request<()> {
    let mut request = Request::builder()
        .uri(format!("ws://scryer.example{path}"))
        .header(header::HOST, "scryer.example")
        .header(header::CONNECTION, "Upgrade")
        .header(header::UPGRADE, "websocket")
        .header(header::SEC_WEBSOCKET_VERSION, "13")
        .header(
            header::SEC_WEBSOCKET_KEY,
            tungstenite::handshake::client::generate_key(),
        );
    if let Some(protocol) = protocol {
        request = request.header(header::SEC_WEBSOCKET_PROTOCOL, protocol);
    }
    request.body(()).expect("request")
}

impl Rig {
    /// Open the link, with its own port on this computer.
    async fn open(&self, limits: ServeLimits) -> SocketAddr {
        let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
            .await
            .expect("bind");
        let address = listener.local_addr().expect("address");
        let serving = self
            .context
            .transcode_link
            .start_on(
                self.context.app.clone(),
                listener,
                LinkAddress::RequestHost,
                limits,
            )
            .await
            .expect("the link listens");
        tokio::spawn(serving);
        address
    }

    async fn dial(
        &self,
        path: &str,
        protocol: Option<&str>,
    ) -> Result<(Client, tungstenite::handshake::client::Response), tungstenite::Error> {
        let (ours, theirs) = tokio::io::duplex(64 << 10);
        self.dial.send(theirs).await.expect("the server runs");
        tokio::time::timeout(
            BOUND,
            ws::client_async(websocket_request(path, protocol), ours),
        )
        .await
        .expect("answered in time")
    }

    async fn upgraded(&self, path: &str) -> Client {
        let (socket, response) = self
            .dial(path, Some(SUBPROTOCOL))
            .await
            .expect("the route upgrades");
        assert_eq!(
            response.headers()[header::SEC_WEBSOCKET_PROTOCOL],
            SUBPROTOCOL
        );
        socket
    }

    /// The status and body of a refused WebSocket request.
    async fn refused(&self, path: &str, protocol: Option<&str>) -> (StatusCode, Vec<u8>) {
        match self.dial(path, protocol).await {
            Err(tungstenite::Error::Http(response)) => (
                response.status(),
                response.body().clone().unwrap_or_default(),
            ),
            Ok(_) => panic!("{path} upgraded"),
            Err(error) => panic!("{path}: {error}"),
        }
    }

    async fn connect(
        &self,
        path: &str,
        me: &Identity,
        token: Option<&str>,
    ) -> Result<Connected, ErrorKind> {
        connect_over(self.stream(path).await, me, &self.pin(), token).await
    }

    /// The bytes a worker's side reads and writes, over the web route.
    async fn stream(&self, path: &str) -> impl AsyncRead + AsyncWrite + Unpin + Send + use<> {
        let (sink, stream) = self.upgraded(path).await.split();
        let read = StreamReader::new(Box::pin(stream.filter_map(|message| async move {
            match message {
                Ok(tungstenite::Message::Binary(bytes)) => Some(Ok(bytes)),
                Ok(_) => None,
                Err(error) => Some(Err(io::Error::other(error))),
            }
        })));
        let sink = Box::pin(
            sink.sink_map_err(io::Error::other)
                .with(|bytes: Bytes| async move {
                    Ok::<_, io::Error>(tungstenite::Message::Binary(bytes))
                }),
        );
        tokio::io::join(read, SinkWriter::new(CopyToBytes::new(sink)))
    }

    fn pin(&self) -> CorePin {
        CorePin::Fingerprint(
            self.context
                .transcode_link
                .core_fingerprint()
                .expect("the link has its key"),
        )
    }

    async fn admin(&self) -> User {
        self.context
            .app
            .find_or_create_default_user()
            .await
            .expect("administrator")
    }

    /// A new worker's id and enrolment token.
    async fn registered(&self, admin: &User, name: &str) -> (String, String) {
        let registered = self
            .context
            .app
            .register_transcode_worker(admin, name, None)
            .await
            .expect("registered");
        (registered.worker.worker.id, registered.enrolment_token)
    }
}

async fn over_tcp(
    address: SocketAddr,
    rig: &Rig,
    me: &Identity,
    token: Option<&str>,
) -> Result<Connected, ErrorKind> {
    let tcp = TcpStream::connect(address).await.expect("dial");
    connect_over(tcp, me, &rig.pin(), token).await
}

/// Read until the other side ends the connection.
async fn until_ended(socket: &mut Client) {
    while let Some(Ok(message)) = socket.next().await {
        if matches!(message, tungstenite::Message::Close(_)) {
            return;
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_worker_over_the_web_is_served_and_listed_as_one_on_the_port() {
    let rig = rig(FAR, "").await;
    let address = rig.open(ServeLimits::default()).await;
    let admin = rig.admin().await;
    let (web_id, web_token) = rig.registered(&admin, "Web worker").await;
    let (port_id, port_token) = rig.registered(&admin, "Port worker").await;

    let (web_key, port_key) = (Identity::generate(), Identity::generate());
    let web = rig
        .connect(TRANSCODE_LINK_PATH, &web_key, Some(&web_token))
        .await
        .expect("enrolled over the web");
    let port = over_tcp(address, &rig, &port_key, Some(&port_token))
        .await
        .expect("enrolled on the port");
    assert_eq!(web.core_public, port.core_public);

    let heartbeat = Heartbeat {
        seq: 1,
        status: status(1, Vec::new()),
    };
    for worker in [&web, &port] {
        assert_eq!(
            call(
                &worker.send,
                &Route::CheckIn,
                check_in().encode().expect("check-in")
            )
            .await,
            (204, None)
        );
        assert_eq!(
            call(
                &worker.send,
                &Route::Heartbeat,
                heartbeat.encode().expect("heartbeat")
            )
            .await,
            (204, None)
        );
    }

    let live = rig.context.transcode_link.live();
    assert!(live.contains_key(&web_id) && live.contains_key(&port_id));
    let listed = rig
        .context
        .app
        .list_transcode_workers(&admin)
        .await
        .expect("listed")
        .workers;
    let view = |id: &str| {
        listed
            .iter()
            .find(|view| view.worker.id == id)
            .expect("the worker is listed")
    };
    let (web_view, port_view) = (view(&web_id), view(&port_id));
    assert_eq!(web_view.status, WorkerStatus::Seen);
    assert!(web_view.connected);
    assert_eq!(web_view.status, port_view.status);
    assert_eq!(web_view.connected, port_view.connected);
    assert_eq!(web_view.standing, port_view.standing);
    assert_eq!(web_view.problems, port_view.problems);
    assert_eq!(web_view.takes_jobs, port_view.takes_jobs);
    assert_eq!(
        web_view.worker.worker_version,
        port_view.worker.worker_version
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_revoked_worker_is_cut_off_and_refused_as_on_the_port() {
    let rig = rig(FAR, "").await;
    let address = rig.open(ServeLimits::default()).await;
    let admin = rig.admin().await;
    let (id, token) = rig.registered(&admin, "Synthetic worker").await;
    let me = Identity::generate();
    let connected = rig
        .connect(TRANSCODE_LINK_PATH, &me, Some(&token))
        .await
        .expect("enrolled");

    rig.context
        .app
        .revoke_transcode_worker(&admin, &id)
        .await
        .expect("revoked");
    tokio::time::timeout(BOUND, connected.driver)
        .await
        .expect("the connection ends")
        .expect("no panic");
    let stranger = Identity::generate();
    for (key, token, refusal) in [
        (&me, None, ErrorKind::WorkerRevoked),
        (&stranger, None, ErrorKind::WorkerUnknown),
        (&stranger, Some(token.as_str()), ErrorKind::TokenUnknown),
        (
            &stranger,
            Some("sctw_never_issued"),
            ErrorKind::TokenUnknown,
        ),
    ] {
        assert_eq!(
            rig.connect(TRANSCODE_LINK_PATH, key, token).await.err(),
            Some(refusal)
        );
        assert_eq!(
            over_tcp(address, &rig, key, token).await.err(),
            Some(refusal)
        );
    }
}

/// The keys decide, wherever the client is: being local grants nothing, and
/// being far away takes nothing. Nothing beside the exact path is let past
/// the guard.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn only_the_exact_path_is_open_and_only_to_a_registered_key() {
    for (from, beside) in [
        (FAR, StatusCode::FORBIDDEN),
        (Ipv4Addr::LOCALHOST, StatusCode::OK),
    ] {
        let rig = rig(from, "/scryer").await;
        rig.open(ServeLimits::default()).await;
        let path = format!("/scryer{TRANSCODE_LINK_PATH}");
        assert_eq!(
            rig.connect(&path, &Identity::generate(), None).await.err(),
            Some(ErrorKind::WorkerUnknown),
            "{from}"
        );
        let admin = rig.admin().await;
        let (_, token) = rig.registered(&admin, "Synthetic worker").await;
        assert!(
            rig.connect(&path, &Identity::generate(), Some(&token))
                .await
                .is_ok(),
            "{from}"
        );
        for other in [format!("{path}/extra"), format!("{path}s")] {
            let (status, _) = rig.refused(&other, Some(SUBPROTOCOL)).await;
            if beside == StatusCode::FORBIDDEN {
                assert_eq!(status, beside, "{other}");
            } else {
                assert_ne!(status, StatusCode::FORBIDDEN, "{other}");
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_or_no_subprotocol_is_refused_before_the_upgrade() {
    let rig = rig(FAR, "").await;
    rig.open(patient()).await;
    for protocol in [
        None,
        Some("graphql-transport-ws"),
        Some("scryer-transcode-link.v2"),
    ] {
        let (status, body) = rig.refused(TRANSCODE_LINK_PATH, protocol).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{protocol:?}");
        let body: serde_json::Value = serde_json::from_slice(&body).expect("json");
        assert_eq!(
            body["reason"],
            HttpReason::TranscodeLinkSubprotocolRequired.code()
        );
    }
    let mut offered = websocket_request(TRANSCODE_LINK_PATH, None);
    offered.headers_mut().insert(
        header::SEC_WEBSOCKET_PROTOCOL,
        "another.v1, scryer-transcode-link.v1"
            .parse()
            .expect("header"),
    );
    let (ours, theirs) = tokio::io::duplex(64 << 10);
    rig.dial.send(theirs).await.expect("the server runs");
    let (_, response) = tokio::time::timeout(BOUND, ws::client_async(offered, ours))
        .await
        .expect("answered in time")
        .expect("the link's subprotocol is among those offered");
    assert_eq!(
        response.headers()[header::SEC_WEBSOCKET_PROTOCOL],
        SUBPROTOCOL
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_ping_is_answered_and_a_text_message_ends_the_connection() {
    let rig = rig(FAR, "").await;
    rig.open(patient()).await;
    let mut socket = rig.upgraded(TRANSCODE_LINK_PATH).await;
    socket
        .send(tungstenite::Message::Ping(Bytes::from_static(b"here")))
        .await
        .expect("sent");
    let answer = tokio::time::timeout(BOUND, socket.next())
        .await
        .expect("answered in time")
        .expect("open")
        .expect("a message");
    assert_eq!(
        answer,
        tungstenite::Message::Pong(Bytes::from_static(b"here"))
    );

    socket
        .send(tungstenite::Message::text("hello"))
        .await
        .expect("sent");
    tokio::time::timeout(BOUND, until_ended(&mut socket))
        .await
        .expect("the connection ends");
}

#[tokio::test]
async fn a_socket_that_never_shakes_hands_is_dropped_at_the_deadline() {
    let rig = rig(FAR, "").await;
    let limits = ServeLimits::default();
    rig.open(limits).await;
    tokio::time::pause();
    let opened = tokio::time::Instant::now();
    let mut socket = rig.upgraded(TRANSCODE_LINK_PATH).await;
    tokio::time::timeout(NEVER, until_ended(&mut socket))
        .await
        .expect("the connection ends");
    let held = opened.elapsed();
    assert!(held >= limits.handshake_frame, "{held:?}");
    assert!(held < limits.handshake, "{held:?}");
}

/// A silent web socket takes the one place there is, and the port refuses the
/// next worker for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn both_ways_in_share_the_handshake_places() {
    let rig = rig(FAR, "").await;
    let address = rig
        .open(ServeLimits {
            handshakes: 1,
            ..patient()
        })
        .await;
    let (_silent, theirs) = tokio::io::duplex(1024);
    let link = rig.context.transcode_link.clone();
    let mut held = Box::pin(link.serve_stream(theirs, "synthetic".to_string()));
    // The place is taken at the first poll.
    assert!(futures_util::poll!(&mut held).is_pending());
    let me = Identity::generate();
    assert_eq!(
        over_tcp(address, &rig, &me, None).await.err(),
        Some(ErrorKind::Busy)
    );
    assert_eq!(
        rig.connect(TRANSCODE_LINK_PATH, &me, None).await.err(),
        Some(ErrorKind::Busy)
    );
    drop(held);
    assert_eq!(
        rig.connect(TRANSCODE_LINK_PATH, &me, None).await.err(),
        Some(ErrorKind::WorkerUnknown)
    );
}

#[tokio::test]
async fn while_the_link_is_closed_the_route_answers_as_an_unknown_path() {
    for from in [FAR, Ipv4Addr::LOCALHOST] {
        let rig = rig(from, "").await;
        for method in [Method::GET, Method::HEAD, Method::POST] {
            let mut answers = Vec::new();
            for path in [TRANSCODE_LINK_PATH, "/no-such-path"] {
                let (mut parts, ()) = websocket_request(path, Some(SUBPROTOCOL)).into_parts();
                parts.method = method.clone();
                parts.uri = path.parse().expect("path");
                let response = rig
                    .router
                    .clone()
                    .oneshot(Request::from_parts(parts, Body::empty()))
                    .await
                    .expect("response");
                let (parts, body) = response.into_parts();
                let body = axum::body::to_bytes(body, 1 << 20).await.expect("body");
                answers.push((parts.status, parts.headers, body));
            }
            assert_eq!(answers[0], answers[1], "{method} from {from}");
            if from == FAR {
                assert_eq!(answers[0].0, StatusCode::FORBIDDEN);
            }
        }
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_port_in_use_leaves_the_web_way_open() {
    let rig = rig(FAR, "").await;
    let taken = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .expect("bind");
    let link = &rig.context.transcode_link;
    assert!(!link.is_open());
    let started = link
        .start(
            rig.context.app.clone(),
            &LinkConfig {
                bind: taken.local_addr().expect("address"),
                address: LinkAddress::RequestHost,
                start: LinkStart::WithTranscoding,
            },
        )
        .await;
    assert!(matches!(started.err(), Some(LinkStartError::Bind { .. })));

    let admin = rig.admin().await;
    let (_, token) = rig.registered(&admin, "Synthetic worker").await;
    assert!(
        rig.connect(TRANSCODE_LINK_PATH, &Identity::generate(), Some(&token))
            .await
            .is_ok()
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn stopping_the_link_ends_connections_and_closes_the_route() {
    let rig = rig(Ipv4Addr::LOCALHOST, "").await;
    let address = rig.open(ServeLimits::default()).await;
    let admin = rig.admin().await;
    let (_, web_token) = rig.registered(&admin, "Web worker").await;
    let (_, port_token) = rig.registered(&admin, "Port worker").await;
    let web = rig
        .connect(TRANSCODE_LINK_PATH, &Identity::generate(), Some(&web_token))
        .await
        .expect("enrolled over the web");
    let port = over_tcp(address, &rig, &Identity::generate(), Some(&port_token))
        .await
        .expect("enrolled on the port");

    rig.context.transcode_link.stop();
    for connected in [web, port] {
        tokio::time::timeout(BOUND, connected.driver)
            .await
            .expect("the connection ends")
            .expect("no panic");
    }
    assert!(!rig.context.transcode_link.is_open());
    let unknown = rig.refused("/no-such-path", Some(SUBPROTOCOL)).await;
    let link = rig.refused(TRANSCODE_LINK_PATH, Some(SUBPROTOCOL)).await;
    assert_eq!(link, unknown);
}

#[tokio::test]
async fn the_route_counts_against_the_api_rate_limit() {
    let context = common::TestContext::new().await;
    let state = AuthState {
        app: context.app.clone(),
        schema: context.schema.clone(),
        auth_runtime: context.auth_runtime.clone(),
        rate_limiter: ScryerRateLimiter::for_api_test(1),
        ws_origin_policy: WebSocketOriginPolicy::default(),
        list_account_origin_policy: Default::default(),
        authless_web_client_proof: AuthlessWebClientProofState::new(),
    };
    let router = router(context.transcode_link.clone(), state)
        .layer(MockConnectInfo(SocketAddr::from((FAR, 3000))));
    let mut limited = Vec::new();
    for _ in 0..2 {
        let request = Request::builder()
            .uri(TRANSCODE_LINK_PATH)
            .body(Body::empty())
            .expect("request");
        let response = router.clone().oneshot(request).await.expect("response");
        limited.push(response.status() == StatusCode::TOO_MANY_REQUESTS);
    }
    assert_eq!(limited, [false, true]);
}
