//! A folder a caller was approved to place a file into, held to that
//! approval while the placement runs.
//!
//! The approval keeps where the folder's path resolved to and how the folder
//! read. Later, [`Disk::approved_folder_standing_blocking`] says whether the
//! path still resolves there and whether the folder still reads as the same
//! entry. The two answers are kept apart on purpose: a path that resolves
//! elsewhere is a folder that was swapped, while a folder that only reads as
//! another entry is what a union or FUSE mount (an Unraid user share,
//! mergerfs, sshfs) shows for one unchanged folder while a long copy runs
//! into it. The caller that placed something settles the second case by
//! proving the placed file through its path; the numbers a folder reports are
//! never the caller's to compare.

use std::io;
use std::path::{Path, PathBuf};

use super::reading::EntryKind;
use super::{
    Check, ContentHashes, ContentSample, Depth, Disk, DiskError, DiskVerb, Mark, Sameness,
};

/// A folder as it was when a placement into it was approved. Opaque: the
/// disk service reads it back, callers only keep and pass it.
#[derive(Clone, Debug)]
pub struct ApprovedFolder {
    path: PathBuf,
    resolved: PathBuf,
    read: Mark,
}

/// How an approved folder stands now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FolderStanding {
    /// The path resolves where it did and the folder reads as the entry that
    /// was approved, or the volume numbers no entries to tell by.
    Same,
    /// The path resolves where it did, but the folder reads as another
    /// entry. Not proof it was replaced: a caller that placed a file proves
    /// that file through its path, and one that has placed nothing yet
    /// writes to the path it was asked to write to.
    Renumbered,
    /// The path now resolves to another place.
    Elsewhere { resolved: PathBuf },
}

impl ApprovedFolder {
    /// The folder's path as the caller named it.
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Where that path resolved to when it was approved.
    pub fn resolved(&self) -> &Path {
        &self.resolved
    }

    /// A mark of the volume the folder was on, for a caller that queues work
    /// by volume.
    pub fn volume(&self) -> Mark {
        self.read.volume()
    }

    /// The folder's read as text, for an approval that crosses a process
    /// boundary beside its two paths. Read back by [`Self::from_stored`].
    pub fn to_stored(&self) -> String {
        self.read.to_stored()
    }

    /// The approval [`Self::to_stored`] wrote for `path` and `resolved`.
    /// `None` for text it did not write.
    pub fn from_stored(path: PathBuf, resolved: PathBuf, read: &str) -> Option<Self> {
        Some(Self {
            path,
            resolved,
            read: Mark::from_stored(read)?,
        })
    }
}

impl Disk {
    /// Approves `folder`, which must exist and be a directory, for a
    /// placement: where its path resolves to, and how it reads through any
    /// links. Probes: one resolve and one stat.
    pub fn approve_folder_blocking(&self, folder: &Path) -> Result<ApprovedFolder, DiskError> {
        let resolved = self.canonicalize_blocking(folder)?;
        let read = self.folder_read(folder)?;
        Ok(ApprovedFolder {
            path: folder.to_path_buf(),
            resolved,
            read,
        })
    }

    /// How `approved` stands now. Probes: one resolve, and one stat while the
    /// path still resolves where it did.
    pub fn approved_folder_standing_blocking(
        &self,
        approved: &ApprovedFolder,
    ) -> Result<FolderStanding, DiskError> {
        let resolved = self.canonicalize_blocking(&approved.path)?;
        if resolved != approved.resolved {
            return Ok(FolderStanding::Elsewhere { resolved });
        }
        let now = self.folder_read(&approved.path)?;
        Ok(match approved.read.same_file(&now) {
            Sameness::Same | Sameness::CannotTell => FolderStanding::Same,
            Sameness::Different => FolderStanding::Renumbered,
        })
    }

    /// Whether `name`, read through its path, holds what a placement put
    /// there, for a caller whose approved folder reads
    /// [`FolderStanding::Renumbered`]. The name still carrying `placed`, the
    /// mark of the file as it landed, says so. Where that mark does not read
    /// back (the mount may renumber the file as well) and the placement was a
    /// copy, the name is held to `streamed`: the hashes and the sample of the
    /// bytes the copy streamed, at the depth given. Nothing is changed.
    /// Probes: one read of the name; for a copy whose mark does not hold, one
    /// open of the name, read whole at [`Depth::Full`] and sampled otherwise.
    pub fn name_holds_placed_blocking(
        &self,
        name: &Path,
        placed: Option<&Mark>,
        streamed: Option<(&ContentHashes, &ContentSample, Depth)>,
    ) -> bool {
        let marked = placed.is_some_and(|placed| {
            self.fingerprint_blocking(name)
                .is_ok_and(|now| placed.still_marks(&now))
        });
        if marked {
            return true;
        }
        streamed.is_some_and(|(copied, sample, depth)| {
            matches!(
                self.check_copy_source_blocking(name, copied, sample, depth),
                Check::Same
            )
        })
    }

    fn folder_read(&self, folder: &Path) -> Result<Mark, DiskError> {
        let stat = self
            .call("stat", || self.inner.backend.stat(folder))
            .map_err(|error| DiskError::new(DiskVerb::Read, folder, error))?;
        let read = Mark::of_stat(&stat);
        if read.kind() != Some(EntryKind::Directory) {
            return Err(DiskError::new(
                DiskVerb::Read,
                folder,
                io::Error::new(io::ErrorKind::NotADirectory, "not a directory"),
            ));
        }
        Ok(read)
    }
}
