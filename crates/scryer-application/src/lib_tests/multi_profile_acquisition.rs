//! Acquisition for a title that keeps more than one quality profile: each
//! profile is wanted, searched, judged and grabbed on its own. These tests
//! stop at the submission.

use super::*;
use crate::null_repositories::InMemoryQualityProfileSlotRepository;
use crate::ports::QualityProfileSlotRepository;
use scryer_domain::{LibraryProfileSlot, ProfileSlot, ProfileSlotPlacement};

const RELEASE: &str = "Synthetic.Profile.Harbor.2024.1080p.WEB-DL-GRP";

struct MultiProfileFixture {
    app: AppUseCase,
    title: Title,
    wanted: Arc<TrackingAcquisitionScopeStateRepo>,
    submissions: Arc<TrackingDownloadSubmissionRepo>,
    download_client: Arc<StubDownloadClient>,
    indexer: FixedReleaseIndexerClient,
    added: Option<ProfileSlot>,
    user: User,
    media_files: Arc<MockMediaFileRepo>,
    pending: Arc<TrackingPendingReleaseRepo>,
    slots: Arc<InMemoryQualityProfileSlotRepository>,
}

/// A movie under the main profile `p720`, and when `with_added_profile`, the
/// library adds `p1080` beside it. Every key of the title is wanted.
async fn multi_profile_fixture(with_added_profile: bool) -> MultiProfileFixture {
    multi_profile_fixture_with_main(with_added_profile, "p720").await
}

/// [`multi_profile_fixture`] with `main_profile_id` as the main profile; an
/// id missing from the catalog makes main's profile fail to resolve.
async fn multi_profile_fixture_with_main(
    with_added_profile: bool,
    main_profile_id: &str,
) -> MultiProfileFixture {
    multi_profile_fixture_with_profiles(
        with_added_profile,
        main_profile_id,
        vec![
            cutoff_projection_test_profile("p720", "720P"),
            cutoff_projection_test_profile("p1080", "1080P"),
            cutoff_projection_test_profile("p720-swap", "720P"),
        ],
    )
    .await
}

/// [`multi_profile_fixture_with_main`] over its own profile catalog.
async fn multi_profile_fixture_with_profiles(
    with_added_profile: bool,
    main_profile_id: &str,
    profiles: Vec<QualityProfile>,
) -> MultiProfileFixture {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &format!("{main_profile_id:?}"),
        )
        .await;
    if with_added_profile {
        // A same-folder added profile can only be switched on under a
        // template that names it.
        settings
            .set_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_KEY,
                MediaFacet::Movie.as_str(),
                &format!("{PROFILE_NAMING_MOVIE_TEMPLATE:?}"),
            )
            .await;
    }
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles.set_profiles(profiles).await;
    let indexer = FixedReleaseIndexerClient::new(RELEASE)
        .with_fired_indexers(["acquisition-indexer"])
        .stamping_fired_indexer();
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let download_client = Arc::new(StubDownloadClient::default());
    let pending = Arc::new(TrackingPendingReleaseRepo::default());
    let (app, user, _, repos) = bootstrap_acquisition_tracking_with_profiles(
        download_client.clone(),
        submissions.clone(),
        pending.clone(),
        wanted.clone(),
        Arc::new(indexer.clone()),
        settings,
        quality_profiles,
    );
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    let app =
        app.with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Profile Harbor".into(),
                sort_title: Some("Synthetic Profile Harbor".into()),
                slug: Some("synthetic-profile-harbor".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".to_string()),
                min_availability: Some("announced".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    wanted
        .remember_title_facet(&title.id, MediaFacet::Movie)
        .await;
    slots.place_title(&title.id, &title.library_id);
    let added = if with_added_profile {
        let key = ProfileSlot::parse_added("q00000000000000a1").expect("generated form");
        slots
            .upsert_library_profile_slot(&LibraryProfileSlot {
                library_id: title.library_id.clone(),
                profile_slot: key.clone(),
                quality_profile_id: "p1080".to_string(),
                position: 0,
                placement: ProfileSlotPlacement::SameFolder,
            })
            .await
            .expect("add the profile");
        Some(key)
    } else {
        None
    };
    let keys = std::iter::once(ProfileSlot::main()).chain(added.clone());
    for key in keys {
        wanted
            .upsert_acquisition_scope_state(&movie_wanted_row(&title, key))
            .await
            .expect("seed wanted scope");
    }
    MultiProfileFixture {
        app,
        title,
        wanted,
        submissions,
        download_client,
        indexer,
        added,
        user,
        media_files: repos.media_files,
        pending,
        slots,
    }
}

fn movie_wanted_row(title: &Title, profile_slot: ProfileSlot) -> AcquisitionScopeState {
    AcquisitionScopeState {
        id: Id::new().0,
        title_id: title.id.clone(),
        title_name: Some(title.name.clone()),
        title_slug: title.slug.clone(),
        title_facet: Some("movie".to_string()),
        library_id: Some(title.library_id.clone()),
        library_name: None,
        library_slug: None,
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        season_number: None,
        episode_number: None,
        media_type: "movie".to_string(),
        last_search_at: None,
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        landed_bar: None,
        latest_release_decision: None,
        mismatch_recovery_eligible: false,
        profile_slot,
        created_at: Utc::now().to_rfc3339(),
        updated_at: Utc::now().to_rfc3339(),
    }
}

fn row_for<'a>(
    rows: &'a [AcquisitionScopeState],
    profile_slot: &ProfileSlot,
) -> &'a AcquisitionScopeState {
    rows.iter()
        .find(|row| row.profile_slot == *profile_slot)
        .unwrap_or_else(|| panic!("no wanted row for key {profile_slot:?}: {rows:?}"))
}

#[tokio::test]
async fn main_and_an_added_profile_are_wanted_searched_and_decided_apart() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");

    fixture.app.run_background_acquisition_cycle_once().await;

    // One wanted row per key, and one indexer query for the scope: the added
    // profile judges the answer the main one's search already holds.
    let rows = fixture.wanted.store.lock().await.clone();
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(
        fixture.indexer.requested_indexer_id_sets().await.len(),
        1,
        "the second key reuses the scope's indexer answer"
    );

    // The main profile grabbed the release, under its own key.
    let main = row_for(&rows, &ProfileSlot::main());
    assert_eq!(main.status, AcquisitionScopeStatus::Grabbed, "{main:?}");
    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert_eq!(submissions[0].profile_slot, ProfileSlot::main());
    assert_eq!(submissions[0].source_title.as_deref(), Some(RELEASE));

    // The added profile is still wanted: the same release is not fetched a
    // second time for it, and its decision says why.
    let added_row = row_for(&rows, &added);
    assert_eq!(
        added_row.status,
        AcquisitionScopeStatus::Wanted,
        "{added_row:?}"
    );
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    let added_decisions = decisions
        .iter()
        .filter(|decision| decision.wanted_item_id == added_row.id)
        .collect::<Vec<_>>();
    assert_eq!(added_decisions.len(), 1, "{decisions:?} {added_row:?}");
    assert_eq!(
        added_decisions[0].decision_code,
        crate::acquisition_release_search::ReleaseAutoDecisionCode::HeldForOtherProfile.as_str(),
        "the decision says the release is held for another profile: {:?}",
        added_decisions[0]
    );
    assert!(
        decisions
            .iter()
            .any(|decision| decision.wanted_item_id == main.id),
        "the main row has its own decision: {decisions:?}"
    );
}

#[tokio::test]
async fn a_title_without_added_profiles_searches_and_grabs_as_before() {
    let fixture = multi_profile_fixture(false).await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let rows = fixture.wanted.store.lock().await.clone();
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].profile_slot.is_main());
    assert_eq!(rows[0].status, AcquisitionScopeStatus::Grabbed);
    assert_eq!(fixture.indexer.requested_indexer_id_sets().await.len(), 1);
    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert!(submissions[0].profile_slot.is_main());
    // The main scope keeps the coverage key it always had.
    let subject = fixture
        .app
        .resolve_release_search_subject_for_title(&fixture.title)
        .await
        .expect("subject");
    assert!(subject.profile_slot.is_main());
}

#[tokio::test]
async fn each_profile_judges_its_cutoff_by_its_own_files_only() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    // One 1080p primary filed under the added profile.
    let file = crate::MediaFileCutoffSummary {
        id: "file-added".to_string(),
        file_path: "/synthetic/added/Synthetic.Profile.Harbor.2024.1080p.mkv".to_string(),
        original_file_path: None,
        scene_name: None,
        grabbed_release_title: None,
        episode_id: None,
        series_movie_link_ids: Vec::new(),
        quality_label: Some("1080p".to_string()),
        resolution: Some("1080p".to_string()),
        created_at: Utc::now().to_rfc3339(),
        profile_slot: added.clone(),
    };
    let files = [file];

    let added_context = fixture
        .app
        .resolve_upgrade_context_for_scope_in_slot(
            &fixture.title,
            Some("movie"),
            &files,
            &crate::acquisition::decision_helpers::CutoffScope::Title,
            &added,
            None,
        )
        .await
        .expect("added profile context");
    assert_eq!(added_context.profile.id, "p1080");
    assert!(
        added_context.cutoff_reached,
        "the added profile's own file reaches its cutoff"
    );

    let main_context = fixture
        .app
        .resolve_upgrade_context_for_scope_in_slot(
            &fixture.title,
            Some("movie"),
            &files,
            &crate::acquisition::decision_helpers::CutoffScope::Title,
            &ProfileSlot::main(),
            None,
        )
        .await
        .expect("main profile context");
    assert_eq!(main_context.profile.id, "p720");
    assert!(
        !main_context.cutoff_reached,
        "a file of another profile never satisfies the main one"
    );
}

#[tokio::test]
async fn an_operator_grab_for_an_unknown_added_profile_is_refused() {
    let fixture = multi_profile_fixture(false).await;
    let stray = ProfileSlot::parse_added("q00000000000000ff").expect("generated form");
    let error = fixture
        .app
        .ensure_title_profile_slot_exists(&fixture.title, &stray)
        .await
        .expect_err("the title has no such profile");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code())
    );
    fixture
        .app
        .ensure_title_profile_slot_exists(&fixture.title, &ProfileSlot::main())
        .await
        .expect("the main profile always exists");
}

/// A download for `profile_slot` that the client is running now.
async fn seed_running_download(
    fixture: &MultiProfileFixture,
    profile_slot: ProfileSlot,
    job_id: &str,
    release: &str,
) {
    fixture
        .submissions
        .record_submission(DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: fixture.title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: "movie".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: job_id.to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: Some(DownloadSourceKind::NzbUrl),
            source_title: Some(release.to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Title,
            release_listing_json: None,
            profile_slot,
        })
        .await
        .expect("record submission");
    fixture
        .download_client
        .queue_items
        .lock()
        .await
        .push(queue_history_fixture_item(
            job_id,
            DownloadQueueState::Downloading,
            0,
        ));
}

#[tokio::test]
async fn a_running_main_download_neither_blocks_nor_is_replaced_by_an_added_profile_grab() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    // Main already has a different release downloading, and its row says so.
    seed_running_download(
        &fixture,
        ProfileSlot::main(),
        "main-job",
        "Synthetic.Profile.Harbor.2024.720p.WEB-DL-OTHER",
    )
    .await;
    {
        let mut rows = fixture.wanted.store.lock().await;
        let main = rows
            .iter_mut()
            .find(|row| row.profile_slot.is_main())
            .expect("main row");
        main.status = AcquisitionScopeStatus::Grabbed;
    }
    let main_before = row_for(&fixture.wanted.store.lock().await, &ProfileSlot::main()).clone();

    fixture.app.run_background_acquisition_cycle_once().await;

    // The added profile grabbed its own release beside main's download.
    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 2, "{submissions:?}");
    let added_submission = submissions
        .iter()
        .find(|submission| submission.profile_slot == added)
        .expect("the added profile's grab");
    assert_eq!(added_submission.source_title.as_deref(), Some(RELEASE));
    let rows = fixture.wanted.store.lock().await.clone();
    assert_eq!(
        row_for(&rows, &added).status,
        AcquisitionScopeStatus::Grabbed
    );
    // Main's download and row are untouched.
    assert!(
        submissions.iter().any(
            |submission| submission.download_client_item_id == "main-job"
                && submission.profile_slot.is_main()
        ),
        "{submissions:?}"
    );
    assert!(
        fixture
            .download_client
            .deleted_items
            .lock()
            .await
            .is_empty(),
        "main's download was not cancelled"
    );
    let main_after = row_for(&rows, &ProfileSlot::main());
    assert_eq!(main_after.status, main_before.status);
    assert_eq!(main_after.id, main_before.id);
}

/// The release main is still downloading is held for main, not "already
/// active" for the added profile, which stays wanted for a release of its own.
#[tokio::test]
async fn a_release_main_is_still_downloading_is_held_for_main() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    seed_running_download(&fixture, ProfileSlot::main(), "main-job", RELEASE).await;
    fixture
        .download_client
        .queue_items
        .lock()
        .await
        .iter_mut()
        .find(|item| item.id == "main-job")
        .expect("main's queue item")
        .title_name = RELEASE.to_string();
    {
        let mut rows = fixture.wanted.store.lock().await;
        let main = rows
            .iter_mut()
            .find(|row| row.profile_slot.is_main())
            .expect("main row");
        main.status = AcquisitionScopeStatus::Grabbed;
    }

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(
        submissions.len(),
        1,
        "nothing is fetched again: {submissions:?}"
    );
    let rows = fixture.wanted.store.lock().await.clone();
    let added_row = row_for(&rows, &added);
    assert_eq!(added_row.status, AcquisitionScopeStatus::Wanted);
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    let added_codes = decisions
        .iter()
        .filter(|decision| decision.wanted_item_id == added_row.id)
        .map(|decision| decision.decision_code.as_str())
        .collect::<Vec<_>>();
    assert_eq!(
        added_codes,
        vec![held_for_other_profile()],
        "the added profile's decision names the hold: {decisions:?}"
    );
}

#[tokio::test]
async fn a_main_grab_that_replaces_early_leaves_an_added_profile_download_running() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    seed_running_download(
        &fixture,
        added.clone(),
        "added-job",
        "Synthetic.Profile.Harbor.2024.2160p.WEB-DL-OTHER",
    )
    .await;

    let outcome = fixture
        .app
        .queue_existing_title_download(
            &fixture.user,
            &fixture.title.id,
            QueuedReleaseSelection {
                indexer_id: None,
                source_hint: Some("https://example.invalid/main.nzb".to_string()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some(RELEASE.to_string()),
                source_password: None,
                info_hash_hint: None,
                size_bytes: None,
                seeders: None,
            },
            SubmissionScope::Title,
            SubmissionConflictPolicy::ReplaceEarly,
        )
        .await
        .expect("main grab");
    assert!(
        matches!(outcome, QueueDownloadOutcome::Queued(_)),
        "the added profile's download does not block main"
    );
    assert!(
        fixture
            .download_client
            .deleted_items
            .lock()
            .await
            .is_empty(),
        "the added profile's download was not cancelled"
    );
    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 2, "{submissions:?}");
    assert!(submissions.iter().any(|submission| {
        submission.download_client_item_id == "added-job" && submission.profile_slot == added
    }));
    let rows = fixture.wanted.store.lock().await.clone();
    assert_eq!(
        row_for(&rows, &added).status,
        AcquisitionScopeStatus::Wanted,
        "the added profile's row is not reset by main's grab"
    );
}

#[tokio::test]
async fn a_main_grab_that_replaces_early_still_replaces_main_own_download() {
    let fixture = multi_profile_fixture(true).await;
    seed_running_download(
        &fixture,
        ProfileSlot::main(),
        "main-old-job",
        "Synthetic.Profile.Harbor.2024.720p.WEB-DL-OTHER",
    )
    .await;

    fixture
        .app
        .queue_existing_title_download(
            &fixture.user,
            &fixture.title.id,
            QueuedReleaseSelection {
                indexer_id: None,
                source_hint: Some("https://example.invalid/main.nzb".to_string()),
                source_kind: Some(DownloadSourceKind::NzbUrl),
                source_title: Some(RELEASE.to_string()),
                source_password: None,
                info_hash_hint: None,
                size_bytes: None,
                seeders: None,
            },
            SubmissionScope::Title,
            SubmissionConflictPolicy::ReplaceEarly,
        )
        .await
        .expect("main grab");
    assert_eq!(
        fixture
            .download_client
            .deleted_items
            .lock()
            .await
            .as_slice(),
        &[("main-old-job".to_string(), false)]
    );
}

#[tokio::test]
async fn a_release_kept_as_a_file_of_main_is_not_grabbed_again_for_an_added_profile() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let files = fixture.media_files.clone();
    // Main already imported the release the indexer offers, as its primary.
    files
        .insert_media_file(&crate::InsertMediaFileInput {
            title_id: fixture.title.id.clone(),
            file_path: "/synthetic/main/Synthetic.Profile.Harbor.2024.1080p.mkv".into(),
            size_bytes: 1_000,
            quality_label: Some("1080p".into()),
            grabbed_release_title: Some(RELEASE.into()),
            role: crate::MediaFileRole::Primary,
            profile_slot: ProfileSlot::main(),
            ..Default::default()
        })
        .await
        .expect("seed main's file");
    {
        let mut rows = fixture.wanted.store.lock().await;
        let main = rows
            .iter_mut()
            .find(|row| row.profile_slot.is_main())
            .expect("main row");
        main.status = AcquisitionScopeStatus::Completed;
    }

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert!(
        submissions.is_empty(),
        "the release main keeps is not fetched again: {submissions:?}"
    );
    let rows = fixture.wanted.store.lock().await.clone();
    let added_row = row_for(&rows, &added);
    assert_eq!(added_row.status, AcquisitionScopeStatus::Wanted);
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    assert!(
        decisions.iter().any(|decision| {
            decision.wanted_item_id == added_row.id
            && decision.decision_code
                == crate::acquisition_release_search::ReleaseAutoDecisionCode::HeldForOtherProfile
                    .as_str()
        }),
        "the added profile's decision says the release is held: {decisions:?}"
    );
}

#[tokio::test]
async fn the_pending_holds_of_other_profiles_are_read_once_per_title_per_pass() {
    let fixture = multi_profile_fixture(true).await;

    fixture.app.run_background_acquisition_cycle_once().await;

    // Both keys judge the title's releases; the title's pending queue is
    // read for that once, not once per key.
    let reads = fixture
        .pending
        .title_history_reads
        .load(std::sync::atomic::Ordering::SeqCst);
    assert_eq!(reads, 1, "pending reads for the title in one pass");
}

struct SeriesPackFixture {
    app: AppUseCase,
    title: Title,
    added: ProfileSlot,
    episode_ids: Vec<String>,
    submissions: Arc<TrackingDownloadSubmissionRepo>,
    media_files: Arc<MockMediaFileRepo>,
    wanted: Arc<TrackingAcquisitionScopeStateRepo>,
    indexer: Arc<TrackingIndexerClient>,
}

/// A four-episode series whose indexer offers `pack` for its season. Main
/// wants the episodes in `main_wants`, the added profile those in
/// `added_wants` (episode numbers, 1-based).
async fn series_pack_fixture(
    pack: &str,
    main_wants: &[u32],
    added_wants: &[u32],
) -> SeriesPackFixture {
    let in_season_one = |numbers: &[u32]| {
        numbers
            .iter()
            .map(|number| (1, *number))
            .collect::<Vec<_>>()
    };
    series_profiles_fixture(SeriesProfilesSetup {
        name: "Synthetic Profile Reef",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &in_season_one(main_wants),
        added_wants: &in_season_one(added_wants),
        indexer: TrackingIndexerClient::default().with_season_pack_titles([pack.to_string()]),
    })
    .await
}

/// A profile that accepts `tier` releases only.
fn single_tier_profile(id: &str, tier: &str) -> QualityProfile {
    let mut profile = cutoff_projection_test_profile(id, tier);
    profile.criteria.quality_tiers = vec![tier.to_string()];
    profile.criteria.archival_quality = Some(tier.to_string());
    profile
}

/// Every episode of every season, as `(season, episode)` pairs.
fn whole_series(seasons: u32) -> Vec<(u32, u32)> {
    (1..=seasons)
        .flat_map(|season| (1..=4).map(move |episode| (season, episode)))
        .collect()
}

struct SeriesProfilesSetup<'a> {
    name: &'a str,
    main_profile: QualityProfile,
    /// The library's added quality profile, or none for a main-only title.
    added_profile: Option<QualityProfile>,
    /// Seasons of four aired episodes each.
    seasons: u32,
    main_wants: &'a [(u32, u32)],
    added_wants: &'a [(u32, u32)],
    indexer: TrackingIndexerClient,
}

/// A monitored series with main and, optionally, one added quality profile;
/// each profile is wanted for the `(season, episode)` pairs it names.
async fn series_profiles_fixture(setup: SeriesProfilesSetup<'_>) -> SeriesPackFixture {
    series_profiles_fixture_with_alias(setup, None).await
}

/// [`series_profiles_fixture`] for a title that also carries `search_alias`
/// as a search alias, searched as a localized round.
async fn series_profiles_fixture_with_alias(
    setup: SeriesProfilesSetup<'_>,
    search_alias: Option<&str>,
) -> SeriesPackFixture {
    let SeriesProfilesSetup {
        name,
        main_profile,
        added_profile,
        seasons,
        main_wants,
        added_wants,
        indexer,
    } = setup;
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(
            SETTINGS_SCOPE_SYSTEM,
            QUALITY_PROFILE_ID_KEY,
            &format!("\"{}\"", main_profile.id),
        )
        .await;
    let added_profile_id = added_profile.as_ref().map(|profile| profile.id.clone());
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(std::iter::once(main_profile).chain(added_profile).collect())
        .await;
    // Results carry the indexer that answered, as a real response does; a
    // profile reusing another's answers takes them by indexer.
    let indexer = Arc::new(indexer.stamping_indexer_ids());
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (app, user, _, repos) = bootstrap_acquisition_tracking_with_profiles(
        Arc::new(StubDownloadClient::default().with_unique_job_ids()),
        submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted.clone(),
        indexer.clone(),
        settings,
        quality_profiles,
    );
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    let app =
        app.with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: name.into(),
                facet: MediaFacet::Series,
                monitored: true,
                options: scryer_domain::TitleOptions {
                    search_aliases: search_alias.map(str::to_owned).into_iter().collect(),
                    ..Default::default()
                },
                ..Default::default()
            },
        )
        .await
        .expect("create series");
    slots.place_title(&title.id, &title.library_id);
    let added = ProfileSlot::parse_added("q00000000000000b2").expect("generated form");
    if let Some(quality_profile_id) = added_profile_id {
        slots
            .upsert_library_profile_slot(&LibraryProfileSlot {
                library_id: title.library_id.clone(),
                profile_slot: added.clone(),
                quality_profile_id,
                position: 0,
                placement: ProfileSlotPlacement::SameFolder,
            })
            .await
            .expect("add the profile");
    }
    let mut episode_ids = Vec::new();
    for season_number in 1..=seasons {
        let season = app
            .services
            .catalog
            .shows
            .create_collection(Collection {
                id: Id::new().0,
                title_id: title.id.clone(),
                collection_type: CollectionType::Season,
                collection_index: season_number.to_string(),
                label: Some(format!("Season {season_number}")),
                ordered_path: None,
                narrative_order: Some(season_number.to_string()),
                first_episode_number: Some("1".to_string()),
                last_episode_number: Some("4".to_string()),
                monitored: true,
                created_at: Utc::now(),
            })
            .await
            .expect("create season");
        for number in 1..=4u32 {
            let label = format!("S{season_number:02}E{number:02}");
            let episode = app
                .services
                .catalog
                .shows
                .create_episode(Episode {
                    layout: None,
                    id: Id::new().0,
                    title_id: title.id.clone(),
                    collection_id: Some(season.id.clone()),
                    episode_type: scryer_domain::EpisodeType::Standard,
                    episode_number: Some(number.to_string()),
                    season_number: Some(season_number.to_string()),
                    episode_label: Some(label.clone()),
                    title: Some(label),
                    air_date: Some("2024-01-01".to_string()),
                    duration_seconds: Some(1_440),
                    has_multi_audio: false,
                    has_subtitle: false,
                    is_filler: false,
                    is_recap: false,
                    absolute_number: None,
                    contiguous_absolute_number: None,
                    overview: None,
                    tvdb_id: None,
                    tmdb_id: None,
                    image_url: None,
                    monitored: true,
                    created_at: Utc::now(),
                })
                .await
                .expect("create episode");
            let mut keys = Vec::new();
            if main_wants.contains(&(season_number, number)) {
                keys.push(ProfileSlot::main());
            }
            if added_wants.contains(&(season_number, number)) {
                keys.push(added.clone());
            }
            for key in keys {
                wanted
                    .upsert_acquisition_scope_state(&AcquisitionScopeState {
                        episode_id: Some(episode.id.clone()),
                        collection_id: Some(season.id.clone()),
                        season_number: Some(season_number.to_string()),
                        episode_number: Some(number.to_string()),
                        media_type: "episode".to_string(),
                        title_facet: Some("series".to_string()),
                        ..movie_wanted_row(&title, key)
                    })
                    .await
                    .expect("seed wanted episode");
            }
            episode_ids.push(episode.id.clone());
        }
    }
    SeriesPackFixture {
        app,
        title,
        added,
        episode_ids,
        submissions,
        media_files: repos.media_files,
        wanted,
        indexer,
    }
}

/// The recorded indexer queries as `(season, episode)` scopes.
async fn query_scopes(indexer: &TrackingIndexerClient) -> Vec<(Option<u32>, Option<u32>)> {
    indexer
        .searches
        .lock()
        .await
        .iter()
        .map(|search| (search.season, search.episode))
        .collect()
}

/// Source titles each profile submitted, in submission order.
async fn submitted_titles(
    submissions: &TrackingDownloadSubmissionRepo,
    profile_slot: &ProfileSlot,
) -> Vec<String> {
    submissions
        .store
        .lock()
        .await
        .iter()
        .filter(|submission| submission.profile_slot == *profile_slot)
        .filter_map(|submission| submission.source_title.clone())
        .collect()
}

/// An episode an added profile grabs on its own never takes the episode from
/// main: main's season pack, held back for the end of the walk, still goes.
#[tokio::test]
async fn an_added_profile_episode_grab_leaves_main_season_pack_standing() {
    let pack = "Synthetic.Profile.Reef.S01.1080p.WEB-DL-PACK";
    // Main wants the whole season; the added profile wants the first episode
    // only.
    let SeriesPackFixture {
        app,
        added,
        episode_ids,
        submissions,
        ..
    } = series_pack_fixture(pack, &[1, 2, 3, 4], &[1]).await;
    let first_episode_id = episode_ids[0].clone();

    app.run_background_acquisition_cycle_once().await;

    let submissions = submissions.store.lock().await.clone();
    assert!(
        submissions.iter().any(|submission| submission.profile_slot == added
            && matches!(&submission.scope, SubmissionScope::Episode { episode_id } if *episode_id == first_episode_id)),
        "the added profile grabbed its episode: {submissions:?}"
    );
    assert!(
        submissions
            .iter()
            .any(|submission| submission.profile_slot.is_main()
                && submission.source_title.as_deref() == Some(pack)),
        "main's season pack still goes: {submissions:?}"
    );
}

fn held_for_other_profile() -> &'static str {
    crate::acquisition_release_search::ReleaseAutoDecisionCode::HeldForOtherProfile.as_str()
}

/// Both quality profiles miss the whole season: the season is asked of the
/// indexers once, and each profile takes the pack its own profile accepts.
#[tokio::test]
async fn each_quality_profile_takes_its_own_season_pack_from_one_query() {
    let main_pack = "Quiet.Harbor.S01.1080p.WEB-DL-PACK";
    let added_pack = "Quiet.Harbor.S01.2160p.WEB-DL-PACK";
    let season = whole_series(1);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: single_tier_profile("p1080", "1080P"),
        added_profile: Some(single_tier_profile("p2160", "2160P")),
        seasons: 1,
        main_wants: &season,
        added_wants: &season,
        indexer: TrackingIndexerClient::default()
            .with_season_pack_titles([main_pack.to_string(), added_pack.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let scopes = query_scopes(&fixture.indexer).await;
    assert_eq!(
        scopes
            .iter()
            .filter(|scope| **scope == (Some(1), None))
            .count(),
        1,
        "one season query serves both profiles: {scopes:?}"
    );
    assert!(
        scopes.iter().all(|(_, episode)| episode.is_none()),
        "no profile falls back to episode queries: {scopes:?}"
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![main_pack.to_string()]
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![added_pack.to_string()]
    );
    // Each pack covers its own profile's episodes and no one else's.
    let rows = fixture.wanted.store.lock().await.clone();
    assert_eq!(rows.len(), 8, "{rows:?}");
    assert!(
        rows.iter()
            .all(|row| row.status == AcquisitionScopeStatus::Grabbed),
        "{rows:?}"
    );
}

/// Main already has the season and the added profile misses all of it: the
/// added profile asks for the season once, not for each episode.
#[tokio::test]
async fn an_added_profile_missing_a_whole_season_searches_the_season_once() {
    let pack = "Amber.Coast.S01.1080p.WEB-DL-PACK";
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Amber Coast",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &[],
        added_wants: &whole_series(1),
        indexer: TrackingIndexerClient::default().with_season_pack_titles([pack.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let scopes = query_scopes(&fixture.indexer).await;
    assert_eq!(
        scopes
            .iter()
            .filter(|scope| **scope == (Some(1), None))
            .count(),
        1,
        "{scopes:?}"
    );
    assert!(
        scopes.iter().all(|(_, episode)| episode.is_none()),
        "no episode queries: {scopes:?}"
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![pack.to_string()]
    );
    assert!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main())
            .await
            .is_empty()
    );
}

/// Both quality profiles accept the same season pack: it is submitted once,
/// and the other profile records the hold and takes its next pack.
#[tokio::test]
async fn a_season_pack_both_profiles_accept_is_submitted_once() {
    let best = "Quiet.Harbor.S01.1080p.WEB-DL-PACK";
    let next = "Quiet.Harbor.S01.720p.WEB-DL-PACK";
    let season = whole_series(1);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &season,
        added_wants: &season,
        indexer: TrackingIndexerClient::default()
            .with_season_pack_titles([best.to_string(), next.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(
        submissions
            .iter()
            .filter(|submission| submission.source_title.as_deref() == Some(best))
            .count(),
        1,
        "{submissions:?}"
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![best.to_string()]
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![next.to_string()],
        "the added profile takes its next candidate"
    );
    let rows = fixture.wanted.store.lock().await.clone();
    let added_row_ids = rows
        .iter()
        .filter(|row| row.profile_slot == fixture.added)
        .map(|row| row.id.as_str())
        .collect::<HashSet<_>>();
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    assert!(
        decisions.iter().any(|decision| {
            added_row_ids.contains(decision.wanted_item_id.as_str())
                && decision.release_title == best
                && decision.decision_code == held_for_other_profile()
        }),
        "the added profile records why it passed on the pack: {decisions:?}"
    );
}

/// With a single pack both accept, the second profile stays wanted and says
/// why.
#[tokio::test]
async fn a_profile_whose_only_pack_is_held_stays_wanted() {
    let pack = "Quiet.Harbor.S01.1080p.WEB-DL-PACK";
    let season = whole_series(1);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &season,
        added_wants: &season,
        indexer: TrackingIndexerClient::default().with_season_pack_titles([pack.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert!(submissions[0].profile_slot.is_main());
    assert_eq!(submissions[0].source_title.as_deref(), Some(pack));
    let rows = fixture.wanted.store.lock().await.clone();
    let added_rows = rows
        .iter()
        .filter(|row| row.profile_slot == fixture.added)
        .collect::<Vec<_>>();
    assert_eq!(added_rows.len(), 4, "{rows:?}");
    assert!(
        added_rows
            .iter()
            .all(|row| row.status == AcquisitionScopeStatus::Wanted),
        "{added_rows:?}"
    );
    let added_row_ids = added_rows
        .iter()
        .map(|row| row.id.as_str())
        .collect::<HashSet<_>>();
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    assert!(
        decisions.iter().any(|decision| {
            added_row_ids.contains(decision.wanted_item_id.as_str())
                && decision.decision_code == held_for_other_profile()
        }),
        "{decisions:?}"
    );
}

/// A multi-season pack is a pack for an added quality profile as it is for
/// main: one title query, and each profile takes the pack it accepts.
#[tokio::test]
async fn each_quality_profile_takes_its_own_multi_season_pack_from_one_query() {
    let main_pack = "Quiet.Harbor.S01-S02.1080p.WEB-DL-PACK";
    let added_pack = "Quiet.Harbor.S01-S02.2160p.WEB-DL-PACK";
    let series = whole_series(2);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: single_tier_profile("p1080", "1080P"),
        added_profile: Some(single_tier_profile("p2160", "2160P")),
        seasons: 2,
        main_wants: &series,
        added_wants: &series,
        indexer: TrackingIndexerClient::default()
            .with_title_pack_titles([main_pack.to_string(), added_pack.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let scopes = query_scopes(&fixture.indexer).await;
    assert_eq!(scopes, vec![(None, None)], "one title query: {scopes:?}");
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![main_pack.to_string()]
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![added_pack.to_string()]
    );
}

/// The added profile misses two of three seasons that main holds: it takes
/// the multi-season pack for them as main would.
#[tokio::test]
async fn an_added_profile_takes_a_multi_season_pack_for_the_seasons_it_misses() {
    let pack = "Amber.Coast.S01-S02.1080p.WEB-DL-PACK";
    let missing = whole_series(2);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Amber Coast",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 3,
        main_wants: &[],
        added_wants: &missing,
        indexer: TrackingIndexerClient::default().with_title_pack_titles([pack.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let scopes = query_scopes(&fixture.indexer).await;
    assert_eq!(scopes, vec![(None, None)], "{scopes:?}");
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![pack.to_string()]
    );
    assert!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main())
            .await
            .is_empty()
    );
}

/// A title without added quality profiles asks the indexers and grabs exactly
/// as it always has: the title-pack query, one season query and main's season
/// pack. The expected sequence is the one this fixture produced before added
/// quality profiles took part in packs.
#[tokio::test]
async fn a_main_only_series_queries_and_grabs_as_before() {
    let pack = "Amber.Coast.S01.1080p.WEB-DL-PACK";
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Amber Coast",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: None,
        seasons: 1,
        main_wants: &whole_series(1),
        added_wants: &[],
        indexer: TrackingIndexerClient::default().with_season_pack_titles([pack.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let scopes = query_scopes(&fixture.indexer).await;
    assert_eq!(scopes, vec![(None, None), (Some(1), None)], "{scopes:?}");
    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert!(submissions[0].profile_slot.is_main());
    assert_eq!(submissions[0].source_title.as_deref(), Some(pack));
}

/// A main-only title missing one episode asks the same questions as before:
/// the title-pack query and the episode's own search (two calls against this
/// stand-in), with no season query for a single episode.
#[tokio::test]
async fn a_main_only_series_missing_one_episode_queries_as_before() {
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Amber Coast",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: None,
        seasons: 1,
        main_wants: &[(1, 1)],
        added_wants: &[],
        indexer: TrackingIndexerClient::default(),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let scopes = query_scopes(&fixture.indexer).await;
    assert_eq!(
        scopes,
        vec![(None, None), (Some(1), Some(1)), (Some(1), Some(1))],
        "{scopes:?}"
    );
    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert!(submissions[0].profile_slot.is_main());
}

/// Main's grab that vanished from its client defers only main's next grab:
/// an added profile's own grab is judged by its own rows and profile.
#[tokio::test]
async fn a_main_grab_missing_from_its_client_does_not_defer_an_added_profile_grab() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    {
        let mut rows = fixture.wanted.store.lock().await;
        let main = rows
            .iter_mut()
            .find(|row| row.profile_slot.is_main())
            .expect("main row");
        main.grabbed_release = Some(
            serde_json::json!({
                "title": "Synthetic.Profile.Harbor.2024.720p.WEB-DL-OLD",
                "score": 100,
                "grabbed_at": Utc::now() - chrono::Duration::hours(1),
                "missing_download_id": scryer_domain::download_identity::DownloadId::new(),
            })
            .to_string(),
        );
    }

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert!(
        submissions
            .iter()
            .any(|submission| submission.profile_slot == added
                && submission.source_title.as_deref() == Some(RELEASE)),
        "the added profile grabbed its release: {submissions:?}"
    );
    assert!(
        !submissions
            .iter()
            .any(|submission| submission.profile_slot.is_main()),
        "main's own grab stays deferred: {submissions:?}"
    );
}

/// The wanted list keys each quality profile's view apart: pausing one
/// profile hides only its own view, and each view carries its own row.
#[tokio::test]
async fn the_wanted_list_keeps_each_profile_view_and_row_apart() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let base = format!("title:{}", fixture.title.id);
    {
        let mut rows = fixture.wanted.store.lock().await;
        let added_row = rows
            .iter_mut()
            .find(|row| row.profile_slot == added)
            .expect("added row");
        added_row.status = AcquisitionScopeStatus::Paused;
    }
    let main_id = row_for(&fixture.wanted.store.lock().await, &ProfileSlot::main())
        .id
        .clone();

    let (views, total) = fixture
        .app
        .list_wanted_scope_views(
            &fixture.user,
            WantedKind::Missing,
            None,
            Vec::new(),
            None,
            crate::WantedViewFilter::default(),
            50,
            0,
            crate::ExplanationRead::Read,
        )
        .await
        .expect("wanted list");

    assert_eq!(total, 1, "{views:?}");
    assert_eq!(views[0].scope_key, base, "main's view stays listed");
    assert_eq!(
        views[0].state.as_ref().map(|state| state.id.as_str()),
        Some(main_id.as_str()),
        "main's view carries main's row"
    );
}

async fn missing_view_keys(fixture: &MultiProfileFixture) -> Vec<String> {
    let (views, _) = fixture
        .app
        .list_wanted_scope_views(
            &fixture.user,
            WantedKind::Missing,
            None,
            Vec::new(),
            None,
            crate::WantedViewFilter::default(),
            50,
            0,
            crate::ExplanationRead::Read,
        )
        .await
        .expect("wanted list");
    let mut keys = views
        .into_iter()
        .map(|view| view.scope_key)
        .collect::<Vec<_>>();
    keys.sort();
    keys
}

/// Switching an added profile off or on for one title changes the Wanted
/// list on its next read. The list is a cached projection, and nothing else
/// has to happen in between for it to be rebuilt.
#[tokio::test]
async fn a_title_choice_for_an_added_profile_shows_on_the_wanted_list_at_once() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let base = format!("title:{}", fixture.title.id);
    let mut both = vec![base.clone(), added.scope_key(&base)];
    both.sort();
    let set_enabled = |enabled: bool| {
        fixture.app.set_title_profile_slot_override(
            &fixture.user,
            &fixture.title.id,
            crate::TitleProfileSlotOverrideInput {
                profile_slot: added.as_str().to_string(),
                enabled,
                quality_profile_id: None,
            },
        )
    };

    // The first read builds and keeps the projection.
    assert_eq!(missing_view_keys(&fixture).await, both);

    set_enabled(false)
        .await
        .expect("switch the added profile off");
    assert_eq!(
        missing_view_keys(&fixture).await,
        vec![base.clone()],
        "the switched-off profile leaves the list"
    );

    set_enabled(true)
        .await
        .expect("switch the added profile on");
    assert_eq!(
        missing_view_keys(&fixture).await,
        both,
        "the switched-on profile is listed again"
    );
}

/// An action on an added profile's wanted entry acts on that profile's row.
#[tokio::test]
async fn pausing_an_added_profile_scope_key_pauses_only_that_row() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let key = added.scope_key(&format!("title:{}", fixture.title.id));

    let resolved = fixture
        .app
        .resolve_scope_identifier(&key)
        .await
        .expect("resolve")
        .expect("a scope");
    assert_eq!(resolved.0, fixture.title.id);
    assert_eq!(resolved.1, SubmissionScope::Title);
    assert_eq!(resolved.2, added);

    fixture
        .app
        .pause_wanted_item(&fixture.user, &key)
        .await
        .expect("pause the added profile");

    let rows = fixture.wanted.store.lock().await.clone();
    assert_eq!(rows.len(), 2, "no row was created: {rows:?}");
    assert_eq!(
        row_for(&rows, &added).status,
        AcquisitionScopeStatus::Paused
    );
    assert_eq!(
        row_for(&rows, &ProfileSlot::main()).status,
        AcquisitionScopeStatus::Wanted
    );
}

/// A scope key naming a profile the title does not keep creates no row.
#[tokio::test]
async fn a_scope_key_for_an_unknown_added_profile_creates_no_row() {
    let fixture = multi_profile_fixture(false).await;
    let stray = ProfileSlot::parse_added("q00000000000000ff").expect("generated form");
    let error = fixture
        .app
        .pause_wanted_item(
            &fixture.user,
            &stray.scope_key(&format!("title:{}", fixture.title.id)),
        )
        .await
        .expect_err("the title has no such profile");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code())
    );
    assert_eq!(fixture.wanted.store.lock().await.len(), 1);
}

/// RSS judges each of a title's quality profiles on its own: main's failure
/// to judge the feed never costs the added profile its turn.
#[tokio::test]
async fn an_rss_failure_for_main_still_lets_the_added_profile_judge_the_feed() {
    let fixture = multi_profile_fixture_with_main(true, "p-missing").await;
    let added = fixture.added.clone().expect("added key");

    fixture
        .app
        .run_scheduled_rss_sync()
        .await
        .expect("run RSS sync");

    let submissions = fixture.submissions.store.lock().await.clone();
    assert!(
        submissions
            .iter()
            .any(|submission| submission.profile_slot == added
                && submission.source_title.as_deref() == Some(RELEASE)),
        "the added profile grabbed from the feed: {submissions:?}"
    );
    assert!(
        !submissions
            .iter()
            .any(|submission| submission.profile_slot.is_main()),
        "{submissions:?}"
    );
}

/// When no library adds a quality profile, an RSS pass reads no title's
/// quality profiles and grabs for main as before; once one is added, the
/// feed is still judged for it.
#[tokio::test]
async fn an_rss_pass_reads_quality_profiles_only_when_a_library_adds_one() {
    use std::sync::atomic::Ordering;

    let fixture = multi_profile_fixture(false).await;
    fixture
        .app
        .run_scheduled_rss_sync()
        .await
        .expect("run RSS sync");
    assert_eq!(fixture.slots.effective_reads.load(Ordering::SeqCst), 0);
    let submissions = fixture.submissions.store.lock().await.clone();
    assert!(
        submissions
            .iter()
            .any(|submission| submission.profile_slot.is_main()
                && submission.source_title.as_deref() == Some(RELEASE)),
        "main grabbed from the feed: {submissions:?}"
    );

    let fixture = multi_profile_fixture_with_main(true, "p-missing").await;
    let added = fixture.added.clone().expect("added key");
    fixture
        .app
        .run_scheduled_rss_sync()
        .await
        .expect("run RSS sync");
    assert!(fixture.slots.effective_reads.load(Ordering::SeqCst) >= 1);
    let submissions = fixture.submissions.store.lock().await.clone();
    assert!(
        submissions
            .iter()
            .any(|submission| submission.profile_slot == added),
        "the added profile grabbed from the feed: {submissions:?}"
    );
}

/// A key the title no longer keeps is never searched, even while a row
/// written under it is still stored.
#[tokio::test]
async fn a_row_left_under_a_key_the_title_switched_off_is_not_searched() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    // The test double stores the choice without retiring the row, the state
    // a pass racing the switch can leave behind.
    fixture
        .slots
        .upsert_title_profile_slot_override(&crate::TitleProfileSlotOverride {
            title_id: fixture.title.id.clone(),
            profile_slot: added.clone(),
            enabled: false,
            quality_profile_id: None,
        })
        .await
        .expect("switch the key off");
    {
        let mut rows = fixture.wanted.store.lock().await;
        let main = rows
            .iter_mut()
            .find(|row| row.profile_slot.is_main())
            .expect("main row");
        main.status = AcquisitionScopeStatus::Completed;
    }

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert!(submissions.is_empty(), "{submissions:?}");
    assert!(
        fixture.indexer.requested_indexer_id_sets().await.is_empty(),
        "no search ran for the switched-off key"
    );
    let rows = fixture.wanted.store.lock().await.clone();
    let orphan = row_for(&rows, &added);
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    assert!(
        !decisions
            .iter()
            .any(|decision| decision.wanted_item_id == orphan.id),
        "{decisions:?}"
    );
}

/// Swapping the quality profile behind an added key changes that key's search
/// fingerprint, so coverage gathered under the old profile does not hold the
/// new one back; main's fingerprint is untouched.
#[tokio::test]
async fn swapping_the_profile_behind_an_added_key_reopens_only_that_key_coverage() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let rows = fixture.wanted.store.lock().await.clone();
    let fingerprint = |profile_slot: ProfileSlot| {
        let app = fixture.app.clone();
        let title = fixture.title.clone();
        let row = row_for(&rows, &profile_slot).clone();
        async move {
            let search_title = app
                .release_search_title_for_wanted_item(&title, &row, None, None)
                .await;
            let subject = app
                .resolve_release_search_subject_for_wanted_item(&title, &search_title, &row, None)
                .await
                .expect("subject resolves");
            assert_eq!(subject.profile_slot, profile_slot);
            app.resolve_scope_convergence(&title, &subject)
                .await
                .expect("routed convergence coordinates")
                .fingerprint
        }
    };
    let main_before = fingerprint(ProfileSlot::main()).await;
    let added_before = fingerprint(added.clone()).await;
    assert_ne!(main_before, added_before);

    fixture
        .slots
        .upsert_library_profile_slot(&LibraryProfileSlot {
            library_id: fixture.title.library_id.clone(),
            profile_slot: added.clone(),
            quality_profile_id: "p720-swap".to_string(),
            position: 0,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("swap the profile behind the key");

    assert_eq!(fingerprint(ProfileSlot::main()).await, main_before);
    assert_ne!(fingerprint(added).await, added_before);
}

/// A primary movie file of `quality` filed under `profile_slot`.
async fn seed_profile_file(
    fixture: &MultiProfileFixture,
    id: &str,
    quality: &str,
    profile_slot: ProfileSlot,
) {
    fixture.media_files.store.lock().await.push(TitleMediaFile {
        id: id.to_string(),
        title_id: fixture.title.id.clone(),
        file_path: format!("/synthetic/{id}/Synthetic.Profile.Harbor.2024.{quality}.mkv"),
        size_bytes: 1_024,
        role: MediaFileRole::Primary,
        profile_slot,
        scan_status: crate::MediaFileScanStatus::Scanned,
        quality_label: Some(quality.to_string()),
        resolution: Some(quality.to_string()),
        ..TitleMediaFile::default()
    });
}

fn movie_scope_key(fixture: &MultiProfileFixture, profile_slot: &ProfileSlot) -> String {
    let scope = crate::contracts::SubmissionScope::from_persisted(
        &fixture.title.id,
        None,
        None,
        None,
        None,
    );
    profile_slot.scope_key(
        &crate::acquisition::convergence::convergence_scope_key(&scope, &fixture.title.id)
            .expect("movie scope key"),
    )
}

/// Each quality profile is a cutoff target by its own files and its own
/// profile: a file of one never lifts or lowers the other.
#[tokio::test]
async fn each_quality_profile_is_a_cutoff_target_by_its_own_files() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    // Main (cutoff 720p) holds a 720p file; the added profile (cutoff 1080p)
    // holds a 720p file too.
    seed_profile_file(&fixture, "file-main", "720p", ProfileSlot::main()).await;
    seed_profile_file(&fixture, "file-added", "720p", added.clone()).await;

    let targets = fixture
        .app
        .derive_cutoff_quality_targets_for_search(&Utc::now(), Some(&fixture.title.id), true)
        .await
        .expect("cutoff targets");
    assert_eq!(targets.len(), 1, "{targets:?}");
    assert_eq!(targets[0].profile_slot, added);
    assert!(targets[0].occupied);
    assert_eq!(targets[0].scope_key, movie_scope_key(&fixture, &added));

    // Main's file is below its cutoff once it is 480p, and the added
    // profile's 1080p file does not satisfy it.
    {
        let mut files = fixture.media_files.store.lock().await;
        files.clear();
    }
    seed_profile_file(&fixture, "file-main", "480p", ProfileSlot::main()).await;
    seed_profile_file(&fixture, "file-added", "1080p", added.clone()).await;

    let targets = fixture
        .app
        .derive_cutoff_quality_targets_for_search(&Utc::now(), Some(&fixture.title.id), true)
        .await
        .expect("cutoff targets");
    assert_eq!(targets.len(), 1, "{targets:?}");
    assert!(targets[0].profile_slot.is_main());
    assert_eq!(
        targets[0].scope_key,
        movie_scope_key(&fixture, &ProfileSlot::main())
    );
}

/// The score cutoff asks each quality profile with its own profile and scores
/// only that profile's files.
#[tokio::test]
async fn the_score_cutoff_is_asked_per_quality_profile() {
    let mut scored = cutoff_projection_test_profile("p1080", "1080P");
    scored.criteria.cutoff_score = Some(1_000_000);
    let fixture = multi_profile_fixture_with_profiles(
        true,
        "p720",
        vec![cutoff_projection_test_profile("p720", "720P"), scored],
    )
    .await;
    let added = fixture.added.clone().expect("added key");
    seed_profile_file(&fixture, "file-main", "720p", ProfileSlot::main()).await;
    seed_profile_file(&fixture, "file-added", "1080p", added.clone()).await;

    let targets = fixture
        .app
        .derive_format_cutoff_targets_for_search(&Utc::now(), Some(&fixture.title.id), true, &[])
        .await
        .expect("score cutoff targets");
    assert_eq!(targets.len(), 1, "{targets:?}");
    assert_eq!(targets[0].profile_slot, added);
    assert_eq!(targets[0].scope_key, movie_scope_key(&fixture, &added));

    // Each scope's bar comes from its own quality profile's file alone.
    {
        let mut files = fixture.media_files.store.lock().await;
        files.retain(|file| file.profile_slot == added);
    }
    let scope = |profile_slot: ProfileSlot| crate::acquisition_workflow::LandedBarScope {
        title_id: fixture.title.id.clone(),
        episode_id: None,
        collection_id: None,
        series_movie_link_id: None,
        profile_slot,
    };
    let bars = fixture
        .app
        .landed_bars_for_scopes(&[scope(ProfileSlot::main()), scope(added)])
        .await;
    assert_eq!(bars[0], None, "main holds no file");
    assert!(bars[1].is_some(), "{bars:?}");
}

/// Setting or dropping a title's own choice for an added quality profile
/// re-derives the title's targets on the next walk.
#[tokio::test]
async fn a_title_choice_for_an_added_profile_re_derives_its_targets() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    seed_profile_file(&fixture, "file-main", "720p", ProfileSlot::main()).await;
    seed_profile_file(&fixture, "file-added", "720p", added.clone()).await;
    // Both keys hold a file, so neither is missing.
    for row in fixture.wanted.store.lock().await.iter_mut() {
        row.status = AcquisitionScopeStatus::Completed;
    }
    let added_cutoff = |targets: &[crate::acquisition::targets::AcquisitionTarget]| {
        targets
            .iter()
            .any(|target| target.occupied && target.profile_slot == added)
    };

    let now = Utc::now();
    let (targets, _) = fixture
        .app
        .cached_acquisition_targets(&now)
        .await
        .expect("build the cache");
    assert!(added_cutoff(&targets), "{targets:?}");

    // The title judges the key with a profile whose cutoff its file meets.
    fixture
        .app
        .set_title_profile_slot_override(
            &fixture.user,
            &fixture.title.id,
            crate::TitleProfileSlotOverrideInput {
                profile_slot: added.as_str().to_string(),
                enabled: true,
                quality_profile_id: Some("p720-swap".to_string()),
            },
        )
        .await
        .expect("set the title's choice");
    let (targets, read) = fixture
        .app
        .cached_acquisition_targets(&now)
        .await
        .expect("patch the cache");
    assert_eq!(
        read,
        crate::acquisition::target_cache::TargetCacheRead::Patched
    );
    assert!(!added_cutoff(&targets), "{targets:?}");

    fixture
        .app
        .remove_title_profile_slot_override(&fixture.user, &fixture.title.id, added.as_str())
        .await
        .expect("drop the title's choice");
    let (targets, read) = fixture
        .app
        .cached_acquisition_targets(&now)
        .await
        .expect("patch the cache");
    assert_eq!(
        read,
        crate::acquisition::target_cache::TargetCacheRead::Patched
    );
    assert!(added_cutoff(&targets), "{targets:?}");
}

/// The file holds as they were first built: a linear search of the holds so
/// far for every name. Kept as the reference the set-based build must match.
fn reference_other_profile_file_holds(
    files: &[TitleMediaFile],
    profile_slot: &ProfileSlot,
) -> Vec<(Option<ProfileSlot>, Option<u64>, String)> {
    let mut holds: Vec<(Option<ProfileSlot>, Option<u64>, String)> = Vec::new();
    for file in files
        .iter()
        .filter(|file| &file.profile_slot != profile_slot)
    {
        for name in [
            file.grabbed_release_title.as_deref(),
            file.scene_name.as_deref(),
        ]
        .into_iter()
        .flatten()
        .map(str::trim)
        .filter(|name| !name.is_empty())
        {
            let release_key = crate::admission::release_key(name);
            if release_key.is_none() || holds.iter().any(|held| held.1 == release_key) {
                continue;
            }
            holds.push((
                Some(file.profile_slot.clone()),
                release_key,
                name.to_string(),
            ));
        }
    }
    holds
}

fn named_file(id: &str, profile_slot: ProfileSlot, grabbed: &str, scene: &str) -> TitleMediaFile {
    TitleMediaFile {
        id: id.to_string(),
        title_id: "title-holds".to_string(),
        file_path: format!("/synthetic/{id}.mkv"),
        profile_slot,
        grabbed_release_title: Some(grabbed.to_string()),
        scene_name: Some(scene.to_string()),
        ..TitleMediaFile::default()
    }
}

/// The set-based build of other profiles' file holds gives the same holds,
/// in the same order, as the linear build it replaced.
#[test]
fn other_profile_file_holds_match_the_linear_build() {
    let added = ProfileSlot::parse_added("q00000000000000a1").expect("generated form");
    let third = ProfileSlot::parse_added("q00000000000000b2").expect("generated form");
    let files = vec![
        named_file(
            "main-1",
            ProfileSlot::main(),
            "Synthetic.Harbor.2024.1080p.WEB-DL-GRP",
            "Synthetic.Harbor.2024.1080p.WEB-DL-GRP",
        ),
        named_file(
            "added-1",
            added.clone(),
            "Synthetic.Harbor.2024.2160p.WEB-DL-GRP",
            "  ",
        ),
        named_file(
            "main-2",
            ProfileSlot::main(),
            "synthetic harbor 2024 1080p web-dl-grp",
            "Synthetic.Harbor.2024.1080p.BluRay-OTHER",
        ),
        named_file(
            "third-1",
            third.clone(),
            "Synthetic.Harbor.2024.2160p.WEB-DL-GRP",
            "Synthetic.Harbor.2024.720p.HDTV-GRP",
        ),
    ];
    for profile_slot in [ProfileSlot::main(), added, third] {
        let built =
            crate::quality::canonical_context::other_profile_file_holds(&files, &profile_slot)
                .into_iter()
                .map(|held| (held.held_for_profile, held.release_key, held.title))
                .collect::<Vec<_>>();
        assert_eq!(
            built,
            reference_other_profile_file_holds(&files, &profile_slot),
            "{profile_slot:?}"
        );
        assert!(!built.is_empty(), "{profile_slot:?}");
    }
}

/// A title with main alone builds no file holds; a title with an added
/// profile builds them once per quality profile per operation, however many
/// scopes ask.
#[tokio::test]
async fn other_profile_file_holds_are_built_once_per_profile_per_operation() {
    for with_added_profile in [false, true] {
        let fixture = multi_profile_fixture(with_added_profile).await;
        seed_profile_file(&fixture, "file-main", "720p", ProfileSlot::main()).await;
        if let Some(added) = fixture.added.clone() {
            seed_profile_file(&fixture, "file-added", "1080p", added).await;
        }
        let profile = fixture
            .app
            .resolve_quality_profile_for_title(&fixture.title)
            .await
            .expect("main profile");
        let context = fixture
            .app
            .resolve_canonical_scoring_context(&fixture.title, &profile)
            .await;
        let membership = fixture
            .app
            .scope_membership_for(&fixture.title, &SubmissionScope::Title)
            .await;
        let reads = crate::acquisition::title_reads::TitleCatalogReads::new(&fixture.title.id);
        for _ in 0..3 {
            fixture
                .app
                .grabbed_release_claims_for_scope_with_reads(
                    &fixture.title,
                    &membership.view(),
                    &context,
                    &[],
                    &[],
                    true,
                    &reads,
                )
                .await
                .expect("claims");
        }
        assert_eq!(
            reads
                .other_profile_file_hold_builds
                .load(std::sync::atomic::Ordering::SeqCst),
            usize::from(with_added_profile),
            "with an added profile: {with_added_profile}"
        );
    }
}

/// A page of landed bars reads the titles' quality profiles once, however
/// many titles on it hold an added profile's file; a page of main scopes
/// reads none.
#[tokio::test]
async fn landed_bars_read_added_profiles_once_per_page() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let second = fixture
        .app
        .add_title(
            &fixture.user,
            NewTitle {
                name: "Synthetic Profile Lantern".into(),
                sort_title: Some("Synthetic Profile Lantern".into()),
                slug: Some("synthetic-profile-lantern".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2024),
                content_status: Some("Released".to_string()),
                min_availability: Some("announced".to_string()),
                ..Default::default()
            },
        )
        .await
        .expect("create second title");
    fixture.slots.place_title(&second.id, &second.library_id);
    seed_profile_file(&fixture, "file-main", "720p", ProfileSlot::main()).await;
    seed_profile_file(&fixture, "file-added", "1080p", added.clone()).await;
    {
        let mut files = fixture.media_files.store.lock().await;
        for (id, quality, profile_slot) in [
            ("second-main", "720p", ProfileSlot::main()),
            ("second-added", "1080p", added.clone()),
        ] {
            files.push(TitleMediaFile {
                id: id.to_string(),
                title_id: second.id.clone(),
                file_path: format!("/synthetic/{id}/Synthetic.Profile.Lantern.2024.{quality}.mkv"),
                size_bytes: 1_024,
                role: MediaFileRole::Primary,
                profile_slot,
                scan_status: crate::MediaFileScanStatus::Scanned,
                quality_label: Some(quality.to_string()),
                resolution: Some(quality.to_string()),
                ..TitleMediaFile::default()
            });
        }
    }
    let scope =
        |title_id: &str, profile_slot: ProfileSlot| crate::acquisition_workflow::LandedBarScope {
            title_id: title_id.to_string(),
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            profile_slot,
        };
    let reads = || {
        fixture
            .slots
            .effective_reads
            .load(std::sync::atomic::Ordering::SeqCst)
    };

    let before = reads();
    let bars = fixture
        .app
        .landed_bars_for_scopes(&[
            scope(&fixture.title.id, ProfileSlot::main()),
            scope(&fixture.title.id, added.clone()),
            scope(&second.id, ProfileSlot::main()),
            scope(&second.id, added.clone()),
        ])
        .await;
    assert_eq!(reads() - before, 1, "one read for the page");
    assert!(bars.iter().all(Option::is_some), "{bars:?}");

    let before = reads();
    let bars = fixture
        .app
        .landed_bars_for_scopes(&[
            scope(&fixture.title.id, ProfileSlot::main()),
            scope(&second.id, ProfileSlot::main()),
        ])
        .await;
    assert_eq!(reads() - before, 0, "main scopes read no added profiles");
    assert!(bars.iter().all(Option::is_some), "{bars:?}");
}

/// Each quality profile is a cutoff target for an episode by its own episode
/// file and its own profile.
#[tokio::test]
async fn each_quality_profile_is_an_episode_cutoff_target_by_its_own_files() {
    let SeriesPackFixture {
        app,
        title,
        added,
        episode_ids,
        media_files,
        ..
    } = series_pack_fixture("Synthetic.Profile.Reef.S01.1080p.WEB-DL-PACK", &[1], &[1]).await;
    let episode_id = episode_ids[0].clone();
    let seed = |files: &mut Vec<TitleMediaFile>, quality: &str, profile_slot: ProfileSlot| {
        let id = format!("episode-file-{quality}-{}", profile_slot.as_str());
        files.push(TitleMediaFile {
            id: id.clone(),
            title_id: title.id.clone(),
            episode_id: Some(episode_id.clone()),
            file_path: format!("/synthetic/{id}/Synthetic.Profile.Reef.S01E01.{quality}.mkv"),
            size_bytes: 1_024,
            role: MediaFileRole::Primary,
            profile_slot,
            scan_status: crate::MediaFileScanStatus::Scanned,
            quality_label: Some(quality.to_string()),
            resolution: Some(quality.to_string()),
            ..TitleMediaFile::default()
        });
    };
    let scope_key = |profile_slot: &ProfileSlot| {
        let scope = SubmissionScope::Episode {
            episode_id: episode_id.clone(),
        };
        profile_slot.scope_key(
            &crate::acquisition::convergence::convergence_scope_key(&scope, &title.id)
                .expect("episode scope key"),
        )
    };
    let targets = || async {
        app.derive_cutoff_quality_targets_for_search(&Utc::now(), Some(&title.id), true)
            .await
            .expect("cutoff targets")
    };

    // Main (cutoff 720p) and the added profile (cutoff 1080p) both hold a
    // 720p file: only the added profile is below its cutoff.
    {
        let mut files = media_files.store.lock().await;
        seed(&mut files, "720p", ProfileSlot::main());
        seed(&mut files, "720p", added.clone());
    }
    let found = targets().await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(found[0].profile_slot, added);
    assert_eq!(found[0].episode_id.as_deref(), Some(episode_id.as_str()));
    assert_eq!(found[0].scope_key, scope_key(&added));

    // Main's 480p file is below its cutoff; the added profile's 1080p file
    // does not lift it.
    {
        let mut files = media_files.store.lock().await;
        files.clear();
        seed(&mut files, "480p", ProfileSlot::main());
        seed(&mut files, "1080p", added.clone());
    }
    let found = targets().await;
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].profile_slot.is_main());
    assert_eq!(found[0].scope_key, scope_key(&ProfileSlot::main()));
}

#[tokio::test]
async fn an_automatic_search_reaches_every_quality_profile_or_only_the_one_it_names() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let request = |profile_slot: Option<ProfileSlot>| AcquisitionSearchRequest {
        automatic: true,
        title_id: Some(fixture.title.id.clone()),
        profile_slot,
        ..Default::default()
    };

    for (asked, expected) in [
        (None, vec![ProfileSlot::main(), added.clone()]),
        (Some(ProfileSlot::main()), vec![ProfileSlot::main()]),
        (Some(added.clone()), vec![added.clone()]),
    ] {
        let scopes = fixture
            .app
            .resolve_acquisition_search_scopes(&fixture.user, &request(asked.clone()))
            .await
            .expect("scopes");
        let mut searched = scopes
            .iter()
            .map(|scope| scope.profile_slot.clone())
            .collect::<Vec<_>>();
        searched.sort_by(|left, right| left.as_str().cmp(right.as_str()));
        assert_eq!(searched, expected, "{asked:?}: {scopes:?}");
    }

    let unknown = fixture
        .app
        .resolve_acquisition_search_scopes(
            &fixture.user,
            &request(Some(
                ProfileSlot::parse_added("q00000000000000ff").expect("generated form"),
            )),
        )
        .await
        .expect_err("a key the title does not have");
    assert_eq!(
        unknown.validation_reason(),
        Some(crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code())
    );
}

#[tokio::test]
async fn a_search_of_one_scope_takes_the_quality_profile_it_names() {
    let fixture = multi_profile_fixture(true).await;
    let added = fixture.added.clone().expect("added key");
    let base = format!("title:{}", fixture.title.id);
    let request =
        |wanted_item_id: String, profile_slot: Option<ProfileSlot>| AcquisitionSearchRequest {
            wanted_item_id: Some(wanted_item_id),
            profile_slot,
            ..Default::default()
        };

    for (identifier, asked, expected) in [
        (base.clone(), None, ProfileSlot::main()),
        (base.clone(), Some(added.clone()), added.clone()),
        (added.scope_key(&base), None, added.clone()),
        (added.scope_key(&base), Some(added.clone()), added.clone()),
    ] {
        let scopes = fixture
            .app
            .resolve_acquisition_search_scopes(
                &fixture.user,
                &request(identifier.clone(), asked.clone()),
            )
            .await
            .expect("scopes");
        assert_eq!(scopes.len(), 1, "{identifier} {asked:?}");
        assert_eq!(scopes[0].profile_slot, expected, "{identifier} {asked:?}");
        assert_eq!(
            scopes[0].scope_key,
            expected.scope_key(&base),
            "{identifier} {asked:?}"
        );
    }

    let unknown = fixture
        .app
        .resolve_acquisition_search_scopes(
            &fixture.user,
            &request(
                base.clone(),
                Some(ProfileSlot::parse_added("q00000000000000ff").expect("generated form")),
            ),
        )
        .await
        .expect_err("a key the title does not have");
    assert_eq!(
        unknown.validation_reason(),
        Some(crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code())
    );

    // A wanted item that names its own quality profile is searched for that
    // one only: any other key, the main one included, is refused.
    let other = ProfileSlot::parse_added("q00000000000000ee").expect("generated form");
    for asked in [other, ProfileSlot::main()] {
        let conflicting = fixture
            .app
            .resolve_acquisition_search_scopes(
                &fixture.user,
                &request(added.scope_key(&base), Some(asked.clone())),
            )
            .await
            .expect_err("a scope that names another profile");
        assert_eq!(
            conflicting.validation_reason(),
            Some(crate::error_reasons::profile_slots::ProfileSlotsReason::KeyMismatch.code()),
            "{asked:?}"
        );
    }
}

#[tokio::test]
async fn a_search_naming_a_title_and_another_titles_wanted_item_is_refused() {
    let fixture = multi_profile_fixture(false).await;
    let other = fixture
        .app
        .add_title(
            &fixture.user,
            NewTitle {
                name: "Synthetic Profile Lagoon".into(),
                sort_title: Some("Synthetic Profile Lagoon".into()),
                slug: Some("synthetic-profile-lagoon".into()),
                facet: MediaFacet::Movie,
                monitored: true,
                year: Some(2025),
                ..Default::default()
            },
        )
        .await
        .expect("create the other title");
    let request = |title_id: &str| AcquisitionSearchRequest {
        title_id: Some(title_id.to_string()),
        wanted_item_id: Some(format!("title:{}", fixture.title.id)),
        ..Default::default()
    };

    let refused = fixture
        .app
        .resolve_acquisition_search_scopes(&fixture.user, &request(&other.id))
        .await
        .expect_err("the wanted item is another title's");
    assert_eq!(
        refused
            .validation_reason()
            .and_then(crate::AcquisitionReason::parse),
        Some(crate::AcquisitionReason::WantedItemOtherTitle)
    );

    let scopes = fixture
        .app
        .resolve_acquisition_search_scopes(&fixture.user, &request(&fixture.title.id))
        .await
        .expect("the wanted item is the named title's");
    assert_eq!(scopes.len(), 1);
    assert_eq!(scopes[0].scope_key, format!("title:{}", fixture.title.id));
}

/// Both quality profiles accept the same whole-series pack: it is submitted
/// once, and the other profile takes its next pack.
#[tokio::test]
async fn a_whole_series_pack_both_profiles_accept_is_submitted_once() {
    let best = "Quiet.Harbor.S01-S02.1080p.WEB-DL-PACK";
    let next = "Quiet.Harbor.S01-S02.720p.WEB-DL-PACK";
    let series = whole_series(2);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 2,
        main_wants: &series,
        added_wants: &series,
        indexer: TrackingIndexerClient::default()
            .with_title_pack_titles([best.to_string(), next.to_string()]),
    })
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(
        submissions
            .iter()
            .filter(|submission| submission.source_title.as_deref() == Some(best))
            .count(),
        1,
        "{submissions:?}"
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![best.to_string()]
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![next.to_string()],
        "the added profile takes its next candidate"
    );
}

/// The ids of `profile_slot`'s wanted rows.
async fn profile_row_ids(
    fixture: &SeriesPackFixture,
    profile_slot: &ProfileSlot,
) -> HashSet<String> {
    fixture
        .wanted
        .store
        .lock()
        .await
        .iter()
        .filter(|row| row.profile_slot == *profile_slot)
        .map(|row| row.id.clone())
        .collect()
}

/// `profile_slot`'s wanted row for the first episode.
async fn first_episode_row(
    fixture: &SeriesPackFixture,
    profile_slot: &ProfileSlot,
) -> AcquisitionScopeState {
    fixture
        .wanted
        .store
        .lock()
        .await
        .iter()
        .find(|row| {
            row.profile_slot == *profile_slot
                && row.episode_id.as_deref() == Some(fixture.episode_ids[0].as_str())
        })
        .cloned()
        .expect("first episode row")
}

/// A saved candidate of the added profile that is the release main already
/// downloads is not the added profile's grab: nothing is submitted for it.
#[tokio::test]
async fn a_standby_release_main_downloads_is_not_the_added_profile_grab() {
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &[(1, 1)],
        added_wants: &[],
        indexer: TrackingIndexerClient::default(),
    })
    .await;
    fixture.app.run_background_acquisition_cycle_once().await;
    let main_grab = submitted_titles(&fixture.submissions, &ProfileSlot::main()).await;
    assert_eq!(main_grab.len(), 1, "{main_grab:?}");
    let release = main_grab[0].clone();
    // The added profile now wants the episode and holds the same release as
    // a saved candidate for it.
    let added_row = AcquisitionScopeState {
        id: Id::new().0,
        profile_slot: fixture.added.clone(),
        status: AcquisitionScopeStatus::Wanted,
        grabbed_release: None,
        ..first_episode_row(&fixture, &ProfileSlot::main()).await
    };
    fixture
        .wanted
        .upsert_acquisition_scope_state(&added_row)
        .await
        .expect("seed added row");
    let mut standby = pending_movie_release(
        &added_row.id,
        &fixture.title,
        &release,
        PendingReleaseStatus::Standby,
    );
    standby.profile_slot = fixture.added.clone();
    let main_submission = fixture.submissions.store.lock().await[0].clone();
    standby.release_url = main_submission.source_hint.clone();
    fixture
        .app
        .services
        .workflow
        .pending_releases
        .insert_pending_release(&standby)
        .await
        .expect("seed standby row");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&fixture.app).await;

    let outcome = crate::acquisition_workflow::try_saved_candidates(
        &fixture.app,
        &added_row,
        None,
        None,
        &snapshot,
        &Utc::now(),
        &crate::domain_events::DomainEventActor::system(),
    )
    .await;

    assert!(
        !matches!(
            outcome,
            crate::acquisition_workflow::StandbyRecoveryOutcome::Recovered { .. }
        ),
        "{outcome:?}"
    );
    assert!(
        submitted_titles(&fixture.submissions, &fixture.added)
            .await
            .is_empty(),
        "nothing is submitted for the added profile"
    );
    assert_eq!(
        fixture.submissions.store.lock().await.len(),
        1,
        "main's download is the only one"
    );
}

/// The queries the indexer was asked, in order.
async fn asked_queries(indexer: &TrackingIndexerClient) -> Vec<(String, Option<u32>, Option<u32>)> {
    indexer
        .searches
        .lock()
        .await
        .iter()
        .map(|search| (search.query.clone(), search.season, search.episode))
        .collect()
}

/// Main is satisfied by the base round and the added profile is not: the
/// added profile still asks the localized round main skipped, once.
#[tokio::test]
async fn an_unsatisfied_added_profile_asks_the_localized_round_main_skipped() {
    let fixture = series_profiles_fixture_with_alias(
        SeriesProfilesSetup {
            name: "Quiet Harbor",
            main_profile: single_tier_profile("p1080", "1080P"),
            added_profile: Some(single_tier_profile("p2160", "2160P")),
            seasons: 1,
            main_wants: &[(1, 1)],
            added_wants: &[(1, 1)],
            indexer: TrackingIndexerClient::default(),
        },
        Some("Stilla Hamnen"),
    )
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    // Main alone asks the base rounds only; each localized round is the
    // added profile's, asked once.
    let asked = |query: &str, season: Option<u32>, episode: Option<u32>| {
        (query.to_string(), season, episode)
    };
    assert_eq!(
        asked_queries(&fixture.indexer).await,
        vec![
            asked("Quiet Harbor", None, None),
            asked("Stilla Hamnen", None, None),
            asked("Quiet Harbor S01E01", Some(1), Some(1)),
            asked("Quiet Harbor S01", Some(1), Some(1)),
            asked("Stilla Hamnen S01E01", Some(1), Some(1)),
            asked("Stilla Hamnen S01", Some(1), Some(1)),
        ]
    );
    let added_row = first_episode_row(&fixture, &fixture.added).await;
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    assert!(
        decisions.iter().any(|decision| {
            decision.wanted_item_id == added_row.id
                && decision.release_title == "Stilla Hamnen S01E01.S01E01.1080p.WEB-DL"
        }),
        "the added profile judges the localized answers: {decisions:?}"
    );
    let main_row = first_episode_row(&fixture, &ProfileSlot::main()).await;
    assert!(
        !decisions.iter().any(|decision| {
            decision.wanted_item_id == main_row.id
                && decision.release_title.starts_with("Stilla Hamnen")
        }),
        "main is not judged on answers it did not ask for: {decisions:?}"
    );
}

/// Both profiles are satisfied by the base round: no localized round is asked
/// for the episode.
#[tokio::test]
async fn satisfied_profiles_ask_no_localized_round() {
    let main_pack = "Quiet.Harbor.S01-S02.1080p.WEB-DL-PACK";
    let added_pack = "Quiet.Harbor.S01-S02.2160p.WEB-DL-PACK";
    let series = whole_series(2);
    let fixture = series_profiles_fixture_with_alias(
        SeriesProfilesSetup {
            name: "Quiet Harbor",
            main_profile: single_tier_profile("p1080", "1080P"),
            added_profile: Some(single_tier_profile("p2160", "2160P")),
            seasons: 2,
            main_wants: &series,
            added_wants: &series,
            indexer: TrackingIndexerClient::default()
                .with_title_pack_titles([main_pack.to_string(), added_pack.to_string()]),
        },
        Some("Stilla Hamnen"),
    )
    .await;

    fixture.app.run_background_acquisition_cycle_once().await;

    assert_eq!(
        asked_queries(&fixture.indexer).await,
        vec![("Quiet Harbor".to_string(), None, None)]
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![main_pack.to_string()]
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &fixture.added).await,
        vec![added_pack.to_string()]
    );
}

/// Another quality profile's waiting release never parks this profile's
/// item: the added profile walks its own saved result.
#[tokio::test]
async fn another_profile_waiting_release_does_not_park_this_profile() {
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &[(1, 1)],
        added_wants: &[(1, 1)],
        indexer: TrackingIndexerClient::default(),
    })
    .await;
    let main_row = first_episode_row(&fixture, &ProfileSlot::main()).await;
    let added_row = first_episode_row(&fixture, &fixture.added).await;
    let pending = &fixture.app.services.workflow.pending_releases;

    let main_waiting = pending_movie_release(
        &main_row.id,
        &fixture.title,
        "Quiet.Harbor.S01.1080p.WEB-DL-PACK",
        PendingReleaseStatus::Waiting,
    );
    pending
        .insert_pending_release(&main_waiting)
        .await
        .expect("seed main waiting row");
    let mut added_standby = pending_movie_release(
        &added_row.id,
        &fixture.title,
        "Quiet.Harbor.S01E01.1080p.WEB-DL",
        PendingReleaseStatus::Standby,
    );
    added_standby.profile_slot = fixture.added.clone();
    pending
        .insert_pending_release(&added_standby)
        .await
        .expect("seed added standby row");
    let snapshot = crate::acquisition_workflow::DownloadClientSnapshot::fetch(&fixture.app).await;

    let outcome = crate::acquisition_workflow::try_saved_candidates(
        &fixture.app,
        &added_row,
        None,
        None,
        &snapshot,
        &Utc::now(),
        &crate::domain_events::DomainEventActor::system(),
    )
    .await;

    assert!(
        !matches!(
            outcome,
            crate::acquisition_workflow::StandbyRecoveryOutcome::Parked { .. }
        ),
        "{outcome:?}"
    );
}

/// One RSS season pack, two quality profiles that both want it: each judges
/// it, it is grabbed once, and the other profile records the hold.
#[tokio::test]
async fn an_rss_season_pack_both_profiles_want_is_grabbed_once() {
    let pack = "Quiet.Harbor.S01.1080p.WEB-DL-PACK";
    let season = whole_series(1);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: Some(cutoff_projection_test_profile("p1080", "1080P")),
        seasons: 1,
        main_wants: &season,
        added_wants: &season,
        indexer: TrackingIndexerClient::default().with_title_pack_titles([pack.to_string()]),
    })
    .await;

    fixture
        .app
        .run_scheduled_rss_sync()
        .await
        .expect("run RSS sync");

    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(
        submissions
            .iter()
            .filter(|submission| submission.source_title.as_deref() == Some(pack))
            .count(),
        1,
        "{submissions:?}"
    );
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![pack.to_string()]
    );
    let main_rows = profile_row_ids(&fixture, &ProfileSlot::main()).await;
    let added_rows = profile_row_ids(&fixture, &fixture.added).await;
    let decisions = fixture.wanted.release_decisions.lock().await.clone();
    assert!(
        decisions.iter().any(|decision| {
            main_rows.contains(&decision.wanted_item_id) && decision.release_title == pack
        }),
        "main judged the pack: {decisions:?}"
    );
    assert!(
        decisions.iter().any(|decision| {
            added_rows.contains(&decision.wanted_item_id)
                && decision.release_title == pack
                && decision.decision_code == held_for_other_profile()
        }),
        "the added profile judged the pack and records the hold: {decisions:?}"
    );
}

/// A title with only its main quality profile grabs an RSS season pack once.
#[tokio::test]
async fn a_main_only_rss_season_pack_is_grabbed() {
    let pack = "Quiet.Harbor.S01.1080p.WEB-DL-PACK";
    let season = whole_series(1);
    let fixture = series_profiles_fixture(SeriesProfilesSetup {
        name: "Quiet Harbor",
        main_profile: cutoff_projection_test_profile("p720", "720P"),
        added_profile: None,
        seasons: 1,
        main_wants: &season,
        added_wants: &[],
        indexer: TrackingIndexerClient::default().with_title_pack_titles([pack.to_string()]),
    })
    .await;

    fixture
        .app
        .run_scheduled_rss_sync()
        .await
        .expect("run RSS sync");

    let submissions = fixture.submissions.store.lock().await.clone();
    assert_eq!(submissions.len(), 1, "{submissions:?}");
    assert_eq!(
        submitted_titles(&fixture.submissions, &ProfileSlot::main()).await,
        vec![pack.to_string()]
    );
}

/// An operator's search for a title with an added profile asks each indexer
/// once and lists the answer judged for every profile, and a grab can name
/// either profile.
#[tokio::test]
async fn an_interactive_search_judges_one_answer_for_every_profile() {
    let fixture = multi_profile_fixture_with_profiles(
        true,
        "p720",
        vec![
            single_tier_profile("p720", "720P"),
            single_tier_profile("p1080", "1080P"),
        ],
    )
    .await;
    let added = fixture.added.clone().expect("added profile");
    let start = fixture
        .app
        .start_interactive_release_search(
            &fixture.user,
            crate::InteractiveReleaseSearchRequest {
                title_id: Some(fixture.title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("start");
    let done = crate::test_wait::wait_for("the interactive search to finish", || async {
        let snapshot = fixture
            .app
            .interactive_release_search(&fixture.user, &start.id)
            .await
            .expect("poll")
            .expect("job present");
        (snapshot.state != crate::InteractiveReleaseSearchState::Running).then_some(snapshot)
    })
    .await;

    assert_eq!(
        fixture.indexer.requested_indexer_id_sets().await.len(),
        1,
        "one indexer answer serves both profiles"
    );
    let main = done
        .results_for_profile(&ProfileSlot::main())
        .expect("main");
    let for_added = done.results_for_profile(&added).expect("added profile");
    assert_eq!(done.profile_results.len(), 1);
    assert_eq!(done.main_profile_name.as_deref(), Some("Profile p720"));
    assert_eq!(
        done.profile_results[0].quality_profile_name.as_deref(),
        Some("Profile p1080")
    );
    let decision = |label: &str, results: &[IndexerSearchResult]| {
        assert_eq!(results.len(), 1, "{label}: {results:?}");
        assert_eq!(results[0].title, RELEASE, "{label}");
        results[0]
            .quality_profile_decision
            .clone()
            .unwrap_or_else(|| panic!("{label}: judged"))
    };
    // A 1080p release is judged by each profile's own rules: outside the
    // 720P main profile, inside the 1080P added one.
    let main_decision = decision("main", main);
    let added_decision = decision("added", for_added);
    assert!(!main_decision.allowed, "{main_decision:?}");
    assert!(added_decision.allowed, "{added_decision:?}");

    let download_url = for_added[0].download_url.clone().expect("download url");
    for profile_slot in [ProfileSlot::main(), added] {
        let issued = fixture
            .app
            .issue_interactive_release_candidate_token_for_profile(
                &fixture.user,
                &start.id,
                &download_url,
                &fixture.title.id,
                None,
                None,
                &profile_slot,
            )
            .await
            .unwrap_or_else(|error| panic!("token for {profile_slot:?}: {error:?}"));
        assert_eq!(issued.title, RELEASE, "{profile_slot:?}");
    }
    let stray = ProfileSlot::parse_added("q00000000000000ff").expect("generated form");
    let error = fixture
        .app
        .issue_interactive_release_candidate_token_for_profile(
            &fixture.user,
            &start.id,
            &download_url,
            &fixture.title.id,
            None,
            None,
            &stray,
        )
        .await
        .expect_err("a profile the search did not judge");
    assert_eq!(
        error.validation_reason(),
        Some(crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code())
    );
}

/// A title with no added profile lists main's results only.
#[tokio::test]
async fn an_interactive_search_of_a_main_only_title_lists_main_only() {
    let fixture = multi_profile_fixture(false).await;
    let start = fixture
        .app
        .start_interactive_release_search(
            &fixture.user,
            crate::InteractiveReleaseSearchRequest {
                title_id: Some(fixture.title.id.clone()),
                ..Default::default()
            },
        )
        .await
        .expect("start");
    let done = crate::test_wait::wait_for("the interactive search to finish", || async {
        let snapshot = fixture
            .app
            .interactive_release_search(&fixture.user, &start.id)
            .await
            .expect("poll")
            .expect("job present");
        (snapshot.state != crate::InteractiveReleaseSearchState::Running).then_some(snapshot)
    })
    .await;
    assert!(done.profile_results.is_empty());
    assert_eq!(done.main_profile_name, None);
    assert_eq!(done.results.len(), 1, "{:?}", done.results);
}
