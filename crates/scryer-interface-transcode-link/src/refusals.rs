//! What is logged of the upload requests Scryer refuses.
//!
//! Every refused finish is a line of its own: a worker sends few, and each
//! one may end an upload. Refused blocks can come by the thousand, so an
//! upload has a line for its first one and then at most one every
//! [`REPEAT_EVERY`], each saying how many refusals it stands for. Lines name
//! the job, the target and the typed code; never a path.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

use scryer_transcode_link::api::Target;
use scryer_transcode_link::{ErrorKind, LinkError};
use tracing::warn;

use crate::gate::Gate;

/// The least time between two lines about one upload's refused blocks.
const REPEAT_EVERY: Duration = Duration::from_secs(60);
/// Most uploads whose refused blocks are counted at once. Past it the one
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
    )
    .then(|| error.detail())
}

/// Log a refused finish. `size` is what the finish said, when it was read.
pub fn finish_refused(
    worker_id: &str,
    job_id: &str,
    target: Target,
    size: Option<u64>,
    error: &LinkError,
) {
    let facts = target_facts(target);
    warn!(
        worker_id,
        job_id,
        target_kind = facts.kind,
        run = facts.run,
        target_index = facts.index,
        size,
        reason = error.code(),
        detail = words(error),
        "refused the finish of a transcode worker's upload"
    );
}

#[derive(Clone, PartialEq, Eq, Hash)]
struct Upload {
    worker: String,
    job: String,
    target: Target,
}

struct Refused {
    logged: Instant,
    /// Refusals no line has counted yet.
    unlogged: u64,
}

/// The refused blocks of each upload, counted so that few are logged.
pub struct RefusedBlocks {
    uploads: Mutex<HashMap<Upload, Refused>>,
    first_lines: Gate,
}

impl Default for RefusedBlocks {
    fn default() -> Self {
        Self {
            uploads: Mutex::default(),
            first_lines: Gate::new(FIRST_LINES_PER_SECOND, FIRST_LINE_BURST),
        }
    }
}

impl RefusedBlocks {
    fn lock(&self) -> MutexGuard<'_, HashMap<Upload, Refused>> {
        self.uploads
            .lock()
            .unwrap_or_else(|error| error.into_inner())
    }

    /// Count a refused block, and log it when its upload is due a line.
    pub fn refused(&self, worker_id: &str, job_id: &str, target: Target, error: &LinkError) {
        let Some(blocks) = self.count(worker_id, job_id, target, Instant::now()) else {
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

    /// The upload's finish was answered: log the refusals no line counted.
    pub fn finished(&self, worker_id: &str, job_id: &str, target: Target) {
        let blocks = self.take(worker_id, job_id, target);
        if blocks == 0 {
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
            "more blocks of a transcode worker's upload were refused before its finish"
        );
    }

    /// Count one refusal as of `now`. Returns how many refusals the line to
    /// write now stands for, or `None` when none is due.
    fn count(&self, worker: &str, job: &str, target: Target, now: Instant) -> Option<u64> {
        let upload = Upload {
            worker: worker.to_owned(),
            job: job.to_owned(),
            target,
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
    fn take(&self, worker: &str, job: &str, target: Target) -> u64 {
        self.lock()
            .remove(&Upload {
                worker: worker.to_owned(),
                job: job.to_owned(),
                target,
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
        let blocks = RefusedBlocks::default();
        let start = Instant::now();
        assert_eq!(blocks.count(WORKER, JOB, FILE, start), Some(1));
        for second in 1..60 {
            let now = start + Duration::from_secs(second);
            assert_eq!(blocks.count(WORKER, JOB, FILE, now), None);
        }
        let minute = start + REPEAT_EVERY;
        assert_eq!(blocks.count(WORKER, JOB, FILE, minute), Some(60));
        // Another file of the job has its own first line.
        let other = Target::Disc { run: 1, index: 4 };
        assert_eq!(blocks.count(WORKER, JOB, other, minute), Some(1));
        // The finish takes what no line counted, once.
        assert_eq!(blocks.count(WORKER, JOB, FILE, minute), None);
        assert_eq!(blocks.count(WORKER, JOB, FILE, minute), None);
        assert_eq!(blocks.take(WORKER, JOB, FILE), 2);
        assert_eq!(blocks.take(WORKER, JOB, FILE), 0);
    }

    #[test]
    fn many_uploads_refused_at_once_are_bounded_in_lines_and_in_memory() {
        let blocks = RefusedBlocks::default();
        let start = Instant::now();
        let lines = (0..1000)
            .filter(|&index| {
                blocks
                    .count(WORKER, JOB, Target::Disc { run: 1, index }, start)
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
