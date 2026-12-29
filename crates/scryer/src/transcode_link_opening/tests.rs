use std::time::Duration;

use scryer_application::transcoding::workers::TranscodeWorkerConnections;
use scryer_application::transcoding::workers::link::{LinkFailure, LinkState};
use serde_json::json;
use tokio::sync::watch;

use super::*;
use crate::middleware::integration_test_common as common;

/// Fails a condition that never comes, instead of hanging.
const NEVER: Duration = Duration::from_secs(120);

struct Rig {
    context: common::TestContext,
    state: watch::Receiver<LinkState>,
    shutdown: CancellationToken,
}

/// A Scryer as installed: transcoding is off, and the link is not open.
async fn rig() -> Rig {
    let context = common::TestContext::new().await;
    crate::settings_bootstrap::seed_service_setting_definitions(context.settings_store.clone())
        .await
        .expect("the settings are defined");
    let state = context.transcode_link.link_state();
    Rig {
        context,
        state,
        shutdown: CancellationToken::new(),
    }
}

impl Rig {
    fn run(&self) -> tokio::task::JoinHandle<()> {
        tokio::spawn(run(
            self.context.transcode_link.clone(),
            self.context.app.clone(),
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

    async fn shown(&self) -> serde_json::Value {
        let shown = self
            .graphql("{ transcodeWorkers { link { state failure } } }")
            .await;
        shown["data"]["transcodeWorkers"]["link"].clone()
    }

    async fn next(&mut self) -> LinkState {
        tokio::time::timeout(NEVER, self.state.changed())
            .await
            .expect("the link changes")
            .expect("the link is there");
        *self.state.borrow_and_update()
    }

    async fn end(&self, task: tokio::task::JoinHandle<()>) {
        self.shutdown.cancel();
        tokio::time::timeout(NEVER, task)
            .await
            .expect("the task ends with Scryer")
            .expect("no panic");
        assert!(!self.context.transcode_link.is_open(), "ended with Scryer");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn it_is_open_from_start_up_when_transcoding_is_on() {
    let mut rig = rig().await;
    rig.turn_transcoding(true).await;
    let task = rig.run();
    assert_eq!(rig.next().await, LinkState::Open);
    assert_eq!(
        rig.shown().await,
        json!({ "state": "OPEN", "failure": null })
    );
    rig.end(task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn turning_transcoding_on_opens_it_and_turning_it_off_leaves_it() {
    let mut rig = rig().await;
    let task = rig.run();
    assert_eq!(
        rig.shown().await,
        json!({ "state": "OFF", "failure": null })
    );
    assert!(rig.context.transcode_link.fingerprint().is_none());

    rig.turn_transcoding(true).await;
    assert_eq!(rig.next().await, LinkState::Open);
    assert!(rig.context.transcode_link.fingerprint().is_some());

    rig.turn_transcoding(false).await;
    assert!(rig.context.transcode_link.is_open());
    rig.end(task).await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failure_is_shown_to_administrators_and_tried_again_when_turned_on() {
    let mut rig = rig().await;
    rig.turn_transcoding(true).await;
    let pool = rig.context.db.pool.clone();
    sqlx::query(
        "INSERT INTO transcode_link_identity (id, seed, created_at)
         VALUES (1, 'not a key', '2026-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("a stored key that is none");
    let task = rig.run();
    let failed = LinkState::Failed(LinkFailure::IdentityUnavailable);
    assert_eq!(rig.next().await, failed);
    assert_eq!(
        rig.shown().await,
        json!({ "state": "FAILED", "failure": "IDENTITY_UNAVAILABLE" })
    );
    assert!(!task.is_finished(), "it waits for the switch");

    sqlx::query("DELETE FROM transcode_link_identity")
        .execute(&pool)
        .await
        .expect("removed");
    rig.turn_transcoding(false).await;
    rig.turn_transcoding(true).await;
    tokio::time::timeout(NEVER, rig.state.wait_for(|state| state.is_open()))
        .await
        .expect("it opens")
        .expect("the link is there");
    rig.end(task).await;
}

/// Workers come in on the web server alone: `main` binds that one listener,
/// and nothing the link is made of binds, connects or reads an address.
#[test]
fn the_link_binds_nothing_of_its_own() {
    let crates = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crates folder");
    let mut sources = vec![
        crates.join("scryer/src/transcode_link_opening.rs"),
        crates.join("scryer/src/transcode_link_routes.rs"),
        crates.join("scryer/src/transcode_pairing_routes.rs"),
        crates.join("scryer-application/src/transcoding/workers/link.rs"),
    ];
    let link = crates.join("scryer-interface-transcode-link/src");
    for entry in std::fs::read_dir(link).expect("the link's sources") {
        sources.push(entry.expect("an entry").path());
    }
    for source in sources {
        let text = std::fs::read_to_string(&source).expect("a source file");
        for socket in ["TcpListener", "TcpSocket", "TcpStream", "UdpSocket"] {
            assert!(!text.contains(socket), "{}: {socket}", source.display());
        }
    }
    let main = std::fs::read_to_string(crates.join("scryer/src/main.rs")).expect("main");
    // The configured address, and loopback when that one cannot be used.
    assert_eq!(main.matches("TcpListener::bind(").count(), 2);
    assert_eq!(
        main.matches(" bind_listener(").count(),
        2,
        "one definition, one use"
    );
}
