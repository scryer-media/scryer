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
//! a piece renamed into place belongs to the job from then on, and so does
//! a side stream's upload, which the job's next run goes on from. The files
//! of a disc read that is kept across runs are the import's, in its folder,
//! and go with it ([`held_reads`]).
//!
//! A run that goes on from held pieces still reads its source from the
//! start when one of its tracks starts over, so the worker is asked to keep
//! all of it (`keep_from` 0) with every pass and every accepted piece.
//!
//! File work runs off the async runtime, at most [`IO_PERMITS`] at a time.
//! Checking a finished upload reads the whole file back, which can take
//! minutes: at most [`CHECK_PERMITS`] run at a time, beside the other file
//! work rather than in its place, and a check stops at its next chunk once
//! the job's lease ends. A worker that only disconnects keeps its lease, so
//! its check goes on and the finish it sends again finds the result.
//! Nothing here stats the source per block: it is opened, and its size
//! checked, once per job.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

use async_trait::async_trait;
use bytes::Bytes;
use scryer_application::disk::{Disk, DiskFile, Open, Parents, ReadAt, Remove};
use scryer_application::optical::OpticalPreviewStart;
use scryer_application::optical::previews::{PREVIEW_RESOURCE, PREVIEW_RUN, is_preview_job};
use scryer_application::optical::refusal::CopyLost;
use scryer_application::optical::{
    OpticalFileDoubt, OpticalReadReport, OpticalReaderTried, OpticalTitleRead,
    OpticalUnreadableFile,
};
use scryer_application::reason_codes::StoredReason;
use scryer_application::transcoding::compare::{COMPARE_RUN, CompareHalf, CompareStart};
use scryer_application::transcoding::jobs::plan::{FieldTreatment, FoundFields, TranscodePass};
use scryer_application::transcoding::jobs::refusal::PassEndCode;
use scryer_application::transcoding::jobs::served_taps::ServedTaps;
use scryer_application::transcoding::jobs::worker_title::PassTitle;
use scryer_application::transcoding::jobs::{
    DiscAppendFault, KeptDiscSource, OpticalReadKept, OpticalReadStart, TranscodePassEnd,
    TranscodePassGuard, TranscodePassOutcome, TranscodePiece, TranscodeRunAnswer, TranscodeSource,
    TranscodeSourceMode, TranscodeSourceUse, TranscodeStart, TranscodeWorkerRefusal,
    decode_link_json, encode_link_json, inside_transcode_scratch, refusal,
};
use scryer_application::transcoding::record::{
    FieldsOutcome, FilmRateKept, FilmRateOutcome, ReportedFfmpeg, ReportedRun,
};
use scryer_application::transcoding::storage_mappings::MappedSource;
use scryer_application::transcoding::workers::FfmpegRelease;
use scryer_application::{AppResult, AppUseCase, RefusalFact};
use scryer_transcode_command::Fields;
use scryer_transcode_command::field_scan::{
    FieldClass, FieldScan, FilmRateOutcome as LinkFilmRate, KeptTimes,
};
use scryer_transcode_link::accept::{
    Commit, JobGrant, Leases, PassLease, Sealed, SourceLease, UploadLease, UploadLimits,
};
use scryer_transcode_link::api::{MAX_OUTPUT_BYTES, Target, UNIT};
use scryer_transcode_link::chunks::parse_hash_header;
use scryer_transcode_link::early_previews::EarlyPreview;
use scryer_transcode_link::kept as link_kept;
use scryer_transcode_link::kept_title as link_title;
use scryer_transcode_link::mapped as link_mapped;
use scryer_transcode_link::messages::{
    CrcAnswer, CrcQuery, DriveSource, JobRefusal, PROGRESS_NOTICE_EVERY_SECS, PassEnd, PassReport,
    Push, SourceMode, UploadFinish,
};
use scryer_transcode_link::{ErrorKind, LinkError, crc64};
use tokio::sync::{Semaphore, mpsc};
use tokio::task::JoinSet;
use tracing::{debug, warn};

use crate::chunk_store::ChunkStore;
use crate::convert;
use crate::crc::Crc64;
use crate::refusals::{Refusals, target_facts};
use crate::registry::{CONTROL_QUEUE, ConnectionId, Registry, StatusAt};
use crate::released::ReleasedReads;

/// Most file reads and writes the link runs at once.
pub const IO_PERMITS: usize = 8;
/// Most finished uploads read back at once.
pub const CHECK_PERMITS: usize = 8;
/// Most finishes of files sent in chunks, and looks at what is held of a
/// read, at once. They read no file whole, and wait for no one who does.
pub const FINISH_PERMITS: usize = 4;
/// The least a job's uploads may hold, whatever its source's size.
const MIN_OUTPUT_BUDGET: u64 = 1 << 30;
/// Bytes read at a time when a finished upload is checked.
const CHECK_CHUNK: usize = 1 << 20;
/// The source byte the worker keeps from for a restart of a run: the start,
/// which a restart may read again.
const KEEP_FROM: u64 = 0;
/// Most stopped jobs whose workers' last word is still listened for; the
/// oldest goes first.
const MOST_STOPPED: usize = 64;
/// The least time between two words to a disc read's job on how much of a
/// file is here: as often as its worker tells how far its reader is.
const ARRIVING_EVERY: Duration = Duration::from_secs(PROGRESS_NOTICE_EVERY_SECS);

#[path = "held_reads.rs"]
mod held_reads;
#[path = "navigation.rs"]
mod navigation;
use held_reads::ReadForm;
pub(crate) use navigation::takes as is_direct;

/// What the served jobs ask of the use cases.
#[async_trait]
pub trait JobSink: Send + Sync {
    async fn record_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> AppResult<bool>;
    /// [`Self::record_piece`] for the files of one run that were held before
    /// it. Returns false when the job no longer wants them.
    async fn record_pieces(
        &self,
        worker_id: &str,
        job_id: &str,
        pieces: Vec<TranscodePiece>,
    ) -> AppResult<bool> {
        for piece in pieces {
            if !self.record_piece(worker_id, job_id, piece).await? {
                return Ok(false);
            }
        }
        Ok(true)
    }
    /// The file recorded as segment `segment` of run `run` is being sent
    /// again with other bytes: it is no piece until it is recorded again.
    async fn withdraw_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        segment: u32,
    ) -> AppResult<()> {
        let _ = (worker_id, job_id, run, segment);
        Ok(())
    }
    /// `bytes` of file `index` of a disc read's run `run` are here, and the
    /// rest is on its way. Not every block or chunk is told of.
    async fn file_arriving(&self, worker_id: &str, job_id: &str, run: u32, index: u32, bytes: u64) {
        let _ = (worker_id, job_id, run, index, bytes);
    }
    async fn pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
    ) -> AppResult<TranscodeRunAnswer>;
    /// The worker of a job that was stopped said that the run's pass ended,
    /// with what its samples of the pictures found, if they found anything.
    async fn stopped_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        found: Option<FoundFields>,
    ) -> AppResult<()> {
        let _ = (worker_id, job_id, run, found);
        Ok(())
    }
    /// The job's source is not the size it was queued at; `found` is the
    /// size read, when the file was opened.
    async fn source_changed(&self, worker_id: &str, job_id: &str, found: Option<u64>);
    /// Whether Scryer's scratch has room for a new upload of the job.
    async fn scratch_room(&self, job_id: &str) -> bool;
    /// A disc read's pass ended; `reason` is the import's code for how,
    /// `None` when it ended well, `report` what the worker said of its
    /// readers, and `kept` what it sent of files it had kept from an earlier
    /// run.
    #[allow(clippy::too_many_arguments)]
    async fn optical_read_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
        reason: Option<scryer_application::optical::refusal::PassReason>,
        report: OpticalReadReport,
        kept: Option<OpticalReadKept>,
    ) -> AppResult<TranscodeRunAnswer> {
        let _ = (reason, report, kept);
        self.pass_ended(worker_id, job_id, run, end).await
    }
    /// A half of a comparison arrived at `path`. Returns false when the
    /// comparison no longer wants it.
    fn comparison_half(
        &self,
        worker_id: &str,
        job_id: &str,
        half: CompareHalf,
        path: &Path,
        size: u64,
    ) -> bool {
        let _ = (worker_id, job_id, half, path, size);
        false
    }
    /// A file of an optical preview arrived at `path`. Returns false when
    /// the preview no longer wants it.
    async fn optical_preview_file(
        &self,
        worker_id: &str,
        job_id: &str,
        target: Target,
        path: &Path,
        size: u64,
    ) -> bool {
        let _ = (worker_id, job_id, target, path, size);
        false
    }
    /// What the worker of the disc read `job_id` brought of the disc's menu,
    /// asked for in the menu language `language`: its pages, or why there are
    /// none. It is kept behind the caller, and never decides how the read
    /// ends.
    fn optical_menu_brought(
        &self,
        job_id: &str,
        language: Option<&'static str>,
        menu: scryer_application::optical::early_menu::FetchedMenu,
    ) {
        let _ = (job_id, language, menu);
    }
    /// The finished pages of the menu a worker fetches as `job_id`, while its
    /// pass goes on with the titles' early previews. They are kept behind the
    /// caller.
    fn optical_menu_pages(&self, worker_id: &str, job_id: &str, pages: Bytes) {
        let _ = (worker_id, job_id, pages);
    }
    /// One still of a title of the disc whose menu a worker fetches as
    /// `job_id`. Returns false when no more are wanted.
    async fn optical_early_preview(
        &self,
        worker_id: &str,
        job_id: &str,
        preview: EarlyPreview,
    ) -> bool {
        let _ = (worker_id, job_id, preview);
        false
    }
}

#[async_trait]
impl JobSink for AppUseCase {
    async fn record_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> AppResult<bool> {
        self.record_transcode_piece(worker_id, job_id, piece).await
    }

    async fn record_pieces(
        &self,
        worker_id: &str,
        job_id: &str,
        pieces: Vec<TranscodePiece>,
    ) -> AppResult<bool> {
        self.record_transcode_pieces(worker_id, job_id, pieces)
            .await
    }

    async fn withdraw_piece(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        segment: u32,
    ) -> AppResult<()> {
        self.withdraw_transcode_piece(worker_id, job_id, run, segment)
            .await
    }

    async fn file_arriving(&self, worker_id: &str, job_id: &str, run: u32, index: u32, bytes: u64) {
        self.optical_file_arriving(worker_id, job_id, run, index, bytes)
            .await;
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

    async fn stopped_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        found: Option<FoundFields>,
    ) -> AppResult<()> {
        self.transcode_stopped_pass_ended(worker_id, job_id, run, found)
            .await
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

    async fn optical_read_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        end: TranscodePassEnd,
        reason: Option<scryer_application::optical::refusal::PassReason>,
        report: OpticalReadReport,
        kept: Option<OpticalReadKept>,
    ) -> AppResult<TranscodeRunAnswer> {
        if let Some(kept) = kept {
            debug!(
                worker_id,
                job_id,
                run,
                files_kept = kept.files,
                files_damaged = kept.damaged,
                chunks_sent = kept.chunks_sent,
                chunks_held = kept.chunks_held,
                "a disc read went on from what its worker kept"
            );
        }
        self.optical_read_pass_ended(worker_id, job_id, run, end, reason, &report, kept)
            .await
    }

    fn comparison_half(
        &self,
        worker_id: &str,
        job_id: &str,
        half: CompareHalf,
        path: &Path,
        size: u64,
    ) -> bool {
        self.record_comparison_half(worker_id, job_id, half, path, size)
    }

    async fn optical_preview_file(
        &self,
        worker_id: &str,
        job_id: &str,
        target: Target,
        path: &Path,
        size: u64,
    ) -> bool {
        self.record_optical_preview_file(worker_id, job_id, target, path, size)
            .await
    }

    fn optical_menu_brought(
        &self,
        job_id: &str,
        language: Option<&'static str>,
        menu: scryer_application::optical::early_menu::FetchedMenu,
    ) {
        self.keep_optical_menu_of_read(job_id, language, menu);
    }

    fn optical_menu_pages(&self, worker_id: &str, job_id: &str, pages: Bytes) {
        self.keep_optical_menu_pages(worker_id, job_id, pages);
    }

    async fn optical_early_preview(
        &self,
        worker_id: &str,
        job_id: &str,
        preview: EarlyPreview,
    ) -> bool {
        self.keep_optical_early_preview(worker_id, job_id, preview)
            .await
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
    file: PartFile,
}

/// The open file of an upload. The last of its holders closes it, which may
/// wait for the disk: off the runtime, unless it is closed where it may wait.
#[derive(Clone)]
struct PartFile(Option<Arc<DiskFile>>);

impl PartFile {
    fn new(file: DiskFile) -> Self {
        Self(Some(Arc::new(file)))
    }

    fn file(&self) -> io::Result<&DiskFile> {
        self.0
            .as_deref()
            .ok_or_else(|| io::Error::from(io::ErrorKind::NotConnected))
    }

    /// Close it here. Blocking file work.
    fn close_blocking(mut self) {
        drop(self.0.take());
    }
}

impl Drop for PartFile {
    fn drop(&mut self) {
        if let Some(file) = self.0.take().and_then(Arc::into_inner) {
            off_runtime(move || drop(file));
        }
    }
}

/// The files the leases of one job made. What is noted of them has a lock
/// that is never held while the disk works: a name is marked as being worked
/// on instead, and only one lease at a time works on it.
#[derive(Default)]
struct JobFiles {
    table: Mutex<FileTable>,
    /// Told whenever file work on a name ended.
    rested: Condvar,
    /// Called as file work on a name begins.
    #[cfg(test)]
    on_work: Mutex<Option<Arc<OnWork>>>,
}

#[cfg(test)]
type OnWork = dyn Fn(&Path) + Send + Sync;

/// The files of a job's leases, by the lease each is of. A job leased again
/// may use the same names, also for the same run, while the files of its
/// earlier lease are still being deleted.
#[derive(Default)]
struct FileTable {
    /// Upload files created and not yet renamed into a piece.
    parts: HashMap<PathBuf, u64>,
    /// The pieces they became.
    pieces: HashMap<PathBuf, u64>,
    /// The names being created, renamed or deleted now, by the lease that
    /// does it.
    working: HashMap<PathBuf, u64>,
}

impl JobFiles {
    fn table(&self) -> MutexGuard<'_, FileTable> {
        self.table.lock().unwrap_or_else(|error| error.into_inner())
    }

    /// The table once `works` is over in it.
    fn rested(&self, works: impl Fn(&FileTable) -> bool) -> MutexGuard<'_, FileTable> {
        self.rested
            .wait_while(self.table(), |table| works(table))
            .unwrap_or_else(|error| error.into_inner())
    }

    /// Mark `names` as being worked on by `lease` and let the table go.
    fn work(
        &self,
        mut table: MutexGuard<'_, FileTable>,
        lease: u64,
        names: Vec<PathBuf>,
    ) -> Working<'_> {
        for name in &names {
            table.working.insert(name.clone(), lease);
        }
        drop(table);
        let working = Working { files: self, names };
        #[cfg(test)]
        {
            let on_work = self.on_work.lock().unwrap().clone();
            if let Some(on_work) = on_work {
                working.names.iter().for_each(|name| on_work(name));
            }
        }
        working
    }
}

/// Names whose file is being worked on, until this is dropped.
struct Working<'a> {
    files: &'a JobFiles,
    names: Vec<PathBuf>,
}

impl Drop for Working<'_> {
    fn drop(&mut self) {
        let mut table = self.files.table();
        for name in &self.names {
            table.working.remove(name);
        }
        drop(table);
        self.files.rested.notify_all();
    }
}

/// The life of a job's lease as its file work sees it. File work on a name
/// begins only while the lease stands, and what it made is noted before the
/// name is free again. An ending lease waits for its own work, so it finds
/// every file made for it, and none is made after. A file is only ever
/// deleted by the lease it is noted for.
struct Lease {
    ended: AtomicBool,
    /// Tells the job's leases apart.
    id: u64,
    files: Arc<JobFiles>,
}

impl Lease {
    fn still(&self) -> Result<(), LinkError> {
        if self.ended.load(Ordering::Acquire) {
            return Err(unknown());
        }
        Ok(())
    }

    /// Create the job's folder and open the upload file `path` in it, once
    /// no other work on that name goes on. A `kept` file outlives the lease.
    /// Blocking file work.
    fn open_part(&self, folder: &Path, path: &Path, kept: bool) -> Result<DiskFile, LinkError> {
        let table = self.files.rested(|table| table.working.contains_key(path));
        self.still()?;
        // An earlier lease's, about to be deleted for it. Its writers may
        // still hold it, so it is not written on.
        let replaces = !kept && table.parts.get(path).is_some_and(|owner| *owner != self.id);
        let working = self.files.work(table, self.id, vec![path.to_path_buf()]);
        let disk = Disk::process();
        disk.create_dir_blocking(folder, Parents::Create)
            .map_err(|error| io_error("create the job's scratch folder", &error.into()))?;
        if replaces {
            disk.remove_blocking(path, Remove::File)
                .map_err(|error| io_error("replace an upload file", &error.into()))?;
        }
        let file = disk
            .open_blocking(path, Open::create_or_keep())
            .map_err(|error| io_error("open an upload file", &error.into()))?;
        if !kept {
            self.files.table().parts.insert(path.to_path_buf(), self.id);
        }
        drop(working);
        // Ended meanwhile: the file is deleted with the lease's others.
        self.still()?;
        Ok(file)
    }

    /// Rename the verified upload file `part` to `piece`. The piece name is
    /// this job's own: a piece an earlier finish left under it is replaced,
    /// as a rename does. Never waits for other file work: a name being worked
    /// on is busy, and the finish is sent again. Blocking file work.
    fn place(&self, part: &Path, piece: &Path) -> Result<(), LinkError> {
        let table = self.files.table();
        self.still()?;
        if [part, piece]
            .iter()
            .any(|name| table.working.contains_key(*name))
        {
            return Err(busy());
        }
        let working = self.files.work(
            table,
            self.id,
            vec![part.to_path_buf(), piece.to_path_buf()],
        );
        Disk::process()
            .move_replacing_blocking(part, piece)
            .map_err(|error| io_error("rename an upload", &error.into()))?;
        let mut table = self.files.table();
        table.parts.remove(part);
        table.pieces.insert(piece.to_path_buf(), self.id);
        drop(table);
        drop(working);
        Ok(())
    }

    /// Delete the upload files still noted for this lease, which has ended,
    /// once its own file work is over. One a later lease of the job took
    /// over is that lease's. Blocking file work.
    fn delete_parts(&self, scratch: Option<&Path>) {
        let mut table = self.files.rested(|table| {
            table
                .working
                .iter()
                .any(|(name, by)| *by == self.id || table.parts.get(name) == Some(&self.id))
        });
        let own: Vec<PathBuf> = table
            .parts
            .extract_if(|_, owner| *owner == self.id)
            .map(|(path, _)| path)
            .collect();
        if own.is_empty() {
            return;
        }
        let working = self.files.work(table, self.id, own);
        remove_parts(scratch, working.names.iter().cloned());
    }

    /// Delete a piece its job does not want, unless a later lease of the job
    /// has put another in its place. Blocking file work.
    fn delete_piece(&self, scratch: Option<&Path>, piece: PathBuf) {
        let mut table = self
            .files
            .rested(|table| table.working.contains_key(&piece));
        if table.pieces.get(&piece) == Some(&self.id) {
            table.pieces.remove(&piece);
            let working = self.files.work(table, self.id, vec![piece]);
            remove_parts(scratch, working.names.iter().cloned());
        }
    }
}

/// An upload whose file is being renamed. However the work ends, panicking
/// or never run, a finish sent again finds where the file is.
struct Placing {
    inner: Arc<Mutex<Inner>>,
    job: String,
    target: Target,
    lease: Arc<Lease>,
    part: PathBuf,
    end: PlaceEnd,
}

/// How a rename left an upload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum PlaceEnd {
    /// The file is still at its upload path.
    Waits,
    /// At the piece's path.
    Placed,
    /// Its lease ended meanwhile, and the file was taken back.
    TakenBack,
}

impl Placing {
    fn ended(&mut self, end: PlaceEnd) {
        self.end = end;
    }
}

impl Drop for Placing {
    fn drop(&mut self) {
        let mut inner = self.inner.lock().unwrap_or_else(|error| error.into_inner());
        let Some(served) = inner
            .jobs
            .get_mut(&self.job)
            .filter(|served| Arc::ptr_eq(&served.lease, &self.lease))
        else {
            return;
        };
        let place = match self.end {
            PlaceEnd::Placed => Place::Done,
            PlaceEnd::Waits => Place::Waiting(std::mem::take(&mut self.part)),
            PlaceEnd::TakenBack => {
                served.taken.remove(&self.target);
                return;
            }
        };
        if let Some(taken) = served.taken.get_mut(&self.target) {
            taken.place = place;
        }
    }
}

/// A finish whose upload could not be checked, for a fault of Scryer's own:
/// the target stays sealed, and the same finish sent again checks it anew.
struct Unchecked {
    sealed: Sealed,
    finish: UploadFinish,
}

/// A verified upload and where its file is, so a finish sent again is
/// answered alike.
struct Taken {
    piece: TranscodePiece,
    place: Place,
}

enum Place {
    /// Its file is being renamed to the piece's name.
    Moving,
    /// The rename failed: the file is still at this upload path, and the
    /// finish sent again renames it.
    Waiting(PathBuf),
    /// At the piece's path.
    Done,
}

/// Whether a refusal is for a fault of Scryer's own, so the worker sends the
/// request again.
fn sent_again(kind: ErrorKind) -> bool {
    matches!(kind, ErrorKind::Busy | ErrorKind::Io)
}

/// What a running check is for: the job's lease, and the finish that asked.
/// Either one gone, the check has no one to answer and stops.
struct Wanted {
    lease: Arc<Lease>,
    asked: Weak<()>,
}

impl Wanted {
    fn still(&self) -> Result<(), LinkError> {
        if self.asked.strong_count() == 0 {
            return Err(unknown());
        }
        self.lease.still()
    }
}

/// Whether a job last told at `told` of a file on its way is told again.
fn arriving_due(told: Option<Instant>, now: Instant) -> bool {
    told.is_none_or(|told| now.duration_since(told) >= ARRIVING_EVERY)
}

/// The place an upload has in the list its pass was given: a disc file's or a
/// disc title's. Such an upload carries a BLAKE3 digest beside its transport
/// checksum, and its size is held to what the list allows by its lease.
fn listed_index(target: Target) -> Option<u32> {
    match target {
        Target::Disc { index, .. } | Target::Title { index, .. } => Some(index),
        Target::Video { .. }
        | Target::Side { .. }
        | Target::CompareSource { .. }
        | Target::CompareEncode { .. }
        | Target::Navigation { .. }
        | Target::MenuPages { .. }
        | Target::EarlyPreview { .. }
        | Target::Still { .. }
        | Target::Clip { .. } => None,
    }
}

/// Read the persisted bytes once. Disc files and titles carry a digest in
/// addition to the transport checksum. `chunk` runs before each chunk is read, and
/// its error ends the check.
fn verify_upload(
    check: &Part,
    target: Target,
    finish: &UploadFinish,
    chunk: impl Fn() -> Result<(), LinkError>,
) -> Result<(), LinkError> {
    chunk()?;
    let size = finish.size;
    let expected = finish.crc;
    let file = check
        .file
        .file()
        .map_err(|error| io_error("read an upload file back", &error))?;
    file.set_len(size)
        .map_err(|error| io_error("size an upload file", &error))?;
    let mut digest = listed_index(target).map(|_| blake3::Hasher::new());
    let mut crc = Crc64::default();
    let mut buf = vec![0u8; CHECK_CHUNK];
    let mut at = 0u64;
    while at < size {
        chunk()?;
        let len = (size - at).min(CHECK_CHUNK as u64) as usize;
        match Disk::process().read_exact_at_blocking(&check.path, file, &mut buf[..len], at) {
            Ok(ReadAt::Filled) => {}
            Ok(ReadAt::Short) => {
                return Err(io_error(
                    "read an upload file back",
                    &io::ErrorKind::UnexpectedEof.into(),
                ));
            }
            Err(error) => return Err(io_error("read an upload file back", &error.into())),
        }
        crc.update(&buf[..len]);
        if let Some(hash) = &mut digest {
            hash.update(&buf[..len]);
        }
        at += len as u64;
    }
    if crc.finish() != expected {
        return Err(LinkError::new(
            ErrorKind::UploadMismatch,
            "the upload does not match its CRC64-NVMe",
        ));
    }
    if let Some(hash) = digest
        && Some(*hash.finalize().as_bytes()) != finish.blake3
    {
        return Err(LinkError::new(
            ErrorKind::UploadMismatch,
            "the upload does not match its BLAKE3 digest",
        ));
    }
    chunk()?;
    file.sync_all()
        .map_err(|error| io_error("sync an upload file", &error))
}

/// A job leased to a worker.
struct Served {
    worker: String,
    handle: String,
    /// What the job reads over the link; `None` for a disc read, which
    /// reads its worker's drive.
    source: Option<TranscodeSource>,
    /// The run of a file's job the lease last let report.
    run: Option<u32>,
    /// The run of a disc read the lease is for.
    drive: Option<OpticalReadStart>,
    /// How a disc read's files are received, once its run was allowed.
    form: Option<ReadForm>,
    /// A task is giving the run to the worker.
    starting: bool,
    /// The source's files, each opened once and its length checked.
    files: HashMap<PathBuf, Arc<DiskFile>>,
    units: ServedUnits,
    parts: HashMap<Target, Part>,
    unchecked: HashMap<Target, Unchecked>,
    taken: HashMap<Target, Taken>,
    /// When the job was last told how much of a file is here.
    arriving_told: Option<Instant>,
    /// The frame of the disc's menu a disc read's run sends with it.
    menu: navigation::Arriving,
    /// The grant that last gave the job, in the order grants were made.
    granted: u64,
    /// Watched by the job's file work, which stops once it ends.
    lease: Arc<Lease>,
}

/// A run its worker's next status settles.
struct Owed {
    run: u32,
    /// The status that settles it follows this one: the last its report says
    /// may still show it, or, with no number, those of earlier connections.
    after: StatusAt,
}

/// The run of a file's job its worker was told to stop.
#[derive(PartialEq, Eq)]
struct StoppedRun {
    worker: String,
    job: String,
    run: u32,
}

#[derive(Default)]
struct Inner {
    jobs: HashMap<String, Served>,
    navigation: HashMap<String, navigation::Navigation>,
    /// How many grants have been made.
    grants: u64,
    /// Runs awaiting reconciliation at each worker’s next status.
    settle: HashMap<String, HashMap<String, Owed>>,
    watching_holds: HashSet<String>,
    /// Runs of files' jobs their workers were told to stop, oldest first, at
    /// most [`MOST_STOPPED`]: the report of a run's pass comes after the
    /// lease ended.
    stopped: VecDeque<StoppedRun>,
    /// The files of each job while one of its leases, ended ones that are
    /// still deleting theirs among them, is in use.
    files: HashMap<String, Weak<JobFiles>>,
}

impl Inner {
    /// A new lease of `job`, given by grant `granted`.
    fn lease(&mut self, job: &str, granted: u64) -> Arc<Lease> {
        let files = match self.files.get(job).and_then(Weak::upgrade) {
            Some(files) => files,
            None => {
                self.files.retain(|_, files| files.strong_count() > 0);
                let files = Arc::default();
                self.files.insert(job.to_owned(), Arc::downgrade(&files));
                files
            }
        };
        Arc::new(Lease {
            ended: AtomicBool::new(false),
            id: granted,
            files,
        })
    }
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

#[cfg(test)]
type OnCheck = dyn Fn() -> Result<(), LinkError> + Send + Sync;

pub struct LinkJobs {
    leases: Leases,
    registry: Arc<Registry>,
    /// Where uploads go: one folder per job. Without one, no job is given.
    scratch: Option<PathBuf>,
    io: Arc<Semaphore>,
    checks: Arc<Semaphore>,
    finishes: Arc<Semaphore>,
    inner: Arc<Mutex<Inner>>,
    refusals: Refusals,
    /// The files of disc reads kept across runs.
    store: Arc<ChunkStore>,
    /// The kept reads whose import is over; `None` without a scratch folder.
    released: Option<Arc<ReleasedReads>>,
    /// Set once the use cases exist.
    sink: OnceLock<Arc<dyn JobSink>>,
    /// The tasks giving runs of kept reads.
    giving: Mutex<JoinSet<()>>,
    /// Called before each chunk a check reads; its error ends the check.
    #[cfg(test)]
    on_check: Mutex<Option<Arc<OnCheck>>>,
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

/// Whether a write failed because its volume is out of space or quota.
fn out_of_space(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded
    )
}

/// A file that could not be read or written: what was tried and the
/// system's kind and number, which name no path.
fn io_error(what: &str, error: &io::Error) -> LinkError {
    let detail = match error.raw_os_error() {
        Some(code) => format!("{what}: {} (os error {code})", error.kind()),
        None => format!("{what}: {}", error.kind()),
    };
    LinkError::new(ErrorKind::Io, detail)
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

/// The opaque name of a source of extents: the extents, in order, bound
/// to the job. A single file keeps [`source_handle`].
fn source_handle_of(job_id: &str, source: &TranscodeSource) -> String {
    let extents = match source {
        TranscodeSource::File { path, size } => return source_handle(job_id, path, *size),
        TranscodeSource::Extents(extents) => extents,
        TranscodeSource::Kept(kept) => return kept_handle(job_id, kept),
    };
    let mut hasher = blake3::Hasher::new();
    hasher.update(job_id.as_bytes());
    hasher.update(&[1]);
    for extent in extents {
        hasher.update(extent.path.as_os_str().as_encoded_bytes());
        hasher.update(&[0]);
        hasher.update(&extent.offset.to_le_bytes());
        hasher.update(&extent.length.to_le_bytes());
    }
    hasher.finalize().to_hex()[..32].to_string()
}

/// [`source_handle_of`] for ranges of files a worker holds: named by their
/// contents, so another copy of the disc is another source.
fn kept_handle(job_id: &str, kept: &KeptDiscSource) -> String {
    let mut hasher = blake3::Hasher::new();
    hasher.update(job_id.as_bytes());
    hasher.update(&[2]);
    hasher.update(kept.copy.read.as_bytes());
    for extent in &kept.extents {
        let file = kept.copy.files.get(extent.file);
        hasher.update(&[0]);
        hasher.update(file.map_or("", |file| file.blake3.as_str()).as_bytes());
        hasher.update(&extent.offset.to_le_bytes());
        hasher.update(&extent.length.to_le_bytes());
    }
    // The ranges of a title of one play item are those of the item's copy.
    if let Some(title) = kept.title.as_deref() {
        hasher.update(&[1]);
        hasher.update(&title.identity());
    }
    hasher.finalize().to_hex()[..32].to_string()
}

/// The ranges of a worker's own copy of a disc, as the link names them.
/// `None` when they are not a source the link carries.
fn kept_source(kept: &KeptDiscSource) -> Option<link_kept::KeptSource> {
    let source = link_kept::KeptSource {
        read: kept.copy.read.parse().ok()?,
        files: kept
            .copy
            .files
            .iter()
            .map(|file| {
                Some(link_kept::KeptSourceFile {
                    index: file.index,
                    size: file.size,
                    blake3: parse_hash_header(file.blake3.as_bytes())?,
                })
            })
            .collect::<Option<_>>()?,
        extents: kept
            .extents
            .iter()
            .map(|extent| {
                Some(link_kept::KeptExtent {
                    file: u32::try_from(extent.file).ok()?,
                    offset: extent.offset,
                    length: extent.length,
                })
            })
            .collect::<Option<_>>()?,
    };
    source.size().is_some().then_some(source)
}

/// The title a pass encodes that only its worker has, as the link names it.
fn title_use(pass: &TranscodePass) -> Option<link_title::TitleUse> {
    match pass.title.as_ref()? {
        PassTitle::Build => None,
        PassTitle::Use(title) => Some(title.clone()),
    }
}

/// One stretch of a read: `length` bytes of `path` from `offset`.
struct Stretch {
    path: PathBuf,
    offset: u64,
    length: u64,
}

/// The stretches of the source's files that bytes `offset..offset +
/// length` of the source are; `None` when the range is not inside it, or
/// its worker holds the source.
fn stretches(source: &TranscodeSource, offset: u64, length: u64) -> Option<Vec<Stretch>> {
    let end = offset.checked_add(length)?;
    if end > source.size() {
        return None;
    }
    let mut out = Vec::new();
    let mut start = 0u64;
    for extent in source.extents()?.iter() {
        let stop = start.checked_add(extent.length)?;
        if stop > offset && start < end {
            let from = offset.max(start);
            let to = end.min(stop);
            out.push(Stretch {
                path: extent.path.clone(),
                offset: extent.offset.checked_add(from - start)?,
                length: to - from,
            });
        }
        if stop >= end {
            break;
        }
        start = stop;
    }
    Some(out)
}

/// The least length each file of the source must have: its own size for a
/// single file, the end of its furthest extent for extents.
fn file_needs(source: &TranscodeSource) -> HashMap<PathBuf, u64> {
    let mut needs: HashMap<PathBuf, u64> = HashMap::new();
    for extent in source.extents().iter().flat_map(|extents| extents.iter()) {
        let end = extent.offset.saturating_add(extent.length);
        let need = needs.entry(extent.path.clone()).or_default();
        *need = (*need).max(end);
    }
    needs
}

fn output_budget(size: u64) -> u64 {
    size.saturating_mul(2)
        .clamp(MIN_OUTPUT_BUDGET, MAX_OUTPUT_BYTES)
}

/// Delete upload files by their exact paths. A path that is not inside the
/// scratch folder is kept and logged. Blocking file work.
fn remove_parts(scratch: Option<&Path>, paths: impl IntoIterator<Item = PathBuf>) {
    for path in paths {
        if !scratch.is_some_and(|root| inside_transcode_scratch(root, &path)) {
            warn!(
                path = %path.display(),
                reason = refusal::JobReason::ScratchPathOutside.code(),
                "kept a transcode upload file that is not inside the transcode scratch folder"
            );
            continue;
        }
        // A file already gone is not a failure.
        if let Err(error) = Disk::process().remove_blocking(&path, Remove::File) {
            warn!(path = %path.display(), reason = error.reason(), error = %error, "could not delete a transcode upload file");
        }
    }
}

/// Run blocking work off the runtime, or in place outside one.
fn off_runtime(work: impl FnOnce() + Send + 'static) {
    match tokio::runtime::Handle::try_current() {
        Ok(runtime) => {
            runtime.spawn_blocking(work);
        }
        Err(_) => work(),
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

/// The readers a disc read's report names, in Scryer's terms: each tried
/// reader with the import's code for its end, `None` for the one whose
/// files were used. A reader this build does not know is left out. The
/// files it could not read whole are named by their path among `files`,
/// the read's files in the order the worker was given them, each once. When
/// one is none of them, which files are unreadable is not known: none is
/// named, which an unreadable disc's end takes as every file.
fn optical_read_report(
    report: &PassReport,
    files: &[scryer_application::transcoding::jobs::OpticalReadFile],
) -> OpticalReadReport {
    use scryer_application::optical::{read_cause, with_navigation_fault};
    use scryer_transcode_link::read_cause::ReadCause;
    let cause = |cause: &Option<ReadCause>| {
        cause.as_ref().map(|cause| {
            read_cause(cause, |index| {
                files.get(index).map(|file| file.path.clone())
            })
        })
    };
    // One that comes with how the menu's making failed and no cause is of the
    // look for the menu after the read, which that does not change.
    let of_read = report.read_cause.is_some() || report.menu_pages.is_none();
    let navigation_fault = report.navigation_fault.as_ref().filter(|_| of_read);
    OpticalReadReport {
        reader: report.reader.and_then(convert::reader_kind),
        tried: report
            .tried
            .iter()
            .filter_map(|attempt| {
                // A count means nothing without the other.
                let bytes = attempt.read_bytes.zip(attempt.total_bytes);
                Some(OpticalReaderTried {
                    reader: convert::reader_kind(attempt.reader)?,
                    end: scryer_application::optical::refusal::PassReason::of(attempt.end)
                        .map(|reason| reason.code().to_owned()),
                    cause: cause(&attempt.cause),
                    read_bytes: bytes.map(|(read, total)| read.min(total)),
                    total_bytes: bytes.map(|(_, total)| total),
                })
            })
            .collect(),
        unreadable: {
            let mut seen = std::collections::BTreeSet::new();
            report
                .unreadable
                .iter()
                .filter(|file| seen.insert(file.index))
                .map(|file| {
                    let read = files.get(usize::try_from(file.index).ok()?)?;
                    Some(OpticalUnreadableFile {
                        path: read.path.clone(),
                        bytes: file.bytes,
                        doubt: doubt_of(report, file),
                    })
                })
                .collect::<Option<Vec<_>>>()
                .unwrap_or_default()
        },
        hashes_unverified: report.hashes_unverified,
        evidence: report
            .evidence
            .as_ref()
            .map(|evidence| crate::read_evidence::read_evidence(evidence, files)),
        // Told apart by where the read's files are to stay.
        held: None,
        // The queue bounds and adds it, with the pass's end.
        detail: None,
        cause: with_navigation_fault(cause(&report.read_cause), navigation_fault),
        titles: report
            .titles
            .iter()
            .filter_map(|title| {
                let file = files.get(usize::try_from(title.index).ok()?)?;
                Some(OpticalTitleRead {
                    disc_title_id: file.path.clone(),
                    reason: convert::title_reason(title),
                })
            })
            .collect(),
    }
}

/// How many files of a read its reader cannot vouch for, when its worker says
/// that is all that keeps the read from being done. `None` for any other end.
fn only_unvouched(report: &PassReport) -> Option<usize> {
    use scryer_transcode_link::read_cause::ReadCauseKind;
    if report.end != PassEnd::PassDiscUnreadable {
        return None;
    }
    let cause = report.read_cause.as_ref().or_else(|| {
        let last = report.tried.last()?;
        last.cause.as_ref()
    })?;
    (cause.kind == ReadCauseKind::Unvouched).then_some(report.unreadable.len())
}

/// Whether a reader reported damage in a file listed as unreadable, two
/// attempts got different bytes of it, or its reader only cannot vouch for
/// it. Only MakeMKV ends a file so without a word of damage; anything less
/// certain is reported damage.
fn doubt_of(
    report: &PassReport,
    file: &scryer_transcode_link::messages::Unreadable,
) -> OpticalFileDoubt {
    use scryer_transcode_command::ReaderKind;
    let differs = file.bytes.is_none()
        && report
            .accepted
            .iter()
            .any(|said| said.index == file.index && said.reads_disagree);
    if differs {
        return OpticalFileDoubt::ReadsDisagree;
    }
    let unvouched = file.bytes.is_none()
        && report
            .accepted
            .iter()
            .filter(|said| said.index == file.index)
            .any(|said| {
                said.reader == ReaderKind::MakeMkv
                    && !said.provisional
                    && said.unreadable.is_some_and(|damage| damage.bytes.is_none())
            });
    if unvouched {
        OpticalFileDoubt::Unvouched
    } else {
        OpticalFileDoubt::Reported
    }
}

/// How a pass ended, as the job queue acts on it. A pass whose mapped
/// source read failed is told apart, so the job goes on over the link
/// without the failure counting against it.
pub fn pass_end(report: PassReport) -> TranscodePassEnd {
    let title = report.title.filter(|title| match title.validate() {
        Ok(()) => true,
        Err(error) => {
            warn!(error = %error, "a worker's facts of a title are not usable");
            false
        }
    });
    let mapped_read_failed = report
        .source
        .as_ref()
        .and_then(|source| source.fallback.as_deref())
        == Some(link_mapped::codes::READ_FAILED);
    let outcome = match report.end {
        PassEnd::PassDone => TranscodePassOutcome::Done,
        PassEnd::PassRefused => TranscodePassOutcome::Refused,
        PassEnd::PassNotHeld => TranscodePassOutcome::NotHeld,
        PassEnd::PassCancelled => TranscodePassOutcome::Cancelled,
        PassEnd::PassKeptGone => TranscodePassOutcome::CopyLost(CopyLost::Gone),
        PassEnd::PassKeptDamaged => TranscodePassOutcome::CopyLost(CopyLost::Damaged),
        PassEnd::PassTitleChanged => TranscodePassOutcome::TitleChanged,
        PassEnd::PassTitleNoRoom => TranscodePassOutcome::TitleNoRoom,
        PassEnd::PassTitleJoinFailed => TranscodePassOutcome::TitleJoinFailed(
            report
                .fault
                .as_deref()
                .map(StoredReason::parse)
                .as_ref()
                .map_or(DiscAppendFault::Other, crate::assemble::append_fault),
        ),
        PassEnd::PassAudioPhase => TranscodePassOutcome::AudioPhase,
        PassEnd::PassSourceFailed if mapped_read_failed => TranscodePassOutcome::MappedReadFailed,
        PassEnd::PassSourceFailed
        | PassEnd::PassFfmpegFailed
        | PassEnd::PassStalled
        | PassEnd::PassUploadFailed
        | PassEnd::PassWorkerError
        | PassEnd::PassScratchLow
        | PassEnd::PassWorkerPanicked
        | PassEnd::PassStopTimedOut
        | PassEnd::PassDiscChanged
        | PassEnd::PassDiscRemoved
        | PassEnd::PassDiscUnreadable
        | PassEnd::PassDiscTooLarge
        | PassEnd::PassReaderUnavailable
        | PassEnd::PassReaderKeysMissing
        | PassEnd::PassReaderRegistrationRequired
        | PassEnd::PassReaderCannotOpen
        | PassEnd::PassReaderFailed
        | PassEnd::PassReaderReadError
        | PassEnd::PassReaderHashMismatch
        | PassEnd::PassReaderAuthRefused
        | PassEnd::PassReaderDriveUnresolved
        | PassEnd::PassFieldScanTimedOut
        | PassEnd::PassMenuTextTimedOut
        | PassEnd::PassTitleNotMapped
        | PassEnd::PassTitleTooLarge => TranscodePassOutcome::Failed,
        // An end a newer worker sends that this version does not know.
        PassEnd::Unknown => TranscodePassOutcome::Failed,
    };
    // ffmpeg stopped for a fault every run of the source would hit: the
    // job's own reason stands in for the pass end.
    let code = report
        .fault
        .as_deref()
        .filter(|_| report.end == PassEnd::PassFfmpegFailed)
        .and_then(refusal::for_ffmpeg_fault)
        .map_or(PassEndCode::Pass(report.end), PassEndCode::Fault);
    let facts = report
        .fault
        .as_deref()
        .filter(|_| report.end == PassEnd::PassTitleJoinFailed)
        .map(|join| RefusalFact::new(refusal::JOIN_REASON_FACT, join))
        .into_iter()
        .collect();
    TranscodePassEnd {
        outcome,
        code,
        facts,
        title: title.map(Box::new),
        phases: report.phases,
        guard: report.guard.map(TranscodePassGuard::of),
        guard_filter: report.guard_filter,
        guard_stream: report.guard_stream,
        attachments: report.attachments,
        carried: report.carried,
        exit_code: report.exit_code,
        fields_found: report.fields.as_ref().and_then(fields_found),
        ran: report.ran.map(|ran| {
            let scan = report.fields.as_ref();
            let fields = scan.map(|scan| fields_outcome(scan.class));
            let film_rate = scan.and_then(|scan| scan.film_rate).map(film_rate_outcome);
            ReportedRun::bounded(
                ran.argv,
                ran.cut,
                ReportedFfmpeg {
                    version: ran.ffmpeg.version,
                    release: ran.ffmpeg.release.map(|release| FfmpegRelease {
                        major: release.major,
                        minor: release.minor,
                    }),
                    fork_level: ran.ffmpeg.fork.map(|level| level.0),
                    source: convert::ffmpeg_source(ran.ffmpeg.source),
                },
            )
            .with_fields(fields, film_rate)
        }),
        detail: report.detail,
        source: report.source.map(|source| TranscodeSourceUse {
            mode: match source.mode {
                SourceMode::Link => TranscodeSourceMode::Link,
                SourceMode::Mapped => TranscodeSourceMode::Mapped,
                SourceMode::Kept => TranscodeSourceMode::Kept,
                SourceMode::Unknown => TranscodeSourceMode::Unknown,
            },
            fallback: source.fallback,
        }),
    }
}

/// What a worker's samples found and the treatment it gave the pictures,
/// for the job's later passes to repeat. Nothing for a class, treatment or
/// film rate outcome this version does not know: those passes sample again.
fn fields_found(scan: &FieldScan) -> Option<FoundFields> {
    let class = fields_outcome(scan.class);
    let film_rate = scan.film_rate.map(film_rate_outcome);
    if class == FieldsOutcome::Unknown || film_rate == Some(FilmRateOutcome::Unknown) {
        return None;
    }
    let treatment = match scan.treatment() {
        None => FieldTreatment::None,
        Some(Fields::Deinterlace) => FieldTreatment::Deinterlace,
        Some(Fields::InverseTelecine { first_frame_us }) => {
            FieldTreatment::InverseTelecine { first_frame_us }
        }
        Some(Fields::FilmRate { first_frame_us }) => FieldTreatment::FilmRate { first_frame_us },
        Some(Fields::Measure { .. } | Fields::Unknown) => return None,
    };
    Some(FoundFields {
        class,
        treatment,
        film_rate,
    })
}

/// Whether a worker gave flagged film its rate, as the transcode record
/// keeps it.
fn film_rate_outcome(outcome: LinkFilmRate) -> FilmRateOutcome {
    match outcome {
        LinkFilmRate::Applied => FilmRateOutcome::Applied,
        LinkFilmRate::Kept { why, frame } => FilmRateOutcome::Kept {
            why: match why {
                KeptTimes::NoFirstFrame => FilmRateKept::NoFirstFrame,
                KeptTimes::NoTime => FilmRateKept::NoTime,
                KeptTimes::UnevenStep => FilmRateKept::UnevenStep,
                KeptTimes::OffRate => FilmRateKept::OffRate,
                KeptTimes::Unread => FilmRateKept::Unread,
                KeptTimes::OutOfTime => FilmRateKept::OutOfTime,
                KeptTimes::Comparison => FilmRateKept::Comparison,
                KeptTimes::Unknown => FilmRateKept::Unknown,
            },
            frame,
        },
        LinkFilmRate::Unknown => FilmRateOutcome::Unknown,
    }
}

/// What a worker's samples found a source's pictures to be, as the
/// transcode record keeps it.
fn fields_outcome(class: FieldClass) -> FieldsOutcome {
    match class {
        FieldClass::Progressive => FieldsOutcome::Progressive,
        FieldClass::SoftTelecine => FieldsOutcome::SoftTelecine,
        FieldClass::HardTelecine => FieldsOutcome::HardTelecine,
        FieldClass::Interlaced => FieldsOutcome::Interlaced,
        FieldClass::Mixed => FieldsOutcome::Mixed,
        FieldClass::Unknown => FieldsOutcome::Unknown,
    }
}

/// Why a worker did not take a pushed job, as the job queue acts on it.
pub fn worker_refusal(reason: JobRefusal, held: Option<String>) -> TranscodeWorkerRefusal {
    match reason {
        JobRefusal::WorkerHoldsAnother => TranscodeWorkerRefusal::HoldsAnother(held),
        JobRefusal::SourceSizeOutOfRange => TranscodeWorkerRefusal::SourceSizeOutOfRange,
        JobRefusal::FfmpegBuild => TranscodeWorkerRefusal::FfmpegUnsupported,
        JobRefusal::ResourceUnavailable => TranscodeWorkerRefusal::Unavailable,
        JobRefusal::Unknown => TranscodeWorkerRefusal::Other,
    }
}

impl LinkJobs {
    pub fn new(registry: Arc<Registry>, scratch: Option<PathBuf>) -> Self {
        Self {
            leases: Leases::new(UploadLimits::default()),
            registry,
            released: scratch
                .as_deref()
                .map(|scratch| Arc::new(ReleasedReads::new(scratch))),
            scratch,
            io: Arc::new(Semaphore::new(IO_PERMITS)),
            checks: Arc::new(Semaphore::new(CHECK_PERMITS)),
            finishes: Arc::new(Semaphore::new(FINISH_PERMITS)),
            inner: Arc::default(),
            refusals: Refusals::default(),
            store: Arc::default(),
            sink: OnceLock::new(),
            giving: Mutex::new(JoinSet::new()),
            #[cfg(test)]
            on_check: Mutex::new(None),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|error| error.into_inner())
    }

    /// The leases of these jobs end: their file work stops, the upload files
    /// they were writing are deleted, and what was received in chunks is
    /// noted on the disk. A lease's files are read off the runtime, where one
    /// being created is waited for.
    fn end_leases(&self, ended: Vec<Served>) {
        if ended.is_empty() {
            return;
        }
        for served in &ended {
            served.lease.ended.store(true, Ordering::Release);
        }
        let (scratch, store) = (self.scratch.clone(), self.store.clone());
        off_runtime(move || {
            for served in ended {
                served.lease.delete_parts(scratch.as_deref());
                if let Some(ReadForm::Chunks(held)) = &served.form
                    && let Err(error) = store.rest_blocking(held)
                {
                    debug!(
                        import_id = %held.import,
                        reason = error.code(),
                        detail = error.detail(),
                        "chunks of a disc read were not noted and are sent again"
                    );
                }
            }
        });
    }

    pub fn leases(&self) -> &Leases {
        &self.leases
    }

    /// The refused blocks and finishes of the jobs' uploads, counted until
    /// the job ends.
    pub fn refusals(&self) -> &Refusals {
        &self.refusals
    }

    /// Run blocking file work off the runtime, at most [`IO_PERMITS`] at once.
    async fn blocking<T: Send + 'static>(
        &self,
        work: impl FnOnce() -> Result<T, LinkError> + Send + 'static,
    ) -> Result<T, LinkError> {
        Self::blocking_within(&self.io, work).await
    }

    /// Run blocking file work off the runtime within `permits`. The work
    /// holds its permit itself, so a caller that goes away does not free it
    /// early.
    async fn blocking_within<T: Send + 'static>(
        permits: &Arc<Semaphore>,
        work: impl FnOnce() -> Result<T, LinkError> + Send + 'static,
    ) -> Result<T, LinkError> {
        let permit = permits.clone().acquire_owned().await.map_err(|_| busy())?;
        tokio::task::spawn_blocking(move || {
            let _permit = permit;
            work()
        })
        .await
        .map_err(|_| LinkError::new(ErrorKind::Io, "a file task did not finish"))?
    }

    /// Check a finished upload against what is on disk. Returns how long it
    /// took once it ran.
    async fn check(
        &self,
        worker_id: &str,
        upload: &UploadLease,
        part: Part,
        finish: UploadFinish,
    ) -> Result<Duration, LinkError> {
        let target = upload.target();
        let asked = Arc::new(());
        let wanted = Wanted {
            lease: self
                .lock()
                .jobs
                .get(upload.job())
                .filter(|served| served.worker == worker_id)
                .map(|served| served.lease.clone())
                .ok_or_else(unknown)?,
            asked: Arc::downgrade(&asked),
        };
        #[cfg(test)]
        let on_check = self.on_check.lock().unwrap().clone();
        let verified = Self::blocking_within(&self.checks, move || {
            let started = Instant::now();
            verify_upload(&part, target, &finish, || {
                #[cfg(test)]
                if let Some(on_check) = &on_check {
                    on_check()?;
                }
                wanted.still()
            })?;
            Ok(started.elapsed())
        })
        .await;
        drop(asked);
        verified
    }

    /// Lease the job to the worker and return the push that gives it. The
    /// same job and source again keeps what the lease holds.
    pub fn grant(&self, worker_id: &str, job_id: &str, source: &TranscodeSource) -> Push {
        self.grant_with(worker_id, job_id, source, output_budget(source.size()))
    }

    /// [`Self::grant`] with its uploads bounded by `budget`.
    fn grant_with(
        &self,
        worker_id: &str,
        job_id: &str,
        source: &TranscodeSource,
        budget: u64,
    ) -> Push {
        let handle = source_handle_of(job_id, source);
        let size = source.size();
        let (kept, title) = match source {
            TranscodeSource::File { .. } | TranscodeSource::Extents(_) => (None, None),
            TranscodeSource::Kept(kept) => {
                let source = kept_source(kept);
                let title = crate::assemble::kept_title(kept);
                if kept.title.is_some() && title.is_none() {
                    // The worker refuses the pass that makes it, and the job
                    // ends by that.
                    warn!(
                        job_id,
                        worker_id, "a disc's title cannot be named to its worker"
                    );
                }
                if source.is_none() {
                    // The worker asks here for bytes it is refused, and the
                    // run ends by that.
                    warn!(
                        job_id,
                        worker_id, "a worker's copy of a disc cannot be named to it"
                    );
                }
                let title = title.filter(|_| source.is_some()).map(Box::new);
                (source, title)
            }
        };
        self.leases.grant(
            worker_id,
            JobGrant {
                job: job_id.to_string(),
                handle: handle.clone(),
                size,
                output_budget: budget,
            },
        );
        let replaced = {
            let mut inner = self.lock();
            inner.grants += 1;
            let granted = inner.grants;
            let kept = inner
                .jobs
                .get_mut(job_id)
                .filter(|served| served.worker == worker_id && served.handle == handle);
            if let Some(served) = kept {
                served.granted = granted;
                None
            } else {
                let lease = inner.lease(job_id, granted);
                inner.jobs.insert(
                    job_id.to_string(),
                    Served {
                        worker: worker_id.to_string(),
                        handle: handle.clone(),
                        source: Some(source.clone()),
                        run: None,
                        drive: None,
                        form: None,
                        starting: false,
                        files: HashMap::new(),
                        units: ServedUnits::default(),
                        parts: HashMap::new(),
                        unchecked: HashMap::new(),
                        taken: HashMap::new(),
                        arriving_told: None,
                        menu: navigation::Arriving::default(),
                        granted,
                        lease,
                    },
                )
            }
        };
        if let Some(old) = replaced {
            if old.worker != worker_id {
                self.leases.end(&old.worker, job_id);
            }
            self.refusals.job_ended(&old.worker, job_id);
            self.end_leases(vec![old]);
        }
        Push::Job {
            job: job_id.to_string(),
            handle,
            size,
            prefetch: Vec::new(),
            slice_units: None,
            drive: None,
            resource: None,
            kept,
            title,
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
        if let Some(drive) = removed.as_ref().and_then(|served| served.drive.as_ref()) {
            self.registry
                .drive_job_ended(worker_id, &drive.drive_id, job_id, StatusAt::default());
        }
        self.refusals.job_ended(worker_id, job_id);
        self.end_leases(removed.into_iter().collect());
    }

    /// The worker was revoked or removed: every lease it held ends.
    pub fn end_worker(&self, worker_id: &str) {
        self.leases.end_worker(worker_id);
        self.disconnect_worker_navigation(worker_id);
        let ended: HashMap<String, Served> = {
            let mut inner = self.lock();
            inner.settle.remove(worker_id);
            inner.watching_holds.remove(worker_id);
            inner.stopped.retain(|stopped| stopped.worker != worker_id);
            inner
                .jobs
                .extract_if(|_, served| served.worker == worker_id)
                .collect()
        };
        for job_id in ended.keys() {
            self.refusals.job_ended(worker_id, job_id);
        }
        self.end_leases(ended.into_values().collect());
    }

    /// Jobs the worker holds a lease on.
    #[cfg(test)]
    pub(crate) fn leased_jobs(&self, worker_id: &str) -> Vec<String> {
        self.leases.jobs(worker_id)
    }

    /// Open a worker's control stream up to the jobs it keeps. Its pushes
    /// go to the returned receiver before `held` reads what the worker
    /// holds, so a job given meanwhile waits there to be sent after the
    /// opening. Leases the worker holds that `held` does not name end,
    /// except those granted after the read began. Returns what `held` read,
    /// the pushes made while it read, in order, and the stream's receiver.
    pub async fn open_control<T, E>(
        &self,
        id: ConnectionId,
        worker_id: &str,
        held: impl Future<Output = Result<Vec<T>, E>>,
        job_of: impl Fn(&T) -> &str,
    ) -> Result<(Vec<T>, Vec<Push>, mpsc::Receiver<Push>), E> {
        let (sender, mut pushes) = mpsc::channel(CONTROL_QUEUE);
        self.registry.set_control(id, sender);
        let before = self.lock().grants;
        let held = held.await?;
        let kept: HashSet<_> = held.iter().map(job_of).collect();
        let ended: Vec<String> = {
            let inner = self.lock();
            self.leases
                .jobs(worker_id)
                .into_iter()
                .filter(|job| !kept.contains(job.as_str()))
                .filter(|job| !inner.navigation.contains_key(job))
                .filter(|job| {
                    inner
                        .jobs
                        .get(job)
                        .is_none_or(|served| served.granted <= before)
                })
                .collect()
        };
        for job in ended {
            self.end(worker_id, &job);
        }
        let mut pending = Vec::new();
        while let Ok(push) = pushes.try_recv() {
            pending.push(push);
        }
        Ok((held, pending, pushes))
    }

    /// Replace the previous connection's snapshot when the control stream
    /// opens. A status settles these when it follows `opened`.
    pub fn settle_on_open(&self, worker_id: &str, opened: StatusAt, runs: HashMap<String, u32>) {
        let owed = runs
            .into_iter()
            .map(|(id, run)| (id, Owed { run, after: opened }))
            .collect();
        self.lock().settle.insert(worker_id.to_owned(), owed);
    }

    /// A failed push only affects its own job. The worker's next status
    /// settles it.
    pub fn settle_later(&self, worker_id: &str, runs: impl IntoIterator<Item = (String, u32)>) {
        self.settle_after(worker_id, runs, StatusAt::default());
    }

    /// The runs are settled by the worker's first status that follows
    /// `after`. A job's later run replaces an earlier one with what it waits
    /// for; the same run again waits for the later of the two.
    fn settle_after(
        &self,
        worker_id: &str,
        runs: impl IntoIterator<Item = (String, u32)>,
        after: StatusAt,
    ) {
        let mut inner = self.lock();
        let pending = inner.settle.entry(worker_id.to_owned()).or_default();
        for (id, run) in runs {
            let owed = pending.entry(id).or_insert(Owed { run, after });
            match owed.run.cmp(&run) {
                std::cmp::Ordering::Less => *owed = Owed { run, after },
                std::cmp::Ordering::Equal => owed.after = owed.after.max(after),
                std::cmp::Ordering::Greater => {}
            }
        }
    }

    /// Retained jobs need a run decision and unleased jobs must be dropped.
    /// A live lease outside the snapshot was granted on the new connection,
    /// including direct passes which never appear in the durable queue.
    pub fn filter_settlement(
        &self,
        worker_id: &str,
        expected: &HashMap<String, u32>,
        running: &mut Vec<(&str, Option<u32>)>,
    ) {
        let leased: HashSet<_> = self.leases.jobs(worker_id).into_iter().collect();
        running.retain(|(id, _)| expected.contains_key(*id) || !leased.contains(*id));
    }

    pub fn watch_holds(&self, worker_id: &str) {
        self.lock().watching_holds.insert(worker_id.to_owned());
    }

    pub fn take_hold_watch(&self, worker_id: &str) -> bool {
        self.lock().watching_holds.remove(worker_id)
    }

    /// The runs the worker's status at `at` settles; `shows` says whether it
    /// shows a run of a job. These wait for a later one: a run a task is
    /// giving, which no status can show yet; one `at` does not follow what it
    /// waits for; and one that is shown though its report came, whose last
    /// work the worker is still ending.
    pub fn take_settle(
        &self,
        worker_id: &str,
        at: StatusAt,
        shows: impl Fn(&str, u32) -> bool,
    ) -> Option<HashMap<String, u32>> {
        let mut inner = self.lock();
        let mut runs = inner.settle.remove(worker_id)?;
        let waiting: HashMap<String, Owed> = runs
            .extract_if(|job, owed| {
                inner.jobs.get(job).is_some_and(|served| served.starting)
                    || !at.follows(owed.after)
                    || (owed.after.numbered() && shows(job, owed.run))
            })
            .collect();
        let runs: HashMap<String, u32> = runs
            .into_iter()
            .map(|(job, owed)| (job, owed.run))
            .collect();
        if waiting.is_empty() {
            return Some(runs);
        }
        inner.settle.insert(worker_id.to_owned(), waiting);
        (!runs.is_empty()).then_some(runs)
    }

    /// Let `run` of the job upload its pieces, or, when it makes a title's
    /// file on the worker, nothing. Whether the job is leased for that.
    fn allow(&self, worker_id: &str, job_id: &str, run: u32, title_build: bool) -> bool {
        let allowed = if title_build {
            self.registry
                .with_optical_control(worker_id, |conn| conn.ffmpeg.clone())
                .is_some_and(|ffmpeg| {
                    self.leases
                        .allow_title_build(worker_id, job_id, run, &ffmpeg)
                })
        } else {
            self.leases.allow_run(worker_id, job_id, run)
        };
        if allowed
            && let Some(served) = self
                .lock()
                .jobs
                .get_mut(job_id)
                .filter(|served| served.worker == worker_id)
        {
            served.run = Some(run);
        }
        allowed
    }

    /// Give a worker the job the queue chose for it: the job and its pass.
    /// Returns whether its control stream took them; the lease stands either
    /// way, and the job is given again when the worker next connects.
    pub fn start(&self, worker_id: &str, start: &TranscodeStart) -> bool {
        if self.scratch.is_none() {
            return false;
        }
        let job = self.grant(worker_id, &start.job_id, &start.source);
        self.allow(
            worker_id,
            &start.job_id,
            start.run,
            start.pass.builds_title(),
        );
        // What the run reads over the link is kept for the check of its
        // copied tracks.
        ServedTaps::process().begin(&start.job_id, start.run, &start.source);
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: start.run,
            spec: Box::new(convert::pass_spec(&start.pass)),
            keep_from: Some(KEEP_FROM),
            mapped: start.mapped.as_ref().map(mapped_source),
            resume: None,
            title: title_use(&start.pass),
            menu_language: None,
            early_previews: false,
        };
        let given = self.registry.push(worker_id, &job) && self.registry.push(worker_id, &pass);
        if given {
            // A status the worker sent before this pass cannot say it runs
            // it, so it no longer settles this job's run. The worker's other
            // jobs are still settled by it.
            if let Some(runs) = self.lock().settle.get_mut(worker_id) {
                runs.remove(&start.job_id);
            }
        }
        given
    }

    /// Give a worker a comparison: the comparison as a job, then its pass.
    /// Returns whether its control stream took them. Nothing it reads is
    /// tapped: it joins nothing.
    pub fn start_compare(&self, worker_id: &str, start: &CompareStart) -> bool {
        if self.scratch.is_none() {
            return false;
        }
        let job = self.grant_with(worker_id, &start.job_id, &start.source, start.output_budget);
        self.leases.allow_run(worker_id, &start.job_id, COMPARE_RUN);
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: COMPARE_RUN,
            spec: Box::new(start.spec.clone()),
            keep_from: Some(KEEP_FROM),
            mapped: start.mapped.as_ref().map(mapped_source),
            resume: None,
            title: None,
            menu_language: None,
            early_previews: false,
        };
        let given = self.registry.push(worker_id, &job) && self.registry.push(worker_id, &pass);
        if !given {
            self.end(worker_id, &start.job_id);
        }
        given
    }

    /// Give a worker an optical preview: the preview as a job holding the
    /// worker's `preview` resource, then its pass, allowed from the
    /// worker's latest check-in. Returns whether its control stream took
    /// them; a preview is never given again later.
    pub fn start_optical_preview(&self, worker_id: &str, start: &OpticalPreviewStart) -> bool {
        if self.scratch.is_none() || !is_preview_job(&start.job_id) {
            return false;
        }
        let Some(check_in) = self.registry.disc_and_menu_check_ins().remove(worker_id) else {
            return false;
        };
        let job =
            match self.grant_with(worker_id, &start.job_id, &start.source, start.output_budget) {
                Push::Job {
                    job,
                    handle,
                    size,
                    prefetch,
                    slice_units,
                    drive,
                    resource: _,
                    kept,
                    title,
                } => Push::Job {
                    job,
                    handle,
                    size,
                    prefetch,
                    slice_units,
                    drive,
                    resource: Some(PREVIEW_RESOURCE.to_owned()),
                    kept,
                    title,
                },
                other => other,
            };
        if !self.leases.allow_pass(
            worker_id,
            &start.job_id,
            PREVIEW_RUN,
            &start.spec,
            &check_in,
        ) {
            debug!(job_id = %start.job_id, worker_id, "the worker cannot take this preview");
            self.end(worker_id, &start.job_id);
            return false;
        }
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: PREVIEW_RUN,
            spec: Box::new(start.spec.clone()),
            keep_from: Some(KEEP_FROM),
            mapped: None,
            resume: None,
            title: None,
            menu_language: None,
            early_previews: false,
        };
        let given = self.registry.push(worker_id, &job) && self.registry.push(worker_id, &pass);
        if !given {
            self.end(worker_id, &start.job_id);
        }
        given
    }

    /// Lease a disc read's run to the drive's worker and return the push
    /// that gives it. A drive lease holds one run: a new run ends the
    /// earlier lease, and its unfinished uploads go. The same run again
    /// keeps what the lease holds, so its uploads go on where they were.
    pub fn grant_drive(&self, worker_id: &str, start: &OpticalReadStart) -> Push {
        let job_id = start.job_id.as_str();
        let earlier = self
            .lock()
            .jobs
            .get(job_id)
            .filter(|served| {
                served.worker != worker_id
                    || served
                        .drive
                        .as_ref()
                        .is_none_or(|held| !held_reads::same_run(held, start))
            })
            .map(|served| served.worker.clone());
        if let Some(earlier) = earlier {
            self.end(&earlier, job_id);
        }
        // A worker that draws the menu sends its pages with the read, and is
        // granted exactly the room for them beside the files. A read of clip
        // stretches sends no pages.
        let menu_room = self
            .registry
            .with_optical_control(worker_id, |conn| {
                conn.worker
                    .optical
                    .as_ref()
                    .map_or(0, scryer_transcode_link::accept::menu_pages_room)
            })
            .filter(|_| start.ranges.is_none())
            .unwrap_or(0);
        self.leases.grant(
            worker_id,
            JobGrant {
                job: job_id.to_string(),
                handle: String::new(),
                size: 0,
                output_budget: start.total_bytes().saturating_add(menu_room),
            },
        );
        {
            let mut inner = self.lock();
            inner.grants += 1;
            let granted = inner.grants;
            if let Some(served) = inner.jobs.get_mut(job_id) {
                served.granted = granted;
            } else {
                let lease = inner.lease(job_id, granted);
                inner.jobs.insert(
                    job_id.to_string(),
                    Served {
                        worker: worker_id.to_string(),
                        handle: String::new(),
                        source: None,
                        run: None,
                        drive: Some(start.clone()),
                        form: None,
                        starting: false,
                        files: HashMap::new(),
                        units: ServedUnits::default(),
                        parts: HashMap::new(),
                        unchecked: HashMap::new(),
                        taken: HashMap::new(),
                        arriving_told: None,
                        menu: navigation::Arriving::default(),
                        granted,
                        lease,
                    },
                );
            }
        }
        Push::Job {
            job: job_id.to_string(),
            handle: String::new(),
            size: 0,
            prefetch: Vec::new(),
            slice_units: None,
            resource: Some(format!("drive:{}", start.drive_id)),
            drive: Some(DriveSource {
                drive: start.drive_id.clone(),
                generation: start.generation,
                fingerprint: Some(start.fingerprint),
            }),
            kept: None,
            title: None,
        }
    }

    /// Give the drive's worker a run of a disc read: the job, then its
    /// pass. Returns whether its control stream took them; the lease stands
    /// either way, and the run is given again when the worker next connects.
    ///
    /// A read kept across runs is given by a task, once what is held of it
    /// is known; a run that task cannot give is settled as one whose push
    /// failed.
    pub fn start_optical_read(self: &Arc<Self>, worker_id: &str, start: &OpticalReadStart) -> bool {
        if self.scratch.is_none() {
            return false;
        }
        let job = self.grant_drive(worker_id, start);
        let Some(form) = self.allow_drive_read(worker_id, start) else {
            debug!(job_id = %start.job_id, worker_id, "the drive's worker cannot take this disc read");
            self.end(worker_id, &start.job_id);
            return false;
        };
        if let ReadForm::Chunks(held) = form {
            return self.give_resumed(worker_id, start, held, job);
        }
        let pass = Push::Pass {
            job: start.job_id.clone(),
            run: start.run,
            spec: Box::new(convert::disc_read_spec(start)),
            keep_from: None,
            mapped: None,
            resume: None,
            title: None,
            menu_language: convert::menu_language(start),
            early_previews: false,
        };
        self.registry.drive_job_given(worker_id, &start.drive_id);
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
        self.note_stopped(worker_id, job_id);
        self.end(worker_id, job_id);
    }

    /// Listen for the last report of a file's job that `worker_id` is told to
    /// stop. A disc read's says nothing its job can still use.
    fn note_stopped(&self, worker_id: &str, job_id: &str) {
        let mut inner = self.lock();
        let Some(run) = inner
            .jobs
            .get(job_id)
            .filter(|served| served.worker == worker_id && served.drive.is_none())
            .and_then(|served| served.run)
        else {
            return;
        };
        // Only a job's last run can still tell it something.
        inner.stopped.retain(|stopped| stopped.job != job_id);
        if inner.stopped.len() >= MOST_STOPPED {
            inner.stopped.pop_front();
        }
        inner.stopped.push_back(StoppedRun {
            worker: worker_id.to_owned(),
            job: job_id.to_owned(),
            run,
        });
    }

    /// Whether `worker_id` was told to stop run `run` of `job_id` and has not
    /// reported it since.
    pub fn was_stopped(&self, worker_id: &str, job_id: &str, run: u32) -> bool {
        self.lock().stopped.iter().any(|stopped| {
            stopped.worker == worker_id && stopped.job == job_id && stopped.run == run
        })
    }

    /// The report of a run its worker was told to stop. The lease is over, so
    /// nothing of it counts but what the pass found the source's pictures to
    /// be: the job's next run goes on from its pieces only when that is known,
    /// and may wait to be told there is nothing. Taken once, and only for the
    /// run that was stopped.
    pub async fn stopped_report(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        job_id: &str,
        run: u32,
        report: &PassReport,
    ) {
        let taken = {
            let mut inner = self.lock();
            let at = inner.stopped.iter().position(|stopped| {
                stopped.worker == worker_id && stopped.job == job_id && stopped.run == run
            });
            at.and_then(|at| inner.stopped.remove(at)).is_some()
        };
        let found = report.fields.as_ref().and_then(fields_found);
        if taken && let Err(error) = sink.stopped_pass_ended(worker_id, job_id, run, found).await {
            warn!(job_id, worker_id, run, error = %error, "could not keep what a stopped pass found of its source");
        }
    }

    /// Do what the queue answered for the worker's job.
    pub fn act(self: &Arc<Self>, worker_id: &str, answer: TranscodeRunAnswer) {
        match answer {
            TranscodeRunAnswer::Nothing => {}
            TranscodeRunAnswer::Continue {
                job_id,
                run,
                title_build,
            } => {
                let drive = self
                    .lock()
                    .jobs
                    .get(&job_id)
                    .filter(|served| served.worker == worker_id)
                    .and_then(|served| served.drive.clone())
                    .filter(|start| start.run == run);
                let allowed = match drive {
                    Some(start) => self.allow_read_again(worker_id, &start),
                    None => self.allow(worker_id, &job_id, run, title_build),
                };
                if !allowed {
                    // Every upload of the run would be refused for good. It
                    // ends here, and once the worker no longer shows it the
                    // queue gives the next.
                    debug!(job_id = %job_id, worker_id, run, "a worker's run cannot go on; another is given");
                    self.stop(worker_id, &job_id);
                    self.settle_later(worker_id, [(job_id, run)]);
                }
            }
            TranscodeRunAnswer::StartRead(start) => {
                if !self.start_optical_read(worker_id, &start) {
                    debug!(job_id = %start.job_id, worker_id, "no control stream took an optical read");
                    self.settle_later(worker_id, [(start.job_id, start.run)]);
                }
            }
            TranscodeRunAnswer::Start {
                job_id,
                run,
                pass,
                mapped,
                source,
            } => {
                // A run that reads another source than the lease names, as
                // each play item of a disc job does, is given that source
                // first, and so is one whose job has no lease left, as after
                // a run that could not go on.
                let granted = self.lock().jobs.get(&job_id).is_some_and(|served| {
                    served.worker == worker_id
                        && served.handle == source_handle_of(&job_id, &source)
                });
                if !granted {
                    let job = self.grant(worker_id, &job_id, &source);
                    if !self.registry.push(worker_id, &job) {
                        debug!(job_id = %job_id, worker_id, "no control stream took a transcode job's source");
                        self.settle_later(worker_id, [(job_id, run)]);
                        return;
                    }
                }
                if !self.allow(worker_id, &job_id, run, pass.builds_title()) {
                    debug!(job_id = %job_id, worker_id, "no lease for a transcode run; it is given again later");
                    self.settle_later(worker_id, [(job_id, run)]);
                    return;
                }
                // As at the job's start: the copied tracks are checked
                // against what this run is served.
                ServedTaps::process().begin(&job_id, run, &source);
                let title = title_use(&pass);
                let pass = Push::Pass {
                    job: job_id.clone(),
                    run,
                    spec: Box::new(convert::pass_spec(&pass)),
                    keep_from: Some(KEEP_FROM),
                    mapped: mapped.as_ref().map(mapped_source),
                    resume: None,
                    title,
                    menu_language: None,
                    early_previews: false,
                };
                if !self.registry.push(worker_id, &pass) {
                    debug!(job_id = %job_id, worker_id, "no control stream took a transcode pass");
                    self.settle_later(worker_id, [(job_id, run)]);
                }
            }
            TranscodeRunAnswer::Drop { job_id } => self.stop(worker_id, &job_id),
        }
    }

    /// The served job a source lease names, held by this worker: its source
    /// and the files already open.
    fn served_source(
        &self,
        worker_id: &str,
        source: &SourceLease,
    ) -> Result<(TranscodeSource, HashMap<PathBuf, Arc<DiskFile>>), LinkError> {
        let inner = self.lock();
        let served = inner
            .jobs
            .get(source.job())
            .filter(|served| served.worker == worker_id && served.handle == source.handle())
            .ok_or_else(unknown)?;
        let source = served.source.clone().ok_or_else(unknown)?;
        Ok((source, served.files.clone()))
    }

    /// The source's file at `path`, opened once and its length checked
    /// against the job: a single file must be the size it was queued at,
    /// and a file of extents must reach its furthest extent. A file that
    /// does not ends the job.
    async fn source_file(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        source: &SourceLease,
        served: &TranscodeSource,
        path: &Path,
    ) -> Result<Arc<DiskFile>, LinkError> {
        let (exact, need) = match served {
            TranscodeSource::File { size, .. } => (true, *size),
            TranscodeSource::Extents(_) => (
                false,
                file_needs(served).get(path).copied().unwrap_or_default(),
            ),
            // Its worker holds it: there is no file of it here.
            TranscodeSource::Kept(_) => return Err(unknown()),
        };
        let open_path = path.to_path_buf();
        let opened = self
            .blocking(move || {
                let file = Disk::process()
                    .open_blocking(&open_path, Open::read())
                    .map_err(|error| io_error("open the source", &error.into()))?;
                // The size is read from the file already open, not by path.
                let len = file
                    .len()
                    .map_err(|error| io_error("read the source's size", &error))?;
                let holds = if exact { len == need } else { len >= need };
                Ok(if holds { Ok(Arc::new(file)) } else { Err(len) })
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
        Ok(served
            .files
            .entry(path.to_path_buf())
            .or_insert(opened)
            .clone())
    }

    /// `READ`: the bytes and their CRC64-NVMe. A source of extents is read
    /// as their concatenation: a read across an extent's end goes on in the
    /// next one.
    pub async fn read(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        source: &SourceLease,
        offset: u64,
        length: u64,
    ) -> Result<(Bytes, u64), LinkError> {
        let (served, mut files) = self.served_source(worker_id, source)?;
        let size = source.size();
        let len = usize::try_from(length)
            .map_err(|_| LinkError::new(ErrorKind::Protocol, "read too long"))?;
        let parts = stretches(&served, offset, length)
            .ok_or_else(|| LinkError::new(ErrorKind::Protocol, "a read outside the source"))?;
        let mut reads = Vec::with_capacity(parts.len());
        for part in parts {
            let file = match files.get(&part.path) {
                Some(file) => Arc::clone(file),
                None => {
                    let file = self
                        .source_file(sink, worker_id, source, &served, &part.path)
                        .await?;
                    files.insert(part.path.clone(), Arc::clone(&file));
                    file
                }
            };
            reads.push((part, file));
        }
        let read = self
            .blocking(move || {
                let mut data = vec![0u8; len];
                let mut at = 0usize;
                for (part, file) in &reads {
                    let take = part.length as usize;
                    match Disk::process().read_exact_at_blocking(
                        &part.path,
                        file,
                        &mut data[at..at + take],
                        part.offset,
                    ) {
                        Ok(ReadAt::Filled) => {}
                        // Shorter than when it was opened: it changed since.
                        Ok(ReadAt::Short) => return Ok(None),
                        Err(error) => return Err(io_error("read the source", &error.into())),
                    }
                    at += take;
                }
                let mut whole = Crc64::default();
                let mut units = Vec::new();
                for (index, chunk) in data.chunks(UNIT as usize).enumerate() {
                    whole.update(chunk);
                    let at = offset + index as u64 * UNIT;
                    // Whole units only, or the source's last one.
                    if offset.is_multiple_of(UNIT)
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
        {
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
                }
                None => return Err(unknown()),
            }
        }
        ServedTaps::process().feed(source.job(), offset, data.clone());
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
    /// is told the core is busy and sends again. Nothing is created once the
    /// job's lease has ended, however long the upload waited before.
    async fn part(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
    ) -> Result<Part, LinkError> {
        let target = upload.target();
        let lease = {
            let inner = self.lock();
            let served = inner
                .jobs
                .get(upload.job())
                .filter(|served| served.worker == worker_id)
                .ok_or_else(unknown)?;
            if let Some(part) = served.parts.get(&target) {
                return Ok(part.clone());
            }
            served.lease.clone()
        };
        let folder = self.job_folder(upload.job())?;
        if !sink.scratch_room(upload.job()).await {
            return Err(LinkError::new(
                ErrorKind::Busy,
                "Scryer's transcode scratch is short of free space",
            ));
        }
        lease.still()?;
        let path = folder.join(format!("{}.part", target.name()));
        // A side stream's upload outlives a lease that ends early: the job's
        // next run goes on from it, and the job's end clears it by name.
        let kept = matches!(target, Target::Side { .. });
        let (open_path, open_lease) = (path.clone(), lease.clone());
        let file = self
            .blocking(move || {
                open_lease
                    .open_part(&folder, &open_path, kept)
                    .map(PartFile::new)
            })
            .await?;
        let mut inner = self.lock();
        let served = inner
            .jobs
            .get_mut(upload.job())
            .filter(|served| Arc::ptr_eq(&served.lease, &lease))
            .ok_or_else(unknown)?;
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
        if navigation::takes(upload.target()) {
            let (bytes, limit) = self.navigation_bytes(worker_id, upload)?;
            self.blocking(move || {
                navigation::write_block(&bytes, limit, offset, data, crc)?;
                block.written();
                Ok(())
            })
            .await?;
            return Ok(());
        }
        let part = self.part(sink, worker_id, upload).await?;
        let full = self
            .blocking(move || {
                if crc != Some(crc64(&data)) {
                    return Err(LinkError::new(
                        ErrorKind::UploadMismatch,
                        "the block does not match its CRC64-NVMe",
                    ));
                }
                let file = part
                    .file
                    .file()
                    .map_err(|error| io_error("write an upload block", &error))?;
                match Disk::process().write_all_at_blocking(&part.path, file, &data, offset) {
                    Ok(()) => Ok(false),
                    Err(error) => {
                        let error: io::Error = error.into();
                        if out_of_space(&error) {
                            Ok(true)
                        } else {
                            Err(io_error("write an upload block", &error))
                        }
                    }
                }
            })
            .await?;
        if full {
            // The job records that it waits for scratch space, and the worker
            // sends the block again.
            sink.scratch_room(upload.job()).await;
            return Err(
                LinkError::new(ErrorKind::Busy, "Scryer's transcode scratch is full").into(),
            );
        }
        block.written();
        if let Some(bytes) = self.leases.received(upload) {
            self.tell_arriving(sink, worker_id, upload, bytes).await;
        }
        Ok(())
    }

    /// Tell the job that `bytes` of a disc read's file are here, at most
    /// once every [`ARRIVING_EVERY`]. Any other upload's are not told.
    async fn tell_arriving(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        bytes: u64,
    ) {
        let target = upload.target();
        let Some(index) = listed_index(target) else {
            return;
        };
        let due = {
            let now = Instant::now();
            let mut inner = self.lock();
            inner
                .jobs
                .get_mut(upload.job())
                .filter(|served| served.worker == worker_id)
                .is_some_and(|served| {
                    let due = arriving_due(served.arriving_told, now);
                    if due {
                        served.arriving_told = Some(now);
                    }
                    due
                })
        };
        if due {
            sink.file_arriving(worker_id, upload.job(), target.run(), index, bytes)
                .await;
        }
    }

    /// The seal of an upload whose earlier finish, the same as this one,
    /// could not be checked. A different finish fails the target.
    fn take_unchecked(
        &self,
        worker_id: &str,
        upload: &UploadLease,
        finish: &UploadFinish,
    ) -> Option<Sealed> {
        let held = self
            .lock()
            .jobs
            .get_mut(upload.job())
            .filter(|served| served.worker == worker_id)
            .and_then(|served| served.unchecked.remove(&upload.target()))?;
        (held.finish == *finish && held.sealed.upload() == upload).then_some(held.sealed)
    }

    /// Open and check the upload a finish sealed. When Scryer itself could
    /// not, the seal is kept for the finish the worker sends again.
    async fn checked(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        finish: UploadFinish,
        sealed: Sealed,
    ) -> Result<(Sealed, Part, Duration), LinkError> {
        let checked: Result<(Part, Duration), LinkError> = async {
            // An empty side stream is sealed without a block, so it has no
            // file yet.
            let part = self.part(sink, worker_id, upload).await?;
            let took = self.check(worker_id, upload, part.clone(), finish).await?;
            Ok((part, took))
        }
        .await;
        match checked {
            Ok((part, took)) => Ok((sealed, part, took)),
            Err(error) => {
                if sent_again(error.kind())
                    && let Some(served) = self
                        .lock()
                        .jobs
                        .get_mut(upload.job())
                        .filter(|served| served.worker == worker_id)
                {
                    served
                        .unchecked
                        .insert(upload.target(), Unchecked { sealed, finish });
                }
                Err(error)
            }
        }
    }

    /// Rename a verified upload to its piece's name, committing its target
    /// with it when `sealed`, once its file is closed. A failed rename leaves
    /// the target committed and its file where it is, for the finish the
    /// worker sends again. When the link's lease ended meanwhile the piece is
    /// no one's: it is deleted again.
    async fn place(
        &self,
        upload: &UploadLease,
        lease: &Arc<Lease>,
        sealed: Option<(Sealed, PartFile)>,
        part: PathBuf,
        piece: PathBuf,
    ) -> Result<(), LinkError> {
        let leases = self.leases.clone();
        let mut placing = Placing {
            inner: self.inner.clone(),
            job: upload.job().to_owned(),
            target: upload.target(),
            lease: lease.clone(),
            part,
            end: PlaceEnd::Waits,
        };
        let scratch = self.scratch.clone();
        self.blocking(move || {
            let place = |placing: &Placing| placing.lease.place(&placing.part, &piece);
            let placed = match sealed {
                Some((sealed, file)) => {
                    file.close_blocking();
                    match leases.commit(sealed, || Ok(place(&placing)))? {
                        Commit::Stands(placed) => placed,
                        Commit::LeaseEnded(placed) => {
                            if placed.is_ok() {
                                placing.lease.delete_piece(scratch.as_deref(), piece);
                                placing.ended(PlaceEnd::TakenBack);
                            }
                            return Err(unknown());
                        }
                    }
                }
                None => place(&placing),
            };
            if placed.is_ok() {
                placing.ended(PlaceEnd::Placed);
            }
            placed
        })
        .await
    }

    /// A finish sent again after its upload was taken: its piece, once its
    /// file is in place. `None` when the job no longer wants the piece.
    async fn taken_again(
        &self,
        worker_id: &str,
        upload: &UploadLease,
    ) -> Result<Option<(TranscodePiece, Arc<Lease>)>, LinkError> {
        let (piece, part, lease) = {
            let mut inner = self.lock();
            let Some(served) = inner
                .jobs
                .get_mut(upload.job())
                .filter(|served| served.worker == worker_id)
            else {
                return Ok(None);
            };
            let Some(taken) = served.taken.get_mut(&upload.target()) else {
                return Ok(None);
            };
            match std::mem::replace(&mut taken.place, Place::Moving) {
                Place::Done => {
                    taken.place = Place::Done;
                    return Ok(Some((taken.piece.clone(), served.lease.clone())));
                }
                Place::Moving => return Err(busy()),
                Place::Waiting(part) => (taken.piece.clone(), part, served.lease.clone()),
            }
        };
        self.place(upload, &lease, None, part, PathBuf::from(&piece.path))
            .await?;
        Ok(Some((piece, lease)))
    }

    /// `POST /v1/up/.../finish`: check the upload, rename it into a piece and
    /// record it on the job. Answers the source byte to keep from.
    ///
    /// A finish refused for a fault of Scryer's own keeps what it had
    /// reached, so the same finish sent again goes on from there.
    pub async fn finish(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        finish: UploadFinish,
    ) -> Result<u64, LinkError> {
        let target = upload.target();
        if navigation::takes(target) {
            return self
                .finish_navigation(sink, worker_id, upload, finish)
                .await;
        }
        let sealed = match self.take_unchecked(worker_id, upload, &finish) {
            Some(sealed) => sealed,
            None => match self.leases.seal(upload, &finish) {
                Ok(sealed) => sealed,
                Err(error) if error.kind() == ErrorKind::UploadCommitted => {
                    return match self.taken_again(worker_id, upload).await? {
                        Some((piece, lease)) => {
                            self.record(sink, worker_id, upload, piece, lease).await
                        }
                        None => Err(error),
                    };
                }
                Err(error) => return Err(error),
            },
        };
        // The digest of every file and title of a disc read is kept on its
        // piece.
        let read_digest = listed_index(target)
            .and(finish.blake3)
            .map(|digest| blake3::Hash::from_bytes(digest).to_hex().to_string());
        let (sealed, part, verified_in) = self
            .checked(sink, worker_id, upload, finish, sealed)
            .await?;
        let half = CompareHalf::of_target(target);
        let piece_path = part.path.with_extension(match (half, target) {
            (Some(_), _) | (None, Target::Clip { .. }) => "mp4",
            (None, Target::Disc { .. }) => "disc",
            (None, Target::Still { .. }) => "avif",
            (None, _) => "mkv",
        });
        let piece = TranscodePiece {
            run: target.run(),
            // The piece of a disc file or title is named by its place in the
            // read's list.
            item: listed_index(target),
            segment: match target {
                Target::Video { index, .. } => Some(index),
                _ => listed_index(target),
            },
            path: piece_path.to_string_lossy().into_owned(),
            size: finish.size,
            crc: Some(finish.crc),
            blake3: read_digest,
        };
        // The piece is known before the lease calls the upload committed, so a
        // finish sent again at any moment is answered as busy or with the
        // piece, never in between.
        let lease = {
            let mut inner = self.lock();
            let served = inner
                .jobs
                .get_mut(upload.job())
                .filter(|served| served.worker == worker_id)
                .ok_or_else(unknown)?;
            served.parts.remove(&target);
            served.taken.insert(
                target,
                Taken {
                    piece: piece.clone(),
                    place: Place::Moving,
                },
            );
            served.lease.clone()
        };
        self.place(
            upload,
            &lease,
            Some((sealed, part.file)),
            part.path,
            piece_path,
        )
        .await?;
        let keep_from = self.record(sink, worker_id, upload, piece, lease).await?;
        let facts = target_facts(target);
        debug!(
            worker_id,
            job_id = %upload.job(),
            target_kind = facts.kind,
            run = facts.run,
            target_index = facts.index,
            size = finish.size,
            verify_ms = u64::try_from(verified_in.as_millis()).unwrap_or(u64::MAX),
            "a transcode worker's upload was verified and taken"
        );
        Ok(keep_from)
    }

    /// Record a piece on the job. A piece the job no longer wants is deleted
    /// by its exact path: this module created it.
    async fn record(
        &self,
        sink: &dyn JobSink,
        worker_id: &str,
        upload: &UploadLease,
        piece: TranscodePiece,
        lease: Arc<Lease>,
    ) -> Result<u64, LinkError> {
        let recorded = match CompareHalf::of_target(upload.target()) {
            None if is_preview_job(upload.job()) => Ok(sink
                .optical_preview_file(
                    worker_id,
                    upload.job(),
                    upload.target(),
                    Path::new(&piece.path),
                    piece.size,
                )
                .await),
            Some(half) => Ok(sink.comparison_half(
                worker_id,
                upload.job(),
                half,
                Path::new(&piece.path),
                piece.size,
            )),
            None => {
                sink.record_piece(worker_id, upload.job(), piece.clone())
                    .await
            }
        };
        match recorded {
            Ok(true) => Ok(KEEP_FROM),
            Ok(false) => {
                if let Some(served) = self
                    .lock()
                    .jobs
                    .get_mut(upload.job())
                    .filter(|served| served.worker == worker_id)
                {
                    served.taken.remove(&upload.target());
                }
                let scratch = self.scratch.clone();
                off_runtime(move || {
                    lease.delete_piece(scratch.as_deref(), PathBuf::from(&piece.path));
                });
                Err(unknown())
            }
            Err(error) => {
                warn!(job_id = %upload.job(), worker_id, error = %error, "could not record a transcode piece");
                Err(busy())
            }
        }
    }

    /// `POST /v1/report`: the end of a pass. `let_go` is the place of the last
    /// status its worker gathered before it let the run go: one that does not
    /// follow it says nothing of what the worker holds after the report.
    pub async fn report(
        self: &Arc<Self>,
        sink: &dyn JobSink,
        worker_id: &str,
        pass: &PassLease,
        report: PassReport,
        let_go: StatusAt,
    ) -> Result<(), LinkError> {
        if !self.leases.current(pass) {
            // The job was stopped while its report was read.
            self.stopped_report(sink, worker_id, pass.job(), pass.run(), &report)
                .await;
            return Err(unknown());
        }
        if self.navigation_report(worker_id, pass.job(), &report, let_go) {
            return Ok(());
        }
        let not_held = report.end == PassEnd::PassNotHeld;
        let cancelled = report.end == PassEnd::PassCancelled;
        let drive = self
            .lock()
            .jobs
            .get(pass.job())
            .filter(|served| served.worker == worker_id)
            .and_then(|served| {
                let drive = served.drive.as_ref()?;
                Some((drive.clone(), served.form.clone(), served.lease.clone()))
            });
        let answer = if let Some((start, form, lease)) = drive {
            held_reads::log_read_causes(worker_id, pass.job(), pass.run(), &report);
            let brought = {
                let frame = self
                    .lock()
                    .jobs
                    .get_mut(pass.job())
                    .filter(|served| served.worker == worker_id)
                    .and_then(|served| served.menu.take());
                navigation::brought_menu(&report, frame)
            };
            if let Some(menu) = brought {
                sink.optical_menu_brought(pass.job(), start.menu_language, menu);
            }
            let report = match form {
                Some(ReadForm::Chunks(held)) => {
                    self.settle_report(pass.job(), held, lease, &start, report)
                        .await?
                }
                Some(ReadForm::Blocks) | None => report,
            };
            // The queue gives the drive's next job as soon as this one ends
            // there; the worker frees the drive only after its answer.
            self.registry
                .drive_job_ended(worker_id, &start.drive_id, pass.job(), let_go);
            held_reads::read_ended(sink, worker_id, &start, report).await
        } else {
            sink.pass_ended(worker_id, pass.job(), pass.run(), pass_end(report))
                .await
        }
            .map_err(|error| {
                warn!(job_id = %pass.job(), worker_id, error = %error, "could not record the end of a transcode pass");
                busy()
            })?;
        if not_held {
            // What kept the worker from taking it is over once a status
            // says so.
            self.watch_holds(worker_id);
        }
        if cancelled && matches!(answer, TranscodeRunAnswer::Nothing) {
            // The worker stopped a run it still holds the lease of, and no
            // one told it to. Its next status since then settles the run as
            // one held over a reconnect is settled; a worker that is going
            // away sends none, and is settled when it is back.
            self.settle_after(worker_id, [(pass.job().to_owned(), pass.run())], let_go);
        }
        self.act(worker_id, answer);
        Ok(())
    }
}

#[cfg(test)]
#[path = "jobs_tests.rs"]
mod tests;
