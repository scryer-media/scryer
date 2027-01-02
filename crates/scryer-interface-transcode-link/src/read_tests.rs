//! Disc reads as the link serves them: synthetic stream files uploaded by
//! fake drive workers, driven from Scryer's side.

use super::*;
use scryer_application::optical::refusal as optical;
use scryer_application::optical::{OpticalDiscPlace, OpticalReaderKind};
use scryer_application::transcoding::jobs::OpticalReadFile;
use scryer_transcode_command::PassKind;
use scryer_transcode_link::checkin::{
    Drive, DriveState, OPTICAL_CONTRACT, Optical, Reader, ReaderMissing,
};
use scryer_transcode_link::messages::validate_push;
use std::time::Duration;

pub(super) const DRIVE: &str = "drive";
pub(super) const GENERATION: u64 = 5;
pub(super) const FINGERPRINT: [u8; 32] = [7; 32];
const BLOCK: usize = 1000;

pub(super) fn optical_inventory() -> Optical {
    Optical {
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
            id: DRIVE.into(),
            generation: GENERATION,
            label: None,
            formats: vec![],
            disc_kind: None,
            state: DriveState::Ready,
        }],
    }
}

pub(super) fn worker(index: usize) -> String {
    format!("drive-worker-{index}")
}

/// Distinct synthetic stream files, one per length.
pub(super) fn stream_files(seed: u8, lengths: &[usize]) -> Vec<Vec<u8>> {
    lengths
        .iter()
        .enumerate()
        .map(|(index, &length)| {
            pattern(length)
                .into_iter()
                .map(|byte| byte ^ seed ^ index as u8)
                .collect()
        })
        .collect()
}

pub(super) fn read_start(job: &str, run: u32, files: &[Vec<u8>]) -> OpticalReadStart {
    OpticalReadStart {
        job_id: job.to_string(),
        run,
        drive_id: DRIVE.to_string(),
        generation: GENERATION,
        fingerprint: FINGERPRINT,
        readers: vec![OpticalReaderKind::FreeMkv, OpticalReaderKind::MakeMkv],
        files: files
            .iter()
            .enumerate()
            .map(|(index, bytes)| OpticalReadFile {
                path: format!("BDMV/STREAM/{index:05}.m2ts"),
                length: bytes.len() as u64,
            })
            .collect(),
        titles: Vec::new(),
        ranges: None,
        place: OpticalDiscPlace::Scryer,
        keep: None,
        menu_language: None,
    }
}

pub(super) async fn bounded<T>(work: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(60), work)
        .await
        .expect("a disc read stalled")
}

/// Fake drive workers, each on its own connection, and Scryer's link.
struct Drives {
    folder: Folder,
    registry: Arc<Registry>,
    jobs: Arc<LinkJobs>,
    pushes: Vec<mpsc::Receiver<Push>>,
    sink: Sink,
}

impl Drives {
    fn new(name: &str, count: usize) -> Self {
        let folder = Folder::new(name);
        let registry = Arc::new(Registry::default());
        let mut pushes = Vec::new();
        for index in 0..count {
            let fingerprint = format!("fp-drive-{index}");
            registry.remember(
                &fingerprint,
                Known {
                    worker_id: worker(index),
                    name: format!("synthetic drive worker {index}"),
                },
            );
            pushes.push(Self::connect(&registry, index + 1, &fingerprint));
        }
        let jobs = Arc::new(LinkJobs::new(
            registry.clone(),
            Some(folder.0.join("scratch")),
        ));
        Self {
            folder,
            registry,
            jobs,
            pushes,
            sink: Sink::default(),
        }
    }

    /// Open connection `id` for the worker whose key is `fingerprint`, with
    /// its check-in, and return its control stream's receiver.
    fn connect(registry: &Registry, id: ConnectionId, fingerprint: &str) -> mpsc::Receiver<Push> {
        registry
            .open(id, fingerprint, Closer::default(), Utc::now())
            .unwrap();
        let (sender, pushes) = mpsc::channel(CONTROL_QUEUE);
        registry.set_control(id, sender);
        registry.note_optical(
            id,
            false,
            Some(optical_inventory()),
            &crate::registry::disc_ffmpeg(),
        );
        pushes
    }

    fn upload_lease(&self, worker: &str, job: &str, target: Target) -> UploadLease {
        match self.jobs.leases().authorize(
            worker,
            Route::UploadFinish {
                job: job.to_owned(),
                target,
            },
        ) {
            Ok(Authorized::UploadFinish { upload }) => upload,
            other => panic!("not an upload: {other:?}"),
        }
    }

    fn pass_lease(&self, worker: &str, job: &str, run: u32) -> PassLease {
        match self.jobs.leases().authorize(
            worker,
            Route::Report {
                job: job.to_string(),
                run,
            },
        ) {
            Ok(Authorized::Report { pass }) => pass,
            other => panic!("not a report: {other:?}"),
        }
    }

    /// Send `bytes[from..to]` of the file `index` in blocks.
    async fn send(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        bytes: &[u8],
        from: usize,
        to: usize,
    ) -> Result<UploadLease, BlockRefusal> {
        let upload = self.upload_lease(
            worker,
            &start.job_id,
            Target::Disc {
                run: start.run,
                index,
            },
        );
        let mut at = from;
        while at < to {
            let end = (at + BLOCK).min(to);
            let data = Bytes::copy_from_slice(&bytes[at..end]);
            let crc = crc64(&data);
            self.jobs
                .upload_block(&self.sink, worker, &upload, at as u64, data, Some(crc))
                .await?;
            at = end;
        }
        Ok(upload)
    }

    /// Upload and finish file `index` whole; `digest` is the BLAKE3 the
    /// worker reports for it.
    async fn upload_file(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        bytes: &[u8],
        digest: [u8; 32],
    ) -> Result<u64, LinkError> {
        let upload = self
            .send(worker, start, index, bytes, 0, bytes.len())
            .await
            .map_err(|refusal| refusal.error)?;
        self.finish(worker, &upload, bytes, digest).await
    }

    async fn finish(
        &self,
        worker: &str,
        upload: &UploadLease,
        bytes: &[u8],
        digest: [u8; 32],
    ) -> Result<u64, LinkError> {
        self.jobs
            .finish(
                &self.sink,
                worker,
                upload,
                UploadFinish {
                    size: bytes.len() as u64,
                    crc: crc64(bytes),
                    blake3: Some(digest),
                },
            )
            .await
    }

    async fn end_pass(&self, worker: &str, start: &OpticalReadStart, end: PassEnd) {
        self.jobs
            .report(
                &self.sink,
                worker,
                &self.pass_lease(worker, &start.job_id, start.run),
                report(end),
                StatusAt::default(),
            )
            .await
            .unwrap();
    }

    fn piece(&self, job: &str, run: u32, index: u32) -> PathBuf {
        self.folder
            .0
            .join("scratch")
            .join(job)
            .join(format!("r{run}-d{index}.disc"))
    }

    /// The pushes a start gave worker `index`: its drive job, then its pass.
    fn take_start(&mut self, index: usize, start: &OpticalReadStart) {
        let job = self.pushes[index].try_recv().expect("the drive job");
        assert!(validate_push(&job, &[]).is_ok());
        assert!(
            matches!(&job, Push::Job { job, handle, size: 0, drive: Some(drive), resource: Some(resource), .. }
                if *job == start.job_id && handle.is_empty() && drive.drive == DRIVE
                    && drive.generation == GENERATION && drive.fingerprint == Some(FINGERPRINT)
                    && resource == "drive:drive"),
            "{job:?}"
        );
        let pass = self.pushes[index].try_recv().expect("the read's pass");
        assert!(validate_push(&pass, &[]).is_ok());
        match pass {
            Push::Pass {
                job,
                run,
                spec,
                keep_from: None,
                mapped: None,
                resume: None,
                title: None,
                menu_language: None,
                early_previews: false,
            } => {
                assert_eq!((job.as_str(), run), (start.job_id.as_str(), start.run));
                assert_eq!(spec.kind, PassKind::DiscRead);
                assert!(spec.validate().is_ok());
                let read = spec.disc_read.expect("the read's files");
                assert_eq!(read.files.len(), start.files.len());
                assert_eq!(
                    read.readers,
                    [
                        scryer_transcode_command::ReaderKind::FreeMkv,
                        scryer_transcode_command::ReaderKind::MakeMkv
                    ]
                );
            }
            other => panic!("not a pass: {other:?}"),
        }
    }
}

pub(super) fn digest(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
}

/// A worker that draws menus is granted the room for one beside the read's
/// files, and the menu it sends reaches the import apart from them. One that
/// does not may send none, and its read runs as ever.
#[tokio::test]
async fn a_disc_read_brings_its_menu_where_the_worker_draws_menus() {
    use scryer_application::optical::early_menu::FetchedMenu;
    use scryer_transcode_link::menu_pages::{DiscLanguage, MenuPagesFault, MenuPagesState};
    const PAGES: &[u8] = b"synthetic pages";
    let failed = MenuPagesState::Failed(MenuPagesFault::NoMenu);
    for (menu_pages, state, frame) in [
        (true, Some(MenuPagesState::Complete), Some(PAGES)),
        (true, Some(failed), None),
        (true, None, None),
        (false, None, None),
    ] {
        let mut drives = Drives::new("disc-read-menu", 1);
        let worker = worker(0);
        drives.registry.note_optical(
            1,
            false,
            Some(Optical {
                menu_pages,
                ..optical_inventory()
            }),
            &crate::registry::disc_ffmpeg(),
        );
        let files = stream_files(1, &[BLOCK]);
        let start = OpticalReadStart {
            menu_language: Some("de"),
            ..read_start("read-menu", 1, &files)
        };
        assert!(drives.jobs.start_optical_read(&worker, &start));
        let asked = std::iter::from_fn(|| drives.pushes[0].try_recv().ok())
            .find_map(|push| match push {
                Push::Pass { menu_language, .. } => Some(menu_language),
                _ => None,
            })
            .expect("the read's pass");
        assert_eq!(asked, DiscLanguage::new("de"));

        bounded(drives.upload_file(&worker, &start, 0, &files[0], digest(&files[0])))
            .await
            .unwrap();
        let target = Target::MenuPages { run: 1 };
        let offered = drives
            .jobs
            .leases()
            .authorize(
                &worker,
                Route::UploadFinish {
                    job: start.job_id.clone(),
                    target,
                },
            )
            .is_ok();
        assert_eq!(offered, menu_pages);
        if let Some(frame) = frame {
            let upload = drives.upload_lease(&worker, &start.job_id, target);
            bounded(drives.jobs.upload_block(
                &drives.sink,
                &worker,
                &upload,
                0,
                Bytes::copy_from_slice(frame),
                Some(crc64(frame)),
            ))
            .await
            .map_err(|refusal| refusal.error)
            .unwrap();
            bounded(drives.jobs.finish(
                &drives.sink,
                &worker,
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
        let told = PassReport {
            menu_pages: state.clone(),
            ..report(PassEnd::PassDone)
        };
        bounded(drives.jobs.report(
            &drives.sink,
            &worker,
            &drives.pass_lease(&worker, &start.job_id, 1),
            told,
            StatusAt::default(),
        ))
        .await
        .unwrap();
        let wanted: Vec<_> = state
            .map(|state| {
                let menu = FetchedMenu {
                    state: Some(state),
                    pages: frame.map(Bytes::copy_from_slice),
                    cause: None,
                };
                (start.job_id.clone(), Some("de"), menu)
            })
            .into_iter()
            .collect();
        assert_eq!(*drives.sink.menus.lock().unwrap(), wanted);
        assert_eq!(drives.sink.pieces.lock().unwrap().len(), 1);
        assert_eq!(drives.sink.reads.lock().unwrap().len(), 1);
    }
}

#[tokio::test]
async fn a_disc_read_arrives_byte_identical_and_its_end_reaches_the_import() {
    let mut drives = Drives::new("disc-read", 1);
    let worker = worker(0);
    let files = stream_files(1, &[3 * BLOCK + 17, 1, 2 * BLOCK]);
    let start = read_start("read-a", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    drives.take_start(0, &start);

    for (index, bytes) in files.iter().enumerate() {
        bounded(drives.upload_file(&worker, &start, index as u32, bytes, digest(bytes)))
            .await
            .unwrap();
    }
    for (index, bytes) in files.iter().enumerate() {
        let piece = drives.piece("read-a", 1, index as u32);
        assert_eq!(
            std::fs::read(&piece).unwrap(),
            *bytes,
            "{}",
            piece.display()
        );
    }
    let pieces = drives.sink.pieces.lock().unwrap().clone();
    assert_eq!(pieces.len(), files.len());
    for (index, piece) in pieces.iter().enumerate() {
        assert_eq!(
            (piece.run, piece.segment, piece.item),
            (1, Some(index as u32), Some(index as u32))
        );
        assert_eq!(piece.size, files[index].len() as u64);
    }

    bounded(drives.end_pass(&worker, &start, PassEnd::PassDone)).await;
    assert_eq!(
        *drives.sink.reads.lock().unwrap(),
        [("read-a".to_string(), 1, None)]
    );
    assert!(drives.sink.ends.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_disc_file_that_fails_its_digest_is_refused_and_a_reader_end_keeps_its_code() {
    let mut drives = Drives::new("disc-digest", 1);
    let worker = worker(0);
    let files = stream_files(2, &[BLOCK + 3]);
    let start = read_start("read-b", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    drives.take_start(0, &start);
    let refused = bounded(drives.upload_file(&worker, &start, 0, &files[0], [0; 32]))
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::UploadMismatch);
    assert!(drives.sink.pieces.lock().unwrap().is_empty());
    assert!(!drives.piece("read-b", 1, 0).exists());

    bounded(drives.end_pass(&worker, &start, PassEnd::PassReaderKeysMissing)).await;
    assert_eq!(
        *drives.sink.reads.lock().unwrap(),
        [(
            "read-b".to_string(),
            1,
            Some(optical::OpticalReason::ReaderKeysMissing.code())
        )]
    );
}

#[test]
fn a_read_report_names_its_readers_in_scryer_terms() {
    use scryer_application::optical::{
        OpticalReadCause, OpticalReadCauseKind, OpticalReaderKind, OpticalReaderTried,
    };
    use scryer_application::transcoding::jobs::OpticalReadFile;
    use scryer_transcode_command::ReaderKind;
    use scryer_transcode_link::messages::ReaderAttempt;
    use scryer_transcode_link::read_cause::{ReadCause, ReadCauseKind};
    let mut report = report(PassEnd::PassDone);
    report.reader = Some(ReaderKind::MakeMkv);
    report.tried = vec![
        ReaderAttempt {
            reader: ReaderKind::FreeMkv,
            end: PassEnd::PassReaderCannotOpen,
            cause: Some(ReadCause {
                file: Some(1),
                expected_bytes: Some(2048),
                actual_bytes: Some(150),
                ..ReadCause::new(ReadCauseKind::FileLength)
            }),
            // Past its total: it is told as all of it.
            read_bytes: Some(5000),
            total_bytes: Some(4096),
        },
        ReaderAttempt::new(ReaderKind::Unknown, PassEnd::PassReaderFailed),
        // A count without its total is none.
        ReaderAttempt {
            read_bytes: Some(4096),
            ..ReaderAttempt::new(ReaderKind::MakeMkv, PassEnd::PassDone)
        },
    ];
    report.read_cause = Some(ReadCause::new(ReadCauseKind::DriveCheckFailed));
    let files = ["00800", "00801"].map(|name| OpticalReadFile {
        path: format!("BDMV/STREAM/{name}.m2ts"),
        length: 2048,
    });
    let read = super::super::optical_read_report(&report, &files);
    assert_eq!(read.reader, Some(OpticalReaderKind::MakeMkv));
    assert_eq!(
        read.tried,
        [
            OpticalReaderTried {
                reader: OpticalReaderKind::FreeMkv,
                end: Some(optical::OpticalReason::ReaderCannotOpen.code().into()),
                cause: Some(OpticalReadCause {
                    file: Some("BDMV/STREAM/00801.m2ts".into()),
                    expected_bytes: Some(2048),
                    actual_bytes: Some(150),
                    ..OpticalReadCause::new(OpticalReadCauseKind::FileLength)
                }),
                read_bytes: Some(4096),
                total_bytes: Some(4096),
            },
            OpticalReaderTried {
                reader: OpticalReaderKind::MakeMkv,
                end: None,
                cause: None,
                read_bytes: None,
                total_bytes: None,
            },
        ]
    );
    assert_eq!(
        read.cause,
        Some(OpticalReadCause::new(
            OpticalReadCauseKind::DriveCheckFailed
        ))
    );
    assert!(!read.hashes_unverified);
    assert!(read.unreadable.is_empty());
}

#[test]
fn a_read_report_names_its_unreadable_files_by_path_and_says_the_hashes_went_unchecked() {
    use scryer_application::optical::OpticalUnreadableFile;
    use scryer_application::transcoding::jobs::OpticalReadFile;
    use scryer_transcode_link::messages::Unreadable;
    let files = [
        OpticalReadFile {
            path: "BDMV/STREAM/00800.m2ts".into(),
            length: 6144,
        },
        OpticalReadFile {
            path: "BDMV/STREAM/00801.m2ts".into(),
            length: 2048,
        },
    ];
    let mut report = report(PassEnd::PassDiscUnreadable);
    report.hashes_unverified = true;
    report.unreadable = vec![
        Unreadable {
            index: 1,
            bytes: Some(4096),
        },
        // Named twice: said once.
        Unreadable {
            index: 1,
            bytes: None,
        },
        Unreadable {
            index: 0,
            bytes: None,
        },
    ];
    let read = super::super::optical_read_report(&report, &files);
    assert!(read.hashes_unverified);
    assert_eq!(
        read.unreadable,
        [
            OpticalUnreadableFile {
                path: "BDMV/STREAM/00801.m2ts".into(),
                bytes: Some(4096),
                doubt: scryer_application::optical::OpticalFileDoubt::Reported,
            },
            OpticalUnreadableFile {
                path: "BDMV/STREAM/00800.m2ts".into(),
                bytes: None,
                doubt: scryer_application::optical::OpticalFileDoubt::Reported,
            },
        ]
    );

    // One the read does not have: which files are unreadable is not known.
    report.unreadable.push(Unreadable {
        index: 7,
        bytes: None,
    });
    let read = super::super::optical_read_report(&report, &files);
    assert!(read.unreadable.is_empty());
}

/// A clean read that its reader only cannot vouch for is told apart from a
/// damaged one by the kind its worker gives, although a worker ends both the
/// same way.
#[test]
fn a_read_that_is_only_unvouched_is_not_told_as_damaged() {
    use scryer_application::optical::OpticalReadCauseKind;
    use scryer_application::transcoding::jobs::OpticalReadFile;
    use scryer_transcode_command::ReaderKind;
    use scryer_transcode_link::messages::{ReaderAttempt, Unreadable};
    use scryer_transcode_link::read_cause::{ReadCause, ReadCauseKind};
    let files = [OpticalReadFile {
        path: "VIDEO_TS/VTS_01_1.VOB".into(),
        length: 4096,
    }];
    let ended = |cause: ReadCause| {
        let mut ended = report(PassEnd::PassDiscUnreadable);
        ended.reader = Some(ReaderKind::MakeMkv);
        ended.read_cause = Some(cause);
        ended.tried = vec![ReaderAttempt {
            cause: Some(cause),
            ..ReaderAttempt::new(ReaderKind::MakeMkv, PassEnd::PassDiscUnreadable)
        }];
        ended.unreadable = vec![Unreadable {
            index: 0,
            bytes: None,
        }];
        ended
    };
    let told = |report: &PassReport| {
        let read = super::super::optical_read_report(report, &files);
        (
            read.cause.map(|cause| cause.kind),
            read.tried[0].cause.as_ref().map(|cause| cause.kind),
        )
    };
    let unvouched = Some(OpticalReadCauseKind::Unvouched);
    let clean = ended(ReadCause::new(ReadCauseKind::Unvouched));
    assert_eq!(told(&clean), (unvouched, unvouched));
    assert_eq!(super::super::only_unvouched(&clean), Some(1));

    // Damage stays damage, whether or not it names a file.
    let damaged = Some(OpticalReadCauseKind::Damaged);
    for file in [None, Some(0)] {
        let report = ended(ReadCause {
            file,
            ..ReadCause::new(ReadCauseKind::Damaged)
        });
        assert_eq!(told(&report), (damaged, damaged));
        assert_eq!(super::super::only_unvouched(&report), None);
    }
}

/// What fails in the look for a disc's menu after a good read is not said of
/// the read.
#[test]
fn a_failed_look_for_the_menu_is_no_cause_of_the_read() {
    use scryer_transcode_link::menu_pages::{MenuPagesFault, MenuPagesState};
    use scryer_transcode_link::navigation_fault::{NavigationFault, NavigationFaultKind};
    use scryer_transcode_link::read_cause::{ReadCause, ReadCauseKind};
    let mut report = PassReport {
        menu_pages: Some(MenuPagesState::Failed(MenuPagesFault::FileUnreadable)),
        navigation_fault: Some(
            NavigationFault::new(NavigationFaultKind::MenuFileTooLarge).naming("BDMV/menu.jar"),
        ),
        ..report(PassEnd::PassDone)
    };
    assert_eq!(super::super::optical_read_report(&report, &[]).cause, None);
    let why = |report: &PassReport| {
        let menu = super::super::navigation::brought_menu(report, None)?;
        menu.cause.map(|cause| (cause.kind, cause.file))
    };
    // It is said of the menu, with the file it names.
    let of_menu = scryer_application::optical::OpticalReadCauseKind::MenuClipsFailed;
    assert_eq!(why(&report), Some((of_menu, Some("BDMV/menu.jar".into()))));
    // What the read itself failed at is not.
    let failed_read = PassReport {
        read_cause: Some(ReadCause::new(ReadCauseKind::Damaged)),
        ..report.clone()
    };
    assert_eq!(why(&failed_read), None);
    report.menu_pages = None;
    assert!(
        super::super::optical_read_report(&report, &[])
            .cause
            .is_some()
    );
}

#[tokio::test]
async fn a_dropped_link_resumes_a_disc_file_where_it_stopped() {
    let mut drives = Drives::new("disc-resume", 1);
    let worker = worker(0);
    let files = stream_files(3, &[10 * BLOCK + 9]);
    let bytes = &files[0];
    let start = read_start("read-c", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    drives.take_start(0, &start);
    let half = 5 * BLOCK;
    bounded(drives.send(&worker, &start, 0, bytes, 0, half))
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();

    // The link drops; the worker comes back on a new connection that still
    // holds the read. Scryer gives the same run again and lets it go on.
    drives.pushes[0] = Drives::connect(&drives.registry, 2, "fp-drive-0");
    let (held, pending, _receiver) = bounded(drives.jobs.open_control(
        2,
        &worker,
        async { Ok::<_, ()>(vec!["read-c".to_string()]) },
        |job| job.as_str(),
    ))
    .await
    .unwrap();
    assert_eq!(held, ["read-c"]);
    assert!(pending.is_empty());
    let again = drives.jobs.grant_drive(&worker, &start);
    assert!(validate_push(&again, &[]).is_ok());
    drives.jobs.act(
        &worker,
        TranscodeRunAnswer::Continue {
            title_build: false,
            job_id: "read-c".to_string(),
            run: 1,
        },
    );

    // A block that already arrived is refused with where to go on from.
    let behind = bounded(drives.send(&worker, &start, 0, bytes, half - BLOCK, half))
        .await
        .expect_err("a block below the received bytes is refused");
    assert_eq!(behind.error.kind(), ErrorKind::UploadOffset);
    assert_eq!(behind.received, Some(half as u64));
    let upload = bounded(drives.send(&worker, &start, 0, bytes, half, bytes.len()))
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    bounded(drives.finish(&worker, &upload, bytes, digest(bytes)))
        .await
        .unwrap();
    assert_eq!(std::fs::read(drives.piece("read-c", 1, 0)).unwrap(), *bytes);
}

#[tokio::test]
async fn a_new_run_of_a_disc_read_starts_on_a_fresh_lease() {
    let mut drives = Drives::new("disc-rerun", 1);
    let worker = worker(0);
    let files = stream_files(4, &[2 * BLOCK]);
    let first = read_start("read-d", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &first));
    drives.take_start(0, &first);
    bounded(drives.send(&worker, &first, 0, &files[0], 0, BLOCK))
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    let part = drives.folder.0.join("scratch/read-d/r1-d0.part");
    assert!(part.exists());

    let second = read_start("read-d", 2, &files);
    drives
        .jobs
        .act(&worker, TranscodeRunAnswer::StartRead(second.clone()));
    drives.take_start(0, &second);
    // The earlier run's unfinished upload goes with its lease, off the
    // runtime; wait for it by the file itself. Its targets are no longer
    // allowed.
    bounded(async {
        while part.exists() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert!(
        drives
            .jobs
            .leases()
            .authorize(
                &worker,
                Route::UploadFinish {
                    job: "read-d".into(),
                    target: Target::Disc { run: 1, index: 0 },
                },
            )
            .is_err()
    );
    bounded(drives.upload_file(&worker, &second, 0, &files[0], digest(&files[0])))
        .await
        .unwrap();
    assert_eq!(
        std::fs::read(drives.piece("read-d", 2, 0)).unwrap(),
        files[0]
    );
}

#[tokio::test]
async fn five_drive_workers_read_at_once_and_one_failing_leaves_the_others() {
    let mut drives = Drives::new("disc-five", 5);
    let reads: Vec<(String, OpticalReadStart, Vec<Vec<u8>>)> = (0..5)
        .map(|index| {
            let files = stream_files(10 + index as u8, &[2 * BLOCK + index, BLOCK / 2]);
            let start = read_start(&format!("read-{index}"), 1, &files);
            (worker(index), start, files)
        })
        .collect();
    for (index, (worker, start, _)) in reads.iter().enumerate() {
        assert!(drives.jobs.start_optical_read(worker, start));
        drives.take_start(index, start);
    }
    const FAILING: usize = 2;
    let drives = &drives;
    let read = |index: usize| {
        let (worker, start, files) = &reads[index];
        async move {
            for (file, bytes) in files.iter().enumerate() {
                // The failing worker's reader breaks off in its second file.
                let sent = if index == FAILING && file == 1 {
                    drives
                        .upload_file(worker, start, file as u32, bytes, [0; 32])
                        .await
                } else {
                    drives
                        .upload_file(worker, start, file as u32, bytes, digest(bytes))
                        .await
                };
                if sent.is_err() {
                    drives
                        .end_pass(worker, start, PassEnd::PassReaderFailed)
                        .await;
                    return;
                }
            }
            drives.end_pass(worker, start, PassEnd::PassDone).await;
        }
    };
    bounded(async { tokio::join!(read(0), read(1), read(2), read(3), read(4)) }).await;

    let mut ends = drives.sink.reads.lock().unwrap().clone();
    ends.sort();
    let expected: Vec<_> = (0..5)
        .map(|index| {
            (
                format!("read-{index}"),
                1,
                (index == FAILING).then_some(optical::OpticalReason::ReaderFailed.code()),
            )
        })
        .collect();
    assert_eq!(ends, expected);
    for (index, (_, start, files)) in reads.iter().enumerate() {
        for (file, bytes) in files.iter().enumerate() {
            let piece = drives.piece(&start.job_id, 1, file as u32);
            if index == FAILING && file == 1 {
                assert!(!piece.exists());
            } else {
                assert_eq!(
                    std::fs::read(&piece).unwrap(),
                    *bytes,
                    "{}",
                    piece.display()
                );
            }
        }
    }
    let recorded = drives.sink.piece_jobs.lock().unwrap().len();
    assert_eq!(recorded, 5 * 2 - 1);
}

/// A read of chosen titles asks for those alone, keeps each MKV under its
/// digest and tells the import how each title ended.
#[tokio::test]
async fn a_read_of_chosen_titles_keeps_each_mkv_and_reports_each_title() {
    use scryer_application::optical::OpticalTitleReason;
    use scryer_transcode_command::{TitleRequest, TitleSource};
    use scryer_transcode_link::checkin::{Reader, ReaderMissing};
    use scryer_transcode_link::titles::{TitleOutcome, TitleResult, TitleUnmapped};
    let mut drives = Drives::new("title-read", 1);
    let worker = worker(0);
    let request = |number: u32| TitleRequest {
        source: TitleSource::Playlist { number },
        clips: vec![number],
        max_bytes: 4 * BLOCK as u64,
    };
    let names = ["00001", "00002", "00003"];
    let start = OpticalReadStart {
        readers: vec![OpticalReaderKind::MakeMkv],
        files: names
            .iter()
            .map(|name| OpticalReadFile {
                path: (*name).to_string(),
                length: 4 * BLOCK as u64,
            })
            .collect(),
        titles: vec![request(1), request(2), request(3)],
        ..read_start("read-titles", 1, &[])
    };
    // The worker reads no titles, so nothing is sent.
    assert!(!drives.jobs.start_optical_read(&worker, &start));
    assert!(drives.pushes[0].try_recv().is_err());
    let mut inventory = optical_inventory();
    inventory.readers.push(Reader {
        kind: scryer_transcode_command::ReaderKind::MakeMkv,
        version: None,
        ready: true,
        missing: ReaderMissing::None,
        registration: None,
        title_read: true,
        key_unused: false,
    });
    drives
        .registry
        .note_optical(1, false, Some(inventory), &crate::registry::disc_ffmpeg());
    assert!(drives.jobs.start_optical_read(&worker, &start));
    assert!(matches!(
        drives.pushes[0].try_recv(),
        Ok(Push::Job { drive: Some(drive), .. })
            if drive.fingerprint == Some(FINGERPRINT)
    ));
    match drives.pushes[0].try_recv().expect("the pass") {
        Push::Pass { spec, .. } => {
            assert_eq!(spec.kind, PassKind::DiscTitleRead);
            assert!(spec.validate().is_ok());
            assert!(spec.disc_read.is_none());
            assert_eq!(spec.title_read.expect("titles").titles, start.titles);
        }
        other => panic!("not a pass: {other:?}"),
    }

    let mkv = pattern(2 * BLOCK + 3);
    // A title that fails its digest is refused; one that has it is kept.
    for (index, hash) in [(2, [0; 32]), (0, digest(&mkv))] {
        let target = Target::Title { run: 1, index };
        let upload = drives.upload_lease(&worker, "read-titles", target);
        for (at, data) in mkv.chunks(BLOCK).enumerate() {
            bounded(drives.jobs.upload_block(
                &drives.sink,
                &worker,
                &upload,
                (at * BLOCK) as u64,
                Bytes::copy_from_slice(data),
                Some(crc64(data)),
            ))
            .await
            .map_err(|refusal| refusal.error)
            .unwrap();
        }
        let ended = bounded(drives.finish(&worker, &upload, &mkv, hash)).await;
        assert_eq!(
            ended.err().map(|error| error.kind()),
            (index == 2).then_some(ErrorKind::UploadMismatch)
        );
    }
    let pieces = drives.sink.pieces.lock().unwrap().clone();
    assert_eq!(pieces.len(), 1);
    assert_eq!((pieces[0].run, pieces[0].item), (1, Some(0)));
    assert_eq!(
        pieces[0].blake3.as_deref(),
        Some(blake3::hash(&mkv).to_hex().as_str())
    );
    assert_eq!(std::fs::read(&pieces[0].path).unwrap(), mkv);

    let ended = |index, outcome, unmapped| TitleResult {
        index,
        outcome,
        unmapped,
        bytes: (outcome == TitleOutcome::Done).then_some(mkv.len() as u64),
        makemkv_title: None,
        cause: None,
    };
    let mut end = report(PassEnd::PassDiscUnreadable);
    end.titles = vec![
        ended(0, TitleOutcome::Done, None),
        ended(
            1,
            TitleOutcome::NotMapped,
            Some(TitleUnmapped::ClipNotOffered),
        ),
        ended(2, TitleOutcome::ReadError, None),
    ];
    bounded(drives.jobs.report(
        &drives.sink,
        &worker,
        &drives.pass_lease(&worker, "read-titles", 1),
        end,
        StatusAt::default(),
    ))
    .await
    .unwrap();
    let reports = drives.sink.read_reports.lock().unwrap().clone();
    assert_eq!(
        reports[0]
            .titles
            .iter()
            .map(|title| (title.disc_title_id.as_str(), title.reason))
            .collect::<Vec<_>>(),
        [
            ("00001", None),
            ("00002", Some(OpticalTitleReason::ClipNotOffered)),
            ("00003", Some(OpticalTitleReason::ReadError)),
        ]
    );
}

/// Every way a stretch of a clip can end is a reason of its own for the
/// titles that play it, and only the one its reader vouched for is none.
#[test]
fn every_end_of_a_stretch_says_why_its_titles_did_not_arrive() {
    use scryer_application::optical::OpticalTitleReason;
    use scryer_transcode_link::clip_ranges::RangeOutcome;
    let mut reasons = std::collections::HashSet::new();
    for outcome in RangeOutcome::ALL {
        let reason = convert::range_reason(outcome);
        assert_eq!(reason.is_none(), outcome.vouched(), "{outcome:?}");
        if let Some(reason) = reason {
            assert!(reasons.insert(reason.as_str()), "{outcome:?}");
        }
    }
    let later = RangeOutcome::Unknown("RANGE_LATER".into());
    let unknown = convert::range_reason(&later).expect("it vouches for nothing");
    assert_eq!(unknown, OpticalTitleReason::Failed);
    assert!(!reasons.contains(unknown.as_str()));
}

/// Titles read as the stretches of the clips they play: a worker that takes
/// no such read is sent nothing, each stretch arrives as a file with its
/// hash, and a title is done only when all it plays was vouched for.
#[tokio::test]
async fn a_read_of_clip_stretches_reports_each_title_by_what_it_plays() {
    use scryer_application::optical::OpticalTitleReason;
    use scryer_application::transcoding::jobs::{OpticalRangeTitle, OpticalRangesRead};
    use scryer_transcode_command::{CLIP_UNIT, ClipRange};
    use scryer_transcode_link::clip_ranges::{RangeOutcome, RangeResult};
    let mut drives = Drives::new("range-read", 1);
    let worker = worker(0);
    let clip = |number: u32, offset: u64| ClipRange {
        path: format!("BDMV/STREAM/{number:05}.m2ts"),
        clip_length: 4 * CLIP_UNIT,
        offset,
        length: CLIP_UNIT,
    };
    let title = |id: &str, files: &[u32]| OpticalRangeTitle {
        disc_title_id: id.into(),
        files: files.to_vec(),
    };
    let ranges = OpticalRangesRead {
        clips: vec![clip(1, 0), clip(1, 2 * CLIP_UNIT), clip(2, CLIP_UNIT)],
        titles: vec![
            title("00001.1", &[0]),
            title("00002", &[0, 1]),
            title("00003", &[2]),
        ],
    };
    let merged = ranges.merged().expect("stretches of clips");
    assert_eq!(merged.len(), 3);
    let start = OpticalReadStart {
        readers: vec![OpticalReaderKind::MakeMkv],
        files: merged
            .iter()
            .map(|range| OpticalReadFile {
                path: range.path.clone(),
                length: range.length,
            })
            .collect(),
        ranges: Some(ranges.clone()),
        ..read_start("read-ranges", 1, &[])
    };
    assert!(!drives.jobs.start_optical_read(&worker, &start));
    assert!(drives.pushes[0].try_recv().is_err());
    let inventory = Optical {
        clip_ranges: true,
        ..optical_inventory()
    };
    drives
        .registry
        .note_optical(1, false, Some(inventory), &crate::registry::disc_ffmpeg());
    assert!(drives.jobs.start_optical_read(&worker, &start));
    assert!(matches!(
        drives.pushes[0].try_recv(),
        Ok(Push::Job { drive: Some(_), .. })
    ));
    match drives.pushes[0].try_recv().expect("the pass") {
        Push::Pass { spec, .. } => {
            assert_eq!(spec.kind, PassKind::DiscRangeRead);
            assert!(spec.validate().is_ok());
            assert!(spec.disc_read.is_none() && spec.title_read.is_none());
            assert_eq!(spec.range_read, Some(ranges.request()));
        }
        other => panic!("not a pass: {other:?}"),
    }

    let bytes = pattern(CLIP_UNIT as usize);
    let upload = drives
        .send(&worker, &start, 0, &bytes, 0, bytes.len())
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    bounded(drives.finish(&worker, &upload, &bytes, digest(&bytes)))
        .await
        .unwrap();
    let pieces = drives.sink.pieces.lock().unwrap().clone();
    assert_eq!(pieces.len(), 1);
    assert_eq!(
        pieces[0].blake3.as_deref(),
        Some(blake3::hash(&bytes).to_hex().as_str())
    );

    let outcomes = [
        RangeOutcome::VouchedByReader,
        RangeOutcome::UnitNotDecrypted,
        RangeOutcome::NotReached,
    ];
    let mut end = report(PassEnd::PassReaderFailed);
    end.ranges = (0..)
        .zip(&merged)
        .zip(outcomes)
        .map(|((index, range), outcome)| RangeResult::new(index, range, outcome))
        .collect();
    bounded(drives.jobs.report(
        &drives.sink,
        &worker,
        &drives.pass_lease(&worker, "read-ranges", 1),
        end,
        StatusAt::default(),
    ))
    .await
    .unwrap();
    let reports = drives.sink.read_reports.lock().unwrap().clone();
    assert_eq!(
        reports[0]
            .titles
            .iter()
            .map(|title| (title.disc_title_id.as_str(), title.reason))
            .collect::<Vec<_>>(),
        [
            ("00001.1", None),
            ("00002", Some(OpticalTitleReason::NotDecrypted)),
            ("00003", Some(OpticalTitleReason::NotRead)),
        ]
    );

    // One said to be vouched for that is of another stretch vouches for none.
    let elsewhere = RangeResult::new(0, &merged[1], RangeOutcome::VouchedByReader);
    let said = convert::range_titles(&ranges, &[elsewhere]);
    assert!(said.iter().all(|title| title.reason.is_some()), "{said:?}");
}

/// Holds the checks of finished uploads at one of their chunks until opened.
struct HeldChecks {
    /// The call, counted from 1 over all checks, from which they wait.
    from: usize,
    state: std::sync::Mutex<(usize, bool)>,
    opened: std::sync::Condvar,
    waiting: Semaphore,
}

impl HeldChecks {
    fn install(jobs: &LinkJobs, from: usize) -> Arc<Self> {
        let held = Arc::new(Self {
            from,
            state: std::sync::Mutex::new((0, false)),
            opened: std::sync::Condvar::new(),
            waiting: Semaphore::new(0),
        });
        let on_check = held.clone();
        *jobs.on_check.lock().unwrap() = Some(Arc::new(move || {
            on_check.chunk();
            Ok(())
        }));
        held
    }

    fn chunk(&self) {
        let mut state = self.state.lock().unwrap();
        state.0 += 1;
        if state.0 < self.from || state.1 {
            return;
        }
        self.waiting.add_permits(1);
        let (state, _) = self
            .opened
            .wait_timeout_while(state, Duration::from_secs(60), |state| !state.1)
            .unwrap();
        assert!(state.1, "a held check was never let go");
    }

    /// Wait until `count` checks are held.
    async fn holds(&self, count: u32) {
        bounded(self.waiting.acquire_many(count))
            .await
            .unwrap()
            .forget();
    }

    fn open(&self) {
        self.state.lock().unwrap().1 = true;
        self.opened.notify_all();
    }

    fn chunks(&self) -> usize {
        self.state.lock().unwrap().0
    }
}

#[tokio::test]
async fn a_finish_sent_again_is_busy_while_checked_and_then_answered_as_taken() {
    let drives = Drives::new("disc-finish-again", 1);
    let worker = worker(0);
    let files = stream_files(3, &[2 * BLOCK + 9]);
    let start = read_start("read-again", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    let bytes = &files[0];
    let upload = drives
        .send(&worker, &start, 0, bytes, 0, bytes.len())
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    let held = HeldChecks::install(&drives.jobs, 1);
    let finish = || drives.finish(&worker, &upload, bytes, digest(bytes));

    let (first, ()) = tokio::join!(bounded(finish()), async {
        held.holds(1).await;
        let again = bounded(finish()).await.unwrap_err();
        assert_eq!(again.kind(), ErrorKind::Busy);
        assert!(drives.sink.pieces.lock().unwrap().is_empty());
        held.open();
    });
    let first = first.unwrap();
    let chunks = held.chunks();
    assert_eq!(bounded(finish()).await.unwrap(), first);
    // The answer is the piece already taken: nothing is read back again.
    assert_eq!(held.chunks(), chunks);

    let piece = drives.piece("read-again", 1, 0);
    assert_eq!(std::fs::read(&piece).unwrap(), *bytes);
    let left: Vec<PathBuf> = std::fs::read_dir(piece.parent().unwrap())
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    assert_eq!(left, std::slice::from_ref(&piece));
    let pieces = drives.sink.pieces.lock().unwrap();
    assert_eq!(pieces.len(), 2);
    assert!(
        pieces
            .iter()
            .all(|taken| Path::new(&taken.path) == piece && taken.size == bytes.len() as u64)
    );
}

#[tokio::test]
async fn a_check_stops_at_its_next_chunk_when_its_lease_ends_but_not_when_its_worker_disconnects() {
    #[derive(Clone, Copy, Debug, PartialEq)]
    enum Meanwhile {
        JobEnds,
        WorkerIsRevoked,
        WorkerDisconnects,
    }
    for meanwhile in [
        Meanwhile::JobEnds,
        Meanwhile::WorkerIsRevoked,
        Meanwhile::WorkerDisconnects,
    ] {
        let drives = Drives::new("disc-check-stops", 1);
        let worker = worker(0);
        let files = stream_files(4, &[3 * CHECK_CHUNK]);
        let start = read_start("read-stops", 1, &files);
        assert!(drives.jobs.start_optical_read(&worker, &start));
        let bytes = &files[0];
        let upload = drives
            .send(&worker, &start, 0, bytes, 0, bytes.len())
            .await
            .map_err(|refusal| refusal.error)
            .unwrap();
        // Held before the first chunk of the file is read.
        let held = HeldChecks::install(&drives.jobs, 2);
        let (finished, ()) = tokio::join!(
            bounded(drives.finish(&worker, &upload, bytes, digest(bytes))),
            async {
                held.holds(1).await;
                match meanwhile {
                    Meanwhile::JobEnds => drives.jobs.end(&worker, "read-stops"),
                    Meanwhile::WorkerIsRevoked => drives.jobs.end_worker(&worker),
                    Meanwhile::WorkerDisconnects => {
                        drives.registry.close(1);
                        drives.jobs.disconnect_navigation(1);
                    }
                }
                held.open();
            }
        );
        let piece = drives.piece("read-stops", 1, 0);
        if meanwhile == Meanwhile::WorkerDisconnects {
            finished.unwrap();
            assert_eq!(std::fs::read(&piece).unwrap(), *bytes);
        } else {
            assert_eq!(
                finished.unwrap_err().kind(),
                ErrorKind::LeaseUnknown,
                "{meanwhile:?}"
            );
            assert_eq!(held.chunks(), 2, "{meanwhile:?}");
            assert!(!piece.exists(), "{meanwhile:?}");
            assert!(drives.sink.pieces.lock().unwrap().is_empty());
        }
    }
}

#[tokio::test]
async fn long_checks_do_not_hold_up_another_jobs_blocks() {
    let drives = Arc::new(Drives::new("disc-checks-beside", 2));
    let files = Arc::new(stream_files(5, &[BLOCK; CHECK_PERMITS]));
    let start = Arc::new(read_start("read-checked", 1, &files));
    assert!(drives.jobs.start_optical_read(&worker(0), &start));
    let held = HeldChecks::install(&drives.jobs, 1);
    let mut checks = tokio::task::JoinSet::new();
    for index in 0..CHECK_PERMITS {
        let (drives, files, start) = (drives.clone(), files.clone(), start.clone());
        checks.spawn(async move {
            let bytes = &files[index];
            drives
                .upload_file(&worker(0), &start, index as u32, bytes, digest(bytes))
                .await
        });
    }
    held.holds(CHECK_PERMITS as u32).await;

    let other = stream_files(6, &[3 * BLOCK]);
    let beside = read_start("read-beside", 1, &other);
    assert!(drives.jobs.start_optical_read(&worker(1), &beside));
    let sent = bounded(drives.send(&worker(1), &beside, 0, &other[0], 0, other[0].len())).await;
    assert!(sent.is_ok());

    held.open();
    while let Some(checked) = bounded(checks.join_next()).await {
        checked.unwrap().unwrap();
    }
}

fn files_in(folder: &Path) -> Vec<PathBuf> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();
    files.sort();
    files
}

#[tokio::test]
async fn a_finish_scryer_could_not_check_is_checked_when_it_is_sent_again() {
    let drives = Drives::new("disc-check-io", 1);
    let worker = worker(0);
    let files = stream_files(7, &[2 * BLOCK + 9, BLOCK]);
    let start = read_start("read-io", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    let mut uploads = Vec::new();
    for (index, bytes) in files.iter().enumerate() {
        uploads.push(
            drives
                .send(&worker, &start, index as u32, bytes, 0, bytes.len())
                .await
                .map_err(|refusal| refusal.error)
                .unwrap(),
        );
    }
    let fail = |failing: bool| {
        *drives.jobs.on_check.lock().unwrap() = failing.then(|| -> Arc<OnCheck> {
            Arc::new(|| Err(LinkError::new(ErrorKind::Io, "synthetic read failure")))
        });
    };
    fail(true);
    for (upload, bytes) in uploads.iter().zip(&files) {
        for _ in 0..2 {
            let refused = bounded(drives.finish(&worker, upload, bytes, digest(bytes)))
                .await
                .unwrap_err();
            assert_eq!(refused.kind(), ErrorKind::Io);
        }
    }
    fail(false);
    bounded(drives.finish(&worker, &uploads[0], &files[0], digest(&files[0])))
        .await
        .unwrap();
    assert_eq!(
        std::fs::read(drives.piece("read-io", 1, 0)).unwrap(),
        files[0]
    );
    // Another finish than the one that was sealed is still a mismatch, and a
    // final one.
    for digest in [[0; 32], digest(&files[1])] {
        let refused = bounded(drives.finish(&worker, &uploads[1], &files[1], digest))
            .await
            .unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::UploadMismatch);
    }
    assert!(!drives.piece("read-io", 1, 1).exists());
}

#[tokio::test]
async fn an_upload_that_could_not_be_renamed_is_renamed_when_its_finish_is_sent_again() {
    let drives = Drives::new("disc-rename-io", 1);
    let worker = worker(0);
    let files = stream_files(8, &[2 * BLOCK]);
    let bytes = &files[0];
    let start = read_start("read-rename", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    let upload = drives
        .send(&worker, &start, 0, bytes, 0, bytes.len())
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    // A folder with a file in it is in the way of the piece.
    let piece = drives.piece("read-rename", 1, 0);
    let neighbour = piece.join("synthetic neighbour");
    std::fs::create_dir(&piece).unwrap();
    std::fs::write(&neighbour, b"keep").unwrap();
    let checks = HeldChecks::install(&drives.jobs, usize::MAX);
    for _ in 0..2 {
        let refused = bounded(drives.finish(&worker, &upload, bytes, digest(bytes)))
            .await
            .unwrap_err();
        assert_eq!(refused.kind(), ErrorKind::Io);
        assert!(drives.sink.pieces.lock().unwrap().is_empty());
        assert_eq!(std::fs::read(&neighbour).unwrap(), b"keep");
    }
    let chunks = checks.chunks();
    std::fs::remove_file(&neighbour).unwrap();
    std::fs::remove_dir(&piece).unwrap();
    bounded(drives.finish(&worker, &upload, bytes, digest(bytes)))
        .await
        .unwrap();
    assert_eq!(std::fs::read(&piece).unwrap(), *bytes);
    assert_eq!(
        files_in(piece.parent().unwrap()),
        std::slice::from_ref(&piece)
    );
    assert_eq!(drives.sink.pieces.lock().unwrap().len(), 1);
    assert_eq!(checks.chunks(), chunks, "it was verified once");
}

/// Lease a title read of titles of at most `caps` bytes to the worker.
fn lease_titles(drives: &Drives, worker: &str, job: &str, caps: &[usize]) {
    use scryer_transcode_command::{PassKind, TitleRead, TitleRequest, TitleSource};
    let lengths: Vec<Vec<u8>> = caps.iter().map(|&cap| vec![0; cap]).collect();
    let start = read_start(job, 1, &lengths);
    drives.jobs.grant_drive(worker, &start);
    let mut spec = crate::convert::disc_read_spec(&start);
    spec.kind = PassKind::DiscTitleRead;
    spec.disc_read = None;
    spec.title_read = Some(TitleRead {
        titles: caps
            .iter()
            .zip(1..)
            .map(|(&cap, number)| TitleRequest {
                source: TitleSource::Playlist { number },
                clips: vec![number],
                max_bytes: cap as u64,
            })
            .collect(),
    });
    let mut optical = optical_inventory();
    optical.readers = vec![Reader {
        kind: scryer_transcode_command::ReaderKind::MakeMkv,
        version: None,
        ready: true,
        missing: ReaderMissing::None,
        registration: None,
        title_read: true,
        key_unused: false,
    }];
    assert!(drives.jobs.leases().allow_title_pass(
        worker,
        job,
        1,
        &spec,
        &optical,
        &crate::registry::disc_ffmpeg()
    ));
}

#[tokio::test]
async fn a_disc_title_is_held_to_its_cap_and_its_digest() {
    let drives = Drives::new("disc-title", 1);
    let worker = worker(0);
    let titles = stream_files(9, &[2 * BLOCK + 5, BLOCK, BLOCK + 1]);
    // The first two are under their caps, the third is past its own.
    lease_titles(
        &drives,
        &worker,
        "read-titles",
        &[3 * BLOCK, 2 * BLOCK, BLOCK],
    );
    let send = |index: u32, bytes: Vec<u8>| {
        let upload = drives.upload_lease(&worker, "read-titles", Target::Title { run: 1, index });
        let (jobs, sink, worker) = (&drives.jobs, &drives.sink, &worker);
        async move {
            let data = Bytes::from(bytes);
            let crc = crc64(&data);
            jobs.upload_block(sink, worker, &upload, 0, data, Some(crc))
                .await
                .map(|()| upload)
                .map_err(|refusal| refusal.error)
        }
    };
    let folder = drives.folder.0.join("scratch").join("read-titles");

    let upload = send(0, titles[0].clone()).await.unwrap();
    bounded(drives.finish(&worker, &upload, &titles[0], digest(&titles[0])))
        .await
        .unwrap();
    let piece = folder.join("r1-t0.mkv");
    assert_eq!(std::fs::read(&piece).unwrap(), titles[0]);
    let taken = drives.sink.pieces.lock().unwrap().clone();
    assert_eq!(taken.len(), 1);
    assert_eq!(
        (taken[0].run, taken[0].item, taken[0].segment, taken[0].size),
        (1, Some(0), Some(0), titles[0].len() as u64)
    );
    assert_eq!(Path::new(&taken[0].path), piece);

    // Bytes that match their checksum and not their digest are refused.
    let upload = send(1, titles[1].clone()).await.unwrap();
    let refused = bounded(drives.finish(&worker, &upload, &titles[1], digest(&titles[0])))
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::UploadMismatch);

    let refused = send(2, titles[2].clone()).await.unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::UploadQuota);
    assert_eq!(drives.sink.pieces.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn a_check_left_running_by_a_worker_that_never_returns_stops_when_its_job_is_taken_off_it() {
    let drives = Drives::new("disc-check-abandoned", 1);
    let worker = worker(0);
    let files = stream_files(10, &[3 * CHECK_CHUNK]);
    let bytes = &files[0];
    let start = read_start("read-abandoned", 1, &files);
    assert!(drives.jobs.start_optical_read(&worker, &start));
    let upload = drives
        .send(&worker, &start, 0, bytes, 0, bytes.len())
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    let folder = drives.folder.0.join("scratch").join("read-abandoned");
    let part = folder.join("r1-d0.part");
    let neighbour = folder.join("synthetic neighbour");
    std::fs::write(&neighbour, b"keep").unwrap();
    let held = HeldChecks::install(&drives.jobs, 2);
    let (finished, ()) = tokio::join!(
        bounded(drives.finish(&worker, &upload, bytes, digest(bytes))),
        async {
            held.holds(1).await;
            drives.registry.close(1);
            drives.jobs.disconnect_navigation(1);
            // The lease and its file outlive the connection.
            assert_eq!(drives.jobs.leased_jobs(&worker), ["read-abandoned"]);
            assert!(part.exists());
            // The queue gives up on the worker and takes the job off it.
            drives.jobs.stop(&worker, "read-abandoned");
            assert!(drives.jobs.leased_jobs(&worker).is_empty());
            held.open();
        }
    );
    assert_eq!(finished.unwrap_err().kind(), ErrorKind::LeaseUnknown);
    assert_eq!(held.chunks(), 2, "no chunk is read after the lease ended");
    // The file goes off the runtime; wait for it by the file itself.
    bounded(async {
        while part.exists() {
            tokio::task::yield_now().await;
        }
    })
    .await;
    assert_eq!(files_in(&folder), std::slice::from_ref(&neighbour));
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"keep");
    assert!(drives.sink.pieces.lock().unwrap().is_empty());
}
