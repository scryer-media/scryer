use super::*;
use scryer_application::RuntimePluginLoad;
use scryer_application::testing::AppUseCaseTestExt;
use scryer_domain::{PluginInstallation, PluginSourceKind, PluginSupportTier, PluginWasmEncoding};
use scryer_infrastructure_sql::runtime::{SqlArg, SqlRuntime};
use std::sync::Arc;

use crate::middleware::integration_test_common as common;

const LEGACY_MODULE: &[u8] = b"\0asm\x01\0\0\0";

fn builtin_load() -> RuntimePluginLoad {
    let asset = scryer_plugins::builtins::INDEXER_BUILTINS[0];
    RuntimePluginLoad {
        installation_id: None,
        settings: Default::default(),
        descriptor: serde_json::from_str(asset.descriptor_json()).unwrap(),
        wasm_bytes: Vec::new(),
        first_party: true,
    }
}

fn old_installation(id: &str, manual: bool) -> PluginInstallation {
    let mut runtime = builtin_load();
    let mut json = serde_json::to_value(&runtime.descriptor).unwrap();
    json["id"] = id.into();
    if manual {
        json["provider"]["provider_type"] = id.into();
    }
    runtime.descriptor = serde_json::from_value(json).unwrap();
    let descriptor = runtime.descriptor;
    let now = chrono::Utc::now();
    PluginInstallation {
        id: format!("installation-{id}"),
        plugin_id: id.into(),
        name: descriptor.name.clone(),
        description: "Legacy installation retained during upgrade".into(),
        version: descriptor.version.clone(),
        sdk_version: descriptor.sdk_version.clone(),
        sdk_constraint: descriptor.sdk_constraint.clone(),
        scryer_constraint: None,
        plugin_type: descriptor.plugin_type().into(),
        provider_type: descriptor.provider_type().into(),
        source_kind: if manual {
            PluginSourceKind::Manual
        } else {
            PluginSourceKind::Downloaded
        },
        is_enabled: true,
        is_builtin: false,
        wasm_encoding: PluginWasmEncoding::Identity,
        wasm_digest_algo: Some("blake3".into()),
        wasm_digest: Some(scryer_application::plugin_wasm_blake3_digest(LEGACY_MODULE)),
        artifact_digest: None,
        source_url: None,
        support_tier: if manual {
            PluginSupportTier::Unverified
        } else {
            PluginSupportTier::Official
        },
        publisher: None,
        docs_url: None,
        source_repo: None,
        manifest_url: None,
        descriptor_json: Some(serde_json::to_string(&descriptor).unwrap()),
        installed_at: now,
        updated_at: now,
    }
}

/// A catalog build of a built-in that no longer validates gives way to the
/// native built-in, without the catalog. A manual upload is blocked and kept
/// byte for byte.
#[tokio::test]
async fn plugin_compatibility_startup_reverts_builtin_override_and_retains_blocked_manual_artifact()
{
    let ctx = common::TestContext::new().await;
    let datastore = ctx.db.datastore();
    let store = DatastoreCustomizationStore::new(datastore.clone());
    let builtin = builtin_load().descriptor;
    let mut original = old_installation(&builtin.id, false);
    original.is_enabled = false;
    let manual = old_installation("legacy-manual", true);
    for installation in [&original, &manual] {
        store
            .create_plugin_installation(installation, Some(LEGACY_MODULE))
            .await
            .unwrap();
        SqlRuntime::execute_write(&datastore, "seed_provider_configuration",
            "INSERT INTO indexers (id, name, provider_type, base_url, api_key_encrypted, config_json, created_at, updated_at)
             VALUES ({}, {}, {}, 'https://indexer.test', 'retained-test-credential', {}, {}, {})",
            vec![SqlArg::Text(format!("indexer-{}", installation.plugin_id)), SqlArg::Text(installation.name.clone()),
                SqlArg::Text(installation.provider_type.clone()), SqlArg::Text("{}".into()), SqlArg::Timestamp(chrono::Utc::now()), SqlArg::Timestamp(chrono::Utc::now())])
            .await.unwrap();
    }
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_plugin_installation_store(Arc::new(store.clone()))
            .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
    });
    assert!(!migrate(&app, &datastore, &store).await.unwrap());
    let repaired = store
        .get_plugin_installation(&builtin.id)
        .await
        .unwrap()
        .unwrap();
    assert_eq!(repaired.id, original.id);
    assert!(!repaired.is_enabled);
    assert_eq!(repaired.source_kind, PluginSourceKind::Bundled);
    assert!(repaired.is_builtin);
    assert_eq!(repaired.version, "3.2.3");
    assert_eq!(repaired.wasm_digest, None);
    assert!(
        store
            .get_plugin_installation_wasm_payload(&builtin.id)
            .await
            .unwrap()
            .is_none()
    );
    assert_eq!(
        serde_json::to_value(
            store
                .get_plugin_installation(&manual.plugin_id)
                .await
                .unwrap()
        )
        .unwrap(),
        serde_json::to_value(Some(manual.clone())).unwrap()
    );
    assert_eq!(
        store
            .get_plugin_installation_wasm_payload(&manual.plugin_id)
            .await
            .unwrap()
            .unwrap()
            .bytes,
        LEGACY_MODULE
    );
    assert!(!migrate(&app, &datastore, &store).await.unwrap());
    let blockers = SqlRuntime::fetch_all(datastore.read_exec(),
        "SELECT status FROM application_compatibility_journal WHERE migration_id = {} AND subject_id = {}",
        &[SqlArg::Text(ID.into()), SqlArg::Text(manual.id.clone())]).await.unwrap();
    assert_eq!(blockers.len(), 1);
    assert_eq!(blockers[0].text("status").unwrap(), "blocked");
    let mut timestamp_only = manual.clone();
    timestamp_only.updated_at += chrono::Duration::seconds(1);
    store
        .update_plugin_installation(&timestamp_only, None)
        .await
        .unwrap();
    assert!(!migrate(&app, &datastore, &store).await.unwrap());
    let repeated = SqlRuntime::fetch_all(datastore.read_exec(),
        "SELECT original_metadata FROM application_compatibility_journal WHERE migration_id = {} AND subject_id = {}",
        &[SqlArg::Text(ID.into()), SqlArg::Text(manual.id.clone())]).await.unwrap();
    assert_eq!(
        repeated.len(),
        1,
        "timestamp-only reseeding must reuse the journal entry"
    );
    assert_eq!(
        serde_json::from_str::<serde_json::Value>(&repeated[0].text("original_metadata").unwrap())
            .unwrap(),
        serde_json::to_value(&manual).unwrap()
    );
    let configs = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT provider_type, api_key_encrypted, config_json, is_enabled FROM indexers",
        &[],
    )
    .await
    .unwrap();
    assert_eq!(configs.len(), 2);
    for config in configs {
        assert_eq!(
            config.text("api_key_encrypted").unwrap(),
            "retained-test-credential"
        );
        assert_eq!(config.text("config_json").unwrap(), "{}");
        assert!(config.bool("is_enabled").unwrap());
        assert!(
            [
                original.provider_type.as_str(),
                manual.provider_type.as_str()
            ]
            .contains(&config.text("provider_type").unwrap().as_str())
        );
    }
    let actor = app.find_or_create_default_user().await.unwrap();
    let visible = app.list_available_plugins(&actor).await.unwrap();
    let blocked = visible
        .iter()
        .find(|plugin| plugin.id == manual.plugin_id)
        .expect("manual blocker must be operator visible");
    assert!(blocked.is_enabled);
    assert!(blocked.blocked_reason.is_some());
}

/// A 0.24.0 bundled built-in row: no stored artifact, the built-in's own
/// descriptor metadata.
fn bundled_builtin_installation(
    builtin: scryer_plugins::builtins::BuiltinIndexer,
) -> PluginInstallation {
    let descriptor = RuntimePluginLoad {
        installation_id: None,
        settings: Default::default(),
        descriptor: serde_json::from_str(builtin.descriptor_json()).unwrap(),
        wasm_bytes: Vec::new(),
        first_party: true,
    }
    .descriptor;
    let now = chrono::Utc::now();
    PluginInstallation {
        id: format!("installation-{}", descriptor.id),
        plugin_id: descriptor.id.clone(),
        name: descriptor.name.clone(),
        description: builtin.description().into(),
        version: "3.2.3".into(),
        sdk_version: "3.20.0".into(),
        sdk_constraint: ">=3.20.0, <4.0.0".into(),
        scryer_constraint: None,
        plugin_type: "indexer".into(),
        provider_type: descriptor.provider_type().into(),
        source_kind: PluginSourceKind::Bundled,
        is_enabled: true,
        is_builtin: true,
        wasm_encoding: PluginWasmEncoding::Identity,
        wasm_digest_algo: None,
        wasm_digest: None,
        artifact_digest: None,
        source_url: None,
        support_tier: PluginSupportTier::Official,
        publisher: None,
        docs_url: None,
        source_repo: None,
        manifest_url: None,
        descriptor_json: None,
        installed_at: now,
        updated_at: now,
    }
}

/// Built-ins run natively: the pass validates them without writing their
/// rows, so a store that refuses every plugin write still converges.
#[tokio::test]
async fn plugin_compatibility_passes_bundled_builtins_without_writing_them() {
    let ctx = common::TestContext::new().await;
    let datastore = ctx.db.datastore();
    let store = DatastoreCustomizationStore::new(datastore.clone());
    let originals = scryer_plugins::builtins::INDEXER_BUILTINS
        .iter()
        .map(|builtin| bundled_builtin_installation(*builtin))
        .collect::<Vec<_>>();
    for original in &originals {
        store
            .create_plugin_installation(original, None)
            .await
            .unwrap();
    }
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_plugin_installation_store(Arc::new(store.clone()))
            .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
    });
    SqlRuntime::execute_write(
        &datastore,
        "inject_plugin_write_failure",
        "CREATE TRIGGER reject_plugin_update BEFORE UPDATE ON plugin_installations
         BEGIN SELECT RAISE(ABORT, 'synthetic plugin write failure'); END",
        vec![],
    )
    .await
    .unwrap();
    assert!(migrate(&app, &datastore, &store).await.unwrap());
    assert!(migrate(&app, &datastore, &store).await.unwrap());
    for original in &originals {
        assert_eq!(
            serde_json::to_value(
                store
                    .get_plugin_installation(&original.plugin_id)
                    .await
                    .unwrap()
            )
            .unwrap(),
            serde_json::to_value(Some(original.clone())).unwrap()
        );
        assert!(
            store
                .get_plugin_installation_wasm_payload(&original.plugin_id)
                .await
                .unwrap()
                .is_none()
        );
    }
}

#[tokio::test]
async fn plugin_compatibility_store_failure_keeps_original_bytes_and_retry_converges() {
    let ctx = common::TestContext::new().await;
    let datastore = ctx.db.datastore();
    let store = DatastoreCustomizationStore::new(datastore.clone());
    let original = old_installation("newznab", false);
    store
        .create_plugin_installation(&original, Some(LEGACY_MODULE))
        .await
        .unwrap();
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_plugin_installation_store(Arc::new(store.clone()))
            .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
    });
    SqlRuntime::execute_write(
        &datastore,
        "inject_plugin_write_failure",
        "CREATE TRIGGER reject_plugin_update BEFORE UPDATE ON plugin_installations
         BEGIN SELECT RAISE(ABORT, 'synthetic plugin write failure'); END",
        vec![],
    )
    .await
    .unwrap();
    assert!(!migrate(&app, &datastore, &store).await.unwrap());
    assert_eq!(
        serde_json::to_value(store.get_plugin_installation("newznab").await.unwrap()).unwrap(),
        serde_json::to_value(Some(original.clone())).unwrap()
    );
    assert_eq!(
        store
            .get_plugin_installation_wasm_payload("newznab")
            .await
            .unwrap()
            .unwrap()
            .bytes,
        LEGACY_MODULE
    );
    SqlRuntime::execute_write(
        &datastore,
        "remove_plugin_write_failure",
        "DROP TRIGGER reject_plugin_update",
        vec![],
    )
    .await
    .unwrap();
    assert!(migrate(&app, &datastore, &store).await.unwrap());
    let repaired = store
        .get_plugin_installation("newznab")
        .await
        .unwrap()
        .unwrap();
    assert_eq!(repaired.id, original.id);
    assert_eq!(repaired.source_kind, PluginSourceKind::Bundled);
}

/// An instance upgraded from 0.24.0 with built-in indexers configured keeps
/// every indexer row, its settings, state and limits, and nothing blocks or
/// disables the built-ins it uses.
#[tokio::test]
async fn upgraded_builtin_indexers_keep_their_rows_settings_state_and_limits() {
    let ctx = common::TestContext::new().await;
    let datastore = ctx.db.datastore();
    let store = DatastoreCustomizationStore::new(datastore.clone());
    for builtin in scryer_plugins::builtins::INDEXER_BUILTINS {
        store
            .create_plugin_installation(&bundled_builtin_installation(*builtin), None)
            .await
            .unwrap();
    }
    for (id, provider, config) in [
        (
            "indexer-newznab",
            "newznab",
            r#"{"profile_id":"custom","api_path":"/api","additional_parameters":"dl=1"}"#,
        ),
        ("indexer-torznab", "torznab", r#"{"minimum_seeders":"3"}"#),
    ] {
        SqlRuntime::execute_write(
            &datastore,
            "seed_0_24_0_indexer",
            "INSERT INTO indexers (id, name, provider_type, base_url, api_key_encrypted,
                rate_limit_seconds, rate_limit_burst, disabled_until, is_enabled,
                last_health_status, last_error_at, config_json, enable_interactive_search,
                enable_auto_search, max_queries_per_minute, max_requests_per_month,
                max_grabs_per_month, max_requests_per_day, max_grabs_per_day,
                last_error_code, last_error_message, created_at, updated_at)
             VALUES ({}, {}, {}, 'https://indexer.test', 'retained-test-credential',
                7, 3, '2026-01-02T03:04:05Z', 1, 'degraded', '2026-01-01T00:00:00Z', {}, 0,
                1, 11, 1000, 50, 100, 10, 'INDEXER_RATE_LIMITED', 'slow down',
                '2025-12-01T00:00:00Z', '2025-12-02T00:00:00Z')",
            vec![
                SqlArg::Text(id.into()),
                SqlArg::Text(format!("Synthetic {provider}")),
                SqlArg::Text(provider.into()),
                SqlArg::Text(config.into()),
            ],
        )
        .await
        .unwrap();
        SqlRuntime::execute_write(&datastore, "seed_0_24_0_backoff",
            "INSERT INTO indexer_system_backoffs (indexer_id, disabled_until, escalation_level, created_at, updated_at)
             VALUES ({}, '2026-01-03T00:00:00Z', 2, '2025-12-03T00:00:00Z', '2025-12-03T00:00:00Z')",
            vec![SqlArg::Text(id.into())])
            .await.unwrap();
    }
    let snapshot = || async {
        let mut rows = Vec::new();
        for sql in [
            "SELECT json_object('id', id, 'name', name, 'provider_type', provider_type,
                'base_url', base_url, 'api_key_encrypted', api_key_encrypted,
                'rate_limit_seconds', rate_limit_seconds, 'rate_limit_burst', rate_limit_burst,
                'disabled_until', disabled_until, 'is_enabled', is_enabled,
                'last_health_status', last_health_status, 'last_error_at', last_error_at,
                'config_json', config_json, 'enable_interactive_search', enable_interactive_search,
                'enable_auto_search', enable_auto_search,
                'max_queries_per_minute', max_queries_per_minute,
                'max_requests_per_month', max_requests_per_month,
                'max_grabs_per_month', max_grabs_per_month,
                'max_requests_per_day', max_requests_per_day,
                'max_grabs_per_day', max_grabs_per_day, 'last_error_code', last_error_code,
                'last_error_message', last_error_message, 'created_at', created_at,
                'updated_at', updated_at) AS row FROM indexers ORDER BY id",
            "SELECT json_object('indexer_id', indexer_id, 'disabled_until', disabled_until,
                'escalation_level', escalation_level, 'created_at', created_at,
                'updated_at', updated_at) AS row FROM indexer_system_backoffs ORDER BY indexer_id",
        ] {
            for row in SqlRuntime::fetch_all(datastore.read_exec(), sql, &[])
                .await
                .unwrap()
            {
                rows.push(row.text("row").unwrap());
            }
        }
        rows
    };
    let before = snapshot().await;
    assert_eq!(before.len(), 4);
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_plugin_installation_store(Arc::new(store.clone()))
            .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
    });

    assert!(migrate(&app, &datastore, &store).await.unwrap());
    let report = app.load_runtime_plugins_at_boot().await.unwrap();
    assert!(report.compatibility_blocked.is_empty());
    assert!(report.settings_blocked.is_empty());
    assert!(report.disabled_builtins.is_empty());
    assert_eq!(snapshot().await, before);
}

#[tokio::test]
async fn plugin_compatibility_reports_counts_for_the_completion_log() {
    let ctx = common::TestContext::new().await;
    let datastore = ctx.db.datastore();
    let store = DatastoreCustomizationStore::new(datastore.clone());
    let builtin = bundled_builtin_installation(scryer_plugins::builtins::NEWZNAB);
    let manual = old_installation("legacy-manual", true);
    store
        .create_plugin_installation(&builtin, None)
        .await
        .unwrap();
    store
        .create_plugin_installation(&manual, Some(LEGACY_MODULE))
        .await
        .unwrap();
    let override_of_builtin = PluginInstallation {
        provider_type: "torznab".into(),
        ..old_installation("torznab", false)
    };
    store
        .create_plugin_installation(&override_of_builtin, Some(LEGACY_MODULE))
        .await
        .unwrap();
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_plugin_installation_store(Arc::new(store.clone()))
            .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
    });

    // `migrate` returns false here, which stops the runner from recording the
    // migration and logging its own completion line. The counts below are what
    // the pass logs instead, so the operator still sees that it ran.
    let counts = run_pass(&app, &datastore, &store).await.unwrap();
    assert_eq!(counts.replaced, 1, "the unusable override is replaced");
    assert_eq!(counts.blocked, 1, "the manual upload is blocked");
    assert_eq!(counts.unchanged, 1, "the native built-in is unchanged");
    assert!(!migrate(&app, &datastore, &store).await.unwrap());

    let repeat = run_pass(&app, &datastore, &store).await.unwrap();
    assert_eq!(repeat.replaced, 0, "the reverted built-in is unchanged");
    assert_eq!(repeat.blocked, 1);
    assert_eq!(repeat.unchanged, 2);
}

#[tokio::test]
async fn plugin_compatibility_pass_leaves_the_provider_reload_to_the_boot_load() {
    let ctx = common::TestContext::new().await;
    let datastore = ctx.db.datastore();
    let store = DatastoreCustomizationStore::new(datastore.clone());
    let builtin = bundled_builtin_installation(scryer_plugins::builtins::NEWZNAB);
    let manual = old_installation("legacy-manual", true);
    store
        .create_plugin_installation(&builtin, None)
        .await
        .unwrap();
    store
        .create_plugin_installation(&manual, Some(LEGACY_MODULE))
        .await
        .unwrap();
    let reloads =
        Arc::new(scryer_application::testing::ReloadCountingListPluginProvider::default());
    let app = ctx.app.with_test_overrides(|builder| {
        builder
            .with_plugin_installation_store(Arc::new(store.clone()))
            .with_plugin_descriptor_loader(Arc::new(scryer_plugins::WasmPluginDescriptorLoader))
            .with_list_plugin_provider(reloads.clone())
    });

    migrate(&app, &datastore, &store).await.unwrap();
    assert_eq!(
        reloads.reloads(),
        0,
        "the compatibility pass does not reload providers"
    );

    let report = app.load_runtime_plugins_at_boot().await.unwrap();
    assert_eq!(
        reloads.reloads(),
        1,
        "the boot load reloads the providers once"
    );
    assert_eq!(
        report.compatibility_blocked,
        std::slice::from_ref(&manual.plugin_id),
        "the boot load honours the blocker the pass recorded"
    );
    assert!(
        !report.disabled_builtins.contains(&builtin.provider_type),
        "the boot load keeps the native built-in the pass validated"
    );
    assert!(
        !report
            .loaded
            .iter()
            .any(|plugin| plugin.descriptor.id == manual.plugin_id)
    );
}
