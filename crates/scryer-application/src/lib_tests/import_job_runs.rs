//! An import's job run: its streams report their progress to the run, and
//! the run's cancel reaches the import's streams at the stop points they
//! already have.

use super::*;
use crate::import_workflow::job_run::{ImportJobRun, ImportRunEnd, ImportRunStart};

fn app_with_recorded_runs() -> (AppUseCase, Arc<RecordingJobRunRepo>) {
    let harness = bootstrap_media_request_app();
    let job_runs = Arc::new(RecordingJobRunRepo::default());
    let app = harness
        .app
        .with_test_overrides(|services| services.with_job_runs(job_runs.clone()));
    (app, job_runs)
}

fn owner() -> User {
    library_permission_user_with_grants("import-run-owner", &[])
}

fn start(owner: &User) -> ImportRunStart {
    ImportRunStart {
        job_key: JobKey::DownloadImport,
        trigger_source: JobTriggerSource::Manual,
        owner_user_id: Some(owner.id.clone()),
        title_id: Some("title-synthetic".to_string()),
    }
}

async fn stream_of(app: &AppUseCase, import_id: &str) -> crate::services::ActiveImportStreamHandle {
    app.runtime
        .imports
        .active_streams
        .register(
            import_id,
            "library-synthetic",
            MediaFacet::Movie,
            Path::new("/srv/fixture-media/downloads/sample.mkv"),
            Path::new("/srv/fixture-media/library/sample.mkv"),
        )
        .await
}

#[tokio::test]
async fn an_import_run_carries_its_streams_progress() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let run = ImportJobRun::start(&app, "import-progress", start(&owner))
        .await
        .expect("the run is recorded");
    let run_id = run.run_id().to_string();
    let stored = job_runs.get_job_run(&run_id).await.unwrap().unwrap();
    assert_eq!(stored.job_key, JobKey::DownloadImport);
    assert_eq!(stored.status, JobRunStatus::Running);
    assert_eq!(stored.actor_user_id.as_deref(), Some(owner.id.as_str()));
    assert_eq!(
        stored.activity.subject.title_id.as_deref(),
        Some("title-synthetic")
    );

    let first = stream_of(&app, "import-progress").await;
    let second = stream_of(&app, "import-progress").await;
    let other = stream_of(&app, "another-import").await;
    let tracker = &app.runtime.jobs.job_run_tracker;
    let progress_now = || async {
        tracker
            .active_run(&run_id)
            .await
            .expect("the run is active")
            .activity
            .progress
    };
    let copying = scryer_domain::ImportTransferPhase::Copying;

    first.update_transfer(copying, 0, 4_096).await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(0));
    assert_eq!(progress.total, Some(4_096));
    assert_eq!(progress.unit, Some(JobProgressUnit::Bytes));
    assert_eq!(progress.phase.as_deref(), Some("COPYING"));

    // The run counts every stream of the import, and only of the import.
    second.update_transfer(copying, 512, 1_024).await;
    other.update_transfer(copying, 2_048, 8_192).await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(512));
    assert_eq!(progress.total, Some(5_120));

    // The phase is the phase of the stream that is working.
    first.update_transfer(copying, 4_096, 4_096).await;
    first.mark_finalizing().await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(4_608));
    assert_eq!(progress.phase.as_deref(), Some("FINALIZING"));

    // A stream that ended still counts.
    first.finish().await;
    second.update_transfer(copying, 1_024, 1_024).await;
    let progress = progress_now().await;
    assert_eq!(progress.done, Some(5_120));
    assert_eq!(progress.total, Some(5_120));
    assert_eq!(progress.phase.as_deref(), Some("COPYING"));
    // Progress is held in memory until the run ends.
    assert!(
        job_runs
            .get_job_run(&run_id)
            .await
            .unwrap()
            .unwrap()
            .activity
            .progress
            .is_empty()
    );
    second.finish().await;
    other.finish().await;

    run.finish(ImportRunEnd {
        status: JobRunStatus::Completed,
        summary_text: Some("imported".to_string()),
        stopped_by_cancel: false,
    })
    .await;
    // The end stores the run's last progress with its outcome.
    let ended = job_runs.get_job_run(&run_id).await.unwrap().unwrap();
    assert_eq!(ended.status, JobRunStatus::Completed);
    assert_eq!(ended.activity.progress.done, Some(5_120));
    assert_eq!(ended.activity.progress.total, Some(5_120));
    assert_eq!(ended.activity.progress.unit, Some(JobProgressUnit::Bytes));
    assert_eq!(ended.activity.progress.phase.as_deref(), Some("COPYING"));
    assert!(tracker.active_run(&run_id).await.is_none());
}

#[tokio::test]
async fn cancelling_an_import_run_stops_its_streams_where_they_can_stop() {
    let (app, job_runs) = app_with_recorded_runs();
    let owner = owner();
    let run = ImportJobRun::start(&app, "import-cancel", start(&owner))
        .await
        .expect("the run is recorded");
    let run_id = run.run_id().to_string();
    let queued = stream_of(&app, "import-cancel").await;
    let finalizing = stream_of(&app, "import-cancel").await;
    finalizing.mark_finalizing().await;
    let other = stream_of(&app, "another-import").await;

    let cancelling = app.cancel_job_run(&owner, &run_id).await.unwrap();

    assert_eq!(cancelling.status, JobRunStatus::Cancelling);
    assert!(queued.cancellation_token().is_cancelled());
    assert!(
        !finalizing.cancellation_token().is_cancelled(),
        "a stream past its last stop point finishes"
    );
    assert!(!other.cancellation_token().is_cancelled());
    // A stream the import starts after the cancel stops at its queued point.
    let later = stream_of(&app, "import-cancel").await;
    assert!(later.cancellation_token().is_cancelled());

    // The import records a cancelled import as skipped.
    run.finish(ImportRunEnd {
        status: JobRunStatus::Completed,
        summary_text: Some("skipped".to_string()),
        stopped_by_cancel: true,
    })
    .await;
    let ended = job_runs.get_job_run(&run_id).await.unwrap().unwrap();
    assert_eq!(ended.status, JobRunStatus::Cancelled);
    // Once the run ended, the import's streams start as they always did.
    let after = stream_of(&app, "import-cancel").await;
    assert!(!after.cancellation_token().is_cancelled());
    for stream in [queued, finalizing, other, later, after] {
        stream.finish().await;
    }
}

#[test]
fn a_manual_import_pass_ends_its_run_by_the_status_it_leaves() {
    for (status, run_status) in [
        (ImportStatus::Completed, JobRunStatus::Completed),
        (ImportStatus::Skipped, JobRunStatus::Completed),
        (ImportStatus::Failed, JobRunStatus::Failed),
        (ImportStatus::Pending, JobRunStatus::Warning),
        (ImportStatus::Processing, JobRunStatus::Warning),
    ] {
        let end = ImportRunEnd::from_manual(&status);
        assert_eq!(end.status, run_status, "{status:?}");
        assert_eq!(end.summary_text.as_deref(), Some(status.as_str()));
    }
}

#[test]
fn an_import_error_ends_its_run_failed_unless_it_waits_for_the_operator() {
    let cancelled = ImportRunEnd::from_error(&AppError::Canceled("stopped".to_string()));
    assert_eq!(cancelled.status, JobRunStatus::Failed);
    assert!(cancelled.stopped_by_cancel);
    let failed = ImportRunEnd::from_error(&AppError::Repository("store down".to_string()));
    assert_eq!(failed.status, JobRunStatus::Failed);
    assert!(!failed.stopped_by_cancel);
}

/// Places a file the way the copy lane does for destinations named
/// `placed-*`: it leaves its queued point and writes its staged name. Every
/// other destination waits at its queued point. Either way it reports its
/// destination once it is there, and stops when the stream is cancelled.
struct StagingImporter {
    reached: tokio::sync::mpsc::UnboundedSender<PathBuf>,
}

#[async_trait]
impl FileImporter for StagingImporter {
    async fn snapshot_import_source(
        &self,
        _source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot> {
        Err(AppError::Repository("not used".into()))
    }

    async fn import_file(
        &self,
        _source: &Path,
        _dest: &Path,
        _mode: scryer_domain::ImportMode,
        _expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        Err(AppError::Repository("not used".into()))
    }

    async fn remove_import_source_after_verified_import(
        &self,
        _guard: scryer_domain::ImportSourceCleanupGuard,
        _dest: &Path,
    ) -> AppResult<()> {
        Err(AppError::Repository("not used".into()))
    }

    async fn import_file_verified_with_execution_context(
        &self,
        _source: &Path,
        dest: &Path,
        _mode: scryer_domain::ImportMode,
        _expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        _progress: Option<crate::ImportFileTransferProgressSender>,
        _permissions: &crate::ImportFilePermissions,
        context: &crate::ImportFileExecutionContext,
        _depth: crate::location::model::VerificationDepth,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        let placing = dest
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with("placed-"));
        if placing {
            context.mark_active_import_placing().await;
            context.mark_active_import_copying().await;
            std::fs::write(crate::import_staging_path(dest), b"partial copy").unwrap();
        }
        self.reached.send(dest.to_path_buf()).unwrap();
        context
            .cancellation_token()
            .expect("an import stream carries its cancellation")
            .cancelled()
            .await;
        Err(AppError::Canceled("import cancelled".into()))
    }
}

fn app_with_staging_importer() -> (AppUseCase, tokio::sync::mpsc::UnboundedReceiver<PathBuf>) {
    let (reached, receiver) = tokio::sync::mpsc::unbounded_channel();
    let harness = bootstrap_media_request_app();
    let app = harness.app.with_test_overrides(|services| {
        services
            .with_job_runs(Arc::new(RecordingJobRunRepo::default()))
            .with_file_importer(Arc::new(StagingImporter { reached }))
    });
    (app, receiver)
}

fn spawn_import(
    app: &AppUseCase,
    import_id: &str,
    source: PathBuf,
    dest: PathBuf,
) -> tokio::task::JoinHandle<AppResult<crate::import_workflow::CoordinatedImportFileResult>> {
    let app = app.clone();
    let import_id = import_id.to_string();
    tokio::spawn(async move {
        crate::import_workflow::import_file_with_record_progress(
            &app,
            &import_id,
            "library-synthetic",
            &MediaFacet::Movie,
            &crate::import_workflow::ImportDestinationOwnership::title(),
            &source,
            &dest,
            scryer_domain::ImportMode::HardlinkOrCopy,
            None,
            None,
        )
        .await
    })
}

/// Both staged spellings beside `dest`, written as files the import did not
/// make.
fn unrelated_staged_names(dest: &Path) -> [PathBuf; 2] {
    let names = [
        crate::import_staging_path(dest),
        dest.with_extension("tmp_import"),
    ];
    for name in &names {
        std::fs::write(name, b"not this import's").unwrap();
    }
    names
}

const STREAM_BOUND: std::time::Duration = std::time::Duration::from_secs(30);

async fn settle(
    import: tokio::task::JoinHandle<AppResult<crate::import_workflow::CoordinatedImportFileResult>>,
) {
    let result = tokio::time::timeout(STREAM_BOUND, import)
        .await
        .expect("the cancelled import ends")
        .unwrap();
    assert!(matches!(result, Err(AppError::Canceled(_))));
}

#[tokio::test]
async fn a_stream_cancelled_before_it_started_leaves_the_staged_names_beside_it() {
    let (app, mut reached) = app_with_staging_importer();
    let owner = owner();
    let run = ImportJobRun::start(&app, "import-never-started", start(&owner))
        .await
        .expect("the run is recorded");
    let run_id = run.run_id().to_string();
    let folder = tempfile::tempdir().unwrap();
    let dest = folder.path().join("Synthetic.Feature.2001.mkv");
    let kept = unrelated_staged_names(&dest);

    app.cancel_job_run(&owner, &run_id).await.unwrap();
    let import = spawn_import(
        &app,
        "import-never-started",
        folder.path().join("source.mkv"),
        dest.clone(),
    );
    tokio::time::timeout(STREAM_BOUND, reached.recv())
        .await
        .expect("the stream reaches its queued point");
    settle(import).await;

    for name in &kept {
        assert_eq!(std::fs::read(name).unwrap(), b"not this import's");
    }
    run.finish(ImportRunEnd {
        status: JobRunStatus::Completed,
        summary_text: Some("skipped".to_string()),
        stopped_by_cancel: true,
    })
    .await;
}

#[tokio::test]
async fn a_run_cancel_stops_every_stream_and_clears_only_what_a_started_one_staged() {
    let (app, mut reached) = app_with_staging_importer();
    let owner = owner();
    let run = ImportJobRun::start(&app, "import-mixed", start(&owner))
        .await
        .expect("the run is recorded");
    let run_id = run.run_id().to_string();
    let folder = tempfile::tempdir().unwrap();
    let placed = folder.path().join("placed-Synthetic.Feature.2002.mkv");
    let queued = folder.path().join("Synthetic.Feature.2003.mkv");
    let kept = unrelated_staged_names(&queued);

    let first = spawn_import(
        &app,
        "import-mixed",
        folder.path().join("first.mkv"),
        placed.clone(),
    );
    let second = spawn_import(
        &app,
        "import-mixed",
        folder.path().join("second.mkv"),
        queued.clone(),
    );
    for _ in 0..2 {
        tokio::time::timeout(STREAM_BOUND, reached.recv())
            .await
            .expect("each stream reaches its point");
    }
    assert!(crate::import_staging_path(&placed).exists());

    app.cancel_job_run(&owner, &run_id).await.unwrap();
    settle(first).await;
    settle(second).await;

    // The started stream's own staged copy is cleared; the queued stream's
    // neighbours are not.
    assert!(!crate::import_staging_path(&placed).exists());
    for name in &kept {
        assert_eq!(std::fs::read(name).unwrap(), b"not this import's");
    }
    assert!(
        app.runtime
            .imports
            .active_streams
            .snapshot()
            .await
            .is_empty()
    );
    run.finish(ImportRunEnd {
        status: JobRunStatus::Completed,
        summary_text: Some("skipped".to_string()),
        stopped_by_cancel: true,
    })
    .await;
}

/// Records what each import says becomes of its source, then stops it.
struct SourceFateImporter {
    seen: tokio::sync::mpsc::UnboundedSender<crate::ImportSourceAfterImport>,
}

#[async_trait]
impl FileImporter for SourceFateImporter {
    async fn snapshot_import_source(
        &self,
        _source: &Path,
    ) -> AppResult<scryer_domain::ImportSourceSnapshot> {
        Err(AppError::Repository("not used".into()))
    }

    async fn import_file(
        &self,
        _source: &Path,
        _dest: &Path,
        _mode: scryer_domain::ImportMode,
        _expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        Err(AppError::Repository("not used".into()))
    }

    async fn remove_import_source_after_verified_import(
        &self,
        _guard: scryer_domain::ImportSourceCleanupGuard,
        _dest: &Path,
    ) -> AppResult<()> {
        Err(AppError::Repository("not used".into()))
    }

    async fn import_file_verified_with_execution_context(
        &self,
        _source: &Path,
        _dest: &Path,
        _mode: scryer_domain::ImportMode,
        _expected_source: Option<&scryer_domain::ImportSourceSnapshot>,
        _progress: Option<crate::ImportFileTransferProgressSender>,
        _permissions: &crate::ImportFilePermissions,
        context: &crate::ImportFileExecutionContext,
        _depth: crate::location::model::VerificationDepth,
    ) -> AppResult<scryer_domain::ImportFileResult> {
        self.seen.send(context.source_after_import()).unwrap();
        Err(AppError::Canceled("placement not under test".into()))
    }
}

#[tokio::test]
async fn an_import_tells_the_importer_what_becomes_of_its_source() {
    let (seen, mut fates) = tokio::sync::mpsc::unbounded_channel();
    let app = bootstrap_media_request_app()
        .app
        .with_test_overrides(|services| {
            services.with_file_importer(Arc::new(SourceFateImporter { seen }))
        });
    let folder = tempfile::tempdir().unwrap();
    for (mode, expected) in [
        (
            scryer_domain::ImportMode::Move,
            crate::ImportSourceAfterImport::Disposable,
        ),
        (
            scryer_domain::ImportMode::HardlinkOrCopy,
            crate::ImportSourceAfterImport::Kept,
        ),
    ] {
        let result = crate::import_workflow::import_file_with_record_progress(
            &app,
            "import-source-fate",
            "library-synthetic",
            &MediaFacet::Movie,
            &crate::import_workflow::ImportDestinationOwnership::title(),
            &folder.path().join("source.mkv"),
            &folder.path().join("Fixture Movie (2000).mkv"),
            mode,
            None,
            None,
        )
        .await;
        assert!(matches!(result, Err(AppError::Canceled(_))));
        assert_eq!(fates.try_recv().ok(), Some(expected));
    }
}

#[tokio::test]
async fn undoing_a_placed_source_never_removes_it() {
    use crate::import_workflow::PlacedFileUndo;

    let folder = tempfile::tempdir().unwrap();
    let source = folder.path().join("Fixture.Movie.2000.mkv");
    let placed = folder.path().join("Fixture Movie (2000).mkv");
    let neighbour = folder.path().join("Fixture Movie (2000).nfo");
    std::fs::write(&placed, b"the only copy").unwrap();
    std::fs::write(&neighbour, b"neighbour").unwrap();

    PlacedFileUndo::Leave.undo(&placed).await;
    assert_eq!(std::fs::read(&placed).unwrap(), b"the only copy");

    // Its own path holds another file: both stay.
    std::fs::write(&source, b"another file").unwrap();
    let put_back = PlacedFileUndo::PutBack(source.clone());
    put_back.undo(&placed).await;
    assert_eq!(std::fs::read(&placed).unwrap(), b"the only copy");
    assert_eq!(std::fs::read(&source).unwrap(), b"another file");

    std::fs::remove_file(&source).unwrap();
    put_back.undo(&placed).await;
    assert!(!placed.exists());
    assert_eq!(std::fs::read(&source).unwrap(), b"the only copy");

    // A second undo finds nothing to put back.
    put_back.undo(&placed).await;
    assert_eq!(std::fs::read(&source).unwrap(), b"the only copy");
    assert_eq!(std::fs::read(&neighbour).unwrap(), b"neighbour");
}
