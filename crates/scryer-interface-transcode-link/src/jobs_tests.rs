use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

use chrono::Utc;
use scryer_application::transcoding::jobs::plan::{PlannedSourceFormat, PlannedTrack};
use scryer_application::transcoding::jobs::{SourceExtent, TranscodePass};
use scryer_transcode_link::accept::{Authorized, Closer};
use scryer_transcode_link::api::Route;
use scryer_transcode_link::messages::CacheFacts;
use tokio::sync::mpsc;

use super::*;
use crate::registry::{CONTROL_QUEUE, Known};
use scryer_transcode_link::checkin::StatusSeq;

const WORKER: &str = "worker-a";
const JOB: &str = "job-a";

/// A folder of the test's own under the system's temporary folder,
/// removed when the test ends.
struct Folder(PathBuf);

impl Folder {
    fn new(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "scryer-link-jobs-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Folder {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// A stopped pass that ended: worker, job, run and what it found of its
/// source.
type StoppedEnd = (String, String, u32, Option<FoundFields>);

#[derive(Default)]
struct Sink {
    pieces: Mutex<Vec<TranscodePiece>>,
    refuse_pieces: AtomicBool,
    answer: Mutex<Option<TranscodeRunAnswer>>,
    ends: Mutex<Vec<TranscodePassEnd>>,
    changed: Mutex<Vec<(String, Option<u64>)>>,
    no_room: AtomicBool,
    /// Holds each question about scratch room until it is let go.
    room_gate: Mutex<Option<Arc<RoomGate>>>,
    /// The jobs whose pieces were recorded, in order.
    piece_jobs: Mutex<Vec<String>>,
    /// Disc read ends: job, run and the import's reason.
    reads: Mutex<Vec<(String, u32, Option<&'static str>)>>,
    read_reports: Mutex<Vec<scryer_application::optical::OpticalReadReport>>,
    /// What ended disc reads sent of files kept from an earlier run.
    kept: Mutex<Vec<OpticalReadKept>>,
    /// Accepted files put back in progress: job, run and file.
    withdrawn: Mutex<Vec<(String, u32, u32)>>,
    /// Files told of while they were sent: job, run, file and bytes here.
    arriving: Mutex<Vec<(String, u32, u32, u64)>>,
    /// Menus that came with disc reads: job, language asked and what came.
    menus: Mutex<Vec<BroughtMenu>>,
    /// Pages of a menu taken while its pass goes on: worker, job and bytes.
    menu_pages: Mutex<Vec<(String, String, Bytes)>>,
    /// Early previews taken: worker, job and the still.
    early_previews: Mutex<Vec<(String, String, EarlyPreview)>>,
    /// No early preview is wanted.
    no_early_previews: AtomicBool,
    /// What passes that were stopped found of their source: job and run.
    stopped_ended: Mutex<Vec<StoppedEnd>>,
    /// Recording a piece panics.
    broken: AtomicBool,
}

type BroughtMenu = (
    String,
    Option<&'static str>,
    scryer_application::optical::early_menu::FetchedMenu,
);

struct RoomGate {
    asked: Semaphore,
    let_go: Semaphore,
}

#[async_trait]
impl JobSink for Sink {
    fn optical_menu_brought(
        &self,
        job_id: &str,
        language: Option<&'static str>,
        menu: scryer_application::optical::early_menu::FetchedMenu,
    ) {
        self.menus
            .lock()
            .unwrap()
            .push((job_id.to_string(), language, menu));
    }

    fn optical_menu_pages(&self, worker_id: &str, job_id: &str, pages: Bytes) {
        self.menu_pages
            .lock()
            .unwrap()
            .push((worker_id.to_string(), job_id.to_string(), pages));
    }

    async fn optical_early_preview(
        &self,
        worker_id: &str,
        job_id: &str,
        preview: EarlyPreview,
    ) -> bool {
        self.early_previews.lock().unwrap().push((
            worker_id.to_string(),
            job_id.to_string(),
            preview,
        ));
        !self.no_early_previews.load(Ordering::Relaxed)
    }

    async fn record_piece(
        &self,
        _worker_id: &str,
        job_id: &str,
        piece: TranscodePiece,
    ) -> AppResult<bool> {
        assert!(!self.broken.load(Ordering::Relaxed), "a test's panic");
        if self.refuse_pieces.load(Ordering::Relaxed) {
            return Ok(false);
        }
        self.piece_jobs.lock().unwrap().push(job_id.to_string());
        self.pieces.lock().unwrap().push(piece);
        Ok(true)
    }

    async fn withdraw_piece(
        &self,
        _worker_id: &str,
        job_id: &str,
        run: u32,
        segment: u32,
    ) -> AppResult<()> {
        self.withdrawn
            .lock()
            .unwrap()
            .push((job_id.to_string(), run, segment));
        Ok(())
    }

    async fn file_arriving(
        &self,
        _worker_id: &str,
        job_id: &str,
        run: u32,
        index: u32,
        bytes: u64,
    ) {
        self.arriving
            .lock()
            .unwrap()
            .push((job_id.to_string(), run, index, bytes));
    }

    async fn pass_ended(
        &self,
        _worker_id: &str,
        _job_id: &str,
        _run: u32,
        end: TranscodePassEnd,
    ) -> AppResult<TranscodeRunAnswer> {
        self.ends.lock().unwrap().push(end);
        Ok(self
            .answer
            .lock()
            .unwrap()
            .take()
            .unwrap_or(TranscodeRunAnswer::Nothing))
    }

    async fn stopped_pass_ended(
        &self,
        worker_id: &str,
        job_id: &str,
        run: u32,
        found: Option<FoundFields>,
    ) -> AppResult<()> {
        self.stopped_ended.lock().unwrap().push((
            worker_id.to_string(),
            job_id.to_string(),
            run,
            found,
        ));
        Ok(())
    }

    async fn source_changed(&self, _worker_id: &str, job_id: &str, found: Option<u64>) {
        self.changed
            .lock()
            .unwrap()
            .push((job_id.to_string(), found));
    }

    async fn scratch_room(&self, _job_id: &str) -> bool {
        let gate = self.room_gate.lock().unwrap().clone();
        if let Some(gate) = gate {
            gate.asked.add_permits(1);
            gate.let_go.acquire().await.unwrap().forget();
        }
        !self.no_room.load(Ordering::Relaxed)
    }

    async fn optical_read_ended(
        &self,
        _worker_id: &str,
        job_id: &str,
        run: u32,
        _end: TranscodePassEnd,
        reason: Option<scryer_application::optical::refusal::PassReason>,
        report: scryer_application::optical::OpticalReadReport,
        kept: Option<OpticalReadKept>,
    ) -> AppResult<TranscodeRunAnswer> {
        self.read_reports.lock().unwrap().push(report);
        self.kept.lock().unwrap().extend(kept);
        self.reads.lock().unwrap().push((
            job_id.to_string(),
            run,
            reason.map(scryer_application::optical::refusal::PassReason::code),
        ));
        Ok(TranscodeRunAnswer::Nothing)
    }
}

/// A fixed pseudo-random pattern.
fn pattern(len: usize) -> Vec<u8> {
    let mut seed = 0x9e37_79b9_7f4a_7c15u64;
    (0..len)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed as u8
        })
        .collect()
}

struct Fixture {
    folder: Folder,
    source: PathBuf,
    data: Vec<u8>,
    jobs: Arc<LinkJobs>,
    pushes: mpsc::Receiver<Push>,
    sink: Sink,
}

impl Fixture {
    fn new(name: &str, size: usize) -> Self {
        let folder = Folder::new(name);
        let data = pattern(size);
        let source = folder.0.join("Synthetic Source (2001).mkv");
        std::fs::write(&source, &data).unwrap();
        let registry = Arc::new(Registry::default());
        registry.remember(
            "fp-a",
            Known {
                worker_id: WORKER.to_string(),
                name: "synthetic worker".to_string(),
            },
        );
        registry
            .open(1, "fp-a", Closer::default(), Utc::now())
            .unwrap();
        let (sender, pushes) = mpsc::channel(CONTROL_QUEUE);
        registry.set_control(1, sender);
        let jobs = Arc::new(LinkJobs::new(registry, Some(folder.0.join("scratch"))));
        Self {
            folder,
            source,
            data,
            jobs,
            pushes,
            sink: Sink::default(),
        }
    }

    fn grant(&self) -> String {
        match self.jobs.grant(WORKER, JOB, &self.file_source()) {
            Push::Job { handle, .. } => handle,
            other => panic!("not a job push: {other:?}"),
        }
    }

    fn file_source(&self) -> TranscodeSource {
        TranscodeSource::File {
            path: self.source.clone(),
            size: self.data.len() as u64,
        }
    }

    fn source_lease(&self, handle: &str, offset: u64, length: u64) -> SourceLease {
        match self.jobs.leases().authorize(
            WORKER,
            Route::Read {
                handle: handle.to_string(),
                offset,
                length,
            },
        ) {
            Ok(Authorized::Read { source, .. }) => source,
            other => panic!("not a read: {other:?}"),
        }
    }

    fn upload_lease(&self, target: Target) -> UploadLease {
        self.job_upload_lease(JOB, target)
    }

    fn job_upload_lease(&self, job: &str, target: Target) -> UploadLease {
        match self.jobs.leases().authorize(
            WORKER,
            Route::UploadFinish {
                job: job.to_owned(),
                target,
            },
        ) {
            Ok(Authorized::UploadFinish { upload }) => upload,
            other => panic!("not an upload: {other:?}"),
        }
    }

    fn pass_lease(&self, run: u32) -> PassLease {
        match self.jobs.leases().authorize(
            WORKER,
            Route::Report {
                job: JOB.to_string(),
                run,
            },
        ) {
            Ok(Authorized::Report { pass }) => pass,
            other => panic!("not a report: {other:?}"),
        }
    }

    async fn upload(&self, target: Target, bytes: &[u8], block: usize) -> UploadLease {
        let upload = self.upload_lease(target);
        for (index, chunk) in bytes.chunks(block).enumerate() {
            let data = Bytes::copy_from_slice(chunk);
            let crc = crc64(&data);
            self.jobs
                .upload_block(
                    &self.sink,
                    WORKER,
                    &upload,
                    (index * block) as u64,
                    data,
                    Some(crc),
                )
                .await
                .map_err(|refusal| refusal.error)
                .unwrap();
        }
        upload
    }

    fn job_folder(&self) -> PathBuf {
        self.folder.0.join("scratch").join(JOB)
    }
}

fn report(end: PassEnd) -> PassReport {
    PassReport {
        title: None,
        phases: Vec::new(),
        menu_clips: None,
        menu_pages: None,
        reader: None,
        tried: Vec::new(),
        unreadable: Vec::new(),
        end,
        evidence: None,
        last_status: Default::default(),
        detail: "synthetic detail".to_string(),
        exit_code: Some(0),
        wall_ms: 1,
        peak_scratch_bytes: 0,
        cache: CacheFacts::default(),
        problems: Vec::new(),
        guard: None,
        guard_filter: None,
        guard_stream: None,
        source: None,
        attachments: None,
        ran: None,
        fault: None,
        hashes_unverified: false,
        carried: None,
        fields: None,
        title_scan: None,
        early_previews: None,
        ranges: vec![],
        menu_text: None,
        titles: Vec::new(),
        read_cause: None,
        navigation_fault: None,
        kept: None,
        accepted: Vec::new(),
    }
}

#[path = "navigation_tests.rs"]
mod navigation_tests;

#[path = "read_tests.rs"]
mod read_tests;

#[path = "resume_tests.rs"]
mod resume_tests;

#[path = "title_tests.rs"]
mod title_tests;

fn copy_pass() -> TranscodePass {
    TranscodePass {
        title: None,
        resume: None,
        opus: Default::default(),
        remux: None,
        source_format: PlannedSourceFormat::Matroska,
        video: None,
        tracks: vec![PlannedTrack::copy(0)],
        attachments: false,
        covers: false,
        stream_ids: Default::default(),
        threads: None,
        audio_arguments: Vec::new(),
        length_us: None,
    }
}

#[tokio::test]
async fn a_source_of_another_size_ends_its_job() {
    let fixture = Fixture::new("grown", 100);
    let handle = fixture.grant();
    std::fs::write(&fixture.source, pattern(150)).unwrap();
    let source = fixture.source_lease(&handle, 0, 100);
    let refused = fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, 0, 100)
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
    assert_eq!(
        *fixture.sink.changed.lock().unwrap(),
        [(JOB.to_string(), Some(150))]
    );
}

#[tokio::test]
async fn a_source_cut_short_after_it_was_opened_ends_its_job() {
    let fixture = Fixture::new("shrunk", 2 * UNIT as usize);
    let handle = fixture.grant();
    let source = fixture.source_lease(&handle, 0, 10);
    fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, 0, 10)
        .await
        .unwrap();
    // The file stays open; it is cut short under it.
    std::fs::OpenOptions::new()
        .write(true)
        .open(&fixture.source)
        .unwrap()
        .set_len(UNIT)
        .unwrap();
    let source = fixture.source_lease(&handle, UNIT, UNIT);
    let refused = fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, UNIT, UNIT)
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
    assert_eq!(
        *fixture.sink.changed.lock().unwrap(),
        [(JOB.to_string(), None)]
    );
}

#[tokio::test]
async fn reads_carry_their_crc_and_the_crcs_of_whole_units_are_kept() {
    let fixture = Fixture::new("read", 3 * UNIT as usize + 100);
    let handle = fixture.grant();

    let source = fixture.source_lease(&handle, 0, 2 * UNIT);
    let (data, crc) = fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, 0, 2 * UNIT)
        .await
        .unwrap();
    assert_eq!(&data[..], &fixture.data[..2 * UNIT as usize]);
    assert_eq!(crc, crc64(&data));

    // A read that does not start on a unit keeps no unit CRC.
    let source = fixture.source_lease(&handle, 2 * UNIT + 1, 10);
    fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, 2 * UNIT + 1, 10)
        .await
        .unwrap();
    // The source's last unit is short; it is kept whole all the same.
    let source = fixture.source_lease(&handle, 3 * UNIT, 100);
    fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, 3 * UNIT, 100)
        .await
        .unwrap();

    let query = br#"{"runs":[[0,4]]}"#;
    let answer: CrcAnswer =
        decode_link_json(&fixture.jobs.crcs(WORKER, &source, query).unwrap()).unwrap();
    let unit = |index: u64| {
        let start = (index * UNIT) as usize;
        let end = (start + UNIT as usize).min(fixture.data.len());
        Some(crc64(&fixture.data[start..end]))
    };
    assert_eq!(
        answer,
        CrcAnswer {
            known: true,
            crcs: vec![unit(0), unit(1), None, unit(3)],
        }
    );
    assert!(
        fixture
            .jobs
            .crcs(WORKER, &source, br#"{"runs":[[0,5]]}"#)
            .is_err(),
        "a query past the source is refused"
    );
}

#[tokio::test]
async fn a_job_granted_again_keeps_its_served_crcs_and_a_fresh_one_knows_none() {
    let fixture = Fixture::new("crcs", UNIT as usize);
    let handle = fixture.grant();
    let source = fixture.source_lease(&handle, 0, UNIT);
    let query = br#"{"runs":[[0,1]]}"#;
    let known = |fixture: &Fixture, source: &SourceLease| {
        decode_link_json::<CrcAnswer>(&fixture.jobs.crcs(WORKER, source, query).unwrap())
            .unwrap()
            .known
    };
    assert!(!known(&fixture, &source));
    fixture
        .jobs
        .read(&fixture.sink, WORKER, &source, 0, UNIT)
        .await
        .unwrap();
    assert_eq!(fixture.grant(), handle);
    let source = fixture.source_lease(&handle, 0, UNIT);
    assert!(known(&fixture, &source));
}

#[tokio::test]
async fn an_upload_is_checked_renamed_into_a_piece_and_recorded() {
    let fixture = Fixture::new("upload", 10);
    fixture.grant();
    assert!(fixture.jobs.leases().allow_run(WORKER, JOB, 1));
    let output = pattern(2500);
    let target = Target::Video { run: 1, index: 0 };
    let upload = fixture.upload(target, &output, 1000).await;
    let finish = UploadFinish {
        blake3: None,
        size: output.len() as u64,
        crc: crc64(&output),
    };
    let keep_from = fixture
        .jobs
        .finish(&fixture.sink, WORKER, &upload, finish)
        .await
        .unwrap();
    assert_eq!(keep_from, 0);

    let piece_path = fixture.job_folder().join("r1-v0.mkv");
    assert_eq!(std::fs::read(&piece_path).unwrap(), output);
    assert!(!fixture.job_folder().join("r1-v0.part").exists());
    let recorded = fixture.sink.pieces.lock().unwrap().clone();
    assert_eq!(
        recorded,
        vec![TranscodePiece {
            run: 1,
            item: None,
            segment: Some(0),
            path: piece_path.to_string_lossy().into_owned(),
            size: output.len() as u64,
            crc: Some(crc64(&output)),
            blake3: None,
        }]
    );

    // A finish sent again, its answer lost, is answered alike.
    let keep_from = fixture
        .jobs
        .finish(&fixture.sink, WORKER, &upload, finish)
        .await
        .unwrap();
    assert_eq!(keep_from, 0);
    assert_eq!(fixture.sink.pieces.lock().unwrap().len(), 2);

    // The piece belongs to the job now: ending the lease keeps it.
    fixture.jobs.end(WORKER, JOB);
    assert!(piece_path.exists());
}

/// A lease that ends while its verified upload is renamed has no piece: the
/// file is deleted again, its neighbours stay, and the job leased anew takes
/// the same upload under the same names.
#[tokio::test]
async fn an_upload_whose_lease_ends_during_its_rename_leaves_no_piece() {
    // The link's lease alone, or all of the job's.
    for whole in [false, true] {
        let fixture = Fixture::new("rename-ended", 10);
        fixture.grant();
        assert!(fixture.jobs.leases().allow_run(WORKER, JOB, 1));
        let output = pattern(2500);
        let target = Target::Video { run: 1, index: 0 };
        let upload = fixture.upload(target, &output, 1000).await;
        let finish = UploadFinish {
            blake3: None,
            size: output.len() as u64,
            crc: crc64(&output),
        };
        let piece = fixture.job_folder().join("r1-v0.mkv");
        let neighbour = fixture.job_folder().join("r1-v1.mkv");
        std::fs::write(&neighbour, b"synthetic neighbour").unwrap();
        let old = fixture.jobs.lock().jobs[JOB].lease.clone();

        // The rename begins, and goes on only once the lease has ended.
        let (began, begins) = std::sync::mpsc::channel();
        let (go_on, goes_on) = std::sync::mpsc::channel::<()>();
        let gate = Mutex::new(Some(goes_on));
        let renamed = piece.clone();
        *old.files.on_work.lock().unwrap() = Some(Arc::new(move |name: &Path| {
            let first = (name == renamed).then(|| gate.lock().unwrap().take());
            if let Some(goes_on) = first.flatten() {
                began.send(()).unwrap();
                let _ = goes_on.recv();
            }
        }));
        let ender = std::thread::spawn({
            let (jobs, runtime) = (fixture.jobs.clone(), tokio::runtime::Handle::current());
            move || {
                let _runtime = runtime.enter();
                begins.recv_timeout(Duration::from_secs(60)).unwrap();
                if whole {
                    jobs.end(WORKER, JOB);
                } else {
                    jobs.leases().end(WORKER, JOB);
                }
                go_on.send(()).unwrap();
            }
        });
        let refused = fixture
            .jobs
            .finish(&fixture.sink, WORKER, &upload, finish)
            .await
            .unwrap_err();
        ender.join().unwrap();
        assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
        assert!(!piece.exists());
        assert_eq!(std::fs::read(&neighbour).unwrap(), b"synthetic neighbour");
        assert!(fixture.sink.pieces.lock().unwrap().is_empty());

        fixture.grant();
        assert!(fixture.jobs.leases().allow_run(WORKER, JOB, 1));
        let upload = fixture.upload(target, &output, 1000).await;
        fixture
            .jobs
            .finish(&fixture.sink, WORKER, &upload, finish)
            .await
            .unwrap();
        if whole {
            // The piece of that name is the newer lease's now.
            old.delete_piece(Some(&fixture.folder.0.join("scratch")), piece.clone());
        }
        assert_eq!(std::fs::read(&piece).unwrap(), output);
    }
}

#[tokio::test]
async fn an_empty_side_stream_finishes_as_an_empty_piece() {
    let fixture = Fixture::new("side", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 2);
    let upload = fixture.upload_lease(Target::Side { run: 2 });
    fixture
        .jobs
        .finish(
            &fixture.sink,
            WORKER,
            &upload,
            UploadFinish {
                blake3: None,
                size: 0,
                crc: crc64(&[]),
            },
        )
        .await
        .unwrap();
    let pieces = fixture.sink.pieces.lock().unwrap().clone();
    assert_eq!(pieces.len(), 1);
    assert_eq!(pieces[0].segment, None);
    assert_eq!(
        std::fs::metadata(fixture.job_folder().join("r2-side.mkv"))
            .unwrap()
            .len(),
        0
    );
}

#[tokio::test]
async fn an_empty_side_stream_that_found_no_room_is_taken_when_its_finish_is_sent_again() {
    let fixture = Fixture::new("side-no-room", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 2);
    let upload = fixture.upload_lease(Target::Side { run: 2 });
    let finish = || {
        fixture.jobs.finish(
            &fixture.sink,
            WORKER,
            &upload,
            UploadFinish {
                blake3: None,
                size: 0,
                crc: crc64(&[]),
            },
        )
    };
    fixture.sink.no_room.store(true, Ordering::Relaxed);
    assert_eq!(finish().await.unwrap_err().kind(), ErrorKind::Busy);
    assert!(!fixture.job_folder().exists());
    fixture.sink.no_room.store(false, Ordering::Relaxed);
    finish().await.unwrap();
    assert_eq!(fixture.sink.pieces.lock().unwrap().len(), 1);
    assert!(fixture.job_folder().join("r2-side.mkv").exists());
}

#[tokio::test]
async fn an_upload_whose_job_ends_while_it_asks_for_room_creates_nothing() {
    let fixture = Fixture::new("room-ended", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let upload = fixture.upload_lease(Target::Video { run: 1, index: 0 });
    let gate = Arc::new(RoomGate {
        asked: Semaphore::new(0),
        let_go: Semaphore::new(0),
    });
    *fixture.sink.room_gate.lock().unwrap() = Some(gate.clone());
    let data = Bytes::from(pattern(100));
    let crc = crc64(&data);

    let (sent, ()) = tokio::join!(
        fixture
            .jobs
            .upload_block(&fixture.sink, WORKER, &upload, 0, data, Some(crc)),
        async {
            gate.asked.acquire().await.unwrap().forget();
            fixture.jobs.end(WORKER, JOB);
            // The same job given again is another lease.
            fixture.grant();
            gate.let_go.add_permits(1);
        }
    );
    assert_eq!(sent.err().unwrap().error.kind(), ErrorKind::LeaseUnknown);
    assert!(!fixture.job_folder().exists());
}

#[tokio::test]
async fn an_upload_whose_job_ends_while_it_waits_for_file_work_creates_nothing() {
    let fixture = Fixture::new("queued-ended", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let upload = fixture.upload_lease(Target::Video { run: 1, index: 0 });
    let data = Bytes::from(pattern(100));
    let crc = crc64(&data);
    let all = fixture
        .jobs
        .io
        .clone()
        .acquire_many_owned(IO_PERMITS as u32)
        .await
        .unwrap();
    let mut sent =
        Box::pin(
            fixture
                .jobs
                .upload_block(&fixture.sink, WORKER, &upload, 0, data, Some(crc)),
        );
    assert!(
        sent.as_mut()
            .poll(&mut std::task::Context::from_waker(std::task::Waker::noop()))
            .is_pending()
    );
    fixture.jobs.end(WORKER, JOB);
    drop(all);
    assert_eq!(
        sent.await.err().unwrap().error.kind(),
        ErrorKind::LeaseUnknown
    );
    assert!(!fixture.job_folder().exists());
}

#[tokio::test]
async fn a_new_upload_waits_while_the_scratch_is_short_of_space() {
    let fixture = Fixture::new("no-room", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let upload = fixture.upload_lease(Target::Video { run: 1, index: 0 });
    let data = Bytes::from(pattern(100));
    fixture.sink.no_room.store(true, Ordering::Relaxed);

    let refused = fixture
        .jobs
        .upload_block(
            &fixture.sink,
            WORKER,
            &upload,
            0,
            data.clone(),
            Some(crc64(&data)),
        )
        .await
        .err()
        .unwrap();
    assert_eq!(refused.error.kind(), ErrorKind::Busy);
    assert!(!fixture.job_folder().join("r1-v0.part").exists());

    // With room again the same block goes in.
    fixture.sink.no_room.store(false, Ordering::Relaxed);
    fixture
        .jobs
        .upload_block(
            &fixture.sink,
            WORKER,
            &upload,
            0,
            data.clone(),
            Some(crc64(&data)),
        )
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
}

#[tokio::test]
async fn a_block_that_fails_its_crc_or_lands_out_of_order_is_refused() {
    let fixture = Fixture::new("blocks", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let upload = fixture.upload_lease(Target::Video { run: 1, index: 0 });
    let data = Bytes::from(pattern(100));

    let refused = fixture
        .jobs
        .upload_block(
            &fixture.sink,
            WORKER,
            &upload,
            0,
            data.clone(),
            Some(crc64(&data) ^ 1),
        )
        .await
        .err()
        .unwrap();
    assert_eq!(refused.error.kind(), ErrorKind::UploadMismatch);
    // The refused block gave its range back: the same block goes in now.
    fixture
        .jobs
        .upload_block(
            &fixture.sink,
            WORKER,
            &upload,
            0,
            data.clone(),
            Some(crc64(&data)),
        )
        .await
        .map_err(|refusal| refusal.error)
        .unwrap();
    // Below the bytes held in order: refused with how many are held.
    let again = fixture
        .jobs
        .upload_block(
            &fixture.sink,
            WORKER,
            &upload,
            0,
            data.clone(),
            Some(crc64(&data)),
        )
        .await
        .err()
        .unwrap();
    assert_eq!(again.error.kind(), ErrorKind::UploadOffset);
    assert_eq!(again.received, Some(100));
}

#[tokio::test]
async fn a_bad_finish_is_refused_and_ending_the_job_deletes_only_its_upload_files() {
    let fixture = Fixture::new("bad-finish", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let output = pattern(300);
    let upload = fixture
        .upload(Target::Video { run: 1, index: 0 }, &output, 100)
        .await;
    let unrelated = fixture.job_folder().join("unrelated.mkv");
    std::fs::write(&unrelated, b"not the job's").unwrap();

    let refused = fixture
        .jobs
        .finish(
            &fixture.sink,
            WORKER,
            &upload,
            UploadFinish {
                blake3: None,
                size: output.len() as u64,
                crc: crc64(&output) ^ 1,
            },
        )
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::UploadMismatch);
    let part = fixture.job_folder().join("r1-v0.part");
    assert!(part.exists());
    assert!(!fixture.job_folder().join("r1-v0.mkv").exists());
    assert!(fixture.sink.pieces.lock().unwrap().is_empty());

    fixture.jobs.end(WORKER, JOB);
    // The deletion runs off the runtime; wait for it by the file itself.
    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        while part.exists() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the upload file is deleted");
    assert!(unrelated.exists(), "a file the job did not create is kept");
    assert!(fixture.source.exists());
}

#[tokio::test]
async fn a_piece_the_job_no_longer_wants_is_deleted_and_refused() {
    let fixture = Fixture::new("unwanted", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    fixture.sink.refuse_pieces.store(true, Ordering::Relaxed);
    let output = pattern(50);
    let upload = fixture
        .upload(Target::Video { run: 1, index: 0 }, &output, 50)
        .await;
    let refused = fixture
        .jobs
        .finish(
            &fixture.sink,
            WORKER,
            &upload,
            UploadFinish {
                blake3: None,
                size: 50,
                crc: crc64(&output),
            },
        )
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
    let piece = fixture.job_folder().join("r1-v0.mkv");
    tokio::time::timeout(std::time::Duration::from_secs(30), async {
        while piece.exists() {
            tokio::task::yield_now().await;
        }
    })
    .await
    .expect("the unwanted piece is deleted");
}

/// A worker that stopped a run on its own, with the lease still its own, has
/// that run settled by its next status. A run that ended any other way, or
/// whose report the queue answered, is not.
#[tokio::test]
async fn a_run_its_worker_cancelled_is_settled_by_the_next_status() {
    let fixture = Fixture::new("cancelled-settle", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let pass = fixture.pass_lease(1);

    fixture
        .jobs
        .report(
            &fixture.sink,
            WORKER,
            &pass,
            report(PassEnd::PassFfmpegFailed),
            StatusAt::default(),
        )
        .await
        .unwrap();
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, StatusAt::default(), |_, _| false),
        None,
        "it failed"
    );

    *fixture.sink.answer.lock().unwrap() = Some(TranscodeRunAnswer::Continue {
        job_id: JOB.to_string(),
        run: 1,
        title_build: false,
    });
    fixture
        .jobs
        .report(
            &fixture.sink,
            WORKER,
            &pass,
            report(PassEnd::PassCancelled),
            StatusAt::default(),
        )
        .await
        .unwrap();
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, StatusAt::default(), |_, _| false),
        None,
        "the queue answered"
    );

    fixture
        .jobs
        .report(
            &fixture.sink,
            WORKER,
            &pass,
            report(PassEnd::PassCancelled),
            StatusAt::default(),
        )
        .await
        .unwrap();
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, StatusAt::default(), |_, _| false),
        Some(HashMap::from([(JOB.to_string(), 1)]))
    );
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, StatusAt::default(), |_, _| false),
        None,
        "settled once"
    );
}

/// A cancelled run is settled by a status its worker gathered after it let the
/// run go. One gathered before may still show the run, or be from before it,
/// and one that shows it since then shows the last of its work.
#[tokio::test]
async fn a_cancelled_run_waits_for_a_status_later_than_the_last_its_report_names() {
    let fixture = Fixture::new("cancelled-crossed", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);
    let at = |seq| fixture.jobs.registry.status_at(1, StatusSeq(seq));
    fixture
        .jobs
        .report(
            &fixture.sink,
            WORKER,
            &fixture.pass_lease(1),
            report(PassEnd::PassCancelled),
            at(4),
        )
        .await
        .unwrap();
    let shown = |job: &str, run| job == JOB && run == 1;
    assert_eq!(
        fixture.jobs.take_settle(WORKER, at(3), |_, _| false),
        None,
        "it is from before the run"
    );
    assert_eq!(fixture.jobs.take_settle(WORKER, at(4), shown), None);
    assert_eq!(
        fixture.jobs.take_settle(WORKER, at(5), shown),
        None,
        "its work lingers"
    );
    assert_eq!(
        fixture.jobs.take_settle(WORKER, at(6), |_, _| false),
        Some(HashMap::from([(JOB.to_string(), 1)]))
    );
}

/// What a report names holds only for its own run and its own worker process:
/// the job's next run is settled by the next status, and so is the run once
/// the worker restarted, whose numbers start again on a new connection.
#[tokio::test]
async fn what_a_report_names_holds_for_its_run_and_its_worker_process_only() {
    let fixture = Fixture::new("cancelled-again", 10);
    let registry = &fixture.jobs.registry;
    let cancelled = async || {
        fixture.grant();
        fixture.jobs.leases().allow_run(WORKER, JOB, 1);
        fixture
            .jobs
            .report(
                &fixture.sink,
                WORKER,
                &fixture.pass_lease(1),
                report(PassEnd::PassCancelled),
                registry.status_at(1, StatusSeq(400)),
            )
            .await
            .unwrap();
    };
    cancelled().await;
    fixture.jobs.settle_later(WORKER, [(JOB.to_string(), 2)]);
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, registry.status_at(1, StatusSeq(5)), |_, _| false),
        Some(HashMap::from([(JOB.to_string(), 2)]))
    );

    cancelled().await;
    registry
        .open(2, "fp-a", Closer::default(), Utc::now())
        .unwrap();
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, registry.status_at(2, StatusSeq(1)), |_, _| false),
        Some(HashMap::from([(JOB.to_string(), 1)]))
    );
}

/// The runs a worker holds when its control stream opens are settled by a
/// status sent on that connection, or by one without a number.
#[tokio::test]
async fn a_status_of_an_earlier_connection_does_not_settle_what_the_next_one_opens_with() {
    let fixture = Fixture::new("opened-crossed", 10);
    let registry = &fixture.jobs.registry;
    registry
        .open(2, "fp-a", Closer::default(), Utc::now())
        .unwrap();
    let held = || HashMap::from([(JOB.to_string(), 1)]);
    let open = || {
        let opened = registry.status_at(2, StatusSeq::default());
        fixture.jobs.settle_on_open(WORKER, opened, held());
    };
    let settled = |id, seq| {
        let at = registry.status_at(id, StatusSeq(seq));
        fixture
            .jobs
            .take_settle(WORKER, at, |job, run| job == JOB && run == 1)
    };
    open();
    assert_eq!(settled(1, 9), None);
    assert_eq!(settled(2, 1), Some(held()));
    open();
    assert_eq!(settled(1, 0), Some(held()));
}

#[tokio::test]
async fn a_report_goes_to_the_queue_and_its_answer_is_pushed() {
    let mut fixture = Fixture::new("report", 10);
    fixture.grant();
    fixture.jobs.leases().allow_run(WORKER, JOB, 1);

    *fixture.sink.answer.lock().unwrap() = Some(TranscodeRunAnswer::Start {
        job_id: JOB.to_string(),
        run: 2,
        pass: copy_pass(),
        mapped: None,
        source: fixture.file_source(),
    });
    let pass = fixture.pass_lease(1);
    fixture
        .jobs
        .report(
            &fixture.sink,
            WORKER,
            &pass,
            report(PassEnd::PassFfmpegFailed),
            StatusAt::default(),
        )
        .await
        .unwrap();
    let ends = fixture.sink.ends.lock().unwrap().clone();
    assert_eq!(ends[0].outcome, TranscodePassOutcome::Failed);
    assert_eq!(ends[0].code.code(), "PASS_FFMPEG_FAILED");
    match fixture.pushes.try_recv().unwrap() {
        Push::Pass {
            job,
            run,
            keep_from,
            spec,
            resume: None,
            title: None,
            mapped,
            menu_language: None,
            early_previews: false,
        } => {
            assert_eq!((job.as_str(), run, keep_from), (JOB, 2, Some(0)));
            assert!(spec.video.is_none());
            assert!(mapped.is_none());
        }
        other => panic!("not a pass: {other:?}"),
    }

    // The queue drops the job: the worker is told and the lease ends.
    *fixture.sink.answer.lock().unwrap() = Some(TranscodeRunAnswer::Drop {
        job_id: JOB.to_string(),
    });
    let pass = fixture.pass_lease(2);
    fixture
        .jobs
        .report(
            &fixture.sink,
            WORKER,
            &pass,
            report(PassEnd::PassDone),
            StatusAt::default(),
        )
        .await
        .unwrap();
    assert_eq!(
        fixture.pushes.try_recv().unwrap(),
        Push::Cancel {
            job: JOB.to_string()
        }
    );
    assert!(fixture.jobs.leased_jobs(WORKER).is_empty());
    assert!(
        fixture
            .jobs
            .leases()
            .authorize(
                WORKER,
                Route::Report {
                    job: JOB.to_string(),
                    run: 2
                }
            )
            .is_err()
    );
}

#[tokio::test]
async fn starting_a_job_pushes_the_job_then_its_pass() {
    let mut fixture = Fixture::new("start", 4096);
    let start = TranscodeStart {
        job_id: JOB.to_string(),
        run: 1,
        source: fixture.file_source(),
        pass: copy_pass(),
        mapped: None,
    };
    assert!(fixture.jobs.start(WORKER, &start));
    assert!(matches!(
        fixture.pushes.try_recv().unwrap(),
        Push::Job { job, size: 4096, .. } if job == JOB
    ));
    assert!(matches!(
        fixture.pushes.try_recv().unwrap(),
        Push::Pass { job, run: 1, keep_from: Some(0), .. } if job == JOB
    ));
    assert!(fixture.jobs.leases().allow_run(WORKER, JOB, 1));

    // Without a scratch folder no job is given.
    let registry = Arc::new(Registry::default());
    assert!(!LinkJobs::new(registry, None).start(WORKER, &start));
}

/// A worker whose control stream just opened is settled at its first
/// status. A job given before that status arrives is newer than it: the
/// status does not settle the run again.
#[tokio::test]
async fn a_job_given_before_the_first_status_is_not_settled_by_it() {
    let fixture = Fixture::new("start-settle", 4096);
    let start = TranscodeStart {
        job_id: JOB.to_string(),
        run: 1,
        source: fixture.file_source(),
        pass: copy_pass(),
        mapped: None,
    };
    fixture.jobs.settle_later(WORKER, [(JOB.to_string(), 1)]);
    assert!(fixture.jobs.start(WORKER, &start));
    let expected = fixture
        .jobs
        .take_settle(WORKER, StatusAt::default(), |_, _| false)
        .unwrap_or_default();
    assert!(!expected.contains_key(JOB));
}

/// The queue gives a job while a worker's control stream reads what the
/// worker holds: the job's lease stands and its pushes wait on the new
/// stream, while a lease from before the read that the worker no longer
/// keeps ends and both retained partial uploads resume.
#[tokio::test]
async fn a_job_given_while_a_control_stream_opens_is_kept_and_sent() {
    let fixture = Fixture::new("opening", 4096);
    let stale = "job-stale";
    let kept = "job-kept";
    let second = "job-second";
    fixture.jobs.grant(WORKER, stale, &fixture.file_source());
    for id in [kept, second] {
        fixture.jobs.grant(WORKER, id, &fixture.file_source());
        assert!(fixture.jobs.leases().allow_run(WORKER, id, 1));
        let lease = fixture.job_upload_lease(id, Target::Video { run: 1, index: 0 });
        let data = Bytes::copy_from_slice(id.as_bytes());
        let crc = crc64(&data);
        fixture
            .jobs
            .upload_block(&fixture.sink, WORKER, &lease, 0, data, Some(crc))
            .await
            .map_err(|e| e.error)
            .unwrap();
    }
    let start = TranscodeStart {
        job_id: JOB.to_string(),
        run: 1,
        source: fixture.file_source(),
        pass: copy_pass(),
        mapped: None,
    };
    let (held, pending, mut pushes) = fixture
        .jobs
        .open_control(
            1,
            WORKER,
            async {
                // The dispatch lands after pushes are taken and before the
                // worker's job is answered.
                assert!(fixture.jobs.start(WORKER, &start));
                Ok::<_, ()>(vec![kept.to_string(), second.to_string()])
            },
            |job| job.as_str(),
        )
        .await
        .unwrap();
    assert_eq!(held, [kept, second]);

    let mut leased = fixture.jobs.leased_jobs(WORKER);
    leased.sort();
    assert_eq!(leased, [JOB, kept, second]);
    let expected = held.into_iter().map(|id| (id, 1)).collect();
    let mut status = vec![
        (JOB, None),
        (kept, Some(1)),
        (second, None),
        (stale, Some(2)),
    ];
    fixture
        .jobs
        .filter_settlement(WORKER, &expected, &mut status);
    assert_eq!(status, [(kept, Some(1)), (second, None), (stale, Some(2))]);
    for id in [kept, second] {
        fixture.jobs.grant(WORKER, id, &fixture.file_source());
        assert!(fixture.jobs.leases().allow_run(WORKER, id, 1));
        let lease = fixture.job_upload_lease(id, Target::Video { run: 1, index: 0 });
        let data = Bytes::from_static(b"-tail");
        let crc = crc64(&data);
        fixture
            .jobs
            .upload_block(
                &fixture.sink,
                WORKER,
                &lease,
                id.len() as u64,
                data,
                Some(crc),
            )
            .await
            .map_err(|e| e.error)
            .unwrap();
        let part = fixture.folder.0.join("scratch").join(id).join("r1-v0.part");
        assert_eq!(
            tokio::fs::read(part).await.unwrap(),
            format!("{id}-tail").as_bytes()
        );
    }
    // The job and its pass wait, in order, to be sent after the opening.
    assert_eq!(pending.len(), 2, "{pending:?}");
    assert!(matches!(&pending[0], Push::Job { job, .. } if job == JOB));
    assert!(matches!(&pending[1], Push::Pass { job, run: 1, .. } if job == JOB));
    assert!(pushes.try_recv().is_err());
    // Pushes made from here on reach the new stream.
    fixture.jobs.stop(WORKER, kept);
    assert!(matches!(
        pushes.try_recv().unwrap(),
        Push::Cancel { job } if job == kept
    ));
}

/// ffmpeg failing after naming a fault the job knows ends the pass with
/// the job's reason; an unknown fault, or one on another end, leaves the
/// worker's end code.
#[test]
fn a_named_ffmpeg_fault_becomes_the_jobs_reason() {
    let with_fault = |end, fault: &str| {
        let mut report = report(end);
        report.fault = Some(fault.to_string());
        pass_end(report)
    };
    let known = scryer_transcode_command::faults::DOLBY_VISION_NEEDS_MASTERING_DISPLAY;
    let end = with_fault(PassEnd::PassFfmpegFailed, known);
    assert_eq!(end.outcome, TranscodePassOutcome::Failed);
    assert_eq!(
        end.code.code(),
        refusal::JobReason::DolbyVisionNeedsMasteringDisplay.code()
    );
    // A seek that failed, on any pass, or that landed late twice, on a
    // preview's stills run, each has its own reason.
    let seek_failed = with_fault(
        PassEnd::PassFfmpegFailed,
        scryer_transcode_command::faults::INPUT_SEEK_FAILED,
    );
    assert_eq!(seek_failed.outcome, TranscodePassOutcome::Failed);
    assert_eq!(
        seek_failed.code.code(),
        refusal::JobReason::InputSeekFailed.code()
    );
    let landed_late = with_fault(
        PassEnd::PassFfmpegFailed,
        scryer_transcode_command::faults::INPUT_SEEK_LANDED_LATE,
    );
    assert_eq!(landed_late.outcome, TranscodePassOutcome::Failed);
    assert_eq!(
        landed_late.code.code(),
        refusal::JobReason::InputSeekLandedLate.code()
    );
    // Every fault the worker names has a reason here.
    for fault in scryer_transcode_command::faults::ALL {
        assert!(refusal::for_ffmpeg_fault(fault).is_some(), "{fault}");
    }
    assert_eq!(
        with_fault(PassEnd::PassFfmpegFailed, "FFMPEG_NEWER_FAULT")
            .code
            .code(),
        "PASS_FFMPEG_FAILED"
    );
    assert_eq!(
        with_fault(PassEnd::PassStalled, known).code.code(),
        "PASS_STALLED"
    );
}

#[test]
fn pass_ends_map_to_what_the_queue_does() {
    let outcome = |end| pass_end(report(end)).outcome;
    assert_eq!(outcome(PassEnd::PassDone), TranscodePassOutcome::Done);
    assert_eq!(outcome(PassEnd::PassRefused), TranscodePassOutcome::Refused);
    assert_eq!(outcome(PassEnd::PassNotHeld), TranscodePassOutcome::NotHeld);
    assert_eq!(
        outcome(PassEnd::PassCancelled),
        TranscodePassOutcome::Cancelled
    );
    let told_apart = [
        PassEnd::PassDone,
        PassEnd::PassRefused,
        PassEnd::PassNotHeld,
        PassEnd::PassCancelled,
        PassEnd::PassKeptGone,
        PassEnd::PassKeptDamaged,
        PassEnd::PassTitleChanged,
        PassEnd::PassTitleNoRoom,
        PassEnd::PassTitleJoinFailed,
        PassEnd::PassAudioPhase,
    ];
    for (end, expected) in [
        (
            PassEnd::PassTitleChanged,
            TranscodePassOutcome::TitleChanged,
        ),
        (PassEnd::PassTitleNoRoom, TranscodePassOutcome::TitleNoRoom),
        (PassEnd::PassAudioPhase, TranscodePassOutcome::AudioPhase),
        (
            PassEnd::PassTitleJoinFailed,
            TranscodePassOutcome::TitleJoinFailed(DiscAppendFault::Other),
        ),
    ] {
        assert_eq!(outcome(end), expected);
    }
    for (end, lost) in [
        (PassEnd::PassKeptGone, CopyLost::Gone),
        (PassEnd::PassKeptDamaged, CopyLost::Damaged),
    ] {
        assert_eq!(outcome(end), TranscodePassOutcome::CopyLost(lost));
    }
    let failed: Vec<PassEnd> = PassEnd::ALL
        .iter()
        .copied()
        .filter(|end| !told_apart.contains(end))
        .collect();
    assert!(failed.contains(&PassEnd::Unknown));
    // A mapped read's failure counts only with the end it explains.
    for end in failed {
        assert_eq!(outcome(end), TranscodePassOutcome::Failed, "{end:?}");
        let mut mapped = report(end);
        mapped.source = Some(scryer_transcode_link::messages::SourceUse {
            mode: SourceMode::Mapped,
            fallback: Some(link_mapped::codes::READ_FAILED.to_string()),
        });
        let expected = if end == PassEnd::PassSourceFailed {
            TranscodePassOutcome::MappedReadFailed
        } else {
            TranscodePassOutcome::Failed
        };
        assert_eq!(pass_end(mapped).outcome, expected, "{end:?}");
    }
}

#[test]
fn a_failed_mapped_read_is_told_apart_and_the_source_is_carried() {
    use scryer_transcode_link::messages::SourceUse;
    let with_source = |end, mode, fallback: Option<&str>| {
        let mut report = report(end);
        report.source = Some(SourceUse {
            mode,
            fallback: fallback.map(str::to_string),
        });
        pass_end(report)
    };
    let end = with_source(
        PassEnd::PassSourceFailed,
        SourceMode::Mapped,
        Some(link_mapped::codes::READ_FAILED),
    );
    assert_eq!(end.outcome, TranscodePassOutcome::MappedReadFailed);
    assert_eq!(
        end.source,
        Some(TranscodeSourceUse {
            mode: TranscodeSourceMode::Mapped,
            fallback: Some(link_mapped::codes::READ_FAILED.to_string()),
        })
    );
    // Any other fallback, or another end, is an ordinary failure.
    let end = with_source(
        PassEnd::PassSourceFailed,
        SourceMode::Link,
        Some(link_mapped::codes::SIZE_DIFFERS),
    );
    assert_eq!(end.outcome, TranscodePassOutcome::Failed);
    let end = with_source(
        PassEnd::PassFfmpegFailed,
        SourceMode::Mapped,
        Some(link_mapped::codes::READ_FAILED),
    );
    assert_eq!(end.outcome, TranscodePassOutcome::Failed);
    // A pass done from the mapped file says so.
    let end = with_source(PassEnd::PassDone, SourceMode::Mapped, None);
    assert_eq!(end.outcome, TranscodePassOutcome::Done);
    assert_eq!(
        end.source.map(|source| source.mode),
        Some(TranscodeSourceMode::Mapped)
    );
}

#[tokio::test]
async fn a_mapped_source_rides_on_the_pass() {
    let mut fixture = Fixture::new("mapped", 4096);
    let start = TranscodeStart {
        job_id: JOB.to_string(),
        run: 1,
        source: fixture.file_source(),
        pass: copy_pass(),
        mapped: Some(MappedSource {
            host_path: "/mnt/synthetic/episode.mkv".to_string(),
            size_bytes: 4096,
            sample_bytes: 4096,
            sample_blake3: [7; 32],
        }),
    };
    assert!(fixture.jobs.start(WORKER, &start));
    assert!(matches!(
        fixture.pushes.try_recv().unwrap(),
        Push::Job { .. }
    ));
    match fixture.pushes.try_recv().unwrap() {
        Push::Pass { mapped, .. } => assert_eq!(
            mapped,
            Some(link_mapped::MappedSource {
                path: "/mnt/synthetic/episode.mkv".to_string(),
                size_bytes: 4096,
                sample_bytes: 4096,
                sample_blake3: [7; 32],
            })
        ),
        other => panic!("not a pass: {other:?}"),
    }
}

#[test]
fn source_handles_are_opaque_valid_ids_bound_to_the_source() {
    let path = Path::new("/library/Synthetic Show/episode.mkv");
    let handle = source_handle(JOB, path, 10);
    assert!(scryer_transcode_link::api::valid_id(&handle));
    assert!(!handle.contains("Synthetic"));
    assert_eq!(handle, source_handle(JOB, path, 10));
    assert_ne!(handle, source_handle(JOB, path, 11));
    assert_ne!(handle, source_handle("job-b", path, 10));
}

/// A source of two extents of two files is read as their concatenation: a
/// read across the first extent's end goes on at the second's start, and a
/// file shorter than its extent ends the job as a changed source.
#[tokio::test]
async fn a_source_of_extents_reads_across_an_extent_boundary() {
    let fixture = Fixture::new("extents", 4096);
    let second = fixture.folder.0.join("Synthetic Clip 00002.m2ts");
    let other: Vec<u8> = pattern(3000).iter().map(|byte| byte ^ 0x5a).collect();
    std::fs::write(&second, &other).unwrap();
    let source = TranscodeSource::Extents(vec![
        SourceExtent {
            path: fixture.source.clone(),
            offset: 1000,
            length: 2000,
        },
        SourceExtent {
            path: second.clone(),
            offset: 500,
            length: 1500,
        },
    ]);
    let handle = match fixture.jobs.grant(WORKER, JOB, &source) {
        Push::Job { handle, size, .. } => {
            assert_eq!(size, 3500);
            handle
        }
        other => panic!("not a job push: {other:?}"),
    };
    assert_ne!(handle, source_handle(JOB, &fixture.source, 4096));
    let lease = fixture.source_lease(&handle, 1900, 300);
    let (data, crc) = fixture
        .jobs
        .read(&fixture.sink, WORKER, &lease, 1900, 300)
        .await
        .unwrap();
    let mut expected = fixture.data[2900..3000].to_vec();
    expected.extend_from_slice(&other[500..700]);
    assert_eq!(&data[..], &expected[..]);
    assert_eq!(crc, crc64(&expected));

    // The second file shrinks below its extent's end: the job ends.
    std::fs::write(&second, &other[..1000]).unwrap();
    let fresh = Fixture::new("extents-short", 4096);
    let short = TranscodeSource::Extents(vec![SourceExtent {
        path: second.clone(),
        offset: 500,
        length: 1500,
    }]);
    let handle = match fresh.jobs.grant(WORKER, JOB, &short) {
        Push::Job { handle, .. } => handle,
        other => panic!("not a job push: {other:?}"),
    };
    let lease = fresh.source_lease(&handle, 0, 10);
    assert!(
        fresh
            .jobs
            .read(&fresh.sink, WORKER, &lease, 0, 10)
            .await
            .is_err()
    );
    assert_eq!(
        *fresh.sink.changed.lock().unwrap(),
        vec![(JOB.to_string(), Some(1000))]
    );
}

#[test]
fn upload_files_outside_the_scratch_folder_are_never_deleted() {
    let folder = Folder::new("guard");
    let scratch = folder.0.join("scratch");
    std::fs::create_dir_all(scratch.join(JOB)).unwrap();
    let outside = folder.0.join("Synthetic Library File.mkv");
    let climbing = scratch
        .join(JOB)
        .join("..")
        .join("..")
        .join("Synthetic Library File.mkv");
    let inside = scratch.join(JOB).join("r1-v0.part");
    std::fs::write(&outside, b"keep").unwrap();
    std::fs::write(&inside, b"part").unwrap();
    remove_parts(
        Some(&scratch),
        vec![outside.clone(), climbing, inside.clone()],
    );
    assert!(outside.exists());
    assert!(!inside.exists());
    std::fs::write(&inside, b"part").unwrap();
    remove_parts(None, vec![inside.clone()]);
    assert!(
        inside.exists(),
        "nothing is deleted without a scratch folder"
    );
}

#[test]
fn what_a_worker_ran_is_carried_to_the_queue() {
    use scryer_application::transcoding::workers::FfmpegSource as Source;
    use scryer_transcode_link::checkin::{FfmpegRelease as LinkRelease, FfmpegSource, ForkLevel};
    use scryer_transcode_link::messages::{FfmpegIdentity, Ran};
    let mut done = report(PassEnd::PassDone);
    done.ran = Some(Ran {
        argv: vec!["-i".to_string(), "<source>".to_string()],
        cut: true,
        ffmpeg: FfmpegIdentity {
            version: Some("ffmpeg version n9.1-scryer.4".to_string()),
            release: Some(LinkRelease { major: 9, minor: 1 }),
            fork: Some(ForkLevel(4)),
            source: FfmpegSource::Bundled,
        },
    });
    let ran = pass_end(done).ran.expect("the run is carried");
    assert_eq!(
        ran.arguments,
        vec!["-i".to_string(), "<source>".to_string()]
    );
    assert!(ran.cut);
    assert_eq!(ran.ffmpeg.fork_level, Some(4));
    assert_eq!(ran.ffmpeg.source, Source::Bundled);
    assert_eq!(
        ran.ffmpeg
            .release
            .map(|release| (release.major, release.minor)),
        Some((9, 1))
    );
    assert_eq!(pass_end(report(PassEnd::PassRefused)).ran, None);
}

/// What a worker's field samples found travels with what it ran, as the
/// record's own outcome, one for each class the link carries.
#[test]
fn what_a_workers_field_samples_found_is_carried_with_its_run() {
    use scryer_application::transcoding::record::FieldsOutcome;
    use scryer_transcode_command::field_scan::{FieldClass, FieldScan};
    use scryer_transcode_link::checkin::FfmpegSource;
    use scryer_transcode_link::messages::{FfmpegIdentity, Ran};
    let ran = Ran {
        argv: vec!["-i".to_string()],
        cut: false,
        ffmpeg: FfmpegIdentity {
            version: None,
            release: None,
            fork: None,
            source: FfmpegSource::Bundled,
        },
    };
    let found = |class: Option<FieldClass>| {
        let mut done = report(PassEnd::PassDone);
        done.ran = Some(ran.clone());
        done.fields = class.map(|class| FieldScan {
            class,
            first_frame_us: Some(0),
            spans: Vec::new(),
            film_rate: None,
        });
        pass_end(done).ran.expect("the run is carried").fields
    };
    assert_eq!(found(None), None);
    for (class, outcome) in [
        (FieldClass::Progressive, FieldsOutcome::Progressive),
        (FieldClass::SoftTelecine, FieldsOutcome::SoftTelecine),
        (FieldClass::HardTelecine, FieldsOutcome::HardTelecine),
        (FieldClass::Interlaced, FieldsOutcome::Interlaced),
        (FieldClass::Mixed, FieldsOutcome::Mixed),
        (FieldClass::Unknown, FieldsOutcome::Unknown),
    ] {
        assert_eq!(found(Some(class)), Some(outcome));
    }
}

/// What a pass's samples found reaches the job queue as a named treatment,
/// whether or not the pass then ran, so the job's later passes repeat it;
/// a class this build does not know is not carried.
#[test]
fn what_a_passs_samples_found_is_carried_as_its_treatment() {
    use scryer_application::transcoding::jobs::plan::{FieldTreatment, FoundFields};
    use scryer_application::transcoding::record::FieldsOutcome;
    use scryer_transcode_command::field_scan::{FieldClass, FieldScan};
    let found = |end: PassEnd, class: FieldClass, first_frame_us: Option<u64>| {
        let mut ended = report(end);
        ended.fields = Some(FieldScan {
            class,
            first_frame_us,
            spans: Vec::new(),
            film_rate: None,
        });
        pass_end(ended).fields_found
    };
    assert_eq!(pass_end(report(PassEnd::PassDone)).fields_found, None);
    for end in [PassEnd::PassDone, PassEnd::PassFfmpegFailed] {
        for (class, first_frame_us, carried) in [
            (
                FieldClass::HardTelecine,
                Some(66_733),
                Some((
                    FieldsOutcome::HardTelecine,
                    FieldTreatment::InverseTelecine {
                        first_frame_us: 66_733,
                    },
                )),
            ),
            (
                FieldClass::HardTelecine,
                None,
                Some((FieldsOutcome::HardTelecine, FieldTreatment::Deinterlace)),
            ),
            (
                FieldClass::Interlaced,
                Some(0),
                Some((FieldsOutcome::Interlaced, FieldTreatment::Deinterlace)),
            ),
            (
                FieldClass::Mixed,
                Some(0),
                Some((FieldsOutcome::Mixed, FieldTreatment::Deinterlace)),
            ),
            (
                FieldClass::Progressive,
                Some(0),
                Some((FieldsOutcome::Progressive, FieldTreatment::None)),
            ),
            (
                FieldClass::SoftTelecine,
                Some(0),
                Some((FieldsOutcome::SoftTelecine, FieldTreatment::None)),
            ),
            (FieldClass::Unknown, Some(0), None),
        ] {
            assert_eq!(
                found(end, class, first_frame_us),
                carried.map(|(class, treatment)| FoundFields {
                    class,
                    treatment,
                    film_rate: None,
                }),
                "{end:?} {class:?}"
            );
        }
    }
}

/// Whether a worker gave flagged film its rate is carried with its run and
/// with the treatment later passes repeat; an outcome this build does not
/// know is recorded, but no later pass builds on it.
#[test]
fn whether_film_got_its_rate_is_carried_with_the_run_and_its_treatment() {
    use scryer_application::transcoding::jobs::plan::{FieldTreatment, FoundFields};
    use scryer_application::transcoding::record::{FieldsOutcome, FilmRateKept, FilmRateOutcome};
    use scryer_transcode_command::field_scan::{
        FieldClass, FieldScan, FilmRateOutcome as Said, KeptTimes,
    };
    use scryer_transcode_link::checkin::FfmpegSource;
    use scryer_transcode_link::messages::{FfmpegIdentity, Ran};
    let kept = |why, frame| FilmRateOutcome::Kept { why, frame };
    for (said, outcome, treatment) in [
        (
            Said::Applied,
            FilmRateOutcome::Applied,
            Some(FieldTreatment::FilmRate {
                first_frame_us: 66_733,
            }),
        ),
        (
            Said::Kept {
                why: KeptTimes::OffRate,
                frame: Some(1_003),
            },
            kept(FilmRateKept::OffRate, Some(1_003)),
            Some(FieldTreatment::None),
        ),
        (
            Said::kept(KeptTimes::OutOfTime),
            kept(FilmRateKept::OutOfTime, None),
            Some(FieldTreatment::None),
        ),
        (Said::Unknown, FilmRateOutcome::Unknown, None),
    ] {
        let mut ended = report(PassEnd::PassDone);
        ended.ran = Some(Ran {
            argv: vec!["-i".to_string()],
            cut: false,
            ffmpeg: FfmpegIdentity {
                version: None,
                release: None,
                fork: None,
                source: FfmpegSource::Bundled,
            },
        });
        ended.fields = Some(FieldScan {
            class: FieldClass::SoftTelecine,
            first_frame_us: Some(66_733),
            spans: Vec::new(),
            film_rate: Some(said),
        });
        let end = pass_end(ended);
        assert_eq!(
            end.fields_found,
            treatment.map(|treatment| FoundFields {
                class: FieldsOutcome::SoftTelecine,
                treatment,
                film_rate: Some(outcome),
            }),
            "{said:?}"
        );
        let ran = end.ran.expect("the run is carried");
        assert_eq!(ran.fields, Some(FieldsOutcome::SoftTelecine));
        assert_eq!(ran.film_rate, Some(outcome));
    }
}

/// The worker's report of a pass it was told to stop comes after the job's
/// lease ended: it is refused, but what the pass found of the source is
/// kept, once, and only from the worker that was told and of the run it was
/// told to stop. A report that found nothing is told too: the job may wait
/// for it.
#[tokio::test]
async fn what_a_stopped_pass_found_is_kept_though_its_lease_is_over() {
    use scryer_application::transcoding::record::{FieldsOutcome, FilmRateOutcome};
    use scryer_transcode_command::field_scan::{FieldClass, FieldScan};
    let fixture = Fixture::new("stopped", 10);
    fixture.grant();
    assert!(fixture.jobs.allow(WORKER, JOB, 1, false));
    assert!(
        !fixture.jobs.was_stopped(WORKER, JOB, 1),
        "nothing stopped it"
    );
    fixture.jobs.stop(WORKER, JOB);
    let refused = fixture.jobs.leases().authorize(
        WORKER,
        Route::Report {
            job: JOB.to_string(),
            run: 1,
        },
    );
    assert!(refused.is_err(), "the lease is over");

    let mut cancelled = report(PassEnd::PassCancelled);
    cancelled.fields = Some(FieldScan {
        class: FieldClass::SoftTelecine,
        first_frame_us: Some(66_733),
        spans: Vec::new(),
        film_rate: Some(LinkFilmRate::Applied),
    });
    assert!(!fixture.jobs.was_stopped("worker-b", JOB, 1));
    assert!(!fixture.jobs.was_stopped(WORKER, JOB, 2));
    for (worker, run) in [("worker-b", 1), (WORKER, 2), (WORKER, 1), (WORKER, 1)] {
        fixture
            .jobs
            .stopped_report(&fixture.sink, worker, JOB, run, &cancelled)
            .await;
    }
    assert!(!fixture.jobs.was_stopped(WORKER, JOB, 1), "it has reported");
    let found = FoundFields {
        class: FieldsOutcome::SoftTelecine,
        treatment: FieldTreatment::FilmRate {
            first_frame_us: 66_733,
        },
        film_rate: Some(FilmRateOutcome::Applied),
    };
    let ended = |run, found| (WORKER.to_string(), JOB.to_string(), run, found);
    assert_eq!(
        *fixture.sink.stopped_ended.lock().unwrap(),
        [ended(1, Some(found))]
    );

    // Its next run is stopped before anything was found.
    fixture.grant();
    assert!(fixture.jobs.allow(WORKER, JOB, 2, false));
    fixture.jobs.stop(WORKER, JOB);
    assert!(!fixture.jobs.was_stopped(WORKER, JOB, 1), "the last run");
    let nothing = report(PassEnd::PassCancelled);
    fixture
        .jobs
        .stopped_report(&fixture.sink, WORKER, JOB, 2, &nothing)
        .await;
    assert_eq!(
        fixture.sink.stopped_ended.lock().unwrap().last(),
        Some(&ended(2, None))
    );
}

/// A next run that reads another source, as each play item of a disc job
/// does, gives the worker that source before its pass; the same source
/// again gives only the pass.
#[test]
fn a_run_of_another_source_is_given_the_source_before_its_pass() {
    let mut fixture = Fixture::new("regrant", 10);
    let first = fixture.grant();
    let item = TranscodeSource::Extents(vec![SourceExtent {
        path: fixture.source.clone(),
        offset: 2,
        length: 4,
    }]);
    let start = |source: TranscodeSource, run: u32| TranscodeRunAnswer::Start {
        job_id: JOB.to_string(),
        run,
        pass: copy_pass(),
        mapped: None,
        source,
    };

    fixture.jobs.act(WORKER, start(item.clone(), 2));
    let handle = match fixture.pushes.try_recv().unwrap() {
        Push::Job {
            job, handle, size, ..
        } => {
            assert_eq!((job.as_str(), size), (JOB, 4));
            handle
        }
        other => panic!("not a job push: {other:?}"),
    };
    assert_ne!(handle, first);
    assert!(matches!(
        fixture.pushes.try_recv().unwrap(),
        Push::Pass { run: 2, .. }
    ));

    fixture.jobs.act(WORKER, start(item, 3));
    assert!(matches!(
        fixture.pushes.try_recv().unwrap(),
        Push::Pass { run: 3, .. }
    ));
}

/// A run that cannot go on is stopped, and the next one the queue gives
/// reaches the worker on the same connection, with a lease of its own.
#[test]
fn a_run_after_one_that_could_not_go_on_is_given_with_its_job() {
    let mut fixture = Fixture::new("continue-refused", 10);
    let handle = fixture.grant();
    fixture.jobs.leases().end(WORKER, JOB);
    fixture.jobs.act(
        WORKER,
        TranscodeRunAnswer::Continue {
            title_build: false,
            job_id: JOB.to_string(),
            run: 1,
        },
    );
    assert!(matches!(
        fixture.pushes.try_recv(),
        Ok(Push::Cancel { job }) if job == JOB
    ));
    assert!(fixture.pushes.try_recv().is_err());
    // The worker's next status, which shows no job, settles the run.
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, StatusAt::default(), |_, _| false),
        Some(HashMap::from([(JOB.to_string(), 1)]))
    );

    fixture.jobs.act(
        WORKER,
        TranscodeRunAnswer::Start {
            job_id: JOB.to_string(),
            run: 2,
            pass: copy_pass(),
            mapped: None,
            source: fixture.file_source(),
        },
    );
    assert!(matches!(
        fixture.pushes.try_recv(),
        Ok(Push::Job { job, handle: given, .. }) if job == JOB && given == handle
    ));
    assert!(matches!(
        fixture.pushes.try_recv(),
        Ok(Push::Pass { job, run: 2, .. }) if job == JOB
    ));
    assert_eq!(fixture.jobs.leased_jobs(WORKER), [JOB]);
    fixture.pass_lease(2);
    assert_eq!(
        fixture
            .jobs
            .take_settle(WORKER, StatusAt::default(), |_, _| false),
        None
    );
}

/// The tracks a job's second run copied are checked against what that run
/// was served, as its first run's are.
#[tokio::test]
async fn a_later_runs_copied_tracks_are_checked_against_what_it_was_served() {
    use crate::assemble::MatroskaJoinAssembler;
    use scryer_application::transcoding::jobs::output_check::{
        CopiedTrack, OutputCheck, SourceTiming, TrackCheck,
    };
    use scryer_application::transcoding::jobs::{
        AssemblyCheck, AssemblyRequest, AssemblySide, JoinProgress, TranscodeAssembler,
    };
    use scryer_transcode_link::join::synth::{SynthFile, SynthPacket, SynthTrack, packet_bytes};

    let file = SynthFile {
        scale: 1_000_000,
        tracks: vec![SynthTrack::video(1, 0xA1), SynthTrack::opus(2, 0xB1)],
        ..Default::default()
    };
    let mut packets: Vec<SynthPacket> = (0..100)
        .map(|k| SynthPacket::simple(1, k * 40, k % 25 == 0, packet_bytes(1, k as u64, 64)))
        .collect();
    packets.extend(
        (0..200).map(|k| SynthPacket::simple(2, k * 20, true, packet_bytes(2, k as u64, 32))),
    );
    packets.sort_by_key(|packet| (packet.ts, packet.track));
    let bytes = file.to_bytes(&packets);
    // An audio packet inside the cluster at 2 s, which has one after it.
    let audio = packet_bytes(2, 110, 32);
    let at = bytes
        .windows(audio.len())
        .position(|window| window == &audio[..])
        .expect("the packet");
    let mut changed = bytes.clone();
    changed[at + 10] ^= 0x01;

    for (name, side_bytes, differs) in [
        ("later-run-untouched", &bytes, false),
        ("later-run-changed", &changed, true),
    ] {
        let mut fixture = Fixture::new(name, 10);
        std::fs::write(&fixture.source, &bytes).unwrap();
        fixture.data = bytes.clone();
        // The first run was served the head of the source and failed.
        let handle = fixture.grant();
        let source = fixture.file_source();
        fixture.jobs.leases().allow_run(WORKER, JOB, 1);
        ServedTaps::process().begin(JOB, 1, &source);
        let head = fixture.source_lease(&handle, 0, 100);
        fixture
            .jobs
            .read(&fixture.sink, WORKER, &head, 0, 100)
            .await
            .unwrap();
        *fixture.sink.answer.lock().unwrap() = Some(TranscodeRunAnswer::Start {
            job_id: JOB.to_string(),
            run: 2,
            pass: copy_pass(),
            mapped: None,
            source,
        });
        let pass = fixture.pass_lease(1);
        fixture
            .jobs
            .report(
                &fixture.sink,
                WORKER,
                &pass,
                report(PassEnd::PassFfmpegFailed),
                StatusAt::default(),
            )
            .await
            .unwrap();
        assert!(matches!(
            fixture.pushes.try_recv(),
            Ok(Push::Pass { run: 2, .. })
        ));
        for offset in (0..bytes.len() as u64).step_by(UNIT as usize) {
            let length = UNIT.min(bytes.len() as u64 - offset);
            let lease = fixture.source_lease(&handle, offset, length);
            fixture
                .jobs
                .read(&fixture.sink, WORKER, &lease, offset, length)
                .await
                .unwrap();
        }

        let side = fixture.folder.0.join("r2-side.mkv");
        std::fs::write(&side, side_bytes).unwrap();
        let joined = MatroskaJoinAssembler
            .assemble(
                AssemblyRequest {
                    check: Some(AssemblyCheck {
                        check: OutputCheck {
                            timing: SourceTiming::default(),
                            tracks: vec![0, 1],
                            encoded: None,
                            turn: None,
                        },
                        source: fixture.source.clone(),
                        worker_edges: None,
                        run: 2,
                        copies: [(0, 1), (1, 2)]
                            .map(|(index, source_track)| CopiedTrack {
                                output_index: index,
                                stream: index as u32,
                                source_track,
                            })
                            .to_vec(),
                    }),
                    job_id: JOB.into(),
                    video_segments: vec![],
                    video_turn: None,
                    side: vec![AssemblySide::whole(side, 2)],
                    side_tracks: 2,
                    output: fixture.folder.0.join("r2-joined.mkv"),
                    metadata: None,
                },
                JoinProgress::new(0, 0),
            )
            .await
            .expect("copied");
        let found = joined
            .copy_mismatch
            .map(|mismatch| (mismatch.stream, mismatch.check));
        assert_eq!(
            found,
            differs.then_some((Some(1), TrackCheck::Content)),
            "{name}"
        );
    }
}

#[test]
fn only_a_full_volume_or_quota_makes_an_upload_wait_for_scratch() {
    for kind in [io::ErrorKind::StorageFull, io::ErrorKind::QuotaExceeded] {
        assert!(out_of_space(&io::Error::from(kind)), "{kind:?}");
    }
    for kind in [
        io::ErrorKind::PermissionDenied,
        io::ErrorKind::NotFound,
        io::ErrorKind::Other,
    ] {
        assert!(!out_of_space(&io::Error::from(kind)), "{kind:?}");
    }
}

#[test]
fn an_ended_lease_deletes_nothing_a_later_one_made_for_the_same_run() {
    let fixture = Fixture::new("same-names", 10);
    let folder = fixture.folder.0.join("scratch").join(JOB);
    let scratch = Some(fixture.folder.0.join("scratch"));
    let (part, left, piece) = (
        folder.join("r1-0.part"),
        folder.join("r1-1.part"),
        folder.join("r1-0.piece"),
    );
    let (old, new) = {
        let mut inner = fixture.jobs.lock();
        (inner.lease(JOB, 1), inner.lease(JOB, 2))
    };
    for path in [&part, &left] {
        drop(old.open_part(&folder, path, false).unwrap());
        std::fs::write(path, b"earlier bytes").unwrap();
    }
    old.ended.store(true, Ordering::Release);
    assert_eq!(
        old.open_part(&folder, &part, false).unwrap_err().kind(),
        ErrorKind::LeaseUnknown
    );

    // The job is leased again and starts the same upload before the ended
    // lease's files were deleted. It does not go on in the old file.
    drop(new.open_part(&folder, &part, false).unwrap());
    assert_eq!(std::fs::read(&part).unwrap(), b"");
    std::fs::write(&part, b"later bytes").unwrap();
    old.delete_parts(scratch.as_deref());
    assert_eq!(std::fs::read(&part).unwrap(), b"later bytes");
    assert!(!left.exists());
    new.place(&part, &piece).unwrap();
    old.delete_parts(scratch.as_deref());
    old.delete_piece(scratch.as_deref(), piece.clone());
    assert_eq!(std::fs::read(&piece).unwrap(), b"later bytes");
    new.delete_piece(scratch.as_deref(), piece.clone());
    assert!(!piece.exists());
}

/// While one lease's file is being deleted, uploads of other names are
/// created and renamed; only work on that same name waits or is told busy.
#[test]
fn a_file_being_deleted_keeps_no_other_name_waiting() {
    const BOUND: Duration = Duration::from_secs(60);
    let fixture = Fixture::new("slow-delete", 10);
    let scratch = fixture.folder.0.join("scratch");
    let folder = scratch.join(JOB);
    let (left, part, piece) = (
        folder.join("r1-0.part"),
        folder.join("r1-1.part"),
        folder.join("r1-1.piece"),
    );
    let (old, new) = {
        let mut inner = fixture.jobs.lock();
        (inner.lease(JOB, 1), inner.lease(JOB, 2))
    };
    drop(old.open_part(&folder, &left, false).unwrap());
    std::fs::write(&left, b"earlier bytes").unwrap();
    old.ended.store(true, Ordering::Release);

    let (began, begins) = std::sync::mpsc::channel();
    let (go_on, goes_on) = std::sync::mpsc::channel::<()>();
    let (goes_on, slow) = (Mutex::new(goes_on), left.clone());
    let once = AtomicBool::new(true);
    *new.files.on_work.lock().unwrap() = Some(Arc::new(move |name: &Path| {
        if name == slow && once.swap(false, Ordering::AcqRel) {
            began.send(()).unwrap();
            let _ = goes_on.lock().unwrap().recv();
        }
    }));
    let deleting = std::thread::spawn({
        let scratch = scratch.clone();
        move || old.delete_parts(Some(&scratch))
    });
    begins.recv_timeout(BOUND).expect("the deletion began");

    let (done, others) = std::sync::mpsc::channel();
    std::thread::spawn({
        let (new, folder, left) = (new.clone(), folder.clone(), left.clone());
        let (part, piece) = (part.clone(), piece.clone());
        move || {
            drop(new.open_part(&folder, &part, false).unwrap());
            let same_name = new.place(&part, &left).unwrap_err().kind();
            new.place(&part, &piece).unwrap();
            done.send(same_name).unwrap();
        }
    });
    assert_eq!(
        others.recv_timeout(BOUND).expect("the others went on"),
        ErrorKind::Busy
    );
    assert!(piece.exists() && left.exists());

    // The same name again waits until the earlier file is gone.
    let (opened, opens) = std::sync::mpsc::channel();
    std::thread::spawn({
        let (new, left) = (new.clone(), left.clone());
        move || {
            opened
                .send(new.open_part(&folder, &left, false).map(drop).is_ok())
                .unwrap();
        }
    });
    go_on.send(()).unwrap();
    assert!(opens.recv_timeout(BOUND).expect("it went on"));
    deleting.join().unwrap();
    assert_eq!(std::fs::read(&left).unwrap(), b"");
}

#[test]
fn a_job_with_no_lease_left_keeps_no_table_of_files() {
    let fixture = Fixture::new("file-tables", 10);
    let mut inner = fixture.jobs.lock();
    for job in 0..20 {
        drop(inner.lease(&format!("job-{job}"), 1));
    }
    assert_eq!(inner.files.len(), 1);
}

#[test]
fn a_rename_that_panics_leaves_its_upload_to_be_finished_again() {
    let fixture = Fixture::new("rename-panics", 10);
    fixture.grant();
    let target = Target::Video { run: 1, index: 0 };
    let part = fixture.folder.0.join("scratch").join("r1-0.part");
    let lease = {
        let mut inner = fixture.jobs.lock();
        let served = inner.jobs.get_mut(JOB).unwrap();
        served.taken.insert(
            target,
            Taken {
                piece: TranscodePiece {
                    run: 1,
                    segment: Some(0),
                    item: None,
                    path: String::new(),
                    size: 1,
                    crc: None,
                    blake3: None,
                },
                place: Place::Moving,
            },
        );
        served.lease.clone()
    };
    let placing = || Placing {
        inner: fixture.jobs.inner.clone(),
        job: JOB.to_string(),
        target,
        lease: lease.clone(),
        part: part.clone(),
        end: PlaceEnd::Waits,
    };
    let panicked = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _placing = placing();
        panic!("a test's panic");
    }));
    assert!(panicked.is_err());
    let waits = |part: &Path| {
        matches!(&fixture.jobs.lock().jobs[JOB].taken[&target].place,
            Place::Waiting(at) if at == part)
    };
    assert!(waits(&part));
    let mut placed = placing();
    placed.ended(PlaceEnd::Placed);
    drop(placed);
    assert!(matches!(
        fixture.jobs.lock().jobs[JOB].taken[&target].place,
        Place::Done
    ));
}

#[test]
fn a_job_whose_lease_ends_is_no_longer_counted_for_refusals() {
    let fixture = Fixture::new("refused-count", 10);
    let blocks = fixture.jobs.refusals();
    let target = Target::Video { run: 1, index: 0 };
    let refuse = |job: &str| {
        for _ in 0..3 {
            blocks.block(WORKER, job, target, &busy());
        }
        assert_eq!(blocks.unlogged(WORKER, job), 2);
    };
    let source = fixture.file_source();
    let other_source = TranscodeSource::File {
        path: fixture.source.clone(),
        size: 5,
    };
    type End = (&'static str, Box<dyn Fn(&LinkJobs)>);
    let ends: [End; 3] = [
        ("ended", Box::new(|jobs| jobs.end(WORKER, JOB))),
        ("revoked", Box::new(|jobs| jobs.end_worker(WORKER))),
        (
            "replaced",
            Box::new(move |jobs| {
                jobs.grant(WORKER, JOB, &other_source);
            }),
        ),
    ];
    for (how, end) in ends {
        fixture.jobs.grant(WORKER, JOB, &source);
        refuse(JOB);
        // Given again as it was, the lease goes on, and so does the count.
        fixture.jobs.grant(WORKER, JOB, &source);
        assert_eq!(blocks.unlogged(WORKER, JOB), 2, "{how}");
        end(&fixture.jobs);
        assert_eq!(blocks.unlogged(WORKER, JOB), 0, "{how}");
    }
}
