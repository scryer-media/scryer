//! Room in Scryer's scratch for a job's run. A run's pieces are written to
//! scratch, and its join then writes the output beside them, so before a
//! job starts the dispatcher checks that scratch has room for both: the
//! source's size twice, an encode's output never being larger than what it
//! reads, plus the floor. A job that does not fit stays queued, records the
//! bytes it needs and the bytes free, and is checked again when scratch may
//! have room: when a run, a join or a disc title gives room back, and at
//! the recheck that waiting joins use.
//!
//! A running job holds that room until it leaves its run: what it has not
//! yet uploaded of it, as its pieces fill the rest. Every space check counts
//! the room other jobs hold as used.
//!
//! The free space is read once per dispatch pass that would start a job,
//! with the queue lock released.

use std::path::{Path, PathBuf};

use tracing::{debug, warn};

use super::super::{TranscodeJob, TranscodeJobState};
use super::{QueueState, TranscodeQueue, is_run_piece_name};
use crate::AppUseCase;
use crate::disk::Disk;

/// The free bytes of the scratch volume as a dispatch pass read them.
#[derive(Clone, Copy, Debug)]
pub(super) enum ScratchRead {
    /// Not read yet in this pass.
    Unread,
    /// The read failed: starts go on, and the writes themselves report.
    Failed,
    Free(u64),
}

/// What a job's start finds of the room it needs in scratch.
pub(super) enum StartRoom {
    Fits,
    /// The pass has not read the free space yet.
    Read,
    Short {
        available: u64,
        required: u64,
    },
}

/// The bytes a run of `job` may write to scratch: its pieces and its join's
/// output, each at most the source's size. A disc job holds the room for
/// its title through its own reservation, so it needs none here, except a
/// DVD title's first copy: it keeps every item's piece beside the title's
/// file, so its start waits until scratch has room for all of them. A title
/// its worker makes and encodes sends its pieces as any job does, the first
/// of them right after the title is made.
pub(super) fn run_scratch_need(job: &TranscodeJob) -> Option<u64> {
    if let Some(disc) = job.disc.as_ref() {
        if disc.is_worker_title() {
            return Some(disc.total_bytes().saturating_mul(2));
        }
        let first_dvd_copy = disc.dvd.is_some()
            && disc.stage == super::super::disc::DiscStage::Remux
            && disc.copied_items() == 0
            && disc.appended == 0;
        return first_dvd_copy.then(|| disc.scratch_need());
    }
    Some(job.source_size.saturating_mul(2))
}

/// The room a running job holds: what its run may still write, as the
/// pieces it uploaded already fill the rest.
fn run_scratch_held(job: &TranscodeJob) -> Option<u64> {
    if job.state != TranscodeJobState::Running {
        return None;
    }
    let need = run_scratch_need(job)?;
    let uploaded = job
        .ledger
        .pieces
        .iter()
        .filter(|piece| piece.run == job.run)
        .fold(0u64, |sum, piece| sum.saturating_add(piece.size));
    Some(need.saturating_sub(uploaded))
}

impl TranscodeQueue {
    /// Keep a job's room for its run in step with the job after a change to
    /// it: held while it runs, given back when it leaves its run. Room that
    /// goes rechecks what waits for it.
    pub(super) fn note_run_scratch(&self, job: &TranscodeJob) {
        let held = run_scratch_held(job);
        let before = {
            let mut waits = self.scratch_waits();
            match held {
                Some(bytes) => waits.runs.insert(job.id.clone(), bytes),
                None => waits.runs.remove(&job.id),
            }
        };
        if before.is_some() && held.is_none() {
            self.recheck_scratch();
        }
    }

    /// Have the recheck ring the dispatcher for jobs whose start waits for
    /// room in scratch.
    pub(super) fn wait_to_start_for_scratch(&self, job_id: &str) -> bool {
        let mut waits = self.scratch_waits();
        waits.starts.insert(job_id.to_string());
        let start = !waits.waiter;
        waits.waiter = true;
        #[cfg(test)]
        if start {
            waits.waiters_started += 1;
        }
        start
    }

    /// The room each running job holds for its run, by job.
    #[cfg(test)]
    pub(crate) fn run_scratch_held_by(&self, job_id: &str) -> Option<u64> {
        self.scratch_waits().runs.get(job_id).copied()
    }

    /// The jobs whose start waits for room in scratch.
    #[cfg(test)]
    pub(crate) fn starts_waiting_for_scratch(&self) -> Vec<String> {
        self.scratch_waits().starts.iter().cloned().collect()
    }
}

impl AppUseCase {
    /// The scratch volume's free bytes for a dispatch pass, read with the
    /// queue lock released.
    pub(super) async fn read_scratch_for_starts(&self) -> ScratchRead {
        let Some(scratch) = self.transcode_scratch() else {
            return ScratchRead::Failed;
        };
        match self.transcode_scratch_free(scratch).await {
            Some(free) => ScratchRead::Free(free),
            None => ScratchRead::Failed,
        }
    }

    /// Whether `job` has room in scratch to start, by the pass's read.
    pub(super) fn start_scratch_room(&self, job: &TranscodeJob, read: ScratchRead) -> StartRoom {
        let (Some(_), Some(need)) = (self.transcode_scratch(), run_scratch_need(job)) else {
            return StartRoom::Fits;
        };
        let free = match read {
            ScratchRead::Unread => return StartRoom::Read,
            ScratchRead::Failed => return StartRoom::Fits,
            ScratchRead::Free(free) => free,
        };
        let required = need.saturating_add(self.services.config.transcode_scratch_floor);
        let available = free.saturating_sub(self.transcode_queue().scratch_reserved_except(None));
        if available < required {
            StartRoom::Short {
                available,
                required,
            }
        } else {
            StartRoom::Fits
        }
    }

    /// A queued job that has no room in scratch to start: record the bytes
    /// it needs and the bytes free, once, and have it checked again when
    /// scratch may have room.
    pub(super) async fn hold_start_for_scratch(
        &self,
        state: &mut QueueState,
        job: TranscodeJob,
        available: u64,
        required: u64,
    ) -> crate::AppResult<()> {
        let queue = self.transcode_queue();
        let job_id = job.id.clone();
        self.note_transcode_scratch_wait(state, job, Some((available, required)))
            .await?;
        if queue.wait_to_start_for_scratch(&job_id) {
            let app = self.clone();
            tokio::spawn(async move { app.recheck_transcode_scratch_waits().await });
        }
        Ok(())
    }
}

/// Remove the upload files earlier runs of a job left unfinished in its
/// scratch folder, `<scratch>/<job id>/r<run>-*.part` for runs before
/// `run`. A new run never writes to them. The previous run's side stream
/// upload is left too: the new run's start adopts it or removes it itself.
/// Committed pieces, the current run's uploads and every other name are
/// left alone, and a link is never followed.
pub(super) async fn clear_earlier_run_parts(scratch: Option<&Path>, job_id: &str, run: u32) {
    let Some(root) = scratch else {
        return;
    };
    if run <= 1 || !crate::transcoding::driven::plain_job_id(job_id) {
        return;
    }
    let dir: PathBuf = root.join(job_id);
    if dir.parent() != Some(root) || !super::inside_transcode_scratch(root, &dir) {
        return;
    }
    let _ = tokio::task::spawn_blocking(move || clear_earlier_run_parts_blocking(&dir, run)).await;
}

/// The run an unfinished upload of a piece belongs to, by its name.
fn part_run(name: &str) -> Option<u32> {
    if !name.ends_with(".part") || !is_run_piece_name(name) {
        return None;
    }
    name.strip_prefix('r')?.split_once('-')?.0.parse().ok()
}

/// Whether `name` is an earlier run's unfinished upload that a start of
/// `run` clears.
fn cleared_before(name: &str, run: u32) -> bool {
    part_run(name).is_some_and(|of| of < run)
        && name != format!("r{}-side.part", run.saturating_sub(1))
}

fn clear_earlier_run_parts_blocking(dir: &Path, run: u32) {
    use crate::disk::{FileInFolderRemoval, FolderFilesRemoval};
    let disk = Disk::process();
    let mut parts: Vec<std::ffi::OsString> = Vec::new();
    let listed = disk.visit_blocking(dir, |entry| {
        if let Ok(entry) = entry
            && let Some(name) = entry.path().file_name().and_then(|name| name.to_str())
            && cleared_before(name, run)
        {
            parts.push(name.into());
        }
        std::ops::ControlFlow::Continue(())
    });
    if let Err(error) = listed {
        debug!(dir = %dir.display(), reason = error.reason(), error = %error, "could not list a transcode job's scratch folder");
        return;
    }
    if parts.is_empty() {
        return;
    }
    match disk.remove_files_in_folder_unfollowed_blocking(dir, &parts) {
        FolderFilesRemoval::Held(outcomes) => {
            for (name, outcome) in parts.iter().zip(outcomes) {
                if let FileInFolderRemoval::Failed(error) = outcome {
                    warn!(dir = %dir.display(), file = %name.to_string_lossy(), reason = error.reason(), error = %error, "could not delete an earlier transcode run's upload file");
                }
            }
        }
        FolderFilesRemoval::NotFound
        | FolderFilesRemoval::Link
        | FolderFilesRemoval::NotAFolder => {}
        FolderFilesRemoval::Failed { error, .. } => {
            debug!(dir = %dir.display(), reason = error.reason(), error = %error, "could not open a transcode job's scratch folder");
        }
    }
}

#[cfg(all(test, unit_test_group = "9"))]
mod tests {
    use super::{cleared_before, part_run};

    #[test]
    fn the_previous_runs_side_upload_is_left_to_the_new_runs_start() {
        assert!(!cleared_before("r2-side.part", 3));
        assert!(cleared_before("r1-side.part", 3));
        assert!(cleared_before("r2-v4.part", 3));
        assert!(!cleared_before("r3-v0.part", 3));
        assert!(!cleared_before("r2-cut.mkv", 3));
    }

    #[test]
    fn only_unfinished_uploads_are_given_a_run() {
        assert_eq!(part_run("r1-v0.part"), Some(1));
        assert_eq!(part_run("r12-side.part"), Some(12));
        assert_eq!(part_run("r1-v0.mkv"), None);
        assert_eq!(part_run("r1-joined.mkv"), None);
        assert_eq!(part_run("r1-side.part.bak"), None);
        assert_eq!(part_run("notes.part"), None);
        assert_eq!(part_run("r-side.part"), None);
    }
}
