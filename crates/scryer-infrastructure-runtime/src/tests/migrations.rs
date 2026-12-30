use super::*;

#[cfg(test)]
mod postgres_history {
    use scryer_infrastructure_datastore as datastore;

    include!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../scryer-infrastructure-datastore/tests/support/postgres_history.rs"
    ));
}

#[tokio::test]
async fn migration_catalog_installs_download_password_storage() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("password-schema.db")
            .to_string_lossy(),
    )
    .await
    .expect("registered migrations should initialize");
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM pragma_table_info('download_submissions') WHERE name IN ('password_candidates', 'password_retry_state') ORDER BY name",
    ).fetch_all(&services.pool).await.expect("password schema should be installed");
    assert_eq!(columns, ["password_candidates", "password_retry_state"]);
}

/// Deleting a title, collection, episode or media file makes SQLite look up
/// every referencing child row. Each of those child foreign keys must have an
/// index the planner can search, or the delete scans the child table once per
/// deleted parent row.
#[tokio::test]
async fn migration_catalog_indexes_every_child_foreign_key_of_catalog_parents() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(directory.path().join("fk-index.db").to_string_lossy())
        .await
        .expect("registered migrations should initialize");
    let foreign_keys: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT m.name, fk.\"from\", fk.\"table\"
         FROM sqlite_master m, pragma_foreign_key_list(m.name) fk
         WHERE m.type = 'table'
           AND fk.\"table\" IN ('titles', 'collections', 'episodes', 'media_files')
         ORDER BY m.name, fk.\"from\"",
    )
    .fetch_all(&services.pool)
    .await
    .expect("foreign key list should be readable");
    assert!(
        foreign_keys
            .iter()
            .any(|(table, column, _)| table == "workflow_operations" && column == "title_id"),
        "the catalog should expose the workflow operation foreign keys"
    );

    let mut unindexed = Vec::new();
    for (table, column, parent) in &foreign_keys {
        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(sqlx::AssertSqlSafe(format!(
            "EXPLAIN QUERY PLAN SELECT 1 FROM \"{table}\" WHERE \"{column}\" = ?1"
        )))
        .bind("synthetic-parent-id")
        .fetch_all(&services.pool)
        .await
        .expect("query plan should be readable");
        if !plan
            .iter()
            .any(|(_, _, _, detail)| detail.starts_with("SEARCH"))
        {
            unindexed.push(format!("{table}.{column} -> {parent}"));
        }
    }
    assert!(
        unindexed.is_empty(),
        "child foreign keys without a usable index: {unindexed:?}"
    );
}

#[tokio::test]
async fn migration_validate_mode_rejects_pending_schema() {
    let db = std::env::temp_dir().join(format!(
        "scryer_validate_mode_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let result =
        SqliteServices::new_with_mode(db.to_string_lossy(), MigrationMode::ValidateOnly).await;
    assert!(
        result.is_err(),
        "validate mode should reject unapplied migrations"
    );
    let err = match result {
        Ok(_) => panic!("validate mode should reject unapplied migrations"),
        Err(err) => err,
    };

    assert!(err.to_string().contains("pending migration"));
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_validate_mode_does_not_mutate_legacy_sqlx_ledger() {
    let db = std::env::temp_dir().join(format!(
        "scryer_validate_mode_legacy_ledger_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");

    sqlx::query("ALTER TABLE _sqlx_migrations RENAME TO _sqlx_migrations_current")
        .execute(&services.pool)
        .await
        .expect("legacy ledger rename should succeed");
    sqlx::query(
        r#"
CREATE TABLE _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB NOT NULL,
    execution_time BIGINT NOT NULL
)
        "#,
    )
    .execute(&services.pool)
    .await
    .expect("legacy migration ledger should be created");
    sqlx::query(
        "INSERT INTO _sqlx_migrations
            (version, description, installed_on, success, checksum, execution_time)
         SELECT version, description, installed_on, success, checksum, execution_time
           FROM _sqlx_migrations_current
          WHERE version <= 102",
    )
    .execute(&services.pool)
    .await
    .expect("legacy migration rows should be copied");
    sqlx::query("DROP TABLE _sqlx_migrations_current")
        .execute(&services.pool)
        .await
        .expect("temporary migration ledger should be dropped");

    drop(services);

    let result =
        SqliteServices::new_with_mode(db.to_string_lossy(), MigrationMode::ValidateOnly).await;
    let err = match result {
        Ok(_) => panic!("validate mode should reject missing migration 0103"),
        Err(err) => err,
    };
    assert!(
        err.to_string()
            .contains("0103_custom_migrator_runtime_cutover"),
        "validate mode should report the pending custom migration, got {err:?}"
    );

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    let checksum_algo_columns: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
           FROM pragma_table_info('_sqlx_migrations')
          WHERE name = 'checksum_algo'",
    )
    .fetch_one(&pool)
    .await
    .expect("pragma_table_info should succeed");
    assert_eq!(checksum_algo_columns, 0);

    let applied_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations")
        .fetch_one(&pool)
        .await
        .expect("migration row count should load");
    assert_eq!(applied_rows, 102);

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_bootstrap_rejects_unknown_or_newer_schema_history() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_compat_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let _ = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    let too_new_key = "999999_too_new";
    sqlx::query(
        "UPDATE _sqlx_migrations
            SET checksum = ?
          WHERE version = ?",
    )
    .bind(Vec::<u8>::new())
    .bind(1i64)
    .execute(&pool)
    .await
    .expect("tamper first migration checksum");
    sqlx::query(
        "INSERT INTO _sqlx_migrations
        (version, description, installed_on, success, checksum, execution_time)
        VALUES (?, ?, CURRENT_TIMESTAMP, 1, ?, 0)",
    )
    .bind(999999i64)
    .bind(too_new_key)
    .bind(Vec::<u8>::new())
    .execute(&pool)
    .await
    .expect("insert new migration");

    let result = SqliteServices::new_with_mode(db.to_string_lossy(), MigrationMode::Apply).await;
    assert!(result.is_err());
    let err = match result {
        Ok(_) => panic!("bad migration history should fail compatibility check"),
        Err(err) => err,
    };

    let message = err.to_string();
    assert!(message.contains("checksum mismatch"));
    assert!(message.contains("migrations newer than supported"));
    assert!(message.contains("Please update scryer"));

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_status_listing_reads_legacy_ledger_without_mutating_schema() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_status_legacy_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    sqlx::query(
        r#"
CREATE TABLE _sqlx_migrations (
    version BIGINT PRIMARY KEY,
    description TEXT NOT NULL,
    installed_on TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    success BOOLEAN NOT NULL,
    checksum BLOB NOT NULL,
    execution_time BIGINT NOT NULL
)
        "#,
    )
    .execute(&pool)
    .await
    .expect("legacy migration ledger should be created");

    sqlx::query(
        "INSERT INTO _sqlx_migrations
            (version, description, installed_on, success, checksum, execution_time)
         VALUES (1, 'init', CURRENT_TIMESTAMP, 1, ?, 0)",
    )
    .bind(vec![1u8, 2, 3])
    .execute(&pool)
    .await
    .expect("legacy migration row should be inserted");

    let statuses = crate::migrations::list_applied_migrations(&pool)
        .await
        .expect("status listing should succeed");
    assert_eq!(statuses.len(), 1);
    assert_eq!(statuses[0].migration_checksum_algo, "inferred");

    let checksum_algo_columns: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
           FROM pragma_table_info('_sqlx_migrations')
          WHERE name = 'checksum_algo'",
    )
    .fetch_one(&pool)
    .await
    .expect("pragma_table_info should succeed");
    assert_eq!(checksum_algo_columns, 0);

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[test]
fn compile_source_bundle_rejects_unknown_rust_hook_ids() {
    let db_root = std::env::temp_dir().join(format!(
        "scryer_migration_hook_fixture_{}",
        chrono::Utc::now().timestamp_micros()
    ));
    std::fs::create_dir_all(db_root.join("migrations")).expect("fixture migrations dir");
    std::fs::write(
        db_root.join("migrations/0001_initial.sql"),
        "CREATE TABLE example (id INTEGER PRIMARY KEY);\n",
    )
    .expect("write legacy migration");
    std::fs::write(
        db_root.join("migration_manifest.toml"),
        r#"
format_version = 1

[legacy_sql]
path = "migrations"
through_version = 1

[[migration]]
version = 2
description = "bad hook"
checksum_algo = "blake3"
steps = [
  { kind = "rust", hook_id = "missing_hook", engine = "all", scope = "all" },
]
"#,
    )
    .expect("write manifest");

    let error = crate::migration_assets::compile_source_bundle(&db_root)
        .expect_err("unknown hook id should fail manifest compilation");
    assert!(error.contains("unknown migration hook id 'missing_hook'"));

    let _ = std::fs::remove_dir_all(db_root);
}

#[tokio::test]
async fn specials_convergence_migration_repoints_legacy_season_zero_references() {
    let db = std::env::temp_dir().join(format!(
        "scryer_specials_convergence_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let _ = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    sqlx::query(
        "CREATE TABLE IF NOT EXISTS title_history (
            id TEXT PRIMARY KEY,
            title_id TEXT NOT NULL,
            episode_id TEXT,
            collection_id TEXT,
            event_type TEXT NOT NULL,
            source_title TEXT,
            quality TEXT,
            download_id TEXT,
            data_json TEXT,
            occurred_at TEXT NOT NULL,
            created_at TEXT NOT NULL,
            FOREIGN KEY (title_id) REFERENCES titles(id) ON DELETE CASCADE
        )",
    )
    .execute(&pool)
    .await
    .expect("create legacy title_history compatibility table");

    for statement in [
        "CREATE TABLE IF NOT EXISTS releases (
            id TEXT PRIMARY KEY,
            collection_id TEXT
        )",
        "CREATE TABLE IF NOT EXISTS workflow_operations (
            id TEXT PRIMARY KEY,
            collection_id TEXT
        )",
        "CREATE TABLE IF NOT EXISTS download_submissions (
            id TEXT PRIMARY KEY,
            collection_id TEXT
        )",
        "ALTER TABLE collections ADD COLUMN special_movies_json TEXT NOT NULL DEFAULT '[]'",
    ] {
        sqlx::query(statement)
            .execute(&pool)
            .await
            .expect("create legacy compatibility table");
    }

    let now = chrono::Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO titles (
            id, name, name_normalized, library_id, facet, monitored, status,
            tags, external_ids, root_folder_id, created_at
         )
         VALUES (?, ?, ?, ?, ?, 1, 'active', '[]', '[]', ?, ?)",
    )
    .bind("title-series")
    .bind("Legacy Series")
    .bind("legacy series")
    .bind(scryer_domain::default_library_id_for_facet(
        &scryer_domain::MediaFacet::Series,
    ))
    .bind("series")
    .bind(scryer_domain::root_folder_id_for_path("/data/series"))
    .bind(&now)
    .execute(&pool)
    .await
    .expect("insert title");

    sqlx::query(
        "INSERT INTO collections
         (id, title_id, collection_type, collection_index, label, monitored, created_at, special_movies_json)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("legacy-specials")
    .bind("title-series")
    .bind("season")
    .bind("0")
    .bind("Season 0")
    .bind(0i64)
    .bind(&now)
    .bind("[]")
    .execute(&pool)
    .await
    .expect("insert legacy specials");

    sqlx::query(
        "INSERT INTO collections
         (id, title_id, collection_type, collection_index, label, monitored, created_at, special_movies_json)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("canonical-specials")
    .bind("title-series")
    .bind("specials")
    .bind("0")
    .bind("Specials")
    .bind(0i64)
    .bind(&now)
    .bind("[]")
    .execute(&pool)
    .await
    .expect("insert canonical specials");

    sqlx::query(
        "INSERT INTO episodes
         (id, title_id, collection_id, episode_type, episode_number, season_number, created_at)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("episode-legacy")
    .bind("title-series")
    .bind("legacy-specials")
    .bind("special")
    .bind("1")
    .bind("0")
    .bind(&now)
    .execute(&pool)
    .await
    .expect("insert legacy episode");

    sqlx::query(
        "INSERT INTO wanted_items
         (id, title_id, media_type, status, created_at, updated_at, collection_id)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("wanted-legacy")
    .bind("title-series")
    .bind("episode")
    .bind("wanted")
    .bind(&now)
    .bind(&now)
    .bind("legacy-specials")
    .execute(&pool)
    .await
    .expect("insert legacy wanted item");

    sqlx::query(
        "INSERT INTO wanted_items
         (id, title_id, media_type, status, created_at, updated_at, collection_id)
         VALUES (?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("wanted-canonical")
    .bind("title-series")
    .bind("episode")
    .bind("wanted")
    .bind(&now)
    .bind(&now)
    .bind("canonical-specials")
    .execute(&pool)
    .await
    .expect("insert canonical wanted item");

    sqlx::query(
        "INSERT INTO title_history
         (id, title_id, collection_id, event_type, occurred_at, created_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind("history-legacy")
    .bind("title-series")
    .bind("legacy-specials")
    .bind("imported")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .expect("insert legacy title history row");

    let migration_sql =
        include_str!("../../../scryer/src/db/migrations/0070_specials_collection_convergence.sql");
    for statement in migration_sql
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
    {
        sqlx::query(statement)
            .execute(&pool)
            .await
            .expect("run migration statement");
    }

    let collections: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, collection_type FROM collections WHERE title_id = ? ORDER BY id",
    )
    .bind("title-series")
    .fetch_all(&pool)
    .await
    .expect("load collections");
    assert_eq!(
        collections,
        vec![("canonical-specials".to_string(), "specials".to_string())]
    );

    let episode_collection: String =
        sqlx::query_scalar("SELECT collection_id FROM episodes WHERE id = ?")
            .bind("episode-legacy")
            .fetch_one(&pool)
            .await
            .expect("load migrated episode collection");
    assert_eq!(episode_collection, "canonical-specials");

    let wanted_ids: Vec<String> =
        sqlx::query_scalar("SELECT id FROM wanted_items WHERE collection_id = ? ORDER BY id")
            .bind("canonical-specials")
            .fetch_all(&pool)
            .await
            .expect("load wanted items");
    assert_eq!(wanted_ids, vec!["wanted-canonical".to_string()]);

    let history_collection: String =
        sqlx::query_scalar("SELECT collection_id FROM title_history WHERE id = ?")
            .bind("history-legacy")
            .fetch_one(&pool)
            .await
            .expect("load migrated title history collection");
    assert_eq!(history_collection, "canonical-specials");

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migrations_apply_then_validate_is_idempotent() {
    let db = std::env::temp_dir().join(format!(
        "scryer_validate_then_apply_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy()).await.unwrap();
    drop(services);

    let _ = SqliteServices::new_with_mode(db.to_string_lossy(), MigrationMode::ValidateOnly)
        .await
        .expect("applied DB should pass validate mode");

    let _ = std::fs::remove_file(db);
}

/// 0222-0224 land the request-rules tables and the media-request policy
/// columns. A fresh database must carry all three, and re-opening it in
/// validate mode must accept the manifest checksums the build script derived
/// from the SQL files — an edit to a shipped migration would fail here rather
/// than in production (constitution C1).
#[tokio::test]
async fn migrations_0222_through_0224_apply_then_validate() {
    let db = std::env::temp_dir().join(format!(
        "scryer_request_rules_migrations_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();

    for table in [
        "request_rule_sets",
        "request_rule_revisions",
        "request_rule_decisions",
        "lifecycle_claims",
    ] {
        let found: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = ?",
        )
        .bind(table)
        .fetch_one(&pool)
        .await
        .expect("read sqlite_master");
        assert_eq!(found, 1, "{table} should exist after 0222-0223");
    }

    for index in [
        "idx_request_rule_revisions_rule_set",
        "idx_request_rule_decisions_request",
        "idx_lifecycle_claims_live_producer",
        "idx_lifecycle_claims_title_state",
    ] {
        let found: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name = ?",
        )
        .bind(index)
        .fetch_one(&pool)
        .await
        .expect("read sqlite_master");
        assert_eq!(found, 1, "{index} should exist after 0222-0223");
    }

    let request_columns: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info('media_requests')")
            .fetch_all(&pool)
            .await
            .expect("read media_requests columns");
    for column in [
        "requested_lease_days",
        "approved_lease_days",
        "decision_id",
        "decided_by_rule_set_ids",
        "policy_tags_json",
        "metadata_snapshot_json",
    ] {
        assert!(
            request_columns.iter().any(|name| name == column),
            "media_requests should carry {column} after 0224"
        );
    }

    // 0224 deliberately leaves `resolved_by_user_id` alone: it is already
    // nullable, so a rule-driven denial can record no resolver without
    // inventing a system user.
    let resolver_notnull: i64 = sqlx::query_scalar(
        "SELECT \"notnull\" FROM pragma_table_info('media_requests') WHERE name = 'resolved_by_user_id'",
    )
    .fetch_one(&pool)
    .await
    .expect("read resolved_by_user_id nullability");
    assert_eq!(
        resolver_notnull, 0,
        "resolved_by_user_id must stay nullable for policy denials"
    );

    drop(services);

    let _ = SqliteServices::new_with_mode(db.to_string_lossy(), MigrationMode::ValidateOnly)
        .await
        .expect("applied DB should pass validate mode");

    let _ = std::fs::remove_file(db);
}

/// 0248 collapses the duplicate release decisions the append-only write path
/// left behind, keeping the newest row of each identity — the one every read
/// path (`ORDER BY created_at DESC`) would already have shown.
#[tokio::test]
async fn migration_0248_keeps_only_the_newest_decision_of_each_identity() {
    let db = std::env::temp_dir().join(format!(
        "scryer_release_decision_dedupe_migration_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();
    // The pass under test is a DELETE over one table; seeding a whole catalog
    // to satisfy the scope's foreign key would test the fixture, not the SQL.
    let mut conn = pool.acquire().await.expect("dedupe connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded rows");

    sqlx::query("INSERT INTO wanted_items (id, title_id, media_type, status, created_at, updated_at) VALUES ('wanted-dupe', 'title-dupe', 'movie', 'wanted', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')")
        .execute(&mut *conn)
        .await
        .expect("seed wanted item");
    for (id, created_at, score) in [
        ("older", "2026-01-01T00:00:00Z", 1),
        ("newest", "2026-01-01T00:10:00Z", 3),
        ("middle", "2026-01-01T00:05:00Z", 2),
    ] {
        sqlx::query(
            "INSERT INTO release_decisions
             (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
              decision_code, candidate_score, created_at)
             VALUES (?, 'wanted-dupe', 'title-dupe', 'Repeated Release', NULL, NULL,
                     'queued_better_or_equal', ?, ?)",
        )
        .bind(id)
        .bind(score)
        .bind(created_at)
        .execute(&mut *conn)
        .await
        .expect("seed duplicate decision");
    }
    // One row that differs only in verdict must survive the pass.
    sqlx::query(
        "INSERT INTO release_decisions
         (id, wanted_item_id, title_id, release_title, release_url, release_size_bytes,
          decision_code, candidate_score, created_at)
         VALUES ('other-code', 'wanted-dupe', 'title-dupe', 'Repeated Release', NULL, NULL,
                 'quality_blocked', 4, '2026-01-01T00:01:00Z')",
    )
    .execute(&mut *conn)
    .await
    .expect("seed distinct decision");

    for statement in
        include_str!("../../../scryer/src/db/migrations/0248_dedupe_release_decisions.sql")
            .split(';')
            .map(str::trim)
            .filter(|statement| !statement.is_empty())
    {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("0248 should apply");
    }

    let surviving: Vec<String> = sqlx::query_scalar("SELECT id FROM release_decisions ORDER BY id")
        .fetch_all(&mut *conn)
        .await
        .expect("read surviving decisions");
    assert_eq!(
        surviving,
        vec!["newest".to_string(), "other-code".to_string()],
        "only the newest row of each identity survives, and a different verdict is its own identity"
    );

    drop(conn);
    drop(services);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0155_allows_emby_external_accounts_and_preserves_legacy_rows() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("create SQLite migration fixture");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .expect("enable foreign keys");
    sqlx::raw_sql(
        "CREATE TABLE users (id TEXT PRIMARY KEY);
         CREATE TABLE media_server_connections (id TEXT PRIMARY KEY);
         CREATE TABLE emby_media_server_details (
             connection_id TEXT PRIMARY KEY,
             api_key_encrypted TEXT NOT NULL
         );
         CREATE TABLE user_external_accounts (
             id TEXT PRIMARY KEY,
             user_id TEXT NOT NULL,
             provider TEXT NOT NULL,
             connection_id TEXT NOT NULL,
             external_user_id TEXT,
             username TEXT NOT NULL,
             display_name TEXT,
             avatar_url TEXT,
             status TEXT NOT NULL,
             verified_at TEXT,
             created_at TEXT NOT NULL,
             updated_at TEXT NOT NULL,
             last_login_at TEXT,
             FOREIGN KEY (user_id) REFERENCES users(id) ON DELETE CASCADE,
             FOREIGN KEY (connection_id) REFERENCES media_server_connections(id),
             CHECK (provider IN ('plex', 'jellyfin')),
             CHECK (status IN ('pending_claim', 'active', 'disabled'))
         );
         CREATE UNIQUE INDEX idx_user_external_accounts_pending_username
             ON user_external_accounts (provider, connection_id, LOWER(username))
             WHERE status = 'pending_claim' AND external_user_id IS NULL;
         CREATE UNIQUE INDEX idx_user_external_accounts_provider_identity
             ON user_external_accounts (provider, connection_id, external_user_id);
         CREATE UNIQUE INDEX idx_user_external_accounts_user_provider_connection
             ON user_external_accounts (user_id, provider, connection_id);
         CREATE INDEX idx_user_external_accounts_user_status
             ON user_external_accounts (user_id, status);
         INSERT INTO users (id) VALUES ('plex-user'), ('jellyfin-user'), ('emby-user');
         INSERT INTO media_server_connections (id)
             VALUES ('plex-main'), ('jellyfin-main'), ('emby-main');
         INSERT INTO emby_media_server_details (connection_id, api_key_encrypted)
             VALUES ('emby-main', 'encrypted-key');
         INSERT INTO user_external_accounts (
             id, user_id, provider, connection_id, external_user_id, username,
             display_name, avatar_url, status, verified_at, created_at, updated_at,
             last_login_at
         ) VALUES
             ('plex-account', 'plex-user', 'plex', 'plex-main', 'plex-id', 'Plex User',
              'Plex Display', '/plex-avatar', 'active', '2026-01-01T00:00:00Z',
              '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z', '2026-01-03T00:00:00Z'),
             ('jellyfin-invite', 'jellyfin-user', 'jellyfin', 'jellyfin-main',
              'jellyfin-id', 'Jellyfin User', NULL, NULL, 'pending_claim', NULL,
              '2026-02-01T00:00:00Z', '2026-02-02T00:00:00Z', NULL);",
    )
    .execute(&pool)
    .await
    .expect("initialize pre-0155 schema");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0155_emby_first_class.sql"),
    )
    .await;

    let legacy: Vec<(String, String, String, Option<String>)> = sqlx::query_as(
        "SELECT id, provider, status, last_login_at
           FROM user_external_accounts
          ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("read preserved legacy accounts");
    assert_eq!(
        legacy,
        vec![
            (
                "jellyfin-invite".into(),
                "jellyfin".into(),
                "pending_claim".into(),
                None,
            ),
            (
                "plex-account".into(),
                "plex".into(),
                "active".into(),
                Some("2026-01-03T00:00:00Z".into()),
            ),
        ]
    );

    sqlx::query(
        "INSERT INTO user_external_accounts (
             id, user_id, provider, connection_id, external_user_id, username,
             status, created_at, updated_at
         ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind("emby-invite")
    .bind("emby-user")
    .bind("emby")
    .bind("emby-main")
    .bind("emby-local-user-id")
    .bind("Emby User")
    .bind("pending_claim")
    .bind("2026-03-01T00:00:00Z")
    .bind("2026-03-01T00:00:00Z")
    .execute(&pool)
    .await
    .expect("0155 must allow Emby invite rows");
    let emby_provider: String =
        sqlx::query_scalar("SELECT provider FROM user_external_accounts WHERE id = 'emby-invite'")
            .fetch_one(&pool)
            .await
            .expect("round-trip Emby invite provider");
    assert_eq!(emby_provider, "emby");

    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master
          WHERE type = 'index' AND name LIKE 'idx_user_external_accounts_%'
          ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .expect("list restored external account indexes");
    assert_eq!(
        indexes.len(),
        4,
        "all external account indexes must survive"
    );

    let invalid_provider = sqlx::query(
        "INSERT INTO user_external_accounts (
             id, user_id, provider, connection_id, username, status, created_at, updated_at
         ) VALUES ('invalid', 'emby-user', 'unknown', 'emby-main', 'Invalid',
                   'pending_claim', '2026-03-01T00:00:00Z', '2026-03-01T00:00:00Z')",
    )
    .execute(&pool)
    .await;
    assert!(
        invalid_provider.is_err(),
        "unknown providers remain rejected"
    );
}

#[tokio::test]
async fn migration_0140_rollup_creates_scheduler_tables_and_rss_gap_columns() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0140_scheduler_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");

    for table in [
        "upstream_scheduler_states",
        "upstream_destination_cooldowns",
        "upstream_scheduler_rss_cadence",
    ] {
        let exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
               FROM sqlite_master
              WHERE type = 'table'
                AND name = ?",
        )
        .bind(table)
        .fetch_one(&services.pool)
        .await
        .expect("sqlite_master query should succeed");
        assert_eq!(exists, 1, "{table} should exist after migrations apply");
    }

    let rss_columns: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info('upstream_scheduler_rss_cadence')")
            .fetch_all(&services.pool)
            .await
            .expect("rss cadence columns should load");
    for column in [
        "host_key",
        "account_quota_key",
        "destination_key",
        "rss_request_key",
        "target_interval_seconds",
        "latest_safe_poll_at",
        "last_seen_release_identity",
        "last_seen_release_published_at",
        "last_feed_gap_start_at",
        "last_feed_gap_end_at",
    ] {
        assert!(
            rss_columns.iter().any(|name| name == column),
            "upstream_scheduler_rss_cadence should include {column}; columns were {rss_columns:?}"
        );
    }

    let destination_columns: Vec<String> =
        sqlx::query_scalar("SELECT name FROM pragma_table_info('upstream_destination_cooldowns')")
            .fetch_all(&services.pool)
            .await
            .expect("destination cooldown columns should load");
    for column in [
        "destination_key",
        "cooldown_until",
        "retry_after_seconds",
        "source",
        "observed_at",
    ] {
        assert!(
            destination_columns.iter().any(|name| name == column),
            "upstream_destination_cooldowns should include {column}; columns were {destination_columns:?}"
        );
    }

    drop(services);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0140_uses_owner_scoped_metadata_storage_only() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0140_owner_metadata_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");

    for table in [
        "title_metadata_tags",
        "title_metadata_tag_sources",
        "title_metadata_tag_source_keys",
        "title_metadata_rating_summaries",
        "title_metadata_rating_sources",
        "title_metadata_external_ratings",
        "discovery_title_metadata_tags",
        "discovery_title_metadata_tag_sources",
        "discovery_title_metadata_tag_source_keys",
        "discovery_title_metadata_rating_summaries",
        "discovery_title_metadata_rating_sources",
        "discovery_title_metadata_external_ratings",
    ] {
        let exists: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
               FROM sqlite_master
              WHERE type = 'table'
                AND name = ?",
        )
        .bind(table)
        .fetch_one(&services.pool)
        .await
        .expect("owner metadata table lookup should succeed");
        assert_eq!(exists, 1, "{table} should exist after migrations apply");
    }

    drop(services);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0147_retires_w500_variants_and_0148_adds_extensible_proxy_tables() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0147_w500_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-0147 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(146), true)
        .await
        .expect("migrations through 0146 should apply");

    let now = chrono::Utc::now().to_rfc3339();
    let library_id = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
    let root_folder_id: String = sqlx::query_scalar(
        "SELECT id FROM library_roots
          WHERE library_id = ?1
          ORDER BY is_default DESC, path
          LIMIT 1",
    )
    .bind(&library_id)
    .fetch_one(&pool)
    .await
    .expect("default movie root should exist");
    for (id, poster_url, local_path) in [
        (
            "title-w500-only",
            "https://image.tmdb.org/t/p/w500/only.jpg",
            "/images/titles/title-w500-only/poster/w500?v=legacy",
        ),
        (
            "title-shared",
            "https://image.tmdb.org/t/p/w500/shared.jpg",
            "/images/titles/title-shared/poster/w500?v=legacy",
        ),
        (
            "title-supported",
            "https://image.tmdb.org/t/p/w300/supported.jpg",
            "/images/titles/title-supported/poster/w250?v=legacy",
        ),
        (
            "title-unrelated-w5000",
            "https://image.tmdb.org/t/p/w500/unrelated.jpg",
            "/images/titles/title-unrelated-w5000/poster/w5000?v=legacy",
        ),
    ] {
        sqlx::query(
            "INSERT INTO titles (
                id, name, name_normalized, library_id, root_folder_id, facet,
                created_at, poster_url, poster_local_path
             ) VALUES (?1, ?1, ?1, ?2, ?3, 'movie', ?4, ?5, ?6)",
        )
        .bind(id)
        .bind(&library_id)
        .bind(&root_folder_id)
        .bind(&now)
        .bind(poster_url)
        .bind(local_path)
        .execute(&pool)
        .await
        .expect("title fixture should insert");
        sqlx::query(
            "INSERT INTO title_images (
                id, title_id, provider, kind, source_url, source_format,
                source_width, source_height, created_at, updated_at
             ) VALUES (?1, ?2, 'tmdb', 'poster', ?3, 'jpeg', 500, 750, ?4, ?4)",
        )
        .bind(format!("image-{id}"))
        .bind(id)
        .bind(poster_url)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("title image fixture should insert");
    }

    let w500_only_digest = format!("blake3:{}", "a".repeat(64));
    let supported_digest = format!("blake3:{}", "b".repeat(64));
    let shared_digest = format!("blake3:{}", "c".repeat(64));
    for (digest, bytes) in [
        (&w500_only_digest, vec![1_u8]),
        (&supported_digest, vec![2_u8]),
        (&shared_digest, vec![3_u8]),
    ] {
        sqlx::query(
            "INSERT INTO title_image_blobs (
                digest, format, width, height, bytes, created_at, updated_at
             ) VALUES (?1, 'avif', 250, 375, ?2, ?3, ?3)",
        )
        .bind(digest)
        .bind(bytes)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("title image blob fixture should insert");
    }
    for (id, image_id, variant, digest) in [
        (
            "variant-w500-only",
            "image-title-w500-only",
            "w500",
            &w500_only_digest,
        ),
        (
            "variant-shared-w500",
            "image-title-shared",
            "w500",
            &shared_digest,
        ),
        (
            "variant-shared-w250",
            "image-title-shared",
            "w250",
            &shared_digest,
        ),
        (
            "variant-supported-w250",
            "image-title-supported",
            "w250",
            &supported_digest,
        ),
    ] {
        sqlx::query(
            "INSERT INTO title_image_variants (
                id, title_image_id, variant_key, blob_digest, created_at, updated_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?5)",
        )
        .bind(id)
        .bind(image_id)
        .bind(variant)
        .bind(digest)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("title image variant fixture should insert");
    }
    pool.close().await;

    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("0147 and 0148 should apply");
    let w500_count: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM title_image_variants WHERE variant_key = 'w500'")
            .fetch_one(&services.pool)
            .await
            .expect("retired variant count should load");
    assert_eq!(w500_count, 0);

    let remaining_digests: Vec<String> =
        sqlx::query_scalar("SELECT digest FROM title_image_blobs ORDER BY digest")
            .fetch_all(&services.pool)
            .await
            .expect("remaining blob digests should load");
    assert_eq!(remaining_digests, vec![supported_digest, shared_digest]);

    let local_paths: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, poster_local_path
           FROM titles
          WHERE id IN ('title-shared', 'title-unrelated-w5000', 'title-w500-only')
          ORDER BY id",
    )
    .fetch_all(&services.pool)
    .await
    .expect("migrated local paths should load");
    assert_eq!(
        local_paths,
        vec![
            (
                "title-shared".to_string(),
                Some("/images/titles/title-shared/poster/w250?v=cccccccccccccccc".to_string()),
            ),
            (
                "title-unrelated-w5000".to_string(),
                Some("/images/titles/title-unrelated-w5000/poster/w5000?v=legacy".to_string()),
            ),
            ("title-w500-only".to_string(), None),
        ]
    );
    let retained_source_url: String =
        sqlx::query_scalar("SELECT poster_url FROM titles WHERE id = 'title-w500-only'")
            .fetch_one(&services.pool)
            .await
            .expect("source URL should load");
    assert_eq!(
        retained_source_url,
        "https://image.tmdb.org/t/p/w500/only.jpg"
    );

    sqlx::query(
        "INSERT INTO image_proxy_sources (
            token, upstream_url, owner_type, owner_id, image_kind, fallback_class, last_seen_at
         ) VALUES ('person-token', NULL, 'person', 'person-1', 'person', 'portrait', ?1)",
    )
    .bind(&now)
    .execute(&services.pool)
    .await
    .expect("future image kind should fit generic source table");
    sqlx::query(
        "INSERT INTO image_proxy_cache_entries (
            token, variant, content_type, byte_size, fetched_at, last_accessed_at
         ) VALUES ('person-token', 'profile', 'image/jpeg', 12, ?1, ?1)",
    )
    .bind(&now)
    .execute(&services.pool)
    .await
    .expect("future variant should fit generic cache table");

    drop(services);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0154_backfills_only_unique_indexer_names_and_enforces_delete_safety_net() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .expect("foreign keys should enable");
    sqlx::raw_sql(
        "CREATE TABLE download_clients (id TEXT PRIMARY KEY);
         CREATE TABLE indexers (id TEXT PRIMARY KEY, name TEXT NOT NULL, updated_at TEXT NOT NULL);
         CREATE TABLE pending_releases (id TEXT PRIMARY KEY, indexer_source TEXT);
         INSERT INTO download_clients (id) VALUES ('client-1');
         INSERT INTO indexers (id, name, updated_at) VALUES
             ('unique-id', 'Unique', '2026-01-01T00:00:00Z'),
             ('dup-a', 'Duplicate', '2026-01-01T00:00:00Z'),
             ('dup-b', 'Duplicate', '2026-01-01T00:00:00Z');
         INSERT INTO pending_releases (id, indexer_source) VALUES
             ('pending-unique', 'Unique'),
             ('pending-duplicate', 'Duplicate'),
             ('pending-missing', 'Missing');",
    )
    .execute(&pool)
    .await
    .expect("legacy fixture should initialize");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0154_indexer_download_client_mapping.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0154 should apply");

    let backfilled: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, indexer_id FROM pending_releases ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("pending provenance should load");
    assert_eq!(
        backfilled,
        vec![
            ("pending-duplicate".to_string(), None),
            ("pending-missing".to_string(), None),
            ("pending-unique".to_string(), Some("unique-id".to_string())),
        ]
    );

    let default_mapping: Option<String> =
        sqlx::query_scalar("SELECT download_client_id FROM indexers WHERE id = 'unique-id'")
            .fetch_one(&pool)
            .await
            .expect("new mapping column should load");
    assert_eq!(default_mapping, None);
    sqlx::query("UPDATE indexers SET download_client_id = 'client-1' WHERE id = 'unique-id'")
        .execute(&pool)
        .await
        .expect("mapping should set");
    sqlx::query("DELETE FROM download_clients WHERE id = 'client-1'")
        .execute(&pool)
        .await
        .expect("client deletion should use database safety net");
    let cleared_mapping: Option<String> =
        sqlx::query_scalar("SELECT download_client_id FROM indexers WHERE id = 'unique-id'")
            .fetch_one(&pool)
            .await
            .expect("cleared mapping should load");
    assert_eq!(cleared_mapping, None);
}

#[tokio::test]
async fn migration_0180_postgres_rekeys_constraints_and_compares_fresh_indexes() -> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0180_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    let fresh_schema = format!("{schema}_fresh");
    for schema_name in [&schema, &fresh_schema] {
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema_name}")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to create postgres schema: {error}"))
            })?;
    }

    let schema_url = |schema_name: &str| -> AppResult<url::Url> {
        let mut url = url::Url::parse(&raw_url)
            .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
        url.query_pairs_mut()
            .append_pair("options", &format!("-csearch_path={schema_name}"));
        Ok(url)
    };
    let upgraded_url = schema_url(&schema)?;
    let fresh_url = schema_url(&fresh_schema)?;
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(upgraded_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;
    let fresh_pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(fresh_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open fresh postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 179).await?;
        let now = "2026-08-24T12:00:00Z";
        let first_id = "00000000-0000-4000-8000-000000000001";
        sqlx::query(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ($1, 'scryer_submission', ($2::text)::timestamptz)",
        )
        .bind(first_id)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id, submitted_at
             ) VALUES ($1, 'pg-title-0180', 'series', 'pg-client-0180', 'qbittorrent',
                       'reused-native', ($2::text)::timestamptz)",
        )
        .bind(first_id)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_submission_episode_links (
                download_client_id, download_client_type, download_client_item_id, episode_id
             ) VALUES ('pg-client-0180', 'qbittorrent', 'reused-native', 'pg-episode-0180')",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_client_bindings (
                download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at
             ) VALUES ($1, 'pg-client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ($2::text)::timestamptz)",
        )
        .bind(first_id)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, client_id, client_type,
                download_client_item_id, tracked_state, created_at, updated_at
             ) VALUES ('pg-state-0180', 'download:pg-0180', $1, 'legacy-pg-0180',
                       'pg-client-0180', 'qbittorrent', 'reused-native', 'queued', ($2::text)::timestamptz, ($2::text)::timestamptz)",
        )
        .bind(first_id)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO imports (
                id, source_system, source_ref, import_type, payload_json, created_at, updated_at,
                canonical_download_id
             ) VALUES ('pg-import-0180', 'qbittorrent', 'reused-native', 'series_download',
                       '{}', ($1::text)::timestamptz, ($1::text)::timestamptz, $2)",
        )
        .bind(now)
        .bind(first_id)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_import_artifacts (
                id, source_system, source_ref, normalized_file_name, media_kind, result, created_at,
                canonical_download_id
             ) VALUES ('pg-artifact-0180', 'qbittorrent', 'reused-native', 'episode.mkv',
                       'episode', 'imported', ($1::text)::timestamptz, $2)",
        )
        .bind(now)
        .bind(first_id)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_queue_commands (
                id, action, client_type, download_client_item_id, status, created_at, updated_at,
                canonical_download_id
             ) VALUES ('pg-queue-0180', 'remove', 'qbittorrent', 'reused-native', 'queued',
                       ($1::text)::timestamptz, ($1::text)::timestamptz, $2)",
        )
        .bind(now)
        .bind(first_id)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

        let services = crate::PostgresServices::new_with_mode(
            upgraded_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        assert_eq!(
            sqlx::query_scalar::<_, String>(
                "SELECT download_id FROM download_submission_episode_links
                  WHERE episode_id = 'pg-episode-0180'",
            )
            .fetch_one(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?,
            first_id
        );
        let first_fk: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
              FROM pg_constraint con
              JOIN pg_class relation ON relation.oid = con.conrelid
              JOIN pg_namespace ns ON ns.oid = relation.relnamespace
              WHERE con.conname = 'download_submissions_id_fkey'
                AND ns.nspname = $1",
        )
        .bind(&schema)
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(first_fk, 1);
        let index_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pg_indexes
              WHERE schemaname = $1
                AND indexname = 'idx_download_client_bindings_active_locator_unique'",
        )
        .bind(&schema)
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(index_count, 1);

        let second_id = "00000000-0000-4000-8000-000000000002";
        let third_id = "00000000-0000-4000-8000-000000000003";
        sqlx::query(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ($1, 'scryer_submission', ($3::text)::timestamptz), ($2, 'scryer_submission', ($3::text)::timestamptz)",
        )
        .bind(second_id)
        .bind(third_id)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let active_collision = sqlx::query(
            "INSERT INTO download_client_bindings (
                download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at
             ) VALUES ($1, 'pg-client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ($2::text)::timestamptz)",
        )
        .bind(second_id)
        .bind(now)
        .execute(&pool)
        .await;
        assert!(active_collision.is_err(), "partial active-binding index must reject a collision");
        sqlx::query("UPDATE download_client_bindings SET ended_at = ($1::text)::timestamptz WHERE download_id = $2")
            .bind(now)
            .bind(first_id)
            .execute(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_client_bindings (
                download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at
             ) VALUES ($1, 'pg-client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ($2::text)::timestamptz)",
        )
        .bind(second_id)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id, submitted_at
             ) VALUES ($1, 'pg-title-0180-readd', 'series', 'pg-client-0180', 'qbittorrent',
                       'reused-native', '2026-08-24T12:00:01Z')",
        )
        .bind(second_id)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let second_active_collision = sqlx::query(
            "INSERT INTO download_client_bindings (
                download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at
             ) VALUES ($1, 'pg-client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ($2::text)::timestamptz)",
        )
        .bind(third_id)
        .bind(now)
        .execute(&pool)
        .await;
        assert!(second_active_collision.is_err(), "only one active binding may remain");
        let null_canonical = sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, tracked_state, created_at, updated_at
             ) VALUES ('pg-state-null', 'download:pg-null', NULL, 'legacy-pg-null', 'queued',
                       ($1::text)::timestamptz, ($1::text)::timestamptz)",
        )
        .bind(now)
        .execute(&pool)
        .await;
        assert!(null_canonical.is_err(), "canonical download id must be non-null");
        let invalid_import = sqlx::query(
            "INSERT INTO imports (
                id, source_system, source_ref, import_type, payload_json, created_at, updated_at,
                canonical_download_id
             ) VALUES ('pg-import-invalid', 'qbittorrent', 'missing-native', 'series_download',
                       '{}', ($1::text)::timestamptz, ($1::text)::timestamptz, 'missing-download')",
        )
        .bind(now)
        .execute(&pool)
        .await;
        assert!(invalid_import.is_err(), "dependent canonical foreign key must reject unknown IDs");

        let services = crate::PostgresServices::new_with_mode(
            upgraded_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);
        let ledger_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 179 AND success = TRUE",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(ledger_count, 1);

        crate::postgres::replay_source_catalog_for_fresh_install(&fresh_pool, None).await?;
        let table_query = "SELECT table_name, column_name, data_type, is_nullable
                           FROM information_schema.columns
                           WHERE table_schema = $1
                             AND table_name IN (
                                 'downloads', 'download_client_bindings', 'download_submissions',
                                 'download_submission_episode_links', 'download_identity_states',
                                 'imports', 'download_import_artifacts', 'download_queue_commands'
                             )
                           ORDER BY table_name, ordinal_position";
        let upgraded_tables: Vec<(String, String, String, String)> = sqlx::query_as(table_query)
            .bind(&schema)
            .fetch_all(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let fresh_tables: Vec<(String, String, String, String)> = sqlx::query_as(table_query)
            .bind(&fresh_schema)
            .fetch_all(&fresh_pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(fresh_tables, upgraded_tables);

        let index_query = "SELECT tablename, indexname, indexdef
                           FROM pg_indexes
                           WHERE schemaname = $1
                             AND tablename IN (
                                 'downloads', 'download_client_bindings', 'download_submissions',
                                 'download_submission_episode_links', 'download_identity_states',
                                 'imports', 'download_import_artifacts', 'download_queue_commands'
                             )
                           ORDER BY tablename, indexname";
        let upgraded_indexes: Vec<(String, String, String)> =
            sqlx::query_as::<_, (String, String, String)>(index_query)
                .bind(&schema)
                .fetch_all(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?
            .into_iter()
            .map(|(table, name, definition)| (table, name, definition.replace(&schema, "<schema>")))
            .collect();
        let fresh_indexes: Vec<(String, String, String)> =
            sqlx::query_as::<_, (String, String, String)>(index_query)
                .bind(&fresh_schema)
                .fetch_all(&fresh_pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?
            .into_iter()
            .map(|(table, name, definition)| {
                (table, name, definition.replace(&fresh_schema, "<schema>"))
            })
            .collect();
        assert_eq!(fresh_indexes, upgraded_indexes);
        Ok(())
    }
    .await;

    drop(fresh_pool);
    drop(pool);
    let fresh_cleanup = sqlx::query(sqlx::AssertSqlSafe(format!(
        "DROP SCHEMA {fresh_schema} CASCADE"
    )))
    .execute(&admin_pool)
    .await;
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    fresh_cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop fresh postgres schema: {error}"))
    })?;
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

#[tokio::test]
async fn migration_0140_upgrades_v0_16_8_title_metadata_and_media_in_place() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0140_v0_16_8_upgrade_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("0.16.8 database should open");

    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(139), true)
        .await
        .expect("migrations through the 0.16.8 head should apply");

    let library_id = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
    let (root_folder_id, root_path): (String, String) = sqlx::query_as(
        "SELECT id, path FROM library_roots WHERE library_id = ? ORDER BY is_default DESC, path LIMIT 1",
    )
    .bind(&library_id)
    .fetch_one(&pool)
    .await
    .expect("0.16.8 default movie root should exist");
    let media_path = format!(
        "{}/Sasaki and Miyano Graduation/movie.mkv",
        root_path.trim_end_matches('/')
    );
    let now = chrono::Utc::now().to_rfc3339();

    sqlx::query(
        "INSERT INTO titles (
            id, name, name_normalized, library_id, facet, monitored, status,
            tags, external_ids, root_folder_id, genres, year, overview, created_at
         ) VALUES (?, ?, ?, ?, 'movie', 1, 'active', '[]', ?, ?, ?, ?, ?, ?)",
    )
    .bind("title-v0-16-8")
    .bind("Sasaki and Miyano: Graduation")
    .bind("sasaki and miyano graduation")
    .bind(&library_id)
    .bind(r#"[{"source":"tmdb","value":"998731"}]"#)
    .bind(&root_folder_id)
    .bind(r#"["Drama","Slice of Life"]"#)
    .bind(2023i32)
    .bind("A preserved 0.16.8 overview")
    .bind(&now)
    .execute(&pool)
    .await
    .expect("0.16.8 title should insert");

    for (id, name, normalized) in [
        (
            "title-v0-16-8-image-copy",
            "Sasaki and Miyano Image Copy",
            "sasaki and miyano image copy",
        ),
        (
            "title-v0-16-8-corrupt-image",
            "Sasaki and Miyano Corrupt Image",
            "sasaki and miyano corrupt image",
        ),
    ] {
        sqlx::query(
            "INSERT INTO titles (
                id, name, name_normalized, library_id, facet, monitored, status,
                tags, external_ids, root_folder_id, genres, year, overview, created_at
             ) VALUES (?, ?, ?, ?, 'movie', 1, 'active', '[]', '[]', ?, '[]', 2023, '', ?)",
        )
        .bind(id)
        .bind(name)
        .bind(normalized)
        .bind(&library_id)
        .bind(&root_folder_id)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("0.16.8 image fixture title should insert");
    }

    sqlx::query(
        "INSERT INTO media_files (
            id, title_id, file_path, size_bytes, scan_status, created_at
         ) VALUES (?, ?, ?, ?, 'complete', ?)",
    )
    .bind("file-v0-16-8")
    .bind("title-v0-16-8")
    .bind(&media_path)
    .bind(1234i64)
    .bind(&now)
    .execute(&pool)
    .await
    .expect("0.16.8 media file should insert");

    let legacy_image_bytes = vec![4_u8, 5, 6];
    let legacy_image_digest = format!("blake3:{}", blake3::hash(&legacy_image_bytes).to_hex());
    for (title_id, image_id) in [
        ("title-v0-16-8", "image-v0-16-8-a"),
        ("title-v0-16-8-image-copy", "image-v0-16-8-b"),
        ("title-v0-16-8-corrupt-image", "image-v0-16-8-corrupt"),
    ] {
        sqlx::query(
            "INSERT INTO title_images (
                id, title_id, provider, provider_image_id, kind, source_url,
                source_etag, source_last_modified, source_format, source_width,
                source_height, created_at, updated_at
             ) VALUES (?, ?, 'tvdb', NULL, 'poster', ?, NULL, NULL, 'jpeg', 1000, 1500, ?, ?)",
        )
        .bind(image_id)
        .bind(title_id)
        .bind(format!("https://artworks.thetvdb.com/{image_id}.jpg"))
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("0.16.8 title image should insert");
        sqlx::query("UPDATE titles SET poster_local_path = ? WHERE id = ?")
            .bind(format!("/images/titles/{title_id}/poster/w250?v=legacy"))
            .bind(title_id)
            .execute(&pool)
            .await
            .expect("0.16.8 local image path should update");
    }
    for (variant_id, image_id, bytes) in [
        (
            "variant-v0-16-8-a",
            "image-v0-16-8-a",
            legacy_image_bytes.clone(),
        ),
        (
            "variant-v0-16-8-b",
            "image-v0-16-8-b",
            legacy_image_bytes.clone(),
        ),
        (
            "variant-v0-16-8-corrupt",
            "image-v0-16-8-corrupt",
            vec![9_u8, 9, 9],
        ),
    ] {
        sqlx::query(
            "INSERT INTO title_image_variants (
                id, title_image_id, variant_key, path, format, width, height,
                bytes, digest, created_at, updated_at
             ) VALUES (?, ?, 'w250', ?, 'avif', 250, 375, ?, ?, ?, ?)",
        )
        .bind(variant_id)
        .bind(image_id)
        .bind(format!("/legacy-cache/{variant_id}.avif"))
        .bind(bytes)
        .bind(&legacy_image_digest)
        .bind(&now)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("0.16.8 title image variant should insert");
    }

    pool.close().await;

    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("0.16.8 database should upgrade to 0.17");
    let title: (String, String, String, i32, String) = sqlx::query_as(
        "SELECT library_id, genres, external_ids, year, overview
           FROM titles
          WHERE id = 'title-v0-16-8'",
    )
    .fetch_one(&services.pool)
    .await
    .expect("upgraded title should remain");
    assert_eq!(title.0, library_id);
    assert_eq!(title.1, r#"["Drama","Slice of Life"]"#);
    // 0244 stamps the entity kind onto stored ids: this title is a movie, so
    // its TMDB id names a movie.
    assert_eq!(
        title.2,
        r#"[{"source":"tmdb","kind":"movie","value":"998731"}]"#
    );
    assert_eq!(title.3, 2023);
    assert_eq!(title.4, "A preserved 0.16.8 overview");

    let metadata_tags: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT tag_key, category, name
           FROM title_metadata_tags
          WHERE title_id = 'title-v0-16-8'
          ORDER BY sort_index",
    )
    .fetch_all(&services.pool)
    .await
    .expect("legacy genres should seed title-owned metadata tags");
    assert_eq!(
        metadata_tags,
        vec![
            (
                "metadata:genre:drama".to_string(),
                "genre".to_string(),
                "Drama".to_string(),
            ),
            (
                "metadata:genre:slice_of_life".to_string(),
                "genre".to_string(),
                "Slice of Life".to_string(),
            ),
        ]
    );

    let media: (String, String) =
        sqlx::query_as("SELECT title_id, file_path FROM media_files WHERE id = 'file-v0-16-8'")
            .fetch_one(&services.pool)
            .await
            .expect("upgraded media file should remain attached to its title");
    assert_eq!(media.0, "title-v0-16-8");
    assert_eq!(media.1, media_path);

    let image_blob_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM title_image_blobs")
        .fetch_one(&services.pool)
        .await
        .expect("migrated image blob count should load");
    let migrated_image_variants: Vec<(String, String)> = sqlx::query_as(
        "SELECT ti.title_id, tiv.blob_digest
           FROM title_image_variants tiv
           JOIN title_images ti ON ti.id = tiv.title_image_id
          ORDER BY ti.title_id",
    )
    .fetch_all(&services.pool)
    .await
    .expect("migrated image variants should load");
    assert_eq!(image_blob_count, 1);
    assert_eq!(
        migrated_image_variants,
        vec![
            ("title-v0-16-8".to_string(), legacy_image_digest.clone(),),
            ("title-v0-16-8-image-copy".to_string(), legacy_image_digest,),
        ]
    );
    let image_paths: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, poster_local_path
           FROM titles
          WHERE id IN (
              'title-v0-16-8',
              'title-v0-16-8-image-copy',
              'title-v0-16-8-corrupt-image'
          )
          ORDER BY id",
    )
    .fetch_all(&services.pool)
    .await
    .expect("upgraded image paths should load");
    assert_eq!(
        image_paths,
        vec![
            (
                "title-v0-16-8".to_string(),
                Some("/images/titles/title-v0-16-8/poster/w250?v=legacy".to_string(),),
            ),
            ("title-v0-16-8-corrupt-image".to_string(), None),
            (
                "title-v0-16-8-image-copy".to_string(),
                Some("/images/titles/title-v0-16-8-image-copy/poster/w250?v=legacy".to_string(),),
            ),
        ]
    );

    drop(services);
    let _ = std::fs::remove_file(db);
}

#[test]
fn migration_0140_sqlite_and_postgres_rollup_sources_include_scheduler_columns() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("crate should live under repo/crates");
    let sqlite = std::fs::read_to_string(
        repo_root.join("crates/scryer/src/db/migrations/0140_0_17_release_rollup.sql"),
    )
    .expect("sqlite 0140 rollup migration should load");
    let postgres = std::fs::read_to_string(
        repo_root.join("crates/scryer/src/db/postgres/migrations/0140_0_17_release_rollup.sql"),
    )
    .expect("postgres 0140 rollup migration should load");

    for sql in [&sqlite, &postgres] {
        for required in [
            "CREATE TABLE IF NOT EXISTS upstream_scheduler_states",
            "CREATE TABLE IF NOT EXISTS upstream_destination_cooldowns",
            "CREATE TABLE IF NOT EXISTS upstream_scheduler_rss_cadence",
            "CREATE TABLE IF NOT EXISTS user_ui_settings",
            "CREATE TABLE IF NOT EXISTS user_ui_table_columns",
            "CREATE TABLE IF NOT EXISTS title_metadata_tags",
            "CREATE TABLE IF NOT EXISTS title_metadata_tag_sources",
            "CREATE TABLE IF NOT EXISTS title_metadata_tag_source_keys",
            "CREATE TABLE IF NOT EXISTS title_metadata_rating_summaries",
            "CREATE TABLE IF NOT EXISTS title_metadata_rating_sources",
            "CREATE TABLE IF NOT EXISTS title_metadata_external_ratings",
            "CREATE TABLE IF NOT EXISTS discovery_title_metadata_tags",
            "CREATE TABLE IF NOT EXISTS discovery_title_metadata_tag_sources",
            "CREATE TABLE IF NOT EXISTS discovery_title_metadata_tag_source_keys",
            "CREATE TABLE IF NOT EXISTS discovery_title_metadata_rating_summaries",
            "CREATE TABLE IF NOT EXISTS discovery_title_metadata_rating_sources",
            "CREATE TABLE IF NOT EXISTS discovery_title_metadata_external_ratings",
            "quota_observed_at",
            "quota_probe_after",
            "quota_reset_at",
            "retry_after_seconds",
            "rss_request_key",
            "host_key",
            "last_seen_release_identity",
            "last_seen_release_published_at",
            "last_feed_gap_start_at",
            "last_feed_gap_end_at",
        ] {
            assert!(
                sql.contains(required),
                "0140 rollup migration source should include {required}"
            );
        }
    }
}

#[tokio::test]
async fn migration_0079_faceted_projection_allows_cross_facet_duplicates_and_seeds_only_tvdb_titles()
 {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0079_facets_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    create_pre_0079_title_projection_schema(&pool).await;

    sqlx::query(
        "INSERT INTO titles (id, name, facet, external_ids, metadata_fetched_at)
         VALUES (?, ?, ?, ?, NULL), (?, ?, ?, ?, NULL), (?, ?, ?, ?, NULL)",
    )
    .bind("series-1")
    .bind("Series")
    .bind("series")
    .bind(r#"[{"source":"tvdb","value":"123"}]"#)
    .bind("movie-1")
    .bind("Movie")
    .bind("movie")
    .bind(r#"[{"source":"tvdb","value":"123"}]"#)
    .bind("movie-imdb")
    .bind("IMDb Only")
    .bind("movie")
    .bind(r#"[{"source":"imdb","value":"tt1234567"}]"#)
    .execute(&pool)
    .await
    .expect("insert legacy titles");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0079_title_external_id_projection_and_metadata_hydration_retry.sql"),
    )
    .await;

    let faceted_rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT title_id, facet, external_id
         FROM title_external_ids
         WHERE source = 'tvdb'
         ORDER BY facet, title_id",
    )
    .fetch_all(&pool)
    .await
    .expect("load projected faceted tvdb ids");
    assert_eq!(
        faceted_rows,
        vec![
            (
                "movie-1".to_string(),
                "movie".to_string(),
                "123".to_string()
            ),
            (
                "series-1".to_string(),
                "series".to_string(),
                "123".to_string()
            ),
        ]
    );

    let due_now: Vec<(String, Option<String>)> = sqlx::query_as(
        "SELECT id, metadata_hydration_next_attempt_at
         FROM titles
         ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("load hydration due markers");
    assert!(
        due_now
            .iter()
            .find(|(id, _)| id == "movie-imdb")
            .expect("imdb title marker")
            .1
            .is_none()
    );
    assert!(
        due_now
            .iter()
            .find(|(id, _)| id == "movie-1")
            .expect("movie tvdb marker")
            .1
            .is_some()
    );
    assert!(
        due_now
            .iter()
            .find(|(id, _)| id == "series-1")
            .expect("series tvdb marker")
            .1
            .is_some()
    );

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0079_rejects_same_facet_duplicate_before_delete() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0079_duplicate_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    create_pre_0079_title_projection_schema(&pool).await;

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO title_external_ids
         (id, title_id, source, external_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind("legacy-row")
    .bind("legacy-title")
    .bind("tvdb")
    .bind("legacy")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .expect("insert legacy projection row");

    sqlx::query(
        "INSERT INTO titles (id, name, facet, external_ids, metadata_fetched_at)
         VALUES (?, ?, ?, ?, NULL), (?, ?, ?, ?, NULL)",
    )
    .bind("series-a")
    .bind("Series A")
    .bind("series")
    .bind(r#"[{"source":"tvdb","value":"999"}]"#)
    .bind("series-b")
    .bind("Series B")
    .bind("series")
    .bind(r#"[{"source":"tvdb","value":"999"}]"#)
    .execute(&pool)
    .await
    .expect("insert conflicting legacy titles");

    let migration_sql = include_str!(
        "../../../scryer/src/db/migrations/0079_title_external_id_projection_and_metadata_hydration_retry.sql"
    );
    let err = {
        let mut failed = None;
        for statement in migration_sql
            .split(';')
            .map(str::trim)
            .filter(|statement| !statement.is_empty())
        {
            if let Err(error) = sqlx::query(statement).execute(&pool).await {
                failed = Some(error);
                break;
            }
        }
        failed.expect("migration should fail on same-facet duplicate")
    };
    assert!(
        err.to_string().contains("UNIQUE"),
        "expected uniqueness failure, got: {err}"
    );

    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM title_external_ids")
        .fetch_one(&pool)
        .await
        .expect("load remaining legacy projection rows");
    assert_eq!(remaining, 1);

    let legacy_external_id: String =
        sqlx::query_scalar("SELECT external_id FROM title_external_ids WHERE id = 'legacy-row'")
            .fetch_one(&pool)
            .await
            .expect("legacy row should remain");
    assert_eq!(legacy_external_id, "legacy");

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0079_conflict_hint_lists_colliding_title_ids() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0079_conflict_hint_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    create_pre_0079_title_projection_schema(&pool).await;

    sqlx::query(
        "INSERT INTO titles (id, name, facet, external_ids, metadata_fetched_at)
         VALUES (?, ?, ?, ?, NULL), (?, ?, ?, ?, NULL)",
    )
    .bind("series-a")
    .bind("Series A")
    .bind("series")
    .bind(r#"[{"source":"tvdb","value":"999"}]"#)
    .bind("series-b")
    .bind("Series B")
    .bind("series")
    .bind(r#"[{"source":"tvdb","value":"999"}]"#)
    .execute(&pool)
    .await
    .expect("insert conflicting legacy titles");

    let hint = crate::migrations::title_external_id_projection_conflict_hint(&pool)
        .await
        .expect("conflict hint should be present");
    assert!(hint.contains("series/tvdb/999"));
    assert!(hint.contains("series-a"));
    assert!(hint.contains("series-b"));

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0079_rejects_invalid_projection_before_delete() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0079_invalid_json_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pool should open");

    create_pre_0079_title_projection_schema(&pool).await;

    let now = Utc::now().to_rfc3339();
    sqlx::query(
        "INSERT INTO title_external_ids
         (id, title_id, source, external_id, created_at, updated_at)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind("legacy-row")
    .bind("legacy-title")
    .bind("tvdb")
    .bind("legacy")
    .bind(&now)
    .bind(&now)
    .execute(&pool)
    .await
    .expect("insert legacy projection row");

    sqlx::query(
        "INSERT INTO titles (id, name, facet, external_ids, metadata_fetched_at)
         VALUES (?, ?, ?, ?, NULL)",
    )
    .bind("series-bad")
    .bind("Broken Series")
    .bind("series")
    .bind("{not-valid-json")
    .execute(&pool)
    .await
    .expect("insert malformed legacy title");

    let migration_sql = include_str!(
        "../../../scryer/src/db/migrations/0079_title_external_id_projection_and_metadata_hydration_retry.sql"
    );
    let err = {
        let mut failed = None;
        for statement in migration_sql
            .split(';')
            .map(str::trim)
            .filter(|statement| !statement.is_empty())
        {
            if let Err(error) = sqlx::query(statement).execute(&pool).await {
                failed = Some(error);
                break;
            }
        }
        failed.expect("migration should fail on malformed external_ids json")
    };
    assert!(
        err.to_string().contains("malformed"),
        "expected malformed json failure, got: {err}"
    );

    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM title_external_ids")
        .fetch_one(&pool)
        .await
        .expect("load remaining legacy projection rows");
    assert_eq!(remaining, 1);

    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0104_accepts_plain_path_settings_without_choking_on_unrelated_invalid_json() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");

    sqlx::query(
        "CREATE TABLE settings_definitions (
            id TEXT PRIMARY KEY,
            category TEXT NOT NULL,
            scope TEXT NOT NULL,
            key_name TEXT NOT NULL,
            data_type TEXT NOT NULL,
            default_value_json TEXT,
            is_sensitive INTEGER NOT NULL DEFAULT 0,
            validation_json TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("settings_definitions should create");

    sqlx::query(
        "CREATE TABLE settings_values (
            id TEXT PRIMARY KEY,
            setting_definition_id TEXT NOT NULL,
            scope TEXT NOT NULL,
            scope_id TEXT,
            value_json TEXT NOT NULL,
            source TEXT NOT NULL,
            updated_by_user_id TEXT,
            created_at TEXT NOT NULL,
            updated_at TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("settings_values should create");

    sqlx::query(
        "CREATE TEMP TABLE _default_library_roots (
            library_id TEXT NOT NULL,
            path TEXT NOT NULL,
            is_default INTEGER NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("_default_library_roots should create");

    for (id, key_name) in [
        ("def-movies-path", "movies.path"),
        ("def-series-path", "series.path"),
        ("def-unrelated", "service:system:smg.client_key"),
    ] {
        sqlx::query(
            "INSERT INTO settings_definitions (
                id, category, scope, key_name, data_type, default_value_json,
                is_sensitive, validation_json, created_at, updated_at
            ) VALUES (?, 'test', 'system', ?, 'string', '\"\"', 0, NULL, 'now', 'now')",
        )
        .bind(id)
        .bind(key_name)
        .execute(&pool)
        .await
        .expect("setting definition should insert");
    }

    sqlx::query(
        "INSERT INTO settings_values (
            id, setting_definition_id, scope, scope_id, value_json, source,
            updated_by_user_id, created_at, updated_at
        ) VALUES
            ('row-movies', 'def-movies-path', 'media', NULL, '\"/Volumes/Media/Movies\"', 'test', NULL, 'now', 'now'),
            ('row-series', 'def-series-path', 'media', NULL, '/Volumes/Media/TV', 'test', NULL, 'now', 'now'),
            ('row-unrelated', 'def-unrelated', 'system', NULL, 'enc:v1:not-json', 'test', NULL, 'now', 'now')",
    )
    .execute(&pool)
    .await
    .expect("setting values should insert");

    let migration_sql = include_str!(
        "../../../scryer/src/db/migrations/0104_first_class_libraries_and_permissions.sql"
    );
    let statement = migration_sql
        .split(';')
        .map(str::trim)
        .find(|statement| statement.starts_with("INSERT INTO _default_library_roots (library_id, path, is_default)\nSELECT\n    CASE sd.key_name\n        WHEN 'movies.path'"))
        .expect("0104 path backfill statement should exist");

    sqlx::query(statement)
        .execute(&pool)
        .await
        .expect("legacy plain path values should backfill without malformed json errors");

    let roots: Vec<(String, String)> =
        sqlx::query_as("SELECT library_id, path FROM _default_library_roots ORDER BY library_id")
            .fetch_all(&pool)
            .await
            .expect("backfilled roots should load");
    assert_eq!(
        roots,
        vec![
            (
                "movie_default_library".to_string(),
                "/Volumes/Media/Movies".to_string()
            ),
            (
                "series_default_library".to_string(),
                "/Volumes/Media/TV".to_string()
            ),
        ]
    );
}

async fn create_0136_test_pool() -> sqlx::SqlitePool {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory sqlite should open");

    sqlx::query(
        "CREATE TABLE titles (
            id TEXT PRIMARY KEY,
            library_id TEXT,
            facet TEXT NOT NULL,
            tags TEXT
        )",
    )
    .execute(&pool)
    .await
    .expect("titles should create");
    sqlx::query(
        "CREATE TABLE libraries (
            id TEXT PRIMARY KEY,
            facet TEXT NOT NULL
        )",
    )
    .execute(&pool)
    .await
    .expect("libraries should create");
    sqlx::query(
        "CREATE TABLE library_roots (
            id TEXT PRIMARY KEY,
            library_id TEXT NOT NULL,
            path TEXT NOT NULL,
            normalized_path TEXT,
            is_default INTEGER NOT NULL,
            created_at TEXT NOT NULL DEFAULT '2026-01-01T00:00:00Z',
            updated_at TEXT NOT NULL DEFAULT '2026-01-01T00:00:00Z'
        )",
    )
    .execute(&pool)
    .await
    .expect("library_roots should create");
    pool
}

async fn run_0136_sqlite(pool: &sqlx::SqlitePool) -> Result<(), AppError> {
    run_embedded_migration(
        pool,
        include_str!("../../../scryer/src/db/migrations/0136_title_root_folder_id_pre.sql"),
    )
    .await;

    let mut tx = pool
        .begin()
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
    crate::migrations::title_root_folder_ids::migrate_title_root_folder_ids_sqlite(&mut tx).await?;
    tx.commit()
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0136_title_root_folder_id_post.sql"
    ))
    .execute(pool)
    .await
    .map_err(|error| AppError::Repository(error.to_string()))?;
    Ok(())
}

#[tokio::test]
async fn migration_0136_rekeys_roots_and_backfills_concrete_title_root_ids() {
    let pool = create_0136_test_pool().await;

    sqlx::query(
        "INSERT INTO libraries (id, facet)
         VALUES
            ('anime-library', 'anime'),
            ('movie-library', 'movie')",
    )
    .execute(&pool)
    .await
    .expect("libraries should insert");

    sqlx::query(
        "INSERT INTO library_roots (id, library_id, path, normalized_path, is_default)
         VALUES
            ('random-default-id', 'anime-library', '/Library/Default', '/library/default', 1),
            ('random-custom-id', 'anime-library', '/Library/Custom', '/library/custom', 0)",
    )
    .execute(&pool)
    .await
    .expect("library roots should insert");
    sqlx::query(
        "INSERT INTO titles (id, library_id, facet, tags)
         VALUES
            ('title-default', 'anime-library', 'anime', '[\"keep-default\"]'),
            ('title-custom', 'anime-library', 'anime', '[\"scryer:root-folder:/Library/Custom/\",\"keep-custom\"]'),
            ('title-unmatched', 'anime-library', 'anime', '[\"scryer:root-folder:/Library/Missing\",\"keep-unmatched\"]')",
    )
    .execute(&pool)
    .await
    .expect("titles should insert");

    run_0136_sqlite(&pool)
        .await
        .expect("0136 migration should run");

    let root_rows: Vec<(String, String, String, i64)> = sqlx::query_as(
        "SELECT id, path, normalized_path, is_default
           FROM library_roots
          ORDER BY path",
    )
    .fetch_all(&pool)
    .await
    .expect("migrated roots should query");
    let root_ids_by_path = root_rows
        .iter()
        .map(|(id, path, _, _)| (path.clone(), id.clone()))
        .collect::<std::collections::HashMap<_, _>>();
    assert_eq!(
        root_ids_by_path["/Library/Default"],
        scryer_domain::root_folder_id_for_path("/Library/Default")
    );
    assert_eq!(
        root_ids_by_path["/Library/Custom"],
        scryer_domain::root_folder_id_for_path("/Library/Custom")
    );
    assert_eq!(
        root_ids_by_path["/Library/Missing"],
        scryer_domain::root_folder_id_for_path("/Library/Missing")
    );
    assert!(
        root_rows
            .iter()
            .all(|(id, _, _, _)| id != "random-default-id" && id != "random-custom-id")
    );

    let rows: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, root_folder_id, tags
           FROM titles
          ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("migrated titles should query");

    assert_eq!(rows[0].0, "title-custom");
    assert_eq!(rows[0].1, root_ids_by_path["/Library/Custom"]);
    let custom_tags: Vec<String> =
        serde_json::from_str(&rows[0].2).expect("custom tags should decode");
    assert_eq!(custom_tags, vec!["keep-custom".to_string()]);

    assert_eq!(rows[1].0, "title-default");
    assert_eq!(rows[1].1, root_ids_by_path["/Library/Default"]);
    let default_tags: Vec<String> =
        serde_json::from_str(&rows[1].2).expect("default tags should decode");
    assert_eq!(default_tags, vec!["keep-default".to_string()]);

    assert_eq!(rows[2].0, "title-unmatched");
    assert_eq!(rows[2].1, root_ids_by_path["/Library/Missing"]);
    let unmatched_tags: Vec<String> =
        serde_json::from_str(&rows[2].2).expect("unmatched tags should decode");
    assert_eq!(unmatched_tags, vec!["keep-unmatched".to_string()]);

    let orphan_count: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
           FROM titles
          WHERE root_folder_id IS NULL
             OR NOT EXISTS (
                SELECT 1 FROM library_roots
                 WHERE library_roots.id = titles.root_folder_id
                   AND library_roots.library_id = titles.library_id
             )",
    )
    .fetch_one(&pool)
    .await
    .expect("orphan count should query");
    assert_eq!(orphan_count, 0);
}

#[tokio::test]
async fn migration_0136_rejects_legacy_root_path_from_another_library() {
    let pool = create_0136_test_pool().await;

    sqlx::query(
        "INSERT INTO libraries (id, facet)
         VALUES
            ('anime-library', 'anime'),
            ('movie-library', 'movie')",
    )
    .execute(&pool)
    .await
    .expect("libraries should insert");
    sqlx::query(
        "INSERT INTO library_roots (id, library_id, path, normalized_path, is_default)
         VALUES
            ('movie-root', 'movie-library', '/shared/root', '/shared/root', 1)",
    )
    .execute(&pool)
    .await
    .expect("movie root should insert");
    sqlx::query(
        "INSERT INTO titles (id, library_id, facet, tags)
         VALUES
            ('title-cross-root', 'anime-library', 'anime', '[\"scryer:root-folder:/shared/root\"]')",
    )
    .execute(&pool)
    .await
    .expect("title should insert");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0136_title_root_folder_id_pre.sql"),
    )
    .await;
    let mut tx = pool.begin().await.expect("transaction should begin");
    let err =
        crate::migrations::title_root_folder_ids::migrate_title_root_folder_ids_sqlite(&mut tx)
            .await
            .expect_err("cross-library legacy root should fail");
    assert!(
        err.to_string()
            .contains("configured on library movie-library"),
        "unexpected migration error: {err}"
    );
}

#[tokio::test]
async fn migration_0136_rejects_duplicate_existing_root_paths_before_rekey() {
    let pool = create_0136_test_pool().await;

    sqlx::query(
        "INSERT INTO libraries (id, facet)
         VALUES
            ('anime-library', 'anime'),
            ('movie-library', 'movie')",
    )
    .execute(&pool)
    .await
    .expect("libraries should insert");
    sqlx::query(
        "INSERT INTO library_roots (id, library_id, path, normalized_path, is_default)
         VALUES
            ('anime-root', 'anime-library', '/shared/root', '/shared/root', 1),
            ('movie-root', 'movie-library', '/shared/root/', '/shared/root', 1)",
    )
    .execute(&pool)
    .await
    .expect("roots should insert");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0136_title_root_folder_id_pre.sql"),
    )
    .await;
    let mut tx = pool.begin().await.expect("transaction should begin");
    let err =
        crate::migrations::title_root_folder_ids::migrate_title_root_folder_ids_sqlite(&mut tx)
            .await
            .expect_err("duplicate root paths should fail before rekey");
    assert!(
        err.to_string()
            .contains("duplicate root paths must be merged before migration"),
        "unexpected migration error: {err}"
    );
}

#[tokio::test]
async fn migration_0156_queues_tvdb_titles_without_clearing_last_fetch() {
    let db = std::env::temp_dir().join(format!(
        "scryer_original_language_rehydration_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("db should initialize");
    let catalog = title_store(&services);

    let mut tvdb_title = make_test_title("title-tvdb-original-language", None);
    tvdb_title.external_ids = vec![ExternalId::new("tvdb".to_string(), "12345".to_string())];
    TitleRepository::create(&catalog, tvdb_title.clone())
        .await
        .expect("TVDB title should insert");
    let local_title = make_test_title("title-local-original-language", None);
    TitleRepository::create(&catalog, local_title.clone())
        .await
        .expect("local title should insert");

    sqlx::query(
        "UPDATE titles
            SET metadata_fetched_at = '2026-01-01T00:00:00Z',
                metadata_hydration_next_attempt_at = NULL,
                metadata_hydration_attempt_count = 7
          WHERE id IN (?, ?)",
    )
    .bind(&tvdb_title.id)
    .bind(&local_title.id)
    .execute(&services.pool)
    .await
    .expect("hydration state should seed");

    run_embedded_migration(
        &services.pool,
        include_str!("../../../scryer/src/db/migrations/0156_rehydrate_original_languages.sql"),
    )
    .await;

    let tvdb_state: (Option<String>, Option<String>, i64) = sqlx::query_as(
        "SELECT metadata_fetched_at, metadata_hydration_next_attempt_at,
                metadata_hydration_attempt_count
           FROM titles WHERE id = ?",
    )
    .bind(&tvdb_title.id)
    .fetch_one(&services.pool)
    .await
    .expect("TVDB hydration state should load");
    assert_eq!(tvdb_state.0.as_deref(), Some("2026-01-01T00:00:00Z"));
    assert!(tvdb_state.1.is_some());
    assert_eq!(tvdb_state.2, 0);

    let local_state: (Option<String>, Option<String>, i64) = sqlx::query_as(
        "SELECT metadata_fetched_at, metadata_hydration_next_attempt_at,
                metadata_hydration_attempt_count
           FROM titles WHERE id = ?",
    )
    .bind(&local_title.id)
    .fetch_one(&services.pool)
    .await
    .expect("local hydration state should load");
    assert_eq!(local_state.0.as_deref(), Some("2026-01-01T00:00:00Z"));
    assert_eq!(local_state.1, None);
    assert_eq!(local_state.2, 7);

    drop(services);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn quarantined_0157_is_recorded_without_running_and_0160_normalizes_without_deleting() {
    // A pre-0157 database (0.18.11 and earlier) upgraded by the current binary:
    // 0157 must be recorded as applied — same version and checksum as the
    // catalog, so ledger validation stays green forever — without executing,
    // and 0160 must set unambiguous folders while touching no media_files row.
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0157_quarantine_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-0157 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(156), true)
        .await
        .expect("migrations through 0156 should apply");

    let now = chrono::Utc::now().to_rfc3339();
    let library_id =
        scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Series);
    let (root_folder_id, root_path): (String, String) = sqlx::query_as(
        "SELECT id, path FROM library_roots
          WHERE library_id = ?1
          ORDER BY is_default DESC, path
          LIMIT 1",
    )
    .bind(&library_id)
    .fetch_one(&pool)
    .await
    .expect("default series root should exist");
    let root = root_path.trim_end_matches('/').to_string();

    // "split": media in two folders — 0157 would keep the bigger folder and
    // DELETE the other row. "single": one folder, no stored folder_path.
    for id in ["split", "single"] {
        sqlx::query(
            "INSERT INTO titles (
                id, name, name_normalized, library_id, root_folder_id, facet, created_at
             ) VALUES (?1, ?1, ?1, ?2, ?3, 'series', ?4)",
        )
        .bind(id)
        .bind(&library_id)
        .bind(&root_folder_id)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("title fixture should insert");
    }
    for (id, title_id, path) in [
        (
            "split-a1",
            "split",
            format!("{root}/Split Show/Season 1/e1.mkv"),
        ),
        (
            "split-a2",
            "split",
            format!("{root}/Split Show/Season 1/e2.mkv"),
        ),
        (
            "split-b1",
            "split",
            format!("{root}/Split Show (2019)/e1.mkv"),
        ),
        ("single-1", "single", format!("{root}/Single Show/e1.mkv")),
    ] {
        sqlx::query(
            "INSERT INTO media_files (
                id, title_id, file_path, size_bytes, scan_status, created_at
             ) VALUES (?1, ?2, ?3, 100, 'complete', ?4)",
        )
        .bind(id)
        .bind(title_id)
        .bind(&path)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("media file fixture should insert");
    }

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("upgrade to head should apply");

    // Nothing was deleted.
    let media_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_files")
        .fetch_one(&pool)
        .await
        .expect("count media files");
    assert_eq!(media_count, 4, "0160 must never delete media_files rows");

    // 0157 is in the ledger with the catalog's own checksum, marked successful,
    // and 0160 ran after it.
    let catalog = crate::migrations::embedded_catalog().expect("embedded catalog");
    let expected_157 = catalog
        .migrations
        .iter()
        .find(|migration| migration.version == 157)
        .expect("0157 stays in the catalog");
    let (checksum_157, success_157): (Vec<u8>, i64) =
        sqlx::query_as("SELECT checksum, success FROM _sqlx_migrations WHERE version = 157")
            .fetch_one(&pool)
            .await
            .expect("0157 ledger row");
    assert_eq!(success_157, 1);
    assert_eq!(checksum_157, expected_157.checksum);
    let applied_160: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 160")
            .fetch_one(&pool)
            .await
            .expect("0160 ledger row");
    assert_eq!(applied_160, 1);

    // The unambiguous title got its folder; the split one was left for repair.
    let single_folder: Option<String> =
        sqlx::query_scalar("SELECT folder_path FROM titles WHERE id = 'single'")
            .fetch_one(&pool)
            .await
            .expect("single title");
    assert_eq!(
        single_folder.as_deref(),
        Some(format!("{root}/Single Show").as_str())
    );
    let split_folder: Option<String> =
        sqlx::query_scalar("SELECT folder_path FROM titles WHERE id = 'split'")
            .fetch_one(&pool)
            .await
            .expect("split title");
    assert_eq!(
        split_folder, None,
        "ambiguous ownership is not resolved by guessing"
    );

    // A second boot is a no-op: the ledger validates and nothing is pending.
    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::ValidateOnly)
        .await
        .expect("ledger with the recorded 0157 must validate");

    drop(pool);
    let _ = std::fs::remove_file(db);
}

/// Migration 0171: clear the score floor users calibrated against the old,
/// tier-inclusive scale.
///
/// A floor of a few thousand used to exclude the bottom of the barrel; with the
/// tier out of the number it excludes everything, as a hard block with no error
/// anywhere. The value lives inside the `scoring_config` JSON blob, so the key is
/// removed rather than set to null — `ScoringConfig` reads an absent key as
/// `None`. Profiles that never set it, and every other key in the blob, must be
/// left exactly as they were.
#[tokio::test]
async fn migration_0171_clears_only_the_configured_score_floor() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(
        r#"CREATE TABLE quality_profiles (
               id TEXT PRIMARY KEY,
               scoring_config TEXT NOT NULL DEFAULT '{}'
           );
           INSERT INTO quality_profiles (id, scoring_config) VALUES
             ('configured', '{"scoring_persona":"efficient","cutoff_tier":"1080P","min_score_to_grab":2500}'),
             ('explicit-null', '{"scoring_persona":"balanced","min_score_to_grab":null}'),
             ('untouched', '{"scoring_persona":"balanced","cutoff_tier":"2160P"}'),
             ('empty', '{}');"#,
    )
    .execute(&pool)
    .await
    .expect("quality-profile fixture should initialize");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0171_quality_profile_reset_min_score_to_grab.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0171 should apply");

    let floors: Vec<(String, Option<i64>)> = sqlx::query_as(
        "SELECT id, json_extract(scoring_config, '$.min_score_to_grab')
           FROM quality_profiles ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("score floors should load");
    assert_eq!(
        floors,
        vec![
            ("configured".to_string(), None),
            ("empty".to_string(), None),
            ("explicit-null".to_string(), None),
            ("untouched".to_string(), None),
        ],
        "no profile may keep an old-scale score floor"
    );

    // Everything else in the blob survives untouched.
    let persona: Option<String> = sqlx::query_scalar(
        "SELECT json_extract(scoring_config, '$.scoring_persona')
           FROM quality_profiles WHERE id = 'configured'",
    )
    .fetch_one(&pool)
    .await
    .expect("persona should load");
    assert_eq!(persona.as_deref(), Some("efficient"));
    let cutoff: Option<String> = sqlx::query_scalar(
        "SELECT json_extract(scoring_config, '$.cutoff_tier')
           FROM quality_profiles WHERE id = 'configured'",
    )
    .fetch_one(&pool)
    .await
    .expect("cutoff should load");
    assert_eq!(cutoff.as_deref(), Some("1080P"));

    // Re-applying is a no-op rather than an error.
    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0171_quality_profile_reset_min_score_to_grab.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0171 should be re-runnable");
}

#[tokio::test]
async fn migration_0173_requeues_only_unhydrated_movie_titles_without_tvdb_ids() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(
        r#"CREATE TABLE titles (
               id TEXT PRIMARY KEY,
               facet TEXT NOT NULL,
               external_ids TEXT NOT NULL,
               metadata_fetched_at TEXT,
               metadata_hydration_next_attempt_at TEXT,
               metadata_hydration_attempt_count INTEGER NOT NULL DEFAULT 0
           );
           INSERT INTO titles VALUES
             ('tmdb-only', 'movie', '[{"source":"tmdb","value":"101"}]', NULL, NULL, 7),
             ('imdb-only', 'movie', '[{"source":"imdb","value":"tt0000102"}]', NULL, NULL, 6),
             ('tvdb-backed', 'movie', '[{"source":"tmdb","value":"103"},{"source":"tvdb","value":"203"}]', NULL, 'preserve', 5),
             ('series-only', 'series', '[{"source":"tmdb","value":"104"}]', NULL, NULL, 4),
             ('already-hydrated', 'movie', '[{"source":"tmdb","value":"105"}]', '2026-01-01T00:00:00Z', NULL, 3);"#,
    )
    .execute(&pool)
    .await
    .expect("title fixture should initialize");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0177_movie_smg_identity_backfill.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0177 should apply");

    let states: Vec<(String, Option<String>, i64)> = sqlx::query_as(
        "SELECT id, metadata_hydration_next_attempt_at, metadata_hydration_attempt_count
           FROM titles ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("hydration states should load");
    assert!(states[1].1.is_some(), "IMDb-only movie should be requeued");
    assert_eq!(states[1].2, 0);
    assert!(states[3].1.is_some(), "TMDB-only movie should be requeued");
    assert_eq!(states[3].2, 0);
    assert_eq!(states[0], ("already-hydrated".to_string(), None, 3));
    assert_eq!(states[2], ("series-only".to_string(), None, 4));
    assert_eq!(
        states[4],
        ("tvdb-backed".to_string(), Some("preserve".to_string()), 5)
    );
}

#[tokio::test]
async fn migration_0200_queues_idle_supported_movies_without_interrupting_active_retries() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(
        r#"CREATE TABLE titles (
               id TEXT PRIMARY KEY,
               facet TEXT NOT NULL,
               external_ids TEXT NOT NULL,
               metadata_fetched_at TEXT,
               metadata_hydration_next_attempt_at TEXT,
               metadata_hydration_attempt_count INTEGER NOT NULL DEFAULT 0
           );
           INSERT INTO titles VALUES
             ('smg-only', 'movie', '[{"source":"smg","value":"101"}]', NULL, NULL, 0),
             ('tmdb-only', 'movie', '[{"source":"tmdb","value":"102"}]', NULL, NULL, 0),
             ('imdb-only', 'movie', '[{"source":"imdb","value":"tt0000103"}]', NULL, NULL, 0),
             ('tvdb-only', 'movie', '[{"source":"tvdb","value":"104"}]', NULL, NULL, 0),
             ('blank-id', 'movie', '[{"source":"tmdb","value":"  "}]', NULL, NULL, 0),
             ('unsupported-id', 'movie', '[{"source":"wikidata","value":"Q105"}]', NULL, NULL, 0),
             ('series-smg', 'series', '[{"source":"smg","value":"106"}]', NULL, NULL, 0),
             ('already-fetched', 'movie', '[{"source":"smg","value":"107"}]', '2026-01-01T00:00:00Z', NULL, 0),
             ('already-scheduled', 'movie', '[{"source":"tmdb","value":"108"}]', NULL, 'preserve', 0),
             ('already-attempted', 'movie', '[{"source":"imdb","value":"tt0000109"}]', NULL, NULL, 2);"#,
    )
    .execute(&pool)
    .await
    .expect("title fixture should initialize");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0200_movie_supported_identity_hydration.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0200 should apply");

    let states = sqlx::query_as::<_, (String, Option<String>, i64)>(
        "SELECT id, metadata_hydration_next_attempt_at, metadata_hydration_attempt_count
           FROM titles ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("hydration states should load")
    .into_iter()
    .map(|(id, next_attempt, attempt_count)| (id, (next_attempt, attempt_count)))
    .collect::<std::collections::BTreeMap<_, _>>();

    for id in ["smg-only", "tmdb-only", "imdb-only", "tvdb-only"] {
        assert!(states[id].0.is_some(), "{id} should be queued");
        assert_eq!(states[id].1, 0);
    }
    for id in [
        "blank-id",
        "unsupported-id",
        "series-smg",
        "already-fetched",
        "already-attempted",
    ] {
        assert_eq!(states[id].0, None, "{id} should remain unscheduled");
    }
    assert_eq!(states["already-attempted"].1, 2);
    assert_eq!(
        states["already-scheduled"],
        (Some("preserve".to_string()), 0)
    );
}

#[tokio::test]
async fn migrations_0179_and_0180_backfill_and_finalize_canonical_download_identity() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0179_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-0179 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(177), true)
        .await
        .expect("migrations through 0177 should apply");

    let now = "2026-08-24T12:00:00Z";
    for (id, name, client_type) in [
        ("client-one", "NZBGet One", "nzbget"),
        ("client-two", "qBittorrent Two", "qbittorrent"),
    ] {
        sqlx::query(
            "INSERT INTO download_clients (
                id, name, client_type, config_json, created_at, updated_at
             ) VALUES (?1, ?2, ?3, '{}', ?4, ?4)",
        )
        .bind(id)
        .bind(name)
        .bind(client_type)
        .bind(now)
        .execute(&pool)
        .await
        .expect("configured client should insert");
    }

    let token_id = "11111111-1111-4111-8111-111111111111";
    let token_row_id = "22222222-2222-4222-8222-222222222222";
    let torrent_id = "33333333-3333-4333-8333-333333333333";
    let stub_id = "44444444-4444-4444-8444-444444444444";
    let deleted_client_id = "55555555-5555-4555-8555-555555555555";
    let empty_config_id = "66666666-6666-4666-8666-666666666666";
    let same_native_one = "77777777-7777-4777-8777-777777777777";
    let same_native_two = "88888888-8888-4888-8888-888888888888";
    let torrent_hash = "0123456789abcdef0123456789abcdef01234567";
    let submissions = [
        (
            token_row_id,
            "title-token",
            "client-one",
            "nzbget",
            Some("native-token"),
            Some(format!("scryer-download:{token_id}")),
        ),
        (
            torrent_id,
            "title-torrent",
            "client-two",
            "qbittorrent",
            Some("torrent-native"),
            Some(torrent_hash.to_string()),
        ),
        (
            stub_id,
            "",
            "client-one",
            "nzbget",
            Some("stub-native"),
            None,
        ),
        (
            deleted_client_id,
            "title-deleted-client",
            "deleted-client",
            "qbittorrent",
            Some("deleted-native"),
            None,
        ),
        (
            empty_config_id,
            "title-empty-config",
            "",
            "sabnzbd",
            Some("empty-config-native"),
            None,
        ),
        (
            same_native_one,
            "title-shared-one",
            "client-one",
            "qbittorrent",
            Some("same-native"),
            None,
        ),
        (
            same_native_two,
            "title-shared-two",
            "client-two",
            "qbittorrent",
            Some("same-native"),
            None,
        ),
        (
            "legacy-row-id",
            "title-legacy-id",
            "client-one",
            "nzbget",
            Some("legacy-native"),
            None,
        ),
    ];
    for (id, title_id, client_id, client_type, item_id, download_id) in submissions {
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id, download_id, submitted_at
             ) VALUES (?1, ?2, 'series', ?3, ?4, ?5, ?6, ?7)",
        )
        .bind(id)
        .bind(title_id)
        .bind(client_id)
        .bind(client_type)
        .bind(item_id)
        .bind(download_id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("legacy submission should insert");
    }

    sqlx::query(
        "INSERT INTO download_submission_episode_links (
            download_client_id, download_client_type, download_client_item_id, episode_id
         ) VALUES ('client-one', 'nzbget', 'native-token', 'episode-token')",
    )
    .execute(&pool)
    .await
    .expect("tuple link should insert before the rebuild");

    sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, download_id, client_id, client_type,
            download_client_item_id, tracked_state, created_at, updated_at
         ) VALUES
            ('state-token', 'download:' || ?1, ?1, NULL, NULL, NULL, 'queued', ?2, ?2),
            ('state-foreign', 'client:foreign', 'foreign-native', 'foreign-client', 'weaver',
             'foreign-native', 'queued', ?2, ?2)",
    )
    .bind(format!("scryer-download:{token_id}"))
    .bind(now)
    .execute(&pool)
    .await
    .expect("identity states should insert");
    sqlx::query(
        "INSERT INTO imports (
            id, source_system, source_ref, import_type, payload_json, source_client_id,
            created_at, updated_at
         ) VALUES ('import-token', 'nzbget', 'native-token', 'series_download', '{}',
                   'client-one', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("download import should insert");
    sqlx::query(
        "INSERT INTO download_import_artifacts (
            id, source_system, source_ref, source_client_id, normalized_file_name, media_kind,
            result, created_at
         ) VALUES ('artifact-token', 'nzbget', 'native-token', 'client-one', 'episode.mkv',
                   'episode', 'imported', ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("download artifact should insert");
    sqlx::query(
        "INSERT INTO download_queue_commands (
            id, action, client_id, client_type, download_client_item_id, status,
            created_at, updated_at
         ) VALUES ('queue-foreign', 'remove', 'foreign-client', 'weaver', 'foreign-native',
                   'queued', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("foreign queue command should insert");

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0179 and 0180 upgrade should apply");

    let token_submission_id: String = sqlx::query_scalar(
        "SELECT id FROM download_submissions WHERE download_client_item_id = 'native-token'",
    )
    .fetch_one(&pool)
    .await
    .expect("token submission should load");
    assert_eq!(token_submission_id, token_id);
    let torrent_submission_id: String = sqlx::query_scalar(
        "SELECT id FROM download_submissions WHERE download_client_item_id = 'torrent-native'",
    )
    .fetch_one(&pool)
    .await
    .expect("torrent submission should load");
    assert_eq!(
        torrent_submission_id, torrent_id,
        "hashes are never adopted as IDs"
    );
    let legacy_submission_id: String = sqlx::query_scalar(
        "SELECT id FROM download_submissions WHERE download_client_item_id = 'legacy-native'",
    )
    .fetch_one(&pool)
    .await
    .expect("legacy-id submission should load");
    assert!(
        legacy_submission_id.len() == 36
            && legacy_submission_id
                .chars()
                .enumerate()
                .all(|(index, character)| {
                    matches!(index, 8 | 13 | 18 | 23) && character == '-'
                        || !matches!(index, 8 | 13 | 18 | 23) && character.is_ascii_hexdigit()
                }),
        "non-UUID legacy IDs should be replaced with a UUID"
    );

    let origins: Vec<(String, String)> = sqlx::query_as(
        "SELECT ds.download_client_item_id, d.origin
           FROM download_submissions ds
           JOIN downloads d ON d.id = ds.id
          ORDER BY ds.download_client_item_id",
    )
    .fetch_all(&pool)
    .await
    .expect("submission origins should load");
    assert!(origins.contains(&("native-token".to_string(), "scryer_submission".to_string())));
    assert!(origins.contains(&("stub-native".to_string(), "foreign_observation".to_string())));
    assert!(origins.contains(&("same-native".to_string(), "scryer_submission".to_string())));

    let empty_binding: (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT client_config_id, ended_at
           FROM download_client_bindings
          WHERE download_id = ?1",
    )
    .bind(empty_config_id)
    .fetch_one(&pool)
    .await
    .expect("empty-config binding should load");
    assert_eq!(empty_binding.0, None);
    assert!(empty_binding.1.is_some());
    let deleted_snapshot: String = sqlx::query_scalar(
        "SELECT client_name_snapshot FROM download_client_bindings WHERE download_id = ?1",
    )
    .bind(deleted_client_id)
    .fetch_one(&pool)
    .await
    .expect("deleted-client snapshot should load");
    assert_eq!(deleted_snapshot, "qbittorrent");

    let shared_bindings: Vec<String> = sqlx::query_scalar(
        "SELECT download_id FROM download_client_bindings
          WHERE native_item_id = 'same-native' ORDER BY download_id",
    )
    .fetch_all(&pool)
    .await
    .expect("same-native bindings should load");
    assert_eq!(shared_bindings.len(), 2);
    assert_ne!(shared_bindings[0], shared_bindings[1]);

    let global_state_canonical: String = sqlx::query_scalar(
        "SELECT canonical_download_id FROM download_identity_states WHERE id = 'state-token'",
    )
    .fetch_one(&pool)
    .await
    .expect("global token state should load");
    assert_eq!(global_state_canonical, token_id);
    let foreign_state_canonical: String = sqlx::query_scalar(
        "SELECT canonical_download_id FROM download_identity_states WHERE id = 'state-foreign'",
    )
    .fetch_one(&pool)
    .await
    .expect("foreign state should load");
    let foreign_queue_canonical: String = sqlx::query_scalar(
        "SELECT canonical_download_id FROM download_queue_commands WHERE id = 'queue-foreign'",
    )
    .fetch_one(&pool)
    .await
    .expect("foreign queue command should load");
    assert_eq!(foreign_state_canonical, foreign_queue_canonical);
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT canonical_download_id FROM imports WHERE id = 'import-token'",
        )
        .fetch_one(&pool)
        .await
        .expect("import backfill should load"),
        token_id
    );
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT canonical_download_id FROM download_import_artifacts WHERE id = 'artifact-token'",
        )
        .fetch_one(&pool)
        .await
        .expect("artifact backfill should load"),
        token_id
    );
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM download_submission_episode_links
              WHERE download_id = ?1",
        )
        .bind(token_id)
        .fetch_one(&pool)
        .await
        .expect("tuple link should survive the rebuild"),
        1
    );

    let mut transaction = pool
        .begin()
        .await
        .expect("idempotency transaction should begin");
    let changes_before: i64 = sqlx::query_scalar("SELECT total_changes()")
        .fetch_one(&mut *transaction)
        .await
        .expect("sqlite changes should load");
    crate::migrations::canonical_download_identity::backfill_canonical_download_identity_sqlite(
        &mut transaction,
    )
    .await
    .expect("completed 0179 hook should be idempotent");
    let changes_after: i64 = sqlx::query_scalar("SELECT total_changes()")
        .fetch_one(&mut *transaction)
        .await
        .expect("sqlite changes should load after idempotency check");
    assert_eq!(
        changes_after, changes_before,
        "a second hook run must not write"
    );
    transaction
        .commit()
        .await
        .expect("idempotency transaction should commit");

    for id in ["null-one", "null-two"] {
        sqlx::query(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES (?1, 'scryer_submission', ?2)",
        )
        .bind(id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("canonical parent should insert");
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id
             ) VALUES (?1, 'title-null', 'series', 'client-one', 'nzbget', NULL)",
        )
        .bind(id)
        .execute(&pool)
        .await
        .expect("nullable tuple snapshots should permit distinct rows");
    }
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM download_submissions
              WHERE download_client_id = 'client-one'
                AND download_client_type = 'nzbget'
                AND download_client_item_id IS NULL",
        )
        .fetch_one(&pool)
        .await
        .expect("NULL-distinct rows should count"),
        2
    );
    for id in ["readd-first", "readd-second"] {
        sqlx::query(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES (?1, 'scryer_submission', ?2)",
        )
        .bind(id)
        .bind(now)
        .execute(&pool)
        .await
        .expect("re-add canonical parent should insert");
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id
             ) VALUES (?1, 'title-readd', 'series', 'client-one', 'nzbget', 'readd-native')",
        )
        .bind(id)
        .execute(&pool)
        .await
        .expect("reused native tuple should coexist after 0180");
    }
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM download_submissions
              WHERE download_client_id = 'client-one'
                AND download_client_type = 'nzbget'
                AND download_client_item_id = 'readd-native'",
        )
        .fetch_one(&pool)
        .await
        .expect("coexisting re-add rows should count"),
        2
    );

    sqlx::query(
        "INSERT INTO downloads (id, origin, created_at)
         VALUES ('active-binding-first', 'scryer_submission', ?1),
                ('active-binding-second', 'scryer_submission', ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("active-binding parents should insert");
    sqlx::query(
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at
         ) VALUES ('active-binding-first', 'client-one', 'qbittorrent', 'qBittorrent One',
                   'readd-active-native', ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("first active binding should insert");
    let active_collision = sqlx::query(
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at
         ) VALUES ('active-binding-second', 'client-one', 'qbittorrent', 'qBittorrent One',
                   'readd-active-native', ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        active_collision.is_err(),
        "active locator index must reject a collision"
    );

    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT [notnull] FROM pragma_table_info('download_identity_states')
              WHERE name = 'canonical_download_id'",
        )
        .fetch_one(&pool)
        .await
        .expect("identity-state nullability should load"),
        1
    );
    let null_canonical = sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, tracked_state, created_at, updated_at
         ) VALUES ('state-null-canonical', 'download:state-null-canonical', NULL,
                   'legacy-null-canonical', 'queued', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        null_canonical.is_err(),
        "canonical download id must be required"
    );

    let foreign_key_violations = sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(&pool)
        .await
        .expect("foreign-key check should run");
    assert!(
        foreign_key_violations.is_empty(),
        "0180 foreign keys must validate existing rows"
    );

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0180 rerun should be idempotently skipped by the manifest ledger");
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 179 AND success = 1",
        )
        .fetch_one(&pool)
        .await
        .expect("0180 migration ledger entry should load"),
        1
    );

    let fresh_db = std::env::temp_dir().join(format!(
        "scryer_migration_0180_fresh_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let fresh_pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(fresh_db.to_string_lossy().as_ref()))
        .await
        .expect("fresh 0180 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&fresh_pool, None, true)
        .await
        .expect("fresh install through 0180 should apply");
    let schema_query = "SELECT type, name, sql FROM sqlite_master
                         WHERE type IN ('table', 'index')
                           AND tbl_name IN (
                               'downloads', 'download_client_bindings', 'download_submissions',
                               'download_submission_episode_links', 'download_identity_states',
                               'imports', 'download_import_artifacts', 'download_queue_commands'
                           )
                         ORDER BY type, name";
    let upgraded_schema: Vec<(String, String, Option<String>)> = sqlx::query_as(schema_query)
        .fetch_all(&pool)
        .await
        .expect("upgraded 0180 schema and indexes should load");
    let fresh_schema: Vec<(String, String, Option<String>)> = sqlx::query_as(schema_query)
        .fetch_all(&fresh_pool)
        .await
        .expect("fresh 0180 schema and indexes should load");
    assert_eq!(fresh_schema, upgraded_schema);

    drop(fresh_pool);
    drop(pool);
    let _ = std::fs::remove_file(fresh_db);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0180_rekeys_a_populated_0179_database_and_validates_constraints() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0180_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("0179 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(179), true)
        .await
        .expect("fresh 0179 fixture should apply");

    let now = "2026-08-24T12:00:00Z";
    let first_id = "00000000-0000-4000-8000-000000000001";
    sqlx::query(
        "INSERT INTO downloads (id, origin, created_at)
         VALUES (?1, 'scryer_submission', ?2)",
    )
    .bind(first_id)
    .bind(now)
    .execute(&pool)
    .await
    .expect("post-0179 canonical parent should insert");
    sqlx::query(
        "INSERT INTO download_submissions (
            id, title_id, facet, download_client_id, download_client_type,
            download_client_item_id, submitted_at
         ) VALUES (?1, 'title-0180', 'series', 'client-0180', 'qbittorrent',
                   'reused-native', ?2)",
    )
    .bind(first_id)
    .bind(now)
    .execute(&pool)
    .await
    .expect("post-0179 submission should insert");
    sqlx::query(
        "INSERT INTO download_submission_episode_links (
            download_client_id, download_client_type, download_client_item_id, episode_id
         ) VALUES ('client-0180', 'qbittorrent', 'reused-native', 'episode-0180')",
    )
    .execute(&pool)
    .await
    .expect("post-0179 tuple link should insert");
    sqlx::query(
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at
         ) VALUES (?1, 'client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ?2)",
    )
    .bind(first_id)
    .bind(now)
    .execute(&pool)
    .await
    .expect("post-0179 active binding should insert");
    sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, client_id, client_type,
            download_client_item_id, tracked_state, created_at, updated_at
         ) VALUES ('state-0180', 'download:0180', ?1, 'legacy-0180', 'client-0180',
                   'qbittorrent', 'reused-native', 'queued', ?2, ?2)",
    )
    .bind(first_id)
    .bind(now)
    .execute(&pool)
    .await
    .expect("post-0179 identity state should insert");
    sqlx::query(
        "INSERT INTO imports (
            id, source_system, source_ref, import_type, payload_json, created_at, updated_at,
            canonical_download_id
         ) VALUES ('import-0180', 'qbittorrent', 'reused-native', 'series_download', '{}',
                   ?1, ?1, ?2)",
    )
    .bind(now)
    .bind(first_id)
    .execute(&pool)
    .await
    .expect("post-0179 import should insert");
    sqlx::query(
        "INSERT INTO download_import_artifacts (
            id, source_system, source_ref, normalized_file_name, media_kind, result, created_at,
            canonical_download_id
         ) VALUES ('artifact-0180', 'qbittorrent', 'reused-native', 'episode.mkv', 'episode',
                   'imported', ?1, ?2)",
    )
    .bind(now)
    .bind(first_id)
    .execute(&pool)
    .await
    .expect("post-0179 artifact should insert");
    sqlx::query(
        "INSERT INTO download_queue_commands (
            id, action, client_type, download_client_item_id, status, created_at, updated_at,
            canonical_download_id
         ) VALUES ('queue-0180', 'remove', 'qbittorrent', 'reused-native', 'queued', ?1, ?1,
                   ?2)",
    )
    .bind(now)
    .bind(first_id)
    .execute(&pool)
    .await
    .expect("post-0179 queue command should insert");

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0180 upgrade should apply");

    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT download_id FROM download_submission_episode_links
              WHERE episode_id = 'episode-0180'",
        )
        .fetch_one(&pool)
        .await
        .expect("re-keyed link should load"),
        first_id
    );
    let link_columns: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM pragma_table_info('download_submission_episode_links') ORDER BY cid",
    )
    .fetch_all(&pool)
    .await
    .expect("re-keyed link columns should load");
    assert_eq!(link_columns, vec!["download_id", "episode_id"]);

    let foreign_key_violations = sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(&pool)
        .await
        .expect("foreign-key check should run");
    assert!(
        foreign_key_violations.is_empty(),
        "0180 foreign keys must validate fixture rows"
    );

    let second_id = "00000000-0000-4000-8000-000000000002";
    let third_id = "00000000-0000-4000-8000-000000000003";
    sqlx::query(
        "INSERT INTO downloads (id, origin, created_at)
         VALUES (?1, 'scryer_submission', ?3), (?2, 'scryer_submission', ?3)",
    )
    .bind(second_id)
    .bind(third_id)
    .bind(now)
    .execute(&pool)
    .await
    .expect("re-add canonical parents should insert");
    let active_collision = sqlx::query(
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at
         ) VALUES (?1, 'client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ?2)",
    )
    .bind(second_id)
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        active_collision.is_err(),
        "partial active-binding index should reject a second row"
    );
    sqlx::query("UPDATE download_client_bindings SET ended_at = ?1 WHERE download_id = ?2")
        .bind(now)
        .bind(first_id)
        .execute(&pool)
        .await
        .expect("completed delete should end the first binding");
    sqlx::query(
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at
         ) VALUES (?1, 'client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ?2)",
    )
    .bind(second_id)
    .bind(now)
    .execute(&pool)
    .await
    .expect("ended binding should admit the re-added locator");
    sqlx::query(
        "INSERT INTO download_submissions (
            id, title_id, facet, download_client_id, download_client_type,
            download_client_item_id, submitted_at
         ) VALUES (?1, 'title-0180-readd', 'series', 'client-0180', 'qbittorrent',
                   'reused-native', '2026-08-24T12:00:01Z')",
    )
    .bind(second_id)
    .execute(&pool)
    .await
    .expect("re-added submission should coexist with the ended one");
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM download_submissions
              WHERE download_client_item_id = 'reused-native'",
        )
        .fetch_one(&pool)
        .await
        .expect("re-added submissions should count"),
        2
    );
    let second_active_collision = sqlx::query(
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at
         ) VALUES (?1, 'client-0180', 'qbittorrent', 'qBittorrent', 'reused-native', ?2)",
    )
    .bind(third_id)
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        second_active_collision.is_err(),
        "new active binding must remain unique"
    );

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0180 rerun should be skipped by the manifest ledger");
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 179 AND success = 1",
        )
        .fetch_one(&pool)
        .await
        .expect("0180 migration ledger should load"),
        1
    );

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0179_rejects_duplicate_adopted_token_ids_without_partial_writes() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0179_collision_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-0179 collision database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(177), true)
        .await
        .expect("migrations through 0177 should apply");
    let token_id = "99999999-9999-4999-8999-999999999999";
    for (id, item_id) in [
        ("collision-row-one", "collision-one"),
        ("collision-row-two", "collision-two"),
    ] {
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id, download_id
             ) VALUES (?1, 'title-collision', 'series', 'client-collision', 'nzbget', ?2, ?3)",
        )
        .bind(id)
        .bind(item_id)
        .bind(format!("scryer-download:{token_id}"))
        .execute(&pool)
        .await
        .expect("collision fixture should insert");
    }

    let error = crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect_err("duplicate adopted token IDs must abort 0179");
    let message = error.to_string();
    assert!(message.contains("collision-row-one"));
    assert!(message.contains("collision-row-two"));
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'downloads'",
        )
        .fetch_one(&pool)
        .await
        .expect("rollback schema check should load"),
        0,
        "the DDL and hook writes must roll back together"
    );
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM download_submissions WHERE id LIKE 'collision-%' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("original collision rows should survive rollback");
    assert_eq!(ids, vec!["collision-row-one", "collision-row-two"]);

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0179_postgres_backfills_token_identity_from_env() -> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0179_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to create postgres schema: {error}"))
        })?;
    let mut schema_url = url::Url::parse(&raw_url)
        .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
    schema_url
        .query_pairs_mut()
        .append_pair("options", &format!("-csearch_path={schema}"));
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(schema_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 177).await?;
        sqlx::query(
            "INSERT INTO download_clients (
                id, name, client_type, config_json, created_at, updated_at
             ) VALUES ('pg-client', 'Postgres NZBGet', 'nzbget', '{}', now(), now())",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let token_id = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa";
        sqlx::query(
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id, download_id
             ) VALUES ('bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbbb', 'pg-title', 'series',
                       'pg-client', 'nzbget', 'pg-item', $1)",
        )
        .bind(format!("scryer-download:{token_id}"))
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

        let services = crate::PostgresServices::new_with_mode(
            schema_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        let submission_id: String = sqlx::query_scalar(
            "SELECT id FROM download_submissions WHERE download_client_item_id = 'pg-item'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(submission_id, token_id);
        let binding_count: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM download_client_bindings WHERE download_id = $1",
        )
        .bind(token_id)
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(binding_count, 1);
        Ok(())
    }
    .await;

    drop(pool);
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

#[tokio::test]
async fn migration_0186_admits_token_less_identity_states_without_disturbing_existing_rows() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0186_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("0183 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(185), true)
        .await
        .expect("fresh 0183 fixture should apply");

    let now = "2026-08-25T12:00:00Z";
    let token_download = "00000000-0000-4000-8000-000000000101";
    let plugin_download = "00000000-0000-4000-8000-000000000102";
    sqlx::query(
        "INSERT INTO downloads (id, origin, created_at)
         VALUES (?1, 'scryer_submission', ?3), (?2, 'scryer_submission', ?3)",
    )
    .bind(token_download)
    .bind(plugin_download)
    .bind(now)
    .execute(&pool)
    .await
    .expect("canonical parents should insert");

    // A token-bearing row written by the shipped code, with the identity_key
    // exactly as the store produces it today.
    let token_identity_key = format!("download:{token_download}");
    sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, client_id, client_type,
            download_client_item_id, tracked_state, reason, detail, created_at, updated_at
         ) VALUES ('state-token-0186', ?1, ?2, 'legacy-token-0186', 'client-0186', 'nzbget',
                   'native-0186', 'imported', 'reason-0186', 'detail-0186', ?3, ?3)",
    )
    .bind(&token_identity_key)
    .bind(token_download)
    .bind(now)
    .execute(&pool)
    .await
    .expect("token-bearing identity state should insert");

    // Before 0186 a plugin client that omits the wire token cannot record any
    // durable state at all: the legacy CHECK rejects the row.
    let pre_upgrade_token_less = sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, tracked_state,
            created_at, updated_at
         ) VALUES ('state-plugin-0186', ?1, ?2, NULL, 'imported', ?3, ?3)",
    )
    .bind(format!("download:{plugin_download}"))
    .bind(plugin_download)
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        pre_upgrade_token_less.is_err(),
        "the pre-0186 schema must still require the legacy wire token"
    );

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0186 upgrade should apply");

    // Restart continuity: the existing row keeps its identity_key byte for byte
    // and every other column with it.
    let (
        preserved_key,
        preserved_canonical,
        preserved_download_id,
        preserved_state,
        preserved_reason,
        preserved_detail,
    ): (
        String,
        String,
        Option<String>,
        String,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT identity_key, canonical_download_id, download_id, tracked_state, reason, detail
           FROM download_identity_states WHERE id = 'state-token-0186'",
    )
    .fetch_one(&pool)
    .await
    .expect("token-bearing row should survive the rebuild");
    assert_eq!(preserved_key, token_identity_key);
    assert_eq!(preserved_canonical, token_download);
    assert_eq!(preserved_download_id.as_deref(), Some("legacy-token-0186"));
    assert_eq!(preserved_state, "imported");
    assert_eq!(preserved_reason.as_deref(), Some("reason-0186"));
    assert_eq!(preserved_detail.as_deref(), Some("detail-0186"));

    // The token-less row the plugin path needs now inserts.
    sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, tracked_state,
            created_at, updated_at
         ) VALUES ('state-plugin-0186', ?1, ?2, NULL, 'imported', ?3, ?3)",
    )
    .bind(format!("download:{plugin_download}"))
    .bind(plugin_download)
    .bind(now)
    .execute(&pool)
    .await
    .expect("0186 must admit a token-less canonical identity state");

    // canonical_download_id stays mandatory.
    let null_canonical = sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, tracked_state,
            created_at, updated_at
         ) VALUES ('state-null-0186', 'download:null-0186', NULL, 'legacy', 'imported', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        null_canonical.is_err(),
        "canonical download id must remain non-null"
    );

    // identity_key uniqueness still holds for the canonical-derived keys.
    let duplicate_key = sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, tracked_state,
            created_at, updated_at
         ) VALUES ('state-duplicate-0186', ?1, ?2, NULL, 'failed', ?3, ?3)",
    )
    .bind(format!("download:{plugin_download}"))
    .bind(plugin_download)
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        duplicate_key.is_err(),
        "identity_key must stay unique for token-less rows"
    );

    let foreign_key_violations = sqlx::query("PRAGMA foreign_key_check")
        .fetch_all(&pool)
        .await
        .expect("foreign-key check should run");
    assert!(
        foreign_key_violations.is_empty(),
        "0186 foreign keys must validate the fixture rows"
    );
    let orphan_canonical = sqlx::query(
        "INSERT INTO download_identity_states (
            id, identity_key, canonical_download_id, download_id, tracked_state,
            created_at, updated_at
         ) VALUES ('state-orphan-0186', 'download:orphan-0186', 'missing-download', NULL,
                   'imported', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await;
    assert!(
        orphan_canonical.is_err(),
        "the new canonical foreign key must reject an unknown downloads(id)"
    );

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0186 rerun should be skipped by the manifest ledger");
    assert_eq!(
        sqlx::query_scalar::<_, i64>(
            "SELECT COUNT(*) FROM _sqlx_migrations WHERE version = 186 AND success = 1",
        )
        .fetch_one(&pool)
        .await
        .expect("0186 migration ledger should load"),
        1
    );

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0201_compacts_discovery_payloads_and_rekeys_recommendation_cards() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0201_discovery_storage_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("migration test database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(200), true)
        .await
        .expect("0200 fixture schema should install");

    sqlx::query(
        "INSERT INTO discovery_sync_runs (
            id, kind, status, trigger_source, region, language,
            raw_ack_json, created_at, updated_at
         ) VALUES (
            'acked-run', 'context_snapshot', 'complete', 'test', 'US', 'eng',
            '{\"status\":\"ACKNOWLEDGED\"}',
            '2026-08-01T00:00:00Z', '2026-08-02T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("legacy sync run should insert");
    sqlx::query(
        "INSERT INTO titles (
            id, library_id, name, name_normalized, facet, root_folder_id, created_at
         ) VALUES (
            'source-title', 'movie_default_library', 'Source', 'source', 'movie',
            'canonical_root_for_movie_default_library', '2026-08-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("source title should insert");
    sqlx::query(
        "INSERT INTO discovery_titles (
            id, target_key, target_key_norm, language, target_kind,
            display_title, created_at, updated_at
         ) VALUES (
            'legacy-card', 'tmdb:movie:10', 'tmdb:movie:10', 'eng', 'movie',
            'Legacy Card', '2026-08-01T00:00:00Z', '2026-08-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("legacy discovery title should insert");
    sqlx::query(
        "INSERT INTO title_more_like_this_items (
            source_title_id, discovery_title_id, sort_index, created_at, updated_at
         ) VALUES (
            'source-title', 'legacy-card', 0,
            '2026-08-01T00:00:00Z', '2026-08-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("legacy recommendation edge should insert");

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0201 should apply");

    let acknowledged_at: Option<String> = sqlx::query_scalar(
        "SELECT acknowledged_at FROM discovery_sync_runs WHERE id = 'acked-run'",
    )
    .fetch_one(&pool)
    .await
    .expect("acknowledgement timestamp should load");
    assert_eq!(acknowledged_at.as_deref(), Some("2026-08-02T00:00:00Z"));

    let columns = sqlx::query("PRAGMA table_info(discovery_sync_runs)")
        .fetch_all(&pool)
        .await
        .expect("sync-run columns should load")
        .into_iter()
        .map(|row| row.get::<String, _>("name"))
        .collect::<HashSet<_>>();
    assert!(columns.contains("acknowledged_at"));
    for removed in [
        "raw_submit_json",
        "raw_changes_json",
        "raw_final_status_json",
        "raw_ack_json",
    ] {
        assert!(!columns.contains(removed), "{removed} should be removed");
    }

    let card: (i64, Option<Vec<u8>>) = sqlx::query_as(
        "SELECT payload_version, payload_blob
         FROM title_recommendation_cards
         WHERE discovery_title_id = 'legacy-card'",
    )
    .fetch_one(&pool)
    .await
    .expect("recommendation card placeholder should load");
    assert_eq!(card, (1, None));
    let recommendation_fk: String = sqlx::query_scalar(
        "SELECT \"table\"
         FROM pragma_foreign_key_list('title_more_like_this_items')
         WHERE \"from\" = 'discovery_title_id'",
    )
    .fetch_one(&pool)
    .await
    .expect("recommendation foreign key should load");
    assert_eq!(recommendation_fk, "title_recommendation_cards");
    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&pool)
        .await
        .expect("integrity check should run");
    assert_eq!(integrity, "ok");

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0201_postgres_uses_native_payload_and_timestamp_types() -> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0201_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to create postgres schema: {error}"))
        })?;
    let mut schema_url = url::Url::parse(&raw_url)
        .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
    schema_url
        .query_pairs_mut()
        .append_pair("options", &format!("-csearch_path={schema}"));
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(schema_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 200).await?;
        sqlx::query(
            "INSERT INTO discovery_sync_runs (
                id, kind, status, trigger_source, region, language,
                raw_ack_json, created_at, updated_at
             ) VALUES (
                'acked-run', 'context_snapshot', 'complete', 'test', 'US', 'eng',
                '{\"status\":\"ACKNOWLEDGED\"}'::jsonb,
                '2026-08-01T00:00:00Z'::timestamptz,
                '2026-08-02T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id, created_at
             ) VALUES (
                'source-title', 'movie_default_library', 'Source', 'source', 'movie',
                'canonical_root_for_movie_default_library',
                '2026-08-01T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO discovery_titles (
                id, target_key, target_key_norm, language, target_kind,
                display_title, created_at, updated_at
             ) VALUES (
                'legacy-card', 'tmdb:movie:10', 'tmdb:movie:10', 'eng', 'movie',
                'Legacy Card', '2026-08-01T00:00:00Z'::timestamptz,
                '2026-08-01T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO title_more_like_this_items (
                source_title_id, discovery_title_id, sort_index, created_at, updated_at
             ) VALUES (
                'source-title', 'legacy-card', 0,
                '2026-08-01T00:00:00Z'::timestamptz,
                '2026-08-01T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

        let services = crate::PostgresServices::new_with_mode(
            schema_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        let acknowledged_at: chrono::DateTime<chrono::Utc> = sqlx::query_scalar(
            "SELECT acknowledged_at FROM discovery_sync_runs WHERE id = 'acked-run'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(acknowledged_at.to_rfc3339(), "2026-08-02T00:00:00+00:00");

        let card: (i32, Option<Vec<u8>>) = sqlx::query_as(
            "SELECT payload_version, payload_blob
             FROM title_recommendation_cards
             WHERE discovery_title_id = 'legacy-card'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(card, (1, None));

        let column_types: Vec<(String, String)> = sqlx::query_as(
            "SELECT column_name, data_type
             FROM information_schema.columns
             WHERE table_schema = current_schema()
               AND table_name IN ('title_recommendation_cards', 'discovery_sync_runs')
               AND column_name IN ('payload_blob', 'acknowledged_at')
             ORDER BY column_name",
        )
        .fetch_all(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(
            column_types,
            vec![
                (
                    "acknowledged_at".to_string(),
                    "timestamp with time zone".to_string()
                ),
                ("payload_blob".to_string(), "bytea".to_string()),
            ]
        );

        let raw_columns: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM information_schema.columns
             WHERE table_schema = current_schema()
               AND table_name = 'discovery_sync_runs'
               AND column_name IN (
                   'raw_submit_json', 'raw_changes_json',
                   'raw_final_status_json', 'raw_ack_json'
               )",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(raw_columns, 0);

        let recommendation_fk: String = sqlx::query_scalar(
            "SELECT ccu.table_name
             FROM information_schema.table_constraints tc
             JOIN information_schema.constraint_column_usage ccu
               ON ccu.constraint_schema = tc.constraint_schema
              AND ccu.constraint_name = tc.constraint_name
             WHERE tc.table_schema = current_schema()
               AND tc.table_name = 'title_more_like_this_items'
               AND tc.constraint_type = 'FOREIGN KEY'
               AND ccu.column_name = 'discovery_title_id'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(recommendation_fk, "title_recommendation_cards");
        Ok(())
    }
    .await;

    drop(pool);
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

#[tokio::test]
async fn migrations_0202_and_0203_bind_factor_state_and_session_epochs() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0202_0203_factor_state_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("migration test database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(201), true)
        .await
        .expect("0201 fixture schema should install");

    sqlx::query(
        "INSERT INTO users (id, username, status, created_at, updated_at)
         VALUES ('00000000000000000000000000000001', 'factor-state-user', 'active',
                 '2026-08-01T00:00:00Z', '2026-08-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("legacy credential owner should insert");

    sqlx::query(
        "INSERT INTO totp_credentials (
            id, user_id, secret_base32, algorithm, digits, period_seconds,
            created_at, updated_at
         ) VALUES (
            'credential', '00000000000000000000000000000001', 'JBSWY3DPEHPK3PXP',
            'SHA1', 6, 30, '2026-08-01T00:00:00Z', '2026-08-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("legacy TOTP credential should insert");
    for (id, expires_at) in [
        ("expired-challenge", "2000-01-01T00:00:00Z"),
        ("stale-challenge", "2999-01-01T00:00:00Z"),
        ("newest-challenge", "2999-06-01T00:00:00Z"),
    ] {
        sqlx::query(
            "INSERT INTO totp_enrollment_challenges (
                id, user_id, secret_base32, algorithm, digits, period_seconds,
                created_at, expires_at
             ) VALUES (
                $1, '00000000000000000000000000000001', 'JBSWY3DPEHPK3PXP',
                'SHA1', 6, 30, '2026-08-01T00:00:00Z', $2
             )",
        )
        .bind(id)
        .bind(expires_at)
        .execute(&pool)
        .await
        .expect("legacy enrollment challenge should insert");
    }
    sqlx::query(
        "INSERT INTO oauth_authorization_codes (
            id, code_hash, client_id, user_id, redirect_uri, scope,
            code_challenge, code_challenge_method, created_at, expires_at
         ) VALUES (
            'stale-code', 'stale-hash', 'client', '00000000000000000000000000000001',
            'https://client.test/callback', 'profile', 'challenge', 'S256',
            '2026-08-01T00:00:00Z', '2999-01-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("pre-epoch authorization code should insert");

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0202 and 0203 should apply");

    let credential: (Option<String>, i64) = sqlx::query_as(
        "SELECT attempt_window_started_at, attempt_count
         FROM totp_credentials WHERE id = 'credential'",
    )
    .fetch_one(&pool)
    .await
    .expect("credential attempt state should load");
    assert_eq!(credential, (None, 0));

    let challenge_ids: Vec<String> =
        sqlx::query_scalar("SELECT id FROM totp_enrollment_challenges")
            .fetch_all(&pool)
            .await
            .expect("surviving enrollment challenges should load");
    assert_eq!(challenge_ids, vec!["newest-challenge".to_string()]);
    let unique_index: i64 = sqlx::query_scalar(
        "SELECT COUNT(*)
         FROM pragma_index_list('totp_enrollment_challenges')
         WHERE name = 'totp_enrollment_challenges_one_active_per_user'
           AND \"unique\" = 1",
    )
    .fetch_one(&pool)
    .await
    .expect("one-active-per-user index should load");
    assert_eq!(unique_index, 1);

    for table in ["totp_enrollment_challenges", "webauthn_challenges"] {
        let has_session_version: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM pragma_table_info($1)
             WHERE name = 'auth_session_version'",
        )
        .bind(table)
        .fetch_one(&pool)
        .await
        .expect("challenge session-version column should load");
        assert_eq!(has_session_version, 1, "{table} should carry the epoch");
    }

    let remaining_codes: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM oauth_authorization_codes")
        .fetch_one(&pool)
        .await
        .expect("authorization code count should load");
    assert_eq!(remaining_codes, 0);
    sqlx::query(
        "INSERT INTO oauth_authorization_codes (
            id, code_hash, client_id, user_id, redirect_uri, scope,
            code_challenge, code_challenge_method, created_at, expires_at
         ) VALUES (
            'epochless-code', 'epochless-hash', 'client',
            '00000000000000000000000000000001', 'https://client.test/callback',
            'profile', 'challenge', 'S256',
            '2026-08-01T00:00:00Z', '2999-01-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("epoch column default should admit legacy-shaped inserts");
    let default_epoch: String = sqlx::query_scalar(
        "SELECT auth_session_version FROM oauth_authorization_codes
         WHERE id = 'epochless-code'",
    )
    .fetch_one(&pool)
    .await
    .expect("defaulted epoch should load");
    assert_eq!(default_epoch, "");

    let integrity: String = sqlx::query_scalar("PRAGMA integrity_check")
        .fetch_one(&pool)
        .await
        .expect("integrity check should run");
    assert_eq!(integrity, "ok");

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migrations_0202_and_0203_postgres_bind_factor_state_and_session_epochs() -> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0202_0203_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to create postgres schema: {error}"))
        })?;
    let mut schema_url = url::Url::parse(&raw_url)
        .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
    schema_url
        .query_pairs_mut()
        .append_pair("options", &format!("-csearch_path={schema}"));
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(schema_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 201).await?;
        for (id, expires_at) in [
            ("expired-challenge", "2000-01-01T00:00:00Z"),
            ("stale-challenge", "2999-01-01T00:00:00Z"),
            ("newest-challenge", "2999-06-01T00:00:00Z"),
        ] {
            sqlx::query(
                "INSERT INTO totp_enrollment_challenges (
                    id, user_id, secret_base32, algorithm, digits, period_seconds,
                    created_at, expires_at
                 ) VALUES (
                    $1, '00000000000000000000000000000001', 'JBSWY3DPEHPK3PXP',
                    'SHA1', 6, 30, '2026-08-01T00:00:00Z'::timestamptz,
                    $2::timestamptz
                 )",
            )
            .bind(id)
            .bind(expires_at)
            .execute(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        }
        sqlx::query(
            "INSERT INTO oauth_authorization_codes (
                id, code_hash, client_id, user_id, redirect_uri, scope,
                code_challenge, code_challenge_method, created_at, expires_at
             ) VALUES (
                'stale-code', 'stale-hash', 'client',
                '00000000000000000000000000000001', 'https://client.test/callback',
                'profile', 'challenge', 'S256',
                '2026-08-01T00:00:00Z'::timestamptz, '2999-01-01T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

        let services = crate::PostgresServices::new_with_mode(
            schema_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        let challenge_ids: Vec<String> =
            sqlx::query_scalar("SELECT id FROM totp_enrollment_challenges")
                .fetch_all(&pool)
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(challenge_ids, vec!["newest-challenge".to_string()]);
        // pg_indexes may render another test schema's index before filtering
        // its namespace. Resolve our OIDs first and inspect typed catalog flags.
        let unique_index: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM pg_catalog.pg_index
             WHERE indexrelid = to_regclass(format('%I.%I', current_schema(),
                       'totp_enrollment_challenges_one_active_per_user'))
               AND indrelid = to_regclass(format('%I.%I', current_schema(),
                       'totp_enrollment_challenges'))
               AND indisunique AND indisvalid AND indisready",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(unique_index, 1);

        let epoch_column: (String, Option<String>) = sqlx::query_as(
            "SELECT is_nullable, column_default
             FROM information_schema.columns
             WHERE table_schema = current_schema()
               AND table_name = 'oauth_authorization_codes'
               AND column_name = 'auth_session_version'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(epoch_column.0, "NO");
        assert_eq!(epoch_column.1.as_deref(), Some("''::text"));

        let remaining_codes: i64 =
            sqlx::query_scalar("SELECT COUNT(*) FROM oauth_authorization_codes")
                .fetch_one(&pool)
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(remaining_codes, 0);
        sqlx::query(
            "INSERT INTO oauth_authorization_codes (
                id, code_hash, client_id, user_id, redirect_uri, scope,
                code_challenge, code_challenge_method, created_at, expires_at
             ) VALUES (
                'epochless-code', 'epochless-hash', 'client',
                '00000000000000000000000000000001', 'https://client.test/callback',
                'profile', 'challenge', 'S256',
                '2026-08-01T00:00:00Z'::timestamptz, '2999-01-01T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let default_epoch: String = sqlx::query_scalar(
            "SELECT auth_session_version FROM oauth_authorization_codes
             WHERE id = 'epochless-code'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(default_epoch, "");

        let attempt_state_columns: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM information_schema.columns
             WHERE table_schema = current_schema()
               AND table_name = 'totp_credentials'
               AND column_name IN ('attempt_window_started_at', 'attempt_count')",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(attempt_state_columns, 2);
        let challenge_epoch_columns: i64 = sqlx::query_scalar(
            "SELECT COUNT(*)
             FROM information_schema.columns
             WHERE table_schema = current_schema()
               AND table_name IN ('totp_enrollment_challenges', 'webauthn_challenges')
               AND column_name = 'auth_session_version'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(challenge_epoch_columns, 2);
        Ok(())
    }
    .await;

    drop(pool);
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

#[tokio::test]
async fn migration_0186_postgres_relaxes_the_token_check_and_adds_the_canonical_foreign_key()
-> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0186_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to create postgres schema: {error}"))
        })?;
    let mut schema_url = url::Url::parse(&raw_url)
        .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
    schema_url
        .query_pairs_mut()
        .append_pair("options", &format!("-csearch_path={schema}"));
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(schema_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 185).await?;
        let now = "2026-08-25T12:00:00Z";
        let token_download = "00000000-0000-4000-8000-000000000101";
        let plugin_download = "00000000-0000-4000-8000-000000000102";
        sqlx::query(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ($1, 'scryer_submission', ($3::text)::timestamptz),
                    ($2, 'scryer_submission', ($3::text)::timestamptz)",
        )
        .bind(token_download)
        .bind(plugin_download)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let token_identity_key = format!("download:{token_download}");
        sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, tracked_state,
                created_at, updated_at
             ) VALUES ('pg-state-token-0186', $1, $2, 'legacy-token-0186', 'imported',
                       ($3::text)::timestamptz, ($3::text)::timestamptz)",
        )
        .bind(&token_identity_key)
        .bind(token_download)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        let pre_upgrade_token_less = sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, tracked_state,
                created_at, updated_at
             ) VALUES ('pg-state-plugin-0186', $1, $2, NULL, 'imported',
                       ($3::text)::timestamptz, ($3::text)::timestamptz)",
        )
        .bind(format!("download:{plugin_download}"))
        .bind(plugin_download)
        .bind(now)
        .execute(&pool)
        .await;
        assert!(
            pre_upgrade_token_less.is_err(),
            "the pre-0186 schema must still require the legacy wire token"
        );

        let services = crate::PostgresServices::new_with_mode(
            schema_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        let preserved_key: String = sqlx::query_scalar(
            "SELECT identity_key FROM download_identity_states WHERE id = 'pg-state-token-0186'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(preserved_key, token_identity_key);

        sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, tracked_state,
                created_at, updated_at
             ) VALUES ('pg-state-plugin-0186', $1, $2, NULL, 'imported',
                       ($3::text)::timestamptz, ($3::text)::timestamptz)",
        )
        .bind(format!("download:{plugin_download}"))
        .bind(plugin_download)
        .bind(now)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;

        let null_canonical = sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, tracked_state,
                created_at, updated_at
             ) VALUES ('pg-state-null-0186', 'download:pg-null-0186', NULL, 'legacy', 'imported',
                       ($1::text)::timestamptz, ($1::text)::timestamptz)",
        )
        .bind(now)
        .execute(&pool)
        .await;
        assert!(
            null_canonical.is_err(),
            "canonical download id must remain non-null"
        );

        let orphan_canonical = sqlx::query(
            "INSERT INTO download_identity_states (
                id, identity_key, canonical_download_id, download_id, tracked_state,
                created_at, updated_at
             ) VALUES ('pg-state-orphan-0186', 'download:pg-orphan-0186', 'missing-download', NULL,
                       'imported', ($1::text)::timestamptz, ($1::text)::timestamptz)",
        )
        .bind(now)
        .execute(&pool)
        .await;
        assert!(
            orphan_canonical.is_err(),
            "the new canonical foreign key must reject an unknown downloads(id)"
        );
        Ok(())
    }
    .await;

    drop(pool);
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

#[tokio::test]
async fn migration_0219_makes_proxies_first_class_and_preserves_solver_rows() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    // The pre-0220 shape, verbatim from the 0198 baseline: the proxy table, the
    // indexer column that names it, and the download-client table that does not
    // know about proxies at all yet.
    sqlx::raw_sql(
        "CREATE TABLE indexer_proxy_configs (
             id TEXT PRIMARY KEY NOT NULL,
             name TEXT NOT NULL,
             provider_type TEXT NOT NULL,
             protocol TEXT NOT NULL,
             base_url TEXT NOT NULL,
             request_timeout_seconds INTEGER NOT NULL DEFAULT 60,
             is_enabled INTEGER NOT NULL DEFAULT 1,
             last_health_status TEXT,
             last_error_message TEXT,
             last_error_at TEXT,
             created_at TEXT NOT NULL DEFAULT (datetime('now')),
             updated_at TEXT NOT NULL DEFAULT (datetime('now'))
         );
         CREATE INDEX idx_indexer_proxy_configs_provider_type
             ON indexer_proxy_configs(provider_type);
         CREATE TABLE indexers(
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             provider_type TEXT NOT NULL,
             base_url TEXT NOT NULL,
             is_enabled INTEGER NOT NULL DEFAULT 1,
             created_at TEXT NOT NULL,
             updated_at TEXT NOT NULL,
             indexer_proxy_config_id TEXT
         );
         CREATE INDEX idx_indexers_indexer_proxy_config_id
             ON indexers(indexer_proxy_config_id);
         CREATE TABLE download_clients(
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             client_type TEXT NOT NULL,
             is_enabled INTEGER NOT NULL DEFAULT 1,
             status TEXT NOT NULL DEFAULT 'idle',
             created_at TEXT NOT NULL,
             updated_at TEXT NOT NULL
         );
         INSERT INTO indexer_proxy_configs (
             id, name, provider_type, protocol, base_url, request_timeout_seconds,
             is_enabled, last_health_status, last_error_message, last_error_at,
             created_at, updated_at
         ) VALUES (
             'solver-1', 'Trawl', 'trawl', 'request_solution_v1', 'http://trawl:8191',
             45, 1, 'healthy', NULL, NULL, '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z'
         );
         INSERT INTO indexers (
             id, name, provider_type, base_url, is_enabled, created_at, updated_at,
             indexer_proxy_config_id
         ) VALUES (
             'indexer-1', 'Nab', 'newznab', 'https://nab.test', 1,
             '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z', 'solver-1'
         );
         INSERT INTO download_clients (
             id, name, client_type, is_enabled, status, created_at, updated_at
         ) VALUES (
             'client-1', 'Seedbox SAB', 'sabnzbd', 1, 'idle',
             '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z'
         );",
    )
    .execute(&pool)
    .await
    .expect("initialize pre-0219 schema");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0219_first_class_proxies.sql"),
    )
    .await;

    let solver: (
        String,
        Option<String>,
        i64,
        i64,
        Option<String>,
        Option<String>,
        i64,
    ) = sqlx::query_as(
        "SELECT provider_type, protocol, request_timeout_seconds, is_enabled,
                    username_encrypted, password_encrypted, remote_dns
               FROM proxy_configs
              WHERE id = 'solver-1'",
    )
    .fetch_one(&pool)
    .await
    .expect("the existing solver row must survive the rename and rebuild");
    assert_eq!(
        solver,
        (
            "trawl".into(),
            Some("request_solution_v1".into()),
            45,
            1,
            None,
            None,
            0,
        )
    );

    // The tunnel columns exist and default to unset on every carried-over row.
    let tunnel_columns: (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    ) = sqlx::query_as(
        "SELECT private_key_encrypted, private_key_passphrase_encrypted,
                        host_key_fingerprint, host_key_pinned_at
                   FROM proxy_configs
                  WHERE id = 'solver-1'",
    )
    .fetch_one(&pool)
    .await
    .expect("the tunnel columns must exist");
    assert_eq!(tunnel_columns, (None, None, None, None));

    // The assignment survives under the renamed column.
    let assigned: Option<String> =
        sqlx::query_scalar("SELECT proxy_config_id FROM indexers WHERE id = 'indexer-1'")
            .fetch_one(&pool)
            .await
            .expect("the indexer assignment must be readable under the new column name");
    assert_eq!(assigned.as_deref(), Some("solver-1"));

    // The second consumer family gains its column, unassigned.
    let client_proxy: Option<String> =
        sqlx::query_scalar("SELECT proxy_config_id FROM download_clients WHERE id = 'client-1'")
            .fetch_one(&pool)
            .await
            .expect("download clients must gain the assignment column");
    assert_eq!(client_proxy, None);

    // The point of the rebuild: a transport row with no protocol is now legal.
    sqlx::query(
        "INSERT INTO proxy_configs (
             id, name, provider_type, protocol, base_url, request_timeout_seconds,
             is_enabled, username_encrypted, password_encrypted, remote_dns,
             created_at, updated_at
         ) VALUES (
             'socks-1', 'Gateway', 'socks5', NULL, 'socks5://gateway:1080', 30,
             1, 'enc:user', 'enc:pass', 1, '2026-02-01T00:00:00Z', '2026-02-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("a transport proxy stores no solver protocol");

    // And a tunnel row round-trips its key material and pin.
    sqlx::query(
        "INSERT INTO proxy_configs (
             id, name, provider_type, protocol, base_url, request_timeout_seconds,
             is_enabled, username_encrypted, private_key_encrypted,
             private_key_passphrase_encrypted, host_key_fingerprint, host_key_pinned_at,
             created_at, updated_at
         ) VALUES (
             'tunnel-1', 'Seedbox', 'ssh_tunnel', NULL, 'ssh://seedbox.test:22', 30,
             1, 'enc:user', 'enc:key', 'enc:phrase', 'SHA256:abc',
             '2026-03-01T00:00:00Z', '2026-03-01T00:00:00Z', '2026-03-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("a tunnel proxy stores key material and a pinned host key");

    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master
          WHERE type = 'index' AND name IN (
              'idx_proxy_configs_provider_type',
              'idx_indexers_proxy_config_id',
              'idx_indexer_proxy_configs_provider_type',
              'idx_indexers_indexer_proxy_config_id'
          )
          ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .expect("read index catalog");
    assert_eq!(
        indexes,
        vec![
            "idx_indexers_proxy_config_id".to_string(),
            "idx_proxy_configs_provider_type".to_string(),
        ],
        "both indexes must come back under the new names and neither old name may survive"
    );

    let old_table: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master
          WHERE type = 'table' AND name = 'indexer_proxy_configs'",
    )
    .fetch_one(&pool)
    .await
    .expect("read table catalog");
    assert_eq!(old_table, 0, "the old table must be gone");
}

#[tokio::test]
async fn migration_0220_adds_the_wireguard_columns_without_disturbing_existing_rows() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    // The post-0219 shape, verbatim from that migration, plus one SSH tunnel
    // row: 0220 must leave it exactly as it found it.
    sqlx::raw_sql(
        "CREATE TABLE proxy_configs (
             id TEXT PRIMARY KEY NOT NULL,
             name TEXT NOT NULL,
             provider_type TEXT NOT NULL,
             protocol TEXT,
             base_url TEXT NOT NULL,
             request_timeout_seconds INTEGER NOT NULL DEFAULT 60,
             is_enabled INTEGER NOT NULL DEFAULT 1,
             username_encrypted TEXT,
             password_encrypted TEXT,
             remote_dns INTEGER NOT NULL DEFAULT 0,
             private_key_encrypted TEXT,
             private_key_passphrase_encrypted TEXT,
             host_key_fingerprint TEXT,
             host_key_pinned_at TEXT,
             last_health_status TEXT,
             last_error_message TEXT,
             last_error_at TEXT,
             created_at TEXT NOT NULL DEFAULT (datetime('now')),
             updated_at TEXT NOT NULL DEFAULT (datetime('now'))
         );
         CREATE INDEX idx_proxy_configs_provider_type
             ON proxy_configs(provider_type);
         INSERT INTO proxy_configs (
             id, name, provider_type, protocol, base_url, request_timeout_seconds,
             is_enabled, username_encrypted, private_key_encrypted,
             host_key_fingerprint, host_key_pinned_at, created_at, updated_at
         ) VALUES (
             'tunnel-ssh', 'Seedbox', 'ssh_tunnel', NULL, 'ssh://seedbox.test:22', 30,
             1, 'enc:user', 'enc:key', 'SHA256:abc', '2026-03-01T00:00:00Z',
             '2026-03-01T00:00:00Z', '2026-03-01T00:00:00Z'
         );",
    )
    .execute(&pool)
    .await
    .expect("initialize post-0219 schema");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0220_wireguard_proxies.sql"),
    )
    .await;

    // The carried-over SSH row keeps its own columns and gains the new ones
    // unset. WireGuard adds fields; it takes nothing away.
    type MigratedSshProxyRow = (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<i64>,
        Option<i64>,
    );
    let existing: MigratedSshProxyRow = sqlx::query_as(
        "SELECT host_key_fingerprint, peer_public_key, preshared_key_encrypted,
                tunnel_public_key, tunnel_addresses, tunnel_dns_servers,
                private_key_encrypted, tunnel_mtu, tunnel_keepalive_seconds
           FROM proxy_configs
          WHERE id = 'tunnel-ssh'",
    )
    .fetch_one(&pool)
    .await
    .expect("the SSH tunnel row must survive with the new columns unset");
    assert_eq!(
        existing,
        (
            "SHA256:abc".into(),
            None,
            None,
            None,
            None,
            None,
            Some("enc:key".to_string()),
            None,
            None,
        )
    );

    // And a WireGuard row round-trips everything the family needs: no
    // username, no passphrase, no host key — a peer key, our derived public
    // key, the address and DNS lists, and the two link settings.
    sqlx::query(
        "INSERT INTO proxy_configs (
             id, name, provider_type, protocol, base_url, request_timeout_seconds,
             is_enabled, private_key_encrypted, peer_public_key,
             preshared_key_encrypted, tunnel_public_key, tunnel_addresses,
             tunnel_dns_servers, tunnel_mtu, tunnel_keepalive_seconds,
             created_at, updated_at
         ) VALUES (
             'tunnel-wg', 'VPN', 'wireguard', NULL, 'wireguard://vpn.test:51820', 30,
             1, 'enc:privkey', 'cGVlcg==', 'enc:psk', 'b3Vycw==',
             '10.6.0.2/32,fd00::2/128', '10.6.0.1,fd00::1', 1420, 0,
             '2026-04-01T00:00:00Z', '2026-04-01T00:00:00Z'
         )",
    )
    .execute(&pool)
    .await
    .expect("a WireGuard proxy stores its keys, addresses and link settings");

    type StoredWireguardProxyRow = (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<i64>,
        Option<i64>,
        Option<String>,
        Option<String>,
    );
    let stored: StoredWireguardProxyRow = sqlx::query_as(
        "SELECT peer_public_key, preshared_key_encrypted, tunnel_public_key,
                tunnel_addresses, tunnel_dns_servers, tunnel_mtu,
                tunnel_keepalive_seconds, username_encrypted, host_key_fingerprint
           FROM proxy_configs
          WHERE id = 'tunnel-wg'",
    )
    .fetch_one(&pool)
    .await
    .expect("the WireGuard row must read back");
    assert_eq!(
        stored,
        (
            Some("cGVlcg==".to_string()),
            Some("enc:psk".to_string()),
            Some("b3Vycw==".to_string()),
            Some("10.6.0.2/32,fd00::2/128".to_string()),
            Some("10.6.0.1,fd00::1".to_string()),
            Some(1420),
            // A stored 0 keepalive is "switched off", not "unset" — the two
            // have to stay distinguishable at the column.
            Some(0),
            None,
            None,
        )
    );

    // 0219's index is untouched: 0220 only adds columns.
    let index: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master
          WHERE type = 'index' AND name = 'idx_proxy_configs_provider_type'",
    )
    .fetch_one(&pool)
    .await
    .expect("read index catalog");
    assert_eq!(index, 1);
}

#[tokio::test]
async fn migration_0206_rebuilds_media_requests_without_losing_child_rows() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0206_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("0205 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(205), true)
        .await
        .expect("fresh 0205 fixture should apply");

    let now = "2026-09-03T12:00:00Z";
    sqlx::query(
        "INSERT INTO libraries (id, facet, name, slug, is_default, created_at, updated_at)
         VALUES ('library-0206', 'series', 'Series 0206', 'series-0206', 0, ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("0205 library should insert");
    sqlx::query(
        "INSERT INTO users (id, username, status, created_at, updated_at)
         VALUES ('user-0206', 'requester-0206', 'active', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("0205 user should insert");
    sqlx::query(
        "INSERT INTO media_requests (
            id, library_id, facet, status, identity_fingerprint, title,
            requested_monitor_type, created_by_user_id, created_at, updated_at
         ) VALUES ('request-0206', 'library-0206', 'series', 'pending', 'fingerprint-0206',
                   'Advanced Show', 'allepisodes', 'user-0206', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("0205 media request should insert");
    sqlx::query(
        "INSERT INTO media_request_external_ids (request_id, library_id, source, external_id, created_at)
         VALUES ('request-0206', 'library-0206', 'tvdb', '424242', ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("0205 request external id should insert");
    sqlx::query(
        "INSERT INTO media_request_requesters (request_id, user_id, requested_at)
         VALUES ('request-0206', 'user-0206', ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("0205 request requester should insert");

    // The pre-0206 CHECK enumerates the legacy monitor types, which is exactly
    // why the table has to be rebuilt.
    assert!(
        sqlx::query("UPDATE media_requests SET requested_monitor_type = 'advanced' WHERE id = 'request-0206'")
            .execute(&pool)
            .await
            .is_err(),
        "0205 should reject the advanced monitor type"
    );

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0206 upgrade should apply");

    assert_eq!(
        sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM media_requests")
            .fetch_one(&pool)
            .await
            .expect("rebuilt request count should load"),
        1
    );
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT external_id FROM media_request_external_ids WHERE request_id = 'request-0206'",
        )
        .fetch_one(&pool)
        .await
        .expect("child external id should survive the rebuild"),
        "424242"
    );
    assert_eq!(
        sqlx::query_scalar::<_, String>(
            "SELECT user_id FROM media_request_requesters WHERE request_id = 'request-0206'",
        )
        .fetch_one(&pool)
        .await
        .expect("child requester should survive the rebuild"),
        "user-0206"
    );

    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master
          WHERE type = 'index' AND tbl_name = 'media_requests' AND name NOT LIKE 'sqlite_%'
          ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .expect("rebuilt indexes should load");
    assert_eq!(
        indexes,
        vec![
            "idx_media_requests_created_title".to_string(),
            "idx_media_requests_fingerprint_created".to_string(),
            "idx_media_requests_library_facet_status".to_string(),
            "idx_media_requests_requester_created".to_string(),
            "idx_media_requests_status_created".to_string(),
            "idx_media_requests_status_updated".to_string(),
            "idx_media_requests_updated_order".to_string(),
        ]
    );
    let leftovers: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master WHERE type = 'table' AND name LIKE '%0206%' ORDER BY name",
    )
    .fetch_all(&pool)
    .await
    .expect("leftover table scan should run");
    assert!(
        leftovers.is_empty(),
        "the rebuild should leave no scratch tables behind, found {leftovers:?}"
    );

    sqlx::query(
        "UPDATE media_requests SET requested_monitor_type = 'advanced' WHERE id = 'request-0206'",
    )
    .execute(&pool)
    .await
    .expect("0206 should accept the advanced monitor type");
    sqlx::query(
        "INSERT INTO monitor_selections (
            owner_kind, owner_id, entry_kind, entry_key, label, external_ids_json,
            created_at, updated_at
         ) VALUES ('media_request', 'request-0206', 'season', '2', NULL, '[]', ?1, ?1)",
    )
    .bind(now)
    .execute(&pool)
    .await
    .expect("monitor selection row should insert");
    assert!(
        sqlx::query(
            "INSERT INTO monitor_selections (
                owner_kind, owner_id, entry_kind, entry_key, label, external_ids_json,
                created_at, updated_at
             ) VALUES ('bogus', 'request-0206', 'season', '3', NULL, '[]', ?1, ?1)",
        )
        .bind(now)
        .execute(&pool)
        .await
        .is_err(),
        "monitor_selections should reject an unknown owner kind"
    );

    drop(pool);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn migration_0221_creates_the_tag_registry_and_adopts_the_labels_already_in_the_bags() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    // Only the columns the hook reads and writes. Three shapes matter: a clean
    // user label, a reserved settings entry that must never be registered, and
    // a label whose stored spelling does not match its normalized form.
    sqlx::raw_sql(
        "CREATE TABLE titles (
             id TEXT PRIMARY KEY NOT NULL,
             name TEXT NOT NULL,
             tags TEXT NOT NULL DEFAULT '[]'
         );
         INSERT INTO titles (id, name, tags) VALUES
             ('title-one', 'Alpha', '[\"keep\", \"scryer:monitor-type:all\"]'),
             ('title-two', 'Bravo', '[\"Needs  Review\", \"keep\"]'),
             ('title-three', 'Charlie', '[\"scryer:quality-profile:1080p\"]');
         CREATE TABLE series_movie_links (
             id TEXT PRIMARY KEY NOT NULL,
             series_title_id TEXT NOT NULL
         );
         INSERT INTO series_movie_links (id, series_title_id) VALUES
             ('link-one', 'title-one');
         CREATE TABLE settings_definitions (
             id TEXT PRIMARY KEY NOT NULL,
             scope TEXT NOT NULL,
             key_name TEXT NOT NULL
         );
         CREATE TABLE settings_values (
             id TEXT PRIMARY KEY NOT NULL,
             setting_definition_id TEXT NOT NULL,
             scope TEXT NOT NULL,
             scope_id TEXT,
             value_json TEXT NOT NULL,
             updated_at TEXT NOT NULL
         );
         INSERT INTO settings_definitions (id, scope, key_name) VALUES
             ('delay-profiles', 'system', 'acquisition.delay_profiles');
         INSERT INTO settings_values
             (id, setting_definition_id, scope, scope_id, value_json, updated_at) VALUES
             ('delay-profiles-value', 'delay-profiles', 'system', NULL,
              '[{\"id\":\"review\",\"name\":\"Review\",\"tags\":[\"Needs  Review\",\"keep\"]}]',
              '2026-01-01T00:00:00Z');",
    )
    .execute(&pool)
    .await
    .expect("initialize the pre-0221 shape");

    run_embedded_migration(
        &pool,
        include_str!("../../../scryer/src/db/migrations/0221_title_tag_definitions.sql"),
    )
    .await;

    let mut tx = pool.begin().await.expect("hook transaction should open");
    scryer_infrastructure_datastore::migrations::title_tag_definitions::adopt_existing_title_tag_definitions_sqlite(&mut tx)
        .await
        .expect("adoption hook should run");
    tx.commit().await.expect("hook transaction should commit");

    let labels: Vec<String> =
        sqlx::query_scalar("SELECT label FROM title_tag_definitions ORDER BY label")
            .fetch_all(&pool)
            .await
            .expect("registry should read back");
    assert_eq!(
        labels,
        vec!["keep".to_string(), "needs review".to_string()],
        "only user labels are adopted, and they arrive normalized"
    );

    // Nothing that lives in the reserved namespace is ever a registry row.
    let reserved: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM title_tag_definitions WHERE label LIKE 'scryer:%'",
    )
    .fetch_one(&pool)
    .await
    .expect("read registry");
    assert_eq!(reserved, 0);

    // Membership is by label, so the bag entry that did not match its
    // normalized form was rewritten to match the row that was registered.
    let rewritten: String = sqlx::query_scalar("SELECT tags FROM titles WHERE id = 'title-two'")
        .fetch_one(&pool)
        .await
        .expect("read rewritten bag");
    assert_eq!(rewritten, "[\"needs review\",\"keep\"]");

    let delay_profiles: serde_json::Value = serde_json::from_str(
        &sqlx::query_scalar::<_, String>(
            "SELECT value_json FROM settings_values WHERE id = 'delay-profiles-value'",
        )
        .fetch_one(&pool)
        .await
        .expect("read rewritten delay profiles"),
    )
    .expect("delay profile catalog remains valid JSON");
    assert_eq!(
        delay_profiles[0]["tags"],
        serde_json::json!(["needs review", "keep"]),
        "delay profiles follow the same tag-label rewrite as title bags"
    );

    // A bag that was already clean is left byte-for-byte alone.
    let untouched: String = sqlx::query_scalar("SELECT tags FROM titles WHERE id = 'title-one'")
        .fetch_one(&pool)
        .await
        .expect("read untouched bag");
    assert_eq!(untouched, "[\"keep\", \"scryer:monitor-type:all\"]");

    // Ids are label-derived, so the same catalog on either engine adopts the
    // same rows; re-running the hook is a no-op rather than a duplicate.
    let ids_before: Vec<String> =
        sqlx::query_scalar("SELECT id FROM title_tag_definitions ORDER BY label")
            .fetch_all(&pool)
            .await
            .expect("read ids");
    let mut tx = pool.begin().await.expect("hook transaction should open");
    scryer_infrastructure_datastore::migrations::title_tag_definitions::adopt_existing_title_tag_definitions_sqlite(&mut tx)
        .await
        .expect("adoption hook should be idempotent");
    tx.commit().await.expect("hook transaction should commit");
    let ids_after: Vec<String> =
        sqlx::query_scalar("SELECT id FROM title_tag_definitions ORDER BY label")
            .fetch_all(&pool)
            .await
            .expect("read ids");
    assert_eq!(ids_before, ids_after);

    // Series-movie membership is a second bag on the link row, and an existing
    // link starts empty rather than null: readers decode it with no fallback.
    let link_tags: String =
        sqlx::query_scalar("SELECT tags FROM series_movie_links WHERE id = 'link-one'")
            .fetch_one(&pool)
            .await
            .expect("read series movie link bag");
    assert_eq!(link_tags, "[]");

    // The unique index is what makes the label the join key against the bag.
    let duplicate = sqlx::query(
        "INSERT INTO title_tag_definitions (id, label) VALUES ('tag-duplicate', 'keep')",
    )
    .execute(&pool)
    .await;
    assert!(duplicate.is_err(), "labels must be unique");
}

/// Migration 0242 resolves the legacy client-less rows migration 0179 left
/// behind, because the runtime rule that used to resolve them at read time
/// ("the single configured client of this type") is gone. A row whose type has
/// exactly one configured client is attributed to it; anything ambiguous is
/// ended, so it can never hold a scope again.
#[tokio::test]
async fn migration_0242_attributes_single_client_bindings_and_ends_the_rest() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(
        "CREATE TABLE download_clients (id TEXT PRIMARY KEY, client_type TEXT NOT NULL);
         CREATE TABLE download_client_bindings (
             download_id TEXT PRIMARY KEY,
             client_config_id TEXT,
             client_type_snapshot TEXT,
             client_name_snapshot TEXT,
             native_item_id TEXT,
             created_at TEXT NOT NULL,
             last_seen_at TEXT,
             ended_at TEXT
         );
         CREATE TABLE download_submissions (
             id TEXT PRIMARY KEY,
             download_client_id TEXT NOT NULL DEFAULT '',
             download_client_type TEXT NOT NULL,
             download_client_item_id TEXT
         );
         INSERT INTO download_clients (id, client_type) VALUES
             ('client-nzbget', 'nzbget'),
             ('client-sab-a', 'sabnzbd'),
             ('client-sab-b', 'sabnzbd');
         INSERT INTO download_client_bindings
             (download_id, client_config_id, client_type_snapshot, native_item_id, created_at)
         VALUES
             ('download-single', NULL, 'nzbget', 'job-single', '2026-01-01T00:00:00Z'),
             ('download-ambiguous', '', 'sabnzbd', 'job-ambiguous', '2026-01-01T00:00:00Z'),
             ('download-unconfigured', NULL, 'weaver', 'job-unconfigured', '2026-01-01T00:00:00Z'),
             ('download-attributed', 'client-nzbget', 'nzbget', 'job-attributed', '2026-01-01T00:00:00Z');
         INSERT INTO download_submissions (id, download_client_id, download_client_type, download_client_item_id)
         VALUES
             ('submission-single', '', 'nzbget', 'job-single'),
             ('submission-ambiguous', '', 'sabnzbd', 'job-ambiguous');",
    )
    .execute(&pool)
    .await
    .expect("legacy fixture should initialize");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0242_end_client_less_download_bindings.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0242 should apply");

    let bindings: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT download_id, client_config_id, ended_at FROM download_client_bindings ORDER BY download_id",
    )
    .fetch_all(&pool)
    .await
    .expect("bindings should load");
    let by_id = |wanted: &str| {
        bindings
            .iter()
            .find(|(download_id, _, _)| download_id == wanted)
            .expect("seeded binding")
            .clone()
    };

    let (_, attributed_client, attributed_end) = by_id("download-single");
    assert_eq!(attributed_client.as_deref(), Some("client-nzbget"));
    assert!(
        attributed_end.is_none(),
        "an attributable binding stays active"
    );

    for ambiguous in ["download-ambiguous", "download-unconfigured"] {
        let (_, client, ended_at) = by_id(ambiguous);
        assert!(
            client.as_deref().unwrap_or_default().trim().is_empty(),
            "{ambiguous} cannot be attributed"
        );
        assert!(
            ended_at.is_some(),
            "{ambiguous} must be ended: nothing can ever read it"
        );
    }

    let (_, untouched_client, untouched_end) = by_id("download-attributed");
    assert_eq!(untouched_client.as_deref(), Some("client-nzbget"));
    assert!(
        untouched_end.is_none(),
        "an attributed binding is untouched"
    );

    let submissions: Vec<(String, String)> =
        sqlx::query_as("SELECT id, download_client_id FROM download_submissions ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("submissions should load");
    assert_eq!(
        submissions,
        vec![
            ("submission-ambiguous".to_string(), String::new()),
            ("submission-single".to_string(), "client-nzbget".to_string()),
        ]
    );
}

/// Migration 0253 finishes the canonical downloads a deleted client config
/// left behind.
///
/// `terminal_at` had no writer before this change, so deleting a client ended
/// its bindings and left the downloads live. Re-adding the same physical client
/// gives it a new config id while the client still lists the same native items
/// carrying the old tokens, which the resolver could only report as a conflict
/// — the same row, every poll, forever. The resolver now rebinds an ended
/// binding whose download is still live, so these rows must be marked finished
/// or they would be re-adopted instead.
#[tokio::test]
async fn migration_0253_terminalises_downloads_whose_client_config_is_gone() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(
        "CREATE TABLE download_clients (id TEXT PRIMARY KEY, client_type TEXT NOT NULL);
         CREATE TABLE downloads (
             id TEXT PRIMARY KEY,
             origin TEXT NOT NULL,
             created_at TEXT NOT NULL,
             terminal_at TEXT
         );
         CREATE TABLE download_client_bindings (
             download_id TEXT PRIMARY KEY,
             client_config_id TEXT,
             client_type_snapshot TEXT,
             native_item_id TEXT,
             created_at TEXT NOT NULL,
             ended_at TEXT
         );
         INSERT INTO download_clients (id, client_type) VALUES ('client-live', 'weaver');
         INSERT INTO downloads (id, origin, created_at, terminal_at) VALUES
             ('download-orphan', 'scryer_submission', '2026-01-01T00:00:00Z', NULL),
             ('download-live-client', 'scryer_submission', '2026-01-01T00:00:00Z', NULL),
             ('download-active', 'scryer_submission', '2026-01-01T00:00:00Z', NULL),
             ('download-blank-config', 'scryer_submission', '2026-01-01T00:00:00Z', NULL),
             ('download-already-done', 'scryer_submission', '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z');
         INSERT INTO download_client_bindings
             (download_id, client_config_id, client_type_snapshot, native_item_id, created_at, ended_at)
         VALUES
             -- The load-test shape: ended, and its config no longer exists.
             ('download-orphan', 'client-gone', 'weaver', '10000', '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z'),
             -- Ended, but the config is still configured: the user may re-enable
             -- or re-observe it, so this is not ours to finish.
             ('download-live-client', 'client-live', 'weaver', '10001', '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z'),
             -- Still actively bound: live, whatever else is true.
             ('download-active', 'client-gone', 'weaver', '10002', '2026-01-01T00:00:00Z', NULL),
             -- Migration 0242 ends unattributable bindings without a config id;
             -- those name no client, so they are not evidence of a deleted one.
             ('download-blank-config', '', 'weaver', '10003', '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z'),
             ('download-already-done', 'client-gone', 'weaver', '10004', '2026-01-01T00:00:00Z', '2026-01-02T00:00:00Z');",
    )
    .execute(&pool)
    .await
    .expect("orphaned-download fixture should initialize");

    let apply = || async {
        sqlx::raw_sql(include_str!(
            "../../../scryer/src/db/migrations/0253_terminalise_client_less_downloads.sql"
        ))
        .execute(&pool)
        .await
        .expect("migration 0253 should apply");
        let rows: Vec<(String, Option<String>)> =
            sqlx::query_as("SELECT id, terminal_at FROM downloads ORDER BY id")
                .fetch_all(&pool)
                .await
                .expect("downloads should load");
        rows
    };

    let after = apply().await;
    let terminal_at = |wanted: &str| {
        after
            .iter()
            .find(|(id, _)| id == wanted)
            .expect("seeded download")
            .1
            .clone()
    };

    assert!(
        terminal_at("download-orphan").is_some(),
        "an ended binding naming a config that is gone means Scryer is done with it"
    );
    assert!(
        terminal_at("download-live-client").is_none(),
        "the client is still configured, so this download is not ours to finish"
    );
    assert!(
        terminal_at("download-active").is_none(),
        "a download some client still reports actively stays live"
    );
    assert!(
        terminal_at("download-blank-config").is_none(),
        "a binding that names no client is not evidence of a deleted one"
    );
    assert_eq!(
        terminal_at("download-already-done").as_deref(),
        Some("2026-01-02T00:00:00Z"),
        "an already-finished download keeps its original timestamp"
    );

    // Idempotent: a second application changes nothing.
    assert_eq!(apply().await, after, "migration 0253 must be re-runnable");
}

#[tokio::test]
async fn migration_0244_splits_the_external_id_key_by_entity_kind() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0244_external_id_kind_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("migration test database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(243), true)
        .await
        .expect("0243 fixture schema should install");

    // A movie and a series that share TVDB number 7373: legal upstream, and
    // exactly the pair the pre-0244 key could not tell apart. They live in
    // different libraries here because the old unique index is still in force
    // while the fixture is being written.
    for (title_id, library_id, facet, name, root) in [
        (
            "movie-7373",
            "movie_default_library",
            "movie",
            "Golden Age Arc I",
            "canonical_root_for_movie_default_library",
        ),
        (
            "series-7373",
            "series_default_library",
            "series",
            "Some Series",
            "canonical_root_for_series_default_library",
        ),
    ] {
        sqlx::query(
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id,
                external_ids, created_at
             ) VALUES (?, ?, ?, LOWER(?), ?, ?,
                json_array(json_object('source', 'tvdb', 'value', '7373')),
                '2026-09-01T00:00:00Z')",
        )
        .bind(title_id)
        .bind(library_id)
        .bind(name)
        .bind(name)
        .bind(facet)
        .bind(root)
        .execute(&pool)
        .await
        .expect("legacy title should insert");
        sqlx::query(
            "INSERT INTO title_external_ids (
                id, title_id, library_id, facet, source, external_id, created_at, updated_at
             ) VALUES (?, ?, ?, ?, 'tvdb', '7373',
                '2026-09-01T00:00:00Z', '2026-09-01T00:00:00Z')",
        )
        .bind(format!("{title_id}-tvdb"))
        .bind(title_id)
        .bind(library_id)
        .bind(facet)
        .execute(&pool)
        .await
        .expect("legacy projection row should insert");
    }

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0244 should apply to a database with a shared provider number");

    let rows: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT title_id, source, external_kind, external_key
         FROM title_external_ids
         ORDER BY title_id",
    )
    .fetch_all(&pool)
    .await
    .expect("projection rows should load");
    assert_eq!(
        rows,
        vec![
            (
                "movie-7373".to_string(),
                "tvdb".to_string(),
                "movie".to_string(),
                "tvdb:movie:7373".to_string(),
            ),
            (
                "series-7373".to_string(),
                "tvdb".to_string(),
                "series".to_string(),
                "tvdb:series:7373".to_string(),
            ),
        ]
    );

    // The stored JSON carries the same kinds, so a later persist projects the
    // identical rows instead of collapsing them back onto one key.
    let stored: Vec<(String, String)> = sqlx::query_as(
        "SELECT id, external_ids FROM titles WHERE id IN ('movie-7373', 'series-7373') ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("titles rows should load");
    let kinds = stored
        .iter()
        .map(|(id, json)| {
            let parsed: Vec<scryer_domain::ExternalId> =
                serde_json::from_str(json).expect("external_ids should be a JSON array");
            (id.as_str(), parsed[0].key())
        })
        .collect::<Vec<_>>();
    assert_eq!(
        kinds,
        vec![
            ("movie-7373", "tvdb:movie:7373".to_string()),
            ("series-7373", "tvdb:series:7373".to_string()),
        ]
    );

    // Both keys now live under one unique index.
    let index_rows: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master
         WHERE type = 'index' AND name = 'idx_title_external_ids_library_kind_lookup'",
    )
    .fetch_one(&pool)
    .await
    .expect("index lookup should run");
    assert_eq!(index_rows, 1);
    let legacy_index: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM sqlite_master
         WHERE type = 'index' AND name = 'idx_title_external_ids_library_lookup'",
    )
    .fetch_one(&pool)
    .await
    .expect("legacy index lookup should run");
    assert_eq!(legacy_index, 0);

    drop(pool);
    let _ = std::fs::remove_file(db);
}

/// The title folder repair, applied as part of a real upgrade: folders a
/// rename recorded as the root or above it are repaired to the folder the
/// media implies, ambiguous and healthy titles are untouched, no media row
/// changes, and running the repair again changes nothing.
#[tokio::test]
async fn title_folder_repair_upgrade_repairs_root_folders_and_is_idempotent() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_title_folder_repair_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-repair database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(267), true)
        .await
        .expect("migrations through 0267 should apply");

    let now = chrono::Utc::now().to_rfc3339();
    let library_id =
        scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Series);
    let (root_folder_id, root_path): (String, String) = sqlx::query_as(
        "SELECT id, path FROM library_roots
          WHERE library_id = ?1
          ORDER BY is_default DESC, path
          LIMIT 1",
    )
    .bind(&library_id)
    .fetch_one(&pool)
    .await
    .expect("default series root should exist");
    let root = root_path.trim_end_matches('/').to_string();
    let above_root = std::path::Path::new(&root)
        .parent()
        .map(|parent| parent.to_string_lossy().to_string())
        .unwrap_or_else(|| "/".to_string());

    let titles = [
        ("at-root", root.clone()),
        ("above-root", above_root.clone()),
        ("healthy", format!("{root}/Healthy Fixture")),
        ("ambiguous", root.clone()),
    ];
    for (id, folder) in &titles {
        sqlx::query(
            "INSERT INTO titles (
                id, name, name_normalized, library_id, root_folder_id, facet, created_at,
                folder_path
             ) VALUES (?1, ?1, ?1, ?2, ?3, 'series', ?4, ?5)",
        )
        .bind(id)
        .bind(&library_id)
        .bind(&root_folder_id)
        .bind(&now)
        .bind(folder)
        .execute(&pool)
        .await
        .expect("title fixture should insert");
    }
    let media = [
        (
            "at-root",
            format!("{root}/Root Fixture/Root Fixture - S01E01.mkv"),
        ),
        (
            "at-root",
            format!("{root}/Root Fixture/Root Fixture - S01E02.mkv"),
        ),
        (
            "above-root",
            format!("{root}/Above Fixture/Above Fixture - S01E01.mkv"),
        ),
        (
            "above-root",
            format!("{root}/Above Fixture/Season 02/Above Fixture - S02E01.mkv"),
        ),
        (
            "healthy",
            format!("{root}/Healthy Fixture/Season 01/Healthy Fixture - S01E01.mkv"),
        ),
        ("ambiguous", format!("{root}/Ambiguous A/e1.mkv")),
        ("ambiguous", format!("{root}/Ambiguous B/e2.mkv")),
    ];
    for (index, (title_id, path)) in media.iter().enumerate() {
        sqlx::query(
            "INSERT INTO media_files (
                id, title_id, file_path, size_bytes, scan_status, created_at
             ) VALUES (?1, ?2, ?3, 100, 'complete', ?4)",
        )
        .bind(format!("media-{index}"))
        .bind(title_id)
        .bind(path)
        .bind(&now)
        .execute(&pool)
        .await
        .expect("media file fixture should insert");
    }

    async fn snapshot(pool: &sqlx::SqlitePool) -> Vec<(String, Option<String>, Option<String>)> {
        sqlx::query_as("SELECT id, folder_path, root_folder_id FROM titles ORDER BY id")
            .fetch_all(pool)
            .await
            .expect("titles should load")
    }
    async fn media_snapshot(pool: &sqlx::SqlitePool) -> Vec<(String, String, String)> {
        sqlx::query_as("SELECT id, title_id, file_path FROM media_files ORDER BY id")
            .fetch_all(pool)
            .await
            .expect("media files should load")
    }
    let media_before = media_snapshot(&pool).await;

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("upgrade to head should apply");

    let after = snapshot(&pool).await;
    let folder_of = |id: &str| {
        after
            .iter()
            .find(|(title_id, _, _)| title_id == id)
            .and_then(|(_, folder, _)| folder.clone())
    };
    assert_eq!(
        folder_of("at-root"),
        Some(format!("{root}/Root Fixture")),
        "a folder recorded as the root is repaired"
    );
    assert_eq!(
        folder_of("above-root"),
        Some(format!("{root}/Above Fixture")),
        "a folder recorded above the root is repaired"
    );
    assert_eq!(
        folder_of("healthy"),
        Some(format!("{root}/Healthy Fixture"))
    );
    assert_eq!(
        folder_of("ambiguous"),
        None,
        "ambiguous media is not repaired, and the later folder key repair clears a folder equal to the root"
    );
    assert_eq!(
        media_snapshot(&pool).await,
        media_before,
        "the repair never changes a media row"
    );

    let mut tx = pool.begin().await.expect("begin repair rerun");
    scryer_infrastructure_datastore::migrations::repair_root_title_folders::repair_root_title_folders_sqlite(&mut tx)
        .await
        .expect("repair reruns");
    tx.commit().await.expect("commit repair rerun");
    assert_eq!(
        snapshot(&pool).await,
        after,
        "a second repair changes nothing"
    );

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::ValidateOnly)
        .await
        .expect("the repaired ledger validates");

    drop(pool);
    let _ = std::fs::remove_file(db);
}

/// 0278 widens the title search projection's identity from the folded UI form
/// to (literal spelling, language) and clears the collation stamp, so the next
/// start reprojects every title under the new identity instead of serving rows
/// written under the old one.
#[tokio::test]
async fn migration_0278_rekeys_search_terms_by_language_and_forces_reprojection() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let db = directory.path().join("search-language-variants.db");
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("0277 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(277), true)
        .await
        .expect("fresh 0277 fixture should apply");

    sqlx::query(
        "INSERT INTO titles (id, library_id, name, name_normalized, facet, root_folder_id,
                             metadata_language, tagged_aliases_json, created_at)
         VALUES ('title-0278', 'series_default_library', 'Over the Atlantic',
                 'over the atlantic', 'series', 'canonical_root_for_series_default_library',
                 'eng',
                 '[{\"name\":\"Över Atlanten\",\"language\":\"swe\"},{\"name\":\"Över Atlanten\",\"language\":\"dan\"}]',
                 '2026-10-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("seed title");
    sqlx::query(
        "INSERT INTO title_search_terms (title_id, facet, term_kind, raw_term, normalized_term,
                                         weight, literal_term, language_tag)
         VALUES ('title-0278', 'series', 'name', 'Stale Row', 'stale row', 1, 'stale row', NULL),
                ('title-0278', 'series', 'name', 'Stale Row', 'old folded row', 1, 'stale row', ''),
                ('title-0278', 'series', 'alias', 'Stale Row', 'stale row', 1, 'stale row', 'eng'),
                ('title-0278', 'series', 'alias', 'Stale Row', 'old folded row', 1, 'stale row', 'eng')",
    )
    .execute(&pool)
    .await
    .expect("seed a term written under the pre-0278 identity");
    sqlx::query("UPDATE title_search_meta SET collation_version = ?1 WHERE id = 1")
        .bind(scryer_domain::title_spelling::title_collation_data_version())
        .execute(&pool)
        .await
        .expect("stamp the projection as current");

    let mut transaction = pool.begin().await.expect("begin original migration probe");
    let original = sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0278_title_search_language_variants.sql"
    ))
    .execute(&mut *transaction)
    .await
    .expect_err("the original migration must reproduce the upgrade collision");
    assert!(original.to_string().contains("UNIQUE constraint failed"));
    transaction
        .rollback()
        .await
        .expect("restore pre-upgrade fixture");

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0278 upgrade should apply");

    let indexes: Vec<String> = sqlx::query_scalar(
        "SELECT name FROM sqlite_master
          WHERE type = 'index' AND tbl_name = 'title_search_terms'
            AND name LIKE 'idx_title_search_terms_title_kind_%'",
    )
    .fetch_all(&pool)
    .await
    .expect("list projection identity indexes");
    assert_eq!(indexes, ["idx_title_search_terms_title_kind_language"]);
    let stamp: String =
        sqlx::query_scalar("SELECT collation_version FROM title_search_meta WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("read collation stamp");
    assert_eq!(stamp, "", "0278 must invalidate the projection stamp");

    scryer_infrastructure_library_search::seed_title_search_projection_if_stale(&pool)
        .await
        .expect("startup reprojection");

    let stamp: String =
        sqlx::query_scalar("SELECT collation_version FROM title_search_meta WHERE id = 1")
            .fetch_one(&pool)
            .await
            .expect("read collation stamp");
    assert_eq!(
        stamp,
        scryer_domain::title_spelling::title_collation_data_version()
    );
    let stale: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM title_search_terms WHERE raw_term = 'Stale Row'")
            .fetch_one(&pool)
            .await
            .expect("count stale rows");
    assert_eq!(stale, 0, "the stale projection must be rebuilt, not kept");
    let languages: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT language_tag FROM title_search_terms
          WHERE title_id = 'title-0278' AND term_kind = 'tagged_alias'
          ORDER BY language_tag",
    )
    .fetch_all(&pool)
    .await
    .expect("read tagged alias rows");
    assert_eq!(
        languages,
        [Some("dan".to_string()), Some("swe".to_string())],
        "one spelling in two languages keeps both provenance rows"
    );

    let duplicate = sqlx::query(
        "INSERT INTO title_search_terms (title_id, facet, term_kind, raw_term, normalized_term,
                                         weight, literal_term, language_tag)
         SELECT title_id, facet, term_kind, raw_term, normalized_term, weight, literal_term,
                language_tag
           FROM title_search_terms
          WHERE title_id = 'title-0278' AND term_kind = 'tagged_alias' AND language_tag = 'swe'",
    )
    .execute(&pool)
    .await;
    assert!(
        duplicate.is_err(),
        "the same spelling in the same language stays unique"
    );

    drop(pool);
}

#[tokio::test]
async fn migration_0278_already_applied_accepts_repair_and_restart() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let db = directory.path().join("already-upgraded.db");
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("open fixture");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(286), true)
        .await
        .expect("replay existing migration ledger");
    // The executor records 0278's original checksum. Execute its original SQL
    // here to model a database that successfully upgraded before the repair.
    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0278_title_search_language_variants.sql"
    ))
    .execute(&pool)
    .await
    .expect("apply original index to the empty projection");
    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("repair an already-applied migration without checksum drift");
    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("restart accepts the repaired ledger");
}

#[tokio::test]
async fn migration_0278_postgres_rekeys_search_terms_by_language() -> AppResult<()> {
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0278_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to create postgres schema: {error}"))
        })?;
    let mut schema_url = url::Url::parse(&raw_url)
        .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
    schema_url
        .query_pairs_mut()
        .append_pair("options", &format!("-csearch_path={schema}"));
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(schema_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 277).await?;
        sqlx::query(
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id,
                metadata_language, tagged_aliases_json, created_at
             ) VALUES (
                'title-0278', 'series_default_library', 'Over the Atlantic',
                'over the atlantic', 'series', 'canonical_root_for_series_default_library',
                'eng',
                '[{\"name\":\"Över Atlanten\",\"language\":\"swe\"},{\"name\":\"Över Atlanten\",\"language\":\"dan\"}]'::jsonb,
                '2026-10-01T00:00:00Z'::timestamptz
             )",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO title_search_terms (title_id, facet, term_kind, raw_term,
                                             normalized_term, weight, literal_term)
             VALUES ('title-0278', 'series', 'name', 'Stale Row', 'stale row', 1, 'stale row'),
                    ('title-0278', 'series', 'name', 'Stale Row', 'old folded row', 1, 'stale row')",
        )
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query("UPDATE title_search_meta SET collation_version = $1 WHERE id = 1")
            .bind(scryer_domain::title_spelling::title_collation_data_version())
            .execute(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;

        // Starting the services applies 0278 and runs the startup projection
        // check, which must see the cleared stamp and reproject.
        let services = crate::PostgresServices::new_with_mode(
            schema_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        let indexes: Vec<String> = sqlx::query_scalar(
            "SELECT indexname FROM pg_indexes
              WHERE schemaname = current_schema() AND tablename = 'title_search_terms'
                AND indexname LIKE 'idx_title_search_terms_title_kind_%'",
        )
        .fetch_all(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(indexes, ["idx_title_search_terms_title_kind_language"]);
        let stamp: String =
            sqlx::query_scalar("SELECT collation_version FROM title_search_meta WHERE id = 1")
                .fetch_one(&pool)
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(
            stamp,
            scryer_domain::title_spelling::title_collation_data_version()
        );

        let stale: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM title_search_terms WHERE raw_term = 'Stale Row'",
        )
        .fetch_one(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(stale, 0);
        let languages: Vec<Option<String>> = sqlx::query_scalar(
            "SELECT language_tag FROM title_search_terms
              WHERE title_id = 'title-0278' AND term_kind = 'tagged_alias'
              ORDER BY language_tag",
        )
        .fetch_all(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(languages, [Some("dan".to_string()), Some("swe".to_string())]);
        Ok(())
    }
    .await;

    drop(pool);
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

/// Learning rows seeded under the pre-0279 shape. Plain literals so the same
/// statements run on both engines.
fn migration_0279_seed_statements(postgres: bool) -> Vec<String> {
    let aliases = if postgres { "'[]'::jsonb" } else { "'[]'" };
    let mut statements = vec![
        format!(
            "INSERT INTO titles (id, library_id, name, name_normalized, facet, root_folder_id,
                                 metadata_language, tagged_aliases_json, created_at)
             VALUES ('title-live', 'series_default_library', 'Live Title', 'live title',
                     'series', 'canonical_root_for_series_default_library', 'eng', {aliases},
                     '2026-10-01T00:00:00Z')"
        ),
        "INSERT INTO indexers (id, name, provider_type, base_url, created_at, updated_at)
         VALUES ('idx-live', 'Live', 'newznab', 'https://indexer.invalid',
                 '2026-10-01T00:00:00Z', '2026-10-01T00:00:00Z')"
            .to_string(),
    ];
    let row = |indexer: &str, title: &str, facet: &str, key: &str, usable: i64, at: &str| {
        format!(
            "INSERT INTO indexer_search_learning (indexer_id, title_id, facet, strategy_key,
                 attempts, empty_successes, usable_successes, last_attempt_at, updated_at)
             VALUES ('{indexer}', '{title}', '{facet}', '{key}', {attempts}, 3, {usable},
                     '{at}', '{at}')",
            attempts = usable + 3,
        )
    };
    // The shared text row of a live pair with evidence maps to the reserved
    // v3 row; one without a usable success carries nothing forward.
    statements.push(row(
        "idx-live",
        "title-live",
        "series",
        "v2:freetext",
        2,
        "2026-10-02T00:00:00Z",
    ));
    statements.push(row(
        "idx-live",
        "title-live",
        "movie",
        "v2:freetext",
        0,
        "2026-10-02T00:00:00Z",
    ));
    statements.push(row(
        "idx-live",
        "title-live",
        "series",
        "v2:ids",
        0,
        "2026-10-02T00:00:00Z",
    ));
    // Rows of a deleted indexer or title are pruned, whatever their key.
    statements.push(row(
        "idx-gone",
        "title-live",
        "series",
        "v2:ids",
        1,
        "2026-10-02T00:00:00Z",
    ));
    statements.push(row(
        "idx-live",
        "title-gone",
        "series",
        "v2:freetext",
        1,
        "2026-10-02T00:00:00Z",
    ));
    // Forty per-query rows: the oldest has the only usable success.
    for ordinal in 0..40 {
        statements.push(row(
            "idx-live",
            "title-live",
            "series",
            &format!("v3:freetext:q{ordinal:02}"),
            i64::from(ordinal == 0),
            &format!("2026-10-01T00:00:{ordinal:02}Z"),
        ));
    }
    statements
}

fn assert_migration_0279_outcome(keys: &[String], aggregate: (i64, i64, i64)) {
    let text_keys: Vec<&str> = keys
        .iter()
        .filter_map(|key| key.strip_prefix("idx-live/title-live/series/v3:freetext:"))
        .collect();
    assert_eq!(
        text_keys.len(),
        32,
        "the per-title text cap holds: {keys:?}"
    );
    assert!(text_keys.contains(&"v2-aggregate"), "{keys:?}");
    assert!(
        text_keys.contains(&"q00"),
        "the usable row outlives newer empty rows: {keys:?}"
    );
    for ordinal in 1..10 {
        assert!(
            !text_keys.contains(&format!("q{ordinal:02}").as_str()),
            "the least recently attempted empty rows are evicted: {keys:?}"
        );
    }
    for ordinal in 10..40 {
        assert!(text_keys.contains(&format!("q{ordinal:02}").as_str()));
    }
    assert!(keys.contains(&"idx-live/title-live/series/v2:ids".to_string()));
    assert!(
        keys.iter().all(|key| !key.ends_with("/v2:freetext")),
        "no shared text row survives: {keys:?}"
    );
    assert!(
        keys.iter()
            .all(|key| key.starts_with("idx-live/title-live/")),
        "orphaned rows are pruned: {keys:?}"
    );
    assert_eq!(keys.len(), 33);
    assert_eq!(
        aggregate,
        (5, 3, 2),
        "the reserved row keeps the shared row's counters"
    );
}

const MIGRATION_0279_KEYS_SQL: &str =
    "SELECT indexer_id || '/' || title_id || '/' || facet || '/' || strategy_key
   FROM indexer_search_learning ORDER BY 1";
const MIGRATION_0279_AGGREGATE_SQL: &str =
    "SELECT CAST(attempts AS BIGINT), CAST(empty_successes AS BIGINT),
        CAST(usable_successes AS BIGINT)
   FROM indexer_search_learning
  WHERE strategy_key = 'v3:freetext:v2-aggregate'";

/// 0279 carries the shared `v2:freetext` learning rows into the per-query v3
/// shape, drops what cannot be carried, prunes orphans and applies the cap.
#[tokio::test]
async fn migration_0279_carries_text_learning_into_v3_and_applies_the_cap() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let db = directory.path().join("freetext-learning.db");
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("0278 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(278), true)
        .await
        .expect("fresh 0278 fixture should apply");
    for statement in migration_0279_seed_statements(false) {
        sqlx::query(sqlx::AssertSqlSafe(statement))
            .execute(&pool)
            .await
            .expect("seed pre-0279 learning");
    }

    crate::migrations::run_migrations(&pool, crate::types::MigrationMode::Apply)
        .await
        .expect("0279 upgrade should apply");

    let keys: Vec<String> = sqlx::query_scalar(MIGRATION_0279_KEYS_SQL)
        .fetch_all(&pool)
        .await
        .expect("read learning keys");
    let aggregate: (i64, i64, i64) = sqlx::query_as(MIGRATION_0279_AGGREGATE_SQL)
        .fetch_one(&pool)
        .await
        .expect("read the carried row");
    assert_migration_0279_outcome(&keys, aggregate);
    drop(pool);
}

#[tokio::test]
async fn migration_0279_postgres_carries_text_learning_into_v3_and_applies_the_cap() -> AppResult<()>
{
    let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
    else {
        return Ok(());
    };
    let admin_pool = sqlx::PgPool::connect(&raw_url)
        .await
        .map_err(|error| AppError::Repository(format!("failed to connect to postgres: {error}")))?;
    let schema = format!(
        "scryer_0279_migration_{}",
        chrono::Utc::now().timestamp_micros()
    );
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
        .execute(&admin_pool)
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to create postgres schema: {error}"))
        })?;
    let mut schema_url = url::Url::parse(&raw_url)
        .map_err(|error| AppError::Validation(format!("invalid postgres URL: {error}")))?;
    schema_url
        .query_pairs_mut()
        .append_pair("options", &format!("-csearch_path={schema}"));
    let pool = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .connect(schema_url.as_str())
        .await
        .map_err(|error| {
            AppError::Repository(format!("failed to open postgres schema: {error}"))
        })?;

    let result = async {
        postgres_history::replay_historical_postgres(&pool, 278).await?;
        for statement in migration_0279_seed_statements(true) {
            sqlx::query(sqlx::AssertSqlSafe(statement))
                .execute(&pool)
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
        }
        let services = crate::PostgresServices::new_with_mode(
            schema_url.as_str(),
            crate::types::MigrationMode::Apply,
        )
        .await?;
        drop(services);

        let keys: Vec<String> = sqlx::query_scalar(MIGRATION_0279_KEYS_SQL)
            .fetch_all(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let aggregate: (i64, i64, i64) = sqlx::query_as(MIGRATION_0279_AGGREGATE_SQL)
            .fetch_one(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_migration_0279_outcome(&keys, aggregate);
        Ok(())
    }
    .await;

    drop(pool);
    let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
        .execute(&admin_pool)
        .await;
    drop(admin_pool);
    cleanup.map_err(|error| {
        AppError::Repository(format!("failed to drop postgres schema: {error}"))
    })?;
    result
}

#[tokio::test]
async fn migration_0295_preserves_inherited_movie_availability() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(
        r#"CREATE TABLE titles (
               id TEXT PRIMARY KEY,
               facet TEXT NOT NULL,
               min_availability TEXT
           );
           INSERT INTO titles VALUES
             ('movie-unset', 'movie', NULL),
             ('movie-announced', 'movie', 'announced'),
             ('movie-cinemas', 'movie', 'in_cinemas'),
             ('series-unset', 'series', NULL);"#,
    )
    .execute(&pool)
    .await
    .expect("title fixture should initialize");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0295_movie_default_availability.sql"
    ))
    .execute(&pool)
    .await
    .expect("migration 0295 should apply");

    let states: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, min_availability FROM titles ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("title availability should load");
    assert_eq!(
        states,
        vec![
            ("movie-announced".to_string(), Some("announced".to_string())),
            ("movie-cinemas".to_string(), Some("in_cinemas".to_string())),
            ("movie-unset".to_string(), None),
            ("series-unset".to_string(), None),
        ]
    );
}

/// Runs 0304 against the schema of the last release before lifecycle rules
/// stored one state (0347), holding one enabled destructive
/// lifecycle rule, one shadow lifecycle rule and one enforcing request
/// rule, with the experimental-features setting stored as `value_json`, or
/// absent when `experimental` is `None`. Returns the rule rows afterwards as
/// `(id, enabled, evaluation_mode, effect_arming, destructive_rearm_required)`
/// and `(id, enabled, evaluation_mode)`.
async fn rules_after_0304(
    experimental: Option<&str>,
) -> (
    Vec<(String, i64, String, String, i64)>,
    Vec<(String, i64, String)>,
) {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let db = directory.path().join("rules-0304.db");
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-0348 database should open");
    // The four rule-state columns 0304 writes are replaced at 0348.
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(347), true)
        .await
        .expect("migrations through 0347 should apply");
    let mut conn = pool.acquire().await.expect("rule reset connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded rows");

    sqlx::query(
        "INSERT INTO maintenance_rule_sets
         (id, name, enabled, evaluation_mode, effect_arming, destructive_rearm_required, system_owned)
         VALUES ('rule-armed', 'Synthetic armed rule', 1, 'observe', 'destructive', 0, 1),
                ('rule-shadow', 'Synthetic shadow rule', 0, 'shadow', 'none', 1, 0)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed lifecycle rules");
    sqlx::query(
        "INSERT INTO request_rule_sets (id, name, enabled, evaluation_mode)
         VALUES ('request-enforcing', 'Synthetic request rule', 1, 'enforce')",
    )
    .execute(&mut *conn)
    .await
    .expect("seed request rule");
    if let Some(value_json) = experimental {
        sqlx::query(
            "INSERT INTO settings_definitions
             (id, category, scope, key_name, data_type, created_at, updated_at)
             VALUES ('def-experimental', 'ui', 'system', 'ui.experimental_features_enabled',
                     'boolean', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .execute(&mut *conn)
        .await
        .expect("seed setting definition");
        sqlx::query(
            "INSERT INTO settings_values
             (id, setting_definition_id, scope, scope_id, value_json, source, created_at, updated_at)
             VALUES ('value-experimental', 'def-experimental', 'system', NULL, ?, 'user',
                     '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(value_json)
        .execute(&mut *conn)
        .await
        .expect("seed setting value");
    }

    for statement in include_str!(
        "../../../scryer/src/db/migrations/0304_rules_disabled_unless_experimental.sql"
    )
    .split(';')
    .map(str::trim)
    .filter(|statement| !statement.is_empty())
    {
        sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
            .execute(&mut *conn)
            .await
            .expect("0304 should apply");
    }

    let lifecycle = sqlx::query_as(
        "SELECT id, enabled, evaluation_mode, effect_arming, destructive_rearm_required
         FROM maintenance_rule_sets ORDER BY id",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read lifecycle rules");
    let requests =
        sqlx::query_as("SELECT id, enabled, evaluation_mode FROM request_rule_sets ORDER BY id")
            .fetch_all(&mut *conn)
            .await
            .expect("read request rules");
    (lifecycle, requests)
}

#[tokio::test]
async fn migration_0304_disables_every_rule_unless_experimental_features_are_on() {
    for experimental in [None, Some("false"), Some("\"off\"")] {
        let (lifecycle, requests) = rules_after_0304(experimental).await;
        assert_eq!(
            lifecycle,
            vec![
                (
                    "rule-armed".to_string(),
                    0,
                    "disabled".to_string(),
                    "none".to_string(),
                    0
                ),
                (
                    "rule-shadow".to_string(),
                    0,
                    "disabled".to_string(),
                    "none".to_string(),
                    0
                ),
            ],
            "experimental = {experimental:?}"
        );
        assert_eq!(
            requests,
            vec![("request-enforcing".to_string(), 0, "disabled".to_string())],
            "experimental = {experimental:?}"
        );
    }
}

#[tokio::test]
async fn migration_0304_keeps_rule_states_when_experimental_features_are_on() {
    for experimental in [Some("true"), Some("\"true\"")] {
        let (lifecycle, requests) = rules_after_0304(experimental).await;
        assert_eq!(
            lifecycle,
            vec![
                (
                    "rule-armed".to_string(),
                    1,
                    "observe".to_string(),
                    "destructive".to_string(),
                    0
                ),
                (
                    "rule-shadow".to_string(),
                    0,
                    "shadow".to_string(),
                    "none".to_string(),
                    1
                ),
            ],
            "experimental = {experimental:?}"
        );
        assert_eq!(
            requests,
            vec![("request-enforcing".to_string(), 1, "enforce".to_string())],
            "experimental = {experimental:?}"
        );
    }
}

#[tokio::test]
async fn migration_0317_drops_saved_glow_preferences_and_keeps_the_rest() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(directory.path().join("glow-0317.db").to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("glow removal connection");

    let columns: Vec<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('user_ui_settings')")
            .fetch_all(&mut *conn)
            .await
            .expect("read migrated columns");
    assert!(
        !columns.iter().any(|(name,)| name == "no_glow"),
        "a fully migrated schema has no glow column"
    );

    // Put back the column 0306 added, with a saved glow choice beside other
    // preferences, and replay the removal.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded rows");
    sqlx::query("ALTER TABLE user_ui_settings ADD COLUMN no_glow INTEGER NOT NULL DEFAULT 0")
        .execute(&mut *conn)
        .await
        .expect("restore the 0306 column");
    sqlx::query(
        "INSERT INTO user_ui_settings (user_id, hide_sponsor_button, reduce_motion, no_glow)
         VALUES ('user-glow-on', 1, 0, 0), ('user-glow-off', 0, 1, 1)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed saved preferences");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0317_user_ui_drop_glow.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0317 should apply");

    let columns: Vec<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('user_ui_settings')")
            .fetch_all(&mut *conn)
            .await
            .expect("read columns after 0317");
    assert!(!columns.iter().any(|(name,)| name == "no_glow"));
    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT user_id, hide_sponsor_button, reduce_motion
           FROM user_ui_settings ORDER BY user_id",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read preferences");
    assert_eq!(
        rows,
        vec![
            ("user-glow-off".to_string(), 0, 1),
            ("user-glow-on".to_string(), 1, 0),
        ]
    );
}

#[tokio::test]
async fn migration_0318_adds_favourites_without_marking_existing_signals() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("signal-favorites-0318.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("favourite column connection");

    let columns: Vec<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('media_server_user_media_signals')")
            .fetch_all(&mut *conn)
            .await
            .expect("read migrated columns");
    assert!(
        columns.iter().any(|(name,)| name == "is_favorite"),
        "a fully migrated schema stores favourites"
    );

    // Return the table to its pre-0318 shape, keep a played observation in
    // it, and replay the migration over that row.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded row");
    // Later migrations index the column, so the indexes go with it.
    for drop_index in [
        "DROP INDEX IF EXISTS idx_media_server_signals_title_favorite",
        "DROP INDEX IF EXISTS idx_media_server_signals_viewer_title",
    ] {
        sqlx::query(drop_index)
            .execute(&mut *conn)
            .await
            .expect("drop the later favourites index");
    }
    sqlx::query("ALTER TABLE media_server_user_media_signals DROP COLUMN is_favorite")
        .execute(&mut *conn)
        .await
        .expect("restore the pre-0318 shape");
    sqlx::query(
        "INSERT INTO media_server_user_media_signals
         (id, connection_id, provider, external_user_id, provider_item_id, kind, played,
          play_count)
         VALUES ('signal-synthetic', 'connection-synthetic', 'jellyfin', 'user-synthetic',
                 'item-synthetic', 'movie', 1, 2)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed a stored signal");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0318_media_server_signal_favorites.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0318 should apply");

    let rows: Vec<(String, i64, i64, i64)> = sqlx::query_as(
        "SELECT id, played, play_count, is_favorite FROM media_server_user_media_signals",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read signals after 0318");
    assert_eq!(rows, vec![("signal-synthetic".to_string(), 1, 2, 0)]);
}

#[tokio::test]
async fn migration_0319_adds_a_sync_error_code_and_keeps_existing_state_rows() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("signal-sync-error-code-0319.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("sync state connection");

    let columns: Vec<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_table_info('media_server_signal_sync_state')")
            .fetch_all(&mut *conn)
            .await
            .expect("read migrated columns");
    assert!(
        columns.iter().any(|(name,)| name == "last_error_code"),
        "a fully migrated schema stores the sweep's reason code"
    );

    // Return the table to its pre-0319 shape, keep a failed sweep's row in
    // it, and replay the migration over that row.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded row");
    sqlx::query("ALTER TABLE media_server_signal_sync_state DROP COLUMN last_error_code")
        .execute(&mut *conn)
        .await
        .expect("restore the pre-0319 shape");
    sqlx::query(
        "INSERT INTO media_server_signal_sync_state
         (connection_id, provider, enabled, last_error, participant_count, signal_count,
          updated_at)
         VALUES ('connection-synthetic', 'jellyfin', 1, 'status 401', 1, 0,
                 '2026-01-01T00:00:00Z')",
    )
    .execute(&mut *conn)
    .await
    .expect("seed a sync state row");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0319_media_server_signal_sync_error_code.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0319 should apply");

    let rows: Vec<(String, Option<String>, Option<String>)> = sqlx::query_as(
        "SELECT connection_id, last_error, last_error_code FROM media_server_signal_sync_state",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read sync state after 0319");
    assert_eq!(
        rows,
        vec![(
            "connection-synthetic".to_string(),
            Some("status 401".to_string()),
            None
        )]
    );
}

#[tokio::test]
async fn migration_0307_removes_operator_keeps_and_nothing_else() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(directory.path().join("keeps-0307.db").to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("keep removal connection");

    // A live keep, a released keep, the lease a keep replaced, and request
    // claims on titles nobody kept by hand.
    sqlx::query(
        "INSERT INTO lifecycle_claims
         (id, title_id, library_id, producer, producer_ref, kind, state, duration_days)
         VALUES ('keep-live', 'title-kept', 'library-synthetic', 'operator_keep', NULL,
                 'keep', 'active', NULL),
                ('keep-released', 'title-released', 'library-synthetic', 'operator_keep', NULL,
                 'keep', 'released', NULL),
                ('lease-converted', 'title-converted', 'library-synthetic', 'request_lease',
                 'request-converted', 'retain_until', 'converted', 30),
                ('keep-converted', 'title-converted', 'library-synthetic', 'operator_keep', NULL,
                 'keep', 'active', NULL),
                ('lease-live', 'title-leased', 'library-synthetic', 'request_lease',
                 'request-leased', 'retain_until', 'dormant', 30),
                ('request-forever', 'title-forever', 'library-synthetic', 'request_permanent',
                 'request-forever', 'keep', 'active', NULL)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed claims");

    for statement in include_str!(
        "../../../scryer/src/db/migrations/0307_lifecycle_claims_remove_operator_keeps.sql"
    )
    .split(';')
    .map(str::trim)
    .filter(|statement| statement.contains("DELETE FROM"))
    {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("0307 should apply");
    }

    let remaining: Vec<(String, String)> =
        sqlx::query_as("SELECT id, state FROM lifecycle_claims ORDER BY id")
            .fetch_all(&mut *conn)
            .await
            .expect("read claims");
    assert_eq!(
        remaining,
        vec![
            ("lease-converted".to_string(), "converted".to_string()),
            ("lease-live".to_string(), "dormant".to_string()),
            ("request-forever".to_string(), "active".to_string()),
        ]
    );
}

#[tokio::test]
async fn migration_0308_keeps_only_claims_with_a_time_to_delete() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(directory.path().join("ttl-0308.db").to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("ttl cleanup connection");

    // Forever requests, zero-day leases, an extended zero-day lease, and
    // ordinary leases in every state.
    sqlx::query(
        "INSERT INTO lifecycle_claims
         (id, title_id, library_id, producer, producer_ref, kind, state, duration_days,
          expires_at)
         VALUES ('forever-live', 'title-forever', 'library-synthetic', 'request_permanent',
                 'request-forever', 'keep', 'active', NULL, NULL),
                ('forever-released', 'title-forever-released', 'library-synthetic',
                 'request_permanent', 'request-forever-released', 'keep', 'released', NULL,
                 NULL),
                ('zero-day', 'title-zero', 'library-synthetic', 'request_lease',
                 'request-zero', 'retain_until', 'dormant', 0, NULL),
                ('zero-day-extended', 'title-zero-extended', 'library-synthetic',
                 'request_lease', 'request-zero-extended', 'retain_until', 'active', 0,
                 '2030-01-01T00:00:00Z'),
                ('lease-dormant', 'title-dormant', 'library-synthetic', 'request_lease',
                 'request-dormant', 'retain_until', 'dormant', 30, NULL),
                ('lease-expired', 'title-expired', 'library-synthetic', 'request_lease',
                 'request-expired', 'retain_until', 'expired', 30, '2024-01-01T00:00:00Z'),
                ('lease-converted', 'title-converted', 'library-synthetic', 'request_lease',
                 'request-converted', 'retain_until', 'converted', 30, NULL)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed claims");

    for statement in
        include_str!("../../../scryer/src/db/migrations/0308_lifecycle_claims_ttl_only.sql")
            .split(';')
            .map(str::trim)
            .filter(|statement| statement.contains("DELETE FROM"))
    {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("0308 should apply");
    }

    let remaining: Vec<(String, String)> =
        sqlx::query_as("SELECT id, state FROM lifecycle_claims ORDER BY id")
            .fetch_all(&mut *conn)
            .await
            .expect("read claims");
    assert_eq!(
        remaining,
        vec![
            ("lease-converted".to_string(), "converted".to_string()),
            ("lease-dormant".to_string(), "dormant".to_string()),
            ("lease-expired".to_string(), "expired".to_string()),
            ("zero-day-extended".to_string(), "active".to_string()),
        ]
    );
}

#[tokio::test]
async fn migration_0320_adds_discovery_grid_preferences_with_their_defaults() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("discovery-grid-0320.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("discovery grid connection");

    // Replay the migration over a stored preference row written before it.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded rows");
    for statement in [
        "ALTER TABLE user_ui_settings DROP COLUMN discovery_grid_hide_owned",
        "ALTER TABLE user_ui_settings DROP COLUMN discovery_grid_hide_requested",
    ] {
        sqlx::query(statement)
            .execute(&mut *conn)
            .await
            .expect("drop the 0320 column");
    }
    sqlx::query(
        "INSERT INTO user_ui_settings (user_id, hide_sponsor_button, reduce_motion)
         VALUES ('user-grid-existing', 1, 0)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed a saved preference row");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0320_user_ui_discovery_grid.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0320 should apply");

    let rows: Vec<(String, i64, i64, i64)> = sqlx::query_as(
        "SELECT user_id, hide_sponsor_button, discovery_grid_hide_owned,
                discovery_grid_hide_requested
           FROM user_ui_settings ORDER BY user_id",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read preferences");
    assert_eq!(rows, vec![("user-grid-existing".to_string(), 1, 1, 0)]);
}

#[tokio::test]
async fn migration_0418_hides_watched_titles_for_saved_preferences_too() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("hide-watched-0418.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("hide watched connection");

    // Replay the migration over a stored preference row written before it.
    sqlx::raw_sql(
        "PRAGMA foreign_keys = OFF;
         DROP TABLE media_server_watched_identities;
         ALTER TABLE user_ui_settings DROP COLUMN discovery_hide_watched;
         INSERT INTO user_ui_settings (user_id, hide_sponsor_button, reduce_motion)
         VALUES ('user-existing', 1, 0);",
    )
    .execute(&mut *conn)
    .await
    .expect("restore the earlier shape with a saved row");
    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0418_watched_identities.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0418 should apply");

    let rows: Vec<(String, i64, i64)> = sqlx::query_as(
        "SELECT user_id, hide_sponsor_button, discovery_hide_watched FROM user_ui_settings",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read preferences");
    assert_eq!(rows, vec![("user-existing".to_string(), 1, 1)]);
}

#[tokio::test]
async fn migration_0420_leaves_the_closeness_of_stored_matches_unknown() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("subject-link-closeness-0420.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("closeness connection");

    // Replay the migration over a match stored before it.
    sqlx::raw_sql(
        "PRAGMA foreign_keys = OFF;
         ALTER TABLE discovery_item_subject_links DROP COLUMN closeness;
         INSERT INTO discovery_item_subject_links
             (item_id, run_id, link_type, subject_key, sort_index)
         VALUES ('item-existing', 'run-existing', 'matched', 'tmdb:movie:1', 0);",
    )
    .execute(&mut *conn)
    .await
    .expect("restore the earlier shape with a stored match");
    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0420_discovery_subject_link_closeness.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0420 should apply");
    sqlx::query(
        "INSERT INTO discovery_item_subject_links
             (item_id, run_id, link_type, subject_key, sort_index, closeness)
         VALUES ('item-existing', 'run-existing', 'matched', 'tmdb:movie:2', 1, 0.75)",
    )
    .execute(&mut *conn)
    .await
    .expect("a measured match should store");

    let rows: Vec<(String, Option<f64>)> = sqlx::query_as(
        "SELECT subject_key, closeness FROM discovery_item_subject_links ORDER BY sort_index",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read matches");
    assert_eq!(
        rows,
        vec![
            ("tmdb:movie:1".to_string(), None),
            ("tmdb:movie:2".to_string(), Some(0.75)),
        ]
    );
}

#[test]
fn migration_0420_is_registered_for_sqlite_and_postgres() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("crate should live under repo/crates");
    let manifest =
        std::fs::read_to_string(repo_root.join("crates/scryer/src/db/migration_manifest.toml"))
            .expect("migration manifest should load");
    for (file, column_type) in [
        (
            "migrations/0420_discovery_subject_link_closeness.sql",
            "REAL",
        ),
        (
            "postgres/migrations/0420_discovery_subject_link_closeness.sql",
            "double precision",
        ),
    ] {
        assert!(
            manifest.contains(&format!("file = \"{file}\"")),
            "{file} should be registered"
        );
        let sql = std::fs::read_to_string(repo_root.join("crates/scryer/src/db").join(file))
            .unwrap_or_else(|error| panic!("{file} should load: {error}"));
        assert!(
            sql.contains(&format!(
                "ALTER TABLE discovery_item_subject_links ADD COLUMN closeness {column_type};"
            )),
            "{file}"
        );
    }
}

#[tokio::test]
async fn migration_0325_adds_an_empty_signal_roster_beside_existing_signals() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("signal-roster-0325.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("signal roster connection");

    // Return the schema to its pre-0325 shape with a clean sweep and a stored
    // signal on record, then replay the migration over them.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .expect("relax foreign keys for the seeded rows");
    sqlx::raw_sql(
        "DROP TABLE media_server_signal_roster;
         DROP TABLE media_server_audience_plays;
         DROP TABLE media_server_audience_reads;",
    )
    .execute(&mut *conn)
    .await
    .expect("restore the pre-0325 shape");
    sqlx::query(
        "INSERT INTO media_server_signal_sync_state
         (connection_id, provider, enabled, last_started_at, last_success_at,
          participant_count, signal_count, updated_at)
         VALUES ('connection-synthetic', 'jellyfin', 1, '2026-01-01T00:00:00Z',
                 '2026-01-01T00:05:00Z', 1, 1, '2026-01-01T00:05:00Z')",
    )
    .execute(&mut *conn)
    .await
    .expect("seed a clean sweep");
    sqlx::query(
        "INSERT INTO media_server_user_media_signals
         (id, connection_id, provider, external_user_id, scryer_user_id, provider_item_id,
          kind, played, play_count)
         VALUES ('signal-synthetic', 'connection-synthetic', 'jellyfin', 'jf-user-synthetic',
                 'user-synthetic', 'jf-movie-synthetic', 'movie', 1, 1)",
    )
    .execute(&mut *conn)
    .await
    .expect("seed a stored signal");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0325_media_server_signal_roster.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0325 should apply");

    // Nothing is backfilled: no link counts as read until a sweep reads it.
    let (roster,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM media_server_signal_roster")
        .fetch_one(&mut *conn)
        .await
        .expect("count roster rows");
    assert_eq!(roster, 0);
    let (signals,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM media_server_user_media_signals")
        .fetch_one(&mut *conn)
        .await
        .expect("count signal rows");
    assert_eq!(signals, 1, "existing signals are untouched");
    // Nor is any audience: the anonymous facts stay unknown until a sweep
    // reads every account.
    let (plays,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM media_server_audience_plays")
        .fetch_one(&mut *conn)
        .await
        .expect("count audience plays");
    let (reads,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM media_server_audience_reads")
        .fetch_one(&mut *conn)
        .await
        .expect("count audience reads");
    assert_eq!((plays, reads), (0, 0), "the audience starts empty");
    sqlx::query(
        "INSERT INTO media_server_audience_plays
         (connection_id, external_account_id, provider_item_id, kind, play_count)
         VALUES ('connection-synthetic', 'account-synthetic', 'jf-movie-synthetic', 'show', 1)",
    )
    .execute(&mut *conn)
    .await
    .expect_err("an audience play is a movie or an episode");
    sqlx::query(
        "INSERT INTO media_server_signal_roster
         (connection_id, link_id, external_user_id, scryer_user_id, sweep_started_at, read_at)
         VALUES ('connection-synthetic', '', 'jf-user-synthetic', 'user-synthetic',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(&mut *conn)
    .await
    .expect_err("a roster row must name the link it read through");
}

#[tokio::test]
async fn migration_0326_drops_stored_graphs_and_keeps_failed_runs_for_their_retry_wait() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("library-graph-0326.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("library graph connection");

    // Return the schema to its pre-0326 shape with one complete graph and one
    // failed run on record, then replay the migration over them.
    sqlx::raw_sql(
        "DROP TABLE discovery_library_graph_payloads;
         CREATE TABLE discovery_library_graph_nodes (
             run_id TEXT NOT NULL REFERENCES discovery_library_graph_runs(id) ON DELETE CASCADE,
             subject_key TEXT NOT NULL,
             target_key TEXT NOT NULL,
             cluster_id INTEGER NOT NULL,
             title_ids_json TEXT NOT NULL DEFAULT '[]',
             PRIMARY KEY (run_id, subject_key)
         );
         CREATE TABLE discovery_library_graph_edges (
             run_id TEXT NOT NULL REFERENCES discovery_library_graph_runs(id) ON DELETE CASCADE,
             from_key TEXT NOT NULL,
             to_key TEXT NOT NULL,
             weight REAL NOT NULL,
             kinds_json TEXT NOT NULL DEFAULT '[]',
             PRIMARY KEY (run_id, from_key, to_key)
         );
         CREATE TABLE discovery_library_graph_clusters (
             run_id TEXT NOT NULL REFERENCES discovery_library_graph_runs(id) ON DELETE CASCADE,
             cluster_id INTEGER NOT NULL,
             label_key TEXT,
             label TEXT NOT NULL,
             medoid TEXT NOT NULL,
             size INTEGER NOT NULL,
             PRIMARY KEY (run_id, cluster_id)
         );
         INSERT INTO discovery_library_graph_runs
             (id, facet, axis, status, started_at, completed_at)
         VALUES ('graph-complete', 'movie', 'SEMANTIC', 'complete',
                 '2026-01-01T00:00:00Z', '2026-01-01T00:01:00Z');
         INSERT INTO discovery_library_graph_runs
             (id, facet, axis, status, error_code, retry_after_seconds, started_at, completed_at)
         VALUES ('graph-failed', 'movie', 'SEMANTIC', 'failed', 'LIBRARY_GRAPH_GATEWAY_QUEUE_FULL',
                 21600, '2026-01-02T00:00:00Z', '2026-01-02T00:01:00Z');
         INSERT INTO discovery_library_graph_nodes (run_id, subject_key, target_key, cluster_id)
         VALUES ('graph-complete', 'tmdb:movie:1', 'tmdb:movie:1', 0);
         INSERT INTO discovery_library_graph_edges (run_id, from_key, to_key, weight)
         VALUES ('graph-complete', 'tmdb:movie:1', 'tmdb:movie:2', 0.9);
         INSERT INTO discovery_library_graph_clusters (run_id, cluster_id, label, medoid, size)
         VALUES ('graph-complete', 0, 'Synthetic Cluster', 'tmdb:movie:1', 1);",
    )
    .execute(&mut *conn)
    .await
    .expect("restore the pre-0326 shape");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0326_discovery_library_graph_payload.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0326 should apply");

    // The complete run went with its graph, so the next sync builds the
    // facet; the failure still carries the gateway's wait.
    let runs: Vec<(String, Option<i64>)> = sqlx::query_as(
        "SELECT id, retry_after_seconds FROM discovery_library_graph_runs ORDER BY id",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read runs");
    assert_eq!(runs, vec![("graph-failed".to_string(), Some(21600))]);
    let (old_tables,): (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name IN
         ('discovery_library_graph_nodes', 'discovery_library_graph_edges',
          'discovery_library_graph_clusters')",
    )
    .fetch_one(&mut *conn)
    .await
    .expect("list tables");
    assert_eq!(old_tables, 0);
    let (payloads,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM discovery_library_graph_payloads")
            .fetch_one(&mut *conn)
            .await
            .expect("count payloads");
    assert_eq!(payloads, 0);
    sqlx::query(
        "INSERT INTO discovery_library_graph_payloads (run_id, payload)
         VALUES ('graph-missing', x'00')",
    )
    .execute(&mut *conn)
    .await
    .expect_err("a payload belongs to a stored run");
}

/// Migration 0330: the same-tier upgrade delta moves from the global
/// `acquisition.same_tier_min_delta` setting into each quality profile.
///
/// An instance on the default leaves every profile without the key, so no
/// profile's convergence fingerprint moves. An instance that had changed the
/// setting carries that value into every profile that has none of its own.
#[tokio::test]
async fn migration_0330_carries_only_a_changed_global_delta_into_profiles() {
    const SCHEMA: &str = r#"CREATE TABLE quality_profiles (
               id TEXT PRIMARY KEY,
               scoring_config TEXT NOT NULL DEFAULT '{}'
           );
           CREATE TABLE settings_definitions (
               id TEXT PRIMARY KEY,
               key_name TEXT NOT NULL
           );
           CREATE TABLE settings_values (
               id TEXT PRIMARY KEY,
               setting_definition_id TEXT NOT NULL,
               scope TEXT NOT NULL,
               scope_id TEXT,
               value_json TEXT NOT NULL,
               updated_at TEXT NOT NULL
           );
           INSERT INTO settings_definitions (id, key_name) VALUES
             ('def-delta', 'acquisition.same_tier_min_delta');
           INSERT INTO quality_profiles (id, scoring_config) VALUES
             ('plain', '{"scoring_persona":"balanced","cutoff_tier":"1080P"}'),
             ('own-value', '{"min_upgrade_score_delta":40}'),
             ('empty', '{}');"#;
    const MIGRATION: &str = include_str!(
        "../../../scryer/src/db/migrations/0330_quality_profile_min_upgrade_score_delta.sql"
    );

    async fn run(global: Option<&str>) -> Vec<(String, Option<i64>)> {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("migration test database should open");
        sqlx::raw_sql(SCHEMA)
            .execute(&pool)
            .await
            .expect("fixture should initialize");
        if let Some(value) = global {
            sqlx::query(
                "INSERT INTO settings_values
                     (id, setting_definition_id, scope, scope_id, value_json, updated_at)
                 VALUES ('val-delta', 'def-delta', 'system', NULL, ?1, '2026-01-01T00:00:00Z')",
            )
            .bind(value)
            .execute(&pool)
            .await
            .expect("seed the global delta");
        }
        for _ in 0..2 {
            sqlx::raw_sql(MIGRATION)
                .execute(&pool)
                .await
                .expect("migration 0330 should apply and re-apply");
        }
        // The old row stays where it was.
        let rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM settings_values")
            .fetch_one(&pool)
            .await
            .expect("count setting rows");
        assert_eq!(rows, i64::from(global.is_some()));
        let persona: Option<String> = sqlx::query_scalar(
            "SELECT json_extract(scoring_config, '$.scoring_persona')
               FROM quality_profiles WHERE id = 'plain'",
        )
        .fetch_one(&pool)
        .await
        .expect("persona should load");
        assert_eq!(persona.as_deref(), Some("balanced"));
        sqlx::query_as(
            "SELECT id, json_extract(scoring_config, '$.min_upgrade_score_delta')
               FROM quality_profiles ORDER BY id",
        )
        .fetch_all(&pool)
        .await
        .expect("deltas should load")
    }

    let untouched = vec![
        ("empty".to_string(), None),
        ("own-value".to_string(), Some(40)),
        ("plain".to_string(), None),
    ];
    assert_eq!(
        run(None).await,
        untouched,
        "no stored setting changes nothing"
    );
    assert_eq!(
        run(Some("120")).await,
        untouched,
        "the default stays absent so no fingerprint moves"
    );
    assert_eq!(
        run(Some("-5")).await,
        untouched,
        "a negative value is not carried"
    );
    assert_eq!(
        run(Some("\"5\"")).await,
        untouched,
        "only a stored number is carried"
    );
    assert_eq!(
        run(Some("5")).await,
        vec![
            ("empty".to_string(), Some(5)),
            ("own-value".to_string(), Some(40)),
            ("plain".to_string(), Some(5)),
        ],
        "a changed global delta reaches every profile without its own"
    );
}

/// Migration 0331: a title keeps one SMG id. A facet-kinded copy of the
/// `smg:title` id is dropped, a lone facet-kinded one becomes `title`, and the
/// rest of the stored ids keep their order.
#[tokio::test]
async fn migration_0331_folds_facet_kinded_smg_ids_onto_title() {
    const SCHEMA: &str = r#"CREATE TABLE titles (
               id TEXT PRIMARY KEY,
               external_ids TEXT NOT NULL DEFAULT '[]'
           );
           CREATE TABLE title_external_ids (
               id TEXT PRIMARY KEY,
               title_id TEXT NOT NULL,
               source TEXT NOT NULL,
               external_id TEXT NOT NULL,
               library_id TEXT,
               external_kind TEXT NOT NULL DEFAULT '',
               external_key TEXT
           );
           CREATE UNIQUE INDEX idx_title_external_ids_library_kind_lookup
               ON title_external_ids(library_id, source, external_kind, external_id);
           INSERT INTO titles (id, external_ids) VALUES
             ('both', '[{"source":"tmdb","kind":"movie","value":"1"},{"source":"smg","kind":"movie","value":"11"},{"source":"smg","kind":"title","value":"11"}]'),
             ('lone', '[{"source":"smg","kind":"series","value":"22"},{"source":"tvdb","kind":"series","value":"2"}]'),
             ('kindless', '[{"source":"smg","value":"33"}]');
           INSERT INTO title_external_ids VALUES
             ('r1', 'both', 'tmdb', '1', 'lib', 'movie', 'tmdb:movie:1'),
             ('r2', 'both', 'smg', '11', 'lib', 'movie', 'smg:movie:11'),
             ('r3', 'both', 'smg', '11', 'lib', 'title', 'smg:title:11'),
             ('r4', 'lone', 'smg', '22', 'lib', 'series', 'smg:series:22'),
             ('r5', 'lone', 'tvdb', '2', 'lib', 'series', 'tvdb:series:2'),
             ('r6', 'kindless', 'smg', '33', 'lib', '', 'smg:33');"#;
    const MIGRATION: &str =
        include_str!("../../../scryer/src/db/migrations/0331_smg_title_external_id_kind.sql");

    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("migration test database should open");
    sqlx::raw_sql(SCHEMA)
        .execute(&pool)
        .await
        .expect("fixture should initialize");
    for _ in 0..2 {
        sqlx::raw_sql(MIGRATION)
            .execute(&pool)
            .await
            .expect("migration 0331 should apply and re-apply");
    }

    let stored: Vec<(String, String)> =
        sqlx::query_as("SELECT id, external_ids FROM titles ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("titles should load");
    assert_eq!(
        stored,
        vec![
            (
                "both".to_string(),
                r#"[{"source":"tmdb","kind":"movie","value":"1"},{"source":"smg","kind":"title","value":"11"}]"#
                    .to_string()
            ),
            (
                "kindless".to_string(),
                r#"[{"source":"smg","value":"33"}]"#.to_string()
            ),
            (
                "lone".to_string(),
                r#"[{"source":"smg","kind":"title","value":"22"},{"source":"tvdb","kind":"series","value":"2"}]"#
                    .to_string()
            ),
        ]
    );

    let projection: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT id, external_kind, external_key FROM title_external_ids ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .expect("projection should load");
    assert_eq!(
        projection,
        vec![
            ("r1".into(), "movie".into(), "tmdb:movie:1".into()),
            ("r3".into(), "title".into(), "smg:title:11".into()),
            ("r4".into(), "title".into(), "smg:title:22".into()),
            ("r5".into(), "series".into(), "tvdb:series:2".into()),
            ("r6".into(), String::new(), "smg:33".into()),
        ]
    );
}

/// Migration 0397 keeps each rule set's newest three sources in their own
/// table and every history row without one.
#[tokio::test]
async fn migration_0397_keeps_the_newest_three_rule_sources() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("rule-history-0397.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("rule history connection");
    sqlx::raw_sql(
        "DROP TABLE rule_set_history_sources;
         DROP INDEX idx_rule_set_history_rule_set;
         DELETE FROM rule_set_history;
         ALTER TABLE rule_set_history ADD COLUMN rego_source TEXT;
         INSERT INTO rule_set_history (id, rule_set_id, action, rego_source, created_at) VALUES
            ('a1', 'a', 'created', 'a-one', '2026-01-01T00:00:00Z'),
            ('a2', 'a', 'updated', 'a-two', '2026-01-02T00:00:00Z'),
            ('a3', 'a', 'updated', 'a-three', '2026-01-03T00:00:00Z'),
            ('a4', 'a', 'disabled', NULL, '2026-01-04T00:00:00Z'),
            ('a5', 'a', 'updated', 'a-five', '2026-01-05T00:00:00Z'),
            ('b1', 'b', 'created', 'b-one', '2026-01-01T00:00:00Z');",
    )
    .execute(&mut *conn)
    .await
    .expect("restore the pre-0397 shape");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0397_rule_set_history_sources.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0397 should apply");

    let rows: Vec<(String, String, Option<Vec<u8>>)> = sqlx::query_as(
        "SELECT h.id, h.action, s.source FROM rule_set_history h
           LEFT JOIN rule_set_history_sources s ON s.history_id = h.id ORDER BY h.id",
    )
    .fetch_all(&mut *conn)
    .await
    .expect("read history");
    let row = |id: &str, action: &str, source: Option<&str>| {
        (
            id.to_string(),
            action.to_string(),
            source.map(|source| source.as_bytes().to_vec()),
        )
    };
    assert_eq!(
        rows,
        vec![
            row("a1", "created", None),
            row("a2", "updated", Some("a-two")),
            row("a3", "updated", Some("a-three")),
            row("a4", "disabled", None),
            row("a5", "updated", Some("a-five")),
            row("b1", "created", Some("b-one")),
        ]
    );

    let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(
        "EXPLAIN QUERY PLAN
         SELECT h.id FROM rule_set_history h
           JOIN rule_set_history_sources s ON s.history_id = h.id
          WHERE h.rule_set_id = ? ORDER BY h.created_at DESC, h.id DESC LIMIT 1",
    )
    .bind("a")
    .fetch_all(&mut *conn)
    .await
    .expect("plan");
    assert!(
        plan.iter()
            .any(|(_, _, _, detail)| detail.contains("idx_rule_set_history_rule_set")),
        "{plan:?}"
    );

    sqlx::query("DELETE FROM rule_set_history WHERE rule_set_id = 'a'")
        .execute(&mut *conn)
        .await
        .expect("history deletes");
    let left: Vec<String> = sqlx::query_scalar("SELECT history_id FROM rule_set_history_sources")
        .fetch_all(&mut *conn)
        .await
        .expect("sources left");
    assert_eq!(left, vec!["b1".to_string()], "a source goes with its row");
}

/// Migration 0338 moves `location_operations.plan_json` and
/// `media_files.analysis_json` into keyed blob tables, copying each stored
/// value as its plain UTF-8 bytes and leaving no row for an absent value. A
/// completed operation's plan is carried over like any other.
#[tokio::test]
async fn migration_0338_moves_plans_and_analyses_into_blob_tables() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("payload-blobs-0338.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("payload blob connection");

    let library_id =
        scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Series);
    let (root_folder_id,): (String,) =
        sqlx::query_as("SELECT id FROM library_roots WHERE library_id = ?1 LIMIT 1")
            .bind(&library_id)
            .fetch_one(&mut *conn)
            .await
            .expect("default series root should exist");

    // Return both owners to their pre-0338 shape, then seed legacy values.
    sqlx::raw_sql(
        "DROP TABLE location_operation_plans;
         DROP TABLE media_file_analyses;
         ALTER TABLE location_operations ADD COLUMN plan_json TEXT;
         ALTER TABLE media_files ADD COLUMN analysis_json TEXT;
         INSERT INTO location_operations (id, operation_type, execution_mode, plan_json)
         VALUES ('op-planned', 'root_move', 'catalog_only', '{\"titles\":[\"synthetic\"]}'),
                ('op-unplanned', 'root_move', 'catalog_only', NULL);",
    )
    .execute(&mut *conn)
    .await
    .expect("restore the pre-0338 shape");
    // Every finished operation keeps its plan, whatever its state and whether
    // or not it names a single source library.
    for (id, state, source_library_id) in [
        ("op-completed", "completed", Some(library_id.as_str())),
        (
            "op-warnings",
            "completed_with_warnings",
            Some(library_id.as_str()),
        ),
        ("op-completed-multi-source", "completed", None),
        ("op-failed", "failed", Some(library_id.as_str())),
        ("op-canceled", "canceled", Some(library_id.as_str())),
    ] {
        sqlx::query(
            "INSERT INTO location_operations
                 (id, operation_type, execution_mode, state, source_library_id, plan_json)
             VALUES (?1, 'root_move', 'catalog_only', ?2, ?3, '{\"titles\":[]}')",
        )
        .bind(id)
        .bind(state)
        .bind(source_library_id)
        .execute(&mut *conn)
        .await
        .expect("finished operation fixture should insert");
    }
    sqlx::query(
        "INSERT INTO titles (id, name, name_normalized, library_id, root_folder_id, facet, created_at)
         VALUES ('blob-title', 'Blob Fixture', 'blob fixture', ?1, ?2, 'series', '2026-01-01T00:00:00Z')",
    )
    .bind(&library_id)
    .bind(&root_folder_id)
    .execute(&mut *conn)
    .await
    .expect("title fixture should insert");
    for (id, analysis) in [
        ("media-analysed", Some(r#"{"audio_languages":["eng"]}"#)),
        ("media-null", None),
        ("media-blank", Some("  ")),
    ] {
        sqlx::query(
            "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, created_at, analysis_json)
             VALUES (?1, 'blob-title', '/synthetic/' || ?1 || '.mkv', 100, 'complete', '2026-01-01T00:00:00Z', ?2)",
        )
        .bind(id)
        .bind(analysis)
        .execute(&mut *conn)
        .await
        .expect("media file fixture should insert");
    }

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0338_payload_blob_tables.sql"
    ))
    .execute(&mut *conn)
    .await
    .expect("0338 should apply");

    let plans: Vec<(String, Vec<u8>)> =
        sqlx::query_as("SELECT operation_id, plan FROM location_operation_plans ORDER BY 1")
            .fetch_all(&mut *conn)
            .await
            .expect("read plans");
    assert_eq!(
        plans,
        vec![
            ("op-canceled".to_string(), br#"{"titles":[]}"#.to_vec()),
            ("op-completed".to_string(), br#"{"titles":[]}"#.to_vec()),
            (
                "op-completed-multi-source".to_string(),
                br#"{"titles":[]}"#.to_vec()
            ),
            ("op-failed".to_string(), br#"{"titles":[]}"#.to_vec()),
            (
                "op-planned".to_string(),
                br#"{"titles":["synthetic"]}"#.to_vec()
            ),
            ("op-warnings".to_string(), br#"{"titles":[]}"#.to_vec()),
        ]
    );
    let analyses: Vec<(String, Vec<u8>)> =
        sqlx::query_as("SELECT media_file_id, analysis FROM media_file_analyses ORDER BY 1")
            .fetch_all(&mut *conn)
            .await
            .expect("read analyses");
    assert_eq!(
        analyses,
        vec![(
            "media-analysed".to_string(),
            br#"{"audio_languages":["eng"]}"#.to_vec()
        )]
    );
    let (old_columns,): (i64,) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM pragma_table_info('location_operations') WHERE name = 'plan_json')
              + (SELECT COUNT(*) FROM pragma_table_info('media_files') WHERE name = 'analysis_json')",
    )
    .fetch_one(&mut *conn)
    .await
    .expect("list columns");
    assert_eq!(old_columns, 0);
    let (owners,): (i64,) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM location_operations) + (SELECT COUNT(*) FROM media_files)",
    )
    .fetch_one(&mut *conn)
    .await
    .expect("count owners");
    assert_eq!(owners, 10, "no operation row is dropped with its plan");

    sqlx::query(
        "INSERT INTO media_file_analyses (media_file_id, analysis) VALUES ('missing', x'00')",
    )
    .execute(&mut *conn)
    .await
    .expect_err("an analysis belongs to a stored media file");
    sqlx::query(
        "INSERT INTO location_operation_plans (operation_id, plan) VALUES ('missing', x'00')",
    )
    .execute(&mut *conn)
    .await
    .expect_err("a plan belongs to a stored operation");
    sqlx::raw_sql(
        "DELETE FROM media_files WHERE id = 'media-analysed';
         DELETE FROM location_operations;",
    )
    .execute(&mut *conn)
    .await
    .expect("owners delete");
    let (left,): (i64,) = sqlx::query_as(
        "SELECT (SELECT COUNT(*) FROM media_file_analyses) + (SELECT COUNT(*) FROM location_operation_plans)",
    )
    .fetch_one(&mut *conn)
    .await
    .expect("count blobs");
    assert_eq!(left, 0);
}

#[tokio::test]
async fn migration_0342_adds_requested_audio_language_columns() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("requested-audio-0342.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();

    for (table, columns) in [
        (
            "media_requests",
            [
                "requested_required_audio_languages_json",
                "requested_preferred_audio_languages_json",
            ],
        ),
        (
            "list_subscription_routes",
            [
                "required_audio_languages_json",
                "preferred_audio_languages_json",
            ],
        ),
    ] {
        let found: Vec<(String, i64)> =
            sqlx::query_as("SELECT name, \"notnull\" FROM pragma_table_info(?1)")
                .bind(table)
                .fetch_all(&pool)
                .await
                .expect("read columns");
        for column in columns {
            let (_, not_null) = found
                .iter()
                .find(|(name, _)| name == column)
                .unwrap_or_else(|| panic!("{table}.{column} should exist after 0342"));
            assert_eq!(*not_null, 0, "{table}.{column} is nullable: NULL inherits");
        }
    }
}

#[tokio::test]
async fn migration_0345_adds_nullable_solver_reach_through_column() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(
        directory
            .path()
            .join("proxy-reach-through-0345.db")
            .to_string_lossy(),
    )
    .await
    .expect("migrations should apply");
    let pool = services.pool().clone();

    let found: Vec<(String, i64)> =
        sqlx::query_as("SELECT name, \"notnull\" FROM pragma_table_info('proxy_configs')")
            .fetch_all(&pool)
            .await
            .expect("read columns");
    let (_, not_null) = found
        .iter()
        .find(|(name, _)| name == "reach_through_proxy_config_id")
        .expect("proxy_configs.reach_through_proxy_config_id should exist after 0345");
    assert_eq!(*not_null, 0, "NULL keeps the solver reached directly");

    let indexes: Vec<(String,)> =
        sqlx::query_as("SELECT name FROM pragma_index_list('proxy_configs')")
            .fetch_all(&pool)
            .await
            .expect("read indexes");
    assert!(
        indexes
            .iter()
            .any(|(name,)| name == "idx_proxy_configs_reach_through"),
        "the solver reference count is index-served"
    );
}

#[test]
fn migration_0345_is_registered_for_sqlite_and_postgres() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("crate should live under repo/crates");
    let manifest =
        std::fs::read_to_string(repo_root.join("crates/scryer/src/db/migration_manifest.toml"))
            .expect("migration manifest should load");
    for file in [
        "migrations/0345_proxy_reach_through.sql",
        "postgres/migrations/0345_proxy_reach_through.sql",
    ] {
        assert!(
            manifest.contains(&format!("file = \"{file}\"")),
            "{file} should be registered"
        );
        let sql = std::fs::read_to_string(repo_root.join("crates/scryer/src/db").join(file))
            .unwrap_or_else(|error| panic!("{file} should load: {error}"));
        assert!(sql.contains("reach_through_proxy_config_id"), "{file}");
        assert!(sql.contains("idx_proxy_configs_reach_through"), "{file}");
    }
}

#[tokio::test]
async fn migration_0346_gives_a_fresh_install_onboarding() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let services = SqliteServices::new(directory.path().join("ui-tours-0346.db").to_string_lossy())
        .await
        .expect("migrations should apply");
    let (users, tours): (i64, i64) =
        sqlx::query_as("SELECT (SELECT COUNT(*) FROM users), (SELECT COUNT(*) FROM user_ui_tours)")
            .fetch_one(services.pool())
            .await
            .expect("count users and tours");
    assert!(users >= 1, "the bootstrap administrator exists");
    assert_eq!(tours, 0, "no title yet, so nobody counts as onboarded");
}

#[tokio::test]
async fn migration_0346_marks_existing_accounts_onboarded_when_the_instance_holds_titles() {
    let db = std::env::temp_dir().join(format!(
        "scryer_migration_0346_ui_tours_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("pre-0346 database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(345), true)
        .await
        .expect("migrations through 0345 should apply");

    let library_id = scryer_domain::default_library_id_for_facet(&scryer_domain::MediaFacet::Movie);
    let (root_folder_id,): (String,) = sqlx::query_as(
        "SELECT id FROM library_roots WHERE library_id = ? ORDER BY is_default DESC, path LIMIT 1",
    )
    .bind(&library_id)
    .fetch_one(&pool)
    .await
    .expect("default movie root should exist");
    sqlx::query(
        "INSERT INTO users (id, username, status, created_at, updated_at)
         VALUES ('tour-existing-user', 'tour_existing_user', 'active', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("seed an existing account");
    sqlx::query(
        "INSERT INTO titles (
            id, name, name_normalized, library_id, facet, monitored, status,
            tags, external_ids, root_folder_id, genres, created_at
         ) VALUES ('tour-existing-title', 'Lanternwick Drift', 'lanternwick drift', ?, 'movie', 1,
                   'active', '[]', '[]', ?, '[]', '2026-01-01T00:00:00Z')",
    )
    .bind(&library_id)
    .bind(&root_folder_id)
    .execute(&pool)
    .await
    .expect("seed an existing title");

    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0346_user_ui_tours.sql"
    ))
    .execute(&pool)
    .await
    .expect("0346 should apply");

    let onboarded: Vec<(String, String, String)> = sqlx::query_as(
        "SELECT user_id, tour_id, outcome FROM user_ui_tours WHERE user_id = 'tour-existing-user'",
    )
    .fetch_all(&pool)
    .await
    .expect("read tours");
    assert_eq!(
        onboarded,
        [(
            "tour-existing-user".to_string(),
            "onboarding".to_string(),
            "completed".to_string()
        )]
    );
    let _ = std::fs::remove_file(&db);
}

#[test]
fn migration_0346_is_registered_for_sqlite_and_postgres() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("crate should live under repo/crates");
    let manifest =
        std::fs::read_to_string(repo_root.join("crates/scryer/src/db/migration_manifest.toml"))
            .expect("migration manifest should load");
    for file in [
        "migrations/0346_user_ui_tours.sql",
        "postgres/migrations/0346_user_ui_tours.sql",
    ] {
        assert!(
            manifest.contains(&format!("file = \"{file}\"")),
            "{file} should be registered"
        );
        let sql = std::fs::read_to_string(repo_root.join("crates/scryer/src/db").join(file))
            .unwrap_or_else(|error| panic!("{file} should load: {error}"));
        assert!(sql.contains("CREATE TABLE user_ui_tours"), "{file}");
        assert!(sql.contains("EXISTS (SELECT 1 FROM titles)"), "{file}");
    }
}

/// A database at 0.23.3's last migration, with foreign keys enforced.
async fn pool_at_release_0_23_3(directory: &tempfile::TempDir, name: &str) -> sqlx::SqlitePool {
    let db = directory.path().join(name);
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect(&sqlite_url_with_create(db.to_string_lossy().as_ref()))
        .await
        .expect("migration test database should open");
    crate::migrations::replay_source_catalog_for_fresh_install(&pool, Some(376), true)
        .await
        .expect("0376 fixture schema should install");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .expect("enforce foreign keys");
    pool
}

const RELEASE_0_23_4_MIGRATION: &str =
    include_str!("../../../scryer/src/db/migrations/0377_release_0_23_4.sql");

#[tokio::test]
async fn migration_0377_keeps_saved_preferences_and_saved_filters_follow_their_user() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let pool = pool_at_release_0_23_3(&directory, "saved-filters-0377.db").await;
    for statement in [
        "INSERT INTO users (id, username, status, created_at, updated_at)
         VALUES ('filter-user', 'filter-user', 'active',
                 '2026-11-01T00:00:00Z', '2026-11-01T00:00:00Z')",
        "INSERT INTO user_ui_settings (user_id, hide_sponsor_button) VALUES ('filter-user', 1)",
    ] {
        sqlx::query(statement)
            .execute(&pool)
            .await
            .expect("seed a user with saved preferences");
    }

    sqlx::raw_sql(RELEASE_0_23_4_MIGRATION)
        .execute(&pool)
        .await
        .expect("0377 should apply");

    let preferences: (i64, i64) = sqlx::query_as(
        "SELECT hide_sponsor_button, restore_last_catalog_filters
           FROM user_ui_settings WHERE user_id = 'filter-user'",
    )
    .fetch_one(&pool)
    .await
    .expect("read preferences");
    assert_eq!(preferences, (1, 1), "the new preference starts on");

    let insert = "INSERT INTO user_saved_filters (
                      id, user_id, scope, name, name_key, conditions_json,
                      created_at, updated_at
                  ) VALUES (?, 'filter-user', 'movies', ?, ?, '{}',
                            '2026-11-01T00:00:00Z', '2026-11-01T00:00:00Z')";
    for (id, name) in [("one", "Alpha"), ("two", "Bravo")] {
        sqlx::query(insert)
            .bind(id)
            .bind(name)
            .bind(name.to_lowercase())
            .execute(&pool)
            .await
            .expect("save a filter");
    }
    assert!(
        sqlx::query(insert)
            .bind("four")
            .bind("ALPHA")
            .bind("alpha")
            .execute(&pool)
            .await
            .is_err(),
        "names are unique per user and scope"
    );

    // One default per page, replaced in place; a filter saved on Movies may
    // be the Wanted default too.
    let set_default = "INSERT INTO user_saved_filter_defaults (user_id, surface, saved_filter_id)
         VALUES ('filter-user', ?, ?)
         ON CONFLICT (user_id, surface) DO UPDATE SET saved_filter_id = excluded.saved_filter_id";
    for (surface, filter) in [("movies", "one"), ("wanted", "one"), ("wanted", "two")] {
        sqlx::query(set_default)
            .bind(surface)
            .bind(filter)
            .execute(&pool)
            .await
            .expect("set a default");
    }
    let defaults: Vec<(String, String)> = sqlx::query_as(
        "SELECT surface, saved_filter_id FROM user_saved_filter_defaults ORDER BY surface",
    )
    .fetch_all(&pool)
    .await
    .expect("read defaults");
    assert_eq!(
        defaults,
        vec![
            ("movies".to_string(), "one".to_string()),
            ("wanted".to_string(), "two".to_string())
        ]
    );
    sqlx::query("DELETE FROM user_saved_filters WHERE id = 'two'")
        .execute(&pool)
        .await
        .expect("delete the filter");
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM user_saved_filter_defaults")
        .fetch_one(&pool)
        .await
        .expect("count defaults");
    assert_eq!(remaining, 1, "a deleted filter stops being a default");

    sqlx::query("DELETE FROM users WHERE id = 'filter-user'")
        .execute(&pool)
        .await
        .expect("delete the user");
    for table in ["user_saved_filters", "user_saved_filter_defaults"] {
        let remaining: i64 =
            sqlx::query_scalar(sqlx::AssertSqlSafe(format!("SELECT COUNT(*) FROM {table}")))
                .fetch_one(&pool)
                .await
                .expect("count rows");
        assert_eq!(remaining, 0, "{table} rows go with their user");
    }
}

#[tokio::test]
async fn migration_0377_media_file_sources_follow_their_media_file() {
    let directory = tempfile::tempdir().expect("synthetic schema fixture");
    let pool = pool_at_release_0_23_3(&directory, "media-file-sources-0377.db").await;
    // The media file stands alone; only the source's own key is under test.
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&pool)
        .await
        .expect("relax foreign keys for the seed");
    sqlx::query(
        "INSERT INTO media_files (id, title_id, file_path, size_bytes, scan_status, created_at)
         VALUES ('encode-file', 'synthetic-title', '/synthetic/Sample.Film.2001.mkv', 8000,
                 'scanned', '2026-11-01T00:00:00Z')",
    )
    .execute(&pool)
    .await
    .expect("seed a media file");
    sqlx::raw_sql(RELEASE_0_23_4_MIGRATION)
        .execute(&pool)
        .await
        .expect("0377 should apply");
    sqlx::query("PRAGMA foreign_keys = ON")
        .execute(&pool)
        .await
        .expect("enforce foreign keys");

    let insert = "INSERT INTO media_file_sources (
                      media_file_id, kind, file_path, size_bytes, scan_status, recorded_at
                  ) VALUES (?, 'external_encode', '/synthetic/Sample.Film.2001.mkv', 30000,
                            'scanned', '2026-11-02T00:00:00Z')";
    sqlx::query(insert)
        .bind("encode-file")
        .execute(&pool)
        .await
        .expect("record a source");
    assert!(
        sqlx::query(insert)
            .bind("encode-file")
            .execute(&pool)
            .await
            .is_err(),
        "a file has at most one source"
    );
    assert!(
        sqlx::query(insert)
            .bind("missing-file")
            .execute(&pool)
            .await
            .is_err(),
        "a source needs its media file"
    );

    sqlx::query("DELETE FROM media_files WHERE id = 'encode-file'")
        .execute(&pool)
        .await
        .expect("delete the media file");
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM media_file_sources")
        .fetch_one(&pool)
        .await
        .expect("count sources");
    assert_eq!(remaining, 0, "a source goes with its media file");
}

#[test]
fn migration_0377_builds_transcode_jobs_and_run_facts_whole_on_both_engines() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let db = manifest_dir
        .parent()
        .expect("crate should live under crates")
        .join("scryer/src/db");
    for file in [
        "migrations/0377_release_0_23_4.sql",
        "postgres/migrations/0377_release_0_23_4.sql",
    ] {
        let sql = std::fs::read_to_string(db.join(file)).expect("migration should load");
        for expected in [
            "import_id",
            "disc_json",
            "(media_file_id IS NULL) <> (import_id IS NULL)",
            "CREATE UNIQUE INDEX idx_transcode_jobs_open_import",
            "ALTER TABLE workflow_operations ADD COLUMN outcome_facts_json TEXT",
            "ALTER TABLE workflow_operations ADD COLUMN transcode_job_id TEXT",
            "idx_workflow_operations_transcode_job",
        ] {
            assert!(sql.contains(expected), "{file}: {expected}");
        }
        // The tables 0377 creates are built whole, not altered after.
        for table in [
            "transcode_jobs",
            "transcode_workers",
            "transcode_ssh_hosts",
            "transcode_profiles",
        ] {
            assert!(
                !sql.contains(&format!("ALTER TABLE {table} ")),
                "{file}: {table} is altered"
            );
            assert!(
                !sql.contains(&format!("ALTER TABLE {table}\n")),
                "{file}: {table} is altered"
            );
        }
    }
}

#[test]
fn migration_0377_is_registered_for_sqlite_and_postgres() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let repo_root = manifest_dir
        .parent()
        .and_then(std::path::Path::parent)
        .expect("crate should live under repo/crates");
    let manifest =
        std::fs::read_to_string(repo_root.join("crates/scryer/src/db/migration_manifest.toml"))
            .expect("migration manifest should load");
    for file in [
        "migrations/0377_release_0_23_4.sql",
        "postgres/migrations/0377_release_0_23_4.sql",
    ] {
        assert!(
            manifest.contains(&format!("file = \"{file}\"")),
            "{file} should be registered"
        );
        let sql = std::fs::read_to_string(repo_root.join("crates/scryer/src/db").join(file))
            .unwrap_or_else(|error| panic!("{file} should load: {error}"));
        for expected in [
            "CREATE TABLE user_saved_filters",
            "ON DELETE CASCADE",
            "restore_last_catalog_filters",
            "CREATE TABLE user_saved_filter_defaults",
            "PRIMARY KEY (user_id, surface)",
            "DROP COLUMN is_default",
            "CREATE TABLE media_file_sources",
            "REFERENCES media_files(id) ON DELETE CASCADE",
        ] {
            assert!(sql.contains(expected), "{file}: {expected}");
        }
    }
}

#[test]
fn migration_0378_dismisses_old_failures_on_both_engines() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let db = manifest_dir
        .parent()
        .expect("crate should live under crates")
        .join("scryer/src/db");
    let manifest =
        std::fs::read_to_string(db.join("migration_manifest.toml")).expect("manifest should load");
    for file in [
        "migrations/0378_job_run_failure_dismissal.sql",
        "postgres/migrations/0378_job_run_failure_dismissal.sql",
    ] {
        assert!(manifest.contains(&format!("file = \"{file}\"")), "{file}");
        let sql = std::fs::read_to_string(db.join(file)).expect("migration should load");
        for expected in [
            "ADD COLUMN dismissed_at",
            "SET dismissed_at = updated_at",
            "idx_workflow_operations_undismissed_failures",
        ] {
            assert!(sql.contains(expected), "{file} should contain {expected}");
        }
    }
}

#[tokio::test]
async fn migration_0378_counts_earlier_failures_as_dismissed() {
    let directory = tempfile::tempdir().expect("temp dir");
    let pool = pool_at_release_0_23_3(&directory, "failure-dismissal-0378.db").await;
    sqlx::raw_sql(RELEASE_0_23_4_MIGRATION)
        .execute(&pool)
        .await
        .expect("0377 should apply");
    for (id, status) in [("old-failure", "failed"), ("old-success", "completed")] {
        sqlx::query(
            "INSERT INTO workflow_operations
                 (id, operation_type, status, job_key, started_at, created_at, updated_at)
             VALUES (?, 'transcode', ?, 'transcode', ?, ?, ?)",
        )
        .bind(id)
        .bind(status)
        .bind("2026-12-01T00:00:00+00:00")
        .bind("2026-12-01T00:00:00+00:00")
        .bind("2026-12-01T00:05:00+00:00")
        .execute(&pool)
        .await
        .expect("seed run");
    }
    sqlx::raw_sql(include_str!(
        "../../../scryer/src/db/migrations/0378_job_run_failure_dismissal.sql"
    ))
    .execute(&pool)
    .await
    .expect("0378 should apply");
    let rows: Vec<(String, Option<String>)> =
        sqlx::query_as("SELECT id, dismissed_at FROM workflow_operations ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("read runs");
    assert_eq!(
        rows,
        [
            (
                "old-failure".to_string(),
                Some("2026-12-01T00:05:00+00:00".to_string())
            ),
            ("old-success".to_string(), None),
        ]
    );
}

#[test]
fn migration_0377_gives_transcode_profiles_a_kind_on_both_engines() {
    let manifest_dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let db = manifest_dir
        .parent()
        .expect("crate should live under crates")
        .join("scryer/src/db");
    for (file, expected) in [
        (
            "migrations/0377_release_0_23_4.sql",
            ["kind TEXT NOT NULL", "level TEXT,", "expert_json TEXT,"],
        ),
        (
            "postgres/migrations/0377_release_0_23_4.sql",
            ["kind text NOT NULL", "level text,", "expert_json text,"],
        ),
    ] {
        let sql = std::fs::read_to_string(db.join(file)).expect("migration should load");
        let start = sql
            .find("-- section: transcode_profiles\n")
            .expect("the transcode_profiles section");
        let section = &sql[start..];
        let section = &section[..section
            .find("-- section: transcode_workers\n")
            .expect("the next section")];
        for expected in expected {
            assert!(section.contains(expected), "{file}: {expected}");
        }
    }
}

#[tokio::test]
async fn migration_0377_keeps_a_remux_profile_without_a_level() {
    let directory = tempfile::tempdir().expect("temp dir");
    let pool = pool_at_release_0_23_3(&directory, "transcode-profile-kind-0377.db").await;
    sqlx::raw_sql(RELEASE_0_23_4_MIGRATION)
        .execute(&pool)
        .await
        .expect("0377 should apply");
    for statement in [
        "INSERT INTO transcode_profiles
             (id, name, kind, level, video_json, audio_json, expert_json, revision,
              created_at, updated_at)
         VALUES ('synthetic-expert', 'Synthetic', 'encode', 'expert', NULL,
                 NULL, '{}', 3, '2026-12-01T00:00:00Z', '2026-12-02T00:00:00Z')",
        "INSERT INTO transcode_profiles
             (id, name, kind, level, revision, created_at, updated_at)
         VALUES ('synthetic-remux', 'Remux', 'remux', NULL, 1,
                 '2026-12-03T00:00:00Z', '2026-12-03T00:00:00Z')",
        "INSERT INTO quality_profile_transcoding
             (quality_profile_id, transcode_profile_id, original, updated_at)
         VALUES ('synthetic-quality', 'synthetic-remux', 'keep', '2026-12-03T00:00:00Z')",
    ] {
        sqlx::query(statement)
            .execute(&pool)
            .await
            .expect("seed profiles and a choice");
    }

    let profiles: Vec<(String, String, Option<String>, Option<String>)> =
        sqlx::query_as("SELECT id, kind, level, expert_json FROM transcode_profiles ORDER BY id")
            .fetch_all(&pool)
            .await
            .expect("read profiles");
    assert_eq!(
        profiles,
        [
            (
                "synthetic-expert".to_string(),
                "encode".to_string(),
                Some("expert".to_string()),
                Some("{}".to_string()),
            ),
            (
                "synthetic-remux".to_string(),
                "remux".to_string(),
                None,
                None
            ),
        ]
    );

    let without_kind = sqlx::query(
        "INSERT INTO transcode_profiles
             (id, name, level, revision, created_at, updated_at)
         VALUES ('synthetic-kindless', 'Kindless', 'simple', 1,
                 '2026-12-03T00:00:00Z', '2026-12-03T00:00:00Z')",
    )
    .execute(&pool)
    .await;
    assert!(without_kind.is_err(), "every profile has a kind");
    let missing = sqlx::query(
        "INSERT INTO quality_profile_transcoding
             (quality_profile_id, transcode_profile_id, original, updated_at)
         VALUES ('other-quality', 'no-such-profile', 'keep', '2026-12-03T00:00:00Z')",
    )
    .execute(&pool)
    .await;
    assert!(missing.is_err(), "the reference is enforced");
    let duplicate = sqlx::query(
        "INSERT INTO transcode_profiles
             (id, name, kind, level, revision, created_at, updated_at)
         VALUES ('synthetic-other', 'SYNTHETIC', 'encode', 'simple', 1,
                 '2026-12-03T00:00:00Z', '2026-12-03T00:00:00Z')",
    )
    .execute(&pool)
    .await;
    assert!(duplicate.is_err(), "names stay unique ignoring case");
}

/// Runs 0388 against a settings table seeded the way a 0.24.0 install left
/// it, and reads back the default profile it made.
async fn default_profile_after_0388(
    conn: &mut sqlx::SqliteConnection,
    services: &SqliteServices,
    legacy_value: Option<&str>,
) -> Vec<scryer_application::subtitles::profiles::SubtitleProfileItem> {
    sqlx::query("DROP INDEX IF EXISTS idx_subtitle_downloads_file_path")
        .execute(&mut *conn)
        .await
        .expect("drop the 0388 index");
    for table in [
        "subtitle_upgrades",
        "subtitle_missing_rebuilds",
        "subtitle_missing_marks",
        "subtitle_missing",
        "title_subtitle_profiles",
        "library_subtitle_profiles",
        "subtitle_language_profiles",
    ] {
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP TABLE IF EXISTS {table}")))
            .execute(&mut *conn)
            .await
            .expect("drop the 0388 tables");
    }
    sqlx::query("DELETE FROM settings_definitions WHERE key_name = 'subtitles.languages'")
        .execute(&mut *conn)
        .await
        .expect("clear the setting");
    // Foreign keys are off, so an earlier round's value outlives its setting.
    sqlx::query("DELETE FROM settings_values WHERE id = 'val-subtitle-languages'")
        .execute(&mut *conn)
        .await
        .expect("clear the saved value");
    sqlx::query(
        "INSERT INTO settings_definitions
         (id, category, scope, key_name, data_type, default_value_json, is_sensitive,
          created_at, updated_at)
         VALUES ('def-subtitle-languages', 'subtitles', 'system', 'subtitles.languages',
                 'json', '[]', 0, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
    )
    .execute(&mut *conn)
    .await
    .expect("seed the 0.24.0 setting");
    if let Some(value) = legacy_value {
        sqlx::query(
            "INSERT INTO settings_values
             (id, setting_definition_id, scope, scope_id, value_json, source,
              updated_by_user_id, created_at, updated_at)
             VALUES ('val-subtitle-languages', 'def-subtitle-languages', 'system', NULL, ?,
                     'user', NULL, '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
        )
        .bind(value)
        .execute(&mut *conn)
        .await
        .expect("seed the saved languages");
    }
    // Comments go first: one of them holds a semicolon.
    let source =
        include_str!("../../../scryer/src/db/migrations/0390_subtitle_language_profiles.sql")
            .lines()
            .filter(|line| !line.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
    for statement in source
        .split(';')
        .map(str::to_string)
        .filter(|statement| !statement.trim().is_empty())
    {
        sqlx::query(sqlx::AssertSqlSafe(statement.clone()))
            .execute(&mut *conn)
            .await
            .unwrap_or_else(|error| panic!("0390 should apply: {error}\n{statement}"));
    }
    let left: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM settings_definitions WHERE key_name = 'subtitles.languages'",
    )
    .fetch_one(&mut *conn)
    .await
    .unwrap();
    assert_eq!(left, 0, "the setting is retired with its value");
    let rebuilds: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM subtitle_missing_rebuilds WHERE scope = 'all'")
            .fetch_one(&mut *conn)
            .await
            .unwrap();
    assert_eq!(rebuilds, 1, "the first rebuild builds the list");

    let store = SubtitleWantedStore::new(services.datastore());
    let profiles = scryer_application::SubtitleWantedRepository::list_subtitle_profiles(&store)
        .await
        .expect("read profiles");
    assert_eq!(profiles.len(), 1);
    let profile = scryer_application::subtitles::profiles::normalize_profile(profiles[0].clone());
    assert!(profile.is_default());
    assert_eq!(
        profile.cutoff,
        scryer_application::subtitles::profiles::SubtitleProfileCutoff::None
    );
    profile.items
}

#[tokio::test]
async fn migration_0390_keeps_the_saved_subtitle_languages_as_the_default_profile() {
    use scryer_application::subtitles::profiles::{SubtitleAudioCondition, SubtitleProfileItem};
    use scryer_application::subtitles::wanted::{SubtitleHearingImpaired, SubtitleLanguagePref};

    let db = std::env::temp_dir().join(format!(
        "scryer_subtitle_profiles_migration_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();
    let mut conn = pool.acquire().await.expect("connection");
    sqlx::query("PRAGMA foreign_keys = OFF")
        .execute(&mut *conn)
        .await
        .unwrap();

    let item = |code: &str, hearing_impaired, forced| SubtitleProfileItem {
        language: SubtitleLanguagePref {
            code: code.to_string(),
            hearing_impaired,
            forced,
        },
        audio: SubtitleAudioCondition::Any,
    };
    // Every mode, a forced row, and the boolean an older release saved.
    let saved = r#"[{"code":"eng","hearing_impaired":"accept","forced":false},{"code":"eng","hearing_impaired":"exclude","forced":true},{"code":"spa","hearing_impaired":true,"forced":false},{"code":"swe","hearing_impaired":false,"forced":false},{"code":"fre","hearing_impaired":"require","forced":false}]"#;
    let expected = vec![
        item("eng", SubtitleHearingImpaired::Accept, false),
        item("eng", SubtitleHearingImpaired::Exclude, true),
        item("spa", SubtitleHearingImpaired::Require, false),
        item("swe", SubtitleHearingImpaired::Exclude, false),
        // The bibliographic code reads as its terminology code, as it did.
        item("fra", SubtitleHearingImpaired::Require, false),
    ];
    assert_eq!(
        default_profile_after_0388(&mut conn, &services, Some(saved)).await,
        expected
    );
    // The same list stored as a JSON string.
    let as_string = serde_json::to_string(saved).unwrap();
    assert_eq!(
        default_profile_after_0388(&mut conn, &services, Some(&as_string)).await,
        expected
    );
    // Never saved, or not a list: nothing wanted, as before.
    assert!(
        default_profile_after_0388(&mut conn, &services, None)
            .await
            .is_empty()
    );
    assert!(
        default_profile_after_0388(&mut conn, &services, Some("{\"code\":\"eng\"}"))
            .await
            .is_empty()
    );

    drop(conn);
    drop(services);
    let _ = std::fs::remove_file(db);
}

#[tokio::test]
async fn the_due_and_title_reads_of_the_missing_list_use_their_indexes() {
    let db = std::env::temp_dir().join(format!(
        "scryer_subtitle_missing_plan_{}.db",
        chrono::Utc::now().timestamp_micros()
    ));
    let services = SqliteServices::new(db.to_string_lossy())
        .await
        .expect("migrations should apply");
    let pool = services.pool().clone();
    let plan = |sql: &'static str| {
        let pool = pool.clone();
        async move {
            sqlx::query(sqlx::AssertSqlSafe(format!("EXPLAIN QUERY PLAN {sql}")))
                .fetch_all(&pool)
                .await
                .expect("plan")
                .iter()
                .map(|row| row.get::<String, _>("detail"))
                .collect::<Vec<_>>()
                .join("\n")
        }
    };
    let due = plan(
        "SELECT media_file_id FROM subtitle_missing
          WHERE monitored = ? AND facet = ? AND due_at <= ?
            AND (due_at > ? OR (due_at = ? AND media_file_id > ?))
          ORDER BY due_at, media_file_id LIMIT ?",
    )
    .await;
    assert!(due.contains("idx_subtitle_missing_due"), "{due}");
    assert!(!due.contains("TEMP B-TREE"), "{due}");
    let by_title =
        plan("SELECT media_file_id FROM subtitle_missing WHERE title_id IN (?, ?)").await;
    assert!(
        by_title.contains("idx_subtitle_missing_title"),
        "{by_title}"
    );
    let titles = plan(
        "SELECT DISTINCT title_id FROM subtitle_missing WHERE title_id > ? ORDER BY title_id LIMIT ?",
    )
    .await;
    assert!(titles.contains("idx_subtitle_missing_title"), "{titles}");
    assert!(!titles.contains("TEMP B-TREE"), "{titles}");
    println!("due:\n{due}\nby title:\n{by_title}\ntitle ids:\n{titles}");
    // The Wanted page: one library at a time, in title and episode order,
    // from the start or after a cursor; and its count.
    let first = plan(
        "SELECT m.media_file_id, t.name, f.file_path FROM subtitle_missing m
           LEFT JOIN titles t ON t.id = m.title_id
           LEFT JOIN media_files f ON f.id = m.media_file_id
          WHERE m.library_id = ? AND m.monitored = ?
          ORDER BY m.sort_title, m.title_id, m.season_number, m.episode_number,
                   m.media_file_id LIMIT ?",
    )
    .await;
    assert!(first.contains("idx_subtitle_missing_page"), "{first}");
    assert!(!first.contains("TEMP B-TREE"), "{first}");
    let after = plan(
        "SELECT m.media_file_id, t.name, f.file_path FROM subtitle_missing m
           LEFT JOIN titles t ON t.id = m.title_id
           LEFT JOIN media_files f ON f.id = m.media_file_id
          WHERE m.library_id = ? AND m.monitored = ?
            AND (m.sort_title, m.title_id, m.season_number, m.episode_number, m.media_file_id)
                > (?, ?, ?, ?, ?)
          ORDER BY m.sort_title, m.title_id, m.season_number, m.episode_number,
                   m.media_file_id LIMIT ?",
    )
    .await;
    assert!(after.contains("idx_subtitle_missing_page"), "{after}");
    assert!(after.contains("sort_title"), "{after}");
    assert!(!after.contains("TEMP B-TREE"), "{after}");
    let count =
        plan("SELECT COUNT(*) FROM subtitle_missing WHERE library_id IN (?, ?) AND monitored = ?")
            .await;
    assert!(count.contains("idx_subtitle_missing_page"), "{count}");
    println!("page:\n{first}\nafter:\n{after}\ncount:\n{count}");
    // The upgrade pass: the subtitles due for another search, oldest first.
    let upgrades = plan(
        "SELECT subtitle_download_id, media_file_id, title_id, score, content_hash,
                attempts, due_at, expires_at
           FROM subtitle_upgrades
          WHERE due_at <= ?
          ORDER BY due_at, subtitle_download_id LIMIT ?",
    )
    .await;
    assert!(upgrades.contains("idx_subtitle_upgrades_due"), "{upgrades}");
    assert!(!upgrades.contains("TEMP B-TREE"), "{upgrades}");
    println!("upgrades due:\n{upgrades}");

    drop(services);
    let _ = std::fs::remove_file(db);
}
