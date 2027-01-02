use super::*;
use crate::catalog_workflow::{
    HYDRATION_BULK_BATCH_SIZE, HydrationSource, HydrationTarget, movie_title_ref, series_title_ref,
};
use crate::error_reasons::catalog::AnimeSeriesReason;
use crate::escalation_backoff::METADATA_GATEWAY_BATCH_BACKOFF_LADDER;
use crate::polling_worker::PollingWorker;
use std::time::Duration;
use tracing::{debug, info, warn};

const TITLE_HYDRATION_MAX_BATCH: usize = HYDRATION_BULK_BATCH_SIZE;
const TITLE_HYDRATION_IDLE_POLL_INTERVAL: Duration = Duration::from_secs(30);
const TITLE_HYDRATION_RETRY_BASE: Duration = Duration::from_secs(10);
const TITLE_HYDRATION_RETRY_MAX: Duration = Duration::from_mins(5);
const TITLE_HYDRATION_MAX_ATTEMPTS: i64 = 12;
const GATEWAY_WAIT_MIN: chrono::Duration = chrono::Duration::minutes(1);
const GATEWAY_WAIT_MAX: chrono::Duration = chrono::Duration::hours(6);
const GATEWAY_WAIT_LONG: chrono::Duration = chrono::Duration::hours(24);
const MOVIE_SMG_IDENTITY_BACKFILL_MAX_BATCH: usize = 200;
const MOVIE_SMG_IDENTITY_BACKFILL_MAX_ATTEMPTS: i64 = 5;
const MOVIE_SMG_IDENTITY_BACKFILL_TICK_INTERVAL: Duration = Duration::from_secs(5);
const MOVIE_SMG_IDENTITY_BACKFILL_RESUME_AFTER_KEY: &str =
    "catalog.movie_smg_identity_backfill_resume_after";

fn active_scan_facet_labels(facets: &[MediaFacet]) -> Vec<&'static str> {
    facets.iter().map(MediaFacet::as_str).collect()
}

#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct MovieSmgIdentityBackfillSummary {
    pub(crate) linked: usize,
    pub(crate) unresolved: usize,
    pub(crate) errors: usize,
}

pub(crate) enum MovieSmgIdentityBackfillTick {
    Completed(MovieSmgIdentityBackfillSummary),
    Cancelled,
    Failed(crate::AppError),
}

impl AppUseCase {
    async fn movie_smg_identity_backfill_resume_position(&self) -> AppResult<Option<String>> {
        let value_json = self
            .services
            .config
            .settings
            .get_setting_json_explicit(
                SETTINGS_SCOPE_SYSTEM,
                MOVIE_SMG_IDENTITY_BACKFILL_RESUME_AFTER_KEY,
                None,
            )
            .await?;
        Ok(value_json
            .and_then(|value_json| scryer_codec::json::from_str::<String>(&value_json).ok())
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty()))
    }

    async fn store_movie_smg_identity_backfill_resume_position(
        &self,
        position: Option<&str>,
    ) -> AppResult<()> {
        let value_json = scryer_codec::json::to_string(position.unwrap_or_default())
            .map_err(|error| crate::AppError::Repository(error.to_string()))?;
        self.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                MOVIE_SMG_IDENTITY_BACKFILL_RESUME_AFTER_KEY,
                None,
                value_json,
                "system",
                None,
            )
            .await
    }
}

pub(crate) async fn run_movie_smg_identity_backfill_tick(
    app: &AppUseCase,
    token: &tokio_util::sync::CancellationToken,
    limit: usize,
) -> MovieSmgIdentityBackfillTick {
    if limit == 0 {
        return MovieSmgIdentityBackfillTick::Completed(MovieSmgIdentityBackfillSummary::default());
    }

    let after_id = tokio::select! {
        _ = token.cancelled() => return MovieSmgIdentityBackfillTick::Cancelled,
        result = app.movie_smg_identity_backfill_resume_position() => match result {
            Ok(after_id) => after_id,
            Err(error) => return MovieSmgIdentityBackfillTick::Failed(error),
        },
    };
    let titles = tokio::select! {
        _ = token.cancelled() => return MovieSmgIdentityBackfillTick::Cancelled,
        result = app.services.catalog.titles.list_movie_titles_missing_smg_id_after_id(after_id.as_deref(), limit) => match result {
            Ok(titles) => titles,
            Err(error) => return MovieSmgIdentityBackfillTick::Failed(error),
        },
    };

    if titles.is_empty() {
        return MovieSmgIdentityBackfillTick::Completed(MovieSmgIdentityBackfillSummary::default());
    }

    let next_cursor = titles
        .last()
        .map(|title| title.id.clone())
        .and_then(|candidate| {
            after_id
                .as_deref()
                .filter(|after_id| candidate.as_str() <= *after_id)
                .map(str::to_string)
                .or(Some(candidate))
        });
    let mut summary = MovieSmgIdentityBackfillSummary::default();
    let mut unresolved_title_ids = Vec::new();
    let candidates = titles
        .into_iter()
        .filter_map(|title| match movie_title_ref(&title) {
            Some(reference) => Some((title, reference)),
            None => {
                unresolved_title_ids.push(title.id);
                None
            }
        })
        .collect::<Vec<_>>();
    let references = candidates
        .iter()
        .map(|(_, reference)| reference.clone())
        .collect::<Vec<_>>();

    if !references.is_empty() {
        let resolutions = tokio::select! {
            _ = token.cancelled() => return MovieSmgIdentityBackfillTick::Cancelled,
            result = app.services.library.metadata_gateway.resolve_movie_titles(&references, false) => match result {
                Ok(resolutions) => resolutions,
                Err(error) => return MovieSmgIdentityBackfillTick::Failed(error),
            },
        };
        let resolutions = resolutions
            .into_iter()
            .map(|resolution| (resolution.ref_index, resolution))
            .collect::<std::collections::HashMap<_, _>>();

        for (index, (title, _)) in candidates.iter().enumerate() {
            let Some(resolution) = resolutions.get(&index) else {
                unresolved_title_ids.push(title.id.clone());
                continue;
            };
            let Some(smg_id) = resolution.resolved.then_some(resolution.smg_id).flatten() else {
                unresolved_title_ids.push(title.id.clone());
                continue;
            };
            let persisted = tokio::select! {
                _ = token.cancelled() => return MovieSmgIdentityBackfillTick::Cancelled,
                result = app.services.catalog.titles.persist_smg_id(&title.id, smg_id, resolution.redirected_from) => result,
            };
            match persisted {
                Ok(()) => {
                    summary.linked += 1;
                    // An SMG id is an external id the matcher indexes.
                    app.invalidate_monitored_title_matcher().await;
                }
                Err(error) => {
                    summary.errors += 1;
                    warn!(
                        title_id = %title.id,
                        smg_id,
                        error = %error,
                        "movie SMG identity backfill: failed to persist title id"
                    );
                }
            }
        }
    }

    for title_id in unresolved_title_ids {
        summary.unresolved += 1;
        let recorded = tokio::select! {
            _ = token.cancelled() => return MovieSmgIdentityBackfillTick::Cancelled,
            result = app.services.catalog.titles.record_movie_smg_identity_backfill_unresolved(&title_id) => result,
        };
        if let Err(error) = recorded {
            summary.errors += 1;
            warn!(
                title_id = %title_id,
                max_attempts = MOVIE_SMG_IDENTITY_BACKFILL_MAX_ATTEMPTS,
                error = %error,
                "movie SMG identity backfill: failed to record unresolved identity attempt"
            );
        }
    }

    if let Err(error) = tokio::select! {
        _ = token.cancelled() => return MovieSmgIdentityBackfillTick::Cancelled,
        result = app.store_movie_smg_identity_backfill_resume_position(next_cursor.as_deref()) => result,
    } {
        summary.errors += 1;
        warn!(error = %error, "movie SMG identity backfill: failed to persist cursor");
    }
    MovieSmgIdentityBackfillTick::Completed(summary)
}

/// When the movie SMG identity backfill may run its next batch.
///
/// A completed batch is followed by the next one after
/// [`MOVIE_SMG_IDENTITY_BACKFILL_TICK_INTERVAL`]. A failed batch leaves the
/// cursor where it was, so the next batch would send the same titles again;
/// consecutive failures therefore climb
/// [`METADATA_GATEWAY_BATCH_BACKOFF_LADDER`], and a gateway `Retry-After`
/// climbs it to the rung that covers the delay. A completed batch resets it.
#[derive(Debug, Default)]
pub(crate) struct MovieSmgIdentityBackfillSchedule {
    next_at: Option<chrono::DateTime<chrono::Utc>>,
    consecutive_failures: usize,
}

impl MovieSmgIdentityBackfillSchedule {
    fn is_due(&self, now: chrono::DateTime<chrono::Utc>) -> bool {
        self.next_at.is_none_or(|next_at| now >= next_at)
    }

    fn after_success(&mut self, now: chrono::DateTime<chrono::Utc>) {
        self.consecutive_failures = 0;
        self.next_at = Some(now + chrono_duration(MOVIE_SMG_IDENTITY_BACKFILL_TICK_INTERVAL));
    }

    /// Record a failed batch and return how long the backfill now waits.
    fn after_failure(
        &mut self,
        now: chrono::DateTime<chrono::Utc>,
        error: &crate::AppError,
    ) -> chrono::Duration {
        let ladder = METADATA_GATEWAY_BATCH_BACKOFF_LADDER;
        let mut level = self.consecutive_failures;
        if let Some(retry_after) = gateway_retry_after(error) {
            level = ladder.level_covering(level, retry_after);
        }
        self.consecutive_failures = level + 1;
        let delay = ladder.period(level);
        self.next_at = Some(now + delay);
        delay
    }
}

/// The wait a failed gateway call asked for, if it named one: a `Retry-After`,
/// or the rest of a cooldown the gateway's own client already recorded.
fn gateway_retry_after(error: &crate::AppError) -> Option<Duration> {
    match error {
        crate::AppError::TemporaryUnavailable {
            retry_after: Some(retry_after),
            ..
        } => Some(*retry_after),
        _ => crate::RateLimitSignal::from_error(error).and_then(|signal| signal.retry_after),
    }
}

fn chrono_duration(duration: Duration) -> chrono::Duration {
    chrono::Duration::from_std(duration).unwrap_or(chrono::Duration::MAX)
}

pub(crate) async fn run_movie_smg_identity_backfill_phase(
    app: &AppUseCase,
    token: &tokio_util::sync::CancellationToken,
    schedule: &mut MovieSmgIdentityBackfillSchedule,
) -> bool {
    let now = app.runtime.environment.now();
    if !schedule.is_due(now) {
        return true;
    }

    match run_movie_smg_identity_backfill_tick(app, token, MOVIE_SMG_IDENTITY_BACKFILL_MAX_BATCH)
        .await
    {
        MovieSmgIdentityBackfillTick::Completed(summary) => {
            schedule.after_success(now);
            if summary.linked > 0 {
                metrics::counter!("scryer_movie_smg_identity_backfill_linked_total")
                    .increment(summary.linked as u64);
            }
            if summary.unresolved > 0 {
                metrics::counter!("scryer_movie_smg_identity_backfill_unresolved_total")
                    .increment(summary.unresolved as u64);
            }
            if summary.errors > 0 {
                metrics::counter!("scryer_movie_smg_identity_backfill_errors_total")
                    .increment(summary.errors as u64);
            }
            if summary.linked > 0 || summary.unresolved > 0 || summary.errors > 0 {
                info!(
                    linked = summary.linked,
                    unresolved = summary.unresolved,
                    errors = summary.errors,
                    "movie SMG identity backfill batch complete"
                );
            }
            true
        }
        MovieSmgIdentityBackfillTick::Cancelled => false,
        MovieSmgIdentityBackfillTick::Failed(error) => {
            metrics::counter!("scryer_movie_smg_identity_backfill_errors_total").increment(1);
            let retry_in = schedule.after_failure(now, &error);
            warn!(
                error = %error,
                consecutive_failures = schedule.consecutive_failures,
                retry_in_secs = retry_in.num_seconds(),
                "movie SMG identity backfill batch failed"
            );
            true
        }
    }
}

/// How long past its last scheduled retry a burst stays open, so a retry the
/// due-title read has not yet counted as due still joins the burst.
const TITLE_HYDRATION_RETRY_GRACE: chrono::Duration = chrono::Duration::seconds(5);

/// The run for one burst of background hydration. It opens at the first
/// batch with work and ends when nothing more is due and no retry it
/// scheduled is still pending, so a burst costs one write to start and one
/// to end; the batches in between, retries included, only show progress.
#[derive(Default)]
struct HydrationBurst {
    open: bool,
    run: Option<JobRunHandle>,
    hydrated: usize,
    failed: usize,
    /// The latest retry this burst scheduled.
    retry_until: Option<chrono::DateTime<chrono::Utc>>,
}

impl HydrationBurst {
    /// A failed title of this burst will be retried at `at`.
    fn retry_scheduled(&mut self, at: chrono::DateTime<chrono::Utc>) {
        if self.open && self.retry_until.is_none_or(|until| until < at) {
            self.retry_until = Some(at);
        }
    }

    /// The retry the open burst still waits for at `now`, if any. While one
    /// is pending, an empty due list is the backoff, not the end of the burst.
    fn pending_retry(
        &self,
        now: chrono::DateTime<chrono::Utc>,
    ) -> Option<chrono::DateTime<chrono::Utc>> {
        self.retry_until
            .filter(|until| self.open && now < *until + TITLE_HYDRATION_RETRY_GRACE)
    }

    /// A batch with work is about to go out.
    async fn begin_batch(&mut self, app: &AppUseCase) {
        if !self.open {
            self.open = true;
            self.run = crate::jobs::services::start_service_run(
                app,
                ServiceKey::TitleHydration,
                JobKey::TitleHydration,
                JobTriggerSource::SystemInternal,
                None,
            )
            .await;
        } else {
            app.runtime.jobs.service_tracker.working(
                ServiceKey::TitleHydration,
                self.run.as_ref().map(JobRunHandle::id),
            );
        }
    }

    /// A batch came back: `hydrated` titles refreshed and `failed` did not.
    async fn batch_done(&mut self, hydrated: usize, failed: usize) {
        self.hydrated += hydrated;
        self.failed += failed;
        if let Some(run) = self.run.as_mut() {
            run.show_progress(JobRunProgress {
                done: Some((self.hydrated + self.failed) as i64),
                unit: Some(JobProgressUnit::Titles),
                ..JobRunProgress::default()
            })
            .await;
        }
    }

    /// Nothing more is due, or the loop stopped: end the burst's run, if one
    /// is open, and leave the service idle.
    async fn end(&mut self, app: &AppUseCase) {
        if !std::mem::take(&mut self.open) {
            return;
        }
        let hydrated = std::mem::take(&mut self.hydrated);
        let failed = std::mem::take(&mut self.failed);
        self.retry_until = None;
        let outcome = JobRunOutcome::Finished {
            summary_text: Some(format!("refreshed {hydrated} titles, {failed} failed")),
            summary_json: None,
            library_scan_progress: None,
            status: (failed > 0).then_some(JobRunStatus::Warning),
        };
        crate::jobs::services::finish_service_run(self.run.take(), outcome).await;
        app.runtime
            .jobs
            .service_tracker
            .finished(ServiceKey::TitleHydration, None);
    }
}

pub async fn start_background_title_hydration_loop(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    let mut burst = HydrationBurst::default();
    title_hydration_loop(app.clone(), token, &mut burst).await;
    burst.end(&app).await;
}

async fn title_hydration_loop(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
    burst: &mut HydrationBurst,
) {
    let worker = PollingWorker::new("title_hydration", token.clone());
    let mut movie_smg_identity_backfill_schedule = MovieSmgIdentityBackfillSchedule::default();
    info!(
        max_batch = TITLE_HYDRATION_MAX_BATCH,
        idle_poll_secs = TITLE_HYDRATION_IDLE_POLL_INTERVAL.as_secs(),
        retry_base_secs = TITLE_HYDRATION_RETRY_BASE.as_secs(),
        retry_max_secs = TITLE_HYDRATION_RETRY_MAX.as_secs(),
        max_attempts = TITLE_HYDRATION_MAX_ATTEMPTS,
        "background title hydration loop started"
    );
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(ServiceKey::TitleHydration);

    loop {
        let blocked_facets = app
            .runtime
            .library
            .library_scan_tracker
            .active_facets()
            .await;
        // A facet turned off for the instance is frozen: none of its titles
        // are refreshed. It is left out of the read only, so a scan's yield
        // below still follows the scan-owned facets alone.
        let mut skipped_facets = blocked_facets.clone();
        for facet in app.disabled_facets().await.unwrap_or_default() {
            if !skipped_facets.contains(&facet) {
                skipped_facets.push(facet);
            }
        }
        let due_titles = match app
            .services
            .catalog
            .titles
            .list_titles_due_for_hydration(TITLE_HYDRATION_MAX_BATCH, &skipped_facets)
            .await
        {
            Ok(due_titles) => due_titles,
            Err(error) => {
                worker.warn_error("list_due_titles", &error);
                services.failing(
                    ServiceKey::TitleHydration,
                    &error.to_string(),
                    chrono::Duration::from_std(Duration::from_secs(2))
                        .ok()
                        .map(|wait| chrono::Utc::now() + wait),
                );
                if !worker.wait_for_sleep(Duration::from_secs(2)).await {
                    return;
                }
                continue;
            }
        };

        metrics::gauge!("scryer_title_metadata_hydration_pending").set(due_titles.len() as f64);

        if due_titles.is_empty() {
            let pending_retry = burst.pending_retry(app.runtime.environment.now());
            if pending_retry.is_none() {
                burst.end(&app).await;
            }
            if !skipped_facets.contains(&MediaFacet::Movie)
                && !run_movie_smg_identity_backfill_phase(
                    &app,
                    &token,
                    &mut movie_smg_identity_backfill_schedule,
                )
                .await
            {
                return;
            }
            if blocked_facets.is_empty() {
                match pending_retry {
                    Some(retry_at) => services.waiting(ServiceKey::TitleHydration, Some(retry_at)),
                    None => services.idle(ServiceKey::TitleHydration, None),
                }
                if !worker
                    .wait_for_wake_or_timeout(
                        &app.runtime.catalog.title_hydration_wake,
                        TITLE_HYDRATION_IDLE_POLL_INTERVAL,
                    )
                    .await
                {
                    return;
                }
            } else {
                services.waiting(ServiceKey::TitleHydration, None);
                metrics::counter!("scryer_title_metadata_hydration_scan_owned_yields_total")
                    .increment(1);
                #[cfg(test)]
                app.runtime
                    .catalog
                    .title_hydration_scan_yields
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                debug!(
                    blocked_facets = ?active_scan_facet_labels(&blocked_facets),
                    "title hydration loop: yielding while library scan owns active facet"
                );
                if !worker
                    .wait_for_future_or_wake_or_timeout(
                        &app.runtime.catalog.title_hydration_wake,
                        app.runtime
                            .library
                            .library_scan_tracker
                            .wait_for_active_facets_change(&blocked_facets),
                        TITLE_HYDRATION_IDLE_POLL_INTERVAL,
                    )
                    .await
                {
                    return;
                }
            }
            continue;
        }

        let blocked_facets_before_dispatch = app
            .runtime
            .library
            .library_scan_tracker
            .active_facets()
            .await;
        if blocked_facets_before_dispatch != blocked_facets {
            metrics::counter!("scryer_title_metadata_hydration_scan_owned_rechecks_total")
                .increment(1);
            debug!(
                blocked_facets = ?active_scan_facet_labels(&blocked_facets),
                blocked_facets_before_dispatch =
                    ?active_scan_facet_labels(&blocked_facets_before_dispatch),
                "title hydration loop: active scan facets changed before dispatch"
            );
            continue;
        }

        let mut original_attempts = std::collections::HashMap::with_capacity(due_titles.len());
        let mut targets = Vec::with_capacity(due_titles.len());
        for due_title in due_titles {
            original_attempts.insert(
                due_title.title.id.clone(),
                DueAttempt {
                    attempt_count: due_title.attempt_count,
                    facet: due_title.title.facet.clone(),
                    title_created_at: due_title.title.created_at,
                },
            );
            let requested_movie_ref = movie_title_ref(&due_title.title);
            let hydratable = match crate::facet_definition(&due_title.title.facet).metadata_entity {
                crate::MetadataEntity::Movie => requested_movie_ref.is_some(),
                crate::MetadataEntity::Series => series_title_ref(&due_title.title).is_some(),
            };
            if !hydratable {
                warn!(
                    hydration_source = HydrationSource::BackgroundDue.as_str(),
                    facet = due_title.title.facet.as_str(),
                    title_id = %due_title.title.id,
                    title_name = %due_title.title.name,
                    "title hydration loop: clearing retry state because title has no supported external id"
                );
                if let Err(error) = app
                    .services
                    .catalog
                    .titles
                    .clear_title_metadata_hydration_retry_state(&due_title.title.id)
                    .await
                {
                    warn!(
                        hydration_source = HydrationSource::BackgroundDue.as_str(),
                        title_id = %due_title.title.id,
                        error = %error,
                        "title hydration loop: failed to clear retry state for title without a supported external id"
                    );
                }
                original_attempts.remove(&due_title.title.id);
                continue;
            }
            targets.push(HydrationTarget {
                title: due_title.title,
                requested_tvdb_id: None,
                requested_movie_ref,
                sync_wanted_after_completion: true,
                source: HydrationSource::BackgroundDue,
            });
        }

        if targets.is_empty() {
            if !skipped_facets.contains(&MediaFacet::Movie)
                && !run_movie_smg_identity_backfill_phase(
                    &app,
                    &token,
                    &mut movie_smg_identity_backfill_schedule,
                )
                .await
            {
                return;
            }
            continue;
        }

        debug!(
            hydration_source = HydrationSource::BackgroundDue.as_str(),
            count = targets.len(),
            "title hydration loop: processing batch"
        );

        for _ in 0..targets.len() {
            metrics::counter!("scryer_title_metadata_hydration_attempts_total").increment(1);
        }

        let title_ids = targets
            .iter()
            .map(|target| target.title.id.clone())
            .collect::<Vec<_>>();

        burst.begin_batch(&app).await;
        let batch = app.hydrate_titles_bulk(targets).await;
        match &batch {
            Ok(outcome) => {
                let failed = outcome
                    .failed_titles
                    .values()
                    .filter(|failure| failure.waiting().is_none())
                    .count();
                burst
                    .batch_done(outcome.hydrated_titles.len(), failed)
                    .await
            }
            Err(error) => {
                burst.batch_done(0, title_ids.len()).await;
                services.failing(ServiceKey::TitleHydration, &error.to_string(), None);
            }
        }
        match batch {
            Ok(outcome) => {
                for title_id in outcome.hydrated_titles.keys() {
                    metrics::counter!("scryer_title_metadata_hydration_success_total").increment(1);
                    original_attempts.remove(title_id);
                }

                for (title_id, reason) in outcome.failed_titles {
                    if let Some(waiting) = reason.waiting() {
                        metrics::counter!("scryer_title_metadata_hydration_waiting_total")
                            .increment(1);
                        if let Some(attempt) = original_attempts.remove(&title_id) {
                            schedule_waiting_title_hydration(&app, &title_id, &attempt, waiting)
                                .await;
                        }
                        continue;
                    }
                    metrics::counter!("scryer_title_metadata_hydration_failure_total").increment(1);
                    if let Some(attempt) = original_attempts.remove(&title_id) {
                        if crate::catalog_workflow::is_non_retryable_hydration_failure(&reason) {
                            clear_non_retryable_title_hydration(&app, &title_id, &reason).await;
                            continue;
                        }
                        if let Some(retry_at) = schedule_title_hydration_retry(
                            &app,
                            &title_id,
                            &attempt.facet,
                            attempt.attempt_count,
                        )
                        .await
                        {
                            burst.retry_scheduled(retry_at);
                        }
                    }
                }

                for title_id in original_attempts.keys() {
                    if let Err(error) = app
                        .services
                        .catalog
                        .titles
                        .mark_title_metadata_hydration_due_now(title_id)
                        .await
                    {
                        warn!(
                            hydration_source = HydrationSource::BackgroundDue.as_str(),
                            title_id = %title_id,
                            error = %error,
                            "title hydration loop: failed to keep unreported title due"
                        );
                    }
                }
            }
            Err(error) => {
                warn!(
                    hydration_source = HydrationSource::BackgroundDue.as_str(),
                    error = %error,
                    title_ids = ?title_ids,
                    "title hydration loop: batch failed"
                );
                let reason = error.to_string();
                let non_retryable = error.repository_kind()
                    == Some(crate::RepositoryErrorKind::TitleExternalIdConflict);
                for title_id in title_ids {
                    metrics::counter!("scryer_title_metadata_hydration_failure_total").increment(1);
                    if let Some(attempt) = original_attempts.get(&title_id) {
                        if non_retryable {
                            clear_non_retryable_title_hydration(&app, &title_id, &reason).await;
                            continue;
                        }
                        if let Some(retry_at) = schedule_title_hydration_retry(
                            &app,
                            &title_id,
                            &attempt.facet,
                            attempt.attempt_count,
                        )
                        .await
                        {
                            burst.retry_scheduled(retry_at);
                        }
                    }
                }
            }
        }
        if !skipped_facets.contains(&MediaFacet::Movie)
            && !run_movie_smg_identity_backfill_phase(
                &app,
                &token,
                &mut movie_smg_identity_backfill_schedule,
            )
            .await
        {
            return;
        }
    }
}

/// Stop retrying a title whose hydration failure is deterministic.
///
/// Replaying the identical write cannot change the outcome, so the retry state
/// is cleared after a single WARN instead of spending the full attempt budget.
async fn clear_non_retryable_title_hydration(app: &AppUseCase, title_id: &str, reason: &str) {
    metrics::counter!("scryer_title_metadata_hydration_terminal_failures_total").increment(1);
    warn!(
        hydration_source = HydrationSource::BackgroundDue.as_str(),
        title_id = %title_id,
        reason = %reason,
        "title hydration loop: deterministic failure, clearing retry state without retrying"
    );
    if let Err(error) = app
        .services
        .catalog
        .titles
        .clear_title_metadata_hydration_retry_state(title_id)
        .await
    {
        warn!(
            hydration_source = HydrationSource::BackgroundDue.as_str(),
            title_id = %title_id,
            error = %error,
            "title hydration loop: failed to clear non-retryable retry state"
        );
    }
}

/// What a due title brought into its batch, for scheduling its next attempt.
struct DueAttempt {
    attempt_count: i64,
    facet: MediaFacet,
    title_created_at: chrono::DateTime<chrono::Utc>,
}

/// Look at a title again once SMG may have its metadata. Waiting spends none of
/// the title's attempts, and does not hold the open burst.
async fn schedule_waiting_title_hydration(
    app: &AppUseCase,
    title_id: &str,
    attempt: &DueAttempt,
    reason: AnimeSeriesReason,
) {
    let now = app.runtime.environment.now();
    let next_attempt_at = now + gateway_wait(now, attempt.title_created_at, reason);
    if let Err(error) = app
        .services
        .catalog
        .titles
        .schedule_title_metadata_hydration_retry(
            title_id,
            &next_attempt_at.to_rfc3339(),
            attempt.attempt_count,
        )
        .await
    {
        warn!(
            hydration_source = HydrationSource::BackgroundDue.as_str(),
            facet = attempt.facet.as_str(),
            title_id = %title_id,
            next_attempt_at = %next_attempt_at,
            error = %error,
            "title hydration loop: failed to schedule a waiting title"
        );
    }
}

/// How long a waiting title is left alone. A series SMG is fetching is asked for
/// again after half the title's age, so a new one is picked up soon and an old
/// one costs few calls.
fn gateway_wait(
    now: chrono::DateTime<chrono::Utc>,
    title_created_at: chrono::DateTime<chrono::Utc>,
    reason: AnimeSeriesReason,
) -> chrono::Duration {
    match reason {
        AnimeSeriesReason::Pending => {
            ((now - title_created_at) / 2).clamp(GATEWAY_WAIT_MIN, GATEWAY_WAIT_MAX)
        }
        AnimeSeriesReason::AniDbRecordUnavailable
        | AnimeSeriesReason::CreateDisabled
        | AnimeSeriesReason::AniDbIdUnknown
        | AnimeSeriesReason::MalIdUnknown => GATEWAY_WAIT_LONG,
    }
}

async fn schedule_title_hydration_retry(
    app: &AppUseCase,
    title_id: &str,
    facet: &MediaFacet,
    previous_attempt_count: i64,
) -> Option<chrono::DateTime<chrono::Utc>> {
    let Some((next_attempt_at, next_attempt_count)) =
        next_title_hydration_retry(app.runtime.environment.now(), previous_attempt_count)
    else {
        metrics::counter!("scryer_title_metadata_hydration_terminal_failures_total").increment(1);
        warn!(
            hydration_source = HydrationSource::BackgroundDue.as_str(),
            facet = facet.as_str(),
            title_id = %title_id,
            max_attempts = TITLE_HYDRATION_MAX_ATTEMPTS,
            "title hydration loop: reached max retry attempts, clearing retry state"
        );
        if let Err(error) = app
            .services
            .catalog
            .titles
            .clear_title_metadata_hydration_retry_state(title_id)
            .await
        {
            warn!(
                hydration_source = HydrationSource::BackgroundDue.as_str(),
                facet = facet.as_str(),
                title_id = %title_id,
                error = %error,
                "title hydration loop: failed to clear terminal retry state"
            );
        }
        return None;
    };

    if let Err(error) = app
        .services
        .catalog
        .titles
        .schedule_title_metadata_hydration_retry(
            title_id,
            &next_attempt_at.to_rfc3339(),
            next_attempt_count,
        )
        .await
    {
        warn!(
            hydration_source = HydrationSource::BackgroundDue.as_str(),
            facet = facet.as_str(),
            title_id = %title_id,
            attempt_count = next_attempt_count,
            next_attempt_at = %next_attempt_at,
            error = %error,
            "title hydration loop: failed to schedule retry"
        );
        return None;
    }
    Some(next_attempt_at)
}

fn next_title_hydration_retry(
    now: chrono::DateTime<chrono::Utc>,
    previous_attempt_count: i64,
) -> Option<(chrono::DateTime<chrono::Utc>, i64)> {
    let next_attempt_count = previous_attempt_count.saturating_add(1);
    if next_attempt_count >= TITLE_HYDRATION_MAX_ATTEMPTS {
        return None;
    }

    let retry_delay = title_hydration_retry_delay(next_attempt_count);
    let next_attempt_at = now
        + chrono::Duration::from_std(retry_delay)
            .unwrap_or_else(|_| chrono::Duration::seconds(300));
    Some((next_attempt_at, next_attempt_count))
}

fn title_hydration_retry_delay(attempt_count: i64) -> Duration {
    let exponent = attempt_count.saturating_sub(1).clamp(0, 30) as u32;
    let multiplier = 1u32.checked_shl(exponent).unwrap_or(u32::MAX);
    let delay = TITLE_HYDRATION_RETRY_BASE.saturating_mul(multiplier);
    delay.min(TITLE_HYDRATION_RETRY_MAX)
}

#[cfg(all(test, unit_test_group = "5"))]
mod tests {
    use super::*;

    #[test]
    fn external_id_conflicts_are_not_retryable_without_matching_messages() {
        let failure =
            crate::catalog_workflow::HydrationFailure::from(crate::AppError::repository_failure(
                crate::RepositoryErrorKind::TitleExternalIdConflict,
                "translated database failure",
            ));
        assert!(crate::catalog_workflow::is_non_retryable_hydration_failure(
            &failure
        ));
        let unrelated =
            crate::catalog_workflow::HydrationFailure::from(crate::AppError::repository_failure(
                crate::RepositoryErrorKind::UniqueViolation,
                "title_external_ids words do not change the kind",
            ));
        assert!(!crate::catalog_workflow::is_non_retryable_hydration_failure(&unrelated));
        let text = crate::catalog_workflow::HydrationFailure::from(
            "UNIQUE constraint failed: title_external_ids".to_string(),
        );
        assert!(!crate::catalog_workflow::is_non_retryable_hydration_failure(&text));
    }

    #[test]
    fn a_series_the_gateway_is_filling_waits_and_an_unknown_id_is_final() {
        for reason in AnimeSeriesReason::ALL {
            let failure = crate::catalog_workflow::HydrationFailure::from(reason.refusal());
            assert_eq!(failure.anime_series, Some(*reason));
            assert_eq!(failure.waiting().is_some(), reason.is_waiting());
            assert_eq!(
                crate::catalog_workflow::is_non_retryable_hydration_failure(&failure),
                !reason.is_waiting()
            );
            let error = failure.into_app_error();
            assert_eq!(AnimeSeriesReason::of(&error), Some(*reason));
            assert_eq!(error.retry_delay().is_some(), reason.is_waiting());
        }
    }

    #[test]
    fn a_waiting_series_is_asked_for_less_often_as_it_ages() {
        let now = chrono::DateTime::from_timestamp(1_900_000_000, 0).expect("fixture instant");
        let pending =
            |age: chrono::Duration| gateway_wait(now, now - age, AnimeSeriesReason::Pending);
        assert_eq!(pending(chrono::Duration::zero()), GATEWAY_WAIT_MIN);
        assert_eq!(
            pending(chrono::Duration::hours(1)),
            chrono::Duration::minutes(30)
        );
        assert_eq!(pending(chrono::Duration::days(30)), GATEWAY_WAIT_MAX);
        assert_eq!(
            gateway_wait(now, now, AnimeSeriesReason::AniDbRecordUnavailable),
            GATEWAY_WAIT_LONG
        );
    }

    #[test]
    fn next_title_hydration_retry_stops_after_max_attempts() {
        let now = chrono::Utc::now();
        assert!(next_title_hydration_retry(now, TITLE_HYDRATION_MAX_ATTEMPTS - 1).is_none());
    }

    #[test]
    fn next_title_hydration_retry_uses_backoff_and_clamps_to_max() {
        let now = chrono::Utc::now();
        let (next_attempt_at, next_attempt_count) =
            next_title_hydration_retry(now, 10).expect("retry should still schedule");
        assert_eq!(next_attempt_count, 11);
        assert_eq!(
            next_attempt_at - now,
            chrono::Duration::from_std(TITLE_HYDRATION_RETRY_MAX)
                .expect("chrono duration should convert")
        );
    }

    #[test]
    fn a_burst_stays_open_across_the_backoff_of_its_retries() {
        let now = chrono::DateTime::from_timestamp(1_900_000_000, 0).expect("fixture instant");
        let mut burst = HydrationBurst {
            open: true,
            ..HydrationBurst::default()
        };
        assert_eq!(
            burst.pending_retry(now),
            None,
            "no retry, the burst can end"
        );

        let first = now + chrono::Duration::seconds(10);
        let later = now + chrono::Duration::seconds(40);
        burst.retry_scheduled(later);
        burst.retry_scheduled(first);
        assert_eq!(
            burst.pending_retry(now),
            Some(later),
            "the latest retry holds it"
        );
        assert_eq!(
            burst.pending_retry(later + TITLE_HYDRATION_RETRY_GRACE - chrono::Duration::seconds(1)),
            Some(later),
            "a retry the due read has not counted yet still joins the burst"
        );
        assert_eq!(
            burst.pending_retry(later + TITLE_HYDRATION_RETRY_GRACE),
            None,
            "past its last retry, an empty due list ends the burst"
        );

        let mut closed = HydrationBurst::default();
        closed.retry_scheduled(later);
        assert_eq!(
            closed.pending_retry(now),
            None,
            "no burst, nothing to hold open"
        );
    }
}
