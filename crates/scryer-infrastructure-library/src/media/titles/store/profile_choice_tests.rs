//! The added quality profiles a title starts with switched off when it is
//! created, against a real sqlite database with the full migration set.

use scryer_application::{TitleOptionsPatch, TitleRepository};
use scryer_domain::ProfileSlot;
use sqlx::sqlite::SqlitePoolOptions;

use crate::queries::sql_runtime::{SqlArg, SqlRuntime, StoreDatastore};

use super::TitleStore;

const LIBRARY: &str = "movie_default_library";

async fn store_with_added_profiles(keys: &[&ProfileSlot]) -> (TitleStore, sqlx::SqlitePool) {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");
    scryer_infrastructure_datastore::migrations::replay_source_catalog_for_fresh_install(
        &pool, None, true,
    )
    .await
    .expect("fresh migrations should apply");
    let datastore = StoreDatastore::Sqlite {
        pool: pool.clone(),
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    };
    SqlRuntime::execute_write(
        &datastore,
        "profile_choice_fixture",
        "INSERT INTO library_roots
             (id, library_id, path, normalized_path, is_default, created_at, updated_at)
         VALUES ('root-fixture', 'movie_default_library', '/srv/fixture-root',
                 '/srv/fixture-root', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        vec![],
    )
    .await
    .expect("fixture root should insert");
    for (position, key) in keys.iter().enumerate() {
        SqlRuntime::execute_write(
            &datastore,
            "profile_choice_fixture",
            "INSERT INTO library_quality_profile_slots
                 (library_id, profile_slot, quality_profile_id, position, placement,
                  created_at, updated_at)
             VALUES ({}, {}, {}, {}, 'same_folder', '2026-01-01T00:00:00Z',
                     '2026-01-01T00:00:00Z')",
            vec![
                SqlArg::Text(LIBRARY.to_string()),
                SqlArg::Text(key.as_str().to_string()),
                SqlArg::Text(format!("profile-{position}")),
                SqlArg::I64(position as i64 + 1),
            ],
        )
        .await
        .expect("fixture added profile should insert");
    }
    (TitleStore::new(datastore), pool)
}

async fn switched_off(pool: &sqlx::SqlitePool, title_id: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT profile_slot FROM title_quality_profile_slots
          WHERE title_id = ?1 AND enabled = 0 ORDER BY profile_slot",
    )
    .bind(title_id)
    .fetch_all(pool)
    .await
    .expect("title choices should read")
}

/// A title the add finds again by its TMDB id, whatever its own id.
fn titled(id: &str, tmdb_id: &str) -> scryer_domain::Title {
    let mut title = super::catalog_order_tests::fixture_title(id, id, Some(2001));
    title.root_folder_id = "root-fixture".into();
    title.external_ids = vec![scryer_domain::ExternalId {
        source: "tmdb".into(),
        kind: Some("movie".into()),
        value: tmdb_id.into(),
    }];
    title
}

#[tokio::test]
async fn a_created_title_starts_with_the_chosen_added_profiles_switched_off() {
    let uhd = ProfileSlot::parse_added("q7568640000000000").expect("generated form");
    let small = ProfileSlot::parse_added("q736d616c6c000000").expect("generated form");
    let (store, pool) = store_with_added_profiles(&[&uhd, &small]).await;

    let created = store
        .create_or_get_existing_with_options_patch(
            titled("emberfall", "9001"),
            TitleOptionsPatch {
                switched_off_profiles: Some(vec![uhd.clone()]),
                ..TitleOptionsPatch::default()
            },
        )
        .await
        .expect("the title should be created");
    assert!(!created.reused_existing);
    assert_eq!(
        switched_off(&pool, "emberfall").await,
        vec![uhd.as_str().to_string()],
        "only the chosen added profile is off; the other stays on"
    );

    let reused = store
        .create_or_get_existing_with_options_patch(
            titled("emberfall-again", "9001"),
            TitleOptionsPatch {
                switched_off_profiles: Some(vec![small.clone()]),
                ..TitleOptionsPatch::default()
            },
        )
        .await
        .expect("the add should reuse the title");
    assert!(reused.reused_existing);
    assert_eq!(
        switched_off(&pool, "emberfall").await,
        vec![uhd.as_str().to_string()],
        "a reused title keeps its own choices"
    );

    store
        .create_or_get_existing_with_options_patch(
            titled("cinderwake", "9002"),
            TitleOptionsPatch::default(),
        )
        .await
        .expect("a second title should be created");
    assert!(
        switched_off(&pool, "cinderwake").await.is_empty(),
        "no choice keeps every added profile on"
    );
}
