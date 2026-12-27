use super::*;
use crate::transcode_profiles::refusal;
use crate::transcode_profiles::{
    TranscodeEffort, TranscodeOriginal, TranscodeProfileDraft, TranscodeQualityPreset,
};

fn draft(name: &str) -> TranscodeProfileDraft {
    crate::transcode_profiles::tests::simple_draft(name)
}

/// Saves the built-in default quality profile, as settings bootstrap does on
/// every start, so a transcode choice for it has a stored row to live with.
async fn save_default_quality_profile(app: &AppUseCase, admin: &User) {
    app.save_quality_profile_settings(
        admin,
        crate::SaveQualityProfileSettings {
            profiles: vec![crate::builtin_default_quality_profile()],
            replace_existing: true,
            global_profile_id: None,
            category_selections: Vec::new(),
            global_scoring_persona: None,
            category_persona_selections: Vec::new(),
        },
    )
    .await
    .expect("default quality profile saved");
}

fn without_catalog_settings() -> User {
    let mut user = test_admin_user();
    user.authorization.app = AppPermissionMask::from_permissions([AppPermission::ManageUsers]);
    user
}

#[tokio::test]
async fn transcode_profiles_are_created_listed_and_named_uniquely() {
    let (app, admin) = bootstrap();

    let created = app
        .create_transcode_profile(&admin, draft("  Archive  "))
        .await
        .expect("created");
    assert_eq!(created.name, "Archive");
    assert_eq!(created.revision, 1);

    let error = app
        .create_transcode_profile(&admin, draft("ARCHIVE"))
        .await
        .expect_err("a name differing only in case is taken");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::TranscodeProfileReason::NameTaken.code())
    );

    let error = app
        .create_transcode_profile(&admin, draft(""))
        .await
        .expect_err("a blank name is refused");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::TranscodeProfileReason::NameRequired.code())
    );

    app.create_transcode_profile(&admin, draft("Animation"))
        .await
        .expect("created");
    let names = app
        .list_transcode_profiles(&admin)
        .await
        .expect("listed")
        .into_iter()
        .map(|profile| profile.name)
        .collect::<Vec<_>>();
    assert_eq!(names, ["Animation", "Archive"]);
}

#[tokio::test]
async fn a_revision_rises_only_when_what_the_profile_produces_changes() {
    let (app, admin) = bootstrap();
    let created = app
        .create_transcode_profile(&admin, draft("Archive"))
        .await
        .expect("created");

    let renamed = app
        .update_transcode_profile(&admin, &created.id, draft("Archive copy"))
        .await
        .expect("renamed");
    assert_eq!(renamed.name, "Archive copy");
    assert_eq!(renamed.revision, 1);
    assert_eq!(renamed.created_at, created.created_at);

    let mut smaller = draft("Archive copy");
    smaller.video.as_mut().unwrap().quality_preset = Some(TranscodeQualityPreset::SmallFile);
    let changed = app
        .update_transcode_profile(&admin, &created.id, smaller)
        .await
        .expect("changed");
    assert_eq!(changed.revision, 2);

    let error = app
        .update_transcode_profile(&admin, "missing", draft("Missing"))
        .await
        .expect_err("an unknown id");
    assert_eq!(
        error.reason(),
        Some(refusal::TranscodeProfileReason::NotFound.code())
    );
}

#[tokio::test]
async fn a_quality_profile_names_a_transcode_profile_as_data_only() {
    let (app, admin) = bootstrap();
    let profile = app
        .create_transcode_profile(&admin, draft("Archive"))
        .await
        .expect("created");

    let stored = app
        .set_quality_profile_transcoding(
            &admin,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            Some((profile.id.clone(), Some(TranscodeOriginal::Delete))),
        )
        .await
        .expect("stored")
        .expect("a choice");
    assert_eq!(stored.transcode_profile_id, profile.id);
    assert_eq!(stored.original, TranscodeOriginal::Delete);
    assert!(stored.removes_original());
    assert_eq!(
        app.list_quality_profile_transcodings(&admin)
            .await
            .expect("listed"),
        vec![stored.clone()]
    );

    let error = app
        .delete_transcode_profile(&admin, &profile.id)
        .await
        .expect_err("a quality profile still uses it");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::TranscodeProfileReason::InUse.code())
    );
    assert!(
        error
            .refusal_facts()
            .iter()
            .any(|fact| fact.key == refusal::QUALITY_PROFILE_COUNT_FACT
                && fact.value == crate::RefusalFactValue::Text("1".to_string()))
    );

    let error = app
        .set_quality_profile_transcoding(
            &admin,
            "no-such-quality-profile",
            Some((profile.id.clone(), Some(TranscodeOriginal::Keep))),
        )
        .await
        .expect_err("an unknown quality profile");
    assert_eq!(
        error.reason(),
        Some(refusal::TranscodeProfileReason::QualityProfileNotFound.code())
    );

    let error = app
        .set_quality_profile_transcoding(
            &admin,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            Some((
                "no-such-transcode-profile".to_string(),
                Some(TranscodeOriginal::Keep),
            )),
        )
        .await
        .expect_err("an unknown transcode profile");
    assert_eq!(
        error.reason(),
        Some(refusal::TranscodeProfileReason::NotFound.code())
    );

    let error = app
        .set_quality_profile_transcoding(
            &admin,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            Some((profile.id.clone(), None)),
        )
        .await
        .expect_err("keep or delete has no default");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::TranscodeProfileReason::OriginalNotChosen.code())
    );
    assert_eq!(
        app.list_quality_profile_transcodings(&admin)
            .await
            .expect("listed"),
        vec![stored.clone()],
        "a refused save leaves the stored choice as it was"
    );

    let cleared = app
        .set_quality_profile_transcoding(&admin, crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID, None)
        .await
        .expect("cleared");
    assert_eq!(cleared, None);
    assert!(
        app.list_quality_profile_transcodings(&admin)
            .await
            .expect("listed")
            .is_empty()
    );
    app.delete_transcode_profile(&admin, &profile.id)
        .await
        .expect("deleted once unused");
    let error = app
        .delete_transcode_profile(&admin, &profile.id)
        .await
        .expect_err("already gone");
    assert_eq!(
        error.reason(),
        Some(refusal::TranscodeProfileReason::NotFound.code())
    );
}

#[tokio::test]
async fn transcode_profiles_need_catalog_settings_permission() {
    let (app, admin) = bootstrap();
    let profile = app
        .create_transcode_profile(&admin, draft("Archive"))
        .await
        .expect("created");
    let actor = without_catalog_settings();

    assert!(app.list_transcode_profiles(&actor).await.is_err());
    assert!(
        app.create_transcode_profile(&actor, draft("Other"))
            .await
            .is_err()
    );
    let mut changed = draft("Archive");
    changed.video.as_mut().unwrap().effort = TranscodeEffort::Slow;
    assert!(
        app.update_transcode_profile(&actor, &profile.id, changed)
            .await
            .is_err()
    );
    assert!(
        app.delete_transcode_profile(&actor, &profile.id)
            .await
            .is_err()
    );
    assert!(app.list_quality_profile_transcodings(&actor).await.is_err());
    assert!(
        app.set_quality_profile_transcoding(
            &actor,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            Some((profile.id.clone(), Some(TranscodeOriginal::Keep))),
        )
        .await
        .is_err()
    );
    assert_eq!(
        app.list_transcode_profiles(&admin)
            .await
            .expect("listed")
            .len(),
        1
    );
}

/// A built-in default shown while no quality profile is stored has no row to
/// keep a choice with, so the choice is refused rather than dropped by the
/// next save; once the profile is saved the same choice is kept.
#[tokio::test]
async fn a_choice_for_an_unsaved_built_in_quality_profile_is_refused() {
    let (mut app, admin) = bootstrap();
    // No stored quality profile: the built-ins are offered from memory.
    app.services.config.quality_profiles = Arc::new(StoredQualityProfileRepo::default());
    let profile = app
        .create_transcode_profile(&admin, draft("Archive"))
        .await
        .expect("created");
    let choose = || {
        app.set_quality_profile_transcoding(
            &admin,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            Some((profile.id.clone(), Some(TranscodeOriginal::Keep))),
        )
    };

    let error = choose()
        .await
        .expect_err("the built-in default is not saved");
    assert_eq!(
        error.validation_reason(),
        Some(refusal::TranscodeProfileReason::QualityProfileNotSaved.code())
    );
    assert!(
        app.list_quality_profile_transcodings(&admin)
            .await
            .expect("listed")
            .is_empty()
    );
    // Clearing a choice it never had stays allowed.
    assert_eq!(
        app.set_quality_profile_transcoding(
            &admin,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            None
        )
        .await
        .expect("cleared"),
        None
    );

    save_default_quality_profile(&app, &admin).await;
    let stored = choose().await.expect("stored").expect("a choice");
    save_default_quality_profile(&app, &admin).await;
    assert_eq!(
        app.list_quality_profile_transcodings(&admin)
            .await
            .expect("listed"),
        vec![stored],
        "saving the quality profile again keeps the choice"
    );
}

#[tokio::test]
async fn a_transcode_profile_is_used_by_the_quality_profiles_that_choose_it() {
    let (app, admin) = bootstrap();
    save_default_quality_profile(&app, &admin).await;
    let archive = app
        .create_transcode_profile(&admin, draft("Archive"))
        .await
        .expect("created");
    let unused = app
        .create_transcode_profile(&admin, draft("Unused"))
        .await
        .expect("created");
    app.set_quality_profile_transcoding(
        &admin,
        crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
        Some((archive.id.clone(), Some(TranscodeOriginal::Keep))),
    )
    .await
    .expect("stored");

    let usage = app
        .transcode_profile_usage(&admin, &[archive.clone(), unused.clone()])
        .await
        .expect("usage");
    let default_profile = crate::builtin_default_quality_profile();
    assert_eq!(
        usage[&archive.id].quality_profiles,
        vec![crate::transcode_profiles::TranscodeProfileUser {
            id: default_profile.id,
            name: default_profile.name,
        }]
    );
    assert!(usage[&unused.id].quality_profiles.is_empty());

    assert!(
        app.transcode_profile_usage(&without_catalog_settings(), &[archive])
            .await
            .is_err(),
        "needs catalog settings"
    );
}

#[tokio::test]
async fn expert_arguments_take_the_system_settings_permission() {
    let (app, admin) = bootstrap();
    let mut catalog_only = test_admin_user();
    catalog_only.authorization.app =
        AppPermissionMask::from_permissions([AppPermission::ManageCatalogSettings]);
    let expert = || {
        crate::transcode_profiles::tests::expert_arguments_draft(
            Some("-c:v libsvtav1 -crf 28"),
            None,
        )
    };

    let error = app
        .create_transcode_profile(&catalog_only, expert())
        .await
        .expect_err("catalog settings alone may not write Expert");
    assert_eq!(
        error.reason(),
        Some(refusal::TranscodeProfileReason::ExpertNotPermitted.code())
    );
    let created = app
        .create_transcode_profile(&admin, expert())
        .await
        .expect("an administrator writes Expert");

    let mut renamed = expert();
    renamed.name = "Renamed".to_string();
    let error = app
        .update_transcode_profile(&catalog_only, &created.id, renamed)
        .await
        .expect_err("still Expert");
    assert_eq!(
        error.reason(),
        Some(refusal::TranscodeProfileReason::ExpertNotPermitted.code())
    );

    // Lowering it to Simple, then deleting it, takes catalog settings only.
    let lowered = app
        .update_transcode_profile(&catalog_only, &created.id, draft("Expert"))
        .await
        .expect("lowered");
    assert_eq!(
        lowered.level,
        Some(crate::transcode_profiles::TranscodeLevel::Simple)
    );
    let second = app
        .create_transcode_profile(&admin, {
            let mut second = expert();
            second.name = "Second".to_string();
            second
        })
        .await
        .expect("created");
    app.delete_transcode_profile(&catalog_only, &second.id)
        .await
        .expect("deleting takes catalog settings only");
}

/// A disc read for a title that inherits its quality profile copies with
/// the profile the title resolves to, as acquisition does; a profile with no
/// transcode policy is refused with its code, named or inherited.
#[tokio::test]
async fn a_disc_read_for_an_inheriting_title_uses_the_profile_it_resolves_to() {
    let (app, admin) = bootstrap();
    app.save_quality_profile_settings(
        &admin,
        crate::SaveQualityProfileSettings {
            profiles: vec![
                crate::builtin_default_quality_profile(),
                test_quality_profile("synthetic-other"),
            ],
            replace_existing: true,
            global_profile_id: Some(crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID.to_string()),
            category_selections: Vec::new(),
            global_scoring_persona: None,
            category_persona_selections: Vec::new(),
        },
    )
    .await
    .expect("quality profiles saved");
    let title = super::make_due_hydration_title("title-synthetic", MediaFacet::Movie, 1);

    let inherited = app
        .optical_quality_profile(&title, None)
        .await
        .expect("the inherited profile");
    assert_eq!(inherited, crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID);
    // It names no transcode profile yet: its discs are remuxed.
    let remux = app
        .optical_transcode_profile(&inherited)
        .await
        .expect("a remux");
    assert!(remux.is_remux());
    assert_eq!(
        remux.id,
        crate::transcode_profiles::BUILT_IN_REMUX_PROFILE_ID
    );

    let profile = app
        .create_transcode_profile(&admin, draft("Archive"))
        .await
        .expect("created");
    app.set_quality_profile_transcoding(
        &admin,
        crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
        Some((profile.id.clone(), Some(TranscodeOriginal::Keep))),
    )
    .await
    .expect("stored");
    assert_eq!(
        app.optical_quality_profile(&title, None)
            .await
            .expect("the inherited profile"),
        crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID
    );
    let named = app
        .optical_transcode_profile(&inherited)
        .await
        .expect("the profile it names");
    assert_eq!(named.id, profile.id);
    assert!(!named.is_remux());
    let other = app
        .optical_quality_profile(&title, Some("synthetic-other"))
        .await
        .expect("the named profile");
    assert_eq!(other, "synthetic-other");
    let remux = app
        .optical_transcode_profile(&other)
        .await
        .expect("a remux");
    assert!(remux.is_remux());
    // One that does not exist is not taken for one that asks for no encode.
    let error = app
        .optical_transcode_profile("synthetic-gone")
        .await
        .expect_err("no such profile");
    assert_eq!(
        crate::optical::refusal::OpticalReason::of(&error),
        Some(crate::optical::refusal::OpticalReason::ProfileNotFound)
    );
}
