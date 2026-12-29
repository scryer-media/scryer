//! Disc reads received in chunks: synthetic stream files sent by fake drive
//! workers that keep them, run after run, against the store on disk.

use super::read_tests::{
    DRIVE, FINGERPRINT, GENERATION, bounded, digest, optical_inventory, read_start, stream_files,
    worker,
};
use super::*;
use crate::chunk_store::{HeldRead, OnStep, Step};
use scryer_application::optical::folder::{
    create_import_folder_blocking, import_folder, remove_import_folder_blocking,
};
use scryer_application::optical::refusal::PassReason;
use scryer_application::optical::{
    OpticalDiscPlace, OpticalFileDoubt, OpticalHeldCopy, OpticalHeldFile, OpticalReaderKind,
    OpticalUnreadableFile,
};
use scryer_application::transcoding::jobs::{KeptDiscExtent, KeptDiscSource, OpticalReadKeep};
use scryer_transcode_link::accept::ChunkLease;
use scryer_transcode_link::chunks::{
    AcceptedFile, CHUNK, ChunkMap, FileDamage, FileSize, MAX_KEEP_SECS, ReadId, chunk_hash,
    chunk_span,
};
use scryer_transcode_link::messages::Unreadable;
use scryer_transcode_link::messages::validate_push;
use scryer_transcode_link::read_cause::{ReadCauseKind, UploadFaultKind, UploadStage};
use scryer_transcode_link::titles::{TitleOutcome, TitleResult};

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
            &crate::registry::disc_ffmpeg(),
        );
        (id, pushes)
    }

    /// Worker `index` connects and says it can hold a read's files.
    fn connect_holding(&mut self, index: usize) -> mpsc::Receiver<Push> {
        let (id, pushes) = self.connect(index, true);
        self.registry.note_optical(
            id,
            false,
            Some(scryer_transcode_link::checkin::Optical {
                resume_reads: true,
                hold_reads: true,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                ..optical_inventory()
            }),
            &crate::registry::disc_ffmpeg(),
        );
        pushes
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
        let size = FileSize::Known(start.files[index as usize].length);
        self.sized_lease(worker, start, index, size)
    }

    /// The lease of file `index`, of the `size` its worker says it has, or
    /// with its size still to come.
    fn sized_lease(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        size: FileSize,
    ) -> Result<ChunkLease, LinkError> {
        let run = start.run;
        match self.jobs.leases().authorize(
            worker,
            Route::UploadChunk {
                job: start.job_id.clone(),
                target: if start.titles.is_empty() {
                    Target::Disc { run, index }
                } else {
                    Target::Title { run, index }
                },
                size,
                index: 0,
            },
        )? {
            Authorized::UploadChunk { file, .. } => Ok(file),
            other => panic!("not a chunk: {other:?}"),
        }
    }

    /// The lease of file `index` as `bytes`: a disc's file has its listed
    /// length, and a title the one it was read with.
    fn lease_for(
        &self,
        worker: &str,
        start: &OpticalReadStart,
        index: u32,
        bytes: &[u8],
    ) -> Result<ChunkLease, LinkError> {
        if start.titles.is_empty() {
            self.chunk_lease(worker, start, index)
        } else {
            self.sized_lease(worker, start, index, FileSize::Known(bytes.len() as u64))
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
                &self.lease_for(worker, start, index, bytes)?,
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
                &self.lease_for(worker, start, index, bytes).unwrap(),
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
        let upload = self
            .lease_for(worker, start, index, bytes)?
            .upload()
            .clone();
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
        let pass = self.pass_of(worker, start).unwrap();
        self.jobs
            .report(
                self.sink.as_ref(),
                worker,
                &pass,
                report,
                StatusAt::default(),
            )
            .await
            .unwrap();
    }

    fn pass_of(&self, worker: &str, start: &OpticalReadStart) -> Result<PassLease, LinkError> {
        match self.jobs.leases().authorize(
            worker,
            Route::Report {
                job: start.job_id.clone(),
                run: start.run,
            },
        )? {
            Authorized::Report { pass } => Ok(pass),
            other => panic!("not a report: {other:?}"),
        }
    }

    /// End the job's lease and wait until its file work is over.
    async fn end(&self, worker: &str, start: &OpticalReadStart) {
        self.jobs.end(worker, &start.job_id);
        self.rest(start).await;
    }

    /// Have the disk name every chunk the read has.
    async fn rest(&self, start: &OpticalReadStart) {
        let held = self.held(start);
        let store = self.jobs.store.clone();
        bounded(tokio::task::spawn_blocking(move || {
            store.rest_blocking(&held)
        }))
        .await
        .unwrap()
        .unwrap();
    }

    fn held(&self, start: &OpticalReadStart) -> HeldRead {
        let import = &start.keep.as_ref().unwrap().import_id;
        HeldRead::of(&self.scratch(), import, read_id(start)).unwrap()
    }

    /// What the last ended read said was unreadable, and why it ended.
    fn ended(&self) -> (Vec<OpticalUnreadableFile>, Option<&'static str>) {
        let report = self.sink.read_reports.lock().unwrap().last().cloned();
        let end = self.sink.reads.lock().unwrap().last().cloned();
        (report.unwrap().unreadable, end.unwrap().2)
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

/// Take the job and pass of a run that keeps its files. Returns whether the
/// menu's files are asked for ahead of the others.
fn take_resumed(pushes: &mut mpsc::Receiver<Push>, start: &OpticalReadStart) -> bool {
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
    // The menu's files are asked for ahead of the others, in a read of the
    // whole disc: a read of chosen titles has none.
    assert_eq!(resume.menu_first, start.titles.is_empty());
    // Only a title is read before anyone knows how long it is.
    assert_eq!(resume.size_later, !start.titles.is_empty());
    // The import has three days left, less what the test took.
    let days = 3 * 24 * 60 * 60;
    assert!(resume.keep_secs <= days && resume.keep_secs > days - 3600);
    assert!(resume.keep_secs <= MAX_KEEP_SECS);
    resume.menu_first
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
    assert_eq!(core.jobs.held_of(&first).await.bytes, 0);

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
    assert_eq!(core.jobs.held_of(&first).await.bytes, 100 + CHUNK);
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
    // Each run's job is told of the bytes here before its file is whole,
    // with those an earlier run left of it.
    {
        let told = core.sink.arriving.lock().unwrap();
        let first_of = |run| told.iter().find(|told| told.1 == run).cloned();
        assert_eq!(first_of(1), Some(("read-a".into(), 1, 0, 100)));
        assert_eq!(first_of(2), Some(("read-a".into(), 2, 1, 2 * CHUNK)));
    }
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
            blake3: Some(blake3::hash(bytes).to_hex().to_string()),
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
    let turn = bounded(core.jobs.store.lock(&held, 0, FileSize::Known(size))).await;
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

    let mut late = bounded(core.jobs.store.lock(&held, 0, FileSize::Known(size))).await;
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
    assert_eq!(core.jobs.held_of(&second).await.bytes, size);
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
    core.rest(&start).await;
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
    bounded(core.end_pass(&worker(0), &first, report(PassEnd::PassDone))).await;
    core.end(&worker(0), &first).await;
    core.sink.pieces.lock().unwrap().clear();
    core.sink.reads.lock().unwrap().clear();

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

/// A file is told of at once, and then no more often than the bound.
#[test]
fn a_job_is_told_of_its_arriving_files_at_a_bounded_rate() {
    let start = std::time::Instant::now();
    assert!(arriving_due(None, start));
    assert!(!arriving_due(Some(start), start));
    assert!(!arriving_due(Some(start), start + ARRIVING_EVERY / 2));
    assert!(arriving_due(Some(start), start + ARRIVING_EVERY));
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
    assert_eq!(
        *core.sink.arriving.lock().unwrap(),
        [("read-n".to_string(), 1, 0, 1500)]
    );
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
    assert_eq!(
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
        Some(runs("beside"))
    );
    assert_eq!(
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
        None
    );
    // Given again meanwhile, it is still given once.
    assert!(core.jobs.start_optical_read(&worker(0), &start));
    drop(turn);
    core.given().await;
    take_resumed(&mut pushes, &start);
    assert!(pushes.try_recv().is_err());
    assert_eq!(
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
        Some(HashMap::new())
    );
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
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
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
    let cause = whole.read_cause.unwrap();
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

fn next_run(start: &OpticalReadStart) -> OpticalReadStart {
    OpticalReadStart {
        run: start.run + 1,
        ..start.clone()
    }
}

/// The report of a pass that could not read file `index` whole.
fn damaged(end: PassEnd, index: u32, bytes: Option<u64>) -> PassReport {
    PassReport {
        reader: Some(scryer_transcode_command::ReaderKind::MakeMkv),
        unreadable: vec![Unreadable { index, bytes }],
        hashes_unverified: true,
        ..report(end)
    }
}

#[tokio::test]
async fn the_damage_of_a_kept_file_is_in_every_later_report() {
    let mut core = Keeping::new("resume-damage");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(20, &[40, 50]);
    let first = kept_by(IMPORT, read_start("read-s", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    bounded(core.deliver(&worker(0), &first, &files)).await;
    // Its run ends without a report.
    core.end(&worker(0), &first).await;

    // Everything is held, and no one said how well it was read: the worker
    // is asked.
    core.restart();
    let (_, mut pushes) = core.connect(0, true);
    let second = next_run(&first);
    core.start(&worker(0), &second).await;
    take_resumed(&mut pushes, &second);
    assert_eq!(core.recorded().len(), 2);
    let said = damaged(PassEnd::PassDiscUnreadable, 1, Some(2048));
    bounded(core.end_pass(&worker(0), &second, said)).await;
    let told = core.ended();
    assert_eq!(told.0.len(), 1);
    assert!(told.1.is_some());
    let spoken = core.sink.read_reports.lock().unwrap()[0].clone();
    core.end(&worker(0), &second).await;

    // From then on no worker is needed, and the same is said, also after a
    // restart.
    core.restart();
    let (_, mut pushes) = core.connect(0, true);
    let third = next_run(&second);
    core.start(&worker(0), &third).await;
    assert!(pushes.try_recv().is_err());
    assert_eq!(core.ended(), told);
    let again = core.sink.read_reports.lock().unwrap()[0].clone();
    assert_eq!(again.reader, spoken.reader);
    assert_eq!(again.hashes_unverified, spoken.hashes_unverified);
    assert!(again.hashes_unverified);
}

#[tokio::test]
async fn a_run_that_sent_only_some_files_reports_the_damage_of_the_others() {
    let mut core = Keeping::new("resume-damage-part");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(21, &[40, 50]);
    let first = kept_by(IMPORT, read_start("read-t", 1, &files));
    core.start(&worker(0), &first).await;
    bounded(async {
        core.deliver(&worker(0), &first, &files[..1]).await;
        let said = damaged(PassEnd::PassUploadFailed, 0, None);
        core.end_pass(&worker(0), &first, said).await;
    })
    .await;
    let (unreadable, _) = core.ended();
    core.end(&worker(0), &first).await;

    let second = next_run(&first);
    core.start(&worker(0), &second).await;
    assert_eq!(
        bounded(core.deliver(&worker(0), &second, &files)).await,
        [(1, 0)]
    );
    bounded(core.end_pass(&worker(0), &second, report(PassEnd::PassDone))).await;
    let told = core.ended();
    assert_eq!(told.0, unreadable);
    assert_eq!(told.1, Some(PassReason::DiscUnreadable.code()));
}

/// What a worker says of file `index`, read whole as `bytes`.
fn good(index: u32, bytes: &[u8]) -> AcceptedFile {
    AcceptedFile {
        index,
        blake3: digest(bytes),
        reader: scryer_transcode_command::ReaderKind::FreeMkv,
        unreadable: None,
        hashes_unverified: false,
        provisional: false,
        reads_disagree: false,
    }
}

/// The same with 2048 unreadable bytes.
fn bad(index: u32, bytes: &[u8]) -> AcceptedFile {
    AcceptedFile {
        unreadable: Some(FileDamage { bytes: Some(2048) }),
        ..good(index, bytes)
    }
}

/// The report of a pass that failed after these files were accepted.
fn cut_short(accepted: &[AcceptedFile]) -> PassReport {
    PassReport {
        accepted: accepted.to_vec(),
        ..report(PassEnd::PassUploadFailed)
    }
}

#[tokio::test]
async fn a_failed_runs_word_on_its_files_is_the_last_only_when_final_for_all() {
    let files = stream_files(31, &[40, 50]);
    let (first_file, second_file) = (good(0, &files[0]), bad(1, &files[1]));
    let open = AcceptedFile {
        provisional: true,
        ..second_file
    };
    for (name, said, settled) in [
        ("resume-said-final", vec![first_file, second_file], true),
        ("resume-said-open", vec![first_file, open], false),
        ("resume-said-part", vec![second_file], false),
        // Said of other bytes than those accepted.
        (
            "resume-said-other",
            vec![good(0, &files[1]), second_file],
            false,
        ),
    ] {
        let mut core = Keeping::new(name);
        let (_, mut pushes) = core.connect(0, true);
        let first = kept_by(IMPORT, read_start("read-af", 1, &files));
        core.start(&worker(0), &first).await;
        take_resumed(&mut pushes, &first);
        bounded(core.deliver(&worker(0), &first, &files)).await;
        bounded(core.end_pass(&worker(0), &first, cut_short(&said))).await;
        let damage = core.ended().0;
        assert_eq!(damage.len(), 1, "{name}");
        core.end(&worker(0), &first).await;

        core.restart();
        let (_, mut pushes) = core.connect(0, true);
        let second = next_run(&first);
        core.start(&worker(0), &second).await;
        if settled {
            assert!(pushes.try_recv().is_err(), "{name}");
        } else {
            take_resumed(&mut pushes, &second);
            // Its reader has the last word now, and takes no damage back.
            let last = PassReport {
                accepted: vec![good(0, &files[0]), good(1, &files[1])],
                ..report(PassEnd::PassDone)
            };
            bounded(core.end_pass(&worker(0), &second, last)).await;
        }
        let told = core.ended();
        assert_eq!(told.0, damage, "{name}");
        assert_eq!(told.1, Some(PassReason::DiscUnreadable.code()), "{name}");
    }
}

/// The menu's file goes up ahead of a read that then fails. The next attempt
/// has it, is menu-first too and is not sent it again, but the read is not
/// done by it before a reader had its last word on it; what that word is
/// reaches the import.
#[tokio::test]
async fn a_menu_file_of_a_failed_attempt_is_held_and_not_yet_vouched_for() {
    let files = stream_files(36, &[40, 50]);
    let menu = good(0, &files[0]);
    let differs = AcceptedFile {
        unreadable: Some(FileDamage { bytes: None }),
        reads_disagree: true,
        ..menu
    };
    for (name, last_word, reason) in [
        ("resume-menu-same", menu, None),
        (
            "resume-menu-differs",
            differs,
            Some(PassReason::DiscUnreadable.code()),
        ),
    ] {
        let mut core = Keeping::new(name);
        let (_, mut pushes) = core.connect(0, true);
        let first = kept_by(IMPORT, read_start("read-am", 1, &files));
        core.start(&worker(0), &first).await;
        assert!(take_resumed(&mut pushes, &first), "{name}");
        bounded(core.deliver(&worker(0), &first, &files[..1])).await;
        let open = AcceptedFile {
            provisional: true,
            ..menu
        };
        let failed = PassReport {
            end: PassEnd::PassReaderReadError,
            ..cut_short(&[open])
        };
        bounded(core.end_pass(&worker(0), &first, failed)).await;
        assert_eq!(core.ended().1, Some(PassReason::DriveReadError.code()));
        core.end(&worker(0), &first).await;

        core.restart();
        let (_, mut pushes) = core.connect(0, true);
        let second = next_run(&first);
        core.start(&worker(0), &second).await;
        assert!(take_resumed(&mut pushes, &second), "{name}");
        let sent = bounded(core.deliver(&worker(0), &second, &files)).await;
        assert_eq!(sent, [(1, 0)], "{name}");
        // Every file is here now, and one has no last word.
        let silent = PassReport {
            accepted: vec![good(1, &files[1])],
            ..report(PassEnd::PassDone)
        };
        bounded(core.end_pass(&worker(0), &second, silent)).await;
        assert_eq!(core.ended().1, Some(PassReason::UploadFailed.code()));
        core.end(&worker(0), &second).await;

        let third = next_run(&second);
        assert!(core.jobs.settled_read(&third).await.is_none(), "{name}");
        core.start(&worker(0), &third).await;
        assert!(take_resumed(&mut pushes, &third), "{name}");
        let last = PassReport {
            accepted: vec![last_word],
            ..report(PassEnd::PassDone)
        };
        bounded(core.end_pass(&worker(0), &third, last)).await;
        let (unreadable, ended) = core.ended();
        assert_eq!(ended, reason, "{name}");
        let doubted: Vec<_> = unreadable.iter().map(|file| file.doubt).collect();
        assert_eq!(
            doubted,
            vec![OpticalFileDoubt::ReadsDisagree; usize::from(reason.is_some())],
            "{name}"
        );
        core.end(&worker(0), &third).await;
        let settled = core.jobs.settled_read(&next_run(&third)).await;
        assert_eq!(settled.expect("all is said").report.unreadable, unreadable);
    }
}

#[tokio::test]
async fn a_file_two_reads_disagree_on_stays_so_after_a_restart() {
    let files = stream_files(35, &[40, 50]);
    let mut core = Keeping::new("resume-said-disagree");
    let (_, mut pushes) = core.connect(0, true);
    let first = kept_by(IMPORT, read_start("read-ak", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    bounded(core.deliver(&worker(0), &first, &files)).await;
    // MakeMKV's own files say no damage either way: that they differ counts.
    let differs = AcceptedFile {
        reader: scryer_transcode_command::ReaderKind::MakeMkv,
        unreadable: Some(FileDamage { bytes: None }),
        reads_disagree: true,
        ..good(1, &files[1])
    };
    let said = [good(0, &files[0]), differs];
    bounded(core.end_pass(&worker(0), &first, cut_short(&said))).await;
    let told = core.ended().0;
    assert_eq!(told.len(), 1);
    assert_eq!(told[0].doubt, OpticalFileDoubt::ReadsDisagree);
    assert_eq!(told[0].bytes, None);
    core.end(&worker(0), &first).await;

    core.restart();
    let (_, _pushes) = core.connect(0, true);
    let second = next_run(&first);
    let held = core.jobs.held_of(&second).await;
    assert_eq!((held.bytes, held.files), (90, 2));
    core.start(&worker(0), &second).await;
    assert_eq!(core.ended().0, told);
}

#[tokio::test]
async fn a_report_whose_word_on_the_files_cannot_be_kept_is_asked_for_again() {
    let mut core = Keeping::new("resume-said-unkept");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(32, &[40, 50]);
    let start = kept_by(IMPORT, read_start("read-ag", 1, &files));
    core.start(&worker(0), &start).await;
    bounded(core.deliver(&worker(0), &start, &files)).await;
    let folder = core.accepted(IMPORT, &start, 0);
    let folder = folder.parent().unwrap();
    // A folder stands where the record is written.
    let blocked = folder.join("reports.new");
    std::fs::create_dir(&blocked).unwrap();
    let pass = core.pass_of(&worker(0), &start).unwrap();
    let said = cut_short(&[good(0, &files[0]), bad(1, &files[1])]);
    let of = worker(0);
    let send = || {
        bounded(core.jobs.report(
            core.sink.as_ref(),
            &of,
            &pass,
            said.clone(),
            StatusAt::default(),
        ))
    };
    for _ in 0..2 {
        assert_eq!(send().await.unwrap_err().kind(), ErrorKind::Busy);
    }
    assert!(core.sink.reads.lock().unwrap().is_empty());
    std::fs::remove_dir(&blocked).unwrap();
    send().await.unwrap();
    assert_eq!(core.ended().0.len(), 1);
    core.end(&worker(0), &start).await;

    core.restart();
    let (_, mut pushes) = core.connect(0, true);
    core.start(&worker(0), &next_run(&start)).await;
    assert!(pushes.try_recv().is_err());
    assert_eq!(core.ended().0.len(), 1);
}

#[tokio::test]
async fn an_older_workers_report_is_taken_also_when_it_cannot_be_kept() {
    let mut core = Keeping::new("resume-said-older");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(33, &[40]);
    let start = kept_by(IMPORT, read_start("read-ah", 1, &files));
    core.start(&worker(0), &start).await;
    bounded(core.deliver(&worker(0), &start, &files)).await;
    let folder = core.accepted(IMPORT, &start, 0);
    std::fs::create_dir(folder.parent().unwrap().join("reports.new")).unwrap();
    bounded(core.end_pass(&worker(0), &start, report(PassEnd::PassDone))).await;
    assert_eq!(core.ended().1, None);
    core.end(&worker(0), &start).await;
    // Nothing was kept, so the worker is asked.
    core.restart();
    let (_, mut pushes) = core.connect(0, true);
    let second = next_run(&start);
    core.start(&worker(0), &second).await;
    take_resumed(&mut pushes, &second);
}

#[tokio::test]
async fn what_a_cancelled_job_was_not_heard_to_say_the_next_one_says() {
    let mut core = Keeping::new("resume-said-cancelled");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(34, &[40, 50]);
    let first = kept_by(IMPORT, read_start("read-ai", 1, &files));
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    bounded(core.deliver(&worker(0), &first, &files)).await;
    let said = cut_short(&[good(0, &files[0]), bad(1, &files[1])]);
    let pass = core.pass_of(&worker(0), &first).unwrap();
    core.jobs.stop(&worker(0), &first.job_id);
    assert!(matches!(pushes.try_recv(), Ok(Push::Cancel { .. })));
    // The report is refused, on its way already or not.
    let refused = bounded(core.jobs.report(
        core.sink.as_ref(),
        &worker(0),
        &pass,
        said.clone(),
        StatusAt::default(),
    ))
    .await
    .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::LeaseUnknown);
    assert!(core.pass_of(&worker(0), &first).is_err());
    core.rest(&first).await;

    // Everything is held and unknown: the next job's worker is asked, and
    // says it.
    let next = kept_by(IMPORT, read_start("read-aj", 1, &files));
    core.start(&worker(0), &next).await;
    take_resumed(&mut pushes, &next);
    bounded(core.end_pass(&worker(0), &next, said)).await;
    let damage = core.ended().0;
    assert_eq!(damage.len(), 1);
    core.end(&worker(0), &next).await;

    core.start(&worker(0), &next_run(&next)).await;
    assert!(pushes.try_recv().is_err());
    assert_eq!(core.ended().0, damage);
}

/// Let a worker's kept job go on, as an opening control stream does.
async fn go_on(core: &Keeping, worker: &str, start: &OpticalReadStart) {
    core.jobs.grant_drive(worker, start);
    bounded(core.jobs.recall_form(worker, start)).await;
    core.jobs.act(
        worker,
        TranscodeRunAnswer::Continue {
            title_build: false,
            job_id: start.job_id.clone(),
            run: start.run,
        },
    );
}

#[tokio::test]
async fn two_reads_of_a_disc_keep_their_forms_over_a_restart() {
    let mut core = Keeping::new("resume-forms");
    let (_, _chunks) = core.connect(0, true);
    let (_, _blocks) = core.connect(1, true);
    let files = stream_files(22, &[MIB4 + 3]);
    let chunked = kept_by(IMPORT, read_start("read-u", 1, &files));
    let blocked = kept_by(OTHER, read_start("read-v", 1, &files));
    core.start(&worker(0), &chunked).await;
    core.start(&worker(1), &blocked).await;
    assert!(core.chunk_lease(&worker(1), &blocked, 0).is_err());
    bounded(core.send_chunk(&worker(0), &chunked, 0, &files[0], 1))
        .await
        .unwrap();
    core.rest(&chunked).await;

    core.restart();
    let (_, _chunks) = core.connect(0, true);
    let (_, _blocks) = core.connect(1, true);
    // The one that sent blocks comes back first.
    go_on(&core, &worker(1), &blocked).await;
    go_on(&core, &worker(0), &chunked).await;
    assert!(core.chunk_lease(&worker(1), &blocked, 0).is_err());
    assert!(matches!(
        core.jobs.leases().authorize(
            &worker(1),
            Route::UploadFinish {
                job: "read-v".into(),
                target: Target::Disc { run: 1, index: 0 },
            },
        ),
        Ok(Authorized::UploadFinish { .. })
    ));
    assert_eq!(
        bounded(core.deliver(&worker(0), &chunked, &files)).await,
        [(0, 0)]
    );
}

#[tokio::test]
async fn a_run_whose_form_cannot_be_told_is_dropped_and_given_anew() {
    let mut core = Keeping::new("resume-no-form");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(23, &[50]);
    let start = kept_by(IMPORT, read_start("read-w", 1, &files));
    core.start(&worker(0), &start).await;
    take_resumed(&mut pushes, &start);
    core.restart();
    let (_, mut pushes) = core.connect(0, true);
    // What was noted cannot be read.
    let noted = core
        .accepted(IMPORT, &start, 0)
        .parent()
        .unwrap()
        .join("run");
    std::fs::remove_file(&noted).unwrap();
    std::fs::create_dir(&noted).unwrap();
    go_on(&core, &worker(0), &start).await;
    assert!(matches!(
        pushes.try_recv(),
        Ok(Push::Cancel { job }) if job == "read-w"
    ));
    assert_eq!(core.jobs.leased_jobs(&worker(0)), [""; 0]);
    // The worker's next status settles it, and without a lease again.
    let later = Some(HashMap::from([("read-w".to_string(), 1)]));
    assert_eq!(
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
        later
    );
    core.jobs.act(
        &worker(0),
        TranscodeRunAnswer::Continue {
            title_build: false,
            job_id: "read-w".into(),
            run: 1,
        },
    );
    assert_eq!(
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
        later
    );
}

#[tokio::test]
async fn an_accepted_file_sent_with_other_bytes_is_withdrawn() {
    let mut core = Keeping::new("resume-divergent");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(24, &[MIB4 + 5, 30]);
    let first = kept_by(IMPORT, read_start("read-x", 1, &files));
    core.start(&worker(0), &first).await;
    bounded(core.deliver(&worker(0), &first, &files)).await;
    core.end(&worker(0), &first).await;
    let second = next_run(&first);
    core.start(&worker(0), &second).await;
    // The same bytes change nothing.
    bounded(core.send_chunk(&worker(0), &second, 0, &files[0], 1))
        .await
        .unwrap();
    assert!(core.sink.withdrawn.lock().unwrap().is_empty());
    let mut other = files.clone();
    other[0][MIB4] ^= 1;
    bounded(core.send_chunk(&worker(0), &second, 0, &other[0], 1))
        .await
        .unwrap();
    assert_eq!(
        *core.sink.withdrawn.lock().unwrap(),
        [("read-x".to_string(), 2, 0)]
    );
    assert!(!core.accepted(IMPORT, &second, 0).exists());
    // The read does not end well without it.
    bounded(core.end_pass(&worker(0), &second, report(PassEnd::PassDone))).await;
    assert_eq!(core.ended().1, Some(PassReason::UploadFailed.code()));
    core.end(&worker(0), &second).await;

    let third = next_run(&second);
    core.start(&worker(0), &third).await;
    assert!(
        bounded(core.deliver(&worker(0), &third, &other))
            .await
            .is_empty()
    );
    bounded(core.end_pass(&worker(0), &third, report(PassEnd::PassDone))).await;
    assert_eq!(core.ended().1, None);
    assert_eq!(
        std::fs::read(core.accepted(IMPORT, &third, 0)).unwrap(),
        other[0]
    );
}

#[tokio::test]
async fn a_run_taken_over_while_a_chunk_is_written_finds_that_chunk() {
    let mut core = Keeping::new("resume-takeover");
    let (_, _first) = core.connect(0, true);
    let (_, _second) = core.connect(1, true);
    let files = stream_files(25, &[MIB4 + 7]);
    let first = kept_by(IMPORT, read_start("read-y", 1, &files));
    core.start(&worker(0), &first).await;
    // The writer stops once its bytes are on the disk and not yet noted.
    let (reached, at_step) = std::sync::mpsc::channel();
    let (go, gate) = std::sync::mpsc::channel::<()>();
    let gate = Mutex::new(gate);
    let stop: Arc<OnStep> = Arc::new(move |step| {
        if step == Step::Written && reached.send(()).is_ok() {
            // Let go by a message, or by its sender's end.
            let _ = gate.lock().unwrap().recv();
        }
        Ok(())
    });
    *core.jobs.store.on_step.lock().unwrap() = Some(stop);
    let old_worker = worker(0);
    let second = next_run(&first);
    let takeover = async {
        bounded(tokio::task::spawn_blocking(move || at_step.recv()))
            .await
            .unwrap()
            .unwrap();
        core.jobs.end(&worker(0), "read-y");
        assert!(core.jobs.start_optical_read(&worker(1), &second));
        *core.jobs.store.on_step.lock().unwrap() = None;
        drop(go);
        core.given().await;
    };
    let (written, ()) = bounded(async {
        tokio::join!(
            core.send_chunk(&old_worker, &first, 0, &files[0], 0),
            takeover
        )
    })
    .await;
    written.unwrap();
    assert_eq!(
        bounded(core.deliver(&worker(1), &second, &files)).await,
        [(0, 1)]
    );
    assert_eq!(
        std::fs::read(core.accepted(IMPORT, &second, 0)).unwrap(),
        files[0]
    );
}

#[tokio::test]
async fn a_finish_by_a_map_of_another_size_is_incomplete_and_deletes_nothing() {
    let mut core = Keeping::new("resume-old-size");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(26, &[60]);
    let start = kept_by(IMPORT, read_start("read-z", 1, &files));
    core.start(&worker(0), &start).await;
    let accepted = core.accepted(IMPORT, &start, 0);
    let (data, map) = (
        accepted.with_extension("part"),
        accepted.with_extension("map"),
    );
    std::fs::write(&data, &files[0]).unwrap();
    std::fs::write(&map, map_of(&files[0][..59]).encode()).unwrap();
    let refused = bounded(core.finish(&worker(0), &start, 0, &files[0]))
        .await
        .unwrap_err();
    assert_eq!(refused.kind(), ErrorKind::UploadIncomplete);
    assert!(core.recorded().is_empty());
    assert_eq!(std::fs::read(&data).unwrap(), files[0]);
    assert_eq!(
        bounded(core.deliver(&worker(0), &start, &files)).await,
        [(0, 0)]
    );
    assert_eq!(std::fs::read(&accepted).unwrap(), files[0]);
}

#[tokio::test]
async fn a_read_in_use_is_not_offered_whatever_the_list_says() {
    let mut core = Keeping::new("resume-stale-list");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(27, &[50]);
    let over = kept_by(IMPORT, read_start("read-aa", 1, &files));
    core.start(&worker(0), &over).await;
    take_resumed(&mut pushes, &over);
    bounded(core.jobs.release_import(IMPORT)).await;
    assert_eq!(released(&mut pushes), [read_id(&over)]);
    remove_import_folder_blocking(&core.scratch(), IMPORT).unwrap();
    let list = core.scratch().join("optical").join("released-reads");
    let stale = std::fs::read(&list).unwrap();
    let again = kept_by(OTHER, read_start("read-ab", 1, &files));
    core.start(&worker(0), &again).await;

    // Taking it off the list was never written; the import still has it.
    std::fs::write(&list, &stale).unwrap();
    core.restart();
    let (id, mut pushes) = core.connect(0, true);
    bounded(core.jobs.offer_released(id)).await;
    assert_eq!(released(&mut pushes), []);

    // A list that is lost or is none names nothing, and the lease goes on.
    for broken in [Some(&b"no list"[..]), None] {
        core.restart();
        match broken {
            Some(bytes) => std::fs::write(&list, bytes).unwrap(),
            None => std::fs::remove_file(&list).unwrap(),
        }
        let (id, mut pushes) = core.connect(0, true);
        go_on(&core, &worker(0), &again).await;
        bounded(core.jobs.offer_released(id)).await;
        assert_eq!(released(&mut pushes), []);
        assert!(core.chunk_lease(&worker(0), &again, 0).is_ok());
    }
    // Its import over, the same read is released as ever.
    let (_, mut pushes) = core.connect(1, true);
    bounded(core.jobs.release_import(OTHER)).await;
    assert_eq!(released(&mut pushes), [read_id(&again)]);
}

#[cfg(unix)]
#[tokio::test]
async fn nothing_is_released_when_the_other_imports_cannot_be_listed() {
    use std::os::unix::fs::PermissionsExt;
    let mut core = Keeping::new("resume-unlisted");
    let (_, mut pushes) = core.connect(0, true);
    let files = stream_files(28, &[50]);
    let start = kept_by(IMPORT, read_start("read-ac", 1, &files));
    core.start(&worker(0), &start).await;
    take_resumed(&mut pushes, &start);
    let optical = core.scratch().join("optical");
    let mode = |mode| {
        std::fs::set_permissions(&optical, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    // Its folders can be opened by name and not listed.
    mode(0o300);
    let listed = std::fs::read_dir(&optical).is_ok();
    bounded(core.jobs.release_import(IMPORT)).await;
    mode(0o700);
    if listed {
        // An administrator's account lists it all the same.
        return;
    }
    assert_eq!(released(&mut pushes), []);
    bounded(core.jobs.release_import(IMPORT)).await;
    assert_eq!(released(&mut pushes), [read_id(&start)]);
}

#[tokio::test]
async fn a_finish_of_chunks_does_not_wait_for_files_read_back_whole() {
    let mut core = Keeping::new("resume-own-permits");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(29, &[50]);
    let start = kept_by(IMPORT, read_start("read-ad", 1, &files));
    core.start(&worker(0), &start).await;
    let _checks = core
        .jobs
        .checks
        .clone()
        .acquire_many_owned(CHECK_PERMITS as u32)
        .await
        .unwrap();
    bounded(core.deliver(&worker(0), &start, &files)).await;
    assert_eq!(core.recorded().len(), 1);
}

#[tokio::test]
async fn a_run_whose_giving_panics_is_settled_by_its_next_status() {
    let mut core = Keeping::new("resume-panic");
    let (_, _pushes) = core.connect(0, true);
    let files = stream_files(30, &[50]);
    let first = kept_by(IMPORT, read_start("read-ae", 1, &files));
    core.start(&worker(0), &first).await;
    bounded(core.deliver(&worker(0), &first, &files)).await;
    core.end(&worker(0), &first).await;
    core.sink.broken.store(true, Ordering::Relaxed);
    let second = next_run(&first);
    assert!(core.jobs.start_optical_read(&worker(0), &second));
    let mut giving = std::mem::take(&mut *core.jobs.giving.lock().unwrap());
    let ended = bounded(giving.join_next()).await.unwrap();
    assert!(ended.unwrap_err().is_panic());
    assert_eq!(
        core.jobs
            .take_settle(&worker(0), StatusAt::default(), |_, _| false),
        Some(HashMap::from([("read-ae".to_string(), 2)]))
    );
}

/// Run `run` of a read of `count` chosen titles, each of up to four chunks.
fn titles_start(job: &str, run: u32, count: u32) -> OpticalReadStart {
    let most = 4 * CHUNK;
    kept_by(
        IMPORT,
        OpticalReadStart {
            readers: vec![OpticalReaderKind::MakeMkv],
            files: (0..count)
                .map(
                    |index| scryer_application::transcoding::jobs::OpticalReadFile {
                        path: format!("0000{index}"),
                        length: most,
                    },
                )
                .collect(),
            titles: (0..count)
                .map(|number| scryer_transcode_command::TitleRequest {
                    source: scryer_transcode_command::TitleSource::Playlist { number },
                    clips: vec![number],
                    max_bytes: most,
                })
                .collect(),
            ..read_start(job, run, &[])
        },
    )
}

/// Worker `index` connects with a MakeMKV that reads titles.
fn connect_titles(core: &mut Keeping, index: usize) -> mpsc::Receiver<Push> {
    use scryer_transcode_link::checkin::{Optical, Reader, ReaderMissing};
    let (id, pushes) = core.connect(index, true);
    let makemkv = Reader {
        kind: scryer_transcode_command::ReaderKind::MakeMkv,
        version: None,
        ready: true,
        missing: ReaderMissing::None,
        registration: None,
        title_read: true,
        key_unused: false,
    };
    core.registry.note_optical(
        id,
        false,
        Some(Optical {
            resume_reads: true,
            readers: vec![makemkv],
            ..optical_inventory()
        }),
        &crate::registry::disc_ffmpeg(),
    );
    pushes
}

/// The report of a read of titles that ended with `end`, each title with its
/// length when it was sent. MakeMKV vouches for no title it delivers.
fn titles_report(end: PassEnd, titles: &[Option<usize>]) -> PassReport {
    let sent = |size: &Option<usize>| match size {
        Some(_) => TitleOutcome::Done,
        None => TitleOutcome::Skipped,
    };
    PassReport {
        reader: Some(scryer_transcode_command::ReaderKind::MakeMkv),
        titles: (0u32..)
            .zip(titles)
            .map(|(index, size)| TitleResult {
                index,
                outcome: sent(size),
                unmapped: None,
                bytes: size.map(|size| size as u64),
                makemkv_title: None,
                cause: None,
            })
            .collect(),
        unreadable: (0u32..)
            .zip(titles)
            .filter(|(_, size)| size.is_some())
            .map(|(index, _)| Unreadable { index, bytes: None })
            .collect(),
        ..report(end)
    }
}

/// The titles the last ended read says arrived.
fn titles_arrived(core: &Keeping) -> Vec<bool> {
    let reports = core.sink.read_reports.lock().unwrap();
    let last = reports.last().expect("a report");
    last.titles
        .iter()
        .map(|title| title.reason.is_none())
        .collect()
}

/// A read of chosen titles whose upload was cut short goes on, also after
/// Scryer restarted: the title that arrived is not asked for again, of the
/// other only the missing chunks are, and with both held no worker is needed.
#[tokio::test]
async fn a_read_of_chosen_titles_goes_on_from_what_arrived() {
    let mut core = Keeping::new("resume-titles");
    let mut pushes = connect_titles(&mut core, 0);
    let titles = stream_files(21, &[MIB4 + 5, 2 * MIB4 + 1]);
    let first = titles_start("read-titles", 1, 2);
    core.start(&worker(0), &first).await;
    assert!(!take_resumed(&mut pushes, &first), "no menu's files");
    assert_eq!(
        bounded(core.deliver(&worker(0), &first, &titles[..1])).await,
        [(0, 0), (0, 1)]
    );
    bounded(core.send_chunk(&worker(0), &first, 1, &titles[1], 1))
        .await
        .unwrap();
    let cut = titles_report(PassEnd::PassUploadFailed, &[Some(titles[0].len()), None]);
    bounded(core.end_pass(&worker(0), &first, cut)).await;
    assert_eq!(core.ended().1, Some(PassReason::UploadFailed.code()));
    assert_eq!(titles_arrived(&core), [true, false]);
    core.end(&worker(0), &first).await;

    core.restart();
    let mut pushes = connect_titles(&mut core, 0);
    let second = titles_start("read-titles", 2, 2);
    assert_eq!(
        core.jobs.held_of(&second).await.bytes,
        (titles[0].len() + MIB4) as u64
    );
    assert!(core.jobs.settled_read(&second).await.is_none());
    core.start(&worker(0), &second).await;
    assert!(!take_resumed(&mut pushes, &second), "nor when it goes on");
    let held = core.recorded();
    assert_eq!(held.len(), 1);
    assert_eq!(
        (held[0].run, held[0].item, held[0].size),
        (2, Some(0), titles[0].len() as u64)
    );
    assert_eq!(
        held[0].blake3.as_deref(),
        Some(blake3::hash(&titles[0]).to_hex().as_str())
    );
    assert_eq!(
        bounded(core.deliver(&worker(0), &second, &titles)).await,
        [(1, 0), (1, 2)]
    );
    let sizes = [Some(titles[0].len()), Some(titles[1].len())];
    let done = titles_report(PassEnd::PassDiscUnreadable, &sizes);
    bounded(core.end_pass(&worker(0), &second, done)).await;
    core.end(&worker(0), &second).await;
    for (index, bytes) in (0u32..).zip(&titles) {
        let path = core.accepted(IMPORT, &second, index);
        assert_eq!(&std::fs::read(path).unwrap(), bytes);
    }

    let third = titles_start("read-titles", 3, 2);
    let settled = core.jobs.settled_read(&third).await.expect("all is held");
    let pieces: Vec<_> = settled
        .pieces
        .iter()
        .map(|piece| (piece.run, piece.item, piece.size))
        .collect();
    let lengths = titles.iter().map(|title| title.len() as u64);
    let expected: Vec<_> = (0u32..)
        .zip(lengths)
        .map(|(index, size)| (3, Some(index), size))
        .collect();
    assert_eq!(pieces, expected);
    assert_eq!(settled.report.reader, Some(OpticalReaderKind::MakeMkv));
    assert_eq!(settled.reason, Some(PassReason::DiscUnreadable));
    core.start(&worker(0), &third).await;
    assert!(pushes.try_recv().is_err(), "no worker is asked");
    assert_eq!(titles_arrived(&core), [true, true]);
}

/// A title's whole chunks arrive while its reader still writes it, also
/// before a restart of Scryer. Its size comes with its last chunk, and an
/// accepted title asked about without its size stays accepted.
#[tokio::test]
async fn a_title_is_sent_before_its_size_is_known() {
    let mut core = Keeping::new("resume-title-open");
    let mut pushes = connect_titles(&mut core, 0);
    let title = stream_files(24, &[2 * MIB4 + 9]).remove(0);
    let start = titles_start("read-open", 1, 1);
    core.start(&worker(0), &start).await;
    take_resumed(&mut pushes, &start);
    let send_open = async |core: &Keeping, chunk: u32| {
        let data = part(&title, chunk);
        let lease = core.sized_lease(&worker(0), &start, 0, FileSize::Open)?;
        let hash = FileSize::Open.hash(chunk, data).expect("a whole chunk");
        let sent = Bytes::copy_from_slice(data);
        bounded(
            core.jobs
                .upload_chunk(&worker(0), &lease, chunk, hash, sent),
        )
        .await
    };
    send_open(&core, 1).await.unwrap();
    assert_eq!(
        core.sink.arriving.lock().unwrap().first(),
        Some(&("read-open".to_string(), 1, 0, CHUNK))
    );
    core.rest(&start).await;
    core.restart();
    let mut pushes = connect_titles(&mut core, 0);
    core.start(&worker(0), &start).await;
    take_resumed(&mut pushes, &start);
    assert_eq!(core.jobs.held_of(&start).await.bytes, CHUNK);
    send_open(&core, 0).await.unwrap();

    let early = bounded(core.finish(&worker(0), &start, 0, &title)).await;
    assert_eq!(early.unwrap_err().kind(), ErrorKind::UploadIncomplete);
    assert!(core.recorded().is_empty());
    let sent = bounded(core.deliver(&worker(0), &start, std::slice::from_ref(&title))).await;
    assert_eq!(sent, [(0, 2)], "what was held with its size open stands");
    let accepted = core.accepted(IMPORT, &start, 0);
    assert_eq!(std::fs::read(&accepted).unwrap(), title);

    let window = {
        let lease = core
            .sized_lease(&worker(0), &start, 0, FileSize::Open)
            .unwrap();
        bounded(core.jobs.held_chunks(&worker(0), &lease, 0, 3))
            .await
            .unwrap()
    };
    let mut held = ChunkMap::open();
    held.take_window(0, 3, &window).unwrap();
    assert_eq!(held.held(), 2, "its last chunk is no whole one");
    assert!(accepted.exists());
    assert!(core.sink.withdrawn.lock().unwrap().is_empty());
}

/// MakeMKV need not write the same file twice. A title read anew is another
/// file: what was accepted of the one before is withdrawn, never joined to
/// it, and the title beside it stays.
#[tokio::test]
async fn a_title_read_anew_is_never_joined_to_the_file_before() {
    let mut core = Keeping::new("resume-title-anew");
    let mut pushes = connect_titles(&mut core, 0);
    let _others = connect_titles(&mut core, 1);
    let before = stream_files(22, &[2 * MIB4 + 9, 7]);
    let first = titles_start("read-anew", 1, 2);
    core.start(&worker(0), &first).await;
    take_resumed(&mut pushes, &first);
    bounded(core.deliver(&worker(0), &first, &before)).await;
    core.end(&worker(0), &first).await;

    // The first chunk is the same, the length is not.
    let mut anew = before[0].clone();
    anew.truncate(2 * MIB4);
    anew[MIB4] ^= 1;
    let second = titles_start("read-anew", 2, 2);
    core.start(&worker(1), &second).await;
    assert_eq!(
        bounded(core.missing(&worker(1), &second, 0, &anew)).await,
        [0, 1],
        "nothing of a file of another length counts"
    );
    bounded(core.send_chunk(&worker(1), &second, 0, &anew, 1))
        .await
        .unwrap();
    let withdrawn = core.sink.withdrawn.lock().unwrap().clone();
    assert_eq!(withdrawn, [("read-anew".to_string(), 2, 0)]);
    assert!(!core.accepted(IMPORT, &second, 0).exists());
    let early = bounded(core.finish(&worker(1), &second, 0, &anew)).await;
    assert_eq!(early.unwrap_err().kind(), ErrorKind::UploadIncomplete);
    bounded(core.send_chunk(&worker(1), &second, 0, &anew, 0))
        .await
        .unwrap();
    bounded(core.finish(&worker(1), &second, 0, &anew))
        .await
        .unwrap();
    for (index, bytes) in [(0, &anew), (1, &before[1])] {
        let path = core.accepted(IMPORT, &second, index);
        assert_eq!(&std::fs::read(path).unwrap(), bytes);
    }
}

/// A title its worker calls sent and Scryer does not have was not sent; one
/// the worker could not read is no reason to say so.
#[tokio::test]
async fn a_title_said_to_be_sent_that_did_not_arrive_ends_the_read_incomplete() {
    let mut core = Keeping::new("resume-title-lost");
    let mut pushes = connect_titles(&mut core, 0);
    let titles = stream_files(23, &[9, 5]);
    for (run, second, reason) in [
        (1, None, PassReason::DiscUnreadable),
        (2, Some(5), PassReason::UploadFailed),
    ] {
        let start = titles_start("read-lost", run, 2);
        core.start(&worker(0), &start).await;
        take_resumed(&mut pushes, &start);
        bounded(core.deliver(&worker(0), &start, &titles[..1])).await;
        let said = titles_report(PassEnd::PassDiscUnreadable, &[Some(9), second]);
        bounded(core.end_pass(&worker(0), &start, said)).await;
        assert_eq!(core.ended().1, Some(reason.code()));
        core.end(&worker(0), &start).await;
    }
}

/// The same read with its files left on the worker.
fn staying(start: OpticalReadStart) -> OpticalReadStart {
    OpticalReadStart {
        place: OpticalDiscPlace::Worker,
        ..start
    }
}

/// The copy a worker says it holds of these files of the read.
fn copy_of(start: &OpticalReadStart, files: &[(u32, &[u8])]) -> OpticalHeldCopy {
    OpticalHeldCopy {
        worker_id: worker(0),
        read: read_id(start).to_string(),
        files: files
            .iter()
            .map(|(index, bytes)| OpticalHeldFile {
                index: *index,
                path: start.files[*index as usize].path.clone(),
                size: bytes.len() as u64,
                blake3: blake3::hash(bytes).to_hex().to_string(),
            })
            .collect(),
    }
}

#[tokio::test]
async fn a_read_that_stays_with_its_worker_is_told_of_and_not_sent() {
    let mut core = Keeping::new("held-stays");
    let mut pushes = core.connect_holding(0);
    let files = stream_files(40, &[100, 200]);
    let first = staying(kept_by(IMPORT, read_start("read-held", 1, &files)));
    core.start(&worker(0), &first).await;
    let job = pushes.try_recv().unwrap();
    assert!(matches!(
        &job,
        Push::Job {
            drive: Some(_),
            kept: None,
            ..
        }
    ));
    let pass = pushes.try_recv().unwrap();
    assert!(validate_push(&pass, &[]).is_ok());
    let Push::Pass {
        resume: Some(resume),
        ..
    } = pass
    else {
        panic!("not a kept pass: {pass:?}");
    };
    assert!(resume.hold && !resume.menu_first && !resume.size_later);

    // The first run holds one file whole; the second says both.
    core.end_pass(&worker(0), &first, cut_short(&[good(1, &files[1])]))
        .await;
    let held = || {
        core.sink
            .read_reports
            .lock()
            .unwrap()
            .last()
            .unwrap()
            .held
            .clone()
    };
    assert_eq!(held(), Some(copy_of(&first, &[(1, &files[1])])));
    core.jobs.end(&worker(0), "read-held");
    let second = OpticalReadStart {
        run: 2,
        ..first.clone()
    };
    core.start(&worker(0), &second).await;
    let accepted = vec![bad(0, &files[0]), good(1, &files[1])];
    let end = PassReport {
        accepted,
        unreadable: vec![Unreadable {
            index: 0,
            bytes: Some(2048),
        }],
        ..report(PassEnd::PassDiscUnreadable)
    };
    core.end_pass(&worker(0), &second, end).await;
    assert_eq!(
        core.sink.read_reports.lock().unwrap().last().unwrap().held,
        Some(copy_of(&second, &[(0, &files[0]), (1, &files[1])]))
    );
    let (unreadable, reason) = core.ended();
    assert_eq!(unreadable.len(), 1);
    assert_eq!(unreadable[0].path, second.files[0].path);
    assert!(reason.is_some());
    // Scryer has no file of the disc and does not take the read for one it
    // can end by itself.
    assert!(core.recorded().is_empty());
    assert_eq!(core.jobs.held_of(&second).await.bytes, 0);
    assert!(core.jobs.settled_read(&second).await.is_none());

    // The end of its read leaves the copy for the titles; the import's end
    // lets the worker drop it.
    core.jobs.end(&worker(0), "read-held");
    assert_eq!(released(&mut pushes), []);
    bounded(core.jobs.release_import(IMPORT)).await;
    assert_eq!(released(&mut pushes), [read_id(&first)]);
}

#[tokio::test]
async fn a_worker_that_cannot_hold_a_read_is_not_given_one_that_stays() {
    let mut core = Keeping::new("held-old-worker");
    let files = stream_files(41, &[100]);
    let start = staying(kept_by(IMPORT, read_start("read-old", 1, &files)));
    // One that keeps reads but cannot hold them, and one that knows neither.
    for resumes in [true, false] {
        let (_, mut pushes) = core.connect(0, resumes);
        assert!(!core.jobs.start_optical_read(&worker(0), &start));
        assert!(pushes.try_recv().is_err());
        assert!(core.jobs.leased_jobs(&worker(0)).is_empty());
    }
    // A read that no import keeps would come in blocks: it is not given.
    let mut pushes = core.connect_holding(0);
    let unkept = OpticalReadStart {
        keep: None,
        ..start.clone()
    };
    assert!(!core.jobs.start_optical_read(&worker(0), &unkept));
    assert!(pushes.try_recv().is_err());
}

#[tokio::test]
async fn a_job_of_a_workers_copy_names_its_files_and_is_served_no_bytes() {
    let mut core = Keeping::new("held-source");
    let _pushes = core.connect_holding(0);
    let files = stream_files(42, &[100, 200]);
    let read = staying(kept_by(IMPORT, read_start("read-src", 1, &files)));
    let copy = copy_of(&read, &[(0, &files[0]), (1, &files[1])]);
    let source = |copy: &OpticalHeldCopy| {
        TranscodeSource::Kept(KeptDiscSource {
            title: None,
            copy: copy.clone(),
            extents: vec![
                KeptDiscExtent {
                    file: 1,
                    offset: 0,
                    length: 200,
                },
                KeptDiscExtent {
                    file: 0,
                    offset: 10,
                    length: 90,
                },
            ],
        })
    };
    let push = core.jobs.grant(&worker(0), "title-1", &source(&copy));
    assert!(validate_push(&push, &[]).is_ok());
    let Push::Job {
        handle,
        size: 290,
        drive: None,
        kept: Some(kept),
        ..
    } = push
    else {
        panic!("not a job of a kept read: {push:?}");
    };
    assert_eq!(kept.read, read_id(&read));
    assert_eq!(kept.size(), Some(290));
    assert_eq!(kept.files[1].blake3, digest(&files[1]));
    let ranges: Vec<_> = kept
        .extents
        .iter()
        .map(|extent| (extent.file, extent.offset, extent.length))
        .collect();
    assert_eq!(ranges, [(1, 0, 200), (0, 10, 90)]);

    // Asking Scryer for its bytes is refused, and does not end the job as
    // one whose file changed.
    let Ok(Authorized::Read { source: lease, .. }) = core.jobs.leases().authorize(
        &worker(0),
        Route::Read {
            handle: handle.clone(),
            offset: 0,
            length: 100,
        },
    ) else {
        panic!("the source is not leased");
    };
    let refused = bounded(
        core.jobs
            .read(core.sink.as_ref(), &worker(0), &lease, 0, 100),
    )
    .await;
    assert!(refused.is_err());

    // Other bytes under the same names are another source.
    let mut other = copy.clone();
    other.files[1].blake3 = blake3::hash(b"other").to_hex().to_string();
    let Push::Job {
        handle: changed, ..
    } = core.jobs.grant(&worker(0), "title-1", &source(&other))
    else {
        panic!("not a job");
    };
    assert_ne!(changed, handle);
}
