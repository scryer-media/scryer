//! Runs a job loses, and the deaths of Scryer under the parts of a job it
//! runs itself.
//!
//! A run lost to its SSH host, Scryer's own ffmpeg, or a worker that stayed
//! away too long counts toward [`LOST_RUN_LIMIT`] losses in a row; the next
//! run waits a doubling time after each. A run that kept new finished
//! segments starts the count over. Past the limit the job fails with
//! [`refusal::RUNS_KEPT_BEING_LOST`].
//!
//! A running job whose worker has been away for [`WORKER_AWAY_LIMIT`] goes
//! back to the queue for another worker. The old worker is told to drop it
//! when it returns, and what it sends then is refused: its run and worker
//! no longer match the job's.
//!
//! Scryer may die [`SCRYER_DEATHS_ALLOWED`] times under one part of a job;
//! the next death under that part fails the job with
//! [`refusal::DIED_WITH_SCRYER`].

use std::collections::HashMap;
use std::time::Duration as StdDuration;

use chrono::{DateTime, Utc};

use super::super::{
    TranscodeJob, TranscodeJobState, TranscodeLostRuns, TranscodePhaseDeaths, refusal,
};
use super::{QueueState, RequeueReason, TranscodeQueue};
use crate::{AppResult, AppUseCase, RefusalFact};

/// Runs lost in a row without new finished segments before the job fails.
pub(crate) const LOST_RUN_LIMIT: u32 = 5;

/// The wait before the run after the first loss; it doubles with each
/// loss after, up to [`LOST_RUN_BACKOFF_MAX`].
pub(crate) const LOST_RUN_BACKOFF_FIRST: StdDuration = StdDuration::from_secs(60);

/// The longest wait before a run after a loss.
pub(crate) const LOST_RUN_BACKOFF_MAX: StdDuration = StdDuration::from_secs(30 * 60);

/// How long a running job waits for its worker to come back before it goes
/// to another. A worker redials with a backoff that doubles up to 30
/// seconds, and its run goes on encoding while the link is down, so a blip
/// or a worker restart is back well inside this; a worker gone for longer
/// is most likely gone, and its job is better run elsewhere.
pub(crate) const WORKER_AWAY_LIMIT: StdDuration = StdDuration::from_secs(10 * 60);

/// Deaths of Scryer under one part of a job that are let pass; the next
/// one fails the job.
pub(crate) const SCRYER_DEATHS_ALLOWED: u32 = 2;

/// A running job's worker as last seen away.
pub(super) struct Away {
    worker: String,
    run: u32,
    since: tokio::time::Instant,
}

/// What the queue keeps of running jobs whose workers are away, by job.
#[derive(Default)]
pub(super) struct RunLosses {
    away: std::sync::Mutex<HashMap<String, Away>>,
    #[cfg(test)]
    backoff_first: std::sync::Mutex<Option<StdDuration>>,
    #[cfg(test)]
    away_limit: std::sync::Mutex<Option<StdDuration>>,
}

impl TranscodeQueue {
    fn lost_run_backoff_first(&self) -> StdDuration {
        #[cfg(test)]
        if let Some(first) = *self
            .losses
            .backoff_first
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return first;
        }
        LOST_RUN_BACKOFF_FIRST
    }

    pub(super) fn worker_away_limit(&self) -> StdDuration {
        #[cfg(test)]
        if let Some(limit) = *self
            .losses
            .away_limit
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return limit;
        }
        WORKER_AWAY_LIMIT
    }

    /// When the job's next run may start after its last lost one; `None`
    /// when it waits for no loss.
    pub(super) fn lost_run_retry_at(&self, job: &TranscodeJob) -> Option<DateTime<Utc>> {
        let lost = job.ledger.lost.as_ref()?;
        Some(lost.at + chrono_of(lost_run_backoff(self.lost_run_backoff_first(), lost.count)))
    }

    /// How long the job's worker has been away, counted from the first
    /// pass that found it away during this run.
    pub(super) fn note_worker_away(&self, job: &TranscodeJob, worker: &str) -> StdDuration {
        let now = tokio::time::Instant::now();
        let mut away = self
            .losses
            .away
            .lock()
            .unwrap_or_else(|poison| poison.into_inner());
        let seen = away.entry(job.id.clone()).or_insert_with(|| Away {
            worker: worker.to_string(),
            run: job.run,
            since: now,
        });
        if seen.worker != worker || seen.run != job.run {
            *seen = Away {
                worker: worker.to_string(),
                run: job.run,
                since: now,
            };
        }
        now.saturating_duration_since(seen.since)
    }

    /// The job's worker is back, or the job no longer runs.
    pub(super) fn clear_worker_away(&self, job_id: &str) {
        self.losses
            .away
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .remove(job_id);
    }

    /// Wait `first` before the run after a job's first loss from now on.
    #[cfg(test)]
    pub(crate) fn set_lost_run_backoff_first(&self, first: StdDuration) {
        *self
            .losses
            .backoff_first
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(first);
    }

    /// Wait `limit` for a running job's worker to come back from now on.
    #[cfg(test)]
    pub(crate) fn set_worker_away_limit(&self, limit: StdDuration) {
        *self
            .losses
            .away_limit
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(limit);
    }
}

/// The wait before the run after `count` losses in a row.
fn lost_run_backoff(first: StdDuration, count: u32) -> StdDuration {
    let doublings = count.saturating_sub(1).min(16);
    first
        .saturating_mul(1u32 << doublings)
        .min(LOST_RUN_BACKOFF_MAX.max(first))
}

fn chrono_of(wait: StdDuration) -> chrono::Duration {
    chrono::Duration::from_std(wait).unwrap_or(chrono::Duration::MAX)
}

impl AppUseCase {
    /// The job's current run was lost to its host or connection, for `why`:
    /// it goes back to the queue, to start after a wait, or fails once too
    /// many runs were lost in a row without new finished segments.
    pub(super) async fn requeue_lost_run(
        &self,
        state: &mut QueueState,
        job_id: &str,
        tell_worker: bool,
        mut why: RequeueReason,
    ) -> AppResult<()> {
        let queue = self.transcode_queue();
        let Some(job) = state.jobs.get_mut(job_id) else {
            return Ok(());
        };
        let now = Utc::now();
        // A run that kept new finished segments was not lost for nothing.
        if !job.ledger.video_segments(job.run).is_empty() {
            job.ledger.lost = None;
            return self
                .requeue_transcode_job_for(state, job_id, tell_worker, Some(why))
                .await;
        }
        let count = job.ledger.lost.as_ref().map_or(0, |lost| lost.count) + 1;
        job.ledger.lost = Some(TranscodeLostRuns { count, at: now });
        if count >= LOST_RUN_LIMIT {
            let facts = vec![
                RefusalFact::new(refusal::LOST_RUNS_FACT, count.to_string()),
                RefusalFact::new(refusal::PASS_END_FACT, why.code.clone()),
            ];
            return self
                .end_transcode_job(
                    state,
                    job_id,
                    TranscodeJobState::Failed,
                    Some(refusal::RUNS_KEPT_BEING_LOST),
                    facts,
                    why.detail,
                    "the transcode job's runs kept being lost to their host or connection",
                )
                .await;
        }
        let retry_at = now + chrono_of(lost_run_backoff(queue.lost_run_backoff_first(), count));
        why.facts
            .push(RefusalFact::new(refusal::LOST_RUNS_FACT, count.to_string()));
        why.facts.push(RefusalFact::new(
            refusal::RETRY_AT_FACT,
            retry_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        ));
        self.requeue_transcode_job_for(state, job_id, tell_worker, Some(why))
            .await
    }

    /// Have the dispatcher look at a job again at the next recheck: a start
    /// that waits for a time, or a running job whose worker is away.
    pub(super) fn recheck_dispatch_later(&self, job_id: &str) {
        if self.transcode_queue().wait_to_start_for_scratch(job_id) {
            let app = self.clone();
            tokio::spawn(async move { app.recheck_transcode_scratch_waits().await });
        }
    }
}

/// Whether a run given back for `why` was lost. A host that cannot forward
/// the source link gave the job back whole: the dispatch pass keeps the job
/// off that host while it says so, so the run does not count.
pub(super) fn counts_as_lost(why: &RequeueReason) -> bool {
    why.code != crate::transcoding::ssh_hosts::refusal::FORWARD_UNAVAILABLE
}

/// A running job's worker has been away for `away`: the reason its job goes
/// back to the queue.
pub(super) fn worker_away_reason(away: StdDuration) -> RequeueReason {
    RequeueReason {
        code: refusal::WORKER_AWAY_TOO_LONG.to_string(),
        facts: vec![RefusalFact::new(
            refusal::AWAY_SECONDS_FACT,
            away.as_secs().to_string(),
        )],
        detail: None,
    }
}

/// Count one more death of Scryer under `phase` on the job. Returns the
/// count, and whether it is past [`SCRYER_DEATHS_ALLOWED`].
pub(super) fn count_scryer_death(job: &mut TranscodeJob, phase: &str) -> (u32, bool) {
    let deaths = &mut job.ledger.scryer_deaths;
    let count = match deaths.iter_mut().find(|deaths| deaths.phase == phase) {
        Some(held) => {
            held.count = held.count.saturating_add(1);
            held.count
        }
        None => {
            deaths.push(TranscodePhaseDeaths {
                phase: phase.to_string(),
                count: 1,
            });
            1
        }
    };
    (count, count > SCRYER_DEATHS_ALLOWED)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wait_after_a_lost_run_doubles_up_to_its_most() {
        let first = StdDuration::from_secs(60);
        assert_eq!(lost_run_backoff(first, 1), first);
        assert_eq!(lost_run_backoff(first, 2), first * 2);
        assert_eq!(lost_run_backoff(first, 4), first * 8);
        assert_eq!(lost_run_backoff(first, 30), LOST_RUN_BACKOFF_MAX);
        assert_eq!(lost_run_backoff(StdDuration::ZERO, 3), StdDuration::ZERO);
    }
}
