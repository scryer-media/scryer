//! Reads the sources of queued jobs whose plans must be renewed, beside the
//! dispatcher: a pass names the jobs whose turn it is, and up to
//! [`MAX_SOURCE_READS`] tasks read them one after the other. A task whose
//! job is refused or waits goes on to the next one named, so a run of such
//! jobs costs no pass each; it stops at the first job that can start, or
//! when none is left, and rings the dispatcher once.
//!
//! The tasks belong to the queue: the dispatcher stops them when it stops.

use std::collections::{HashSet, VecDeque};
use std::sync::Arc;

use futures_util::FutureExt;
use tracing::warn;

use super::source_analysis::SettledPlan;
use super::{TranscodeQueue, panic_text};
use crate::{AppError, AppUseCase};

/// The sources read at once.
pub(super) const MAX_SOURCE_READS: usize = 2;
/// The jobs one pass names for reading.
pub(super) const MAX_NAMED_READS: usize = 16;

#[derive(Default)]
pub(super) struct SourceReads {
    tasks: tokio::task::JoinSet<()>,
    /// The tasks that have not ended.
    readers: usize,
    /// The jobs whose sources are being read.
    reading: HashSet<String>,
    /// The jobs to read next, as the last pass named them.
    named: VecDeque<String>,
    /// When a job no worker can run may next be read: one a recheck.
    unplaceable_after: Option<tokio::time::Instant>,
}

/// The jobs a pass wants read.
#[derive(Default)]
pub(super) struct WantedReads {
    /// Jobs a free worker is kept for, those being read included.
    pub(super) kept_workers: usize,
    /// Jobs a free worker is kept for that are not being read yet.
    pub(super) first: Vec<String>,
    /// A job no worker can run by the needs its outdated plan states, while
    /// a worker is idle.
    pub(super) unplaceable: Option<String>,
    /// The provisional jobs behind them.
    pub(super) next: Vec<String>,
}

/// A task's place among the readers, given back when it ends or is stopped.
struct Reader(Arc<TranscodeQueue>);

impl Drop for Reader {
    fn drop(&mut self) {
        self.0.source_reads().readers -= 1;
    }
}

/// A job whose source is being read.
struct Reading(Arc<TranscodeQueue>, String);

impl Drop for Reading {
    fn drop(&mut self) {
        self.0.source_reads().reading.remove(&self.1);
    }
}

impl TranscodeQueue {
    pub(super) fn source_reads(&self) -> std::sync::MutexGuard<'_, SourceReads> {
        self.source_reads
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// The jobs whose sources are being read.
    pub(super) fn sources_being_read(&self) -> HashSet<String> {
        self.source_reads().reading.clone()
    }

    /// Whether a job no worker can run may be read now. One is read each
    /// [`super::SCRATCH_RECHECK`], so a batch no worker can run is not read
    /// through at once.
    pub(super) fn may_read_unplaceable(&self) -> bool {
        self.source_reads()
            .unplaceable_after
            .is_none_or(|after| after <= tokio::time::Instant::now())
    }

    fn next_source_read(self: &Arc<Self>) -> Option<Reading> {
        if self.stopping.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        let mut reads = self.source_reads();
        let job_id = reads.named.pop_front()?;
        reads.reading.insert(job_id.clone());
        Some(Reading(self.clone(), job_id))
    }

    /// Stop the reads under way and wait until they have.
    pub(crate) async fn stop_source_reads(&self) {
        let mut tasks = {
            let mut reads = self.source_reads();
            reads.named.clear();
            std::mem::take(&mut reads.tasks)
        };
        tasks.shutdown().await;
    }

    /// Wait for the reads under way; whether there were any.
    #[cfg(test)]
    pub(crate) async fn source_reads_done(&self) -> bool {
        let mut tasks = std::mem::take(&mut self.source_reads().tasks);
        let any = !tasks.is_empty();
        while tasks.join_next().await.is_some() {}
        any
    }
}

impl AppUseCase {
    /// Hand the jobs a pass named to the readers, in place of those an
    /// earlier pass named, and start a reader for each job a worker is kept
    /// for, up to [`MAX_SOURCE_READS`].
    pub(super) fn read_transcode_sources(&self, wanted: WantedReads) {
        let queue = self.transcode_queue();
        let mut reads = queue.source_reads();
        while reads.tasks.try_join_next().is_some() {}
        let wanted_readers =
            (wanted.kept_workers + usize::from(wanted.unplaceable.is_some())).min(MAX_SOURCE_READS);
        reads.named.clear();
        if wanted_readers == 0 {
            return;
        }
        if wanted.unplaceable.is_some() {
            reads.unplaceable_after = Some(tokio::time::Instant::now() + super::SCRATCH_RECHECK);
        }
        let named: VecDeque<String> = wanted
            .first
            .into_iter()
            .chain(wanted.unplaceable)
            .chain(wanted.next)
            .filter(|job_id| !reads.reading.contains(job_id))
            .take(MAX_NAMED_READS)
            .collect();
        let start = wanted_readers
            .saturating_sub(reads.readers)
            .min(named.len());
        reads.named = named;
        for _ in 0..start {
            reads.readers += 1;
            let app = self.clone();
            let reader = Reader(queue.clone());
            reads.tasks.spawn(async move {
                app.read_named_transcode_sources().await;
                drop(reader);
                app.transcode_queue().ring();
            });
        }
    }

    async fn read_named_transcode_sources(&self) {
        let queue = self.transcode_queue();
        while let Some(reading) = queue.next_source_read() {
            let job_id = reading.1.as_str();
            let settling = std::panic::AssertUnwindSafe(self.settle_transcode_plan(job_id));
            match settling.catch_unwind().await {
                Ok(SettledPlan::Renewed) => return,
                Ok(SettledPlan::NotToStart) => {}
                Err(panic) => {
                    let detail = panic_text(&*panic);
                    warn!(job_id, panic = %detail, "reading a transcode's source panicked; the job is tried again later");
                    let mut state = queue.state.lock().await;
                    if let Some(job) = state.jobs.get(job_id).cloned() {
                        self.wait_to_plan(&mut state, job, &AppError::Repository(detail))
                            .await;
                    }
                }
            }
        }
    }
}
