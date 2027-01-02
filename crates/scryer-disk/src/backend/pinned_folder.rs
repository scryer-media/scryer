//! A folder reached one name at a time without following a link, and held.
//!
//! Unix: the walk starts at the filesystem root and opens each name relative
//! to the folder before it with `O_DIRECTORY | O_NOFOLLOW`, so a link at any
//! name is refused by the open itself and nothing swapped in behind the walk
//! changes what is held. One link is let through: one sitting directly in the
//! filesystem root, such as macOS's `/var`, whose own target is then walked
//! the same way.
//!
//! Windows: the folder's own handle is opened first, as itself and without
//! sharing its deletion, which keeps it and the folders above it from being
//! renamed on NTFS; then each name on the way is read without following it,
//! and the last must be the folder the handle holds.

use std::io;
use std::path::{Path, PathBuf};

use crate::reading::FileIdentity;

/// What the walk to a folder found.
pub(crate) enum Walked {
    Held(HeldPath),
    /// A link at this name on the way, or at the folder's own.
    Link(PathBuf),
    /// Something that is not a folder at this name.
    NotAFolder(PathBuf),
}

/// A folder held open, and how it was reached.
pub(crate) struct HeldPath {
    /// The path walked: the one asked for, past a link in the root.
    pub(crate) path: PathBuf,
    /// The folders walked through, outermost first and the held one last.
    /// `None` where the disk gives no usable number.
    pub(crate) folders: Vec<Option<FileIdentity>>,
    /// Held so the folder's number is not given to another one meanwhile.
    /// Only Linux also opens the folder through it.
    #[cfg_attr(not(any(target_os = "linux", target_os = "android")), allow(dead_code))]
    handle: std::fs::File,
}

impl HeldPath {
    /// A path that opens the held folder itself, whatever its name leads to
    /// by then: Linux's link to the descriptor. `None` elsewhere, or where
    /// `/proc` is not there to answer.
    #[cfg(any(target_os = "linux", target_os = "android"))]
    pub(crate) fn descriptor_path(&self) -> Option<PathBuf> {
        use std::os::fd::AsRawFd;
        use std::os::unix::fs::MetadataExt;
        let path = PathBuf::from(format!("/proc/self/fd/{}", self.handle.as_raw_fd()));
        let held = self.handle.metadata().ok()?;
        let through = std::fs::metadata(&path).ok()?;
        (through.dev() == held.dev() && through.ino() == held.ino()).then_some(path)
    }

    #[cfg(not(any(target_os = "linux", target_os = "android")))]
    pub(crate) fn descriptor_path(&self) -> Option<PathBuf> {
        None
    }
}

/// The most links in the filesystem root followed for one path.
#[cfg(unix)]
const MAX_ROOT_LINKS: usize = 8;

#[cfg(unix)]
pub(crate) fn walk(path: &Path) -> io::Result<Walked> {
    use std::ffi::OsString;
    use std::path::Component;

    let mut names: Vec<OsString> = Vec::new();
    for component in path.components() {
        match component {
            Component::RootDir => {}
            Component::Normal(name) => names.push(name.to_os_string()),
            _ => return Err(io::ErrorKind::InvalidInput.into()),
        }
    }
    if !path.is_absolute() || names.is_empty() {
        return Err(io::ErrorKind::InvalidInput.into());
    }

    let mut root_links = 0usize;
    'from_the_root: loop {
        let mut at = PathBuf::from("/");
        let mut folder = open_root()?;
        let mut folders = Vec::with_capacity(names.len());
        for (depth, name) in names.iter().enumerate() {
            at.push(name);
            match open_child(&folder, name)? {
                Child::Folder(child) => {
                    folders.push(identity(&child)?);
                    folder = child;
                }
                Child::NotAFolder => return Ok(Walked::NotAFolder(at)),
                Child::Link if depth == 0 && root_links < MAX_ROOT_LINKS => {
                    root_links += 1;
                    let Some(mut target) = names_from_root(&std::fs::read_link(&at)?) else {
                        return Ok(Walked::Link(at));
                    };
                    target.extend(names.drain(1..));
                    names = target;
                    continue 'from_the_root;
                }
                Child::Link => return Ok(Walked::Link(at)),
            }
        }
        return Ok(Walked::Held(HeldPath {
            path: at,
            folders,
            handle: folder,
        }));
    }
}

/// The names from the filesystem root to the target of a link that sits in
/// it. `None` for the root itself, or a target that climbs after a name,
/// which only following it could place.
#[cfg(unix)]
fn names_from_root(target: &Path) -> Option<Vec<std::ffi::OsString>> {
    use std::path::Component;
    let mut names = Vec::new();
    for component in target.components() {
        match component {
            Component::RootDir | Component::CurDir => {}
            // The root is its own parent.
            Component::ParentDir if names.is_empty() => {}
            Component::Normal(name) => names.push(name.to_os_string()),
            Component::ParentDir | Component::Prefix(_) => return None,
        }
    }
    (!names.is_empty()).then_some(names)
}

#[cfg(unix)]
enum Child {
    Folder(std::fs::File),
    Link,
    NotAFolder,
}

/// Linux opens each folder as a place only, which needs no permission to
/// list it.
#[cfg(any(target_os = "linux", target_os = "android"))]
const WALK_FLAGS: libc::c_int =
    libc::O_PATH | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;
#[cfg(all(unix, not(any(target_os = "linux", target_os = "android"))))]
const WALK_FLAGS: libc::c_int =
    libc::O_RDONLY | libc::O_DIRECTORY | libc::O_NOFOLLOW | libc::O_CLOEXEC;

#[cfg(unix)]
fn open_root() -> io::Result<std::fs::File> {
    use std::os::unix::fs::OpenOptionsExt;
    std::fs::OpenOptions::new()
        .read(true)
        .custom_flags(WALK_FLAGS)
        .open("/")
}

#[cfg(unix)]
fn open_child(folder: &std::fs::File, name: &std::ffi::OsStr) -> io::Result<Child> {
    use std::os::fd::{AsRawFd, FromRawFd};
    let name = super::unfollowed_dir::c_name(name)?;
    // SAFETY: the descriptor is open while `folder` is borrowed and the name
    // is a terminated string.
    let fd = unsafe { libc::openat(folder.as_raw_fd(), name.as_ptr(), WALK_FLAGS) };
    if fd >= 0 {
        // SAFETY: `openat` just returned this descriptor, owned by nothing
        // else.
        return Ok(Child::Folder(unsafe { std::fs::File::from_raw_fd(fd) }));
    }
    let error = io::Error::last_os_error();
    if !matches!(error.raw_os_error(), Some(libc::ELOOP | libc::ENOTDIR)) {
        return Err(error);
    }
    // Only a refused name is read, to tell a link from another kind.
    let mut stat = std::mem::MaybeUninit::<libc::stat>::uninit();
    // SAFETY: as above, and `stat` is written on success.
    let read = unsafe {
        libc::fstatat(
            folder.as_raw_fd(),
            name.as_ptr(),
            stat.as_mut_ptr(),
            libc::AT_SYMLINK_NOFOLLOW,
        )
    };
    if read != 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: `fstatat` succeeded, so `stat` is written.
    match unsafe { stat.assume_init() }.st_mode & libc::S_IFMT {
        libc::S_IFLNK => Ok(Child::Link),
        // A folder now: the name changed between the two reads.
        libc::S_IFDIR => Err(error),
        _ => Ok(Child::NotAFolder),
    }
}

#[cfg(unix)]
fn identity(folder: &std::fs::File) -> io::Result<Option<FileIdentity>> {
    use std::os::unix::fs::MetadataExt;
    let metadata = folder.metadata()?;
    Ok(FileIdentity::from_raw(metadata.dev(), metadata.ino()))
}

#[cfg(windows)]
pub(crate) fn walk(path: &Path) -> io::Result<Walked> {
    use super::{DiskBackend, SystemBackend};
    use crate::reading::EntryKind;
    use std::path::Component;

    let handle = match super::unfollowed_dir::hold_folder(path)? {
        Ok(handle) => handle,
        Err(super::unfollowed_dir::Refused::Link) => return Ok(Walked::Link(path.to_path_buf())),
        Err(super::unfollowed_dir::Refused::NotAFolder) => {
            return Ok(Walked::NotAFolder(path.to_path_buf()));
        }
    };
    let held = super::by_handle::ByHandle::of(&handle)?.identity();
    let mut at = PathBuf::new();
    let mut folders = Vec::new();
    for component in path.components() {
        at.push(component);
        if !matches!(component, Component::Normal(_)) {
            continue;
        }
        let stat = SystemBackend.lstat(&at)?;
        match stat.kind {
            EntryKind::Directory => folders.push(stat.identity),
            EntryKind::Symlink => return Ok(Walked::Link(at)),
            _ => return Ok(Walked::NotAFolder(at)),
        }
    }
    // The handle was opened by the whole path, so a link on the way that was
    // swapped for a folder since would have led it elsewhere.
    if let (Some(held), Some(Some(walked))) = (held, folders.last())
        && held != *walked
    {
        return Ok(Walked::Link(at));
    }
    Ok(Walked::Held(HeldPath {
        path: at,
        folders,
        handle,
    }))
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn walk(path: &Path) -> io::Result<Walked> {
    let _ = path;
    Err(io::ErrorKind::Unsupported.into())
}
