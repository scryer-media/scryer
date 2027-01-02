//! Comparing what a disc's titles play, segment by segment.

use std::collections::{HashMap, HashSet};

use scryer_media_types::{DiscSegment, DiscTitle};

/// How far two clip times may differ and still be the same time, in
/// seconds: playlists round their ticks.
pub(crate) const SAME_TIME_SECONDS: f64 = 0.05;

/// Whether two segments play the same part of the same clip.
pub(crate) fn same_segment(a: &DiscSegment, b: &DiscSegment) -> bool {
    a.path == b.path
        && a.angle == b.angle
        && (a.in_seconds - b.in_seconds).abs() < SAME_TIME_SECONDS
        && (a.out_seconds - b.out_seconds).abs() < SAME_TIME_SECONDS
}

/// The fewest titles of a DVD's title set that end with a cell for it to be
/// no part of what each of them shows.
const FILLER_TITLES: usize = 3;

/// The cells that every whole title of a DVD's title set among `titles` ends
/// with, by path: a moment of nothing the disc plays after each of them.
/// Told by the sectors alone, never by their length, and only when three
/// titles or more share it. A title of one cell shows that cell, so it says
/// nothing of how the others end.
pub(crate) fn filler_endings<'a>(titles: &[&'a DiscTitle]) -> HashSet<&'a str> {
    // Each title set's one ending, while its titles agree, and how many do.
    let mut endings: HashMap<&str, (Option<&'a str>, usize)> = HashMap::new();
    for title in titles.iter().filter(|title| title.part_of.is_none()) {
        let [_, .., last] = title.segments.as_slice() else {
            continue;
        };
        if last.dvd_cell.is_none() {
            continue;
        }
        let set = last.path.split('#').next().unwrap_or(&last.path);
        let (ending, count) = endings.entry(set).or_insert((Some(last.path.as_str()), 0));
        if *ending != Some(last.path.as_str()) {
            *ending = None;
        }
        *count += 1;
    }
    endings
        .into_values()
        .filter(|(_, count)| *count >= FILLER_TITLES)
        .filter_map(|(ending, _)| ending)
        .collect()
}

/// What `title` plays without the filler cell it ends with: one of `filler`
/// ([`filler_endings`]) in another video object than the cell before it.
pub(crate) fn without_filler<'a>(
    title: &'a DiscTitle,
    filler: &HashSet<&str>,
) -> &'a [DiscSegment] {
    let object = |segment: &DiscSegment| segment.dvd_cell.map(|cell| cell.vob_id);
    match title.segments.as_slice() {
        [played @ .., last]
            if filler.contains(last.path.as_str())
                && played
                    .last()
                    .is_some_and(|before| object(before) != object(last)) =>
        {
            played
        }
        all => all,
    }
}
