//! The disc titles of an optical import: read from its stored navigation
//! files before the read, and from its disc folder after it, by the same
//! probe. The navigation files answer what a title plays and how many bytes
//! it plays; the stream files answer the rest.

use std::collections::{BTreeMap, HashMap};
use std::io;
use std::path::Path;

use mediaprobe::{DiscFolder, DiscFolderEntry, ProbeOptions};
use scryer_disk::Disk;
use scryer_media_types::{DiscMetadata, DiscTitle};

use super::folder::{self, Listing};
use super::refusal;

/// The disc as its stored navigation files describe it, every title with
/// its navigation facts; facts that need a stream file are incomplete.
pub fn probe_stored_navigation_blocking(
    scratch: &Path,
    id: &str,
) -> Result<(Listing, DiscMetadata), &'static str> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let nav = folder::import_folder(scratch, id)
        .ok_or(refusal::READ_INCOMPLETE)?
        .join(folder::NAV_FOLDER);
    let mut stored = StoredNavigation {
        nav: &nav,
        listing: &listing,
        read: HashMap::new(),
    };
    let details =
        mediaprobe::probe_disc_folder(&mut stored, Default::default(), &ProbeOptions::new());
    let disc = details.disc.ok_or(refusal::DISC_UNREADABLE)?;
    Ok((listing, disc))
}

/// Run `read` over the stored navigation files, listed as
/// [`probe_stored_navigation_blocking`] lists them: a stream file's read
/// fails.
pub(super) fn with_stored_navigation_blocking<T>(
    scratch: &Path,
    id: &str,
    read: impl FnOnce(&mut dyn DiscFolder) -> T,
) -> Result<T, &'static str> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let nav = folder::import_folder(scratch, id)
        .ok_or(refusal::READ_INCOMPLETE)?
        .join(folder::NAV_FOLDER);
    let mut stored = StoredNavigation {
        nav: &nav,
        listing: &listing,
        read: HashMap::new(),
    };
    Ok(read(&mut stored))
}

/// The disc as its assembled folder `tree/` describes it, stream files read.
pub fn probe_tree_blocking(scratch: &Path, id: &str) -> Result<DiscMetadata, &'static str> {
    let tree = folder::import_folder(scratch, id)
        .ok_or(refusal::READ_INCOMPLETE)?
        .join(folder::TREE_FOLDER);
    crate::media::disc_folder::probe_blocking(&tree, Default::default())
        .disc
        .ok_or(refusal::READ_INCOMPLETE)
}

/// The bytes a title plays: the sum of its play items' byte ranges. An
/// item whose range is not known counts its whole clip file, as listed.
pub fn title_bytes(title: &DiscTitle, listing: &Listing) -> u64 {
    let lengths: HashMap<String, u64> = listing
        .files
        .iter()
        .map(|file| (file.path.to_ascii_uppercase(), file.length))
        .collect();
    title
        .segments
        .iter()
        .enumerate()
        .map(|(index, segment)| {
            title
                .play_items
                .get(index)
                .and_then(|item| item.byte_length)
                .unwrap_or_else(|| {
                    lengths
                        .get(&segment.path.to_ascii_uppercase())
                        .copied()
                        .unwrap_or(0)
                })
        })
        .fold(0_u64, u64::saturating_add)
}

/// What the read needs on Scryer's scratch for the titles copied from it:
/// the selected titles' bytes, or the largest title's when none is
/// selected yet. A selected id the disc does not have counts nothing.
pub fn titles_bytes(disc: &DiscMetadata, listing: &Listing, selected: &[String]) -> u64 {
    if selected.is_empty() {
        return disc
            .titles
            .iter()
            .map(|title| title_bytes(title, listing))
            .max()
            .unwrap_or(0);
    }
    disc.titles
        .iter()
        .filter(|title| selected.iter().any(|id| *id == title.id))
        .map(|title| title_bytes(title, listing))
        .fold(0_u64, u64::saturating_add)
}

/// The facts of a title the navigation files give, compared before and
/// after the read: each play item's clip and byte range, and the streams
/// its clips' information declares. `None` for a fact the navigation did
/// not establish.
#[derive(Debug, Clone, PartialEq, Eq)]
struct NavigationFacts {
    items: Vec<(String, Option<u64>, Option<u64>)>,
    clip_streams: Vec<Option<Vec<(u16, u8)>>>,
}

fn navigation_facts(disc: &DiscMetadata, title: &DiscTitle) -> NavigationFacts {
    let clips: HashMap<&str, &scryer_media_types::DiscClip> = disc
        .clips
        .iter()
        .map(|clip| (clip.path.as_str(), clip))
        .collect();
    NavigationFacts {
        items: title
            .segments
            .iter()
            .enumerate()
            .map(|(index, segment)| {
                let item = title.play_items.get(index);
                (
                    segment.path.to_ascii_uppercase(),
                    item.and_then(|item| item.byte_offset),
                    item.and_then(|item| item.byte_length),
                )
            })
            .collect(),
        clip_streams: title
            .segments
            .iter()
            .map(|segment| {
                clips.get(segment.path.as_str()).map(|clip| {
                    clip.programs
                        .iter()
                        .flat_map(|program| program.streams.iter())
                        .map(|stream| (stream.pid, stream.coding_type))
                        .collect()
                })
            })
            .collect(),
    }
}

/// Whether a fact known before the read is still the same after it. A fact
/// that was not known before is no difference, whatever it is now.
fn same<T: PartialEq>(before: &Option<T>, after: &Option<T>) -> bool {
    before.is_none() || before == after
}

/// The confirmed titles whose navigation facts differ between the stored
/// navigation (`before`) and the assembled folder (`after`): a title gone,
/// a play item's clip or byte range changed, or its clips' declared
/// streams changed. A fact that was incomplete before and is complete now
/// is no difference.
pub fn stale_titles(
    before: &DiscMetadata,
    after: &DiscMetadata,
    confirmed: &[String],
) -> Vec<String> {
    let titles = |disc: &DiscMetadata| -> BTreeMap<String, NavigationFacts> {
        disc.titles
            .iter()
            .filter(|title| confirmed.iter().any(|id| *id == title.id))
            .map(|title| (title.id.clone(), navigation_facts(disc, title)))
            .collect()
    };
    let (before, after) = (titles(before), titles(after));
    let mut stale = Vec::new();
    for id in confirmed {
        let Some(old) = before.get(id) else {
            continue;
        };
        let differs = match after.get(id) {
            None => true,
            Some(new) => {
                old.items.len() != new.items.len()
                    || old.items.iter().zip(&new.items).any(|(old, new)| {
                        old.0 != new.0 || !same(&old.1, &new.1) || !same(&old.2, &new.2)
                    })
                    || old
                        .clip_streams
                        .iter()
                        .zip(&new.clip_streams)
                        .any(|(old, new)| !same(old, new))
            }
        };
        if differs {
            stale.push(id.clone());
        }
    }
    stale
}

/// The navigation files in `nav/`, listed by the stored listing. A stream
/// file is listed with its length and cannot be read: a read of it fails,
/// never returns zeros.
struct StoredNavigation<'a> {
    nav: &'a Path,
    listing: &'a Listing,
    read: HashMap<String, Vec<u8>>,
}

impl DiscFolder for StoredNavigation<'_> {
    fn list(&mut self, dir: &str) -> io::Result<Vec<DiscFolderEntry>> {
        let prefix = if dir.is_empty() {
            String::new()
        } else {
            format!("{dir}/")
        };
        let mut children = BTreeMap::new();
        for file in &self.listing.files {
            let Some(rest) = file.path.strip_prefix(&prefix) else {
                continue;
            };
            let (name, len) = match rest.split_once('/') {
                Some((name, _)) => (name, None),
                None => (rest, Some(file.length)),
            };
            if children.insert(name, len).is_some_and(|old| old != len) {
                return Err(io::ErrorKind::InvalidData.into());
            }
        }
        if children.is_empty() {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(children
            .into_iter()
            .map(|(name, len)| DiscFolderEntry {
                name: name.to_owned(),
                len,
            })
            .collect())
    }

    fn read_at(&mut self, file: &str, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        let listed = self
            .listing
            .files
            .iter()
            .find(|listed| listed.path == file)
            .ok_or(io::ErrorKind::NotFound)?;
        if !listed.navigation {
            return Err(io::ErrorKind::Unsupported.into());
        }
        if !self.read.contains_key(file) {
            let bytes = Disk::process()
                .read_blocking(&self.nav.join(file))
                .map_err(|_| io::Error::from(io::ErrorKind::NotFound))?;
            self.read.insert(file.to_owned(), bytes);
        }
        let data = &self.read[file];
        let Some(rest) = usize::try_from(offset).ok().and_then(|at| data.get(at..)) else {
            return Ok(0);
        };
        let count = buf.len().min(rest.len());
        buf[..count].copy_from_slice(&rest[..count]);
        Ok(count)
    }
}

/// The stream files a read delivered with bytes its reader could not read,
/// by their path in the navigation listing, matched to the titles that
/// play them as [`title_bytes`] matches a title's clips: without regard to
/// ASCII case. Built once per queueing; one entry per unreadable file.
pub struct UnreadableFiles {
    by_upper: HashMap<String, String>,
    /// Every stream file the disc lists, by its name in upper case, so a
    /// title's file is named as the disc names it.
    listed: HashMap<String, String>,
}

impl UnreadableFiles {
    /// The files `paths` the read could not read whole, among the disc's
    /// stream files `listed`.
    pub fn new(paths: Vec<String>, listed: impl IntoIterator<Item = String>) -> Self {
        let by_upper = |paths: Vec<String>| {
            paths
                .into_iter()
                .map(|path| (path.to_ascii_uppercase(), path))
                .collect()
        };
        Self {
            by_upper: by_upper(paths),
            listed: by_upper(listed.into_iter().collect()),
        }
    }

    /// The unreadable files the disc title `disc_title_id` plays, each
    /// once, in play order. Every file the title plays when `every` is
    /// set: a reader that cannot tell which bytes it could not read, as
    /// MakeMKV, leaves none of the title's files known good. Empty when
    /// the disc has no such title.
    pub fn played_by(&self, disc: &DiscMetadata, disc_title_id: &str, every: bool) -> Vec<String> {
        let Some(title) = disc.titles.iter().find(|title| title.id == disc_title_id) else {
            return Vec::new();
        };
        let mut seen = std::collections::HashSet::new();
        title
            .segments
            .iter()
            .filter_map(|segment| {
                let upper = segment.path.to_ascii_uppercase();
                if !seen.insert(upper.clone()) {
                    return None;
                }
                match self.by_upper.get(&upper) {
                    Some(path) => Some(path.clone()),
                    None if every => Some(
                        self.listed
                            .get(&upper)
                            .cloned()
                            .unwrap_or_else(|| segment.path.clone()),
                    ),
                    None => None,
                }
            })
            .collect()
    }
}

#[cfg(test)]
#[path = "titles_tests.rs"]
pub(crate) mod tests;
