//! A root served by a backend of its own: every call on a path under it goes
//! to that backend, its open files are not the operating system's, and a
//! call naming two backends answers as a move between two disks does.
//!
//! The second backend here keeps its files in a temporary folder under
//! another name, so a path under the mounted root exists nowhere on the
//! operating system's filesystem, and reaches a file only through the mount.

use std::io::{Read, Seek, SeekFrom, Write};

use super::*;
use crate::backend::{DirEntries, FolderHold, FolderOpen, Listing};
use crate::handle::BackendFile;

/// Serves `root` from the folder `store`.
struct Stored {
    root: PathBuf,
    store: PathBuf,
}

impl Stored {
    fn real(&self, path: &Path) -> PathBuf {
        self.store.join(
            path.strip_prefix(&self.root)
                .expect("a path under the mount"),
        )
    }

    fn shown(&self, real: PathBuf) -> PathBuf {
        match real.strip_prefix(&self.store) {
            Ok(below) => self.root.join(below),
            Err(_) => real,
        }
    }
}

/// An open file of [`Stored`]: not one the operating system hands out.
struct StoredFile(std::fs::File);

impl BackendFile for StoredFile {
    fn read(&self, buf: &mut [u8]) -> io::Result<usize> {
        (&self.0).read(buf)
    }
    fn write(&self, bytes: &[u8]) -> io::Result<usize> {
        (&self.0).write(bytes)
    }
    fn flush(&self) -> io::Result<()> {
        (&self.0).flush()
    }
    fn seek(&self, to: SeekFrom) -> io::Result<u64> {
        (&self.0).seek(to)
    }
    fn read_exact_at(&self, buf: &mut [u8], offset: u64) -> io::Result<()> {
        crate::backend::read_exact_at(&self.0, buf, offset)
    }
    fn write_all_at(&self, bytes: &[u8], offset: u64) -> io::Result<()> {
        crate::backend::write_all_at(&self.0, bytes, offset)
    }
    fn stat(&self) -> io::Result<RawStat> {
        self.0.metadata().map(|metadata| RawStat::of(&metadata))
    }
    fn set_len(&self, len: u64) -> io::Result<()> {
        self.0.set_len(len)
    }
    fn sync(&self) -> io::Result<SyncOutcome> {
        self.0.sync_all().map(|()| SyncOutcome::Durable)
    }
    fn restrict_to_owner(&self, _what: OwnerOnly) -> io::Result<()> {
        Ok(())
    }
}

/// Each call goes to the real filesystem at the stored name.
macro_rules! stored {
    ($($name:ident($($arg:ident: $kind:ty),*) -> $out:ty;)*) => {
        $(fn $name(&self, path: &Path $(, $arg: $kind)*) -> $out {
            SystemBackend.$name(&self.real(path) $(, $arg)*)
        })*
    };
}

impl DiskBackend for Stored {
    stored! {
        stat() -> io::Result<RawStat>;
        lstat() -> io::Result<RawStat>;
        list() -> io::Result<Listing>;
        open_dir() -> io::Result<DirEntries>;
        open_dir_unfollowed() -> io::Result<FolderOpen>;
        hold_dir_unfollowed() -> io::Result<FolderHold>;
        has_entries() -> io::Result<bool>;
        read_link() -> io::Result<PathBuf>;
        remove_file() -> io::Result<()>;
        remove_dir() -> io::Result<()>;
        remove_tree() -> io::Result<()>;
        create_dir_all(access: Access) -> io::Result<()>;
        create_dir(access: Access) -> io::Result<()>;
        write_new(bytes: &[u8], access: Access) -> Result<SyncOutcome, WriteFailure>;
        sync_file() -> io::Result<SyncOutcome>;
        read() -> io::Result<Vec<u8>>;
        write(bytes: &[u8], replace: Replace, access: Access) -> io::Result<()>;
        sync_dir() -> io::Result<SyncOutcome>;
        restrict_to_owner(what: OwnerOnly) -> io::Result<()>;
        set_modified(at: SystemTime) -> io::Result<()>;
    }

    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        SystemBackend
            .canonicalize(&self.real(path))
            .map(|real| self.shown(real))
    }
    fn rename(&self, source: &Path, dest: &Path) -> io::Result<()> {
        SystemBackend.rename(&self.real(source), &self.real(dest))
    }
    fn rename_no_replace(&self, source: &Path, dest: &Path) -> io::Result<()> {
        SystemBackend.rename_no_replace(&self.real(source), &self.real(dest))
    }
    fn rename_claimed(
        &self,
        source: &Path,
        dest: &Path,
    ) -> Result<(), crate::backend::ClaimedRenameFailed> {
        SystemBackend.rename_claimed(&self.real(source), &self.real(dest))
    }
    fn hard_link(&self, source: &Path, dest: &Path) -> io::Result<()> {
        SystemBackend.hard_link(&self.real(source), &self.real(dest))
    }
    fn symlink(&self, target: &Path, at: &Path) -> io::Result<()> {
        SystemBackend.symlink(target, &self.real(at))
    }
    fn open(&self, path: &Path, open: Open) -> io::Result<DiskFile> {
        let file = SystemBackend.open(&self.real(path), open)?;
        let file = file.into_os_file().expect("the system's own file");
        Ok(DiskFile::of_backend(Box::new(StoredFile(file))))
    }
    fn read_from(&self, mut file: DiskFile) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    }
    fn sync_handle(&self, file: &DiskFile) -> io::Result<SyncOutcome> {
        file.sync()
    }
    fn restrict_handle_to_owner(&self, file: &DiskFile, what: OwnerOnly) -> io::Result<()> {
        file.restrict_to_owner(what)
    }
}

/// A disk with `<temp>/mounted` served from `<temp>/store`, and the folder
/// `<temp>/local` on the operating system's filesystem.
struct Fixture {
    _temp: tempfile::TempDir,
    disk: Disk,
    mounted: PathBuf,
    store: PathBuf,
    local: PathBuf,
}

fn fixture() -> Fixture {
    let temp = tempfile::tempdir().expect("temp dir");
    let base = temp.path().canonicalize().expect("temp dir");
    let (mounted, store, local) = (base.join("mounted"), base.join("store"), base.join("local"));
    std::fs::create_dir(&store).expect("store");
    std::fs::create_dir(&local).expect("local");
    let disk = Disk::with_seams(Arc::new(SystemBackend), ManualClock::at(at(0)));
    disk.mount(
        mounted.clone(),
        Arc::new(Stored {
            root: mounted.clone(),
            store: store.clone(),
        }),
    );
    Fixture {
        _temp: temp,
        disk,
        mounted,
        store,
        local,
    }
}

#[test]
fn every_call_under_a_mounted_root_goes_to_its_backend() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let folder = fixture.mounted.join("Synthetic Title (2001)");
    let file = folder.join("synthetic.mkv");

    disk.create_dir_blocking(&folder, Parents::MustExist)
        .expect("folder");
    disk.write_blocking(&file, b"synthetic", Replace::Never, Access::Default)
        .expect("write");

    // The mounted root is no folder of the operating system's.
    assert!(!fixture.mounted.exists());
    assert_eq!(
        std::fs::read(fixture.store.join("Synthetic Title (2001)/synthetic.mkv")).expect("stored"),
        b"synthetic"
    );
    assert_eq!(disk.read_blocking(&file).expect("read"), b"synthetic");
    assert_eq!(disk.uncached_blocking(&file).size(), Some(9));
    let listed = disk.list_blocking(&folder).expect("list");
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].path, file);

    let renamed = folder.join("synthetic.renamed.mkv");
    disk.move_exclusive_blocking(&file, &renamed).expect("move");
    assert!(matches!(
        disk.uncached_blocking(&file),
        PathReading::Missing { .. }
    ));
    assert_eq!(disk.read_blocking(&renamed).expect("read"), b"synthetic");

    disk.remove_blocking(&renamed, Remove::File)
        .expect("remove");
    assert!(
        !fixture
            .store
            .join("Synthetic Title (2001)/synthetic.renamed.mkv")
            .exists()
    );
}

#[test]
fn a_path_outside_every_mount_stays_on_the_operating_system() {
    let fixture = fixture();
    let file = fixture.local.join("synthetic.nfo");
    fixture
        .disk
        .write_blocking(&file, b"local", Replace::Never, Access::Default)
        .expect("write");
    assert_eq!(std::fs::read(&file).expect("on disk"), b"local");
    let handle = fixture
        .disk
        .open_blocking(&file, Open::read())
        .expect("open");
    assert!(handle.as_os_file().is_some());
}

#[test]
fn a_mounted_file_opens_as_a_handle_that_is_not_the_operating_systems() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.mounted.join("synthetic.bin");

    let mut handle = disk
        .open_blocking(&file, Open::create_new().with_read_back())
        .expect("create");
    handle.write_all(b"0123456789").expect("write");
    assert_eq!(
        disk.finish_blocking(&file, handle).expect("finish"),
        SyncOutcome::Durable
    );

    let mut handle = disk.open_blocking(&file, Open::read()).expect("open");
    assert!(handle.as_os_file().is_none());
    assert_eq!(handle.len().expect("len"), 10);
    handle.seek(SeekFrom::Start(4)).expect("seek");
    let mut rest = String::new();
    handle.read_to_string(&mut rest).expect("read");
    assert_eq!(rest, "456789");

    let mut middle = [0u8; 3];
    assert!(matches!(
        disk.read_exact_at_blocking(&file, &handle, &mut middle, 2)
            .expect("read at"),
        ReadAt::Filled
    ));
    assert_eq!(&middle, b"234");
    let mut past = [0u8; 4];
    assert!(matches!(
        disk.read_exact_at_blocking(&file, &handle, &mut past, 8)
            .expect("read at"),
        ReadAt::Short
    ));
    assert!(handle.into_os_file().is_err());
}

#[test]
fn a_call_naming_two_backends_answers_as_two_disks_do() {
    let fixture = fixture();
    let disk = &fixture.disk;
    let local = fixture.local.join("synthetic.mkv");
    let mounted = fixture.mounted.join("synthetic.mkv");
    std::fs::write(&local, b"synthetic").expect("fixture");

    let refused = disk
        .backend_of_both(&local, &mounted)
        .err()
        .expect("two backends");
    assert!(crate::reading::is_cross_device_error(&refused));
    assert!(
        disk.backend_of_both(&mounted, &fixture.mounted.join("other.mkv"))
            .is_ok()
    );

    // Neither a rename nor a hard link reaches across; both leave the source.
    assert!(disk.move_exclusive_blocking(&local, &mounted).is_err());
    assert!(matches!(
        disk.link_blocking(&local, &mounted, Link::Hard),
        Ok(LinkOutcome::NotPossible) | Err(_)
    ));
    assert_eq!(std::fs::read(&local).expect("kept"), b"synthetic");
    assert!(!fixture.store.join("synthetic.mkv").exists());
}

#[test]
fn the_longest_mounted_root_serves_a_path() {
    let fixture = fixture();
    let inner_store = fixture.local.join("inner-store");
    std::fs::create_dir(&inner_store).expect("inner store");
    let inner = fixture.mounted.join("inner");
    fixture.disk.mount(
        inner.clone(),
        Arc::new(Stored {
            root: inner.clone(),
            store: inner_store.clone(),
        }),
    );
    fixture
        .disk
        .write_blocking(
            &inner.join("synthetic.nfo"),
            b"inner",
            Replace::Never,
            Access::Default,
        )
        .expect("write");
    assert_eq!(
        std::fs::read(inner_store.join("synthetic.nfo")).expect("stored"),
        b"inner"
    );
    assert!(!fixture.store.join("inner").exists());
}

#[tokio::test]
async fn a_mounted_file_reads_writes_and_seeks_from_async_code() {
    use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt};

    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.mounted.join("synthetic.bin");
    // Larger than one bridged chunk, so a read and a write each take several.
    let contents: Vec<u8> = (0..5 * 1024 * 1024u32)
        .map(|byte| (byte % 251) as u8)
        .collect();

    let mut handle = disk.open(&file, Open::create_new()).await.expect("create");
    handle.write_all(&contents).await.expect("write");
    assert_eq!(
        disk.finish(&file, handle).await.expect("finish"),
        SyncOutcome::Durable
    );
    assert_eq!(
        std::fs::read(fixture.store.join("synthetic.bin")).expect("stored"),
        contents
    );

    let mut handle = disk.open(&file, Open::read()).await.expect("open");
    assert_eq!(handle.len().await.expect("len"), contents.len() as u64);
    let mut read = Vec::new();
    handle.read_to_end(&mut read).await.expect("read");
    assert_eq!(read, contents);

    // A seek after a partial read lands where the caller is, not where the
    // bytes read ahead of them left the file.
    assert_eq!(handle.seek(SeekFrom::Start(10)).await.expect("seek"), 10);
    let mut few = [0u8; 4];
    handle.read_exact(&mut few).await.expect("read");
    assert_eq!(few, contents[10..14]);
    assert_eq!(handle.stream_position().await.expect("position"), 14);
    assert_eq!(handle.seek(SeekFrom::Current(6)).await.expect("seek"), 20);
    handle.read_exact(&mut few).await.expect("read");
    assert_eq!(few, contents[20..24]);

    // A write after a read lands at the caller's position too.
    let mut handle = disk
        .open(&file, Open::create_or_keep())
        .await
        .expect("open for both");
    handle.read_exact(&mut few).await.expect("read");
    handle.write_all(b"WXYZ").await.expect("write");
    disk.finish(&file, handle).await.expect("finish");
    let stored = std::fs::read(fixture.store.join("synthetic.bin")).expect("stored");
    assert_eq!(&stored[4..8], b"WXYZ");
    assert_eq!(stored[..4], contents[..4]);
    assert_eq!(stored[8..], contents[8..]);
}

#[tokio::test]
async fn a_write_a_mounted_file_refuses_fails_by_the_flush() {
    use tokio::io::AsyncWriteExt;

    let fixture = fixture();
    let file = fixture.mounted.join("synthetic.bin");
    std::fs::write(fixture.store.join("synthetic.bin"), b"kept").expect("fixture");

    let mut handle = fixture.disk.open(&file, Open::read()).await.expect("open");
    // Accepted, then refused behind the caller: the handle only reads.
    let _ = handle.write(b"synthetic").await;
    assert!(handle.flush().await.is_err());
    assert_eq!(
        std::fs::read(fixture.store.join("synthetic.bin")).expect("kept"),
        b"kept"
    );
}

#[tokio::test]
async fn a_mounted_file_handed_over_part_read_carries_on_from_there() {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    let fixture = fixture();
    let disk = &fixture.disk;
    let file = fixture.mounted.join("synthetic.bin");
    std::fs::write(fixture.store.join("synthetic.bin"), b"0123456789").expect("fixture");

    // Moved before the async side ever sees it.
    let mut blocking = disk
        .open_blocking(&file, Open::create_or_keep())
        .expect("open");
    let mut two = [0u8; 2];
    blocking.read_exact(&mut two).expect("read");

    let mut handle = DiskFileAsync::from(blocking);
    handle.read_exact(&mut two).await.expect("read");
    assert_eq!(&two, b"23");
    // The read took more of the file than the caller did; the write still
    // lands where the caller is.
    handle.write_all(b"AB").await.expect("write");
    let mut blocking = handle.into_std().await.expect("settled");
    let mut rest = String::new();
    blocking.read_to_string(&mut rest).expect("read");
    assert_eq!(rest, "6789");
    assert_eq!(
        std::fs::read(fixture.store.join("synthetic.bin")).expect("stored"),
        b"0123AB6789"
    );
}
