//! Text subtitles made by OCR without being asked.
//!
//! A missing row OCR serves is in one of two lanes. Files just imported,
//! analysed or upgraded are `immediate`: a worker woken by the missing list
//! makes their subtitles at once. Every other file OCR serves is `backlog`:
//! the nightly job works through those within its run length. Both lanes,
//! and the manual action, run one generation at a time through the same
//! permit. A failure marks the row `failed` with its reason; providers are
//! then searched for it as for any other file, and OCR tries it again only
//! when the file is analysed again.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use serde::Serialize;
use tokio_util::sync::CancellationToken;

use super::missing::{SubtitleMissingRow, SubtitleOcrState};
use crate::{
    AppResult, AppUseCase, DomainEventActor, JobKey, JobRunRegistration, JobTriggerSource,
};

/// Rows one read of a lane takes.
const OCR_ROW_PAGE: usize = 50;

/// What OCR did for one missing row.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OcrRowOutcome {
    /// The languages made.
    pub(crate) made: Vec<String>,
    /// The reason of the first failure, when one failed.
    pub(crate) failure: Option<crate::reason_codes::StoredReason<crate::SubtitleReason>>,
}

/// The generators found without a resource they need, by plugin and language,
/// during one pass of a lane.
///
/// Such a resource is missing for every file, and asking again fetches it
/// again. The files after the first are not tried and keep waiting. Dropped
/// with the pass, so the next one asks again. Holds at most one entry per
/// installed generator and language OCR is asked for.
#[derive(Debug, Default)]
pub(crate) struct UnavailableGenerators(HashSet<(String, String)>);

/// What one nightly OCR run did.
#[derive(Clone, Debug, Default, Serialize)]
pub struct OcrBacklogSummary {
    /// Subtitles made.
    pub made: usize,
    /// Files OCR could not make a subtitle for.
    pub failed: usize,
    /// Files still waiting for OCR when the run ended.
    pub left: i64,
    /// Why the run ended early, when it did.
    #[serde(skip)]
    pub outcome: Option<crate::SubtitleReason>,
}

impl OcrBacklogSummary {
    pub fn text(&self) -> String {
        format!(
            "Made {} subtitle(s); {} file(s) failed; {} file(s) still waiting",
            self.made, self.failed, self.left
        )
    }
}

impl AppUseCase {
    /// Whether automatic OCR can run: it is turned on and a generator is
    /// installed.
    pub(crate) async fn subtitle_ocr_ready(&self) -> AppResult<bool> {
        Ok(self.subtitle_ocr_enabled().await? && !self.image_generators().is_empty())
    }

    /// Whether the Generate action is offered: OCR is turned on and a
    /// generator is installed. Says nothing about any one file.
    pub async fn subtitle_generation_available(&self) -> AppResult<bool> {
        self.subtitle_ocr_ready().await
    }

    /// Whether a scheduled visit of the nightly job has anything to do: OCR
    /// is on, a generator is installed, and files wait. A failed read says
    /// yes, so the run records the failure.
    pub(crate) async fn subtitle_ocr_backlog_tick_has_work(&self) -> bool {
        match self.subtitle_ocr_ready().await {
            Ok(false) => false,
            Ok(true) => self
                .services
                .workflow
                .subtitle_wanted
                .count_subtitle_missing_by_ocr_state(SubtitleOcrState::Backlog)
                .await
                .map_or(true, |waiting| waiting > 0),
            Err(_) => true,
        }
    }

    /// Makes the subtitles OCR serves for one missing row, one language at a
    /// time under the generation permit, then works out the file's row
    /// again. A failure leaves the row `failed` with its reason. A language
    /// whose generator is `unavailable` is left waiting.
    pub(crate) async fn work_subtitle_ocr_row(
        &self,
        row: &SubtitleMissingRow,
        unavailable: &mut UnavailableGenerators,
    ) -> AppResult<OcrRowOutcome> {
        let mut outcome = OcrRowOutcome::default();
        let file = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&row.media_file_id)
            .await?;
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(&row.title_id)
            .await?;
        let (Some(file), Some(title)) = (file, title) else {
            // The file or title went: working the row out again drops it.
            self.recompute_subtitle_missing_for_file(&row.title_id, &row.media_file_id)
                .await?;
            return Ok(outcome);
        };
        let generators = self.image_generators();
        let wanted = row
            .missing
            .iter()
            .filter(|pref| super::generation::ocr_source_for(&file, pref).is_some())
            .collect::<Vec<_>>();
        // The file read by id carries no episode: take it from its links,
        // once for every language of the row.
        let file = match wanted.is_empty() {
            true => file,
            false => {
                let mut file = file;
                file.episode_id =
                    super::orchestration::subtitle_episode_id(self, &file, None).await?;
                file
            }
        };
        let mut left_waiting = false;
        for pref in wanted {
            let asked = super::generation::ocr_generator_for(&generators, &file, pref)
                .map(|(generator, language)| (generator.provider_type.clone(), language));
            let result = match &asked {
                Some(asked) if unavailable.0.contains(asked) => {
                    left_waiting = true;
                    continue;
                }
                Some(_) => {
                    let _permit = self.subtitle_generation_permit().await?;
                    self.generate_ocr_subtitle(&file, &title, pref).await
                }
                None => Err(crate::AppError::validation_refused(
                    crate::SubtitleReason::GenerateGeneratorUnavailable,
                    format!("no installed plugin makes {} subtitles", pref.code),
                )),
            };
            match result {
                Ok(record) => outcome.made.push(record.language),
                Err(error) => {
                    let reason = super::generation::generation_failure_reason(&error);
                    tracing::warn!(
                        media_file_id = %row.media_file_id,
                        language = %pref.code,
                        reason = reason.code(),
                        %error,
                        "automatic subtitle OCR failed"
                    );
                    if reason == crate::SubtitleReason::GenerateResourceUnavailable.into() {
                        unavailable.0.extend(asked);
                    }
                    outcome.failure.get_or_insert(reason);
                }
            }
        }
        let repo = &self.services.workflow.subtitle_wanted;
        if let Some(reason) = &outcome.failure {
            repo.set_subtitle_missing_ocr_state(
                &row.media_file_id,
                Some(SubtitleOcrState::Failed),
                Some(reason.code()),
            )
            .await?;
        }
        self.recompute_subtitle_missing_for_file(&row.title_id, &row.media_file_id)
            .await?;
        if outcome.failure.is_none() && !left_waiting {
            // Every language OCR served was made, so the row is gone or no
            // longer OCR's. One that still waits made something that does not
            // count as the wanted subtitle: it fails rather than being tried
            // again on every pass.
            let still_waiting = repo
                .list_subtitle_missing_for_files(std::slice::from_ref(&row.media_file_id))
                .await?
                .into_iter()
                .any(|stored| {
                    stored
                        .ocr_state
                        .is_some_and(SubtitleOcrState::waits_for_ocr)
                });
            if still_waiting {
                outcome.failure = Some(crate::SubtitleReason::GenerateFailed.into());
                repo.set_subtitle_missing_ocr_state(
                    &row.media_file_id,
                    Some(SubtitleOcrState::Failed),
                    Some(crate::SubtitleReason::GenerateFailed.code()),
                )
                .await?;
            }
        }
        Ok(outcome)
    }

    /// Whether every language OCR serves for this row needs a generator found
    /// unavailable in this pass. Such a row is left as it is, with nothing
    /// written and no run recorded.
    async fn ocr_row_waits_for_next_pass(
        &self,
        row: &SubtitleMissingRow,
        generators: &[crate::ImageSubtitleGenerator],
        unavailable: &UnavailableGenerators,
    ) -> AppResult<bool> {
        if unavailable.0.is_empty() {
            return Ok(false);
        }
        let Some(file) = self
            .services
            .library
            .media_files
            .get_media_file_by_id(&row.media_file_id)
            .await?
        else {
            return Ok(false);
        };
        let mut served = row
            .missing
            .iter()
            .filter(|pref| super::generation::ocr_source_for(&file, pref).is_some())
            .peekable();
        Ok(served.peek().is_some()
            && served.all(|pref| {
                super::generation::ocr_generator_for(generators, &file, pref).is_some_and(
                    |(generator, language)| {
                        unavailable
                            .0
                            .contains(&(generator.provider_type.clone(), language))
                    },
                )
            }))
    }

    /// Settles a row none of whose missing languages any installed generator
    /// reads: it is marked `failed` so providers are searched for it, with no
    /// run recorded, since nothing was tried. Returns whether it did.
    async fn settle_unserved_ocr_row(
        &self,
        row: &SubtitleMissingRow,
        generators: &[crate::ImageSubtitleGenerator],
    ) -> AppResult<bool> {
        let served = row.missing.iter().any(|pref| {
            crate::subtitles::normalize_subtitle_language_code(&pref.code).is_some_and(|language| {
                generators.iter().any(|generator| {
                    generator.languages.is_empty()
                        || generator
                            .languages
                            .iter()
                            .any(|code| code.eq_ignore_ascii_case(&language))
                })
            })
        });
        if served {
            return Ok(false);
        }
        self.services
            .workflow
            .subtitle_wanted
            .set_subtitle_missing_ocr_state(
                &row.media_file_id,
                Some(SubtitleOcrState::Failed),
                Some(crate::SubtitleReason::GenerateGeneratorUnavailable.code()),
            )
            .await?;
        Ok(true)
    }

    /// One pass of the immediate lane: every `immediate` row, in file order,
    /// each recorded as its own run. Returns the subtitles made. A pass with
    /// OCR off, no generator, or no rows writes nothing.
    #[doc(hidden)]
    pub async fn run_subtitle_ocr_immediate_pass(
        &self,
        token: &CancellationToken,
    ) -> AppResult<usize> {
        if !self.subtitle_ocr_ready().await? {
            return Ok(0);
        }
        let skip_facets = self.disabled_facet_names().await?;
        let repo = self.services.workflow.subtitle_wanted.clone();
        let generators = self.image_generators();
        let mut unavailable = UnavailableGenerators::default();
        let mut after: Option<String> = None;
        let mut made = 0;
        loop {
            let rows = repo
                .list_subtitle_missing_by_ocr_state(
                    SubtitleOcrState::Immediate,
                    &skip_facets,
                    after.as_deref(),
                    OCR_ROW_PAGE,
                )
                .await?;
            for row in &rows {
                if token.is_cancelled() {
                    return Ok(made);
                }
                if self.settle_unserved_ocr_row(row, &generators).await?
                    || self
                        .ocr_row_waits_for_next_pass(row, &generators, &unavailable)
                        .await?
                {
                    continue;
                }
                made += self.work_immediate_ocr_row(row, &mut unavailable).await;
            }
            match rows.last() {
                Some(last) if rows.len() == OCR_ROW_PAGE => {
                    after = Some(last.media_file_id.clone());
                }
                _ => return Ok(made),
            }
        }
    }

    /// One immediate row, recorded as a run of its own.
    async fn work_immediate_ocr_row(
        &self,
        row: &SubtitleMissingRow,
        unavailable: &mut UnavailableGenerators,
    ) -> usize {
        let kind = "subtitle_generation";
        let event_actor = DomainEventActor::system();
        let handle = match self
            .register_job_run(
                JobRunRegistration::new(
                    JobKey::SubtitleSearch,
                    JobTriggerSource::SystemInternal,
                    event_actor.clone(),
                )
                .operation_type(
                    super::run_scope::SubtitleRunScope::Generation {
                        library_id: row.library_id.clone(),
                        media_file_id: row.media_file_id.clone(),
                    }
                    .to_stored(),
                )
                .summary_json(Some(
                    serde_json::json!({"kind": kind, "media_file_id": row.media_file_id})
                        .to_string(),
                )),
            )
            .await
        {
            Ok(handle) => handle,
            Err(error) => {
                tracing::warn!(%error, "failed to record automatic subtitle OCR");
                return 0;
            }
        };
        let run = handle.record().clone();
        let result = self.work_subtitle_ocr_row(row, unavailable).await;
        handle.release();
        let made = result.as_ref().map_or(0, |outcome| outcome.made.len());
        let recorded = match result {
            Ok(outcome) if outcome.failure.is_none() => {
                let summary = serde_json::json!({
                    "kind": kind, "media_file_id": row.media_file_id,
                    "languages": outcome.made,
                });
                self.finish_job_run(
                    run,
                    event_actor,
                    Some(format!("Subtitles made by OCR: {}", outcome.made.len())),
                    Some(summary.to_string()),
                    None,
                    None,
                )
                .await
            }
            Ok(outcome) => {
                let mut run = run;
                run.activity.outcome_reason = outcome.failure.as_ref().map(ToString::to_string);
                self.fail_job_run(
                    run,
                    event_actor,
                    format!(
                        "Subtitle OCR failed: {}",
                        outcome
                            .failure
                            .as_ref()
                            .map_or(crate::SubtitleReason::GenerateFailed.code(), |reason| {
                                reason.code()
                            })
                    ),
                )
                .await
            }
            Err(error) => {
                let mut run = run;
                run.activity.outcome_reason =
                    Some(crate::SubtitleReason::GenerateFailed.code().to_string());
                self.fail_job_run(run, event_actor, format!("Subtitle OCR failed: {error}"))
                    .await
            }
        };
        if let Err(error) = recorded {
            tracing::warn!(%error, "failed to record the end of automatic subtitle OCR");
        }
        made
    }

    /// The nightly job: `backlog` rows in file order, one at a time, until
    /// the run length ends or the run is cancelled.
    pub(crate) async fn run_subtitle_ocr_backlog(
        &self,
        token: &CancellationToken,
    ) -> AppResult<OcrBacklogSummary> {
        let hours = self.subtitle_ocr_backlog_hours().await?;
        let started = self.runtime.environment.now();
        let deadline = started + chrono::Duration::hours(i64::from(hours));
        let app = self.clone();
        self.run_subtitle_ocr_backlog_until(token, deadline, &move || app.runtime.environment.now())
            .await
    }

    /// [`Self::run_subtitle_ocr_backlog`] with its clock given.
    #[doc(hidden)]
    pub async fn run_subtitle_ocr_backlog_until(
        &self,
        token: &CancellationToken,
        deadline: DateTime<Utc>,
        now: &(dyn Fn() -> DateTime<Utc> + Send + Sync),
    ) -> AppResult<OcrBacklogSummary> {
        let mut summary = OcrBacklogSummary::default();
        let repo = self.services.workflow.subtitle_wanted.clone();
        if !self.subtitle_ocr_ready().await? {
            summary.left = repo
                .count_subtitle_missing_by_ocr_state(SubtitleOcrState::Backlog)
                .await?;
            return Ok(summary);
        }
        let skip_facets = self.disabled_facet_names().await?;
        let generators = self.image_generators();
        let mut unavailable = UnavailableGenerators::default();
        let mut after: Option<String> = None;
        'pages: loop {
            let rows = repo
                .list_subtitle_missing_by_ocr_state(
                    SubtitleOcrState::Backlog,
                    &skip_facets,
                    after.as_deref(),
                    OCR_ROW_PAGE,
                )
                .await?;
            for row in &rows {
                if token.is_cancelled() {
                    break 'pages;
                }
                if now() >= deadline {
                    summary.outcome = Some(crate::SubtitleReason::OcrBacklogWindowEnded);
                    break 'pages;
                }
                if self.settle_unserved_ocr_row(row, &generators).await?
                    || self
                        .ocr_row_waits_for_next_pass(row, &generators, &unavailable)
                        .await?
                {
                    continue;
                }
                match self.work_subtitle_ocr_row(row, &mut unavailable).await {
                    Ok(outcome) => {
                        summary.made += outcome.made.len();
                        if outcome.failure.is_some() {
                            summary.failed += 1;
                        }
                    }
                    Err(error) => {
                        tracing::warn!(media_file_id = %row.media_file_id, %error, "nightly subtitle OCR failed");
                        summary.failed += 1;
                    }
                }
            }
            match rows.last() {
                Some(last) if rows.len() == OCR_ROW_PAGE => {
                    after = Some(last.media_file_id.clone());
                }
                _ => break,
            }
        }
        summary.left = repo
            .count_subtitle_missing_by_ocr_state(SubtitleOcrState::Backlog)
            .await?;
        if summary.outcome.is_none() && summary.failed > 0 {
            summary.outcome = Some(crate::SubtitleReason::OcrBacklogFilesFailed);
        }
        Ok(summary)
    }

    /// The facets turned off for the instance, as rows store them.
    async fn disabled_facet_names(&self) -> AppResult<Vec<String>> {
        Ok(self
            .disabled_facets()
            .await?
            .into_iter()
            .map(|facet| facet.as_str().to_string())
            .collect())
    }
}

/// The immediate lane: one pass at start, then one each time a row OCR is
/// to serve now is written, or the installed generators change while there is
/// one. Nothing else wakes it.
pub async fn start_subtitle_ocr_worker(app: AppUseCase, token: CancellationToken) {
    let wake = app.runtime.plugins.subtitle_ocr_wake.clone();
    loop {
        if let Err(error) = app.run_subtitle_ocr_immediate_pass(&token).await {
            tracing::warn!(%error, "automatic subtitle OCR pass failed");
        }
        tokio::select! {
            _ = token.cancelled() => return,
            _ = wake.notified() => {}
        }
    }
}

/// When the nightly OCR next starts: today at `time_local` when that is
/// still ahead, else tomorrow.
pub(crate) fn compute_next_subtitle_ocr_run_at(
    time_local: &str,
    now_utc: DateTime<Utc>,
) -> AppResult<DateTime<Utc>> {
    use crate::scripts::schedule::{parse_local_time_of_day, resolve_local_scheduled_time};
    let (hour, minute) = parse_local_time_of_day(time_local)
        .map_err(crate::scripts::schedule::ScheduleError::into_app_error)?;
    let now_local = now_utc.with_timezone(&chrono::Local);
    let mut day = now_local.date_naive();
    for _ in 0..3 {
        if let Some(run) = resolve_local_scheduled_time(day, hour, minute)
            && run >= now_local
        {
            return Ok(run.with_timezone(&Utc));
        }
        day = day.succ_opt().unwrap_or(day);
    }
    Err(crate::AppError::validation_refused(
        crate::SettingsReason::SubtitleOcrBacklogTimeInvalid,
        format!("the OCR start time {time_local} cannot be resolved"),
    ))
}

/// When the nightly OCR is next due, or `None` while OCR is off.
async fn schedule_subtitle_ocr_job(app: &AppUseCase) -> Option<DateTime<Utc>> {
    let next = async {
        if !app.subtitle_ocr_enabled().await? {
            return Ok(None);
        }
        let time = app.subtitle_ocr_backlog_time().await?;
        compute_next_subtitle_ocr_run_at(&time, Utc::now()).map(Some)
    }
    .await;
    match next {
        Ok(Some(next)) => {
            app.advertise_job_next_run_at(JobKey::SubtitleOcrBacklog, next)
                .await;
            Some(next)
        }
        Ok(None) => {
            app.clear_job_next_run_at(JobKey::SubtitleOcrBacklog).await;
            None
        }
        Err(error) => {
            tracing::warn!(%error, "failed to schedule the nightly subtitle OCR");
            app.clear_job_next_run_at(JobKey::SubtitleOcrBacklog).await;
            None
        }
    }
}

fn should_reload_subtitle_ocr_scheduler(
    changed: Result<Vec<String>, tokio::sync::broadcast::error::RecvError>,
) -> bool {
    use crate::settings::runtime::{SUBTITLES_OCR_BACKLOG_TIME_KEY, SUBTITLES_OCR_ENABLED_KEY};
    match changed {
        Ok(keys) => keys
            .iter()
            .any(|key| key == SUBTITLES_OCR_ENABLED_KEY || key == SUBTITLES_OCR_BACKLOG_TIME_KEY),
        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => true,
        Err(tokio::sync::broadcast::error::RecvError::Closed) => false,
    }
}

/// Starts the nightly OCR at its start time each day while OCR is on.
pub async fn start_subtitle_ocr_backlog_scheduler(app: AppUseCase, token: CancellationToken) {
    let key = crate::ServiceKey::SubtitleOcrSchedule;
    let mut settings_changed = app.runtime.events.settings_changed_broadcast.subscribe();
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(key);
    let mut next_run_at = schedule_subtitle_ocr_job(&app).await;
    services.set_next_wake(key, next_run_at);
    let mut settings_open = true;
    loop {
        let delay = next_run_at.map(|when| {
            when.signed_duration_since(Utc::now())
                .to_std()
                .unwrap_or_default()
        });
        tokio::select! {
            _ = token.cancelled() => {
                app.clear_job_next_run_at(JobKey::SubtitleOcrBacklog).await;
                return;
            }
            changed = async {
                if settings_open {
                    settings_changed.recv().await
                } else {
                    std::future::pending().await
                }
            } => {
                if matches!(changed, Err(tokio::sync::broadcast::error::RecvError::Closed)) {
                    // No more setting changes can arrive; keep the schedule.
                    settings_open = false;
                    continue;
                }
                if !should_reload_subtitle_ocr_scheduler(changed) {
                    continue;
                }
                next_run_at = schedule_subtitle_ocr_job(&app).await;
                services.set_next_wake(key, next_run_at);
            }
            _ = async {
                match delay {
                    Some(delay) => tokio::time::sleep(delay).await,
                    None => std::future::pending().await,
                }
            } => {
                services.busy(key);
                match app
                    .run_scheduled_job_now(JobKey::SubtitleOcrBacklog, JobTriggerSource::ScheduledDaily)
                    .await
                {
                    Ok(()) => services.finished(key, None),
                    Err(error) => {
                        tracing::warn!(%error, "nightly subtitle OCR failed");
                        services.failing(key, &error.to_string(), None);
                    }
                }
                next_run_at = schedule_subtitle_ocr_job(&app).await;
                services.set_next_wake(key, next_run_at);
            }
        }
    }
}
