use super::super::navigation::{drive_ready, refused_frame, refused_request};
use super::*;
use scryer_application::optical::refusal::{DriveRequestError, PassReason};
use scryer_transcode_command::PassKind;
use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
use std::time::Duration;

const TARGET: Target = Target::Navigation { run: 0 };

fn ready(jobs: &LinkJobs, id: ConnectionId, generation: u64) {
    jobs.registry.note_optical(
        id,
        false,
        Some(Optical {
            menu_clips: false,
            java_menu: false,
            resume_reads: false,
            hold_reads: false,
            title_builds: None,
            contract: OPTICAL_CONTRACT,
            readers: vec![],
            drives: vec![Drive {
                id: "drive".into(),
                generation,
                label: None,
                formats: vec![],
                state: DriveState::Ready,
            }],
        }),
    );
}

// Poll through dispatch without yielding to another task or waiting for a timer.
fn start<'a>(
    jobs: &'a LinkJobs,
    pushes: &mut mpsc::Receiver<Push>,
) -> std::pin::Pin<Box<impl Future<Output = Result<Vec<u8>, DriveRequestError>> + use<'a>>> {
    let mut reply = Box::pin(jobs.optical_navigation(WORKER, JOB, "drive", 5));
    assert!(
        reply
            .as_mut()
            .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
            .is_pending()
    );
    assert!(
        matches!(pushes.try_recv(), Ok(Push::Job { job, drive: Some(d), resource: Some(resource), handle, size: 0, .. })
        if job == JOB && handle.is_empty() && d.drive == "drive" && d.generation == 5 && resource == "drive:drive")
    );
    assert!(
        matches!(pushes.try_recv(), Ok(Push::Pass { job, run: 0, spec, .. })
        if job == JOB && spec.kind == PassKind::DiscNavigation && spec.source.is_none() && spec.validate().is_ok())
    );
    reply
}

async fn bounded<T>(work: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(30), work)
        .await
        .expect("navigation stalled")
}

#[tokio::test]
async fn navigation_delivers_only_verified_frame_after_report() {
    let mut f = Fixture::new("navigation", 16);
    ready(&f.jobs, 1, 5);
    f.jobs.grant(WORKER, "encoder", &f.file_source());
    let reply = start(&f.jobs, &mut f.pushes);
    assert_eq!(
        bounded(f.jobs.optical_navigation(WORKER, "other", "drive", 5)).await,
        Err(DriveRequestError::DriveBusy)
    );
    assert!(
        f.jobs
            .leases()
            .authorize(
                WORKER,
                Route::UploadFinish {
                    job: JOB.into(),
                    target: Target::Disc { run: 0, index: 0 }
                }
            )
            .is_err()
    );
    let frame = b"synthetic navigation";
    let upload = bounded(f.upload(TARGET, frame, 4)).await;
    for _ in 0..2 {
        bounded(f.jobs.finish(
            &f.sink,
            WORKER,
            &upload,
            UploadFinish {
                size: frame.len() as u64,
                crc: crc64(frame),
                blake3: None,
            },
        ))
        .await
        .unwrap();
    }
    bounded(
        f.jobs
            .report(&f.sink, WORKER, &f.pass_lease(0), report(PassEnd::PassDone)),
    )
    .await
    .unwrap();
    assert_eq!(bounded(reply).await.unwrap(), frame);
    assert_eq!(f.jobs.leased_jobs(WORKER), ["encoder"]);
    assert!(f.pushes.try_recv().is_err());
    assert!(f.sink.ends.lock().unwrap().is_empty());
    assert!(f.sink.pieces.lock().unwrap().is_empty());
    assert!(!f.job_folder().exists());
}

/// The drive's last check-in said it was ready before its job; the worker
/// frees it only after the job's end is answered, so until a status without
/// that job the drive counts as in use, here and in what the app is told.
#[tokio::test]
async fn a_drive_takes_its_next_job_only_after_a_status_without_the_last() {
    use scryer_transcode_link::checkin::{JobState, Status};
    let mut f = Fixture::new("navigation-release", 16);
    ready(&f.jobs, 1, 5);
    let reply = start(&f.jobs, &mut f.pushes);
    bounded(f.jobs.report(
        &f.sink,
        WORKER,
        &f.pass_lease(0),
        report(PassEnd::PassDiscUnreadable),
    ))
    .await
    .unwrap();
    assert!(bounded(reply).await.is_err());
    assert!(matches!(f.pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));

    let state = || {
        f.jobs.registry.optical_workers()[0]
            .optical
            .as_ref()
            .unwrap()
            .drives[0]
            .state
    };
    let held = |job: JobState| Status {
        jobs: vec![job],
        ..Default::default()
    };
    let still = held(JobState::Running {
        job: JOB.into(),
        run: None,
    });
    for status in [&still, &held(JobState::Unknown)] {
        // A check-in sent before the worker let go says ready still.
        ready(&f.jobs, 1, 5);
        assert!(!f.jobs.registry.note_held_jobs(1, status));
        assert_eq!(state(), DriveState::Reading);
        assert_eq!(
            bounded(f.jobs.optical_navigation(WORKER, "next", "drive", 5)).await,
            Err(DriveRequestError::DriveBusy)
        );
    }
    assert!(f.pushes.try_recv().is_err());

    assert!(f.jobs.registry.note_held_jobs(1, &Status::default()));
    assert_eq!(state(), DriveState::Ready);
    let _next = start(&f.jobs, &mut f.pushes);
}

/// A scan of MakeMKV's titles names the disc it is for, uploads nothing and
/// answers with the list its report carries; a worker that reads no titles
/// is not asked.
#[tokio::test]
async fn a_title_scan_answers_with_the_reports_list_for_the_disc_it_names() {
    use scryer_transcode_link::checkin::{Reader, ReaderMissing};
    use scryer_transcode_link::titles::{ScannedSource, ScannedTitle, TitleScan};
    const DISC: [u8; 32] = [9; 32];
    let mut f = Fixture::new("title-scan", 16);
    ready(&f.jobs, 1, 5);
    assert_eq!(
        bounded(f.jobs.optical_title_scan(WORKER, JOB, "drive", 5, DISC)).await,
        Err(DriveRequestError::TitlesModeUnavailable)
    );
    assert!(f.jobs.leased_jobs(WORKER).is_empty());

    let scan = TitleScan {
        count: 1,
        titles: vec![ScannedTitle {
            index: 0,
            source: ScannedSource::Playlist {
                number: 1,
                part: None,
            },
            clips: Some(vec![1]),
            duration_ms: None,
            chapters: None,
            bytes: Some(1_000),
            named: true,
        }],
    };
    for (list, wanted) in [
        (Some(scan.clone()), Ok(scan)),
        (
            None,
            Err(DriveRequestError::Pass(PassReason::ReadIncomplete)),
        ),
    ] {
        f.jobs.registry.note_held_jobs(1, &Default::default());
        f.jobs.registry.note_optical(
            1,
            false,
            Some(Optical {
                menu_clips: false,
                java_menu: false,
                resume_reads: false,
                hold_reads: false,
                title_builds: None,
                contract: OPTICAL_CONTRACT,
                readers: vec![Reader {
                    kind: scryer_transcode_command::ReaderKind::MakeMkv,
                    version: None,
                    ready: true,
                    missing: ReaderMissing::None,
                    registration: None,
                    title_read: true,
                }],
                drives: vec![Drive {
                    id: "drive".into(),
                    generation: 5,
                    label: None,
                    formats: vec![],
                    state: DriveState::Ready,
                }],
            }),
        );
        while f.pushes.try_recv().is_ok() {}
        let mut reply = Box::pin(f.jobs.optical_title_scan(WORKER, JOB, "drive", 5, DISC));
        assert!(
            reply
                .as_mut()
                .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
                .is_pending()
        );
        assert!(matches!(
            f.pushes.try_recv(),
            Ok(Push::Job { drive: Some(d), .. })
                if d.generation == 5 && d.fingerprint == Some(DISC)
        ));
        assert!(matches!(
            f.pushes.try_recv(),
            Ok(Push::Pass { spec, .. })
                if spec.kind == PassKind::DiscTitleScan && spec.validate().is_ok()
        ));
        let mut end = report(PassEnd::PassDone);
        end.title_scan = list;
        bounded(f.jobs.report(&f.sink, WORKER, &f.pass_lease(0), end))
            .await
            .unwrap();
        assert_eq!(bounded(reply).await, wanted);
    }
}

/// A worker whose readers fetch a menu's clips is asked for the ones of the
/// disc it names, and answers with one verified frame or its fault; a worker
/// that does not say it can is never asked.
#[tokio::test]
async fn menu_clips_answer_with_a_verified_frame_or_the_workers_fault() {
    use scryer_application::optical::OpticalMenuFetch;
    use scryer_application::optical::early_menu::FetchedMenu;
    use scryer_transcode_link::menu_clips::{MenuClipsFault, MenuClipsReason};
    const DISC: [u8; 32] = [9; 32];
    let mut f = Fixture::new("menu-clips", 16);
    ready(&f.jobs, 1, 5);
    assert_eq!(
        bounded(f.jobs.optical_menu_clips(WORKER, JOB, "drive", 5, DISC)).await,
        Err(OpticalMenuFetch::NotSupported)
    );
    assert!(f.pushes.try_recv().is_err());
    assert!(f.jobs.leased_jobs(WORKER).is_empty());

    let frame = b"synthetic clips";
    let brought = |java_left_out| {
        Ok(FetchedMenu {
            frame: frame.to_vec(),
            java_left_out,
        })
    };
    let fault = |reason| (PassEnd::PassReaderFailed, Some(reason));
    for (end, wanted) in [
        ((PassEnd::PassDone, None), brought(None)),
        // Its clips came without the files of its Java menu.
        (
            (
                PassEnd::PassDone,
                Some(MenuClipsReason::Known(MenuClipsFault::JavaTooLarge)),
            ),
            brought(Some(OpticalMenuFetch::JavaTooLarge)),
        ),
        (
            fault(MenuClipsReason::Known(MenuClipsFault::LibraryMissing)),
            Err(OpticalMenuFetch::LibraryMissing),
        ),
        (
            fault(MenuClipsReason::Unknown("LATER".into())),
            Err(OpticalMenuFetch::Failed),
        ),
    ] {
        f.jobs.registry.note_held_jobs(1, &Default::default());
        f.jobs.registry.note_optical(
            1,
            false,
            Some(Optical {
                menu_clips: true,
                java_menu: false,
                resume_reads: false,
                hold_reads: false,
                title_builds: None,
                contract: OPTICAL_CONTRACT,
                readers: vec![],
                drives: vec![Drive {
                    id: "drive".into(),
                    generation: 5,
                    label: None,
                    formats: vec![],
                    state: DriveState::Ready,
                }],
            }),
        );
        while f.pushes.try_recv().is_ok() {}
        let mut reply = Box::pin(f.jobs.optical_menu_clips(WORKER, JOB, "drive", 5, DISC));
        assert!(
            reply
                .as_mut()
                .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
                .is_pending()
        );
        assert!(matches!(
            f.pushes.try_recv(),
            Ok(Push::Job { drive: Some(d), .. })
                if d.generation == 5 && d.fingerprint == Some(DISC)
        ));
        assert!(matches!(
            f.pushes.try_recv(),
            Ok(Push::Pass { spec, .. })
                if spec.kind == PassKind::DiscMenuClips && spec.validate().is_ok()
        ));
        let (end, reason) = end;
        let told = match end {
            PassEnd::PassDone => {
                let target = Target::MenuClips { run: 0 };
                let upload = bounded(f.upload(target, frame, 4)).await;
                bounded(f.jobs.finish(
                    &f.sink,
                    WORKER,
                    &upload,
                    UploadFinish {
                        size: frame.len() as u64,
                        crc: crc64(frame),
                        blake3: None,
                    },
                ))
                .await
                .unwrap();
                report(end)
            }
            _ => report(end),
        };
        let told = PassReport {
            menu_clips: reason,
            ..told
        };
        bounded(f.jobs.report(&f.sink, WORKER, &f.pass_lease(0), told))
            .await
            .unwrap();
        let fetched = wanted.is_ok();
        assert_eq!(bounded(reply).await, wanted);
        // The worker frees the drive by itself only after a fetch that was
        // done.
        match f.pushes.try_recv() {
            Err(_) => assert!(fetched),
            Ok(Push::Cancel { job }) => assert!(!fetched && job == JOB),
            Ok(other) => panic!("{other:?}"),
        }
    }
    // Nothing of a menu's clips is a piece of a read.
    assert!(f.sink.pieces.lock().unwrap().is_empty());
}

#[tokio::test]
async fn navigation_bad_crc_and_missing_finish_never_publish() {
    let mut f = Fixture::new("navigation-crc", 16);
    ready(&f.jobs, 1, 5);
    let reply = start(&f.jobs, &mut f.pushes);
    let upload = f.upload_lease(TARGET);
    let bad = bounded(f.jobs.upload_block(
        &f.sink,
        WORKER,
        &upload,
        0,
        Bytes::from_static(b"frame"),
        None,
    ))
    .await
    .unwrap_err();
    assert_eq!(bad.error.kind(), ErrorKind::UploadMismatch);
    let upload = bounded(f.upload(TARGET, b"frame", 2)).await;
    let bad = bounded(f.jobs.finish(
        &f.sink,
        WORKER,
        &upload,
        UploadFinish {
            size: 5,
            crc: !crc64(b"frame"),
            blake3: None,
        },
    ))
    .await
    .unwrap_err();
    assert_eq!(bad.kind(), ErrorKind::UploadMismatch);
    assert_eq!(
        bounded(reply).await,
        Err(DriveRequestError::UploadVerificationFailed)
    );
    assert!(matches!(f.pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));
    for (end, reason) in [
        (
            PassEnd::PassDone,
            DriveRequestError::Pass(PassReason::ReadIncomplete),
        ),
        (
            PassEnd::PassDiscChanged,
            DriveRequestError::Pass(PassReason::DiscChanged),
        ),
    ] {
        // The worker let go of the drive after the answer.
        assert!(f.jobs.registry.note_held_jobs(1, &Default::default()));
        let reply = start(&f.jobs, &mut f.pushes);
        bounded(
            f.jobs
                .report(&f.sink, WORKER, &f.pass_lease(0), report(end)),
        )
        .await
        .unwrap();
        assert_eq!(bounded(reply).await, Err(reason));
        assert!(matches!(f.pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));
    }
}

#[tokio::test]
async fn navigation_follows_current_connection_and_disconnect_only_ends_its_lease() {
    let mut f = Fixture::new("navigation-close", 16);
    ready(&f.jobs, 1, 4);
    f.jobs
        .registry
        .open(0, "fp-a", Closer::default(), Utc::now())
        .unwrap();
    let (sender, mut newer) = mpsc::channel(CONTROL_QUEUE);
    f.jobs.registry.set_control(0, sender);
    ready(&f.jobs, 0, 5);
    assert_eq!(
        bounded(f.jobs.optical_navigation(WORKER, JOB, "drive", 4)).await,
        Err(DriveRequestError::Pass(PassReason::DiscChanged))
    );
    assert!(newer.try_recv().is_err());
    f.jobs.grant(WORKER, "encoder", &f.file_source());
    let reply = start(&f.jobs, &mut newer);
    assert!(f.jobs.wrong_navigation_connection(1, JOB));
    assert!(
        f.jobs
            .refuse_navigation(1, JOB, JobRefusal::WorkerHoldsAnother)
    );
    f.jobs.disconnect_navigation(1);
    assert!(f.jobs.leases().current(&f.pass_lease(0)));
    f.jobs.disconnect_navigation(0);
    assert_eq!(
        bounded(reply).await,
        Err(DriveRequestError::Pass(PassReason::WorkerDisconnected))
    );
    assert!(f.pushes.try_recv().is_err());
    assert_eq!(f.jobs.leased_jobs(WORKER), ["encoder"]);
}

#[tokio::test]
async fn navigation_refusal_identifies_a_drive_that_disappeared_before_dispatch() {
    let mut f = Fixture::new("navigation-unavailable", 16);
    ready(&f.jobs, 1, 5);
    let reply = start(&f.jobs, &mut f.pushes);
    assert!(
        f.jobs
            .refuse_navigation(1, JOB, JobRefusal::ResourceUnavailable)
    );
    assert_eq!(bounded(reply).await, Err(DriveRequestError::DriveNotFound));
    assert!(f.jobs.leased_jobs(WORKER).is_empty());
}

#[tokio::test]
async fn navigation_reserves_cancel_before_dispatch_and_releases_on_drop() {
    let f = Fixture::new("navigation-cancel", 16);
    ready(&f.jobs, 1, 5);
    let (sender, mut full) = mpsc::channel(2);
    f.jobs.registry.set_control(1, sender);
    assert_eq!(
        bounded(f.jobs.optical_navigation(WORKER, JOB, "drive", 5)).await,
        Err(DriveRequestError::Pass(PassReason::WorkerDisconnected))
    );
    assert!(full.try_recv().is_err());
    assert!(f.jobs.leased_jobs(WORKER).is_empty());
    let (sender, mut pushes) = mpsc::channel(3);
    f.jobs.registry.set_control(1, sender);
    let reply = start(&f.jobs, &mut pushes);
    for _ in 0..3 {
        f.jobs.refusals().block(WORKER, JOB, TARGET, &busy());
    }
    assert_eq!(f.jobs.refusals().unlogged(WORKER, JOB), 2);
    drop(reply);
    assert_eq!(f.jobs.refusals().unlogged(WORKER, JOB), 0);
    assert!(matches!(pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));
    assert!(f.jobs.leased_jobs(WORKER).is_empty());
    f.jobs
        .registry
        .note_held_jobs(1, &scryer_transcode_link::checkin::Status::default());
    let retry = start(&f.jobs, &mut pushes);
    assert!(
        f.jobs
            .refuse_navigation(1, JOB, JobRefusal::WorkerHoldsAnother)
    );
    assert_eq!(bounded(retry).await, Err(DriveRequestError::DriveBusy));
}

#[test]
fn disc_digest_checks_every_read_back_chunk_even_when_crc_matches() {
    let dir = Folder::new("disc-digest");
    let path = dir.0.join("piece.part");
    let data = pattern(CHECK_CHUNK + 17);
    std::fs::write(&path, &data).unwrap();
    let part = Part {
        file: PartFile::new(
            std::fs::OpenOptions::new()
                .read(true)
                .write(true)
                .open(&path)
                .unwrap(),
        ),
        path,
    };
    let target = Target::Disc { run: 0, index: 1 };
    let mut finish = UploadFinish {
        size: data.len() as u64,
        crc: crc64(&data),
        blake3: Some(*blake3::hash(&data).as_bytes()),
    };
    verify_upload(&part, target, &finish, || Ok(())).unwrap();
    finish.blake3 = Some(*blake3::hash(&data[..CHECK_CHUNK]).as_bytes());
    assert_eq!(
        verify_upload(&part, target, &finish, || Ok(()))
            .unwrap_err()
            .kind(),
        ErrorKind::UploadMismatch
    );
    finish.blake3 = None;
    assert_eq!(
        verify_upload(&part, target, &finish, || Ok(()))
            .unwrap_err()
            .kind(),
        ErrorKind::UploadMismatch
    );
    verify_upload(&part, Target::Side { run: 0 }, &finish, || Ok(())).unwrap();
}

#[test]
fn a_navigation_error_keeps_its_released_code() {
    use DriveRequestError as Error;
    for (error, code) in [
        (Error::DriveNotFound, "OPTICAL_DRIVE_NOT_FOUND"),
        (Error::DriveBusy, "OPTICAL_DRIVE_BUSY"),
        (
            Error::DrivePermissionDenied,
            "OPTICAL_DRIVE_PERMISSION_DENIED",
        ),
        (Error::Pass(PassReason::DiscChanged), "OPTICAL_DISC_CHANGED"),
        (Error::Pass(PassReason::DiscRemoved), "OPTICAL_DISC_REMOVED"),
        (
            Error::Pass(PassReason::DiscUnreadable),
            "OPTICAL_DISC_UNREADABLE",
        ),
        (
            Error::Pass(PassReason::WorkerDisconnected),
            "OPTICAL_WORKER_DISCONNECTED",
        ),
        (
            Error::Pass(PassReason::ReadIncomplete),
            "OPTICAL_READ_INCOMPLETE",
        ),
        (
            Error::UploadVerificationFailed,
            "OPTICAL_UPLOAD_VERIFICATION_FAILED",
        ),
        (
            Error::Pass(PassReason::NavigationTooLarge),
            "OPTICAL_NAVIGATION_TOO_LARGE",
        ),
    ] {
        assert_eq!(error.code(), code);
    }
    for reason in PassReason::ALL {
        assert_eq!(Error::Pass(reason).code(), reason.code());
    }
}

#[test]
fn a_navigation_failure_is_named_by_its_cause() {
    use DriveRequestError as Error;
    for (kind, error) in [
        (ErrorKind::UploadMismatch, Error::UploadVerificationFailed),
        // Scryer's own fault says nothing of the frame.
        (ErrorKind::Io, Error::Pass(PassReason::ReadIncomplete)),
        (ErrorKind::Busy, Error::Pass(PassReason::ReadIncomplete)),
    ] {
        assert_eq!(refused_frame(kind), error, "{kind:?}");
    }
    for (reason, error) in [
        (JobRefusal::WorkerHoldsAnother, Error::DriveBusy),
        (JobRefusal::ResourceUnavailable, Error::DriveNotFound),
        (
            JobRefusal::SourceSizeOutOfRange,
            Error::Pass(PassReason::ReadIncomplete),
        ),
        (JobRefusal::Unknown, Error::Pass(PassReason::ReadIncomplete)),
    ] {
        assert_eq!(refused_request(reason), error, "{reason:?}");
    }
    for (state, ready) in [
        (DriveState::Ready, Ok(())),
        (DriveState::Reading, Err(Error::DriveBusy)),
        (
            DriveState::PermissionDenied,
            Err(Error::DrivePermissionDenied),
        ),
        (DriveState::Empty, Err(Error::Pass(PassReason::DiscRemoved))),
        (
            DriveState::Loading,
            Err(Error::Pass(PassReason::DiscUnreadable)),
        ),
        (
            DriveState::Unavailable,
            Err(Error::Pass(PassReason::DiscUnreadable)),
        ),
        (
            DriveState::Faulted,
            Err(Error::Pass(PassReason::DiscUnreadable)),
        ),
        (
            DriveState::Unknown,
            Err(Error::Pass(PassReason::DiscUnreadable)),
        ),
    ] {
        assert_eq!(drive_ready(state), ready, "{state:?}");
    }
}
