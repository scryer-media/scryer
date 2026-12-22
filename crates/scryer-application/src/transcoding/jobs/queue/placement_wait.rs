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
//!
//! A queued job whose source cannot be read just now, or whose plan Scryer
//! failed to make, waits the same way: its failed attempts are counted with
//! it, the wait doubles, and the same task rings the dispatcher when it is
//! over. While a library root is unavailable, the other jobs with sources
//! under it wait with the job that found it so, unread and unwritten.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Duration as StdDuration;

use chrono::Utc;
use tracing::{info, warn};

use super::super::place::{PlacementFailure, PlacementRetry};
use super::super::{TranscodeJob, TranscodeJobState, refusal};
use super::{QueueState, SCRATCH_SPACE_READ_TIMEOUT, bounded_detail};
use crate::stored_paths::stored_path_to_path_buf;
use crate::{
    AppError, AppResult, AppUseCase, MediaSourceUnreadable, MediaSourceUnreadableCause, RefusalFact,
};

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

/// A queued job whose plan waits to be made again.
pub(super) struct SourceWait {
    due: tokio::time::Instant,
    /// What the job waits for, as a reason code.
    waiting_for: &'static str,
}

/// A library root that was unavailable when a job's source was read.
pub(super) struct RootWait {
    /// When a job under it is tried again; `None` once that is over and no
    /// try has succeeded yet.
    due: Option<tokio::time::Instant>,
    attempts: u32,
}

/// The queued jobs a pass leaves alone for now.
pub(super) struct SourceHolds {
    jobs: HashMap<String, &'static str>,
    roots: Vec<PathBuf>,
}

impl SourceHolds {
    /// What `job` waits for before its source is read again, if it does.
    pub(super) fn reason_for(&self, job: &TranscodeJob) -> Option<&'static str> {
        self.jobs.get(&job.id).copied().or_else(|| {
            (!self.roots.is_empty())
                .then(|| stored_path_to_path_buf(&job.source_path))
                .filter(|source| self.roots.iter().any(|root| source.starts_with(root)))
                .map(|_| refusal::WAITING_FOR_SOURCE)
        })
    }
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
pub(crate) fn is_placement_wait(reason: Option<&str>) -> bool {
    matches!(
        reason,
        Some(refusal::PLACEMENT_WAITING | refusal::PLACEMENT_WAITING_FOR_SPACE)
    )
}

/// Whether `reason` says a queued job's plan waits to be made.
pub(super) fn is_source_wait(reason: Option<&str>) -> bool {
    matches!(
        reason,
        Some(refusal::WAITING_FOR_SOURCE | refusal::WAITING_TO_PLAN)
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
fn retry_after(first: StdDuration, attempts: u32) -> StdDuration {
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
    fn placement_retry_first(&self) -> StdDuration {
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
        if !is_placement_wait(job.reason.as_deref()) {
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
            (failure.code != refusal::PLACEMENT_FAILED).then(|| failure.code.to_string())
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
            refusal::PLACEMENT_WAITING_FOR_SPACE
        } else {
            refusal::PLACEMENT_WAITING
        };
        info!(job_id = %job.id, reason, attempts, retry_in_secs = after.as_secs(), "a verified transcode could not be placed yet; it keeps its file and is tried again");
        job.reason = Some(reason.to_string());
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
            .as_deref()
            .filter(|reason| is_placement_wait(Some(reason)))
            .map(|reason| crate::JobRunQueueSlot {
                position: None,
                waiting_for: reason.to_string(),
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
    fn hold_wait(&self, record: impl FnOnce(&mut super::ScratchWaits)) {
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

    /// The library root holding `job`'s source, when the read that failed
    /// with `cause` failed because that root is unavailable: gone, empty as
    /// an unmounted folder is, or not answering. One bounded look at the
    /// root, taken only after such a read.
    pub(super) async fn unavailable_source_root(
        &self,
        job: &TranscodeJob,
        cause: MediaSourceUnreadableCause,
    ) -> Option<PathBuf> {
        match cause {
            MediaSourceUnreadableCause::Changed | MediaSourceUnreadableCause::PermissionDenied => {
                return None;
            }
            MediaSourceUnreadableCause::Missing
            | MediaSourceUnreadableCause::Unreachable
            | MediaSourceUnreadableCause::TimedOut
            | MediaSourceUnreadableCause::Io => {}
        }
        let roots: Vec<PathBuf> = match self.all_library_root_folders().await {
            Ok(roots) => roots
                .iter()
                .map(|root| stored_path_to_path_buf(&root.path))
                .collect(),
            Err(error) => {
                warn!(job_id = %job.id, error = %error, "could not read the library folders of a transcode's source");
                return None;
            }
        };
        let root = crate::fs_safety::most_specific_containing_root(
            &stored_path_to_path_buf(&job.source_path),
            &roots,
        )?;
        let available = matches!(
            crate::disk::Disk::process().has_entries(root.clone()).await,
            Ok(true)
        );
        (!available).then_some(root)
    }

    /// Keep a queued job whose source could not be read, and try it again
    /// later: one write of what it waits for. With `root` unavailable, no
    /// other job under it is read before then.
    pub(super) async fn wait_for_source(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
        unreadable: &MediaSourceUnreadable,
        root: Option<PathBuf>,
    ) {
        warn!(job_id = %job.id, cause = unreadable.cause.code(), error = %unreadable.message, "a queued transcode's source could not be read; the job is tried again later");
        self.wait_to_try_again(
            state,
            job,
            refusal::WAITING_FOR_SOURCE,
            vec![unreadable.fact()],
            root,
        )
        .await;
    }

    /// Keep a queued job whose plan Scryer failed to make, and try it again
    /// later.
    pub(super) async fn wait_to_plan(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
        error: &AppError,
    ) {
        warn!(job_id = %job.id, error = %error, "could not plan a queued transcode; the job is tried again later");
        self.wait_to_try_again(state, job, refusal::WAITING_TO_PLAN, Vec::new(), None)
            .await;
    }

    async fn wait_to_try_again(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        waiting_for: &'static str,
        mut facts: Vec<RefusalFact>,
        root: Option<PathBuf>,
    ) {
        let queue = self.transcode_queue();
        let tried_root = root.as_ref().map_or(0, |root| {
            queue
                .scratch_waits()
                .source_roots
                .get(root)
                .map_or(0, |wait| wait.attempts)
        });
        let attempts = attempts_of(&job, refusal::SOURCE_ATTEMPTS_FACT)
            .max(tried_root)
            .saturating_add(1);
        let after = retry_after(self.placement_retry_first(), attempts);
        let due = tokio::time::Instant::now() + after;
        let job_id = job.id.clone();
        self.hold_wait(|waits| {
            waits
                .sources
                .insert(job_id.clone(), SourceWait { due, waiting_for });
            if let Some(root) = root {
                waits.source_roots.insert(
                    root,
                    RootWait {
                        due: Some(due),
                        attempts,
                    },
                );
            }
        });
        let retry_at = Utc::now() + chrono::Duration::from_std(after).unwrap_or_default();
        facts.push(RefusalFact::new(
            refusal::RETRY_AT_FACT,
            retry_at.to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        ));
        facts.push(RefusalFact::new(
            refusal::SOURCE_ATTEMPTS_FACT,
            attempts.to_string(),
        ));
        job.reason = Some(waiting_for.to_string());
        job.reason_facts = facts;
        job.detail = None;
        // The wait stands in memory when it cannot be stored: after a
        // restart the job is tried at once either way.
        if let Err(error) = self.store_transcode_job(state, job).await {
            warn!(job_id = %job_id, error = %error, "could not store what a queued transcode waits for");
        }
        self.note_transcode_waiting(state, &job_id, waiting_for)
            .await;
        queue.note_waiting_changed();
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
                            && is_placement_wait(job.reason.as_deref())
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

impl super::ScratchWaits {
    /// End the waits for sources that are over at `now`; whether any was.
    pub(super) fn end_due_sources(&mut self, now: tokio::time::Instant) -> bool {
        let before = self.sources.len();
        self.sources.retain(|_, wait| wait.due > now);
        let mut ended = self.sources.len() < before;
        for wait in self.source_roots.values_mut() {
            if wait.due.is_some_and(|due| due <= now) {
                wait.due = None;
                ended = true;
            }
        }
        ended
    }

    /// Whether a job or a library root waits for its next try.
    pub(super) fn sources_wait(&self) -> bool {
        !self.sources.is_empty() || self.source_roots.values().any(|wait| wait.due.is_some())
    }
}

impl super::TranscodeQueue {
    /// The jobs and library roots that wait before a source is read again.
    pub(super) fn source_holds(&self) -> SourceHolds {
        let waits = self.scratch_waits();
        SourceHolds {
            jobs: waits
                .sources
                .iter()
                .map(|(id, wait)| (id.clone(), wait.waiting_for))
                .collect(),
            roots: waits
                .source_roots
                .iter()
                .filter(|(_, wait)| wait.due.is_some())
                .map(|(root, _)| root.clone())
                .collect(),
        }
    }

    /// Forget the wait of `job` and of the library root its source is
    /// under: the source was read, or someone asked for the job now.
    pub(super) fn end_source_wait(&self, job: &TranscodeJob) {
        let mut waits = self.scratch_waits();
        waits.sources.remove(&job.id);
        if !waits.source_roots.is_empty() {
            let source = stored_path_to_path_buf(&job.source_path);
            waits
                .source_roots
                .retain(|root, _| !source.starts_with(root));
        }
    }

    /// End every wait for a source now, as if its time had come.
    #[cfg(test)]
    pub(crate) fn end_source_waits_now(&self) {
        let mut waits = self.scratch_waits();
        waits.sources.clear();
        for wait in waits.source_roots.values_mut() {
            wait.due = None;
        }
    }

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

#[cfg(test)]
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
