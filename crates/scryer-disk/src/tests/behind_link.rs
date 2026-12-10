//! Nothing is written behind a link below a library root: placements,
//! folder creation and the other writes against the scripted backend, with
//! the resolves each one costs.

use super::*;

const SOURCE: &str = "/srv/fixture-media/incoming/sample.mkv";
const FOLDER: &str = "/srv/fixture-media/Fixture Show";
const DEST: &str = "/srv/fixture-media/Fixture Show/sample.mkv";
const SEASON: &str = "/srv/fixture-media/Fixture Show/Season 01";
const ELSEWHERE: &str = "/mnt/fixture-store/Fixture Show";

fn moving() -> Placement {
    Placement {
        method: Method::Move,
        fallback: Fallback::None,
        replace: Replace::Never,
        verify: Verify::Quick,
        parents: Parents::MustExist,
    }
}

/// A folder that is a link: what a read that does not follow it answers.
fn link() -> RawStat {
    RawStat {
        kind: EntryKind::Symlink,
        ..dir()
    }
}

/// The names read without following, past the source the placement reads.
fn confirming_reads(backend: &Scripted) -> Vec<PathBuf> {
    let source = p(SOURCE);
    backend
        .paths_of("lstat")
        .into_iter()
        .filter(|path| *path != source)
        .collect()
}

fn scripted() -> (Disk, Arc<Scripted>) {
    owner(&ManualClock::at(at(0)))
}

/// What the backend was asked to write, reserve or create.
fn writes(backend: &Scripted) -> usize {
    [
        "rename",
        "rename_no_replace",
        "rename_claimed",
        "hard_link",
        "symlink",
        "create_dir",
        "create_dir_all",
        "write",
        "write_new",
        "open",
    ]
    .iter()
    .map(|operation| backend.calls_of(operation))
    .sum()
}

#[test]
fn a_placement_into_a_linked_title_folder_is_refused_before_it_writes() {
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(link()));
    backend.resolves_to(FOLDER, ELSEWHERE);

    let refused = disk
        .place_blocking(&p(SOURCE), &p(DEST), moving())
        .expect_err("behind a link");

    assert_eq!(refused.refused, Refused::LinkNotFollowed);
    assert_eq!(refused.refused.reason(), reason::DISK_LINK_NOT_FOLLOWED);
    assert!(!refused.destination_written);
    assert_eq!(writes(&backend), 0);
    // The folder, then the root once; the mismatch is confirmed by reading
    // the folder below the root, which is the link.
    assert_eq!(backend.paths_of("canonicalize"), [p(FOLDER), p(ROOT)]);
    assert_eq!(confirming_reads(&backend), [p(FOLDER)]);
}

#[tokio::test]
async fn the_async_placement_is_refused_before_it_takes_a_thread() {
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(link()));
    backend.resolves_to(FOLDER, ELSEWHERE);

    let refused = disk
        .place(SOURCE, DEST, moving())
        .await
        .expect_err("behind a link");

    assert_eq!(refused.refused, Refused::LinkNotFollowed);
    assert_eq!(writes(&backend), 0);
    assert_eq!(backend.paths_of("canonicalize"), [p(FOLDER), p(ROOT)]);
}

#[test]
fn a_linked_library_root_takes_placements() {
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(dir()));
    backend.resolves_to(ROOT, "/mnt/fixture-real-root");
    backend.resolves_to(FOLDER, "/mnt/fixture-real-root/Fixture Show");

    let placed = disk
        .place_blocking(&p(SOURCE), &p(DEST), moving())
        .expect("placed");

    assert_eq!(placed.done, Done::Renamed);
}

#[test]
fn a_linked_file_in_a_real_folder_is_still_replaced() {
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(dir()));
    let mut link = file(5);
    link.kind = EntryKind::Symlink;
    backend.stat_is(DEST, Ok(link));
    let policy = Placement {
        replace: Replace::Allowed,
        ..moving()
    };

    let placed = disk
        .place_blocking(&p(SOURCE), &p(DEST), policy)
        .expect("placed");

    assert_eq!(placed.done, Done::Renamed);
    assert_eq!(backend.paths_of("rename"), [p(SOURCE)]);
}

/// A season folder not made yet is judged by the nearest folder on the way
/// that is there: one resolve for each that is not, then that one.
#[test]
fn a_folder_not_there_yet_is_judged_by_the_nearest_one_that_is() {
    for linked in [true, false] {
        let (disk, backend) = scripted();
        backend.fails("canonicalize", SEASON, io::ErrorKind::NotFound);
        if linked {
            backend.resolves_to(FOLDER, ELSEWHERE);
            backend.stat_is(FOLDER, Ok(link()));
        }
        let dest = p(SEASON).join("sample.mkv");
        let policy = Placement {
            parents: Parents::Create,
            ..moving()
        };

        let placed = disk.place_blocking(&p(SOURCE), &dest, policy);

        assert_eq!(
            backend.paths_of("canonicalize"),
            [p(SEASON), p(FOLDER), p(ROOT)],
            "{linked}"
        );
        if linked {
            assert_eq!(
                placed.expect_err("behind a link").refused,
                Refused::LinkNotFollowed
            );
            assert_eq!(writes(&backend), 0);
            assert_eq!(confirming_reads(&backend), [p(FOLDER)]);
        } else {
            assert_eq!(placed.expect("placed").done, Done::Renamed);
            assert_eq!(backend.paths_of("create_dir_all"), [p(SEASON)]);
        }
    }
}

/// Files placed into one folder in one unit of work ask once; the root is
/// resolved once for every unit of work after it.
#[tokio::test]
async fn one_unit_of_work_resolves_its_folder_once() {
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(dir()));
    let read = disk
        .read_before_placing(&p(SOURCE), &p(DEST), moving())
        .await
        .expect("read");
    for name in ["sample.mkv", "sample.en.srt"] {
        disk.place_after_reading(SOURCE, p(FOLDER).join(name), moving(), &read)
            .await
            .expect("placed");
    }
    assert_eq!(backend.paths_of("canonicalize"), [p(FOLDER), p(ROOT)]);

    disk.place(SOURCE, DEST, moving()).await.expect("placed");
    assert_eq!(
        backend.paths_of("canonicalize"),
        [p(FOLDER), p(ROOT), p(FOLDER)]
    );
}

/// The root pointed elsewhere since it was resolved is resolved again
/// before a folder is refused.
#[test]
fn a_root_pointed_elsewhere_is_resolved_again() {
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(dir()));
    disk.place_blocking(&p(SOURCE), &p(DEST), moving())
        .expect("placed");
    backend.resolves_to(ROOT, "/mnt/fixture-new-root");
    backend.resolves_to(FOLDER, "/mnt/fixture-new-root/Fixture Show");

    disk.place_blocking(&p(SOURCE), &p(DEST), moving())
        .expect("placed");

    assert_eq!(
        backend.paths_of("canonicalize"),
        [p(FOLDER), p(ROOT), p(FOLDER), p(ROOT)]
    );
}

#[test]
fn folders_and_files_are_not_made_behind_a_link() {
    let (disk, backend) = scripted();
    backend.fails("canonicalize", SEASON, io::ErrorKind::NotFound);
    backend.resolves_to(FOLDER, ELSEWHERE);
    backend.stat_is(FOLDER, Ok(link()));
    let refused = |error: DiskError| error.reason();
    let season = p(SEASON);
    let file = season.join("sample.nfo");

    assert_eq!(
        refused(
            disk.create_dir_blocking(&season, Parents::Create)
                .unwrap_err()
        ),
        reason::DISK_LINK_NOT_FOLLOWED
    );
    assert_eq!(
        refused(
            disk.write_durable_blocking(&file, b"nfo", Replace::Allowed, Access::Default)
                .unwrap_err()
        ),
        reason::DISK_LINK_NOT_FOLLOWED
    );
    assert_eq!(
        refused(
            disk.stage_blocking(&file, Parents::Create, Access::Default)
                .err()
                .expect("refused")
        ),
        reason::DISK_LINK_NOT_FOLLOWED
    );
    assert_eq!(
        refused(disk.move_replacing_blocking(&p(SOURCE), &file).unwrap_err()),
        reason::DISK_LINK_NOT_FOLLOWED
    );
    assert_eq!(
        refused(disk.move_exclusive_blocking(&p(SOURCE), &file).unwrap_err()),
        reason::DISK_LINK_NOT_FOLLOWED
    );
    assert_eq!(
        refused(
            disk.link_blocking(&p(SOURCE), &file, Link::Hard)
                .unwrap_err()
        ),
        reason::DISK_LINK_NOT_FOLLOWED
    );
    assert_eq!(writes(&backend), 0);
}

#[test]
fn a_path_under_no_library_root_is_not_resolved() {
    let (disk, backend) = scripted();
    let dest = p("/var/fixture-app/cache/sample.bin");
    backend.stat_is("/var/fixture-app/cache", Ok(dir()));

    disk.place_blocking(&p(SOURCE), &dest, moving())
        .expect("placed");
    disk.create_dir_blocking(&p("/var/fixture-app/cache/sub"), Parents::Create)
        .expect("made");

    assert_eq!(backend.calls_of("canonicalize"), 0);
}

/// A resolved path that differs from the spelled one with no link below the
/// root is allowed: the mismatch is confirmed by reading each folder below
/// the root, links not followed, and none is a link. Another Unicode form of
/// the same name, a short name, and letter case on a filesystem that folds
/// it where the compare does not, each differ this way.
#[test]
fn a_resolved_path_spelled_another_way_with_no_link_is_allowed() {
    let cafe = "/srv/fixture-media/Fixture Caf\u{e9}";
    let nested = "/srv/fixture-media/Fixture Show/Season 01";
    let mut cases = vec![
        // Spelled NFC, held NFD on disk.
        (cafe, "/srv/fixture-media/Fixture Cafe\u{301}", vec![cafe]),
        // A short name for a folder on the way: every folder read.
        (
            nested,
            "/srv/fixture-media/FIXTUR~1/Season 01",
            vec![FOLDER, nested],
        ),
    ];
    // Letter case, where the compare keeps it: a Linux SMB, NTFS or
    // casefolded mount folds it on disk.
    if cfg!(not(any(target_os = "macos", windows))) {
        cases.push((FOLDER, "/srv/fixture-media/fixture show", vec![FOLDER]));
        cases.push((
            nested,
            "/srv/fixture-media/FIXTURE SHOW/season 01",
            vec![FOLDER, nested],
        ));
    }
    for (folder, resolved, reads) in cases {
        let (disk, backend) = scripted();
        for path in [cafe, FOLDER, nested] {
            backend.stat_is(path, Ok(dir()));
        }
        backend.resolves_to(folder, resolved);
        let dest = p(folder).join("sample.mkv");

        let placed = disk.place_blocking(&p(SOURCE), &dest, moving());

        assert_eq!(placed.expect("placed").done, Done::Renamed, "{resolved}");
        // The folder and the root, resolved for the first time, so not
        // again before looking.
        assert_eq!(
            backend.paths_of("canonicalize"),
            [p(folder), p(ROOT)],
            "{resolved}"
        );
        // Where the compare already equates the two (macOS and Windows fold
        // letter case and Unicode form), nothing is read.
        let reads: Vec<PathBuf> = match crate::same_spelling(&p(resolved), &p(folder)) {
            true => Vec::new(),
            false => reads.into_iter().map(p).collect(),
        };
        assert_eq!(confirming_reads(&backend), reads, "{resolved}");
    }
}

/// A link further down the chain is found by reading from the root down,
/// and the read stops at it.
#[test]
fn a_link_below_a_real_folder_is_found_reading_down() {
    let nested = "/srv/fixture-media/Fixture Show/Season 01";
    let (disk, backend) = scripted();
    backend.stat_is(FOLDER, Ok(dir()));
    backend.stat_is(nested, Ok(link()));
    backend.resolves_to(nested, "/mnt/fixture-store/Season 01");
    let dest = p(nested).join("sample.mkv");

    let refused = disk
        .place_blocking(&p(SOURCE), &dest, moving())
        .expect_err("behind a link");

    assert_eq!(refused.refused, Refused::LinkNotFollowed);
    assert_eq!(backend.paths_of("canonicalize"), [p(nested), p(ROOT)]);
    assert_eq!(confirming_reads(&backend), [p(FOLDER), p(nested)]);
    assert_eq!(writes(&backend), 0);
}

/// A spelled path holding `.` and `..` is not normalised first: it resolves
/// to another spelling, and with no link on the way it is allowed.
#[test]
fn a_spelled_path_with_dot_components_and_no_link_is_allowed() {
    let (disk, backend) = scripted();
    let spelled = "/srv/fixture-media/./Fixture Show/Season 01/..";
    backend.stat_is(spelled, Ok(dir()));
    backend.resolves_to(spelled, FOLDER);
    for path in [
        FOLDER,
        "/srv/fixture-media/Fixture Show/Season 01",
        "/srv/fixture-media/Fixture Show/Season 01/..",
    ] {
        backend.stat_is(path, Ok(dir()));
    }

    let made = disk.create_dir_blocking(&p(spelled), Parents::Create);

    assert!(made.is_ok(), "{made:?}");
    assert!(
        confirming_reads(&backend)
            .iter()
            .all(|path| path.starts_with(ROOT)),
        "{:?}",
        confirming_reads(&backend)
    );
}
