//! The disc titles of an optical import: read from its stored navigation
//! files before the read, and from its disc folder after it, by the same
//! probe. The navigation files answer what a title plays and how many bytes
//! it plays; the stream files answer the rest.

use std::collections::{BTreeMap, HashMap};
use std::io::{self, Read, Seek, SeekFrom};
use std::path::Path;

use mediaprobe::{DiscFolder, DiscFolderEntry, ProbeOptions};
use scryer_disk::Disk;
use scryer_domain::{OpticalFileDoubt, OpticalUnreadableFile};
use scryer_media_types::{DiscMetadata, DiscTitle};

use scryer_transcode_link::menu_clips::{MenuClips, is_dvd_menu};

use super::folder::{self, Listing};
use super::preview_availability::ArrivedFiles;
use super::refusal;
use crate::media::disc_files::{DVD_SECTOR, DiscFiles, cell_sectors};
use crate::media::disc_pieces::add_named_pieces;

/// The disc as its stored navigation files describe it, every title with
/// its navigation facts; facts that need a stream file are incomplete.
pub fn probe_stored_navigation_blocking(
    scratch: &Path,
    id: &str,
) -> Result<(Listing, DiscMetadata), refusal::OpticalReason> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let nav = folder::import_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ReadIncomplete)?
        .join(folder::NAV_FOLDER);
    let mut stored = StoredNavigation {
        nav: &nav,
        listing: &listing,
        read: HashMap::new(),
    };
    let details =
        mediaprobe::probe_disc_folder(&mut stored, Default::default(), &ProbeOptions::new());
    let disc = details.disc.ok_or(refusal::OpticalReason::DiscUnreadable)?;
    Ok((listing, disc))
}

/// Run `read` over the stored navigation files, listed as
/// [`probe_stored_navigation_blocking`] lists them: a stream file's read
/// fails.
pub(super) fn with_stored_navigation_blocking<T>(
    scratch: &Path,
    id: &str,
    read: impl FnOnce(&mut dyn DiscFolder) -> T,
) -> Result<T, refusal::OpticalReason> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let nav = folder::import_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ReadIncomplete)?
        .join(folder::NAV_FOLDER);
    let mut stored = StoredNavigation {
        nav: &nav,
        listing: &listing,
        read: HashMap::new(),
    };
    Ok(read(&mut stored))
}

/// What a read over a disc that is still arriving came to.
pub(super) enum ArrivingRead<T> {
    /// It needed only files that are here.
    Whole(T),
    /// It needed this stream file, by its disc path, which is not here.
    Needs(String),
    /// `deadline` passed first.
    Lapsed,
}

/// The stream files of a disc that is still arriving.
#[derive(Clone, Copy)]
pub(super) enum StreamsHere<'a> {
    /// Those its read delivered so far.
    Read(&'a ArrivedFiles),
    /// The menu's clips, fetched ahead of the read.
    Ahead(&'a MenuClips<'a>),
}

/// Run `read` over the stored navigation files and the stream files that
/// are here so far. From the first stream file that is not here, or from
/// `deadline`, every read fails, so `read` stops at its next one and what
/// it made is dropped.
pub(super) fn with_arriving_disc_blocking<T>(
    scratch: &Path,
    id: &str,
    streams: StreamsHere<'_>,
    deadline: std::time::Instant,
    read: impl FnOnce(&mut dyn DiscFolder) -> T,
) -> Result<ArrivingRead<T>, refusal::OpticalReason> {
    let listing = folder::read_listing_blocking(scratch, id)?;
    let nav = folder::import_folder(scratch, id)
        .ok_or(refusal::OpticalReason::ReadIncomplete)?
        .join(folder::NAV_FOLDER);
    let mut disc = ArrivingDisc {
        stored: StoredNavigation {
            nav: &nav,
            listing: &listing,
            read: HashMap::new(),
        },
        streams,
        open: None,
        needs: None,
        deadline,
        lapsed: false,
    };
    let made = read(&mut disc);
    Ok(match disc.needs {
        Some(path) => ArrivingRead::Needs(path),
        None if disc.lapsed => ArrivingRead::Lapsed,
        None => ArrivingRead::Whole(made),
    })
}

/// What [`probe_stored_navigation_blocking`] reads, with a title for each
/// of `ids` that names a run of a title's chapters. One that the disc cannot
/// give is not among the titles.
pub(super) fn probe_stored_titles_blocking<'a>(
    scratch: &Path,
    id: &str,
    ids: impl IntoIterator<Item = &'a str>,
) -> Result<(Listing, DiscMetadata), refusal::OpticalReason> {
    let (listing, mut disc) = probe_stored_navigation_blocking(scratch, id)?;
    add_named_pieces(&mut disc, ids);
    Ok((listing, disc))
}

/// The disc as its assembled folder `tree/` describes it, stream files read.
pub fn probe_tree_blocking(
    scratch: &Path,
    id: &str,
) -> Result<DiscMetadata, refusal::OpticalReason> {
    let tree = folder::tree_folder(scratch, id).ok_or(refusal::OpticalReason::ReadIncomplete)?;
    crate::media::disc_folder::probe_blocking(&tree, Default::default())
        .disc
        .ok_or(refusal::OpticalReason::ReadIncomplete)
}

/// The files of `listing`, for matching a title's segments to them.
pub(super) fn disc_files(listing: &Listing) -> DiscFiles<'_> {
    DiscFiles::new(
        listing
            .files
            .iter()
            .map(|file| (file.path.as_str(), file.length)),
    )
}

/// The bytes a title plays: the sum of its play items' byte ranges, or of
/// its DVD cells'. An item whose range is not known counts its whole clip
/// file, as listed. Of what the listing does not hold, a cell counts the
/// sectors it names and a clip nothing.
pub fn title_bytes(title: &DiscTitle, listing: &Listing) -> u64 {
    title_bytes_in(title, &disc_files(listing))
}

fn title_bytes_in(title: &DiscTitle, files: &DiscFiles<'_>) -> u64 {
    title
        .segments
        .iter()
        .enumerate()
        .map(|(at, segment)| match files.of_segment(title, at, segment) {
            Some(ranges) => ranges
                .iter()
                .map(|range| range.length)
                .fold(0_u64, u64::saturating_add),
            None => segment
                .dvd_cell
                .map_or(0, |cell| u64::from(cell_sectors(&cell)) * DVD_SECTOR),
        })
        .fold(0_u64, u64::saturating_add)
}

/// What the read needs on Scryer's scratch for the titles copied from it:
/// the selected titles' bytes, or the largest title's when none is
/// selected yet. A selected id the disc does not have counts nothing.
pub fn titles_bytes(disc: &DiscMetadata, listing: &Listing, selected: &[String]) -> u64 {
    let files = disc_files(listing);
    if selected.is_empty() {
        return disc
            .titles
            .iter()
            .map(|title| title_bytes_in(title, &files))
            .max()
            .unwrap_or(0);
    }
    disc.titles
        .iter()
        .filter(|title| selected.contains(&title.id))
        .map(|title| title_bytes_in(title, &files))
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
            .filter(|title| confirmed.contains(&title.id))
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

/// A disc whose stream files are still arriving: its navigation files as
/// [`StoredNavigation`] has them, and the stream files that are here.
struct ArrivingDisc<'a> {
    stored: StoredNavigation<'a>,
    streams: StreamsHere<'a>,
    /// The stream file last read, so reading one in pieces opens it once.
    open: Option<(String, std::fs::File)>,
    /// The first stream file asked for that is not here.
    needs: Option<String>,
    deadline: std::time::Instant,
    lapsed: bool,
}

impl ArrivingDisc<'_> {
    fn check(&mut self) -> io::Result<()> {
        self.lapsed |= std::time::Instant::now() >= self.deadline;
        if self.lapsed {
            return Err(io::ErrorKind::TimedOut.into());
        }
        if self.needs.is_some() {
            return Err(io::ErrorKind::NotFound.into());
        }
        Ok(())
    }
}

impl DiscFolder for ArrivingDisc<'_> {
    fn list(&mut self, dir: &str) -> io::Result<Vec<DiscFolderEntry>> {
        self.check()?;
        let mut children = self.stored.list(dir)?;
        // A DVD's menu files with nothing to choose from are not fetched. The
        // disc is read as one without them, so the menus that are here are.
        if let StreamsHere::Ahead(clips) = self.streams {
            children.retain(|child| {
                let path = format!("{dir}/{}", child.name);
                !is_dvd_menu(&path) || clips.iter().any(|(clip, _)| clip.path == path)
            });
        }
        Ok(children)
    }

    fn read_at(&mut self, file: &str, offset: u64, buf: &mut [u8]) -> io::Result<usize> {
        self.check()?;
        let is_stream = self
            .stored
            .listing
            .files
            .iter()
            .any(|listed| listed.path == file && !listed.navigation);
        if !is_stream {
            return self.stored.read_at(file, offset, buf);
        }
        let arrived = match self.streams {
            StreamsHere::Read(arrived) => arrived,
            StreamsHere::Ahead(clips) => {
                let Some((_, bytes)) = clips.iter().find(|(clip, _)| clip.path == file) else {
                    self.needs = Some(file.to_owned());
                    return Err(io::ErrorKind::NotFound.into());
                };
                let rest = usize::try_from(offset)
                    .ok()
                    .and_then(|at| bytes.get(at..))
                    .unwrap_or_default();
                let count = buf.len().min(rest.len());
                buf[..count].copy_from_slice(&rest[..count]);
                return Ok(count);
            }
        };
        if self.open.as_ref().is_none_or(|(open, _)| open != file) {
            // One that moved since it was looked up is not here either.
            let Some(handle) = arrived.get(file).and_then(|path| {
                Disk::process()
                    .open_blocking(path, scryer_disk::Open::read())
                    .ok()
            }) else {
                self.needs = Some(file.to_owned());
                return Err(io::ErrorKind::NotFound.into());
            };
            self.open = Some((file.to_owned(), handle));
        }
        let Some((_, handle)) = self.open.as_mut() else {
            return Err(io::ErrorKind::NotFound.into());
        };
        handle.seek(SeekFrom::Start(offset))?;
        handle.read(buf)
    }
}

/// What a title plays that its read does not leave known good, each file
/// once and in play order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TitleDoubts {
    /// Files with damage the reader reported.
    pub reported: Vec<String>,
    /// Files two attempts at the read got different bytes of.
    pub differing: Vec<String>,
    /// Files the reader reported nothing wrong with and cannot vouch for.
    pub unvouched: Vec<String>,
}

impl TitleDoubts {
    /// Why the title is held for its files, and which; `None` when nothing
    /// keeps it. A title has one reason at a time, the gravest: reported
    /// damage is known loss, two readings that differ prove one of them
    /// wrong, and nothing is said against an unvouched file. Accepting the
    /// read accepts all of the title's files, so a hold for damage also names
    /// those two attempts differ on. Only unvouched files can have been
    /// `accepted_ahead`.
    pub fn hold(self, accepted_ahead: bool) -> Option<(refusal::OpticalReason, Vec<String>)> {
        if !self.reported.is_empty() {
            let files = self.reported.into_iter().chain(self.differing).collect();
            Some((refusal::OpticalReason::DiscUnreadable, files))
        } else if !self.differing.is_empty() {
            Some((refusal::OpticalReason::ReadsDisagree, self.differing))
        } else if !self.unvouched.is_empty() && !accepted_ahead {
            Some((refusal::OpticalReason::ReadUnvouched, self.unvouched))
        } else {
            None
        }
    }
}

/// The stream files a read delivered that are not known whole, by their path
/// in the navigation listing, matched to the titles that
/// play them as [`title_bytes`] matches a title's files: without regard to
/// ASCII case. Built once per queueing; one entry per unreadable file.
pub struct UnreadableFiles<'a> {
    by_upper: HashMap<String, OpticalUnreadableFile>,
    /// Every file the disc lists, so a title's file is found and named as
    /// the disc names it.
    listed: DiscFiles<'a>,
}

impl<'a> UnreadableFiles<'a> {
    /// The `files` the read does not vouch for, among the disc's files
    /// `listed`, each with its length.
    pub fn new(
        files: Vec<OpticalUnreadableFile>,
        listed: impl IntoIterator<Item = (&'a str, u64)>,
    ) -> Self {
        Self {
            by_upper: files
                .into_iter()
                .map(|file| (file.path.to_ascii_uppercase(), file))
                .collect(),
            listed: DiscFiles::new(listed),
        }
    }

    /// The files the disc title `disc_title_id` plays that are not known
    /// good. Every file the title plays is at least unvouched when `every`
    /// is set: a reader that cannot tell which bytes it could not read, as
    /// MakeMKV, leaves none of the title's files known good. A read of
    /// chosen titles names a title by its own id: damage reported for it is
    /// in every file it plays. None when the disc has no such title.
    pub fn played_by(&self, disc: &DiscMetadata, disc_title_id: &str, every: bool) -> TitleDoubts {
        use OpticalFileDoubt::{ReadsDisagree, Reported, Unvouched};
        let mut doubts = TitleDoubts::default();
        let Some(title) = disc.titles.iter().find(|title| title.id == disc_title_id) else {
            return doubts;
        };
        let whole = self
            .by_upper
            .get(&disc_title_id.to_ascii_uppercase())
            .map(|file| file.doubt);
        for played in self.listed.names(disc, title) {
            let own = self.by_upper.get(&played.to_ascii_uppercase());
            let doubt = match (whole, own.map(|file| file.doubt)) {
                (Some(Reported), _) | (_, Some(Reported)) => Reported,
                (Some(ReadsDisagree), _) | (_, Some(ReadsDisagree)) => ReadsDisagree,
                (Some(Unvouched), _) | (_, Some(Unvouched)) => Unvouched,
                (None, None) if every => Unvouched,
                (None, None) => continue,
            };
            let path = own.map_or(played, |file| file.path.clone());
            match doubt {
                Reported => doubts.reported.push(path),
                ReadsDisagree => doubts.differing.push(path),
                Unvouched => doubts.unvouched.push(path),
            }
        }
        doubts
    }
}

#[cfg(test)]
#[path = "titles_tests.rs"]
pub(crate) mod tests;
