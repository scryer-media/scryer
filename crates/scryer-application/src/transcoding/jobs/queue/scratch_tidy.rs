//! Removing a job's working files from Scryer's scratch with the queue lock
//! released. A change under the lock queues the removal it needs, by the
//! paths and names it fixed there; one task works through them in the order
//! they were queued and runs only while any is queued. A removal on a slow
//! or stalled volume so never holds up the queue.
//!
//! The files of a disc read kept for its import are never removed here: a run
//! takes them up again by name, at any time after this queued its work.
//!
//! What each removal targets is never written again by a later change: a
//! piece's name carries its run, and runs only count up; an ended job's
//! files and folder belong to a job that never runs again; a join's own
//! leftover output, which its next write reuses, is removed before that
//! write and not through here.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use tokio::sync::Notify;

use super::super::{TranscodeJob, TranscodePiece};
use super::{
    TranscodeQueue, clear_ended_job_runs, remove_disc_title_files, remove_empty_job_folder,
    remove_scratch_file,
};
use crate::AppUseCase;
use crate::optical::folder;

/// How long a clean shutdown waits for queued removals to run.
pub(super) const SHUTDOWN_TIDY_WAIT: std::time::Duration = std::time::Duration::from_secs(10);

/// One removal from a job's scratch.
pub(super) enum Tidy {
    /// A file the job recorded, by its exact path.
    File { job_id: String, path: String },
    /// A disc job's title file and progress record.
    DiscTitle { job_id: String },
    /// What the runs of an ended job left in its folder.
    EndedRuns { job_id: String },
    /// An ended job's folder, when nothing is left in it.
    EmptyFolder { job_id: String },
    /// The unfinished uploads of a job's runs before `run`.
    EarlierParts { job_id: String, run: u32 },
}

/// The removals queued and whether the task working through them runs.
#[derive(Default)]
pub(super) struct ScratchTidy {
    work: std::sync::Mutex<TidyWork>,
    /// Rung when the queue of removals runs empty.
    done: Notify,
}

#[derive(Default)]
struct TidyWork {
    queued: VecDeque<(Option<PathBuf>, Tidy)>,
    /// Set and cleared under this lock, together with `queued`, so queued
    /// work always has a task.
    running: bool,
    /// Held by a test: queued work waits until it lets go.
    #[cfg(test)]
    paused: bool,
}

impl TranscodeQueue {
    /// Queue `work` in `scratch` to run with the queue lock released.
    pub(super) fn tidy(self: &Arc<Self>, scratch: Option<&Path>, work: Tidy) {
        let mut queued = self.tidy.work.lock().expect("scratch tidy lock");
        queued
            .queued
            .push_back((scratch.map(Path::to_path_buf), work));
        self.start_tidying(&mut queued);
    }

    fn start_tidying(self: &Arc<Self>, work: &mut TidyWork) {
        #[cfg(test)]
        if work.paused {
            return;
        }
        if work.running || work.queued.is_empty() {
            return;
        }
        work.running = true;
        let queue = Arc::clone(self);
        tokio::spawn(async move {
            loop {
                let next = {
                    let mut work = queue.tidy.work.lock().expect("scratch tidy lock");
                    #[cfg(test)]
                    let held = work.paused;
                    #[cfg(not(test))]
                    let held = false;
                    match (!held).then(|| work.queued.pop_front()).flatten() {
                        Some(next) => next,
                        None => {
                            work.running = false;
                            queue.tidy.done.notify_waiters();
                            return;
                        }
                    }
                };
                run_tidy(next.0.as_deref(), next.1).await;
            }
        });
    }

    /// Wait until every queued removal has run. The shutdown waits on it
    /// for a bounded time, so what the last changes queued is done.
    pub(crate) async fn scratch_tidied(&self) {
        loop {
            let done = self.tidy.done.notified();
            tokio::pin!(done);
            done.as_mut().enable();
            {
                let work = self.tidy.work.lock().expect("scratch tidy lock");
                #[cfg(test)]
                let held = work.paused;
                #[cfg(not(test))]
                let held = false;
                if !work.running && (work.queued.is_empty() || held) {
                    return;
                }
            }
            done.await;
        }
    }

    /// Hold queued removals until `false` lets them go.
    #[cfg(test)]
    pub(crate) fn pause_scratch_tidying(self: &Arc<Self>, paused: bool) {
        let mut work = self.tidy.work.lock().expect("scratch tidy lock");
        work.paused = paused;
        self.start_tidying(&mut work);
    }

    /// The removals queued and not yet run.
    #[cfg(test)]
    pub(crate) fn scratch_tidy_queued(&self) -> usize {
        self.tidy
            .work
            .lock()
            .expect("scratch tidy lock")
            .queued
            .len()
    }
}

impl AppUseCase {
    /// Queue `work` in this instance's scratch.
    pub(super) fn tidy_scratch(&self, work: Tidy) {
        self.transcode_queue().tidy(self.transcode_scratch(), work);
    }

    /// Drop the job's recorded pieces of runs other than `keep_run`, or all
    /// of them when `keep_run` is `None`, from its ledger, and queue the
    /// removal of their files. Only the exact paths recorded are removed,
    /// and only inside scratch. A disc read's file kept for its import only
    /// leaves the ledger: the next run finds it accepted, and it goes with
    /// the import's folder.
    pub(super) fn discard_pieces(&self, job: &mut TranscodeJob, keep_run: Option<u32>) {
        self.discard_pieces_where(job, |piece| Some(piece.run) == keep_run);
    }

    /// [`Self::discard_pieces`] for the pieces `keep` does not keep.
    pub(super) fn discard_pieces_where(
        &self,
        job: &mut TranscodeJob,
        keep: impl Fn(&TranscodePiece) -> bool,
    ) {
        let (keep, drop): (Vec<TranscodePiece>, Vec<TranscodePiece>) =
            std::mem::take(&mut job.ledger.pieces)
                .into_iter()
                .partition(|piece| keep(piece));
        for piece in drop {
            if self
                .transcode_scratch()
                .is_some_and(|scratch| folder::is_kept_read(scratch, Path::new(&piece.path)))
            {
                continue;
            }
            self.tidy_scratch(Tidy::File {
                job_id: job.id.clone(),
                path: piece.path,
            });
        }
        job.ledger.pieces = keep;
        job.confirmed_segments = job.ledger.video_segments(job.run).len() as u32;
    }
}

async fn run_tidy(scratch: Option<&Path>, work: Tidy) {
    match work {
        Tidy::File { job_id, path } => remove_scratch_file(scratch, &job_id, &path).await,
        Tidy::DiscTitle { job_id } => remove_disc_title_files(scratch, &job_id).await,
        Tidy::EndedRuns { job_id } => clear_ended_job_runs(scratch, &job_id).await,
        Tidy::EmptyFolder { job_id } => remove_empty_job_folder(scratch, &job_id).await,
        Tidy::EarlierParts { job_id, run } => {
            super::scratch_start::clear_earlier_run_parts(scratch, &job_id, run).await;
        }
    }
}
