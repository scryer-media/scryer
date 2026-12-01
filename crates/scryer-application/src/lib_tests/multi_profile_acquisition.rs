//! Acquisition for a title that keeps more than one quality profile: each
//! profile is wanted, searched, judged and grabbed on its own.
//!
//! A download made for an added profile still imports under the main one;
//! these tests stop at the submission.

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
    indexer: FixedReleaseIndexerClient,
    added: Option<ProfileSlot>,
}

/// A movie under the main profile `p720`, and when `with_added_profile`, the
/// library adds `p1080` beside it. Every key of the title is wanted.
async fn multi_profile_fixture(with_added_profile: bool) -> MultiProfileFixture {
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
    let indexer = FixedReleaseIndexerClient::new(RELEASE)
        .with_fired_indexers(["acquisition-indexer"])
        .stamping_fired_indexer();
    let wanted = Arc::new(TrackingAcquisitionScopeStateRepo::default());
    let submissions = Arc::new(TrackingDownloadSubmissionRepo::default());
    let (app, user, _, _) = bootstrap_acquisition_tracking_with_profiles(
        Arc::new(StubDownloadClient::default()),
        submissions.clone(),
        Arc::new(TrackingPendingReleaseRepo::default()),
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
        indexer,
        added,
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
