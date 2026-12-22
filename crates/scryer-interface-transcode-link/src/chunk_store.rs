//! The files of disc reads received in chunks, kept until their import is
//! over.
//!
//! What a read sent lives in its import's folder in Scryer's scratch, under
//! `reads/<read id>/`, and goes when the import cleanup removes that folder;
//! nothing here removes a read. File `index` of it is `<index>.part` while
//! chunks are missing and `<index>.done` once accepted, beside
//! `<index>.map`, which names the chunks verified on the disk
//! ([`ChunkMap`]). Nothing else is known of a file, so a store opened again
//! after a crash answers as the one before it did.
//!
//! The map never names bytes the disk does not hold: a chunk is written,
//! synced, read back and hashed before it is noted, and leaves the map
//! before its bytes are replaced. A map is replaced by a rename and its
//! folder synced. Only a map that is not there, is no map or is of another
//! size, or a data file that is gone or too short for its map, says that
//! nothing is held; whatever else fails is [`ErrorKind::StoreFailed`] or
//! [`ErrorKind::StoreFull`], and removes nothing.
//!
//! A file has one lock, held by a writer from before it asks whether its
//! lease still stands until its chunk is in the map, and by a finish
//! throughout. The functions named `_blocking`, and all of [`Locked`], block.

use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, Weak};

use scryer_application::disk::{
    Access, Disk, DiskError, IfPresent, Open, Parents, PathReading, ReadAt, Remove, Replace,
    Staging,
};
use scryer_application::optical::folder::{import_folder, import_folder_ids_blocking};
use scryer_transcode_link::accept::{ChunkWrite, HeldFile};
use scryer_transcode_link::chunks::{ChunkMap, Hash, ReadId, chunk_hash, chunk_span};
use scryer_transcode_link::{ErrorKind, LinkError};
use tokio::sync::{Mutex as AsyncMutex, OwnedMutexGuard};

/// The folder of an import's reads, in the import's own folder.
const READS_FOLDER: &str = "reads";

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

/// What the disk holds of a file.
#[derive(Debug)]
struct FileState {
    map: ChunkMap,
    /// Whether the data is under its accepted name.
    done: bool,
}

/// Where a store stopped, for a test that makes it fail there.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Step {
    /// The lock is held and the lease was found to stand.
    Begun,
    /// The chunk's bytes are in the data file, and not yet in the map.
    Written,
}

#[cfg(test)]
pub type OnStep = dyn Fn(Step) -> io::Result<()> + Send + Sync;

type FileLock = Weak<AsyncMutex<()>>;

/// The locks of the files being written or finished. What the files hold is
/// on the disk alone.
#[derive(Default)]
pub struct ChunkStore {
    /// Only files in use have a lock; the rest are dropped as one is added.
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

/// The length the data file must have for every chunk `map` names.
fn length_named(map: &ChunkMap) -> u64 {
    (0..map.chunks())
        .rev()
        .find(|&chunk| map.get(chunk).is_some())
        .and_then(|chunk| chunk_span(map.size(), chunk))
        .map_or(0, |(offset, length)| offset + length)
}

/// Bytes of the chunks `map` names.
fn bytes_held(map: &ChunkMap) -> u64 {
    (0..map.chunks())
        .filter(|&chunk| map.get(chunk).is_some())
        .filter_map(|chunk| chunk_span(map.size(), chunk))
        .map(|(_, length)| length)
        .sum()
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
            .map(|file| file.metadata().map(|data| data.len()))
            .transpose()
            .map_err(|error| failed("read the length of a read's file", &error))
    }

    /// What is held of file `index` of `size` bytes, `None` for nothing.
    /// Holds only while the file's lock is held.
    fn state(&self, index: u32, size: u64) -> Result<Option<FileState>, LinkError> {
        let data = match self.data_length(index, FileKind::Done)? {
            Some(length) => Some((length, true)),
            None => self
                .data_length(index, FileKind::Part)?
                .map(|length| (length, false)),
        };
        let Some((length, done)) = data else {
            return Ok(None);
        };
        if size == 0 {
            // An empty file has no chunk that would have made it a map.
            return Ok(ChunkMap::new(0)
                .filter(|_| done && length == 0)
                .map(|map| FileState { map, done }));
        }
        let map = Disk::process()
            .read_blocking(&self.file(index, FileKind::Map))
            .if_present()
            .map_err(disk_failed("read a read's chunk map"))?;
        Ok(map
            .and_then(|bytes| ChunkMap::decode(&bytes))
            .filter(|map| map.size() == size && length_named(map) <= length)
            .map(|map| FileState { map, done }))
    }

    /// Keep `map`: once this returns, a crash leaves this map and not the
    /// one before it, so the bytes it no longer names may be overwritten.
    fn keep(&self, index: u32, map: &ChunkMap) -> Result<(), LinkError> {
        Disk::process()
            .write_staged_blocking(
                &self.file(index, FileKind::Map),
                &map.encode(),
                Replace::Allowed,
                Access::OwnerOnly,
                Staging::Fixed,
                true,
            )
            .map_err(disk_failed("write a read's chunk map"))?;
        sync_names(&self.folder())
    }

    /// Forget file `index`, which holds nothing usable: its map goes first,
    /// and is gone for good before its bytes are.
    fn clear(&self, index: u32) -> Result<(), LinkError> {
        let remove = |kind| {
            Disk::process()
                .remove_blocking(&self.file(index, kind), Remove::File)
                .map(drop)
                .map_err(disk_failed("remove a read's stale file"))
        };
        remove(FileKind::Map)?;
        sync_names(&self.folder())?;
        remove(FileKind::Part)?;
        remove(FileKind::Done)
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
    size: u64,
    _turn: OwnedMutexGuard<()>,
    #[cfg(test)]
    on_step: Option<Arc<OnStep>>,
}

impl Locked {
    /// The chunks held; `None` for none.
    pub fn chunks(&self) -> Result<Option<ChunkMap>, LinkError> {
        Ok(self
            .held
            .state(self.index, self.size)?
            .map(|state| state.map))
    }

    /// Whether the file was accepted, with the BLAKE3 it was accepted by.
    pub fn accepted(&self) -> Result<Option<Hash>, LinkError> {
        Ok(self
            .held
            .state(self.index, self.size)?
            .filter(|state| state.done)
            .and_then(|state| state.map.root()))
    }

    /// Verify `data`, write it, verify it again as the disk has it, and note
    /// it in the map. `admitted` is the chunk's leave to be written, which
    /// counts only if it still stands now that the file's lock is held.
    pub fn store(
        &self,
        admitted: &ChunkWrite,
        chunk: u32,
        hash: Hash,
        data: &[u8],
    ) -> Result<Stored, LinkError> {
        let (held, index, size) = (&self.held, self.index, self.size);
        if chunk_hash(size, chunk, data) != Some(hash) {
            return Err(chunk_changed(chunk));
        }
        admitted.stands()?;
        #[cfg(test)]
        self.step(Step::Begun)?;
        let (mut map, done) = match held.state(index, size)? {
            Some(state) => (state.map, state.done),
            None => {
                held.clear(index)?;
                let map = ChunkMap::new(size).ok_or_else(|| {
                    LinkError::new(ErrorKind::Protocol, "a file too large for chunks")
                })?;
                (map, false)
            }
        };
        if map.get(chunk) == Some(hash) {
            return Ok(Stored::Held);
        }
        if done {
            // Other bytes than the ones accepted: in progress again.
            held.rename(index, FileKind::Done, FileKind::Part)?;
        }
        if map.get(chunk).is_some() {
            map.set(chunk, None);
            held.keep(index, &map)?;
        }
        if !self.write(chunk, hash, data)? {
            return Err(chunk_changed(chunk));
        }
        #[cfg(test)]
        self.step(Step::Written)?;
        map.set(chunk, Some(hash));
        held.keep(index, &map)?;
        Ok(Stored::Written)
    }

    /// Put `data` in the data file and on the disk; whether reading it back
    /// gives `hash`.
    fn write(&self, chunk: u32, hash: Hash, data: &[u8]) -> Result<bool, LinkError> {
        let disk = Disk::process();
        let (offset, _) = chunk_span(self.size, chunk).ok_or_else(|| chunk_changed(chunk))?;
        let path = self.held.file(self.index, FileKind::Part);
        let file: File = disk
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
            ReadAt::Filled => Ok(chunk_hash(self.size, chunk, &back) == Some(hash)),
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

    /// Its name says so, and it keeps its map. A crash that undoes the
    /// rename leaves a whole file in progress, whose next finish is
    /// accepted.
    fn accept(self) -> Result<(), LinkError> {
        if self.size == 0 {
            // An empty file has no chunk that would have made it.
            return Disk::process()
                .open_blocking(
                    &self.held.accepted_path(self.index),
                    Open::create_or_keep().without_following_links(),
                )
                .map(drop)
                .map_err(disk_failed("make an empty file"));
        }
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
    fn lock_of(&self, held: &HeldRead, part: Part) -> Arc<AsyncMutex<()>> {
        let mut locks = self.locks.lock().unwrap_or_else(|error| error.into_inner());
        let key = (held.clone(), part);
        if let Some(lock) = locks.get(&key).and_then(Weak::upgrade) {
            return lock;
        }
        locks.retain(|_, lock| lock.strong_count() > 0);
        let lock = Arc::new(AsyncMutex::new(()));
        locks.insert(key, Arc::downgrade(&lock));
        lock
    }

    fn locked(&self, held: &HeldRead, index: u32, size: u64, turn: OwnedMutexGuard<()>) -> Locked {
        Locked {
            held: held.clone(),
            index,
            size,
            _turn: turn,
            #[cfg(test)]
            on_step: self.on_step.lock().unwrap().clone(),
        }
    }

    /// Wait for file `index` of `size` bytes and lock it.
    pub async fn lock(&self, held: &HeldRead, index: u32, size: u64) -> Locked {
        let turn = self.lock_of(held, Part::File(index)).lock_owned().await;
        self.locked(held, index, size, turn)
    }

    /// [`Self::lock`], off the runtime.
    pub fn lock_blocking(&self, held: &HeldRead, index: u32, size: u64) -> Locked {
        let turn = self.lock_of(held, Part::File(index)).blocking_lock_owned();
        self.locked(held, index, size, turn)
    }

    /// Hold the making of the read's folder.
    pub async fn lock_folder(&self, held: &HeldRead) -> OwnedMutexGuard<()> {
        self.lock_of(held, Part::Folder).lock_owned().await
    }

    /// Wait until nothing that already had a lock of the import's reads
    /// holds one.
    pub async fn settled(&self, import: &str) {
        let busy: Vec<_> = self
            .locks
            .lock()
            .unwrap_or_else(|error| error.into_inner())
            .iter()
            .filter(|((held, _), _)| held.import == import)
            .filter_map(|(_, lock)| lock.upgrade())
            .collect();
        for lock in busy {
            drop(lock.lock_owned().await);
        }
    }

    #[cfg(test)]
    pub fn locks_kept(&self) -> usize {
        self.locks.lock().unwrap().len()
    }
}

/// Bytes held of a read's files, by their sizes in order. Reads each file's
/// map and opens its data file once, without waiting for writers.
pub fn held_bytes_blocking(held: &HeldRead, sizes: &[u64]) -> Result<u64, LinkError> {
    let mut bytes = 0;
    for (index, &size) in (0u32..).zip(sizes) {
        if let Some(state) = held.state(index, size)? {
            bytes += bytes_held(&state.map);
        }
    }
    Ok(bytes)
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

/// Those of `reads` that an import other than `import` has a folder for. One
/// lookup for each other import that still has a folder and each read; a
/// lookup that fails counts as having one, so nothing in use is let go.
pub fn reads_elsewhere_blocking(
    scratch: &Path,
    import: &str,
    reads: &HashSet<ReadId>,
) -> HashSet<ReadId> {
    let others: Vec<PathBuf> = import_folder_ids_blocking(scratch)
        .into_iter()
        .filter(|id| id != import)
        .filter_map(|id| import_folder(scratch, &id))
        .map(|folder| folder.join(READS_FOLDER))
        .collect();
    reads
        .iter()
        .filter(|read| {
            others.iter().any(|reads| {
                !matches!(
                    Disk::process().uncached_blocking(&reads.join(read.to_string())),
                    PathReading::Missing { .. }
                )
            })
        })
        .copied()
        .collect()
}

#[cfg(test)]
#[path = "chunk_store_tests.rs"]
mod tests;
