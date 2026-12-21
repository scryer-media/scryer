//! The destination check a job that never ran makes before its first start.
//! The check reads the catalog and probes the disk, so it is taken with the
//! queue lock released: a dispatch round that would start such a job keeps
//! its worker for it and asks for the check, the pass takes it, and the next
//! round, under the lock, starts the job or ends it with the refusal. A check
//! is kept for the job and the source path it was taken for; a job that left
//! the queue or follows another path since is checked again.

use std::collections::HashMap;

use super::super::TranscodeJob;
use super::super::place::{PlacementFailure, PlacementRequest, destination_taken_before_encode};
use super::TranscodeQueue;
use crate::AppUseCase;

/// The checks asked for and taken, by job id.
#[derive(Default)]
pub(super) struct DestinationChecks {
    wanted: HashMap<String, PlacementRequest>,
    taken: HashMap<String, TakenCheck>,
}

struct TakenCheck {
    source_path: String,
    refusal: Option<PlacementFailure>,
}

/// What a round finds for the start of a job.
pub(super) enum AtFirstStart {
    /// The job ran before, or its destination was found free.
    Checked,
    /// The check is asked for; the job waits for it this round.
    Unchecked,
    /// Another file is where the job's transcode would be placed.
    Taken(PlacementFailure),
}

impl TranscodeQueue {
    fn destination_checks(&self) -> std::sync::MutexGuard<'_, DestinationChecks> {
        self.destination_checks
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Under the queue lock: whether `job` may start as far as its
    /// destination goes. A check found is used once.
    pub(super) fn destination_at_first_start(&self, job: &TranscodeJob) -> AtFirstStart {
        if job.started_at.is_some() {
            return AtFirstStart::Checked;
        }
        let mut checks = self.destination_checks();
        match checks.taken.remove(&job.id) {
            Some(taken) if taken.source_path == job.source_path => match taken.refusal {
                None => AtFirstStart::Checked,
                Some(refusal) => AtFirstStart::Taken(refusal),
            },
            _ => {
                checks
                    .wanted
                    .insert(job.id.clone(), PlacementRequest::of(job));
                AtFirstStart::Unchecked
            }
        }
    }

    /// Whether a round asked for a check that is not taken yet.
    pub(super) fn destination_checks_wanted(&self) -> bool {
        !self.destination_checks().wanted.is_empty()
    }

    /// The checks the last round asked for.
    pub(super) fn take_destination_checks_wanted(&self) -> Vec<PlacementRequest> {
        self.destination_checks()
            .wanted
            .drain()
            .map(|(_, request)| request)
            .collect()
    }

    /// Forget checks for jobs no longer open.
    pub(super) fn prune_destination_checks(&self, open: &HashMap<String, TranscodeJob>) {
        let mut checks = self.destination_checks();
        checks.wanted.retain(|job_id, _| open.contains_key(job_id));
        checks.taken.retain(|job_id, _| open.contains_key(job_id));
    }
}

impl AppUseCase {
    /// Take the destination checks a round asked for, with the queue lock
    /// released.
    pub(super) async fn check_destinations_for_first_start(&self, wanted: Vec<PlacementRequest>) {
        for request in wanted {
            let refusal = destination_taken_before_encode(self, &request).await;
            self.transcode_queue().destination_checks().taken.insert(
                request.job_id.clone(),
                TakenCheck {
                    source_path: request.source_path,
                    refusal,
                },
            );
        }
    }
}
