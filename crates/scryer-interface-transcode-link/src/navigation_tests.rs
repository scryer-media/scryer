use super::super::navigation::drive_ready;
use super::*;
use scryer_application::optical::refusal::PassReason;
use scryer_transcode_command::PassKind;
use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
use std::time::Duration;

const TARGET: Target = Target::Navigation { run: 0 };

fn ready(jobs: &LinkJobs, id: ConnectionId, generation: u64) {
    jobs.registry.note_optical(
        id,
        false,
        Some(Optical {
            contract: OPTICAL_CONTRACT,
            readers: vec![],
            drives: vec![Drive {
                id: "drive".into(),
                generation,
                label: None,
                formats: vec![],
                state: DriveState::Ready,
            }],
            resume_reads: false,
        }),
    );
}

// Poll through dispatch without yielding to another task or waiting for a timer.
fn start<'a>(
    jobs: &'a LinkJobs,
    pushes: &mut mpsc::Receiver<Push>,
) -> std::pin::Pin<Box<impl Future<Output = Result<Vec<u8>, NavigationError>> + use<'a>>> {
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
        Err(NavigationError::DriveBusy)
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
        Err(NavigationError::UploadVerificationFailed)
    );
    assert!(matches!(f.pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));
    for (end, reason) in [
        (PassEnd::PassDone, NavigationError::ReadIncomplete),
        (
            PassEnd::PassDiscChanged,
            NavigationError::Pass(PassReason::DiscChanged),
        ),
    ] {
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
        Err(NavigationError::DiscChanged)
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
        Err(NavigationError::WorkerDisconnected)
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
    assert_eq!(bounded(reply).await, Err(NavigationError::DriveNotFound));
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
        Err(NavigationError::WorkerDisconnected)
    );
    assert!(full.try_recv().is_err());
    assert!(f.jobs.leased_jobs(WORKER).is_empty());
    let (sender, mut pushes) = mpsc::channel(3);
    f.jobs.registry.set_control(1, sender);
    let reply = start(&f.jobs, &mut pushes);
    for _ in 0..3 {
        f.jobs
            .refused_blocks()
            .refused(WORKER, JOB, TARGET, &busy());
    }
    assert_eq!(f.jobs.refused_blocks().unlogged(WORKER, JOB), 2);
    drop(reply);
    assert_eq!(f.jobs.refused_blocks().unlogged(WORKER, JOB), 0);
    assert!(matches!(pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));
    assert!(f.jobs.leased_jobs(WORKER).is_empty());
    let retry = start(&f.jobs, &mut pushes);
    assert!(
        f.jobs
            .refuse_navigation(1, JOB, JobRefusal::WorkerHoldsAnother)
    );
    assert_eq!(bounded(retry).await, Err(NavigationError::DriveBusy));
}

#[test]
fn disc_digest_checks_every_read_back_chunk_even_when_crc_matches() {
    let dir = Folder::new("disc-digest");
    let path = dir.0.join("piece.part");
    let data = pattern(CHECK_CHUNK + 17);
    std::fs::write(&path, &data).unwrap();
    let part = Part {
        file: Arc::new(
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
    use NavigationError as Error;
    for (error, code) in [
        (Error::DriveNotFound, "OPTICAL_DRIVE_NOT_FOUND"),
        (Error::DriveBusy, "OPTICAL_DRIVE_BUSY"),
        (
            Error::DrivePermissionDenied,
            "OPTICAL_DRIVE_PERMISSION_DENIED",
        ),
        (Error::DiscChanged, "OPTICAL_DISC_CHANGED"),
        (Error::DiscRemoved, "OPTICAL_DISC_REMOVED"),
        (Error::DiscUnreadable, "OPTICAL_DISC_UNREADABLE"),
        (Error::WorkerDisconnected, "OPTICAL_WORKER_DISCONNECTED"),
        (Error::ReadIncomplete, "OPTICAL_READ_INCOMPLETE"),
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
    use NavigationError as Error;
    for (kind, error) in [
        (ErrorKind::UploadMismatch, Error::UploadVerificationFailed),
        // Scryer's own fault says nothing of the frame.
        (ErrorKind::Io, Error::ReadIncomplete),
        (ErrorKind::Busy, Error::ReadIncomplete),
    ] {
        assert_eq!(Error::frame(kind), error, "{kind:?}");
    }
    for (reason, error) in [
        (JobRefusal::WorkerHoldsAnother, Error::DriveBusy),
        (JobRefusal::ResourceUnavailable, Error::DriveNotFound),
        (JobRefusal::SourceSizeOutOfRange, Error::ReadIncomplete),
        (JobRefusal::Unknown, Error::ReadIncomplete),
    ] {
        assert_eq!(Error::refused(reason), error, "{reason:?}");
    }
    for (state, ready) in [
        (DriveState::Ready, Ok(())),
        (DriveState::Reading, Err(Error::DriveBusy)),
        (
            DriveState::PermissionDenied,
            Err(Error::DrivePermissionDenied),
        ),
        (DriveState::Empty, Err(Error::DiscRemoved)),
        (DriveState::Loading, Err(Error::DiscUnreadable)),
        (DriveState::Unavailable, Err(Error::DiscUnreadable)),
        (DriveState::Faulted, Err(Error::DiscUnreadable)),
        (DriveState::Unknown, Err(Error::DiscUnreadable)),
    ] {
        assert_eq!(drive_ready(state), ready, "{state:?}");
    }
}
