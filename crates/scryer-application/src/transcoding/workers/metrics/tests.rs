use super::*;

fn counter(name: &str, value: f64) -> WorkerMetricSample {
    WorkerMetricSample {
        name: name.to_string(),
        kind: WorkerMetricKind::Counter,
        help: "Passes ended.".to_string(),
        labels: BTreeMap::from([("end".to_string(), "done".to_string())]),
        value,
        buckets: vec![],
        count: None,
    }
}

fn histogram(sum: f64, buckets: &[(Option<f64>, u64)]) -> WorkerMetricSample {
    WorkerMetricSample {
        name: "scryer_worker_heartbeat_seconds".to_string(),
        kind: WorkerMetricKind::Histogram,
        help: "Heartbeat round trip.".to_string(),
        labels: BTreeMap::new(),
        value: sum,
        buckets: buckets
            .iter()
            .map(|(le, count)| WorkerMetricBucket {
                le: *le,
                count: *count,
            })
            .collect(),
        count: buckets.last().map(|(_, count)| *count),
    }
}

fn snapshot(boot: &str, seq: u64, samples: Vec<WorkerMetricSample>) -> WorkerMetricsSnapshot {
    WorkerMetricsSnapshot {
        boot_id: boot.to_string(),
        seq,
        taken_ms: 1_700_000_000_000 + seq,
        samples,
    }
}

fn increments(writes: &[RecorderWrite]) -> Vec<u64> {
    writes
        .iter()
        .filter_map(|write| match write {
            RecorderWrite::Counter { increment, .. } => Some(*increment),
            _ => None,
        })
        .collect()
}

#[test]
fn counters_step_by_the_difference_and_restart_from_zero_on_a_new_boot() {
    let hub = WorkerMetricsHub::default();
    let now = Instant::now();
    let at = Utc::now();
    let first = hub.ingest_at(
        "w1",
        snapshot(
            "boot-a",
            1,
            vec![counter("scryer_worker_passes_total", 5.0)],
        ),
        now,
        at,
    );
    assert_eq!(increments(&first), vec![5]);
    assert!(first.contains(&RecorderWrite::DescribeCounter {
        name: "scryer_transcode_worker_passes_total".to_string(),
        help: "Passes ended.".to_string(),
    }));
    let RecorderWrite::Counter { name, labels, .. } = first
        .iter()
        .find(|w| matches!(w, RecorderWrite::Counter { .. }))
        .unwrap()
    else {
        unreachable!()
    };
    assert_eq!(name, "scryer_transcode_worker_passes_total");
    assert_eq!(
        labels,
        &vec![
            ("end".to_string(), "done".to_string()),
            ("worker".to_string(), "w1".to_string())
        ]
    );

    let same = hub.ingest_at(
        "w1",
        snapshot(
            "boot-a",
            2,
            vec![counter("scryer_worker_passes_total", 8.0)],
        ),
        now,
        at,
    );
    assert_eq!(increments(&same), vec![3]);
    let unchanged = hub.ingest_at(
        "w1",
        snapshot(
            "boot-a",
            3,
            vec![counter("scryer_worker_passes_total", 8.0)],
        ),
        now,
        at,
    );
    assert_eq!(
        increments(&unchanged),
        vec![0],
        "an unchanged counter is still touched"
    );

    // The worker restarted: its counter is 2 since the new start.
    let rebooted = hub.ingest_at(
        "w1",
        snapshot(
            "boot-b",
            1,
            vec![counter("scryer_worker_passes_total", 2.0)],
        ),
        now,
        at,
    );
    assert_eq!(increments(&rebooted), vec![2]);

    // Going backwards within one boot never steps negative; it moves the
    // baseline.
    let backwards = hub.ingest_at(
        "w1",
        snapshot(
            "boot-b",
            2,
            vec![counter("scryer_worker_passes_total", 1.0)],
        ),
        now,
        at,
    );
    assert_eq!(increments(&backwards), vec![0]);
    let after = hub.ingest_at(
        "w1",
        snapshot(
            "boot-b",
            3,
            vec![counter("scryer_worker_passes_total", 4.0)],
        ),
        now,
        at,
    );
    assert_eq!(increments(&after), vec![3]);
}

#[test]
fn counter_writes_reach_the_recorder_as_one_rising_series() {
    let recorder = metrics_util::debugging::DebuggingRecorder::new();
    let snapshotter = recorder.snapshotter();
    let hub = WorkerMetricsHub::default();
    metrics::with_local_recorder(&recorder, || {
        let now = Instant::now();
        let at = Utc::now();
        apply(hub.ingest_at(
            "w1",
            snapshot("a", 1, vec![counter("scryer_worker_passes_total", 5.0)]),
            now,
            at,
        ));
        apply(hub.ingest_at(
            "w1",
            snapshot("b", 1, vec![counter("scryer_worker_passes_total", 2.0)]),
            now,
            at,
        ));
    });
    let values: Vec<_> = snapshotter
        .snapshot()
        .into_vec()
        .into_iter()
        .filter(|(key, ..)| key.key().name() == "scryer_transcode_worker_passes_total")
        .map(|(_, _, _, value)| value)
        .collect();
    assert_eq!(
        values,
        vec![metrics_util::debugging::DebugValue::Counter(7)]
    );
}

#[test]
fn gauges_and_unknown_kinds_are_set() {
    let hub = WorkerMetricsHub::default();
    let mut gauge = counter("scryer_worker_scratch_free_bytes", 42.5);
    gauge.kind = WorkerMetricKind::Unknown;
    gauge.labels.clear();
    let writes = hub.ingest_at(
        "w1",
        snapshot("a", 1, vec![gauge]),
        Instant::now(),
        Utc::now(),
    );
    assert!(writes.contains(&RecorderWrite::Gauge {
        name: "scryer_transcode_worker_scratch_free_bytes".to_string(),
        labels: vec![("worker".to_string(), "w1".to_string())],
        value: 42.5,
    }));
}

#[test]
fn a_sample_label_named_worker_is_replaced_by_the_worker_id() {
    let hub = WorkerMetricsHub::default();
    let mut sample = counter("x_total", 1.0);
    sample
        .labels
        .insert("worker".to_string(), "spoof".to_string());
    let writes = hub.ingest_at(
        "w9",
        snapshot("a", 1, vec![sample]),
        Instant::now(),
        Utc::now(),
    );
    let Some(RecorderWrite::Counter { name, labels, .. }) = writes
        .iter()
        .find(|w| matches!(w, RecorderWrite::Counter { .. }))
    else {
        panic!("no counter in {writes:?}");
    };
    assert_eq!(name, "scryer_transcode_worker_x_total");
    assert_eq!(labels.iter().filter(|(k, _)| k == "worker").count(), 1);
    assert!(labels.contains(&("worker".to_string(), "w9".to_string())));
}

#[test]
fn histograms_render_from_buckets_and_carry_across_a_restart() {
    let hub = WorkerMetricsHub::default();
    let now = Instant::now();
    let at = Utc::now();
    let buckets = [(Some(0.1), 1), (Some(1.0), 3), (None, 4)];
    hub.ingest_at(
        "w1",
        snapshot("a", 1, vec![histogram(2.5, &buckets)]),
        now,
        at,
    );
    let rendered = hub.render_histograms_at(now);
    assert_eq!(
        rendered,
        "# HELP scryer_transcode_worker_heartbeat_seconds Heartbeat round trip.\n\
         # TYPE scryer_transcode_worker_heartbeat_seconds histogram\n\
         scryer_transcode_worker_heartbeat_seconds_bucket{worker=\"w1\",le=\"0.1\"} 1\n\
         scryer_transcode_worker_heartbeat_seconds_bucket{worker=\"w1\",le=\"1\"} 3\n\
         scryer_transcode_worker_heartbeat_seconds_bucket{worker=\"w1\",le=\"+Inf\"} 4\n\
         scryer_transcode_worker_heartbeat_seconds_sum{worker=\"w1\"} 2.5\n\
         scryer_transcode_worker_heartbeat_seconds_count{worker=\"w1\"} 4\n"
    );

    // A newer snapshot of the same boot replaces the values.
    hub.ingest_at(
        "w1",
        snapshot(
            "a",
            2,
            vec![histogram(3.0, &[(Some(0.1), 2), (Some(1.0), 4), (None, 5)])],
        ),
        now,
        at,
    );
    // The worker restarted and has seen one observation since.
    hub.ingest_at(
        "w1",
        snapshot(
            "b",
            1,
            vec![histogram(
                0.05,
                &[(Some(0.1), 1), (Some(1.0), 1), (None, 1)],
            )],
        ),
        now,
        at,
    );
    let rendered = hub.render_histograms_at(now);
    assert!(
        rendered.contains("_bucket{worker=\"w1\",le=\"0.1\"} 3\n"),
        "{rendered}"
    );
    assert!(
        rendered.contains("_bucket{worker=\"w1\",le=\"1\"} 5\n"),
        "{rendered}"
    );
    assert!(
        rendered.contains("_bucket{worker=\"w1\",le=\"+Inf\"} 6\n"),
        "{rendered}"
    );
    assert!(
        rendered.contains("_sum{worker=\"w1\"} 3.05\n"),
        "{rendered}"
    );
    assert!(rendered.contains("_count{worker=\"w1\"} 6\n"), "{rendered}");
}

#[test]
fn label_values_are_escaped_in_rendered_histograms() {
    let hub = WorkerMetricsHub::default();
    let mut sample = histogram(1.0, &[(None, 1)]);
    sample
        .labels
        .insert("pass".to_string(), "a\"b\\c\nd".to_string());
    sample
        .labels
        .insert("le".to_string(), "dropped".to_string());
    hub.ingest_at(
        "w1",
        snapshot("a", 1, vec![sample]),
        Instant::now(),
        Utc::now(),
    );
    let rendered = hub.render_histograms();
    assert!(
        rendered.contains("_bucket{pass=\"a\\\"b\\\\cd\",worker=\"w1\",le=\"+Inf\"} 1\n"),
        "{rendered}"
    );
}

#[test]
fn silent_and_removed_workers_are_forgotten() {
    let hub = WorkerMetricsHub::default();
    let start = Instant::now();
    let at = Utc::now();
    hub.ingest_at(
        "w1",
        snapshot("a", 1, vec![histogram(1.0, &[(None, 1)])]),
        start,
        at,
    );
    hub.ingest_at(
        "w2",
        snapshot("a", 1, vec![histogram(1.0, &[(None, 1)])]),
        start,
        at,
    );
    assert!(hub.render_histograms_at(start).contains("worker=\"w2\""));
    hub.forget("w2");
    let rendered = hub.render_histograms_at(start);
    assert!(!rendered.contains("worker=\"w2\""));
    assert!(rendered.contains("worker=\"w1\""));
    assert!(hub.render_histograms_at(start + STALE_AFTER).is_empty());
    assert!(hub.latest().is_empty());
}

#[test]
fn the_latest_snapshot_is_kept_for_each_worker() {
    let hub = WorkerMetricsHub::default();
    hub.ingest_at(
        "w1",
        snapshot("a", 1, vec![counter("x_total", 1.0)]),
        Instant::now(),
        Utc::now(),
    );
    hub.ingest_at(
        "w1",
        snapshot("a", 2, vec![counter("x_total", 2.0)]),
        Instant::now(),
        Utc::now(),
    );
    let latest = hub.latest();
    assert_eq!(latest.len(), 1);
    assert_eq!(latest[0].snapshot.seq, 2);
}

#[test]
fn names_are_prefixed_once_and_cleaned() {
    assert_eq!(
        exposed_name("scryer_worker_passes_total").as_deref(),
        Some("scryer_transcode_worker_passes_total")
    );
    assert_eq!(
        exposed_name("encode.fps").as_deref(),
        Some("scryer_transcode_worker_encode_fps")
    );
    assert_eq!(exposed_name("..."), None);
}
