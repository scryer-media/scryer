//! Deleting a title ends the disc titles of its imports in the same
//! transaction, against the full sqlite migration set.

use scryer_application::TitleRepository;
use sqlx::sqlite::SqlitePoolOptions;

use crate::queries::sql_runtime::StoreDatastore;

use super::TitleStore;

const NOW: &str = "2026-01-01T00:00:00Z";

async fn seeded() -> (TitleStore, sqlx::SqlitePool) {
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
    sqlx::query(
        "INSERT INTO library_roots (id, library_id, path, normalized_path, is_default, created_at, updated_at)
         VALUES ('root', 'movie_default_library', '/srv/root', '/srv/root', 0, ?1, ?1)",
    )
    .bind(NOW)
    .execute(&pool)
    .await
    .unwrap();
    for title in ["doomed-a", "doomed-b", "kept"] {
        sqlx::query(
            "INSERT INTO titles (id, library_id, name, facet, monitored, root_folder_id, created_at, updated_at)
             VALUES (?1, 'movie_default_library', ?1, 'movie', 1, 'root', ?2, ?2)",
        )
        .bind(title)
        .bind(NOW)
        .execute(&pool)
        .await
        .unwrap();
    }
    for (import, title) in [
        ("import-a", "doomed-a"),
        ("import-b", "doomed-b"),
        ("import-kept", "kept"),
    ] {
        sqlx::query(
            "INSERT INTO imports (id, source_system, source_ref, import_type, payload_json, created_at, updated_at, status)
             VALUES (?1, 'optical', ?1, 'optical_disc', '{}', ?2, ?2, 'running')",
        )
        .bind(import)
        .bind(NOW)
        .execute(&pool)
        .await
        .unwrap();
        // import-a was read from a drive for its title; import-b's titles
        // are copied by a job of its title.
        if import != "import-b" {
            sqlx::query(
                "INSERT INTO optical_imports (id, import_id, created_by, worker_id, drive_id, state, read_phase,
                     selection_phase, expires_at, title_id, created_at, updated_at)
                 VALUES (?1, ?1, 'operator', 'worker', ?1, 'open', 'ready', 'confirmed', ?2, ?3, ?2, ?2)",
            )
            .bind(import)
            .bind(NOW)
            .bind(title)
            .execute(&pool)
            .await
            .unwrap();
        } else {
            sqlx::query(
                "INSERT INTO transcode_jobs (id, import_id, disc_title_id, title_id, profile_id, profile_revision, executor,
                     state, run, failed_runs, confirmed_segments, plan_json, ledger_json, source_path, source_size,
                     queued_at, updated_at, started_by)
                 VALUES ('job-b', ?1, '00800', ?2, 'profile', 1, 'worker', 'running', 1, 0, 0, '{}', '{}',
                     '/synthetic/copy/00800.m2ts', 1, ?3, ?3, 'manual')",
            )
            .bind(import)
            .bind(title)
            .bind(NOW)
            .execute(&pool)
            .await
            .unwrap();
        }
        for (disc_title, state) in [
            ("00800", "running"),
            ("00801", "pending"),
            ("00802", "placed"),
        ] {
            sqlx::query(
                "INSERT INTO disc_import_titles (import_id, disc_title_id, state, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?4)",
            )
            .bind(import)
            .bind(disc_title)
            .bind(state)
            .bind(NOW)
            .execute(&pool)
            .await
            .unwrap();
        }
    }
    let datastore = StoreDatastore::Sqlite {
        pool: pool.clone(),
        writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
    };
    (TitleStore::new(datastore), pool)
}

async fn states(pool: &sqlx::SqlitePool, import: &str) -> Vec<(String, String, Option<String>)> {
    sqlx::query_as(
        "SELECT disc_title_id, state, reason_code FROM disc_import_titles
          WHERE import_id = ?1 ORDER BY disc_title_id",
    )
    .bind(import)
    .fetch_all(pool)
    .await
    .unwrap()
}

fn ended() -> Vec<(String, String, Option<String>)> {
    let code = Some(
        scryer_application::optical::refusal::OpticalReason::TitleDeleted
            .code()
            .to_string(),
    );
    vec![
        ("00800".into(), "cancelled".into(), code.clone()),
        ("00801".into(), "cancelled".into(), code),
        ("00802".into(), "placed".into(), None),
    ]
}

fn untouched() -> Vec<(String, String, Option<String>)> {
    vec![
        ("00800".into(), "running".into(), None),
        ("00801".into(), "pending".into(), None),
        ("00802".into(), "placed".into(), None),
    ]
}

#[tokio::test]
async fn deleting_titles_ends_the_disc_titles_of_their_imports_only() {
    let (store, pool) = seeded().await;
    assert!(
        store
            .delete_titles_with_records(&["doomed-a".to_string(), "doomed-b".to_string()], None)
            .await
            .unwrap()
    );
    assert_eq!(states(&pool, "import-a").await, ended());
    assert_eq!(states(&pool, "import-b").await, ended());
    assert_eq!(states(&pool, "import-kept").await, untouched());
}

#[tokio::test]
async fn deleting_one_title_ends_the_disc_titles_of_its_imports_only() {
    let (store, pool) = seeded().await;
    store.delete("doomed-a").await.unwrap();
    assert_eq!(states(&pool, "import-a").await, ended());
    assert_eq!(states(&pool, "import-b").await, untouched());
    assert_eq!(states(&pool, "import-kept").await, untouched());
}

/// A list one title statement still takes binds each id twice to end disc
/// titles: past SQLite's limit that is split, not refused.
#[tokio::test]
async fn deleting_titles_past_half_the_bind_limit_ends_their_disc_titles() {
    let (store, pool) = seeded().await;
    let mut ids: Vec<String> = (0..20_000).map(|n| format!("bulk-{n:05}")).collect();
    // The other titles of the batch, written in one statement.
    sqlx::query(
        "WITH RECURSIVE n(i) AS (SELECT 0 UNION ALL SELECT i + 1 FROM n WHERE i < 19999)
         INSERT INTO titles (id, library_id, name, facet, monitored, root_folder_id, created_at, updated_at)
         SELECT printf('bulk-%05d', i), 'movie_default_library', printf('bulk-%05d', i), 'movie', 1, 'root', ?1, ?1
           FROM n",
    )
    .bind(NOW)
    .execute(&pool)
    .await
    .unwrap();
    ids.push("doomed-a".to_string());
    ids.push("doomed-b".to_string());
    assert!(store.delete_titles_with_records(&ids, None).await.unwrap());
    assert_eq!(states(&pool, "import-a").await, ended());
    assert_eq!(states(&pool, "import-b").await, ended());
    assert_eq!(states(&pool, "import-kept").await, untouched());
}
