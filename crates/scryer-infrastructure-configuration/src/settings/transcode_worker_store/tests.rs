use std::sync::Arc;

use chrono::{Duration, TimeZone, Utc};
use scryer_application::transcoding::workers::{
    ENROLMENT_TOKEN_LIFETIME, WorkerCheckIn, check_in::WorkerRuntime, refusal,
};
use sqlx::sqlite::SqlitePoolOptions;

use super::*;

async fn store() -> (TranscodeWorkerStore, sqlx::SqlitePool) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    for statement in [
        crate::release_migration::section("transcode_workers"),
        crate::release_migration::section("transcode_worker_parked_jobs"),
        crate::release_migration::section("transcode_worker_capabilities"),
        crate::release_migration::section("transcode_executors"),
        include_str!("../../../../scryer/src/db/migrations/0438_transcode_worker_schedules.sql"),
    ]
    .into_iter()
    // Comment lines go first: their prose may hold a semicolon.
    .map(|migration| {
        migration
            .lines()
            .filter(|line| !line.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n")
    })
    .flat_map(|migration| {
        migration
            .split(';')
            .map(|statement| statement.trim().to_string())
            .filter(|statement| !statement.is_empty())
            .collect::<Vec<_>>()
    }) {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&pool)
            .await
            .expect("transcode worker schema should apply");
    }
    (
        TranscodeWorkerStore::new(StoreDatastore::sqlite(
            pool.clone(),
            Arc::new(tokio::sync::Mutex::new(())),
        )),
        pool,
    )
}

fn worker(id: &str, name: &str) -> TranscodeWorker {
    let at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 4, 5).unwrap();
    TranscodeWorker {
        id: id.to_string(),
        name: name.to_string(),
        enrolment: WorkerEnrolment::Awaiting,
        enrolment_expires_at: Some(at + ENROLMENT_TOKEN_LIFETIME),
        approved: false,
        public_key: None,
        created_at: at,
        revoked_at: None,
        last_heartbeat_at: None,
        worker_version: None,
        protocol_version: None,
        protocol_min_version: None,
        ffmpeg_release: None,
        ffmpeg_source: FfmpegSource::Unknown,
        current_run_id: None,
        check_in: None,
        cpu_threads: Default::default(),
    }
}

async fn token_count(pool: &sqlx::SqlitePool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM transcode_worker_enrolment_tokens")
        .fetch_one(pool)
        .await
        .expect("counted")
}

#[tokio::test]
async fn workers_round_trip_and_names_are_unique_ignoring_case() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "Basement box"), "hash-1".to_string())
        .await
        .expect("created");
    store
        .create(worker("w2", "attic box"), "hash-2".to_string())
        .await
        .expect("created");
    let error = store
        .create(worker("w3", "BASEMENT BOX"), "hash-3".to_string())
        .await
        .expect_err("name taken");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::NameTaken.code())
    );

    let listed = store.list().await.expect("listed");
    assert_eq!(
        listed.iter().map(|w| w.name.as_str()).collect::<Vec<_>>(),
        ["attic box", "Basement box"]
    );
    assert_eq!(listed[1], worker("w1", "Basement box"));
    assert_eq!(store.count().await.expect("counted"), 2);

    store.rename("w2", "Loft box").await.expect("renamed");
    let error = store
        .rename("w2", "basement BOX")
        .await
        .expect_err("name taken");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::NameTaken.code())
    );
    assert_eq!(
        store.get("w2").await.expect("read").expect("present").name,
        "Loft box"
    );
    let error = store.rename("nope", "Other").await.expect_err("missing");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}

#[tokio::test]
async fn revoke_and_remove_delete_that_workers_tokens_only() {
    let (store, pool) = store().await;
    store
        .create(worker("w1", "One"), "hash-1".to_string())
        .await
        .expect("created");
    store
        .create(worker("w2", "Two"), "hash-2".to_string())
        .await
        .expect("created");
    assert_eq!(token_count(&pool).await, 2);

    let at = Utc.with_ymd_and_hms(2026, 1, 3, 0, 0, 0).unwrap();
    store.revoke("w1", at).await.expect("revoked");
    assert_eq!(
        store
            .get("w1")
            .await
            .expect("read")
            .expect("kept")
            .revoked_at,
        Some(at)
    );
    assert_eq!(token_count(&pool).await, 1);

    store.remove("w2").await.expect("removed");
    assert_eq!(store.get("w2").await.expect("read"), None);
    assert_eq!(token_count(&pool).await, 0);
    assert_eq!(store.count().await.expect("counted"), 1);
    let error = store.remove("w2").await.expect_err("already gone");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}

#[tokio::test]
async fn expired_tokens_are_deleted_and_live_ones_kept() {
    let (store, pool) = store().await;
    let mut old = worker("w1", "Old");
    old.enrolment_expires_at = Some(Utc.with_ymd_and_hms(2026, 1, 1, 0, 0, 0).unwrap());
    store
        .create(old, "hash-1".to_string())
        .await
        .expect("created");
    let mut fresh = worker("w2", "Fresh");
    fresh.enrolment_expires_at = Some(Utc.with_ymd_and_hms(2026, 1, 5, 0, 0, 0).unwrap());
    store
        .create(fresh, "hash-2".to_string())
        .await
        .expect("created");

    let now = Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap();
    assert_eq!(
        store
            .delete_expired_enrolment_tokens(now)
            .await
            .expect("purged"),
        1
    );
    assert_eq!(token_count(&pool).await, 1);
    assert_eq!(
        store
            .delete_expired_enrolment_tokens(now)
            .await
            .expect("purged"),
        0
    );
    // The worker rows themselves are kept.
    assert_eq!(store.count().await.expect("counted"), 2);
}

#[tokio::test]
async fn a_purge_with_nothing_expired_writes_nothing() {
    let (store, pool) = store().await;
    let mut fresh = worker("w1", "Fresh");
    fresh.enrolment_expires_at = Some(Utc.with_ymd_and_hms(2026, 1, 5, 0, 0, 0).unwrap());
    store
        .create(fresh, "hash-1".to_string())
        .await
        .expect("created");

    // Every write transaction takes the writer gate. Holding it means a purge
    // that opened one could not finish; the timeout only bounds a failure.
    let gate = Arc::new(tokio::sync::Mutex::new(()));
    let gated = TranscodeWorkerStore::new(StoreDatastore::sqlite(pool.clone(), gate.clone()));
    let _held = gate.lock().await;
    let now = Utc.with_ymd_and_hms(2026, 1, 2, 0, 0, 0).unwrap();
    let purged = tokio::time::timeout(
        std::time::Duration::from_secs(60),
        gated.delete_expired_enrolment_tokens(now),
    )
    .await
    .expect("a purge with nothing expired never waits for the writer")
    .expect("purged");
    assert_eq!(purged, 0);
    assert_eq!(token_count(&pool).await, 1);
}

#[tokio::test]
async fn a_check_in_updates_the_sorted_columns_and_the_document() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "One"), "hash-1".to_string())
        .await
        .expect("created");
    let at = Utc.with_ymd_and_hms(2026, 1, 2, 4, 0, 0).unwrap();
    let check_in = WorkerCheckIn {
        runtime: WorkerRuntime::Container,
        cpu_threads: Some(8),
        ..WorkerCheckIn::default()
    };
    store
        .record_check_in(
            "w1",
            WorkerCheckInRecord {
                at,
                worker_version: Some("1.2.0".to_string()),
                protocol_version: Some(2),
                protocol_min_version: Some(1),
                ffmpeg_release: Some(FfmpegRelease::new(8, 1)),
                ffmpeg_source: FfmpegSource::Jellyfin,
                current_run_id: None,
                check_in_json: check_in.to_stored_json().expect("fits"),
            },
        )
        .await
        .expect("recorded");
    let stored = store.get("w1").await.expect("read").expect("present");
    assert_eq!(stored.last_heartbeat_at, Some(at));
    assert_eq!(stored.worker_version.as_deref(), Some("1.2.0"));
    assert_eq!(stored.protocol_version, Some(2));
    assert_eq!(stored.protocol_min_version, Some(1));
    assert_eq!(stored.ffmpeg_release, Some(FfmpegRelease::new(8, 1)));
    assert_eq!(stored.ffmpeg_source, FfmpegSource::Jellyfin);
    assert_eq!(stored.check_in, Some(check_in));
    assert!(stored.last_heartbeat_at.unwrap() > at - Duration::seconds(1));
}

#[tokio::test]
async fn the_instance_holds_at_most_the_worker_limit() {
    let (store, _pool) = store().await;
    for index in 0..MAX_WORKERS {
        store
            .create(
                worker(&format!("w{index}"), &format!("Worker {index}")),
                format!("hash-{index}"),
            )
            .await
            .expect("created");
    }
    let error = store
        .create(worker("extra", "Extra"), "hash-extra".to_string())
        .await
        .expect_err("full");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::WorkerReason::LimitReached.code())
    );
    assert_eq!(store.list().await.expect("listed").len(), MAX_WORKERS);
}

fn at(day: u32, hour: u32) -> chrono::DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 1, day, hour, 0, 0).unwrap()
}

#[tokio::test]
async fn a_token_enrols_one_key_and_the_same_key_may_present_it_again() {
    let (store, pool) = store().await;
    store
        .create(worker("w1", "One"), "hash-1".to_string())
        .await
        .expect("created");
    let now = at(2, 6);

    assert_eq!(
        store
            .enrol("hash-unknown", "fp-a", "key-a", now)
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenUnknown
    );
    assert_eq!(
        store
            .enrol("hash-1", "fp-a", "key-a", now)
            .await
            .expect("enrolled"),
        WorkerEnrolOutcome::Enrolled("w1".to_string())
    );
    // The welcome was lost: the same key and token again.
    assert_eq!(
        store
            .enrol("hash-1", "fp-a", "key-a", now)
            .await
            .expect("enrolled"),
        WorkerEnrolOutcome::Enrolled("w1".to_string())
    );
    assert_eq!(
        store
            .enrol("hash-1", "fp-b", "key-b", now)
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenUsed
    );
    // The token is burned, not deleted.
    assert_eq!(token_count(&pool).await, 1);

    let enrolled = store
        .get_by_key_fingerprint("fp-a")
        .await
        .expect("read")
        .expect("found by its key");
    assert_eq!(enrolled.id, "w1");
    assert_eq!(enrolled.enrolment, WorkerEnrolment::Enrolled);
    assert_eq!(enrolled.enrolment_expires_at, None);
    assert_eq!(enrolled.public_key.as_deref(), Some("key-a"));
    assert_eq!(
        store.get_by_key_fingerprint("fp-b").await.expect("read"),
        None
    );
}

#[tokio::test]
async fn a_token_bound_to_a_key_enrols_that_key_only() {
    let (store, _pool) = store().await;
    store
        .create_for_key(
            worker("w1", "One"),
            "hash-1".to_string(),
            Some("fp-a".to_string()),
        )
        .await
        .expect("created");
    store
        .create(worker("w2", "Two"), "hash-2".to_string())
        .await
        .expect("created");
    let approved = async || {
        store
            .list()
            .await
            .expect("listed")
            .into_iter()
            .map(|worker| (worker.id, worker.approved))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        approved().await,
        [("w1".to_string(), true), ("w2".to_string(), false)],
        "only the worker approved by its key waits as approved"
    );
    let now = at(2, 6);
    assert_eq!(
        store
            .enrol("hash-1", "fp-b", "key-b", now)
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenUsed
    );
    assert_eq!(
        store
            .enrol("hash-1", "fp-a", "key-a", now)
            .await
            .expect("enrolled"),
        WorkerEnrolOutcome::Enrolled("w1".to_string())
    );
    assert_eq!(
        approved().await,
        [("w1".to_string(), false), ("w2".to_string(), false)],
        "an enrolled worker no longer waits"
    );
}

#[tokio::test]
async fn expired_revoked_and_reused_keys_are_refused() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "One"), "hash-1".to_string())
        .await
        .expect("created");
    store
        .create(worker("w2", "Two"), "hash-2".to_string())
        .await
        .expect("created");
    store
        .create(worker("w3", "Three"), "hash-3".to_string())
        .await
        .expect("created");
    let expires = worker("w1", "One").enrolment_expires_at.unwrap();

    assert_eq!(
        store
            .enrol("hash-1", "fp-a", "key-a", expires)
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenExpired
    );
    let now = at(2, 6);
    store.revoke("w2", now).await.expect("revoked");
    assert_eq!(
        store
            .enrol("hash-2", "fp-b", "key-b", now)
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenUnknown
    );
    store
        .enrol("hash-3", "fp-c", "key-c", now)
        .await
        .expect("enrolled");
    // One key cannot hold two workers.
    assert_eq!(
        store
            .enrol("hash-1", "fp-c", "key-c", now)
            .await
            .expect("answered"),
        WorkerEnrolOutcome::TokenUsed
    );
    assert_eq!(
        store
            .get("w1")
            .await
            .expect("read")
            .expect("kept")
            .enrolment,
        WorkerEnrolment::Awaiting
    );
}

#[tokio::test]
async fn a_heartbeat_writes_only_the_last_seen_time() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "One"), "hash-1".to_string())
        .await
        .expect("created");
    store
        .record_heartbeat("w1", at(2, 7))
        .await
        .expect("recorded");
    let stored = store.get("w1").await.expect("read").expect("kept");
    assert_eq!(stored.last_heartbeat_at, Some(at(2, 7)));
    assert_eq!(stored.check_in, None);
    let error = store
        .record_heartbeat("nope", at(2, 7))
        .await
        .expect_err("missing");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}

#[tokio::test]
async fn the_link_identity_is_created_once_and_encrypted_with_the_master_key() {
    let (store, pool) = store().await;
    let key = scryer_infrastructure_crypto::EncryptionKey::from_bytes([7u8; 32]);
    let store = store.with_encryption_key(Arc::new(std::sync::RwLock::new(Some(key))));
    let first = store
        .link_identity_seed("seed-one".to_string())
        .await
        .expect("stored");
    assert_eq!(first, "seed-one");
    let again = store
        .link_identity_seed("seed-two".to_string())
        .await
        .expect("read");
    assert_eq!(again, "seed-one");
    let stored: String = sqlx::query_scalar("SELECT seed FROM transcode_link_identity")
        .fetch_one(&pool)
        .await
        .expect("one row");
    assert!(!stored.contains("seed-one"), "the seed is stored encrypted");
}

fn parked(worker_id: &str, job: &str, minute: u32) -> ParkedJob {
    ParkedJob {
        worker_id: worker_id.to_string(),
        job_id: job.to_string(),
        run: 2,
        reason: "WORKER_PANIC_LOOP".to_string(),
        strikes: 3,
        error: "pass panicked".to_string(),
        parked_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, minute, 0).unwrap(),
        received_at: Utc.with_ymd_and_hms(2026, 3, 1, 12, minute, 30).unwrap(),
    }
}

#[tokio::test]
async fn a_parked_job_is_stored_once_and_a_resend_writes_nothing() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "Den"), "hash-1".to_string())
        .await
        .unwrap();
    assert_eq!(
        store
            .record_parked_job(parked("w1", "job-a", 1))
            .await
            .unwrap(),
        ParkStored::Recorded
    );
    assert_eq!(
        store
            .record_parked_job(parked("w1", "job-a", 1))
            .await
            .unwrap(),
        ParkStored::Unchanged
    );
    // A changed report replaces the row and keeps when it first arrived.
    let mut changed = parked("w1", "job-a", 1);
    changed.strikes = 4;
    changed.received_at = Utc.with_ymd_and_hms(2026, 3, 2, 0, 0, 0).unwrap();
    assert_eq!(
        store.record_parked_job(changed).await.unwrap(),
        ParkStored::Recorded
    );
    let listed = store.list_parked_jobs("w1", 10, 0).await.unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].strikes, 4);
    assert_eq!(listed[0].received_at, parked("w1", "job-a", 1).received_at);
    assert_eq!(listed[0].reason, "WORKER_PANIC_LOOP");
    assert_eq!(listed[0].run, 2);
}

#[tokio::test]
async fn parked_jobs_page_newest_first_and_count_per_worker() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "Den"), "hash-1".to_string())
        .await
        .unwrap();
    store
        .create(worker("w2", "Attic"), "hash-2".to_string())
        .await
        .unwrap();
    for (job, minute) in [("job-a", 1), ("job-b", 2), ("job-c", 3), ("job-d", 3)] {
        store
            .record_parked_job(parked("w1", job, minute))
            .await
            .unwrap();
    }
    store
        .record_parked_job(parked("w2", "job-z", 1))
        .await
        .unwrap();

    let ids = |jobs: Vec<ParkedJob>| jobs.into_iter().map(|job| job.job_id).collect::<Vec<_>>();
    assert_eq!(
        ids(store.list_parked_jobs("w1", 2, 0).await.unwrap()),
        vec!["job-c", "job-d"]
    );
    assert_eq!(
        ids(store.list_parked_jobs("w1", 2, 2).await.unwrap()),
        vec!["job-b", "job-a"]
    );
    assert_eq!(store.parked_job_count("w1").await.unwrap(), 4);
    let counts = store.parked_job_counts().await.unwrap();
    assert_eq!(counts.get("w1"), Some(&4));
    assert_eq!(counts.get("w2"), Some(&1));
    assert_eq!(
        ids(store.recent_parked_jobs(3).await.unwrap()),
        vec!["job-c", "job-d", "job-b"]
    );
}

#[tokio::test]
async fn a_released_job_stops_counting_and_goes_once_the_worker_lets_go() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "Den"), "hash-1".to_string())
        .await
        .unwrap();
    store
        .record_parked_job(parked("w1", "job-a", 1))
        .await
        .unwrap();
    store
        .record_parked_job(parked("w1", "job-b", 2))
        .await
        .unwrap();
    let at = Utc.with_ymd_and_hms(2026, 3, 3, 0, 0, 0).unwrap();
    assert!(store.release_parked_job("w1", "job-a", at).await.unwrap());
    assert!(!store.release_parked_job("w1", "job-a", at).await.unwrap());
    assert!(!store.release_parked_job("w1", "job-x", at).await.unwrap());
    assert_eq!(store.parked_job_count("w1").await.unwrap(), 1);
    assert_eq!(
        store.parked_job_states("w1", 10).await.unwrap(),
        vec![
            ParkedJobState {
                job_id: "job-a".to_string(),
                released: true
            },
            ParkedJobState {
                job_id: "job-b".to_string(),
                released: false
            },
        ]
    );
    // Deleting only takes released rows.
    store
        .delete_released_parked_jobs("w1", &["job-a".to_string(), "job-b".to_string()])
        .await
        .unwrap();
    assert_eq!(
        store.parked_job_states("w1", 10).await.unwrap(),
        vec![ParkedJobState {
            job_id: "job-b".to_string(),
            released: false
        }]
    );
    // Parking a released job again counts it again.
    assert!(store.release_parked_job("w1", "job-b", at).await.unwrap());
    assert_eq!(
        store
            .record_parked_job(parked("w1", "job-b", 2))
            .await
            .unwrap(),
        ParkStored::Recorded
    );
    assert_eq!(store.parked_job_count("w1").await.unwrap(), 1);
}

#[tokio::test]
async fn removing_a_worker_deletes_its_parked_jobs() {
    let (store, pool) = store().await;
    store
        .create(worker("w1", "Den"), "hash-1".to_string())
        .await
        .unwrap();
    store
        .record_parked_job(parked("w1", "job-a", 1))
        .await
        .unwrap();
    store.remove("w1").await.unwrap();
    let left: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM transcode_worker_parked_jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(left, 0);
}

fn capabilities(hwaccel: &str) -> StoredWorkerCapabilities {
    let mut caps = scryer_application::transcoding::workers::WorkerCapabilities::default();
    caps.hwaccels.push(hwaccel.to_string());
    caps.to_stored().expect("encodes")
}

async fn capabilities_row(pool: &sqlx::SqlitePool) -> Option<(String, String)> {
    sqlx::query_as("SELECT digest, received_at FROM transcode_worker_capabilities")
        .fetch_optional(pool)
        .await
        .expect("read")
}

#[tokio::test]
async fn capabilities_are_written_only_when_they_change_and_go_with_the_worker() {
    let (store, pool) = store().await;
    store
        .create(worker("w1", "Basement box"), "hash-1".to_string())
        .await
        .expect("created");
    let first_at = Utc.with_ymd_and_hms(2026, 1, 2, 3, 0, 0).unwrap();
    let vaapi = capabilities("vaapi");
    assert!(
        store
            .record_capabilities("w1", vaapi.clone(), first_at)
            .await
            .expect("recorded")
    );
    let written = capabilities_row(&pool).await.expect("row");
    assert_eq!(written.0, vaapi.digest);

    // The same document again writes nothing, not even its time.
    assert!(
        !store
            .record_capabilities("w1", vaapi.clone(), first_at + Duration::hours(1))
            .await
            .expect("recorded")
    );
    assert_eq!(capabilities_row(&pool).await.expect("row"), written);

    let cuda = capabilities("cuda");
    assert!(
        store
            .record_capabilities("w1", cuda.clone(), first_at + Duration::hours(2))
            .await
            .expect("recorded")
    );
    let found = store
        .capabilities_for(&["w1".to_string(), "missing".to_string()])
        .await
        .expect("read");
    assert_eq!(found.len(), 1);
    assert_eq!(found["w1"], cuda.json);

    store.remove("w1").await.expect("removed");
    assert_eq!(capabilities_row(&pool).await, None);
}

#[tokio::test]
async fn a_worker_keeps_its_thread_setting_until_it_is_changed() {
    let (store, _pool) = store().await;
    store
        .create(worker("w1", "Basement box"), "hash-1".to_string())
        .await
        .expect("created");
    let read = |store: &TranscodeWorkerStore| {
        let store = store.clone();
        async move {
            store
                .get("w1")
                .await
                .expect("read")
                .expect("present")
                .cpu_threads
        }
    };
    assert_eq!(read(&store).await, ExecutorThreads::Automatic);
    store
        .set_cpu_threads("w1", ExecutorThreads::Count(1024))
        .await
        .expect("set");
    assert_eq!(read(&store).await, ExecutorThreads::Count(1024));
    store.rename("w1", "Loft box").await.expect("renamed");
    assert_eq!(read(&store).await, ExecutorThreads::Count(1024));
    store
        .set_cpu_threads("w1", ExecutorThreads::Automatic)
        .await
        .expect("set");
    assert_eq!(read(&store).await, ExecutorThreads::Automatic);
    let error = store
        .set_cpu_threads("nope", ExecutorThreads::Count(4))
        .await
        .expect_err("missing");
    assert_eq!(error.reason(), Some(refusal::WorkerReason::NotFound.code()));
}
