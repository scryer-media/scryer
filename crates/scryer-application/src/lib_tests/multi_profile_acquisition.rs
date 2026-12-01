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
        Some(crate::error_reasons::profile_slots::UNKNOWN_KEY)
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
    added: ProfileSlot,
    episode_ids: Vec<String>,
    submissions: Arc<TrackingDownloadSubmissionRepo>,
}

/// A four-episode series whose indexer offers `pack` for its season. Main
/// wants the episodes in `main_wants`, the added profile those in
/// `added_wants` (episode numbers, 1-based).
async fn series_pack_fixture(
    pack: &str,
    main_wants: &[u32],
    added_wants: &[u32],
) -> SeriesPackFixture {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, r#""p720""#)
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            cutoff_projection_test_profile("p720", "720P"),
            cutoff_projection_test_profile("p1080", "1080P"),
        ])
        .await;
    let indexer =
        Arc::new(TrackingIndexerClient::default().with_season_pack_titles([pack.to_string()]));
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (app, user, _, _) = bootstrap_acquisition_tracking_with_profiles(
        Arc::new(StubDownloadClient::default().with_unique_job_ids()),
        submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
        wanted.clone(),
        indexer,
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
                name: "Synthetic Profile Reef".into(),
                facet: MediaFacet::Series,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create series");
    slots.place_title(&title.id, &title.library_id);
    let added = ProfileSlot::parse_added("q00000000000000b2").expect("generated form");
    slots
        .upsert_library_profile_slot(&LibraryProfileSlot {
            library_id: title.library_id.clone(),
            profile_slot: added.clone(),
            quality_profile_id: "p1080".to_string(),
            position: 0,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .expect("add the profile");
    let season = app
        .services
        .catalog
        .shows
        .create_collection(Collection {
            id: Id::new().0,
            title_id: title.id.clone(),
            collection_type: CollectionType::Season,
            collection_index: "1".to_string(),
            label: Some("Season 1".to_string()),
            ordered_path: None,
            narrative_order: Some("1".to_string()),
            first_episode_number: Some("1".to_string()),
            last_episode_number: Some("4".to_string()),
            monitored: true,
            created_at: Utc::now(),
        })
        .await
        .expect("create season");
    let mut episode_ids = Vec::new();
    for number in 1..=4u32 {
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
                season_number: Some("1".to_string()),
                episode_label: Some(format!("S01E{number:02}")),
                title: Some(format!("S01E{number:02}")),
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
        if main_wants.contains(&number) {
            keys.push(ProfileSlot::main());
        }
        if added_wants.contains(&number) {
            keys.push(added.clone());
        }
        for key in keys {
            wanted
                .upsert_acquisition_scope_state(&AcquisitionScopeState {
                    episode_id: Some(episode.id.clone()),
                    collection_id: Some(season.id.clone()),
                    season_number: Some("1".to_string()),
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
    SeriesPackFixture {
        app,
        added,
        episode_ids,
        submissions,
    }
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
            50,
            0,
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
        Some(crate::error_reasons::profile_slots::UNKNOWN_KEY)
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
        scan_status: "scanned".to_string(),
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
