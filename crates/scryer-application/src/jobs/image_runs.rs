//! What the image processing runs (artwork encoding, the title image cache
//! refresh and the poster overlay pass) report to Activity: the step each
//! is on, and the reason a run records when it ends short of a clean finish.

use crate::reason_codes::CarriedReason;
use crate::*;

crate::reason_codes! {
    /// The step an image processing run shows.
    pub(crate) enum ImageJobPhase {
        /// The step an artwork run shows while it waits for library scans to end.
        WaitingForScans => "IMAGE_JOB_WAITING_FOR_SCANS",
        /// The step an artwork run shows while it encodes images.
        Encoding => "IMAGE_JOB_ENCODING",
        /// The step a cache refresh shows while it asks for fresh artwork URLs.
        RefreshingUrls => "IMAGE_JOB_REFRESHING_URLS",
        /// The step a cache refresh shows while it empties the image caches.
        ClearingCache => "IMAGE_JOB_CLEARING_CACHE",
        /// The step the poster overlay pass shows while it renders posters.
        Rendering => "IMAGE_JOB_RENDERING",
    }
}

/// Jobs whose whole purpose is processing images.
pub(crate) fn is_image_job(job_key: JobKey) -> bool {
    matches!(
        job_key,
        JobKey::ArtworkEncoding | JobKey::TitleImageCacheRefresh | JobKey::PosterOverlayReconcile
    )
}

/// The reason a failed image run records: the error's own code, or the
/// generic task failure when the error names none.
pub(crate) fn failure_reason(error: &AppError) -> CarriedReason {
    CarriedReason::of(error).unwrap_or(crate::JobsReason::TaskFailed.into())
}

/// Progress in `unit`, on the step `phase`.
pub(crate) fn progress(
    done: u64,
    total: Option<u64>,
    unit: JobProgressUnit,
    phase: ImageJobPhase,
) -> JobRunProgress {
    JobRunProgress {
        done: Some(i64::try_from(done).unwrap_or(i64::MAX)),
        total: total.map(|total| i64::try_from(total).unwrap_or(i64::MAX)),
        unit: Some(unit),
        phase: Some(phase.code().to_string()),
        ..Default::default()
    }
}

/// Hold the progress a body reported to the tracker for the run's end, so
/// the terminal write stores it. Progress the handle already holds wins.
pub(crate) async fn hold_tracked_progress(app: &AppUseCase, handle: &mut JobRunHandle) {
    if !handle.record().activity.progress.is_empty() {
        return;
    }
    if let Some(active) = app
        .runtime
        .jobs
        .job_run_tracker
        .active_run(handle.id())
        .await
        && !active.activity.progress.is_empty()
    {
        handle.set_final_progress(active.activity.progress);
    }
}

/// Record why the run ended, here and in the tracker; the run's end stores
/// it.
pub(crate) async fn record_outcome_reason(handle: &mut JobRunHandle, reason: CarriedReason) {
    handle
        .update_activity(|activity| activity.outcome_reason = Some(reason.code().to_string()))
        .await;
}

/// An artwork run stops on its own token, a child of the artwork shutdown:
/// a cancel stops that run at its next safe point, and a shutdown still
/// stops every run. Other jobs keep their registration.
pub(crate) fn with_run_token(
    app: &AppUseCase,
    job_key: JobKey,
    registration: JobRunRegistration,
) -> JobRunRegistration {
    if job_key != JobKey::ArtworkEncoding {
        return registration;
    }
    registration
        .cancellation(app.runtime.catalog.artwork_shutdown.child_token())
        .cancellable()
}
