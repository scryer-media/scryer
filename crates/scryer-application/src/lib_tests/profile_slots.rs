use super::*;
use crate::null_repositories::InMemoryQualityProfileSlotRepository;
use crate::ports::QualityProfileSlotRepository;
use crate::{LibraryProfileSlotInput, TitleProfileSlotOverrideInput};
use scryer_domain::{ProfileSlot, ProfileSlotPlacement};

async fn profile_slot_app() -> (AppUseCase, User, Arc<InMemoryQualityProfileSlotRepository>) {
    let (app, user, slots, _) =
        profile_slot_app_with_movie_template(Some(PROFILE_NAMING_MOVIE_TEMPLATE)).await;
    (app, user, slots)
}

/// [`profile_slot_app`] with `movie_template` as the stored movie file name
/// template (`None` keeps the default), and the settings store.
async fn profile_slot_app_with_movie_template(
    movie_template: Option<&str>,
) -> (
    AppUseCase,
    User,
    Arc<InMemoryQualityProfileSlotRepository>,
    Arc<StoredSettingsRepo>,
) {
    let settings = Arc::new(StoredSettingsRepo::default());
    settings
        .set_value(SETTINGS_SCOPE_SYSTEM, QUALITY_PROFILE_ID_KEY, r#""p720""#)
        .await;
    if let Some(template) = movie_template {
        settings
            .set_scoped_value(
                SETTINGS_SCOPE_SYSTEM,
                RENAME_TEMPLATE_KEY,
                MediaFacet::Movie.as_str(),
                &format!("{template:?}"),
            )
            .await;
    }
    let quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    quality_profiles
        .set_profiles(vec![
            cutoff_projection_test_profile("p720", "720p"),
            cutoff_projection_test_profile("p1080", "1080p"),
            cutoff_projection_test_profile("p480", "480p"),
        ])
        .await;
    let (app, user, _) = bootstrap_with_cutoff_projection_state(
        settings.clone(),
        quality_profiles,
        Arc::new(MockMediaFileRepo::default()),
    );
    let slots = Arc::new(InMemoryQualityProfileSlotRepository::default());
    let app =
        app.with_test_overrides(|builder| builder.with_quality_profile_slot_store(slots.clone()));
    (app, user, slots, settings)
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
        crate::error_reasons::profile_slots::ProfileSlotsReason::SameAsMainProfile.code()
    );
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, slot_input(None, "nope"))
                .await
                .unwrap_err()
        ),
        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownProfile.code()
    );
    // A key is never chosen: a readable one is refused, and a well-formed
    // one the library does not add is unknown.
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, slot_input(Some("uhd"), "p1080"))
                .await
                .unwrap_err()
        ),
        crate::error_reasons::profile_slots::ProfileSlotsReason::InvalidKey.code()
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
        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code()
    );
    let mut second_root = slot_input(None, "p1080");
    second_root.placement = ProfileSlotPlacement::SecondRoot;
    assert_eq!(
        refusal(
            app.set_library_profile_slot(&user, &library, second_root)
                .await
                .unwrap_err()
        ),
        crate::error_reasons::profile_slots::ProfileSlotsReason::SecondRootUnavailable.code()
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
        crate::error_reasons::profile_slots::ProfileSlotsReason::DuplicateProfile.code()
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
        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownKey.code()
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
        crate::error_reasons::profile_slots::ProfileSlotsReason::SameAsMainProfile.code()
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

/// A saved quality profile that no longer exists, or that has since become
/// main's, never stops the title switching the added profile off; it is
/// still refused when the profile is switched on.
#[tokio::test]
async fn a_stale_saved_profile_never_stops_switching_an_added_profile_off() {
    let (app, user, slots) = profile_slot_app().await;
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Synthetic Stale Film".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    slots.place_title(&title.id, &title.library_id);
    let added = app
        .set_library_profile_slot(&user, &title.library_id, slot_input(None, "p1080"))
        .await
        .expect("add profile")
        .profile_slot;
    let choice = |enabled: bool, quality_profile_id: &str| TitleProfileSlotOverrideInput {
        profile_slot: added.as_str().into(),
        enabled,
        quality_profile_id: Some(quality_profile_id.into()),
    };

    for stale in ["synthetic-gone", "p720"] {
        let saved = app
            .set_title_profile_slot_override(&user, &title.id, choice(false, stale))
            .await
            .unwrap_or_else(|error| panic!("switch off keeping {stale}: {error:?}"));
        assert!(!saved.enabled);
    }
    assert_eq!(
        refusal(
            app.set_title_profile_slot_override(&user, &title.id, choice(true, "synthetic-gone"))
                .await
                .unwrap_err()
        ),
        crate::error_reasons::profile_slots::ProfileSlotsReason::UnknownProfile.code()
    );
}

#[tokio::test]
async fn a_quality_profile_an_added_profile_uses_cannot_be_deleted() {
    let (app, user, _) = profile_slot_app().await;
    let added = app
        .set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p1080"))
        .await
        .expect("add profile");
    let error = app
        .delete_quality_profile(&user, "p1080")
        .await
        .unwrap_err();
    assert_eq!(
        error.refusal_facts(),
        [
            crate::RefusalFact::new(
                crate::error_reasons::settings::ADDED_PROFILE_REFERENCE_QUALITY_PROFILE_ID_FACT,
                "p1080",
            ),
            crate::RefusalFact::new(
                crate::error_reasons::settings::ADDED_PROFILE_REFERENCE_LIBRARY_ID_FACT,
                movie_library_id(),
            ),
        ]
    );
    assert_eq!(
        refusal(error),
        crate::SettingsReason::CannotRemoveQualityProfileAddedProfileReferences.code()
    );

    // Once the library no longer adds it, the delete goes ahead.
    app.remove_library_profile_slot(&user, &movie_library_id(), added.profile_slot.as_str())
        .await
        .expect("remove the added profile");
    app.delete_quality_profile(&user, "p1080")
        .await
        .expect("an unused quality profile is deleted");
}

/// A movie template that cannot tell a title's quality profiles apart.
const BARE_MOVIE_TEMPLATE: &str = "{title} ({year}) - {quality}.{ext}";

/// The default movie template names an added quality profile, so a library
/// adds a same-folder profile without editing it.
#[tokio::test]
async fn the_default_template_allows_a_same_folder_quality_profile() {
    let (app, user, slots, _) = profile_slot_app_with_movie_template(None).await;
    app.set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p1080"))
        .await
        .expect("the default template names the profile");
    assert_eq!(
        slots
            .list_library_profile_slots(&movie_library_id())
            .await
            .unwrap()
            .len(),
        1
    );
}

/// A library cannot keep an added quality profile's files beside the main
/// profile's while the facet's file name template cannot tell them apart.
#[tokio::test]
async fn a_same_folder_quality_profile_needs_a_template_that_names_it() {
    let after_dot = "{title} ({year}) - {quality}{?quality_profile:.{quality_profile}}.{ext}";
    for template in [Some(BARE_MOVIE_TEMPLATE), Some(after_dot)] {
        let (app, user, slots, _) = profile_slot_app_with_movie_template(template).await;
        assert_eq!(
            refusal(
                app.set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p1080"))
                    .await
                    .unwrap_err()
            ),
            crate::error_reasons::profile_slots::ProfileSlotsReason::SameFolderTemplateLacksQualityProfile.code(),
            "{template:?}"
        );
        assert!(
            slots
                .list_library_profile_slots(&movie_library_id())
                .await
                .unwrap()
                .is_empty(),
            "{template:?}"
        );
    }
}

/// A title cannot switch on a same-folder added quality profile while the
/// facet's file name template cannot tell it from the main profile's; it can
/// still switch one off.
#[tokio::test]
async fn a_title_cannot_switch_on_a_same_folder_quality_profile_without_the_token() {
    let (app, user, slots, _) =
        profile_slot_app_with_movie_template(Some(BARE_MOVIE_TEMPLATE)).await;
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
    // Stored as a library whose template was changed by other means would hold it.
    let added = ProfileSlot::new_added();
    slots
        .upsert_library_profile_slot(&scryer_domain::LibraryProfileSlot {
            library_id: title.library_id.clone(),
            profile_slot: added.clone(),
            quality_profile_id: "p1080".into(),
            position: 0,
            placement: ProfileSlotPlacement::SameFolder,
        })
        .await
        .unwrap();
    let choice = |enabled| TitleProfileSlotOverrideInput {
        profile_slot: added.as_str().into(),
        enabled,
        quality_profile_id: None,
    };

    assert_eq!(
        refusal(
            app.set_title_profile_slot_override(&user, &title.id, choice(true))
                .await
                .unwrap_err()
        ),
        crate::error_reasons::profile_slots::ProfileSlotsReason::SameFolderTemplateLacksQualityProfile.code()
    );
    assert!(
        slots
            .list_title_profile_slot_overrides(&title.id)
            .await
            .unwrap()
            .is_empty()
    );
    app.set_title_profile_slot_override(&user, &title.id, choice(false))
        .await
        .expect("switching it off is always allowed");
}

/// A refused file name template leaves every setting of the save as it was,
/// and the stored template can always be saved again unchanged.
#[tokio::test]
async fn a_refused_template_saves_nothing_and_the_stored_one_saves_again() {
    let (app, user, _, settings) =
        profile_slot_app_with_movie_template(Some(PROFILE_NAMING_MOVIE_TEMPLATE)).await;
    app.set_library_profile_slot(&user, &movie_library_id(), slot_input(None, "p1080"))
        .await
        .expect("add profile");
    let save = |rename_template: &str| UpdateMediaSettings {
        folder_template: Some("{title} [{year}]".into()),
        rename_enabled: Some(false),
        rename_template: Some(rename_template.into()),
        ..empty_update_media_settings()
    };

    for (template, reason) in [
        (
            "{title} ({year}) - {quality}.{ext}",
            crate::LibraryReason::TemplateQualityProfileTokenRequired.code(),
        ),
        (
            "{title} ({year}) - {quality}{?quality_profile:.{quality_profile}}.{ext}",
            crate::LibraryReason::TemplateQualityProfileTokenAfterDot.code(),
        ),
    ] {
        settings.reset_write_log();
        assert_eq!(
            refusal(
                app.update_media_settings(&user, MediaFacet::Movie, save(template))
                    .await
                    .unwrap_err()
            ),
            reason,
            "{template}"
        );
        assert!(settings.write_log().is_empty(), "{template}");
    }

    // A template stored before the rule could apply is saved again as it is,
    // so the facet's other settings stay savable.
    let bare = "{title} ({year}) - {quality}.{ext}";
    settings
        .set_scoped_value(
            SETTINGS_SCOPE_SYSTEM,
            RENAME_TEMPLATE_KEY,
            MediaFacet::Movie.as_str(),
            &format!("{bare:?}"),
        )
        .await;
    settings.reset_write_log();
    app.update_media_settings(&user, MediaFacet::Movie, save(bare))
        .await
        .expect("the stored template saves again");
    assert!(
        settings
            .write_log()
            .contains(&FOLDER_TEMPLATE_KEY.to_string())
    );
}

#[tokio::test]
async fn a_bulk_switch_changes_an_added_quality_profile_for_many_titles_at_once() {
    let (app, user, slots) = profile_slot_app().await;
    let mut titles = Vec::new();
    for name in ["Synthetic Film A", "Synthetic Film B", "Synthetic Film C"] {
        titles.push(
            app.add_title(
                &user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create title"),
        );
    }
    let (first, second, unplaced) = (&titles[0], &titles[1], &titles[2]);
    slots.place_title(&first.id, &first.library_id);
    slots.place_title(&second.id, &second.library_id);
    let uhd = app
        .set_library_profile_slot(&user, &first.library_id, slot_input(None, "p1080"))
        .await
        .expect("add profile")
        .profile_slot;
    let effective = |title_id: String| {
        let slots = slots.clone();
        async move {
            slots
                .effective_profile_slots_for_titles(std::slice::from_ref(&title_id))
                .await
                .unwrap()
                .remove(&title_id)
                .unwrap()
        }
    };

    // Off for the selection: titles the library adds it for change in one
    // write; the rest are counted by reason.
    let ids = vec![
        first.id.clone(),
        second.id.clone(),
        unplaced.id.clone(),
        "synthetic-missing-title".to_string(),
    ];
    let outcome = app
        .set_titles_added_quality_profile_enabled(&user, &ids, "p1080", false)
        .await
        .expect("switch off");
    assert_eq!(outcome.changed, 2);
    assert_eq!(outcome.unchanged, 0);
    assert_eq!(
        outcome.skipped,
        vec![
            crate::BulkQualityProfileSwitchSkip {
                reason: crate::error_reasons::profile_slots::ProfileSlotsReason::NotAddedByLibrary,
                count: 1,
            },
            crate::BulkQualityProfileSwitchSkip {
                reason: crate::error_reasons::profile_slots::ProfileSlotsReason::TitleNotFound,
                count: 1,
            },
        ]
    );
    assert_eq!(
        slots
            .bulk_switch_writes
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );
    assert_eq!(
        effective(first.id.clone()).await,
        vec![scryer_domain::EffectiveProfileSlot::Main]
    );
    assert_eq!(
        effective(second.id.clone()).await,
        vec![scryer_domain::EffectiveProfileSlot::Main]
    );

    // A title that chose another quality profile for the key while it was
    // off is not switched back on by naming the library's.
    app.set_title_profile_slot_override(
        &user,
        &first.id,
        TitleProfileSlotOverrideInput {
            profile_slot: uhd.as_str().into(),
            enabled: false,
            quality_profile_id: Some("p720".into()),
        },
    )
    .await
    .expect("keep a choice while off");
    let outcome = app
        .set_titles_added_quality_profile_enabled(
            &user,
            &[first.id.clone(), second.id.clone()],
            "p1080",
            true,
        )
        .await
        .expect("switch on");
    assert_eq!(outcome.changed, 1);
    assert_eq!(
        outcome.skipped,
        vec![crate::BulkQualityProfileSwitchSkip {
            reason: crate::error_reasons::profile_slots::ProfileSlotsReason::TitleChoseOtherProfile,
            count: 1,
        }]
    );
    assert_eq!(
        effective(second.id.clone()).await,
        vec![
            scryer_domain::EffectiveProfileSlot::Main,
            scryer_domain::EffectiveProfileSlot::Added {
                profile_slot: uhd.clone(),
                quality_profile_id: "p1080".into(),
                placement: ProfileSlotPlacement::SameFolder,
            },
        ]
    );
    assert_eq!(
        effective(first.id.clone()).await,
        vec![scryer_domain::EffectiveProfileSlot::Main]
    );

    // Asking again changes nothing and writes nothing.
    let outcome = app
        .set_titles_added_quality_profile_enabled(
            &user,
            std::slice::from_ref(&second.id),
            "p1080",
            true,
        )
        .await
        .expect("switch on again");
    assert_eq!(outcome.changed, 0);
    assert_eq!(outcome.unchanged, 1);
    assert_eq!(
        slots
            .bulk_switch_writes
            .load(std::sync::atomic::Ordering::SeqCst),
        2
    );

    let too_many = (0..=crate::MAX_BULK_QUALITY_PROFILE_SWITCH_TITLES)
        .map(|index| format!("synthetic-title-{index}"))
        .collect::<Vec<_>>();
    assert_eq!(
        refusal(
            app.set_titles_added_quality_profile_enabled(&user, &too_many, "p1080", false)
                .await
                .unwrap_err()
        ),
        crate::error_reasons::profile_slots::ProfileSlotsReason::BulkTooManyTitles.code()
    );
}

/// Grab and import notifications of an added quality profile carry its name:
/// the profile the title chose for the key, else the library's. A main
/// quality profile notification carries none.
#[tokio::test]
async fn file_notifications_name_the_added_quality_profile_they_belong_to() {
    let (app, user, slots) = profile_slot_app().await;
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Quiet Harbor".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    slots.place_title(&title.id, &title.library_id);
    let library_key = app
        .set_library_profile_slot(&user, &title.library_id, slot_input(None, "p1080"))
        .await
        .expect("add profile")
        .profile_slot;
    let second_key = app
        .set_library_profile_slot(&user, &title.library_id, slot_input(None, "p480"))
        .await
        .expect("add second profile")
        .profile_slot;

    let snapshot = scryer_domain::TitleContextSnapshot {
        title_name: title.name.clone(),
        facet: MediaFacet::Movie,
        external_ids: scryer_domain::DomainExternalIds::default(),
        poster_url: None,
        year: None,
    };
    let event = |payload: scryer_domain::DomainEventPayload| scryer_domain::DomainEvent {
        sequence: 1,
        event_id: "synthetic-event".into(),
        occurred_at: chrono::Utc::now(),
        actor_kind: scryer_domain::DomainEventActorKind::System,
        actor_user_id: None,
        actor_display_name: "System".into(),
        title_id: Some(title.id.clone()),
        facet: Some(MediaFacet::Movie),
        correlation_id: None,
        causation_id: None,
        schema_version: 1,
        stream: scryer_domain::DomainEventStream::Global,
        payload,
    };
    let import = |profile_slot: ProfileSlot| {
        event(scryer_domain::DomainEventPayload::ImportCompleted(
            scryer_domain::ImportCompletedEventData {
                title: snapshot.clone(),
                media_updates: Vec::new(),
                imported_count: 1,
                import_id: None,
                source_system: None,
                source_ref: None,
                source_title: Some("Quiet.Harbor.2001.1080p".into()),
                source_path: None,
                dest_path: None,
                quality: None,
                episode_ids: Vec::new(),
                size_bytes: None,
                upgrade: false,
                file_placements: Vec::new(),
                profile_slot,
            },
        ))
    };
    let grab = |profile_slot: ProfileSlot| {
        event(scryer_domain::DomainEventPayload::ReleaseGrabbed(
            scryer_domain::ReleaseGrabbedEventData {
                title: snapshot.clone(),
                source_title: Some("Quiet.Harbor.2001.480p".into()),
                source_hint: None,
                source_provider: None,
                download_id: None,
                episode_ids: Vec::new(),
                release_facts: None,
                profile_slot,
            },
        ))
    };
    let name = |event: scryer_domain::DomainEvent| {
        let app = app.clone();
        async move {
            crate::notifications::dispatcher::enriched_notification_payload(&app, &event)
                .await
                .expect("a file event is notified")
                .quality_profile_name
        }
    };

    assert_eq!(
        name(import(library_key.clone())).await.as_deref(),
        Some("Profile p1080")
    );
    assert_eq!(
        name(grab(second_key)).await.as_deref(),
        Some("Profile p480")
    );
    assert_eq!(name(import(ProfileSlot::main())).await, None);
    assert_eq!(name(grab(ProfileSlot::main())).await, None);

    // The title's own choice for a key names the profile it chose.
    app.set_title_profile_slot_override(
        &user,
        &title.id,
        TitleProfileSlotOverrideInput {
            profile_slot: library_key.as_str().into(),
            enabled: false,
            quality_profile_id: Some("p720".into()),
        },
    )
    .await
    .expect("choose another profile while off");
    assert_eq!(
        name(import(library_key)).await.as_deref(),
        Some("Profile p720")
    );
}

/// A key switched off may save the quality profile another key uses: a bulk
/// switch-off of that profile turns off the key that is on, not the saved
/// choice of the key already off.
#[tokio::test]
async fn a_bulk_switch_off_turns_off_the_key_that_is_on() {
    let (app, user, slots) = profile_slot_app().await;
    let title = app
        .add_title(
            &user,
            NewTitle {
                name: "Quiet Harbor".into(),
                facet: MediaFacet::Movie,
                monitored: true,
                ..Default::default()
            },
        )
        .await
        .expect("create title");
    slots.place_title(&title.id, &title.library_id);
    let off_key = app
        .set_library_profile_slot(&user, &title.library_id, slot_input(None, "p1080"))
        .await
        .expect("add the first profile")
        .profile_slot;
    let on_key = app
        .set_library_profile_slot(&user, &title.library_id, slot_input(None, "p480"))
        .await
        .expect("add the second profile")
        .profile_slot;
    app.set_title_profile_slot_override(
        &user,
        &title.id,
        TitleProfileSlotOverrideInput {
            profile_slot: off_key.as_str().into(),
            enabled: false,
            quality_profile_id: Some("p480".into()),
        },
    )
    .await
    .expect("save the second key's profile on the key that is off");

    let outcome = app
        .set_titles_added_quality_profile_enabled(
            &user,
            std::slice::from_ref(&title.id),
            "p480",
            false,
        )
        .await
        .expect("switch off");
    assert_eq!(outcome.changed, 1);
    assert_eq!(outcome.unchanged, 0);
    assert!(outcome.skipped.is_empty());
    let effective = slots
        .effective_profile_slots_for_titles(std::slice::from_ref(&title.id))
        .await
        .unwrap()
        .remove(&title.id)
        .unwrap();
    assert_eq!(effective, vec![scryer_domain::EffectiveProfileSlot::Main]);
    assert!(
        !effective.iter().any(|slot| matches!(
            slot,
            scryer_domain::EffectiveProfileSlot::Added { profile_slot, .. } if *profile_slot == on_key
        )),
        "the key that was on is off"
    );
}

/// A bulk switch names a quality profile: a title that chose another one for
/// the key is left alone, and one whose own choice is the named profile is
/// switched under that key.
#[tokio::test]
async fn a_bulk_switch_leaves_a_title_that_chose_another_quality_profile_alone() {
    let (app, user, slots) = profile_slot_app().await;
    let mut titles = Vec::new();
    for name in ["Quiet Harbor", "Amber Coast"] {
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: name.into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create title");
        slots.place_title(&title.id, &title.library_id);
        titles.push(title);
    }
    let (chose_other, follows_library) = (&titles[0], &titles[1]);
    let key = app
        .set_library_profile_slot(&user, &chose_other.library_id, slot_input(None, "p1080"))
        .await
        .expect("add profile")
        .profile_slot;
    app.set_title_profile_slot_override(
        &user,
        &chose_other.id,
        TitleProfileSlotOverrideInput {
            profile_slot: key.as_str().into(),
            enabled: true,
            quality_profile_id: Some("p480".into()),
        },
    )
    .await
    .expect("choose another quality profile for the key");
    let own_choice = scryer_domain::TitleProfileSlotOverride {
        title_id: chose_other.id.clone(),
        profile_slot: key.clone(),
        enabled: true,
        quality_profile_id: Some("p480".into()),
    };
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&chose_other.id)
            .await
            .unwrap(),
        vec![own_choice.clone()]
    );

    let outcome = app
        .set_titles_added_quality_profile_enabled(
            &user,
            &[chose_other.id.clone(), follows_library.id.clone()],
            "p1080",
            false,
        )
        .await
        .expect("switch off");
    assert_eq!(outcome.changed, 1);
    assert_eq!(outcome.unchanged, 0);
    assert_eq!(
        outcome.skipped,
        vec![crate::BulkQualityProfileSwitchSkip {
            reason: crate::error_reasons::profile_slots::ProfileSlotsReason::TitleChoseOtherProfile,
            count: 1,
        }]
    );
    // Its choice and its switch stay as they were; only the sibling is
    // written.
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&chose_other.id)
            .await
            .unwrap(),
        vec![own_choice]
    );
    assert_eq!(
        slots
            .effective_profile_slots_for_titles(std::slice::from_ref(&chose_other.id))
            .await
            .unwrap()
            .remove(&chose_other.id)
            .unwrap(),
        vec![
            scryer_domain::EffectiveProfileSlot::Main,
            scryer_domain::EffectiveProfileSlot::Added {
                profile_slot: key.clone(),
                quality_profile_id: "p480".into(),
                placement: ProfileSlotPlacement::SameFolder,
            },
        ]
    );
    assert_eq!(
        slots
            .effective_profile_slots_for_titles(std::slice::from_ref(&follows_library.id))
            .await
            .unwrap()
            .remove(&follows_library.id)
            .unwrap(),
        vec![scryer_domain::EffectiveProfileSlot::Main]
    );
    assert_eq!(
        slots
            .bulk_switch_writes
            .load(std::sync::atomic::Ordering::SeqCst),
        1
    );

    // Naming the quality profile the title chose switches it under that key.
    let outcome = app
        .set_titles_added_quality_profile_enabled(
            &user,
            std::slice::from_ref(&chose_other.id),
            "p480",
            false,
        )
        .await
        .expect("switch off the chosen profile");
    assert_eq!(outcome.changed, 1);
    assert!(outcome.skipped.is_empty());
    assert_eq!(
        slots
            .list_title_profile_slot_overrides(&chose_other.id)
            .await
            .unwrap(),
        vec![scryer_domain::TitleProfileSlotOverride {
            title_id: chose_other.id.clone(),
            profile_slot: key,
            enabled: false,
            quality_profile_id: Some("p480".into()),
        }]
    );
}
