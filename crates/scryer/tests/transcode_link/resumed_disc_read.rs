//! Whole-disc reads that end early and go on: Scryer's own link listener and
//! read queue, with a synthetic worker at the other end of the wire.

use super::*;
use scryer_application::ImportRepository;
use scryer_application::optical::folder::{TREE_FOLDER, import_folder, store_navigation_blocking};
use scryer_application::optical::settings::OpticalSettings;
use scryer_application::optical::{OpticalCopyMode, OpticalReadChoice};
use scryer_application::transcode_profiles::TranscodeOriginal;
use scryer_domain::{OpticalDiscType, OpticalImport, OpticalReadPhase};
use scryer_infrastructure_workflow::workflow::stores::ImportStore;
use scryer_interface_transcode_link::command::ReaderKind;
use scryer_transcode_link::checkin::{
    DiscFormat, Drive, DriveState, OPTICAL_CONTRACT, Optical, Reader, ReaderMissing,
};
use scryer_transcode_link::chunks::{
    AcceptedFile, CHUNK, CHUNK_HASH_HEADER, ChunkMap, FileDamage, KeptUse, chunk_hash, chunk_span,
    hash_header_value,
};
use scryer_transcode_link::navigation::{NavEntry, contents_required};

#[allow(dead_code, reason = "only the playlist and clip builders are used")]
#[path = "../../../scryer-application/src/lib_tests/authored_disc/disc_image.rs"]
mod authored;

const DRIVE: &str = "drive-synthetic";
const IMPORT: &str = "6f1c2a1e-3b9d-4c0e-9a51-2f7d8e4b6a10";

/// A file of the synthetic disc.
type DiscFile = (&'static str, Vec<u8>);

/// The chunks of `bytes` as a worker maps them.
fn map_of(bytes: &[u8]) -> ChunkMap {
    let size = bytes.len() as u64;
    let mut map = ChunkMap::new(size).expect("a file that is sent in chunks");
    for index in 0..map.chunks() {
        map.set(index, chunk_hash(size, index, chunk(bytes, index)));
    }
    map
}

fn chunk(bytes: &[u8], index: u32) -> &[u8] {
    let (from, length) = chunk_span(bytes.len() as u64, index).expect("a chunk of the file");
    &bytes[from as usize..(from + length) as usize]
}

/// One stream table per play item, offering AVC video on packet id 0x1011.
fn playlist(cuts: &[(&str, u32, u32)]) -> Vec<u8> {
    let mut bytes = authored::mpls(cuts);
    let items = bytes.split_off(50);
    let mut table = vec![0_u8; 14];
    table[2] = 1;
    table.extend([3, 1, 0x10, 0x11, 2, 0x1b, 0x61]);
    for item in items.chunks_exact(34) {
        let body = &item[2..];
        bytes.extend(((body.len() + 2 + table.len()) as u16).to_be_bytes());
        bytes.extend_from_slice(body);
        bytes.extend((table.len() as u16).to_be_bytes());
        bytes.extend_from_slice(&table);
    }
    let length = (bytes.len() - 44) as u32;
    bytes[40..44].copy_from_slice(&length.to_be_bytes());
    bytes
}

/// A disc whose title plays one clip, with a second stream file of three
/// chunks.
fn disc() -> Vec<DiscFile> {
    let clip = include_bytes!("../../../scryer-application/test-fixtures/media/matrix_ts_002.m2ts");
    let packets = (clip.len() / 192) as u32;
    vec![
        (
            "BDMV/CLIPINF/00001.clpi",
            authored::clpi(packets, 65_536, &[(0, 0)]),
        ),
        (
            "BDMV/PLAYLIST/00001.mpls",
            playlist(&[("00001", 0, 65_536)]),
        ),
        ("BDMV/STREAM/00001.m2ts", clip.to_vec()),
        (
            "BDMV/STREAM/00002.m2ts",
            source_bytes(2 * CHUNK as usize + 9, 7),
        ),
        ("BDMV/index.bdmv", b"INDX0300".to_vec()),
    ]
}

/// The navigation a worker sends of `files`.
fn navigation(files: &[DiscFile]) -> Vec<u8> {
    let mut entries = Vec::new();
    let mut payload = Vec::new();
    for (path, data) in files {
        let digest = contents_required(path).expect("a disc file").then(|| {
            payload.extend_from_slice(data);
            map_of(data).root().expect("every chunk")
        });
        entries.push(NavEntry {
            path: path.to_string(),
            length: data.len() as u64,
            blake3: digest,
        });
    }
    let manifest = serde_json::to_vec(&entries).expect("manifest");
    let mut frame = (manifest.len() as u32).to_be_bytes().to_vec();
    frame.extend(manifest);
    frame.extend(payload);
    frame
}

/// A worker with a disc in its drive that sends a read's files in chunks.
fn disc_worker() -> CheckIn {
    CheckIn {
        optical: Some(Optical {
            menu_clips: false,
            contract: OPTICAL_CONTRACT,
            readers: vec![Reader {
                kind: ReaderKind::FreeMkv,
                version: Some("1".into()),
                ready: true,
                missing: ReaderMissing::None,
                registration: None,
                title_read: false,
            }],
            drives: vec![Drive {
                id: DRIVE.into(),
                state: DriveState::Ready,
                generation: 1,
                formats: vec![DiscFormat::BluRay],
                label: Some("Synthetic drive".into()),
            }],
            resume_reads: true,
        }),
        ..check_in()
    }
}

/// An import of the synthetic disc, inspected, whose read has not started.
struct Import {
    ctx: TestContext,
    admin: scryer_domain::User,
    imports: ImportStore,
    title: String,
    quality_profile: String,
    files: Vec<DiscFile>,
    wire: Wire,
    worker: Connected,
    control: Control,
    /// The number of the worker's last heartbeat.
    beats: u64,
    _sources: tempfile::TempDir,
}

/// One run of the read, as its worker was given it.
struct Run {
    job: String,
    run: u32,
    /// The stream files in the order the run names them.
    files: Vec<DiscFile>,
}

impl Import {
    async fn inspected() -> Self {
        let ctx = TestContext::new().await;
        use scryer_application::optical::settings;
        ctx.settings_store
            .batch_ensure_setting_definitions(
                [
                    (settings::ENABLED, "boolean", "false"),
                    (settings::AUTO_FALLBACK, "boolean", "true"),
                    (settings::EJECT_AFTER_READ, "boolean", "false"),
                    (settings::COPY_MODE, "string", "\"whole_disc\""),
                ]
                .map(|(key_name, data_type, default)| {
                    scryer_infrastructure_sql::types::SettingDefinitionSeed {
                        category: "transcoding".into(),
                        scope: "system".into(),
                        key_name: key_name.into(),
                        data_type: data_type.into(),
                        default_value_json: default.into(),
                        is_sensitive: false,
                        validation_json: None,
                    }
                })
                .to_vec(),
            )
            .await
            .expect("the settings are defined");
        let admin = ctx.app.find_or_create_default_user().await.expect("admin");
        ctx.app
            .update_optical_settings(
                &admin,
                OpticalSettings {
                    enabled: true,
                    ..Default::default()
                },
            )
            .await
            .expect("disc import turned on");
        let sources = tempfile::tempdir().expect("library folder");
        seed_source(&ctx, sources.path(), "Disc", b"synthetic").await;
        let quality_profile = scryer_application::builtin_4k_profile().id;
        let profile = seed_profile(&ctx, &admin).await;
        ctx.app
            .set_quality_profile_transcoding(
                &admin,
                &quality_profile,
                Some((profile, Some(TranscodeOriginal::Keep))),
            )
            .await
            .expect("the policy");
        let wire = Wire::start(&ctx).await;
        let (worker, control, worker_id) = wire
            .enrol(&ctx, &admin, "Synthetic disc worker", disc_worker())
            .await;

        let files = disc();
        let imports = ImportStore::new(ctx.db.datastore());
        let mut row = OpticalImport::navigating(
            IMPORT.into(),
            admin.id.clone(),
            worker_id,
            DRIVE.into(),
            chrono::Utc::now() + chrono::Duration::days(1),
        );
        assert!(imports.create_optical_import(&row).await.expect("created"));
        store_navigation_blocking(&scratch(&ctx), IMPORT, &navigation(&files))
            .expect("the navigation is stored");
        row.disc_type = Some(OpticalDiscType::BluRay);
        row.disc_fingerprint = Some("5a".repeat(32));
        row.total_bytes = files.iter().map(|(_, data)| data.len() as u64).sum();
        row.read_phase = OpticalReadPhase::None;
        assert!(
            imports
                .finish_optical_navigation(&row)
                .await
                .expect("inspected")
        );
        Self {
            ctx,
            admin,
            imports,
            title: "title-Disc".into(),
            quality_profile,
            files,
            wire,
            worker,
            control,
            beats: 1,
            _sources: sources,
        }
    }

    /// Start the whole disc's read, or start it again; its job.
    async fn queue(&self) -> String {
        self.ctx
            .app
            .start_optical_import(
                &self.admin,
                IMPORT,
                &self.title,
                Some(&self.quality_profile),
                OpticalReadChoice {
                    mode: Some(OpticalCopyMode::WholeDisc),
                    titles: Vec::new(),
                },
            )
            .await
            .expect("the read starts")
    }

    /// Wait until the import's read is at `phase`.
    async fn until(&self, phase: OpticalReadPhase) -> OpticalImport {
        wait_until("the read's phase", || async {
            self.row().await.read_phase == phase
        })
        .await;
        self.row().await
    }

    /// The worker goes away and does not come back.
    async fn worker_leaves(&self) {
        self.worker.driver.abort();
        wait_until("the worker to leave", || async {
            let worker = self.row().await.worker_id;
            !listed(&self.ctx, &self.admin, &worker).await.connected
        })
        .await;
    }

    /// [`Self::queue`], and take the run its worker is given.
    async fn start(&mut self) -> Run {
        let queued = self.queue().await;
        loop {
            match self.control.next().await {
                Push::Job { job, .. } => assert_eq!(job, queued),
                Push::Pass {
                    job,
                    run,
                    spec,
                    resume,
                    ..
                } => {
                    assert_eq!(job, queued);
                    assert!(resume.is_some(), "the worker keeps what it reads");
                    let read = spec.disc_read.expect("a disc's read");
                    let files = read
                        .files
                        .iter()
                        .map(|asked| {
                            let file = self
                                .files
                                .iter()
                                .find(|(path, _)| *path == asked.path)
                                .expect("a file of the disc");
                            assert_eq!(asked.length, file.1.len() as u64);
                            file.clone()
                        })
                        .collect();
                    return Run { job, run, files };
                }
                // The end of the run before, or the keys of the readers.
                Push::Cancel { job } => assert_ne!(job, queued),
                Push::KeyFiles { .. } => {}
                other => panic!("expected the read, got {other:?}"),
            }
        }
    }

    /// The chunks of file `index` Scryer does not hold.
    async fn missing(&self, run: &Run, index: usize) -> Vec<u32> {
        let own = map_of(&run.files[index].1);
        let answer = request(
            &self.worker.send,
            &Route::HeldChunks {
                job: run.job.clone(),
                target: run.target(index),
                size: own.size(),
                from: 0,
                count: own.chunks(),
            },
            None,
            Vec::new(),
        )
        .await;
        assert_eq!(answer.status, 200, "{:?}", answer.reason());
        let mut held = ChunkMap::new(own.size()).expect("map");
        held.take_window(0, own.chunks(), &answer.body)
            .expect("a window of the file's chunks");
        own.missing_from(&held)
    }

    async fn send_chunk(&self, run: &Run, index: usize, number: u32) {
        let bytes = &run.files[index].1;
        let size = bytes.len() as u64;
        let data = chunk(bytes, number).to_vec();
        let route = Route::UploadChunk {
            job: run.job.clone(),
            target: run.target(index),
            size,
            index: number,
        };
        let request = http::Request::builder()
            .method(route.method())
            .uri(format!("https://core{}", route.path()))
            .header(
                CHUNK_HASH_HEADER,
                hash_header_value(&chunk_hash(size, number, &data).expect("hash")),
            )
            .body(())
            .expect("request");
        let mut send = self.worker.send.clone().ready().await.expect("ready");
        let (response, mut stream) = send.send_request(request, false).expect("send");
        send_all(&mut stream, Bytes::from(data), true)
            .await
            .expect("body");
        let response = tokio::time::timeout(BOUND, response)
            .await
            .expect("answered in time")
            .expect("answer");
        assert_eq!(
            response.status(),
            204,
            "{:?}",
            response.headers().get(REASON_HEADER)
        );
    }

    /// Send what Scryer lacks of file `index` and finish it; the chunks sent.
    async fn deliver(&self, run: &Run, index: usize) -> Vec<u32> {
        let missing = self.missing(run, index).await;
        for &number in &missing {
            self.send_chunk(run, index, number).await;
        }
        let bytes = &run.files[index].1;
        let finish = UploadFinish {
            size: bytes.len() as u64,
            crc: crc64(bytes),
            blake3: map_of(bytes).root(),
        };
        let answer = request(
            &self.worker.send,
            &Route::UploadFinish {
                job: run.job.clone(),
                target: run.target(index),
            },
            None,
            serde_json::to_vec(&finish).expect("finish"),
        )
        .await;
        assert_eq!(answer.status, 204, "{:?}", answer.reason());
        missing
    }

    /// End `run` as `end`, saying `accepted` of the files it sent, and wait
    /// until the import's read is at `phase`.
    async fn end(
        &mut self,
        run: &Run,
        end: PassEnd,
        accepted: Vec<AcceptedFile>,
        kept: KeptUse,
        phase: OpticalReadPhase,
    ) -> OpticalImport {
        let report = PassReport {
            menu_clips: None,
            reader: Some(ReaderKind::FreeMkv),
            accepted,
            kept: Some(kept),
            ..PassReport::decode(&report(end)).expect("a report")
        };
        assert_eq!(
            call(
                &self.worker.send,
                &Route::Report {
                    job: run.job.clone(),
                    run: run.run,
                },
                report.encode().expect("report"),
            )
            .await,
            (204, None)
        );
        self.until(phase).await;
        // The drive takes its next job once the worker says it let go of
        // this one.
        self.beats += 1;
        beat(&self.worker.send, self.beats, JobState::Idle).await;
        self.row().await
    }

    async fn row(&self) -> OpticalImport {
        self.imports
            .optical_import(IMPORT)
            .await
            .expect("read")
            .expect("the import")
    }

    async fn unreadable(&self) -> Vec<String> {
        self.imports
            .optical_unreadable_files(IMPORT)
            .await
            .expect("read")
    }

    /// Every file of the disc is in the import's folder as it was sent.
    fn assert_delivered(&self) {
        let tree = import_folder(&scratch(&self.ctx), IMPORT)
            .expect("the import's folder")
            .join(TREE_FOLDER);
        for (path, bytes) in &self.files {
            let delivered = std::fs::read(tree.join(path)).expect(path);
            assert!(delivered == *bytes, "{path} is not the disc's");
        }
    }
}

impl Run {
    fn target(&self, index: usize) -> Target {
        Target::Disc {
            run: self.run,
            index: index as u32,
        }
    }

    /// What the reader that read file `index` says of it.
    fn said(&self, index: usize, unreadable: Option<FileDamage>) -> AcceptedFile {
        AcceptedFile {
            index: index as u32,
            blake3: map_of(&self.files[index].1).root().expect("every chunk"),
            reader: ReaderKind::FreeMkv,
            unreadable,
            hashes_unverified: false,
            provisional: false,
        }
    }
}

/// Read the disc in two runs. The first delivers the first file, which its
/// reader says `damage` of, and one chunk of the second, then fails. The
/// second is sent the rest.
async fn read_in_two_runs(import: &mut Import, damage: Option<FileDamage>) -> OpticalImport {
    let first = import.start().await;
    assert_eq!(first.files.len(), 2);
    assert_eq!(import.deliver(&first, 0).await, [0]);
    assert_eq!(import.missing(&first, 1).await, [0, 1, 2]);
    import.send_chunk(&first, 1, 1).await;
    let failed = import
        .end(
            &first,
            PassEnd::PassUploadFailed,
            vec![first.said(0, damage)],
            KeptUse::default(),
            OpticalReadPhase::Failed,
        )
        .await;
    assert_eq!(failed.read_job_id.as_deref(), Some(first.job.as_str()));

    let second = import.start().await;
    assert_ne!(second.job, first.job, "the read was started again");
    assert_eq!(import.deliver(&second, 0).await, [0_u32; 0]);
    assert_eq!(import.deliver(&second, 1).await, [0, 2]);
    // Its reader read only the second file, and says nothing of the first.
    import
        .end(
            &second,
            PassEnd::PassDone,
            vec![second.said(1, None)],
            KeptUse {
                files: 1,
                damaged: 0,
                chunks_sent: 2,
                chunks_held: 2,
            },
            OpticalReadPhase::Ready,
        )
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_disc_read_that_failed_goes_on_from_the_files_scryer_took() {
    let mut import = Import::inspected().await;
    let ready = read_in_two_runs(&mut import, None).await;
    assert_eq!(ready.attention_code, None);
    assert!(import.unreadable().await.is_empty());
    import.assert_delivered();
    import.wire.stop().await;
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_damage_a_failed_run_told_is_the_imports_after_the_run_that_went_on() {
    let mut import = Import::inspected().await;
    let damage = FileDamage { bytes: Some(2048) };
    read_in_two_runs(&mut import, Some(damage)).await;
    assert_eq!(import.unreadable().await, ["BDMV/STREAM/00001.m2ts"]);
    import.assert_delivered();
    import.wire.stop().await;
}

const ALL_SENT: KeptUse = KeptUse {
    files: 0,
    damaged: 0,
    chunks_sent: 4,
    chunks_held: 0,
};

/// A run that delivers both files and then ends as `end`, having said
/// `words` of them, with the import's read then at `phase`.
async fn deliver_all(
    import: &mut Import,
    end: PassEnd,
    words: impl FnOnce(&Run) -> Vec<AcceptedFile>,
    phase: OpticalReadPhase,
) -> Run {
    let run = import.start().await;
    for index in 0..run.files.len() {
        import.deliver(&run, index).await;
    }
    let words = words(&run);
    import.end(&run, end, words, ALL_SENT, phase).await;
    run
}

fn damaged() -> Option<FileDamage> {
    Some(FileDamage { bytes: Some(2048) })
}

/// Scryer has every file and the last word on each, and the worker is away:
/// the read started again ends by what was said of the files.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_with_every_file_held_ends_without_its_worker() {
    let mut import = Import::inspected().await;
    let words = |run: &Run| {
        vec![
            run.said(0, damaged()),
            AcceptedFile {
                hashes_unverified: true,
                ..run.said(1, None)
            },
        ]
    };
    let first = deliver_all(
        &mut import,
        PassEnd::PassUploadFailed,
        words,
        OpticalReadPhase::Failed,
    )
    .await;
    import.worker_leaves().await;

    let job = import.queue().await;
    assert_ne!(job, first.job);
    let ready = import.until(OpticalReadPhase::Ready).await;
    assert_eq!(ready.read_job_id, Some(job));
    assert_eq!(ready.attention_code, None);
    assert!(ready.hashes_unverified);
    assert_eq!(ready.reserved_bytes, 0);
    assert_eq!(import.unreadable().await, ["BDMV/STREAM/00001.m2ts"]);
    import.assert_delivered();
    import.wire.stop().await;
}

/// The disc left after the last file: nothing is read from it any more, so
/// the read does not wait for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_with_every_file_held_does_not_wait_for_its_disc() {
    let mut import = Import::inspected().await;
    deliver_all(
        &mut import,
        PassEnd::PassDiscRemoved,
        |run| vec![run.said(0, damaged()), run.said(1, None)],
        OpticalReadPhase::Ready,
    )
    .await;
    assert_eq!(import.unreadable().await, ["BDMV/STREAM/00001.m2ts"]);
    import.assert_delivered();
    import.wire.stop().await;
}

/// The damage of the earlier read is not the later one's, which read the
/// bytes the earlier could not.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_clean_read_again_leaves_no_damage_of_the_read_before() {
    let mut import = Import::inspected().await;
    let mut first = import.start().await;
    first.files[0].1[0] ^= 0xff;
    for index in 0..2 {
        import.deliver(&first, index).await;
    }
    let words = vec![first.said(0, damaged()), first.said(1, None)];
    import
        .end(
            &first,
            PassEnd::PassDone,
            words,
            ALL_SENT,
            OpticalReadPhase::Ready,
        )
        .await;
    assert_eq!(import.unreadable().await, ["BDMV/STREAM/00001.m2ts"]);
    deliver_all(
        &mut import,
        PassEnd::PassDone,
        |run| vec![run.said(0, None), run.said(1, None)],
        OpticalReadPhase::Ready,
    )
    .await;
    assert!(import.unreadable().await.is_empty());
    import.assert_delivered();
    import.wire.stop().await;
}

/// Every file is held, but the reader had not finished with one: its worker
/// is asked. One that lost what it had noted of the file cannot say, and the
/// read stands only once a run says it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_held_file_without_a_last_word_is_the_workers_to_speak_of() {
    let mut import = Import::inspected().await;
    let provisional = |run: &Run| {
        vec![
            run.said(0, None),
            AcceptedFile {
                provisional: true,
                ..run.said(1, None)
            },
        ]
    };
    deliver_all(
        &mut import,
        PassEnd::PassUploadFailed,
        provisional,
        OpticalReadPhase::Failed,
    )
    .await;

    let held = KeptUse {
        files: 2,
        damaged: 0,
        chunks_sent: 0,
        chunks_held: 4,
    };
    let lost = import.start().await;
    for index in 0..2 {
        assert_eq!(import.deliver(&lost, index).await, [0_u32; 0]);
    }
    let words = vec![lost.said(0, None)];
    import
        .end(
            &lost,
            PassEnd::PassDone,
            words,
            held,
            OpticalReadPhase::Failed,
        )
        .await;

    let last = import.start().await;
    let words = vec![last.said(1, damaged())];
    import
        .end(
            &last,
            PassEnd::PassDone,
            words,
            held,
            OpticalReadPhase::Ready,
        )
        .await;
    assert_eq!(import.unreadable().await, ["BDMV/STREAM/00002.m2ts"]);
    import.assert_delivered();
    import.wire.stop().await;
}
