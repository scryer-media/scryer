//! The transcode queue: jobs queued, shown in activity, given to workers,
//! paused, cancelled and ended, against in-memory stores and a recording
//! stand-in for the worker link. Each dispatch pass is run by the test, so
//! nothing races a background dispatcher.

use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};
use std::time::Duration;

use chrono::Utc;
use scryer_media_types::{AnalysisDetails, StreamDetail, StreamKind};

use super::*;
use crate::transcode_profiles::tests::{simple_audio, simple_video};
use crate::transcode_profiles::{TranscodeEncoder, TranscodeHardware, TranscodeProfileDraft};
use crate::transcoding::TranscodeSettings;
use crate::transcoding::jobs::plan::PlannedEncoder;
use crate::transcoding::jobs::{
    InMemoryTranscodeJobRepository, MAX_RUNS, TranscodeJob, TranscodeJobFailure,
    TranscodeJobFilter, TranscodeJobQuery, TranscodeJobRepository, TranscodeJobState,
    TranscodePassEnd, TranscodePassOutcome, TranscodePiece, TranscodeRunAnswer, TranscodeStart,
    refusal,
};
use crate::transcoding::workers::capabilities::{
    WorkerFfmpegCapabilities, WorkerVideoEncoderDetail,
};
use crate::transcoding::workers::check_in::WorkerFfmpeg;
use crate::transcoding::workers::{
    FfmpegSource, InMemoryTranscodeWorkerRepository, LINK_PROTOCOL_VERSION, LiveTranscodeWorker,
    MIN_FFMPEG_RELEASE, TranscodeWorkerConnections, WorkerCapabilities, WorkerCheckIn,
    WorkerProtocolRange,
};

/// Stands in for the worker link: which workers are connected, and what
/// Scryer told them.
#[derive(Default)]
struct RecordingLink {
    live: StdMutex<HashMap<String, LiveTranscodeWorker>>,
    started: StdMutex<Vec<(String, TranscodeStart)>>,
    stopped: StdMutex<Vec<(String, String)>>,
    /// The answer the next trial waits for; a trial with none set passes.
    trial_answer: StdMutex<Option<TrialAnswer>>,
    /// Rung when a trial reaches the link.
    trial_reached: tokio::sync::Notify,
}

type TrialAnswer = tokio::sync::oneshot::Receiver<
    Result<scryer_transcode_command::TrialEnd, crate::transcoding::trials::TrialUnavailable>,
>;

#[async_trait::async_trait]
impl TranscodeWorkerConnections for RecordingLink {
    async fn end_connections(&self, worker_id: &str) {
        self.live.lock().unwrap().remove(worker_id);
    }

    fn live(&self) -> HashMap<String, LiveTranscodeWorker> {
        self.live.lock().unwrap().clone()
    }

    fn start_transcode_job(&self, worker_id: &str, start: &TranscodeStart) -> bool {
        self.started
            .lock()
            .unwrap()
            .push((worker_id.to_string(), start.clone()));
        true
    }

    fn stop_transcode_job(&self, worker_id: &str, job_id: &str) {
        self.stopped
            .lock()
            .unwrap()
            .push((worker_id.to_string(), job_id.to_string()));
    }

    async fn run_trial(
        &self,
        _worker_id: &str,
        _trial_id: &str,
        _spec: &scryer_transcode_command::TrialSpec,
        _deadline: Duration,
    ) -> Result<scryer_transcode_command::TrialEnd, crate::transcoding::trials::TrialUnavailable>
    {
        let answer = self.trial_answer.lock().unwrap().take();
        self.trial_reached.notify_one();
        match answer {
            Some(answer) => answer.await.unwrap_or(Err(
                crate::transcoding::trials::TrialUnavailable::LinkDropped,
            )),
            None => Ok(trial_passed()),
        }
    }
}

fn trial_passed() -> scryer_transcode_command::TrialEnd {
    scryer_transcode_command::TrialEnd::Passed {
        frames: Some(48),
        out_time_us: Some(2_000_000),
    }
}

impl RecordingLink {
    fn connect(&self, worker_id: &str) {
        self.live.lock().unwrap().insert(
            worker_id.to_string(),
            LiveTranscodeWorker {
                last_seen_at: Utc::now(),
                status: None,
                trials: true,
            },
        );
    }

    fn disconnect(&self, worker_id: &str) {
        self.live.lock().unwrap().remove(worker_id);
    }

    fn started_on(&self, job_id: &str) -> Vec<(String, u32)> {
        self.started
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, start)| start.job_id == job_id)
            .map(|(worker, start)| (worker.clone(), start.run))
            .collect()
    }

    fn was_stopped(&self, worker_id: &str, job_id: &str) -> bool {
        self.stopped
            .lock()
            .unwrap()
            .iter()
            .any(|(worker, job)| worker == worker_id && job == job_id)
    }
}

/// The in-memory job store, counting every write.
#[derive(Default)]
struct CountingJobs {
    inner: InMemoryTranscodeJobRepository,
    writes: AtomicUsize,
    ledger_writes: AtomicUsize,
    /// Each job update as it was written: whether it held the joined file's
    /// digest, how many pieces its ledger held, and whether every one of
    /// those pieces was still on disk at that moment.
    updates: StdMutex<Vec<(String, bool, usize, bool)>>,
    /// The limit of each read of the waiting jobs.
    waiting_limits: StdMutex<Vec<usize>>,
    /// Set them and the read of the open jobs, the write of run ids, or a
    /// job update fails, as a store that is locked or unreachable would.
    fail_list_open: AtomicBool,
    fail_set_job_run_ids: AtomicBool,
    fail_update: AtomicBool,
}

impl CountingJobs {
    fn writes(&self) -> usize {
        self.writes.load(AtomicOrdering::SeqCst)
    }

    fn wrote(&self) {
        self.writes.fetch_add(1, AtomicOrdering::SeqCst);
    }

    fn refused(flag: &AtomicBool) -> AppResult<()> {
        if flag.load(AtomicOrdering::SeqCst) {
            return Err(AppError::Repository("synthetic store failure".into()));
        }
        Ok(())
    }
}

#[async_trait::async_trait]
impl TranscodeJobRepository for CountingJobs {
    async fn insert_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool> {
        self.wrote();
        self.inner.insert_if_none_open(job).await
    }

    async fn insert_disc_if_none_open(&self, job: &TranscodeJob) -> AppResult<bool> {
        self.wrote();
        self.inner.insert_disc_if_none_open(job).await
    }

    async fn update(
        &self,
        job: &TranscodeJob,
        run_record: Option<&crate::transcoding::record::TranscodeRecord>,
    ) -> AppResult<()> {
        Self::refused(&self.fail_update)?;
        self.wrote();
        self.updates.lock().unwrap().push((
            job.id.clone(),
            job.output_blake3.is_some(),
            job.ledger.pieces.len(),
            job.ledger
                .pieces
                .iter()
                .all(|piece| std::path::Path::new(&piece.path).exists()),
        ));
        self.inner.update(job, run_record).await
    }

    async fn update_many(&self, jobs: &[TranscodeJob]) -> AppResult<()> {
        self.wrote();
        self.inner.update_many(jobs).await
    }

    async fn update_ledger(&self, job: &TranscodeJob) -> AppResult<()> {
        self.wrote();
        self.ledger_writes.fetch_add(1, AtomicOrdering::SeqCst);
        self.inner.update_ledger(job).await
    }

    async fn set_job_run_ids(&self, runs: &[(String, String)]) -> AppResult<()> {
        Self::refused(&self.fail_set_job_run_ids)?;
        self.wrote();
        self.inner.set_job_run_ids(runs).await
    }

    async fn get(&self, id: &str) -> AppResult<Option<TranscodeJob>> {
        self.inner.get(id).await
    }

    async fn subjects(
        &self,
        ids: &[String],
    ) -> AppResult<Vec<crate::transcoding::jobs::TranscodeJobSubjectIds>> {
        self.inner.subjects(ids).await
    }

    async fn list_open(&self, limit: usize) -> AppResult<Vec<TranscodeJob>> {
        Self::refused(&self.fail_list_open)?;
        self.inner.list_open(limit).await
    }

    async fn open_choices_for_media_files(
        &self,
        media_file_ids: &[String],
    ) -> AppResult<Vec<crate::transcoding::jobs::TranscodeOpenChoice>> {
        self.inner
            .open_choices_for_media_files(media_file_ids)
            .await
    }

    async fn list(
        &self,
        filter: &TranscodeJobFilter,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<TranscodeJob>> {
        self.inner.list(filter, limit, offset).await
    }

    async fn list_waiting(
        &self,
        queued_by: Option<&str>,
        limit: usize,
        offset: usize,
    ) -> AppResult<Vec<crate::transcoding::jobs::WaitingTranscodeJob>> {
        self.waiting_limits.lock().unwrap().push(limit);
        self.inner.list_waiting(queued_by, limit, offset).await
    }

    async fn count_waiting(&self, queued_by: Option<&str>) -> AppResult<u64> {
        self.inner.count_waiting(queued_by).await
    }

    async fn open_job_run_ids(&self) -> AppResult<Vec<String>> {
        self.inner.open_job_run_ids().await
    }

    async fn mark_clean_stops(&self, ids: &[String]) -> AppResult<()> {
        self.wrote();
        self.inner.mark_clean_stops(ids).await
    }

    async fn take_clean_stops(&self) -> AppResult<std::collections::HashSet<String>> {
        let taken = self.inner.take_clean_stops().await?;
        if !taken.is_empty() {
            self.wrote();
        }
        Ok(taken)
    }

    async fn delete_ended_before(&self, before: chrono::DateTime<Utc>) -> AppResult<u64> {
        self.wrote();
        self.inner.delete_ended_before(before).await
    }

    async fn set_record_arguments(
        &self,
        id: &str,
        arguments: &crate::transcoding::record::RunArguments,
    ) -> AppResult<bool> {
        self.wrote();
        self.inner.set_record_arguments(id, arguments).await
    }

    async fn set_record_report(
        &self,
        id: &str,
        report: &crate::transcoding::record::RunReport,
    ) -> AppResult<bool> {
        self.wrote();
        self.inner.set_record_report(id, report).await
    }

    async fn record(
        &self,
        id: &str,
    ) -> AppResult<Option<crate::transcoding::record::TranscodeRecord>> {
        self.inner.record(id).await
    }
}

struct Fixture {
    app: AppUseCase,
    admin: User,
    workers: Arc<InMemoryTranscodeWorkerRepository>,
    link: Arc<RecordingLink>,
    files: Arc<MockMediaFileRepo>,
    jobs: Arc<CountingJobs>,
    job_runs: Arc<RecordingJobRunRepo>,
}

fn fixture() -> Fixture {
    let (app, admin) = bootstrap();
    let files = Arc::new(MockMediaFileRepo::default());
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let mut app = app.with_test_overrides(|services| {
        services
            .with_media_files(files.clone())
            .with_job_runs(job_runs.clone())
    });
    let workers = Arc::new(InMemoryTranscodeWorkerRepository::default());
    let link = Arc::new(RecordingLink::default());
    app.services.config.transcode_workers = workers.clone();
    app.services.config.transcode_worker_connections = link.clone();
    let jobs = Arc::new(CountingJobs::default());
    app.services.config.transcode_jobs = jobs.clone();
    app.services.config.transcode_queue = Arc::default();
    app.services.config.transcode_executors =
        Arc::new(crate::transcoding::executors::InMemoryTranscodeExecutorRepository::new());
    // Never reached: nothing here looks the newest release up.
    app.services.config.transcode_worker_releases = Arc::new(
        crate::transcoding::workers::WorkerReleaseLookup::new("http://127.0.0.1:9/unused"),
    );
    Fixture {
        app,
        admin,
        workers,
        link,
        files,
        jobs,
        job_runs,
    }
}

/// A 10-bit HEVC source with stereo audio. At 10 bits the default profile
/// keeps the source's depth, so the pass needs no field an older worker
/// cannot read.
fn analysed_source() -> AnalysisDetails {
    let mut video = StreamDetail {
        kind: StreamKind::Video,
        codec: Some("hevc".into()),
        width: Some(1920),
        height: Some(1080),
        ..Default::default()
    };
    video.metadata.bit_depth = Some(10);
    AnalysisDetails {
        container_format: Some("matroska".to_string()),
        streams: vec![
            video,
            StreamDetail {
                kind: StreamKind::Audio,
                codec: Some("aac".into()),
                channels: Some(2),
                ..Default::default()
            },
        ],
        ..Default::default()
    }
}

impl Fixture {
    async fn media_file(&self, id: &str) -> String {
        self.files.store.lock().await.push(TitleMediaFile {
            id: id.to_string(),
            title_id: format!("title-of-{id}"),
            file_path: format!("/synthetic-library/{id}.mkv"),
            size_bytes: 4_000_000,
            analysis_details: analysed_source(),
            ..Default::default()
        });
        id.to_string()
    }

    /// A media file whose source is the file at `path`.
    async fn media_file_at(&self, id: &str, path: &std::path::Path) -> String {
        self.files.store.lock().await.push(TitleMediaFile {
            id: id.to_string(),
            title_id: format!("title-of-{id}"),
            file_path: path.to_string_lossy().into_owned(),
            size_bytes: std::fs::metadata(path).unwrap().len() as i64,
            analysis_details: analysed_source(),
            ..Default::default()
        });
        id.to_string()
    }

    async fn map_storage(&self, worker: &str, scryer_prefix: &str, host_prefix: &str) {
        self.app
            .set_transcode_storage_mappings(
                &self.admin,
                &crate::transcoding::executors::ExecutorRef::Worker(worker.to_string()),
                vec![crate::transcoding::storage_mappings::StorageMappingInput {
                    scryer_prefix: scryer_prefix.to_string(),
                    host_prefix: host_prefix.to_string(),
                }],
            )
            .await
            .expect("mapped");
    }

    fn started(&self) -> Vec<TranscodeStart> {
        self.link
            .started
            .lock()
            .unwrap()
            .iter()
            .map(|(_, start)| start.clone())
            .collect()
    }

    async fn profile(&self, name: &str, hardware: TranscodeHardware) -> String {
        // The hardware choice is offered from the intermediate level up.
        let mut video = simple_video();
        video.hardware = hardware;
        video.quality_preset = None;
        video.quality_scale = Some(7);
        video.hdr = crate::transcode_profiles::TranscodeHdr::Keep;
        let mut audio = simple_audio();
        audio.quality_preset = None;
        audio.bitrate_per_channel_kbps = Some(64);
        self.app
            .create_transcode_profile(
                &self.admin,
                TranscodeProfileDraft {
                    name: name.to_string(),
                    kind: crate::transcode_profiles::TranscodeProfileKind::Encode,
                    encoder: TranscodeEncoder::RemoteWorker,
                    level: Some(crate::transcode_profiles::TranscodeLevel::Intermediate),
                    video: Some(video),
                    audio: Some(audio),
                    expert: None,
                },
            )
            .await
            .expect("profile created")
            .id
    }

    /// A registered, enrolled worker that checked in with `check_in`, and
    /// is connected.
    async fn worker(&self, name: &str, check_in: WorkerCheckIn) -> String {
        self.worker_listing(name, check_in, &[8, 10]).await
    }

    /// A worker whose encoders all list `depths`.
    async fn worker_listing(&self, name: &str, check_in: WorkerCheckIn, depths: &[u8]) -> String {
        let capabilities = listed_capabilities(&check_in, depths);
        self.worker_reporting(name, check_in, capabilities).await
    }

    /// A worker that checked in with `check_in` and reports `capabilities`.
    async fn worker_reporting(
        &self,
        name: &str,
        check_in: WorkerCheckIn,
        capabilities: WorkerCapabilities,
    ) -> String {
        let id = self
            .app
            .register_transcode_worker(&self.admin, name)
            .await
            .expect("registered")
            .worker
            .worker
            .id;
        self.workers.mark_enrolled(&id).await;
        self.app
            .record_transcode_worker_check_in(
                &id,
                Some("1.0.0"),
                Some(WorkerProtocolRange {
                    current: LINK_PROTOCOL_VERSION,
                    min: LINK_PROTOCOL_VERSION,
                }),
                None,
                check_in,
            )
            .await
            .expect("checked in");
        self.app
            .record_transcode_worker_capabilities(&id, capabilities)
            .await
            .expect("capabilities recorded");
        self.link.connect(&id);
        id
    }

    /// Every transcode run stored, ended or not: the runs' history.
    async fn transcode_runs(&self) -> Vec<JobRunRecord> {
        self.job_runs
            .runs
            .lock()
            .await
            .iter()
            .filter(|run| run.job_key == JobKey::Transcode)
            .cloned()
            .collect()
    }

    async fn queue(&self, file: &str, profile: &str) -> TranscodeJob {
        self.app
            .queue_transcode_job(&self.admin, file, profile)
            .await
            .expect("queued")
    }

    async fn pass(&self) {
        self.app
            .transcode_dispatch_pass()
            .await
            .expect("dispatch pass");
    }

    async fn job(&self, id: &str) -> TranscodeJob {
        self.app
            .transcode_job(&self.admin, id)
            .await
            .expect("job read")
    }

    /// The run that shows the job as it is stored now; `None` before its
    /// first start and once the run has ended.
    async fn run(&self, job: &TranscodeJob) -> Option<JobRun> {
        let run_id = self.job(&job.id).await.job_run_id?;
        self.app
            .runtime
            .jobs
            .job_run_tracker
            .active_run(&run_id)
            .await
    }

    /// What a queued job waits for: its run's slot once it has started,
    /// and Activity's page of waiting jobs before.
    async fn waiting_for(&self, job: &TranscodeJob) -> Option<String> {
        if let Some(run) = self.run(job).await {
            let slot = run.activity.queue?;
            assert_eq!(slot.position, None, "a run keeps no place in line");
            return Some(slot.waiting_for);
        }
        self.waiting(job).await.waiting_for
    }

    /// The job on Activity's page of waiting jobs; fails when it is not
    /// there.
    async fn waiting(&self, job: &TranscodeJob) -> crate::transcoding::jobs::WaitingTranscodeJob {
        self.app
            .waiting_transcode_jobs(&self.admin, Some(500), 0)
            .await
            .expect("waiting jobs read")
            .jobs
            .into_iter()
            .find(|waiting| waiting.id == job.id)
            .expect("the job waits without a run")
    }
}

/// The capabilities a worker that checked in with `check_in` reports: each
/// encoder it named, listing `depths`.
fn listed_capabilities(check_in: &WorkerCheckIn, depths: &[u8]) -> WorkerCapabilities {
    WorkerCapabilities {
        ffmpeg: WorkerFfmpegCapabilities {
            video_encoders: check_in
                .ffmpeg
                .encoders
                .iter()
                .chain(&check_in.hardware_encoders_passed)
                .map(|name| WorkerVideoEncoderDetail {
                    name: name.clone(),
                    bit_depths: depths.to_vec(),
                    ..WorkerVideoEncoderDetail::default()
                })
                .collect(),
            ..WorkerFfmpegCapabilities::default()
        },
        ..WorkerCapabilities::default()
    }
}

fn ffmpeg_with(encoders: &[&str]) -> WorkerFfmpeg {
    WorkerFfmpeg {
        found: true,
        release: Some(MIN_FFMPEG_RELEASE),
        source: FfmpegSource::Jellyfin,
        encoders: encoders.iter().map(|name| name.to_string()).collect(),
        ..WorkerFfmpeg::default()
    }
}

/// Every pass field this build knows, as a current worker names them.
fn every_pass_field() -> Vec<String> {
    scryer_transcode_command::fields::ALL
        .iter()
        .map(|field| field.to_string())
        .collect()
}

fn software_worker() -> WorkerCheckIn {
    WorkerCheckIn {
        ffmpeg: ffmpeg_with(&[PlannedEncoder::SvtAv1.ffmpeg_name()]),
        pass_fields: every_pass_field(),
        ..WorkerCheckIn::default()
    }
}

fn hardware_only_worker() -> WorkerCheckIn {
    WorkerCheckIn {
        ffmpeg: ffmpeg_with(&[
            PlannedEncoder::SvtAv1.ffmpeg_name(),
            PlannedEncoder::Av1Nvenc.ffmpeg_name(),
        ]),
        hardware_encoders_passed: vec![PlannedEncoder::Av1Nvenc.ffmpeg_name().to_string()],
        hardware_only: true,
        pass_fields: every_pass_field(),
        ..WorkerCheckIn::default()
    }
}

fn pass_end(outcome: TranscodePassOutcome, code: &str) -> TranscodePassEnd {
    TranscodePassEnd {
        ran: None,
        outcome,
        code: code.to_string(),
        facts: Vec::new(),
        guard: None,
        detail: "synthetic worker detail".to_string(),
        source: None,
        attachments: None,
        guard_filter: None,
        guard_stream: None,
        exit_code: None,
    }
}

#[tokio::test]
async fn a_queued_job_shows_in_activity_with_what_it_waits_for() {
    let f = fixture();
    let file = f.media_file("file-one").await;
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let job = f.queue(&file, &profile).await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(job.job_run_id, None, "no run until it starts");

    let waiting = f.waiting(&job).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.subject.media_file_id(), Some("file-one"));
    assert_eq!(waiting.queued_by.as_deref(), Some(f.admin.id.as_str()));
    assert_eq!(waiting.waiting_for, None, "no pass has looked yet");

    f.pass().await;
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::WAITING_FOR_WORKER.to_string())
    );

    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("a file has one open job at most");
    assert_eq!(error.validation_reason(), Some(refusal::ALREADY_QUEUED));

    let listed = f
        .app
        .list_transcode_jobs(
            &f.admin,
            TranscodeJobQuery {
                states: vec![TranscodeJobState::Queued],
                ..TranscodeJobQuery::default()
            },
        )
        .await
        .expect("listed");
    assert_eq!(listed.jobs.len(), 1);
    assert!(!listed.has_more);
}

#[tokio::test]
async fn jobs_need_system_settings_permission() {
    let f = fixture();
    let file = f.media_file("file-one").await;
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut user = test_admin_user();
    user.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    assert!(
        f.app
            .queue_transcode_job(&user, &file, &profile)
            .await
            .is_err()
    );
    assert!(
        f.app
            .list_transcode_jobs(&user, TranscodeJobQuery::default())
            .await
            .is_err()
    );
}

#[tokio::test]
async fn each_worker_runs_one_job_and_the_rest_wait_in_order() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let first_worker = f.worker("First", software_worker()).await;
    let second_worker = f.worker("Second", software_worker()).await;
    let mut jobs = Vec::new();
    for name in ["file-a", "file-b", "file-c", "file-d"] {
        let file = f.media_file(name).await;
        jobs.push(f.queue(&file, &profile).await);
    }

    f.pass().await;
    let a = f.job(&jobs[0].id).await;
    let b = f.job(&jobs[1].id).await;
    assert_eq!(a.state, TranscodeJobState::Running);
    assert_eq!(b.state, TranscodeJobState::Running);
    assert_ne!(a.worker_id, b.worker_id, "one job per worker");
    let given: HashSet<String> = [a.worker_id.clone().unwrap(), b.worker_id.clone().unwrap()]
        .into_iter()
        .collect();
    assert_eq!(given, HashSet::from([first_worker, second_worker]));
    let (worker, run) = f.link.started_on(&a.id).remove(0);
    assert_eq!(Some(worker), a.worker_id);
    assert_eq!(run, 1);
    let running = f.run(&a).await.expect("active");
    assert_eq!(running.status, JobRunStatus::Running);
    assert_eq!(running.activity.queue, None);

    assert_eq!(
        f.waiting_for(&jobs[2]).await,
        Some(refusal::WAITING_FOR_FREE_WORKER.to_string())
    );
    assert_eq!(
        f.waiting_for(&jobs[3]).await,
        Some(refusal::WAITING_IN_QUEUE.to_string())
    );
}

#[tokio::test]
async fn a_dispatch_pass_with_nothing_new_writes_nothing() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let mut jobs = Vec::new();
    for name in ["file-a", "file-b", "file-c"] {
        let file = f.media_file(name).await;
        jobs.push(f.queue(&file, &profile).await);
    }
    f.pass().await;
    assert_eq!(f.job(&jobs[0].id).await.state, TranscodeJobState::Running);
    assert_eq!(
        f.waiting_for(&jobs[2]).await,
        Some(refusal::WAITING_IN_QUEUE.to_string())
    );

    let writes = f.jobs.writes();
    let started = f.link.started.lock().unwrap().len();
    let mut activity = f.app.runtime.jobs.job_run_tracker.subscribe();
    f.pass().await;
    f.pass().await;
    assert_eq!(f.jobs.writes(), writes, "an idle pass writes no job");
    assert_eq!(f.link.started.lock().unwrap().len(), started);
    assert!(
        activity.try_recv().is_err(),
        "an idle pass announces no activity change"
    );

    // A change is still seen: a second worker takes the next job.
    f.worker("Second", software_worker()).await;
    f.pass().await;
    assert_eq!(f.job(&jobs[1].id).await.state, TranscodeJobState::Running);
    assert_eq!(
        f.waiting_for(&jobs[2]).await,
        Some(refusal::WAITING_FOR_FREE_WORKER.to_string())
    );
}

#[tokio::test]
async fn queued_jobs_have_no_run_until_one_starts_and_then_exactly_one() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut jobs = Vec::new();
    for name in ["file-a", "file-b", "file-c"] {
        jobs.push(f.queue(&f.media_file(name).await, &profile).await);
    }
    assert!(f.transcode_runs().await.is_empty(), "queueing makes no run");
    assert!(
        f.app
            .active_job_runs(&f.admin)
            .await
            .expect("runs read")
            .iter()
            .all(|run| run.job_key != JobKey::Transcode)
    );
    f.pass().await;
    assert!(
        f.transcode_runs().await.is_empty(),
        "a pass that starts nothing makes no run"
    );

    f.worker("Only", software_worker()).await;
    f.pass().await;
    let started = f.job(&jobs[0].id).await;
    assert_eq!(started.state, TranscodeJobState::Running);
    assert_eq!(
        started.executor,
        crate::transcoding::jobs::TranscodeExecutorKind::RemoteWorker
    );
    let runs = f.transcode_runs().await;
    assert_eq!(runs.len(), 1, "the start makes exactly one run");
    assert_eq!(Some(runs[0].id.clone()), started.job_run_id);
    let run = f.run(&started).await.expect("active");
    assert_eq!(run.status, JobRunStatus::Running);
    assert_eq!(
        run.activity.subject.media_file_id.as_deref(),
        Some("file-a")
    );
    assert!(run.started_at >= started.queued_at);

    let waiting: HashSet<String> = f
        .app
        .waiting_transcode_jobs(&f.admin, None, 0)
        .await
        .expect("waiting read")
        .jobs
        .into_iter()
        .map(|job| job.id)
        .collect();
    assert_eq!(
        waiting,
        HashSet::from([jobs[1].id.clone(), jobs[2].id.clone()]),
        "the started job leaves the waiting page"
    );
    for job in &jobs[1..] {
        assert_eq!(f.job(&job.id).await.job_run_id, None);
    }
}

#[tokio::test]
async fn a_job_cancelled_while_queued_never_has_a_run() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    let mut changed = f.app.subscribe_waiting_transcode_jobs();
    changed.borrow_and_update();
    let cancelled = f
        .app
        .cancel_transcode_job(&f.admin, &job.id)
        .await
        .expect("cancelled");
    assert_eq!(cancelled.state, TranscodeJobState::Cancelled);
    assert_eq!(cancelled.job_run_id, None);
    assert!(changed.has_changed().unwrap(), "Activity hears it leave");
    assert!(
        f.transcode_runs().await.is_empty(),
        "no run and no run history"
    );
    assert!(
        f.app
            .waiting_transcode_jobs(&f.admin, None, 0)
            .await
            .expect("waiting read")
            .jobs
            .is_empty()
    );
}

#[tokio::test]
async fn a_job_paused_and_resumed_while_queued_needs_no_run() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    let mut owner = test_admin_user();
    owner.id = f.admin.id.clone();
    owner.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);

    let paused = f
        .app
        .pause_transcode_job(&owner, &job.id)
        .await
        .expect("the owner pauses it");
    assert_eq!(paused.state, TranscodeJobState::Paused);
    assert_eq!(paused.reason.as_deref(), Some(refusal::PAUSED_BY_OPERATOR));
    let waiting = f.waiting(&job).await;
    assert_eq!(waiting.state, TranscodeJobState::Paused);
    assert_eq!(waiting.reason.as_deref(), Some(refusal::PAUSED_BY_OPERATOR));

    f.worker("Only", software_worker()).await;
    f.pass().await;
    assert_eq!(
        f.job(&job.id).await.state,
        TranscodeJobState::Paused,
        "a pause holds across passes"
    );

    let mut stranger = test_admin_user();
    stranger.id = "someone-else".to_string();
    stranger.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    let error = f
        .app
        .resume_transcode_job(&stranger, &job.id)
        .await
        .expect_err("only the owner or a settings manager");
    assert_eq!(
        error.reason(),
        Some(crate::error_reasons::jobs::RUN_CONTROL_DENIED)
    );

    let resumed = f
        .app
        .resume_transcode_job(&owner, &job.id)
        .await
        .expect("resumed");
    assert_eq!(resumed.state, TranscodeJobState::Queued);
    assert!(f.transcode_runs().await.is_empty(), "no run while it waits");

    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
    assert_eq!(f.transcode_runs().await.len(), 1);
}

#[tokio::test]
async fn a_pause_that_meets_the_first_start_pauses_through_the_new_run() {
    use crate::transcoding::jobs::ProofGate;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.worker("Only", software_worker()).await;
    let gate = Arc::new(ProofGate::default());
    f.app.hold_transcode_job_controls(gate.clone());

    let pause = {
        let app = f.app.clone();
        let admin = f.admin.clone();
        let id = job.id.clone();
        tokio::spawn(async move { app.pause_transcode_job(&admin, &id).await })
    };
    // The pause has read its permission and not yet taken the queue lock.
    tokio::time::timeout(std::time::Duration::from_secs(30), gate.entered.acquire())
        .await
        .expect("the pause reaches the gate")
        .expect("gate open")
        .forget();
    // The job starts in between and gets its first run.
    f.pass().await;
    let run_id = f.job(&job.id).await.job_run_id.expect("started");
    gate.release.add_permits(1);
    let paused = tokio::time::timeout(std::time::Duration::from_secs(30), pause)
        .await
        .expect("the pause ends")
        .expect("joined")
        .expect("paused");
    assert_eq!(paused.state, TranscodeJobState::Paused);
    let run = f.run(&job).await.expect("active");
    assert_eq!(run.id, run_id);
    assert_eq!(
        run.status,
        JobRunStatus::Paused,
        "the pause went through the run the start made"
    );

    gate.release.add_permits(1);
    let resumed = f
        .app
        .resume_transcode_job(&f.admin, &job.id)
        .await
        .expect("the run resumes");
    assert_eq!(resumed.state, TranscodeJobState::Queued);
    assert_eq!(
        f.run(&job).await.expect("active").status,
        JobRunStatus::Queued
    );
}

#[tokio::test]
async fn a_restart_writes_nothing_for_queued_jobs_and_keeps_the_running_jobs_run() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let running = f.queue(&f.media_file("file-a").await, &profile).await;
    let mut queued = Vec::new();
    for name in ["file-b", "file-c"] {
        queued.push(f.queue(&f.media_file(name).await, &profile).await);
    }
    f.pass().await;
    let running = f.job(&running.id).await;
    assert_eq!(running.state, TranscodeJobState::Running);
    let run_id = running.job_run_id.clone().expect("started");
    assert_eq!(
        f.run(&running)
            .await
            .expect("active")
            .activity
            .transcode_job_id,
        Some(running.id.clone()),
        "the run names the job it shows"
    );

    // A new process: the queue is read again from the store, and the
    // tracker holds no run until the queue takes it back.
    let mut app = f.app.clone();
    app.services.config.transcode_queue = Arc::default();
    app.runtime.jobs.job_run_tracker = crate::JobRunTracker::new();
    assert_eq!(
        app.open_transcode_job_run_ids().await.expect("read"),
        vec![run_id.clone()],
        "the restart spares the running job's run"
    );
    let writes = f.jobs.writes();
    let runs_before = f.transcode_runs().await.len();
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    assert_eq!(f.jobs.writes(), writes, "nothing is written for the reload");
    assert_eq!(f.transcode_runs().await.len(), runs_before, "no new run");
    assert_eq!(f.job(&running.id).await.job_run_id, Some(run_id.clone()));
    let kept = app
        .runtime
        .jobs
        .job_run_tracker
        .active_run(&run_id)
        .await
        .expect("the queue took its run back");
    assert_eq!(kept.status, JobRunStatus::Running);
    assert_eq!(
        kept.activity.transcode_job_id,
        Some(running.id.clone()),
        "the taken-back run names its job again"
    );
    for job in &queued {
        assert_eq!(f.job(&job.id).await.job_run_id, None);
    }
    let waiting = app
        .waiting_transcode_jobs(&f.admin, None, 0)
        .await
        .expect("waiting read");
    assert_eq!(waiting.jobs.len(), 2);

    // The taken-back run still pauses the job.
    app.pause_transcode_job(&f.admin, &running.id)
        .await
        .expect("paused through its run");
    assert_eq!(
        app.runtime
            .jobs
            .job_run_tracker
            .active_run(&run_id)
            .await
            .expect("active")
            .status,
        JobRunStatus::Paused
    );
}

/// A queue load that fails at any of its reads or writes leaves nothing
/// behind: the next load starts clean, holds each job once, and keeps the
/// running job's run going.
#[tokio::test]
async fn a_failed_queue_load_leaves_nothing_and_the_next_one_starts_clean() {
    for point in ["list_open", "list_active_job_runs", "set_job_run_ids"] {
        let f = fixture();
        let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
        f.worker("One", software_worker()).await;
        f.worker("Two", software_worker()).await;
        let running = f.queue(&f.media_file("file-a").await, &profile).await;
        let lost = f.queue(&f.media_file("file-b").await, &profile).await;
        let queued = f.queue(&f.media_file("file-c").await, &profile).await;
        f.pass().await;
        let running = f.job(&running.id).await;
        let lost = f.job(&lost.id).await;
        assert_eq!(running.state, TranscodeJobState::Running, "{point}");
        assert_eq!(lost.state, TranscodeJobState::Running, "{point}");
        let run_id = running.job_run_id.clone().expect("started");
        // The restart could not spare the second job's run: it ended.
        let lost_run = lost.job_run_id.clone().expect("started");
        for run in f.job_runs.runs.lock().await.iter_mut() {
            if run.id == lost_run {
                run.status = JobRunStatus::Failed;
            }
        }

        let mut app = f.app.clone();
        app.services.config.transcode_queue = Arc::default();
        app.runtime.jobs.job_run_tracker = crate::JobRunTracker::new();
        let flag = match point {
            "list_open" => &f.jobs.fail_list_open,
            "list_active_job_runs" => &f.job_runs.fail_list_active_job_runs,
            _ => &f.jobs.fail_set_job_run_ids,
        };
        flag.store(true, AtomicOrdering::SeqCst);
        assert!(app.transcode_dispatch_pass().await.is_err(), "{point}");
        assert!(app.transcode_queue_order().await.is_empty(), "{point}");
        assert!(
            app.runtime
                .jobs
                .job_run_tracker
                .active_run(&run_id)
                .await
                .is_none(),
            "{point}: no run was taken back"
        );

        flag.store(false, AtomicOrdering::SeqCst);
        app.transcode_dispatch_pass()
            .await
            .expect("the retry loads");
        let mut order = app.transcode_queue_order().await;
        order.sort();
        let mut expected = vec![running.id.clone(), lost.id.clone(), queued.id.clone()];
        expected.sort();
        assert_eq!(order, expected, "{point}: each job once");
        let kept = app
            .runtime
            .jobs
            .job_run_tracker
            .active_run(&run_id)
            .await
            .expect("the running job's run is taken back");
        assert_eq!(kept.status, JobRunStatus::Running, "{point}");
        let stored = f
            .job_runs
            .runs
            .lock()
            .await
            .iter()
            .find(|run| run.id == run_id)
            .expect("run row")
            .status;
        assert_eq!(
            stored,
            JobRunStatus::Running,
            "{point}: its run is still open"
        );
        // The job whose run ended has a new one, stored with it.
        let renewed = f.jobs.get(&lost.id).await.unwrap().unwrap().job_run_id;
        assert!(
            renewed.is_some() && renewed != Some(lost_run.clone()),
            "{point}"
        );
        assert!(
            app.runtime
                .jobs
                .job_run_tracker
                .active_run(renewed.as_deref().unwrap())
                .await
                .is_some(),
            "{point}"
        );
    }
}

/// A first start whose job write fails leaves no run behind, and the job
/// still waits; the next start gives it its run.
#[tokio::test]
async fn a_first_start_whose_job_write_fails_leaves_no_run() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;

    f.jobs.fail_update.store(true, AtomicOrdering::SeqCst);
    let _ = f.app.transcode_dispatch_pass().await;
    assert!(f.transcode_runs().await.is_empty(), "no run row");
    let stored = f.jobs.get(&job.id).await.unwrap().unwrap();
    assert_eq!(stored.state, TranscodeJobState::Queued);
    assert_eq!(stored.job_run_id, None);
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(f.app.transcode_queue_order().await, vec![job.id.clone()]);

    f.jobs.fail_update.store(false, AtomicOrdering::SeqCst);
    f.pass().await;
    let started = f.job(&job.id).await;
    assert_eq!(started.state, TranscodeJobState::Running);
    let runs = f.transcode_runs().await;
    assert_eq!(runs.len(), 1);
    assert_eq!(started.job_run_id.as_deref(), Some(runs[0].id.as_str()));
    assert_eq!(
        f.jobs.get(&job.id).await.unwrap().unwrap().job_run_id,
        started.job_run_id,
        "the stored job names its run"
    );
}

#[tokio::test]
async fn the_waiting_page_pages_and_honours_its_maximum() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut ids = Vec::new();
    for index in 0..4 {
        let job = f
            .queue(&f.media_file(&format!("file-{index}")).await, &profile)
            .await;
        ids.push(job.id);
    }
    let first = f
        .app
        .waiting_transcode_jobs(&f.admin, Some(3), 0)
        .await
        .expect("page");
    assert!(first.has_more);
    assert_eq!(first.jobs.len(), 3);
    let second = f
        .app
        .waiting_transcode_jobs(&f.admin, Some(3), 3)
        .await
        .expect("page");
    assert!(!second.has_more);
    assert_eq!(second.jobs.len(), 1);
    let paged: Vec<String> = first
        .jobs
        .iter()
        .chain(&second.jobs)
        .map(|job| job.id.clone())
        .collect();
    let mut expected = ids.clone();
    expected.sort_by_key(|id| {
        let job = first
            .jobs
            .iter()
            .chain(&second.jobs)
            .find(|job| &job.id == id)
            .expect("every job is on a page");
        (job.queued_at, job.id.clone())
    });
    assert_eq!(paged, expected, "queue order, no job twice or missed");

    let reads = f.jobs.waiting_limits.lock().unwrap().clone();
    assert_eq!(
        reads,
        vec![4, 4],
        "one more than the page, read in the store"
    );
    f.app
        .waiting_transcode_jobs(&f.admin, Some(100_000), 0)
        .await
        .expect("page");
    assert_eq!(
        f.jobs.waiting_limits.lock().unwrap().last().copied(),
        Some(crate::transcoding::jobs::MAX_LIST_LIMIT + 1)
    );

    let mut other = test_admin_user();
    other.id = "someone-else".to_string();
    other.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    assert!(
        f.app
            .waiting_transcode_jobs(&other, None, 0)
            .await
            .expect("page")
            .jobs
            .is_empty(),
        "a user without the settings permission sees only their own"
    );
}

#[tokio::test]
async fn a_hardware_only_worker_never_gets_a_software_job() {
    let f = fixture();
    let profile = f.profile("Software", TranscodeHardware::CpuOnly).await;
    f.worker("Graphics box", hardware_only_worker()).await;
    let file = f.media_file("file-one").await;
    let job = f.queue(&file, &profile).await;

    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::WAITING_FOR_CAPABLE_WORKER.to_string())
    );

    let cpu = f.worker("Cpu box", software_worker()).await;
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.worker_id.as_deref(), Some(cpu.as_str()));
    let start = f.link.started.lock().unwrap()[0].1.clone();
    assert_eq!(
        start.pass.video.expect("the video is encoded").encoder,
        PlannedEncoder::SvtAv1
    );
}

#[tokio::test]
async fn a_deep_source_waits_for_an_encoder_that_lists_ten_bits() {
    let f = fixture();
    let profile = f.profile("Software", TranscodeHardware::CpuOnly).await;
    f.worker_listing("Eight bit box", software_worker(), &[8])
        .await;
    let file = f.media_file("file-one").await;
    let job = f.queue(&file, &profile).await;

    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::WAITING_FOR_TEN_BIT_ENCODER.to_string())
    );

    let deep = f.worker("Ten bit box", software_worker()).await;
    f.pass().await;
    assert_eq!(
        f.job(&job.id).await.worker_id.as_deref(),
        Some(deep.as_str())
    );
    let start = f.link.started.lock().unwrap()[0].1.clone();
    let video = start.pass.video.expect("the video is encoded");
    assert_eq!(
        video.bit_depth,
        crate::transcoding::jobs::plan::PlannedBitDepth::Source
    );
    assert_eq!(video.stream, Some(0));
}

#[tokio::test]
async fn an_eight_bit_source_raised_to_ten_waits_for_a_worker_that_reads_the_depth() {
    let f = fixture();
    let profile = f.profile("Software", TranscodeHardware::CpuOnly).await;
    let mut older = software_worker();
    older
        .pass_fields
        .retain(|field| field != scryer_transcode_command::fields::BIT_DEPTH);
    f.worker("Cpu box", older).await;
    let file = f.media_file("file-one").await;
    for stored in f.files.store.lock().await.iter_mut() {
        stored.analysis_details.streams[0].metadata.bit_depth = Some(8);
    }
    let job = f.queue(&file, &profile).await;

    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::WAITING_FOR_NEWER_WORKER.to_string())
    );
    assert!(f.started().is_empty());

    // A worker that reads the field takes it.
    let newer = f.worker("Newer box", software_worker()).await;
    f.pass().await;
    assert_eq!(
        f.job(&job.id).await.worker_id.as_deref(),
        Some(newer.as_str())
    );
}

#[tokio::test]
async fn an_executor_thread_count_rides_the_pass_and_is_noted_when_not_read() {
    use crate::transcoding::executors::ExecutorRef;
    use crate::transcoding::threads::{ExecutorThreads, ExecutorThreadsInput, refusal};

    let f = fixture();
    let profile = f.profile("Software", TranscodeHardware::CpuOnly).await;
    let worker = f.worker("Cpu box", software_worker()).await;
    let executor = ExecutorRef::Worker(worker.clone());
    let set = |automatic, count| ExecutorThreadsInput { automatic, count };

    let refused = f
        .app
        .set_transcode_executor_threads(&f.admin, &executor, set(false, Some(1025)))
        .await
        .expect_err("out of bounds");
    assert_eq!(refused.validation_reason(), Some(refusal::OUT_OF_BOUNDS));
    let unknown = f
        .app
        .set_transcode_executor_threads(
            &f.admin,
            &ExecutorRef::Worker("synthetic-missing".to_string()),
            set(true, None),
        )
        .await;
    assert!(unknown.is_err(), "an unknown worker is refused");

    let saved = f
        .app
        .set_transcode_executor_threads(&f.admin, &executor, set(false, Some(12)))
        .await
        .expect("saved");
    assert_eq!(saved, ExecutorThreads::Count(12));

    let job = f.queue(&f.media_file("file-one").await, &profile).await;
    f.pass().await;
    let start = f.started().pop().expect("started");
    assert_eq!(start.pass.threads, Some(12));
    assert!(
        start
            .pass
            .fields_used()
            .contains(&scryer_transcode_command::fields::THREADS)
    );
    assert!(f.job(&job.id).await.ledger.threads_not_sent.is_empty());

    // A worker that does not read the field runs the pass without it, and
    // the job keeps a note of the run.
    let mut older = software_worker();
    older
        .pass_fields
        .retain(|field| field != scryer_transcode_command::fields::THREADS);
    let older_id = f.worker("Older box", older).await;
    f.app
        .set_transcode_executor_threads(
            &f.admin,
            &ExecutorRef::Worker(older_id.clone()),
            set(false, Some(6)),
        )
        .await
        .expect("saved");
    let second = f.queue(&f.media_file("file-two").await, &profile).await;
    f.pass().await;
    let second = f.job(&second.id).await;
    assert_eq!(second.worker_id.as_deref(), Some(older_id.as_str()));
    let start = f
        .started()
        .into_iter()
        .find(|start| start.job_id == second.id)
        .expect("started on the older worker");
    assert_eq!(start.pass.threads, None);
    assert_eq!(
        second.ledger.threads_not_sent,
        vec![crate::transcoding::jobs::TranscodeThreadsNotSent {
            run: second.run,
            threads: 6
        }]
    );

    // Automatic sends no count and keeps no note.
    let saved = f
        .app
        .set_transcode_executor_threads(&f.admin, &executor, set(true, None))
        .await
        .expect("saved");
    assert_eq!(saved, ExecutorThreads::Automatic);
}

#[tokio::test]
async fn the_pause_switch_pauses_running_jobs_and_holds_queued_ones() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let first = f.queue(&f.media_file("file-a").await, &profile).await;
    let second = f.queue(&f.media_file("file-b").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&first.id).await.state, TranscodeJobState::Running);

    let paused = TranscodeSettings {
        paused: true,
        ..TranscodeSettings::default()
    };
    f.app
        .update_transcode_settings(&f.admin, paused)
        .await
        .expect("saved");
    f.pass().await;
    let held = f.job(&first.id).await;
    assert_eq!(
        held.state,
        TranscodeJobState::Paused,
        "paused, never cancelled"
    );
    assert_eq!(
        held.reason.as_deref(),
        Some(refusal::PAUSED_BY_PAUSE_SWITCH)
    );
    assert!(f.link.was_stopped(&worker, &first.id));
    assert_eq!(
        f.run(&first).await.expect("active").status,
        JobRunStatus::Paused
    );
    assert_eq!(
        f.waiting_for(&second).await,
        Some(refusal::WAITING_FOR_PAUSE_SWITCH.to_string())
    );

    f.app
        .update_transcode_settings(&f.admin, TranscodeSettings::default())
        .await
        .expect("saved");
    f.pass().await;
    let resumed = f.job(&first.id).await;
    assert_eq!(
        resumed.state,
        TranscodeJobState::Running,
        "it keeps its place"
    );
    assert_eq!(resumed.run, 2);
    assert_eq!(f.job(&second.id).await.state, TranscodeJobState::Queued);
}

#[tokio::test]
async fn cancel_is_the_runs_common_cancel() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    let run_id = f.job(&job.id).await.job_run_id.unwrap();
    f.app
        .cancel_job_run(&f.admin, &run_id)
        .await
        .expect("cancelled");
    let cancelled = f.job(&job.id).await;
    assert_eq!(cancelled.state, TranscodeJobState::Cancelled);
    assert!(cancelled.finished_at.is_some());
    assert!(f.link.was_stopped(&worker, &job.id));
    assert!(f.run(&job).await.is_none(), "its run ended");

    let error = f
        .app
        .cancel_transcode_job(&f.admin, &job.id)
        .await
        .expect_err("an ended job cannot be cancelled again");
    assert_eq!(error.validation_reason(), Some(refusal::STATE_CONFLICT));
}

#[tokio::test]
async fn pause_and_resume_go_through_the_runs_controls() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let run_id = f.job(&job.id).await.job_run_id.unwrap();

    f.app
        .pause_job_run(&f.admin, &run_id)
        .await
        .expect("paused");
    let paused = f.job(&job.id).await;
    assert_eq!(paused.state, TranscodeJobState::Paused);
    assert_eq!(paused.reason.as_deref(), Some(refusal::PAUSED_BY_OPERATOR));
    assert!(f.link.was_stopped(&worker, &job.id));
    f.pass().await;
    assert_eq!(
        f.job(&job.id).await.state,
        TranscodeJobState::Paused,
        "an operator's pause holds across passes"
    );

    f.app
        .resume_job_run(&f.admin, &run_id)
        .await
        .expect("resumed");
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(
        f.run(&job).await.expect("active").status,
        JobRunStatus::Queued
    );
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.state, TranscodeJobState::Running);
    assert_eq!(running.run, 2);
}

#[tokio::test]
async fn a_run_that_did_not_hold_leaves_its_reason_on_the_waiting_job_until_the_next_run() {
    use crate::transcoding::ssh_hosts::refusal as ssh;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.app
        .transcode_queue()
        .set_lost_run_backoff_first(Duration::ZERO);
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);

    let end = TranscodePassEnd {
        ran: None,
        facts: vec![
            RefusalFact::new(ssh::FREE_BYTES_FACT, "1024"),
            RefusalFact::new(ssh::FLOOR_BYTES_FACT, "4096"),
        ],
        detail: "synthetic host words".to_string(),
        ..pass_end(TranscodePassOutcome::NotHeld, ssh::SCRATCH_LOW)
    };
    f.app
        .transcode_pass_ended(&worker, &job.id, 1, end)
        .await
        .expect("answered");
    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.reason.as_deref(), Some(ssh::SCRATCH_LOW));
    assert_eq!(
        waiting.reason_facts[..3],
        [
            RefusalFact::new(ssh::FREE_BYTES_FACT, "1024"),
            RefusalFact::new(ssh::FLOOR_BYTES_FACT, "4096"),
            RefusalFact::new(refusal::LOST_RUNS_FACT, "1"),
        ]
    );
    assert!(fact(&waiting, refusal::RETRY_AT_FACT).is_some());
    assert_eq!(waiting.detail.as_deref(), Some("synthetic host words"));
    let stored = crate::transcoding::jobs::facts_to_stored(&waiting.reason_facts);
    assert_eq!(
        crate::transcoding::jobs::facts_from_stored(stored.as_deref()),
        waiting.reason_facts,
        "an SSH host's facts survive a stored row"
    );

    // While no worker can take it, the run shows the reason, not a generic
    // wait.
    f.link.disconnect(&worker);
    f.pass().await;
    assert_eq!(
        f.waiting_for(&job).await,
        Some(ssh::SCRATCH_LOW.to_string())
    );

    f.link.connect(&worker);
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.state, TranscodeJobState::Running);
    assert_eq!(running.run, 2);
    assert_eq!(running.reason, None);
    assert!(running.reason_facts.is_empty());
    assert_eq!(running.detail, None);
}

#[tokio::test]
async fn a_worker_s_own_not_held_end_leaves_no_reason() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    f.app
        .transcode_pass_ended(
            &worker,
            &job.id,
            1,
            pass_end(TranscodePassOutcome::NotHeld, "PASS_NOT_HELD"),
        )
        .await
        .expect("answered");
    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.reason, None);
}

/// The end of a run its SSH host lost, as the host reports it.
fn lost_on_host() -> TranscodePassEnd {
    pass_end(
        TranscodePassOutcome::NotHeld,
        crate::transcoding::ssh_hosts::refusal::SCRATCH_LOW,
    )
}

/// Runs lost to their host without new finished segments wait longer each
/// time, and past the limit the job fails with a code and the count; the
/// run's outcome carries the same facts.
#[tokio::test]
async fn runs_lost_again_and_again_wait_longer_and_then_fail_the_job() {
    use crate::transcoding::jobs::LOST_RUN_LIMIT;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    let queue = f.app.transcode_queue();
    queue.set_lost_run_backoff_first(Duration::from_secs(60 * 60));
    f.pass().await;
    f.app
        .transcode_pass_ended(&worker, &job.id, 1, lost_on_host())
        .await
        .expect("answered");

    // The next run waits its time; the run shows why, with the facts.
    f.pass().await;
    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.run, 1, "no run starts during the wait");
    assert_eq!(waiting.ledger.lost.as_ref().map(|lost| lost.count), Some(1));
    assert_eq!(fact(&waiting, refusal::LOST_RUNS_FACT), Some("1"));
    let slot = f
        .run(&job)
        .await
        .expect("its run")
        .activity
        .queue
        .expect("the run waits");
    assert_eq!(slot.waiting_for, refusal::WAITING_AFTER_LOST_RUN);
    assert_eq!(slot.reason_facts, waiting.reason_facts);

    queue.set_lost_run_backoff_first(Duration::ZERO);
    for lost in 2..=LOST_RUN_LIMIT {
        f.pass().await;
        let running = f.job(&job.id).await;
        assert_eq!(running.state, TranscodeJobState::Running);
        assert_eq!(running.run, lost);
        f.app
            .transcode_pass_ended(&worker, &job.id, lost, lost_on_host())
            .await
            .expect("answered");
    }
    let failed = f.job(&job.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(
        failed.reason.as_deref(),
        Some(refusal::RUNS_KEPT_BEING_LOST)
    );
    let limit = LOST_RUN_LIMIT.to_string();
    assert_eq!(fact(&failed, refusal::LOST_RUNS_FACT), Some(limit.as_str()));
    assert_eq!(
        fact(&failed, refusal::PASS_END_FACT),
        Some(crate::transcoding::ssh_hosts::refusal::SCRATCH_LOW)
    );
    let ended = f
        .transcode_runs()
        .await
        .into_iter()
        .find(|run| Some(&run.id) == failed.job_run_id.as_ref())
        .expect("its run is stored");
    assert_eq!(
        ended.activity.outcome_reason.as_deref(),
        Some(refusal::RUNS_KEPT_BEING_LOST)
    );
    assert_eq!(ended.activity.outcome_facts, failed.reason_facts);
}

/// A lost run that kept new finished segments starts the count over.
#[tokio::test]
async fn a_lost_run_that_kept_new_segments_starts_the_count_over() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.app
        .transcode_queue()
        .set_lost_run_backoff_first(Duration::ZERO);
    f.pass().await;
    f.app
        .transcode_pass_ended(&worker, &job.id, 1, lost_on_host())
        .await
        .expect("answered");
    assert_eq!(
        f.job(&job.id).await.ledger.lost.map(|lost| lost.count),
        Some(1)
    );

    f.pass().await;
    assert!(
        f.app
            .record_transcode_piece(
                &worker,
                &job.id,
                TranscodePiece {
                    run: 2,
                    segment: Some(0),
                    path: "/synthetic-scratch/r2-v0.mkv".to_string(),
                    size: 15,
                    crc: None,
                    item: None,
                },
            )
            .await
            .expect("recorded")
    );
    f.app
        .transcode_pass_ended(&worker, &job.id, 2, lost_on_host())
        .await
        .expect("answered");
    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.ledger.lost, None);
    assert_eq!(fact(&waiting, refusal::LOST_RUNS_FACT), None);
}

/// A running job whose worker stays away too long goes to another worker.
/// The worker that comes back is told to drop it, and what it still sends
/// for its old run changes nothing of the new one.
#[tokio::test]
async fn a_job_whose_worker_stays_away_goes_to_another_and_the_old_one_is_dropped() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let away = f.worker("Away", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    let queue = f.app.transcode_queue();
    queue.set_lost_run_backoff_first(Duration::ZERO);
    f.pass().await;
    assert_eq!(
        f.job(&job.id).await.worker_id.as_deref(),
        Some(away.as_str())
    );

    // Within the limit the job waits for its worker.
    f.link.disconnect(&away);
    let other = f.worker("Other", software_worker()).await;
    f.pass().await;
    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Running);
    assert_eq!(waiting.worker_id.as_deref(), Some(away.as_str()));
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::WAITING_FOR_WORKER_RETURN.to_string())
    );

    // Past it, the job goes back to the queue and to the other worker.
    queue.set_worker_away_limit(Duration::ZERO);
    f.pass().await;
    f.pass().await;
    let moved = f.job(&job.id).await;
    assert_eq!(moved.state, TranscodeJobState::Running);
    assert_eq!(moved.worker_id.as_deref(), Some(other.as_str()));
    assert_eq!(moved.run, 2);
    assert_eq!(moved.ledger.lost.as_ref().map(|lost| lost.count), Some(1));

    // The worker comes back still holding its old run: it is told to drop
    // it, and its late piece and end are refused.
    f.link.connect(&away);
    assert_eq!(
        f.app
            .transcode_worker_status(&away, Some((&job.id, Some(1))))
            .await
            .expect("answered"),
        TranscodeRunAnswer::Drop {
            job_id: job.id.clone()
        }
    );
    assert!(
        !f.app
            .record_transcode_piece(
                &away,
                &job.id,
                TranscodePiece {
                    run: 1,
                    segment: Some(0),
                    path: "/synthetic-scratch/r1-v0.mkv".to_string(),
                    size: 15,
                    crc: None,
                    item: None,
                },
            )
            .await
            .expect("answered")
    );
    assert_eq!(
        f.app
            .transcode_pass_ended(
                &away,
                &job.id,
                1,
                pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED"),
            )
            .await
            .expect("answered"),
        TranscodeRunAnswer::Drop {
            job_id: job.id.clone()
        }
    );
    let after = f.job(&job.id).await;
    assert_eq!(after.state, TranscodeJobState::Running);
    assert_eq!(after.worker_id.as_deref(), Some(other.as_str()));
    assert_eq!(after.run, 2);
    assert!(after.ledger.pieces.is_empty());
    assert_eq!(after.failed_runs, 0);
}

#[tokio::test]
async fn a_worker_that_drops_off_keeps_its_job_and_continues_it() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    f.link.disconnect(&worker);
    f.pass().await;
    let waiting = f.job(&job.id).await;
    assert_eq!(
        waiting.state,
        TranscodeJobState::Running,
        "it does not fail"
    );
    assert_eq!(waiting.worker_id.as_deref(), Some(worker.as_str()));
    assert_eq!(
        f.waiting_for(&job).await,
        Some(refusal::WAITING_FOR_WORKER_RETURN.to_string())
    );

    f.link.connect(&worker);
    let assignment = f
        .app
        .transcode_assignment_for_worker(&worker)
        .await
        .expect("read")
        .expect("the worker still holds the job");
    assert_eq!(assignment.job_id, job.id);
    assert_eq!(
        f.app
            .transcode_worker_status(&worker, Some((&job.id, Some(1))))
            .await
            .expect("answered"),
        TranscodeRunAnswer::Continue {
            job_id: job.id.clone(),
            run: 1
        }
    );
    match f
        .app
        .transcode_worker_status(&worker, None)
        .await
        .expect("answered")
    {
        TranscodeRunAnswer::Start { job_id, run, .. } => {
            assert_eq!(job_id, job.id);
            assert_eq!(run, 2, "a worker that lost the run starts a new one");
        }
        other => panic!("expected a new run, got {other:?}"),
    }
}

#[tokio::test]
async fn a_pass_that_keeps_failing_fails_the_job_after_its_runs() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    for run in 1..MAX_RUNS {
        let answer = f
            .app
            .transcode_pass_ended(
                &worker,
                &job.id,
                run,
                pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED"),
            )
            .await
            .expect("answered");
        assert!(
            matches!(answer, TranscodeRunAnswer::Start { run: next, .. } if next == run + 1),
            "run {run} is followed by another: {answer:?}"
        );
    }
    let answer = f
        .app
        .transcode_pass_ended(
            &worker,
            &job.id,
            MAX_RUNS,
            TranscodePassEnd {
                ran: None,
                exit_code: Some(187),
                ..pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED")
            },
        )
        .await
        .expect("answered");
    assert_eq!(
        answer,
        TranscodeRunAnswer::Drop {
            job_id: job.id.clone()
        }
    );
    let failed = f.job(&job.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(failed.reason.as_deref(), Some(refusal::PASS_FAILED));
    assert!(
        failed
            .reason_facts
            .iter()
            .any(|fact| fact.key == refusal::MAX_RUNS_FACT)
    );
    assert!(
        failed
            .reason_facts
            .contains(&RefusalFact::new(refusal::EXIT_CODE_FACT, "187"))
    );
    // How the last pass ended is kept in its own fields.
    assert_eq!(
        failed.failure,
        Some(TranscodeJobFailure {
            pass_end: "PASS_FFMPEG_FAILED".to_string(),
            exit_code: Some(187),
        })
    );
    assert_eq!(failed.detail.as_deref(), Some("synthetic worker detail"));
}

#[tokio::test]
async fn a_failed_pass_is_retried_on_another_free_worker() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let first = f.worker("First", software_worker()).await;
    let second = f.worker("Second", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let failed_on = f.job(&job.id).await.worker_id.expect("given a worker");
    let other = if failed_on == first { &second } else { &first };

    let answer = f
        .app
        .transcode_pass_ended(
            &failed_on,
            &job.id,
            1,
            pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED"),
        )
        .await
        .expect("answered");
    assert_eq!(
        answer,
        TranscodeRunAnswer::Drop {
            job_id: job.id.clone()
        }
    );
    f.pass().await;
    let retried = f.job(&job.id).await;
    assert_eq!(retried.state, TranscodeJobState::Running);
    assert_eq!(retried.worker_id.as_ref(), Some(other));
}

#[tokio::test]
async fn a_worker_failing_passes_on_different_jobs_is_set_aside_until_it_checks_in() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let queue = f.app.transcode_queue();
    let reason = |views: Vec<crate::transcoding::workers::TranscodeWorkerView>| {
        views
            .into_iter()
            .find(|view| view.worker.id == worker)
            .and_then(|view| view.dispatch_refusal_reason())
    };

    // Failures on one job alone are that job's problem, not the worker's.
    for _ in 0..crate::transcoding::jobs::WORKER_FAILED_PASS_LIMIT {
        queue.note_failed_pass(&worker, "job-a");
    }
    assert!(!queue.worker_parked_for_failures(&worker));
    queue.note_failed_pass(&worker, "job-b");
    assert_eq!(
        reason(f.app.transcode_worker_views_for_dispatch().await.unwrap()),
        Some(crate::transcoding::workers::refusal::PARKED_AFTER_FAILED_PASSES)
    );

    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);

    f.app.transcode_worker_probed(&worker);
    assert_eq!(
        reason(f.app.transcode_worker_views_for_dispatch().await.unwrap()),
        None
    );
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
}

#[tokio::test]
async fn a_worker_that_cannot_convert_a_subtitle_hands_the_job_on_and_the_last_one_fails_it() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let first = f.worker("First", software_worker()).await;
    let second = f.worker("Second", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    let refused = |end_code: &str| {
        let mut end = pass_end(TranscodePassOutcome::Refused, end_code);
        end.guard = Some(scryer_transcode_command::codes::SUBTITLE.to_string());
        end.guard_stream = Some(3);
        end
    };

    f.pass().await;
    let cannot = f.job(&job.id).await.worker_id.expect("given a worker");
    let other = if cannot == first { &second } else { &first };
    f.app
        .transcode_pass_ended(&cannot, &job.id, 1, refused("PASS_REFUSED"))
        .await
        .expect("answered");
    let handed_on = f.job(&job.id).await;
    assert_eq!(handed_on.state, TranscodeJobState::Queued);
    f.pass().await;
    let retried = f.job(&job.id).await;
    assert_eq!(retried.worker_id.as_ref(), Some(other));

    // The other worker cannot either: nothing is left, so the job fails,
    // naming the guard and the stream.
    f.app
        .transcode_pass_ended(other, &job.id, retried.run, refused("PASS_REFUSED"))
        .await
        .expect("answered");
    let ended = f.job(&job.id).await;
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_eq!(
        ended.reason.as_deref(),
        Some(crate::transcoding::jobs::refusal::PASS_REFUSED)
    );
    assert!(
        ended
            .reason_facts
            .iter()
            .any(|fact| fact.key == crate::transcoding::jobs::refusal::GUARD_STREAM_FACT)
    );
}

/// A folder of the test's own under the system's temporary folder,
/// removed when the test ends.
struct Scratch(std::path::PathBuf);

impl Scratch {
    fn new(name: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let path = std::env::temp_dir().join(format!(
            "scryer-transcode-jobs-{name}-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, AtomicOrdering::Relaxed)
        ));
        std::fs::create_dir_all(&path).unwrap();
        Self(path)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn used(
    mode: crate::transcoding::jobs::TranscodeSourceMode,
    fallback: Option<&str>,
) -> crate::transcoding::jobs::TranscodeSourceUse {
    crate::transcoding::jobs::TranscodeSourceUse {
        mode,
        fallback: fallback.map(str::to_string),
    }
}

#[tokio::test]
async fn a_proof_read_does_not_hold_up_the_queue() {
    use std::sync::Arc;

    use crate::transcoding::jobs::ProofGate;

    let f = fixture();
    let library = Scratch::new("gated");
    let source = library.0.join("Synthetic Gated.mkv");
    std::fs::write(&source, vec![5u8; 4096]).unwrap();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.map_storage(&worker, &library.0.to_string_lossy(), "/mnt/synthetic")
        .await;
    let job = f
        .queue(&f.media_file_at("file-gated", &source).await, &profile)
        .await;
    let gate = Arc::new(ProofGate::default());
    f.app.hold_transcode_proofs(gate.clone());

    let app = f.app.clone();
    let pass = tokio::spawn(async move { app.transcode_dispatch_pass().await });
    let bound = std::time::Duration::from_secs(60);
    tokio::time::timeout(bound, gate.entered.acquire())
        .await
        .expect("the proof read began")
        .expect("gate open")
        .forget();

    // While the read is held, the queue still takes other work.
    let other = tokio::time::timeout(bound, f.queue(&f.media_file("file-other").await, &profile))
        .await
        .expect("queueing finished while the proof read was held");
    assert_eq!(other.state, TranscodeJobState::Queued);
    assert!(f.started().is_empty(), "nothing starts before its proof");
    assert!(!pass.is_finished());

    gate.release.add_permits(1);
    tokio::time::timeout(bound, pass)
        .await
        .expect("the pass finished")
        .expect("joined")
        .expect("dispatch pass");
    let started = f.started();
    assert_eq!(started.len(), 1);
    assert_eq!(started[0].job_id, job.id);
    let mapped = started[0]
        .mapped
        .as_ref()
        .expect("a mapped source is offered");
    assert_eq!(mapped.size_bytes, 4096);
    // The proof is kept on the job; a later start does not read again.
    let kept = f.job(&job.id).await;
    assert_eq!(
        kept.ledger
            .mapped
            .as_ref()
            .map(|choice| choice.worker_id.as_str()),
        Some(worker.as_str())
    );
    assert_eq!(gate.entered.available_permits(), 0, "one read for the pair");
}

#[tokio::test]
async fn a_mapped_source_is_offered_and_a_failed_mapped_read_is_no_strike() {
    use crate::transcoding::jobs::TranscodeSourceMode;
    let f = fixture();
    let library = Scratch::new("mapped");
    let source = library.0.join("Synthetic Episode.mkv");
    std::fs::write(&source, vec![7u8; 4096]).unwrap();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.map_storage(&worker, &library.0.to_string_lossy(), "/mnt/synthetic")
        .await;
    let job = f
        .queue(&f.media_file_at("file-a", &source).await, &profile)
        .await;
    f.pass().await;

    let started = f.started();
    let mapped = started[0]
        .mapped
        .as_ref()
        .expect("a mapped source is offered");
    assert_eq!(mapped.host_path, "/mnt/synthetic/Synthetic Episode.mkv");
    assert_eq!(mapped.size_bytes, 4096);
    assert_eq!(
        f.run(&job).await.unwrap().activity.source_read,
        Some(JobRunSourceRead {
            mode: JobRunSourceMode::Mapped,
            fallback: None,
        })
    );

    // The mapped read fails over and over: each time the job goes on over
    // the link, and none of it counts against the job.
    for run in 1..=MAX_RUNS + 1 {
        let answer = f
            .app
            .transcode_pass_ended(
                &worker,
                &job.id,
                run,
                TranscodePassEnd {
                    ran: None,
                    source: Some(used(
                        TranscodeSourceMode::Mapped,
                        Some("MAPPED_READ_FAILED"),
                    )),
                    ..pass_end(TranscodePassOutcome::MappedReadFailed, "PASS_SOURCE_FAILED")
                },
            )
            .await
            .expect("answered");
        match answer {
            TranscodeRunAnswer::Start {
                run: next, mapped, ..
            } => {
                assert_eq!(next, run + 1);
                assert!(mapped.is_none(), "later runs read over the link");
            }
            other => panic!("expected another run, got {other:?}"),
        }
    }
    let job = f.job(&job.id).await;
    assert_eq!(job.state, TranscodeJobState::Running);
    assert_eq!(job.failed_runs, 0);
    assert_eq!(job.ledger.sources.len(), (MAX_RUNS + 1) as usize);
    assert_eq!(
        f.run(&job).await.unwrap().activity.source_read,
        Some(JobRunSourceRead {
            mode: JobRunSourceMode::Mapped,
            fallback: Some("MAPPED_READ_FAILED".to_string()),
        })
    );

    // A pass over the link with no fallback is recorded and shows nothing.
    f.app
        .transcode_pass_ended(
            &worker,
            &job.id,
            job.run,
            TranscodePassEnd {
                ran: None,
                source: Some(used(TranscodeSourceMode::Link, None)),
                ..pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED")
            },
        )
        .await
        .expect("answered");
    let after = f.job(&job.id).await;
    assert_eq!(after.failed_runs, 1, "an ordinary failure is a strike");
    assert_eq!(f.run(&after).await.unwrap().activity.source_read, None);
}

#[tokio::test]
async fn a_source_with_no_mapping_reads_over_the_link_and_says_why_when_it_matters() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Plain", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert!(f.started()[0].mapped.is_none());
    // No mapping is the ordinary case: nothing is shown.
    assert_eq!(f.run(&job).await.unwrap().activity.source_read, None);

    // A mapping that covers a source Scryer cannot read says so.
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Mapped", software_worker()).await;
    f.map_storage(&worker, "/synthetic-library", "/mnt/synthetic")
        .await;
    let job = f.queue(&f.media_file("file-b").await, &profile).await;
    f.pass().await;
    assert!(f.started()[0].mapped.is_none());
    assert_eq!(
        f.run(&job).await.unwrap().activity.source_read,
        Some(JobRunSourceRead {
            mode: JobRunSourceMode::Link,
            fallback: Some(
                crate::transcoding::storage_mappings::refusal::unavailable::SOURCE_UNREADABLE
                    .to_string()
            ),
        })
    );
}

#[tokio::test]
async fn a_refused_pass_fails_the_job_with_the_workers_guard() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let end = TranscodePassEnd {
        ran: None,
        guard: Some("SYNTHETIC_GUARD".to_string()),
        ..pass_end(TranscodePassOutcome::Refused, "PASS_REFUSED")
    };
    f.app
        .transcode_pass_ended(&worker, &job.id, 1, end)
        .await
        .expect("answered");
    let failed = f.job(&job.id).await;
    assert_eq!(failed.reason.as_deref(), Some(refusal::PASS_REFUSED));
    assert!(
        failed
            .reason_facts
            .iter()
            .any(|fact| fact.key == refusal::GUARD_FACT
                && *fact == RefusalFact::new(refusal::GUARD_FACT, "SYNTHETIC_GUARD"))
    );
}

#[tokio::test]
async fn a_source_of_another_size_fails_the_job_with_both_sizes() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    // Another worker's word does not end the job.
    f.app
        .transcode_source_changed("someone-else", &job.id, Some(7))
        .await
        .expect("ignored");
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);

    let found = job.source_size + 1;
    f.app
        .transcode_source_changed(&worker, &job.id, Some(found))
        .await
        .expect("recorded");
    let failed = f.job(&job.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(failed.reason.as_deref(), Some(refusal::SOURCE_CHANGED));
    assert_eq!(
        failed.reason_facts,
        [
            RefusalFact::new(refusal::EXPECTED_SIZE_FACT, job.source_size.to_string()),
            RefusalFact::new(refusal::FOUND_SIZE_FACT, found.to_string()),
        ]
    );
}

#[tokio::test]
async fn parked_jobs_are_named_by_their_title() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.app
        .services
        .catalog
        .titles
        .create(Title {
            id: job.title_id.clone(),
            library_id: "synthetic-library".to_string(),
            name: "Synthetic Film".to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            tags: Vec::new(),
            canonical_tags: Vec::new(),
            external_ids: Vec::new(),
            root_folder_id: "synthetic-root".to_string(),
            created_by: None,
            created_at: Utc::now(),
            year: None,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: String::new(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: Vec::new(),
            tagged_aliases: Vec::new(),
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        })
        .await
        .expect("title stored");

    let subjects = f
        .app
        .transcode_job_subjects(&f.admin, &[job.id.clone(), "no-such-job".to_string()])
        .await
        .expect("named");
    assert_eq!(subjects.len(), 1);
    let subject = &subjects[&job.id];
    assert_eq!(subject.title_name, "Synthetic Film");
    assert_eq!(subject.season_number, None);
    assert_eq!(subject.episode_number, None);
}

#[tokio::test]
async fn a_finished_run_waits_with_its_pieces_for_a_join() {
    let f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    let mut paths = Vec::new();
    for (segment, name) in [(Some(0), "r1-v0.mkv"), (None, "r1-side.mkv")] {
        let path = scratch.path().join(name);
        std::fs::write(&path, b"synthetic piece").expect("written");
        assert!(
            f.app
                .record_transcode_piece(
                    &worker,
                    &job.id,
                    TranscodePiece {
                        run: 1,
                        segment,
                        path: path.to_string_lossy().into_owned(),
                        size: 15,
                        crc: Some(7),
                        item: None,
                    },
                )
                .await
                .expect("recorded")
        );
        paths.push(path);
    }
    assert_eq!(f.job(&job.id).await.confirmed_segments, 1);

    let answer = f
        .app
        .transcode_pass_ended(
            &worker,
            &job.id,
            1,
            pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
        )
        .await
        .expect("answered");
    assert_eq!(
        answer,
        TranscodeRunAnswer::Drop {
            job_id: job.id.clone()
        }
    );
    let waiting = wait_for("the job to wait for a join", || async {
        let job = f.job(&job.id).await;
        (job.reason.as_deref() == Some(refusal::ASSEMBLY_UNAVAILABLE)).then_some(job)
    })
    .await;
    assert_eq!(waiting.state, TranscodeJobState::Assembling);
    assert_eq!(waiting.worker_id, None);
    assert!(f.run(&job).await.is_none(), "its run ended with a warning");
    for path in &paths {
        assert!(path.exists(), "the pieces are kept for the join");
    }

    let next = f.queue(&f.media_file("file-b").await, &profile).await;
    f.pass().await;
    assert_eq!(
        f.job(&next.id).await.worker_id.as_deref(),
        Some(worker.as_str()),
        "the worker is free again"
    );
}

/// A movie title for the media-file events the emitters build.
fn synthetic_title() -> Title {
    super::make_due_hydration_title("title-synthetic", scryer_domain::MediaFacet::Movie, 1)
}

/// A stored media file as the source watch sees it.
async fn stored_file(f: &Fixture, id: &str) -> TitleMediaFile {
    f.files
        .store
        .lock()
        .await
        .iter()
        .find(|file| file.id == id)
        .cloned()
        .expect("a stored file")
}

/// A source-watch fixture: a running job on `file-a` and a queued one on
/// `file-c`, with the event log the watch reads.
struct SourceWatch {
    f: Fixture,
    events: Arc<super::MockDomainEventRepo>,
    running: TranscodeJob,
    kept: TranscodeJob,
}

async fn source_watch() -> SourceWatch {
    let mut f = fixture();
    let events = Arc::new(super::MockDomainEventRepo::default());
    f.app.services.events.domain_events = events.clone();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let running = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let kept = f.queue(&f.media_file("file-c").await, &profile).await;
    assert_eq!(f.job(&running.id).await.state, TranscodeJobState::Running);
    SourceWatch {
        f,
        events,
        running,
        kept,
    }
}

impl SourceWatch {
    /// Append `payloads` as the emitters do and run the watch over them.
    async fn watch(&self, payloads: Vec<scryer_domain::DomainEventPayload>) -> i64 {
        let title = synthetic_title();
        let appended = self
            .events
            .append_many(
                payloads
                    .into_iter()
                    .map(|payload| {
                        crate::domain_events::new_title_domain_event(&self.f.admin, &title, payload)
                    })
                    .collect(),
            )
            .await
            .expect("appended");
        let last = appended
            .last()
            .map(|event| event.sequence)
            .expect("a sequence");
        let read_to = self
            .f
            .app
            .end_transcode_jobs_whose_source_moved(0, Some(last))
            .await
            .expect("read");
        assert_eq!(read_to, last);
        read_to
    }

    /// The running job was ended for its source and its worker stopped; the
    /// queued job on another file is untouched.
    async fn assert_running_ended(&self) {
        let job = self.f.job(&self.running.id).await;
        assert_eq!(job.state, TranscodeJobState::Cancelled);
        assert_eq!(job.reason.as_deref(), Some(refusal::SOURCE_MOVED));
        assert_eq!(job.worker_id, None);
        assert!(
            self.f
                .link
                .stopped
                .lock()
                .unwrap()
                .iter()
                .any(|(_, job_id)| job_id == &self.running.id),
            "the worker is told to stop"
        );
        assert_eq!(
            self.f.job(&self.kept.id).await.state,
            TranscodeJobState::Queued
        );
    }

    async fn assert_nothing_ended(&self) {
        assert_eq!(
            self.f.job(&self.running.id).await.state,
            TranscodeJobState::Running
        );
        assert_eq!(
            self.f.job(&self.kept.id).await.state,
            TranscodeJobState::Queued
        );
    }
}

fn upgrade_details<'a>(
    dest_path: &'a str,
    episode_ids: &'a [String],
) -> crate::import::upgrade::UpgradeEventDetails<'a> {
    crate::import::upgrade::UpgradeEventDetails {
        new_file_id: "file-a-upgraded",
        new_size_bytes: 8_000_000,
        dest_path_string: dest_path,
        old_score: 10,
        final_score: 20,
        episode_ids,
        import_id: "import-synthetic",
        source_ref: None,
    }
}

#[tokio::test]
async fn a_job_whose_source_is_deleted_is_cancelled() {
    let w = source_watch().await;
    let start =
        w.f.app
            .end_transcode_jobs_whose_source_moved(0, None)
            .await
            .expect("read");
    assert_eq!(start, 0, "with nothing in the log nothing is read");

    let file = stored_file(&w.f, "file-a").await;
    let read_to = w
        .watch(vec![crate::catalog::workflow::media_file_deleted_payload(
            &synthetic_title(),
            &file,
        )])
        .await;
    w.assert_running_ended().await;

    // The same events are not read again.
    let writes = w.f.jobs.writes();
    w.f.app
        .end_transcode_jobs_whose_source_moved(read_to, Some(read_to))
        .await
        .expect("read");
    assert_eq!(w.f.jobs.writes(), writes);
}

#[tokio::test]
async fn a_job_whose_source_is_upgraded_to_a_new_path_is_cancelled() {
    let w = source_watch().await;
    let file = stored_file(&w.f, "file-a").await;
    let episodes = Vec::new();
    // The new file lands beside the old one, which is deleted.
    let payload = crate::import::upgrade::media_file_upgraded_payload(
        &synthetic_title(),
        &file,
        &upgrade_details("/synthetic-library/file-a.2160p.mkv", &episodes),
    );
    w.watch(vec![payload]).await;
    w.assert_running_ended().await;
}

/// Jobs whose sources go in the same batch of events end together: one
/// write for all of them.
#[tokio::test]
async fn jobs_whose_sources_go_together_end_in_one_write() {
    let w = source_watch().await;
    let profile = w.f.profile("Other", TranscodeHardware::PreferGpu).await;
    let mut queued = Vec::new();
    for id in ["file-d", "file-e", "file-f"] {
        queued.push(w.f.queue(&w.f.media_file(id).await, &profile).await);
    }
    let mut payloads = Vec::new();
    for id in ["file-a", "file-d", "file-e", "file-f"] {
        let file = stored_file(&w.f, id).await;
        payloads.push(crate::catalog::workflow::media_file_deleted_payload(
            &synthetic_title(),
            &file,
        ));
    }
    let writes = w.f.jobs.writes();
    w.watch(payloads).await;
    assert_eq!(w.f.jobs.writes(), writes + 1, "one write ends them all");
    w.assert_running_ended().await;
    for job in &queued {
        let ended = w.f.job(&job.id).await;
        assert_eq!(ended.state, TranscodeJobState::Cancelled);
        assert_eq!(ended.reason.as_deref(), Some(refusal::SOURCE_MOVED));
    }
}

#[tokio::test]
async fn a_job_whose_source_is_upgraded_in_place_is_cancelled() {
    let w = source_watch().await;
    let file = stored_file(&w.f, "file-a").await;
    let episodes = Vec::new();
    let payload = crate::import::upgrade::media_file_upgraded_payload(
        &synthetic_title(),
        &file,
        &upgrade_details(&file.file_path, &episodes),
    );
    let scryer_domain::DomainEventPayload::MediaFileUpgraded(data) = &payload else {
        panic!("an upgrade event");
    };
    assert_eq!(
        data.media_updates
            .iter()
            .map(|update| update.update_type)
            .collect::<Vec<_>>(),
        vec![scryer_domain::MediaUpdateType::Modified],
        "an upgrade in place names the path as modified"
    );
    w.watch(vec![payload]).await;
    w.assert_running_ended().await;
}

#[tokio::test]
async fn a_job_whose_source_is_renamed_is_cancelled() {
    let w = source_watch().await;
    let file = stored_file(&w.f, "file-a").await;
    let payload = crate::library_rename::media_file_renamed_payload(
        &synthetic_title(),
        &[
            crate::activity::NotificationMediaUpdate::deleted(file.file_path.clone()),
            crate::activity::NotificationMediaUpdate::created(
                "/synthetic-library/Synthetic Film (2024).mkv",
            ),
        ],
        Vec::new(),
    );
    w.watch(vec![payload]).await;
    w.assert_running_ended().await;
}

/// Move `id`'s row to `path`, as a rename by Scryer does.
async fn move_stored_file(f: &Fixture, id: &str, path: &str) {
    for file in f.files.store.lock().await.iter_mut() {
        if file.id == id {
            file.file_path = path.to_string();
        }
    }
}

/// A rename or move by Scryer moves the job with the file: a queued job
/// reads the new path, and a running pass is stopped and the job queued
/// again for the new path, keeping its runs and not counted as a failure.
#[tokio::test]
async fn a_job_whose_source_scryer_renamed_follows_it() {
    let w = source_watch().await;
    let running = stored_file(&w.f, "file-a").await;
    let queued = stored_file(&w.f, "file-c").await;
    let running_to = "/synthetic-library/Synthetic Film (2024) - renamed.mkv";
    let queued_to = "/synthetic-library/moved/file-c renamed.mkv";
    move_stored_file(&w.f, &running.id, running_to).await;
    move_stored_file(&w.f, &queued.id, queued_to).await;
    w.watch(vec![
        crate::library_rename::media_file_renamed_payload(
            &synthetic_title(),
            &[
                crate::activity::NotificationMediaUpdate::deleted(running.file_path.clone()),
                crate::activity::NotificationMediaUpdate::created(running_to),
            ],
            Vec::new(),
        ),
        crate::library_rename::media_file_renamed_payload(
            &synthetic_title(),
            &[
                crate::activity::NotificationMediaUpdate::deleted(queued.file_path.clone()),
                crate::activity::NotificationMediaUpdate::created(queued_to),
            ],
            Vec::new(),
        ),
    ])
    .await;

    let job = w.f.job(&w.running.id).await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(job.source_path, running_to);
    assert_eq!(job.reason, None);
    assert_eq!(job.failed_runs, 0);
    assert!(
        w.f.link
            .stopped
            .lock()
            .unwrap()
            .iter()
            .any(|(_, job_id)| job_id == &w.running.id),
        "the pass reading the old path is stopped"
    );
    let kept = w.f.job(&w.kept.id).await;
    assert_eq!(kept.state, TranscodeJobState::Queued);
    assert_eq!(kept.source_path, queued_to);
}

#[tokio::test]
async fn a_rename_onto_a_path_ends_no_job_reading_that_path() {
    let w = source_watch().await;
    // Another file renamed to the queued job's path: the created path is
    // where a file landed, not one a job read before the event.
    let kept = stored_file(&w.f, "file-c").await;
    let payload = crate::library_rename::media_file_renamed_payload(
        &synthetic_title(),
        &[
            crate::activity::NotificationMediaUpdate::deleted("/synthetic-library/elsewhere.mkv"),
            crate::activity::NotificationMediaUpdate::created(kept.file_path.clone()),
        ],
        Vec::new(),
    );
    w.watch(vec![payload]).await;
    w.assert_nothing_ended().await;
}

#[tokio::test]
async fn a_job_whose_source_is_reassigned_under_a_new_name_is_cancelled() {
    let w = source_watch().await;
    let file = stored_file(&w.f, "file-a").await;
    let kept = stored_file(&w.f, "file-c").await;
    w.watch(vec![
        crate::catalog::workflow::media_file_reassigned_payload(
            &synthetic_title(),
            &file.id,
            &file.file_path,
            "/synthetic-library/file-a - S01E02.mkv",
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
        // A reassignment that kept the name leaves the file where it was.
        crate::catalog::workflow::media_file_reassigned_payload(
            &synthetic_title(),
            &kept.id,
            &kept.file_path,
            &kept.file_path,
            Vec::new(),
            Vec::new(),
            Vec::new(),
        ),
    ])
    .await;
    w.assert_running_ended().await;
}

#[tokio::test]
async fn the_source_watch_ends_jobs_page_by_page() {
    let w = source_watch().await;
    let file = stored_file(&w.f, "file-a").await;
    let kept = stored_file(&w.f, "file-c").await;
    // A first page of renames that name neither job, then the deletion of
    // the running job's source on the next page.
    let mut payloads: Vec<_> = (0..500)
        .map(|n| {
            crate::library_rename::media_file_renamed_payload(
                &synthetic_title(),
                &[
                    crate::activity::NotificationMediaUpdate::deleted(format!(
                        "/synthetic-library/other-{n}.mkv"
                    )),
                    crate::activity::NotificationMediaUpdate::created(format!(
                        "/synthetic-library/other-{n} renamed.mkv"
                    )),
                ],
                Vec::new(),
            )
        })
        .collect();
    payloads.push(crate::catalog::workflow::media_file_deleted_payload(
        &synthetic_title(),
        &file,
    ));
    let lists = w.events.list_calls.load(AtomicOrdering::SeqCst);
    w.watch(payloads).await;
    w.assert_running_ended().await;
    assert!(
        w.events.list_calls.load(AtomicOrdering::SeqCst) - lists >= 2,
        "the log is read in pages"
    );

    // With the queued job still open a later rename of its file on a fresh
    // page ends it too.
    let read_to = w
        .watch(vec![crate::library_rename::media_file_renamed_payload(
            &synthetic_title(),
            &[
                crate::activity::NotificationMediaUpdate::deleted(kept.file_path.clone()),
                crate::activity::NotificationMediaUpdate::created("/synthetic-library/c2.mkv"),
            ],
            Vec::new(),
        )])
        .await;
    assert!(read_to > 0);
    assert_eq!(
        w.f.job(&w.kept.id).await.state,
        TranscodeJobState::Cancelled
    );
}

/// A join that is always there and counts what it is asked to do.
#[derive(Default)]
struct CountingAssembler {
    calls: AtomicUsize,
}

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for CountingAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        _request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        self.calls.fetch_add(1, AtomicOrdering::SeqCst);
        Err(crate::transcoding::jobs::AssemblyFailure {
            code: None,
            detail: "synthetic".to_string(),
        })
    }
}

fn fact<'a>(job: &'a TranscodeJob, key: &str) -> Option<&'a str> {
    job.reason_facts
        .iter()
        .find(|fact| fact.key == key)
        .and_then(|fact| match &fact.value {
            crate::RefusalFactValue::Text(text) => Some(text.as_str()),
            _ => None,
        })
}

#[tokio::test]
async fn a_join_waits_for_scratch_space_instead_of_failing() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let assembler = Arc::new(CountingAssembler::default());
    f.app.services.config.transcode_assembler = assembler.clone();
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    // Set once the job runs: the start checks its room too.
    let floor = u64::MAX / 2;
    f.app.services.config.transcode_scratch_floor = floor;

    let mut paths = Vec::new();
    for (segment, name) in [(Some(0), "r1-v0.mkv"), (None, "r1-side.mkv")] {
        let path = scratch.path().join(name);
        std::fs::write(&path, b"synthetic piece").expect("written");
        f.app
            .record_transcode_piece(
                &worker,
                &job.id,
                TranscodePiece {
                    run: 1,
                    segment,
                    path: path.to_string_lossy().into_owned(),
                    size: 15,
                    crc: Some(7),
                    item: None,
                },
            )
            .await
            .expect("recorded");
        paths.push(path);
    }
    f.app
        .transcode_pass_ended(
            &worker,
            &job.id,
            1,
            pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
        )
        .await
        .expect("answered");

    let waiting = wait_for("the join to wait for space", || async {
        let job = f.job(&job.id).await;
        (job.reason.as_deref() == Some(refusal::WAITING_FOR_SCRATCH_SPACE)).then_some(job)
    })
    .await;
    assert_eq!(waiting.state, TranscodeJobState::Assembling);
    assert_eq!(
        fact(&waiting, refusal::REQUIRED_BYTES_FACT),
        Some((floor + 30).to_string().as_str()),
        "the pieces' bytes and the floor"
    );
    assert!(fact(&waiting, refusal::AVAILABLE_BYTES_FACT).is_some());
    assert_eq!(assembler.calls.load(AtomicOrdering::SeqCst), 0);
    for path in &paths {
        assert!(path.exists(), "the pieces are kept while the join waits");
    }
}

#[tokio::test]
async fn keeping_a_piece_writes_only_the_ledger_once() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let before = f.job(&job.id).await;
    let piece = TranscodePiece {
        run: 1,
        segment: Some(0),
        path: "/synthetic-scratch/r1-v0.mkv".to_string(),
        size: 15,
        crc: None,
        item: None,
    };

    let writes = f.jobs.writes();
    assert!(
        f.app
            .record_transcode_piece(&worker, &job.id, piece.clone())
            .await
            .expect("recorded")
    );
    assert_eq!(f.jobs.writes(), writes + 1, "one write");
    assert_eq!(f.jobs.ledger_writes.load(AtomicOrdering::SeqCst), 1);
    let after = f.job(&job.id).await;
    assert_eq!(after.ledger.pieces, vec![piece.clone()]);
    assert_eq!(after.confirmed_segments, 1);
    assert_eq!(after.state, before.state);
    assert_eq!(after.worker_id, before.worker_id);
    assert_eq!(after.run, before.run);

    // The same piece again changes nothing and writes nothing.
    assert!(
        f.app
            .record_transcode_piece(&worker, &job.id, piece)
            .await
            .expect("recorded")
    );
    assert_eq!(f.jobs.writes(), writes + 1);
}

#[tokio::test]
async fn joins_waiting_for_scratch_share_one_recheck_that_writes_nothing() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let assembler = Arc::new(CountingAssembler::default());
    f.app.services.config.transcode_assembler = assembler.clone();
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    // Only a ring rechecks: the timer never fires within the test.
    f.app
        .transcode_queue()
        .set_scratch_recheck_every(SCRATCH_RECHECK_NEVER);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut queued = Vec::new();
    for (worker, file) in [("One", "file-a"), ("Two", "file-b")] {
        f.worker(worker, software_worker()).await;
        queued.push(f.queue(&f.media_file(file).await, &profile).await.id);
    }
    f.pass().await;
    // Set once the jobs run: the start checks their room too.
    f.app.services.config.transcode_scratch_floor = u64::MAX / 2;
    // Each job with the worker it was given.
    let mut jobs = Vec::new();
    for job_id in queued {
        let job = f.job(&job_id).await;
        assert_eq!(job.state, TranscodeJobState::Running);
        jobs.push((job.worker_id.expect("given a worker"), job_id));
    }
    for (worker, job_id) in &jobs {
        for (segment, name) in [(Some(0), "v0.mkv"), (None, "side.mkv")] {
            let path = scratch.path().join(format!("{job_id}-{name}"));
            std::fs::write(&path, b"synthetic piece").expect("written");
            f.app
                .record_transcode_piece(
                    worker,
                    job_id,
                    TranscodePiece {
                        run: 1,
                        segment,
                        path: path.to_string_lossy().into_owned(),
                        size: 15,
                        crc: None,
                        item: None,
                    },
                )
                .await
                .expect("recorded");
        }
        f.app
            .transcode_pass_ended(
                worker,
                job_id,
                1,
                pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
            )
            .await
            .expect("answered");
    }
    let mut both: Vec<String> = jobs.iter().map(|(_, id)| id.clone()).collect();
    both.sort();
    let queue = f.app.transcode_queue();
    wait_for("both joins to wait for space", || async {
        (queue.scratch_waiting().0 == both).then_some(())
    })
    .await;
    let (_, waiter, started, rounds) = queue.scratch_waiting();
    assert!(waiter);
    assert_eq!(started, 1, "one recheck task for every waiting join");
    assert_eq!(rounds, 0);

    // A recheck that still finds no room tries both again and writes nothing.
    let writes = f.jobs.writes();
    queue.recheck_scratch();
    wait_for("a recheck that leaves both waiting", || async {
        let (waiting, _, _, rounds) = queue.scratch_waiting();
        (rounds == 1 && waiting == both).then_some(())
    })
    .await;
    assert_eq!(
        f.jobs.writes(),
        writes,
        "a recheck with no room writes nothing"
    );
    assert_eq!(queue.scratch_waiting().2, 1, "still the one task");
    assert_eq!(assembler.calls.load(AtomicOrdering::SeqCst), 0);
    for (_, job_id) in &jobs {
        let job = f.job(job_id).await;
        assert_eq!(job.state, TranscodeJobState::Assembling);
        assert_eq!(
            job.reason.as_deref(),
            Some(refusal::WAITING_FOR_SCRATCH_SPACE)
        );
    }
}

/// Longer than any test runs: a recheck in a test comes from a ring.
const SCRATCH_RECHECK_NEVER: std::time::Duration =
    std::time::Duration::from_secs(60 * 60 * 24 * 365);

/// A join held until the test lets it go, that then fails.
#[derive(Default)]
struct GatedAssembler {
    calls: AtomicUsize,
    gate: crate::transcoding::jobs::ProofGate,
}

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for GatedAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        _request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        self.calls.fetch_add(1, AtomicOrdering::SeqCst);
        self.gate.entered.add_permits(1);
        if let Ok(permit) = self.gate.release.acquire().await {
            permit.forget();
        }
        Err(crate::transcoding::jobs::AssemblyFailure {
            code: None,
            detail: "synthetic".to_string(),
        })
    }
}

#[tokio::test]
async fn freed_room_for_one_join_lets_one_waiting_join_through() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let assembler = Arc::new(GatedAssembler::default());
    f.app.services.config.transcode_assembler = assembler.clone();
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let queue = f.app.transcode_queue();
    queue.set_scratch_recheck_every(SCRATCH_RECHECK_NEVER);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut queued = Vec::new();
    for (worker, file) in [("One", "file-a"), ("Two", "file-b")] {
        f.worker(worker, software_worker()).await;
        queued.push(f.queue(&f.media_file(file).await, &profile).await.id);
    }
    f.pass().await;
    // Set once the jobs run: the start checks their room too.
    queue.set_scratch_free(0);
    // Each job with the worker it was given.
    let mut jobs = Vec::new();
    for job_id in queued {
        let job = f.job(&job_id).await;
        assert_eq!(job.state, TranscodeJobState::Running);
        jobs.push((job.worker_id.expect("given a worker"), job_id));
    }
    // Each join needs its two pieces' 30 bytes.
    for (worker, job_id) in &jobs {
        for (segment, name) in [(Some(0), "v0.mkv"), (None, "side.mkv")] {
            let path = scratch.path().join(format!("{job_id}-{name}"));
            std::fs::write(&path, b"synthetic piece").expect("written");
            f.app
                .record_transcode_piece(
                    worker,
                    job_id,
                    TranscodePiece {
                        run: 1,
                        segment,
                        path: path.to_string_lossy().into_owned(),
                        size: 15,
                        crc: None,
                        item: None,
                    },
                )
                .await
                .expect("recorded");
        }
        f.app
            .transcode_pass_ended(
                worker,
                job_id,
                1,
                pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
            )
            .await
            .expect("answered");
    }
    let mut both: Vec<String> = jobs.iter().map(|(_, id)| id.clone()).collect();
    both.sort();
    wait_for("both joins to wait for space", || async {
        (queue.scratch_waiting().0 == both).then_some(())
    })
    .await;

    // Room for one join, not two.
    queue.set_scratch_free(40);
    queue.recheck_scratch();
    tokio::time::timeout(
        std::time::Duration::from_secs(60),
        assembler.gate.entered.acquire(),
    )
    .await
    .expect("one join began")
    .expect("open")
    .forget();
    let (first, second) = wait_for("the other join to wait again", || async {
        let reserved = queue.scratch_reserved_by();
        let (waiting, _, _, rounds) = queue.scratch_waiting();
        (rounds == 1 && reserved.len() == 1 && waiting.len() == 1 && reserved != waiting)
            .then(|| (reserved[0].clone(), waiting[0].clone()))
    })
    .await;
    assert_eq!(assembler.calls.load(AtomicOrdering::SeqCst), 1, "one join");
    let waiting = f.job(&second).await;
    assert_eq!(waiting.state, TranscodeJobState::Assembling);
    assert_eq!(
        waiting.reason.as_deref(),
        Some(refusal::WAITING_FOR_SCRATCH_SPACE)
    );
    let joining = f.job(&first).await;
    assert_eq!(joining.state, TranscodeJobState::Assembling);
    assert_eq!(joining.reason, None);

    // The first join ends and gives its room back: the second goes on.
    assembler.gate.release.add_permits(1);
    tokio::time::timeout(
        std::time::Duration::from_secs(60),
        assembler.gate.entered.acquire(),
    )
    .await
    .expect("the second join began")
    .expect("open")
    .forget();
    assert_eq!(assembler.calls.load(AtomicOrdering::SeqCst), 2);
    assert_eq!(queue.scratch_reserved_by(), vec![second.clone()]);
    assert!(queue.scratch_waiting().0.is_empty());
    assembler.gate.release.add_permits(1);
    wait_for("the second join to give its room back", || async {
        queue.scratch_reserved_by().is_empty().then_some(())
    })
    .await;
}

/// A join that always succeeds with a fixed file.
struct JoiningAssembler;

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for JoiningAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        std::fs::write(&request.output, b"synthetic joined").expect("joined");
        Ok(crate::transcoding::jobs::AssembledFile {
            size: 16,
            blake3: blake3::hash(b"synthetic joined").to_hex().to_string(),
            tracks: None,
            source_edges: None,
            copy_mismatch: None,
        })
    }
}

#[tokio::test]
async fn a_cancel_does_not_interrupt_a_placement_that_has_begun() {
    use crate::transcoding::jobs::ProofGate;

    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_assembler = Arc::new(JoiningAssembler);
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let gate = Arc::new(ProofGate::default());
    f.app.hold_transcode_placements(gate.clone());
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    for (segment, name) in [(Some(0), "r1-v0.mkv"), (None, "r1-side.mkv")] {
        let path = scratch.path().join(name);
        std::fs::write(&path, b"synthetic piece").expect("written");
        f.app
            .record_transcode_piece(
                &worker,
                &job.id,
                TranscodePiece {
                    run: 1,
                    segment,
                    path: path.to_string_lossy().into_owned(),
                    size: 15,
                    crc: Some(7),
                    item: None,
                },
            )
            .await
            .expect("recorded");
    }
    f.app
        .transcode_pass_ended(
            &worker,
            &job.id,
            1,
            pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
        )
        .await
        .expect("answered");
    tokio::time::timeout(std::time::Duration::from_secs(60), gate.entered.acquire())
        .await
        .expect("placement began")
        .expect("gate open")
        .forget();

    let refused = f
        .app
        .cancel_transcode_job(&f.admin, &job.id)
        .await
        .expect_err("a placing job is not cancelled");
    assert_eq!(refused.validation_reason(), Some(refusal::STATE_CONFLICT));
    f.app
        .cancel_transcode_job_now(&job.id)
        .await
        .expect("the run's cancel hook");
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Assembling);

    gate.release.add_permits(1);
    let ended = wait_for("the placement to end", || async {
        let job = f.job(&job.id).await;
        (!job.state.is_open()).then_some(job)
    })
    .await;
    // The synthetic file has no catalog row to place against: the job fails
    // with its own code, never as cancelled.
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_ne!(ended.reason, None);
}

#[tokio::test]
async fn a_running_job_notes_and_clears_a_wait_for_scratch_space() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    // Set once the job runs: the start checks its room too.
    f.app.services.config.transcode_scratch_floor = u64::MAX / 2;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);

    assert!(!f.app.transcode_scratch_room(&job.id).await);
    let short = f.job(&job.id).await;
    assert_eq!(short.state, TranscodeJobState::Running);
    assert_eq!(
        short.reason.as_deref(),
        Some(refusal::WAITING_FOR_SCRATCH_SPACE)
    );
    let writes = f.jobs.writes();
    assert!(!f.app.transcode_scratch_room(&job.id).await);
    assert_eq!(
        f.jobs.writes(),
        writes,
        "a wait already noted is not written again"
    );

    f.app.services.config.transcode_scratch_floor = 0;
    assert!(f.app.transcode_scratch_room(&job.id).await);
    let clear = f.job(&job.id).await;
    assert_eq!(clear.reason, None);
    assert!(clear.reason_facts.is_empty());
}

/// The synthetic fixture's source size: a run may write its pieces and its
/// join's output, each at most this.
const SOURCE_BYTES: u64 = 4_000_000;

/// Take every ring the dispatcher has waiting.
async fn drain_rings(f: &Fixture) {
    while f.app.transcode_queue().take_ring().await {}
}

#[tokio::test]
async fn a_job_without_room_in_scratch_waits_to_start_and_starts_once_room_returns() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let queue = f.app.transcode_queue();
    queue.set_scratch_recheck_every(SCRATCH_RECHECK_NEVER);
    queue.set_scratch_free(2 * SOURCE_BYTES - 1);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(
        waiting.reason.as_deref(),
        Some(refusal::WAITING_FOR_SCRATCH_SPACE)
    );
    assert_eq!(
        fact(&waiting, refusal::REQUIRED_BYTES_FACT),
        Some((2 * SOURCE_BYTES).to_string().as_str()),
        "the pieces and the join's output"
    );
    assert_eq!(
        fact(&waiting, refusal::AVAILABLE_BYTES_FACT),
        Some((2 * SOURCE_BYTES - 1).to_string().as_str())
    );
    assert_eq!(queue.starts_waiting_for_scratch(), vec![job.id.clone()]);
    assert_eq!(queue.run_scratch_held_by(&job.id), None);
    let writes = f.jobs.writes();
    f.pass().await;
    assert_eq!(
        f.jobs.writes(),
        writes,
        "a wait already noted is not written again"
    );

    // Room returns: the recheck rings the dispatcher, and the job starts.
    queue.set_scratch_free(2 * SOURCE_BYTES);
    drain_rings(&f).await;
    let rounds = queue.scratch_waiting().3;
    queue.recheck_scratch();
    wait_for("the recheck to run", || async {
        (queue.scratch_waiting().3 > rounds).then_some(())
    })
    .await;
    assert!(queue.take_ring().await, "the recheck rang the dispatcher");
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.state, TranscodeJobState::Running);
    assert_eq!(running.reason, None);
    assert!(running.reason_facts.is_empty());
    assert_eq!(queue.run_scratch_held_by(&job.id), Some(2 * SOURCE_BYTES));
}

#[tokio::test]
async fn a_running_job_s_room_counts_against_other_starts_and_not_its_own_uploads() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let queue = f.app.transcode_queue();
    queue.set_scratch_recheck_every(SCRATCH_RECHECK_NEVER);
    // Room for one run and a byte short of a second.
    queue.set_scratch_free(4 * SOURCE_BYTES - 1);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut queued = Vec::new();
    for (worker, file) in [("One", "file-a"), ("Two", "file-b")] {
        f.worker(worker, software_worker()).await;
        queued.push(f.queue(&f.media_file(file).await, &profile).await.id);
    }
    f.pass().await;
    let (first, second) = (f.job(&queued[0]).await, f.job(&queued[1]).await);
    assert_eq!(first.state, TranscodeJobState::Running);
    assert_eq!(second.state, TranscodeJobState::Queued);
    assert_eq!(
        fact(&second, refusal::AVAILABLE_BYTES_FACT),
        Some((2 * SOURCE_BYTES - 1).to_string().as_str()),
        "the running job's room is counted as used"
    );
    assert!(
        f.app.transcode_scratch_room(&first.id).await,
        "the running job's uploads fit in the room it holds"
    );

    // An uploaded piece fills part of the room the run holds.
    let worker = first.worker_id.clone().expect("given a worker");
    f.app
        .record_transcode_piece(
            &worker,
            &first.id,
            TranscodePiece {
                run: first.run,
                segment: Some(0),
                path: scratch
                    .path()
                    .join("r1-v0.mkv")
                    .to_string_lossy()
                    .into_owned(),
                size: 1_000,
                crc: None,
                item: None,
            },
        )
        .await
        .expect("recorded");
    assert_eq!(
        queue.run_scratch_held_by(&first.id),
        Some(2 * SOURCE_BYTES - 1_000)
    );

    // The first job ends and gives its room back: the second starts.
    f.app
        .cancel_transcode_job(&f.admin, &first.id)
        .await
        .expect("cancelled");
    assert_eq!(queue.run_scratch_held_by(&first.id), None);
    f.pass().await;
    assert_eq!(f.job(&second.id).await.state, TranscodeJobState::Running);
}

/// A job's files leave scratch with the queue lock released: while their
/// removal is held, as on a stalled volume, the queue still answers, and
/// the files go once it runs.
#[tokio::test]
async fn removals_from_scratch_do_not_hold_the_queue() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let queue = f.app.transcode_queue();
    queue.set_scratch_free(u64::MAX);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let job = f.job(&job.id).await;
    let dir = scratch.path().join(&job.id);
    std::fs::create_dir_all(&dir).expect("job folder");
    let piece = dir.join("r1-v0.mkv");
    std::fs::write(&piece, b"piece").expect("piece");
    let worker = job.worker_id.clone().expect("given a worker");
    f.app
        .record_transcode_piece(
            &worker,
            &job.id,
            TranscodePiece {
                run: job.run,
                segment: Some(0),
                path: piece.to_string_lossy().into_owned(),
                size: 5,
                crc: None,
                item: None,
            },
        )
        .await
        .expect("recorded");

    queue.pause_scratch_tidying(true);
    f.app
        .cancel_transcode_job(&f.admin, &job.id)
        .await
        .expect("cancelled");
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Cancelled);
    assert!(piece.exists(), "its removal is still held");
    assert!(queue.scratch_tidy_queued() > 0);
    // The queue lock is free while the removal is held.
    tokio::time::timeout(
        std::time::Duration::from_secs(30),
        f.app.transcode_queue_order(),
    )
    .await
    .expect("the queue answers while a removal is held");

    queue.pause_scratch_tidying(false);
    tokio::time::timeout(std::time::Duration::from_secs(30), queue.scratch_tidied())
        .await
        .expect("the removals ran");
    assert!(!piece.exists(), "the recorded piece is removed");
    assert!(!dir.exists(), "the emptied job folder is removed");
}

#[tokio::test]
async fn a_new_run_deletes_only_the_unfinished_uploads_of_earlier_runs() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.run, 1);

    let folder = scratch.path().join(&job.id);
    std::fs::create_dir_all(&folder).expect("job folder");
    let earlier = ["r1-v0.part", "r1-side.part"];
    let kept = [
        "r2-v0.part",
        "r1-v0.mkv",
        "synthetic-notes.part",
        "r1-side.part.bak",
    ];
    for name in earlier.iter().chain(kept.iter()) {
        std::fs::write(folder.join(name), b"synthetic").expect("written");
    }

    // The job goes back to the queue and starts its second run.
    f.app
        .transcode_job_refused_by_worker(
            &worker,
            &job.id,
            crate::transcoding::jobs::TranscodeWorkerRefusal::HoldsAnother,
        )
        .await
        .expect("handled");
    f.pass().await;
    f.app
        .transcode_worker_status(&worker, None)
        .await
        .expect("answered");
    f.pass().await;
    assert_eq!(f.job(&job.id).await.run, 2);

    wait_for("the earlier run's uploads to go", || async {
        earlier
            .iter()
            .all(|name| !folder.join(name).exists())
            .then_some(())
    })
    .await;
    for name in kept {
        assert!(folder.join(name).exists(), "{name} is kept");
    }
}

#[tokio::test]
async fn a_worker_holding_another_job_gets_none_until_it_is_idle() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;

    f.app
        .transcode_job_refused_by_worker(
            &worker,
            &job.id,
            crate::transcoding::jobs::TranscodeWorkerRefusal::HoldsAnother,
        )
        .await
        .expect("handled");
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(f.job(&job.id).await.worker_id, None);

    f.app
        .transcode_worker_status(&worker, None)
        .await
        .expect("answered");
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
}

#[tokio::test]
async fn ended_jobs_go_with_history_retention_and_open_ones_stay() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let ended = f.queue(&f.media_file("file-a").await, &profile).await;
    let open = f.queue(&f.media_file("file-b").await, &profile).await;
    f.app
        .cancel_transcode_job(&f.admin, &ended.id)
        .await
        .expect("cancelled");

    assert_eq!(f.app.purge_ended_transcode_jobs(true, 0).await, 0);
    assert_eq!(f.app.purge_ended_transcode_jobs(false, 30).await, 0);
    let before_purge = Utc::now();
    assert!(f.job(&ended.id).await.finished_at.unwrap() <= before_purge);
    // Whatever ended before now is past a retention of no days.
    wait_until("the clock to pass the job's end", || async {
        Utc::now() > before_purge
    })
    .await;
    assert_eq!(f.app.purge_ended_transcode_jobs(false, 0).await, 1);
    assert!(f.app.transcode_job(&f.admin, &ended.id).await.is_err());
    assert_eq!(f.job(&open.id).await.state, TranscodeJobState::Queued);
}

#[cfg(unix)]
mod ssh_hosts {
    use std::os::unix::fs::PermissionsExt;
    use std::path::Path;

    use scryer_tunnel::test_support::{SshServerDouble, SshServerOptions};

    use super::*;
    use crate::transcoding::ssh_hosts::TranscodeSshHost;
    use crate::transcoding::ssh_hosts::dispatch::executor_id;
    use crate::transcoding::ssh_hosts::executor::tests::{LedgerEntry, OneProxy, proxy_for};
    use crate::transcoding::ssh_hosts::executor::{SshFfmpegProbe, SshProbeFacts};
    use crate::transcoding::ssh_hosts::host_ops::PID_FILE_NAME;
    use crate::transcoding::workers::capabilities::WorkerCodec;

    /// Two segments, progress and a side stream, then a clean exit.
    const FINISHING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
         printf 'segment zero' > v0000.mkv\n\
         printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
         printf 'segment one!' > v0001.mkv\n\
         printf 'v0001.mkv,6.0,12.0\\n' >> v.csv\n\
         printf 'side stream bytes'\n\
         exit 0";

    /// One segment, then a wait to be ended.
    const WAITING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
         printf 'segment zero' > v0000.mkv\n\
         printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
         trap 'kill \"$s\" 2>/dev/null; exit 0' TERM\n\
         sleep 600 </dev/null >/dev/null 2>&1 &\n\
         s=$!\n\
         wait \"$s\"";

    struct Lab {
        f: Fixture,
        _server: SshServerDouble,
        _ledger: LedgerEntry,
        dir: tempfile::TempDir,
        host: TranscodeSshHost,
        assembler: Arc<CountingAssembler>,
    }

    impl Lab {
        async fn new(name: &str, ffmpeg_body: &str) -> Self {
            let lab = Self::build(name, ffmpeg_body, true).await;
            lab.f.app.transcode_queue().ssh.mark_ready(&lab.host.id);
            lab
        }

        /// A host whose SSH server refuses remote forwards, not yet probed.
        async fn without_forwarding(name: &str, ffmpeg_body: &str) -> Self {
            Self::build(name, ffmpeg_body, false).await
        }

        async fn build(name: &str, ffmpeg_body: &str, forwarding: bool) -> Self {
            let mut f = fixture();
            let server = SshServerDouble::start(SshServerOptions {
                allow_exec: true,
                allow_remote_forwarding: forwarding,
                ..SshServerOptions::default()
            })
            .await;
            let ledger = LedgerEntry::new(name);
            let dir = tempfile::tempdir().expect("dir");
            let scryer_scratch = dir.path().join("scryer-scratch");
            let host_scratch = dir.path().join("host-scratch");
            std::fs::create_dir_all(&scryer_scratch).expect("scratch");
            std::fs::create_dir_all(&host_scratch).expect("host scratch");
            let ffmpeg = dir.path().join("fake-ffmpeg");
            std::fs::write(&ffmpeg, format!("#!/bin/sh\n{ffmpeg_body}\n")).expect("ffmpeg");
            std::fs::set_permissions(&ffmpeg, std::fs::Permissions::from_mode(0o755))
                .expect("chmod");
            f.app.services.integrations.proxy_configs =
                Arc::new(OneProxy(Some(proxy_for(&ledger.0, server.addr()))));
            f.app.services.config.transcode_scratch = Some(scryer_scratch);
            let assembler = Arc::new(CountingAssembler::default());
            f.app.services.config.transcode_assembler = assembler.clone();
            let now = Utc::now();
            let host = TranscodeSshHost {
                id: format!("synthetic-host-{name}"),
                name: format!("Synthetic {name}"),
                proxy_config_id: ledger.0.clone(),
                ffmpeg_path: ffmpeg.to_string_lossy().into_owned(),
                scratch_dir: host_scratch.to_string_lossy().into_owned(),
                is_enabled: true,
                created_at: now,
                updated_at: now,
                cpu_threads: Default::default(),
            };
            let executors = &f.app.services.config.transcode_executors;
            executors.create_ssh_host(host.clone()).await.expect("host");
            let svt = PlannedEncoder::SvtAv1.ffmpeg_name().to_string();
            let probe = SshFfmpegProbe {
                probed_at: now,
                reason: None,
                message: None,
                facts: SshProbeFacts {
                    ffmpeg_version: Some(
                        "ffmpeg version 8.1-synthetic Copyright (c) 2000-2026".to_string(),
                    ),
                    capabilities: Some(WorkerCapabilities {
                        ffmpeg: WorkerFfmpegCapabilities {
                            encoders: [svt.as_str(), "libopus"]
                                .into_iter()
                                .map(|name| WorkerCodec {
                                    name: name.to_string(),
                                    ..WorkerCodec::default()
                                })
                                .collect(),
                            // The fake ffmpeg lists no filters or decoders:
                            // nothing is claimed about them.
                            unavailable: vec![
                                crate::transcoding::workers::capabilities::WorkerFfmpegListing::Filters,
                                crate::transcoding::workers::capabilities::WorkerFfmpegListing::Decoders,
                            ],
                            video_encoders: vec![WorkerVideoEncoderDetail {
                                name: svt,
                                bit_depths: vec![8, 10],
                                ..WorkerVideoEncoderDetail::default()
                            }],
                            ..WorkerFfmpegCapabilities::default()
                        },
                        ..WorkerCapabilities::default()
                    }),
                    ..SshProbeFacts::default()
                },
            };
            executors
                .record_ssh_host_probe(&host.id, &probe)
                .await
                .expect("probe kept");
            Self {
                f,
                _server: server,
                _ledger: ledger,
                dir,
                host,
                assembler,
            }
        }

        /// A job on a synthetic source file.
        async fn job(&self) -> TranscodeJob {
            let source = self.dir.path().join("source.mkv");
            let bytes: Vec<u8> = (0..300_000u32).map(|index| (index % 241) as u8).collect();
            std::fs::write(&source, bytes).expect("source");
            let profile = self
                .f
                .profile("Archive", TranscodeHardware::PreferGpu)
                .await;
            let file = self.f.media_file_at("file-ssh", &source).await;
            self.f.queue(&file, &profile).await
        }

        /// Only the pid file is left in the host's scratch folder.
        fn host_scratch_left(&self) -> Vec<String> {
            let mut left: Vec<String> = std::fs::read_dir(&self.host.scratch_dir)
                .expect("host scratch")
                .map(|entry| {
                    entry
                        .expect("entry")
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                })
                .filter(|name| name != PID_FILE_NAME)
                .collect();
            left.sort();
            left
        }
    }

    #[tokio::test]
    async fn an_ssh_host_runs_a_queued_job_and_its_pieces_reach_the_join() {
        let lab = Lab::new("done", FINISHING).await;
        let job = lab.job().await;

        lab.f.pass().await;

        assert_eq!(
            lab.f.job(&job.id).await.worker_id.as_deref(),
            Some(executor_id(&lab.host.id).as_str())
        );
        wait_until(
            "the join to be asked for, or the job to leave the host",
            || async {
                // A job that is assembling has already left its worker, so
                // only a job back in the queue or ended has left the host
                // without a join.
                lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
                    || matches!(
                        lab.f.job(&job.id).await.state,
                        TranscodeJobState::Queued
                            | TranscodeJobState::Failed
                            | TranscodeJobState::Refused
                            | TranscodeJobState::Cancelled
                    )
            },
        )
        .await;
        let after = lab.f.job(&job.id).await;
        assert_eq!(
            lab.assembler.calls.load(AtomicOrdering::SeqCst),
            1,
            "{:?} {:?} {:?}",
            after.state,
            after.reason,
            after.detail
        );
        wait_until("the host's run folder to go", || async {
            lab.host_scratch_left().is_empty()
        })
        .await;
        assert!(
            Path::new(&lab.host.scratch_dir)
                .join(PID_FILE_NAME)
                .exists()
        );
    }

    #[tokio::test]
    async fn a_cancelled_job_ends_its_ssh_run_and_leaves_nothing_on_the_host() {
        let lab = Lab::new("cancel", WAITING).await;
        let job = lab.job().await;
        lab.f.pass().await;
        wait_until("the first segment to be kept", || async {
            lab.f.job(&job.id).await.ledger.pieces.len() == 1
        })
        .await;

        lab.f
            .app
            .cancel_transcode_job(&lab.f.admin, &job.id)
            .await
            .expect("cancelled");

        assert_eq!(lab.f.job(&job.id).await.state, TranscodeJobState::Cancelled);
        wait_until("the host's run to end and be cleaned up", || async {
            lab.host_scratch_left().is_empty()
                && !lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id)
        })
        .await;
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 0);
    }

    #[tokio::test]
    async fn a_host_disabled_mid_job_gives_the_job_back_to_the_queue() {
        let lab = Lab::new("disable", WAITING).await;
        let job = lab.job().await;
        lab.f.pass().await;
        wait_until("the first segment to be kept", || async {
            lab.f.job(&job.id).await.ledger.pieces.len() == 1
        })
        .await;

        lab.f
            .app
            .services
            .config
            .transcode_executors
            .set_ssh_host_enabled(&lab.host.id, false, Utc::now())
            .await
            .expect("disabled");
        lab.f.pass().await;

        let requeued = lab.f.job(&job.id).await;
        assert_eq!(requeued.state, TranscodeJobState::Queued);
        assert_eq!(requeued.worker_id, None);
        assert_eq!(
            requeued.ledger.pieces.len(),
            1,
            "the finished segment stays for the next run to go on from"
        );
        wait_until("the host's run to end and be cleaned up", || async {
            lab.host_scratch_left().is_empty()
                && !lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id)
        })
        .await;
    }

    #[tokio::test]
    async fn a_host_that_fails_its_probe_is_not_probed_again_at_once() {
        use crate::transcoding::ssh_hosts::refusal;

        // The probe runs this ffmpeg outside any run folder: it writes nothing.
        let lab = Lab::without_forwarding("probe-retry", "exit 0").await;
        let job = lab.job().await;
        let ssh = &lab.f.app.transcode_queue().ssh;

        lab.f.pass().await;
        wait_until("the probe to fail", || async {
            matches!(ssh.probe_state(&lab.host.id), (false, Some(_)))
        })
        .await;
        let failed = ssh.probe_state(&lab.host.id);
        assert!(
            refusal::ALL.contains(&failed.1.expect("held")),
            "{failed:?}"
        );

        // A pass starts a probe synchronously when it wants one; none is
        // started before the retry interval has gone by.
        for _ in 0..3 {
            lab.f.pass().await;
            assert_eq!(ssh.probe_state(&lab.host.id), failed);
        }
        let held = lab.f.job(&job.id).await;
        assert_eq!(held.state, TranscodeJobState::Queued);
        assert_eq!(held.worker_id, None);
    }

    #[tokio::test]
    async fn a_host_that_refuses_forwards_gives_a_link_job_back_with_why_and_stays_usable() {
        use crate::transcoding::ssh_hosts::refusal;

        let lab = Lab::build("no-forward", FINISHING, false).await;
        let ssh = &lab.f.app.transcode_queue().ssh;
        ssh.mark_ready(&lab.host.id);
        let job = lab.job().await;

        lab.f.pass().await;
        wait_until("the run to give the job back", || async {
            let job = lab.f.job(&job.id).await;
            job.state == TranscodeJobState::Queued && job.reason.is_some()
        })
        .await;

        let back = lab.f.job(&job.id).await;
        assert_eq!(back.reason.as_deref(), Some(refusal::FORWARD_UNAVAILABLE));
        let cause = back
            .reason_facts
            .iter()
            .find(|fact| fact.key == refusal::FORWARD_CAUSE_FACT)
            .expect("the cause is kept");
        assert_eq!(
            cause.value,
            RefusalFactValue::Text(refusal::FORWARD_REFUSED.to_string())
        );
        // The host is not held: it still takes jobs whose source is mapped.
        assert_eq!(ssh.probe_state(&lab.host.id), (false, None));
        assert!(ssh.link_blocked(&lab.host.id));
        let shown = lab
            .f
            .app
            .transcode_ssh_host_forwards(&lab.f.admin, std::slice::from_ref(&lab.host.id))
            .await
            .expect("forwards");
        let (reason, facts) = shown.get(&lab.host.id).expect("shown on the host");
        assert_eq!(*reason, refusal::FORWARD_UNAVAILABLE);
        assert!(
            facts
                .iter()
                .any(|fact| fact.key == refusal::FORWARD_ADDRESS_FACT)
        );

        // The job reads over the link, so it is not given to the host again
        // while the forward stays unavailable.
        for _ in 0..2 {
            lab.f.pass().await;
            let waiting = lab.f.job(&job.id).await;
            assert_eq!(waiting.state, TranscodeJobState::Queued);
            assert_eq!(waiting.worker_id, None);
        }
        assert_eq!(
            lab.f.waiting_for(&job).await,
            Some(refusal::FORWARD_UNAVAILABLE.to_string())
        );
        assert!(!ssh.runs(&lab.host.id, &job.id));
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 0);
    }

    #[tokio::test]
    async fn a_host_without_a_forward_still_runs_a_job_whose_source_is_mapped() {
        let lab = Lab::build("mapped-no-forward", FINISHING, false).await;
        let ssh = &lab.f.app.transcode_queue().ssh;
        ssh.mark_ready(&lab.host.id);
        let prefix = lab.dir.path().to_string_lossy().into_owned();
        lab.f
            .app
            .set_transcode_storage_mappings(
                &lab.f.admin,
                &crate::transcoding::executors::ExecutorRef::SshHost(lab.host.id.clone()),
                vec![crate::transcoding::storage_mappings::StorageMappingInput {
                    scryer_prefix: prefix.clone(),
                    host_prefix: prefix,
                }],
            )
            .await
            .expect("mapped");
        let job = lab.job().await;

        // The first pass takes the mapped-source choice; a later one starts
        // the job with it.
        wait_until("the job to start on the host", || async {
            lab.f.pass().await;
            lab.f.job(&job.id).await.worker_id.is_some()
        })
        .await;
        wait_until("the join to be asked for", || async {
            lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
        })
        .await;
        let done = lab.f.job(&job.id).await;
        assert_eq!(
            done.ledger
                .mapped
                .as_ref()
                .map(|choice| choice.source.is_some()),
            Some(true),
            "{:?}",
            done.ledger.mapped
        );
    }

    mod run_dir_sweep {
        use super::*;
        use crate::transcoding::ssh_hosts::host_ops::{RUN_DIR_PREFIX, RUN_MARKER_NAME};

        /// A run folder in the host's scratch folder, as a run of `marked_for`
        /// would have left it, holding `names`.
        fn run_folder(lab: &Lab, job_id: &str, marked_for: Option<&str>, names: &[&str]) {
            let dir = Path::new(&lab.host.scratch_dir).join(format!("{RUN_DIR_PREFIX}{job_id}"));
            std::fs::create_dir_all(&dir).expect("run folder");
            if let Some(marked_for) = marked_for {
                std::fs::write(
                    dir.join(RUN_MARKER_NAME),
                    format!("scryer-transcode-run\n{marked_for}\n"),
                )
                .expect("marker");
            }
            for name in names {
                std::fs::write(dir.join(name), b"synthetic bytes").expect("file");
            }
        }

        fn left_in(lab: &Lab) -> Vec<String> {
            let mut left = Vec::new();
            for entry in std::fs::read_dir(&lab.host.scratch_dir).expect("scratch") {
                let entry = entry.expect("entry");
                let name = entry.file_name().to_string_lossy().into_owned();
                if entry.path().is_dir() {
                    let mut inner: Vec<String> = std::fs::read_dir(entry.path())
                        .expect("folder")
                        .map(|inner| {
                            inner
                                .expect("entry")
                                .file_name()
                                .to_string_lossy()
                                .into_owned()
                        })
                        .collect();
                    inner.sort();
                    left.push(format!("{name}/[{}]", inner.join(",")));
                } else {
                    left.push(name);
                }
            }
            left.sort();
            left
        }

        /// A job on its own synthetic source; cancelled when `ended`.
        async fn job_named(lab: &Lab, name: &str, ended: bool) -> TranscodeJob {
            let source = lab.dir.path().join(format!("{name}.mkv"));
            std::fs::write(&source, vec![7u8; 4096]).expect("source");
            let profile = lab
                .f
                .profile(&format!("Profile {name}"), TranscodeHardware::PreferGpu)
                .await;
            let file = lab.f.media_file_at(&format!("file-{name}"), &source).await;
            let job = lab.f.queue(&file, &profile).await;
            if ended {
                lab.f
                    .app
                    .cancel_transcode_job(&lab.f.admin, &job.id)
                    .await
                    .expect("cancelled");
            }
            job
        }

        async fn sweep(lab: &Lab) -> (usize, usize) {
            let session = lab
                .f
                .app
                .ssh_executor()
                .session(&lab.host)
                .await
                .expect("session");
            lab.f.app.sweep_ssh_run_dirs(&lab.host, &session).await
        }

        #[tokio::test]
        async fn only_folders_scryer_made_for_ended_jobs_are_removed() {
            let lab = Lab::build("sweep", "exit 0", true).await;
            let ended = job_named(&lab, "ended", true).await;
            let ended_foreign = job_named(&lab, "ended-foreign", true).await;
            let ended_unmarked = job_named(&lab, "ended-unmarked", true).await;
            let ended_other_marker = job_named(&lab, "ended-other-marker", true).await;
            let open = job_named(&lab, "open", false).await;
            assert_eq!(lab.f.job(&open.id).await.state, TranscodeJobState::Queued);

            // Removed: made by Scryer for an ended job, holding only its
            // pass files.
            run_folder(
                &lab,
                &ended.id,
                Some(&ended.id),
                &["v.csv", "v0000.mkv", "v0001.mkv"],
            );
            // Kept: an operator's file sits in it.
            run_folder(
                &lab,
                &ended_foreign.id,
                Some(&ended_foreign.id),
                &["v0000.mkv", "notes.txt"],
            );
            // Kept: no marker, so not proven Scryer's.
            run_folder(&lab, &ended_unmarked.id, None, &["v0000.mkv"]);
            // Kept: the marker names another job.
            run_folder(
                &lab,
                &ended_other_marker.id,
                Some(&ended.id),
                &["v0000.mkv"],
            );
            // Kept: its job may still run.
            run_folder(&lab, &open.id, Some(&open.id), &["v0000.mkv"]);
            // Kept: a job this Scryer does not store (another Scryer's, say).
            let unknown = "0f0e0d0c-0000-4000-8000-000000000000";
            run_folder(&lab, unknown, Some(unknown), &["v0000.mkv"]);
            // Kept: the operator's own things beside the run folders.
            let scratch = Path::new(&lab.host.scratch_dir);
            std::fs::write(scratch.join("operator-notes.txt"), b"keep").expect("notes");
            std::fs::create_dir_all(scratch.join("operator-folder")).expect("folder");
            std::fs::write(scratch.join(format!("{RUN_DIR_PREFIX}a-file")), b"keep").expect("file");
            std::fs::write(scratch.join(PID_FILE_NAME), b"").expect("pid file");

            let before = left_in(&lab);
            let (removed, kept) = sweep(&lab).await;

            assert_eq!((removed, kept), (1, 5));
            let ended_dir = format!("{RUN_DIR_PREFIX}{}", ended.id);
            let mut expected: Vec<String> = before
                .into_iter()
                .filter(|entry| !entry.starts_with(&format!("{ended_dir}/")))
                .collect();
            expected.sort();
            assert_eq!(left_in(&lab), expected);

            // A second look removes nothing more.
            assert_eq!(sweep(&lab).await, (0, 5));
            assert_eq!(left_in(&lab), expected);
        }

        #[tokio::test]
        async fn a_removal_that_fails_keeps_the_folder_and_its_marker() {
            let lab = Lab::build("sweep-fail", "exit 0", true).await;
            let ended = job_named(&lab, "ended", true).await;
            run_folder(&lab, &ended.id, Some(&ended.id), &["v.csv"]);
            // A segment name that is a folder: `rm` without recursion
            // refuses it, and the sweep stops there.
            let dir =
                Path::new(&lab.host.scratch_dir).join(format!("{RUN_DIR_PREFIX}{}", ended.id));
            std::fs::create_dir_all(dir.join("v0000.mkv")).expect("folder named like a segment");
            std::fs::write(dir.join("v0000.mkv").join("inside.bin"), b"keep").expect("inside");

            assert_eq!(sweep(&lab).await, (0, 1));
            assert!(dir.join(RUN_MARKER_NAME).is_file());
            assert!(dir.join("v0000.mkv").join("inside.bin").is_file());
        }

        #[tokio::test]
        async fn a_scratch_folder_that_cannot_be_listed_removes_nothing() {
            let lab = Lab::build("sweep-missing", "exit 0", true).await;
            let ended = job_named(&lab, "ended", true).await;
            run_folder(&lab, &ended.id, Some(&ended.id), &["v.csv"]);
            let mut host = lab.host.clone();
            host.scratch_dir = lab
                .dir
                .path()
                .join("missing-scratch")
                .to_string_lossy()
                .into_owned();
            let session = lab
                .f
                .app
                .ssh_executor()
                .session(&host)
                .await
                .expect("session");
            assert_eq!(lab.f.app.sweep_ssh_run_dirs(&host, &session).await, (0, 0));
            assert!(
                Path::new(&lab.host.scratch_dir)
                    .join(format!("{RUN_DIR_PREFIX}{}", ended.id))
                    .join("v.csv")
                    .is_file()
            );
        }

        #[tokio::test]
        async fn a_finished_run_leaves_no_folder_and_no_marker() {
            let lab = Lab::new("sweep-finish", FINISHING).await;
            let job = lab.job().await;
            lab.f.pass().await;
            wait_until("the run's folder to go", || async {
                lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
                    && lab.host_scratch_left().is_empty()
            })
            .await;
            assert!(!lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id));
        }
    }

    #[tokio::test]
    async fn a_panicking_ssh_run_fails_its_job_and_frees_the_host() {
        let lab = Lab::new("panic", FINISHING).await;
        let job = lab.job().await;
        lab.f.app.transcode_queue().ssh.panic_next_run();

        lab.f.pass().await;
        wait_until("the panicking run to fail its job", || async {
            lab.f.job(&job.id).await.state != TranscodeJobState::Running
                && !lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id)
        })
        .await;
        let failed = lab.f.job(&job.id).await;
        assert_eq!(
            failed.state,
            TranscodeJobState::Failed,
            "{:?}",
            failed.detail
        );
        assert_eq!(failed.reason.as_deref(), Some(refusal::RUN_PANICKED));
        assert_eq!(
            fact(&failed, refusal::PHASE_FACT),
            Some(refusal::PHASE_PASS)
        );
        assert!(
            failed
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("synthetic panic")),
            "{:?}",
            failed.detail
        );
        assert_eq!(failed.run, 1, "no second run of a panicked job");
        assert!(lab.f.run(&failed).await.is_none(), "its run ended");
    }

    #[tokio::test]
    async fn an_ssh_ffmpeg_killed_by_a_signal_fails_its_job_at_once() {
        let body = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
             printf 'segment zero' > v0000.mkv\n\
             printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
             kill -ABRT $$";
        // ABRT: the test SSH server names only some signals on the channel
        // (OpenSSH names every one); ABRT is among them.
        let lab = Lab::new("crash", body).await;
        let job = lab.job().await;

        lab.f.pass().await;
        wait_until("the crashed run to fail its job", || async {
            lab.f.job(&job.id).await.state != TranscodeJobState::Running
                && !lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id)
        })
        .await;
        let failed = lab.f.job(&job.id).await;
        assert_eq!(
            failed.state,
            TranscodeJobState::Failed,
            "{:?}",
            failed.detail
        );
        assert_eq!(
            failed.reason.as_deref(),
            Some(refusal::FFMPEG_CRASHED),
            "{:?} {:?}",
            failed.failure,
            failed.detail
        );
        assert_eq!(fact(&failed, refusal::SIGNAL_FACT), Some("ABRT"));
        assert_eq!(failed.run, 1, "no second run of a crashed job");
        assert!(lab.f.run(&failed).await.is_none(), "its run ended");
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 0);
    }

    /// x265 refuses to open for Dolby Vision 8.1 without a mastering
    /// display: the job fails at once with a code, no second run is
    /// started and nothing of it is joined, so the original stays.
    #[tokio::test]
    async fn an_ssh_x265_refusing_dolby_vision_without_a_mastering_display_fails_its_job_at_once() {
        let body = "printf 'x265 [error]: Dolby Vision profile - 8.1 requires Mastering display color volume information\\n' >&2\n\
             printf '[libx265 @ 0x1] [error] Cannot open libx265 encoder.\\n' >&2\n\
             exit 183";
        let lab = Lab::new("dv-mastering", body).await;
        let job = lab.job().await;

        lab.f.pass().await;
        wait_until("the refused run to fail its job", || async {
            lab.f.job(&job.id).await.state != TranscodeJobState::Running
                && !lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id)
        })
        .await;
        let failed = lab.f.job(&job.id).await;
        assert_eq!(
            failed.state,
            TranscodeJobState::Failed,
            "{:?}",
            failed.detail
        );
        assert_eq!(
            failed.reason.as_deref(),
            Some(refusal::DOLBY_VISION_NEEDS_MASTERING_DISPLAY),
            "{:?} {:?}",
            failed.failure,
            failed.detail
        );
        assert_eq!(fact(&failed, refusal::EXIT_CODE_FACT), Some("183"));
        assert_eq!(failed.run, 1, "no second run");
        assert!(lab.f.run(&failed).await.is_none(), "its run ended");
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 0);
    }

    /// Scryer died while it drove a pass on an SSH host: the next start
    /// fails the job and starts nothing of it. After a clean shutdown the
    /// same job is taken up again instead.
    #[tokio::test]
    async fn a_restart_fails_an_ssh_run_scryer_died_under_and_resumes_a_cleanly_stopped_one() {
        for clean in [false, true] {
            let lab = Lab::new(if clean { "stop-clean" } else { "stop-dead" }, WAITING).await;
            let job = lab.job().await;
            lab.f.pass().await;
            wait_until("the first segment to be kept", || async {
                lab.f.job(&job.id).await.ledger.pieces.len() == 1
            })
            .await;
            if clean {
                lab.f.app.stop_transcoding_for_shutdown().await;
            } else {
                let mut died = lab.f.job(&job.id).await;
                deaths_spent(&mut died, refusal::PHASE_PASS);
                lab.f.jobs.inner.update(&died, None).await.expect("stored");
            }
            // The new process probes the host before its next job; that probe
            // runs outside any run folder, so its ffmpeg writes nothing.
            std::fs::write(&lab.host.ffmpeg_path, "#!/bin/sh\nexit 0\n").expect("ffmpeg");

            let app = restarted(&lab.f);
            app.transcode_dispatch_pass().await.expect("dispatch pass");
            let after = read_job(&app, &lab.f, &job.id).await;
            if clean {
                assert_ne!(after.state, TranscodeJobState::Failed, "{:?}", after.reason);
                assert_ne!(after.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
            } else {
                assert_eq!(after.state, TranscodeJobState::Failed);
                assert_eq!(after.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
                assert_eq!(fact(&after, refusal::PHASE_FACT), Some(refusal::PHASE_PASS));
                assert_eq!(after.run, 1, "nothing of it starts again");
            }

            // The run the first process left is ended by hand here.
            lab.f
                .app
                .cancel_transcode_job(&lab.f.admin, &job.id)
                .await
                .expect("cancelled");
            wait_until("the first process's SSH run to end", || async {
                !lab.f.app.transcode_queue().ssh.runs(&lab.host.id, &job.id)
            })
            .await;
        }
    }
}

#[cfg(unix)]
mod local_ffmpeg {
    use std::os::unix::fs::PermissionsExt;
    use std::path::PathBuf;

    use super::*;
    use crate::host_tier::HostTier;
    use crate::transcoding::local_ffmpeg::probe::LocalProbe;
    use crate::transcoding::local_ffmpeg::{
        InMemoryManagedFfmpeg, LOCAL_EXECUTOR_ID, refusal as local_refusal,
    };
    use crate::transcoding::workers::capabilities::WorkerCodec;

    const VERSION: &str = "ffmpeg version 8.1-synthetic Copyright (c) 2000-2026";

    /// Two segments, progress and a side stream, then a clean exit.
    const FINISHING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
         printf 'segment zero' > v0000.mkv\n\
         printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
         printf 'segment one!' > v0001.mkv\n\
         printf 'v0001.mkv,6.0,12.0\\n' >> v.csv\n\
         printf 'side stream bytes'\n\
         exit 0";

    /// One segment, then a wait to be ended.
    const WAITING: &str = "printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
         printf 'segment zero' > v0000.mkv\n\
         printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
         exec sleep 600 </dev/null >/dev/null 2>&1";

    struct Lab {
        f: Fixture,
        dir: tempfile::TempDir,
        ffmpeg: PathBuf,
        managed: Arc<InMemoryManagedFfmpeg>,
        assembler: Arc<CountingAssembler>,
    }

    impl Lab {
        /// A standard host whose local ffmpeg is installed, probed and
        /// turned on.
        async fn new(ffmpeg_body: &str) -> Self {
            let mut f = fixture();
            let dir = tempfile::tempdir().expect("dir");
            let scratch = dir.path().join("scryer-scratch");
            std::fs::create_dir_all(&scratch).expect("scratch");
            let ffmpeg = dir.path().join("fake-ffmpeg");
            std::fs::write(&ffmpeg, format!("#!/bin/sh\n{ffmpeg_body}\n")).expect("ffmpeg");
            std::fs::set_permissions(&ffmpeg, std::fs::Permissions::from_mode(0o755))
                .expect("chmod");
            f.app.services.config.transcode_scratch = Some(scratch);
            let managed = Arc::new(InMemoryManagedFfmpeg::new(Some(ffmpeg.clone())));
            f.app.services.config.managed_ffmpeg = managed.clone();
            let assembler = Arc::new(CountingAssembler::default());
            f.app.services.config.transcode_assembler = assembler.clone();
            let local = &f.app.transcode_queue().local;
            local.set_host_tier(HostTier::Standard);
            let svt = PlannedEncoder::SvtAv1.ffmpeg_name().to_string();
            local.set_probe(LocalProbe {
                path: ffmpeg.clone(),
                refused: None,
                version: Some(VERSION.to_string()),
                capabilities: Some(Arc::new(WorkerCapabilities {
                    ffmpeg: WorkerFfmpegCapabilities {
                        encoders: [svt.as_str(), "libopus"]
                            .into_iter()
                            .map(|name| WorkerCodec {
                                name: name.to_string(),
                                ..WorkerCodec::default()
                            })
                            .collect(),
                        unavailable: vec![
                            crate::transcoding::workers::capabilities::WorkerFfmpegListing::Filters,
                            crate::transcoding::workers::capabilities::WorkerFfmpegListing::Decoders,
                        ],
                        video_encoders: vec![WorkerVideoEncoderDetail {
                            name: svt,
                            bit_depths: vec![8, 10],
                            ..WorkerVideoEncoderDetail::default()
                        }],
                        ..WorkerFfmpegCapabilities::default()
                    },
                    ..WorkerCapabilities::default()
                })),
            });
            f.app
                .set_transcode_local_ffmpeg_enabled(&f.admin, true)
                .await
                .expect("enabled");
            Self {
                f,
                dir,
                ffmpeg,
                managed,
                assembler,
            }
        }

        async fn job(&self) -> TranscodeJob {
            self.job_named("file-local").await
        }

        /// A queued job for a source of its own, named `name`.
        async fn job_named(&self, name: &str) -> TranscodeJob {
            let source = self.dir.path().join(format!("{name}.mkv"));
            let bytes: Vec<u8> = (0..300_000u32).map(|index| (index % 241) as u8).collect();
            std::fs::write(&source, bytes).expect("source");
            let profile = match self
                .f
                .app
                .list_transcode_profiles(&self.f.admin)
                .await
                .ok()
                .and_then(|profiles| profiles.into_iter().find(|p| p.name == "Archive"))
            {
                Some(profile) => profile.id,
                None => {
                    self.f
                        .profile("Archive", TranscodeHardware::PreferGpu)
                        .await
                }
            };
            let file = self.f.media_file_at(name, &source).await;
            self.f.queue(&file, &profile).await
        }

        /// What is left in the job's folder in Scryer's scratch.
        fn job_dir_left(&self, job_id: &str) -> Vec<String> {
            let dir = self.dir.path().join("scryer-scratch").join(job_id);
            let Ok(entries) = std::fs::read_dir(dir) else {
                return Vec::new();
            };
            let mut left: Vec<String> = entries
                .map(|entry| {
                    entry
                        .expect("entry")
                        .file_name()
                        .to_string_lossy()
                        .into_owned()
                })
                .collect();
            left.sort();
            left
        }
    }

    #[tokio::test]
    async fn the_local_ffmpeg_runs_a_queued_job_and_its_pieces_reach_the_join() {
        let lab = Lab::new(FINISHING).await;
        let job = lab.job().await;

        lab.f.pass().await;

        let started = lab.f.job(&job.id).await;
        assert_eq!(started.worker_id.as_deref(), Some(LOCAL_EXECUTOR_ID));
        // The job says what kind of executor it was given to.
        assert_eq!(
            started.executor,
            crate::transcoding::jobs::TranscodeExecutorKind::ScryerFfmpeg
        );
        wait_until(
            "the join to be asked for, or the job to leave the local ffmpeg",
            || async {
                lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
                    || matches!(
                        lab.f.job(&job.id).await.state,
                        TranscodeJobState::Queued
                            | TranscodeJobState::Failed
                            | TranscodeJobState::Refused
                            | TranscodeJobState::Cancelled
                    )
            },
        )
        .await;
        let after = lab.f.job(&job.id).await;
        assert_eq!(
            lab.assembler.calls.load(AtomicOrdering::SeqCst),
            1,
            "{:?} {:?} {:?}",
            after.state,
            after.reason,
            after.detail
        );
        wait_until("the local run to end", || async {
            !lab.f.app.transcode_queue().local.runs(&job.id)
        })
        .await;
        assert!(
            lab.job_dir_left(&job.id)
                .iter()
                .all(|name| !name.starts_with("run-")),
            "{:?}",
            lab.job_dir_left(&job.id)
        );
    }

    #[tokio::test]
    async fn a_cancelled_job_ends_its_local_run() {
        let lab = Lab::new(WAITING).await;
        let job = lab.job().await;
        lab.f.pass().await;
        wait_until("the first segment to be kept", || async {
            lab.f.job(&job.id).await.ledger.pieces.len() == 1
        })
        .await;

        lab.f
            .app
            .cancel_transcode_job(&lab.f.admin, &job.id)
            .await
            .expect("cancelled");

        assert_eq!(lab.f.job(&job.id).await.state, TranscodeJobState::Cancelled);
        let job_dir = lab.dir.path().join("scryer-scratch").join(&job.id);
        wait_until(
            "the local run to end and the job's folder to go",
            || async { !lab.f.app.transcode_queue().local.runs(&job.id) && !job_dir.exists() },
        )
        .await;
        assert!(lab.dir.path().join("scryer-scratch").exists());
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 0);
    }

    #[tokio::test]
    async fn an_uninstalled_ffmpeg_mid_job_gives_the_job_back_to_the_queue() {
        let lab = Lab::new(WAITING).await;
        let job = lab.job().await;
        lab.f.pass().await;
        wait_until("the first segment to be kept", || async {
            lab.f.job(&job.id).await.ledger.pieces.len() == 1
        })
        .await;

        lab.managed.set(None);
        lab.f.pass().await;

        let requeued = lab.f.job(&job.id).await;
        assert_eq!(requeued.state, TranscodeJobState::Queued);
        assert_eq!(requeued.worker_id, None);
        wait_until("the local run to end", || async {
            !lab.f.app.transcode_queue().local.runs(&job.id)
        })
        .await;
        let _ = &lab.ffmpeg;
    }

    #[tokio::test]
    async fn an_ffmpeg_that_fails_before_any_work_ends_the_run_and_is_held() {
        let lab = Lab::new("exit 1").await;
        let job = lab.job().await;

        lab.f.pass().await;

        wait_until("the local run to end with the executor held", || async {
            let local = &lab.f.app.transcode_queue().local;
            local.hold_reason().is_some() && !local.runs(&job.id)
        })
        .await;
        let after = lab.f.job(&job.id).await;
        assert!(
            matches!(
                after.state,
                TranscodeJobState::Queued | TranscodeJobState::Failed
            ),
            "{:?}",
            after.state
        );
        // Held until a probe: no view offers it to the dispatcher meanwhile.
        assert!(
            lab.f
                .app
                .transcode_worker_views_for_dispatch()
                .await
                .expect("views")
                .iter()
                .all(|view| view.worker.id != LOCAL_EXECUTOR_ID || !view.takes_jobs)
        );
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 0);
        assert!(
            lab.job_dir_left(&job.id)
                .iter()
                .all(|name| !name.starts_with("run-"))
        );
    }

    #[tokio::test]
    async fn the_local_ffmpeg_exists_only_when_installed_turned_on_and_not_small() {
        let lab = Lab::new(FINISHING).await;
        let views = || async {
            lab.f
                .app
                .transcode_worker_views_for_dispatch()
                .await
                .expect("views")
                .into_iter()
                .filter(|view| view.worker.id == LOCAL_EXECUTOR_ID)
                .collect::<Vec<_>>()
        };
        let shown = views().await;
        assert_eq!(shown.len(), 1);
        assert!(shown[0].takes_jobs);

        lab.managed.set(None);
        assert!(views().await.is_empty());
        lab.managed.set(Some(lab.ffmpeg.clone()));

        lab.f
            .app
            .set_transcode_local_ffmpeg_enabled(&lab.f.admin, false)
            .await
            .expect("turned off");
        assert!(views().await.is_empty());

        let local = &lab.f.app.transcode_queue().local;
        local.set_host_tier(HostTier::Small);
        let refused = lab
            .f
            .app
            .set_transcode_local_ffmpeg_enabled(&lab.f.admin, true)
            .await
            .expect_err("refused on a small host");
        assert_eq!(
            refused.validation_reason(),
            Some(local_refusal::HOST_TOO_SMALL)
        );
        let settings = lab
            .f
            .app
            .transcode_local_ffmpeg_settings(&lab.f.admin)
            .await
            .expect("settings");
        assert!(!settings.available);
        assert!(!settings.enabled);
        assert!(views().await.is_empty());

        // A setting stored before the host was found small offers nothing.
        local.set_host_tier(HostTier::Standard);
        lab.f
            .app
            .set_transcode_local_ffmpeg_enabled(&lab.f.admin, true)
            .await
            .expect("turned on");
        local.set_host_tier(HostTier::Small);
        assert!(views().await.is_empty());
        let job = lab.job().await;
        lab.f.pass().await;
        assert_eq!(lab.f.job(&job.id).await.state, TranscodeJobState::Queued);
    }

    #[tokio::test]
    async fn the_local_ffmpeg_switch_reaches_the_dispatcher_without_a_restart() {
        let lab = Lab::new(FINISHING).await;
        let local = || async {
            lab.f
                .app
                .transcode_worker_views_for_dispatch()
                .await
                .expect("views")
                .into_iter()
                .filter(|view| view.worker.id == LOCAL_EXECUTOR_ID)
                .count()
        };
        let enabled = || async {
            lab.f
                .app
                .transcode_managed_ffmpeg_status(&lab.f.admin)
                .await
                .expect("status")
                .enabled
        };

        let off = lab
            .f
            .app
            .set_transcode_local_ffmpeg_enabled(&lab.f.admin, false)
            .await
            .expect("turned off");
        assert!(!off.enabled);
        assert!(!enabled().await);
        assert_eq!(local().await, 0);
        let job = lab.job().await;
        lab.f.pass().await;
        assert_eq!(lab.f.job(&job.id).await.state, TranscodeJobState::Queued);

        lab.f
            .app
            .set_transcode_local_ffmpeg_enabled(&lab.f.admin, true)
            .await
            .expect("turned on");
        assert!(enabled().await);
        assert_eq!(local().await, 1);
        lab.f.pass().await;
        assert_eq!(
            lab.f.job(&job.id).await.worker_id.as_deref(),
            Some(LOCAL_EXECUTOR_ID)
        );
        wait_until("the local run to end", || async {
            !lab.f.app.transcode_queue().local.runs(&job.id)
        })
        .await;
    }

    #[tokio::test]
    async fn the_local_ffmpeg_takes_no_storage_mappings() {
        let lab = Lab::new(FINISHING).await;
        let refused = lab
            .f
            .app
            .services
            .config
            .transcode_executors
            .replace_storage_mappings(
                &crate::transcoding::executors::ExecutorRef::LocalFfmpeg,
                Vec::new(),
            )
            .await
            .expect_err("refused");
        assert_eq!(
            refused.validation_reason(),
            Some(local_refusal::NO_STORAGE_MAPPINGS)
        );
    }

    /// Whether a job is in a state that ends or hands on its local run.
    fn left_the_local_run(job: &TranscodeJob) -> bool {
        !matches!(job.state, TranscodeJobState::Running)
    }

    #[tokio::test]
    async fn a_panicking_local_run_fails_its_job_and_frees_the_executor() {
        let lab = Lab::new(FINISHING).await;
        let first = lab.job_named("file-a").await;
        let second = lab.job_named("file-b").await;
        lab.f.app.transcode_queue().local.panic_next_run();

        lab.f.pass().await;
        assert_eq!(
            lab.f.job(&first.id).await.worker_id.as_deref(),
            Some(LOCAL_EXECUTOR_ID)
        );
        wait_until("the panicking run to fail its job", || async {
            left_the_local_run(&lab.f.job(&first.id).await)
                && !lab.f.app.transcode_queue().local.runs(&first.id)
        })
        .await;
        let failed = lab.f.job(&first.id).await;
        assert_eq!(failed.state, TranscodeJobState::Failed);
        assert_eq!(failed.reason.as_deref(), Some(refusal::RUN_PANICKED));
        assert_eq!(
            fact(&failed, refusal::PHASE_FACT),
            Some(refusal::PHASE_PASS)
        );
        assert!(
            failed
                .detail
                .as_deref()
                .is_some_and(|detail| detail.contains("synthetic panic")),
            "{:?}",
            failed.detail
        );
        assert!(lab.f.run(&failed).await.is_none(), "its run ended");
        let run_id = failed.job_run_id.clone().expect("it had a run");
        let stored = lab
            .f
            .transcode_runs()
            .await
            .into_iter()
            .find(|run| run.id == run_id)
            .expect("its run is stored");
        assert_eq!(stored.status, JobRunStatus::Failed);

        // The executor is free: the next job runs to its join.
        lab.f.pass().await;
        assert_eq!(
            lab.f.job(&second.id).await.worker_id.as_deref(),
            Some(LOCAL_EXECUTOR_ID)
        );
        wait_until("the second job to reach its join", || async {
            lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
                || left_the_local_run(&lab.f.job(&second.id).await)
                    && lab.f.job(&second.id).await.state != TranscodeJobState::Assembling
        })
        .await;
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 1);
        wait_until("the second local run to end", || async {
            !lab.f.app.transcode_queue().local.runs(&second.id)
        })
        .await;
        assert_eq!(lab.f.job(&first.id).await.state, TranscodeJobState::Failed);
    }

    /// x265 refuses to open for Dolby Vision 8.1 without a mastering
    /// display: the job fails at once with a code and no second run, and
    /// the local executor is not held for a probe; the next job runs.
    #[tokio::test]
    async fn x265_refusing_dolby_vision_without_a_mastering_display_fails_its_job_at_once() {
        let body = format!(
            "refused=\"$(dirname \"$0\")/refused\"\n\
             if [ ! -e \"$refused\" ]; then\n\
             : > \"$refused\"\n\
             printf 'x265 [error]: Dolby Vision profile - 8.1 requires Mastering display color volume information\\n' >&2\n\
             printf '[libx265 @ 0x1] [error] Cannot open libx265 encoder.\\n' >&2\n\
             exit 183\n\
             fi\n\
             {FINISHING}"
        );
        let lab = Lab::new(&body).await;
        let first = lab.job_named("file-a").await;
        let second = lab.job_named("file-b").await;

        lab.f.pass().await;
        wait_until("the refused run to fail its job", || async {
            left_the_local_run(&lab.f.job(&first.id).await)
                && !lab.f.app.transcode_queue().local.runs(&first.id)
        })
        .await;
        let failed = lab.f.job(&first.id).await;
        assert_eq!(
            failed.state,
            TranscodeJobState::Failed,
            "{:?}",
            failed.detail
        );
        assert_eq!(
            failed.reason.as_deref(),
            Some(refusal::DOLBY_VISION_NEEDS_MASTERING_DISPLAY)
        );
        assert_eq!(fact(&failed, refusal::EXIT_CODE_FACT), Some("183"));
        assert_eq!(failed.run, 1, "no second run");
        assert!(lab.f.run(&failed).await.is_none(), "its run ended");

        // The executor is not held: the queue goes on with the next job.
        lab.f.pass().await;
        wait_until("the second job to reach its join", || async {
            lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
                || left_the_local_run(&lab.f.job(&second.id).await)
                    && lab.f.job(&second.id).await.state != TranscodeJobState::Assembling
        })
        .await;
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 1);
    }

    #[tokio::test]
    async fn an_ffmpeg_killed_by_a_signal_fails_its_job_at_once() {
        // The first run of this ffmpeg kills itself with SIGSEGV after it
        // has started work; later runs finish.
        let body = format!(
            "crashed=\"$(dirname \"$0\")/crashed\"\n\
             if [ ! -e \"$crashed\" ]; then\n\
             : > \"$crashed\"\n\
             printf 'frame=1\\nout_time_us=1000000\\nprogress=continue\\n' >&2\n\
             printf 'segment zero' > v0000.mkv\n\
             printf 'v0000.mkv,0.0,6.0\\n' >> v.csv\n\
             kill -SEGV $$\n\
             fi\n\
             {FINISHING}"
        );
        let lab = Lab::new(&body).await;
        let first = lab.job_named("file-a").await;
        let second = lab.job_named("file-b").await;

        lab.f.pass().await;
        wait_until("the crashed run to fail its job", || async {
            left_the_local_run(&lab.f.job(&first.id).await)
                && !lab.f.app.transcode_queue().local.runs(&first.id)
        })
        .await;
        let failed = lab.f.job(&first.id).await;
        assert_eq!(
            failed.state,
            TranscodeJobState::Failed,
            "{:?}",
            failed.detail
        );
        assert_eq!(failed.reason.as_deref(), Some(refusal::FFMPEG_CRASHED));
        assert_eq!(fact(&failed, refusal::SIGNAL_FACT), Some("SEGV"));
        assert_eq!(failed.run, 1, "no second run of a crashed job");
        assert!(lab.f.run(&failed).await.is_none(), "its run ended");
        assert!(
            lab.job_dir_left(&first.id)
                .iter()
                .all(|name| !name.starts_with("run-")),
            "{:?}",
            lab.job_dir_left(&first.id)
        );

        // The queue goes on with the next job.
        lab.f.pass().await;
        wait_until("the second job to reach its join", || async {
            lab.assembler.calls.load(AtomicOrdering::SeqCst) == 1
                || matches!(
                    lab.f.job(&second.id).await.state,
                    TranscodeJobState::Failed | TranscodeJobState::Refused
                )
        })
        .await;
        assert_eq!(lab.assembler.calls.load(AtomicOrdering::SeqCst), 1);
        wait_until("the second local run to end", || async {
            !lab.f.app.transcode_queue().local.runs(&second.id)
        })
        .await;
    }

    #[tokio::test]
    async fn a_local_job_stopped_cleanly_is_resumed_after_a_restart() {
        let lab = Lab::new(WAITING).await;
        let job = lab.job().await;
        lab.f.pass().await;
        wait_until("the first segment to be kept", || async {
            lab.f.job(&job.id).await.ledger.pieces.len() == 1
        })
        .await;

        // A process started with transcoding turned off ran none of it, so
        // its own clean stop marks nothing.
        let disabled = disabled_instance(&lab.f);
        disabled
            .run_transcode_dispatcher(tokio_util::sync::CancellationToken::new())
            .await;
        disabled.stop_transcoding_for_shutdown().await;
        assert!(
            lab.f
                .jobs
                .take_clean_stops()
                .await
                .expect("read")
                .is_empty()
        );

        lab.f.app.stop_transcoding_for_shutdown().await;
        // Once stopping, no dispatch round starts anything.
        let other = lab.job_named("file-other").await;
        lab.f.pass().await;
        assert_eq!(lab.f.job(&other.id).await.state, TranscodeJobState::Queued);

        // The new process has no ffmpeg of its own yet, so the job waits.
        let mut app = restarted(&lab.f);
        app.services.config.managed_ffmpeg = Arc::new(InMemoryManagedFfmpeg::new(None));
        app.transcode_dispatch_pass().await.expect("dispatch pass");
        let resumed = app
            .transcode_job(&lab.f.admin, &job.id)
            .await
            .expect("read");
        assert_eq!(resumed.state, TranscodeJobState::Queued);
        assert_ne!(resumed.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
        // The mark is taken: a crash from here on counts as a death.
        assert!(
            lab.f
                .jobs
                .take_clean_stops()
                .await
                .expect("read")
                .is_empty()
        );

        // The run the first process left is ended by hand here.
        lab.f
            .app
            .cancel_transcode_job(&lab.f.admin, &job.id)
            .await
            .expect("cancelled");
        wait_until("the first process's local run to end", || async {
            !lab.f.app.transcode_queue().local.runs(&job.id)
        })
        .await;
    }
}

/// Scryer died while it ran part of a transcode itself: the next start
/// fails that job, starts nothing of it, keeps a worker's job running, and
/// gives the freed worker the next job in line. A second start changes
/// nothing more.
#[tokio::test]
async fn a_restart_fails_work_scryer_ran_itself_and_the_queue_goes_on() {
    use crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID;

    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    f.worker("Two", software_worker()).await;
    let local = f.queue(&f.media_file("file-a").await, &profile).await;
    let remote = f.queue(&f.media_file("file-b").await, &profile).await;
    let joining = f.queue(&f.media_file("file-c").await, &profile).await;
    let behind = f.queue(&f.media_file("file-d").await, &profile).await;
    f.pass().await;

    // The first job ran on Scryer's own ffmpeg, and the third was being
    // joined, when the process died.
    let mut died = f.job(&local.id).await;
    assert_eq!(died.state, TranscodeJobState::Running);
    let freed_worker = died.worker_id.clone().expect("on a worker");
    let died_run = died.job_run_id.clone().expect("started");
    died.worker_id = Some(LOCAL_EXECUTOR_ID.to_string());
    deaths_spent(&mut died, refusal::PHASE_PASS);
    f.jobs.inner.update(&died, None).await.expect("stored");
    let mut join = f.job(&joining.id).await;
    assert_eq!(join.state, TranscodeJobState::Queued);
    join.state = TranscodeJobState::Assembling;
    join.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    deaths_spent(&mut join, refusal::PHASE_JOIN);
    f.jobs.inner.update(&join, None).await.expect("stored");
    let kept = f.job(&remote.id).await;
    assert_eq!(kept.state, TranscodeJobState::Running);
    let kept_run = kept.job_run_id.clone().expect("started");

    let app = restarted(&f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");

    let failed = read_job(&app, &f, &local.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(failed.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
    assert_eq!(
        fact(&failed, refusal::PHASE_FACT),
        Some(refusal::PHASE_PASS)
    );
    assert_eq!(
        f.link.started_on(&local.id).len(),
        1,
        "nothing of it starts"
    );
    let ended = f
        .transcode_runs()
        .await
        .into_iter()
        .find(|run| run.id == died_run)
        .expect("its run is stored");
    assert_eq!(ended.status, JobRunStatus::Failed);
    assert!(
        app.runtime
            .jobs
            .job_run_tracker
            .active_run(&died_run)
            .await
            .is_none()
    );

    let join_failed = read_job(&app, &f, &joining.id).await;
    assert_eq!(join_failed.state, TranscodeJobState::Failed);
    assert_eq!(
        join_failed.reason.as_deref(),
        Some(refusal::DIED_WITH_SCRYER)
    );
    assert_eq!(
        fact(&join_failed, refusal::PHASE_FACT),
        Some(refusal::PHASE_JOIN)
    );

    // The worker's job is untouched and keeps its run.
    let still = read_job(&app, &f, &remote.id).await;
    assert_eq!(still.state, TranscodeJobState::Running);
    assert_eq!(still.job_run_id, Some(kept_run.clone()));
    assert!(
        app.runtime
            .jobs
            .job_run_tracker
            .active_run(&kept_run)
            .await
            .is_some()
    );

    // The next job in line goes to the worker the dead job had, once that
    // worker has told the new process what its encoders write.
    assert_eq!(
        read_job(&app, &f, &behind.id).await.state,
        TranscodeJobState::Queued
    );
    app.record_transcode_worker_capabilities(
        &freed_worker,
        listed_capabilities(&software_worker(), &[8, 10]),
    )
    .await
    .expect("capabilities recorded");
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    assert_eq!(
        f.link.started_on(&behind.id),
        vec![(freed_worker.clone(), 1)]
    );

    // A second start finds the same.
    let writes = f.jobs.writes();
    let again = restarted(&f);
    again
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    assert_eq!(f.jobs.writes(), writes, "a second start writes no job");
    let failed_again = read_job(&again, &f, &local.id).await;
    assert_eq!(failed_again.state, TranscodeJobState::Failed);
    assert_eq!(
        failed_again.reason.as_deref(),
        Some(refusal::DIED_WITH_SCRYER)
    );
    assert_eq!(failed_again.updated_at, failed.updated_at);
    assert_eq!(f.link.started_on(&local.id).len(), 1);
    assert_eq!(f.link.started_on(&behind.id).len(), 1);
    assert_eq!(
        read_job(&again, &f, &remote.id).await.state,
        TranscodeJobState::Running
    );
}

/// Scryer died while it checked whether a cut-off placement landed: the
/// next start fails that job in its load, before the first dispatch pass
/// returns, and the job behind it goes to the freed worker.
#[tokio::test]
async fn a_restart_fails_a_placement_whose_check_died_and_the_queue_goes_on() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    let placing = f.queue(&f.media_file("file-a").await, &profile).await;
    let behind = f.queue(&f.media_file("file-b").await, &profile).await;
    f.pass().await;

    let mut cut_off = f.job(&placing.id).await;
    assert_eq!(cut_off.state, TranscodeJobState::Running);
    let freed_worker = cut_off.worker_id.clone().expect("on a worker");
    cut_off.state = TranscodeJobState::Assembling;
    cut_off.worker_id = None;
    cut_off.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    cut_off.output_size = Some(1024);
    cut_off.output_blake3 = Some(blake3::hash(b"synthetic joined").to_hex().to_string());
    cut_off.placement_settle = true;
    deaths_spent(&mut cut_off, refusal::PHASE_PLACEMENT);
    f.jobs.inner.update(&cut_off, None).await.expect("stored");

    let app = restarted(&f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");

    let failed = f.job(&placing.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(failed.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
    assert_eq!(
        fact(&failed, refusal::PHASE_FACT),
        Some(refusal::PHASE_PLACEMENT)
    );
    assert!(!failed.placement_settle);

    app.record_transcode_worker_capabilities(
        &freed_worker,
        listed_capabilities(&software_worker(), &[8, 10]),
    )
    .await
    .expect("capabilities recorded");
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    assert_eq!(
        f.link.started_on(&behind.id),
        vec![(freed_worker.clone(), 1)]
    );
}

/// Scryer may die a few times under a part of a job it runs itself: each
/// death is counted on the job and the job is taken up again. One more
/// fails it with the part and the count.
#[tokio::test]
async fn a_few_deaths_of_scryer_under_a_job_are_let_pass_and_counted() {
    use crate::transcoding::jobs::SCRYER_DEATHS_ALLOWED;
    use crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID;

    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    for death in 1..=SCRYER_DEATHS_ALLOWED + 1 {
        // Running on Scryer's own ffmpeg when the process died.
        let mut died = f.job(&job.id).await;
        died.state = TranscodeJobState::Running;
        died.worker_id = Some(LOCAL_EXECUTOR_ID.to_string());
        f.jobs.inner.update(&died, None).await.expect("stored");

        let app = restarted(&f);
        app.transcode_dispatch_pass().await.expect("dispatch pass");
        let after = read_job(&app, &f, &job.id).await;
        assert_eq!(after.ledger.scryer_deaths(), death);
        if death <= SCRYER_DEATHS_ALLOWED {
            assert_ne!(after.state, TranscodeJobState::Failed, "{:?}", after.reason);
        } else {
            assert_eq!(after.state, TranscodeJobState::Failed);
            assert_eq!(after.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
            assert_eq!(fact(&after, refusal::PHASE_FACT), Some(refusal::PHASE_PASS));
            let deaths = death.to_string();
            assert_eq!(fact(&after, refusal::DEATHS_FACT), Some(deaths.as_str()));
        }
    }
}

/// Spend the job's allowance of Scryer deaths under `phase`: the next one
/// fails it.
fn deaths_spent(job: &mut TranscodeJob, phase: &str) {
    job.ledger.scryer_deaths = vec![crate::transcoding::jobs::TranscodePhaseDeaths {
        phase: phase.to_string(),
        count: crate::transcoding::jobs::SCRYER_DEATHS_ALLOWED,
    }];
}

async fn read_job(app: &AppUseCase, f: &Fixture, id: &str) -> TranscodeJob {
    app.transcode_job(&f.admin, id).await.expect("job read")
}

/// The same process again, as a restart gives it: the queue and the runs
/// are read from the stores.
fn restarted(f: &Fixture) -> AppUseCase {
    let mut app = f.app.clone();
    app.services.config.transcode_queue = Arc::default();
    app.runtime.jobs.job_run_tracker = crate::JobRunTracker::new();
    app
}

/// A title in the catalog, as the queue reads it for its content type.
fn catalog_title(
    id: &str,
    facet: scryer_domain::MediaFacet,
    ids: &[(&str, &str)],
) -> scryer_domain::Title {
    scryer_domain::Title {
        id: id.to_string(),
        library_id: "synthetic-library".to_string(),
        name: "Synthetic Lantern".to_string(),
        facet,
        monitored: true,
        tags: Vec::new(),
        canonical_tags: Vec::new(),
        external_ids: ids
            .iter()
            .map(|(source, value)| {
                scryer_domain::ExternalId::new(source.to_string(), value.to_string())
            })
            .collect(),
        root_folder_id: "synthetic-root".to_string(),
        created_by: None,
        created_at: Utc::now(),
        year: None,
        overview: None,
        poster_url: None,
        poster_source_url: None,
        background_url: None,
        background_source_url: None,
        sort_title: None,
        catalog_sort_key: String::new(),
        slug: None,
        imdb_id: None,
        runtime_minutes: None,
        popularity: None,
        content_status: None,
        language: None,
        first_aired: None,
        network: None,
        studio: None,
        country: None,
        aliases: Vec::new(),
        tagged_aliases: Vec::new(),
        metadata_language: None,
        metadata_fetched_at: None,
        min_availability: None,
        digital_release_date: None,
        movie_release_dates: None,
        folder_path: None,
    }
}

#[tokio::test]
async fn a_queued_job_plans_with_its_titles_content_type() {
    use crate::transcoding::content::{ContentType, evidence};
    let f = fixture();
    // An anime film in the Movies facet, known by its anime id.
    f.app
        .services
        .catalog
        .titles
        .create(catalog_title(
            "title-of-anime-film",
            scryer_domain::MediaFacet::Movie,
            &[("anidb", "4242")],
        ))
        .await
        .expect("title stored");
    let file = f.media_file("anime-film").await;
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let job = f.queue(&file, &profile).await;
    let content = job.plan.content.as_ref().expect("the content type is read");
    assert_eq!(content.content_type, ContentType::Anime);
    assert_eq!(
        content.evidence,
        vec![evidence::ANIME_EXTERNAL_ID.to_string()]
    );

    // A file whose title is not in the catalog has no content type.
    let orphan = f.media_file("no-title").await;
    let job = f.queue(&orphan, &profile).await;
    assert_eq!(job.plan.content, None);
}

/// Batch queueing resolves the audio languages of every title in one pass,
/// and each title keeps what the one-title path gives it: title overrides
/// first, then the library, then the facet.
#[tokio::test]
async fn keep_languages_for_a_batch_match_each_title_on_its_own() {
    let settings = Arc::new(StoredSettingsRepo::default());
    let set = |key: &'static str, scope: &'static str, value: &'static str| {
        let settings = settings.clone();
        async move {
            settings
                .set_scoped_value(SETTINGS_SCOPE_SYSTEM, key, scope, value)
                .await;
        }
    };
    set(PREFERRED_AUDIO_LANGUAGES_KEY, "movie", "[\"deu\"]").await;
    set(REQUIRED_AUDIO_LANGUAGES_KEY, "movie", "[\"eng\"]").await;
    set(
        PREFERRED_AUDIO_LANGUAGES_KEY,
        "fixture-lib-custom",
        "[\"fra\"]",
    )
    .await;
    set(
        OPTIONAL_AUDIO_LANGUAGES_KEY,
        "fixture-lib-custom",
        "[\"ita\"]",
    )
    .await;
    set(OPTIONAL_AUDIO_LANGUAGES_KEY, "series", "[\"spa\"]").await;
    set(REQUIRED_AUDIO_LANGUAGES_KEY, "series", "[\"original\"]").await;
    set(
        TITLE_PREFERRED_AUDIO_OVERRIDE_KEY,
        "fixture-override",
        "[\"kor\"]",
    )
    .await;
    // An explicit empty required list requires nothing, whatever the facet asks.
    set(TITLE_REQUIRED_AUDIO_OVERRIDE_KEY, "fixture-override", "[]").await;
    let (app, _) = bootstrap_with_settings_repo_and_profiles(
        settings,
        Arc::new(StoredQualityProfileRepo::default()),
        Arc::new(MockIndexerClient),
    );

    let title = |id: &str, facet: MediaFacet, library: Option<&str>, language: Option<&str>| {
        let mut title = crate::lifecycle_rules::facts::tests::faceted_title(None, facet);
        title.id = id.to_string();
        if let Some(library) = library {
            title.library_id = library.to_string();
        }
        title.language = language.map(str::to_string);
        title.country = None;
        title.tags = Vec::new();
        title
    };
    let titles = vec![
        title("fixture-movie", MediaFacet::Movie, None, Some("ja")),
        title(
            "fixture-custom",
            MediaFacet::Movie,
            Some("fixture-lib-custom"),
            None,
        ),
        title("fixture-series", MediaFacet::Series, None, Some("fr")),
        title("fixture-override", MediaFacet::Movie, None, Some("en")),
        // A second title in the same library and facet as the first.
        title("fixture-movie-2", MediaFacet::Movie, None, None),
    ];
    let expected: HashMap<String, Vec<String>> = [
        ("fixture-movie", vec!["jpn", "deu", "eng"]),
        ("fixture-custom", vec!["fra", "ita", "eng"]),
        ("fixture-series", vec!["fra", "spa"]),
        ("fixture-override", vec!["eng", "kor"]),
        ("fixture-movie-2", vec!["deu", "eng"]),
    ]
    .into_iter()
    .map(|(id, languages)| {
        (
            id.to_string(),
            languages.into_iter().map(str::to_string).collect(),
        )
    })
    .collect();

    let batch = app
        .transcode_keep_languages_for(&titles)
        .await
        .expect("batch languages resolve");
    assert_eq!(batch, expected);
    for title in &titles {
        let single = app
            .transcode_keep_languages(title)
            .await
            .expect("title languages resolve");
        assert_eq!(single, expected[&title.id], "{}", title.id);
    }
}

/// A rule plans a file the way queueing it by hand does: a stereo track an
/// earlier encode added is known from what the file was made from, so the
/// rule does not add a second one.
#[tokio::test]
async fn a_rule_plans_with_what_the_file_was_made_from() {
    use crate::transcode_profiles::TranscodeAudioAction;
    use crate::transcoding::jobs::plan::PlannedTrack;
    let f = fixture();
    let profile_id = f.profile("Stereo", TranscodeHardware::PreferGpu).await;
    let mut profile = f
        .app
        .services
        .config
        .transcode_profiles
        .get(&profile_id)
        .await
        .expect("profile read")
        .expect("profile");
    profile.audio.as_mut().expect("audio").action = TranscodeAudioAction::AddStereoTrack;

    // A surround main track, and an Opus track whose channel count the
    // analysis left out, so the file's own streams cannot say it is stereo.
    let main = StreamDetail {
        kind: StreamKind::Audio,
        codec: Some("ac3".into()),
        language: Some("eng".into()),
        channels: Some(6),
        ..Default::default()
    };
    let added = StreamDetail {
        kind: StreamKind::Audio,
        codec: Some("opus".into()),
        language: Some("eng".into()),
        channels: None,
        ..Default::default()
    };
    let mut details = analysed_source();
    details.streams.truncate(1);
    let mut source_details = details.clone();
    details.streams.extend([main.clone(), added]);
    source_details.streams.push(main);
    let file_of = |id: &str| TitleMediaFile {
        id: id.to_string(),
        title_id: format!("title-of-{id}"),
        file_path: format!("/synthetic-library/{id}.mkv"),
        size_bytes: 4_000_000,
        analysis_details: details.clone(),
        ..Default::default()
    };
    let unknown = file_of("synthetic-no-provenance");
    let mut encoded = file_of("synthetic-encoded");
    let mut facts = crate::MediaFileSourceFacts::of(
        &file_of("synthetic-source"),
        crate::MediaFileSourceKind::Transcode,
    );
    facts.analysis = Some(crate::MediaFileAnalysis {
        details: source_details,
        ..Default::default()
    });
    encoded.source = Some(Box::new(facts));

    let queued = f
        .app
        .queue_rule_transcode_jobs(
            &[unknown.clone(), encoded.clone()],
            &profile,
            crate::transcoding::jobs::TranscodeJobOrigin {
                queued_by: None,
                original: None,
                trigger: JobTriggerSource::Rule,
                trigger_ref_id: Some("synthetic-rule".to_string()),
            },
        )
        .await
        .expect("queued");
    assert_eq!(queued.queued.len(), 2, "{:?}", queued.refused);

    let added_tracks = |file: &TitleMediaFile| {
        let f = &f;
        let id = file.id.clone();
        async move {
            let jobs = f
                .app
                .list_transcode_jobs(
                    &f.admin,
                    TranscodeJobQuery {
                        media_file_id: Some(id),
                        ..TranscodeJobQuery::default()
                    },
                )
                .await
                .expect("jobs listed")
                .jobs;
            assert_eq!(jobs.len(), 1);
            jobs[0]
                .plan
                .tracks
                .iter()
                .filter(|track| matches!(track, PlannedTrack::Opus { added: true, .. }))
                .count()
        }
    };
    // Without provenance the Opus track is not known for stereo.
    assert_eq!(added_tracks(&unknown).await, 1);
    // Its source had only the surround track: the encode added it already.
    assert_eq!(added_tracks(&encoded).await, 0);
}

/// A join that writes its output the way the real one does: only to a path
/// that holds nothing yet.
#[derive(Default)]
struct CreateNewAssembler {
    calls: AtomicUsize,
}

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for CreateNewAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        use std::io::Write;
        self.calls.fetch_add(1, AtomicOrdering::SeqCst);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&request.output)
            .map_err(|error| crate::transcoding::jobs::AssemblyFailure {
                code: Some("TRANSCODE_JOIN_OUTPUT_UNWRITABLE".to_string()),
                detail: error.to_string(),
            })?;
        file.write_all(b"synthetic joined").expect("joined");
        Ok(crate::transcoding::jobs::AssembledFile {
            size: 16,
            blake3: blake3::hash(b"synthetic joined").to_hex().to_string(),
            tracks: None,
            source_edges: None,
            copy_mismatch: None,
        })
    }
}

/// A join whose video track holds only the first `video_seconds` of a
/// 24 fps source, with its side tracks whole.
struct ShortVideoAssembler {
    video_seconds: u64,
}

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for ShortVideoAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        use crate::transcoding::jobs::output_check::OutputTrackTiming;
        std::fs::write(&request.output, b"synthetic joined").expect("joined");
        let frame = 41_666_667_i64;
        let frames = self.video_seconds * 24;
        let mut tracks = vec![OutputTrackTiming {
            packets: frames,
            first_ns: Some(0),
            last_ns: Some((frames as i64 - 1) * frame),
            turn: request.video_turn,
        }];
        tracks.extend((0..request.side_tracks).map(|_| OutputTrackTiming {
            packets: 3000,
            first_ns: Some(0),
            last_ns: Some(59_980_000_000),
            turn: None,
        }));
        Ok(crate::transcoding::jobs::AssembledFile {
            size: 16,
            blake3: blake3::hash(b"synthetic joined").to_hex().to_string(),
            tracks: Some(tracks),
            source_edges: None,
            copy_mismatch: None,
        })
    }
}

/// A joined file whose video is cut short is not placed: the job fails
/// with the track, the check and both values, and keeps no digest.
#[tokio::test]
async fn a_joined_file_cut_short_is_refused_before_placement() {
    use crate::transcoding::jobs::output_check::SourceTiming;
    use crate::transcoding::jobs::refusal;

    for (video_seconds, refused) in [(60, false), (50, true)] {
        let mut f = fixture();
        let scratch = tempfile::tempdir().expect("scratch");
        f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
        f.app.services.config.transcode_scratch_floor = 0;
        let (job, _pieces) = job_with_pieces(&f, scratch.path()).await;
        let mut ready = f.job(&job.id).await;
        ready.state = TranscodeJobState::Assembling;
        ready.worker_id = None;
        ready.plan.source_timing = Some(SourceTiming {
            duration_ns: Some(60_000_000_000),
            frame_ns: Some(41_666_667),
            // The video stream's own duration, as the source states it.
            stream_durations_ns: std::collections::BTreeMap::from([(0, 60_000_000_000)]),
            video_streams: std::collections::BTreeSet::from([0]),
            ..SourceTiming::default()
        });
        let stream = ready.plan.video.as_ref().expect("encoded video").stream;
        f.jobs.inner.update(&ready, None).await.expect("stored");

        let mut app = f.app.clone();
        app.services.config.transcode_queue = Arc::default();
        app.services.config.transcode_assembler = Arc::new(ShortVideoAssembler { video_seconds });
        let gate = Arc::new(crate::transcoding::jobs::ProofGate::default());
        app.hold_transcode_placements(gate.clone());
        app.transcode_dispatch_pass().await.expect("dispatch pass");
        if !refused {
            tokio::time::timeout(std::time::Duration::from_secs(60), gate.entered.acquire())
                .await
                .expect("placement began")
                .expect("gate open")
                .forget();
            assert!(f.job(&job.id).await.output_blake3.is_some());
            gate.release.add_permits(1);
            continue;
        }
        let ended = wait_for("the job to fail", || async {
            let job = f.job(&job.id).await;
            (job.state == TranscodeJobState::Failed).then_some(job)
        })
        .await;
        assert_eq!(
            ended.reason.as_deref(),
            Some(refusal::OUTPUT_TRACK_MISMATCH)
        );
        assert_eq!(
            ended.reason_facts,
            vec![
                crate::RefusalFact::new(refusal::STREAM_FACT, stream.to_string()),
                crate::RefusalFact::new(refusal::CHECK_FACT, "end"),
                crate::RefusalFact::new(refusal::SOURCE_VALUE_FACT, "60000"),
                crate::RefusalFact::new(refusal::OUTPUT_VALUE_FACT, "50000"),
            ]
        );
        assert!(ended.output_blake3.is_none());
        assert_eq!(gate.entered.available_permits(), 0, "nothing was placed");
    }
}

/// A job, its run's pieces recorded in `scratch`, that finished its pass.
/// The pieces' paths come back with it.
async fn job_with_pieces(f: &Fixture, scratch: &std::path::Path) -> (TranscodeJob, Vec<PathBuf>) {
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let mut paths = Vec::new();
    for (segment, name) in [(Some(0), "r1-v0.mkv"), (None, "r1-side.mkv")] {
        let path = scratch.join(name);
        std::fs::write(&path, b"synthetic piece").expect("written");
        f.app
            .record_transcode_piece(
                &worker,
                &job.id,
                TranscodePiece {
                    run: 1,
                    segment,
                    path: path.to_string_lossy().into_owned(),
                    size: 15,
                    crc: Some(7),
                    item: None,
                },
            )
            .await
            .expect("recorded");
        paths.push(path);
    }
    (job, paths)
}

/// A clean stop in the middle of a join leaves a partial joined file and a
/// job that recorded the file's path but not its digest. The join runs again
/// over the leftover, and the job goes on to placement with its pieces.
#[tokio::test]
async fn a_join_cut_off_by_a_restart_runs_again_over_its_leftover() {
    use crate::transcoding::jobs::ProofGate;

    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let (job, pieces) = job_with_pieces(&f, scratch.path()).await;
    let neighbour = scratch.path().join("r1-joined.mkv.unrelated");
    std::fs::write(&neighbour, b"unrelated").expect("neighbour");

    // What the stopped process left: the job assembling, with the join's
    // output path recorded and a partial file there.
    let output = scratch.path().join("r1-joined.mkv");
    std::fs::write(&output, b"partial").expect("leftover");
    let mut stopped = f.job(&job.id).await;
    stopped.state = TranscodeJobState::Assembling;
    stopped.worker_id = None;
    stopped.output_path = Some(output.to_string_lossy().into_owned());
    stopped.output_blake3 = None;
    f.jobs.inner.update(&stopped, None).await.expect("stored");
    // The stop was asked for, so the job was marked as stopped cleanly.
    f.jobs
        .inner
        .mark_clean_stops(std::slice::from_ref(&job.id))
        .await
        .expect("marked");

    // A new process reads the queue again and resumes the join.
    let assembler = Arc::new(CreateNewAssembler::default());
    let mut app = f.app.clone();
    app.services.config.transcode_queue = Arc::default();
    app.services.config.transcode_assembler = assembler.clone();
    let gate = Arc::new(ProofGate::default());
    app.hold_transcode_placements(gate.clone());
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    tokio::time::timeout(std::time::Duration::from_secs(60), gate.entered.acquire())
        .await
        .expect("placement began")
        .expect("gate open")
        .forget();

    assert_eq!(assembler.calls.load(AtomicOrdering::SeqCst), 1);
    assert_eq!(std::fs::read(&output).expect("joined"), b"synthetic joined");
    let joined = f.job(&job.id).await;
    assert_eq!(joined.state, TranscodeJobState::Assembling);
    assert_eq!(
        joined.output_blake3.as_deref(),
        Some(blake3::hash(b"synthetic joined").to_hex().as_str())
    );
    assert!(
        joined.ledger.pieces.is_empty(),
        "{:?}",
        joined.ledger.pieces
    );
    app.transcode_queue().scratch_tidied().await;
    for piece in &pieces {
        assert!(!piece.exists(), "the joined pieces are discarded");
    }
    assert_eq!(std::fs::read(&neighbour).expect("kept"), b"unrelated");
    gate.release.add_permits(1);
}

/// The joined file's digest is stored while every piece is still on disk;
/// the pieces go only after.
#[tokio::test]
async fn a_joins_pieces_are_discarded_only_after_its_digest_is_stored() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_assembler = Arc::new(CreateNewAssembler::default());
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let gate = Arc::new(crate::transcoding::jobs::ProofGate::default());
    f.app.hold_transcode_placements(gate.clone());
    let (job, _pieces) = job_with_pieces(&f, scratch.path()).await;
    let worker = job_worker(&f, &job).await;
    f.app
        .transcode_pass_ended(
            &worker,
            &job.id,
            1,
            pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
        )
        .await
        .expect("answered");
    tokio::time::timeout(std::time::Duration::from_secs(60), gate.entered.acquire())
        .await
        .expect("placement began")
        .expect("gate open")
        .forget();

    let updates: Vec<(bool, usize, bool)> = f
        .jobs
        .updates
        .lock()
        .unwrap()
        .iter()
        .filter(|(id, ..)| *id == job.id)
        .map(|(_, digest, pieces, on_disk)| (*digest, *pieces, *on_disk))
        .collect();
    let first_digest = updates
        .iter()
        .position(|(digest, ..)| *digest)
        .expect("the digest is stored");
    assert_eq!(
        updates[first_digest],
        (true, 2, true),
        "the digest is stored with both pieces still on disk: {updates:?}"
    );
    assert!(
        updates[..first_digest]
            .iter()
            .all(|(_, _, on_disk)| *on_disk),
        "no piece goes before the digest is stored: {updates:?}"
    );
    assert!(
        updates[first_digest..].contains(&(true, 0, true)),
        "the pieces leave the ledger after: {updates:?}"
    );
    gate.release.add_permits(1);
}

async fn job_worker(f: &Fixture, job: &TranscodeJob) -> String {
    f.job(&job.id)
        .await
        .worker_id
        .expect("the job runs on a worker")
}

/// A file whose title is in the catalog under `facet`.
async fn faceted_file(f: &Fixture, id: &str, facet: MediaFacet) -> String {
    f.app
        .services
        .catalog
        .titles
        .create(catalog_title(&format!("title-of-{id}"), facet, &[]))
        .await
        .expect("title stored");
    f.media_file(id).await
}

/// A file of a facet turned off for the instance is not queued by hand,
/// with the facet's reason, and nothing is written.
#[tokio::test]
async fn a_file_of_a_facet_turned_off_is_not_queued_by_hand() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = faceted_file(&f, "synthetic-anime", MediaFacet::Anime).await;
    super::facet_disabled_jobs::set_disabled_facets(&f.app, &[MediaFacet::Anime]).await;
    let writes = f.jobs.writes();

    let refused = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("refused");
    assert_eq!(
        refused.validation_reason(),
        Some(crate::error_reasons::settings::FACET_DISABLED)
    );
    assert_eq!(f.jobs.writes(), writes, "nothing is written");

    // Another facet's file is queued as before, with its facet kept.
    let movie = faceted_file(&f, "synthetic-movie", MediaFacet::Movie).await;
    let job = f.queue(&movie, &profile).await;
    assert_eq!(job.facet, Some(MediaFacet::Movie));
}

/// A rule's batch refuses only the files of a facet turned off, with the
/// facet's reason, and queues the rest.
#[tokio::test]
async fn a_rule_batch_refuses_only_the_files_of_a_facet_turned_off() {
    let f = fixture();
    let profile_id = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let profile = f
        .app
        .services
        .config
        .transcode_profiles
        .get(&profile_id)
        .await
        .expect("profile read")
        .expect("profile");
    faceted_file(&f, "synthetic-anime", MediaFacet::Anime).await;
    faceted_file(&f, "synthetic-series", MediaFacet::Series).await;
    super::facet_disabled_jobs::set_disabled_facets(&f.app, &[MediaFacet::Anime]).await;
    let files: Vec<TitleMediaFile> = f.files.store.lock().await.clone();

    let outcome = f
        .app
        .queue_rule_transcode_jobs(
            &files,
            &profile,
            crate::transcoding::jobs::TranscodeJobOrigin {
                queued_by: None,
                original: None,
                trigger: JobTriggerSource::Rule,
                trigger_ref_id: Some("synthetic-rule".to_string()),
            },
        )
        .await
        .expect("queued");
    assert_eq!(outcome.queued, vec!["synthetic-series".to_string()]);
    assert_eq!(
        outcome.refused,
        vec![(
            "synthetic-anime".to_string(),
            crate::error_reasons::settings::FACET_DISABLED
        )]
    );
    assert!(outcome.already_open.is_empty());
}

/// A Remux profile applies to discs only: a media file gets no job under
/// it, by hand or by a rule, whatever its container, so its original-file
/// setting never acts on it.
#[tokio::test]
async fn a_remux_profile_queues_nothing_for_any_media_file() {
    let f = fixture();
    let profile = f
        .app
        .create_transcode_profile(
            &f.admin,
            crate::transcode_profiles::tests::remux_draft("Remux"),
        )
        .await
        .expect("profile created");
    let matroska = f.media_file("synthetic-matroska").await;
    let mp4 = f.media_file("synthetic-mp4").await;
    {
        let mut files = f.files.store.lock().await;
        let mp4 = files.iter_mut().find(|file| file.id == mp4).expect("file");
        mp4.file_path = "/synthetic-library/synthetic-mp4.mp4".to_string();
        mp4.analysis_details.container_format = Some("mov,mp4,m4a,3gp,3g2,mj2".to_string());
    }
    let writes = f.jobs.writes();

    for file in [&matroska, &mp4] {
        let refused = f
            .app
            .queue_transcode_job(&f.admin, file, &profile.id)
            .await
            .expect_err("nothing to change");
        assert_eq!(
            refused.validation_reason(),
            Some(crate::transcoding::jobs::refusal::NOTHING_TO_CHANGE)
        );
    }
    assert_eq!(f.jobs.writes(), writes, "nothing is written");

    let files: Vec<TitleMediaFile> = f.files.store.lock().await.clone();
    let outcome = f
        .app
        .queue_rule_transcode_jobs(
            &files,
            &profile,
            crate::transcoding::jobs::TranscodeJobOrigin {
                queued_by: None,
                original: Some(crate::transcode_profiles::TranscodeOriginal::Delete),
                trigger: JobTriggerSource::Rule,
                trigger_ref_id: Some("synthetic-rule".to_string()),
            },
        )
        .await
        .expect("queued");
    assert!(outcome.queued.is_empty(), "{:?}", outcome.queued);
    let mut unchanged = outcome.unchanged.clone();
    unchanged.sort();
    let mut expected = vec![matroska.clone(), mp4.clone()];
    expected.sort();
    assert_eq!(unchanged, expected);
    assert!(outcome.refused.is_empty(), "{:?}", outcome.refused);
    let open = f
        .app
        .services
        .config
        .transcode_jobs
        .list_open(10)
        .await
        .expect("open jobs");
    assert!(open.is_empty(), "no job is opened");
    assert_eq!(f.jobs.writes(), writes, "nothing is written");
}

/// The queued jobs of a facet turned off end in one write, however many.
#[tokio::test]
async fn a_facet_s_queued_jobs_end_in_one_write() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut frozen = Vec::new();
    for index in 0..4 {
        let file = faceted_file(&f, &format!("synthetic-anime-{index}"), MediaFacet::Anime).await;
        frozen.push(f.queue(&file, &profile).await);
    }
    let other = faceted_file(&f, "synthetic-movie", MediaFacet::Movie).await;
    let other = f.queue(&other, &profile).await;
    f.pass().await;

    super::facet_disabled_jobs::set_disabled_facets(&f.app, &[MediaFacet::Anime]).await;
    let writes = f.jobs.writes();
    f.pass().await;
    assert_eq!(f.jobs.writes(), writes + 1, "one write ends them all");
    for job in &frozen {
        let ended = f.job(&job.id).await;
        assert_eq!(ended.state, TranscodeJobState::Cancelled);
        assert_eq!(
            ended.reason.as_deref(),
            Some(crate::error_reasons::settings::FACET_DISABLED)
        );
        assert!(ended.finished_at.is_some());
        assert!(f.run(job).await.is_none(), "none had a run");
    }
    assert_eq!(f.job(&other.id).await.state, TranscodeJobState::Queued);
}

/// Jobs that never ran made nothing in scratch, so ending them reads and
/// removes nothing there: a folder under one's id is not even looked at.
#[tokio::test]
async fn ending_jobs_that_never_ran_does_no_work_in_scratch() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut frozen = Vec::new();
    for index in 0..3 {
        let file = faceted_file(&f, &format!("synthetic-anime-{index}"), MediaFacet::Anime).await;
        frozen.push(f.queue(&file, &profile).await);
    }
    f.pass().await;
    for job in &frozen {
        std::fs::create_dir(scratch.path().join(&job.id)).expect("folder");
    }

    super::facet_disabled_jobs::set_disabled_facets(&f.app, &[MediaFacet::Anime]).await;
    f.pass().await;
    for job in &frozen {
        assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Cancelled);
        assert!(
            scratch.path().join(&job.id).is_dir(),
            "a job that never ran does no folder work"
        );
    }
}

/// Turning a facet off cancels its queued jobs at the next pass, with the
/// facet's reason. Another facet's queued job waits on, and the facet's job
/// that already runs is left to finish.
#[tokio::test]
async fn turning_a_facet_off_cancels_its_queued_jobs_at_the_next_pass() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let running = faceted_file(&f, "synthetic-anime-running", MediaFacet::Anime).await;
    let running = f.queue(&running, &profile).await;
    let frozen = faceted_file(&f, "synthetic-anime-queued", MediaFacet::Anime).await;
    let frozen = f.queue(&frozen, &profile).await;
    let other = faceted_file(&f, "synthetic-movie-queued", MediaFacet::Movie).await;
    let other = f.queue(&other, &profile).await;
    f.pass().await;
    assert_eq!(
        f.job(&running.id).await.state,
        TranscodeJobState::Running,
        "the oldest job runs"
    );

    super::facet_disabled_jobs::set_disabled_facets(&f.app, &[MediaFacet::Anime]).await;
    f.pass().await;

    let cancelled = f.job(&frozen.id).await;
    assert_eq!(cancelled.state, TranscodeJobState::Cancelled);
    assert_eq!(
        cancelled.reason.as_deref(),
        Some(crate::error_reasons::settings::FACET_DISABLED)
    );
    assert!(f.run(&frozen).await.is_none(), "its run ended");
    let still_running = f.job(&running.id).await;
    assert_eq!(still_running.state, TranscodeJobState::Running);
    assert_eq!(still_running.worker_id.as_deref(), Some(worker.as_str()));
    assert!(!f.link.was_stopped(&worker, &running.id));
    assert_eq!(f.job(&other.id).await.state, TranscodeJobState::Queued);
}

/// A pass with nothing queued does not read the facet setting and writes
/// nothing: not with no job at all, and not with only a running one.
#[tokio::test]
async fn a_pass_with_nothing_queued_reads_no_facet_setting_and_writes_nothing() {
    let mut f = fixture();
    let settings = Arc::new(StoredSettingsRepo::default());
    f.app.services.config.settings = settings.clone();
    let writes = f.jobs.writes();
    f.pass().await;
    assert!(settings.read_log().is_empty(), "{:?}", settings.read_log());
    assert_eq!(f.jobs.writes(), writes);

    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let file = faceted_file(&f, "synthetic-anime", MediaFacet::Anime).await;
    let job = f.queue(&file, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);

    settings.reset_read_log();
    let writes = f.jobs.writes();
    f.pass().await;
    assert!(
        !settings
            .read_log()
            .iter()
            .any(|key| key == crate::DISABLED_FACETS_KEY),
        "{:?}",
        settings.read_log()
    );
    assert_eq!(f.jobs.writes(), writes);
}

/// Stands in for the join: adds a disc's items by writing the title's file
/// in scratch, and fails the way it is told to.
#[derive(Default)]
struct DiscAssembler {
    requests: StdMutex<Vec<crate::transcoding::jobs::DiscAppendRequest>>,
    fail: StdMutex<Option<(crate::transcoding::jobs::DiscAppendFault, Option<u32>)>>,
}

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for DiscAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        _request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        panic!("a disc's copy never joins segments");
    }

    async fn append_disc(
        &self,
        request: crate::transcoding::jobs::DiscAppendRequest,
    ) -> Result<crate::transcoding::jobs::DiscAppended, crate::transcoding::jobs::DiscAppendFailure>
    {
        use crate::transcoding::jobs::{AssembledFile, DiscAppendFailure, DiscAppended};
        self.requests.lock().unwrap().push(request.clone());
        let mut title = std::fs::read(&request.output).unwrap_or_default();
        title.push(request.item as u8);
        std::fs::write(&request.output, &title).expect("title written");
        if let Some((fault, track)) = *self.fail.lock().unwrap() {
            return Err(DiscAppendFailure {
                fault,
                code: Some("TRANSCODE_JOIN_SYNTHETIC".to_string()),
                track,
                detail: "synthetic".to_string(),
            });
        }
        let next = request.item + 1;
        if next < request.disc.items.len() {
            return Ok(DiscAppended::Appended { next });
        }
        Ok(DiscAppended::Finished(AssembledFile {
            size: title.len() as u64,
            blake3: blake3::hash(&title).to_hex().to_string(),
            tracks: None,
            source_edges: None,
            copy_mismatch: None,
        }))
    }
}

/// A synthetic disc folder of `items` clips of 1000 bytes, one play item
/// each, and its description.
fn synthetic_disc(
    root: &std::path::Path,
    items: usize,
) -> crate::transcoding::jobs::disc::DiscRemux {
    use crate::transcoding::jobs::disc::{
        DiscItem, DiscRemux, DiscStage, DiscTrack, DiscTrackKind, RemuxTrack,
    };
    let stream = root.join("BDMV").join("STREAM");
    std::fs::create_dir_all(&stream).expect("disc folder");
    std::fs::write(root.join("BDMV").join("index.bdmv"), b"synthetic index").expect("index");
    let mut play = Vec::new();
    for item in 0..items {
        let name = format!("0000{item}.m2ts");
        std::fs::write(stream.join(&name), vec![item as u8; 1000]).expect("clip");
        play.push(DiscItem {
            clip_path: format!("BDMV/STREAM/{name}"),
            offset: 192,
            length: 768,
            in_45k: 45_000,
            out_45k: 90_000,
            connection: 1,
            tracks: vec![
                RemuxTrack::Copy { stream_id: 0x1011 },
                RemuxTrack::Copy { stream_id: 0x1100 },
            ],
        });
    }
    DiscRemux {
        root: root.to_string_lossy().into_owned(),
        title_id: "00800.mpls".to_string(),
        tracks: vec![
            DiscTrack {
                kind: DiscTrackKind::Video,
                pid: 0x1011,
                coding_type: 0x24,
                codec_id: "V_MPEGH/ISO/HEVC".to_string(),
                language: None,
            },
            DiscTrack {
                kind: DiscTrackKind::Audio,
                pid: 0x1100,
                coding_type: 0x81,
                codec_id: "A_AC3".to_string(),
                language: Some("eng".to_string()),
            },
        ],
        items: play,
        chapters: Vec::new(),
        forced_subtitle: None,
        stage: DiscStage::Remux,
        // Taken when the job is queued.
        clip_records: Default::default(),
        appended: 0,
        dolby_vision_layer: None,
    }
}

/// Every file under `root` with its bytes, by path.
fn folder_bytes(root: &std::path::Path) -> std::collections::BTreeMap<std::path::PathBuf, Vec<u8>> {
    let mut found = std::collections::BTreeMap::new();
    let mut dirs = vec![root.to_path_buf()];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir).expect("listed") {
            let path = entry.expect("entry").path();
            if path.is_dir() {
                dirs.push(path);
            } else {
                found.insert(path.clone(), std::fs::read(&path).expect("read"));
            }
        }
    }
    found
}

struct DiscFixture {
    f: Fixture,
    scratch: tempfile::TempDir,
    disc_dir: tempfile::TempDir,
    assembler: Arc<DiscAssembler>,
    imports: Arc<TrackingImportRepo>,
    submissions: Arc<super::support_acquisition_downloads::TrackingDownloadSubmissionRepo>,
    worker: String,
    job: TranscodeJob,
}

async fn disc_fixture(items: usize) -> DiscFixture {
    disc_fixture_for(items, true).await
}

/// A disc job queued with a profile that `encodes`, or one that only copies
/// the disc's title.
async fn disc_fixture_for(items: usize, encodes: bool) -> DiscFixture {
    disc_fixture_with(items, encodes, |disc| disc).await
}

/// What the disc job's transcode profile does with the copied title.
#[derive(Clone, Copy)]
enum DiscProfile {
    /// Encodes the video to AV1 and converts the audio.
    Encodes,
    /// Copies the title as it is.
    CopiesOnly,
    /// Copies the video and converts the audio.
    ConvertsAudioOnly,
    /// Copies the video and keeps the title's original and chosen audio
    /// languages; the title is in the catalog, in Japanese.
    KeepsTitleLanguages,
}

/// A disc job like `disc_fixture_for`'s, its title as `edit` makes it.
async fn disc_fixture_with(
    items: usize,
    encodes: bool,
    edit: impl FnOnce(
        crate::transcoding::jobs::disc::DiscRemux,
    ) -> crate::transcoding::jobs::disc::DiscRemux,
) -> DiscFixture {
    let profile = if encodes {
        DiscProfile::Encodes
    } else {
        DiscProfile::CopiesOnly
    };
    disc_fixture_using(items, profile, edit).await
}

/// A disc job queued with a profile that does what `profile` says, its
/// title as `edit` makes it.
async fn disc_fixture_using(
    items: usize,
    profile: DiscProfile,
    edit: impl FnOnce(
        crate::transcoding::jobs::disc::DiscRemux,
    ) -> crate::transcoding::jobs::disc::DiscRemux,
) -> DiscFixture {
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app.services.workflow.imports = imports.clone();
    let submissions =
        Arc::new(super::support_acquisition_downloads::TrackingDownloadSubmissionRepo::default());
    f.app.services.workflow.download_submissions = submissions.clone();
    let scratch = tempfile::tempdir().expect("scratch");
    let disc_dir = tempfile::tempdir().expect("disc");
    let assembler = Arc::new(DiscAssembler::default());
    f.app.services.config.transcode_assembler = assembler.clone();
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let copy_profile = |name: &str, audio| TranscodeProfileDraft {
        name: name.to_string(),
        kind: crate::transcode_profiles::TranscodeProfileKind::Encode,
        encoder: TranscodeEncoder::RemoteWorker,
        level: Some(crate::transcode_profiles::TranscodeLevel::Intermediate),
        video: None,
        audio,
        expert: None,
    };
    let draft = match profile {
        DiscProfile::Encodes => None,
        DiscProfile::CopiesOnly => Some(crate::transcode_profiles::tests::remux_draft("Remux")),
        DiscProfile::ConvertsAudioOnly => {
            let mut audio = simple_audio();
            audio.quality_preset = None;
            audio.bitrate_per_channel_kbps = Some(64);
            Some(copy_profile("Audio", Some(audio)))
        }
        DiscProfile::KeepsTitleLanguages => {
            let mut audio = simple_audio();
            audio.quality_preset = None;
            audio.bitrate_per_channel_kbps = Some(64);
            audio.languages = crate::transcode_profiles::TranscodeAudioLanguages::OriginalAndUser;
            let mut title = catalog_title("title-synthetic", scryer_domain::MediaFacet::Movie, &[]);
            title.language = Some("ja".to_string());
            f.app
                .services
                .catalog
                .titles
                .create(title)
                .await
                .expect("title stored");
            Some(copy_profile("Languages", Some(audio)))
        }
    };
    let profile = match draft {
        None => f.profile("Archive", TranscodeHardware::PreferGpu).await,
        Some(draft) => {
            f.app
                .create_transcode_profile(&f.admin, draft)
                .await
                .expect("profile created")
                .id
        }
    };
    let worker = f.worker("Only", software_worker()).await;
    let disc = edit(synthetic_disc(disc_dir.path(), items));
    let job = f
        .app
        .queue_disc_import_job(
            crate::transcoding::jobs::DiscImportJob {
                import_id: "import-synthetic".to_string(),
                title_id: "title-synthetic".to_string(),
                facet: None,
                disc,
            },
            &profile,
            crate::transcoding::jobs::TranscodeJobOrigin {
                queued_by: None,
                original: None,
                trigger: JobTriggerSource::SystemInternal,
                trigger_ref_id: None,
            },
        )
        .await
        .expect("queued");
    DiscFixture {
        f,
        scratch,
        disc_dir,
        assembler,
        imports,
        submissions,
        worker,
        job,
    }
}

impl DiscFixture {
    /// Start the job's next run, check it reads `item`'s byte range, and
    /// hand in its piece; the pass ends done. The piece's path.
    async fn copy_item(&self, app: &AppUseCase, item: usize) -> std::path::PathBuf {
        app.transcode_dispatch_pass().await.expect("dispatch pass");
        let job = self.f.job(&self.job.id).await;
        assert_eq!(job.state, TranscodeJobState::Running, "item {item} runs");
        let start = self.f.started().pop().expect("started");
        let disc = job.disc.as_ref().expect("disc");
        assert_eq!(
            start.source,
            crate::transcoding::jobs::TranscodeSource::Extents(vec![
                disc.extent(&disc.items[item])
            ]),
            "the run reads item {item}'s range"
        );
        assert_eq!(start.run, job.run);
        let dir = self.scratch.path().join(&job.id);
        std::fs::create_dir_all(&dir).expect("job scratch");
        let piece = dir.join(format!("r{}-side.mkv", job.run));
        std::fs::write(&piece, b"synthetic piece").expect("piece");
        assert!(
            app.record_transcode_piece(
                &self.worker,
                &job.id,
                TranscodePiece {
                    run: job.run,
                    segment: None,
                    path: piece.to_string_lossy().into_owned(),
                    size: 15,
                    crc: None,
                    item: None,
                },
            )
            .await
            .expect("recorded")
        );
        app.transcode_pass_ended(
            &self.worker,
            &job.id,
            job.run,
            pass_end(TranscodePassOutcome::Done, "PASS_DONE"),
        )
        .await
        .expect("answered");
        piece
    }

    async fn appended(&self, items: u32) -> TranscodeJob {
        wait_for("the item to be added", || async {
            let job = self.f.job(&self.job.id).await;
            (job.disc.as_ref().is_some_and(|disc| disc.appended == items)
                && job.state != TranscodeJobState::Assembling)
                .then_some(job)
        })
        .await
    }

    async fn ended(&self) -> TranscodeJob {
        wait_for("the job to end", || async {
            let job = self.f.job(&self.job.id).await;
            (job.state == TranscodeJobState::Failed).then_some(job)
        })
        .await
    }
}

#[tokio::test]
async fn a_disc_title_is_copied_item_by_item_into_one_file() {
    let mut d = disc_fixture(3).await;
    d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    let before = folder_bytes(d.disc_dir.path());
    for item in 0..2 {
        let piece = d.copy_item(&d.f.app, item).await;
        let job = d.appended(item as u32 + 1).await;
        assert_eq!(
            job.state,
            TranscodeJobState::Queued,
            "queued for the next item"
        );
        assert!(!piece.exists(), "an added piece is removed from scratch");
        assert!(job.ledger.pieces.is_empty());
    }
    let piece = d.copy_item(&d.f.app, 2).await;
    // The copied title becomes the source the profile encodes.
    let copied = wait_for("the title to be copied", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
            .then_some(job)
    })
    .await;
    assert!(!piece.exists());
    let title = d.scratch.path().join(&d.job.id).join("title.mkv");
    assert_eq!(copied.source_path, title.to_string_lossy());
    assert_eq!(std::fs::read(&title).expect("title"), vec![0, 1, 2]);
    assert_eq!(copied.source_size, 3);
    let requests = d.assembler.requests.lock().unwrap().clone();
    assert_eq!(
        requests
            .iter()
            .map(|request| request.item)
            .collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
    assert!(requests.iter().all(|request| request.piece.is_some()));
    assert_eq!(
        requests[0].record,
        d.scratch.path().join(&d.job.id).join("title.mkv.append")
    );
    assert_eq!(
        folder_bytes(d.disc_dir.path()),
        before,
        "the disc is only read"
    );
}

/// A disc job's copied title is planned from the profile as it stood when
/// the job was queued: an edit that would scale the 1080p title to 720p,
/// or deleting the profile, changes nothing about it.
#[tokio::test]
async fn a_disc_title_is_planned_from_the_profile_the_job_was_queued_with() {
    for deleted in [false, true] {
        let mut d = disc_fixture(1).await;
        d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
        let queued = d.job.plan.profile.clone();
        if deleted {
            d.f.app
                .delete_transcode_profile(&d.f.admin, &queued.profile_id)
                .await
                .expect("profile deleted");
        } else {
            let mut edited = queued.profile(Utc::now());
            let video = edited.video.as_mut().expect("video");
            video.resolution = crate::transcode_profiles::TranscodeResolution::P720;
            d.f.app
                .update_transcode_profile(
                    &d.f.admin,
                    &queued.profile_id,
                    TranscodeProfileDraft {
                        name: "Edited".to_string(),
                        kind: edited.kind,
                        encoder: edited.encoder,
                        level: edited.level,
                        video: edited.video,
                        audio: edited.audio,
                        expert: None,
                    },
                )
                .await
                .expect("profile edited");
        }
        d.copy_item(&d.f.app, 0).await;
        let copied = wait_for("the title to be planned", || async {
            let job = d.f.job(&d.job.id).await;
            job.disc
                .as_ref()
                .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
                .then_some(job)
        })
        .await;
        assert_eq!(copied.plan.profile, queued, "deleted: {deleted}");
        let video = copied.plan.video.as_ref().expect("the title is encoded");
        assert_eq!(video.scale, None, "deleted: {deleted}");
    }
}

/// A disc title is planned with the audio languages its title had when the
/// job was queued, not with what the title says once the copy is done.
#[tokio::test]
async fn a_disc_title_keeps_the_languages_read_when_the_job_was_queued() {
    let mut d = disc_fixture_using(1, DiscProfile::KeepsTitleLanguages, |disc| disc).await;
    d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    let queued = d.job.plan.keep_languages.clone();
    assert!(queued.contains(&"jpn".to_string()), "{queued:?}");
    d.f.app
        .services
        .catalog
        .titles
        .delete("title-synthetic")
        .await
        .expect("title removed");
    d.copy_item(&d.f.app, 0).await;
    let copied = wait_for("the title to be planned", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
            .then_some(job)
    })
    .await;
    assert_eq!(copied.plan.keep_languages, queued);
}

/// Reports `analysed_source()` for any file.
struct DiscTitleAnalyzer;

#[async_trait::async_trait]
impl MediaAnalyzer for DiscTitleAnalyzer {
    async fn analyze_file(&self, _path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        Ok(MediaAnalysisOutcome::Valid(Box::new(MediaFileAnalysis {
            details: analysed_source(),
            video_codec: None,
            video_width: Some(1920),
            video_height: Some(1080),
            video_bitrate_kbps: None,
            video_bit_depth: Some(10),
            video_hdr_format: None,
            dovi_profile: None,
            dovi_bl_compat_id: None,
            video_frame_rate: None,
            video_profile: None,
            audio_codec: None,
            audio_profile: None,
            audio_channels: Some(2),
            audio_bitrate_kbps: None,
            audio_languages: Vec::new(),
            audio_streams: Vec::new(),
            subtitle_languages: Vec::new(),
            subtitle_codecs: Vec::new(),
            subtitle_streams: Vec::new(),
            has_multiaudio: false,
            duration_seconds: Some(60),
            num_chapters: None,
            container_format: Some("Matroska".to_string()),
        })))
    }
}

/// Reads every file as an H.264 picture whose sequence allows fields, with
/// the picture scan given.
struct PictureScanAnalyzer {
    scan: Option<scryer_media_types::PictureScan>,
    calls: AtomicUsize,
}

#[async_trait::async_trait]
impl MediaAnalyzer for PictureScanAnalyzer {
    async fn analyze_file(&self, path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.calls.fetch_add(1, AtomicOrdering::SeqCst);
        let MediaAnalysisOutcome::Valid(mut analysis) =
            DiscTitleAnalyzer.analyze_file(path).await?
        else {
            unreachable!("the copied title reads as valid");
        };
        analysis.details = old_shaped_h264();
        analysis.details.streams[0].metadata.picture_scan = self.scan;
        if self
            .scan
            .is_some_and(|scan| scan.progressive == scan.pictures)
        {
            analysis.details.streams[0].metadata.field_order = Some("progressive".into());
        }
        Ok(MediaAnalysisOutcome::Valid(analysis))
    }
}

/// An analysis from before the picture scan: an H.264 film whose sequence
/// header allows fields, read as interlaced from that alone.
fn old_shaped_h264() -> AnalysisDetails {
    let mut source = analysed_source();
    source.streams[0].codec = Some("h264".into());
    source.streams[0].metadata.bit_depth = Some(8);
    source.streams[0].metadata.field_order = Some("interlaced".into());
    source
}

/// A stored analysis from before the picture scan is read again once when
/// the plan needs the scan: progressive pictures queue the job and the new
/// analysis is stored; a read that still gives no pictures is refused.
#[tokio::test]
async fn an_analysis_without_the_picture_scan_is_read_again_before_planning() {
    use crate::transcoding::jobs::refusal;

    let progressive = {
        let mut scan = scryer_media_types::PictureScan::default();
        scan.pictures = 16;
        scan.progressive = 16;
        scan
    };
    for (scan, queued) in [(Some(progressive), true), (None, false)] {
        let mut f = fixture();
        let analyzer = Arc::new(PictureScanAnalyzer {
            scan,
            calls: AtomicUsize::new(0),
        });
        f.app.services.library.media_analyzer = analyzer.clone();
        let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
        let file = f.media_file("old-film").await;
        f.files.store.lock().await[0].analysis_details = old_shaped_h264();

        let result = f.app.queue_transcode_job(&f.admin, &file, &profile).await;
        assert_eq!(analyzer.calls.load(AtomicOrdering::SeqCst), 1, "read once");
        let stored = f.files.store.lock().await[0].analysis_details.clone();
        if queued {
            let job = result.expect("queued");
            assert_eq!(job.plan.video.as_ref().map(|video| video.stream), Some(0));
            assert_eq!(stored.streams[0].metadata.picture_scan, Some(progressive));
        } else {
            let error = result.expect_err("refused");
            assert_eq!(
                error.validation_reason(),
                Some(refusal::SOURCE_SCAN_UNKNOWN)
            );
            assert_eq!(stored.streams[0].metadata.picture_scan, None);
        }
    }
}

/// A rule's batch queues a file whose stored analysis predates the picture
/// scan without reading it; the one re-read comes when its job is about to
/// start, and the job then starts or is refused for review.
#[tokio::test]
async fn a_rule_batch_reads_the_pictures_only_when_the_job_is_about_to_start() {
    use crate::transcoding::jobs::refusal;

    let progressive = {
        let mut scan = scryer_media_types::PictureScan::default();
        scan.pictures = 16;
        scan.progressive = 16;
        scan
    };
    for (scan, ends) in [
        (Some(progressive), TranscodeJobState::Running),
        (None, TranscodeJobState::Refused),
    ] {
        let mut f = fixture();
        let analyzer = Arc::new(PictureScanAnalyzer {
            scan,
            calls: AtomicUsize::new(0),
        });
        f.app.services.library.media_analyzer = analyzer.clone();
        let profile_id = f.profile("Archive", TranscodeHardware::PreferGpu).await;
        let profile = f
            .app
            .services
            .config
            .transcode_profiles
            .get(&profile_id)
            .await
            .expect("profile read")
            .expect("profile");
        f.media_file("old-film").await;
        f.files.store.lock().await[0].analysis_details = old_shaped_h264();
        let files: Vec<TitleMediaFile> = f.files.store.lock().await.clone();

        let outcome = f
            .app
            .queue_rule_transcode_jobs(
                &files,
                &profile,
                crate::transcoding::jobs::TranscodeJobOrigin {
                    queued_by: None,
                    original: None,
                    trigger: JobTriggerSource::Rule,
                    trigger_ref_id: Some("synthetic-rule".to_string()),
                },
            )
            .await
            .expect("queued");
        assert!(outcome.refused.is_empty(), "{:?}", outcome.refused);
        assert_eq!(
            analyzer.calls.load(AtomicOrdering::SeqCst),
            0,
            "not read in the batch"
        );
        let jobs = f.jobs.list_open(10).await.expect("jobs");
        let job = jobs.first().expect("one job").clone();
        assert_eq!(job.plan.scan_pending, Some(0));

        // No worker: nothing is about to start, so nothing is read.
        f.pass().await;
        assert_eq!(
            analyzer.calls.load(AtomicOrdering::SeqCst),
            0,
            "not read while waiting"
        );

        f.worker("Only", software_worker()).await;
        f.pass().await;
        assert_eq!(analyzer.calls.load(AtomicOrdering::SeqCst), 1, "read once");
        let after = f.job(&job.id).await;
        assert_eq!(after.state, ends);
        if ends == TranscodeJobState::Running {
            assert_eq!(after.plan.scan_pending, None, "settled");
        } else {
            assert_eq!(after.reason.as_deref(), Some(refusal::SOURCE_SCAN_UNKNOWN));
        }
    }
}

/// Reads every copied title as a Dolby Vision profile 8.1 picture over an
/// HDR10 base layer.
struct DolbyVisionTitleAnalyzer;

#[async_trait::async_trait]
impl MediaAnalyzer for DolbyVisionTitleAnalyzer {
    async fn analyze_file(&self, path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        let MediaAnalysisOutcome::Valid(mut analysis) =
            DiscTitleAnalyzer.analyze_file(path).await?
        else {
            unreachable!("the disc title analyzer reads every file");
        };
        let video = analysis
            .details
            .streams
            .iter_mut()
            .find(|stream| stream.kind == StreamKind::Video)
            .expect("video");
        video.metadata.color.primaries = Some(9);
        video.metadata.color.transfer = Some(16);
        video.metadata.color.matrix = Some(9);
        video.metadata.color.full_range = Some(false);
        video.metadata.hdr.hdr10 = Some(true);
        video.metadata.hdr.dolby_vision = Some(true);
        video.metadata.hdr.dovi = Some(scryer_media_types::DolbyVision {
            profile: Some(8),
            level: Some(6),
            base_layer_compatibility_id: Some(1),
            rpu_present: Some(true),
            enhancement_layer_present: Some(false),
            base_layer_present: Some(true),
        });
        analysis.dovi_profile = Some(8);
        analysis.dovi_bl_compat_id = Some(1);
        Ok(MediaAnalysisOutcome::Valid(analysis))
    }
}

/// A synthetic disc import record of `status`.
fn disc_import_record(status: ImportStatus) -> ImportRecord {
    let now = Utc::now().to_rfc3339();
    ImportRecord {
        id: "import-synthetic".to_string(),
        source_client_id: None,
        source_system: "synthetic".to_string(),
        source_ref: "synthetic-ref".to_string(),
        import_type: ImportType::MovieDownload,
        status,
        payload_json: "{}".to_string(),
        result_json: None,
        download_id: None,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        started_at: None,
        finished_at: None,
        created_at: now.clone(),
        updated_at: now,
    }
}

impl DiscFixture {
    /// Copy every item of the disc's title.
    async fn copy_all(&self, items: usize) {
        for item in 0..items {
            self.copy_item(&self.f.app, item).await;
            if item + 1 < items {
                self.appended(item as u32 + 1).await;
            }
        }
    }

    async fn settled(&self) -> TranscodeJob {
        wait_for("the job to settle", || async {
            let job = self.f.job(&self.job.id).await;
            matches!(
                job.state,
                TranscodeJobState::Placed | TranscodeJobState::Failed
            )
            .then_some(job)
        })
        .await
    }
}

#[tokio::test]
async fn a_copied_disc_title_is_transcoded_with_the_profile() {
    let mut d = disc_fixture(2).await;
    d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    let before = folder_bytes(d.disc_dir.path());
    d.copy_all(2).await;
    let job = wait_for("the job to encode the title", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
            .then_some(job)
    })
    .await;
    let title = d.scratch.path().join(&d.job.id).join("title.mkv");
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(job.source_path, title.to_string_lossy());
    assert_eq!(job.source_size, 2);
    assert_eq!(job.output_path, None);
    assert_eq!(job.output_blake3, None);
    assert!(job.plan.video.is_some(), "planned from the title's file");
    assert!(title.exists(), "the title stays as the source");
    d.f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    let start = d.f.started().pop().expect("started");
    assert_eq!(
        start.source,
        crate::transcoding::jobs::TranscodeSource::File {
            path: title.clone(),
            size: 2,
        }
    );
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

#[tokio::test]
async fn a_copy_only_disc_job_fails_when_its_import_is_gone_and_keeps_the_disc() {
    let d = disc_fixture_for(2, false).await;
    let before = folder_bytes(d.disc_dir.path());
    d.copy_all(2).await;
    let job = d.settled().await;
    assert_eq!(job.state, TranscodeJobState::Failed);
    assert_eq!(
        job.reason.as_deref(),
        Some(crate::transcoding::jobs::refusal::PLACEMENT_FAILED)
    );
    assert!(
        !d.scratch.path().join(&d.job.id).join("title.mkv").exists(),
        "the title is Scryer's scratch and goes with the job"
    );
    assert!(
        !d.scratch.path().join(&d.job.id).exists(),
        "the ended job's emptied folder goes"
    );
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

#[tokio::test]
async fn a_copy_only_disc_job_ends_placed_when_its_import_already_placed_it() {
    let d = disc_fixture_for(2, false).await;
    d.imports
        .records
        .lock()
        .await
        .push(disc_import_record(ImportStatus::Completed));
    let before = folder_bytes(d.disc_dir.path());
    d.copy_all(2).await;
    let job = d.settled().await;
    assert_eq!(job.state, TranscodeJobState::Placed);
    assert_eq!(
        job.reason_facts,
        vec![RefusalFact::new(
            crate::transcoding::jobs::refusal::ORIGINAL_FACT,
            crate::transcoding::jobs::refusal::ORIGINAL_KEPT,
        )]
    );
    // The import placed it before a stop; its download reads as imported.
    let recorded = d.submissions.download_tracked_states.lock().await.clone();
    assert!(
        recorded.iter().any(|(_, source, state, reason)| {
            source.is_some()
                && state == "imported"
                && reason.as_deref()
                    == Some(crate::import::workflow::disc_import::DISC_IMPORT_PLACED_TRACKED_STATE_REASON)
        }),
        "{recorded:?}"
    );
    assert!(!d.scratch.path().join(&d.job.id).join("title.mkv").exists());
    assert!(
        !d.scratch.path().join(&d.job.id).exists(),
        "the ended job's emptied folder goes"
    );
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

#[tokio::test]
async fn a_restart_between_items_copies_the_next_item() {
    let d = disc_fixture(3).await;
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    let mut app = d.f.app.clone();
    app.services.config.transcode_queue = Arc::default();
    app.runtime.jobs.job_run_tracker = crate::JobRunTracker::new();
    d.copy_item(&app, 1).await;
    let job = wait_for("the item to be added", || async {
        let job = d.f.job(&d.job.id).await;
        (job.disc.as_ref().is_some_and(|disc| disc.appended == 2)
            && job.state == TranscodeJobState::Queued)
            .then_some(job)
    })
    .await;
    assert_eq!(job.failed_runs, 0);
    let items: Vec<usize> = d
        .assembler
        .requests
        .lock()
        .unwrap()
        .iter()
        .map(|request| request.item)
        .collect();
    assert_eq!(items, vec![0, 1], "item 0 is not copied again");
}

#[tokio::test]
async fn a_seam_failure_ends_the_job_and_leaves_the_disc_as_it_was() {
    let d = disc_fixture(2).await;
    let before = folder_bytes(d.disc_dir.path());
    *d.assembler.fail.lock().unwrap() = Some((
        crate::transcoding::jobs::DiscAppendFault::SeamCheck,
        Some(1),
    ));
    d.copy_item(&d.f.app, 0).await;
    let ended = d.ended().await;
    assert_eq!(
        ended.reason.as_deref(),
        Some(refusal::DISC_SEAM_CHECK_FAILED)
    );
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("0"));
    assert_eq!(fact(&ended, refusal::DISC_TRACK_FACT), Some("1"));
    assert_eq!(
        fact(&ended, refusal::JOIN_REASON_FACT),
        Some("TRANSCODE_JOIN_SYNTHETIC")
    );
    let dir = d.scratch.path().join(&d.job.id);
    assert!(
        !dir.join("title.mkv").exists(),
        "the title's file is removed"
    );
    assert!(!dir.join("title.mkv.append").exists());
    assert_eq!(
        folder_bytes(d.disc_dir.path()),
        before,
        "the disc is only read"
    );
    let starts = d.f.started().len();
    d.f.pass().await;
    assert_eq!(d.f.started().len(), starts, "no further run");
}

/// The synthetic title with a Dolby Vision enhancement layer on 0x1015,
/// copied last in every item.
fn with_dolby_vision(
    mut disc: crate::transcoding::jobs::disc::DiscRemux,
) -> crate::transcoding::jobs::disc::DiscRemux {
    for item in &mut disc.items {
        item.tracks
            .push(crate::transcoding::jobs::disc::RemuxTrack::Copy { stream_id: 0x1015 });
    }
    disc.dolby_vision_layer = Some(0x1015);
    disc
}

#[tokio::test]
async fn a_dolby_vision_titles_copy_maps_the_layer_last_and_appends_it_with_the_title() {
    let d = disc_fixture_with(2, false, with_dolby_vision).await;
    d.imports
        .records
        .lock()
        .await
        .push(disc_import_record(ImportStatus::Completed));
    let before = folder_bytes(d.disc_dir.path());
    d.copy_item(&d.f.app, 0).await;
    let start =
        d.f.started()
            .into_iter()
            .last()
            .expect("the first item's run");
    let spec = crate::transcoding::jobs::pass_spec::pass_spec(&start.pass);
    let copied: Vec<_> = spec
        .tracks
        .iter()
        .map(|track| match track {
            scryer_transcode_command::SideTrack::Copy { stream_id, .. } => *stream_id,
            other => panic!("only copies: {other:?}"),
        })
        .collect();
    assert_eq!(copied, vec![Some(0x1011), Some(0x1100), Some(0x1015)]);
    assert_eq!(
        spec.track_outputs(),
        vec![0..1, 1..2, 2..3],
        "the layer last"
    );
    d.appended(1).await;
    d.copy_item(&d.f.app, 1).await;
    let job = d.settled().await;
    assert_eq!(job.state, TranscodeJobState::Placed);
    let requests = d.assembler.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 2);
    assert!(
        requests
            .iter()
            .all(|request| request.disc.dolby_vision_layer == Some(0x1015)),
        "every item is appended with its layer"
    );
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

#[tokio::test]
async fn a_dolby_vision_title_queued_with_an_av1_profile_is_encoded_keeping_dolby_vision() {
    let mut d = disc_fixture_with(2, true, with_dolby_vision).await;
    d.f.app.services.library.media_analyzer = Arc::new(DolbyVisionTitleAnalyzer);
    let before = folder_bytes(d.disc_dir.path());
    d.copy_all(2).await;
    let job = wait_for("the job to encode the title", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
            .then_some(job)
    })
    .await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(job.reason, None);
    assert!(
        job.plan.video.as_ref().expect("video").dolby_vision,
        "the encode carries the title's Dolby Vision"
    );
    let title = d.scratch.path().join(&d.job.id).join("title.mkv");
    assert!(title.exists(), "the title stays as the source");
    // The only worker's ffmpeg does not list Dolby Vision for its encoder,
    // so the encode is not given to it, and the job says so.
    let starts = d.f.started().len();
    d.f.pass().await;
    assert_eq!(d.f.started().len(), starts, "no worker can carry it");
    assert_eq!(d.f.job(&d.job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(
        d.f.waiting_for(&job).await.as_deref(),
        Some(refusal::WAITING_FOR_DOLBY_VISION_ENCODER)
    );
    // A pass that finds nothing new leaves the reason as it is.
    d.f.pass().await;
    assert_eq!(
        d.f.waiting_for(&job).await.as_deref(),
        Some(refusal::WAITING_FOR_DOLBY_VISION_ENCODER)
    );
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

/// A Dolby Vision encode whose workers lack only the Dolby Vision listing
/// waits with its own reason, and the first worker that lists it takes the
/// job.
#[tokio::test]
async fn a_dolby_vision_encode_waits_for_a_worker_whose_ffmpeg_codes_it() {
    let mut d = disc_fixture_with(2, true, with_dolby_vision).await;
    d.f.app.services.library.media_analyzer = Arc::new(DolbyVisionTitleAnalyzer);
    d.copy_all(2).await;
    let job = wait_for("the job to encode the title", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
            .then_some(job)
    })
    .await;
    d.f.pass().await;
    assert_eq!(
        d.f.waiting_for(&job).await.as_deref(),
        Some(refusal::WAITING_FOR_DOLBY_VISION_ENCODER)
    );

    let check_in = software_worker();
    let mut capabilities = listed_capabilities(&check_in, &[8, 10]);
    for encoder in &mut capabilities.ffmpeg.video_encoders {
        encoder.dolby_vision = true;
    }
    let coder =
        d.f.worker_reporting("Dolby Vision box", check_in, capabilities)
            .await;
    let starts = d.f.started().len();
    d.f.pass().await;
    let started = d.f.link.started.lock().unwrap().clone();
    assert_eq!(started.len(), starts + 1, "the encode starts");
    assert_eq!(started[starts].0, coder);
    let video = started[starts]
        .1
        .pass
        .video
        .clone()
        .expect("the video is encoded");
    assert!(video.dolby_vision, "the encode carries Dolby Vision");
}

#[tokio::test]
async fn a_dolby_vision_title_queued_with_a_profile_converting_only_audio_ends_without_encoding() {
    let mut d = disc_fixture_using(2, DiscProfile::ConvertsAudioOnly, with_dolby_vision).await;
    d.f.app.services.library.media_analyzer = Arc::new(DolbyVisionTitleAnalyzer);
    let before = folder_bytes(d.disc_dir.path());
    d.copy_all(2).await;
    let job = d.settled().await;
    assert_eq!(job.state, TranscodeJobState::Failed);
    assert_eq!(
        job.reason.as_deref(),
        Some(refusal::DISC_DOLBY_VISION_NOT_CARRIED)
    );
    assert!(
        !d.scratch.path().join(&d.job.id).join("title.mkv").exists(),
        "the copied title is Scryer's scratch and goes with the job"
    );
    let starts = d.f.started().len();
    d.f.pass().await;
    assert_eq!(d.f.started().len(), starts, "nothing is encoded");
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

#[tokio::test]
async fn a_dolby_vision_layer_the_join_cannot_merge_ends_the_job() {
    let d = disc_fixture_with(2, false, with_dolby_vision).await;
    let before = folder_bytes(d.disc_dir.path());
    *d.assembler.fail.lock().unwrap() =
        Some((crate::transcoding::jobs::DiscAppendFault::DolbyVision, None));
    d.copy_item(&d.f.app, 0).await;
    let ended = d.ended().await;
    assert_eq!(
        ended.reason.as_deref(),
        Some(refusal::DISC_DOLBY_VISION_NOT_CARRIED)
    );
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("0"));
    assert_eq!(
        fact(&ended, refusal::JOIN_REASON_FACT),
        Some("TRANSCODE_JOIN_SYNTHETIC")
    );
    assert!(!d.scratch.path().join(&d.job.id).join("title.mkv").exists());
    assert!(
        !d.scratch.path().join(&d.job.id).exists(),
        "the ended job's emptied folder goes"
    );
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

#[tokio::test]
async fn a_piece_with_other_tracks_ends_the_job_naming_the_track() {
    let d = disc_fixture(2).await;
    *d.assembler.fail.lock().unwrap() =
        Some((crate::transcoding::jobs::DiscAppendFault::Tracks, Some(2)));
    d.copy_item(&d.f.app, 0).await;
    let ended = d.ended().await;
    assert_eq!(ended.reason.as_deref(), Some(refusal::DISC_TRACK_MISMATCH));
    assert_eq!(fact(&ended, refusal::DISC_TRACK_FACT), Some("2"));
}

/// A disc job holds room in scratch for the rest of its title and the
/// largest item's piece through its whole copy: the room shrinks as items
/// are added, counts against every other job's space check but not its own,
/// is rebuilt from the stored count after a restart, and goes when the title
/// is copied.
#[tokio::test]
async fn a_disc_job_holds_its_title_s_room_until_the_title_is_copied() {
    let d = disc_fixture(3).await;
    let queue = d.f.app.transcode_queue();
    // Three items of 768 bytes.
    assert_eq!(queue.disc_scratch_held(&d.job.id), None);
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    assert_eq!(queue.disc_scratch_held(&d.job.id), Some(2 * 768 + 768));

    let mut floored = d.f.app.clone();
    floored.services.config.transcode_scratch_floor = 1;
    queue.set_scratch_free(2 * 768 + 768);
    assert!(
        !floored.transcode_scratch_room("synthetic-other-job").await,
        "the held room is used"
    );
    assert!(
        floored.transcode_scratch_room(&d.job.id).await,
        "the job's own pieces fit in the room it holds"
    );
    queue.set_scratch_free(2 * 768 + 768 + 1);
    assert!(floored.transcode_scratch_room("synthetic-other-job").await);

    d.copy_item(&d.f.app, 1).await;
    d.appended(2).await;
    assert_eq!(queue.disc_scratch_held(&d.job.id), Some(768 + 768));

    // A new process rebuilds the room from the stored count when it reads
    // the queue, without a space check.
    let app = restarted(&d.f);
    let again = app.transcode_queue();
    assert_eq!(again.disc_scratch_held(&d.job.id), None);
    app.open_disc_import_copy("import-synthetic")
        .await
        .expect("queue read");
    assert_eq!(again.disc_scratch_held(&d.job.id), Some(768 + 768));

    d.copy_item(&d.f.app, 2).await;
    wait_for("the title to be copied", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.appended == 3)
            .then_some(())
    })
    .await;
    assert_eq!(queue.disc_scratch_held(&d.job.id), None);
}

/// A disc Scryer unpacked from a download's archives is read where it lies,
/// in the download's extraction workspace. While its disc job is open the
/// workspace stays: on the download's import settling, through the sweep of
/// settled downloads, and after a restart. Once the job ends the sweep
/// removes it as before. Other workspaces and files are swept as they are
/// without a disc job.
#[cfg(feature = "runtime-archives")]
#[tokio::test]
async fn an_open_disc_job_keeps_the_extraction_workspace_its_disc_lies_in() {
    open_disc_job_keeps_its_workspace(false).await;
}

/// The same when the library is reached through a link: a picked disc is
/// stored by its resolved path, its workspace by the path through the link.
#[cfg(all(unix, feature = "runtime-archives"))]
#[tokio::test]
async fn an_open_disc_job_keeps_a_workspace_reached_through_a_link() {
    open_disc_job_keeps_its_workspace(true).await;
}

#[cfg(feature = "runtime-archives")]
async fn open_disc_job_keeps_its_workspace(through_a_link: bool) {
    use crate::import::archive_extraction::{
        ARCHIVE_EXTRACTION_DIR_NAME, DownloadExtractionKey, settle_download_extraction,
        sweep_settled_download_extractions,
    };
    let folder = tempfile::tempdir().expect("folder");
    let library = folder.path().join("library");
    std::fs::create_dir(&library).expect("library");
    #[cfg(unix)]
    let library = if through_a_link {
        let link = folder.path().join("library-link");
        std::os::unix::fs::symlink(&library, &link).expect("link");
        link
    } else {
        library
    };
    let key = |item: &str| DownloadExtractionKey::new(Some("client-1"), item).expect("key");
    let disc_key = key("synthetic-disc-item");
    let workspace =
        crate::archive_extractor::create_test_download_workspace(&disc_key.destination(&library));
    let disc_root = if through_a_link {
        std::fs::canonicalize(&workspace).expect("resolved")
    } else {
        workspace.clone()
    }
    .join("Synthetic.Disc");
    let other_key = key("synthetic-other-item");
    let other =
        crate::archive_extractor::create_test_download_workspace(&other_key.destination(&library));
    std::fs::write(other.join("Other.Feature.mkv"), b"other").expect("other");
    let operator_file = library
        .join(ARCHIVE_EXTRACTION_DIR_NAME)
        .join("Operator.Notes.txt");
    std::fs::write(&operator_file, b"operator").expect("operator file");
    let d = disc_fixture_using(2, DiscProfile::CopiesOnly, |_| {
        synthetic_disc(&disc_root, 2)
    })
    .await;
    let before = folder_bytes(&disc_root);
    let app = &d.f.app;
    let mut now = Utc::now();
    app.runtime.environment.set_fixed_now_for_tests(Some(now));
    for (key, root) in [(&disc_key, &workspace), (&other_key, &other)] {
        key.save_in(
            app,
            &key.test_record(root, crate::ArchiveExtractionState::Extracted, now),
        )
        .await;
    }
    let past_retention = |app: &AppUseCase, now: &mut chrono::DateTime<Utc>| {
        *now += crate::import::archive_extraction::SETTLED_WORKSPACE_RETENTION
            + chrono::Duration::minutes(1);
        app.runtime.environment.set_fixed_now_for_tests(Some(*now));
    };

    // The download's import settles while its title waits to be copied.
    settle_download_extraction(app, &disc_key, true).await;
    settle_download_extraction(app, &other_key, false).await;
    app.runtime
        .imports
        .archive_workspace_upkeep
        .drain_removals()
        .await;
    assert_eq!(folder_bytes(&disc_root), before, "kept while queued");
    assert!(disc_key.record_in(app).await.is_some());

    past_retention(app, &mut now);
    let swept = sweep_settled_download_extractions(app)
        .await
        .expect("sweep");
    assert_eq!((swept.removed, swept.deferred), (1, 1));
    assert_eq!(folder_bytes(&disc_root), before, "kept through the sweep");
    assert!(
        !other.exists(),
        "a workspace without a disc job goes as before"
    );
    assert!(other_key.record_in(app).await.is_none());

    // A new process reads the open job from the store.
    let app = restarted(&d.f);
    past_retention(&app, &mut now);
    let swept = sweep_settled_download_extractions(&app)
        .await
        .expect("sweep");
    assert_eq!((swept.removed, swept.deferred), (0, 1));
    assert_eq!(folder_bytes(&disc_root), before, "kept after a restart");

    // The job ends: the workspace goes on the sweep's next due pass.
    app.cancel_transcode_job(&d.f.admin, &d.job.id)
        .await
        .expect("cancelled");
    past_retention(&app, &mut now);
    let swept = sweep_settled_download_extractions(&app)
        .await
        .expect("sweep");
    assert_eq!((swept.removed, swept.deferred), (1, 0));
    assert!(!workspace.exists(), "removed once the job ended");
    assert!(disc_key.record_in(&app).await.is_none());
    assert!(operator_file.exists(), "a neighbouring file stays");
    assert!(d.disc_dir.path().join("BDMV").exists());
}

/// A disc job that fails or is cancelled during its copy gives its room
/// back.
#[tokio::test]
async fn a_disc_job_that_ends_during_its_copy_gives_its_room_back() {
    let d = disc_fixture(3).await;
    let queue = d.f.app.transcode_queue();
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    assert!(queue.disc_scratch_held(&d.job.id).is_some());
    *d.assembler.fail.lock().unwrap() =
        Some((crate::transcoding::jobs::DiscAppendFault::Other, None));
    d.copy_item(&d.f.app, 1).await;
    assert_eq!(
        d.ended().await.reason.as_deref(),
        Some(refusal::DISC_APPEND_FAILED)
    );
    assert_eq!(queue.disc_scratch_held(&d.job.id), None);

    let d = disc_fixture(3).await;
    let queue = d.f.app.transcode_queue();
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    assert!(queue.disc_scratch_held(&d.job.id).is_some());
    d.f.app
        .cancel_transcode_job(&d.f.admin, &d.job.id)
        .await
        .expect("cancelled");
    assert_eq!(queue.disc_scratch_held(&d.job.id), None);
}

/// Give `path` `seconds` as its modification time.
fn set_modified(path: &std::path::Path, seconds: u64) {
    std::fs::File::options()
        .write(true)
        .open(path)
        .expect("opened")
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::from_secs(seconds))
        .expect("time set");
}

/// A clip rewritten at its own size, its name and size as they were, is
/// another file: the item is not added and the job ends as changed.
#[tokio::test]
async fn a_clip_rewritten_at_its_size_ends_the_job() {
    let d = disc_fixture(2).await;
    let job = d.f.job(&d.job.id).await;
    let disc = job.disc.as_ref().expect("disc");
    assert_eq!(disc.clip_records.len(), 2, "one record per clip played");
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    let clip = d
        .disc_dir
        .path()
        .join("BDMV")
        .join("STREAM")
        .join("00001.m2ts");
    std::fs::write(&clip, vec![7u8; 1000]).expect("rewritten");
    set_modified(&clip, 1_700_000_000);
    d.copy_item(&d.f.app, 1).await;
    let ended = d.ended().await;
    assert_eq!(ended.reason.as_deref(), Some(refusal::DISC_SOURCE_CHANGED));
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("1"));
    assert_eq!(
        d.assembler.requests.lock().unwrap().len(),
        1,
        "the rewritten item is not added"
    );
}

/// A disc folder made of links, as a linked library keeps one: each clip
/// is recorded by the file its link reaches. Items whose files are as they
/// were are added; a target rewritten behind an untouched link ends the job
/// as changed, and nothing of the disc or its targets is written.
#[cfg(unix)]
#[tokio::test]
async fn a_linked_clip_is_held_to_the_file_its_link_reaches() {
    let targets = tempfile::tempdir().expect("targets");
    let d = disc_fixture_with(3, true, |disc| {
        let stream = std::path::Path::new(&disc.root).join("BDMV").join("STREAM");
        for item in &disc.items {
            let name = item.clip_path.rsplit('/').next().expect("name");
            let target = targets.path().join(name);
            std::fs::rename(stream.join(name), &target).expect("moved aside");
            std::os::unix::fs::symlink(&target, stream.join(name)).expect("linked");
        }
        disc
    })
    .await;
    assert_eq!(
        d.f.job(&d.job.id)
            .await
            .disc
            .expect("disc")
            .clip_records
            .len(),
        3
    );
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    d.copy_item(&d.f.app, 1).await;
    d.appended(2).await;
    let link = d
        .disc_dir
        .path()
        .join("BDMV")
        .join("STREAM")
        .join("00002.m2ts");
    let link_text = std::fs::read_link(&link).expect("link");
    let target = targets.path().join("00002.m2ts");
    std::fs::write(&target, vec![9u8; 1000]).expect("rewritten");
    set_modified(&target, 1_700_000_000);
    d.copy_item(&d.f.app, 2).await;
    let ended = d.ended().await;
    assert_eq!(ended.reason.as_deref(), Some(refusal::DISC_SOURCE_CHANGED));
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("2"));
    assert_eq!(d.assembler.requests.lock().unwrap().len(), 2);
    // The link itself is left as it was: only what it reaches changed.
    assert_eq!(std::fs::read_link(&link).expect("link"), link_text);
}

/// A clip that does not read is not a changed clip: the job ends as an
/// append that failed, and the clip is not taken for another file.
#[cfg(unix)]
#[tokio::test]
async fn an_unreadable_clip_is_not_a_changed_one() {
    use std::os::unix::fs::PermissionsExt;
    let d = disc_fixture(2).await;
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    let stream = d.disc_dir.path().join("BDMV").join("STREAM");
    std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o000)).expect("locked");
    d.copy_item(&d.f.app, 1).await;
    let ended = d.ended().await;
    std::fs::set_permissions(&stream, std::fs::Permissions::from_mode(0o755)).expect("unlocked");
    assert_eq!(ended.reason.as_deref(), Some(refusal::DISC_APPEND_FAILED));
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("1"));
    assert_eq!(d.assembler.requests.lock().unwrap().len(), 1);
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_clip_that_changed_size_ends_the_job() {
    let d = disc_fixture(2).await;
    d.copy_item(&d.f.app, 0).await;
    d.appended(1).await;
    std::fs::write(
        d.disc_dir
            .path()
            .join("BDMV")
            .join("STREAM")
            .join("00001.m2ts"),
        vec![1u8; 900],
    )
    .expect("changed");
    d.copy_item(&d.f.app, 1).await;
    let ended = d.ended().await;
    assert_eq!(ended.reason.as_deref(), Some(refusal::DISC_SOURCE_CHANGED));
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("1"));
    assert_eq!(
        d.assembler.requests.lock().unwrap().len(),
        1,
        "the changed item is not added"
    );
}

/// The synthetic disc import as an import that queued its copy leaves it:
/// held, waiting for the copy, the download's sources kept.
fn queued_disc_import_record() -> ImportRecord {
    let now = Utc::now();
    let mut record = disc_import_record(ImportStatus::Skipped);
    record.payload_json = serde_json::json!({ "archive_processing_pending": true }).to_string();
    record.result_json = Some(
        serde_json::json!({
            "import_id": "import-synthetic",
            "decision": "skipped",
            "skip_reason": "policy_mismatch",
            "title_id": "title-synthetic",
            "source_path": "/synthetic-disc/BDMV/STREAM/00000.m2ts",
            "episode_ids": [],
            "error_message": "The film is being copied.",
            "reason_code": crate::error_reasons::import::DISC_REMUX_QUEUED,
            "started_at": now,
            "completed_at": now,
        })
        .to_string(),
    );
    record
}

impl DiscFixture {
    /// The synthetic import's record and its result.
    async fn import(&self) -> (ImportRecord, scryer_domain::ImportResult) {
        let record = self
            .imports
            .records
            .lock()
            .await
            .iter()
            .find(|record| record.id == "import-synthetic")
            .cloned()
            .expect("the import");
        let result = serde_json::from_str(record.result_json.as_deref().expect("a result"))
            .expect("an automatic import's result");
        (record, result)
    }

    /// Assert the import says its copy ended as `state` with `reason`, and
    /// is otherwise held as before.
    async fn assert_copy_ended(&self, state: &str, reason: Option<&str>) {
        let (record, result) = self.import().await;
        assert_eq!(record.status, ImportStatus::Skipped, "still held");
        assert_eq!(
            result.reason_code.as_deref(),
            Some(crate::error_reasons::import::DISC_REMUX_ENDED),
            "{result:?}"
        );
        assert_eq!(
            result.disc_copy_end,
            Some(scryer_domain::DiscCopyEnd {
                job_id: self.job.id.clone(),
                state: state.to_string(),
                reason_code: reason.map(str::to_string),
            })
        );
        assert_eq!(result.decision, scryer_domain::ImportDecision::Skipped);
        assert!(!result.release_burned, "nothing is blocklisted");
        assert!(
            record
                .payload_json
                .contains("\"archive_processing_pending\":true"),
            "the download keeps its sources: {}",
            record.payload_json
        );
        let overlay = crate::integration::workflow::import_record_result_overlay(&record);
        assert_eq!(
            overlay.reason_code.as_deref(),
            Some(crate::error_reasons::import::DISC_REMUX_ENDED),
            "the queue row reads the ended copy"
        );
    }
}

/// A disc copy that fails settles its import with the job's own reason; the
/// import stays held and the disc is untouched.
#[tokio::test]
async fn a_failed_disc_copy_settles_its_import_with_the_jobs_reason() {
    let d = disc_fixture(2).await;
    d.imports
        .records
        .lock()
        .await
        .push(queued_disc_import_record());
    let before = folder_bytes(d.disc_dir.path());
    *d.assembler.fail.lock().unwrap() = Some((
        crate::transcoding::jobs::DiscAppendFault::SeamCheck,
        Some(1),
    ));
    d.copy_item(&d.f.app, 0).await;
    let ended = d.ended().await;
    assert_eq!(
        ended.reason.as_deref(),
        Some(refusal::DISC_SEAM_CHECK_FAILED)
    );
    d.assert_copy_ended("failed", Some(refusal::DISC_SEAM_CHECK_FAILED))
        .await;
    assert_eq!(folder_bytes(d.disc_dir.path()), before);
}

/// A disc copy a worker refuses settles its import with the refusal.
#[tokio::test]
async fn a_refused_disc_copy_settles_its_import_with_the_refusal() {
    let d = disc_fixture(2).await;
    d.imports
        .records
        .lock()
        .await
        .push(queued_disc_import_record());
    d.f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    assert_eq!(d.f.job(&d.job.id).await.state, TranscodeJobState::Running);
    d.f.app
        .transcode_job_refused_by_worker(
            &d.worker,
            &d.job.id,
            crate::transcoding::jobs::TranscodeWorkerRefusal::SourceSizeOutOfRange,
        )
        .await
        .expect("handled");
    assert_eq!(d.f.job(&d.job.id).await.state, TranscodeJobState::Refused);
    d.assert_copy_ended("refused", Some(refusal::SOURCE_SIZE_OUT_OF_RANGE))
        .await;
}

/// A disc copy Scryer stopped in the middle of is failed at the restart,
/// and its import is settled in the same pass that ends it.
#[tokio::test]
async fn a_disc_copy_that_died_with_scryer_settles_its_import_at_the_restart() {
    let d = disc_fixture(2).await;
    d.imports
        .records
        .lock()
        .await
        .push(queued_disc_import_record());
    d.f.pass().await;
    let mut died = d.f.job(&d.job.id).await;
    assert_eq!(died.state, TranscodeJobState::Running);
    died.worker_id = Some(crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID.to_string());
    deaths_spent(&mut died, refusal::PHASE_PASS);
    d.f.jobs.inner.update(&died, None).await.expect("stored");

    let app = restarted(&d.f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");

    let failed = read_job(&app, &d.f, &d.job.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(failed.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
    d.assert_copy_ended("failed", Some(refusal::DIED_WITH_SCRYER))
        .await;
}

/// The import learns of a job's end before the end is stored. Scryer
/// stopping in between leaves the job open and the import settled; the job
/// then ends at its next end, and the import follows it to that end.
#[tokio::test]
async fn an_import_settled_before_its_jobs_end_was_stored_follows_the_job_after_a_restart() {
    let d = disc_fixture(2).await;
    d.imports
        .records
        .lock()
        .await
        .push(queued_disc_import_record());
    // The state a stop between the two writes leaves: the import says the
    // job was cancelled, the job is still queued.
    crate::import::workflow::disc_import::settle_ended_disc_copies(
        &d.f.app,
        &[crate::import::workflow::disc_import::EndedDiscCopy {
            import_id: "import-synthetic".to_string(),
            end: scryer_domain::DiscCopyEnd {
                job_id: d.job.id.clone(),
                state: "cancelled".to_string(),
                reason_code: None,
            },
        }],
    )
    .await
    .expect("settled");
    assert_eq!(d.f.job(&d.job.id).await.state, TranscodeJobState::Queued);

    let app = restarted(&d.f);
    *d.assembler.fail.lock().unwrap() = Some((
        crate::transcoding::jobs::DiscAppendFault::SeamCheck,
        Some(1),
    ));
    d.copy_item(&app, 0).await;
    let ended = d.ended().await;
    assert_eq!(
        ended.reason.as_deref(),
        Some(refusal::DISC_SEAM_CHECK_FAILED)
    );
    d.assert_copy_ended("failed", Some(refusal::DISC_SEAM_CHECK_FAILED))
        .await;
}

/// An import the copy did not leave waiting for it is not touched when the
/// job ends: here a placed one, and one a later attempt rewrote.
#[tokio::test]
async fn a_disc_copys_end_leaves_an_import_that_no_longer_waits_for_it() {
    for status in [ImportStatus::Completed, ImportStatus::Skipped] {
        let d = disc_fixture(2).await;
        let mut record = queued_disc_import_record();
        record.status = status;
        let mut result: serde_json::Value =
            serde_json::from_str(record.result_json.as_deref().unwrap()).unwrap();
        if status == ImportStatus::Skipped {
            result["reason_code"] = crate::error_reasons::import::DISC_TITLE_UNCLEAR.into();
        }
        record.result_json = Some(result.to_string());
        let stored = record.result_json.clone();
        d.imports.records.lock().await.push(record);
        d.f.app
            .cancel_transcode_job_now(&d.job.id)
            .await
            .expect("cancelled");
        assert_eq!(d.f.job(&d.job.id).await.state, TranscodeJobState::Cancelled);
        let (record, _) = d.import().await;
        assert_eq!(record.status, status);
        assert_eq!(record.result_json, stored, "{status:?} is left as it was");
    }
}

/// A job whose local run died with Scryer leaves its pieces and run folder
/// in the job's own scratch folder; the restart that fails the job clears
/// them by the names runs build. An unknown name in the job's folder or in a
/// run folder, and another job's folder, stay.
#[tokio::test]
async fn a_restart_clears_what_a_dead_local_run_left_and_keeps_the_rest() {
    let d = disc_fixture(2).await;
    d.imports
        .records
        .lock()
        .await
        .push(queued_disc_import_record());
    d.f.pass().await;
    let mut died = d.f.job(&d.job.id).await;
    assert_eq!(died.state, TranscodeJobState::Running);
    died.worker_id = Some(crate::transcoding::local_ffmpeg::LOCAL_EXECUTOR_ID.to_string());
    deaths_spent(&mut died, refusal::PHASE_PASS);
    d.f.jobs.inner.update(&died, None).await.expect("stored");

    let job_dir = d.scratch.path().join(&d.job.id);
    let run_dir = job_dir.join("run-1");
    std::fs::create_dir_all(&run_dir).expect("run folder");
    std::fs::write(job_dir.join("r1-side.part"), b"side").expect("side part");
    std::fs::write(job_dir.join("r1-v0.part"), b"segment part").expect("segment part");
    std::fs::write(job_dir.join("r1-v1.mkv"), b"unrecorded piece").expect("piece");
    std::fs::write(run_dir.join("v0000.mkv"), b"segment").expect("segment");
    std::fs::write(
        run_dir.join(scryer_transcode_command::translate::SEGMENT_LIST),
        b"csv",
    )
    .expect("list");
    // Names no run builds.
    std::fs::write(job_dir.join("operator-notes.txt"), b"keep").expect("neighbour");
    std::fs::write(job_dir.join("r1-side.part.bak"), b"keep").expect("lookalike");
    let lookalike = job_dir.join("run-1b");
    std::fs::create_dir_all(&lookalike).expect("lookalike folder");
    std::fs::write(lookalike.join("v0000.mkv"), b"keep").expect("lookalike segment");
    let other = d.scratch.path().join("other-job");
    std::fs::create_dir_all(&other).expect("other job");
    std::fs::write(other.join("r1-side.part"), b"keep").expect("other job's part");

    let app = restarted(&d.f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    let failed = read_job(&app, &d.f, &d.job.id).await;
    assert_eq!(failed.reason.as_deref(), Some(refusal::DIED_WITH_SCRYER));
    app.transcode_queue().scratch_tidied().await;

    let mut left: Vec<String> = std::fs::read_dir(&job_dir)
        .expect("the folder stays for what it still holds")
        .map(|entry| {
            entry
                .expect("entry")
                .file_name()
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    left.sort();
    assert_eq!(
        left,
        vec!["operator-notes.txt", "r1-side.part.bak", "run-1b"]
    );
    assert!(lookalike.join("v0000.mkv").exists());
    assert!(
        other.join("r1-side.part").exists(),
        "another job's folder stays"
    );
}

/// Scryer stopped after the import placed a disc's title and before the
/// job ended: the restart's check finds the import placed, ends the job
/// placed and tells the download's row it is imported.
#[tokio::test]
async fn a_restart_after_a_disc_title_was_placed_settles_the_downloads_row() {
    let d = disc_fixture_for(2, false).await;
    d.imports
        .records
        .lock()
        .await
        .push(disc_import_record(ImportStatus::Completed));
    let mut cut_off = d.f.job(&d.job.id).await;
    cut_off.state = TranscodeJobState::Assembling;
    cut_off.worker_id = None;
    cut_off.output_path = Some(
        d.scratch
            .path()
            .join(&d.job.id)
            .join("title.mkv")
            .to_string_lossy()
            .into_owned(),
    );
    cut_off.output_size = Some(1024);
    cut_off.output_blake3 = Some(blake3::hash(b"synthetic title").to_hex().to_string());
    d.f.jobs.inner.update(&cut_off, None).await.expect("stored");

    let app = restarted(&d.f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");
    let job = wait_for("the check to end the job", || async {
        let job = d.f.job(&d.job.id).await;
        (job.state == TranscodeJobState::Placed).then_some(job)
    })
    .await;
    assert_eq!(job.state, TranscodeJobState::Placed);
    let recorded = d.submissions.download_tracked_states.lock().await.clone();
    assert!(
        recorded.iter().any(|(_, _, state, reason)| {
            state == "imported"
                && reason.as_deref()
                    == Some(crate::import::workflow::disc_import::DISC_IMPORT_PLACED_TRACKED_STATE_REASON)
        }),
        "{recorded:?}"
    );
}

// ── Turned off by the environment ───────────────────────────────────────────

/// `f`'s instance with transcoding turned off by the environment, over the
/// same stores and a queue that is not loaded yet, as a restart with
/// `SCRYER_DISABLE_TRANSCODING` set would find them.
fn disabled_instance(f: &Fixture) -> AppUseCase {
    let mut app = f
        .app
        .with_test_overrides(|services| services.with_transcoding_disabled_by_environment(true));
    app.services.config.transcode_queue = Arc::default();
    app.runtime.jobs.job_run_tracker = crate::JobRunTracker::new();
    app
}

fn assert_disabled<T: std::fmt::Debug>(result: AppResult<T>, what: &str) {
    let error = result.expect_err(what);
    assert_eq!(
        error.validation_reason(),
        Some(crate::transcoding::availability::refusal::DISABLED_BY_ENVIRONMENT),
        "{what}: {error}"
    );
}

#[tokio::test]
async fn a_disabled_instance_starts_nothing_and_an_enabled_one_then_picks_the_job_up() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    let stored_before = f.jobs.get(&job.id).await.unwrap().unwrap();
    let writes = f.jobs.writes();

    let disabled = disabled_instance(&f);
    assert!(disabled.transcoding_disabled_by_environment());
    // The dispatcher returns at once: nothing to stop.
    tokio::time::timeout(
        std::time::Duration::from_secs(30),
        disabled.run_transcode_dispatcher(tokio_util::sync::CancellationToken::new()),
    )
    .await
    .expect("the dispatcher does not run");
    disabled
        .transcode_dispatch_pass()
        .await
        .expect("a pass does nothing");
    assert!(f.started().is_empty(), "no job is given to the worker");
    assert_eq!(f.jobs.writes(), writes, "no job is written");
    assert_eq!(
        f.jobs.get(&job.id).await.unwrap().unwrap(),
        stored_before,
        "the job is left as it was"
    );
    assert!(f.transcode_runs().await.is_empty(), "no run is started");

    // The instance without the switch, over the same store and worker, takes
    // the job.
    assert!(!f.app.transcoding_disabled_by_environment());
    f.pass().await;
    assert_eq!(f.link.started_on(&job.id), vec![(worker, 1)]);
    assert_eq!(
        f.jobs.get(&job.id).await.unwrap().unwrap().state,
        TranscodeJobState::Running
    );
}

#[tokio::test]
async fn a_disabled_instance_refuses_what_starts_or_sets_up_transcoding() {
    use crate::transcoding::executors::ExecutorRef;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let file = f.media_file("file-a").await;
    let app = disabled_instance(&f);
    let admin = &f.admin;

    assert_disabled(
        app.queue_transcode_job(admin, &file, &profile).await,
        "queue a job",
    );
    let draft = || TranscodeProfileDraft {
        name: "Synthetic".to_string(),
        kind: crate::transcode_profiles::TranscodeProfileKind::Encode,
        encoder: TranscodeEncoder::RemoteWorker,
        level: Some(crate::transcode_profiles::TranscodeLevel::Simple),
        video: Some(simple_video()),
        audio: Some(simple_audio()),
        expert: None,
    };
    assert_disabled(
        app.create_transcode_profile(admin, draft()).await,
        "create a profile",
    );
    assert_disabled(
        app.update_transcode_profile(admin, &profile, draft()).await,
        "update a profile",
    );
    assert_disabled(
        app.set_quality_profile_transcoding(
            admin,
            "synthetic-quality-profile",
            Some((
                profile.clone(),
                Some(crate::transcode_profiles::TranscodeOriginal::Keep),
            )),
        )
        .await,
        "name a profile in a quality profile",
    );
    assert_disabled(
        app.register_transcode_worker(admin, "Another").await,
        "register a worker",
    );
    assert_disabled(
        app.rename_transcode_worker(admin, &worker, "Renamed").await,
        "rename a worker",
    );
    assert_disabled(
        app.release_transcode_worker_parked_job(admin, &worker, "synthetic-job")
            .await,
        "release a parked job",
    );
    assert_disabled(
        app.set_transcode_executor_threads(
            admin,
            &ExecutorRef::Worker(worker.clone()),
            crate::transcoding::threads::ExecutorThreadsInput {
                automatic: true,
                count: None,
            },
        )
        .await,
        "set a thread count",
    );
    assert_disabled(
        app.set_transcode_storage_mappings(
            admin,
            &ExecutorRef::Worker(worker.clone()),
            vec![crate::transcoding::storage_mappings::StorageMappingInput {
                scryer_prefix: "/synthetic-library".to_string(),
                host_prefix: "/mnt/synthetic".to_string(),
            }],
        )
        .await,
        "add a storage mapping",
    );
    assert_disabled(
        app.update_transcode_settings(admin, TranscodeSettings::default())
            .await,
        "unpause transcoding",
    );
    assert_disabled(
        app.set_transcode_local_ffmpeg_enabled(admin, true).await,
        "turn the local ffmpeg on",
    );
    assert_disabled(
        app.install_transcode_managed_ffmpeg(admin).await,
        "install ffmpeg",
    );
    assert_disabled(
        app.check_transcode_managed_ffmpeg_update(admin).await,
        "look for an ffmpeg update",
    );
    assert_disabled(
        app.update_transcode_managed_ffmpeg(admin).await,
        "update ffmpeg",
    );
    assert_disabled(
        app.set_transcode_managed_ffmpeg_auto_update(admin, true)
            .await,
        "turn auto-update on",
    );
    let host = || crate::transcoding::ssh_hosts::TranscodeSshHostInput {
        name: "Synthetic host".to_string(),
        proxy_config_id: "synthetic-proxy".to_string(),
        ffmpeg_path: None,
        scratch_dir: "/synthetic-scratch".to_string(),
        is_enabled: true,
    };
    assert_disabled(
        app.create_transcode_ssh_host(admin, host()).await,
        "add an SSH host",
    );
    assert_disabled(
        app.update_transcode_ssh_host(admin, "synthetic-host", host())
            .await,
        "change an SSH host",
    );
    assert_disabled(
        app.set_transcode_ssh_host_enabled(admin, "synthetic-host", true)
            .await,
        "turn an SSH host on",
    );
    assert_disabled(
        app.probe_transcode_ssh_host(admin, "synthetic-host").await,
        "probe an SSH host",
    );

    // Permission is checked first: a caller without it gets that refusal.
    let mut user = test_admin_user();
    user.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    let error = app
        .queue_transcode_job(&user, &file, &profile)
        .await
        .expect_err("refused");
    assert_ne!(
        error.validation_reason(),
        Some(crate::transcoding::availability::refusal::DISABLED_BY_ENVIRONMENT)
    );
    let error = app
        .create_transcode_profile(&user, draft())
        .await
        .expect_err("refused");
    assert_ne!(
        error.validation_reason(),
        Some(crate::transcoding::availability::refusal::DISABLED_BY_ENVIRONMENT)
    );
    assert!(f.started().is_empty());
}

#[tokio::test]
async fn a_disabled_instance_still_stops_and_removes() {
    use crate::transcoding::executors::ExecutorRef;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.map_storage(&worker, "/synthetic-library", "/mnt/synthetic")
        .await;
    let first = f.queue(&f.media_file("file-a").await, &profile).await;
    let second = f.queue(&f.media_file("file-b").await, &profile).await;
    let app = disabled_instance(&f);
    let admin = &f.admin;

    // Pausing a waiting job works; resuming it is refused and leaves it.
    assert_eq!(
        app.pause_transcode_job(admin, &second.id)
            .await
            .expect("paused")
            .state,
        TranscodeJobState::Paused
    );
    assert_disabled(
        app.resume_transcode_job(admin, &second.id).await,
        "resume a job",
    );
    assert_eq!(f.job(&second.id).await.state, TranscodeJobState::Paused);

    // A waiting job is cancelled with no dispatcher running.
    let cancelled = app
        .cancel_transcode_job(admin, &first.id)
        .await
        .expect("cancelled");
    assert_eq!(cancelled.state, TranscodeJobState::Cancelled);

    // Saves that only stop or remove go through.
    let stored = app.get_transcode_settings(admin).await.unwrap().settings;
    app.update_transcode_settings(
        admin,
        TranscodeSettings {
            paused: true,
            schedule: stored.schedule,
        },
    )
    .await
    .expect("paused transcoding");
    let mappings = app
        .transcode_storage_mappings_for(&ExecutorRef::Worker(worker.clone()))
        .await
        .unwrap();
    assert_eq!(mappings.len(), 1);
    app.set_transcode_storage_mappings(
        admin,
        &ExecutorRef::Worker(worker.clone()),
        vec![crate::transcoding::storage_mappings::StorageMappingInput {
            scryer_prefix: mappings[0].scryer_prefix.clone(),
            host_prefix: mappings[0].host_prefix.clone(),
        }],
    )
    .await
    .expect("a save that keeps a stored mapping");
    app.set_transcode_storage_mappings(admin, &ExecutorRef::Worker(worker.clone()), Vec::new())
        .await
        .expect("mappings removed");
    app.set_transcode_local_ffmpeg_enabled(admin, false)
        .await
        .expect("local ffmpeg turned off");
    app.set_transcode_managed_ffmpeg_auto_update(admin, false)
        .await
        .expect("auto-update turned off");
    app.set_quality_profile_transcoding(admin, "synthetic-quality-profile", None)
        .await
        .ok();
    app.revoke_transcode_worker(admin, &worker)
        .await
        .expect("worker revoked");
    app.remove_transcode_worker(admin, &worker)
        .await
        .expect("worker removed");
    app.delete_transcode_profile(admin, &profile)
        .await
        .expect("profile deleted");
    assert!(f.started().is_empty(), "nothing was started");
}

#[tokio::test]
async fn a_disabled_instance_reads_open_jobs_without_changing_them() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let running = f.jobs.get(&job.id).await.unwrap().unwrap();
    assert_eq!(running.state, TranscodeJobState::Running);
    let writes = f.jobs.writes();

    let app = disabled_instance(&f);
    let listed = app
        .list_transcode_jobs(&f.admin, TranscodeJobQuery::default())
        .await
        .expect("jobs read");
    assert!(listed.jobs.iter().any(|listed| listed.id == job.id));
    assert!(
        app.open_disc_job_roots().await.unwrap().is_empty(),
        "the open jobs are read"
    );
    assert_eq!(f.jobs.writes(), writes, "reading them writes nothing");
    assert_eq!(f.jobs.get(&job.id).await.unwrap().unwrap(), running);
}

#[tokio::test]
async fn started_jobs_show_why_they_wait_on_a_disabled_instance_and_can_be_cancelled() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut jobs = Vec::new();
    for (worker, file) in [("One", "file-a"), ("Two", "file-b"), ("Three", "file-c")] {
        f.worker(worker, software_worker()).await;
        jobs.push(f.queue(&f.media_file(file).await, &profile).await);
    }
    let waiting = f.queue(&f.media_file("file-d").await, &profile).await;
    f.pass().await;
    f.app
        .pause_transcode_job(&f.admin, &jobs[1].id)
        .await
        .expect("paused");
    let mut runs = Vec::new();
    for job in &jobs {
        runs.push(f.job(&job.id).await.job_run_id.expect("started"));
    }
    assert_eq!(f.job(&waiting.id).await.state, TranscodeJobState::Queued);
    let writes = f.jobs.writes();
    let stored_runs = format!("{:?}", f.transcode_runs().await);

    let app = disabled_instance(&f);
    app.run_transcode_dispatcher(tokio_util::sync::CancellationToken::new())
        .await;
    assert_eq!(f.jobs.writes(), writes, "showing the jobs writes none");
    assert_eq!(
        format!("{:?}", f.transcode_runs().await),
        stored_runs,
        "nor any run"
    );
    let off = crate::transcoding::availability::refusal::DISABLED_BY_ENVIRONMENT;
    let tracker = &app.runtime.jobs.job_run_tracker;
    let shown = tracker.active_run(&runs[0]).await.expect("shown");
    assert_eq!(shown.status, JobRunStatus::Queued);
    assert_eq!(
        shown.activity.queue.expect("waits").waiting_for,
        off,
        "the run says why it waits"
    );
    let paused = tracker.active_run(&runs[1]).await.expect("shown");
    assert_eq!(paused.status, JobRunStatus::Paused);
    let listed = app
        .waiting_transcode_jobs(&f.admin, None, 0)
        .await
        .expect("waiting jobs");
    assert_eq!(
        listed
            .jobs
            .iter()
            .find(|job| job.id == waiting.id)
            .expect("listed")
            .waiting_for
            .as_deref(),
        Some(off)
    );

    // Resuming is refused; cancelling works, for a paused run too.
    assert_disabled(app.resume_job_run(&f.admin, &runs[1]).await, "resume a run");
    for (job, run) in jobs.iter().zip(&runs).take(2) {
        app.cancel_job_run(&f.admin, run).await.expect("cancelled");
        assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Cancelled);
        assert!(
            tracker.active_run(run).await.is_none(),
            "the run ends with its job"
        );
    }
    let left = f.job(&jobs[2].id).await;
    assert_eq!(left.state, TranscodeJobState::Running, "left as it was");
}

/// A failed or cancelled job is queued again as a new job with the same
/// file, profile, choice for the original and rule behind it. A job still
/// open, a file that changed and a file that is gone are refused with
/// their reasons.
#[tokio::test]
async fn an_ended_job_is_queued_again_with_its_own_choice() {
    use crate::transcode_profiles::TranscodeOriginal;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("file-a").await;
    let job = f
        .app
        .queue_transcode_job_from(
            &file,
            &profile,
            crate::transcoding::jobs::TranscodeJobOrigin {
                queued_by: None,
                original: Some(TranscodeOriginal::Delete),
                trigger: crate::JobTriggerSource::Rule,
                trigger_ref_id: Some("rule-synthetic".to_string()),
            },
        )
        .await
        .expect("queued by a rule");
    let open = f
        .app
        .retry_transcode_job(&f.admin, &job.id)
        .await
        .expect_err("an open job is not queued again");
    assert_eq!(open.validation_reason(), Some(refusal::STATE_CONFLICT));

    f.app
        .cancel_transcode_job(&f.admin, &job.id)
        .await
        .expect("cancelled");
    let again = f
        .app
        .retry_transcode_job(&f.admin, &job.id)
        .await
        .expect("queued again");
    assert_ne!(again.id, job.id);
    assert_eq!(again.state, TranscodeJobState::Queued);
    assert_eq!(again.subject, job.subject);
    assert_eq!(again.profile_id, job.profile_id);
    assert_eq!(again.original, Some(TranscodeOriginal::Delete));
    assert_eq!(again.started_by, Some(crate::JobTriggerSource::Rule));
    assert_eq!(again.started_by_ref_id.as_deref(), Some("rule-synthetic"));
    assert_eq!(again.queued_by.as_deref(), Some(f.admin.id.as_str()));

    f.app
        .cancel_transcode_job(&f.admin, &again.id)
        .await
        .expect("cancelled");
    for file in f.files.store.lock().await.iter_mut() {
        file.size_bytes += 1;
    }
    let changed = f
        .app
        .retry_transcode_job(&f.admin, &again.id)
        .await
        .expect_err("a changed file is not queued again");
    assert_eq!(changed.validation_reason(), Some(refusal::SOURCE_CHANGED));

    f.files.store.lock().await.clear();
    let gone = f
        .app
        .retry_transcode_job(&f.admin, &again.id)
        .await
        .expect_err("a file that is gone is not queued again");
    assert_eq!(gone.reason(), Some(refusal::MEDIA_FILE_NOT_FOUND));
}

/// A transcode whose destination holds another file is refused when it is
/// queued, and fails before its first run when the file appears after;
/// nothing is encoded and the other file stays.
#[tokio::test]
async fn a_taken_destination_is_refused_before_anything_is_encoded() {
    use crate::transcode_profiles::TranscodeOriginal;
    let f = fixture();
    let library = Scratch::new("taken");
    let source = library.0.join("Synthetic Taken.mkv");
    std::fs::write(&source, vec![3u8; 4096]).unwrap();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.map_storage(&worker, &library.0.to_string_lossy(), "/mnt/synthetic")
        .await;
    let file = f.media_file_at("file-taken", &source).await;
    let dest = crate::transcoding::jobs::transcode_destination(&source, false);
    std::fs::write(&dest, b"another file").unwrap();

    let refused = f
        .app
        .queue_transcode_job_choosing(&f.admin, &file, &profile, Some(TranscodeOriginal::Keep))
        .await
        .expect_err("refused at queue time");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::DESTINATION_TAKEN)
    );

    std::fs::remove_file(&dest).unwrap();
    let job = f
        .app
        .queue_transcode_job_choosing(&f.admin, &file, &profile, Some(TranscodeOriginal::Keep))
        .await
        .expect("queued once the place is free");
    std::fs::write(&dest, b"another file").unwrap();
    f.pass().await;

    assert!(f.started().is_empty(), "nothing was given to the worker");
    let ended = f.job(&job.id).await;
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_eq!(ended.reason.as_deref(), Some(refusal::DESTINATION_TAKEN));
    assert_eq!(std::fs::read(&dest).unwrap(), b"another file");
}

/// A join that reads where held pieces end from their names: segment `n`
/// holds frames from `150 s * n` to just before `150 s * (n + 1)`, and a
/// stopped side stream ends every track at 280 s.
struct ResumingAssembler;

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for ResumingAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        _request: crate::transcoding::jobs::AssemblyRequest,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        Err(crate::transcoding::jobs::AssemblyFailure {
            code: None,
            detail: "synthetic".to_string(),
        })
    }

    async fn cut_side_ends(
        &self,
        _path: PathBuf,
        starts: Vec<Option<crate::transcoding::jobs::resume::TrackMark>>,
    ) -> Result<
        crate::transcoding::jobs::resume::CutSideEnds,
        crate::transcoding::jobs::resume::PieceReadFailure,
    > {
        Ok(crate::transcoding::jobs::resume::CutSideEnds {
            ends: starts
                .iter()
                .map(|_| Some(crate::transcoding::jobs::resume::TrackMark::KeyAt { ts: 280_000 }))
                .collect(),
            first_ts: Some(0),
        })
    }

    async fn audio_grid(
        &self,
        _source: PathBuf,
        _stream: u32,
    ) -> Result<
        crate::transcoding::jobs::resume::OpusGrid,
        crate::transcoding::jobs::resume::PieceReadFailure,
    > {
        Ok(crate::transcoding::jobs::resume::OpusGrid {
            sample_rate: 48_000,
            spacing: 1_536,
            key_offset: 0,
            frame: 1_536,
            first_sample: 0,
        })
    }

    async fn segment_times(
        &self,
        path: PathBuf,
    ) -> Result<
        crate::transcoding::jobs::resume::SegmentTimes,
        crate::transcoding::jobs::resume::PieceReadFailure,
    > {
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let segment: i64 = name
            .trim_start_matches("r1-v")
            .trim_end_matches(".mkv")
            .parse()
            .expect("a segment name");
        Ok(crate::transcoding::jobs::resume::SegmentTimes {
            first_ts: segment * 150_000,
            last_ts: segment * 150_000 + 149_983,
        })
    }
}

/// A job that copies the source's audio and adds a stereo Opus track,
/// whose first run kept segments 0 and 1 and wrote part of its side
/// stream, then was paused.
async fn paused_with_pieces(
    f: &mut Fixture,
    scratch: &std::path::Path,
) -> (TranscodeJob, String, String, Vec<PathBuf>) {
    f.app.services.config.transcode_assembler = Arc::new(ResumingAssembler);
    f.app.services.config.transcode_scratch = Some(scratch.to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let mut video = simple_video();
    video.hardware = TranscodeHardware::PreferGpu;
    video.quality_preset = None;
    video.quality_scale = Some(7);
    video.hdr = crate::transcode_profiles::TranscodeHdr::Keep;
    let mut audio = simple_audio();
    audio.action = crate::transcode_profiles::TranscodeAudioAction::AddStereoTrack;
    audio.quality_preset = None;
    audio.bitrate_per_channel_kbps = Some(64);
    let profile = f
        .app
        .create_transcode_profile(
            &f.admin,
            TranscodeProfileDraft {
                name: "Keep and add stereo".to_string(),
                kind: crate::transcode_profiles::TranscodeProfileKind::Encode,
                encoder: TranscodeEncoder::RemoteWorker,
                level: Some(crate::transcode_profiles::TranscodeLevel::Intermediate),
                video: Some(video),
                audio: Some(audio),
                expert: None,
            },
        )
        .await
        .expect("profile created")
        .id;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    let job_dir = scratch.join(&job.id);
    std::fs::create_dir_all(&job_dir).expect("job dir");
    let mut segments = Vec::new();
    for segment in 0..2u32 {
        let path = job_dir.join(format!("r1-v{segment}.mkv"));
        std::fs::write(&path, b"synthetic segment").expect("segment");
        assert!(
            f.app
                .record_transcode_piece(
                    &worker,
                    &job.id,
                    TranscodePiece {
                        run: 1,
                        segment: Some(segment),
                        path: path.to_string_lossy().into_owned(),
                        size: 17,
                        crc: Some(7),
                        item: None,
                    },
                )
                .await
                .expect("recorded")
        );
        segments.push(path);
    }
    std::fs::write(job_dir.join("r1-side.part"), b"synthetic side stream").expect("side part");
    let run_id = f.job(&job.id).await.job_run_id.unwrap();
    f.app
        .pause_job_run(&f.admin, &run_id)
        .await
        .expect("paused");
    (job, worker, run_id, segments)
}

#[tokio::test]
async fn a_paused_job_keeps_its_pieces_and_its_next_run_goes_on_from_them() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let (job, _, run_id, segments) = paused_with_pieces(&mut f, scratch.path()).await;
    let paused = f.job(&job.id).await;
    assert_eq!(paused.ledger.pieces.len(), 2, "a pause keeps the segments");
    assert!(segments.iter().all(|path| path.exists()));
    assert!(scratch.path().join(&job.id).join("r1-side.part").exists());

    f.app
        .resume_job_run(&f.admin, &run_id)
        .await
        .expect("resumed");
    f.pass().await;

    let running = f.job(&job.id).await;
    assert_eq!(running.state, TranscodeJobState::Running);
    assert_eq!(running.run, 2);
    assert_eq!(running.confirmed_segments, 2);
    let cut = scratch.path().join(&job.id).join("r1-cut.mkv");
    assert_eq!(
        std::fs::read(&cut).expect("the stopped run's side stream is kept"),
        b"synthetic side stream"
    );
    assert!(!scratch.path().join(&job.id).join("r1-side.part").exists());
    let mut held: Vec<(u32, Option<u32>)> = running
        .ledger
        .pieces
        .iter()
        .map(|piece| (piece.run, piece.segment))
        .collect();
    held.sort();
    assert_eq!(held, vec![(1, None), (1, Some(0)), (1, Some(1))]);
    let resume = running
        .ledger
        .resume
        .as_ref()
        .expect("what the run goes on from");
    assert_eq!(resume.run, 2);
    assert_eq!(resume.started_over, None);
    assert_eq!(resume.cuts.len(), 1);

    let started = f
        .link
        .started
        .lock()
        .unwrap()
        .last()
        .cloned()
        .expect("started");
    assert_eq!(started.1.run, 2);
    let pass_resume = started.1.pass.resume.expect("the pass goes on");
    assert_eq!(pass_resume.first_segment, 2);
    assert_eq!(pass_resume.trim_us, Some(299_983_501));
    // The copied track goes on at 280 s, and the source is read from a
    // second before it.
    assert_eq!(
        resume.starts,
        vec![Some(crate::transcoding::jobs::resume::TrackMark::KeyAt {
            ts: 280_000
        })]
    );
    assert_eq!(pass_resume.seek_cs, 27_900);
    // The job's source streams were read for Opus grids once; it has no
    // Opus track, so none is given.
    assert!(started.1.pass.opus.is_empty());
    assert_eq!(running.ledger.opus_grids, Some(Default::default()));
}

#[tokio::test]
async fn pieces_made_with_other_settings_are_dropped_and_the_run_starts_over() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let (job, worker, run_id, segments) = paused_with_pieces(&mut f, scratch.path()).await;
    let neighbour = scratch.path().join(&job.id).join("operator-notes.txt");
    std::fs::write(&neighbour, b"keep").expect("neighbour");
    // The worker comes back with another ffmpeg.
    let mut check_in = software_worker();
    check_in.ffmpeg.fork_level = Some(check_in.ffmpeg.fork_level.unwrap_or(0) + 1);
    let capabilities = listed_capabilities(&check_in, &[8, 10]);
    f.app
        .record_transcode_worker_check_in(
            &worker,
            Some("1.0.0"),
            Some(WorkerProtocolRange {
                current: LINK_PROTOCOL_VERSION,
                min: LINK_PROTOCOL_VERSION,
            }),
            None,
            check_in,
        )
        .await
        .expect("checked in");
    f.app
        .record_transcode_worker_capabilities(&worker, capabilities)
        .await
        .expect("capabilities recorded");

    f.app
        .resume_job_run(&f.admin, &run_id)
        .await
        .expect("resumed");
    f.pass().await;

    let running = f.job(&job.id).await;
    assert_eq!(running.run, 2);
    assert!(running.ledger.pieces.is_empty());
    assert_eq!(running.confirmed_segments, 0);
    assert!(segments.iter().all(|path| !path.exists()));
    assert!(!scratch.path().join(&job.id).join("r1-side.part").exists());
    assert!(neighbour.exists(), "a file no run made stays");
    let resume = running.ledger.resume.as_ref().expect("the new run's start");
    assert_eq!(
        resume
            .started_over
            .as_ref()
            .map(|over| (over.run, over.reason.as_str())),
        Some((2, refusal::RESUME_SETTINGS_CHANGED))
    );
    let started = f
        .link
        .started
        .lock()
        .unwrap()
        .last()
        .cloned()
        .expect("started");
    assert_eq!(started.1.pass.resume, None);
}

// Trials of Expert arguments on a worker.

use crate::transcoding::trials::{TRIAL_DEADLINE, TrialUnavailable};
use scryer_transcode_command::{TrialEnd, TrialSpec};

impl Fixture {
    async fn trial(&self, worker_id: &str) -> Result<TrialEnd, TrialUnavailable> {
        self.app
            .run_trial_on_worker(worker_id, TrialSpec::default(), TRIAL_DEADLINE)
            .await
            .expect("worker store read")
    }

    /// Start a trial on `worker_id` whose end is held until the returned
    /// sender answers it; returns once the trial reached the link.
    async fn held_trial(
        &self,
        worker_id: &str,
    ) -> (
        tokio::sync::oneshot::Sender<Result<TrialEnd, TrialUnavailable>>,
        tokio::task::JoinHandle<Result<TrialEnd, TrialUnavailable>>,
    ) {
        let (answer, waiting) = tokio::sync::oneshot::channel();
        *self.link.trial_answer.lock().unwrap() = Some(waiting);
        let app = self.app.clone();
        let worker_id = worker_id.to_string();
        let trial = tokio::spawn(async move {
            app.run_trial_on_worker(&worker_id, TrialSpec::default(), TRIAL_DEADLINE)
                .await
                .expect("worker store read")
        });
        self.link.trial_reached.notified().await;
        (answer, trial)
    }
}

#[test]
fn a_trial_waits_longer_than_the_worker_lets_it_run() {
    assert!(
        TRIAL_DEADLINE > Duration::from_secs(scryer_transcode_command::trial::TRIAL_WALL_SECONDS)
    );
}

#[tokio::test]
async fn a_trial_on_an_unknown_or_unconnected_worker_does_not_run() {
    let f = fixture();
    assert_eq!(
        f.trial("no-such-worker").await,
        Err(TrialUnavailable::UnknownWorker)
    );
    let worker = f.worker("Worker", software_worker()).await;
    f.link.disconnect(&worker);
    assert_eq!(f.trial(&worker).await, Err(TrialUnavailable::NotConnected));
    f.link.connect(&worker);
    assert_eq!(f.trial(&worker).await, Ok(trial_passed()));
    f.app
        .revoke_transcode_worker(&f.admin, &worker)
        .await
        .expect("revoked");
    f.link.connect(&worker);
    assert_eq!(f.trial(&worker).await, Err(TrialUnavailable::UnknownWorker));
}

#[tokio::test]
async fn a_worker_whose_check_in_does_not_offer_trials_is_too_old() {
    let f = fixture();
    let worker = f.worker("Worker", software_worker()).await;
    f.link.live.lock().unwrap().get_mut(&worker).unwrap().trials = false;
    assert_eq!(f.trial(&worker).await, Err(TrialUnavailable::TooOld));
    assert!(f.app.transcode_queue().trialing().is_empty());
}

#[tokio::test]
async fn a_worker_running_a_job_takes_no_trial() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Worker", software_worker()).await;
    let file = f.media_file("file-a").await;
    let job = f.queue(&file, &profile).await;
    f.pass().await;
    assert_eq!(
        f.job(&job.id).await.worker_id.as_deref(),
        Some(worker.as_str())
    );
    assert_eq!(f.trial(&worker).await, Err(TrialUnavailable::BusyWithJob));
    assert!(f.app.transcode_queue().trialing().is_empty());
}

#[tokio::test]
async fn a_trial_holds_its_worker_from_jobs_and_other_trials_until_it_ends() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Worker", software_worker()).await;
    let (answer, trial) = f.held_trial(&worker).await;
    assert_eq!(f.app.transcode_queue().trialing(), vec![worker.clone()]);

    assert_eq!(f.trial(&worker).await, Err(TrialUnavailable::BusyWithTrial));
    let file = f.media_file("file-a").await;
    let job = f.queue(&file, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert!(f.link.started_on(&job.id).is_empty());

    answer.send(Ok(trial_passed())).unwrap();
    assert_eq!(trial.await.unwrap(), Ok(trial_passed()));
    assert!(f.app.transcode_queue().trialing().is_empty());
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
    assert_eq!(f.link.started_on(&job.id).len(), 1);
}

#[tokio::test]
async fn a_worker_that_turns_a_trial_away_for_a_job_reports_it_busy() {
    let f = fixture();
    let worker = f.worker("Worker", software_worker()).await;
    let (answer, trial) = f.held_trial(&worker).await;
    answer
        .send(Ok(TrialEnd::Refused {
            code: scryer_transcode_link::messages::TRIAL_WORKER_BUSY.to_string(),
            detail: "busy".to_string(),
            argument: None,
            accepted: None,
        }))
        .unwrap();
    assert_eq!(trial.await.unwrap(), Err(TrialUnavailable::BusyWithJob));
    assert!(f.app.transcode_queue().trialing().is_empty());
}

#[tokio::test]
async fn a_dropped_link_ends_the_trial_and_lets_the_worker_go() {
    let f = fixture();
    let worker = f.worker("Worker", software_worker()).await;
    let (answer, trial) = f.held_trial(&worker).await;
    answer.send(Err(TrialUnavailable::LinkDropped)).unwrap();
    assert_eq!(trial.await.unwrap(), Err(TrialUnavailable::LinkDropped));
    assert!(f.app.transcode_queue().trialing().is_empty());
}

#[tokio::test]
async fn a_caller_that_goes_away_keeps_the_worker_held_until_the_trial_ends() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Worker", software_worker()).await;
    let (answer, trial) = f.held_trial(&worker).await;
    trial.abort();
    assert!(trial.await.unwrap_err().is_cancelled());
    // The trial may still run on the worker.
    assert_eq!(f.app.transcode_queue().trialing(), vec![worker.clone()]);
    let file = f.media_file("file-a").await;
    let job = f.queue(&file, &profile).await;
    f.pass().await;
    assert!(f.link.started_on(&job.id).is_empty());

    // Its end lets the worker go; the release asks for a pass.
    answer.send(Ok(trial_passed())).unwrap();
    let queue = f.app.transcode_queue();
    while !queue.trialing().is_empty() {
        queue.rung().await;
    }
    f.pass().await;
    assert_eq!(f.link.started_on(&job.id).len(), 1);
}
