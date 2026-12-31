//! Placements that wait. A verified, joined transcode whose placement fails
//! for a reason that may pass (the library's volume short of space, its
//! share away, the store failing, a quality profile with no keep or delete
//! choice) keeps its joined file and its original as they are, records what
//! it waits for, and is tried again: at once when a volume it waits for has
//! room again, and otherwise after a wait that doubles with each attempt up
//! to [`PLACEMENT_RETRY_MAX`]. Only a verdict about the file ends the job.
//!
//! The waiting placements are rechecked by the one task that rechecks joins
//! waiting for scratch space, which runs only while something waits. A
//! recheck reads the free space of each volume a placement waits for room
//! on, and nothing else; a placement still short writes nothing.

use std::path::{Path, PathBuf};
use std::time::Duration as StdDuration;

use chrono::Utc;
use tracing::{info, warn};

use super::super::place::{PlacementFailure, PlacementRetry};
use super::super::refusal::TranscodeReason;
use super::super::{TranscodeJob, TranscodeJobState, refusal};
use super::{QueueState, SCRATCH_SPACE_READ_TIMEOUT, bounded_detail};
use crate::stored_paths::stored_path_to_path_buf;
use crate::{AppResult, AppUseCase, RefusalFact};

/// The wait after a placement's first failed attempt. Each further attempt
/// doubles it.
pub(crate) const PLACEMENT_RETRY_FIRST: StdDuration = StdDuration::from_secs(60);
/// The longest wait between two attempts of a waiting placement.
pub(crate) const PLACEMENT_RETRY_MAX: StdDuration = StdDuration::from_secs(60 * 60);

/// A placement that waits: when it is tried again at the latest, and the
/// library folder and bytes it waits for when it waits for room there.
pub(super) struct PlacementWait {
    pub(super) due: tokio::time::Instant,
    pub(super) room: Option<WantedRoom>,
}

/// A library folder and the bytes wanted free on its volume.
type WantedRoom = (PathBuf, u64);

/// What a failed placement found of the room it needs, read before the
/// queue lock is taken.
pub(super) struct PlacementRoom {
    /// The library folder the job's file is placed in, when it is known
    /// before placement: the original's folder.
    folder: Option<PathBuf>,
    /// The joined file's size.
    required: u64,
    /// The folder's volume's free bytes, when they were read.
    free: Option<u64>,
}

impl PlacementRoom {
    fn short(&self, retry: &PlacementRetry) -> bool {
        retry.out_of_space || self.free.is_some_and(|free| free < self.required)
    }
}

/// Whether `reason` says a job's placement waits.
pub(crate) fn is_placement_wait(reason: Option<&refusal::StoredTranscodeReason>) -> bool {
    matches!(
        reason.and_then(|reason| reason.known()),
        Some(TranscodeReason::Job(
            refusal::JobReason::PlacementWaiting | refusal::JobReason::PlacementWaitingForSpace
        ))
    )
}

/// How many times the job was tried and failed for a reason that may pass,
/// as its fact `key` counts them.
fn attempts_of(job: &TranscodeJob, key: &str) -> u32 {
    job.reason_facts
        .iter()
        .find(|fact| fact.key == key)
        .and_then(|fact| match &fact.value {
            crate::RefusalFactValue::Text(text) => text.parse().ok(),
            _ => None,
        })
        .unwrap_or(0)
}

/// The wait before the next attempt after `attempts` failed ones, from
/// `first`: doubled each time, never longer than [`PLACEMENT_RETRY_MAX`].
pub(super) fn retry_after(first: StdDuration, attempts: u32) -> StdDuration {
    let doublings = attempts.saturating_sub(1).min(16);
    first
        .saturating_mul(1u32 << doublings)
        .min(PLACEMENT_RETRY_MAX.max(first))
}

/// The library folder a job's file is placed in: its original's folder. A
/// disc job's title is placed by its import, in a folder known only then.
fn placement_folder(job: &TranscodeJob) -> Option<PathBuf> {
    if job.subject.import_id().is_some() {
        return None;
    }
    stored_path_to_path_buf(&job.source_path)
        .parent()
        .map(Path::to_path_buf)
}

impl AppUseCase {
    /// The free bytes of the volume holding `folder`, or `None` when they
    /// could not be read.
    async fn library_free_bytes(&self, folder: &Path) -> Option<u64> {
        #[cfg(test)]
        if let Some(free) = *self
            .transcode_queue()
            .library_free
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return Some(free);
        }
        match crate::disk::capacity::StorageCapacity::process()
            .refresh(folder.to_path_buf(), SCRATCH_SPACE_READ_TIMEOUT)
            .await
        {
            Ok(capacity) => Some(capacity.available_bytes),
            Err(error) => {
                warn!(folder = %folder.display(), error = %error, "could not read the free space of a transcode's library folder");
                None
            }
        }
    }

    /// The room a failed placement needs and found: one
    /// read of the library folder's volume. Read before the queue lock is
    /// taken.
    pub(super) async fn placement_room(&self, job: &TranscodeJob) -> PlacementRoom {
        let folder = placement_folder(job);
        let free = match &folder {
            Some(folder) => self.library_free_bytes(folder).await,
            None => None,
        };
        PlacementRoom {
            folder,
            required: job.output_size.unwrap_or(0),
            free,
        }
    }

    /// The first wait of a placement, or of a source, before it is tried
    /// again.
    pub(super) fn placement_retry_first(&self) -> StdDuration {
        #[cfg(test)]
        if let Some(first) = *self
            .transcode_queue()
            .placement_retry_first
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
        {
            return first;
        }
        PLACEMENT_RETRY_FIRST
    }

    /// A waiting placement is tried again: its stored reason is cleared, in
    /// one write, so a stop of Scryer during the attempt is seen as one in
    /// placement at the next start. The attempts so far stay with the job.
    pub(super) async fn begin_placement_retry(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
    ) -> AppResult<TranscodeJob> {
        if !is_placement_wait(job.reason.as_ref()) {
            return Ok(job);
        }
        let mut job = job;
        job.reason = None;
        job.reason_facts
            .retain(|fact| fact.key == refusal::PLACEMENT_ATTEMPTS_FACT);
        self.store_transcode_job(state, job.clone()).await?;
        self.show_placement_wait(state, &job).await;
        Ok(job)
    }

    /// Keep a job whose placement failed with `failure`, a failure that may
    /// pass, with its joined file, and try it again later: one write of
    /// what it waits for. The original is untouched.
    pub(super) async fn wait_to_place(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        failure: PlacementFailure,
        room: PlacementRoom,
    ) -> AppResult<()> {
        let Some(retry) = failure.retry.as_ref() else {
            return Ok(());
        };
        let attempts = attempts_of(&job, refusal::PLACEMENT_ATTEMPTS_FACT).saturating_add(1);
        let after = retry_after(self.placement_retry_first(), attempts);
        let retry_at = Utc::now() + chrono::Duration::from_std(after).unwrap_or_default();
        let short = room.short(retry);
        let cause = retry.cause.clone().or_else(|| {
            (failure.code != refusal::JobReason::PlacementFailed)
                .then(|| failure.code.code().to_string())
        });
        let mut facts = Vec::new();
        if short {
            if let Some(free) = room.free {
                facts.push(RefusalFact::new(
                    refusal::AVAILABLE_BYTES_FACT,
                    free.to_string(),
                ));
            }
            facts.push(RefusalFact::new(
                refusal::REQUIRED_BYTES_FACT,
                room.required.to_string(),
            ));
        }
        if let Some(cause) = cause {
            facts.push(RefusalFact::new(refusal::PLACEMENT_CAUSE_FACT, cause));
        }
        facts.push(RefusalFact::new(
            refusal::RETRY_AT_FACT,
            retry_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        ));
        facts.push(RefusalFact::new(
            refusal::PLACEMENT_ATTEMPTS_FACT,
            attempts.to_string(),
        ));
        let reason = if short {
            refusal::JobReason::PlacementWaitingForSpace
        } else {
            refusal::JobReason::PlacementWaiting
        };
        info!(job_id = %job.id, reason = reason.code(), attempts, retry_in_secs = after.as_secs(), "a verified transcode could not be placed yet; it keeps its file and is tried again");
        job.reason = Some(reason.into());
        job.reason_facts = facts;
        job.detail = failure.detail.as_deref().and_then(bounded_detail);
        let job_id = job.id.clone();
        self.show_placement_wait(state, &job).await;
        self.store_transcode_job(state, job).await?;
        let room = if short {
            room.folder.map(|folder| (folder, room.required))
        } else {
            None
        };
        self.hold_placement_wait(
            job_id,
            PlacementWait {
                due: tokio::time::Instant::now() + after,
                room,
            },
        );
        Ok(())
    }

    /// Show a job's placement wait on its run: queued, with what it waits
    /// for and the facts behind it, while it waits; running again once it
    /// is tried.
    async fn show_placement_wait(&self, state: &mut QueueState, job: &TranscodeJob) {
        let slot = job
            .reason
            .as_ref()
            .filter(|reason| is_placement_wait(Some(reason)))
            .and_then(|reason| reason.known())
            .map(|reason| crate::JobRunQueueSlot {
                position: None,
                waiting_for: reason,
                reason_facts: job.reason_facts.clone(),
            });
        let status = if slot.is_some() {
            crate::JobRunStatus::Queued
        } else {
            crate::JobRunStatus::Running
        };
        self.set_transcode_run_slot(state, &job.id, slot).await;
        self.set_transcode_run_status(state, &job.id, status).await;
    }

    /// Hand a waiting placement to the recheck task, starting it when none
    /// runs.
    fn hold_placement_wait(&self, job_id: String, wait: PlacementWait) {
        self.hold_wait(|waits| {
            waits.placements.insert(job_id, wait);
        });
    }

    /// Record a wait and start the recheck task when none runs.
    pub(super) fn hold_wait(&self, record: impl FnOnce(&mut super::ScratchWaits)) {
        let queue = self.transcode_queue();
        let start = {
            let mut waits = queue.scratch_waits();
            record(&mut waits);
            let start = !waits.waiter;
            waits.waiter = true;
            #[cfg(test)]
            if start {
                waits.waiters_started += 1;
            }
            start
        };
        if start {
            let app = self.clone();
            tokio::spawn(async move { app.recheck_transcode_scratch_waits().await });
        }
    }

    /// Of the waiting placements, the ones to try now, taken out of the
    /// waits: those whose wait is over, and those waiting for room on a
    /// volume that now has it. A placement whose job no longer waits (it was
    /// cancelled, or ended) is dropped without a read.
    pub(super) async fn due_transcode_placements(&self) -> Vec<String> {
        let queue = self.transcode_queue();
        let held: Vec<(String, tokio::time::Instant, Option<WantedRoom>)> = queue
            .scratch_waits()
            .placements
            .iter()
            .map(|(id, wait)| (id.clone(), wait.due, wait.room.clone()))
            .collect();
        if held.is_empty() {
            return Vec::new();
        }
        let waiting: std::collections::HashSet<String> = {
            let state = queue.state.lock().await;
            held.iter()
                .filter(|(id, _, _)| {
                    state.jobs.get(id).is_some_and(|job| {
                        job.state == TranscodeJobState::Assembling
                            && is_placement_wait(job.reason.as_ref())
                    })
                })
                .map(|(id, _, _)| id.clone())
                .collect()
        };
        let now = tokio::time::Instant::now();
        let mut due = Vec::new();
        let mut gone = Vec::new();
        for (id, at, room) in held {
            if !waiting.contains(&id) {
                gone.push(id);
            } else if at <= now {
                due.push(id);
            } else if let Some((folder, required)) = room
                && self
                    .library_free_bytes(&folder)
                    .await
                    .is_some_and(|free| free >= required)
            {
                due.push(id);
            }
        }
        let mut waits = queue.scratch_waits();
        for id in due.iter().chain(&gone) {
            waits.placements.remove(id);
        }
        due
    }
}

impl super::TranscodeQueue {
    /// Report `free` bytes free on every library volume from now on,
    /// without reading it.
    #[cfg(all(test, unix))]
    pub(crate) fn set_library_free(&self, free: u64) {
        *self
            .library_free
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(free);
    }

    /// Wait `first` after a placement's first failed attempt from now on.
    #[cfg(all(test, unix))]
    pub(crate) fn set_placement_retry_first(&self, first: StdDuration) {
        *self
            .placement_retry_first
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some(first);
    }

    /// The jobs whose placements wait.
    #[cfg(all(test, unix))]
    pub(crate) fn placements_waiting(&self) -> Vec<String> {
        let mut jobs: Vec<String> = self.scratch_waits().placements.keys().cloned().collect();
        jobs.sort();
        jobs
    }

    /// The placements not begun because a shutdown had begun.
    #[cfg(all(test, unix))]
    pub(crate) fn placements_stopped(&self) -> u64 {
        self.scratch_waits().placements_stopped
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    #[test]
    fn the_wait_doubles_from_the_first_and_stops_at_the_longest() {
        let first = PLACEMENT_RETRY_FIRST;
        assert_eq!(retry_after(first, 1), first);
        assert_eq!(retry_after(first, 2), first * 2);
        assert_eq!(retry_after(first, 3), first * 4);
        assert_eq!(retry_after(first, 7), PLACEMENT_RETRY_MAX);
        assert_eq!(retry_after(first, u32::MAX), PLACEMENT_RETRY_MAX);
        assert_eq!(retry_after(StdDuration::ZERO, 5), StdDuration::ZERO);
    }
}
