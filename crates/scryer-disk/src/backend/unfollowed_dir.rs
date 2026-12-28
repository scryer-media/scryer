//! A folder listed from a handle opened without following a link.
//!
//! Unix: the folder is opened with `O_DIRECTORY | O_NOFOLLOW | O_CLOEXEC` and
//! listed from that descriptor with `fdopendir`, so a link at the folder's
//! own name is refused by the open and the entries read are those of the
//! folder the handle holds, whatever is put at its name afterwards. An
//! entry's kind comes from the listing's `d_type`; where that is unknown it
//! is one `fstatat` relative to the held descriptor that does not follow a
//! link. The stream is closed when the listing and every entry taken from
//! it are dropped, however the listing ends.
//!
//! Windows: the folder is opened as itself, never through a reparse point,
//! with sharing that refuses its deletion and renaming while the handle is
//! held; a name surrogate (a symbolic link or a junction) is refused, and
//! anything but a folder. The listing then reads the folder by its path
//! while that handle stays open.
//!
//! A folder held for removals is opened the same way. On Unix each entry is
//! looked up and removed relative to the held descriptor; on Windows by its
//! path under the folder, which the held handle keeps from being removed or
//! renamed.

use std::io;
use std::path::Path;

#[cfg(unix)]
use super::{DiskBackend, SystemBackend};
use super::{FolderHold, FolderOpen};
#[cfg(any(unix, windows))]
use super::{HeldFolder, RawVisit};
#[cfg(any(unix, windows))]
use crate::reading::EntryKind;

/// Why an open without following a link was refused.
#[cfg(any(unix, windows))]
pub(super) enum Refused {
    Link,
    NotAFolder,
}

/// Classify a refused open by one read of the name that does not follow a
/// link: on the refusal path alone, so an open that succeeds costs no probe.
#[cfg(unix)]
fn classify_refusal(path: &Path, error: io::Error) -> io::Result<Refused> {
    match SystemBackend.lstat(path) {
        Ok(stat) if stat.kind == EntryKind::Symlink => Ok(Refused::Link),
        Ok(stat) if stat.kind != EntryKind::Directory => Ok(Refused::NotAFolder),
        // A folder now: the refusal came from elsewhere in the path, such as
        // a loop of links in a parent, or the name changed between the two.
        Ok(_) => Err(error),
        Err(read) => Err(read),
    }
}

/// The folder at `path`, opened with `O_DIRECTORY | O_NOFOLLOW`, or why
/// the open was refused.
#[cfg(unix)]
fn open_folder(path: &Path) -> io::Result<Result<std::fs::File, Refused>> {
    use std::os::unix::fs::OpenOptionsExt;
    let opened = std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
        .open(path);
    match opened {
        Ok(folder) => Ok(Ok(folder)),
        Err(error)
            if error.raw_os_error() == Some(libc::ELOOP)
                || error.raw_os_error() == Some(libc::ENOTDIR) =>
        {
            classify_refusal(path, error).map(Err)
        }
        Err(error) => Err(error),
    }
}

#[cfg(unix)]
pub(super) fn open(path: &Path) -> io::Result<FolderOpen> {
    let folder = match open_folder(path)? {
        Ok(folder) => folder,
        Err(Refused::Link) => return Ok(FolderOpen::Link),
        Err(Refused::NotAFolder) => return Ok(FolderOpen::NotAFolder),
    };
    let stream = stream_of(folder)?;
    Ok(FolderOpen::Opened(Box::new(Entries { stream })))
}

/// Unix: the folder is opened as [`open`] opens it and held by its
/// descriptor; each lookup is one `fstatat` and each removal one
/// `unlinkat`, both relative to that descriptor and neither following a
/// link, so a folder put at the name after the open is never reached.
#[cfg(unix)]
pub(super) fn hold(path: &Path) -> io::Result<FolderHold> {
    Ok(match open_folder(path)? {
        Ok(folder) => FolderHold::Held(Box::new(HeldDescriptor { folder })),
        Err(Refused::Link) => FolderHold::Link,
        Err(Refused::NotAFolder) => FolderHold::NotAFolder,
    })
}

#[cfg(unix)]
struct HeldDescriptor {
    folder: std::fs::File,
}

/// `name` as a terminated string, refusing an inner NUL.
#[cfg(unix)]
pub(super) fn c_name(name: &std::ffi::OsStr) -> io::Result<std::ffi::CString> {
    use std::os::unix::ffi::OsStrExt;
    std::ffi::CString::new(name.as_bytes()).map_err(|_| io::ErrorKind::InvalidInput.into())
}

#[cfg(unix)]
impl HeldFolder for HeldDescriptor {
    fn kind_of(&self, name: &std::ffi::OsStr) -> io::Result<EntryKind> {
        use std::os::fd::AsRawFd;
        let name = c_name(name)?;
        let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: the descriptor is open while `self.folder` is held, the
        // name is a terminated string, and `stat` is written on success.
        let read = unsafe {
            libc::fstatat(
                self.folder.as_raw_fd(),
                name.as_ptr(),
                stat.as_mut_ptr(),
                libc::AT_SYMLINK_NOFOLLOW,
            )
        };
        if read != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fstatat` succeeded, so `stat` is written.
        Ok(kind_of_mode(unsafe { stat.assume_init() }.st_mode))
    }

    fn remove_file(&self, name: &std::ffi::OsStr) -> io::Result<()> {
        use std::os::fd::AsRawFd;
        let name = c_name(name)?;
        // SAFETY: the descriptor is open while `self.folder` is held and the
        // name is a terminated string. Without `AT_REMOVEDIR` a folder is
        // refused, and a link is removed itself.
        let removed = unsafe { libc::unlinkat(self.folder.as_raw_fd(), name.as_ptr(), 0) };
        if removed != 0 {
            return Err(io::Error::last_os_error());
        }
        Ok(())
    }
}

/// A directory stream over an open folder, owning its descriptor.
#[cfg(unix)]
fn stream_of(folder: std::fs::File) -> io::Result<std::sync::Arc<Stream>> {
    use std::os::fd::IntoRawFd;
    let fd = folder.into_raw_fd();
    // SAFETY: `fd` is an open descriptor this call owns; on success the
    // stream owns it and closes it with `closedir`.
    let dir = unsafe { libc::fdopendir(fd) };
    let Some(dir) = std::ptr::NonNull::new(dir) else {
        let error = io::Error::last_os_error();
        // SAFETY: `fdopendir` failed, so the descriptor is still ours.
        unsafe { libc::close(fd) };
        return Err(error);
    };
    Ok(std::sync::Arc::new(Stream {
        dir: std::sync::Mutex::new(dir),
        fd,
    }))
}

/// The folder at `path`, opened as itself and held against removal and
/// renaming, or why it was refused.
#[cfg(windows)]
pub(super) fn hold_folder(path: &Path) -> io::Result<Result<std::fs::File, Refused>> {
    use std::os::windows::fs::OpenOptionsExt;
    // FILE_SHARE_READ | FILE_SHARE_WRITE, without FILE_SHARE_DELETE: while
    // the handle is held the folder cannot be removed or renamed, so another
    // cannot take its name during the listing.
    const SHARE_READ_WRITE: u32 = 0x1 | 0x2;
    let held = std::fs::OpenOptions::new()
        .read(true)
        .share_mode(SHARE_READ_WRITE)
        .custom_flags(super::NO_FOLLOW_FLAGS)
        .open(path)?;
    let facts = super::by_handle::ByHandle::of(&held)?;
    if facts.is_name_surrogate() {
        return Ok(Err(Refused::Link));
    }
    if facts.kind() != EntryKind::Directory {
        return Ok(Err(Refused::NotAFolder));
    }
    Ok(Ok(held))
}

#[cfg(windows)]
pub(super) fn open(path: &Path) -> io::Result<FolderOpen> {
    let held = match hold_folder(path)? {
        Ok(held) => held,
        Err(Refused::Link) => return Ok(FolderOpen::Link),
        Err(Refused::NotAFolder) => return Ok(FolderOpen::NotAFolder),
    };
    let entries = std::fs::read_dir(path)?;
    Ok(FolderOpen::Opened(Box::new(entries.map(move |entry| {
        // The handle lives as long as the listing does.
        let _held = &held;
        entry.map(|entry| Box::new(entry) as Box<dyn RawVisit>)
    }))))
}

/// Windows: the folder is held as [`open`] holds it, so it cannot be
/// removed or renamed, and another folder or a junction cannot take its
/// name, while the handle is open. Each entry is then read and removed by
/// its path under the held folder: the lookup does not follow a link at the
/// entry's own name, and the removal of a link removes the link.
#[cfg(windows)]
pub(super) fn hold(path: &Path) -> io::Result<FolderHold> {
    Ok(match hold_folder(path)? {
        Ok(held) => FolderHold::Held(Box::new(HeldHandle {
            _held: held,
            path: path.to_path_buf(),
        })),
        Err(Refused::Link) => FolderHold::Link,
        Err(Refused::NotAFolder) => FolderHold::NotAFolder,
    })
}

#[cfg(windows)]
struct HeldHandle {
    /// Keeps the folder from being removed or renamed.
    _held: std::fs::File,
    path: std::path::PathBuf,
}

#[cfg(windows)]
impl HeldFolder for HeldHandle {
    fn kind_of(&self, name: &std::ffi::OsStr) -> io::Result<EntryKind> {
        use super::DiskBackend;
        Ok(super::SystemBackend.lstat(&self.path.join(name))?.kind)
    }

    fn remove_file(&self, name: &std::ffi::OsStr) -> io::Result<()> {
        std::fs::remove_file(self.path.join(name))
    }
}

#[cfg(not(any(unix, windows)))]
pub(super) fn open(path: &Path) -> io::Result<FolderOpen> {
    let _ = path;
    Err(io::ErrorKind::Unsupported.into())
}

#[cfg(not(any(unix, windows)))]
pub(super) fn hold(path: &Path) -> io::Result<FolderHold> {
    let _ = path;
    Err(io::ErrorKind::Unsupported.into())
}

/// An open directory stream and its descriptor.
#[cfg(unix)]
struct Stream {
    /// Read only by the listing, under the lock.
    dir: std::sync::Mutex<std::ptr::NonNull<libc::DIR>>,
    /// The stream's own descriptor, for `fstatat` from its entries.
    fd: std::os::fd::RawFd,
}

// SAFETY: the stream pointer is used only under its lock (`readdir`) and in
// `drop` (`closedir`), which runs once no other reference is left; `fd` is a
// plain descriptor number that `fstatat` may use from any thread.
#[cfg(unix)]
unsafe impl Send for Stream {}
#[cfg(unix)]
unsafe impl Sync for Stream {}

#[cfg(unix)]
impl Drop for Stream {
    fn drop(&mut self) {
        let dir = *self
            .dir
            .get_mut()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        // SAFETY: the stream is open and this is its only close; it closes
        // the descriptor with it.
        unsafe { libc::closedir(dir.as_ptr()) };
    }
}

#[cfg(unix)]
struct Entries {
    stream: std::sync::Arc<Stream>,
}

/// Where `errno` lives, so it can be cleared before a `readdir`: a null
/// answer is the end of the listing only when `errno` is still zero.
#[cfg(unix)]
fn clear_errno() {
    // SAFETY: each returns the calling thread's own `errno`.
    unsafe {
        #[cfg(target_os = "linux")]
        let errno = libc::__errno_location();
        #[cfg(any(
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "dragonfly"
        ))]
        let errno = libc::__error();
        #[cfg(not(any(
            target_os = "linux",
            target_os = "macos",
            target_os = "ios",
            target_os = "freebsd",
            target_os = "dragonfly"
        )))]
        // Android's C library among them.
        let errno = libc::__errno();
        *errno = 0;
    }
}

#[cfg(unix)]
impl Iterator for Entries {
    type Item = io::Result<Box<dyn RawVisit>>;

    fn next(&mut self) -> Option<Self::Item> {
        let dir = self
            .stream
            .dir
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner);
        loop {
            clear_errno();
            // SAFETY: the stream is open while `self.stream` is held, and
            // only this listing reads it, under the lock.
            let entry = unsafe { libc::readdir(dir.as_ptr()) };
            if entry.is_null() {
                let error = io::Error::last_os_error();
                return match error.raw_os_error() {
                    Some(0) | None => None,
                    Some(_) => Some(Err(error)),
                };
            }
            // SAFETY: a non-null `readdir` answer points at an entry valid
            // until the next `readdir` on this stream, which the lock holds
            // off; its name is a terminated string.
            let (name, kind) = unsafe {
                let entry = &*entry;
                let name = std::ffi::CStr::from_ptr(entry.d_name.as_ptr());
                (name.to_owned(), kind_of(entry.d_type))
            };
            let bytes = name.as_bytes();
            if bytes == b"." || bytes == b".." {
                continue;
            }
            return Some(Ok(Box::new(Entry {
                name,
                kind,
                stream: self.stream.clone(),
            })));
        }
    }
}

/// The kind a listing's `d_type` gives, `None` where it gives none.
#[cfg(unix)]
fn kind_of(d_type: u8) -> Option<EntryKind> {
    match d_type {
        libc::DT_UNKNOWN => None,
        libc::DT_DIR => Some(EntryKind::Directory),
        libc::DT_REG => Some(EntryKind::File),
        libc::DT_LNK => Some(EntryKind::Symlink),
        _ => Some(EntryKind::Other),
    }
}

/// The kind a `stat` mode gives.
#[cfg(unix)]
fn kind_of_mode(mode: libc::mode_t) -> EntryKind {
    match mode & libc::S_IFMT {
        libc::S_IFDIR => EntryKind::Directory,
        libc::S_IFREG => EntryKind::File,
        libc::S_IFLNK => EntryKind::Symlink,
        _ => EntryKind::Other,
    }
}

#[cfg(unix)]
struct Entry {
    name: std::ffi::CString,
    kind: Option<EntryKind>,
    /// Keeps the folder's descriptor open for the kind's probe.
    stream: std::sync::Arc<Stream>,
}

#[cfg(unix)]
impl RawVisit for Entry {
    fn name(&self) -> std::ffi::OsString {
        use std::os::unix::ffi::OsStrExt;
        std::ffi::OsStr::from_bytes(self.name.as_bytes()).to_os_string()
    }

    fn kind(&self) -> io::Result<EntryKind> {
        if let Some(kind) = self.kind {
            return Ok(kind);
        }
        Ok(kind_of_mode(self.stat()?.st_mode))
    }

    fn len(&self) -> io::Result<u64> {
        // A negative size is not one a filesystem reports; read it as zero.
        Ok(u64::try_from(self.stat()?.st_size).unwrap_or(0))
    }
}

#[cfg(unix)]
impl Entry {
    /// The entry's own status, read in the held folder; a link is not
    /// followed.
    fn stat(&self) -> io::Result<libc::stat> {
        let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
        // SAFETY: the descriptor is open while `self.stream` is held, the
        // name is a terminated string, and `stat` is written on success.
        let read = unsafe {
            libc::fstatat(
                self.stream.fd,
                self.name.as_ptr(),
                stat.as_mut_ptr(),
                libc::AT_SYMLINK_NOFOLLOW,
            )
        };
        if read != 0 {
            return Err(io::Error::last_os_error());
        }
        // SAFETY: `fstatat` succeeded, so `stat` is written.
        Ok(unsafe { stat.assume_init() })
    }
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    /// The listing and a kind the listing did not carry are both read from
    /// the folder the handle holds, not from whatever takes its name later.
    #[test]
    fn entries_and_unknown_kinds_come_from_the_held_folder() {
        use std::os::unix::fs::OpenOptionsExt;
        let temp = tempfile::tempdir().expect("temp dir");
        let folder = temp.path().join("fixture-folder");
        std::fs::create_dir(&folder).unwrap();
        std::fs::write(folder.join("a.webp"), b"a").unwrap();
        std::fs::create_dir(folder.join("inner")).unwrap();
        std::os::unix::fs::symlink(temp.path(), folder.join("link")).unwrap();
        let held = std::fs::OpenOptions::new()
            .read(true)
            .custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC)
            .open(&folder)
            .unwrap();
        let stream = stream_of(held).unwrap();

        // Another folder takes the name, holding other kinds.
        std::fs::rename(&folder, temp.path().join("fixture-moved")).unwrap();
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(folder.join("a.webp")).unwrap();
        std::fs::write(folder.join("other"), b"other").unwrap();

        let unknown = |name: &str| Entry {
            name: std::ffi::CString::new(name).unwrap(),
            kind: None,
            stream: stream.clone(),
        };
        assert_eq!(unknown("a.webp").kind().unwrap(), EntryKind::File);
        assert_eq!(unknown("inner").kind().unwrap(), EntryKind::Directory);
        assert_eq!(unknown("link").kind().unwrap(), EntryKind::Symlink);
        assert_eq!(
            unknown("other").kind().unwrap_err().kind(),
            io::ErrorKind::NotFound
        );

        let mut names = Entries {
            stream: stream.clone(),
        }
        .map(|entry| entry.unwrap().name().into_string().unwrap())
        .collect::<Vec<_>>();
        names.sort();
        assert_eq!(names, ["a.webp", "inner", "link"]);
    }

    /// Lookups and removals through a held folder reach the folder the
    /// handle holds, even after a link to another folder takes its name.
    #[test]
    fn removals_reach_the_held_folder_after_a_link_takes_its_name() {
        let temp = tempfile::tempdir().expect("temp dir");
        let folder = temp.path().join("fixture-folder");
        let moved = temp.path().join("fixture-moved");
        let target = temp.path().join("fixture-target");
        std::fs::create_dir(&folder).unwrap();
        std::fs::create_dir(&target).unwrap();
        std::fs::write(folder.join("a.webp"), b"held").unwrap();
        std::fs::write(target.join("a.webp"), b"target").unwrap();
        std::fs::write(target.join("b.webp"), b"target").unwrap();
        let FolderHold::Held(held) = hold(&folder).unwrap() else {
            panic!("a folder is held");
        };

        std::fs::rename(&folder, &moved).unwrap();
        std::os::unix::fs::symlink(&target, &folder).unwrap();

        let name = std::ffi::OsStr::new;
        assert_eq!(held.kind_of(name("a.webp")).unwrap(), EntryKind::File);
        assert_eq!(
            held.kind_of(name("b.webp")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        held.remove_file(name("a.webp")).unwrap();
        assert_eq!(
            held.remove_file(name("b.webp")).unwrap_err().kind(),
            io::ErrorKind::NotFound
        );
        assert!(!moved.join("a.webp").exists());
        assert_eq!(std::fs::read(target.join("a.webp")).unwrap(), b"target");
        assert_eq!(std::fs::read(target.join("b.webp")).unwrap(), b"target");
        assert!(matches!(hold(&folder), Ok(FolderHold::Link)));
    }

    /// Only a link and a non-folder are refused as such; a missing name is
    /// not found.
    #[test]
    fn a_refused_open_says_why() {
        let temp = tempfile::tempdir().expect("temp dir");
        let regular = temp.path().join("fixture-file");
        std::fs::write(&regular, b"x").unwrap();
        let link = temp.path().join("fixture-link");
        std::os::unix::fs::symlink(temp.path(), &link).unwrap();
        assert!(matches!(open(&link), Ok(FolderOpen::Link)));
        assert!(matches!(open(&regular), Ok(FolderOpen::NotAFolder)));
        assert!(matches!(
            open(&temp.path().join("fixture-missing")),
            Err(error) if error.kind() == io::ErrorKind::NotFound
        ));
        // Under a file, a name is neither: the path itself is broken.
        assert!(open(&regular.join("below")).is_err());
    }
}
