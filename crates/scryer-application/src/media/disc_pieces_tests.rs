use scryer_media_types::{
    DiscPlayItem, DvdCell, ProbeReport, ProbeStatus, StreamDetail, StreamKind, StreamMetadata,
};

use super::*;

/// What each episode's clock starts at, on the 90 kHz clock.
pub(crate) const CLOCK_START: u32 = 25_257;
/// How long each episode cell plays.
pub(crate) const CELL_SECONDS: u32 = 282;
/// The sectors of each episode cell.
pub(crate) const CELL_SECTORS: u32 = 1000;

pub(crate) fn cell(
    sectors: (u32, u32),
    vob_id: u16,
    cell_id: u8,
    start_90k: u32,
    seconds: f64,
) -> DiscSegment {
    DiscSegment {
        path: format!("VIDEO_TS/VTS_01_TITLE.VOB#{}-{}", sectors.0, sectors.1),
        out_seconds: seconds,
        angle: 1,
        dvd_cell: Some(DvdCell {
            first_sector: sectors.0,
            last_sector: sectors.1,
            last_unit_sector: sectors.1,
            vob_id,
            cell_id,
            seamless: cell_id > 1,
            stc_discontinuity: cell_id == 1,
            start_90k: Some(start_90k),
            end_90k: Some(start_90k + (seconds * 90_000.0).round() as u32),
        }),
        ..Default::default()
    }
}

/// The half-second cell every title of the set ends with: twelve frames.
pub(crate) fn filler() -> DiscSegment {
    cell((0, 3), 1, 1, CLOCK_START, 0.48)
}

/// The five cells of episode `nth` (from 0): one video object, its clock
/// starting over.
pub(crate) fn episode_cells(nth: u32) -> Vec<DiscSegment> {
    (0..5)
        .map(|at| {
            let first = 4 + (nth * 5 + at) * CELL_SECTORS;
            cell(
                (first, first + CELL_SECTORS - 1),
                nth as u16 + 2,
                at as u8 + 1,
                CLOCK_START + at * CELL_SECONDS * 90_000,
                f64::from(CELL_SECONDS),
            )
        })
        .collect()
}

/// A title of these cells, with a chapter at the start of each.
pub(crate) fn title_of(id: &str, segments: Vec<DiscSegment>) -> DiscTitle {
    let stream = |kind, codec: &str, id: &str, language: Option<&str>| StreamDetail {
        kind,
        codec: Some(codec.into()),
        width: (kind == StreamKind::Video).then_some(720),
        height: (kind == StreamKind::Video).then_some(480),
        language: language.map(str::to_owned),
        metadata: StreamMetadata {
            id: Some(id.into()),
            ..Default::default()
        },
        ..Default::default()
    };
    let mut duration = 0.0;
    let mut chapters: Vec<Chapter> = Vec::new();
    for (segment, number) in segments.iter().zip(1..) {
        let start = duration;
        duration += segment.out_seconds;
        chapters.push(Chapter {
            id: number.to_string(),
            start_seconds: start,
            end_seconds: Some(duration),
            ..Default::default()
        });
    }
    DiscTitle {
        id: id.into(),
        duration_seconds: Some(duration),
        angle_count: 1,
        segments,
        chapters,
        streams: vec![
            stream(StreamKind::Video, "mpeg2video", "00e0", None),
            stream(StreamKind::Audio, "ac3", "bd80", Some("en")),
            stream(StreamKind::Audio, "ac3", "bd81", Some("ja")),
            stream(StreamKind::Subtitle, "dvd_subtitle", "bd20", Some("en")),
        ],
        subpicture_palette: vec![0x0010_8080; 16],
        report: ProbeReport {
            status: ProbeStatus::Complete,
            ..Default::default()
        },
        ..Default::default()
    }
}

/// Title 1 of a DVD whose six episodes are one title: 32 chapters, each a
/// cell. Five cells per episode, each episode a video object of its own
/// whose clock starts where every other's does; then five seconds in video
/// object 8, and a filler cell in video object 1 that lies before all of
/// them. Cell 18 does not carry the seamless flag, though its video object,
/// sectors and clock go on from cell 17's.
pub(crate) fn six_episodes() -> DiscTitle {
    let mut segments: Vec<DiscSegment> = (0..6).flat_map(episode_cells).collect();
    segments[17].dvd_cell.as_mut().unwrap().seamless = false;
    segments.push(cell((30_004, 30_103), 8, 1, CLOCK_START, 5.0));
    segments.push(filler());
    title_of("1", segments)
}

pub(crate) fn dvd(titles: Vec<DiscTitle>) -> DiscMetadata {
    DiscMetadata {
        disc_type: "dvd".into(),
        titles,
        ..Default::default()
    }
}

/// Title set 1's files as a folder lists them. The first ends 66 sectors
/// into the second episode.
pub(crate) fn set_files() -> Vec<(String, u64)> {
    [
        ("VTS_01_0.IFO", 40),
        ("VTS_01_0.VOB", 90),
        ("VTS_01_1.VOB", 5_070),
        ("VTS_01_2.VOB", 10_000),
        ("VTS_01_3.VOB", 15_034),
        ("VTS_02_1.VOB", 500),
    ]
    .map(|(name, sectors)| (name.to_owned(), sectors * 2048))
    .to_vec()
}

/// A Blu-ray title of play items of these lengths, with chapters at
/// `chapters` seconds.
pub(crate) fn bluray(items: &[u32], chapters: &[f64]) -> DiscMetadata {
    let title = DiscTitle {
        id: "00001".into(),
        angle_count: 1,
        duration_seconds: Some(items.iter().map(|seconds| f64::from(*seconds)).sum()),
        segments: items
            .iter()
            .zip(10..)
            .map(|(seconds, clip)| DiscSegment {
                path: format!("BDMV/STREAM/{clip:05}.m2ts"),
                in_seconds: 600.0,
                out_seconds: 600.0 + f64::from(*seconds),
                angle: 1,
                ..Default::default()
            })
            .collect(),
        play_items: items
            .iter()
            .map(|seconds| DiscPlayItem {
                connection_condition: 1,
                stream_table: Some(0),
                in_time_45k: 27_000_000,
                out_time_45k: 27_000_000 + seconds * 45_000,
                ..Default::default()
            })
            .collect(),
        chapters: chapters
            .iter()
            .zip(1..)
            .map(|(start, number)| Chapter {
                id: number.to_string(),
                start_seconds: *start,
                ..Default::default()
            })
            .collect(),
        report: ProbeReport {
            status: ProbeStatus::Complete,
            ..Default::default()
        },
        ..Default::default()
    };
    DiscMetadata {
        disc_type: "bluray".into(),
        titles: vec![title],
        ..Default::default()
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn six_ranges_of_one_title_are_six_titles_of_their_own_cells() {
    let disc = dvd(vec![six_episodes()]);
    for nth in 0..6 {
        let first = nth * 5 + 1;
        let piece = chapter_piece(&disc, "1", first, first + 4).unwrap();
        assert_eq!(piece.id, format!("1.{first}-{}", first + 4));
        assert_eq!(
            piece.part_of,
            Some(DiscTitlePart {
                title_id: "1".into(),
                item: first - 1,
            })
        );
        assert_eq!(
            piece
                .segments
                .iter()
                .map(|segment| segment.path.clone())
                .collect::<Vec<_>>(),
            episode_cells(nth)
                .iter()
                .map(|segment| segment.path.clone())
                .collect::<Vec<_>>()
        );
        assert_eq!(piece.duration_seconds, Some(1410.0));
        assert_eq!(
            piece
                .chapters
                .iter()
                .map(|chapter| (
                    chapter.id.as_str(),
                    chapter.start_seconds,
                    chapter.end_seconds
                ))
                .collect::<Vec<_>>(),
            [
                ("1", 0.0, Some(282.0)),
                ("2", 282.0, Some(564.0)),
                ("3", 564.0, Some(846.0)),
                ("4", 846.0, Some(1128.0)),
                ("5", 1128.0, Some(1410.0)),
            ]
        );
        assert_eq!(piece.streams, disc.titles[0].streams);
        assert_eq!(piece.subpicture_palette.len(), 16);
        assert_eq!(piece.report.status, ProbeStatus::Complete);
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_chapter_that_starts_a_video_object_is_a_clean_cut() {
    let disc = dvd(vec![six_episodes()]);
    let starts = chapter_starts(&disc, &disc.titles[0]);
    assert_eq!(starts.len(), 32);
    for start in &starts {
        let clean = [1, 6, 11, 16, 21, 26, 31, 32].contains(&start.number);
        let expected = if clean {
            OpticalChapterCut::Clean
        } else {
            OpticalChapterCut::InsideVideoObject
        };
        assert_eq!(start.cut, expected, "chapter {}", start.number);
        assert_eq!(start.segment, Ok(start.number as usize - 1));
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_range_the_title_does_not_have_is_refused() {
    let disc = dvd(vec![six_episodes()]);
    for (parent, first, last) in [
        ("1", 0, 3),
        ("1", 6, 5),
        ("1", 30, 33),
        ("1", 33, 33),
        ("1", 1, u32::MAX),
        ("2", 1, 5),
    ] {
        assert_eq!(
            chapter_piece(&disc, parent, first, last).unwrap_err(),
            OpticalPieceReason::RangeInvalid,
            "{parent}.{first}-{last}"
        );
    }

    // A part of a title is not divided again.
    let mut disc = disc;
    assert!(add_named_pieces(&mut disc, ["1.6-10"]).is_empty());
    assert_eq!(
        chapter_piece(&disc, "1.6-10", 1, 2).unwrap_err(),
        OpticalPieceReason::RangeInvalid
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_title_with_angles_or_an_unclear_chapter_start_is_refused() {
    let mut angles = six_episodes();
    angles.angle_count = 2;
    let disc = dvd(vec![angles]);
    assert_eq!(
        chapter_piece(&disc, "1", 1, 5).unwrap_err(),
        OpticalPieceReason::MultiAngle
    );
    assert!(
        chapter_starts(&disc, &disc.titles[0])
            .iter()
            .all(|start| start.cut == OpticalChapterCut::NotPossible)
    );

    // Two cells start where chapter 6 does: the first of them plays nothing.
    let mut doubled = six_episodes();
    let mut nothing = doubled.segments[5].clone();
    nothing.out_seconds = 0.0;
    doubled.segments.insert(5, nothing);
    // Chapter 12 starts at no cell.
    doubled.chapters[11].start_seconds += 1.0;
    let disc = dvd(vec![doubled]);
    for (first, last) in [(6, 10), (1, 5), (12, 15), (7, 11)] {
        assert_eq!(
            chapter_piece(&disc, "1", first, last).unwrap_err(),
            OpticalPieceReason::StartUnclear,
            "{first}-{last}"
        );
    }
    assert!(chapter_piece(&disc, "1", 13, 15).is_ok());
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_bluray_range_is_cut_only_where_play_items_meet() {
    // Two episodes of two play items each; the third chapter lies inside
    // the second item.
    let disc = bluray(&[600, 700, 800, 500], &[0.0, 600.0, 900.0, 1300.0, 2100.0]);
    let first = chapter_piece(&disc, "00001", 1, 3).unwrap();
    assert_eq!(first.id, "00001.1-3");
    assert_eq!(first.segments, disc.titles[0].segments[..2]);
    assert_eq!(first.play_items, disc.titles[0].play_items[..2]);
    assert_eq!(first.duration_seconds, Some(1300.0));
    let second = chapter_piece(&disc, "00001", 4, 5).unwrap();
    assert_eq!(second.segments, disc.titles[0].segments[2..]);
    assert_eq!(
        second
            .chapters
            .iter()
            .map(|chapter| chapter.start_seconds)
            .collect::<Vec<_>>(),
        [0.0, 800.0]
    );
    for (from, to) in [(3, 5), (1, 2)] {
        assert_eq!(
            chapter_piece(&disc, "00001", from, to).unwrap_err(),
            OpticalPieceReason::CutInsideClip
        );
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn named_pieces_are_added_once_and_the_rest_come_back_with_their_reason() {
    let mut disc = dvd(vec![six_episodes()]);
    let refused = add_named_pieces(
        &mut disc,
        ["1", "1.6-10", "1.6-10", "1.4-2", "00001.2", "1.31-32"],
    );
    assert_eq!(
        refused,
        [("1.4-2".to_owned(), OpticalPieceReason::RangeInvalid)]
    );
    let ids = |disc: &DiscMetadata| {
        disc.titles
            .iter()
            .map(|title| title.id.clone())
            .collect::<Vec<_>>()
    };
    assert_eq!(ids(&disc), ["1", "1.6-10", "1.31-32"]);
    assert!(add_named_pieces(&mut disc, ["1.6-10"]).is_empty());
    assert_eq!(ids(&disc), ["1", "1.6-10", "1.31-32"]);
}
