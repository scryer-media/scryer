//! The transcode queue: jobs queued, shown in activity, given to workers,
//! paused, cancelled and ended, against in-memory stores and a recording
//! stand-in for the worker link. Each dispatch pass is run by the test, so
//! nothing races a background dispatcher.

#[cfg(feature = "runtime-media-analysis")]
mod read_attempts;
#[cfg(feature = "runtime-media-analysis")]
mod resumed_reads;
mod summary;
#[cfg(feature = "runtime-media-analysis")]
mod title_pieces;
#[cfg(feature = "runtime-media-analysis")]
mod worker_copies;
mod worker_schedules;
#[cfg(feature = "runtime-media-analysis")]
mod worker_titles;

use std::sync::Mutex as StdMutex;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering as AtomicOrdering};
use std::time::Duration;

use chrono::Utc;
use scryer_media_types::{AnalysisDetails, StreamDetail, StreamKind};

use super::*;
use crate::transcode_profiles::tests::{simple_audio, simple_video};
use crate::transcode_profiles::{TranscodeHardware, TranscodeProfileDraft};
use crate::transcoding::TranscodeSettings;
use crate::transcoding::jobs::plan::PlannedEncoder;
use crate::transcoding::jobs::{
    InMemoryTranscodeJobRepository, MAX_RUNS, TranscodeJob, TranscodeJobFailure,
    TranscodeJobFilter, TranscodeJobQuery, TranscodeJobRepository, TranscodeJobState,
    TranscodePassEnd, TranscodePassGuard, TranscodePassOutcome, TranscodePiece, TranscodeRunAnswer,
    TranscodeStart, refusal,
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
    /// The optical report of each worker with a drive, as connected ones
    /// give it.
    optical: StdMutex<Vec<crate::optical::inventory::OpticalWorker>>,
    /// The connected workers whose ffmpeg does no disc and menu work.
    outside_ffmpeg: StdMutex<HashSet<String>>,
    /// Every optical read run given to a worker.
    optical_started: StdMutex<Vec<(String, crate::transcoding::jobs::OpticalReadStart)>>,
    /// The navigation frame of the disc in the drive, by its generation.
    navigation: StdMutex<HashMap<u64, Vec<u8>>>,
    /// The drive generations a navigation was asked for, in order.
    navigations: StdMutex<Vec<u64>>,
    /// Why the next navigations fail, first to last.
    navigation_errors:
        StdMutex<std::collections::VecDeque<crate::optical::refusal::DriveRequestError>>,
    /// The drives a navigation runs on now: another there is refused.
    navigating: StdMutex<std::collections::HashSet<String>>,
    /// Every eject asked for: the drive and its generation.
    ejects: StdMutex<Vec<(String, u64)>>,
    /// Bytes of a disc read its import holds, as the link counts them.
    optical_held: std::sync::atomic::AtomicU64,
    /// Files of it that are whole.
    optical_held_files: std::sync::atomic::AtomicU32,
    /// Every import whose reads were let go of, and whether its folder was
    /// there then.
    optical_released: StdMutex<Vec<(String, bool)>>,
    /// Scryer's scratch, for `optical_released`.
    scratch: StdMutex<Option<std::path::PathBuf>>,
    /// The code the worker refuses an eject with; `None` ejects.
    eject_refusal: StdMutex<Option<scryer_domain::OpticalEjectCode>>,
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

    fn disc_and_menu_workers(&self) -> Vec<String> {
        let outside = self.outside_ffmpeg.lock().unwrap();
        self.live
            .lock()
            .unwrap()
            .keys()
            .filter(|worker| !outside.contains(*worker))
            .cloned()
            .collect()
    }

    fn optical_workers(&self) -> Vec<crate::optical::inventory::OpticalWorker> {
        let live = self.live.lock().unwrap();
        self.optical
            .lock()
            .unwrap()
            .iter()
            .filter(|worker| live.contains_key(&worker.worker_id))
            .cloned()
            .collect()
    }

    fn start_optical_read(
        &self,
        worker_id: &str,
        start: &crate::transcoding::jobs::OpticalReadStart,
    ) -> bool {
        self.optical_started
            .lock()
            .unwrap()
            .push((worker_id.to_string(), start.clone()));
        true
    }

    async fn held_optical_read(
        &self,
        _start: &crate::transcoding::jobs::OpticalReadStart,
    ) -> crate::transcoding::jobs::OpticalReadHeld {
        use std::sync::atomic::Ordering;
        crate::transcoding::jobs::OpticalReadHeld {
            bytes: self.optical_held.load(Ordering::SeqCst),
            files: self.optical_held_files.load(Ordering::SeqCst),
        }
    }

    async fn release_optical_reads(&self, optical_import_id: &str) {
        let there = self
            .scratch
            .lock()
            .unwrap()
            .as_deref()
            .is_some_and(|scratch| {
                crate::optical::folder::import_folder(scratch, optical_import_id)
                    .is_some_and(|folder| folder.exists())
            });
        self.optical_released
            .lock()
            .unwrap()
            .push((optical_import_id.to_owned(), there));
    }

    async fn eject_optical_disc(
        &self,
        _worker_id: &str,
        drive_id: &str,
        generation: u64,
        _request: &str,
    ) -> Result<(), scryer_domain::OpticalEjectCode> {
        self.ejects
            .lock()
            .unwrap()
            .push((drive_id.to_owned(), generation));
        match *self.eject_refusal.lock().unwrap() {
            Some(code) => Err(code),
            None => Ok(()),
        }
    }

    async fn optical_navigation(
        &self,
        _worker_id: &str,
        _job_id: &str,
        drive_id: &str,
        generation: u64,
    ) -> Result<Vec<u8>, crate::optical::refusal::FailedNavigation> {
        self.navigations.lock().unwrap().push(generation);
        if !self.navigating.lock().unwrap().insert(drive_id.to_owned()) {
            return Err(crate::optical::refusal::DriveRequestError::DriveBusy.into());
        }
        tokio::task::yield_now().await;
        self.navigating.lock().unwrap().remove(drive_id);
        if let Some(error) = self.navigation_errors.lock().unwrap().pop_front() {
            return Err(error.into());
        }
        self.navigation
            .lock()
            .unwrap()
            .get(&generation)
            .cloned()
            .ok_or(crate::optical::refusal::PassReason::DiscUnreadable.into())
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
        _stop: &crate::transcoding::trials::TrialStop,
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

    /// The connected worker says it is paused on its machine.
    fn pause(&self, worker_id: &str) {
        self.report_status(
            worker_id,
            Some(crate::transcoding::workers::WorkerLiveStatus {
                health_problems: vec![crate::transcoding::workers::check_in::WorkerHealth::Paused],
                ..Default::default()
            }),
        );
    }

    /// It says nothing of a pause again.
    fn unpause(&self, worker_id: &str) {
        self.report_status(worker_id, None);
    }

    fn report_status(
        &self,
        worker_id: &str,
        status: Option<crate::transcoding::workers::WorkerLiveStatus>,
    ) {
        self.live
            .lock()
            .unwrap()
            .get_mut(worker_id)
            .expect("a connected worker")
            .status = status;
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
        revision: scryer_media_types::ANALYSIS_REVISION,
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

    async fn stored_profile(&self, id: &str) -> crate::transcode_profiles::TranscodeProfile {
        self.app
            .services
            .config
            .transcode_profiles
            .get(id)
            .await
            .expect("read")
            .expect("the profile")
    }

    /// The quality profile a read disc is imported with exists, and names no
    /// transcode profile.
    #[cfg(feature = "runtime-media-analysis")]
    async fn names_no_transcode_profile(&self) {
        self.app
            .save_quality_profile_settings(
                &self.admin,
                crate::SaveQualityProfileSettings {
                    profiles: vec![
                        crate::builtin_default_quality_profile(),
                        test_quality_profile("profile"),
                    ],
                    replace_existing: true,
                    global_profile_id: Some(crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID.to_string()),
                    category_selections: Vec::new(),
                    global_scoring_persona: None,
                    category_persona_selections: Vec::new(),
                },
            )
            .await
            .expect("quality profiles saved");
        self.app
            .services
            .config
            .transcode_profiles
            .clear_quality_profile_transcoding("profile")
            .await
            .expect("no transcode profile");
    }

    async fn profile(&self, name: &str, hardware: TranscodeHardware) -> String {
        self.profile_in_depth(name, hardware, simple_video().bit_depth)
            .await
    }

    async fn profile_in_depth(
        &self,
        name: &str,
        hardware: TranscodeHardware,
        depth: crate::transcode_profiles::TranscodeBitDepth,
    ) -> String {
        // The hardware choice is offered from the intermediate level up.
        let mut video = simple_video();
        video.bit_depth = depth;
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
            .register_transcode_worker(&self.admin, name, None)
            .await
            .expect("registered")
            .worker
            .worker
            .id;
        self.report_as(&id, check_in, capabilities).await;
        id
    }

    /// Enrol the worker record `id`, check it in with `check_in` and
    /// `capabilities`, and connect it.
    async fn report_as(&self, id: &str, check_in: WorkerCheckIn, capabilities: WorkerCapabilities) {
        let id = id.to_string();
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

    /// Dispatch until nothing more follows: a pass, and another after the
    /// sources it had read, as the dispatcher runs when they ring it.
    async fn pass(&self) {
        loop {
            self.app
                .transcode_dispatch_pass()
                .await
                .expect("dispatch pass");
            if !self.app.transcode_queue().source_reads_done().await {
                return;
            }
        }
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
            return Some(slot.waiting_for.code().to_owned());
        }
        self.waiting(job)
            .await
            .waiting_for
            .map(|reason| reason.code().to_owned())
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

/// What a worker that can treat a source's fields reports.
fn field_capabilities(check_in: &WorkerCheckIn) -> WorkerCapabilities {
    let mut capabilities = listed_capabilities(check_in, &[8, 10]);
    let ffmpeg = &mut capabilities.ffmpeg;
    ffmpeg.filters = [
        "idet",
        "metadata",
        "bwdif",
        "fieldmatch",
        "yadif",
        "decimate",
        "settb",
        "setpts",
        "trim",
    ]
    .iter()
    .map(|filter| filter.to_string())
    .collect();
    ffmpeg.muxers = vec!["null".into()];
    ffmpeg.encoders = vec![crate::transcoding::workers::capabilities::WorkerCodec {
        name: "rawvideo".into(),
        ..Default::default()
    }];
    capabilities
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
fn every_pass_field() -> crate::transcoding::workers::PassFields {
    scryer_transcode_command::fields::Field::ALL
        .iter()
        .copied()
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
        title: None,
        phases: Vec::new(),
        ran: None,
        fields_found: None,
        outcome,
        // An end no build names reads as one a newer worker sent.
        code: refusal::PassEndCode::parse(code).unwrap_or(refusal::PassEndCode::Pass(
            scryer_transcode_link::messages::PassEnd::Unknown,
        )),
        facts: Vec::new(),
        guard: None,
        detail: "synthetic worker detail".to_string(),
        source: None,
        attachments: None,
        carried: None,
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
        Some(refusal::JobReason::WaitingForWorker.code().to_string())
    );

    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("a file has one open job at most");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::JobReason::AlreadyQueued.code())
    );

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
    assert!(f.app.transcode_job_runs_on(&first_worker).await);
    assert!(!f.app.transcode_job_runs_on("no-such-worker").await);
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
        Some(refusal::JobReason::WaitingForFreeWorker.code().to_string())
    );
    assert_eq!(
        f.waiting_for(&jobs[3]).await,
        Some(refusal::JobReason::WaitingInQueue.code().to_string())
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
        Some(refusal::JobReason::WaitingInQueue.code().to_string())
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
        Some(refusal::JobReason::WaitingForFreeWorker.code().to_string())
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
    assert_eq!(
        paused.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PausedByOperator.code())
    );
    let waiting = f.waiting(&job).await;
    assert_eq!(waiting.state, TranscodeJobState::Paused);
    assert_eq!(
        waiting.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PausedByOperator.code())
    );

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
        Some(crate::JobsReason::RunControlDenied.code())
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
        Some(
            refusal::JobReason::WaitingForCapableWorker
                .code()
                .to_string()
        )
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
        Some(
            refusal::JobReason::WaitingForTenBitEncoder
                .code()
                .to_string()
        )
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
        .remove(scryer_transcode_command::fields::Field::BitDepth);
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
        Some(refusal::JobReason::WaitingForNewerWorker.code().to_string())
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
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::ThreadsReason::OutOfBounds.code())
    );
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
            .contains(&scryer_transcode_command::fields::Field::Threads)
    );
    assert!(f.job(&job.id).await.ledger.threads_not_sent.is_empty());

    // A worker that does not read the field runs the pass without it, and
    // the job keeps a note of the run.
    let mut older = software_worker();
    older
        .pass_fields
        .remove(scryer_transcode_command::fields::Field::Threads);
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
        held.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PausedByPauseSwitch.code())
    );
    assert!(f.link.was_stopped(&worker, &first.id));
    assert_eq!(
        f.run(&first).await.expect("active").status,
        JobRunStatus::Paused
    );
    assert_eq!(
        f.waiting_for(&second).await,
        Some(refusal::JobReason::WaitingForPauseSwitch.code().to_string())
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
    assert_eq!(
        error.validation_reason(),
        Some(refusal::JobReason::StateConflict.code())
    );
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
    assert_eq!(
        paused.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PausedByOperator.code())
    );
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

/// A started worker's run that lasts until it is stopped.
struct RunsUntilStopped;

struct NoExit;

impl std::fmt::Display for NoExit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("none")
    }
}

impl crate::transcoding::started_workers::StartedWorkerExit for NoExit {
    fn reason(
        &self,
    ) -> Option<crate::reason_codes::StoredReason<crate::transcoding::started_workers::ExitReason>>
    {
        None
    }
}

#[async_trait::async_trait]
impl crate::transcoding::started_workers::StartedWorkerRunner for RunsUntilStopped {
    type Exit = NoExit;

    async fn run_once(
        &self,
        _seat: &crate::transcoding::started_workers::StartedWorkerSeat,
        stop: &tokio_util::sync::CancellationToken,
    ) -> crate::transcoding::started_workers::RunOnce<NoExit> {
        stop.cancelled().await;
        crate::transcoding::started_workers::RunOnce::Stopped
    }
}

/// A started worker Scryer stops (its host turned off, removed or no longer
/// starting) gives its running job back at the next pass, and the run does
/// not count as lost.
#[tokio::test]
async fn a_job_on_a_started_worker_scryer_stops_goes_back_at_once_without_a_loss() {
    use crate::transcoding::started_workers::StartedWorkerSeat;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let seat = StartedWorkerSeat::new("ssh:synthetic-host".to_string(), Default::default());
    let id = f
        .app
        .started_worker_seat(&seat)
        .await
        .expect("its record")
        .worker_id;
    let check_in = software_worker();
    let capabilities = listed_capabilities(&check_in, &[8, 10]);
    f.report_as(&id, check_in, capabilities).await;

    // Not kept running: never given a job.
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);

    f.app
        .keep_started_worker(seat, "launch".to_string(), Arc::new(RunsUntilStopped))
        .await;
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.state, TranscodeJobState::Running);
    assert_eq!(running.worker_id.as_deref(), Some(id.as_str()));

    f.app.stop_started_worker(&id).await;
    f.pass().await;
    let back = f.job(&job.id).await;
    assert_eq!(back.state, TranscodeJobState::Queued);
    assert_eq!(back.worker_id, None);
    assert!(back.ledger.lost.is_none(), "the run is not counted as lost");
}

/// A started worker's run that, told to stop, takes `ends_after` to end,
/// as a worker whose passes are ending does; it notes that it ended.
struct EndsSlowly {
    ends_after: std::time::Duration,
    ended: Arc<std::sync::atomic::AtomicBool>,
}

#[async_trait::async_trait]
impl crate::transcoding::started_workers::StartedWorkerRunner for EndsSlowly {
    type Exit = NoExit;

    async fn run_once(
        &self,
        _seat: &crate::transcoding::started_workers::StartedWorkerSeat,
        stop: &tokio_util::sync::CancellationToken,
    ) -> crate::transcoding::started_workers::RunOnce<NoExit> {
        stop.cancelled().await;
        tokio::time::sleep(self.ends_after).await;
        self.ended.store(true, std::sync::atomic::Ordering::SeqCst);
        crate::transcoding::started_workers::RunOnce::Stopped
    }
}

/// A started worker told to stop is given its whole stop grace to end on
/// its own, past the worker's own bound; all are told at once and waited
/// for together, and one that never ends is dropped after the grace.
#[tokio::test(start_paused = true)]
async fn a_stopped_started_worker_is_given_its_whole_stop_grace() {
    use crate::transcoding::started_workers::{STOP_GRACE, StartedWorkerSeat};
    use std::sync::atomic::{AtomicBool, Ordering};
    let f = fixture();
    let slow = |id: &str, ends_after| {
        let ended = Arc::new(AtomicBool::new(false));
        let seat = StartedWorkerSeat::new(id.to_string(), Default::default());
        let runner = Arc::new(EndsSlowly {
            ends_after,
            ended: ended.clone(),
        });
        (seat, runner, ended)
    };
    let near_grace = STOP_GRACE - std::time::Duration::from_secs(1);
    let (seat_a, runner_a, ended_a) = slow("ssh:synthetic-a", near_grace);
    let (seat_b, runner_b, ended_b) = slow("ssh:synthetic-b", near_grace);
    f.app
        .keep_started_worker(seat_a, "launch".to_string(), runner_a)
        .await;
    f.app
        .keep_started_worker(seat_b, "launch".to_string(), runner_b)
        .await;
    tokio::task::yield_now().await;

    let at = tokio::time::Instant::now();
    f.app.stop_started_workers().await;
    assert!(ended_a.load(Ordering::SeqCst) && ended_b.load(Ordering::SeqCst));
    assert!(
        at.elapsed() < STOP_GRACE + std::time::Duration::from_secs(1),
        "both were waited for together: {:?}",
        at.elapsed()
    );

    // One that would take far longer is dropped once the grace and the
    // time to end it by force have passed.
    let (seat, runner, ended) = slow("ssh:synthetic-c", STOP_GRACE * 10);
    f.app
        .keep_started_worker(seat, "launch".to_string(), runner)
        .await;
    tokio::task::yield_now().await;
    let at = tokio::time::Instant::now();
    f.app.stop_started_worker("ssh:synthetic-c").await;
    assert!(!ended.load(Ordering::SeqCst));
    assert!(at.elapsed() > STOP_GRACE && at.elapsed() < STOP_GRACE * 2);
    assert!(f.app.transcode_queue().started.ids().is_empty());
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

/// The job's worker stays away past the limit, so its run is lost, and
/// then comes back.
async fn lose_run_to_absence(f: &Fixture, worker: &str) {
    let queue = f.app.transcode_queue();
    queue.set_worker_away_limit(Duration::ZERO);
    f.link.disconnect(worker);
    f.pass().await;
    f.link.connect(worker);
}

/// Runs lost to their worker's absence without new finished segments wait longer each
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
    lose_run_to_absence(&f, &worker).await;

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
    assert_eq!(
        slot.waiting_for,
        refusal::JobReason::WaitingAfterLostRun.into()
    );
    assert_eq!(slot.reason_facts, waiting.reason_facts);

    queue.set_lost_run_backoff_first(Duration::ZERO);
    for lost in 2..=LOST_RUN_LIMIT {
        f.pass().await;
        let running = f.job(&job.id).await;
        assert_eq!(running.state, TranscodeJobState::Running);
        assert_eq!(running.run, lost);
        lose_run_to_absence(&f, &worker).await;
    }
    let failed = f.job(&job.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::RunsKeptBeingLost.code())
    );
    let limit = LOST_RUN_LIMIT.to_string();
    assert_eq!(fact(&failed, refusal::LOST_RUNS_FACT), Some(limit.as_str()));
    assert_eq!(
        fact(&failed, refusal::PASS_END_FACT),
        Some(refusal::JobReason::WorkerAwayTooLong.code())
    );
    let ended = f
        .transcode_runs()
        .await
        .into_iter()
        .find(|run| Some(&run.id) == failed.job_run_id.as_ref())
        .expect("its run is stored");
    assert_eq!(
        ended.activity.outcome_reason.as_deref(),
        Some(refusal::JobReason::RunsKeptBeingLost.code())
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
    lose_run_to_absence(&f, &worker).await;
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
                    blake3: None,
                },
            )
            .await
            .expect("recorded")
    );
    lose_run_to_absence(&f, &worker).await;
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
        Some(
            refusal::JobReason::WaitingForWorkerReturn
                .code()
                .to_string()
        )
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
            .transcode_worker_status(&away, &Default::default(), &[(&job.id, Some(1))], false)
            .await
            .expect("answered"),
        [TranscodeRunAnswer::Drop {
            job_id: job.id.clone()
        }]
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
                    blake3: None,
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
        Some(
            refusal::JobReason::WaitingForWorkerReturn
                .code()
                .to_string()
        )
    );

    f.link.connect(&worker);
    let assignments = f
        .app
        .transcode_assignment_for_worker(&worker)
        .await
        .expect("read");
    assert_eq!(assignments.len(), 1);
    assert_eq!(assignments[0].job_id, job.id);
    let expected = assignments.into_iter().map(|a| (a.job_id, a.run)).collect();
    // A pass already pushed on this connection is outside the snapshot.
    assert!(
        f.app
            .transcode_worker_status(&worker, &Default::default(), &[], true)
            .await
            .expect("answered")
            .is_empty()
    );
    assert_eq!(
        f.app
            .transcode_worker_status(
                &worker,
                &expected,
                &[(&job.id, Some(1)), ("stale", Some(4))],
                false,
            )
            .await
            .expect("answered"),
        [
            TranscodeRunAnswer::Drop {
                job_id: "stale".to_owned()
            },
            TranscodeRunAnswer::Continue {
                title_build: false,
                job_id: job.id.clone(),
                run: 1
            },
        ]
    );
    match f
        .app
        .transcode_worker_status(&worker, &expected, &[], true)
        .await
        .expect("answered")
        .pop()
        .expect("one lost run")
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
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PassFailed.code())
    );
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
            pass_end: refusal::PassEndCode::Pass(
                scryer_transcode_link::messages::PassEnd::PassFfmpegFailed
            )
            .into(),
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
    let mut changed = f.app.subscribe_transcode_workers();
    changed.borrow_and_update();
    queue.note_failed_pass(&worker, "job-b");
    assert!(
        changed.has_changed().unwrap(),
        "the worker lists hear of it"
    );
    changed.borrow_and_update();
    queue.note_failed_pass(&worker, "job-b");
    assert!(
        !changed.has_changed().unwrap(),
        "a further failure changes nothing shown"
    );
    assert_eq!(
        reason(f.app.transcode_worker_views_for_dispatch().await.unwrap()),
        Some(crate::transcoding::workers::refusal::WorkerReason::ParkedAfterFailedPasses)
    );

    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);

    changed.borrow_and_update();
    f.app.transcode_worker_probed(&worker);
    assert!(changed.has_changed().unwrap(), "and of its return");
    assert_eq!(
        reason(f.app.transcode_worker_views_for_dispatch().await.unwrap()),
        None
    );
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);

    // The job's record names the worker, and still does once the job has
    // ended and the worker is renamed.
    f.app
        .cancel_transcode_job(&f.admin, &job.id)
        .await
        .expect("cancelled");
    f.app
        .rename_transcode_worker(&f.admin, &worker, "Renamed")
        .await
        .expect("renamed");
    let record = f
        .app
        .transcode_job_record(&f.admin, &job.id)
        .await
        .expect("record");
    let ran_on = record.tool.and_then(|tool| tool.worker).expect("a worker");
    assert_eq!((ran_on.id, ran_on.name), (worker, "Only".to_string()));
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
        end.guard = Some(TranscodePassGuard::Subtitle);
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
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(crate::transcoding::jobs::refusal::JobReason::PassRefused.code())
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

/// A share that hangs while a mapped source is proven holds its job for a
/// bounded time only; the job then reads over the link.
#[tokio::test(start_paused = true)]
async fn a_proof_that_never_ends_is_given_up_and_the_job_starts() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.map_storage(&worker, "/synthetic-library", "/mnt/synthetic")
        .await;
    f.queue(&f.media_file("file-hung").await, &profile).await;
    f.app
        .hold_transcode_proofs(Arc::new(crate::transcoding::jobs::ProofGate::default()));
    f.pass().await;
    let started = f.started();
    assert_eq!(started.len(), 1);
    assert!(started[0].mapped.is_none());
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
                crate::transcoding::storage_mappings::refusal::unavailable::MappedSourceReason::SourceUnreadable.code()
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
        guard: Some(TranscodePassGuard::Other("SYNTHETIC_GUARD".to_string())),
        ..pass_end(TranscodePassOutcome::Refused, "PASS_REFUSED")
    };
    f.app
        .transcode_pass_ended(&worker, &job.id, 1, end)
        .await
        .expect("answered");
    let failed = f.job(&job.id).await;
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::PassRefused.code())
    );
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
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::SourceChanged.code())
    );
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
            options: Default::default(),
            anime_facts: Default::default(),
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
                        blake3: None,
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
        (job.reason.as_ref().map(|reason| reason.code())
            == Some(refusal::JobReason::AssemblyUnavailable.code()))
        .then_some(job)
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
        assert_eq!(
            job.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::SourceMoved.code())
        );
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
        assert_eq!(
            ended.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::SourceMoved.code())
        );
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

/// Running, queued and joining jobs whose sources Scryer moved in one page
/// of events follow them in one write: the running pass is stopped and its
/// job queued again with its pieces, the joining job keeps joining, and the
/// queued job takes the new path.
#[tokio::test]
async fn jobs_whose_sources_scryer_moved_together_follow_in_one_write() {
    let mut w = source_watch().await;
    w.f.app.services.config.transcode_assembler =
        Arc::new(crate::transcoding::jobs::UnavailableTranscodeAssembler);
    let profile = w.f.profile("Other", TranscodeHardware::PreferGpu).await;
    let joining = w.f.queue(&w.f.media_file("file-d").await, &profile).await;
    let mut assembling = w.f.job(&joining.id).await;
    assembling.state = TranscodeJobState::Assembling;
    assembling.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    w.f.jobs
        .inner
        .update(&assembling, None)
        .await
        .expect("stored");
    w.f.jobs
        .inner
        .mark_clean_stops(std::slice::from_ref(&joining.id))
        .await
        .expect("marked");
    // A piece the running pass confirmed.
    let mut running = w.f.job(&w.running.id).await;
    running
        .ledger
        .pieces
        .push(crate::transcoding::jobs::TranscodePiece {
            run: 1,
            segment: Some(0),
            path: "/synthetic-scratch/r1-v0.mkv".to_string(),
            size: 15,
            crc: Some(7),
            item: None,
            blake3: None,
        });
    w.f.jobs.inner.update(&running, None).await.expect("stored");
    // A new process holds the queue, so the joining job is in it.
    w.f.app = restarted(&w.f);
    w.f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");

    let moves = [
        ("file-a", "/synthetic-library/file-a renamed.mkv"),
        ("file-c", "/synthetic-library/moved/file-c renamed.mkv"),
        ("file-d", "/synthetic-library/moved/file-d renamed.mkv"),
    ];
    let mut payloads = Vec::new();
    for (id, to) in moves {
        let file = stored_file(&w.f, id).await;
        move_stored_file(&w.f, id, to).await;
        payloads.push(crate::library_rename::media_file_renamed_payload(
            &synthetic_title(),
            &[
                crate::activity::NotificationMediaUpdate::deleted(file.file_path.clone()),
                crate::activity::NotificationMediaUpdate::created(to),
            ],
            Vec::new(),
        ));
    }
    let writes = w.f.jobs.writes();
    w.watch(payloads).await;
    assert_eq!(w.f.jobs.writes(), writes + 1, "one write moves them all");

    let job = w.f.job(&w.running.id).await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(job.source_path, moves[0].1);
    assert_eq!(job.worker_id, None);
    assert_eq!(job.reason, None);
    assert_eq!(job.failed_runs, 0);
    assert_eq!(job.ledger.pieces.len(), 1, "its confirmed piece is kept");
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
    assert_eq!(kept.source_path, moves[1].1);
    let joined = w.f.job(&joining.id).await;
    assert_eq!(joined.state, TranscodeJobState::Assembling);
    assert_eq!(joined.source_path, moves[2].1);
    let order = w.f.app.transcode_queue_order().await;
    for id in [&w.running.id, &w.kept.id, &joining.id] {
        assert!(order.contains(id), "{id} is still open");
    }
}

/// A job joining its pieces follows a move of its source even when no other
/// job is open, so it places from the new path.
#[tokio::test]
async fn a_joining_job_alone_follows_its_moved_source() {
    let mut w = source_watch().await;
    w.f.app.services.config.transcode_assembler =
        Arc::new(crate::transcoding::jobs::UnavailableTranscodeAssembler);
    let mut failed = w.f.job(&w.running.id).await;
    failed.state = TranscodeJobState::Failed;
    failed.worker_id = None;
    w.f.jobs.inner.update(&failed, None).await.expect("stored");
    let mut assembling = w.f.job(&w.kept.id).await;
    assembling.state = TranscodeJobState::Assembling;
    assembling.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    w.f.jobs
        .inner
        .update(&assembling, None)
        .await
        .expect("stored");
    w.f.jobs
        .inner
        .mark_clean_stops(std::slice::from_ref(&w.kept.id))
        .await
        .expect("marked");
    w.f.app = restarted(&w.f);
    w.f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    assert_eq!(
        w.f.job(&w.kept.id).await.state,
        TranscodeJobState::Assembling
    );

    let file = stored_file(&w.f, "file-c").await;
    let to = "/synthetic-library/moved/file-c renamed.mkv";
    move_stored_file(&w.f, "file-c", to).await;
    w.watch(vec![crate::library_rename::media_file_renamed_payload(
        &synthetic_title(),
        &[
            crate::activity::NotificationMediaUpdate::deleted(file.file_path.clone()),
            crate::activity::NotificationMediaUpdate::created(to),
        ],
        Vec::new(),
    )])
    .await;

    let joined = w.f.job(&w.kept.id).await;
    assert_eq!(joined.state, TranscodeJobState::Assembling);
    assert_eq!(joined.source_path, to);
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
        _progress: crate::transcoding::jobs::JoinProgress,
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
                    blake3: None,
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
        (job.reason.as_ref().map(|reason| reason.code())
            == Some(refusal::JobReason::WaitingForScratchSpace.code()))
        .then_some(job)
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
        blake3: None,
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
                        blake3: None,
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
            job.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::WaitingForScratchSpace.code())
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
        _progress: crate::transcoding::jobs::JoinProgress,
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

/// Stands in for the join: hands its progress to the test, then joins once
/// the gate is released.
#[derive(Default)]
struct ProgressAssembler {
    progress: StdMutex<Option<crate::transcoding::jobs::JoinProgress>>,
    gate: crate::transcoding::jobs::ProofGate,
}

#[async_trait::async_trait]
impl crate::transcoding::jobs::TranscodeAssembler for ProgressAssembler {
    fn available(&self) -> bool {
        true
    }

    async fn assemble(
        &self,
        _request: crate::transcoding::jobs::AssemblyRequest,
        progress: crate::transcoding::jobs::JoinProgress,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        *self.progress.lock().unwrap() = Some(progress);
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
async fn a_join_shows_on_its_run_how_far_it_is() {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    let assembler = Arc::new(ProgressAssembler::default());
    f.app.services.config.transcode_assembler = assembler.clone();
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    f.app
        .transcode_queue()
        .set_join_progress_every(std::time::Duration::from_millis(1));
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
                    crc: None,
                    item: None,
                    blake3: None,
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
    tokio::time::timeout(
        std::time::Duration::from_secs(60),
        assembler.gate.entered.acquire(),
    )
    .await
    .expect("the join began")
    .expect("gate open")
    .forget();
    let join = assembler
        .progress
        .lock()
        .unwrap()
        .clone()
        .expect("the join's progress");
    let shows = async |done: i64| {
        let shown = wait_for("the run to show the join's progress", || async {
            f.app
                .running_transcode_jobs(&f.admin, None)
                .await
                .expect("running")
                .into_iter()
                .find(|running| running.id == job.id)
                .and_then(|running| running.progress)
                .filter(|progress| progress.done == Some(done))
        })
        .await;
        assert_eq!(shown.total, Some(30), "both pieces' bytes");
        assert_eq!(shown.unit, Some(crate::JobProgressUnit::Bytes));
        assert_eq!(
            shown.phase.as_deref(),
            Some(crate::transcoding::jobs::TranscodePhase::Assembling.code())
        );
    };
    // The pieces and the read back of the joined file are half each.
    shows(0).await;
    join.joined(15);
    shows(7).await;
    join.joined(15);
    shows(15).await;
    join.checked(15);
    shows(22).await;
    join.checked(15);
    shows(29).await;
    join.finish();
    shows(30).await;
    assembler.gate.release.add_permits(1);
    wait_for("the join to end", || async {
        (f.job(&job.id).await.state != TranscodeJobState::Assembling).then_some(())
    })
    .await;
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
                        blake3: None,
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
        waiting.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::WaitingForScratchSpace.code())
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
        _progress: crate::transcoding::jobs::JoinProgress,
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
                    blake3: None,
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
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::JobReason::StateConflict.code())
    );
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
        short.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::WaitingForScratchSpace.code())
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
        waiting.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::WaitingForScratchSpace.code())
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
                blake3: None,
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
                blake3: None,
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
            crate::transcoding::jobs::TranscodeWorkerRefusal::HoldsAnother(None),
        )
        .await
        .expect("handled");
    f.pass().await;
    f.app
        .transcode_worker_status(&worker, &Default::default(), &[], true)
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
            crate::transcoding::jobs::TranscodeWorkerRefusal::HoldsAnother(Some("held".into())),
        )
        .await
        .expect("handled");
    assert!(
        f.app
            .transcode_worker_still_held(
                &worker,
                &[("held", Some(2)), ("drive-job", Some(1))],
                false
            )
            .await
    );
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(f.job(&job.id).await.worker_id, None);

    assert!(
        !f.app
            .transcode_worker_still_held(&worker, &[("drive-job", Some(1))], true)
            .await
    );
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

/// Scryer died while it ran part of a transcode itself: the next start
/// fails that job, starts nothing of it, keeps a worker's job running, and
/// gives the freed worker the next job in line. A second start changes
/// nothing more.
#[tokio::test]
async fn a_restart_fails_work_scryer_ran_itself_and_the_queue_goes_on() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    f.worker("Two", software_worker()).await;
    let local = f.queue(&f.media_file("file-a").await, &profile).await;
    let remote = f.queue(&f.media_file("file-b").await, &profile).await;
    let behind = f.queue(&f.media_file("file-c").await, &profile).await;
    f.pass().await;

    // The first job's worker had finished it and Scryer was joining its
    // pieces when the process died.
    let mut died = f.job(&local.id).await;
    assert_eq!(died.state, TranscodeJobState::Running);
    let freed_worker = died.worker_id.clone().expect("on a worker");
    let died_run = died.job_run_id.clone().expect("started");
    died.state = TranscodeJobState::Assembling;
    died.worker_id = None;
    died.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    deaths_spent(&mut died, refusal::InProcessPhase::Join);
    f.jobs.inner.update(&died, None).await.expect("stored");
    let kept = f.job(&remote.id).await;
    assert_eq!(kept.state, TranscodeJobState::Running);
    let kept_run = kept.job_run_id.clone().expect("started");

    let app = restarted(&f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");

    let failed = read_job(&app, &f, &local.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiedWithScryer.code())
    );
    assert_eq!(
        fact(&failed, refusal::PHASE_FACT),
        Some(refusal::InProcessPhase::Join.code())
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
        failed_again.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiedWithScryer.code())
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
    deaths_spent(&mut cut_off, refusal::InProcessPhase::Placement);
    f.jobs.inner.update(&cut_off, None).await.expect("stored");

    let app = restarted(&f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");

    let failed = f.job(&placing.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiedWithScryer.code())
    );
    assert_eq!(
        fact(&failed, refusal::PHASE_FACT),
        Some(refusal::InProcessPhase::Placement.code())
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

    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    for death in 1..=SCRYER_DEATHS_ALLOWED + 1 {
        // Joining its pieces when the process died.
        let mut died = f.job(&job.id).await;
        died.state = TranscodeJobState::Assembling;
        died.worker_id = None;
        died.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
        died.output_blake3 = None;
        f.jobs.inner.update(&died, None).await.expect("stored");

        let app = restarted(&f);
        app.transcode_dispatch_pass().await.expect("dispatch pass");
        let after = read_job(&app, &f, &job.id).await;
        assert_eq!(after.ledger.scryer_deaths(), death);
        if death <= SCRYER_DEATHS_ALLOWED {
            assert_ne!(after.state, TranscodeJobState::Failed, "{:?}", after.reason);
        } else {
            assert_eq!(after.state, TranscodeJobState::Failed);
            assert_eq!(
                after.reason.as_ref().map(|reason| reason.code()),
                Some(refusal::JobReason::DiedWithScryer.code())
            );
            assert_eq!(
                fact(&after, refusal::PHASE_FACT),
                Some(refusal::InProcessPhase::Join.code())
            );
            let deaths = death.to_string();
            assert_eq!(fact(&after, refusal::DEATHS_FACT), Some(deaths.as_str()));
        }
    }
}

/// A queue load that took the clean-stop marks and then failed keeps them:
/// the load that succeeds next, in the same process or in the one after a
/// clean shutdown, takes the cleanly stopped join up again with no death
/// counted and its pieces kept.
#[tokio::test]
async fn clean_stop_marks_survive_a_failed_queue_load() {
    for next in ["retry", "after_shutdown"] {
        let mut f = fixture();
        let scratch = tempfile::tempdir().expect("scratch");
        f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
        f.app.services.config.transcode_scratch_floor = 0;
        f.app.services.config.transcode_assembler =
            Arc::new(crate::transcoding::jobs::UnavailableTranscodeAssembler);
        let (job, pieces) = job_with_pieces(&f, scratch.path()).await;
        let mut stopped = f.job(&job.id).await;
        stopped.state = TranscodeJobState::Assembling;
        stopped.worker_id = None;
        stopped.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
        stopped.output_blake3 = None;
        f.jobs.inner.update(&stopped, None).await.expect("stored");
        f.jobs
            .inner
            .mark_clean_stops(std::slice::from_ref(&job.id))
            .await
            .expect("marked");

        let app = restarted(&f);
        f.job_runs
            .fail_list_active_job_runs
            .store(true, AtomicOrdering::SeqCst);
        assert!(app.transcode_dispatch_pass().await.is_err(), "{next}");
        f.job_runs
            .fail_list_active_job_runs
            .store(false, AtomicOrdering::SeqCst);
        let app = if next == "retry" {
            app
        } else {
            app.stop_transcoding_for_shutdown().await;
            restarted(&f)
        };
        app.transcode_dispatch_pass()
            .await
            .expect("the next load succeeds");

        let after = read_job(&app, &f, &job.id).await;
        assert_eq!(after.state, TranscodeJobState::Assembling, "{next}");
        assert_eq!(after.ledger.scryer_deaths(), 0, "{next}: no death counted");
        assert_eq!(after.ledger.pieces.len(), pieces.len(), "{next}");
        for piece in &pieces {
            assert!(piece.exists(), "{next}: the pieces are kept");
        }
    }
}

/// A death a failed queue load already counted and wrote is not counted
/// again by the load that succeeds next.
#[tokio::test]
async fn a_failed_queue_load_does_not_count_a_death_twice() {
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.worker("One", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    // Joining its pieces when the process died.
    let mut died = f.job(&job.id).await;
    died.state = TranscodeJobState::Assembling;
    died.worker_id = None;
    died.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    died.output_blake3 = None;
    f.jobs.inner.update(&died, None).await.expect("stored");

    let app = restarted(&f);
    f.job_runs
        .fail_list_active_job_runs
        .store(true, AtomicOrdering::SeqCst);
    assert!(app.transcode_dispatch_pass().await.is_err());
    assert_eq!(f.job(&job.id).await.ledger.scryer_deaths(), 1);
    f.job_runs
        .fail_list_active_job_runs
        .store(false, AtomicOrdering::SeqCst);
    app.transcode_dispatch_pass()
        .await
        .expect("the retry loads");

    let after = read_job(&app, &f, &job.id).await;
    assert_eq!(after.ledger.scryer_deaths(), 1);
    assert_ne!(after.state, TranscodeJobState::Failed, "{:?}", after.reason);
}

/// The job was checking whether its cut-off placement landed, with its
/// allowance of Scryer deaths there spent: the next start fails it.
fn checking_placement(job: &mut TranscodeJob) {
    job.state = TranscodeJobState::Assembling;
    job.worker_id = None;
    job.output_path = Some("/synthetic-scratch/joined.mkv".to_string());
    job.output_size = Some(1024);
    job.output_blake3 = Some(blake3::hash(b"synthetic joined").to_hex().to_string());
    job.placement_settle = true;
    deaths_spent(job, refusal::InProcessPhase::Placement);
}

/// Spend the job's allowance of Scryer deaths under `phase`: the next one
/// fails it.
fn deaths_spent(job: &mut TranscodeJob, phase: refusal::InProcessPhase) {
    job.ledger.scryer_deaths = vec![crate::transcoding::jobs::TranscodePhaseDeaths {
        phase: phase.into(),
        count: crate::transcoding::jobs::SCRYER_DEATHS_ALLOWED,
    }];
}

async fn read_job(app: &AppUseCase, f: &Fixture, id: &str) -> TranscodeJob {
    app.transcode_job(&f.admin, id).await.expect("job read")
}

/// Wait until the scratch removals already queued have run. A change queues
/// its removals under the queue lock and stores the job; they run after, with
/// the lock released, so a stored state does not mean its files are gone yet.
async fn scratch_tidied(app: &AppUseCase) {
    within_deadline(
        "the queued scratch removals",
        app.transcode_queue().scratch_tidied(),
    )
    .await;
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
        options: Default::default(),
        anime_facts: Default::default(),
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
        vec![evidence::ContentEvidence::AnimeExternalId.into()]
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
        _progress: crate::transcoding::jobs::JoinProgress,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        use std::io::Write;
        self.calls.fetch_add(1, AtomicOrdering::SeqCst);
        let mut file = std::fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&request.output)
            .map_err(|error| crate::transcoding::jobs::AssemblyFailure {
                code: Some(refusal::JoinReason::OutputUnwritable.into()),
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
        _progress: crate::transcoding::jobs::JoinProgress,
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
            ended.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::OutputTrackMismatch.code())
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
                    blake3: None,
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
    scratch_tidied(&app).await;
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
        refused
            .validation_reason()
            .and_then(crate::SettingsReason::parse),
        Some(crate::SettingsReason::FacetDisabled)
    );
    assert_eq!(f.jobs.writes(), writes, "nothing is written");

    // Another facet's file is queued as before, with its facet kept.
    let movie = faceted_file(&f, "synthetic-movie", MediaFacet::Movie).await;
    let job = f.queue(&movie, &profile).await;
    assert_eq!(job.facet, Some(MediaFacet::Movie));
}

/// A comparison of a file of a facet turned off for the instance is refused
/// with the facet's reason before any machine is held.
#[tokio::test]
async fn a_comparison_of_a_file_of_a_facet_turned_off_is_refused() {
    let f = fixture();
    let file = faceted_file(&f, "synthetic-anime", MediaFacet::Anime).await;
    super::facet_disabled_jobs::set_disabled_facets(&f.app, &[MediaFacet::Anime]).await;

    let refused = f
        .app
        .start_transcode_comparison(
            &f.admin,
            crate::transcoding::compare::ComparisonRequest {
                media_file_id: file,
                profile: TranscodeProfileDraft {
                    name: "Synthetic".to_string(),
                    kind: crate::transcode_profiles::TranscodeProfileKind::Encode,
                    level: Some(crate::transcode_profiles::TranscodeLevel::Intermediate),
                    video: Some(simple_video()),
                    audio: Some(simple_audio()),
                    expert: None,
                },
                start_seconds: 0.0,
                machine: crate::transcode_profiles::arguments_test::TestMachine::ScryerFfmpeg,
            },
        )
        .await
        .expect_err("refused");
    assert_eq!(
        refused.validation_reason(),
        Some(crate::SettingsReason::FacetDisabled.code())
    );
    assert!(
        f.app
            .transcode_comparison(&f.admin)
            .await
            .expect("read")
            .is_none(),
        "no comparison was started"
    );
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
            refusal::FacetReason::Disabled.into()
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
            Some(crate::transcoding::jobs::refusal::JobReason::NothingToChange.code())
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
            ended.reason.as_ref().map(|reason| reason.code()),
            Some(crate::SettingsReason::FacetDisabled.code())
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
        cancelled.reason.as_ref().map(|reason| reason.code()),
        Some(crate::SettingsReason::FacetDisabled.code())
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
    /// The bytes each append is measured against.
    totals: StdMutex<Vec<u64>>,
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
        _progress: crate::transcoding::jobs::JoinProgress,
    ) -> Result<crate::transcoding::jobs::AssembledFile, crate::transcoding::jobs::AssemblyFailure>
    {
        panic!("a disc's copy never joins segments");
    }

    async fn append_disc(
        &self,
        request: crate::transcoding::jobs::DiscAppendRequest,
        progress: crate::transcoding::jobs::JoinProgress,
    ) -> Result<crate::transcoding::jobs::DiscAppended, crate::transcoding::jobs::DiscAppendFailure>
    {
        use crate::transcoding::jobs::{AssembledFile, DiscAppendFailure, DiscAppended};
        self.totals.lock().unwrap().push(progress.total());
        self.requests.lock().unwrap().push(request.clone());
        let mut title = std::fs::read(&request.output).unwrap_or_default();
        if request.title_pieces.is_empty() {
            title.push(request.item as u8);
        } else {
            // A DVD title's pieces, all at once.
            title = (0..request.title_pieces.len() as u8).collect();
        }
        std::fs::write(&request.output, &title).expect("title written");
        if let Some((fault, track)) = *self.fail.lock().unwrap() {
            return Err(DiscAppendFailure {
                fault,
                code: Some(refusal::StoredJoinReason::parse("TRANSCODE_JOIN_SYNTHETIC")),
                track,
                detail: "synthetic".to_string(),
            });
        }
        let next = request.item + 1;
        if request.title_pieces.is_empty() && next < request.disc.items.len() {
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
            continued: Vec::new(),
            in_45k: 45_000,
            out_45k: 90_000,
            connection: 1,
            tracks: vec![
                RemuxTrack::Copy { stream_id: 0x1011 },
                RemuxTrack::Copy { stream_id: 0x1100 },
            ],
            carried: None,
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
        dvd: None,
        delivered: false,
        worker_copy: None,
        worker_title: None,
    }
}

/// A copied title is named a remux of its disc; an encoded one is named after
/// the encoder's file, so the parser reads what the file is.
#[test]
fn an_encoded_disc_title_is_named_after_its_file_and_not_a_remux() {
    use crate::import_workflow::disc_import::optical_release_name;
    use crate::release_parser::{AudioCodec, ReleaseSource, VideoCodec};
    use crate::transcoding::jobs::disc::DiscStage;
    use scryer_domain::OpticalDiscType;

    let dir = tempfile::tempdir().expect("disc folder");
    let mut disc = synthetic_disc(dir.path(), 1);
    let mut title = synthetic_title();
    title.name = "Synthetic Film".to_string();
    title.year = Some(2014);
    let labels = |resolution: &str, video, audio: &str| crate::contracts::MediaAnalysisLabels {
        resolution: Some(resolution.to_string()),
        video_codec: Some(video),
        audio_codec: Some(audio.to_string()),
        audio_channels: None,
    };
    let encoded = labels("1080p", VideoCodec::Av1, "Opus");

    let name = optical_release_name(
        &title,
        Some(OpticalDiscType::Uhd),
        Some(&disc),
        Some(&encoded),
    );
    assert_eq!(name, "Synthetic.Film.2014.2160p.UHD.BluRay.REMUX.HEVC.DD");
    assert!(crate::parse_release_metadata(&name).is_remux);

    disc.stage = DiscStage::Encode;
    for (disc_type, file, name, source, video, audio) in [
        (
            OpticalDiscType::Uhd,
            &encoded,
            "Synthetic.Film.2014.1080p.UHD.BluRay.AV1.Opus",
            ReleaseSource::BluRay,
            VideoCodec::Av1,
            AudioCodec::Opus,
        ),
        (
            OpticalDiscType::BluRay,
            &labels("1080p", VideoCodec::H265, "AAC"),
            "Synthetic.Film.2014.1080p.BluRay.H.265.AAC",
            ReleaseSource::BluRay,
            VideoCodec::H265,
            AudioCodec::Aac,
        ),
        (
            OpticalDiscType::Dvd,
            &labels("480p", VideoCodec::H264, "AAC"),
            "Synthetic.Film.2014.480p.DVD.H.264.AAC",
            ReleaseSource::Dvd,
            VideoCodec::H264,
            AudioCodec::Aac,
        ),
    ] {
        let named = optical_release_name(&title, Some(disc_type), Some(&disc), Some(file));
        assert_eq!(named, name);
        let parsed = crate::parse_release_metadata(&named);
        assert!(!parsed.is_remux, "{named}");
        assert_eq!(parsed.quality, file.resolution, "{named}");
        assert_eq!(parsed.source, Some(source), "{named}");
        assert_eq!(parsed.video_codec, Some(video), "{named}");
        assert_eq!(parsed.audio, Some(audio), "{named}");
    }

    // A file that could not be measured claims nothing it may not be.
    assert_eq!(
        optical_release_name(&title, Some(OpticalDiscType::Dvd), Some(&disc), None),
        "Synthetic.Film.2014.DVD"
    );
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
    let profile = f.stored_profile(&profile).await;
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
                sole_copy: true,
                delivered: None,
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
        self.copy_item_carrying(app, item, None).await
    }

    /// [`Self::copy_item`] whose pass reports the streams it carried.
    async fn copy_item_carrying(
        &self,
        app: &AppUseCase,
        item: usize,
        carried: Option<Vec<u32>>,
    ) -> std::path::PathBuf {
        app.transcode_dispatch_pass().await.expect("dispatch pass");
        let job = self.f.job(&self.job.id).await;
        assert_eq!(job.state, TranscodeJobState::Running, "item {item} runs");
        let start = self.f.started().pop().expect("started");
        let disc = job.disc.as_ref().expect("disc");
        assert_eq!(
            start.source,
            crate::transcoding::jobs::TranscodeSource::Extents(disc.extents(&disc.items[item])),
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
                    blake3: None,
                },
            )
            .await
            .expect("recorded")
        );
        app.transcode_pass_ended(
            &self.worker,
            &job.id,
            job.run,
            TranscodePassEnd {
                carried,
                ..pass_end(TranscodePassOutcome::Done, "PASS_DONE")
            },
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
        scratch_tidied(&d.f.app).await;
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
    scratch_tidied(&d.f.app).await;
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
        *d.assembler.totals.lock().unwrap(),
        [15, 15, 15],
        "each append is measured against its piece"
    );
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

/// `disc` as a DVD title of MPEG-2 video, its AC-3 audio and a French
/// subpicture track.
fn as_dvd(
    mut disc: crate::transcoding::jobs::disc::DiscRemux,
) -> crate::transcoding::jobs::disc::DiscRemux {
    use crate::transcoding::jobs::disc::{
        DiscTrack, DiscTrackKind, DvdPicture, DvdVideoCodec, RemuxTrack,
    };
    disc.dvd = Some(DvdPicture {
        video: DvdVideoCodec::Mpeg2,
        width: 720,
        height: 480,
        palette: vec![0; 16],
    });
    disc.tracks[0].pid = 0x1e0;
    disc.tracks[0].codec_id = "V_MPEG2".to_string();
    disc.tracks[1].pid = 0x80;
    disc.tracks.push(DiscTrack {
        kind: DiscTrackKind::Subtitle,
        pid: 0x20,
        coding_type: 0,
        codec_id: "S_VOBSUB".to_string(),
        language: Some("fra".to_string()),
    });
    for item in &mut disc.items {
        item.tracks = vec![
            RemuxTrack::Copy { stream_id: 0x1e0 },
            RemuxTrack::Copy { stream_id: 0x80 },
            RemuxTrack::Copy { stream_id: 0x20 },
        ];
    }
    disc
}

/// A file of the operator's own beside a DVD job's pieces in its scratch
/// folder, which no cleanup of the job may touch.
fn neighbour_beside(d: &DiscFixture) -> std::path::PathBuf {
    let dir = d.scratch.path().join(&d.job.id);
    std::fs::create_dir_all(&dir).expect("job scratch");
    let neighbour = dir.join("r1-side.mkv.keep");
    std::fs::write(&neighbour, b"not the job's").expect("neighbour");
    neighbour
}

#[tokio::test]
async fn a_dvd_title_keeps_each_items_piece_and_appends_them_together() {
    let mut d = disc_fixture_with(3, true, as_dvd).await;
    d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    let neighbour = neighbour_beside(&d);
    let mut pieces = Vec::new();
    // The second item's video objects carry no subpictures.
    let carried = [
        vec![0x1e0, 0x80, 0x20],
        vec![0x1e0, 0x80, 0xbd],
        vec![0x1e0, 0x80, 0x20],
    ];
    for (item, carried) in carried.iter().enumerate().take(2) {
        pieces.push(
            d.copy_item_carrying(&d.f.app, item, Some(carried.clone()))
                .await,
        );
        let job = wait_for("the piece to be kept", || async {
            let job = d.f.job(&d.job.id).await;
            (job.state == TranscodeJobState::Queued).then_some(job)
        })
        .await;
        scratch_tidied(&d.f.app).await;
        let disc = job.disc.as_ref().expect("disc");
        assert_eq!(disc.copied_items(), item + 1);
        assert_eq!(
            disc.appended, 0,
            "nothing is appended before every item is in"
        );
        assert_eq!(job.ledger.pieces.len(), item + 1, "every piece is kept");
        assert!(pieces.iter().all(|piece| piece.exists()));
    }
    let job = d.f.job(&d.job.id).await;
    let disc = job.disc.as_ref().expect("disc");
    assert_eq!(disc.items[0].carried, Some(vec![0x1e0, 0x80, 0x20]));
    assert_eq!(
        disc.items[1].carried,
        Some(vec![0x1e0, 0x80]),
        "only planned streams, by id"
    );
    assert!(d.assembler.requests.lock().unwrap().is_empty());
    pieces.push(d.copy_item(&d.f.app, 2).await);
    wait_for("the title to be copied", || async {
        let job = d.f.job(&d.job.id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == crate::transcoding::jobs::disc::DiscStage::Encode)
            .then_some(job)
    })
    .await;
    scratch_tidied(&d.f.app).await;
    let requests = d.assembler.requests.lock().unwrap().clone();
    assert_eq!(requests.len(), 1, "the pieces are appended together");
    assert_eq!(requests[0].title_pieces, pieces);
    assert!(
        pieces.iter().all(|piece| !piece.exists()),
        "the pieces are removed once the title is copied"
    );
    assert_eq!(
        std::fs::read(&neighbour).expect("neighbour"),
        b"not the job's"
    );
}

#[tokio::test]
async fn a_dvd_title_resumed_after_a_restart_keeps_the_pieces_it_copied() {
    let d = disc_fixture_with(3, true, as_dvd).await;
    let first = d.copy_item(&d.f.app, 0).await;
    wait_for("the piece to be kept", || async {
        let job = d.f.job(&d.job.id).await;
        (job.state == TranscodeJobState::Queued).then_some(job)
    })
    .await;
    scratch_tidied(&d.f.app).await;
    let app = restarted(&d.f);
    let second = d.copy_item(&app, 1).await;
    let job = wait_for("the second piece to be kept", || async {
        let job = d.f.job(&d.job.id).await;
        (job.state == TranscodeJobState::Queued).then_some(job)
    })
    .await;
    scratch_tidied(&app).await;
    assert!(
        first.exists() && second.exists(),
        "the first item is not copied again"
    );
    let items: Vec<Option<u32>> = job.ledger.pieces.iter().map(|piece| piece.item).collect();
    assert_eq!(items, vec![Some(0), Some(1)]);
    assert_eq!(job.disc.as_ref().map(|disc| disc.copied_items()), Some(2));
}

#[tokio::test]
async fn a_dvd_item_without_video_ends_the_job_and_removes_only_its_pieces() {
    let d = disc_fixture_with(2, true, as_dvd).await;
    let neighbour = neighbour_beside(&d);
    let first = d.copy_item(&d.f.app, 0).await;
    wait_for("the piece to be kept", || async {
        let job = d.f.job(&d.job.id).await;
        (job.state == TranscodeJobState::Queued).then_some(job)
    })
    .await;
    let second = d.copy_item_carrying(&d.f.app, 1, Some(vec![0x80])).await;
    let job = d.ended().await;
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscVideoNotCarried.code())
    );
    assert!(
        job.reason_facts
            .contains(&RefusalFact::new(refusal::DISC_ITEM_FACT, "1"))
    );
    scratch_tidied(&d.f.app).await;
    assert!(!first.exists() && !second.exists());
    assert_eq!(
        std::fs::read(&neighbour).expect("neighbour"),
        b"not the job's"
    );
    assert!(d.assembler.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_dvd_title_whose_items_carry_none_of_its_audio_fails_before_it_is_written() {
    let d = disc_fixture_with(2, true, as_dvd).await;
    let neighbour = neighbour_beside(&d);
    let mut pieces = Vec::new();
    for item in 0..2 {
        pieces.push(
            d.copy_item_carrying(&d.f.app, item, Some(vec![0x1e0, 0x20]))
                .await,
        );
        if item == 0 {
            wait_for("the piece to be kept", || async {
                let job = d.f.job(&d.job.id).await;
                (job.state == TranscodeJobState::Queued).then_some(job)
            })
            .await;
        }
    }
    let job = d.ended().await;
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscAudioNotCarried.code())
    );
    scratch_tidied(&d.f.app).await;
    assert!(pieces.iter().all(|piece| !piece.exists()));
    assert!(!d.scratch.path().join(&d.job.id).join("title.mkv").exists());
    assert_eq!(
        std::fs::read(&neighbour).expect("neighbour"),
        b"not the job's"
    );
    assert!(d.assembler.requests.lock().unwrap().is_empty());
}

#[tokio::test]
async fn a_dvd_title_waits_to_start_until_scratch_holds_its_pieces_and_its_file() {
    let d = disc_fixture_with(2, true, as_dvd).await;
    // Two items of 768 bytes: the pieces and the title's file need 3072.
    let queue = d.f.app.transcode_queue();
    queue.set_scratch_recheck_every(SCRATCH_RECHECK_NEVER);
    queue.set_scratch_free(3071);
    d.f.pass().await;
    let job = d.f.job(&d.job.id).await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::WaitingForScratchSpace.code())
    );
    assert_eq!(
        fact(&job, refusal::REQUIRED_BYTES_FACT),
        Some("3072"),
        "both items' pieces and the title's file"
    );
    assert!(d.f.started().is_empty(), "no copy starts");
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

/// An analysis without the picture scan: an H.264 film whose sequence
/// header allows fields, read as interlaced from that alone.
fn old_shaped_h264() -> AnalysisDetails {
    let mut source = analysed_source();
    source.streams[0].codec = Some("h264".into());
    source.streams[0].metadata.bit_depth = Some(8);
    source.streams[0].metadata.field_order = Some("interlaced".into());
    source
}

/// A stored analysis without the picture scan is read again once when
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
                Some(refusal::JobReason::SourceScanUnknown.code())
            );
            assert_eq!(stored.streams[0].metadata.picture_scan, None);
        }
    }
}

/// A rule's batch queues a file whose stored analysis lacks the picture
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
            assert_eq!(
                after.reason.as_ref().map(|reason| reason.code()),
                Some(refusal::JobReason::SourceScanUnknown.code())
            );
        }
    }
}

use crate::transcoding::jobs::refusal::PlanWait;

/// What an [`AtmosAnalyzer`] says of a file.
#[derive(Clone)]
#[expect(
    clippy::large_enum_variant,
    reason = "a test double; boxing the details would only add noise to every case"
)]
enum SourceAnswer {
    Reads(AnalysisDetails),
    /// The file cannot be read just now.
    Unreadable(crate::MediaSourceUnreadableCause),
    /// The file was read and is no media.
    Invalid,
    /// The analyzer itself fails.
    Fails,
    /// The read never ends.
    Hangs,
    /// The read ends, with the answer, once the test lets it.
    After(Arc<tokio::sync::Semaphore>, Box<SourceAnswer>),
}

/// Reads every file as `source_with_atmos()` until a test says otherwise,
/// and counts the reads.
struct AtmosAnalyzer {
    answer: std::sync::Mutex<SourceAnswer>,
    /// The answers for single files, by file name.
    of: std::sync::Mutex<HashMap<String, SourceAnswer>>,
    read: std::sync::Mutex<Vec<String>>,
    calls: AtomicUsize,
    /// Told of each read that begins.
    began: tokio::sync::Notify,
}

impl AtmosAnalyzer {
    fn install(f: &mut Fixture) -> Arc<Self> {
        let analyzer = Arc::new(Self {
            answer: std::sync::Mutex::new(SourceAnswer::Reads(source_with_atmos())),
            of: std::sync::Mutex::default(),
            read: std::sync::Mutex::default(),
            calls: AtomicUsize::new(0),
            began: tokio::sync::Notify::new(),
        });
        f.app.services.library.media_analyzer = analyzer.clone();
        analyzer
    }

    fn answers(&self, answer: SourceAnswer) {
        *self.answer.lock().unwrap() = answer;
    }

    fn answers_for(&self, id: &str, answer: SourceAnswer) {
        self.of.lock().unwrap().insert(format!("{id}.mkv"), answer);
    }

    /// How often the file `id` was read.
    fn reads_of(&self, id: &str) -> usize {
        let name = format!("{id}.mkv");
        self.read
            .lock()
            .unwrap()
            .iter()
            .filter(|read| **read == name)
            .count()
    }

    fn calls(&self) -> usize {
        self.calls.load(AtomicOrdering::SeqCst)
    }
}

#[async_trait::async_trait]
impl MediaAnalyzer for AtmosAnalyzer {
    async fn analyze_file(&self, path: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
        self.calls.fetch_add(1, AtomicOrdering::SeqCst);
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let answer = self.of.lock().unwrap().get(&name).cloned();
        let mut answer = answer.unwrap_or_else(|| self.answer.lock().unwrap().clone());
        self.read.lock().unwrap().push(name);
        self.began.notify_one();
        while let SourceAnswer::After(gate, then) = answer {
            gate.acquire().await.unwrap().forget();
            answer = *then;
        }
        match answer {
            SourceAnswer::Reads(details) => {
                Ok(MediaAnalysisOutcome::Valid(Box::new(MediaFileAnalysis {
                    details,
                    ..Default::default()
                })))
            }
            SourceAnswer::Unreadable(cause) => Ok(MediaAnalysisOutcome::Unreadable(
                crate::MediaSourceUnreadable {
                    cause,
                    message: "synthetic read failure".into(),
                },
            )),
            SourceAnswer::Invalid => Ok(MediaAnalysisOutcome::Invalid("no media".into())),
            SourceAnswer::Fails => Err(AppError::Repository("synthetic failure".into())),
            SourceAnswer::Hangs => std::future::pending().await,
            SourceAnswer::After(..) => unreachable!("waited for above"),
        }
    }
}

/// `analysed_source()` with E-AC-3 Atmos audio, as a current analysis types
/// it.
fn source_with_atmos() -> AnalysisDetails {
    let mut source = analysed_source();
    source.streams[1].codec = Some("eac3".into());
    source.streams[1].channels = Some(6);
    source.streams[1].metadata.object_audio = Some(scryer_media_types::ObjectAudio::DolbyAtmos);
    source
}

/// The same file as an older revision analysed it: its E-AC-3 track, and no
/// word of the objects it carries.
fn outdated_source_with_atmos() -> AnalysisDetails {
    let mut source = source_with_atmos();
    source.revision = scryer_media_types::ANALYSIS_REVISION - 1;
    source.streams[1].metadata.object_audio = None;
    source
}

/// The share under `root` is back: it lists an entry.
fn mount(root: &Scratch) {
    std::fs::write(root.0.join("synthetic-entry"), b"synthetic").unwrap();
}

/// A source that is not at its path.
const MISSING: SourceAnswer = SourceAnswer::Unreadable(crate::MediaSourceUnreadableCause::Missing);

fn assert_copies_atmos(plan: &crate::transcoding::jobs::plan::TranscodePlan) {
    use crate::transcoding::jobs::notice::{self, PlanNotice};
    use crate::transcoding::jobs::plan::PlannedTrack;
    std::assert_matches!(
        plan.tracks.as_slice(),
        [PlannedTrack::Copy {
            stream: 1,
            subtitle: None,
            ..
        }]
    );
    assert_eq!(
        plan.notices
            .iter()
            .filter(|found| found.code.known() == Some(notice::PlanNoticeCode::ObjectAudioCopied))
            .cloned()
            .collect::<Vec<_>>(),
        vec![
            PlanNotice::new(notice::PlanNoticeCode::ObjectAudioCopied)
                .with(notice::STREAM_FACT, "1")
                .with(notice::OBJECT_AUDIO_FACT, "dolby_atmos")
        ]
    );
    assert_eq!(
        plan.analysis_revision,
        scryer_media_types::ANALYSIS_REVISION
    );
}

impl Fixture {
    async fn set_analysis(&self, id: &str, details: AnalysisDetails) {
        let mut store = self.files.store.lock().await;
        let file = store.iter_mut().find(|file| file.id == id).expect("file");
        file.analysis_details = details;
    }

    /// Queues every stored file for a rule with the profile `profile_id`.
    async fn queue_all_for_rule(&self, profile_id: &str) -> Vec<TranscodeJob> {
        assert_eq!(self.rule_refusals(profile_id).await, []);
        self.jobs.list_open(100).await.expect("jobs")
    }

    /// Queues every stored file for a rule; the files refused, and why.
    async fn rule_refusals(&self, profile_id: &str) -> Vec<(String, &'static str)> {
        let profile = self
            .app
            .services
            .config
            .transcode_profiles
            .get(profile_id)
            .await
            .expect("profile read")
            .expect("profile");
        let files: Vec<TitleMediaFile> = self.files.store.lock().await.clone();
        self.app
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
            .expect("queued")
            .refused
            .into_iter()
            .map(|(file, reason)| (file, reason.code()))
            .collect()
    }

    /// Queues for a rule the stored files without an open job; the one job
    /// that adds.
    async fn queue_all_for_rule_but_open(&self, profile_id: &str) -> String {
        let before = self.app.transcode_queue_order().await;
        self.rule_refusals(profile_id).await;
        let mut added = self.app.transcode_queue_order().await;
        added.retain(|id| !before.contains(id));
        assert_eq!(added.len(), 1);
        added.remove(0)
    }

    /// Puts every file of [`Self::media_file`] in a library whose root is
    /// not there, as when its share is away.
    fn library_root_away(&mut self) {
        self.libraries_at(&["/synthetic-library"]);
    }

    /// One library at each of `roots`.
    fn libraries_at(&mut self, roots: &[&str]) -> Arc<MockLibraryRepo> {
        let libraries = roots
            .iter()
            .enumerate()
            .map(|(index, root)| {
                let mut library =
                    custom_movie_library(&format!("synthetic-{index}"), &format!("Lib {index}"));
                library.roots[0].path = root.to_string();
                library
            })
            .collect();
        let libraries = Arc::new(MockLibraryRepo::with_libraries(libraries));
        self.app.services.catalog.libraries = libraries.clone();
        libraries
    }

    /// Files of an outdated analysis in a library at `root`, a folder of the
    /// test's own: empty, as a share that is not mounted leaves it, until
    /// [`mount`].
    async fn files_in(&mut self, root: &Scratch, ids: &[&str]) -> Arc<MockLibraryRepo> {
        let libraries = self.libraries_at(&[root.0.to_str().unwrap()]);
        for id in ids {
            self.media_file(id).await;
            let path = root.0.join(format!("{id}.mkv"));
            move_stored_file(self, id, path.to_str().unwrap()).await;
            self.set_analysis(id, outdated_source_with_atmos()).await;
        }
        libraries
    }

    /// The queue as a restart leaves it, with `change` made to the stored
    /// job before.
    async fn restart_with(&mut self, id: &str, change: impl FnOnce(&mut TranscodeJob)) {
        let mut job = self.job(id).await;
        change(&mut job);
        self.jobs.inner.update(&job, None).await.expect("stored");
        self.app.services.config.transcode_queue = Arc::default();
    }

    async fn compare(&self, file: &str, profile_id: &str) -> AppError {
        let profile = self
            .app
            .services
            .config
            .transcode_profiles
            .get(profile_id)
            .await
            .expect("profile read")
            .expect("profile");
        self.app
            .start_transcode_comparison(
                &self.admin,
                crate::transcoding::compare::ComparisonRequest {
                    media_file_id: file.to_string(),
                    profile: TranscodeProfileDraft {
                        name: String::new(),
                        kind: profile.kind,
                        level: profile.level,
                        video: profile.video,
                        audio: profile.audio,
                        expert: None,
                    },
                    start_seconds: 0.0,
                    machine: crate::transcode_profiles::arguments_test::TestMachine::RemoteWorker(
                        "synthetic-absent-worker".to_string(),
                    ),
                },
            )
            .await
            .expect_err("no such worker")
    }
}

/// One file analysed by an older revision is analysed again when it is
/// queued, and planned whole from what that reads.
#[tokio::test]
async fn an_outdated_analysis_is_renewed_before_one_file_is_planned() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;

    let job = f.queue(&file, &profile).await;
    assert_copies_atmos(&job.plan);
    assert_eq!(analyzer.calls(), 1);
    assert_eq!(
        f.files.store.lock().await[0].analysis_details,
        source_with_atmos(),
        "the new analysis is stored"
    );
}

#[tokio::test]
async fn a_current_analysis_is_planned_from_without_a_read() {
    use crate::transcode_profiles::arguments_test::refusal::ArgumentsTestReason;

    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("queued-alone").await;
    f.set_analysis(&file, source_with_atmos()).await;
    assert_eq!(
        f.compare(&file, &profile).await.validation_reason(),
        Some(ArgumentsTestReason::MachineNotFound.code())
    );
    assert_copies_atmos(&f.queue(&file, &profile).await.plan);
    assert_eq!(analyzer.calls(), 0);

    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("queued-by-rule").await;
    f.set_analysis(&file, source_with_atmos()).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;
    f.pass().await;
    let job = f.job(&jobs[0].id).await;
    assert_eq!(job.state, TranscodeJobState::Running);
    assert_copies_atmos(&job.plan);
    assert_eq!(analyzer.calls(), 0);
}

/// A batch of files analysed by an older revision, one of them never
/// analysed at all, is queued without a read. Each is read once, when a
/// worker is there to start its job, and planned whole from that.
#[tokio::test]
async fn a_rule_batch_renews_each_outdated_analysis_as_its_job_starts() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    for id in ["film-a", "film-b", "never-analysed"] {
        f.media_file(id).await;
        f.set_analysis(id, outdated_source_with_atmos()).await;
    }
    f.set_analysis("never-analysed", AnalysisDetails::default())
        .await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.pass().await;
    assert_eq!(analyzer.calls(), 0, "nothing is read at queue time");

    f.worker("First", software_worker()).await;
    f.pass().await;
    assert_eq!(analyzer.calls(), 1, "only the job that starts is read");

    f.worker("Second", software_worker()).await;
    f.worker("Third", software_worker()).await;
    f.pass().await;
    assert_eq!(analyzer.calls(), 3, "each file is read once");
    for job in &jobs {
        let job = f.job(&job.id).await;
        assert_eq!(job.state, TranscodeJobState::Running);
        assert_copies_atmos(&job.plan);
        assert!(job.plan.video.is_some());
    }
    f.pass().await;
    assert_eq!(analyzer.calls(), 3);
}

/// The library refresh got to the file while its job waited: the job is
/// planned from the analysis that stored, and nothing is read.
#[tokio::test]
async fn a_waiting_job_takes_the_analysis_the_library_refresh_stored() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.set_analysis(&file, source_with_atmos()).await;

    f.worker("Only", software_worker()).await;
    f.pass().await;
    let job = f.job(&jobs[0].id).await;
    assert_eq!(job.state, TranscodeJobState::Running);
    assert_copies_atmos(&job.plan);
    assert_eq!(analyzer.calls(), 0);
}

/// A source that cannot be read just now keeps its job: it is tried again
/// after each wait, and starts once the source reads.
#[tokio::test]
async fn a_job_whose_source_cannot_be_read_waits_and_starts_when_it_can() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Unreadable(
        crate::MediaSourceUnreadableCause::Unreachable,
    ));
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;

    for attempts in 1..=2usize {
        f.pass().await;
        f.pass().await;
        assert_eq!(analyzer.calls(), attempts, "read once a wait");
        let job = f.job(&jobs[0].id).await;
        assert_eq!(job.state, TranscodeJobState::Queued);
        assert_eq!(
            job.reason.as_ref().map(|reason| reason.code()),
            Some(PlanWait::ForSource.reason().code())
        );
        assert_eq!(
            fact(&job, refusal::SOURCE_CAUSE_FACT),
            Some("DISK_PATH_UNREACHABLE")
        );
        assert_eq!(
            fact(&job, refusal::SOURCE_ATTEMPTS_FACT),
            Some(attempts.to_string().as_str())
        );
        assert!(fact(&job, refusal::RETRY_AT_FACT).is_some());
        assert_eq!(
            f.waiting_for(&job).await.as_deref(),
            Some(PlanWait::ForSource.reason().code())
        );
        f.app.end_source_waits_now().await;
    }
    assert!(
        f.files.store.lock().await[0].analysis_attempt.is_none(),
        "nothing is held against the file"
    );

    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    f.pass().await;
    let job = f.job(&jobs[0].id).await;
    assert_eq!(job.state, TranscodeJobState::Running);
    assert_eq!(job.reason, None);
    assert_copies_atmos(&job.plan);
}

/// While a library root is away one read finds it so; the whole batch then
/// stays queued and unread, with one look at the root a wait, and starts
/// when the root lists again.
#[tokio::test]
async fn a_batch_waits_out_an_outage_with_one_read() {
    let mut f = fixture();
    let root = Scratch::new("outage");
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let ids: Vec<String> = (0..20).map(|index| format!("film-{index}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    f.files_in(&root, &ids).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;

    for waits in 1..=3u32 {
        f.pass().await;
        f.pass().await;
        assert_eq!(analyzer.calls(), 1, "one read finds the root away");
        assert_eq!(
            f.app.transcode_queue().roots_away(),
            [(root.0.clone(), waits)]
        );
        for job in &jobs {
            let job = f.job(&job.id).await;
            assert_eq!(job.state, TranscodeJobState::Queued);
            assert_eq!(
                f.waiting_for(&job).await.as_deref(),
                Some(PlanWait::ForSource.reason().code())
            );
            if job.reason.is_some() {
                assert_eq!(fact(&job, refusal::SOURCE_FOLDER_FACT), Some("AWAY"));
                assert_eq!(
                    fact(&job, refusal::SOURCE_ATTEMPTS_FACT),
                    Some(waits.to_string().as_str()),
                    "it says when the root is looked at next"
                );
            }
        }
        let writes = f.jobs.writes();
        f.app.end_source_waits_now().await;
        assert!(f.jobs.writes() <= writes + 1, "one write a wait");
    }

    mount(&root);
    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    f.app.end_source_waits_now().await;
    assert!(
        f.app.transcode_queue().take_ring().await,
        "the dispatcher is told"
    );
    f.pass().await;
    assert_eq!(f.started().len(), 1);
    assert_eq!(analyzer.calls(), 2, "only the job that starts is read");
}

/// A pass over thousands of jobs under a folder that is away reads and
/// writes nothing, and a further look at the folder writes at most once.
#[tokio::test]
async fn thousands_of_waiting_jobs_cost_a_pass_no_read_and_no_write() {
    let mut f = fixture();
    let root = Scratch::new("thousands");
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let ids: Vec<String> = (0..2_000).map(|index| format!("film-{index}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    f.files_in(&root, &ids).await;
    f.queue_all_for_rule(&profile).await;
    f.worker("One", software_worker()).await;
    f.worker("Two", software_worker()).await;
    f.pass().await;
    let (reads, writes) = (analyzer.calls(), f.jobs.writes());
    assert!(reads <= 2, "one a worker: {reads}");

    f.pass().await;
    f.pass().await;
    assert_eq!((analyzer.calls(), f.jobs.writes()), (reads, writes));
    f.app.end_source_waits_now().await;
    f.pass().await;
    assert_eq!(analyzer.calls(), reads);
    assert!(f.jobs.writes() <= writes + 1);
}

/// Asked for one job, the queue says what a pass over all jobs is told: the
/// job's own wait first, then a folder that is away or a read hangs in.
#[tokio::test]
async fn a_job_asked_for_alone_waits_for_what_a_pass_is_told() {
    let f = fixture();
    let (away, hung) = ("/synthetic-away", "/synthetic-hung");
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let mut jobs = HashMap::new();
    for (id, folder) in [
        ("waits-itself", "/synthetic-library"),
        ("waits-to-plan-under-away", away),
        ("under-away", away),
        ("under-hung", hung),
        ("under-neither", "/synthetic-library"),
        ("beside-away", "/synthetic-away-not"),
        ("disc-under-away", away),
    ] {
        f.media_file(id).await;
        move_stored_file(&f, id, &format!("{folder}/{id}.mkv")).await;
        jobs.insert(id, f.queue(id, &profile).await);
    }
    let disc = jobs.get_mut("disc-under-away").unwrap();
    disc.subject = crate::transcoding::jobs::TranscodeSubject::DiscImport {
        import_id: "synthetic-import".into(),
        disc_title_id: "synthetic-disc-title".into(),
    };
    let queue = f.app.transcode_queue();
    for job in jobs.values() {
        assert_eq!(queue.source_hold_alone_and_in_a_pass(job), (None, None));
    }

    queue.note_job_waits(&jobs["waits-itself"], PlanWait::ForSource);
    queue.note_job_waits(&jobs["waits-to-plan-under-away"], PlanWait::ToPlan);
    queue.note_root_away(std::path::Path::new(away));
    queue.note_read_hangs_in(std::path::Path::new(hung));
    for (id, waits_for) in [
        ("waits-itself", Some(PlanWait::ForSource)),
        ("waits-to-plan-under-away", Some(PlanWait::ToPlan)),
        ("under-away", Some(PlanWait::ForSource)),
        ("under-hung", Some(PlanWait::ForSource)),
        ("under-neither", None),
        ("beside-away", None),
        ("disc-under-away", None),
    ] {
        assert_eq!(
            queue.source_hold_alone_and_in_a_pass(&jobs[id]),
            (waits_for, waits_for),
            "{id}"
        );
    }
}

/// Two readers that find the same folder away in one outage count it once.
#[tokio::test]
async fn one_outage_two_readers_find_lengthens_the_wait_once() {
    let mut f = fixture();
    let root = Scratch::new("two-readers");
    let analyzer = AtmosAnalyzer::install(&mut f);
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    analyzer.answers(SourceAnswer::After(gate.clone(), Box::new(MISSING)));
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.files_in(&root, &["film-a", "film-b"]).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("One", software_worker()).await;
    f.worker("Two", software_worker()).await;
    f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    wait_until("both sources are being read", || async {
        analyzer.calls() == 2
    })
    .await;
    gate.add_permits(2);
    f.pass().await;

    assert_eq!(f.app.transcode_queue().roots_away(), [(root.0.clone(), 1)]);
    let retries: Vec<String> = {
        let mut retries = Vec::new();
        for job in &jobs {
            let job = f.job(&job.id).await;
            assert_eq!(fact(&job, refusal::SOURCE_ATTEMPTS_FACT), Some("1"));
            retries.push(fact(&job, refusal::RETRY_AT_FACT).unwrap().to_string());
        }
        retries
    };
    assert_eq!(retries.len(), 2);
}

/// A job whose plan is current does not go to a worker either while its
/// folder is known to be away, and a library scan that lists the folder lets
/// it go on at once.
#[tokio::test]
async fn a_job_with_a_current_plan_waits_for_its_folder_until_a_scan_lists_it() {
    let mut f = fixture();
    let root = Scratch::new("current-plan");
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.files_in(&root, &["outdated-film"]).await;
    f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;
    f.pass().await;

    let current = f.media_file("current-film").await;
    let path = root.0.join("current-film.mkv");
    move_stored_file(&f, &current, path.to_str().unwrap()).await;
    let job = f.queue(&current, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert_eq!(f.started().len(), 0);
    assert_eq!(
        f.waiting_for(&job).await.as_deref(),
        Some(PlanWait::ForSource.reason().code())
    );

    f.app.transcode_queue().take_ring().await;
    f.app
        .transcode_queue()
        .library_root_listed(std::path::Path::new("/synthetic-other"));
    assert!(!f.app.transcode_queue().take_ring().await, "another folder");
    f.app.transcode_queue().library_root_listed(&root.0);
    assert!(f.app.transcode_queue().take_ring().await);
    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    f.worker("Second", software_worker()).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
}

/// A file that is gone, or may not be read, while its folder is there is
/// waited for a day of tries and says so; then its job is refused with the
/// cause.
#[tokio::test]
async fn a_source_gone_from_a_folder_that_is_there_ends_its_job_after_a_day() {
    for (cause, code) in [
        (
            crate::MediaSourceUnreadableCause::Missing,
            "DISK_PATH_MISSING",
        ),
        (
            crate::MediaSourceUnreadableCause::PermissionDenied,
            "DISK_PERMISSION_DENIED",
        ),
    ] {
        let mut f = fixture();
        let root = Scratch::new("gone");
        mount(&root);
        let analyzer = AtmosAnalyzer::install(&mut f);
        analyzer.answers(SourceAnswer::Unreadable(cause));
        let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
        f.files_in(&root, &["gone-film"]).await;
        let id = f.queue_all_for_rule(&profile).await.remove(0).id;
        f.worker("Only", software_worker()).await;
        f.pass().await;
        assert!(f.app.transcode_queue().roots_away().is_empty());
        let job = f.job(&id).await;
        assert_eq!(job.state, TranscodeJobState::Queued);
        assert_eq!(fact(&job, refusal::SOURCE_CAUSE_FACT), Some(code));
        assert_eq!(fact(&job, refusal::SOURCE_FOLDER_FACT), Some("PRESENT"));
        assert!(fact(&job, refusal::SOURCE_GIVE_UP_AT_FACT).is_some());

        f.restart_with(&id, |job| {
            let delay = job.ledger.plan_delay.as_mut().expect("counted");
            let unreadable = delay.unreadable.as_mut().expect("counted from");
            assert_eq!(unreadable.tries, 1);
            unreadable.since -= chrono::Duration::hours(23);
            unreadable.tries = 40;
        })
        .await;
        f.pass().await;
        assert_eq!(f.job(&id).await.state, TranscodeJobState::Queued);

        f.restart_with(&id, |job| {
            let delay = job.ledger.plan_delay.as_mut().expect("counted");
            let unreadable = delay.unreadable.as_mut().expect("counted from");
            unreadable.since -= chrono::Duration::hours(1);
            // The next is the 24th.
            unreadable.tries = 23;
        })
        .await;
        f.pass().await;
        let job = f.job(&id).await;
        assert_eq!(job.state, TranscodeJobState::Refused);
        assert_eq!(
            job.reason.as_ref().map(|reason| reason.code()),
            Some(refusal::JobReason::SourceUnreadable.code())
        );
        assert_eq!(fact(&job, refusal::SOURCE_CAUSE_FACT), Some(code));
        assert_eq!(fact(&job, refusal::SOURCE_FOLDER_FACT), Some("PRESENT"));
    }
}

/// The files that cannot be read under one folder that is there cost a round
/// one read of the library folders and one look at the folder, whichever
/// reader asks; the next round asks anew.
#[tokio::test]
async fn unreadable_files_under_one_folder_share_one_look_a_round() {
    let mut f = fixture();
    let root = Scratch::new("shared-look");
    mount(&root);
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let ids: Vec<String> = (0..10).map(|index| format!("gone-{index}")).collect();
    let ids: Vec<&str> = ids.iter().map(String::as_str).collect();
    let libraries = f.files_in(&root, &ids).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("One", software_worker()).await;
    f.worker("Two", software_worker()).await;

    for round in 1..=2 {
        let before = libraries.list_reads.load(AtomicOrdering::SeqCst);
        f.pass().await;
        assert_eq!(analyzer.calls(), 10 * round, "each file is tried");
        assert_eq!(
            libraries.list_reads.load(AtomicOrdering::SeqCst) - before,
            1
        );
        assert_eq!(f.app.transcode_queue().root_looks(), round as u64);
        for job in &jobs {
            let job = f.job(&job.id).await;
            assert_eq!(fact(&job, refusal::SOURCE_FOLDER_FACT), Some("PRESENT"));
        }
        f.app.end_source_waits_now().await;
    }
}

/// Library folders that could not be read are read again for the next file
/// of the round, and that answer serves the rest.
#[tokio::test]
async fn a_failed_read_of_the_library_folders_is_not_shared() {
    let mut f = fixture();
    let root = Scratch::new("failed-look");
    mount(&root);
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let libraries = f.files_in(&root, &["gone-a", "gone-b", "gone-c"]).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;

    let before = libraries.list_reads.load(AtomicOrdering::SeqCst);
    libraries.list_failures.store(1, AtomicOrdering::SeqCst);
    f.pass().await;
    assert_eq!(analyzer.calls(), 3);
    assert_eq!(
        libraries.list_reads.load(AtomicOrdering::SeqCst) - before,
        2
    );
    assert_eq!(f.app.transcode_queue().root_looks(), 1);
    let mut folders = Vec::new();
    for job in &jobs {
        let job = f.job(&job.id).await;
        folders.push(fact(&job, refusal::SOURCE_FOLDER_FACT).map(str::to_string));
    }
    folders.sort();
    assert_eq!(
        folders,
        [None, Some("PRESENT".into()), Some("PRESENT".into())]
    );
}

/// Scryer was stopped for more than a day after one failed try: the next
/// failed try is only the second, so the job goes on waiting.
#[tokio::test]
async fn a_day_without_tries_does_not_end_a_job_whose_source_is_gone() {
    let mut f = fixture();
    let root = Scratch::new("day-without-tries");
    mount(&root);
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.files_in(&root, &["gone-film"]).await;
    let id = f.queue_all_for_rule(&profile).await.remove(0).id;
    f.worker("Only", software_worker()).await;
    f.pass().await;

    f.restart_with(&id, |job| {
        let delay = job.ledger.plan_delay.as_mut().expect("counted");
        let unreadable = delay.unreadable.as_mut().expect("counted from");
        unreadable.since -= chrono::Duration::hours(25);
    })
    .await;
    f.pass().await;
    assert_eq!(analyzer.calls(), 2);
    let job = f.job(&id).await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(PlanWait::ForSource.reason().code())
    );
    let give_up_at = fact(&job, refusal::SOURCE_GIVE_UP_AT_FACT).expect("said");
    let give_up_at = chrono::DateTime::parse_from_rfc3339(give_up_at).expect("a time");
    assert!(give_up_at > Utc::now(), "a time to come");
    let delay = job.ledger.plan_delay.expect("counted");
    assert_eq!(delay.unreadable.expect("counted from").tries, 2);
}

/// A folder that is away ends no job, however long its source was
/// unreadable before.
#[tokio::test]
async fn a_folder_that_is_away_is_waited_for_without_a_limit() {
    let mut f = fixture();
    let root = Scratch::new("long-outage");
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    f.files_in(&root, &["film-a"]).await;
    let id = f.queue_all_for_rule(&profile).await.remove(0).id;
    f.worker("Only", software_worker()).await;
    f.restart_with(&id, |job| {
        job.ledger.plan_delay = Some(crate::transcoding::jobs::TranscodePlanDelay {
            attempts: 40,
            unreadable: Some(crate::transcoding::jobs::TranscodeSourceUnreadable {
                since: Utc::now() - chrono::Duration::days(3),
                tries: 40,
            }),
        });
    })
    .await;
    f.pass().await;
    let job = f.job(&id).await;
    assert_eq!(job.state, TranscodeJobState::Queued);
    assert_eq!(fact(&job, refusal::SOURCE_FOLDER_FACT), Some("AWAY"));
    assert_eq!(fact(&job, refusal::SOURCE_GIVE_UP_AT_FACT), None);
    let delay = job.ledger.plan_delay.expect("counted");
    assert_eq!(delay.unreadable, None, "the count starts over");
}

/// After a restart a waiting job is tried at once, its failed tries still
/// counted.
#[tokio::test]
async fn a_restart_tries_a_waiting_job_at_once_and_keeps_its_count() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(MISSING);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("film-a").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let id = f.queue_all_for_rule(&profile).await.remove(0).id;
    let worker = f.worker("Only", software_worker()).await;
    f.pass().await;
    f.app = restarted(&f);
    f.pass().await;
    assert_eq!(analyzer.calls(), 2);
    assert_eq!(
        fact(&f.job(&id).await, refusal::SOURCE_ATTEMPTS_FACT),
        Some("2")
    );
    f.app = restarted(&f);
    // The worker says again what its encoders can do, as it does once it is
    // connected again.
    f.report_as(
        &worker,
        software_worker(),
        listed_capabilities(&software_worker(), &[8, 10]),
    )
    .await;
    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    f.pass().await;
    let job = f.job(&id).await;
    assert_eq!(job.state, TranscodeJobState::Running);
    assert_eq!(job.ledger.plan_delay, None);
}

/// A job that waits for its source and whose file Scryer renamed is tried
/// at once, from the new path.
#[tokio::test]
async fn a_waiting_job_whose_source_scryer_renamed_is_tried_at_once() {
    let mut w = source_watch().await;
    let analyzer = AtmosAnalyzer::install(&mut w.f);
    analyzer.answers(MISSING);
    let profile = w.f.profile("Other", TranscodeHardware::PreferGpu).await;
    let file = w.f.media_file("file-waits").await;
    w.f.set_analysis(&file, outdated_source_with_atmos()).await;
    let queued = w.f.queue_all_for_rule_but_open(&profile).await;
    w.f.worker("Second", software_worker()).await;
    w.f.worker("Third", software_worker()).await;
    w.f.pass().await;
    let job = w.f.job(&queued).await;
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(PlanWait::ForSource.reason().code())
    );
    let reads = analyzer.calls();

    let to = "/synthetic-library/file-waits renamed.mkv";
    let from = stored_file(&w.f, &file).await.file_path;
    move_stored_file(&w.f, &file, to).await;
    w.f.app.transcode_queue().take_ring().await;
    w.watch(vec![crate::library_rename::media_file_renamed_payload(
        &synthetic_title(),
        &[
            crate::activity::NotificationMediaUpdate::deleted(from),
            crate::activity::NotificationMediaUpdate::created(to),
        ],
        Vec::new(),
    )])
    .await;
    assert!(w.f.app.transcode_queue().take_ring().await);
    let job = w.f.job(&queued).await;
    assert_eq!((job.source_path.as_str(), job.reason), (to, None));
    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    w.f.pass().await;
    assert_eq!(analyzer.calls(), reads + 1);
    assert_eq!(w.f.job(&queued).await.state, TranscodeJobState::Running);
}

/// What someone does to a job while its source is read stands: the read's
/// answer changes a job no longer queued in nothing.
#[tokio::test]
async fn a_job_changed_while_its_source_is_read_stays_as_it_was_left() {
    enum Meanwhile {
        Cancelled,
        Paused,
        FileReplaced,
    }
    for meanwhile in [
        Meanwhile::Cancelled,
        Meanwhile::Paused,
        Meanwhile::FileReplaced,
    ] {
        for then in [
            SourceAnswer::Reads(source_with_atmos()),
            SourceAnswer::Fails,
            MISSING,
        ] {
            let mut f = fixture();
            let analyzer = AtmosAnalyzer::install(&mut f);
            let gate = Arc::new(tokio::sync::Semaphore::new(0));
            let reads = matches!(then, SourceAnswer::Reads(_));
            analyzer.answers(SourceAnswer::After(gate.clone(), Box::new(then)));
            let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
            let file = f.media_file("film-a").await;
            f.set_analysis(&file, outdated_source_with_atmos()).await;
            let id = f.queue_all_for_rule(&profile).await.remove(0).id;
            f.worker("Only", software_worker()).await;
            f.app
                .transcode_dispatch_pass()
                .await
                .expect("dispatch pass");
            within_deadline("the source is read", analyzer.began.notified()).await;
            let expected = match meanwhile {
                Meanwhile::Cancelled => {
                    f.app.cancel_transcode_job_now(&id).await.unwrap();
                    TranscodeJobState::Cancelled
                }
                Meanwhile::Paused => {
                    f.app.pause_transcode_job_now(&id).await.unwrap();
                    TranscodeJobState::Paused
                }
                Meanwhile::FileReplaced => {
                    f.files.store.lock().await[0].size_bytes += 1;
                    TranscodeJobState::Queued
                }
            };
            let before = f.job(&id).await;
            gate.add_permits(1);
            f.app.transcode_queue().source_reads_done().await;
            let after = f.job(&id).await;
            assert_eq!(after.state, expected);
            if expected == TranscodeJobState::Queued {
                assert_eq!(f.started().len(), 0);
                if reads {
                    let stored = &f.files.store.lock().await[0];
                    assert_eq!(
                        stored.analysis_details,
                        outdated_source_with_atmos(),
                        "what was read of the old bytes is not kept"
                    );
                }
            } else {
                assert_eq!(after.reason, before.reason);
                assert_eq!(after.plan, before.plan);
            }
        }
    }
}

/// A read that goes on after it was given up keeps its reader: nothing else
/// is read in its folder, never more than two are held, and what was given
/// up for want of a reader says so. The jobs go on once the reads end.
#[tokio::test(start_paused = true)]
async fn reads_that_outlive_their_limit_never_hold_more_than_their_readers() {
    let mut f = fixture();
    f.libraries_at(&["/synthetic-one", "/synthetic-two", "/synthetic-three"]);
    let analyzer = AtmosAnalyzer::install(&mut f);
    let gate = Arc::new(tokio::sync::Semaphore::new(0));
    let reads = SourceAnswer::Reads(source_with_atmos());
    analyzer.answers(SourceAnswer::After(gate.clone(), Box::new(reads.clone())));
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    for (id, folder) in [
        ("film-a", "one"),
        ("film-b", "one"),
        ("film-c", "two"),
        ("film-d", "three"),
    ] {
        f.media_file(id).await;
        move_stored_file(&f, id, &format!("/synthetic-{folder}/{id}.mkv")).await;
        f.set_analysis(id, outdated_source_with_atmos()).await;
    }
    for (id, cause, calls) in [
        ("film-a", "DISK_TIMED_OUT", 1),
        ("film-b", "DISK_TIMED_OUT", 1),
        ("film-c", "DISK_TIMED_OUT", 2),
        ("film-d", "MEDIA_READERS_BUSY", 2),
    ] {
        let error = f
            .app
            .queue_transcode_job(&f.admin, id, &profile)
            .await
            .expect_err("not read");
        assert_eq!(
            error.validation_reason(),
            Some(refusal::JobReason::SourceUnreadable.code())
        );
        assert!(
            error
                .refusal_facts()
                .contains(&RefusalFact::new(refusal::SOURCE_CAUSE_FACT, cause)),
            "{id}: {:?}",
            error.refusal_facts()
        );
        assert_eq!(analyzer.calls(), calls, "{id}");
    }

    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;
    f.pass().await;
    assert_eq!(analyzer.calls(), 2, "no reader is free");
    for job in &jobs {
        assert_eq!(
            f.waiting_for(job).await.as_deref(),
            Some(PlanWait::ForSource.reason().code())
        );
    }

    f.app.transcode_queue().take_ring().await;
    analyzer.answers(reads);
    gate.add_permits(2);
    f.app.transcode_queue().source_analyses_done().await;
    assert!(
        f.app.transcode_queue().take_ring().await,
        "the ended reads say so"
    );
    f.pass().await;
    assert_eq!(f.started().len(), 1);
}

/// A read that waited out its limit behind other reads never began: it is
/// told apart from one that did not end.
#[tokio::test(start_paused = true)]
async fn a_source_no_reader_was_free_for_says_so() {
    struct NeverItsTurn;
    #[async_trait::async_trait]
    impl MediaAnalyzer for NeverItsTurn {
        async fn analyze_file(&self, _: std::path::PathBuf) -> AppResult<MediaAnalysisOutcome> {
            std::future::pending().await
        }
        async fn analyze_file_noting_start(
            &self,
            path: std::path::PathBuf,
            _: &crate::AnalysisStart,
        ) -> AppResult<MediaAnalysisOutcome> {
            self.analyze_file(path).await
        }
    }
    let mut f = fixture();
    f.app.services.library.media_analyzer = Arc::new(NeverItsTurn);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("film-a").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("not read");
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::new(
            refusal::SOURCE_CAUSE_FACT,
            "MEDIA_READERS_BUSY"
        )]
    );
}

/// A library root that is away holds only the jobs under it: a job whose
/// source is elsewhere starts in the same pass.
#[tokio::test]
async fn a_job_on_a_reachable_folder_starts_while_another_folder_is_away() {
    let mut f = fixture();
    f.library_root_away();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Unreadable(
        crate::MediaSourceUnreadableCause::Missing,
    ));
    analyzer.answers_for("film-here", SourceAnswer::Reads(source_with_atmos()));
    let reachable = Scratch::new("reachable");
    let source = reachable.0.join("film-here.mkv");
    std::fs::write(&source, vec![5u8; 4096]).unwrap();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let away: Vec<String> = (0..10).map(|index| format!("film-away-{index}")).collect();
    for id in &away {
        f.media_file(id).await;
    }
    f.media_file_at("film-here", &source).await;
    for id in away.iter().map(String::as_str).chain(["film-here"]) {
        f.set_analysis(id, outdated_source_with_atmos()).await;
    }
    let jobs = f.queue_all_for_rule(&profile).await;
    assert_eq!(jobs.len(), 11);
    f.worker("Only", software_worker()).await;
    f.pass().await;

    for job in &jobs {
        let job = f.job(&job.id).await;
        let state = if job.subject.media_file_id() == Some("film-here") {
            TranscodeJobState::Running
        } else {
            TranscodeJobState::Queued
        };
        assert_eq!(job.state, state);
    }
    assert_eq!(analyzer.reads_of("film-here"), 1);
    let away_reads: usize = away.iter().map(|id| analyzer.reads_of(id)).sum();
    assert!(away_reads <= 2, "read {away_reads} times");
}

/// A file that was read and gives no analysis is refused with that reason,
/// its run says why, and nothing reads it again for the same answer.
#[tokio::test]
async fn a_file_that_gives_no_analysis_is_refused_once_read() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Invalid);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("damaged-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;
    f.pass().await;

    let job = f.job(&jobs[0].id).await;
    assert_eq!(job.state, TranscodeJobState::Refused);
    assert_eq!(
        job.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::SourceAnalysisFailed.code())
    );
    let runs = f.transcode_runs().await;
    assert_eq!(runs.len(), 1, "one ended run shows the refusal");
    assert_eq!(runs[0].status, crate::JobRunStatus::Failed);
    assert_eq!(
        runs[0].activity.outcome_reason.as_deref(),
        Some(refusal::JobReason::SourceAnalysisFailed.code())
    );
    assert_eq!(
        runs[0].activity.subject.media_file_id.as_deref(),
        Some(file.as_str())
    );
    {
        let stored = &f.files.store.lock().await[0];
        assert_eq!(stored.analysis_details, outdated_source_with_atmos());
        assert!(stored.analysis_attempt.is_some(), "the attempt is kept");
    }

    // A rule decides from the attempt; someone who asks has it read.
    assert_eq!(
        f.rule_refusals(&profile).await,
        vec![(
            file.clone(),
            refusal::JobReason::SourceAnalysisFailed.code()
        )]
    );
    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("refused");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::JobReason::SourceAnalysisFailed.code())
    );
    assert_eq!(
        f.compare(&file, &profile).await.validation_reason(),
        Some(refusal::JobReason::SourceAnalysisFailed.code())
    );
    assert_eq!(analyzer.calls(), 3);

    // Repaired in place: asked for, it is read and queued at once.
    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    assert_copies_atmos(&f.queue(&file, &profile).await.plan);
}

/// A failed attempt at bytes since replaced, and one as 0.24.0 recorded
/// every failure, say nothing about the file: a rule queues it, and it is
/// read.
#[tokio::test]
async fn an_attempt_that_says_nothing_of_the_file_does_not_refuse_it() {
    for (code, of_this_source) in [("refresh_rejected", false), ("refresh_failed", true)] {
        let mut f = fixture();
        let analyzer = AtmosAnalyzer::install(&mut f);
        let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
        let file = f.media_file("film-a").await;
        f.set_analysis(&file, outdated_source_with_atmos()).await;
        {
            let mut report = scryer_media_types::ProbeReport {
                status: scryer_media_types::ProbeStatus::Incomplete,
                ..Default::default()
            };
            report.warnings.push(scryer_media_types::ProbeWarning {
                code: code.into(),
                ..Default::default()
            });
            let stored = &mut f.files.store.lock().await[0];
            stored.analysis_attempt_of_this_source = of_this_source;
            stored.analysis_attempt = Some(scryer_media_types::AnalysisAttempt {
                revision: scryer_media_types::ANALYSIS_REVISION,
                attempted_at: Utc::now().to_rfc3339(),
                succeeded: false,
                report,
                disc: None,
            });
        }
        let id = f.queue_all_for_rule(&profile).await.remove(0).id;
        f.worker("Only", software_worker()).await;
        f.pass().await;
        assert_eq!(f.job(&id).await.state, TranscodeJobState::Running, "{code}");
        assert_eq!(analyzer.calls(), 1);
    }
}

/// Someone who waits for the answer is told the file could not be read, and
/// the file is read again at the next try.
#[tokio::test]
async fn one_unreadable_file_is_refused_as_unreadable() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Unreadable(
        crate::MediaSourceUnreadableCause::Missing,
    ));
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    // The outdated analysis alone would be refused for its container.
    let mut outdated = outdated_source_with_atmos();
    outdated.container_format = Some("synthetic-container".to_string());
    f.set_analysis(&file, outdated).await;

    let queued = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("not readable");
    let compared = f.compare(&file, &profile).await;
    for error in [queued, compared] {
        assert_eq!(
            error.validation_reason(),
            Some(refusal::JobReason::SourceUnreadable.code())
        );
        assert_eq!(
            error.refusal_facts(),
            [RefusalFact::new(
                refusal::SOURCE_CAUSE_FACT,
                "DISK_PATH_MISSING"
            )]
        );
    }
    assert!(f.files.store.lock().await[0].analysis_attempt.is_none());

    analyzer.answers(SourceAnswer::Reads(source_with_atmos()));
    assert_copies_atmos(&f.queue(&file, &profile).await.plan);
}

#[tokio::test(start_paused = true)]
async fn a_read_that_never_ends_is_given_up() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Hangs);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("given up");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::JobReason::SourceUnreadable.code())
    );
    assert_eq!(
        error.refusal_facts(),
        [RefusalFact::new(
            refusal::SOURCE_CAUSE_FACT,
            "DISK_TIMED_OUT"
        )]
    );
}

/// A job Scryer fails to plan waits by itself; the jobs behind it start.
#[tokio::test]
async fn one_job_that_fails_to_be_planned_does_not_hold_the_others() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    for id in ["bad-film", "good-film"] {
        f.media_file(id).await;
        f.set_analysis(id, outdated_source_with_atmos()).await;
    }
    let jobs = f.queue_all_for_rule(&profile).await;
    analyzer.answers_for("bad-film", SourceAnswer::Fails);
    let id_of = |file: &str| {
        let job = jobs
            .iter()
            .find(|job| job.subject.media_file_id() == Some(file));
        job.expect("queued").id.clone()
    };
    f.worker("Only", software_worker()).await;
    f.pass().await;

    let bad = f.job(&id_of("bad-film")).await;
    assert_eq!(bad.state, TranscodeJobState::Queued);
    assert_eq!(
        bad.reason.as_ref().map(|reason| reason.code()),
        Some(PlanWait::ToPlan.reason().code())
    );
    assert_eq!(
        f.job(&id_of("good-film")).await.state,
        TranscodeJobState::Running
    );
    assert_eq!(analyzer.reads_of("bad-film"), 1);
}

/// A run of refused jobs is read through beside the dispatcher, and the
/// first job that can start gets the worker.
#[tokio::test]
async fn refused_jobs_give_their_worker_to_the_next_one() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Invalid);
    analyzer.answers_for("film-39", SourceAnswer::Reads(source_with_atmos()));
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    for index in 0..40 {
        let id = f.media_file(&format!("film-{index}")).await;
        f.set_analysis(&id, outdated_source_with_atmos()).await;
    }
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker("Only", software_worker()).await;
    f.pass().await;
    let mut running = 0;
    for job in &jobs {
        let job = f.job(&job.id).await;
        if job.subject.media_file_id() == Some("film-39") {
            assert_eq!(job.state, TranscodeJobState::Running);
            running += 1;
        } else {
            assert_eq!(job.state, TranscodeJobState::Refused);
        }
    }
    assert_eq!(running, 1);
    assert_eq!(analyzer.calls(), 40);
}

/// A slow read keeps its own worker only: a pass returns while it is under
/// way, another worker takes the job behind it, and a stop ends the read.
#[tokio::test]
async fn a_slow_read_holds_neither_the_dispatcher_nor_other_workers() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    analyzer.answers(SourceAnswer::Hangs);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let slow = f.media_file("slow-film").await;
    f.set_analysis(&slow, outdated_source_with_atmos()).await;
    let first = f.queue_all_for_rule(&profile).await.remove(0);
    let current = f.media_file("current-film").await;
    let second = f.queue(&current, &profile).await;
    f.worker("One", software_worker()).await;
    f.worker("Two", software_worker()).await;

    f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    assert_eq!(f.job(&first.id).await.state, TranscodeJobState::Queued);
    assert_eq!(f.job(&second.id).await.state, TranscodeJobState::Running);
    f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    f.app.transcode_queue().stop_source_reads().await;
    assert!(analyzer.calls() <= 1, "read by one task");
    assert_eq!(f.job(&first.id).await.state, TranscodeJobState::Queued);
}

/// An outdated analysis asks for a 10-bit encoder no worker has; the file
/// is 8-bit, and its job starts once the plan is renewed. With no other
/// job wanting a reader the batch is read one after the other, not one a
/// recheck.
#[tokio::test]
async fn a_job_no_worker_meets_by_its_outdated_plan_is_renewed() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let mut eight_bit = source_with_atmos();
    eight_bit.streams[0].metadata.bit_depth = Some(8);
    analyzer.answers(SourceAnswer::Reads(eight_bit));
    let profile = f
        .profile_in_depth(
            "Archive",
            TranscodeHardware::PreferGpu,
            crate::transcode_profiles::TranscodeBitDepth::SameAsSource,
        )
        .await;
    for id in ["film-a", "film-b", "film-c", "film-d"] {
        f.media_file(id).await;
        f.set_analysis(id, outdated_source_with_atmos()).await;
    }
    let jobs = f.queue_all_for_rule(&profile).await;
    f.worker_listing("Eight bits", software_worker(), &[8])
        .await;
    f.worker_listing("Eight bits too", software_worker(), &[8])
        .await;
    f.pass().await;
    assert_eq!(f.started().len(), 2, "a job for each worker");
    let mut running = 0;
    for job in &jobs {
        if f.job(&job.id).await.state == TranscodeJobState::Running {
            running += 1;
        }
    }
    assert_eq!(running, 2);
    assert!(analyzer.calls() <= 4, "each is read at most once");
}

/// What no read can change is refused from what is stored.
#[tokio::test]
async fn a_refusal_no_read_can_change_reads_nothing() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let current_without_streams = AnalysisDetails {
        revision: scryer_media_types::ANALYSIS_REVISION,
        ..Default::default()
    };
    for (id, path, details, reason) in [
        (
            "old-pointer",
            "/synthetic-library/old-pointer.strm",
            AnalysisDetails::default(),
            refusal::JobReason::SourceFormatUnsupported.code(),
        ),
        (
            "current-pointer",
            "/synthetic-library/current-pointer.strm",
            current_without_streams.clone(),
            refusal::JobReason::SourceFormatUnsupported.code(),
        ),
        (
            "no-streams",
            "/synthetic-library/no-streams.mkv",
            current_without_streams,
            refusal::JobReason::SourceNotAnalyzed.code(),
        ),
    ] {
        f.files.store.lock().await.clear();
        f.media_file(id).await;
        f.files.store.lock().await[0].file_path = path.to_string();
        f.set_analysis(id, details).await;
        assert_eq!(
            f.rule_refusals(&profile).await,
            vec![(id.to_string(), reason)]
        );
        let error = f
            .app
            .queue_transcode_job(&f.admin, id, &profile)
            .await
            .expect_err("refused");
        assert_eq!(error.validation_reason(), Some(reason), "{id}");
        assert_eq!(
            f.compare(id, &profile).await.validation_reason(),
            Some(reason)
        );
    }
    assert_eq!(analyzer.calls(), 0);
}

#[tokio::test]
async fn a_file_already_queued_is_refused_before_it_is_read() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    f.queue_all_for_rule(&profile).await;
    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("already queued");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::JobReason::AlreadyQueued.code())
    );
    assert_eq!(analyzer.calls(), 0);
}

/// A job that ran and kept no piece starts over, so its outdated plan is
/// renewed; one with a piece keeps the plan the piece was made with.
#[tokio::test]
async fn a_requeued_job_keeps_an_outdated_plan_only_with_the_pieces_it_made() {
    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let mut job = f.queue_all_for_rule(&profile).await.remove(0);
    job.started_at = Some(Utc::now());
    f.jobs.update(&job, None).await.expect("stored");
    // A new queue reads the stored job, as a restart does.
    f.app.services.config.transcode_queue = Arc::default();
    f.worker("Only", software_worker()).await;
    f.pass().await;
    let job = f.job(&job.id).await;
    assert_eq!(job.state, TranscodeJobState::Running);
    assert_copies_atmos(&job.plan);
    assert_eq!(analyzer.calls(), 1);

    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, outdated_source_with_atmos()).await;
    let mut job = f.queue_all_for_rule(&profile).await.remove(0);
    job.started_at = Some(Utc::now());
    job.ledger.pieces.push(TranscodePiece {
        run: 1,
        segment: Some(0),
        path: "/synthetic-scratch/r1-v0.mkv".to_string(),
        size: 15,
        crc: None,
        item: None,
        blake3: None,
    });
    f.jobs.update(&job, None).await.expect("stored");
    f.app.services.config.transcode_queue = Arc::default();
    f.worker("Only", software_worker()).await;
    f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    f.app.transcode_queue().source_reads_done().await;
    let started = f.job(&job.id).await;
    assert_eq!(started.state, TranscodeJobState::Running);
    // The start itself notes what the worker's encoder can do.
    job.plan.variance_boost = started.plan.variance_boost;
    assert_eq!(started.plan, job.plan);
    assert_eq!(analyzer.calls(), 0, "its source is not read again");
}

/// A comparison of a file an older revision found no streams in analyses it
/// again instead of refusing it, and only then looks for its machine.
#[tokio::test]
async fn a_comparison_renews_an_outdated_analysis() {
    use crate::transcode_profiles::arguments_test::refusal::ArgumentsTestReason;

    let mut f = fixture();
    let analyzer = AtmosAnalyzer::install(&mut f);
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("atmos-film").await;
    f.set_analysis(&file, AnalysisDetails::default()).await;

    assert_eq!(
        f.compare(&file, &profile).await.validation_reason(),
        Some(ArgumentsTestReason::MachineNotFound.code())
    );
    assert_eq!(analyzer.calls(), 1);
    assert_eq!(
        f.files.store.lock().await[0].analysis_details,
        source_with_atmos()
    );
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
        job.reason.as_ref().map(|reason| reason.code()),
        Some(crate::transcoding::jobs::refusal::JobReason::PlacementFailed.code())
    );
    scratch_tidied(&d.f.app).await;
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
            crate::transcoding::jobs::refusal::OriginalOutcome::Kept.code(),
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
    scratch_tidied(&d.f.app).await;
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
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscSeamCheckFailed.code())
    );
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("0"));
    assert_eq!(fact(&ended, refusal::DISC_TRACK_FACT), Some("1"));
    assert_eq!(
        fact(&ended, refusal::JOIN_REASON_FACT),
        Some("TRANSCODE_JOIN_SYNTHETIC")
    );
    scratch_tidied(&d.f.app).await;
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
        Some(refusal::JobReason::WaitingForDolbyVisionEncoder.code())
    );
    // A pass that finds nothing new leaves the reason as it is.
    d.f.pass().await;
    assert_eq!(
        d.f.waiting_for(&job).await.as_deref(),
        Some(refusal::JobReason::WaitingForDolbyVisionEncoder.code())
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
        Some(refusal::JobReason::WaitingForDolbyVisionEncoder.code())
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
        job.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscDolbyVisionNotCarried.code())
    );
    scratch_tidied(&d.f.app).await;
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
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscDolbyVisionNotCarried.code())
    );
    assert_eq!(fact(&ended, refusal::DISC_ITEM_FACT), Some("0"));
    assert_eq!(
        fact(&ended, refusal::JOIN_REASON_FACT),
        Some("TRANSCODE_JOIN_SYNTHETIC")
    );
    scratch_tidied(&d.f.app).await;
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
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscTrackMismatch.code())
    );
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
        d.ended().await.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscAppendFailed.code())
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
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscSourceChanged.code())
    );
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
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscSourceChanged.code())
    );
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
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscAppendFailed.code())
    );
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
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscSourceChanged.code())
    );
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
            "reason_code": crate::error_reasons::disc::DiscImportReason::RemuxQueued.code(),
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
            Some(crate::error_reasons::disc::DiscImportReason::RemuxEnded.code()),
            "{result:?}"
        );
        assert_eq!(
            result.disc_copy_end,
            Some(scryer_domain::DiscCopyEnd {
                job_id: self.job.id.clone(),
                state: scryer_domain::DiscCopyEndState::from(state.to_string()),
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
            Some(crate::error_reasons::disc::DiscImportReason::RemuxEnded.code()),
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
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscSeamCheckFailed.code())
    );
    d.assert_copy_ended(
        "failed",
        Some(refusal::JobReason::DiscSeamCheckFailed.code()),
    )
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
    d.assert_copy_ended(
        "refused",
        Some(refusal::JobReason::SourceSizeOutOfRange.code()),
    )
    .await;
}

/// A disc copy Scryer stopped in the middle of placing is failed at the
/// restart, and its import is settled in the same pass that ends it.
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
    checking_placement(&mut died);
    d.f.jobs.inner.update(&died, None).await.expect("stored");

    let app = restarted(&d.f);
    app.transcode_dispatch_pass().await.expect("dispatch pass");

    let failed = read_job(&app, &d.f, &d.job.id).await;
    assert_eq!(failed.state, TranscodeJobState::Failed);
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiedWithScryer.code())
    );
    d.assert_copy_ended("failed", Some(refusal::JobReason::DiedWithScryer.code()))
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
            disc_title_id: "00800".to_string(),
            end: scryer_domain::DiscCopyEnd {
                job_id: d.job.id.clone(),
                state: scryer_domain::DiscCopyEndState::Cancelled,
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
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiscSeamCheckFailed.code())
    );
    d.assert_copy_ended(
        "failed",
        Some(refusal::JobReason::DiscSeamCheckFailed.code()),
    )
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
            result["reason_code"] = crate::error_reasons::disc::DiscImportReason::TitleUnclear
                .code()
                .into();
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

/// A job Scryer died under leaves its runs' pieces in the job's own scratch
/// folder; the restart that fails the job clears them by the names runs
/// build. An unknown name in the job's folder, a folder in
/// it, and another job's folder, stay.
#[tokio::test]
async fn a_restart_clears_what_a_dead_jobs_runs_left_and_keeps_the_rest() {
    let d = disc_fixture(2).await;
    d.imports
        .records
        .lock()
        .await
        .push(queued_disc_import_record());
    d.f.pass().await;
    let mut died = d.f.job(&d.job.id).await;
    assert_eq!(died.state, TranscodeJobState::Running);
    checking_placement(&mut died);
    d.f.jobs.inner.update(&died, None).await.expect("stored");

    let job_dir = d.scratch.path().join(&d.job.id);
    std::fs::create_dir_all(&job_dir).expect("job folder");
    std::fs::write(job_dir.join("r1-side.part"), b"side").expect("side part");
    std::fs::write(job_dir.join("r1-v0.part"), b"segment part").expect("segment part");
    std::fs::write(job_dir.join("r1-v1.mkv"), b"unrecorded piece").expect("piece");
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
    assert_eq!(
        failed.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DiedWithScryer.code())
    );
    scratch_tidied(&app).await;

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
        Some(
            crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment
                .code()
        ),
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
        app.register_transcode_worker(admin, "Another", None).await,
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
        app.set_transcode_local_enabled(admin, true).await,
        "turn transcoding on this machine on",
    );
    assert_disabled(
        app.check_transcode_local_update(admin).await,
        "look for updates of the local software",
    );
    assert_disabled(
        app.update_transcode_local(admin).await,
        "update the local software",
    );
    assert_disabled(
        app.set_transcode_local_auto_update(admin, true).await,
        "turn auto-update of the local software on",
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
        worker_path: "/synthetic/scryer-transcode-worker".to_string(),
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

    // Permission is checked first: a caller without it gets that refusal.
    let mut user = test_admin_user();
    user.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    let error = app
        .queue_transcode_job(&user, &file, &profile)
        .await
        .expect_err("refused");
    assert_ne!(
        error.validation_reason(),
        Some(
            crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment
                .code()
        )
    );
    let error = app
        .create_transcode_profile(&user, draft())
        .await
        .expect_err("refused");
    assert_ne!(
        error.validation_reason(),
        Some(
            crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment
                .code()
        )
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
    app.set_transcode_local_enabled(admin, false)
        .await
        .expect("transcoding on this machine turned off");
    app.set_transcode_local_auto_update(admin, false)
        .await
        .expect("auto-update of the local software turned off");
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
    let off = crate::transcoding::availability::refusal::AvailabilityReason::DisabledByEnvironment;
    let tracker = &app.runtime.jobs.job_run_tracker;
    let shown = tracker.active_run(&runs[0]).await.expect("shown");
    assert_eq!(shown.status, JobRunStatus::Queued);
    assert_eq!(
        shown.activity.queue.expect("waits").waiting_for,
        off.into(),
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
            .map(|reason| reason.code()),
        Some(off.code())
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
    assert_eq!(
        open.validation_reason(),
        Some(refusal::JobReason::StateConflict.code())
    );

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
    assert_eq!(again.started_by, crate::JobTriggerSource::Rule);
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
    assert_eq!(
        changed.validation_reason(),
        Some(refusal::JobReason::SourceChanged.code())
    );

    f.files.store.lock().await.clear();
    let gone = f
        .app
        .retry_transcode_job(&f.admin, &again.id)
        .await
        .expect_err("a file that is gone is not queued again");
    assert_eq!(
        gone.reason(),
        Some(refusal::JobReason::MediaFileNotFound.code())
    );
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
        Some(refusal::JobReason::DestinationTaken.code())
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
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::DestinationTaken.code())
    );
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
        _progress: crate::transcoding::jobs::JoinProgress,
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
            .trim_end_matches(".mkv")
            .rsplit_once("-v")
            .expect("a run's segment")
            .1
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
    let file = f.media_file("file-a").await;
    let (job, worker, segments) = running_with_pieces(f, scratch, &file, software_worker()).await;
    let run_id = f.job(&job.id).await.job_run_id.unwrap();
    f.app
        .pause_job_run(&f.admin, &run_id)
        .await
        .expect("paused");
    (job, worker, run_id, segments)
}

/// The job of [`paused_with_pieces`] of `file` before its pause, on a worker
/// that checks in so.
async fn running_with_pieces(
    f: &mut Fixture,
    scratch: &std::path::Path,
    file: &str,
    check_in: WorkerCheckIn,
) -> (TranscodeJob, String, Vec<PathBuf>) {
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
                level: Some(crate::transcode_profiles::TranscodeLevel::Intermediate),
                video: Some(video),
                audio: Some(audio),
                expert: None,
            },
        )
        .await
        .expect("profile created")
        .id;
    let capabilities = field_capabilities(&check_in);
    let worker = f.worker_reporting("Only", check_in, capabilities).await;
    let job = f.queue(file, &profile).await;
    f.pass().await;
    let running = f.job(&job.id).await;
    assert_eq!(running.state, TranscodeJobState::Running, "{running:?}");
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
                        blake3: None,
                    },
                )
                .await
                .expect("recorded")
        );
        segments.push(path);
    }
    std::fs::write(job_dir.join("r1-side.part"), b"synthetic side stream").expect("side part");
    (job, worker, segments)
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
    scratch_tidied(&f.app).await;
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
    scratch_tidied(&f.app).await;
    assert!(segments.iter().all(|path| !path.exists()));
    assert!(!scratch.path().join(&job.id).join("r1-side.part").exists());
    assert!(neighbour.exists(), "a file no run made stays");
    let resume = running.ledger.resume.as_ref().expect("the new run's start");
    assert_eq!(
        resume
            .started_over
            .as_ref()
            .map(|over| (over.run, over.reason.code())),
        Some((2, refusal::JobReason::ResumeSettingsChanged.code()))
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

/// A run that was asked for film's rate and ended without saying what it did
/// leaves pieces no other run can know the times of: the next one starts
/// over, and one told what was found keeps its pieces.
#[tokio::test]
async fn pieces_of_a_run_that_did_not_say_if_film_got_its_rate_are_not_joined() {
    use crate::transcoding::jobs::plan::{FieldTreatment, FoundFields};
    use crate::transcoding::record::{FieldsOutcome, FilmRateOutcome};
    for said in [false, true] {
        let mut f = fixture();
        let scratch = tempfile::tempdir().expect("scratch");
        let file = f.media_file("flagged-film").await;
        {
            let mut files = f.files.store.lock().await;
            let source = &mut files[0].analysis_details;
            source.streams[0].codec = Some("mpeg2video".into());
            source.streams[0].metadata.nominal_frame_rate_fps = Some(30_000.0 / 1_001.0);
            source.streams[0].metadata.field_order = Some("progressive".into());
            source.duration_seconds = Some(1331.5);
        }
        let mut check_in = software_worker();
        check_in.ffmpeg.fork_level =
            Some(scryer_transcode_command::ForkLevel::DISC_AND_MENU_WORK.0);
        let (job, worker, _) = running_with_pieces(&mut f, scratch.path(), &file, check_in).await;
        let asked = |pass: &crate::transcoding::jobs::TranscodePass| {
            pass.video
                .as_ref()
                .and_then(|video| video.fields)
                .is_some_and(|fields| fields.film_rate_open())
        };
        assert!(asked(&f.started()[0].pass), "film's rate is asked");
        let answer = f
            .app
            .transcode_pass_ended(
                &worker,
                &job.id,
                1,
                TranscodePassEnd {
                    fields_found: said.then_some(FoundFields {
                        class: FieldsOutcome::SoftTelecine,
                        treatment: FieldTreatment::FilmRate { first_frame_us: 0 },
                        film_rate: Some(FilmRateOutcome::Applied),
                    }),
                    ..pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED")
                },
            )
            .await
            .expect("answered");
        let TranscodeRunAnswer::Start { run, pass, .. } = answer else {
            panic!("expected another run, got {answer:?}");
        };
        assert_eq!(run, 2);

        let running = f.job(&job.id).await;
        let resume = running.ledger.resume.as_ref().expect("the run's start");
        if said {
            assert_eq!(resume.started_over, None);
            assert!(pass.resume.is_some());
            assert!(!asked(&pass));
        } else {
            assert_eq!(
                resume.started_over.as_ref().map(|over| over.reason.code()),
                Some(refusal::JobReason::ResumeSettingsChanged.code())
            );
            assert_eq!(pass.resume, None);
            assert!(asked(&pass));
        }
    }
}

/// A pause stops a pass whose answer about film's rate is still to come. The
/// worker's report of the stopped pass arrives while the job is paused, and
/// what it found is kept as of a pass that failed: the next run goes on from
/// the pieces. A report of another run changes nothing.
#[tokio::test]
async fn what_a_paused_pass_found_late_keeps_its_pieces() {
    use crate::transcoding::jobs::plan::{FieldTreatment, FoundFields};
    use crate::transcoding::record::{FieldsOutcome, FilmRateOutcome};
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Late {
        /// The link says what the stopped pass found, its lease being over.
        Finding,
        /// The whole report of the pass still reaches the queue.
        Report,
        /// A finding of a run the job never had.
        OtherRun,
    }
    for late in [Late::Finding, Late::Report, Late::OtherRun] {
        let mut f = fixture();
        let scratch = tempfile::tempdir().expect("scratch");
        let file = f.media_file("flagged-film").await;
        {
            let mut files = f.files.store.lock().await;
            let source = &mut files[0].analysis_details;
            source.streams[0].codec = Some("mpeg2video".into());
            source.streams[0].metadata.nominal_frame_rate_fps = Some(30_000.0 / 1_001.0);
            source.streams[0].metadata.field_order = Some("progressive".into());
            source.duration_seconds = Some(1331.5);
        }
        let mut check_in = software_worker();
        check_in.ffmpeg.fork_level =
            Some(scryer_transcode_command::ForkLevel::DISC_AND_MENU_WORK.0);
        let (job, worker, segments) =
            running_with_pieces(&mut f, scratch.path(), &file, check_in).await;
        let run_id = f.job(&job.id).await.job_run_id.expect("a run");
        f.app
            .pause_job_run(&f.admin, &run_id)
            .await
            .expect("paused");

        let found = FoundFields {
            class: FieldsOutcome::SoftTelecine,
            treatment: FieldTreatment::FilmRate { first_frame_us: 0 },
            film_rate: Some(FilmRateOutcome::Applied),
        };
        match late {
            Late::Finding => f
                .app
                .transcode_stopped_pass_ended(&worker, &job.id, 1, Some(found))
                .await
                .expect("kept"),
            Late::OtherRun => f
                .app
                .transcode_stopped_pass_ended(&worker, &job.id, 7, Some(found))
                .await
                .expect("ignored"),
            Late::Report => {
                let answer = f
                    .app
                    .transcode_pass_ended(
                        &worker,
                        &job.id,
                        1,
                        TranscodePassEnd {
                            fields_found: Some(found),
                            ..pass_end(TranscodePassOutcome::Cancelled, "PASS_CANCELLED")
                        },
                    )
                    .await
                    .expect("answered");
                assert!(
                    matches!(answer, TranscodeRunAnswer::Drop { .. }),
                    "{answer:?}"
                );
            }
        }
        let paused = f.job(&job.id).await;
        assert_eq!(paused.state, TranscodeJobState::Paused, "{late:?}");
        assert_eq!(paused.run, 1, "{late:?}");

        f.app
            .resume_job_run(&f.admin, &run_id)
            .await
            .expect("resumed");
        if late == Late::OtherRun {
            // Run 1's own report never comes: its time passes.
            f.app
                .transcode_queue()
                .set_schedule_now(Utc::now() + chrono::Duration::hours(1));
        }
        f.pass().await;
        let running = f.job(&job.id).await;
        assert_eq!(running.run, 2, "{late:?}");
        let resume = running.ledger.resume.as_ref().expect("the run's start");
        let pass = f.started().pop().expect("started again").pass;
        let asked = pass
            .video
            .as_ref()
            .and_then(|video| video.fields)
            .is_some_and(|fields| fields.film_rate_open());
        if late == Late::OtherRun {
            assert_eq!(
                resume.started_over.as_ref().map(|over| over.reason.code()),
                Some(refusal::JobReason::ResumeSettingsChanged.code())
            );
            assert!(asked, "{late:?}");
        } else {
            assert_eq!(resume.started_over, None, "{late:?}");
            assert!(pass.resume.is_some(), "{late:?}");
            assert!(!asked, "{late:?}");
            assert!(segments.iter().all(|path| path.exists()), "{late:?}");
        }
    }
}

/// A job resumed before the worker of its stopped run reported waits for that
/// report, and only for that one: another run's or another worker's changes
/// nothing. With what it found the next run goes on from the pieces; told
/// there is nothing, once its time passed or its worker left, it starts over.
#[tokio::test]
async fn a_job_resumed_before_its_stopped_run_reported_waits_for_that_report() {
    use crate::transcoding::jobs::plan::{FieldTreatment, FoundFields};
    use crate::transcoding::record::{FieldsOutcome, FilmRateOutcome};
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Then {
        Found,
        FoundNothing,
        TimePassed,
        WorkerLeft,
    }
    for then in [
        Then::Found,
        Then::FoundNothing,
        Then::TimePassed,
        Then::WorkerLeft,
    ] {
        let mut f = fixture();
        let scratch = tempfile::tempdir().expect("scratch");
        let file = f.media_file("flagged-film").await;
        {
            let mut files = f.files.store.lock().await;
            let source = &mut files[0].analysis_details;
            source.streams[0].codec = Some("mpeg2video".into());
            source.streams[0].metadata.nominal_frame_rate_fps = Some(30_000.0 / 1_001.0);
            source.streams[0].metadata.field_order = Some("progressive".into());
            source.duration_seconds = Some(1331.5);
        }
        let mut check_in = software_worker();
        check_in.ffmpeg.fork_level =
            Some(scryer_transcode_command::ForkLevel::DISC_AND_MENU_WORK.0);
        let (job, worker, segments) =
            running_with_pieces(&mut f, scratch.path(), &file, check_in.clone()).await;
        let run_id = f.job(&job.id).await.job_run_id.expect("a run");
        f.app
            .pause_job_run(&f.admin, &run_id)
            .await
            .expect("paused");
        f.app
            .resume_job_run(&f.admin, &run_id)
            .await
            .expect("resumed");
        let waits = async || {
            f.pass().await;
            let waiting = f.job(&job.id).await;
            assert_eq!(waiting.state, TranscodeJobState::Queued, "{then:?}");
            assert_eq!(waiting.run, 1, "{then:?}");
        };
        waits().await;

        let found = FoundFields {
            class: FieldsOutcome::SoftTelecine,
            treatment: FieldTreatment::FilmRate { first_frame_us: 0 },
            film_rate: Some(FilmRateOutcome::Applied),
        };
        for (other_worker, other_run) in [(worker.as_str(), 7), ("synthetic-other-worker", 1)] {
            f.app
                .transcode_stopped_pass_ended(other_worker, &job.id, other_run, None)
                .await
                .expect("ignored");
            waits().await;
        }
        let mut runs_on = worker.clone();
        match then {
            Then::Found | Then::FoundNothing => f
                .app
                .transcode_stopped_pass_ended(
                    &worker,
                    &job.id,
                    1,
                    (then == Then::Found).then_some(found),
                )
                .await
                .expect("taken"),
            Then::TimePassed => f
                .app
                .transcode_queue()
                .set_schedule_now(Utc::now() + chrono::Duration::hours(1)),
            Then::WorkerLeft => {
                f.link.disconnect(&worker);
                let capabilities = field_capabilities(&check_in);
                runs_on = f
                    .worker_reporting("Second", check_in.clone(), capabilities)
                    .await;
            }
        }
        f.pass().await;
        let running = f.job(&job.id).await;
        assert_eq!(running.state, TranscodeJobState::Running, "{then:?}");
        assert_eq!(running.run, 2, "{then:?}");
        assert_eq!(running.worker_id, Some(runs_on), "{then:?}");
        let resume = running.ledger.resume.as_ref().expect("the run's start");
        if then == Then::Found {
            assert_eq!(resume.started_over, None);
            assert!(segments.iter().all(|path| path.exists()));
        } else {
            assert!(resume.started_over.is_some(), "{then:?}");
        }
        // A report after the next run started changes nothing of it.
        f.app
            .transcode_stopped_pass_ended(&worker, &job.id, 1, Some(found))
            .await
            .expect("ignored");
        let after = f.job(&job.id).await;
        assert_eq!((after.state, after.run), (TranscodeJobState::Running, 2));
    }
}

/// A worker says it is paused in its next status, which may come after its
/// refusal: until then it is given nothing, and the job waits for it. The
/// status that says it takes work again gives the job out.
#[tokio::test]
async fn a_refusal_before_the_paused_status_makes_the_job_wait() {
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.link.started_on(&job.id), [(worker.clone(), 1)]);
    f.app
        .transcode_job_refused_by_worker(&worker, &job.id, TranscodeWorkerRefusal::Unavailable)
        .await
        .expect("handled");
    let waits = async || {
        f.pass().await;
        let waiting = f.job(&job.id).await;
        assert_eq!(waiting.state, TranscodeJobState::Queued);
        assert!(waiting.reason.is_none(), "{:?}", waiting.reason);
        assert_eq!(f.link.started_on(&job.id).len(), 1);
    };
    assert!(f.app.transcode_worker_paused(&worker));
    waits().await;

    // The status that says so.
    f.link.pause(&worker);
    f.app.transcode_worker_status_taken(&worker, true).await;
    waits().await;

    f.link.unpause(&worker);
    f.app.transcode_worker_status_taken(&worker, true).await;
    assert!(!f.app.transcode_worker_paused(&worker));
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
    assert_eq!(f.link.started_on(&job.id).len(), 2);
}

/// A worker that keeps refusing a job as unavailable and never says it is
/// paused fails it after a few times, not without end.
#[tokio::test]
async fn a_worker_that_refuses_without_end_and_is_not_paused_fails_the_job() {
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    for refusal in 1..=6 {
        f.pass().await;
        assert_eq!(f.link.started_on(&job.id).len(), refusal);
        f.app
            .transcode_job_refused_by_worker(&worker, &job.id, TranscodeWorkerRefusal::Unavailable)
            .await
            .expect("handled");
        f.app.transcode_worker_status_taken(&worker, true).await;
    }
    let ended = f.job(&job.id).await;
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::JobReason::WorkerRefused.code())
    );
}

/// A worker that is paused, or lets its work end before it stops, says the
/// same: the job it holds goes on there to its next run, and one it does not
/// hold waits, or goes to a worker that takes work. Neither fails.
#[tokio::test]
async fn an_ending_worker_keeps_what_it_holds_and_other_jobs_go_elsewhere() {
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Ending", software_worker()).await;
    let held = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.link.started_on(&held.id), [(worker.clone(), 1)]);
    f.link.pause(&worker);
    let other = f.queue(&f.media_file("file-b").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&held.id).await.state, TranscodeJobState::Running);
    assert_eq!(f.job(&other.id).await.state, TranscodeJobState::Queued);

    // The held job's next run goes to the same worker.
    let answer = f
        .app
        .transcode_pass_ended(
            &worker,
            &held.id,
            1,
            pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED"),
        )
        .await
        .expect("answered");
    assert!(
        matches!(answer, TranscodeRunAnswer::Start { run: 2, .. }),
        "{answer:?}"
    );
    let going_on = f.job(&held.id).await;
    assert_eq!(going_on.state, TranscodeJobState::Running);
    assert_eq!(going_on.worker_id.as_deref(), Some(worker.as_str()));

    // A second worker takes the job that waited, though it refuses it as one
    // that begins to end; a third then takes it.
    let second = f.worker("Second", software_worker()).await;
    f.pass().await;
    assert_eq!(f.link.started_on(&other.id), [(second.clone(), 1)]);
    f.app
        .transcode_job_refused_by_worker(&second, &other.id, TranscodeWorkerRefusal::Unavailable)
        .await
        .expect("handled");
    f.pass().await;
    assert_eq!(f.job(&other.id).await.state, TranscodeJobState::Queued);
    let third = f.worker("Third", software_worker()).await;
    f.pass().await;
    let moved = f.job(&other.id).await;
    assert_eq!(moved.state, TranscodeJobState::Running);
    assert_eq!(moved.worker_id, Some(third));
    assert_eq!(f.job(&held.id).await.state, TranscodeJobState::Running);
}

/// A worker that takes nothing new runs no trial and no comparison, whether
/// its status says so or only its refusal did.
#[tokio::test]
async fn a_paused_worker_runs_no_trial_and_no_comparison() {
    use crate::transcode_profiles::arguments_test;
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    let f = fixture();
    let worker = f.worker("Only", software_worker()).await;
    let profile_id = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("file-a").await;
    let profile = f
        .app
        .list_transcode_profiles(&f.admin)
        .await
        .expect("profiles")
        .into_iter()
        .find(|profile| profile.id == profile_id)
        .expect("profile");
    let compare = async || {
        f.app
            .start_transcode_comparison(
                &f.admin,
                crate::transcoding::compare::ComparisonRequest {
                    media_file_id: file.clone(),
                    profile: TranscodeProfileDraft {
                        name: String::new(),
                        kind: profile.kind,
                        level: profile.level,
                        video: profile.video.clone(),
                        audio: profile.audio.clone(),
                        expert: None,
                    },
                    start_seconds: 0.0,
                    machine: arguments_test::TestMachine::RemoteWorker(worker.clone()),
                },
            )
            .await
            .map(|_| ())
    };
    let busy = arguments_test::refusal::ArgumentsTestReason::MachineBusy.code();
    let refused = async || {
        assert_eq!(f.trial(&worker).await, Err(TrialUnavailable::BusyWithJob));
        let error = compare().await.expect_err("no comparison");
        assert_eq!(error.validation_reason(), Some(busy));
    };
    f.link.pause(&worker);
    refused().await;
    f.link.unpause(&worker);
    assert_eq!(f.trial(&worker).await, Ok(trial_passed()));

    f.app
        .transcode_job_refused_by_worker(
            &worker,
            "synthetic-job",
            TranscodeWorkerRefusal::Unavailable,
        )
        .await
        .expect("handled");
    refused().await;
    f.app.transcode_worker_status_taken(&worker, true).await;
    assert_eq!(f.trial(&worker).await, Ok(trial_passed()));
}

/// A status rings the dispatcher only when a worker that took nothing takes
/// work again.
#[tokio::test]
async fn a_worker_that_takes_work_again_wakes_the_dispatcher() {
    let f = fixture();
    let worker = f.worker("Only", software_worker()).await;
    let queue = f.app.transcode_queue();
    while queue.take_ring().await {}
    f.app.transcode_worker_status_taken(&worker, false).await;
    assert!(!queue.take_ring().await, "nothing waited for it");
    f.link.pause(&worker);
    f.app.transcode_worker_status_taken(&worker, false).await;
    f.app.transcode_worker_status_taken(&worker, true).await;
    assert!(!queue.take_ring().await, "it is paused still");
    f.link.unpause(&worker);
    f.app.transcode_worker_status_taken(&worker, true).await;
    assert!(queue.take_ring().await, "it takes work again");
}

/// A worker paused on its machine is given no job, and one that refuses a
/// job as it is paused does not fail it: the job waits until the worker is
/// resumed.
#[tokio::test]
async fn a_paused_worker_is_given_no_job_and_its_refusal_fails_none() {
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let worker = f.worker("Only", software_worker()).await;
    f.link.pause(&worker);
    let job = f.queue(&f.media_file("file-a").await, &profile).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Queued);
    assert!(f.started().is_empty());

    f.link.unpause(&worker);
    f.app.transcode_worker_status_taken(&worker, true).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
    assert_eq!(f.link.started_on(&job.id), [(worker.clone(), 1)]);

    // It was paused just as the job was given.
    f.link.pause(&worker);
    f.app
        .transcode_job_refused_by_worker(&worker, &job.id, TranscodeWorkerRefusal::Unavailable)
        .await
        .expect("handled");
    f.pass().await;
    let waiting = f.job(&job.id).await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert!(waiting.reason.is_none(), "{:?}", waiting.reason);
    assert_eq!(f.link.started_on(&job.id).len(), 1);

    f.link.unpause(&worker);
    f.app.transcode_worker_status_taken(&worker, true).await;
    f.pass().await;
    assert_eq!(f.job(&job.id).await.state, TranscodeJobState::Running);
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

/// A connected worker with one ready drive, and a disc read queued on it
/// as `read-job` for the optical import `optical-1`. Returns the worker.
async fn queue_disc_read(f: &Fixture) -> String {
    queue_disc_read_with(f, vec![scryer_domain::OpticalReaderKind::FreeMkv], vec![]).await
}

/// [`queue_disc_read`] with the read's `readers`, on a worker that reports
/// `reports` of its readers.
async fn queue_disc_read_with(
    f: &Fixture,
    readers: Vec<scryer_domain::OpticalReaderKind>,
    reports: Vec<scryer_transcode_link::checkin::Reader>,
) -> String {
    queue_disc_read_of(f, readers, reports, "ab".repeat(32)).await
}

/// A MakeMKV as a worker reports it: ready with its own registration, or
/// without one.
fn makemkv_reported(registered: bool) -> scryer_transcode_link::checkin::Reader {
    use scryer_transcode_link::checkin::{Reader, ReaderKind, ReaderMissing, Registration};
    Reader {
        kind: ReaderKind::MakeMkv,
        version: None,
        ready: registered,
        missing: if registered {
            ReaderMissing::None
        } else {
            ReaderMissing::Registration
        },
        registration: Some(if registered {
            Registration::Worker
        } else {
            Registration::None
        }),
        title_read: false,
        key_unused: false,
    }
}

/// [`queue_disc_read_with`] for the disc of `fingerprint`.
async fn queue_disc_read_of(
    f: &Fixture,
    readers: Vec<scryer_domain::OpticalReaderKind>,
    reports: Vec<scryer_transcode_link::checkin::Reader>,
    fingerprint: String,
) -> String {
    let file = crate::transcoding::jobs::OpticalReadFile {
        path: "BDMV/STREAM/00800.m2ts".into(),
        length: 6144,
    };
    queue_disc_read_into(f, readers, reports, fingerprint, "optical-1", file).await
}

/// [`queue_disc_read_of`] for the optical import `import`, of the one
/// stream file `file`.
async fn queue_disc_read_into(
    f: &Fixture,
    readers: Vec<scryer_domain::OpticalReaderKind>,
    reports: Vec<scryer_transcode_link::checkin::Reader>,
    fingerprint: String,
    import: &str,
    file: crate::transcoding::jobs::OpticalReadFile,
) -> String {
    queue_disc_read_as(f, reports, import, |worker| {
        crate::transcoding::jobs::OpticalRead::new(
            worker,
            "drive-1".into(),
            fingerprint,
            readers,
            vec![file],
        )
    })
    .await
}

/// [`queue_disc_read_into`] of what `read` makes for the worker.
async fn queue_disc_read_as(
    f: &Fixture,
    reports: Vec<scryer_transcode_link::checkin::Reader>,
    import: &str,
    read: impl FnOnce(String) -> crate::transcoding::jobs::OpticalRead,
) -> String {
    use scryer_transcode_link::checkin::{Drive, DriveState, OPTICAL_CONTRACT, Optical};
    let worker = f.worker("Drive", software_worker()).await;
    f.link
        .optical
        .lock()
        .unwrap()
        .push(crate::optical::inventory::OpticalWorker {
            worker_id: worker.clone(),
            name: "Drive".into(),
            off: false,
            started_at: None,
            optical: Some(Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: OPTICAL_CONTRACT,
                readers: reports,
                drives: vec![Drive {
                    id: "drive-1".into(),
                    generation: 4,
                    label: None,
                    formats: vec![],
                    disc_kind: None,
                    state: DriveState::Ready,
                }],
            }),
        });
    let now = Utc::now();
    let job = TranscodeJob {
        id: "read-job".into(),
        subject: crate::transcoding::jobs::TranscodeSubject::OpticalDisc {
            optical_import_id: import.into(),
        },
        title_id: "title-1".into(),
        facet: Some(scryer_domain::MediaFacet::Movie),
        episode_id: None,
        profile_id: String::new(),
        profile_revision: 0,
        executor: crate::transcoding::jobs::TranscodeExecutorKind::of(&worker),
        state: TranscodeJobState::Queued,
        worker_id: None,
        run: 0,
        failed_runs: 0,
        confirmed_segments: 0,
        plan: crate::transcoding::jobs::TranscodePlan::optical_read(),
        ledger: Default::default(),
        disc: None,
        optical: Some(read(worker.clone())),
        source_path: String::new(),
        source_size: 0,
        output_path: None,
        output_size: None,
        output_blake3: None,
        reason: None,
        reason_facts: Vec::new(),
        detail: None,
        failure: None,
        job_run_id: None,
        queued_by: Some(f.admin.id.clone()),
        queued_at: now,
        started_at: None,
        updated_at: now,
        finished_at: None,
        original: None,
        started_by: crate::JobTriggerSource::Manual,
        started_by_ref_id: Some(import.into()),
        placement_settle: false,
    };
    f.app.queue_optical_read_job(job).await.expect("queued");
    worker
}

/// The optical read runs the link gave `worker` for `read-job`, each with
/// the drive's generation.
fn disc_read_runs(f: &Fixture, worker: &str) -> Vec<(u32, u64)> {
    f.link
        .optical_started
        .lock()
        .unwrap()
        .iter()
        .filter(|(on, start)| on == worker && start.job_id == "read-job")
        .map(|(_, start)| (start.run, start.generation))
        .collect()
}

/// A disc read whose worker is lost is started again by Scryer at most
/// twice, each time as a new run on the same drive; when the worker is lost
/// a third time the read ends with the worker's loss.
#[tokio::test]
async fn a_lost_disc_read_starts_again_at_most_twice() {
    let f = fixture();
    let worker = queue_disc_read(&f).await;
    let runs = || disc_read_runs(&f, &worker);
    let queue = f.app.transcode_queue();
    queue.set_worker_away_limit(Duration::ZERO);

    f.pass().await;
    assert_eq!(runs(), [(1, 4)], "the operator's run");
    for run in 2..=3 {
        lose_run_to_absence(&f, &worker).await;
        let waiting = f.job("read-job").await;
        assert_eq!(waiting.state, TranscodeJobState::Queued);
        f.pass().await;
        let running = f.job("read-job").await;
        assert_eq!(
            (running.state, running.run),
            (TranscodeJobState::Running, run)
        );
        assert_eq!(runs().last(), Some(&(run, 4)));
    }
    lose_run_to_absence(&f, &worker).await;
    f.pass().await;
    let ended = f.job("read-job").await;
    assert!(
        !matches!(
            ended.state,
            TranscodeJobState::Queued | TranscodeJobState::Running
        ),
        "{:?}",
        ended.state
    );
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(crate::optical::refusal::OpticalReason::WorkerDisconnected.code())
    );
    assert_eq!(runs().len(), 3, "no fourth run");
}

/// A reader that fails once Scryer accepted a file of its run is followed
/// by one new run that starts at the next reader. A run with no file
/// accepted and an unregistered MakeMKV each end the read instead.
#[tokio::test]
async fn a_reader_failing_after_a_file_was_accepted_falls_back_in_a_new_run() {
    use crate::optical::refusal;
    use scryer_domain::OpticalReaderKind::{FreeMkv, MakeMkv};
    let both = vec![FreeMkv, MakeMkv];
    let registered = vec![makemkv_reported(true)];
    let accept = |f: &Fixture, worker: String, run: u32| {
        let app = f.app.clone();
        async move {
            assert!(
                app.record_transcode_piece(
                    &worker,
                    "read-job",
                    TranscodePiece {
                        run,
                        segment: Some(0),
                        path: format!("/synthetic-scratch/r{run}-00800.m2ts"),
                        size: 6144,
                        crc: None,
                        item: None,
                        blake3: None,
                    },
                )
                .await
                .expect("recorded")
            );
        }
    };
    let end = |f: &Fixture,
               worker: String,
               run: u32,
               code: &'static str,
               reason: refusal::PassReason,
               reader| {
        let app = f.app.clone();
        async move {
            app.optical_read_pass_ended(
                &worker,
                "read-job",
                run,
                pass_end(TranscodePassOutcome::Failed, code),
                Some(reason),
                &scryer_domain::OpticalReadReport {
                    evidence: None,
                    reader: None,
                    tried: vec![scryer_domain::OpticalReaderTried {
                        reader,
                        end: Some(reason.code().into()),
                        cause: None,
                        read_bytes: None,
                        total_bytes: None,
                    }],
                    unreadable: Vec::new(),
                    hashes_unverified: false,
                    detail: None,
                    cause: None,
                    titles: Vec::new(),
                    held: None,
                },
                None,
            )
            .await
            .expect("answered")
        }
    };
    let started_readers = |f: &Fixture| -> Vec<Vec<scryer_domain::OpticalReaderKind>> {
        f.link
            .optical_started
            .lock()
            .unwrap()
            .iter()
            .filter(|(_, start)| start.job_id == "read-job")
            .map(|(_, start)| start.readers.clone())
            .collect()
    };

    // FreeMKV cannot open the disc after a file was accepted: MakeMKV runs
    // next, alone; its own failure ends the read.
    let with_imports = || {
        let mut f = fixture();
        let imports = Arc::new(TrackingImportRepo::default());
        f.app = f
            .app
            .with_test_overrides(|services| services.with_imports(imports.clone()));
        f
    };
    let f = with_imports();
    let worker = queue_disc_read_with(&f, both.clone(), registered.clone()).await;
    f.pass().await;
    accept(&f, worker.clone(), 1).await;
    end(
        &f,
        worker.clone(),
        1,
        "PASS_READER_CANNOT_OPEN",
        refusal::PassReason::ReaderCannotOpen,
        FreeMkv,
    )
    .await;
    let waiting = f.job("read-job").await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.optical.as_ref().unwrap().readers, [MakeMkv]);
    f.pass().await;
    assert_eq!(started_readers(&f), [both.clone(), vec![MakeMkv]]);
    assert_eq!(disc_read_runs(&f, &worker).last(), Some(&(2, 4)));
    accept(&f, worker.clone(), 2).await;
    end(
        &f,
        worker.clone(),
        2,
        "PASS_READER_CANNOT_OPEN",
        refusal::PassReason::ReaderCannotOpen,
        MakeMkv,
    )
    .await;
    let ended = f.job("read-job").await;
    assert_eq!(
        (
            ended.state,
            ended.reason.as_ref().map(|reason| reason.code())
        ),
        (
            TranscodeJobState::Failed,
            Some(refusal::OpticalReason::ReaderCannotOpen.code())
        )
    );
    assert_eq!(ended.optical.expect("a read").failed_attempts, 0);
    f.pass().await;
    assert_eq!(started_readers(&f).len(), 2, "no third run");

    // The worker could not start MakeMKV, so the reader that failed is
    // FreeMKV, and MakeMKV is not asked for again.
    let f = with_imports();
    let worker = queue_disc_read_with(&f, both.clone(), registered.clone()).await;
    f.pass().await;
    accept(&f, worker.clone(), 1).await;
    let reason = refusal::PassReason::ReaderCannotOpen;
    f.app
        .optical_read_pass_ended(
            &worker,
            "read-job",
            1,
            pass_end(TranscodePassOutcome::Failed, "PASS_READER_CANNOT_OPEN"),
            Some(reason),
            &scryer_domain::OpticalReadReport {
                tried: vec![
                    scryer_domain::OpticalReaderTried {
                        reader: FreeMkv,
                        end: Some(reason.code().into()),
                        cause: None,
                        read_bytes: None,
                        total_bytes: None,
                    },
                    scryer_domain::OpticalReaderTried {
                        reader: MakeMkv,
                        end: Some(
                            refusal::OpticalReason::ReaderRegistrationRequired
                                .code()
                                .into(),
                        ),
                        cause: Some(scryer_domain::OpticalReadCause::new(
                            scryer_domain::OpticalReadCauseKind::ReaderNotStarted,
                        )),
                        read_bytes: None,
                        total_bytes: None,
                    },
                ],
                ..Default::default()
            },
            None,
        )
        .await
        .expect("answered");
    let ended = f.job("read-job").await;
    assert_eq!(
        (
            ended.state,
            ended.reason.as_ref().map(|reason| reason.code())
        ),
        (
            TranscodeJobState::Failed,
            Some(refusal::OpticalReason::ReaderCannotOpen.code())
        )
    );
    f.pass().await;
    assert_eq!(started_readers(&f), std::slice::from_ref(&both));

    // The drive refused MakeMKV's authentication after a file was
    // accepted: FreeMKV, after it in the list, runs next with key files.
    let f = with_imports();
    let worker = queue_disc_read_with(&f, vec![MakeMkv, FreeMkv], registered.clone()).await;
    f.pass().await;
    accept(&f, worker.clone(), 1).await;
    end(
        &f,
        worker.clone(),
        1,
        "PASS_READER_AUTH_REFUSED",
        refusal::PassReason::ReaderAuthRefused,
        MakeMkv,
    )
    .await;
    let waiting = f.job("read-job").await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(waiting.optical.as_ref().unwrap().readers, [FreeMkv]);
    // With no reader after it, a refused authentication ends the read
    // with its own reason.
    let f = with_imports();
    let worker = queue_disc_read_with(&f, both.clone(), registered.clone()).await;
    f.pass().await;
    accept(&f, worker.clone(), 1).await;
    end(
        &f,
        worker.clone(),
        1,
        "PASS_READER_AUTH_REFUSED",
        refusal::PassReason::ReaderAuthRefused,
        MakeMkv,
    )
    .await;
    let ended = f.job("read-job").await;
    assert_eq!(
        (
            ended.state,
            ended.reason.as_ref().map(|reason| reason.code())
        ),
        (
            TranscodeJobState::Failed,
            Some(refusal::OpticalReason::ReaderAuthRefused.code())
        )
    );

    // No fallback: nothing accepted yet (the worker would have moved on by
    // itself), or MakeMKV without its registration.
    for (accepted, code, reason, reports) in [
        (
            false,
            "PASS_READER_CANNOT_OPEN",
            refusal::PassReason::ReaderCannotOpen,
            registered.clone(),
        ),
        (
            true,
            "PASS_READER_CANNOT_OPEN",
            refusal::PassReason::ReaderCannotOpen,
            vec![makemkv_reported(false)],
        ),
    ] {
        let f = with_imports();
        let worker = queue_disc_read_with(&f, both.clone(), reports).await;
        f.pass().await;
        if accepted {
            accept(&f, worker.clone(), 1).await;
        }
        end(&f, worker.clone(), 1, code, reason, FreeMkv).await;
        let ended = f.job("read-job").await;
        assert_eq!(
            (
                ended.state,
                ended.reason.as_ref().map(|reason| reason.code())
            ),
            (TranscodeJobState::Failed, Some(reason.code())),
            "{code}"
        );
        f.pass().await;
        assert_eq!(started_readers(&f).len(), 1, "{code}: no new run");
    }
}

/// A title stands where its copy's job does, from the queue's memory; its
/// import adds its titles up, and each move of a copy announces the import.
#[tokio::test]
async fn an_imports_progress_follows_its_titles_copies() {
    use crate::optical::{OpticalImportOverall, OpticalTitleStage};
    use scryer_domain::{DiscImportTitle, DiscImportTitleState, OpticalImport, OpticalReadPhase};
    let mut d = disc_fixture(2).await;
    d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    let import_id = d.job.subject.import_id().expect("import").to_string();
    let now = Utc::now();
    d.imports.optical_rows.lock().await.push(OpticalImport {
        read_phase: OpticalReadPhase::Ready,
        selection_phase: scryer_domain::OpticalSelectionPhase::Confirmed,
        import_id: Some(import_id.clone()),
        ..OpticalImport::navigating(
            "optical-progress".into(),
            d.f.admin.id.clone(),
            d.worker.clone(),
            "drive-1".into(),
            now + chrono::Duration::days(1),
        )
    });
    let title = |id: &str, state, job: Option<&str>| DiscImportTitle {
        state,
        job_id: job.map(str::to_string),
        ..DiscImportTitle::pending(
            import_id.clone(),
            scryer_domain::OpticalSelectedTitle {
                disc_title_id: id.into(),
                episode_ids: Vec::new(),
            },
            now,
        )
    };
    d.imports.disc_titles.lock().await.extend([
        title("00800", DiscImportTitleState::Running, Some(&d.job.id)),
        title("00801", DiscImportTitleState::Running, Some("ended-job")),
        title("00802", DiscImportTitleState::Placed, Some("placed-job")),
    ]);
    let stages = || async {
        d.f.app
            .optical_import_titles(
                &d.f.admin,
                "optical-progress",
                crate::optical::OpticalImportTitleParts {
                    progress: true,
                    ..Default::default()
                },
            )
            .await
            .expect("read")
            .into_iter()
            .map(|title| title.progress.expect("asked for"))
            .collect::<Vec<_>>()
    };
    let mut changed =
        d.f.app
            .runtime
            .events
            .optical_import_changed_broadcast
            .subscribe();

    let queued = stages().await;
    assert_eq!(
        queued.iter().map(|title| title.stage).collect::<Vec<_>>(),
        [
            OpticalTitleStage::Queued,
            OpticalTitleStage::Queued,
            OpticalTitleStage::Placed
        ]
    );
    assert_eq!(queued[0].copy, None, "nothing ran yet");
    assert!(changed.try_recv().is_err(), "reading announces nothing");

    d.f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    assert_eq!(
        changed.try_recv().expect("the copy started").id,
        "optical-progress"
    );
    while changed.try_recv().is_ok() {}
    let run = d.f.job(&d.job.id).await.run;
    d.f.app
        .transcode_job_encoded_progress(&d.worker, &d.job.id, run, 0)
        .await;
    assert!(changed.try_recv().is_ok(), "its progress is announced");
    d.f.app
        .transcode_job_encoded_progress(&d.worker, &d.job.id, run, 0)
        .await;
    assert!(changed.try_recv().is_err(), "at a bounded rate");
    let copying = stages().await;
    assert_eq!(copying[0].stage, OpticalTitleStage::Copying);
    assert_eq!(
        copying[0].copy.as_ref().map(|copy| (copy.done, copy.total)),
        Some((Some(0), Some(2)))
    );

    let row = d.imports.optical_rows.lock().await[0].clone();
    let progress =
        d.f.app
            .optical_import_progress(std::slice::from_ref(&row))
            .await
            .expect("read");
    let progress = &progress["optical-progress"];
    assert_eq!(progress.overall, OpticalImportOverall::Running);
    assert_eq!(
        progress.stages,
        [
            (OpticalTitleStage::Queued, 1),
            (OpticalTitleStage::Copying, 1),
            (OpticalTitleStage::Placed, 1)
        ]
    );
    let plain =
        d.f.app
            .optical_import_titles(&d.f.admin, "optical-progress", Default::default())
            .await
            .expect("read");
    assert!(plain.iter().all(|title| title.progress.is_none()));
}

/// Each play item is copied by a run that counts from the item's start; the
/// title's progress goes on from the items before it.
#[tokio::test]
async fn a_disc_titles_copy_progress_goes_on_from_one_item_to_the_next() {
    let mut d = disc_fixture(3).await;
    d.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
    for item in 0..2 {
        d.copy_item(&d.f.app, item).await;
        d.appended(item as u32 + 1).await;
    }
    d.f.app
        .transcode_dispatch_pass()
        .await
        .expect("dispatch pass");
    let run = d.f.job(&d.job.id).await.run;
    d.f.app
        .transcode_job_encoded_progress(&d.worker, &d.job.id, run, 0)
        .await;
    let standing =
        d.f.app
            .transcode_job_standings(&[d.job.id.as_str()])
            .await
            .remove(&d.job.id)
            .expect("open");
    let progress = standing.progress.expect("runs");
    assert_eq!((progress.done, progress.total), (Some(2), Some(3)));
}

/// A cancelled import's copy jobs end in one write, whatever their number,
/// and another import's copy is left running.
#[tokio::test]
async fn an_imports_copy_jobs_are_cancelled_in_one_write() {
    let d = disc_fixture(2).await;
    let profile = d.f.job(&d.job.id).await.profile_id.clone();
    let profile = d.f.stored_profile(&profile).await;
    let queue = |import: &str, title: &str| {
        let mut disc = synthetic_disc(d.disc_dir.path(), 2);
        disc.title_id = title.to_string();
        let app = d.f.app.clone();
        let (import, profile) = (import.to_string(), profile.clone());
        async move {
            app.queue_disc_import_job(
                crate::transcoding::jobs::DiscImportJob {
                    import_id: import,
                    title_id: "title-synthetic".to_string(),
                    facet: None,
                    disc,
                    sole_copy: false,
                    delivered: None,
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
            .expect("queued")
        }
    };
    let mut cancelled = vec![d.job.clone()];
    for title in ["00801", "00802"] {
        cancelled.push(queue("import-synthetic", title).await);
    }
    let other = queue("import-other", "00800").await;

    let writes = d.f.jobs.writes();
    d.f.app
        .cancel_disc_import_jobs_now("import-synthetic")
        .await
        .expect("cancelled");
    assert_eq!(d.f.jobs.writes(), writes + 1, "one write ends them all");
    for job in &cancelled {
        assert_eq!(d.f.job(&job.id).await.state, TranscodeJobState::Cancelled);
    }
    assert_eq!(d.f.job(&other.id).await.state, TranscodeJobState::Queued);
}

/// Every attempt of `read-job` but the running one failed.
async fn at_the_last_attempt(f: &mut Fixture) {
    let mut job = f.job("read-job").await;
    job.optical.as_mut().expect("a read").failed_attempts =
        scryer_domain::MOST_OPTICAL_READ_ATTEMPTS - 1;
    f.jobs.update(&job, None).await.expect("stored");
    f.app = restarted(f);
}

/// The last attempt's drive read error or hash mismatch ends the read with
/// its own reason, as the import's attention, and Scryer starts no new run
/// of its own: the operator may start the read again.
#[tokio::test]
async fn a_last_drive_read_error_or_hash_mismatch_leaves_the_read_to_the_operator() {
    use crate::optical::refusal;
    for (code, reason) in [
        (
            "PASS_READER_READ_ERROR",
            refusal::PassReason::DriveReadError,
        ),
        (
            "PASS_READER_HASH_MISMATCH",
            refusal::PassReason::ReadHashMismatch,
        ),
    ] {
        let mut f = fixture();
        let imports = Arc::new(TrackingImportRepo::default());
        f.app = f
            .app
            .with_test_overrides(|services| services.with_imports(imports.clone()));
        let worker = queue_disc_read(&f).await;
        f.pass().await;
        assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
        at_the_last_attempt(&mut f).await;
        // The worker's words are longer than Scryer keeps: their end is kept.
        let said = format!("{}\nMakeMKV ended {code}", "x".repeat(8192));
        let mut end = pass_end(TranscodePassOutcome::Failed, code);
        end.detail = said.clone();
        let answer = f
            .app
            .optical_read_pass_ended(
                &worker,
                "read-job",
                1,
                end,
                Some(reason),
                &scryer_domain::OpticalReadReport {
                    evidence: None,
                    reader: None,
                    tried: vec![scryer_domain::OpticalReaderTried {
                        reader: scryer_domain::OpticalReaderKind::MakeMkv,
                        end: Some(reason.code().into()),
                        cause: None,
                        read_bytes: None,
                        total_bytes: None,
                    }],
                    unreadable: Vec::new(),
                    hashes_unverified: true,
                    detail: None,
                    cause: None,
                    titles: Vec::new(),
                    held: None,
                },
                None,
            )
            .await
            .expect("answered");
        assert!(matches!(answer, TranscodeRunAnswer::Drop { .. }), "{code}");
        let ended = f.job("read-job").await;
        assert_eq!(
            (
                ended.state,
                ended.reason.as_ref().map(|reason| reason.code())
            ),
            (TranscodeJobState::Failed, Some(reason.code())),
            "{code}"
        );
        let reports = imports.read_reports.lock().await.clone();
        assert_eq!(reports.len(), 1, "{code}");
        assert_eq!(reports[0].0, "read-job");
        assert!(reports[0].1.hashes_unverified, "{code}");
        assert_eq!(reports[0].1.tried[0].end.as_deref(), Some(reason.code()));
        let kept = reports[0].1.detail.clone().expect("the worker's words");
        assert!(kept.len() <= 4096 && said.ends_with(&kept), "{code}");
        assert_eq!(ended.detail.as_deref(), Some(kept.as_str()), "{code}");
        // Its run in Activity carries them beside the reason.
        assert_eq!(
            ended.reason_facts,
            [crate::RefusalFact::new(
                crate::optical::refusal::WORKER_SAID_FACT,
                kept
            )],
            "{code}"
        );
        f.pass().await;
        assert_eq!(
            disc_read_runs(&f, &worker).len(),
            1,
            "{code}: no run of Scryer's own"
        );
        let last = imports
            .optical_reads
            .lock()
            .await
            .last()
            .cloned()
            .expect("the import heard of the end");
        assert_eq!(
            (
                last.id.as_str(),
                last.state,
                last.read_phase,
                last.attention_code.as_deref(),
                last.release_reservation
            ),
            (
                "optical-1",
                scryer_domain::OpticalImportState::Open,
                scryer_domain::OpticalReadPhase::Paused,
                Some(reason.code()),
                true
            ),
            "{code}: a paused read the operator may start again"
        );
    }
}

#[tokio::test]
async fn an_operator_names_the_reader_of_a_disc_read_unless_it_cannot_read_it() {
    use crate::optical::refusal;
    use scryer_domain::{
        OpticalDiscType, OpticalImport, OpticalImportState, OpticalReadPhase, OpticalReaderKind,
    };
    use scryer_transcode_link::checkin::{
        OPTICAL_CONTRACT, Optical, Reader, ReaderKind, ReaderMissing,
    };
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let worker = f.worker("Drive", software_worker()).await;
    f.link
        .optical
        .lock()
        .unwrap()
        .push(crate::optical::inventory::OpticalWorker {
            worker_id: worker.clone(),
            name: "Drive".into(),
            off: false,
            started_at: None,
            optical: Some(Optical {
                menu_clips: false,
                menu_pages: false,
                resume_reads: false,
                hold_reads: false,
                early_previews: false,
                clip_ranges: false,
                title_builds: None,
                contract: OPTICAL_CONTRACT,
                readers: vec![
                    Reader {
                        kind: ReaderKind::FreeMkv,
                        version: None,
                        ready: true,
                        missing: ReaderMissing::None,
                        registration: None,
                        title_read: false,
                        key_unused: false,
                    },
                    Reader {
                        kind: ReaderKind::MakeMkv,
                        version: None,
                        ready: false,
                        missing: ReaderMissing::Registration,
                        registration: None,
                        title_read: false,
                        key_unused: false,
                    },
                ],
                drives: vec![],
            }),
        });
    let row = |id: &str, disc: OpticalDiscType, phase: OpticalReadPhase| OpticalImport {
        state: OpticalImportState::Open,
        read_phase: phase,
        disc_type: Some(disc),
        ..OpticalImport::navigating(
            id.into(),
            f.admin.id.clone(),
            worker.clone(),
            "drive-1".into(),
            Utc::now(),
        )
    };
    imports.optical_rows.lock().await.extend([
        row("dvd", OpticalDiscType::Dvd, OpticalReadPhase::None),
        row("bd", OpticalDiscType::BluRay, OpticalReadPhase::Failed),
        row("reading", OpticalDiscType::BluRay, OpticalReadPhase::Queued),
    ]);
    let refused = |id: &'static str, reader| {
        let app = f.app.clone();
        let admin = f.admin.clone();
        async move {
            app.select_optical_reader(&admin, id, reader)
                .await
                .expect_err("refused")
                .validation_reason()
        }
    };
    assert_eq!(
        refused("dvd", Some(OpticalReaderKind::MakeMkv)).await,
        Some(refusal::OpticalReason::ReaderRegistrationRequired.code())
    );
    assert_eq!(
        refused("bd", Some(OpticalReaderKind::MakeMkv)).await,
        Some(refusal::OpticalReason::ReaderRegistrationRequired.code())
    );
    assert_eq!(
        refused("reading", Some(OpticalReaderKind::FreeMkv)).await,
        Some(refusal::OpticalReason::ImportNotReady.code())
    );
    let chosen = f
        .app
        .select_optical_reader(&f.admin, "bd", Some(OpticalReaderKind::FreeMkv))
        .await
        .expect("chosen");
    assert_eq!(chosen.reader_choice, Some(OpticalReaderKind::FreeMkv));
    let cleared = f
        .app
        .select_optical_reader(&f.admin, "bd", None)
        .await
        .expect("cleared");
    assert_eq!(cleared.reader_choice, None);
    let dvd = f
        .app
        .select_optical_reader(&f.admin, "dvd", Some(OpticalReaderKind::FreeMkv))
        .await
        .expect("FreeMKV reads a DVD");
    assert_eq!(dvd.reader_choice, Some(OpticalReaderKind::FreeMkv));
    // Once the worker's MakeMKV is registered it reads the DVD too.
    for worker in f.link.optical.lock().unwrap().iter_mut() {
        for reader in &mut worker.optical.as_mut().expect("optical").readers {
            reader.ready = true;
            reader.missing = ReaderMissing::None;
        }
    }
    let dvd = f
        .app
        .select_optical_reader(&f.admin, "dvd", Some(OpticalReaderKind::MakeMkv))
        .await
        .expect("a registered MakeMKV reads a DVD");
    assert_eq!(dvd.reader_choice, Some(OpticalReaderKind::MakeMkv));

    // libdvdcss reads a DVD on a worker that reports it, and nothing else.
    let unavailable = Some(refusal::OpticalReason::ReaderUnavailable.code());
    let dvdcss = Some(OpticalReaderKind::DvdCss);
    assert_eq!(refused("dvd", dvdcss).await, unavailable);
    for worker in f.link.optical.lock().unwrap().iter_mut() {
        let optical = worker.optical.as_mut().expect("optical");
        optical.readers.push(Reader {
            kind: ReaderKind::DvdCss,
            version: None,
            ready: true,
            missing: ReaderMissing::None,
            registration: None,
            title_read: false,
            key_unused: false,
        });
    }
    assert_eq!(refused("bd", dvdcss).await, unavailable);
    let dvd = f
        .app
        .select_optical_reader(&f.admin, "dvd", dvdcss)
        .await
        .expect("libdvdcss reads a DVD");
    assert_eq!(dvd.reader_choice, dvdcss);

    // Denied: a caller who may resolve no imports. Wrong object: one who
    // may, for an import of no library yet that another user started.
    let mut member = test_user_with_app_permissions("member", AppPermissionMask::NONE);
    let choose = |caller: User| {
        let app = f.app.clone();
        async move {
            app.select_optical_reader(&caller, "dvd", None)
                .await
                .expect_err("refused")
        }
    };
    let denied = choose(member.clone()).await;
    assert!(
        matches!(denied, AppError::UnauthorizedReason { .. }),
        "{denied:?}"
    );
    member.authorization.default_library =
        scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage();
    let wrong = choose(member).await;
    assert_eq!(
        wrong.reason(),
        Some(refusal::OpticalReason::ImportNotFound.code())
    );
    let dvd = f.app.optical_import(&f.admin, "dvd").await.expect("read");
    assert_eq!(
        dvd.reader_choice, dvdcss,
        "a refused choice changes nothing"
    );
}

/// A run names libdvdcss only to a worker that reports it, which would refuse
/// the whole list otherwise, and MakeMKV only to one that reports it
/// registered. A read that names either alone has no other reader to go to.
#[tokio::test]
async fn a_run_names_only_readers_its_worker_reports_usable() {
    use scryer_domain::OpticalReaderKind::{DvdCss, FreeMkv, MakeMkv};
    use scryer_transcode_link::checkin::{Reader, ReaderKind, ReaderMissing};
    let reported = Reader {
        kind: ReaderKind::DvdCss,
        version: None,
        ready: true,
        missing: ReaderMissing::None,
        registration: None,
        title_read: false,
        key_unused: false,
    };
    let all = vec![DvdCss, MakeMkv, FreeMkv];
    let (registered, unregistered) = (makemkv_reported(true), makemkv_reported(false));
    for (listed, reports, sent) in [
        (
            all.clone(),
            vec![reported.clone(), registered.clone()],
            all.clone(),
        ),
        (all.clone(), vec![registered], vec![MakeMkv, FreeMkv]),
        (
            all,
            vec![reported.clone(), unregistered.clone()],
            vec![DvdCss, FreeMkv],
        ),
        (vec![MakeMkv, FreeMkv], vec![], vec![FreeMkv]),
        (vec![MakeMkv], vec![unregistered], vec![MakeMkv]),
        (vec![DvdCss], vec![reported], vec![DvdCss]),
        (vec![DvdCss], vec![], vec![DvdCss]),
    ] {
        let f = fixture();
        queue_disc_read_with(&f, listed, reports).await;
        f.pass().await;
        let started = f.link.optical_started.lock().unwrap();
        let [(_, start)] = started.as_slice() else {
            panic!("one run");
        };
        assert_eq!(start.readers, sent);
    }
}

/// A later run of the same read leaves MakeMKV out once its worker no longer
/// reports it registered, though the run before named it.
#[tokio::test]
async fn a_later_run_leaves_out_a_makemkv_that_lost_its_registration() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::OpticalReaderKind::{FreeMkv, MakeMkv};
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let listed = vec![MakeMkv, FreeMkv];
    let worker = queue_disc_read_with(&f, listed.clone(), vec![makemkv_reported(true)]).await;
    f.pass().await;
    for worker in f.link.optical.lock().unwrap().iter_mut() {
        worker.optical.as_mut().expect("optical").readers = vec![makemkv_reported(false)];
    }
    // No file came, so the whole list is tried again after a wait.
    let clock =
        |seconds: i64| chrono::DateTime::from_timestamp(1_900_000_000 + seconds, 0).unwrap();
    f.app.transcode_queue().set_schedule_now(clock(0));
    f.app
        .optical_read_pass_ended(
            &worker,
            "read-job",
            1,
            pass_end(TranscodePassOutcome::Failed, "PASS_READER_FAILED"),
            Some(PassReason::ReaderFailed),
            &scryer_domain::OpticalReadReport {
                tried: vec![scryer_domain::OpticalReaderTried {
                    reader: MakeMkv,
                    end: Some(PassReason::ReaderFailed.code().into()),
                    cause: None,
                    read_bytes: None,
                    total_bytes: None,
                }],
                ..Default::default()
            },
            None,
        )
        .await
        .expect("answered");
    f.app.transcode_queue().set_schedule_now(clock(60));
    f.pass().await;
    let started: Vec<_> = f
        .link
        .optical_started
        .lock()
        .unwrap()
        .iter()
        .map(|(_, start)| start.readers.clone())
        .collect();
    assert_eq!(started, [listed, vec![FreeMkv]]);
}

#[tokio::test]
async fn an_expired_copy_keeps_its_folder_while_a_title_is_still_copied_from_it() {
    use scryer_domain::{
        DiscImportTitle, DiscImportTitleState, OpticalImport, OpticalImportState, OpticalReadPhase,
    };
    const COPYING: &str = "6d1c7a52-1f0e-4c5a-9b1e-2a8f3c4d5e60";
    const DONE: &str = "7e2d8b63-2a1f-4d6b-8c2f-3b9a4d5e6f71";
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let lapsed = Utc::now() - chrono::Duration::days(scryer_domain::OPTICAL_COPY_LIFETIME_DAYS + 1);
    let row = |id: &str| OpticalImport {
        state: OpticalImportState::Open,
        read_phase: OpticalReadPhase::Ready,
        import_id: Some(format!("import-{id}")),
        expires_at: lapsed,
        ..OpticalImport::navigating(
            id.into(),
            f.admin.id.clone(),
            "worker".into(),
            format!("drive-{id}"),
            lapsed,
        )
    };
    imports
        .optical_rows
        .lock()
        .await
        .extend([row(COPYING), row(DONE)]);
    let title = |import: &str, state| DiscImportTitle {
        import_id: import.into(),
        disc_title_id: "00800".into(),
        episode_ids: Vec::new(),
        job_id: None,
        state,
        reason_code: None,
        reason_facts_json: None,
        unreadable_accepted: false,
        result_json: None,
        created_at: lapsed,
        updated_at: lapsed,
    };
    imports.disc_titles.lock().await.extend([
        title(&format!("import-{COPYING}"), DiscImportTitleState::Running),
        title(&format!("import-{DONE}"), DiscImportTitleState::Placed),
    ]);
    let optical = scratch.path().join("optical");
    for id in [COPYING, DONE] {
        let stream = optical.join(id).join("tree/BDMV/STREAM");
        std::fs::create_dir_all(&stream).unwrap();
        std::fs::write(stream.join("00800.m2ts"), b"disc").unwrap();
    }
    std::fs::write(optical.join("keep.txt"), b"keep").unwrap();
    std::fs::create_dir(scratch.path().join("job-1")).unwrap();
    std::fs::write(scratch.path().join("job-1/piece"), b"keep").unwrap();

    f.app.expire_optical_imports().await;

    assert!(!optical.join(DONE).exists(), "a copy no title needs goes");
    assert_eq!(
        std::fs::read(optical.join(COPYING).join("tree/BDMV/STREAM/00800.m2ts")).unwrap(),
        b"disc",
        "the folder a title still copies from stays"
    );
    assert_eq!(std::fs::read(optical.join("keep.txt")).unwrap(), b"keep");
    assert_eq!(
        std::fs::read(scratch.path().join("job-1/piece")).unwrap(),
        b"keep"
    );
    let rows = imports.optical_rows.lock().await;
    let state = |id: &str| rows.iter().find(|row| row.id == id).unwrap().state;
    assert_eq!(state(COPYING), OpticalImportState::Open);
    assert_eq!(state(DONE), OpticalImportState::Expired);
}

#[tokio::test]
async fn cancelling_an_optical_import_ends_its_titles_and_only_its_owner_or_an_administrator_may() {
    use scryer_domain::{
        DiscImportTitle, DiscImportTitleState, OpticalImport, OpticalImportState, OpticalReadPhase,
    };
    const ID: &str = "8f3e9c74-3b2a-4e7c-9d3a-4c0b5e6f7a82";
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let now = Utc::now();
    imports.optical_rows.lock().await.push(OpticalImport {
        read_phase: OpticalReadPhase::Ready,
        import_id: Some("import-cancel".into()),
        // Started in the member's library, so the member sees it.
        library_id: Some(scryer_domain::default_library_id_for_facet(
            &MediaFacet::Movie,
        )),
        ..OpticalImport::navigating(
            ID.into(),
            f.admin.id.clone(),
            "worker".into(),
            "drive".into(),
            now + chrono::Duration::days(1),
        )
    });
    let title = |id: &str, state| DiscImportTitle {
        state,
        ..DiscImportTitle::pending(
            "import-cancel".into(),
            scryer_domain::OpticalSelectedTitle {
                disc_title_id: id.into(),
                episode_ids: Vec::new(),
            },
            now,
        )
    };
    imports.disc_titles.lock().await.extend([
        title("00800", DiscImportTitleState::Pending),
        title("00801", DiscImportTitleState::Running),
        title("00802", DiscImportTitleState::Placed),
    ]);
    let optical = scratch.path().join("optical");
    let stream = optical.join(ID).join("tree/BDMV/STREAM");
    std::fs::create_dir_all(&stream).unwrap();
    std::fs::write(stream.join("00800.m2ts"), b"disc").unwrap();
    std::fs::write(optical.join("keep.txt"), b"keep").unwrap();

    let mut member = test_user_with_app_permissions("member", AppPermissionMask::NONE);
    member.authorization.libraries = [(
        scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage(),
    )]
    .into_iter()
    .collect();
    let mut administrator = test_user_with_app_permissions("root", AppPermissionMask::NONE);
    administrator.authorization = scryer_domain::UserAuthorization::full_admin();
    administrator.authorization.loaded = true;
    // The flag the API shows is the rule the cancel applies.
    let row = f
        .app
        .optical_import(&member, ID)
        .await
        .expect("the member sees it");
    let may_cancel = |viewer: crate::optical::OpticalImportViewer| viewer.may_cancel(&row);
    assert!(!may_cancel(
        f.app.optical_import_viewer(&member).await.unwrap()
    ));
    assert!(may_cancel(
        f.app.optical_import_viewer(&f.admin).await.unwrap()
    ));
    assert!(may_cancel(
        f.app.optical_import_viewer(&administrator).await.unwrap()
    ));
    let refused = f
        .app
        .cancel_optical_import(&member, ID)
        .await
        .expect_err("someone else's import");
    assert!(
        matches!(
            &refused,
            AppError::UnauthorizedReason { reason, .. }
                if *reason == crate::AuthorizationReason::ActionPermissionDenied.code()
        ),
        "{refused:?}"
    );
    assert!(
        stream.join("00800.m2ts").exists(),
        "a refused cancel keeps the read"
    );

    let cancelled = f
        .app
        .cancel_optical_import(&f.admin, ID)
        .await
        .expect("owner cancels");
    assert_eq!(cancelled.state, OpticalImportState::Cancelled);
    assert!(!optical.join(ID).exists(), "the import's folder goes");
    assert_eq!(std::fs::read(optical.join("keep.txt")).unwrap(), b"keep");
    let titles = imports.disc_titles.lock().await;
    let ended: Vec<_> = titles
        .iter()
        .map(|title| {
            (
                title.disc_title_id.as_str(),
                title.state,
                title.reason_code.as_deref(),
            )
        })
        .collect();
    assert_eq!(
        ended,
        [
            (
                "00800",
                DiscImportTitleState::Cancelled,
                Some(crate::optical::refusal::OpticalReason::ImportCancelled.code())
            ),
            (
                "00801",
                DiscImportTitleState::Cancelled,
                Some(crate::optical::refusal::OpticalReason::ImportCancelled.code())
            ),
            ("00802", DiscImportTitleState::Placed, None),
        ]
    );
}

#[tokio::test]
async fn one_title_of_a_read_disc_ending_announces_its_import_and_keeps_the_record_open() {
    use scryer_domain::{DiscImportTitle, DiscImportTitleState};
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let payload = crate::import::workflow::disc_import::OpticalImportPayload {
        optical_import_id: "optical-synthetic".into(),
        worker_id: "worker".into(),
        title_id: "title".into(),
        facet: scryer_domain::MediaFacet::Movie,
        quality_profile_id: "profile".into(),
        disc_type: Some(scryer_domain::OpticalDiscType::BluRay),
    };
    imports.records.lock().await.push(ImportRecord {
        import_type: ImportType::OpticalDisc,
        payload_json: serde_json::to_string(&payload).unwrap(),
        ..disc_import_record(ImportStatus::Running)
    });
    let now = Utc::now();
    let title = |id: &str, state| DiscImportTitle {
        state,
        ..DiscImportTitle::pending(
            "import-synthetic".into(),
            scryer_domain::OpticalSelectedTitle {
                disc_title_id: id.into(),
                episode_ids: Vec::new(),
            },
            now,
        )
    };
    imports.disc_titles.lock().await.extend([
        title("00800", DiscImportTitleState::Failed),
        title("00801", DiscImportTitleState::Running),
    ]);
    imports
        .optical_rows
        .lock()
        .await
        .push(scryer_domain::OpticalImport {
            import_id: Some("import-synthetic".into()),
            library_id: Some("movie_default_library".into()),
            ..scryer_domain::OpticalImport::navigating(
                "optical-synthetic".into(),
                "owner".into(),
                "worker".into(),
                "drive".into(),
                now,
            )
        });
    let mut changed = f
        .app
        .runtime
        .events
        .optical_import_changed_broadcast
        .subscribe();

    crate::import::workflow::disc_import::finish_optical_import(&f.app, "import-synthetic").await;

    assert_eq!(
        changed.try_recv().unwrap(),
        crate::optical::OpticalImportChanged {
            id: "optical-synthetic".into(),
            library_id: Some("movie_default_library".into()),
            created_by: "owner".into(),
        },
        "the change names who may see it"
    );
    assert!(changed.try_recv().is_err(), "one announcement");
    let records = imports.records.lock().await;
    assert_eq!(
        records[0].status,
        ImportStatus::Running,
        "a title still copies"
    );
}

#[tokio::test]
async fn an_optical_import_with_no_library_is_read_and_listed_to_its_owner_or_an_administrator() {
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let movies = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let resolver = |name: &str| {
        let mut user = test_user_with_app_permissions(name, AppPermissionMask::NONE);
        user.authorization.libraries = [(
            movies.clone(),
            scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage(),
        )]
        .into_iter()
        .collect();
        user
    };
    let (member, other) = (resolver("member"), resolver("other"));
    let mut admin = test_user_with_app_permissions("root", AppPermissionMask::NONE);
    admin.authorization = scryer_domain::UserAuthorization::full_admin();
    admin.authorization.loaded = true;
    let now = Utc::now();
    use scryer_domain::OpticalImport;
    let row = |id: &str, owner: &str, library: Option<&str>| OpticalImport {
        library_id: library.map(Into::into),
        ..OpticalImport::navigating(
            id.into(),
            owner.into(),
            "worker".into(),
            format!("drive-{id}"),
            now,
        )
    };
    imports.optical_rows.lock().await.extend([
        row("placed", &admin.id, Some(&movies)),
        row("members-own", &member.id, None),
        row("admins-own", &admin.id, None),
    ]);

    let read = |user: &User, id: &'static str| {
        let app = f.app.clone();
        let user = user.clone();
        async move { app.optical_import(&user, id).await.map(|row| row.id) }
    };
    let listed = |user: &User| {
        let app = f.app.clone();
        let user = user.clone();
        async move {
            let page = app
                .optical_imports(
                    &user,
                    None,
                    None,
                    &crate::optical::OpticalImportsFilter::default(),
                )
                .await
                .expect("the user resolves imports in a library");
            let mut ids: Vec<String> = page.items.into_iter().map(|row| row.id).collect();
            ids.sort();
            ids
        }
    };

    assert_eq!(read(&member, "members-own").await.unwrap(), "members-own");
    assert_eq!(read(&member, "placed").await.unwrap(), "placed");
    let refused = read(&member, "admins-own").await.unwrap_err();
    assert_eq!(
        refused.reason(),
        Some(crate::optical::refusal::OpticalReason::ImportNotFound.code()),
        "another user's unplaced import reads as no import at all"
    );
    assert!(read(&other, "members-own").await.is_err());
    for id in ["placed", "members-own", "admins-own"] {
        assert_eq!(read(&admin, id).await.unwrap(), id);
    }

    assert_eq!(listed(&member).await, ["members-own", "placed"]);
    assert_eq!(listed(&other).await, ["placed"]);
    assert_eq!(
        listed(&admin).await,
        ["admins-own", "members-own", "placed"]
    );
}

/// A file analysed before analyses named the container: its streams, no
/// container in the analysis, and the container its row records.
async fn file_analysed_before_container(f: &Fixture, id: &str, stored: Option<&str>) -> String {
    let mut details = analysed_source();
    details.revision = 3;
    details.container_format = None;
    f.files.store.lock().await.push(TitleMediaFile {
        id: id.to_string(),
        title_id: format!("title-of-{id}"),
        file_path: format!("/synthetic-library/{id}.mkv"),
        size_bytes: 4_000_000,
        container_format: stored.map(str::to_string),
        analysis_details: details,
        ..Default::default()
    });
    id.to_string()
}

#[tokio::test]
async fn a_file_analysed_before_containers_were_named_is_planned_by_its_stored_container() {
    use crate::transcoding::jobs::plan::PlannedSourceFormat;
    let f = fixture();
    let profile_id = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    file_analysed_before_container(&f, "synthetic-revision-three", Some("matroska")).await;

    let profile = f
        .app
        .list_transcode_profiles(&f.admin)
        .await
        .expect("profiles")
        .into_iter()
        .find(|profile| profile.id == profile_id)
        .expect("profile");
    let mut rule_file = f.files.store.lock().await[0].clone();
    rule_file.id = "synthetic-revision-three-mp4".to_string();
    rule_file.container_format = Some("mp4".to_string());
    let queued = f
        .app
        .queue_rule_transcode_jobs(
            std::slice::from_ref(&rule_file),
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
    assert_eq!(
        queued.queued,
        vec![rule_file.id.clone()],
        "{:?}",
        queued.refused
    );
    // Until its source is read again, as its job starts.
    let jobs = f.jobs.list_open(10).await.expect("jobs");
    assert_eq!(jobs[0].plan.source_format, PlannedSourceFormat::Mov);
}

#[tokio::test]
async fn an_optical_import_subscriber_sees_only_the_changes_its_permissions_allow() {
    use crate::optical::OpticalImportChanged;
    let f = fixture();
    let movies = scryer_domain::default_library_id_for_facet(&MediaFacet::Movie);
    let series = scryer_domain::default_library_id_for_facet(&MediaFacet::Series);
    let mut member = test_user_with_app_permissions("member", AppPermissionMask::NONE);
    member.authorization.libraries = [(
        movies.clone(),
        scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage(),
    )]
    .into_iter()
    .collect();
    let change = |id: &str, library_id: Option<&str>, created_by: &str| OpticalImportChanged {
        id: id.into(),
        library_id: library_id.map(Into::into),
        created_by: created_by.into(),
    };
    let mut admin = test_user_with_app_permissions("root", AppPermissionMask::NONE);
    admin.authorization = scryer_domain::UserAuthorization::full_admin();
    admin.authorization.loaded = true;
    let changes = [
        change("in-movies", Some(&movies), &admin.id),
        change("in-series", Some(&series), &member.id),
        change("members-own", None, &member.id),
        change("admins-own", None, &admin.id),
    ];

    let (_, member_filter) = f
        .app
        .subscribe_optical_import_changes(&member)
        .await
        .expect("the member resolves imports in movies");
    let (_, admin_filter) = f
        .app
        .subscribe_optical_import_changes(&admin)
        .await
        .expect("an administrator subscribes");
    let seen = |filter: &crate::optical::OpticalImportChangeFilter| -> Vec<&str> {
        changes
            .iter()
            .filter(|c| filter.passes(c))
            .map(|c| c.id.as_str())
            .collect()
    };
    assert_eq!(
        seen(&member_filter),
        ["in-movies", "members-own"],
        "a library change by its library, an unplaced one only when it is the member's own"
    );
    assert_eq!(
        seen(&admin_filter),
        ["in-movies", "in-series", "members-own", "admins-own"],
        "an administrator sees every library and every unplaced import"
    );

    let outsider = test_user_with_app_permissions("outsider", AppPermissionMask::NONE);
    assert!(
        f.app
            .subscribe_optical_import_changes(&outsider)
            .await
            .is_err(),
        "no library to resolve imports in: no subscription"
    );
}

/// The treatment a job's first pass found for an interlaced source is kept
/// on the job, and its next pass repeats it instead of sampling again.
#[tokio::test]
async fn a_jobs_later_pass_repeats_the_field_treatment_its_first_pass_found() {
    use crate::transcoding::jobs::plan::{FieldTreatment, FoundFields, PlannedFields};
    use crate::transcoding::record::FieldsOutcome;
    use scryer_transcode_command::Fields;

    let f = fixture();
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = f.media_file("telecined-film").await;
    {
        let mut files = f.files.store.lock().await;
        let source = &mut files[0].analysis_details;
        source.streams[0].codec = Some("mpeg2video".into());
        source.streams[0].metadata.bit_depth = Some(8);
        source.streams[0].metadata.field_order = Some("top_first".into());
        source.duration_seconds = Some(1331.5);
    }
    let check_in = software_worker();
    let capabilities = field_capabilities(&check_in);
    let worker = f.worker_reporting("Only", check_in, capabilities).await;
    let job = f.queue(&file, &profile).await;
    f.pass().await;

    let fields_of = |start: &TranscodeStart| {
        start
            .pass
            .video
            .as_ref()
            .and_then(|video| video.fields)
            .and_then(|fields| {
                crate::transcoding::jobs::pass_spec::pass_spec(&start.pass)
                    .video
                    .and_then(|video| video.fields)
                    .map(|spec| (fields, spec))
            })
    };
    let first = f.started();
    assert_eq!(first.len(), 1);
    assert_eq!(
        fields_of(&first[0]),
        Some((
            PlannedFields {
                film_rate: true,
                ..PlannedFields::sampled(1_331_500_000)
            },
            Fields::Measure {
                duration_us: 1_331_500_000,
                film_rate: true,
            }
        ))
    );

    let found = FoundFields {
        class: FieldsOutcome::HardTelecine,
        treatment: FieldTreatment::InverseTelecine {
            first_frame_us: 66_733,
        },
        film_rate: None,
    };
    let answer = f
        .app
        .transcode_pass_ended(
            &worker,
            &job.id,
            first[0].run,
            TranscodePassEnd {
                fields_found: Some(found),
                ..pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED")
            },
        )
        .await
        .expect("answered");
    let TranscodeRunAnswer::Start { pass, .. } = answer else {
        panic!("expected another run, got {answer:?}");
    };
    let next = TranscodeStart {
        job_id: job.id.clone(),
        run: first[0].run + 1,
        source: first[0].source.clone(),
        pass,
        mapped: None,
    };
    let carried = PlannedFields {
        film_rate: true,
        found: Some(found),
        ..PlannedFields::sampled(1_331_500_000)
    };
    assert_eq!(
        fields_of(&next),
        Some((
            carried,
            Fields::InverseTelecine {
                first_frame_us: 66_733
            }
        ))
    );
    let stored = f.job(&job.id).await;
    assert_eq!(
        stored.plan.video.as_ref().and_then(|video| video.fields),
        Some(carried)
    );

    // A later pass's own samples do not replace what the first found.
    f.app
        .transcode_pass_ended(
            &worker,
            &job.id,
            stored.run,
            TranscodePassEnd {
                fields_found: Some(FoundFields {
                    class: FieldsOutcome::Interlaced,
                    treatment: FieldTreatment::Deinterlace,
                    film_rate: None,
                }),
                ..pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED")
            },
        )
        .await
        .expect("answered");
    assert_eq!(
        f.job(&job.id)
            .await
            .plan
            .video
            .as_ref()
            .and_then(|video| video.fields),
        Some(carried)
    );
}

#[tokio::test]
async fn a_file_whose_container_nothing_names_is_still_refused() {
    let mut f = fixture();
    AtmosAnalyzer::install(&mut f).answers(SourceAnswer::Reads(AnalysisDetails {
        container_format: None,
        ..analysed_source()
    }));
    let profile = f.profile("Archive", TranscodeHardware::PreferGpu).await;
    let file = file_analysed_before_container(&f, "synthetic-no-container", None).await;
    let error = f
        .app
        .queue_transcode_job(&f.admin, &file, &profile)
        .await
        .expect_err("no container");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::JobReason::SourceFormatUnsupported.code())
    );
}

/// An open, read and confirmed optical import `id` in the Movie library,
/// its titles `titles` pending, its disc the one clip both titles of
/// [`crate::optical::titles::tests::disc`] play, stored and read whole.
#[cfg(feature = "runtime-media-analysis")]
async fn seed_read_disc(
    f: &Fixture,
    imports: &TrackingImportRepo,
    scratch: &std::path::Path,
    id: &str,
    reader: scryer_domain::OpticalReaderKind,
    titles: &[&str],
) {
    let (files, _) = crate::optical::titles::tests::disc();
    seed_read_disc_of(f, imports, scratch, id, reader, titles, &files).await;
}

/// [`seed_read_disc`] of the disc `files`, each path spelled as given in
/// the navigation and in the read's folder.
#[cfg(feature = "runtime-media-analysis")]
async fn seed_read_disc_of(
    f: &Fixture,
    imports: &TrackingImportRepo,
    scratch: &std::path::Path,
    id: &str,
    reader: scryer_domain::OpticalReaderKind,
    titles: &[&str],
    files: &[(&str, Vec<u8>)],
) {
    use crate::optical::folder;
    use crate::optical::titles::tests::frame;
    use scryer_domain::{DiscImportTitle, OpticalImport, OpticalReadPhase, OpticalSelectionPhase};
    let import = format!("import-{id}");
    folder::store_navigation_blocking(scratch, id, &frame(files)).unwrap();
    let tree = folder::import_folder(scratch, id)
        .unwrap()
        .join(folder::TREE_FOLDER);
    for (path, data) in files {
        let target = tree.join(path);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::write(target, data).unwrap();
    }
    let payload = crate::import::workflow::disc_import::OpticalImportPayload {
        optical_import_id: id.into(),
        worker_id: "worker".into(),
        title_id: "title-synthetic".into(),
        facet: scryer_domain::MediaFacet::Movie,
        quality_profile_id: "profile".into(),
        disc_type: Some(scryer_domain::OpticalDiscType::BluRay),
    };
    imports.records.lock().await.push(ImportRecord {
        id: import.clone(),
        import_type: ImportType::OpticalDisc,
        payload_json: serde_json::to_string(&payload).unwrap(),
        ..disc_import_record(ImportStatus::Running)
    });
    let now = Utc::now();
    imports.optical_rows.lock().await.push(OpticalImport {
        read_phase: OpticalReadPhase::Ready,
        selection_phase: OpticalSelectionPhase::Confirmed,
        import_id: Some(import.clone()),
        title_id: Some("title-synthetic".into()),
        library_id: Some(scryer_domain::default_library_id_for_facet(
            &MediaFacet::Movie,
        )),
        read_job_id: Some(format!("read-{id}")),
        reader_kind: Some(reader),
        ..OpticalImport::navigating(
            id.into(),
            f.admin.id.clone(),
            "worker".into(),
            format!("drive-{id}"),
            now + chrono::Duration::days(1),
        )
    });
    imports
        .disc_titles
        .lock()
        .await
        .extend(titles.iter().map(|title| {
            DiscImportTitle::pending(
                import.clone(),
                scryer_domain::OpticalSelectedTitle {
                    disc_title_id: (*title).into(),
                    episode_ids: Vec::new(),
                },
                now,
            )
        }));
}

/// Each title of import `import`: its id, state, reason and facts, and
/// whether its read was accepted.
#[cfg(feature = "runtime-media-analysis")]
async fn disc_title_holds(
    imports: &TrackingImportRepo,
    import: &str,
) -> Vec<(
    String,
    scryer_domain::DiscImportTitleState,
    Option<String>,
    Option<serde_json::Value>,
    bool,
)> {
    imports
        .disc_titles
        .lock()
        .await
        .iter()
        .filter(|title| title.import_id == import)
        .map(|title| {
            (
                title.disc_title_id.clone(),
                title.state,
                title.reason_code.clone(),
                title
                    .reason_facts_json
                    .as_deref()
                    .map(|json| serde_json::from_str(json).unwrap()),
                title.unreadable_accepted,
            )
        })
        .collect()
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_title_playing_an_unreadable_file_is_held_with_the_file_named_until_its_read_is_accepted()
{
    use crate::optical::refusal;
    use scryer_domain::{
        DiscImportTitleState::{Held, Pending},
        OpticalReaderKind, OpticalUnreadableFile,
    };
    const FREE: &str = "4a9c1e27-6b3d-4f8a-a1c5-0e7d2b9f3a61";
    const MAKE: &str = "5b0d2f38-7c4e-4a9b-b2d6-1f8e3c0a4b72";
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        FREE,
        OpticalReaderKind::FreeMkv,
        &["00001", "00002"],
    )
    .await;
    // The read delivered the clip both titles play with bytes it could not
    // read; the listing names it in its own case.
    imports.read_reports.lock().await.push((
        format!("read-{FREE}"),
        scryer_domain::OpticalReadReport {
            reader: Some(OpticalReaderKind::FreeMkv),
            unreadable: vec![OpticalUnreadableFile {
                path: "BDMV/STREAM/00001.m2ts".into(),
                bytes: Some(4096),
                doubt: scryer_domain::OpticalFileDoubt::Reported,
            }],
            ..Default::default()
        },
    ));

    f.app.queue_optical_titles_if_ready(FREE).await;

    let files = serde_json::json!({ "files": ["BDMV/STREAM/00001.m2ts"] });
    let held = |id: &str| {
        (
            id.to_string(),
            Held,
            Some(refusal::OpticalReason::DiscUnreadable.code().to_string()),
            Some(files.clone()),
            false,
        )
    };
    let import = format!("import-{FREE}");
    assert_eq!(
        disc_title_holds(&imports, &import).await,
        [held("00001"), held("00002")]
    );
    // The API names the files beside the code.
    let title = imports.disc_titles.lock().await[0].clone();
    let facts = crate::optical::disc_title_reason_facts(&title);
    assert_eq!(facts.len(), 1);
    assert_eq!(facts[0].key, refusal::FILES_FACT);

    // Accepting one title's read releases it alone to the import's flow,
    // which no longer holds it for the file; its library title is not in
    // this catalog, so it stays pending there.
    f.app
        .accept_optical_read(&f.admin, FREE, Some("00001"))
        .await
        .expect("the owner accepts the read");
    assert_eq!(
        disc_title_holds(&imports, &import).await,
        [
            ("00001".to_string(), Pending, None, None, true),
            held("00002"),
        ]
    );
    // Accepting it again changes nothing; a title that is neither held nor
    // accepted is refused.
    f.app
        .accept_optical_read(&f.admin, FREE, Some("00001"))
        .await
        .expect("accepted already");
    assert_eq!(
        disc_title_holds(&imports, &import).await,
        [
            ("00001".to_string(), Pending, None, None, true),
            held("00002"),
        ]
    );
    let refused = f
        .app
        .accept_optical_read(&f.admin, FREE, Some("00009"))
        .await
        .expect_err("no such hold");
    assert_eq!(
        refused.validation_reason(),
        Some(refusal::OpticalReason::ReadNotAcceptable.code())
    );
    // Trying the held title again does not get past its hold.
    imports.disc_titles.lock().await[1].state = scryer_domain::DiscImportTitleState::Pending;
    imports.disc_titles.lock().await[1].reason_code = None;
    imports.disc_titles.lock().await[1].reason_facts_json = None;
    f.app.queue_optical_titles_if_ready(FREE).await;
    assert_eq!(disc_title_holds(&imports, &import).await[1], held("00002"));

    // After a MakeMKV read, which cannot vouch for a file, every title is
    // held with all the files it plays, though no damage was reported.
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        MAKE,
        OpticalReaderKind::MakeMkv,
        &["00001"],
    )
    .await;
    f.app.queue_optical_titles_if_ready(MAKE).await;
    assert_eq!(
        disc_title_holds(&imports, &format!("import-{MAKE}")).await,
        [(
            "00001".to_string(),
            Held,
            Some(refusal::OpticalReason::ReadUnvouched.code().to_string()),
            Some(files.clone()),
            false,
        )]
    );
}

#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn only_a_caller_resolving_imports_in_the_titles_library_may_accept_a_read() {
    use scryer_domain::{DiscImportTitleState, OpticalReaderKind};
    const ID: &str = "6c1e3a49-8d5f-4b0c-93e7-2a9f4d1b5c83";
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        ID,
        OpticalReaderKind::MakeMkv,
        &["00001", "00002"],
    )
    .await;
    f.app.queue_optical_titles_if_ready(ID).await;
    let import = format!("import-{ID}");
    let held = || async {
        disc_title_holds(&imports, &import)
            .await
            .into_iter()
            .filter(|title| title.1 == DiscImportTitleState::Held)
            .count()
    };
    assert_eq!(held().await, 2);
    let member_of = |facet: MediaFacet| {
        let mut member = test_user_with_app_permissions("member", AppPermissionMask::NONE);
        member.authorization.libraries = [(
            scryer_domain::default_library_id_for_facet(&facet),
            scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage(),
        )]
        .into_iter()
        .collect();
        member
    };
    let mut viewer = test_user_with_app_permissions("viewer", AppPermissionMask::NONE);
    viewer.authorization.libraries = [(
        scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
        scryer_domain::LibraryPermissionMask::VIEW.normalized_for_storage(),
    )]
    .into_iter()
    .collect();

    // Denied: a caller who sees the library but may not resolve imports.
    let denied = f
        .app
        .accept_optical_read(&viewer, ID, None)
        .await
        .expect_err("no import resolving permission");
    assert!(
        matches!(
            denied,
            AppError::UnauthorizedReason { .. } | AppError::NotFoundReason { .. }
        ),
        "{denied:?}"
    );
    // Wrong object: resolving imports in another library.
    let wrong = f
        .app
        .accept_optical_read(&member_of(MediaFacet::Series), ID, None)
        .await
        .expect_err("another library's import");
    assert!(
        matches!(
            wrong,
            AppError::UnauthorizedReason { .. } | AppError::NotFoundReason { .. }
        ),
        "{wrong:?}"
    );
    assert_eq!(held().await, 2, "a refused accept releases nothing");

    // Allowed: resolving imports in the title's library, for every held
    // title at once.
    f.app
        .accept_optical_read(&member_of(MediaFacet::Movie), ID, None)
        .await
        .expect("the member accepts");
    assert_eq!(held().await, 0);
    assert!(
        disc_title_holds(&imports, &import)
            .await
            .iter()
            .all(|title| title.4),
        "both accepted"
    );
    // Asked again, as by a second click, nothing changes.
    f.app
        .accept_optical_read(&f.admin, ID, None)
        .await
        .expect("accepted already");
    assert_eq!(held().await, 0);
}

/// A navigation frame of a synthetic disc whose index file holds `marker`,
/// and its fingerprint in hex.
fn synthetic_disc_frame(marker: u8) -> (Vec<u8>, String) {
    let frame = crate::optical::folder::tests::frame(&[
        ("BDMV/STREAM/00800.m2ts", &[0; 6144][..]),
        ("BDMV/index.bdmv", &[marker; 16][..]),
    ]);
    let fingerprint = scryer_transcode_link::navigation::decode(&frame)
        .expect("frame")
        .fingerprint;
    let hex = blake3::Hash::from_bytes(fingerprint).to_hex().to_string();
    (frame, hex)
}

/// Put the drive of `queue_disc_read` at `generation` in `state`, with the
/// disc of `frame` when it holds one, and report it as the worker's
/// check-in would.
fn set_disc_drive(
    f: &Fixture,
    worker: &str,
    generation: u64,
    state: scryer_transcode_link::checkin::DriveState,
    frame: Option<Vec<u8>>,
) {
    for optical in f.link.optical.lock().unwrap().iter_mut() {
        if let Some(drive) = optical.optical.as_mut().and_then(|optical| {
            optical
                .drives
                .iter_mut()
                .find(|drive| drive.id == "drive-1")
        }) {
            drive.generation = generation;
            drive.state = state;
        }
    }
    if let Some(frame) = frame {
        f.link.navigation.lock().unwrap().insert(generation, frame);
    }
    f.app.transcode_optical_drives_reported(worker);
}

/// End run `run` of `read-job` with the disc's `reason`, after a file of
/// the run was accepted.
async fn end_read_with_disc_gone(
    f: &Fixture,
    worker: &str,
    run: u32,
    code: &str,
    reason: crate::optical::refusal::PassReason,
) {
    assert!(
        f.app
            .record_transcode_piece(
                worker,
                "read-job",
                TranscodePiece {
                    run,
                    segment: Some(0),
                    path: format!("/synthetic-scratch/r{run}-00800.m2ts"),
                    size: 6144,
                    crc: None,
                    item: None,
                    blake3: None,
                },
            )
            .await
            .expect("recorded")
    );
    let answer = f
        .app
        .optical_read_pass_ended(
            worker,
            "read-job",
            run,
            pass_end(TranscodePassOutcome::Failed, code),
            Some(reason),
            &scryer_domain::OpticalReadReport {
                evidence: None,
                reader: None,
                tried: vec![scryer_domain::OpticalReaderTried {
                    reader: scryer_domain::OpticalReaderKind::FreeMkv,
                    end: Some(reason.code().into()),
                    cause: None,
                    read_bytes: None,
                    total_bytes: None,
                }],
                unreadable: Vec::new(),
                hashes_unverified: false,
                detail: None,
                cause: None,
                titles: Vec::new(),
                held: None,
            },
            None,
        )
        .await
        .expect("answered");
    assert!(matches!(answer, TranscodeRunAnswer::Drop { .. }));
}

/// The hold of `read-job` once the check of its drive's disc ended with
/// `done`. The check runs beside the queue; this passes the queue as its
/// ring would and waits for the outcome, not for time.
async fn disc_hold_once(
    f: &Fixture,
    done: impl Fn(Option<crate::transcoding::jobs::DiscHold>) -> bool,
) -> Option<crate::transcoding::jobs::DiscHold> {
    tokio::time::timeout(Duration::from_secs(60), async {
        loop {
            let hold = f
                .job("read-job")
                .await
                .optical
                .and_then(|read| read.disc_hold);
            if done(hold) {
                return hold;
            }
            tokio::task::yield_now().await;
            f.pass().await;
        }
    })
    .await
    .expect("the disc was checked")
}

/// The import's last read change: its phase, attention code and whether
/// it gave back its space.
async fn last_read_change(
    imports: &TrackingImportRepo,
) -> (scryer_domain::OpticalReadPhase, Option<String>, bool) {
    let changes = imports.optical_reads.lock().await;
    let change = changes.last().expect("a change");
    (
        change.read_phase,
        change.attention_code.clone(),
        change.release_reservation,
    )
}

/// A read whose disc leaves the drive waits for it with its space kept.
/// An empty drive starts nothing; another disc put in is checked once,
/// is never read, and the import says why it still waits; the read's own
/// disc put back starts a new run at the drive's new generation. That run
/// is not one of the automatic ones.
#[tokio::test]
async fn a_read_whose_disc_was_removed_waits_and_starts_again_only_for_its_own_disc() {
    use crate::optical::refusal;
    use crate::transcoding::jobs::DiscHoldCause;
    use scryer_domain::OpticalReadPhase;
    use scryer_transcode_link::checkin::DriveState;
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let (own, fingerprint) = synthetic_disc_frame(1);
    let (other, _) = synthetic_disc_frame(2);
    let worker = queue_disc_read_of(
        &f,
        vec![scryer_domain::OpticalReaderKind::FreeMkv],
        vec![],
        fingerprint,
    )
    .await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);

    end_read_with_disc_gone(
        &f,
        &worker,
        1,
        "PASS_DISC_REMOVED",
        refusal::PassReason::DiscRemoved,
    )
    .await;
    let held = f.job("read-job").await;
    assert_eq!(held.state, TranscodeJobState::Queued);
    assert_eq!(
        held.optical
            .as_ref()
            .and_then(|read| read.disc_hold)
            .map(|hold| hold.cause),
        Some(DiscHoldCause::Removed)
    );
    assert_eq!(
        last_read_change(&imports).await,
        (
            OpticalReadPhase::HeldForDisc,
            Some(refusal::OpticalReason::DiscRemoved.code().into()),
            false
        )
    );

    // The drive is empty: nothing is checked or started.
    set_disc_drive(&f, &worker, 4, DriveState::Empty, None);
    f.pass().await;
    f.pass().await;
    assert!(f.link.navigations.lock().unwrap().is_empty());

    // Another disc: checked once, never read.
    set_disc_drive(&f, &worker, 5, DriveState::Ready, Some(other));
    f.pass().await;
    let hold = disc_hold_once(&f, |hold| {
        hold.is_some_and(|hold| hold.cause == DiscHoldCause::OtherDisc)
    })
    .await;
    assert_eq!(hold.map(|hold| hold.cause), Some(DiscHoldCause::OtherDisc));
    assert_eq!(
        last_read_change(&imports).await,
        (
            OpticalReadPhase::HeldForDisc,
            Some(refusal::OpticalReason::AnotherDiscInDrive.code().into()),
            false
        )
    );
    set_disc_drive(&f, &worker, 5, DriveState::Ready, None);
    f.pass().await;
    assert_eq!(*f.link.navigations.lock().unwrap(), [5]);
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);

    // Its own disc back: a new run at the new generation.
    set_disc_drive(&f, &worker, 6, DriveState::Ready, Some(own));
    f.pass().await;
    assert_eq!(disc_hold_once(&f, |hold| hold.is_none()).await, None);
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4), (2, 6)]);
    let running = f.job("read-job").await;
    assert_eq!(running.state, TranscodeJobState::Running);
    assert_eq!(running.optical.map(|read| read.disc_returns), Some(1));
    assert!(
        running.ledger.pieces.iter().all(|piece| piece.run == 2),
        "the files accepted before the disc left are not kept"
    );
}

/// A disc swapped for another during a run ends the run with nothing
/// placed: the read waits for its disc, and the other disc in the drive is
/// never read for it.
#[tokio::test]
async fn a_disc_swapped_during_a_read_places_nothing_and_another_disc_is_never_read() {
    use crate::optical::refusal;
    use crate::transcoding::jobs::DiscHoldCause;
    use scryer_domain::OpticalReadPhase;
    use scryer_transcode_link::checkin::DriveState;
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let (_, fingerprint) = synthetic_disc_frame(1);
    let (other, _) = synthetic_disc_frame(2);
    let worker = queue_disc_read_of(
        &f,
        vec![scryer_domain::OpticalReaderKind::FreeMkv],
        vec![],
        fingerprint,
    )
    .await;
    f.pass().await;
    set_disc_drive(&f, &worker, 5, DriveState::Ready, Some(other));
    end_read_with_disc_gone(
        &f,
        &worker,
        1,
        "PASS_DISC_CHANGED",
        refusal::PassReason::DiscChanged,
    )
    .await;
    let held = f.job("read-job").await;
    assert_eq!(held.state, TranscodeJobState::Queued);
    assert_eq!(
        held.optical
            .as_ref()
            .and_then(|read| read.disc_hold)
            .map(|hold| hold.cause),
        Some(DiscHoldCause::Changed)
    );
    assert!(
        !imports
            .optical_reads
            .lock()
            .await
            .iter()
            .any(|change| change.read_phase == OpticalReadPhase::Ready),
        "the import's read never became ready"
    );
    f.pass().await;
    let hold = disc_hold_once(&f, |hold| {
        hold.is_some_and(|hold| hold.cause == DiscHoldCause::OtherDisc)
    })
    .await;
    assert_eq!(hold.map(|hold| hold.cause), Some(DiscHoldCause::OtherDisc));
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    assert_eq!(
        last_read_change(&imports).await,
        (
            OpticalReadPhase::HeldForDisc,
            Some(refusal::OpticalReason::AnotherDiscInDrive.code().into()),
            false
        )
    );
}

/// Keep optical settings with eject after read set to `eject`.
async fn set_eject_after_read(f: &mut Fixture, eject: bool) {
    f.app.services.config.settings = Arc::new(StoredSettingsRepo::default());
    f.app
        .update_optical_settings(
            &f.admin,
            crate::optical::settings::OpticalSettings {
                enabled: true,
                eject_after_read: eject,
                ..Default::default()
            },
        )
        .await
        .expect("settings kept");
}

/// A fixture whose read of `read-job` ran once at the drive's generation 4,
/// with eject after read set to `eject`, and its import store.
async fn read_once_for_eject(eject: bool) -> (Fixture, Arc<TrackingImportRepo>, String) {
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    set_eject_after_read(&mut f, eject).await;
    imports
        .optical_rows
        .lock()
        .await
        .push(scryer_domain::OpticalImport {
            read_phase: scryer_domain::OpticalReadPhase::Ready,
            read_job_id: Some("read-of-the-row".into()),
            ..scryer_domain::OpticalImport::navigating(
                "optical-1".into(),
                f.admin.id.clone(),
                "worker".into(),
                "drive-1".into(),
                Utc::now() + chrono::Duration::days(1),
            )
        });
    let worker =
        queue_disc_read_with(&f, vec![scryer_domain::OpticalReaderKind::FreeMkv], vec![]).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    (f, imports, worker)
}

async fn eject_read_job(f: &Fixture) {
    let read = f.job("read-job").await.optical.expect("a read");
    assert_eq!(read.read_generation, Some(4));
    f.app
        .eject_disc_after_read(
            "optical-1",
            &read,
            &tokio_util::sync::CancellationToken::new(),
        )
        .await;
}

/// With eject after read on, the disc the read's files came from is
/// ejected once the read ends, and the import keeps that it was.
#[tokio::test]
async fn a_read_that_ended_ejects_its_own_disc_when_asked_to() {
    let (f, imports, _worker) = read_once_for_eject(true).await;
    eject_read_job(&f).await;
    assert_eq!(*f.link.ejects.lock().unwrap(), [("drive-1".to_string(), 4)]);
    assert_eq!(
        *imports.disc_ejects.lock().await,
        [(
            "optical-1".to_string(),
            scryer_domain::OpticalDiscEject::Ejected,
            None
        )]
    );
}

/// With eject after read off, nothing is ejected.
#[tokio::test]
async fn a_read_that_ended_keeps_its_disc_unless_asked_to_eject() {
    let (f, imports, _worker) = read_once_for_eject(false).await;
    eject_read_job(&f).await;
    assert!(f.link.ejects.lock().unwrap().is_empty());
    assert!(imports.disc_ejects.lock().await.is_empty());
}

/// The worker reports the drive free a moment after the read it ended:
/// the disc is ejected then.
#[tokio::test]
async fn an_eject_waits_for_the_worker_to_let_go_of_the_drive() {
    use scryer_transcode_link::checkin::DriveState;
    let (f, _imports, worker) = read_once_for_eject(true).await;
    set_disc_drive(&f, &worker, 4, DriveState::Reading, None);
    tokio::time::timeout(std::time::Duration::from_secs(60), async {
        tokio::join!(eject_read_job(&f), async {
            assert!(f.link.ejects.lock().unwrap().is_empty());
            set_disc_drive(&f, &worker, 4, DriveState::Ready, None);
            f.app.transcode_optical_drives_reported(&worker);
        });
    })
    .await
    .expect("the eject ends once the drive is free");
    assert_eq!(*f.link.ejects.lock().unwrap(), [("drive-1".to_string(), 4)]);
}

/// A drive that is being read, or holds another disc by now, is never
/// ejected for the read.
#[tokio::test(start_paused = true)]
async fn a_disc_is_never_ejected_while_its_drive_is_busy_or_holds_another_disc() {
    use scryer_transcode_link::checkin::DriveState;
    let (f, imports, worker) = read_once_for_eject(true).await;
    set_disc_drive(&f, &worker, 4, DriveState::Reading, None);
    eject_read_job(&f).await;
    set_disc_drive(&f, &worker, 5, DriveState::Ready, None);
    eject_read_job(&f).await;
    assert!(f.link.ejects.lock().unwrap().is_empty());
    assert!(imports.disc_ejects.lock().await.is_empty());
}

/// The operator ejecting a drive marks the import read from it as ejected
/// only when the disc is the one its files came from: another disc put in
/// since is ejected, and the import still says its own can be removed.
#[tokio::test]
async fn ejecting_a_drive_marks_only_the_import_its_disc_was_read_for() {
    use scryer_transcode_link::checkin::DriveState;
    let (f, imports, worker) = read_once_for_eject(false).await;
    {
        let mut rows = imports.optical_rows.lock().await;
        rows[0].worker_id = worker.clone();
        rows[0].read_job_id = Some("read-job".into());
    }
    let drive = f.app.optical_drives(&f.admin).await.expect("drives")[0]
        .id
        .clone();
    set_disc_drive(&f, &worker, 5, DriveState::Ready, None);
    f.app
        .eject_optical_disc(&f.admin, &drive)
        .await
        .expect("another disc is ejected");
    assert!(imports.disc_ejects.lock().await.is_empty());

    set_disc_drive(&f, &worker, 4, DriveState::Ready, None);
    f.app
        .eject_optical_disc(&f.admin, &drive)
        .await
        .expect("the import's disc is ejected");
    assert_eq!(
        *imports.disc_ejects.lock().await,
        [(
            "optical-1".to_string(),
            scryer_domain::OpticalDiscEject::Ejected,
            None
        )]
    );
}

/// An eject the worker refuses is kept on the import with its code; the
/// import goes on.
#[tokio::test]
async fn a_failed_eject_after_a_read_is_kept_with_its_code() {
    let (f, imports, _worker) = read_once_for_eject(true).await;
    let busy = scryer_domain::OpticalEjectCode::DriveBusy;
    *f.link.eject_refusal.lock().unwrap() = Some(busy);
    eject_read_job(&f).await;
    assert_eq!(
        *imports.disc_ejects.lock().await,
        [(
            "optical-1".to_string(),
            scryer_domain::OpticalDiscEject::Failed,
            Some(busy)
        )]
    );
}

/// Scryer stopping while the drive is not free yet keeps the disc in it,
/// and the import says the eject was not done.
#[tokio::test]
async fn an_eject_stopped_before_the_drive_was_free_is_kept_as_failed() {
    use scryer_transcode_link::checkin::DriveState;
    let (f, imports, worker) = read_once_for_eject(true).await;
    set_disc_drive(&f, &worker, 4, DriveState::Reading, None);
    let read = f.job("read-job").await.optical.expect("a read");
    let stop = tokio_util::sync::CancellationToken::new();
    stop.cancel();
    f.app.eject_disc_after_read("optical-1", &read, &stop).await;
    assert!(f.link.ejects.lock().unwrap().is_empty());
    assert_eq!(
        *imports.disc_ejects.lock().await,
        [(
            "optical-1".to_string(),
            scryer_domain::OpticalDiscEject::Failed,
            Some(scryer_domain::OpticalEjectCode::Failed)
        )]
    );
}

/// A reader that copies the disc on the worker before sending it, as
/// MakeMKV, says how far it has read while Scryer has received nothing:
/// the import shows that progress beside no bytes received, written no
/// more often than the bytes received are; the bytes received follow.
#[tokio::test]
async fn a_read_with_reader_progress_and_no_received_bytes_reports_that_progress() {
    use scryer_domain::{OpticalReadPhase, OpticalReaderPhase, OpticalReaderProgress};
    let said = |read, phase| OpticalReaderProgress::new(read, 8192, Some(phase));
    // The read has one reader, so it is the one that runs.
    let shown = |said: OpticalReaderProgress| {
        Some(said.by(Some(scryer_domain::OpticalReaderKind::MakeMkv)))
    };
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let worker =
        queue_disc_read_with(&f, vec![scryer_domain::OpticalReaderKind::MakeMkv], vec![]).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    let written = || async { imports.optical_reads.lock().await.clone() };
    let before = written().await.len();

    f.app
        .optical_reader_progress(
            &worker,
            "read-job",
            1,
            said(4096, OpticalReaderPhase::Reading),
        )
        .await;
    let changes = written().await;
    assert_eq!(changes.len(), before + 1, "the first progress is written");
    let last = changes.last().expect("a change");
    assert_eq!(last.read_phase, OpticalReadPhase::Reading);
    assert_eq!(last.received_bytes, 0);
    assert_eq!(
        last.reader_progress,
        shown(said(4096, OpticalReaderPhase::Reading))
    );

    // More progress within the minute is kept, not written.
    f.app
        .optical_reader_progress(
            &worker,
            "read-job",
            1,
            said(6144, OpticalReaderPhase::Reading),
        )
        .await;
    assert_eq!(written().await.len(), before + 1);
    // Progress for another run or worker is not taken.
    f.app
        .optical_reader_progress(
            &worker,
            "read-job",
            2,
            said(8192, OpticalReaderPhase::Finished),
        )
        .await;
    f.app
        .optical_reader_progress(
            "another-worker",
            "read-job",
            1,
            said(8192, OpticalReaderPhase::Finished),
        )
        .await;
    assert_eq!(written().await.len(), before + 1);
    // The reader ends short of its total: written at once.
    let finished = said(8000, OpticalReaderPhase::Finished);
    f.app
        .optical_reader_progress(&worker, "read-job", 1, finished)
        .await;
    let changes = written().await;
    assert_eq!(changes.len(), before + 2);
    assert_eq!(
        changes.last().expect("a change").reader_progress,
        shown(finished)
    );

    // The read ends: the reader's progress is cleared with its phase.
    assert!(
        f.app
            .record_transcode_piece(
                &worker,
                "read-job",
                TranscodePiece {
                    run: 1,
                    segment: Some(0),
                    path: "/synthetic-scratch/r1-00800.m2ts".into(),
                    size: 6144,
                    crc: None,
                    item: None,
                    blake3: None,
                },
            )
            .await
            .expect("recorded")
    );
    f.app
        .optical_read_pass_ended(
            &worker,
            "read-job",
            1,
            pass_end(TranscodePassOutcome::Failed, "PASS_DISC_REMOVED"),
            Some(crate::optical::refusal::PassReason::DiscRemoved),
            &scryer_domain::OpticalReadReport {
                evidence: None,
                reader: None,
                tried: vec![],
                unreadable: Vec::new(),
                hashes_unverified: false,
                detail: None,
                cause: None,
                titles: Vec::new(),
                held: None,
            },
            None,
        )
        .await
        .expect("answered");
    let changes = written().await;
    assert_eq!(
        changes.last().and_then(|change| change.reader_progress),
        None
    );
}

/// The bytes of a file on its way count as received before it is whole:
/// written at the same bounded rate as whole files, never twice once the
/// file is accepted, and only for the run and worker that read.
#[tokio::test]
async fn a_file_being_sent_counts_as_received_before_it_is_whole() {
    use scryer_domain::{OpticalReaderPhase, OpticalReaderProgress};
    let mut f = fixture();
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    let worker =
        queue_disc_read_with(&f, vec![scryer_domain::OpticalReaderKind::MakeMkv], vec![]).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    let received = || async {
        let reads = imports.optical_reads.lock().await;
        (
            reads.len(),
            reads.last().map_or(0, |read| read.received_bytes),
        )
    };
    let (before, _) = received().await;
    let arriving = |run, index, bytes| {
        f.app
            .optical_file_arriving(&worker, "read-job", run, index, bytes)
    };
    arriving(1, 0, 2048).await;
    assert_eq!(received().await, (before + 1, 2048));
    // Kept, not written: more within the minute, and less than is known.
    arriving(1, 0, 3072).await;
    arriving(1, 0, 1024).await;
    // Another run's, another worker's, and no file of the read.
    arriving(2, 0, 5120).await;
    arriving(1, 1, 5120).await;
    f.app
        .optical_file_arriving("another-worker", "read-job", 1, 0, 5120)
        .await;
    assert_eq!(received().await, (before + 1, 2048));
    // A change of the reader's phase is written, with what is here by then.
    let reader = |read, phase| {
        let said = OpticalReaderProgress::new(read, 8192, Some(phase));
        f.app.optical_reader_progress(&worker, "read-job", 1, said)
    };
    reader(8192, OpticalReaderPhase::Finished).await;
    assert_eq!(received().await, (before + 2, 3072));

    let piece = TranscodePiece {
        run: 1,
        segment: Some(0),
        path: "/synthetic-scratch/r1-00800.m2ts".into(),
        size: 6144,
        crc: None,
        item: None,
        blake3: None,
    };
    assert!(
        f.app
            .record_transcode_piece(&worker, "read-job", piece)
            .await
            .expect("recorded")
    );
    assert_eq!(received().await, (before + 3, 6144), "the first file");
    // Told late, after the file was accepted.
    arriving(1, 0, 4096).await;
    reader(4096, OpticalReaderPhase::Reading).await;
    assert_eq!(received().await, (before + 4, 6144));
}

/// A read that may use either reader names the one that runs from the moment
/// its worker is given it, when only one of them can: the only one the worker
/// reports ready. When both can, neither is named.
#[tokio::test]
async fn a_running_read_names_the_only_reader_that_can_run() {
    use scryer_domain::{OpticalReaderKind, OpticalReaderPhase, OpticalReaderProgress};
    use scryer_transcode_link::checkin::{Reader, ReaderKind, ReaderMissing, Registration};
    let reports = |free_ready| {
        [
            (ReaderKind::FreeMkv, free_ready),
            (ReaderKind::MakeMkv, true),
        ]
        .map(|(kind, ready)| Reader {
            kind,
            version: None,
            ready,
            missing: if ready {
                ReaderMissing::None
            } else {
                ReaderMissing::Executable
            },
            registration: (kind == ReaderKind::MakeMkv).then_some(Registration::Worker),
            title_read: false,
            key_unused: false,
        })
        .to_vec()
    };
    for (free_ready, named) in [(false, Some(OpticalReaderKind::MakeMkv)), (true, None)] {
        let mut f = fixture();
        let imports = Arc::new(TrackingImportRepo::default());
        f.app = f
            .app
            .with_test_overrides(|services| services.with_imports(imports.clone()));
        let both = vec![OpticalReaderKind::FreeMkv, OpticalReaderKind::MakeMkv];
        let worker = queue_disc_read_with(&f, both, reports(free_ready)).await;
        f.pass().await;
        let started = OpticalReaderProgress::new(0, 8192, Some(OpticalReaderPhase::Preparing));
        let given = imports
            .optical_reads
            .lock()
            .await
            .last()
            .expect("the read's start")
            .reader_progress
            .map(|given| (given.phase, given.reader));
        assert_eq!(
            given,
            named.map(|_| (OpticalReaderPhase::Preparing, named)),
            "as it was given"
        );
        f.app
            .optical_reader_progress(&worker, "read-job", 1, started)
            .await;
        let changes = imports.optical_reads.lock().await;
        let last = changes.last().expect("a change");
        assert_eq!(last.reader_progress, Some(started.by(named)));
    }
}

/// A confirmed import whose read runs as `read-job` with eject after read
/// on, for [`end_seeded_read`].
#[cfg(feature = "runtime-media-analysis")]
struct RunningRead {
    f: Fixture,
    imports: Arc<TrackingImportRepo>,
    scratch: tempfile::TempDir,
    worker: String,
    /// The disc's one stream file.
    clip: Vec<u8>,
}

#[cfg(feature = "runtime-media-analysis")]
const RUNNING_READ: &str = "7d2f4b5a-9e60-4c1d-84f8-3bafe52c6d94";

#[cfg(feature = "runtime-media-analysis")]
async fn running_read(reader: scryer_domain::OpticalReaderKind) -> RunningRead {
    running_read_leaving(reader, scryer_domain::OpticalDiscPlace::Scryer).await
}

/// [`running_read`] of a read that leaves its disc at `place`.
#[cfg(feature = "runtime-media-analysis")]
async fn running_read_leaving(
    reader: scryer_domain::OpticalReaderKind,
    place: scryer_domain::OpticalDiscPlace,
) -> RunningRead {
    let (disc, _) = crate::optical::titles::tests::disc();
    let titles = ["00001", "00002"];
    running_read_of(reader, place, &disc, &titles, "BDMV/STREAM/00001.m2ts", 0).await
}

/// [`running_read_leaving`] of the file `path` of the disc `files`, its
/// titles `titles` chosen and `inspected` bytes of it not sent.
#[cfg(feature = "runtime-media-analysis")]
async fn running_read_of(
    reader: scryer_domain::OpticalReaderKind,
    place: scryer_domain::OpticalDiscPlace,
    files: &[(&str, Vec<u8>)],
    titles: &[&str],
    path: &str,
    inspected: u64,
) -> RunningRead {
    use scryer_domain::OpticalReadPhase;
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    set_eject_after_read(&mut f, true).await;
    seed_read_disc_of(
        &f,
        &imports,
        scratch.path(),
        RUNNING_READ,
        reader,
        titles,
        files,
    )
    .await;
    {
        let mut rows = imports.optical_rows.lock().await;
        let row = rows.last_mut().expect("the import");
        row.read_phase = OpticalReadPhase::Queued;
        row.read_job_id = Some("read-job".into());
        row.reader_kind = None;
        row.disc_place.place = place;
    }
    let clip = files
        .iter()
        .find(|(name, _)| *name == path)
        .map(|(_, clip)| clip.clone())
        .expect("the clip");
    let file = crate::transcoding::jobs::OpticalReadFile {
        path: path.into(),
        length: clip.len() as u64,
    };
    let worker = queue_disc_read_as(&f, vec![], RUNNING_READ, |worker| {
        let mut read = crate::transcoding::jobs::OpticalRead::new(
            worker,
            "drive-1".into(),
            "ab".repeat(32),
            vec![reader],
            vec![file],
        );
        read.place = place;
        read.inspected_bytes = inspected;
        read
    })
    .await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    RunningRead {
        f,
        imports,
        scratch,
        worker,
        clip,
    }
}

#[cfg(feature = "runtime-media-analysis")]
impl RunningRead {
    /// Accept the read's one file, unless the disc delivered none.
    async fn accept_file(&self) {
        let from = self.scratch.path().join("r1-00001.m2ts");
        std::fs::write(&from, &self.clip).expect("the piece");
        assert!(
            self.f
                .app
                .record_transcode_piece(
                    &self.worker,
                    "read-job",
                    TranscodePiece {
                        run: 1,
                        segment: Some(0),
                        path: from.to_string_lossy().into_owned(),
                        size: self.clip.len() as u64,
                        crc: None,
                        item: Some(0),
                        blake3: None,
                    },
                )
                .await
                .expect("recorded")
        );
    }

    /// End the read's run with `reason` and `report`, and wait for what its
    /// end started.
    async fn end(
        &self,
        outcome: TranscodePassOutcome,
        code: &str,
        reason: Option<crate::optical::refusal::PassReason>,
        report: scryer_domain::OpticalReadReport,
    ) {
        self.f
            .app
            .optical_read_pass_ended(
                &self.worker,
                "read-job",
                1,
                pass_end(outcome, code),
                reason,
                &report,
                None,
            )
            .await
            .expect("answered");
        self.settled().await;
    }

    async fn settled(&self) {
        tokio::time::timeout(
            Duration::from_secs(60),
            self.f.app.transcode_queue().optical_tasks_ended(),
        )
        .await
        .expect("the read's tasks ended");
    }

    async fn release(&self) -> scryer_domain::OpticalDiscRelease {
        use crate::ImportRepository;
        self.imports
            .optical_import_summary(RUNNING_READ)
            .await
            .expect("read")
            .expect("the import")
            .disc_release()
    }

    fn ejected(&self) -> usize {
        self.f.link.ejects.lock().unwrap().len()
    }
}

/// What a whole disc's read received ends at the disc's total: the files
/// that came with the inspection count once the read brought anything.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_whole_read_ends_with_every_byte_of_the_disc_received() {
    use scryer_domain::{OpticalDiscPlace, OpticalReadReport, OpticalReaderKind};
    let (disc, _) = crate::optical::titles::tests::disc();
    let clip = "BDMV/STREAM/00001.m2ts";
    let total: usize = disc.iter().map(|(_, bytes)| bytes.len()).sum();
    let sent: usize = disc
        .iter()
        .filter(|(path, _)| *path == clip)
        .map(|(_, bytes)| bytes.len())
        .sum();
    assert!(sent < total);
    let reader = OpticalReaderKind::FreeMkv;
    let read = running_read_of(
        reader,
        OpticalDiscPlace::Scryer,
        &disc,
        &["00001"],
        clip,
        (total - sent) as u64,
    )
    .await;
    let received = || async {
        let changes = read.imports.optical_reads.lock().await;
        changes.last().map(|change| change.received_bytes)
    };
    assert_eq!(received().await, Some(0), "nothing came yet");
    read.accept_file().await;
    assert_eq!(received().await, Some(total as u64));
    read.end(
        TranscodePassOutcome::Done,
        "PASS_DONE",
        None,
        OpticalReadReport {
            reader: Some(reader),
            ..Default::default()
        },
    )
    .await;
    assert_eq!(received().await, Some(total as u64));
}

/// However a read ends whose worker looked at every title, each title is
/// judged by what was found of it: the used one whose check settled nothing
/// is held as unvouched, and one of the disc not used holds nothing.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_title_is_judged_by_its_evidence_however_the_read_ended() {
    use crate::media::disc_pieces::tests::{episode_cells, filler, title_of};
    use crate::optical::dvd_fixture::dvd_files;
    use crate::optical::refusal::{OpticalReason, PassReason};
    use scryer_domain::{
        DiscImportTitleState, OpticalDiscPlace, OpticalFileDoubt, OpticalReadEvidence,
        OpticalReadPhase, OpticalReadReport, OpticalReaderKind, OpticalTitleEvidence,
        OpticalTitleVerdict, OpticalUndecided, OpticalUnreadableFile,
    };
    let title = |id: &str, episode| {
        let cells = episode_cells(episode).into_iter().chain([filler()]);
        title_of(id, cells.collect())
    };
    let disc = dvd_files(&[title("1", 0), title("2", 1)]);
    let path = "VIDEO_TS/VTS_01_1.VOB";
    let reader = OpticalReaderKind::MakeMkv;
    let ends = [
        (TranscodePassOutcome::Done, "PASS_DONE", None),
        (
            TranscodePassOutcome::Failed,
            "PASS_DISC_UNREADABLE",
            Some(PassReason::DiscUnreadable),
        ),
    ];
    for (outcome, code, reason) in ends {
        for file_named in [false, true] {
            // Title 1 is the one whose check settled nothing.
            for (used, held) in [("1", true), ("2", false)] {
                let case = format!("{code} file named: {file_named} used: {used}");
                let read =
                    running_read_of(reader, OpticalDiscPlace::Scryer, &disc, &[used], path, 0)
                        .await;
                read.accept_file().await;
                let undecided = OpticalTitleEvidence::undecided(1, OpticalUndecided::Unknown);
                let vouched = OpticalTitleEvidence {
                    verdict: OpticalTitleVerdict::Vouched,
                    undecided: None,
                    ..OpticalTitleEvidence::undecided(2, OpticalUndecided::Unknown)
                };
                let report = OpticalReadReport {
                    reader: Some(reader),
                    unreadable: file_named
                        .then(|| OpticalUnreadableFile {
                            path: path.into(),
                            bytes: None,
                            doubt: OpticalFileDoubt::Unvouched,
                        })
                        .into_iter()
                        .collect(),
                    evidence: Some(OpticalReadEvidence {
                        titles: vec![undecided, vouched],
                        ..Default::default()
                    }),
                    ..Default::default()
                };
                read.end(outcome, code, reason, report).await;
                assert_eq!(
                    last_read_change(&read.imports).await.0,
                    OpticalReadPhase::Ready,
                    "{case}"
                );
                let titles: Vec<_> =
                    disc_title_holds(&read.imports, &format!("import-{RUNNING_READ}"))
                        .await
                        .into_iter()
                        .map(|(id, state, reason, _, _)| (id, state, reason))
                        .collect();
                let (state, reason) = if held {
                    let unvouched = OpticalReason::ReadUnvouched.code().to_string();
                    (DiscImportTitleState::Held, Some(unvouched))
                } else {
                    (DiscImportTitleState::Pending, None)
                };
                assert_eq!(titles, [(used.to_string(), state, reason)], "{case}");
            }
        }
    }
}

/// Before the titles are chosen, a read whose evidence leaves a title out
/// waits like one that says it does not know of it; one that vouches for
/// every title of the disc does not wait.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn evidence_that_leaves_a_title_out_waits_before_titles_are_chosen() {
    use crate::ImportRepository;
    use crate::media::disc_pieces::tests::{episode_cells, filler, title_of};
    use crate::optical::dvd_fixture::dvd_files;
    use crate::optical::refusal::PassReason;
    use scryer_domain::{
        OpticalDiscPlace, OpticalReadEvidence, OpticalReadPhase, OpticalReadReport,
        OpticalReaderKind, OpticalSelectionPhase, OpticalTitleEvidence, OpticalTitleVerdict,
        OpticalUndecided,
    };
    let vouched = |number| OpticalTitleEvidence {
        verdict: OpticalTitleVerdict::Vouched,
        undecided: None,
        ..OpticalTitleEvidence::undecided(number, OpticalUndecided::Unknown)
    };
    let title = |id: &str, episode| {
        let cells = episode_cells(episode).into_iter().chain([filler()]);
        title_of(id, cells.collect())
    };
    let disc = dvd_files(&[title("1", 0), title("2", 1)]);
    let path = "VIDEO_TS/VTS_01_1.VOB";
    for (named, waits) in [(vec![1], true), (vec![1, 2], false)] {
        let reader = OpticalReaderKind::MakeMkv;
        let read = running_read_of(reader, OpticalDiscPlace::Scryer, &disc, &[], path, 0).await;
        assert_eq!(
            read.f.app.optical_navigation_title_ids(RUNNING_READ).await,
            Some(vec!["1".to_string(), "2".to_string()])
        );
        for row in read.imports.optical_rows.lock().await.iter_mut() {
            row.selection_phase = OpticalSelectionPhase::Awaiting;
        }
        read.accept_file().await;
        read.end(
            TranscodePassOutcome::Failed,
            "PASS_DISC_UNREADABLE",
            Some(PassReason::DiscUnreadable),
            OpticalReadReport {
                reader: Some(reader),
                evidence: Some(OpticalReadEvidence {
                    titles: named.iter().copied().map(vouched).collect(),
                    ..Default::default()
                }),
                ..Default::default()
            },
        )
        .await;
        let kept = read
            .imports
            .optical_read_evidence(RUNNING_READ)
            .await
            .expect("read")
            .expect("the evidence");
        let verdicts: Vec<_> = kept
            .titles
            .iter()
            .map(|title| (title.title, title.verdict))
            .collect();
        let second = if waits {
            OpticalTitleVerdict::Inconclusive
        } else {
            OpticalTitleVerdict::Vouched
        };
        assert_eq!(verdicts, [(1, OpticalTitleVerdict::Vouched), (2, second)]);
        let row = read
            .imports
            .optical_import_summary(RUNNING_READ)
            .await
            .expect("read")
            .expect("the import");
        assert_eq!(row.read_phase, OpticalReadPhase::Ready);
        assert_eq!(row.unreadable_pending, waits, "{named:?}");
    }
}

/// A read's end alone ejects its disc: one that delivered every file whole
/// does, one that failed or waits for its disc does not.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn only_a_read_that_ended_whole_ejects_its_disc_at_its_end() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::{OpticalDiscRelease, OpticalReadReport, OpticalReaderKind};
    let whole = running_read(OpticalReaderKind::FreeMkv).await;
    whole.accept_file().await;
    let report = OpticalReadReport {
        reader: Some(OpticalReaderKind::FreeMkv),
        ..Default::default()
    };
    whole
        .end(
            TranscodePassOutcome::Done,
            "PASS_DONE",
            None,
            report.clone(),
        )
        .await;
    assert_eq!(whole.ejected(), 1);
    assert_eq!(whole.release().await, OpticalDiscRelease::Ejected);

    for (code, reason) in [
        ("PASS_FAILED", PassReason::ReadIncomplete),
        ("PASS_DISC_REMOVED", PassReason::DiscRemoved),
    ] {
        let other = running_read(OpticalReaderKind::FreeMkv).await;
        other.accept_file().await;
        other
            .end(
                TranscodePassOutcome::Failed,
                code,
                Some(reason),
                report.clone(),
            )
            .await;
        assert_eq!(other.ejected(), 0, "{code}");
        assert_eq!(other.release().await, OpticalDiscRelease::Needed, "{code}");
    }
}

/// A disc some titles still need stays in the drive and is said to be
/// needed: while a title is held for a file the read could not read whole.
/// Once every such title's read is accepted it is ejected.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_disc_with_titles_held_for_unreadable_files_is_ejected_only_once_they_are_accepted() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::{
        OpticalDiscRelease, OpticalReadReport, OpticalReaderKind, OpticalUnreadableFile,
    };
    for reader in [OpticalReaderKind::FreeMkv, OpticalReaderKind::MakeMkv] {
        let read = running_read(reader).await;
        read.accept_file().await;
        read.end(
            TranscodePassOutcome::Failed,
            "PASS_DISC_UNREADABLE",
            Some(PassReason::DiscUnreadable),
            OpticalReadReport {
                reader: Some(reader),
                unreadable: vec![OpticalUnreadableFile {
                    path: "BDMV/STREAM/00001.m2ts".into(),
                    bytes: Some(4096),
                    doubt: scryer_domain::OpticalFileDoubt::Reported,
                }],
                ..Default::default()
            },
        )
        .await;
        assert_eq!(read.ejected(), 0, "{reader:?}");
        assert_eq!(read.release().await, OpticalDiscRelease::Needed);

        for (title, ejected, release) in [
            ("00001", 0, OpticalDiscRelease::Needed),
            ("00002", 1, OpticalDiscRelease::Ejected),
        ] {
            read.f
                .app
                .accept_optical_read(&read.f.admin, RUNNING_READ, Some(title))
                .await
                .expect("the owner accepts the read");
            read.settled().await;
            assert_eq!(read.ejected(), ejected, "{reader:?} {title}");
            assert_eq!(read.release().await, release, "{reader:?} {title}");
        }
    }
}

/// Reading a disc again fails before it delivered its files: the titles it
/// had let go of are held again as the earlier read left them, whose files
/// are still there, and that read can still be accepted.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_again_that_fails_leaves_the_earlier_read_acceptable() {
    use crate::optical::refusal::{self, PassReason};
    use scryer_domain::{
        DiscImportTitleState, OpticalCopyMode, OpticalReadPhase, OpticalReadReport,
        OpticalReaderKind,
    };
    let read = running_read(OpticalReaderKind::MakeMkv).await;
    read.imports.earlier_reads.lock().await.insert(
        RUNNING_READ.into(),
        (
            "earlier-job".into(),
            OpticalCopyMode::WholeDisc,
            scryer_domain::OpticalPlace::default(),
        ),
    );
    read.imports.optical_rows.lock().await[0].reader_kind = Some(OpticalReaderKind::MakeMkv);
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_FAILED",
        Some(PassReason::ReadIncomplete),
        OpticalReadReport {
            reader: Some(OpticalReaderKind::FreeMkv),
            ..Default::default()
        },
    )
    .await;
    let row = read.imports.optical_rows.lock().await[0].clone();
    assert_eq!(row.read_phase, OpticalReadPhase::Ready);
    assert_eq!(row.read_job_id.as_deref(), Some("earlier-job"));
    assert_eq!(row.reader_kind, Some(OpticalReaderKind::MakeMkv));
    assert_eq!(
        row.attention_code.as_deref(),
        Some(refusal::OpticalReason::ReadIncomplete.code())
    );
    assert!(row.earlier_read_kept);
    let import = format!("import-{RUNNING_READ}");
    let held = disc_title_holds(&read.imports, &import).await;
    assert_eq!(held.len(), 2);
    assert!(
        held.iter()
            .all(|title| title.1 == DiscImportTitleState::Held)
    );

    read.f
        .app
        .accept_optical_read(&read.f.admin, RUNNING_READ, None)
        .await
        .expect("the earlier read is accepted");
    read.settled().await;
    let accepted = disc_title_holds(&read.imports, &import).await;
    assert!(accepted.iter().all(|title| title.4), "{accepted:?}");
}

/// A disc that could not be read before every file arrived, as when the
/// drive faults, ends its last attempt as unreadable: nothing is placed, and
/// the import does not say files are merely missing.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn an_unreadable_disc_that_delivered_no_file_fails_its_read_as_unreadable() {
    use crate::optical::refusal::{self, PassReason};
    use scryer_domain::{OpticalReadPhase, OpticalReadReport, OpticalReaderKind};
    let mut read = running_read(OpticalReaderKind::FreeMkv).await;
    at_the_last_attempt(&mut read.f).await;
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_DISC_UNREADABLE",
        Some(PassReason::DiscUnreadable),
        OpticalReadReport::default(),
    )
    .await;
    assert_eq!(
        last_read_change(&read.imports).await,
        (
            OpticalReadPhase::Paused,
            Some(refusal::OpticalReason::DiscUnreadable.code().into()),
            true
        )
    );
    assert_eq!(read.ejected(), 0);
}

/// A read that fails keeps on its import how much of it had arrived, with
/// the reason of its own that a failed upload has.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_whose_upload_failed_keeps_how_far_it_got() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::{OpticalReadPhase, OpticalReadReport, OpticalReaderKind};
    let read = running_read(OpticalReaderKind::FreeMkv).await;
    read.accept_file().await;
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_UPLOAD_FAILED",
        Some(PassReason::UploadFailed),
        OpticalReadReport::default(),
    )
    .await;
    let changes = read.imports.optical_reads.lock().await;
    let last = changes.last().expect("a change");
    assert_eq!(
        (last.read_phase, last.attention_code.as_deref()),
        (OpticalReadPhase::Failed, Some("OPTICAL_READ_UPLOAD_FAILED"))
    );
    assert_eq!(last.received_bytes, read.clip.len() as u64);
    assert!(last.release_reservation);
}

/// An unreadable disc whose report names no file, or whose reader it does
/// not name, leaves open which files are damaged: every title that plays a
/// file of the read is held, none is placed.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn an_unreadable_read_that_names_no_file_holds_every_title() {
    use crate::optical::refusal::{self, PassReason};
    use scryer_domain::{DiscImportTitleState, OpticalReadReport, OpticalReaderKind};
    let read = running_read(OpticalReaderKind::FreeMkv).await;
    read.accept_file().await;
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_DISC_UNREADABLE",
        Some(PassReason::DiscUnreadable),
        OpticalReadReport::default(),
    )
    .await;
    let titles = disc_title_holds(&read.imports, &format!("import-{RUNNING_READ}")).await;
    assert_eq!(titles.len(), 2);
    for (id, state, reason, facts, accepted) in titles {
        assert_eq!(state, DiscImportTitleState::Held, "{id}");
        assert_eq!(
            reason.as_deref(),
            Some(refusal::OpticalReason::DiscUnreadable.code()),
            "{id}"
        );
        assert_eq!(
            facts,
            Some(serde_json::json!({ "files": ["BDMV/STREAM/00001.m2ts"] })),
            "{id}"
        );
        assert!(!accepted, "{id}");
    }
}

/// A read's end sent again once the read ended changes nothing: neither
/// what was kept of its files nor a title already accepted.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_end_sent_again_does_not_replace_its_report() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::{OpticalReadReport, OpticalReaderKind};
    let read = running_read(OpticalReaderKind::FreeMkv).await;
    read.accept_file().await;
    for _ in 0..2 {
        read.end(
            TranscodePassOutcome::Failed,
            "PASS_DISC_UNREADABLE",
            Some(PassReason::DiscUnreadable),
            OpticalReadReport::default(),
        )
        .await;
    }
    assert_eq!(read.imports.read_reports.lock().await.len(), 1);
}

/// What the operator accepted of one read does not cover the next: a title
/// accepted before is held again when the new read left its file damaged.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_title_accepted_for_one_read_is_held_again_after_the_next() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::{DiscImportTitleState, OpticalReadReport, OpticalReaderKind};
    let read = running_read(OpticalReaderKind::FreeMkv).await;
    for title in read.imports.disc_titles.lock().await.iter_mut() {
        title.unreadable_accepted = true;
    }
    read.accept_file().await;
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_DISC_UNREADABLE",
        Some(PassReason::DiscUnreadable),
        OpticalReadReport::default(),
    )
    .await;
    for title in read.imports.disc_titles.lock().await.iter() {
        assert_eq!(title.state, DiscImportTitleState::Held);
        assert!(!title.unreadable_accepted);
    }
}

/// An import held for its disc that lapses takes its read with it: the disc
/// put back later is neither checked nor read.
#[tokio::test]
async fn a_read_held_for_its_disc_ends_when_its_import_expires() {
    use crate::optical::refusal;
    use scryer_domain::{OpticalImport, OpticalImportState, OpticalReadPhase};
    use scryer_transcode_link::checkin::DriveState;
    for cancelled_with_the_import in [true, false] {
        let mut f = fixture();
        let imports = Arc::new(TrackingImportRepo::default());
        f.app = f
            .app
            .with_test_overrides(|services| services.with_imports(imports.clone()));
        let (own, fingerprint) = synthetic_disc_frame(1);
        let worker = queue_disc_read_of(
            &f,
            vec![scryer_domain::OpticalReaderKind::FreeMkv],
            vec![],
            fingerprint,
        )
        .await;
        imports.optical_rows.lock().await.push(OpticalImport {
            read_phase: OpticalReadPhase::HeldForDisc,
            read_job_id: Some("read-job".into()),
            ..OpticalImport::navigating(
                "optical-1".into(),
                f.admin.id.clone(),
                worker.clone(),
                "drive-1".into(),
                Utc::now() - chrono::Duration::days(30),
            )
        });
        f.pass().await;
        end_read_with_disc_gone(
            &f,
            &worker,
            1,
            "PASS_DISC_REMOVED",
            refusal::PassReason::DiscRemoved,
        )
        .await;
        if cancelled_with_the_import {
            f.app.expire_optical_imports().await;
            assert_eq!(f.job("read-job").await.state, TranscodeJobState::Cancelled);
        } else {
            // Scryer stopped between the two.
            imports.optical_rows.lock().await[0].state = OpticalImportState::Expired;
        }
        assert_eq!(
            imports.optical_rows.lock().await[0].state,
            OpticalImportState::Expired
        );
        set_disc_drive(&f, &worker, 5, DriveState::Ready, Some(own));
        f.pass().await;
        f.app.transcode_queue().optical_tasks_ended().await;
        f.pass().await;
        assert!(f.link.navigations.lock().unwrap().is_empty());
        assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
        assert_eq!(f.job("read-job").await.state, TranscodeJobState::Cancelled);
    }
}

/// A held read whose drive holds its own disc at generation 5, and the
/// worker's id. Nothing has been checked yet.
async fn held_read_with_its_disc_back() -> (Fixture, String) {
    use crate::optical::refusal;
    use scryer_transcode_link::checkin::DriveState;
    let mut f = fixture();
    f.app = f.app.with_test_overrides(|services| {
        services.with_imports(Arc::new(TrackingImportRepo::default()))
    });
    let (own, fingerprint) = synthetic_disc_frame(1);
    let worker = queue_disc_read_of(
        &f,
        vec![scryer_domain::OpticalReaderKind::FreeMkv],
        vec![],
        fingerprint,
    )
    .await;
    f.pass().await;
    end_read_with_disc_gone(
        &f,
        &worker,
        1,
        "PASS_DISC_REMOVED",
        refusal::PassReason::DiscRemoved,
    )
    .await;
    set_disc_drive(&f, &worker, 5, DriveState::Ready, Some(own));
    (f, worker)
}

/// Pass the queue until the checks it started have ended.
async fn check_held_disc(f: &Fixture) {
    f.pass().await;
    f.app.transcode_queue().optical_tasks_ended().await;
}

/// A check the drive was too busy for, or that failed, says nothing about
/// the disc: the same disc is checked again once the wait is over, not
/// before, and a disc that keeps failing is left alone in the end.
#[tokio::test]
async fn a_returned_disc_whose_check_failed_is_checked_again_later() {
    use crate::optical::refusal;
    use crate::transcoding::jobs::DiscHoldCause;
    let hold = |job: TranscodeJob| job.optical.unwrap().disc_hold.map(|hold| hold.cause);
    let (f, worker) = held_read_with_its_disc_back().await;
    let queue = f.app.transcode_queue();
    f.link.navigation_errors.lock().unwrap().extend([
        refusal::DriveRequestError::DriveBusy,
        refusal::PassReason::DiscUnreadable.into(),
    ]);

    check_held_disc(&f).await;
    assert_eq!(
        hold(f.job("read-job").await),
        Some(DiscHoldCause::Removed),
        "a busy drive found nothing"
    );
    check_held_disc(&f).await;
    assert_eq!(
        *f.link.navigations.lock().unwrap(),
        [5],
        "not before its time"
    );

    queue.disc_checks_are_due();
    check_held_disc(&f).await;
    assert_eq!(
        hold(f.job("read-job").await),
        Some(DiscHoldCause::Unchecked)
    );
    queue.disc_checks_are_due();
    check_held_disc(&f).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4), (2, 5)]);

    let (f, worker) = held_read_with_its_disc_back().await;
    let queue = f.app.transcode_queue();
    f.link
        .navigation_errors
        .lock()
        .unwrap()
        .extend([refusal::DriveRequestError::from(refusal::PassReason::DiscUnreadable); 10]);
    for _ in 0..8 {
        check_held_disc(&f).await;
        queue.disc_checks_are_due();
    }
    assert_eq!(*f.link.navigations.lock().unwrap(), [5; 4]);
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
}

/// A drive or worker that was not free for the check, however it said so,
/// uses none of the checks a disc may have and says nothing of the disc.
#[tokio::test]
async fn a_check_refused_as_busy_is_none_of_the_discs_checks() {
    use crate::optical::refusal::{DriveRequestError, PassReason};
    use crate::transcoding::jobs::DiscHoldCause;
    let (f, worker) = held_read_with_its_disc_back().await;
    let queue = f.app.transcode_queue();
    let busy = [
        DriveRequestError::DriveBusy,
        PassReason::WorkerBusy.into(),
        PassReason::WorkerDisconnected.into(),
    ];
    // More than the checks one disc may have.
    let refused = busy.into_iter().cycle().take(12);
    f.link.navigation_errors.lock().unwrap().extend(refused);
    for asked in 1..=12 {
        check_held_disc(&f).await;
        assert_eq!(f.link.navigations.lock().unwrap().len(), asked);
        let held = f.job("read-job").await.optical.unwrap().disc_hold;
        assert_eq!(held.map(|hold| hold.cause), Some(DiscHoldCause::Removed));
        queue.disc_checks_are_due();
    }
    check_held_disc(&f).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4), (2, 5)]);
}

/// A worker that connects again may count its drives' discs from the start,
/// so the read's own disc can come at a generation already checked: it is
/// checked again.
#[tokio::test]
async fn a_disc_at_a_generation_checked_before_its_worker_restarted_is_checked_again() {
    use crate::transcoding::jobs::DiscHoldCause;
    use scryer_transcode_link::checkin::DriveState;
    let (f, worker) = held_read_with_its_disc_back().await;
    let (own, _) = synthetic_disc_frame(1);
    let (other, _) = synthetic_disc_frame(2);
    set_disc_drive(&f, &worker, 5, DriveState::Ready, Some(other));
    check_held_disc(&f).await;
    let held = f.job("read-job").await.optical.unwrap().disc_hold;
    assert_eq!(held.map(|hold| hold.cause), Some(DiscHoldCause::OtherDisc));

    set_disc_drive(&f, &worker, 5, DriveState::Ready, Some(own));
    check_held_disc(&f).await;
    assert_eq!(*f.link.navigations.lock().unwrap(), [5]);
    f.app.transcode_optical_worker_connected(&worker);
    check_held_disc(&f).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4), (2, 5)]);
}

/// Two reads held on one drive check its disc one after the other, so the
/// one it belongs to starts whichever was asked first.
#[tokio::test]
async fn two_reads_held_on_one_drive_check_its_disc_in_turn() {
    use crate::transcoding::jobs::{DiscHold, DiscHoldCause};
    let (f, worker) = held_read_with_its_disc_back().await;
    let (_, other) = synthetic_disc_frame(2);
    let mut second = f.job("read-job").await;
    second.id = "read-job-2".into();
    second.subject = crate::transcoding::jobs::TranscodeSubject::OpticalDisc {
        optical_import_id: "optical-2".into(),
    };
    second.run = 0;
    let read = second.optical.as_mut().unwrap();
    read.fingerprint = other;
    read.disc_hold = Some(DiscHold {
        cause: DiscHoldCause::Removed,
    });
    f.app.queue_optical_read_job(second).await.expect("queued");
    let held_for = async || {
        let read = f.job("read-job-2").await.optical.unwrap();
        read.disc_hold.map(|hold| hold.cause)
    };
    check_held_disc(&f).await;
    check_held_disc(&f).await;
    f.pass().await;
    // The first read's check found its disc, and its run has the drive.
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4), (2, 5)]);
    assert_eq!(*f.link.navigations.lock().unwrap(), [5]);
    assert_eq!(held_for().await, Some(DiscHoldCause::Removed));

    // That run over, the second read's check has its turn, and finds
    // another disc than its own.
    f.app
        .transcode_pass_ended(
            &worker,
            "read-job",
            2,
            pass_end(TranscodePassOutcome::Failed, "PASS_FFMPEG_FAILED"),
        )
        .await
        .expect("answered");
    assert_eq!(f.job("read-job").await.state, TranscodeJobState::Failed);
    check_held_disc(&f).await;
    assert_eq!(*f.link.navigations.lock().unwrap(), [5, 5]);
    assert_eq!(held_for().await, Some(DiscHoldCause::OtherDisc));
    assert_eq!(f.job("read-job-2").await.state, TranscodeJobState::Queued);
}

/// A drive that loses its disc again and again does not restart the read
/// without end: after its last automatic return the read fails.
#[tokio::test]
async fn a_read_that_keeps_losing_its_disc_ends_failed() {
    use crate::optical::refusal;
    use crate::transcoding::jobs::OpticalRead;
    use scryer_transcode_link::checkin::DriveState;
    let mut f = fixture();
    f.app = f.app.with_test_overrides(|services| {
        services.with_imports(Arc::new(TrackingImportRepo::default()))
    });
    let (own, fingerprint) = synthetic_disc_frame(1);
    let worker = queue_disc_read_of(
        &f,
        vec![scryer_domain::OpticalReaderKind::FreeMkv],
        vec![],
        fingerprint,
    )
    .await;
    f.pass().await;
    for lost in 1..=OpticalRead::MOST_DISC_RETURNS {
        end_read_with_disc_gone(
            &f,
            &worker,
            lost,
            "PASS_DISC_REMOVED",
            refusal::PassReason::DiscRemoved,
        )
        .await;
        set_disc_drive(
            &f,
            &worker,
            4 + u64::from(lost),
            DriveState::Ready,
            Some(own.clone()),
        );
        f.pass().await;
        assert_eq!(disc_hold_once(&f, |hold| hold.is_none()).await, None);
        f.pass().await;
        assert_eq!(f.job("read-job").await.run, lost + 1);
    }
    end_read_with_disc_gone(
        &f,
        &worker,
        OpticalRead::MOST_DISC_RETURNS + 1,
        "PASS_DISC_REMOVED",
        refusal::PassReason::DiscRemoved,
    )
    .await;
    let ended = f.job("read-job").await;
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(refusal::OpticalReason::DiscRemoved.code())
    );
}

/// A read is given to its worker only once the worker reports the drive
/// free: the drive's last job may be over here before it is there. The
/// report starts it, without another pass being asked for.
#[tokio::test]
async fn a_read_waits_for_its_worker_to_let_go_of_the_drive() {
    use scryer_transcode_link::checkin::DriveState;
    let f = fixture();
    let worker = queue_disc_read(&f).await;
    set_disc_drive(&f, &worker, 4, DriveState::Reading, None);
    f.pass().await;
    f.pass().await;
    assert!(disc_read_runs(&f, &worker).is_empty());
    let waiting = f.job("read-job").await;
    assert_eq!(waiting.state, TranscodeJobState::Queued);
    assert_eq!(
        f.waiting_for(&waiting).await.as_deref(),
        Some(crate::transcoding::jobs::refusal::JobReason::WaitingForFreeWorker.code())
    );

    set_disc_drive(&f, &worker, 4, DriveState::Ready, None);
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
}

/// A drive its worker never reports free, with no job of the queue on it,
/// does not keep a read queued without end: the read ends and says the
/// drive is busy. A drive that was free meanwhile is waited for anew.
#[tokio::test]
async fn a_read_whose_drive_never_comes_free_ends() {
    use scryer_transcode_link::checkin::DriveState;
    let f = fixture();
    let worker = queue_disc_read(&f).await;
    let queue = f.app.transcode_queue();
    set_disc_drive(&f, &worker, 4, DriveState::Loading, None);
    f.pass().await;
    let wait = queue.next_disc_check(tokio::time::Instant::now());
    assert!(wait.is_some_and(|wait| !wait.is_zero()), "the pass wakes");
    assert_eq!(f.job("read-job").await.state, TranscodeJobState::Queued);

    queue.drive_waits_are_over();
    f.pass().await;
    let ended = f.job("read-job").await;
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(crate::optical::refusal::OpticalReason::DriveBusy.code())
    );
    assert!(disc_read_runs(&f, &worker).is_empty());
    assert_eq!(queue.next_disc_check(tokio::time::Instant::now()), None);

    let f = fixture();
    let worker = queue_disc_read(&f).await;
    let queue = f.app.transcode_queue();
    set_disc_drive(&f, &worker, 4, DriveState::Reading, None);
    f.pass().await;
    set_disc_drive(&f, &worker, 4, DriveState::Ready, None);
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    assert_eq!(queue.next_disc_check(tokio::time::Instant::now()), None);
}

/// A run the worker refused as busy is none of the read's automatic runs,
/// whether it said so of the job or of its pass, and the read never ends
/// as if the worker had gone. A worker that refuses without end ends the
/// read with a reason of its own.
#[tokio::test]
async fn a_read_refused_as_busy_starts_again_without_using_a_run() {
    use crate::transcoding::jobs::{OpticalRead, TranscodeWorkerRefusal};
    let f = fixture();
    let worker = queue_disc_read(&f).await;
    for run in 1..=OpticalRead::MOST_REFUSED_RUNS + 1 {
        f.pass().await;
        let running = f.job("read-job").await;
        assert_eq!(
            (running.state, running.run),
            (TranscodeJobState::Running, run)
        );
        // Both are said of every run, and either may arrive first.
        let report = async || {
            f.app
                .transcode_pass_ended(
                    &worker,
                    "read-job",
                    run,
                    pass_end(TranscodePassOutcome::NotHeld, "PASS_NOT_HELD"),
                )
                .await
                .expect("answered");
        };
        if run % 2 == 0 {
            report().await;
        }
        f.app
            .transcode_job_refused_by_worker(
                &worker,
                "read-job",
                TranscodeWorkerRefusal::HoldsAnother(Some("navigation".into())),
            )
            .await
            .expect("handled");
        if run % 2 == 1 {
            report().await;
        }
        // Not while the worker reports that job.
        f.app
            .transcode_worker_still_held(&worker, &[("navigation", Some(0))], true)
            .await;
        f.pass().await;
        assert_eq!(disc_read_runs(&f, &worker).len(), run as usize);
        f.app.transcode_worker_still_held(&worker, &[], true).await;
    }
    let ended = f.job("read-job").await;
    assert_eq!(ended.state, TranscodeJobState::Failed);
    assert_eq!(
        ended.reason.as_ref().map(|reason| reason.code()),
        Some(crate::optical::refusal::OpticalReason::WorkerBusy.code())
    );
}

/// A read whose worker's ffmpeg does no disc work ends with the reason that
/// says so, whether the worker refuses the job or Scryer sees it before the
/// next run, and is not tried again.
#[tokio::test]
async fn a_read_ends_when_its_workers_ffmpeg_does_no_disc_work() {
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    for refused_by_worker in [true, false] {
        let f = fixture();
        let worker = queue_disc_read(&f).await;
        if refused_by_worker {
            f.pass().await;
            f.app
                .transcode_job_refused_by_worker(
                    &worker,
                    "read-job",
                    TranscodeWorkerRefusal::FfmpegUnsupported,
                )
                .await
                .expect("handled");
        } else {
            f.link.outside_ffmpeg.lock().unwrap().insert(worker.clone());
        }
        f.pass().await;
        assert_eq!(
            disc_read_runs(&f, &worker).len(),
            usize::from(refused_by_worker)
        );
        let ended = f.job("read-job").await;
        assert_eq!(ended.state, TranscodeJobState::Failed);
        assert_eq!(
            ended.reason.as_ref().map(|reason| reason.code()),
            Some(crate::optical::refusal::OpticalReason::WorkerFfmpegUnsupported.code())
        );
    }
}

/// No inspection, scan or read is started for a worker whose ffmpeg does no
/// disc work: each refuses before an import is made or anything of one
/// changes.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_worker_with_an_outside_ffmpeg_is_given_no_disc_work() {
    use crate::optical::{OpticalReadChoice, refusal::OpticalReason};
    let mut read = running_titles_read().await;
    read.encodes_titles().await;
    let row = {
        let mut rows = read.imports.optical_rows.lock().await;
        let row = &mut rows[0];
        row.worker_id = read.worker.clone();
        row.read_phase = scryer_domain::OpticalReadPhase::None;
        row.read_job_id = None;
        row.library_id = None;
        row.created_by = read.f.admin.id.clone();
        row.clone()
    };
    read.f
        .link
        .outside_ffmpeg
        .lock()
        .unwrap()
        .insert(read.worker.clone());
    let (app, admin) = (&read.f.app, &read.f.admin);
    let scan = app.scan_optical_titles(admin, &row.id).await;
    let start = app
        .start_optical_import(
            admin,
            &row.id,
            "title-synthetic",
            None,
            OpticalReadChoice::default(),
        )
        .await;
    let drive = format!("{}:drive-1", read.worker);
    let inspected = app.inspect_optical_disc(admin, &drive).await;
    for refused in [
        inspected.expect_err("no inspection"),
        scan.expect_err("no scan"),
        start.expect_err("no read"),
    ] {
        assert_eq!(
            refused.reason(),
            Some(OpticalReason::WorkerFfmpegUnsupported.code()),
            "{refused:?}"
        );
    }
    let kept = read.imports.optical_rows.lock().await[0].clone();
    assert_eq!(
        (kept.title_scan, kept.read_phase, kept.read_job_id),
        (row.title_scan, row.read_phase, row.read_job_id)
    );
    read.f.link.outside_ffmpeg.lock().unwrap().clear();
    // Paused on its machine, the worker starts no inspection or scan either.
    read.f.link.pause(&read.worker);
    let scan = app.scan_optical_titles(admin, &row.id).await;
    let inspected = app.inspect_optical_disc(admin, &drive).await;
    for refused in [
        inspected.expect_err("no inspection"),
        scan.expect_err("no scan"),
    ] {
        assert_eq!(
            refused.reason(),
            Some(OpticalReason::WorkerPaused.code()),
            "{refused:?}"
        );
    }
    let kept = read.imports.optical_rows.lock().await[0].clone();
    assert_eq!(kept.title_scan, row.title_scan);
    read.f.link.unpause(&read.worker);
    // With Scryer's ffmpeg the same request goes on to make the import,
    // which this store does not do.
    let made = app.inspect_optical_disc(admin, &drive).await;
    assert!(matches!(made, Err(AppError::Repository(_))), "{made:?}");
}

/// A queued disc read is not given to its worker while that is paused on its
/// machine; it waits there and starts once the worker is resumed.
#[tokio::test]
async fn a_queued_disc_read_waits_while_its_worker_is_paused() {
    let f = fixture();
    let worker = queue_disc_read(&f).await;
    f.link.pause(&worker);
    f.pass().await;
    assert!(disc_read_runs(&f, &worker).is_empty());
    assert_eq!(f.job("read-job").await.state, TranscodeJobState::Queued);

    f.link.unpause(&worker);
    f.app.transcode_worker_status_taken(&worker, true).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    assert_eq!(f.job("read-job").await.state, TranscodeJobState::Running);

    // It is paused as the read was given, and its refusal comes first.
    f.app
        .transcode_job_refused_by_worker(
            &worker,
            "read-job",
            crate::transcoding::jobs::TranscodeWorkerRefusal::Unavailable,
        )
        .await
        .expect("handled");
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker).len(), 1);
    assert_eq!(f.job("read-job").await.state, TranscodeJobState::Queued);
    f.app.transcode_worker_status_taken(&worker, true).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker).len(), 2);
    assert_eq!(f.job("read-job").await.state, TranscodeJobState::Running);
}

/// A worker refuses one run twice over, of the job and of its pass, and
/// either may arrive first, even after the next run started: the run counts
/// once, and the read then waits for what holds its drive.
#[tokio::test]
async fn a_run_refused_twice_over_counts_once() {
    use crate::transcoding::jobs::TranscodeWorkerRefusal;
    for (report_first, next_started) in [(false, false), (true, false), (true, true)] {
        let f = fixture();
        let worker = queue_disc_read(&f).await;
        f.pass().await;
        let report = async || {
            f.app
                .transcode_pass_ended(
                    &worker,
                    "read-job",
                    1,
                    pass_end(TranscodePassOutcome::NotHeld, "PASS_NOT_HELD"),
                )
                .await
                .expect("answered");
        };
        let notice = async || {
            f.app
                .transcode_job_refused_by_worker(
                    &worker,
                    "read-job",
                    TranscodeWorkerRefusal::HoldsAnother(Some("navigation".into())),
                )
                .await
                .expect("handled");
        };
        if report_first {
            report().await;
            if next_started {
                f.pass().await;
            }
            notice().await;
        } else {
            notice().await;
            report().await;
        }
        let read = f.job("read-job").await;
        let case = (report_first, next_started);
        assert_eq!(read.optical.unwrap().refused_runs, 1, "{case:?}");
        let (state, runs) = match next_started {
            true => (TranscodeJobState::Running, 2),
            false => (TranscodeJobState::Queued, 1),
        };
        assert_eq!(read.state, state, "{case:?}");
        f.pass().await;
        assert_eq!(disc_read_runs(&f, &worker).len(), runs, "{case:?}");
        if next_started {
            // The next run's own refusal counts.
            notice().await;
            let read = f.job("read-job").await;
            assert_eq!(read.optical.unwrap().refused_runs, 2);
        }
    }
}

/// Accepting a title held for an unreadable file has it copied: a job of
/// its own copies the title, and the one not accepted stays held.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn an_accepted_title_is_copied_and_the_other_stays_held() {
    use scryer_domain::DiscImportTitleState::{Held, Running};
    const ID: &str = "6c1e3a49-8d5f-4bac-83e7-2a9f4d1b5c83";
    let (f, imports, scratch) = disc_copy_fixture().await;
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        ID,
        scryer_domain::OpticalReaderKind::MakeMkv,
        &["00001", "00002"],
    )
    .await;
    let import = format!("import-{ID}");
    f.app.queue_optical_titles_if_ready(ID).await;
    let states = async || {
        disc_title_holds(&imports, &import)
            .await
            .into_iter()
            .map(|(_, state, reason, _, _)| (state, reason))
            .collect::<Vec<_>>()
    };
    let unreadable = Some(
        crate::optical::refusal::OpticalReason::ReadUnvouched
            .code()
            .to_string(),
    );
    assert_eq!(
        states().await,
        [(Held, unreadable.clone()), (Held, unreadable.clone())]
    );

    f.app
        .accept_optical_read(&f.admin, ID, Some("00001"))
        .await
        .expect("accepted");
    assert_eq!(states().await, [(Running, None), (Held, unreadable)]);
    let copy = f
        .app
        .open_disc_import_title_job(&import, "00001")
        .await
        .expect("read")
        .expect("the title's copy is queued");
    assert_eq!(f.job(&copy).await.state, TranscodeJobState::Queued);
}

/// What was answered ahead: a file nobody vouches for may be used.
#[cfg(feature = "runtime-media-analysis")]
async fn accept_unvouched_ahead(f: &Fixture, imports: &TrackingImportRepo) {
    let mut rows = imports.optical_rows.lock().await;
    rows.last_mut()
        .expect("an import")
        .answers
        .unvouched_accepted = Some(scryer_domain::OpticalAnswerGiven {
        by: f.admin.id.clone(),
        by_name: None,
        at: Utc::now(),
    });
}

/// The answer given ahead lets go on what a reader cannot vouch for. A file
/// a reader reports damage in holds the title that plays it, whatever was
/// answered, and no other title.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn an_answer_given_ahead_covers_what_nobody_vouches_for_and_never_damage() {
    use crate::optical::refusal::OpticalReason;
    use scryer_domain::{
        DiscImportTitleState::{Held, Running},
        OpticalFileDoubt, OpticalReaderKind, OpticalUnreadableFile,
    };
    const ID: &str = "a05c7e8d-2193-4fe0-872b-6e3d8b5f9ac7";
    let unvouched = Some(OpticalReason::ReadUnvouched.code().to_string());
    let damaged = Some(OpticalReason::DiscUnreadable.code().to_string());
    for (reader, answered, reported, expected) in [
        // MakeMKV vouches for no file.
        (
            OpticalReaderKind::MakeMkv,
            true,
            vec![],
            [(Running, None), (Running, None)],
        ),
        (
            OpticalReaderKind::MakeMkv,
            true,
            vec![OpticalFileDoubt::Reported],
            [(Running, None), (Held, damaged.clone())],
        ),
        (
            OpticalReaderKind::MakeMkv,
            false,
            vec![OpticalFileDoubt::Reported],
            [(Held, unvouched.clone()), (Held, damaged.clone())],
        ),
        // A read finished by FreeMKV holds a file MakeMKV delivered.
        (
            OpticalReaderKind::FreeMkv,
            true,
            vec![OpticalFileDoubt::Unvouched],
            [(Running, None), (Running, None)],
        ),
        (
            OpticalReaderKind::FreeMkv,
            false,
            vec![OpticalFileDoubt::Unvouched],
            [(Running, None), (Held, unvouched.clone())],
        ),
    ] {
        let case = format!("{reader:?} answered: {answered} {reported:?}");
        let (f, imports, scratch) = disc_copy_fixture().await;
        seed_read_disc_of(
            &f,
            &imports,
            scratch.path(),
            ID,
            reader,
            &["00001", "00002"],
            &crate::optical::titles::tests::disc_of_two_clips(),
        )
        .await;
        if answered {
            accept_unvouched_ahead(&f, &imports).await;
        }
        imports.read_reports.lock().await.push((
            format!("read-{ID}"),
            scryer_domain::OpticalReadReport {
                reader: Some(reader),
                unreadable: reported
                    .into_iter()
                    .map(|doubt| OpticalUnreadableFile {
                        path: "BDMV/STREAM/00002.m2ts".into(),
                        bytes: None,
                        doubt,
                    })
                    .collect(),
                ..Default::default()
            },
        ));
        f.app.queue_optical_titles_if_ready(ID).await;
        let states: Vec<_> = disc_title_holds(&imports, &format!("import-{ID}"))
            .await
            .into_iter()
            .map(|(_, state, reason, _, _)| (state, reason))
            .collect();
        assert_eq!(states, expected, "{case}");
    }
}

/// The answer given ahead does not cover a title whose files read differently
/// from the navigation it was chosen from: it is held as stale, and the other
/// goes on.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn an_answer_given_ahead_does_not_cover_a_title_the_read_contradicts() {
    use crate::optical::folder;
    use scryer_domain::DiscImportTitleState::{Held, Running};
    const ID: &str = "b16d8f9e-32a4-40f1-983c-7f4e9c60abd8";
    let (f, imports, scratch) = disc_copy_fixture().await;
    let files = crate::optical::titles::tests::disc_of_two_clips();
    seed_read_disc_of(
        &f,
        &imports,
        scratch.path(),
        ID,
        scryer_domain::OpticalReaderKind::MakeMkv,
        &["00001", "00002"],
        &files,
    )
    .await;
    accept_unvouched_ahead(&f, &imports).await;
    // The disc read has the first playlist in the place of the second.
    let first = &files
        .iter()
        .find(|(path, _)| *path == "BDMV/PLAYLIST/00001.mpls")
        .expect("the first playlist")
        .1;
    let second = folder::import_folder(scratch.path(), ID)
        .expect("the folder")
        .join(folder::TREE_FOLDER)
        .join("BDMV/PLAYLIST/00002.mpls");
    std::fs::write(second, first).expect("another playlist");

    f.app.queue_optical_titles_if_ready(ID).await;

    let states: Vec<_> = disc_title_holds(&imports, &format!("import-{ID}"))
        .await
        .into_iter()
        .map(|(_, state, reason, _, _)| (state, reason))
        .collect();
    assert_eq!(
        states,
        [
            (Running, None),
            (
                Held,
                Some(
                    crate::optical::refusal::OpticalReason::SelectionStale
                        .code()
                        .to_string()
                )
            ),
        ]
    );
}

/// When the read contradicts every title chosen, none is copied: they go back
/// to be chosen again.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_that_contradicts_the_whole_mapping_asks_for_it_again() {
    use crate::optical::folder;
    const ID: &str = "d38a0b1c-54c6-4213-ba5e-916abe82dcf0";
    let (f, imports, scratch) = disc_copy_fixture().await;
    let files = crate::optical::titles::tests::disc_of_two_clips();
    seed_read_disc_of(
        &f,
        &imports,
        scratch.path(),
        ID,
        scryer_domain::OpticalReaderKind::MakeMkv,
        &["00002"],
        &files,
    )
    .await;
    accept_unvouched_ahead(&f, &imports).await;
    let first = &files
        .iter()
        .find(|(path, _)| *path == "BDMV/PLAYLIST/00001.mpls")
        .expect("the first playlist")
        .1;
    let second = folder::import_folder(scratch.path(), ID)
        .expect("the folder")
        .join(folder::TREE_FOLDER)
        .join("BDMV/PLAYLIST/00002.mpls");
    std::fs::write(second, first).expect("another playlist");

    f.app.queue_optical_titles_if_ready(ID).await;

    let rows = imports.optical_rows.lock().await;
    let row = rows.last().expect("the import");
    assert_eq!(
        row.selection_phase,
        scryer_domain::OpticalSelectionPhase::Awaiting
    );
    assert_eq!(
        row.attention_code.as_deref(),
        Some(crate::optical::refusal::OpticalReason::SelectionStale.code())
    );
}

/// A fixture whose quality profile copies a disc's titles, with a film in
/// the library, an empty scratch and its import records.
#[cfg(feature = "runtime-media-analysis")]
async fn disc_copy_fixture() -> (Fixture, Arc<TrackingImportRepo>, tempfile::TempDir) {
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    f.app.services.config.transcode_scratch_floor = 0;
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    f.app
        .services
        .catalog
        .titles
        .create(catalog_title(
            "title-synthetic",
            scryer_domain::MediaFacet::Movie,
            &[],
        ))
        .await
        .expect("title stored");
    let profile = f
        .app
        .create_transcode_profile(
            &f.admin,
            crate::transcode_profiles::tests::remux_draft("Remux"),
        )
        .await
        .expect("profile created");
    f.app
        .services
        .config
        .transcode_profiles
        .set_quality_profile_transcoding(crate::transcode_profiles::QualityProfileTranscoding {
            quality_profile_id: "profile".into(),
            transcode_profile_id: profile.id,
            original: crate::transcode_profiles::TranscodeOriginal::Keep,
        })
        .await
        .expect("stored");
    (f, imports, scratch)
}

/// The titles are copied from the import's folder in the scratch Scryer uses
/// now. A record made while the scratch was elsewhere names a folder that
/// is still there, empty: it is not read.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_discs_titles_are_copied_from_the_current_scratch_not_a_recorded_folder() {
    use scryer_domain::DiscImportTitleState::Running;
    const ID: &str = "7d2f4b5a-9e60-4cbd-94f8-3b0a5e2c6d94";
    let (f, imports, scratch) = disc_copy_fixture().await;
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        ID,
        scryer_domain::OpticalReaderKind::FreeMkv,
        &["00001", "00002"],
    )
    .await;
    let earlier = tempfile::tempdir().expect("earlier scratch");
    let import = format!("import-{ID}");
    for record in imports.records.lock().await.iter_mut() {
        let mut payload: serde_json::Value = serde_json::from_str(&record.payload_json).unwrap();
        payload["folder_root"] = earlier.path().to_string_lossy().into();
        record.payload_json = payload.to_string();
    }

    f.app.queue_optical_titles_if_ready(ID).await;

    let holds = disc_title_holds(&imports, &import).await;
    assert!(
        holds
            .iter()
            .all(|(_, state, reason, _, _)| *state == Running && reason.is_none()),
        "{holds:?}"
    );
    let tree = crate::optical::folder::import_folder(scratch.path(), ID)
        .unwrap()
        .join(crate::optical::folder::TREE_FOLDER);
    for title in ["00001", "00002"] {
        let copy = f
            .app
            .open_disc_import_title_job(&import, title)
            .await
            .expect("read")
            .expect("the title's copy is queued");
        assert_eq!(
            f.job(&copy).await.source_path,
            crate::stored_paths::path_to_stored_string(&tree)
        );
    }
}

/// Whatever the letter case of a disc's folder and file names, its titles
/// are copied, each clip by the name it has in the read's folder. The names
/// are compared exactly, so this holds where the file system would not.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_discs_titles_are_copied_whatever_the_case_of_its_names() {
    use scryer_domain::DiscImportTitleState::Running;
    type Spelling = fn(&str) -> String;
    let spellings: [(&str, Spelling); 3] = [
        ("8e3a5c6b-0f71-4dce-a509-4c1b6f3d7ea5", str::to_uppercase),
        ("8e3a5c6b-0f71-4dce-a509-4c1b6f3d7ea6", str::to_lowercase),
        ("8e3a5c6b-0f71-4dce-a509-4c1b6f3d7ea7", |path| {
            path.replace("STREAM", "Stream").replace(".m2ts", ".M2ts")
        }),
    ];
    for (id, spell) in spellings {
        let (f, imports, scratch) = disc_copy_fixture().await;
        let (files, _) = crate::optical::titles::tests::disc();
        let files: Vec<(String, Vec<u8>)> = files
            .into_iter()
            .map(|(path, data)| (spell(path), data))
            .collect();
        let mut files: Vec<(&str, Vec<u8>)> = files
            .iter()
            .map(|(path, data)| (path.as_str(), data.clone()))
            .collect();
        files.sort_by(|a, b| a.0.cmp(b.0));
        seed_read_disc_of(
            &f,
            &imports,
            scratch.path(),
            id,
            scryer_domain::OpticalReaderKind::FreeMkv,
            &["00001", "00002"],
            &files,
        )
        .await;
        let import = format!("import-{id}");
        f.app.queue_optical_titles_if_ready(id).await;
        let holds = disc_title_holds(&imports, &import).await;
        assert!(
            holds.iter().all(|(_, state, _, _, _)| *state == Running),
            "{holds:?}"
        );
        let copy = f
            .app
            .open_disc_import_title_job(&import, "00002")
            .await
            .expect("read")
            .expect("the title's copy is queued");
        let disc = f.job(&copy).await.disc.expect("a disc copy");
        let clip = spell("BDMV/STREAM/00001.m2ts");
        assert!(!disc.items.is_empty());
        assert!(
            disc.items.iter().all(|item| item.clip_path == clip),
            "{clip}: {:?}",
            disc.items
        );
    }
}

/// A title that cannot be copied is held with the facts of why, and the
/// other titles proceed.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_discs_title_that_cannot_be_copied_is_held_with_its_facts() {
    use crate::error_reasons::import;
    use scryer_domain::DiscImportTitleState::{Held, Running};
    const ID: &str = "9f4b6d7c-1082-4edf-b61a-5d2c7a4e8fb6";
    let (f, imports, scratch) = disc_copy_fixture().await;
    seed_read_disc(
        &f,
        &imports,
        scratch.path(),
        ID,
        scryer_domain::OpticalReaderKind::FreeMkv,
        &["00001", "99999"],
    )
    .await;
    f.app.queue_optical_titles_if_ready(ID).await;
    assert_eq!(
        disc_title_holds(&imports, &format!("import-{ID}")).await,
        [
            ("00001".to_string(), Running, None, None, false),
            (
                "99999".to_string(),
                Held,
                Some(
                    crate::error_reasons::disc::DiscImportReason::RequestedTitleMissing
                        .code()
                        .to_string()
                ),
                Some(serde_json::json!({ import::DISC_TITLE_FACT: "99999" })),
                false,
            )
        ]
    );
}

/// A read of the titles 00001 and 00002 alone, running for the confirmed
/// import that chose them, whose disc is nowhere in the scratch.
#[cfg(feature = "runtime-media-analysis")]
async fn running_titles_read() -> RunningRead {
    use scryer_transcode_command::{TitleRequest, TitleSource};
    let request = |number: u32, clips: &[u32]| TitleRequest {
        source: TitleSource::Playlist { number },
        clips: clips.to_vec(),
        max_bytes: 1 << 20,
    };
    let titles = vec![
        ("00001".to_string(), request(1, &[1])),
        ("00002".to_string(), request(2, &[1, 1])),
    ];
    let (files, _) = crate::optical::titles::tests::disc();
    running_chosen_read(&files, b"synthetic title".to_vec(), |worker| {
        crate::transcoding::jobs::OpticalRead::of_titles(
            worker,
            "drive-1".into(),
            "ab".repeat(32),
            titles,
        )
    })
    .await
}

/// [`running_titles_read`] of a disc whose two titles each play a clip of
/// their own, read as the stretches they play.
#[cfg(feature = "runtime-media-analysis")]
async fn running_ranges_read() -> RunningRead {
    running_ranges_read_leaving(scryer_domain::OpticalDiscPlace::Scryer).await
}

/// [`running_ranges_read`] of a read that leaves the stretches at `place`.
#[cfg(feature = "runtime-media-analysis")]
async fn running_ranges_read_leaving(place: scryer_domain::OpticalDiscPlace) -> RunningRead {
    use crate::transcoding::jobs::{OpticalRangeTitle, OpticalRangesRead};
    let files = crate::optical::titles::tests::disc_of_two_clips();
    let clip = files
        .iter()
        .find(|(path, _)| *path == "BDMV/STREAM/00001.m2ts")
        .expect("the clip")
        .1
        .clone();
    let length = clip.len() as u64;
    let numbers = ["00001", "00002"];
    let ranges = OpticalRangesRead {
        clips: numbers
            .map(|number| scryer_transcode_command::ClipRange {
                path: format!("BDMV/STREAM/{number}.m2ts"),
                clip_length: length,
                offset: 0,
                length,
            })
            .to_vec(),
        titles: (0..)
            .zip(numbers)
            .map(|(file, number)| OpticalRangeTitle {
                disc_title_id: number.into(),
                files: vec![file],
            })
            .collect(),
    };
    running_ranges_read_of(&files, clip, ranges, place).await
}

/// The read of the stretches `ranges` of the disc `files`, running, which
/// leaves them at `place`.
#[cfg(feature = "runtime-media-analysis")]
async fn running_ranges_read_of(
    files: &[(&str, Vec<u8>)],
    clip: Vec<u8>,
    ranges: crate::transcoding::jobs::OpticalRangesRead,
    place: scryer_domain::OpticalDiscPlace,
) -> RunningRead {
    let read = running_chosen_read(files, clip, |worker| {
        let mut read = crate::transcoding::jobs::OpticalRead::of_ranges(
            worker,
            "drive-1".into(),
            "ab".repeat(32),
            ranges,
        )
        .expect("stretches of the disc's clips");
        read.place = place;
        read
    })
    .await;
    read.imports.optical_rows.lock().await[0].disc_place.place = place;
    read
}

/// `read_of` the titles 00001 and 00002 of the disc `files`, running, each
/// upload of which holds `clip`.
#[cfg(feature = "runtime-media-analysis")]
async fn running_chosen_read(
    files: &[(&str, Vec<u8>)],
    clip: Vec<u8>,
    read_of: impl FnOnce(String) -> crate::transcoding::jobs::OpticalRead,
) -> RunningRead {
    use scryer_domain::{OpticalCopyMode, OpticalReadPhase, OpticalReaderKind};
    let mut f = fixture();
    let scratch = tempfile::tempdir().expect("scratch");
    f.app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
    let imports = Arc::new(TrackingImportRepo::default());
    f.app = f
        .app
        .with_test_overrides(|services| services.with_imports(imports.clone()));
    set_eject_after_read(&mut f, true).await;
    seed_read_disc_of(
        &f,
        &imports,
        scratch.path(),
        RUNNING_READ,
        OpticalReaderKind::MakeMkv,
        &["00001", "00002"],
        files,
    )
    .await;
    // The disc itself is never read.
    let tree = crate::optical::folder::import_folder(scratch.path(), RUNNING_READ)
        .expect("the folder")
        .join(crate::optical::folder::TREE_FOLDER);
    for (path, _) in files.iter().filter(|(path, _)| path.ends_with(".m2ts")) {
        std::fs::remove_file(tree.join(path)).expect("no stream file");
    }
    {
        let mut rows = imports.optical_rows.lock().await;
        let row = rows.last_mut().expect("the import");
        row.read_phase = OpticalReadPhase::Queued;
        row.copy_mode = OpticalCopyMode::SelectedTitles;
        row.read_job_id = Some("read-job".into());
        row.reader_kind = None;
    }
    let worker = queue_disc_read_as(&f, vec![], RUNNING_READ, read_of).await;
    f.pass().await;
    assert_eq!(disc_read_runs(&f, &worker), [(1, 4)]);
    RunningRead {
        f,
        imports,
        scratch,
        worker,
        clip,
    }
}

#[cfg(feature = "runtime-media-analysis")]
impl RunningRead {
    /// Accept the title at `item` as an MKV of its own.
    async fn accept_title(&self, item: u32) {
        let from = self.scratch.path().join(format!("r1-title-{item}.mkv"));
        std::fs::write(&from, &self.clip).expect("the piece");
        assert!(
            self.f
                .app
                .record_transcode_piece(
                    &self.worker,
                    "read-job",
                    TranscodePiece {
                        run: 1,
                        segment: Some(item),
                        path: from.to_string_lossy().into_owned(),
                        size: self.clip.len() as u64,
                        crc: None,
                        item: Some(item),
                        blake3: Some(blake3::hash(&self.clip).to_hex().to_string()),
                    },
                )
                .await
                .expect("recorded")
        );
    }

    /// Give the import a film in the library.
    async fn has_its_film(&mut self) {
        self.f.app.services.config.transcode_scratch_floor = 0;
        self.f
            .app
            .services
            .catalog
            .titles
            .create(catalog_title(
                "title-synthetic",
                scryer_domain::MediaFacet::Movie,
                &[],
            ))
            .await
            .expect("title stored");
    }

    /// Give the import a film in the library and a profile that encodes.
    async fn encodes_titles(&mut self) {
        self.has_its_film().await;
        self.f.app.services.library.media_analyzer = Arc::new(DiscTitleAnalyzer);
        let profile = self
            .f
            .profile("Archive", TranscodeHardware::PreferGpu)
            .await;
        self.f
            .app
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
    }

    fn titles_report(
        &self,
        ends: &[(&str, Option<scryer_domain::OpticalTitleReason>)],
    ) -> scryer_domain::OpticalReadReport {
        scryer_domain::OpticalReadReport {
            reader: Some(scryer_domain::OpticalReaderKind::MakeMkv),
            titles: ends
                .iter()
                .map(|(id, reason)| scryer_domain::OpticalTitleRead {
                    disc_title_id: (*id).into(),
                    reason: *reason,
                })
                .collect(),
            ..Default::default()
        }
    }
}

/// Chosen titles are read alone only from a disc in the drive of a
/// connected worker whose registered MakeMKV reads titles; anything else says
/// why, and leaves the whole disc.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn chosen_titles_are_offered_only_where_makemkv_reads_them() {
    use crate::optical::refusal::{self, OpticalReason};
    use scryer_domain::{OpticalCopyMode, OpticalDiscType};
    use scryer_transcode_link::checkin::{Reader, ReaderKind, ReaderMissing, Registration};
    let read = running_titles_read().await;
    let app = &read.f.app;
    let makemkv = |title_read, missing, registration| Reader {
        kind: ReaderKind::MakeMkv,
        version: None,
        ready: missing == ReaderMissing::None,
        missing,
        registration,
        title_read,
        key_unused: false,
    };
    let mut row = read.imports.optical_rows.lock().await[0].clone();
    row.worker_id = read.worker.clone();
    row.disc_type = Some(OpticalDiscType::BluRay);
    // No library decides who may see it yet: its owner does.
    row.library_id = None;
    row.created_by = read.f.admin.id.clone();
    read.imports.optical_rows.lock().await[0] = row.clone();
    let said = |readers: Vec<Reader>, disc| {
        for worker in read.f.link.optical.lock().unwrap().iter_mut() {
            worker.optical.as_mut().expect("optical").readers = readers.clone();
        }
        let mut row = row.clone();
        row.disc_type = Some(disc);
        app.optical_titles_mode(&row)
            .err()
            .and_then(|error| error.reason())
    };
    let (none, missing) = (ReaderMissing::None, ReaderMissing::Registration);
    let blu_ray = OpticalDiscType::BluRay;
    let unavailable = OpticalReason::TitlesModeUnavailable.code();
    for (readers, disc, reason) in [
        (vec![], blu_ray, Some(unavailable)),
        (vec![makemkv(false, none, None)], blu_ray, Some(unavailable)),
        (
            vec![makemkv(true, missing, None)],
            blu_ray,
            Some(refusal::OpticalReason::ReaderRegistrationRequired.code()),
        ),
        (
            vec![makemkv(true, none, Some(Registration::None))],
            blu_ray,
            Some(refusal::OpticalReason::ReaderRegistrationRequired.code()),
        ),
        (
            vec![makemkv(true, none, Some(Registration::Worker))],
            OpticalDiscType::Dvd,
            None,
        ),
        (
            vec![makemkv(true, none, Some(Registration::Worker))],
            OpticalDiscType::Uhd,
            None,
        ),
        (vec![makemkv(true, none, None)], blu_ray, None),
    ] {
        assert_eq!(said(readers.clone(), disc), reason, "{readers:?} {disc:?}");
    }

    let id = row.id.as_str();
    let choices = app.optical_copy_choices(&read.f.admin, id).await.unwrap();
    assert!(choices.titles);
    // Left to Scryer, half of the disc's title data is read alone and all of
    // it as the whole disc. A mode the start names stands. The disc has two
    // titles, each of a clip of its own.
    let folder = crate::optical::folder::import_folder(read.scratch.path(), id).expect("a folder");
    std::fs::remove_dir_all(folder).expect("the fixture's folder");
    crate::optical::folder::store_navigation_blocking(
        read.scratch.path(),
        id,
        &crate::optical::titles::tests::frame(&crate::optical::titles::tests::disc_of_two_clips()),
    )
    .expect("navigation");
    let titles = |ids: &[&str]| -> Vec<scryer_domain::OpticalSelectedTitle> {
        ids.iter()
            .map(|id| scryer_domain::OpticalSelectedTitle {
                disc_title_id: (*id).into(),
                episode_ids: Vec::new(),
            })
            .collect()
    };
    let (whole, selected) = (OpticalCopyMode::WholeDisc, OpticalCopyMode::SelectedTitles);
    for (named, ids, mode) in [
        (None, &["00001"][..], selected),
        (None, &["00002"], selected),
        (None, &["00001", "00002"], whole),
        (None, &["99999"], whole),
        (Some(whole), &["00001"], whole),
        (Some(selected), &["00001", "00002"], selected),
    ] {
        let read = app.optical_read_mode(&row, named, &titles(ids)).await;
        assert_eq!(read.unwrap(), mode, "{named:?} {ids:?}");
    }
    // The reader the operator chose reads only whole discs, and so does what
    // is left when MakeMKV could not scan the disc.
    let mut freemkv = row.clone();
    freemkv.reader_choice = Some(scryer_domain::OpticalReaderKind::FreeMkv);
    let mut unscanned = row.clone();
    unscanned.title_scan = scryer_domain::OpticalTitleScan::Failed;
    for row in [freemkv, unscanned] {
        let read = app.optical_read_mode(&row, None, &titles(&["00001"])).await;
        assert_eq!(read.unwrap(), whole);
    }
    // A worker that reads only the stretches of clips a title plays needs
    // neither MakeMKV's titles nor its scan for a Blu-ray. A DVD, and a disc
    // FreeMKV is to read, are read whole; so is every disc of one without.
    let reads_ranges = |clip_ranges| {
        for worker in read.f.link.optical.lock().unwrap().iter_mut() {
            let optical = worker.optical.as_mut().expect("optical");
            optical.readers.clear();
            optical.clip_ranges = clip_ranges;
        }
    };
    let mut dvd = row.clone();
    dvd.disc_type = Some(OpticalDiscType::Dvd);
    let mut unscanned = row.clone();
    unscanned.title_scan = scryer_domain::OpticalTitleScan::Failed;
    let mut freemkv = row.clone();
    freemkv.reader_choice = Some(scryer_domain::OpticalReaderKind::FreeMkv);
    for (clip_ranges, row, ids, mode) in [
        (true, &row, &["00001"][..], selected),
        (true, &unscanned, &["00002"], selected),
        (true, &row, &["00001", "00002"], whole),
        (true, &row, &["99999"], whole),
        (true, &dvd, &["00001"], whole),
        (true, &freemkv, &["00001"], whole),
        (false, &row, &["00001"], whole),
    ] {
        reads_ranges(clip_ranges);
        let read = app.optical_read_mode(row, None, &titles(ids)).await;
        assert_eq!(read.unwrap(), mode, "{clip_ranges} {ids:?}");
    }
    // Denied: a caller who may resolve no imports. Wrong object: one who
    // may, for an import another user started.
    let mut member = test_user_with_app_permissions("member", AppPermissionMask::NONE);
    let denied = app.optical_copy_choices(&member, id).await;
    assert!(
        matches!(denied, Err(AppError::UnauthorizedReason { .. })),
        "{denied:?}"
    );
    member.authorization.default_library =
        scryer_domain::LibraryPermissionMask::RESOLVE_IMPORTS.normalized_for_storage();
    let wrong = app.optical_copy_choices(&member, id).await;
    assert_eq!(
        wrong.expect_err("refused").reason(),
        Some(refusal::OpticalReason::ImportNotFound.code())
    );
    read.f.link.optical.lock().unwrap().clear();
    let choices = app.optical_copy_choices(&read.f.admin, id).await.unwrap();
    assert!(!choices.titles);
    let read = app.optical_read_mode(&row, None, &titles(&["00001"])).await;
    assert_eq!(read.unwrap(), whole);
}

/// Each title of a read of chosen titles stands alone: the one MakeMKV
/// wrote is kept in the import's folder and, under a quality profile that
/// names no transcode profile, is placed as it arrived with nothing asked
/// and no worker given it. The other is held with why it did not arrive.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_of_chosen_titles_keeps_each_that_arrived_and_says_why_another_did_not() {
    use crate::optical::{chosen_titles, refusal::PassReason};
    use crate::transcode_profiles::{BUILT_IN_REMUX_PROFILE_ID, TranscodeProfileKind};
    use crate::transcoding::jobs::{ProofGate, disc::DiscStage};
    use scryer_domain::{
        DiscImportTitleState::{Held, Running},
        OpticalReadPhase, OpticalTitleReason,
    };
    let mut read = running_titles_read().await;
    read.has_its_film().await;
    read.f.names_no_transcode_profile().await;
    // The read's own files are placed; the title is held as its placement
    // begins.
    let gate = Arc::new(ProofGate::default());
    gate.release.add_permits(1);
    read.f.app.hold_transcode_placements(gate.clone());
    let neighbour = read.scratch.path().join("r1-another.mkv");
    std::fs::write(&neighbour, b"neighbour").expect("a neighbour");
    read.accept_title(0).await;
    let report = read.titles_report(&[
        ("00001", None),
        ("00002", Some(OpticalTitleReason::ReadError)),
    ]);
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_DISC_UNREADABLE",
        Some(PassReason::DiscUnreadable),
        report,
    )
    .await;

    let job = read.f.job("read-job").await;
    assert_eq!(job.state, TranscodeJobState::Placed);
    assert_eq!(
        last_read_change(&read.imports).await.0,
        OpticalReadPhase::Ready
    );
    let kept = chosen_titles::title_path(read.scratch.path(), RUNNING_READ, "00001").unwrap();
    assert_eq!(std::fs::read(&kept).expect("the title"), read.clip);
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour");
    let holds: Vec<_> = disc_title_holds(&read.imports, &format!("import-{RUNNING_READ}"))
        .await
        .into_iter()
        .map(|(id, state, reason, _, _)| (id, state, reason))
        .collect();
    assert_eq!(
        holds,
        [
            ("00001".into(), Running, None),
            (
                "00002".into(),
                Held,
                Some(OpticalTitleReason::ReadError.as_str().to_string())
            ),
        ]
    );
    let row = {
        use crate::ImportRepository;
        read.imports
            .optical_import_summary(RUNNING_READ)
            .await
            .unwrap()
            .unwrap()
    };
    assert!(!row.unreadable_pending);

    tokio::time::timeout(Duration::from_secs(60), gate.entered.acquire_many(2))
        .await
        .expect("the title's placement began")
        .expect("gate open")
        .forget();
    let import = format!("import-{RUNNING_READ}");
    let id = read
        .f
        .app
        .open_disc_import_title_job(&import, "00001")
        .await
        .expect("read")
        .expect("the title's job");
    let job = read.f.job(&id).await;
    assert_eq!(job.state, TranscodeJobState::Assembling);
    assert_eq!(job.profile_id, BUILT_IN_REMUX_PROFILE_ID);
    assert_eq!(job.plan.profile.kind, TranscodeProfileKind::Remux);
    assert_eq!(job.disc.expect("a disc title").stage, DiscStage::Remux);
    assert_eq!(job.output_path.as_deref(), Some(&*kept.to_string_lossy()));
    let started = read.f.link.started.lock().unwrap();
    assert!(started.iter().all(|(_, start)| start.job_id != id));
}

/// A read of only the clip stretches its titles play holds each title by its
/// own: the one whose stretch the drive could not read is held with that,
/// and the other is remuxed from its stretch, kept in the import's folder.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_stretch_that_failed_holds_only_the_titles_that_play_it() {
    use crate::optical::{chosen_titles, refusal::PassReason};
    use crate::transcode_profiles::TranscodeProfileKind;
    use scryer_domain::{
        DiscImportTitleState::{Held, Running},
        OpticalReadPhase, OpticalTitleReason,
    };
    let mut read = running_ranges_read().await;
    read.has_its_film().await;
    read.f.names_no_transcode_profile().await;
    at_the_last_attempt(&mut read.f).await;
    let neighbour = read.scratch.path().join("r1-another.m2ts");
    std::fs::write(&neighbour, b"neighbour").expect("a neighbour");
    // The worker sent both stretches, and vouches for the first alone.
    read.accept_title(0).await;
    read.accept_title(1).await;
    let report = read.titles_report(&[
        ("00001", None),
        ("00002", Some(OpticalTitleReason::ReadError)),
    ]);
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_READER_READ_ERROR",
        Some(PassReason::DriveReadError),
        report,
    )
    .await;

    assert_eq!(
        last_read_change(&read.imports).await.0,
        OpticalReadPhase::Ready
    );
    let import = format!("import-{RUNNING_READ}");
    let holds: Vec<_> = disc_title_holds(&read.imports, &import)
        .await
        .into_iter()
        .map(|(id, state, reason, _, _)| (id, state, reason))
        .collect();
    assert_eq!(
        holds,
        [
            ("00001".into(), Running, None),
            (
                "00002".into(),
                Held,
                Some(OpticalTitleReason::ReadError.as_str().to_string())
            ),
        ]
    );
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour");

    let id = read
        .f
        .app
        .open_disc_import_title_job(&import, "00001")
        .await
        .expect("read")
        .expect("the title's job");
    let job = read.f.job(&id).await;
    assert_eq!(job.plan.profile.kind, TranscodeProfileKind::Remux);
    let disc = job.disc.expect("a disc title");
    let titles = chosen_titles::titles_folder(read.scratch.path(), RUNNING_READ).unwrap();
    assert_eq!(disc.root, titles.to_string_lossy());
    assert_eq!(disc.items.len(), 1);
    let item = &disc.items[0];
    assert_eq!((item.offset, item.length), (0, read.clip.len() as u64));
    assert_eq!(
        std::fs::read(titles.join(&item.clip_path)).expect("its stretch"),
        read.clip
    );
    // The stretch no title that arrived plays was not kept.
    let stretches = std::fs::read_dir(&titles)
        .unwrap()
        .filter(|entry| {
            entry
                .as_ref()
                .is_ok_and(|entry| entry.path().extension().is_some_and(|ext| ext == "m2ts"))
        })
        .count();
    assert_eq!(stretches, 1);
}

/// The titles of a disc read whole for a quality profile that names no
/// transcode profile are copied from it, and nothing is encoded. A quality
/// profile that is gone holds them instead.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_disc_is_remuxed_for_a_quality_profile_without_a_transcode_profile() {
    use crate::transcode_profiles::{BUILT_IN_REMUX_PROFILE_ID, TranscodeProfileKind};
    use scryer_domain::DiscImportTitleState::{Held, Running};
    const ID: &str = "3e7a9c41-5b2d-4f68-9d03-7c1e4a8b6f25";
    for exists in [true, false] {
        let (f, imports, scratch) = disc_copy_fixture().await;
        if exists {
            f.names_no_transcode_profile().await;
        } else {
            f.app
                .services
                .config
                .transcode_profiles
                .clear_quality_profile_transcoding("profile")
                .await
                .expect("no transcode profile");
        }
        seed_read_disc(
            &f,
            &imports,
            scratch.path(),
            ID,
            scryer_domain::OpticalReaderKind::FreeMkv,
            &["00001", "00002"],
        )
        .await;
        f.app.queue_optical_titles_if_ready(ID).await;
        let import = format!("import-{ID}");
        let holds: Vec<_> = disc_title_holds(&imports, &import)
            .await
            .into_iter()
            .map(|(_, state, reason, _, _)| (state, reason))
            .collect();
        if !exists {
            let gone = crate::optical::refusal::OpticalReason::ProfileNotFound.code();
            let held = (Held, Some(gone.to_string()));
            assert_eq!(holds, [held.clone(), held]);
            continue;
        }
        assert_eq!(holds, [(Running, None), (Running, None)]);
        for title in ["00001", "00002"] {
            let id = f
                .app
                .open_disc_import_title_job(&import, title)
                .await
                .expect("read")
                .expect("the title's copy is queued");
            let job = f.job(&id).await;
            assert_eq!(job.state, TranscodeJobState::Queued);
            assert_eq!(job.profile_id, BUILT_IN_REMUX_PROFILE_ID);
            assert_eq!(job.plan.profile.kind, TranscodeProfileKind::Remux);
        }
    }
}

/// Every chosen title arrived and MakeMKV only cannot vouch for them: its
/// pass ends as an unreadable disc's, which the import does not repeat, as
/// the disc was read. Damage a reader reports is still told as it was.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_that_sent_every_file_is_not_told_as_an_unreadable_disc() {
    use crate::optical::refusal::PassReason;
    use scryer_domain::{
        OpticalFileDoubt, OpticalReadPhase, OpticalReadReport, OpticalReaderKind,
        OpticalReaderTried, OpticalUnreadableFile,
    };
    let unreadable = PassReason::DiscUnreadable;
    let told = |report: OpticalReadReport| OpticalReadReport {
        tried: vec![OpticalReaderTried {
            reader: OpticalReaderKind::MakeMkv,
            end: Some(unreadable.code().into()),
            cause: None,
            read_bytes: None,
            total_bytes: None,
        }],
        detail: Some("synthetic worker detail".into()),
        ..report
    };
    let end = |read: RunningRead, report| async move {
        read.end(
            TranscodePassOutcome::Failed,
            unreadable.code(),
            Some(unreadable),
            report,
        )
        .await;
        assert_eq!(
            last_read_change(&read.imports).await.0,
            OpticalReadPhase::Ready
        );
        let (_, kept) = read.imports.read_reports.lock().await[0].clone();
        assert_eq!(kept.tried.len(), 1);
        (kept.detail, kept.tried[0].end.clone())
    };
    for accepted in [true, false] {
        let read = running_titles_read().await;
        if accepted {
            accept_unvouched_ahead(&read.f, &read.imports).await;
        }
        read.accept_title(0).await;
        read.accept_title(1).await;
        let report = told(read.titles_report(&[("00001", None), ("00002", None)]));
        assert_eq!(end(read, report).await, (None, None), "{accepted}");
    }
    let as_told = (
        Some("synthetic worker detail".to_string()),
        Some(unreadable.code().to_string()),
    );
    for (doubt, expected) in [
        (OpticalFileDoubt::Unvouched, (None, None)),
        (OpticalFileDoubt::Reported, as_told),
    ] {
        let read = running_read(OpticalReaderKind::MakeMkv).await;
        read.accept_file().await;
        let report = told(OpticalReadReport {
            reader: Some(OpticalReaderKind::MakeMkv),
            unreadable: vec![OpticalUnreadableFile {
                path: "BDMV/STREAM/00001.m2ts".into(),
                bytes: None,
                doubt,
            }],
            ..Default::default()
        });
        assert_eq!(end(read, report).await, expected, "{doubt:?}");
    }
}

/// A read of chosen titles that delivered none fails with its own reason,
/// and a title whose file arrived but whose end the worker did not name is
/// none.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_read_of_chosen_titles_that_delivered_none_fails() {
    use crate::optical::refusal::{self, PassReason};
    use scryer_domain::{OpticalReadPhase, OpticalTitleReason};
    let mut read = running_titles_read().await;
    at_the_last_attempt(&mut read.f).await;
    read.accept_title(0).await;
    let report = read.titles_report(&[("00002", Some(OpticalTitleReason::Failed))]);
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_DISC_UNREADABLE",
        Some(PassReason::DiscUnreadable),
        report,
    )
    .await;
    assert_eq!(
        last_read_change(&read.imports).await,
        (
            OpticalReadPhase::Paused,
            Some(refusal::OpticalReason::DiscUnreadable.code().into()),
            true
        )
    );
    assert_eq!(read.ejected(), 0);
}

/// Scryer restarts while the disc is read: what was mapped before the read
/// applies when it ends, with nothing more asked.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_mapping_applies_to_a_read_that_outlived_a_restart() {
    use scryer_domain::DiscImportTitleState::Running;
    let mut read = running_titles_read().await;
    read.encodes_titles().await;

    read.f.app = restarted(&read.f);
    read.accept_title(0).await;
    read.accept_title(1).await;
    let report = read.titles_report(&[("00001", None), ("00002", None)]);
    read.end(TranscodePassOutcome::Done, "PASS_DONE", None, report)
        .await;

    let import = format!("import-{RUNNING_READ}");
    let holds = disc_title_holds(&read.imports, &import).await;
    assert!(
        holds
            .iter()
            .all(|(_, state, reason, _, _)| *state == Running && reason.is_none()),
        "{holds:?}"
    );
}

/// A title that arrived as its own file goes straight on from it with
/// nothing accepted, though its reader's pass ended as an unreadable disc's:
/// no worker copies anything of the disc, and a profile that encodes has the
/// MKV as its source. The file stays in the import's folder when
/// that job ends, for a retry.
#[cfg(feature = "runtime-media-analysis")]
#[tokio::test]
async fn a_chosen_title_is_transcoded_from_its_own_file() {
    use crate::optical::{chosen_titles, refusal::PassReason};
    use crate::transcoding::jobs::disc::DiscStage;
    let mut read = running_titles_read().await;
    read.encodes_titles().await;
    read.accept_title(0).await;
    let report = read.titles_report(&[("00001", None)]);
    read.end(
        TranscodePassOutcome::Failed,
        "PASS_DISC_UNREADABLE",
        Some(PassReason::DiscUnreadable),
        report,
    )
    .await;

    let import = format!("import-{RUNNING_READ}");
    let id = read
        .f
        .app
        .open_disc_import_title_job(&import, "00001")
        .await
        .expect("read")
        .expect("the title's job");
    let job = wait_for("the title to go on to its encode", || async {
        let job = read.f.job(&id).await;
        job.disc
            .as_ref()
            .is_some_and(|disc| disc.stage == DiscStage::Encode)
            .then_some(job)
    })
    .await;
    let kept = chosen_titles::title_path(read.scratch.path(), RUNNING_READ, "00001").unwrap();
    assert_eq!(job.source_path, kept.to_string_lossy());
    assert_eq!(job.source_size, read.clip.len() as u64);
    assert_eq!(job.state, TranscodeJobState::Queued);

    read.f
        .app
        .cancel_transcode_job_now(&id)
        .await
        .expect("cancelled");
    scratch_tidied(&read.f.app).await;
    assert_eq!(std::fs::read(&kept).expect("the title"), read.clip);
}
