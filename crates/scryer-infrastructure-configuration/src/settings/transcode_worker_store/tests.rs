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
    for statement in include_str!("../../../../scryer/src/db/migrations/0392_transcode_workers.sql")
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
    {
        sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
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
        public_key: None,
        created_at: at,
        revoked_at: None,
        last_heartbeat_at: None,
        worker_version: None,
        protocol_version: None,
        protocol_min_version: None,
        ffmpeg_release: None,
        ffmpeg_binary: None,
        current_run_id: None,
        check_in: None,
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
    assert_eq!(error.validation_reason(), Some(refusal::NAME_TAKEN));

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
    assert_eq!(error.validation_reason(), Some(refusal::NAME_TAKEN));
    assert_eq!(
        store.get("w2").await.expect("read").expect("present").name,
        "Loft box"
    );
    let error = store.rename("nope", "Other").await.expect_err("missing");
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));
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
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));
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
                ffmpeg_binary: Some("jellyfin-ffmpeg".to_string()),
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
    assert_eq!(stored.ffmpeg_binary.as_deref(), Some("jellyfin-ffmpeg"));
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
    assert_eq!(error.validation_reason(), Some(refusal::LIMIT_REACHED));
    assert_eq!(store.list().await.expect("listed").len(), MAX_WORKERS);
}
