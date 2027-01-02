use super::super::navigation::{drive_ready, refused_frame, refused_request};
use super::*;
use scryer_application::optical::OpticalMenuFetch;
use scryer_application::optical::early_menu::{FetchedMenu, MenuAnswer, MenuFetchEnd};
use scryer_application::optical::refusal::{DriveRequestError, PassReason};
use scryer_application::optical::{OpticalEarlyPreviewFault, OpticalEarlyPreviewsState};
use scryer_transcode_command::PassKind;
use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
use scryer_transcode_link::early_previews::{
    self, EarlyPreview, EarlyPreviewFault, EarlyPreviewsReport, MissingPreview, PreviewFacts,
};
use scryer_transcode_link::menu_clips::{MenuClipsFault, MenuClipsReason};
use scryer_transcode_link::menu_pages::{
    DiscLanguage, MenuPagesFault, MenuPagesPartial, MenuPagesState,
};
use std::time::Duration;

const MENU_DISC: [u8; 32] = [9; 32];
const TARGET: Target = Target::Navigation { run: 0 };

fn ready(jobs: &LinkJobs, id: ConnectionId, generation: u64) {
    jobs.registry.note_optical(
        id,
        false,
        Some(Optical {
            menu_clips: false,
            menu_pages: false,
            resume_reads: false,
            hold_reads: false,
            early_previews: false,
            clip_ranges: false,
            title_builds: None,
            contract: OPTICAL_CONTRACT,
            readers: vec![],
            drives: vec![Drive {
                id: "drive".into(),
                generation,
                label: None,
                formats: vec![],
                disc_kind: None,
                state: DriveState::Ready,
            }],
        }),
        &crate::registry::disc_ffmpeg(),
    );
}

/// A request for the navigation data, with only the reason of a refusal.
async fn navigate(
    jobs: &LinkJobs,
    job: &str,
    generation: u64,
) -> Result<Vec<u8>, DriveRequestError> {
    jobs.optical_navigation(WORKER, job, "drive", generation)
        .await
        .map_err(|failed| failed.error)
}

// Poll through dispatch without yielding to another task or waiting for a timer.
fn start<'a>(
    jobs: &'a LinkJobs,
    pushes: &mut mpsc::Receiver<Push>,
) -> std::pin::Pin<Box<impl Future<Output = Result<Vec<u8>, DriveRequestError>> + use<'a>>> {
    let mut reply = Box::pin(navigate(jobs, JOB, 5));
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
        bounded(navigate(&f.jobs, "other", 5)).await,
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
    bounded(f.jobs.report(
        &f.sink,
        WORKER,
        &f.pass_lease(0),
        report(PassEnd::PassDone),
        StatusAt::default(),
    ))
    .await
    .unwrap();
    assert_eq!(bounded(reply).await.unwrap(), frame);
    assert_eq!(f.jobs.leased_jobs(WORKER), ["encoder"]);
    assert!(f.pushes.try_recv().is_err());
    assert!(f.sink.ends.lock().unwrap().is_empty());
    assert!(f.sink.pieces.lock().unwrap().is_empty());
    assert!(!f.job_folder().exists());
}

/// A navigation pass that failed answers with what its worker said of it. A
/// drive that keeps back what copy protection covers is told apart from a
/// disc that does not read.
#[tokio::test]
async fn a_failed_navigation_pass_says_why() {
    use scryer_application::optical::{
        OpticalIoFaultKind, OpticalNavigationFaultKind, OpticalReadCauseKind,
    };
    use scryer_transcode_link::navigation_fault::{
        IoFault, IoFaultKind, NavigationFault, NavigationFaultKind,
    };
    for (io, stored, error) in [
        (
            IoFaultKind::CopyProtected,
            OpticalIoFaultKind::CopyProtected,
            DriveRequestError::DiscCopyProtected,
        ),
        (
            IoFaultKind::DeviceError,
            OpticalIoFaultKind::DeviceError,
            PassReason::DiscUnreadable.into(),
        ),
    ] {
        let f = Fixture::new("navigation-failed", 16);
        ready(&f.jobs, 1, 5);
        let mut reply = Box::pin(f.jobs.optical_navigation(WORKER, JOB, "drive", 5));
        assert!(
            reply
                .as_mut()
                .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
                .is_pending()
        );
        let failed = PassReport {
            navigation_fault: Some(NavigationFault {
                length: Some(6144),
                offset: Some(0),
                io: Some(IoFault {
                    kind: io,
                    code: Some(-5),
                }),
                ..NavigationFault::new(NavigationFaultKind::FileNotRead)
                    .naming("VIDEO_TS/VTS_01_0.IFO")
            }),
            ..report(PassEnd::PassDiscUnreadable)
        };
        bounded(f.jobs.report(
            &f.sink,
            WORKER,
            &f.pass_lease(0),
            failed,
            StatusAt::default(),
        ))
        .await
        .unwrap();
        let why = bounded(reply).await.unwrap_err();
        assert_eq!(why.error, error);
        let said = why.report.expect("what the worker said");
        assert_eq!(said.detail.as_deref(), Some("synthetic detail"));
        let cause = said.cause.expect("a cause");
        assert_eq!(cause.kind, OpticalReadCauseKind::NavigationFailed);
        assert_eq!(cause.file.as_deref(), Some("VIDEO_TS/VTS_01_0.IFO"));
        let fault = cause.navigation.expect("a fault");
        assert_eq!(fault.kind, OpticalNavigationFaultKind::FileNotRead);
        assert_eq!((fault.length, fault.offset), (Some(6144), Some(0)));
        assert_eq!(
            fault.io.map(|io| (io.kind, io.code)),
            Some((stored, Some(-5)))
        );
    }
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
        StatusAt::default(),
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
            bounded(navigate(&f.jobs, "next", 5)).await,
            Err(DriveRequestError::DriveBusy)
        );
    }
    assert!(f.pushes.try_recv().is_err());

    assert!(f.jobs.registry.note_held_jobs(1, &Status::default()));
    assert_eq!(state(), DriveState::Ready);
    let _next = start(&f.jobs, &mut f.pushes);
}

/// A status that crossed the report on its way says nothing of the drive: the
/// one from before the job shows no job, and still the drive counts as in use
/// until a status later than the last the report names. The lease ending after
/// the report takes nothing of that back.
#[tokio::test]
async fn a_status_from_before_the_report_does_not_free_the_drive() {
    use scryer_transcode_link::checkin::{Status, StatusSeq};
    let mut f = Fixture::new("navigation-crossed", 16);
    ready(&f.jobs, 1, 5);
    let reply = start(&f.jobs, &mut f.pushes);
    let let_go = f.jobs.registry.status_at(1, StatusSeq(7));
    bounded(f.jobs.report(
        &f.sink,
        WORKER,
        &f.pass_lease(0),
        report(PassEnd::PassDiscUnreadable),
        let_go,
    ))
    .await
    .unwrap();
    assert!(bounded(reply).await.is_err());
    let numbered = |seq| Status {
        seq: StatusSeq(seq),
        ..Default::default()
    };
    for seq in [3, 7] {
        assert!(!f.jobs.registry.note_held_jobs(1, &numbered(seq)), "{seq}");
    }
    assert!(f.jobs.registry.note_held_jobs(1, &numbered(8)));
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
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: OPTICAL_CONTRACT,
                readers: vec![Reader {
                    kind: scryer_transcode_command::ReaderKind::MakeMkv,
                    version: None,
                    ready: true,
                    missing: ReaderMissing::None,
                    registration: None,
                    title_read: true,
                    key_unused: false,
                }],
                drives: vec![Drive {
                    id: "drive".into(),
                    generation: 5,
                    label: None,
                    formats: vec![],
                    disc_kind: None,
                    state: DriveState::Ready,
                }],
            }),
            &crate::registry::disc_ffmpeg(),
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
        bounded(
            f.jobs
                .report(&f.sink, WORKER, &f.pass_lease(0), end, StatusAt::default()),
        )
        .await
        .unwrap();
        assert_eq!(bounded(reply).await, wanted);
    }
}

/// A worker with one ready drive that fetches menus, and draws them when
/// `menu_pages` says so.
fn ready_for_menus(f: &mut Fixture, menu_pages: bool) {
    ready_to_fetch(f, menu_pages, false);
}

/// [`ready_for_menus`], sampling the disc's titles too when `early_previews`
/// says so.
fn ready_to_fetch(f: &mut Fixture, menu_pages: bool, early_previews: bool) {
    f.jobs.registry.note_held_jobs(1, &Default::default());
    f.jobs.registry.note_optical(
        1,
        false,
        Some(Optical {
            menu_clips: true,
            menu_pages,
            resume_reads: false,
            hold_reads: false,
            early_previews,
            clip_ranges: false,
            title_builds: None,
            contract: OPTICAL_CONTRACT,
            readers: vec![],
            drives: vec![Drive {
                id: "drive".into(),
                generation: 5,
                label: None,
                formats: vec![],
                disc_kind: None,
                state: DriveState::Ready,
            }],
        }),
        &crate::registry::disc_ffmpeg(),
    );
    while f.pushes.try_recv().is_ok() {}
}

async fn sent(f: &Fixture, target: Target, frame: &[u8]) {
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
}

/// Ask for the menu of the disc in the ready drive, and take what the worker
/// is told.
fn ask_menu<'a>(
    jobs: &'a LinkJobs,
    pushes: &mut mpsc::Receiver<Push>,
    language: Option<&'a str>,
) -> std::pin::Pin<Box<impl Future<Output = MenuAnswer> + use<'a>>> {
    ask_menu_and_previews(jobs, pushes, language, false)
}

/// [`ask_menu`], with early previews of the disc's titles where `previews`
/// says so.
fn ask_menu_and_previews<'a>(
    jobs: &'a LinkJobs,
    pushes: &mut mpsc::Receiver<Push>,
    language: Option<&'a str>,
    previews: bool,
) -> std::pin::Pin<Box<impl Future<Output = MenuAnswer> + use<'a>>> {
    let mut reply =
        Box::pin(jobs.optical_menu_clips(WORKER, JOB, "drive", 5, MENU_DISC, language, previews));
    assert!(
        reply
            .as_mut()
            .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
            .is_pending()
    );
    assert!(matches!(
        pushes.try_recv(),
        Ok(Push::Job { drive: Some(d), .. })
            if d.generation == 5 && d.fingerprint == Some(MENU_DISC)
    ));
    assert!(matches!(
        pushes.try_recv(),
        Ok(Push::Pass { spec, menu_language, early_previews, .. })
            if spec.kind == PassKind::DiscMenuClips
                && early_previews == previews
                && spec.validate().is_ok()
                && menu_language == language.and_then(DiscLanguage::new)
    ));
    reply
}

/// A worker that fetches menus is asked for the one of the disc it names, in
/// the language asked for. It answers with the pages it brought and how their
/// making went, or with why there is nothing. A worker that does not say it
/// can is never asked.
#[tokio::test]
async fn a_menu_is_answered_with_what_the_worker_brought_of_it() {
    const PAGES: &[u8] = b"synthetic pages";
    let mut f = Fixture::new("menu-pages", 16);
    ready(&f.jobs, 1, 5);
    assert_eq!(
        bounded(
            f.jobs
                .optical_menu_clips(WORKER, JOB, "drive", 5, MENU_DISC, None, false)
        )
        .await,
        OpticalMenuFetch::NotSupported.into()
    );
    assert!(f.pushes.try_recv().is_err());
    assert!(f.jobs.leased_jobs(WORKER).is_empty());

    let known = |fault| Some(MenuClipsReason::Known(fault));
    let failed = MenuPagesState::Failed(MenuPagesFault::LimitReached);
    let partial = MenuPagesState::Partial(MenuPagesPartial::WalkScreens);
    let brought = |state: Option<&MenuPagesState>, pages: Option<&[u8]>| {
        Ok(FetchedMenu {
            state: state.cloned(),
            pages: pages.map(Bytes::copy_from_slice),
            cause: None,
        })
    };
    let done = PassEnd::PassDone;
    let not_done = PassEnd::PassReaderFailed;
    for (pages, end, reason, state, wanted) in [
        (
            true,
            done,
            None,
            Some(MenuPagesState::Complete),
            brought(Some(&MenuPagesState::Complete), Some(PAGES)),
        ),
        (
            true,
            done,
            None,
            Some(partial.clone()),
            brought(Some(&partial), Some(PAGES)),
        ),
        (
            false,
            done,
            None,
            Some(failed.clone()),
            brought(Some(&failed), None),
        ),
        // Why nothing was fetched, beside why nothing was drawn.
        (
            false,
            not_done,
            known(MenuClipsFault::LibraryMissing),
            Some(failed.clone()),
            Err(MenuFetchEnd {
                state: Some(failed.clone()),
                ..OpticalMenuFetch::LibraryMissing.into()
            }),
        ),
        (
            false,
            done,
            known(MenuClipsFault::NoRegistration),
            None,
            Err(OpticalMenuFetch::NoRegistration.into()),
        ),
        (
            false,
            not_done,
            Some(MenuClipsReason::Unknown("LATER".into())),
            None,
            Err(OpticalMenuFetch::Failed.into()),
        ),
        // It says all of the menu came, and none did.
        (
            false,
            done,
            None,
            Some(MenuPagesState::Complete),
            Err(OpticalMenuFetch::Failed.into()),
        ),
    ] {
        ready_for_menus(&mut f, true);
        let reply = ask_menu(&f.jobs, &mut f.pushes, Some("de"));
        if pages {
            sent(&f, Target::MenuPages { run: 0 }, PAGES).await;
        }
        let told = PassReport {
            menu_clips: reason,
            menu_pages: state,
            ..report(end)
        };
        bounded(
            f.jobs
                .report(&f.sink, WORKER, &f.pass_lease(0), told, StatusAt::default()),
        )
        .await
        .unwrap();
        assert_eq!(bounded(reply).await, wanted.into());
        // The worker frees the drive by itself only after a fetch that was
        // done.
        match f.pushes.try_recv() {
            Err(_) => assert_eq!(end, PassEnd::PassDone),
            Ok(Push::Cancel { job }) => assert!(end != PassEnd::PassDone && job == JOB),
            Ok(other) => panic!("{other:?}"),
        }
    }
    // Nothing of a menu is a piece of a read, or a read's menu.
    assert!(f.sink.pieces.lock().unwrap().is_empty());
    assert!(f.sink.menus.lock().unwrap().is_empty());
}

/// A menu fetch that failed answers with what its worker said of it: the room
/// its scratch lacks, or the file and how its system failed there. A drive
/// that keeps the disc back for its copy protection is told apart.
#[tokio::test]
async fn a_failed_menu_fetch_says_why() {
    use scryer_application::optical::{OpticalIoFaultKind, OpticalReadCauseKind};
    use scryer_transcode_link::navigation_fault::{
        IoFault, IoFaultKind, NavigationFault, NavigationFaultKind,
    };
    use scryer_transcode_link::read_cause::{ReadCause, ReadCauseKind};
    const FILE: &str = "VIDEO_TS/VIDEO_TS.VOB";
    let unread = |kind| {
        Some(NavigationFault {
            io: Some(IoFault { kind, code: None }),
            ..NavigationFault::new(NavigationFaultKind::FileNotRead).naming(FILE)
        })
    };
    let mut f = Fixture::new("menu-failed", 16);
    for (reason, room, fault, outcome, io) in [
        (
            MenuClipsFault::NoRoom,
            Some((900, 30)),
            None,
            OpticalMenuFetch::NoRoom,
            None,
        ),
        (
            MenuClipsFault::DiscUnreadable,
            None,
            unread(IoFaultKind::DeviceError),
            OpticalMenuFetch::DiscUnreadable,
            Some(OpticalIoFaultKind::DeviceError),
        ),
        (
            MenuClipsFault::DiscUnreadable,
            None,
            unread(IoFaultKind::CopyProtected),
            OpticalMenuFetch::Scrambled,
            Some(OpticalIoFaultKind::CopyProtected),
        ),
        (
            MenuClipsFault::Scrambled,
            None,
            None,
            OpticalMenuFetch::Scrambled,
            None,
        ),
    ] {
        ready_for_menus(&mut f, true);
        let reply = ask_menu(&f.jobs, &mut f.pushes, None);
        let file = fault.is_some().then_some(FILE);
        let state = MenuPagesState::Failed(MenuPagesFault::Other);
        let told = PassReport {
            menu_clips: Some(MenuClipsReason::Known(reason)),
            menu_pages: Some(state.clone()),
            read_cause: Some(ReadCause {
                expected_bytes: room.map(|(needed, _)| needed),
                actual_bytes: room.map(|(_, free)| free),
                ..ReadCause::new(ReadCauseKind::MenuClipsFailed)
            }),
            navigation_fault: fault,
            ..report(reason.end())
        };
        bounded(
            f.jobs
                .report(&f.sink, WORKER, &f.pass_lease(0), told, StatusAt::default()),
        )
        .await
        .unwrap();
        let end = bounded(reply).await.menu.unwrap_err();
        assert_eq!((end.outcome, end.state), (outcome, Some(state)));
        let cause = end.cause.expect("a cause");
        assert_eq!(cause.kind, OpticalReadCauseKind::MenuClipsFailed);
        assert_eq!(cause.expected_bytes.zip(cause.actual_bytes), room);
        assert_eq!(cause.file.as_deref(), file);
        let told_io = cause.navigation.and_then(|fault| fault.io);
        assert_eq!(told_io.map(|fault| fault.kind), io);
        assert!(matches!(f.pushes.try_recv(), Ok(Push::Cancel { job }) if job == JOB));
    }
}

/// A fetch whose files came and gave no page names the file at fault, with
/// the failed pages rather than as a look at the disc's navigation.
#[tokio::test]
async fn a_fetch_whose_pages_failed_names_the_file() {
    use scryer_application::optical::{OpticalNavigationFaultKind, OpticalReadCauseKind};
    use scryer_transcode_link::navigation_fault::{NavigationFault, NavigationFaultKind};
    const FILE: &str = "BDMV/JAR/00000.jar";
    let mut f = Fixture::new("menu-malformed", 16);
    ready_for_menus(&mut f, true);
    let reply = ask_menu(&f.jobs, &mut f.pushes, None);
    let state = MenuPagesState::Failed(MenuPagesFault::FileMalformed);
    let told = PassReport {
        menu_pages: Some(state.clone()),
        navigation_fault: Some(
            NavigationFault::new(NavigationFaultKind::FileMalformed).naming(FILE),
        ),
        ..report(PassEnd::PassDone)
    };
    bounded(
        f.jobs
            .report(&f.sink, WORKER, &f.pass_lease(0), told, StatusAt::default()),
    )
    .await
    .unwrap();
    let end = bounded(reply).await.menu.unwrap_err();
    assert_eq!(
        (end.outcome, end.state),
        (OpticalMenuFetch::Undrawable, Some(state))
    );
    let cause = end.cause.expect("a cause");
    assert_eq!(cause.kind, OpticalReadCauseKind::MenuClipsFailed);
    assert_eq!(cause.file.as_deref(), Some(FILE));
    assert_eq!(
        cause.navigation.map(|fault| fault.kind),
        Some(OpticalNavigationFaultKind::FileMalformed)
    );
}

/// A still of the title 7, as its worker sends it.
fn still(sample: u32) -> EarlyPreview {
    let head = b"ftypavif\0\0\0\0mif1avif";
    EarlyPreview {
        facts: PreviewFacts {
            title: 7,
            part: Some(2),
            sample,
            samples: 3,
            at_ms: 1_000 * u64::from(sample),
            length_ms: 60_000,
            chapter: None,
        },
        still: [&24u32.to_be_bytes()[..], &head[..], b"synthetic"].concat(),
    }
}

/// The stills of a disc's titles are there as each came, and its menu's pages
/// too, though the pass that brings them goes on. A frame that is no still is
/// refused, and the menu's request goes on.
#[tokio::test]
async fn early_previews_come_while_the_menus_pass_goes_on() {
    const PAGES: &[u8] = b"synthetic pages";
    let mut f = Fixture::new("menu-early-previews", 16);
    ready_to_fetch(&mut f, true, true);
    let reply = ask_menu_and_previews(&f.jobs, &mut f.pushes, None, true);
    sent(&f, Target::MenuPages { run: 0 }, PAGES).await;
    assert_eq!(
        *f.sink.menu_pages.lock().unwrap(),
        [(
            WORKER.to_string(),
            JOB.to_string(),
            Bytes::from_static(PAGES)
        )]
    );
    let frame = |sample| {
        let EarlyPreview { facts, still } = still(sample);
        early_previews::encode(&facts, &still).unwrap()
    };
    let at = |index| Target::EarlyPreview { run: 0, index };
    sent(&f, at(0), &frame(0)).await;
    let taken = |sample| (WORKER.to_string(), JOB.to_string(), still(sample));
    assert_eq!(*f.sink.early_previews.lock().unwrap(), [taken(0)]);
    // What is no still ends nothing but itself.
    let torn = b"torn";
    let upload = bounded(f.upload(at(1), torn, 4)).await;
    let refused = bounded(f.jobs.finish(
        &f.sink,
        WORKER,
        &upload,
        UploadFinish {
            size: torn.len() as u64,
            crc: crc64(torn),
            blake3: None,
        },
    ))
    .await
    .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::UploadMismatch);
    sent(&f, at(2), &frame(2)).await;
    assert_eq!(*f.sink.early_previews.lock().unwrap(), [taken(0), taken(2)]);

    let told = PassReport {
        menu_pages: Some(MenuPagesState::Complete),
        early_previews: Some(EarlyPreviewsReport::of(
            2,
            1,
            vec![MissingPreview {
                title: 7,
                part: Some(2),
                sample: 1,
                fault: EarlyPreviewFault::UploadFailed,
            }],
            None,
        )),
        ..report(PassEnd::PassDone)
    };
    bounded(
        f.jobs
            .report(&f.sink, WORKER, &f.pass_lease(0), told, StatusAt::default()),
    )
    .await
    .unwrap();
    let answer = bounded(reply).await;
    assert_eq!(
        answer.menu,
        Ok(FetchedMenu {
            state: Some(MenuPagesState::Complete),
            pages: Some(Bytes::from_static(PAGES)),
            cause: None,
        })
    );
    let previews = answer.previews.expect("how the previews ended");
    assert_eq!(previews.state, OpticalEarlyPreviewsState::Partial);
    assert_eq!(previews.missing.len(), 1);
    assert_eq!(
        previews.missing[0].fault,
        OpticalEarlyPreviewFault::UploadFailed
    );
}

/// A disc whose titles cannot be sampled ahead of its read says so beside its
/// menu, and a still no one wants any more is refused.
#[tokio::test]
async fn why_no_early_preview_came_is_told_beside_the_menu() {
    let mut f = Fixture::new("menu-early-scrambled", 16);
    ready_to_fetch(&mut f, true, true);
    let reply = ask_menu_and_previews(&f.jobs, &mut f.pushes, None, true);
    f.sink.no_early_previews.store(true, Ordering::Relaxed);
    let EarlyPreview { facts, still } = still(0);
    let frame = early_previews::encode(&facts, &still).unwrap();
    let upload = bounded(f.upload(Target::EarlyPreview { run: 0, index: 0 }, &frame, 64)).await;
    bounded(f.jobs.finish(
        &f.sink,
        WORKER,
        &upload,
        UploadFinish {
            size: frame.len() as u64,
            crc: crc64(&frame),
            blake3: None,
        },
    ))
    .await
    .unwrap_err();
    let told = PassReport {
        menu_clips: Some(MenuClipsReason::Known(MenuClipsFault::NoMenu)),
        early_previews: Some(EarlyPreviewsReport::failed(EarlyPreviewFault::Scrambled)),
        ..report(PassEnd::PassDone)
    };
    bounded(
        f.jobs
            .report(&f.sink, WORKER, &f.pass_lease(0), told, StatusAt::default()),
    )
    .await
    .unwrap();
    let answer = bounded(reply).await;
    assert_eq!(answer.menu.unwrap_err().outcome, OpticalMenuFetch::NoMenu);
    let previews = answer.previews.expect("how the previews ended");
    assert_eq!(previews.state, OpticalEarlyPreviewsState::Failed);
    assert_eq!(previews.cause, Some(OpticalEarlyPreviewFault::Scrambled));
}

/// Only a worker that says it draws menus may send a menu's pages.
#[tokio::test]
async fn a_worker_that_draws_no_menus_is_not_offered_their_target() {
    for menu_pages in [false, true] {
        let mut f = Fixture::new("menu-pages-offer", 16);
        ready_for_menus(&mut f, menu_pages);
        // Held while the target is looked for: dropping it ends the job.
        let _reply = if menu_pages {
            Some(ask_menu(&f.jobs, &mut f.pushes, None))
        } else {
            assert_eq!(
                bounded(
                    f.jobs
                        .optical_menu_clips(WORKER, JOB, "drive", 5, MENU_DISC, None, false)
                )
                .await,
                OpticalMenuFetch::NotSupported.into()
            );
            assert!(f.pushes.try_recv().is_err());
            assert!(f.jobs.leased_jobs(WORKER).is_empty());
            None
        };
        let may_send = f
            .jobs
            .leases()
            .authorize(
                WORKER,
                Route::UploadFinish {
                    job: JOB.into(),
                    target: Target::MenuPages { run: 0 },
                },
            )
            .is_ok();
        assert_eq!(may_send, menu_pages);
    }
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
        bounded(f.jobs.report(
            &f.sink,
            WORKER,
            &f.pass_lease(0),
            report(end),
            StatusAt::default(),
        ))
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
        bounded(navigate(&f.jobs, JOB, 4)).await,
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

/// A worker that still lists the drive refused because it takes nothing now.
#[tokio::test]
async fn a_worker_that_refuses_as_it_is_paused_keeps_its_drive_to_ask_again() {
    let mut f = Fixture::new("navigation-paused", 16);
    ready(&f.jobs, 1, 5);
    let reply = start(&f.jobs, &mut f.pushes);
    assert!(
        f.jobs
            .refuse_navigation(1, JOB, JobRefusal::ResourceUnavailable)
    );
    assert_eq!(bounded(reply).await, Err(DriveRequestError::DriveBusy));
    assert!(f.jobs.leased_jobs(WORKER).is_empty());
}

#[tokio::test]
async fn navigation_refusal_identifies_a_drive_that_disappeared_before_dispatch() {
    let mut f = Fixture::new("navigation-unavailable", 16);
    ready(&f.jobs, 1, 5);
    let reply = start(&f.jobs, &mut f.pushes);
    f.jobs
        .registry
        .note_optical(1, false, None, &crate::registry::disc_ffmpeg());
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
        bounded(navigate(&f.jobs, JOB, 5)).await,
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
                .unwrap()
                .into(),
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
            JobRefusal::FfmpegBuild,
            Error::Pass(PassReason::WorkerFfmpegUnsupported),
        ),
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
