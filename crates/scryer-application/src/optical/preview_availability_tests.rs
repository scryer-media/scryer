use super::*;
use crate::optical::test_harness::{Harness, IMPORT_ID, read_job, stranger};
use crate::transcoding::jobs::{OpticalPlacement, SourceExtent};

const FIRST: &str = "BDMV/STREAM/00001.m2ts";
const SECOND: &str = "BDMV/STREAM/00002.m2ts";

fn row(phase: OpticalReadPhase) -> OpticalImport {
    let mut row = OpticalImport::navigating(
        IMPORT_ID.into(),
        "user".into(),
        "worker".into(),
        "drive".into(),
        chrono::Utc::now(),
    );
    row.read_phase = phase;
    row
}

fn plays(files: &[&str]) -> Vec<String> {
    files.iter().map(|file| file.to_ascii_uppercase()).collect()
}

/// A running read of two files that delivered those of `here`.
fn job(here: &[u32]) -> TranscodeJob {
    let mut job = read_job(&[(FIRST, 10), (SECOND, 20)]);
    for (item, size) in [(0, 10), (1, 20)] {
        if here.contains(&item) {
            job.ledger.pieces.push(crate::optical::test_harness::piece(
                item,
                Path::new("/scratch/read-job/file"),
                size,
            ));
        }
    }
    job
}

fn arrived(job: &TranscodeJob) -> ArrivedFiles {
    ArrivedFiles::of(job, IMPORT_ID, Path::new("/scratch"))
}

fn during_read(files: &[&str], arrived: &ArrivedFiles) -> OpticalPreviewAvailability {
    availability_of(&row(OpticalReadPhase::Reading), &plays(files), arrived)
}

#[test]
fn a_title_can_be_previewed_once_every_file_it_plays_is_here() {
    let one = arrived(&job(&[0]));
    assert_eq!(
        during_read(&[FIRST], &one),
        OpticalPreviewAvailability::Available
    );
    assert_eq!(
        during_read(&[SECOND], &one),
        OpticalPreviewAvailability::NotCopiedYet
    );
    assert_eq!(
        during_read(&[FIRST, SECOND], &one),
        OpticalPreviewAvailability::NotCopiedYet
    );
    let both = arrived(&job(&[0, 1]));
    assert_eq!(
        during_read(&[FIRST, SECOND], &both),
        OpticalPreviewAvailability::Available
    );
    // A title no file is known of waits for the whole disc.
    assert_eq!(
        during_read(&[], &both),
        OpticalPreviewAvailability::NotCopiedYet
    );
}

#[test]
fn a_file_counts_only_as_the_running_read_accepted_it() {
    let mut earlier_run = job(&[0]);
    earlier_run.run = 2;
    let mut short = job(&[0]);
    short.ledger.pieces[0].size = 9;
    let mut outside = job(&[0]);
    outside.ledger.pieces[0].path = "/elsewhere/file".into();
    let mut placing = job(&[0]);
    placing.optical.as_mut().unwrap().placement = Some(OpticalPlacement::Moving);
    let mut ended = job(&[0]);
    ended.state = TranscodeJobState::Failed;
    for (what, job) in [
        ("another run", earlier_run),
        ("another length", short),
        ("outside the scratch", outside),
        ("moving away", placing),
        ("ended", ended),
    ] {
        assert!(arrived(&job).is_empty(), "{what}");
        assert_eq!(
            during_read(&[FIRST], &arrived(&job)),
            OpticalPreviewAvailability::NotCopiedYet,
            "{what}"
        );
    }
    assert!(ArrivedFiles::of(&job(&[0]), "another-import", Path::new("/scratch")).is_empty());
}

#[test]
fn an_import_says_why_no_title_of_it_can_be_previewed() {
    let none = ArrivedFiles::default();
    for (phase, expected) in [
        (
            OpticalReadPhase::Ready,
            OpticalPreviewAvailability::Available,
        ),
        (
            OpticalReadPhase::Failed,
            OpticalPreviewAvailability::ReadFailed,
        ),
        (
            OpticalReadPhase::Paused,
            OpticalPreviewAvailability::ReadFailed,
        ),
        (
            OpticalReadPhase::Queued,
            OpticalPreviewAvailability::NotCopiedYet,
        ),
        (
            OpticalReadPhase::HeldForDisc,
            OpticalPreviewAvailability::NotCopiedYet,
        ),
    ] {
        assert_eq!(
            availability_of(&row(phase), &plays(&[FIRST]), &none),
            expected
        );
    }
    let mut chosen = row(OpticalReadPhase::Ready);
    chosen.copy_mode = OpticalCopyMode::SelectedTitles;
    assert_eq!(
        availability_of(&chosen, &plays(&[FIRST]), &none),
        OpticalPreviewAvailability::SelectedTitlesOnly
    );
    let mut away = row(OpticalReadPhase::Ready);
    away.disc_place = scryer_domain::OpticalPlace::WORKER;
    assert_eq!(
        availability_of(&away, &plays(&[FIRST]), &none),
        OpticalPreviewAvailability::DiscOnWorker
    );
    let mut ended = row(OpticalReadPhase::Ready);
    ended.state = scryer_domain::OpticalImportState::Completed;
    assert_eq!(
        availability_of(&ended, &plays(&[FIRST]), &none),
        OpticalPreviewAvailability::ImportEnded
    );
}

/// What the reader could not vouch for holds back the copies, not the
/// previews: a disc that is here can be looked at before it is accepted.
#[test]
fn a_disc_waiting_to_be_accepted_can_be_previewed() {
    let mut unvouched = row(OpticalReadPhase::Ready);
    unvouched.unreadable_pending = true;
    assert_eq!(
        availability_of(&unvouched, &plays(&[FIRST]), &ArrivedFiles::default()),
        OpticalPreviewAvailability::Available
    );
    assert!(unvouched.unreadable_pending);
}

#[test]
fn a_source_is_read_from_the_accepted_files_or_not_at_all() {
    let tree = Path::new("/scratch/import/tree");
    let extent = |file: &str| SourceExtent {
        path: tree.join(file),
        offset: 3,
        length: 4,
    };
    let one = arrived(&job(&[0]));
    let source = TranscodeSource::Extents(vec![extent(FIRST), extent(FIRST)]);
    let TranscodeSource::Extents(here) = one.source(&source, tree).unwrap() else {
        panic!("extents stay extents");
    };
    assert_eq!(here.len(), 2);
    assert!(here.iter().all(|extent| {
        extent.path == Path::new("/scratch/read-job/file")
            && (extent.offset, extent.length) == (3, 4)
    }));
    assert_eq!(
        one.source(
            &TranscodeSource::Extents(vec![extent(FIRST), extent(SECOND)]),
            tree
        ),
        None
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn titles_become_available_as_the_read_delivers_their_files() {
    let harness = Harness::new(OpticalReadPhase::Reading);
    let (files, _) = crate::optical::titles::tests::disc();
    crate::optical::folder::store_navigation_blocking(
        harness.scratch(),
        IMPORT_ID,
        &crate::optical::titles::tests::frame(&files),
    )
    .unwrap();
    let length = files
        .iter()
        .find(|(path, _)| *path == FIRST)
        .map(|(_, data)| data.len() as u64)
        .unwrap();
    let mut job = read_job(&[(FIRST, length)]);
    harness.start_read(&job).await;
    let ask = |ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
        let harness = &harness;
        async move {
            harness
                .app
                .optical_preview_availability(&harness.admin, IMPORT_ID, &ids)
                .await
        }
    };
    let answer = ask(&["00002", "99999", "00001"]).await.unwrap();
    assert_eq!(
        answer
            .iter()
            .map(|title| (title.title_id.as_str(), title.availability))
            .collect::<Vec<_>>(),
        [
            ("00002", OpticalPreviewAvailability::NotCopiedYet),
            ("00001", OpticalPreviewAvailability::NotCopiedYet),
        ]
    );
    let accepted = harness.scratch().join("read-job/file");
    job.ledger
        .pieces
        .push(crate::optical::test_harness::piece(0, &accepted, length));
    harness.store_read(&job).await;
    // The navigation is not read again: what each title plays is held.
    std::fs::remove_dir_all(
        crate::optical::folder::import_folder(harness.scratch(), IMPORT_ID)
            .unwrap()
            .join(crate::optical::folder::NAV_FOLDER),
    )
    .unwrap();
    assert!(
        ask(&["00001", "00002"])
            .await
            .unwrap()
            .iter()
            .all(|title| title.availability == OpticalPreviewAvailability::Available)
    );

    let many = vec![String::from("00001"); MAX_PREVIEW_AVAILABILITY_TITLES + 1];
    assert_eq!(
        harness
            .app
            .optical_preview_availability(&harness.admin, IMPORT_ID, &many)
            .await
            .unwrap_err()
            .validation_reason(),
        Some(refusal::OpticalReason::PreviewLimit.code())
    );
    assert!(
        harness
            .app
            .optical_preview_availability(&stranger(), IMPORT_ID, &[])
            .await
            .is_err()
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_run_of_a_titles_chapters_waits_for_its_own_files_only() {
    use OpticalPreviewAvailability::{Available, NotCopiedYet};
    const FIRST_VIDEO: &str = "VIDEO_TS/VTS_01_1.VOB";
    let harness = Harness::new(OpticalReadPhase::Reading);
    let files =
        crate::optical::dvd_fixture::dvd_files(&[crate::media::disc_pieces::tests::six_episodes()]);
    crate::optical::folder::store_navigation_blocking(
        harness.scratch(),
        IMPORT_ID,
        &crate::optical::titles::tests::frame(&files),
    )
    .unwrap();
    let length = files
        .iter()
        .find(|(path, _)| *path == FIRST_VIDEO)
        .map(|(_, data)| data.len() as u64)
        .unwrap();
    let mut job = read_job(&[(FIRST_VIDEO, length)]);
    let accepted = harness.scratch().join("read-job/file");
    job.ledger
        .pieces
        .push(crate::optical::test_harness::piece(0, &accepted, length));
    harness.start_read(&job).await;
    let ask = async |ids: &[&str]| {
        let ids: Vec<String> = ids.iter().map(|id| id.to_string()).collect();
        harness
            .app
            .optical_preview_availability(&harness.admin, IMPORT_ID, &ids)
            .await
            .unwrap()
            .into_iter()
            .map(|title| (title.title_id, title.availability))
            .collect::<Vec<_>>()
    };
    let answer = |id: &str, says| (id.to_string(), says);
    // The whole title is asked about first, and held.
    assert_eq!(ask(&["1"]).await, [answer("1", NotCopiedYet)]);
    assert_eq!(
        ask(&["1.1-5", "1.6-10", "1", "1.30-40"]).await,
        [
            answer("1.1-5", Available),
            answer("1.6-10", NotCopiedYet),
            answer("1", NotCopiedYet),
        ]
    );
}
