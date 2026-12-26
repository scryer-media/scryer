//! What a disc read sent stays its import's across runs: accepted files
//! survive their job, count as received, and go only with the import.

use super::*;
use crate::optical::folder;
use crate::optical::refusal::PassReason;
use crate::transcoding::jobs::{OpticalPlacement, OpticalReadKept};
use scryer_domain::{OpticalReadPhase, OpticalReadReport, OpticalReaderKind};
use std::path::{Path, PathBuf};
use std::sync::atomic::Ordering;

pub(super) const KEPT: Option<OpticalReadKept> = Some(OpticalReadKept {
    files: 1,
    damaged: 0,
    chunks_sent: 1,
    chunks_held: 0,
});

pub(super) async fn kept_read() -> RunningRead {
    kept_read_leaving(scryer_domain::OpticalDiscPlace::Scryer).await
}

/// [`kept_read`] of a read that leaves its disc at `place`.
pub(super) async fn kept_read_leaving(place: scryer_domain::OpticalDiscPlace) -> RunningRead {
    let read = running_read_leaving(OpticalReaderKind::MakeMkv, place).await;
    *read.f.link.scratch.lock().unwrap() = Some(read.scratch.path().to_path_buf());
    read
}

fn accepted_path(read: &RunningRead) -> PathBuf {
    folder::import_folder(read.scratch.path(), RUNNING_READ)
        .unwrap()
        .join(folder::READS_FOLDER)
        .join("ab/0.done")
}

/// Accept the read's one file for `run`, as the link keeps it for the
/// import, beside a piece of the run alone.
pub(super) async fn accept_kept(read: &RunningRead, run: u32) {
    let done = accepted_path(read);
    std::fs::create_dir_all(done.parent().unwrap()).unwrap();
    std::fs::write(&done, &read.clip).unwrap();
    std::fs::write(done.with_extension("map"), "synthetic map").unwrap();
    let own = own_piece(read, run);
    std::fs::write(&own, "synthetic piece").unwrap();
    let piece = |segment, path: &Path, size| TranscodePiece {
        run,
        segment: Some(segment),
        path: path.to_string_lossy().into_owned(),
        size,
        crc: None,
        item: (segment == 0).then_some(0),
        blake3: Some("ab".repeat(32)),
    };
    assert!(
        read.f
            .app
            .record_transcode_pieces(
                &read.worker,
                "read-job",
                vec![piece(0, &done, read.clip.len() as u64), piece(7, &own, 15),],
            )
            .await
            .expect("recorded")
    );
}

fn own_piece(read: &RunningRead, run: u32) -> PathBuf {
    read.scratch.path().join(format!("r{run}-own.piece"))
}

/// The accepted file and its map stand; the piece of the run alone went.
async fn only_the_kept_file_stays(read: &RunningRead, run: u32) {
    scratch_tidied(&read.f.app).await;
    let done = accepted_path(read);
    assert_eq!(std::fs::read(&done).expect("the accepted file"), read.clip);
    assert!(done.with_extension("map").exists());
    assert!(!own_piece(read, run).exists());
}

pub(super) async fn end(
    read: &RunningRead,
    run: u32,
    reason: Option<PassReason>,
    report: OpticalReadReport,
    kept: Option<OpticalReadKept>,
) {
    let outcome = if reason.is_none() {
        TranscodePassOutcome::Done
    } else {
        TranscodePassOutcome::Failed
    };
    read.f
        .app
        .optical_read_pass_ended(
            &read.worker,
            "read-job",
            run,
            pass_end(outcome, "PASS_SYNTHETIC"),
            reason,
            &report,
            kept,
        )
        .await
        .expect("answered");
    read.settled().await;
}

pub(super) async fn row(read: &RunningRead) -> scryer_domain::OpticalImport {
    read.imports.optical_rows.lock().await[0].clone()
}

#[tokio::test]
async fn an_accepted_file_survives_a_new_run_which_goes_on_from_it() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    lose_run_to_absence(&read.f, &read.worker).await;
    read.settled().await;
    assert_eq!(
        read.f.job("read-job").await.state,
        TranscodeJobState::Queued
    );
    let size = read.clip.len() as u64;
    assert_eq!(row(&read).await.received_bytes, size, "while it waits");
    read.f.pass().await;
    only_the_kept_file_stays(&read, 1).await;

    let job = read.f.job("read-job").await;
    assert_eq!((job.state, job.run), (TranscodeJobState::Running, 2));
    assert!(job.ledger.pieces.is_empty());
    assert_eq!(row(&read).await.received_bytes, size, "once it runs");
    let started = read.f.link.optical_started.lock().unwrap();
    let keeps: Vec<_> = started
        .iter()
        .map(|(_, start)| {
            let keep = start.keep.as_ref().expect("a kept read");
            assert!(keep.expires_at > Utc::now());
            (start.run, keep.import_id.as_str())
        })
        .collect();
    assert_eq!(keeps, [(1, RUNNING_READ), (2, RUNNING_READ)]);
    let files: Vec<_> = started.iter().map(|(_, start)| &start.files).collect();
    assert_eq!(files[0], files[1], "the same read again");
}

#[tokio::test]
async fn an_accepted_file_survives_the_end_of_its_job() {
    let failed = kept_read().await;
    accept_kept(&failed, 1).await;
    let report = OpticalReadReport {
        reader: Some(OpticalReaderKind::MakeMkv),
        ..Default::default()
    };
    end(&failed, 1, Some(PassReason::ReadIncomplete), report, KEPT).await;
    assert_eq!(row(&failed).await.read_phase, OpticalReadPhase::Failed);
    only_the_kept_file_stays(&failed, 1).await;

    let cancelled = kept_read().await;
    accept_kept(&cancelled, 1).await;
    cancelled
        .f
        .app
        .cancel_transcode_job_now("read-job")
        .await
        .expect("cancelled");
    cancelled.settled().await;
    only_the_kept_file_stays(&cancelled, 1).await;
}

/// The chunks of unfinished files count too, as the link finds them, also
/// for a read that failed.
#[tokio::test]
async fn what_is_held_of_unfinished_files_is_counted_when_a_run_ends() {
    let read = kept_read().await;
    read.f.link.optical_held.store(3, Ordering::SeqCst);
    lose_run_to_absence(&read.f, &read.worker).await;
    read.settled().await;
    assert_eq!(row(&read).await.received_bytes, 3);
    read.f.pass().await;
    assert_eq!(row(&read).await.received_bytes, 3);
    read.f.link.optical_held.store(5, Ordering::SeqCst);
    end(
        &read,
        2,
        Some(PassReason::ReadIncomplete),
        OpticalReadReport::default(),
        KEPT,
    )
    .await;
    let row = row(&read).await;
    assert_eq!(
        (row.read_phase, row.received_bytes),
        (OpticalReadPhase::Failed, 5)
    );
}

/// A run that finds every file held places the read, and tells nothing of
/// the disc: the earlier run's reader stands, and no disc is ejected, as
/// the one in the drive was not looked at.
#[tokio::test]
async fn a_run_that_finds_every_file_held_places_the_read_as_it_was_told() {
    let read = kept_read().await;
    read.imports.optical_rows.lock().await[0].reader_kind = Some(OpticalReaderKind::MakeMkv);
    accept_kept(&read, 1).await;
    // Only the files of the import are its pieces.
    read.f
        .app
        .withdraw_transcode_piece(&read.worker, "read-job", 1, 7)
        .await
        .expect("withdrawn");
    end(&read, 1, None, OpticalReadReport::default(), None).await;
    let row = row(&read).await;
    assert_eq!(row.read_phase, OpticalReadPhase::Ready);
    assert_eq!(row.reader_kind, Some(OpticalReaderKind::MakeMkv));
    assert_eq!(read.ejected(), 0);
    assert!(!accepted_path(&read).exists(), "moved into the disc folder");
}

/// A file sent again with other bytes is no piece of the read until it is
/// accepted again.
#[tokio::test]
async fn a_withdrawn_file_is_wanted_again() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    let withdraw = async |run| {
        read.f
            .app
            .withdraw_transcode_piece(&read.worker, "read-job", run, 0)
            .await
            .expect("answered");
        read.f.job("read-job").await.ledger.pieces.len()
    };
    assert_eq!(withdraw(2).await, 2, "another run's");
    assert_eq!(withdraw(1).await, 1);
    end(&read, 1, None, OpticalReadReport::default(), KEPT).await;
    assert_ne!(row(&read).await.read_phase, OpticalReadPhase::Ready);
    assert!(accepted_path(&read).exists());
}

/// What is held is counted anew once a file was withdrawn: chunks of it may
/// still be there, and none of it counts as received that is not.
#[tokio::test]
async fn what_is_held_is_counted_again_when_a_file_is_withdrawn() {
    let read = kept_read().await;
    let size = read.clip.len() as u64;
    accept_kept(&read, 1).await;
    read.f.link.optical_held.store(size, Ordering::SeqCst);
    lose_run_to_absence(&read.f, &read.worker).await;
    read.settled().await;
    read.f.pass().await;
    let held = async || {
        let job = read.f.job("read-job").await;
        (job.run, job.optical.expect("a disc read").held_bytes)
    };
    assert_eq!(held().await, (2, size));
    accept_kept(&read, 2).await;
    read.f.link.optical_held.store(3, Ordering::SeqCst);
    read.f
        .app
        .withdraw_transcode_piece(&read.worker, "read-job", 2, 0)
        .await
        .expect("withdrawn");
    read.settled().await;
    assert_eq!(held().await, (2, 3));
}

/// Scryer stopped while the files went into the disc folder: the next start
/// finishes that, and gives the read to no worker.
#[tokio::test]
async fn a_start_finishes_a_placement_scryer_stopped_in() {
    for placement in [OpticalPlacement::Moving, OpticalPlacement::Moved] {
        let read = kept_read().await;
        accept_kept(&read, 1).await;
        let mut job = read.f.job("read-job").await;
        let target = folder::import_folder(read.scratch.path(), RUNNING_READ)
            .unwrap()
            .join(folder::TREE_FOLDER)
            .join(&job.optical.as_ref().unwrap().files[0].path);
        std::fs::rename(accepted_path(&read), &target).unwrap();
        job.optical.as_mut().unwrap().placement = Some(placement);
        if placement == OpticalPlacement::Moved {
            job.ledger.pieces.clear();
        }
        read.f.jobs.update(&job, None).await.expect("stored");

        let app = restarted(&read.f);
        let given = app
            .transcode_assignment_for_worker(&read.worker)
            .await
            .expect("loaded");
        assert!(
            given.iter().all(|given| given.drive.is_none()),
            "{placement:?}"
        );
        within_deadline("the placement", app.transcode_queue().optical_tasks_ended()).await;
        assert_eq!(
            row(&read).await.read_phase,
            OpticalReadPhase::Ready,
            "{placement:?}"
        );
        assert_eq!(std::fs::read(&target).unwrap(), read.clip);
        assert_eq!(
            disc_read_runs(&read.f, &read.worker),
            [(1, 4)],
            "no second run"
        );
    }
}

/// The import's end lets go of its reads while their folder is still there,
/// so nothing more is received into it, and then removes them.
#[tokio::test]
async fn a_cancelled_import_lets_go_of_its_reads_before_their_folder_goes() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    let other = read.scratch.path().join("optical/neighbour.txt");
    std::fs::write(&other, "synthetic neighbour").unwrap();
    read.f
        .app
        .cancel_optical_import(&read.f.admin, RUNNING_READ)
        .await
        .expect("cancelled");
    read.settled().await;
    let released = read.f.link.optical_released.lock().unwrap().clone();
    assert_eq!(released.first(), Some(&(RUNNING_READ.to_owned(), true)));
    assert!(!accepted_path(&read).exists());
    assert!(other.exists());
}

/// End run 1 of the read in a task and wait until its files are about to
/// move, held there by the gate.
async fn end_held_at_its_placement(
    read: &RunningRead,
) -> (
    Arc<crate::transcoding::jobs::ProofGate>,
    tokio::task::JoinHandle<crate::AppResult<crate::transcoding::jobs::TranscodeRunAnswer>>,
) {
    let gate = Arc::new(crate::transcoding::jobs::ProofGate::default());
    read.f.app.hold_transcode_placements(gate.clone());
    let (app, worker) = (read.f.app.clone(), read.worker.clone());
    let ended = tokio::spawn(async move {
        app.optical_read_pass_ended(
            &worker,
            "read-job",
            1,
            pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
            None,
            &OpticalReadReport::default(),
            KEPT,
        )
        .await
    });
    within_deadline("the placement to begin", gate.entered.acquire())
        .await
        .expect("gate open")
        .forget();
    (gate, ended)
}

/// While a read's files move, the queue goes on: it hands out work and
/// answers. Only the read itself is left alone, whatever is asked of it.
#[tokio::test]
async fn the_queue_goes_on_while_the_files_of_a_read_move() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    let (gate, ended) = end_held_at_its_placement(&read).await;
    let app = &read.f.app;

    let refused = within_deadline(
        "a cancel",
        app.cancel_transcode_job(&read.f.admin, "read-job"),
    )
    .await
    .expect_err("not while its files move");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::JobReason::StateConflict.code())
    );
    let refused = within_deadline("a pause", app.pause_transcode_job_now("read-job"))
        .await
        .expect_err("not while its files move");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::JobReason::StateConflict.code())
    );
    within_deadline(
        "a withdrawal",
        app.withdraw_transcode_piece(&read.worker, "read-job", 1, 0),
    )
    .await
    .expect("answered");
    within_deadline("a pass of the dispatcher", read.f.pass()).await;
    // Its worker tells the same end again.
    within_deadline(
        "the end told again",
        app.optical_read_pass_ended(
            &read.worker,
            "read-job",
            1,
            pass_end(TranscodePassOutcome::Failed, "PASS_SYNTHETIC"),
            Some(PassReason::ReadIncomplete),
            &OpticalReadReport::default(),
            KEPT,
        ),
    )
    .await
    .expect("answered");
    let job = read.f.job("read-job").await;
    assert_eq!((job.state, job.run), (TranscodeJobState::Running, 1));
    assert_eq!(
        job.optical.expect("a disc read").placement,
        Some(OpticalPlacement::Moving)
    );
    assert!(accepted_path(&read).exists());

    gate.release.add_permits(1);
    within_deadline("the read's end", ended)
        .await
        .expect("no panic")
        .expect("answered");
    read.settled().await;
    assert_eq!(
        read.f.job("read-job").await.state,
        TranscodeJobState::Placed
    );
    assert_eq!(row(&read).await.read_phase, OpticalReadPhase::Ready);
    assert!(!accepted_path(&read).exists(), "moved into the disc folder");
    assert_eq!(disc_read_runs(&read.f, &read.worker), [(1, 4)]);
}

/// An import cancelled while its files are about to move is gone: the move
/// makes no folder for it again, and touches nothing beside it.
#[tokio::test]
async fn an_import_cancelled_while_its_files_move_stays_gone() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    let folder = folder::import_folder(read.scratch.path(), RUNNING_READ).unwrap();
    let neighbour = folder.with_file_name("neighbour.txt");
    std::fs::write(&neighbour, "synthetic neighbour").unwrap();
    let (gate, ended) = end_held_at_its_placement(&read).await;
    within_deadline(
        "the import's cancel",
        read.f
            .app
            .cancel_optical_import(&read.f.admin, RUNNING_READ),
    )
    .await
    .expect("cancelled");
    assert!(!folder.exists());
    gate.release.add_permits(1);
    within_deadline("the read's end", ended)
        .await
        .expect("no panic")
        .expect("answered");
    read.settled().await;
    assert!(!folder.exists());
    assert_eq!(
        std::fs::read_to_string(&neighbour).unwrap(),
        "synthetic neighbour"
    );
    assert_eq!(
        row(&read).await.state,
        scryer_domain::OpticalImportState::Cancelled
    );
    assert!(!read.f.job("read-job").await.state.is_open());
}

pub(super) async fn kept_titles_read() -> RunningRead {
    let read = running_titles_read().await;
    *read.f.link.scratch.lock().unwrap() = Some(read.scratch.path().to_path_buf());
    read
}

fn title_bytes(item: u32) -> String {
    format!("synthetic title {item}")
}

/// Accept the title at `item` for `run`, as the link keeps it.
pub(super) async fn accept_kept_title(read: &RunningRead, run: u32, item: u32) -> PathBuf {
    let bytes = title_bytes(item);
    let done = accepted_path(read).with_file_name(format!("{item}.done"));
    std::fs::create_dir_all(done.parent().unwrap()).unwrap();
    std::fs::write(&done, &bytes).unwrap();
    let piece = TranscodePiece {
        run,
        segment: Some(item),
        path: done.to_string_lossy().into_owned(),
        size: bytes.len() as u64,
        crc: None,
        item: Some(item),
        blake3: Some(blake3::hash(bytes.as_bytes()).to_hex().to_string()),
    };
    assert!(
        read.f
            .app
            .record_transcode_pieces(&read.worker, "read-job", vec![piece])
            .await
            .expect("recorded")
    );
    done
}

fn placed_title(read: &RunningRead, id: &str) -> PathBuf {
    crate::optical::chosen_titles::title_path(read.scratch.path(), RUNNING_READ, id).unwrap()
}

const SKIPPED: Option<scryer_domain::OpticalTitleReason> =
    Some(scryer_domain::OpticalTitleReason::Skipped);

/// Titles of which one could not be sent are not placed yet: the same read
/// runs again, as its worker kept that title and needs no disc to send it.
#[tokio::test]
async fn a_title_that_could_not_be_sent_is_sent_by_the_next_run() {
    let read = kept_titles_read().await;
    let first = accept_kept_title(&read, 1, 0).await;
    let report = read.titles_report(&[("00001", None), ("00002", SKIPPED)]);
    end(&read, 1, Some(PassReason::UploadFailed), report, KEPT).await;
    assert_eq!(
        read.f.job("read-job").await.state,
        TranscodeJobState::Queued
    );
    assert!(!placed_title(&read, "00001").exists());
    read.f.pass().await;
    scratch_tidied(&read.f.app).await;
    assert_eq!(std::fs::read_to_string(&first).unwrap(), title_bytes(0));
    {
        let started = read.f.link.optical_started.lock().unwrap();
        let [(_, one), (_, two)] = started.as_slice() else {
            panic!("two runs: {started:?}");
        };
        assert_eq!((one.run, two.run), (1, 2));
        assert_eq!((&one.titles, &one.files), (&two.titles, &two.files));
        let import = |start: &crate::transcoding::jobs::OpticalReadStart| {
            start.keep.as_ref().map(|keep| keep.import_id.clone())
        };
        assert_eq!(import(two).as_deref(), Some(RUNNING_READ));
    }
    for item in 0..2 {
        accept_kept_title(&read, 2, item).await;
    }
    let report = read.titles_report(&[("00001", None), ("00002", None)]);
    end(&read, 2, Some(PassReason::DiscUnreadable), report, KEPT).await;
    assert_eq!(
        read.f.job("read-job").await.state,
        TranscodeJobState::Placed
    );
    for (item, id) in [(0, "00001"), (1, "00002")] {
        assert_eq!(
            std::fs::read_to_string(placed_title(&read, id)).unwrap(),
            title_bytes(item)
        );
    }
}

/// The runs that send the rest are bounded, and after them what arrived is
/// the import's. A run whose files are its own alone has nothing to go on
/// from, so what arrived is placed at once.
#[tokio::test]
async fn titles_that_arrived_are_placed_when_no_run_can_send_the_rest() {
    let failed = [("00001", None), ("00002", SKIPPED)];
    let read = kept_titles_read().await;
    let last = 1 + crate::transcoding::jobs::OpticalRead::MOST_AUTOMATIC_RUNS;
    for run in 1..=last {
        accept_kept_title(&read, run, 0).await;
        let report = read.titles_report(&failed);
        end(&read, run, Some(PassReason::UploadFailed), report, KEPT).await;
        read.f.pass().await;
    }
    assert_eq!(disc_read_runs(&read.f, &read.worker).len(), last as usize);

    let alone = kept_titles_read().await;
    alone.accept_title(0).await;
    let report = alone.titles_report(&failed);
    end(&alone, 1, Some(PassReason::UploadFailed), report, None).await;

    for read in [&read, &alone] {
        assert_eq!(
            read.f.job("read-job").await.state,
            TranscodeJobState::Placed
        );
        assert!(placed_title(read, "00001").exists());
        assert!(!placed_title(read, "00002").exists());
    }
}

/// Scryer stopped while the titles moved: the next start finishes that by
/// what the worker had said of them, and gives the read to no worker.
#[tokio::test]
async fn a_start_finishes_the_placement_of_titles_scryer_stopped_in() {
    let read = kept_titles_read().await;
    let first = accept_kept_title(&read, 1, 0).await;
    accept_kept_title(&read, 1, 1).await;
    let mut job = read.f.job("read-job").await;
    let optical = job.optical.as_mut().unwrap();
    optical.placement = Some(OpticalPlacement::Moving);
    optical.title_ends = read
        .titles_report(&[("00001", None), ("00002", None)])
        .titles;
    let to = placed_title(&read, "00001");
    std::fs::create_dir_all(to.parent().unwrap()).unwrap();
    std::fs::rename(&first, &to).unwrap();
    read.f.jobs.update(&job, None).await.expect("stored");

    let app = restarted(&read.f);
    let given = app
        .transcode_assignment_for_worker(&read.worker)
        .await
        .expect("loaded");
    assert!(given.iter().all(|given| given.drive.is_none()));
    within_deadline("the placement", app.transcode_queue().optical_tasks_ended()).await;
    assert_eq!(row(&read).await.read_phase, OpticalReadPhase::Ready);
    for (item, id) in [(0, "00001"), (1, "00002")] {
        assert_eq!(
            std::fs::read_to_string(placed_title(&read, id)).unwrap(),
            title_bytes(item)
        );
    }
    assert_eq!(disc_read_runs(&read.f, &read.worker), [(1, 4)]);
}
