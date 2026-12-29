//! Whole-disc reads that end early and go on, and imports mapped and answered
//! before their read: Scryer's own link listener and read queue, with a
//! synthetic worker at the other end of the wire.

use super::*;
use scryer_application::optical::folder::{
    NAV_FOLDER, TREE_FOLDER, import_folder, store_navigation_blocking,
};
use scryer_application::optical::settings::OpticalSettings;
use scryer_application::optical::{
    OpticalAnswersInput, OpticalCopyMode, OpticalDraftTitleEdit, OpticalPlannedWork,
    OpticalReadChoice, OpticalStartCheck, OpticalStartOutcome, OpticalStartWarning,
};
use scryer_application::transcode_profiles::TranscodeOriginal;
use scryer_application::{AppError, AppResult, ImportRepository};
use scryer_domain::{
    AppPermissionMask, DiscImportTitleState, OpticalDiscType, OpticalDraftOrigin,
    OpticalDraftTitleState, OpticalExistingFiles, OpticalFileDoubt, OpticalImport,
    OpticalReadAttempts, OpticalReadChange, OpticalReadFailure, OpticalReadPhase,
    OpticalSelectedTitle, OpticalTitleScan, OpticalUnreadableFile,
};
use scryer_infrastructure_workflow::workflow::stores::ImportStore;
use scryer_interface_transcode_link::command::ReaderKind;
use scryer_transcode_link::checkin::{
    DiscFormat, DiscKind, Drive, DriveState, ForkLevel, OPTICAL_CONTRACT, Optical, Reader,
    ReaderMissing, Registration,
};
use scryer_transcode_link::chunks::{
    AcceptedFile, CHUNK, CHUNK_HASH_HEADER, ChunkMap, FileDamage, FileSize, KeptUse, chunk_hash,
    chunk_span, hash_header_value,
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
    for item in items.as_chunks::<34>().0 {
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

/// A disc whose titles play one clip, 00001 whole and 00002 its first half,
/// with a second stream file of three chunks.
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
        (
            "BDMV/PLAYLIST/00002.mpls",
            playlist(&[("00001", 0, 32_768)]),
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
            unread: None,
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
            menu_pages: false,
            contract: OPTICAL_CONTRACT,
            readers: vec![Reader {
                kind: ReaderKind::FreeMkv,
                version: Some("1".into()),
                ready: true,
                missing: ReaderMissing::None,
                registration: None,
                title_read: false,
                key_unused: false,
            }],
            drives: vec![Drive {
                id: DRIVE.into(),
                state: DriveState::Ready,
                generation: 1,
                formats: vec![DiscFormat::BluRay],
                disc_kind: None,
                label: Some("Synthetic drive".into()),
            }],
            resume_reads: true,
            hold_reads: false,
            early_previews: false,
            clip_ranges: false,
            title_builds: None,
        }),
        ffmpeg: Ffmpeg {
            fork: Some(ForkLevel::DISC_AND_MENU_WORK),
            ..check_in().ffmpeg
        },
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
        Self::inspected_by(disc_worker()).await
    }

    async fn inspected_by(check_in: CheckIn) -> Self {
        let ctx = TestContext::new().await;
        use scryer_application::optical::settings;
        ctx.settings_store
            .batch_ensure_setting_definitions(
                [
                    (settings::ENABLED, "boolean", "false"),
                    (settings::AUTO_FALLBACK, "boolean", "true"),
                    (settings::EJECT_AFTER_READ, "boolean", "false"),
                    (scryer_application::HIDDEN_SUBSYSTEMS_KEY, "json", "[]"),
                    (
                        scryer_application::transcoding::TRANSCODE_PAUSED_KEY,
                        "boolean",
                        "false",
                    ),
                    (
                        scryer_application::transcoding::TRANSCODE_SCHEDULE_KEY,
                        "json",
                        "{\"windows\":[]}",
                    ),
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
            .enrol(&ctx, &admin, "Synthetic disc worker", check_in)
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
        self.queue_by(&self.admin, IMPORT)
            .await
            .expect("the read starts")
    }

    /// Start the whole disc's read of `import` as `actor`.
    async fn queue_by(&self, actor: &scryer_domain::User, import: &str) -> AppResult<String> {
        self.start_with(actor, import, Some(&self.quality_profile), as_it_stands())
            .await
    }

    async fn queue_as(&self, choice: OpticalReadChoice) -> AppResult<String> {
        let profile = Some(self.quality_profile.as_str());
        self.start_with(&self.admin, IMPORT, profile, choice).await
    }

    async fn start_with(
        &self,
        actor: &scryer_domain::User,
        import: &str,
        quality_profile: Option<&str>,
        choice: OpticalReadChoice,
    ) -> AppResult<String> {
        self.ctx
            .app
            .start_optical_import(actor, import, &self.title, quality_profile, choice)
            .await
            .map(job_of)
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
        self.run_of(queued).await
    }

    /// Take the run the worker is given of the job `queued`.
    async fn run_of(&mut self, queued: String) -> Run {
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
        let mut held = ChunkMap::of(own.size()).expect("map");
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
            size: FileSize::Known(size),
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
            menu_pages: None,
            reader: accepted
                .last()
                .map(|file| file.reader)
                .or(Some(ReaderKind::FreeMkv)),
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

    async fn unreadable_files(&self) -> Vec<OpticalUnreadableFile> {
        self.imports
            .optical_unreadable_files(IMPORT)
            .await
            .expect("read")
    }

    async fn unreadable(&self) -> Vec<String> {
        let files = self.unreadable_files().await;
        files.into_iter().map(|file| file.path).collect()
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
            reads_disagree: false,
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

/// A run that delivers the first file and ends as its reader could not go
/// on, with the import's read then waiting to try again.
async fn fail_after_the_first_file(import: &mut Import) -> (Run, OpticalImport) {
    let run = import.start().await;
    import.deliver(&run, 0).await;
    let words = vec![run.said(0, None)];
    import
        .end(
            &run,
            PassEnd::PassReaderReadError,
            words,
            KeptUse::default(),
            OpticalReadPhase::Queued,
        )
        .await;
    wait_until("the next attempt to wait", || async {
        import.row().await.attempts.retry_at.is_some()
    })
    .await;
    let waiting = import.row().await;
    (run, waiting)
}

/// A reader that fails mid-disc does not end the read: it waits for its next
/// attempt with the file that came. Taken off the queue and started again,
/// it is a new set of attempts that is not sent the file again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_disc_read_its_reader_failed_waits_for_its_next_attempt() {
    let mut import = Import::inspected().await;
    let (first, waiting) = fail_after_the_first_file(&mut import).await;
    assert_eq!(waiting.read_job_id.as_deref(), Some(first.job.as_str()));
    assert_eq!(waiting.attention_code, None);
    assert!(waiting.attempts.retry_at.is_some());
    assert_eq!(
        waiting.attempts,
        OpticalReadAttempts {
            attempt: 2,
            finished_files: 1,
            total_files: 2,
            last_failure: Some(OpticalReadFailure::ReadError),
            retry_at: waiting.attempts.retry_at,
        }
    );
    // The first stream file, and the disc's other files, which its
    // inspection brought.
    let others: usize = import
        .files
        .iter()
        .filter(|(path, _)| !path.starts_with("BDMV/STREAM/"))
        .map(|(_, data)| data.len())
        .sum();
    assert_eq!(
        waiting.received_bytes,
        (first.files[0].1.len() + others) as u64
    );

    import
        .ctx
        .app
        .cancel_transcode_job(&import.admin, &first.job)
        .await
        .expect("taken off the queue");
    import.until(OpticalReadPhase::None).await;
    let second = import.start().await;
    assert_ne!(second.job, first.job);
    let running = import.until(OpticalReadPhase::Reading).await;
    assert_eq!(running.attempts.attempt, 1, "a new set");
    assert_eq!(running.attempts.last_failure, None);
    assert_eq!(running.attempts.finished_files, 1);
    assert_eq!(import.deliver(&second, 0).await, [0_u32; 0]);
    assert_eq!(import.deliver(&second, 1).await, [0, 1, 2]);
    let words = vec![second.said(0, None), second.said(1, None)];
    let kept = KeptUse {
        files: 1,
        damaged: 0,
        chunks_sent: 3,
        chunks_held: 1,
    };
    import
        .end(
            &second,
            PassEnd::PassDone,
            words,
            kept,
            OpticalReadPhase::Ready,
        )
        .await;
    assert!(import.unreadable().await.is_empty());
    import.assert_delivered();
    import.wire.stop().await;
}

/// The import whose run `run` ended as `failed`, as it is once the last of
/// its attempts failed too.
async fn pause(import: &Import, run: &Run, failed: &OpticalImport) -> OpticalReadAttempts {
    let spent = OpticalReadAttempts {
        attempt: scryer_domain::MOST_OPTICAL_READ_ATTEMPTS,
        last_failure: Some(OpticalReadFailure::Stalled),
        ..failed.attempts
    };
    let pause = OpticalReadChange {
        id: IMPORT.into(),
        job_id: run.job.clone(),
        state: failed.state,
        read_phase: OpticalReadPhase::Paused,
        attention_code: Some("OPTICAL_READER_STALLED".into()),
        attempt: failed.attempt,
        received_bytes: failed.received_bytes,
        reader_progress: failed.reader_progress,
        attempts: spent,
        release_reservation: true,
        at: chrono::Utc::now(),
    };
    assert!(
        import
            .imports
            .change_optical_read(&pause)
            .await
            .expect("paused")
    );
    spent
}

/// A paused read is started again only by someone who may import into the
/// title's library, and only the import they name; its new set of attempts
/// goes on from what the last one left.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_paused_disc_read_is_started_again_by_who_may() {
    let mut import = Import::inspected().await;
    let first = import.start().await;
    import.deliver(&first, 0).await;
    let words = vec![first.said(0, None)];
    let failed = import
        .end(
            &first,
            PassEnd::PassUploadFailed,
            words,
            KeptUse::default(),
            OpticalReadPhase::Failed,
        )
        .await;
    let spent = pause(&import, &first, &failed).await;

    let other = import
        .ctx
        .app
        .create_user(
            &import.admin,
            "no-imports".into(),
            "synthetic-pass1".into(),
            AppPermissionMask::NONE,
            Vec::new(),
        )
        .await
        .expect("a user");
    let refused = import.queue_by(&other, IMPORT).await;
    assert!(
        matches!(
            refused,
            Err(AppError::UnauthorizedReason { .. } | AppError::Unauthorized(_))
        ),
        "{refused:?}"
    );
    let refused = import.ctx.app.cancel_optical_import(&other, IMPORT).await;
    assert!(refused.is_err(), "nor cancelled by them");
    let unknown = import
        .queue_by(&import.admin, "00000000-0000-4000-8000-000000000000")
        .await;
    assert!(
        matches!(
            unknown,
            Err(AppError::NotFoundReason { reason, .. }) if reason == "OPTICAL_IMPORT_NOT_FOUND"
        ),
        "another import"
    );
    let paused = import.row().await;
    assert_eq!(paused.read_phase, OpticalReadPhase::Paused);
    assert_eq!(paused.attempts, spent);

    let second = import.start().await;
    let running = import.until(OpticalReadPhase::Reading).await;
    assert_eq!(running.attention_code, None);
    assert_eq!(running.attempts.attempt, 1);
    assert_eq!(running.attempts.last_failure, None);
    assert_eq!(import.deliver(&second, 0).await, [0_u32; 0]);
    import
        .ctx
        .app
        .cancel_optical_import(&import.admin, IMPORT)
        .await
        .expect("cancelled");
    import.wire.stop().await;
}

/// Trying the titles of a paused read again reads the disc again, with what
/// the import was started with, though no title had ended; a title that is
/// not of the read starts nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_paused_disc_read_goes_on_when_its_titles_are_tried_again() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Replace));
    let queued = import.queue_as(choice).await.expect("the read starts");
    let first = import.run_of(queued).await;
    let failed = import
        .end(
            &first,
            PassEnd::PassUploadFailed,
            Vec::new(),
            KeptUse::default(),
            OpticalReadPhase::Failed,
        )
        .await;
    pause(&import, &first, &failed).await;
    assert_eq!(
        import.titles().await,
        [("00001".to_string(), DiscImportTitleState::Pending, None)]
    );

    let app = import.ctx.app.clone();
    let refused = app
        .retry_optical_titles(&import.admin, IMPORT, Some("00002"))
        .await
        .expect_err("not a title of the import");
    assert_eq!(
        refused.validation_reason(),
        Some("OPTICAL_TITLE_NOT_RETRYABLE")
    );
    assert_eq!(import.row().await.read_phase, OpticalReadPhase::Paused);

    let retried = app
        .retry_optical_titles(&import.admin, IMPORT, None)
        .await
        .expect("the read goes on");
    let job = retried.read_job_id.expect("a read");
    assert_ne!(job, first.job);
    import.run_of(job).await;
    let running = import.until(OpticalReadPhase::Reading).await;
    assert_eq!(running.attention_code, None);
    assert_eq!(running.attempts.attempt, 1);
    assert_eq!(running.answers, failed.answers);
    assert_eq!(running.quality_profile_id, failed.quality_profile_id);
    assert_eq!(running.copy_mode, failed.copy_mode);
    app.cancel_optical_import(&import.admin, IMPORT)
        .await
        .expect("cancelled");
    import.wire.stop().await;
}

/// Two attempts read a file to different bytes: the read stands, and the
/// file is told apart from one with bytes that could not be read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_two_attempts_disagree_on_is_the_imports_to_hold_for() {
    let mut import = Import::inspected().await;
    let words = |run: &Run| {
        vec![
            AcceptedFile {
                unreadable: Some(FileDamage { bytes: None }),
                reads_disagree: true,
                ..run.said(0, None)
            },
            run.said(1, None),
        ]
    };
    deliver_all(
        &mut import,
        PassEnd::PassDiscUnreadable,
        words,
        OpticalReadPhase::Ready,
    )
    .await;
    assert_eq!(
        import.unreadable_files().await,
        [OpticalUnreadableFile {
            path: "BDMV/STREAM/00001.m2ts".into(),
            bytes: None,
            doubt: OpticalFileDoubt::ReadsDisagree,
        }]
    );
    import.assert_delivered();
    import.wire.stop().await;
}

/// Each chosen title of the import, once none waits to be decided of.
type TitleStand = (String, DiscImportTitleState, Option<String>);

impl Import {
    async fn titles(&self) -> Vec<TitleStand> {
        let Some(import_id) = self.row().await.import_id else {
            return Vec::new();
        };
        self.imports
            .disc_import_titles(&import_id)
            .await
            .expect("read")
            .into_iter()
            .map(|title| (title.disc_title_id, title.state, title.reason_code))
            .collect()
    }

    async fn settled_titles(&self) -> Vec<TitleStand> {
        wait_until("the titles to be decided of", || async {
            let titles = self.titles().await;
            !titles.is_empty()
                && titles
                    .iter()
                    .all(|(_, state, _)| *state != DiscImportTitleState::Pending)
        })
        .await;
        self.titles().await
    }

    /// Keep `frame` as the disc's navigation, in place of the one inspected.
    fn replace_navigation(&self, frame: &[u8]) {
        let scratch = scratch(&self.ctx);
        let other = tempfile::tempdir_in(&scratch).expect("another scratch");
        store_navigation_blocking(other.path(), IMPORT, frame).expect("stored");
        let nav = |scratch: &std::path::Path| {
            import_folder(scratch, IMPORT)
                .expect("a folder")
                .join(NAV_FOLDER)
        };
        std::fs::remove_dir_all(nav(&scratch)).expect("the inspected navigation goes");
        std::fs::rename(nav(other.path()), nav(&scratch)).expect("the other takes its place");
    }

    /// Nothing of a refused start is left on the import.
    async fn assert_not_started(&self, case: &str) {
        let row = self.row().await;
        assert_eq!(row.read_phase, OpticalReadPhase::None, "{case}");
        assert_eq!(row.title_id, None, "{case}");
        assert_eq!(row.import_id, None, "{case}");
        assert_eq!(row.read_job_id, None, "{case}");
        assert_eq!(row.answers, Default::default(), "{case}");
        assert_eq!(row.reserved_bytes, 0, "{case}");
    }

    /// A start of `choice` is refused with `code` and `facts`, the check
    /// before it says so too, and nothing is started.
    async fn assert_refused(&self, choice: OpticalReadChoice, code: &str, facts: &[(&str, &str)]) {
        let check = self
            .ctx
            .app
            .optical_start_check(
                &self.admin,
                IMPORT,
                &self.title,
                Some(&self.quality_profile),
                choice.clone(),
            )
            .await
            .expect("checked");
        let refusal = check.refusal.expect(code);
        assert_eq!(refusal.code, code);
        let error = self.queue_as(choice).await.expect_err(code);
        assert_eq!(error.validation_reason(), Some(code), "{error:?}");
        assert_eq!(error.refusal_facts(), refusal.facts);
        for (key, value) in facts {
            assert!(
                refusal.facts.iter().any(|fact| fact.key == *key
                    && match &fact.value {
                        scryer_application::RefusalFactValue::Text(text) => text == value,
                        scryer_application::RefusalFactValue::List(list) => list == &[*value],
                    }),
                "{code}: {:?}",
                refusal.facts
            );
        }
        self.assert_not_started(code).await;
    }
}

/// The whole disc read for what the import has chosen and answered already.
fn as_it_stands() -> OpticalReadChoice {
    OpticalReadChoice {
        mode: Some(OpticalCopyMode::WholeDisc),
        titles: Vec::new(),
        answers: None,
    }
}

/// The job of a read that was queued at once.
fn job_of(outcome: OpticalStartOutcome) -> String {
    match outcome {
        OpticalStartOutcome::Queued(job) => job,
        OpticalStartOutcome::WaitsForScan => panic!("the read waits for a scan"),
    }
}

fn selected(title: &str) -> OpticalSelectedTitle {
    OpticalSelectedTitle {
        disc_title_id: title.into(),
        episode_ids: Vec::new(),
    }
}

/// The whole disc read for `title`, with the operator's answers.
fn mapped(
    title: &str,
    accept_unvouched: bool,
    existing_files: Option<OpticalExistingFiles>,
) -> OpticalReadChoice {
    OpticalReadChoice {
        mode: Some(OpticalCopyMode::WholeDisc),
        titles: vec![selected(title)],
        answers: Some(OpticalAnswersInput {
            accept_unvouched,
            existing_files,
        }),
    }
}

/// What MakeMKV says of file `index`: nothing wrong, and no more than that.
fn unvouched(run: &Run, index: usize) -> AcceptedFile {
    AcceptedFile {
        reader: ReaderKind::MakeMkv,
        ..run.said(index, Some(FileDamage { bytes: None }))
    }
}

/// Start `choice`, deliver the whole disc and end its read as `words` say.
async fn read_as(
    import: &mut Import,
    choice: OpticalReadChoice,
    words: impl FnOnce(&Run) -> Vec<AcceptedFile>,
) {
    let queued = import.queue_as(choice).await.expect("the read starts");
    let run = import.run_of(queued).await;
    finish_read(import, &run, words(&run)).await;
}

async fn finish_read(import: &mut Import, run: &Run, words: Vec<AcceptedFile>) {
    for index in 0..run.files.len() {
        import.deliver(run, index).await;
    }
    import
        .end(
            run,
            PassEnd::PassDone,
            words,
            ALL_SENT,
            OpticalReadPhase::Ready,
        )
        .await;
}

/// The film is chosen, everything is answered and the read started, in one
/// call. MakeMKV finishes and reports nothing: the title's copy queues with
/// nothing more asked, and the import tells who accepted that and when.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_import_mapped_and_answered_before_its_read_goes_on_by_itself() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Replace));
    read_as(&mut import, choice, |run| {
        vec![unvouched(run, 0), unvouched(run, 1)]
    })
    .await;
    let titles = import.settled_titles().await;
    assert_eq!(titles.len(), 1);
    assert_eq!(titles[0].0, "00001");
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    let row = import.row().await;
    assert_eq!(row.attention_code, None);
    let given = row.answers.unvouched_accepted.expect("the answer is kept");
    assert_eq!(given.by, import.admin.id);
    assert_eq!(
        row.answers.existing_files,
        Some(OpticalExistingFiles::Replace)
    );
    import.wire.stop().await;
}

/// The same answers, and a reader that reports damage in the file the title
/// plays: the title is held for it.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_given_ahead_never_covers_reported_damage() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Replace));
    read_as(&mut import, choice, |run| {
        vec![run.said(0, damaged()), unvouched(run, 1)]
    })
    .await;
    assert_eq!(
        import.settled_titles().await,
        [(
            "00001".to_string(),
            DiscImportTitleState::Held,
            Some("OPTICAL_DISC_UNREADABLE".to_string())
        )]
    );
    import.wire.stop().await;
}

/// The mapping changes while the disc is read: the titles chosen last are
/// the ones that go on, under the answers given before.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_mapping_changed_during_the_read_is_the_one_that_applies() {
    let mut import = Import::inspected().await;
    let choice = mapped("00002", true, Some(OpticalExistingFiles::Replace));
    let queued = import.queue_as(choice).await.expect("the read starts");
    let run = import.run_of(queued).await;
    import
        .ctx
        .app
        .confirm_optical_import(&import.admin, IMPORT, vec![selected("00001")], None)
        .await
        .expect("the mapping changes");
    let words = vec![unvouched(&run, 0), unvouched(&run, 1)];
    finish_read(&mut import, &run, words).await;
    let titles = import.settled_titles().await;
    assert_eq!(titles.len(), 1);
    assert_eq!(titles[0].0, "00001");
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    import.wire.stop().await;
}

/// A film whose file is to be kept holds its title, and leaves the file
/// alone. The answer can still change, and the title then goes on.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_file_to_keep_holds_its_title_until_the_answer_changes() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Keep));
    read_as(&mut import, choice, |run| {
        vec![run.said(0, None), run.said(1, None)]
    })
    .await;
    assert_eq!(
        import.settled_titles().await,
        [(
            "00001".to_string(),
            DiscImportTitleState::Held,
            Some("OPTICAL_EXISTING_FILE_KEPT".to_string())
        )]
    );
    let kept = import._sources.path().join("Synthetic.Film.Disc.2024.mkv");
    assert_eq!(std::fs::read(&kept).expect("the film's file"), b"synthetic");

    let row = import
        .ctx
        .app
        .answer_optical_import(
            &import.admin,
            IMPORT,
            OpticalAnswersInput {
                accept_unvouched: false,
                existing_files: Some(OpticalExistingFiles::Replace),
            },
        )
        .await
        .expect("the answer changes");
    assert_eq!(row.answers.unvouched_accepted, None);
    let titles = import.settled_titles().await;
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    import.wire.stop().await;
}

/// Everything a start needs is looked at before the disc is read; what is
/// missing refuses it by its own reason, and leaves the import as it was.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_start_that_lacks_something_is_refused_and_starts_nothing() {
    let replace = || mapped("00001", true, Some(OpticalExistingFiles::Replace));
    let mut import = Import::inspected().await;
    import
        .assert_refused(
            mapped("00001", true, None),
            "OPTICAL_EXISTING_FILES_UNANSWERED",
            &[("titleIds", "00001")],
        )
        .await;

    // The worker encodes AV1 alone.
    let app = &import.ctx.app;
    let mut hevc = profile_draft("Synthetic HEVC");
    hevc.video.as_mut().expect("video").format = TranscodeVideoFormat::Hevc;
    let hevc = app
        .create_transcode_profile(&import.admin, hevc)
        .await
        .expect("profile created")
        .id;
    let profile = &import.quality_profile;
    app.set_quality_profile_transcoding(
        &import.admin,
        profile,
        Some((hevc, Some(TranscodeOriginal::Keep))),
    )
    .await
    .expect("the policy");
    import
        .assert_refused(
            replace(),
            "OPTICAL_PROFILE_NOT_ENCODABLE",
            &[
                ("transcodeProfile", "Synthetic HEVC"),
                ("videoFormat", TranscodeVideoFormat::Hevc.as_str()),
            ],
        )
        .await;
    import.quality_profile = "synthetic-gone".into();
    import
        .assert_refused(replace(), "OPTICAL_PROFILE_NOT_FOUND", &[])
        .await;
    import.wire.stop().await;
}

/// What the check says of a start of `import` with `choice`.
async fn check(import: &Import, choice: OpticalReadChoice) -> OpticalStartCheck {
    import
        .ctx
        .app
        .optical_start_check(
            &import.admin,
            IMPORT,
            &import.title,
            Some(&import.quality_profile),
            choice,
        )
        .await
        .expect("checked")
}

/// The check before the start says whether the chosen titles are transcoded
/// or remuxed, and what they take on the disc. A quality profile that names
/// no transcode profile has them remuxed, and its read starts and goes on by
/// itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_start_says_what_is_done_with_the_titles_and_one_that_only_copies_goes_on() {
    let mut import = Import::inspected().await;
    let choice = || mapped("00001", true, Some(OpticalExistingFiles::Replace));
    let encoded = check(&import, choice()).await;
    assert_eq!(encoded.refusal, None);
    let profile = encoded.transcode_profile.as_ref().expect("its profile");
    assert!(!profile.id.is_empty() && !profile.name.is_empty());
    assert_eq!(encoded.planned_work, Some(OpticalPlannedWork::Transcode));
    let clip = import
        .files
        .iter()
        .find(|(path, _)| *path == "BDMV/STREAM/00001.m2ts")
        .expect("the clip")
        .1
        .len() as u64;
    let bytes = encoded.chosen_titles_bytes.expect("the title's size");
    assert!(bytes > 0 && bytes <= clip, "{bytes} of {clip}");
    // Its worker's MakeMKV reads no titles alone: left to Scryer the whole
    // disc is read, as when the start asks for it.
    let whole = import
        .files
        .iter()
        .filter(|(path, _)| path.ends_with(".m2ts"))
        .map(|(_, data)| data.len() as u64)
        .sum::<u64>();
    let left_to_scryer = OpticalReadChoice {
        mode: None,
        ..choice()
    };
    for check in [&encoded, &check(&import, left_to_scryer).await] {
        assert_eq!(check.copy_mode, Some(OpticalCopyMode::WholeDisc));
        assert_eq!(check.read_bytes, Some(whole));
    }
    let titles_alone = OpticalReadChoice {
        mode: Some(OpticalCopyMode::SelectedTitles),
        ..choice()
    };
    let refused = check(&import, titles_alone).await;
    assert_eq!((refused.copy_mode, refused.read_bytes), (None, None));
    assert_eq!(
        refused.refusal.map(|refusal| refusal.code),
        Some("OPTICAL_TITLES_MODE_UNAVAILABLE")
    );

    import
        .ctx
        .app
        .set_quality_profile_transcoding(&import.admin, &import.quality_profile, None)
        .await
        .expect("no transcode profile");
    let copied = check(&import, choice()).await;
    assert_eq!(copied.refusal, None);
    assert_eq!(copied.planned_work, Some(OpticalPlannedWork::Remux));
    assert_eq!(copied.transcode_profile, None);
    assert_eq!(copied.chosen_titles_bytes, Some(bytes));
    let unmapped = check(&import, as_it_stands()).await;
    assert_eq!(unmapped.planned_work, Some(OpticalPlannedWork::Remux));
    assert_eq!(unmapped.chosen_titles_bytes, None);

    read_as(&mut import, choice(), |run| {
        vec![run.said(0, None), run.said(1, None)]
    })
    .await;
    let titles = import.settled_titles().await;
    assert_eq!(titles.len(), 1);
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    import.wire.stop().await;
}

/// A disc larger than the worker's scratch, or than Scryer's when the worker
/// has the room, is refused before it is read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_start_without_the_space_for_the_disc_is_refused() {
    let import = Import::inspected().await;
    let mut frame = navigation(&import.files);
    let manifest_end = 4 + u32::from_be_bytes(frame[..4].try_into().expect("length")) as usize;
    let mut entries: Vec<NavEntry> =
        serde_json::from_slice(&frame[4..manifest_end]).expect("the listing");
    // Together 64 TiB, each of a length a disc file may have.
    entries.extend((100..164).map(|clip| NavEntry {
        path: format!("BDMV/STREAM/{clip:05}.m2ts"),
        length: (1 << 40) - 1,
        blake3: None,
        unread: None,
    }));
    entries.sort_by(|a, b| a.path.cmp(&b.path));
    let manifest = serde_json::to_vec(&entries).expect("manifest");
    let payload = frame.split_off(manifest_end);
    let mut frame = (manifest.len() as u32).to_be_bytes().to_vec();
    frame.extend(manifest);
    frame.extend(payload);
    import.replace_navigation(&frame);
    let choice = || mapped("00001", true, Some(OpticalExistingFiles::Replace));
    import
        .assert_refused(choice(), "OPTICAL_WORKER_SCRATCH_INSUFFICIENT", &[])
        .await;

    let room = 1 << 50;
    let mut roomy = status(1, Vec::new());
    roomy.job = JobState::Idle;
    roomy.scratch.total_bytes = Some(room);
    roomy.scratch.free_bytes = Some(room);
    let heartbeat = Heartbeat {
        seq: import.beats + 1,
        status: roomy,
    };
    assert_eq!(
        call(
            &import.worker.send,
            &Route::Heartbeat,
            heartbeat.encode().unwrap()
        )
        .await,
        (204, None)
    );
    let worker = import.row().await.worker_id;
    wait_until("the worker's room to be known", || async {
        listed(&import.ctx, &import.admin, &worker)
            .await
            .worker
            .check_in
            .and_then(|check_in| check_in.scratch_free_bytes)
            == Some(room)
    })
    .await;
    import
        .assert_refused(choice(), "OPTICAL_SCRATCH_INSUFFICIENT", &[])
        .await;
    import.wire.stop().await;
}

/// The worker says its reader lacks something the read needs.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_start_no_reader_is_ready_for_is_refused_with_what_it_lacks() {
    for (kind, missing, code) in [
        (
            ReaderKind::FreeMkv,
            ReaderMissing::Keys,
            "OPTICAL_READER_KEYS_MISSING",
        ),
        (
            ReaderKind::MakeMkv,
            ReaderMissing::Registration,
            "OPTICAL_READER_REGISTRATION_REQUIRED",
        ),
    ] {
        let mut check_in = disc_worker();
        let optical = check_in.optical.as_mut().expect("optical");
        // Every reader lacks something, the last of them `missing`.
        optical.readers = [ReaderKind::FreeMkv, ReaderKind::MakeMkv]
            .map(|reader| Reader {
                kind: reader,
                version: Some("1".into()),
                ready: false,
                missing: if reader == kind {
                    missing
                } else {
                    ReaderMissing::Executable
                },
                registration: None,
                title_read: false,
                key_unused: false,
            })
            .to_vec();
        let import = Import::inspected_by(check_in).await;
        import
            .assert_refused(
                mapped("00001", true, Some(OpticalExistingFiles::Replace)),
                code,
                &[],
            )
            .await;
        import.wire.stop().await;
    }
}

/// While transcoding is paused the check says so, and the read starts.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_pause_is_said_before_the_start_and_does_not_refuse_it() {
    let mut import = Import::inspected().await;
    import
        .ctx
        .app
        .update_transcode_settings(
            &import.admin,
            scryer_application::transcoding::TranscodeSettings {
                paused: true,
                schedule: Default::default(),
            },
        )
        .await
        .expect("paused");
    let choice = mapped("00001", true, None);
    let check = import
        .ctx
        .app
        .optical_start_check(
            &import.admin,
            IMPORT,
            &import.title,
            Some(&import.quality_profile),
            choice,
        )
        .await
        .expect("checked");
    assert_eq!(check.warnings, [OpticalStartWarning::TranscodingPaused]);
    assert_eq!(check.titles_with_files, ["00001"]);
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Replace));
    let queued = import.queue_as(choice).await.expect("the read starts");
    import.run_of(queued).await;
    import.wire.stop().await;
}

/// The schedule the check reads is that of the worker that has the disc:
/// its own when it has one, else the instance's.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn the_schedule_said_before_the_start_is_the_reading_workers() {
    use scryer_application::transcoding::schedule::{TranscodeSchedule, TranscodeWindow};
    use scryer_application::transcoding::worker_schedule::{
        WorkerScheduleInput, WorkerScheduleMode,
    };
    use scryer_domain::ScheduleWeekday;

    let import = Import::inspected().await;
    // One hour of the day three days from now: shut whenever this runs.
    let week = [
        ScheduleWeekday::Monday,
        ScheduleWeekday::Tuesday,
        ScheduleWeekday::Wednesday,
        ScheduleWeekday::Thursday,
        ScheduleWeekday::Friday,
        ScheduleWeekday::Saturday,
        ScheduleWeekday::Sunday,
    ];
    let today = chrono::Datelike::weekday(&chrono::Local::now()).num_days_from_monday() as usize;
    let shut = TranscodeSchedule {
        windows: vec![TranscodeWindow {
            days: vec![week[(today + 3) % 7]],
            start_local: "12:00".into(),
            end_local: "13:00".into(),
        }],
    };
    let instance = async |schedule: TranscodeSchedule| {
        import
            .ctx
            .app
            .update_transcode_settings(
                &import.admin,
                scryer_application::transcoding::TranscodeSettings {
                    paused: false,
                    schedule,
                },
            )
            .await
            .expect("the instance schedule is saved");
    };
    let own = async |mode: WorkerScheduleMode, schedule: TranscodeSchedule| {
        let worker = import.row().await.worker_id;
        import
            .ctx
            .app
            .set_transcode_worker_schedule(
                &import.admin,
                &worker,
                WorkerScheduleInput { mode, schedule },
            )
            .await
            .expect("the worker's schedule is saved");
    };
    let warnings = async || {
        import
            .ctx
            .app
            .optical_start_check(
                &import.admin,
                IMPORT,
                &import.title,
                Some(&import.quality_profile),
                mapped("00001", true, None),
            )
            .await
            .expect("checked")
            .warnings
    };
    let outside = |warnings: &[OpticalStartWarning]| {
        matches!(
            warnings,
            [OpticalStartWarning::OutsideSchedule { opens_at: Some(at) }]
                if *at > chrono::Utc::now()
        )
    };

    assert_eq!(warnings().await, [], "nothing is scheduled");
    instance(shut.clone()).await;
    assert!(outside(&warnings().await), "it follows the instance");
    own(WorkerScheduleMode::Always, TranscodeSchedule::default()).await;
    assert_eq!(warnings().await, [], "it may always encode");
    instance(TranscodeSchedule::default()).await;
    own(WorkerScheduleMode::OwnWindows, shut).await;
    assert!(outside(&warnings().await), "its own windows are shut");
    import.wire.stop().await;
}

/// A read started again with nothing more said keeps the profile, the
/// mapping and the answers the import was started with.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_read_started_again_keeps_what_the_import_was_started_with() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Replace));
    let queued = import.queue_as(choice).await.expect("the read starts");
    let first = import.run_of(queued).await;
    let started = import
        .end(
            &first,
            PassEnd::PassUploadFailed,
            Vec::new(),
            KeptUse::default(),
            OpticalReadPhase::Failed,
        )
        .await;
    let queued = import
        .ctx
        .app
        .start_optical_import(
            &import.admin,
            IMPORT,
            &import.title,
            None,
            OpticalReadChoice {
                mode: Some(OpticalCopyMode::WholeDisc),
                titles: Vec::new(),
                answers: None,
            },
        )
        .await
        .map(job_of)
        .expect("the read starts again");
    let again = import.run_of(queued).await;
    let row = import.row().await;
    assert_eq!(
        row.quality_profile_id.as_deref(),
        Some(import.quality_profile.as_str())
    );
    assert_eq!(row.answers, started.answers);
    let words = vec![unvouched(&again, 0), unvouched(&again, 1)];
    finish_read(&mut import, &again, words).await;
    let titles = import.settled_titles().await;
    assert_eq!(titles[0].0, "00001");
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    import.wire.stop().await;
}

/// Accepting an unvouched read is offered as accepted when the import's
/// worker has MakeMKV with a registration, and what the operator answered is
/// never offered otherwise again.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_unvouched_read_is_offered_as_accepted_only_with_a_registration() {
    for (missing, registration, offered) in [
        (ReaderMissing::None, Registration::Core, true),
        (ReaderMissing::Registration, Registration::None, false),
    ] {
        let mut check_in = disc_worker();
        check_in
            .optical
            .as_mut()
            .expect("optical")
            .readers
            .push(Reader {
                kind: ReaderKind::MakeMkv,
                version: Some("1".into()),
                ready: offered,
                missing,
                registration: Some(registration),
                title_read: false,
                key_unused: false,
            });
        let import = Import::inspected_by(check_in).await;
        let answers = async |answered: Option<bool>| {
            let query = match answered {
                None => format!(
                    r#"{{ import: opticalImport(id: "{IMPORT}") {{ answers {{ acceptUnvouched acceptUnvouchedDefault }} }} }}"#
                ),
                Some(accept) => format!(
                    r#"mutation {{ import: answerOpticalImport(importId: "{IMPORT}", answers: {{ acceptUnvouched: {accept} }}) {{ answers {{ acceptUnvouched acceptUnvouchedDefault }} }} }}"#
                ),
            };
            let request = graphql_turbo::Request::new(query).data(import.admin.clone());
            let body =
                serde_json::to_value(import.ctx.schema.execute(request).await).expect("json");
            assert!(body["errors"].is_null(), "{body}");
            body["data"]["import"]["answers"].clone()
        };
        let stands = |accept: bool, offered: Option<bool>| serde_json::json!({ "acceptUnvouched": accept, "acceptUnvouchedDefault": offered });
        // Offered, and not accepted by itself.
        assert_eq!(answers(None).await, stands(false, Some(offered)));
        // Started with the other answer, then changed to each.
        let started = mapped("00001", !offered, Some(OpticalExistingFiles::Replace));
        import.queue_as(started).await.expect("the read starts");
        assert_eq!(answers(None).await, stands(!offered, None));
        for accept in [true, false] {
            assert_eq!(answers(Some(accept)).await, stands(accept, None));
            assert_eq!(answers(None).await, stands(accept, None));
        }
        import.wire.stop().await;
    }
}

/// The answers given with the first start stand through a failed attempt and
/// the pause, and the retry names nothing: it is checked and goes on under
/// them, and an unvouched title is not held.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn answers_stand_through_failed_attempts_and_the_retry_after_a_pause() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Replace));
    let queued = import.queue_as(choice).await.expect("the read starts");
    let started = import.row().await;
    assert!(started.answers.unvouched_accepted.is_some());
    let first = import.run_of(queued).await;
    import.deliver(&first, 0).await;
    let waiting = import
        .end(
            &first,
            PassEnd::PassReaderReadError,
            vec![unvouched(&first, 0)],
            KeptUse::default(),
            OpticalReadPhase::Queued,
        )
        .await;
    assert_eq!(waiting.answers, started.answers, "after a failed attempt");
    // Its waiting job is taken off the queue, and the one after it ends, so
    // that the pause finds no job of the read left.
    import
        .ctx
        .app
        .cancel_transcode_job(&import.admin, &first.job)
        .await
        .expect("taken off the queue");
    import.until(OpticalReadPhase::None).await;
    let queued = import.queue_as(as_it_stands()).await.expect("it starts");
    let second = import.run_of(queued).await;
    let failed = import
        .end(
            &second,
            PassEnd::PassUploadFailed,
            vec![unvouched(&second, 0)],
            KeptUse::default(),
            OpticalReadPhase::Failed,
        )
        .await;
    pause(&import, &second, &failed).await;
    let paused = import.row().await;
    assert_eq!(paused.read_phase, OpticalReadPhase::Paused);
    assert_eq!(paused.answers, started.answers, "while paused");
    assert_eq!(paused.quality_profile_id, started.quality_profile_id);
    assert_eq!(
        import.titles().await,
        [("00001".to_string(), DiscImportTitleState::Pending, None)]
    );

    let app = &import.ctx.app;
    let check = async || {
        app.optical_start_check(&import.admin, IMPORT, &import.title, None, as_it_stands())
            .await
            .expect("checked")
    };
    assert_eq!(check().await.refusal, None);
    assert_eq!(check().await.titles_with_files, ["00001"]);
    // An answer taken back is asked for again by the retry, which starts
    // nothing without it.
    let answer = async |existing_files| {
        let answers = OpticalAnswersInput {
            accept_unvouched: true,
            existing_files,
        };
        app.answer_optical_import(&import.admin, IMPORT, answers)
            .await
            .expect("answered")
    };
    answer(None).await;
    let code = "OPTICAL_EXISTING_FILES_UNANSWERED";
    assert_eq!(check().await.refusal.expect(code).code, code);
    let refused = import.queue_as(as_it_stands()).await.expect_err(code);
    assert_eq!(refused.validation_reason(), Some(code));
    assert_eq!(import.row().await.read_phase, OpticalReadPhase::Paused);
    answer(Some(OpticalExistingFiles::Replace)).await;
    let answered = import.row().await;

    let queued = import
        .start_with(&import.admin, IMPORT, None, as_it_stands())
        .await
        .expect("it retries");
    let again = import.run_of(queued).await;
    let running = import.row().await;
    assert_eq!(running.answers, answered.answers);
    assert_eq!(running.quality_profile_id, started.quality_profile_id);
    assert_eq!(import.deliver(&again, 0).await, [0_u32; 0]);
    import.deliver(&again, 1).await;
    let words = vec![unvouched(&again, 0), unvouched(&again, 1)];
    let kept = KeptUse {
        files: 1,
        damaged: 0,
        chunks_sent: 3,
        chunks_held: 1,
    };
    import
        .end(
            &again,
            PassEnd::PassDone,
            words,
            kept,
            OpticalReadPhase::Ready,
        )
        .await;
    let titles = import.settled_titles().await;
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    import.wire.stop().await;
}

/// A file two attempts differ on is not what was accepted ahead, though
/// MakeMKV read it: its title is held for it. A title whose film keeps its
/// file is held for that first, and for its read once the file may go.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn an_answer_given_ahead_never_covers_a_file_two_attempts_differ_on() {
    let mut import = Import::inspected().await;
    let choice = mapped("00001", true, Some(OpticalExistingFiles::Keep));
    read_as(&mut import, choice, |run| {
        let differs = AcceptedFile {
            reads_disagree: true,
            ..unvouched(run, 0)
        };
        vec![differs, unvouched(run, 1)]
    })
    .await;
    let held = |code: &str| {
        [(
            "00001".to_string(),
            DiscImportTitleState::Held,
            Some(code.to_string()),
        )]
    };
    assert_eq!(
        import.settled_titles().await,
        held("OPTICAL_EXISTING_FILE_KEPT")
    );
    import
        .ctx
        .app
        .answer_optical_import(
            &import.admin,
            IMPORT,
            OpticalAnswersInput {
                accept_unvouched: true,
                existing_files: Some(OpticalExistingFiles::Replace),
            },
        )
        .await
        .expect("the answer changes");
    assert_eq!(
        import.settled_titles().await,
        held("OPTICAL_READS_DISAGREE")
    );
    import
        .ctx
        .app
        .accept_optical_read(&import.admin, IMPORT, None)
        .await
        .expect("accepted");
    let titles = import.settled_titles().await;
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    import.wire.stop().await;
}

/// A worker whose MakeMKV also reads chosen titles alone.
fn worker_that_reads_titles() -> CheckIn {
    let mut check_in = disc_worker();
    let readers = &mut check_in.optical.as_mut().expect("optical").readers;
    readers.push(Reader {
        kind: ReaderKind::MakeMkv,
        title_read: true,
        ..readers[0].clone()
    });
    check_in
}

/// A start that needs the disc scanned is kept, scans it, and goes on with no
/// one asking again; the scan fails, so the whole disc is read.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_start_scans_the_disc_and_goes_on_by_itself() {
    let mut import = Import::inspected_by(worker_that_reads_titles()).await;
    let choice = OpticalReadChoice {
        mode: Some(OpticalCopyMode::SelectedTitles),
        ..mapped("00001", true, Some(OpticalExistingFiles::Replace))
    };
    let app = import.ctx.app.clone();
    let outcome = app
        .start_optical_import(
            &import.admin,
            IMPORT,
            &import.title,
            Some(&import.quality_profile),
            choice,
        )
        .await
        .expect("the start is kept");
    assert_eq!(outcome, OpticalStartOutcome::WaitsForScan);
    let waits = import.row().await;
    assert_eq!(
        waits.start_waiting.expect("it waits").mode,
        Some(OpticalCopyMode::SelectedTitles)
    );
    let drafts = app
        .optical_import_drafts(&import.admin, &[IMPORT.to_owned()])
        .await
        .expect("the drafts");
    let draft = &drafts[0].1;
    assert_eq!(draft.title_id.as_deref(), Some(import.title.as_str()));
    assert_eq!(draft.titles[0].disc_title_id, "00001");
    assert_eq!(draft.titles[0].state, OpticalDraftTitleState::Chosen);

    let (job, run) = loop {
        match import.control.next().await {
            Push::Pass { job, run, spec, .. } => {
                assert_eq!(
                    spec.kind,
                    scryer_interface_transcode_link::command::PassKind::DiscTitleScan
                );
                break (job, run);
            }
            Push::Job { .. } | Push::KeyFiles { .. } => {}
            other => panic!("expected the scan, got {other:?}"),
        }
    };
    // Its report has no list.
    let answer = call(
        &import.worker.send,
        &Route::Report {
            job: job.clone(),
            run,
        },
        report(PassEnd::PassDone),
    )
    .await;
    assert_eq!(answer, (204, None));
    wait_until("the read to be queued", || async {
        import.row().await.read_job_id.is_some()
    })
    .await;
    let row = import.row().await;
    assert_eq!(row.title_scan, OpticalTitleScan::Failed);
    assert_eq!(row.start_waiting, None);
    assert_eq!(row.copy_mode, OpticalCopyMode::WholeDisc);
    assert_eq!(row.attention_code, None);
    assert_eq!(
        row.answers.existing_files,
        Some(OpticalExistingFiles::Replace)
    );
    import.wire.stop().await;
}

/// One play item of a playlist is chosen: only the stretch of the clip it
/// plays is read, which needs neither MakeMKV's titles nor a scan. What its
/// reader vouched for is the title's, and its copy queues by itself.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn one_play_item_is_read_as_the_stretch_it_plays() {
    use scryer_interface_transcode_link::command::PassKind;
    use scryer_transcode_link::clip_ranges::{RangeOutcome, RangeResult};
    let mut check_in = worker_that_reads_titles();
    let optical = check_in.optical.as_mut().expect("optical");
    optical.clip_ranges = true;
    let mut import = Import::inspected_by(check_in).await;
    // A playlist of two items, the second the later half of the clip.
    let clip = stream_file(&import.files, "BDMV/STREAM/00001.m2ts");
    let packets = (clip.len() / 192) as u32;
    import.files.retain(|(path, _)| !path.ends_with(".clpi"));
    import.files.push((
        "BDMV/CLIPINF/00001.clpi",
        authored::clpi(packets, 65_536, &[(0, 0), (packets / 2, 32_768)]),
    ));
    import.files.push((
        "BDMV/PLAYLIST/00003.mpls",
        playlist(&[("00002", 0, 65_536), ("00001", 32_768, 65_536)]),
    ));
    import.files.push((
        "BDMV/CLIPINF/00002.clpi",
        authored::clpi(packets, 65_536, &[(0, 0)]),
    ));
    import.files.sort_by_key(|(path, _)| *path);
    import.replace_navigation(&navigation(&import.files));
    import
        .ctx
        .app
        .set_quality_profile_transcoding(&import.admin, &import.quality_profile, None)
        .await
        .expect("no transcode profile");

    let choice = || OpticalReadChoice {
        mode: None,
        ..mapped("00003.2", false, Some(OpticalExistingFiles::Replace))
    };
    let half = clip.len() as u64 / 2;
    let planned = check(&import, choice()).await;
    assert_eq!(planned.refusal, None);
    assert_eq!(planned.copy_mode, Some(OpticalCopyMode::SelectedTitles));
    assert_eq!(planned.read_bytes, Some(half));
    let queued = import.queue_as(choice()).await.expect("the read starts");
    // The read is measured against the stretch, not the whole disc.
    assert_eq!(import.row().await.total_bytes, half);
    let (run, merged) = loop {
        match import.control.next().await {
            Push::Pass { job, run, spec, .. } => {
                assert_eq!(job, queued);
                assert_eq!(spec.kind, PassKind::DiscRangeRead);
                let merged = spec
                    .range_read
                    .and_then(|read| read.merged())
                    .expect("stretches");
                break (run, merged);
            }
            Push::Job { .. } | Push::KeyFiles { .. } => {}
            other => panic!("expected the read, got {other:?}"),
        }
    };
    assert_eq!(merged.len(), 1);
    assert_eq!((merged[0].offset, merged[0].length), (half, half));
    let stretch = clip[half as usize..].to_vec();
    let run = Run {
        job: queued,
        run,
        files: vec![("BDMV/STREAM/00001.m2ts", stretch.clone())],
    };
    import.deliver(&run, 0).await;
    let report = PassReport {
        reader: Some(ReaderKind::MakeMkv),
        kept: Some(KeptUse {
            chunks_sent: 1,
            ..ALL_SENT
        }),
        ranges: vec![RangeResult::new(
            0,
            &merged[0],
            RangeOutcome::VouchedByReader,
        )],
        ..PassReport::decode(&report(PassEnd::PassDone)).expect("a report")
    };
    let answer = call(
        &import.worker.send,
        &Route::Report {
            job: run.job.clone(),
            run: run.run,
        },
        report.encode().expect("report"),
    )
    .await;
    assert_eq!(answer, (204, None));
    let row = import.until(OpticalReadPhase::Ready).await;
    assert_eq!(row.attention_code, None);
    assert_eq!(row.copy_mode, OpticalCopyMode::SelectedTitles);
    let titles = import.settled_titles().await;
    assert_eq!(titles.len(), 1);
    assert_eq!(titles[0].0, "00003.2");
    assert_ne!(titles[0].1, DiscImportTitleState::Held, "{titles:?}");
    let folder =
        scryer_application::optical::chosen_titles::titles_folder(&scratch(&import.ctx), IMPORT)
            .expect("the import's folder");
    let kept: Vec<_> = std::fs::read_dir(folder)
        .expect("the titles")
        .map(|entry| entry.expect("an entry").path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "m2ts")
        })
        .collect();
    assert_eq!(kept.len(), 1);
    assert!(std::fs::read(&kept[0]).expect("the stretch") == stretch);
    import.wire.stop().await;
}

fn stream_file(files: &[DiscFile], wanted: &str) -> Vec<u8> {
    let (_, bytes) = files
        .iter()
        .find(|(path, _)| *path == wanted)
        .expect("the clip");
    bytes.clone()
}

/// A disc in a drive waits until it has an import, and has one: inspecting it
/// again gives the import it has. A disc the worker says holds no video waits
/// for nothing, whatever its drive reads.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_disc_waits_until_its_one_import_is_made() {
    let import = Import::inspected().await;
    let (app, admin) = (&import.ctx.app, &import.admin);
    let waiting = async || {
        app.navigation_badge_counts(admin)
            .await
            .expect("the counts")
            .optical_discs_waiting_count
    };
    // An open import on the drive whose disc has another label went out of it;
    // one of the same label is of the disc that was put back in.
    for (label, count) in [
        ("Another disc", 1),
        ("Synthetic drive", 0),
        ("Another disc", 1),
    ] {
        sqlx::query("UPDATE optical_imports SET disc_label = ? WHERE id = ?")
            .bind(label)
            .bind(IMPORT)
            .execute(&import.ctx.db.pool)
            .await
            .expect("the disc's label");
        assert_eq!(waiting().await, count, "{label}");
    }
    let drives = app.optical_drives(admin).await.expect("the drives");
    let first = app
        .inspect_optical_disc(admin, &drives[0].id)
        .await
        .expect("inspected");
    assert_ne!(first, IMPORT);
    assert_eq!(waiting().await, 0);
    let again = app.inspect_optical_disc(admin, &drives[0].id).await;
    assert_eq!(again.expect("the same import"), first);
    let finished = app.finished_optical_imports(&drives).await.expect("read");
    assert!(finished.is_empty());
    import.wire.stop().await;

    let mut check_in = disc_worker();
    let optical = check_in.optical.as_mut().expect("optical");
    optical.drives[0].disc_kind = Some(DiscKind::AudioCd);
    let import = Import::inspected_by(check_in).await;
    let counts = import.ctx.app.navigation_badge_counts(&import.admin).await;
    assert_eq!(counts.expect("the counts").optical_discs_waiting_count, 0);
    import.wire.stop().await;
}

/// What is picked in an open import comes back with it, and a title taken
/// out is in no start until it is put back.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_title_taken_out_is_in_no_start() {
    let import = Import::inspected().await;
    let (app, admin) = (&import.ctx.app, &import.admin);
    let edit = |id: &str, state| OpticalDraftTitleEdit {
        disc_title_id: id.into(),
        state,
        episode_ids: Vec::new(),
        asked_for: None,
    };
    let of_one = check(&import, mapped("00001", false, None)).await;
    let mut both = mapped("00001", false, None);
    both.titles.push(selected("00002"));
    app.edit_optical_import_titles(
        admin,
        IMPORT,
        OpticalDraftOrigin::Operator,
        &[edit("00002", OpticalDraftTitleState::Removed)],
    )
    .await
    .expect("taken out");
    let without = check(&import, both.clone()).await;
    assert_eq!(without.chosen_titles_bytes, of_one.chosen_titles_bytes);
    // No suggestion puts it back.
    app.edit_optical_import_titles(
        admin,
        IMPORT,
        OpticalDraftOrigin::Suggested,
        &[edit("00002", OpticalDraftTitleState::Chosen)],
    )
    .await
    .expect("nothing changes");
    let drafts = app
        .optical_import_drafts(admin, &[IMPORT.to_owned()])
        .await
        .expect("the drafts");
    assert_eq!(drafts[0].1.titles[0].state, OpticalDraftTitleState::Removed);
    app.edit_optical_import_titles(
        admin,
        IMPORT,
        OpticalDraftOrigin::Operator,
        &[edit("00002", OpticalDraftTitleState::Undecided)],
    )
    .await
    .expect("put back");
    let with = check(&import, both).await;
    assert!(with.chosen_titles_bytes > of_one.chosen_titles_bytes);
    import.wire.stop().await;
}
