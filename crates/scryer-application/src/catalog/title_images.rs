use super::*;
use chrono::{DateTime, Local, NaiveDate, TimeZone, Timelike, Utc};
use serde::Serialize;
use std::collections::VecDeque;
use std::time::Duration;
use tokio_util::sync::CancellationToken;
use tracing::{info, warn};

crate::reason_codes! {
    /// Why an image processing run (artwork encoding, the title image cache
    /// refresh, the poster overlay pass) ended the way it did.
    /// Clients key translations on the codes, so adding, renaming, or removing one
    /// must be deliberate.
    pub enum ImageJobReason {
        /// A scheduled artwork run stopped because the nightly window closed;
        /// the remaining artwork waits for the next window.
        OutsideWindow => "IMAGE_JOB_OUTSIDE_WINDOW",
        /// The run finished, but some images failed and stay pending for a
        /// later run.
        ImagesFailed => "IMAGE_JOB_IMAGES_FAILED",
        /// The poster overlay pass finished, but syncing overlay collections to
        /// the media servers failed.
        CollectionSyncFailed => "IMAGE_JOB_COLLECTION_SYNC_FAILED",
    }
}

const SCHEDULE_POLL: Duration = Duration::from_mins(1);

/// The host-local hours artwork is encoded in unless someone starts it.
pub(crate) const ARTWORK_WINDOW: crate::JobScheduleWindow = crate::JobScheduleWindow {
    start_hour: 3,
    end_hour: 9,
};

/// What the artwork job is doing, as its listing says it.
#[derive(Clone, Debug)]
pub(crate) enum ArtworkJobState {
    Waiting(crate::JobWaitReason),
    /// The progress line of the current or last run.
    Progress(String),
}

impl ArtworkJobState {
    pub(crate) fn wait_reason(&self) -> Option<crate::JobWaitReason> {
        match self {
            Self::Waiting(reason) => Some(*reason),
            Self::Progress(_) => None,
        }
    }
}

impl std::fmt::Display for ArtworkJobState {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use crate::JobWaitReason;
        f.write_str(match self {
            Self::Progress(text) => text,
            Self::Waiting(JobWaitReason::NightlyWindow) => "Waiting for the nightly window",
            Self::Waiting(JobWaitReason::LibraryScans) => "Waiting for library scans",
            Self::Waiting(JobWaitReason::PendingWork) => "Waiting for pending artwork",
            Self::Waiting(JobWaitReason::RetryAfterError) => {
                "Waiting one minute to retry after an artwork job error"
            }
            Self::Waiting(JobWaitReason::RepeatedErrors) => {
                "Waiting for the next window or artwork wake after repeated job errors"
            }
        })
    }
}

/// How many refresh candidates one selection query fetches. Sized well above the
/// encode concurrency so the `titles` scan is amortised across many encode groups,
/// and small enough that a run abandoned mid-batch discards little work.
const ARTWORK_SELECTION_BATCH: usize = 128;

pub(crate) fn artwork_window_open<T: TimeZone>(now: &DateTime<T>) -> bool {
    (ARTWORK_WINDOW.start_hour..ARTWORK_WINDOW.end_hour).contains(&now.hour())
}

/// Resolve each calendar day's opening independently so DST never becomes a 24-hour timer.
pub(crate) fn next_artwork_window<T: TimeZone>(
    now: &DateTime<T>,
    include_current: bool,
) -> Option<DateTime<Utc>> {
    if include_current && artwork_window_open(now) {
        return Some(now.with_timezone(&Utc));
    }
    let zone = now.timezone();
    let mut date = now.date_naive();
    if now.hour() >= ARTWORK_WINDOW.start_hour {
        date = date.succ_opt()?;
    }
    for _ in 0..3 {
        // If 03:00 does not exist, use the first valid minute within the window.
        for minute in ARTWORK_WINDOW.start_hour * 60..ARTWORK_WINDOW.end_hour * 60 {
            let local = date.and_hms_opt(minute / 60, minute % 60, 0)?;
            if let Some(candidate) = zone.from_local_datetime(&local).earliest()
                && candidate > *now
            {
                return Some(candidate.with_timezone(&Utc));
            }
        }
        date = date.succ_opt()?;
    }
    None
}

#[derive(Default, Serialize)]
pub(crate) struct ArtworkEncodingSummary {
    pub concurrency: usize,
    pub processed: usize,
    pub failed: usize,
    pub reason: String,
    /// Reason code for how the run stopped short of the backlog, when it
    /// did; the run records it as its outcome.
    #[serde(skip)]
    pub outcome: Option<crate::reason_codes::CarriedReason>,
}

impl ArtworkEncodingSummary {
    pub(crate) fn text(&self) -> String {
        format!(
            "{}; {} concurrent images; {} processed, {} failed",
            self.reason, self.concurrency, self.processed, self.failed
        )
    }
}

impl AppUseCase {
    async fn has_pending_artwork(&self) -> AppResult<bool> {
        if !self
            .services
            .library
            .title_images
            .list_title_image_refresh_work(1, &[])
            .await?
            .is_empty()
        {
            return Ok(true);
        }
        Ok(!self
            .services
            .library
            .image_proxy_cache_control
            .list_cached_jpegs(1, None)
            .await?
            .is_empty())
    }

    /// Show the run's counts and step at once; store them at most once per
    /// [`crate::jobs::handle::PROGRESS_PERSIST_INTERVAL`]. The run's end
    /// stores the last of them.
    pub(crate) async fn artwork_progress(
        &self,
        run: &JobRunRecord,
        summary: &ArtworkEncodingSummary,
        phase: crate::jobs::image_runs::ImageJobPhase,
        persisted_at: &mut Option<std::time::Instant>,
    ) -> AppResult<()> {
        let mut current = run.clone();
        current.progress_json = Some(
            scryer_codec::json::to_string(summary)
                .map_err(|error| AppError::Repository(error.to_string()))?,
        );
        current.summary_text = Some(summary.text());
        current.activity.progress = crate::jobs::image_runs::progress(
            (summary.processed + summary.failed) as u64,
            None,
            JobProgressUnit::Items,
            phase,
        );
        current.updated_at = Utc::now();
        let due = persisted_at
            .is_none_or(|at| at.elapsed() >= crate::jobs::handle::PROGRESS_PERSIST_INTERVAL);
        let current = if due {
            *persisted_at = Some(std::time::Instant::now());
            self.services
                .events
                .job_runs
                .update_job_run(&current)
                .await?
        } else {
            current
        };
        self.runtime
            .jobs
            .job_run_tracker
            .upsert_active_run(JobRun::from_record(&current, None))
            .await;
        *self.runtime.catalog.artwork_job_state.write().await =
            ArtworkJobState::Progress(summary.text());
        Ok(())
    }

    /// Encode pending artwork until the backlog drains, the window closes or
    /// `token` (the run's own, a child of the artwork shutdown) is cancelled.
    pub(crate) async fn run_artwork_encoding(
        &self,
        run: &JobRunRecord,
        token: &CancellationToken,
    ) -> AppResult<ArtworkEncodingSummary> {
        let app = self.clone();
        let run = run.clone();
        let token = token.clone();
        // Dropping the caller must not release disk admission while an encoder or
        // a blocking filesystem operation is still running.
        tokio::spawn(async move {
            // The artwork pool has one worker per image the tier encodes at
            // once, so the run admits that many.
            let tier = app
                .services
                .config
                .host_tier
                .unwrap_or_else(crate::host_tier::host_tier);
            let workers = tier.artwork_workers();
            info!(
                host_tier = tier.as_str(),
                workers, "artwork run CPU budget selected"
            );
            app.services
                .library
                .title_image_processor
                .start_encoding_workers()
                .await?;
            app.run_artwork_encoding_with_workers(&run, workers, &token, &|| {
                app.runtime.environment.now().with_timezone(&Local)
            })
            .await
        })
        .await
        .map_err(|error| AppError::RepositoryFailed {
            message: format!("artwork invocation failed: {error}"),
            reason: crate::JobsReason::TaskFailed.code(),
        })?
    }

    pub(crate) async fn run_artwork_encoding_with_workers(
        &self,
        run: &JobRunRecord,
        workers: usize,
        token: &CancellationToken,
        now: &(dyn Fn() -> DateTime<Local> + Send + Sync),
    ) -> AppResult<ArtworkEncodingSummary> {
        let manual = run.trigger_source == JobTriggerSource::Manual;
        let mut summary = ArtworkEncodingSummary {
            concurrency: workers,
            ..Default::default()
        };
        let mut persisted_at = None;
        let Some(_disk_admission) = self.acquire_image_maintenance(token).await else {
            self.artwork_stopped(&mut summary);
            return Ok(summary);
        };
        let mut skipped = Vec::new();
        // A title whose artwork the host called gone in this run is left for
        // the next run: its next artwork waits instead of being fetched
        // right behind the one that failed.
        let mut gone = std::collections::HashSet::<(String, TitleImageKind)>::new();
        let mut jpeg_cursor: Option<(String, String)> = None;
        // Selection is decoupled from encode concurrency: the driving query scans
        // `titles` in `created_at` order, so asking it for one worker-sized batch per
        // group re-ran that scan thousands of times over a large catalog. One larger
        // fetch feeds many groups from memory; each group still re-checks the window,
        // the scan tracker and the maintenance lock before it spawns.
        let mut pending: VecDeque<TitleImageSyncTask> = VecDeque::new();
        loop {
            if token.is_cancelled() {
                self.artwork_stopped(&mut summary);
                break;
            }
            if !manual && !artwork_window_open(&now()) {
                summary.reason = "Waiting for the next nightly window".into();
                summary.outcome = Some(crate::ImageJobReason::OutsideWindow.into());
                break;
            }
            if !self
                .runtime
                .library
                .library_scan_tracker
                .list_active()
                .await
                .is_empty()
            {
                summary.reason = "Waiting for library scans".into();
                self.artwork_progress(
                    run,
                    &summary,
                    crate::jobs::image_runs::ImageJobPhase::WaitingForScans,
                    &mut persisted_at,
                )
                .await?;
                tokio::select! {
                    _ = token.cancelled() => {},
                    _ = self.runtime.library.library_scan_tracker.wait_until_idle() => {},
                    _ = tokio::time::sleep(SCHEDULE_POLL) => {},
                }
                continue;
            }
            // A waiting maintenance writer gets a turn after every bounded group.
            let maintenance = tokio::select! {
                _ = token.cancelled() => continue,
                _ = tokio::time::sleep(SCHEDULE_POLL) => continue,
                guard = self.runtime.catalog.title_image_maintenance_lock.read() => guard,
            };
            if token.is_cancelled() || (!manual && !artwork_window_open(&now())) {
                continue;
            }
            let mut batch = Vec::with_capacity(workers);
            while batch.len() < workers {
                // Refilled only while nothing is taken yet: a refill would list
                // the tasks already in this batch again.
                if pending.is_empty() && batch.is_empty() {
                    pending.extend(
                        self.services
                            .library
                            .title_images
                            .list_title_image_refresh_work(ARTWORK_SELECTION_BATCH, &skipped)
                            .await?,
                    );
                }
                let Some(task) = pending.pop_front() else {
                    break;
                };
                if gone.contains(&(task.title_id.clone(), task.kind)) {
                    // Skipped work is not listed again in this run.
                    skipped.push(task);
                } else {
                    batch.push(task);
                }
            }
            let jpegs = if batch.is_empty() {
                self.services
                    .library
                    .image_proxy_cache_control
                    .list_cached_jpegs(
                        workers,
                        jpeg_cursor
                            .as_ref()
                            .map(|(token, variant)| (token.as_str(), variant.as_str())),
                    )
                    .await?
            } else {
                Vec::new()
            };
            if batch.is_empty() && jpegs.is_empty() {
                summary.reason = if summary.failed == 0 {
                    "Artwork backlog drained"
                } else {
                    "Artwork drained; failed images remain pending for a later run"
                }
                .into();
                summary.outcome =
                    (summary.failed > 0).then_some(crate::ImageJobReason::ImagesFailed.into());
                break;
            }

            summary.reason = "Encoding artwork".into();
            self.artwork_progress(
                run,
                &summary,
                crate::jobs::image_runs::ImageJobPhase::Encoding,
                &mut persisted_at,
            )
            .await?;
            let mut tasks = tokio::task::JoinSet::new();
            for task in batch.into_iter().take(workers) {
                // Fetching is part of admission: decoded inputs cannot accumulate outside the budget.
                if token.is_cancelled() || (!manual && !artwork_window_open(&now())) {
                    break;
                }
                let app = self.clone();
                tasks.spawn(async move {
                    let result = app
                        .adopt_title_artwork(
                            &task.title_id,
                            task.kind,
                            &task.source_url,
                            task.variants.clone(),
                        )
                        .await;
                    (Some(task), result)
                });
            }
            for entry in jpegs.into_iter().take(workers) {
                if token.is_cancelled() || (!manual && !artwork_window_open(&now())) {
                    break;
                }
                jpeg_cursor = Some((entry.token.clone(), entry.variant.clone()));
                let app = self.clone();
                tasks.spawn(async move {
                    let result = app.services.library.image_proxy_cache_control
                        .optimize_cached_jpeg(entry.clone(), app.services.library.title_image_processor.clone())
                        .await;
                    if let Err(error) = &result {
                        warn!(token = %entry.token, variant = %entry.variant, %error, "cached JPEG failed; deferring");
                    }
                    (None, result)
                });
            }
            // Cutoff and shutdown stop new admission, but drain current images:
            // aborting an async task cannot stop its outstanding blocking I/O.
            let mut panic_error = None;
            while let Some(result) = tasks.join_next().await {
                match result {
                    Ok((_, Ok(true))) => summary.processed += 1,
                    Ok((_, Ok(false))) => {}
                    Ok((task, Err(error))) => {
                        if let Some(task) = task {
                            warn!(title_id = %task.title_id, %error, "artwork image failed; deferring");
                            if crate::catalog::title_artwork::is_image_source_gone(&error) {
                                gone.insert((task.title_id.clone(), task.kind));
                            }
                            skipped.push(task);
                        }
                        summary.failed += 1;
                    }
                    Err(error) => {
                        summary.failed += 1;
                        panic_error = Some(error);
                    }
                }
            }
            drop(maintenance);
            self.artwork_progress(
                run,
                &summary,
                crate::jobs::image_runs::ImageJobPhase::Encoding,
                &mut persisted_at,
            )
            .await?;
            if let Some(error) = panic_error {
                // Without a task identity we cannot safely exclude a panicking item and keep draining.
                return Err(AppError::RepositoryFailed {
                    message: format!("artwork worker task failed: {error}"),
                    reason: crate::JobsReason::TaskFailed.code(),
                });
            }
        }
        self.artwork_progress(
            run,
            &summary,
            crate::jobs::image_runs::ImageJobPhase::Encoding,
            &mut persisted_at,
        )
        .await?;
        info!(processed = summary.processed, failed = summary.failed, workers, reason = %summary.reason, "artwork run settled");
        Ok(summary)
    }

    /// Why a run stopped on its token: the artwork shutdown, or a cancel of
    /// that run alone.
    fn artwork_stopped(&self, summary: &mut ArtworkEncodingSummary) {
        if self.runtime.catalog.artwork_shutdown.is_cancelled() {
            summary.reason = "Stopped for shutdown; remaining artwork is pending".into();
            summary.outcome = Some(crate::JobsReason::ArtworkEncodingShuttingDown.into());
        } else {
            summary.reason = "Stopped on request; remaining artwork is pending".into();
        }
    }
}

pub async fn start_background_title_image_loop(app: AppUseCase, token: CancellationToken) {
    // The job runner also serves manual requests. Both kinds observe this shutdown signal.
    let shutdown = app.runtime.catalog.artwork_shutdown.clone();
    let shutdown_watch = token.clone();
    tokio::spawn(async move {
        shutdown_watch.cancelled().await;
        shutdown.cancel();
    });

    let services = app.runtime.jobs.service_tracker.clone();
    services.register(crate::ServiceKey::ArtworkSchedule);
    let mut pending_wake = true;
    let mut consecutive_failures = 0;
    let mut previous_open = false;
    let mut previous_date: Option<NaiveDate> = None;
    loop {
        if token.is_cancelled() {
            return;
        }
        let now = app.runtime.environment.now().with_timezone(&Local);
        let open = artwork_window_open(&now);
        if open && (!previous_open || previous_date != Some(now.date_naive())) {
            pending_wake = true;
            consecutive_failures = 0;
        }
        previous_open = open;
        previous_date = Some(now.date_naive());

        let active = app
            .runtime
            .jobs
            .job_run_tracker
            .has_active_job(JobKey::ArtworkEncoding)
            .await;
        if !active {
            let waiting_on_scans = open
                && !app
                    .runtime
                    .library
                    .library_scan_tracker
                    .list_active()
                    .await
                    .is_empty();
            let reason = if !open {
                crate::JobWaitReason::NightlyWindow
            } else if waiting_on_scans {
                crate::JobWaitReason::LibraryScans
            } else {
                crate::JobWaitReason::PendingWork
            };
            *app.runtime.catalog.artwork_job_state.write().await = ArtworkJobState::Waiting(reason);
            let next = next_artwork_window(&now, open && pending_wake);
            if let Some(next) = next
                && app
                    .runtime
                    .jobs
                    .job_run_tracker
                    .next_run_at(JobKey::ArtworkEncoding)
                    .await
                    != Some(next)
            {
                app.advertise_job_next_run_at(JobKey::ArtworkEncoding, next)
                    .await;
            }
            if !open {
                services.scheduled(crate::ServiceKey::ArtworkSchedule, next);
            } else if waiting_on_scans {
                services.waiting(crate::ServiceKey::ArtworkSchedule, None);
            }
            if open
                && pending_wake
                && app
                    .runtime
                    .library
                    .library_scan_tracker
                    .list_active()
                    .await
                    .is_empty()
            {
                pending_wake = false;
                let result = match app.has_pending_artwork().await {
                    Ok(true) => {
                        services.busy(crate::ServiceKey::ArtworkSchedule);
                        let result = app
                            .run_scheduled_job_now(
                                JobKey::ArtworkEncoding,
                                JobTriggerSource::ScheduledDaily,
                            )
                            .await;
                        if result.is_ok() {
                            services.finished(crate::ServiceKey::ArtworkSchedule, None);
                        }
                        result
                    }
                    Ok(_) => {
                        services.idle(crate::ServiceKey::ArtworkSchedule, None);
                        Ok(())
                    }
                    Err(error) => Err(error),
                };
                if let Err(error) = result {
                    services.failing(crate::ServiceKey::ArtworkSchedule, &error.to_string(), None);
                    consecutive_failures += 1;
                    pending_wake = consecutive_failures < 3;
                    warn!(%error, consecutive_failures, retrying = pending_wake, "scheduled artwork attempt failed");
                    *app.runtime.catalog.artwork_job_state.write().await =
                        ArtworkJobState::Waiting(if pending_wake {
                            crate::JobWaitReason::RetryAfterError
                        } else {
                            crate::JobWaitReason::RepeatedErrors
                        });
                    // Keep transient failures retryable without spinning on a broken repository.
                    // Every retry returns through the wall-clock, scan, and shutdown gates.
                    tokio::select! {
                        _ = token.cancelled() => return,
                        _ = tokio::time::sleep(SCHEDULE_POLL) => {},
                    }
                } else {
                    consecutive_failures = 0;
                }
                continue;
            }
        }
        tokio::select! {
            _ = token.cancelled() => return,
            _ = app.runtime.catalog.poster_wake.notified() => pending_wake = true,
            _ = app.runtime.catalog.fanart_wake.notified() => pending_wake = true,
            _ = app.services.library.image_proxy_cache_control.wait_for_cached_jpeg() => pending_wake = true,
            _ = tokio::time::sleep(SCHEDULE_POLL) => {},
        }
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;
    use chrono::FixedOffset;

    #[test]
    fn the_listing_keeps_its_wording_for_every_state() {
        use crate::JobWaitReason;
        for (reason, text) in [
            (
                JobWaitReason::NightlyWindow,
                "Waiting for the nightly window",
            ),
            (JobWaitReason::LibraryScans, "Waiting for library scans"),
            (JobWaitReason::PendingWork, "Waiting for pending artwork"),
            (
                JobWaitReason::RetryAfterError,
                "Waiting one minute to retry after an artwork job error",
            ),
            (
                JobWaitReason::RepeatedErrors,
                "Waiting for the next window or artwork wake after repeated job errors",
            ),
        ] {
            let state = ArtworkJobState::Waiting(reason);
            assert_eq!(state.to_string(), text);
            assert_eq!(state.wait_reason(), Some(reason));
        }
        let running = ArtworkJobState::Progress("3 processed".into());
        assert_eq!(running.to_string(), "3 processed");
        assert_eq!(running.wait_reason(), None);
    }

    #[test]
    fn window_boundaries_and_next_day_follow_local_wall_clock() {
        let zone = FixedOffset::west_opt(6 * 3600).unwrap();
        for (hour, minute, open) in [(2, 59, false), (3, 0, true), (8, 59, true), (9, 0, false)] {
            let now = zone.with_ymd_and_hms(2026, 9, 7, hour, minute, 0).unwrap();
            assert_eq!(artwork_window_open(&now), open);
            let next = next_artwork_window(&now, true)
                .unwrap()
                .with_timezone(&zone);
            if open {
                assert_eq!(next, now);
            } else {
                assert_eq!(next.hour(), 3);
                assert_eq!(
                    next.date_naive(),
                    now.date_naive() + chrono::Duration::days(i64::from(hour >= 9))
                );
            }
        }
    }

    /// The run admits the tier's artwork workers as they are, with no cap
    /// at the cores: every tier a host can have gives at least one worker
    /// and never more than its cores (or one when none are reported).
    #[test]
    fn host_tier_selects_the_run_budget_within_the_cores() {
        use crate::host_tier::{HostTier, host_tier, host_tier_for};
        assert_eq!(HostTier::Small.artwork_workers(), 1);
        assert_eq!(HostTier::Standard.artwork_workers(), 4);
        for memory in [None, Some(1 << 30), Some(8 << 30), Some(64 << 30)] {
            for cpus in 0..=64 {
                let workers = host_tier_for(memory, cpus).artwork_workers();
                assert!(workers >= 1 && workers <= cpus.max(1), "{memory:?} {cpus}");
            }
        }
        let cores = std::thread::available_parallelism().map_or(1, |n| n.get());
        assert!(host_tier().artwork_workers() <= cores);
    }

    #[cfg(unix)]
    #[test]
    fn artwork_local_calendar_handles_dst_without_mutating_parent_timezone() {
        const CHILD: &str = "SCRYER_ARTWORK_DST_TEST";
        if std::env::var_os(CHILD).is_none() {
            let output = std::process::Command::new(std::env::current_exe().unwrap())
                .args(["--exact", "catalog::title_images::tests::artwork_local_calendar_handles_dst_without_mutating_parent_timezone", "--nocapture"])
                .env(CHILD, "1")
                .env("TZ", "Europe/Helsinki")
                .output().unwrap();
            assert!(
                output.status.success()
                    && String::from_utf8_lossy(&output.stdout).contains("1 passed"),
                "{}",
                String::from_utf8_lossy(&output.stdout)
            );
            return;
        }
        // Helsinki skips 03:00 in spring and repeats it in autumn.
        let before_gap = Local.with_ymd_and_hms(2026, 3, 29, 2, 59, 0).unwrap();
        let opening = next_artwork_window(&before_gap, true)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(opening.hour(), 4);
        assert!(artwork_window_open(&opening));
        let next_day = next_artwork_window(&opening, false)
            .unwrap()
            .with_timezone(&Local);
        assert_eq!(next_day.hour(), 3);
        assert_eq!(
            next_day.date_naive(),
            opening.date_naive().succ_opt().unwrap()
        );

        let repeated = Local.with_ymd_and_hms(2026, 10, 25, 3, 30, 0);
        let first = repeated.earliest().unwrap();
        let second = repeated.latest().unwrap();
        assert_ne!(first.offset(), second.offset());
        assert!(artwork_window_open(&first));
        assert!(artwork_window_open(&second));
        let at_end = Local.with_ymd_and_hms(2026, 10, 25, 9, 0, 0).unwrap();
        assert!(!artwork_window_open(&at_end));
    }
}
