use std::time::{Duration, Instant};

use super::*;

/// 2026-01-02T03:04:05Z in Unix milliseconds.
const TIME_MS: u64 = 1_767_323_045_000;

fn source(id: &str) -> WorkerLogSource {
    WorkerLogSource {
        worker_id: id.to_string(),
        worker_name: "Basement box".to_string(),
    }
}

fn record(message: &str) -> WorkerLogRecord {
    WorkerLogRecord {
        time_ms: TIME_MS,
        level: WorkerLogLevel::Info,
        source: WorkerLogOrigin::Worker,
        target: "scryer_transcode::job".to_string(),
        message: message.to_string(),
        job: None,
        run: None,
        fields: Vec::new(),
    }
}

fn batch(count: usize) -> WorkerLogBatch {
    WorkerLogBatch {
        records: (0..count).map(|n| record(&format!("line {n}"))).collect(),
        dropped: 0,
    }
}

/// Batches of the largest size that together use up a fresh burst.
const BURST_BATCHES: usize = RATE_BURST as usize / MAX_BATCH_RECORDS;

#[test]
fn control_and_invisible_characters_are_replaced() {
    let (text, cut) = neutralised(
        "ok\n2026-01-01T00:00:00Z ERROR scryer: forged\r\u{1b}[31mred\u{202E}gnp.exe\u{2028}x\tend",
        1000,
    );
    assert!(!cut);
    assert!(!text.chars().any(|c| c.is_control()));
    assert!(!text.contains('\u{202E}') && !text.contains('\u{2028}'));
    assert!(text.starts_with("ok\u{FFFD}2026"));
    assert!(text.ends_with("x end"));
}

#[test]
fn a_record_is_cut_to_its_bounds() {
    // A multi-byte character straddling the bound is left out whole.
    let mut big = record(&format!("{}é", "m".repeat(MAX_MESSAGE_BYTES - 1)));
    big.target = "t".repeat(MAX_TARGET_BYTES + 1);
    big.job = Some("job-1/../9".to_string());
    big.run = Some(3);
    big.fields = (0..MAX_FIELDS + 4)
        .map(|n| (format!("Key {n}!"), "v".repeat(MAX_FIELD_VALUE_BYTES + 1)))
        .collect();
    let clean = clean_record(big);
    assert!(clean.truncated);
    assert_eq!(clean.message.len(), MAX_MESSAGE_BYTES - 1);
    assert_eq!(clean.target.len(), MAX_TARGET_BYTES);
    assert_eq!(
        clean.job, None,
        "a malformed job id is left out, not repaired"
    );
    assert_eq!(clean.run, Some(3));
    assert_eq!(clean.fields.split(' ').count(), MAX_FIELDS);
    assert!(clean.fields.starts_with("key0="));

    let mut long_job = record("job");
    long_job.job = Some("j".repeat(MAX_JOB_ID_BYTES + 1));
    assert_eq!(clean_record(long_job).job, None);
    let mut good_job = record("job");
    good_job.job = Some("job_1-a".to_string());
    assert_eq!(clean_record(good_job).job.as_deref(), Some("job_1-a"));

    let small = clean_record(record("fine"));
    assert!(!small.truncated);
    assert_eq!(small.time, "2026-01-02T03:04:05.000Z");

    let mut far = record("far");
    far.time_ms = u64::MAX;
    assert_eq!(clean_record(far).time, "unknown");
}

#[cfg(feature = "runtime-diagnostics")]
#[test]
fn private_fields_are_redacted_and_plain_ones_kept() {
    let mut with_fields = record("fields");
    with_fields.fields = vec![
        ("api_key".to_string(), "sk-canary-123".to_string()),
        ("path".to_string(), "/home/someone/movie.mkv".to_string()),
        ("host".to_string(), "nas.example".to_string()),
        ("frame".to_string(), "1200".to_string()),
    ];
    let clean = clean_record(with_fields);
    assert!(!clean.fields.contains("sk-canary-123"));
    assert!(!clean.fields.contains("/home/someone"));
    assert!(!clean.fields.contains("nas.example"));
    assert!(clean.fields.contains(&format!("api_key={REDACTED}")));
    assert!(clean.fields.contains("frame=1200"));
}

#[test]
fn a_batch_beyond_the_limit_is_cut() {
    let intake = WorkerLogIntake::default();
    let outcome = intake.ingest(&source("w1"), batch(MAX_BATCH_RECORDS + 7), Instant::now());
    assert_eq!(outcome.written, MAX_BATCH_RECORDS);
    assert_eq!(outcome.dropped_batch_overflow, 7);
    assert_eq!(outcome.dropped_rate_limited, 0);
}

#[test]
fn each_worker_has_its_own_rate_and_it_refills() {
    let intake = WorkerLogIntake::default();
    let start = Instant::now();
    let mut written = 0;
    for _ in 0..BURST_BATCHES {
        written += intake
            .ingest(&source("w1"), batch(MAX_BATCH_RECORDS), start)
            .written;
    }
    assert_eq!(written, RATE_BURST as usize);
    let outcome = intake.ingest(&source("w1"), batch(10), start);
    assert_eq!(outcome.written, 0);
    assert_eq!(outcome.dropped_rate_limited, 10);

    // Another worker is not held back by the first.
    assert_eq!(intake.ingest(&source("w2"), batch(10), start).written, 10);

    // One second refills the sustained rate, no more.
    let later = start + Duration::from_secs(1);
    let mut written = 0;
    let mut limited = 0;
    for _ in 0..3 {
        let outcome = intake.ingest(&source("w1"), batch(MAX_BATCH_RECORDS), later);
        written += outcome.written;
        limited += outcome.dropped_rate_limited;
    }
    assert_eq!(written, RATE_PER_SECOND as usize);
    assert_eq!(limited, 3 * MAX_BATCH_RECORDS - RATE_PER_SECOND as usize);
}

#[test]
fn drops_are_reported_once_per_interval_not_per_record() {
    let intake = WorkerLogIntake::default();
    let start = Instant::now();
    for _ in 0..BURST_BATCHES - 1 {
        intake.ingest(&source("w1"), batch(MAX_BATCH_RECORDS), start);
    }
    let first = intake.ingest(&source("w1"), batch(MAX_BATCH_RECORDS + 1), start);
    assert!(first.drop_report_written, "the first drops are reported");
    for step in 1..30 {
        let outcome = intake.ingest(
            &source("w1"),
            batch(MAX_BATCH_RECORDS + 1),
            start + Duration::from_secs(step),
        );
        assert!(
            !outcome.drop_report_written,
            "no second report within the interval"
        );
    }
    let next = intake.ingest(
        &source("w1"),
        batch(MAX_BATCH_RECORDS + 1),
        start + DROP_REPORT_INTERVAL,
    );
    assert!(
        next.drop_report_written,
        "one report once the interval passes"
    );

    let clean = intake.ingest(&source("w3"), batch(3), start);
    assert!(
        !clean.drop_report_written,
        "nothing dropped, nothing reported"
    );

    // Drops the worker reports itself are reported the same way.
    let mut own = batch(1);
    own.dropped = 12;
    let outcome = intake.ingest(&source("w4"), own, start);
    assert_eq!(outcome.dropped_by_worker, 12);
    assert!(outcome.drop_report_written);
}

#[test]
fn the_worker_identity_comes_from_the_link_only() {
    let intake = WorkerLogIntake::default();
    let mut claim = record("hello");
    claim.fields = vec![("worker_id".to_string(), "someone-else".to_string())];
    claim.target = "scryer::auth".to_string();
    let clean = clean_record(claim.clone());
    // A claimed identity stays inside the quoted worker fields and target.
    // Without the sanitizer's field classes every value is redacted.
    let expected = if cfg!(feature = "runtime-diagnostics") {
        "worker_id=someone-else".to_string()
    } else {
        format!("worker_id={REDACTED}")
    };
    assert_eq!(clean.fields, expected);
    assert_eq!(clean.target, "scryer::auth");
    let outcome = intake.ingest(
        &source("w1"),
        WorkerLogBatch {
            records: vec![claim],
            dropped: 0,
        },
        Instant::now(),
    );
    assert_eq!(outcome.written, 1);
}
