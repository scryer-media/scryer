//! A folder opened without following a link anywhere on the way and held, for
//! a caller that hands the folder to code it does not trust.

use std::path::{Path, PathBuf};

use super::backend::pinned_folder::{HeldPath, Walked, walk};
use super::{Disk, DiskError, DiskVerb};

/// What pinning a folder found.
pub enum FolderPin {
    Pinned(PinnedFolder),
    /// A link (on Windows, also a junction or a volume mounted on a folder)
    /// at this name: the folder's own, or one on the way to it.
    Link {
        at: PathBuf,
    },
    /// Something at this name that is not a folder.
    NotAFolder {
        at: PathBuf,
    },
}

/// How to open a pinned folder through an interface that takes only a path.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PinnedOpen {
    /// This path is the held folder itself, whatever takes its name.
    Held(PathBuf),
    /// Only the folder's name can be opened. Ask
    /// [`Disk::pin_still_named_blocking`] after the open.
    ByName(PathBuf),
}

/// A folder held open since it was reached without following a link. Keep it
/// until whatever opens the folder has done so.
pub struct PinnedFolder {
    held: HeldPath,
}

impl PinnedFolder {
    /// The path walked to the folder: the one asked for, with a link that
    /// sits directly in the filesystem root replaced by its target.
    pub fn path(&self) -> &Path {
        &self.held.path
    }

    pub fn open_as(&self) -> PinnedOpen {
        match self.held.descriptor_path() {
            Some(path) => PinnedOpen::Held(path),
            None => PinnedOpen::ByName(self.held.path.clone()),
        }
    }

    /// Whether this folder lies below `outer`, by the folders walked through
    /// or by path. The folders tell where two paths differ in letter case or
    /// lead through a second mount of one folder.
    pub fn lies_below(&self, outer: &PinnedFolder) -> bool {
        let outer_folder = outer.held.folders.last().copied().flatten();
        let by_folder = outer_folder.is_some()
            && self
                .held
                .folders
                .split_last()
                .is_some_and(|(_, above)| above.contains(&outer_folder));
        by_folder || (self.path() != outer.path() && self.path().starts_with(outer.path()))
    }
}

impl Disk {
    /// Opens `folder`, an absolute path on this machine's own filesystem,
    /// without following a link at its name or at any name on the way, and
    /// holds it. On Unix a link directly in the filesystem root is followed,
    /// and its target walked the same way.
    ///
    /// Probes, on Unix: one open and one read of the open folder for each
    /// name; on Windows one open and one read of each name.
    pub fn pin_folder_blocking(&self, folder: &Path) -> Result<FolderPin, DiskError> {
        let walked = self.call("pin_folder", || walk(folder));
        Ok(
            match self
                .unless_unmounted(folder, walked)
                .map_err(|error| DiskError::new(DiskVerb::Read, folder, error))?
            {
                Walked::Held(held) => FolderPin::Pinned(PinnedFolder { held }),
                Walked::Link(at) => FolderPin::Link { at },
                Walked::NotAFolder(at) => FolderPin::NotAFolder { at },
            },
        )
    }

    /// Whether the pinned folder's path still leads to the held folder with
    /// no link on the way. `true` too where the disk numbers no folders to
    /// tell by. Walks the path once more.
    pub fn pin_still_named_blocking(&self, pinned: &PinnedFolder) -> Result<bool, DiskError> {
        Ok(match self.pin_folder_blocking(pinned.path())? {
            FolderPin::Pinned(now) => now.held.folders.last() == pinned.held.folders.last(),
            FolderPin::Link { .. } | FolderPin::NotAFolder { .. } => false,
        })
    }
}
