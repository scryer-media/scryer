//! A root served from an SMB share, through the `smb-share` crate.
//!
//! The share is reached over one connection the backend owns. The crate
//! under it has no timeout and never redials, so both live here: every call
//! is raced against a timer, and a lost connection is replaced by the next
//! call, no sooner than a growing delay after each failure.
//!
//! What a share does differently from a local disk:
//!
//! - **Links.** Any reparse point reads as a link. None is followed and none
//!   is made: a call that would follow one is refused.
//! - **Exclusive rename.** The protocol's own no-replace rename, for files
//!   and folders, so a claimed rename reserves nothing.
//! - **Writing.** A new file is written under a temporary name beside its
//!   own and takes its name when it is synced, or when its handle is
//!   dropped. A name is therefore claimed when the file is complete, never
//!   before; a name taken in between fails the write and keeps what took it.
//! - **Removal.** Refused: nothing on a share is deleted through here.
//! - **Listings** carry kind, size and time, so nothing is asked per entry.

mod driver;
mod failure;
mod file;

use std::ffi::OsString;
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, SystemTime};

use smb_share::{NamePolicy, ShareError, ShareName, SharePath};

pub use self::driver::Connect;
pub(crate) use self::driver::Link;
pub use self::failure::{ShareFailure, ShareUnsupported, UnusablePath};
use self::failure::{failed, unsupported};
use super::backend::{
    ClaimedRenameFailed, DirEntries, DiskBackend, Extra, FolderHold, FolderOpen, HeldFolder,
    Listing, RawEntry, RawStat, RawVisit, Refused, SyncOutcome, WriteFailure,
};
use super::{Access, DiskFile, EntryKind, FileIdentity, Open, OpenMode, OwnerOnly, Replace};

/// How long one call to a share may take, and how a lost connection is
/// replaced.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ShareTimings {
    /// The longest one request and its reply may take. Far above a healthy
    /// share's answer; a transfer is many requests, each given this long.
    pub call: Duration,
    /// The longest dialling, signing in and opening the share may take.
    pub connect: Duration,
    /// The wait after the first failed connection; doubled by each further
    /// failure, up to `backoff_most`.
    pub backoff_first: Duration,
    pub backoff_most: Duration,
}

impl Default for ShareTimings {
    fn default() -> Self {
        Self {
            call: Duration::from_secs(120),
            connect: Duration::from_secs(60),
            backoff_first: Duration::from_secs(1),
            backoff_most: Duration::from_secs(60),
        }
    }
}

/// The disk seam over one share, for the paths under `root`.
pub(crate) struct ShareBackend {
    root: PathBuf,
    link: Arc<Link>,
}

impl ShareBackend {
    pub(crate) fn new(root: PathBuf, connect: Arc<dyn Connect>, timings: ShareTimings) -> Self {
        Self {
            root,
            link: Arc::new(Link::new(connect, timings)),
        }
    }

    #[cfg(test)]
    pub(crate) fn over(root: PathBuf, link: Link) -> Self {
        Self {
            root,
            link: Arc::new(link),
        }
    }

    /// `path` as the share names it: its components below the root, each a
    /// name a share can hold.
    fn share_path(&self, path: &Path) -> io::Result<SharePath> {
        let below = path
            .strip_prefix(&self.root)
            .map_err(|_| failed(ShareFailure::Path(UnusablePath::OutsideRoot)))?;
        let mut at = SharePath::root();
        for component in below.components() {
            let Component::Normal(name) = component else {
                return Err(failed(ShareFailure::Path(UnusablePath::NotPlain)));
            };
            let name = name
                .to_str()
                .ok_or_else(|| failed(ShareFailure::Path(UnusablePath::NotUnicode)))?;
            let name = ShareName::new(name, NamePolicy::Refuse)
                .map_err(|refused| failed(ShareFailure::Share(ShareError::NameInvalid(refused))))?;
            at = at.join(&name);
        }
        Ok(at)
    }

    /// What is at `path`, a link read as itself. The root has no entry of
    /// its own, so it is a folder once the share answers for it.
    fn entry(&self, path: &Path) -> io::Result<RawStat> {
        let at = self.share_path(path)?;
        if at.components().is_empty() {
            self.link
                .read(move |share| async move { share.free_space().await })?;
            return Ok(folder_stat());
        }
        let entry = self.link.read(move |share| {
            let at = at.clone();
            async move { share.stat(&at).await }
        })?;
        Ok(stat_of(&entry))
    }

    fn entries(&self, path: &Path) -> io::Result<Entries> {
        let at = self.share_path(path)?;
        let listing = self.link.read(move |share| {
            let at = at.clone();
            async move { share.list(&at).await }
        })?;
        Ok(Entries {
            link: Arc::clone(&self.link),
            listing: Some(Arc::new(tokio::sync::Mutex::new(listing))),
            batch: Vec::new().into_iter(),
        })
    }

    /// [`Self::entry`], for a call that opens a folder without following a
    /// link at its name.
    fn unfollowed_folder(&self, path: &Path) -> io::Result<Option<EntryKind>> {
        Ok(match self.entry(path)?.kind {
            EntryKind::Directory => None,
            other => Some(other),
        })
    }
}

/// The folder a share's root is: it has no size, time or number to report.
fn folder_stat() -> RawStat {
    RawStat {
        kind: EntryKind::Directory,
        len: 0,
        modified: None,
        identity: None,
        links: None,
        extra: Extra {
            unnumbered: true,
            ..Extra::default()
        },
    }
}

pub(crate) fn stat_of(entry: &smb_share::Entry) -> RawStat {
    RawStat {
        kind: match entry.kind {
            smb_share::EntryKind::File => EntryKind::File,
            smb_share::EntryKind::Dir => EntryKind::Directory,
            smb_share::EntryKind::Link => EntryKind::Symlink,
        },
        len: entry.size,
        modified: Some(entry.modified),
        identity: entry
            .identity
            .and_then(|identity| FileIdentity::from_raw(identity.volume, identity.file)),
        // A share does not say how many names a file has.
        links: None,
        extra: Extra {
            device: entry.identity.map(|identity| identity.volume),
            inode: entry.identity.map(|identity| identity.file),
            unnumbered: entry.identity.is_none(),
            ..Extra::default()
        },
    }
}

/// A folder's entries, fetched one server reply at a time as it is driven.
struct Entries {
    link: Arc<Link>,
    /// `None` once the listing has ended or failed for good.
    listing: Option<Arc<tokio::sync::Mutex<smb_share::Listing>>>,
    batch: std::vec::IntoIter<smb_share::Entry>,
}

impl Iterator for Entries {
    type Item = io::Result<smb_share::Entry>;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(entry) = self.batch.next() {
                return Some(Ok(entry));
            }
            let listing = Arc::clone(self.listing.as_ref()?);
            let next = self
                .link
                .wait(async move { listing.lock().await.next_batch().await });
            match next {
                Ok(Some(batch)) => self.batch = batch.into_iter(),
                Ok(None) => self.listing = None,
                // One name the share cannot be asked about again; the
                // listing goes on after it.
                Err(error)
                    if matches!(
                        ShareFailure::of(&error),
                        Some(ShareFailure::Share(ShareError::NameInvalid(_)))
                    ) =>
                {
                    return Some(Err(error));
                }
                Err(error) => {
                    self.listing = None;
                    return Some(Err(error));
                }
            }
        }
    }
}

struct Visit(smb_share::Entry);

impl RawVisit for Visit {
    fn name(&self) -> OsString {
        OsString::from(self.0.name.as_str())
    }
    fn kind(&self) -> io::Result<EntryKind> {
        Ok(stat_of(&self.0).kind)
    }
    fn len(&self) -> io::Result<u64> {
        Ok(self.0.size)
    }
}

/// A folder named by its path: a share gives no handle that would keep
/// naming it once something else takes its name.
struct Held {
    backend: ShareBackend,
    folder: PathBuf,
}

impl HeldFolder for Held {
    fn kind_of(&self, name: &std::ffi::OsStr) -> io::Result<EntryKind> {
        self.backend
            .entry(&self.folder.join(name))
            .map(|stat| stat.kind)
    }
    fn remove_file(&self, _name: &std::ffi::OsStr) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::Removal))
    }
}

impl DiskBackend for ShareBackend {
    fn stat(&self, path: &Path) -> io::Result<RawStat> {
        let stat = self.entry(path)?;
        match stat.kind {
            EntryKind::Symlink => Err(unsupported(ShareUnsupported::FollowingLinks)),
            EntryKind::File | EntryKind::Directory | EntryKind::Other => Ok(stat),
        }
    }

    fn lstat(&self, path: &Path) -> io::Result<RawStat> {
        self.entry(path)
    }

    fn list(&self, path: &Path) -> io::Result<Listing> {
        Ok(Box::new(self.entries(path)?.map(|entry| {
            entry.map(|entry| {
                let stat = stat_of(&entry);
                RawEntry {
                    name: OsString::from(entry.name.as_str()),
                    kind: Some(stat.kind),
                    stat: Some(stat),
                }
            })
        })))
    }

    fn open_dir(&self, path: &Path) -> io::Result<DirEntries> {
        Ok(Box::new(self.entries(path)?.map(|entry| {
            entry.map(|entry| Box::new(Visit(entry)) as Box<dyn RawVisit>)
        })))
    }

    fn open_dir_unfollowed(&self, path: &Path) -> io::Result<FolderOpen> {
        Ok(match self.unfollowed_folder(path)? {
            None => FolderOpen::Opened(self.open_dir(path)?),
            Some(EntryKind::Symlink) => FolderOpen::Link,
            Some(_) => FolderOpen::NotAFolder,
        })
    }

    fn hold_dir_unfollowed(&self, path: &Path) -> io::Result<FolderHold> {
        Ok(match self.unfollowed_folder(path)? {
            None => FolderHold::Held(Box::new(Held {
                backend: Self {
                    root: self.root.clone(),
                    link: Arc::clone(&self.link),
                },
                folder: path.to_path_buf(),
            })),
            Some(EntryKind::Symlink) => FolderHold::Link,
            Some(_) => FolderHold::NotAFolder,
        })
    }

    fn has_entries(&self, path: &Path) -> io::Result<bool> {
        self.entries(path)?
            .next()
            .transpose()
            .map(|first| first.is_some())
    }

    /// No link is followed, so the path that exists is its own real path.
    fn canonicalize(&self, path: &Path) -> io::Result<PathBuf> {
        self.entry(path)?;
        Ok(path.to_path_buf())
    }

    fn read_link(&self, _path: &Path) -> io::Result<PathBuf> {
        Err(unsupported(ShareUnsupported::FollowingLinks))
    }

    fn remove_file(&self, _path: &Path) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::Removal))
    }

    fn remove_dir(&self, _path: &Path) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::Removal))
    }

    fn remove_tree(&self, _path: &Path) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::Removal))
    }

    /// A file replaces a file in one step on the server. A folder has no
    /// such step, so it moves only to a name nothing holds.
    fn rename(&self, source: &Path, dest: &Path) -> io::Result<()> {
        let (from, to) = (self.share_path(source)?, self.share_path(dest)?);
        let replaced = self.link.change({
            let (from, to) = (from.clone(), to.clone());
            move |share| async move { share.rename_replace(&from, &to).await }
        });
        match replaced {
            Err(error)
                if error.kind() == io::ErrorKind::IsADirectory
                    && self.entry(source)?.kind == EntryKind::Directory =>
            {
                self.link
                    .change(move |share| async move { share.rename_no_replace(&from, &to).await })
            }
            other => other,
        }
    }

    fn rename_no_replace(&self, source: &Path, dest: &Path) -> io::Result<()> {
        let (from, to) = (self.share_path(source)?, self.share_path(dest)?);
        self.link
            .change(move |share| async move { share.rename_no_replace(&from, &to).await })
    }

    /// The protocol's no-replace rename already refuses a destination that
    /// appeared, so nothing is reserved and nothing can be left behind.
    fn rename_claimed(&self, source: &Path, dest: &Path) -> Result<(), ClaimedRenameFailed> {
        self.rename_no_replace(source, dest)
            .map_err(ClaimedRenameFailed::from)
    }

    fn hard_link(&self, source: &Path, dest: &Path) -> io::Result<()> {
        let (from, to) = (self.share_path(source)?, self.share_path(dest)?);
        self.link
            .change(move |share| async move { share.hard_link(&from, &to).await })
    }

    fn symlink(&self, _target: &Path, _at: &Path) -> io::Result<()> {
        Err(unsupported(ShareUnsupported::MakingLinks))
    }

    fn create_dir_all(&self, path: &Path, _access: Access) -> io::Result<()> {
        let at = self.share_path(path)?;
        self.link
            .change(move |share| async move { share.create_dir_all(&at).await })
    }

    fn create_dir(&self, path: &Path, _access: Access) -> io::Result<()> {
        let at = self.share_path(path)?;
        self.link
            .change(move |share| async move { share.create_dir(&at).await })
    }

    fn write_new(
        &self,
        path: &Path,
        bytes: &[u8],
        _access: Access,
    ) -> Result<SyncOutcome, WriteFailure> {
        let at = self.share_path(path).map_err(WriteFailure::not_created)?;
        let bytes = bytes.to_vec();
        self.link
            .change(move |share| async move { share.write_small(&at, &bytes).await })
            .map(|()| SyncOutcome::Durable)
            .map_err(|error| match ShareFailure::of(&error) {
                // Refused before anything was made.
                Some(ShareFailure::Share(
                    ShareError::AlreadyExists
                    | ShareError::NotFound
                    | ShareError::NotADirectory
                    | ShareError::AccessDenied
                    | ShareError::NameInvalid(_),
                )) => WriteFailure::not_created(error),
                _ => WriteFailure::created(error),
            })
    }

    /// A share has no sync by name; what its own writers flushed is durable
    /// already.
    fn sync_file(&self, _path: &Path) -> io::Result<SyncOutcome> {
        Ok(SyncOutcome::Unconfirmed)
    }

    fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        self.open(path, Open::read())?.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn open(&self, path: &Path, open: Open) -> io::Result<DiskFile> {
        let at = self.share_path(path)?;
        match open.mode {
            OpenMode::Read => {
                let stat = self.entry(path)?;
                match stat.kind {
                    EntryKind::File => {}
                    EntryKind::Symlink if open.follow_links => {
                        return Err(unsupported(ShareUnsupported::FollowingLinks));
                    }
                    EntryKind::Symlink => return Err(Refused::Link.into()),
                    EntryKind::Directory | EntryKind::Other => {
                        return Err(Refused::NotAFile.into());
                    }
                }
                file::reading(&self.link, at, stat)
            }
            OpenMode::CreateNew | OpenMode::Create if open.read_back => {
                Err(unsupported(ShareUnsupported::ReadingWhatIsBeingWritten))
            }
            OpenMode::CreateNew => file::writing(&self.link, at, Replace::Never),
            OpenMode::Create => file::writing(&self.link, at, Replace::Allowed),
            OpenMode::WriteExisting | OpenMode::CreateOrKeep | OpenMode::Append => {
                Err(unsupported(ShareUnsupported::WritingInPlace))
            }
        }
    }

    fn read_from(&self, mut file: DiskFile) -> io::Result<Vec<u8>> {
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        Ok(bytes)
    }

    fn write(
        &self,
        path: &Path,
        bytes: &[u8],
        replace: Replace,
        _access: Access,
    ) -> io::Result<()> {
        let at = self.share_path(path)?;
        let bytes = bytes.to_vec();
        self.link.change(move |share| async move {
            match replace {
                Replace::Never => share.write_small(&at, &bytes).await,
                Replace::Allowed => share.write_small_replacing(&at, &bytes).await,
            }
        })
    }

    fn sync_handle(&self, file: &DiskFile) -> io::Result<SyncOutcome> {
        file.sync()
    }

    fn sync_dir(&self, _path: &Path) -> io::Result<SyncOutcome> {
        Ok(SyncOutcome::Unconfirmed)
    }

    /// Access on a share is the server's own; there is no owner to narrow to.
    fn restrict_to_owner(&self, _path: &Path, _what: OwnerOnly) -> io::Result<()> {
        Ok(())
    }

    fn restrict_handle_to_owner(&self, _file: &DiskFile, _what: OwnerOnly) -> io::Result<()> {
        Ok(())
    }

    fn set_modified(&self, path: &Path, at: SystemTime) -> io::Result<()> {
        let path = self.share_path(path)?;
        self.link
            .change(move |share| async move { share.set_modified(&path, at).await })
    }
}
