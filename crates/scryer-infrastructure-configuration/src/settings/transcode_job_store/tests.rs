use std::sync::Arc;

use chrono::{Duration, TimeZone, Utc};
use scryer_application::RefusalFact;
use scryer_application::transcoding::jobs::plan::{PlannedSourceFormat, PlannedTrack};
use scryer_application::transcoding::jobs::{TranscodePiece, TranscodePlan, refusal};
use sqlx::Row;
use sqlx::sqlite::SqlitePoolOptions;

use super::*;

async fn store() -> (TranscodeJobStore, sqlx::SqlitePool) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    for statement in include_str!("../../../../scryer/src/db/migrations/0398_transcode_jobs.sql")
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
    {
        sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
            .execute(&pool)
            .await
            .expect("transcode job schema should apply");
    }
    (
        TranscodeJobStore::new(StoreDatastore::sqlite(
            pool.clone(),
            Arc::new(tokio::sync::Mutex::new(())),
        )),
        pool,
    )
}

fn job(id: &str, media_file_id: &str, minute: u32) -> TranscodeJob {
    let at = Utc.with_ymd_and_hms(2026, 3, 1, 12, minute, 0).unwrap();
    TranscodeJob {
        id: id.to_string(),
        media_file_id: media_file_id.to_string(),
        title_id: "title-synthetic".to_string(),
        episode_id: None,
        profile_id: "profile-synthetic".to_string(),
        profile_revision: 2,
        executor: TranscodeExecutorKind::RemoteWorker,
        state: TranscodeJobState::Queued,
        worker_id: None,
        run: 0,
        failed_runs: 0,
        confirmed_segments: 0,
        plan: TranscodePlan {
            source_format: PlannedSourceFormat::Matroska,
            video: None,
            tracks: vec![PlannedTrack::Copy { stream: 0 }],
        },
        ledger: TranscodeLedger::default(),
        source_path: "/synthetic-library/film.mkv".to_string(),
        source_size: 4_000_000,
        output_path: None,
        output_size: None,
        output_blake3: None,
        reason: None,
        reason_facts: Vec::new(),
        detail: None,
        job_run_id: Some(format!("run-of-{id}")),
        queued_by: Some("user-synthetic".to_string()),
        queued_at: at,
        started_at: None,
        updated_at: at,
        finished_at: None,
    }
}

#[tokio::test]
async fn a_media_file_holds_one_open_job_and_any_number_of_ended_ones() {
    let (store, _pool) = store().await;
    assert!(
        store
            .insert_if_none_open(&job("job-a", "file-1", 0))
            .await
            .unwrap()
    );
    assert!(
        !store
            .insert_if_none_open(&job("job-b", "file-1", 1))
            .await
            .unwrap(),
        "a second open job for the file is refused"
    );
    assert!(store.get("job-b").await.unwrap().is_none());

    let mut ended = store.get("job-a").await.unwrap().unwrap();
    ended.state = TranscodeJobState::Cancelled;
    ended.finished_at = Some(ended.queued_at);
    store.update(&ended).await.unwrap();
    assert!(
        store
            .insert_if_none_open(&job("job-b", "file-1", 1))
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn every_column_reads_back_as_written() {
    let (store, _pool) = store().await;
    let mut written = job("job-a", "file-1", 0);
    store.insert_if_none_open(&written).await.unwrap();
    written.state = TranscodeJobState::Failed;
    written.worker_id = Some("worker-synthetic".to_string());
    written.run = 3;
    written.failed_runs = 3;
    written.confirmed_segments = 1;
    written.ledger.pieces.push(TranscodePiece {
        run: 3,
        segment: Some(0),
        path: "/synthetic-scratch/job-a/r3-v0.mkv".to_string(),
        size: 15,
        crc: u64::MAX,
    });
    written.output_path = Some("/synthetic-scratch/job-a/r3-joined.mkv".to_string());
    written.output_size = Some(30);
    written.output_blake3 = Some("ab".repeat(32));
    written.reason = Some(refusal::PASS_FAILED.to_string());
    written.reason_facts = vec![
        RefusalFact::new(refusal::PASS_END_FACT, "PASS_FFMPEG_FAILED"),
        RefusalFact::new(refusal::MAX_RUNS_FACT, "3"),
    ];
    written.detail = Some("synthetic detail".to_string());
    written.started_at = Some(written.queued_at + Duration::minutes(1));
    written.updated_at = written.queued_at + Duration::minutes(5);
    written.finished_at = Some(written.updated_at);
    store.update(&written).await.unwrap();

    let mut read = store.get("job-a").await.unwrap().unwrap();
    read.reason_facts.sort_by_key(|fact| fact.key);
    let mut expected = written.clone();
    expected.reason_facts.sort_by_key(|fact| fact.key);
    assert_eq!(read, expected);
}

#[tokio::test]
async fn open_jobs_read_oldest_first_and_the_list_newest_first() {
    let (store, _pool) = store().await;
    for (id, file, minute) in [
        ("job-b", "file-2", 2),
        ("job-a", "file-1", 1),
        ("job-c", "file-3", 3),
    ] {
        store
            .insert_if_none_open(&job(id, file, minute))
            .await
            .unwrap();
    }
    let mut done = store.get("job-c").await.unwrap().unwrap();
    done.state = TranscodeJobState::Assembled;
    store.update(&done).await.unwrap();

    let open: Vec<String> = store
        .list_open(10)
        .await
        .unwrap()
        .into_iter()
        .map(|job| job.id)
        .collect();
    assert_eq!(open, ["job-a", "job-b"]);

    let all: Vec<String> = store
        .list(&TranscodeJobFilter::default(), 10, 0)
        .await
        .unwrap()
        .into_iter()
        .map(|job| job.id)
        .collect();
    assert_eq!(all, ["job-c", "job-b", "job-a"]);

    let page: Vec<String> = store
        .list(&TranscodeJobFilter::default(), 1, 1)
        .await
        .unwrap()
        .into_iter()
        .map(|job| job.id)
        .collect();
    assert_eq!(page, ["job-b"]);

    let assembled = store
        .list(
            &TranscodeJobFilter {
                states: vec![TranscodeJobState::Assembled],
                media_file_id: None,
            },
            10,
            0,
        )
        .await
        .unwrap();
    assert_eq!(assembled.len(), 1);
    let of_file = store
        .list(
            &TranscodeJobFilter {
                states: Vec::new(),
                media_file_id: Some("file-2".to_string()),
            },
            10,
            0,
        )
        .await
        .unwrap();
    assert_eq!(of_file[0].id, "job-b");
}

#[tokio::test]
async fn housekeeping_deletes_only_ended_jobs_past_retention() {
    let (store, _pool) = store().await;
    let cutoff = Utc.with_ymd_and_hms(2026, 3, 2, 0, 0, 0).unwrap();
    for (id, state, finished) in [
        (
            "old-failed",
            TranscodeJobState::Failed,
            Some(cutoff - Duration::days(1)),
        ),
        (
            "old-cancelled",
            TranscodeJobState::Cancelled,
            Some(cutoff - Duration::hours(1)),
        ),
        (
            "new-refused",
            TranscodeJobState::Refused,
            Some(cutoff + Duration::hours(1)),
        ),
        (
            "old-assembled",
            TranscodeJobState::Assembled,
            Some(cutoff - Duration::days(1)),
        ),
        ("open", TranscodeJobState::Queued, None),
    ] {
        let mut row = job(id, &format!("file-{id}"), 0);
        store.insert_if_none_open(&row).await.unwrap();
        row.state = state;
        row.finished_at = finished;
        store.update(&row).await.unwrap();
    }
    assert_eq!(store.delete_ended_before(cutoff).await.unwrap(), 2);
    assert_eq!(store.delete_ended_before(cutoff).await.unwrap(), 0);
    let mut left: Vec<String> = store
        .list(&TranscodeJobFilter::default(), 10, 0)
        .await
        .unwrap()
        .into_iter()
        .map(|job| job.id)
        .collect();
    left.sort();
    assert_eq!(left, ["new-refused", "old-assembled", "open"]);
}

async fn plan_of(pool: &sqlx::SqlitePool, sql: &str) -> String {
    sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}")))
        .fetch_all(pool)
        .await
        .expect("explained")
        .iter()
        .map(|row| row.get::<String, _>("detail"))
        .collect::<Vec<_>>()
        .join(" | ")
}

#[tokio::test]
async fn the_queue_list_and_purge_reads_are_served_by_indexes() {
    let (_store, pool) = store().await;
    for (sql, index) in [
        (
            "SELECT id FROM transcode_jobs WHERE state IN ('queued', 'running', 'paused', 'assembling') ORDER BY queued_at ASC, id ASC LIMIT 10",
            "idx_transcode_jobs_state_listing",
        ),
        (
            "SELECT id FROM transcode_jobs ORDER BY queued_at DESC, id DESC LIMIT 10 OFFSET 0",
            "idx_transcode_jobs_listing",
        ),
        (
            "SELECT id FROM transcode_jobs WHERE media_file_id = 'file-1' ORDER BY queued_at DESC, id DESC LIMIT 10",
            "idx_transcode_jobs_media_file_listing",
        ),
        (
            "SELECT id FROM transcode_jobs WHERE state IN ('failed') ORDER BY queued_at DESC, id DESC LIMIT 10",
            "idx_transcode_jobs_state_listing",
        ),
        (
            "SELECT id FROM transcode_jobs WHERE state IN ('failed', 'refused', 'cancelled') AND finished_at < '2026' LIMIT 500",
            "idx_transcode_jobs_ended",
        ),
    ] {
        let plan = plan_of(&pool, sql).await;
        assert!(plan.contains(index), "{sql}\nplan: {plan}");
        // The queue's open jobs are read once per process and sorted then;
        // every other read is in index order.
        let read_once = sql.contains("'assembling'");
        assert!(
            read_once || !plan.contains("TEMP B-TREE"),
            "{sql}\nplan: {plan}"
        );
    }
}
