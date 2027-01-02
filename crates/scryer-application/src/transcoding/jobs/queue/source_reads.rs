//! Reads the sources of queued jobs whose plans must be renewed, beside the
//! dispatcher: a pass names the jobs whose turn it is, and up to
//! [`MAX_SOURCE_READS`] tasks read them one after the other. A task whose
//! job is refused or waits goes on to the next one named, so a run of such
//! jobs costs no pass each; it stops at the first job that can start, or
//! when none is left, and rings the dispatcher once.
//!
//! Every read of a source, for a queued job or for someone who asks, holds
//! one of [`MAX_SOURCE_READS`] permits until the read itself ends, which may
//! be long after its reader gave up on it: a share can list its folders and
//! hang on a read. Such a read takes a reader's place, and no other is
//! started in the library folder it hangs in, so this path never holds more
//! of the analyzer than its permits.
//!
//! The tasks belong to the queue: the dispatcher stops them when it stops.

use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration as StdDuration;

use futures_util::FutureExt;
use tokio::time::Instant;
use tracing::warn;

use super::super::TranscodeJobState;
use super::source_analysis::SettledPlan;
use super::source_wait::RoundRoots;
use super::{TranscodeQueue, panic_text};
use crate::{
    AnalysisStart, AppError, AppResult, AppUseCase, MediaAnalysisOutcome, MediaSourceUnreadable,
    MediaSourceUnreadableCause,
};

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
    /// What the reads of those jobs share of the library folders.
    round: Arc<RoundRoots>,
    /// When a job no worker can run may next be read while other jobs want
    /// the readers: one a recheck.
    unplaceable_after: Option<Instant>,
    /// The reads under way, each until the read itself ends.
    analyses: tokio::task::JoinSet<()>,
    /// The same reads by number, with whether someone still waits for them.
    under_way: HashMap<u64, Awaited>,
    last_read: u64,
    permits: ReadPermits,
}

/// One permit for each read that may be under way.
struct ReadPermits(Arc<tokio::sync::Semaphore>);

impl Default for ReadPermits {
    fn default() -> Self {
        Self(Arc::new(tokio::sync::Semaphore::new(MAX_SOURCE_READS)))
    }
}

/// Whether someone still waits for a read under way.
enum Awaited {
    Yes,
    /// Given up. A read that had begun on the file hangs in the folder
    /// given, where no other read is started until it ends.
    No {
        hangs_in: Option<PathBuf>,
    },
}

/// Why a source is not read now.
enum NotReadNow {
    /// A read under the same library folder hangs.
    FolderHangs,
    /// Every permit is held by a read nobody waits for any more.
    NoReader,
}

impl NotReadNow {
    fn unreadable(self) -> MediaSourceUnreadable {
        match self {
            Self::FolderHangs => MediaSourceUnreadable {
                cause: MediaSourceUnreadableCause::TimedOut,
                message: "an earlier read in the same library folder has not ended".to_string(),
            },
            Self::NoReader => MediaSourceUnreadable {
                cause: MediaSourceUnreadableCause::ReadersBusy,
                message: "no reader for media files was free in time".to_string(),
            },
        }
    }
}

impl SourceReads {
    /// The folders reads nobody waits for any more hang in.
    pub(super) fn hung_in(&self) -> impl Iterator<Item = &Path> {
        self.under_way.values().filter_map(|awaited| match awaited {
            Awaited::No { hangs_in } => hangs_in.as_deref(),
            Awaited::Yes => None,
        })
    }

    /// Whether a read nobody waits for any more hangs in a folder `path` is
    /// under.
    pub(super) fn hangs_over(&self, path: &Path) -> bool {
        self.hung_in().any(|folder| path.starts_with(folder))
    }

    /// The readers not taken by a read nobody waits for any more.
    fn free_readers(&self) -> usize {
        let given_up = self
            .under_way
            .values()
            .filter(|awaited| matches!(awaited, Awaited::No { .. }))
            .count();
        MAX_SOURCE_READS.saturating_sub(given_up)
    }

    /// Whether `path` may be read now, once a permit is had.
    fn may_read(&self, path: &Path) -> Result<(), NotReadNow> {
        if self.hangs_over(path) {
            Err(NotReadNow::FolderHangs)
        } else if self.free_readers() == 0 {
            Err(NotReadNow::NoReader)
        } else {
            Ok(())
        }
    }
}

/// A read under way, held by its task: when the read ends, its permit is
/// given back and, if nobody waited for it any more, the dispatcher is rung.
struct UnderWay {
    queue: Arc<TranscodeQueue>,
    id: u64,
    _permit: tokio::sync::OwnedSemaphorePermit,
}

impl Drop for UnderWay {
    fn drop(&mut self) {
        let ended = self.queue.source_reads().under_way.remove(&self.id);
        if matches!(ended, Some(Awaited::No { .. })) {
            self.queue.ring();
        }
    }
}

/// Someone waiting for a read. Dropped before the read ends, it leaves the
/// read as one nobody waits for.
struct Waiter {
    queue: Arc<TranscodeQueue>,
    id: u64,
}

impl Waiter {
    /// Say the read hangs in `folder`, as it had begun and did not end.
    fn note_hanging_in(&self, folder: PathBuf) {
        if let Some(awaited) = self.queue.source_reads().under_way.get_mut(&self.id) {
            *awaited = Awaited::No {
                hangs_in: Some(folder),
            };
        }
    }
}

impl Drop for Waiter {
    fn drop(&mut self) {
        if let Some(awaited @ Awaited::Yes) = self.queue.source_reads().under_way.get_mut(&self.id)
        {
            *awaited = Awaited::No { hangs_in: None };
        }
    }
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
    /// Whether other jobs want the readers, so that jobs no worker can run
    /// are read one a recheck.
    pub(super) contended: bool,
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

/// A job whose source is being read, in the round of the pass that named it.
struct Reading {
    queue: Arc<TranscodeQueue>,
    job_id: String,
    round: Arc<RoundRoots>,
}

impl Drop for Reading {
    fn drop(&mut self) {
        self.queue.source_reads().reading.remove(&self.job_id);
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

    /// Whether a job no worker can run may be read now although other jobs
    /// want the readers: one is read each [`super::SCRATCH_RECHECK`].
    pub(super) fn may_read_unplaceable(&self) -> bool {
        self.source_reads()
            .unplaceable_after
            .is_none_or(|after| after <= Instant::now())
    }

    /// The readers jobs can have: all but those taken by reads nobody waits
    /// for any more.
    pub(super) fn free_source_readers(&self) -> usize {
        self.source_reads().free_readers()
    }

    fn next_source_read(self: &Arc<Self>) -> Option<Reading> {
        if self.stopping.load(std::sync::atomic::Ordering::SeqCst) {
            return None;
        }
        let mut reads = self.source_reads();
        let job_id = reads.named.pop_front()?;
        reads.reading.insert(job_id.clone());
        Some(Reading {
            queue: self.clone(),
            job_id,
            round: reads.round.clone(),
        })
    }

    /// Stop the reads under way and wait until they have.
    pub(crate) async fn stop_source_reads(&self) {
        let mut tasks = {
            let mut reads = self.source_reads();
            reads.named.clear();
            std::mem::take(&mut reads.tasks)
        };
        tasks.shutdown().await;
        let mut analyses = std::mem::take(&mut self.source_reads().analyses);
        analyses.shutdown().await;
    }

    /// Note a read given up on that hangs in `folder`.
    #[cfg(test)]
    pub(crate) fn note_read_hangs_in(&self, folder: &Path) {
        let mut reads = self.source_reads();
        reads.last_read += 1;
        let id = reads.last_read;
        reads.under_way.insert(
            id,
            Awaited::No {
                hangs_in: Some(folder.to_path_buf()),
            },
        );
    }

    /// Wait for the analyses under way to end, given up or not.
    #[cfg(test)]
    pub(crate) async fn source_analyses_done(&self) {
        let mut analyses = std::mem::take(&mut self.source_reads().analyses);
        while analyses.join_next().await.is_some() {}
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
    /// [`MediaAnalyzer::analyze_file`](crate::MediaAnalyzer::analyze_file)
    /// for a transcode's source in the library, waited for until `limit`. The
    /// read goes on when that passes, holding its permit until it ends.
    pub(super) async fn analyze_transcode_source(
        &self,
        path: PathBuf,
        limit: StdDuration,
    ) -> AppResult<MediaAnalysisOutcome> {
        let queue = self.transcode_queue();
        let deadline = Instant::now() + limit;
        let permits = {
            let reads = queue.source_reads();
            if let Err(why) = reads.may_read(&path) {
                return Ok(MediaAnalysisOutcome::Unreadable(why.unreadable()));
            }
            reads.permits.0.clone()
        };
        let Ok(Ok(permit)) = tokio::time::timeout_at(deadline, permits.acquire_owned()).await
        else {
            return Ok(MediaAnalysisOutcome::Unreadable(
                NotReadNow::NoReader.unreadable(),
            ));
        };
        let start = AnalysisStart::default();
        let (answer, answered) = tokio::sync::oneshot::channel();
        let waiter = {
            let mut reads = queue.source_reads();
            // A read may have come to hang there while this one waited.
            if let Err(why) = reads.may_read(&path) {
                return Ok(MediaAnalysisOutcome::Unreadable(why.unreadable()));
            }
            while reads.analyses.try_join_next().is_some() {}
            reads.last_read += 1;
            let id = reads.last_read;
            reads.under_way.insert(id, Awaited::Yes);
            let under_way = UnderWay {
                queue: queue.clone(),
                id,
                _permit: permit,
            };
            let analyzer = self.services.library.media_analyzer.clone();
            let (path, start) = (path.clone(), start.clone());
            reads.analyses.spawn(async move {
                let outcome = analyzer.analyze_file_noting_start(path, &start).await;
                drop(under_way);
                // Nobody waits for it any more when this fails.
                let _ = answer.send(outcome);
            });
            Waiter {
                queue: queue.clone(),
                id,
            }
        };
        match tokio::time::timeout_at(deadline, answered).await {
            Ok(Ok(outcome)) => outcome,
            Ok(Err(_)) => Err(AppError::Repository(
                "the analysis of a transcode's source ended without an answer".to_string(),
            )),
            Err(_) if start.begun() => {
                let folder = match self.library_root_of(&path).await {
                    Ok(root) => root,
                    Err(error) => {
                        warn!(error = %error, "could not read the library folders of a source that hangs");
                        None
                    }
                };
                warn!(
                    limit_secs = limit.as_secs(),
                    "reading a transcode's source did not end in time; nothing else is read in its library folder until it does"
                );
                waiter.note_hanging_in(folder.unwrap_or(path));
                Ok(MediaAnalysisOutcome::Unreadable(MediaSourceUnreadable {
                    cause: MediaSourceUnreadableCause::TimedOut,
                    message: format!("the analysis did not end within {} s", limit.as_secs()),
                }))
            }
            Err(_) => Ok(MediaAnalysisOutcome::Unreadable(
                NotReadNow::NoReader.unreadable(),
            )),
        }
    }

    /// Hand the jobs a pass named to the readers, in place of those an
    /// earlier pass named, and start a reader for each job a worker is kept
    /// for, up to [`MAX_SOURCE_READS`].
    pub(super) fn read_transcode_sources(&self, wanted: WantedReads) {
        let queue = self.transcode_queue();
        let mut reads = queue.source_reads();
        while reads.tasks.try_join_next().is_some() {}
        let wanted_readers = (wanted.kept_workers + usize::from(wanted.unplaceable.is_some()))
            .min(reads.free_readers());
        reads.named.clear();
        if wanted_readers == 0 {
            return;
        }
        if wanted.unplaceable.is_some() && wanted.contended {
            reads.unplaceable_after = Some(Instant::now() + super::SCRATCH_RECHECK);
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
        reads.round = Arc::default();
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
            let job_id = reading.job_id.as_str();
            let settling =
                std::panic::AssertUnwindSafe(self.settle_transcode_plan(job_id, &reading.round));
            match settling.catch_unwind().await {
                Ok(SettledPlan::Renewed) => return,
                Ok(SettledPlan::NotToStart) => {}
                Err(panic) => {
                    let detail = panic_text(&*panic);
                    warn!(job_id, panic = %detail, "reading a transcode's source panicked; the job is tried again later");
                    let mut state = queue.state.lock().await;
                    // One paused, cancelled or planned meanwhile is left as
                    // it is.
                    let job = state
                        .jobs
                        .get(job_id)
                        .filter(|job| {
                            job.state == TranscodeJobState::Queued
                                && super::source_analysis::plan_is_provisional(job)
                        })
                        .cloned();
                    if let Some(job) = job {
                        self.wait_to_plan(&mut state, job, &AppError::Repository(detail))
                            .await;
                    }
                }
            }
        }
    }
}
