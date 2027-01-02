//! Torrents that stop downloading: which ones the stall clock fails, and what
//! the failure does to the release, the scope and the client's entry.

use std::time::{Duration, Instant};

use super::facet_disabled_jobs::set_disabled_facets;
use super::seeding_gate::{
    bootstrap_with_torrent_clients, cleanup_record_for, goals_repo, movie_title, persisted_goals,
    tracked_for,
};
use super::*;
use crate::import::import::{TerminalDownloadCleanupOutcome, run_claimed_download_cleanup};
use crate::integration::stall_clock::observe_stalled_torrents;
use crate::tracked_downloads::{
    TrackedDownload, TrackedDownloadQueueMetadata, TrackedDownloadService, TrackedStatusMessageKind,
};
use scryer_domain::download_identity::DownloadId;
use scryer_domain::{DownloadQueueState, DownloadSeedingSnapshot, MediaFacet};

const RELEASE: &str = "Fixture.Standstill.2026.1080p.WEB-DL-GRP";
const ITEM: &str = "standstill-torrent";
const STEP: Duration = Duration::from_secs(10 * 60);
/// Passes a step apart that add up to one hour; the first adds nothing.
const ONE_HOUR: u32 = 7;

struct Fixture {
    app: AppUseCase,
    client: Arc<StubDownloadClient>,
    submissions: Arc<TrackingDownloadSubmissionRepo>,
    scopes: Arc<TrackingAcquisitionScopeStateRepo>,
    events: Arc<MockDomainEventRepo>,
    client_id: String,
    title_id: String,
    tracker: TrackedDownloadService,
    id: DownloadId,
    start: Instant,
    passes: u32,
}

/// A movie grabbed as a torrent that is downloading with bytes on disk, and
/// recovery after `timeout_hours` when given.
async fn fixture(timeout_hours: Option<i64>, purpose: crate::DownloadSubmissionPurpose) -> Fixture {
    let client = Arc::new(StubDownloadClient::default());
    let (base, user, submissions) = bootstrap_with_torrent_clients(client.clone());
    let scopes = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let events = Arc::new(MockDomainEventRepo::default());
    let app = base.with_test_overrides(|services| {
        services
            .with_acquisition_scope_states(scopes.clone())
            .with_domain_events(events.clone())
    });
    let config = create_enabled_download_client_config(&app, &user, "qBit", "qbittorrent").await;
    set_download_client_cleanup_routing(&app, &user, "movie", &config.id, true, true).await;
    if let Some(hours) = timeout_hours {
        set_setting(
            &app,
            "acquisition.stalled_torrent_recovery_enabled",
            "true".to_string(),
        )
        .await;
        set_setting(
            &app,
            "acquisition.stalled_torrent_timeout_hours",
            hours.to_string(),
        )
        .await;
    }
    let title = movie_title(&app, &user, "Fixture Standstill").await;

    let mut tracked = tracked_for(
        &config.id,
        "qbittorrent",
        ITEM,
        &title,
        TrackedDownloadState::Downloading,
        true,
    );
    tracked.source_title = Some(RELEASE.to_string());
    tracked.client_item.state = DownloadQueueState::Downloading;
    tracked.client_item.is_scryer_origin = true;
    tracked.client_item.downloaded_bytes = Some(1_000);
    let id = tracked.download_id;

    submissions
        .record_submission(DownloadSubmission {
            download_id: id,
            title_id: title.id.clone(),
            purpose,
            facet: "movie".to_string(),
            download_client_id: Some(config.id.clone()),
            download_client_type: "qbittorrent".to_string(),
            download_client_item_id: ITEM.to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some(RELEASE.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        })
        .await
        .expect("record the grab");
    let grabbed_at = Utc::now().to_rfc3339();
    scopes
        .upsert_acquisition_scope_state(&AcquisitionScopeState {
            id: "standstill-scope".into(),
            title_id: title.id.clone(),
            title_name: None,
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".into(),
            last_search_at: Some(grabbed_at.clone()),
            status: AcquisitionScopeStatus::Grabbed,
            grabbed_release: Some(
                serde_json::json!({
                    "title": RELEASE, "score": 100,
                    "grabbed_at": grabbed_at, "download_id": id,
                })
                .to_string(),
            ),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: grabbed_at.clone(),
            updated_at: grabbed_at,
        })
        .await
        .expect("seed the grabbed scope");

    let mut tracker = TrackedDownloadService::new();
    tracker.insert_for_tests(tracked);
    Fixture {
        app,
        client,
        submissions,
        scopes,
        events,
        client_id: config.id,
        title_id: title.id,
        tracker,
        id,
        start: Instant::now(),
        passes: 0,
    }
}

async fn stalling() -> Fixture {
    fixture(Some(1), crate::DownloadSubmissionPurpose::Standard).await
}

async fn set_setting(app: &AppUseCase, key: &str, value: String) {
    app.services
        .config
        .settings
        .upsert_setting_json(crate::SETTINGS_SCOPE_SYSTEM, key, None, value, "test", None)
        .await
        .expect("store the setting");
}

impl Fixture {
    /// One pass that lists `ids`, a step after the last one.
    async fn pass_listing(&mut self, ids: &[DownloadId]) {
        let now = self.start + self.passes * STEP;
        self.passes += 1;
        observe_stalled_torrents(&self.app, &mut self.tracker, ids, now).await;
    }

    async fn passes(&mut self, count: u32) {
        for _ in 0..count {
            self.pass_listing(&[self.id]).await;
        }
    }

    fn tracked(&mut self) -> &mut TrackedDownload {
        self.tracker
            .get_mut_by_download_id(self.id)
            .expect("the download is tracked")
    }

    fn has_fired(&mut self) -> bool {
        self.tracked().state == TrackedDownloadState::FailedPending
    }

    /// Stall the download out, record the failure and settle its cleanup.
    async fn fail_and_settle(&mut self) {
        self.passes(ONE_HOUR).await;
        assert!(self.has_fired());
        self.process_failed().await;
        assert_eq!(self.tracked().state, TrackedDownloadState::Failed);
        self.settle().await;
    }

    async fn process_failed(&mut self) {
        let app = self.app.clone();
        crate::failed_download_handler::process_failed(&app, self.tracked()).await;
    }

    /// Store the outcome and clean up, in the order the tracker does.
    async fn settle(&mut self) {
        assert!(
            self.tracker
                .persist_terminal_state_by_download_id(
                    &self.app,
                    self.id,
                    TrackedDownloadState::Failed,
                )
                .await
        );
        crate::app_usecase_integration::finalize_tracked_terminal_state_for_download(
            &self.app,
            &mut self.tracker,
            self.id,
            TrackedDownloadState::Failed,
        )
        .await;
    }

    fn report_seeding(&mut self, seeding: DownloadSeedingSnapshot) {
        self.tracked().client_item.seeding = Some(seeding);
    }

    fn assert_failed_by_the_clock(&mut self) {
        let tracked = self.tracked();
        assert_eq!(tracked.state, TrackedDownloadState::Failed);
        assert!(
            tracked
                .status_messages
                .iter()
                .any(|message| message.kind == TrackedStatusMessageKind::DownloadStalled)
        );
    }

    /// Fail the download on the clock under `goals`, without cleaning it up.
    async fn fail_under(&mut self, goals: crate::PersistedSeedGoals) {
        self.passes(ONE_HOUR).await;
        assert!(self.has_fired());
        self.process_failed().await;
        self.app.services.workflow.download_submissions = goals_repo(ITEM, goals);
    }

    fn has_message(&mut self, kind: TrackedStatusMessageKind) -> bool {
        self.tracked()
            .status_messages
            .iter()
            .any(|message| message.kind == kind)
    }

    /// Settled for good with its entry and data in the client, and the queue
    /// says so.
    async fn assert_kept_for_good(&mut self, what: &str) {
        assert!(
            self.client.deleted_requests.lock().await.is_empty(),
            "{what}"
        );
        self.assert_failed_by_the_clock();
        assert!(self.tracked().retained_in_client_after_cleanup, "{what}");
        assert!(
            !self.has_message(TrackedStatusMessageKind::SeedingHold),
            "{what}: an unfinished torrent has no seeding goal to wait for"
        );
        let stalled = TrackedDownloadQueueMetadata::from(&*self.tracked())
            .stalled
            .expect("the queue explains the download");
        assert_eq!(
            stalled.code().code(),
            "DOWNLOAD_FAILURE_STALLED_ENTRY_KEPT",
            "{what}"
        );
    }

    async fn scope_status(&self) -> AcquisitionScopeStatus {
        self.scopes
            .list_acquisition_scope_states_for_title_ids(std::slice::from_ref(&self.title_id))
            .await
            .expect("read the scope")
            .remove(0)
            .status
    }

    async fn failure_codes(&self) -> Vec<Option<String>> {
        self.events
            .events
            .lock()
            .await
            .iter()
            .filter_map(|event| match &event.payload {
                scryer_domain::DomainEventPayload::DownloadFailed(data) => {
                    Some(data.reason_code.clone())
                }
                _ => None,
            })
            .collect()
    }
}

/// What the client answers once it would let the torrent go.
fn releasable() -> DownloadSeedingSnapshot {
    DownloadSeedingSnapshot {
        can_remove: Some(true),
        ..DownloadSeedingSnapshot::default()
    }
}

#[tokio::test]
async fn a_stalled_torrent_is_blocklisted_and_its_scope_searched_again() {
    let mut fixture = stalling().await;
    fixture.passes(ONE_HOUR - 1).await;
    assert!(!fixture.has_fired(), "fifty minutes is not an hour");
    fixture.passes(1).await;
    assert!(fixture.has_fired());
    assert_eq!(
        fixture.tracked().status,
        scryer_domain::TrackedDownloadStatus::Error
    );

    fixture.process_failed().await;

    fixture.assert_failed_by_the_clock();
    let blocklist = fixture
        .app
        .services
        .workflow
        .blocklist_repo
        .list_for_title(&fixture.title_id, 10)
        .await
        .expect("read the blocklist");
    assert_eq!(blocklist.len(), 1);
    assert_eq!(
        blocklist[0].reason.as_deref(),
        Some("download stalled: no progress for 1 h")
    );
    assert_eq!(fixture.scope_status().await, AcquisitionScopeStatus::Wanted);
    assert_eq!(
        fixture.failure_codes().await,
        vec![Some("DOWNLOAD_FAILURE_STALLED".to_string())]
    );
}

#[tokio::test]
async fn an_operators_own_grab_is_recorded_without_a_replacement() {
    let mut fixture = fixture(Some(1), crate::DownloadSubmissionPurpose::OperatorQueued).await;
    fixture.passes(ONE_HOUR).await;
    assert!(fixture.has_fired());

    fixture.process_failed().await;

    fixture.assert_failed_by_the_clock();
    assert_eq!(
        fixture.scope_status().await,
        AcquisitionScopeStatus::Grabbed
    );
}

#[tokio::test]
async fn downloads_the_clock_does_not_count_never_fail() {
    type Change = fn(&mut TrackedDownload);
    let changes: [(&str, Change); 6] = [
        ("a torrent Scryer did not grab", |td| {
            td.client_item.is_scryer_origin = false;
        }),
        ("a Usenet client", |td| td.client_type = "nzbget".into()),
        ("a job recorded as Usenet", |td| {
            td.job_protocol = crate::tracked_downloads::DownloadJobProtocol::Usenet;
        }),
        ("a client that reports no byte count", |td| {
            td.client_item.downloaded_bytes = None;
        }),
        ("a torrent with nothing left to download", |td| {
            td.client_item.size_bytes = Some(1_000);
            td.client_item.progress_percent = 0;
        }),
        ("a complete torrent that reports only its progress", |td| {
            td.client_item.size_bytes = Some(1_000);
            td.client_item.downloaded_bytes = None;
            td.client_item.progress_percent = 100;
        }),
    ];
    for (what, change) in changes {
        let mut fixture = stalling().await;
        change(fixture.tracked());
        fixture.passes(ONE_HOUR * 3).await;
        assert!(!fixture.has_fired(), "{what}");
        assert!(fixture.submissions.stall_writes.lock().await.is_empty());
    }
}

#[tokio::test]
async fn nothing_fails_while_recovery_is_off_or_the_facet_is_disabled() {
    let mut off = fixture(None, crate::DownloadSubmissionPurpose::Standard).await;
    off.passes(ONE_HOUR * 30).await;
    assert!(!off.has_fired());

    let mut disabled = stalling().await;
    set_disabled_facets(&disabled.app, &[MediaFacet::Movie]).await;
    disabled.passes(ONE_HOUR * 3).await;
    assert!(!disabled.has_fired());
}

#[tokio::test]
async fn every_other_client_state_starts_the_clock_over() {
    for state in [
        DownloadQueueState::Queued,
        DownloadQueueState::Paused,
        DownloadQueueState::Completed,
        DownloadQueueState::ImportPending,
        DownloadQueueState::Failed,
        DownloadQueueState::Verifying,
        DownloadQueueState::Repairing,
        DownloadQueueState::Extracting,
        DownloadQueueState::Warning,
    ] {
        let mut fixture = stalling().await;
        fixture.passes(ONE_HOUR - 1).await;
        fixture.tracked().client_item.state = state;
        fixture.passes(1).await;
        fixture.tracked().client_item.state = DownloadQueueState::Downloading;
        fixture.passes(ONE_HOUR - 1).await;
        assert!(!fixture.has_fired(), "{state:?} did not reset the clock");
        fixture.passes(1).await;
        assert!(fixture.has_fired(), "{state:?}: a full hour followed");
    }
}

#[tokio::test]
async fn a_client_that_does_not_answer_is_not_a_stall() {
    let mut fixture = stalling().await;
    fixture.passes(2).await;
    for _ in 0..200 {
        fixture.pass_listing(&[]).await;
    }
    // The first listing after the outage adds one step and no more.
    fixture.passes(ONE_HOUR - 3).await;
    assert!(!fixture.has_fired());
    fixture.passes(1).await;
    assert!(fixture.has_fired());
}

#[tokio::test]
async fn a_stall_outlives_a_restart_and_progress_is_never_written() {
    let mut fixture = fixture(Some(2), crate::DownloadSubmissionPurpose::Standard).await;
    for pass in 0..i64::from(ONE_HOUR) * 3 {
        fixture.tracked().client_item.downloaded_bytes = Some(1_000 + pass);
        fixture.passes(1).await;
    }
    assert!(
        fixture.submissions.stall_writes.lock().await.is_empty(),
        "a torrent that moves writes nothing"
    );

    // The last pass above is the first of this standstill.
    fixture.passes(ONE_HOUR - 1).await;
    assert_eq!(fixture.submissions.stall_writes.lock().await.len(), 1);

    let row = fixture.tracked().clone();
    fixture.tracker = TrackedDownloadService::new();
    fixture.tracker.insert_for_tests(row);
    fixture.passes(ONE_HOUR - 1).await;
    assert!(!fixture.has_fired());
    fixture.passes(1).await;
    assert!(fixture.has_fired(), "the first hour was kept");
}

#[tokio::test]
async fn a_torrent_that_moves_again_clears_its_record_once() {
    let mut fixture = fixture(Some(2), crate::DownloadSubmissionPurpose::Standard).await;
    fixture.passes(ONE_HOUR).await;
    fixture.tracked().client_item.downloaded_bytes = Some(2_000);
    fixture.passes(3).await;

    let writes = fixture.submissions.stall_writes.lock().await;
    assert_eq!(writes.len(), 2, "{writes:?}");
    assert!(writes[0].1.is_some());
    assert_eq!(writes[1], (fixture.id, None));
}

/// A client says `can_remove` about a finished torrent, so its verdict on one
/// that never finished does not matter, and neither does one that cannot say
/// whether the torrent is private.
#[tokio::test]
async fn remove_failed_takes_the_unfinished_torrent_and_its_data_and_nothing_else() {
    for (can_remove, is_private) in [
        (None, None),
        (Some(false), None),
        (Some(false), Some(false)),
        (Some(true), None),
    ] {
        let what = format!("can_remove {can_remove:?}, is_private {is_private:?}");
        let mut fixture = stalling().await;
        fixture.report_seeding(DownloadSeedingSnapshot {
            can_remove,
            is_private,
            can_move_files: Some(false),
            ..DownloadSeedingSnapshot::default()
        });
        let mut neighbour = fixture.tracked().clone();
        neighbour.download_id = DownloadId::new();
        neighbour.id = crate::tracked_downloads::tracked_download_id(
            Some(&fixture.client_id),
            "qbittorrent",
            "neighbour-torrent",
        );
        neighbour.client_item.download_client_item_id = "neighbour-torrent".to_string();
        neighbour.client_item.is_scryer_origin = false;
        let neighbour = fixture.tracker.insert_for_tests(neighbour);
        for _ in 0..ONE_HOUR {
            fixture.pass_listing(&[fixture.id, neighbour]).await;
        }
        assert!(fixture.has_fired());

        fixture.process_failed().await;
        fixture.settle().await;

        assert_eq!(
            fixture.client.deleted_requests.lock().await.clone(),
            vec![(
                Some(fixture.client_id.clone()),
                None,
                ITEM.to_string(),
                true,
                true
            )],
            "{what}"
        );
        assert!(
            fixture.tracker.get_by_download_id(fixture.id).is_none(),
            "{what}: a removed download is settled"
        );
        assert_eq!(
            fixture
                .tracker
                .get_by_download_id(neighbour)
                .expect("the neighbour stays tracked")
                .state,
            TrackedDownloadState::Downloading
        );
    }
}

/// Known data still missing, or a size nobody knows yet, is a torrent that can
/// stall and that has nothing worth keeping.
#[tokio::test]
async fn a_torrent_with_data_missing_or_no_known_size_stalls_and_is_removed() {
    for (what, bytes_done, size, progress) in [
        ("12% done", 120, Some(1_000), 12),
        ("nearly done, shown as 100%", 996, Some(1_000), 100),
        ("data fetched twice", 1_300, Some(1_000), 99),
        ("metadata only, no size", 0, None, 0),
        ("metadata only, size zero", 0, Some(0), 0),
    ] {
        let mut fixture = stalling().await;
        let item = &mut fixture.tracked().client_item;
        item.downloaded_bytes = Some(bytes_done);
        item.size_bytes = size;
        item.progress_percent = progress;

        fixture.passes(ONE_HOUR).await;
        assert!(fixture.has_fired(), "{what}");
        fixture.process_failed().await;
        fixture.settle().await;

        assert_eq!(
            fixture.client.deleted_requests.lock().await.clone(),
            vec![(
                Some(fixture.client_id.clone()),
                None,
                ITEM.to_string(),
                true,
                true
            )],
            "{what}"
        );
    }
}

/// Goals describe seeding, which an unfinished torrent never started: an unmet
/// one, and what to do once it is met, keep nothing.
#[tokio::test]
async fn seeding_goals_do_not_keep_an_unfinished_torrent() {
    let mut fixture = stalling().await;
    fixture
        .fail_under(crate::PersistedSeedGoals {
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::Keep),
            post_import_tracking: scryer_domain::PostImportTracking::HandOff,
            ..persisted_goals(false)
        })
        .await;

    fixture.settle().await;

    assert_eq!(fixture.client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
async fn without_remove_failed_the_client_is_asked_nothing() {
    let mut fixture = stalling().await;
    let user = User::new_admin("admin");
    set_download_client_cleanup_routing(
        &fixture.app,
        &user,
        "movie",
        &fixture.client_id,
        true,
        false,
    )
    .await;

    fixture.fail_and_settle().await;

    assert!(fixture.client.deleted_requests.lock().await.is_empty());
    fixture.assert_failed_by_the_clock();
}

#[tokio::test]
async fn a_profile_that_never_removes_keeps_an_unfinished_torrent_for_good() {
    for can_remove in [None, Some(false), Some(true)] {
        let mut fixture = stalling().await;
        fixture.report_seeding(DownloadSeedingSnapshot {
            can_remove,
            ..DownloadSeedingSnapshot::default()
        });
        fixture.fail_under(persisted_goals(true)).await;

        fixture.settle().await;

        fixture
            .assert_kept_for_good(&format!("can_remove {can_remove:?}"))
            .await;
    }
}

#[tokio::test]
async fn a_torrent_its_client_reports_as_private_is_kept_for_good() {
    let already_met = crate::PersistedSeedGoals {
        seed_goal_ratio: Some(0.0),
        ..persisted_goals(false)
    };
    for goals in [None, Some(already_met)] {
        let what = format!("goals {goals:?}");
        let mut fixture = stalling().await;
        fixture.report_seeding(DownloadSeedingSnapshot {
            is_private: Some(true),
            ..releasable()
        });
        match goals {
            Some(goals) => {
                fixture.fail_under(goals).await;
                fixture.settle().await;
            }
            None => fixture.fail_and_settle().await,
        }

        fixture.assert_kept_for_good(&what).await;
    }
}

#[tokio::test]
async fn a_kept_torrent_is_not_cleaned_up_again_after_a_restart() {
    let mut fixture = stalling().await;
    let token = fixture.id.to_wire();
    fixture.tracked().client_item.download_id = Some(token);
    fixture.report_seeding(DownloadSeedingSnapshot {
        is_private: Some(true),
        ..DownloadSeedingSnapshot::default()
    });
    fixture.fail_and_settle().await;

    // The stored settlement answers, even once the client would let it go.
    fixture
        .submissions
        .settled_cleanup
        .lock()
        .await
        .insert(fixture.id, "stalled_entry_kept".to_string());
    let mut listed = fixture.tracked().client_item.clone();
    listed.seeding = Some(releasable());
    fixture.tracker = TrackedDownloadService::new();
    let app = fixture.app.clone();
    fixture
        .tracker
        .track(&app, listed)
        .await
        .expect("the client still lists the torrent");
    crate::app_usecase_integration::finalize_tracked_terminal_state_for_download(
        &app,
        &mut fixture.tracker,
        fixture.id,
        TrackedDownloadState::Failed,
    )
    .await;

    fixture.assert_kept_for_good("after a restart").await;
}

#[tokio::test]
async fn a_torrent_blackhole_entry_is_never_removed() {
    for state in [
        DownloadQueueState::Downloading,
        DownloadQueueState::Completed,
    ] {
        let mut fixture = stalling().await;
        fixture.passes(ONE_HOUR).await;
        fixture.process_failed().await;
        fixture.tracked().client_type = "torrent-blackhole".to_string();
        fixture.tracked().client_item.client_type = "torrent-blackhole".to_string();
        fixture.tracked().client_item.state = state;

        fixture.settle().await;

        assert!(
            fixture.client.deleted_requests.lock().await.is_empty(),
            "{state:?}"
        );
        fixture.assert_failed_by_the_clock();
        assert!(
            fixture.tracked().retained_in_client_after_cleanup,
            "{state:?}: settled, not retried"
        );
    }
}

/// Every sign that the data is complete puts the torrent under the rules of a
/// finished one, which wait for the client's verdict.
#[tokio::test]
async fn a_torrent_that_finished_is_not_removed_as_an_unfinished_one() {
    type Finish = fn(&mut TrackedDownload);
    fn seeding(td: &mut TrackedDownload) -> &mut DownloadSeedingSnapshot {
        td.client_item.seeding.get_or_insert_default()
    }
    let signs: [(&str, Finish); 5] = [
        ("the client lists it as completed", |td| {
            td.client_item.state = DownloadQueueState::Completed;
        }),
        ("nothing is left to download", |td| {
            td.client_item.size_bytes = Some(1_000);
        }),
        ("the client says its data is complete", |td| {
            seeding(td).can_move_files = Some(true);
        }),
        ("the client reports when it completed", |td| {
            seeding(td).completed_at = Some("2026-01-02T03:04:05Z".to_string());
        }),
        ("the client seeded it", |td| seeding(td).torrent_gone = true),
    ];
    for (what, finish) in signs {
        for can_remove in [None, Some(false)] {
            let mut fixture = stalling().await;
            fixture.passes(ONE_HOUR).await;
            fixture.process_failed().await;
            finish(fixture.tracked());
            seeding(fixture.tracked()).can_remove = can_remove;

            fixture.settle().await;

            assert!(
                fixture.client.deleted_requests.lock().await.is_empty(),
                "{what}, can_remove {can_remove:?}"
            );
            fixture.assert_failed_by_the_clock();
            assert!(fixture.has_message(TrackedStatusMessageKind::SeedingHold));
            assert!(!fixture.has_message(TrackedStatusMessageKind::StalledEntryKept));
        }

        let mut released = stalling().await;
        released.passes(ONE_HOUR).await;
        released.process_failed().await;
        finish(released.tracked());
        seeding(released.tracked()).can_remove = Some(true);
        released.settle().await;
        assert_eq!(
            released.client.deleted_requests.lock().await.len(),
            1,
            "{what}: the client let it go"
        );
    }
}

/// The durable cleanup reads the client again, so a torrent that finished
/// after it was failed is judged by what the client says now.
#[tokio::test]
async fn cleanup_judges_the_torrent_by_a_fresh_reading_of_the_client() {
    for finished in [false, true] {
        let mut fixture = stalling().await;
        let token = fixture.id.to_wire();
        fixture.tracked().client_item.download_id = Some(token);
        fixture.passes(ONE_HOUR).await;
        fixture.process_failed().await;
        assert!(
            fixture
                .tracker
                .persist_terminal_state_by_download_id(
                    &fixture.app,
                    fixture.id,
                    TrackedDownloadState::Failed,
                )
                .await
        );
        let record = cleanup_record_for(fixture.tracked());
        let mut listed = fixture.tracked().client_item.clone();
        if finished {
            listed.state = DownloadQueueState::Completed;
        }
        fixture.client.history_items.lock().await.push(listed);

        let (_, _, cleanup) = run_claimed_download_cleanup(&fixture.app, record, None)
            .await
            .expect("the cleanup ran");

        let deleted = fixture.client.deleted_requests.lock().await.len();
        if finished {
            assert_eq!(cleanup, TerminalDownloadCleanupOutcome::HeldForSeeding);
            assert_eq!(deleted, 0);
        } else {
            assert_eq!(cleanup, TerminalDownloadCleanupOutcome::Removed);
            assert_eq!(deleted, 1);
        }
    }
}

/// Goals that cannot be read may say to keep the torrent, so nothing goes
/// until they are read.
#[tokio::test]
async fn unreadable_goals_keep_the_torrent_until_they_are_read() {
    let mut fixture = stalling().await;
    fixture.passes(ONE_HOUR).await;
    fixture.process_failed().await;
    let repository = goals_repo(ITEM, persisted_goals(false));
    repository
        .identity_fails
        .store(true, std::sync::atomic::Ordering::SeqCst);
    fixture.app.services.workflow.download_submissions = repository.clone();

    fixture.settle().await;

    assert!(fixture.client.deleted_requests.lock().await.is_empty());
    assert!(!fixture.tracked().retained_in_client_after_cleanup);
    assert!(!fixture.has_message(TrackedStatusMessageKind::SeedingHold));
    fixture.assert_failed_by_the_clock();

    repository
        .identity_fails
        .store(false, std::sync::atomic::Ordering::SeqCst);
    fixture.settle().await;
    assert_eq!(fixture.client.deleted_requests.lock().await.len(), 1);
}

/// A failure the client reported still needs the client to release the
/// torrent, however little of it was downloaded.
#[tokio::test]
async fn a_failure_the_client_reported_still_needs_its_verdict() {
    for (can_remove, removals) in [(None, 0), (Some(false), 0), (Some(true), 1)] {
        let mut fixture = stalling().await;
        fixture.report_seeding(DownloadSeedingSnapshot {
            can_remove,
            ..DownloadSeedingSnapshot::default()
        });
        fixture.tracked().state = TrackedDownloadState::FailedPending;
        fixture.tracked().client_item.state = DownloadQueueState::Failed;
        fixture.process_failed().await;
        assert_eq!(fixture.tracked().state, TrackedDownloadState::Failed);

        fixture.settle().await;

        assert_eq!(
            fixture.client.deleted_requests.lock().await.len(),
            removals,
            "{can_remove:?}"
        );
        if removals == 0 {
            assert!(!fixture.has_message(TrackedStatusMessageKind::StalledEntryKept));
            assert!(!fixture.has_message(TrackedStatusMessageKind::SeedingHold));
        }
    }
}

#[tokio::test]
async fn a_refused_removal_leaves_the_failure_in_place_and_is_retried() {
    let mut fixture = stalling().await;
    fixture
        .client
        .set_delete_error(Some("synthetic refusal"))
        .await;
    fixture.fail_and_settle().await;
    assert!(fixture.client.deleted_requests.lock().await.is_empty());
    fixture.assert_failed_by_the_clock();
    assert!(!fixture.has_message(TrackedStatusMessageKind::StalledEntryKept));

    fixture.client.set_delete_error(None).await;
    fixture.settle().await;
    assert_eq!(fixture.client.deleted_requests.lock().await.len(), 1);
}

#[tokio::test]
async fn a_recorded_stall_is_still_a_stall_after_a_restart() {
    let mut fixture = stalling().await;
    let token = fixture.id.to_wire();
    fixture.tracked().client_item.download_id = Some(token);
    // The client refuses the removal, so the torrent is still there to track.
    fixture.client.set_delete_error(Some("refused")).await;
    fixture.fail_and_settle().await;
    fixture.assert_failed_by_the_clock();

    let listed = fixture.tracked().client_item.clone();
    fixture.tracker = TrackedDownloadService::new();
    let app = fixture.app.clone();
    fixture
        .tracker
        .track(&app, listed)
        .await
        .expect("the client still lists the torrent");

    fixture.assert_failed_by_the_clock();
    assert!(
        !fixture.tracked().burned_by_import_gate,
        "no import refused it, so it keeps following \"Remove failed\""
    );
}
