use super::*;
use async_trait::async_trait;

struct MarkingDownloadClient {
    marked_client_ids: Mutex<Vec<String>>,
    marked_imported: Mutex<Vec<crate::DownloadClientMarkImportedRequest>>,
    calls: AtomicUsize,
    failures_before_success: usize,
}

impl Default for MarkingDownloadClient {
    fn default() -> Self {
        Self::new(0)
    }
}

impl MarkingDownloadClient {
    fn new(failures_before_success: usize) -> Self {
        Self {
            marked_client_ids: Mutex::new(Vec::new()),
            marked_imported: Mutex::new(Vec::new()),
            calls: AtomicUsize::new(0),
            failures_before_success,
        }
    }

    fn call_count(&self) -> usize {
        self.calls.load(Ordering::SeqCst)
    }
}

#[async_trait]
impl DownloadClient for MarkingDownloadClient {
    async fn submit_download(&self, _: &DownloadClientAddRequest) -> AppResult<DownloadGrabResult> {
        Err(AppError::Repository("not needed in test".to_string()))
    }

    async fn mark_imported_non_destructive_for_client_id(
        &self,
        client_id: &str,
        request: &crate::DownloadClientMarkImportedRequest,
    ) -> AppResult<()> {
        self.marked_client_ids
            .lock()
            .await
            .push(client_id.to_string());
        self.marked_imported.lock().await.push(request.clone());
        let attempt = self.calls.fetch_add(1, Ordering::SeqCst);
        if attempt < self.failures_before_success {
            Err(AppError::Repository("transient mark failure".to_string()))
        } else {
            Ok(())
        }
    }
}

struct TorrentOnlyPluginProvider;

impl crate::DownloadClientPluginProvider for TorrentOnlyPluginProvider {
    fn client_for_config(
        &self,
        _: &scryer_domain::DownloadClientConfig,
    ) -> Option<std::sync::Arc<dyn crate::DownloadClient>> {
        None
    }

    fn available_provider_types(&self) -> Vec<String> {
        vec!["qbittorrent".to_string()]
    }

    fn accepted_inputs_for_provider(&self, provider_type: &str) -> Vec<String> {
        if provider_type.eq_ignore_ascii_case("qbittorrent") {
            vec!["magnet_uri".to_string()]
        } else {
            Vec::new()
        }
    }
}

#[tokio::test]
async fn apply_result_marks_verified_already_present_skip_imported() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let app = build_app(
        vec![title],
        vec![collection],
        vec![episode],
        vec![build_artifact_with_result(
            "dl-1",
            Some("ep-1"),
            "Show.S01E01.mkv",
            "already_present",
        )],
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("episode already imported".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert_eq!(td.status, TrackedDownloadStatus::Ok);
    assert!(td.status_messages.is_empty());
}

#[tokio::test]
async fn apply_result_terminalizes_verified_all_ignored_skip_as_successful_no_op() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let mut episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    episode.monitored = false;
    let app = build_app(
        vec![title],
        vec![collection],
        vec![episode],
        vec![build_artifact_with_result(
            "dl-1",
            Some("ep-1"),
            "Show.S01E01.mkv",
            "ignored",
        )],
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result = failed_execution_result("all source videos were intentionally ignored");
    result.decision = ImportDecision::Skipped;
    result.skip_reason = None;

    assert!(apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert_eq!(td.status, TrackedDownloadStatus::Ok);
    assert!(td.status_messages.is_empty());
}

#[tokio::test]
async fn unavailable_artifact_evidence_keeps_already_present_import_retryable() {
    let app = build_app_with_import_artifact_repository(
        vec![build_title("title-1", "Show", MediaFacet::Series)],
        vec![build_collection("season-1", "title-1", "1")],
        vec![build_episode("ep-1", "title-1", "season-1", "1", "1", None)],
        Arc::new(UnavailableImportArtifactRepo),
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("episode already imported".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert!(td.import_execution_retry.is_some());
}

/// A pass that imports successfully but cannot yet be verified complete goes
/// back to ImportPending behind the execution backoff. Passes that make no
/// progress keep growing that backoff; a pass that imports something new
/// resets it so a client still delivering files is picked up promptly.
#[tokio::test]
async fn apply_result_backs_off_unverified_import_until_progress() {
    // A season pack with one of two monitored episodes imported never verifies.
    let app = build_app(
        vec![build_title("title-1", "Show", MediaFacet::Series)],
        vec![build_collection("season-1", "title-1", "1")],
        vec![
            build_episode("ep-1", "title-1", "season-1", "1", "1", None),
            build_episode("ep-2", "title-1", "season-1", "1", "2", None),
        ],
        vec![build_artifact("dl-1", "ep-1", "Show.S01E01.mkv")],
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01.Complete.1080p.WEB-DL");
    let base = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Imported,
        skip_reason: None,
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01.Complete.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01.Complete.1080p.WEB-DL".to_string(),
        dest_path: Some("/library/Show/Season 01/Show - S01E01.mkv".to_string()),
        quality: None,
        episode_ids: vec!["ep-1".to_string()],
        file_size_bytes: None,
        link_type: None,
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    // First pass imported one file: pending, behind the first backoff step.
    assert!(!apply_import_result(&app, &mut td, base.clone(), 1).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    let retry = td
        .import_execution_retry
        .clone()
        .expect("unverified import schedules a backoff");
    assert_eq!(retry.attempts, 1);
    assert!(retry.next_retry_at > Utc::now());
    assert!(
        td.status_messages[0]
            .text
            .starts_with("Import partially completed"),
        "{:?}",
        td.status_messages
    );
    assert!(
        td.status_messages[0].text.contains("Retrying at"),
        "{:?}",
        td.status_messages
    );

    // A retry that imports nothing new (the source no longer shows a video,
    // but earlier passes already succeeded) must not reset the backoff; it
    // grows.
    let no_progress = ImportResult {
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::NoVideoFiles),
        dest_path: None,
        episode_ids: vec![],
        ..base.clone()
    };
    assert!(!apply_import_result(&app, &mut td, no_progress, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(
        td.import_execution_retry
            .as_ref()
            .map(|retry| retry.attempts),
        Some(2)
    );

    // A pass that imported another file is progress: the backoff restarts.
    assert!(!apply_import_result(&app, &mut td, base, 1).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(
        td.import_execution_retry
            .as_ref()
            .map(|retry| retry.attempts),
        Some(1)
    );
}

fn unverified_partial_pack_app() -> AppUseCase {
    // One of three monitored episodes imported: the pack does not verify
    // until the rest land.
    build_app(
        vec![build_title("title-1", "Quiet Harbour", MediaFacet::Series)],
        vec![build_collection("season-1", "title-1", "1")],
        vec![
            build_episode("ep-1", "title-1", "season-1", "1", "1", None),
            build_episode("ep-2", "title-1", "season-1", "1", "2", None),
            build_episode("ep-3", "title-1", "season-1", "1", "3", None),
        ],
        vec![build_artifact("dl-1", "ep-1", "quiet.harbour.s01e01.mkv")],
    )
}

fn pass_result(
    decision: ImportDecision,
    skip_reason: Option<ImportSkipReason>,
    release_title: &str,
    episode_ids: &[&str],
) -> ImportResult {
    ImportResult {
        import_id: "import-1".to_string(),
        decision,
        skip_reason,
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some(release_title.to_string()),
        source_path: format!("/downloads/{release_title}"),
        dest_path: None,
        quality: None,
        episode_ids: episode_ids.iter().map(|id| id.to_string()).collect(),
        file_size_bytes: None,
        link_type: None,
        error_message: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        declared_extent: None,
        source_fault: None,
    }
}

/// Runs one pass the way the executor measures it: successes read before and
/// after the pass records `recorded`, then the pass result applied with that
/// progress. Returns the progress and whether the download verified.
async fn apply_pass_recording(
    app: &AppUseCase,
    td: &mut TrackedDownload,
    recorded: ImportArtifact,
    result: ImportResult,
) -> (ImportPassProgress, bool) {
    let before = recorded_import_successes(app, td, None)
        .await
        .expect("artifact evidence before the pass");
    app.services
        .workflow
        .import_artifacts
        .insert_artifact(recorded)
        .await
        .expect("record pass artifact");
    let after = recorded_import_successes(app, td, None)
        .await
        .expect("artifact evidence after the pass");
    let progress = import_pass_progress(&before, &after);
    let verified = apply_import_pass_result(app, td, result, progress, None, None).await;
    (progress, verified)
}

/// A repeat pass that writes another success row for a source and episode
/// that had already landed is not progress: the execution backoff keeps
/// growing instead of restarting at its first step.
#[tokio::test]
async fn repeat_success_row_for_the_same_source_does_not_reset_backoff() {
    let app = unverified_partial_pack_app();
    let release = "Quiet.Harbour.S01.1080p.WEB-DL";
    let mut td = build_tracked_download("title-1", "series", release);
    td.import_execution_retry = Some(crate::tracked_downloads::ImportExecutionRetryState {
        attempts: 1,
        next_retry_at: Utc::now(),
        cause: crate::tracked_downloads::RetryCause::Failure,
    });

    let scheduled_from = Utc::now();
    let (progress, verified) = apply_pass_recording(
        &app,
        &mut td,
        build_artifact_with_result(
            "dl-1",
            Some("ep-1"),
            "quiet.harbour.s01e01.mkv",
            "already_present",
        ),
        pass_result(ImportDecision::Imported, None, release, &["ep-1"]),
    )
    .await;
    let scheduled_until = Utc::now();

    assert!(!verified);
    assert_eq!(progress.success_rows_this_pass, 1);
    assert_eq!(progress.new_units_this_pass, 0);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    let retry = td
        .import_execution_retry
        .clone()
        .expect("unverified import keeps its backoff");
    assert_eq!(retry.attempts, 2);
    let second_step = crate::tracked_downloads::import_execution_retry_delay(2);
    assert!(retry.next_retry_at >= scheduled_from + second_step);
    assert!(retry.next_retry_at <= scheduled_until + second_step);
}

/// A pass that lands a source file with no earlier success is progress and
/// restarts the execution backoff.
#[tokio::test]
async fn success_for_a_new_source_resets_backoff() {
    let app = unverified_partial_pack_app();
    let release = "Quiet.Harbour.S01.1080p.WEB-DL";
    let mut td = build_tracked_download("title-1", "series", release);
    td.import_execution_retry = Some(crate::tracked_downloads::ImportExecutionRetryState {
        attempts: 3,
        next_retry_at: Utc::now(),
        cause: crate::tracked_downloads::RetryCause::Failure,
    });

    let (progress, verified) = apply_pass_recording(
        &app,
        &mut td,
        build_artifact("dl-1", "ep-2", "quiet.harbour.s01e02.mkv"),
        pass_result(ImportDecision::Imported, None, release, &["ep-2"]),
    )
    .await;

    assert!(!verified);
    assert_eq!(progress.success_rows_this_pass, 1);
    assert_eq!(progress.new_units_this_pass, 1);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(
        td.import_execution_retry
            .as_ref()
            .map(|retry| retry.attempts),
        Some(1)
    );
}

/// A season pack whose pass placed every episode verifies, but the same pass
/// with one member refused for the operator to reconcile blocks the download
/// with that member's code. The episodes it placed keep their success rows,
/// and the backoff is cleared rather than grown.
#[tokio::test]
async fn a_pack_with_a_member_to_reconcile_is_blocked_and_keeps_what_it_placed() {
    let release = "Quiet.Harbour.S01.1080p.WEB-DL";
    let full_pack_app = || {
        build_app(
            vec![build_title("title-1", "Quiet Harbour", MediaFacet::Series)],
            vec![build_collection("season-1", "title-1", "1")],
            vec![
                build_episode("ep-1", "title-1", "season-1", "1", "1", None),
                build_episode("ep-2", "title-1", "season-1", "1", "2", None),
            ],
            vec![build_artifact("dl-1", "ep-1", "quiet.harbour.s01e01.mkv")],
        )
    };

    let app = full_pack_app();
    let mut td = build_tracked_download("title-1", "series", release);
    let (_, verified) = apply_pass_recording(
        &app,
        &mut td,
        build_artifact("dl-1", "ep-2", "quiet.harbour.s01e02.mkv"),
        pass_result(ImportDecision::Imported, None, release, &["ep-2"]),
    )
    .await;
    assert!(verified, "the same pass without the refusal verifies");
    assert_eq!(td.state, TrackedDownloadState::Imported);

    let app = full_pack_app();
    let mut td = build_tracked_download("title-1", "series", release);
    td.import_execution_retry = Some(crate::tracked_downloads::ImportExecutionRetryState {
        attempts: 2,
        next_retry_at: Utc::now(),
        cause: crate::tracked_downloads::RetryCause::Failure,
    });
    let mut result = pass_result(ImportDecision::Imported, None, release, &["ep-2"]);
    result.needs_reconciliation = true;
    result.reason_code = Some(
        crate::ImportReason::DestinationContentDiffers
            .code()
            .to_string(),
    );
    result.error_message = Some("an extra file's destination holds other content".to_string());
    let (progress, verified) = apply_pass_recording(
        &app,
        &mut td,
        build_artifact("dl-1", "ep-2", "quiet.harbour.s01e02.mkv"),
        result,
    )
    .await;

    assert!(!verified);
    assert_eq!(progress.new_units_this_pass, 1);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Error);
    assert_eq!(
        td.client_item.attention_reason_code.as_deref(),
        Some(crate::ImportReason::DestinationContentDiffers.code())
    );
    assert_eq!(
        td.client_item.attention_reason.as_deref(),
        Some("an extra file's destination holds other content")
    );
    assert!(td.import_execution_retry.is_none());
    let placed = recorded_import_successes(&app, &td, None)
        .await
        .expect("artifact evidence after the block");
    assert_eq!(
        import_pass_progress(&RecordedImportSuccesses::from_artifacts(&[]), &placed)
            .new_units_this_pass,
        2,
        "both placed episodes keep their success rows"
    );
}

/// When the expected episodes cannot be resolved, a pass that recorded a
/// success row with no rejections is still accepted, even when that row only
/// repeats an earlier success for the same source.
#[tokio::test]
async fn repeat_already_present_pass_keeps_unresolved_fallback_acceptance() {
    let app = build_app(
        vec![build_title("title-1", "Lantern Cove", MediaFacet::Series)],
        vec![],
        vec![],
        vec![build_artifact_with_result(
            "dl-1",
            None,
            "Lantern.Cove.S01E01.mkv",
            "imported",
        )],
    );
    let release = "Lantern.Cove.S01E01.1080p.WEB-DL";
    let mut td = build_tracked_download("title-1", "series", release);
    assert!(matches!(
        expected_episode_units(&app, &td).await,
        ExpectedEpisodeResolution::Unresolved
    ));

    let (progress, verified) = apply_pass_recording(
        &app,
        &mut td,
        build_artifact_with_result("dl-1", None, "Lantern.Cove.S01E01.mkv", "already_present"),
        pass_result(
            ImportDecision::Skipped,
            Some(ImportSkipReason::AlreadyImported),
            release,
            &[],
        ),
    )
    .await;

    assert_eq!(progress.success_rows_this_pass, 1);
    assert_eq!(progress.new_units_this_pass, 0);
    assert!(verified);
    assert_eq!(td.state, TrackedDownloadState::Imported);
}

/// Asserts a download stopped retrying at the stalled-pass limit, with the
/// coded reason on the queue item and no retry scheduled.
fn assert_blocked_at_retry_limit(td: &TrackedDownload) {
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked, "{td:?}");
    assert!(td.import_execution_retry.is_none(), "{td:?}");
    assert_eq!(
        td.stalled_import_passes,
        crate::tracked_downloads::IMPORT_STALLED_PASS_LIMIT
    );
    assert_eq!(
        td.client_item.attention_reason_code.as_deref(),
        Some(crate::ImportReason::RetryLimitReached.code())
    );
    assert_eq!(
        crate::tracked_downloads::ImportBlockedReason::after_import(td),
        crate::tracked_downloads::ImportBlockedReason::RetryLimitReached
    );
}

/// The same per-file error a retry cannot change (the episode path's
/// `MEDIA_ROOT_REQUIRED` refusal) is retried behind the backoff, and the
/// download stops at the stalled-pass limit instead of retrying forever. The
/// operator's retry starts the count again.
#[tokio::test]
async fn deterministic_failed_execution_blocks_at_the_retry_limit() {
    let app = build_app(
        vec![build_title("title-1", "Lantern Cove", MediaFacet::Series)],
        vec![build_collection("season-1", "title-1", "1")],
        vec![build_episode("ep-1", "title-1", "season-1", "1", "1", None)],
        Vec::new(),
    );
    let mut td = build_tracked_download("title-1", "series", "Lantern.Cove.S01E01.1080p.WEB-DL");
    let result = failed_execution_result(
        "0 imported, 0 skipped, 0 rejected, 1 failed. Last error: cannot safely upgrade \
         Lantern Cove because no configured media root could be resolved",
    );
    let limit = crate::tracked_downloads::IMPORT_STALLED_PASS_LIMIT;

    for attempt in 1..limit {
        assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
        assert_eq!(
            td.state,
            TrackedDownloadState::ImportPending,
            "pass {attempt}"
        );
        assert_eq!(td.stalled_import_passes, attempt, "pass {attempt}");
        assert_eq!(
            td.import_execution_retry
                .as_ref()
                .map(|retry| retry.attempts),
            Some(attempt),
            "pass {attempt}"
        );
    }
    assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
    assert_blocked_at_retry_limit(&td);

    td.reset_for_import_retry();
    assert_eq!(td.stalled_import_passes, 0);
    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.stalled_import_passes, 1);
}

/// A transient outcome (the source briefly unreadable) keeps retrying behind
/// the backoff, never counts toward the limit and never blocks.
#[tokio::test]
async fn transient_failed_execution_never_counts_toward_the_retry_limit() {
    let app = build_app(
        vec![build_title("title-1", "Lantern Cove", MediaFacet::Series)],
        vec![build_collection("season-1", "title-1", "1")],
        vec![build_episode("ep-1", "title-1", "season-1", "1", "1", None)],
        Vec::new(),
    );
    let mut td = build_tracked_download("title-1", "series", "Lantern.Cove.S01E01.1080p.WEB-DL");
    let mut result = failed_execution_result("the source share is not reachable right now");
    result.skip_reason = Some(ImportSkipReason::SourceUnavailable);

    for attempt in 1..=10u32 {
        assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
        assert_eq!(
            td.state,
            TrackedDownloadState::ImportPending,
            "pass {attempt}"
        );
        assert_eq!(td.stalled_import_passes, 0, "pass {attempt}");
    }
}

/// A source that refused the read for a cause only the operator can change
/// blocks the download on the first pass; every other fault keeps the
/// backoff and never counts toward the limit.
#[tokio::test]
async fn a_source_fault_decides_whether_a_failed_import_is_retried() {
    for fault in scryer_domain::ImportSourceFault::ALL {
        let app = build_app(
            vec![build_title("title-1", "Lantern Cove", MediaFacet::Series)],
            vec![build_collection("season-1", "title-1", "1")],
            vec![build_episode("ep-1", "title-1", "season-1", "1", "1", None)],
            Vec::new(),
        );
        let mut td =
            build_tracked_download("title-1", "series", "Lantern.Cove.S01E01.1080p.WEB-DL");
        let mut result = failed_execution_result("the source could not be read");
        result.skip_reason = Some(ImportSkipReason::SourceUnavailable);
        result.source_fault = Some(fault);

        assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
        assert_eq!(td.stalled_import_passes, 0, "{fault:?}");
        let reason = crate::tracked_downloads::ImportBlockedReason::after_import(&td);
        if fault.needs_operator() {
            assert_eq!(td.state, TrackedDownloadState::ImportBlocked, "{fault:?}");
            assert_eq!(td.import_retry_at(), None, "{fault:?}");
            assert_eq!(td.source_fault(), Some(fault));
            assert_eq!(
                reason,
                crate::tracked_downloads::ImportBlockedReason::SourceUnreadable(fault)
            );
            continue;
        }
        for attempt in 2..=8u32 {
            assert_eq!(td.state, TrackedDownloadState::ImportPending, "{fault:?}");
            assert_eq!(
                td.import_execution_retry
                    .as_ref()
                    .map(|retry| retry.attempts),
                Some(attempt - 1),
                "{fault:?}"
            );
            assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
        }
        assert_eq!(td.state, TrackedDownloadState::ImportPending, "{fault:?}");
        assert_eq!(td.stalled_import_passes, 0, "{fault:?}");
    }
}

/// A pack that can never verify (two of its three monitored episodes are not
/// in the download) writes another success row for the one episode it holds
/// on every pass. Each pass imports nothing new, so the download stops at the
/// stalled-pass limit.
#[tokio::test]
async fn unverifiable_partial_import_blocks_at_the_retry_limit() {
    let app = unverified_partial_pack_app();
    let release = "Lantern.Cove.S01.1080p.WEB-DL";
    let mut td = build_tracked_download("title-1", "series", release);
    let limit = crate::tracked_downloads::IMPORT_STALLED_PASS_LIMIT;

    for attempt in 1..=limit {
        let (progress, verified) = apply_pass_recording(
            &app,
            &mut td,
            build_artifact_with_result(
                "dl-1",
                Some("ep-1"),
                "quiet.harbour.s01e01.mkv",
                "already_present",
            ),
            pass_result(ImportDecision::Imported, None, release, &["ep-1"]),
        )
        .await;
        assert!(!verified, "pass {attempt}");
        assert_eq!(progress.new_units_this_pass, 0, "pass {attempt}");
        if attempt < limit {
            assert_eq!(
                td.state,
                TrackedDownloadState::ImportPending,
                "pass {attempt}"
            );
            assert_eq!(
                td.import_execution_retry
                    .as_ref()
                    .map(|retry| retry.attempts),
                Some(attempt),
                "pass {attempt}"
            );
        }
    }
    assert_blocked_at_retry_limit(&td);
}

/// A title with no catalogued episodes, an earlier success row, and an empty
/// download folder. Nothing can verify it, so each pass counts and the
/// download stops at the stalled-pass limit instead of retrying forever.
#[tokio::test]
async fn empty_folder_for_unresolved_title_blocks_at_the_retry_limit() {
    let app = build_app(
        vec![build_title("title-1", "Lantern Cove", MediaFacet::Series)],
        vec![],
        vec![],
        vec![build_artifact_with_result(
            "dl-1",
            None,
            "Lantern.Cove.S01E01.mkv",
            "imported",
        )],
    );
    let release = "Lantern.Cove.S01E01.1080p.WEB-DL";
    let empty_download = tempfile::tempdir().expect("empty download dir");
    let completed = build_completed_download(
        release,
        &empty_download.path().to_string_lossy(),
        Some("series"),
    );
    let mut td = build_tracked_download("title-1", "series", release);
    assert!(matches!(
        expected_episode_units(&app, &td).await,
        ExpectedEpisodeResolution::Unresolved
    ));
    let no_video = pass_result(
        ImportDecision::Skipped,
        Some(ImportSkipReason::NoVideoFiles),
        release,
        &[],
    );
    let limit = crate::tracked_downloads::IMPORT_STALLED_PASS_LIMIT;

    for attempt in 1..=limit {
        assert!(
            !apply_import_result_with_completed(
                &app,
                &mut td,
                no_video.clone(),
                0,
                Some(&completed),
                None,
            )
            .await
        );
        if attempt < limit {
            assert_eq!(
                td.state,
                TrackedDownloadState::ImportPending,
                "pass {attempt}"
            );
            assert!(td.no_video_import_retry.is_none(), "pass {attempt}");
        }
    }
    assert_blocked_at_retry_limit(&td);
}

#[tokio::test(start_paused = true)]
async fn verified_import_mark_retries_without_rolling_back_import() {
    let marker = Arc::new(MarkingDownloadClient::new(3));
    let app = build_app_with_download_client_configs_submissions_and_settings(
        vec![build_title("title-1", "Show", MediaFacet::Series)],
        vec![build_collection("season-1", "title-1", "1")],
        vec![build_episode("ep-1", "title-1", "season-1", "1", "1", None)],
        vec![build_artifact_with_result(
            "dl-1",
            Some("ep-1"),
            "Show.S01E01.mkv",
            "already_present",
        )],
        TestAppRepositories {
            download_client: marker.clone(),
            download_client_configs: Arc::new(NullDownloadClientConfigRepository),
            download_submissions: Arc::new(
                crate::null_repositories::NullDownloadSubmissionRepository,
            ),
            settings: Arc::new(crate::null_repositories::NullSettingsRepository),
        },
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: Some("/library/Show/Season 01/Show.S01E01.mkv".to_string()),
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("episode already imported".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::Imported);
    tokio::task::yield_now().await;
    assert_eq!(marker.call_count(), 1);

    for (delay, expected_calls) in [(15, 2), (30, 3), (60, 4)] {
        tokio::time::advance(std::time::Duration::from_secs(delay)).await;
        tokio::task::yield_now().await;
        assert_eq!(marker.call_count(), expected_calls);
        assert_eq!(td.state, TrackedDownloadState::Imported);
    }
}

#[tokio::test(start_paused = true)]
async fn verified_import_mark_stops_after_bounded_permanent_failures() {
    let marker = Arc::new(MarkingDownloadClient::new(usize::MAX));
    let app = build_app_with_download_client(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        marker.clone(),
    );
    let td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Imported,
        skip_reason: None,
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: Some("/library/Show/Season 01/Show.S01E01.mkv".to_string()),
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    schedule_non_destructive_import_mark(&app, &td, &result, None);
    tokio::task::yield_now().await;
    assert_eq!(marker.call_count(), 1);

    for (delay, expected_calls) in [(15, 2), (30, 3), (60, 4), (120, 5)] {
        tokio::time::advance(std::time::Duration::from_secs(delay)).await;
        tokio::task::yield_now().await;
        assert_eq!(marker.call_count(), expected_calls);
    }
    tokio::time::advance(std::time::Duration::from_mins(10)).await;
    tokio::task::yield_now().await;
    assert_eq!(marker.call_count(), 5);
}

#[tokio::test]
async fn verified_import_mark_uses_completed_client_identity() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let hash = "0123456789abcdef0123456789abcdef01234567";
    let client = Arc::new(MarkingDownloadClient::default());
    let mut artifact =
        build_artifact_with_result(hash, Some("ep-1"), "Show.S01E01.mkv", "already_present");
    artifact.source_client_id = Some("rtorrent-primary".to_string());
    artifact.source_system = "rtorrent".to_string();
    let app = build_app_with_download_client(
        vec![title],
        vec![collection],
        vec![episode],
        vec![artifact],
        client.clone(),
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    td.client_id = "rtorrent-primary".to_string();
    td.client_type = "rtorrent".to_string();
    td.client_item.client_id = td.client_id.clone();
    td.client_item.client_type = td.client_type.clone();
    td.client_item.download_client_item_id = hash.to_string();
    td.client_item.download_id = Some(hash.to_ascii_uppercase());
    let mut completed = build_completed_download(
        "Show.S01E01.1080p.WEB-DL",
        "/downloads/Show.S01E01.1080p.WEB-DL",
        Some("series"),
    );
    completed.client_id = "rtorrent-primary".to_string();
    completed.client_type = "rtorrent".to_string();
    completed.download_client_item_id = hash.to_string();
    completed.download_id = Some(hash.to_ascii_uppercase());
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        title_id: Some("title-1".to_string()),
        source_system: Some("rtorrent".to_string()),
        source_ref: Some(hash.to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: Some("/data/series/Show/Season 01/Show.S01E01.mkv".to_string()),
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: None,
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(
        apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None).await
    );
    // The mark runs on a spawned task; the mock counts the call only after it
    // has recorded the request, so the count is the signal the mark landed.
    crate::test_wait::wait_until("the client to be marked imported", || async {
        client.call_count() >= 1
    })
    .await;
    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert_eq!(client.call_count(), 1);

    let marked = client.marked_imported.lock().await;
    assert_eq!(marked.len(), 1);
    assert_eq!(marked[0].client_item_id, hash);
    assert_eq!(marked[0].info_hash.as_deref(), Some(hash));
    assert_eq!(marked[0].title_id.as_deref(), Some("title-1"));
    assert_eq!(marked[0].category.as_deref(), Some("series"));
    assert_eq!(
        marked[0].imported_path.as_deref(),
        Some("/data/series/Show/Season 01/Show.S01E01.mkv")
    );
    drop(marked);
    assert_eq!(
        client.marked_client_ids.lock().await.as_slice(),
        ["rtorrent-primary"]
    );
}

#[tokio::test]
async fn apply_result_does_not_mark_client_when_import_is_rejected() {
    let client = Arc::new(MarkingDownloadClient::default());
    let app = build_app_with_download_client(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        client.clone(),
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let completed = build_completed_download(
        "Show.S01E01.1080p.WEB-DL",
        "/downloads/Show.S01E01.1080p.WEB-DL",
        Some("series"),
    );
    let mut result = failed_execution_result("release language does not match the title");
    result.decision = ImportDecision::Rejected;
    result.release_burned = true;

    assert!(
        !apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None).await
    );
    assert!(client.marked_imported.lock().await.is_empty());
}

#[tokio::test]
async fn apply_result_does_not_mark_client_before_import_verification_succeeds() {
    let client = Arc::new(MarkingDownloadClient::default());
    let app = build_app_with_download_client(
        Vec::new(),
        Vec::new(),
        Vec::new(),
        Vec::new(),
        client.clone(),
    );
    let completed = build_completed_download(
        "Show.S01E01.1080p.WEB-DL",
        "/downloads/Show.S01E01.1080p.WEB-DL",
        Some("series"),
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");

    let mut partial = failed_execution_result("some import work completed");
    partial.decision = ImportDecision::Imported;
    assert!(
        !apply_import_result_with_completed(&app, &mut td, partial, 0, Some(&completed), None)
            .await
    );
    assert_eq!(td.state, TrackedDownloadState::ImportPending);

    assert!(
        !apply_import_result_with_completed(
            &app,
            &mut td,
            failed_execution_result("import execution failed"),
            0,
            Some(&completed),
            None,
        )
        .await
    );

    let mut unverified = failed_execution_result("no eligible video files found");
    unverified.decision = ImportDecision::Skipped;
    unverified.skip_reason = Some(ImportSkipReason::NoVideoFiles);
    assert!(
        !apply_import_result_with_completed(&app, &mut td, unverified, 0, Some(&completed), None)
            .await
    );
    assert!(client.marked_imported.lock().await.is_empty());
}

#[tokio::test]
async fn apply_result_keeps_rejected_already_imported_result_blocked() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let app = build_app(
        vec![title],
        vec![collection],
        vec![episode],
        vec![build_artifact_with_result(
            "dl-1",
            Some("ep-1"),
            "Show.S01E01.mkv",
            "already_present",
        )],
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Rejected,
        skip_reason: Some(ImportSkipReason::AlreadyImported),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("existing episode file is equal or better".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec!["existing episode file is equal or better".to_string()]
    );
}

#[tokio::test]
async fn apply_result_marks_burned_rejection_failed() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result = failed_execution_result("release language does not match the title");
    result.decision = ImportDecision::Rejected;
    result.release_burned = true;

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::Failed);
    assert_eq!(td.status, TrackedDownloadStatus::Error);
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec!["release language does not match the title".to_string()]
    );
    assert!(td.burned_by_import_gate);
}

#[tokio::test]
async fn apply_result_treats_burned_rule_block_as_final() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result =
        failed_execution_result("post-download rule(s) blocked import: language policy");
    result.decision = ImportDecision::Rejected;
    result.release_burned = true;

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::Failed);
    assert_eq!(td.status, TrackedDownloadStatus::Error);
    assert!(td.import_execution_retry.is_none());
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec!["post-download rule(s) blocked import: language policy".to_string()]
    );
}

#[tokio::test]
async fn quality_mismatch_hold_preserves_source_even_with_remove_failed_enabled() {
    let settings = Arc::new(super::route_gate::RoutingSettingsRepo::default());
    settings
        .set_routing(
            "movie",
            r#"{"client-1":{"enabled":true,"removeCompleted":true,"removeFailed":true}}"#,
        )
        .await;
    let app = build_app_with_download_client_configs_submissions_and_settings(
        vec![build_title("title-1", "Fixture Movie", MediaFacet::Movie)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        TestAppRepositories {
            download_client: Arc::new(NullDownloadClient),
            download_client_configs: Arc::new(NullDownloadClientConfigRepository),
            download_submissions: Arc::new(
                crate::null_repositories::NullDownloadSubmissionRepository,
            ),
            settings,
        },
    );
    let mut td = build_tracked_download("title-1", "movie", "Fixture.Movie.2160p");
    let dir = tempfile::tempdir().unwrap();
    let job = dir.path().join("job");
    std::fs::create_dir(&job).unwrap();
    let source = job.join("movie.mkv");
    let unrelated = dir.path().join("unrelated.mkv");
    std::fs::write(&source, b"source fixture").unwrap();
    std::fs::write(&unrelated, b"unrelated fixture").unwrap();
    let completed =
        build_completed_download("Fixture.Movie.2160p", job.to_str().unwrap(), Some("movie"));
    let mut result = failed_execution_result("release advertised 2160P but the file is 1440P");
    result.decision = ImportDecision::Rejected;
    result.skip_reason = Some(ImportSkipReason::PolicyMismatch);
    result.release_burned = false;
    result.source_path = source.to_string_lossy().into_owned();
    assert!(
        !apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None).await
    );
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert!(!td.burned_by_import_gate);
    assert_eq!(std::fs::read(source).unwrap(), b"source fixture");
    assert_eq!(std::fs::read(unrelated).unwrap(), b"unrelated fixture");
}

#[tokio::test]
async fn burned_usenet_rejection_deletes_the_mapped_job_directory() {
    let settings = Arc::new(super::route_gate::RoutingSettingsRepo::default());
    settings
        .set_routing(
            "movie",
            r#"{"client-1":{"enabled":true,"removeCompleted":true,"removeFailed":true}}"#,
        )
        .await;
    let app = build_app_with_download_client_configs_submissions_and_settings(
        vec![build_title("title-1", "Show", MediaFacet::Movie)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        TestAppRepositories {
            download_client: Arc::new(NullDownloadClient),
            download_client_configs: Arc::new(NullDownloadClientConfigRepository),
            download_submissions: Arc::new(
                crate::null_repositories::NullDownloadSubmissionRepository,
            ),
            settings,
        },
    );
    let mut td = build_tracked_download("title-1", "movie", "Show.S01E01.1080p.WEB-DL");
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let job_dir = temp_dir.path().join("completed/job");
    let source = job_dir.join("release/episode.mkv");
    std::fs::create_dir_all(source.parent().expect("source parent")).expect("create source");
    std::fs::write(&source, b"video").expect("write source");
    let completed = build_completed_download(
        "Show.S01E01.1080p.WEB-DL",
        job_dir.to_string_lossy().as_ref(),
        None,
    );
    let mut result = failed_execution_result("release language does not match the title");
    result.decision = ImportDecision::Rejected;
    result.release_burned = true;
    result.source_path = source.to_string_lossy().into_owned();

    assert!(
        !apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None).await
    );
    assert_eq!(td.state, TrackedDownloadState::Failed);
    assert!(!job_dir.exists());
}

/// A burned download that was found on a held share is removed there, not at
/// the folder of the same name the client reported.
#[tokio::test]
async fn a_burned_download_found_on_a_share_is_removed_from_the_share() {
    const JOB: &str = "complete/Synthetic.Job-GRP";
    const NEIGHBOUR: &str = "complete/Other.Job-GRP/other.mkv";
    let app = build_app_with_download_client_configs_submissions_and_settings(
        vec![build_title("title-1", "Show", MediaFacet::Movie)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        TestAppRepositories {
            download_client: Arc::new(NullDownloadClient),
            download_client_configs: Arc::new(NullDownloadClientConfigRepository),
            download_submissions: Arc::new(
                crate::null_repositories::NullDownloadSubmissionRepository,
            ),
            settings: Arc::new(super::route_gate::RoutingSettingsRepo::default()),
        },
    );
    let share = scryer_disk::test_support::TestShare::mount();
    let source = format!("{JOB}/release/episode.mkv");
    share.put_file(&source, b"synthetic video");
    share.put_file(NEIGHBOUR, b"someone else's");
    let local = tempfile::tempdir().expect("temp dir");
    let reported = local.path().join("Synthetic.Job-GRP");
    std::fs::create_dir(&reported).expect("a local folder");
    std::fs::write(reported.join("episode.mkv"), b"not this job's").expect("a local file");
    let host = share
        .root()
        .parent()
        .and_then(|server| server.file_name())
        .and_then(|name| name.to_str())
        .expect("the share's server");
    let mut completed = build_completed_download(
        "Synthetic.Job-GRP",
        reported.to_string_lossy().as_ref(),
        None,
    );
    completed.output_share = Some(scryer_domain::DownloadOutputShare {
        share_id: 1,
        host: host.to_owned(),
        share: "media".to_owned(),
        path: JOB.to_owned(),
    });
    let outcome = crate::download_output_share::apply_held_share_to_completed_download(
        &mut completed,
        crate::RemotePathMappingOutcome::NoneApplied,
        &[crate::disk::network_shares::NetworkShareRecord {
            id: "held".to_owned(),
            host: host.to_owned(),
            port: 445,
            share: "media".to_owned(),
            username: String::new(),
            password: String::new(),
            domain: String::new(),
            require_encryption: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        }],
    );
    assert!(matches!(
        outcome,
        crate::download_output_share::HeldShareOutcome::Applied(_)
    ));

    let removed = crate::import_workflow::delete_burned_download_data(
        &app,
        &completed,
        &[share.path(&source)],
    )
    .await;

    assert!(
        matches!(
            removed,
            crate::import_workflow::BurnedDataCleanupOutcome::DeletedDirectory(_)
        ),
        "{removed:?}"
    );
    assert_eq!(
        share.names("complete"),
        Some(vec!["Other.Job-GRP".to_owned()])
    );
    assert!(share.file_bytes(NEIGHBOUR).is_some());
    assert!(reported.join("episode.mkv").exists());
}

#[tokio::test]
async fn burned_usenet_rejection_keeps_data_when_remove_failed_is_off() {
    let settings = Arc::new(super::route_gate::RoutingSettingsRepo::default());
    settings
        .set_routing(
            "movie",
            r#"{"client-1":{"enabled":true,"removeCompleted":true,"removeFailed":false}}"#,
        )
        .await;
    let app = build_app_with_download_client_configs_submissions_and_settings(
        vec![build_title("title-1", "Show", MediaFacet::Movie)],
        Vec::new(),
        Vec::new(),
        Vec::new(),
        TestAppRepositories {
            download_client: Arc::new(NullDownloadClient),
            download_client_configs: Arc::new(NullDownloadClientConfigRepository),
            download_submissions: Arc::new(
                crate::null_repositories::NullDownloadSubmissionRepository,
            ),
            settings,
        },
    );
    let mut td = build_tracked_download("title-1", "movie", "Show.S01E01.1080p.WEB-DL");
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let job_dir = temp_dir.path().join("completed/job");
    let source = job_dir.join("release/episode.mkv");
    std::fs::create_dir_all(source.parent().expect("source parent")).expect("create source");
    std::fs::write(&source, b"video").expect("write source");
    let completed = build_completed_download(
        "Show.S01E01.1080p.WEB-DL",
        job_dir.to_string_lossy().as_ref(),
        None,
    );
    let mut result = failed_execution_result("release language does not match the title");
    result.decision = ImportDecision::Rejected;
    result.release_burned = true;
    result.source_path = source.to_string_lossy().into_owned();

    assert!(
        !apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None).await
    );
    assert_eq!(td.state, TrackedDownloadState::Failed);
    assert!(job_dir.exists());
}

#[tokio::test]
async fn burned_torrent_rejection_does_not_delete_download_data() {
    let mut app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let plugin_provider: std::sync::Arc<dyn crate::DownloadClientPluginProvider> =
        std::sync::Arc::new(TorrentOnlyPluginProvider);
    app.services.integrations.download_client_plugin_provider =
        crate::RuntimeFeature::enabled(plugin_provider);
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    td.client_type = "qbittorrent".to_string();
    td.client_item.client_type = "qbittorrent".to_string();
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let job_dir = temp_dir.path().join("completed/job");
    let source = job_dir.join("release/episode.mkv");
    std::fs::create_dir_all(source.parent().expect("source parent")).expect("create source");
    std::fs::write(&source, b"video").expect("write source");
    let mut completed = build_completed_download(
        "Show.S01E01.1080p.WEB-DL",
        job_dir.to_string_lossy().as_ref(),
        None,
    );
    completed.client_type = "qbittorrent".to_string();
    let mut result = failed_execution_result("release language does not match the title");
    result.decision = ImportDecision::Rejected;
    result.release_burned = true;
    result.source_path = source.to_string_lossy().into_owned();

    assert!(
        !apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None).await
    );
    assert_eq!(td.state, TrackedDownloadState::Failed);
    assert!(job_dir.exists());
    assert!(source.exists());
}

/// A client fixture that declares both NZB and torrent inputs.
struct MixedProtocolPluginProvider;

const MIXED_CLIENT_TYPE: &str = "mixed-fixture";

impl crate::DownloadClientPluginProvider for MixedProtocolPluginProvider {
    fn client_for_config(
        &self,
        _: &scryer_domain::DownloadClientConfig,
    ) -> Option<std::sync::Arc<dyn crate::DownloadClient>> {
        None
    }

    fn available_provider_types(&self) -> Vec<String> {
        vec![MIXED_CLIENT_TYPE.to_string()]
    }

    fn accepted_inputs_for_provider(&self, provider_type: &str) -> Vec<String> {
        if provider_type.eq_ignore_ascii_case(MIXED_CLIENT_TYPE) {
            ["nzb", "nzb_url", "torrent_file", "magnet_uri"]
                .map(str::to_string)
                .to_vec()
        } else {
            Vec::new()
        }
    }
}

/// On a client carrying both protocols, a burned rejection deletes the job
/// directory only for a job its grab record proves is usenet. A torrent job,
/// and a job whose kind is unknown, keep their data for seeding.
#[tokio::test]
async fn burned_rejection_on_a_mixed_client_deletes_only_a_recorded_usenet_job() {
    use crate::seeding_gate::DownloadJobProtocol;

    for (job_protocol, deletes) in [
        (DownloadJobProtocol::Usenet, true),
        (DownloadJobProtocol::Torrent, false),
        (DownloadJobProtocol::Unknown, false),
    ] {
        let settings = Arc::new(super::route_gate::RoutingSettingsRepo::default());
        settings
            .set_routing(
                "movie",
                r#"{"client-1":{"enabled":true,"removeCompleted":true,"removeFailed":true}}"#,
            )
            .await;
        let mut app = build_app_with_download_client_configs_submissions_and_settings(
            vec![build_title("title-1", "Fixture Show", MediaFacet::Movie)],
            Vec::new(),
            Vec::new(),
            Vec::new(),
            TestAppRepositories {
                download_client: Arc::new(NullDownloadClient),
                download_client_configs: Arc::new(NullDownloadClientConfigRepository),
                download_submissions: Arc::new(
                    crate::null_repositories::NullDownloadSubmissionRepository,
                ),
                settings,
            },
        );
        let plugin_provider: std::sync::Arc<dyn crate::DownloadClientPluginProvider> =
            std::sync::Arc::new(MixedProtocolPluginProvider);
        app.services.integrations.download_client_plugin_provider =
            crate::RuntimeFeature::enabled(plugin_provider);
        let mut td = build_tracked_download("title-1", "movie", "Fixture.Show.S01E01.1080p.WEB-DL");
        td.client_type = MIXED_CLIENT_TYPE.to_string();
        td.client_item.client_type = MIXED_CLIENT_TYPE.to_string();
        td.job_protocol = job_protocol;
        let temp_dir = tempfile::tempdir().expect("temp dir");
        let job_dir = temp_dir.path().join("completed/job");
        let source = job_dir.join("release/episode.mkv");
        std::fs::create_dir_all(source.parent().expect("source parent")).expect("create source");
        std::fs::write(&source, b"video").expect("write source");
        let unrelated = temp_dir.path().join("unrelated.mkv");
        std::fs::write(&unrelated, b"unrelated").expect("write unrelated");
        let mut completed = build_completed_download(
            "Fixture.Show.S01E01.1080p.WEB-DL",
            job_dir.to_string_lossy().as_ref(),
            None,
        );
        completed.client_type = MIXED_CLIENT_TYPE.to_string();
        let mut result = failed_execution_result("release language does not match the title");
        result.decision = ImportDecision::Rejected;
        result.release_burned = true;
        result.source_path = source.to_string_lossy().into_owned();

        assert!(
            !apply_import_result_with_completed(&app, &mut td, result, 0, Some(&completed), None)
                .await
        );
        assert_eq!(td.state, TrackedDownloadState::Failed, "{job_protocol:?}");
        assert_eq!(job_dir.exists(), !deletes, "{job_protocol:?}");
        assert!(unrelated.exists(), "{job_protocol:?}");
    }
}

#[tokio::test]
async fn apply_result_does_not_verify_unresolved_identity_rejection_as_imported() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let app = build_app(
        vec![title],
        vec![collection],
        vec![episode],
        vec![build_artifact("dl-1", "ep-1", "Show.S01E01.mkv")],
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Rejected,
        skip_reason: Some(ImportSkipReason::UnresolvedIdentity),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("download identity is unresolved".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
}

#[tokio::test]
async fn apply_result_blocks_cancelled_import_for_manual_review() {
    let app = build_app(vec![], vec![], vec![], vec![]);
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let result = ImportResult {
        import_id: "import-cancelled".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: None,
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("Import was cancelled. Use Manual Import to resume it.".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec!["Import was cancelled. Use Manual Import to resume it.".to_string()]
    );
    assert!(td.import_execution_retry.is_none());
}

/// The result a movie import reports when a post-download rule failed to
/// evaluate: held, not burned, and parked for the operator with the rule
/// error as the visible reason until they fix the rule and retry.
#[tokio::test]
async fn apply_result_blocks_post_download_rule_error_hold_for_operator_review() {
    let app = build_app(vec![], vec![], vec![], vec![]);
    // Rule names and engine text are operator-authored; words the transient
    // allowlist looks for must not schedule an automatic retry.
    for reason in [
        "post-download rule failed to evaluate; import held for review: \
         Erroring Rule (erroring_rule): type mismatch",
        "post-download rule failed to evaluate; import held for review: \
         Locked audio (locked_audio): score_entry[\"locked_audio\"] := lower(input.file.video_width)",
        "post-download rule failed to evaluate; import held for review: \
         Sample rule (sample_rule): value temporarily unavailable",
    ] {
        let mut td = build_tracked_download("title-1", "movie", "Example.Film.2024.1080p.WEB-DL");
        let result = ImportResult {
            import_id: "import-rule-error".to_string(),
            decision: ImportDecision::Skipped,
            skip_reason: Some(ImportSkipReason::PostDownloadRuleBlocked),
            title_id: Some("title-1".to_string()),
            source_system: Some("nzbget".to_string()),
            source_ref: Some("dl-1".to_string()),
            source_title: Some("Example.Film.2024.1080p.WEB-DL".to_string()),
            source_path: "/downloads/Example.Film.2024.1080p.WEB-DL/film.mkv".to_string(),
            dest_path: None,
            quality: None,
            episode_ids: vec![],
            file_size_bytes: None,
            link_type: None,
            error_message: Some(reason.to_string()),
            release_burned: false,
            release_refused: false,
            started_at: Utc::now(),
            completed_at: Utc::now(),
            upgrade: false,
            upgrade_previous_path: None,
            reason_code: None,
            needs_reconciliation: false,
            disc_copy_end: None,
            source_cleanup_failed: false,
            declared_extent: None,
            source_fault: None,
        };

        assert!(
            !apply_import_result(&app, &mut td, result, 0).await,
            "{reason}"
        );
        assert_eq!(td.state, TrackedDownloadState::ImportBlocked, "{reason}");
        assert_eq!(td.status, TrackedDownloadStatus::Warning, "{reason}");
        assert_eq!(
            crate::tracked_downloads::status_texts(&td.status_messages),
            vec![reason.to_string()]
        );
        assert!(!td.burned_by_import_gate, "{reason}");
        assert!(td.import_execution_retry.is_none(), "{reason}");
    }
}

#[tokio::test]
async fn apply_result_keeps_ambiguous_obfuscated_episode_blocked_with_actionable_reason() {
    let app = build_app(vec![], vec![], vec![], vec![]);
    let release =
        "[Erai-raws].Yuki-sama.Kagami.no.Toki.Desu-09.[1080p][Multiple.Subtitle][AA7AC7E5]";
    let reason = "Automatic import could not choose a season for episode 9: the release name does not include a season and the downloaded filename is obfuscated. Open Manual Import and assign the correct season and episode.";
    let mut td = build_tracked_download("title-1", "anime", release);
    let result = ImportResult {
        import_id: "import-ambiguous-season".to_string(),
        decision: ImportDecision::Rejected,
        skip_reason: Some(ImportSkipReason::PolicyMismatch),
        title_id: Some("title-1".to_string()),
        source_system: Some("weaver".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some(release.to_string()),
        source_path: "/downloads/obfuscated".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some(reason.to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec![reason.to_string()]
    );
}

#[tokio::test]
async fn apply_result_keeps_retrying_no_video_import_after_unchanged_checks() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::NoVideoFiles),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: temp_dir.path().to_string_lossy().into_owned(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("no eligible video files found".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert!(
        td.status_messages[0]
            .text
            .contains("Retrying automatically")
    );
    assert_eq!(td.no_video_import_retry.as_ref().unwrap().attempts, 1);

    assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert_eq!(td.no_video_import_retry.as_ref().unwrap().attempts, 2);

    // Unchanged checks past the two fast retries keep retrying at the slow
    // cadence until the 48-hour ceiling.
    const { assert!(5 < NO_VIDEO_BLOCK_AFTER_UNCHANGED_ATTEMPTS) };
    for attempt in 3..=5 {
        let before = Utc::now();
        assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
        assert_eq!(td.state, TrackedDownloadState::ImportPending);
        let retry = td.no_video_import_retry.as_ref().expect("automatic retry");
        assert_eq!(retry.attempts, attempt);
        assert!(retry.next_retry_at >= before + Duration::minutes(15));
    }
}

#[tokio::test]
async fn apply_result_blocks_no_video_import_once_slow_retries_reach_the_ceiling() {
    assert_eq!(
        i64::from(NO_VIDEO_BLOCK_AFTER_UNCHANGED_ATTEMPTS),
        2 + Duration::hours(48).num_seconds() / NO_VIDEO_SLOW_RETRY_DELAY_SECS
    );
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "movie", "Paper.Lantern.2012.1080p.WEB-DL");
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::NoVideoFiles),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Paper.Lantern.2012.1080p.WEB-DL".to_string()),
        source_path: temp_dir.path().to_string_lossy().into_owned(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("no eligible video files found".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    // The first check records the unchanged source signature; then jump the
    // count to just below the ceiling instead of running every slow retry.
    assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
    td.no_video_import_retry
        .as_mut()
        .expect("automatic retry")
        .attempts = NO_VIDEO_BLOCK_AFTER_UNCHANGED_ATTEMPTS - 2;

    assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(
        td.no_video_import_retry.as_ref().unwrap().attempts,
        NO_VIDEO_BLOCK_AFTER_UNCHANGED_ATTEMPTS - 1
    );

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert!(td.no_video_import_retry.is_none());
    assert!(td.status_messages[0].text.contains(&format!(
        "after {NO_VIDEO_BLOCK_AFTER_UNCHANGED_ATTEMPTS} unchanged checks"
    )));
}

#[tokio::test]
async fn apply_result_resets_no_video_retry_when_source_signature_changes() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let result = ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Skipped,
        skip_reason: Some(ImportSkipReason::NoVideoFiles),
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: temp_dir.path().to_string_lossy().into_owned(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some("no eligible video files found".to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    };

    assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
    assert_eq!(td.no_video_import_retry.as_ref().unwrap().attempts, 1);
    std::fs::write(temp_dir.path().join("sample.txt"), b"not video").expect("write sample");

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.no_video_import_retry.as_ref().unwrap().attempts, 1);
}

fn failed_execution_result(error_message: &str) -> ImportResult {
    ImportResult {
        import_id: "import-1".to_string(),
        decision: ImportDecision::Failed,
        skip_reason: None,
        title_id: Some("title-1".to_string()),
        source_system: Some("nzbget".to_string()),
        source_ref: Some("dl-1".to_string()),
        source_title: Some("Show.S01E01.1080p.WEB-DL".to_string()),
        source_path: "/downloads/Show.S01E01.1080p.WEB-DL".to_string(),
        dest_path: None,
        quality: None,
        episode_ids: vec![],
        file_size_bytes: None,
        link_type: None,
        error_message: Some(error_message.to_string()),
        release_burned: false,
        release_refused: false,
        started_at: Utc::now(),
        completed_at: Utc::now(),
        upgrade: false,
        upgrade_previous_path: None,
        reason_code: None,
        needs_reconciliation: false,
        disc_copy_end: None,
        source_cleanup_failed: false,
        declared_extent: None,
        source_fault: None,
    }
}

#[tokio::test]
async fn apply_result_retries_failed_execution_with_capped_backoff_until_the_limit() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    // Deliberately NOT one of the allow-listed transient phrases: the phase
    // rule (approved import failed to execute) is what makes this retryable.
    let result = failed_execution_result(
        "0 imported, 0 skipped, 0 rejected, 1 failed. Last error: unexpected hardlink failure",
    );

    let expected_delays = [30i64, 120, 300, 900, 900];
    for (index, expected_delay_secs) in expected_delays.into_iter().enumerate() {
        let attempt = index as u32 + 1;
        let before = Utc::now();
        assert!(!apply_import_result(&app, &mut td, result.clone(), 0).await);
        assert_eq!(
            td.state,
            TrackedDownloadState::ImportPending,
            "attempt {attempt}"
        );
        assert_eq!(
            td.status,
            TrackedDownloadStatus::Warning,
            "attempt {attempt}"
        );
        let retry = td
            .import_execution_retry
            .as_ref()
            .unwrap_or_else(|| panic!("attempt {attempt} must schedule a retry"));
        assert_eq!(retry.attempts, attempt);
        let delay = (retry.next_retry_at - before).num_seconds();
        assert!(
            (expected_delay_secs..=expected_delay_secs + 5).contains(&delay),
            "attempt {attempt}: expected ~{expected_delay_secs}s backoff, got {delay}s"
        );
        assert!(
            td.status_messages[0]
                .text
                .contains(&format!("Retrying automatically (attempt {attempt})")),
            "attempt {attempt}: {:?}",
            td.status_messages
        );
        assert!(
            td.status_messages[0]
                .text
                .starts_with("0 imported, 0 skipped")
        );
        assert!(td.no_video_import_retry.is_none());
    }
    // The pass after the fifth reaches the stalled-pass limit and blocks.
    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert!(td.import_execution_retry.is_none());
}

#[tokio::test]
async fn imported_video_with_pending_subtitles_stays_successful_but_blocks_download_cleanup() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result =
        failed_execution_result(crate::import_workflow::SCENE_SUBTITLE_PENDING_WARNING);
    result.decision = ImportDecision::Imported;
    assert!(!apply_import_result(&app, &mut td, result, 1).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Warning);
    assert!(td.import_execution_retry.is_none());
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec![crate::import_workflow::SCENE_SUBTITLE_PENDING_WARNING]
    );
}

#[tokio::test]
async fn apply_result_blocks_password_required_failure_without_retry() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result = failed_execution_result("archive requires a password");
    result.skip_reason = Some(ImportSkipReason::PasswordRequired);

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Error);
    assert!(td.import_execution_retry.is_none());
    assert_eq!(
        crate::tracked_downloads::status_texts(&td.status_messages),
        vec!["archive requires a password".to_string()]
    );
}

#[tokio::test]
async fn apply_result_blocks_archive_extraction_timeout_without_retry() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result = failed_execution_result("archive plugin timed out after 3600 seconds");
    result.skip_reason = Some(ImportSkipReason::ArchiveExtractionTimedOut);

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Error);
    assert!(td.import_execution_retry.is_none());
}

#[tokio::test]
async fn apply_result_blocks_missing_archive_extractor_without_retry() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut result = failed_execution_result("archive extractor plugin is required");
    result.skip_reason = Some(ImportSkipReason::ArchiveExtractionPluginRequired);

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert_eq!(td.status, TrackedDownloadStatus::Error);
    assert!(td.import_execution_retry.is_none());
}

#[tokio::test]
async fn apply_result_retries_disk_full_skip_and_clears_counter_on_import() {
    let title = build_title("title-1", "Show", MediaFacet::Series);
    let collection = build_collection("season-1", "title-1", "1");
    let episode = build_episode("ep-1", "title-1", "season-1", "1", "1", None);
    let app = build_app(
        vec![title],
        vec![collection],
        vec![episode],
        vec![build_artifact_with_result(
            "dl-1",
            Some("ep-1"),
            "Show.S01E01.mkv",
            "already_present",
        )],
    );
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    let mut disk_full = failed_execution_result("insufficient disk space for import");
    disk_full.decision = ImportDecision::Skipped;
    disk_full.skip_reason = Some(ImportSkipReason::DiskFull);

    assert!(!apply_import_result(&app, &mut td, disk_full, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportPending);
    assert_eq!(td.import_execution_retry.as_ref().unwrap().attempts, 1);

    let mut imported = failed_execution_result("episode already imported");
    imported.decision = ImportDecision::Skipped;
    imported.skip_reason = Some(ImportSkipReason::AlreadyImported);
    assert!(apply_import_result(&app, &mut td, imported, 0).await);
    assert_eq!(td.state, TrackedDownloadState::Imported);
    assert!(td.import_execution_retry.is_none());
}

#[tokio::test]
async fn apply_result_clears_execution_retry_when_a_later_attempt_is_rejected() {
    let app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    assert!(!apply_import_result(&app, &mut td, failed_execution_result("io failure"), 0).await);
    assert_eq!(td.import_execution_retry.as_ref().unwrap().attempts, 1);

    let mut rejected = failed_execution_result("existing episode file is equal or better");
    rejected.decision = ImportDecision::Rejected;
    rejected.skip_reason = Some(ImportSkipReason::PolicyMismatch);
    assert!(!apply_import_result(&app, &mut td, rejected, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert!(td.import_execution_retry.is_none());
}

mod released_hold {
    use super::*;
    use crate::tracked_downloads::{
        HeldImportReleaseSettlement, HeldImportVerification, TrackedDownloadCommand,
        TrackedDownloadService,
    };

    /// A batch name that parses to no season or episode, so only the
    /// submission's scope says what the download should contain.
    const BATCH_RELEASE: &str = "quiet-harbor-signal-batch-7f3a";
    const AUTOMATIC: HeldImportVerification = HeldImportVerification {
        automatic: true,
        manual_expected_mapping_count: None,
        require_positive_proof: false,
    };
    /// A held automatic import whose hold reason (a failed archive extraction,
    /// or an unknown reason) demands proof that every expected unit imported.
    const AUTOMATIC_PROOF_REQUIRED: HeldImportVerification = HeldImportVerification {
        automatic: true,
        manual_expected_mapping_count: None,
        require_positive_proof: true,
    };

    fn season_episodes() -> Vec<Episode> {
        ["1", "2", "3"]
            .iter()
            .map(|number| {
                build_episode(
                    &format!("ep-30{number}"),
                    "title-1",
                    "season-3",
                    "3",
                    number,
                    None,
                )
            })
            .collect()
    }

    fn batch_submission(episode_ids: &[&str]) -> DownloadSubmission {
        DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title-1".to_string(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "series".to_string(),
            download_client_id: Some("client-1".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: "dl-1".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some(BATCH_RELEASE.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: crate::SubmissionScope::EpisodeSet {
                episode_ids: episode_ids.iter().map(|id| id.to_string()).collect(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// The app for a batch grabbed by submission scope (`grabbed`), with an
    /// imported artifact recorded for each of `imported`.
    async fn batch_app(grabbed: Option<&[&str]>, imported: &[&str]) -> AppUseCase {
        batch_app_and_submissions(grabbed, imported).await.0
    }

    /// `batch_app`, with the submission store that records durable markers.
    async fn batch_app_and_submissions(
        grabbed: Option<&[&str]>,
        imported: &[&str],
    ) -> (AppUseCase, Arc<TestDownloadSubmissionRepo>) {
        let submissions = Arc::new(TestDownloadSubmissionRepo::default());
        if let Some(grabbed) = grabbed {
            submissions.rows.lock().await.push((
                batch_submission(grabbed),
                DownloadSubmissionIdentity::default(),
            ));
        }
        let artifacts = imported
            .iter()
            .map(|episode_id| {
                let file = source_file_name(episode_id);
                let mut artifact = build_artifact("dl-1", episode_id, &file);
                artifact.relative_path = Some(file);
                artifact
            })
            .collect();
        let app = build_app_with_download_client_configs_and_submissions(
            vec![build_title(
                "title-1",
                "Quiet Harbor Signal",
                MediaFacet::Series,
            )],
            vec![build_collection("season-3", "title-1", "3")],
            season_episodes(),
            artifacts,
            Arc::new(NullDownloadClient),
            Arc::new(NullDownloadClientConfigRepository),
            submissions.clone(),
        );
        (app, submissions)
    }

    fn source_file_name(episode_id: &str) -> String {
        let number = episode_id.trim_start_matches("ep-30");
        format!("Quiet.Harbor.Signal.S03E0{number}.1080p.WEB-DL.mkv")
    }

    /// A held download folder: every source the batch delivered is still on
    /// disk, whether or not it was imported.
    fn held_download_dir() -> tempfile::TempDir {
        let download = tempfile::tempdir().expect("download dir");
        for episode_id in ["ep-301", "ep-302", "ep-303"] {
            // Sparse and just past the sample threshold, so it reads as a
            // real episode without costing disk space.
            std::fs::File::create(download.path().join(source_file_name(episode_id)))
                .and_then(|file| file.set_len(51 * 1024 * 1024))
                .expect("write held source");
        }
        download
    }

    fn held_download(download_dir: &std::path::Path) -> TrackedDownload {
        let mut td = build_tracked_download("title-1", "series", BATCH_RELEASE);
        td.state = TrackedDownloadState::ImportBlocked;
        td.status = TrackedDownloadStatus::Warning;
        td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
            crate::tracked_downloads::TrackedStatusMessageKind::SceneSubtitlePending,
            "rewritten subtitle hold explanation",
        )];
        td.completed_source = Some(build_completed_download(
            BATCH_RELEASE,
            download_dir.to_string_lossy().as_ref(),
            Some("tv"),
        ));
        td
    }

    async fn release(
        app: &AppUseCase,
        td: TrackedDownload,
        verification: HeldImportVerification,
    ) -> (AppResult<HeldImportReleaseSettlement>, TrackedDownload) {
        let actor = scryer_domain::User::new_admin("synthetic-operator");
        let mut tracker = TrackedDownloadService::new();
        let id = td.id.clone();
        let download_id = tracker.insert_for_tests(td);
        let (reply, response) = tokio::sync::oneshot::channel();
        crate::integration::workflow::run_tracked_download_command_for_tests(
            app,
            &actor,
            &mut tracker,
            TrackedDownloadCommand::ReleaseHeldImport {
                id,
                canonical_download_id: Some(download_id),
                verification,
                reply,
            },
        )
        .await;
        let settlement = response.await.expect("reply");
        let td = tracker
            .get_by_download_id(download_id)
            .expect("tracked download stays cached")
            .clone();
        (settlement, td)
    }

    #[tokio::test]
    async fn a_partly_imported_batch_whose_name_does_not_parse_is_not_settled_as_imported() {
        let download = held_download_dir();
        let app = batch_app(Some(&["ep-301", "ep-302", "ep-303"]), &["ep-301"]).await;

        let (settlement, td) = release(&app, held_download(download.path()), AUTOMATIC).await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::AwaitingImport
        );
        assert_eq!(td.state, TrackedDownloadState::ImportPending);
        assert!(!td.state.counts_as_imported());
        // A hold that needs no proof, such as pending subtitles, goes back to
        // the ordinary retry.
        assert!(td.import_execution_retry.is_some(), "a retry is scheduled");
    }

    #[tokio::test]
    async fn an_unproven_release_is_recorded_durably_with_its_reason() {
        let download = held_download_dir();
        let (app, submissions) =
            batch_app_and_submissions(Some(&["ep-301", "ep-302", "ep-303"]), &["ep-301"]).await;

        let (settlement, td) = release(
            &app,
            held_download(download.path()),
            AUTOMATIC_PROOF_REQUIRED,
        )
        .await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Unproven
        );
        let download_id = td.download_id.to_string();
        let key = format!("canonical:{download_id}");
        assert!(
            submissions
                .identity_tracked_states
                .lock()
                .await
                .contains(&(key, "import_blocked".to_string())),
            "the blocked state is persisted"
        );
        assert_eq!(
            submissions
                .canonical_identity_tracked_state_details
                .lock()
                .await
                .iter()
                .find(|(stored, _)| stored == &download_id)
                .map(|(_, detail)| detail.clone()),
            Some(crate::completed_download_handler::RELEASED_HOLD_UNPROVEN_WARNING.to_string())
        );
    }

    #[tokio::test]
    async fn a_failed_extraction_hold_that_is_not_proven_stays_blocked_without_a_retry() {
        let download = held_download_dir();
        let app = batch_app(Some(&["ep-301", "ep-302", "ep-303"]), &["ep-301"]).await;

        let (settlement, td) = release(
            &app,
            held_download(download.path()),
            AUTOMATIC_PROOF_REQUIRED,
        )
        .await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Unproven
        );
        assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
        assert_eq!(
            crate::tracked_downloads::status_texts(&td.status_messages),
            vec![crate::completed_download_handler::RELEASED_HOLD_UNPROVEN_WARNING.to_string()]
        );
        assert!(td.import_execution_retry.is_none(), "no retry is scheduled");
        for episode_id in ["ep-301", "ep-302", "ep-303"] {
            assert!(download.path().join(source_file_name(episode_id)).exists());
        }
    }

    #[tokio::test]
    async fn a_fully_imported_batch_settles_as_imported() {
        let download = held_download_dir();
        let app = batch_app(
            Some(&["ep-301", "ep-302", "ep-303"]),
            &["ep-301", "ep-302", "ep-303"],
        )
        .await;

        let (settlement, td) = release(&app, held_download(download.path()), AUTOMATIC).await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Imported
        );
        assert!(td.state.counts_as_imported(), "{:?}", td.state);
    }

    #[tokio::test]
    async fn a_scryer_grab_whose_submission_cannot_be_resolved_is_left_untouched() {
        let download = held_download_dir();
        let app = batch_app(None, &["ep-301", "ep-302", "ep-303"]).await;
        let original = held_download(download.path());
        let original_status_messages = original.status_messages.clone();

        let (settlement, td) = release(&app, original, AUTOMATIC).await;

        assert!(settlement.is_err(), "{settlement:?}");
        assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
        assert_eq!(td.status_messages, original_status_messages);
    }

    #[tokio::test]
    async fn a_download_whose_completed_source_is_unknown_is_left_untouched() {
        let download = held_download_dir();
        let app = batch_app(
            Some(&["ep-301", "ep-302", "ep-303"]),
            &["ep-301", "ep-302", "ep-303"],
        )
        .await;
        let mut td = held_download(download.path());
        td.completed_source = None;

        let (settlement, after) = release(&app, td, AUTOMATIC).await;

        assert!(settlement.is_err(), "{settlement:?}");
        assert_eq!(after.state, TrackedDownloadState::ImportBlocked);
    }

    #[tokio::test]
    async fn a_held_manual_import_with_fewer_files_imported_than_mapped_is_not_settled() {
        let download = held_download_dir();
        // Automatic verification alone would accept this: the grab asked for
        // exactly the two episodes that were imported.
        let app = batch_app(Some(&["ep-301", "ep-302"]), &["ep-301", "ep-302"]).await;
        let manual = HeldImportVerification {
            automatic: false,
            manual_expected_mapping_count: Some(3),
            require_positive_proof: false,
        };

        let (settlement, td) = release(&app, held_download(download.path()), manual).await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::AwaitingImport
        );
        assert!(!td.state.counts_as_imported());
    }

    #[tokio::test]
    async fn a_held_manual_import_with_every_mapped_file_imported_settles() {
        let download = held_download_dir();
        let app = batch_app(Some(&["ep-301", "ep-302"]), &["ep-301", "ep-302"]).await;
        let manual = HeldImportVerification {
            automatic: false,
            manual_expected_mapping_count: Some(2),
            require_positive_proof: false,
        };

        let (settlement, td) = release(&app, held_download(download.path()), manual).await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Imported
        );
        assert!(td.state.counts_as_imported(), "{:?}", td.state);
    }

    #[tokio::test]
    async fn releasing_a_download_not_blocked_on_the_hold_leaves_it_alone() {
        let download = held_download_dir();
        let app = batch_app(
            Some(&["ep-301", "ep-302", "ep-303"]),
            &["ep-301", "ep-302", "ep-303"],
        )
        .await;
        let mut td = held_download(download.path());
        td.state = TrackedDownloadState::ImportPending;
        td.status_messages.clear();

        let (settlement, after) = release(&app, td, AUTOMATIC).await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Unchanged
        );
        assert_eq!(after.state, TrackedDownloadState::ImportPending);
    }

    /// A download Scryer did not grab, with no grab to scope it, so its
    /// expected units cannot be established from a name that does not parse.
    fn adopted_held_download(download_dir: &std::path::Path) -> TrackedDownload {
        let mut td = held_download(download_dir);
        td.client_item.is_scryer_origin = false;
        td
    }

    /// A download whose archives failed to extract: one loose episode video
    /// beside the archive parts that still hold the rest.
    fn failed_extraction_download_dir() -> tempfile::TempDir {
        let download = tempfile::tempdir().expect("download dir");
        std::fs::File::create(download.path().join(source_file_name("ep-301")))
            .and_then(|file| file.set_len(51 * 1024 * 1024))
            .expect("write held source");
        for part in FAILED_ARCHIVE_PARTS {
            std::fs::write(download.path().join(part), b"archive part").expect("write part");
        }
        download
    }

    const FAILED_ARCHIVE_PARTS: [&str; 2] = ["quiet.harbor.part01.rar", "quiet.harbor.part02.rar"];

    fn held_sources_remain(download: &std::path::Path) -> bool {
        download.join(source_file_name("ep-301")).exists()
            && FAILED_ARCHIVE_PARTS
                .iter()
                .all(|part| download.join(part).exists())
    }

    #[tokio::test]
    async fn a_failed_extraction_hold_is_not_settled_on_the_fallback_verdict() {
        // Every visible video was imported, which the ordinary verdict accepts,
        // but nothing proves the archives' contents were.
        let download = failed_extraction_download_dir();
        let app = batch_app(None, &["ep-301"]).await;

        let (settlement, td) = release(
            &app,
            adopted_held_download(download.path()),
            AUTOMATIC_PROOF_REQUIRED,
        )
        .await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Unproven
        );
        assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
        assert!(!td.state.counts_as_imported());
        assert_eq!(
            crate::tracked_downloads::status_texts(&td.status_messages),
            vec![crate::completed_download_handler::RELEASED_HOLD_UNPROVEN_WARNING.to_string()]
        );
        assert!(td.import_execution_retry.is_none(), "no retry is scheduled");
        assert!(held_sources_remain(download.path()));
    }

    #[tokio::test]
    async fn a_failed_extraction_hold_with_nothing_visible_in_the_download_is_not_settled() {
        let download = tempfile::tempdir().expect("download dir");
        std::fs::write(download.path().join("quiet.harbor.r00"), b"archive part").unwrap();
        let app = batch_app(None, &["ep-301", "ep-302"]).await;

        let (settlement, td) = release(
            &app,
            adopted_held_download(download.path()),
            AUTOMATIC_PROOF_REQUIRED,
        )
        .await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Unproven
        );
        assert!(!td.state.counts_as_imported());
        assert!(download.path().join("quiet.harbor.r00").exists());
    }

    #[tokio::test]
    async fn a_failed_extraction_hold_whose_scoped_batch_is_only_partly_accounted_for_is_not_settled()
     {
        // Nothing is visible, so the imported files alone stand in for the
        // download's contents; that is no proof the whole batch was imported.
        let download = tempfile::tempdir().expect("download dir");
        let app = batch_app(Some(&["ep-301", "ep-302", "ep-303"]), &["ep-301"]).await;

        let (settlement, td) = release(
            &app,
            held_download(download.path()),
            AUTOMATIC_PROOF_REQUIRED,
        )
        .await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Unproven
        );
        assert!(!td.state.counts_as_imported());
        assert!(td.import_execution_retry.is_none(), "no retry is scheduled");
    }

    #[tokio::test]
    async fn a_failed_extraction_hold_settles_when_every_scoped_unit_was_imported() {
        let download = held_download_dir();
        let app = batch_app(
            Some(&["ep-301", "ep-302", "ep-303"]),
            &["ep-301", "ep-302", "ep-303"],
        )
        .await;

        let (settlement, td) = release(
            &app,
            held_download(download.path()),
            AUTOMATIC_PROOF_REQUIRED,
        )
        .await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Imported
        );
        assert!(td.state.counts_as_imported(), "{:?}", td.state);
    }

    #[tokio::test]
    async fn a_pending_subtitles_hold_still_settles_on_the_fallback_verdict() {
        let download = failed_extraction_download_dir();
        let app = batch_app(None, &["ep-301"]).await;

        let (settlement, td) =
            release(&app, adopted_held_download(download.path()), AUTOMATIC).await;

        assert_eq!(
            settlement.expect("release settles"),
            HeldImportReleaseSettlement::Imported
        );
        assert!(td.state.counts_as_imported(), "{:?}", td.state);
    }
}

/// A torrent-only app and a Scryer-origin torrent download whose completed job
/// holds `episode.mkv` beside an unrelated file, for the refused-import tests.
fn refused_torrent_fixture() -> (
    AppUseCase,
    TrackedDownload,
    tempfile::TempDir,
    std::path::PathBuf,
) {
    let mut app = build_app(Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let plugin_provider: std::sync::Arc<dyn crate::DownloadClientPluginProvider> =
        std::sync::Arc::new(TorrentOnlyPluginProvider);
    app.services.integrations.download_client_plugin_provider =
        crate::RuntimeFeature::enabled(plugin_provider);
    let mut td = build_tracked_download("title-1", "series", "Show.S01E01.1080p.WEB-DL");
    td.client_type = "qbittorrent".to_string();
    td.client_item.client_type = "qbittorrent".to_string();
    td.client_item.is_scryer_origin = true;
    let temp_dir = tempfile::tempdir().expect("temp dir");
    let source = temp_dir.path().join("completed/job/episode.mkv");
    std::fs::create_dir_all(source.parent().expect("source parent")).expect("create job");
    std::fs::write(&source, b"video").expect("write source");
    (app, td, temp_dir, source)
}

fn lost_to_library_result(source: &std::path::Path) -> ImportResult {
    let mut result = failed_execution_result("not an upgrade for the library file");
    result.decision = ImportDecision::Skipped;
    result.skip_reason = Some(ImportSkipReason::DuplicateFile);
    result.release_refused = true;
    result.source_path = source.to_string_lossy().into_owned();
    result
}

fn extraction_blocked_result(source: &std::path::Path) -> ImportResult {
    let mut result = failed_execution_result("every allowed extraction attempt failed");
    result.skip_reason = Some(ImportSkipReason::ArchiveExtractionBlocked);
    result.reason_code = Some(crate::ArchiveExtractionReason::Blocked.code().to_string());
    result.source_path = source.to_string_lossy().into_owned();
    result
}

#[tokio::test]
async fn a_refused_torrent_of_a_scryer_grab_is_routed_to_failure_handling() {
    for (label, build) in [
        (
            "lost to the library",
            lost_to_library_result as fn(&std::path::Path) -> ImportResult,
        ),
        ("extraction blocked", extraction_blocked_result),
    ] {
        let (app, mut td, _dir, source) = refused_torrent_fixture();
        let result = build(&source);

        assert!(
            !apply_import_result(&app, &mut td, result, 0).await,
            "{label}"
        );
        assert_eq!(td.state, TrackedDownloadState::FailedPending, "{label}");
        assert_eq!(td.status, TrackedDownloadStatus::Error, "{label}");
        assert_eq!(
            td.status_messages[0].kind,
            crate::tracked_downloads::TrackedStatusMessageKind::ImportRefused,
            "{label}: failure handling reads the kind to name the failure"
        );
        assert!(
            td.burned_by_import_gate,
            "{label}: terminal cleanup takes the rejected-torrent path"
        );
        // Routing deletes nothing; the seeding gate decides removal later.
        assert_eq!(std::fs::read(&source).unwrap(), b"video", "{label}");
    }
}

#[tokio::test]
async fn a_held_torrent_refusal_stays_import_blocked() {
    let (app, mut td, _dir, source) = refused_torrent_fixture();
    let mut result = lost_to_library_result(&source);
    // A hold leaves the result unrefused: an operator decides it.
    result.release_refused = false;
    result.skip_reason = Some(ImportSkipReason::PolicyMismatch);

    assert!(!apply_import_result(&app, &mut td, result, 0).await);
    assert_eq!(td.state, TrackedDownloadState::ImportBlocked);
    assert!(!td.burned_by_import_gate);
    assert_eq!(std::fs::read(&source).unwrap(), b"video");
}

// Only archives that failed every attempt end the torrent. An extraction
// held for a workspace path something else took, or blocked before its cause
// was recorded, waits import-blocked for the operator as before.
#[tokio::test]
async fn an_extraction_held_for_another_reason_stays_import_blocked() {
    for reason in [
        crate::ArchiveExtractionReason::WorkspaceOccupied,
        crate::ArchiveExtractionReason::Held,
    ] {
        let (app, mut td, _dir, source) = refused_torrent_fixture();
        let mut result = extraction_blocked_result(&source);
        result.reason_code = Some(reason.to_string());

        assert!(
            !apply_import_result(&app, &mut td, result, 0).await,
            "{reason}"
        );
        assert_eq!(td.state, TrackedDownloadState::ImportBlocked, "{reason}");
        assert!(!td.burned_by_import_gate, "{reason}");
        assert_eq!(std::fs::read(&source).unwrap(), b"video", "{reason}");
    }
}

#[tokio::test]
async fn refused_imports_outside_scryer_torrents_stay_import_blocked() {
    for label in ["usenet download", "download Scryer did not grab"] {
        let (app, mut td, _dir, source) = refused_torrent_fixture();
        if label == "usenet download" {
            td.client_type = "nzbget".to_string();
            td.client_item.client_type = "nzbget".to_string();
        } else {
            td.client_item.is_scryer_origin = false;
        }
        for result in [
            lost_to_library_result(&source),
            extraction_blocked_result(&source),
        ] {
            let mut td = td.clone();
            assert!(
                !apply_import_result(&app, &mut td, result, 0).await,
                "{label}"
            );
            assert_eq!(td.state, TrackedDownloadState::ImportBlocked, "{label}");
            assert!(!td.burned_by_import_gate, "{label}");
        }
        assert_eq!(std::fs::read(&source).unwrap(), b"video", "{label}");
    }
}

#[tokio::test]
async fn burned_cleanup_takes_only_listed_files_from_a_folder_others_share() {
    let app = build_app_with_download_client(
        vec![build_title("title-1", "Synthetic Show", MediaFacet::Series)],
        vec![],
        vec![],
        vec![],
        Arc::new(NullDownloadClient),
    );
    let folder = tempfile::tempdir().expect("category folder");
    let own = folder.path().join("Pack/one.mkv");
    let neighbour = folder.path().join("Other/two.mkv");
    for file in [&own, &neighbour] {
        std::fs::create_dir_all(file.parent().expect("parent")).expect("folder");
        std::fs::write(file, b"synthetic").expect("file");
    }
    let mut completed = build_completed_download(
        "Synthetic.Show.S01-GRP",
        folder.path().to_string_lossy().as_ref(),
        Some("series"),
    );

    for content in [
        scryer_domain::DownloadContent::Shared,
        scryer_domain::DownloadContent::Unsettled,
        scryer_domain::DownloadContent::OwnUnconfirmed,
    ] {
        completed.content = content;
        let outcome = crate::import_workflow::delete_burned_download_data(
            &app,
            &completed,
            &[own.clone(), folder.path().to_path_buf()],
        )
        .await;
        assert_eq!(
            outcome,
            crate::import_workflow::BurnedDataCleanupOutcome::Skipped("job_dir_shared")
        );
        assert!(own.exists() && neighbour.exists());
    }

    completed.content = scryer_domain::DownloadContent::Files {
        paths: vec!["Pack/one.mkv".to_string()],
    };
    let outcome = crate::import_workflow::delete_burned_download_data(
        &app,
        &completed,
        &[own.clone(), neighbour.clone(), folder.path().to_path_buf()],
    )
    .await;
    assert_eq!(
        outcome,
        crate::import_workflow::BurnedDataCleanupOutcome::DeletedFiles(vec![own.clone()])
    );
    assert!(!own.exists());
    assert!(neighbour.exists());
}
