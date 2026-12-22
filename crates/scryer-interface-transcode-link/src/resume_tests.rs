//! Disc reads received in chunks: synthetic stream files sent by fake drive
//! workers that keep them, run after run, against the store on disk.

use super::read_tests::{
    DRIVE, FINGERPRINT, GENERATION, bounded, digest, optical_inventory, read_start, stream_files,
    worker,
};
use super::*;
use scryer_application::optical::OpticalReaderKind;
use scryer_application::optical::folder::{
    create_import_folder_blocking, import_folder, remove_import_folder_blocking,
};
use scryer_application::transcoding::jobs::OpticalReadKeep;
use scryer_transcode_link::accept::ChunkLease;
use scryer_transcode_link::chunks::{
    CHUNK, ChunkMap, MAX_KEEP_SECS, ReadId, chunk_hash, chunk_span,
};
use scryer_transcode_link::messages::validate_push;
use scryer_transcode_link::read_cause::{ReadCauseKind, UploadFaultKind, UploadStage};

const IMPORT: &str = "11111111-1111-4111-8111-111111111111";
const OTHER: &str = "22222222-2222-4222-8222-222222222222";
const MIB4: usize = CHUNK as usize;

fn kept_by(import: &str, start: OpticalReadStart) -> OpticalReadStart {
    OpticalReadStart {
        keep: Some(OpticalReadKeep {
            import_id: import.to_string(),
            expires_at: Utc::now() + chrono::Duration::days(3),
        }),
        ..start
    }
}

fn map_of(bytes: &[u8]) -> ChunkMap {
    let size = bytes.len() as u64;
    let mut map = ChunkMap::new(size).unwrap();
    for index in 0..map.chunks() {
        map.set(index, chunk_hash(size, index, part(bytes, index)));
    }
    map
}

fn part(bytes: &[u8], chunk: u32) -> &[u8] {
    let (offset, length) = chunk_span(bytes.len() as u64, chunk).unwrap();
    &bytes[offset as usize..(offset + length) as usize]
}

/// Scryer's link with imports in its scratch, and drive workers that keep
/// what they read.
struct Keeping {
    folder: Folder,
    registry: Arc<Registry>,
    jobs: Arc<LinkJobs>,
    sink: Arc<Sink>,
    connections: usize,
}

impl Keeping {
    fn new(name: &str) -> Self {
        let folder = Folder::new(name);
        let scratch = folder.0.join("scratch");
        for import in [IMPORT, OTHER] {
            create_import_folder_blocking(&scratch, import).unwrap();
        }
        let (registry, jobs, sink) = Self::core(&folder);
        Self {
            folder,
            registry,
            jobs,
            sink,
            connections: 0,
        }
    }

    fn core(folder: &Folder) -> (Arc<Registry>, Arc<LinkJobs>, Arc<Sink>) {
        let registry = Arc::new(Registry::default());
        for index in 0..3 {
            registry.remember(
                &format!("fp-{index}"),
                Known {
                    worker_id: worker(index),
                    name: format!("synthetic drive worker {index}"),
                },
            );
        }
        let jobs = Arc::new(LinkJobs::new(
            registry.clone(),
            Some(folder.0.join("scratch")),
        ));
        let sink = Arc::new(Sink::default());
        jobs.set_sink(sink.clone());
        (registry, jobs, sink)
    }

    /// Scryer stopped and started again: only its scratch is left.
    fn restart(&mut self) {
        (self.registry, self.jobs, self.sink) = Self::core(&self.folder);
    }

    /// Worker `index` connects; its connection's id and control stream.
    fn connect(&mut self, index: usize, resumes: bool) -> (ConnectionId, mpsc::Receiver<Push>) {
        self.connections += 1;
        let id = self.connections;
        self.registry
            .open(id, &format!("fp-{index}"), Closer::default(), Utc::now())
            .unwrap();
        let (sender, pushes) = mpsc::channel(CONTROL_QUEUE);
        self.registry.set_control(id, sender);
        self.registry.note_optical(
            id,
            false,
            Some(scryer_transcode_link::checkin::Optical {
                resume_reads: resumes,
                ..optical_inventory()
            }),
        );
        (id, pushes)
    }

    fn scratch(&self) -> PathBuf {
        self.folder.0.join("scratch")
    }

    fn accepted(&self, import: &str, start: &OpticalReadStart, index: u32) -> PathBuf {
        import_folder(&self.scratch(), import)
            .unwrap()
            .join("reads")
            .join(read_id(start).to_string())
            .join(format!("{index}.done"))
    }

    /// Wait until every run given by a task was given.
    async fn given(&self) {
        let mut giving = std::mem::take(&mut *self.jobs.giving.lock().unwrap());
        bounded(async {
            while let Some(ended) = giving.join_next().await {
                ended.unwrap();
            }
        })
        .await;
    }

    async fn start(&self, worker: &str, start: &OpticalReadStart) {
        assert!(self.jobs.start_optical_read(worker, start));
        self.given().await;
    }

    fn chunk_lease(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
    ) -> Result<ChunkLease, LinkError> {
        let size = start.files[index as usize].length;
        match self.jobs.leases().authorize(
            worker,
            Route::UploadChunk {
                job: start.job_id.clone(),
                target: Target::Disc {
                    run: start.run,
                    index,
                },
                size,
                index: 0,
            },
        )? {
            Authorized::UploadChunk { file, .. } => Ok(file),
            other => panic!("not a chunk: {other:?}"),
        }
    }

    async fn send_chunk(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        bytes: &[u8],
        chunk: u32,
    ) -> Result<(), LinkError> {
        let data = part(bytes, chunk);
        let hash = chunk_hash(bytes.len() as u64, chunk, data).unwrap();
        self.jobs
            .upload_chunk(
                worker,
                &self.chunk_lease(worker, start, index)?,
                chunk,
                hash,
                Bytes::copy_from_slice(data),
            )
            .await
    }

    /// The chunks Scryer lacks of file `index`, as the worker finds them.
    async fn missing(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        bytes: &[u8],
    ) -> Vec<u32> {
        let own = map_of(bytes);
        let window = self
            .jobs
            .held_chunks(
                worker,
                &self.chunk_lease(worker, start, index).unwrap(),
                0,
                own.chunks(),
            )
            .await
            .unwrap();
        let mut held = ChunkMap::new(bytes.len() as u64).unwrap();
        held.take_window(0, own.chunks(), &window).unwrap();
        own.missing_from(&held)
    }

    async fn finish(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        bytes: &[u8],
    ) -> Result<(), LinkError> {
        let upload = self.chunk_lease(worker, start, index)?.upload().clone();
        self.jobs
            .finish_chunks(
                self.sink.as_ref(),
                worker,
                &upload,
                UploadFinish {
                    size: bytes.len() as u64,
                    crc: crc64(bytes),
                    blake3: Some(digest(bytes)),
                },
            )
            .await
    }

    /// Send what Scryer lacks of every file and finish each, as a worker
    /// does; the chunks sent, by file.
    async fn deliver(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        files: &[Vec<u8>],
    ) -> Vec<(u32, u32)> {
        let mut sent = Vec::new();
        for (index, bytes) in (0u32..).zip(files) {
            for chunk in self.missing(worker, start, index, bytes).await {
                self.send_chunk(worker, start, index, bytes, chunk)
                    .await
                    .unwrap();
                sent.push((index, chunk));
            }
            self.finish(worker, start, index, bytes).await.unwrap();
        }
        sent
    }

    async fn end_pass(&self, worker: &str, start: &OpticalReadStart, report: PassReport) {
        let pass = match self.jobs.leases().authorize(
            worker,
            Route::Report {
                job: start.job_id.clone(),
                run: start.run,
            },
        ) {
            Ok(Authorized::Report { pass }) => pass,
            other => panic!("not a report: {other:?}"),
        };
        self.jobs
            .report(self.sink.as_ref(), worker, &pass, report)
            .await
            .unwrap();
    }

    fn recorded(&self) -> Vec<TranscodePiece> {
        self.sink.pieces.lock().unwrap().clone()
    }
}

fn read_id(start: &OpticalReadStart) -> ReadId {
    ReadId::of(&start.fingerprint, &convert::disc_read_spec(start)).unwrap()
}

fn released(pushes: &mut mpsc::Receiver<Push>) -> Vec<ReadId> {
    let mut all = Vec::new();
    while let Ok(push) = pushes.try_recv() {
        if let Push::ReleaseReads { reads } = push {
            all.extend(reads);
        }
    }
    all
}

/// Take the job and pass of a run that keeps its files.
fn take_resumed(pushes: &mut mpsc::Receiver<Push>, start: &OpticalReadStart) {
    let job = pushes.try_recv().expect("the drive job");
    assert!(validate_push(&job, &[]).is_ok());
    assert!(
        matches!(&job, Push::Job { job, drive: Some(drive), .. }
            if *job == start.job_id && drive.drive == DRIVE && drive.generation == GENERATION
                && drive.fingerprint == Some(FINGERPRINT)),
        "{job:?}"
    );
    let pass = pushes.try_recv().expect("the read's pass");
    assert!(validate_push(&pass, &[]).is_ok());
    let Push::Pass {
        run,
        resume: Some(resume),
        ..
    } = pass
    else {
        panic!("not a pass that keeps its files: {pass:?}");
    };
    assert_eq!(run, start.run);
    // The import has three days left, less what the test took.
    let days = 3 * 24 * 60 * 60;
    assert!(resume.keep_secs <= days && resume.keep_secs > days - 3600);
    assert!(resume.keep_secs <= MAX_KEEP_SECS);
}

#[tokio::test]
async fn a_run_after_a_failed_pass_is_sent_only_the_missing_chunks() {
    let mut core = Keeping::new("resume-missing");
    let (_, mut first_pushes) = core.connect(0, true);
    let (_, mut second_pushes) = core.connect(1, true);
    let files = stream_files(1, &[100, 2 * MIB4 + 9]);
    let first = kept_by(IMPORT, read_start("read-a", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut first_pushes, &first);
    assert_eq!(core.jobs.held_bytes(&first).await, 0);

    bounded(async {
        core.send_chunk(&worker(0), &first, 0, &files[0], 0)
            .await
            .unwrap();
        core.finish(&worker(0), &first, 0, &files[0]).await.unwrap();
        core.send_chunk(&worker(0), &first, 1, &files[1], 1)
            .await
            .unwrap();
        core.end_pass(&worker(0), &first, report(PassEnd::PassUploadFailed))
            .await;
    })
    .await;
    assert_eq!(core.jobs.held_bytes(&first).await, 100 + CHUNK);
    core.jobs.end(&worker(0), "read-a");

    // The next run is another worker's: what is held is Scryer's.
    let second = OpticalReadStart {
        run: 2,
        ..first.clone()
    };
    core.start(&worker(1), &second).await;
    take_resumed(&mut second_pushes, &second);
    let sent = bounded(core.deliver(&worker(1), &second, &files)).await;
    assert_eq!(sent, [(1, 0), (1, 2)]);
    for (index, bytes) in (0u32..).zip(&files) {
        let path = core.accepted(IMPORT, &second, index);
        assert_eq!(std::fs::read(&path).unwrap(), *bytes);
        assert!(core.recorded().contains(&TranscodePiece {
            run: 2,
            segment: Some(index),
            item: Some(index),
            path: path.to_string_lossy().into_owned(),
            size: bytes.len() as u64,
            crc: None,
        }));
    }
}

#[tokio::test]
async fn a_damaged_chunk_is_the_only_one_sent_again() {
    let mut core = Keeping::new("resume-damaged");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(2, &[2 * MIB4]);
    let start = kept_by(IMPORT, read_start("read-b", 1, &files));
    core.start(&worker(0), &start).await;
    bounded(core.send_chunk(&worker(0), &start, 0, &files[0], 0))
        .await
        .unwrap();
    let mut damaged = part(&files[0], 1).to_vec();
    damaged[77] ^= 1;
    let refused = bounded(core.jobs.upload_chunk(
        &worker(0),
        &core.chunk_lease(&worker(0), &start, 0).unwrap(),
        1,
        map_of(&files[0]).get(1).unwrap(),
        damaged.into(),
    ))
    .await
    .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::ChunkMismatch);
    let early = bounded(core.finish(&worker(0), &start, 0, &files[0]))
        .await
        .unwrap_err();
    assert_eq!(early.kind(), ErrorKind::UploadIncomplete);
    assert!(core.recorded().is_empty());
    assert_eq!(
        bounded(core.deliver(&worker(0), &start, &files)).await,
        [(0, 1)]
    );
    // A finish whose answer was lost is answered alike.
    bounded(core.finish(&worker(0), &start, 0, &files[0]))
        .await
        .unwrap();
}

#[tokio::test]
async fn a_writer_stalled_past_its_lease_cannot_change_an_accepted_file() {
    let mut core = Keeping::new("resume-stalled");
    let (_, _first) = core.connect(0, true);
    let (_, _second) = core.connect(1, true);
    let files = stream_files(3, &[MIB4 + 1]);
    let first = kept_by(IMPORT, read_start("read-c", 1, &files));
    core.start(&worker(0), &first).await;
    let size = files[0].len() as u64;
    let held = crate::chunk_store::HeldRead::of(&core.scratch(), IMPORT, read_id(&first)).unwrap();
    let lease = core.chunk_lease(&worker(0), &first, 0).unwrap();
    let other = vec![0xee; MIB4];
    let hash = chunk_hash(size, 0, &other).unwrap();

    // One chunk was admitted and its writer stalls before it asks for the
    // file; another waits for the file.
    let admitted = core.jobs.leases().admit_chunk(&lease, 1, 1).unwrap();
    let turn = bounded(core.jobs.store.lock(&held, 0, size)).await;
    let old_worker = worker(0);
    let mut stalled =
        std::pin::pin!(
            core.jobs
                .upload_chunk(&old_worker, &lease, 0, hash, other.into())
        );
    // Polled once: it is admitted and waits for the file.
    tokio::select! {
        biased;
        done = &mut stalled => panic!("did not wait for the file: {done:?}"),
        () = std::future::ready(()) => {}
    }
    core.jobs.end(&worker(0), "read-c");
    let second = OpticalReadStart {
        run: 2,
        ..first.clone()
    };
    assert!(core.jobs.start_optical_read(&worker(1), &second));
    drop(turn);
    let (refused, ()) = bounded(async { tokio::join!(stalled, core.given()) }).await;
    assert_eq!(refused.unwrap_err().kind(), ErrorKind::LeaseUnknown);
    bounded(core.deliver(&worker(1), &second, &files)).await;

    let late = bounded(core.jobs.store.lock(&held, 0, size)).await;
    let refused = tokio::task::spawn_blocking(move || {
        late.store(&admitted, 1, chunk_hash(size, 1, b"x").unwrap(), b"x")
    })
    .await
    .unwrap()
    .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
    assert_eq!(
        std::fs::read(core.accepted(IMPORT, &second, 0)).unwrap(),
        files[0]
    );
    assert_eq!(core.jobs.held_bytes(&second).await, size);
}

#[tokio::test]
async fn a_read_goes_on_from_the_disk_after_scryer_restarts() {
    let mut core = Keeping::new("resume-restart");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(4, &[2 * MIB4 + 1, 3]);
    let start = kept_by(IMPORT, read_start("read-d", 1, &files));
    core.start(&worker(0), &start).await;
    for chunk in [0, 2] {
        bounded(core.send_chunk(&worker(0), &start, 0, &files[0], chunk))
            .await
            .unwrap();
    }
    core.restart();
    let (_, mut pushes) = core.connect(0, true);
    core.start(&worker(0), &start).await;
    take_resumed(&mut pushes, &start);
    assert_eq!(
        bounded(core.deliver(&worker(0), &start, &files)).await,
        [(0, 1), (1, 0)]
    );
}

#[tokio::test]
async fn a_read_whose_files_are_all_held_reaches_no_worker() {
    let mut core = Keeping::new("resume-whole");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(5, &[MIB4, 0, 12]);
    let first = kept_by(IMPORT, read_start("read-e", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    // The empty file has no chunk to ask about.
    for index in [0, 2] {
        let bytes = &files[index as usize];
        bounded(core.send_chunk(&worker(0), &first, index, bytes, 0))
            .await
            .unwrap();
    }
    for (index, bytes) in (0u32..).zip(&files) {
        let upload = match core.jobs.leases().authorize(
            &worker(0),
            Route::UploadFinish {
                job: first.job_id.clone(),
                target: Target::Disc { run: 1, index },
            },
        ) {
            Ok(Authorized::FinishChunks { upload }) => upload,
            other => panic!("not a finish of chunks: {other:?}"),
        };
        bounded(core.jobs.finish_chunks(
            core.sink.as_ref(),
            &worker(0),
            &upload,
            UploadFinish {
                size: bytes.len() as u64,
                crc: crc64(bytes),
                blake3: Some(digest(bytes)),
            },
        ))
        .await
        .unwrap();
    }
    core.jobs.end(&worker(0), "read-e");
    core.sink.pieces.lock().unwrap().clear();

    let second = OpticalReadStart {
        run: 2,
        ..first.clone()
    };
    core.start(&worker(0), &second).await;
    assert!(pushes.try_recv().is_err());
    assert_eq!(
        *core.sink.reads.lock().unwrap(),
        [("read-e".to_string(), 2, None)]
    );
    let runs: Vec<_> = core
        .recorded()
        .iter()
        .map(|piece| (piece.run, piece.segment))
        .collect();
    assert_eq!(runs, [(2, Some(0)), (2, Some(1)), (2, Some(2))]);
}

#[tokio::test]
async fn an_import_that_ends_releases_only_its_own_reads() {
    let mut core = Keeping::new("resume-release");
    let (id, mut pushes) = core.connect(0, true);
    let (_, mut old_pushes) = core.connect(2, false);
    let files = stream_files(6, &[50]);
    let own = kept_by(IMPORT, read_start("read-f", 1, &files));
    let beside = OpticalReadStart {
        fingerprint: [9; 32],
        ..kept_by(OTHER, read_start("read-g", 1, &files))
    };
    for start in [&own, &beside] {
        core.start(&worker(0), start).await;
        bounded(core.deliver(&worker(0), start, &files)).await;
    }
    assert_eq!(released(&mut pushes), []);

    bounded(core.jobs.release_import(IMPORT)).await;
    assert_eq!(released(&mut pushes), [read_id(&own)]);
    assert_eq!(released(&mut old_pushes), []);
    assert_eq!(core.jobs.leased_jobs(&worker(0)), ["read-g"]);
    // The release deletes nothing; the import's own cleanup does.
    assert!(core.accepted(IMPORT, &own, 0).exists());
    remove_import_folder_blocking(&core.scratch(), IMPORT).unwrap();
    assert!(!core.accepted(IMPORT, &own, 0).exists());
    assert_eq!(
        std::fs::read(core.accepted(OTHER, &beside, 0)).unwrap(),
        files[0]
    );
    // This connection is told once more, as it was not when it opened.
    bounded(core.jobs.offer_released(id)).await;
    assert_eq!(released(&mut pushes), [read_id(&own)]);
    bounded(core.jobs.offer_released(id)).await;
    assert_eq!(released(&mut pushes), []);

    // A worker that was away hears it when it connects, also after a
    // restart, and one that keeps no reads never does.
    core.restart();
    let (away, mut away_pushes) = core.connect(1, true);
    let (old, mut old_pushes) = core.connect(2, false);
    for id in [away, old] {
        bounded(core.jobs.offer_released(id)).await;
    }
    assert_eq!(released(&mut away_pushes), [read_id(&own)]);
    assert_eq!(released(&mut old_pushes), []);

    // Read again by another import, it is no longer one to drop.
    let again = kept_by(OTHER, read_start("read-h", 1, &files));
    core.start(&worker(1), &again).await;
    take_resumed(&mut away_pushes, &again);
    let (later, mut later_pushes) = core.connect(1, true);
    bounded(core.jobs.offer_released(later)).await;
    assert_eq!(released(&mut later_pushes), []);
}

#[tokio::test]
async fn a_read_another_import_still_has_is_not_released() {
    let mut core = Keeping::new("resume-shared");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(7, &[50]);
    let first = kept_by(IMPORT, read_start("read-i", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    core.jobs.end(&worker(0), "read-i");
    let second = kept_by(OTHER, read_start("read-j", 1, &files));
    core.start(&worker(0), &second).await;
    take_resumed(&mut pushes, &second);
    bounded(core.jobs.release_import(IMPORT)).await;
    assert_eq!(released(&mut pushes), []);
    remove_import_folder_blocking(&core.scratch(), IMPORT).unwrap();
    bounded(core.jobs.release_import(OTHER)).await;
    assert_eq!(released(&mut pushes), [read_id(&second)]);
}

#[tokio::test]
async fn one_lease_at_a_time_holds_a_read() {
    let mut core = Keeping::new("resume-one-lease");
    let (_, mut pushes) = core.connect(0, true);
    let (_, mut beside_pushes) = core.connect(1, true);
    let files = stream_files(8, &[50]);
    let first = kept_by(IMPORT, read_start("read-k", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    // Another import's read of the same disc keeps nothing meanwhile.
    let beside = kept_by(OTHER, read_start("read-l", 1, &files));
    core.start(&worker(1), &beside).await;
    let _job = beside_pushes.try_recv().unwrap();
    assert!(matches!(
        beside_pushes.try_recv(),
        Ok(Push::Pass { resume: None, .. })
    ));
    // The same import's next job takes the read over.
    let next = kept_by(IMPORT, read_start("read-m", 1, &files));
    core.start(&worker(1), &next).await;
    take_resumed(&mut beside_pushes, &next);
    assert!(matches!(
        pushes.try_recv(),
        Ok(Push::Cancel { job }) if job == "read-k"
    ));
    assert_eq!(core.jobs.leased_jobs(&worker(0)), [""; 0]);
}

#[tokio::test]
async fn a_worker_that_keeps_no_reads_sends_blocks_as_before() {
    let mut core = Keeping::new("resume-old-worker");
    let (_, mut pushes) = core.connect(0, false);
    let files = stream_files(9, &[1500]);
    let start = kept_by(IMPORT, read_start("read-n", 1, &files));
    core.start(&worker(0), &start).await;
    let _job = pushes.try_recv().unwrap();
    assert!(matches!(
        pushes.try_recv(),
        Ok(Push::Pass { resume: None, .. })
    ));
    assert!(core.chunk_lease(&worker(0), &start, 0).is_err());
    let upload = match core.jobs.leases().authorize(
        &worker(0),
        Route::UploadFinish {
            job: "read-n".into(),
            target: Target::Disc { run: 1, index: 0 },
        },
    ) {
        Ok(Authorized::UploadFinish { upload }) => upload,
        other => panic!("not a finish of blocks: {other:?}"),
    };
    let data = Bytes::from(files[0].clone());
    let crc = crc64(&data);
    bounded(
        core.jobs
            .upload_block(core.sink.as_ref(), &worker(0), &upload, 0, data, Some(crc)),
    )
    .await
    .map_err(|refusal| refusal.error)
    .unwrap();
    bounded(core.jobs.finish(
        core.sink.as_ref(),
        &worker(0),
        &upload,
        UploadFinish {
            size: 1500,
            crc,
            blake3: Some(digest(&files[0])),
        },
    ))
    .await
    .unwrap();
    let piece = core.scratch().join("read-n").join("r1-d0.disc");
    assert_eq!(std::fs::read(piece).unwrap(), files[0]);
    assert_eq!(core.recorded()[0].crc, Some(crc));
    assert!(
        !import_folder(&core.scratch(), IMPORT)
            .unwrap()
            .join("reads")
            .exists()
    );
}

#[tokio::test]
async fn a_file_its_job_no_longer_wants_stays_the_imports() {
    let mut core = Keeping::new("resume-unwanted");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(10, &[50]);
    let start = kept_by(IMPORT, read_start("read-o", 1, &files));
    core.start(&worker(0), &start).await;
    bounded(core.send_chunk(&worker(0), &start, 0, &files[0], 0))
        .await
        .unwrap();
    core.sink.refuse_pieces.store(true, Ordering::Relaxed);
    let refused = bounded(core.finish(&worker(0), &start, 0, &files[0]))
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
    core.jobs.end(&worker(0), "read-o");
    assert_eq!(
        std::fs::read(core.accepted(IMPORT, &start, 0)).unwrap(),
        files[0]
    );
}

#[tokio::test]
async fn a_status_does_not_settle_a_run_that_is_being_given() {
    let mut core = Keeping::new("resume-settle");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(11, &[50]);
    let start = kept_by(IMPORT, read_start("read-p", 1, &files));
    let held = crate::chunk_store::HeldRead::of(&core.scratch(), IMPORT, read_id(&start)).unwrap();
    let turn = bounded(core.jobs.store.lock_folder(&held)).await;
    assert!(core.jobs.start_optical_read(&worker(0), &start));
    let runs = |job: &str| HashMap::from([(job.to_string(), 1)]);
    core.jobs.settle_later(&worker(0), runs("read-p"));
    core.jobs.settle_later(&worker(0), runs("beside"));
    assert_eq!(core.jobs.take_settle(&worker(0)), Some(runs("beside")));
    assert_eq!(core.jobs.take_settle(&worker(0)), None);
    // Given again meanwhile, it is still given once.
    assert!(core.jobs.start_optical_read(&worker(0), &start));
    drop(turn);
    core.given().await;
    take_resumed(&mut pushes, &start);
    assert!(pushes.try_recv().is_err());
    assert_eq!(core.jobs.take_settle(&worker(0)), Some(HashMap::new()));
}

#[tokio::test]
async fn a_run_its_worker_cannot_be_given_is_settled_by_its_next_status() {
    let mut core = Keeping::new("resume-later");
    let (id, pushes) = core.connect(0, true);
    let files = stream_files(12, &[50]);
    let start = kept_by(IMPORT, read_start("read-q", 1, &files));
    let held = crate::chunk_store::HeldRead::of(&core.scratch(), IMPORT, read_id(&start)).unwrap();
    let turn = bounded(core.jobs.store.lock_folder(&held)).await;
    assert!(core.jobs.start_optical_read(&worker(0), &start));
    drop(pushes);
    core.registry.close(id);
    drop(turn);
    core.given().await;
    assert_eq!(
        core.jobs.take_settle(&worker(0)),
        Some(HashMap::from([("read-q".to_string(), 1)]))
    );
}

#[tokio::test]
async fn a_report_of_kept_files_is_read_with_its_causes() {
    let mut core = Keeping::new("resume-report");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(13, &[50]);
    let start = kept_by(IMPORT, read_start("read-r", 1, &files));
    core.start(&worker(0), &start).await;
    // As the wire has it: the fields a kept read adds, and no `tried`.
    let plain = report(PassEnd::PassUploadFailed).encode().unwrap();
    let added = br#"{"reader":"make_mkv",
        "kept":{"files":3,"damaged":1,"chunks_sent":7,"chunks_held":90},
        "read_cause":{"kind":"READ_KEPT_IN_USE",
            "upload":{"stage":"UPLOAD_ASK","kind":"UPLOAD_SOURCE_DAMAGED"}},"#;
    let whole =
        PassReport::decode(&[&added[..], &plain[1..]].concat()).expect("a report of kept files");
    let cause = whole.read_cause.clone().unwrap();
    assert_eq!(cause.kind, ReadCauseKind::KeptInUse);
    let upload = cause.upload.unwrap();
    assert_eq!(
        (upload.stage, upload.kind),
        (UploadStage::Ask, UploadFaultKind::SourceDamaged)
    );
    core.end_pass(&worker(0), &start, whole).await;
    let read = core.sink.read_reports.lock().unwrap().pop().unwrap();
    assert_eq!(read.reader, Some(OpticalReaderKind::MakeMkv));
    assert!(read.tried.is_empty());
    assert_eq!(
        *core.sink.kept.lock().unwrap(),
        [OpticalReadKept {
            files: 3,
            damaged: 1,
            chunks_sent: 7,
            chunks_held: 90,
        }]
    );
}
