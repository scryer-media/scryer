use std::sync::Mutex as StdMutex;

use chrono::Utc;

use super::*;
use crate::public_url::{RequestAddress, WebScheme};
use crate::transcoding::workers::check_in::{
    MAX_CHECK_IN_JSON_BYTES, MAX_ENCODERS, MAX_TEXT_BYTES, WorkerFfmpeg, WorkerHealth,
};
use crate::transcoding::workers::{
    ENROLMENT_TOKEN_PREFIX, InMemoryTranscodeWorkerRepository, LatestWorkerRelease,
    TranscodeWorkerConnections, TranscodeWorkerRepository, WorkerCheckIn, WorkerStatus,
    WorkerVersionStanding, enrolment_token_hash, refusal,
};
use crate::transcoding::workers::{
    FfmpegRelease, FfmpegSource, LINK_PROTOCOL_VERSION, LiveTranscodeWorker, MIN_FFMPEG_RELEASE,
    PassFields, WorkerEnrolOutcome, WorkerLiveStatus, WorkerProblem, WorkerProtocolRange,
};

#[derive(Default)]
struct RecordedConnections {
    ended: StdMutex<Vec<String>>,
    /// Whether the link is open.
    open: std::sync::atomic::AtomicBool,
    live: StdMutex<std::collections::HashMap<String, LiveTranscodeWorker>>,
    released: StdMutex<Vec<(String, String)>>,
}

#[async_trait::async_trait]
impl TranscodeWorkerConnections for RecordedConnections {
    async fn end_connections(&self, worker_id: &str) {
        self.ended.lock().unwrap().push(worker_id.to_string());
    }

    fn enrolment_string(
        &self,
        token: &str,
        address: &crate::transcoding::workers::link::LinkAddress,
    ) -> Option<String> {
        self.open
            .load(std::sync::atomic::Ordering::SeqCst)
            .then(|| format!("link:{token}@{}", address.web()))
    }

    fn live(&self) -> std::collections::HashMap<String, LiveTranscodeWorker> {
        self.live.lock().unwrap().clone()
    }

    fn release_parked(&self, worker_id: &str, job_id: &str) -> bool {
        self.released
            .lock()
            .unwrap()
            .push((worker_id.to_string(), job_id.to_string()));
        true
    }
}

struct Fixture {
    app: AppUseCase,
    admin: User,
    workers: Arc<InMemoryTranscodeWorkerRepository>,
    connections: Arc<RecordedConnections>,
}

impl Fixture {
    fn open_link(&self) {
        self.connections
            .open
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

fn reached(scheme: WebScheme, authority: &str) -> RequestAddress {
    RequestAddress {
        scheme,
        authority: authority.to_string(),
    }
}

fn fixture() -> Fixture {
    let (mut app, admin) = bootstrap();
    let workers = Arc::new(InMemoryTranscodeWorkerRepository::default());
    let connections = Arc::new(RecordedConnections::default());
    app.services.config.transcode_workers = workers.clone();
    app.services.config.transcode_worker_connections = connections.clone();
    // Never reached: nothing in these tests refreshes the release.
    app.services.config.transcode_worker_releases = Arc::new(
        crate::transcoding::workers::WorkerReleaseLookup::new("http://127.0.0.1:9/unused"),
    );
    Fixture {
        app,
        admin,
        workers,
        connections,
    }
}

#[tokio::test]
async fn registering_a_worker_issues_a_token_kept_only_as_its_hash() {
    let f = fixture();
    let registered = f
        .app
        .register_transcode_worker(&f.admin, "  Basement\u{7} box ", None)
        .await
        .expect("registered");
    assert_eq!(registered.worker.worker.name, "Basement box");
    assert_eq!(registered.worker.status, WorkerStatus::AwaitingEnrolment);
    assert_eq!(
        registered.worker.standing,
        WorkerVersionStanding::NotReported
    );
    let token = &registered.enrolment_token;
    assert!(token.starts_with(ENROLMENT_TOKEN_PREFIX));
    assert!(token.len() > ENROLMENT_TOKEN_PREFIX.len() + 40);
    assert!(
        f.workers
            .holds_token_hash(&enrolment_token_hash(token))
            .await
    );
    assert!(!f.workers.holds_token_hash(token).await);

    let again = f
        .app
        .register_transcode_worker(&f.admin, "Attic box", None)
        .await
        .expect("registered");
    assert_ne!(again.enrolment_token, *token);

    let listed = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed");
    assert_eq!(listed.latest_release, LatestWorkerRelease::Unknown);
    assert_eq!(
        listed
            .workers
            .iter()
            .map(|view| view.worker.name.as_str())
            .collect::<Vec<_>>(),
        ["Attic box", "Basement box"]
    );
}

#[tokio::test]
async fn names_are_required_bounded_and_unique() {
    let f = fixture();
    let error = f
        .app
        .register_transcode_worker(&f.admin, " \t ", None)
        .await
        .expect_err("blank");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::NameRequired.code())
    );
    let error = f
        .app
        .register_transcode_worker(&f.admin, &"x".repeat(65), None)
        .await
        .expect_err("long");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::NameTooLong.code())
    );

    let one = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered");
    f.app
        .register_transcode_worker(&f.admin, "Two", None)
        .await
        .expect("registered");
    let error = f
        .app
        .rename_transcode_worker(&f.admin, &one.worker.worker.id, "two")
        .await
        .expect_err("taken");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::NameTaken.code())
    );
    let renamed = f
        .app
        .rename_transcode_worker(&f.admin, &one.worker.worker.id, "Uno")
        .await
        .expect("renamed");
    assert_eq!(renamed.worker.name, "Uno");
    let error = f
        .app
        .rename_transcode_worker(&f.admin, "missing", "Other")
        .await
        .expect_err("missing");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}

#[tokio::test]
async fn a_worker_scryer_starts_is_not_renamed_revoked_or_removed_as_an_enrolled_one() {
    let f = fixture();
    let seat = crate::transcoding::started_workers::StartedWorkerSeat::new(
        "ssh:synthetic-host".to_string(),
        Default::default(),
    );
    f.app.started_worker_seat(&seat).await.expect("its record");
    for id in ["ssh:synthetic-host", "local"] {
        let renamed = f.app.rename_transcode_worker(&f.admin, id, "Other").await;
        let revoked = f.app.revoke_transcode_worker(&f.admin, id).await;
        let removed = f.app.remove_transcode_worker(&f.admin, id).await;
        for refused in [
            renamed.map(|_| ()).expect_err("rename refused"),
            revoked.map(|_| ()).expect_err("revoke refused"),
            removed.expect_err("remove refused"),
        ] {
            assert_eq!(
                refused.validation_reason(),
                Some(refusal::WorkerReason::StartedByScryer.code())
            );
        }
    }
    assert!(
        f.app
            .services
            .config
            .transcode_workers
            .get("ssh:synthetic-host")
            .await
            .expect("read")
            .is_some_and(|worker| worker.revoked_at.is_none()),
        "the record is as it was"
    );
}

#[tokio::test]
async fn scryer_s_own_worker_takes_the_key_it_presents_and_a_host_s_keeps_its_first() {
    use crate::transcoding::started_workers::{StartedKeyPolicy, StartedWorkerSeat};
    let f = fixture();
    let local = crate::transcoding::local_worker::local_worker_seat(Default::default());
    let host = StartedWorkerSeat::new("ssh:synthetic-host".to_string(), Default::default());
    // The first start, then a start with the first-start token in hand.
    for _ in 0..2 {
        let started = f.app.started_worker_seat(&local).await.expect("its record");
        assert_eq!(started.worker_id, "local");
        assert_eq!(started.key_policy, StartedKeyPolicy::PresentedKey);
        let started = f.app.started_worker_seat(&host).await.expect("its record");
        assert_eq!(started.key_policy, StartedKeyPolicy::FirstKey);
    }
}

#[tokio::test]
async fn revoking_ends_connections_and_drops_the_token() {
    let f = fixture();
    let registered = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered");
    let id = registered.worker.worker.id.clone();
    assert_eq!(f.workers.token_count().await, 1);

    let revoked = f
        .app
        .revoke_transcode_worker(&f.admin, &id)
        .await
        .expect("revoked");
    assert_eq!(revoked.status, WorkerStatus::Revoked);
    assert!(revoked.worker.revoked_at.is_some());
    assert_eq!(f.workers.token_count().await, 0);
    assert_eq!(*f.connections.ended.lock().unwrap(), vec![id.clone()]);

    let error = f
        .app
        .revoke_transcode_worker(&f.admin, &id)
        .await
        .expect_err("twice");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::AlreadyRevoked.code())
    );

    f.app
        .remove_transcode_worker(&f.admin, &id)
        .await
        .expect("removed");
    assert!(
        f.app
            .list_transcode_workers(&f.admin)
            .await
            .expect("listed")
            .workers
            .is_empty()
    );
    let error = f
        .app
        .remove_transcode_worker(&f.admin, &id)
        .await
        .expect_err("gone");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}

#[tokio::test]
async fn a_check_in_is_bounded_before_it_is_stored() {
    let f = fixture();
    let registered = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered");
    let id = registered.worker.worker.id.clone();
    let check_in = WorkerCheckIn {
        os_name: Some(format!("Linux\n/srv/someone {}", "y".repeat(500))),
        ffmpeg: WorkerFfmpeg {
            found: true,
            version: Some("7.1".to_string()),
            encoders: (0..200)
                .map(|n| format!("enc{n}"))
                .chain(["../etc".to_string(), "x".repeat(65)])
                .collect(),
            ..WorkerFfmpeg::default()
        },
        hardware_encoders_passed: (0..200).map(|n| format!("{n:0>64}")).collect(),
        health_problems: vec![
            WorkerHealth::ClockSkew,
            WorkerHealth::Other("lower case; DROP".to_string()),
            WorkerHealth::Other("WORKER_SOMETHING_NEWER".to_string()),
        ],
        ..WorkerCheckIn::default()
    };
    f.app
        .record_transcode_worker_check_in(
            &id,
            Some("1.0.0\u{1b}[31m"),
            Some(WorkerProtocolRange {
                current: LINK_PROTOCOL_VERSION,
                min: LINK_PROTOCOL_VERSION,
            }),
            None,
            check_in,
        )
        .await
        .expect("recorded");

    let listed = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed");
    let worker = &listed.workers[0].worker;
    assert_eq!(worker.worker_version.as_deref(), Some("1.0.031m"));
    let stored = worker.check_in.as_ref().expect("stored");
    let os_name = stored.os_name.as_deref().expect("kept");
    assert!(os_name.len() <= MAX_TEXT_BYTES);
    assert!(!os_name.contains('\n') && !os_name.contains('/'));
    assert_eq!(stored.ffmpeg.encoders.len(), MAX_ENCODERS);
    assert!(
        stored
            .ffmpeg
            .encoders
            .iter()
            .all(|name| name.starts_with("enc"))
    );
    assert!(
        stored.to_stored_json().expect("fits").len() <= MAX_CHECK_IN_JSON_BYTES,
        "every list at its bound still fits"
    );
    assert!(
        stored
            .health_problems
            .contains(&WorkerHealth::Other("WORKER_SOMETHING_NEWER".to_string())),
        "a code a newer worker sends is kept"
    );
    assert!(stored.health_problems.contains(&WorkerHealth::ClockSkew));
    assert!(stored.health_problems.iter().all(|problem| {
        problem
            .code()
            .chars()
            .all(|c| c.is_ascii_uppercase() || c == '_')
    }));

    let error = f
        .app
        .record_transcode_worker_check_in("missing", None, None, None, WorkerCheckIn::default())
        .await
        .expect_err("unknown worker");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}

#[tokio::test]
async fn housekeeping_deletes_expired_enrolment_tokens_only() {
    let f = fixture();
    f.app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered");
    assert_eq!(f.app.purge_expired_transcode_worker_enrolments().await, 0);
    assert_eq!(f.workers.token_count().await, 1);
    assert_eq!(
        f.workers
            .delete_expired_enrolment_tokens(Utc::now() + chrono::Duration::days(2))
            .await
            .expect("purged"),
        1
    );
    assert_eq!(f.workers.token_count().await, 0);
    let listed = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed");
    assert_eq!(listed.workers.len(), 1, "the worker itself is kept");
}

#[tokio::test]
async fn workers_need_catalog_settings_permission() {
    let f = fixture();
    let registered = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered");
    let id = registered.worker.worker.id;
    let mut actor = test_admin_user();
    actor.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);

    assert!(f.app.list_transcode_workers(&actor).await.is_err());
    assert!(
        f.app
            .register_transcode_worker(&actor, "Two", None)
            .await
            .is_err()
    );
    assert!(
        f.app
            .rename_transcode_worker(&actor, &id, "Two")
            .await
            .is_err()
    );
    assert!(f.app.revoke_transcode_worker(&actor, &id).await.is_err());
    assert!(f.app.remove_transcode_worker(&actor, &id).await.is_err());
    assert!(f.connections.ended.lock().unwrap().is_empty());
    assert_eq!(f.workers.token_count().await, 1);
}

fn check_in_with_ffmpeg(release: Option<FfmpegRelease>) -> WorkerCheckIn {
    WorkerCheckIn {
        ffmpeg: WorkerFfmpeg {
            found: true,
            release,
            source: FfmpegSource::Jellyfin,
            ..WorkerFfmpeg::default()
        },
        ..WorkerCheckIn::default()
    }
}

async fn checked_in_at(
    f: &Fixture,
    id: &str,
    release: Option<FfmpegRelease>,
) -> crate::transcoding::workers::TranscodeWorkerView {
    f.app
        .record_transcode_worker_check_in(
            id,
            Some("1.0.0"),
            Some(WorkerProtocolRange {
                current: LINK_PROTOCOL_VERSION,
                min: LINK_PROTOCOL_VERSION,
            }),
            None,
            check_in_with_ffmpeg(release),
        )
        .await
        .expect("recorded");
    f.app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed")
        .workers
        .into_iter()
        .find(|view| view.worker.id == id)
        .expect("listed")
}

#[tokio::test]
async fn a_worker_is_given_jobs_only_with_ffmpeg_at_or_above_the_floor() {
    assert_eq!(MIN_FFMPEG_RELEASE, FfmpegRelease::new(8, 1));
    let f = fixture();
    let id = f
        .app
        .register_transcode_worker(&f.admin, "Basement box", None)
        .await
        .expect("registered")
        .worker
        .worker
        .id;
    f.workers.mark_enrolled(&id).await;

    let old = checked_in_at(&f, &id, Some(FfmpegRelease::new(8, 0))).await;
    assert_eq!(old.status, WorkerStatus::Seen, "it stays listed");
    assert!(!old.takes_jobs);
    assert_eq!(
        old.problems,
        [WorkerProblem {
            code: WorkerHealth::FfmpegTooOld,
            ffmpeg_release: Some(FfmpegRelease::new(8, 0)),
            minimum_ffmpeg_release: MIN_FFMPEG_RELEASE,
        }]
    );
    assert_eq!(old.worker.ffmpeg_release, Some(FfmpegRelease::new(8, 0)));
    assert_eq!(old.worker.ffmpeg_source, FfmpegSource::Jellyfin);

    let unknown = checked_in_at(&f, &id, None).await;
    assert!(
        !unknown.takes_jobs,
        "a build with no release number is blocked"
    );
    assert_eq!(unknown.problems.len(), 1);
    assert_eq!(unknown.problems[0].code, WorkerHealth::FfmpegTooOld);
    assert_eq!(unknown.problems[0].ffmpeg_release, None);

    for release in [FfmpegRelease::new(8, 1), FfmpegRelease::new(9, 1)] {
        let usable = checked_in_at(&f, &id, Some(release)).await;
        assert!(usable.takes_jobs, "{release} is at or above the floor");
        assert!(usable.problems.is_empty(), "a newer check-in clears it");
        assert_eq!(usable.worker.ffmpeg_release, Some(release));
    }

    let stored = f
        .workers
        .get(&id)
        .await
        .expect("read")
        .expect("present")
        .check_in
        .expect("checked in");
    assert_eq!(
        stored.ffmpeg.release, None,
        "the release is kept in its own columns, not the check-in document"
    );
}

#[test]
fn an_unrecognised_ffmpeg_source_reads_as_unknown() {
    for (wire, source) in [
        ("bundled", FfmpegSource::Bundled),
        ("operator", FfmpegSource::Operator),
        ("path", FfmpegSource::Path),
        ("jellyfin", FfmpegSource::Jellyfin),
        ("unknown", FfmpegSource::Unknown),
        ("sample_new_source", FfmpegSource::Unknown),
    ] {
        let parsed: FfmpegSource = serde_json::from_value(serde_json::json!(wire)).unwrap();
        assert_eq!(parsed, source, "{wire}");
        assert_eq!(FfmpegSource::from_stored(Some(wire)), source, "{wire}");
        assert_eq!(FfmpegSource::from_stored(Some(source.as_str())), source);
    }
    assert_eq!(FfmpegSource::from_stored(None), FfmpegSource::Unknown);
}

#[tokio::test]
async fn a_worker_without_ffmpeg_is_blocked_by_its_own_report_only() {
    let f = fixture();
    let id = f
        .app
        .register_transcode_worker(&f.admin, "Attic box", None)
        .await
        .expect("registered")
        .worker
        .worker
        .id;
    f.workers.mark_enrolled(&id).await;
    f.app
        .record_transcode_worker_check_in(
            &id,
            Some("1.0.0"),
            None,
            None,
            WorkerCheckIn {
                health_problems: vec![WorkerHealth::FfmpegMissing],
                ..WorkerCheckIn::default()
            },
        )
        .await
        .expect("recorded");
    let view = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed")
        .workers
        .remove(0);
    assert!(!view.takes_jobs);
    assert!(
        view.problems.is_empty(),
        "the worker's own missing-ffmpeg report says it"
    );
}

#[tokio::test]
async fn the_enrolment_string_is_given_only_while_the_link_is_open() {
    let f = fixture();
    let request = reached(WebScheme::Http, "scryer.example:8080");
    let off = f
        .app
        .register_transcode_worker(&f.admin, "One", Some(&request))
        .await
        .expect("registered");
    assert_eq!(off.enrolment_string, None);

    f.open_link();
    let on = f
        .app
        .register_transcode_worker(&f.admin, "Two", Some(&request))
        .await
        .expect("registered");
    assert_eq!(
        on.enrolment_string.as_deref(),
        Some(format!("link:{}@http://scryer.example:8080", on.enrolment_token).as_str())
    );
}

#[tokio::test]
async fn the_enrolment_string_names_the_address_the_administrator_reached_scryer_at() {
    use WebScheme::{Http, Https};
    let f = fixture();
    f.open_link();
    for (name, scheme, authority, told) in [
        (
            "One",
            Http,
            "scryer.example:8080",
            Some("http://scryer.example:8080"),
        ),
        (
            "Two",
            Https,
            "[2001:db8::4]:8443",
            Some("https://[2001:db8::4]:8443"),
        ),
        ("Three", Http, "user@scryer.example", None),
    ] {
        let registered = f
            .app
            .register_transcode_worker(&f.admin, name, Some(&reached(scheme, authority)))
            .await
            .expect("registered");
        let token = &registered.enrolment_token;
        assert_eq!(
            registered.enrolment_string,
            told.map(|address| format!("link:{token}@{address}"))
        );
    }
}

#[tokio::test]
async fn a_token_enrols_one_key_and_the_worker_is_found_by_it() {
    let f = fixture();
    let registered = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered");
    let id = registered.worker.worker.id.clone();
    let token = registered.enrolment_token;

    let enrolled = f
        .app
        .enrol_transcode_worker(&token, "fp-one", b"key-one")
        .await
        .expect("enrolled");
    assert_eq!(enrolled, WorkerEnrolOutcome::Enrolled(id.clone()));
    // The same key presenting the same token again, after a lost answer.
    assert_eq!(
        f.app
            .enrol_transcode_worker(&token, "fp-one", b"key-one")
            .await
            .expect("again"),
        WorkerEnrolOutcome::Enrolled(id.clone())
    );
    assert_eq!(
        f.app
            .enrol_transcode_worker(&token, "fp-other", b"key-other")
            .await
            .expect("other key"),
        WorkerEnrolOutcome::TokenUsed
    );
    assert_eq!(
        f.app
            .enrol_transcode_worker("sctw_unknown", "fp-other", b"key-other")
            .await
            .expect("unknown"),
        WorkerEnrolOutcome::TokenUnknown
    );

    let found = f
        .app
        .transcode_worker_by_key("fp-one")
        .await
        .expect("looked up")
        .expect("found");
    assert_eq!(found.id, id);
    assert_eq!(
        found.enrolment,
        crate::transcoding::workers::WorkerEnrolment::Enrolled
    );
    assert!(
        f.app
            .transcode_worker_by_key("fp-other")
            .await
            .expect("looked up")
            .is_none()
    );

    f.app
        .revoke_transcode_worker(&f.admin, &id)
        .await
        .expect("revoked");
    assert_eq!(
        f.app
            .enrol_transcode_worker(&token, "fp-one", b"key-one")
            .await
            .expect("revoked"),
        WorkerEnrolOutcome::TokenUnknown
    );
}

#[tokio::test]
async fn the_list_shows_what_the_link_holds_for_a_connected_worker() {
    let f = fixture();
    let id = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered")
        .worker
        .worker
        .id;
    f.workers.mark_enrolled(&id).await;
    let stored = checked_in_at(&f, &id, Some(MIN_FFMPEG_RELEASE)).await;
    assert!(!stored.connected);
    let stored_at = stored.worker.last_heartbeat_at.expect("seen");

    let later = stored_at + chrono::Duration::seconds(45);
    f.connections.live.lock().unwrap().insert(
        id.clone(),
        LiveTranscodeWorker {
            last_seen_at: later,
            status: Some(WorkerLiveStatus {
                scratch_free_bytes: Some(1024),
                scratch_below_floor: true,
                health_problems: vec![WorkerHealth::ScratchBelowFloor],
                ..WorkerLiveStatus::default()
            }),
            trials: false,
        },
    );
    let view = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed")
        .workers
        .remove(0);
    assert!(view.connected);
    assert_eq!(view.worker.last_heartbeat_at, Some(later));
    assert_eq!(view.worker.ffmpeg_source, FfmpegSource::Jellyfin);
    let check_in = view.worker.check_in.expect("checked in");
    assert_eq!(check_in.scratch_free_bytes, Some(1024));
    assert!(check_in.scratch_below_floor);
    assert_eq!(
        check_in.health_problems,
        vec![WorkerHealth::ScratchBelowFloor]
    );

    f.app
        .revoke_transcode_worker(&f.admin, &id)
        .await
        .expect("revoked");
    let revoked = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed")
        .workers
        .remove(0);
    assert!(!revoked.connected, "a revoked worker is not shown as live");
    assert_eq!(revoked.worker.last_heartbeat_at, Some(stored_at));
}

#[tokio::test]
async fn a_worker_still_probing_is_given_no_jobs_until_its_probes_end() {
    let f = fixture();
    let id = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered")
        .worker
        .worker
        .id;
    f.workers.mark_enrolled(&id).await;
    // Even a stored ffmpeg that meets the floor says nothing while the
    // worker's live status says it is probing.
    let ready = checked_in_at(&f, &id, Some(MIN_FFMPEG_RELEASE)).await;
    assert!(ready.takes_jobs);
    let live = |health_problems| LiveTranscodeWorker {
        last_seen_at: Utc::now(),
        status: Some(WorkerLiveStatus {
            health_problems,
            ..WorkerLiveStatus::default()
        }),
        trials: false,
    };
    f.connections
        .live
        .lock()
        .unwrap()
        .insert(id.clone(), live(vec![WorkerHealth::Probing]));
    let listed = f.app.list_transcode_workers(&f.admin).await;
    let probing = listed.expect("listed").workers.remove(0);
    assert!(probing.connected);
    assert!(!probing.takes_jobs);
    assert!(probing.problems.is_empty(), "nothing is judged yet");

    // So does one paused on its machine, until it is resumed there.
    f.connections
        .live
        .lock()
        .unwrap()
        .insert(id.clone(), live(vec![WorkerHealth::Paused]));
    let listed = f.app.list_transcode_workers(&f.admin).await;
    let paused = listed.expect("listed").workers.remove(0);
    assert!(f.app.transcode_worker_paused(&id));
    assert!(!paused.takes_jobs);
    assert!(paused.takes_jobs_unpaused());
    assert!(paused.problems.is_empty(), "a pause is not a problem");

    f.connections
        .live
        .lock()
        .unwrap()
        .insert(id.clone(), live(Vec::new()));
    let listed = f.app.list_transcode_workers(&f.admin).await;
    assert!(listed.expect("listed").workers.remove(0).takes_jobs);
}

#[test]
fn a_health_code_is_stored_and_read_back_as_its_wire_string() {
    let check_in = WorkerCheckIn {
        health_problems: vec![
            WorkerHealth::Probing,
            WorkerHealth::Other("WORKER_SOMETHING_NEWER".to_string()),
        ],
        ..WorkerCheckIn::default()
    };
    let json = check_in.to_stored_json().expect("fits");
    let value: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(
        value["health_problems"],
        serde_json::json!(["WORKER_PROBING", "WORKER_SOMETHING_NEWER"])
    );
    assert_eq!(
        serde_json::from_str::<WorkerCheckIn>(&json).expect("read back"),
        check_in
    );
}

/// The pass fields a check-in stores are the names the worker sent that this
/// build knows, once each and in the order of the full list, whatever order
/// they came in.
#[test]
fn pass_fields_are_stored_as_the_known_names_in_order() {
    use scryer_transcode_command::fields::Field;
    let every: Vec<&str> = Field::ALL.iter().map(|field| field.name()).collect();
    let mut sent = every.clone();
    sent.reverse();
    sent.push("synthetic_newer_field");
    sent.push(every[0]);
    let check_in = WorkerCheckIn {
        pass_fields: PassFields::named(&sent),
        ..WorkerCheckIn::default()
    };
    assert!(
        Field::ALL
            .iter()
            .all(|field| check_in.pass_fields.reads(*field))
    );
    let json = check_in.clone().bounded().to_stored_json().expect("fits");
    let value: serde_json::Value = serde_json::from_str(&json).expect("json");
    assert_eq!(value["pass_fields"], serde_json::json!(every));
    assert_eq!(
        serde_json::from_str::<WorkerCheckIn>(&json)
            .expect("read back")
            .pass_fields,
        check_in.pass_fields
    );
}

/// A stored list of names decodes to the fields this build knows, and a
/// record from before workers named them reads none.
#[test]
fn stored_pass_field_names_read_back_as_fields() {
    use scryer_transcode_command::fields::Field;
    let stored: WorkerCheckIn =
        serde_json::from_str(r#"{"pass_fields":["remux","synthetic_newer_field","bit_depth"]}"#)
            .expect("read");
    assert_eq!(
        stored.pass_fields,
        [Field::BitDepth, Field::Remux].into_iter().collect()
    );
    assert!(!stored.pass_fields.reads(Field::Probe));
    let older: WorkerCheckIn = serde_json::from_str("{}").expect("read");
    assert_eq!(older.pass_fields, PassFields::default());
}

#[tokio::test]
async fn a_heartbeat_moves_only_the_last_seen_time() {
    let f = fixture();
    let id = f
        .app
        .register_transcode_worker(&f.admin, "One", None)
        .await
        .expect("registered")
        .worker
        .worker
        .id;
    f.workers.mark_enrolled(&id).await;
    let stored = checked_in_at(&f, &id, Some(MIN_FFMPEG_RELEASE)).await;
    let at = stored.worker.last_heartbeat_at.expect("seen") + chrono::Duration::minutes(6);
    f.app
        .record_transcode_worker_heartbeat(&id, at)
        .await
        .expect("written");
    let view = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed")
        .workers
        .remove(0);
    assert_eq!(view.worker.last_heartbeat_at, Some(at));
    assert_eq!(view.worker.check_in, stored.worker.check_in);
}

fn park_report(job: &str, strikes: u32) -> crate::transcoding::workers::ParkedJobReport {
    crate::transcoding::workers::ParkedJobReport {
        job_id: job.to_string(),
        run: 1,
        reason: "WORKER_PANIC_LOOP".to_string(),
        strikes,
        error: "pass panicked: index out of bounds".to_string(),
        parked_at: chrono::DateTime::from_timestamp(1_700_000_000, 0).unwrap(),
    }
}

async fn registered_worker(f: &Fixture, name: &str) -> String {
    f.app
        .register_transcode_worker(&f.admin, name, None)
        .await
        .expect("registered")
        .worker
        .worker
        .id
}

#[tokio::test]
async fn a_park_report_is_kept_once_and_counts_against_dispatch() {
    let f = fixture();
    let id = registered_worker(&f, "Den box").await;
    for job in ["job-a", "job-b", "job-c"] {
        f.app
            .record_transcode_worker_park(&id, "Den box", park_report(job, 3))
            .await
            .expect("parked");
    }
    // The same report again changes nothing.
    f.app
        .record_transcode_worker_park(&id, "Den box", park_report("job-a", 3))
        .await
        .expect("parked again");
    assert_eq!(f.workers.parked_job_count(&id).await.unwrap(), 3);
    f.app
        .transcode_worker_accepts_dispatch(&id)
        .await
        .expect("three parked jobs still take work");

    f.app
        .record_transcode_worker_park(&id, "Den box", park_report("job-d", 3))
        .await
        .expect("parked");
    let refused = f
        .app
        .transcode_worker_accepts_dispatch(&id)
        .await
        .expect_err("four parked jobs take no work");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::WorkerReason::TooManyParkedJobs.code())
    );

    let listed = f
        .app
        .list_transcode_workers_with(&f.admin, true)
        .await
        .expect("listed");
    let view = listed
        .workers
        .iter()
        .find(|view| view.worker.id == id)
        .unwrap();
    assert_eq!(view.parked_jobs, Some(4));
    assert_eq!(
        view.dispatch_refusal_reason(),
        Some(refusal::WorkerReason::TooManyParkedJobs)
    );
    let uncounted = f
        .app
        .list_transcode_workers(&f.admin)
        .await
        .expect("listed");
    assert_eq!(uncounted.workers[0].parked_jobs, None);

    let page = f
        .app
        .list_transcode_worker_parked_jobs(&f.admin, &id, Some(2), 1)
        .await
        .expect("page");
    assert_eq!(
        page.iter()
            .map(|job| job.job_id.as_str())
            .collect::<Vec<_>>(),
        vec!["job-b", "job-c"]
    );
    assert_eq!(page[0].reason, "WORKER_PANIC_LOOP");
    assert_eq!(page[0].strikes, 3);
}

#[tokio::test]
async fn releasing_a_parked_job_tells_the_worker_and_the_row_goes_once_it_lets_go() {
    let f = fixture();
    let id = registered_worker(&f, "Den box").await;
    f.app
        .record_transcode_worker_park(&id, "Den box", park_report("job-a", 3))
        .await
        .unwrap();
    f.app
        .record_transcode_worker_park(&id, "Den box", park_report("job-b", 3))
        .await
        .unwrap();

    let view = f
        .app
        .release_transcode_worker_parked_job(&f.admin, &id, "job-a")
        .await
        .expect("released");
    assert_eq!(view.parked_jobs, Some(1));
    assert_eq!(
        f.connections.released.lock().unwrap().clone(),
        vec![(id.clone(), "job-a".to_string())]
    );
    let again = f
        .app
        .release_transcode_worker_parked_job(&f.admin, &id, "job-a")
        .await
        .expect_err("released already");
    assert_eq!(
        again.reason(),
        Some(refusal::WorkerReason::ParkedJobNotFound.code())
    );

    // A worker that was not told lists the job still: it is told again.
    assert_eq!(
        f.app
            .released_transcode_worker_parked_jobs(&id)
            .await
            .unwrap(),
        vec!["job-a".to_string()]
    );
    let listed = vec!["job-a".to_string(), "job-b".to_string()];
    assert_eq!(
        f.app
            .reconcile_transcode_worker_parked_jobs(&id, &listed)
            .await
            .unwrap(),
        vec!["job-a".to_string()]
    );
    // Once it no longer lists it, the released row is deleted.
    let listed = vec!["job-b".to_string()];
    assert!(
        f.app
            .reconcile_transcode_worker_parked_jobs(&id, &listed)
            .await
            .unwrap()
            .is_empty()
    );
    assert!(
        f.app
            .released_transcode_worker_parked_jobs(&id)
            .await
            .unwrap()
            .is_empty()
    );
    assert_eq!(f.workers.parked_job_count(&id).await.unwrap(), 1);

    // Parking a released job again counts it again.
    f.app
        .record_transcode_worker_park(&id, "Den box", park_report("job-a", 3))
        .await
        .unwrap();
    assert_eq!(f.workers.parked_job_count(&id).await.unwrap(), 2);
}

#[tokio::test]
async fn removing_a_worker_drops_its_parked_jobs() {
    let f = fixture();
    let id = registered_worker(&f, "Den box").await;
    f.app
        .record_transcode_worker_park(&id, "Den box", park_report("job-a", 3))
        .await
        .unwrap();
    f.app
        .remove_transcode_worker(&f.admin, &id)
        .await
        .expect("removed");
    assert!(f.workers.parked_job_counts().await.unwrap().is_empty());
}

/// A fixture whose managed worker and ffmpeg are installed, with a scratch
/// folder. The link gives no fingerprint, so each start of the worker fails
/// before any process is spawned.
fn local_worker_fixture() -> (Fixture, tempfile::TempDir) {
    use crate::transcoding::local_ffmpeg::InMemoryManagedBinary;
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let config = &mut f.app.services.config;
    config.managed_worker = Arc::new(InMemoryManagedBinary::new(Some("worker".into())));
    config.managed_ffmpeg = Arc::new(InMemoryManagedBinary::new(Some("ffmpeg".into())));
    config.transcode_scratch = Some(scratch.path().to_path_buf());
    (f, scratch)
}

#[tokio::test]
async fn the_local_worker_s_activity_says_whether_scryer_keeps_one() {
    use crate::transcoding::local_worker::{LocalWorkerActivity, LocalWorkerWanted};
    let (f, _scratch) = local_worker_fixture();
    let activity = || f.app.transcode_local_worker_activity(&f.admin);
    assert_eq!(activity().await.expect("read"), LocalWorkerActivity::Absent);

    let _ = f.app.sync_local_worker(Some(LocalWorkerWanted {
        executable: "worker".into(),
        ffmpeg: "ffmpeg".into(),
        scratch: f.app.transcode_scratch().expect("scratch").to_path_buf(),
        optical: false,
    }));
    assert_eq!(activity().await.expect("read"), LocalWorkerActivity::Idle);
    f.app.stop_local_worker().await;
    assert_eq!(activity().await.expect("read"), LocalWorkerActivity::Absent);

    // Scryer itself may ask, and a user without the permission may not.
    f.app
        .transcode_local_worker_activity(&crate::identity::scryer_caller())
        .await
        .expect("Scryer's own caller");
    let mut stranger = f.admin.clone();
    stranger.authorization.app = scryer_domain::AppPermissionMask::NONE;
    assert!(
        f.app
            .transcode_local_worker_activity(&stranger)
            .await
            .is_err()
    );
}

/// Wait until the local worker's state answers `when`.
async fn local_worker_state(
    f: &Fixture,
    mut when: impl FnMut(crate::transcoding::local_worker::LocalWorkerState) -> bool,
) {
    let worker = f.app.transcode_queue().local.worker.clone();
    let mut changed = worker.subscribe();
    tokio::time::timeout(std::time::Duration::from_secs(3600), async {
        while !when(worker.state()) {
            changed.changed().await.expect("the worker is kept");
        }
    })
    .await
    .expect("the local worker's state");
}

/// A restart does not wait for the time the worker's last end left, and is
/// made although nothing the worker depends on changed.
#[tokio::test(start_paused = true)]
async fn restarting_the_local_worker_starts_it_at_once_and_forgets_its_wait() {
    use crate::transcoding::local_worker::LocalWorkerExit;
    let (f, _scratch) = local_worker_fixture();
    let wanted = crate::transcoding::local_worker::LocalWorkerWanted {
        executable: "worker".into(),
        ffmpeg: "ffmpeg".into(),
        scratch: f.app.transcode_scratch().expect("scratch").to_path_buf(),
        optical: false,
    };
    // Written directly: turning it on through the action looks for a release
    // to install.
    f.app
        .store_local_ffmpeg_setting(
            &f.admin,
            crate::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY,
            "true".to_string(),
        )
        .await
        .expect("enabled");
    assert_eq!(
        f.app.local_worker_wanted().await.expect("read"),
        Some(wanted.clone())
    );
    let _ = f.app.sync_local_worker(Some(wanted.clone()));
    // Each failed start doubles the wait: by the fifth it is 16 seconds.
    let mut waits = std::collections::HashSet::new();
    local_worker_state(&f, |state| {
        waits.extend(state.restarting_at);
        waits.len() == 5
    })
    .await;

    let before = tokio::time::Instant::now();
    let status = f
        .app
        .restart_transcode_local_worker(&f.admin)
        .await
        .expect("restarted");
    assert_eq!(status.restarting_at, None);
    local_worker_state(&f, |state| {
        state.last_exit == Some(LocalWorkerExit::StartFailed)
    })
    .await;
    assert!(
        before.elapsed() < std::time::Duration::from_secs(1),
        "started without the wait"
    );
    f.app.stop_local_worker().await;
}

#[tokio::test]
async fn restarting_the_local_worker_is_refused_with_why_there_is_none() {
    use crate::transcoding::local_ffmpeg::{NoManagedBinary, refusal};
    use crate::transcoding::local_worker::LocalWorkerRestartRefusal;
    let restart = |f: &Fixture| {
        let (app, admin) = (f.app.clone(), f.admin.clone());
        async move {
            app.restart_transcode_local_worker(&admin)
                .await
                .map(|_| ())
                .expect_err("refused")
        }
    };
    // Installed, and never switched on.
    let (mut f, _scratch) = local_worker_fixture();
    assert_eq!(
        restart(&f).await.validation_reason(),
        Some(LocalWorkerRestartRefusal::SwitchedOff.code())
    );
    // Switched on, and something it needs is missing.
    f.app
        .store_local_ffmpeg_setting(
            &f.admin,
            crate::transcoding::local_ffmpeg::LOCAL_FFMPEG_ENABLED_KEY,
            "true".to_string(),
        )
        .await
        .expect("enabled");
    f.app.services.config.transcode_scratch = None;
    assert_eq!(
        restart(&f).await.validation_reason(),
        Some(LocalWorkerRestartRefusal::NoScratch.code())
    );
    f.app.services.config.managed_ffmpeg = Arc::new(NoManagedBinary);
    assert_eq!(
        restart(&f).await.validation_reason(),
        Some(refusal::LocalFfmpegReason::NotInstalled.code())
    );
    f.app.services.config.managed_worker = Arc::new(NoManagedBinary);
    assert_eq!(
        restart(&f).await.validation_reason(),
        Some(refusal::worker::ManagedWorkerReason::NotInstalled.code())
    );
    assert!(!f.app.transcode_queue().local.worker.is_wanted());

    let mut stranger = f.admin.clone();
    stranger.authorization.app = scryer_domain::AppPermissionMask::NONE;
    let denied = f
        .app
        .restart_transcode_local_worker(&stranger)
        .await
        .map(|_| ())
        .expect_err("denied");
    assert!(matches!(
        denied,
        AppError::Unauthorized(_) | AppError::UnauthorizedReason { .. }
    ));
}
