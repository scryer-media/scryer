//! Wired-up coverage for the lifecycle safety preconditions. The pure folds are unit-tested next to them in
//! `lifecycle_rules::safety`; these tests prove the use case reads the ports
//! it claims to read.

use super::*;
use std::assert_matches;

use crate::lifecycle_rules::{LifecycleActivityCheck, LifecyclePlaybackHold};
use crate::ports::{
    ConnectionPlaybackActivity, MediaServerPlaybackProbe, PlaybackActivitySnapshot,
    PlaybackProbeStatus, PlayingMedia, ProviderPlayedItem,
};
use scryer_domain::{MediaServerProvider, MediaServerSignalKind};

/// Playback probe that replays a fixed snapshot, or fails.
struct StubPlaybackProbe {
    statuses: Vec<(String, PlaybackProbeStatus)>,
    fail: bool,
}

impl StubPlaybackProbe {
    fn reporting(statuses: Vec<(&str, PlaybackProbeStatus)>) -> Self {
        Self {
            statuses: statuses
                .into_iter()
                .map(|(id, status)| (id.to_string(), status))
                .collect(),
            fail: false,
        }
    }

    fn failing() -> Self {
        Self {
            statuses: Vec::new(),
            fail: true,
        }
    }
}

#[async_trait]
impl MediaServerPlaybackProbe for StubPlaybackProbe {
    async fn active_playback(&self) -> AppResult<PlaybackActivitySnapshot> {
        if self.fail {
            return Err(AppError::Repository("connection list unreadable".into()));
        }
        Ok(PlaybackActivitySnapshot {
            connections: self
                .statuses
                .iter()
                .map(|(id, status)| ConnectionPlaybackActivity {
                    connection_id: id.clone(),
                    provider: MediaServerProvider::Jellyfin,
                    path_mappings: Vec::new(),
                    status: status.clone(),
                })
                .collect(),
            observed_at: Utc::now(),
        })
    }
}

fn grabbed_scope(title_id: &str, status: AcquisitionScopeStatus) -> AcquisitionScopeState {
    AcquisitionScopeState {
        id: Id::new().0,
        title_id: title_id.to_string(),
        title_name: None,
        title_slug: None,
        title_facet: Some("movie".to_string()),
        library_id: None,
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot: scryer_domain::ProfileSlot::main(),
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    }
}

fn queued_import(payload_json: &str) -> ImportRecord {
    ImportRecord {
        id: Id::new().0,
        source_client_id: None,
        source_system: "test".to_string(),
        source_ref: "ref".to_string(),
        import_type: ImportType::MovieDownload,
        status: ImportStatus::Pending,
        payload_json: payload_json.to_string(),
        result_json: None,
        download_id: None,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        started_at: None,
        finished_at: None,
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    }
}

struct ActivityFixture {
    app: AppUseCase,
    scopes: Arc<TrackingAcquisitionScopeStateRepo>,
    imports: Arc<TrackingImportRepo>,
}

fn activity_app() -> ActivityFixture {
    let (app, _user) = bootstrap();
    let scopes = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let imports = Arc::new(TrackingImportRepo::default());
    let app = app.with_test_overrides(|services| {
        services
            .with_acquisition_scope_states(scopes.clone())
            .with_imports(imports.clone())
    });
    ActivityFixture {
        app,
        scopes,
        imports,
    }
}

// ── Playback hold ───────────────────────────────────────────────────────────

fn playing_file(path: &str, name: &str) -> PlaybackProbeStatus {
    PlaybackProbeStatus::Playing(vec![PlayingMedia::video(ProviderPlayedItem {
        provider_item_id: format!("jf-{name}"),
        kind: MediaServerSignalKind::Movie,
        name: Some(name.to_string()),
        file_paths: vec![path.to_string()],
        ..ProviderPlayedItem::default()
    })])
}

#[tokio::test]
async fn an_assembly_without_media_servers_reports_a_clear_playback_hold() {
    // The default assembly carries the null probe, which observes nothing.
    let (app, _user) = bootstrap();

    assert_eq!(
        app.lifecycle_playback_hold_for_title("title-a", true).await,
        LifecyclePlaybackHold::Clear
    );
}

#[tokio::test]
async fn a_session_on_a_known_file_holds_only_that_title() {
    let (app, _user) = bootstrap();
    let media_files = Arc::new(MockMediaFileRepo::default());
    media_files
        .insert_media_file(&InsertMediaFileInput {
            title_id: "title-a".to_string(),
            file_path: "/media/movies/alpha.mkv".to_string(),
            size_bytes: 1_000,
            ..Default::default()
        })
        .await
        .expect("insert media file");
    let app = app.with_test_overrides(|services| {
        services
            .with_media_files(media_files.clone())
            .with_media_server_playback_probe(Arc::new(StubPlaybackProbe::reporting(vec![
                ("jellyfin", playing_file("/media/movies/alpha.mkv", "Alpha")),
                ("plex", PlaybackProbeStatus::Idle),
            ])))
    });

    for destructive in [true, false] {
        let hold = app
            .lifecycle_playback_hold_for_title("title-a", destructive)
            .await;
        assert_matches!(hold, LifecyclePlaybackHold::Hold { .. }, "{hold:?}");
        assert_eq!(
            app.lifecycle_playback_hold_for_title("title-b", destructive)
                .await,
            LifecyclePlaybackHold::Clear
        );
    }
}

#[tokio::test]
async fn a_session_no_title_can_be_matched_to_holds_nothing() {
    let (app, _user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services.with_media_server_playback_probe(Arc::new(StubPlaybackProbe::reporting(vec![(
            "jellyfin",
            playing_file("/media/movies/unknown.mkv", "Unknown"),
        )])))
    });

    for destructive in [true, false] {
        assert_eq!(
            app.lifecycle_playback_hold_for_title("title-a", destructive)
                .await,
            LifecyclePlaybackHold::Clear
        );
    }
    assert_eq!(
        app.lifecycle_playback_picture()
            .await
            .unmatched_sessions()
            .len(),
        1
    );
}

#[tokio::test]
async fn an_unreachable_connection_holds_only_destructive_work() {
    let (app, _user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services.with_media_server_playback_probe(Arc::new(StubPlaybackProbe::reporting(vec![
            ("jellyfin", PlaybackProbeStatus::Idle),
            (
                "plex",
                PlaybackProbeStatus::Unreachable("status 401".to_string()),
            ),
        ])))
    });

    let hold = app.lifecycle_playback_hold_for_title("title-a", true).await;
    assert_matches!(hold, LifecyclePlaybackHold::Unknown { .. }, "{hold:?}");
    assert!(hold.holds());
    assert_eq!(
        app.lifecycle_playback_hold_for_title("title-a", false)
            .await,
        LifecyclePlaybackHold::Clear
    );
}

#[tokio::test]
async fn a_broken_probe_is_unknown_rather_than_an_error() {
    let (app, _user) = bootstrap();
    let app = app.with_test_overrides(|services| {
        services.with_media_server_playback_probe(Arc::new(StubPlaybackProbe::failing()))
    });

    let hold = app.lifecycle_playback_hold_for_title("title-a", true).await;
    assert_matches!(hold, LifecyclePlaybackHold::Unknown { .. }, "{hold:?}");
}

// ── Active acquisition ──────────────────────────────────────────────────────

#[tokio::test]
async fn a_title_with_no_signals_is_clear() {
    let ActivityFixture { app, .. } = activity_app();

    assert_eq!(
        app.title_has_active_acquisition("title-1")
            .await
            .expect("activity"),
        LifecycleActivityCheck::Clear
    );
}

#[tokio::test]
async fn an_expired_import_frees_its_title_and_a_live_one_still_holds() {
    let ActivityFixture { app, imports, .. } = activity_app();
    let abandoned = queued_import(r#"{"title_id":"title-1"}"#);
    let live = queued_import(r#"{"title_id":"title-2"}"#);
    // The store cannot see that the running tracker still has this one.
    let mut tracked = queued_import(r#"{"title_id":"title-3"}"#);
    tracked.source_client_id = Some("client-1".to_string());
    tracked.source_ref = "tracked-job".to_string();
    let mut item = super::downloads::foreign_client_history_item("tracked-job");
    item.client_id = "client-1".to_string();
    app.runtime
        .acquisition
        .tracked_download_snapshot
        .write()
        .await
        .insert(
            "tracked".to_string(),
            crate::tracked_downloads::TrackedDownloadQueueMetadata {
                client_id: item.client_id.clone(),
                client_type: item.client_type.clone(),
                client_item: item,
                title_id: None,
                facet: crate::RecordedFacet::Missing,
                source_title: None,
                state: scryer_domain::TrackedDownloadState::ImportPending,
                status: scryer_domain::TrackedDownloadStatus::Ok,
                status_messages: Vec::new(),
                stalled: None,
                source_fault: None,
                match_type: scryer_domain::TitleMatchType::Unmatched,
                import_hold: None,
                import_retry_at: None,
                waits_for_running_import: false,
            },
        );
    imports
        .untracked
        .lock()
        .await
        .extend([abandoned.id.clone(), tracked.id.clone()]);
    let abandoned_id = abandoned.id.clone();
    imports
        .records
        .lock()
        .await
        .extend([abandoned, live, tracked]);

    assert_eq!(app.expire_untracked_pending_imports(30).await.unwrap(), 1);
    assert_eq!(app.expire_untracked_pending_imports(30).await.unwrap(), 0);

    for (title, expected) in [
        ("title-1", LifecycleActivityCheck::Clear),
        ("title-2", LifecycleActivityCheck::Active),
        ("title-3", LifecycleActivityCheck::Active),
    ] {
        assert_eq!(
            app.title_has_active_acquisition(title).await.unwrap(),
            expected,
            "{title}"
        );
    }
    let expired = imports
        .get_import_by_id(&abandoned_id)
        .await
        .unwrap()
        .unwrap();
    let result: scryer_domain::ImportResult =
        serde_json::from_str(expired.result_json.as_deref().unwrap()).unwrap();
    assert_eq!(
        result.reason_code.as_deref(),
        Some(crate::ImportExpiryReason::DownloadNoLongerTracked.as_str())
    );
}

#[tokio::test]
async fn a_grabbed_scope_makes_the_title_active() {
    let ActivityFixture { app, scopes, .. } = activity_app();
    scopes
        .upsert_acquisition_scope_state(&grabbed_scope("title-1", AcquisitionScopeStatus::Grabbed))
        .await
        .expect("seed scope");

    assert_eq!(
        app.title_has_active_acquisition("title-1")
            .await
            .expect("activity"),
        LifecycleActivityCheck::Active
    );
}

#[tokio::test]
async fn a_settled_scope_does_not_make_the_title_active() {
    let ActivityFixture { app, scopes, .. } = activity_app();
    for status in [
        AcquisitionScopeStatus::Wanted,
        AcquisitionScopeStatus::Paused,
        AcquisitionScopeStatus::Completed,
    ] {
        scopes
            .upsert_acquisition_scope_state(&grabbed_scope("title-1", status))
            .await
            .expect("seed scope");
    }

    assert_eq!(
        app.title_has_active_acquisition("title-1")
            .await
            .expect("activity"),
        LifecycleActivityCheck::Clear
    );
}

#[tokio::test]
async fn a_grabbed_scope_for_another_title_does_not_leak() {
    let ActivityFixture { app, scopes, .. } = activity_app();
    scopes
        .upsert_acquisition_scope_state(&grabbed_scope("title-2", AcquisitionScopeStatus::Grabbed))
        .await
        .expect("seed scope");

    assert_eq!(
        app.title_has_active_acquisition("title-1")
            .await
            .expect("activity"),
        LifecycleActivityCheck::Clear
    );
}

#[tokio::test]
async fn a_queued_import_naming_the_title_makes_it_active() {
    let ActivityFixture { app, imports, .. } = activity_app();
    imports
        .records
        .lock()
        .await
        .push(queued_import(r#"{"title_id":"title-1"}"#));

    assert_eq!(
        app.title_has_active_acquisition("title-1")
            .await
            .expect("activity"),
        LifecycleActivityCheck::Active
    );
}

#[tokio::test]
async fn a_queued_scryer_grab_is_attributed_through_its_client_parameter() {
    let ActivityFixture { app, imports, .. } = activity_app();
    imports.records.lock().await.push(queued_import(
        r#"{"completed":{"parameters":[["*scryer_title_id","title-1"]]}}"#,
    ));

    assert_eq!(
        app.title_has_active_acquisition("title-1")
            .await
            .expect("activity"),
        LifecycleActivityCheck::Active
    );
}

#[tokio::test]
async fn a_queued_import_naming_no_title_is_unknown() {
    // Fail closed: `imports` has no title column, so an unattributed row could
    // be for this title.
    let ActivityFixture { app, imports, .. } = activity_app();
    imports
        .records
        .lock()
        .await
        .push(queued_import(r#"{"completed":{"parameters":[]}}"#));

    let check = app
        .title_has_active_acquisition("title-1")
        .await
        .expect("activity");
    assert_matches!(check, LifecycleActivityCheck::Unknown { .. }, "{check:?}");
    assert!(check.holds_destructive_work());
}

#[tokio::test]
async fn an_empty_title_id_is_unknown() {
    let ActivityFixture { app, .. } = activity_app();

    let check = app
        .title_has_active_acquisition("  ")
        .await
        .expect("activity");
    assert_matches!(check, LifecycleActivityCheck::Unknown { .. }, "{check:?}");
}
