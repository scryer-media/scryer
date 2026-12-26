//! Links as a library holds them: reading one as a link, resolving it,
//! removing one without following it, moving a folder onto a free name,
//! clearing a folder Scryer filled with links, and judging whether a link
//! that leads nowhere points at a target that is gone or one that is only
//! out of reach.
//!
//! Callers state what they want and get a typed answer. Which platform call
//! answers, and how its errors read, stays here.

use std::collections::HashMap;
use std::io;
use std::ops::ControlFlow;
use std::path::{Component, Path, PathBuf};

use super::{
    Disk, DiskError, DiskVerb, EntryKind, FolderVisit, Leftover, Parents, PathReading, Remove,
    reason,
};

/// What is at a name, read as a link and never followed.
#[derive(Debug)]
pub enum LinkRead {
    /// A link, with its own target as written.
    Link(PathBuf),
    /// Something is at the name and it is not a link.
    NotALink,
    /// Nothing is at the name, or a folder above it is missing.
    Missing,
    /// The name could not be read.
    Unreachable(DiskError),
}

/// A link and what it leads to, from [`Disk::resolve_link_blocking`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ResolvedLink {
    /// The link's own target, as written.
    pub raw: PathBuf,
    /// The target as written, read against the link's own resolved folder
    /// without touching the disk: where the link says it points.
    pub spelled: PathBuf,
    /// What the link resolves to, every link on the way followed.
    pub resolved: PathBuf,
    /// The kind of what it resolves to.
    pub kind: EntryKind,
    /// Whether `spelled` resolves to `resolved` too, so paths under the
    /// spelling reach the same entries without passing another link.
    pub spelling_resolves_alike: bool,
}

/// How [`Disk::resolve_link_blocking`] ended.
#[derive(Debug)]
pub enum LinkResolution {
    Resolved(ResolvedLink),
    /// Something is at the name and it is not a link.
    NotALink,
    /// Nothing is at the name.
    Missing,
    /// A link whose target, as written in `raw`, is not there.
    LeadsNowhere {
        raw: PathBuf,
    },
    /// The link or what it leads to could not be read.
    Unreachable(DiskError),
}

/// How [`Disk::remove_link_blocking`] ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkRemoval {
    Removed,
    AlreadyAbsent,
    /// Something is at the name and it is not a link: kept.
    NotALink,
}

/// How [`Disk::remove_links_and_empty_folders_blocking`] ended.
#[derive(Debug, PartialEq, Eq)]
pub enum BuiltFolderRemoval {
    /// The folder, its links and its folders are gone.
    Removed,
    /// Nothing was at the folder's name.
    AlreadyAbsent,
    /// What is still there: entries of any other kind, entries that could
    /// not be read or removed, and every folder holding one.
    Kept { kept: Vec<PathBuf> },
}

/// The volume a path was seen on, as the disk service reads it: opaque to
/// callers, kept with a record as text and compared only here. Taken from
/// the device a path's own reading names, or on Windows the volume serial,
/// so it works where a filesystem numbers no files.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct VolumeToken(String);

impl VolumeToken {
    /// A token read back from where a caller kept it.
    pub fn from_stored(stored: impl Into<String>) -> Self {
        Self(stored.into())
    }

    /// The text to keep.
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// The token of a followed stat the caller made itself, the same one
    /// [`Disk::follow_with_volume_blocking`] reads for that file. `None` on
    /// Windows, whose volume serial std does not give.
    pub fn of_metadata(metadata: &std::fs::Metadata) -> Option<Self> {
        Self::of(&super::backend::RawStat::of(metadata).extra)
    }

    pub(crate) fn of(extra: &super::backend::Extra) -> Option<Self> {
        if let Some(serial) = extra.serial {
            return Some(Self(format!("w:{serial:x}")));
        }
        extra.device.map(|device| Self(format!("u:{device:x}")))
    }
}

/// What a path missing through its links is, from
/// [`Disk::judge_missing_path`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MissingPath {
    /// Nothing is there and no link above it leads nowhere: plainly gone.
    Gone,
    /// The link it is, or a linked folder above it, leads to a target that
    /// is gone from a folder still there on the volume it was seen on.
    TargetGone,
    /// The target may only be out of reach: its nearest folder that is there
    /// is on another volume than the one it was seen on, or empty mount
    /// points, unread paths or links on the way leave it open.
    Unavailable,
}

/// What one stale-records pass learned about paths, kept for the pass so
/// links into one tree read each folder once.
#[derive(Debug, Default)]
pub struct MissingPathPass {
    /// Folders above a dead link's target, followed: what each is.
    followed: HashMap<PathBuf, Ancestor>,
    /// Folders above tracked paths, links not followed.
    unfollowed: HashMap<PathBuf, PathReading>,
    /// Folders resolved through every link: where a link in one leads, or
    /// where a linked folder leads. `None` when it could not be resolved.
    physical: HashMap<PathBuf, Option<PathBuf>>,
}

/// A folder above a dead link's target.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Ancestor {
    /// Nothing at this path; the next folder up decides.
    Missing,
    /// A folder, on this volume when the platform names one.
    Folder(Option<VolumeToken>),
    /// A link that leads nowhere, something not a folder, or a path that
    /// could not be read.
    Unsure,
}

/// `raw` read against `folder` without touching the disk.
pub(crate) fn lexical_target(folder: &Path, raw: &Path) -> PathBuf {
    let joined = if raw.is_absolute() {
        raw.to_path_buf()
    } else {
        folder.join(raw)
    };
    let mut resolved = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::ParentDir => {
                resolved.pop();
            }
            Component::CurDir => {}
            other => resolved.push(other.as_os_str()),
        }
    }
    resolved
}

/// Whether a failed link read says the name holds something that is not a
/// link: `EINVAL` on Unix, `ERROR_NOT_A_REPARSE_POINT` on Windows.
fn is_not_a_link(error: &io::Error) -> bool {
    #[cfg(windows)]
    {
        const ERROR_NOT_A_REPARSE_POINT: i32 = 4390;
        error.raw_os_error() == Some(ERROR_NOT_A_REPARSE_POINT)
    }
    #[cfg(not(windows))]
    {
        error.kind() == io::ErrorKind::InvalidInput
    }
}

impl Disk {
    /// Whether a listing of `dir` can show a link as a plain file, as an SMB
    /// share mounted on macOS does. A caller reading such a listing reads a
    /// listed file without following it before passing it over as a file.
    /// Learned once per library root; outside one, asked each time.
    pub fn listings_hide_links_blocking(&self, dir: &Path) -> bool {
        self.listings_hide_links(dir)
    }

    /// [`Self::listings_hide_links_blocking`] off the runtime, bounded by the
    /// root's timeout. A question that does not answer in time reads as no.
    pub async fn listings_hide_links_at(&self, dir: impl Into<PathBuf>) -> bool {
        self.probe_with(dir.into(), Self::listings_hide_links_blocking, |_| false)
            .await
    }

    /// What is at `path`, read as a link and never followed. One probe.
    pub fn read_link_at_blocking(&self, path: &Path) -> LinkRead {
        let target = self.call("read_link", || self.backend(path).read_link(path));
        match self.unless_unmounted(path, target) {
            Ok(raw) => LinkRead::Link(raw),
            Err(error) if is_not_a_link(&error) => LinkRead::NotALink,
            Err(error) => {
                let error = DiskError::new(DiskVerb::Resolve, path, error);
                if error.reason() == reason::DISK_PATH_MISSING {
                    LinkRead::Missing
                } else {
                    LinkRead::Unreachable(error)
                }
            }
        }
    }

    /// [`Self::read_link_at_blocking`] off the runtime, bounded by the
    /// root's timeout.
    pub async fn read_link_at(&self, path: impl Into<PathBuf>) -> LinkRead {
        let path = path.into();
        let timeout = self.traits(&path).probe_timeout;
        let read = self
            .run(DiskVerb::Resolve, path, timeout, |disk, path| {
                Ok(disk.read_link_at_blocking(path))
            })
            .await;
        read.unwrap_or_else(LinkRead::Unreachable)
    }

    /// The link at `link`: its target as written, where that spelling points
    /// read against the link's own resolved folder, what it resolves to and
    /// whether the spelling resolves alike.
    ///
    /// Probes: one link read; for a relative target one resolve of the
    /// link's folder; one resolve of the link and one read of what it
    /// resolves to; one resolve of the spelling unless it already names
    /// what the link resolves to.
    pub fn resolve_link_blocking(&self, link: &Path) -> LinkResolution {
        let raw = match self.read_link_at_blocking(link) {
            LinkRead::Link(raw) => raw,
            LinkRead::NotALink => return LinkResolution::NotALink,
            LinkRead::Missing => return LinkResolution::Missing,
            LinkRead::Unreachable(error) => return LinkResolution::Unreachable(error),
        };
        let folder = link.parent().unwrap_or(Path::new(""));
        let spelled = if raw.is_absolute() {
            lexical_target(folder, &raw)
        } else {
            match self.canonicalize_blocking(folder) {
                Ok(folder) => lexical_target(&folder, &raw),
                Err(error) => return LinkResolution::Unreachable(error),
            }
        };
        let resolved = match self.canonicalize_blocking(link) {
            Ok(resolved) => resolved,
            Err(error) if error.reason() == reason::DISK_PATH_MISSING => {
                return LinkResolution::LeadsNowhere { raw };
            }
            Err(error) => return LinkResolution::Unreachable(error),
        };
        let kind = match self.follow_blocking(&resolved) {
            PathReading::Known { kind, .. } => kind,
            PathReading::Missing { .. } => return LinkResolution::LeadsNowhere { raw },
            _ => {
                return LinkResolution::Unreachable(DiskError::new(
                    DiskVerb::Resolve,
                    &resolved,
                    io::Error::other("what the link resolves to could not be read"),
                ));
            }
        };
        let spelling_resolves_alike = spelled == resolved
            || self
                .canonicalize_blocking(&spelled)
                .is_ok_and(|canonical| canonical == resolved);
        LinkResolution::Resolved(ResolvedLink {
            raw,
            spelled,
            resolved,
            kind,
            spelling_resolves_alike,
        })
    }

    /// [`Self::resolve_link_blocking`] off the runtime, bounded by the
    /// root's timeout.
    pub async fn resolve_link(&self, link: impl Into<PathBuf>) -> LinkResolution {
        let link = link.into();
        let timeout = self.traits(&link).probe_timeout;
        let resolution = self
            .run(DiskVerb::Resolve, link, timeout, |disk, link| {
                Ok(disk.resolve_link_blocking(link))
            })
            .await;
        resolution.unwrap_or_else(LinkResolution::Unreachable)
    }

    /// Remove the link at `path`, whether it links a file or a folder, and
    /// on Windows a junction too, never following it. Anything at the name
    /// that is not a link is kept. Probes: one read of the name and one
    /// removal; on Windows a folder link takes a second removal.
    pub fn remove_link_blocking(&self, path: &Path) -> Result<LinkRemoval, DiskError> {
        match self.uncached_blocking(path) {
            PathReading::Missing { .. } => return Ok(LinkRemoval::AlreadyAbsent),
            PathReading::Known {
                kind: EntryKind::Symlink,
                ..
            } => {}
            PathReading::Known { .. } => return Ok(LinkRemoval::NotALink),
            _ => {
                return Err(DiskError::new(
                    DiskVerb::Remove,
                    path,
                    io::Error::other("the link could not be read"),
                ));
            }
        }
        let removed = match self.remove_blocking(path, Remove::File) {
            // A folder link or junction is removed as a folder there.
            Err(error) if cfg!(windows) => self
                .remove_blocking(path, Remove::EmptyDir)
                .map_err(|_| error),
            other => other,
        }?;
        Ok(match removed {
            super::Removal::Removed => LinkRemoval::Removed,
            super::Removal::AlreadyAbsent => LinkRemoval::AlreadyAbsent,
        })
    }

    /// Move the folder `source` onto the free name `dest` by rename, never
    /// replacing anything at `dest`. Where the filesystem has no exclusive
    /// rename, as on many network shares, a rename that reserves the name
    /// with a file cannot take a folder; there `dest` is reserved with an
    /// empty folder, which a rename replaces whole, on Unix. A failure says
    /// in [`DiskError::left`] when that empty folder could not be removed
    /// again.
    ///
    /// Probes: one rename. On its failure, one read of each name, one folder
    /// creation and one rename, and one removal if that rename fails.
    pub fn move_folder_to_free_name_blocking(
        &self,
        source: &Path,
        dest: &Path,
    ) -> Result<(), DiskError> {
        self.judge_write(dest.parent(), DiskVerb::Move, dest)?;
        super::already_judged(|| self.move_folder_to_free_name_judged(source, dest))
    }

    fn move_folder_to_free_name_judged(&self, source: &Path, dest: &Path) -> Result<(), DiskError> {
        let error = match self.move_exclusive_blocking(source, dest) {
            Ok(_) => return Ok(()),
            Err(error) => error,
        };
        if !cfg!(unix)
            || error.left().is_some()
            || self.uncached_blocking(dest).exists() != Some(false)
            || !self.uncached_blocking(source).is(EntryKind::Directory)
            || self.create_dir_blocking(dest, Parents::MustExist).is_err()
        {
            return Err(error);
        }
        match self.move_replacing_blocking(source, dest) {
            Ok(_) => Ok(()),
            Err(_) => {
                // Removed only while it is still the empty folder made above.
                let left = self
                    .remove_blocking(dest, Remove::EmptyDir)
                    .is_err()
                    .then(|| Leftover::AtReservedName { at: dest.into() });
                Err(error.leaving(left))
            }
        }
    }

    /// Remove the folder `dir`, which Scryer filled, by its links and its
    /// folders only, never following a link. An entry of any other kind is
    /// kept, and so is every folder that holds one.
    ///
    /// Probes: one open per folder; one read per entry where the listing
    /// does not give its kind; per link one read and one removal; one
    /// removal per folder.
    pub fn remove_links_and_empty_folders_blocking(&self, dir: &Path) -> BuiltFolderRemoval {
        let mut kept = Vec::new();
        match self.clear_built_folder(dir, &mut kept) {
            None => BuiltFolderRemoval::AlreadyAbsent,
            Some(()) if kept.is_empty() => BuiltFolderRemoval::Removed,
            Some(()) => BuiltFolderRemoval::Kept { kept },
        }
    }

    /// Whether the folder `dir` holds nothing but links and folders that do,
    /// all the way down, never following a link: the only shape a folder of
    /// links Scryer fills can have. `false` when anything else is there, when
    /// any folder cannot be listed or an entry's kind cannot be read, and
    /// when nothing is at `dir`. Nothing is changed.
    ///
    /// Probes: one open per folder; one read per entry where the listing
    /// does not give its kind.
    pub fn holds_only_links_and_folders_blocking(&self, dir: &Path) -> bool {
        let mut pending = vec![dir.to_path_buf()];
        while let Some(folder) = pending.pop() {
            let mut clean = true;
            let visit = self.visit_folder_unfollowed_blocking(&folder, |entry| {
                match entry.map(|visited| {
                    let kind = visited.kind().ok();
                    (visited.into_path(), kind)
                }) {
                    Ok((_, Some(EntryKind::Symlink))) => {}
                    Ok((path, Some(EntryKind::Directory))) => pending.push(path),
                    _ => clean = false,
                }
                if clean {
                    ControlFlow::Continue(())
                } else {
                    ControlFlow::Break(())
                }
            });
            if !clean || !matches!(visit, FolderVisit::Listed) {
                return false;
            }
        }
        true
    }

    /// `None` when nothing is at `dir`.
    fn clear_built_folder(&self, dir: &Path, kept: &mut Vec<PathBuf>) -> Option<()> {
        let mut entries = Vec::new();
        let mut unreadable = false;
        let visit = self.visit_folder_unfollowed_blocking(dir, |entry| {
            match entry {
                Ok(visited) => {
                    let kind = visited.kind().ok();
                    entries.push((visited.into_path(), kind));
                }
                Err(_) => unreadable = true,
            }
            ControlFlow::Continue(())
        });
        match visit {
            FolderVisit::Listed => {}
            FolderVisit::NotFound => return None,
            _ => {
                kept.push(dir.to_path_buf());
                return Some(());
            }
        }
        let before = kept.len();
        for (path, kind) in entries {
            match kind {
                Some(EntryKind::Symlink) => {
                    if !matches!(
                        self.remove_link_blocking(&path),
                        Ok(LinkRemoval::Removed | LinkRemoval::AlreadyAbsent)
                    ) {
                        kept.push(path);
                    }
                }
                Some(EntryKind::Directory) => {
                    self.clear_built_folder(&path, kept);
                }
                _ => kept.push(path),
            }
        }
        if unreadable || kept.len() > before || self.remove_blocking(dir, Remove::EmptyDir).is_err()
        {
            kept.push(dir.to_path_buf());
        }
        Some(())
    }

    /// What `path` resolves to through any links, with the volume it was
    /// read on when the reading names one: the same one probe as
    /// [`Self::follow_blocking`].
    pub fn follow_with_volume_blocking(&self, path: &Path) -> (PathReading, Option<VolumeToken>) {
        #[cfg(any(test, feature = "test-support"))]
        super::test_support::count_followed(self, path);
        let result = self.call("stat", || self.backend(path).stat(path));
        let result = self.unless_unmounted(path, result);
        let volume = result
            .as_ref()
            .ok()
            .and_then(|stat| VolumeToken::of(&stat.extra));
        (
            PathReading::from_result(&result, self.inner.clock.now()),
            volume,
        )
    }

    /// [`Self::follow_with_volume_blocking`] off the runtime, bounded as
    /// [`Self::follow`] is.
    pub async fn follow_with_volume(
        &self,
        path: impl Into<PathBuf>,
    ) -> (PathReading, Option<VolumeToken>) {
        self.probe_with(path.into(), Self::follow_with_volume_blocking, |reading| {
            (reading, None)
        })
        .await
    }

    /// What `path`, which reads missing through its links, is: plainly
    /// gone, a link to a target that is gone, or possibly out of reach.
    ///
    /// The path's own link is read. A link that leads nowhere is judged by
    /// its target; a missing name by the folders above it, below `anchor`:
    /// the nearest one there decides when it is a link that leads nowhere,
    /// whose target, with the rest of the path below it, is judged the same
    /// way. Without such a link the path is plainly gone.
    ///
    /// A target is gone only when its nearest folder that is there is on
    /// `seen_on`, the volume the path was last seen alive on. An unmounted
    /// volume leaves its mount point, a folder on another volume, so it reads
    /// as out of reach; so does a target never seen alive (`seen_on` is
    /// `None`), a link that leads nowhere on the way, or anything unread.
    ///
    /// A linked folder above the path that leads somewhere is judged the
    /// same way, by where it leads: the path below it is gone only when the
    /// nearest folder there is on `seen_on`, so a folder linked to the empty
    /// mount point of an unmounted volume keeps its records.
    ///
    /// Probes, each kept for the pass: one link read of `path`, and for a
    /// relative target one resolve of its folder; one read, links not
    /// followed, per folder above it below `anchor` until one is there; for
    /// a linked folder there one followed read, then one resolve when it
    /// leads somewhere or one link read (and for a relative target one
    /// resolve of its folder) when it leads nowhere; one followed read per
    /// folder above the target until one is there, and one more for a link
    /// there.
    pub async fn judge_missing_path(
        &self,
        path: &Path,
        anchor: &Path,
        seen_on: Option<&VolumeToken>,
        pass: &mut MissingPathPass,
    ) -> MissingPath {
        match self.read_link_at(path).await {
            LinkRead::Link(raw) => match self.link_target(path, &raw, pass).await {
                Some(target) => self.target_judged(&target, seen_on, pass).await,
                None => MissingPath::Unavailable,
            },
            LinkRead::NotALink => MissingPath::Gone,
            LinkRead::Missing => self.missing_below(path, anchor, seen_on, pass).await,
            LinkRead::Unreachable(_) => MissingPath::Unavailable,
        }
    }

    async fn missing_below(
        &self,
        path: &Path,
        anchor: &Path,
        seen_on: Option<&VolumeToken>,
        pass: &mut MissingPathPass,
    ) -> MissingPath {
        let Some(parent) = path.parent() else {
            return MissingPath::Gone;
        };
        for folder in parent.ancestors() {
            if folder == anchor || !folder.starts_with(anchor) {
                return MissingPath::Gone;
            }
            let reading = match pass.unfollowed.get(folder) {
                Some(reading) => *reading,
                None => {
                    let reading = self.uncached(folder).await;
                    pass.unfollowed.insert(folder.to_path_buf(), reading);
                    reading
                }
            };
            match reading.exists() {
                Some(false) => continue,
                Some(true) if reading.is(EntryKind::Symlink) => {
                    // The path is judged where the linked folder leads. One
                    // that leads somewhere may lead to the empty mount point
                    // of a volume that is not mounted; one that leads nowhere
                    // is judged by its target as written.
                    let below = path.strip_prefix(folder).unwrap_or(Path::new(""));
                    let target = if self.follow(folder).await.exists() != Some(false) {
                        self.physical(folder, pass).await
                    } else {
                        match self.read_link_at(folder).await {
                            LinkRead::Link(raw) => self.link_target(folder, &raw, pass).await,
                            _ => None,
                        }
                    };
                    return match target {
                        Some(target) => {
                            self.target_judged(&target.join(below), seen_on, pass).await
                        }
                        None => MissingPath::Unavailable,
                    };
                }
                Some(true) => return MissingPath::Gone,
                None => return MissingPath::Unavailable,
            }
        }
        MissingPath::Gone
    }

    /// Where the link at `link`, whose target is written `raw`, points: a
    /// relative target is read against the link's folder as resolved, as
    /// [`Self::resolve_link_blocking`] reads it. `None` when that folder
    /// cannot be resolved.
    async fn link_target(
        &self,
        link: &Path,
        raw: &Path,
        pass: &mut MissingPathPass,
    ) -> Option<PathBuf> {
        let folder = link.parent().unwrap_or(Path::new(""));
        if raw.is_absolute() {
            return Some(lexical_target(folder, raw));
        }
        let folder = self.physical(folder, pass).await?;
        Some(lexical_target(&folder, raw))
    }

    /// `folder` resolved through every link, kept for the pass.
    async fn physical(&self, folder: &Path, pass: &mut MissingPathPass) -> Option<PathBuf> {
        if let Some(known) = pass.physical.get(folder) {
            return known.clone();
        }
        let resolved = self.canonicalize(folder).await.ok();
        pass.physical.insert(folder.to_path_buf(), resolved.clone());
        resolved
    }

    /// Whether `target`, which a link leads to and which is not there, is
    /// gone from a folder still there on `seen_on`.
    async fn target_judged(
        &self,
        target: &Path,
        seen_on: Option<&VolumeToken>,
        pass: &mut MissingPathPass,
    ) -> MissingPath {
        let Some(seen_on) = seen_on else {
            return MissingPath::Unavailable;
        };
        for folder in target.ancestors().skip(1) {
            if folder.as_os_str().is_empty() {
                break;
            }
            let answer = match pass.followed.get(folder) {
                Some(answer) => answer.clone(),
                None => {
                    let answer = self.ancestor(folder).await;
                    pass.followed.insert(folder.to_path_buf(), answer.clone());
                    answer
                }
            };
            match answer {
                Ancestor::Missing => continue,
                Ancestor::Folder(Some(volume)) if &volume == seen_on => {
                    return MissingPath::TargetGone;
                }
                Ancestor::Folder(_) | Ancestor::Unsure => return MissingPath::Unavailable,
            }
        }
        MissingPath::Unavailable
    }

    async fn ancestor(&self, folder: &Path) -> Ancestor {
        match self.follow_with_volume(folder).await {
            (PathReading::Missing { .. }, _) => {
                // A link here that leads nowhere ends the walk: what it led
                // to may be a volume that is not mounted.
                if self.uncached(folder).await.is(EntryKind::Symlink) {
                    Ancestor::Unsure
                } else {
                    Ancestor::Missing
                }
            }
            (
                PathReading::Known {
                    kind: EntryKind::Directory,
                    ..
                },
                volume,
            ) => Ancestor::Folder(volume),
            _ => Ancestor::Unsure,
        }
    }
}
