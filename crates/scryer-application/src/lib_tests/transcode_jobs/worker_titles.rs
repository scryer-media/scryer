//! Titles that the worker holding their disc makes and encodes in its own
//! scratch: Scryer plans from what that worker measured and receives encoded
//! pieces only.

use scryer_transcode_link::kept_title::{PhaseFound, StreamGrid, TitleFacts, TitleFile, TitleGrid};

use super::worker_copies::{
    FIRST_CLIP, HeldDisc, ID, SECOND_CLIP, TITLES, copied_to_scryer, held_disc_on, kept_names,
    says_it_makes, stretches_on, title_job, tree, without_encoders,
};
use super::*;
use crate::transcoding::jobs::disc::DiscStage;
use crate::transcoding::jobs::refusal::JobReason;
use crate::transcoding::jobs::worker_title::PassTitle;
use crate::transcoding::jobs::{DiscAppendFault, TranscodeJobStage, TranscodeSource};
use scryer_domain::DiscImportTitleState;

const ANALYSIS: u32 = scryer_media_types::ANALYSIS_REVISION;
const FILE: TitleFile = TitleFile {
    size: 9_000,
    blake3: [7; 32],
};

/// A held disc whose quality profile encodes, on a worker that can.
async fn encoding_disc() -> HeldDisc {
    encoding_disc_on(software_worker()).await
}

async fn encoding_disc_on(check_in: WorkerCheckIn) -> HeldDisc {
    let (mut f, imports, scratch) = disc_copy_fixture().await;
    f.app.services.config.transcode_assembler = Arc::new(ResumingAssembler);
    let profile = f.profile("Encode", TranscodeHardware::PreferGpu).await;
    f.app
        .services
        .config
        .transcode_profiles
        .set_quality_profile_transcoding(crate::transcode_profiles::QualityProfileTranscoding {
            quality_profile_id: "profile".into(),
            transcode_profile_id: profile,
            original: crate::transcode_profiles::TranscodeOriginal::Keep,
        })
        .await
        .expect("stored");
    let other = f.worker("Other", software_worker()).await;
    let holder = f.worker("Holder", check_in).await;
    says_it_makes(&f, &other, true, Some(ANALYSIS));
    says_it_makes(&f, &holder, true, Some(ANALYSIS));
    held_disc_on(f, imports, scratch, other, holder, |copy| copy).await
}

/// What the worker says of a title whose audio is Opus's to encode.
fn facts() -> TitleFacts {
    let mut details = AnalysisDetails {
        duration_seconds: Some(5_400.0),
        selected_video_id: Some("1".into()),
        ..analysed_source()
    };
    details.streams[0].metadata.id = Some("1".into());
    details.streams[0].metadata.field_order = Some("progressive".into());
    TitleFacts {
        file: FILE,
        analysis: serde_json::to_value(details).unwrap(),
        edges: vec![],
        grids: vec![StreamGrid {
            stream: 1,
            grid: TitleGrid {
                sample_rate: 48_000,
                spacing: 1_536,
                key_offset: 0,
                frame: 1_536,
                first_sample: 0,
            },
        }],
    }
}

fn made(facts: TitleFacts) -> TranscodePassEnd {
    TranscodePassEnd {
        title: Some(Box::new(facts)),
        ..pass_end(TranscodePassOutcome::Done, "PASS_DONE")
    }
}

impl HeldDisc {
    fn last_start(&self) -> (String, TranscodeStart) {
        let started = self.f.link.started.lock().unwrap();
        started.last().cloned().expect("a job was started")
    }

    /// The first title's job, given to the disc's worker to make its file.
    async fn making(&self) -> TranscodeJob {
        self.f.pass().await;
        let (worker, start) = self.last_start();
        assert_eq!(worker, self.holder);
        assert!(start.pass.builds_title());
        self.f.job(&start.job_id).await
    }

    async fn ended(&self, job: &TranscodeJob, end: TranscodePassEnd) -> TranscodeRunAnswer {
        let run = self.f.job(&job.id).await.run;
        self.f
            .app
            .transcode_pass_ended(&self.holder, &job.id, run, end)
            .await
            .expect("answered")
    }

    /// The first title's job, which its worker encodes from the file it made.
    async fn encoding(&self) -> TranscodeJob {
        let job = self.making().await;
        let answer = self.ended(&job, made(facts())).await;
        let job = self.f.job(&job.id).await;
        assert!(
            matches!(answer, TranscodeRunAnswer::Start { .. }),
            "{answer:?}: {:?} {:?} {:?}",
            job.reason,
            job.reason_facts,
            job.detail
        );
        job
    }

    /// Segment `segment` of the job's run, encoded by the worker and here.
    async fn segment(&self, job: &TranscodeJob, segment: u32) -> std::path::PathBuf {
        let run = self.f.job(&job.id).await.run;
        let folder = self.scratch.path().join(&job.id);
        std::fs::create_dir_all(&folder).unwrap();
        let path = folder.join(format!("r{run}-v{segment}.mkv"));
        std::fs::write(&path, b"synthetic segment").unwrap();
        let piece = TranscodePiece {
            run,
            segment: Some(segment),
            path: path.to_string_lossy().into_owned(),
            size: 17,
            crc: Some(7),
            item: None,
            blake3: None,
        };
        assert!(
            self.f
                .app
                .record_transcode_piece(&self.holder, &job.id, piece)
                .await
                .expect("recorded")
        );
        path
    }

    async fn reason(&self, job: &TranscodeJob) -> (TranscodeJobState, Option<String>) {
        let job = self.f.job(&job.id).await;
        let reason = job.reason.map(|reason| reason.code().to_string());
        (job.state, reason)
    }
}

fn stage(job: &TranscodeJob) -> DiscStage {
    job.disc.as_ref().expect("a disc's title").stage
}

/// The worker makes the title of its copy, and at once encodes that file as
/// planned from its own reading of it. No other worker is asked, and no byte
/// of the disc is in Scryer's folder.
#[tokio::test]
async fn a_title_is_made_and_encoded_where_its_disc_is() {
    let held = encoding_disc().await;
    let job = held.making().await;
    assert_eq!(stage(&job), DiscStage::Title);
    assert_eq!(
        TranscodeJobStage::of(&job),
        Some(TranscodeJobStage::Copying)
    );
    let (_, start) = held.last_start();
    let TranscodeSource::Kept(source) = &start.source else {
        panic!("not of the worker's copy: {:?}", start.source);
    };
    let recipe = source.title.as_ref().expect("how the title is made");
    assert_eq!(recipe.items, job.disc.as_ref().unwrap().items);

    let answer = held.ended(&job, made(facts())).await;
    let TranscodeRunAnswer::Start {
        job_id,
        run,
        pass,
        mapped,
        source: encoded,
    } = answer
    else {
        panic!("the encode does not start: {answer:?}");
    };
    assert_eq!((job_id.as_str(), run), (job.id.as_str(), 2));
    assert_eq!(encoded, start.source, "the same source, under one lease");
    assert!(mapped.is_none());
    assert!(pass.video.is_some() && pass.resume.is_none());
    let Some(PassTitle::Use(title)) = &pass.title else {
        panic!("not of the title's file: {:?}", pass.title);
    };
    assert_eq!((title.file, title.phases.len()), (FILE, 0));
    let job = held.f.job(&job.id).await;
    assert_eq!(stage(&job), DiscStage::Encode);
    assert_eq!(
        TranscodeJobStage::of(&job),
        Some(TranscodeJobStage::Encoding)
    );
    assert_eq!(job.source_size, FILE.size);
    assert_eq!(job.worker_id.as_deref(), Some(held.holder.as_str()));
    assert!(held.f.link.started_on(&job.id).len() == 1);
    assert!(!tree(&held.scratch).exists());
}

/// Read, made and encoded on one machine: a chosen title's stretches stay on
/// the worker that read them, and one start of its job makes the title there
/// and encodes it. Scryer gives out no bytes of it, asks for no copy, and has
/// nothing of it until encoded segments come.
#[tokio::test]
async fn a_chosen_title_is_read_made_and_encoded_with_nothing_sent_between() {
    let mut read = running_ranges_read_leaving(scryer_domain::OpticalDiscPlace::Worker).await;
    read.encodes_titles().await;
    read.f.app.services.config.transcode_assembler = Arc::new(ResumingAssembler);
    let other = read.f.worker("Other", software_worker()).await;
    let length = read.clip.len() as u64;
    let mut report = read.titles_report(&[(TITLES[0], None), (TITLES[1], None)]);
    let held = [
        (0, FIRST_CLIP, length, "aa"),
        (1, SECOND_CLIP, length, "bb"),
    ];
    report.held = Some(stretches_on(&read.worker, &held));
    read.end(TranscodePassOutcome::Done, "PASS_DONE", None, report)
        .await;
    for worker in [&read.worker, &other] {
        says_it_makes(&read.f, worker, true, Some(ANALYSIS));
    }
    let queued = title_job(&read.f.app, &read, TITLES[0]).await;
    assert_eq!(stage(&queued), DiscStage::Title);
    let nothing_here = |job: &TranscodeJob| {
        assert!(job.ledger.pieces.is_empty());
        assert_eq!(job.disc.as_ref().unwrap().appended, 0);
        assert_eq!(kept_names(&read), ["arrived.json"]);
        assert!(!read.scratch.path().join(&job.id).exists());
    };

    read.f.pass().await;
    let start = read.f.started().pop().expect("the title's job");
    assert_eq!(start.job_id, queued.id);
    assert!(start.pass.builds_title() && start.pass.remux.is_none());
    assert!(matches!(start.source, TranscodeSource::Kept(_)));
    let making = read.f.job(&queued.id).await;
    nothing_here(&making);

    let answer = read
        .f
        .app
        .transcode_pass_ended(&read.worker, &queued.id, making.run, made(facts()))
        .await
        .expect("answered");
    let TranscodeRunAnswer::Start { pass, source, .. } = answer else {
        panic!("the encode does not follow at once: {answer:?}");
    };
    assert!(pass.video.is_some() && pass.remux.is_none());
    assert!(matches!(pass.title, Some(PassTitle::Use(_))));
    assert_eq!(source, start.source, "still the worker's own copy");
    let encoding = read.f.job(&queued.id).await;
    assert_eq!(stage(&encoding), DiscStage::Encode);
    assert_eq!(encoding.state, TranscodeJobState::Running);
    assert_eq!(encoding.job_run_id, making.job_run_id, "one run is shown");
    nothing_here(&encoding);

    // The first bytes of the title to come are encoded ones.
    let piece = TranscodePiece {
        run: encoding.run,
        segment: Some(0),
        path: read
            .scratch
            .path()
            .join("synthetic.mkv")
            .to_string_lossy()
            .into_owned(),
        size: 17,
        crc: Some(7),
        item: None,
        blake3: None,
    };
    assert!(
        read.f
            .app
            .record_transcode_piece(&read.worker, &queued.id, piece.clone())
            .await
            .expect("recorded")
    );
    read.f.pass().await;
    let job = read.f.job(&queued.id).await;
    assert_eq!(job.ledger.pieces, [piece]);
    assert_eq!(stage(&job), DiscStage::Encode);
    let started = read.f.link.started_on(&queued.id);
    assert_eq!(started, [(read.worker.clone(), making.run)], "one start");
}

/// The worker lets go of the job after a segment came: the next run encodes
/// from the one after it, on the same worker and of the same file, and says
/// where it takes the audio's decoder to start, which only the worker can
/// tell. What came is neither dropped nor made again.
#[tokio::test]
async fn a_stopped_encode_goes_on_after_the_pieces_that_came() {
    let held = encoding_disc().await;
    let job = held.encoding().await;
    let first = held.segment(&job, 0).await;
    let run_id = held.f.job(&job.id).await.job_run_id.unwrap();
    held.f
        .app
        .pause_job_run(&held.f.admin, &run_id)
        .await
        .expect("paused");
    held.f
        .app
        .resume_job_run(&held.f.admin, &run_id)
        .await
        .expect("resumed");
    held.f.pass().await;
    let (worker, start) = held.last_start();
    assert_eq!((&worker, &start.job_id), (&held.holder, &job.id));
    let resume = start.pass.resume.as_ref().expect("it goes on");
    assert_eq!(resume.first_segment, 1, "the piece that came is not made");
    let Some(PassTitle::Use(title)) = &start.pass.title else {
        panic!("not of the title's file: {:?}", start.pass.title);
    };
    assert_eq!(title.file, FILE);
    let running = held.f.job(&job.id).await;
    assert_eq!(running.confirmed_segments, 1);
    assert!(first.exists());
}

/// The file made again after a restart is another one: its pieces would not
/// join, so the title stops with that reason and nothing is encoded over
/// them.
#[tokio::test]
async fn a_title_made_again_differently_is_stopped() {
    let held = encoding_disc().await;
    let job = held.encoding().await;
    held.segment(&job, 0).await;
    let answer = held
        .ended(&job, pass_end(TranscodePassOutcome::TitleChanged, "PASS"))
        .await;
    assert!(matches!(answer, TranscodeRunAnswer::Drop { .. }));
    assert_eq!(
        held.reason(&job).await,
        (
            TranscodeJobState::Failed,
            Some(JobReason::DiscTitleChanged.code().to_string())
        )
    );
    held.f.pass().await;
    assert_eq!(held.f.link.started_on(&job.id).len(), 1, "not run again");
    let code = JobReason::DiscTitleChanged.code().to_string();
    assert_eq!(
        held.titles().await[0],
        (DiscImportTitleState::Failed, Some(code)),
        "the import says why, and can be retried"
    );
}

/// The worker has no room for the title's file: the title waits, with that
/// reason and no failed run, and is tried again after a time.
#[tokio::test]
async fn a_title_waits_for_room_on_its_worker() {
    let held = encoding_disc().await;
    let job = held.making().await;
    held.ended(&job, pass_end(TranscodePassOutcome::TitleNoRoom, "PASS"))
        .await;
    let queue = held.f.app.transcode_queue();
    let now = queue.now();
    queue.set_schedule_now(now);
    let started = held.f.link.started_on(&job.id).len();
    held.f.pass().await;
    let waiting = held.f.job(&job.id).await;
    assert_eq!(
        (waiting.state, waiting.failed_runs),
        (TranscodeJobState::Queued, 0)
    );
    assert_eq!(
        held.f.waiting_for(&job).await.as_deref(),
        Some(JobReason::WaitingForWorkerScratch.code())
    );
    assert_eq!(held.f.link.started_on(&job.id).len(), started);

    // The other title, which the worker took meanwhile, is out of the way.
    let (_, other) = held.last_start();
    assert_ne!(other.job_id, job.id, "the jobs behind it go on");
    let other = held.f.job(&other.job_id).await;
    held.ended(&other, pass_end(TranscodePassOutcome::TitleChanged, "PASS"))
        .await;
    queue.set_schedule_now(now + chrono::Duration::minutes(6));
    held.f.pass().await;
    assert_eq!(held.f.link.started_on(&job.id).len(), started + 1);
}

/// A worker that says it has too little free is not asked to make a title.
/// What it keeps of other reads counts as room.
#[tokio::test]
async fn a_title_is_not_started_where_it_does_not_fit() {
    let held = encoding_disc_on(WorkerCheckIn {
        scratch_free_bytes: Some(1),
        ..software_worker()
    })
    .await;
    held.f.pass().await;
    assert!(held.f.started().is_empty());
    let job = held.job_of(TITLES[0]).await;
    assert_eq!(
        held.f.waiting_for(&job).await.as_deref(),
        Some(JobReason::WaitingForWorkerScratch.code())
    );
}

/// The play items do not join: the title is held with what the join found,
/// as when Scryer joins them itself.
#[tokio::test]
async fn a_title_that_does_not_join_is_held_as_scryers_own_would_be() {
    for (fault, reason) in [
        (
            DiscAppendFault::SeamCheck,
            refusal::JobReason::DiscSeamCheckFailed.code(),
        ),
        (
            DiscAppendFault::DolbyVision,
            refusal::JobReason::DiscDolbyVisionNotCarried.code(),
        ),
        (
            DiscAppendFault::Tracks,
            refusal::JobReason::DiscTrackMismatch.code(),
        ),
    ] {
        let held = encoding_disc().await;
        let job = held.making().await;
        held.ended(
            &job,
            pass_end(TranscodePassOutcome::TitleJoinFailed(fault), "PASS"),
        )
        .await;
        assert_eq!(
            held.reason(&job).await,
            (TranscodeJobState::Failed, Some(reason.to_string()))
        );
    }
}

/// Facts that name no video to plan from end the title.
#[tokio::test]
async fn a_title_its_worker_could_not_read_is_held() {
    let silent = serde_json::to_value(AnalysisDetails::default()).unwrap();
    for analysis in [silent, serde_json::json!({ "streams": "none" })] {
        let held = encoding_disc().await;
        let job = held.making().await;
        held.ended(
            &job,
            made(TitleFacts {
                analysis,
                ..facts()
            }),
        )
        .await;
        assert_eq!(
            held.reason(&job).await,
            (
                TranscodeJobState::Failed,
                Some(refusal::JobReason::SourceNotAnalyzed.code().to_string())
            )
        );
    }
}

/// The worker finds that a decoder starts elsewhere than the run took it to:
/// the run is planned again by that, and none is counted failed. A second
/// end that says nothing new is a failed pass, so it cannot go on for ever.
#[tokio::test]
async fn a_run_is_planned_again_by_where_a_decoder_starts() {
    let held = encoding_disc().await;
    let job = held.encoding().await;
    held.segment(&job, 0).await;
    held.segment(&job, 1).await;
    let side = format!("r{}-side.part", held.f.job(&job.id).await.run);
    std::fs::write(held.scratch.path().join(&job.id).join(side), b"side").unwrap();
    let run_id = held.f.job(&job.id).await.job_run_id.unwrap();
    let app = &held.f.app;
    app.pause_job_run(&held.f.admin, &run_id)
        .await
        .expect("paused");
    app.resume_job_run(&held.f.admin, &run_id)
        .await
        .expect("resumed");
    held.f.pass().await;
    let (_, start) = held.last_start();
    let Some(PassTitle::Use(title)) = &start.pass.title else {
        panic!("not of the title's file: {:?}", start.pass.title);
    };
    let [check] = title.phases.as_slice() else {
        panic!("one encoded track, one check: {:?}", title.phases);
    };
    let found = vec![PhaseFound::At {
        key_offset: check.key_offset + 512,
    }];
    let phase_end = || TranscodePassEnd {
        phases: found.clone(),
        ..pass_end(TranscodePassOutcome::AudioPhase, "PASS_AUDIO_PHASE")
    };
    let answer = held.ended(&job, phase_end()).await;
    let TranscodeRunAnswer::Start { pass, .. } = answer else {
        panic!("the run is not planned again: {answer:?}");
    };
    let Some(PassTitle::Use(again)) = &pass.title else {
        panic!("not of the title's file: {:?}", pass.title);
    };
    assert_eq!(again.phases[0].key_offset, check.key_offset + 512);
    assert_eq!(pass.resume.expect("it goes on").first_segment, 2);
    assert_eq!(held.f.job(&job.id).await.failed_runs, 0);

    held.ended(&job, phase_end()).await;
    assert_eq!(held.f.job(&job.id).await.failed_runs, 1);
}

/// A worker that holds the disc but does not make titles, or says of them
/// what this Scryer does not read, copies them to Scryer as before.
#[tokio::test]
async fn a_worker_that_cannot_make_titles_copies_them_to_scryer() {
    for analysis in [None, Some(ANALYSIS + 1)] {
        let held = encoding_disc().await;
        says_it_makes(&held.f, &held.holder, true, analysis);
        held.f.pass().await;
        let (worker, start) = held.last_start();
        assert_eq!(worker, held.holder);
        assert!(start.pass.remux.is_some() && start.pass.title.is_none());
        assert_eq!(stage(&held.f.job(&start.job_id).await), DiscStage::Remux);
    }
}

/// The title turned out to need more than its worker's encoder does (its
/// source is deeper than the profile's least needs say): Scryer copies the
/// title, for a worker that can.
#[tokio::test]
async fn a_title_its_worker_cannot_encode_goes_to_scryer() {
    let mut held = encoding_disc().await;
    held.f.app.services.config.transcode_assembler = Arc::new(DiscAssembler::default());
    held.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    let job = held.making().await;
    // Its encoder is gone since.
    held.f
        .report_as(
            &held.holder,
            WorkerCheckIn {
                ffmpeg: ffmpeg_with(&[]),
                ..software_worker()
            },
            listed_capabilities(&software_worker(), &[8, 10]),
        )
        .await;
    let answer = held.ended(&job, made(facts())).await;
    assert!(matches!(answer, TranscodeRunAnswer::Drop { .. }));
    let job = held.f.job(&job.id).await;
    assert_eq!(
        (stage(&job), job.state, job.failed_runs),
        (DiscStage::Remux, TranscodeJobState::Queued, 0)
    );
    assert!(job.disc.unwrap().worker_title.is_none());
    held.f.pass().await;
    let (worker, start) = held.last_start();
    assert_eq!(worker, held.holder, "it alone has the disc");
    assert!(start.pass.remux.is_some());

    // Once Scryer has the title, the other worker encodes it from there.
    let copied = copied_to_scryer(&held.f, held.scratch.path(), &held.holder, &job.id).await;
    held.f.pass().await;
    let started = held.f.link.started_on(&job.id);
    assert_eq!(started.last().map(|(worker, _)| worker), Some(&held.other));
    let mut sources = held.f.started().into_iter();
    let encode = sources.rfind(|start| start.job_id == job.id);
    assert!(
        matches!(encode.unwrap().source, TranscodeSource::File { path, .. } if path.to_string_lossy() == copied.source_path)
    );
}

/// The machine with the drive cannot encode, but copies titles: what it read
/// stays there, it copies the chosen title once without making it for itself
/// first, and another worker encodes that title from Scryer. Of the disc only
/// the title crosses.
#[tokio::test]
async fn a_title_its_reader_cannot_encode_is_copied_there_and_encoded_elsewhere() {
    use scryer_domain::{OpticalDiscPlace, OpticalDiscType, OpticalImport, OpticalPlace};
    let mut read = running_ranges_read_leaving(OpticalDiscPlace::Worker).await;
    read.encodes_titles().await;
    read.f.app.services.config.transcode_assembler = Arc::new(DiscAssembler::default());
    let reader = without_encoders();
    let capabilities = listed_capabilities(&reader, &[]);
    read.f.report_as(&read.worker, reader, capabilities).await;
    let optical = read.f.job("read-job").await.optical.expect("the read");
    let length = read.clip.len() as u64;
    let mut report = read.titles_report(&[(TITLES[0], None), (TITLES[1], None)]);
    let held = [
        (0, FIRST_CLIP, length, "aa"),
        (1, SECOND_CLIP, length, "bb"),
    ];
    report.held = Some(stretches_on(&read.worker, &held));
    read.end(TranscodePassOutcome::Done, "PASS_DONE", None, report)
        .await;
    let encoder = read.f.worker("Encoder", software_worker()).await;
    for worker in [&read.worker, &encoder] {
        says_it_makes(&read.f, worker, true, Some(ANALYSIS));
    }
    let queued = title_job(&read.f.app, &read, TITLES[0]).await;

    // Such a read is left where it was made.
    let import = OpticalImport::navigating(
        "synthetic-import".into(),
        read.f.admin.id.clone(),
        read.worker.clone(),
        "drive-1".into(),
        Utc::now(),
    );
    let profile = queued.plan.profile.profile(queued.queued_at);
    let place = read
        .f
        .app
        .optical_disc_place(&import, OpticalDiscType::BluRay, &profile, true, &optical)
        .await
        .expect("decided");
    assert_eq!(place, OpticalPlace::WORKER);

    read.f.pass().await;
    let start = read.f.started().pop().expect("the title's job");
    assert_eq!(start.job_id, queued.id);
    assert!(start.pass.remux.is_some() && start.pass.title.is_none());
    let TranscodeSource::Kept(source) = &start.source else {
        panic!("not of the reader's copy: {:?}", start.source);
    };
    assert_eq!(source.copy.read, "synthetic-read");
    let copying = read.f.job(&queued.id).await;
    assert_eq!(stage(&copying), DiscStage::Remux);
    assert_eq!(
        TranscodeJobStage::of(&copying),
        Some(TranscodeJobStage::Copying)
    );

    let copied = copied_to_scryer(&read.f, read.scratch.path(), &read.worker, &queued.id).await;
    read.f.pass().await;
    let runs = read.f.link.started_on(&queued.id);
    let ((last, _), copies) = runs.split_last().expect("the encode");
    assert_eq!(last, &encoder);
    assert!(copies.iter().all(|(worker, _)| *worker == read.worker));
    let starts = read.f.started();
    let encode = starts.iter().rfind(|start| start.job_id == queued.id);
    let encode = encode.expect("the encode");
    assert!(encode.pass.video.is_some() && encode.pass.title.is_none());
    assert!(
        matches!(&encode.source, TranscodeSource::File { path, .. } if path.to_string_lossy() == copied.source_path),
        "read from Scryer: {:?}",
        encode.source
    );
    let encoding = read.f.job(&queued.id).await;
    assert_eq!(
        TranscodeJobStage::of(&encoding),
        Some(TranscodeJobStage::Encoding)
    );
    assert_eq!(kept_names(&read), ["arrived.json"], "no clip came");
}

/// A reader that only copies titles leaves, or its copy of a title fails for
/// good or is cancelled: what it read stays its own and is asked for again
/// when the title is retried, and no other worker is asked for the copy.
#[tokio::test]
async fn a_copy_that_does_not_end_well_leaves_the_read_for_a_retry() {
    use crate::optical::held_copy;
    for cancelled in [false, true] {
        let held = encoding_disc_on(without_encoders()).await;
        let kept = || held_copy::read_blocking(held.scratch.path(), ID).expect("still held");
        let before = kept();
        held.f.pass().await;
        let (worker, start) = held.last_start();
        assert_eq!(worker, held.holder);
        assert!(start.pass.remux.is_some() && start.pass.title.is_none());
        let id = start.job_id;
        assert_eq!(held.job_of(TITLES[0]).await.id, id);

        // It drops out and comes back: nothing is counted against the title.
        let queue = held.f.app.transcode_queue();
        queue.set_worker_away_limit(Duration::ZERO);
        held.f.link.disconnect(&held.holder);
        held.f.pass().await;
        let waiting = held.f.job(&id).await;
        assert_eq!(
            (waiting.state, waiting.failed_runs, stage(&waiting)),
            (TranscodeJobState::Queued, 0, DiscStage::Remux)
        );
        held.f.link.connect(&held.holder);
        held.f.pass().await;
        let running = held.f.job(&id).await;
        assert_eq!(running.state, TranscodeJobState::Running);

        let ended = if cancelled {
            held.f
                .app
                .cancel_transcode_job(&held.f.admin, &id)
                .await
                .expect("cancelled");
            TranscodeJobState::Cancelled
        } else {
            for _ in 0..MAX_RUNS {
                held.ended(&running, pass_end(TranscodePassOutcome::Failed, "PASS"))
                    .await;
            }
            TranscodeJobState::Failed
        };
        assert_eq!(held.f.job(&id).await.state, ended);
        assert_eq!(kept(), before);
        assert!(held.f.link.optical_released.lock().unwrap().is_empty());

        held.f
            .app
            .retry_optical_titles(&held.f.admin, ID, Some(TITLES[0]))
            .await
            .expect("tried again");
        let again = held.job_of(TITLES[0]).await;
        assert_ne!(again.id, id);
        let disc = again.disc.expect("a disc's title");
        assert_eq!(disc.worker_copy.expect("held").read, before.read);
        assert_eq!(kept(), before);
        let started = held.f.link.started.lock().unwrap();
        assert!(started.iter().all(|(worker, _)| *worker == held.holder));
    }
}

/// The pause switch stops the encode and a title waits for the schedule of
/// the worker with its disc, though another worker's is open.
#[tokio::test]
async fn a_title_follows_the_schedule_of_its_worker_and_the_pause_switch() {
    use crate::transcoding::schedule::{TranscodeSchedule, TranscodeWindow};
    use crate::transcoding::worker_schedule::{WorkerScheduleInput, WorkerScheduleMode};
    use chrono::TimeZone;
    let held = encoding_disc().await;
    let at = |hour| {
        chrono::Local
            .with_ymd_and_hms(2026, 1, 14, hour, 0, 0)
            .single()
            .expect("the time exists once")
            .with_timezone(&Utc)
    };
    let app = &held.f.app;
    app.transcode_queue().set_schedule_now(at(12));
    let evenings = WorkerScheduleInput {
        mode: WorkerScheduleMode::OwnWindows,
        schedule: TranscodeSchedule {
            windows: vec![TranscodeWindow {
                days: vec![scryer_domain::ScheduleWeekday::Wednesday],
                start_local: "18:00".into(),
                end_local: "22:00".into(),
            }],
        },
    };
    app.set_transcode_worker_schedule(&held.f.admin, &held.holder, evenings)
        .await
        .expect("saved");
    held.f.pass().await;
    assert!(held.f.started().is_empty());
    let first = held.job_of(TITLES[0]).await;
    assert_eq!(
        held.f.waiting_for(&first).await.as_deref(),
        Some(refusal::JobReason::WaitingForSchedule.code())
    );

    app.transcode_queue().set_schedule_now(at(19));
    let job = held.encoding().await;
    held.segment(&job, 0).await;
    app.update_transcode_settings(
        &held.f.admin,
        TranscodeSettings {
            paused: true,
            ..TranscodeSettings::default()
        },
    )
    .await
    .expect("saved");
    held.f.pass().await;
    assert!(held.f.link.was_stopped(&held.holder, &job.id));
    assert_eq!(
        held.reason(&job).await,
        (
            TranscodeJobState::Paused,
            Some(refusal::JobReason::PausedByPauseSwitch.code().to_string())
        )
    );
    app.update_transcode_settings(&held.f.admin, TranscodeSettings::default())
        .await
        .expect("saved");
    held.f.pass().await;
    let (_, start) = held.last_start();
    assert_eq!(start.job_id, job.id);
    assert_eq!(start.pass.resume.expect("it goes on").first_segment, 1);
}
