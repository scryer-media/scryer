#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_install_tracks_all_with_explicit_enable_and_no_automatic_updates() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    let actor = crate::identity::scryer_caller();
    let pack = tracked_fixture("1.0.0", &[("a", 200), ("b", 900)]);
    assert!(
        app.install_verified_rule_pack(&actor, &pack, &["unknown".into()])
            .await
            .is_err()
    );
    assert!(repo.list_rule_sets().await.unwrap().is_empty());
    let installed = app
        .install_verified_rule_pack(&actor, &pack, &["a".into()])
        .await
        .unwrap();
    assert!(!installed.auto_update);
    assert_eq!(installed.members.len(), 2);
    assert_eq!(tracked_score(&app), 200);
    assert!(
        app.install_verified_rule_pack(&actor, &pack, &[])
            .await
            .is_err()
    );
    assert_eq!(repo.list_rule_sets().await.unwrap().len(), 2);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_listing_requires_catalog_permission_but_mutations_require_both_permissions() {
    let (app, _, installation) = tracked_app().await;
    let catalog_only = User {
        id: Id::new().0,
        username: "catalog-only".into(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: scryer_domain::UserAuthorization {
            app: scryer_domain::AppPermissionMask::from_permissions([
                scryer_domain::AppPermission::ManageCatalogSettings,
            ]),
            loaded: true,
            ..Default::default()
        },
    };
    let no_permissions = User {
        id: Id::new().0,
        username: "viewer".into(),
        password_hash: None,
        password_change_required: false,
        account_kind: Default::default(),
        authorization: scryer_domain::UserAuthorization {
            loaded: true,
            ..Default::default()
        },
    };

    assert_eq!(
        app.list_tracked_rule_packs(&catalog_only)
            .await
            .unwrap()
            .len(),
        1
    );
    assert!(
        app.set_tracked_rule_pack_settings(
            &catalog_only,
            &installation.pack_id,
            &["a".into()],
            &[],
            &[], &[],
            false,
            installation.revision,
        )
        .await
        .is_err()
    );
    assert!(app.list_tracked_rule_packs(&no_permissions).await.is_err());
}

fn tracked_fixture(
    version: &str,
    templates: &[(&str, i32)],
) -> crate::plugins::plugins::VerifiedRulePack {
    crate::plugins::plugins::VerifiedRulePack {
        registry: crate::RulePackRegistryEntry {
            id: "community-fixture".into(),
            name: "Community fixture".into(),
            description: "Test".into(),
            author: "Community".into(),
            version: version.into(),
            digest: format!("sha256:{version}"),
            source_url: "https://example.test/pack".into(),
            customizable: true,
            min_scryer_version: None,
        },
        revision: version.into(),
        templates: templates
            .iter()
            .map(|(id, score)| crate::RulePackTemplate {
                id: (*id).into(),
                title: (*id).into(),
                description: "Test rule".into(),
                category: "test".into(),
                rego_source: format!(
                    "package example\nimport rego.v1\nscore_entry[\"bonus\"] := {score}"
                ),
                applied_facets: vec!["movie".into()],
                evaluation_phase: scryer_domain::RuleEvaluationPhase::Additional,
                default_enabled: true,
                exclusive_group: None,
            })
            .collect(),
    }
}

async fn tracked_app() -> (
    AppUseCase,
    Arc<TestRuleSetRepo>,
    scryer_domain::RulePackInstallation,
) {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    let now = Utc::now();
    let rule = RuleSet {
        id: "tracked_fixture".into(),
        name: "a".into(),
        description: "Test rule".into(),
        rego_source: scryer_rules::rewrite_package_declaration(
            &tracked_fixture("1.0.0", &[("a", 200)]).templates[0].rego_source,
            "tracked_fixture",
        ),
        enabled: true,
        priority: 17,
        evaluation_phase: scryer_domain::RuleEvaluationPhase::Additional,
        exclusive_group: None,
        disabled_reason_code: None,
        disabled_reason: None,
        applied_facets: [MediaFacet::Movie].into_iter().collect(),
        created_at: now,
        updated_at: now,
        is_managed: false,
        managed_key: None,
        managed_tag_filter: None,
        facet_scope: Default::default(),
        unreadable: Default::default(),
    };
    let pack = scryer_domain::RulePackInstallation {
        pack_id: "community-fixture".into(),
        name: "Community fixture".into(),
        version: "1.0.0".into(),
        digest: "sha256:1.0.0".into(),
        customizable: true,
        auto_update: false,
        revision: 1,
        last_updated: now,
        last_error: None,
        members: vec![scryer_domain::RulePackMember {
            template_id: "a".into(),
            rule_set_id: rule.id.clone(),
            removed: false,
        }],
    };
    assert!(
        repo.apply_rule_pack_installation(&pack, None, &[rule], &[])
            .await
            .unwrap()
    );
    app.rebuild_user_rules_engine().await.unwrap();
    (app, repo, pack)
}

const TAG_SCOPED_RULE: &str = r#"package example
import rego.v1
default configured_tags := []
scope_matches if { count(configured_tags) == 0 }
scope_matches if { some tag in input.context.tags; lower(tag) in configured_tags }
score_entry["bonus"] := 200 if { scope_matches }"#;

fn tagged_score(app: &AppUseCase, tags: &[&str]) -> i32 {
    let mut input = multi_audio_rule_input("profile", false, false);
    input.context.tags = tags.iter().map(|tag| (*tag).to_string()).collect();
    let guard = app.services.customization.user_rules.read().unwrap();
    let result = guard.evaluator().evaluate(&input, "movie").unwrap();
    result.entries.iter().map(|entry| entry.delta).sum()
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_tag_filter_narrows_a_rule_and_survives_pack_updates() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    let actor = crate::identity::scryer_caller();
    let mut pack = tracked_fixture("1.0.0", &[("locale", 200)]);
    pack.templates[0].rego_source = TAG_SCOPED_RULE.into();
    let installed = app
        .install_verified_rule_pack(&actor, &pack, &["locale".into()])
        .await
        .unwrap();
    let rule_set_id = installed.members[0].rule_set_id.clone();
    assert_eq!(tagged_score(&app, &[]), 200);

    assert!(
        app.set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &["locale".into()],
            &[],
            &[
                ("locale".into(), vec!["locale:de".into()]),
                ("locale".into(), vec![]),
            ], &[],
            false,
            installed.revision,
        )
        .await
        .is_err()
    );
    assert!(
        app.set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &["locale".into()],
            &[],
            &[("missing".into(), vec!["locale:de".into()])], &[],
            false,
            installed.revision,
        )
        .await
        .is_err()
    );

    let narrowed = app
        .set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &["locale".into()],
            &[],
            &[(
                "locale".into(),
                vec![" Locale:DE ".into(), "locale:de".into(), "".into()],
            )], &[],
            false,
            installed.revision,
        )
        .await
        .unwrap();
    let stored = repo.get_rule_set(&rule_set_id).await.unwrap().unwrap();
    assert_eq!(stored.managed_tag_filter, Some(vec!["locale:de".to_string()]));
    assert_eq!(tagged_score(&app, &["LOCALE:DE"]), 200);
    assert_eq!(tagged_score(&app, &["locale:fr"]), 0);
    assert_eq!(tagged_score(&app, &[]), 0);

    let mut next = tracked_fixture("1.0.1", &[("locale", 200)]);
    next.templates[0].rego_source = TAG_SCOPED_RULE.into();
    let updated = app
        .apply_verified_tracked_pack_update(&actor, &next, narrowed.revision, false)
        .await
        .unwrap();
    let stored = repo.get_rule_set(&rule_set_id).await.unwrap().unwrap();
    assert_eq!(stored.managed_tag_filter, Some(vec!["locale:de".to_string()]));
    assert_eq!(tagged_score(&app, &[]), 0);

    let kept = app
        .set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &["locale".into()],
            &[],
            &[], &[],
            false,
            updated.revision,
        )
        .await
        .unwrap();
    let stored = repo.get_rule_set(&rule_set_id).await.unwrap().unwrap();
    assert_eq!(stored.managed_tag_filter, Some(vec!["locale:de".to_string()]));

    app.set_tracked_rule_pack_settings(
        &actor,
        &installed.pack_id,
        &["locale".into()],
        &[],
        &[("locale".into(), vec![])], &[],
        false,
        kept.revision,
    )
    .await
    .unwrap();
    let stored = repo.get_rule_set(&rule_set_id).await.unwrap().unwrap();
    assert_eq!(stored.managed_tag_filter, None);
    assert_eq!(tagged_score(&app, &[]), 200);
}

fn facet_score(app: &AppUseCase, facet: &MediaFacet) -> i32 {
    let guard = app.services.customization.user_rules.read().unwrap();
    let result = guard
        .evaluator()
        .evaluate(
            &multi_audio_rule_input("profile", false, false),
            facet.as_str(),
        )
        .unwrap();
    result.entries.iter().map(|entry| entry.delta).sum()
}

fn facet_scores(app: &AppUseCase) -> [i32; 3] {
    [MediaFacet::Movie, MediaFacet::Series, MediaFacet::Anime].map(|facet| facet_score(app, &facet))
}

fn facet_fixture(version: &str, facets: &[&str]) -> crate::plugins::plugins::VerifiedRulePack {
    let mut pack = tracked_fixture(version, &[("a", 200)]);
    pack.templates[0].applied_facets = facets.iter().map(|facet| (*facet).into()).collect();
    pack
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_facet_scope_narrows_a_rule_and_survives_pack_updates() {
    use MediaFacet::{Anime, Movie, Series};
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    let actor = crate::identity::scryer_caller();
    let installed = app
        .install_verified_rule_pack(&actor, &facet_fixture("1.0.0", &[]), &["a".into()])
        .await
        .unwrap();
    let rule_set_id = installed.members[0].rule_set_id.clone();
    assert_eq!(facet_scores(&app), [200, 200, 200]);
    let enabled = ["a".to_string()];
    let set = async |scopes: &[(String, Vec<MediaFacet>)], revision: i64| {
        app.set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &enabled,
            &[],
            &[],
            scopes,
            false,
            revision,
        )
        .await
    };
    let stored_scope = async || {
        repo.get_rule_set(&rule_set_id)
            .await
            .unwrap()
            .unwrap()
            .facet_scope
            .known()
            .cloned()
            .collect::<Vec<_>>()
    };

    let narrowed = set(
        &[("a".into(), vec![Series, Movie, Series])],
        installed.revision,
    )
    .await
    .unwrap();
    assert_eq!(stored_scope().await, [Movie, Series]);
    assert_eq!(facet_scores(&app), [200, 200, 0]);
    // The settings changed, not the pack.
    assert_eq!(narrowed.last_updated, installed.last_updated);

    // The pack starts declaring facets: the scope stays and still narrows.
    let updated = app
        .apply_verified_tracked_pack_update(
            &actor,
            &facet_fixture("1.0.1", &["series", "anime"]),
            narrowed.revision,
            false,
        )
        .await
        .unwrap();
    assert_eq!(stored_scope().await, [Movie, Series]);
    assert_eq!(facet_scores(&app), [0, 200, 0]);

    // Nothing in common is nowhere, never every facet.
    let disjoint = app
        .apply_verified_tracked_pack_update(
            &actor,
            &facet_fixture("1.0.2", &["anime"]),
            updated.revision,
            false,
        )
        .await
        .unwrap();
    assert_eq!(stored_scope().await, [Movie, Series]);
    assert_eq!(facet_scores(&app), [0, 0, 0]);

    // Settings that leave the scope out keep it; an empty one clears it.
    let kept = set(&[], disjoint.revision).await.unwrap();
    assert_eq!(stored_scope().await, [Movie, Series]);
    let widened = set(&[("a".into(), vec![Movie, Anime])], kept.revision)
        .await
        .unwrap();
    assert_eq!(facet_scores(&app), [0, 0, 200]);
    set(&[("a".into(), vec![])], widened.revision)
        .await
        .unwrap();
    assert!(stored_scope().await.is_empty());
    assert_eq!(facet_scores(&app), [0, 0, 200]);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_facet_scope_refusals_carry_their_reason_and_change_nothing() {
    use crate::rules::refusal::RuleRefusal;
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    let actor = crate::identity::scryer_caller();
    let installed = app
        .install_verified_rule_pack(&actor, &facet_fixture("1.0.0", &["anime"]), &["a".into()])
        .await
        .unwrap();
    let anime = || vec![MediaFacet::Anime];
    for (scopes, code) in [
        (
            vec![("a".to_string(), anime()), ("a".to_string(), vec![])],
            RuleRefusal::PackFacetScopeTemplateDuplicated.code(),
        ),
        (
            vec![("a".to_string(), vec![MediaFacet::Movie])],
            RuleRefusal::PackFacetScopeOutsideDeclared.code(),
        ),
        (
            vec![("missing".to_string(), anime())],
            crate::RuleReason::PackSettingsReferenceUnknownRemovedTemplate.code(),
        ),
    ] {
        let error = app
            .set_tracked_rule_pack_settings(
                &actor,
                &installed.pack_id,
                &["a".into()],
                &[],
                &[],
                &scopes,
                false,
                installed.revision,
            )
            .await
            .unwrap_err();
        assert_eq!(error.reason(), Some(code));
    }
    let stored = repo
        .get_rule_set(&installed.members[0].rule_set_id)
        .await
        .unwrap()
        .unwrap();
    assert!(stored.facet_scope.is_empty());
    assert_eq!(facet_scores(&app), [0, 0, 200]);
}

fn tracked_score(app: &AppUseCase) -> i32 {
    let guard = app.services.customization.user_rules.read().unwrap();
    let result = guard
        .evaluator()
        .evaluate(&multi_audio_rule_input("profile", false, false), "movie")
        .unwrap();
    result.entries.iter().map(|entry| entry.delta).sum()
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_update_keeps_ids_preferences_and_disables_removed_and_reappearing_rules() {
    let (app, repo, initial) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    let updated = app
        .apply_verified_tracked_pack_update(
            &actor,
            &tracked_fixture("1.0.1", &[("a", 400), ("b", 900)]),
            1,
            false,
        )
        .await
        .unwrap();
    assert_eq!(
        updated.members[0].rule_set_id,
        initial.members[0].rule_set_id
    );
    let a = repo.get_rule_set("tracked_fixture").await.unwrap().unwrap();
    assert!(a.enabled);
    assert!(!a.is_managed);
    assert_eq!(a.priority, 17);
    assert_eq!(a.created_at, initial.last_updated);
    assert_eq!(tracked_score(&app), 400);
    let b = updated
        .members
        .iter()
        .find(|member| member.template_id == "b")
        .unwrap();
    assert!(
        !repo
            .get_rule_set(&b.rule_set_id)
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
    let removed = app
        .apply_verified_tracked_pack_update(
            &actor,
            &tracked_fixture("1.0.2", &[("b", 900)]),
            2,
            false,
        )
        .await
        .unwrap();
    assert!(
        removed
            .members
            .iter()
            .find(|member| member.template_id == "a")
            .unwrap()
            .removed
    );
    assert!(
        !repo
            .get_rule_set("tracked_fixture")
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
    assert_eq!(tracked_score(&app), 0);
    assert!(
        app.set_tracked_rule_pack_settings(&actor, &initial.pack_id, &["a".into()], &[], &[], &[], false, 3)
            .await
            .is_err()
    );
    let reappeared = app
        .apply_verified_tracked_pack_update(
            &actor,
            &tracked_fixture("1.0.3", &[("a", 400), ("b", 900)]),
            3,
            false,
        )
        .await
        .unwrap();
    assert_eq!(
        reappeared
            .members
            .iter()
            .find(|member| member.template_id == "a")
            .unwrap()
            .rule_set_id,
        "tracked_fixture"
    );
    assert_eq!(tracked_score(&app), 0);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_apply_normalizes_prefixed_catalog_and_installed_versions() {
    let (app, repo, mut installation) = tracked_app().await;
    installation.version = "v1.0.0".to_string();
    assert!(
        repo.apply_rule_pack_installation(&installation, Some(1), &[], &[])
            .await
            .expect("legacy installation should be stored")
    );

    let updated = app
        .apply_verified_tracked_pack_update(
            &crate::identity::scryer_caller(),
            &tracked_fixture("v1.0.1", &[("a", 400)]),
            1,
            false,
        )
        .await
        .expect("prefixed catalog versions should update a prefixed installation");

    assert_eq!(updated.version, "v1.0.1");
    assert_eq!(tracked_score(&app), 400);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_failed_validation_commit_and_stale_updates_preserve_the_active_engine() {
    let (app, repo, initial) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    let mut invalid = tracked_fixture("1.0.1", &[("a", 400), ("disabled", 900)]);
    invalid.templates[1].rego_source = "invalid rego !!!".into();
    assert!(
        app.apply_verified_tracked_pack_update(&actor, &invalid, 1, false)
            .await
            .is_err()
    );
    assert_eq!(
        repo.get_rule_pack_installation(&initial.pack_id)
            .await
            .unwrap()
            .unwrap(),
        initial
    );
    assert_eq!(tracked_score(&app), 200);
    let valid = tracked_fixture("1.0.1", &[("a", 400)]);
    repo.fail_pack_apply
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(
        app.apply_verified_tracked_pack_update(&actor, &valid, 1, false)
            .await
            .is_err()
    );
    assert_eq!(tracked_score(&app), 200);
    assert_eq!(
        repo.get_rule_pack_installation(&initial.pack_id)
            .await
            .unwrap()
            .unwrap(),
        initial
    );
    repo.fail_pack_apply
        .store(false, std::sync::atomic::Ordering::Relaxed);
    let enabled = ["a".into()];
    let (first, second) = tokio::join!(
        app.apply_verified_tracked_pack_update(&actor, &valid, 1, false),
        app.set_tracked_rule_pack_settings(&actor, &initial.pack_id, &enabled, &[], &[], &[], true, 1)
    );
    assert_ne!(
        first.is_ok(),
        second.is_ok(),
        "exactly one concurrent revision wins"
    );
    assert_eq!(
        repo.get_rule_pack_installation(&initial.pack_id)
            .await
            .unwrap()
            .unwrap()
            .revision,
        2
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_copy_scores_once_and_survives_uninstall() {
    let (app, repo, initial) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    assert!(
        app.toggle_rule_set(&actor, "tracked_fixture", false)
            .await
            .is_err()
    );
    assert!(
        app.update_rule_set(
            &actor,
            "tracked_fixture".into(),
            Some("bypass".into()),
            None,
            None,
            None,
            None,
            None
        )
        .await
        .is_err()
    );
    assert!(
        app.delete_rule_set(&actor, "tracked_fixture")
            .await
            .is_err()
    );
    let custom = app
        .copy_tracked_rule_pack_rule(
            &actor,
            "tracked_fixture",
            "Custom".into(),
            "Customized".into(),
            tracked_fixture("1.0.0", &[("a", 300)])
                .templates
                .remove(0)
                .rego_source,
            vec![MediaFacet::Movie],
            22,
        )
        .await
        .unwrap();
    assert!(custom.enabled);
    assert!(!custom.is_managed);
    assert!(
        !repo
            .get_rule_set("tracked_fixture")
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
    assert_eq!(tracked_score(&app), 300);
    assert!(
        app.uninstall_tracked_rule_pack(&actor, &initial.pack_id, 1)
            .await
            .is_err()
    );
    app.uninstall_tracked_rule_pack(&actor, &initial.pack_id, 2)
        .await
        .unwrap();
    assert!(repo.get_rule_set(&custom.id).await.unwrap().is_some());
    assert_eq!(tracked_score(&app), 300);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn locked_tracked_pack_copy_rejection_preserves_source_and_installation() {
    let (app, repo, initial) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    let mut locked = initial.clone();
    locked.customizable = false;
    locked.revision += 1;
    assert!(
        repo.apply_rule_pack_installation(&locked, Some(initial.revision), &[], &[])
            .await
            .unwrap()
    );
    let rules_before = repo.rules_snapshot().await;

    assert!(
        app.copy_tracked_rule_pack_rule(
            &actor,
            "tracked_fixture",
            "Custom".into(),
            "Customized".into(),
            tracked_fixture("1.0.0", &[("a", 300)])
                .templates
                .remove(0)
                .rego_source,
            vec![MediaFacet::Movie],
            22,
        )
        .await
        .is_err()
    );
    assert_eq!(repo.rules_snapshot().await, rules_before);
    assert_eq!(
        repo.get_rule_pack_installation(&locked.pack_id)
            .await
            .unwrap(),
        Some(locked)
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_automatic_apply_rechecks_opt_in_and_version_boundary() {
    let (app, repo, initial) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    assert!(
        app.apply_verified_tracked_pack_update(
            &actor,
            &tracked_fixture("1.0.1", &[("a", 400)]),
            1,
            true
        )
        .await
        .is_err()
    );
    app.set_tracked_rule_pack_settings(&actor, &initial.pack_id, &["a".into()], &[], &[], &[], true, 1)
        .await
        .unwrap();
    for version in ["1.1.0", "2.0.0", "1.0.1-beta.1", "1.0.0", "0.9.9"] {
        assert!(
            app.apply_verified_tracked_pack_update(
                &actor,
                &tracked_fixture(version, &[("a", 400)]),
                2,
                true
            )
            .await
            .is_err(),
            "{version}"
        );
    }
    assert_eq!(
        repo.get_rule_pack_installation(&initial.pack_id)
            .await
            .unwrap()
            .unwrap()
            .version,
        "1.0.0"
    );
    assert_eq!(tracked_score(&app), 200);
    app.apply_verified_tracked_pack_update(
        &actor,
        &tracked_fixture("1.0.1", &[("a", 400)]),
        2,
        true,
    )
    .await
    .unwrap();
    assert_eq!(tracked_score(&app), 400);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_trash_bootstrap_preserves_user_choices_and_rebuilds_after_restart() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let first = repo.list_rule_pack_installations().await.unwrap().remove(0);
    assert!(!first.auto_update);
    let rules = repo.list_rule_sets().await.unwrap();
    assert!(rules.iter().any(|rule| rule.enabled));
    assert!(
        rules
            .iter()
            .filter(|rule| rule.exclusive_group.is_some())
            .all(|rule| !rule.enabled)
    );
    let actor = crate::identity::scryer_caller();
    let updated = app
        .set_tracked_rule_pack_settings(&actor, &first.pack_id, &[], &[], &[], &[], true, first.revision)
        .await
        .unwrap();
    assert_eq!(tracked_score(&app), 0);
    *app.services.customization.user_rules.write().unwrap() =
        scryer_rules::UserRulesEngine::empty();
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let restarted = repo.list_rule_pack_installations().await.unwrap().remove(0);
    assert_eq!(restarted.version, updated.version);
    assert_eq!(restarted.revision, updated.revision);
    assert!(restarted.auto_update);
    assert_eq!(repo.list_rule_sets().await.unwrap().len(), rules.len());
    assert!(
        repo.list_rule_sets()
            .await
            .unwrap()
            .iter()
            .all(|rule| !rule.enabled)
    );

    let enabled = vec![first.members[0].template_id.clone()];
    app.set_tracked_rule_pack_settings(
        &actor,
        &first.pack_id,
        &enabled,
        &[],
        &[], &[],
        true,
        restarted.revision,
    )
    .await
    .unwrap();
    let identity = app
        .services
        .customization
        .user_rules
        .read()
        .unwrap()
        .rule_identity();
    *app.services.customization.user_rules.write().unwrap() =
        scryer_rules::UserRulesEngine::empty();
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert_eq!(
        app.services
            .customization
            .user_rules
            .read()
            .unwrap()
            .rule_identity(),
        identity
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_trash_uninstall_survives_restart_until_installed_again() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let installed = repo.list_rule_pack_installations().await.unwrap().remove(0);
    assert!(repo.list_rule_sets().await.unwrap().iter().any(|rule| rule.enabled));
    let actor = crate::identity::scryer_caller();
    app.uninstall_tracked_rule_pack(&actor, &installed.pack_id, installed.revision)
        .await
        .unwrap();
    assert!(repo.is_rule_pack_dismissed(&installed.pack_id).await.unwrap());

    // A restart builds the engine from what is saved and installs nothing.
    *app.services.customization.user_rules.write().unwrap() =
        scryer_rules::UserRulesEngine::empty();
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert!(repo.list_rule_pack_installations().await.unwrap().is_empty());
    assert!(repo.list_rule_sets().await.unwrap().is_empty());
    assert!(
        app.services
            .customization
            .user_rules
            .read()
            .unwrap()
            .rules()
            .is_empty()
    );

    // Installing it again clears the dismissal, and later restarts keep it.
    let pack = crate::rules::builtin_trash::verified_pack().unwrap();
    let template = pack.templates[0].id.clone();
    app.install_verified_rule_pack(&actor, &pack, &[template])
        .await
        .unwrap();
    assert!(!repo.is_rule_pack_dismissed(&installed.pack_id).await.unwrap());
    let reinstalled = repo.list_rule_pack_installations().await.unwrap().remove(0);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let restarted = repo.list_rule_pack_installations().await.unwrap().remove(0);
    assert_eq!(restarted.revision, reinstalled.revision);
    assert_eq!(
        repo.list_rule_sets()
            .await
            .unwrap()
            .iter()
            .filter(|rule| rule.enabled)
            .count(),
        1
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_size_correction_is_atomic_and_idempotent_on_restart() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let installed = repo.list_rule_pack_installations().await.unwrap().remove(0);
    let member = installed
        .members
        .iter()
        .find(|m| m.template_id == "trash-guides-size")
        .unwrap();
    let mut old = repo
        .get_rule_set(&member.rule_set_id)
        .await
        .unwrap()
        .unwrap();
    old.rego_source = scryer_rules::rewrite_package_declaration(
        include_str!("legacy_size_scoring.rego"),
        &old.id,
    );
    old.enabled = false;
    old.priority = 37;
    repo.update_rule_set(&old).await.unwrap();

    let engine_before = app
        .services
        .customization
        .user_rules
        .read()
        .unwrap()
        .rule_identity();
    repo.fail_pack_apply
        .store(true, std::sync::atomic::Ordering::SeqCst);
    assert!(app.bootstrap_builtin_trash_rule_pack().await.is_err());
    assert_eq!(
        repo.get_rule_set(&old.id)
            .await
            .unwrap()
            .unwrap()
            .rego_source,
        old.rego_source
    );
    assert_eq!(
        app.services
            .customization
            .user_rules
            .read()
            .unwrap()
            .rule_identity(),
        engine_before
    );
    assert_eq!(
        repo.list_rule_pack_installations()
            .await
            .unwrap()
            .remove(0)
            .revision,
        installed.revision
    );
    repo.fail_pack_apply
        .store(false, std::sync::atomic::Ordering::SeqCst);

    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let updated = repo.get_rule_set(&old.id).await.unwrap().unwrap();
    assert_ne!(updated.rego_source, old.rego_source);
    assert!(!updated.enabled);
    assert_eq!(updated.priority, 37);
    let next = repo.list_rule_pack_installations().await.unwrap().remove(0);
    assert_eq!(next.revision, installed.revision + 1);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert_eq!(
        repo.list_rule_pack_installations()
            .await
            .unwrap()
            .remove(0)
            .revision,
        next.revision
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_size_band_correction_replaces_shipped_source_and_keeps_edits() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let installed = repo.list_rule_pack_installations().await.unwrap().remove(0);
    let member = installed
        .members
        .iter()
        .find(|m| m.template_id == "trash-guides-size")
        .unwrap();
    let current = repo
        .get_rule_set(&member.rule_set_id)
        .await
        .unwrap()
        .unwrap();
    let mut old = current.clone();
    old.rego_source = scryer_rules::rewrite_package_declaration(
        include_str!("legacy_size_band_scoring.rego"),
        &old.id,
    );
    old.priority = 29;
    repo.update_rule_set(&old).await.unwrap();

    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let updated = repo.get_rule_set(&old.id).await.unwrap().unwrap();
    assert_eq!(updated.rego_source, current.rego_source);
    assert_eq!(updated.priority, 29);

    let mut edited = old.clone();
    edited.rego_source.push_str("\n# Operator note\n");
    repo.update_rule_set(&edited).await.unwrap();
    let revision = repo
        .list_rule_pack_installations()
        .await
        .unwrap()
        .remove(0)
        .revision;
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert_eq!(
        repo.get_rule_set(&old.id)
            .await
            .unwrap()
            .unwrap()
            .rego_source,
        edited.rego_source
    );
    assert_eq!(
        repo.list_rule_pack_installations()
            .await
            .unwrap()
            .remove(0)
            .revision,
        revision
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_source_video_correction_replaces_shipped_source_and_keeps_edits() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let installed = repo.list_rule_pack_installations().await.unwrap().remove(0);
    let member = installed
        .members
        .iter()
        .find(|m| m.template_id == "trash-guides-source-video")
        .unwrap();
    let current = repo
        .get_rule_set(&member.rule_set_id)
        .await
        .unwrap()
        .unwrap();
    let mut old = current.clone();
    old.rego_source = scryer_rules::rewrite_package_declaration(
        include_str!("legacy_source_video_scoring.rego"),
        &old.id,
    );
    old.priority = 23;
    repo.update_rule_set(&old).await.unwrap();

    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let updated = repo.get_rule_set(&old.id).await.unwrap().unwrap();
    assert_eq!(updated.rego_source, current.rego_source);
    assert_eq!(updated.priority, 23);

    let mut edited = old.clone();
    edited.rego_source.push_str("\n# Operator note\n");
    repo.update_rule_set(&edited).await.unwrap();
    let revision = repo
        .list_rule_pack_installations()
        .await
        .unwrap()
        .remove(0)
        .revision;
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert_eq!(
        repo.get_rule_set(&old.id)
            .await
            .unwrap()
            .unwrap()
            .rego_source,
        edited.rego_source
    );
    assert_eq!(
        repo.list_rule_pack_installations()
            .await
            .unwrap()
            .remove(0)
            .revision,
        revision
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_trash_migration_disables_retired_sources_and_requires_repair_to_enable() {
    let mut affected = legacy_managed_rule("retired_custom", "unused", "Keep my rule", "");
    affected.is_managed = false;
    affected.managed_key = None;
    affected.priority = 42;
    affected.rego_source = scryer_rules::rewrite_package_declaration(
        "score_entry[\"legacy\"] := 7 if { \"x\" in input.release.guide_facts }",
        &affected.id,
    );
    let mut already_disabled = affected.clone();
    already_disabled.id = "already_disabled".into();
    already_disabled.enabled = false;
    already_disabled.disabled_reason = Some("operator disabled".into());
    already_disabled.rego_source =
        scryer_rules::rewrite_package_declaration(&affected.rego_source, &already_disabled.id);
    let (app, repo) =
        build_test_app_with_rule_repo(vec![], vec![affected.clone(), already_disabled.clone()]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    for original in [&affected, &already_disabled] {
        let saved = repo.get_rule_set(&original.id).await.unwrap().unwrap();
        assert!(!saved.enabled);
        assert!(
            saved
                .disabled_reason
                .as_deref()
                .unwrap()
                .contains("guide_facts")
        );
        if let Some(reason) = original.disabled_reason.as_deref() {
            assert!(
                saved
                    .disabled_reason
                    .as_deref()
                    .unwrap()
                    .starts_with(reason)
            );
        }
        assert_eq!(saved.rego_source, original.rego_source);
        assert_eq!(saved.created_at, original.created_at);
        assert_eq!(saved.name, original.name);
        assert_eq!(saved.priority, original.priority);
        assert_eq!(saved.applied_facets, original.applied_facets);
    }
    let actor = crate::identity::scryer_caller();
    assert!(
        app.toggle_rule_set(&actor, &affected.id, true)
            .await
            .is_err()
    );
    let repaired = app
        .update_rule_set(
            &actor,
            affected.id.clone(),
            None,
            None,
            Some("score_entry[\"repaired\"] := 7".into()),
            None,
            None,
            None,
        )
        .await
        .unwrap();
    assert!(!repaired.enabled);
    assert!(repaired.disabled_reason.is_none());
    assert!(
        app.toggle_rule_set(&actor, &affected.id, true)
            .await
            .unwrap()
            .enabled
    );
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert!(
        repo.get_rule_set(&affected.id)
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
    assert!(
        !repo
            .get_rule_set(&already_disabled.id)
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_trash_bootstrap_failure_preserves_saved_rules_and_live_engine() {
    let (app, repo, _) = tracked_app().await;
    let before = repo.rules_snapshot().await;
    repo.fail_pack_apply
        .store(true, std::sync::atomic::Ordering::Relaxed);
    assert!(app.bootstrap_builtin_trash_rule_pack().await.is_err());
    assert_eq!(repo.list_rule_pack_installations().await.unwrap().len(), 1);
    assert_eq!(repo.rules_snapshot().await.len(), before.len());
    assert_eq!(
        repo.rules_snapshot().await[0].rego_source,
        before[0].rego_source
    );
    assert_eq!(tracked_score(&app), 200);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn builtin_trash_adopts_locale_scope_and_preserves_it_through_copy() {
    let mut legacy = legacy_managed_rule(
        "existing_german",
        "trash-guides:locale:german",
        "My German policy",
        "package old\nimport rego.v1\nscore_entry[\"old\"] := 5",
    );
    legacy.applied_facets = [MediaFacet::Movie].into_iter().collect();
    legacy.managed_tag_filter = Some(vec!["german-library".into()]);
    legacy.priority = 37;
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![legacy.clone()]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    let adopted = repo.get_rule_set(&legacy.id).await.unwrap().unwrap();
    assert!(adopted.enabled);
    assert_eq!(adopted.id, legacy.id);
    assert_eq!(adopted.priority, legacy.priority);
    assert_eq!(adopted.created_at, legacy.created_at);
    assert_eq!(adopted.applied_facets, legacy.applied_facets);
    assert_eq!(adopted.managed_tag_filter, legacy.managed_tag_filter);
    assert_ne!(adopted.rego_source, legacy.rego_source);

    let check_scope = |rule_id: &str| {
        let engine = app.services.customization.user_rules.read().unwrap();
        let mut evaluator = engine.evaluator();
        for (tags, required, facet, expected) in [
            (vec![], vec![], "movie", false),
            (vec!["german-library".into()], vec![], "movie", true),
            (vec![], vec!["deu".into()], "movie", true),
            (vec!["locale:de".into()], vec![], "movie", true),
            (vec!["german-library".into()], vec![], "anime", false),
        ] {
            let mut input = multi_audio_rule_input("german-profile", false, false);
            input.context.tags = tags;
            input.profile.required_audio_languages = required;
            input.release.languages_audio.clear();
            let result = evaluator.evaluate(&input, facet).unwrap();
            assert!(result.errors.is_empty(), "{:?}", result.errors);
            assert_eq!(
                result
                    .entries
                    .iter()
                    .any(|entry| entry.rule_set_id == rule_id),
                expected
            );
        }
    };
    check_scope(&adopted.id);
    let copied = app
        .copy_tracked_rule_pack_rule(
            &crate::identity::scryer_caller(),
            &adopted.id,
            "Custom German".into(),
            "My preferences".into(),
            adopted.rego_source.clone(),
            adopted.applied_facets.known().cloned().collect(),
            38,
        )
        .await
        .unwrap();
    assert_eq!(copied.evaluation_phase, adopted.evaluation_phase);
    assert_eq!(copied.managed_tag_filter, adopted.managed_tag_filter);
    assert!(
        !repo
            .get_rule_set(&adopted.id)
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
    check_scope(&copied.id);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert!(
        !repo
            .get_rule_set(&adopted.id)
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
    assert!(
        repo.get_rule_set(&copied.id)
            .await
            .unwrap()
            .unwrap()
            .enabled
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn tracked_pack_custom_baseline_keeps_phase_and_exclusive_group() {
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![]);
    let actor = crate::identity::scryer_caller();
    let mut pack = tracked_fixture("1.0.0", &[("a", 200), ("b", 900)]);
    for template in &mut pack.templates {
        template.evaluation_phase = scryer_domain::RuleEvaluationPhase::Baseline;
        template.exclusive_group = Some("alternative-baselines".into());
    }
    assert!(
        app.install_verified_rule_pack(&actor, &pack, &["a".into(), "b".into()])
            .await
            .is_err()
    );
    assert!(repo.list_rule_sets().await.unwrap().is_empty());
    let installed = app
        .install_verified_rule_pack(&actor, &pack, &["a".into()])
        .await
        .unwrap();
    let original_id = &installed
        .members
        .iter()
        .find(|member| member.template_id == "a")
        .unwrap()
        .rule_set_id;
    let custom = app
        .copy_tracked_rule_pack_rule(
            &actor,
            original_id,
            "Custom baseline".into(),
            "Customized".into(),
            "score_entry[\"bonus\"] := 300".into(),
            vec![MediaFacet::Movie],
            0,
        )
        .await
        .unwrap();
    assert_eq!(
        custom.evaluation_phase,
        scryer_domain::RuleEvaluationPhase::Baseline
    );
    assert_eq!(
        custom.exclusive_group.as_deref(),
        Some("alternative-baselines")
    );
    assert_eq!(tracked_score(&app), 300);
    assert!(
        app.set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &["b".into()],
            &[],
            &[], &[],
            false,
            2,
        )
        .await
        .is_err()
    );
    assert_eq!(tracked_score(&app), 300);
    assert_eq!(
        repo.get_rule_pack_installation(&installed.pack_id)
            .await
            .unwrap()
            .unwrap()
            .revision,
        2
    );
    assert!(
        app.update_rule_set(
            &actor,
            custom.id.clone(),
            None,
            None,
            Some("score_entry[\"cycle\"] := input.builtin_score.total".into()),
            None,
            None,
            None,
        )
        .await
        .is_err()
    );
    assert_eq!(
        repo.get_rule_set(&custom.id)
            .await
            .unwrap()
            .unwrap()
            .rego_source,
        custom.rego_source
    );
    app.toggle_rule_set(&actor, &custom.id, false)
        .await
        .unwrap();
    app.set_tracked_rule_pack_settings(&actor, &installed.pack_id, &["b".into()], &[], &[], &[], false, 2)
        .await
        .unwrap();
    assert_eq!(tracked_score(&app), 900);
}

/// A rule as the store hands it over when none of its facets can be read. Its
/// row says it is on.
fn unreadable_rule(id: &str) -> RuleSet {
    let mut rule = engine_rebuild_rule(id, 7, None);
    lose_facets(&mut rule);
    rule
}

fn lose_facets(rule: &mut RuleSet) {
    rule.applied_facets = StoredFacets::read(["unknown"]);
    rule.settle();
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn a_rule_whose_facets_are_unreadable_applies_nowhere_until_facets_are_chosen() {
    let mut rule = unreadable_rule("lost_facets");
    // Even handed over as enabled it applies nowhere.
    rule.enabled = true;
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![rule.clone()]);
    app.rebuild_user_rules_engine().await.unwrap();
    assert_eq!(facet_scores(&app), [0, 0, 0]);

    rule.enabled = false;
    repo.update_rule_set(&rule).await.unwrap();
    let actor = crate::identity::scryer_caller();
    let update = async |source: Option<&str>, facets: Option<Vec<MediaFacet>>| {
        app.update_rule_set(
            &actor,
            rule.id.clone(),
            Some("Renamed".into()),
            None,
            source.map(str::to_string),
            facets,
            Some(3),
            None,
        )
        .await
        .unwrap()
    };
    // Neither an unrelated edit, a new source nor an empty list says which
    // facets were meant, and none of them loses what the row holds.
    for (source, facets) in [
        (None, None),
        (None, Some(vec![])),
        (Some("score_entry[\"edited\"] := 7"), None),
    ] {
        let saved = update(source, facets).await;
        assert!(!saved.enabled);
        assert_eq!(saved.applied_facets, StoredFacets::read(["unknown"]));
        assert!(saved.stored_status().enabled);
        assert_eq!(saved.stored_status().disabled_reason, None);
        let refused = app
            .toggle_rule_set(&actor, &rule.id, true)
            .await
            .unwrap_err();
        assert_eq!(refused.reason(), Some("RULE_FACETS_UNREADABLE"));
        assert_eq!(facet_scores(&app), [0, 0, 0]);
    }

    let chosen = update(None, Some(vec![MediaFacet::Movie])).await;
    assert!(!chosen.enabled, "choosing facets does not enable the rule");
    assert_eq!(chosen.disabled_reason, None);
    assert_eq!(chosen.disabled_reason_code, None);
    app.toggle_rule_set(&actor, &rule.id, true).await.unwrap();
    assert_eq!(facet_scores(&app), [7, 0, 0]);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn an_unknown_facet_beside_known_ones_survives_every_save_but_a_new_list() {
    let mut rule = engine_rebuild_rule("mixed", 7, None);
    rule.applied_facets = StoredFacets::read(["unknown", "movie"]);
    let (app, _) = build_test_app_with_rule_repo(vec![], vec![rule.clone()]);
    let actor = crate::identity::scryer_caller();
    let update = async |facets: Option<Vec<MediaFacet>>| {
        app.update_rule_set(
            &actor,
            rule.id.clone(),
            Some("Renamed".into()),
            None,
            None,
            facets,
            None,
            None,
        )
        .await
        .unwrap()
        .applied_facets
    };
    assert_eq!(update(None).await, rule.applied_facets);
    assert_eq!(
        update(Some(vec![MediaFacet::Movie])).await,
        rule.applied_facets
    );
    for enabled in [false, true] {
        let toggled = app
            .toggle_rule_set(&actor, &rule.id, enabled)
            .await
            .unwrap();
        assert_eq!(toggled.applied_facets, rule.applied_facets);
        assert_eq!(toggled.enabled, enabled);
    }
    assert_eq!(facet_scores(&app), [7, 0, 0]);
    assert_eq!(
        update(Some(vec![MediaFacet::Movie, MediaFacet::Anime])).await,
        StoredFacets::read(["movie", "anime"])
    );
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn a_pack_rule_whose_facets_are_unreadable_is_not_enabled_or_copied_to_every_facet() {
    let (app, repo, installed) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    let mut rule = repo.get_rule_set("tracked_fixture").await.unwrap().unwrap();
    lose_facets(&mut rule);
    repo.update_rule_set(&rule).await.unwrap();

    let set = async |enabled: &[String], priority: i32, revision: i64| {
        app.set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            enabled,
            &[("a".into(), priority)],
            &[],
            &[("a".into(), vec![])],
            false,
            revision,
        )
        .await
    };
    let refused = set(&["a".into()], 17, installed.revision).await.unwrap_err();
    assert_eq!(refused.reason(), Some("RULE_FACETS_UNREADABLE"));
    // The settings show the rule as off, so submitting it as off changes only
    // its priority.
    set(&[], 23, installed.revision).await.unwrap();
    let saved = repo.get_rule_set(&rule.id).await.unwrap().unwrap();
    assert_eq!(saved.priority, 23);
    assert_eq!(saved.applied_facets, rule.applied_facets);
    assert_eq!(saved.stored_status(), rule.stored_status());

    let copy = async |facets: Vec<MediaFacet>| {
        app.copy_tracked_rule_pack_rule(
            &actor,
            &rule.id,
            "Copy".into(),
            String::new(),
            rule.rego_source.clone(),
            facets,
            0,
        )
        .await
    };
    let refused = copy(vec![]).await.unwrap_err();
    assert_eq!(refused.reason(), Some("RULE_FACETS_UNREADABLE"));
    let copied = copy(vec![MediaFacet::Movie]).await.unwrap();
    assert_eq!(copied.applied_facets, StoredFacets::read(["movie"]));
    assert!(!copied.enabled);
}

/// A pack update restores what its template declares. The rule then follows
/// its stored switch; it is never left off without a reason.
#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn a_pack_update_restores_an_unreadable_rule_to_its_stored_switch() {
    for stored_enabled in [true, false] {
        let (app, repo, installed) = tracked_app().await;
        let actor = crate::identity::scryer_caller();
        let mut rule = repo.get_rule_set("tracked_fixture").await.unwrap().unwrap();
        rule.enabled = stored_enabled;
        lose_facets(&mut rule);
        assert_eq!(
            rule.disabled_reason_code,
            Some(scryer_domain::RuleDisabledReason::FacetsUnreadable)
        );
        repo.update_rule_set(&rule).await.unwrap();
        app.apply_verified_tracked_pack_update(
            &actor,
            &tracked_fixture("1.0.1", &[("a", 300)]),
            installed.revision,
            false,
        )
        .await
        .unwrap();
        let updated = repo.get_rule_set(&rule.id).await.unwrap().unwrap();
        assert_eq!(updated.applied_facets, StoredFacets::read(["movie"]));
        assert_eq!(updated.enabled, stored_enabled);
        assert_eq!(updated.disabled_reason_code, None);
        assert_eq!(updated.unreadable, Default::default());
        assert_eq!(tracked_score(&app), if stored_enabled { 300 } else { 0 });
    }
}

/// Tags are the operator's, not the template's, so an update carries a filter
/// that cannot be read and the rule stays off with that reason. New tags
/// replace it.
#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn an_unreadable_tag_filter_survives_pack_updates_until_tags_are_chosen() {
    let (app, repo, installed) = tracked_app().await;
    let actor = crate::identity::scryer_caller();
    let mut rule = repo.get_rule_set("tracked_fixture").await.unwrap().unwrap();
    rule.unreadable.managed_tag_filter = Some("null".into());
    rule.settle();
    repo.update_rule_set(&rule).await.unwrap();
    app.rebuild_user_rules_engine().await.unwrap();
    assert_eq!(tracked_score(&app), 0);

    let updated = app
        .apply_verified_tracked_pack_update(
            &actor,
            &tracked_fixture("1.0.1", &[("a", 300)]),
            installed.revision,
            false,
        )
        .await
        .unwrap();
    let read = repo.get_rule_set(&rule.id).await.unwrap().unwrap();
    assert!(!read.enabled);
    assert!(read.stored_status().enabled);
    assert_eq!(read.unreadable.managed_tag_filter, Some("null".into()));
    assert_eq!(
        read.disabled_reason_code,
        Some(scryer_domain::RuleDisabledReason::TagFilterUnreadable)
    );

    let set = async |tags: Vec<String>, revision: i64| {
        app.set_tracked_rule_pack_settings(
            &actor,
            &installed.pack_id,
            &["a".into()],
            &[],
            &[("a".into(), tags)],
            &[],
            false,
            revision,
        )
        .await
    };
    let refused = set(vec![], updated.revision).await.unwrap_err();
    assert_eq!(refused.reason(), Some("RULE_TAG_FILTER_UNREADABLE"));
    let refused = app
        .copy_tracked_rule_pack_rule(
            &actor,
            &rule.id,
            "Copy".into(),
            String::new(),
            rule.rego_source.clone(),
            vec![MediaFacet::Movie],
            0,
        )
        .await
        .unwrap_err();
    assert_eq!(refused.reason(), Some("RULE_TAG_FILTER_UNREADABLE"));
    set(vec!["fr".into()], updated.revision).await.unwrap();
    let read = repo.get_rule_set(&rule.id).await.unwrap().unwrap();
    assert!(read.enabled);
    assert_eq!(read.managed_tag_filter, Some(vec!["fr".into()]));
    assert_eq!(read.disabled_reason_code, None);
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn a_rule_of_an_unknown_phase_is_off_and_cannot_be_turned_on() {
    let mut rule = engine_rebuild_rule("future", 7, None);
    rule.unreadable.evaluation_phase = Some("future_phase".into());
    rule.settle();
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![rule.clone()]);
    app.rebuild_user_rules_engine().await.unwrap();
    assert_eq!(facet_scores(&app), [0, 0, 0]);
    let actor = crate::identity::scryer_caller();
    let refused = app
        .toggle_rule_set(&actor, &rule.id, true)
        .await
        .unwrap_err();
    assert_eq!(refused.reason(), Some("RULE_EVALUATION_PHASE_UNREADABLE"));

    // Turning it off is the operator's word and outlasts the unknown phase.
    app.toggle_rule_set(&actor, &rule.id, false).await.unwrap();
    let read = repo.get_rule_set(&rule.id).await.unwrap().unwrap();
    assert!(!read.stored_status().enabled);
    assert_eq!(read.unreadable.evaluation_phase, Some("future_phase".into()));
}

#[cfg_attr(unit_test_group = "9", tokio::test)]
async fn start_up_leaves_an_unreadable_rule_as_it_was_stored() {
    let mut rule = unreadable_rule("lost_facets");
    rule.rego_source = scryer_rules::rewrite_package_declaration(
        "score_entry[\"legacy\"] := 7 if { \"x\" in input.release.guide_facts }",
        &rule.id,
    );
    let (app, repo) = build_test_app_with_rule_repo(vec![], vec![rule.clone()]);
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    app.bootstrap_builtin_trash_rule_pack().await.unwrap();
    assert_eq!(repo.get_rule_set(&rule.id).await.unwrap(), Some(rule));
}
