use super::*;
use crate::transcode_profiles::refusal;
use crate::transcode_profiles::{
    TranscodeEffort, TranscodeOriginal, TranscodeProfileDraft, TranscodeQualityPreset,
};

fn draft(name: &str) -> TranscodeProfileDraft {
    crate::transcode_profiles::tests::simple_draft(name)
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
    assert_eq!(error.validation_reason(), Some(refusal::NAME_TAKEN));

    let error = app
        .create_transcode_profile(&admin, draft(""))
        .await
        .expect_err("a blank name is refused");
    assert_eq!(error.validation_reason(), Some(refusal::NAME_REQUIRED));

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
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));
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
            Some((profile.id.clone(), TranscodeOriginal::Delete)),
        )
        .await
        .expect("stored")
        .expect("a choice");
    assert_eq!(stored.transcode_profile_id, profile.id);
    assert_eq!(stored.original, TranscodeOriginal::Delete);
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
    assert_eq!(error.validation_reason(), Some(refusal::IN_USE));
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
            Some((profile.id.clone(), TranscodeOriginal::Keep)),
        )
        .await
        .expect_err("an unknown quality profile");
    assert_eq!(error.reason(), Some(refusal::QUALITY_PROFILE_NOT_FOUND));

    let error = app
        .set_quality_profile_transcoding(
            &admin,
            crate::BUILTIN_DEFAULT_QUALITY_PROFILE_ID,
            Some((
                "no-such-transcode-profile".to_string(),
                TranscodeOriginal::Keep,
            )),
        )
        .await
        .expect_err("an unknown transcode profile");
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));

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
    assert_eq!(error.reason(), Some(refusal::NOT_FOUND));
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
            Some((profile.id.clone(), TranscodeOriginal::Keep)),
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
