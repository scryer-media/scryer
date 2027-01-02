//! FR-047 / SC-007: the backfill job converges, skips what it must, and
//! resumes.

use super::*;
use std::assert_matches;

use crate::location::backfill::FullHashBackfillOptions;
use crate::location::ownership_guard::OwnedEntity;
use crate::location::test_support::InMemoryLocationOperationStore;

/// A media file row on disk, in the catalog, with no full hash yet.
struct SeededFile {
    id: String,
    path: PathBuf,
}

/// A scanned media-file row for `path`, with no signature and no full hash.
pub(super) fn seed_row(id: &str, path: &Path, title_id: &str) -> TitleMediaFile {
    TitleMediaFile {
        analysis_details: Default::default(),
        analysis_attempt: None,
        analysis_attempt_of_this_source: false,
        id: id.to_string(),
        title_id: title_id.to_string(),
        episode_id: None,
        series_movie_link_ids: Vec::new(),
        role: crate::MediaFileRole::Primary,
        profile_slot: crate::ProfileSlot::main(),
        file_path: crate::stored_paths::path_to_stored_string(path),
        size_bytes: std::fs::metadata(path).map_or_default(|m| m.len() as i64),
        announced_size_bytes: None,
        source_signature_scheme: None,
        source_signature_value: None,
        content_hashes: None,
        quality_label: None,
        scan_status: crate::MediaFileScanStatus::Scanned,
        created_at: String::new(),
        video_codec: None,
        video_width: None,
        video_height: None,
        video_bitrate_kbps: None,
        video_bit_depth: None,
        video_hdr_format: None,
        dovi_profile: None,
        dovi_bl_compat_id: None,
        video_frame_rate: None,
        video_profile: None,
        audio_codec: None,
        audio_profile: None,
        audio_channels: None,
        audio_bitrate_kbps: None,
        audio_languages: Vec::new(),
        audio_streams: Vec::new(),
        subtitle_languages: Vec::new(),
        subtitle_codecs: Vec::new(),
        subtitle_streams: Vec::new(),
        has_multiaudio: false,
        duration_seconds: None,
        num_chapters: None,
        container_format: None,
        scene_name: None,
        release_group: None,
        source_type: None,
        resolution: None,
        video_codec_parsed: None,
        audio_codec_parsed: None,
        audio_channels_parsed: None,
        acquisition_score: None,
        scoring_log: None,
        indexer_source: None,
        grabbed_release_title: None,
        grabbed_at: None,
        edition: None,
        original_file_path: None,
        release_hash: None,
        release_listing_json: None,
        arr_file_evidence: None,
        source: None,
    }
}

/// Writes `count` files on disk and seeds a catalog row for each.
async fn seed_unhashed_files(
    media_files: &Arc<MockMediaFileRepo>,
    dir: &Path,
    count: usize,
) -> Vec<SeededFile> {
    let mut seeded = Vec::new();
    for index in 0..count {
        // Zero-padded so id order and creation order agree; the cursor is an id
        // comparison, and a test that relies on a coincidence of ordering
        // proves nothing.
        let id = format!("file-{index:03}");
        let path = dir.join(format!("{id}.mkv"));
        std::fs::write(&path, format!("contents of {id}").as_bytes()).expect("write media file");
        media_files
            .store
            .lock()
            .await
            .push(seed_row(&id, &path, "title-1"));
        seeded.push(SeededFile { id, path });
    }
    seeded
}

async fn hashed_ids(media_files: &Arc<MockMediaFileRepo>) -> Vec<String> {
    media_files
        .store
        .lock()
        .await
        .iter()
        .filter(|row| row.content_hashes.is_some())
        .map(|row| row.id.clone())
        .collect()
}

fn bootstrap_backfill(media_files: Arc<MockMediaFileRepo>) -> AppUseCase {
    let (app, _actor) = bootstrap();
    app.with_test_overrides(|services| services.with_media_files(media_files))
}

#[tokio::test]
async fn image_maintenance_is_fifo_and_backfill_skips_without_moving_cursor() {
    use crate::location::backfill::FullHashBackfillStopReason;
    use std::{future::Future, task::Poll};

    let dir = tempfile::tempdir().unwrap();
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 3).await;
    let app = bootstrap_backfill(media_files.clone());
    let first = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions {
            files_per_run: 1,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(first.resume_after_id.as_deref(), Some("file-000"));

    let token = tokio_util::sync::CancellationToken::new();
    let active = within_deadline(
        "initial image admission",
        app.acquire_image_maintenance(&token),
    )
    .await
    .unwrap();
    // These are the same outer admission calls used by disk-cache maintenance
    // and AVIF encoding. Poll explicitly to establish queue order.
    let mut cache = std::pin::pin!(app.acquire_image_maintenance(&token));
    let mut avif = std::pin::pin!(app.acquire_image_maintenance(&token));
    std::future::poll_fn(|cx| {
        assert!(cache.as_mut().poll(cx).is_pending());
        assert!(avif.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    let skipped = app
        .run_full_hash_backfill_with_options(Default::default())
        .await
        .unwrap();
    assert_eq!(
        skipped.stop_reason,
        Some(FullHashBackfillStopReason::ImageMaintenance)
    );
    assert_eq!(skipped.resume_after_id, first.resume_after_id);
    assert_eq!(skipped.bytes_read, 0);
    assert_eq!(hashed_ids(&media_files).await, vec!["file-000"]);
    drop(active);
    // A released gate with queued image work must still reject backfill.
    let skipped = app
        .run_full_hash_backfill_with_options(Default::default())
        .await
        .unwrap();
    assert_eq!(
        skipped.stop_reason,
        Some(FullHashBackfillStopReason::ImageMaintenance)
    );
    let cache = within_deadline("cache admission first", cache)
        .await
        .unwrap();
    std::future::poll_fn(|cx| {
        assert!(avif.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    drop(cache);
    let avif = within_deadline("AVIF admission second", avif)
        .await
        .unwrap();
    drop(avif);
    let resumed = app
        .run_full_hash_backfill_with_options(Default::default())
        .await
        .unwrap();
    assert_eq!(resumed.hashed, 2);
}

#[tokio::test]
async fn image_maintenance_cancellation_removes_waiter_and_failure_releases_gate() {
    use std::{future::Future, task::Poll};
    let app = bootstrap_backfill(Arc::new(MockMediaFileRepo::default()));
    let token = tokio_util::sync::CancellationToken::new();
    let active = within_deadline("initial admission", app.acquire_image_maintenance(&token))
        .await
        .unwrap();
    let cancelled = token.child_token();
    let mut waiting = std::pin::pin!(app.acquire_image_maintenance(&cancelled));
    std::future::poll_fn(|cx| {
        assert!(waiting.as_mut().poll(cx).is_pending());
        Poll::Ready(())
    })
    .await;
    cancelled.cancel();
    assert!(
        within_deadline("cancel queued image", waiting)
            .await
            .is_none()
    );
    let failed = tokio::spawn(async move {
        let _admission = active;
        panic!("synthetic maintenance failure");
    });
    assert!(
        within_deadline("failed invocation", failed)
            .await
            .unwrap_err()
            .is_panic()
    );
    let summary = app
        .run_full_hash_backfill_with_options(Default::default())
        .await
        .unwrap();
    assert!(summary.completed_sweep);
}

#[tokio::test]
async fn scheduled_backfill_stops_at_six_and_manual_run_can_resume() {
    use crate::location::backfill::FullHashBackfillStopReason;
    use chrono::{Local, TimeZone};
    let dir = tempfile::tempdir().unwrap();
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 3).await;
    let app = bootstrap_backfill(media_files.clone());
    let at = |hour, minute| {
        Local
            .with_ymd_and_hms(2026, 1, 15, hour, minute, 0)
            .single()
            .unwrap()
            .with_timezone(&Utc)
    };
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(at(5, 59)));
    let checkpoint = Arc::new(tokio::sync::Semaphore::new(0));
    let running = app.clone();
    let pause = checkpoint.clone();
    let task = tokio::spawn(async move {
        running
            .run_full_hash_backfill_with_options(FullHashBackfillOptions {
                scheduled: true,
                after_file: Some(pause),
                ..Default::default()
            })
            .await
    });
    within_deadline("first file before cutoff", async {
        while hashed_ids(&media_files).await != vec!["file-000"] {
            tokio::task::yield_now().await;
        }
    })
    .await;
    app.runtime
        .environment
        .set_fixed_now_for_tests(Some(at(6, 0)));
    checkpoint.add_permits(3);
    let summary = within_deadline("scheduled cutoff", task)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(
        summary.stop_reason,
        Some(FullHashBackfillStopReason::WindowClosed)
    );
    assert_eq!(summary.hashed, 1);
    assert_eq!(summary.bytes_read, summary.bytes_hashed);
    assert_eq!(summary.resume_after_id.as_deref(), Some("file-000"));
    let outside = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions {
            scheduled: true,
            ..Default::default()
        })
        .await
        .unwrap();
    assert_eq!(outside.examined, 0);
    assert_eq!(outside.resume_after_id, summary.resume_after_id);
    let manual = app
        .run_full_hash_backfill_with_options(Default::default())
        .await
        .unwrap();
    assert_eq!(manual.hashed, 2);
}

fn bootstrap_backfill_with_operations(
    media_files: Arc<MockMediaFileRepo>,
    operations: Arc<InMemoryLocationOperationStore>,
) -> AppUseCase {
    let (app, _actor) = bootstrap();
    app.with_test_overrides(|services| {
        services
            .with_media_files(media_files)
            .with_location_operation_repository(operations)
    })
}

/// US9 scenario 4 / SC-007: an idle catalog converges to full coverage.
#[tokio::test]
async fn backfill_hashes_every_queued_file_and_persists_both_values() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    let seeded = seed_unhashed_files(&media_files, dir.path(), 5).await;

    let app = bootstrap_backfill(media_files.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.hashed, seeded.len());
    assert_eq!(summary.failed, 0);
    assert_eq!(summary.skipped_unavailable, 0);
    assert_eq!(summary.skipped_owned, 0);
    assert!(
        summary.completed_sweep,
        "a queue this small drains inside one run"
    );
    assert_eq!(hashed_ids(&media_files).await.len(), seeded.len());

    // Both values, algorithm-tagged, with a vintage (FR-041): a hash with no
    // `hash_computed_at` reads back as stale, so persisting one would be worse
    // than persisting nothing.
    let rows = media_files.store.lock().await;
    for row in rows.iter() {
        let hashes = row.content_hashes.as_ref().expect("persisted hashes");
        assert_eq!(hashes.full_blake3.len(), 64, "BLAKE3 hex digest");
        assert!(hashes.move_crc.is_some(), "the CRC rides along for free");
        assert_eq!(
            hashes.crc_algorithm,
            Some(crate::location::model::MoveCrcAlgorithm::Crc64Nvme)
        );
        assert!(hashes.hash_computed_at.is_some());
    }
}

/// The hash the job persists is the hash of the bytes, not an artifact of how
/// they were read.
#[tokio::test]
async fn backfilled_hash_matches_the_file_contents() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    let seeded = seed_unhashed_files(&media_files, dir.path(), 1).await;
    let expected = blake3::hash(&std::fs::read(&seeded[0].path).expect("read seeded file"))
        .to_hex()
        .to_string();

    let app = bootstrap_backfill(media_files.clone());
    app.run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    let rows = media_files.store.lock().await;
    assert_eq!(
        rows[0]
            .content_hashes
            .as_ref()
            .expect("persisted hashes")
            .full_blake3,
        expected
    );
}

/// Already-hashed rows never leave the queue predicate, so a second run does no
/// work at all — the "re-run without rework" half of SC-007.
#[tokio::test]
async fn a_second_run_over_a_hashed_catalog_does_nothing() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 3).await;

    let app = bootstrap_backfill(media_files.clone());
    let first = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("first run");
    assert_eq!(first.hashed, 3);

    let second = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("second run");
    assert_eq!(second.examined, 0);
    assert_eq!(second.hashed, 0);
    assert!(second.completed_sweep);
}

/// SC-007: interrupt and re-run. A bounded run stops early and the next one
/// picks up where it left off instead of restarting the sweep.
#[tokio::test]
async fn a_bounded_run_resumes_from_its_persisted_cursor() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    let seeded = seed_unhashed_files(&media_files, dir.path(), 6).await;

    let app = bootstrap_backfill(media_files.clone());
    let bounded = FullHashBackfillOptions {
        files_per_run: 2,
        page_size: 2,
        ..FullHashBackfillOptions::unthrottled()
    };

    let first = app
        .run_full_hash_backfill_with_options(bounded.clone())
        .await
        .expect("first bounded run");
    assert_eq!(first.hashed, 2);
    assert!(!first.completed_sweep);
    assert_eq!(
        first.resume_after_id.as_deref(),
        Some(seeded[1].id.as_str())
    );
    assert_eq!(
        hashed_ids(&media_files).await,
        vec![seeded[0].id.clone(), seeded[1].id.clone()]
    );

    // A *fresh* use case, as a restart would produce: the cursor has to come
    // back from the settings store, not from in-process state.
    let restarted = bootstrap_backfill(media_files.clone());
    let second = restarted
        .run_full_hash_backfill_with_options(bounded)
        .await
        .expect("second bounded run");
    assert_eq!(second.hashed, 2);
    assert_eq!(
        second.resume_after_id.as_deref(),
        Some(seeded[3].id.as_str())
    );
    assert_eq!(hashed_ids(&media_files).await.len(), 4);
}

/// A sweep that reaches the end clears the cursor, so the next run starts over
/// and re-examines whatever was skipped.
#[tokio::test]
async fn a_completed_sweep_clears_the_cursor() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 2).await;

    let app = bootstrap_backfill(media_files.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert!(summary.completed_sweep);
    assert_eq!(summary.resume_after_id, None);
    assert_eq!(
        app.read_setting_json_value::<crate::location::backfill::FullHashBackfillCursor>(
            crate::settings::keys::FULL_HASH_BACKFILL_CURSOR_KEY,
            None,
        )
        .await
        .expect("read cursor")
        .expect("cursor row")
        .after_id,
        None
    );
}

/// FR-047: an unreachable mount is skipped, not failed, and never blocks the
/// files behind it.
#[tokio::test]
async fn files_on_an_unavailable_mount_are_skipped_and_do_not_stall_the_sweep() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    let seeded = seed_unhashed_files(&media_files, dir.path(), 3).await;

    // Row 000 points into a directory that does not exist — the shape an
    // unmounted share takes.
    {
        let mut rows = media_files.store.lock().await;
        rows[0].file_path = crate::stored_paths::path_to_stored_string(
            dir.path().join("unmounted-share").join("gone.mkv"),
        );
    }

    let app = bootstrap_backfill(media_files.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.skipped_unavailable, 1);
    assert_eq!(
        summary.failed, 0,
        "an absent mount is a skip, not a failure"
    );
    assert_eq!(summary.hashed, 2);
    assert_eq!(
        hashed_ids(&media_files).await,
        vec![seeded[1].id.clone(), seeded[2].id.clone()]
    );
}

/// SC-007: "never touches a file owned by an active operation."
#[tokio::test]
async fn files_owned_by_an_active_operation_are_skipped() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 2).await;
    {
        let mut rows = media_files.store.lock().await;
        rows[0].title_id = "owned-title".to_string();
    }

    let operations = Arc::new(InMemoryLocationOperationStore::new());
    operations
        .claim_location_operation_ownership(
            "operation-1",
            &[OwnedEntity::Title("owned-title".to_string())],
        )
        .await
        .expect("claim ownership");

    let app = bootstrap_backfill_with_operations(media_files.clone(), operations.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.skipped_owned, 1);
    assert_eq!(summary.hashed, 1);
    assert_eq!(hashed_ids(&media_files).await, vec!["file-001".to_string()]);

    // Once the operation releases, the next sweep picks the file up — the
    // wrap-around is the whole retry mechanism.
    operations
        .release_location_operation_ownership("operation-1")
        .await
        .expect("release ownership");
    let after = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("second backfill run");
    assert_eq!(after.hashed, 1);
    assert_eq!(hashed_ids(&media_files).await.len(), 2);
}

/// A row hashed by something else (an import, a move) between the queue page
/// and its turn is skipped rather than re-read.
#[tokio::test]
async fn a_file_hashed_since_the_queue_page_is_skipped() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 1).await;

    let app = bootstrap_backfill(media_files.clone());
    // Simulate the race by hashing the row through the same accessor an import
    // would use, before the job runs.
    app.services
        .library
        .media_files
        .update_media_file_content_hashes(
            "file-000",
            &crate::location::model::PersistedContentHashes {
                full_blake3: "deadbeef".repeat(8),
                move_crc: Some(1),
                crc_algorithm: Some(crate::location::model::MoveCrcAlgorithm::Crc64Nvme),
                hash_computed_at: Some(Utc::now()),
                mark: None,
            },
        )
        .await
        .expect("pre-hash the row");

    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.hashed, 0);
    assert_eq!(
        summary.examined, 0,
        "the queue predicate already excluded it"
    );
}

/// The budget expires between files without discarding completed work.
#[tokio::test]
async fn backfill_time_limit_preserves_progress_between_files() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 3).await;

    let app = bootstrap_backfill(media_files.clone());
    let checkpoint = Arc::new(tokio::sync::Semaphore::new(0));
    let running = app.clone();
    let pause = checkpoint.clone();
    let task = tokio::spawn(async move {
        running
            .run_full_hash_backfill_with_options(FullHashBackfillOptions {
                after_file: Some(pause),
                ..Default::default()
            })
            .await
    });
    within_deadline("first file persisted before time limit", async {
        while hashed_ids(&media_files).await != vec!["file-000"] {
            tokio::task::yield_now().await;
        }
    })
    .await;
    tokio::time::pause();
    tokio::time::advance(Duration::from_mins(30)).await;
    tokio::time::resume();
    checkpoint.add_permits(3);
    let summary = within_deadline("time-limited backfill", task)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(summary.hashed, 1);
    assert_eq!(summary.resume_after_id.as_deref(), Some("file-000"));
    assert_eq!(
        summary.stop_reason,
        Some(crate::location::backfill::FullHashBackfillStopReason::TimeLimit)
    );
    let resumed = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::default())
        .await
        .unwrap();
    assert_eq!(resumed.hashed, 2);
}

// ── FR-046: scan-side invalidation ──────────────────────────────────────────

#[tokio::test]
async fn cancellation_preserves_completed_progress_and_retries_the_remaining_file() {
    let dir = tempfile::tempdir().unwrap();
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 2).await;
    let app = bootstrap_backfill(media_files.clone());
    let running = app.clone();
    let task = tokio::spawn(async move {
        running
            .run_full_hash_backfill_with_options(FullHashBackfillOptions {
                after_file: Some(Arc::new(tokio::sync::Semaphore::new(0))),
                ..FullHashBackfillOptions::unthrottled()
            })
            .await
    });
    wait_until("the first file hash to be persisted", || async {
        !hashed_ids(&media_files).await.is_empty()
    })
    .await;
    assert_eq!(
        app.run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
            .await
            .unwrap_err()
            .validation_reason()
            .and_then(crate::LocationReason::parse),
        Some(crate::LocationReason::FullHashBackfillAlreadyRunning)
    );
    // Other scheduler work can run while the hash job is deliberately parked.
    app.runtime.acquisition.acquisition_wake.notify_one();
    within_deadline(
        "the acquisition wake while the hash job is parked",
        app.runtime.acquisition.acquisition_wake.notified(),
    )
    .await;
    app.runtime.jobs.full_hash_shutdown.cancel();
    let summary = within_deadline("the cancelled hash run to drain", task)
        .await
        .unwrap()
        .unwrap();
    assert!(summary.cancelled);
    assert_eq!(summary.hashed, 1);
    assert_eq!(summary.resume_after_id.as_deref(), Some("file-000"));
    assert_eq!(hashed_ids(&media_files).await, vec!["file-000"]);

    // A new process has fresh coordination and the same durable stores.
    let restarted = AppUseCase {
        runtime: crate::services::AppRuntimeState::default(),
        ..app
    };
    let summary = restarted
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .unwrap();
    assert_eq!(summary.hashed, 1);
    assert!(summary.completed_sweep);
    assert_eq!(hashed_ids(&media_files).await.len(), 2);
}

#[tokio::test]
async fn dropping_a_hash_run_releases_its_guard_and_keeps_completed_hashes() {
    let dir = tempfile::tempdir().unwrap();
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 2).await;
    let app = bootstrap_backfill(media_files.clone());
    let running = app.clone();
    let task = tokio::spawn(async move {
        running
            .run_full_hash_backfill_with_options(FullHashBackfillOptions {
                after_file: Some(Arc::new(tokio::sync::Semaphore::new(0))),
                ..FullHashBackfillOptions::unthrottled()
            })
            .await
    });
    wait_until("the first file hash to be persisted", || async {
        !hashed_ids(&media_files).await.is_empty()
    })
    .await;
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    drop(
        within_deadline(
            "cancelled invocation to drain",
            app.runtime.jobs.full_hash_execution_lock.lock(),
        )
        .await,
    );
    let resumed = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .unwrap();
    assert_eq!(resumed.hashed, 1);
    assert_eq!(hashed_ids(&media_files).await.len(), 2);
}

/// A file that cannot be hashed is named in the summary with its reason, stays
/// queued, and turns the run into a warning.
#[tokio::test]
async fn a_file_that_cannot_be_hashed_is_recorded_and_warns() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    let seeded = seed_unhashed_files(&media_files, dir.path(), 2).await;

    // The catalog believes row 000 is larger than the bytes on disk. The file
    // holds still while it is read, so this is a stale row, not a mid-read
    // change.
    let failing_path = {
        let mut rows = media_files.store.lock().await;
        rows[0].size_bytes += 1;
        rows[0].file_path.clone()
    };

    let app = bootstrap_backfill(media_files.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.failed, 1);
    assert_eq!(summary.hashed, 1);
    assert_eq!(summary.failures.len(), 1);
    assert!(!summary.failures_truncated);
    let failure = &summary.failures[0];
    assert_eq!(failure.media_file_id, seeded[0].id);
    assert_eq!(failure.path, failing_path);
    assert!(
        failure.reason.contains("differs from the catalog")
            && failure.reason.contains("rescan the title"),
        "a stale catalog size must not read as a mid-hash change: {}",
        failure.reason
    );
    assert!(!failure.reason.contains("changed while hashing"));
    assert_eq!(
        summary.run_status_override(),
        Some(crate::JobRunStatus::Warning)
    );
    assert_eq!(hashed_ids(&media_files).await, vec![seeded[1].id.clone()]);

    let json: serde_json::Value = serde_json::to_value(&summary).expect("summary serializes");
    assert_eq!(json["failures"][0]["mediaFileId"], seeded[0].id.as_str());
    assert_eq!(json["failures"][0]["path"], failing_path.as_str());
    assert_eq!(json["failuresTruncated"], false);
}

/// A file whose length on disk is not the catalog's is refused from the mark
/// taken before the read: not one byte of it is read, and the failure carries
/// its code.
#[tokio::test]
async fn a_size_mismatch_is_refused_without_reading_the_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    let seeded = seed_unhashed_files(&media_files, dir.path(), 1).await;
    media_files.store.lock().await[0].size_bytes += 1;

    let app = bootstrap_backfill(media_files.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.failed, 1);
    assert_eq!(summary.hashed, 0);
    assert_eq!(
        summary.bytes_read, 0,
        "a size mismatch must not read the file"
    );
    assert_eq!(summary.bytes_hashed, 0);
    let failure = &summary.failures[0];
    assert_eq!(failure.media_file_id, seeded[0].id);
    assert_eq!(
        failure.reason_code,
        Some(crate::LocationReason::BackfillSizeMismatch.into())
    );
    assert!(hashed_ids(&media_files).await.is_empty());

    let json: serde_json::Value = serde_json::to_value(&summary).expect("summary serializes");
    assert_eq!(
        json["failures"][0]["reasonCode"],
        "LOCATION_BACKFILL_SIZE_MISMATCH"
    );
}

/// Runs the backfill job through the job runner over one seeded file and
/// returns the persisted run once it reaches a terminal status.
async fn run_backfill_job_over_one_file(stale_catalog_size: bool) -> JobRunRecord {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 1).await;
    if stale_catalog_size {
        media_files.store.lock().await[0].size_bytes += 1;
    }

    let (app, admin) = bootstrap();
    let jobs = Arc::new(RecordingJobRunRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_media_files(media_files.clone())
            .with_job_runs(jobs.clone())
    });
    let started = app
        .trigger_job(&admin, JobKey::FullHashBackfill)
        .await
        .expect("trigger the backfill job");

    wait_for(
        "the backfill job run to reach a terminal status",
        || async {
            jobs.runs
                .lock()
                .await
                .iter()
                .find(|run| run.id == started.id && run.status.is_terminal())
                .cloned()
        },
    )
    .await
}

/// The job runner persists a run with an unhashable file as a warning.
#[tokio::test]
async fn a_backfill_job_run_with_a_failing_file_is_persisted_as_a_warning() {
    let run = run_backfill_job_over_one_file(true).await;

    assert_eq!(run.status, JobRunStatus::Warning, "run: {run:?}");
    let summary: crate::location::backfill::FullHashBackfillSummary =
        serde_json::from_str(run.summary_json.as_deref().expect("summary json"))
            .expect("summary json parses");
    assert_eq!(summary.failed, 1);
    assert_eq!(summary.failures.len(), 1);
}

/// The same job over a healthy file completes without a warning.
#[tokio::test]
async fn a_clean_backfill_job_run_is_persisted_as_completed() {
    let run = run_backfill_job_over_one_file(false).await;

    assert_eq!(run.status, JobRunStatus::Completed, "run: {run:?}");
}

/// A clean run carries no failures and no warning.
#[tokio::test]
async fn a_clean_run_records_no_failures_and_does_not_warn() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_unhashed_files(&media_files, dir.path(), 1).await;

    let app = bootstrap_backfill(media_files.clone());
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert!(summary.failures.is_empty());
    assert!(!summary.failures_truncated);
    assert_eq!(summary.run_status_override(), None);
}

/// One run names at most the cap; every failure past it still counts and sets
/// the truncation flag.
#[test]
fn recorded_failures_are_capped_and_flag_truncation() {
    use crate::location::backfill::{
        FULL_HASH_BACKFILL_MAX_RECORDED_FAILURES, FullHashBackfillSummary,
    };

    let mut summary = FullHashBackfillSummary::default();
    let total = FULL_HASH_BACKFILL_MAX_RECORDED_FAILURES + 1;
    for index in 0..total {
        summary.record_failure(
            &format!("file-{index:03}"),
            &format!("/synthetic/library/file-{index:03}.mkv"),
            "synthetic read failure",
            None,
        );
    }

    assert_eq!(summary.failed, total);
    assert_eq!(
        summary.failures.len(),
        FULL_HASH_BACKFILL_MAX_RECORDED_FAILURES
    );
    assert!(summary.failures_truncated);
    assert_eq!(summary.failures[0].media_file_id, "file-000");
    assert_eq!(
        summary.failures.last().expect("last failure").media_file_id,
        format!("file-{:03}", FULL_HASH_BACKFILL_MAX_RECORDED_FAILURES - 1)
    );
}

/// Run rows written before failures were recorded still read back.
#[test]
fn a_summary_without_failure_fields_deserializes() {
    let summary: crate::location::backfill::FullHashBackfillSummary = serde_json::from_str(
        r#"{"examined":3,"hashed":2,"bytesHashed":42,"skippedUnavailable":0,
                "skippedOwned":0,"skippedAlreadyHashed":0,"failed":1,
                "completedSweep":true,"resumeAfterId":null}"#,
    )
    .expect("legacy summary deserializes");

    assert_eq!(summary.failed, 1);
    assert!(summary.failures.is_empty());
    assert!(!summary.failures_truncated);
    assert!(!summary.cancelled);
}

/// Seeds a scanned movie file with persisted full hashes and returns
/// (app, user, title, path, file id).
async fn seed_scanned_movie_with_hashes(
    tempdir: &tempfile::TempDir,
    contents: &[u8],
) -> (AppUseCase, User, Title, PathBuf, String) {
    let title_dir = tempdir.path().join("Invalidation Subject (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let movie_path = title_dir.join("Invalidation.Subject.2026.1080p.WEB-DL.mkv");
    std::fs::write(&movie_path, contents).expect("write movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Invalidation Subject", title_dir.as_path())
            .await;

    // Scan once so the row carries the signature the next scan compares
    // against.
    app.scan_title_library_with_discovered_files(
        &user,
        title.clone(),
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("seed scan");

    let file_id = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list seeded media files")
        .first()
        .expect("seeded media file")
        .id
        .clone();

    app.services
        .library
        .media_files
        .update_media_file_content_hashes(
            &file_id,
            &crate::location::model::PersistedContentHashes {
                full_blake3: "ab".repeat(32),
                move_crc: Some(42),
                crc_algorithm: Some(crate::location::model::MoveCrcAlgorithm::Crc64Nvme),
                hash_computed_at: Some(Utc::now()),
                mark: None,
            },
        )
        .await
        .expect("seed persisted hashes");

    (app, user, title, movie_path, file_id)
}

async fn content_hashes_of(app: &AppUseCase, file_id: &str) -> Option<PersistedContentHashes> {
    app.services
        .library
        .media_files
        .get_media_file_by_id(file_id)
        .await
        .expect("load media file")
        .expect("media file exists")
        .content_hashes
}

use crate::location::model::PersistedContentHashes;

/// FR-046: a scan that sees the sampled proof change clears the stored full
/// hashes, putting the file back on the backfill queue.
#[tokio::test]
async fn a_changed_quick_proof_clears_the_persisted_full_hashes() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let (app, user, title, movie_path, file_id) =
        seed_scanned_movie_with_hashes(&tempdir, b"original media bytes").await;
    assert!(content_hashes_of(&app, &file_id).await.is_some());

    // Rewrite the file: different size, different mtime — the quick proof
    // changed.
    std::fs::write(&movie_path, b"the file was replaced with different bytes")
        .expect("rewrite movie file");

    app.scan_title_library_with_discovered_files(
        &user,
        title,
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("rescan changed file");

    assert!(
        content_hashes_of(&app, &file_id).await.is_none(),
        "a changed quick proof must invalidate the persisted full hashes"
    );

    // And the file is back on the backfill queue, which is what invalidation is
    // *for*.
    let queued = app
        .services
        .library
        .media_files
        .list_media_files_missing_full_hash(None, 10)
        .await
        .expect("read backfill queue");
    assert!(queued.iter().any(|candidate| candidate.id == file_id));
}

/// The other half of FR-046: an unchanged file keeps its hash. Re-hashing every
/// scanned file would make the expensive value worthless.
#[tokio::test]
async fn an_unchanged_file_keeps_its_persisted_full_hashes() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let (app, user, title, movie_path, file_id) =
        seed_scanned_movie_with_hashes(&tempdir, b"stable media bytes").await;
    let before = content_hashes_of(&app, &file_id)
        .await
        .expect("seeded hashes");

    app.scan_title_library_with_discovered_files(
        &user,
        title,
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("rescan unchanged file");

    assert_eq!(
        content_hashes_of(&app, &file_id).await,
        Some(before),
        "an unchanged file must keep the hash something already paid to compute"
    );
}

/// FR-046: "scans never compute full hashes." A file the scan discovers for the
/// first time comes out of the scan with no full hash at all — the backfill job
/// is the only thing that fills one in.
#[tokio::test]
async fn a_scan_never_computes_a_full_hash() {
    let tempdir = tempfile::tempdir().expect("tempdir");
    let title_dir = tempdir.path().join("Never Hashed (2026)");
    std::fs::create_dir(&title_dir).expect("create movie folder");
    let movie_path = title_dir.join("Never.Hashed.2026.1080p.WEB-DL.mkv");
    std::fs::write(&movie_path, b"freshly discovered media bytes").expect("write movie file");

    let (app, user, _) = bootstrap_movie_scan_app(
        tempdir.path(),
        Vec::new(),
        Arc::new(EmptySearchMetadataGateway),
    )
    .await;
    let title =
        create_movie_title_with_folder(&app, &user, "Never Hashed", title_dir.as_path()).await;

    app.scan_title_library_with_discovered_files(
        &user,
        title.clone(),
        vec![build_test_library_file(
            movie_path.to_string_lossy().as_ref(),
        )],
    )
    .await
    .expect("scan new file");

    let files = app
        .services
        .library
        .media_files
        .list_media_files_for_title(&title.id)
        .await
        .expect("list media files");
    assert_eq!(files.len(), 1);
    assert!(
        files[0].content_hashes.is_none(),
        "the scan must leave the expensive columns for the backfill job"
    );
    // The sampled proof, by contrast, is exactly what a scan is allowed to
    // compute — and did.
    assert!(files[0].source_signature_value.is_some());
}

/// Writes one file per id under `dir` for `title_id` and seeds its row.
async fn seed_title_files(
    media_files: &Arc<MockMediaFileRepo>,
    dir: &Path,
    title_id: &str,
    ids: &[&str],
) {
    for id in ids {
        let path = dir.join(format!("{id}.mkv"));
        std::fs::write(&path, format!("contents of {id}").as_bytes()).expect("write media file");
        media_files
            .store
            .lock()
            .await
            .push(seed_row(id, &path, title_id));
    }
}

/// A library with the backfill off is never visited: its files are not
/// examined, so nothing stats or reads them, and once the libraries that are
/// on are done an idle tick has no work, even with the off library's files
/// still unhashed.
#[tokio::test]
async fn the_backfill_never_examines_files_in_a_library_with_it_off() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_title_files(
        &media_files,
        dir.path(),
        "title-on",
        &["file-000", "file-002"],
    )
    .await;
    seed_title_files(
        &media_files,
        dir.path(),
        "title-off",
        &["file-001", "file-003"],
    )
    .await;
    media_files
        .full_hash_off_title_ids
        .lock()
        .await
        .insert("title-off".to_string());

    let app = bootstrap_backfill(media_files.clone());
    assert!(app.full_hash_backfill_tick_has_work().await);
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("backfill run");

    assert_eq!(summary.examined, 2);
    assert_eq!(summary.hashed, 2);
    assert!(summary.completed_sweep);
    assert_eq!(hashed_ids(&media_files).await, vec!["file-000", "file-002"]);
    assert!(!app.full_hash_backfill_tick_has_work().await);

    // Turned back on, the library's files are the queue again.
    media_files.full_hash_off_title_ids.lock().await.clear();
    assert!(app.full_hash_backfill_tick_has_work().await);
    let summary = app
        .run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled())
        .await
        .expect("second backfill run");
    assert_eq!(summary.hashed, 2);
    assert_eq!(hashed_ids(&media_files).await.len(), 4);
}

/// A library turned off while a run holds a page that includes its files
/// stops the run from reaching them: the run asks the queue again before its
/// next file instead of working through the page it already read.
#[tokio::test]
async fn a_library_turned_off_mid_run_is_left_before_its_next_file() {
    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_title_files(
        &media_files,
        dir.path(),
        "title-on",
        &["file-000", "file-001"],
    )
    .await;
    seed_title_files(
        &media_files,
        dir.path(),
        "title-off",
        &["file-002", "file-003"],
    )
    .await;

    let app = bootstrap_backfill(media_files.clone());
    let checkpoint = Arc::new(tokio::sync::Semaphore::new(0));
    let running = app.clone();
    let pause = checkpoint.clone();
    let task = tokio::spawn(async move {
        running
            .run_full_hash_backfill_with_options(FullHashBackfillOptions {
                after_file: Some(pause),
                ..FullHashBackfillOptions::unthrottled()
            })
            .await
    });
    within_deadline("first file hashed", async {
        while hashed_ids(&media_files).await != vec!["file-000"] {
            tokio::task::yield_now().await;
        }
    })
    .await;

    // What `set_library_full_hash_backfill` does once the row is saved.
    media_files
        .full_hash_off_title_ids
        .lock()
        .await
        .insert("title-off".to_string());
    app.runtime
        .jobs
        .full_hash_library_generation
        .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    checkpoint.add_permits(16);

    let summary = within_deadline("run after the toggle", task)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(summary.examined, 2);
    assert_eq!(hashed_ids(&media_files).await, vec!["file-000", "file-001"]);
}

/// With the backfill off, a file's hash is read when something asks for it,
/// for that one file, and stored on its row; the next ask reads nothing.
#[tokio::test]
async fn a_missing_hash_is_read_on_demand_and_stored_on_its_row() {
    use crate::disk::{FullHashAnswer, HashAsk, HashRow};

    let dir = tempfile::tempdir().expect("tempdir");
    let media_files = Arc::new(MockMediaFileRepo::default());
    seed_title_files(
        &media_files,
        dir.path(),
        "title-off",
        &["file-000", "file-001"],
    )
    .await;
    media_files
        .full_hash_off_title_ids
        .lock()
        .await
        .insert("title-off".to_string());
    let path = dir.path().join("file-000.mkv");

    let disk = crate::disk::test_support::standalone();
    disk.count_whole_reads();
    disk.install_hash_store(Arc::new(crate::disk::MediaFileHashStore::new(
        media_files.clone(),
    )));

    let answer = disk
        .full_hash(HashAsk::new(&path).of_row(HashRow::Id("file-000".into())))
        .await;
    let FullHashAnswer::Read(read) = answer else {
        panic!("expected the file to be read, got {answer:?}");
    };
    assert_eq!(disk.whole_reads_of(&path), 1);
    let stored = media_files
        .store
        .lock()
        .await
        .iter()
        .find(|row| row.id == "file-000")
        .and_then(|row| row.content_hashes.clone())
        .expect("the hash is stored on the row");
    assert_eq!(stored.full_blake3, read.blake3);
    // Only the asked file was read and stored.
    assert_eq!(hashed_ids(&media_files).await, vec!["file-000"]);
    assert_eq!(disk.whole_reads_of(&dir.path().join("file-001.mkv")), 0);

    let again = disk
        .full_hash(HashAsk::new(&path).of_row(HashRow::Id("file-000".into())))
        .await;
    assert_matches!(again, FullHashAnswer::Stored(_) | FullHashAnswer::Cached(_));
    assert_eq!(disk.whole_reads_of(&path), 1);
}

mod network_share {
    use super::*;
    use crate::location::backfill::FullHashBackfillStopReason;
    use scryer_disk::test_support::{CallRefusal, ConnectRefusal, ShareCall, TestShare};

    /// Puts `below` on the share and its row, with no full hash, in the
    /// catalog.
    async fn seed_on(
        share: &TestShare,
        media_files: &Arc<MockMediaFileRepo>,
        id: &str,
        below: &str,
        bytes: &[u8],
    ) {
        share.put_file(below, bytes);
        let mut row = seed_row(id, &share.path(below), "title-1");
        row.size_bytes = i64::try_from(bytes.len()).expect("a small file");
        media_files.store.lock().await.push(row);
    }

    async fn run(app: &AppUseCase) -> crate::location::backfill::FullHashBackfillSummary {
        within_deadline(
            "the backfill run",
            app.run_full_hash_backfill_with_options(FullHashBackfillOptions::unthrottled()),
        )
        .await
        .expect("the backfill run")
    }

    /// Everything a row holds but its hashes.
    async fn rows(media_files: &Arc<MockMediaFileRepo>) -> Vec<(String, String, i64, String)> {
        let store = media_files.store.lock().await;
        store
            .iter()
            .map(|row| {
                (
                    row.id.clone(),
                    row.file_path.clone(),
                    row.size_bytes,
                    row.scan_status.code().to_string(),
                )
            })
            .collect()
    }

    #[tokio::test]
    async fn a_file_on_a_network_share_gets_the_hash_of_its_bytes() {
        let bytes = (0..2_500_000_u32)
            .map(|at| at.to_le_bytes()[(at % 3) as usize])
            .collect::<Vec<_>>();
        let share = TestShare::mount();
        let media_files = Arc::new(MockMediaFileRepo::default());
        seed_on(&share, &media_files, "file-000", "Movies/a.mkv", &bytes).await;
        let app = bootstrap_backfill(media_files.clone());
        share.reset_calls();

        let summary = run(&app).await;

        assert_eq!(
            (summary.hashed, summary.failed),
            (1, 0),
            "{:?}",
            summary.failures
        );
        assert_eq!(summary.bytes_read, bytes.len() as u64);
        let local = tempfile::tempdir().expect("tempdir");
        let copy = local.path().join("a.mkv");
        std::fs::write(&copy, &bytes).expect("local copy");
        let expected = blake3::hash(&std::fs::read(&copy).expect("local copy")).to_hex();
        let store = media_files.store.lock().await;
        let hashes = store[0].content_hashes.as_ref().expect("persisted hashes");
        assert_eq!(hashes.full_blake3, expected.as_str());
        // One look before, one opening, one look by the reader and one before
        // the hash is recorded; the rest are the bytes.
        assert_eq!(share.calls(ShareCall::OpenToRead), 1);
        assert_eq!(share.calls(ShareCall::Stat), 4);
        assert_eq!(share.calls(ShareCall::List), 0);
    }

    #[tokio::test]
    async fn a_share_that_is_away_leaves_its_files_queued_with_the_reason() {
        for (refusal, reason) in [
            (
                ConnectRefusal::HostUnreachable,
                crate::FsSafetyReason::NetworkShareUnreachable.code(),
            ),
            (
                ConnectRefusal::SignInRefused,
                crate::FsSafetyReason::NetworkShareAccessDenied.code(),
            ),
        ] {
            let share = TestShare::mount();
            let media_files = Arc::new(MockMediaFileRepo::default());
            seed_on(&share, &media_files, "file-000", "Movies/a.mkv", b"one").await;
            seed_on(&share, &media_files, "file-001", "Movies/b.mkv", b"two").await;
            let before = rows(&media_files).await;
            let app = bootstrap_backfill(media_files.clone());
            share.refuse_connections(Some(refusal));

            let away = run(&app).await;

            assert_eq!((away.hashed, away.failed), (0, 1), "{:?}", away.failures);
            assert_eq!(away.skipped_unavailable, 1, "the share is asked once");
            assert_eq!(
                away.failures[0]
                    .reason_code
                    .as_ref()
                    .map(|reason| reason.code()),
                Some(reason)
            );
            assert_eq!(
                away.stop_reason,
                Some(FullHashBackfillStopReason::QueueDrained)
            );
            assert!(hashed_ids(&media_files).await.is_empty());
            assert_eq!(rows(&media_files).await, before);

            share.refuse_connections(None);
            assert_eq!(run(&app).await.hashed, 2);
            assert_eq!(rows(&media_files).await, before);
        }
    }

    #[tokio::test]
    async fn a_share_that_is_not_connected_is_named_as_that() {
        let media_files = Arc::new(MockMediaFileRepo::default());
        let path = Path::new("/smb/fixture-absent.invalid/media/Movies/a.mkv");
        let mut row = seed_row("file-000", path, "title-1");
        row.size_bytes = 3;
        media_files.store.lock().await.push(row);
        let app = bootstrap_backfill(media_files.clone());

        let summary = run(&app).await;

        assert_eq!(summary.failed, 1);
        assert_eq!(
            summary.failures[0]
                .reason_code
                .as_ref()
                .map(|reason| reason.code()),
            Some(crate::FsSafetyReason::NetworkShareNotConnected.code())
        );
        assert!(hashed_ids(&media_files).await.is_empty());
    }

    /// A read refused partway keeps the file queued with its reason, and a
    /// file of the same share that answers is still hashed.
    #[tokio::test]
    async fn a_read_the_share_refuses_keeps_the_file_queued() {
        let share = Arc::new(TestShare::mount());
        let media_files = Arc::new(MockMediaFileRepo::default());
        seed_on(&share, &media_files, "file-000", "Movies/a.mkv", b"one").await;
        seed_on(&share, &media_files, "file-001", "Movies/b.mkv", b"two").await;
        let refusing = share.clone();
        *media_files.before_file_id_read.lock().unwrap() =
            Some(Box::new(move |id: &str, _: &mut Vec<TitleMediaFile>| {
                refusing.refuse(
                    ShareCall::OpenToRead,
                    (id == "file-000").then_some(CallRefusal::AccessDenied),
                );
            }));
        let app = bootstrap_backfill(media_files.clone());

        let summary = run(&app).await;

        assert_eq!((summary.hashed, summary.failed), (1, 1));
        assert_eq!(
            summary.failures[0]
                .reason_code
                .as_ref()
                .map(|reason| reason.code()),
            Some(crate::FsSafetyReason::NetworkShareAccessDenied.code())
        );
        assert_eq!(hashed_ids(&media_files).await, vec!["file-001"]);
    }

    /// A file that grows after the first look publishes no hash, on a local
    /// disk and on a share alike.
    #[tokio::test]
    async fn a_file_that_grows_while_it_is_hashed_stays_queued() {
        let share = Arc::new(TestShare::mount());
        let local = tempfile::tempdir().expect("tempdir");
        let media_files = Arc::new(MockMediaFileRepo::default());
        seed_unhashed_files(&media_files, local.path(), 1).await;
        seed_on(&share, &media_files, "file-001", "Movies/b.mkv", b"two").await;
        let (growing, grown) = (share.clone(), local.path().join("file-000.mkv"));
        *media_files.before_file_id_read.lock().unwrap() =
            Some(Box::new(move |id: &str, _: &mut Vec<TitleMediaFile>| {
                if id == "file-001" {
                    growing.append("Movies/b.mkv", b" more");
                } else {
                    std::fs::write(&grown, b"longer contents than before").expect("grow");
                }
            }));
        let app = bootstrap_backfill(media_files.clone());

        let summary = run(&app).await;

        assert_eq!((summary.hashed, summary.failed), (0, 2));
        assert_eq!(summary.failures[0].reason, summary.failures[1].reason);
        assert_eq!(
            summary.failures[0].reason_code,
            summary.failures[1].reason_code
        );
        assert!(hashed_ids(&media_files).await.is_empty());
    }
}
