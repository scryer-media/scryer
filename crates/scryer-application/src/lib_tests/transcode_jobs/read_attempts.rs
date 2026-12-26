//! A disc read whose reader fails is tried again by itself, three attempts
//! in all, and is then paused for the operator.

use super::*;
use crate::optical::refusal::{self as optical_refusal, OpticalReason, PassReason};
use crate::transcoding::jobs::OpticalRead;
use resumed_reads::{KEPT, accept_kept, accept_kept_title, end, kept_read, kept_titles_read, row};
use scryer_domain::{
    MOST_OPTICAL_READ_ATTEMPTS, OpticalReadAttempts, OpticalReadFailure, OpticalReadPhase,
    OpticalReadReport, OpticalReaderKind, OpticalReaderTried, OpticalTitleReason,
    OpticalUnreadableFile,
};

fn clock(seconds: i64) -> chrono::DateTime<Utc> {
    chrono::DateTime::from_timestamp(1_900_000_000 + seconds, 0).unwrap()
}

fn tried(reader: OpticalReaderKind, reason: PassReason) -> OpticalReadReport {
    OpticalReadReport {
        reader: Some(reader),
        tried: vec![OpticalReaderTried {
            reader,
            end: Some(reason.code().into()),
            cause: None,
            read_bytes: None,
            total_bytes: None,
        }],
        ..Default::default()
    }
}

/// End `run` with `reason` at `seconds` on the queue's clock.
async fn fail_at(read: &RunningRead, run: u32, seconds: i64, reason: PassReason) {
    read.f
        .app
        .transcode_queue()
        .set_schedule_now(clock(seconds));
    let report = tried(OpticalReaderKind::MakeMkv, reason);
    end(read, run, Some(reason), report, KEPT).await;
}

/// Pass the queue at `seconds` on its clock and tell the runs started.
async fn runs_at(read: &RunningRead, seconds: i64) -> usize {
    read.f
        .app
        .transcode_queue()
        .set_schedule_now(clock(seconds));
    read.f.pass().await;
    disc_read_runs(&read.f, &read.worker).len()
}

/// A reader that fails after a file came is tried again after a short wait,
/// which a restart of Scryer does not shorten; the file stays counted, and
/// the read that then ends whole is placed.
#[tokio::test]
async fn a_failed_attempt_is_followed_by_one_that_goes_on_from_its_files() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    fail_at(&read, 1, 0, PassReason::ReaderFailed).await;

    let waiting = row(&read).await;
    assert_eq!(waiting.read_phase, OpticalReadPhase::Queued);
    assert_eq!(waiting.attention_code, None);
    assert_eq!(
        waiting.attempts,
        OpticalReadAttempts {
            attempt: 2,
            finished_files: 1,
            total_files: 1,
            last_failure: Some(OpticalReadFailure::ReaderFailed),
            retry_at: Some(clock(30)),
        }
    );
    assert_eq!(waiting.received_bytes, read.clip.len() as u64);

    let changes_at = read.f.app.transcode_dispatch_pass().await.expect("a pass");
    assert_eq!(changes_at, Some(clock(30)), "the queue wakes for it");
    assert_eq!(runs_at(&read, 29).await, 1);
    let app = restarted(&read.f);
    app.transcode_queue().set_schedule_now(clock(29));
    app.transcode_dispatch_pass().await.expect("a pass");
    assert_eq!(disc_read_runs(&read.f, &read.worker).len(), 1);
    app.transcode_queue().set_schedule_now(clock(30));
    app.transcode_dispatch_pass().await.expect("a pass");
    assert_eq!(disc_read_runs(&read.f, &read.worker).len(), 2);

    let read = RunningRead {
        f: Fixture { app, ..read.f },
        ..read
    };
    let running = read.f.job("read-job").await;
    let optical = running.optical.as_ref().expect("a read");
    assert_eq!((running.run, optical.retry_at), (2, None));
    assert_eq!(optical.readers, [OpticalReaderKind::MakeMkv]);
    let on = row(&read).await;
    assert_eq!(on.received_bytes, read.clip.len() as u64, "never back");
    assert_eq!((on.attempts.attempt, on.attempts.finished_files), (2, 1));

    accept_kept(&read, 2).await;
    end(&read, 2, None, OpticalReadReport::default(), KEPT).await;
    let placed = row(&read).await;
    assert_eq!(placed.read_phase, OpticalReadPhase::Ready);
    assert_eq!(placed.attempts.finished_files, 1);
}

/// The third failed attempt is the last: the read is paused for the
/// operator with its reason, and nothing starts by itself any more.
#[tokio::test]
async fn a_read_that_failed_three_times_is_paused_with_its_reason() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    // What the disk says of the file from here on.
    let held = std::sync::atomic::Ordering::SeqCst;
    let size = read.clip.len() as u64;
    read.f.link.optical_held.store(size, held);
    read.f.link.optical_held_files.store(1, held);
    fail_at(&read, 1, 0, PassReason::ReaderStalled).await;
    assert_eq!(runs_at(&read, 30).await, 2);
    fail_at(&read, 2, 100, PassReason::ReadHashMismatch).await;
    let waiting = row(&read).await;
    assert_eq!(waiting.attempts.attempt, 3);
    assert_eq!(waiting.attempts.retry_at, Some(clock(220)));
    assert_eq!(runs_at(&read, 219).await, 2);
    assert_eq!(runs_at(&read, 220).await, 3);
    fail_at(&read, 3, 300, PassReason::DriveReadError).await;

    let paused = row(&read).await;
    assert_eq!(paused.read_phase, OpticalReadPhase::Paused);
    assert_eq!(
        paused.attention_code.as_deref(),
        Some(PassReason::DriveReadError.code())
    );
    assert_eq!(
        paused.attempts,
        OpticalReadAttempts {
            attempt: MOST_OPTICAL_READ_ATTEMPTS,
            finished_files: 1,
            total_files: 1,
            last_failure: Some(OpticalReadFailure::ReadError),
            retry_at: None,
        }
    );
    assert_eq!(
        read.f.job("read-job").await.state,
        TranscodeJobState::Failed
    );
    assert_eq!(runs_at(&read, 100_000).await, 3);
    assert_eq!(read.ejected(), 0);
}

/// Runs lost with the worker are no attempts and have a limit of their own,
/// which a failed attempt leaves as it was.
#[tokio::test]
async fn lost_runs_and_failed_attempts_are_counted_apart() {
    let read = kept_read().await;
    fail_at(&read, 1, 0, PassReason::ReaderFailed).await;
    assert_eq!(runs_at(&read, 30).await, 2);
    for lost in 1..=OpticalRead::MOST_AUTOMATIC_RUNS {
        lose_run_to_absence(&read.f, &read.worker).await;
        read.settled().await;
        assert_eq!(runs_at(&read, 60).await, 2 + lost as usize);
        assert_eq!(row(&read).await.attempts.attempt, 2);
    }
    lose_run_to_absence(&read.f, &read.worker).await;
    read.settled().await;
    let ended = row(&read).await;
    assert_eq!(ended.read_phase, OpticalReadPhase::Failed);
    assert_eq!(
        ended.attention_code.as_deref(),
        Some(optical_refusal::OpticalReason::WorkerDisconnected.code())
    );
}

/// Every end but a reader's own failure keeps its handling and spends no
/// attempt.
#[tokio::test]
async fn only_a_readers_failure_spends_an_attempt() {
    for reason in [
        PassReason::DiscRemoved,
        PassReason::DiscChanged,
        PassReason::NavigationTooLarge,
        PassReason::ReaderUnavailable,
        PassReason::ReaderKeysMissing,
        PassReason::ReaderRegistrationRequired,
        PassReason::ReaderCannotOpen,
        PassReason::ReaderAuthRefused,
        PassReason::ReaderDriveUnresolved,
        PassReason::TitleNotMapped,
        PassReason::TitleTooLarge,
        PassReason::WorkerDisconnected,
        PassReason::WorkerScratchInsufficient,
        PassReason::UploadFailed,
        PassReason::WorkerFailed,
        PassReason::WorkerRefused,
        PassReason::WorkerFfmpegUnsupported,
        PassReason::ReadIncomplete,
    ] {
        assert_eq!(reason.failed_attempt(), None, "{reason:?}");
        let read = kept_read().await;
        fail_at(&read, 1, 0, reason).await;
        let job = read.f.job("read-job").await;
        let optical = job.optical.expect("a read");
        assert_eq!(
            (optical.failed_attempts, optical.retry_at),
            (0, None),
            "{reason:?}"
        );
        let row = row(&read).await;
        assert_eq!(
            (row.attempts.attempt, row.attempts.last_failure),
            (1, None),
            "{reason:?}"
        );
        assert_ne!(row.read_phase, OpticalReadPhase::Paused, "{reason:?}");
    }
    for (reason, failure) in [
        (
            PassReason::DiscUnreadable,
            OpticalReadFailure::DiscUnreadable,
        ),
        (PassReason::DriveReadError, OpticalReadFailure::ReadError),
        (
            PassReason::ReadHashMismatch,
            OpticalReadFailure::HashMismatch,
        ),
        (PassReason::ReaderStalled, OpticalReadFailure::Stalled),
        (PassReason::ReaderFailed, OpticalReadFailure::ReaderFailed),
    ] {
        assert_eq!(reason.failed_attempt(), Some(failure));
        let read = kept_read().await;
        fail_at(&read, 1, 0, reason).await;
        assert_eq!(row(&read).await.attempts.last_failure, Some(failure));
    }
}

/// Once a file of a read is here, the next attempt stays with the reader it
/// came from; without one, it has every reader of the read again.
#[tokio::test]
async fn an_attempt_stays_with_the_reader_whose_files_are_here() {
    let both = vec![OpticalReaderKind::FreeMkv, OpticalReaderKind::MakeMkv];
    for (accepted, readers) in [
        (true, vec![OpticalReaderKind::MakeMkv]),
        (false, both.clone()),
    ] {
        let read = kept_read().await;
        let mut job = read.f.job("read-job").await;
        job.optical.as_mut().expect("a read").readers = both.clone();
        read.f.jobs.update(&job, None).await.expect("stored");
        let app = restarted(&read.f);
        let read = RunningRead {
            f: Fixture { app, ..read.f },
            ..read
        };
        if accepted {
            accept_kept(&read, 1).await;
        }
        fail_at(&read, 1, 0, PassReason::ReaderFailed).await;
        let job = read.f.job("read-job").await;
        assert_eq!(job.optical.expect("a read").readers, readers);
    }
}

/// A read that ended with every file here, one of which two attempts differ
/// on, is placed; the titles that play that file are held for it, and are
/// let go once the operator accepts the read.
#[tokio::test]
async fn titles_that_play_a_file_two_attempts_differ_on_are_held_for_it() {
    let read = kept_read().await;
    accept_kept(&read, 1).await;
    fail_at(&read, 1, 0, PassReason::ReaderFailed).await;
    assert_eq!(runs_at(&read, 30).await, 2);
    accept_kept(&read, 2).await;
    let report = OpticalReadReport {
        reader: Some(OpticalReaderKind::MakeMkv),
        unreadable: vec![OpticalUnreadableFile {
            path: "BDMV/STREAM/00001.m2ts".into(),
            bytes: None,
            doubt: scryer_domain::OpticalFileDoubt::ReadsDisagree,
        }],
        ..Default::default()
    };
    end(&read, 2, Some(PassReason::DiscUnreadable), report, KEPT).await;
    let placed = row(&read).await;
    assert_eq!(placed.read_phase, OpticalReadPhase::Ready);
    assert_eq!(
        placed.attempts.last_failure,
        Some(OpticalReadFailure::ReaderFailed)
    );

    let import = format!("import-{RUNNING_READ}");
    let facts = serde_json::json!({ "files": ["BDMV/STREAM/00001.m2ts"] });
    for (_, state, reason, said, _) in disc_title_holds(&read.imports, &import).await {
        assert_eq!(state, scryer_domain::DiscImportTitleState::Held);
        assert_eq!(reason.as_deref(), Some(OpticalReason::ReadsDisagree.code()));
        assert_eq!(said.as_ref(), Some(&facts));
    }
    read.f
        .app
        .accept_optical_read(&read.f.admin, RUNNING_READ, None)
        .await
        .expect("accepted");
    read.settled().await;
    let accepted = disc_title_holds(&read.imports, &import).await;
    assert!(accepted.iter().all(|title| title.4), "{accepted:?}");
}

/// Chosen titles that arrived wait for the ones another attempt may still
/// bring; after the last attempt they are placed without them.
#[tokio::test]
async fn chosen_titles_that_arrived_are_placed_once_no_attempt_is_left() {
    let read = kept_titles_read().await;
    let failed = [
        ("00001", None),
        ("00002", Some(OpticalTitleReason::ReadError)),
    ];
    let mut at = 0;
    for run in 1..=MOST_OPTICAL_READ_ATTEMPTS {
        accept_kept_title(&read, run, 0).await;
        read.f.app.transcode_queue().set_schedule_now(clock(at));
        let report = read.titles_report(&failed);
        end(&read, run, Some(PassReason::DriveReadError), report, KEPT).await;
        if run < MOST_OPTICAL_READ_ATTEMPTS {
            let waiting = row(&read).await;
            assert_eq!(waiting.read_phase, OpticalReadPhase::Queued);
            assert_eq!(waiting.attempts.finished_files, 1);
            at += 1_000;
            assert_eq!(runs_at(&read, at).await, run as usize + 1);
        }
    }
    let placed = row(&read).await;
    assert_eq!(placed.read_phase, OpticalReadPhase::Ready);
    assert_eq!(
        (
            placed.attempts.finished_files,
            placed.attempts.total_files,
            placed.attempts.last_failure
        ),
        (1, 2, Some(OpticalReadFailure::ReadError))
    );
    let holds = disc_title_holds(&read.imports, &format!("import-{RUNNING_READ}")).await;
    assert_eq!(
        holds[1].2.as_deref(),
        Some(OpticalTitleReason::ReadError.as_str())
    );
}
