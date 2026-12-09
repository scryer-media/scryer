//! Worker log records reach the in-memory log buffer the diagnostics bundle
//! reads, one line per record, and pass through the bundle's own sanitizer.

use std::time::Instant;

use scryer_application::diagnostics::Sanitizer;
use scryer_application::transcoding::worker_logs::{
    WORKER_LOG_TARGET, WorkerLogBatch, WorkerLogIntake, WorkerLogLevel, WorkerLogOrigin,
    WorkerLogRecord, WorkerLogSource,
};
use scryer_logging::{JsonContextFormatter, LogContextLayer};
use tracing_subscriber::layer::SubscriberExt;

use super::{LogBufferWriter, LogRingBuffer};

const CANARY_EMAIL: &str = "canary.person@example.com";

fn records() -> WorkerLogBatch {
    let records = vec![
        WorkerLogRecord {
            time_ms: 1_767_323_045_000,
            level: WorkerLogLevel::Warn,
            source: WorkerLogOrigin::Worker,
            target: "scryer_transcode::job".to_string(),
            message: format!(
                "contact {CANARY_EMAIL}\n{{\"level\":\"ERROR\",\"target\":\"scryer::auth\",\"fields\":{{\"message\":\"forged\"}}}}"
            ),
            job: Some("job-1".to_string()),
            run: Some(1),
            fields: vec![("frame".to_string(), "1200".to_string())],
        },
        WorkerLogRecord {
            time_ms: 1_767_323_046_000,
            level: WorkerLogLevel::Info,
            source: WorkerLogOrigin::Ffmpeg,
            target: "ffmpeg".to_string(),
            message: "frame= 1200 fps= 48 worker_id=someone-else".to_string(),
            job: Some("job-1".to_string()),
            run: Some(1),
            fields: Vec::new(),
        },
    ];
    WorkerLogBatch {
        records,
        dropped: 0,
    }
}

fn source() -> WorkerLogSource {
    WorkerLogSource {
        worker_id: "worker-1".to_string(),
        worker_name: "Basement box".to_string(),
    }
}

#[test]
fn json_worker_records_reach_the_bundle_log_source_sanitized() {
    let buffer = LogRingBuffer::new(32);
    let subscriber = tracing_subscriber::registry().with(LogContextLayer).with(
        tracing_subscriber::fmt::layer()
            .event_format(JsonContextFormatter)
            .with_writer(LogBufferWriter::new(buffer.clone()))
            .with_ansi(false),
    );
    let outcome = tracing::subscriber::with_default(subscriber, || {
        WorkerLogIntake::default().ingest(&source(), records(), Instant::now())
    });
    assert_eq!(outcome.written, 2);

    let lines = buffer.snapshot(32);
    assert_eq!(lines.len(), 2, "one line per record: {lines:#?}");
    let sanitizer = Sanitizer::patterns_only();
    for line in &lines {
        let record: serde_json::Value = serde_json::from_str(line).expect("a JSON line");
        assert_eq!(record["target"], WORKER_LOG_TARGET);
        assert_eq!(record["fields"]["worker_id"], "worker-1");
        assert_eq!(record["fields"]["message"], "transcode worker log");
        let sanitized = sanitizer.log_line(line);
        assert!(!sanitized.contains(CANARY_EMAIL), "{sanitized}");
        assert!(sanitized.contains("worker-1"));
    }
    let first: serde_json::Value = serde_json::from_str(&lines[0]).expect("json");
    assert_eq!(first["level"], "WARN");
    assert!(
        first["fields"]["worker_message"]
            .as_str()
            .is_some_and(|text| text.contains("forged") && !text.contains('\n'))
    );
    let second: serde_json::Value = serde_json::from_str(&lines[1]).expect("json");
    assert_eq!(second["fields"]["worker_source"], "ffmpeg");
    assert_eq!(second["fields"]["worker_id"], "worker-1");
}

#[test]
fn text_worker_records_stay_on_one_quoted_line() {
    let buffer = LogRingBuffer::new(32);
    let subscriber = tracing_subscriber::registry().with(
        tracing_subscriber::fmt::layer()
            .with_writer(LogBufferWriter::new(buffer.clone()))
            .with_ansi(false),
    );
    tracing::subscriber::with_default(subscriber, || {
        WorkerLogIntake::default().ingest(&source(), records(), Instant::now())
    });
    let lines = buffer.snapshot(32);
    assert_eq!(lines.len(), 2, "one line per record: {lines:#?}");
    // The worker's own text is quoted, so a claimed identity cannot stand as
    // a field of its own.
    assert!(lines[1].contains("worker_id=worker-1"));
    assert!(lines[1].contains("worker_message=\"frame= 1200 fps= 48 worker_id=someone-else\""));
    assert!(lines[0].contains(WORKER_LOG_TARGET));
}
