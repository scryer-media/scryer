//! Which bytes of which of a disc's files a title plays: the one place a
//! title's segments, or a menu page's background, are matched to files. A
//! Blu-ray play item plays a range of its own clip file. A DVD cell names
//! sectors of its title set, whose video lies in up to nine numbered files
//! taken as one.

use std::collections::{BTreeMap, HashMap};

use scryer_media_types::{DiscMetadata, DiscSegment, DiscTitle, DvdCell};

use super::disc_pieces;

/// The bytes of a DVD sector.
pub(crate) const DVD_SECTOR: u64 = 2048;

/// The most sectors read past a cut inside a DVD video object: one second at
/// a DVD's highest rate (10.08 Mbit/s), the longest its sound may lie behind
/// the picture it belongs to.
const READ_PAST_SECTORS: u32 = 616;

/// A stretch of one of the disc's files, named as it was listed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct FileRange<'a> {
    pub(crate) path: &'a str,
    pub(crate) offset: u64,
    pub(crate) length: u64,
}

/// The files of a disc as listed, found by path without regard to case.
#[derive(Debug, Default)]
pub(crate) struct DiscFiles<'a> {
    by_path: HashMap<String, (&'a str, u64)>,
    /// Each DVD title set's title video files, by their number in the set.
    sets: HashMap<u8, BTreeMap<u8, (&'a str, u64)>>,
}

impl<'a> DiscFiles<'a> {
    /// The disc's `files`, each with its length; full disc paths, or the
    /// names in a DVD's one folder.
    pub(crate) fn new(files: impl IntoIterator<Item = (&'a str, u64)>) -> Self {
        let mut listed = Self::default();
        for (path, length) in files {
            let upper = path.to_ascii_uppercase();
            if let Some((set, number)) = title_video_file(&upper) {
                listed
                    .sets
                    .entry(set)
                    .or_default()
                    .insert(number, (path, length));
            }
            listed.by_path.insert(upper, (path, length));
        }
        listed
    }

    /// What `segment`, the title's play item `at`, plays; `None` when the
    /// files listed do not hold all of it.
    pub(crate) fn of_segment(
        &self,
        title: &DiscTitle,
        at: usize,
        segment: &DiscSegment,
    ) -> Option<Vec<FileRange<'a>>> {
        if let Some(cell) = segment.dvd_cell {
            return self.of_sectors(
                dvd_title_set(&segment.path)?,
                cell.first_sector,
                cell.last_sector,
            );
        }
        let (path, listed) = *self.by_path.get(&segment.path.to_ascii_uppercase())?;
        let item = title.play_items.get(at);
        let offset = item.and_then(|item| item.byte_offset).unwrap_or(0);
        Some(vec![FileRange {
            path,
            offset,
            length: item
                .and_then(|item| item.byte_length)
                .unwrap_or_else(|| listed.saturating_sub(offset)),
        }])
    }

    /// Where sectors `first` to `last` of the DVD title set `set` lie, in
    /// order, across its files; `None` when the files end before `last`.
    pub(crate) fn of_sectors(&self, set: u8, first: u32, last: u32) -> Option<Vec<FileRange<'a>>> {
        sector_ranges(self.sets.get(&set)?.values().copied(), first, last)
    }

    /// What the clip of a menu page's background plays: a clip file whole on
    /// a Blu-ray, a run of a menu file's sectors (`path#first-last`) on a
    /// DVD; `None` when the file listed does not hold all of it.
    pub(crate) fn of_background(&self, clip: &str) -> Option<FileRange<'a>> {
        let listed = |path: &str| self.by_path.get(&path.to_ascii_uppercase()).copied();
        let Some((path, run)) = clip.split_once('#') else {
            let (path, length) = listed(clip)?;
            return Some(FileRange {
                path,
                offset: 0,
                length,
            });
        };
        let (first, last) = run.split_once('-')?;
        sector_ranges([listed(path)?], first.parse().ok()?, last.parse().ok()?)?.pop()
    }

    /// Everything `title` of `disc` plays and the copy reads, in the order
    /// it plays, stretches that meet in one file as one; `None` when a file
    /// is not listed or too short.
    pub(crate) fn of_title(
        &self,
        disc: &DiscMetadata,
        title: &DiscTitle,
    ) -> Option<Vec<FileRange<'a>>> {
        let mut ranges: Vec<FileRange<'a>> = Vec::with_capacity(title.segments.len());
        let mut add = |found: Vec<FileRange<'a>>| {
            for range in found {
                match ranges.last_mut() {
                    Some(last)
                        if last.path == range.path && last.offset + last.length == range.offset =>
                    {
                        last.length += range.length;
                    }
                    _ => ranges.push(range),
                }
            }
        };
        for (at, segment) in title.segments.iter().enumerate() {
            add(self.of_segment(title, at, segment)?);
        }
        if let Some(segment) = title.segments.last()
            && let Some(cell) = segment.dvd_cell
        {
            let past = sectors_read_past(disc, title);
            if past > 0 {
                let first = cell.last_sector.checked_add(1)?;
                let last = cell.last_sector.checked_add(past)?;
                add(self.of_sectors(dvd_title_set(&segment.path)?, first, last)?);
            }
        }
        Some(ranges)
    }

    /// The files `title` of `disc` plays, each once, as listed. A DVD title
    /// whose cells the files do not hold is taken to play every file of its
    /// set; a clip that is not listed is named as the title names it.
    pub(crate) fn names(&self, disc: &DiscMetadata, title: &DiscTitle) -> Vec<String> {
        let mut names: Vec<String> = Vec::new();
        let mut seen = std::collections::HashSet::new();
        if let Some(ranges) = self.of_title(disc, title) {
            names.extend(
                ranges
                    .iter()
                    .filter(|range| seen.insert(range.path))
                    .map(|range| range.path.to_owned()),
            );
            return names;
        }
        let mut seen = std::collections::HashSet::new();
        for segment in &title.segments {
            let set = segment
                .dvd_cell
                .and_then(|_| dvd_title_set(&segment.path))
                .and_then(|set| self.sets.get(&set));
            let own: Vec<&str> = match set {
                Some(files) => files.values().map(|(path, _)| *path).collect(),
                None => vec![
                    self.by_path
                        .get(&segment.path.to_ascii_uppercase())
                        .map_or(segment.path.as_str(), |(path, _)| *path),
                ],
            };
            for path in own {
                if seen.insert(path.to_ascii_uppercase()) {
                    names.push(path.to_owned());
                }
            }
        }
        names
    }
}

/// Where sectors `first` to `last` of `files`, taken as one in their order,
/// lie; `None` when the files end before `last`.
fn sector_ranges<'a>(
    files: impl IntoIterator<Item = (&'a str, u64)>,
    first: u32,
    last: u32,
) -> Option<Vec<FileRange<'a>>> {
    let from = u64::from(first) * DVD_SECTOR;
    let to = (u64::from(last) + 1) * DVD_SECTOR;
    let mut found = Vec::new();
    let mut begins = 0u64;
    let mut read = 0u64;
    for (path, length) in files {
        let ends = begins.saturating_add(length);
        let (start, end) = (from.max(begins), to.min(ends));
        if start < end {
            found.push(FileRange {
                path,
                offset: start - begins,
                length: end - start,
            });
            read += end - start;
        }
        begins = ends;
    }
    (!found.is_empty() && read == to.saturating_sub(from)).then_some(found)
}

/// How many sectors `cell` plays.
pub(crate) fn cell_sectors(cell: &DvdCell) -> u32 {
    cell.last_sector
        .checked_sub(cell.first_sector)
        .map_or(0, |more| more.saturating_add(1))
}

/// The title set and number of a DVD title video file, from its path in
/// upper case: 1 and 2 for `VIDEO_TS/VTS_01_2.VOB`. Number 0 is the set's
/// menu, which no title plays.
fn title_video_file(upper: &str) -> Option<(u8, u8)> {
    let name = upper.rsplit('/').next()?;
    let (set, number) = name
        .strip_prefix("VTS_")?
        .strip_suffix(".VOB")?
        .split_once('_')?;
    let number: u8 = number.parse().ok()?;
    (set.len() == 2 && (1..=9).contains(&number)).then_some((set.parse().ok()?, number))
}

/// The title set a DVD segment's path names: 1 for
/// `VIDEO_TS/VTS_01_TITLE.VOB#0-99`.
pub(crate) fn dvd_title_set(path: &str) -> Option<u8> {
    let name = path.split('#').next()?.rsplit('/').next()?;
    let (vts, rest) = name.split_once('_')?;
    vts.eq_ignore_ascii_case("VTS")
        .then(|| rest.split('_').next()?.parse().ok())
        .flatten()
}

/// The longest a cell is taken to run on past its own end time: one
/// second, several times the longest group of pictures a DVD holds. A
/// longer stretch is the disc's own gap.
pub(crate) const DVD_CELL_RUN_ON_90K: u32 = 90_000;

/// Whether `cell` plays on from `before` as one stretch of one video object:
/// the next sectors, on an unbroken clock (as far as its times were read).
/// The disc need not mark the join seamless; without a video object id
/// nothing else says the two belong together.
///
/// A cell's end time can fall a little short of the next cell's start
/// while the stream runs on between them: the pictures shown there are
/// coded with the next cell. That is still one clock.
pub(crate) fn plays_on(before: &DvdCell, cell: &DvdCell) -> bool {
    let one_clock = match (before.end_90k, cell.start_90k) {
        (Some(end), Some(start)) => start
            .checked_sub(end)
            .is_some_and(|on| on <= DVD_CELL_RUN_ON_90K),
        (None, None) => true,
        (Some(_), None) | (None, Some(_)) => false,
    };
    before.vob_id == cell.vob_id
        && (cell.vob_id != 0 || cell.seamless)
        && before.last_sector.checked_add(1) == Some(cell.first_sector)
        && one_clock
        && !cell.stc_discontinuity
}

/// How many sectors the copy of `title` reads past its last cell, for the
/// sound of its last moments. Only a title cut off inside a video object
/// reads any, and only sectors of that video object.
pub(crate) fn sectors_read_past(disc: &DiscMetadata, title: &DiscTitle) -> u32 {
    let Some(mut before) = title.segments.last().and_then(|segment| segment.dvd_cell) else {
        return 0;
    };
    let mut past = 0u32;
    for segment in disc_pieces::segments_after(disc, title) {
        match segment.dvd_cell {
            Some(cell) if past < READ_PAST_SECTORS && plays_on(&before, &cell) => {
                past = past.saturating_add(cell_sectors(&cell));
                before = cell;
            }
            _ => break,
        }
    }
    past.min(READ_PAST_SECTORS)
}

#[cfg(test)]
#[path = "disc_files_tests.rs"]
mod tests;
