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
    for statement in [
        crate::release_migration::section("transcode_jobs"),
        // The read jobs of optical imports.
        include_str!("../../../../scryer/src/db/migrations/0422_optical_read_jobs.sql"),
        // The imports a disc import's titles join, as far as they read them.
        "CREATE TABLE imports (id TEXT PRIMARY KEY, result_json TEXT)",
        // The titles of disc imports, one open job per import and title.
        include_str!("../../../../scryer/src/db/migrations/0424_disc_import_titles.sql"),
        // The runs' table, as far as a pruned job reaches it.
        "CREATE TABLE workflow_operations (id TEXT PRIMARY KEY, transcode_job_id TEXT)",
    ]
    .into_iter()
    .flat_map(|migration| migration.split(';'))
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
        subject: TranscodeSubject::media_file(media_file_id),
        title_id: "title-synthetic".to_string(),
        facet: Some(scryer_domain::MediaFacet::Anime),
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
            remux: None,
            source_timing: None,
            scan_pending: None,
            analysis_revision: 4,
            profile: scryer_application::transcoding::record::ProfileSnapshot {
                profile_id: "profile-synthetic".to_string(),
                name: "Synthetic".to_string(),
                kind: scryer_application::transcode_profiles::TranscodeProfileKind::Remux,
                level: None,
                video: None,
                audio: None,
                expert: None,
                revision: 2,
            },
            source_format: PlannedSourceFormat::Matroska,
            video: None,
            tracks: vec![PlannedTrack::copy(0)],
            attachments: 0,
            covers: 0,
            covers_convertible: false,
            carry_covers: false,
            videotoolbox_hdr: false,
            variance_boost: false,
            hardware_quality: false,
            scryer_ffmpeg: false,
            content: None,
            stream_ids: Default::default(),
            notices: Vec::new(),
            duration_us: None,
            audio_arguments: Vec::new(),
            keep_languages: Vec::new(),
        },
        ledger: TranscodeLedger::default(),
        disc: None,
        optical: None,
        source_path: "/synthetic-library/film.mkv".to_string(),
        source_size: 4_000_000,
        output_path: None,
        output_size: None,
        output_blake3: None,
        reason: None,
        reason_facts: Vec::new(),
        detail: None,
        failure: None,
        job_run_id: Some(format!("run-of-{id}")),
        queued_by: Some("user-synthetic".to_string()),
        queued_at: at,
        started_at: None,
        updated_at: at,
        finished_at: None,
        original: None,
        started_by: JobTriggerSource::Manual,
        started_by_ref_id: None,
        placement_settle: false,
    }
}

#[tokio::test]
async fn a_rule_started_job_keeps_its_original_choice_and_rule() {
    let (store, _pool) = store().await;
    let mut rule_job = job("job-rule", "file-rule", 0);
    rule_job.original = Some(TranscodeOriginal::Delete);
    rule_job.started_by = JobTriggerSource::Rule;
    rule_job.started_by_ref_id = Some("rule-synthetic".to_string());
    assert!(store.insert_if_none_open(&rule_job).await.unwrap());
    assert!(
        store
            .insert_if_none_open(&job("job-plain", "file-plain", 1))
            .await
            .unwrap()
    );

    let read = store.get("job-rule").await.unwrap().expect("stored job");
    assert_eq!(read.original, Some(TranscodeOriginal::Delete));
    assert_eq!(read.started_by, JobTriggerSource::Rule);
    assert_eq!(read.started_by_ref_id.as_deref(), Some("rule-synthetic"));
    // A later write of the job's progress keeps what it was queued with.
    let mut running = read.clone();
    running.state = TranscodeJobState::Running;
    running.original = None;
    store.update(&running, None).await.unwrap();
    let after = store.get("job-rule").await.unwrap().expect("stored job");
    assert_eq!(after.original, Some(TranscodeOriginal::Delete));

    let mut open = store
        .open_choices_for_media_files(&[
            "file-rule".to_string(),
            "file-plain".to_string(),
            "file-none".to_string(),
        ])
        .await
        .unwrap();
    open.sort_by(|a, b| a.media_file_id.cmp(&b.media_file_id));
    assert_eq!(
        open,
        [
            TranscodeOpenChoice {
                media_file_id: "file-plain".to_string(),
                profile_id: "profile-synthetic".to_string(),
                original: None,
            },
            TranscodeOpenChoice {
                media_file_id: "file-rule".to_string(),
                profile_id: "profile-synthetic".to_string(),
                original: Some(TranscodeOriginal::Delete),
            },
        ]
    );
    // An ended job holds no choice.
    let mut ended = store.get("job-plain").await.unwrap().unwrap();
    ended.state = TranscodeJobState::Cancelled;
    ended.finished_at = Some(ended.queued_at);
    store.update(&ended, None).await.unwrap();
    let open = store
        .open_choices_for_media_files(&["file-plain".to_string()])
        .await
        .unwrap();
    assert!(open.is_empty());
}

/// Many jobs are stored in statements of many rows, across statements, and
/// each job's answer is its own: a job whose media file already holds an
/// open job, stored or earlier in the same batch, is refused.
#[tokio::test]
async fn many_jobs_are_stored_together_with_an_answer_each() {
    let (store, pool) = store().await;
    assert!(
        store
            .insert_if_none_open(&job("job-held", "file-held", 0))
            .await
            .unwrap()
    );
    let mut jobs: Vec<TranscodeJob> = (0..70)
        .map(|index| job(&format!("job-{index:02}"), &format!("file-{index:02}"), 1))
        .collect();
    // Already holding an open job, and twice in the batch.
    jobs.insert(5, job("job-again", "file-held", 2));
    jobs.insert(40, job("job-twin", "file-03", 2));
    let stored = store.insert_many_if_none_open(&jobs).await.unwrap();
    for (job, stored) in jobs.iter().zip(&stored) {
        let expected = !matches!(job.id.as_str(), "job-again" | "job-twin");
        assert_eq!(*stored, expected, "{}", job.id);
    }
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM transcode_jobs")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(count, 71);
    assert_eq!(
        store.get("job-69").await.unwrap().unwrap().title_id,
        "title-synthetic"
    );
}

/// Many jobs are changed in statements of many rows, across statements; a
/// job with no row fails the whole write and changes nothing.
#[tokio::test]
async fn many_jobs_are_changed_together_or_not_at_all() {
    let (store, _pool) = store().await;
    let jobs: Vec<TranscodeJob> = (0..70)
        .map(|index| job(&format!("job-{index:02}"), &format!("file-{index:02}"), 1))
        .collect();
    assert!(
        store
            .insert_many_if_none_open(&jobs)
            .await
            .unwrap()
            .iter()
            .all(|stored| *stored)
    );
    let changed: Vec<TranscodeJob> = jobs
        .iter()
        .map(|job| {
            let mut job = job.clone();
            job.state = TranscodeJobState::Running;
            job.worker_id = Some("worker-synthetic".to_string());
            job.run = 3;
            job
        })
        .collect();
    let mut with_missing = changed.clone();
    with_missing.insert(50, job("job-missing", "file-missing", 1));
    assert!(store.update_many(&with_missing).await.is_err());
    for job in &jobs {
        let read = store.get(&job.id).await.unwrap().unwrap();
        assert_eq!(read.state, TranscodeJobState::Queued, "{}", job.id);
        assert_eq!(read.run, 0, "{}", job.id);
    }

    // A job named twice is left as its last version.
    let mut twice = changed.clone();
    let mut last = changed[7].clone();
    last.run = 9;
    twice.push(last);
    store.update_many(&twice).await.unwrap();
    for job in &changed {
        let read = store.get(&job.id).await.unwrap().unwrap();
        assert_eq!(read.state, TranscodeJobState::Running, "{}", job.id);
        assert_eq!(read.worker_id.as_deref(), Some("worker-synthetic"));
        assert_eq!(read.run, if job.id == "job-07" { 9 } else { 3 });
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
    store.update(&ended, None).await.unwrap();
    assert!(
        store
            .insert_if_none_open(&job("job-b", "file-1", 1))
            .await
            .unwrap()
    );
}

/// A read job of an optical import: no profile and no source file.
fn optical_job(id: &str, optical_import_id: &str) -> TranscodeJob {
    use scryer_application::transcoding::jobs::{OpticalRead, OpticalReadFile};
    TranscodeJob {
        subject: TranscodeSubject::OpticalDisc {
            optical_import_id: optical_import_id.to_string(),
        },
        profile_id: String::new(),
        profile_revision: 0,
        plan: TranscodePlan::optical_read(),
        optical: Some(OpticalRead::new(
            "worker-synthetic".to_string(),
            "drive-synthetic".to_string(),
            "cd".repeat(32),
            vec![
                scryer_domain::OpticalReaderKind::FreeMkv,
                scryer_domain::OpticalReaderKind::MakeMkv,
            ],
            vec![OpticalReadFile {
                path: "BDMV/STREAM/00001.m2ts".to_string(),
                length: 6_144,
            }],
        )),
        source_path: String::new(),
        source_size: 0,
        ..job(id, "unused", 0)
    }
}

#[tokio::test]
async fn an_optical_read_reads_back_and_holds_one_open_job_per_import() {
    let (store, _pool) = store().await;
    let written = optical_job("read-a", "optical-1");
    assert!(store.insert_if_none_open(&written).await.unwrap());
    assert!(
        !store
            .insert_if_none_open(&optical_job("read-b", "optical-1"))
            .await
            .unwrap(),
        "a second open read of the import is refused"
    );
    assert!(
        store
            .insert_if_none_open(&optical_job("read-c", "optical-2"))
            .await
            .unwrap()
    );
    let read = store.get("read-a").await.unwrap().unwrap();
    assert_eq!(read, written);
    assert_eq!(
        read.optical.as_ref().map(|read| read.resource()),
        Some("drive:drive-synthetic")
    );

    let mut ended = read;
    ended.state = TranscodeJobState::Failed;
    ended.finished_at = Some(ended.queued_at);
    store.update(&ended, None).await.unwrap();
    assert_eq!(store.get("read-a").await.unwrap().unwrap(), ended);
    assert!(
        store
            .insert_if_none_open(&optical_job("read-b", "optical-1"))
            .await
            .unwrap()
    );
}

/// The writes of many jobs keep what only an optical read or a disc title's
/// job carries.
#[tokio::test]
async fn optical_and_disc_title_jobs_written_together_read_back_as_written() {
    let (store, _pool) = store().await;
    let disc_title = |id: &str, title: &str| TranscodeJob {
        subject: TranscodeSubject::DiscImport {
            import_id: "import-synthetic".to_string(),
            disc_title_id: title.to_string(),
        },
        ..job(id, "unused", 0)
    };
    let mut jobs = vec![
        optical_job("read-a", "optical-1"),
        disc_title("title-a", "00800"),
        disc_title("title-b", "00801"),
    ];
    assert_eq!(
        store.insert_many_if_none_open(&jobs).await.unwrap(),
        [true, true, true]
    );
    for job in &jobs {
        assert_eq!(store.get(&job.id).await.unwrap().as_ref(), Some(job));
    }

    for job in &mut jobs {
        job.state = TranscodeJobState::Running;
        job.run = 2;
        if let Some(read) = &mut job.optical {
            read.refused_runs = 3;
        }
    }
    store.update_many(&jobs).await.unwrap();
    for job in &jobs {
        assert_eq!(store.get(&job.id).await.unwrap().as_ref(), Some(job));
    }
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
        crc: Some(u64::MAX),
        item: None,
        blake3: None,
    });
    written.output_path = Some("/synthetic-scratch/job-a/r3-joined.mkv".to_string());
    written.output_size = Some(30);
    written.output_blake3 = Some("ab".repeat(32));
    written.reason = Some(refusal::JobReason::PassFailed.into());
    written.reason_facts = vec![
        RefusalFact::new(refusal::PASS_END_FACT, "PASS_FFMPEG_FAILED"),
        RefusalFact::new(refusal::MAX_RUNS_FACT, "3"),
    ];
    written.detail = Some("synthetic detail".to_string());
    written.failure = Some(TranscodeJobFailure {
        pass_end: scryer_application::reason_codes::StoredReason::parse("PASS_FFMPEG_FAILED"),
        exit_code: Some(-11),
    });
    written.started_at = Some(written.queued_at + Duration::minutes(1));
    written.updated_at = written.queued_at + Duration::minutes(5);
    written.finished_at = Some(written.updated_at);
    written.placement_settle = true;
    store.update(&written, None).await.unwrap();

    let mut read = store.get("job-a").await.unwrap().unwrap();
    read.reason_facts.sort_by_key(|fact| fact.key);
    let mut expected = written.clone();
    expected.reason_facts.sort_by_key(|fact| fact.key);
    assert_eq!(read, expected);
}

#[tokio::test]
async fn a_ledger_write_changes_only_the_ledger_its_count_and_the_update_time() {
    let (store, pool) = store().await;
    let mut stored = job("job-a", "file-1", 0);
    stored.state = TranscodeJobState::Running;
    stored.worker_id = Some("worker-synthetic".to_string());
    stored.run = 2;
    store.insert_if_none_open(&stored).await.unwrap();

    // Every other field differs in what is passed; none of them is written.
    let mut passed = stored.clone();
    passed.state = TranscodeJobState::Failed;
    passed.worker_id = None;
    passed.run = 9;
    passed.detail = Some("not written".to_string());
    passed.job_run_id = None;
    passed.confirmed_segments = 1;
    passed.ledger.pieces = vec![
        TranscodePiece {
            run: 2,
            segment: Some(0),
            path: "/synthetic-scratch/job-a/r2-v0.mkv".to_string(),
            size: 15,
            crc: None,
            item: None,
            blake3: None,
        },
        TranscodePiece {
            run: 2,
            segment: None,
            path: "/synthetic-scratch/job-a/r2-side.mkv".to_string(),
            size: 40,
            crc: Some(7),
            item: None,
            blake3: None,
        },
    ];
    passed.updated_at = stored.queued_at + Duration::minutes(3);
    store.update_ledger(&passed).await.unwrap();

    let mut expected = stored.clone();
    expected.confirmed_segments = 1;
    expected.ledger = passed.ledger.clone();
    expected.updated_at = passed.updated_at;
    assert_eq!(store.get("job-a").await.unwrap().unwrap(), expected);

    // A piece with no checksum leaves the field out.
    let ledger: String = sqlx::query("SELECT ledger_json FROM transcode_jobs WHERE id = 'job-a'")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get("ledger_json");
    assert_eq!(ledger.matches("\"crc\"").count(), 1);

    let mut missing = passed.clone();
    missing.id = "job-missing".to_string();
    assert!(store.update_ledger(&missing).await.is_err());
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
    done.state = TranscodeJobState::Placed;
    store.update(&done, None).await.unwrap();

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

    let placed = store
        .list(
            &TranscodeJobFilter {
                states: vec![TranscodeJobState::Placed],
                media_file_id: None,
            },
            10,
            0,
        )
        .await
        .unwrap();
    assert_eq!(placed.len(), 1);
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
    let (store, pool) = store().await;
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
            "old-placed",
            TranscodeJobState::Placed,
            Some(cutoff - Duration::days(1)),
        ),
        ("open", TranscodeJobState::Queued, None),
    ] {
        let mut row = job(id, &format!("file-{id}"), 0);
        store.insert_if_none_open(&row).await.unwrap();
        row.state = state;
        row.finished_at = finished;
        store.update(&row, None).await.unwrap();
    }
    for (run, job) in [("run-old", "old-placed"), ("run-open", "open")] {
        sqlx::query("INSERT INTO workflow_operations (id, transcode_job_id) VALUES (?, ?)")
            .bind(run)
            .bind(job)
            .execute(&pool)
            .await
            .unwrap();
    }
    assert_eq!(store.delete_ended_before(cutoff).await.unwrap(), 3);
    assert_eq!(store.delete_ended_before(cutoff).await.unwrap(), 0);
    let runs: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, transcode_job_id FROM workflow_operations ORDER BY id")
            .fetch_all(&pool)
            .await
            .unwrap();
    assert_eq!(
        runs,
        [
            ("run-old".to_string(), None),
            ("run-open".to_string(), Some("open".to_string())),
        ],
        "a pruned job's run lets go of it; another's keeps its job"
    );
    let mut left: Vec<String> = store
        .list(&TranscodeJobFilter::default(), 10, 0)
        .await
        .unwrap()
        .into_iter()
        .map(|job| job.id)
        .collect();
    left.sort();
    assert_eq!(left, ["new-refused", "open"]);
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
        assert!(!plan.contains("TEMP B-TREE"), "{sql}\nplan: {plan}");
    }
}

#[tokio::test]
async fn the_waiting_jobs_read_pages_in_queue_order_and_skips_started_and_ended_jobs() {
    let (store, _pool) = store().await;
    for (index, (state, started, by)) in [
        (TranscodeJobState::Queued, false, "user-a"),
        (TranscodeJobState::Paused, false, "user-b"),
        (TranscodeJobState::Queued, true, "user-a"),
        (TranscodeJobState::Running, true, "user-a"),
        (TranscodeJobState::Cancelled, false, "user-a"),
        (TranscodeJobState::Queued, false, "user-a"),
        (TranscodeJobState::Queued, false, "user-b"),
    ]
    .into_iter()
    .enumerate()
    {
        let mut row = job(
            &format!("job-{index}"),
            &format!("file-{index}"),
            50 - index as u32,
        );
        row.state = state;
        row.queued_by = Some(by.to_string());
        row.job_run_id = started.then(|| format!("run-{index}"));
        row.reason = (state == TranscodeJobState::Paused)
            .then(|| refusal::JobReason::PausedByOperator.into());
        row.started_by = JobTriggerSource::Manual;
        store.insert_if_none_open(&row).await.unwrap();
    }
    let ids = |jobs: Vec<WaitingTranscodeJob>| -> Vec<String> {
        jobs.into_iter().map(|job| job.id).collect()
    };
    // Queued earliest first: a later index was queued sooner.
    assert_eq!(
        ids(store.list_waiting(None, 10, 0).await.unwrap()),
        ["job-6", "job-5", "job-1", "job-0"]
    );
    assert_eq!(
        ids(store.list_waiting(None, 2, 1).await.unwrap()),
        ["job-5", "job-1"],
        "LIMIT and OFFSET page in the statement"
    );
    assert_eq!(
        ids(store.list_waiting(Some("user-a"), 10, 0).await.unwrap()),
        ["job-5", "job-0"]
    );
    for user in [None, Some("user-a"), Some("user-b"), Some("nobody")] {
        assert_eq!(
            store.count_waiting(user).await.unwrap() as usize,
            store.list_waiting(user, 100, 0).await.unwrap().len(),
            "the count covers what the list shows {user:?}"
        );
    }
    let paused = store
        .list_waiting(Some("user-b"), 10, 0)
        .await
        .unwrap()
        .into_iter()
        .find(|job| job.id == "job-1")
        .expect("paused job listed");
    assert_eq!(paused.state, TranscodeJobState::Paused);
    assert_eq!(
        paused.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PausedByOperator.code())
    );
    assert_eq!(paused.started_by, JobTriggerSource::Manual);
    assert_eq!(paused.waiting_for, None);

    let mut open_runs = store.open_job_run_ids().await.unwrap();
    open_runs.sort();
    assert_eq!(open_runs, ["run-2", "run-3"]);
}

#[tokio::test]
async fn the_waiting_jobs_read_is_served_by_its_indexes() {
    let (_store, pool) = store().await;
    for (sql, index) in [
        (
            "SELECT id FROM transcode_jobs WHERE job_run_id IS NULL AND state IN ('queued', 'paused') \
             ORDER BY queued_at ASC, id ASC LIMIT 26 OFFSET 0",
            "idx_transcode_jobs_waiting",
        ),
        (
            "SELECT id FROM transcode_jobs WHERE job_run_id IS NULL AND state IN ('queued', 'paused') \
             AND queued_by = 'user-a' ORDER BY queued_at ASC, id ASC LIMIT 26 OFFSET 0",
            "idx_transcode_jobs_waiting_by_user",
        ),
    ] {
        let plan = plan_of(&pool, sql).await;
        assert!(
            plan.split(|c: char| !(c.is_alphanumeric() || c == '_'))
                .any(|word| word == index),
            "{sql}\nplan: {plan}"
        );
        assert!(!plan.contains("TEMP B-TREE"), "{sql}\nplan: {plan}");
    }
}

/// The plan of `list_open`'s statement over 2,000 jobs, one in `open_every`
/// of them open, with the statistics `ANALYZE` gathers.
async fn open_read_plan(open_every: u32) -> String {
    let (store, pool) = store().await;
    let ended = [
        TranscodeJobState::Placed,
        TranscodeJobState::Failed,
        TranscodeJobState::Cancelled,
        TranscodeJobState::Refused,
    ];
    for index in 0..2_000u32 {
        let mut row = job(
            &format!("job-{index:04}"),
            &format!("file-{index}"),
            index % 60,
        );
        store.insert_if_none_open(&row).await.unwrap();
        if index % open_every != 0 {
            row.state = ended[(index % 4) as usize];
            store.update(&row, None).await.unwrap();
        }
    }
    sqlx::query("ANALYZE")
        .execute(&pool)
        .await
        .expect("analyzed");
    let sql = format!(
        "SELECT {JOB_COLUMNS} FROM transcode_jobs WHERE state IN {OPEN_STATES} \
         ORDER BY queued_at ASC, id ASC LIMIT 100000"
    );
    plan_of(&pool, &sql).await
}

#[tokio::test]
async fn the_open_jobs_read_never_walks_the_ended_jobs() {
    // An index on the state finds the open jobs, few or many, and only they
    // are sorted; the read runs once per process.
    for open_every in [40, 2] {
        let plan = open_read_plan(open_every).await;
        assert!(
            plan.starts_with("SEARCH transcode_jobs USING") && plan.contains("(state=?)"),
            "plan: {plan}"
        );
    }
}

#[tokio::test]
async fn run_ids_of_many_jobs_are_set_in_one_write() {
    let (store, _pool) = store().await;
    // More than one statement's worth.
    let count = 1_101u32;
    for index in 0..count {
        store
            .insert_if_none_open(&job(
                &format!("job-{index:04}"),
                &format!("file-{index}"),
                0,
            ))
            .await
            .unwrap();
    }
    let mut runs: Vec<(String, String)> = (0..count)
        .map(|index| (format!("job-{index:04}"), format!("new-run-{index}")))
        .collect();
    runs.push(("job-gone".to_string(), "new-run-gone".to_string()));
    store.set_job_run_ids(&runs).await.unwrap();
    store.set_job_run_ids(&[]).await.unwrap();

    for index in [0, 499, 500, 1_000, count - 1] {
        let read = store
            .get(&format!("job-{index:04}"))
            .await
            .unwrap()
            .unwrap();
        assert_eq!(read.job_run_id, Some(format!("new-run-{index}")));
    }
    assert!(store.get("job-gone").await.unwrap().is_none());
}

#[tokio::test]
async fn clean_stop_marks_survive_job_updates_and_are_taken_once() {
    let (store, _pool) = store().await;
    // More than one statement's worth of marks.
    let count = 501u32;
    for index in 0..count {
        store
            .insert_if_none_open(&job(
                &format!("job-{index:04}"),
                &format!("file-{index}"),
                0,
            ))
            .await
            .unwrap();
    }
    let mut ended = job("job-ended", "file-ended", 0);
    store.insert_if_none_open(&ended).await.unwrap();
    assert!(store.take_clean_stops().await.unwrap().is_empty());

    let mut marked: Vec<String> = (0..count).map(|index| format!("job-{index:04}")).collect();
    marked.push("job-ended".to_string());
    marked.push("job-gone".to_string());
    store.mark_clean_stops(&marked).await.unwrap();
    store.mark_clean_stops(&[]).await.unwrap();
    // A job update leaves the mark.
    let mut running = store.get("job-0000").await.unwrap().unwrap();
    running.state = TranscodeJobState::Running;
    store.update(&running, None).await.unwrap();
    ended.state = TranscodeJobState::Failed;
    store.update(&ended, None).await.unwrap();

    let taken = store.take_clean_stops().await.unwrap();
    assert_eq!(
        taken.len(),
        count as usize,
        "every open marked job, no ended one"
    );
    assert!(taken.contains("job-0000") && taken.contains("job-0500"));
    assert!(!taken.contains("job-ended"));
    assert!(
        store.take_clean_stops().await.unwrap().is_empty(),
        "the marks were cleared"
    );
}

#[tokio::test]
async fn a_placement_check_record_is_set_and_cleared_by_the_jobs_own_writes() {
    let (store, _pool) = store().await;
    let mut checked = job("job-a", "file-1", 0);
    let other = job("job-b", "file-2", 1);
    store.insert_if_none_open(&checked).await.unwrap();
    store.insert_if_none_open(&other).await.unwrap();

    checked.state = TranscodeJobState::Assembling;
    checked.placement_settle = true;
    store
        .update_many(std::slice::from_ref(&checked))
        .await
        .unwrap();
    let open = store.list_open(10).await.unwrap();
    let flags: Vec<(&str, bool)> = open
        .iter()
        .map(|job| (job.id.as_str(), job.placement_settle))
        .collect();
    assert_eq!(flags, vec![("job-a", true), ("job-b", false)]);

    checked.state = TranscodeJobState::Failed;
    checked.placement_settle = false;
    store.update(&checked, None).await.unwrap();
    assert!(!store.get("job-a").await.unwrap().unwrap().placement_settle);
}

#[tokio::test]
async fn subjects_of_a_page_of_jobs_are_read_in_chunks() {
    let (store, _pool) = store().await;
    // More than one statement's worth.
    let count = 501u32;
    for index in 0..count {
        let mut job = job(&format!("job-{index:04}"), &format!("file-{index}"), 0);
        job.title_id = format!("title-{index}");
        job.episode_id = (index % 2 == 1).then(|| format!("episode-{index}"));
        store.insert_if_none_open(&job).await.unwrap();
    }
    let mut ids: Vec<String> = (0..count).map(|index| format!("job-{index:04}")).collect();
    ids.push("job-gone".to_string());
    let mut subjects = store.subjects(&ids).await.unwrap();
    subjects.sort_by(|a, b| a.job_id.cmp(&b.job_id));
    assert_eq!(subjects.len(), count as usize);
    assert_eq!(subjects[0].title_id, "title-0");
    assert_eq!(subjects[0].episode_id, None);
    assert_eq!(subjects[500].title_id, "title-500");
    assert_eq!(subjects[499].episode_id.as_deref(), Some("episode-499"));
    assert!(store.subjects(&[]).await.unwrap().is_empty());
}

#[tokio::test]
async fn a_record_is_kept_beside_the_job_and_goes_with_it() {
    use scryer_application::transcoding::record::TranscodeRecord;

    let (store, _pool) = store().await;
    let mut held = job("job-record", "file-record", 1);
    held.run = 1;
    assert!(store.insert_if_none_open(&held).await.unwrap());
    assert_eq!(store.record("job-record").await.unwrap(), None);

    let mut record = TranscodeRecord::planned(&held.plan);
    record.run = 1;
    store.update(&held, Some(&record)).await.unwrap();
    assert_eq!(
        store.record("job-record").await.unwrap(),
        Some(record.clone())
    );
    // A job's own read is unchanged by its record.
    assert_eq!(store.get("job-record").await.unwrap(), Some(held.clone()));
    // A write of the job alone keeps it.
    store.update(&held, None).await.unwrap();
    assert_eq!(
        store.record("job-record").await.unwrap(),
        Some(record.clone())
    );

    // A record for a job that does not exist is not kept.
    let missing = job("job-missing", "file-missing", 1);
    let mut missing_record = TranscodeRecord::planned(&missing.plan);
    missing_record.run = missing.run;
    assert!(store.update(&missing, Some(&missing_record)).await.is_err());
    assert_eq!(store.record("job-missing").await.unwrap(), None);

    // A record for another run than the job's is refused, and the job and
    // its record stay as they were.
    let mut moved_on = held.clone();
    moved_on.run = 2;
    assert!(store.update(&moved_on, Some(&record)).await.is_err());
    assert_eq!(store.get("job-record").await.unwrap(), Some(held.clone()));
    assert_eq!(
        store.record("job-record").await.unwrap(),
        Some(record.clone())
    );

    let mut ended = held;
    ended.state = TranscodeJobState::Failed;
    ended.finished_at = Some(Utc.with_ymd_and_hms(2026, 3, 1, 13, 0, 0).unwrap());
    store.update(&ended, None).await.unwrap();
    store
        .delete_ended_before(Utc.with_ymd_and_hms(2026, 3, 2, 0, 0, 0).unwrap())
        .await
        .unwrap();
    assert_eq!(store.record("job-record").await.unwrap(), None);
}

/// Records, arguments and reports are written only for the run the job is
/// on: a late write for an earlier run leaves the later run's record as it
/// is.
#[tokio::test]
async fn record_writes_for_a_superseded_run_change_nothing() {
    use scryer_application::transcoding::jobs::plan::TranscodePass;
    use scryer_application::transcoding::record::{
        EncoderInput, RecordExecutor, ReportedFfmpeg, ReportedRun, RunArguments, RunReport,
        ToolIdentity, TranscodeRecord,
    };
    use scryer_application::transcoding::workers::FfmpegSource;

    let (store, _pool) = store().await;
    let mut held = job("job-runs", "file-runs", 1);
    held.run = 1;
    held.state = TranscodeJobState::Running;
    assert!(store.insert_if_none_open(&held).await.unwrap());
    let pass = TranscodePass {
        title: None,
        remux: None,
        source_format: PlannedSourceFormat::Matroska,
        video: None,
        tracks: Vec::new(),
        attachments: false,
        covers: false,
        stream_ids: Default::default(),
        threads: None,
        resume: None,
        opus: Default::default(),
        audio_arguments: Vec::new(),
        length_us: None,
    };
    let record_of = |run: u32| {
        TranscodeRecord::of_run(
            &held.plan,
            run,
            &pass,
            EncoderInput::run_by_scryer(&pass),
            ToolIdentity::of(RecordExecutor::SshHost, None, None),
        )
    };
    let first = record_of(1);
    store.update(&held, Some(&first)).await.unwrap();
    assert!(
        store
            .set_record_arguments(
                "job-runs",
                &RunArguments::bounded(1, vec!["-one".to_string()])
            )
            .await
            .unwrap()
    );
    let read = store.record("job-runs").await.unwrap().unwrap();
    assert_eq!(
        read.input.unwrap().arguments,
        Some(vec!["-one".to_string()])
    );

    // Run 2 starts: the job's run moves on with its record, in one write,
    // and run 1's arguments go.
    let mut next = held.clone();
    next.run = 2;
    let second = record_of(2);
    store.update(&next, Some(&second)).await.unwrap();
    assert_eq!(
        store.record("job-runs").await.unwrap(),
        Some(second.clone())
    );

    // Run 1's late writes are superseded, not errors.
    let late_report = RunReport {
        run: 1,
        reported: ReportedRun::bounded(
            vec!["-late-report".to_string()],
            false,
            ReportedFfmpeg {
                version: None,
                release: None,
                fork_level: None,
                source: FfmpegSource::Path,
            },
        ),
    };
    assert!(
        !store
            .set_record_report("job-runs", &late_report)
            .await
            .unwrap()
    );
    assert!(
        !store
            .set_record_arguments(
                "job-runs",
                &RunArguments::bounded(1, vec!["-late".to_string()])
            )
            .await
            .unwrap()
    );
    assert_eq!(store.record("job-runs").await.unwrap(), Some(second));

    // Run 2's own arguments are kept.
    assert!(
        store
            .set_record_arguments(
                "job-runs",
                &RunArguments::bounded(2, vec!["-two".to_string()])
            )
            .await
            .unwrap()
    );
    let read = store.record("job-runs").await.unwrap().unwrap();
    assert_eq!(read.run, 2);
    assert_eq!(
        read.input.unwrap().arguments,
        Some(vec!["-two".to_string()])
    );
}

/// A worker's record that never got a report reads as awaiting one while
/// its job is open, and as not reported once the job has ended.
#[tokio::test]
async fn an_ended_jobs_unreported_record_reads_as_not_reported() {
    use scryer_application::transcoding::jobs::plan::TranscodePass;
    use scryer_application::transcoding::record::{
        ArgumentsOrigin, EncoderInput, RecordExecutor, ToolIdentity, TranscodeRecord,
    };

    let (store, _pool) = store().await;
    let mut held = job("job-unreported", "file-unreported", 1);
    held.run = 1;
    held.state = TranscodeJobState::Running;
    assert!(store.insert_if_none_open(&held).await.unwrap());
    let pass = TranscodePass {
        title: None,
        remux: None,
        source_format: PlannedSourceFormat::Matroska,
        video: None,
        tracks: Vec::new(),
        attachments: false,
        covers: false,
        stream_ids: Default::default(),
        threads: None,
        resume: None,
        opus: Default::default(),
        audio_arguments: Vec::new(),
        length_us: None,
    };
    let record = TranscodeRecord::of_run(
        &held.plan,
        1,
        &pass,
        EncoderInput::awaiting_report(&pass),
        ToolIdentity::of(RecordExecutor::RemoteWorker, None, None),
    );
    store.update(&held, Some(&record)).await.unwrap();
    let origin =
        |read: Option<TranscodeRecord>| read.and_then(|read| read.input).map(|input| input.origin);
    assert_eq!(
        origin(store.record("job-unreported").await.unwrap()),
        Some(ArgumentsOrigin::AwaitingReport)
    );

    let mut failed = held.clone();
    failed.state = TranscodeJobState::Failed;
    store.update(&failed, None).await.unwrap();
    assert_eq!(
        origin(store.record("job-unreported").await.unwrap()),
        Some(ArgumentsOrigin::NotReported)
    );
}

/// A worker's report is one write beside its run's record, read into that
/// record only, and dropped when the next run's record is written.
#[tokio::test]
async fn a_workers_report_is_kept_for_its_own_run_only() {
    use scryer_application::transcoding::jobs::plan::TranscodePass;
    use scryer_application::transcoding::record::{
        ArgumentsOrigin, EncoderInput, FfmpegDistribution, RecordExecutor, ReportedFfmpeg,
        ReportedRun, RunReport, ToolIdentity, TranscodeRecord,
    };
    use scryer_application::transcoding::workers::FfmpegSource;

    let (store, _pool) = store().await;
    let mut held = job("job-report", "file-report", 1);
    held.run = 1;
    held.state = TranscodeJobState::Running;
    assert!(store.insert_if_none_open(&held).await.unwrap());
    let pass = TranscodePass {
        title: None,
        remux: None,
        source_format: PlannedSourceFormat::Matroska,
        video: None,
        tracks: Vec::new(),
        attachments: false,
        covers: false,
        stream_ids: Default::default(),
        threads: None,
        resume: None,
        opus: Default::default(),
        audio_arguments: Vec::new(),
        length_us: None,
    };
    let record_of = |run: u32| {
        TranscodeRecord::of_run(
            &held.plan,
            run,
            &pass,
            EncoderInput::awaiting_report(&pass),
            ToolIdentity::of(RecordExecutor::RemoteWorker, None, None),
        )
    };
    let report_of = |run: u32, argument: &str| RunReport {
        run,
        reported: ReportedRun::bounded(
            vec![argument.to_string()],
            false,
            ReportedFfmpeg {
                version: Some("ffmpeg version 8.0".to_string()),
                release: None,
                fork_level: None,
                source: FfmpegSource::Operator,
            },
        ),
    };

    // No record yet: a report has nothing to go beside.
    assert!(
        !store
            .set_record_report("job-report", &report_of(1, "-early"))
            .await
            .unwrap()
    );
    store.update(&held, Some(&record_of(1))).await.unwrap();
    assert!(
        store
            .set_record_report("job-report", &report_of(1, "-one"))
            .await
            .unwrap()
    );
    let read = store.record("job-report").await.unwrap().unwrap();
    let input = read.input.unwrap();
    assert_eq!(input.origin, ArgumentsOrigin::ReportedByWorker);
    assert_eq!(input.arguments, Some(vec!["-one".to_string()]));
    let tool = read.tool.unwrap();
    assert_eq!(tool.executor, RecordExecutor::RemoteWorker);
    assert_eq!(tool.distribution, FfmpegDistribution::Operator);
    assert_eq!(tool.ffmpeg_version.as_deref(), Some("ffmpeg version 8.0"));

    // Run 2 starts: run 1's report goes with its record.
    let mut next = held.clone();
    next.run = 2;
    store.update(&next, Some(&record_of(2))).await.unwrap();
    assert_eq!(
        store.record("job-report").await.unwrap(),
        Some(record_of(2))
    );
    assert!(
        !store
            .set_record_report("job-report", &report_of(1, "-late"))
            .await
            .unwrap()
    );
    assert_eq!(
        store.record("job-report").await.unwrap(),
        Some(record_of(2))
    );

    // A job that no longer exists keeps nothing.
    assert!(
        !store
            .set_record_report("job-gone", &report_of(1, "-gone"))
            .await
            .unwrap()
    );
}

fn disc_job(id: &str, import_id: &str, minute: u32) -> TranscodeJob {
    use scryer_application::transcoding::jobs::disc::{
        DiscChapter, DiscItem, DiscRemux, DiscStage, DiscTrack, DiscTrackKind, RemuxTrack,
    };
    let mut disc = job(id, "unused", minute);
    disc.subject = TranscodeSubject::DiscImport {
        import_id: import_id.to_string(),
        disc_title_id: "00800".to_string(),
    };
    disc.source_path = "/synthetic-downloads/synthetic-disc".to_string();
    disc.job_run_id = None;
    disc.disc = Some(DiscRemux {
        root: "/synthetic-downloads/synthetic-disc".to_string(),
        title_id: "00800".to_string(),
        tracks: vec![
            DiscTrack {
                kind: DiscTrackKind::Video,
                pid: 0x1011,
                coding_type: 0x24,
                codec_id: "V_MPEGH/ISO/HEVC".to_string(),
                language: None,
            },
            DiscTrack {
                kind: DiscTrackKind::Audio,
                pid: 0x1100,
                coding_type: 0x83,
                codec_id: "A_TRUEHD".to_string(),
                language: Some("eng".to_string()),
            },
        ],
        items: vec![DiscItem {
            clip_path: "BDMV/STREAM/00010.m2ts".to_string(),
            offset: 192 * 4,
            length: 192 * 1000,
            continued: Vec::new(),
            in_45k: 900,
            out_45k: 45_900,
            connection: 1,
            tracks: vec![
                RemuxTrack::Copy { stream_id: 0x1011 },
                RemuxTrack::Truehd { stream_id: 0x1100 },
            ],
            carried: None,
        }],
        chapters: vec![DiscChapter {
            at_45k: 0,
            name: None,
        }],
        forced_subtitle: None,
        stage: DiscStage::Remux,
        clip_records: [(
            "BDMV/STREAM/00010.m2ts".to_string(),
            "synthetic-record".to_string(),
        )]
        .into(),
        appended: 0,
        dolby_vision_layer: Some(0x1015),
        dvd: None,
        delivered: false,
        worker_copy: None,
        worker_title: None,
    });
    disc
}

#[tokio::test]
async fn a_disc_job_round_trips_and_its_import_holds_one_open_job() {
    let (store, pool) = store().await;
    let disc = disc_job("job-disc", "import-synthetic", 0);
    assert!(store.insert_disc_if_none_open(&disc).await.unwrap());
    assert_eq!(store.get("job-disc").await.unwrap(), Some(disc.clone()));
    // A media file job and a disc job do not stand in each other's way.
    assert!(
        store
            .insert_if_none_open(&job("job-file", "file-1", 1))
            .await
            .unwrap()
    );
    // A second open job for the same import is refused.
    assert!(
        !store
            .insert_disc_if_none_open(&disc_job("job-disc-2", "import-synthetic", 2))
            .await
            .unwrap()
    );
    // A media file's job is not a disc job.
    assert!(
        store
            .insert_disc_if_none_open(&job("job-file-2", "file-2", 3))
            .await
            .is_err()
    );
    let open: Vec<TranscodeSubject> = store
        .list_open(10)
        .await
        .unwrap()
        .into_iter()
        .map(|job| job.subject)
        .collect();
    assert_eq!(
        open,
        [
            TranscodeSubject::DiscImport {
                import_id: "import-synthetic".to_string(),
                disc_title_id: "00800".to_string(),
            },
            TranscodeSubject::media_file("file-1"),
        ]
    );
    // The stage a later write sets is kept.
    let mut encoding = disc.clone();
    encoding.disc.as_mut().unwrap().stage =
        scryer_application::transcoding::jobs::disc::DiscStage::Encode;
    store.update(&encoding, None).await.unwrap();
    assert_eq!(store.get("job-disc").await.unwrap(), Some(encoding.clone()));
    // Once it ends, the import may have another.
    let mut ended = encoding;
    ended.state = TranscodeJobState::Failed;
    ended.finished_at = Some(ended.queued_at);
    store.update(&ended, None).await.unwrap();
    assert!(
        store
            .insert_disc_if_none_open(&disc_job("job-disc-3", "import-synthetic", 4))
            .await
            .unwrap()
    );
    // The table refuses a job with no subject, or with both.
    for (media_file_id, import_id) in [(None, None), (Some("file-9"), Some("import-9"))] {
        let refused = sqlx::query(
            "INSERT INTO transcode_jobs (id, media_file_id, import_id, title_id, profile_id,
                 profile_revision, executor, state, run, failed_runs, confirmed_segments,
                 plan_json, ledger_json, source_path, source_size, queued_at, updated_at,
                 started_by)
             VALUES ('job-bad', ?, ?, 't', 'p', 1, 'remote_worker', 'queued', 0, 0, 0,
                 '{}', '{}', '/s', 1, '2026', '2026', 'manual')",
        )
        .bind(media_file_id)
        .bind(import_id)
        .execute(&pool)
        .await;
        assert!(refused.is_err(), "{media_file_id:?} {import_id:?}");
    }
    let waiting = store.list_waiting(None, 10, 0).await.unwrap();
    assert!(
        waiting
            .iter()
            .any(|job| job.subject.import_id() == Some("import-synthetic"))
    );
}

#[tokio::test]
async fn the_open_job_of_an_import_is_found_by_its_index() {
    let (_store, pool) = store().await;
    let plan = plan_of(
        &pool,
        "SELECT id FROM transcode_jobs WHERE import_id = 'import-1'
         AND state IN ('queued', 'running', 'paused', 'assembling')",
    )
    .await;
    assert!(plan.contains("idx_transcode_jobs_open_import"), "{plan}");
}
