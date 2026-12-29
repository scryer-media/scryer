//! A use case with one optical import, a scratch folder of its own and a
//! link that records the previews it is given, for the menu and preview
//! tests.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use scryer_domain::{OpticalImport, OpticalReadPhase};

use crate::optical::previews::{OpticalPreviewChange, OpticalPreviewRecord, OpticalPreviewState};
use crate::transcoding::jobs::{
    OpticalRead, OpticalReadFile, TranscodeExecutorKind, TranscodeJob, TranscodeJobState,
    TranscodePiece, TranscodePlan, TranscodeSubject,
};
use crate::transcoding::workers::TranscodeWorkerConnections;
use crate::{AppResult, AppUseCase, User};

/// Answers one optical import's summary and keeps its previews' records;
/// everything else is empty.
#[derive(Default)]
pub(crate) struct OneImport {
    pub(crate) row: Mutex<Option<OpticalImport>>,
    pub(crate) previews: Mutex<Vec<OpticalPreviewRecord>>,
    pub(crate) early: Mutex<scryer_domain::OpticalEarlyPreviews>,
    /// Whether the import's copy has outlived its lifetime.
    pub(crate) lapsed: std::sync::atomic::AtomicBool,
    /// How many writes of preview changes it took.
    pub(crate) writes: std::sync::atomic::AtomicUsize,
}

#[async_trait]
impl crate::ImportRepository for OneImport {
    async fn queue_import_request(
        &self,
        _: crate::ClientJobLocator,
        _: String,
        _: String,
    ) -> AppResult<String> {
        Err(crate::AppError::Repository("not in this test".into()))
    }
    async fn get_import_by_id(&self, _: &str) -> AppResult<Option<crate::ImportRecord>> {
        Ok(None)
    }
    async fn update_import_status(
        &self,
        _: &str,
        _: scryer_domain::ImportStatus,
        _: Option<String>,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn update_import_transfer_progress(
        &self,
        _: &str,
        _: scryer_domain::ImportTransferPhase,
        _: i64,
        _: i64,
    ) -> AppResult<()> {
        Ok(())
    }
    async fn recover_stale_processing_imports(&self, _: i64) -> AppResult<u64> {
        Ok(0)
    }
    async fn recover_stale_processing_imports_for_type(
        &self,
        _: scryer_domain::ImportType,
        _: i64,
    ) -> AppResult<u64> {
        Ok(0)
    }
    async fn list_pending_imports(&self) -> AppResult<Vec<crate::ImportRecord>> {
        Ok(vec![])
    }
    async fn list_pending_imports_for_type(
        &self,
        _: scryer_domain::ImportType,
    ) -> AppResult<Vec<crate::ImportRecord>> {
        Ok(vec![])
    }
    async fn list_imports_for_identities(
        &self,
        _: &[crate::ClientJobLocator],
    ) -> AppResult<Vec<crate::ImportRecord>> {
        Ok(vec![])
    }
    async fn list_imports(&self, _: usize) -> AppResult<Vec<crate::ImportRecord>> {
        Ok(vec![])
    }
    async fn optical_import_summary(&self, id: &str) -> AppResult<Option<OpticalImport>> {
        Ok(self.row.lock().unwrap().clone().filter(|row| row.id == id))
    }
    async fn optical_drive_busy(&self, _: &str, _: &str) -> AppResult<bool> {
        let row = self.row.lock().unwrap();
        Ok(row.as_ref().is_some_and(|row| {
            !matches!(
                row.read_phase,
                OpticalReadPhase::None | OpticalReadPhase::Ready
            )
        }))
    }
    async fn note_optical_menu_fetch(
        &self,
        id: &str,
        outcome: scryer_domain::OpticalMenuFetch,
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        let mut row = self.row.lock().unwrap();
        let open = row
            .as_mut()
            .filter(|row| row.id == id && row.state == scryer_domain::OpticalImportState::Open);
        let Some(row) = open else {
            return Ok(false);
        };
        row.menu_fetch = Some(outcome);
        Ok(true)
    }
    async fn insert_optical_preview(&self, preview: &OpticalPreviewRecord) -> AppResult<()> {
        self.previews.lock().unwrap().push(preview.clone());
        Ok(())
    }
    async fn change_optical_previews(
        &self,
        changes: &[OpticalPreviewChange],
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<usize> {
        self.writes
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let mut previews = self.previews.lock().unwrap();
        let mut changed = 0;
        for change in changes {
            let Some(preview) = previews.iter_mut().find(|preview| {
                preview.job_id == change.job_id
                    && matches!(
                        preview.state,
                        OpticalPreviewState::Waiting | OpticalPreviewState::Running
                    )
            }) else {
                continue;
            };
            preview.state = change.state;
            preview.worker_id = change.worker_id.clone();
            preview.reason = change.reason.clone();
            changed += 1;
        }
        Ok(changed)
    }
    async fn delete_optical_preview(&self, job_id: &str) -> AppResult<()> {
        self.previews
            .lock()
            .unwrap()
            .retain(|preview| preview.job_id != job_id);
        Ok(())
    }
    async fn delete_optical_previews_of(&self, import_id: &str) -> AppResult<()> {
        self.previews
            .lock()
            .unwrap()
            .retain(|preview| preview.optical_import_id != import_id);
        Ok(())
    }
    async fn keep_optical_early_preview(
        &self,
        import_id: &str,
        still: &scryer_domain::OpticalEarlyStill,
    ) -> AppResult<bool> {
        if self.optical_import_summary(import_id).await?.is_none() {
            return Ok(false);
        }
        let mut early = self.early.lock().unwrap();
        early.stills.retain(|kept| kept.id != still.id);
        early.stills.push(*still);
        early
            .stills
            .sort_by_key(|still| (still.id.title, still.id.part, still.id.sample));
        Ok(true)
    }
    async fn end_optical_early_previews(
        &self,
        _: &str,
        end: &scryer_domain::OpticalEarlyPreviewsEnd,
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<()> {
        self.early.lock().unwrap().end = Some(end.clone());
        Ok(())
    }
    async fn optical_early_previews(
        &self,
        _: &str,
    ) -> AppResult<scryer_domain::OpticalEarlyPreviews> {
        Ok(self.early.lock().unwrap().clone())
    }
    async fn optical_early_preview(
        &self,
        _: &str,
        id: scryer_domain::OpticalEarlyStillId,
    ) -> AppResult<Option<scryer_domain::OpticalEarlyStill>> {
        let early = self.early.lock().unwrap();
        Ok(early.stills.iter().find(|still| still.id == id).copied())
    }
    async fn delete_optical_early_previews_of(&self, _: &str) -> AppResult<()> {
        *self.early.lock().unwrap() = Default::default();
        Ok(())
    }
    async fn end_open_optical_previews(
        &self,
        code: super::refusal::OpticalReason,
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<Vec<OpticalPreviewRecord>> {
        let mut previews = self.previews.lock().unwrap();
        let mut ended = Vec::new();
        for preview in previews.iter_mut() {
            if matches!(
                preview.state,
                OpticalPreviewState::Waiting | OpticalPreviewState::Running
            ) {
                ended.push(preview.clone());
                preview.state = OpticalPreviewState::Failed;
                preview.reason = Some(code.into());
            }
        }
        Ok(ended)
    }
    async fn optical_previews(&self) -> AppResult<Vec<OpticalPreviewRecord>> {
        Ok(self.previews.lock().unwrap().clone())
    }
    async fn cancel_optical_import(
        &self,
        id: &str,
        _: chrono::DateTime<chrono::Utc>,
    ) -> AppResult<bool> {
        let mut row = self.row.lock().unwrap();
        let Some(row) = row.as_mut().filter(|row| row.id == id) else {
            return Ok(false);
        };
        row.state = scryer_domain::OpticalImportState::Cancelled;
        Ok(true)
    }
    async fn ended_optical_imports_among(&self, ids: &[String]) -> AppResult<Vec<String>> {
        Ok(self
            .row
            .lock()
            .unwrap()
            .iter()
            .filter(|row| {
                row.state != scryer_domain::OpticalImportState::Open && ids.contains(&row.id)
            })
            .map(|row| row.id.clone())
            .collect())
    }
    async fn expire_optical_imports(
        &self,
        _: chrono::DateTime<chrono::Utc>,
        _: super::refusal::OpticalReason,
    ) -> AppResult<Vec<String>> {
        if !self.lapsed.load(std::sync::atomic::Ordering::SeqCst) {
            return Ok(Vec::new());
        }
        let mut row = self.row.lock().unwrap();
        let Some(row) = row.as_mut() else {
            return Ok(Vec::new());
        };
        row.state = scryer_domain::OpticalImportState::Expired;
        Ok(vec![row.id.clone()])
    }
}

/// Records the previews it is given; reports `workers` as making them.
#[derive(Default)]
pub(crate) struct PreviewLink {
    pub(crate) workers: Mutex<Vec<String>>,
    pub(crate) started: Mutex<Vec<(String, crate::optical::OpticalPreviewStart)>>,
    /// The jobs it was told to stop, with their workers.
    pub(crate) stopped: Mutex<Vec<(String, String)>>,
    /// Its starts and stops, in order.
    pub(crate) calls: Mutex<Vec<PreviewCall>>,
    /// The workers that say they are paused on their machine.
    pub(crate) paused: Mutex<Vec<String>>,
    /// What the workers report of their disc reading.
    pub(crate) optical: Mutex<Vec<crate::optical::inventory::OpticalWorker>>,
}

/// `workers` connected, each saying it is paused on its machine.
pub(crate) fn paused_workers(
    workers: &[String],
) -> std::collections::HashMap<String, crate::transcoding::workers::LiveTranscodeWorker> {
    use crate::transcoding::workers::{
        LiveTranscodeWorker, WorkerLiveStatus, check_in::WorkerHealth,
    };
    let live = || LiveTranscodeWorker {
        last_seen_at: chrono::Utc::now(),
        status: Some(WorkerLiveStatus {
            health_problems: vec![WorkerHealth::Paused],
            ..Default::default()
        }),
        trials: false,
    };
    workers
        .iter()
        .map(|worker| (worker.clone(), live()))
        .collect()
}

/// A preview's job pushed to a worker, or its stop.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum PreviewCall {
    Start(String),
    Stop(String),
}

#[async_trait]
impl TranscodeWorkerConnections for PreviewLink {
    async fn end_connections(&self, _: &str) {}

    fn live(
        &self,
    ) -> std::collections::HashMap<String, crate::transcoding::workers::LiveTranscodeWorker> {
        paused_workers(&self.paused.lock().unwrap())
    }

    fn disc_and_menu_workers(&self) -> Vec<String> {
        self.workers.lock().unwrap().clone()
    }

    fn optical_workers(&self) -> Vec<crate::optical::inventory::OpticalWorker> {
        self.optical.lock().unwrap().clone()
    }

    fn start_optical_preview(
        &self,
        worker_id: &str,
        start: &crate::optical::OpticalPreviewStart,
    ) -> bool {
        self.started
            .lock()
            .unwrap()
            .push((worker_id.to_owned(), start.clone()));
        self.calls
            .lock()
            .unwrap()
            .push(PreviewCall::Start(start.job_id.clone()));
        true
    }

    fn stop_transcode_job(&self, worker_id: &str, job_id: &str) {
        self.stopped
            .lock()
            .unwrap()
            .push((worker_id.to_owned(), job_id.to_owned()));
        self.calls
            .lock()
            .unwrap()
            .push(PreviewCall::Stop(job_id.to_owned()));
    }
}

pub(crate) const IMPORT_ID: &str = "0b8f6f0c-5d0e-4f43-9d7c-6a0f3e2d1c4b";

pub(crate) struct Harness {
    pub(crate) app: AppUseCase,
    pub(crate) admin: User,
    pub(crate) link: Arc<PreviewLink>,
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) imports: Arc<OneImport>,
    pub(crate) scratch: tempfile::TempDir,
}

impl Harness {
    pub(crate) fn new(phase: OpticalReadPhase) -> Self {
        let (mut app, admin) = crate::lib_tests::bootstrap();
        let scratch = tempfile::tempdir().unwrap();
        let imports = Arc::new(OneImport::default());
        let link = Arc::new(PreviewLink::default());
        app.services.workflow.imports = imports.clone();
        app.services.config.transcode_worker_connections = link.clone();
        app.services.config.transcode_scratch = Some(scratch.path().to_path_buf());
        let mut row = OpticalImport::navigating(
            IMPORT_ID.into(),
            admin.id.clone(),
            "worker".into(),
            "drive".into(),
            chrono::Utc::now(),
        );
        row.read_phase = phase;
        *imports.row.lock().unwrap() = Some(row);
        // As the dispatcher's start leaves it.
        app.runtime.imports.optical_previews.mark_restored();
        Self {
            app,
            admin,
            link,
            imports,
            scratch,
        }
    }

    pub(crate) fn scratch(&self) -> &Path {
        self.scratch.path()
    }

    /// The previews and indexes the use case holds.
    pub(crate) fn previews(&self) -> Arc<crate::optical::previews::OpticalPreviews> {
        self.app.runtime.imports.optical_previews.clone()
    }

    /// The menu language the use case draws in now.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) async fn menu_language(&self) -> Option<&'static str> {
        crate::media::language::two_letter_language_code(&self.app.metadata_language().await)
    }

    /// The import's folder, made with its `nav/` and `tree/` when it is not
    /// there yet.
    pub(crate) fn import_folder(&self) -> PathBuf {
        let folder = crate::optical::folder::import_folder(self.scratch(), IMPORT_ID).unwrap();
        if folder.is_dir() {
            return folder;
        }
        crate::optical::folder::create_import_folder_blocking(self.scratch(), IMPORT_ID).unwrap()
    }
}

impl Harness {
    /// Give the import the read `job`, as its start leaves both.
    pub(crate) async fn start_read(&self, job: &TranscodeJob) {
        if let Some(row) = self.imports.row.lock().unwrap().as_mut() {
            row.read_job_id = Some(job.id.clone());
        }
        let jobs = &self.app.services.config.transcode_jobs;
        assert!(jobs.insert_if_none_open(job).await.unwrap());
    }

    /// Store what the read `job` came to.
    pub(crate) async fn store_read(&self, job: &TranscodeJob) {
        let jobs = &self.app.services.config.transcode_jobs;
        jobs.update(job, None).await.unwrap();
    }

    /// Set the phase of the import's read.
    #[cfg_attr(not(feature = "runtime-media-analysis"), allow(dead_code))]
    pub(crate) fn set_phase(&self, phase: OpticalReadPhase) {
        if let Some(row) = self.imports.row.lock().unwrap().as_mut() {
            row.read_phase = phase;
        }
    }
}

/// The first run of a read of the whole disc for the import, of `files`
/// with their lengths, none delivered.
pub(crate) fn read_job(files: &[(&str, u64)]) -> TranscodeJob {
    let now = chrono::Utc::now();
    TranscodeJob {
        id: "read-job".into(),
        subject: TranscodeSubject::OpticalDisc {
            optical_import_id: IMPORT_ID.into(),
        },
        title_id: "title".into(),
        facet: None,
        episode_id: None,
        profile_id: String::new(),
        profile_revision: 0,
        executor: TranscodeExecutorKind::RemoteWorker,
        state: TranscodeJobState::Running,
        worker_id: Some("worker".into()),
        run: 1,
        failed_runs: 0,
        confirmed_segments: 0,
        plan: TranscodePlan::optical_read(),
        ledger: Default::default(),
        disc: None,
        optical: Some(OpticalRead::new(
            "worker".into(),
            "drive".into(),
            "ab".repeat(32),
            vec![scryer_domain::OpticalReaderKind::FreeMkv],
            files
                .iter()
                .map(|(path, length)| OpticalReadFile {
                    path: (*path).into(),
                    length: *length,
                })
                .collect(),
        )),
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
        queued_by: None,
        queued_at: now,
        started_at: Some(now),
        updated_at: now,
        finished_at: None,
        original: None,
        started_by: crate::JobTriggerSource::Manual,
        started_by_ref_id: Some(IMPORT_ID.into()),
        placement_settle: false,
    }
}

/// File `item` of [`read_job`]'s run, accepted at `path`.
pub(crate) fn piece(item: u32, path: &Path, size: u64) -> TranscodePiece {
    TranscodePiece {
        run: 1,
        segment: Some(item),
        path: path.to_string_lossy().into_owned(),
        size,
        crc: None,
        item: Some(item),
        blake3: None,
    }
}

/// A caller with no library permission at all.
pub(crate) fn stranger() -> User {
    crate::identity::authorization::caller_without_permissions("stranger")
}
