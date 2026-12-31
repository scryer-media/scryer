//! Log records sent by remote transcode workers, written into Scryer's own
//! logging so they appear wherever Scryer's logs go: standard output, the
//! in-memory buffer, the log file and so the diagnostics bundle, which reads
//! the buffer and the file and sanitizes every line the same way.
//!
//! Worker text is untrusted. It is never used as a format string, its control
//! and invisible formatting characters are replaced, every worker-supplied
//! string is written quoted under its own field, and the worker's identity
//! comes only from the link that authenticated it, never from a record. The
//! bounds here hold whatever the sender claims. Nothing is written to the
//! database.

use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{DateTime, SecondsFormat, Utc};
use serde::Deserialize;

use crate::AppUseCase;

/// The target every worker record is written under.
pub const WORKER_LOG_TARGET: &str = "scryer::transcode_worker";
// The bounds below are the worker link's own (`link::log`); a record is cut
// to them rather than refused. Lengths are in bytes, cut at a character
// boundary.
/// Records accepted from one batch; the rest are dropped.
pub const MAX_BATCH_RECORDS: usize = 256;
/// The largest batch body the link endpoint reads.
pub const MAX_BATCH_BYTES: usize = 512 * 1024;
/// A message is cut to this many bytes.
pub const MAX_MESSAGE_BYTES: usize = 4096;
/// A target is cut to this many bytes.
pub const MAX_TARGET_BYTES: usize = 64;
/// Fields kept per record; the rest are dropped.
pub const MAX_FIELDS: usize = 8;
/// A field name is cut to this many bytes.
pub const MAX_FIELD_KEY_BYTES: usize = 32;
/// A field value is cut to this many bytes.
pub const MAX_FIELD_VALUE_BYTES: usize = 256;
/// The longest job id kept; a longer or malformed one is left out.
pub const MAX_JOB_ID_BYTES: usize = 128;
/// A worker id is cut to this many bytes.
const MAX_WORKER_ID_BYTES: usize = 64;
/// A worker name is cut to this many bytes.
const MAX_WORKER_NAME_BYTES: usize = 64;
/// Records one worker may send in a burst.
pub const RATE_BURST: f64 = 8192.0;
/// Records per second one worker may sustain.
pub const RATE_PER_SECOND: f64 = 500.0;
/// Drops for a worker are reported at most once per this interval.
pub const DROP_REPORT_INTERVAL: Duration = Duration::from_secs(60);
/// Rate state is kept for at most this many workers; idle ones go first.
const MAX_TRACKED_WORKERS: usize = 1024;
/// Stands in for a field value whose name marks it as private.
pub const REDACTED: &str = "<redacted>";

/// A worker's log level.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerLogLevel {
    Error,
    Warn,
    Info,
    Debug,
    Trace,
    /// A level a newer worker knows; written as the least severe.
    #[serde(other)]
    Unknown,
}

/// What produced a worker's record.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkerLogOrigin {
    /// The worker itself.
    #[default]
    Worker,
    /// A line of ffmpeg's standard error.
    Ffmpeg,
    /// An origin a newer worker knows.
    #[serde(other)]
    Unknown,
}

impl WorkerLogOrigin {
    fn as_str(self) -> &'static str {
        match self {
            Self::Worker => "worker",
            Self::Ffmpeg => "ffmpeg",
            Self::Unknown => "unknown",
        }
    }
}

/// One record as a worker sent it.
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct WorkerLogRecord {
    /// Unix milliseconds on the worker's clock.
    pub time_ms: u64,
    pub level: WorkerLogLevel,
    #[serde(default)]
    pub source: WorkerLogOrigin,
    pub target: String,
    pub message: String,
    #[serde(default)]
    pub job: Option<String>,
    #[serde(default)]
    pub run: Option<u32>,
    #[serde(default)]
    pub fields: Vec<(String, String)>,
}

/// One batch as a worker sent it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct WorkerLogBatch {
    pub records: Vec<WorkerLogRecord>,
    /// Records the worker dropped itself since its last accepted batch.
    #[serde(default)]
    pub dropped: u64,
}

/// The worker a batch came from, as the link authenticated it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorkerLogSource {
    pub worker_id: String,
    pub worker_name: String,
}

/// What happened to a batch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct WorkerLogOutcome {
    pub written: usize,
    pub dropped_batch_overflow: usize,
    pub dropped_rate_limited: usize,
    /// Records the worker said it dropped before sending.
    pub dropped_by_worker: u64,
    /// Written records that had something cut to fit.
    pub truncated: usize,
    /// Whether this batch wrote the worker's periodic drop report.
    pub drop_report_written: bool,
}

#[derive(Default)]
struct DropTally {
    batch_overflow: u64,
    rate_limited: u64,
    by_worker: u64,
    truncated: u64,
}

impl DropTally {
    fn is_empty(&self) -> bool {
        self.batch_overflow == 0
            && self.rate_limited == 0
            && self.by_worker == 0
            && self.truncated == 0
    }
}

struct WorkerState {
    tokens: f64,
    refilled_at: Instant,
    last_report: Option<Instant>,
    pending: DropTally,
}

/// Holds the per-worker rate and drop counts. In memory only.
#[derive(Default)]
pub struct WorkerLogIntake {
    workers: Mutex<HashMap<String, WorkerState>>,
}

/// A record cut to its bounds and with its text neutralised.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CleanWorkerLogRecord {
    pub time: String,
    pub level: WorkerLogLevel,
    pub target: String,
    pub message: String,
    pub job: Option<String>,
    pub run: Option<u32>,
    pub fields: String,
    pub source: WorkerLogOrigin,
    pub truncated: bool,
}

/// Replace control and invisible formatting characters, then cut to `max`
/// bytes at a character boundary. Returns whether anything was cut.
pub fn neutralised(text: &str, max: usize) -> (String, bool) {
    let mut out = String::with_capacity(text.len().min(max));
    for c in text.chars() {
        let c = match c {
            '\t' => ' ',
            c if c.is_control() || is_invisible_format(c) => '\u{FFFD}',
            c => c,
        };
        if out.len() + c.len_utf8() > max {
            return (out, true);
        }
        out.push(c);
    }
    (out, false)
}

/// Keep the characters `keep` allows, cut to `max` bytes. Returns whether
/// anything was left out.
fn kept_ascii(text: &str, max: usize, keep: impl Fn(char) -> bool) -> (String, bool) {
    let out: String = text.chars().filter(|c| keep(*c)).take(max).collect();
    let cut = out.len() != text.len();
    (out, cut)
}

/// A job id as the link accepts it: 1 to [`MAX_JOB_ID_BYTES`] of
/// `[A-Za-z0-9_-]`.
fn valid_job_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= MAX_JOB_ID_BYTES
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_'))
}

/// Characters that change how text displays without showing: bidirectional
/// overrides and isolates, zero-width characters, line and paragraph
/// separators, and the byte order mark.
fn is_invisible_format(c: char) -> bool {
    matches!(
        c,
        '\u{200B}'..='\u{200F}'
            | '\u{2028}'..='\u{202E}'
            | '\u{2060}'..='\u{2069}'
            | '\u{FEFF}'
            | '\u{061C}'
    )
}

/// Cut a record to the link's bounds. The target keeps `[A-Za-z0-9_:-]`;
/// field names keep `[A-Za-z0-9_]`, lower-cased; a job id that is not one
/// the link accepts is left out. A field whose name marks it as private, a
/// location or an address has its value replaced, as the diagnostics bundle
/// would.
pub fn clean_record(record: WorkerLogRecord) -> CleanWorkerLogRecord {
    let mut cuts = 0usize;
    let mut cut = |(text, was_cut): (String, bool)| {
        cuts += usize::from(was_cut);
        text
    };
    let target = cut(kept_ascii(&record.target, MAX_TARGET_BYTES, |c| {
        c.is_ascii_alphanumeric() || matches!(c, '_' | ':' | '-')
    }));
    let message = cut(neutralised(&record.message, MAX_MESSAGE_BYTES));
    let job = record.job.filter(|id| valid_job_id(id));
    let mut truncated = record.fields.len() > MAX_FIELDS;
    let mut fields = Vec::new();
    for (name, value) in record.fields.into_iter().take(MAX_FIELDS) {
        let name = cut(kept_ascii(&name, MAX_FIELD_KEY_BYTES, |c| {
            c.is_ascii_alphanumeric() || c == '_'
        }))
        .to_ascii_lowercase();
        if name.is_empty() {
            continue;
        }
        let value = if plain_field(&name) {
            cut(neutralised(&value, MAX_FIELD_VALUE_BYTES))
        } else {
            REDACTED.to_string()
        };
        fields.push(format!("{name}={value}"));
    }
    truncated |= cuts > 0;
    let time = i64::try_from(record.time_ms)
        .ok()
        .and_then(DateTime::<Utc>::from_timestamp_millis)
        .map_or_else(
            || "unknown".to_string(),
            |time| time.to_rfc3339_opts(SecondsFormat::Millis, true),
        );
    CleanWorkerLogRecord {
        time,
        level: record.level,
        target,
        message,
        job,
        run: record.run,
        fields: fields.join(" "),
        source: record.source,
        truncated,
    }
}

/// Whether a field's name says nothing private about its value, by the same
/// rule the diagnostics bundle applies to named fields.
#[cfg(feature = "runtime-diagnostics")]
fn plain_field(name: &str) -> bool {
    use crate::diagnostics::sanitize::{FieldClass, classify_field};
    classify_field(name) == FieldClass::Plain
}

/// Without the diagnostics rules every value is treated as private.
#[cfg(not(feature = "runtime-diagnostics"))]
fn plain_field(_name: &str) -> bool {
    false
}

macro_rules! worker_event {
    ($level:expr, $source:expr, $record:expr) => {
        tracing::event!(
            target: "scryer::transcode_worker",
            $level,
            worker_id = %$source.worker_id,
            worker_name = ?$source.worker_name,
            worker_time = %$record.time,
            worker_target = ?$record.target,
            job_id = $record.job.as_deref().unwrap_or(""),
            run = $record.run,
            worker_source = $record.source.as_str(),
            worker_fields = ?$record.fields,
            worker_message = ?$record.message,
            "transcode worker log"
        )
    };
}

fn write_record(source: &WorkerLogSource, record: &CleanWorkerLogRecord) {
    use tracing::Level;
    match record.level {
        WorkerLogLevel::Error => worker_event!(Level::ERROR, source, record),
        WorkerLogLevel::Warn => worker_event!(Level::WARN, source, record),
        WorkerLogLevel::Info => worker_event!(Level::INFO, source, record),
        WorkerLogLevel::Debug => worker_event!(Level::DEBUG, source, record),
        WorkerLogLevel::Trace | WorkerLogLevel::Unknown => {
            worker_event!(Level::TRACE, source, record)
        }
    }
}

impl WorkerLogIntake {
    /// Bound, neutralise and write one batch from `source` as of `now`.
    pub fn ingest(
        &self,
        source: &WorkerLogSource,
        batch: WorkerLogBatch,
        now: Instant,
    ) -> WorkerLogOutcome {
        let source = WorkerLogSource {
            worker_id: neutralised(&source.worker_id, MAX_WORKER_ID_BYTES).0,
            worker_name: neutralised(&source.worker_name, MAX_WORKER_NAME_BYTES).0,
        };
        let records = batch.records;
        let mut outcome = WorkerLogOutcome {
            dropped_batch_overflow: records.len().saturating_sub(MAX_BATCH_RECORDS),
            dropped_by_worker: batch.dropped,
            ..WorkerLogOutcome::default()
        };
        let offered = records.len().min(MAX_BATCH_RECORDS);
        let allowed = self.take_tokens(&source.worker_id, offered, now);
        outcome.dropped_rate_limited = offered - allowed;

        for record in records.into_iter().take(allowed) {
            let record = clean_record(record);
            if record.truncated {
                outcome.truncated += 1;
            }
            write_record(&source, &record);
            outcome.written += 1;
        }
        outcome.drop_report_written = self.tally_and_report(&source, outcome, now);
        outcome
    }

    fn take_tokens(&self, worker_id: &str, wanted: usize, now: Instant) -> usize {
        let mut workers = self
            .workers
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        if !workers.contains_key(worker_id) && workers.len() >= MAX_TRACKED_WORKERS {
            // Forget the worker idle longest; its bucket would have refilled.
            if let Some(oldest) = workers
                .iter()
                .filter(|(_, state)| state.pending.is_empty())
                .min_by_key(|(_, state)| state.refilled_at)
                .map(|(id, _)| id.clone())
            {
                workers.remove(&oldest);
            }
        }
        let state = workers
            .entry(worker_id.to_string())
            .or_insert_with(|| WorkerState {
                tokens: RATE_BURST,
                refilled_at: now,
                last_report: None,
                pending: DropTally::default(),
            });
        let elapsed = now
            .saturating_duration_since(state.refilled_at)
            .as_secs_f64();
        state.tokens = (state.tokens + elapsed * RATE_PER_SECOND).min(RATE_BURST);
        state.refilled_at = now;
        let allowed = (state.tokens.floor() as usize).min(wanted);
        state.tokens -= allowed as f64;
        allowed
    }

    fn tally_and_report(
        &self,
        source: &WorkerLogSource,
        outcome: WorkerLogOutcome,
        now: Instant,
    ) -> bool {
        let mut workers = self
            .workers
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let Some(state) = workers.get_mut(&source.worker_id) else {
            return false;
        };
        state.pending.batch_overflow += outcome.dropped_batch_overflow as u64;
        state.pending.rate_limited += outcome.dropped_rate_limited as u64;
        state.pending.by_worker = state
            .pending
            .by_worker
            .saturating_add(outcome.dropped_by_worker);
        state.pending.truncated += outcome.truncated as u64;
        if state.pending.is_empty() {
            return false;
        }
        let due = state
            .last_report
            .is_none_or(|at| now.saturating_duration_since(at) >= DROP_REPORT_INTERVAL);
        if !due {
            return false;
        }
        let pending = std::mem::take(&mut state.pending);
        state.last_report = Some(now);
        drop(workers);
        tracing::warn!(
            worker_id = %source.worker_id,
            worker_name = ?source.worker_name,
            dropped_batch_overflow = pending.batch_overflow,
            dropped_rate_limited = pending.rate_limited,
            dropped_by_worker = pending.by_worker,
            truncated = pending.truncated,
            "transcode worker log records were dropped or cut to fit"
        );
        true
    }
}

impl AppUseCase {
    /// Write a batch of a worker's log records into Scryer's logs. Called by
    /// the link once it exists, with the worker it authenticated.
    pub fn ingest_transcode_worker_logs(
        &self,
        source: &WorkerLogSource,
        batch: WorkerLogBatch,
    ) -> WorkerLogOutcome {
        self.services
            .config
            .transcode_worker_logs
            .ingest(source, batch, Instant::now())
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;
