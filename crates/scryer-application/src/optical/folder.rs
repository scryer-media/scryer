//! An optical import's own folder in Scryer's transcode scratch:
//! `optical/<optical import id>/`, holding `nav/` (the navigation files and
//! their listing), `tree/` (the disc folder a read fills) and `reads/` (what
//! a read kept across its runs sent so far).
//!
//! Every name in it is one Scryer builds: the id, the fixed folder names,
//! and the disc paths of a listing the link decoder already validated. The
//! folder is removed whole, through the disk service, by naming it.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use scryer_disk::{Access, Disk, EntryKind, Parents, PathReading, Removal, Remove, Replace};
use serde::{Deserialize, Serialize};
use tracing::warn;
use unicode_normalization::UnicodeNormalization;
use uuid::Uuid;

use super::refusal;

/// The folder under the transcode scratch that holds every optical import.
pub const OPTICAL_FOLDER: &str = "optical";
/// The navigation files, in an import's folder.
pub const NAV_FOLDER: &str = "nav";
/// The disc folder a read fills, in an import's folder.
pub const TREE_FOLDER: &str = "tree";
/// The accepted files of a read kept across its runs, in an import's
/// folder: `reads/<read>/`. They go with the import's folder alone.
pub const READS_FOLDER: &str = "reads";
/// The navigation listing, in `nav/`. No disc path can take this name:
/// every one starts with `BDMV/` or `VIDEO_TS/`.
pub const LISTING_FILE: &str = "listing.json";

/// One file of the disc, as the navigation pass listed it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ListedFile {
    pub path: String,
    pub length: u64,
    /// True for a file whose bytes came with the navigation pass and are in
    /// `nav/`. A stream file has only its name and length until it is read.
    pub navigation: bool,
}

/// The disc's files in the order of the navigation pass.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Listing {
    pub files: Vec<ListedFile>,
}

impl Listing {
    /// The stream files a read pass copies, in the order its targets name
    /// them: `Target::Disc { index }` is the `index`th of these.
    pub fn streams(&self) -> impl Iterator<Item = &ListedFile> {
        self.files.iter().filter(|file| is_stream(file))
    }

    /// The sum of the stream files' lengths: the most one read run uploads.
    pub fn stream_bytes(&self) -> u64 {
        self.streams().map(|file| file.length).sum()
    }

    /// The sum of the other files' lengths, which no read uploads.
    pub fn other_bytes(&self) -> u64 {
        self.files
            .iter()
            .filter(|file| !is_stream(file))
            .fold(0, |sum, file| sum.saturating_add(file.length))
    }
}

fn is_stream(file: &ListedFile) -> bool {
    if file.navigation {
        return false;
    }
    // The worker's own rule for the files a read copies.
    scryer_transcode_command::disc_stream_file(&file.path)
}

/// Whether a disc path from the worker may name a file in Scryer's folder:
/// relative, under `BDMV/` or `VIDEO_TS/`, no empty, `.` or `..` segment, at
/// most 255 bytes. Uniqueness is the listing's to check.
pub fn valid_disc_path(path: &str) -> bool {
    scryer_transcode_link::navigation::valid_path(path)
        && !path.starts_with('/')
        && path.split_once('/').is_some_and(|(top, _)| {
            matches!(top.to_ascii_uppercase().as_str(), "BDMV" | "VIDEO_TS")
        })
}

/// Whether `paths` name as many files on every filesystem: none is another's
/// when case and the composition of its characters are ignored, as APFS and
/// HFS+ ignore them.
fn distinct_on_disk<'a>(paths: impl Iterator<Item = &'a str>) -> bool {
    let mut names = std::collections::HashSet::new();
    paths
        .map(|path| path.nfc().flat_map(char::to_lowercase).nfc())
        .all(|name| names.insert(name.collect::<String>()))
}

/// `<scratch>/optical`.
pub fn optical_root(scratch: &Path) -> PathBuf {
    scratch.join(OPTICAL_FOLDER)
}

/// `<scratch>/optical/<id>`, for an id that is a UUID; `None` otherwise.
pub fn import_folder(scratch: &Path, id: &str) -> Option<PathBuf> {
    let id = Uuid::try_parse(id).ok()?.to_string();
    let folder = optical_root(scratch).join(id);
    crate::transcoding::jobs::inside_transcode_scratch(scratch, &folder).then_some(folder)
}

/// `<scratch>/optical/<id>/tree`: the disc folder a read fills. Always built
/// from the scratch in use now, never kept in a record: the scratch moves
/// with the data folder.
pub fn tree_folder(scratch: &Path, id: &str) -> Option<PathBuf> {
    Some(import_folder(scratch, id)?.join(TREE_FOLDER))
}

/// Whether `path` is in an import's `reads/`, by its names alone: a file
/// kept for the import, which no job's end or next run removes.
pub fn is_kept_read(scratch: &Path, path: &Path) -> bool {
    let Ok(rest) = path.strip_prefix(optical_root(scratch)) else {
        return false;
    };
    let mut names = rest.components().map(|name| name.as_os_str());
    names
        .next()
        .and_then(|id| id.to_str())
        .is_some_and(|id| Uuid::try_parse(id).is_ok())
        && names.next().is_some_and(|name| name == READS_FOLDER)
        && names.next().is_some()
}

/// Make a fresh import folder with its `nav/` and `tree/`. The shared
/// `optical` parent alone may already exist; it must be a directory, not a
/// link, and the import's own folder must not exist yet.
pub fn create_import_folder_blocking(
    scratch: &Path,
    id: &str,
) -> Result<PathBuf, refusal::OpticalReason> {
    let disk = Disk::process();
    let failed = |_| refusal::OpticalReason::ReadIncomplete;
    let folder = import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let root = optical_root(scratch);
    disk.create_dir_as_blocking(&root, Parents::Create, Access::OwnerOnly)
        .map_err(failed)?;
    if !matches!(
        disk.uncached_blocking(&root),
        PathReading::Known {
            kind: EntryKind::Directory,
            ..
        }
    ) {
        return Err(refusal::OpticalReason::ReadIncomplete);
    }
    disk.create_dir_as_blocking(&folder, Parents::MustExist, Access::OwnerOnly)
        .map_err(failed)?;
    for name in [NAV_FOLDER, TREE_FOLDER] {
        disk.create_dir_as_blocking(&folder.join(name), Parents::MustExist, Access::OwnerOnly)
            .map_err(failed)?;
    }
    Ok(folder)
}

/// Make the folders `paths` sit in, under `base`, once each. `base` must
/// already be a directory: an import folder a cancel or an expiry removed
/// is never made again.
pub fn create_parents_blocking<'a>(
    base: &Path,
    paths: impl IntoIterator<Item = &'a str>,
) -> Result<(), refusal::OpticalReason> {
    let disk = Disk::process();
    if !matches!(
        disk.uncached_blocking(base),
        PathReading::Known {
            kind: EntryKind::Directory,
            ..
        }
    ) {
        return Err(refusal::OpticalReason::ReadIncomplete);
    }
    let parents: BTreeSet<&str> = paths
        .into_iter()
        .filter_map(|path| path.rsplit_once('/').map(|(parent, _)| parent))
        .collect();
    for parent in parents {
        disk.create_dir_as_blocking(&base.join(parent), Parents::Create, Access::OwnerOnly)
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    }
    Ok(())
}

/// Write a verified navigation frame into a fresh import folder: each file
/// with contents at `nav/<path>`, then the listing. Returns the listing.
pub fn store_navigation_blocking(
    scratch: &Path,
    id: &str,
    frame: &[u8],
) -> Result<Listing, refusal::OpticalReason> {
    let navigation = scryer_transcode_link::navigation::decode(frame)
        .map_err(|_| refusal::OpticalReason::DiscUnreadable)?;
    if navigation
        .entries
        .iter()
        .any(|entry| !valid_disc_path(&entry.path))
    {
        return Err(refusal::OpticalReason::DiscUnreadable);
    }
    if !distinct_on_disk(navigation.entries.iter().map(|entry| entry.path.as_str())) {
        return Err(refusal::OpticalReason::DiscUnreadable);
    }
    let folder = create_import_folder_blocking(scratch, id)?;
    let nav = folder.join(NAV_FOLDER);
    let with_contents = navigation
        .entries
        .iter()
        .enumerate()
        .filter_map(|(index, entry)| Some((entry, navigation.contents(index)?)));
    create_parents_blocking(
        &nav,
        with_contents.clone().map(|(entry, _)| entry.path.as_str()),
    )?;
    let disk = Disk::process();
    for (entry, bytes) in with_contents {
        disk.write_durable_blocking(
            &nav.join(&entry.path),
            bytes,
            Replace::Never,
            Access::OwnerOnly,
        )
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    }
    let listing = Listing {
        files: navigation
            .entries
            .iter()
            .enumerate()
            .map(|(index, entry)| ListedFile {
                path: entry.path.clone(),
                // A file its twin was read for is kept with the twin's bytes.
                length: navigation.length(index).unwrap_or(entry.length),
                navigation: navigation.contents(index).is_some(),
            })
            .collect(),
    };
    let encoded =
        scryer_codec::json::to_vec(&listing).map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    disk.write_durable_blocking(
        &nav.join(LISTING_FILE),
        &encoded,
        Replace::Never,
        Access::OwnerOnly,
    )
    .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    Ok(listing)
}

/// Read an import's navigation listing back.
pub fn read_listing_blocking(scratch: &Path, id: &str) -> Result<Listing, refusal::OpticalReason> {
    let folder = import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let bytes = Disk::process()
        .read_blocking(&folder.join(NAV_FOLDER).join(LISTING_FILE))
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    let listing: Listing = scryer_codec::json::from_slice(&bytes)
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    if listing
        .files
        .iter()
        .any(|file| !valid_disc_path(&file.path))
    {
        return Err(refusal::OpticalReason::ReadIncomplete);
    }
    Ok(listing)
}

/// Copy every navigation file of the listing from `nav/` into `tree/`, so
/// `tree/` is a whole disc folder beside the stream files a read moved
/// there. A copy an earlier read left is replaced. `nav/` keeps its own.
pub fn copy_navigation_into_tree_blocking(
    scratch: &Path,
    id: &str,
    listing: &Listing,
) -> Result<(), refusal::OpticalReason> {
    let folder = import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let (nav, tree) = (folder.join(NAV_FOLDER), folder.join(TREE_FOLDER));
    let navigation: Vec<&ListedFile> = listing
        .files
        .iter()
        .filter(|file| file.navigation)
        .collect();
    if navigation.iter().any(|file| !valid_disc_path(&file.path)) {
        return Err(refusal::OpticalReason::ReadIncomplete);
    }
    create_parents_blocking(&tree, navigation.iter().map(|file| file.path.as_str()))?;
    let disk = Disk::process();
    for file in navigation {
        let bytes = disk
            .read_blocking(&nav.join(&file.path))
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
        disk.write_durable_blocking(
            &tree.join(&file.path),
            &bytes,
            Replace::Allowed,
            Access::OwnerOnly,
        )
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    }
    Ok(())
}

/// Move each file of `moves` (from, to, its length) into its import's own
/// folder, over what an earlier read left there, sync the folders they came
/// to and do `after`. With `resuming`, a move cut short before goes on: a
/// file that is gone while one of its length is at its place was moved then.
/// What a failure leaves moved goes back, so it stays whole where the next
/// read looks for it.
pub(crate) fn move_all_or_none_blocking(
    moves: &[(PathBuf, PathBuf, u64)],
    resuming: bool,
    after: impl FnOnce() -> Result<(), refusal::OpticalReason>,
) -> Result<(), refusal::OpticalReason> {
    let mut moved = 0;
    let done = move_all_blocking(moves, resuming, &mut moved).and_then(|()| after());
    if done.is_err() {
        let disk = Disk::process();
        for (from, to, _) in moves.iter().take(moved) {
            if let Err(error) = disk.move_replacing_blocking(to, from) {
                warn!(
                    reason = error.reason(),
                    "could not put back a file of an optical read that was not placed"
                );
            }
        }
    }
    done
}

/// Move each of `moves` and sync the folders they came to, counting in
/// `moved` those that are at their place.
fn move_all_blocking(
    moves: &[(PathBuf, PathBuf, u64)],
    resuming: bool,
    moved: &mut usize,
) -> Result<(), refusal::OpticalReason> {
    let disk = Disk::process();
    for (from, to, length) in moves {
        if disk.move_replacing_blocking(from, to).is_err() {
            let was_moved = resuming
                && matches!(disk.uncached_blocking(from), PathReading::Missing { .. })
                && matches!(
                    disk.uncached_blocking(to),
                    PathReading::Known {
                        kind: EntryKind::File,
                        len: Some(len),
                        ..
                    } if len == *length
                );
            if !was_moved {
                return Err(refusal::OpticalReason::ReadIncomplete);
            }
        }
        *moved += 1;
    }
    let folders: BTreeSet<&Path> = moves.iter().filter_map(|(_, to, _)| to.parent()).collect();
    for folder in folders {
        disk.sync_dir_blocking(folder)
            .map_err(|_| refusal::OpticalReason::ReadIncomplete)?;
    }
    Ok(())
}

/// Whether an import's `tree/` still holds every stream file of its
/// listing. One listing per folder the stream files are in; no file is
/// opened or probed. Where the listing carries a length it must match;
/// where it does not, the name alone answers.
pub fn tree_holds_streams_blocking(
    scratch: &Path,
    id: &str,
) -> Result<bool, refusal::OpticalReason> {
    let listing = read_listing_blocking(scratch, id)?;
    let tree = tree_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    let mut by_folder: std::collections::BTreeMap<PathBuf, Vec<(&str, u64)>> =
        std::collections::BTreeMap::new();
    for file in listing.streams() {
        let path = tree.join(&file.path);
        let (Some(parent), Some(name)) = (path.parent(), path.file_name().and_then(|n| n.to_str()))
        else {
            return Ok(false);
        };
        let name = &file.path[file.path.len() - name.len()..];
        by_folder
            .entry(parent.to_path_buf())
            .or_default()
            .push((name, file.length));
    }
    let disk = Disk::process();
    for (folder, wanted) in by_folder {
        let Ok(entries) = disk.list_blocking(&folder) else {
            return Ok(false);
        };
        let held: std::collections::HashMap<&std::ffi::OsStr, Option<u64>> = entries
            .iter()
            .filter_map(|entry| {
                let PathReading::Known {
                    kind: EntryKind::File,
                    len,
                    ..
                } = entry.reading
                else {
                    return None;
                };
                Some((entry.path.file_name()?, len))
            })
            .collect();
        // A file's length must be known and match: a listing that gives
        // none is answered by reading that file alone.
        let holds = |name: &str, length: u64| match held.get(std::ffi::OsStr::new(name)) {
            None => false,
            Some(Some(held)) => *held == length,
            Some(None) => matches!(
                disk.uncached_blocking(&folder.join(name)),
                PathReading::Known {
                    kind: EntryKind::File,
                    len: Some(held),
                    ..
                } if held == length
            ),
        };
        if wanted.iter().any(|(name, length)| !holds(name, *length)) {
            return Ok(false);
        }
    }
    Ok(true)
}

/// The most import folders [`import_folder_ids_blocking`] names.
pub const MAX_LISTED_IMPORT_FOLDERS: usize = 10_000;

/// The ids of the import folders in `<scratch>/optical`, sorted: the names
/// written as Scryer writes an id (a UUID, hyphenated, lower case). Any
/// other name is left out, and nothing is read but the one listing: no
/// entry's kind is probed. At most [`MAX_LISTED_IMPORT_FOLDERS`]. Empty
/// when `optical` is missing, is a link or not a folder, or cannot be read.
pub fn import_folder_ids_blocking(scratch: &Path) -> Vec<String> {
    let mut ids = Vec::new();
    let _ = Disk::process().visit_folder_unfollowed_blocking(&optical_root(scratch), |entry| {
        if let Ok(entry) = entry
            && let Some(name) = entry.name().to_str()
            && Uuid::try_parse(name).is_ok_and(|id| id.to_string() == name)
        {
            ids.push(name.to_owned());
        }
        if ids.len() < MAX_LISTED_IMPORT_FOLDERS {
            std::ops::ControlFlow::Continue(())
        } else {
            std::ops::ControlFlow::Break(())
        }
    });
    ids.sort();
    ids
}

/// Remove an import's folder and everything in it, naming that folder.
/// A folder already gone is not a failure.
pub fn remove_import_folder_blocking(
    scratch: &Path,
    id: &str,
) -> Result<Removal, refusal::OpticalReason> {
    let folder = import_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    Disk::process()
        .remove_blocking(&folder, Remove::Tree)
        .map_err(|_| refusal::OpticalReason::ReadIncomplete)
}

#[cfg(test)]
#[path = "folder_tests.rs"]
pub(crate) mod tests;
