//! Transcode jobs served over the link.
//!
//! A job given to a worker is a lease in the link crate's [`Leases`], keyed
//! by the worker's id so it outlives a connection: a worker that drops off
//! and comes back finds its job, its run and what its uploads hold where it
//! left them. The source is named to the worker by an opaque handle made
//! from the job, its source path and size; reads are served from the
//! catalog file with a CRC64-NVMe per answer, and the CRC of every whole
//! unit served is kept per job so a restarted worker can vouch for what it
//! still holds.
//!
//! Uploads go into the job's own folder in Scryer's scratch, one file per
//! target, written at the offsets the lease admits. A finish is checked
//! against the file read back, and only then renamed to its piece name and
//! recorded on the job. The upload files are the only files this module
//! deletes, each by the exact path it created, when the job's lease ends;
//! a piece renamed into place belongs to the job from then on.
//!
//! Each run reads the source from its start, so the worker is asked to keep
//! all of it (`keep_from` 0) with every pass and every accepted piece.
//!
//! File work runs off the async runtime, at most [`IO_PERMITS`] at a time.
//! Nothing here stats the source per block: it is opened, and its size
//! checked, once per job.

use std::collections::{HashMap, HashSet};
use std::fs::{File, OpenOptions};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard};

use async_trait::async_trait;
use bytes::Bytes;
use scryer_application::transcoding::jobs::{
    TranscodePassEnd, TranscodePassOutcome, TranscodePiece, TranscodeRunAnswer,
    TranscodeSourceMode, TranscodeSourceUse, TranscodeStart, TranscodeWorkerRefusal,
    decode_link_json, encode_link_json, inside_transcode_scratch, refusal,
};
use scryer_application::transcoding::storage_mappings::MappedSource;
use scryer_application::{AppResult, AppUseCase};
use scryer_transcode_link::accept::{
    JobGrant, Leases, PassLease, SourceLease, UploadLease, UploadLimits,
};
use scryer_transcode_link::api::{MAX_OUTPUT_BYTES, Target, UNIT};
use scryer_transcode_link::mapped as link_mapped;
use scryer_transcode_link::messages::{
    CrcAnswer, CrcQuery, JobRefusal, PassEnd, PassReport, Push, SourceMode, UploadFinish,
};
use scryer_transcode_link::{ErrorKind, LinkError, crc64};
use tokio::sync::Semaphore;
use tracing::{debug, warn};

use crate::convert;
use crate::crc::Crc64;
use crate::registry::Registry;

/// Most file reads and writes the link runs at once.
pub const IO_PERMITS: usize = 8;
/// How far a worker's reads move on before the job's progress is updated.
const PROGRESS_STEP: u64 = 64 << 20;
/// The least a job's uploads may hold, whatever its source's size.
const MIN_OUTPUT_BUDGET: u64 = 1 << 30;
/// Bytes read at a time when a finished upload is checked.
const CHECK_CHUNK: usize = 1 << 20;
/// The source byte a restart of a run reads from: always the start.
const KEEP_FROM: u64 = 0;

/// What the served jobs ask of the use cases.
#[async_trait]
pub trait JobSink: Send + Sync {
    async fn read_progress(&self, job_id: &str, done: u64);
    async fn record_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> AppResult<bool>;
    async fn pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
    ) -> AppResult<TranscodeRunAnswer>;
    /// The job's source is not the size it was queued at; `found` is the
    /// size read, when the file was opened.
    async fn source_changed(&self, worker_id: &str, job_id: &str, found: Option<u64>);
    /// Whether Scryer's scratch has room for a new upload of the job.
    async fn scratch_room(&self, job_id: &str) -> bool;
}

#[async_trait]
impl JobSink for AppUseCase {
    async fn read_progress(&self, job_id: &str, done: u64) {
        self.transcode_job_read_progress(job_id, done).await;
    }

    async fn record_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> AppResult<bool> {
        self.record_transcode_piece(worker_id, job_id, piece).await
    }

    async fn pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
    ) -> AppResult<TranscodeRunAnswer> {
        self.transcode_pass_ended(worker_id, job_id, run, end).await
    }

    async fn source_changed(&self, worker_id: &str, job_id: &str, found: Option<u64>) {
        if let Err(error) = self
            .transcode_source_changed(worker_id, job_id, found)
            .await
        {
            warn!(job_id, error = %error, "could not end a transcode job whose source changed");
        }
    }

    async fn scratch_room(&self, job_id: &str) -> bool {
        self.transcode_scratch_room(job_id).await
    }
}

/// The CRC64-NVMe of each whole unit served, by unit index.
#[derive(Default)]
struct ServedUnits {
    crcs: Vec<u64>,
    held: Vec<u64>,
}

impl ServedUnits {
    fn insert(&mut self, unit: u64, crc: u64) {
        let Ok(index) = usize::try_from(unit) else {
            return;
        };
        if self.crcs.len() <= index {
            self.crcs.resize(index + 1, 0);
            self.held.resize(index / 64 + 1, 0);
        }
        self.crcs[index] = crc;
        self.held[index / 64] |= 1 << (index % 64);
    }

    fn get(&self, unit: u64) -> Option<u64> {
        let index = usize::try_from(unit).ok()?;
        let held = self.held.get(index / 64)? & (1 << (index % 64)) != 0;
        held.then(|| self.crcs[index])
    }

    fn is_empty(&self) -> bool {
        self.crcs.is_empty()
    }
}

/// An upload file being written.
#[derive(Clone)]
struct Part {
    path: PathBuf,
    file: Arc<File>,
}

/// A job leased to a worker.
struct Served {
    worker: String,
    handle: String,
    source: PathBuf,
    size: u64,
    file: Option<Arc<File>>,
    units: ServedUnits,
    /// The furthest source byte read, and the one last reported.
    read_to: u64,
    reported: u64,
    parts: HashMap<Target, Part>,
    /// Upload files this job created and has not yet renamed into a piece.
    /// Only these are ever deleted.
    created: HashSet<PathBuf>,
    /// Pieces renamed into place, so a finish sent again is answered alike.
    committed: HashMap<Target, TranscodePiece>,
}

#[derive(Default)]
struct Inner {
    jobs: HashMap<String, Served>,
    /// Workers whose run is settled at their next status.
    settle: HashSet<String>,
}

/// An upload block refused, with the bytes the target holds in order when
/// that tells the worker where to go on.
pub struct BlockRefusal {
    pub error: LinkError,
    pub received: Option<u64>,
}

impl From<LinkError> for BlockRefusal {
    fn from(error: LinkError) -> Self {
        Self {
            error,
            received: None,
        }
    }
}

pub struct LinkJobs {
    leases: Leases,
    registry: Arc<Registry>,
    /// Where uploads go: one folder per job. Without one, no job is given.
    scratch: Option<PathBuf>,
    io: Arc<Semaphore>,
    inner: Mutex<Inner>,
}

fn unknown() -> LinkError {
    LinkError::new(ErrorKind::LeaseUnknown, "no job is leased to this worker")
}

/// The source is not the size its job was queued at; the job has ended.
fn source_changed() -> LinkError {
    LinkError::new(
        ErrorKind::LeaseUnknown,
        "the source changed since the job was queued",
    )
}

fn io_error(what: &str, error: &io::Error) -> LinkError {
    LinkError::new(ErrorKind::Io, format!("{what}: {error}"))
}

fn busy() -> LinkError {
    LinkError::new(ErrorKind::Busy, "the job store could not take this")
}

/// The opaque name a worker reads a job's source by.
fn source_handle(job_id: &str, source: &Path, size: u64) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(job_id.as_bytes());
    hasher.update(&[0]);
    hasher.update(source.as_os_str().as_encoded_bytes());
    hasher.update(&[0]);
    hasher.update(&size.to_le_bytes());
    hasher.finalize().to_hex()[..32].to_string()
}

fn output_budget(size: u64) -> u64 {
    size.saturating_mul(2)
        .max(MIN_OUTPUT_BUDGET)
        .min(MAX_OUTPUT_BYTES)
}

#[cfg(unix)]
fn read_at(file: &File, buf: &mut [u8], offset: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::read_exact_at(file, buf, offset)
}

#[cfg(windows)]
fn read_at(file: &File, mut buf: &mut [u8], mut offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        match file.seek_read(buf, offset) {
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(read) => {
                buf = &mut buf[read..];
                offset += read as u64;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

#[cfg(unix)]
fn write_at(file: &File, buf: &[u8], offset: u64) -> io::Result<()> {
    std::os::unix::fs::FileExt::write_all_at(file, buf, offset)
}

#[cfg(windows)]
fn write_at(file: &File, mut buf: &[u8], mut offset: u64) -> io::Result<()> {
    use std::os::windows::fs::FileExt;
    while !buf.is_empty() {
        match file.seek_write(buf, offset) {
            Ok(0) => return Err(io::ErrorKind::WriteZero.into()),
            Ok(written) => {
                buf = &buf[written..];
                offset += written as u64;
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

/// Delete upload files by their exact paths, off the runtime. A path that
/// is not inside the scratch folder is kept and logged.
fn delete_parts(scratch: Option<&Path>, paths: Vec<PathBuf>) {
    let paths: Vec<PathBuf> = paths
        .into_iter()
        .filter(|path| {
            let inside = scratch.is_some_and(|root| inside_transcode_scratch(root, path));
            if !inside {
                warn!(
                    path = %path.display(),
                    reason = refusal::SCRATCH_PATH_OUTSIDE,
                    "kept a transcode upload file that is not inside the transcode scratch folder"
                );
            }
            inside
        })
        .collect();
    if paths.is_empty() {
        return;
    }
    let delete = move || {
        for path in paths {
            match std::fs::remove_file(&path) {
                Ok(()) => {}
                Err(error) if error.kind() == io::ErrorKind::NotFound => {}
                Err(error) => {
                    warn!(path = %path.display(), error = %error, "could not delete a transcode upload file");
                }
            }
        }
    };
    match tokio::runtime::Handle::try_current() {
        Ok(runtime) => {
            runtime.spawn_blocking(delete);
        }
        Err(_) => delete(),
    }
}

/// The mapped source as the link carries it.
fn mapped_source(source: &MappedSource) -> link_mapped::MappedSource {
    link_mapped::MappedSource {
        path: source.host_path.clone(),
        size_bytes: source.size_bytes,
        sample_bytes: source.sample_bytes,
        sample_blake3: source.sample_blake3,
    }
}

/// How a pass ended, as the job queue acts on it. A pass whose mapped
/// source read failed is told apart, so the job goes on over the link
/// without the failure counting against it.
pub fn pass_end(report: PassReport) -> TranscodePassEnd {
    let mapped_read_failed = report.end == PassEnd::PassSourceFailed
        && report
            .source
            .as_ref()
            .and_then(|source| source.fallback.as_deref())
            == Some(link_mapped::codes::READ_FAILED);
    let outcome = match report.end {
        PassEnd::PassDone => TranscodePassOutcome::Done,
        PassEnd::PassRefused => TranscodePassOutcome::Refused,
        PassEnd::PassNotHeld => TranscodePassOutcome::NotHeld,
        PassEnd::PassCancelled => TranscodePassOutcome::Cancelled,
        _ if mapped_read_failed => TranscodePassOutcome::MappedReadFailed,
        _ => TranscodePassOutcome::Failed,
    };
    TranscodePassEnd {
        outcome,
        code: report.end.code().to_string(),
        guard: report.guard,
        guard_filter: report.guard_filter,
        guard_stream: report.guard_stream,
        attachments: report.attachments,
        exit_code: report.exit_code,
        detail: report.detail,
        source: report.source.map(|source| TranscodeSourceUse {
            mode: match source.mode {
                SourceMode::Link => TranscodeSourceMode::Link,
                SourceMode::Mapped => TranscodeSourceMode::Mapped,
                SourceMode::Unknown => TranscodeSourceMode::Unknown,
            },
            fallback: source.fallback,
        }),
    }
}

/// Why a worker did not take a pushed job, as the job queue acts on it.
pub fn worker_refusal(reason: JobRefusal) -> TranscodeWorkerRefusal {
    match reason {
        JobRefusal::WorkerHoldsAnother => TranscodeWorkerRefusal::HoldsAnother,
        JobRefusal::SourceSizeOutOfRange => TranscodeWorkerRefusal::SourceSizeOutOfRange,
        JobRefusal::Unknown => TranscodeWorkerRefusal::Other,
    }
}

impl LinkJobs {
    pub fn new(registry: Arc<Registry>, scratch: Option<PathBuf>) -> Self {
        Self {
            leases: Leases::new(UploadLimits::default()),
            registry,
            scratch,
            io: Arc::new(Semaphore::new(IO_PERMITS)),
            inner: Mutex::new(Inner::default()),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    pub fn leases(&self) -> &Leases {
        &self.leases
    }

    /// Run blocking file work off the runtime, at most [`IO_PERMITS`] at once.
    async fn blocking<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, LinkError> + Send + 'static,
    ) -> Result<T, LinkError> {
        let _permit = self.io.acquire().await.map_err(|_| busy())?;
        tokio::task::spawn_blocking(work)
            .await
            .map_err(|_| LinkError::new(ErrorKind::Io, "a file task did not finish"))?
    }

    /// Lease the job to the worker and return the push that gives it. The
    /// same job, source and size again keeps what the lease holds.
    pub fn grant(&self, worker_id: &str, job_id: &str, source: &Path, size: u64) -> Push {
        let handle = source_handle(job_id, source, size);
        self.leases.grant(
            worker_id,
            JobGrant {
                job: job_id.to_string(),
                handle: handle.clone(),
                size,
                output_budget: output_budget(size),
            },
        );
        let replaced = {
            let mut inner = self.lock();
            let keep = inner
                .jobs
                .get(job_id)
                .is_some_and(|served| served.worker == worker_id && served.handle == handle);
            if keep {
                None
            } else {
                inner.jobs.insert(
                    job_id.to_string(),
                    Served {
                        worker: worker_id.to_string(),
                        handle: handle.clone(),
                        source: source.to_path_buf(),
                        size,
                        file: None,
                        units: ServedUnits::default(),
                        read_to: 0,
                        reported: 0,
                        parts: HashMap::new(),
                        created: HashSet::new(),
                        committed: HashMap::new(),
                    },
                )
            }
        };
        if let Some(old) = replaced {
            if old.worker != worker_id {
                self.leases.end(&old.worker, job_id);
            }
            delete_parts(self.scratch.as_deref(), old.created.into_iter().collect());
        }
        Push::Job {
            job: job_id.to_string(),
            handle,
            size,
            prefetch: Vec::new(),
            slice_units: None,
        }
    }

    /// The job's lease ends: upload files it was writing are deleted.
    pub fn end(&self, worker_id: &str, job_id: &str) {
        self.leases.end(worker_id, job_id);
        let removed = {
            let mut inner = self.lock();
            if inner
                .jobs
                .get(job_id)
                .is_some_and(|served| served.worker == worker_id)
            {
                inner.jobs.remove(job_id)
            } else {
                None
            }
        };
        if let Some(served) = removed {
            delete_parts(
                self.scratch.as_deref(),
                served.created.into_iter().collect(),
            );
        }
    }

    /// The worker was revoked or removed: every lease it held ends.
    pub fn end_worker(&self, worker_id: &str) {
        self.leases.end_worker(worker_id);
        let mut paths = Vec::new();
        {
            let mut inner = self.lock();
            inner.settle.remove(worker_id);
            inner.jobs.retain(|_, served| {
                if served.worker == worker_id {
                    paths.extend(served.created.drain());
                    false
                } else {
                    true
                }
            });
        }
        delete_parts(self.scratch.as_deref(), paths);
    }

    /// Jobs the worker holds a lease on.
    pub fn leased_jobs(&self, worker_id: &str) -> Vec<String> {
        self.leases.jobs(worker_id)
    }

    /// Settle the worker's run at its next status.
    pub fn settle_later(&self, worker_id: &str) {
        self.lock().settle.insert(worker_id.to_string());
    }

    /// Whether the worker's run is to be settled now.
    pub fn take_settle(&self, worker_id: &str) -> bool {
        self.lock().settle.remove(worker_id)
    }

    /// Give a worker the job the queue chose for it: the job and its pass.
    /// Returns whether its control stream took them; the lease stands either
    /// way, and the job is given again when the worker next connects.
    pub fn start(&self, worker_id: &str, start: &TranscodeStart) -> bool {
        if self.scratch.is_none() {
            return false;
        }
        let job = self.grant(
            worker_id,
            &start.job_id,
            &start.source_path,
            start.source_size,
        );
        self.leases.allow_run(worker_id, &start.job_id, start.run);
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: start.run,
            spec: Box::new(convert::pass_spec(&start.pass)),
            keep_from: Some(KEEP_FROM),
            mapped: start.mapped.as_ref().map(mapped_source),
        };
        self.registry.push(worker_id, &job) && self.registry.push(worker_id, &pass)
    }

    /// Stop the worker's job and end its lease.
    pub fn stop(&self, worker_id: &str, job_id: &str) {
        self.registry.push(
            worker_id,
            &Push::Cancel {
                job: job_id.to_string(),
            },
        );
        self.end(worker_id, job_id);
    }

    /// Do what the queue answered for the worker's job.
    pub fn act(&self, worker_id: &str, answer: TranscodeRunAnswer) {
        match answer {
            TranscodeRunAnswer::Nothing => {}
            TranscodeRunAnswer::Continue { job_id, run } => {
                self.leases.allow_run(worker_id, &job_id, run);
            }
            TranscodeRunAnswer::Start {
                job_id,
                run,
                pass,
                mapped,
            } => {
                if !self.leases.allow_run(worker_id, &job_id, run) {
                    debug!(job_id = %job_id, worker_id, "no lease for a transcode run; it is given at the next connection");
                    return;
                }
                let pass = Push::Pass {
                    job: job_id.clone(),
                    run,
                    spec: Box::new(convert::pass_spec(&pass)),
                    keep_from: Some(KEEP_FROM),
                    mapped: mapped.as_ref().map(mapped_source),
                };
                if !self.registry.push(worker_id, &pass) {
                    debug!(job_id = %job_id, worker_id, "no control stream took a transcode pass");
                    self.settle_later(worker_id);
                }
            }
            TranscodeRunAnswer::Drop { job_id } => self.stop(worker_id, &job_id),
        }
    }

    /// The served job a source lease names, held by this worker.
    fn served_file(
        &self,
        worker_id: &str,
        source: &SourceLease,
    ) -> Result<(Option<Arc<File>>, PathBuf), LinkError> {
        let inner = self.lock();
        let served = inner
            .jobs
            .get(source.job())
            .filter(|served| served.worker == worker_id && served.handle == source.handle())
            .ok_or_else(unknown)?;
        Ok((served.file.clone(), served.source.clone()))
    }

    /// The job's source, opened once and its size checked against the job.
    /// A source of another size ends the job.
    async fn source_file(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        source: &SourceLease,
    ) -> Result<Arc<File>, LinkError> {
        let (file, path) = self.served_file(worker_id, source)?;
        if let Some(file) = file {
            return Ok(file);
        }
        let size = source.size();
        let opened = self
            .blocking(move || {
                let file =
                    File::open(&path).map_err(|error| io_error("open the source", &error))?;
                // The size is read from the file already open, not by path.
                let len = file
                    .metadata()
                    .map_err(|error| io_error("read the source's size", &error))?
                    .len();
                Ok(if len == size {
                    Ok(Arc::new(file))
                } else {
                    Err(len)
                })
            })
            .await?;
        let opened = match opened {
            Ok(file) => file,
            Err(found) => {
                sink.source_changed(worker_id, source.job(), Some(found))
                    .await;
                return Err(source_changed());
            }
        };
        let mut inner = self.lock();
        let served = inner
            .jobs
            .get_mut(source.job())
            .filter(|served| served.worker == worker_id && served.handle == source.handle())
            .ok_or_else(unknown)?;
        Ok(served.file.get_or_insert(opened).clone())
    }

    /// `READ`: the bytes and their CRC64-NVMe.
    pub async fn read(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        source: &SourceLease,
        offset: u64,
        length: u64,
    ) -> Result<(Bytes, u64), LinkError> {
        let file = self.source_file(sink, worker_id, source).await?;
        let size = source.size();
        let len = usize::try_from(length)
            .map_err(|_| LinkError::new(ErrorKind::Protocol, "read too long"))?;
        let read = self
            .blocking(move || {
                let mut data = vec![0u8; len];
                match read_at(&file, &mut data, offset) {
                    Ok(()) => {}
                    // Shorter than when it was opened: it changed since.
                    Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => {
                        return Ok(None);
                    }
                    Err(error) => return Err(io_error("read the source", &error)),
                }
                let mut whole = Crc64::default();
                let mut units = Vec::new();
                for (index, chunk) in data.chunks(UNIT as usize).enumerate() {
                    whole.update(chunk);
                    let at = offset + index as u64 * UNIT;
                    // Whole units only, or the source's last one.
                    if offset % UNIT == 0
                        && (chunk.len() as u64 == UNIT || at + chunk.len() as u64 == size)
                    {
                        units.push((at / UNIT, crc64(chunk)));
                    }
                }
                Ok(Some((Bytes::from(data), whole.finish(), units)))
            })
            .await?;
        let Some((data, crc, units)) = read else {
            sink.source_changed(worker_id, source.job(), None).await;
            return Err(source_changed());
        };
        let progress = {
            let mut inner = self.lock();
            match inner
                .jobs
                .get_mut(source.job())
                .filter(|served| served.worker == worker_id && served.handle == source.handle())
            {
                Some(served) => {
                    for (unit, crc) in units {
                        served.units.insert(unit, crc);
                    }
                    served.read_to = served.read_to.max(offset + length);
                    let due = served.read_to >= served.reported.saturating_add(PROGRESS_STEP)
                        || (served.read_to == served.size && served.reported < served.size);
                    if due {
                        served.reported = served.read_to;
                        Some(served.read_to)
                    } else {
                        None
                    }
                }
                None => return Err(unknown()),
            }
        };
        if let Some(done) = progress {
            sink.read_progress(source.job(), done).await;
        }
        Ok((data, crc))
    }

    /// `POST /v1/crcs`: the CRCs of the units asked for that were served.
    pub fn crcs(
        &self,
        worker_id: &str,
        source: &SourceLease,
        body: &[u8],
    ) -> Result<Bytes, LinkError> {
        let malformed = || LinkError::new(ErrorKind::Protocol, "a malformed CRC query");
        let query: CrcQuery = decode_link_json(body).ok_or_else(malformed)?;
        query
            .count(source.size().div_ceil(UNIT))
            .ok_or_else(malformed)?;
        let answer = {
            let inner = self.lock();
            let served = inner
                .jobs
                .get(source.job())
                .filter(|served| served.worker == worker_id && served.handle == source.handle())
                .ok_or_else(unknown)?;
            if served.units.is_empty() {
                CrcAnswer {
                    known: false,
                    crcs: Vec::new(),
                }
            } else {
                CrcAnswer {
                    known: true,
                    crcs: query
                        .runs
                        .iter()
                        .flat_map(|&(first, end)| first..end)
                        .map(|unit| served.units.get(unit))
                        .collect(),
                }
            }
        };
        encode_link_json(&answer)
            .map(Bytes::from)
            .ok_or_else(|| LinkError::new(ErrorKind::Io, "could not encode the CRC answer"))
    }

    fn job_folder(&self, job_id: &str) -> Result<PathBuf, LinkError> {
        self.scratch
            .as_ref()
            .map(|scratch| scratch.join(job_id))
            .ok_or_else(|| LinkError::new(ErrorKind::Busy, "no transcode scratch is set"))
    }

    /// The upload file of a target, opened once and kept open. A new file
    /// is opened only while Scryer's scratch has room; otherwise the worker
    /// is told the core is busy and sends again.
    async fn part(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
    ) -> Result<Part, LinkError> {
        let target = upload.target();
        {
            let inner = self.lock();
            let served = inner
                .jobs
                .get(upload.job())
                .filter(|served| served.worker == worker_id)
                .ok_or_else(unknown)?;
            if let Some(part) = served.parts.get(&target) {
                return Ok(part.clone());
            }
        }
        let folder = self.job_folder(upload.job())?;
        if !sink.scratch_room(upload.job()).await {
            return Err(LinkError::new(
                ErrorKind::Busy,
                "Scryer's transcode scratch is short of free space",
            ));
        }
        let path = folder.join(format!("{}.part", target.name()));
        let open_path = path.clone();
        let file = self
            .blocking(move || {
                std::fs::create_dir_all(&folder)
                    .map_err(|error| io_error("create the job's scratch folder", &error))?;
                let file = OpenOptions::new()
                    .create(true)
                    .read(true)
                    .write(true)
                    .truncate(false)
                    .open(&open_path)
                    .map_err(|error| io_error("open an upload file", &error))?;
                Ok(Arc::new(file))
            })
            .await?;
        let mut inner = self.lock();
        let served = inner
            .jobs
            .get_mut(upload.job())
            .filter(|served| served.worker == worker_id)
            .ok_or_else(unknown)?;
        served.created.insert(path.clone());
        Ok(served
            .parts
            .entry(target)
            .or_insert(Part { path, file })
            .clone())
    }

    /// `PUT /v1/up`: one block, checked against its CRC64-NVMe and written
    /// at its offset.
    pub async fn upload_block(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        offset: u64,
        data: Bytes,
        crc: Option<u64>,
    ) -> Result<(), BlockRefusal> {
        let block = match self.leases.admit(upload, offset, data.len() as u64) {
            Ok(block) => block,
            Err(error) if error.kind() == ErrorKind::UploadOffset => {
                let received = self.leases.received(upload);
                return Err(BlockRefusal { error, received });
            }
            Err(error) => return Err(error.into()),
        };
        let part = self.part(sink, worker_id, upload).await?;
        self.blocking(move || {
            if crc != Some(crc64(&data)) {
                return Err(LinkError::new(
                    ErrorKind::UploadMismatch,
                    "the block does not match its CRC64-NVMe",
                ));
            }
            write_at(&part.file, &data, offset)
                .map_err(|error| io_error("write an upload block", &error))
        })
        .await?;
        block.written();
        Ok(())
    }

    /// `POST /v1/up/.../finish`: check the upload, rename it into a piece and
    /// record it on the job. Answers the source byte to keep from.
    pub async fn finish(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<u64, LinkError> {
        let target = upload.target();
        let sealed = match self.leases.seal(upload, &finish) {
            Ok(sealed) => sealed,
            Err(error) if error.kind() == ErrorKind::UploadCommitted => {
                let piece = self
                    .lock()
                    .jobs
                    .get(upload.job())
                    .filter(|served| served.worker == worker_id)
                    .and_then(|served| served.committed.get(&target).cloned());
                return match piece {
                    Some(piece) => self.record(sink, worker_id, upload, piece).await,
                    None => Err(error),
                };
            }
            Err(error) => return Err(error),
        };
        // An empty side stream is sealed without a block, so it has no file.
        let part = self.part(sink, worker_id, upload).await?;
        let size = finish.size;
        let expected = finish.crc;
        let check = part.clone();
        self.blocking(move || {
            check
                .file
                .set_len(size)
                .map_err(|error| io_error("size an upload file", &error))?;
            let mut crc = Crc64::default();
            let mut buf = vec![0u8; CHECK_CHUNK];
            let mut at = 0u64;
            while at < size {
                let len = (size - at).min(CHECK_CHUNK as u64) as usize;
                read_at(&check.file, &mut buf[..len], at)
                    .map_err(|error| io_error("read an upload file back", &error))?;
                crc.update(&buf[..len]);
                at += len as u64;
            }
            if crc.finish() != expected {
                return Err(LinkError::new(
                    ErrorKind::UploadMismatch,
                    "the upload does not match its CRC64-NVMe",
                ));
            }
            check
                .file
                .sync_all()
                .map_err(|error| io_error("sync an upload file", &error))
        })
        .await?;
        let piece_path = part.path.with_extension("mkv");
        // The file is closed before it is renamed.
        {
            let mut inner = self.lock();
            if let Some(served) = inner
                .jobs
                .get_mut(upload.job())
                .filter(|served| served.worker == worker_id)
            {
                served.parts.remove(&target);
            }
        }
        drop(part.file);
        let leases = self.leases.clone();
        let (from, to) = (part.path.clone(), piece_path.clone());
        self.blocking(move || {
            leases.commit(sealed, || {
                std::fs::rename(&from, &to).map_err(|error| io_error("rename an upload", &error))
            })
        })
        .await?;
        let piece = TranscodePiece {
            run: target.run(),
            segment: match target {
                Target::Video { index, .. } => Some(index),
                Target::Side { .. } => None,
            },
            path: piece_path.to_string_lossy().into_owned(),
            size,
            crc: expected,
        };
        {
            let mut inner = self.lock();
            if let Some(served) = inner
                .jobs
                .get_mut(upload.job())
                .filter(|served| served.worker == worker_id)
            {
                served.created.remove(&part.path);
                served.committed.insert(target, piece.clone());
            }
        }
        self.record(sink, worker_id, upload, piece).await
    }

    /// Record a piece on the job. A piece the job no longer wants is deleted
    /// by its exact path: this module created it.
    async fn record(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        piece: TranscodePiece,
    ) -> Result<u64, LinkError> {
        match sink
            .record_piece(worker_id, upload.job(), piece.clone())
            .await
        {
            Ok(true) => Ok(KEEP_FROM),
            Ok(false) => {
                if let Some(served) = self
                    .lock()
                    .jobs
                    .get_mut(upload.job())
                    .filter(|served| served.worker == worker_id)
                {
                    served.committed.remove(&upload.target());
                }
                delete_parts(self.scratch.as_deref(), vec![PathBuf::from(&piece.path)]);
                Err(unknown())
            }
            Err(error) => {
                warn!(job_id = %upload.job(), worker_id, error = %error, "could not record a transcode piece");
                Err(busy())
            }
        }
    }

    /// `POST /v1/report`: the end of a pass.
    pub async fn report(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        pass: &PassLease,
        report: PassReport,
    ) -> Result<(), LinkError> {
        if !self.leases.current(pass) {
            return Err(unknown());
        }
        let answer = sink
            .pass_ended(worker_id, pass.job(), pass.run(), pass_end(report))
            .await
            .map_err(|error| {
                warn!(job_id = %pass.job(), worker_id, error = %error, "could not record the end of a transcode pass");
                busy()
            })?;
        self.act(worker_id, answer);
        Ok(())
    }
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
