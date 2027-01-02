//! Jobs a worker parked: a job whose pass kept failing in a way retrying
//! does not fix (the worker panicked, or its process died, on it several
//! times in a row). The worker stops working on it, keeps its scratch and
//! reports it; Scryer keeps the report until an administrator releases the
//! job or the worker is removed, and stops giving jobs to a worker that holds
//! more than [`DISPATCH_PARKED_JOB_LIMIT`] of them.
//!
//! Releasing a job marks its row released and tells the worker. A connected
//! worker is told at once; one that is not is told when its control stream
//! next opens, since every released row is pushed then. The row is deleted
//! once the worker no longer lists the job among its parked jobs, so a
//! release reaches a worker that was offline when it was made.

use chrono::{DateTime, Utc};
use tracing::{debug, info, warn};

use super::{TranscodeWorkerView, refusal};
use crate::{AppError, AppResult, AppUseCase, RefusalFact, User};

/// The most parked jobs a worker may hold and still be given jobs. With
/// more, [`worker_accepts_dispatch`] refuses it.
pub const DISPATCH_PARKED_JOB_LIMIT: usize = 3;
/// The page size of a parked-job list when none is asked for.
pub const DEFAULT_PARKED_JOB_PAGE: usize = 50;
/// The largest parked-job page.
pub const MAX_PARKED_JOB_PAGE: usize = 500;
/// The most rows read for one worker when its parked list is reconciled or
/// its releases are pushed. A worker parks at most 64 jobs; this bound only
/// keeps an accident from reading without end.
pub const MAX_PARKED_ROWS_READ: usize = 4096;
/// The most parked jobs a diagnostics bundle carries.
pub const MAX_DIAGNOSTICS_PARKED_JOBS: usize = 4096;
/// The longest error text kept for a parked job, in bytes. The link already
/// bounds it at 16 KiB.
pub const MAX_PARKED_ERROR_BYTES: usize = 16 * 1024;
/// The longest reason code kept.
const MAX_REASON_BYTES: usize = 64;

/// A parked job as the worker reported it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParkedJobReport {
    pub job_id: String,
    /// The run whose passes failed.
    pub run: u32,
    /// The worker's stable reason code, such as `WORKER_PANIC_LOOP`.
    pub reason: String,
    /// Failures in a row that parked it.
    pub strikes: u32,
    /// The last failure, for the operator.
    pub error: String,
    /// When the worker parked it.
    pub parked_at: DateTime<Utc>,
}

/// A parked job Scryer holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParkedJob {
    pub worker_id: String,
    pub job_id: String,
    pub run: u32,
    pub reason: String,
    pub strikes: u32,
    pub error: String,
    pub parked_at: DateTime<Utc>,
    /// When Scryer first stored this report.
    pub received_at: DateTime<Utc>,
}

/// What storing a report did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ParkStored {
    /// A new parked job, or a changed report, or one parked again after a
    /// release.
    Recorded,
    /// The same report again, already held.
    Unchanged,
}

/// One row of a worker's parked jobs, as reconciliation reads it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParkedJobState {
    pub job_id: String,
    pub released: bool,
}

/// What a reconciliation with the worker's own list came to.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParkedReconciliation {
    /// Released jobs the worker still lists: it is told again.
    pub release_again: Vec<String>,
    /// Jobs the worker lists that Scryer holds no report for; its report
    /// is still on the way.
    pub unreported: Vec<String>,
    /// Parked jobs Scryer holds for the worker, released ones not counted.
    pub parked: usize,
}

/// Released jobs the worker no longer lists, whose rows can go, and what the
/// reconciliation reports.
pub fn reconcile(
    rows: &[ParkedJobState],
    listed: &[String],
) -> (Vec<String>, ParkedReconciliation) {
    let listed_set: std::collections::HashSet<&str> = listed.iter().map(String::as_str).collect();
    let held: std::collections::HashSet<&str> =
        rows.iter().map(|row| row.job_id.as_str()).collect();
    let mut gone = Vec::new();
    let mut outcome = ParkedReconciliation::default();
    for row in rows {
        match (row.released, listed_set.contains(row.job_id.as_str())) {
            (true, true) => outcome.release_again.push(row.job_id.clone()),
            (true, false) => gone.push(row.job_id.clone()),
            (false, _) => outcome.parked += 1,
        }
    }
    outcome.unreported = listed
        .iter()
        .filter(|job| !held.contains(job.as_str()))
        .cloned()
        .collect();
    (gone, outcome)
}

/// Whether a worker holding `parked_jobs` parked jobs may be given jobs. It
/// may not once it holds more than [`DISPATCH_PARKED_JOB_LIMIT`]; the
/// refusal carries [`refusal::WorkerReason::TooManyParkedJobs`] with the count and the
/// limit as facts. A dispatcher asks this together with
/// [`TranscodeWorkerView::takes_jobs`], which covers the worker's version and
/// ffmpeg.
pub fn worker_accepts_dispatch(parked_jobs: usize) -> AppResult<()> {
    if parked_jobs <= DISPATCH_PARKED_JOB_LIMIT {
        return Ok(());
    }
    Err(AppError::validation_refused_with_facts(
        refusal::WorkerReason::TooManyParkedJobs,
        format!(
            "The transcode worker holds {parked_jobs} parked jobs; it is given no jobs while it holds more than {DISPATCH_PARKED_JOB_LIMIT}."
        ),
        vec![
            RefusalFact::new(refusal::PARKED_JOBS_FACT, parked_jobs.to_string()),
            RefusalFact::new(
                refusal::MAX_PARKED_JOBS_FACT,
                DISPATCH_PARKED_JOB_LIMIT.to_string(),
            ),
        ],
    ))
}

/// The reason code [`worker_accepts_dispatch`] refuses with, if it does.
pub fn dispatch_refusal_reason(parked_jobs: usize) -> Option<refusal::WorkerReason> {
    match worker_accepts_dispatch(parked_jobs) {
        Ok(()) => None,
        Err(error) => refusal::WorkerReason::of(&error),
    }
}

/// `text` cut to at most `max` bytes at a character boundary, without
/// control characters other than line breaks and tabs.
fn bounded_text(text: &str, max: usize) -> String {
    let cleaned: String = text
        .chars()
        .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
        .collect();
    if cleaned.len() <= max {
        return cleaned;
    }
    let mut end = max;
    while !cleaned.is_char_boundary(end) {
        end -= 1;
    }
    cleaned[..end].to_string()
}

fn not_parked(worker_id: &str, job_id: &str) -> AppError {
    AppError::not_found_reason(
        refusal::WorkerReason::ParkedJobNotFound,
        format!("transcode worker {worker_id} holds no parked job {job_id}"),
    )
}

impl AppUseCase {
    fn transcode_worker_parked_gauge(&self, worker_id: &str, parked: usize) {
        super::metrics::set_parked_jobs(worker_id, parked);
    }

    async fn transcode_worker_parked_count(&self, worker_id: &str) -> AppResult<usize> {
        self.services
            .config
            .transcode_workers
            .parked_job_count(worker_id)
            .await
    }

    /// Store a parked job the worker reported. Called by the link; the
    /// worker is identified by the link. The same report sent again changes
    /// nothing.
    pub async fn record_transcode_worker_park(
        &self,
        worker_id: &str,
        worker_name: &str,
        report: ParkedJobReport,
    ) -> AppResult<()> {
        super::metrics::count_park_report(worker_id);
        let job = ParkedJob {
            worker_id: worker_id.to_string(),
            job_id: report.job_id,
            run: report.run,
            reason: bounded_text(&report.reason, MAX_REASON_BYTES),
            strikes: report.strikes,
            error: bounded_text(&report.error, MAX_PARKED_ERROR_BYTES),
            parked_at: report.parked_at,
            received_at: Utc::now(),
        };
        let stored = self
            .services
            .config
            .transcode_workers
            .record_parked_job(job.clone())
            .await?;
        match stored {
            ParkStored::Recorded => {
                warn!(
                    worker_id = %worker_id,
                    worker_name = ?worker_name,
                    job_id = %job.job_id,
                    run = job.run,
                    reason = %job.reason,
                    strikes = job.strikes,
                    error = ?job.error,
                    "a transcode worker parked a job it could not get through by retrying; it waits for an administrator to release it"
                );
                let parked = self.transcode_worker_parked_count(worker_id).await?;
                self.transcode_worker_parked_gauge(worker_id, parked);
                self.transcode_queue().note_workers_changed();
                if let Err(refused) = worker_accepts_dispatch(parked) {
                    warn!(
                        worker_id = %worker_id,
                        worker_name = ?worker_name,
                        parked,
                        reason = refused.validation_reason().unwrap_or_default(),
                        "a transcode worker holds too many parked jobs and is given no more jobs"
                    );
                }
            }
            ParkStored::Unchanged => {
                debug!(worker_id = %worker_id, job_id = %job.job_id, "a transcode worker reported a parked job again");
            }
        }
        Ok(())
    }

    /// Compare the parked jobs the worker lists with the ones Scryer holds.
    /// Rows of released jobs the worker no longer lists are deleted; the
    /// released jobs it still lists are returned, to be pushed again. Called
    /// by the link when the worker's list changes, not on every heartbeat.
    pub async fn reconcile_transcode_worker_parked_jobs(
        &self,
        worker_id: &str,
        listed: &[String],
    ) -> AppResult<Vec<String>> {
        let rows = self
            .services
            .config
            .transcode_workers
            .parked_job_states(worker_id, MAX_PARKED_ROWS_READ)
            .await?;
        let (gone, outcome) = reconcile(&rows, listed);
        if !gone.is_empty() {
            self.services
                .config
                .transcode_workers
                .delete_released_parked_jobs(worker_id, &gone)
                .await?;
        }
        if !outcome.unreported.is_empty() {
            debug!(
                worker_id = %worker_id,
                jobs = ?outcome.unreported,
                "a transcode worker lists parked jobs whose reports have not arrived"
            );
        }
        self.transcode_worker_parked_gauge(worker_id, outcome.parked);
        Ok(outcome.release_again)
    }

    /// The jobs released for this worker that it has not yet let go of, to
    /// push when its control stream opens.
    pub async fn released_transcode_worker_parked_jobs(
        &self,
        worker_id: &str,
    ) -> AppResult<Vec<String>> {
        Ok(self
            .services
            .config
            .transcode_workers
            .parked_job_states(worker_id, MAX_PARKED_ROWS_READ)
            .await?
            .into_iter()
            .filter(|row| row.released)
            .map(|row| row.job_id)
            .collect())
    }

    /// One page of a worker's parked jobs, newest first. Released jobs are
    /// not listed.
    pub async fn list_transcode_worker_parked_jobs(
        &self,
        actor: &User,
        worker_id: &str,
        limit: Option<usize>,
        offset: usize,
    ) -> AppResult<Vec<ParkedJob>> {
        self.require_transcode_worker_admin(actor).await?;
        self.transcode_worker(worker_id).await?;
        let limit = limit
            .unwrap_or(DEFAULT_PARKED_JOB_PAGE)
            .clamp(1, MAX_PARKED_JOB_PAGE);
        self.services
            .config
            .transcode_workers
            .list_parked_jobs(worker_id, limit, offset)
            .await
    }

    /// What each listed job transcodes, by job id, in three reads whatever
    /// the number of jobs. A job that no longer exists, or whose title is
    /// gone, is left out.
    pub async fn transcode_job_subjects(
        &self,
        actor: &User,
        job_ids: &[String],
    ) -> AppResult<std::collections::HashMap<String, crate::transcoding::jobs::TranscodeJobSubject>>
    {
        use std::collections::{BTreeSet, HashMap};
        self.require_transcode_worker_admin(actor).await?;
        if job_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let ids = self
            .services
            .config
            .transcode_jobs
            .subjects(job_ids)
            .await?;
        let title_ids: Vec<String> = ids
            .iter()
            .map(|subject| subject.title_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let episode_ids: Vec<String> = ids
            .iter()
            .filter_map(|subject| subject.episode_id.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let names: HashMap<String, String> = self
            .services
            .catalog
            .titles
            .get_by_ids_with_projection(
                &title_ids,
                crate::TitleListProjection {
                    include_external_ids: false,
                    include_canonical_tags: false,
                    row: SUBJECT_TITLE_ROW,
                },
            )
            .await?
            .into_iter()
            .map(|title| (title.id, title.name))
            .collect();
        let episodes: HashMap<String, (Option<String>, Option<String>)> = if episode_ids.is_empty()
        {
            HashMap::new()
        } else {
            self.services
                .catalog
                .shows
                .get_episodes_by_ids(&episode_ids)
                .await?
                .into_iter()
                .map(|episode| (episode.id, (episode.season_number, episode.episode_number)))
                .collect()
        };
        Ok(ids
            .into_iter()
            .filter_map(|subject| {
                let title_name = names.get(&subject.title_id)?.clone();
                let (season_number, episode_number) = subject
                    .episode_id
                    .as_ref()
                    .and_then(|id| episodes.get(id).cloned())
                    .unwrap_or((None, None));
                Some((
                    subject.job_id,
                    crate::transcoding::jobs::TranscodeJobSubject {
                        title_name,
                        season_number,
                        episode_number,
                    },
                ))
            })
            .collect())
    }

    /// Release a parked job: it stops counting against the worker, and the
    /// worker forgets its strikes and may take it again. A connected worker
    /// is told now; one that is not is told when it next connects.
    pub async fn release_transcode_worker_parked_job(
        &self,
        actor: &User,
        worker_id: &str,
        job_id: &str,
    ) -> AppResult<TranscodeWorkerView> {
        self.require_transcode_worker_admin(actor).await?;
        self.ensure_transcoding_allowed()?;
        self.transcode_worker(worker_id).await?;
        let released = self
            .services
            .config
            .transcode_workers
            .release_parked_job(worker_id, job_id, Utc::now())
            .await?;
        if !released {
            return Err(not_parked(worker_id, job_id));
        }
        self.transcode_queue().note_workers_changed();
        let told = self
            .services
            .config
            .transcode_worker_connections
            .release_parked(worker_id, job_id);
        info!(
            worker_id = %worker_id,
            job_id = %job_id,
            told_now = told,
            "released a transcode worker's parked job"
        );
        self.transcode_worker_view(worker_id).await
    }

    /// Whether the worker may be given jobs as far as its parked jobs go;
    /// see [`worker_accepts_dispatch`]. The contract a dispatcher calls.
    pub async fn transcode_worker_accepts_dispatch(&self, worker_id: &str) -> AppResult<()> {
        worker_accepts_dispatch(self.transcode_worker_parked_count(worker_id).await?)
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests;

/// The one title value a job's subject shows: its name.
const SUBJECT_TITLE_ROW: crate::TitleRowProjection = crate::TitleRowProjection {
    name: true,
    slug: false,
    monitored: false,
    tags: false,
    root_folder_id: false,
    created_by: false,
    created_at: false,
    year: false,
    overview: false,
    poster: false,
    background: false,
    sort_title: false,
    catalog_sort_key: false,
    imdb_id: false,
    runtime_minutes: false,
    popularity: false,
    content_status: false,
    language: false,
    first_aired: false,
    network: false,
    studio: false,
    country: false,
    aliases: false,
    tagged_aliases: false,
    metadata_language: false,
    metadata_fetched_at: false,
    min_availability: false,
    digital_release_date: false,
    movie_release_dates: false,
    folder_path: false,
};
