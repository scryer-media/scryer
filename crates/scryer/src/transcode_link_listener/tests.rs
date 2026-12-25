use std::net::{Ipv4Addr, SocketAddr};
use std::time::Duration;

use scryer_application::transcoding::workers::TranscodeWorkerConnections;
use scryer_application::transcoding::workers::listener::LinkListener;
use scryer_interface_transcode_link::LinkAddress;
use serde_json::json;
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::watch;

use super::*;
use crate::middleware::integration_test_common as common;

/// Fails a condition that never comes, instead of hanging.
const NEVER: Duration = Duration::from_secs(120);

struct Rig {
    context: common::TestContext,
    listener: watch::Receiver<LinkListener>,
    shutdown: CancellationToken,
}

/// A Scryer as installed: transcoding is off, and nothing listens yet.
async fn rig() -> Rig {
    let context = common::TestContext::new().await;
    crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
        .await
        .expect("the settings are defined");
    let listener = context.transcode_link.listener();
    Rig {
        context,
        listener,
        shutdown: CancellationToken::new(),
    }
}

/// Any free port of this computer.
fn free() -> SocketAddr {
    SocketAddr::from((Ipv4Addr::LOCALHOST, 0))
}

impl Rig {
    fn run(&self, bind: SocketAddr, start: LinkStart) -> tokio::task::JoinHandle<()> {
        tokio::spawn(run(
            self.context.transcode_link.clone(),
            self.context.app.clone(),
            LinkConfig {
                bind,
                address: LinkAddress::RequestHost,
                start,
            },
            self.shutdown.clone(),
        ))
    }

    async fn graphql(&self, query: &str) -> serde_json::Value {
        let answer = self.context.graphql_json(query, json!({}), None).await;
        assert!(answer.get("errors").is_none(), "{answer}");
        answer
    }

    async fn turn_transcoding(&self, on: bool) {
        let hidden = if on { "" } else { "TRANSCODING" };
        self.graphql(&format!(
            "mutation {{ updateGeneralSettings(input: {{ hiddenSubsystems: [{hidden}] }}) {{ hiddenSubsystems }} }}"
        ))
        .await;
    }

    async fn next(&mut self) -> LinkListener {
        tokio::time::timeout(NEVER, self.listener.changed())
            .await
            .expect("the listener changes")
            .expect("the link is there");
        *self.listener.borrow_and_update()
    }

    async fn listening(&mut self) -> u16 {
        match self.next().await {
            LinkListener::Listening { port } => port,
            other => panic!("listening, got {other:?}"),
        }
    }

    async fn end(&self, task: tokio::task::JoinHandle<()>) {
        self.shutdown.cancel();
        tokio::time::timeout(NEVER, task)
            .await
            .expect("the task ends with Scryer")
            .expect("no panic");
    }
}

#[test]
fn it_is_started_each_time_transcoding_turns_on_and_not_in_between() {
    let mut with_transcoding = Attempts::new(LinkStart::WithTranscoding);
    let asked: Vec<bool> = [false, true, true, false, false, true]
        .into_iter()
        .map(|on| with_transcoding.due(on))
        .collect();
    assert_eq!(asked, [false, true, false, false, false, true]);

    let mut with_scryer = Attempts::new(LinkStart::WithScryer);
    let asked: Vec<bool> = [false, false, true, true]
        .into_iter()
        .map(|on| with_scryer.due(on))
        .collect();
    assert_eq!(asked, [true, false, true, false]);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn it_listens_from_start_up_when_transcoding_is_on() {
    let mut rig = rig().await;
    rig.turn_transcoding(true).await;
    let task = rig.run(free(), LinkStart::WithTranscoding);
    let port = rig.listening().await;
    TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("workers can connect");
    rig.end(task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn turning_transcoding_on_starts_it_and_turning_it_off_leaves_it() {
    let mut rig = rig().await;
    let task = rig.run(free(), LinkStart::WithTranscoding);
    assert_eq!(*rig.listener.borrow(), LinkListener::Off);
    assert!(rig.context.transcode_link.fingerprint().is_none());

    rig.turn_transcoding(true).await;
    let port = rig.listening().await;
    assert!(rig.context.transcode_link.fingerprint().is_some());

    rig.turn_transcoding(false).await;
    TcpStream::connect((Ipv4Addr::LOCALHOST, port))
        .await
        .expect("workers can still connect");
    assert_eq!(*rig.listener.borrow(), LinkListener::Listening { port });
    rig.end(task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn configured_it_listens_with_transcoding_off() {
    let mut rig = rig().await;
    let task = rig.run(free(), LinkStart::WithScryer);
    rig.listening().await;
    rig.end(task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_port_in_use_is_shown_to_administrators_and_ends_nothing() {
    let mut rig = rig().await;
    let taken = TcpListener::bind(free()).await.expect("bind");
    let bind = taken.local_addr().expect("address");
    rig.turn_transcoding(true).await;
    let task = rig.run(bind, LinkStart::WithTranscoding);
    assert_eq!(
        rig.next().await,
        LinkListener::Failed {
            failure: LinkFailure::PortInUse,
            port: Some(bind.port()),
        }
    );
    let shown = rig
        .graphql("{ transcodeWorkers { link { state port failure } } }")
        .await;
    assert_eq!(
        shown["data"]["transcodeWorkers"]["link"],
        json!({ "state": "FAILED", "port": bind.port(), "failure": "PORT_IN_USE" })
    );
    assert!(!task.is_finished(), "it waits for the switch");
    rig.end(task).await;
}
