//! What is logged of the upload requests Scryer refuses.
//!
//! Refused blocks can come by the thousand, and a worker may send a refused
//! finish again without end. An upload has a line for the first of each and
//! then at most one every [`REPEAT_EVERY`], each saying how many refusals it
//! stands for. What no line counted is said when the upload is finished, or
//! in one line for the whole job when its lease ends first. Lines name the job, the target and
//! the typed code; never a path.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use scryer_transcode_link::api::Target;
use scryer_transcode_link::{ErrorKind, LinkError};
use tracing::warn;

use crate::gate::Gate;

/// The least time between two lines about one upload's refused blocks, or
/// its refused finishes.
const REPEAT_EVERY: Duration = Duration::from_secs(60);
/// Most such counts kept at once. Past it the one
/// logged longest ago is forgotten.
const COUNTED_UPLOADS: usize = 256;
/// First lines per second over all uploads, and the burst allowed above it.
const FIRST_LINES_PER_SECOND: f64 = 1.0;
const FIRST_LINE_BURST: f64 = 32.0;

/// A target as a log line names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TargetFacts {
    pub kind: &'static str,
    pub run: u32,
    pub index: Option<u32>,
}

pub fn target_facts(target: Target) -> TargetFacts {
    let (kind, index) = match target {
        Target::Video { index, .. } => ("video", Some(index)),
        Target::Side { .. } => ("side", None),
        Target::CompareSource { .. } => ("compare_source", None),
        Target::CompareEncode { .. } => ("compare_encode", None),
        Target::Navigation { .. } => ("navigation", None),
        Target::MenuPages { .. } => ("menu_pages", None),
        Target::EarlyPreview { index, .. } => ("early_preview", Some(index)),
        Target::Disc { index, .. } => ("disc", Some(index)),
        Target::Still { index, .. } => ("still", Some(index)),
        Target::Clip { .. } => ("clip", None),
        Target::Title { index, .. } => ("title", Some(index)),
    };
    TargetFacts {
        kind,
        run: target.run(),
        index,
    }
}

/// The refusal's own words, for a line: only of the kinds whose words are
/// written here or in the link, around numbers. The others may quote what
/// the worker sent.
fn words(error: &LinkError) -> Option<&str> {
    matches!(
        error.kind(),
        ErrorKind::Busy
            | ErrorKind::BodyTooLarge
            | ErrorKind::Io
            | ErrorKind::UploadMismatch
            | ErrorKind::UploadOffset
            | ErrorKind::UploadQuota
            | ErrorKind::ChunkMismatch
            | ErrorKind::UploadIncomplete
            | ErrorKind::StoreFull
            | ErrorKind::StoreFailed
    )
    .then(|| error.detail())
}

/// What of an upload was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Asked {
    Block,
    Finish,
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Upload {
    worker: String,
    job: String,
    target: Target,
    asked: Asked,
}

struct Refused {
    logged: Instant,
    /// Refusals no line has counted yet.
    unlogged: u64,
}

/// Refusals of a job no line counted when its lease ended.
#[derive(Debug, Default, PartialEq, Eq)]
struct Uncounted {
    blocks: u64,
    finishes: u64,
}

/// The refused blocks and finishes of each upload, counted so that few are
/// logged.
pub struct Refusals {
    uploads: Mutex<HashMap<Upload, Refused>>,
    first_lines: Gate,
}

impl Default for Refusals {
    fn default() -> Self {
        Self {
            uploads: Mutex::default(),
            first_lines: Gate::new(FIRST_LINES_PER_SECOND, FIRST_LINE_BURST),
        }
    }
}

impl Refusals {
    fn lock(&self) -> MutexGuard<'_, HashMap<Upload, Refused>> {
        self.uploads
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    /// Count a refused block, and log it when its upload is due a line.
    pub fn block(&self, worker_id: &str, job_id: &str, target: Target, error: &LinkError) {
        let Some(blocks) = self.count(worker_id, job_id, target, Asked::Block, Instant::now())
        else {
            return;
        };
        let facts = target_facts(target);
        warn!(
            worker_id,
            job_id,
            target_kind = facts.kind,
            run = facts.run,
            target_index = facts.index,
            blocks,
            reason = error.code(),
            detail = words(error),
            "refused blocks of a transcode worker's upload"
        );
    }

    /// Count a refused finish, of an upload with a lease or without, and log
    /// it when a line is due. `size` is what the finish said, when it was
    /// read.
    pub fn finish(
        &self,
        worker_id: &str,
        job_id: &str,
        target: Target,
        size: Option<u64>,
        error: &LinkError,
    ) {
        let Some(finishes) = self.count(worker_id, job_id, target, Asked::Finish, Instant::now())
        else {
            return;
        };
        let facts = target_facts(target);
        warn!(
            worker_id,
            job_id,
            target_kind = facts.kind,
            run = facts.run,
            target_index = facts.index,
            size,
            finishes,
            reason = error.code(),
            detail = words(error),
            "refused the finish of a transcode worker's upload"
        );
    }

    /// The upload's finish was answered: log the refused blocks no line
    /// counted, and once it was `accepted` the refused finishes too.
    pub fn finished(&self, worker_id: &str, job_id: &str, target: Target, accepted: bool) {
        let blocks = self.take(worker_id, job_id, target, Asked::Block);
        let finishes = if accepted {
            self.take(worker_id, job_id, target, Asked::Finish)
        } else {
            0
        };
        if blocks == 0 && finishes == 0 {
            return;
        }
        let facts = target_facts(target);
        warn!(
            worker_id,
            job_id,
            target_kind = facts.kind,
            run = facts.run,
            target_index = facts.index,
            blocks,
            finishes,
            "more of a transcode worker's upload was refused before its finish"
        );
    }

    /// The job's lease ended: log the refusals of its unfinished uploads that
    /// no line counted, in one line for them all.
    pub fn job_ended(&self, worker_id: &str, job_id: &str) {
        let (uploads, Uncounted { blocks, finishes }) = self.take_job(worker_id, job_id);
        if uploads == 0 {
            return;
        }
        warn!(
            worker_id,
            job_id,
            uploads,
            blocks,
            finishes,
            "more of a transcode worker's uploads was refused before their job ended"
        );
    }

    /// Stop counting the job's uploads; returns how many counts of them had
    /// refusals no line counted, and those refusals.
    fn take_job(&self, worker: &str, job: &str) -> (usize, Uncounted) {
        self.lock()
            .extract_if(|upload, _| upload.worker == worker && upload.job == job)
            .filter(|(_, refused)| refused.unlogged > 0)
            .fold(
                (0, Uncounted::default()),
                |(uploads, mut all), (upload, refused)| {
                    let count = match upload.asked {
                        Asked::Block => &mut all.blocks,
                        Asked::Finish => &mut all.finishes,
                    };
                    *count = count.saturating_add(refused.unlogged);
                    (uploads + 1, all)
                },
            )
    }

    /// Refusals of the job no line has counted yet.
    #[cfg(test)]
    pub fn unlogged(&self, worker: &str, job: &str) -> u64 {
        self.lock()
            .iter()
            .filter(|(upload, _)| upload.worker == worker && upload.job == job)
            .map(|(_, refused)| refused.unlogged)
            .sum()
    }

    /// Count one refusal as of `now`. Returns how many refusals the line to
    /// write now stands for, or `None` when none is due.
    fn count(
        &self,
        worker: &str,
        job: &str,
        target: Target,
        asked: Asked,
        now: Instant,
    ) -> Option<u64> {
        let upload = Upload {
            worker: worker.to_owned(),
            job: job.to_owned(),
            target,
            asked,
        };
        let mut uploads = self.lock();
        if let Some(refused) = uploads.get_mut(&upload) {
            refused.unlogged = refused.unlogged.saturating_add(1);
            if now.saturating_duration_since(refused.logged) < REPEAT_EVERY {
                return None;
            }
            refused.logged = now;
            return Some(std::mem::take(&mut refused.unlogged));
        }
        if uploads.len() >= COUNTED_UPLOADS
            && let Some(oldest) = uploads
                .iter()
                .min_by_key(|(_, refused)| refused.logged)
                .map(|(upload, _)| upload.clone())
        {
            uploads.remove(&oldest);
        }
        let due = self.first_lines.take(now);
        uploads.insert(
            upload,
            Refused {
                logged: now,
                unlogged: u64::from(!due),
            },
        );
        due.then_some(1)
    }

    /// Stop counting the upload; returns the refusals no line counted.
    fn take(&self, worker: &str, job: &str, target: Target, asked: Asked) -> u64 {
        self.lock()
            .remove(&Upload {
                worker: worker.to_owned(),
                job: job.to_owned(),
                target,
                asked,
            })
            .map_or(0, |refused| refused.unlogged)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const WORKER: &str = "worker-a";
    const JOB: &str = "job-a";
    const FILE: Target = Target::Disc { run: 1, index: 3 };

    #[test]
    fn an_uploads_refused_blocks_are_logged_first_then_once_a_minute_with_their_count() {
        let blocks = Refusals::default();
        let start = Instant::now();
        assert_eq!(
            blocks.count(WORKER, JOB, FILE, Asked::Block, start),
            Some(1)
        );
        for second in 1..60 {
            let now = start + Duration::from_secs(second);
            assert_eq!(blocks.count(WORKER, JOB, FILE, Asked::Block, now), None);
        }
        let minute = start + REPEAT_EVERY;
        assert_eq!(
            blocks.count(WORKER, JOB, FILE, Asked::Block, minute),
            Some(60)
        );
        // Another file of the job has its own first line.
        let other = Target::Disc { run: 1, index: 4 };
        assert_eq!(
            blocks.count(WORKER, JOB, other, Asked::Block, minute),
            Some(1)
        );
        // The finish takes what no line counted, once.
        assert_eq!(blocks.count(WORKER, JOB, FILE, Asked::Block, minute), None);
        assert_eq!(blocks.count(WORKER, JOB, FILE, Asked::Block, minute), None);
        assert_eq!(blocks.take(WORKER, JOB, FILE, Asked::Block), 2);
        assert_eq!(blocks.take(WORKER, JOB, FILE, Asked::Block), 0);
    }

    #[test]
    fn what_no_line_counted_is_taken_once_for_the_whole_job_when_it_ends() {
        let blocks = Refusals::default();
        let now = Instant::now();
        let file = |index| Target::Disc { run: 1, index };
        for (job, index, refused) in [(JOB, 0, 3), (JOB, 1, 5), (JOB, 2, 1), ("job-b", 0, 4)] {
            for _ in 0..refused {
                blocks.count(WORKER, job, file(index), Asked::Block, now);
            }
        }
        let left = |blocks| Uncounted {
            blocks,
            finishes: 0,
        };
        assert_eq!(blocks.take_job("worker-b", JOB), (0, left(0)));
        // Each upload's first refusal had its own line; the third upload had
        // no other.
        assert_eq!(blocks.take_job(WORKER, JOB), (2, left(2 + 4)));
        assert_eq!(blocks.take_job(WORKER, JOB), (0, left(0)));
        assert_eq!(blocks.take_job(WORKER, "job-b"), (1, left(3)));
        assert!(blocks.lock().is_empty());
    }

    #[test]
    fn a_finish_refused_again_and_again_is_counted_apart_from_the_blocks() {
        let refusals = Refusals::default();
        let start = Instant::now();
        let finish = |now| refusals.count(WORKER, JOB, FILE, Asked::Finish, now);
        assert_eq!(finish(start), Some(1));
        for _ in 0..500 {
            assert_eq!(finish(start), None);
        }
        assert_eq!(finish(start + REPEAT_EVERY), Some(501));
        // The upload's blocks have their own first line.
        for due in [Some(1), None] {
            assert_eq!(refusals.count(WORKER, JOB, FILE, Asked::Block, start), due);
        }
        assert_eq!(finish(start + REPEAT_EVERY), None);
        // Refused, the finish goes on being counted; accepted, it is over.
        refusals.finished(WORKER, JOB, FILE, false);
        assert_eq!(refusals.unlogged(WORKER, JOB), 1);
        refusals.finished(WORKER, JOB, FILE, true);
        assert!(refusals.lock().is_empty());
        assert_eq!(finish(start), Some(1));
        assert_eq!(finish(start), None);
        assert_eq!(
            refusals.take_job(WORKER, JOB),
            (
                1,
                Uncounted {
                    blocks: 0,
                    finishes: 1
                }
            )
        );
    }

    #[test]
    fn many_uploads_refused_at_once_are_bounded_in_lines_and_in_memory() {
        let blocks = Refusals::default();
        let start = Instant::now();
        let lines = (0..1000)
            .filter(|&index| {
                blocks
                    .count(
                        WORKER,
                        JOB,
                        Target::Disc { run: 1, index },
                        Asked::Block,
                        start,
                    )
                    .is_some()
            })
            .count();
        assert_eq!(lines, FIRST_LINE_BURST as usize);
        assert_eq!(blocks.lock().len(), COUNTED_UPLOADS);
    }

    #[test]
    fn a_line_names_the_targets_kind_run_and_index() {
        assert_eq!(
            target_facts(FILE),
            TargetFacts {
                kind: "disc",
                run: 1,
                index: Some(3)
            }
        );
        assert_eq!(
            target_facts(Target::Side { run: 2 }),
            TargetFacts {
                kind: "side",
                run: 2,
                index: None
            }
        );
    }

    #[test]
    fn a_body_that_did_not_decode_is_not_quoted() {
        let quoting = LinkError::new(ErrorKind::ReportInvalid, "invalid type: \"synthetic\"");
        assert_eq!(words(&quoting), None);
        let mismatch = LinkError::new(ErrorKind::UploadMismatch, "synthetic mismatch");
        assert_eq!(words(&mismatch), Some("synthetic mismatch"));
    }
}
