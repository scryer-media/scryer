use super::*;
use crate::media::disc_files::FileRange;
use scryer_transcode_link::navigation::{NavEntry, contents_required};

#[allow(
    dead_code,
    clippy::duplicate_mod,
    reason = "share the download tests' playlist and clip builders"
)]
#[path = "../lib_tests/authored_disc/disc_image.rs"]
pub(crate) mod authored;

const ID: &str = "6f1c2a1e-3b9d-4c0e-9a51-2f7d8e4b6a10";

/// The wire frame omits the contents of listing-only entries.
pub(crate) fn frame(files: &[(&str, Vec<u8>)]) -> Vec<u8> {
    let mut entries = Vec::new();
    let mut payload = Vec::new();
    for (path, data) in files {
        let digest = contents_required(path).unwrap().then(|| {
            payload.extend_from_slice(data);
            *blake3::hash(data).as_bytes()
        });
        entries.push(NavEntry {
            path: path.to_string(),
            length: data.len() as u64,
            blake3: digest,
            unread: None,
        });
    }
    let manifest = serde_json::to_vec(&entries).unwrap();
    let mut bytes = (manifest.len() as u32).to_be_bytes().to_vec();
    bytes.extend(manifest);
    bytes.extend(payload);
    bytes
}

/// One stream table per play item, offering AVC video on packet id 0x1011.
pub(crate) fn playlist(cuts: &[(&str, u32, u32)]) -> Vec<u8> {
    let mut bytes = authored::mpls(cuts);
    let items = bytes.split_off(50);
    let mut table = vec![0_u8; 14];
    table[2] = 1;
    table.extend([3, 1, 0x10, 0x11, 2, 0x1b, 0x61]);
    for item in items.as_chunks::<34>().0 {
        let body = &item[2..];
        bytes.extend(((body.len() + 2 + table.len()) as u16).to_be_bytes());
        bytes.extend_from_slice(body);
        bytes.extend((table.len() as u16).to_be_bytes());
        bytes.extend_from_slice(&table);
    }
    let length = (bytes.len() - 44) as u32;
    bytes[40..44].copy_from_slice(&length.to_be_bytes());
    bytes
}

/// A disc of one clip played whole by title 00002 and half by 00001.
pub(crate) fn disc() -> (Vec<(&'static str, Vec<u8>)>, u64) {
    let clip = include_bytes!("../../test-fixtures/media/matrix_ts_002.m2ts");
    let packets = (clip.len() / 192) as u32;
    let files = vec![
        (
            "BDMV/CLIPINF/00001.clpi",
            authored::clpi(packets * 2, 131_072, &[(0, 0), (packets, 65_536)]),
        ),
        (
            "BDMV/PLAYLIST/00001.mpls",
            playlist(&[("00001", 0, 65_536)]),
        ),
        (
            "BDMV/PLAYLIST/00002.mpls",
            playlist(&[("00001", 0, 65_536), ("00001", 65_536, 131_072)]),
        ),
        ("BDMV/STREAM/00001.m2ts", clip.repeat(2)),
        ("BDMV/index.bdmv", b"INDX0300".to_vec()),
    ];
    (files, clip.len() as u64)
}

/// A disc of one clip in three equal parts, and the length of a part: title
/// 00001 plays the last, and title 00002 the first and then the last.
pub(crate) fn disc_of_one_clip_in_three() -> (Vec<(&'static str, Vec<u8>)>, u64) {
    let clip = include_bytes!("../../test-fixtures/media/matrix_ts_002.m2ts");
    let packets = (clip.len() / 192) as u32;
    let starts = [(0, 0), (packets, 65_536), (packets * 2, 131_072)];
    let (first, last) = (("00001", 0, 65_536), ("00001", 131_072, 196_608));
    let files = vec![
        (
            "BDMV/CLIPINF/00001.clpi",
            authored::clpi(packets * 3, 196_608, &starts),
        ),
        ("BDMV/PLAYLIST/00001.mpls", playlist(&[last])),
        ("BDMV/PLAYLIST/00002.mpls", playlist(&[first, last])),
        ("BDMV/STREAM/00001.m2ts", clip.repeat(3)),
        ("BDMV/index.bdmv", b"INDX0300".to_vec()),
    ];
    (files, clip.len() as u64)
}

/// A disc of two clips, each played whole by the title of its number.
pub(crate) fn disc_of_two_clips() -> Vec<(&'static str, Vec<u8>)> {
    let clip = include_bytes!("../../test-fixtures/media/matrix_ts_002.m2ts");
    let packets = (clip.len() / 192) as u32;
    let info = authored::clpi(packets, 65_536, &[(0, 0)]);
    vec![
        ("BDMV/CLIPINF/00001.clpi", info.clone()),
        ("BDMV/CLIPINF/00002.clpi", info),
        (
            "BDMV/PLAYLIST/00001.mpls",
            playlist(&[("00001", 0, 65_536)]),
        ),
        (
            "BDMV/PLAYLIST/00002.mpls",
            playlist(&[("00002", 0, 65_536)]),
        ),
        ("BDMV/STREAM/00001.m2ts", clip.to_vec()),
        ("BDMV/STREAM/00002.m2ts", clip.to_vec()),
        ("BDMV/index.bdmv", b"INDX0300".to_vec()),
    ]
}

/// The navigation files of a disc whose `count` titles, from 00001, each play
/// its one clip of 32 packets from its start for a second and more, and no
/// two for as long.
pub(crate) fn titles_of_one_clip(count: u32) -> Vec<(String, Vec<u8>)> {
    let mut files = vec![
        (
            "BDMV/CLIPINF/00001.clpi".into(),
            authored::clpi(32, 65_536, &[(0, 0)]),
        ),
        ("BDMV/index.bdmv".into(), b"INDX0300".to_vec()),
    ];
    files.extend((0..count).map(|title| {
        (
            format!("BDMV/PLAYLIST/{:05}.mpls", title + 1),
            playlist(&[("00001", 0, 65_536 - 1_000 * title)]),
        )
    }));
    files
}

/// The import's folder with its navigation stored, and `tree/` holding
/// `files` as a read would leave it.
fn stored(scratch: &Path, navigation: &[(&str, Vec<u8>)], read: &[(&str, Vec<u8>)]) {
    folder::store_navigation_blocking(scratch, ID, &frame(navigation)).unwrap();
    let tree = folder::import_folder(scratch, ID)
        .unwrap()
        .join(folder::TREE_FOLDER);
    for (path, data) in read {
        let target = tree.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, data).unwrap();
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn title_sizes_come_from_the_stored_navigation_and_the_read_folder_agrees() {
    let scratch = tempfile::tempdir().unwrap();
    let (files, half) = disc();
    stored(scratch.path(), &files, &files);
    let (listing, before) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
    assert_eq!(before.titles.len(), 2);
    // Each title's bytes are its play items' ranges; nothing selected
    // counts the largest title.
    assert_eq!(titles_bytes(&before, &listing, &["00001".into()]), half);
    assert_eq!(titles_bytes(&before, &listing, &["00002".into()]), half * 2);
    assert_eq!(titles_bytes(&before, &listing, &[]), half * 2);
    assert_eq!(
        titles_bytes(&before, &listing, &["00001".into(), "00002".into()]),
        half * 3
    );
    assert_eq!(titles_bytes(&before, &listing, &["99999".into()]), 0);
    // What is told before the read counts the chosen titles only, and
    // nothing when one of them is not on the disc.
    let chosen = |ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
        chosen_titles_bytes(&before, &listing, &ids)
    };
    assert_eq!(chosen(&["00001"]), Some(half));
    assert_eq!(chosen(&["00001", "00002"]), Some(half * 3));
    assert_eq!(chosen(&["00001", "99999"]), None);
    // 00002 plays its clip twice, a loop that is not offered: it counts only
    // where it was chosen, and then what 00001 plays of it counts once.
    let data = |ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
        title_data(&before, &listing, &ids).map(|data| (data.chosen, data.all))
    };
    assert_eq!(data(&["00001"]), Some((half, half)));
    assert_eq!(data(&["00002"]), Some((half * 2, half * 2)));
    assert_eq!(data(&["00001", "00002"]), Some((half * 2, half * 2)));
    assert_eq!(data(&["00001", "99999"]), None);

    let after = probe_tree_blocking(scratch.path(), ID).unwrap();
    let confirmed = ["00001".to_string(), "00002".to_string()];
    assert!(stale_titles(&before, &after, &confirmed).is_empty());
}

/// What a play-all plays with its parts counts once, so its parts are half of
/// the disc each and all of it together.
#[cfg_attr(unit_test_group = "8", test)]
fn a_play_all_and_its_parts_count_what_they_share_once() {
    let scratch = tempfile::tempdir().unwrap();
    let mut files = disc_of_two_clips();
    files.push((
        "BDMV/PLAYLIST/00003.mpls",
        playlist(&[("00001", 0, 65_536), ("00002", 0, 65_536)]),
    ));
    files.sort_by_key(|(path, _)| *path);
    stored(scratch.path(), &files, &[]);
    let (listing, disc) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
    let clip = include_bytes!("../../test-fixtures/media/matrix_ts_002.m2ts").len() as u64;
    for (ids, chosen) in [
        (&["00001"][..], clip),
        (&["00002"], clip),
        (&["00001", "00002"], clip * 2),
        (&["00003"], clip * 2),
        (&["00001", "00003"], clip * 2),
        (&["00001", "00002", "00003"], clip * 2),
    ] {
        let ids: Vec<String> = ids.iter().map(ToString::to_string).collect();
        let data = title_data(&disc, &listing, &ids).unwrap();
        assert_eq!((data.chosen, data.all), (chosen, clip * 2), "{ids:?}");
    }
}

/// A disc folder held in memory, whose names match only as they are spelled:
/// a case-sensitive file system, whatever the one the tests run on.
struct ExactFolder(Vec<(String, Vec<u8>)>);

impl mediaprobe::DiscFolder for ExactFolder {
    fn list(&mut self, dir: &str) -> std::io::Result<Vec<mediaprobe::DiscFolderEntry>> {
        let mut entries: Vec<mediaprobe::DiscFolderEntry> = Vec::new();
        for (path, data) in &self.0 {
            let rest = match dir {
                "" => Some(path.as_str()),
                dir => path
                    .strip_prefix(dir)
                    .and_then(|rest| rest.strip_prefix('/')),
            };
            let Some(rest) = rest else { continue };
            let (name, len) = match rest.split_once('/') {
                Some((name, _)) => (name, None),
                None => (rest, Some(data.len() as u64)),
            };
            if !entries.iter().any(|entry| entry.name == name) {
                entries.push(mediaprobe::DiscFolderEntry {
                    name: name.to_owned(),
                    len,
                });
            }
        }
        if entries.is_empty() {
            return Err(std::io::ErrorKind::NotFound.into());
        }
        Ok(entries)
    }

    fn read_at(&mut self, file: &str, offset: u64, buf: &mut [u8]) -> std::io::Result<usize> {
        let (_, data) = self
            .0
            .iter()
            .find(|(path, _)| path == file)
            .ok_or(std::io::ErrorKind::NotFound)?;
        let rest = data.get(offset as usize..).unwrap_or_default();
        let read = rest.len().min(buf.len());
        buf[..read].copy_from_slice(&rest[..read]);
        Ok(read)
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_disc_reads_the_same_whatever_the_case_of_its_names() {
    let (files, _) = disc();
    let read = |spell: fn(&str) -> String| {
        let mut folder = ExactFolder(
            files
                .iter()
                .map(|(path, data)| (spell(path), data.clone()))
                .collect(),
        );
        mediaprobe::probe_disc_folder(
            &mut folder,
            Default::default(),
            &mediaprobe::ProbeOptions::new(),
        )
        .disc
        .expect("a disc")
    };
    let plain = read(str::to_owned);
    assert!(
        plain
            .titles
            .iter()
            .all(|title| title.report.status != scryer_media_types::ProbeStatus::Malformed)
    );
    let confirmed = ["00001".to_string(), "00002".to_string()];
    let spellings: [fn(&str) -> String; 3] = [str::to_uppercase, str::to_lowercase, |path| {
        path.replace("STREAM", "Stream").replace(".clpi", ".Clpi")
    }];
    for spell in spellings {
        let other = read(spell);
        assert_eq!(other.titles.len(), plain.titles.len());
        assert!(stale_titles(&plain, &other, &confirmed).is_empty());
        for (other, plain) in other.titles.iter().zip(&plain.titles) {
            assert_eq!(other.report.status, plain.report.status, "{}", plain.id);
        }
    }
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_title_whose_play_items_changed_in_the_read_is_stale_alone() {
    let scratch = tempfile::tempdir().unwrap();
    let (files, _) = disc();
    let mut read = files.clone();
    // The read disc's title 00002 plays only the first half of the clip.
    read[2].1 = playlist(&[("00001", 0, 65_536)]);
    stored(scratch.path(), &files, &read);
    let (_, before) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
    let after = probe_tree_blocking(scratch.path(), ID).unwrap();
    let confirmed = ["00001".to_string(), "00002".to_string()];
    assert_eq!(stale_titles(&before, &after, &confirmed), ["00002"]);
    // A title not confirmed is not compared.
    assert!(stale_titles(&before, &after, &["00001".to_string()]).is_empty());
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_fact_unknown_before_the_read_is_no_difference() {
    let known = NavigationFacts {
        items: vec![("A".into(), Some(0), Some(10))],
        clip_streams: vec![Some(vec![(0x1011, 0x1b)])],
    };
    let unknown = NavigationFacts {
        items: vec![("A".into(), None, None)],
        clip_streams: vec![None],
    };
    assert!(same(&unknown.items[0].1, &known.items[0].1));
    assert!(same(&unknown.clip_streams[0], &known.clip_streams[0]));
    assert!(!same(&known.items[0].2, &Some(11)));
}

/// The disc of [`disc`] with a third title, 00003, playing the second half of the clip and holding
/// on a still: the reader cannot describe it.
fn disc_with_a_held_title() -> Vec<(&'static str, Vec<u8>)> {
    let (mut files, _) = disc();
    let mut held = playlist(&[("00001", 65_536, 131_072)]);
    // The first play item's still mode, after its length field.
    held[50 + 2 + 29] = 1;
    // The frame lists files in path order.
    files.insert(3, ("BDMV/PLAYLIST/00003.mpls", held));
    files
}

fn selected(id: &str, episodes: &[&str]) -> scryer_domain::OpticalSelectedTitle {
    scryer_domain::OpticalSelectedTitle {
        disc_title_id: id.into(),
        episode_ids: episodes.iter().map(|e| e.to_string()).collect(),
    }
}

/// The harness's import, its navigation stored, for the library title
/// `title_id`.
fn import_of(
    harness: &crate::optical::test_harness::Harness,
    title_id: &str,
) -> scryer_domain::OpticalImport {
    use crate::optical::test_harness::IMPORT_ID;
    folder::store_navigation_blocking(
        harness.scratch(),
        IMPORT_ID,
        &frame(&disc_with_a_held_title()),
    )
    .unwrap();
    let mut row = harness.imports.row.lock().unwrap().clone().unwrap();
    row.title_id = Some(title_id.into());
    row
}

fn assert_held_title_refused(error: crate::AppError) {
    assert_eq!(
        error.validation_reason(),
        Some(refusal::OpticalReason::TitleUnsupported.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [crate::RefusalFact::list(
            refusal::TITLE_IDS_FACT,
            vec!["00003".to_string()]
        )]
    );
}

#[cfg_attr(unit_test_group = "8", test)]
fn the_held_title_is_one_the_reader_cannot_describe() {
    use crate::optical::test_harness::IMPORT_ID;
    let scratch = tempfile::tempdir().unwrap();
    folder::store_navigation_blocking(scratch.path(), IMPORT_ID, &frame(&disc_with_a_held_title()))
        .unwrap();
    let (_, disc) = probe_stored_navigation_blocking(scratch.path(), IMPORT_ID).unwrap();
    let status = |id: &str| {
        disc.titles
            .iter()
            .find(|title| title.id == id)
            .map(|title| title.report.status)
    };
    assert_eq!(
        status("00003"),
        Some(scryer_media_types::ProbeStatus::Unsupported)
    );
    assert_ne!(
        status("00001"),
        Some(scryer_media_types::ProbeStatus::Unsupported)
    );
    assert_ne!(status("00001"), None);
}

#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn a_film_selection_naming_a_title_the_reader_cannot_describe_is_refused() {
    use crate::optical::test_harness::Harness;
    let harness = Harness::new(scryer_domain::OpticalReadPhase::Ready);
    let film = harness
        .app
        .add_title(
            &harness.admin,
            scryer_domain::NewTitle {
                name: "Synthetic Film".into(),
                facet: scryer_domain::MediaFacet::Movie,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let row = import_of(&harness, &film.id);
    let error = harness
        .app
        .check_optical_selection(
            &row,
            &film.id,
            &[selected("00001", &[]), selected("00003", &[])],
        )
        .await
        .unwrap_err();
    assert_held_title_refused(error);
    harness
        .app
        .check_optical_selection(&row, &film.id, &[selected("00001", &[])])
        .await
        .unwrap();
}

#[cfg_attr(unit_test_group = "8", tokio::test)]
async fn a_series_selection_naming_a_title_the_reader_cannot_describe_is_refused() {
    use crate::optical::test_harness::Harness;
    let harness = Harness::new(scryer_domain::OpticalReadPhase::Ready);
    let show = harness
        .app
        .add_title(
            &harness.admin,
            scryer_domain::NewTitle {
                name: "Synthetic Show".into(),
                facet: scryer_domain::MediaFacet::Series,
                ..Default::default()
            },
        )
        .await
        .unwrap();
    let mut episodes = Vec::new();
    for number in ["1", "2"] {
        let episode = harness
            .app
            .create_episode(
                &harness.admin,
                show.id.clone(),
                None,
                "standard".into(),
                Some("1".into()),
                Some(number.into()),
                None,
                None,
                None,
                Some(1_440),
                false,
                false,
            )
            .await
            .unwrap();
        episodes.push(episode.id);
    }
    let row = import_of(&harness, &show.id);
    let error = harness
        .app
        .check_optical_selection(
            &row,
            &show.id,
            &[
                selected("00001", &[episodes[0].as_str()]),
                selected("00003", &[episodes[1].as_str()]),
            ],
        )
        .await
        .unwrap_err();
    assert_held_title_refused(error);
    harness
        .app
        .check_optical_selection(
            &row,
            &show.id,
            &[selected("00001", &[episodes[0].as_str()])],
        )
        .await
        .unwrap();
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_title_is_named_with_the_unreadable_files_it_plays_and_no_others() {
    use scryer_media_types::DiscSegment;
    let title = |id: &str, clips: &[&str]| DiscTitle {
        id: id.into(),
        segments: clips
            .iter()
            .map(|clip| DiscSegment {
                path: format!("BDMV/STREAM/{clip}.m2ts"),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    };
    let disc = DiscMetadata {
        titles: vec![
            title("00800", &["00001", "00002", "00001"]),
            title("00801", &["00003"]),
        ],
        ..Default::default()
    };
    // The listing names the file in its own case; the title matches it
    // without regard to case.
    let listed = || {
        [
            ("BDMV/STREAM/00001.M2TS", 6144),
            ("BDMV/STREAM/00002.M2TS", 6144),
        ]
    };
    let file = |path: &str, doubt| OpticalUnreadableFile {
        path: path.into(),
        bytes: None,
        doubt,
    };
    let unreadable = UnreadableFiles::new(
        vec![file("BDMV/STREAM/00002.M2TS", OpticalFileDoubt::Reported)],
        listed(),
    );
    let none = TitleDoubts::default();
    let damaged = |files: &[&str]| files.iter().map(|file| (*file).to_string()).collect();
    assert_eq!(
        unreadable.played_by(&disc, "00800", false),
        TitleDoubts {
            reported: damaged(&["BDMV/STREAM/00002.M2TS"]),
            differing: Vec::new(),
            unvouched: Vec::new(),
        }
    );
    assert_eq!(unreadable.played_by(&disc, "00801", false), none);
    assert_eq!(unreadable.played_by(&disc, "99999", false), none);
    // A reader that cannot tell which bytes it missed leaves every file of
    // the title unknown, each named once and as the disc lists it.
    // The damage it did report stays told apart.
    assert_eq!(
        unreadable.played_by(&disc, "00800", true),
        TitleDoubts {
            reported: damaged(&["BDMV/STREAM/00002.M2TS"]),
            differing: Vec::new(),
            unvouched: damaged(&["BDMV/STREAM/00001.M2TS"]),
        }
    );
    assert_eq!(
        UnreadableFiles::new(Vec::new(), listed()).played_by(&disc, "00801", true),
        TitleDoubts {
            reported: Vec::new(),
            differing: Vec::new(),
            unvouched: damaged(&["BDMV/STREAM/00003.m2ts"]),
        }
    );
    // One reason is given for all a title's files: damage before two
    // readings that differ, naming both, and those before an unvouched file,
    // which alone may be accepted ahead.
    let clip = |name: &str, doubt| file(&format!("BDMV/STREAM/{name}.M2TS"), doubt);
    let hold = |files, every, ahead| {
        UnreadableFiles::new(files, listed())
            .played_by(&disc, "00800", every)
            .hold(ahead)
    };
    let differs = || clip("00001", OpticalFileDoubt::ReadsDisagree);
    let first = "BDMV/STREAM/00001.M2TS".to_string();
    let second = "BDMV/STREAM/00002.M2TS".to_string();
    for ahead in [false, true] {
        let damaged = clip("00002", OpticalFileDoubt::Reported);
        assert_eq!(
            hold(vec![differs(), damaged], false, ahead),
            Some((
                refusal::OpticalReason::DiscUnreadable,
                vec![second.clone(), first.clone()]
            ))
        );
        assert_eq!(
            hold(vec![differs()], true, ahead),
            Some((refusal::OpticalReason::ReadsDisagree, vec![first.clone()]))
        );
    }
    assert_eq!(
        hold(Vec::new(), true, false).map(|(code, _)| code),
        Some(refusal::OpticalReason::ReadUnvouched)
    );
    assert_eq!(hold(Vec::new(), true, true), None);
    // A read of chosen titles names a title by its id.
    for (doubt, held) in [
        (
            OpticalFileDoubt::Reported,
            refusal::OpticalReason::DiscUnreadable,
        ),
        (
            OpticalFileDoubt::ReadsDisagree,
            refusal::OpticalReason::ReadsDisagree,
        ),
        (
            OpticalFileDoubt::Unvouched,
            refusal::OpticalReason::ReadUnvouched,
        ),
    ] {
        let doubts = UnreadableFiles::new(vec![file("00801", doubt)], listed())
            .played_by(&disc, "00801", true);
        assert_eq!(doubts.hold(false).map(|(code, _)| code), Some(held));
    }
}

/// Three cells of title set 1, the second of them on both of its files.
fn dvd_title() -> DiscTitle {
    use scryer_media_types::{DiscSegment, DvdCell};
    DiscTitle {
        id: "1".into(),
        segments: [(0, 99), (250, 349), (350, 399)]
            .into_iter()
            .map(|(first_sector, last_sector)| DiscSegment {
                path: format!("VIDEO_TS/VTS_01_TITLE.VOB#{first_sector}-{last_sector}"),
                dvd_cell: Some(DvdCell {
                    first_sector,
                    last_sector,
                    ..Default::default()
                }),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// A DVD whose title set 1 has 300 sectors, then 100.
fn dvd_files() -> Vec<(&'static str, u64)> {
    [
        ("VIDEO_TS/VTS_01_0.VOB", 50),
        ("VIDEO_TS/VTS_01_1.VOB", 300),
        ("VIDEO_TS/VTS_01_2.VOB", 100),
        ("VIDEO_TS/VTS_02_1.VOB", 400),
    ]
    .map(|(path, sectors)| (path, sectors * 2048))
    .to_vec()
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_dvd_title_plays_the_files_its_sectors_are_in() {
    let title = dvd_title();
    let played = |files: Vec<(&'static str, u64)>, at: usize| {
        DiscFiles::new(files).of_segment(&title, at, &title.segments[at])
    };
    let part = |path, offset: u64, length: u64| FileRange {
        path,
        offset: offset * 2048,
        length: length * 2048,
    };
    let (first, second) = ("VIDEO_TS/VTS_01_1.VOB", "VIDEO_TS/VTS_01_2.VOB");
    assert_eq!(played(dvd_files(), 0), Some(vec![part(first, 0, 100)]));
    assert_eq!(
        played(dvd_files(), 1),
        Some(vec![part(first, 250, 50), part(second, 0, 50)])
    );
    assert_eq!(played(dvd_files(), 2), Some(vec![part(second, 50, 50)]));
    // Files that do not hold a cell's sectors do not play it.
    let short = || dvd_files().into_iter().take(2).collect();
    assert!(played(short(), 0).is_some());
    assert_eq!(played(short(), 1), None);
    // Its bytes are its cells', whatever the listing says.
    let listing = Listing { files: Vec::new() };
    assert_eq!(title_bytes(&title, &listing), 250 * 2048);
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_dvd_title_waits_for_the_damaged_files_it_plays_and_no_others() {
    let mut other = dvd_title();
    other.id = "2".into();
    other.segments.truncate(1);
    let disc = DiscMetadata {
        titles: vec![dvd_title(), other],
        ..Default::default()
    };
    let (first, second) = ("VIDEO_TS/VTS_01_1.VOB", "VIDEO_TS/VTS_01_2.VOB");
    let damaged = OpticalUnreadableFile {
        path: second.into(),
        bytes: None,
        doubt: OpticalFileDoubt::Reported,
    };
    let unreadable = UnreadableFiles::new(vec![damaged], dvd_files());
    let doubts = unreadable.played_by(&disc, "1", false);
    assert_eq!(doubts.reported, [second]);
    assert_eq!(doubts.unvouched, Vec::<String>::new());
    assert_eq!(
        unreadable.played_by(&disc, "2", false),
        TitleDoubts::default()
    );
    // MakeMKV vouches for no file, so each is named once.
    let every = UnreadableFiles::new(Vec::new(), dvd_files()).played_by(&disc, "1", true);
    assert_eq!(every.unvouched, [first, second]);
}

/// The disc whose six episodes are one title, its navigation stored and its
/// files read, with the titles `ids` name added to it as it was before and
/// after the read.
fn dvd_read(scratch: &Path, ids: &[&str]) -> (Listing, DiscMetadata, DiscMetadata) {
    use crate::media::disc_pieces::{add_named_pieces, tests::six_episodes};
    let files = crate::optical::dvd_fixture::dvd_files(&[six_episodes()]);
    stored(scratch, &files, &files);
    let (listing, mut before) = probe_stored_navigation_blocking(scratch, ID).unwrap();
    let mut after = probe_tree_blocking(scratch, ID).unwrap();
    for disc in [&mut before, &mut after] {
        assert_eq!(add_named_pieces(disc, ids.iter().copied()), []);
    }
    (listing, before, after)
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_dvd_reads_as_the_titles_it_was_written_from() {
    use crate::media::disc_pieces::tests::six_episodes;
    let scratch = tempfile::tempdir().unwrap();
    let (_, before, after) = dvd_read(scratch.path(), &[]);
    let written = six_episodes();
    assert_eq!(after.titles.len(), 1);
    let read = &after.titles[0];
    assert_eq!(read.segments, written.segments);
    assert_eq!(read.chapters.len(), 32);
    for (read, written) in read.chapters.iter().zip(&written.chapters) {
        assert!((read.start_seconds - written.start_seconds).abs() < 1e-6);
    }
    assert_eq!(read.subpicture_palette, written.subpicture_palette);
    // Before the read the disc's cells have no times yet.
    assert!(before.titles[0].segments.iter().all(|segment| {
        segment
            .dvd_cell
            .is_some_and(|cell| cell.start_90k.is_none())
    }));
    assert!(stale_titles(&before, &after, &["1".to_string()]).is_empty());
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_dvd_title_counts_the_sectors_it_plays() {
    let scratch = tempfile::tempdir().unwrap();
    let (listing, before, _) = dvd_read(scratch.path(), &["1.6-10", "1.1-2"]);
    let bytes = |id: &str| titles_bytes(&before, &listing, &[id.to_string()]);
    assert_eq!(bytes("1"), (30_000 + 100 + 4) * 2048);
    assert_eq!(bytes("1.6-10"), 5_000 * 2048);
    assert_eq!(bytes("1.1-2"), 2_000 * 2048);
}

#[cfg_attr(unit_test_group = "8", test)]
fn a_damaged_video_file_is_named_for_each_dvd_title_that_plays_it() {
    let scratch = tempfile::tempdir().unwrap();
    let episodes = ["1.1-5", "1.6-10", "1.11-15", "1.16-20"];
    let (listing, before, after) = dvd_read(scratch.path(), &episodes);
    let damaged = "VIDEO_TS/VTS_01_1.VOB";
    let unreadable = UnreadableFiles::new(
        vec![OpticalUnreadableFile {
            path: damaged.into(),
            bytes: None,
            doubt: OpticalFileDoubt::Reported,
        }],
        listing
            .files
            .iter()
            .map(|file| (file.path.as_str(), file.length)),
    );
    for disc in [&before, &after] {
        let held: Vec<&str> = episodes
            .into_iter()
            .filter(|id| unreadable.played_by(disc, id, false).hold(false).is_some())
            .collect();
        // The second episode starts in the first file's last sectors.
        assert_eq!(held, ["1.1-5", "1.6-10"]);
    }
    assert_eq!(
        unreadable.played_by(&before, "1.6-10", true),
        TitleDoubts {
            reported: vec![damaged.into()],
            differing: Vec::new(),
            unvouched: vec!["VIDEO_TS/VTS_01_2.VOB".into()],
        }
    );
}
