use std::collections::HashSet;

use super::super::disc_pieces::add_named_pieces;
use super::super::disc_pieces::tests::{
    CELL_SECONDS, CELL_SECTORS, CLOCK_START, dvd, set_files, six_episodes, title_of,
};
use super::super::disc_selection::{DiscEvidence, film_title, remux};
use super::*;
use crate::transcoding::jobs::disc::DiscRemux;

/// The disc of six episodes with the titles `ids` name added to it.
fn disc_with(ids: &[&str]) -> DiscMetadata {
    let mut disc = dvd(vec![six_episodes()]);
    assert_eq!(add_named_pieces(&mut disc, ids.iter().copied()), []);
    disc
}

fn title<'a>(disc: &'a DiscMetadata, id: &str) -> &'a DiscTitle {
    disc.titles.iter().find(|title| title.id == id).unwrap()
}

fn copy_of(disc: &DiscMetadata, id: &str) -> DiscRemux {
    let choice = film_title(disc, &DiscEvidence::default(), Some(id)).unwrap();
    remux(disc, &choice, "/disc".into(), "VIDEO_TS", &set_files()).unwrap()
}

/// Each stretch the copy's items read, as the file, its first sector and
/// how many.
fn sectors(copy: &DiscRemux) -> Vec<Vec<(String, u64, u64)>> {
    copy.items
        .iter()
        .map(|item| {
            std::iter::once((item.clip_path.clone(), item.offset, item.length))
                .chain(
                    item.continued
                        .iter()
                        .map(|part| (part.clip_path.clone(), part.offset, part.length)),
                )
                .map(|(path, offset, length)| (path, offset / DVD_SECTOR, length / DVD_SECTOR))
                .collect()
        })
        .collect()
}

fn read(name: &str, first: u64, count: u64) -> (String, u64, u64) {
    (format!("VIDEO_TS/{name}"), first, count)
}

#[test]
fn each_episode_is_copied_from_its_own_sectors_and_clock() {
    let ids = [
        "1.1-5", "1.6-10", "1.11-15", "1.16-20", "1.21-25", "1.26-30",
    ];
    let disc = disc_with(&ids);
    let expected = [
        vec![read("VTS_01_1.VOB", 4, 5000)],
        // The second runs on into the set's next file.
        vec![
            read("VTS_01_1.VOB", 5004, 66),
            read("VTS_01_2.VOB", 0, 4934),
        ],
        vec![read("VTS_01_2.VOB", 4934, 5000)],
        // Cell 18 plays on from cell 17 though the disc does not mark the
        // join seamless: one stretch, not two.
        vec![
            read("VTS_01_2.VOB", 9934, 66),
            read("VTS_01_3.VOB", 0, 4934),
        ],
        vec![read("VTS_01_3.VOB", 4934, 5000)],
        vec![read("VTS_01_3.VOB", 9934, 5000)],
    ];
    for (id, expected) in ids.into_iter().zip(expected) {
        let copy = copy_of(&disc, id);
        assert_eq!(sectors(&copy), [expected], "{id}");
        let item = &copy.items[0];
        assert_eq!(item.in_45k, CLOCK_START / 2, "{id}");
        assert_eq!(
            item.out_45k,
            (CLOCK_START + 5 * CELL_SECONDS * 90_000) / 2,
            "{id}"
        );
        let cell = u64::from(CELL_SECONDS) * 45_000;
        assert_eq!(
            copy.chapters
                .iter()
                .map(|chapter| chapter.at_45k)
                .collect::<Vec<_>>(),
            [0, cell, 2 * cell, 3 * cell, 4 * cell],
            "{id}"
        );
    }
}

#[test]
fn a_cut_inside_a_video_object_reads_on_a_little_and_keeps_its_end() {
    let disc = disc_with(&["1.1-2", "1.3-5", "1.1-5"]);
    let copy = copy_of(&disc, "1.1-2");
    assert_eq!(
        sectors(&copy),
        [vec![read("VTS_01_1.VOB", 4, 2 * 1000 + 616)]]
    );
    // The clock the copy is cut at stays the title's own end.
    assert_eq!(
        copy.items[0].out_45k,
        (CLOCK_START + 2 * CELL_SECONDS * 90_000) / 2
    );
    // The rest of the video object ends it: nothing of the next one is read.
    assert_eq!(sectors_read_past(&disc, title(&disc, "1.3-5")), 0);
    assert_eq!(sectors_read_past(&disc, title(&disc, "1.1-5")), 0);
    assert_eq!(sectors_read_past(&disc, title(&disc, "1")), 0);
}

#[test]
fn reading_past_a_cut_stops_where_the_video_object_does() {
    // Cell 5 is the last of its video object and plays 100 sectors.
    let mut segments = six_episodes().segments;
    segments.truncate(10);
    let last = segments[4].dvd_cell.as_mut().unwrap();
    last.last_sector = last.first_sector + 99;
    last.last_unit_sector = last.last_sector;
    // The next video object lies right after it, on a clock that would go on.
    let end = last.last_sector;
    let clock = last.end_90k;
    let next = segments[5].dvd_cell.as_mut().unwrap();
    next.first_sector = end + 1;
    next.start_90k = clock;
    next.stc_discontinuity = false;
    let mut disc = dvd(vec![title_of("1", segments)]);
    assert_eq!(add_named_pieces(&mut disc, ["1.1-4"]), []);
    assert_eq!(sectors_read_past(&disc, title(&disc, "1.1-4")), 100);
}

#[test]
fn cells_join_only_within_one_video_object_on_one_clock() {
    let cells: Vec<DvdCell> = six_episodes()
        .segments
        .iter()
        .filter_map(|segment| segment.dvd_cell)
        .collect();
    assert!(plays_on(&cells[0], &cells[1]));
    // The seamless flag is not asked for inside a video object.
    assert!(!cells[17].seamless);
    assert!(plays_on(&cells[16], &cells[17]));
    assert!(!plays_on(&cells[4], &cells[5]), "another video object");
    let but = |change: fn(&mut DvdCell)| {
        let mut cell = cells[1];
        change(&mut cell);
        plays_on(&cells[0], &cell)
    };
    assert!(!but(|cell| cell.stc_discontinuity = true));
    assert!(!but(|cell| cell.first_sector += 1));
    // A start a little after the cell before ends is still its clock; one
    // before that end, or more than a second after it, is not.
    assert!(but(
        |cell| cell.start_90k = cell.start_90k.map(|at| at + 9_756)
    ));
    assert!(but(
        |cell| cell.start_90k = cell.start_90k.map(|at| at + 90_000)
    ));
    assert!(!but(
        |cell| cell.start_90k = cell.start_90k.map(|at| at + 90_001)
    ));
    assert!(!but(|cell| cell.start_90k = cell.start_90k.map(|at| at - 1)));
    assert!(!but(|cell| cell.start_90k = None));
    // With no video object ids only the seamless flag says cells belong
    // together.
    let mut unnamed = [cells[16], cells[17]];
    unnamed.iter_mut().for_each(|cell| cell.vob_id = 0);
    assert!(!plays_on(&unnamed[0], &unnamed[1]));
    unnamed[1].seamless = true;
    assert!(plays_on(&unnamed[0], &unnamed[1]));
}

#[test]
fn a_dvd_title_is_found_in_its_sets_files() {
    let disc = disc_with(&["1.1-5", "1.6-10", "1.1-2"]);
    let listed = set_files();
    let paths: Vec<(String, u64)> = listed
        .iter()
        .map(|(name, length)| (format!("video_ts/{}", name.to_lowercase()), *length))
        .collect();
    let files = DiscFiles::new(paths.iter().map(|(path, length)| (path.as_str(), *length)));
    let names = |id: &str| files.names(&disc, title(&disc, id));
    assert_eq!(names("1.1-5"), ["video_ts/vts_01_1.vob"]);
    assert_eq!(
        names("1.6-10"),
        ["video_ts/vts_01_1.vob", "video_ts/vts_01_2.vob"]
    );
    assert_eq!(names("1").len(), 3);
    let range = |path, first: u64, count: u64| FileRange {
        path,
        offset: first * DVD_SECTOR,
        length: count * DVD_SECTOR,
    };
    assert_eq!(
        files.of_title(&disc, title(&disc, "1.6-10")).unwrap(),
        [
            range("video_ts/vts_01_1.vob", 5004, 66),
            range("video_ts/vts_01_2.vob", 0, 4934),
        ]
    );
    // What is read past a cut belongs to what the title reads.
    assert_eq!(
        files.of_title(&disc, title(&disc, "1.1-2")).unwrap(),
        [range("video_ts/vts_01_1.vob", 4, 2616)]
    );

    // A file that ends before the title does: which of the set's files hold
    // it cannot be said, so it may be any.
    let short = DiscFiles::new([("VTS_01_1.VOB", 100 * DVD_SECTOR), ("VTS_02_1.VOB", 2048)]);
    assert_eq!(short.of_title(&disc, title(&disc, "1.1-5")), None);
    assert_eq!(short.names(&disc, title(&disc, "1.1-5")), ["VTS_01_1.VOB"]);
    assert!(DiscFiles::default().of_sectors(1, 0, 3).is_none());
}

#[test]
fn only_a_sets_title_video_files_are_its_numbered_ones() {
    let named: HashSet<Option<(u8, u8)>> = [
        "VIDEO_TS/VTS_01_1.VOB",
        "VTS_12_9.VOB",
        "VTS_01_0.VOB",
        "VTS_01_1.BUP",
        "VTS_1_1.VOB",
        "VTS_01_10.VOB",
        "VIDEO_TS.VOB",
    ]
    .map(title_video_file)
    .into();
    assert_eq!(named, HashSet::from([Some((1, 1)), Some((12, 9)), None]));
    assert_eq!(dvd_title_set("VIDEO_TS/VTS_07_TITLE.VOB#0-99"), Some(7));
    assert_eq!(dvd_title_set("BDMV/STREAM/00001.m2ts"), None);
    assert_eq!(u64::from(CELL_SECTORS), 1000);
}
