//! Titles made of a run of whole chapters of another title, for discs that
//! hold several episodes in one title. Such a title plays the parent's own
//! cells (DVD) or play items (Blu-ray) of those chapters, so everything that
//! handles a disc title handles it too: no finished file is ever cut.
//!
//! Where a title may be cut comes from the disc's own structure alone; no
//! length is ever consulted.

use std::collections::HashSet;
use std::ops::Range;

use scryer_domain::{DiscTitleId, OpticalChapterCut, OpticalPieceReason};
use scryer_media_types::{
    Chapter, DiscMetadata, DiscSegment, DiscSubpath, DiscTitle, DiscTitlePart,
};

use super::disc_selection::is_dvd;

/// How far a chapter's start may be from a cell's and still be that cell's
/// start, in seconds: both are sums of the same playback times.
pub(crate) const SAME_START_SECONDS: f64 = 0.0005;

/// Where one chapter of a title starts.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ChapterStart {
    /// The chapter, from 1.
    pub(crate) number: u32,
    /// On the title's timeline.
    pub(crate) start_seconds: f64,
    /// The first segment the chapter plays, or why the title cannot be cut
    /// there.
    pub(crate) segment: Result<usize, OpticalPieceReason>,
    pub(crate) cut: OpticalChapterCut,
}

/// How long each of the title's segments plays, in seconds: a DVD cell's
/// listed playback time, a Blu-ray play item's own ticks.
fn segment_seconds(title: &DiscTitle) -> impl Iterator<Item = f64> {
    title.segments.iter().enumerate().map(|(at, segment)| {
        title
            .play_items
            .get(at)
            .map_or(segment.out_seconds - segment.in_seconds, |item| {
                f64::from(item.out_time_45k.saturating_sub(item.in_time_45k)) / 45_000.0
            })
            .max(0.0)
    })
}

/// Whether the segment at `at` begins the title, a video object other than
/// the one before it, or a play item.
pub(crate) fn begins_video_object(title: &DiscTitle, at: usize) -> bool {
    let vob = |at: usize| title.segments.get(at)?.dvd_cell.map(|cell| cell.vob_id);
    let Some(before) = at.checked_sub(1) else {
        return true;
    };
    match (vob(before), vob(at)) {
        // Id 0 is a cell the disc names no video object for.
        (Some(before), Some(own)) => own != 0 && before != 0 && before != own,
        _ => true,
    }
}

/// Whether the disc plays on from the segment before the one at `at` without
/// a break: a DVD cell with the seamless flag, a Blu-ray play item joined as
/// one stream with the item before it.
pub(crate) fn joined_seamlessly(title: &DiscTitle, at: usize) -> bool {
    /// The connection conditions of a play item that goes on from the one
    /// before it.
    const SEAMLESS: std::ops::RangeInclusive<u8> = 5..=6;
    at > 0
        && title.segments.get(at).is_some_and(|segment| {
            match (segment.dvd_cell, title.play_items.get(at)) {
                (Some(cell), _) => cell.seamless,
                (None, Some(item)) => SEAMLESS.contains(&item.connection_condition),
                (None, None) => false,
            }
        })
}

/// Where the video object or play item that the segment at `from` is in
/// ends: the first segment after it that begins another, or the title's end.
pub(crate) fn video_object_end(title: &DiscTitle, from: usize) -> usize {
    (from + 1..title.segments.len())
        .find(|at| begins_video_object(title, *at))
        .unwrap_or(title.segments.len())
}

/// Whether the title is a run of another title's chapters.
pub(crate) fn is_chapter_piece(title: &DiscTitle) -> bool {
    title.part_of.is_some() && matches!(DiscTitleId::parse(&title.id), DiscTitleId::Chapters { .. })
}

/// Where each chapter of `title` starts, in chapter order. A DVD chapter
/// starts at a cell; a Blu-ray title can be cut at a chapter only where the
/// chapter starts a play item.
pub(crate) fn chapter_starts(disc: &DiscMetadata, title: &DiscTitle) -> Vec<ChapterStart> {
    let mut starts = Vec::with_capacity(title.segments.len());
    let mut at = 0.0;
    for seconds in segment_seconds(title) {
        starts.push(at);
        at += seconds;
    }
    title
        .chapters
        .iter()
        .zip(1u32..)
        .map(|(chapter, number)| {
            let start = chapter.start_seconds;
            let segment = if title.angle_count > 1 {
                Err(OpticalPieceReason::MultiAngle)
            } else {
                let from = starts.partition_point(|at| *at < start - SAME_START_SECONDS);
                let to = starts.partition_point(|at| *at <= start + SAME_START_SECONDS);
                match to.saturating_sub(from) {
                    1 => Ok(from),
                    0 if !is_dvd(disc) => Err(OpticalPieceReason::CutInsideClip),
                    _ => Err(OpticalPieceReason::StartUnclear),
                }
            };
            ChapterStart {
                number,
                start_seconds: start,
                cut: match segment {
                    Ok(at) if begins_video_object(title, at) => OpticalChapterCut::Clean,
                    Ok(_) => OpticalChapterCut::InsideVideoObject,
                    Err(_) => OpticalChapterCut::NotPossible,
                },
                segment,
            }
        })
        .collect()
}

/// The segments chapters `first` to `last` of a title play, by where its
/// chapters start.
fn chapter_segments(
    title: &DiscTitle,
    starts: &[ChapterStart],
    first: u32,
    last: u32,
) -> Result<Range<usize>, OpticalPieceReason> {
    let chapter = |number: u32| starts.get((number as usize).checked_sub(1)?);
    let (Some(from), Some(_)) = (chapter(first), chapter(last)) else {
        return Err(OpticalPieceReason::RangeInvalid);
    };
    if first > last {
        return Err(OpticalPieceReason::RangeInvalid);
    }
    let from = from.segment?;
    let to = match last.checked_add(1).and_then(chapter) {
        Some(next) => next.segment?,
        None => title.segments.len(),
    };
    if from >= to {
        return Err(OpticalPieceReason::StartUnclear);
    }
    Ok(from..to)
}

/// The title that is chapters `first` to `last` of the disc title `parent`,
/// counted from 1: the parent's cells or play items of those chapters, with
/// its streams, palette and report, and its chapters counted from zero. A
/// part of a title is not divided again.
pub(crate) fn chapter_piece(
    disc: &DiscMetadata,
    parent: &str,
    first: u32,
    last: u32,
) -> Result<DiscTitle, OpticalPieceReason> {
    let title = disc
        .titles
        .iter()
        .find(|title| title.id == parent && title.part_of.is_none())
        .ok_or(OpticalPieceReason::RangeInvalid)?;
    let played = chapter_segments(title, &chapter_starts(disc, title), first, last)?;
    let own = title
        .chapters
        .get((first as usize).saturating_sub(1)..last as usize)
        .ok_or(OpticalPieceReason::RangeInvalid)?;
    let begins = own.first().map_or(0.0, |chapter| chapter.start_seconds);
    let chapters = own
        .iter()
        .zip(1u32..)
        .map(|(chapter, number)| Chapter {
            id: number.to_string(),
            title: chapter.title.clone(),
            start_seconds: (chapter.start_seconds - begins).max(0.0),
            end_seconds: chapter.end_seconds.map(|end| (end - begins).max(0.0)),
        })
        .collect();
    // A path that plays one clip beside each play item plays those beside
    // the piece's items; any other plays as it does beside the whole title.
    let subpaths = title
        .subpaths
        .iter()
        .map(|path| DiscSubpath {
            kind: path.kind,
            clips: path
                .clips
                .get(played.clone())
                .filter(|_| path.clips.len() == title.segments.len())
                .unwrap_or(&path.clips)
                .to_vec(),
        })
        .collect();
    Ok(DiscTitle {
        id: DiscTitleId::Chapters {
            parent: title.id.clone(),
            first,
            last,
        }
        .to_string(),
        aliases: Vec::new(),
        duration_seconds: Some(
            segment_seconds(title)
                .skip(played.start)
                .take(played.len())
                .sum(),
        ),
        angle_count: title.angle_count,
        segments: title
            .segments
            .get(played.clone())
            .unwrap_or_default()
            .to_vec(),
        play_items: title.play_items.get(played).unwrap_or_default().to_vec(),
        stream_tables: title.stream_tables.clone(),
        subpaths,
        extension_data: title.extension_data.clone(),
        extension_data_unreadable: title.extension_data_unreadable,
        chapters,
        streams: title.streams.clone(),
        subpicture_palette: title.subpicture_palette.clone(),
        report: title.report.clone(),
        dvd_entry_guards: title.dvd_entry_guards.clone(),
        part_of: Some(DiscTitlePart {
            title_id: title.id.clone(),
            item: first.saturating_sub(1),
        }),
    })
}

/// Give `disc` a title for each of `ids` that names a run of a title's
/// chapters and is not among its titles yet. The ids no title can be made
/// of are returned, each with why; the disc's own titles stay as they are.
/// Every place that takes a disc title by its id calls this right after
/// reading the disc, so part of a title is found like any other title.
pub(crate) fn add_named_pieces<'a>(
    disc: &mut DiscMetadata,
    ids: impl IntoIterator<Item = &'a str>,
) -> Vec<(String, OpticalPieceReason)> {
    let mut refused = Vec::new();
    let mut known: Option<HashSet<String>> = None;
    for id in ids {
        let DiscTitleId::Chapters {
            parent,
            first,
            last,
        } = DiscTitleId::parse(id)
        else {
            continue;
        };
        let known =
            known.get_or_insert_with(|| disc.titles.iter().map(|title| title.id.clone()).collect());
        if !known.insert(id.to_owned()) {
            continue;
        }
        match chapter_piece(disc, &parent, first, last) {
            Ok(piece) => disc.titles.push(piece),
            Err(reason) => refused.push((id.to_owned(), reason)),
        }
    }
    refused
}

/// The segments the parent plays right after the last one of `piece`; none
/// for a title that is no run of chapters.
pub(crate) fn segments_after<'a>(disc: &'a DiscMetadata, piece: &DiscTitle) -> &'a [DiscSegment] {
    let DiscTitleId::Chapters {
        parent,
        first,
        last,
    } = DiscTitleId::parse(&piece.id)
    else {
        return &[];
    };
    disc.titles
        .iter()
        .find(|title| title.id == parent)
        .and_then(|title| {
            let played = chapter_segments(title, &chapter_starts(disc, title), first, last).ok()?;
            title.segments.get(played.end..)
        })
        .unwrap_or_default()
}

#[cfg(test)]
#[path = "disc_pieces_tests.rs"]
pub(crate) mod tests;
