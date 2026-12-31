//! The files of disc reads received in chunks, kept until their import is
//! over.
//!
//! What a read sent lives in its import's folder in Scryer's scratch, under
//! `reads/<read id>/`, and goes when the import cleanup removes that folder;
//! nothing here removes a read. File `index` of it is `<index>.part` while
//! chunks are missing and `<index>.done` once accepted, beside
//! `<index>.map`, which names the chunks verified on the disk
//! ([`ChunkMap`]). Two more small files are of the whole read: `reports`,
//! what its workers said of the accepted files ([`ReadRecord`]), and `run`,
//! the run last given that sends its files in chunks.
//!
//! The map never names bytes the disk does not hold: a chunk is written,
//! synced, read back and hashed before it is noted, and leaves the map
//! before its bytes are replaced. A map is replaced by a rename and its
//! folder synced.
//!
//! A map names every chunk of its file, so writing it for each new one would
//! cost the square of the file's size. New chunks are noted in memory under
//! the file's lock and written together: once [`UNSAVED_CHUNKS`] wait, or
//! the oldest has waited [`UNSAVED_FOR`] when one more comes, and always
//! before a worker is told what is held, before a finish is decided, and
//! when the lease ends. A crash before that loses the notes, not the bytes,
//! and those chunks are sent again.
//!
//! A title is sent while its reader still writes it, before anyone knows its
//! size ([`FileSize::Open`]): its map is then an open one, which names whole
//! chunks only and never accepts the file. A question is answered from the
//! map as it stands for the size asked about ([`ChunkMap::stated`]) and
//! changes nothing. The first chunk written under another size keeps the map
//! as it stands for that size before its bytes are written, so the map never
//! names what they replace; the finish keeps the settled one. What was sent
//! past the end the title turned out to have is cut off when it is accepted.
//!
//! Only a map that is not there, is no map or is of another known size, or a
//! data file that is gone or shorter than its map says, means that nothing is
//! held; the next chunk then starts the file anew. An accepted file whose
//! map was lost is among them: with no hashes left there is nothing to check
//! it by. Its bytes stay where they are and are written over. Whatever else
//! fails is [`ErrorKind::StoreFailed`] or [`ErrorKind::StoreFull`], and
//! removes nothing.
//!
//! A file has one lock, held by a writer from before it asks whether its
//! lease still stands until its chunk is noted, and by a finish throughout.
//! No folder is made but by [`HeldRead::open_blocking`], in an import's
//! folder that exists: what is written after an import's folder was removed
//! fails. The functions named `_blocking`, and all of [`Locked`], block.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use scryer_application::disk::{
    Access, Disk, DiskError, IfPresent, Open, Parents, PathReading, ReadAt, Remove,
};
use scryer_application::optical::folder::{READS_FOLDER, import_folder, optical_root};
use scryer_application::transcoding::jobs::OpticalReadHeld;
use scryer_transcode_link::accept::{ChunkWrite, HeldFile};
use scryer_transcode_link::chunks::{CHUNK, ChunkMap, FileSize, Hash, ReadId};
use scryer_transcode_link::{ErrorKind, LinkError};
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

use crate::read_record::ReadRecord;

/// What the read's workers said of its accepted files.
const REPORTS_FILE: &str = "reports";
/// The run last given that sends its files in chunks.
const RUN_FILE: &str = "run";
/// The first line of [`RUN_FILE`].
const RUN_HEADER: &str = "scryer disc read run 1";

/// Most new chunks noted in memory alone: 256 MiB to send again after a
/// crash.
const UNSAVED_CHUNKS: u32 = 64;
/// The age of the oldest such note at which one more chunk writes them.
const UNSAVED_FOR: Duration = Duration::from_secs(2);

/// A disc read as an import keeps it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct HeldRead {
    pub import: String,
    pub read: ReadId,
    /// `<scratch>/optical/<import id>`.
    import_folder: PathBuf,
}

impl HeldRead {
    /// `None` when `import` is not the id of an import, so names no folder.
    pub fn of(scratch: &Path, import: &str, read: ReadId) -> Option<Self> {
        Some(Self {
            import: import.to_owned(),
            read,
            import_folder: import_folder(scratch, import)?,
        })
    }

    fn folder(&self) -> PathBuf {
        self.import_folder
            .join(READS_FOLDER)
            .join(self.read.to_string())
    }

    fn file(&self, index: u32, kind: FileKind) -> PathBuf {
        self.folder().join(format!("{index}.{}", kind.extension()))
    }

    /// Where file `index` is once accepted.
    pub fn accepted_path(&self, index: u32) -> PathBuf {
        self.file(index, FileKind::Done)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum FileKind {
    Part,
    Done,
    Map,
}

impl FileKind {
    fn extension(self) -> &'static str {
        match self {
            Self::Part => "part",
            Self::Done => "done",
            Self::Map => "map",
        }
    }
}

/// What a lock is on: one file of a read, or the making of its folder.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Part {
    Folder,
    File(u32),
}

/// What became of a chunk that was sent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stored {
    /// Written and verified on the disk.
    Written,
    /// Held already with the same hash: nothing was written.
    Held,
}

/// How long a file of a read may be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileLength {
    /// A disc's file, whose length its listing gives.
    Exactly(u64),
    /// A chosen title, whose length is known only once it was read: at least
    /// one byte and at most this. Until then it may be held with its size
    /// open.
    AtMost(u64),
}

impl FileLength {
    /// Whether `map` can be of a file this long. One whose size is open is
    /// a title's, and is as long as its chunks reach so far.
    fn fits(self, map: &ChunkMap) -> bool {
        match (self, map.size()) {
            (Self::Exactly(length), FileSize::Known(size)) => size == length,
            (Self::Exactly(_), FileSize::Open) => false,
            (Self::AtMost(most), FileSize::Known(size)) => (1..=most).contains(&size),
            (Self::AtMost(most), FileSize::Open) => length_named(map) <= most,
        }
    }
}

/// What the disk holds of a file.
#[derive(Debug)]
struct FileState {
    map: ChunkMap,
    /// Whether the data is under its accepted name.
    done: bool,
}

impl FileState {
    /// The size the file was accepted with. One whose size is open is not
    /// accepted, whatever its name.
    fn accepted(&self) -> Option<u64> {
        match self.map.size() {
            FileSize::Known(size) if self.done => Some(size),
            FileSize::Known(_) | FileSize::Open => None,
        }
    }
}

/// What is known of a file while it is written, kept with its lock.
#[derive(Default)]
struct Noted {
    /// The chunks verified on the disk, the ones its map does not name yet
    /// among them; `None` when the disk is to be asked.
    map: Option<ChunkMap>,
    /// Whether the data is under its accepted name.
    done: bool,
    /// Chunks the map on the disk does not name.
    unsaved: u32,
    /// When the first of them was noted.
    since: Option<Instant>,
}

impl Noted {
    /// Whether the chunks no map names yet are to be written now.
    fn due(&self, now: Instant) -> bool {
        self.unsaved >= UNSAVED_CHUNKS
            || self
                .since
                .is_some_and(|since| now.saturating_duration_since(since) >= UNSAVED_FOR)
    }
}

/// What a read has of accepted files.
#[derive(Debug, Default)]
pub struct Accepted {
    /// The BLAKE3 each was accepted by.
    pub roots: BTreeMap<u32, Hash>,
    /// How long each is.
    pub sizes: BTreeMap<u32, u64>,
    /// The trouble with those that could not be looked at.
    pub unread: Vec<(u32, LinkError)>,
}

/// Where a store stopped, for a test that makes it fail there.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The lock is held and the lease was found to stand.
    Begun,
    /// The chunk's bytes are in the data file, and not yet in the map.
    Written,
    /// The map is about to be written.
    Map,
}

#[cfg(test)]
pub type OnStep = dyn Fn(Step) -> io::Result<()> + Send + Sync;

type FileLock = Arc<AsyncMutex<Noted>>;

/// The locks of the files being written or finished, with what the disk is
/// yet to be told of them.
#[derive(Default)]
pub struct ChunkStore {
    /// Files in use and files with chunks to note; the rest are dropped as
    /// one is added.
    locks: Mutex<HashMap<(HeldRead, Part), FileLock>>,
    #[cfg(test)]
    pub on_step: Mutex<Option<Arc<OnStep>>>,
}

/// The store's own trouble, as the worker hears it: it stops, and keeps what
/// it has.
fn failed(what: &str, error: &io::Error) -> LinkError {
    let kind = match error.kind() {
        io::ErrorKind::StorageFull | io::ErrorKind::QuotaExceeded => ErrorKind::StoreFull,
        _ => ErrorKind::StoreFailed,
    };
    let detail = match error.raw_os_error() {
        Some(code) => format!("{what}: {} (os error {code})", error.kind()),
        None => format!("{what}: {}", error.kind()),
    };
    LinkError::new(kind, detail)
}

fn disk_failed(what: &'static str) -> impl FnOnce(DiskError) -> LinkError {
    move |error| failed(what, &error.into())
}

fn chunk_changed(chunk: u32) -> LinkError {
    LinkError::new(
        ErrorKind::ChunkMismatch,
        format!("chunk {chunk} is not what its hash says"),
    )
}

/// Make the names in `folder` as they are now survive a crash. A filesystem
/// that cannot confirm it keeps its names in order by itself.
fn sync_names(folder: &Path) -> Result<(), LinkError> {
    Disk::process()
        .sync_dir_blocking(folder)
        .map(drop)
        .map_err(disk_failed("sync a read's folder"))
}

/// Make `folder` in a folder that exists; one already there is as good.
fn make_folder(folder: &Path) -> Result<(), LinkError> {
    let disk = Disk::process();
    match disk.create_dir_as_blocking(folder, Parents::MustExist, Access::OwnerOnly) {
        Ok(()) => folder.parent().map_or(Ok(()), sync_names),
        Err(error) => {
            let error: io::Error = error.into();
            if error.kind() == io::ErrorKind::AlreadyExists {
                Ok(())
            } else {
                Err(failed("make a read's folder", &error))
            }
        }
    }
}

/// Replace the small file `name` in `folder`, which must exist. Once this
/// returns, a crash leaves these bytes and not the ones before them.
fn replace_small(
    folder: &Path,
    name: &str,
    bytes: &[u8],
    what: &'static str,
) -> Result<(), LinkError> {
    let disk = Disk::process();
    let new = folder.join(format!("{name}.new"));
    let file = disk
        .open_blocking(
            &new,
            Open::create()
                .without_following_links()
                .with_access(Access::OwnerOnly),
        )
        .map_err(disk_failed(what))?;
    disk.write_all_at_blocking(&new, &file, bytes, 0)
        .map_err(disk_failed(what))?;
    file.sync_all().map_err(|error| failed(what, &error))?;
    drop(file);
    disk.move_replacing_blocking(&new, &folder.join(name))
        .map_err(disk_failed(what))?;
    sync_names(folder)
}

/// The length the data file must have for every chunk `map` names.
fn length_named(map: &ChunkMap) -> u64 {
    (0..map.chunks())
        .rev()
        .find(|&chunk| map.get(chunk).is_some())
        .and_then(|chunk| map.size().span(chunk))
        .map_or(0, |(offset, length)| offset + length)
}

/// Bytes of the chunks `map` names.
fn bytes_held(map: &ChunkMap) -> u64 {
    (0..map.chunks())
        .filter(|&chunk| map.get(chunk).is_some())
        .filter_map(|chunk| map.size().span(chunk))
        .map(|(_, length)| length)
        .sum()
}

/// Whether a file kept as one of `kept` bytes can be stated as one of
/// `asked`: two known sizes are two files.
fn same_size(kept: FileSize, asked: FileSize) -> bool {
    match (kept, asked) {
        (FileSize::Known(kept), FileSize::Known(asked)) => kept == asked,
        (FileSize::Open, _) | (_, FileSize::Open) => true,
    }
}

fn too_large() -> LinkError {
    LinkError::new(ErrorKind::Protocol, "a file too large for chunks")
}

/// The bytes of [`RUN_FILE`], which are only ever compared.
fn run_noted(job: &str, run: u32) -> Vec<u8> {
    format!("{RUN_HEADER}\n{run}\n{job}\n").into_bytes()
}

impl HeldRead {
    /// Make the read's folder in its import's. An import whose folder was
    /// removed is not given another.
    pub fn open_blocking(&self) -> Result<(), LinkError> {
        make_folder(&self.import_folder.join(READS_FOLDER))?;
        make_folder(&self.folder())
    }

    /// Make the names of the read's files, an accepted one's among them,
    /// survive a crash.
    pub fn sync_blocking(&self) -> Result<(), LinkError> {
        sync_names(&self.folder())
    }

    /// The length of the data file of `index` under the name `kind`; `None`
    /// when there is none. One open, no lookup beside it.
    fn data_length(&self, index: u32, kind: FileKind) -> Result<Option<u64>, LinkError> {
        let opened = Disk::process()
            .open_blocking(
                &self.file(index, kind),
                Open::read().without_following_links(),
            )
            .if_present()
            .map_err(disk_failed("open a read's file"))?;
        opened
            .map(|file| file.len())
            .transpose()
            .map_err(|error| failed("read the length of a read's file", &error))
    }

    /// The length of the data file of `index`, and whether it is under its
    /// accepted name; `None` when there is none.
    fn data(&self, index: u32) -> Result<Option<(u64, bool)>, LinkError> {
        Ok(match self.data_length(index, FileKind::Done)? {
            Some(length) => Some((length, true)),
            None => self
                .data_length(index, FileKind::Part)?
                .map(|length| (length, false)),
        })
    }

    /// The map of file `index` as it was last kept.
    fn kept_map(&self, index: u32) -> Result<Option<ChunkMap>, LinkError> {
        Ok(Disk::process()
            .read_blocking(&self.file(index, FileKind::Map))
            .if_present()
            .map_err(disk_failed("read a read's chunk map"))?
            .and_then(|bytes| ChunkMap::decode(&bytes)))
    }

    /// What is held of file `index`, under the size its map was kept for;
    /// `None` for nothing. Holds only while the file's lock is held.
    fn kept(&self, index: u32) -> Result<Option<FileState>, LinkError> {
        let Some((on_disk, done)) = self.data(index)? else {
            return Ok(None);
        };
        Ok(self
            .kept_map(index)?
            .filter(|map| length_named(map) <= on_disk)
            .map(|map| FileState { map, done }))
    }

    /// The empty file `index`, which is held once accepted: it has no chunk
    /// that would have made it a map.
    fn empty(&self, index: u32) -> Result<Option<FileState>, LinkError> {
        let accepted = self.data(index)? == Some((0, true));
        Ok(ChunkMap::new(0)
            .filter(|_| accepted)
            .map(|map| FileState { map, done: true }))
    }

    /// What is held of file `index` when it is as long as `length` lets it
    /// be, `None` for nothing. Holds only while the file's lock is held.
    fn state(&self, index: u32, length: FileLength) -> Result<Option<FileState>, LinkError> {
        if length == FileLength::Exactly(0) {
            return self.empty(index);
        }
        Ok(self.kept(index)?.filter(|state| length.fits(&state.map)))
    }

    /// Keep `map`: once this returns, a crash leaves this map and not the
    /// one before it, so the bytes it no longer names may be overwritten.
    fn keep(&self, index: u32, map: &ChunkMap) -> Result<(), LinkError> {
        replace_small(
            &self.folder(),
            &format!("{index}.{}", FileKind::Map.extension()),
            &map.encode(),
            "write a read's chunk map",
        )
    }

    /// Start file `index` anew, of which nothing usable is held: its map
    /// goes, and is gone for good before its bytes are written over. The
    /// bytes themselves stay, cut to `size` when it is known and there are
    /// more. Sets `reopened` when the file had been accepted.
    fn start_anew(&self, index: u32, size: FileSize, reopened: &mut bool) -> Result<(), LinkError> {
        let disk = Disk::process();
        disk.remove_blocking(&self.file(index, FileKind::Map), Remove::File)
            .map_err(disk_failed("remove a read's stale chunk map"))?;
        sync_names(&self.folder())?;
        *reopened |= disk
            .move_replacing_blocking(
                &self.file(index, FileKind::Done),
                &self.file(index, FileKind::Part),
            )
            .if_present()
            .map_err(disk_failed("rename a read's file"))?
            .is_some();
        match size {
            FileSize::Known(size) => self.cut(index, size),
            // How much of it is too much is not known yet.
            FileSize::Open => Ok(()),
        }
    }

    /// Cut the data file `index` has in progress, when there is one, to
    /// `size` bytes, and have its length survive a crash. Only this file's
    /// `.part` is opened, and a shorter one keeps its length.
    fn cut(&self, index: u32, size: u64) -> Result<(), LinkError> {
        let part = Disk::process()
            .open_blocking(
                &self.file(index, FileKind::Part),
                Open::write_existing().without_following_links(),
            )
            .if_present()
            .map_err(disk_failed("open a read's file"))?;
        let Some(part) = part else {
            return Ok(());
        };
        part.len()
            .and_then(|length| {
                if length > size {
                    part.set_len(size)?;
                }
                // Also when it is no longer: the call before this one may
                // have cut it and failed here.
                part.sync_all()
            })
            .map_err(|error| failed("cut a read's file to its size", &error))
    }

    /// What the read's workers said of its accepted files. A record that is
    /// missing or is none of these says nothing.
    pub fn record_blocking(&self) -> Result<ReadRecord, LinkError> {
        let bytes = Disk::process()
            .read_blocking(&self.folder().join(REPORTS_FILE))
            .if_present()
            .map_err(disk_failed("read a disc read's reports"))?;
        Ok(bytes
            .and_then(|bytes| ReadRecord::decode(&bytes))
            .unwrap_or_default())
    }

    pub fn keep_record_blocking(&self, record: &ReadRecord) -> Result<(), LinkError> {
        replace_small(
            &self.folder(),
            REPORTS_FILE,
            &record.encode(),
            "write a disc read's reports",
        )
    }

    /// Note that run `run` of `job` sends the read's files in chunks, so a
    /// restarted Scryer goes on taking them.
    pub fn note_run_blocking(&self, job: &str, run: u32) -> Result<(), LinkError> {
        replace_small(
            &self.folder(),
            RUN_FILE,
            &run_noted(job, run),
            "write a disc read's run",
        )
    }

    /// Whether run `run` of `job` is the one last noted.
    pub fn has_run_blocking(&self, job: &str, run: u32) -> Result<bool, LinkError> {
        let noted = Disk::process()
            .read_blocking(&self.folder().join(RUN_FILE))
            .if_present()
            .map_err(disk_failed("read a disc read's run"))?;
        Ok(noted.is_some_and(|noted| noted == run_noted(job, run)))
    }

    fn rename(&self, index: u32, from: FileKind, to: FileKind) -> Result<(), LinkError> {
        Disk::process()
            .move_replacing_blocking(&self.file(index, from), &self.file(index, to))
            .map(drop)
            .map_err(disk_failed("rename a read's file"))
    }
}

/// A file with its lock held: nothing of it changes until this is dropped.
pub struct Locked {
    held: HeldRead,
    index: u32,
    /// The size its worker says it has, or that it is still to come.
    size: FileSize,
    noted: OwnedMutexGuard<Noted>,
    reopened: bool,
    #[cfg(test)]
    on_step: Option<Arc<OnStep>>,
}

impl Locked {
    /// The chunks held, as the map on the disk names them, of a file of this
    /// size; `None` for none. [`Self::save`] first, or the newest are not
    /// among them.
    pub fn chunks(&self) -> Result<Option<ChunkMap>, LinkError> {
        let state = match self.size {
            FileSize::Known(0) => self.held.empty(self.index)?,
            FileSize::Known(_) | FileSize::Open => self.held.kept(self.index)?,
        };
        Ok(state.and_then(|state| state.map.stated(self.size)))
    }

    /// Whether the file was accepted with this size, with the BLAKE3 it was
    /// accepted by.
    pub fn accepted(&self) -> Result<Option<Hash>, LinkError> {
        let FileSize::Known(size) = self.size else {
            return Ok(None);
        };
        Ok(self
            .held
            .state(self.index, FileLength::Exactly(size))?
            .filter(|state| state.done)
            .and_then(|state| state.map.root()))
    }

    /// Whether [`Self::store`] put an accepted file back in progress, also
    /// when it then failed.
    pub fn reopened(&self) -> bool {
        self.reopened
    }

    /// The bytes held of the file, as far as they are known without the
    /// disk: after [`Self::store`], all of them.
    pub fn held_bytes(&self) -> u64 {
        let Some(map) = &self.noted.map else {
            return 0;
        };
        let bytes = u64::from(map.held()).saturating_mul(CHUNK);
        // The chunks of a file whose size is open are all whole.
        [map.size(), self.size]
            .into_iter()
            .fold(bytes, |bytes, size| match size {
                FileSize::Known(size) => bytes.min(size),
                FileSize::Open => bytes,
            })
    }

    /// Write the chunks noted in memory alone to the map on the disk. What
    /// could not be written is tried again by the next call.
    pub fn save(&mut self) -> Result<(), LinkError> {
        if self.noted.unsaved == 0 {
            return Ok(());
        }
        let Some(map) = &self.noted.map else {
            return Ok(());
        };
        #[cfg(test)]
        self.step(Step::Map)?;
        self.held.keep(self.index, map)?;
        self.noted.unsaved = 0;
        self.noted.since = None;
        Ok(())
    }

    /// The file's chunks, read from the disk unless they are known, under
    /// the size they were kept for. A file that holds nothing usable is
    /// started anew.
    fn load(&mut self) -> Result<(), LinkError> {
        let (index, size) = (self.index, self.size);
        if self
            .noted
            .map
            .as_ref()
            .is_some_and(|map| same_size(map.size(), size))
        {
            return Ok(());
        }
        let kept = self
            .held
            .kept(index)?
            .filter(|state| same_size(state.map.size(), size));
        let (map, done) = match kept {
            Some(state) => (state.map, state.done),
            None => {
                let map = ChunkMap::of(size).ok_or_else(too_large)?;
                self.held.start_anew(index, size, &mut self.reopened)?;
                (map, false)
            }
        };
        *self.noted = Noted {
            map: Some(map),
            done,
            ..Noted::default()
        };
        Ok(())
    }

    /// The noted map as it stands for this file's size, when it was kept for
    /// another.
    fn restated(&self) -> Result<Option<ChunkMap>, LinkError> {
        self.noted
            .map
            .as_ref()
            .filter(|map| map.size() != self.size)
            .map(|map| map.clone().stated(self.size).ok_or_else(too_large))
            .transpose()
    }

    /// Verify `data`, write it, verify it again as the disk has it, and note
    /// it. `admitted` is the chunk's leave to be written, which counts only
    /// if it still stands now that the file's lock is held.
    pub fn store(
        &mut self,
        admitted: &ChunkWrite,
        chunk: u32,
        hash: Hash,
        data: &[u8],
    ) -> Result<Stored, LinkError> {
        if self.size.hash(chunk, data) != Some(hash) {
            return Err(chunk_changed(chunk));
        }
        admitted.stands()?;
        #[cfg(test)]
        self.step(Step::Begun)?;
        self.load()?;
        let restated = self.restated()?;
        let named = restated
            .as_ref()
            .or(self.noted.map.as_ref())
            .and_then(|map| map.get(chunk));
        if named == Some(hash) {
            return Ok(Stored::Held);
        }
        if self.noted.done {
            // Other bytes than the ones accepted: in progress again.
            self.held
                .rename(self.index, FileKind::Done, FileKind::Part)?;
            if restated.is_some() {
                // A map of the file with its size open is never found beside
                // the accepted name, which only a cut file has.
                sync_names(&self.held.folder())?;
            }
            self.noted.done = false;
            self.reopened = true;
        }
        let changed = match restated {
            Some(map) => Some(map),
            None if named.is_some() => self.noted.map.clone(),
            None => None,
        };
        if let Some(mut map) = changed {
            // Off the map for good before its bytes are replaced, and with it
            // what the map names under another size only. The notes change
            // only with the disk: they must not lack what it names.
            map.set(chunk, None);
            #[cfg(test)]
            self.step(Step::Map)?;
            self.held.keep(self.index, &map)?;
            *self.noted = Noted {
                map: Some(map),
                ..Noted::default()
            };
        }
        if !self.write(chunk, hash, data)? {
            return Err(chunk_changed(chunk));
        }
        #[cfg(test)]
        self.step(Step::Written)?;
        if let Some(map) = &mut self.noted.map {
            map.set(chunk, Some(hash));
        }
        self.noted.unsaved = self.noted.unsaved.saturating_add(1);
        let now = Instant::now();
        self.noted.since.get_or_insert(now);
        if self.noted.due(now) {
            self.save()?;
        }
        Ok(Stored::Written)
    }

    /// Put `data` in the data file and on the disk; whether reading it back
    /// gives `hash`.
    fn write(&self, chunk: u32, hash: Hash, data: &[u8]) -> Result<bool, LinkError> {
        let disk = Disk::process();
        let (offset, _) = self.size.span(chunk).ok_or_else(|| chunk_changed(chunk))?;
        let path = self.held.file(self.index, FileKind::Part);
        let file = disk
            .open_blocking(&path, Open::create_or_keep().without_following_links())
            .map_err(disk_failed("open a read's file"))?;
        disk.write_all_at_blocking(&path, &file, data, offset)
            .map_err(disk_failed("write a chunk"))?;
        file.sync_all()
            .map_err(|error| failed("sync a chunk", &error))?;
        let mut back = vec![0u8; data.len()];
        match disk
            .read_exact_at_blocking(&path, &file, &mut back, offset)
            .map_err(disk_failed("read a chunk back"))?
        {
            ReadAt::Filled => Ok(self.size.hash(chunk, &back) == Some(hash)),
            ReadAt::Short => Ok(false),
        }
    }

    #[cfg(test)]
    fn step(&self, step: Step) -> Result<(), LinkError> {
        match &self.on_step {
            Some(on_step) => on_step(step).map_err(|error| failed("a test's step", &error)),
            None => Ok(()),
        }
    }
}

impl HeldFile for Locked {
    fn map(&self) -> Result<Option<ChunkMap>, LinkError> {
        self.chunks()
    }

    /// Its name says so, and it keeps its map. `whole` is kept in place of a
    /// map of the file with its size open, and then the file in progress is
    /// cut to that size: what is past it was sent before the size was known.
    /// A crash between the two leaves a settled map and a longer file, so
    /// the file is cut whatever its map says. A crash that undoes the rename
    /// leaves a whole file in progress, whose next finish is accepted.
    fn accept(mut self, whole: &ChunkMap) -> Result<(), LinkError> {
        let FileSize::Known(size) = whole.size() else {
            return Err(LinkError::new(
                ErrorKind::Protocol,
                "a file is not accepted before its size is known",
            ));
        };
        // Its map was read whole from the disk, so nothing waits to be noted.
        *self.noted = Noted::default();
        if size == 0 {
            // An empty file has no chunk that would have made it.
            return Disk::process()
                .open_blocking(
                    &self.held.accepted_path(self.index),
                    Open::create_or_keep().without_following_links(),
                )
                .map(drop)
                .map_err(disk_failed("make an empty file"));
        }
        if self.held.kept_map(self.index)?.as_ref() != Some(whole) {
            #[cfg(test)]
            self.step(Step::Map)?;
            self.held.keep(self.index, whole)?;
        }
        self.held.cut(self.index, size)?;
        // Its data was found under this lock: not in progress means accepted.
        Disk::process()
            .move_replacing_blocking(
                &self.held.file(self.index, FileKind::Part),
                &self.held.accepted_path(self.index),
            )
            .if_present()
            .map(drop)
            .map_err(disk_failed("rename a read's file"))
    }
}

impl ChunkStore {
    fn table(&self) -> std::sync::MutexGuard<'_, HashMap<(HeldRead, Part), FileLock>> {
        self.locks.lock().unwrap_or_else(|error| error.into_inner())
    }

    fn lock_of(&self, held: &HeldRead, part: Part) -> FileLock {
        let mut locks = self.table();
        let key = (held.clone(), part);
        if let Some(lock) = locks.get(&key) {
            return lock.clone();
        }
        // A lock only the table has is held by no one, and none can take it
        // meanwhile.
        locks.retain(|_, lock| {
            Arc::strong_count(lock) > 1 || lock.try_lock().is_ok_and(|noted| noted.unsaved > 0)
        });
        let lock = FileLock::default();
        locks.insert(key, lock.clone());
        lock
    }

    fn locked(
        &self,
        held: &HeldRead,
        index: u32,
        size: FileSize,
        noted: OwnedMutexGuard<Noted>,
    ) -> Locked {
        Locked {
            held: held.clone(),
            index,
            size,
            noted,
            reopened: false,
            #[cfg(test)]
            on_step: self.on_step.lock().unwrap().clone(),
        }
    }

    /// Wait for file `index` of `size` and lock it.
    pub async fn lock(&self, held: &HeldRead, index: u32, size: FileSize) -> Locked {
        let noted = self.lock_of(held, Part::File(index)).lock_owned().await;
        self.locked(held, index, size, noted)
    }

    /// [`Self::lock`], off the runtime.
    pub fn lock_blocking(&self, held: &HeldRead, index: u32, size: FileSize) -> Locked {
        let noted = self.lock_of(held, Part::File(index)).blocking_lock_owned();
        self.locked(held, index, size, noted)
    }

    /// Hold the making of the read's folder.
    pub async fn lock_folder(&self, held: &HeldRead) -> impl Send + Sync + use<> {
        self.lock_of(held, Part::Folder).lock_owned().await
    }

    /// [`Self::lock_folder`], off the runtime.
    pub fn lock_folder_blocking(&self, held: &HeldRead) -> impl Send + Sync + use<> {
        self.lock_of(held, Part::Folder).blocking_lock_owned()
    }

    /// The locks that `of` picks by the read they are of.
    fn locks_of(&self, of: impl Fn(&HeldRead) -> bool) -> Vec<(HeldRead, Part, FileLock)> {
        self.table()
            .iter()
            .filter(|((held, _), _)| of(held))
            .map(|((held, part), lock)| (held.clone(), *part, lock.clone()))
            .collect()
    }

    /// Note on the disk what is known of the read's files in memory alone,
    /// and let the memory go. What cannot be noted is sent again. Returns
    /// the first trouble.
    pub fn rest_blocking(&self, held: &HeldRead) -> Result<(), LinkError> {
        let mut rested = Ok(());
        for (held, part, lock) in self.locks_of(|read| read == held) {
            let noted = lock.blocking_lock_owned();
            let (Part::File(index), Some(size)) = (part, noted.map.as_ref().map(ChunkMap::size))
            else {
                continue;
            };
            let mut locked = self.locked(&held, index, size, noted);
            rested = rested.and(locked.save());
            *locked.noted = Noted::default();
        }
        rested
    }

    /// Wait until nothing that already had a lock of the import's reads
    /// holds one, and forget what is known of them: their import is over.
    pub async fn settled(&self, import: &str) {
        for (_, _, lock) in self.locks_of(|read| read.import == import) {
            *lock.lock_owned().await = Noted::default();
        }
    }

    /// The files of the read that are accepted, by the lengths they may have
    /// in order. Reads each file's map and opens its data file once. `still`
    /// is asked before each file, and its error ends this.
    pub fn accepted_blocking(
        &self,
        held: &HeldRead,
        lengths: &[FileLength],
        still: impl Fn() -> Result<(), LinkError>,
    ) -> Result<Accepted, LinkError> {
        let mut accepted = Accepted::default();
        for (index, &length) in (0u32..).zip(lengths) {
            still()?;
            let _turn = self.lock_of(held, Part::File(index)).blocking_lock_owned();
            match held.state(index, length) {
                Ok(state) => {
                    if let Some((size, root)) =
                        state.and_then(|state| Some((state.accepted()?, state.map.root()?)))
                    {
                        accepted.roots.insert(index, root);
                        accepted.sizes.insert(index, size);
                    }
                }
                Err(error) => accepted.unread.push((index, error)),
            }
        }
        Ok(accepted)
    }

    #[cfg(test)]
    pub fn locks_kept(&self) -> usize {
        self.locks.lock().unwrap().len()
    }
}

/// What is held of a read's files, by the lengths they may have in order.
/// Reads each file's map and opens its data file once, without waiting for
/// writers: chunks not yet in a map are not counted.
pub fn held_blocking(
    held: &HeldRead,
    lengths: &[FileLength],
) -> Result<OpticalReadHeld, LinkError> {
    let mut sum = OpticalReadHeld::default();
    for (index, &length) in (0u32..).zip(lengths) {
        if let Some(state) = held.state(index, length)? {
            sum.bytes += bytes_held(&state.map);
            sum.files += u32::from(state.accepted().is_some());
        }
    }
    Ok(sum)
}

/// The reads the import's folder names.
pub fn reads_of_import_blocking(scratch: &Path, import: &str) -> Result<Vec<ReadId>, LinkError> {
    let Some(folder) = import_folder(scratch, import) else {
        return Ok(Vec::new());
    };
    let listed = Disk::process()
        .list_blocking(&folder.join(READS_FOLDER))
        .if_present()
        .map_err(disk_failed("list an import's reads"))?;
    Ok(listed
        .into_iter()
        .flatten()
        .filter_map(|entry| entry.path.file_name()?.to_str()?.parse().ok())
        .collect())
}

/// Those of `reads` that an import other than `import` has a folder for: one
/// listing of the imports' folders, and one lookup for each other import and
/// each read. A listing or a lookup that fails is an error, so nothing in
/// use is let go for it.
pub fn reads_elsewhere_blocking(
    scratch: &Path,
    import: Option<&str>,
    reads: &HashSet<ReadId>,
) -> Result<HashSet<ReadId>, LinkError> {
    let mut elsewhere = HashSet::new();
    if reads.is_empty() {
        return Ok(elsewhere);
    }
    let own = import.and_then(|import| import_folder(scratch, import));
    let listed = Disk::process()
        .list_blocking(&optical_root(scratch))
        .if_present()
        .map_err(disk_failed("list the imports' folders"))?;
    let others = listed
        .into_iter()
        .flatten()
        .filter_map(|entry| import_folder(scratch, entry.path.file_name()?.to_str()?))
        .filter(|folder| Some(folder) != own.as_ref());
    for folder in others {
        let folder = folder.join(READS_FOLDER);
        for read in reads {
            match Disk::process().uncached_blocking(&folder.join(read.to_string())) {
                PathReading::Missing { .. } => {}
                PathReading::Known { .. } => {
                    elsewhere.insert(*read);
                }
                reading => {
                    return Err(LinkError::new(
                        ErrorKind::StoreFailed,
                        format!("look up an import's disc read: {reading:?}"),
                    ));
                }
            }
        }
    }
    Ok(elsewhere)
}

#[cfg(test)]
#[path = "chunk_store_tests.rs"]
mod tests;
