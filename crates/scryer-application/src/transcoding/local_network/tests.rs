use tokio::sync::mpsc;

use super::*;
use crate::Subsystem;
use crate::lib_tests::bootstrap;
use crate::test_wait::within_deadline;
use crate::transcoding::workers::TranscodeWorkerConnections;
use crate::transcoding::workers::listener::{LinkFailure, LinkListener};

const LISTENING: LinkListener = LinkListener::Listening { port: 7000 };

struct Link(tokio::sync::watch::Sender<LinkListener>);

#[async_trait]
impl TranscodeWorkerConnections for Link {
    async fn end_connections(&self, _worker_id: &str) {}

    fn listener(&self) -> tokio::sync::watch::Receiver<LinkListener> {
        self.0.subscribe()
    }
}

/// A Scryer whose worker link stands at `listener`.
fn app(listener: LinkListener) -> (AppUseCase, Arc<Link>) {
    let (mut app, _) = bootstrap();
    let link = Arc::new(Link(tokio::sync::watch::Sender::new(listener)));
    app.services.config.transcode_worker_connections = link.clone();
    (app, link)
}

#[derive(Debug, PartialEq, Eq)]
enum Call {
    Announced(Announcement),
    Withdrawn,
}

struct RecordedAnnouncer {
    calls: mpsc::UnboundedSender<Call>,
    fails: bool,
}

#[async_trait]
impl LocalNetworkAnnouncer for RecordedAnnouncer {
    async fn announce(&self, announcement: &Announcement) -> Result<(), AnnounceError> {
        let _ = self.calls.send(Call::Announced(announcement.clone()));
        if self.fails {
            return Err(AnnounceError::SocketUnavailable);
        }
        Ok(())
    }

    async fn withdraw(&self) {
        let _ = self.calls.send(Call::Withdrawn);
    }
}

fn address() -> WebAddress {
    WebAddress {
        port: 8443,
        base_path: String::new(),
        tls: false,
        host_name: Some("media-box.example".to_string()),
    }
}

async fn save(app: &AppUseCase, hidden: Option<&[Subsystem]>, announce: Option<bool>) {
    let mut changed = Vec::new();
    if let Some(hidden) = hidden {
        let hidden: Vec<_> = hidden.iter().map(|subsystem| subsystem.as_str()).collect();
        app.upsert_system_setting_json(HIDDEN_SUBSYSTEMS_KEY, &hidden, None)
            .await
            .expect("saved");
        changed.push(HIDDEN_SUBSYSTEMS_KEY.to_string());
    }
    if let Some(announce) = announce {
        app.upsert_system_setting_json(LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY, &announce, None)
            .await
            .expect("saved");
        changed.push(LOCAL_NETWORK_ANNOUNCE_ENABLED_KEY.to_string());
    }
    let _ = app.runtime.events.settings_changed_broadcast.send(changed);
}

struct Running {
    app: AppUseCase,
    calls: mpsc::UnboundedReceiver<Call>,
    shutdown: CancellationToken,
    task: tokio::task::JoinHandle<()>,
}

fn run(app: AppUseCase, fails: bool) -> Running {
    let (sender, calls) = mpsc::unbounded_channel();
    let shutdown = CancellationToken::new();
    let task = tokio::spawn(run_local_network_announcement(
        app.clone(),
        Arc::new(RecordedAnnouncer {
            calls: sender,
            fails,
        }),
        address(),
        shutdown.clone(),
    ));
    Running {
        app,
        calls,
        shutdown,
        task,
    }
}

impl Running {
    async fn next(&mut self) -> Call {
        within_deadline("the responder's next call", self.calls.recv())
            .await
            .expect("the task runs")
    }

    /// Stop, and return what the responder was asked after the last call
    /// read.
    async fn stop(mut self) -> Vec<Call> {
        self.shutdown.cancel();
        within_deadline("the task's end", self.task)
            .await
            .expect("no panic");
        let mut rest = Vec::new();
        while let Some(call) = self.calls.recv().await {
            rest.push(call);
        }
        rest
    }
}

#[test]
fn the_text_records_say_how_to_reach_the_web_app_and_nothing_else() {
    let plain = Announcement::new(&address());
    assert_eq!(plain.instance_name, "media-box");
    assert_eq!(plain.port, 8443);
    assert_eq!(
        plain.text,
        [("v", "1"), ("path", "/"), ("tls", "0"), ("pair", "1")]
            .map(|(key, value)| (key, value.to_string()))
    );
    let behind = Announcement::new(&WebAddress {
        base_path: "/scryer".to_string(),
        tls: true,
        ..address()
    });
    assert_eq!(behind.text[1], ("path", "/scryer".to_string()));
    assert_eq!(behind.text[2], ("tls", "1".to_string()));
}

#[test]
fn the_instance_name_fits_and_is_never_empty() {
    assert_eq!(instance_name(None), "Scryer");
    assert_eq!(instance_name(Some("  ")), "Scryer");
    let long = instance_name(Some(&"é".repeat(40)));
    assert_eq!(long, "é".repeat(31));
}

#[tokio::test]
async fn both_switches_have_to_be_on() {
    let (app, _link) = app(LISTENING);
    for (hidden, announce, expected) in [
        // As installed: transcoding is off, announcing is on.
        (None, None, false),
        (Some(&[][..]), None, true),
        (None, Some(false), false),
        (Some(&[Subsystem::Transcoding][..]), Some(true), false),
        (Some(&[Subsystem::Proxies][..]), None, true),
    ] {
        save(&app, hidden, announce).await;
        assert_eq!(
            app.announces_on_local_network().await.expect("read"),
            expected,
            "{hidden:?} {announce:?}"
        );
    }
}

#[tokio::test]
async fn a_change_of_either_switch_starts_or_withdraws_the_announcement() {
    let (app, _link) = app(LISTENING);
    save(&app, Some(&[]), None).await;
    let mut running = run(app, false);
    let announced = || Call::Announced(Announcement::new(&address()));
    assert_eq!(running.next().await, announced());

    save(&running.app, None, Some(false)).await;
    assert_eq!(running.next().await, Call::Withdrawn);
    save(&running.app, None, Some(true)).await;
    assert_eq!(running.next().await, announced());

    // A save that turns neither around asks the responder for nothing.
    save(&running.app, Some(&[Subsystem::Proxies]), None).await;
    save(&running.app, Some(&[Subsystem::Transcoding]), None).await;
    assert_eq!(running.next().await, Call::Withdrawn);
    save(&running.app, Some(&[]), None).await;
    assert_eq!(running.next().await, announced());

    assert_eq!(running.stop().await, [Call::Withdrawn]);
}

#[tokio::test]
async fn a_host_that_cannot_announce_is_left_alone_until_a_switch_is_turned_again() {
    let (app, _link) = app(LISTENING);
    save(&app, Some(&[]), None).await;
    let mut running = run(app, true);
    assert!(matches!(running.next().await, Call::Announced(_)));
    save(&running.app, Some(&[Subsystem::Proxies]), None).await;
    save(&running.app, None, Some(false)).await;
    assert_eq!(
        running.next().await,
        Call::Withdrawn,
        "the save that changed neither switch was not a second try"
    );
    save(&running.app, None, Some(true)).await;
    assert!(matches!(running.next().await, Call::Announced(_)));
    running.stop().await;
}

#[tokio::test]
async fn it_is_announced_only_while_a_worker_could_connect() {
    let (app, link) = app(LinkListener::Off);
    save(&app, Some(&[]), None).await;
    assert!(!app.announces_on_local_network().await.expect("read"));
    let mut running = run(app, false);
    link.0.send_replace(LISTENING);
    assert!(matches!(running.next().await, Call::Announced(_)));
    link.0.send_replace(LinkListener::Failed {
        failure: LinkFailure::Stopped,
        port: Some(7000),
    });
    assert_eq!(running.next().await, Call::Withdrawn);
    // Announced once and withdrawn once; the end withdraws again.
    assert_eq!(running.stop().await, [Call::Withdrawn]);
}
