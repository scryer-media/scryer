//! Disc reads received in chunks and kept across runs.
//!
//! A read goes this way when its import keeps what it sends and the drive's
//! worker says it resumes reads; every other read is received in blocks and
//! kept for its run alone. Which of the two a run takes is decided when it
//! is first allowed and stands for that run. What is held of a read is named
//! by the import and by a [`ReadId`] made here from the job, never by
//! anything a worker says, so a later run of the same read, by whichever
//! worker, goes on from it. One lease at a time holds a read: another import
//! reading the same disc meanwhile is received in blocks.
//!
//! A run is given by a task of its own, as what the read already holds is
//! looked up first: the accepted files are recorded on the job, and a run
//! with nothing left to send ends without reaching a worker, by what was
//! said of its files when they were read ([`crate::read_record`]). If
//! nothing was said of one of them, the worker is given the run to say it.
//! A chosen title is as long as its worker says, up to what was asked for,
//! and is sent while its reader still writes it ([`Resume::size_later`]). It
//! counts as held only whole: MakeMKV may write another file from the
//! same title, so a worker that reads it anew sends what its own lacks here.
//! A read that waits for its worker or its disc ends the same way, without
//! either ([`LinkJobs::settled_read`]).
//!
//! A read whose files stay with its worker ([`Resume::hold`]) is a run in
//! chunks that sends none: nothing is looked up before it, nothing is kept
//! here of what it says, and its report names every file the worker holds,
//! which is the copy the import's titles are then made of. A worker that
//! cannot take it so is not given it at all.
//!
//! The form of a run in chunks is noted in the read's folder before the run
//! is given, so a restarted Scryer goes on with it. A run whose form cannot
//! be told is ended and another given: its uploads would all be refused.
//!
//! A chunk's request takes the file's lock, then a file-work permit; a
//! finish has a permit of its own kind before it waits for the lock, so
//! neither waits for what the other holds. The list of released reads is
//! locked before the jobs and the connections, never after them.

use std::collections::{BTreeMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use bytes::Bytes;
use chrono::Utc;
use scryer_application::AppResult;
use scryer_application::optical::refusal::PassReason;
use scryer_application::optical::{
    OpticalDiscPlace, OpticalHeldCopy, OpticalHeldFile, OpticalReadCauseKind, OpticalReadReport,
};
use scryer_application::transcoding::jobs::{
    OpticalReadFile, OpticalReadHeld, OpticalReadKept, OpticalReadStart, SettledOpticalRead,
    TranscodePiece, TranscodeRunAnswer,
};
use scryer_transcode_command::PassKind;
use scryer_transcode_link::accept::{ChunkLease, UploadLease};
use scryer_transcode_link::checkin::Optical;
use scryer_transcode_link::chunks::{
    AcceptedFile, ChunkMap, FileSize, Hash, KeptUse, MAX_KEEP_SECS, MAX_RELEASED_READS, ReadId,
    Resume, hash_header_value,
};
use scryer_transcode_link::clip_ranges::{RangeOutcome, RangeResult};
use scryer_transcode_link::messages::{PassEnd, PassReport, Push, UploadFinish};
use scryer_transcode_link::read_cause::{ReadCause, ReadCauseKind};
use scryer_transcode_link::titles::{TitleOutcome, TitleResult};
use scryer_transcode_link::{ErrorKind, LinkError};
use tracing::{debug, info, warn};

use super::{
    Inner, JobSink, Lease, LinkJobs, busy, listed_index, optical_read_report, pass_end, unknown,
};
use crate::chunk_store::{self, Accepted, FileLength, HeldRead};
use crate::convert;
use crate::read_record::{self, ReadRecord};
use crate::registry::ConnectionId;

/// How the files of a disc read's run are received.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum ReadForm {
    /// In blocks, into the job's folder, for this run alone.
    Blocks,
    /// In chunks, into the import's folder, kept for later runs.
    Chunks(HeldRead),
}

/// What became of giving a run.
enum Given {
    /// The worker's control stream took it.
    Pushed,
    /// Every file is held, and this is what was said of them: there is
    /// nothing to give.
    Whole(Box<PassReport>),
    /// It is given again when the worker's next status is settled.
    Later,
    /// The run's lease ended, or its job no longer wants it.
    Unwanted,
}

/// Whether both are the same run of the same read. When its import expires
/// and the menu language are no part of that.
pub(super) fn same_run(held: &OpticalReadStart, start: &OpticalReadStart) -> bool {
    let import = |start: &OpticalReadStart| start.keep.as_ref().map(|keep| keep.import_id.clone());
    import(held) == import(start)
        && *held
            == OpticalReadStart {
                keep: held.keep.clone(),
                menu_language: held.menu_language,
                ..start.clone()
            }
}

pub(super) fn kept_use(kept: KeptUse) -> OpticalReadKept {
    OpticalReadKept {
        files: kept.files,
        damaged: kept.damaged,
        chunks_sent: kept.chunks_sent,
        chunks_held: kept.chunks_held,
    }
}

/// Say why a disc read, or a direct request of a drive, did not end well, as
/// its worker's codes name it: once for the pass, once for each reader it
/// tried and once for what failed in a look at the disc, which may be the one
/// for its menu after a read that ended well.
///
/// A read whose files all arrived, and which its reader only cannot vouch
/// for, ended well: it is said as that, and what kept an earlier reader from
/// reading as that reader's.
pub(super) fn log_read_causes(worker_id: &str, job_id: &str, run: u32, report: &PassReport) {
    let unvouched = super::only_unvouched(report);
    if let Some(files) = unvouched {
        info!(
            worker_id,
            job_id,
            run,
            cause = OpticalReadCauseKind::Unvouched.code(),
            files,
            "a disc was read whole; its reader cannot confirm the files itself"
        );
    }
    let causes = report
        .read_cause
        .iter()
        .chain(report.tried.iter().filter_map(|tried| tried.cause.as_ref()))
        .filter(|_| report.end != PassEnd::PassDone)
        .filter(|cause| unvouched.is_none() || cause.kind != ReadCauseKind::Unvouched);
    for cause in causes {
        let ReadCause {
            kind, file, upload, ..
        } = cause;
        info!(
            worker_id,
            job_id,
            run,
            end = report.end.code(),
            cause = kind.code(),
            file,
            upload_stage = ?upload.map(|upload| upload.stage),
            upload_fault = ?upload.map(|upload| upload.kind),
            upload_status = upload.and_then(|upload| upload.status),
            upload_reason = upload.and_then(|upload| upload.reason).map(ErrorKind::code),
            read_whole = unvouched.is_some(),
            "{}",
            if unvouched.is_some() {
                "a reader could not read the disc; another read it"
            } else {
                "a disc read did not end well"
            }
        );
    }
    if let Some(fault) = &report.navigation_fault {
        info!(
            worker_id,
            job_id,
            run,
            end = report.end.code(),
            fault = fault.kind.code(),
            file = fault.file.as_deref(),
            length = fault.length,
            offset = fault.offset,
            io = fault.io.map(|io| io.kind.code()),
            io_code = fault.io.and_then(|io| io.code),
            drive_state = ?fault.state,
            detail = report.detail.as_str(),
            "a look at a disc failed"
        );
    }
}

/// Whether the read's files stay with the worker that reads them.
fn stays_with_worker(start: &OpticalReadStart) -> bool {
    match start.place {
        OpticalDiscPlace::Worker => true,
        OpticalDiscPlace::Scryer => false,
    }
}

/// The copy a worker says it holds of a read whose files stay with it. A
/// place that is not in the read is no file of it.
fn held_copy(
    worker_id: &str,
    start: &OpticalReadStart,
    report: &PassReport,
) -> Option<OpticalHeldCopy> {
    let read = ReadId::of(&start.fingerprint, &convert::disc_read_spec(start))
        .filter(|_| stays_with_worker(start))?;
    let file = |said: &AcceptedFile| {
        let file = start.files.get(usize::try_from(said.index).ok()?)?;
        Some(OpticalHeldFile {
            index: said.index,
            path: file.path.clone(),
            size: file.length,
            blake3: hash_header_value(&said.blake3),
        })
    };
    Some(OpticalHeldCopy {
        worker_id: worker_id.to_owned(),
        read: read.to_string(),
        files: report.accepted.iter().filter_map(file).collect(),
    })
}

/// What the use cases hear of a run's report: with a read of clip stretches,
/// each chosen title by the stretches it plays.
fn read_report_of(start: &OpticalReadStart, report: &PassReport) -> OpticalReadReport {
    let mut read = optical_read_report(report, &start.files);
    if let Some(ranges) = &start.ranges {
        read.titles = convert::range_titles(ranges, &report.ranges);
    }
    read
}

/// Whether the run is of the whole disc, and not of chosen titles alone.
fn reads_whole_disc(start: &OpticalReadStart) -> bool {
    start.titles.is_empty() && start.ranges.is_none()
}

/// Tell the use cases how a disc read's run ended.
pub(super) async fn read_ended(
    sink: &dyn JobSink,
    worker_id: &str,
    start: &OpticalReadStart,
    report: PassReport,
) -> AppResult<TranscodeRunAnswer> {
    let (job_id, run) = (start.job_id.as_str(), start.run);
    let reason = PassReason::of_report(report.end, report.guard.as_deref());
    let mut read = read_report_of(start, &report);
    read.held = held_copy(worker_id, start, &report);
    let kept = report.kept.map(kept_use);
    sink.optical_read_ended(worker_id, job_id, run, pass_end(report), reason, read, kept)
        .await
}

/// A run being given by a task. However the task ends, panicking among
/// them, its status may settle it again.
struct Giving {
    jobs: Arc<LinkJobs>,
    worker: String,
    job: String,
    run: u32,
    lease: Arc<Lease>,
    /// Whether the run is still marked as being given.
    marked: bool,
    /// Whether the run is to be given again.
    later: bool,
}

impl Giving {
    /// The run is no longer being given. Returns whether its lease stands.
    fn over(&mut self) -> bool {
        self.marked = false;
        let mut inner = self.jobs.lock();
        let served = inner
            .jobs
            .get_mut(&self.job)
            .filter(|served| Arc::ptr_eq(&served.lease, &self.lease));
        let stands = served.is_some();
        if let Some(served) = served {
            served.starting = false;
        }
        stands
    }
}

impl Drop for Giving {
    fn drop(&mut self) {
        if self.marked && !self.over() {
            return;
        }
        if self.later {
            debug!(job_id = %self.job, worker_id = %self.worker, "a disc read's run is given again later");
            self.jobs
                .settle_later(&self.worker, [(self.job.clone(), self.run)]);
        }
    }
}

impl LinkJobs {
    /// The use cases, which a run given by a task of its own reports to.
    /// Without them every read is received in blocks.
    pub fn set_sink(&self, sink: Arc<dyn JobSink>) {
        let _ = self.sink.set(sink);
    }

    fn new_form(&self, start: &OpticalReadStart, optical: &Optical) -> Option<HeldRead> {
        if !optical.resume_reads
            || self.sink.get().is_none()
            || tokio::runtime::Handle::try_current().is_err()
        {
            return None;
        }
        self.kept_read(start)
    }

    /// The read `start` is a run of, as its import keeps it; `None` when it
    /// is not kept, or its files cannot go in chunks.
    fn kept_read(&self, start: &OpticalReadStart) -> Option<HeldRead> {
        let read = ReadId::of(&start.fingerprint, &convert::disc_read_spec(start))?;
        HeldRead::of(
            self.scratch.as_deref()?,
            &start.keep.as_ref()?.import_id,
            read,
        )
    }

    /// Decide how the files of a run that a worker already has are received,
    /// from what was noted when the run was given. What cannot be read, or a
    /// read another job has taken meanwhile, leaves it undecided.
    pub async fn recall_form(&self, worker_id: &str, start: &OpticalReadStart) {
        let job = start.job_id.as_str();
        let undecided = self
            .lock()
            .jobs
            .get(job)
            .is_some_and(|served| served.worker == worker_id && served.form.is_none());
        if !undecided {
            return;
        }
        let form = match self.kept_read(start) {
            None => ReadForm::Blocks,
            Some(held) => {
                let (at, id, run) = (held.clone(), start.job_id.clone(), start.run);
                match self.blocking(move || at.has_run_blocking(&id, run)).await {
                    Ok(true) => ReadForm::Chunks(held),
                    Ok(false) => ReadForm::Blocks,
                    Err(error) => {
                        warn!(
                            job_id = job,
                            worker_id,
                            reason = error.code(),
                            detail = error.detail(),
                            "could not read how a disc read's run sends its files"
                        );
                        return;
                    }
                }
            }
        };
        let mut inner = self.lock();
        let taken = matches!(&form, ReadForm::Chunks(held) if inner.jobs.iter().any(|(other, served)| {
            other != job && matches!(&served.form, Some(ReadForm::Chunks(own)) if own.read == held.read)
        }));
        if let Some(served) = inner
            .jobs
            .get_mut(job)
            .filter(|served| served.worker == worker_id && !taken)
        {
            served.form.get_or_insert(form);
        }
    }

    /// Allow a run its worker already has to go on. False when it cannot, or
    /// when the form its files are sent in is not known.
    pub(super) fn allow_read_again(&self, worker_id: &str, start: &OpticalReadStart) -> bool {
        let decided = self
            .lock()
            .jobs
            .get(&start.job_id)
            .is_some_and(|served| served.worker == worker_id && served.form.is_some());
        decided && self.allow_drive_read(worker_id, start).is_some()
    }

    /// Allow the disc read's run on its lease, from the optical section of
    /// the worker's control connection's last check-in. `None` when the
    /// worker cannot take it.
    pub(super) fn allow_drive_read(
        &self,
        worker_id: &str,
        start: &OpticalReadStart,
    ) -> Option<ReadForm> {
        let (optical, ffmpeg) = self
            .registry
            .with_optical_control(worker_id, |conn| {
                let optical = conn.worker.optical.clone().filter(|_| !conn.worker.off)?;
                Some((optical, conn.ffmpeg.clone()))
            })
            .flatten()
            .filter(|(optical, _)| optical.hold_reads || !stays_with_worker(start))?;
        let spec = convert::disc_read_spec(start);
        let decided = self
            .lock()
            .jobs
            .get(&start.job_id)
            .filter(|served| served.worker == worker_id)?
            .form
            .clone();
        let mut superseded = Vec::new();
        let form = match decided {
            Some(form) => form,
            None => {
                let held = self.new_form(start, &optical);
                let mut inner = self.lock();
                let beside: Vec<(String, String, bool)> = inner
                    .jobs
                    .iter()
                    .filter(|(job, _)| **job != start.job_id)
                    .filter_map(|(job, served)| match (&served.form, &held) {
                        (Some(ReadForm::Chunks(other)), Some(held)) if other.read == held.read => {
                            Some((
                                served.worker.clone(),
                                job.clone(),
                                other.import == held.import,
                            ))
                        }
                        _ => None,
                    })
                    .collect();
                let form = match held {
                    Some(held) if beside.iter().all(|(_, _, own)| *own) => {
                        superseded = beside;
                        ReadForm::Chunks(held)
                    }
                    _ => ReadForm::Blocks,
                };
                let served = inner
                    .jobs
                    .get_mut(&start.job_id)
                    .filter(|served| served.worker == worker_id)?;
                served.form.get_or_insert(form).clone()
            }
        };
        // An earlier job of the same import still had the read.
        for (worker, job, _) in superseded {
            self.stop(&worker, &job);
        }
        let (job, run) = (start.job_id.as_str(), start.run);
        let allowed = match &form {
            // Its files would come here, where the read is not to be.
            ReadForm::Blocks if stays_with_worker(start) => false,
            ReadForm::Blocks if start.titles.is_empty() => self
                .leases
                .allow_disc_read(worker_id, job, run, &spec, &optical, &ffmpeg),
            ReadForm::Blocks => self
                .leases
                .allow_title_pass(worker_id, job, run, &spec, &optical, &ffmpeg),
            // Only a read of the whole disc has a menu's files to send first.
            ReadForm::Chunks(_) if reads_whole_disc(start) && !stays_with_worker(start) => self
                .leases
                .allow_menu_first_read(worker_id, job, run, &spec, &optical, &ffmpeg),
            ReadForm::Chunks(_) => self
                .leases
                .allow_resumed_read(worker_id, job, run, &spec, &optical, &ffmpeg),
        };
        allowed.then_some(form)
    }

    /// Give a run of a kept read, in a task of its own: at most one for each
    /// served read, dropped with the runtime. The caller may hold what
    /// recording a piece waits for.
    pub(super) fn give_resumed(
        self: &Arc<Self>,
        worker_id: &str,
        start: &OpticalReadStart,
        held: HeldRead,
        job: Push,
    ) -> bool {
        let lease = {
            let mut inner = self.lock();
            let Some(served) = inner.jobs.get_mut(&start.job_id) else {
                return false;
            };
            if std::mem::replace(&mut served.starting, true) {
                // The task giving it pushes to whatever connection is open.
                return true;
            }
            served.lease.clone()
        };
        let (jobs, worker_id, start) = (self.clone(), worker_id.to_owned(), start.clone());
        let mut giving = self
            .giving
            .lock()
            .unwrap_or_else(|error| error.into_inner());
        while giving.try_join_next().is_some() {}
        giving.spawn(async move { jobs.give(worker_id, start, held, job, lease).await });
        true
    }

    async fn give(
        self: Arc<Self>,
        worker_id: String,
        start: OpticalReadStart,
        held: HeldRead,
        job: Push,
        lease: Arc<Lease>,
    ) {
        let mut giving = Giving {
            jobs: self.clone(),
            worker: worker_id.clone(),
            job: start.job_id.clone(),
            run: start.run,
            lease: lease.clone(),
            marked: true,
            later: true,
        };
        let Some(sink) = self.sink.get() else {
            return;
        };
        let given = self
            .give_run(sink.as_ref(), &worker_id, &start, &held, &job, &lease)
            .await;
        if !giving.over() {
            giving.later = false;
            return;
        }
        match given {
            Given::Later => {}
            Given::Unwanted => giving.later = false,
            Given::Pushed => {
                giving.later = false;
                // A status the worker sent before this pass cannot say it
                // runs it, so it no longer settles this run.
                if let Some(runs) = self.lock().settle.get_mut(&worker_id) {
                    runs.remove(&start.job_id);
                }
            }
            Given::Whole(report) => {
                info!(job_id = %start.job_id, run = start.run, unreadable = report.unreadable.len(), "every file of a disc read was already held");
                let ended = read_ended(sink.as_ref(), &worker_id, &start, *report).await;
                match ended {
                    Ok(answer) => {
                        giving.later = false;
                        self.act(&worker_id, answer);
                    }
                    Err(error) => {
                        warn!(job_id = %start.job_id, error = %error, "could not record the end of a disc read");
                    }
                }
            }
        }
    }

    async fn give_run(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        start: &OpticalReadStart,
        held: &HeldRead,
        job: &Push,
        lease: &Arc<Lease>,
    ) -> Given {
        if let Err(error) = self.open_read(start, held, lease).await {
            // The worker hears the same trouble when it asks what is held,
            // and the pass ends by it.
            warn!(job_id = %start.job_id, reason = error.code(), detail = error.detail(), "could not make a disc read's folder");
        }
        // Nothing of a read whose files stay with its worker is held here.
        if stays_with_worker(start) {
            return self.push_run(worker_id, start, job);
        }
        let (store, at, on, wanted) = (
            self.store.clone(),
            held.clone(),
            lease.clone(),
            Wanted::of(start),
        );
        let looked = Self::blocking_within(&self.finishes, move || {
            let accepted = store.accepted_blocking(&at, &wanted.lengths, || on.still())?;
            let report = whole_report_blocking(&at, &wanted, &accepted)?;
            Ok((accepted, report))
        })
        .await;
        if lease.still().is_err() {
            return Given::Unwanted;
        }
        let report = match looked {
            Ok((accepted, report)) => {
                if let Some((file, error)) = accepted.unread.first() {
                    warn!(job_id = %start.job_id, files = accepted.unread.len(), file, reason = error.code(), detail = error.detail(), "could not read what is held of a disc read");
                }
                let pieces = held_pieces(held, start.run, &accepted);
                if !pieces.is_empty() {
                    match sink.record_pieces(worker_id, &start.job_id, pieces).await {
                        Ok(true) => {}
                        Ok(false) => return Given::Unwanted,
                        Err(error) => {
                            warn!(job_id = %start.job_id, worker_id, error = %error, "could not record the files held of a disc read");
                            return Given::Later;
                        }
                    }
                }
                report
            }
            Err(error) => {
                warn!(job_id = %start.job_id, reason = error.code(), detail = error.detail(), "could not read what is held of a disc read");
                None
            }
        };
        if lease.still().is_err() {
            return Given::Unwanted;
        }
        if let Some(report) = report {
            return Given::Whole(Box::new(report));
        }
        self.push_run(worker_id, start, job)
    }

    /// Push a run of a kept read: its job, then its pass.
    fn push_run(&self, worker_id: &str, start: &OpticalReadStart, job: &Push) -> Given {
        let hold = stays_with_worker(start);
        let left = start
            .keep
            .as_ref()
            .map_or(0, |keep| (keep.expires_at - Utc::now()).num_seconds());
        let keep_secs =
            u32::try_from(left.max(1)).map_or(MAX_KEEP_SECS, |left| left.min(MAX_KEEP_SECS));
        let spec = convert::disc_read_spec(start);
        let size_later = spec.kind == PassKind::DiscTitleRead && !hold;
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: start.run,
            spec: Box::new(spec),
            keep_from: None,
            mapped: None,
            resume: Some(Resume {
                keep_secs,
                menu_first: reads_whole_disc(start) && !hold,
                hold,
                size_later,
            }),
            title: None,
            menu_language: convert::menu_language(start),
            early_previews: false,
        };
        self.registry.drive_job_given(worker_id, &start.drive_id);
        if self.registry.push(worker_id, job) && self.registry.push(worker_id, &pass) {
            Given::Pushed
        } else {
            Given::Later
        }
    }

    /// Add to a run's report what was said before of the files that are held,
    /// and keep what this run says, before anyone is told. A run that says it
    /// sent every file, or a chosen title, and did not is incomplete. A worker
    /// that names the accepted files forgets what it said once it is answered,
    /// so when that cannot be kept the answer is busy and the report comes
    /// again.
    pub(super) async fn settle_report(
        &self,
        job_id: &str,
        held: HeldRead,
        lease: Arc<Lease>,
        start: &OpticalReadStart,
        mut report: PassReport,
    ) -> Result<PassReport, LinkError> {
        if stays_with_worker(start) {
            lease.still()?;
            // Each run names every file its worker holds anew, so there is
            // nothing said before to add.
            let holds: BTreeMap<u32, Hash> = report
                .accepted
                .iter()
                .map(|said| (said.index, said.blake3))
                .collect();
            let mut record = ReadRecord::default();
            record.settle(&mut report, &holds, &[]);
            report.accepted = record.said();
            return Ok(report);
        }
        let (store, wanted, job) = (self.store.clone(), Wanted::of(start), job_id.to_owned());
        let (own, names) = (job.clone(), !report.accepted.is_empty());
        let settled = Self::blocking_within(&self.finishes, move || {
            if let Err(error) = store.rest_blocking(&held) {
                debug!(job_id = %job, reason = error.code(), detail = error.detail(), "chunks of a disc read were not noted and are sent again");
            }
            let accepted = store.accepted_blocking(&held, &wanted.lengths, || lease.still())?;
            let unread: Vec<u32> = accepted.unread.iter().map(|(index, _)| *index).collect();
            let accepted = accepted.roots;
            let lacks = |index: &u32| !accepted.contains_key(index) && !unread.contains(index);
            if read_record::complete(report.end) && wanted.sent(&report).any(|index| lacks(&index))
            {
                warn!(job_id = %job, files = wanted.lengths.len(), accepted = accepted.len(), "a disc read ended without some of its files");
                report.end = PassEnd::PassUploadFailed;
            }
            let _turn = store.lock_folder_blocking(&held);
            lease.still()?;
            // Told without what was said before, the damage of earlier runs
            // would be lost: the worker sends its report again instead.
            let mut record = held.record_blocking()?;
            let complete = read_record::complete(report.end);
            let changed = record.settle(&mut report, &accepted, &unread);
            if complete && !read_record::complete(report.end) {
                warn!(job_id = %job, "a disc read ended without a last word on some of its files");
            }
            if changed && let Err(error) = held.keep_record_blocking(&record) {
                if names {
                    return Err(error);
                }
                // The next run is given to the worker, which says it again.
                warn!(job_id = %job, reason = error.code(), detail = error.detail(), "could not keep what was said of a disc read's files");
            }
            // What stands of each file, whichever run said it.
            report.accepted = record.said();
            Ok(report)
        })
        .await;
        settled.map_err(|error| match error.kind() {
            ErrorKind::StoreFull | ErrorKind::StoreFailed => {
                warn!(job_id = %own, reason = error.code(), detail = error.detail(), "could not keep a disc read's report; it is asked for again");
                busy()
            }
            // The lease ended, or the work was cut short.
            _ => error,
        })
    }

    /// Make the read's folder, which also says that the import has the
    /// read, note the run in it, and take the read off the list of released
    /// ones.
    async fn open_read(
        &self,
        start: &OpticalReadStart,
        held: &HeldRead,
        lease: &Arc<Lease>,
    ) -> Result<(), LinkError> {
        let turn = self.store.lock_folder(held).await;
        let (at, lease, released) = (held.clone(), lease.clone(), self.released.clone());
        let (job, run) = (start.job_id.clone(), start.run);
        self.blocking(move || {
            let _turn = turn;
            lease.still()?;
            let opened = at
                .open_blocking()
                .and_then(|()| at.note_run_blocking(&job, run));
            if let Some(released) = released {
                released.withdraw_blocking(at.read);
            }
            opened
        })
        .await
    }

    /// Record a file the store accepted. One the job no longer wants stays
    /// where it is: it belongs to the import.
    async fn record_held(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> Result<(), LinkError> {
        match sink.record_piece(worker_id, job_id, piece).await {
            Ok(true) => Ok(()),
            Ok(false) => Err(unknown()),
            Err(error) => {
                warn!(job_id, worker_id, error = %error, "could not record a file of a disc read");
                Err(busy())
            }
        }
    }

    /// The read an upload is of, as Scryer keeps it, and the file's index.
    fn held_upload(
        &self,
        worker_id: &str,
        upload: &UploadLease,
    ) -> Result<(HeldRead, u32), LinkError> {
        let index = listed_index(upload.target()).ok_or_else(unknown)?;
        let inner = self.lock();
        let served = inner
            .jobs
            .get(upload.job())
            .filter(|served| served.worker == worker_id)
            .ok_or_else(unknown)?;
        match &served.form {
            Some(ReadForm::Chunks(held)) => Ok((held.clone(), index)),
            Some(ReadForm::Blocks) | None => Err(unknown()),
        }
    }

    /// Which of `count` chunks from `from` are held of a file.
    pub async fn held_chunks(
        &self,
        worker_id: &str,
        file: &ChunkLease,
        from: u32,
        count: u32,
    ) -> Result<Bytes, LinkError> {
        let (held, index) = self.held_upload(worker_id, file.upload())?;
        let size = file.size();
        let mut locked = self.store.lock(&held, index, size).await;
        self.blocking(move || {
            // What is answered as held outlives a crash.
            locked.save()?;
            locked
                .chunks()?
                .or_else(|| ChunkMap::of(size))
                .and_then(|map| map.window(from, count))
                .map(Bytes::from)
                .ok_or_else(|| LinkError::new(ErrorKind::Protocol, "chunks outside the file"))
        })
        .await
    }

    /// Take chunk `index` of a file, whose BLAKE3 the worker says is `hash`.
    /// The chunk stays admitted, and the file locked, until the store is
    /// done with it, also when the request that sent it goes away.
    pub async fn upload_chunk(
        &self,
        worker_id: &str,
        file: &ChunkLease,
        index: u32,
        hash: Hash,
        data: Bytes,
    ) -> Result<(), LinkError> {
        let (held, of) = self.held_upload(worker_id, file.upload())?;
        let admitted = self.leases.admit_chunk(file, index, data.len() as u64)?;
        let mut locked = self.store.lock(&held, of, file.size()).await;
        let (stored, reopened, bytes) = self
            .blocking(move || {
                let stored = locked.store(&admitted, index, hash, &data);
                let (reopened, bytes) = (locked.reopened(), locked.held_bytes());
                drop(locked);
                drop(admitted);
                Ok((stored, reopened, bytes))
            })
            .await?;
        if reopened && let Some(sink) = self.sink.get() {
            // The read cannot end well with it in progress, also when this
            // fails: a run's end looks at the files themselves.
            let (job_id, run) = (file.upload().job(), file.upload().target().run());
            info!(
                job_id,
                worker_id,
                run,
                file = of,
                "an accepted file of a disc read is sent again with other bytes"
            );
            if let Err(error) = sink.withdraw_piece(worker_id, job_id, run, of).await {
                warn!(job_id, worker_id, run, file = of, error = %error, "could not withdraw a file of a disc read");
            }
        }
        stored?;
        if let Some(sink) = self.sink.get() {
            self.tell_arriving(sink.as_ref(), worker_id, file.upload(), bytes)
                .await;
        }
        Ok(())
    }

    /// The finish of a file sent in chunks: accept it when every chunk is
    /// held and they give its BLAKE3, and record it on the job. The file is
    /// not read again. A finish sent again finds it accepted.
    pub async fn finish_chunks(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<(), LinkError> {
        let (held, index) = self.held_upload(worker_id, upload)?;
        let size = finish.size;
        let hash = finish
            .blake3
            .ok_or_else(|| LinkError::new(ErrorKind::Protocol, "a disc file without its digest"))?;
        let (leases, store, on, at) = (
            self.leases.clone(),
            self.store.clone(),
            upload.clone(),
            held.clone(),
        );
        Self::blocking_within(&self.finishes, move || {
            let accepted = leases.accept_chunks(&on, &finish, || {
                // Its chunks are looked up on the disk.
                let mut locked = store.lock_blocking(&at, index, FileSize::Known(size));
                locked.save()?;
                Ok(locked)
            });
            match accepted {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::UploadCommitted => {
                    let held = store
                        .lock_blocking(&at, index, FileSize::Known(size))
                        .accepted()?;
                    if held.is_none() || held != finish.blake3 {
                        return Err(error);
                    }
                }
                Err(error) => return Err(error),
            }
            at.sync_blocking()
        })
        .await?;
        let piece = held_piece(&held, upload.target().run(), index, size, hash);
        self.record_held(sink, worker_id, upload.job(), piece)
            .await?;
        debug!(
            worker_id,
            job_id = %upload.job(),
            file = index,
            size,
            "a file of a disc read was accepted"
        );
        Ok(())
    }

    /// What is already held of the read `start` is a run of.
    pub async fn held_of(&self, start: &OpticalReadStart) -> OpticalReadHeld {
        let Some(held) = self.kept_read(start).filter(|_| !stays_with_worker(start)) else {
            return OpticalReadHeld::default();
        };
        let wanted = Wanted::of(start);
        match self
            .blocking(move || chunk_store::held_blocking(&held, &wanted.lengths))
            .await
        {
            Ok(held) => held,
            Err(error) => {
                warn!(job_id = %start.job_id, reason = error.code(), detail = error.detail(), "could not read what is held of a disc read");
                OpticalReadHeld::default()
            }
        }
    }

    /// How run `start` ends with no worker: every file of the read is held,
    /// and each was given its last word when it was read. `None` when a
    /// worker must send or say something. What an earlier run of the read
    /// still leases ends first, so none of its files changes after.
    pub async fn settled_read(&self, start: &OpticalReadStart) -> Option<SettledOpticalRead> {
        let held = self
            .kept_read(start)
            .filter(|_| !stays_with_worker(start))?;
        let mut looked = self.whole_read(&held, start).await?;
        let leased: Vec<(String, String)> = {
            let inner = self.lock();
            let given = inner
                .jobs
                .get(&start.job_id)
                .and_then(|served| served.drive.as_ref())
                .is_some_and(|given| given.run >= start.run);
            if given {
                // The run went to its worker meanwhile.
                return None;
            }
            inner
                .jobs
                .iter()
                .filter(|(job, served)| {
                    **job == start.job_id
                        || matches!(&served.form, Some(ReadForm::Chunks(other))
                            if other.read == held.read && other.import == held.import)
                })
                .map(|(job, served)| (served.worker.clone(), job.clone()))
                .collect()
        };
        if !leased.is_empty() {
            for (worker, job) in leased {
                self.stop(&worker, &job);
            }
            looked = self.whole_read(&held, start).await?;
        }
        let (pieces, report) = looked;
        info!(job_id = %start.job_id, run = start.run, unreadable = report.unreadable.len(), "every file of a disc read is held; its worker is not asked");
        Some(SettledOpticalRead {
            pieces,
            reason: PassReason::of_report(report.end, report.guard.as_deref()),
            report: read_report_of(start, &report),
            end: pass_end(report),
        })
    }

    /// Every file of the read as pieces of run `start`, and what was said of
    /// them; `None` unless all are held and have their last word.
    async fn whole_read(
        &self,
        held: &HeldRead,
        start: &OpticalReadStart,
    ) -> Option<(Vec<TranscodePiece>, PassReport)> {
        let (store, at, wanted) = (self.store.clone(), held.clone(), Wanted::of(start));
        let looked = Self::blocking_within(&self.finishes, move || {
            let accepted = store.accepted_blocking(&at, &wanted.lengths, || Ok(()))?;
            let report = whole_report_blocking(&at, &wanted, &accepted)?;
            Ok(report.map(|report| (accepted, report)))
        })
        .await;
        match looked {
            Ok(whole) => {
                whole.map(|(accepted, report)| (held_pieces(held, start.run, &accepted), report))
            }
            Err(error) => {
                warn!(job_id = %start.job_id, reason = error.code(), detail = error.detail(), "could not read what is held of a disc read");
                None
            }
        }
    }

    /// The import is over: what it still leases ends, writers are waited
    /// for, and its reads are released on the workers that keep them, now or
    /// when they next connect. Nothing is deleted here: the import cleanup
    /// that follows removes the import's folder. A read another import has
    /// is not released.
    pub async fn release_import(&self, import: &str) {
        let (Some(scratch), Some(released)) = (self.scratch.clone(), self.released.clone()) else {
            return;
        };
        let ended: Vec<(String, String, ReadId)> = self
            .lock()
            .jobs
            .iter()
            .filter_map(|(job, served)| match &served.form {
                Some(ReadForm::Chunks(held)) if held.import == import => {
                    Some((served.worker.clone(), job.clone(), held.read))
                }
                Some(ReadForm::Chunks(_) | ReadForm::Blocks) | None => None,
            })
            .collect();
        for (worker, job, _) in &ended {
            self.end(worker, job);
        }
        self.store.settled(import).await;
        let of = import.to_owned();
        let found = self
            .blocking(move || {
                let mut reads: HashSet<ReadId> = ended.iter().map(|(_, _, read)| *read).collect();
                reads.extend(chunk_store::reads_of_import_blocking(&scratch, &of)?);
                let elsewhere = chunk_store::reads_elsewhere_blocking(&scratch, Some(&of), &reads)?;
                reads.retain(|read| !elsewhere.contains(read));
                Ok(reads)
            })
            .await;
        let reads = match found {
            Ok(reads) if reads.is_empty() => return,
            Ok(reads) => reads,
            Err(error) => {
                // Its workers let the reads go when their time runs out.
                warn!(
                    import_id = import,
                    reason = error.code(),
                    detail = error.detail(),
                    "could not list an import's disc reads to release them"
                );
                return;
            }
        };
        let (inner, registry) = (self.inner.clone(), self.registry.clone());
        let done = self
            .blocking(move || {
                released.release_blocking(
                    || {
                        let leased = leased_reads(&inner);
                        reads
                            .into_iter()
                            .filter(|read| !leased.contains(read))
                            .take(MAX_RELEASED_READS)
                            .collect()
                    },
                    Utc::now().timestamp(),
                    |reads| registry.release_reads(reads),
                );
                Ok(())
            })
            .await;
        if let Err(error) = done {
            warn!(
                import_id = import,
                reason = error.code(),
                "could not release an import's disc reads"
            );
        }
    }

    /// Tell the worker on connection `id`, once, which reads were released
    /// while it was away. One that a job is reading, or that an import still
    /// has a folder for, is not named, whatever the list says: taking it off
    /// the list may have failed.
    pub async fn offer_released(&self, id: ConnectionId) {
        let Some(released) = self.released.clone() else {
            return;
        };
        let Some(scratch) = self
            .scratch
            .clone()
            .filter(|_| self.registry.wants_released(id))
        else {
            return;
        };
        let (inner, registry) = (self.inner.clone(), self.registry.clone());
        let offered = self
            .blocking(move || {
                let mut offered = Ok(());
                released.with_released_blocking(Utc::now().timestamp(), |mut reads| {
                    let listed: HashSet<ReadId> = reads.iter().copied().collect();
                    match chunk_store::reads_elsewhere_blocking(&scratch, None, &listed) {
                        Ok(mut used) => {
                            used.extend(leased_reads(&inner));
                            reads.retain(|read| !used.contains(read));
                            registry.offer_released(id, reads);
                        }
                        Err(error) => offered = Err(error),
                    }
                });
                offered
            })
            .await;
        if let Err(error) = offered {
            warn!(
                reason = error.code(),
                detail = error.detail(),
                "could not offer the released disc reads"
            );
        }
    }
}

/// The reads the served jobs receive in chunks.
fn leased_reads(inner: &Mutex<Inner>) -> HashSet<ReadId> {
    let inner = inner.lock().unwrap_or_else(|error| error.into_inner());
    inner
        .jobs
        .values()
        .filter_map(|served| match &served.form {
            Some(ReadForm::Chunks(held)) => Some(held.read),
            Some(ReadForm::Blocks) | None => None,
        })
        .collect()
}

/// The files a read is of.
struct Wanted {
    /// How long each may be, in the read's order.
    lengths: Vec<FileLength>,
    /// Whether they are chosen titles.
    titles: bool,
    /// The stretches of clips they are, in a read of those.
    ranges: Vec<scryer_transcode_command::MergedRange>,
}

impl Wanted {
    fn of(start: &OpticalReadStart) -> Self {
        let titles = !start.titles.is_empty();
        let length = |file: &OpticalReadFile| {
            if titles {
                FileLength::AtMost(file.length)
            } else {
                FileLength::Exactly(file.length)
            }
        };
        Self {
            lengths: start.files.iter().map(length).collect(),
            titles,
            ranges: start
                .ranges
                .as_ref()
                .and_then(|ranges| ranges.merged())
                .unwrap_or_default(),
        }
    }

    /// The files a run that ended complete with `report` says it sent: every
    /// file of the disc, or the titles it calls done.
    fn sent(&self, report: &PassReport) -> impl Iterator<Item = u32> {
        let done: Option<HashSet<u32>> = self.titles.then(|| {
            report
                .titles
                .iter()
                .filter(|title| title.outcome == TitleOutcome::Done)
                .map(|title| title.index)
                .collect()
        });
        (0u32..)
            .zip(&self.lengths)
            .map(|(index, _)| index)
            .filter(move |index| done.as_ref().is_none_or(|done| done.contains(index)))
    }
}

/// What was said of the `wanted` files when all of them are `accepted` and
/// have their last word; `None` otherwise.
fn whole_report_blocking(
    held: &HeldRead,
    wanted: &Wanted,
    accepted: &Accepted,
) -> Result<Option<PassReport>, LinkError> {
    if wanted.lengths.is_empty() || accepted.roots.len() != wanted.lengths.len() {
        return Ok(None);
    }
    let mut report = held.record_blocking()?.report(&accepted.roots);
    if let Some(report) = report.as_mut().filter(|_| wanted.titles) {
        report.titles = accepted
            .sizes
            .iter()
            .map(|(&index, &size)| TitleResult {
                index,
                outcome: TitleOutcome::Done,
                unmapped: None,
                bytes: Some(size),
                makemkv_title: None,
                cause: None,
            })
            .collect();
    }
    if let Some(report) = report.as_mut().filter(|_| !wanted.ranges.is_empty()) {
        // A worker keeps and sends only the stretches its reader vouched for.
        report.ranges = (0u32..)
            .zip(&wanted.ranges)
            .map(|(index, range)| RangeResult::new(index, range, RangeOutcome::VouchedByReader))
            .collect();
    }
    Ok(report)
}

/// The accepted files as pieces of run `run`.
fn held_pieces(held: &HeldRead, run: u32, accepted: &Accepted) -> Vec<TranscodePiece> {
    accepted
        .roots
        .iter()
        .filter_map(|(&index, &hash)| {
            let size = *accepted.sizes.get(&index)?;
            Some(held_piece(held, run, index, size, hash))
        })
        .collect()
}

/// An accepted file as the piece of run `run`. Its chunks were each checked
/// against their BLAKE3, so it carries the hash they give, the root of the
/// file's chunk map, and no CRC64 of the whole.
fn held_piece(held: &HeldRead, run: u32, index: u32, size: u64, hash: Hash) -> TranscodePiece {
    let path: PathBuf = held.accepted_path(index);
    TranscodePiece {
        run,
        segment: Some(index),
        item: Some(index),
        path: path.to_string_lossy().into_owned(),
        size,
        crc: None,
        blake3: Some(blake3::Hash::from_bytes(hash).to_hex().to_string()),
    }
}
