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
//! looked up first: each accepted file is recorded on the job, and a run
//! with nothing left to send ends well without reaching a worker.
//!
//! A chunk's request takes the file's lock, then a file-work permit; a
//! finish has a permit of its own kind before it waits for the lock, so
//! neither waits for what the other holds. The list of released reads is
//! locked before the jobs and the connections, never after them.

use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::Arc;

use bytes::Bytes;
use chrono::Utc;
use scryer_application::transcoding::jobs::{OpticalReadKept, OpticalReadStart, TranscodePiece};
use scryer_transcode_link::accept::{ChunkLease, UploadLease};
use scryer_transcode_link::checkin::Optical;
use scryer_transcode_link::chunks::{
    ChunkMap, Hash, KeptUse, MAX_KEEP_SECS, MAX_RELEASED_READS, ReadId, Resume,
};
use scryer_transcode_link::messages::{PassEnd, PassReport, Push, UploadFinish};
use scryer_transcode_link::read_cause::ReadCause;
use scryer_transcode_link::{ErrorKind, LinkError};
use tracing::{debug, info, warn};

use super::{JobSink, Lease, LinkJobs, busy, listed_index, unknown};
use crate::chunk_store::{self, HeldRead};
use crate::convert;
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
    /// Every file is held: there is nothing to give.
    Whole,
    /// It is given again when the worker's next status is settled.
    Later,
    /// The run's lease ended, or its job no longer wants it.
    Unwanted,
}

/// Whether both are the same run of the same read. When its import expires
/// is no part of that.
pub(super) fn same_run(held: &OpticalReadStart, start: &OpticalReadStart) -> bool {
    let import = |start: &OpticalReadStart| start.keep.as_ref().map(|keep| keep.import_id.clone());
    import(held) == import(start)
        && *held
            == OpticalReadStart {
                keep: held.keep.clone(),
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

/// Say why a disc read did not end well, as its worker's codes name it: once
/// for the pass and once for each reader it tried.
pub(super) fn log_read_causes(worker_id: &str, job_id: &str, run: u32, report: &PassReport) {
    if report.end == PassEnd::PassDone {
        return;
    }
    let causes = report
        .read_cause
        .iter()
        .chain(report.tried.iter().filter_map(|tried| tried.cause.as_ref()));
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
            "a disc read did not end well"
        );
    }
}

/// The report of a run whose files were all held, which no worker ran.
fn done_report() -> scryer_application::transcoding::jobs::TranscodePassEnd {
    use scryer_application::transcoding::jobs::{TranscodePassEnd, TranscodePassOutcome};
    TranscodePassEnd {
        outcome: TranscodePassOutcome::Done,
        code: PassEnd::PassDone.code().to_string(),
        facts: Vec::new(),
        guard: None,
        guard_filter: None,
        guard_stream: None,
        attachments: None,
        carried: None,
        exit_code: None,
        fields_found: None,
        ran: None,
        detail: String::new(),
        source: None,
    }
}

impl LinkJobs {
    /// The use cases, which a run given by a task of its own reports to.
    /// Without them every read is received in blocks.
    pub fn set_sink(&self, sink: Arc<dyn JobSink>) {
        let _ = self.sink.set(sink);
    }

    fn new_form(
        &self,
        start: &OpticalReadStart,
        spec: &scryer_transcode_command::PassSpec,
        optical: &Optical,
    ) -> Option<HeldRead> {
        if !optical.resume_reads
            || self.sink.get().is_none()
            || tokio::runtime::Handle::try_current().is_err()
        {
            return None;
        }
        // `None` as well for a read whose files cannot go in chunks.
        let read = ReadId::of(&start.fingerprint, spec)?;
        HeldRead::of(
            self.scratch.as_deref()?,
            &start.keep.as_ref()?.import_id,
            read,
        )
    }

    /// Allow the disc read's run on its lease, from the optical section of
    /// the worker's control connection's last check-in. `None` when the
    /// worker cannot take it.
    pub(super) fn allow_drive_read(
        &self,
        worker_id: &str,
        start: &OpticalReadStart,
    ) -> Option<ReadForm> {
        let optical = self
            .registry
            .with_optical_control(worker_id, |conn| {
                conn.worker.optical.clone().filter(|_| !conn.worker.off)
            })
            .flatten()?;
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
                let held = self.new_form(start, &spec, &optical);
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
            ReadForm::Blocks => self
                .leases
                .allow_disc_read(worker_id, job, run, &spec, &optical),
            ReadForm::Chunks(_) => self
                .leases
                .allow_resumed_read(worker_id, job, run, &spec, &optical),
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
        let Some(sink) = self.sink.get() else {
            return;
        };
        let given = self
            .give_run(sink.as_ref(), &worker_id, &start, &held, &job, &lease)
            .await;
        {
            let mut inner = self.lock();
            let Some(served) = inner
                .jobs
                .get_mut(&start.job_id)
                .filter(|served| Arc::ptr_eq(&served.lease, &lease))
            else {
                return;
            };
            served.starting = false;
            // A status the worker sent before this pass cannot say it runs
            // it, so it no longer settles this run.
            if matches!(given, Given::Pushed)
                && let Some(runs) = inner.settle.get_mut(&worker_id)
            {
                runs.remove(&start.job_id);
            }
        }
        let later = match given {
            Given::Pushed | Given::Unwanted => false,
            Given::Later => true,
            Given::Whole => {
                info!(job_id = %start.job_id, run = start.run, "every file of a disc read was already held");
                let ended = sink
                    .optical_read_ended(
                        &worker_id,
                        &start.job_id,
                        start.run,
                        done_report(),
                        None,
                        Default::default(),
                        None,
                    )
                    .await;
                match ended {
                    Ok(answer) => {
                        self.act(&worker_id, answer);
                        false
                    }
                    Err(error) => {
                        warn!(job_id = %start.job_id, error = %error, "could not record the end of a disc read");
                        true
                    }
                }
            }
        };
        if later {
            debug!(job_id = %start.job_id, worker_id, "a disc read's run is given again later");
            self.settle_later(&worker_id, [(start.job_id, start.run)]);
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
        if let Err(error) = self.open_read(held, lease).await {
            // The worker hears the same trouble when it asks what is held,
            // and the pass ends by it.
            warn!(job_id = %start.job_id, reason = error.code(), detail = error.detail(), "could not make a disc read's folder");
        }
        let mut whole = !start.files.is_empty();
        for (index, file) in (0u32..).zip(&start.files) {
            if lease.still().is_err() {
                return Given::Unwanted;
            }
            let locked = self.store.lock(held, index, file.length).await;
            match self.blocking(move || locked.accepted()).await {
                Ok(Some(_)) => {
                    let piece = held_piece(held, start.run, index, file.length);
                    match self
                        .record_held(sink, worker_id, &start.job_id, piece)
                        .await
                    {
                        Ok(()) => {}
                        Err(error) if error.kind() == ErrorKind::LeaseUnknown => {
                            return Given::Unwanted;
                        }
                        Err(_) => return Given::Later,
                    }
                }
                Ok(None) => whole = false,
                Err(error) => {
                    whole = false;
                    warn!(job_id = %start.job_id, file = index, reason = error.code(), detail = error.detail(), "could not read what is held of a disc read");
                }
            }
        }
        if lease.still().is_err() {
            return Given::Unwanted;
        }
        if whole {
            return Given::Whole;
        }
        let left = start
            .keep
            .as_ref()
            .map_or(0, |keep| (keep.expires_at - Utc::now()).num_seconds());
        let keep_secs =
            u32::try_from(left.max(1)).map_or(MAX_KEEP_SECS, |left| left.min(MAX_KEEP_SECS));
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: start.run,
            spec: Box::new(convert::disc_read_spec(start)),
            keep_from: None,
            mapped: None,
            resume: Some(Resume { keep_secs }),
        };
        if self.registry.push(worker_id, job) && self.registry.push(worker_id, &pass) {
            Given::Pushed
        } else {
            Given::Later
        }
    }

    /// Make the read's folder, which also says that the import has the
    /// read, and take the read off the list of released ones.
    async fn open_read(&self, held: &HeldRead, lease: &Arc<Lease>) -> Result<(), LinkError> {
        let turn = self.store.lock_folder(held).await;
        let (at, lease, released) = (held.clone(), lease.clone(), self.released.clone());
        self.blocking(move || {
            let _turn = turn;
            lease.still()?;
            let opened = at.open_blocking();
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
        let locked = self.store.lock(&held, index, size).await;
        self.blocking(move || {
            locked
                .chunks()?
                .or_else(|| ChunkMap::new(size))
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
        let locked = self.store.lock(&held, of, file.size()).await;
        self.blocking(move || {
            let stored = locked.store(&admitted, index, hash, &data);
            drop(locked);
            drop(admitted);
            stored.map(drop)
        })
        .await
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
        let (leases, store, on, at) = (
            self.leases.clone(),
            self.store.clone(),
            upload.clone(),
            held.clone(),
        );
        Self::blocking_within(&self.checks, move || {
            let accepted =
                leases.accept_chunks(&on, &finish, || Ok(store.lock_blocking(&at, index, size)));
            match accepted {
                Ok(()) => {}
                Err(error) if error.kind() == ErrorKind::UploadCommitted => {
                    let held = store.lock_blocking(&at, index, size).accepted()?;
                    if held.is_none() || held != finish.blake3 {
                        return Err(error);
                    }
                }
                Err(error) => return Err(error),
            }
            at.sync_blocking()
        })
        .await?;
        let piece = held_piece(&held, upload.target().run(), index, size);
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

    /// Bytes already held of the read `start` is a run of.
    pub async fn held_bytes(&self, start: &OpticalReadStart) -> u64 {
        let held = self
            .scratch
            .as_deref()
            .zip(start.keep.as_ref())
            .zip(ReadId::of(
                &start.fingerprint,
                &convert::disc_read_spec(start),
            ))
            .and_then(|((scratch, keep), read)| HeldRead::of(scratch, &keep.import_id, read));
        let Some(held) = held else {
            return 0;
        };
        let sizes: Vec<u64> = start.files.iter().map(|file| file.length).collect();
        match self
            .blocking(move || chunk_store::held_bytes_blocking(&held, &sizes))
            .await
        {
            Ok(bytes) => bytes,
            Err(error) => {
                warn!(job_id = %start.job_id, reason = error.code(), detail = error.detail(), "could not read what is held of a disc read");
                0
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
                let elsewhere = chunk_store::reads_elsewhere_blocking(&scratch, &of, &reads);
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
                        let inner = inner.lock().unwrap_or_else(|error| error.into_inner());
                        let leased: HashSet<ReadId> = inner
                            .jobs
                            .values()
                            .filter_map(|served| match &served.form {
                                Some(ReadForm::Chunks(held)) => Some(held.read),
                                Some(ReadForm::Blocks) | None => None,
                            })
                            .collect();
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
    /// while it was away.
    pub async fn offer_released(&self, id: ConnectionId) {
        let Some(released) = self.released.clone() else {
            return;
        };
        if !self.registry.wants_released(id) {
            return;
        }
        let registry = self.registry.clone();
        let offered = self
            .blocking(move || {
                released.with_released_blocking(Utc::now().timestamp(), |reads| {
                    registry.offer_released(id, reads);
                });
                Ok(())
            })
            .await;
        if let Err(error) = offered {
            debug!(
                reason = error.code(),
                "could not offer the released disc reads"
            );
        }
    }
}

/// An accepted file as the piece of run `run`. Its chunks were each checked
/// against their BLAKE3, so it carries no CRC64 of the whole.
fn held_piece(held: &HeldRead, run: u32, index: u32, size: u64) -> TranscodePiece {
    let path: PathBuf = held.accepted_path(index);
    TranscodePiece {
        run,
        segment: Some(index),
        item: Some(index),
        path: path.to_string_lossy().into_owned(),
        size,
        crc: None,
    }
}
