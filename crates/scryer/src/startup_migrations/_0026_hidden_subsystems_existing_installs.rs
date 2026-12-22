//! New installs start with some subsystems hidden in the web app. An install
//! that was already in use before that default shows everything, so it gets an
//! explicit empty list unless an administrator already saved one.

use scryer_application::{HIDDEN_SUBSYSTEMS_KEY, SETTINGS_SCOPE_SYSTEM, SETUP_COMPLETE_KEY};
use scryer_infrastructure_configuration::settings::settings_store::SettingsStore;
use scryer_infrastructure_sql::runtime::{SqlRuntime, StoreDatastore};
use scryer_infrastructure_sql::types::SettingsValueRecord;

pub(crate) const ID: &str = "0026_hidden_subsystems_existing_installs";
pub(crate) const DESCRIPTION: &str =
    "keep every subsystem shown on installs in use before some were hidden by default";

const NOTHING_HIDDEN_JSON: &str = "[]";

pub(crate) async fn migrate(
    datastore: &StoreDatastore,
    settings_store: &SettingsStore,
) -> Result<(), String> {
    if !already_in_use(datastore, settings_store).await? {
        return Ok(());
    }
    let saved = settings_store
        .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, HIDDEN_SUBSYSTEMS_KEY, None)
        .await
        .map_err(|error| error.to_string())?
        .is_some_and(|record| SettingsValueRecord::has_override(&record));
    if saved {
        return Ok(());
    }

    settings_store
        .upsert_setting_value(
            SETTINGS_SCOPE_SYSTEM,
            HIDDEN_SUBSYSTEMS_KEY,
            None,
            NOTHING_HIDDEN_JSON,
            "system",
            None,
        )
        .await
        .map_err(|error| error.to_string())?;
    tracing::info!("kept every subsystem shown on an install that was already in use");
    Ok(())
}

/// The test SQL migration 0306 uses: setup was completed, or any title exists.
/// A fresh install has done neither.
async fn already_in_use(
    datastore: &StoreDatastore,
    settings_store: &SettingsStore,
) -> Result<bool, String> {
    let setup_complete = settings_store
        .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, SETUP_COMPLETE_KEY, None)
        .await
        .map_err(|error| error.to_string())?
        .and_then(|record| record.value_json)
        .is_some_and(|value| is_stored_true(&value));
    if setup_complete {
        return Ok(true);
    }
    Ok(SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT 1 AS present FROM titles LIMIT 1",
        &[],
    )
    .await
    .map_err(|error| error.to_string())?
    .is_some())
}

/// Reads a stored boolean by the same forms 0306 accepts, quoted or not.
fn is_stored_true(value_json: &str) -> bool {
    let value = value_json.trim_matches(['"', ' ']);
    ["true", "1", "yes", "on"]
        .iter()
        .any(|accepted| value.eq_ignore_ascii_case(accepted))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings_bootstrap::seed_service_setting_definitions;
    use scryer_application::HIDDEN_SUBSYSTEMS_DEFAULT_JSON;
    use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};
    use scryer_infrastructure_sql::runtime::SqlArg;

    async fn bootstrap_settings_store() -> (tempfile::TempDir, StoreDatastore, SettingsStore) {
        let temp = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new_with_mode(
            temp.path().join("scryer.db").to_string_lossy().to_string(),
            MigrationMode::Apply,
        )
        .await
        .expect("sqlite services");
        let store = SettingsStore::new(services.datastore(), services.encryption_key_state());
        seed_service_setting_definitions(std::sync::Arc::new(store.clone()))
            .await
            .expect("seed setting definitions");
        (temp, services.datastore(), store)
    }

    async fn add_title(datastore: &StoreDatastore) {
        let library_id =
            scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
        SqlRuntime::execute_write(
            datastore,
            "seed_title",
            "INSERT INTO titles (id, name, name_normalized, library_id, root_folder_id, facet, created_at)
             SELECT 'synthetic-title', 'Lanternfall', 'lanternfall', library_id, id, 'movie',
                    '2026-01-01T00:00:00Z'
               FROM library_roots WHERE library_id = {} LIMIT 1",
            vec![SqlArg::Text(library_id)],
        )
        .await
        .expect("seed title");
        assert!(
            SqlRuntime::fetch_optional(datastore.read_exec(), "SELECT id FROM titles", &[])
                .await
                .expect("read titles")
                .is_some()
        );
    }

    async fn store_value(store: &SettingsStore, key: &str, value_json: &str) {
        store
            .upsert_setting_value(
                SETTINGS_SCOPE_SYSTEM,
                key,
                None,
                value_json,
                "ui",
                Some("user-1".to_string()),
            )
            .await
            .expect("store setting");
    }

    async fn hidden(store: &SettingsStore) -> SettingsValueRecord {
        store
            .get_setting_with_defaults(SETTINGS_SCOPE_SYSTEM, HIDDEN_SUBSYSTEMS_KEY, None)
            .await
            .expect("read hidden subsystems")
            .expect("definition is seeded")
    }

    #[tokio::test]
    async fn a_fresh_install_stores_nothing_and_reads_the_default() {
        let (_temp, datastore, store) = bootstrap_settings_store().await;

        migrate(&datastore, &store).await.expect("migration");

        let record = hidden(&store).await;
        assert_eq!(record.value_json, None);
        assert_eq!(record.effective_value_json, HIDDEN_SUBSYSTEMS_DEFAULT_JSON);
    }

    #[tokio::test]
    async fn a_set_up_install_without_a_saved_list_keeps_everything_shown() {
        let (_temp, datastore, store) = bootstrap_settings_store().await;
        store_value(&store, SETUP_COMPLETE_KEY, "true").await;
        // Fills the read cache the way a start that read the seed would.
        assert_eq!(hidden(&store).await.value_json, None);

        // The second run finds the stored list and leaves it alone.
        for _ in 0..2 {
            migrate(&datastore, &store).await.expect("migration");
            let record = hidden(&store).await;
            assert_eq!(record.value_json.as_deref(), Some("[]"));
            assert_eq!(record.effective_value_json, "[]");
        }

        // Later starts seed the definitions again.
        seed_service_setting_definitions(std::sync::Arc::new(store.clone()))
            .await
            .expect("seed again");
        assert_eq!(hidden(&store).await.effective_value_json, "[]");
    }

    #[tokio::test]
    async fn an_install_with_titles_but_unfinished_setup_keeps_everything_shown() {
        let (_temp, datastore, store) = bootstrap_settings_store().await;
        store_value(&store, SETUP_COMPLETE_KEY, "false").await;
        add_title(&datastore).await;

        for _ in 0..2 {
            migrate(&datastore, &store).await.expect("migration");
            assert_eq!(hidden(&store).await.value_json.as_deref(), Some("[]"));
        }
    }

    #[tokio::test]
    async fn a_saved_list_is_kept_when_only_titles_mark_the_install_as_in_use() {
        let (_temp, datastore, store) = bootstrap_settings_store().await;
        store_value(&store, HIDDEN_SUBSYSTEMS_KEY, r#"["lists"]"#).await;
        add_title(&datastore).await;

        migrate(&datastore, &store).await.expect("migration");

        let record = hidden(&store).await;
        assert_eq!(record.value_json.as_deref(), Some(r#"["lists"]"#));
        assert_eq!(record.source.as_deref(), Some("ui"));
    }

    #[test]
    fn stored_booleans_read_as_0306_reads_them() {
        for value in ["true", "\"true\"", "1", "\"YES\"", " on "] {
            assert!(is_stored_true(value), "{value}");
        }
        for value in ["false", "\"false\"", "0", "null", "", "y"] {
            assert!(!is_stored_true(value), "{value}");
        }
    }

    #[tokio::test]
    async fn a_saved_list_is_kept_however_however_often_the_migration_runs() {
        for saved in [r#"["lists"]"#, "[]"] {
            let (_temp, datastore, store) = bootstrap_settings_store().await;
            store_value(&store, SETUP_COMPLETE_KEY, "true").await;
            store_value(&store, HIDDEN_SUBSYSTEMS_KEY, saved).await;

            for _ in 0..2 {
                migrate(&datastore, &store).await.expect("migration");
                let record = hidden(&store).await;
                assert_eq!(record.value_json.as_deref(), Some(saved));
                assert_eq!(record.source.as_deref(), Some("ui"));
            }
        }
    }
}
