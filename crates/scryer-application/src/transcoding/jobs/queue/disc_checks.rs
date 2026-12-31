//! The checks of the discs that reads waiting for their disc find in their
//! drives: which run now, and what is not checked again yet.
//!
//! Held in memory only. A drive's generation counts from its worker's start
//! on some platforms, so what was found at one is forgotten when the worker
//! connects again. The waiting reads bound both maps.

use std::collections::HashMap;
use std::sync::{Arc, MutexGuard};
use std::time::Duration;

use tokio::time::Instant;

use super::super::OpticalRead;
use super::TranscodeQueue;

/// How long after each failed check of one disc it is checked again. After
/// the last, only a new insertion or connection is.
const AGAIN_AFTER_FAILURE: [Duration; 3] = [
    Duration::from_secs(30),
    Duration::from_secs(2 * 60),
    Duration::from_secs(10 * 60),
];

/// How long a check waits after its drive or worker could not take it.
const AGAIN_AFTER_BUSY: Duration = Duration::from_secs(30);

/// How long a read waits for a drive whose worker reports it reading or
/// loading, with no job of this queue there, before it ends: longer than
/// any inspection or preview may hold one.
const DRIVE_OCCUPIED_LIMIT: Duration = Duration::from_secs(60 * 60);

/// How a check ended, for whether the same disc is checked again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DiscCheckEnd {
    /// It found whose disc it is.
    Settled,
    /// The disc could not be read or understood.
    Failed,
    /// The worker or its drive could not take the check.
    Busy,
}

/// When a disc already checked is checked again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Again {
    Never,
    At(Instant),
    Now,
}

#[derive(Debug)]
struct Running {
    worker_id: String,
    drive_id: String,
    /// The worker connected again since the check began: what it finds says
    /// nothing about the generations the worker counts now.
    outdated: bool,
    /// Something waits for the drive, so the queue decides again once the
    /// check ends.
    waited_for: bool,
}

#[derive(Debug)]
struct Checked {
    worker_id: String,
    generation: u64,
    failures: usize,
    again: Again,
}

/// By the id of the read job that waits.
#[derive(Debug, Default)]
pub(super) struct DiscChecks {
    running: HashMap<String, Running>,
    checked: HashMap<String, Checked>,
    /// The reads whose drive is taken by something this queue does not know.
    occupied: HashMap<String, Occupied>,
}

#[derive(Debug)]
struct Occupied {
    /// When the read stops waiting for the drive.
    until: Instant,
    /// A pass was asked for once that time came.
    noted: bool,
}

/// A check under way: at most one per read and one per drive. Dropping it,
/// however the check ends, lets the next begin.
pub(super) struct DiscCheck {
    queue: Arc<TranscodeQueue>,
    job_id: String,
}

impl DiscCheck {
    /// Begin a check for `job_id`, unless one runs for it or on its drive.
    pub(super) fn begin(
        queue: Arc<TranscodeQueue>,
        job_id: &str,
        read: &OpticalRead,
    ) -> Option<Self> {
        if queue.waits_for_disc_check(&read.worker_id, &read.drive_id) {
            return None;
        }
        queue.disc_checks().running.insert(
            job_id.to_string(),
            Running {
                worker_id: read.worker_id.clone(),
                drive_id: read.drive_id.clone(),
                outdated: false,
                waited_for: false,
            },
        );
        Some(Self {
            queue,
            job_id: job_id.to_string(),
        })
    }

    /// Note how the check of the disc at `generation` ended.
    pub(super) fn ended(&self, generation: u64, end: DiscCheckEnd) {
        let mut checks = self.queue.disc_checks();
        let Some(running) = checks.running.get(&self.job_id) else {
            return;
        };
        if running.outdated {
            return;
        }
        let worker_id = running.worker_id.clone();
        let failures = checks
            .checked
            .get(&self.job_id)
            .filter(|checked| checked.generation == generation)
            .map_or(0, |checked| checked.failures);
        let now = Instant::now();
        let (failures, again) = match end {
            DiscCheckEnd::Settled => (failures, Again::Never),
            DiscCheckEnd::Busy => (failures, Again::At(now + AGAIN_AFTER_BUSY)),
            DiscCheckEnd::Failed => (
                failures.saturating_add(1),
                AGAIN_AFTER_FAILURE
                    .get(failures)
                    .map_or(Again::Never, |wait| Again::At(now + *wait)),
            ),
        };
        checks.checked.insert(
            self.job_id.clone(),
            Checked {
                worker_id,
                generation,
                failures,
                again,
            },
        );
    }
}

impl Drop for DiscCheck {
    fn drop(&mut self) {
        let ended = self.queue.disc_checks().running.remove(&self.job_id);
        // The time of the next check may be new, too.
        if ended.is_some_and(|running| running.waited_for) {
            self.queue.decide_disc_waits();
        } else {
            self.queue.ring();
        }
    }
}

impl TranscodeQueue {
    fn disc_checks(&self) -> MutexGuard<'_, DiscChecks> {
        self.disc_checks
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
    }

    /// Have the next pass decide again on the reads that wait for a disc.
    pub(super) fn decide_disc_waits(&self) {
        self.disc_reports
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        self.ring();
    }

    /// Whether the disc at `generation` is to be checked for `job_id`.
    pub(super) fn disc_unchecked(&self, job_id: &str, generation: u64) -> bool {
        self.disc_checks()
            .checked
            .get(job_id)
            .is_none_or(|checked| checked.generation != generation || checked.again == Again::Now)
    }

    /// Whether a check runs on the drive. The queue decides again when it
    /// ends.
    pub(super) fn waits_for_disc_check(&self, worker_id: &str, drive_id: &str) -> bool {
        let mut checks = self.disc_checks();
        let running = checks
            .running
            .values_mut()
            .find(|running| running.worker_id == worker_id && running.drive_id == drive_id);
        match running {
            Some(running) => {
                running.waited_for = true;
                true
            }
            None => false,
        }
    }

    /// Forget the checks for a read that waits no more.
    pub(super) fn forget_disc_check(&self, job_id: &str) {
        let mut checks = self.disc_checks();
        checks.checked.remove(job_id);
        checks.occupied.remove(job_id);
    }

    /// The read waits for a drive that something else reads. Whether it has
    /// waited as long as it may.
    pub(super) fn drive_stays_occupied(&self, job_id: &str) -> bool {
        let now = Instant::now();
        let mut checks = self.disc_checks();
        let occupied = checks
            .occupied
            .entry(job_id.to_string())
            .or_insert(Occupied {
                until: now + DRIVE_OCCUPIED_LIMIT,
                noted: false,
            });
        occupied.until <= now
    }

    /// The read waits for no such drive now.
    pub(super) fn drive_not_occupied(&self, job_id: &str) {
        self.disc_checks().occupied.remove(job_id);
    }

    /// The worker connected again: the discs in its drives are checked anew.
    pub(crate) fn note_optical_worker_connected(&self, worker_id: &str) {
        {
            let mut checks = self.disc_checks();
            checks
                .checked
                .retain(|_, checked| checked.worker_id != worker_id);
            for running in checks.running.values_mut() {
                if running.worker_id == worker_id {
                    running.outdated = true;
                }
            }
        }
        self.note_drives_reported(worker_id);
    }

    /// Let the discs whose next check is due by `now` be checked again, and
    /// the reads that waited for a taken drive long enough be decided.
    pub(super) fn note_due_disc_checks(&self, now: Instant) {
        let mut due = false;
        let mut checks = self.disc_checks();
        for checked in checks.checked.values_mut() {
            if matches!(checked.again, Again::At(at) if at <= now) {
                checked.again = Again::Now;
                due = true;
            }
        }
        for occupied in checks.occupied.values_mut() {
            if !occupied.noted && occupied.until <= now {
                occupied.noted = true;
                due = true;
            }
        }
        drop(checks);
        if due {
            self.disc_reports
                .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        }
    }

    /// Make every disc that waits for its next check due now.
    #[cfg(test)]
    pub(crate) fn disc_checks_are_due(&self) {
        for checked in self.disc_checks().checked.values_mut() {
            if matches!(checked.again, Again::At(_)) {
                checked.again = Again::Now;
            }
        }
        self.decide_disc_waits();
    }

    /// Make every read that waits for a taken drive have waited long enough.
    #[cfg(test)]
    pub(crate) fn drive_waits_are_over(&self) {
        for occupied in self.disc_checks().occupied.values_mut() {
            occupied.until = Instant::now();
        }
    }

    /// How long until a disc is due to be checked again, or a read has
    /// waited long enough for a taken drive.
    pub(crate) fn next_disc_check(&self, now: Instant) -> Option<Duration> {
        let checks = self.disc_checks();
        let again = checks
            .checked
            .values()
            .filter_map(|checked| match checked.again {
                Again::At(at) => Some(at),
                Again::Never | Again::Now => None,
            });
        let occupied = checks
            .occupied
            .values()
            .filter(|occupied| !occupied.noted)
            .map(|occupied| occupied.until);
        again
            .chain(occupied)
            .min()
            .map(|at| at.saturating_duration_since(now))
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::*;

    /// A check that ends without a word, as when its task is dropped or
    /// panics, leaves its read and drive free for the next.
    #[test]
    fn a_check_dropped_before_it_ended_lets_the_next_begin() {
        let queue = Arc::new(TranscodeQueue::default());
        let read = OpticalRead::new(
            "worker".into(),
            "drive-1".into(),
            String::new(),
            vec![],
            vec![],
        );
        let first = DiscCheck::begin(queue.clone(), "job-1", &read).expect("begun");
        assert!(DiscCheck::begin(queue.clone(), "job-1", &read).is_none());
        assert!(DiscCheck::begin(queue.clone(), "job-2", &read).is_none());
        drop(first);
        assert!(DiscCheck::begin(queue.clone(), "job-2", &read).is_some());
        assert!(queue.disc_unchecked("job-1", 4));
    }
}
