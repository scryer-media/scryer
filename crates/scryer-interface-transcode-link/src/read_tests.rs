//! Disc reads as the link serves them: synthetic stream files uploaded by
//! fake drive workers, driven from Scryer's side.

use super::*;
use scryer_application::optical::OpticalReaderKind;
use scryer_application::optical::refusal as optical;
use scryer_application::transcoding::jobs::OpticalReadFile;
use scryer_transcode_command::PassKind;
use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
use scryer_transcode_link::messages::validate_push;
use std::time::Duration;

const DRIVE: &str = "drive";
const GENERATION: u64 = 5;
const FINGERPRINT: [u8; 32] = [7; 32];
const BLOCK: usize = 1000;

fn optical_inventory() -> Optical {
    Optical {
        resume_reads: false,
        contract: OPTICAL_CONTRACT,
        readers: vec![],
        drives: vec![Drive {
            id: DRIVE.into(),
            generation: GENERATION,
            label: None,
            formats: vec![],
            state: DriveState::Ready,
        }],
    }
}

fn worker(index: usize) -> String {
    format!("drive-worker-{index}")
}

/// Distinct synthetic stream files, one per length.
fn stream_files(seed: u8, lengths: &[usize]) -> Vec<Vec<u8>> {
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

fn read_start(job: &str, run: u32, files: &[Vec<u8>]) -> OpticalReadStart {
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
    }
}

async fn bounded<T>(work: impl Future<Output = T>) -> T {
    tokio::time::timeout(Duration::from_secs(60), work)
        .await
        .expect("a disc read stalled")
}

/// Fake drive workers, each on its own connection, and Scryer's link.
struct Drives {
    folder: Folder,
    registry: Arc<Registry>,
    jobs: LinkJobs,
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
        let jobs = LinkJobs::new(registry.clone(), Some(folder.0.join("scratch")));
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
        registry.note_optical(id, false, Some(optical_inventory()));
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

fn digest(bytes: &[u8]) -> [u8; 32] {
    *blake3::hash(bytes).as_bytes()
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
        [("read-b".to_string(), 1, Some(optical::READER_KEYS_MISSING))]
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
        },
        ReaderAttempt {
            reader: ReaderKind::Unknown,
            end: PassEnd::PassReaderFailed,
            cause: None,
        },
        ReaderAttempt {
            reader: ReaderKind::MakeMkv,
            end: PassEnd::PassDone,
            cause: None,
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
                end: Some(optical::READER_CANNOT_OPEN.into()),
                cause: Some(OpticalReadCause {
                    file: Some("BDMV/STREAM/00801.m2ts".into()),
                    expected_bytes: Some(2048),
                    actual_bytes: Some(150),
                    ..OpticalReadCause::new(OpticalReadCauseKind::FileLength)
                }),
            },
            OpticalReaderTried {
                reader: OpticalReaderKind::MakeMkv,
                end: None,
                cause: None,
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
            },
            OpticalUnreadableFile {
                path: "BDMV/STREAM/00800.m2ts".into(),
                bytes: None,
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
            job_id: "read-c".to_string(),
            run: 1,
        },
    );

    // A block that already arrived is refused with where to go on from.
    let behind = bounded(drives.send(&worker, &start, 0, bytes, half - BLOCK, half))
        .await
        .err()
        .expect("a block below the received bytes is refused");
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
                (index == FAILING).then_some(optical::READER_FAILED),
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
    });
    drives.registry.note_optical(1, false, Some(inventory));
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
