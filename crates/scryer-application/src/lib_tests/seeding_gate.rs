//! Removal-gate and import-mode wiring for torrent seeding.
//!
//! The gate's own decision table is unit-tested in
//! `crate::seeding_gate`; these tests cover the wiring: which downloads reach
//! the gate, what the terminal-cleanup path does with each verdict, and that a
//! configured `Move` is downgraded while a torrent is still seeding.

use super::*;
use crate::import::import::TerminalDownloadCleanupOutcome;
use crate::tracked_downloads::{TrackedDownload, tracked_download_id};
use scryer_domain::{
    DownloadQueueState, DownloadSeedingSnapshot, ImportMode, MediaFacet, NewTitle,
};

/// A plugin provider that reports torrent inputs, so `client_type_is_torrent`
/// classifies the fixture clients the way a real install would. Without one,
/// only the built-in usenet clients are known and every plugin client would
/// look protocol-less.
struct TorrentPluginProvider {
    torrent_types: Vec<String>,
}

impl TorrentPluginProvider {
    fn new(types: &[&str]) -> Self {
        Self {
            torrent_types: types.iter().map(|value| (*value).to_string()).collect(),
        }
    }
}

impl DownloadClientPluginProvider for TorrentPluginProvider {
    fn client_for_config(
        &self,
        config: &scryer_domain::DownloadClientConfig,
    ) -> Option<Arc<dyn DownloadClient>> {
        Some(Arc::new(StubDownloadClient {
            native_data_removal: config.client_type == "qbittorrent",
            ..Default::default()
        }))
    }

    fn available_provider_types(&self) -> Vec<String> {
        self.torrent_types.clone()
    }

    fn accepted_inputs_for_provider(&self, provider_type: &str) -> Vec<String> {
        if self
            .torrent_types
            .iter()
            .any(|value| value.eq_ignore_ascii_case(provider_type))
        {
            vec!["magnet_uri".to_string(), "torrent_file".to_string()]
        } else {
            vec![]
        }
    }
}

pub(super) fn bootstrap_with_torrent_clients(
    download_client: Arc<StubDownloadClient>,
) -> (AppUseCase, User, Arc<TrackingDownloadSubmissionRepo>) {
    bootstrap_with_torrent_clients_on(
        download_client,
        Arc::new(TrackingDownloadSubmissionRepo::default()),
    )
}

fn bootstrap_with_torrent_clients_on(
    download_client: Arc<StubDownloadClient>,
    download_submissions: Arc<TrackingDownloadSubmissionRepo>,
) -> (AppUseCase, User, Arc<TrackingDownloadSubmissionRepo>) {
    let (mut app, user) = bootstrap_with_cleanup_tracking(
        download_client,
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
    );
    // Protocol classification comes from the client's declared accepted
    // inputs, so the fixture needs a provider that declares torrent inputs;
    // without one every plugin client would look protocol-less and the gate
    // would never engage.
    app.services.integrations.download_client_plugin_provider =
        crate::RuntimeFeature::enabled(Arc::new(TorrentPluginProvider::new(&[
            "qbittorrent",
            "rtorrent",
            "downloadstation",
            "aria2",
            "torrent-blackhole",
        ])) as Arc<dyn DownloadClientPluginProvider>);
    (app, user, download_submissions)
}

pub(super) async fn movie_title(app: &AppUseCase, user: &User, name: &str) -> scryer_domain::Title {
    app.add_title(
        user,
        NewTitle {
            name: name.to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            tags: vec![],
            external_ids: vec![],
            min_availability: None,
            ..Default::default()
        },
    )
    .await
    .expect("create monitored movie title")
}

pub(super) fn tracked_for(
    client_id: &str,
    client_type: &str,
    item_id: &str,
    title: &scryer_domain::Title,
    state: TrackedDownloadState,
    is_trackable: bool,
) -> TrackedDownload {
    let mut client_item = queue_history_fixture_item(item_id, DownloadQueueState::Completed, 40);
    client_item.client_id = client_id.to_string();
    client_item.client_type = client_type.to_string();
    client_item.title_id = Some(title.id.clone());
    client_item.title_name = title.name.clone();
    client_item.facet = Some("movie".to_string());
    TrackedDownload {
        download_id: scryer_domain::download_identity::DownloadId::new(),
        id: tracked_download_id(Some(client_id), client_type, item_id),
        client_id: client_id.to_string(),
        client_type: client_type.to_string(),
        client_item,
        completed_source: None,
        state,
        status: scryer_domain::TrackedDownloadStatus::Ok,
        status_messages: Vec::new(),
        title_id: Some(title.id.clone()),
        facet: crate::RecordedFacet::Known(MediaFacet::Movie),
        source_title: Some(title.name.clone()),
        indexer: None,
        job_protocol: crate::tracked_downloads::DownloadJobProtocol::Unknown,
        added_at: None,
        notified_manual_interaction: false,
        match_type: scryer_domain::TitleMatchType::Submission,
        is_trackable,
        import_attempted: true,
        waiting_for_completed_history: false,
        path_missing_since: None,
        no_video_import_retry: None,
        import_execution_retry: None,
        stalled_import_passes: 0,
        import_hold: None,
        skip_reacquire_on_failure: false,
        manual_failure_cleanup: false,
        blocklist_confirmation_failed: false,
        burned_by_import_gate: false,
        snapshot_missing_since: None,
        retained_in_client_after_cleanup: false,
        failed_without_grab_recheck: None,
    }
}

/// A retained torrent can have multiple canonical attempts, even for one
/// title. Cleanup may settle its own attempt but cannot settle the regrab.
#[tokio::test]
async fn regrab_reconciliation_preserves_independent_attempts() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    let title = movie_title(&app, &user, "Regrab Fixture").await;

    for previous_state in [
        TrackedDownloadState::Imported,
        TrackedDownloadState::Failed,
        TrackedDownloadState::Ignored,
    ] {
        for live_state in [
            TrackedDownloadState::Downloading,
            TrackedDownloadState::ImportPending,
            TrackedDownloadState::Importing,
            TrackedDownloadState::ImportedSeeding,
        ] {
            for (previous_title, previous_client) in [
                (Some(title.id.as_str()), config.id.as_str()),
                (Some("other-title"), config.id.as_str()),
                (None, config.id.as_str()),
                (Some(title.id.as_str()), "other-client"),
            ] {
                let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
                let mut previous = tracked_for(
                    &config.id,
                    "qbittorrent",
                    "shared-hash",
                    &title,
                    previous_state,
                    true,
                );
                previous.title_id = previous_title.map(str::to_owned);
                previous.client_id = previous_client.to_owned();
                previous.client_item.client_id = previous_client.to_owned();
                previous.retained_in_client_after_cleanup = true;
                let previous_id = tracker.insert_for_tests(previous);
                let mut live = tracked_for(
                    &config.id,
                    "qbittorrent",
                    "shared-hash",
                    &title,
                    live_state,
                    true,
                );
                // A retained seeding row has already passed through the gate.
                live.retained_in_client_after_cleanup =
                    live_state == TrackedDownloadState::ImportedSeeding;
                let live_id = tracker.insert_for_tests(live);
                for _ in 0..2 {
                    tokio::time::timeout(
                        std::time::Duration::from_secs(30),
                        crate::app_usecase_integration::reconcile_terminal_tracked_downloads(
                            &app,
                            &mut tracker,
                        ),
                    )
                    .await
                    .expect("reconciliation completes");
                    assert_eq!(
                        tracker.get_by_download_id(live_id).unwrap().state,
                        live_state
                    );
                    assert_eq!(
                        tracker.get_by_download_id(previous_id).unwrap().state,
                        previous_state
                    );
                }
                assert_eq!(tracker.get_all().len(), 2);
            }
        }
    }
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn an_imported_torrent_is_held_instead_of_removed_when_seeding_cannot_be_proven_done() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Seeding Hold").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-hold-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(
        !crate::import::import::terminal_download_cleanup_is_complete(outcome.outcome),
        "a held torrent must not settle: it has to re-enter the gate next poll"
    );
    assert!(
        download_client.deleted_requests.lock().await.is_empty(),
        "the client entry must not be removed while the torrent may still owe seeding"
    );
}

#[tokio::test]
async fn an_already_held_torrent_re_enters_the_gate_and_is_still_not_removed() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Seeding Rehold").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-hold-2",
        &title,
        TrackedDownloadState::ImportedSeeding,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::ImportedSeeding,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

// A Weaver torrent imported while it seeds is parked like any torrent: with
// its goal unmet the cleanup holds it, nothing is removed, and the import
// check never offers it again.
#[tokio::test]
async fn an_imported_seeding_weaver_torrent_is_held_and_never_imported_again() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Weaver Seeding Hold").await;

    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "91",
        &title,
        TrackedDownloadState::ImportedSeeding,
        true,
    );
    tracked.client_item.seeding = Some(DownloadSeedingSnapshot {
        can_remove: Some(false),
        can_move_files: Some(false),
        is_private: Some(true),
        ..Default::default()
    });

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::ImportedSeeding,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());

    // The queue keeps reporting the seeding torrent as completed; the row is
    // settled, so the check leaves it as it is.
    crate::import::completed_download::check(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::ImportedSeeding);
    assert!(tracked.completed_source.is_none());
}

#[tokio::test]
async fn a_torrent_that_left_the_client_settles_without_a_removal_call() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Seeding Vanished").await;

    // `is_trackable: false` is how the tracker records "absent from the
    // client's snapshot past the grace window" — a `removes_on_seed_limit`
    // client, or an operator who pulled it by hand.
    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-gone-1",
        &title,
        TrackedDownloadState::ImportedSeeding,
        false,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::ImportedSeeding,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::AlreadyGone);
    assert!(crate::import::import::terminal_download_cleanup_is_complete(outcome.outcome));
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn torrent_blackhole_entries_are_never_auto_removed() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config =
        create_enabled_download_client_config(&app, &user, "Watch Folder", "torrent-blackhole")
            .await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Blackhole Movie").await;

    let tracked = tracked_for(
        &config.id,
        "torrent-blackhole",
        "watch-entry-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    // Removal here is `remove_dir_all` against a directory an external client
    // is still seeding from, so the entry settles without being touched.
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::SeedingEntryKept);
    assert!(crate::import::import::terminal_download_cleanup_is_complete(outcome.outcome));
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

async fn host_payload_fixture(
    app: &AppUseCase,
    user: &scryer_domain::User,
    client: &StubDownloadClient,
    tracked: &TrackedDownload,
) -> (tempfile::TempDir, std::path::PathBuf) {
    let root = tempfile::tempdir().unwrap();
    let source_title = tracked.source_title.as_deref().unwrap_or("Release");
    let payload = root.path().join(source_title);
    record_host_job_ownership(app, tracked, source_title).await;
    configure_host_cleanup_root(app, user, &tracked.client_id, root.path()).await;
    std::fs::create_dir(&payload).unwrap();
    std::fs::write(payload.join("movie.mkv"), b"media").unwrap();
    client
        .set_client_status(crate::DownloadClientStatus {
            remote_output_roots: vec![root.path().display().to_string()],
            ..Default::default()
        })
        .await;
    client
        .completed_downloads
        .lock()
        .await
        .push(scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: tracked.client_type.clone(),
            client_id: tracked.client_id.clone(),
            download_client_item_id: tracked.client_item.download_client_item_id.clone(),
            download_id: Some(tracked.download_id.to_wire()),
            name: source_title.into(),
            release_name: None,
            dest_dir: payload.display().to_string(),
            category: Some("scryer-movies".into()),
            size_bytes: None,
            completed_at: None,
            parameters: vec![],
            posted_file_names: Vec::new(),
        });
    (root, payload)
}

async fn configure_host_cleanup_root(
    app: &AppUseCase,
    user: &scryer_domain::User,
    client_id: &str,
    root: &std::path::Path,
) {
    app.update_download_client_config(
        user,
        crate::DownloadClientConfigUpdate {
            id: client_id.into(),
            config_json: Some(
                serde_json::json!({
                    "remote_path_mappings": format!("{} => {}", root.display(), root.display())
                })
                .to_string(),
            ),
            ..Default::default()
        },
    )
    .await
    .unwrap();
}

async fn record_host_job_ownership(
    app: &AppUseCase,
    tracked: &TrackedDownload,
    source_title: &str,
) {
    // The grab record is one row per job: keep the input kind an earlier
    // record of this job named, as the grab that wrote it would have.
    let source_kind = app
        .services
        .workflow
        .download_submissions
        .find_by_canonical_download_id(&tracked.download_id)
        .await
        .unwrap()
        .and_then(|submission| submission.source_kind);
    app.services
        .workflow
        .download_submissions
        .record_submission(DownloadSubmission {
            download_id: tracked.download_id,
            title_id: tracked.title_id.clone().unwrap_or_default(),
            purpose: DownloadSubmissionPurpose::Standard,
            facet: tracked.facet.to_stored().unwrap_or_default(),
            download_client_id: Some(tracked.client_id.clone()),
            download_client_type: tracked.client_type.clone(),
            download_client_item_id: tracked.client_item.download_client_item_id.clone(),
            source_title: Some(source_title.into()),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind,
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Orphan,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .unwrap();
}

async fn record_file_import_ownership(
    app: &mut AppUseCase,
    tracked: &TrackedDownload,
    path: &Path,
) {
    record_sized_file_import_ownership(app, tracked, path, None).await;
}

/// Like `record_file_import_ownership`, with the size the import recorded for
/// the file (what a real import result carries as `file_size_bytes`).
async fn record_sized_file_import_ownership(
    app: &mut AppUseCase,
    tracked: &TrackedDownload,
    path: &Path,
    file_size_bytes: Option<u64>,
) {
    let mut result = serde_json::json!({"decision": "imported", "source_path": path});
    if let Some(size) = file_size_bytes {
        result["file_size_bytes"] = serde_json::json!(size);
    }
    let imports = Arc::new(TrackingImportRepo::default());
    let import_id = imports
        .queue_import_request(
            ClientJobLocator::new(
                Some(&tracked.client_id),
                &tracked.client_type,
                &tracked.client_item.download_client_item_id,
            ),
            "completed_download".into(),
            "{}".into(),
        )
        .await
        .unwrap();
    imports
        .update_import_status(
            &import_id,
            ImportStatus::Completed,
            Some(result.to_string()),
        )
        .await
        .unwrap();
    imports
        .canonical_ids
        .lock()
        .await
        .insert(import_id, tracked.download_id);
    app.services.workflow.imports = imports;
}

/// A completed import of the tracked download, installed as the app's import
/// repository so a cleanup's source read finds it.
async fn record_completed_download_import(
    app: &mut AppUseCase,
    tracked: &TrackedDownload,
) -> Arc<TrackingImportRepo> {
    let imports = Arc::new(TrackingImportRepo::default());
    let import_id = imports
        .queue_import_request(
            ClientJobLocator::new(
                Some(&tracked.client_id),
                &tracked.client_type,
                &tracked.client_item.download_client_item_id,
            ),
            "completed_download".into(),
            "{}".into(),
        )
        .await
        .unwrap();
    imports
        .update_import_status(&import_id, ImportStatus::Completed, None)
        .await
        .unwrap();
    imports
        .canonical_ids
        .lock()
        .await
        .insert(import_id, tracked.download_id);
    app.services.workflow.imports = imports.clone();
    imports
}

#[cfg(unix)]
fn client_job_of(tracked: &TrackedDownload) -> ClientJobLocator {
    ClientJobLocator::new(
        Some(&tracked.client_id),
        &tracked.client_type,
        &tracked.client_item.download_client_item_id,
    )
}

pub(super) fn cleanup_record_for(tracked: &TrackedDownload) -> crate::DownloadCleanupRecord {
    crate::DownloadCleanupRecord {
        download_id: tracked.download_id,
        client_id: tracked.client_id.clone(),
        client_type: tracked.client_type.clone(),
        item_id: tracked.client_item.download_client_item_id.clone(),
        tracked_state: tracked.state.as_str().into(),
        title_id: tracked.title_id.clone(),
        facet: tracked.facet.to_stored(),
        source_title: tracked.source_title.clone(),
        attempts: 1,
        history_offset: 0,
        payload_checkpoint: None,
        previous_failure_retry_seconds: None,
        library_holds_payload: false,
        library_file_unsettled: Vec::new(),
    }
}

// NZBGet's host deletion runs before its entry is removed, so an entry retry
// must replay the stored plan and never delete content recreated since.
#[tokio::test]
async fn durable_payload_checkpoint_does_not_delete_recreated_content() {
    for client_type in ["nzbget"] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, client_type, client_type).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Checkpoint Recovery").await;
        let mut tracked = tracked_for(
            &config.id,
            client_type,
            "checkpoint-job",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        tracked.client_item.download_id = Some(tracked.download_id.to_wire());
        client
            .history_items
            .lock()
            .await
            .push(tracked.client_item.clone());
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let mut record = cleanup_record_for(&tracked);
        client.set_delete_error(Some("entry delete failed")).await;
        let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
            .await
            .unwrap();
        assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
        assert!(!payload.exists());
        let checkpoint = repository.cleanup_checkpoints.lock().await[&record.download_id].clone();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&checkpoint).unwrap()["payload_removed"],
            true
        );

        std::fs::create_dir(&payload).unwrap();
        std::fs::write(payload.join("unrelated.txt"), b"keep this new content").unwrap();
        record.payload_checkpoint = Some(checkpoint.clone());
        record.attempts = 2;
        client.set_delete_error(None).await;
        // Payload proof also avoids depending on a mount/status read after restart.
        *client.client_status.lock().await = None;
        let retry = crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .unwrap();
        assert_eq!(retry.2, TerminalDownloadCleanupOutcome::Removed);
        assert_eq!(
            std::fs::read(payload.join("unrelated.txt")).unwrap(),
            b"keep this new content"
        );
        // The retry replays the stored deletion plan unchanged; settlement
        // only adds the client's part.
        let mut settled: serde_json::Value = serde_json::from_str(
            &repository.cleanup_checkpoints.lock().await[&tracked.download_id],
        )
        .unwrap();
        assert_eq!(settled["client_payload"], "not_requested");
        settled.as_object_mut().unwrap().remove("client_payload");
        assert_eq!(
            settled,
            serde_json::from_str::<serde_json::Value>(&checkpoint).unwrap()
        );
        assert!(
            !client.deleted_requests.lock().await.last().unwrap().4,
            "entry retries must not repeat backend payload deletion either"
        );
    }
}

#[tokio::test]
async fn durable_pause_failure_stays_retryable_until_pause_succeeds() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        client.clone(),
        "Pause Retry",
        "pause-retry",
        Some(PersistedSeedGoals {
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
            ..persisted_goals(false)
        }),
    )
    .await;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.5),
            ..Default::default()
        },
        &mut tracked,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);
    *client.pause_error.lock().await = Some("temporary client outage".into());
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(!crate::import::import::terminal_download_cleanup_is_complete(first.2.outcome));
    *client.pause_error.lock().await = None;
    let retry = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(retry.2, TerminalDownloadCleanupOutcome::SeedingEntryKept);
    assert!(crate::import::import::terminal_download_cleanup_is_complete(retry.2.outcome));
    assert_eq!(client.paused_requests.lock().await.len(), 1);
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn unsupported_pause_degrades_stop_seeding_to_kept() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        client.clone(),
        "Pause Unsupported",
        "pause-unsupported",
        Some(PersistedSeedGoals {
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
            ..persisted_goals(false)
        }),
    )
    .await;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.5),
            ..Default::default()
        },
        &mut tracked,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);
    *client.pause_refusal.lock().await =
        Some(crate::torbox_refusal::TorboxRefusal::ActionUnsupported);
    let cleanup = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(cleanup.2, TerminalDownloadCleanupOutcome::SeedingEntryKept);
    assert!(crate::import::import::terminal_download_cleanup_is_complete(cleanup.2.outcome));
    assert_eq!(
        cleanup.2.seeding.and_then(|report| report.action),
        Some(crate::import::import::SeedingReleaseAction::Kept)
    );
    assert!(client.paused_requests.lock().await.is_empty());
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn host_cleanup_preserves_custom_recycle_roots_and_defers_on_settings_failure() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let settings = Arc::new(StoredSettingsRepo::default());
    app.services.config.settings = settings.clone();
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Recycle Protection").await;
    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "recycle-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    app.services.catalog.libraries = Arc::new(MockLibraryRepo::default());
    *settings.read_error_key.lock().await =
        Some(crate::settings::keys::RECYCLE_BIN_PATH_KEY.into());
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(payload.join("movie.mkv").exists());
    assert!(client.deleted_requests.lock().await.is_empty());

    *settings.read_error_key.lock().await = None;
    settings
        .set_value(
            crate::settings::keys::SETTINGS_SCOPE_MEDIA,
            crate::settings::keys::RECYCLE_BIN_PATH_KEY,
            &payload.display().to_string(),
        )
        .await;
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(payload.join("movie.mkv").exists());
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn durable_torrent_cleanup_uses_frozen_info_hash_when_the_internal_name_differs() {
    for client_type in ["qbittorrent", "rtorrent"] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, user, submissions) = bootstrap_with_torrent_clients(client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, client_type, client_type).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Paperman.2012.720p.WEB-DL").await;
        let hash = "5b4ba671c3729e34718de86e3372be2ecb527b15";
        let mut tracked = tracked_for(
            &config.id,
            client_type,
            hash,
            &title,
            TrackedDownloadState::Imported,
            false,
        );
        tracked.client_item.download_id = None;
        tracked.client_item.title_name = format!("{}.mkv", title.name);
        tracked.client_item.seeding = Some(DownloadSeedingSnapshot {
            is_private: Some(true),
            can_remove: Some(true),
            ..Default::default()
        });
        record_host_job_ownership(&app, &tracked, &title.name).await;
        submissions.store.lock().await[0].info_hash = Some(hash.into());
        app.services
            .workflow
            .download_registry
            .resolve_observation(&ObservedClientJob {
                locator: ClientJobLocator::new(Some(&config.id), client_type, hash),
                wire_token: Some(tracked.download_id.to_wire()),
                observed_name: Some(title.name.clone()),
                observed_at: Utc::now(),
            })
            .await
            .unwrap();
        client
            .history_items
            .lock()
            .await
            .push(tracked.client_item.clone());
        let record = cleanup_record_for(&tracked);
        let recovered =
            crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
                .await
                .expect("the same torrent must reach the seeding gate despite its internal name");
        assert_eq!(recovered.2, TerminalDownloadCleanupOutcome::HeldForSeeding);
        assert_eq!(
            recovered.2.seeding.unwrap().reason.code(),
            "private_torrent_without_resolved_goals"
        );
        assert!(client.deleted_requests.lock().await.is_empty());

        // A different persisted content identity is rejected even with the same name.
        let mut items = client.history_items.lock().await;
        items[0].title_name = title.name.clone();
        drop(items);
        submissions.store.lock().await[0].info_hash = Some("a".repeat(40));
        assert_cleanup_abandoned(
            crate::import::import::run_claimed_download_cleanup(&app, record, None).await,
        );
        assert!(client.deleted_requests.lock().await.is_empty());
    }
}

/// A hash-addressed torrent whose submission recorded no content hash: the
/// indexer gave none, and the hash the client accepted was not kept. The
/// client names the torrent differently from the release title, so only the
/// submission's own item id (the torrent hash) can prove the entry is ours.
async fn unhashed_qbit_cleanup_fixture(
    client: &Arc<StubDownloadClient>,
    can_remove: bool,
) -> (
    AppUseCase,
    Arc<TrackingDownloadSubmissionRepo>,
    crate::DownloadCleanupRecord,
) {
    let (app, user, submissions) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Lanternfall Signal").await;
    let hash = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c";
    let source_title = "Lanternfall.Signal.2031.1080p.WEB-DL.x264-SYNTH";
    let client_name = "[Synthgroup] Lanternfall Signal (2031) [1080p] [Dual Audio]";
    assert!(
        !crate::import::import::cleanup_job_names_match(source_title, client_name),
        "the fixture must exercise a client name the name check cannot match"
    );
    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        hash,
        &title,
        TrackedDownloadState::Imported,
        false,
    );
    tracked.source_title = Some(source_title.into());
    tracked.client_item.download_id = None;
    tracked.client_item.title_name = client_name.into();
    tracked.client_item.seeding = Some(DownloadSeedingSnapshot {
        is_private: Some(false),
        can_remove: Some(can_remove),
        ..Default::default()
    });
    record_host_job_ownership(&app, &tracked, source_title).await;
    assert!(submissions.store.lock().await[0].info_hash.is_none());
    app.services
        .workflow
        .download_registry
        .resolve_observation(&ObservedClientJob {
            locator: ClientJobLocator::new(Some(&config.id), "qbittorrent", hash),
            wire_token: Some(tracked.download_id.to_wire()),
            observed_name: Some(source_title.into()),
            observed_at: Utc::now(),
        })
        .await
        .unwrap();
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);
    (app, submissions, record)
}

#[tokio::test]
async fn durable_qbit_cleanup_proves_identity_by_the_submission_item_hash() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, _, record) = unhashed_qbit_cleanup_fixture(&client, true).await;
    let (_, tracked, cleanup) =
        crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .expect("the same torrent hash proves identity despite the client's name");
    assert!(
        tracked.is_some(),
        "identity passed, so the row was not abandoned"
    );
    assert_eq!(cleanup.outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        cleanup.seeding.unwrap().reason.code(),
        "client_reports_seeding_obligation_met"
    );
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

/// A download an import found to be the library file is removed from its
/// client as an entry only: the same cleanup that removes it with its data
/// otherwise keeps the data.
#[tokio::test]
async fn durable_cleanup_of_a_download_the_library_holds_removes_its_entry_only() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, _, record) = unhashed_qbit_cleanup_fixture(&client, true).await;
    let imports = Arc::new(TrackingImportRepo::default());
    let import_id = imports
        .queue_import_request_with_identity_for_download(
            ClientJobLocator::new(
                Some(&record.client_id),
                &record.client_type,
                &record.item_id,
            ),
            "movie_download".into(),
            "{}".into(),
            None,
            Some(&record.download_id),
        )
        .await
        .unwrap();
    assert!(
        imports
            .record_library_holds_download_payload(&import_id)
            .await
            .unwrap()
    );
    app.services.workflow.imports = imports;

    let (_, _, cleanup) = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .expect("the cleanup runs");
    assert_eq!(cleanup.outcome, TerminalDownloadCleanupOutcome::Removed);
    let deleted = client.deleted_requests.lock().await;
    assert_eq!(deleted.len(), 1);
    assert!(
        !deleted[0].4,
        "the library's data is never removed with the entry"
    );
}

/// Records a finished import of the client job `job` under a download of its
/// own, as another grab of it leaves behind.
async fn record_other_grab_import(
    imports: &TrackingImportRepo,
    job: ClientJobLocator,
    status: ImportStatus,
) -> String {
    let import_id = imports
        .queue_import_request_with_identity_for_download(
            job,
            "movie_download".into(),
            "{}".into(),
            None,
            Some(&scryer_domain::download_identity::DownloadId::new()),
        )
        .await
        .unwrap();
    imports
        .update_import_status(&import_id, status, None)
        .await
        .unwrap();
    import_id
}

/// The same torrent was grabbed twice, and the other grab's import found the
/// torrent's file is its library file. This download's cleanup removes the
/// torrent without its data, however that import ended.
#[tokio::test]
async fn durable_cleanup_keeps_the_data_another_grab_of_the_torrent_left_in_the_library() {
    for status in [ImportStatus::Completed, ImportStatus::Failed] {
        let client = Arc::new(StubDownloadClient::default());
        let (mut app, _, record) = unhashed_qbit_cleanup_fixture(&client, true).await;
        let imports = Arc::new(TrackingImportRepo::default());
        let import_id = record_other_grab_import(
            &imports,
            ClientJobLocator::new(
                Some(&record.client_id),
                &record.client_type,
                &record.item_id,
            ),
            status,
        )
        .await;
        assert!(
            imports
                .record_library_holds_download_payload(&import_id)
                .await
                .unwrap()
        );
        app.services.workflow.imports = imports;

        let (_, _, cleanup) =
            crate::import::import::run_claimed_download_cleanup(&app, record, None)
                .await
                .expect("the cleanup runs");
        assert_eq!(cleanup.outcome, TerminalDownloadCleanupOutcome::Removed);
        let deleted = client.deleted_requests.lock().await;
        assert_eq!(deleted.len(), 1, "{status:?}");
        assert!(!deleted[0].4, "{status:?}: the library's data stays");
    }
}

/// Marks on another client job, one with this item id in another client
/// included, change nothing: the data goes with the torrent.
#[tokio::test]
async fn durable_cleanup_ignores_the_marks_of_other_client_jobs() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, _, record) = unhashed_qbit_cleanup_fixture(&client, true).await;
    let imports = Arc::new(TrackingImportRepo::default());
    for (client_id, item_id) in [
        (record.client_id.as_str(), "c".repeat(40)),
        ("another-client", record.item_id.clone()),
    ] {
        let import_id = record_other_grab_import(
            &imports,
            ClientJobLocator::new(Some(client_id), &record.client_type, item_id),
            ImportStatus::Completed,
        )
        .await;
        assert!(
            imports
                .record_library_holds_download_payload(&import_id)
                .await
                .unwrap()
        );
    }
    app.services.workflow.imports = imports;

    let (_, _, cleanup) = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .expect("the cleanup runs");
    assert_eq!(cleanup.outcome, TerminalDownloadCleanupOutcome::Removed);
    let deleted = client.deleted_requests.lock().await;
    assert_eq!(deleted.len(), 1);
    assert!(deleted[0].4, "nothing holds this torrent's data");
}

/// A mark that cannot be read removes nothing and leaves the cleanup open.
#[tokio::test]
async fn durable_cleanup_removes_nothing_when_the_marks_cannot_be_read() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, submissions, record) = unhashed_qbit_cleanup_fixture(&client, true).await;
    let imports = Arc::new(TrackingImportRepo::default());
    imports
        .sources_read_fails
        .store(true, std::sync::atomic::Ordering::Relaxed);
    app.services.workflow.imports = imports;

    assert!(
        crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .is_none()
    );
    assert!(client.deleted_requests.lock().await.is_empty());
    assert_eq!(
        last_finished_cleanup(&submissions.finished_cleanup.lock().await),
        Some(("cleanup_failed".to_string(), false))
    );
}

#[tokio::test]
async fn durable_qbit_cleanup_holds_an_unhashed_torrent_until_its_seed_limit_is_met() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, _, record) = unhashed_qbit_cleanup_fixture(&client, false).await;
    let (_, tracked, cleanup) =
        crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .expect("identity passes and the seeding gate decides");
    assert!(tracked.is_some());
    assert_eq!(
        cleanup.outcome,
        TerminalDownloadCleanupOutcome::HeldForSeeding
    );
    assert_eq!(
        cleanup.seeding.unwrap().reason.code(),
        "client_reports_unmet_seed_limit"
    );
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn durable_qbit_cleanup_refuses_an_item_hash_that_differs_from_the_submission() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, submissions, record) = unhashed_qbit_cleanup_fixture(&client, true).await;
    // The submission names another torrent; the locator now points at a
    // different hash, so the reused locator is still refused.
    submissions.store.lock().await[0].download_client_item_id = "b".repeat(40);
    assert_cleanup_abandoned(
        crate::import::import::run_claimed_download_cleanup(&app, record, None).await,
    );
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn durable_cleanup_recovers_an_untrackable_import_and_rejects_a_reused_locator() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Recovered Import").await;
    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "123",
        &title,
        TrackedDownloadState::Imported,
        false,
    );
    // A Weaver NZB row states its protocol.
    tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);
    let recovered = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(recovered.2, TerminalDownloadCleanupOutcome::Removed);
    // The rebuilt entry carries the id the poller would derive for this same
    // client item, so a live poll after a restart names it and does not prune it.
    assert_eq!(
        recovered.1.unwrap().id,
        crate::tracked_downloads::tracked_download_id_for_item(&tracked.client_item)
    );
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
    client.history_items.lock().await[0].download_id =
        Some(scryer_domain::download_identity::DownloadId::new().to_wire());
    assert_cleanup_abandoned(
        crate::import::import::run_claimed_download_cleanup(&app, record, None).await,
    );
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
async fn durable_client_data_removal_recovers_absence_but_not_unknown_or_reused_identity() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Failed entry recovery").await;
    // A failed job has no completed location for the host deletion, so the
    // client's own data deletion is the one absence may later credit.
    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "failed-entry",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    // A Weaver NZB row states its protocol.
    tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let mut record = cleanup_record_for(&tracked);
    client.set_delete_error(Some("response lost")).await;
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    record.payload_checkpoint =
        Some(repository.cleanup_checkpoints.lock().await[&record.download_id].clone());
    let checkpoint: serde_json::Value =
        serde_json::from_str(record.payload_checkpoint.as_ref().unwrap()).unwrap();
    assert_eq!(checkpoint["entry_only_remove_requested"], false);
    assert_eq!(checkpoint["native_remove_requested"], true);
    assert_eq!(checkpoint["native_remove_attempted"], true);
    client.history_items.lock().await.clear();
    *client.observation_error.lock().await = Some("offline".into());
    assert!(
        crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
            .await
            .is_none()
    );
    *client.observation_error.lock().await = None;
    // A checkpoint minted for another job identity is never credited as this
    // row's recovery: absence still settles the row (nothing can change on
    // retry), but as an unverified payload, not a recovered removal.
    let mut wrong = record.clone();
    wrong.item_id = "different-job".into();
    let unverified = crate::import::import::run_claimed_download_cleanup(&app, wrong, None)
        .await
        .unwrap();
    assert_eq!(unverified.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    let last_finish =
        |finished: &[(scryer_domain::download_identity::DownloadId, String, bool)]| {
            finished
                .last()
                .map(|(_, outcome, complete)| (outcome.clone(), *complete))
        };
    assert_eq!(
        last_finish(&repository.finished_cleanup.lock().await),
        Some(("entry_absent_payload_unverified".to_string(), true))
    );
    let recovered = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(recovered.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    assert_eq!(
        last_finish(&repository.finished_cleanup.lock().await),
        Some(("native_removal_recovered".to_string(), true))
    );
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn host_cleanup_preserves_unowned_files_inside_an_authorized_root() {
    for client_type in ["nzbget", "sabnzbd"] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, client_type, client_type).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "File ownership").await;
        let tracked = tracked_for(
            &config.id,
            client_type,
            "owned-job",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let file = payload.join("movie.mkv");
        client.completed_downloads.lock().await[0].dest_dir = file.display().to_string();
        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Imported,
            None,
        )
        .await;
        assert_eq!(std::fs::read(&file).unwrap(), b"media", "{client_type}");
        if client_type == "sabnzbd" {
            // SABnzbd is asked to delete its files under "remove files"; the
            // host backup deletion still refuses a file it cannot attribute.
            assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
            assert_eq!(
                outcome.payload,
                Some(crate::import::import::HostPayloadDisposition::Unverified)
            );
            assert_eq!(
                client.deleted_requests.lock().await.clone(),
                vec![(
                    Some(config.id.clone()),
                    None,
                    "owned-job".to_string(),
                    true,
                    true
                )]
            );
            continue;
        }
        assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
        assert!(client.deleted_requests.lock().await.is_empty());
        let other = payload.parent().unwrap().join("Unrelated job");
        std::fs::create_dir(&other).unwrap();
        std::fs::write(other.join("keep.mkv"), b"other media").unwrap();
        {
            let mut completed = client.completed_downloads.lock().await;
            completed[0].name = "Unrelated job".into();
            completed[0].dest_dir = other.display().to_string();
        }
        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Imported,
            None,
        )
        .await;
        assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
        assert!(other.join("keep.mkv").exists());
        assert!(client.deleted_requests.lock().await.is_empty());
    }
}

#[tokio::test]
async fn host_file_cleanup_requires_a_successful_import_for_the_same_canonical_job() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let imports = Arc::new(TrackingImportRepo::default());
    app.services.workflow.imports = imports.clone();
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Verified source file").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "file-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let file = payload.join("movie.mkv");
    client.completed_downloads.lock().await[0].dest_dir = file.display().to_string();
    let import_id = imports
        .queue_import_request(
            ClientJobLocator::new(Some(&config.id), "nzbget", "file-job"),
            "completed_download".into(),
            "{}".into(),
        )
        .await
        .unwrap();
    imports
        .update_import_status(
            &import_id,
            ImportStatus::Completed,
            Some(serde_json::json!({"decision": "imported", "source_path": file}).to_string()),
        )
        .await
        .unwrap();
    imports.canonical_ids.lock().await.insert(
        import_id.clone(),
        scryer_domain::download_identity::DownloadId::new(),
    );
    let record = cleanup_record_for(&tracked);
    let wrong_job = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(
        wrong_job.2,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert!(file.exists());
    assert!(client.deleted_requests.lock().await.is_empty());
    imports
        .canonical_ids
        .lock()
        .await
        .insert(import_id, record.download_id);
    let owned_job = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(owned_job.2, TerminalDownloadCleanupOutcome::Removed);
    assert!(!file.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
async fn zero_ratio_cleanup_preserves_unimported_payload_and_unrelated_files() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let imports = Arc::new(TrackingImportRepo::default());
    app.services.workflow.imports = imports.clone();
    let config = create_enabled_download_client_config(&app, &user, "rTorrent", "rtorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Zero ratio payload").await;
    let mut tracked = tracked_for(
        &config.id,
        "rtorrent",
        "zero-ratio-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            is_private: Some(true),
            ..Default::default()
        },
        &mut tracked,
    );
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let file = payload.join("movie.mkv");
    let unrelated = root.path().join("unrelated.mkv");
    std::fs::write(&unrelated, b"unrelated data").unwrap();
    client.completed_downloads.lock().await[0].dest_dir = file.display().to_string();
    app.services.workflow.download_submissions = goals_repo(
        "zero-ratio-job",
        PersistedSeedGoals {
            seed_goal_ratio: Some(0.0),
            ..persisted_goals(false)
        },
    );
    let record = cleanup_record_for(&tracked);
    let unimported =
        crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
            .await
            .unwrap();
    assert_eq!(
        unimported.2,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert_eq!(std::fs::read(&file).unwrap(), b"media");
    assert!(client.deleted_requests.lock().await.is_empty());

    record_file_import_ownership(&mut app, &tracked, &file).await;
    let imported = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(imported.2, TerminalDownloadCleanupOutcome::Removed);
    assert!(!file.exists());
    assert_eq!(std::fs::read(&unrelated).unwrap(), b"unrelated data");
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
async fn durable_native_cleanup_recovers_a_lost_response_without_redeleting() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Lost native response").await;
    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "125",
        &title,
        TrackedDownloadState::Imported,
        false,
    );
    // A Weaver NZB row states its protocol.
    tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let mut record = cleanup_record_for(&tracked);
    client.set_delete_error(Some("response lost")).await;
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    record.payload_checkpoint =
        Some(repository.cleanup_checkpoints.lock().await[&record.download_id].clone());
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(record.payload_checkpoint.as_ref().unwrap())
            .unwrap()["native_remove_requested"],
        true
    );
    client.history_items.lock().await.clear();
    *client.observation_error.lock().await = Some("offline".into());
    assert!(
        crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
            .await
            .is_none()
    );
    *client.observation_error.lock().await = None;
    let recovered = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(recovered.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn durable_cleanup_replays_retained_outcomes_without_client_reads() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    let title = movie_title(&app, &user, "Retained entry").await;
    let tracked = tracked_for(
        &config.id,
        "weaver",
        "127",
        &title,
        TrackedDownloadState::Imported,
        false,
    );
    *client.observation_error.lock().await = Some("offline".into());
    for (outcome, expected) in [
        (
            "policy_retained",
            TerminalDownloadCleanupOutcome::NotConfigured,
        ),
        ("handed_off", TerminalDownloadCleanupOutcome::HandedOff),
        (
            "seeding_entry_kept",
            TerminalDownloadCleanupOutcome::SeedingEntryKept,
        ),
    ] {
        repository
            .settled_cleanup
            .lock()
            .await
            .insert(tracked.download_id, outcome.into());
        let result = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            tracked.state,
            None,
        )
        .await;
        assert_eq!(result, expected);
        assert!(crate::import::import::terminal_download_cleanup_is_complete(result.outcome));
    }
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn durable_ignored_orphan_cleanup_leaves_the_client_entry() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    let title = movie_title(&app, &user, "Ignored orphan").await;
    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "126",
        &title,
        TrackedDownloadState::Ignored,
        false,
    );
    tracked.title_id = None;
    tracked.facet = crate::RecordedFacet::Missing;
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);
    let result = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    // Ignoring stops tracking only: the cleanup settles as retained and the
    // client is never asked to remove anything.
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::NotConfigured);
    assert!(client.deleted_requests.lock().await.is_empty());
    assert_eq!(
        last_finished_cleanup(&repository.finished_cleanup.lock().await),
        Some(("policy_retained".to_string(), true))
    );
}

#[tokio::test]
async fn durable_cleanup_settles_an_absent_entry_without_a_payload_checkpoint() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Lost Response").await;
    let tracked = tracked_for(
        &config.id,
        "weaver",
        "124",
        &title,
        TrackedDownloadState::Imported,
        false,
    );
    let mut record = cleanup_record_for(&tracked);
    // Absence is the adapter's authoritative answer and there is nothing left
    // to verify: the row settles as gone on its first attempt with the payload
    // reported unverified, rather than burning a retry budget (an upgrade
    // backfills every historical download through here).
    let settled = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(settled.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    record.payload_checkpoint = Some(r#"{"payload_removed":true}"#.into());
    let recovered = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(recovered.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    *client.observation_error.lock().await = Some("client offline".into());
    assert!(
        crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .is_none()
    );
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn host_cleanup_verifies_payload_files_without_operator_roots() {
    // Deletion authority comes from the per-file inventory check, not from an
    // operator-configured root: an install with no path mappings (or
    // mappings that do not contain the payload) still cleans up its own job.
    for client_type in ["nzbget", "sabnzbd", "rtorrent", "downloadstation", "aria2"] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, client_type, client_type).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Root authority").await;
        let mut tracked = tracked_for(
            &config.id,
            client_type,
            "root-authority",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(true),
                can_move_files: Some(true),
                ..Default::default()
            },
            &mut tracked,
        );
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let configured = tempfile::tempdir().unwrap();
        for mapping in [
            String::new(),
            format!(
                "{} => {}",
                configured.path().display(),
                configured.path().display()
            ),
        ] {
            if !payload.exists() {
                std::fs::create_dir(&payload).unwrap();
                std::fs::write(payload.join("movie.mkv"), b"media").unwrap();
            }
            client.deleted_requests.lock().await.clear();
            app.update_download_client_config(
                &user,
                crate::DownloadClientConfigUpdate {
                    id: config.id.clone(),
                    config_json: Some(
                        serde_json::json!({"remote_path_mappings":mapping}).to_string(),
                    ),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
            let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
                &app,
                &tracked,
                tracked.state,
                None,
            )
            .await;
            assert_eq!(
                outcome,
                TerminalDownloadCleanupOutcome::Removed,
                "{client_type} mapping={mapping:?}"
            );
            assert!(!payload.exists(), "{client_type} mapping={mapping:?}");
            let requests = client.deleted_requests.lock().await;
            assert_eq!(requests.len(), 1, "{client_type}");
            assert_eq!(requests[0].4, client_type == "sabnzbd", "{client_type}");
        }
    }
}

#[tokio::test]
async fn host_cleanup_retains_unrecognised_files_and_reports_a_partial_payload() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Partial Payload").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "partial-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    std::fs::create_dir(payload.join("Sample")).unwrap();
    std::fs::write(payload.join("Sample").join("sample.mkv"), b"sample").unwrap();
    std::fs::write(payload.join("release.nfo"), b"nfo").unwrap();
    // Not a payload class Scryer knows: whatever it is, it is not Scryer's to
    // delete, and neither is the directory holding it.
    std::fs::write(payload.join("notes.bin"), b"operator data").unwrap();
    let record = cleanup_record_for(&tracked);
    let result = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        result.2.payload,
        Some(crate::import::import::HostPayloadDisposition::PartiallyRetained)
    );
    assert!(!payload.join("movie.mkv").exists());
    assert!(!payload.join("release.nfo").exists());
    assert!(!payload.join("Sample").exists());
    assert_eq!(
        std::fs::read(payload.join("notes.bin")).unwrap(),
        b"operator data"
    );
    let checkpoint: serde_json::Value =
        serde_json::from_str(&repository.cleanup_checkpoints.lock().await[&tracked.download_id])
            .unwrap();
    assert_eq!(checkpoint["payload_removed"], true);
    assert_eq!(checkpoint["disposition"], "partially_retained");
    let requests = client.deleted_requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].4);
}

#[tokio::test]
async fn host_cleanup_skips_files_that_changed_since_the_inventory() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Changed Payload").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "changed-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let completed = client.completed_downloads.lock().await[0].clone();
    // An inventory persisted before a crash that no longer matches what is on
    // disk: the file was rewritten since. It must be left alone.
    let mut record = cleanup_record_for(&tracked);
    record.attempts = 2;
    record.payload_checkpoint = Some(
        serde_json::json!({
            "completed": completed,
            "payload_removed": false,
            "target": payload,
            "inventory": {
                "target": payload,
                "entries": [{
                    "path": "movie.mkv", "len": 5, "modified_unix_nanos": 1,
                    "dev": null, "ino": null, "sample_bytes": 5,
                    "sample_blake3": "stale"
                }],
                "retained": [],
                "directories": []
            }
        })
        .to_string(),
    );
    let result = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        result.2.payload,
        Some(crate::import::import::HostPayloadDisposition::PartiallyRetained)
    );
    assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    assert!(payload.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
#[cfg(unix)]
async fn host_cleanup_never_follows_a_symlinked_ancestor_planted_after_the_inventory() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Moved Subdirectory").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "moved-sub-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    std::fs::create_dir(payload.join("Sub")).unwrap();
    std::fs::write(payload.join("Sub").join("clip.mkv"), b"clip").unwrap();
    let inventory =
        crate::import::import::inventory_payload_directory_blocking(&payload, false).unwrap();
    assert_eq!(inventory.entries.len(), 2);
    let completed = client.completed_downloads.lock().await[0].clone();

    // Between the inventory and the retry the subdirectory was moved out (same
    // inodes, sizes, hashes) and a symlink left in its place.
    let elsewhere = tempfile::tempdir().unwrap();
    std::fs::rename(payload.join("Sub"), elsewhere.path().join("Sub")).unwrap();
    std::os::unix::fs::symlink(elsewhere.path().join("Sub"), payload.join("Sub")).unwrap();

    let mut record = cleanup_record_for(&tracked);
    record.attempts = 2;
    record.payload_checkpoint = Some(
        serde_json::json!({
            "completed": completed,
            "payload_removed": false,
            "target": payload,
            "inventory": inventory,
        })
        .to_string(),
    );
    let result = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        result.2.payload,
        Some(crate::import::import::HostPayloadDisposition::PartiallyRetained)
    );
    assert!(!payload.join("movie.mkv").exists());
    assert_eq!(
        std::fs::read(elsewhere.path().join("Sub").join("clip.mkv")).unwrap(),
        b"clip",
        "a file reached through a symlinked ancestor is never deleted"
    );
    assert!(payload.exists());
}

#[tokio::test]
async fn host_cleanup_in_an_unproven_directory_removes_only_scryer_imported_files() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Shared Folder").await;
    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "shared-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    // The client reports a directory that is not named for the release (a
    // shared completed folder, or a client-renamed duplicate). Only the file
    // Scryer's own import record proves it imported from there may go.
    let shared = root.path().join("Completed Jobs");
    std::fs::rename(&payload, &shared).unwrap();
    std::fs::write(shared.join("keep.mkv"), b"someone else's").unwrap();
    client.completed_downloads.lock().await[0].dest_dir = shared.display().to_string();
    record_file_import_ownership(&mut app, &tracked, &shared.join("movie.mkv")).await;
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        tracked.state,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!shared.join("movie.mkv").exists());
    assert_eq!(
        std::fs::read(shared.join("keep.mkv")).unwrap(),
        b"someone else's"
    );
    assert!(shared.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

const SHARE_COMPLETE: &str = "downloads/complete";
const SHARE_JOB: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP";
const SHARE_VIDEO: &str = "downloads/complete/Fixture.Movie.2000.1080p-GRP/fixture.mkv";
const SHARE_NEIGHBOUR: &str = "downloads/complete/Other.Fixture.2001-GRP/other.mkv";

/// A finished NZBGet job whose folder is on a share Scryer reaches itself.
async fn share_payload_fixture(
    client: &Arc<StubDownloadClient>,
) -> (
    AppUseCase,
    TrackedDownload,
    scryer_disk::test_support::TestShare,
) {
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Fixture.Movie.2000.1080p-GRP").await;
    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "share-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let (_local, _) = host_payload_fixture(&app, &user, client, &tracked).await;
    let share = scryer_disk::test_support::TestShare::mount();
    share.put_file(SHARE_VIDEO, b"synthetic video");
    share.put_file(SHARE_NEIGHBOUR, b"someone else's");
    configure_host_cleanup_root(&app, &user, &config.id, &share.path(SHARE_COMPLETE)).await;
    client.completed_downloads.lock().await[0].dest_dir =
        share.path(SHARE_JOB).display().to_string();
    share.reset_calls();
    (app, tracked, share)
}

async fn clean_up_share_payload(
    app: &AppUseCase,
    tracked: &TrackedDownload,
) -> crate::import::import::TerminalDownloadCleanup {
    crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        app,
        tracked,
        tracked.state,
        None,
    )
    .await
}

#[tokio::test]
async fn host_cleanup_removes_a_payload_on_a_share_and_leaves_its_neighbours() {
    use scryer_disk::test_support::ShareCall;
    let client = Arc::new(StubDownloadClient::default());
    let (app, tracked, share) = share_payload_fixture(&client).await;

    let cleanup = clean_up_share_payload(&app, &tracked).await;

    assert_eq!(cleanup, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        cleanup.payload,
        Some(crate::import::import::HostPayloadDisposition::Removed)
    );
    assert_eq!(
        share.names(SHARE_COMPLETE),
        Some(vec!["Other.Fixture.2001-GRP".to_owned()])
    );
    assert!(share.file_bytes(SHARE_NEIGHBOUR).is_some());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
    // The output root, the job folder, the file's record; then before the
    // removal the job folder twice and the file.
    assert_eq!(share.calls(ShareCall::Stat), 6);
    // The output root holds something; the job folder's names.
    assert_eq!(share.calls(ShareCall::List), 2);
    assert_eq!(share.calls(ShareCall::ListMore), 3);
    assert_eq!(share.calls(ShareCall::RemoveFile), 1);
    // The job folder and the cleanup's own marker folder.
    assert_eq!(share.calls(ShareCall::CreateFolder), 1);
    assert_eq!(share.calls(ShareCall::RemoveFolder), 2);
    assert_eq!(share.total_calls(), 15);
}

#[tokio::test]
async fn host_cleanup_tells_a_payload_gone_from_a_share_from_an_unreachable_one() {
    use crate::import::import::{HostPayloadDisposition, HostPayloadFound, remove_host_payload};
    let client = Arc::new(StubDownloadClient::default());
    let (app, tracked, share) = share_payload_fixture(&client).await;
    let clean = || {
        remove_host_payload(
            &app,
            Some(&tracked.download_id),
            &tracked.client_id,
            "nzbget",
            "share-job",
            None,
            None,
            None,
        )
    };

    share.refuse_connections(Some(
        scryer_disk::test_support::ConnectRefusal::HostUnreachable,
    ));
    assert!(clean().await.is_err());
    assert_eq!(
        clean_up_share_payload(&app, &tracked).await,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert!(client.deleted_requests.lock().await.is_empty());
    share.refuse_connections(None);
    assert!(share.file_bytes(SHARE_VIDEO).is_some());

    let report = clean().await.unwrap().expect("a known payload");
    assert_eq!(report.found, HostPayloadFound::Present);
    assert_eq!(report.disposition, HostPayloadDisposition::Removed);
    assert_eq!(share.file_bytes(SHARE_VIDEO), None);

    let report = clean().await.unwrap().expect("a known payload");
    assert_eq!(report.found, HostPayloadFound::AlreadyGone);
    assert_eq!(report.disposition, HostPayloadDisposition::Removed);
    assert!(share.file_bytes(SHARE_NEIGHBOUR).is_some());
}

/// With no output root configured nothing but the payload's own reads can
/// tell that the share is away, and they must not read it as gone.
#[tokio::test]
async fn host_cleanup_never_settles_a_payload_on_a_share_that_is_away() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, tracked, share) = share_payload_fixture(&client).await;
    let user = app.find_or_create_default_user().await.unwrap();
    app.update_download_client_config(
        &user,
        crate::DownloadClientConfigUpdate {
            id: tracked.client_id.clone(),
            config_json: Some(serde_json::json!({"remote_path_mappings": ""}).to_string()),
            ..Default::default()
        },
    )
    .await
    .unwrap();
    drop(share);

    let cleanup = clean_up_share_payload(&app, &tracked).await;

    assert_eq!(cleanup, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert_eq!(cleanup.payload, None);
    assert!(client.deleted_requests.lock().await.is_empty());
}

/// The shares Scryer holds, changed by a test while the app runs.
struct HeldShares(std::sync::Mutex<Vec<crate::disk::network_shares::NetworkShareRecord>>);

impl HeldShares {
    fn hold(&self, shares: Vec<crate::disk::network_shares::NetworkShareRecord>) {
        *self.0.lock().unwrap() = shares;
    }
}

#[async_trait::async_trait]
impl crate::disk::network_shares::NetworkShareRepository for HeldShares {
    async fn list(&self) -> AppResult<Vec<crate::disk::network_shares::NetworkShareRecord>> {
        Ok(self.0.lock().unwrap().clone())
    }

    async fn get(
        &self,
        id: &str,
    ) -> AppResult<Option<crate::disk::network_shares::NetworkShareRecord>> {
        let held = self.0.lock().unwrap();
        Ok(held.iter().find(|share| share.id == id).cloned())
    }

    async fn create(
        &self,
        _record: &crate::disk::network_shares::NetworkShareRecord,
    ) -> AppResult<bool> {
        Ok(false)
    }

    async fn update_account(
        &self,
        _record: &crate::disk::network_shares::NetworkShareRecord,
    ) -> AppResult<bool> {
        Ok(false)
    }

    async fn delete(&self, _id: &str) -> AppResult<bool> {
        Ok(false)
    }
}

/// A finished Weaver job Weaver sent to a share Scryer holds. A folder of the
/// same name is on this host where Weaver reports its own output folder; it
/// is not this download's.
struct ReportedShareJob {
    app: AppUseCase,
    user: User,
    tracked: TrackedDownload,
    share: scryer_disk::test_support::TestShare,
    held: Arc<HeldShares>,
    record: crate::disk::network_shares::NetworkShareRecord,
    local: tempfile::TempDir,
    local_job: std::path::PathBuf,
}

impl ReportedShareJob {
    async fn start(client: &Arc<StubDownloadClient>) -> Self {
        let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
        let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Fixture.Movie.2000.1080p-GRP").await;
        let mut tracked = tracked_for(
            &config.id,
            "weaver",
            "4242",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        // A Weaver NZB row states its protocol.
        tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
        tracked.job_protocol = crate::tracked_downloads::DownloadJobProtocol::Usenet;
        let (local, local_job) = host_payload_fixture(&app, &user, client, &tracked).await;
        let share = scryer_disk::test_support::TestShare::mount();
        share.put_file(SHARE_VIDEO, b"synthetic video");
        share.put_file(SHARE_NEIGHBOUR, b"someone else's");
        let host = share
            .root()
            .parent()
            .and_then(|server| server.file_name())
            .and_then(|name| name.to_str())
            .expect("the share's server")
            .to_owned();
        let record = crate::disk::network_shares::NetworkShareRecord {
            id: "held-share".into(),
            host: host.clone(),
            port: 445,
            share: "media".into(),
            username: String::new(),
            password: String::new(),
            domain: String::new(),
            require_encryption: false,
            created_at: Utc::now(),
            updated_at: Utc::now(),
        };
        let held = Arc::new(HeldShares(std::sync::Mutex::new(vec![record.clone()])));
        app.services.catalog.network_shares = held.clone();
        client.completed_downloads.lock().await[0].output_share =
            Some(scryer_domain::DownloadOutputShare {
                share_id: 3,
                host,
                share: "media".into(),
                path: SHARE_JOB.into(),
            });
        let job = Self {
            app,
            user,
            tracked,
            share,
            held,
            record,
            local,
            local_job,
        };
        job.map_paths("").await;
        job
    }

    async fn map_paths(&self, mappings: &str) {
        self.app
            .update_download_client_config(
                &self.user,
                crate::DownloadClientConfigUpdate {
                    id: self.tracked.client_id.clone(),
                    config_json: Some(
                        serde_json::json!({"remote_path_mappings": mappings}).to_string(),
                    ),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
    }

    /// The row an import works on.
    async fn settled(&self, client: &StubDownloadClient) -> scryer_domain::CompletedDownload {
        let mut row = client.completed_downloads.lock().await[0].clone();
        crate::download_client_path_mappings::settle_completed_download_path(&self.app, &mut row)
            .await;
        row
    }

    /// Records a finished import of the download, asked for with `payload`.
    async fn record_import(&mut self, payload: String) {
        let imports = record_completed_download_import(&mut self.app, &self.tracked).await;
        imports.records.lock().await[0].payload_json = payload;
    }

    async fn clean(
        &self,
        planned: Option<serde_json::Value>,
    ) -> AppResult<Option<crate::import::import::HostPayloadCleanupReport>> {
        crate::import::import::remove_host_payload(
            &self.app,
            Some(&self.tracked.download_id),
            &self.tracked.client_id,
            "weaver",
            "4242",
            None,
            None,
            planned,
        )
        .await
    }

    fn assert_share_job_kept(&self) {
        assert!(self.share.file_bytes(SHARE_VIDEO).is_some());
        assert!(self.share.file_bytes(SHARE_NEIGHBOUR).is_some());
    }

    fn assert_only_the_share_job_is_gone(&self) {
        // Nothing of Scryer's own is left beside it either.
        assert_eq!(
            self.share.names(SHARE_COMPLETE),
            Some(vec!["Other.Fixture.2001-GRP".to_owned()])
        );
        assert!(self.share.file_bytes(SHARE_NEIGHBOUR).is_some());
        assert!(self.local_job.join("movie.mkv").exists());
    }
}

#[tokio::test]
async fn host_cleanup_removes_the_job_folder_on_the_share_the_client_names() {
    let client = Arc::new(StubDownloadClient::default());
    let job = ReportedShareJob::start(&client).await;

    let cleanup = clean_up_share_payload(&job.app, &job.tracked).await;

    assert_eq!(cleanup, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        cleanup.payload,
        Some(crate::import::import::HostPayloadDisposition::Removed)
    );
    job.assert_only_the_share_job_is_gone();
}

/// The import read the share, and then the share was removed or a second one
/// matches: the client's own path is not cleaned up in its place.
#[tokio::test]
async fn host_cleanup_keeps_everything_when_the_import_share_no_longer_resolves() {
    use crate::import::import::HostPayloadDisposition;
    for (manual, second_match) in [(false, false), (false, true), (true, false), (true, true)] {
        let client = Arc::new(StubDownloadClient::default());
        let mut job = ReportedShareJob::start(&client).await;
        let row = job.settled(&client).await;
        assert_eq!(row.dest_dir_origin, scryer_domain::DestDirOrigin::HeldShare);
        let payload = if manual {
            serde_json::json!({
                "requested_by_user_id": null,
                "title_id": null,
                "download_client_item_id": "4242",
                "client_type": "weaver",
                "trusted_source_root": row.dest_dir,
                "requested_at": "2026-01-01T00:00:00Z",
            })
            .to_string()
        } else {
            serde_json::to_string(&row).unwrap()
        };
        job.record_import(payload).await;
        job.held.hold(if second_match {
            let mut second = job.record.clone();
            second.id = "second-share".into();
            second.port = 1445;
            vec![job.record.clone(), second]
        } else {
            Vec::new()
        });

        let Err(refusal) = job.clean(None).await else {
            panic!("the cleanup is refused");
        };
        assert_eq!(
            refusal.validation_reason(),
            Some(crate::ImportReason::PayloadShareLocationUnresolved.code())
        );
        let cleanup = clean_up_share_payload(&job.app, &job.tracked).await;
        assert_eq!(cleanup.payload, Some(HostPayloadDisposition::Unverified));

        // The client stops naming the share, as a downgraded one does.
        client.completed_downloads.lock().await[0].output_share = None;
        assert!(job.clean(None).await.is_err());

        job.assert_share_job_kept();
        assert!(job.local_job.join("movie.mkv").exists());
    }
}

/// A saved plan names the folder on the share. A retry stays on it, also when
/// the share is away for one attempt.
#[tokio::test]
async fn a_cleanup_retry_stays_on_the_share_its_plan_names() {
    let client = Arc::new(StubDownloadClient::default());
    let job = ReportedShareJob::start(&client).await;
    let plan = serde_json::json!({
        "completed": job.settled(&client).await,
        "payload_removed": false,
    });

    job.held.hold(Vec::new());
    assert!(job.clean(Some(plan.clone())).await.is_err());
    job.assert_share_job_kept();
    assert!(job.local_job.join("movie.mkv").exists());

    job.held.hold(vec![job.record.clone()]);
    let report = job.clean(Some(plan)).await.unwrap().expect("a payload");
    let on_the_share = job.share.path(SHARE_JOB).display().to_string();
    assert_eq!(report.stored_checkpoint["target"], on_the_share);
    assert_eq!(
        report.stored_checkpoint["completed"]["dest_dir"],
        on_the_share
    );
    assert_eq!(
        report.stored_checkpoint["completed"]["dest_dir_origin"],
        "held_share"
    );
    job.assert_only_the_share_job_is_gone();
}

/// A mapping that matches decides, and a client that names no share is
/// cleaned up where it always was.
#[tokio::test]
async fn host_cleanup_uses_the_reported_path_when_mapped_or_when_no_share_is_named() {
    for mapped in [true, false] {
        let client = Arc::new(StubDownloadClient::default());
        let job = ReportedShareJob::start(&client).await;
        if mapped {
            let root = job.local.path().display();
            job.map_paths(&format!("{root} => {root}")).await;
        } else {
            client.completed_downloads.lock().await[0].output_share = None;
        }

        let report = job.clean(None).await.unwrap().expect("a payload");

        assert_eq!(
            report.disposition,
            crate::import::import::HostPayloadDisposition::Removed
        );
        assert!(!job.local_job.exists());
        job.assert_share_job_kept();
    }
}

#[tokio::test]
async fn an_import_path_found_on_a_share_is_the_same_when_settled_again() {
    let client = Arc::new(StubDownloadClient::default());
    let job = ReportedShareJob::start(&client).await;
    let mut row = job.settled(&client).await;
    let on_the_share = job.share.path(SHARE_JOB).display().to_string();
    assert_eq!(row.dest_dir, on_the_share);

    // Neither a mapping typed since nor the share's removal moves it.
    job.map_paths("/ => /mnt/client").await;
    job.held.hold(Vec::new());
    crate::download_client_path_mappings::settle_completed_download_path(&job.app, &mut row).await;
    assert_eq!(row.dest_dir, on_the_share);
}

#[tokio::test]
async fn host_cleanup_gives_up_after_the_retry_budget_and_removes_the_entry() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Unverifiable Payload").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "unverifiable-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let unrelated = root.path().join("Unrelated job");
    std::fs::rename(&payload, &unrelated).unwrap();
    client.completed_downloads.lock().await[0].dest_dir = unrelated.display().to_string();
    let mut record = cleanup_record_for(&tracked);
    // The budget counts host deletion failures, not cleanup claims: a row that
    // was claimed many times for seeding holds still gets its full retries.
    record.attempts = 40;
    for failure in 1..crate::import::import::HOST_PAYLOAD_CLEANUP_ATTEMPTS_BEFORE_ENTRY_REMOVAL {
        let held = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
            .await
            .unwrap();
        assert_eq!(
            held.2,
            TerminalDownloadCleanupOutcome::RetryableFailure,
            "failure {failure}"
        );
        assert!(client.deleted_requests.lock().await.is_empty());
        let checkpoint = repository.cleanup_checkpoints.lock().await[&record.download_id].clone();
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&checkpoint).unwrap()["host_payload_failures"],
            failure
        );
        record.payload_checkpoint = Some(checkpoint);
        record.attempts += 1;
    }

    // Sonarr parity: after the budget the entry goes and the payload stays for
    // the operator, reported as unverified rather than silently.
    let released = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(released.2, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        released.2.payload,
        Some(crate::import::import::HostPayloadDisposition::Unverified)
    );
    assert_eq!(
        std::fs::read(unrelated.join("movie.mkv")).unwrap(),
        b"media"
    );
    let requests = client.deleted_requests.lock().await;
    assert_eq!(requests.len(), 1);
    assert!(
        !requests[0].4,
        "an unverified payload is never deleted through the client either"
    );
}

#[tokio::test]
async fn durable_cleanup_abandons_unattributable_rows_at_once() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Orphan Row").await;
    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "orphan-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let mut record = cleanup_record_for(&tracked);
    record.title_id = None;
    record.facet = None;
    // Missing attribution never heals by retrying (manual import reopens the
    // row when it attributes it), so the row is abandoned on its first attempt.
    let settled = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(settled.2, TerminalDownloadCleanupOutcome::NotConfigured);
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn durable_cleanup_settles_when_the_client_no_longer_exists() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Deleted Client").await;
    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "deleted-client-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let mut record = cleanup_record_for(&tracked);
    record.client_id = "no-such-client".into();
    // Nothing is observed or deleted through a client that is gone.
    *client.observation_error.lock().await = Some("must not be consulted".into());
    let settled = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(settled.2, TerminalDownloadCleanupOutcome::NotConfigured);
    assert!(client.deleted_requests.lock().await.is_empty());
}

/// Claims run concurrently and every claim and write shares one writer gate,
/// as on sqlite. Applying a finished claim's outcome writes too, so it must
/// not wait on a gate a sibling claim holds or has been handed while nothing
/// is polling that claim: the tick would never finish, and neither would any
/// other write in the process.
#[tokio::test]
async fn a_durable_cleanup_tick_settles_concurrent_claims_that_share_the_writer_gate() {
    let client = Arc::new(StubDownloadClient::default());
    let repository = Arc::new(TrackingDownloadSubmissionRepo {
        writer_gate: Some(Arc::new(Mutex::new(()))),
        ..TrackingDownloadSubmissionRepo::default()
    });
    repository
        .durable_cleanup
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let (app, user, repository) = bootstrap_with_torrent_clients_on(client.clone(), repository);
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    // Retained by policy: each claim settles without touching the client, and
    // the held torrent is then promoted to `imported`, which is a write.
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, false, true).await;
    let title = movie_title(&app, &user, "Gate Drain Fixture").await;

    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    let mut download_ids = Vec::new();
    for item_id in ["gate-drain-a", "gate-drain-b"] {
        let tracked = tracked_for(
            &config.id,
            "qbittorrent",
            item_id,
            &title,
            TrackedDownloadState::ImportedSeeding,
            true,
        );
        repository
            .claimable_cleanup
            .lock()
            .await
            .push(cleanup_record_for(&tracked));
        download_ids.push(tracker.insert_for_tests(tracked));
    }

    tokio::time::timeout(
        std::time::Duration::from_secs(10),
        crate::app_usecase_integration::reconcile_terminal_tracked_downloads(&app, &mut tracker),
    )
    .await
    .expect("the cleanup tick must finish instead of waiting on the writer gate forever");

    let finished = repository.finished_cleanup.lock().await.clone();
    for download_id in download_ids {
        assert!(
            finished.contains(&(download_id, "policy_retained".to_string(), true)),
            "every due cleanup settles: {finished:?}"
        );
        let tracked = tracker
            .get_by_download_id(download_id)
            .expect("a torrent retained by policy stays tracked");
        assert_eq!(tracked.state, TrackedDownloadState::Imported);
        assert!(tracked.retained_in_client_after_cleanup);
    }
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn host_cleanup_removes_payload_for_all_entry_only_client_families() {
    for client_type in ["nzbget", "sabnzbd", "rtorrent", "downloadstation", "aria2"] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, client_type, client_type).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Host Cleanup").await;
        let mut tracked = tracked_for(
            &config.id,
            client_type,
            "host-job",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(true),
                can_move_files: Some(true),
                ..Default::default()
            },
            &mut tracked,
        );
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Imported,
            None,
        )
        .await;
        assert_eq!(
            outcome,
            TerminalDownloadCleanupOutcome::Removed,
            "{client_type}"
        );
        assert!(!payload.exists(), "{client_type}");
        let requests = client.deleted_requests.lock().await;
        assert_eq!(requests.len(), 1, "{client_type}");
        assert_eq!(
            requests[0].4,
            client_type == "sabnzbd",
            "SAB-compatible backends also receive their supported deletion flags"
        );
    }
}

#[tokio::test]
async fn weaver_import_cleanup_removes_entry_and_payload() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Usenet Movie").await;

    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "nzb-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    // A Weaver NZB row states its protocol, and the tracker that built this
    // row resolved it from that report.
    tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
    tracked.job_protocol = crate::tracked_downloads::DownloadJobProtocol::Usenet;

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "nzb-1".to_string(),
            true,
            true,
        )]
    );
}

// SABnzbd's nzo_id is not a canonical token, and the job name it hands back
// is a display name it may have rewritten (replace-spaces, replace-dots, a
// sorter). The submission's release title still has to match the job by its
// words, not byte for byte, or every renamed job would be "ambiguous" and
// never cleaned up.
#[tokio::test]
async fn cleanup_identity_survives_a_client_rewritten_job_name() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "SABnzbd", "sabnzbd").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Renamed Job Movie").await;
    let mut tracked = tracked_for(
        &config.id,
        "sabnzbd",
        "SABnzbd_nzo_renamed",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = None;
    tracked.client_item.title_name = "renamed_job_movie.nzb".into();
    app.services
        .workflow
        .download_registry
        .resolve_observation(&ObservedClientJob {
            locator: ClientJobLocator::new(Some(&config.id), "sabnzbd", "SABnzbd_nzo_renamed"),
            wire_token: Some(tracked.download_id.to_wire()),
            observed_name: Some(title.name.clone()),
            observed_at: Utc::now(),
        })
        .await
        .unwrap();
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);

    // A different release under the same locator is still refused.
    client.history_items.lock().await[0].title_name = "Some.Other.Release.2026".into();
    assert_cleanup_abandoned(
        crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None).await,
    );
    assert!(client.deleted_requests.lock().await.is_empty());

    client.history_items.lock().await[0].title_name = "renamed_job_movie.nzb".into();
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let settled = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .expect("a rewritten display name must not make the job ambiguous");
    assert_eq!(settled.2, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

#[test]
fn cleanup_job_names_match_compares_word_runs() {
    use crate::import::import::cleanup_job_names_match;
    assert!(cleanup_job_names_match(
        "Renamed Job Movie 2026 1080p",
        "renamed_job_movie_2026_1080p.nzb"
    ));
    assert!(cleanup_job_names_match(
        "Renamed.Job.Movie.2026.1080p-GRP",
        "Renamed Job Movie 2026 1080p GRP"
    ));
    assert!(!cleanup_job_names_match(
        "Renamed Job Movie 2026",
        "Renamed Job Movie 2026 PROPER"
    ));
    assert!(!cleanup_job_names_match("", ""));
    assert!(!cleanup_job_names_match("...", "..."));
}

// The import record names a path, not whatever occupies it now. A file that
// was replaced under the same name while cleanup waited (a re-download, a
// client-side repair) is not the file Scryer imported and stays put.
#[tokio::test]
async fn host_cleanup_retains_a_single_file_payload_whose_size_changed_since_import() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Replaced File").await;
    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "replaced-file-job",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let file = payload.join("movie.mkv");
    client.completed_downloads.lock().await[0].dest_dir = file.display().to_string();
    // The import recorded the fixture's five-byte file; a larger one now sits
    // at the same path.
    std::fs::write(&file, b"re-downloaded replacement").unwrap();
    record_sized_file_import_ownership(&mut app, &tracked, &file, Some(5)).await;

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        tracked.state,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert_eq!(std::fs::read(&file).unwrap(), b"re-downloaded replacement");
    assert!(client.deleted_requests.lock().await.is_empty());

    // The recorded file is back in place: the same record settles normally.
    std::fs::write(&file, b"media").unwrap();
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        tracked.state,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!file.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

// Native deletion intent is checkpointed before the request goes out. Only a
// request that actually reached the client (marker written after it answered)
// lets a later entry absence count as a completed native deletion; a crash in
// between leaves the row settling as payload-unverified instead.
#[tokio::test]
async fn native_removal_is_only_credited_after_the_request_was_sent() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Native attempt marker").await;
    let mut tracked = tracked_for(
        &config.id,
        "weaver",
        "native-attempt",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    // A Weaver NZB row states its protocol.
    tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let mut record = cleanup_record_for(&tracked);
    client.set_delete_error(Some("response lost")).await;
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    let checkpoint = repository.cleanup_checkpoints.lock().await[&record.download_id].clone();
    let checkpoint_json: serde_json::Value = serde_json::from_str(&checkpoint).unwrap();
    assert_eq!(checkpoint_json["native_remove_requested"], true);
    assert_eq!(checkpoint_json["native_remove_attempted"], true);
    client.history_items.lock().await.clear();
    client.set_delete_error(None).await;
    let last_finish =
        |finished: &[(scryer_domain::download_identity::DownloadId, String, bool)]| {
            finished
                .last()
                .map(|(_, outcome, complete)| (outcome.clone(), *complete))
        };

    // Crash window: the intent was checkpointed but the request never left.
    let mut intent_only = checkpoint_json.clone();
    intent_only
        .as_object_mut()
        .unwrap()
        .remove("native_remove_attempted");
    let mut unsent = record.clone();
    unsent.payload_checkpoint = Some(intent_only.to_string());
    let unverified = crate::import::import::run_claimed_download_cleanup(&app, unsent, None)
        .await
        .unwrap();
    assert_eq!(unverified.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    assert_eq!(
        last_finish(&repository.finished_cleanup.lock().await),
        Some(("entry_absent_payload_unverified".to_string(), true))
    );

    // The request was sent: absence now proves the native deletion completed.
    record.payload_checkpoint = Some(checkpoint);
    let recovered = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(recovered.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    assert_eq!(
        last_finish(&repository.finished_cleanup.lock().await),
        Some(("native_removal_recovered".to_string(), true))
    );
}

// A job the operator imported by hand that Scryer never submitted or observed
// has no durable binding. The import was still verified, so the client entry
// is cleaned up directly instead of being left behind with a warning.
#[tokio::test]
async fn verified_manual_import_without_a_binding_still_removes_the_client_job() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    repository
        .durable_cleanup
        .store(true, std::sync::atomic::Ordering::Relaxed);
    let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Foreign Manual Import").await;
    let completed = scryer_domain::CompletedDownload {
        output_share: None,
        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
        content: scryer_domain::DownloadContent::Own,
        // A Weaver NZB row states its protocol.
        client_job_protocol: Some(scryer_domain::ClientJobProtocol::Usenet),
        subtitle_paths: Vec::new(),
        client_type: "weaver".into(),
        client_id: config.id.clone(),
        download_client_item_id: "foreign-nzb".into(),
        download_id: None,
        name: title.name.clone(),
        release_name: None,
        dest_dir: "/downloads/complete/foreign".into(),
        category: None,
        size_bytes: None,
        completed_at: None,
        parameters: vec![],
        posted_file_names: Vec::new(),
    };

    crate::import::import::maybe_remove_completed_manual_import_download(
        &app,
        Some(&completed),
        Some(&title.id),
        true,
    )
    .await;

    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "foreign-nzb".to_string(),
            true,
            true
        )]
    );
}

#[tokio::test]
async fn a_failed_torrent_without_removal_eligibility_keeps_its_entry_and_data() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Failed Torrent").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-failed-1",
        &title,
        TrackedDownloadState::Failed,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

/// Sonarr parity: a torrent warning is never auto-failed, profile or not.
///
/// This test used to pin the opposite for a profile-less torrent — timeout,
/// FailedPending, client-failure cleanup. That path removed a client entry
/// without the seeding gate ever seeing it: a completed torrent warned on a
/// recoverable condition (disk full, permissions, a tracker hiccup) lost its
/// entry after a day, bypassing the private rail for exactly the torrents that
/// had no profile to protect them. The gate holds on unknown; the timeout must
/// not fail on it. Sonarr's `FailedDownloadService` acts only on
/// `Failed`/`IsEncrypted` and lets warnings persist for the operator.
#[tokio::test]
async fn a_warned_torrent_without_a_profile_is_never_timed_out() {
    let download_client = Arc::new(StubDownloadClient::default());
    // No seeding profile behind this grab — the case the old rule timed out.
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Timed Out Downloading Warning",
        "torrent-warning-downloading",
        None,
    )
    .await;
    tracked.state = TrackedDownloadState::Downloading;
    tracked.client_item.state = DownloadQueueState::Warning;
    tracked.client_item.attention_reason = Some("disk full".to_string());
    let id = tracked.id.clone();
    let timeout_applies = crate::app_usecase_integration::warning_timeout_applies(&app, &tracked);
    assert!(
        !timeout_applies,
        "a torrent warning must never be auto-failed, with or without a profile"
    );
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);
    let now = chrono::Utc::now();

    assert!(!tracker.fail_persistent_warning(&id, now, timeout_applies));
    assert!(!tracker.fail_persistent_warning(
        &id,
        now + crate::tracked_downloads::TrackedDownloadService::WARNING_FAILURE_TIMEOUT * 3,
        timeout_applies,
    ));
    let still_warned = tracker.find(&id).expect("warned torrent");
    assert_eq!(still_warned.state, TrackedDownloadState::Downloading);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

/// Usenet keeps the 24 h warning timeout: no seeding obligation exists, and a
/// stuck usenet download is exactly what failed-download handling is for.
#[tokio::test]
async fn a_warned_usenet_download_keeps_the_warning_timeout() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Warned Usenet Download",
        "usenet-warning-1",
        None,
    )
    .await;
    tracked.client_type = "sabnzbd".to_string();
    tracked.state = TrackedDownloadState::Downloading;
    tracked.client_item.state = DownloadQueueState::Warning;
    tracked.client_item.attention_reason = Some("unpack failed".to_string());

    assert!(
        crate::app_usecase_integration::warning_timeout_applies(&app, &tracked),
        "usenet downloads keep the warning timeout"
    );
}

/// The other half of Sonarr's failed-download rule: once the client itself says
/// the torrent is free to go, the data goes with the entry.
#[tokio::test]
async fn a_failed_torrent_its_client_will_release_takes_its_data_with_it() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Failed But Releasable").await;

    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-failed-2",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "torrent-failed-2".to_string(),
            true,
            true
        )]
    );
}

#[tokio::test]
async fn a_burned_usenet_failure_removes_history_with_data() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Burned Usenet").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-burned-1",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.burned_by_import_gate = true;

    let (_root, payload) = host_payload_fixture(&app, &user, &download_client, &tracked).await;
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "nzb-burned-1".to_string(),
            true,
            false,
        )]
    );
    assert!(!payload.exists());
}

#[tokio::test]
async fn a_restart_recovers_burned_usenet_failure_cleanup_origin() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, download_submissions) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Restart Burned Usenet").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-burned-restart-1",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.client_item.download_id = Some("scryer-download:nzb-burned-restart-1".to_string());
    let (_root, payload) = host_payload_fixture(&app, &user, &download_client, &tracked).await;
    let identity = crate::tracked_downloads::observed_queue_item_identity(&tracked.client_item);
    let source_identity =
        crate::ClientJobLocator::new(Some(config.id.as_str()), "nzbget", "nzb-burned-restart-1");
    download_submissions
        .record_identity_tracked_state(
            &identity,
            Some(&source_identity),
            TrackedDownloadState::Failed.as_str(),
            Some("import_gate_rejected"),
            Some("release language does not match the title"),
        )
        .await
        .expect("record durable import-gate failure");
    assert_eq!(
        download_submissions
            .get_identity_tracked_state_reason(&identity, Some(&source_identity))
            .await
            .expect("read durable import-gate failure")
            .as_deref(),
        Some("import_gate_rejected")
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "nzb-burned-restart-1".to_string(),
            true,
            false,
        )]
    );
    assert!(!payload.exists());
}

#[tokio::test]
async fn a_restart_without_burned_origin_cleans_nzbget_client_failure_payload() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Restart Client Failure").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-client-failure-restart-1",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.client_item.download_id =
        Some("scryer-download:nzb-client-failure-restart-1".to_string());
    let (_root, payload) = host_payload_fixture(&app, &user, &download_client, &tracked).await;

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "nzb-client-failure-restart-1".to_string(),
            true,
            false,
        )]
    );
}

#[tokio::test]
async fn manual_blocklist_write_failure_preserves_payload_until_retry_succeeds() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let blocklist = Arc::new(MockBlocklistRepo::default());
    app.services.workflow.blocklist_repo = blocklist.clone();
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    let title = movie_title(&app, &user, "Manual Blocklist Retry").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "manual-retry",
        &title,
        TrackedDownloadState::FailedPending,
        true,
    );
    tracked.client_item.is_scryer_origin = true;
    tracked.manual_failure_cleanup = true;
    tracked.skip_reacquire_on_failure = true;
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    blocklist
        .fail_writes
        .store(true, std::sync::atomic::Ordering::SeqCst);
    crate::failed_download_handler::process_failed(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::FailedPending);
    assert!(payload.exists());
    assert!(client.deleted_requests.lock().await.is_empty());
    blocklist
        .fail_writes
        .store(false, std::sync::atomic::Ordering::SeqCst);
    crate::failed_download_handler::process_failed(&app, &mut tracked).await;
    assert_eq!(tracked.state, TrackedDownloadState::Failed);
    assert_eq!(blocklist.entries.lock().await.len(), 1);
    assert!(
        payload.exists(),
        "only terminal cleanup may remove the payload"
    );
}

#[tokio::test]
async fn manual_blocklist_removes_only_owned_payload_with_automatic_cleanup_disabled() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, false, false).await;
    let title = movie_title(&app, &user, "Manual Blocklist Payload").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "manual-remove",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.manual_failure_cleanup = true;
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let unrelated = root.path().join("unrelated.mkv");
    std::fs::write(&unrelated, b"unrelated").unwrap();
    let library = tempfile::tempdir().unwrap();
    let library_file = library.path().join("movie.mkv");
    std::fs::hard_link(payload.join("movie.mkv"), &library_file).unwrap();

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(std::fs::read(&library_file).unwrap(), b"media");
    assert_eq!(std::fs::read(&unrelated).unwrap(), b"unrelated");
    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(Some(config.id), None, "manual-remove".into(), true, false)]
    );
}

#[tokio::test]
async fn manual_blocklist_removes_torrent_data_despite_unmet_seed_goal() {
    let client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        client.clone(),
        "Manual Torrent",
        "manual-torrent",
        Some(persisted_goals(false)),
    )
    .await;
    tracked.state = TrackedDownloadState::Failed;
    tracked.manual_failure_cleanup = true;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            seed_ratio: Some(0.1),
            ..Default::default()
        },
        &mut tracked,
    );
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(
            Some(tracked.client_id),
            None,
            "manual-torrent".into(),
            true,
            true
        )]
    );
}

#[tokio::test]
async fn a_burned_usenet_failure_respects_remove_failed_routing() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, false).await;
    let title = movie_title(&app, &user, "Keep Burned Usenet").await;
    let mut tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-burned-2",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.burned_by_import_gate = true;

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::NotConfigured);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

async fn stored_client_payload(
    repository: &TrackingDownloadSubmissionRepo,
    download_id: &scryer_domain::download_identity::DownloadId,
) -> Option<String> {
    let checkpoint = repository
        .cleanup_checkpoints
        .lock()
        .await
        .get(download_id)?
        .clone();
    serde_json::from_str::<serde_json::Value>(&checkpoint)
        .ok()?
        .get("client_payload")?
        .as_str()
        .map(str::to_owned)
}

/// An identity refusal abandons the row at once and leaves the entry alone.
fn assert_cleanup_abandoned(
    result: Option<(
        scryer_domain::download_identity::DownloadId,
        Option<TrackedDownload>,
        crate::import::import::TerminalDownloadCleanup,
    )>,
) {
    let (_, tracked, cleanup) = result.expect("an abandoned row settles");
    assert!(tracked.is_none());
    assert_eq!(
        cleanup.outcome,
        TerminalDownloadCleanupOutcome::NotConfigured
    );
}

fn last_finished_cleanup(
    finished: &[(scryer_domain::download_identity::DownloadId, String, bool)],
) -> Option<(String, bool)> {
    finished
        .last()
        .map(|(_, outcome, complete)| (outcome.clone(), *complete))
}

type ClientFailureFixture = (
    AppUseCase,
    User,
    Arc<StubDownloadClient>,
    Arc<TrackingDownloadSubmissionRepo>,
    scryer_domain::DownloadClientConfig,
    TrackedDownload,
);

async fn client_failure_fixture(client_type: &str, remove_failed: bool) -> ClientFailureFixture {
    // Weaver carries torrents too: only a job Scryer recorded as Usenet is
    // released from the torrent protections, as a grab of an NZB records it.
    let recorded =
        (client_type == "weaver").then_some(crate::tracked_downloads::DownloadJobProtocol::Usenet);
    client_failure_fixture_with(client_type, remove_failed, recorded, None, None).await
}

/// A failed job whose grab record names `recorded` (no record at all when
/// `None`), whose client row reports `reported`, and whose client seeding
/// view is `seeding`.
async fn client_failure_fixture_with(
    client_type: &str,
    remove_failed: bool,
    recorded: Option<crate::tracked_downloads::DownloadJobProtocol>,
    reported: Option<scryer_domain::ClientJobProtocol>,
    seeding: Option<DownloadSeedingSnapshot>,
) -> ClientFailureFixture {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, client_type, client_type).await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, remove_failed)
        .await;
    let title = movie_title(&app, &user, "Client.Failure.Fixture.1080p-GRP").await;
    let mut tracked = tracked_for(
        &config.id,
        client_type,
        "client-failed-job",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    tracked.client_item.client_job_protocol = reported;
    tracked.client_item.seeding = seeding;
    if let Some(job) = recorded {
        record_mixed_job(&app, &tracked, job).await;
    }
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    (app, user, client, repository, config, tracked)
}

// A failure the Usenet client reported takes the same path as an imported
// download: the failure itself leaves the entry alone, and the next terminal
// cleanup removes it with its payload. The host deletion runs first and the
// client is asked to delete its own files too.
#[tokio::test]
async fn a_client_reported_usenet_failure_is_removed_with_its_payload() {
    for client_type in ["sabnzbd", "weaver"] {
        let (app, user, client, repository, config, tracked) =
            client_failure_fixture(client_type, true).await;
        let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let unrelated = root.path().join("Unrelated.Fixture.1080p-GRP");
        std::fs::create_dir(&unrelated).unwrap();
        std::fs::write(unrelated.join("keep.mkv"), b"other media").unwrap();

        crate::acquisition_workflow::process_download_failure(
            &app,
            crate::acquisition_workflow::DownloadFailureContext {
                failure_code: None,
                wanted_item: None,
                title_id: tracked.title_id.clone(),
                client_id: tracked.client_id.clone(),
                client_type: client_type.into(),
                client_name: None,
                client_item_id: "client-failed-job".into(),
                release_title: tracked.source_title.clone().unwrap(),
                reason: "par repair failed".into(),
                blocklist_reason: None,
                skip_reacquire: true,
            },
        )
        .await;
        assert!(
            client.deleted_requests.lock().await.is_empty(),
            "{client_type}"
        );
        assert!(payload.join("movie.mkv").exists(), "{client_type}");

        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            result.2,
            TerminalDownloadCleanupOutcome::Removed,
            "{client_type}"
        );
        assert!(!payload.exists(), "{client_type}");
        assert_eq!(
            std::fs::read(unrelated.join("keep.mkv")).unwrap(),
            b"other media",
            "{client_type}"
        );
        assert_eq!(
            client.deleted_requests.lock().await.clone(),
            vec![(
                Some(config.id.clone()),
                None,
                "client-failed-job".to_string(),
                true,
                true
            )],
            "{client_type}"
        );
        assert_eq!(
            last_finished_cleanup(&repository.finished_cleanup.lock().await),
            Some(("payload_and_entry_removed".to_string(), true)),
            "{client_type}"
        );
        assert_eq!(
            stored_client_payload(&repository, &tracked.download_id)
                .await
                .as_deref(),
            Some("requested"),
            "{client_type}"
        );
    }
}

// The client is asked first, so a failed entry removal leaves the payload for
// the retry: the retry asks the client again with its files, and the host
// backup deletion runs once the entry is gone.
#[tokio::test]
async fn a_failed_client_removal_retries_with_data_before_the_host_backup() {
    let (app, user, client, repository, config, tracked) =
        client_failure_fixture("sabnzbd", true).await;
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let unrelated = root.path().join("Unrelated.Fixture.1080p-GRP");
    std::fs::create_dir(&unrelated).unwrap();
    std::fs::write(unrelated.join("keep.mkv"), b"other media").unwrap();
    let mut record = cleanup_record_for(&tracked);
    client.set_delete_error(Some("entry delete failed")).await;
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(payload.join("movie.mkv").exists());

    record.payload_checkpoint =
        Some(repository.cleanup_checkpoints.lock().await[&record.download_id].clone());
    record.attempts = 2;
    client.set_delete_error(None).await;
    let retry = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(retry.2, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(
        std::fs::read(unrelated.join("keep.mkv")).unwrap(),
        b"other media"
    );
    // The stub records only the request that succeeded.
    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "client-failed-job".to_string(),
            true,
            true
        )]
    );
    assert_eq!(
        last_finished_cleanup(&repository.finished_cleanup.lock().await),
        Some(("payload_and_entry_removed".to_string(), true))
    );
}

// A client still finishing its own delete of the entry (Weaver holding the job
// in an earlier history operation) is work in progress: the attempt sends
// nothing more and settles for a long recheck. The recheck finds the entry
// gone and settles without asking the client again.
#[tokio::test(start_paused = true)]
async fn a_client_still_deleting_the_entry_is_rechecked_later_and_never_asked_again() {
    let (app, _user, client, repository, _config, tracked) =
        client_failure_fixture("weaver", true).await;
    *client.delete_app_error.lock().await = Some(AppError::temporary_unavailable_reason(
        crate::AcquisitionReason::DownloadClientDeleteInProgress,
        "synthetic: an earlier delete still holds this job",
        Some(std::time::Duration::from_secs(20 * 60)),
    ));
    let mut record = cleanup_record_for(&tracked);
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .expect("the attempt reports its outcome");
    assert_eq!(first.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(first.2.client_delete_in_progress);
    assert_eq!(
        last_finished_cleanup(&repository.finished_cleanup.lock().await),
        Some(("client_delete_in_progress".to_string(), false))
    );
    let recheck = *repository
        .finished_cleanup_retry_seconds
        .lock()
        .await
        .last()
        .expect("the attempt is rescheduled");
    assert!(
        (15 * 60..=30 * 60).contains(&recheck),
        "recheck {recheck}s is outside 15-30 minutes"
    );
    assert_eq!(client.delete_attempts.lock().await.len(), 1);

    // The client finished its delete: the entry is gone.
    client.history_items.lock().await.clear();
    record.payload_checkpoint = repository
        .cleanup_checkpoints
        .lock()
        .await
        .get(&record.download_id)
        .cloned();
    record.attempts = 2;
    let second = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .expect("an absent entry settles");
    assert_eq!(second.2, TerminalDownloadCleanupOutcome::AlreadyGone);
    assert_eq!(
        client.delete_attempts.lock().await.len(),
        1,
        "the delete is never re-issued"
    );
    let (outcome, complete) =
        last_finished_cleanup(&repository.finished_cleanup.lock().await).unwrap();
    assert!(complete);
    assert_eq!(outcome, "native_removal_recovered");
}

// A locator whose identity cannot be confirmed is refused before anything
// reaches the client, and waiting cannot prove it, so the row is abandoned at
// the first refusal with the entry left where it is.
#[tokio::test(start_paused = true)]
async fn an_ambiguous_cleanup_locator_is_abandoned_at_the_first_refusal() {
    let (app, _user, client, repository, _config, tracked) =
        client_failure_fixture("sabnzbd", true).await;
    // The client now reports the locator under another download's token.
    client.history_items.lock().await[0].download_id =
        Some(scryer_domain::download_identity::DownloadId::new().to_wire());
    let record = cleanup_record_for(&tracked);
    assert_eq!(record.attempts, 1);
    let result = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .expect("an abandoned row settles");
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::NotConfigured);
    assert_eq!(
        last_finished_cleanup(&repository.finished_cleanup.lock().await),
        Some(("cleanup_abandoned".to_string(), true))
    );
    assert!(client.delete_attempts.lock().await.is_empty());
    assert!(client.deleted_requests.lock().await.is_empty());
}

// Consecutive retryable failures back off further each time.
#[tokio::test(start_paused = true)]
async fn repeated_client_removal_failures_back_off_further_each_time() {
    let (app, _user, client, repository, _config, tracked) =
        client_failure_fixture("sabnzbd", true).await;
    client
        .set_delete_error(Some("synthetic: client offline"))
        .await;
    let mut record = cleanup_record_for(&tracked);
    let mut delays = Vec::new();
    for attempt in 1..=8 {
        record.attempts = attempt;
        let result =
            crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None).await;
        assert!(result.is_none_or(
            |(_, _, cleanup)| cleanup == TerminalDownloadCleanupOutcome::RetryableFailure
        ));
        let delay = *repository
            .finished_cleanup_retry_seconds
            .lock()
            .await
            .last()
            .unwrap();
        // What the store hands the next claim after a failure.
        record.previous_failure_retry_seconds = Some(delay);
        record.payload_checkpoint = repository
            .cleanup_checkpoints
            .lock()
            .await
            .get(&record.download_id)
            .cloned();
        delays.push(delay);
    }
    assert_eq!(delays, [30, 60, 120, 240, 300, 3_600, 21_600, 21_600]);
    assert!(client.deleted_requests.lock().await.is_empty());
}

// A retry that finds the entry gone runs the host backup from the location
// stored before the client call. Content recreated in that folder since the
// client deleted it is not this job's payload and must stay.
#[tokio::test]
async fn host_backup_after_entry_absence_keeps_recreated_content() {
    for client_type in ["sabnzbd", "weaver"] {
        let (app, user, client, repository, _config, tracked) =
            client_failure_fixture(client_type, true).await;
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let mut record = cleanup_record_for(&tracked);
        client.set_delete_error(Some("entry delete failed")).await;
        let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
            .await
            .unwrap();
        assert_eq!(
            first.2,
            TerminalDownloadCleanupOutcome::RetryableFailure,
            "{client_type}"
        );
        let checkpoint = repository.cleanup_checkpoints.lock().await[&record.download_id].clone();
        assert!(
            serde_json::from_str::<serde_json::Value>(&checkpoint).unwrap()["completed"]
                .is_object(),
            "{client_type}"
        );

        // The client deleted the job after all, then the folder came back
        // with other content.
        client.history_items.lock().await.clear();
        std::fs::remove_dir_all(&payload).unwrap();
        std::fs::create_dir(&payload).unwrap();
        std::fs::write(payload.join("new.mkv"), b"recreated content").unwrap();
        record.payload_checkpoint = Some(checkpoint);
        record.attempts = 2;
        client.set_delete_error(None).await;
        let retry = crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .unwrap();
        assert_eq!(
            retry.2,
            TerminalDownloadCleanupOutcome::AlreadyGone,
            "{client_type}"
        );
        assert_eq!(
            std::fs::read(payload.join("new.mkv")).unwrap(),
            b"recreated content",
            "{client_type}"
        );
        // The retained new file is no removed payload: absence credits the
        // client's own deletion instead.
        assert_eq!(
            last_finished_cleanup(&repository.finished_cleanup.lock().await),
            Some(("native_removal_recovered".to_string(), true)),
            "{client_type}"
        );
    }
}

#[tokio::test]
async fn a_client_reported_usenet_failure_is_untouched_with_remove_failed_off() {
    for client_type in ["sabnzbd", "weaver"] {
        let (app, user, client, repository, _config, tracked) =
            client_failure_fixture(client_type, false).await;
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            result.2,
            TerminalDownloadCleanupOutcome::NotConfigured,
            "{client_type}"
        );
        assert_eq!(
            std::fs::read(payload.join("movie.mkv")).unwrap(),
            b"media",
            "{client_type}"
        );
        assert!(
            client.deleted_requests.lock().await.is_empty(),
            "{client_type}"
        );
        assert_eq!(
            last_finished_cleanup(&repository.finished_cleanup.lock().await),
            Some(("policy_retained".to_string(), true)),
            "{client_type}"
        );
    }
}

// A failed job never reaches the client's completed folder, so the client
// reports no location for the host to inspect. The client's own deletion
// covers it, and the outcome says the client did it.
#[tokio::test]
async fn a_failed_job_without_a_payload_location_is_deleted_by_its_client() {
    for client_type in ["sabnzbd", "weaver"] {
        let (app, _user, client, repository, config, tracked) =
            client_failure_fixture(client_type, true).await;
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            result.2,
            TerminalDownloadCleanupOutcome::Removed,
            "{client_type}"
        );
        assert_eq!(result.2.payload, None, "{client_type}");
        assert_eq!(
            client.deleted_requests.lock().await.clone(),
            vec![(
                Some(config.id.clone()),
                None,
                "client-failed-job".to_string(),
                true,
                true
            )],
            "{client_type}"
        );
        assert_eq!(
            last_finished_cleanup(&repository.finished_cleanup.lock().await),
            Some(("entry_and_payload_removed_by_client".to_string(), true)),
            "{client_type}"
        );
        assert_eq!(
            stored_client_payload(&repository, &tracked.download_id)
                .await
                .as_deref(),
            Some("requested"),
            "{client_type}"
        );
    }
}

// The host deletion is the backup: when the client already deleted the job
// folder, the host finds it gone and the payload counts as removed.
#[tokio::test]
async fn a_payload_the_client_already_deleted_settles_cleanly() {
    for client_type in ["sabnzbd", "weaver"] {
        let (app, user, client, repository, _config, tracked) =
            client_failure_fixture(client_type, true).await;
        let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        std::fs::remove_dir_all(&payload).unwrap();
        let sibling = root.path().join("Unrelated.Fixture.1080p-GRP");
        std::fs::create_dir(&sibling).unwrap();
        std::fs::write(sibling.join("keep.mkv"), b"other media").unwrap();
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            result.2,
            TerminalDownloadCleanupOutcome::Removed,
            "{client_type}"
        );
        assert_eq!(
            result.2.payload,
            Some(crate::import::import::HostPayloadDisposition::Removed),
            "{client_type}"
        );
        assert_eq!(
            std::fs::read(sibling.join("keep.mkv")).unwrap(),
            b"other media"
        );
        assert_eq!(
            last_finished_cleanup(&repository.finished_cleanup.lock().await),
            Some(("payload_and_entry_removed".to_string(), true)),
            "{client_type}"
        );
    }
}

// An entry-only removal says so; it never claims the payload went too.
#[tokio::test]
async fn an_entry_only_removal_is_recorded_as_entry_removed() {
    let (mut app, user, client, repository, config, tracked) =
        client_failure_fixture("weaver", true).await;
    // The download's file is the library file, so only its entry may go.
    let imports = record_completed_download_import(&mut app, &tracked).await;
    let import_id = imports.records.lock().await[0].id.clone();
    assert!(
        imports
            .record_library_holds_download_payload(&import_id)
            .await
            .unwrap()
    );
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "client-failed-job".to_string(),
            true,
            false
        )]
    );
    assert_eq!(
        last_finished_cleanup(&repository.finished_cleanup.lock().await),
        Some(("entry_removed".to_string(), true))
    );
}

/// A folder that takes no rename or new name until dropped, so a test can
/// tell a step never set a file in it aside.
#[cfg(unix)]
struct ReadOnlyFolder(std::path::PathBuf);

#[cfg(unix)]
impl ReadOnlyFolder {
    fn new(folder: &std::path::Path) -> Self {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(folder, std::fs::Permissions::from_mode(0o555)).unwrap();
        Self(folder.to_path_buf())
    }
}

#[cfg(unix)]
impl Drop for ReadOnlyFolder {
    fn drop(&mut self) {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&self.0, std::fs::Permissions::from_mode(0o755));
    }
}

/// The client-failed download's import, with `library` recorded as a library
/// file it left unsettled on the payload's file.
#[cfg(unix)]
async fn record_unsettled_library_file(
    app: &mut AppUseCase,
    tracked: &TrackedDownload,
    payload: &std::path::Path,
    library: &std::path::Path,
) -> Arc<TrackingImportRepo> {
    let imports = record_completed_download_import(app, tracked).await;
    let import_id = imports.records.lock().await[0].id.clone();
    crate::import::import::record_library_files_unsettled(
        app,
        &import_id,
        &[crate::UnsettledLibraryFile::new(
            &payload.join("movie.mkv"),
            library,
        )],
    )
    .await
    .unwrap();
    imports
}

/// An already-imported download file whose library file the cheap reads
/// cannot tell apart, a symlink, is never set aside: its folder takes no
/// rename, yet the check answers that the question is open, and the import's
/// row records it for the download's cleanup. The file never leaves its name.
#[cfg(unix)]
#[tokio::test]
async fn an_already_imported_download_file_is_never_set_aside_and_is_recorded_unsettled() {
    let (mut app, user, client, _repository, _config, tracked) =
        client_failure_fixture("weaver", true).await;
    let imports = record_completed_download_import(&mut app, &tracked).await;
    let import_id = imports.records.lock().await[0].id.clone();
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let source = payload.join("movie.mkv");
    let shelf = tempfile::tempdir().unwrap();
    let library = shelf.path().join("Library.Fixture.mkv");
    std::os::unix::fs::symlink(&source, &library).unwrap();

    let sameness = {
        let _read_only = ReadOnlyFolder::new(&payload);
        crate::import::import::settle_already_imported_source(&app, &import_id, &source, &library)
            .await
            .expect("told without setting the file aside")
    };
    assert_eq!(sameness, crate::LibraryFileSameness::Unsettled);
    assert_eq!(std::fs::read(&source).unwrap(), b"media");
    assert!(!crate::disk::aside_path_for(&source).exists());

    crate::import::import::record_library_files_unsettled(
        &app,
        &import_id,
        &[crate::UnsettledLibraryFile::new(&source, &library)],
    )
    .await
    .unwrap();
    let sources = imports
        .download_import_sources(Some(&tracked.download_id), &client_job_of(&tracked))
        .await
        .unwrap();
    assert!(!sources.library_holds_payload, "{sources:?}");
    assert_eq!(
        sources.library_file_unsettled,
        vec![crate::UnsettledLibraryFile::new(&source, &library)]
    );
}

/// A cleanup about to remove a download's data settles a library file its
/// import left open first. A symlink to the download's file is the library
/// file: the client entry goes, its data stays, and the import now carries
/// the library-holds mark instead of the open question.
#[cfg(unix)]
#[tokio::test]
async fn a_cleanup_keeps_the_data_of_an_unsettled_library_file_that_is_the_download_file() {
    let (mut app, user, client, repository, config, tracked) =
        client_failure_fixture("weaver", true).await;
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let shelf = tempfile::tempdir().unwrap();
    let library = shelf.path().join("Library.Fixture.mkv");
    std::os::unix::fs::symlink(payload.join("movie.mkv"), &library).unwrap();
    let imports = record_unsettled_library_file(&mut app, &tracked, &payload, &library).await;

    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    assert_eq!(std::fs::read(&library).unwrap(), b"media");
    assert!(!crate::disk::aside_path_for(&payload.join("movie.mkv")).exists());
    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "client-failed-job".to_string(),
            true,
            false
        )]
    );
    assert_eq!(
        last_finished_cleanup(&repository.finished_cleanup.lock().await),
        Some(("entry_removed".to_string(), true))
    );
    let sources = imports
        .download_import_sources(Some(&tracked.download_id), &client_job_of(&tracked))
        .await
        .unwrap();
    assert!(sources.library_holds_payload, "{sources:?}");
    assert!(sources.library_file_unsettled.is_empty(), "{sources:?}");
}

/// A cleanup whose library file was left unsettled and is a separate file
/// removes the download's data as before, and the open question is cleared.
#[cfg(unix)]
#[tokio::test]
async fn a_cleanup_removes_the_data_of_an_unsettled_library_file_that_is_separate() {
    let (mut app, user, client, _repository, config, tracked) =
        client_failure_fixture("weaver", true).await;
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let shelf = tempfile::tempdir().unwrap();
    let separate = shelf.path().join("Separate.Fixture.mkv");
    std::fs::write(&separate, b"media").unwrap();
    let library = shelf.path().join("Library.Fixture.mkv");
    std::os::unix::fs::symlink(&separate, &library).unwrap();
    let imports = record_unsettled_library_file(&mut app, &tracked, &payload, &library).await;

    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::Removed);
    assert!(
        !payload.join("movie.mkv").exists(),
        "the payload goes as before"
    );
    assert_eq!(std::fs::read(&separate).unwrap(), b"media");
    assert_eq!(
        client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "client-failed-job".to_string(),
            true,
            true
        )]
    );
    let sources = imports
        .download_import_sources(Some(&tracked.download_id), &client_job_of(&tracked))
        .await
        .unwrap();
    assert!(!sources.library_holds_payload, "{sources:?}");
    assert!(sources.library_file_unsettled.is_empty(), "{sources:?}");
}

/// A cleanup that cannot settle an unsettled library file, here because the
/// download's folder takes no rename, defers and removes nothing: no client
/// request, the payload intact, and the question still open.
#[cfg(unix)]
#[tokio::test]
async fn a_cleanup_that_cannot_settle_an_unsettled_library_file_defers_and_removes_nothing() {
    let (mut app, user, client, _repository, _config, tracked) =
        client_failure_fixture("weaver", true).await;
    let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    let shelf = tempfile::tempdir().unwrap();
    let library = shelf.path().join("Library.Fixture.mkv");
    std::os::unix::fs::symlink(payload.join("movie.mkv"), &library).unwrap();
    let imports = record_unsettled_library_file(&mut app, &tracked, &payload, &library).await;

    let result = {
        let _read_only = ReadOnlyFolder::new(&payload);
        crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap()
    };
    assert_eq!(result.2, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    assert!(client.deleted_requests.lock().await.is_empty());
    let sources = imports
        .download_import_sources(Some(&tracked.download_id), &client_job_of(&tracked))
        .await
        .unwrap();
    assert_eq!(sources.library_file_unsettled.len(), 1, "{sources:?}");
}

#[test]
fn cleanup_settlements_round_trip_their_stored_strings() {
    use crate::import::import::CleanupSettlement;
    let stored: std::collections::HashSet<_> = CleanupSettlement::ALL
        .iter()
        .map(|settlement| settlement.as_str())
        .collect();
    assert_eq!(stored.len(), CleanupSettlement::ALL.len());
    for settlement in CleanupSettlement::ALL {
        assert_eq!(
            CleanupSettlement::parse(settlement.as_str()),
            Some(settlement)
        );
    }
    assert_eq!(CleanupSettlement::parse("not_a_settlement"), None);
}

#[tokio::test]
async fn a_burned_torrent_failure_holds_until_its_seed_goal_is_met() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Burned Torrent Hold",
        "torrent-burned-hold",
        Some(persisted_goals(false)),
    )
    .await;
    tracked.state = TrackedDownloadState::Failed;
    tracked.burned_by_import_gate = true;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            seed_ratio: Some(0.7),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

/// Operator rule: the 24 h warning timeout applies only when no seeding
/// profile is attached. A torrent grabbed under a profile (here resolved from
/// its indexer) is that profile's business — failing and removing it after a
/// day would expose a private-tracker user to hit-and-run penalties — so the
/// warning stays visible and nothing is failed, however long it persists.
#[tokio::test]
async fn a_warned_torrent_under_a_seeding_profile_is_never_timed_out() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Warned Under A Seeding Profile",
        "torrent-warning-completed",
        Some(persisted_goals(false)),
    )
    .await;
    tracked.state = TrackedDownloadState::ImportPending;
    tracked.client_item.state = DownloadQueueState::Warning;
    tracked.client_item.attention_reason = Some("files are missing".to_string());
    let id = tracked.id.clone();
    let timeout_applies = crate::app_usecase_integration::warning_timeout_applies(&app, &tracked);
    assert!(
        !timeout_applies,
        "a torrent grabbed under a seeding profile must not be subject to the warning timeout"
    );
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);
    let now = chrono::Utc::now();

    assert!(!tracker.fail_persistent_warning(&id, now, timeout_applies));
    assert!(!tracker.fail_persistent_warning(
        &id,
        now + crate::tracked_downloads::TrackedDownloadService::WARNING_FAILURE_TIMEOUT * 3,
        timeout_applies,
    ));
    let still_warned = tracker.find(&id).expect("warned torrent");
    assert_eq!(still_warned.state, TrackedDownloadState::ImportPending);
    assert!(!still_warned.burned_by_import_gate);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn a_burned_torrent_failure_removes_entry_and_data_when_its_seed_goal_is_met() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Burned Torrent Released",
        "torrent-burned-release",
        Some(persisted_goals(false)),
    )
    .await;
    tracked.state = TrackedDownloadState::Failed;
    tracked.burned_by_import_gate = true;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.4),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        download_client
            .deleted_requests
            .lock()
            .await
            .iter()
            .map(|(_, _, item_id, is_history, remove_data)| {
                (item_id.clone(), *is_history, *remove_data)
            })
            .collect::<Vec<_>>(),
        vec![("torrent-burned-release".to_string(), true, true)]
    );
}

/// A client that can point at an unmet limit is not overruled by a failure.
#[tokio::test]
async fn a_failed_torrent_its_client_refuses_to_release_keeps_its_data() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Failed Still Seeding").await;

    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-failed-3",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            seed_ratio: Some(0.2),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

/// A blackhole "remove" is `remove_dir_all` on a watch folder an *external*
/// client is seeding from. Imported and failed states both preserve it,
/// whatever the client says.
#[tokio::test]
async fn a_failed_blackhole_entry_never_asks_for_its_watch_folder_to_be_deleted() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config =
        create_enabled_download_client_config(&app, &user, "Watch Folder", "torrent-blackhole")
            .await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Blackhole Failure").await;

    let mut tracked = tracked_for(
        &config.id,
        "torrent-blackhole",
        "/downloads/watch/blackhole-failed-1",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::SeedingEntryKept);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn a_torrent_with_removal_disabled_is_left_alone_without_engaging_the_gate() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, false, true).await;
    let title = movie_title(&app, &user, "Keep Everything").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-keep-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    // Nothing was ever going to be removed, so the download settles as
    // `Imported` rather than being parked in `ImportedSeeding` forever.
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::NotConfigured);
    assert!(crate::import::import::terminal_download_cleanup_is_complete(outcome.outcome));
    assert!(
        crate::import::import::terminal_download_cleanup_leaves_entry_in_client(outcome.outcome)
    );
}

/// The gate's most common retained shape: a torrent client with no removal
/// configured and no seeding profile at all. It settles as `policy_retained`,
/// which is complete — but the torrent is still sitting in the client, so the
/// row has to stay tracked or nothing ends its binding when it is removed.
#[tokio::test]
async fn a_torrent_retained_by_policy_stays_tracked_so_its_removal_still_lands() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, false, true).await;
    let title = movie_title(&app, &user, "Retained By Policy").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-policy-retained-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    let retained = tracker
        .find(&id)
        .expect("a torrent retained by policy stays tracked");
    assert_eq!(retained.state, TrackedDownloadState::Imported);
    assert!(retained.retained_in_client_after_cleanup);

    // The reconcile tick has nothing left to do with it.
    crate::app_usecase_integration::reconcile_terminal_tracked_downloads(&app, &mut tracker).await;
    assert!(
        tracker
            .find(&id)
            .is_some_and(|tracked| tracked.retained_in_client_after_cleanup),
        "the reconcile tick must not drop or re-settle a retained row"
    );
    assert!(download_client.deleted_requests.lock().await.is_empty());
    assert!(download_client.paused_requests.lock().await.is_empty());
}

/// The same policy on a Usenet client must not retain: its history is a
/// rolling window, so the entry leaving is the window scrolling rather than
/// the operator removing anything.
#[tokio::test]
async fn a_usenet_import_retained_by_policy_still_stops_being_tracked() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, false, true).await;
    let title = movie_title(&app, &user, "Usenet Retained By Policy").await;

    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-policy-retained-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    assert!(
        tracker.find(&id).is_none(),
        "a Usenet history entry rolling off is not the operator removing it"
    );
}

// ── import mode ───────────────────────────────────────────────────────────

fn completed_for(client_id: &str, client_type: &str, item_id: &str) -> CompletedDownload {
    CompletedDownload {
        output_share: None,
        dest_dir_origin: scryer_domain::DestDirOrigin::Client,
        content: scryer_domain::DownloadContent::Own,
        client_job_protocol: None,
        subtitle_paths: Vec::new(),
        client_type: client_type.to_string(),
        client_id: client_id.to_string(),
        download_client_item_id: item_id.to_string(),
        download_id: None,
        name: "Example.Release.2024.1080p".to_string(),
        release_name: None,
        dest_dir: "/downloads/complete/example".to_string(),
        category: None,
        size_bytes: None,
        completed_at: None,
        parameters: vec![],
        posted_file_names: Vec::new(),
    }
}

#[tokio::test]
async fn a_configured_move_is_downgraded_to_copy_while_a_torrent_may_still_be_seeding() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    let title = movie_title(&app, &user, "Move Guard").await;
    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("configure move import mode");
    assert_eq!(
        app.resolve_import_mode(Some(&title.library_id), &title.facet)
            .await
            .expect("resolve configured import mode"),
        ImportMode::Move,
        "the fixture must actually be configured for Move, or this test proves nothing"
    );

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(&config.id, "qbittorrent", "torrent-move-1")),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(effective, ImportMode::HardlinkOrCopy);
}

/// What the plugin-host trust floor hands the gate, and what the gate must do
/// with it.
///
/// A pre-audit torrent plugin reports `can_remove: Some(true)` (registry
/// qBittorrent 1.0.5 hardcodes it) and computes `can_move_files` under the old
/// "safe to move while seeding" rule. `crates/scryer-plugins/src/seeding_trust.rs`
/// rewrites that pair into `can_remove: None` while leaving a refusal to move
/// alone; this is the receiving end of that hand-off — the shape reaches the
/// gate through the domain snapshot on the client row.
///
/// Both halves matter: the unknown verdict must Hold rather than release, and
/// the surviving `Some(false)` must still force a copy. Erasing that refusal
/// instead would have made the floor *upgrade* a stale plugin's import to
/// `Move`, since the gate reads stability as "not explicitly false".
#[tokio::test]
async fn the_shape_the_trust_floor_produces_holds_the_entry_and_keeps_the_import_a_copy() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config =
        create_enabled_download_client_config(&app, &user, "Stale qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Pre-Audit Plugin").await;
    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("configure move import mode");

    let item_id = "torrent-below-floor-1";
    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        item_id,
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            // Post-floor: the plugin said `Some(true)`, the host does not
            // believe it.
            can_remove: None,
            // Post-floor: the plugin's own refusal to move, kept verbatim.
            can_move_files: Some(false),
            seed_ratio: Some(0.3),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(
        outcome,
        TerminalDownloadCleanupOutcome::HeldForSeeding,
        "an unknown client verdict holds instead of releasing the entry"
    );
    assert_eq!(
        outcome.seeding.as_ref().map(|report| report.reason.code()),
        Some("no_resolved_goals_and_client_verdict_unknown")
    );
    assert!(download_client.deleted_requests.lock().await.is_empty());

    app.runtime
        .acquisition
        .tracked_download_snapshot
        .write()
        .await
        .insert(
            tracked.id.clone(),
            crate::tracked_downloads::TrackedDownloadQueueMetadata::from(&tracked),
        );

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(&config.id, "qbittorrent", item_id)),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(
        effective,
        ImportMode::HardlinkOrCopy,
        "a plugin that says the data is not stable still forces a copy"
    );
}

#[tokio::test]
async fn a_configured_move_survives_for_usenet_imports() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    let title = movie_title(&app, &user, "Move Usenet").await;
    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("configure move import mode");

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(&config.id, "nzbget", "nzb-move-1")),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(effective, ImportMode::Move);
}

#[tokio::test]
async fn a_configured_hardlink_or_copy_is_never_upgraded_by_the_gate() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    let title = movie_title(&app, &user, "Copy Stays Copy").await;

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(&config.id, "qbittorrent", "torrent-copy-1")),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(effective, ImportMode::HardlinkOrCopy);
}

// ── tracked-state transition ──────────────────────────────────────────────

#[tokio::test]
async fn a_restarted_burned_torrent_stays_failed_while_held_for_seeding() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, submissions) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Restarted Burned Torrent").await;
    let message = "post-download rule(s) blocked import: language policy";
    let mut before_restart = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-burned-restart-1",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    before_restart.client_item.download_id =
        Some("scryer-download:torrent-burned-restart-1".to_string());
    before_restart.status = scryer_domain::TrackedDownloadStatus::Error;
    before_restart.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from(
        message.to_string(),
    )];
    let id = crate::tracked_downloads::tracked_download_id_for_item(&before_restart.client_item);
    let identity =
        crate::tracked_downloads::observed_queue_item_identity(&before_restart.client_item);
    let source_identity = crate::ClientJobLocator::new(
        Some(before_restart.client_id.as_str()),
        &before_restart.client_type,
        &before_restart.client_item.download_client_item_id,
    );
    submissions
        .record_identity_tracked_state(
            &identity,
            Some(&source_identity),
            TrackedDownloadState::Failed.as_str(),
            Some("import_gate_rejected"),
            Some(message),
        )
        .await
        .expect("persist burned failure before restart");

    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker
        .track(&app, before_restart.client_item.clone())
        .await;

    let restored = tracker.find(&id).expect("reconstructed tracked download");
    assert_eq!(restored.state, TrackedDownloadState::Failed);
    assert!(restored.burned_by_import_gate);
    assert_eq!(restored.status, scryer_domain::TrackedDownloadStatus::Error);
    assert_eq!(
        crate::tracked_downloads::status_texts(&restored.status_messages),
        vec![message.to_string()]
    );

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Failed,
    )
    .await;

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Failed,
    )
    .await;

    let held = tracker
        .find(&id)
        .expect("held burned torrent stays tracked");
    assert_eq!(held.state, TrackedDownloadState::Failed);
    assert!(held.burned_by_import_gate);
    assert_eq!(held.status, scryer_domain::TrackedDownloadStatus::Error);
    assert_eq!(crate::tracked_downloads::status_texts(&held.status_messages),
        vec![
            message.to_string(),
            "Kept in the download client until its seeding goal is met; the entry and its data are removed then."
                .to_string(),
        ]
    );
    assert!(download_client.deleted_requests.lock().await.is_empty());
    assert_eq!(
        submissions
            .get_identity_tracked_state_reason(&identity, Some(&source_identity))
            .await
            .expect("read durable failure reason")
            .as_deref(),
        Some("import_gate_rejected")
    );
}

#[tokio::test]
async fn a_held_torrent_is_parked_in_imported_seeding_and_stays_tracked() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, submissions) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Park Me").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-park-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    let parked = tracker
        .find(&id)
        .expect("a held torrent must stay tracked so it re-enters the gate and stays visible");
    assert_eq!(parked.state, TrackedDownloadState::ImportedSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
    assert_eq!(
        submissions
            .tracked_states
            .lock()
            .await
            .values()
            .next()
            .cloned(),
        Some(TrackedDownloadState::ImportedSeeding.as_str().to_string()),
        "the parked state must be persisted so a restart does not re-derive and remove it"
    );
}

#[tokio::test]
async fn a_usenet_download_still_stops_being_tracked_once_it_is_removed() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Settle Me").await;

    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-settle-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let (_root, payload) = host_payload_fixture(&app, &user, &download_client, &tracked).await;
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    assert!(tracker.find(&id).is_none());
    assert!(!payload.exists());
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id.clone()),
            None,
            "nzb-settle-1".to_string(),
            true,
            false
        )]
    );
}

// ── persisted seed-goal read ──────────────────────────────────────────────

/// Serves only the seed-goal reads; every other repository method is inert.
/// This pins the exact lookup the gate performs against the grab-time
/// persistence contract.
#[derive(Default)]
pub(super) struct SeedGoalOnlySubmissionRepo {
    by_canonical_download_id:
        std::sync::Mutex<HashMap<scryer_domain::download_identity::DownloadId, PersistedSeedGoals>>,
    by_identity: std::sync::Mutex<HashMap<String, PersistedSeedGoals>>,
    by_info_hash: std::sync::Mutex<HashMap<String, PersistedSeedGoals>>,
    canonical_lookups: std::sync::Mutex<Vec<Option<scryer_domain::download_identity::DownloadId>>>,
    identity_lookups: std::sync::Mutex<Vec<ClientJobLocator>>,
    info_hash_lookups: std::sync::Mutex<Vec<String>>,
    /// One entry per batched read, holding the identities it was asked for.
    batch_lookups: std::sync::Mutex<Vec<Vec<ClientJobLocator>>>,
    /// When set, the batched read fails — the prefetch must then degrade to
    /// per-row reads, never to "these torrents have no obligation".
    batch_fails: std::sync::atomic::AtomicBool,
    pub(super) identity_fails: std::sync::atomic::AtomicBool,
    info_hash_fails: std::sync::atomic::AtomicBool,
    /// The grab record failure handling asks for. Empty unless a test sets it.
    grabbed: std::sync::Mutex<Vec<DownloadSubmission>>,
}

#[async_trait]
impl DownloadSubmissionRepository for SeedGoalOnlySubmissionRepo {
    async fn record_submission(&self, _: DownloadSubmission) -> AppResult<()> {
        Ok(())
    }

    async fn record_ambiguous_submission(&self, _: DownloadSubmission) -> AppResult<()> {
        Ok(())
    }

    async fn record_submission_with_identity(
        &self,
        _: DownloadSubmission,
        _: crate::DownloadSubmissionIdentity,
        _: Option<PersistedSeedGoals>,
    ) -> AppResult<crate::CanonicalDownloadIdentityDisposition> {
        Ok(crate::CanonicalDownloadIdentityDisposition::Requested)
    }

    async fn find_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(self
            .grabbed
            .lock()
            .expect("grabbed submissions")
            .iter()
            .find(|submission| &ClientJobLocator::from_submission(submission) == identity)
            .cloned())
    }

    async fn list_for_client_items(
        &self,
        _: &[ClientJobLocator],
    ) -> AppResult<Vec<DownloadSubmission>> {
        Ok(vec![])
    }

    async fn list_for_title(&self, _: &str) -> AppResult<Vec<DownloadSubmission>> {
        Ok(vec![])
    }

    async fn list_for_client_item_ids(&self, _: &[String]) -> AppResult<Vec<DownloadSubmission>> {
        Ok(vec![])
    }

    async fn find_by_title_and_request_signature(
        &self,
        _: &str,
        _: &str,
        _: DownloadSubmissionPurpose,
        _: &SubmissionScope,
    ) -> AppResult<Option<DownloadSubmission>> {
        Ok(None)
    }

    async fn delete_for_title(&self, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn delete_by_client_item_id(&self, _: &ClientJobLocator) -> AppResult<()> {
        Ok(())
    }

    async fn update_tracked_state(&self, _: &ClientJobLocator, _: &str) -> AppResult<()> {
        Ok(())
    }

    async fn get_tracked_state(&self, _: &ClientJobLocator) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn get_seed_goals(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        if self.identity_fails.load(Ordering::Relaxed) {
            return Err(AppError::Repository("seed goal read unavailable".into()));
        }
        self.identity_lookups
            .lock()
            .expect("identity lookup log")
            .push(identity.clone());
        Ok(self
            .by_identity
            .lock()
            .expect("seed goals by identity")
            .get(&identity.item_id)
            .cloned())
    }

    async fn get_seed_goals_for_download(
        &self,
        canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        self.canonical_lookups
            .lock()
            .expect("canonical lookup log")
            .push(canonical_download_id.cloned());
        let canonical = canonical_download_id.and_then(|canonical_download_id| {
            self.by_canonical_download_id
                .lock()
                .expect("seed goals by canonical download id")
                .get(canonical_download_id)
                .cloned()
        });
        let legacy = self.get_seed_goals(identity).await?;
        Ok(legacy.or(canonical))
    }

    async fn find_seed_goals_by_info_hash(
        &self,
        info_hash: &str,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        if self.info_hash_fails.load(Ordering::Relaxed) {
            return Err(AppError::Repository("seed hash read unavailable".into()));
        }
        self.info_hash_lookups
            .lock()
            .expect("info hash lookup log")
            .push(info_hash.to_string());
        Ok(self
            .by_info_hash
            .lock()
            .expect("seed goals by info hash")
            .get(info_hash)
            .cloned())
    }

    async fn list_seed_goals_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, PersistedSeedGoals)>> {
        self.batch_lookups
            .lock()
            .expect("batch lookup log")
            .push(client_items.to_vec());
        if self.batch_fails.load(std::sync::atomic::Ordering::Relaxed) {
            return Err(crate::AppError::Repository("batch read failed".into()));
        }
        let by_identity = self.by_identity.lock().expect("seed goals by identity");
        Ok(client_items
            .iter()
            .filter_map(|identity| {
                by_identity
                    .get(&identity.item_id)
                    .cloned()
                    .map(|goals| (identity.clone(), goals))
            })
            .collect())
    }
}

pub(super) fn persisted_goals(never_remove: bool) -> PersistedSeedGoals {
    PersistedSeedGoals {
        seeding_profile_id: Some("profile-1".to_string()),
        seed_goal_ratio: Some(2.0),
        seed_goal_seconds: None,
        never_remove,
        goal_met_action: Some(scryer_domain::SeedGoalMetAction::RemoveEntry),
        post_import_tracking: scryer_domain::PostImportTracking::Park,
        resolution_source: crate::SeedGoalResolutionSource::Indexer,
        info_hash: None,
    }
}

/// The same grab, but under a profile whose post-import tracking is `HandOff`.
fn handed_off_goals() -> PersistedSeedGoals {
    PersistedSeedGoals {
        post_import_tracking: scryer_domain::PostImportTracking::HandOff,
        ..persisted_goals(false)
    }
}

#[tokio::test]
async fn the_gate_reads_the_goals_a_grab_was_persisted_under() {
    use crate::seeding_gate::{SeedGoalLookupKey, SeedGoalsRead};

    let item_id = "abcdef0123456789abcdef0123456789abcdef01";
    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_identity
        .lock()
        .expect("seed goals by identity")
        .insert(item_id.to_string(), persisted_goals(true));

    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();

    let key = SeedGoalLookupKey {
        client_reported_protocol: None,
        canonical_download_id: None,
        client_id: "client-1".to_string(),
        client_type: "qbittorrent".to_string(),
        client_item_id: item_id.to_string(),
        info_hash: Some(item_id.to_string()),
        job_protocol: crate::seeding_gate::DownloadJobProtocol::Unknown,
    };
    let goals = app
        .resolved_seed_goals(&key, None)
        .await
        .expect("goal lookup should succeed")
        .expect("persisted goals should be found by client identity");

    assert_eq!(goals.seed_goal_ratio, Some(2.0));
    assert!(goals.never_remove);
    assert_eq!(
        repo.identity_lookups
            .lock()
            .expect("identity lookup log")
            .len(),
        1
    );
    assert!(
        repo.info_hash_lookups
            .lock()
            .expect("info hash lookup log")
            .is_empty(),
        "the info-hash fallback must not run when client identity already answered"
    );
}

#[tokio::test]
async fn the_gate_falls_back_to_the_info_hash_when_the_client_item_id_moved() {
    use crate::seeding_gate::{SeedGoalLookupKey, SeedGoalsRead};

    let info_hash = "abcdef0123456789abcdef0123456789abcdef01";
    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_info_hash
        .lock()
        .expect("seed goals by info hash")
        .insert(info_hash.to_string(), persisted_goals(false));

    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();

    let key = SeedGoalLookupKey {
        client_reported_protocol: None,
        canonical_download_id: None,
        client_id: "client-1".to_string(),
        client_type: "qbittorrent".to_string(),
        client_item_id: "some-other-item-id".to_string(),
        info_hash: Some(info_hash.to_string()),
        job_protocol: crate::seeding_gate::DownloadJobProtocol::Unknown,
    };
    let goals = app
        .resolved_seed_goals(&key, None)
        .await
        .expect("goal lookup should succeed")
        .expect("persisted goals should be found by info hash");

    assert_eq!(goals.seed_goal_ratio, Some(2.0));
    assert_eq!(
        repo.info_hash_lookups
            .lock()
            .expect("info hash lookup log")
            .clone(),
        vec![info_hash.to_string()]
    );
}

#[tokio::test]
async fn canonical_seed_policy_overrides_a_tuple_batch_and_missing_plugins_hold() {
    use crate::seeding_gate::{SeedGoalBatch, SeedGoalLookupKey, SeedGoalsRead};
    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    let id = scryer_domain::download_identity::DownloadId::new();
    repo.by_canonical_download_id
        .lock()
        .unwrap()
        .insert(id, persisted_goals(true));
    repo.by_identity
        .lock()
        .unwrap()
        .insert("job".into(), persisted_goals(false));
    let (mut app, _, _) = bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();
    let locator = ClientJobLocator::new(Some("client"), "qbittorrent", "job");
    let batch = SeedGoalBatch::prefetch(&app, &[locator]).await;
    repo.by_identity.lock().unwrap().clear();
    let mut key = SeedGoalLookupKey {
        canonical_download_id: Some(id),
        client_id: "client".into(),
        client_type: "qbittorrent".into(),
        client_item_id: "job".into(),
        ..Default::default()
    };
    assert!(
        app.resolved_seed_goals(&key, Some(&batch))
            .await
            .unwrap()
            .unwrap()
            .never_remove
    );
    key.client_type = "unavailable-plugin".into();
    assert!(crate::seeding_gate::client_type_is_torrent(
        &app,
        &key.client_type
    ));
    let decision = crate::seeding_gate::evaluate_seeding_gate_with(
        &app,
        &key,
        true,
        Some(crate::seeding_gate::TorrentSeedingObservation {
            can_remove: Some(true),
            ..Default::default()
        }),
        None,
    )
    .await;
    assert_eq!(
        decision.outcome,
        crate::seeding_gate::SeedingGateOutcome::Hold
    );
    assert_eq!(
        decision.import_mode(ImportMode::Move),
        ImportMode::HardlinkOrCopy
    );
}

#[tokio::test]
async fn unavailable_seed_goals_hold_even_when_the_client_allows_removal() {
    for hash_failure in [false, true] {
        let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
        repo.identity_fails.store(!hash_failure, Ordering::Relaxed);
        repo.info_hash_fails.store(hash_failure, Ordering::Relaxed);
        let (mut app, _, _) =
            bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
        app.services.workflow.download_submissions = repo;
        let key = crate::seeding_gate::SeedGoalLookupKey {
            client_type: "qbittorrent".into(),
            client_id: "client".into(),
            client_item_id: "job".into(),
            info_hash: Some("hash".into()),
            ..Default::default()
        };
        let decision = crate::seeding_gate::evaluate_seeding_gate_with(
            &app,
            &key,
            true,
            Some(crate::seeding_gate::TorrentSeedingObservation {
                can_remove: Some(true),
                can_move_files: Some(true),
                ..Default::default()
            }),
            None,
        )
        .await;
        assert_eq!(
            decision.outcome,
            crate::seeding_gate::SeedingGateOutcome::Hold
        );
        assert_eq!(
            decision.import_mode(ImportMode::Move),
            ImportMode::HardlinkOrCopy
        );
    }
}

#[tokio::test]
async fn failed_torrents_honor_persisted_profiles_and_unknown_fresh_observations() {
    let client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Failed but still obligated").await;
    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "seed-job",
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            seed_ratio: Some(0.5),
            ..Default::default()
        },
        &mut tracked,
    );
    for never_remove in [false, true] {
        app.services.workflow.download_submissions =
            goals_repo("seed-job", persisted_goals(never_remove));
        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Failed,
            None,
        )
        .await;
        assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    }
    // A fresh unknown observation must not borrow the old cached release.
    app.services.workflow.download_submissions = Arc::new(SeedGoalOnlySubmissionRepo::default());
    tracked.state = TrackedDownloadState::Imported;
    app.runtime
        .acquisition
        .tracked_download_snapshot
        .write()
        .await
        .insert(
            tracked.id.clone(),
            crate::tracked_downloads::TrackedDownloadQueueMetadata::from(&tracked),
        );
    tracked.client_item.seeding = None;
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(client.deleted_requests.lock().await.is_empty());
    assert!(client.paused_requests.lock().await.is_empty());
}

#[tokio::test]
async fn a_never_remove_profile_holds_a_torrent_the_client_says_is_removable() {
    let item_id = "abcdef0123456789abcdef0123456789abcdef02";
    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_identity
        .lock()
        .expect("seed goals by identity")
        .insert(item_id.to_string(), persisted_goals(true));

    let download_client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Seed Forever").await;
    app.services.workflow.download_submissions = repo;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        item_id,
        &title,
        TrackedDownloadState::Imported,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

// ── the gate goes live: real observations flip each decision-table row ─────
//
// Every one of these torrents is held on a build with no observation plumbing
// (the gate's row 10, "no resolved goals and client verdict unknown"). They
// reach a different verdict here only because the download-client adapter now
// carries `can_remove` / `can_move_files` / the torrent projection onto the
// client-item snapshot, and the reconcile tick hands that snapshot to the gate.

fn observed(snapshot: DownloadSeedingSnapshot, tracked: &mut TrackedDownload) {
    tracked.client_item.seeding = Some(snapshot);
}

pub(super) fn goals_repo(
    item_id: &str,
    goals: PersistedSeedGoals,
) -> Arc<SeedGoalOnlySubmissionRepo> {
    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_identity
        .lock()
        .expect("seed goals by identity")
        .insert(item_id.to_string(), goals);
    repo
}

async fn torrent_cleanup_fixture(
    download_client: Arc<StubDownloadClient>,
    name: &str,
    item_id: &str,
    goals: Option<PersistedSeedGoals>,
) -> (AppUseCase, TrackedDownload) {
    let (mut app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, name).await;
    if let Some(goals) = goals {
        app.services.workflow.download_submissions = goals_repo(item_id, goals);
    }
    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        item_id,
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    (app, tracked)
}

async fn rtorrent_cleanup_fixture(
    download_client: Arc<StubDownloadClient>,
    name: &str,
    item_id: &str,
) -> (
    AppUseCase,
    User,
    scryer_domain::DownloadClientConfig,
    TrackedDownload,
) {
    let (app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "rTorrent", "rtorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, name).await;
    let tracked = tracked_for(
        &config.id,
        "rtorrent",
        item_id,
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    record_host_job_ownership(&app, &tracked, "Release").await;
    (app, user, config, tracked)
}

#[tokio::test]
async fn a_client_that_reports_its_obligation_met_now_releases_the_entry() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Client Says Done",
        "torrent-live-1",
        None,
    )
    .await;

    // Without the observation this is the fail-closed row: held forever.
    let held = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;
    assert_eq!(held, TerminalDownloadCleanupOutcome::HeldForSeeding);

    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            seed_ratio: Some(3.1),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        download_client
            .deleted_requests
            .lock()
            .await
            .iter()
            .map(|(_, _, item_id, _, remove_data)| (item_id.clone(), *remove_data))
            .collect::<Vec<_>>(),
        // A released torrent's payload goes with its entry, Sonarr's
        // `RemoveItem(item, deleteData: true)`. The import already produced the
        // library file; leaving the client's copy behind would orphan it.
        vec![("torrent-live-1".to_string(), true)]
    );
}

#[tokio::test]
async fn rtorrent_cleanup_retries_entry_removal_after_deleting_the_mapped_payload() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, config, mut tracked) = rtorrent_cleanup_fixture(
        download_client.clone(),
        "rTorrent Cleanup",
        "rtorrent-cleanup-1",
    )
    .await;
    let tempdir = tempfile::tempdir().expect("temporary download root");
    let local_root = tempdir.path().join("downloads");
    let payload = local_root.join("Release");
    std::fs::create_dir_all(&payload).expect("create payload directory");
    std::fs::write(payload.join("movie.mkv"), b"media").expect("create payload file");

    app.update_download_client_config(
        &user,
        crate::DownloadClientConfigUpdate {
            id: config.id.clone(),
            config_json: Some(format!(
                r#"{{"remote_path_mappings":"/remote/downloads => {}\n{} => /only-if-remapped-twice"}}"#,
                local_root.display(),
                local_root.display()
            )),
            ..Default::default()
        },
    )
    .await
    .expect("configure remote path mapping");
    download_client
        .set_client_status(crate::DownloadClientStatus {
            remote_output_roots: vec![local_root.display().to_string()],
            ..Default::default()
        })
        .await;
    download_client
        .completed_downloads
        .lock()
        .await
        .push(scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "rtorrent".to_string(),
            client_id: config.id.clone(),
            download_client_item_id: "rtorrent-cleanup-1".to_string(),
            download_id: None,
            name: "Release".to_string(),
            release_name: None,
            dest_dir: "/remote/downloads/Release".to_string(),
            category: Some("scryer-movies".to_string()),
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        });
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );
    download_client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());

    *download_client.delete_error.lock().await = Some("transient delete failure".to_string());
    let first_outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(
        first_outcome,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert!(!payload.exists(), "the host must delete the mapped payload");
    assert_eq!(
        std::fs::read_dir(&local_root)
            .expect("read output root after payload deletion")
            .count(),
        1,
        "a durable checkpoint must keep the mounted root distinguishable from an empty mountpoint"
    );

    *download_client.delete_error.lock().await = None;
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        std::fs::read_dir(&local_root)
            .expect("read output root after cleanup completion")
            .count(),
        0,
        "the checkpoint must be removed with the rTorrent entry"
    );
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id),
            None,
            "rtorrent-cleanup-1".to_string(),
            true,
            false,
        )],
        "rTorrent receives entry-only removal after host payload cleanup"
    );
}

#[tokio::test]
async fn rtorrent_cleanup_refuses_to_delete_an_output_root() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, _user, config, mut tracked) = rtorrent_cleanup_fixture(
        download_client.clone(),
        "rTorrent Root Guard",
        "rtorrent-root-1",
    )
    .await;
    let tempdir = tempfile::tempdir().expect("temporary download root");
    let root = tempdir.path().join("downloads");
    std::fs::create_dir_all(&root).expect("create output root");
    std::fs::write(root.join(".mounted"), b"mounted").expect("make root available");
    configure_host_cleanup_root(&app, &_user, &config.id, &root).await;
    download_client
        .set_client_status(crate::DownloadClientStatus {
            remote_output_roots: vec![root.display().to_string()],
            ..Default::default()
        })
        .await;
    download_client
        .completed_downloads
        .lock()
        .await
        .push(scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "rtorrent".to_string(),
            client_id: config.id,
            download_client_item_id: "rtorrent-root-1".to_string(),
            download_id: None,
            name: "downloads".to_string(),
            release_name: None,
            dest_dir: root.display().to_string(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        });
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(root.exists());
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn rtorrent_cleanup_refuses_a_symlinked_payload_ancestor() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, _user, config, mut tracked) = rtorrent_cleanup_fixture(
        download_client.clone(),
        "rTorrent Symlink Guard",
        "rtorrent-symlink-1",
    )
    .await;
    let tempdir = tempfile::tempdir().expect("temporary download root");
    let root = tempdir.path().join("downloads");
    let outside = tempdir.path().join("library");
    let payload = outside.join("Release");
    std::fs::create_dir_all(&root).expect("create output root");
    std::fs::write(root.join(".mounted"), b"mounted").expect("make root available");
    std::fs::create_dir_all(&payload).expect("create outside payload");
    std::fs::write(payload.join("movie.mkv"), b"media").expect("create outside media");
    std::os::unix::fs::symlink(&outside, root.join("escape"))
        .expect("create payload ancestor symlink");
    configure_host_cleanup_root(&app, &_user, &config.id, &root).await;
    download_client
        .set_client_status(crate::DownloadClientStatus {
            remote_output_roots: vec![root.display().to_string()],
            ..Default::default()
        })
        .await;
    download_client
        .completed_downloads
        .lock()
        .await
        .push(scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "rtorrent".to_string(),
            client_id: config.id,
            download_client_item_id: "rtorrent-symlink-1".to_string(),
            download_id: None,
            name: "Release".to_string(),
            release_name: None,
            dest_dir: root.join("escape/Release").display().to_string(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        });
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::RetryableFailure);
    assert!(payload.exists(), "the symlink target must remain intact");
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[cfg(unix)]
#[tokio::test]
async fn rtorrent_cleanup_allows_an_output_root_below_a_symlinked_ancestor() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (mut app, _user, config, mut tracked) = rtorrent_cleanup_fixture(
        download_client.clone(),
        "rTorrent Symlinked Root Ancestor",
        "rtorrent-ancestor-1",
    )
    .await;
    let tempdir = tempfile::tempdir().expect("temporary download root");
    let real_parent = tempdir.path().join("private");
    let real_root = real_parent.join("downloads");
    let alias = tempdir.path().join("var");
    let reported_root = alias.join("downloads");
    let payload = reported_root.join("release.mkv");
    std::fs::create_dir_all(&real_root).expect("create output root");
    std::fs::write(real_root.join(".mounted"), b"mounted").expect("make root available");
    std::os::unix::fs::symlink(&real_parent, &alias).expect("create root ancestor alias");
    std::fs::write(&payload, b"media").expect("create payload file through alias");
    record_file_import_ownership(&mut app, &tracked, &payload).await;
    configure_host_cleanup_root(&app, &_user, &config.id, &reported_root).await;
    download_client
        .set_client_status(crate::DownloadClientStatus {
            remote_output_roots: vec![reported_root.display().to_string()],
            ..Default::default()
        })
        .await;
    download_client
        .completed_downloads
        .lock()
        .await
        .push(scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "rtorrent".to_string(),
            client_id: config.id.clone(),
            download_client_item_id: "rtorrent-ancestor-1".to_string(),
            download_id: None,
            name: "release.mkv".to_string(),
            release_name: None,
            dest_dir: payload.display().to_string(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        });
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!real_root.join("release.mkv").exists());
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id),
            None,
            "rtorrent-ancestor-1".to_string(),
            true,
            false,
        )]
    );
}

#[tokio::test]
async fn rtorrent_cleanup_deletes_a_direct_completed_file() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (mut app, _user, config, mut tracked) = rtorrent_cleanup_fixture(
        download_client.clone(),
        "rTorrent Direct File Cleanup",
        "rtorrent-file-1",
    )
    .await;
    let tempdir = tempfile::tempdir().expect("temporary download root");
    let root = tempdir.path().join("downloads");
    let payload = root.join("release.mkv");
    std::fs::create_dir_all(&root).expect("create output root");
    std::fs::write(root.join(".mounted"), b"mounted").expect("make root available");
    std::fs::write(&payload, b"media").expect("create payload file");
    record_file_import_ownership(&mut app, &tracked, &payload).await;
    configure_host_cleanup_root(&app, &_user, &config.id, &root).await;
    download_client
        .set_client_status(crate::DownloadClientStatus {
            remote_output_roots: vec![root.display().to_string()],
            ..Default::default()
        })
        .await;
    download_client
        .completed_downloads
        .lock()
        .await
        .push(scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: None,
            subtitle_paths: Vec::new(),
            client_type: "rtorrent".to_string(),
            client_id: config.id.clone(),
            download_client_item_id: "rtorrent-file-1".to_string(),
            download_id: None,
            name: "release.mkv".to_string(),
            release_name: None,
            dest_dir: payload.display().to_string(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: Vec::new(),
            posted_file_names: Vec::new(),
        });
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(
        download_client.deleted_requests.lock().await.clone(),
        vec![(
            Some(config.id),
            None,
            "rtorrent-file-1".to_string(),
            true,
            false,
        )]
    );
}

#[tokio::test]
async fn an_ignored_torrent_is_left_in_its_client() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Ignored Torrent").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-ignored-1",
        &title,
        TrackedDownloadState::Ignored,
        true,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Ignored,
        None,
    )
    .await;

    // Ignoring a download says "stop tracking this": its entry keeps seeding
    // and its data stays, so cleanup settles without asking the client.
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::NotConfigured);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn a_torrent_released_by_its_persisted_goal_takes_its_data_with_it() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Goal Met With Data",
        "torrent-live-9",
        Some(persisted_goals(false)),
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.4),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::ImportedSeeding,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    let requests = download_client.deleted_requests.lock().await.clone();
    assert_eq!(
        requests
            .iter()
            .map(|(_, _, item_id, _, remove_data)| (item_id.clone(), *remove_data))
            .collect::<Vec<_>>(),
        vec![("torrent-live-9".to_string(), true)]
    );
}

#[tokio::test]
async fn an_observed_ratio_past_the_persisted_goal_beats_a_client_saying_no() {
    let download_client = Arc::new(StubDownloadClient::default());
    // Persisted goal: ratio 2.0, remove the entry when met.
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Goal Met",
        "torrent-live-2",
        Some(persisted_goals(false)),
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            // The client is asserting one of *its* limits is unmet. That is a
            // different question from the profile goal Scryer was told to
            // enforce, and it is not a veto.
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.4),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
}

#[tokio::test]
async fn an_observed_ratio_short_of_the_persisted_goal_still_holds() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Goal Unmet",
        "torrent-live-3",
        Some(persisted_goals(false)),
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            // Even a client volunteering "yes, remove it" cannot discharge a
            // Scryer goal that is demonstrably unmet.
            can_remove: Some(true),
            can_move_files: Some(true),
            seed_ratio: Some(0.7),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn an_observed_private_torrent_without_goals_is_held_forever() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Private Rail",
        "torrent-live-4",
        None,
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            is_private: Some(true),
            seed_ratio: Some(9.0),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    // The same observation on a public (or unknown) torrent releases it; the
    // private flag is the whole difference.
    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;
    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);

    tracked
        .client_item
        .seeding
        .as_mut()
        .expect("observation")
        .is_private = None;
    let released = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;
    assert_eq!(released, TerminalDownloadCleanupOutcome::Removed);
}

#[tokio::test]
async fn an_absent_observation_holds_exactly_as_it_did_before_the_plumbing() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Nothing Observed",
        "torrent-live-5",
        None,
    )
    .await;
    assert!(tracked.client_item.seeding.is_none());

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn every_tick_re_reads_the_observation_rather_than_the_one_that_parked_the_row() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Fresh Every Tick",
        "torrent-live-6",
        Some(persisted_goals(false)),
    )
    .await;

    // Tick 1: ratio well short of the goal.
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(0.2),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );
    assert_eq!(
        crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::ImportedSeeding,
            None,
        )
        .await,
        TerminalDownloadCleanupOutcome::HeldForSeeding
    );

    // Tick 2: the poller refreshed the client item and the ratio has moved.
    // A gate reading a cached first sighting would still hold here.
    tracked
        .client_item
        .seeding
        .as_mut()
        .expect("observation")
        .seed_ratio = Some(2.0);

    assert_eq!(
        crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::ImportedSeeding,
            None,
        )
        .await,
        TerminalDownloadCleanupOutcome::Removed
    );
}

#[tokio::test]
async fn the_wall_clock_fallback_covers_clients_with_no_seed_time_counter() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Wall Clock",
        "torrent-live-7",
        Some(PersistedSeedGoals {
            seed_goal_ratio: None,
            seed_goal_seconds: Some(3_600),
            ..persisted_goals(false)
        }),
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            can_remove: None,
            can_move_files: Some(true),
            // No ratio, no seed-time counter — freebox, hadouken, aria2.
            completed_at: Some(
                (chrono::Utc::now() - chrono::Duration::seconds(7_200)).to_rfc3339(),
            ),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    assert_eq!(
        crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::ImportedSeeding,
            None,
        )
        .await,
        TerminalDownloadCleanupOutcome::Removed
    );
}

#[tokio::test]
async fn a_stop_seeding_profile_pauses_the_torrent_instead_of_removing_it() {
    // Only reachable now that an observation can release a torrent: before the
    // plumbing every wiring-level path either held or vanished, so the
    // `StopSeeding` action had no end-to-end coverage.
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Stop Seeding",
        "torrent-live-8",
        Some(PersistedSeedGoals {
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
            ..persisted_goals(false)
        }),
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.5),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::ImportedSeeding,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::SeedingEntryKept);
    assert!(
        download_client.deleted_requests.lock().await.is_empty(),
        "stop-seeding must leave the entry in the client"
    );
    assert_eq!(
        download_client
            .paused_requests
            .lock()
            .await
            .iter()
            .map(|(_, item_id)| item_id.clone())
            .collect::<Vec<_>>(),
        vec!["torrent-live-8".to_string()]
    );
}

/// The gate released the torrent but left the entry in the client, so the row
/// cannot simply be forgotten: nothing else would notice the operator removing
/// the entry later, and its binding would never end. It stays tracked and out
/// of the gate's way.
#[tokio::test]
async fn a_released_torrent_left_in_the_client_stays_tracked_without_re_running_the_gate() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Kept After Seeding",
        "torrent-live-kept-1",
        Some(PersistedSeedGoals {
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
            ..persisted_goals(false)
        }),
    )
    .await;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.5),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::ImportedSeeding,
    )
    .await;

    let retained = tracker
        .find(&id)
        .expect("an entry the gate left in the client stays tracked");
    assert_eq!(retained.state, TrackedDownloadState::Imported);
    assert!(retained.retained_in_client_after_cleanup);
    assert!(
        download_client.deleted_requests.lock().await.is_empty(),
        "the entry was kept, not removed"
    );
    assert_eq!(download_client.paused_requests.lock().await.len(), 1);

    // The reconcile tick must leave it alone: the gate already released it, so
    // re-offering would pause the torrent again once per poll.
    crate::app_usecase_integration::reconcile_terminal_tracked_downloads(&app, &mut tracker).await;

    assert!(
        tracker.find(&id).is_some(),
        "the reconcile tick must not drop a retained row"
    );
    assert_eq!(
        download_client.paused_requests.lock().await.len(),
        1,
        "a released entry must not be re-released on the next poll"
    );
}

// ── queue projection: goals joined beside the observation ─────────────────

#[tokio::test]
async fn queue_enrichment_joins_the_persisted_goals_onto_the_observed_row() {
    let item_id = "abcdef0123456789abcdef0123456789abcdef09";
    let repo = goals_repo(item_id, persisted_goals(false));
    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo;

    let mut item = queue_history_fixture_item(item_id, DownloadQueueState::Completed, 100);
    item.client_id = "client-1".to_string();
    item.client_type = "qbittorrent".to_string();
    item.progress_percent = 100;
    item.seeding = Some(DownloadSeedingSnapshot {
        can_remove: Some(false),
        can_move_files: Some(true),
        seed_ratio: Some(0.8),
        seed_time_seconds: Some(3_600),
        is_private: Some(false),
        ..DownloadSeedingSnapshot::default()
    });
    let mut items = vec![item];

    crate::enrich_download_queue_items_from_submissions(&app, &mut items).await;

    let seeding = items[0]
        .seeding
        .clone()
        .expect("the observation must survive enrichment");
    // Observation untouched, goals joined beside it.
    assert_eq!(seeding.seed_ratio, Some(0.8));
    assert_eq!(seeding.seed_time_seconds, Some(3_600));
    assert_eq!(seeding.seed_goal_ratio, Some(2.0));
    assert!(!seeding.never_remove);
    assert_eq!(
        crate::derive_download_seeding_state(&items[0]),
        Some(crate::DownloadSeedingState::Seeding)
    );
}

#[tokio::test]
async fn a_torrent_in_plain_seeding_carries_progress_before_it_is_ever_imported() {
    // Pre-import, post-completion: no tracked state at all, and the row still
    // has to show what it is waiting on.
    let item_id = "abcdef0123456789abcdef0123456789abcdef0a";
    let repo = goals_repo(item_id, persisted_goals(false));
    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo;

    let mut item = queue_history_fixture_item(item_id, DownloadQueueState::Completed, 100);
    item.client_id = "client-1".to_string();
    item.client_type = "qbittorrent".to_string();
    item.progress_percent = 100;
    item.tracked_state = None;
    item.seeding = Some(DownloadSeedingSnapshot {
        can_remove: Some(false),
        seed_ratio: Some(2.2),
        ..DownloadSeedingSnapshot::default()
    });
    let mut items = vec![item];

    crate::enrich_download_queue_items_from_submissions(&app, &mut items).await;

    assert_eq!(
        crate::derive_download_seeding_state(&items[0]),
        Some(crate::DownloadSeedingState::GoalMet)
    );
    assert_eq!(
        items[0]
            .seeding
            .as_ref()
            .and_then(|seeding| seeding.seed_goal_ratio),
        Some(2.0)
    );
}

#[tokio::test]
async fn the_import_mode_check_requires_fresh_client_evidence_even_with_a_releasing_snapshot() {
    let item_id = "torrent-move-lookup-1";
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    let title = movie_title(&app, &user, "Move After Seeding").await;
    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("configure move import mode");

    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        item_id,
        &title,
        TrackedDownloadState::ImportedSeeding,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            seed_ratio: Some(5.0),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    app.runtime
        .acquisition
        .tracked_download_snapshot
        .write()
        .await
        .insert(
            tracked.id.clone(),
            crate::tracked_downloads::TrackedDownloadQueueMetadata::from(&tracked),
        );

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(&config.id, "qbittorrent", item_id)),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(
        effective,
        ImportMode::Move,
        "a torrent the client says is done, with stable data, may be moved"
    );

    // The published snapshot still permits a move; only the fresh verdict changes.
    client.history_items.lock().await[0]
        .seeding
        .as_mut()
        .unwrap()
        .can_remove = Some(false);

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(&config.id, "qbittorrent", item_id)),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(effective, ImportMode::HardlinkOrCopy);
}

#[tokio::test]
async fn one_import_observes_the_client_once_and_the_next_import_observes_again() {
    let item_id = "torrent-emberfall-pack-1";
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    let title = movie_title(&app, &user, "Emberfall").await;
    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("configure move import mode");
    let completed = completed_for(&config.id, "qbittorrent", item_id);
    let resolve = || {
        crate::seeding_gate::resolve_seeding_safe_import_mode(
            &app,
            Some(&title.library_id),
            &title.facet,
            Some(&completed),
        )
    };

    // No fresh observation: the first file holds, and so does every later
    // file of that import even once the client could answer.
    crate::seeding_gate::with_import_seeding_observations(async {
        assert_eq!(
            resolve().await.expect("first file"),
            ImportMode::HardlinkOrCopy
        );
        let mut tracked = tracked_for(
            &config.id,
            "qbittorrent",
            item_id,
            &title,
            TrackedDownloadState::ImportedSeeding,
            true,
        );
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(true),
                can_move_files: Some(true),
                seed_ratio: Some(5.0),
                ..DownloadSeedingSnapshot::default()
            },
            &mut tracked,
        );
        client
            .history_items
            .lock()
            .await
            .push(tracked.client_item.clone());
        assert_eq!(
            resolve().await.expect("second file"),
            ImportMode::HardlinkOrCopy
        );
    })
    .await;

    // The next import observes again: the client now says the data is done
    // and stable, and that answer holds for the whole import even after the
    // client changes its mind.
    crate::seeding_gate::with_import_seeding_observations(async {
        assert_eq!(resolve().await.expect("first file"), ImportMode::Move);
        client.history_items.lock().await[0]
            .seeding
            .as_mut()
            .unwrap()
            .can_remove = Some(false);
        assert_eq!(resolve().await.expect("second file"), ImportMode::Move);
    })
    .await;

    // Outside an import every call observes, as before.
    assert_eq!(
        resolve().await.expect("unscoped call"),
        ImportMode::HardlinkOrCopy
    );
    crate::seeding_gate::with_import_seeding_observations(async {
        assert_eq!(
            resolve().await.expect("third import"),
            ImportMode::HardlinkOrCopy
        );
    })
    .await;
}

// ── what becomes of the source ────────────────────────────────────────────

/// The fate of the files of one completed download, as an import of it reads
/// it before placing them.
async fn source_fate(
    client_type: &str,
    remove_completed: bool,
    seeding: Option<DownloadSeedingSnapshot>,
) -> crate::ImportSourceAfterImport {
    let item_id = "fixture-download-1";
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "Client", client_type).await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, remove_completed, true)
        .await;
    let title = movie_title(&app, &user, "Fixture Movie").await;
    if let Some(snapshot) = seeding {
        let mut tracked = tracked_for(
            &config.id,
            client_type,
            item_id,
            &title,
            TrackedDownloadState::ImportedSeeding,
            true,
        );
        observed(snapshot, &mut tracked);
        client.history_items.lock().await.push(tracked.client_item);
    }
    crate::seeding_gate::source_after_download_import(
        &app,
        &title.library_id,
        &title.facet,
        Some(&completed_for(&config.id, client_type, item_id)),
    )
    .await
}

#[tokio::test]
async fn a_usenet_source_is_disposable_only_when_its_completed_download_is_removed() {
    use crate::ImportSourceAfterImport::{Disposable, Kept};

    assert_eq!(source_fate("nzbget", true, None).await, Disposable);
    assert_eq!(source_fate("nzbget", false, None).await, Kept);
}

#[tokio::test]
async fn a_torrent_source_is_disposable_only_once_its_seeding_is_discharged() {
    use crate::ImportSourceAfterImport::{Disposable, Kept};
    let snapshot = |can_remove: bool, can_move_files: bool| DownloadSeedingSnapshot {
        can_remove: Some(can_remove),
        can_move_files: Some(can_move_files),
        seed_ratio: Some(5.0),
        ..DownloadSeedingSnapshot::default()
    };

    let discharged = Some(snapshot(true, true));
    assert_eq!(
        source_fate("qbittorrent", true, discharged.clone()).await,
        Disposable
    );
    // The client keeps its completed downloads.
    assert_eq!(source_fate("qbittorrent", false, discharged).await, Kept);
    // Still seeding.
    assert_eq!(
        source_fate("qbittorrent", true, Some(snapshot(false, true))).await,
        Kept
    );
    // The client still has the files open where they are.
    assert_eq!(
        source_fate("qbittorrent", true, Some(snapshot(true, false))).await,
        Kept
    );
    // The client could not be asked.
    assert_eq!(source_fate("qbittorrent", true, None).await, Kept);
}

#[tokio::test]
async fn a_source_with_no_download_behind_it_is_kept() {
    let (app, user, _) = bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    let title = movie_title(&app, &user, "Fixture Movie").await;
    assert_eq!(
        crate::seeding_gate::source_after_download_import(
            &app,
            &title.library_id,
            &title.facet,
            None,
        )
        .await,
        crate::ImportSourceAfterImport::Kept
    );
}

// ── per-tick batching ─────────────────────────────────────────────────────

/// The reconcile tick re-offers every settled row on every poll, so the reads
/// each row used to do for itself are the shape being removed here.
#[tokio::test]
async fn the_reconcile_tick_reads_every_settled_row_s_goals_in_one_batch() {
    use crate::seeding_gate::{SeedGoalBatch, SeedGoalLookupKey, SeedGoalsRead};

    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    for item_id in ["torrent-a", "torrent-b", "torrent-c"] {
        repo.by_identity
            .lock()
            .expect("seed goals by identity")
            .insert(item_id.to_string(), persisted_goals(false));
    }

    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();

    let identities: Vec<ClientJobLocator> = ["torrent-a", "torrent-b", "torrent-c"]
        .iter()
        .map(|item_id| ClientJobLocator::new(Some("client-1"), "qbittorrent", item_id))
        .collect();
    let batch = SeedGoalBatch::prefetch(&app, &identities).await;

    assert_eq!(
        repo.batch_lookups.lock().expect("batch lookup log").len(),
        1,
        "one batched read for the whole tick"
    );
    assert!(
        repo.identity_lookups
            .lock()
            .expect("identity lookup log")
            .is_empty(),
        "the prefetch must not fall back to per-row identity reads"
    );

    for item_id in ["torrent-a", "torrent-b", "torrent-c"] {
        let key = SeedGoalLookupKey {
            client_reported_protocol: None,
            canonical_download_id: None,
            client_id: "client-1".to_string(),
            client_type: "qbittorrent".to_string(),
            client_item_id: item_id.to_string(),
            info_hash: None,
            job_protocol: crate::seeding_gate::DownloadJobProtocol::Unknown,
        };
        let goals = app
            .resolved_seed_goals(&key, Some(&batch))
            .await
            .expect("goal lookup should succeed")
            .expect("the batch answers for every row it covered");
        assert_eq!(goals.seed_goal_ratio, Some(2.0));
    }

    assert!(
        repo.identity_lookups
            .lock()
            .expect("identity lookup log")
            .is_empty(),
        "a row the batch answered must not repeat the identity query"
    );
    assert_eq!(
        repo.batch_lookups.lock().expect("batch lookup log").len(),
        1,
        "resolving rows must not trigger further batched reads"
    );
}

#[tokio::test]
async fn a_covered_row_without_goals_skips_the_identity_query_but_keeps_the_info_hash_fallback() {
    use crate::seeding_gate::{SeedGoalBatch, SeedGoalLookupKey, SeedGoalsRead};

    let info_hash = "abcdef0123456789abcdef0123456789abcdef01";
    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_info_hash
        .lock()
        .expect("seed goals by info hash")
        .insert(info_hash.to_string(), persisted_goals(false));

    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();

    let identity = ClientJobLocator::new(Some("client-1"), "qbittorrent", "moved-item-id");
    let batch = SeedGoalBatch::prefetch(&app, std::slice::from_ref(&identity)).await;

    let key = SeedGoalLookupKey {
        client_reported_protocol: None,
        canonical_download_id: None,
        client_id: "client-1".to_string(),
        client_type: "qbittorrent".to_string(),
        client_item_id: "moved-item-id".to_string(),
        info_hash: Some(info_hash.to_string()),
        job_protocol: crate::seeding_gate::DownloadJobProtocol::Unknown,
    };
    let goals = app
        .resolved_seed_goals(&key, Some(&batch))
        .await
        .expect("goal lookup should succeed")
        .expect("the info-hash fallback still runs for a covered row with no identity match");

    assert_eq!(goals.seed_goal_ratio, Some(2.0));
    assert!(
        repo.identity_lookups
            .lock()
            .expect("identity lookup log")
            .is_empty(),
        "the batch already answered the identity question"
    );
    assert_eq!(
        repo.info_hash_lookups
            .lock()
            .expect("info hash lookup log")
            .clone(),
        vec![info_hash.to_string()]
    );
}

#[tokio::test]
async fn a_row_the_batch_never_covered_still_takes_the_per_row_path() {
    use crate::seeding_gate::{SeedGoalBatch, SeedGoalLookupKey, SeedGoalsRead};

    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_identity
        .lock()
        .expect("seed goals by identity")
        .insert("uncovered".to_string(), persisted_goals(false));

    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();

    let covered = ClientJobLocator::new(Some("client-1"), "qbittorrent", "covered");
    let batch = SeedGoalBatch::prefetch(&app, std::slice::from_ref(&covered)).await;

    let key = SeedGoalLookupKey {
        client_reported_protocol: None,
        canonical_download_id: None,
        client_id: "client-1".to_string(),
        client_type: "qbittorrent".to_string(),
        client_item_id: "uncovered".to_string(),
        info_hash: None,
        job_protocol: crate::seeding_gate::DownloadJobProtocol::Unknown,
    };
    let goals = app
        .resolved_seed_goals(&key, Some(&batch))
        .await
        .expect("goal lookup should succeed")
        .expect("an uncovered row falls back to its own identity read");

    assert_eq!(goals.seed_goal_ratio, Some(2.0));
    assert_eq!(
        repo.identity_lookups
            .lock()
            .expect("identity lookup log")
            .len(),
        1
    );
}

/// A failed prefetch must degrade to per-row reads. Reading it as "no goals"
/// would release torrents that are still under obligation.
#[tokio::test]
async fn a_failed_prefetch_falls_back_to_per_row_reads() {
    use crate::seeding_gate::{SeedGoalBatch, SeedGoalLookupKey, SeedGoalsRead};

    let repo = Arc::new(SeedGoalOnlySubmissionRepo::default());
    repo.by_identity
        .lock()
        .expect("seed goals by identity")
        .insert("torrent-a".to_string(), persisted_goals(true));
    repo.batch_fails
        .store(true, std::sync::atomic::Ordering::Relaxed);

    let (mut app, _user, _) =
        bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    app.services.workflow.download_submissions = repo.clone();

    let identity = ClientJobLocator::new(Some("client-1"), "qbittorrent", "torrent-a");
    let batch = SeedGoalBatch::prefetch(&app, std::slice::from_ref(&identity)).await;

    let key = SeedGoalLookupKey {
        client_reported_protocol: None,
        canonical_download_id: None,
        client_id: "client-1".to_string(),
        client_type: "qbittorrent".to_string(),
        client_item_id: "torrent-a".to_string(),
        info_hash: None,
        job_protocol: crate::seeding_gate::DownloadJobProtocol::Unknown,
    };
    let goals = app
        .resolved_seed_goals(&key, Some(&batch))
        .await
        .expect("goal lookup should succeed")
        .expect("a failed prefetch must not read as 'no obligation'");

    assert!(goals.never_remove);
    assert_eq!(
        repo.identity_lookups
            .lock()
            .expect("identity lookup log")
            .len(),
        1
    );
}

/// Two settled rows of the same title, on the same client, in one tick: the
/// title lookup and the routing-entry read happen once, not once per row.
#[tokio::test]
async fn identical_routing_scopes_resolve_once_per_tick() {
    use crate::import::import::TerminalCleanupTickCache;

    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Shared Scope").await;

    let rows: Vec<TrackedDownload> = ["torrent-scope-1", "torrent-scope-2"]
        .iter()
        .map(|item_id| {
            tracked_for(
                &config.id,
                "qbittorrent",
                item_id,
                &title,
                TrackedDownloadState::ImportedSeeding,
                true,
            )
        })
        .collect();

    let identities: Vec<ClientJobLocator> = rows
        .iter()
        .map(|tracked| {
            ClientJobLocator::new(
                Some(tracked.client_id.as_str()),
                &tracked.client_type,
                &tracked.client_item.download_client_item_id,
            )
        })
        .collect();
    let cache = TerminalCleanupTickCache::prefetch(&app, &identities).await;

    for tracked in &rows {
        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            tracked,
            TrackedDownloadState::ImportedSeeding,
            Some(&cache),
        )
        .await;
        assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    }

    assert_eq!(
        cache.memo_reads(),
        (1, 1),
        "the title lookup and the removal-policy read are hoisted out of the per-row loop"
    );
}

// ── seeding history events ────────────────────────────────────────────────

async fn seeding_history_events(app: &AppUseCase) -> Vec<scryer_domain::DomainEvent> {
    let mut events = app
        .services
        .events
        .domain_events
        .list(&scryer_domain::DomainEventFilter {
            event_types: Some(vec![
                scryer_domain::DomainEventType::SeedingStarted,
                scryer_domain::DomainEventType::SeedingCompleted,
            ]),
            title_id: None,
            facet: None,
            stream_id: None,
            media_request_ids: None,
            after_sequence: None,
            before_sequence: None,
            limit: 0,
        })
        .await
        .expect("list seeding history events");
    events.sort_by_key(|event| event.sequence);
    events
}

/// A held torrent is re-offered to the gate on every poll; only the transition
/// that actually parked it is history.
#[tokio::test]
async fn parking_a_torrent_records_one_history_event_however_many_ticks_it_is_held() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "History Park").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-history-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    let events = seeding_history_events(&app).await;
    assert_eq!(events.len(), 1, "one park, one event");
    let scryer_domain::DomainEventPayload::SeedingStarted(data) = &events[0].payload else {
        panic!(
            "expected a seeding_started event, got {:?}",
            events[0].payload
        );
    };
    assert_eq!(data.download_client_item_id, "torrent-history-1");
    assert_eq!(data.client_id.as_deref(), Some(config.id.as_str()));
    assert_eq!(data.client_type.as_deref(), Some("qbittorrent"));
    assert_eq!(data.reason, "no_resolved_goals_and_client_verdict_unknown");
    assert_eq!(events[0].title_id.as_deref(), Some(title.id.as_str()));

    // Two more polls of the same held torrent.
    for _ in 0..2 {
        crate::app_usecase_integration::finalize_tracked_terminal_state(
            &app,
            &mut tracker,
            &id,
            TrackedDownloadState::ImportedSeeding,
        )
        .await;
    }

    assert_eq!(
        seeding_history_events(&app).await.len(),
        1,
        "a held torrent must not record an event per tick"
    );
}

#[tokio::test]
async fn releasing_a_parked_torrent_records_the_action_and_the_observed_progress() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "History Release").await;

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-history-2",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    // Tick 1: nothing observed, so the entry is parked.
    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;
    assert_eq!(seeding_history_events(&app).await.len(), 1);

    // Tick 2: the client now reports its obligation discharged.
    tracker
        .find_mut(&id)
        .expect("parked row")
        .client_item
        .seeding = Some(DownloadSeedingSnapshot {
        can_remove: Some(true),
        can_move_files: Some(true),
        seed_ratio: Some(2.75),
        seed_time_seconds: Some(90_000),
        ..DownloadSeedingSnapshot::default()
    });
    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::ImportedSeeding,
    )
    .await;

    let events = seeding_history_events(&app).await;
    assert_eq!(events.len(), 2, "the park is closed by exactly one release");
    let scryer_domain::DomainEventPayload::SeedingCompleted(data) = &events[1].payload else {
        panic!(
            "expected a seeding_completed event, got {:?}",
            events[1].payload
        );
    };
    assert_eq!(data.action, "removed");
    assert_eq!(data.reason, "client_reports_seeding_obligation_met");
    assert_eq!(data.seed_ratio, Some(2.75));
    assert_eq!(data.seed_time_seconds, Some(90_000));
    assert_eq!(data.download_client_item_id, "torrent-history-2");
    assert!(tracker.find(&id).is_none());
}

/// A `StopSeeding` profile reports what actually happened to the entry, not the
/// profile's intent.
#[tokio::test]
async fn a_paused_release_is_recorded_as_paused() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (mut app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "History Pause").await;
    app.services.workflow.download_submissions = goals_repo(
        "torrent-history-3",
        PersistedSeedGoals {
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
            ..persisted_goals(false)
        },
    );

    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-history-3",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked.clone());

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(4.0),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );
    tracker
        .find_mut(&id)
        .expect("parked row")
        .client_item
        .seeding = tracked.client_item.seeding.clone();

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::ImportedSeeding,
    )
    .await;

    let events = seeding_history_events(&app).await;
    assert_eq!(events.len(), 2);
    let scryer_domain::DomainEventPayload::SeedingCompleted(data) = &events[1].payload else {
        panic!(
            "expected a seeding_completed event, got {:?}",
            events[1].payload
        );
    };
    assert_eq!(data.action, "paused");
    assert_eq!(data.reason, "profile_goal_met");
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

/// A torrent the gate never held has no retention window, so it records no
/// seeding history at all.
#[tokio::test]
async fn a_torrent_that_was_never_held_records_no_seeding_history() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Never Held").await;

    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-history-4",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    assert!(tracker.find(&id).is_none());
    assert!(seeding_history_events(&app).await.is_empty());
}

/// Usenet never reaches the gate, so it never produces seeding history.
#[tokio::test]
async fn usenet_imports_record_no_seeding_history() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Usenet History").await;

    let tracked = tracked_for(
        &config.id,
        "nzbget",
        "nzb-history-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    assert!(seeding_history_events(&app).await.is_empty());
}

// ── post-import handoff ───────────────────────────────────────────────────

/// The whole point of the feature: an imported torrent under a handoff profile
/// settles immediately, with nothing removed and nothing paused, and stops
/// being tracked.
#[tokio::test]
async fn a_handoff_profile_settles_an_imported_torrent_without_touching_the_client() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Hand Off").await;
    let mut app = app;
    app.services.workflow.download_submissions =
        goals_repo("torrent-handoff-1", handed_off_goals());

    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "torrent-handoff-1",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;

    // The entry stays in the client, so the row stays in the cache — inert,
    // purely so the operator removing the torrent later still ends its binding.
    assert!(
        tracker
            .find(&id)
            .is_some_and(|tracked| tracked.retained_in_client_after_cleanup),
        "a handed-off torrent is retained only to notice the entry going away"
    );
    assert!(
        download_client.deleted_requests.lock().await.is_empty(),
        "a handoff never removes the client entry"
    );
    assert!(
        download_client.paused_requests.lock().await.is_empty(),
        "a handoff never touches the torrent at all"
    );

    let events = seeding_history_events(&app).await;
    assert_eq!(events.len(), 1, "one handoff, one event");
    let scryer_domain::DomainEventPayload::SeedingCompleted(data) = &events[0].payload else {
        panic!(
            "expected a seeding_completed event, got {:?}",
            events[0].payload
        );
    };
    assert_eq!(data.action, "handed_off");
    assert_eq!(data.reason, "post_import_handoff");
    assert_eq!(data.download_client_item_id, "torrent-handoff-1");
    assert_eq!(events[0].title_id.as_deref(), Some(title.id.as_str()));
}

/// A handed-off entry stays in the client, so the poller re-creates and
/// re-offers its row on every tick. The one-shot history must not become a
/// per-tick history.
#[tokio::test]
async fn a_re_offered_handed_off_row_settles_again_without_recording_another_event() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (mut app, tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Hand Off Again",
        "torrent-handoff-2",
        Some(handed_off_goals()),
    )
    .await;
    let _ = &mut app;
    let id = tracked.id.clone();
    let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
    tracker.insert_for_tests(tracked.clone());

    crate::app_usecase_integration::finalize_tracked_terminal_state(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
    )
    .await;
    assert_eq!(seeding_history_events(&app).await.len(), 1);

    // The next poll rebuilds the row from the client listing and the reconcile
    // tick re-offers it.
    tracker.insert_for_tests(tracked);
    crate::app_usecase_integration::finalize_tracked_terminal_state_with(
        &app,
        &mut tracker,
        &id,
        TrackedDownloadState::Imported,
        crate::app_usecase_integration::TerminalSettleTrigger::Reconcile,
        None,
    )
    .await;

    assert!(
        tracker
            .find(&id)
            .is_some_and(|tracked| tracked.retained_in_client_after_cleanup)
    );
    assert!(download_client.deleted_requests.lock().await.is_empty());
    assert_eq!(
        seeding_history_events(&app).await.len(),
        1,
        "re-offering a settled handed-off row must not record the handoff again"
    );
}

/// The handoff outcome overrides the removal rails, not the import mode: a
/// torrent that may still be seeding is still imported by hardlink-or-copy.
#[tokio::test]
async fn a_configured_move_is_still_downgraded_for_a_handed_off_torrent() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    let title = movie_title(&app, &user, "Hand Off Move").await;
    let mut app = app;
    app.services.workflow.download_submissions =
        goals_repo("torrent-handoff-3", handed_off_goals());
    app.update_media_settings(
        &user,
        MediaFacet::Movie,
        UpdateMediaSettings {
            import_mode: Some(ImportMode::Move),
            ..empty_update_media_settings()
        },
    )
    .await
    .expect("configure move import mode");

    let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
        &app,
        Some(&title.library_id),
        &title.facet,
        Some(&completed_for(
            &config.id,
            "qbittorrent",
            "torrent-handoff-3",
        )),
    )
    .await
    .expect("resolve seeding-safe import mode");

    assert_eq!(effective, ImportMode::HardlinkOrCopy);
}

/// The fail-closed rail stays: handoff is opt-in per profile, so a download
/// with no profile (and one under a parking profile) still parks.
#[tokio::test]
async fn a_download_without_a_handoff_profile_still_parks() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, tracked) = torrent_cleanup_fixture(
        download_client.clone(),
        "Still Parks",
        "torrent-handoff-4",
        Some(persisted_goals(false)),
    )
    .await;

    let cleanup = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Imported,
        None,
    )
    .await;

    assert_eq!(cleanup, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn delete_title_settles_the_pending_cleanup_of_its_seeding_download() {
    let client = Arc::new(StubDownloadClient::default());
    let (base_app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let registry = Arc::new(super::RecordingDownloadRegistry::default());
    let (tracked_tx, mut tracked_rx) = tokio::sync::mpsc::channel(4);
    let app = base_app.with_test_overrides(|services| {
        services
            .with_download_registry(registry.clone())
            .with_tracked_download_handle(crate::tracked_downloads::TrackedDownloadHandle::new(
                tracked_tx,
            ))
    });
    let config = create_enabled_download_client_config(&app, &user, "Primary", "qbittorrent").await;
    let title = movie_title(&app, &user, "Synthetic Seeding Movie").await;
    let tracked = tracked_for(
        &config.id,
        "qbittorrent",
        "89abcdef0123456789abcdef0123456789abcdef",
        &title,
        TrackedDownloadState::ImportedSeeding,
        false,
    );
    let download_id = tracked.download_id;
    let submission = DownloadSubmission {
        download_id,
        title_id: title.id.clone(),
        purpose: crate::DownloadSubmissionPurpose::Standard,
        facet: "movie".to_string(),
        download_client_id: Some(config.id.clone()),
        download_client_type: "qbittorrent".to_string(),
        download_client_item_id: tracked.client_item.download_client_item_id.clone(),
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind: None,
        source_title: Some("Synthetic.Seeding.Movie.2031.1080p".to_string()),
        info_hash: None,
        release_size_bytes: None,
        request_signature: None,
        release_listing_json: None,
        scope: SubmissionScope::Title,
        profile_slot: scryer_domain::ProfileSlot::main(),
    };
    let locator = ClientJobLocator::from_submission(&submission);
    repository
        .record_submission(submission)
        .await
        .expect("record seeding submission");
    repository
        .update_tracked_state(&locator, "imported_seeding")
        .await
        .expect("record seeding state");
    registry.bind(locator, download_id).await;
    repository.pending_cleanup.lock().await.insert(download_id);

    let tracked_responder = tokio::spawn(async move {
        match tracked_rx.recv().await.expect("forget-for-title command") {
            crate::tracked_downloads::TrackedDownloadCommand::ForgetMany { .. } => {}
            _ => panic!("unexpected tracked-download command"),
        }
    });
    set_test_app_permissions(&app, &user.id, user.authorization.app)
        .await
        .expect("persist fixture administrator permissions");
    app.delete_title(&user, &title.id, false, None)
        .await
        .expect("delete title");
    crate::test_wait::within_deadline("the forget-for-title command", tracked_responder)
        .await
        .expect("responder task");

    assert!(registry.is_ended(&download_id).await);
    assert!(
        repository.reassigned.lock().await.is_empty(),
        "a deleted title's downloads are forgotten, never handed to another title"
    );
    let finished = repository.finished_cleanup.lock().await.clone();
    assert_eq!(
        finished,
        vec![(download_id, "cleanup_abandoned".to_string(), true)],
        "the pending cleanup row is settled, not left to fail its identity checks"
    );

    // The next cleanup tick finds the row settled, as the store reports a
    // completed row, and replays the outcome without reaching the client.
    repository.pending_cleanup.lock().await.remove(&download_id);
    repository
        .settled_cleanup
        .lock()
        .await
        .insert(download_id, finished[0].1.clone());
    let result = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        tracked.state,
        None,
    )
    .await;
    assert_eq!(
        result.outcome,
        TerminalDownloadCleanupOutcome::NotConfigured
    );
    assert!(crate::import::import::terminal_download_cleanup_is_complete(result.outcome));
    assert!(client.deleted_requests.lock().await.is_empty());
}

async fn sab_cleanup_fixture() -> (
    AppUseCase,
    User,
    Arc<StubDownloadClient>,
    TrackedDownload,
    tempfile::TempDir,
    std::path::PathBuf,
) {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, _) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "SAB", "sabnzbd").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Fixture:Show.S01E01.1080p-GRP").await;
    let mut tracked = tracked_for(
        &config.id,
        "sabnzbd",
        "SABnzbd_nzo_fixture",
        &title,
        TrackedDownloadState::Imported,
        true,
    );
    tracked.client_item.download_id = Some("SABnzbd_nzo_fixture".into());
    tracked.client_item.title_name = "Fixture_Show.S01E01.1080p-GRP".into();
    app.services
        .workflow
        .download_registry
        .resolve_observation(&ObservedClientJob {
            locator: ClientJobLocator::new(Some(&config.id), "sabnzbd", "SABnzbd_nzo_fixture"),
            wire_token: Some(tracked.download_id.to_wire()),
            observed_name: Some(title.name.clone()),
            observed_at: Utc::now(),
        })
        .await
        .unwrap();
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let source_title = tracked.source_title.clone();
    tracked.source_title = Some(tracked.client_item.title_name.clone());
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    tracked.source_title = source_title;
    (app, user, client, tracked, root, payload)
}

#[tokio::test]
async fn sab_cleanup_sanitized_name_keeps_canonical_ownership() {
    let (app, _user, client, tracked, _root, payload) = sab_cleanup_fixture().await;
    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.2.outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
async fn sab_cleanup_renamed_directory_summary_removes_only_empty_folder() {
    for keep_file in [false, true] {
        let (mut app, _user, client, tracked, root, payload) = sab_cleanup_fixture().await;
        let renamed = root.path().join("renamed-job.1");
        std::fs::rename(&payload, &renamed).unwrap();
        if !keep_file {
            std::fs::rename(renamed.join("movie.mkv"), root.path().join("imported.mkv")).unwrap();
        }
        client.completed_downloads.lock().await[0].dest_dir = renamed.display().to_string();
        record_file_import_ownership(&mut app, &tracked, &renamed).await;
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(result.2.outcome, TerminalDownloadCleanupOutcome::Removed);
        assert_eq!(renamed.exists(), keep_file);
        assert_eq!(
            result.2.payload,
            Some(if keep_file {
                crate::import::import::HostPayloadDisposition::PartiallyRetained
            } else {
                crate::import::import::HostPayloadDisposition::Removed
            })
        );
        let deleted = client.deleted_requests.lock().await;
        assert_eq!(deleted.len(), 1);
        assert!(deleted[0].4, "SAB follows the remove-files preference");
    }
}

#[tokio::test]
async fn sab_cleanup_storage_leaf_prunes_empty_job_parent_and_preserves_siblings() {
    for keep_sibling in [false, true] {
        let (app, _user, client, tracked, root, payload) = sab_cleanup_fixture().await;
        let source = payload.join("movie.mkv");
        std::fs::rename(&source, root.path().join("imported.mkv")).unwrap();
        if keep_sibling {
            std::fs::write(payload.join("keep.txt"), b"unrelated").unwrap();
        }
        client.completed_downloads.lock().await[0].dest_dir = source.display().to_string();
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(result.2.outcome, TerminalDownloadCleanupOutcome::Removed);
        assert_eq!(payload.exists(), keep_sibling);
        assert!(root.path().join("imported.mkv").exists());
        assert!(client.deleted_requests.lock().await[0].4);
    }
}

#[tokio::test]
async fn sab_cleanup_existing_import_evidence_prunes_nested_empty_folders() {
    for scenario in [
        "imported",
        "moved",
        "size-changed",
        "library-copy-unavailable",
        "unrelated",
    ] {
        let (mut app, _user, client, tracked, root, payload) = sab_cleanup_fixture().await;
        let renamed = root.path().join("renamed-job.1");
        std::fs::rename(&payload, &renamed).unwrap();
        std::fs::create_dir(renamed.join("nested")).unwrap();
        let source = renamed.join("nested/episode.mkv");
        std::fs::rename(renamed.join("movie.mkv"), &source).unwrap();
        let destination = root.path().join("imported.mkv");
        std::fs::copy(&source, &destination).unwrap();
        if scenario == "moved" {
            std::fs::remove_file(&source).unwrap();
        }
        if scenario == "size-changed" {
            std::fs::write(&source, b"changed-size").unwrap();
        }
        if scenario == "library-copy-unavailable" {
            std::fs::remove_file(&destination).unwrap();
        }
        if scenario == "unrelated" {
            std::fs::write(renamed.join("keep.txt"), b"unrelated").unwrap();
        }
        client.completed_downloads.lock().await[0].dest_dir = renamed.display().to_string();
        record_sized_file_import_ownership(&mut app, &tracked, &source, Some(5)).await;
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            result.2.outcome,
            TerminalDownloadCleanupOutcome::Removed,
            "{scenario}"
        );
        let retained = !matches!(scenario, "imported" | "moved" | "library-copy-unavailable");
        assert_eq!(renamed.exists(), retained, "{scenario}");
        assert_eq!(source.exists(), scenario == "size-changed", "{scenario}");
        if scenario == "library-copy-unavailable" {
            assert!(!destination.exists());
        } else {
            assert_eq!(std::fs::read(&destination).unwrap(), b"media", "{scenario}");
        }
        assert!(client.deleted_requests.lock().await[0].4, "{scenario}");
    }
}

async fn nzbget_cleanup_fixture(
    state: TrackedDownloadState,
) -> (
    AppUseCase,
    User,
    Arc<StubDownloadClient>,
    Arc<TrackingDownloadSubmissionRepo>,
    TrackedDownload,
    tempfile::TempDir,
    std::path::PathBuf,
) {
    let client = Arc::new(StubDownloadClient::default());
    let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
    let config = create_enabled_download_client_config(&app, &user, "NZBGet", "nzbget").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Cleanup.Fixture.1080p-GRP").await;
    let mut tracked = tracked_for(&config.id, "nzbget", "42", &title, state, true);
    tracked.client_item.download_id = Some(tracked.download_id.to_wire());
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let (root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
    // Failed history metadata is available only to cleanup, never to imports.
    let download = client.completed_downloads.lock().await.pop().unwrap();
    client.cleanup_payloads.lock().await.insert(
        "42".into(),
        crate::DownloadCleanupPayload {
            download,
            native_delete_paths: Vec::new(),
        },
    );
    (app, user, client, repository, tracked, root, payload)
}

#[tokio::test]
async fn nzbget_script_failure_defers_history_until_verified_payload_cleanup() {
    let (app, _user, client, repository, tracked, _root, payload) =
        nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
    let outcome = crate::acquisition_workflow::process_download_failure(
        &app,
        crate::acquisition_workflow::DownloadFailureContext {
            failure_code: None,
            wanted_item: None,
            title_id: tracked.title_id.clone(),
            client_id: tracked.client_id.clone(),
            client_type: "nzbget".into(),
            client_name: Some("NZBGet".into()),
            client_item_id: "42".into(),
            release_title: tracked.source_title.clone().unwrap(),
            reason: "post-processing script failed".into(),
            blocklist_reason: None,
            skip_reacquire: true,
        },
    )
    .await;
    assert_eq!(
        outcome,
        crate::acquisition_workflow::FailureHandlingOutcome::RecordedNoReacquire
    );
    assert!(client.deleted_requests.lock().await.is_empty());
    assert!(payload.join("movie.mkv").exists());
    let locator = ClientJobLocator::new(Some(&tracked.client_id), "nzbget", "42");
    assert_eq!(
        repository.tracked_states.lock().await[&download_source_identity_key(&locator)],
        "failed"
    );
    client
        .delete_requires_absent_paths
        .lock()
        .await
        .push(payload.clone());
    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.2.outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
    assert!(!client.deleted_requests.lock().await[0].4);
    assert!(client.completed_downloads.lock().await.is_empty());
}

#[tokio::test]
async fn nzbget_failed_cleanup_disabled_preserves_payload_and_history() {
    let (app, user, client, _repository, tracked, _root, payload) =
        nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
    set_download_client_cleanup_routing(&app, &user, "movie", &tracked.client_id, true, false)
        .await;
    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_ne!(result.2.outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn nzbget_native_history_deletion_cannot_bypass_retained_files() {
    for scenario in [
        "unknown-sibling",
        "different-dest-dir",
        "uncertain-ownership",
        "missing-native-path",
    ] {
        let (app, _user, client, repository, tracked, root, payload) =
            nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
        let retained = match scenario {
            "different-dest-dir" => {
                let path = root.path().join("intermediate");
                std::fs::create_dir(&path).unwrap();
                std::fs::write(path.join("keep.unknown"), b"keep").unwrap();
                path
            }
            "uncertain-ownership" => {
                let path = root.path().join("shared");
                std::fs::rename(&payload, &path).unwrap();
                client
                    .cleanup_payloads
                    .lock()
                    .await
                    .get_mut("42")
                    .unwrap()
                    .download
                    .dest_dir = path.display().to_string();
                path
            }
            _ => {
                std::fs::write(payload.join("keep.unknown"), b"keep").unwrap();
                payload.clone()
            }
        };
        client
            .cleanup_payloads
            .lock()
            .await
            .get_mut("42")
            .unwrap()
            .native_delete_paths = vec![if scenario == "missing-native-path" {
            String::new()
        } else {
            retained.display().to_string()
        }];
        let mut record = cleanup_record_for(&tracked);
        // Exercise the existing host retry budget as well as partial cleanup.
        for attempt in 1..=4 {
            record.attempts = attempt;
            let result =
                crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
                    .await
                    .unwrap();
            assert_eq!(
                result.2.outcome,
                TerminalDownloadCleanupOutcome::RetryableFailure,
                "{scenario}"
            );
            record.payload_checkpoint = repository
                .cleanup_checkpoints
                .lock()
                .await
                .get(&tracked.download_id)
                .cloned();
        }
        assert!(retained.exists(), "{scenario}");
        let name = if scenario == "uncertain-ownership" {
            "movie.mkv"
        } else {
            "keep.unknown"
        };
        assert!(retained.join(name).exists(), "{scenario}");
        assert!(
            client.deleted_requests.lock().await.is_empty(),
            "{scenario}"
        );
        if scenario == "different-dest-dir" {
            assert!(!payload.exists());
        }
    }
}

#[tokio::test]
async fn nzbget_failed_cleanup_preserves_library_and_recycle_paths_after_retry_budget() {
    for protection in ["library", "recycle"] {
        let (mut app, _user, client, repository, tracked, _root, payload) =
            nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
        if protection == "library" {
            let mut library = mock_default_library(MediaFacet::Movie);
            library.roots[0].path = payload.display().to_string();
            app.services.catalog.libraries =
                Arc::new(MockLibraryRepo::with_libraries(vec![library]));
        } else {
            let settings = Arc::new(StoredSettingsRepo::default());
            settings
                .set_value(
                    crate::settings::keys::SETTINGS_SCOPE_MEDIA,
                    crate::settings::keys::RECYCLE_BIN_PATH_KEY,
                    &payload.display().to_string(),
                )
                .await;
            app.services.config.settings = settings;
        }
        client
            .cleanup_payloads
            .lock()
            .await
            .get_mut("42")
            .unwrap()
            .native_delete_paths = vec![payload.display().to_string()];
        let mut record = cleanup_record_for(&tracked);
        for attempt in 1..=4 {
            record.attempts = attempt;
            let result =
                crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
                    .await
                    .unwrap();
            assert_eq!(
                result.2.outcome,
                TerminalDownloadCleanupOutcome::RetryableFailure,
                "{protection}"
            );
            record.payload_checkpoint = repository
                .cleanup_checkpoints
                .lock()
                .await
                .get(&tracked.download_id)
                .cloned();
        }
        assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
        assert!(client.deleted_requests.lock().await.is_empty());
    }
}

#[cfg(unix)]
#[tokio::test]
async fn nzbget_failed_cleanup_preserves_symlink_targets() {
    let (app, _user, client, _repository, tracked, root, payload) =
        nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
    let retained = root.path().join("outside-job");
    std::fs::rename(&payload, &retained).unwrap();
    std::os::unix::fs::symlink(&retained, &payload).unwrap();
    client
        .cleanup_payloads
        .lock()
        .await
        .get_mut("42")
        .unwrap()
        .native_delete_paths = vec![payload.display().to_string()];
    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(
        result.2.outcome,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert_eq!(std::fs::read(retained.join("movie.mkv")).unwrap(), b"media");
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn nzbget_cleanup_rejects_rebound_history_before_touching_payload() {
    let (app, _user, client, repository, tracked, _root, payload) =
        nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
    client
        .cleanup_payloads
        .lock()
        .await
        .get_mut("42")
        .unwrap()
        .download
        .download_id = Some(scryer_domain::download_identity::DownloadId::new().to_wire());
    let mut record = cleanup_record_for(&tracked);
    for attempt in 1..=4 {
        record.attempts = attempt;
        let result =
            crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
                .await
                .unwrap();
        assert_eq!(
            result.2.outcome,
            TerminalDownloadCleanupOutcome::RetryableFailure
        );
        record.payload_checkpoint = repository
            .cleanup_checkpoints
            .lock()
            .await
            .get(&tracked.download_id)
            .cloned();
    }
    assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn nzbget_native_history_retry_preserves_replacement_after_payload_checkpoint() {
    let (app, _user, client, repository, tracked, _root, payload) =
        nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
    client
        .cleanup_payloads
        .lock()
        .await
        .get_mut("42")
        .unwrap()
        .native_delete_paths = vec![payload.display().to_string()];
    client.set_delete_error(Some("synthetic RPC failure")).await;
    let mut record = cleanup_record_for(&tracked);
    let first = crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
        .await
        .unwrap();
    assert_eq!(
        first.2.outcome,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert!(!payload.exists());
    let checkpoint = repository.cleanup_checkpoints.lock().await[&tracked.download_id].clone();
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&checkpoint).unwrap()["payload_removed"],
        true
    );
    std::fs::create_dir(&payload).unwrap();
    std::fs::write(payload.join("movie.mkv"), b"replacement").unwrap();
    record.payload_checkpoint = Some(checkpoint.clone());
    record.attempts = 2;
    client.set_delete_error(None).await;
    let retry = crate::import::import::run_claimed_download_cleanup(&app, record, None)
        .await
        .unwrap();
    assert_eq!(
        retry.2.outcome,
        TerminalDownloadCleanupOutcome::RetryableFailure
    );
    assert_eq!(
        std::fs::read(payload.join("movie.mkv")).unwrap(),
        b"replacement"
    );
    assert!(client.deleted_requests.lock().await.is_empty());
    assert_eq!(
        repository.cleanup_checkpoints.lock().await[&tracked.download_id],
        checkpoint
    );
}

#[tokio::test]
async fn nzbget_native_history_removal_follows_successful_payload_cleanup() {
    let (app, _user, client, _repository, tracked, _root, payload) =
        nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
    client
        .cleanup_payloads
        .lock()
        .await
        .get_mut("42")
        .unwrap()
        .native_delete_paths = vec![payload.display().to_string()];
    client
        .delete_requires_absent_paths
        .lock()
        .await
        .push(payload.clone());
    let result = crate::import::import::run_claimed_download_cleanup(
        &app,
        cleanup_record_for(&tracked),
        None,
    )
    .await
    .unwrap();
    assert_eq!(result.2.outcome, TerminalDownloadCleanupOutcome::Removed);
    assert!(!payload.exists());
    assert_eq!(client.deleted_requests.lock().await.len(), 1);
    // Payload removal and the native-deletion check share one history read.
    assert_eq!(*client.cleanup_payload_lookups.lock().await, 1);
}

#[tokio::test]
async fn nzbget_imported_sources_prune_only_their_empty_ancestors() {
    for scenario in ["copied", "moved", "unrelated-sibling", "size-changed"] {
        let (mut app, _user, client, _repository, tracked, root, payload) =
            nzbget_cleanup_fixture(TrackedDownloadState::Imported).await;
        let renamed = root.path().join("renamed-job");
        std::fs::rename(&payload, &renamed).unwrap();
        std::fs::create_dir_all(renamed.join("nested/deeper")).unwrap();
        let source = renamed.join("nested/deeper/episode.mkv");
        std::fs::rename(renamed.join("movie.mkv"), &source).unwrap();
        let destination = root.path().join("imported.mkv");
        std::fs::copy(&source, &destination).unwrap();
        if scenario == "moved" {
            std::fs::remove_file(&source).unwrap();
        }
        if scenario == "size-changed" {
            std::fs::write(&source, b"replacement").unwrap();
        }
        if scenario == "unrelated-sibling" {
            std::fs::write(renamed.join("keep.txt"), b"keep").unwrap();
        }
        client
            .cleanup_payloads
            .lock()
            .await
            .get_mut("42")
            .unwrap()
            .download
            .dest_dir = renamed.display().to_string();
        record_sized_file_import_ownership(&mut app, &tracked, &source, Some(5)).await;
        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .unwrap();
        assert_eq!(
            result.2.outcome,
            TerminalDownloadCleanupOutcome::Removed,
            "{scenario}"
        );
        assert_eq!(
            renamed.exists(),
            matches!(scenario, "size-changed" | "unrelated-sibling"),
            "{scenario}"
        );
        assert_eq!(
            renamed.join("nested").exists(),
            scenario == "size-changed",
            "{scenario}"
        );
        if scenario == "unrelated-sibling" {
            assert_eq!(std::fs::read(renamed.join("keep.txt")).unwrap(), b"keep");
        }
        if scenario == "size-changed" {
            assert_eq!(std::fs::read(&source).unwrap(), b"replacement");
        }
        assert_eq!(std::fs::read(destination).unwrap(), b"media");
        assert!(!client.deleted_requests.lock().await[0].4);
    }
}

/// NZBGet warnings keep the operator's 24 h timeout like every other usenet
/// client. Until the day is up the warning is recoverable: no import, no
/// failure, no client removal, payload untouched. Once it elapses the download
/// fails through the ordinary failed-download path; payload safety from there
/// is the cleanup revalidation's job, not the timeout's.
#[tokio::test]
async fn nzbget_recoverable_warnings_fail_only_after_the_warning_timeout() {
    for reason in [
        "unpack failed: disk space",
        "move failed: FAILURE",
        "deleted: GOOD",
        "NZBGet retained history: WARNING/SKIPPED",
    ] {
        let (app, _user, client, repository, mut tracked, _root, payload) =
            nzbget_cleanup_fixture(TrackedDownloadState::Downloading).await;
        tracked.import_attempted = false;
        tracked.client_item.is_scryer_origin = true;
        tracked.client_item.state = DownloadQueueState::Warning;
        tracked.client_item.attention_reason = Some(reason.into());
        *client.history_items.lock().await = vec![tracked.client_item.clone()];
        let now = Utc::now();
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        tracker.insert_for_tests(tracked.clone());
        let timeout = crate::app_usecase_integration::warning_timeout_applies(&app, &tracked);
        assert!(timeout, "{reason}: usenet warnings keep the timeout");

        for hours in [0, 23] {
            assert!(
                !tracker.fail_persistent_warning_for_download(
                    tracked.download_id,
                    now + chrono::Duration::hours(hours),
                    timeout
                ),
                "{reason}: no failure before the timeout"
            );
            tracked = tracker
                .get_by_download_id(tracked.download_id)
                .unwrap()
                .clone();
            crate::import::failed_download::check(&mut tracked);
            crate::completed_download_handler::check(&app, &mut tracked).await;
            assert_eq!(tracked.state, TrackedDownloadState::Downloading, "{reason}");
            assert!(!tracked.waiting_for_completed_history, "{reason}");
        }
        assert!(repository.pending_cleanup.lock().await.is_empty());
        assert!(client.deleted_requests.lock().await.is_empty());
        assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");

        assert!(
            tracker.fail_persistent_warning_for_download(
                tracked.download_id,
                now + crate::tracked_downloads::TrackedDownloadService::WARNING_FAILURE_TIMEOUT,
                timeout
            ),
            "{reason}: the warning fails once the timeout elapses"
        );
        let failed = tracker.get_by_download_id(tracked.download_id).unwrap();
        assert_eq!(
            failed.state,
            TrackedDownloadState::FailedPending,
            "{reason}"
        );
        assert!(
            failed
                .status_messages
                .iter()
                .any(|message| message.text.contains(reason)),
            "{reason}: timeout message carries the attention reason"
        );
        // Promotion alone touches nothing on the client or disk.
        assert!(client.deleted_requests.lock().await.is_empty());
        assert_eq!(std::fs::read(payload.join("movie.mkv")).unwrap(), b"media");
    }
}

#[tokio::test]
async fn nzbget_retained_state_blocks_stale_cleanup_and_checkpoint_recovery() {
    let budget = crate::import::import::HOST_PAYLOAD_CLEANUP_ATTEMPTS_BEFORE_ENTRY_REMOVAL;
    for checkpoint in ["none", "incomplete", "removed"] {
        let (app, _user, client, repository, tracked, _root, payload) =
            nzbget_cleanup_fixture(TrackedDownloadState::Failed).await;
        let completed = client.cleanup_payloads.lock().await["42"].download.clone();
        *client.cleanup_payload_error.lock().await = Some(
            "NZBGet history is retained; cleanup is not authorized by its current state".into(),
        );
        // Attempts and host-payload failures at, around and well past the
        // give-up budget must all retain: the retained state never falls
        // through to entry removal.
        for (attempts, failures) in [
            (1, 0),
            (10, 1),
            (budget, budget - 1),
            (budget + 1, budget),
            (budget + 7, budget + 7),
        ] {
            let mut record = cleanup_record_for(&tracked);
            record.attempts = attempts;
            let mut saved = serde_json::json!({});
            if checkpoint != "none" {
                saved["completed"] = serde_json::json!(completed);
                saved["payload_removed"] = serde_json::json!(checkpoint == "removed");
            }
            if failures > 0 {
                saved["host_payload_failures"] = serde_json::json!(failures);
            }
            if saved.as_object().is_some_and(|saved| !saved.is_empty()) {
                record.payload_checkpoint = Some(saved.to_string());
            }
            repository.cleanup_checkpoints.lock().await.clear();
            *client.cleanup_payload_lookups.lock().await = 0;
            let result =
                crate::import::import::run_claimed_download_cleanup(&app, record.clone(), None)
                    .await
                    .unwrap();
            let label = format!("{checkpoint} attempts={attempts} failures={failures}");
            assert_eq!(
                result.2.outcome,
                TerminalDownloadCleanupOutcome::RetryableFailure,
                "{label}"
            );
            assert!(client.deleted_requests.lock().await.is_empty(), "{label}");
            assert_eq!(
                *client.cleanup_payload_lookups.lock().await,
                1,
                "one history read per attempt: {label}"
            );
            assert_eq!(
                std::fs::read(payload.join("movie.mkv")).unwrap(),
                b"media",
                "{label}"
            );
            // A retained state does not spend the host-payload give-up budget.
            assert!(
                repository
                    .cleanup_checkpoints
                    .lock()
                    .await
                    .values()
                    .all(|saved| !saved.contains("host_payload_failures")),
                "{label}"
            );
        }
    }
}

// ── clients carrying both usenet and torrent jobs ─────────────────────────

const MIXED_CLIENT_TYPE: &str = "mixed-fixture";

/// A plugin provider for one client type that declares both NZB and torrent
/// inputs, the way a debrid-style service that takes either would.
struct MixedProtocolPluginProvider;

impl DownloadClientPluginProvider for MixedProtocolPluginProvider {
    fn client_for_config(
        &self,
        _: &scryer_domain::DownloadClientConfig,
    ) -> Option<Arc<dyn DownloadClient>> {
        Some(Arc::new(StubDownloadClient {
            native_data_removal: true,
            ..Default::default()
        }))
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

fn bootstrap_with_mixed_client(
    download_client: Arc<StubDownloadClient>,
) -> (AppUseCase, User, Arc<TrackingDownloadSubmissionRepo>) {
    let download_submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (mut app, user) = bootstrap_with_cleanup_tracking(
        download_client,
        download_submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
    );
    app.services.integrations.download_client_plugin_provider = crate::RuntimeFeature::enabled(
        Arc::new(MixedProtocolPluginProvider) as Arc<dyn DownloadClientPluginProvider>,
    );
    (app, user, download_submissions)
}

/// The grab record a job of each kind leaves behind. `Unknown` records no
/// input kind, as a row written before the kind was recorded would.
fn mixed_job_source_kind(
    job: crate::tracked_downloads::DownloadJobProtocol,
) -> Option<crate::DownloadSourceKind> {
    use crate::tracked_downloads::DownloadJobProtocol;
    match job {
        DownloadJobProtocol::Usenet => Some(crate::DownloadSourceKind::NzbUrl),
        DownloadJobProtocol::Torrent => Some(crate::DownloadSourceKind::TorrentFile),
        DownloadJobProtocol::Unknown => None,
    }
}

async fn record_mixed_job(
    app: &AppUseCase,
    tracked: &TrackedDownload,
    job: crate::tracked_downloads::DownloadJobProtocol,
) {
    app.services
        .workflow
        .download_submissions
        .record_submission(DownloadSubmission {
            download_id: tracked.download_id,
            title_id: tracked.title_id.clone().unwrap_or_default(),
            purpose: DownloadSubmissionPurpose::Standard,
            facet: tracked.facet.to_stored().unwrap_or_default(),
            download_client_id: Some(tracked.client_id.clone()),
            download_client_type: tracked.client_type.clone(),
            download_client_item_id: tracked.client_item.download_client_item_id.clone(),
            source_title: tracked.source_title.clone(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: mixed_job_source_kind(job),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Orphan,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .unwrap();
}

const MIXED_JOBS: [crate::tracked_downloads::DownloadJobProtocol; 3] = [
    crate::tracked_downloads::DownloadJobProtocol::Usenet,
    crate::tracked_downloads::DownloadJobProtocol::Torrent,
    crate::tracked_downloads::DownloadJobProtocol::Unknown,
];

#[tokio::test]
async fn only_a_recorded_usenet_job_on_a_mixed_client_escapes_the_torrent_protections() {
    use crate::seeding_gate::{DownloadJobProtocol, download_job_is_torrent};
    let (app, _, _) = bootstrap_with_mixed_client(Arc::new(StubDownloadClient::default()));

    assert!(!download_job_is_torrent(
        &app,
        MIXED_CLIENT_TYPE,
        DownloadJobProtocol::Usenet
    ));
    assert!(download_job_is_torrent(
        &app,
        MIXED_CLIENT_TYPE,
        DownloadJobProtocol::Torrent
    ));
    assert!(download_job_is_torrent(
        &app,
        MIXED_CLIENT_TYPE,
        DownloadJobProtocol::Unknown
    ));
    assert!(crate::seeding_gate::client_type_is_torrent(
        &app,
        MIXED_CLIENT_TYPE
    ));

    // Single-protocol clients answer from the client whatever the job says.
    let (app, _, _) = bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
    for job in MIXED_JOBS {
        assert!(download_job_is_torrent(&app, "qbittorrent", job), "{job:?}");
        assert!(!download_job_is_torrent(&app, "nzbget", job), "{job:?}");
        // Missing plugin metadata is not evidence of a Usenet client.
        assert!(
            download_job_is_torrent(&app, "unknown-fixture-client", job),
            "{job:?}"
        );
    }
}

#[test]
fn a_grab_record_names_its_job_protocol_only_from_positive_evidence() {
    use crate::seeding_gate::DownloadJobProtocol;
    let submission = |source_kind, info_hash: Option<&str>| DownloadSubmission {
        profile_slot: scryer_domain::ProfileSlot::main(),
        download_id: scryer_domain::download_identity::DownloadId::new(),
        title_id: "title-fixture".into(),
        purpose: DownloadSubmissionPurpose::Standard,
        facet: "movie".into(),
        download_client_id: Some("client-fixture".into()),
        download_client_type: MIXED_CLIENT_TYPE.into(),
        download_client_item_id: "item-fixture".into(),
        source_title: None,
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind,
        info_hash: info_hash.map(str::to_owned),
        release_size_bytes: None,
        request_signature: None,
        scope: SubmissionScope::Orphan,
        release_listing_json: None,
    };
    for (kind, hash, expected) in [
        (
            Some(crate::DownloadSourceKind::NzbFile),
            None,
            DownloadJobProtocol::Usenet,
        ),
        (
            Some(crate::DownloadSourceKind::NzbUrl),
            None,
            DownloadJobProtocol::Usenet,
        ),
        (
            Some(crate::DownloadSourceKind::TorrentFile),
            None,
            DownloadJobProtocol::Torrent,
        ),
        (
            Some(crate::DownloadSourceKind::MagnetUri),
            None,
            DownloadJobProtocol::Torrent,
        ),
        (
            Some(crate::DownloadSourceKind::HttpResource),
            None,
            DownloadJobProtocol::Unknown,
        ),
        (None, None, DownloadJobProtocol::Unknown),
        // A row that records an info hash is a torrent whatever its input says.
        (
            Some(crate::DownloadSourceKind::NzbUrl),
            Some("0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c"),
            DownloadJobProtocol::Torrent,
        ),
        (
            Some(crate::DownloadSourceKind::NzbUrl),
            Some("  "),
            DownloadJobProtocol::Usenet,
        ),
    ] {
        assert_eq!(
            DownloadJobProtocol::from_submission(&submission(kind, hash)),
            expected,
            "{kind:?} {hash:?}"
        );
    }
}

#[tokio::test]
async fn a_configured_move_survives_only_for_a_recorded_usenet_job_on_a_mixed_client() {
    for job in MIXED_JOBS {
        let (app, user, _) = bootstrap_with_mixed_client(Arc::new(StubDownloadClient::default()));
        let config =
            create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
        let title = movie_title(&app, &user, "Mixed Move Fixture").await;
        app.update_media_settings(
            &user,
            MediaFacet::Movie,
            UpdateMediaSettings {
                import_mode: Some(ImportMode::Move),
                ..empty_update_media_settings()
            },
        )
        .await
        .expect("configure move import mode");
        let item_id = "mixed-move-1";
        let tracked = tracked_for(
            &config.id,
            MIXED_CLIENT_TYPE,
            item_id,
            &title,
            TrackedDownloadState::ImportPending,
            true,
        );
        record_mixed_job(&app, &tracked, job).await;

        let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
            &app,
            Some(&title.library_id),
            &title.facet,
            Some(&completed_for(&config.id, MIXED_CLIENT_TYPE, item_id)),
        )
        .await
        .expect("resolve seeding-safe import mode");

        let expected = if job == crate::seeding_gate::DownloadJobProtocol::Usenet {
            ImportMode::Move
        } else {
            ImportMode::HardlinkOrCopy
        };
        assert_eq!(effective, expected, "{job:?}");
    }
}

#[tokio::test]
async fn terminal_cleanup_on_a_mixed_client_holds_every_job_but_a_recorded_usenet_one() {
    for job in MIXED_JOBS {
        let download_client = Arc::new(StubDownloadClient::default());
        let (app, user, _) = bootstrap_with_mixed_client(download_client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Mixed Cleanup Fixture").await;
        let mut tracked = tracked_for(
            &config.id,
            MIXED_CLIENT_TYPE,
            "mixed-cleanup-1",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        tracked.job_protocol = job;
        record_mixed_job(&app, &tracked, job).await;

        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Imported,
            None,
        )
        .await;

        if job == crate::seeding_gate::DownloadJobProtocol::Usenet {
            assert_ne!(
                outcome,
                TerminalDownloadCleanupOutcome::HeldForSeeding,
                "{job:?}"
            );
            assert!(outcome.seeding.is_none(), "{job:?}");
            assert_eq!(
                download_client.deleted_requests.lock().await.len(),
                1,
                "{job:?}"
            );
        } else {
            assert_eq!(
                outcome,
                TerminalDownloadCleanupOutcome::HeldForSeeding,
                "{job:?}"
            );
            assert!(
                download_client.deleted_requests.lock().await.is_empty(),
                "{job:?}"
            );
        }
    }
}

#[tokio::test]
async fn a_mixed_client_job_retained_by_policy_stays_tracked_unless_recorded_as_usenet() {
    for job in MIXED_JOBS {
        let download_client = Arc::new(StubDownloadClient::default());
        let (app, user, _) = bootstrap_with_mixed_client(download_client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, false, true).await;
        let title = movie_title(&app, &user, "Mixed Retained Fixture").await;
        let mut tracked = tracked_for(
            &config.id,
            MIXED_CLIENT_TYPE,
            "mixed-retained-1",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        tracked.job_protocol = job;
        record_mixed_job(&app, &tracked, job).await;
        let id = tracked.id.clone();
        let mut tracker = crate::tracked_downloads::TrackedDownloadService::new();
        tracker.insert_for_tests(tracked);

        crate::app_usecase_integration::finalize_tracked_terminal_state(
            &app,
            &mut tracker,
            &id,
            TrackedDownloadState::Imported,
        )
        .await;

        if job == crate::seeding_gate::DownloadJobProtocol::Usenet {
            assert!(tracker.find(&id).is_none(), "{job:?}");
        } else {
            let retained = tracker.find(&id).expect("a possible torrent stays tracked");
            assert!(retained.retained_in_client_after_cleanup, "{job:?}");
        }
        assert!(
            download_client.deleted_requests.lock().await.is_empty(),
            "{job:?}"
        );
    }
}

#[tokio::test]
async fn only_a_recorded_usenet_job_on_a_mixed_client_keeps_the_warning_timeout() {
    for job in MIXED_JOBS {
        let (app, user, _) = bootstrap_with_mixed_client(Arc::new(StubDownloadClient::default()));
        let config =
            create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
        let title = movie_title(&app, &user, "Mixed Warning Fixture").await;
        let mut tracked = tracked_for(
            &config.id,
            MIXED_CLIENT_TYPE,
            "mixed-warning-1",
            &title,
            TrackedDownloadState::Downloading,
            true,
        );
        tracked.job_protocol = job;
        tracked.client_item.state = DownloadQueueState::Warning;
        tracked.client_item.is_scryer_origin = true;

        assert_eq!(
            crate::app_usecase_integration::warning_timeout_applies(&app, &tracked),
            job == crate::seeding_gate::DownloadJobProtocol::Usenet,
            "{job:?}"
        );
    }
}

#[tokio::test]
async fn a_held_import_on_a_mixed_client_waits_for_seeding_unless_recorded_as_usenet() {
    for job in MIXED_JOBS {
        let (app, user, _) = bootstrap_with_mixed_client(Arc::new(StubDownloadClient::default()));
        let config =
            create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Mixed Held Fixture").await;
        let tracked = tracked_for(
            &config.id,
            MIXED_CLIENT_TYPE,
            "mixed-held-1",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        record_mixed_job(&app, &tracked, job).await;

        let policy = crate::import::import::held_download_client_policy(
            &app,
            &ClientJobLocator::new(Some(&config.id), MIXED_CLIENT_TYPE, "mixed-held-1"),
            None,
        )
        .await
        .expect("read the held download's client policy");

        let expected = if job == crate::seeding_gate::DownloadJobProtocol::Usenet {
            crate::import::import::HeldDownloadClientPolicy::Removes
        } else {
            crate::import::import::HeldDownloadClientPolicy::RemovesAfterSeeding
        };
        assert_eq!(policy, expected, "{job:?}");
    }
}

/// The unhashed-torrent cleanup fixture on a client carrying both protocols.
/// The client's name for the job cannot match the release title, so only a
/// torrent identity comparison can prove the entry is ours.
async fn unhashed_mixed_cleanup_fixture(
    client: &Arc<StubDownloadClient>,
    job: crate::tracked_downloads::DownloadJobProtocol,
) -> (AppUseCase, crate::DownloadCleanupRecord) {
    let (app, user, _) = bootstrap_with_mixed_client(client.clone());
    let config =
        create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    let title = movie_title(&app, &user, "Lanternfall Signal").await;
    let hash = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c";
    let source_title = "Lanternfall.Signal.2031.1080p.WEB-DL.x264-SYNTH";
    let client_name = "[Synthgroup] Lanternfall Signal (2031) [1080p] [Dual Audio]";
    let mut tracked = tracked_for(
        &config.id,
        MIXED_CLIENT_TYPE,
        hash,
        &title,
        TrackedDownloadState::Imported,
        false,
    );
    tracked.source_title = Some(source_title.into());
    tracked.client_item.download_id = None;
    tracked.client_item.title_name = client_name.into();
    tracked.client_item.seeding = Some(DownloadSeedingSnapshot {
        is_private: Some(false),
        can_remove: Some(true),
        ..Default::default()
    });
    record_mixed_job(&app, &tracked, job).await;
    app.services
        .workflow
        .download_registry
        .resolve_observation(&ObservedClientJob {
            locator: ClientJobLocator::new(Some(&config.id), MIXED_CLIENT_TYPE, hash),
            wire_token: Some(tracked.download_id.to_wire()),
            observed_name: Some(source_title.into()),
            observed_at: Utc::now(),
        })
        .await
        .unwrap();
    client
        .history_items
        .lock()
        .await
        .push(tracked.client_item.clone());
    let record = cleanup_record_for(&tracked);
    (app, record)
}

#[tokio::test]
async fn mixed_client_cleanup_matches_torrent_identity_only_for_a_job_not_recorded_as_usenet() {
    for job in [
        crate::tracked_downloads::DownloadJobProtocol::Torrent,
        crate::tracked_downloads::DownloadJobProtocol::Unknown,
    ] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, record) = unhashed_mixed_cleanup_fixture(&client, job).await;
        let (_, tracked, cleanup) =
            crate::import::import::run_claimed_download_cleanup(&app, record, None)
                .await
                .expect("the torrent hash proves identity");
        assert!(tracked.is_some(), "{job:?}");
        assert_eq!(
            cleanup.outcome,
            TerminalDownloadCleanupOutcome::Removed,
            "{job:?}"
        );
        assert_eq!(client.deleted_requests.lock().await.len(), 1, "{job:?}");
    }

    // A usenet job has no torrent identity, so its item id is never read as
    // a hash; the name check alone decides, and it cannot match here.
    let client = Arc::new(StubDownloadClient::default());
    let (app, record) = unhashed_mixed_cleanup_fixture(
        &client,
        crate::tracked_downloads::DownloadJobProtocol::Usenet,
    )
    .await;
    assert_cleanup_abandoned(
        crate::import::import::run_claimed_download_cleanup(&app, record, None).await,
    );
    assert!(client.deleted_requests.lock().await.is_empty());
}

#[tokio::test]
async fn a_tracked_download_takes_its_job_protocol_from_its_grab_record() {
    for job in MIXED_JOBS {
        let (app, user, _) = bootstrap_with_mixed_client(Arc::new(StubDownloadClient::default()));
        let config =
            create_enabled_download_client_config(&app, &user, "Mixed", MIXED_CLIENT_TYPE).await;
        let title = movie_title(&app, &user, "Mixed Resolve Fixture").await;
        let tracked = tracked_for(
            &config.id,
            MIXED_CLIENT_TYPE,
            "mixed-resolve-1",
            &title,
            TrackedDownloadState::Downloading,
            true,
        );
        record_mixed_job(&app, &tracked, job).await;

        let rebuilt = crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
            &app,
            tracked.download_id,
            tracked.id.clone(),
            tracked.client_item.clone(),
        )
        .await;

        assert_eq!(rebuilt.job_protocol, job, "{job:?}");
    }
}

/// A torrent whose import was refused, on a client with "Remove failed" off.
async fn rejected_torrent_fixture(
    download_client: Arc<StubDownloadClient>,
    name: &str,
    item_id: &str,
    goals: Option<PersistedSeedGoals>,
) -> (AppUseCase, TrackedDownload) {
    let (mut app, user, _) = bootstrap_with_torrent_clients(download_client);
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, false).await;
    let title = movie_title(&app, &user, name).await;
    if let Some(goals) = goals {
        app.services.workflow.download_submissions = goals_repo(item_id, goals);
    }
    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        item_id,
        &title,
        TrackedDownloadState::Failed,
        true,
    );
    tracked.burned_by_import_gate = true;
    (app, tracked)
}

fn deleted_items(
    requests: &[super::support_catalog::DeletedDownloadRequest],
) -> Vec<(String, bool)> {
    requests
        .iter()
        .map(|(_, _, item_id, _, remove_data)| (item_id.clone(), *remove_data))
        .collect()
}

/// "Remove failed" does not decide a refused torrent: it is held while its
/// seeding goal is unmet.
#[tokio::test]
async fn a_rejected_torrent_seeds_to_its_goal_with_remove_failed_off() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = rejected_torrent_fixture(
        download_client.clone(),
        "Rejected Torrent Held",
        "torrent-rejected-held",
        Some(persisted_goals(false)),
    )
    .await;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            seed_ratio: Some(0.4),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
    assert!(download_client.deleted_requests.lock().await.is_empty());
}

/// Once the goal is met the refused torrent is removed with its data, though
/// "Remove failed" is off.
#[tokio::test]
async fn a_rejected_torrent_is_removed_once_its_goal_is_met_with_remove_failed_off() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = rejected_torrent_fixture(
        download_client.clone(),
        "Rejected Torrent Released",
        "torrent-rejected-released",
        Some(persisted_goals(false)),
    )
    .await;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(false),
            can_move_files: Some(true),
            seed_ratio: Some(2.4),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        deleted_items(&download_client.deleted_requests.lock().await),
        vec![("torrent-rejected-released".to_string(), true)]
    );
}

/// With no seeding goal the refused torrent is removed at once.
#[tokio::test]
async fn a_rejected_torrent_without_goals_is_removed_at_once_with_remove_failed_off() {
    let download_client = Arc::new(StubDownloadClient::default());
    let (app, mut tracked) = rejected_torrent_fixture(
        download_client.clone(),
        "Rejected Torrent No Goals",
        "torrent-rejected-no-goals",
        None,
    )
    .await;
    observed(
        DownloadSeedingSnapshot {
            can_remove: Some(true),
            can_move_files: Some(true),
            ..DownloadSeedingSnapshot::default()
        },
        &mut tracked,
    );

    let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        &app,
        &tracked,
        TrackedDownloadState::Failed,
        None,
    )
    .await;

    assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
    assert_eq!(
        deleted_items(&download_client.deleted_requests.lock().await),
        vec![("torrent-rejected-no-goals".to_string(), true)]
    );
}

/// From the refusal to the seeding gate: a torrent of Scryer's own grab whose
/// files all lost to the library is routed to failure handling, failed, then
/// held while its goal is unmet and removed with its data once it is met.
#[tokio::test]
async fn a_refused_torrent_is_failed_then_seeds_to_its_goal_before_removal() {
    for (goal_met, item_id) in [
        (false, "torrent-refused-seeding"),
        (true, "torrent-refused-seeded"),
    ] {
        let download_client = Arc::new(StubDownloadClient::default());
        let (mut app, user, _) = bootstrap_with_torrent_clients(download_client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, false).await;
        let title = movie_title(&app, &user, "Refused Torrent Chain").await;
        let submissions = goals_repo(item_id, persisted_goals(false));
        app.services.workflow.download_submissions = submissions.clone();
        let mut tracked = tracked_for(
            &config.id,
            "qbittorrent",
            item_id,
            &title,
            TrackedDownloadState::ImportPending,
            true,
        );
        tracked.client_item.is_scryer_origin = true;
        submissions
            .grabbed
            .lock()
            .expect("grabbed submissions")
            .push(DownloadSubmission {
                download_id: tracked.download_id,
                title_id: title.id.clone(),
                purpose: crate::DownloadSubmissionPurpose::Standard,
                facet: "movie".to_string(),
                download_client_id: Some(config.id.clone()),
                download_client_type: "qbittorrent".to_string(),
                download_client_item_id: tracked.client_item.download_client_item_id.clone(),
                source_hint: None,
                source_provider_id: None,
                source_provider_name: None,
                source_kind: None,
                source_title: Some("Synthetic.Refused.Movie.2031.1080p".to_string()),
                info_hash: None,
                release_size_bytes: None,
                request_signature: None,
                release_listing_json: None,
                scope: SubmissionScope::Title,
                profile_slot: scryer_domain::ProfileSlot::main(),
            });
        let now = chrono::Utc::now();
        let refused = scryer_domain::ImportResult {
            import_id: format!("import-{item_id}"),
            decision: scryer_domain::ImportDecision::Skipped,
            skip_reason: Some(scryer_domain::ImportSkipReason::DuplicateFile),
            title_id: Some(title.id.clone()),
            source_system: Some("qbittorrent".to_string()),
            source_ref: Some(item_id.to_string()),
            source_title: Some(title.name.clone()),
            source_path: format!("/downloads/{item_id}"),
            dest_path: None,
            quality: None,
            episode_ids: vec![],
            file_size_bytes: None,
            link_type: None,
            error_message: Some("not an upgrade for the library file".to_string()),
            release_burned: false,
            release_refused: true,
            started_at: now,
            completed_at: now,
            upgrade: false,
            upgrade_previous_path: None,
            reason_code: None,
            needs_reconciliation: false,
            disc_copy_end: None,
            source_cleanup_failed: false,
            declared_extent: None,
            source_fault: None,
        };

        let settled = crate::completed_download_handler::apply_import_result_with_completed(
            &app,
            &mut tracked,
            refused,
            0,
            None,
            None,
        )
        .await;
        assert!(!settled, "goal_met={goal_met}");
        assert_eq!(
            tracked.state,
            TrackedDownloadState::FailedPending,
            "goal_met={goal_met}"
        );

        crate::failed_download_handler::process_failed(&app, &mut tracked).await;
        assert_eq!(
            tracked.state,
            TrackedDownloadState::Failed,
            "goal_met={goal_met}"
        );
        assert!(
            download_client.deleted_requests.lock().await.is_empty(),
            "goal_met={goal_met}: failure handling leaves removal to the seeding gate"
        );

        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(false),
                can_move_files: Some(true),
                seed_ratio: Some(if goal_met { 2.4 } else { 0.4 }),
                ..DownloadSeedingSnapshot::default()
            },
            &mut tracked,
        );
        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Failed,
            None,
        )
        .await;

        if goal_met {
            assert_eq!(outcome, TerminalDownloadCleanupOutcome::Removed);
            assert_eq!(
                deleted_items(&download_client.deleted_requests.lock().await),
                vec![(item_id.to_string(), true)]
            );
        } else {
            assert_eq!(outcome, TerminalDownloadCleanupOutcome::HeldForSeeding);
            assert!(download_client.deleted_requests.lock().await.is_empty());
        }
    }
}

/// A torrent that failed in its client, and one whose warning outlasted the
/// timeout, still follow "Remove failed": with it off both stay in the client.
#[tokio::test]
async fn torrent_failures_that_are_not_import_rejections_keep_following_remove_failed() {
    for warning_timeout in [false, true] {
        let download_client = Arc::new(StubDownloadClient::default());
        let (app, mut tracked) = rejected_torrent_fixture(
            download_client.clone(),
            "Client Failed Torrent",
            "torrent-client-failed",
            None,
        )
        .await;
        if warning_timeout {
            tracked.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::new(
                crate::tracked_downloads::TrackedStatusMessageKind::WarningTimeout,
                "synthetic warning",
            )];
        } else {
            tracked.burned_by_import_gate = false;
        }
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(true),
                can_move_files: Some(true),
                ..DownloadSeedingSnapshot::default()
            },
            &mut tracked,
        );

        let outcome = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Failed,
            None,
        )
        .await;

        assert_eq!(
            outcome,
            TerminalDownloadCleanupOutcome::NotConfigured,
            "warning_timeout={warning_timeout}"
        );
        assert!(download_client.deleted_requests.lock().await.is_empty());
    }
}

/// The durable cleanup a restart resumes reads the refusal back from the
/// stored failure reason and treats the torrent the same way; a stored client
/// failure stays retained by "Remove failed".
#[tokio::test]
async fn durable_cleanup_of_a_rejected_torrent_ignores_remove_failed() {
    for (reason, expect_removed) in [(Some("import_gate_rejected"), true), (None, false)] {
        let client = Arc::new(StubDownloadClient::default());
        let (app, user, repository) = bootstrap_with_torrent_clients(client.clone());
        let config =
            create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, false).await;
        let title = movie_title(&app, &user, "Durable Rejected Torrent").await;
        let mut tracked = tracked_for(
            &config.id,
            "qbittorrent",
            "durable-rejected-torrent",
            &title,
            TrackedDownloadState::Failed,
            true,
        );
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(true),
                can_move_files: Some(true),
                ..DownloadSeedingSnapshot::default()
            },
            &mut tracked,
        );
        tracked.client_item.download_id = Some(tracked.download_id.to_wire());
        client
            .history_items
            .lock()
            .await
            .push(tracked.client_item.clone());
        let locator = crate::ClientJobLocator::new(
            Some(config.id.as_str()),
            "qbittorrent",
            "durable-rejected-torrent",
        );
        let identity = crate::DownloadSubmissionIdentity {
            download_id: Some(tracked.download_id.to_wire()),
        };
        repository
            .record_identity_tracked_state(
                &identity,
                Some(&locator),
                TrackedDownloadState::Failed.as_str(),
                reason,
                None,
            )
            .await
            .expect("record durable failure");

        let (_, _, cleanup) = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .expect("cleanup ran");

        if expect_removed {
            assert_eq!(cleanup, TerminalDownloadCleanupOutcome::Removed);
            assert_eq!(
                deleted_items(&client.deleted_requests.lock().await),
                vec![("durable-rejected-torrent".to_string(), true)]
            );
        } else {
            assert_eq!(cleanup, TerminalDownloadCleanupOutcome::NotConfigured);
            assert!(client.deleted_requests.lock().await.is_empty());
        }
    }
}

#[test]
fn a_grab_record_outranks_the_client_report_of_a_job_protocol() {
    use crate::seeding_gate::{DownloadJobProtocol, resolve_job_protocol};
    use scryer_domain::ClientJobProtocol;
    let submission = |job| DownloadSubmission {
        profile_slot: scryer_domain::ProfileSlot::main(),
        download_id: scryer_domain::download_identity::DownloadId::new(),
        title_id: "title-fixture".into(),
        purpose: DownloadSubmissionPurpose::Standard,
        facet: "movie".into(),
        download_client_id: Some("client-fixture".into()),
        download_client_type: "weaver".into(),
        download_client_item_id: "item-fixture".into(),
        source_title: None,
        source_hint: None,
        source_provider_id: None,
        source_provider_name: None,
        source_kind: mixed_job_source_kind(job),
        info_hash: None,
        release_size_bytes: None,
        request_signature: None,
        scope: SubmissionScope::Orphan,
        release_listing_json: None,
    };
    for (recorded, reported, expected) in [
        (
            Some(DownloadJobProtocol::Torrent),
            Some(ClientJobProtocol::Usenet),
            DownloadJobProtocol::Torrent,
        ),
        (
            Some(DownloadJobProtocol::Usenet),
            Some(ClientJobProtocol::Torrent),
            DownloadJobProtocol::Usenet,
        ),
        (
            None,
            Some(ClientJobProtocol::Usenet),
            DownloadJobProtocol::Usenet,
        ),
        (
            None,
            Some(ClientJobProtocol::Torrent),
            DownloadJobProtocol::Torrent,
        ),
        (None, None, DownloadJobProtocol::Unknown),
    ] {
        let record = recorded.map(submission);
        assert_eq!(
            resolve_job_protocol(record.as_ref(), reported, DownloadJobProtocol::Unknown),
            expected,
            "{recorded:?} {reported:?}"
        );
    }
}

// Import: a Weaver job with no grab record is moved when Weaver reports it as
// Usenet, and copied when it reports a torrent or nothing. A grab record that
// names the protocol decides over the client's report.
#[tokio::test]
async fn a_weaver_import_follows_the_grab_record_then_the_client_report() {
    use crate::tracked_downloads::DownloadJobProtocol;
    use scryer_domain::ClientJobProtocol;
    for (recorded, reported, expected) in [
        (None, Some(ClientJobProtocol::Usenet), ImportMode::Move),
        (
            None,
            Some(ClientJobProtocol::Torrent),
            ImportMode::HardlinkOrCopy,
        ),
        (None, None, ImportMode::HardlinkOrCopy),
        (
            Some(DownloadJobProtocol::Torrent),
            Some(ClientJobProtocol::Usenet),
            ImportMode::HardlinkOrCopy,
        ),
        (
            Some(DownloadJobProtocol::Usenet),
            Some(ClientJobProtocol::Torrent),
            ImportMode::Move,
        ),
    ] {
        let (app, user, _) =
            bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
        let config = create_enabled_download_client_config(&app, &user, "weaver", "weaver").await;
        let title = movie_title(&app, &user, "Weaver Report Move Fixture").await;
        app.update_media_settings(
            &user,
            MediaFacet::Movie,
            UpdateMediaSettings {
                import_mode: Some(ImportMode::Move),
                ..empty_update_media_settings()
            },
        )
        .await
        .expect("configure move import mode");
        let item_id = "weaver-report-move-1";
        if let Some(job) = recorded {
            let tracked = tracked_for(
                &config.id,
                "weaver",
                item_id,
                &title,
                TrackedDownloadState::ImportPending,
                true,
            );
            record_mixed_job(&app, &tracked, job).await;
        }
        let mut completed = completed_for(&config.id, "weaver", item_id);
        completed.client_job_protocol = reported;

        let effective = crate::seeding_gate::resolve_seeding_safe_import_mode(
            &app,
            Some(&title.library_id),
            &title.facet,
            Some(&completed),
        )
        .await
        .expect("resolve seeding-safe import mode");

        assert_eq!(effective, expected, "{recorded:?} {reported:?}");
    }
}

// Client failure on the claimed path: a Weaver job with no grab record is
// removed when Weaver reports it as Usenet and held as a torrent when it
// reports one. A grab record that names the protocol decides over the report.
#[tokio::test]
async fn a_weaver_client_failure_follows_the_grab_record_then_the_client_report() {
    use crate::tracked_downloads::DownloadJobProtocol;
    use scryer_domain::ClientJobProtocol;
    for (recorded, reported, removed) in [
        (None, Some(ClientJobProtocol::Usenet), true),
        (None, Some(ClientJobProtocol::Torrent), false),
        (None, None, false),
        (
            Some(DownloadJobProtocol::Torrent),
            Some(ClientJobProtocol::Usenet),
            false,
        ),
        (
            Some(DownloadJobProtocol::Usenet),
            Some(ClientJobProtocol::Torrent),
            true,
        ),
    ] {
        let (app, _user, client, _repository, _config, tracked) =
            client_failure_fixture_with("weaver", true, recorded, reported, None).await;

        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .expect("the attempt reports its outcome");

        let deletes = client.deleted_requests.lock().await.len();
        if removed {
            assert_eq!(
                result.2,
                TerminalDownloadCleanupOutcome::Removed,
                "{recorded:?} {reported:?}"
            );
            assert_eq!(deletes, 1, "{recorded:?} {reported:?}");
        } else {
            assert_eq!(
                result.2,
                TerminalDownloadCleanupOutcome::RetryableFailure,
                "{recorded:?} {reported:?}"
            );
            assert_eq!(deletes, 0, "{recorded:?} {reported:?}");
        }
    }
}

// TorBox on the claimed path: a client failure of a job recorded as Usenet is
// removed with the files Scryer fetched, and one recorded as a torrent is held,
// files and all, unless the client says it may be removed. TorBox does not
// delete files of its own, so the host deletion runs before the entry goes.
#[tokio::test]
async fn a_torbox_client_failure_on_the_claimed_path_follows_its_grab_record() {
    use crate::tracked_downloads::DownloadJobProtocol;
    let removable = DownloadSeedingSnapshot {
        can_remove: Some(true),
        can_move_files: Some(true),
        ..DownloadSeedingSnapshot::default()
    };
    for (recorded, seeding, removed) in [
        (DownloadJobProtocol::Usenet, None, true),
        (DownloadJobProtocol::Torrent, None, false),
        (DownloadJobProtocol::Torrent, Some(removable), true),
    ] {
        let can_remove = seeding.is_some();
        let (app, user, client, _repository, _config, tracked) =
            client_failure_fixture_with("torbox", true, Some(recorded), None, seeding).await;
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;

        let result = crate::import::import::run_claimed_download_cleanup(
            &app,
            cleanup_record_for(&tracked),
            None,
        )
        .await
        .expect("the attempt reports its outcome");

        let deletes = client.deleted_requests.lock().await.len();
        if removed {
            assert_eq!(
                result.2,
                TerminalDownloadCleanupOutcome::Removed,
                "{recorded:?} can_remove: {can_remove}"
            );
            assert_eq!(deletes, 1, "{recorded:?} can_remove: {can_remove}");
            assert!(!payload.exists(), "{recorded:?} can_remove: {can_remove}");
        } else {
            assert_eq!(
                result.2,
                TerminalDownloadCleanupOutcome::RetryableFailure,
                "{recorded:?} can_remove: {can_remove}"
            );
            assert_eq!(deletes, 0, "{recorded:?} can_remove: {can_remove}");
            assert!(
                payload.join("movie.mkv").exists(),
                "{recorded:?} can_remove: {can_remove}"
            );
        }
    }
}

// The tracker builds a Weaver row with no grab record from the client's own
// report: an NZB row is Usenet, a torrent row a torrent, and a row that
// reports nothing stays unknown.
#[tokio::test]
async fn a_tracked_weaver_row_without_a_grab_record_takes_the_client_report() {
    use crate::tracked_downloads::DownloadJobProtocol;
    use scryer_domain::ClientJobProtocol;
    for (reported, expected) in [
        (Some(ClientJobProtocol::Usenet), DownloadJobProtocol::Usenet),
        (
            Some(ClientJobProtocol::Torrent),
            DownloadJobProtocol::Torrent,
        ),
        (None, DownloadJobProtocol::Unknown),
    ] {
        let (app, user, _) =
            bootstrap_with_torrent_clients(Arc::new(StubDownloadClient::default()));
        let config = create_enabled_download_client_config(&app, &user, "weaver", "weaver").await;
        let title = movie_title(&app, &user, "Weaver Report Tracked Fixture").await;
        let mut tracked = tracked_for(
            &config.id,
            "weaver",
            "weaver-report-tracked-1",
            &title,
            TrackedDownloadState::ImportPending,
            true,
        );
        tracked.client_item.client_job_protocol = reported;

        let rebuilt = crate::tracked_downloads::TrackedDownloadService::build_new_tracked_download(
            &app,
            tracked.download_id,
            tracked.id.clone(),
            tracked.client_item.clone(),
        )
        .await;

        assert_eq!(rebuilt.job_protocol, expected, "{reported:?}");
    }
}

/// Mark the tracked download's one import as a disc import that placed a
/// title copied from it.
async fn keep_as_disc_download(imports: &TrackingImportRepo) {
    let import_id = imports.records.lock().await[0].id.clone();
    imports.keep_disc_download(&import_id).await.unwrap();
}

/// Let the tracked download's one disc import go, as its placement does when
/// the quality profile deletes originals.
async fn let_go_as_disc_download(imports: &TrackingImportRepo) {
    keep_as_disc_download(imports).await;
    let import_id = imports.records.lock().await[0].id.clone();
    assert!(imports.release_disc_download(&import_id).await.unwrap());
}

/// A disc download whose import placed a copied title is never removed or
/// changed by the cleanup of a terminal download, with or without a durable
/// claim, for each client family; the same download without the mark is
/// removed as before.
#[tokio::test]
async fn a_kept_disc_download_survives_terminal_cleanup_for_every_client_family() {
    for client_type in ["sabnzbd", "nzbget", "weaver", "qbittorrent", "rtorrent"] {
        for durable in [false, true] {
            for kept in [true, false] {
                let client = Arc::new(StubDownloadClient::default());
                let (mut app, user, repository) = bootstrap_with_torrent_clients(client.clone());
                repository
                    .durable_cleanup
                    .store(durable, std::sync::atomic::Ordering::Relaxed);
                let config =
                    create_enabled_download_client_config(&app, &user, client_type, client_type)
                        .await;
                set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true)
                    .await;
                let title = movie_title(&app, &user, "Disc Kept").await;
                let mut tracked = tracked_for(
                    &config.id,
                    client_type,
                    "disc-job",
                    &title,
                    TrackedDownloadState::Imported,
                    true,
                );
                observed(
                    DownloadSeedingSnapshot {
                        can_remove: Some(true),
                        can_move_files: Some(true),
                        seed_ratio: Some(5.0),
                        ..Default::default()
                    },
                    &mut tracked,
                );
                tracked.client_item.download_id = Some(tracked.download_id.to_wire());
                client
                    .history_items
                    .lock()
                    .await
                    .push(tracked.client_item.clone());
                let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
                let imports = record_completed_download_import(&mut app, &tracked).await;
                if kept {
                    keep_as_disc_download(&imports).await;
                }

                let outcome =
                    crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
                        &app,
                        &tracked,
                        TrackedDownloadState::Imported,
                        None,
                    )
                    .await;
                if durable {
                    // The tick that runs a claim the finalize left due.
                    for record in [cleanup_record_for(&tracked)] {
                        let _ =
                            crate::import::import::run_claimed_download_cleanup(&app, record, None)
                                .await;
                    }
                }

                let deletes = client.delete_attempts.lock().await.clone();
                let pauses = client.paused_requests.lock().await.len();
                if kept {
                    assert_ne!(
                        outcome,
                        TerminalDownloadCleanupOutcome::Removed,
                        "{client_type} durable={durable}"
                    );
                    assert!(
                        deletes.is_empty(),
                        "{client_type} durable={durable}: {deletes:?}"
                    );
                    assert_eq!(pauses, 0, "{client_type} durable={durable}");
                    assert!(
                        payload.join("movie.mkv").exists(),
                        "{client_type} durable={durable}"
                    );
                } else if !durable {
                    assert_eq!(
                        outcome,
                        TerminalDownloadCleanupOutcome::Removed,
                        "an ordinary {client_type} download is still cleaned"
                    );
                }
            }
        }
    }
}

/// The durable claim of a Scryer-submitted download whose cleanup names its
/// title, under routing that removes completed downloads with their files:
/// the ordinary download is removed with its data, and the same download kept
/// for its disc copy is not, even when the claim hands it over.
#[tokio::test]
async fn a_durable_claim_removes_an_ordinary_download_but_never_a_kept_disc_one() {
    for client_type in ["sabnzbd", "qbittorrent"] {
        for (kept, let_go) in [(false, false), (true, false), (false, true)] {
            let client = Arc::new(StubDownloadClient::default());
            let (mut app, user, repository) = bootstrap_with_torrent_clients(client.clone());
            repository
                .durable_cleanup
                .store(true, std::sync::atomic::Ordering::Relaxed);
            let config =
                create_enabled_download_client_config(&app, &user, client_type, client_type).await;
            set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
            let title = movie_title(&app, &user, "Durable Disc").await;
            let mut tracked = tracked_for(
                &config.id,
                client_type,
                "durable-disc-job",
                &title,
                TrackedDownloadState::Imported,
                true,
            );
            observed(
                DownloadSeedingSnapshot {
                    can_remove: Some(true),
                    can_move_files: Some(true),
                    seed_ratio: Some(5.0),
                    ..Default::default()
                },
                &mut tracked,
            );
            tracked.client_item.download_id = Some(tracked.download_id.to_wire());
            client
                .history_items
                .lock()
                .await
                .push(tracked.client_item.clone());
            if client_type == "qbittorrent" {
                // Grabbed under goals the observed ratio meets, with "remove".
                repository.enrichment_goals.lock().await.insert(
                    ClientJobLocator::new(Some(&config.id), client_type, "durable-disc-job"),
                    persisted_goals(false),
                );
            }
            let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
            let disc_index = payload.join("BDMV").join("index.bdmv");
            std::fs::create_dir(payload.join("BDMV")).unwrap();
            std::fs::write(&disc_index, b"synthetic index").unwrap();
            let imports = record_completed_download_import(&mut app, &tracked).await;
            if kept {
                keep_as_disc_download(&imports).await;
            }
            if let_go {
                let_go_as_disc_download(&imports).await;
            }
            let record = cleanup_record_for(&tracked);
            assert!(record.title_id.is_some(), "the cleanup is attributed");
            repository
                .claimable_cleanup
                .lock()
                .await
                .push(record.clone());

            let ran = crate::import::import::run_claimed_download_cleanup(&app, record, None).await;

            let deleted = client.deleted_requests.lock().await.clone();
            let pauses = client.paused_requests.lock().await.len();
            if kept {
                assert!(deleted.is_empty(), "{client_type}: {deleted:?}");
                assert!(
                    client.delete_attempts.lock().await.is_empty(),
                    "{client_type}"
                );
                assert_eq!(pauses, 0, "{client_type}");
                assert!(payload.join("movie.mkv").exists(), "{client_type}");
                assert!(disc_index.exists(), "{client_type}");
            } else {
                let ran = ran.expect("the claim runs");
                assert_eq!(
                    ran.2,
                    TerminalDownloadCleanupOutcome::Removed,
                    "an ordinary {client_type} download is removed"
                );
                assert_eq!(deleted.len(), 1, "{client_type}: {deleted:?}");
                assert!(
                    deleted[0].4,
                    "{client_type}: removed with its files {deleted:?}"
                );
                if client_type == "sabnzbd" {
                    // Scryer removes what this client leaves. Only a disc
                    // that was let go loses its disc files with the rest.
                    assert!(!payload.join("movie.mkv").exists(), "{let_go}");
                    assert_eq!(disc_index.exists(), !let_go, "{let_go}");
                    assert_eq!(payload.exists(), !let_go, "{let_go}");
                }
            }
        }
    }
}

/// A disc download that was let go is still kept by the rules that keep an
/// ordinary imported download: "Remove completed" off, and a torrent short
/// of its seeding goal.
#[tokio::test]
async fn a_disc_download_let_go_still_follows_the_removal_settings() {
    use TerminalDownloadCleanupOutcome::{HeldForSeeding, NotConfigured};
    for (client_type, remove_completed, ratio, expected) in [
        ("sabnzbd", false, 5.0, NotConfigured),
        ("qbittorrent", false, 5.0, NotConfigured),
        ("qbittorrent", true, 0.1, HeldForSeeding),
    ] {
        let case = format!("{client_type} {remove_completed} {ratio}");
        let client = Arc::new(StubDownloadClient::default());
        let (mut app, user, repository) = bootstrap_with_torrent_clients(client.clone());
        repository
            .durable_cleanup
            .store(true, std::sync::atomic::Ordering::Relaxed);
        let config =
            create_enabled_download_client_config(&app, &user, client_type, client_type).await;
        set_download_client_cleanup_routing(
            &app,
            &user,
            "movie",
            &config.id,
            remove_completed,
            true,
        )
        .await;
        let title = movie_title(&app, &user, "Disc Let Go").await;
        let mut tracked = tracked_for(
            &config.id,
            client_type,
            "let-go-job",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(ratio > 1.0),
                can_move_files: Some(true),
                seed_ratio: Some(ratio),
                ..Default::default()
            },
            &mut tracked,
        );
        tracked.client_item.download_id = Some(tracked.download_id.to_wire());
        client
            .history_items
            .lock()
            .await
            .push(tracked.client_item.clone());
        repository.enrichment_goals.lock().await.insert(
            ClientJobLocator::new(Some(&config.id), client_type, "let-go-job"),
            persisted_goals(false),
        );
        let (_root, payload) = host_payload_fixture(&app, &user, &client, &tracked).await;
        let imports = record_completed_download_import(&mut app, &tracked).await;
        let_go_as_disc_download(&imports).await;
        let record = cleanup_record_for(&tracked);
        repository
            .claimable_cleanup
            .lock()
            .await
            .push(record.clone());

        let ran = crate::import::import::run_claimed_download_cleanup(&app, record, None)
            .await
            .expect("the claim runs");

        assert_eq!(ran.2, expected, "{case}");
        assert!(client.delete_attempts.lock().await.is_empty(), "{case}");
        assert!(payload.join("movie.mkv").exists(), "{case}");
    }
}

/// A seed goal met with "stop seeding" pauses an ordinary torrent; a kept
/// disc torrent's entry is left as it is.
#[tokio::test]
async fn a_kept_disc_torrent_is_not_paused_when_its_goal_says_stop_seeding() {
    for kept in [true, false] {
        let client = Arc::new(StubDownloadClient::default());
        let (mut app, mut tracked) = torrent_cleanup_fixture(
            client.clone(),
            "Disc Stop Seeding",
            "disc-stop",
            Some(PersistedSeedGoals {
                goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
                ..persisted_goals(false)
            }),
        )
        .await;
        observed(
            DownloadSeedingSnapshot {
                can_remove: Some(false),
                can_move_files: Some(true),
                seed_ratio: Some(2.5),
                ..Default::default()
            },
            &mut tracked,
        );
        tracked.client_item.download_id = Some(tracked.download_id.to_wire());
        let imports = record_completed_download_import(&mut app, &tracked).await;
        if kept {
            keep_as_disc_download(&imports).await;
        }
        let _ = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
            &app,
            &tracked,
            TrackedDownloadState::Imported,
            None,
        )
        .await;
        let pauses = client.paused_requests.lock().await.len();
        if kept {
            assert_eq!(pauses, 0, "a kept disc torrent is not paused");
        } else {
            assert_eq!(pauses, 1, "an ordinary torrent is paused at its goal");
        }
        assert!(client.deleted_requests.lock().await.is_empty());
    }
}

/// An import record that holds the entry is found by the entry when the
/// cleanup has no canonical download to read it by.
#[tokio::test]
async fn a_kept_disc_download_without_a_canonical_id_is_held_by_its_entry() {
    for kept in [true, false] {
        let client = Arc::new(StubDownloadClient::default());
        let (mut app, user, _) = bootstrap_with_torrent_clients(client.clone());
        let config = create_enabled_download_client_config(&app, &user, "Weaver", "weaver").await;
        set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
        let title = movie_title(&app, &user, "Disc Manual").await;
        let mut tracked = tracked_for(
            &config.id,
            "weaver",
            "disc-nzb",
            &title,
            TrackedDownloadState::Imported,
            true,
        );
        tracked.client_item.client_job_protocol = Some(scryer_domain::ClientJobProtocol::Usenet);
        let imports = record_completed_download_import(&mut app, &tracked).await;
        if kept {
            keep_as_disc_download(&imports).await;
        }
        let completed = scryer_domain::CompletedDownload {
            output_share: None,
            dest_dir_origin: scryer_domain::DestDirOrigin::Client,
            content: scryer_domain::DownloadContent::Own,
            client_job_protocol: Some(scryer_domain::ClientJobProtocol::Usenet),
            subtitle_paths: Vec::new(),
            client_type: "weaver".into(),
            client_id: config.id.clone(),
            download_client_item_id: "disc-nzb".into(),
            download_id: None,
            name: title.name.clone(),
            release_name: None,
            dest_dir: "/downloads/complete/disc".into(),
            category: None,
            size_bytes: None,
            completed_at: None,
            parameters: vec![],
            posted_file_names: Vec::new(),
        };
        crate::import::import::maybe_remove_completed_manual_import_download(
            &app,
            Some(&completed),
            Some(&title.id),
            true,
        )
        .await;
        let deletes = client.delete_attempts.lock().await.clone();
        if kept {
            assert!(deletes.is_empty(), "{deletes:?}");
        } else {
            assert_eq!(
                deletes.len(),
                1,
                "an ordinary manual import is still cleaned"
            );
        }
    }
}
