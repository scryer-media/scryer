use super::*;

#[test]
fn plugin_compatibility_catalog_replacements_must_preserve_publisher_source_and_identity() {
    let catalog_entry: CatalogV3PluginEntry = serde_json::from_value(catalog_entry_with_releases(
        "alpha",
        vec![catalog_v3_release(
            "0.2.0",
            "https://example.test/alpha.wasm.zst",
            None,
        )],
    ))
    .unwrap();
    let release = catalog_entry.releases[0].clone();
    let artifact = release.artifacts[0].clone();
    let resolved = CatalogPluginResolution {
        catalog_entry,
        release,
        artifact,
        source_kind: PluginSourceKind::Downloaded,
        effective_support_tier: PluginSupportTier::Official,
        github_repo: GitHubRepo {
            owner: "scryer-media".into(),
            name: "test-plugin-alpha".into(),
        },
    };
    let mut installation = official_catalog_installation("alpha", "0.1.0");
    installation.publisher = Some(resolved.catalog_entry.publisher.clone());
    installation.source_repo = Some(resolved.catalog_entry.source_repo.clone());
    assert!(replacement_has_same_origin(&installation, &resolved));
    for changed in 0..6 {
        let mut candidate = resolved.clone();
        match changed {
            0 => candidate.catalog_entry.publisher = "different publisher".into(),
            1 => {
                candidate.catalog_entry.source_repo = "https://example.test/different-source".into()
            }
            2 => candidate.catalog_entry.provider_type = "different-provider".into(),
            3 => candidate.catalog_entry.plugin_type = "notification".into(),
            4 => candidate.source_kind = PluginSourceKind::Community,
            _ => candidate.effective_support_tier = PluginSupportTier::Unverified,
        }
        assert!(
            !replacement_has_same_origin(&installation, &candidate),
            "changed identity field {changed} must be refused"
        );
    }
}

/// Make an installation's stored bytes load as the component its own row
/// describes.
fn register_stored_component(h: &TestHarness, installation: &PluginInstallation) {
    h.plugin_descriptor_loader.register(
        AUTO_UPDATE_WASM_BYTES,
        serde_json::from_str(installation.descriptor_json.as_deref().unwrap()).unwrap(),
    );
}

/// A host that ships a built-in `alpha` indexer.
fn provider_with_builtin_alpha() -> (MockPluginProvider, PluginDescriptor) {
    let mut provider =
        MockPluginProvider::new().with_builtin_provider("alpha", "Built-in Alpha", None);
    let mut descriptor = make_runtime_plugin_load("alpha", "indexer", "alpha").descriptor;
    descriptor.name = "Built-in Alpha".into();
    provider
        .builtin_descriptors
        .insert("alpha".into(), descriptor.clone());
    (provider, descriptor)
}

async fn assert_unchanged(h: &TestHarness, original: PluginInstallation, bytes: &[u8]) {
    assert_eq!(
        serde_json::to_value(
            h.plugin_repo
                .get_plugin_installation(&original.plugin_id)
                .await
                .unwrap()
        )
        .unwrap(),
        serde_json::to_value(Some(original.clone())).unwrap()
    );
    assert_eq!(
        h.plugin_repo
            .get_plugin_installation_wasm_payload(&original.plugin_id)
            .await
            .unwrap()
            .unwrap()
            .bytes,
        bytes
    );
}

#[tokio::test]
async fn an_unusable_catalog_override_of_a_builtin_reverts_to_the_builtin_and_is_repeatable() {
    for enabled in [false, true] {
        let (provider, builtin) = provider_with_builtin_alpha();
        let h = bootstrap_plugins(Some(provider));
        let mut original = official_catalog_installation("alpha", "9.9.9");
        original.is_enabled = enabled;
        original.manifest_url = Some("https://example.test/manifest.json".into());
        original.scryer_constraint = Some(">=0.0.1".into());
        // The stored bytes are never registered, so the loader rejects them.
        seed_auto_update_installation(&h, original.clone()).await;

        assert!(
            h.app
                .repair_plugin_installation_compatibility(original.clone())
                .await
                .unwrap()
        );
        let repaired = stored_installation(&h, "alpha").await;
        assert_eq!(repaired.id, original.id);
        assert_eq!(repaired.is_enabled, enabled);
        assert_eq!(repaired.installed_at, original.installed_at);
        assert_eq!(repaired.name, "Built-in Alpha");
        assert_eq!(repaired.version, "0.1.0");
        assert_eq!(repaired.source_kind, PluginSourceKind::Bundled);
        assert!(repaired.is_builtin);
        assert_eq!(repaired.wasm_digest_algo, None);
        assert_eq!(repaired.wasm_digest, None);
        assert_eq!(repaired.artifact_digest, None);
        assert_eq!(repaired.source_url, None);
        assert_eq!(repaired.manifest_url, None);
        assert_eq!(repaired.scryer_constraint, None);
        assert_eq!(
            repaired.descriptor_json,
            Some(serde_json::to_string(&builtin).unwrap())
        );
        assert!(
            h.plugin_repo
                .get_plugin_installation_wasm_payload("alpha")
                .await
                .unwrap()
                .is_none(),
            "a built-in stores no component"
        );

        assert!(
            !h.app
                .repair_plugin_installation_compatibility(repaired.clone())
                .await
                .unwrap()
        );
        assert_eq!(
            serde_json::to_value(stored_installation(&h, "alpha").await).unwrap(),
            serde_json::to_value(repaired).unwrap()
        );
    }
}

#[tokio::test]
async fn a_working_catalog_override_of_a_builtin_is_kept() {
    let (provider, _) = provider_with_builtin_alpha();
    let h = bootstrap_plugins(Some(provider));
    let original = official_catalog_installation("alpha", "9.9.9");
    seed_auto_update_installation(&h, original.clone()).await;
    register_stored_component(&h, &original);

    assert!(
        !h.app
            .repair_plugin_installation_compatibility(original.clone())
            .await
            .unwrap()
    );
    assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
}

#[tokio::test]
async fn plugin_compatibility_rejects_invalid_artifact_without_mutating_original() {
    let h = bootstrap_plugins(None);
    let original = official_catalog_installation("alpha", "0.1.0");
    seed_auto_update_installation(&h, original.clone()).await;
    // No descriptor registration: the runtime loader rejects these bytes.
    assert!(
        h.app
            .repair_plugin_installation_compatibility(original.clone())
            .await
            .is_err()
    );
    assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
}

#[tokio::test]
async fn plugin_compatibility_does_not_replace_other_origins_with_a_same_named_builtin() {
    for source_kind in [PluginSourceKind::Manual, PluginSourceKind::Community] {
        let (provider, _) = provider_with_builtin_alpha();
        let h = bootstrap_plugins(Some(provider));
        let mut original = official_catalog_installation("alpha", "0.1.0");
        original.source_kind = source_kind;
        seed_auto_update_installation(&h, original.clone()).await;
        assert!(
            h.app
                .repair_plugin_installation_compatibility(original.clone())
                .await
                .is_err()
        );
        assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
    }
}

#[tokio::test]
async fn plugin_compatibility_does_not_revert_to_a_builtin_with_another_plugin_id() {
    let (provider, _) = provider_with_builtin_alpha();
    let h = bootstrap_plugins(Some(provider));
    let mut original = official_catalog_installation("alpha-fork", "0.1.0");
    original.provider_type = "alpha".into();
    seed_auto_update_installation(&h, original.clone()).await;
    assert!(
        h.app
            .repair_plugin_installation_compatibility(original.clone())
            .await
            .is_err()
    );
    assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
}

/// An installation stored by a host that did not know a field of its
/// component's descriptor, and the row it should become. The component is
/// registered as what the stored bytes load as.
fn installation_with_a_dropped_field(
    h: &TestHarness,
    source_kind: PluginSourceKind,
) -> (PluginInstallation, PluginInstallation) {
    let stored = make_runtime_plugin_load("alpha", "indexer", "alpha").descriptor;
    let mut embedded = stored.clone();
    let scryer_plugin_sdk::ProviderDescriptor::Indexer(indexer) = &mut embedded.provider else {
        panic!("the fixture is an indexer");
    };
    indexer.config_fields[0].folder_access =
        Some(scryer_plugin_sdk::ConfigFolderAccess::ReadWrite);
    let mut original = official_catalog_installation("alpha", "0.1.0");
    original.source_kind = source_kind;
    if source_kind == PluginSourceKind::Manual {
        original.support_tier = PluginSupportTier::Unverified;
        original.source_url = None;
        original.source_repo = None;
        original.artifact_digest = None;
    }
    original.descriptor_json = Some(serde_json::to_string(&stored).unwrap());
    let refreshed = PluginInstallation {
        descriptor_json: Some(serde_json::to_string(&embedded).unwrap()),
        ..original.clone()
    };
    assert_ne!(original.descriptor_json, refreshed.descriptor_json);
    h.plugin_descriptor_loader
        .register(AUTO_UPDATE_WASM_BYTES, embedded);
    (original, refreshed)
}

/// No catalog is available here, so nothing could replace the plugin.
#[tokio::test]
async fn a_stored_descriptor_without_a_field_is_refreshed_from_the_component() {
    for source_kind in [PluginSourceKind::Downloaded, PluginSourceKind::Manual] {
        let h = bootstrap_plugins(None);
        let (original, refreshed) = installation_with_a_dropped_field(&h, source_kind);
        seed_auto_update_installation(&h, original.clone()).await;

        // The second run finds nothing left to do.
        for row in [original, refreshed.clone()] {
            assert!(
                !h.app
                    .repair_plugin_installation_compatibility(row)
                    .await
                    .unwrap()
            );
            assert_unchanged(&h, refreshed.clone(), AUTO_UPDATE_WASM_BYTES).await;
        }
    }
}

#[tokio::test]
async fn a_blocker_clears_when_only_the_stored_descriptor_is_behind() {
    let h = bootstrap_plugins(None);
    let (original, refreshed) = installation_with_a_dropped_field(&h, PluginSourceKind::Manual);
    seed_auto_update_installation(&h, original.clone()).await;
    h.app
        .set_plugin_blocker(&original, Some(incompatible("differs from its metadata")))
        .await
        .unwrap();
    h.app
        .finalize_runtime_plugin_mutation("notification", false)
        .await
        .unwrap();
    assert!(
        !h.app
            .runtime
            .plugins
            .compatibility_blockers
            .read()
            .await
            .contains_key("alpha")
    );
    assert_unchanged(&h, refreshed, AUTO_UPDATE_WASM_BYTES).await;
}

/// The component decides what it is, and the installation what it may be.
#[tokio::test]
async fn a_component_that_is_not_what_was_installed_is_refused_and_nothing_is_stored() {
    let described = |plugin_type: &str| {
        make_runtime_plugin_load("alpha", plugin_type, "alpha").descriptor
    };
    let mut other_id = described("indexer");
    other_id.id = "beta".into();
    let mut other_sdk = described("indexer");
    other_sdk.sdk_constraint = ">=999.0.0".into();
    let mut runs_programs = described("notification");
    let scryer_plugin_sdk::ProviderDescriptor::Notification(notification) =
        &mut runs_programs.provider
    else {
        panic!("the fixture is a notification provider");
    };
    notification.capabilities.requires_host_process = true;

    use crate::PluginReason;
    for (plugin_type, embedded, reason) in [
        (
            "indexer",
            other_id,
            PluginReason::ComponentReplacementChangedPluginIdentity,
        ),
        (
            "indexer",
            described("notification"),
            PluginReason::ComponentReplacementChangedPluginIdentity,
        ),
        (
            "indexer",
            other_sdk,
            PluginReason::DescriptorSdkIncompatible,
        ),
        // The stored copy does not mention the capability.
        (
            "notification",
            runs_programs,
            PluginReason::RequestsHostProcessCapabilityWhichReservedOfficialPlugins,
        ),
    ] {
        let h = bootstrap_plugins(None);
        let mut original = official_catalog_installation("alpha", "0.1.0");
        original.source_kind = PluginSourceKind::Manual;
        original.support_tier = PluginSupportTier::Unverified;
        original.plugin_type = plugin_type.into();
        original.descriptor_json = Some(serde_json::to_string(&described(plugin_type)).unwrap());
        seed_auto_update_installation(&h, original.clone()).await;
        h.plugin_descriptor_loader
            .register(AUTO_UPDATE_WASM_BYTES, embedded);

        let refused = h.app.check_stored_plugin(&original).await.err().unwrap();
        assert_eq!(refused.reason(), Some(reason.code()), "{refused}");
        assert!(
            h.app
                .repair_plugin_installation_compatibility(original.clone())
                .await
                .is_err()
        );
        assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
    }
}

#[tokio::test]
async fn bytes_that_do_not_match_their_recorded_digest_refresh_nothing() {
    for source_kind in [PluginSourceKind::Downloaded, PluginSourceKind::Manual] {
        let h = bootstrap_plugins(None);
        let (mut original, _) = installation_with_a_dropped_field(&h, source_kind);
        original.wasm_digest = Some(blake3::hash(b"other bytes").to_hex().to_string());
        seed_auto_update_installation(&h, original.clone()).await;
        assert!(
            h.app
                .repair_plugin_installation_compatibility(original.clone())
                .await
                .is_err()
        );
        assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
    }
}

#[tokio::test]
async fn plugin_compatibility_rejects_a_stored_descriptor_of_another_provider_family() {
    let h = bootstrap_plugins(None);
    let mut original = official_catalog_installation("alpha", "0.1.0");
    let descriptor = make_runtime_plugin_load("alpha", "notification", "alpha").descriptor;
    original.descriptor_json = Some(serde_json::to_string(&descriptor).unwrap());
    seed_auto_update_installation(&h, original.clone()).await;
    h.plugin_descriptor_loader
        .register(AUTO_UPDATE_WASM_BYTES, descriptor);
    assert!(
        h.app
            .repair_plugin_installation_compatibility(original.clone())
            .await
            .is_err()
    );
    assert_unchanged(&h, original, AUTO_UPDATE_WASM_BYTES).await;
}

#[tokio::test]
async fn plugin_compatibility_blocker_survives_unrelated_mutation_and_clears_after_valid_repair() {
    let (provider, _) = provider_with_builtin_alpha();
    let h = bootstrap_plugins(Some(provider));
    let original = official_catalog_installation("alpha", "0.1.0");
    seed_auto_update_installation(&h, original.clone()).await;
    h.app
        .set_plugin_blocker(&original, Some(incompatible("incompatible artifact")))
        .await
        .unwrap();
    h.app
        .finalize_runtime_plugin_mutation("indexer", false)
        .await
        .unwrap();
    assert!(
        h.app
            .runtime
            .plugins
            .compatibility_blockers
            .read()
            .await
            .contains_key("alpha")
    );
    assert!(
        h.app
            .repair_plugin_installation_compatibility(original)
            .await
            .unwrap()
    );
    h.app
        .finalize_runtime_plugin_mutation("indexer", false)
        .await
        .unwrap();
    assert!(
        !h.app
            .runtime
            .plugins
            .compatibility_blockers
            .read()
            .await
            .contains_key("alpha")
    );
}

#[tokio::test]
async fn plugin_compatibility_unrelated_mutation_preserves_incompatible_host_and_sdk_blockers() {
    for host_constraint in [true, false] {
        let h = bootstrap_plugins(None);
        let original = official_catalog_installation("alpha", "0.1.0");
        seed_auto_update_installation(&h, original.clone()).await;
        register_stored_component(&h, &original);
        assert!(
            !h.app
                .repair_plugin_installation_compatibility(original)
                .await
                .unwrap()
        );
        let mut installation = h
            .plugin_repo
            .get_plugin_installation("alpha")
            .await
            .unwrap()
            .unwrap();
        if host_constraint {
            installation.scryer_constraint = Some(">=999.0.0".into());
        } else {
            installation.sdk_constraint = ">=999.0.0".into();
        }
        h.plugin_repo
            .update_plugin_installation(&installation, None)
            .await
            .unwrap();
        h.app
            .set_plugin_blocker(&installation, Some(incompatible("incompatible contract")))
            .await
            .unwrap();
        h.app
            .finalize_runtime_plugin_mutation("notification", false)
            .await
            .unwrap();
        assert!(
            h.app
                .runtime
                .plugins
                .compatibility_blockers
                .read()
                .await
                .contains_key("alpha")
        );
        if host_constraint {
            installation.scryer_constraint = None;
        } else {
            installation.sdk_constraint = plugin_descriptor_sdk_constraint(
                &serde_json::from_str(installation.descriptor_json.as_deref().unwrap()).unwrap(),
            );
        }
        h.plugin_repo
            .update_plugin_installation(&installation, None)
            .await
            .unwrap();
        h.app
            .finalize_runtime_plugin_mutation("notification", false)
            .await
            .unwrap();
        assert!(
            !h.app
                .runtime
                .plugins
                .compatibility_blockers
                .read()
                .await
                .contains_key("alpha")
        );
    }
}

async fn blocker_sentence(h: &TestHarness, provider: &str) -> Option<String> {
    h.app
        .plugin_blocker_for_provider(provider)
        .await
        .map(|blocker| blocker.sentence())
}

async fn blocker_sentences(h: &TestHarness, providers: &[&str]) -> Vec<Option<String>> {
    h.app
        .plugin_blockers_for_providers(providers)
        .await
        .into_iter()
        .map(|blocker| blocker.map(|blocker| blocker.sentence()))
        .collect()
}

#[tokio::test]
async fn blocked_plugins_are_found_by_provider_type_not_only_by_plugin_id() {
    let h = bootstrap_plugins(None);
    let mut installation = official_catalog_installation("alpha-legacy", "0.1.0");
    installation.provider_type = "alpha".into();
    seed_auto_update_installation(&h, installation.clone()).await;
    h.app
        .set_plugin_blocker(&installation, Some(incompatible("no compatible build")))
        .await
        .unwrap();

    assert_eq!(
        blocker_sentence(&h, "alpha").await,
        Some(incompatible("no compatible build").sentence()),
        "the configured provider type must reach a blocker keyed by plugin id"
    );
    assert_eq!(
        blocker_sentence(&h, "  ALPHA  ").await,
        Some(incompatible("no compatible build").sentence()),
        "provider keys are normalized before lookup"
    );
    assert_eq!(blocker_sentence(&h, "beta").await, None);
}

#[tokio::test]
async fn batched_provider_blockers_match_the_per_provider_lookup() {
    let h = bootstrap_plugins(None);
    let providers = ["beta", "  ALPHA  ", "gamma", "alpha", "", "delta"];
    assert_eq!(
        blocker_sentences(&h, &providers).await,
        vec![None::<String>; providers.len()],
        "no blockers means no reasons"
    );
    let mut legacy = official_catalog_installation("alpha-legacy", "0.1.0");
    legacy.provider_type = "alpha".into();
    seed_auto_update_installation(&h, legacy.clone()).await;
    let gamma = official_catalog_installation("gamma", "0.1.0");
    seed_auto_update_installation(&h, gamma.clone()).await;
    h.app
        .set_plugin_blocker(&legacy, Some(incompatible("no compatible build")))
        .await
        .unwrap();
    h.app
        .set_plugin_blocker(&gamma, Some(incompatible("gamma is retired")))
        .await
        .unwrap();

    let mut expected = Vec::new();
    for provider in providers {
        expected.push(blocker_sentence(&h, provider).await);
    }
    assert_eq!(blocker_sentences(&h, &providers).await, expected);
    assert_eq!(
        expected,
        vec![
            None,
            Some(incompatible("no compatible build").sentence()),
            Some(incompatible("gamma is retired").sentence()),
            Some(incompatible("no compatible build").sentence()),
            None,
            None,
        ]
    );
    assert!(h.app.plugin_blockers_for_providers(&[]).await.is_empty());
}

#[tokio::test]
async fn testing_a_blocked_provider_says_it_is_blocked_and_why() {
    let h = bootstrap_plugins(None);
    let installation = official_catalog_installation("alpha", "0.1.0");
    seed_auto_update_installation(&h, installation.clone()).await;
    h.app
        .set_plugin_blocker(
            &installation,
            Some(incompatible(
                "Alpha is deprecated and has no build for this version of Scryer.",
            )),
        )
        .await
        .unwrap();

    let error = h
        .app
        .ensure_provider_plugin_not_blocked("alpha")
        .await
        .expect_err("a blocked provider cannot be tested");
    let message = error.to_string();
    assert!(
        message.contains("blocked"),
        "the operator must be told the plugin is blocked: {message}"
    );
    assert!(
        message.contains("deprecated and has no build"),
        "the blocker's own reason must be carried through: {message}"
    );
    h.app
        .ensure_provider_plugin_not_blocked("beta")
        .await
        .expect("an unblocked provider is testable");
}

#[tokio::test]
async fn a_blocked_download_client_stops_reporting_stale_healthy() {
    let h = bootstrap_plugins(None);
    let mut installation = official_catalog_installation("alpha", "0.1.0");
    installation.provider_type = "alpha".into();
    seed_auto_update_installation(&h, installation.clone()).await;
    h.app
        .set_plugin_blocker(&installation, Some(incompatible("no compatible build")))
        .await
        .unwrap();

    let client = |client_type: &str| scryer_domain::DownloadClientConfig {
        id: format!("client-{client_type}"),
        name: format!("{client_type} client"),
        client_type: client_type.to_string(),
        config_json: "{}".into(),
        client_priority: 1,
        is_enabled: true,
        // What the row still holds from before the upgrade.
        status: scryer_domain::DownloadClientStatus::Healthy,
        last_error: None,
        last_seen_at: None,
        proxy_config_id: None,
        created_at: Utc::now(),
        updated_at: Utc::now(),
    };
    let mut configs = vec![client("alpha"), client("beta")];
    h.app
        .apply_plugin_blockers_to_download_clients(&mut configs)
        .await;

    assert_eq!(
        configs[0].status,
        scryer_domain::DownloadClientStatus::Error
    );
    assert_eq!(
        configs[0].last_error.as_deref(),
        Some(incompatible("no compatible build").sentence().as_str()),
        "the operator must see why the client cannot run"
    );
    assert_eq!(
        configs[1].status,
        scryer_domain::DownloadClientStatus::Healthy,
        "an unblocked client keeps its stored health"
    );
    assert!(configs[1].last_error.is_none());
}

/// The catalog's SIMD fixture for `alpha`, published at `version`.
fn alpha_simd_catalog_json(version: &str) -> String {
    alpha_baseline_and_simd_catalog_json().replace("\"1.0.0\"", &format!("\"{version}\""))
}

async fn harness_with_builtin_alpha_and_catalog(version: &str) -> TestHarness {
    let (provider, _) = provider_with_builtin_alpha();
    let h = bootstrap_plugins_inner(
        Some(provider),
        &["simd128"],
        Some(MockSettingsStore::with_plugin_auto_update(true)),
    );
    h.plugin_repo
        .store_raw_catalog_source(
            CENTRAL_CATALOG_SOURCE_KEY,
            "central",
            Some(alpha_simd_catalog_json(version)),
        )
        .await;
    h
}

async fn alpha_update_offered(h: &TestHarness) -> bool {
    let listed = h.app.list_available_plugins(&admin()).await.unwrap();
    assert_eq!(
        listed
            .iter()
            .map(|plugin| plugin.id.as_str())
            .collect::<Vec<_>>(),
        ["alpha"]
    );
    listed[0].update_available
}

#[tokio::test]
async fn a_native_builtin_is_never_offered_or_given_a_catalog_build() {
    // The host's own `alpha` is 0.1.0: once a newer patch release, and once the
    // same version as an artifact this host prefers.
    for catalog_version in ["0.1.1", "0.1.0"] {
        let h = harness_with_builtin_alpha_and_catalog(catalog_version).await;
        let bundled = make_installation("alpha", "0.1.0", true, true);
        h.plugin_repo
            .installations
            .lock()
            .await
            .push(bundled.clone());

        assert!(!alpha_update_offered(&h).await, "catalog {catalog_version}");
        assert_eq!(h.app.plugin_update_count(&admin()).await.unwrap(), 0);
        assert!(auto_update_candidate_ids(&h).await.is_empty());

        let report = h.app.run_scheduled_plugin_auto_update().await;
        assert!(report.updated.is_empty());
        assert!(report.failed.is_empty());
        assert_eq!(report.error, None);
        assert_eq!(
            serde_json::to_value(stored_installation(&h, "alpha").await).unwrap(),
            serde_json::to_value(bundled).unwrap()
        );
    }
}

#[tokio::test]
async fn an_operator_override_of_a_native_builtin_is_updated_like_any_download() {
    let h = harness_with_builtin_alpha_and_catalog("0.1.1").await;
    seed_auto_update_installation(&h, official_catalog_installation("alpha", "0.1.0")).await;

    assert!(alpha_update_offered(&h).await);
    assert_eq!(h.app.plugin_update_count(&admin()).await.unwrap(), 1);
    assert_eq!(auto_update_candidate_ids(&h).await, ["alpha"]);
}

/// Indexers of `alpha` with a credential and limits, plus a child one of them
/// manages.
async fn seed_alpha_indexers(h: &TestHarness) -> serde_json::Value {
    let mut parent = make_indexer_config("alpha");
    parent.api_key_encrypted = Some("retained-test-credential".into());
    parent.rate_limit_seconds = Some(7);
    parent.max_requests_per_day = Some(100);
    parent.last_error_message = Some("slow down".into());
    let mut child = make_indexer_config("alpha");
    child.managed_parent_config_id = Some(parent.id.clone());
    child.managed_child_key = Some("child-1".into());
    let mut configs = h.indexer_config_repo.store.lock().await;
    configs.extend([parent, child]);
    serde_json::to_value(&*configs).unwrap()
}

async fn stored_indexers(h: &TestHarness) -> serde_json::Value {
    serde_json::to_value(&*h.indexer_config_repo.store.lock().await).unwrap()
}

#[tokio::test]
async fn uninstalling_an_override_reverts_to_the_builtin_and_keeps_its_indexers() {
    for source_kind in [PluginSourceKind::Downloaded, PluginSourceKind::Manual] {
        for enabled in [true, false] {
            let (provider, _) = provider_with_builtin_alpha();
            let h = bootstrap_plugins(Some(provider));
            let mut original = official_catalog_installation("alpha", "9.9.9");
            original.source_kind = source_kind;
            original.support_tier = PluginSupportTier::Unverified;
            original.publisher = Some("someone".into());
            original.is_enabled = enabled;
            seed_auto_update_installation(&h, original.clone()).await;
            let indexers = seed_alpha_indexers(&h).await;

            h.app.uninstall_plugin(&admin(), "alpha").await.unwrap();

            let reverted = stored_installation(&h, "alpha").await;
            assert_eq!(reverted.id, original.id);
            assert_eq!(reverted.name, "Built-in Alpha");
            assert_eq!(reverted.version, "0.1.0");
            assert_eq!(reverted.source_kind, PluginSourceKind::Bundled);
            assert_eq!(reverted.support_tier, PluginSupportTier::Official);
            assert_eq!(reverted.publisher, None);
            assert!(reverted.is_builtin);
            assert_eq!(reverted.is_enabled, enabled);
            assert_eq!(stored_indexers(&h).await, indexers);
            let expected: &[&str] = if enabled { &["alpha"] } else { &[] };
            assert_eq!(
                h.plugin_provider
                    .as_ref()
                    .unwrap()
                    .available_provider_types(),
                expected
            );
        }
    }
}

#[tokio::test]
async fn uninstalling_another_plugin_for_a_builtin_provider_leaves_the_builtin_running() {
    let (provider, _) = provider_with_builtin_alpha();
    let h = bootstrap_plugins(Some(provider));
    let builtin = make_installation("alpha", "0.1.0", true, true);
    h.plugin_repo
        .installations
        .lock()
        .await
        .push(builtin.clone());
    let mut other = official_catalog_installation("other-alpha", "9.9.9");
    other.provider_type = "alpha".into();
    seed_auto_update_installation(&h, other).await;
    let indexers = seed_alpha_indexers(&h).await;

    h.app
        .uninstall_plugin(&admin(), "other-alpha")
        .await
        .unwrap();

    assert_eq!(
        serde_json::to_value(h.plugin_repo.list_plugin_installations().await.unwrap()).unwrap(),
        serde_json::to_value([builtin]).unwrap()
    );
    assert_eq!(stored_indexers(&h).await, indexers);
    assert_eq!(
        h.plugin_provider
            .as_ref()
            .unwrap()
            .available_provider_types(),
        ["alpha"]
    );
}

#[tokio::test]
async fn a_disabled_override_keeps_its_provider_off_after_a_reload() {
    let (provider, _) = provider_with_builtin_alpha();
    let h = bootstrap_plugins(Some(provider));
    let mut disabled = official_catalog_installation("alpha", "9.9.9");
    disabled.is_enabled = false;
    seed_auto_update_installation(&h, disabled).await;

    let report = h.app.load_runtime_plugins_at_boot().await.unwrap();

    assert_eq!(report.disabled_builtins, ["alpha"]);
    assert!(
        h.plugin_provider
            .as_ref()
            .unwrap()
            .available_provider_types()
            .is_empty()
    );
}

#[test]
fn only_a_provider_nothing_enabled_serves_is_held_back() {
    let ships = |plugin_type: &str, provider: &str| plugin_type == "indexer" && provider == "alpha";
    let builtin = |enabled| make_installation("alpha", "0.1.0", true, enabled);
    let override_build = |id: &str, enabled| {
        let mut installation = official_catalog_installation(id, "9.9.9");
        installation.provider_type = "alpha".into();
        installation.is_enabled = enabled;
        installation
    };
    let unrelated = {
        let mut installation = official_catalog_installation("beta", "1.0.0");
        installation.is_enabled = false;
        installation
    };
    let held_back = |installations: &[PluginInstallation]| {
        disabled_builtin_provider_types(installations, ships)
    };

    assert_eq!(held_back(&[builtin(false)]), ["alpha"]);
    assert_eq!(held_back(&[override_build("alpha", false)]), ["alpha"]);
    assert_eq!(
        held_back(&[builtin(true), override_build("other-alpha", false)]),
        Vec::<String>::new(),
        "turning off a second plugin leaves the enabled built-in running"
    );
    assert_eq!(
        held_back(&[override_build("alpha", true)]),
        Vec::<String>::new()
    );
    assert_eq!(held_back(&[unrelated]), Vec::<String>::new());
}
