//! Metrics the transcode workers send, re-exposed by Scryer, and the link's
//! own metrics.
//!
//! A worker sends a snapshot of its metrics now and then. Each sample is
//! re-exposed under one prefix, [`WORKER_METRIC_PREFIX`] (a worker name's own
//! `scryer_worker_` is replaced by it), with the sample's labels and a
//! `worker` label holding the worker's id. Nothing is written to the
//! database: the latest snapshot and the counting state are kept in memory.
//!
//! - A counter is cumulative since the worker's process started, and its
//!   snapshot carries that process's `boot_id`. Scryer adds the step since
//!   the last snapshot to its own counter; a new boot starts again from zero,
//!   so the exposed counter keeps rising across worker restarts. A value
//!   that goes down within one boot moves the baseline and adds nothing.
//! - A gauge is set to the sample's value. A sample of a kind Scryer does not
//!   know is exposed as a gauge.
//! - A histogram arrives as cumulative buckets with a sum and a count. The
//!   `metrics` crate records observations and cannot take buckets that were
//!   already counted, so histograms are kept here and written by
//!   [`WorkerMetricsHub::render_histograms`], whose text is appended to the
//!   recorder's exposition wherever it is rendered. Across a worker restart
//!   the buckets, count and sum of the old boot are carried, so they too
//!   only rise.
//!
//! A worker not heard from for [`STALE_AFTER`] is forgotten here, matching
//! the recorder's idle timeout for the counters and gauges, and a removed
//! worker is forgotten at once. While a worker sends snapshots every one of
//! its series is touched, so none of them idles out.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write as _;
use std::sync::Mutex;
use std::time::{Duration, Instant};

use chrono::{DateTime, Utc};
use metrics::Label;

/// The prefix of every re-exposed worker metric.
pub const WORKER_METRIC_PREFIX: &str = "scryer_transcode_worker_";
/// The prefix the worker gives its own metrics, replaced by
/// [`WORKER_METRIC_PREFIX`].
pub const WORKER_OWN_PREFIX: &str = "scryer_worker_";
/// The label naming the worker a series came from.
pub const WORKER_LABEL: &str = "worker";
/// How long a silent worker's series are kept. Matches the recorder's idle
/// timeout.
pub const STALE_AFTER: Duration = Duration::from_secs(24 * 60 * 60);

/// Workers connected to the link now.
pub const LINK_CONNECTED_WORKERS: &str = "scryer_transcode_link_connected_workers";
/// Park reports received, by worker.
pub const LINK_PARK_REPORTS: &str = "scryer_transcode_link_park_reports_total";
/// Parked jobs held, by worker.
pub const LINK_PARKED_JOBS: &str = "scryer_transcode_link_parked_jobs";
/// Metrics snapshots received, by worker.
pub const LINK_METRICS_SNAPSHOTS: &str = "scryer_transcode_link_metrics_snapshots_total";

// Bounds against an accident, far above what a worker sends.
const MAX_SAMPLES: usize = 20_000;
const MAX_SERIES_PER_WORKER: usize = 50_000;

/// The most samples of one worker's latest snapshot a diagnostics bundle
/// carries; the rest are counted.
pub const MAX_DIAGNOSTICS_WORKER_SAMPLES: usize = 5_000;
const MAX_LABELS: usize = 32;
const MAX_LABEL_VALUE: usize = 512;
const MAX_NAME: usize = 256;
const MAX_HELP: usize = 1024;
const MAX_BUCKETS: usize = 512;

/// What kind of metric a sample is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorkerMetricKind {
    Counter,
    Gauge,
    Histogram,
    Unknown,
}

impl WorkerMetricKind {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Gauge => "gauge",
            Self::Histogram => "histogram",
            Self::Unknown => "unknown",
        }
    }
}

/// One histogram bucket: observations at or below `le`, `None` being
/// `+Inf`.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkerMetricBucket {
    pub le: Option<f64>,
    pub count: u64,
}

/// One series of a snapshot, as the worker sent it.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkerMetricSample {
    pub name: String,
    pub kind: WorkerMetricKind,
    pub help: String,
    pub labels: BTreeMap<String, String>,
    /// The counter or gauge value; the sum for a histogram.
    pub value: f64,
    /// Cumulative buckets, for a histogram.
    pub buckets: Vec<WorkerMetricBucket>,
    /// Observations, for a histogram.
    pub count: Option<u64>,
}

/// A worker's metrics at one moment.
#[derive(Clone, Debug, PartialEq)]
pub struct WorkerMetricsSnapshot {
    /// Changes with every start of the worker's process.
    pub boot_id: String,
    pub seq: u64,
    /// When the worker took it, in milliseconds since the Unix epoch.
    pub taken_ms: u64,
    pub samples: Vec<WorkerMetricSample>,
}

/// The latest snapshot of one worker, for the diagnostics bundle.
#[derive(Clone, Debug, PartialEq)]
pub struct LatestWorkerMetrics {
    pub worker_id: String,
    pub received_at: DateTime<Utc>,
    pub snapshot: WorkerMetricsSnapshot,
}

/// A write to the metrics recorder that ingesting a snapshot calls for.
#[derive(Clone, Debug, PartialEq)]
pub enum RecorderWrite {
    DescribeCounter {
        name: String,
        help: String,
    },
    DescribeGauge {
        name: String,
        help: String,
    },
    Counter {
        name: String,
        labels: Vec<(String, String)>,
        increment: u64,
    },
    Gauge {
        name: String,
        labels: Vec<(String, String)>,
        value: f64,
    },
}

type SeriesKey = (String, Vec<(String, String)>);

#[derive(Clone, Debug, PartialEq)]
struct HistogramState {
    bounds: Vec<Option<f64>>,
    carried: Vec<u64>,
    carried_count: u64,
    carried_sum: f64,
    current: Vec<u64>,
    current_count: u64,
    current_sum: f64,
}

impl HistogramState {
    fn new(bounds: Vec<Option<f64>>, counts: Vec<u64>, count: u64, sum: f64) -> Self {
        Self {
            carried: vec![0; bounds.len()],
            bounds,
            carried_count: 0,
            carried_sum: 0.0,
            current: counts,
            current_count: count,
            current_sum: sum,
        }
    }

    /// Take the next value. `restarted` when the worker booted again.
    fn update(
        &mut self,
        bounds: Vec<Option<f64>>,
        counts: Vec<u64>,
        count: u64,
        sum: f64,
        restarted: bool,
    ) {
        if !same_bounds(&bounds, &self.bounds) {
            *self = Self::new(bounds, counts, count, sum);
            return;
        }
        if restarted || count < self.current_count {
            for (carried, current) in self.carried.iter_mut().zip(&self.current) {
                *carried = carried.saturating_add(*current);
            }
            self.carried_count = self.carried_count.saturating_add(self.current_count);
            self.carried_sum += self.current_sum;
        }
        self.current = counts;
        self.current_count = count;
        self.current_sum = sum;
    }
}

fn same_bounds(a: &[Option<f64>], b: &[Option<f64>]) -> bool {
    a.len() == b.len()
        && a.iter().zip(b).all(|(a, b)| match (a, b) {
            (Some(a), Some(b)) => a.to_bits() == b.to_bits(),
            (None, None) => true,
            _ => false,
        })
}

#[derive(Default)]
struct WorkerState {
    boot_id: String,
    last_seen: Option<Instant>,
    counters: HashMap<SeriesKey, f64>,
    histograms: BTreeMap<SeriesKey, HistogramState>,
    latest: Option<LatestWorkerMetrics>,
}

#[derive(Default)]
struct HubState {
    workers: HashMap<String, WorkerState>,
    /// Each exposed name's kind and help, as first seen.
    names: HashMap<String, (WorkerMetricKind, String)>,
    described: HashSet<String>,
}

/// The worker metrics held in memory.
#[derive(Default)]
pub struct WorkerMetricsHub {
    state: Mutex<HubState>,
}

/// The exposed name for a worker's metric name, or `None` when nothing of it
/// is usable.
pub fn exposed_name(name: &str) -> Option<String> {
    let rest = name.strip_prefix(WORKER_OWN_PREFIX).unwrap_or(name);
    let rest: String = rest
        .chars()
        .take(MAX_NAME)
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    let rest = rest.trim_matches('_');
    (!rest.is_empty()).then(|| format!("{WORKER_METRIC_PREFIX}{rest}"))
}

fn label_key(key: &str) -> Option<String> {
    let key: String = key
        .chars()
        .take(MAX_NAME)
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    match key.chars().next() {
        None => None,
        Some(first) if first.is_ascii_digit() => Some(format!("_{key}")),
        // Names starting `__` are reserved by Prometheus.
        Some(_) if key.starts_with("__") => None,
        Some(_) => Some(key),
    }
}

fn bounded(text: &str, max: usize) -> String {
    let text: String = text.chars().filter(|c| !c.is_control()).collect();
    if text.len() <= max {
        return text;
    }
    let mut end = max;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text[..end].to_string()
}

/// The sample's labels, cleaned, with the worker's id last under
/// [`WORKER_LABEL`] in place of any label of that name, sorted by key.
fn series_labels(
    labels: &BTreeMap<String, String>,
    worker_id: &str,
    histogram: bool,
) -> Vec<(String, String)> {
    let mut out: BTreeMap<String, String> = BTreeMap::new();
    for (key, value) in labels.iter().take(MAX_LABELS) {
        let Some(key) = label_key(key) else { continue };
        if key == WORKER_LABEL || (histogram && key == "le") {
            continue;
        }
        out.insert(key, bounded(value, MAX_LABEL_VALUE));
    }
    out.insert(WORKER_LABEL.to_string(), worker_id.to_string());
    out.into_iter().collect()
}

impl WorkerMetricsHub {
    /// Take a worker's snapshot and write what it calls for to the
    /// installed recorder.
    pub fn ingest(&self, worker_id: &str, snapshot: WorkerMetricsSnapshot) {
        let writes = self.ingest_at(worker_id, snapshot, Instant::now(), Utc::now());
        metrics::counter!(LINK_METRICS_SNAPSHOTS, WORKER_LABEL => worker_id.to_string())
            .increment(1);
        apply(writes);
    }

    /// Take a worker's snapshot as of `now`, keeping histograms and the
    /// latest snapshot, and return the counter and gauge writes it calls for.
    pub fn ingest_at(
        &self,
        worker_id: &str,
        mut snapshot: WorkerMetricsSnapshot,
        now: Instant,
        received_at: DateTime<Utc>,
    ) -> Vec<RecorderWrite> {
        snapshot.samples.truncate(MAX_SAMPLES);
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let hub = &mut *guard;
        forget_stale(&mut hub.workers, now);
        let worker = hub.workers.entry(worker_id.to_string()).or_default();
        let restarted = worker.boot_id != snapshot.boot_id;
        if restarted {
            // A new process counts from zero: every counter's baseline is
            // zero again; histograms carry their old boot's counts.
            worker.counters.clear();
            worker.boot_id = snapshot.boot_id.clone();
        }
        worker.last_seen = Some(now);
        let mut writes = Vec::new();
        for sample in &snapshot.samples {
            let Some(name) = exposed_name(&sample.name) else {
                continue;
            };
            let kind = match sample.kind {
                WorkerMetricKind::Unknown => WorkerMetricKind::Gauge,
                kind => kind,
            };
            // One kind per name: a sample that disagrees with the first is
            // left out rather than exposed twice under one name.
            let (known_kind, _) = hub
                .names
                .entry(name.clone())
                .or_insert_with(|| (kind, bounded(&sample.help, MAX_HELP)));
            if *known_kind != kind {
                continue;
            }
            let labels = series_labels(
                &sample.labels,
                worker_id,
                kind == WorkerMetricKind::Histogram,
            );
            if hub.described.insert(name.clone()) {
                let help = bounded(&sample.help, MAX_HELP);
                match kind {
                    WorkerMetricKind::Counter => writes.push(RecorderWrite::DescribeCounter {
                        name: name.clone(),
                        help,
                    }),
                    WorkerMetricKind::Gauge => writes.push(RecorderWrite::DescribeGauge {
                        name: name.clone(),
                        help,
                    }),
                    _ => {}
                }
            }
            match kind {
                WorkerMetricKind::Counter => {
                    if !sample.value.is_finite() {
                        continue;
                    }
                    let key = (name.clone(), labels.clone());
                    if !worker.counters.contains_key(&key)
                        && worker.counters.len() >= MAX_SERIES_PER_WORKER
                    {
                        continue;
                    }
                    let current = sample.value.max(0.0).floor();
                    let last = worker.counters.insert(key, current).unwrap_or(0.0);
                    // Increment even by zero, so the recorder sees the
                    // series is alive and does not idle it out.
                    let increment = if current >= last {
                        (current - last) as u64
                    } else {
                        0
                    };
                    writes.push(RecorderWrite::Counter {
                        name,
                        labels,
                        increment,
                    });
                }
                WorkerMetricKind::Gauge | WorkerMetricKind::Unknown => {
                    writes.push(RecorderWrite::Gauge {
                        name,
                        labels,
                        value: sample.value,
                    });
                }
                WorkerMetricKind::Histogram => {
                    if sample.buckets.is_empty() || sample.buckets.len() > MAX_BUCKETS {
                        continue;
                    }
                    let bounds: Vec<Option<f64>> = sample.buckets.iter().map(|b| b.le).collect();
                    let counts: Vec<u64> = sample.buckets.iter().map(|b| b.count).collect();
                    let count = sample
                        .count
                        .unwrap_or_else(|| counts.last().copied().unwrap_or(0));
                    let sum = if sample.value.is_finite() {
                        sample.value
                    } else {
                        0.0
                    };
                    let key = (name, labels);
                    let room = worker.histograms.len() < MAX_SERIES_PER_WORKER;
                    match worker.histograms.get_mut(&key) {
                        Some(state) => state.update(bounds, counts, count, sum, restarted),
                        None if room => {
                            worker
                                .histograms
                                .insert(key, HistogramState::new(bounds, counts, count, sum));
                        }
                        None => {}
                    }
                }
            }
        }
        worker.latest = Some(LatestWorkerMetrics {
            worker_id: worker_id.to_string(),
            received_at,
            snapshot,
        });
        writes
    }

    /// Forget a worker's series, as when it is removed.
    pub fn forget(&self, worker_id: &str) {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
            .workers
            .remove(worker_id);
    }

    /// The latest snapshot of every worker heard from recently, by worker id.
    pub fn latest(&self) -> Vec<LatestWorkerMetrics> {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        forget_stale(&mut guard.workers, Instant::now());
        let mut latest: Vec<_> = guard
            .workers
            .values()
            .filter_map(|worker| worker.latest.clone())
            .collect();
        latest.sort_by(|a, b| a.worker_id.cmp(&b.worker_id));
        latest
    }

    /// The workers' histograms in the Prometheus text format, to append to
    /// the recorder's exposition. Empty when there are none.
    pub fn render_histograms(&self) -> String {
        self.render_histograms_at(Instant::now())
    }

    pub fn render_histograms_at(&self, now: Instant) -> String {
        let mut guard = self
            .state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let hub = &mut *guard;
        forget_stale(&mut hub.workers, now);
        // Name to its series across workers, in a stable order.
        #[allow(clippy::type_complexity)]
        let mut families: BTreeMap<&str, Vec<(&Vec<(String, String)>, &HistogramState)>> =
            BTreeMap::new();
        for worker in hub.workers.values() {
            for ((name, labels), state) in &worker.histograms {
                families
                    .entry(name.as_str())
                    .or_default()
                    .push((labels, state));
            }
        }
        let mut out = String::new();
        for (name, mut series) in families {
            series.sort_by(|a, b| a.0.cmp(b.0));
            let help = hub
                .names
                .get(name)
                .map(|(_, help)| help.as_str())
                .unwrap_or("");
            let _ = writeln!(out, "# HELP {name} {}", escape_help(help));
            let _ = writeln!(out, "# TYPE {name} histogram");
            for (labels, state) in series {
                for (index, le) in state.bounds.iter().enumerate() {
                    let count = state.carried[index].saturating_add(state.current[index]);
                    let le = match le {
                        Some(le) => format_float(*le),
                        None => "+Inf".to_string(),
                    };
                    let _ = writeln!(out, "{name}_bucket{} {count}", label_set(labels, Some(&le)));
                }
                let sum = state.carried_sum + state.current_sum;
                let count = state.carried_count.saturating_add(state.current_count);
                let _ = writeln!(
                    out,
                    "{name}_sum{} {}",
                    label_set(labels, None),
                    format_float(sum)
                );
                let _ = writeln!(out, "{name}_count{} {count}", label_set(labels, None));
            }
        }
        out
    }
}

/// The recorder's exposition with the workers' histograms appended.
pub fn with_worker_histograms(rendered: String, hub: &WorkerMetricsHub) -> String {
    let histograms = hub.render_histograms();
    if histograms.is_empty() {
        return rendered;
    }
    let mut out = rendered;
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(&histograms);
    out
}

fn forget_stale(workers: &mut HashMap<String, WorkerState>, now: Instant) {
    workers.retain(|_, worker| {
        worker
            .last_seen
            .is_some_and(|seen| now.saturating_duration_since(seen) < STALE_AFTER)
    });
}

fn format_float(value: f64) -> String {
    if value.is_nan() {
        "NaN".to_string()
    } else if value == f64::INFINITY {
        "+Inf".to_string()
    } else if value == f64::NEG_INFINITY {
        "-Inf".to_string()
    } else {
        format!("{value}")
    }
}

fn escape_help(help: &str) -> String {
    help.replace('\\', "\\\\").replace('\n', "\\n")
}

fn escape_value(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
}

fn label_set(labels: &[(String, String)], le: Option<&str>) -> String {
    let mut parts: Vec<String> = labels
        .iter()
        .map(|(key, value)| format!("{key}=\"{}\"", escape_value(value)))
        .collect();
    if let Some(le) = le {
        parts.push(format!("le=\"{le}\""));
    }
    if parts.is_empty() {
        String::new()
    } else {
        format!("{{{}}}", parts.join(","))
    }
}

fn recorder_labels(labels: Vec<(String, String)>) -> Vec<Label> {
    labels
        .into_iter()
        .map(|(key, value)| Label::new(key, value))
        .collect()
}

/// Write `writes` to the installed recorder.
pub fn apply(writes: Vec<RecorderWrite>) {
    for write in writes {
        match write {
            RecorderWrite::DescribeCounter { name, help } => metrics::describe_counter!(name, help),
            RecorderWrite::DescribeGauge { name, help } => metrics::describe_gauge!(name, help),
            RecorderWrite::Counter {
                name,
                labels,
                increment,
            } => {
                metrics::counter!(name, recorder_labels(labels)).increment(increment);
            }
            RecorderWrite::Gauge {
                name,
                labels,
                value,
            } => {
                metrics::gauge!(name, recorder_labels(labels)).set(value);
            }
        }
    }
}

/// Set how many workers the link holds a connection from.
pub fn set_connected_workers(count: usize) {
    metrics::gauge!(LINK_CONNECTED_WORKERS).set(count as f64);
}

/// Count a park report from a worker.
pub fn count_park_report(worker_id: &str) {
    metrics::counter!(LINK_PARK_REPORTS, WORKER_LABEL => worker_id.to_string()).increment(1);
}

/// Set how many parked jobs Scryer holds for a worker.
pub fn set_parked_jobs(worker_id: &str, parked: usize) {
    metrics::gauge!(LINK_PARKED_JOBS, WORKER_LABEL => worker_id.to_string()).set(parked as f64);
}

/// Describe the link's own metrics.
pub fn describe_transcode_link_metrics() {
    metrics::describe_gauge!(
        LINK_CONNECTED_WORKERS,
        "Transcode workers the worker link holds a connection from now."
    );
    metrics::describe_counter!(
        LINK_PARK_REPORTS,
        "Parked-job reports received from each transcode worker, resends included."
    );
    metrics::describe_gauge!(
        LINK_PARKED_JOBS,
        "Parked jobs Scryer holds for each transcode worker, released ones not counted."
    );
    metrics::describe_counter!(
        LINK_METRICS_SNAPSHOTS,
        "Metrics snapshots received from each transcode worker."
    );
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;
