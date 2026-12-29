//! The read of an optical disc as a queue job. It runs only on the drive's
//! own worker and holds that drive's resource there. Its pieces are the
//! disc's stream files; when the pass ends well they move, by rename, into
//! the import's `tree/` folder, the navigation files are copied beside
//! them, and the job ends placed.
//!
//! The operator starts the first run. Scryer starts at most
//! [`OpticalRead::MOST_AUTOMATIC_RUNS`] more by itself, after the worker
//! restarted or the link was lost.
//!
//! A reader's own failure that another go at the disc may mend, as
//! [`PassReason::failed_attempt`] tells them, ends an attempt. The next one
//! starts by itself after a short wait, up to
//! [`scryer_domain::MOST_OPTICAL_READ_ATTEMPTS`] in all; after the last the
//! import is paused for the operator, whose new start is a new set. Runs
//! lost with the worker, refused by it, or stopped for the disc are not
//! attempts. Once a file of the read was accepted, the attempts after stay
//! with the reader it came from. A read of chosen titles places those that
//! arrived once no attempt is left for the others.
//!
//! A run that stops because its disc left the drive, or another took its
//! place, holds the read for its disc. The import shows it held, its space
//! stays reserved, and no run starts until the disc in the drive is checked
//! and found to be the read's own: its navigation, read again at the
//! drive's new generation, has the read's fingerprint. Another disc is
//! never read for the import. A run started for the returned disc is not
//! one of the automatic runs.
//!
//! What a read sent is its import's until that is over: a new run, and a
//! read started again after one that failed, go on from it, and one that
//! finds every file held reaches no worker. Only the ledger forgets an
//! earlier run's files then; the new run records those it finds. A worker
//! that cannot resume reads sends everything again. Of chosen titles, those
//! that arrived whole are held, and a run that could not send the others is
//! followed by one that does, before what arrived is placed: a read of the
//! others alone would be another read, and need the disc.

use std::borrow::Cow;
use std::path::{Path, PathBuf};

use scryer_domain::{
    OpticalFileDoubt, OpticalImportState, OpticalReadAttempts, OpticalReadChange,
    OpticalReadFailure, OpticalReadPhase, OpticalReadReport, OpticalReaderKind, OpticalReaderPhase,
    OpticalReaderProgress, OpticalReaderTried, OpticalTitleRead, OpticalTitleReason,
    OpticalUnreadableFile,
};
use scryer_transcode_link::checkin::DriveState;

use super::super::refusal::StoredTranscodeReason;
use super::super::{
    DiscHold, DiscHoldCause, OpticalPlacement, OpticalRead, OpticalReadHeld, OpticalReadKept,
    OpticalReadStart,
};
use super::disc_checks::{DiscCheck, DiscCheckEnd};
use super::*;
use crate::optical::refusal::{OpticalReason, PassReason};
use crate::optical::{folder, refusal as optical_refusal};

/// Bytes received are written to the import at most this often while a
/// read runs, besides at every change of its phase.
const RECEIVED_EVERY: StdDuration = StdDuration::from_secs(60);

/// A change of a running read's files of at least this many bytes is
/// announced at once.
const ANNOUNCED_PIECE: u64 = 64 << 20;

/// Between those writes the import is also written each time this part of the
/// read's bytes came, or was read by the worker's reader, and at least
/// [`ANNOUNCED_PIECE`]: so at most this many writes more for each count.
const PROGRESS_STEPS: u64 = 20;

/// How long the dispatcher waits, once it stops, for the disc reads' own
/// tasks to end.
const TASKS_STOP: StdDuration = StdDuration::from_secs(10);

impl TranscodeQueue {
    /// Run `work` beside the queue as one of its own tasks: it is dropped
    /// at its next wait when the dispatcher stops. Its waits must each be
    /// safe to drop.
    pub(crate) fn spawn_optical(&self, work: impl Future<Output = ()> + Send + 'static) {
        let stop = self.optical_stop.clone();
        self.optical_tasks.spawn(async move {
            tokio::select! {
                biased;
                () = stop.cancelled() => {}
                () = work => {}
            }
        });
    }

    /// Run `work` as one of the queue's own tasks without dropping it when
    /// the dispatcher stops: it watches the token it is given and ends by
    /// itself, writing what it must first.
    pub(crate) fn spawn_optical_until<F>(&self, work: impl FnOnce(CancellationToken) -> F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        self.optical_tasks.spawn(work(self.optical_stop.clone()));
    }

    /// Wait until every task of the disc reads started so far has ended.
    #[cfg(test)]
    pub(crate) async fn optical_tasks_ended(&self) {
        self.optical_tasks.close();
        self.optical_tasks.wait().await;
        self.optical_tasks.reopen();
    }

    /// End the disc reads' own tasks, and wait for them.
    pub(super) async fn stop_optical_tasks(&self) {
        self.optical_stop.cancel();
        self.optical_tasks.close();
        if tokio::time::timeout(TASKS_STOP, self.optical_tasks.wait())
            .await
            .is_err()
        {
            warn!("the disc reads' tasks did not end in time");
        }
    }
}

/// A running read's progress as the queue holds it between writes.
#[derive(Debug, Default)]
pub(super) struct OpticalReadNoted {
    /// When the read's bytes were last written; `None` before the first.
    written: Option<Instant>,
    /// The furthest the worker's reader said it has read.
    pub(super) reader: Option<OpticalReaderProgress>,
    /// The reader's progress as the import was last written with it.
    reader_written: Option<OpticalReaderProgress>,
    /// What had come of the read when the import was last written.
    came_written: Came,
    /// The bytes Scryer holds of each file on its way, by its place among
    /// the read's files. One is dropped once it is accepted, so there are
    /// never more than the read has files.
    arriving: HashMap<u32, u64>,
}

/// What Scryer has of a running read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Came {
    bytes: u64,
    files: u32,
    /// The bytes of all the read's files.
    of: u64,
}

/// Whether a count of bytes `of` that many went on enough since `written` to
/// be written again.
fn stepped(written: u64, now: u64, of: u64) -> bool {
    now.saturating_sub(written) >= (of / PROGRESS_STEPS).max(ANNOUNCED_PIECE)
}

impl OpticalReadNoted {
    /// Take what the reader said last. A notice that arrives late, or one of
    /// a reader that counts a file again, never takes the progress back; the
    /// next reader of the read, after one that finished, starts it again.
    /// Returns whether it is news.
    fn note_reader(&mut self, said: OpticalReaderProgress) -> bool {
        let further = self.reader.is_none_or(|before| {
            said.phase != before.phase
                || said.total_bytes != before.total_bytes
                || (said.reader.is_some() && said.reader != before.reader)
                || said.read_bytes > before.read_bytes
        });
        if further {
            self.reader = Some(said);
        }
        further
    }

    /// Whether the import is to be written now: at most once every
    /// [`RECEIVED_EVERY`], and besides when the reader goes from one phase
    /// to another or is named, as what the import shows changes then, when
    /// the first bytes and the first whole file came, and at each of the
    /// [`PROGRESS_STEPS`].
    fn due(&mut self, now: Instant, came: Came) -> bool {
        let shown = |reader: OpticalReaderProgress| (reader.phase, reader.reader);
        let (reader, written) = (self.reader, self.reader_written);
        let read = |reader: Option<OpticalReaderProgress>| reader.map_or(0, |r| r.read_bytes);
        let due = reader.map(shown) != written.map(shown)
            || (came.bytes > 0 && self.came_written.bytes == 0)
            || (came.files > 0 && self.came_written.files == 0)
            || stepped(self.came_written.bytes, came.bytes, came.of)
            || stepped(
                read(written),
                read(reader),
                reader.map_or(0, |r| r.total_bytes),
            )
            || self
                .written
                .is_none_or(|written| now.duration_since(written) >= RECEIVED_EVERY);
        if due {
            self.written = Some(now);
            self.reader_written = reader;
            self.came_written = came;
        }
        due
    }

    /// Scryer holds `bytes` of file `index`, which is not accepted yet.
    /// Returns whether that is more than before: chunks are told of in any
    /// order.
    fn note_arriving(&mut self, index: u32, bytes: u64) -> bool {
        let held = self.arriving.entry(index).or_default();
        let further = bytes > *held;
        *held = bytes.max(*held);
        further
    }

    /// What Scryer has of `job`'s run.
    fn came(&self, job: &TranscodeJob) -> Came {
        Came {
            bytes: self.received(job),
            files: run_finished(job),
            of: job.optical.as_ref().map_or(0, OpticalRead::total_bytes),
        }
    }

    /// Bytes of the read Scryer has, as [`run_received`] counts them, with
    /// those of the files on their way.
    fn received(&self, job: &TranscodeJob) -> u64 {
        let accepted: HashSet<u32> = pieces_of_run(job).filter_map(place_of).collect();
        let arriving = self
            .arriving
            .iter()
            .filter(|(index, _)| !accepted.contains(index))
            .fold(0_u64, |sum, (_, bytes)| sum.saturating_add(*bytes));
        let (held, total) = job
            .optical
            .as_ref()
            .map_or((0, 0), |read| (read.held_bytes, read.total_bytes()));
        bytes_of_run(job)
            .saturating_add(arriving)
            .min(total)
            .max(bytes_of_run(job))
            .max(held)
    }
}

/// The accepted pieces of the job's current run.
fn pieces_of_run(job: &TranscodeJob) -> impl Iterator<Item = &TranscodePiece> {
    job.ledger
        .pieces
        .iter()
        .filter(|piece| piece.run == job.run)
}

/// The place of a disc read's piece among the read's files.
fn place_of(piece: &TranscodePiece) -> Option<u32> {
    piece.item.or(piece.segment)
}

fn bytes_of_run(job: &TranscodeJob) -> u64 {
    pieces_of_run(job).map(|piece| piece.size).sum()
}

/// Bytes of the read Scryer has: the accepted pieces of its current run, or
/// what earlier ones left where that is more, as before the run's own first
/// file.
pub(super) fn run_received(job: &TranscodeJob) -> u64 {
    let held = job.optical.as_ref().map_or(0, |read| read.held_bytes);
    bytes_of_run(job).max(held)
}

/// Files of the read Scryer has whole, counted as [`run_received`] counts
/// its bytes, and never more than the read has.
fn run_finished(job: &TranscodeJob) -> u32 {
    let pieces = pieces_of_run(job).count();
    let (held, total) = job
        .optical
        .as_ref()
        .map_or((0, 0), |read| (read.held_files, read.files.len()));
    u32::try_from(pieces.min(total))
        .unwrap_or(u32::MAX)
        .max(held)
}

/// Whether every file of the job's current run was held before it, so no
/// worker looked at the disc in the drive.
fn found_all_held(job: &TranscodeJob, scratch: Option<&Path>, said: &OpticalPassEnd<'_>) -> bool {
    !stays_on_worker(job)
        && said.kept.is_none()
        && every_file_accepted(job)
        && run_is_kept(job, scratch)
}

/// Whether the read leaves its files on the worker that reads them.
fn stays_on_worker(job: &TranscodeJob) -> bool {
    job.optical
        .as_ref()
        .is_some_and(OpticalRead::stays_on_worker)
}

/// What a read that leaves its files on its worker has done, of `total`: all
/// of it once the reader has finished, as nothing is sent after.
fn done_of_run(
    job: &TranscodeJob,
    reader: Option<OpticalReaderProgress>,
    received: u64,
    total: u64,
) -> u64 {
    if stays_on_worker(job) && reader.is_some_and(|reader| reader.finished()) {
        total
    } else {
        received
    }
}

/// Whether what the job's current run sent is kept for its next one.
fn run_is_kept(job: &TranscodeJob, scratch: Option<&Path>) -> bool {
    scratch.is_some_and(|scratch| {
        job.ledger
            .pieces
            .iter()
            .filter(|piece| piece.run == job.run)
            .all(|piece| folder::is_kept_read(scratch, Path::new(&piece.path)))
    })
}

/// The run's progress: the reader's on the worker, and the check's of what it
/// read, until both are over, then the bytes Scryer received. One stage at a time, never their sum.
fn run_progress(
    reader: Option<OpticalReaderProgress>,
    received: u64,
    total: u64,
) -> JobRunProgress {
    match reader {
        Some(reader) if !reader.finished() => read_progress(reader.read_bytes, reader.total_bytes),
        Some(_) | None => read_progress(received, total),
    }
}

/// The next run of a waiting read that has every byte of its files held, or
/// may have: how long a chosen title is, only what is held of it says.
fn whole_read_start(job: &TranscodeJob) -> Option<OpticalReadStart> {
    // What a worker holds, only that worker can say.
    let read = job
        .optical
        .as_ref()
        .filter(|read| !read.stays_on_worker())?;
    let least = if read.reads_titles() {
        1
    } else {
        read.total_bytes()
    };
    if job.state != TranscodeJobState::Queued || read.held_bytes < least {
        return None;
    }
    let start = job.optical_start(0).filter(|start| start.keep.is_some())?;
    Some(OpticalReadStart {
        run: start.run + 1,
        ..start
    })
}

/// The counts of what is held that have not been told, by their job: the
/// turn of the one begun last. An entry goes when that one is told.
#[derive(Debug, Default)]
pub(super) struct OpticalCounts(std::sync::Mutex<(u64, HashMap<String, u64>)>);

impl OpticalCounts {
    fn begin(&self, job_id: &str) -> u64 {
        let mut counts = self.0.lock().unwrap_or_else(|error| error.into_inner());
        counts.0 += 1;
        let turn = counts.0;
        counts.1.insert(job_id.to_owned(), turn);
        turn
    }

    /// Whether no count of the job began after `turn`.
    fn is_last(&self, job_id: &str, turn: u64) -> bool {
        let mut counts = self.0.lock().unwrap_or_else(|error| error.into_inner());
        let last = counts.1.get(job_id) == Some(&turn);
        if last {
            counts.1.remove(job_id);
        }
        last
    }
}

impl AppUseCase {
    /// Hold a read job queued by an operator's start. Callers check
    /// permission and reserve its space first.
    pub(crate) async fn queue_optical_read_job(
        &self,
        job: TranscodeJob,
    ) -> AppResult<TranscodeJob> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        if state.jobs.len() >= MAX_OPEN_JOBS {
            return Err(AppError::validation_refused_with_facts(
                refusal::JobReason::QueueFull,
                format!("At most {MAX_OPEN_JOBS} transcode jobs can wait or run at once."),
                vec![RefusalFact::new(
                    refusal::MAX_OPEN_JOBS_FACT,
                    MAX_OPEN_JOBS.to_string(),
                )],
            ));
        }
        if !self
            .services
            .config
            .transcode_jobs
            .insert_if_none_open(&job)
            .await?
        {
            return Err(AppError::validation_refused(
                refusal::JobReason::AlreadyQueued,
                "The disc already has a read that has not ended.",
            ));
        }
        info!(job_id = %job.id, subject = ?job.subject, "queued an optical disc read");
        state.insert(job.clone());
        drop(state);
        queue.note_waiting_changed();
        queue.ring();
        if let Some(start) = whole_read_start(&job) {
            let app = self.clone();
            queue.spawn_optical(async move { app.settle_held_optical_read(start).await });
        }
        Ok(job)
    }

    /// Cancel the read jobs of the optical imports `ids`, which have ended:
    /// nothing reads a disc for them any more.
    pub(crate) async fn cancel_optical_reads_of(&self, ids: &[String]) {
        if ids.is_empty() {
            return;
        }
        let ids: HashSet<&str> = ids.iter().map(String::as_str).collect();
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        if let Err(error) = self.load_transcode_queue(&mut state).await {
            warn!(error = %error, "could not read the disc reads of ended optical imports");
            return;
        }
        let reads: Vec<String> = state
            .jobs
            .values()
            .filter(|job| {
                job.subject
                    .optical_import_id()
                    .is_some_and(|id| ids.contains(id))
            })
            .map(|job| job.id.clone())
            .collect();
        for job_id in reads {
            info!(job_id = %job_id, "cancelled the disc read of an optical import that ended");
            if let Err(error) = self.cancel_transcode_job_in(&mut state, &job_id).await {
                warn!(job_id = %job_id, error = %error, "could not cancel the disc read of an optical import that ended");
            }
        }
    }

    /// Whether the import a held read belongs to has ended without its read
    /// job, as when Scryer died between the two: the job is cancelled then.
    async fn held_read_import_ended(&self, id: &str) -> bool {
        match self
            .services
            .workflow
            .imports
            .optical_import_summary(id)
            .await
        {
            Ok(Some(row)) if row.state != OpticalImportState::Open => {
                self.cancel_optical_reads_of(std::slice::from_ref(&row.id))
                    .await;
                true
            }
            Ok(_) => false,
            Err(error) => {
                warn!(optical_import_id = id, error = %error, "could not read the import of a held disc read");
                false
            }
        }
    }

    /// The drive's disc generation its worker reports now.
    pub(super) fn optical_drive_generation(&self, worker_id: &str, drive_id: &str) -> Option<u64> {
        self.optical_drive_now(worker_id, drive_id)
            .map(|(generation, _)| generation)
    }

    /// The drive's disc generation and state its worker reports now.
    pub(crate) fn optical_drive_now(
        &self,
        worker_id: &str,
        drive_id: &str,
    ) -> Option<(u64, DriveState)> {
        self.services
            .config
            .transcode_worker_connections
            .optical_workers()
            .into_iter()
            .find(|worker| worker.worker_id == worker_id && !worker.off)?
            .optical?
            .drives
            .into_iter()
            .find(|drive| drive.id == drive_id)
            .map(|drive| (drive.generation, drive.state))
    }

    /// Start a queued read on its drive's worker once that worker is
    /// connected and its drive is free. A read that used every run it may
    /// have ends.
    pub(super) async fn dispatch_optical_read(
        &self,
        state: &mut QueueState,
        job_id: &str,
        views_by_id: &HashMap<&str, &TranscodeWorkerView>,
        busy: &mut HashMap<String, HashSet<String>>,
    ) -> AppResult<()> {
        let Some(job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        let Some(read) = job.optical.clone() else {
            return Ok(());
        };
        // A read waiting for its disc starts only once its disc is back;
        // that run is not one of the automatic ones.
        if read.disc_hold.is_some() {
            let connected = views_by_id
                .get(read.worker_id.as_str())
                .is_some_and(|view| view.connected && view.worker.revoked_at.is_none());
            let busy = busy
                .get(&read.worker_id)
                .is_some_and(|held| held.contains(read.resource()));
            self.dispatch_read_held_for_disc(state, job_id, &read, connected, busy)
                .await;
            return Ok(());
        }
        if !read.may_start(job.run + 1) {
            info!(
                job_id,
                "an optical read lost its worker more times than it may start again"
            );
            return self
                .end_optical_read(
                    state,
                    job_id,
                    optical_refusal::OpticalReason::WorkerDisconnected,
                )
                .await;
        }
        let view = views_by_id
            .get(read.worker_id.as_str())
            .copied()
            .filter(|view| view.connected && view.worker.revoked_at.is_none());
        // Noted before the drive's state is read: a report that comes after
        // has the queue decide again.
        self.transcode_queue().note_disc_wait(&read.worker_id);
        // A menu fetched ahead of the read gives way to it; its worker then
        // reports the drive once it let go of it.
        self.runtime
            .imports
            .optical_menu_fetches
            .stop_on(&read.worker_id, &read.drive_id)
            .await;
        let drive = view.and(self.optical_drive_now(&read.worker_id, &read.drive_id));
        let (Some(view), Some((generation, drive))) = (view, drive) else {
            self.transcode_queue().drive_not_occupied(job_id);
            self.note_transcode_waiting(state, job_id, refusal::JobReason::WaitingForWorkerReturn)
                .await;
            return Ok(());
        };
        // The worker came back with an ffmpeg that reads no disc: it would
        // refuse every run.
        if self.optical_worker_lacks_ffmpeg(&read.worker_id) {
            return self
                .end_optical_read(
                    state,
                    job_id,
                    optical_refusal::OpticalReason::WorkerFfmpegUnsupported,
                )
                .await;
        }
        // Paused on its machine it takes no new job: the read waits, and is
        // decided again when the worker is resumed.
        if self.transcode_worker_paused(&read.worker_id) {
            self.transcode_queue().drive_not_occupied(job_id);
            self.note_transcode_waiting(state, job_id, refusal::JobReason::WaitingForWorker)
                .await;
            return Ok(());
        }
        // The worker frees the drive some time after its last job ended
        // here, and refuses a job until then. Any other state is for the
        // run to find: its end names what is wrong with the disc or drive.
        let in_use = match drive {
            DriveState::Reading | DriveState::Loading => true,
            DriveState::Ready
            | DriveState::Empty
            | DriveState::PermissionDenied
            | DriveState::Unavailable
            | DriveState::Faulted
            | DriveState::Unknown => false,
        };
        let resource = read.resource().to_owned();
        let job_there = busy
            .get(&read.worker_id)
            .is_some_and(|held| held.contains(&resource))
            || state.held_elsewhere(&read.worker_id, &resource);
        // Nothing this queue knows of will end: the wait has a limit.
        if !in_use || job_there {
            self.transcode_queue().drive_not_occupied(job_id);
        } else if self.transcode_queue().drive_stays_occupied(job_id) {
            info!(
                job_id,
                "an optical read's drive was never free of what its worker reads there"
            );
            return self
                .end_optical_read(
                    state,
                    job_id,
                    optical_refusal::DriveRequestError::DriveBusy.reason(),
                )
                .await;
        }
        if in_use
            || job_there
            || self
                .transcode_queue()
                .waits_for_disc_check(&read.worker_id, &read.drive_id)
        {
            self.note_transcode_waiting(state, job_id, refusal::JobReason::WaitingForFreeWorker)
                .await;
            return Ok(());
        }
        busy.entry(read.worker_id.clone())
            .or_default()
            .insert(resource);
        self.start_optical_read_on(state, job, view, generation)
            .await
    }

    /// What of the read the next run has no need to send: the accepted
    /// files of the current one its import keeps, or what was counted before
    /// where that is more.
    fn optical_kept(&self, job: &TranscodeJob) -> OpticalReadHeld {
        let mut kept = OpticalReadHeld::default();
        if let Some(scratch) = self.transcode_scratch() {
            for piece in job
                .ledger
                .pieces
                .iter()
                .filter(|piece| piece.run == job.run)
                .filter(|piece| folder::is_kept_read(scratch, Path::new(&piece.path)))
            {
                kept.bytes += piece.size;
                kept.files += 1;
            }
        }
        let counted = job
            .optical
            .as_ref()
            .map_or_else(OpticalReadHeld::default, |read| OpticalReadHeld {
                bytes: read.held_bytes,
                files: read.held_files,
            });
        OpticalReadHeld {
            bytes: kept.bytes.max(counted.bytes),
            files: kept.files.max(counted.files),
        }
    }

    /// Count what the import holds of the read's files, chunks of unfinished
    /// ones included, in a task of its own, as that reads the disk, and show
    /// it as where the read stands. A read that waits with all of it held
    /// then ends without its worker, if nothing more is to be said of it.
    /// Of several counts of a read only the one begun last is told.
    pub(super) fn count_optical_held(&self, job: &TranscodeJob) {
        // Scryer holds nothing of a read that stays on its worker.
        if stays_on_worker(job) {
            return;
        }
        // Which generation is no part of what is held.
        let Some(start) = job.optical_start(0).filter(|start| start.keep.is_some()) else {
            return;
        };
        let (app, import) = (
            self.clone(),
            job.subject.optical_import_id().map(str::to_owned),
        );
        let turn = self.transcode_queue().optical_counts.begin(&start.job_id);
        self.transcode_queue().spawn_optical(async move {
            let held = app
                .services
                .config
                .transcode_worker_connections
                .held_optical_read(&start)
                .await;
            let held = OpticalReadHeld {
                bytes: held.bytes.min(start.total_bytes()),
                ..held
            };
            let whole = app
                .optical_held_counted(&start.job_id, import.as_deref(), held, turn)
                .await;
            if let Some(start) = whole {
                app.settle_held_optical_read(start).await;
            }
        });
    }

    /// Note what was counted as `held` of the read. Returns the run a
    /// waiting read of which all is held would take next.
    async fn optical_held_counted(
        &self,
        job_id: &str,
        import: Option<&str>,
        held: OpticalReadHeld,
        turn: u64,
    ) -> Option<OpticalReadStart> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        // Looked at under the lock: a file withdrawn since had another count
        // begun, which knows better.
        if !queue.optical_counts.is_last(job_id, turn) {
            return None;
        }
        if let Some(mut job) = state
            .jobs
            .get(job_id)
            .filter(|job| {
                matches!(
                    job.state,
                    TranscodeJobState::Queued | TranscodeJobState::Running
                )
            })
            .cloned()
        {
            let read = job.optical.as_mut()?;
            if (read.held_bytes, read.held_files) == (held.bytes, held.files) {
                return whole_read_start(&job);
            }
            read.held_bytes = held.bytes;
            read.held_files = held.files;
            let hold = read.disc_hold;
            if let Err(error) = self.store_transcode_job(&mut state, job.clone()).await {
                warn!(job_id, error = %error, "could not record what is held of an optical read");
                return None;
            }
            if job.state == TranscodeJobState::Running {
                let total = job.optical.as_ref().map_or(0, OpticalRead::total_bytes);
                let received = state
                    .optical_noted
                    .get(job_id)
                    .map_or_else(|| run_received(&job), |noted| noted.received(&job));
                self.optical_progress_changed(&mut state, job_id, received, total, true)
                    .await;
            } else if let Some(hold) = hold {
                self.note_optical_disc_hold(&job, hold.cause).await;
            } else {
                self.note_optical_read(
                    &job,
                    OpticalReadPhase::Queued,
                    self.optical_kept(&job).bytes,
                )
                .await;
            }
            return whole_read_start(&job);
        }
        let shown = state
            .jobs
            .get(job_id)
            .and_then(|job| job.optical.as_ref())
            .map_or(held.bytes, |read| read.with_inspected(held.bytes));
        drop(state);
        let import = import.filter(|_| held.bytes > 0)?;
        match self
            .services
            .workflow
            .imports
            .note_optical_read_held(import, job_id, shown, Utc::now())
            .await
        {
            Ok(true) => self.announce_optical_import(import).await,
            Ok(false) => {}
            Err(error) => {
                warn!(optical_import_id = import, job_id, error = %error, "could not record what is held of a failed optical read");
            }
        }
        None
    }

    /// End a waiting read whose next run `start` would find every file held,
    /// by what was said of the files when they were read: neither its worker
    /// nor its disc is needed. A read of which more is to be said, or that
    /// was given to its worker meanwhile, goes on as it was.
    async fn settle_held_optical_read(&self, start: OpticalReadStart) {
        // Looked up off the queue's lock, as that reads the disk.
        let Some(settled) = self
            .services
            .config
            .transcode_worker_connections
            .settled_optical_read(&start)
            .await
        else {
            return;
        };
        let named = match start.keep.as_ref() {
            Some(keep) => {
                self.optical_report_of_every_title(&keep.import_id, &settled.report)
                    .await
            }
            None => None,
        };
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let Some(mut job) = state
            .jobs
            .get(&start.job_id)
            .filter(|job| job.state == TranscodeJobState::Queued && job.run + 1 == start.run)
            .cloned()
        else {
            return;
        };
        // The disc in the drive is not looked at: no generation is its.
        if self.next_optical_run(&mut job, 0).is_none() {
            return;
        }
        let Some(read) = job.optical.as_mut() else {
            return;
        };
        read.read_generation = None;
        read.disc_hold = None;
        let worker_id = read.worker_id.clone();
        job.ledger.pieces.extend(settled.pieces);
        // As it would be with the run at its worker, so that a start after
        // Scryer stopped while the files moved finishes that.
        job.state = TranscodeJobState::Running;
        job.worker_id = Some(worker_id.clone());
        job.started_at.get_or_insert_with(Utc::now);
        queue.waiting_for().remove(&start.job_id);
        info!(job_id = %start.job_id, run = start.run, "an optical read whose files are all held ends without its worker");
        let said = OpticalPassEnd {
            reason: settled.reason,
            report: named.as_ref().unwrap_or(&settled.report),
            kept: None,
        };
        if let Err(error) = self
            .optical_read_ended(&mut state, &worker_id, job, &settled.end, Some(said))
            .await
        {
            warn!(job_id = %start.job_id, error = %error, "could not end an optical read whose files are all held");
        }
    }

    /// `report` with every title of the import's disc in its evidence, so
    /// that one the worker said nothing of waits like any other nothing
    /// vouches for, also before the titles are chosen. `None` when there is
    /// nothing to add to: no evidence, or none of any title. The titles are
    /// those of the stored navigation files, at most 99 of a DVD, read off
    /// the queue's lock.
    pub(super) async fn optical_report_of_every_title(
        &self,
        import_id: &str,
        report: &OpticalReadReport,
    ) -> Option<OpticalReadReport> {
        report
            .evidence
            .as_ref()
            .filter(|evidence| !evidence.titles.is_empty())?;
        let ids = self.optical_navigation_title_ids(import_id).await?;
        let mut report = report.clone();
        if let Some(evidence) = report.evidence.as_mut() {
            evidence.name_every(ids.iter().map(String::as_str));
        }
        Some(report)
    }

    /// The import a queued or running disc read is of.
    pub(super) async fn optical_import_of_job(&self, job_id: &str) -> AppResult<Option<String>> {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        self.load_transcode_queue(&mut state).await?;
        Ok(state
            .jobs
            .get(job_id)
            .and_then(|job| job.subject.optical_import_id())
            .map(str::to_owned))
    }

    /// Count what is held of the reads that were waiting when Scryer
    /// stopped, so that one with every file held ends without its worker.
    pub(super) fn count_waiting_optical_reads(&self, state: &QueueState) {
        state
            .jobs
            .values()
            .filter(|job| job.state == TranscodeJobState::Queued && job.optical.is_some())
            .for_each(|job| self.count_optical_held(job));
    }

    /// Take the job's next run. The pieces of earlier runs leave its ledger;
    /// the files of those its import keeps stay.
    fn next_optical_run(
        &self,
        job: &mut TranscodeJob,
        generation: u64,
    ) -> Option<OpticalReadStart> {
        let held = self.optical_kept(job);
        job.run += 1;
        self.discard_pieces(job, None);
        self.tidy_scratch(Tidy::EarlierParts {
            job_id: job.id.clone(),
            run: job.run,
        });
        job.reason = None;
        job.reason_facts.clear();
        let read = job.optical.as_mut()?;
        // A worker without libdvdcss refuses a list that names it, and one
        // can come back without it.
        if read.readers.len() > 1 && !self.optical_dvdcss_ready(&read.worker_id) {
            read.readers
                .retain(|reader| *reader != OpticalReaderKind::DvdCss);
        }
        read.read_generation = Some(generation);
        read.held_bytes = held.bytes;
        read.held_files = held.files;
        read.retry_at = None;
        read.placement = None;
        read.title_ends.clear();
        read.held = None;
        job.optical_start(generation)
    }

    async fn start_optical_read_on(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        view: &TranscodeWorkerView,
        generation: u64,
    ) -> AppResult<()> {
        job.state = TranscodeJobState::Running;
        job.worker_id = Some(view.worker.id.clone());
        job.executor = TranscodeExecutorKind::of(&view.worker.id);
        job.started_at.get_or_insert_with(Utc::now);
        let job_id = job.id.clone();
        let Some(mut start) = self.next_optical_run(&mut job, generation) else {
            self.store_transcode_job(state, job).await?;
            return self
                .end_optical_read(
                    state,
                    &job_id,
                    optical_refusal::OpticalReason::ReadIncomplete,
                )
                .await;
        };
        let was_waiting = !state.runs.contains_key(&job_id);
        let first_run = was_waiting.then(|| scryer_domain::Id::new().0);
        if let Some(run_id) = &first_run {
            job.job_run_id = Some(run_id.clone());
        }
        let registration = first_run
            .as_ref()
            .map(|run_id| self.transcode_run_registration(&job).run_id(run_id.clone()));
        self.store_transcode_job(state, job.clone()).await?;
        self.transcode_queue().waiting_for().remove(&job_id);
        if let Some(registration) = registration {
            match self.register_job_runs(vec![registration]).await {
                Ok(mut handles) => {
                    if let Some(run) = handles.pop() {
                        state.runs.insert(job_id.clone(), run);
                    }
                }
                Err(error) => {
                    warn!(job_id = %job_id, error = %error, "could not register an optical read's run");
                }
            }
        }
        state.idle_since.remove(&view.worker.id);
        state.marks.remove(&job_id);
        state.optical_noted.remove(&job_id);
        if !was_waiting {
            self.set_transcode_run_status(state, &job_id, JobRunStatus::Running)
                .await;
        }
        let total = start.total_bytes();
        let received = run_received(&job);
        if let Some(run) = state.runs.get_mut(&job_id) {
            let name = view.worker.name.clone();
            run.update_activity(|activity| {
                activity.runs_on = JobRunsOn::Worker(name.clone());
                activity.queue = None;
                activity.progress = read_progress(received, total);
            })
            .await;
        }
        self.note_optical_read_given(&job, &view.worker.id, received, total)
            .await;
        info!(job_id = %job_id, worker_id = %view.worker.id, run = start.run, held_bytes = received, "gave an optical read to its drive's worker");
        start.menu_language = self.optical_menu_language().await;
        if !self
            .services
            .config
            .transcode_worker_connections
            .start_optical_read(&view.worker.id, &start)
        {
            debug!(job_id = %job_id, worker_id = %view.worker.id, "no control stream took an optical read");
        }
        Ok(())
    }

    /// The next run of a read whose worker came back without it, or
    /// `Drop` when it may not have one.
    pub(super) async fn next_optical_read_run(
        &self,
        state: &mut QueueState,
        worker_id: &str,
        job_id: &str,
    ) -> AppResult<TranscodeRunAnswer> {
        let drop = || TranscodeRunAnswer::Drop {
            job_id: job_id.to_string(),
        };
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Ok(drop());
        };
        if job
            .optical
            .as_ref()
            .is_some_and(|read| read.placement.is_some())
        {
            // Its files all came before; they are placed, not read again.
            self.place_optical_read(state, job).await?;
            return Ok(drop());
        }
        if !job
            .optical
            .as_ref()
            .is_some_and(|read| read.may_start(job.run + 1))
        {
            self.end_optical_read(
                state,
                job_id,
                optical_refusal::OpticalReason::WorkerDisconnected,
            )
            .await?;
            return Ok(drop());
        }
        let generation = job
            .optical
            .as_ref()
            .and_then(|read| self.optical_drive_generation(worker_id, &read.drive_id));
        let Some(mut start) =
            generation.and_then(|generation| self.next_optical_run(&mut job, generation))
        else {
            self.requeue_optical_read(state, job_id, false).await?;
            return Ok(drop());
        };
        self.store_transcode_job(state, job.clone()).await?;
        state.marks.remove(job_id);
        state.optical_noted.remove(job_id);
        self.note_optical_read_given(&job, worker_id, run_received(&job), start.total_bytes())
            .await;
        self.count_optical_held(&job);
        start.menu_language = self.optical_menu_language().await;
        Ok(TranscodeRunAnswer::StartRead(start))
    }

    /// A stream file of the read's current run was accepted: its progress
    /// shows it, and the import's bytes received are written at the bounded
    /// rate of [`OpticalReadNoted::due`]. Between those writes a change of [`ANNOUNCED_PIECE`] bytes
    /// or more is still announced, as it may be all a title waited for.
    pub(super) async fn optical_piece_recorded(
        &self,
        state: &mut QueueState,
        job: &TranscodeJob,
        changed: u64,
    ) {
        let total = job.optical.as_ref().map_or(0, OpticalRead::total_bytes);
        let noted = state.optical_noted.entry(job.id.clone()).or_default();
        for place in pieces_of_run(job).filter_map(place_of) {
            noted.arriving.remove(&place);
        }
        let came = noted.came(job);
        let received = came.bytes;
        let due = noted.due(Instant::now(), came);
        self.optical_progress_changed(state, &job.id, received, total, due)
            .await;
        let Some(import_id) = job.subject.optical_import_id() else {
            return;
        };
        if !due && changed >= ANNOUNCED_PIECE {
            self.announce_optical_import(import_id).await;
        }
    }

    /// The worker's reader said how far it has read the disc of a running
    /// read, or that it finished: kept in memory, shown on its run, and written to the import
    /// at the same bounded rate as its bytes received.
    pub async fn optical_reader_progress(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        progress: OpticalReaderProgress,
    ) {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let state = &mut *state;
        let Some(job) = state.jobs.get(job_id) else {
            return;
        };
        if job.state != TranscodeJobState::Running
            || job.run != run
            || job.worker_id.as_deref() != Some(worker_id)
        {
            return;
        }
        if job.optical.is_none() {
            // The other pass that counts bytes makes a title's file.
            if super::worker_title::builds_title(job)
                && let Some(handle) = state.runs.get_mut(job_id)
            {
                handle
                    .set_progress(super::worker_title::build_progress(
                        progress.read_bytes,
                        progress.total_bytes,
                    ))
                    .await;
            }
            return;
        }
        let total = job.optical.as_ref().map_or(0, OpticalRead::total_bytes);
        let progress = progress.by(progress.reader.or_else(|| {
            let read = job.optical.as_ref()?;
            self.optical_only_reader(worker_id, &read.readers)
        }));
        let noted = state.optical_noted.entry(job_id.to_string()).or_default();
        if !noted.note_reader(progress) {
            return;
        }
        let came = noted.came(job);
        let received = came.bytes;
        let due = noted.due(Instant::now(), came);
        self.optical_progress_changed(state, job_id, received, total, due)
            .await;
    }

    /// Scryer holds `bytes` of file `index` of a running read, which its
    /// worker is still sending: kept in memory, shown on its run, and
    /// written to the import at the same bounded rate as its accepted files.
    pub async fn optical_file_arriving(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        index: u32,
        bytes: u64,
    ) {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let state = &mut *state;
        let Some(job) = state.jobs.get(job_id) else {
            return;
        };
        if job.state != TranscodeJobState::Running
            || job.run != run
            || job.worker_id.as_deref() != Some(worker_id)
        {
            return;
        }
        let Some(read) = &job.optical else {
            return;
        };
        let Some(file) = usize::try_from(index)
            .ok()
            .and_then(|index| read.files.get(index))
        else {
            return;
        };
        // Told late, after the file was accepted.
        if pieces_of_run(job).any(|piece| place_of(piece) == Some(index)) {
            return;
        }
        let total = read.total_bytes();
        let noted = state.optical_noted.entry(job_id.to_string()).or_default();
        if !noted.note_arriving(index, bytes.min(file.length)) {
            return;
        }
        let came = noted.came(job);
        let received = came.bytes;
        let due = noted.due(Instant::now(), came);
        self.optical_progress_changed(state, job_id, received, total, due)
            .await;
    }

    /// Show a running read's progress on its run, and write it to the
    /// import when that is `due`.
    async fn optical_progress_changed(
        &self,
        state: &mut QueueState,
        job_id: &str,
        received: u64,
        total: u64,
        due: bool,
    ) {
        let reader = state
            .optical_noted
            .get(job_id)
            .and_then(|noted| noted.reader);
        let done = state
            .jobs
            .get(job_id)
            .map_or(received, |job| done_of_run(job, reader, received, total));
        if let Some(run) = state.runs.get_mut(job_id) {
            run.set_progress(run_progress(reader, done, total)).await;
        }
        if due && let Some(job) = state.jobs.get(job_id) {
            self.change_optical_import_read(
                job,
                OpticalImportState::Open,
                OpticalReadPhase::Reading,
                None,
                received,
                reader,
                false,
            )
            .await;
        }
    }

    /// A read's current run ended, with what its worker said of it when
    /// that came with the end.
    pub(super) async fn optical_read_ended(
        &self,
        state: &mut QueueState,
        worker_id: &str,
        mut job: TranscodeJob,
        end: &TranscodePassEnd,
        said: Option<OpticalPassEnd<'_>>,
    ) -> AppResult<TranscodeRunAnswer> {
        let job_id = job.id.clone();
        if state.places_read(&job_id) {
            // The end was told before: what it delivered is being placed.
            return Ok(TranscodeRunAnswer::Drop { job_id });
        }
        if end.outcome == TranscodePassOutcome::NotHeld {
            // The worker never took the run, as when it still held the
            // drive's last job: nothing ran, so nothing is told of a disc
            // or a reader. Its refusal of the job itself may be on its way.
            state
                .refusal_notices_due
                .insert(job_id.clone(), worker_id.to_owned());
            self.optical_read_refused(state, &job_id).await?;
            return Ok(TranscodeRunAnswer::Drop { job_id });
        }
        if stays_on_worker(&job)
            && let Some(said) = &said
            && let Some(read) = job.optical.as_mut()
        {
            // Every report names all the worker holds, so the last one
            // stands alone.
            read.hold(said.report.held.clone());
            state.jobs.insert(job_id.clone(), job.clone());
        }
        if said
            .as_ref()
            .is_some_and(|said| found_all_held(&job, self.transcode_scratch(), said))
            && let Some(read) = job.optical.as_mut()
        {
            // The disc in the drive was not looked at, so it is not known
            // to be the read's own, and is not ejected for it.
            read.read_generation = None;
        }
        // Without the import's reason, only a pass that ended well has none.
        let reason = match &said {
            Some(said) => said.reason,
            None => {
                (end.outcome != TranscodePassOutcome::Done).then_some(PassReason::ReadIncomplete)
            }
        };
        // The worker's own words, for people: shown beside the reason,
        // which alone decides.
        let detail = (end.outcome != TranscodePassOutcome::Done)
            .then(|| bounded_detail(&end.detail))
            .flatten();
        let discs_own = !matches!(
            reason,
            Some(PassReason::DiscRemoved | PassReason::DiscChanged)
        );
        let mut titles_missing = true;
        let titles = (reads_chosen(&job) && discs_own)
            .then(|| {
                let ends = said
                    .as_ref()
                    .map_or(&[][..], |said| said.report.titles.as_slice());
                titles_of_run(&job, ends).map(|run| {
                    titles_missing = !run.missing.is_empty();
                    ends.to_vec()
                })
            })
            .flatten();
        // A reader's failure ends an attempt, unless the run delivered all
        // the same: a disc with damage that was read to its end stands.
        let failure = reason
            .and_then(PassReason::failed_attempt)
            .filter(|failure| {
                let stands = if reads_chosen(&job) {
                    titles.is_some()
                        && (!titles_missing || *failure == OpticalReadFailure::DiscUnreadable)
                } else {
                    *failure == OpticalReadFailure::DiscUnreadable && every_file_accepted(&job)
                };
                !stands
            });
        let mut after_failure = None;
        let mut reads_again = false;
        if let (Some(failure), Some(mut read)) = (failure, job.optical.clone()) {
            reads_again = read.attempt_failed(failure, self.transcode_queue().now());
            let tried = said
                .as_ref()
                .map_or(&[][..], |said| said.report.tried.as_slice());
            if run_finished(&job) > 0
                && let Some(from) = tried
                    .iter()
                    .rfind(|tried| tried.started())
                    .map(|tried| tried.reader)
                    .filter(|reader| read.readers.contains(reader))
            {
                read.readers = vec![from];
            }
            after_failure = Some(read);
        }
        // Some titles arrived and the worker kept the others for a run of
        // the same read.
        let sends_the_rest = titles.is_some()
            && reason == Some(PassReason::UploadFailed)
            && run_is_kept(&job, self.transcode_scratch())
            && job
                .optical
                .as_ref()
                .is_some_and(|read| read.may_start(job.run + 1));
        let titles = titles.filter(|_| !sends_the_rest && !reads_again);
        // Whether the run's files become the import's: only then do they
        // take the place of an earlier read's.
        let delivered = if reads_chosen(&job) {
            titles.is_some()
        } else {
            match reason {
                None => end.outcome == TranscodePassOutcome::Done && every_file_accepted(&job),
                Some(PassReason::DiscUnreadable) => every_file_accepted(&job),
                Some(_) => false,
            }
        };
        let silent = OpticalReadReport::default();
        let told = match &said {
            Some(said) => Some(said.report),
            None => delivered.then_some(&silent),
        };
        if let Some(told) = told {
            let mut report = unreadable_files_named(&job, reason, told);
            // Titles are MakeMKV's or its library's alone, which say no more
            // of one they read.
            let only_unvouched = if reads_chosen(&job) {
                !titles_missing
            } else {
                // With no file named, the look at the titles' bytes says it.
                let none_bad = report.evidence.as_ref().is_some_and(|evidence| {
                    !evidence.titles.is_empty()
                        && !evidence.titles.iter().any(|title| title.verdict.failed())
                });
                (!report.unreadable.is_empty() || none_bad)
                    && report
                        .unreadable
                        .iter()
                        .all(|file| file.doubt == OpticalFileDoubt::Unvouched)
            };
            if detail.is_some() {
                report.to_mut().detail = detail.clone();
            }
            // A read of chosen titles names no stream file: what it could
            // not vouch for is each title it delivered.
            if reads_chosen(&job) {
                let report = report.to_mut();
                report.unreadable.clear();
                // Nothing yet looks at the bytes of a title's own file.
                report.evidence = None;
            }
            if delivered && reason == Some(PassReason::DiscUnreadable) && only_unvouched {
                said_whole(report.to_mut());
            }
            self.services
                .workflow
                .imports
                // A run nothing was said of vouches for none of its files.
                .note_optical_read_report(&job_id, &report, delivered && said.is_some(), Utc::now())
                .await?;
        }
        let tried = said
            .as_ref()
            .map_or(&[][..], |said| said.report.tried.as_slice());
        let drop = TranscodeRunAnswer::Drop {
            job_id: job_id.clone(),
        };
        debug!(job_id = %job_id, worker_id, run = job.run, end = end.code.code(), reason = reason.map_or("", PassReason::code), "an optical read pass ended");
        if let Some(read) = after_failure {
            // Kept in memory until the one write that ends the run, so an
            // end told twice counts one attempt.
            job.optical = Some(read);
            state.jobs.insert(job_id.clone(), job.clone());
        }
        if reads_again {
            let failed = job.optical.as_ref().map_or(0, |read| read.failed_attempts);
            info!(job_id = %job_id, worker_id, run = job.run, end = end.code.code(), reason = reason.map_or("", PassReason::code), failed_attempts = failed, detail = detail.as_deref().map(tracing::field::debug), "an optical read failed and is tried again");
            self.requeue_optical_read(state, &job_id, false).await?;
            return Ok(drop);
        }
        if failure.is_none()
            && let Some(readers) = self.optical_fallback_readers(&job, worker_id, reason, tried)
        {
            // The worker falls back by itself until Scryer accepts a file
            // of the run; after that, a new run starts at the next reader.
            debug!(job_id = %job_id, ?readers, "an optical read falls back to its next reader");
            if let Some(read) = job.optical.as_mut() {
                read.readers = readers;
            }
            self.store_transcode_job(state, job).await?;
            self.requeue_optical_read(state, &job_id, false).await?;
            return Ok(drop);
        }
        if sends_the_rest {
            info!(job_id = %job_id, run = job.run, "chosen titles that could not be sent are sent again");
            self.requeue_optical_read(state, &job_id, false).await?;
            return Ok(drop);
        }
        if let Some(titles) = titles {
            // Each title stands alone: those that arrived are the import's,
            // whatever ended the others.
            if let Some(read) = job.optical.as_mut() {
                read.title_ends = titles;
            }
            self.place_optical_read(state, job).await?;
            return Ok(drop);
        }
        match (end.outcome, reason) {
            // A read that delivered every file, some with bytes its reader
            // could not read, stands: its files are the import's, and the
            // titles that play an unreadable file are held when they are
            // queued, the others proceed.
            // One that delivered less, as when the drive lost its disc
            // before the first file, could not read the disc.
            // One of chosen titles that got here delivered none.
            (_, Some(PassReason::DiscUnreadable))
                if reads_chosen(&job) || !every_file_accepted(&job) =>
            {
                warn_read_failed(&job, worker_id, end, PassReason::DiscUnreadable, &detail);
                self.finish_optical_read(
                    state,
                    &job_id,
                    TranscodeJobState::Failed,
                    Some(PassReason::DiscUnreadable.reason()),
                    detail,
                )
                .await?;
                Ok(drop)
            }
            (TranscodePassOutcome::Done, None) | (_, Some(PassReason::DiscUnreadable))
                if !reads_chosen(&job) =>
            {
                self.place_optical_read(state, job).await?;
                Ok(drop)
            }
            // The disc left the drive, or another took its place: nothing
            // of the run is placed, and the read waits for its disc.
            (_, Some(PassReason::DiscRemoved)) => {
                self.hold_optical_read_for_disc(state, job, DiscHoldCause::Removed)
                    .await?;
                Ok(drop)
            }
            (_, Some(PassReason::DiscChanged)) => {
                self.hold_optical_read_for_disc(state, job, DiscHoldCause::Changed)
                    .await?;
                Ok(drop)
            }
            // The worker gave the job up without a reader's end: its next
            // run starts when the worker can take it, if it may have one.
            (TranscodePassOutcome::Cancelled, _)
                if job
                    .optical
                    .as_ref()
                    .is_some_and(|read| read.may_start(job.run + 1)) =>
            {
                self.requeue_optical_read(state, &job_id, false).await?;
                Ok(drop)
            }
            (_, reason) => {
                let reason = reason.unwrap_or(PassReason::ReadIncomplete);
                warn_read_failed(&job, worker_id, end, reason, &detail);
                self.finish_optical_read(
                    state,
                    &job_id,
                    TranscodeJobState::Failed,
                    Some(reason.reason()),
                    detail,
                )
                .await?;
                Ok(drop)
            }
        }
    }

    /// The worker did not take a read's run, as it held another job, which
    /// its notice or its pass's report said first: the
    /// read goes back to the queue with that run not counted, until it was
    /// refused more often than [`OpticalRead::MOST_REFUSED_RUNS`].
    pub(super) async fn optical_read_refused(
        &self,
        state: &mut QueueState,
        job_id: &str,
    ) -> AppResult<()> {
        if state.places_read(job_id) {
            return Ok(());
        }
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        let Some(read) = job.optical.as_mut() else {
            return Ok(());
        };
        read.refused_runs = read.refused_runs.saturating_add(1);
        let refused = read.refused_runs;
        if refused > OpticalRead::MOST_REFUSED_RUNS {
            info!(
                job_id,
                refused, "an optical read's worker kept refusing it as busy"
            );
            return self
                .end_optical_read(state, job_id, optical_refusal::OpticalReason::WorkerBusy)
                .await;
        }
        debug!(
            job_id,
            refused, "an optical read's worker holds another job; the read waits"
        );
        self.store_transcode_job(state, job).await?;
        self.requeue_optical_read(state, job_id, false).await
    }

    /// Hold a read whose run stopped for `cause`: it goes back to the queue,
    /// keeps its space reserved, and waits there for its disc. One that lost
    /// its disc too often ends failed instead, for the operator to restart.
    async fn hold_optical_read_for_disc(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
        cause: DiscHoldCause,
    ) -> AppResult<()> {
        let job_id = job.id.clone();
        if job
            .optical
            .as_ref()
            .is_some_and(|read| !read.may_wait_for_disc())
        {
            info!(job_id = %job_id, run = job.run, reason = cause.reason().code(), "an optical read lost its disc more times than it may start again");
            return self.end_optical_read(state, &job_id, cause.reason()).await;
        }
        info!(job_id = %job_id, run = job.run, reason = cause.reason().code(), "an optical read waits for its disc");
        if let Some(read) = job.optical.as_mut() {
            read.disc_hold = Some(DiscHold { cause });
        }
        self.store_transcode_job(state, job).await?;
        self.requeue_transcode_job(state, &job_id, false).await?;
        state.optical_noted.remove(&job_id);
        if let Some(job) = state.jobs.get(&job_id) {
            self.note_optical_disc_hold(job, cause).await;
            self.count_optical_held(job);
        }
        Ok(())
    }

    /// Decide a read that waits for its disc: it waits while its drive has
    /// no ready disc, or the one it has was found not to be the read's; a
    /// disc not yet checked is checked behind the queue's lock.
    async fn dispatch_read_held_for_disc(
        &self,
        state: &mut QueueState,
        job_id: &str,
        read: &OpticalRead,
        connected: bool,
        busy: bool,
    ) {
        let queue = self.transcode_queue();
        queue.note_disc_wait(&read.worker_id);
        self.runtime
            .imports
            .optical_menu_fetches
            .stop_on(&read.worker_id, &read.drive_id)
            .await;
        self.note_transcode_waiting(state, job_id, refusal::JobReason::WaitingForDisc)
            .await;
        let generation = connected
            .then(|| self.optical_drive_now(&read.worker_id, &read.drive_id))
            .flatten()
            .and_then(|(generation, drive)| match drive {
                DriveState::Ready => Some(generation),
                _ => None,
            });
        let Some(generation) = generation else {
            return;
        };
        // A drive another job holds is checked once that job let it go: its
        // end has the queue decide again.
        if busy
            || state.held_elsewhere(&read.worker_id, read.resource())
            || !queue.disc_unchecked(job_id, generation)
        {
            return;
        }
        let Some(checking) = DiscCheck::begin(queue.clone(), job_id, read) else {
            return;
        };
        let import = state
            .jobs
            .get(job_id)
            .and_then(|job| job.subject.optical_import_id())
            .map(str::to_string);
        let (app, job_id, read) = (self.clone(), job_id.to_string(), read.clone());
        queue.spawn_optical(async move {
            if let Some(import) = &import
                && app.held_read_import_ended(import).await
            {
                return;
            }
            let found = app.check_returned_disc(&read, generation).await;
            app.returned_disc_checked(&checking, &job_id, generation, found)
                .await;
        });
    }

    /// Whether the disc in the read's drive at `generation` is the read's
    /// own: its navigation, read again, has the read's fingerprint.
    async fn check_returned_disc(&self, read: &OpticalRead, generation: u64) -> ReturnedDisc {
        let navigation = tokio::time::timeout(
            crate::optical::NAVIGATION_DEADLINE,
            self.services
                .config
                .transcode_worker_connections
                .optical_navigation(
                    &read.worker_id,
                    &crate::optical::navigation_job_id(),
                    &read.drive_id,
                    generation,
                ),
        )
        .await;
        let frame = match navigation {
            Ok(Ok(frame)) => frame,
            Ok(Err(failed)) if failed.error.is_busy() => return ReturnedDisc::Busy,
            // A disc that left meanwhile is checked when it is back.
            Ok(Err(_)) | Err(_) => {
                let still = self.optical_drive_now(&read.worker_id, &read.drive_id);
                return match still {
                    Some((now, DriveState::Ready)) if now == generation => ReturnedDisc::Unchecked,
                    _ => ReturnedDisc::Gone,
                };
            }
        };
        let expected = read.fingerprint.clone();
        tokio::task::spawn_blocking(move || {
            match scryer_transcode_link::navigation::decode(&frame) {
                Ok(navigation) => {
                    if blake3::Hash::from_bytes(navigation.fingerprint)
                        .to_hex()
                        .as_str()
                        == expected.as_str()
                    {
                        ReturnedDisc::Own
                    } else {
                        ReturnedDisc::Other
                    }
                }
                Err(_) => ReturnedDisc::Unchecked,
            }
        })
        .await
        .unwrap_or(ReturnedDisc::Unchecked)
    }

    /// Act on the check of the disc at `generation` for a read that still
    /// waits for its disc: its own lets the next run start, another or one
    /// that could not be checked keeps it waiting and says so.
    async fn returned_disc_checked(
        &self,
        checking: &DiscCheck,
        job_id: &str,
        generation: u64,
        found: ReturnedDisc,
    ) {
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        let Some(mut job) = state.jobs.get(job_id).cloned() else {
            return;
        };
        let Some(read) = job
            .optical
            .as_mut()
            .filter(|read| job.state == TranscodeJobState::Queued && read.disc_hold.is_some())
        else {
            return;
        };
        let cause = match found {
            ReturnedDisc::Own => {
                queue.forget_disc_check(job_id);
                read.disc_hold = None;
                read.disc_returns = read.disc_returns.saturating_add(1);
                None
            }
            ReturnedDisc::Other => {
                checking.ended(generation, DiscCheckEnd::Settled);
                Some(DiscHoldCause::OtherDisc)
            }
            ReturnedDisc::Unchecked => {
                checking.ended(generation, DiscCheckEnd::Failed);
                Some(DiscHoldCause::Unchecked)
            }
            ReturnedDisc::Busy => {
                checking.ended(generation, DiscCheckEnd::Busy);
                return;
            }
            ReturnedDisc::Gone => return,
        };
        if let Some(cause) = cause {
            let hold = Some(DiscHold { cause });
            if read.disc_hold == hold {
                return;
            }
            read.disc_hold = hold;
        }
        info!(
            job_id,
            generation,
            ?found,
            "checked the disc an optical read waits for"
        );
        if let Err(error) = self.store_transcode_job(&mut state, job.clone()).await {
            warn!(job_id, error = %error, "could not record the check of an optical read's disc");
            return;
        }
        match cause {
            Some(cause) => self.note_optical_disc_hold(&job, cause).await,
            None => {
                self.note_optical_read(
                    &job,
                    OpticalReadPhase::Queued,
                    self.optical_kept(&job).bytes,
                )
                .await;
                queue.ring();
            }
        }
    }

    /// Show the read's import held for its disc, and why.
    async fn note_optical_disc_hold(&self, job: &TranscodeJob, cause: DiscHoldCause) {
        self.change_optical_import_read(
            job,
            OpticalImportState::Open,
            OpticalReadPhase::HeldForDisc,
            Some(cause.reason().into()),
            self.optical_kept(job).bytes,
            None,
            false,
        )
        .await;
    }

    /// The readers a new run of `job` starts with after its run ended with
    /// `reason`, having `tried` these readers: the ones after the last that
    /// ran in the job's list, without those the worker could not start and
    /// without MakeMKV when it reports that unregistered. Only an end that
    /// [`PassReason::lets_next_reader_try`] falls back, never a read error,
    /// a hash mismatch or a damaged disc, and only once Scryer accepted a
    /// file of the run: before that the worker moves on by itself. A reader
    /// whose failure ends an attempt is tried again instead. Each fallback
    /// leaves fewer readers, so it cannot loop.
    fn optical_fallback_readers(
        &self,
        job: &TranscodeJob,
        worker_id: &str,
        reason: Option<PassReason>,
        tried: &[OpticalReaderTried],
    ) -> Option<Vec<OpticalReaderKind>> {
        if !reason?.lets_next_reader_try() {
            return None;
        }
        let read = job.optical.as_ref()?;
        if !job.ledger.pieces.iter().any(|piece| piece.run == job.run) {
            return None;
        }
        let failed = tried.iter().rfind(|tried| tried.started())?.reader;
        let at = read.readers.iter().position(|reader| *reader == failed)?;
        let unregistered = self.optical_reader_missing_registration(worker_id);
        let rest: Vec<OpticalReaderKind> = read.readers[at + 1..]
            .iter()
            .copied()
            .filter(|reader| !(unregistered && *reader == OpticalReaderKind::MakeMkv))
            .filter(|reader| {
                !tried
                    .iter()
                    .any(|tried| tried.reader == *reader && !tried.started())
            })
            .collect();
        (!rest.is_empty()).then_some(rest)
    }

    /// Finish the reads whose files were on their way into their import's
    /// folder when Scryer stopped, each in a task of its own.
    pub(super) fn resume_optical_placements(&self, state: &mut QueueState) {
        let placing: Vec<TranscodeJob> = state
            .jobs
            .values()
            .filter(|job| {
                job.state == TranscodeJobState::Running
                    && job
                        .optical
                        .as_ref()
                        .is_some_and(|read| read.placement.is_some())
            })
            .cloned()
            .collect();
        for job in placing {
            info!(job_id = %job.id, "finishing an optical read whose files had all come");
            self.spawn_optical_placement(state, job, true);
        }
    }

    /// Place what the run of a read delivered: its files go into the
    /// import's folder and the job ends placed. That it began is stored
    /// first, so a start after Scryer stopped halfway finishes it. The files
    /// move in a task of the queue's own with its lock released; until that
    /// ends, nothing else takes, stops or ends the job.
    async fn place_optical_read(
        &self,
        state: &mut QueueState,
        mut job: TranscodeJob,
    ) -> AppResult<()> {
        if state.places_read(&job.id) {
            return Ok(());
        }
        let Some(read) = job.optical.as_mut() else {
            return Ok(());
        };
        let resuming = read.placement.is_some();
        if !resuming {
            read.placement = Some(OpticalPlacement::Moving);
            self.store_transcode_job(state, job.clone()).await?;
        }
        self.spawn_optical_placement(state, job, resuming);
        Ok(())
    }

    /// Start the task that places `job`'s files. It is not dropped when the
    /// dispatcher stops, nor with the request that began it.
    fn spawn_optical_placement(&self, state: &mut QueueState, job: TranscodeJob, resuming: bool) {
        let (app, job_id) = (self.clone(), job.id.clone());
        state.placing.insert(job_id.clone());
        let placement = self.transcode_queue().optical_tasks.spawn(async move {
            let job_id = job.id.clone();
            let ended = app.run_optical_placement(job, resuming).await;
            if let Err(error) = &ended {
                warn!(job_id = %job_id, error = %error, "could not finish placing an optical read's files");
            }
            ended
        });
        state.optical_placements.insert(job_id, placement);
    }

    /// Move the files of a placement that began, holding no lock of the
    /// queue, and end its job: placed, or failed with what moved back where
    /// it was accepted.
    async fn run_optical_placement(&self, job: TranscodeJob, resuming: bool) -> AppResult<()> {
        #[cfg(test)]
        self.pass_placement_gate().await;
        let (job_id, run) = (job.id.clone(), job.run);
        let moved = self.move_optical_files(&job, resuming).await;
        let queue = self.transcode_queue();
        let mut state = queue.state.lock().await;
        state.placing.remove(&job_id);
        state.optical_placements.remove(&job_id);
        let Some(mut job) = state
            .jobs
            .get(&job_id)
            .filter(|job| job.state == TranscodeJobState::Running && job.run == run)
            .cloned()
        else {
            warn!(job_id = %job_id, "an optical read ended while its files were placed");
            return Ok(());
        };
        if let Err(reason) = moved {
            warn!(job_id = %job_id, reason = reason.code(), "could not move an optical read's files into its import's folder");
            return self.end_optical_read(&mut state, &job_id, reason).await;
        }
        if let Some(read) = job
            .optical
            .as_mut()
            .filter(|read| read.placement != Some(OpticalPlacement::Moved))
        {
            if read.reads_titles() {
                // Each title is as long as it arrived.
                let sizes: HashMap<u32, u64> = job
                    .ledger
                    .pieces
                    .iter()
                    .filter(|piece| piece.run == run)
                    .filter_map(|piece| Some((piece.item?, piece.size)))
                    .collect();
                let arrived: HashSet<&str> = read
                    .title_ends
                    .iter()
                    .filter(|title| title.reason.is_none())
                    .map(|title| title.disc_title_id.as_str())
                    .collect();
                for (index, file) in read.files.iter_mut().enumerate() {
                    file.length = u32::try_from(index)
                        .ok()
                        .filter(|_| arrived.contains(file.path.as_str()))
                        .and_then(|index| sizes.get(&index))
                        .copied()
                        .unwrap_or(0);
                }
            }
            if let Some(ranges) = &read.ranges {
                // Of the stretches only what a title that arrived plays was
                // kept.
                let whole: HashSet<&str> = read
                    .title_ends
                    .iter()
                    .filter(|title| title.reason.is_none())
                    .map(|title| title.disc_title_id.as_str())
                    .collect();
                let kept: HashSet<u32> = ranges
                    .titles
                    .iter()
                    .filter(|title| whole.contains(title.disc_title_id.as_str()))
                    .flat_map(|title| title.files.iter().copied())
                    .collect();
                for (index, file) in read.files.iter_mut().enumerate() {
                    if !u32::try_from(index).is_ok_and(|index| kept.contains(&index)) {
                        file.length = 0;
                    }
                }
            }
            read.title_ends.clear();
            read.held = None;
            read.placement = Some(OpticalPlacement::Moved);
            // The files are the import's now; the job's ledger no longer
            // names them, so its end removes nothing of them.
            job.ledger.pieces.retain(|piece| piece.run != run);
            self.store_transcode_job(&mut state, job).await?;
        }
        self.finish_optical_read(&mut state, &job_id, TranscodeJobState::Placed, None, None)
            .await
    }

    /// Move the accepted files of `job`'s run into its import's folder: the
    /// disc's into its `tree/`, or the chosen titles that arrived beside why
    /// each other did not. Of a read that stays on its worker, of the whole
    /// disc or of the stretches the titles play, only what the worker holds is
    /// noted. Nothing removes the folder or draws from it
    /// meanwhile. With `resuming`, a move cut short before goes on.
    async fn move_optical_files(
        &self,
        job: &TranscodeJob,
        resuming: bool,
    ) -> Result<(), OpticalReason> {
        let (Some(read), Some(scratch), Some(import)) = (
            job.optical.as_ref(),
            self.transcode_scratch().map(Path::to_path_buf),
            job.subject.optical_import_id().map(str::to_owned),
        ) else {
            return Err(optical_refusal::OpticalReason::ReadIncomplete);
        };
        if read.placement == Some(OpticalPlacement::Moved) {
            return Ok(());
        }
        let work: Box<dyn FnOnce() -> Result<(), OpticalReason> + Send> = if read.reads_chosen() {
            let titles = titles_of_run(job, &read.title_ends)
                .ok_or(optical_refusal::OpticalReason::ReadIncomplete)?;
            info!(job_id = %job.id, arrived = titles.sum(), missing = titles.missing.len(), on_worker = read.stays_on_worker(), "a read of chosen titles ended");
            let import = import.clone();
            Box::new(move || {
                let mut uploads = titles
                    .arrived
                    .iter()
                    .map(|(from, _)| from)
                    .chain(titles.ranges.iter().map(|(from, _)| from));
                if uploads.any(|from| !inside_transcode_scratch(&scratch, from)) {
                    return Err(optical_refusal::OpticalReason::ReadIncomplete);
                }
                if !titles.ranged.is_empty() {
                    return crate::optical::chosen_titles::keep_ranges_blocking(
                        &scratch,
                        &import,
                        titles.ranges,
                        titles.ranged,
                        titles.missing,
                        resuming,
                    );
                }
                crate::optical::chosen_titles::keep_titles_blocking(
                    &scratch,
                    &import,
                    titles.arrived,
                    titles.missing,
                    resuming,
                )
            })
        } else if read.stays_on_worker() {
            // Nothing moves: the files stay where they were read, and the
            // import keeps what its worker said of them.
            let held = read
                .held
                .clone()
                .filter(|_| read.held_whole())
                .ok_or(optical_refusal::OpticalReason::ReadIncomplete)?;
            info!(job_id = %job.id, worker_id = %held.worker_id, files = held.files.len(), "a disc read stays on its worker");
            let import = import.clone();
            Box::new(move || crate::optical::held_copy::keep_blocking(&scratch, &import, &held))
        } else {
            let files = read.files.clone();
            let pieces: Vec<TranscodePiece> = job
                .ledger
                .pieces
                .iter()
                .filter(|piece| piece.run == job.run)
                .cloned()
                .collect();
            let import = import.clone();
            Box::new(move || promote_blocking(&scratch, &import, &files, &pieces, resuming))
        };
        let folder = self.optical_previews_state().folders.lock(&import).await;
        tokio::task::spawn_blocking(move || {
            let _folder = folder;
            work()
        })
        .await
        .unwrap_or(Err(optical_refusal::OpticalReason::ReadIncomplete))
    }

    /// End a read failed with `reason`. The import stays open, so it can be
    /// read again; its space reservation ends.
    pub(super) async fn end_optical_read(
        &self,
        state: &mut QueueState,
        job_id: &str,
        reason: OpticalReason,
    ) -> AppResult<()> {
        self.finish_optical_read(state, job_id, TranscodeJobState::Failed, Some(reason), None)
            .await
    }

    async fn finish_optical_read(
        &self,
        state: &mut QueueState,
        job_id: &str,
        end: TranscodeJobState,
        reason: Option<OpticalReason>,
        detail: Option<String>,
    ) -> AppResult<()> {
        let Some(job) = state.jobs.get(job_id).cloned() else {
            return Ok(());
        };
        // Kept as a fact too, so the job's run shows it with its reason.
        let said = detail
            .iter()
            .map(|detail| RefusalFact::new(optical_refusal::WORKER_SAID_FACT, detail.clone()))
            .collect();
        let ending = self
            .prepare_transcode_job_end(job, end, reason.map(Into::into), said, detail)
            .await;
        self.store_transcode_job(state, ending.job.clone()).await?;
        let message = match reason {
            None => "the disc was read",
            Some(_) => "the disc read ended without every file",
        };
        self.finish_transcode_job_end(state, ending, message).await;
        self.transcode_queue().ring();
        Ok(())
    }

    /// The import's side of a read job's end, whatever ended it: a read
    /// placed leaves the disc ready, a cancel leaves it waiting for a new
    /// start, one whose every attempt failed leaves it paused for the
    /// operator, and any other end leaves it failed, both with the job's
    /// reason. Its space reservation ends either way.
    ///
    /// A failed read keeps how far its last run got: the bytes it had
    /// `received` and what its `reader` had read. One started over an
    /// earlier read that delivered nothing leaves that one ready again.
    pub(super) async fn optical_read_job_ended(
        &self,
        job: &TranscodeJob,
        received: u64,
        reader: Option<OpticalReaderProgress>,
    ) {
        self.transcode_queue().forget_disc_check(&job.id);
        let (phase, received, reader) = match job.state {
            TranscodeJobState::Placed => (
                OpticalReadPhase::Ready,
                job.optical.as_ref().map_or(0, OpticalRead::total_bytes),
                None,
            ),
            TranscodeJobState::Cancelled => (OpticalReadPhase::None, 0, None),
            _ if job
                .optical
                .as_ref()
                .is_some_and(OpticalRead::out_of_attempts) =>
            {
                (OpticalReadPhase::Paused, received, reader)
            }
            _ => (OpticalReadPhase::Failed, received, reader),
        };
        let failed = matches!(phase, OpticalReadPhase::Failed | OpticalReadPhase::Paused);
        let reason = failed.then(|| {
            job.reason
                .clone()
                .unwrap_or_else(|| optical_refusal::OpticalReason::ReadIncomplete.into())
        });
        self.change_optical_import_read(
            job,
            OpticalImportState::Open,
            phase,
            reason,
            received,
            reader,
            true,
        )
        .await;
        if phase != OpticalReadPhase::Ready
            && let Some(id) = job.subject.optical_import_id()
        {
            self.hold_titles_of_earlier_read(id);
        }
        if failed {
            self.count_optical_held(job);
        }
        // Its own task: a preview it starts takes no lock held here.
        if let Some(id) = job.subject.optical_import_id() {
            let (app, id) = (self.clone(), id.to_string());
            self.transcode_queue().spawn_optical(async move {
                app.optical_previews_after_read(&id).await;
            });
        }
        // This runs under the queue's lock; the titles' copies queue
        // through it, so they are queued from their own task.
        if phase == OpticalReadPhase::Ready
            && let Some(id) = job.subject.optical_import_id()
        {
            let (app, id) = (self.clone(), id.to_string());
            let read = job.optical.clone();
            self.transcode_queue()
                .spawn_optical_until(|stop| async move {
                    // The titles are checked against what the read could not
                    // read first: a disc a held title needs again stays in.
                    tokio::select! {
                        biased;
                        () = stop.cancelled() => {}
                        () = app.queue_optical_titles_if_ready(&id) => {}
                    }
                    if let Some(read) = read {
                        app.eject_disc_after_read(&id, &read, &stop).await;
                    }
                });
        }
    }

    /// Write a running read's phase and bytes to its import.
    async fn note_optical_read(&self, job: &TranscodeJob, phase: OpticalReadPhase, received: u64) {
        self.change_optical_import_read(
            job,
            OpticalImportState::Open,
            phase,
            None,
            received,
            None,
            false,
        )
        .await;
    }

    /// Write to its import that a read's run was given to `worker_id`, which
    /// has `received` of the `total` bytes. Its reader is shown as opening the
    /// disc from here on when only one can run. When either may, the worker
    /// says which it started, as it goes on with the reader of a copy it
    /// kept; a run that lacks nothing runs no reader.
    async fn note_optical_read_given(
        &self,
        job: &TranscodeJob,
        worker_id: &str,
        received: u64,
        total: u64,
    ) {
        let reader = job
            .optical
            .as_ref()
            .filter(|_| received < total)
            .and_then(|read| self.optical_only_reader(worker_id, &read.readers))
            .map(|kind| {
                OpticalReaderProgress::new(0, total, Some(OpticalReaderPhase::Preparing))
                    .by(Some(kind))
            });
        self.change_optical_import_read(
            job,
            OpticalImportState::Open,
            OpticalReadPhase::Reading,
            None,
            received,
            reader,
            false,
        )
        .await;
    }

    /// Put a read whose worker gave it up back in the queue, and show it
    /// queued on its import.
    pub(super) async fn requeue_optical_read(
        &self,
        state: &mut QueueState,
        job_id: &str,
        tell_worker: bool,
    ) -> AppResult<()> {
        // All its files came: they are placed, whatever became of the worker.
        if state.places_read(job_id) {
            return Ok(());
        }
        self.requeue_transcode_job(state, job_id, tell_worker)
            .await?;
        state.optical_noted.remove(job_id);
        if let Some(job) = state.jobs.get(job_id) {
            self.note_optical_read(job, OpticalReadPhase::Queued, self.optical_kept(job).bytes)
                .await;
            self.count_optical_held(job);
        }
        Ok(())
    }

    #[expect(
        clippy::too_many_arguments,
        reason = "one write records everything a read's change says of its import"
    )]
    async fn change_optical_import_read(
        &self,
        job: &TranscodeJob,
        state: OpticalImportState,
        phase: OpticalReadPhase,
        reason: Option<StoredTranscodeReason>,
        received: u64,
        reader: Option<OpticalReaderProgress>,
        release_reservation: bool,
    ) {
        let Some(id) = job.subject.optical_import_id() else {
            return;
        };
        let finished = match phase {
            OpticalReadPhase::Queued | OpticalReadPhase::HeldForDisc => {
                self.optical_kept(job).files
            }
            // Its files left the ledger; a chosen title that did not arrive
            // has no length.
            OpticalReadPhase::Ready => job.optical.as_ref().map_or(0, |read| {
                let arrived = read
                    .files
                    .iter()
                    .filter(|file| !read.reads_chosen() || file.length > 0)
                    .count();
                u32::try_from(arrived).unwrap_or(u32::MAX)
            }),
            OpticalReadPhase::None
            | OpticalReadPhase::Navigating
            | OpticalReadPhase::NavigationFailed
            | OpticalReadPhase::Reading
            | OpticalReadPhase::WaitingForWorker
            | OpticalReadPhase::Failed
            | OpticalReadPhase::Paused => run_finished(job),
        };
        // A read taken back stands nowhere.
        let attempts = job
            .optical
            .as_ref()
            .filter(|_| phase != OpticalReadPhase::None)
            .map_or_else(OpticalReadAttempts::default, |read| read.attempts(finished));
        let change = OpticalReadChange {
            id: id.to_string(),
            job_id: job.id.clone(),
            state,
            read_phase: phase,
            attention_code: reason.map(|reason| reason.code().to_string()),
            attempt: job.run,
            received_bytes: job
                .optical
                .as_ref()
                .map_or(received, |read| read.with_inspected(received)),
            reader_progress: reader,
            attempts,
            release_reservation,
            at: Utc::now(),
        };
        match self
            .services
            .workflow
            .imports
            .change_optical_read(&change)
            .await
        {
            Ok(true) => self.announce_optical_import(id).await,
            Ok(false) => {
                debug!(optical_import_id = id, job_id = %job.id, "an optical import no longer waits for this read");
            }
            Err(error) => {
                warn!(optical_import_id = id, job_id = %job.id, error = %error, "could not record an optical read's progress");
            }
        }
    }
}

/// One line for a read that failed: how its pass ended and what the worker
/// said of it.
fn warn_read_failed(
    job: &TranscodeJob,
    worker_id: &str,
    end: &TranscodePassEnd,
    reason: PassReason,
    detail: &Option<String>,
) {
    warn!(
        job_id = %job.id,
        worker_id,
        run = job.run,
        end = end.code.code(),
        reason = reason.code(),
        received_bytes = run_received(job),
        detail = detail.as_deref().map(tracing::field::debug),
        "an optical read failed"
    );
}

/// How a disc read's pass ended, as its worker said it.
pub(super) struct OpticalPassEnd<'a> {
    /// The import's reason; `None` for a pass that ended well.
    pub(super) reason: Option<PassReason>,
    pub(super) report: &'a OpticalReadReport,
    /// What the worker sent of a read it went on with; `None` when nothing
    /// was kept for the run, or no worker ran it.
    pub(super) kept: Option<OpticalReadKept>,
}

/// `report` with the files its read could not read whole. An unreadable
/// disc whose report names none leaves it unknown which, so every file of
/// the read is one, unless the worker looked at the titles' bytes: then each
/// title is judged by what was found of it, however the pass ended.
fn unreadable_files_named<'a>(
    job: &TranscodeJob,
    reason: Option<PassReason>,
    report: &'a OpticalReadReport,
) -> Cow<'a, OpticalReadReport> {
    let looked = report
        .evidence
        .as_ref()
        .is_some_and(|evidence| !evidence.titles.is_empty());
    if reason != Some(PassReason::DiscUnreadable) || !report.unreadable.is_empty() || looked {
        return Cow::Borrowed(report);
    }
    let files = job.optical.as_ref().map_or(&[][..], |read| &read.files);
    Cow::Owned(OpticalReadReport {
        unreadable: files
            .iter()
            .map(|file| OpticalUnreadableFile {
                path: file.path.clone(),
                bytes: None,
                doubt: OpticalFileDoubt::Reported,
            })
            .collect(),
        ..report.clone()
    })
}

/// Every file of the read arrived, and its reader reported no damage: it
/// only cannot vouch for them, which each title says for itself unless the
/// operator accepted that. The worker's pass still ends as an unreadable
/// disc's, which would tell people the disc could not be read, so the reader
/// is told as one whose files were used.
fn said_whole(report: &mut OpticalReadReport) {
    report.detail = None;
    report.cause = None;
    for tried in &mut report.tried {
        let end = tried.end.as_deref().and_then(PassReason::parse);
        if end == Some(PassReason::DiscUnreadable) {
            tried.end = None;
            tried.cause = None;
        }
    }
}

/// What the check of a waiting read's drive found.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ReturnedDisc {
    /// The read's own disc.
    Own,
    /// Another disc.
    Other,
    /// A disc still in the drive whose navigation could not be read.
    Unchecked,
    /// The worker or its drive could not take the check now.
    Busy,
    /// The disc or the worker went before the check ended.
    Gone,
}

fn read_progress(done: u64, total: u64) -> JobRunProgress {
    JobRunProgress {
        done: Some(i64::try_from(done).unwrap_or(i64::MAX)),
        total: Some(i64::try_from(total).unwrap_or(i64::MAX)),
        unit: Some(JobProgressUnit::Bytes),
        ..JobRunProgress::default()
    }
}

/// The accepted piece of each of `files`, in their order: `None` unless
/// every file has one whose size `fits` its length.
fn piece_of_each<'a>(
    files: &[super::super::OpticalReadFile],
    pieces: impl Iterator<Item = &'a TranscodePiece>,
    fits: fn(u64, u64) -> bool,
) -> Option<Vec<&'a TranscodePiece>> {
    let mut of_item: HashMap<u32, &TranscodePiece> = HashMap::new();
    for piece in pieces {
        if let Some(item) = piece.item {
            of_item.entry(item).or_insert(piece);
        }
    }
    files
        .iter()
        .enumerate()
        .map(|(index, file)| {
            of_item
                .get(&u32::try_from(index).ok()?)
                .copied()
                .filter(|piece| fits(piece.size, file.length))
        })
        .collect()
}

/// Whether the job reads chosen titles of its disc alone.
fn reads_chosen(job: &TranscodeJob) -> bool {
    job.optical.as_ref().is_some_and(OpticalRead::reads_chosen)
}

/// Where the clip stretches of a run are.
#[derive(Clone, Copy)]
enum StretchesOfRun<'a> {
    /// Sent to Scryer: the accepted pieces, by their place in the read.
    Sent(&'a HashMap<u32, &'a TranscodePiece>),
    /// On the worker that read them: what it said it holds.
    Held(Option<&'a scryer_domain::OpticalHeldCopy>),
}

/// What a run of chosen titles delivered.
#[derive(Debug, PartialEq, Eq)]
struct TitlesOfRun {
    /// Each title's upload, with the title.
    arrived: Vec<(PathBuf, crate::optical::chosen_titles::ArrivedTitle)>,
    /// The uploads of the clip stretches `ranged` play, each once; none when
    /// the stretches stay on their worker.
    ranges: Vec<(PathBuf, crate::optical::chosen_titles::KeptRange)>,
    /// The titles that were read as such stretches.
    ranged: Vec<crate::optical::chosen_titles::RangedTitle>,
    /// Each other title, with why it did not arrive.
    missing: Vec<(String, OpticalTitleReason)>,
}

impl TitlesOfRun {
    fn sum(&self) -> usize {
        self.arrived.len() + self.ranged.len()
    }
}

/// The titles of the job's current run, by whether their file, or every
/// stretch of a clip they play, was accepted, or is held by the worker it
/// stays on, and that worker calls it done in `ends`; `None` when none was.
fn titles_of_run(job: &TranscodeJob, ends: &[OpticalTitleRead]) -> Option<TitlesOfRun> {
    let read = job.optical.as_ref()?;
    let pieces: HashMap<u32, &TranscodePiece> = job
        .ledger
        .pieces
        .iter()
        .filter(|piece| piece.run == job.run)
        .filter_map(|piece| Some((piece.item?, piece)))
        .collect();
    let said: HashMap<&str, Option<OpticalTitleReason>> = ends
        .iter()
        .map(|title| (title.disc_title_id.as_str(), title.reason))
        .collect();
    let mut titles = TitlesOfRun {
        arrived: Vec::new(),
        ranges: Vec::new(),
        ranged: Vec::new(),
        missing: Vec::new(),
    };
    if let Some(ranges) = &read.ranges {
        let stretches = if read.stays_on_worker() {
            StretchesOfRun::Held(read.held.as_ref())
        } else {
            StretchesOfRun::Sent(&pieces)
        };
        titles.take_ranges(ranges, stretches, &said)?;
        return (titles.sum() > 0).then_some(titles);
    }
    for (index, file) in read.files.iter().enumerate() {
        let ended = said.get(file.path.as_str()).copied();
        let piece = u32::try_from(index)
            .ok()
            .and_then(|index| pieces.get(&index))
            .filter(|piece| piece.size <= file.length)
            .and_then(|piece| Some((piece, piece.blake3.clone()?)));
        match (ended, piece) {
            // A title the worker named no end for is not known whole.
            (Some(None), Some((piece, blake3))) => titles.arrived.push((
                PathBuf::from(&piece.path),
                crate::optical::chosen_titles::ArrivedTitle {
                    disc_title_id: file.path.clone(),
                    size: piece.size,
                    blake3,
                },
            )),
            (Some(Some(reason)), _) => titles.missing.push((file.path.clone(), reason)),
            (Some(None) | None, _) => titles
                .missing
                .push((file.path.clone(), OpticalTitleReason::NotRead)),
        }
    }
    (titles.sum() > 0).then_some(titles)
}

impl TitlesOfRun {
    /// The titles of a read of clip stretches: one arrived when its worker
    /// calls it done and each stretch it plays was accepted, or is held by
    /// that worker, at its length with its hash. Two titles share a stretch
    /// both play. `None` when the read's stretches do not merge.
    fn take_ranges(
        &mut self,
        ranges: &super::super::OpticalRangesRead,
        stretches: StretchesOfRun<'_>,
        said: &HashMap<&str, Option<OpticalTitleReason>>,
    ) -> Option<()> {
        use crate::optical::chosen_titles::{KeptRange, RangedTitle};
        let merged = ranges.merged()?;
        let held: HashMap<u32, &scryer_domain::OpticalHeldFile> = match stretches {
            StretchesOfRun::Sent(_) | StretchesOfRun::Held(None) => HashMap::new(),
            StretchesOfRun::Held(Some(copy)) => {
                copy.files.iter().map(|file| (file.index, file)).collect()
            }
        };
        let here = |index: &u32| {
            let range = merged.get(usize::try_from(*index).ok()?)?;
            let blake3 = match stretches {
                StretchesOfRun::Sent(pieces) => pieces
                    .get(index)
                    .filter(|piece| piece.size == range.length)?
                    .blake3
                    .clone()?,
                StretchesOfRun::Held(_) => held
                    .get(index)
                    .filter(|file| file.size == range.length && file.path == range.path)?
                    .blake3
                    .clone(),
            };
            Some(KeptRange {
                path: range.path.clone(),
                offset: range.offset,
                length: range.length,
                blake3,
            })
        };
        let mut taken = HashSet::new();
        for title in &ranges.titles {
            let id = title.disc_title_id.as_str();
            let files = match said.get(id).copied() {
                Some(None) => title.files.iter().map(here).collect::<Option<Vec<_>>>(),
                Some(Some(reason)) => {
                    self.missing.push((id.to_owned(), reason));
                    continue;
                }
                None => None,
            };
            let Some(files) = files.filter(|files| !files.is_empty()) else {
                self.missing
                    .push((id.to_owned(), OpticalTitleReason::NotRead));
                continue;
            };
            let held = match stretches {
                StretchesOfRun::Sent(pieces) => {
                    for (index, file) in title.files.iter().zip(&files) {
                        if taken.insert(*index)
                            && let Some(piece) = pieces.get(index)
                        {
                            self.ranges.push((PathBuf::from(&piece.path), file.clone()));
                        }
                    }
                    None
                }
                // Nothing of it moves. The worker names a file by its clip
                // alone, which two stretches of one clip share: from here on
                // each has the name of what it holds.
                StretchesOfRun::Held(copy) => copy.map(|copy| scryer_domain::OpticalHeldCopy {
                    worker_id: copy.worker_id.clone(),
                    read: copy.read.clone(),
                    files: title
                        .files
                        .iter()
                        .zip(&files)
                        .map(|(index, file)| scryer_domain::OpticalHeldFile {
                            index: *index,
                            path: file.file_name(),
                            size: file.length,
                            blake3: file.blake3.clone(),
                        })
                        .collect(),
                }),
            };
            self.ranged.push(RangedTitle {
                disc_title_id: id.to_owned(),
                files,
                held,
            });
        }
        Some(())
    }
}

/// Whether Scryer accepted every file of the read's current run, or the
/// worker the files stay on holds every one of them whole.
fn every_file_accepted(job: &TranscodeJob) -> bool {
    let run = job.run;
    job.optical.as_ref().is_some_and(|read| {
        if read.stays_on_worker() {
            return read.held_whole();
        }
        let pieces = job.ledger.pieces.iter().filter(|piece| piece.run == run);
        // A title's length is the most it may be.
        let fits: fn(u64, u64) -> bool = if read.reads_titles() {
            |size, most| size <= most
        } else {
            |size, length| size == length
        };
        piece_of_each(&read.files, pieces, fits).is_some()
    })
}

/// Rename each stream file's accepted piece to its disc path in `tree/`.
/// Every file must have its piece before any moves. With `resuming`, a move
/// cut short before goes on: a piece that is gone while a file of its length
/// is at its place in the tree was moved then. What a failure leaves moved
/// goes back, so the files stay whole where the next read looks for them.
fn promote_blocking(
    scratch: &Path,
    optical_import_id: &str,
    files: &[super::super::OpticalReadFile],
    pieces: &[TranscodePiece],
    resuming: bool,
) -> Result<(), OpticalReason> {
    let tree = folder::tree_folder(scratch, optical_import_id)
        .ok_or(optical_refusal::OpticalReason::ReadIncomplete)?;
    let accepted = piece_of_each(files, pieces.iter(), |size, length| size == length)
        .ok_or(optical_refusal::OpticalReason::ReadIncomplete)?;
    let mut moves: Vec<(PathBuf, PathBuf, u64)> = Vec::with_capacity(files.len());
    for (file, piece) in files.iter().zip(accepted) {
        if !folder::valid_disc_path(&file.path) {
            return Err(optical_refusal::OpticalReason::ReadIncomplete);
        }
        let from = PathBuf::from(&piece.path);
        if !inside_transcode_scratch(scratch, &from) {
            return Err(optical_refusal::OpticalReason::ReadIncomplete);
        }
        moves.push((from, tree.join(&file.path), file.length));
    }
    folder::create_parents_blocking(&tree, files.iter().map(|file| file.path.as_str()))?;
    folder::move_all_or_none_blocking(&moves, resuming, || {
        // The navigation files join the streams, so `tree/` is the disc
        // folder the title jobs read.
        let listing = folder::read_listing_blocking(scratch, optical_import_id)?;
        folder::copy_navigation_into_tree_blocking(scratch, optical_import_id, &listing)
    })
}

#[cfg(all(test, feature = "runtime-media-analysis"))]
#[path = "optical_read/placement_tests.rs"]
mod placement_tests;

#[cfg(test)]
mod progress_tests {
    use super::*;
    use scryer_domain::OpticalReaderPhase;

    fn reader(read_bytes: u64, total_bytes: u64) -> Option<OpticalReaderProgress> {
        Some(OpticalReaderProgress::new(read_bytes, total_bytes, None))
    }

    fn said(read_bytes: u64, phase: OpticalReaderPhase) -> OpticalReaderProgress {
        OpticalReaderProgress::new(read_bytes, 100, Some(phase))
    }

    /// The import is written the moment the reader has read all, however
    /// short ago the last write was, and then again only once a minute.
    #[test]
    fn the_end_of_the_reading_is_written_at_once() {
        let said = |read: u64| reader(read, 100).expect("progress");
        let mut noted = OpticalReadNoted::default();
        let start = Instant::now();
        assert!(noted.note_reader(said(10)));
        assert!(noted.due(start, Came::default()));
        assert!(noted.note_reader(said(60)));
        assert!(!noted.due(start, Came::default()));
        assert!(noted.note_reader(said(100)));
        assert!(
            noted.due(start, Came::default()),
            "the stage shown changes now"
        );
        assert!(!noted.due(start, Came::default()));
        assert!(noted.due(start + RECEIVED_EVERY, Came::default()));
    }

    /// Progress shows while it is made: the first bytes and the first file
    /// are written at once, and then each step, of what comes and of what the
    /// reader reads alike.
    #[test]
    fn progress_is_written_at_once_when_it_starts_and_at_each_step() {
        let of = 40 * ANNOUNCED_PIECE;
        let step = of / PROGRESS_STEPS;
        let came = |bytes, files| Came { bytes, files, of };
        let mut noted = OpticalReadNoted::default();
        let start = Instant::now();
        assert!(noted.due(start, came(0, 0)));
        assert!(!noted.due(start, came(0, 0)));
        assert!(noted.due(start, came(1, 0)), "the first bytes");
        assert!(noted.due(start, came(2, 1)), "the first file");
        assert!(!noted.due(start, came(step + 1, 2)));
        assert!(noted.due(start, came(step + 2, 2)));
        assert!(!noted.due(start, came(step + 3, 2)));
        let said = |read| OpticalReaderProgress::new(read, of, Some(OpticalReaderPhase::Reading));
        noted.note_reader(said(1));
        assert!(noted.due(start, came(step + 3, 2)), "it reads");
        noted.note_reader(said(step));
        assert!(!noted.due(start, came(step + 3, 2)));
        noted.note_reader(said(step + 1));
        assert!(noted.due(start, came(step + 3, 2)));
        assert!(noted.note_reader(said(step + 1).by(Some(OpticalReaderKind::MakeMkv))));
        assert!(noted.due(start, came(step + 3, 2)), "it is named");
    }

    /// A reader that ends short of its total has finished: the import is
    /// written at once and shows what Scryer receives. The reader that goes
    /// on after it is reading again, from nothing.
    #[test]
    fn a_reader_that_ends_short_has_finished_until_the_next_one_reads() {
        use OpticalReaderPhase::{Finished, Preparing, Reading};
        let mut noted = OpticalReadNoted::default();
        let start = Instant::now();
        assert!(noted.note_reader(said(97, Reading)));
        assert!(noted.due(start, Came::default()));
        assert!(noted.note_reader(said(97, Finished)));
        assert!(noted.due(start, Came::default()));
        assert_eq!(run_progress(noted.reader, 20, 90), read_progress(20, 90));
        assert!(!noted.note_reader(said(97, Finished)), "told again");
        assert!(noted.note_reader(said(0, Reading)));
        assert!(noted.due(start, Came::default()));
        assert_eq!(run_progress(noted.reader, 20, 90), read_progress(0, 100));
        assert_eq!(noted.reader.map(|reader| reader.phase), Some(Preparing));
        assert!(!noted.due(start, Came::default()));
        assert!(noted.note_reader(said(4, Reading)));
        assert!(
            noted.due(start, Came::default()),
            "the disc is open and is read now"
        );
        assert!(!noted.due(start, Came::default()));
        // Every byte read, and the reader not yet ended.
        assert!(noted.note_reader(said(100, Reading)));
        assert!(!noted.due(start, Came::default()));
    }

    /// What a reader read is checked on its worker after the reader ended:
    /// the check is a stage of its own, written at once, and what Scryer
    /// receives shows once it is over.
    #[test]
    fn a_check_of_what_was_read_shows_between_the_reading_and_the_copy() {
        use OpticalReaderPhase::{Checking, Finished, Reading};
        let mut noted = OpticalReadNoted::default();
        let start = Instant::now();
        assert!(noted.note_reader(said(100, Reading)));
        assert!(noted.note_reader(said(100, Finished)));
        assert!(noted.due(start, Came::default()));
        assert!(noted.note_reader(said(0, Checking)), "from nothing");
        assert!(noted.due(start, Came::default()));
        assert_eq!(noted.reader.map(|reader| reader.phase), Some(Checking));
        assert_eq!(run_progress(noted.reader, 0, 90), read_progress(0, 100));
        assert!(noted.note_reader(said(100, Checking)));
        assert_eq!(noted.reader.map(|reader| reader.finished()), Some(false));
        assert_eq!(run_progress(noted.reader, 0, 90), read_progress(100, 100));
        assert!(noted.note_reader(said(100, Finished)));
        assert!(noted.due(start, Came::default()));
        assert_eq!(run_progress(noted.reader, 20, 90), read_progress(20, 90));
    }

    #[test]
    fn a_late_notice_does_not_take_the_reading_back() {
        let said = |read: u64, total: u64| reader(read, total).expect("progress");
        let mut noted = OpticalReadNoted::default();
        assert!(noted.note_reader(said(60, 100)));
        assert!(!noted.note_reader(said(40, 100)));
        assert!(!noted.note_reader(said(60, 100)));
        assert_eq!(noted.reader, reader(60, 100));
        // Another reader reads another amount.
        assert!(noted.note_reader(said(5, 90)));
        assert_eq!(noted.reader, reader(5, 90));
    }

    #[test]
    fn a_run_shows_one_stage_at_a_time_never_their_sum() {
        // The reader is still reading on the worker: its progress.
        assert_eq!(run_progress(reader(30, 100), 0, 90), read_progress(30, 100));
        // A reader that sends as it reads: still the reader's, not added.
        assert_eq!(
            run_progress(reader(30, 100), 20, 90),
            read_progress(30, 100)
        );
        // The reader is done: the bytes Scryer received.
        assert_eq!(
            run_progress(reader(100, 100), 20, 90),
            read_progress(20, 90)
        );
        // No reader progress: the bytes received.
        assert_eq!(run_progress(None, 20, 90), read_progress(20, 90));
    }
}
