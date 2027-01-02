use super::*;
use crate::host_tier::HostTier;
use std::assert_matches;
use tokio_util::sync::CancellationToken;

#[cfg(test)]
mod fixture_reasons {
    crate::reason_codes! {
        /// A reason another crate defines, or one only these tests know.
        pub(super) enum FixtureReason {
            /// The one refusal the fixture answers with.
            ImageTruncated => "MEDIA_IMAGE_TRUNCATED",
        }
    }
}

struct GatedJpegCache {
    pending: Mutex<Vec<ImageProxyCacheEntryRecord>>,
    started: AtomicUsize,
    gate: tokio::sync::Semaphore,
}

impl GatedJpegCache {
    fn new() -> Self {
        Self {
            pending: Mutex::new(Vec::from_fn(8, |i| ImageProxyCacheEntryRecord {
                token: format!("{i:064}"),
                variant: "w250".into(),
                content_type: crate::ImageFormat::Jpeg,
                byte_size: 100,
                upstream_etag: None,
                upstream_last_modified: None,
                fetched_at: Utc::now(),
                last_accessed_at: Utc::now(),
            })),
            started: AtomicUsize::new(0),
            gate: tokio::sync::Semaphore::new(0),
        }
    }

    async fn wait_started(&self, count: usize) {
        timeout(TEST_WAIT_DEADLINE, async {
            while self.started.load(Ordering::SeqCst) < count {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
    }
}

#[async_trait]
impl ImageProxyCacheControl for GatedJpegCache {
    async fn clear_cache(&self) -> AppResult<()> {
        panic!("encoding must not purge the cache")
    }
    async fn set_configured_max_bytes(&self, _: u64) -> AppResult<()> {
        Ok(())
    }
    async fn list_cached_jpegs(
        &self,
        limit: usize,
        after: Option<(&str, &str)>,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>> {
        Ok(self
            .pending
            .lock()
            .await
            .iter()
            .filter(|e| after.is_none_or(|cursor| (e.token.as_str(), e.variant.as_str()) > cursor))
            .take(limit)
            .cloned()
            .collect())
    }
    async fn optimize_cached_jpeg(
        &self,
        entry: ImageProxyCacheEntryRecord,
        _: Arc<dyn TitleImageProcessor>,
    ) -> AppResult<bool> {
        self.started.fetch_add(1, Ordering::SeqCst);
        self.gate.acquire().await.unwrap().forget();
        if entry.token == "0".repeat(64) {
            return Err(AppError::Repository("invalid JPEG fixture".into()));
        }
        self.pending.lock().await.retain(|e| e.token != entry.token);
        Ok(true)
    }
    async fn wait_for_cached_jpeg(&self) {
        std::future::pending().await
    }
}

/// What a processor that cannot encode cached JPEGs answers.
fn cached_jpeg_encoding_unavailable() -> AppError {
    AppError::validation_refused(
        crate::PortReason::CachedJpegEncodingUnavailable,
        "cached JPEG encoding is unavailable",
    )
}

#[tokio::test]
async fn artwork_jpegs_obey_schedule_admission_shutdown_and_failure_bounds() {
    for workers in [2, 4] {
        let (app, _) = bootstrap();
        let cache = Arc::new(GatedJpegCache::new());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(Arc::new(ChunkedTitleImageRepo::new(0)))
                .with_image_proxy_cache_control(cache.clone())
                .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
        });
        let noon = || artwork_local_time(12, 0).with_timezone(&chrono::Local);
        let summary = app
            .run_artwork_encoding_with_workers(
                &artwork_test_run(JobTriggerSource::ScheduledDaily),
                workers,
                &CancellationToken::new(),
                &noon,
            )
            .await
            .unwrap();
        assert_eq!(summary.processed, 0);
        assert_eq!(cache.started.load(Ordering::SeqCst), 0);

        let stop = CancellationToken::new();
        let task_app = app.clone();
        let task_stop = stop.clone();
        let task = tokio::spawn(async move {
            task_app
                .run_artwork_encoding_with_workers(
                    &artwork_test_run(JobTriggerSource::Manual),
                    workers,
                    &task_stop,
                    &noon,
                )
                .await
                .unwrap()
        });
        cache.wait_started(workers).await;
        // Every worker is parked on the gate; cancellation must drain exactly
        // these images and leave the rest for the next invocation.
        assert_eq!(cache.started.load(Ordering::SeqCst), workers);
        stop.cancel();
        assert!(
            app.runtime
                .jobs
                .background_disk_maintenance
                .try_lock()
                .is_err()
        );
        cache.gate.add_permits(workers);
        let summary = timeout(TEST_WAIT_DEADLINE, task).await.unwrap().unwrap();
        assert_eq!((summary.processed, summary.failed), (workers - 1, 1));
        assert_eq!(cache.pending.lock().await.len(), 9 - workers);
        assert_eq!(cache.started.load(Ordering::SeqCst), workers);

        cache.gate.add_permits(8);
        let summary = app
            .run_artwork_encoding_with_workers(
                &artwork_test_run(JobTriggerSource::Manual),
                workers,
                &CancellationToken::new(),
                &noon,
            )
            .await
            .unwrap();
        assert_eq!((summary.processed, summary.failed), (8 - workers, 1));
        assert_eq!(cache.started.load(Ordering::SeqCst), 9);
        assert_eq!(cache.pending.lock().await.len(), 1);
    }
}

#[tokio::test]
async fn artwork_jpeg_cutoff_drains_only_admitted_work() {
    let (app, _) = bootstrap();
    let cache = Arc::new(GatedJpegCache::new());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(Arc::new(ChunkedTitleImageRepo::new(0)))
            .with_image_proxy_cache_control(cache.clone())
            .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(artwork_local_time(8, 59)));
    let task_app = app.clone();
    let task = tokio::spawn(async move {
        task_app
            .run_artwork_encoding_with_workers(
                &artwork_test_run(JobTriggerSource::ScheduledDaily),
                2,
                &CancellationToken::new(),
                &|| {
                    task_app
                        .runtime
                        .environment
                        .now()
                        .with_timezone(&chrono::Local)
                },
            )
            .await
            .unwrap()
    });
    cache.wait_started(2).await;
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(artwork_local_time(9, 0)));
    cache.gate.add_permits(2);
    let summary = timeout(TEST_WAIT_DEADLINE, task).await.unwrap().unwrap();
    assert_eq!((summary.processed, summary.failed), (1, 1));
    assert_eq!(cache.started.load(Ordering::SeqCst), 2);
    assert_eq!(cache.pending.lock().await.len(), 7);
    assert!(summary.reason.contains("nightly"));
}

#[tokio::test]
async fn clear_title_image_cache_collapses_duplicate_requests_and_waits_for_scans() {
    let (app, admin) = bootstrap_with_user_repo(Arc::new(MockUserRepo::default()));
    let title_images = Arc::new(BlockingTitleImageRepo::default());
    let proxy_cache = Arc::new(RecordingImageProxyCacheControl::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(title_images.clone())
            .with_image_proxy_cache_control(proxy_cache.clone())
    });

    let scan = app
        .runtime
        .library
        .library_scan_tracker
        .start_session(MediaFacet::Movie)
        .await
        .expect("scan should start");

    let idle_waiters_before = app
        .runtime
        .library
        .library_scan_tracker
        .subscription_count();
    assert!(
        app.clear_title_image_cache(&admin)
            .await
            .expect("queue reset")
    );
    assert!(
        app.clear_title_image_cache(&admin)
            .await
            .expect("collapse queued reset")
    );

    // The reset has parked on the scan tracker: it had every chance to clear.
    wait_until(
        "the queued reset to park behind the active scan",
        || async {
            app.runtime
                .library
                .library_scan_tracker
                .subscription_count()
                > idle_waiters_before
        },
    )
    .await;
    assert_eq!(
        title_images.clear_calls.load(Ordering::SeqCst),
        0,
        "cache clear should wait behind active library scans"
    );

    app.runtime
        .library
        .library_scan_tracker
        .fail_session(&scan.session_id)
        .await
        .expect("scan should finish");
    wait_for_title_image_clear_calls(&title_images, 1).await;

    // The request path spawns exactly this refresh. Driving it directly
    // proves the collapse without racing a detached task against the release.
    assert_matches!(
        app.run_title_image_cache_refresh().await,
        Err(AppError::Validation(_)
            | AppError::ValidationRefused { .. }
            | AppError::ValidationRefusedWithCount { .. }),
        "a reset requested while one runs must collapse into it"
    );
    assert_eq!(
        title_images.clear_calls.load(Ordering::SeqCst),
        1,
        "running cache clear should collapse duplicate requests"
    );

    title_images.release_clear.notify_waiters();
    wait_for_title_image_cache_clear_idle(&app).await;
    assert_eq!(proxy_cache.clear_calls.load(Ordering::SeqCst), 1);

    assert!(
        app.clear_title_image_cache(&admin)
            .await
            .expect("queue reset after previous reset completes")
    );
    wait_for_title_image_clear_calls(&title_images, 2).await;
    title_images.release_clear.notify_waiters();
    wait_for_title_image_cache_clear_idle(&app).await;
    assert_eq!(proxy_cache.clear_calls.load(Ordering::SeqCst), 2);
}

#[derive(Default)]
struct RecordingImageProxyCacheControl {
    clear_calls: AtomicUsize,
}

#[async_trait]
impl ImageProxyCacheControl for RecordingImageProxyCacheControl {
    async fn clear_cache(&self) -> AppResult<()> {
        self.clear_calls.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }

    async fn set_configured_max_bytes(&self, _value: u64) -> AppResult<()> {
        Ok(())
    }

    async fn list_cached_jpegs(
        &self,
        _: usize,
        _: Option<(&str, &str)>,
    ) -> AppResult<Vec<ImageProxyCacheEntryRecord>> {
        Ok(Vec::new())
    }

    async fn optimize_cached_jpeg(
        &self,
        _: ImageProxyCacheEntryRecord,
        _: Arc<dyn TitleImageProcessor>,
    ) -> AppResult<bool> {
        Ok(false)
    }

    async fn wait_for_cached_jpeg(&self) {
        std::future::pending().await
    }
}

struct ChunkedTitleImageRepo {
    pending: Mutex<Vec<TitleImageSyncTask>>,
    list_failures: AtomicUsize,
    list_calls: AtomicUsize,
}

impl ChunkedTitleImageRepo {
    fn new(count: usize) -> Self {
        Self {
            pending: Mutex::new(Vec::from_fn(count, |index| TitleImageSyncTask {
                title_id: format!("title-{index}"),
                kind: TitleImageKind::Poster,
                source_url: format!("https://example.test/poster-{index}.jpg"),
                variants: Vec::new(),
            })),
            list_failures: AtomicUsize::new(0),
            list_calls: AtomicUsize::new(0),
        }
    }

    async fn pending_count(&self) -> usize {
        self.pending.lock().await.len()
    }
}

#[async_trait]
impl TitleImageRepository for ChunkedTitleImageRepo {
    async fn list_title_image_refresh_work(
        &self,
        limit: usize,
        skipped: &[TitleImageSyncTask],
    ) -> AppResult<Vec<TitleImageSyncTask>> {
        self.list_calls.fetch_add(1, Ordering::SeqCst);
        if self
            .list_failures
            .try_update(Ordering::SeqCst, Ordering::SeqCst, |left| {
                left.checked_sub(1)
            })
            .is_ok()
        {
            return Err(AppError::Repository(
                "temporary artwork lookup failure".into(),
            ));
        }
        Ok(self
            .pending
            .lock()
            .await
            .iter()
            .filter(|task| {
                !skipped.iter().any(|skip| {
                    skip.title_id == task.title_id
                        && skip.kind == task.kind
                        && skip.source_url == task.source_url
                })
            })
            .take(limit)
            .cloned()
            .collect())
    }

    async fn clear_title_image_cache(&self) -> AppResult<()> {
        self.pending.lock().await.clear();
        Ok(())
    }

    async fn upsert_title_image_source_result(
        &self,
        title_id: &str,
        _result: TitleImageSourceResult,
        _event: Option<NewDomainEvent>,
    ) -> AppResult<crate::TitleImageUpsert> {
        self.pending
            .lock()
            .await
            .retain(|task| task.title_id != title_id);
        Ok(crate::TitleImageUpsert::stored(None))
    }

    async fn get_title_image_blob(
        &self,
        _title_id: &str,
        _kind: TitleImageKind,
        _variant_key: &str,
    ) -> AppResult<Option<TitleImageBlob>> {
        Ok(None)
    }

    async fn get_title_image_blob_for_source(
        &self,
        title_id: &str,
        kind: TitleImageKind,
        variant_key: &str,
        _source_url: &str,
    ) -> AppResult<Option<TitleImageBlob>> {
        self.get_title_image_blob(title_id, kind, variant_key).await
    }
}

struct ChunkGatedTitleImageProcessor {
    started: AtomicUsize,
    first_chunk_gate: tokio::sync::Semaphore,
    second_chunk_gate: tokio::sync::Semaphore,
}

impl ChunkGatedTitleImageProcessor {
    fn new() -> Self {
        Self {
            started: AtomicUsize::new(0),
            first_chunk_gate: tokio::sync::Semaphore::new(0),
            second_chunk_gate: tokio::sync::Semaphore::new(0),
        }
    }
}

#[async_trait]
impl TitleImageProcessor for ChunkGatedTitleImageProcessor {
    async fn encode_cached_jpeg(&self, _: Vec<u8>, _: u32) -> AppResult<Vec<u8>> {
        Err(cached_jpeg_encoding_unavailable())
    }

    async fn start_encoding_workers(&self) -> AppResult<()> {
        Ok(())
    }

    async fn fetch_and_process_image(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        _variants: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        const CHUNK_SIZE: usize = 4;

        let index = self.started.fetch_add(1, Ordering::SeqCst);
        let gate = if index < CHUNK_SIZE {
            &self.first_chunk_gate
        } else {
            &self.second_chunk_gate
        };
        gate.acquire()
            .await
            .expect("test image gate should remain open")
            .forget();

        Ok(TitleImageSourceResult {
            kind,
            requested_source_url: source_url.to_string(),
            source_url: source_url.to_string(),
            source_etag: None,
            source_last_modified: None,
            source_format: "jpeg".to_string(),
            source_width: 1,
            source_height: 1,
            variants: Vec::new(),
        })
    }
}

async fn wait_for_image_processor_starts(
    processor: &ChunkGatedTitleImageProcessor,
    expected: usize,
) {
    timeout(TEST_WAIT_DEADLINE, async {
        while processor.started.load(Ordering::SeqCst) < expected {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("image processing should reach expected count");
}

#[tokio::test]
async fn artwork_job_yields_maintenance_lock_between_bounded_groups() {
    const CHUNK_SIZE: usize = 4;

    let (app, _) = bootstrap_with_user_repo(Arc::new(MockUserRepo::default()));
    let title_images = Arc::new(ChunkedTitleImageRepo::new(CHUNK_SIZE * 2));
    let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(title_images.clone())
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    let cancellation = tokio_util::sync::CancellationToken::new();
    let task_app = app.clone();
    let task_token = cancellation.clone();
    let image_loop = tokio::spawn(async move {
        task_app
            .run_artwork_encoding_with_workers(
                &artwork_test_run(JobTriggerSource::Manual),
                4,
                &task_token,
                &chrono::Local::now,
            )
            .await
    });
    wait_for_image_processor_starts(&processor, 4).await;

    let writer_acquired = Arc::new(Notify::new());
    let release_writer = Arc::new(Notify::new());
    let maintenance_lock = app.runtime.catalog.title_image_maintenance_lock.clone();
    let writer_acquired_for_task = writer_acquired.clone();
    let release_writer_for_task = release_writer.clone();
    let writer = tokio::spawn(async move {
        let _guard = maintenance_lock.write().await;
        writer_acquired_for_task.notify_one();
        release_writer_for_task.notified().await;
    });
    // A queued writer takes every free permit, so a read can no longer be
    // granted: that is the writer parked behind the image group's read guard.
    wait_until("the maintenance writer to queue on the lock", || async {
        app.runtime
            .catalog
            .title_image_maintenance_lock
            .try_read()
            .is_err()
    })
    .await;

    processor.first_chunk_gate.add_permits(CHUNK_SIZE);
    timeout(TEST_WAIT_DEADLINE, writer_acquired.notified())
        .await
        .expect("maintenance writer should acquire after the first image chunk");
    assert_eq!(
        processor.started.load(Ordering::SeqCst),
        CHUNK_SIZE,
        "the second image chunk must wait behind the maintenance writer"
    );

    release_writer.notify_one();
    writer.await.expect("maintenance writer should finish");
    wait_for_image_processor_starts(&processor, CHUNK_SIZE + 4).await;
    processor.second_chunk_gate.add_permits(CHUNK_SIZE);
    timeout(TEST_WAIT_DEADLINE, async {
        while title_images.pending_count().await != 0 {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .expect("both image chunks should finish");

    cancellation.cancel();
    timeout(TEST_WAIT_DEADLINE, image_loop)
        .await
        .expect("image loop should stop after cancellation")
        .expect("image loop task should not panic")
        .expect("artwork job should succeed");
}

#[tokio::test]
async fn dropping_artwork_caller_keeps_admission_until_encoding_finishes() {
    let (app, _) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(2));
    let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images.clone())
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    let running = app.clone();
    let run_token = app.runtime.catalog.artwork_shutdown.child_token();
    let caller = tokio::spawn(async move {
        running
            .run_artwork_encoding(&artwork_test_run(JobTriggerSource::Manual), &run_token)
            .await
    });
    wait_for_image_processor_starts(&processor, 2).await;
    caller.abort();
    assert!(
        within_deadline("dropped artwork caller", caller)
            .await
            .is_err_and(|error| error.is_cancelled())
    );
    assert!(
        app.runtime
            .jobs
            .background_disk_maintenance
            .try_lock()
            .is_err()
    );
    processor.first_chunk_gate.add_permits(2);
    let token = tokio_util::sync::CancellationToken::new();
    let _next = within_deadline(
        "artwork I/O to drain",
        app.acquire_image_maintenance(&token),
    )
    .await
    .unwrap();
    assert_eq!(images.pending_count().await, 0);
}

fn artwork_test_run(trigger_source: JobTriggerSource) -> JobRunRecord {
    let now = Utc::now();
    JobRunRecord {
        activity: Default::default(),
        id: uuid::Uuid::new_v4().to_string(),
        job_key: JobKey::ArtworkEncoding,
        operation_type: "artwork_encoding".into(),
        trigger_source,
        actor_user_id: None,
        status: JobRunStatus::Running,
        progress_json: None,
        summary_json: None,
        summary_text: None,
        error_text: None,
        started_at: now,
        completed_at: None,
        created_at: now,
        updated_at: now,
    }
}

fn artwork_local_time(hour: u32, minute: u32) -> chrono::DateTime<Utc> {
    use chrono::TimeZone;
    chrono::Local
        .with_ymd_and_hms(2026, 9, 7, hour, minute, 0)
        .earliest()
        .unwrap()
        .with_timezone(&Utc)
}

#[tokio::test]
async fn artwork_cutoff_finishes_admitted_images_and_resumes_pending_work() {
    for workers in [2, 4] {
        let (app, _) = bootstrap();
        let images = Arc::new(ChunkedTitleImageRepo::new(8));
        let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(images.clone())
                .with_title_image_processor(processor.clone())
                .with_host_tier(Some(HostTier::Standard))
                .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
        });
        app.runtime
            .environment
            .set_fixed_now_for_tests(Some(artwork_local_time(8, 59)));
        let task_app = app.clone();
        let task = tokio::spawn(async move {
            task_app
                .run_artwork_encoding_with_workers(
                    &artwork_test_run(JobTriggerSource::ScheduledDaily),
                    workers,
                    &CancellationToken::new(),
                    &|| {
                        task_app
                            .runtime
                            .environment
                            .now()
                            .with_timezone(&chrono::Local)
                    },
                )
                .await
                .unwrap()
        });
        wait_for_image_processor_starts(&processor, workers).await;
        // Every admitted image is parked on the gate; the eight-start total
        // after the next run proves nothing beyond `workers` was admitted.
        assert_eq!(processor.started.load(Ordering::SeqCst), workers);
        app.runtime
            .environment
            .set_fixed_now_for_tests(Some(artwork_local_time(9, 0)));
        processor.first_chunk_gate.add_permits(4);
        let summary = timeout(TEST_WAIT_DEADLINE, task).await.unwrap().unwrap();
        assert_eq!(summary.processed, workers);
        assert_eq!(images.pending_count().await, 8 - workers);
        assert!(summary.reason.contains("nightly"));

        app.runtime
            .environment
            .set_fixed_now_for_tests(Some(artwork_local_time(4, 0) + chrono::Duration::days(1)));
        processor.first_chunk_gate.add_permits(4);
        processor.second_chunk_gate.add_permits(4);
        let summary = app
            .run_artwork_encoding_with_workers(
                &artwork_test_run(JobTriggerSource::ScheduledDaily),
                workers,
                &CancellationToken::new(),
                &|| app.runtime.environment.now().with_timezone(&chrono::Local),
            )
            .await
            .unwrap();
        assert_eq!(summary.processed, 8 - workers);
        assert_eq!(processor.started.load(Ordering::SeqCst), 8);
        assert_eq!(images.pending_count().await, 0);
    }
}

#[tokio::test]
async fn artwork_manual_and_scheduled_triggers_share_one_run_even_at_noon() {
    let (app, admin) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(8));
    let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images.clone())
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(jobs.clone())
    });
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(artwork_local_time(12, 0)));
    let (first, second) = tokio::join!(
        app.trigger_job(&admin, JobKey::ArtworkEncoding),
        app.trigger_job(&admin, JobKey::ArtworkEncoding),
    );
    assert_eq!(first.unwrap().id, second.unwrap().id);
    app.run_scheduled_job_now(JobKey::ArtworkEncoding, JobTriggerSource::ScheduledDaily)
        .await
        .unwrap();
    wait_for_image_processor_starts(&processor, 2).await;
    assert_eq!(jobs.runs.lock().await.len(), 1);
    processor.first_chunk_gate.add_permits(4);
    processor.second_chunk_gate.add_permits(4);
    timeout(TEST_WAIT_DEADLINE, async {
        while app
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::ArtworkEncoding)
            .await
        {
            sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(images.pending_count().await, 0);
    let records = jobs.runs.lock().await;
    assert_eq!(records[0].status, JobRunStatus::Completed);
}

// Paused clock: the sleep below returns only once every task is idle, so the
// loop has handled both wakeups before the negative checks run.
#[tokio::test(start_paused = true)]
async fn artwork_scheduler_does_not_turn_daytime_wakeups_into_encoding() {
    let (app, _) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(8));
    let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images)
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(jobs.clone())
    });
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(artwork_local_time(12, 0)));
    let token = CancellationToken::new();
    let worker = tokio::spawn(
        crate::catalog::title_images::start_background_title_image_loop(app.clone(), token.clone()),
    );
    app.runtime.catalog.poster_wake.notify_one();
    app.runtime.catalog.fanart_wake.notify_one();
    sleep(Duration::from_millis(100)).await;
    assert_eq!(processor.started.load(Ordering::SeqCst), 0);
    assert!(jobs.runs.lock().await.is_empty());
    let next = app
        .runtime
        .jobs
        .job_run_tracker
        .next_run_at(JobKey::ArtworkEncoding)
        .await
        .unwrap();
    assert_eq!(next, artwork_local_time(3, 0) + chrono::Duration::days(1));
    token.cancel();
    worker.await.unwrap();
}

#[tokio::test]
async fn artwork_scheduler_retries_transient_errors_without_bypassing_cutoff() {
    for cutoff in [false, true] {
        let (app, _) = bootstrap();
        let images = Arc::new(ChunkedTitleImageRepo::new(8));
        images.list_failures.store(1, Ordering::SeqCst);
        let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(images.clone())
                .with_title_image_processor(processor.clone())
                .with_host_tier(Some(HostTier::Standard))
                .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
        });
        app.runtime
            .environment
            .set_fixed_now_for_tests(Some(artwork_local_time(8, 59)));
        tokio::time::pause();
        let token = CancellationToken::new();
        let worker = tokio::spawn(
            crate::catalog::title_images::start_background_title_image_loop(
                app.clone(),
                token.clone(),
            ),
        );
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        assert_eq!(images.list_calls.load(Ordering::SeqCst), 1);
        tokio::time::advance(Duration::from_secs(59)).await;
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        assert_eq!(
            images.list_calls.load(Ordering::SeqCst),
            1,
            "retry must back off"
        );
        if cutoff {
            app.runtime
                .environment
                .set_fixed_now_for_tests(Some(artwork_local_time(9, 0)));
        }
        tokio::time::advance(Duration::from_secs(1)).await;
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        tokio::time::resume();
        if cutoff {
            assert_eq!(images.list_calls.load(Ordering::SeqCst), 1);
            assert_eq!(processor.started.load(Ordering::SeqCst), 0);
        } else {
            wait_for_image_processor_starts(&processor, 2).await;
            assert!(
                images.list_calls.load(Ordering::SeqCst) >= 3,
                "retry should inspect backlog and start the job without another wake"
            );
        }
        token.cancel();
        within_deadline(
            "artwork scheduler shutdown",
            app.runtime.catalog.artwork_shutdown.cancelled(),
        )
        .await;
        processor.first_chunk_gate.add_permits(4);
        timeout(TEST_WAIT_DEADLINE, worker).await.unwrap().unwrap();
    }
}

#[tokio::test(start_paused = true)]
async fn artwork_scheduler_bounds_retries_of_persistent_repository_errors() {
    let (app, _) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(8));
    images.list_failures.store(100, Ordering::SeqCst);
    let app = app.with_test_overrides(|services| services.with_title_images(images.clone()));
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(artwork_local_time(4, 0)));
    let token = CancellationToken::new();
    let worker = tokio::spawn(
        crate::catalog::title_images::start_background_title_image_loop(app.clone(), token.clone()),
    );
    for attempt in 1..=3 {
        for _ in 0..20 {
            tokio::task::yield_now().await;
        }
        assert_eq!(images.list_calls.load(Ordering::SeqCst), attempt);
        tokio::time::advance(Duration::from_mins(1)).await;
    }
    tokio::time::advance(Duration::from_mins(10)).await;
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    assert_eq!(images.list_calls.load(Ordering::SeqCst), 3);
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(artwork_local_time(4, 0) + chrono::Duration::days(1)));
    app.runtime.catalog.poster_wake.notify_one();
    for _ in 0..20 {
        tokio::task::yield_now().await;
    }
    assert_eq!(
        images.list_calls.load(Ordering::SeqCst),
        4,
        "the next local day gets another attempt"
    );
    token.cancel();
    worker.await.unwrap();
}

// Paused clock: a sleep returns only once every task is idle, so a job that
// would admit more work during the scan pause has done so before the check.
#[tokio::test(start_paused = true)]
async fn artwork_scan_pause_rechecks_cutoff_and_shutdown_drains_active_images() {
    for shutdown in [false, true] {
        let (app, _) = bootstrap();
        let images = Arc::new(ChunkedTitleImageRepo::new(8));
        let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(images.clone())
                .with_title_image_processor(processor.clone())
                .with_host_tier(Some(HostTier::Standard))
                .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
        });
        app.runtime
            .environment
            .set_fixed_now_for_tests(Some(artwork_local_time(8, 59)));
        let token = CancellationToken::new();
        let task_token = token.clone();
        let task_app = app.clone();
        let task = tokio::spawn(async move {
            task_app
                .run_artwork_encoding_with_workers(
                    &artwork_test_run(JobTriggerSource::ScheduledDaily),
                    2,
                    &task_token,
                    &|| {
                        task_app
                            .runtime
                            .environment
                            .now()
                            .with_timezone(&chrono::Local)
                    },
                )
                .await
                .unwrap()
        });
        wait_for_image_processor_starts(&processor, 2).await;
        let scan = app
            .runtime
            .library
            .library_scan_tracker
            .start_session(MediaFacet::Movie)
            .await
            .unwrap();
        if shutdown {
            token.cancel();
            processor.first_chunk_gate.add_permits(2);
        } else {
            processor.first_chunk_gate.add_permits(4);
            sleep(Duration::from_millis(50)).await;
            assert_eq!(processor.started.load(Ordering::SeqCst), 2);
            app.runtime
                .environment
                .set_fixed_now_for_tests(Some(artwork_local_time(9, 0)));
        }
        app.runtime
            .library
            .library_scan_tracker
            .fail_session(&scan.session_id)
            .await
            .unwrap();
        let summary = timeout(TEST_WAIT_DEADLINE, task).await.unwrap().unwrap();
        assert_eq!(summary.processed, 2);
        assert_eq!(images.pending_count().await, 6);
        assert_eq!(processor.started.load(Ordering::SeqCst), 2);
    }
}

// Paused clock: a sleep returns only once every task is idle, so the closed
// window has been evaluated and every admission has parked on its gate
// before each check.
#[tokio::test(start_paused = true)]
async fn artwork_scheduler_starts_inside_window_and_after_a_sleep_or_clock_jump() {
    for initially_open in [false, true] {
        let (app, _) = bootstrap();
        let images = Arc::new(ChunkedTitleImageRepo::new(8));
        let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(images.clone())
                .with_title_image_processor(processor.clone())
                .with_host_tier(Some(HostTier::Standard))
                .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
        });
        app.runtime
            .environment
            .set_fixed_now_for_tests(Some(artwork_local_time(
                if initially_open { 4 } else { 12 },
                0,
            )));
        let token = CancellationToken::new();
        let worker = tokio::spawn(
            crate::catalog::title_images::start_background_title_image_loop(
                app.clone(),
                token.clone(),
            ),
        );
        if !initially_open {
            sleep(Duration::from_millis(50)).await;
            assert_eq!(processor.started.load(Ordering::SeqCst), 0);
            app.runtime.environment.set_fixed_now_for_tests(Some(
                artwork_local_time(4, 0) + chrono::Duration::days(1),
            ));
            app.runtime.catalog.poster_wake.notify_one();
        }
        wait_for_image_processor_starts(&processor, 2).await;
        sleep(Duration::from_millis(25)).await;
        let admitted = processor.started.load(Ordering::SeqCst);
        assert_matches!(admitted, 2 | 4);
        token.cancel();
        within_deadline(
            "artwork scheduler shutdown",
            app.runtime.catalog.artwork_shutdown.cancelled(),
        )
        .await;
        processor.first_chunk_gate.add_permits(admitted);
        timeout(TEST_WAIT_DEADLINE, worker).await.unwrap().unwrap();
        assert_eq!(processor.started.load(Ordering::SeqCst), admitted);
        assert_eq!(images.pending_count().await, 8 - admitted);
    }
}

#[tokio::test]
async fn artwork_shutdown_drains_in_flight_images_and_closes_future_admission() {
    let (app, admin) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(8));
    let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images.clone())
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    app.trigger_job(&admin, JobKey::ArtworkEncoding)
        .await
        .unwrap();
    wait_for_image_processor_starts(&processor, 2).await;
    app.runtime.catalog.artwork_shutdown.cancel();
    let admitted = processor.started.load(Ordering::SeqCst);
    assert!(
        app.runtime
            .jobs
            .background_disk_maintenance
            .try_lock()
            .is_err()
    );
    processor.first_chunk_gate.add_permits(admitted);
    timeout(TEST_WAIT_DEADLINE, async {
        while app
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::ArtworkEncoding)
            .await
        {
            tokio::task::yield_now().await;
        }
    })
    .await
    .unwrap();
    assert_eq!(images.pending_count().await, 8 - admitted);
    assert!(
        app.runtime
            .jobs
            .background_disk_maintenance
            .try_lock()
            .is_ok()
    );
    assert!(
        app.trigger_job(&admin, JobKey::ArtworkEncoding)
            .await
            .is_err()
    );
    app.run_scheduled_job_now(JobKey::ArtworkEncoding, JobTriggerSource::ScheduledDaily)
        .await
        .unwrap();
    assert_eq!(processor.started.load(Ordering::SeqCst), admitted);
}

struct FailingArtworkProcessor {
    startup_error: bool,
    attempts: AtomicUsize,
}

#[async_trait]
impl TitleImageProcessor for FailingArtworkProcessor {
    async fn encode_cached_jpeg(&self, _: Vec<u8>, _: u32) -> AppResult<Vec<u8>> {
        Err(cached_jpeg_encoding_unavailable())
    }

    async fn start_encoding_workers(&self) -> AppResult<()> {
        if self.startup_error {
            Err(AppError::Repository("worker priority setup failed".into()))
        } else {
            Ok(())
        }
    }

    async fn fetch_and_process_image(
        &self,
        _: TitleImageKind,
        _: &str,
        _: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        self.attempts.fetch_add(1, Ordering::SeqCst);
        Err(AppError::Repository("unavailable artwork".into()))
    }
}

/// Refuses each source's first download as cut short, the way the pixel
/// code refuses a truncated JPEG, and processes every later one.
struct CutShortOnceProcessor {
    attempts: AtomicUsize,
}

#[async_trait]
impl TitleImageProcessor for CutShortOnceProcessor {
    async fn encode_cached_jpeg(&self, _: Vec<u8>, _: u32) -> AppResult<Vec<u8>> {
        Err(cached_jpeg_encoding_unavailable())
    }

    async fn start_encoding_workers(&self) -> AppResult<()> {
        Ok(())
    }

    async fn fetch_and_process_image(
        &self,
        kind: TitleImageKind,
        source_url: &str,
        _: Vec<TitleImageVariantSpec>,
    ) -> AppResult<TitleImageSourceResult> {
        if self.attempts.fetch_add(1, Ordering::SeqCst) == 0 {
            return Err(AppError::validation_refused(
                fixture_reasons::FixtureReason::ImageTruncated,
                "JPEG data ends before the last pixel",
            ));
        }
        Ok(TitleImageSourceResult {
            kind,
            requested_source_url: source_url.to_string(),
            source_url: source_url.to_string(),
            source_etag: None,
            source_last_modified: None,
            source_format: "jpeg".to_string(),
            source_width: 1,
            source_height: 1,
            variants: Vec::new(),
        })
    }
}

/// A source refused as cut short is downloaded once per run: the run that
/// refuses it leaves it pending without downloading it again, and the next
/// run downloads it afresh and stores it.
#[tokio::test]
async fn artwork_cut_short_is_downloaded_again_by_the_next_run_only() {
    let (app, _) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(1));
    let processor = Arc::new(CutShortOnceProcessor {
        attempts: AtomicUsize::new(0),
    });
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images.clone())
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
    });
    let job = artwork_test_run(JobTriggerSource::Manual);
    let token = CancellationToken::new();
    let now = || app.runtime.environment.now().with_timezone(&chrono::Local);
    let run = || app.run_artwork_encoding_with_workers(&job, 2, &token, &now);

    let first = timeout(TEST_WAIT_DEADLINE, run()).await.unwrap().unwrap();
    assert_eq!((first.processed, first.failed), (0, 1));
    assert_eq!(processor.attempts.load(Ordering::SeqCst), 1);
    assert_eq!(images.pending_count().await, 1);

    let second = timeout(TEST_WAIT_DEADLINE, run()).await.unwrap().unwrap();
    assert_eq!((second.processed, second.failed), (1, 0));
    assert_eq!(processor.attempts.load(Ordering::SeqCst), 2);
    assert_eq!(images.pending_count().await, 0);
}

#[tokio::test]
async fn artwork_failures_remain_pending_and_priority_failure_never_starts_images() {
    for startup_error in [false, true] {
        let (app, admin) = bootstrap();
        let images = Arc::new(ChunkedTitleImageRepo::new(8));
        let processor = Arc::new(FailingArtworkProcessor {
            startup_error,
            attempts: AtomicUsize::new(0),
        });
        let jobs = Arc::new(RecordingJobRunRepo::default());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(images.clone())
                .with_title_image_processor(processor.clone())
                .with_host_tier(Some(HostTier::Standard))
                .with_job_runs(jobs.clone())
        });
        app.trigger_job(&admin, JobKey::ArtworkEncoding)
            .await
            .unwrap();
        timeout(TEST_WAIT_DEADLINE, async {
            while app
                .runtime
                .jobs
                .job_run_tracker
                .has_active_job(JobKey::ArtworkEncoding)
                .await
            {
                sleep(Duration::from_millis(5)).await;
            }
        })
        .await
        .unwrap();
        assert_eq!(images.pending_count().await, 8);
        assert_eq!(
            processor.attempts.load(Ordering::SeqCst),
            if startup_error { 0 } else { 8 }
        );
        assert_eq!(
            jobs.runs.lock().await[0].status,
            if startup_error {
                JobRunStatus::Failed
            } else {
                JobRunStatus::Warning
            }
        );
    }
}

async fn ended_run(jobs: &RecordingJobRunRepo, run_id: &str) -> JobRunRecord {
    wait_for("the run to end", || async {
        jobs.get_job_run(run_id)
            .await
            .unwrap()
            .filter(|record| record.status.is_terminal())
    })
    .await
}

#[tokio::test]
async fn an_artwork_run_records_its_counts_step_and_why_it_fell_short() {
    for startup_error in [false, true] {
        let (app, admin) = bootstrap();
        let images = Arc::new(ChunkedTitleImageRepo::new(8));
        let processor = Arc::new(FailingArtworkProcessor {
            startup_error,
            attempts: AtomicUsize::new(0),
        });
        let jobs = Arc::new(RecordingJobRunRepo::default());
        let app = app.with_test_overrides(|services| {
            services
                .with_title_images(images.clone())
                .with_title_image_processor(processor.clone())
                .with_host_tier(Some(HostTier::Standard))
                .with_job_runs(jobs.clone())
        });
        let run = app
            .trigger_job(&admin, JobKey::ArtworkEncoding)
            .await
            .unwrap();
        let record = ended_run(&jobs, &run.id).await;
        if startup_error {
            assert_eq!(record.status, JobRunStatus::Failed);
            assert_eq!(
                record.activity.outcome_reason.as_deref(),
                Some(crate::JobsReason::TaskFailed.code())
            );
        } else {
            assert_eq!(record.status, JobRunStatus::Warning);
            assert_eq!(
                record.activity.outcome_reason.as_deref(),
                Some(crate::ImageJobReason::ImagesFailed.code())
            );
            let progress = &record.activity.progress;
            assert_eq!(progress.done, Some(8));
            assert_eq!(progress.unit, Some(JobProgressUnit::Items));
            assert_eq!(
                progress.phase.as_deref(),
                Some(crate::jobs::image_runs::ImageJobPhase::Encoding.code())
            );
        }
    }
}

#[tokio::test]
async fn cancelling_an_artwork_run_stops_that_run_at_its_next_group() {
    let (app, admin) = bootstrap();
    let images = Arc::new(ChunkedTitleImageRepo::new(8));
    let processor = Arc::new(ChunkGatedTitleImageProcessor::new());
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(images.clone())
            .with_title_image_processor(processor.clone())
            .with_host_tier(Some(HostTier::Standard))
            .with_job_runs(jobs.clone())
    });
    let run = app
        .trigger_job(&admin, JobKey::ArtworkEncoding)
        .await
        .unwrap();
    wait_for_image_processor_starts(&processor, 2).await;
    let shown = wait_for("the run to show it is encoding", || async {
        app.runtime
            .jobs
            .job_run_tracker
            .active_run(&run.id)
            .await
            .map(|active| active.activity.progress)
            .filter(|progress| {
                progress.phase.as_deref()
                    == Some(crate::jobs::image_runs::ImageJobPhase::Encoding.code())
            })
    })
    .await;
    assert_eq!(shown.done, Some(0));
    assert_eq!(shown.unit, Some(JobProgressUnit::Items));

    app.cancel_job_run(&admin, &run.id)
        .await
        .expect("an admin can cancel the run");
    // The first group is the only one admitted; it drains, and no other
    // group starts.
    processor.first_chunk_gate.add_permits(4);
    let record = ended_run(&jobs, &run.id).await;
    let started = processor.started.load(Ordering::SeqCst);
    assert_eq!(record.status, JobRunStatus::Cancelled);
    assert_eq!(
        record.activity.outcome_reason.as_deref(),
        Some(crate::JobsReason::RunCancelled.code())
    );
    assert!(
        record
            .summary_text
            .as_deref()
            .is_some_and(|text| text.starts_with("Stopped on request")),
        "{record:?}"
    );
    assert_eq!(record.activity.progress.done, Some(started as i64));
    assert_eq!(images.pending_count().await, 8 - started);
    assert!(
        !app.runtime.catalog.artwork_shutdown.is_cancelled(),
        "a cancel stops that run, not artwork encoding"
    );
}

#[tokio::test]
async fn a_title_image_cache_refresh_run_records_its_step_and_why_it_was_refused() {
    let (app, admin) = bootstrap();
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_title_images(Arc::new(ChunkedTitleImageRepo::new(0)))
            .with_image_proxy_cache_control(Arc::new(RecordingImageProxyCacheControl::default()))
            .with_job_runs(jobs.clone())
    });
    let run = app
        .trigger_job(&admin, JobKey::TitleImageCacheRefresh)
        .await
        .unwrap();
    let record = ended_run(&jobs, &run.id).await;
    assert_eq!(record.status, JobRunStatus::Completed, "{record:?}");
    assert_eq!(record.activity.outcome_reason, None);
    let progress = &record.activity.progress;
    assert_eq!(progress.done, Some(0));
    assert_eq!(progress.unit, Some(JobProgressUnit::Titles));
    assert_eq!(
        progress.phase.as_deref(),
        Some(crate::jobs::image_runs::ImageJobPhase::ClearingCache.code())
    );

    // A refresh that is already running refuses another; the run records
    // the refusal's code.
    app.runtime
        .catalog
        .title_image_cache_clear_scheduled
        .store(true, Ordering::SeqCst);
    let run = app
        .trigger_job(&admin, JobKey::TitleImageCacheRefresh)
        .await
        .unwrap();
    let record = ended_run(&jobs, &run.id).await;
    assert_eq!(record.status, JobRunStatus::Failed);
    assert_eq!(
        record.activity.outcome_reason.as_deref(),
        Some(crate::SettingsReason::TitleImageCacheRefreshAlreadyRunning.code())
    );
}
