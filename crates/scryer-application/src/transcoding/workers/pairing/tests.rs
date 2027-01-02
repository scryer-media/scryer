use std::sync::Arc;
use std::time::Duration;

use super::*;
use crate::Subsystem;
use crate::identity::pairing::compared::{Polled, digits};
use crate::lib_tests::bootstrap;
use crate::test_wait::within_deadline;
use crate::transcoding::workers::{
    InMemoryTranscodeWorkerRepository, TranscodeWorkerConnections, WorkerEnrolOutcome, refusal,
};
use scryer_domain::{AppPermission, AppPermissionMask};
use scryer_transcode_link::pairing::{Kind, code, commitment};

fn bytes(fill: u8) -> PairingBytes {
    PairingBytes([fill; 32])
}

fn hex(text: &str) -> PairingBytes {
    PairingBytes::parse(text).expect("64 hex digits")
}

/// A request of the worker whose key is all `key`, with the nonce it
/// committed to.
fn request(key: u8) -> (PairingRequest, PairingBytes) {
    let worker_key = bytes(key);
    let nonce = bytes(key ^ 0x5a);
    let request = PairingRequest {
        protocol: PAIRING_PROTOCOL,
        name: format!("fixture-{key}"),
        platform: PairingPlatform::Windows,
        version: "1.2.3".to_string(),
        worker_key,
        commitment: PairingBytes(commitment(Kind::TranscodeWorker, &worker_key.0, &nonce.0)),
        address: Some("192.0.2.4".parse().expect("ip")),
        reached_by: Some(LinkAddress::for_test("http://scryer.example")),
    };
    (request, nonce)
}

const CORE_KEY: PairingBytes = PairingBytes([0xc0; 32]);

fn start(pairings: &Pairings, key: u8, now: Instant) -> AppResult<StartedPairing> {
    pairings.start(request(key).0, CORE_KEY, now, Utc::now())
}

/// Start and reveal.
fn waiting(pairings: &Pairings, key: u8, now: Instant) -> StartedPairing {
    let started = start(pairings, key, now).expect("started");
    pairings
        .reveal(&started.id, started.poll.expose(), request(key).1, now)
        .expect("revealed");
    started
}

fn reason<T>(result: AppResult<T>) -> Option<PairingReason> {
    result
        .err()
        .as_ref()
        .map(|error| PairingReason::of(error).expect("a pairing refusal"))
}

#[test]
fn the_code_and_the_commitment_match_the_fixed_vectors() {
    // Computed with `b3sum --derive-key`, not with this code; the desktop app
    // is tested against the same ones.
    for (worker_key, core_key, worker_nonce, core_nonce, committed, shown) in [
        (
            "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f",
            "202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f",
            "404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f",
            "606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f",
            "917447d7c1467df720f77c582ca64046aa8eecec8f45c1dfd27c43958a932f6a",
            "954108",
        ),
        (
            "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
            "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
            "5555555555555555555555555555555555555555555555555555555555555555",
            "000000000000000000000000000000000000000000000000000000000000000d",
            "695ac69eced3c2ed4698c10467192a236738b28d828f41aa251c3c9d945b685a",
            "095692",
        ),
    ] {
        assert_eq!(
            PairingBytes(commitment(
                Kind::TranscodeWorker,
                &hex(worker_key).0,
                &hex(worker_nonce).0
            ))
            .to_hex(),
            committed
        );
        assert_eq!(
            digits(code(
                Kind::TranscodeWorker,
                &hex(worker_key).0,
                &hex(core_key).0,
                &hex(worker_nonce).0,
                &hex(core_nonce).0
            )),
            shown
        );
    }
}

#[test]
fn reasons_are_distinct_and_read_back() {
    let mut seen = std::collections::HashSet::new();
    for reason in PairingReason::ALL {
        assert!(seen.insert(reason.code()));
        assert!(reason.code().starts_with("TRANSCODE_PAIRING_"));
        assert_eq!(PairingReason::parse(reason.code()), Some(*reason));
        assert_eq!(PairingReason::of(&reason.refusal()), Some(*reason));
    }
}

#[test]
fn no_more_than_the_limit_wait_until_one_expires() {
    let pairings = Pairings::default();
    let now = Instant::now();
    for key in 1..=8 {
        start(&pairings, key, now).expect("there is room");
    }
    assert_eq!(reason(start(&pairings, 9, now)), Some(PairingReason::Busy));
    let last = now + PAIRING_LIFETIME - Duration::from_millis(1);
    assert_eq!(reason(start(&pairings, 9, last)), Some(PairingReason::Busy));
    start(&pairings, 9, now + PAIRING_LIFETIME).expect("the first ones expired");
    assert_eq!(pairings.lock().len(), 1);
}

#[test]
fn a_denial_nobody_collected_gives_way_and_an_approval_does_not() {
    let pairings = Pairings::default();
    let now = Instant::now();
    let started: Vec<_> = (1..=8).map(|key| waiting(&pairings, key, now)).collect();
    pairings
        .decide(&started[0].id, now)
        .expect("waiting")
        .approve(Secret::new("enrolment"), now);
    assert_eq!(reason(start(&pairings, 9, now)), Some(PairingReason::Busy));
    pairings
        .decide(&started[1].id, now)
        .expect("waiting")
        .deny(now);
    start(&pairings, 9, now).expect("the denied one gave way");
    assert!(matches!(
        pairings.poll(&started[0].id, started[0].poll.expose(), now),
        Ok(Polled::Ended(PairingOutcome::Approved(_)))
    ));
}

#[test]
fn a_worker_that_starts_again_takes_its_own_place() {
    let pairings = Pairings::default();
    let now = Instant::now();
    let changes = pairings.subscribe();
    let first = waiting(&pairings, 1, now);
    for key in 2..=8 {
        waiting(&pairings, key, now);
    }
    let before = *changes.borrow();
    let again = start(&pairings, 1, now).expect("its own place is free");
    assert_ne!(*changes.borrow(), before, "the old code left the list");
    assert_eq!(pairings.lock().len(), MAX_PAIRINGS);
    assert_eq!(
        reason(pairings.poll(&first.id, first.poll.expose(), now)),
        Some(PairingReason::NotFound)
    );

    // An approval it has not collected yet survives another start.
    pairings
        .reveal(&again.id, again.poll.expose(), request(1).1, now)
        .expect("revealed");
    pairings
        .decide(&again.id, now)
        .expect("waiting")
        .approve(Secret::new("enrolment"), now);
    assert_eq!(reason(start(&pairings, 1, now)), Some(PairingReason::Busy));
    assert!(matches!(
        pairings.poll(&again.id, again.poll.expose(), now),
        Ok(Polled::Ended(PairingOutcome::Approved(_)))
    ));
}

#[test]
fn an_expired_pairing_is_gone_from_every_side() {
    let pairings = Pairings::default();
    let now = Instant::now();
    let shown = waiting(&pairings, 1, now);
    let committed = start(&pairings, 2, now).expect("started");
    assert_eq!(pairings.waiting(now).len(), 1);

    let later = now + PAIRING_LIFETIME;
    assert!(pairings.waiting(later).is_empty());
    assert_eq!(
        reason(pairings.decide(&shown.id, later).map(drop)),
        Some(PairingReason::NotFound)
    );
    assert_eq!(
        reason(pairings.reveal(&committed.id, committed.poll.expose(), request(2).1, later)),
        Some(PairingReason::NotFound)
    );
    // Its own worker is told once; afterwards it is as if it never was.
    assert!(matches!(
        pairings.poll(&shown.id, shown.poll.expose(), later),
        Ok(Polled::Ended(PairingOutcome::Expired))
    ));
    assert_eq!(
        reason(pairings.poll(&shown.id, shown.poll.expose(), later)),
        Some(PairingReason::NotFound)
    );
}

#[test]
fn a_nonce_that_was_not_committed_to_destroys_the_pairing() {
    let pairings = Pairings::default();
    let now = Instant::now();
    let started = start(&pairings, 1, now).expect("started");
    assert_eq!(
        reason(pairings.reveal(&started.id, started.poll.expose(), bytes(9), now)),
        Some(PairingReason::CommitmentMismatch)
    );
    assert_eq!(
        reason(pairings.reveal(&started.id, started.poll.expose(), request(1).1, now)),
        Some(PairingReason::NotFound)
    );
    assert!(pairings.waiting(now).is_empty());
}

#[test]
fn a_pairing_is_reached_only_with_its_own_secret() {
    let pairings = Pairings::default();
    let now = Instant::now();
    let one = waiting(&pairings, 1, now);
    let two = waiting(&pairings, 2, now);
    for (id, poll) in [
        (one.id.as_str(), two.poll.expose()),
        (one.id.as_str(), ""),
        ("unknown", one.poll.expose()),
    ] {
        assert_eq!(
            reason(pairings.poll(id, poll, now)),
            Some(PairingReason::NotFound)
        );
        assert_eq!(
            reason(pairings.reveal(id, poll, request(1).1, now)),
            Some(PairingReason::NotFound)
        );
    }
    assert_eq!(pairings.waiting(now).len(), 2);
}

#[test]
fn an_approval_is_collected_once_and_a_dropped_decision_waits_again() {
    let pairings = Pairings::default();
    let now = Instant::now();
    let started = waiting(&pairings, 1, now);
    let decision = pairings.decide(&started.id, now).expect("waiting");
    assert_eq!(
        reason(pairings.decide(&started.id, now).map(drop)),
        Some(PairingReason::NotFound),
        "one decision at a time"
    );
    drop(decision);
    // Approved in its last moment, it is still there to collect.
    let last = now + PAIRING_LIFETIME - Duration::from_millis(1);
    pairings
        .decide(&started.id, last)
        .expect("waits again")
        .approve(Secret::new("enrolment"), last);
    let collected = pairings
        .poll(
            &started.id,
            started.poll.expose(),
            last + Duration::from_secs(20),
        )
        .expect("kept");
    let Polled::Ended(PairingOutcome::Approved(enrolment)) = collected else {
        panic!("approved, got {collected:?}");
    };
    assert_eq!(enrolment.expose(), "enrolment");
    assert_eq!(
        reason(pairings.poll(&started.id, started.poll.expose(), last)),
        Some(PairingReason::NotFound)
    );
}

#[derive(Default)]
struct Link {
    open: bool,
}

#[async_trait::async_trait]
impl TranscodeWorkerConnections for Link {
    async fn end_connections(&self, _worker_id: &str) {}

    fn enrolment_string(&self, token: &str, address: &LinkAddress) -> Option<String> {
        self.open.then(|| format!("link:{token}@{}", address.web()))
    }

    fn enrolment_fingerprint(&self) -> Option<String> {
        self.open.then(|| CORE_KEY.to_hex())
    }
}

fn app(open: bool) -> (AppUseCase, User) {
    let (mut app, admin) = bootstrap();
    app.services.config.transcode_workers = Arc::new(InMemoryTranscodeWorkerRepository::default());
    app.services.config.transcode_worker_connections = Arc::new(Link { open });
    (app, admin)
}

async fn hide(app: &AppUseCase, subsystems: &[Subsystem]) {
    app.upsert_system_setting_json(
        crate::settings::keys::HIDDEN_SUBSYSTEMS_KEY,
        &subsystems
            .iter()
            .map(|subsystem| subsystem.as_str())
            .collect::<Vec<_>>(),
        None,
    )
    .await
    .expect("saved");
}

/// An app where pairing is on, and a worker that waits in it.
async fn app_with_waiting(key: u8) -> (AppUseCase, User, StartedPairing) {
    let (app, admin) = app(true);
    hide(&app, &[]).await;
    let started = pair(&app, key).await;
    (app, admin, started)
}

async fn pair(app: &AppUseCase, key: u8) -> StartedPairing {
    let (request, nonce) = request(key);
    let started = app
        .start_transcode_worker_pairing(request)
        .await
        .expect("started");
    app.reveal_transcode_worker_pairing(&started.id, started.poll.expose(), nonce)
        .await
        .expect("revealed");
    started
}

#[tokio::test]
async fn an_approved_worker_enrols_with_the_key_that_paired_and_no_other() {
    let (app, admin, started) = app_with_waiting(1).await;
    let listed = app
        .list_transcode_worker_pairings(&admin)
        .await
        .expect("listed");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].name.as_deref(), Some("fixture-1"));
    assert_eq!(listed[0].address, Some("192.0.2.4".parse().expect("ip")));
    assert_eq!(
        listed[0].code,
        digits(code(
            Kind::TranscodeWorker,
            &bytes(1).0,
            &CORE_KEY.0,
            &request(1).1.0,
            &started.core_nonce.0
        ))
    );

    let worker = app
        .approve_transcode_worker_pairing(&admin, &started.id, None)
        .await
        .expect("approved");
    assert_eq!(worker.worker.name, "fixture-1");
    let outcome = app
        .wait_for_transcode_worker_pairing(
            &started.id,
            started.poll.expose(),
            &CancellationToken::new(),
        )
        .await
        .expect("answered");
    let PairingOutcome::Approved(enrolment) = outcome else {
        panic!("approved, got {outcome:?}");
    };
    let token = enrolment
        .expose()
        .strip_prefix("link:")
        .and_then(|rest| rest.strip_suffix("@http://scryer.example"))
        .expect("a token and the address the worker reached");

    assert_eq!(
        app.enrol_transcode_worker(token, &bytes(2).to_hex(), b"another key")
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenUsed
    );
    assert_eq!(
        app.enrol_transcode_worker(token, &bytes(1).to_hex(), b"its key")
            .await
            .expect("answered"),
        WorkerEnrolOutcome::Enrolled(worker.worker.id)
    );

    // The same key pairing again is already a worker.
    let again = pair(&app, 1).await;
    assert_eq!(
        reason(
            app.approve_transcode_worker_pairing(&admin, &again.id, Some("Another"))
                .await
        ),
        Some(PairingReason::AlreadyRegistered)
    );
}

#[tokio::test]
async fn a_worker_without_a_name_is_named_at_approval_and_waits_until_it_is() {
    let (app, admin) = app(true);
    hide(&app, &[]).await;
    let (mut request, nonce) = request(3);
    request.name = String::new();
    let started = app
        .start_transcode_worker_pairing(request)
        .await
        .expect("a name is not needed");
    app.reveal_transcode_worker_pairing(&started.id, started.poll.expose(), nonce)
        .await
        .expect("revealed");
    assert_eq!(
        app.list_transcode_worker_pairings(&admin)
            .await
            .expect("listed")[0]
            .name,
        None
    );
    let error = app
        .approve_transcode_worker_pairing(&admin, &started.id, None)
        .await
        .expect_err("a worker needs a name");
    assert_eq!(
        error.reason(),
        Some(refusal::WorkerReason::NameRequired.code())
    );
    let worker = app
        .approve_transcode_worker_pairing(&admin, &started.id, Some("Desk"))
        .await
        .expect("still waiting");
    assert_eq!(worker.worker.name, "Desk");
}

#[tokio::test]
async fn deciding_and_listing_need_the_worker_permission_and_the_right_pairing() {
    let (app, admin, started) = app_with_waiting(1).await;
    let mut other = admin.clone();
    other.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);

    assert!(app.list_transcode_worker_pairings(&other).await.is_err());
    assert!(
        app.subscribe_transcode_worker_pairings(&other)
            .await
            .is_err()
    );
    assert!(
        app.approve_transcode_worker_pairing(&other, &started.id, None)
            .await
            .is_err()
    );
    assert!(
        app.deny_transcode_worker_pairing(&other, &started.id)
            .await
            .is_err()
    );
    // Nothing was decided for the one refused.
    assert_eq!(
        app.list_transcode_worker_pairings(&admin)
            .await
            .expect("listed")
            .len(),
        1
    );

    // A pairing that is not there, for the one allowed.
    assert_eq!(
        reason(
            app.approve_transcode_worker_pairing(&admin, "unknown", None)
                .await
        ),
        Some(PairingReason::NotFound)
    );
    assert_eq!(
        reason(app.deny_transcode_worker_pairing(&admin, "unknown").await),
        Some(PairingReason::NotFound)
    );

    app.deny_transcode_worker_pairing(&admin, &started.id)
        .await
        .expect("denied");
    assert!(matches!(
        app.wait_for_transcode_worker_pairing(
            &started.id,
            started.poll.expose(),
            &CancellationToken::new()
        )
        .await,
        Ok(PairingOutcome::Denied)
    ));
    assert!(
        app.list_transcode_workers(&admin)
            .await
            .expect("listed")
            .workers
            .is_empty()
    );
}

#[tokio::test]
async fn pairing_is_refused_while_transcoding_is_off_or_the_link_is_not_open() {
    // Transcoding starts out hidden.
    let (off, _) = app(true);
    let (no_link, _) = app(false);
    hide(&no_link, &[]).await;
    for app in [off, no_link] {
        assert_eq!(
            reason(app.start_transcode_worker_pairing(request(1).0).await),
            Some(PairingReason::Disabled)
        );
    }

    // A worker that could not be told where to connect does not wait.
    let (app, _) = self::app(true);
    hide(&app, &[]).await;
    let mut nowhere = request(1).0;
    nowhere.reached_by = None;
    assert_eq!(
        reason(app.start_transcode_worker_pairing(nowhere).await),
        Some(PairingReason::HostRefused)
    );

    // Turned off while a worker waits: every later call is refused too.
    let (app, admin, started) = app_with_waiting(1).await;
    hide(&app, &[Subsystem::Transcoding]).await;
    let poll = started.poll.expose();
    assert_eq!(
        reason(
            app.reveal_transcode_worker_pairing(&started.id, poll, request(1).1)
                .await
        ),
        Some(PairingReason::Disabled)
    );
    assert_eq!(
        reason(
            app.wait_for_transcode_worker_pairing(&started.id, poll, &CancellationToken::new())
                .await
        ),
        Some(PairingReason::Disabled)
    );
    assert_eq!(
        reason(
            app.approve_transcode_worker_pairing(&admin, &started.id, None)
                .await
        ),
        Some(PairingReason::Disabled)
    );
}

#[tokio::test]
async fn requests_the_exchange_does_not_know_are_refused() {
    let (app, _admin) = app(true);
    hide(&app, &[]).await;
    let mut newer = request(1).0;
    newer.protocol = PAIRING_PROTOCOL + 1;
    let mut long_name = request(1).0;
    long_name.name = "x".repeat(MAX_NAME_CHARS + 1);
    let mut control = request(1).0;
    control.version = "1.0\n".to_string();
    for (request, expected) in [
        (newer, PairingReason::UnsupportedProtocol),
        (long_name, PairingReason::Malformed),
        (control, PairingReason::Malformed),
    ] {
        assert_eq!(
            reason(app.start_transcode_worker_pairing(request).await),
            Some(expected)
        );
    }
}

#[tokio::test(start_paused = true)]
async fn a_wait_ends_with_the_decision_its_limit_or_shutdown() {
    let (app, admin, started) = app_with_waiting(1).await;
    let poll = started.poll.expose();
    let running = CancellationToken::new();

    let began = Instant::now();
    assert!(matches!(
        app.wait_for_transcode_worker_pairing(&started.id, poll, &running)
            .await,
        Ok(PairingOutcome::Waiting)
    ));
    assert_eq!(began.elapsed().as_secs(), PAIRING_WAIT.as_secs());

    let stopped = CancellationToken::new();
    stopped.cancel();
    let began = Instant::now();
    assert!(matches!(
        app.wait_for_transcode_worker_pairing(&started.id, poll, &stopped)
            .await,
        Ok(PairingOutcome::Waiting)
    ));
    assert_eq!(began.elapsed(), Duration::ZERO);

    // Both run on this task, and the wait is polled first.
    let (outcome, denied) = within_deadline("the denial", async {
        tokio::join!(
            app.wait_for_transcode_worker_pairing(&started.id, poll, &running),
            app.deny_transcode_worker_pairing(&admin, &started.id)
        )
    })
    .await;
    denied.expect("denied");
    assert!(matches!(outcome, Ok(PairingOutcome::Denied)));
}

#[tokio::test]
async fn the_list_changes_when_a_code_is_shown_and_when_it_is_decided() {
    let (app, admin) = app(true);
    hide(&app, &[]).await;
    let mut changes = app
        .subscribe_transcode_worker_pairings(&admin)
        .await
        .expect("subscribed");
    changes.borrow_and_update();
    let (request, nonce) = request(1);
    let started = app
        .start_transcode_worker_pairing(request)
        .await
        .expect("started");
    assert!(
        !changes.has_changed().expect("open"),
        "nobody sees a worker that has not shown its nonce"
    );
    app.reveal_transcode_worker_pairing(&started.id, started.poll.expose(), nonce)
        .await
        .expect("revealed");
    assert!(changes.has_changed().expect("open"));
    changes.borrow_and_update();
    app.deny_transcode_worker_pairing(&admin, &started.id)
        .await
        .expect("denied");
    assert!(changes.has_changed().expect("open"));
}
