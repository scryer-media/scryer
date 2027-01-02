use super::*;

const ID: &str = "3e5a7c91-2b4d-4f60-8a1c-9d0e2f4b6c83";

fn arrived(id: &str, bytes: &[u8]) -> ArrivedTitle {
    ArrivedTitle {
        disc_title_id: id.into(),
        size: bytes.len() as u64,
        blake3: blake3::hash(bytes).to_hex().to_string(),
    }
}

/// The whole disc is read for nearly all of its title data, and wherever the
/// titles' size is not known or they cannot be read alone.
#[test]
fn what_is_read_follows_from_how_much_of_the_disc_is_chosen() {
    use OpticalCopyMode::{SelectedTitles, WholeDisc};
    let chosen = |data: Option<(u64, u64)>, alone| ChosenOnDisc {
        titles_bytes: data.map(|(chosen, _)| chosen),
        data: data.map(|(chosen, all)| TitleData { chosen, all }),
        disc_bytes: 1_000,
        alone,
    };
    let delivered = TitlesAlone::Delivered;
    for (available, chosen, mode) in [
        // One short title of many, and one title fewer than nearly all.
        (true, chosen(Some((40, 1_000)), delivered), SelectedTitles),
        (true, chosen(Some((799, 1_000)), delivered), SelectedTitles),
        // Nearly all, and every episode of the disc.
        (true, chosen(Some((800, 1_000)), delivered), WholeDisc),
        (true, chosen(Some((1_000, 1_000)), delivered), WholeDisc),
        (
            true,
            chosen(Some((u64::MAX / 2, u64::MAX)), delivered),
            SelectedTitles,
        ),
        // Sizes that are not known.
        (true, chosen(None, delivered), WholeDisc),
        (true, chosen(Some((0, 0)), delivered), WholeDisc),
        // Titles that cannot be read alone, and ones only a scan tells of.
        (false, chosen(Some((40, 1_000)), delivered), WholeDisc),
        (
            true,
            chosen(Some((40, 1_000)), TitlesAlone::Refused),
            WholeDisc,
        ),
        (
            true,
            chosen(Some((40, 1_000)), TitlesAlone::NotScanned),
            SelectedTitles,
        ),
    ] {
        assert_eq!(
            copy_mode_for(available, Some(&chosen)),
            mode,
            "{available} {chosen:?}"
        );
    }
    assert_eq!(copy_mode_for(true, None), WholeDisc);
}

#[test]
fn arrived_titles_move_into_the_imports_folder_and_leave_every_neighbour() {
    let scratch = tempfile::tempdir().unwrap();
    let import = folder::create_import_folder_blocking(scratch.path(), ID).unwrap();
    let uploads = scratch.path().join("uploads");
    std::fs::create_dir_all(&uploads).unwrap();
    let write = |path: &Path, bytes: &[u8]| std::fs::write(path, bytes).unwrap();
    write(&uploads.join("r1-0.mkv"), b"first");
    write(&uploads.join("other-job.mkv"), b"not of this read");
    std::fs::create_dir_all(import.join(TITLES_FOLDER)).unwrap();
    let neighbour = import.join(TITLES_FOLDER).join("operator.mkv");
    write(&neighbour, b"neighbour");

    // Nothing is read yet.
    assert_eq!(
        titles_read_blocking(scratch.path(), ID).unwrap(),
        TitlesRead::default()
    );
    keep_titles_blocking(
        scratch.path(),
        ID,
        vec![(uploads.join("r1-0.mkv"), arrived("00001", b"first"))],
        vec![("00002".into(), OpticalTitleReason::ReadError)],
        false,
    )
    .unwrap();
    let read = titles_read_blocking(scratch.path(), ID).unwrap();
    assert_eq!(
        read.of("00001"),
        Ok(TitleHere::File(&arrived("00001", b"first")))
    );
    assert_eq!(read.of("00002"), Err(OpticalTitleReason::ReadError));
    assert_eq!(read.of("00003"), Err(OpticalTitleReason::NotRead));
    let first = title_path(scratch.path(), ID, "00001").unwrap();
    assert_eq!(std::fs::read(&first).unwrap(), b"first");
    assert!(!uploads.join("r1-0.mkv").exists(), "moved, not copied");

    // A later read replaces a title it delivers again, adds the one that
    // was missing, and leaves one it did not deliver.
    write(&uploads.join("r2-0.mkv"), b"second");
    keep_titles_blocking(
        scratch.path(),
        ID,
        vec![(uploads.join("r2-0.mkv"), arrived("00002", b"second"))],
        vec![("00001".into(), OpticalTitleReason::Failed)],
        false,
    )
    .unwrap();
    let read = titles_read_blocking(scratch.path(), ID).unwrap();
    assert_eq!(
        read.of("00001"),
        Ok(TitleHere::File(&arrived("00001", b"first")))
    );
    assert_eq!(
        read.of("00002"),
        Ok(TitleHere::File(&arrived("00002", b"second")))
    );
    assert_eq!(std::fs::read(&first).unwrap(), b"first");

    assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour");
    assert_eq!(
        std::fs::read(uploads.join("other-job.mkv")).unwrap(),
        b"not of this read"
    );
}

/// Titles are placed all or none: what moved before a failure goes back to
/// where it was accepted, so the next read finds it held.
#[test]
fn titles_that_cannot_all_be_placed_go_back_where_they_were() {
    let scratch = tempfile::tempdir().unwrap();
    folder::create_import_folder_blocking(scratch.path(), ID).unwrap();
    let first = scratch.path().join("0.done");
    std::fs::write(&first, b"first").unwrap();
    let kept = keep_titles_blocking(
        scratch.path(),
        ID,
        vec![
            (first.clone(), arrived("00001", b"first")),
            (scratch.path().join("1.done"), arrived("00002", b"second")),
        ],
        Vec::new(),
        true,
    );
    assert_eq!(kept, Err(refusal::OpticalReason::ReadIncomplete));
    assert_eq!(std::fs::read(&first).unwrap(), b"first");
    assert!(!title_path(scratch.path(), ID, "00001").unwrap().exists());
    assert_eq!(
        titles_read_blocking(scratch.path(), ID).unwrap(),
        TitlesRead::default()
    );
}

/// The stretches of clips a read brought are placed like the titles' own
/// files: moved, noted for the titles that play them, one shared by two of
/// them once, and nothing beside them touched.
#[test]
fn arrived_stretches_move_beside_what_an_earlier_read_left() {
    let scratch = tempfile::tempdir().unwrap();
    let import = folder::create_import_folder_blocking(scratch.path(), ID).unwrap();
    let uploads = scratch.path().join("uploads");
    std::fs::create_dir_all(&uploads).unwrap();
    std::fs::create_dir_all(import.join(TITLES_FOLDER)).unwrap();
    let write = |path: &Path, bytes: &[u8]| std::fs::write(path, bytes).unwrap();
    write(&uploads.join("r1-0.mkv"), b"earlier");
    keep_titles_blocking(
        scratch.path(),
        ID,
        vec![(uploads.join("r1-0.mkv"), arrived("00003", b"earlier"))],
        vec![("00001".into(), OpticalTitleReason::ReadError)],
        false,
    )
    .unwrap();
    let neighbour = import.join(TITLES_FOLDER).join("operator.m2ts");
    write(&neighbour, b"neighbour");
    write(&uploads.join("other-job.m2ts"), b"not of this read");

    let range = KeptRange {
        path: "BDMV/STREAM/00001.m2ts".into(),
        offset: 6144,
        length: 7,
        blake3: blake3::hash(b"stretch").to_hex().to_string(),
    };
    write(&uploads.join("r2-0.m2ts"), b"stretch");
    let of = |id: &str| RangedTitle {
        disc_title_id: id.into(),
        files: vec![range.clone()],
        held: None,
    };
    keep_ranges_blocking(
        scratch.path(),
        ID,
        vec![(uploads.join("r2-0.m2ts"), range.clone())],
        vec![of("00001"), of("00002.1")],
        vec![("00004".into(), OpticalTitleReason::NotDecrypted)],
        false,
    )
    .unwrap();

    let read = titles_read_blocking(scratch.path(), ID).unwrap();
    assert_eq!(read.of("00001"), Ok(TitleHere::Ranges(&of("00001"))));
    assert_eq!(read.of("00002.1"), Ok(TitleHere::Ranges(&of("00002.1"))));
    assert_eq!(
        read.of("00003"),
        Ok(TitleHere::File(&arrived("00003", b"earlier")))
    );
    assert_eq!(read.of("00004"), Err(OpticalTitleReason::NotDecrypted));
    let titles = titles_folder(scratch.path(), ID).unwrap();
    assert_eq!(
        std::fs::read(titles.join(range.file_name())).unwrap(),
        b"stretch"
    );
    assert!(!range.file_name().contains("00001"));
    assert!(!uploads.join("r2-0.m2ts").exists(), "moved, not copied");
    let earlier = title_path(scratch.path(), ID, "00003").unwrap();
    assert_eq!(std::fs::read(earlier).unwrap(), b"earlier");
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour");
    assert_eq!(
        std::fs::read(uploads.join("other-job.m2ts")).unwrap(),
        b"not of this read"
    );
}

/// Titles whose worker holds their stretches are noted alone: nothing moves,
/// and what two reads left on two workers stays apart, though both read the
/// same stretch.
#[test]
fn stretches_on_their_worker_are_noted_for_each_title_by_its_own_read() {
    let scratch = tempfile::tempdir().unwrap();
    let import = folder::create_import_folder_blocking(scratch.path(), ID).unwrap();
    std::fs::create_dir_all(import.join(TITLES_FOLDER)).unwrap();
    let neighbour = import.join(TITLES_FOLDER).join("operator.m2ts");
    std::fs::write(&neighbour, b"neighbour").unwrap();
    let range = KeptRange {
        path: "BDMV/STREAM/00001.m2ts".into(),
        offset: 6144,
        length: 6144,
        blake3: "ab".repeat(32),
    };
    let of = |id: &str, worker: &str, read: &str| RangedTitle {
        disc_title_id: id.into(),
        files: vec![range.clone()],
        held: Some(OpticalHeldCopy {
            worker_id: worker.into(),
            read: read.into(),
            files: vec![scryer_domain::OpticalHeldFile {
                index: 0,
                path: range.file_name(),
                size: range.length,
                blake3: range.blake3.clone(),
            }],
        }),
    };
    let first = of("00001", "worker-a", "read-a");
    let second = of("00002", "worker-b", "read-b");
    let keep = |title: &RangedTitle, missing| {
        keep_ranges_blocking(
            scratch.path(),
            ID,
            Vec::new(),
            vec![title.clone()],
            missing,
            false,
        )
        .unwrap();
    };
    keep(
        &first,
        vec![("00002".into(), OpticalTitleReason::ReadError)],
    );
    keep(&second, Vec::new());

    let read = titles_read_blocking(scratch.path(), ID).unwrap();
    assert_eq!(read.of("00001"), Ok(TitleHere::Ranges(&first)));
    assert_eq!(read.of("00002"), Ok(TitleHere::Ranges(&second)));
    assert!(!read.is_empty());
    let mut names: Vec<_> = std::fs::read_dir(import.join(TITLES_FOLDER))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .collect();
    names.sort();
    assert_eq!(names, [ARRIVED_FILE, "operator.m2ts"]);
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour");
}

#[test]
fn a_titles_file_name_never_holds_its_id() {
    let scratch = Path::new("/srv/fixture");
    let path = title_path(scratch, ID, "../../escape").unwrap();
    assert_eq!(
        path.parent(),
        folder::import_folder(scratch, ID)
            .map(|folder| folder.join(TITLES_FOLDER))
            .as_deref()
    );
    assert!(!path.to_string_lossy().contains("escape"));
    assert_ne!(
        title_path(scratch, ID, "00001"),
        title_path(scratch, ID, "00001.1")
    );
    assert_eq!(title_path(scratch, "../escape", "00001"), None);
}

#[cfg(feature = "runtime-media-analysis")]
mod requests {
    use scryer_transcode_command::{TitleRequest, TitleSource};
    use scryer_transcode_link::titles::{ScannedSource, ScannedTitle, title_cap};

    use super::super::super::titles::{
        probe_stored_navigation_blocking,
        tests::{authored, disc, frame, playlist},
    };
    use super::*;

    fn scanned(index: u32, number: u32, clips: &[u32], bytes: Option<u64>) -> ScannedTitle {
        ScannedTitle {
            index,
            source: ScannedSource::Playlist { number, part: None },
            clips: Some(clips.to_vec()),
            duration_ms: None,
            chapters: None,
            bytes,
            named: true,
        }
    }

    fn asked(titles: Vec<ScannedTitle>) -> Vec<(String, Result<TitleRequest, OpticalTitleReason>)> {
        let scratch = tempfile::tempdir().unwrap();
        let (files, _) = disc();
        folder::store_navigation_blocking(scratch.path(), ID, &frame(&files)).unwrap();
        let scan = TitleScan {
            count: titles.len() as u32,
            titles,
        };
        store_scan_blocking(scratch.path(), ID, &scan).unwrap();
        let scan = read_scan_blocking(scratch.path(), ID).unwrap();
        let (listing, disc) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
        chosen_requests(&disc, &listing, &scan, |_| true)
    }

    #[test]
    fn each_title_is_asked_for_by_its_playlist_and_clips_or_says_why_not() {
        // MakeMKV's own numbers and order mean nothing.
        let got = asked(vec![
            scanned(7, 2, &[1, 1], Some(9_000)),
            scanned(3, 1, &[1], None),
        ]);
        let request = |id: &str| {
            got.iter()
                .find(|(title, _)| title == id)
                .map(|(_, asked)| asked.clone())
                .unwrap()
                .unwrap()
        };
        assert_eq!(
            request("00002"),
            TitleRequest {
                source: TitleSource::Playlist { number: 2 },
                clips: vec![1, 1],
                max_bytes: title_cap(9_000),
            }
        );
        // With no estimate the cap is of the bytes the title plays.
        let (_, half) = disc();
        assert_eq!(request("00001").max_bytes, title_cap(half));

        let got = asked(vec![scanned(0, 2, &[1], Some(9_000))]);
        assert_eq!(
            got,
            [
                ("00001".to_string(), Err(OpticalTitleReason::NotListed)),
                ("00002".to_string(), Err(OpticalTitleReason::ClipsDiffer)),
            ]
        );
    }

    /// A DVD's title is asked for by its number on the disc and every cell
    /// it plays, and refused where MakeMKV's title of that number differs.
    #[test]
    fn a_dvd_title_is_asked_for_by_its_number_and_cells() {
        use scryer_media_types::{DiscMetadata, DiscSegment, DiscTitle, DvdCell};
        let title = |id: &str, cells: u32| DiscTitle {
            id: id.into(),
            segments: (0..cells)
                .map(|at| DiscSegment {
                    path: format!("VIDEO_TS/VTS_01_TITLE.VOB#{at}-{at}"),
                    dvd_cell: Some(DvdCell {
                        first_sector: at,
                        last_sector: at,
                        ..Default::default()
                    }),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        let disc = DiscMetadata {
            disc_type: "dvd".into(),
            titles: vec![
                title("1", 3),
                title("2", 1),
                title("3", 2),
                title("4", 2),
                // Held for its navigation: no cell of it is known.
                title("5", 0),
            ],
            ..Default::default()
        };
        let listed = |index, number, clips: &[u32], bytes| ScannedTitle {
            source: ScannedSource::Title { number },
            ..scanned(index, number, clips, bytes)
        };
        let scan = TitleScan {
            count: 4,
            titles: vec![
                listed(0, 3, &[1, 3], None),
                listed(1, 1, &[1, 2, 3], Some(9_000)),
                listed(2, 4, &[1, 2], None),
                listed(3, 5, &[1], None),
            ],
        };
        let listing = folder::Listing { files: Vec::new() };
        let request = |number, clips: &[u32], bytes| {
            Ok(TitleRequest {
                source: TitleSource::Title { number },
                clips: clips.to_vec(),
                max_bytes: title_cap(bytes),
            })
        };
        assert_eq!(
            chosen_requests(&disc, &listing, &scan, |_| true),
            [
                ("1".to_string(), request(1, &[1, 2, 3], 9_000)),
                ("2".to_string(), Err(OpticalTitleReason::NotListed)),
                ("3".to_string(), Err(OpticalTitleReason::ClipsDiffer)),
                ("4".to_string(), request(4, &[1, 2], 2 * 2048)),
                ("5".to_string(), Err(OpticalTitleReason::NotMapped)),
            ]
        );
    }

    /// Each title of a Blu-ray is read as only what it plays, whole or one of
    /// its play items, and its copy then takes the same bytes from the files
    /// of the read as it would have taken from the disc.
    #[test]
    fn titles_are_read_as_what_they_play_and_copied_the_same() {
        use crate::media::disc_selection::{DiscEvidence, film_title, remux};
        use crate::transcoding::jobs::disc::{HeldRange, HeldRanges};
        const CLIP: &str = "BDMV/STREAM/00001.m2ts";
        let (mut files, half) = disc();
        // A playlist of two items, the second the later half of the clip.
        let packets = (half / 192) as u32;
        files.extend([
            (
                "BDMV/CLIPINF/00002.clpi",
                authored::clpi(packets, 65_536, &[(0, 0)]),
            ),
            (
                "BDMV/PLAYLIST/00003.mpls",
                playlist(&[("00002", 0, 65_536), ("00001", 65_536, 131_072)]),
            ),
            ("BDMV/STREAM/00002.m2ts", vec![0; half as usize]),
        ]);
        files.sort_by_key(|(path, _)| *path);
        // Bytes that differ from place to place.
        let clip: Vec<u8> = (0..2 * half).map(|at| (at / 192 % 251) as u8).collect();
        let scratch = tempfile::tempdir().unwrap();
        folder::store_navigation_blocking(scratch.path(), ID, &frame(&files)).unwrap();
        for (ids, wanted) in [
            (&["00001"][..], (0, half)),
            (&["00003.2"], (half, half)),
            (&["00003.2", "00001"], (0, 2 * half)),
            (&["00002"], (0, 2 * half)),
        ] {
            let (listing, disc) = crate::optical::titles::probe_stored_titles_blocking(
                scratch.path(),
                ID,
                ids.iter().copied(),
            )
            .unwrap();
            let named: Vec<String> = ids.iter().map(|id| (*id).to_string()).collect();
            let planned = plan_ranges(&disc, &listing, &named).expect("read as stretches");
            let merged = planned.read.merged().unwrap();
            assert_eq!(merged.len(), 1, "{ids:?}");
            assert_eq!(merged[0].path, CLIP);
            assert_eq!((merged[0].offset, merged[0].length), wanted, "{ids:?}");
            for (title, id) in planned.read.titles.iter().zip(ids) {
                assert_eq!(
                    (title.disc_title_id.as_str(), &title.files[..]),
                    (*id, &[0][..])
                );
            }

            let held = [HeldRange {
                range: merged[0].clone(),
                file: "kept.m2ts".into(),
            }];
            let file = &clip[wanted.0 as usize..(wanted.0 + wanted.1) as usize];
            let stream = [("00001.m2ts".to_string(), 2 * half)];
            for id in ids.iter() {
                let evidence = DiscEvidence {
                    runtime_seconds: None,
                    lookup: None,
                };
                let choice = film_title(&disc, &evidence, Some(id)).unwrap();
                let whole = remux(&disc, &choice, String::new(), "BDMV/STREAM", &stream).unwrap();
                let mut ranged = whole.clone();
                ranged.read_from_ranges(&HeldRanges::new(&held)).unwrap();
                assert_eq!(ranged.items.len(), whole.items.len());
                for (ranged, whole) in ranged.items.iter().zip(&whole.items) {
                    assert_eq!(ranged.clip_path, "kept.m2ts");
                    assert_eq!(ranged.length, whole.length);
                    let (from, at) = (ranged.offset as usize, whole.offset as usize);
                    let length = whole.length as usize;
                    assert_eq!(file[from..from + length], clip[at..at + length], "{id}");
                }
            }
        }
        // A copy that needs more than was read is not made.
        let (listing, disc) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
        assert!(plan_ranges(&disc, &listing, &["99999".to_string()]).is_none());
        assert!(plan_ranges(&disc, &listing, &[]).is_none());
    }

    /// A DVD's title is not read as stretches of clips.
    #[test]
    fn a_dvd_is_not_read_as_stretches() {
        let scratch = tempfile::tempdir().unwrap();
        let files = crate::optical::dvd_fixture::dvd_files(&[
            crate::media::disc_pieces::tests::six_episodes(),
        ]);
        folder::store_navigation_blocking(scratch.path(), ID, &frame(&files)).unwrap();
        let (listing, disc) = probe_stored_navigation_blocking(scratch.path(), ID).unwrap();
        assert!(plan_ranges(&disc, &listing, &["1".to_string()]).is_none());
    }

    #[test]
    fn a_run_of_a_titles_chapters_is_not_made_alone() {
        let scratch = tempfile::tempdir().unwrap();
        let files = crate::optical::dvd_fixture::dvd_files(&[
            crate::media::disc_pieces::tests::six_episodes(),
        ]);
        folder::store_navigation_blocking(scratch.path(), ID, &frame(&files)).unwrap();
        let (listing, disc) =
            crate::optical::titles::probe_stored_titles_blocking(scratch.path(), ID, ["1.6-10"])
                .unwrap();
        let scan = TitleScan {
            count: 1,
            titles: vec![scanned(0, 1, &[1], Some(9_000))],
        };
        assert_eq!(
            chosen_requests(&disc, &listing, &scan, |id| id == "1.6-10"),
            [("1.6-10".to_string(), Err(OpticalTitleReason::PartOfClip))]
        );
    }

    #[test]
    fn a_missing_scan_asks_for_one() {
        let scratch = tempfile::tempdir().unwrap();
        folder::create_import_folder_blocking(scratch.path(), ID).unwrap();
        assert_eq!(
            read_scan_blocking(scratch.path(), ID),
            Err(refusal::OpticalReason::TitleScanRequired)
        );
    }
}
