use super::*;
use crate::error_reasons::profile_slots as reasons;
use crate::null_repositories::InMemoryQualityProfileSlotRepository;
use crate::{LibraryProfileSlotInput, TitleProfileSlotOverrideInput};
use scryer_domain::{ProfileSlot, ProfileSlotPlacement};

async fn profile_slot_app() -> (AppUseCase, User, Arc<InMemoryQualityProfileSlotRepository>) {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, r#""p720""#)
        .await;
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            cutoff_projection_test_profile("p720", "720p"),
            cutoff_projection_test_profile("p1080", "1080p"),
            cutoff_projection_test_profile("p480", "480p"),
        ])
        .await;
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        settings,
        quality_profiles,
        Arc::new(MockMediaFileRepo::default()),
    );
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    let app =
        app.with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    (app, user, slots)
}

fn movie_library_id() -> String {
    scryer_domain::default_library_id_for_facet(&MediaFacet::Movie)
}

fn slot_input(key: Option<&str>, profile: &str) -> LibraryProfileSlotInput {
    LibraryProfileSlotInput {
        profile_slot: key.map(str::to_string),
        quality_profile_id: profile.to_string(),
        position: None,
        placement: ProfileSlotPlacement::SameFolder,
    }
}

fn refusal(error: AppError) -> &'static str {
    error
        .validation_reason()
        .unwrap_or_else(|| panic!("expected a coded refusal, got {error:?}"))
}

#[tokio::test]
async fn a_library_adds_a_quality_profile_beside_its_main_one() {
    let (app, user, _) = profile_slot_app().await;
    let added = app
        .set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p1080"))
        .await
        .expect("add profile");
    assert!(!added.profile_slot.is_main());
    assert_eq!(
        ProfileSlot::parse_added(added.profile_slot.as_str()),
        Some(added.profile_slot.clone()),
        "keys are generated"
    );
    assert_eq!(added.position, 0);
    let listed = app
        .list_library_profile_slots(&user, &movie_library_id())
        .await
        .expect("list");
    assert_eq!(listed, vec![added.clone()]);

    // A second key goes after the first.
    let second = app
        .set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p480"))
        .await
        .expect("add second profile");
    assert_eq!(second.position, 1);
    assert_ne!(second.profile_slot, added.profile_slot);

    // Naming the key changes the quality profile behind it.
    let changed = app
        .set_library_profile_slot(
            &user,
            &movie_library_id(),
            slot_input(Some(added.profile_slot.as_str()), "p1080"),
        )
        .await
        .expect("change the first key");
    assert_eq!(changed.position, 0);
}

#[tokio::test]
async fn adding_a_quality_profile_refuses_with_a_reason() {
    let (app, user, _) = profile_slot_app().await;
    let library = movie_library_id();
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, slot_input(None, "p720"))
                .await
                .unwrap_err()
        ),
        reasons::SAME_AS_MAIN_PROFILE
    );
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, slot_input(None, "nope"))
                .await
                .unwrap_err()
        ),
        reasons::UNKNOWN_PROFILE
    );
    // A key is never chosen: a readable one is refused, and a well-formed
    // one the library does not add is unknown.
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, slot_input(Some("uhd"), "p1080"))
                .await
                .unwrap_err()
        ),
        reasons::INVALID_KEY
    );
    assert_eq!(
        refusal(
            app.set_library_profile_slot(
                &user,
                &library,
                slot_input(Some(ProfileSlot::new_added().as_str()), "p1080")
            )
            .await
            .unwrap_err()
        ),
        reasons::UNKNOWN_KEY
    );
    let mut second_root = slot_input(None, "p1080");
    second_root.placement = ProfileSlotPlacement::SecondRoot;
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, second_root)
                .await
                .unwrap_err()
        ),
        reasons::SECOND_ROOT_UNAVAILABLE
    );
    let uhd = app
        .set_library_profile_slot(&user, &library, slot_input(None, "p1080"))
        .await
        .expect("add profile");
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, slot_input(None, "p1080"))
                .await
                .unwrap_err()
        ),
        reasons::DUPLICATE_PROFILE
    );
    // Saving the same key again is not a duplicate.
    app.set_library_profile_slot(
        &user,
        &library,
        slot_input(Some(uhd.profile_slot.as_str()), "p1080"),
    )
    .await
    .expect("re-save the same key");
}

#[tokio::test]
async fn a_title_switches_an_added_quality_profile_off_or_fills_it_otherwise() {
    let (app, user, slots) = profile_slot_app().await;
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Film".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    slots.place_title(&title.id, &title.library_id);
    let uhd = app
        .set_library_profile_slot(&user, &title.library_id, slot_input(None, "p1080"))
        .await
        .expect("add profile")
        .profile_slot;

    assert_eq!(
        refusal(
            app.set_title_profile_slot_override(
                &user,
                &title.id,
                TitleProfileSlotOverrideInput {
                    profile_slot: ProfileSlot::new_added().as_str().into(),
                    enabled: true,
                    quality_profile_id: None,
                },
            )
            .await
            .unwrap_err()
        ),
        reasons::UNKNOWN_KEY
    );
    assert_eq!(
        refusal(
            app.set_title_profile_slot_override(
                &user,
                &title.id,
                TitleProfileSlotOverrideInput {
                    profile_slot: uhd.as_str().into(),
                    enabled: true,
                    quality_profile_id: Some("p720".into()),
                },
            )
            .await
            .unwrap_err()
        ),
        reasons::SAME_AS_MAIN_PROFILE
    );

    app.set_title_profile_slot_override(
        &user,
        &title.id,
        TitleProfileSlotOverrideInput {
            profile_slot: uhd.as_str().into(),
            enabled: true,
            quality_profile_id: Some("p480".into()),
        },
    )
    .await
    .expect("fill the key with another profile");
    let effective = app
        .services
        .library
        .quality_profile_slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await
        .unwrap()
        .remove(&title.id)
        .unwrap();
    assert_eq!(
        effective,
        vec![
            scryer_domain::EffectiveProfileSlot::Main,
            scryer_domain::EffectiveProfileSlot::Added {
                profile_slot: uhd.clone(),
                quality_profile_id: "p480".into(),
                placement: ProfileSlotPlacement::SameFolder,
            },
        ]
    );

    app.set_title_profile_slot_override(
        &user,
        &title.id,
        TitleProfileSlotOverrideInput {
            profile_slot: uhd.as_str().into(),
            enabled: false,
            quality_profile_id: None,
        },
    )
    .await
    .expect("switch the key off");
    let effective = app
        .services
        .library
        .quality_profile_slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await
        .unwrap()
        .remove(&title.id)
        .unwrap();
    assert_eq!(effective, vec![scryer_domain::EffectiveProfileSlot::Main]);

    assert!(
        app.remove_title_profile_slot_override(&user, &title.id, uhd.as_str())
            .await
            .unwrap()
    );
    assert!(
        app.remove_library_profile_slot(&user, &title.library_id, uhd.as_str())
            .await
            .unwrap()
    );
}

#[tokio::test]
async fn a_quality_profile_an_added_profile_uses_cannot_be_deleted() {
    let (app, user, _) = profile_slot_app().await;
    let added = app
        .set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p1080"))
        .await
        .expect("add profile");
    assert_eq!(
        refusal(
            app.delete_quality_profile(&user, "p1080")
                .await
                .unwrap_err()
        ),
        crate::error_reasons::settings::CANNOT_REMOVE_QUALITY_PROFILE_ADDED_PROFILE_REFERENCES
    );

    // Once the library no longer adds it, the delete goes ahead.
    app.remove_library_profile_slot(&user, &movie_library_id(), added.profile_slot.as_str())
        .await
        .expect("remove the added profile");
    app.delete_quality_profile(&user, "p1080")
        .await
        .expect("an unused quality profile is deleted");
}
