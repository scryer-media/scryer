use super::*;

const ID: &str = "3e5a7c91-2b4d-4f60-8a1c-9d0e2f4b6c83";

fn arrived(id: &str, bytes: &[u8]) -> ArrivedTitle {
    ArrivedTitle {
        disc_title_id: id.into(),
        size: bytes.len() as u64,
        blake3: blake3::hash(bytes).to_hex().to_string(),
    }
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
    assert_eq!(read.of("00001"), Ok(&arrived("00001", b"first")));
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
    assert_eq!(read.of("00001"), Ok(&arrived("00001", b"first")));
    assert_eq!(read.of("00002"), Ok(&arrived("00002", b"second")));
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
        tests::{disc, frame},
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
