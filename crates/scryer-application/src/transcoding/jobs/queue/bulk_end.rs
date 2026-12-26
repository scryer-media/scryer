//! Ending many open jobs at once. The imports of the disc jobs among them
//! are settled together, each job's end is prepared, every ended job is
//! written in one statement and leaves the queue's order in one pass, and
//! the dispatcher is rung once. The work stays linear in the number of jobs.

use super::super::refusal::TranscodeReason;
use super::super::{TranscodeJob, TranscodeJobState};
use super::QueueState;
use crate::{AppResult, AppUseCase};

impl AppUseCase {
    /// End the open jobs among `job_ids` as `end`, with `reason`, as
    /// [`Self::end_transcode_job`] ends one. Ids the queue no longer holds are
    /// skipped.
    pub(super) async fn end_transcode_jobs(
        &self,
        state: &mut QueueState,
        job_ids: &[String],
        end: TranscodeJobState,
        reason: Option<TranscodeReason>,
        message: &str,
    ) -> AppResult<()> {
        let jobs: Vec<TranscodeJob> = job_ids
            .iter()
            .filter_map(|id| state.jobs.get(id).cloned())
            .collect();
        if jobs.is_empty() {
            return Ok(());
        }
        self.settle_disc_imports_of(
            state,
            &jobs
                .iter()
                .map(|job| (job, end, reason))
                .collect::<Vec<_>>(),
        )
        .await?;
        let mut endings = Vec::with_capacity(jobs.len());
        for job in jobs {
            endings.push(
                self.prepare_transcode_job_end(job, end, reason, Vec::new(), None)
                    .await,
            );
        }
        let stored = self
            .store_transcode_jobs(
                state,
                endings.iter().map(|ending| ending.job.clone()).collect(),
            )
            .await?;
        for (mut ending, job) in endings.into_iter().zip(stored) {
            ending.job = job;
            self.finish_transcode_job_end(state, ending, message).await;
        }
        self.transcode_queue().ring();
        Ok(())
    }
}

/// Whether a job never ran: it made nothing in scratch, so its end has no
/// folder to clear there.
pub(super) fn never_ran(job: &TranscodeJob) -> bool {
    job.run == 0 && job.disc.is_none() && job.ledger.pieces.is_empty() && job.output_path.is_none()
}
