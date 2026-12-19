//! A use case with one optical import, a scratch folder of its own and a
//! link that records the previews it is given, for the menu and preview
//! tests.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use scryer_domain::{OpticalImport, OpticalReadPhase};

use crate::transcoding::workers::TranscodeWorkerConnections;
use crate::{AppResult, AppUseCase, User};

/// Answers one optical import's summary; everything else is empty.
#[derive(Default)]
pub(crate) struct OneImport {
    pub(crate) row: Mutex<Option<OpticalImport>>,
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
        Ok(self
            .row
            .lock()
            .unwrap()
            .clone()
            .filter(|row| row.id == id))
    }
}

/// Records the previews it is given; reports `workers` as making them.
#[derive(Default)]
pub(crate) struct PreviewLink {
    pub(crate) workers: Mutex<Vec<String>>,
    pub(crate) started: Mutex<Vec<(String, crate::optical::OpticalPreviewStart)>>,
}

#[async_trait]
impl TranscodeWorkerConnections for PreviewLink {
    async fn end_connections(&self, _: &str) {}

    fn preview_workers(&self) -> Vec<String> {
        self.workers.lock().unwrap().clone()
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
        true
    }
}

pub(crate) const IMPORT_ID: &str = "0b8f6f0c-5d0e-4f43-9d7c-6a0f3e2d1c4b";

pub(crate) struct Harness {
    pub(crate) app: AppUseCase,
    pub(crate) admin: User,
    pub(crate) link: Arc<PreviewLink>,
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
        Self {
            app,
            admin,
            link,
            scratch,
        }
    }

    pub(crate) fn scratch(&self) -> &Path {
        self.scratch.path()
    }

    /// The import's folder, made with its `nav/` and `tree/`.
    pub(crate) fn import_folder(&self) -> PathBuf {
        crate::optical::folder::create_import_folder_blocking(self.scratch(), IMPORT_ID).unwrap()
    }
}

/// A caller with no library permission at all.
pub(crate) fn stranger() -> User {
    let mut user = User::new_admin("stranger");
    user.authorization = scryer_domain::UserAuthorization {
        loaded: true,
        ..Default::default()
    };
    user
}
