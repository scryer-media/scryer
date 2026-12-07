//! Lifecycle candidates, action runs and terminal memberships record which
//! evaluation of a title they belong to. Rows written before the upgrade read
//! as the main quality profile's, and one active candidate or latched
//! membership is allowed per rule, subject and evaluation. Exercised through
//! the real upgrade runner and run twice to prove the second run changes
//! nothing.

use sqlx::SqlitePool;
use sqlx::sqlite::SqlitePoolOptions;

/// Version the catalog is replayed to before the upgrade is applied: the
/// last of release 0.23.3.
const PRE_UPGRADE_VERSION: i64 = 376;

const RULE: &str = "rule-synthetic-larkspur";
const TITLE: &str = "title-synthetic-larkspur";
const SUBJECT: &str = "title-synthetic-larkspur";

async fn exec(pool: &SqlitePool, sql: &str, binds: &[&str]) -> Result<(), sqlx::Error> {
    let mut query = sqlx::query(sqlx::AssertSqlSafe(sql.to_string()));
    for bind in binds {
        query = query.bind(*bind);
    }
    query.execute(pool).await.map(|_| ())
}

async fn seed(pool: &SqlitePool, sql: &str, binds: &[&str]) {
    exec(pool, sql, binds)
        .await
        .unwrap_or_else(|error| panic!("fixture statement failed: {error}\n{sql}"));
}

async fn profile_slot(pool: &SqlitePool, table: &str, id: &str) -> String {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT profile_slot FROM {table} WHERE id = ?1"
    )))
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap_or_else(|error| panic!("{table} read failed: {error}"))
}

async fn index_columns(pool: &SqlitePool, index: &str) -> Vec<String> {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT name FROM pragma_index_info('{index}') ORDER BY seqno"
    )))
    .fetch_all(pool)
    .await
    .expect("index columns")
}

async fn index_is_unique(pool: &SqlitePool, index: &str) -> bool {
    let unique: i64 = sqlx::query_scalar(
        "SELECT \"unique\" FROM pragma_index_list('lifecycle_candidates') WHERE name = ?1
         UNION ALL
         SELECT \"unique\" FROM pragma_index_list('lifecycle_sequence_terminal_memberships')
          WHERE name = ?1",
    )
    .bind(index)
    .fetch_one(pool)
    .await
    .expect("index listed");
    unique == 1
}

/// A rule, a title and one active candidate with an action run and a
/// latched terminal membership, all written before the upgrade.
async fn seed_before_upgrade(pool: &SqlitePool) {
    seed(
        pool,
        "INSERT INTO titles (id, name, facet, monitored, created_at, library_id, root_folder_id)
         SELECT ?1, 'Synthetic Larkspur', 'movie', 1, '2026-09-01', l.id, r.id
         FROM libraries l JOIN library_roots r ON r.library_id = l.id
         WHERE l.facet = 'movie' AND l.is_default = 1 AND r.is_default = 1",
        &[TITLE],
    )
    .await;
    seed(
        pool,
        "INSERT INTO lifecycle_rule_sets (id, name, system_owned, current_revision_number)
         VALUES (?1, ?1, 0, 1)",
        &[RULE],
    )
    .await;
    seed(
        pool,
        "INSERT INTO lifecycle_rule_revisions
            (id, rule_set_id, revision_number, rego_source, declared_actions_json, source_content_hash)
         VALUES (?1 || '-revision-1', ?1, 1, 'package rules', '{}', 'hash')",
        &[RULE],
    )
    .await;
    seed(
        pool,
        "INSERT INTO lifecycle_candidates
            (id, rule_set_id, revision_number, title_id, subject_kind, subject_id, state)
         VALUES ('candidate-before', ?1, 1, ?2, 'title', ?3, 'executing')",
        &[RULE, TITLE, SUBJECT],
    )
    .await;
    seed(
        pool,
        "INSERT INTO lifecycle_action_runs
            (id, candidate_id, rule_set_id, revision_number, title_id, action_kind,
             match_generation, idempotency_key, attempt, status, started_at)
         VALUES ('action-before', 'candidate-before', ?1, 1, ?2, 'action_sequence', 1,
             'candidate-before', 1, 'held', '2026-09-01T00:00:00Z')",
        &[RULE, TITLE],
    )
    .await;
    seed(
        pool,
        "INSERT INTO lifecycle_sequence_terminal_memberships
            (id, candidate_id, rule_set_id, revision_number, source_content_hash,
             title_id, subject_kind, subject_id, match_generation, sequence_content_hash,
             outcome, created_at)
         VALUES ('membership-before', 'candidate-before', ?1, 1, 'hash', ?2, 'title', ?3, 1,
             'hash', 'succeeded', '2026-09-01T00:00:00Z')",
        &[RULE, TITLE, SUBJECT],
    )
    .await;
}

async fn candidate(pool: &SqlitePool, id: &str, profile_slot: &str) -> Result<(), sqlx::Error> {
    exec(
        pool,
        "INSERT INTO lifecycle_candidates
            (id, rule_set_id, revision_number, title_id, subject_kind, subject_id, state,
             profile_slot)
         VALUES (?1, ?2, 1, ?3, 'title', ?4, 'pending', ?5)",
        &[id, RULE, TITLE, SUBJECT, profile_slot],
    )
    .await
}

async fn membership(
    pool: &SqlitePool,
    id: &str,
    candidate_id: &str,
    profile_slot: &str,
) -> Result<(), sqlx::Error> {
    exec(
        pool,
        "INSERT INTO lifecycle_sequence_terminal_memberships
            (id, candidate_id, rule_set_id, revision_number, source_content_hash,
             title_id, subject_kind, subject_id, match_generation, sequence_content_hash,
             outcome, created_at, profile_slot)
         VALUES (?1, ?2, ?3, 1, 'hash', ?4, 'title', ?5, 1, 'hash',
             'succeeded', '2026-09-01T00:00:00Z', ?6)",
        &[id, candidate_id, RULE, TITLE, SUBJECT, profile_slot],
    )
    .await
}

/// The insert was refused by the per-evaluation unique index, not by some
/// other constraint.
/// The write is refused as a unique violation. Which index refuses it is
/// fixed by the rows beside it: the same subject under another evaluation
/// key is accepted.
fn assert_refused_per_evaluation(result: Result<(), sqlx::Error>, context: &str) {
    let error = result.expect_err(context);
    assert_eq!(
        error
            .as_database_error()
            .map(sqlx::error::DatabaseError::kind),
        Some(sqlx::error::ErrorKind::UniqueViolation),
        "{context}: {error:?}"
    );
}

async fn assert_rows_written_before_read_as_main(pool: &SqlitePool, context: &str) {
    for (table, id) in [
        ("lifecycle_candidates", "candidate-before"),
        ("lifecycle_action_runs", "action-before"),
        (
            "lifecycle_sequence_terminal_memberships",
            "membership-before",
        ),
    ] {
        assert_eq!(
            profile_slot(pool, table, id).await,
            "",
            "{context}: {table}"
        );
    }
}

#[tokio::test]
async fn rows_written_before_read_as_main_and_each_evaluation_keeps_its_own_active_row() {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .unwrap();
    super::replay_source_catalog_for_fresh_install(&pool, Some(PRE_UPGRADE_VERSION), true)
        .await
        .expect("pre-upgrade catalog should apply");
    seed_before_upgrade(&pool).await;

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("upgrade must apply over stored lifecycle rows");
    assert_rows_written_before_read_as_main(&pool, "after the upgrade").await;

    for index in [
        "idx_lifecycle_candidates_active_subject",
        "idx_lifecycle_sequence_terminal_memberships_active",
    ] {
        assert!(index_is_unique(&pool, index).await, "{index} is unique");
        assert_eq!(
            index_columns(&pool, index).await.last().map(String::as_str),
            Some("profile_slot"),
            "{index} is per evaluation"
        );
    }

    assert_refused_per_evaluation(
        candidate(&pool, "candidate-main-again", "").await,
        "a second active main candidate for the subject is refused",
    );
    candidate(&pool, "candidate-whole", "*")
        .await
        .expect("the whole-title evaluation has its own active candidate");
    candidate(&pool, "candidate-added", "q00000000000000d4")
        .await
        .expect("an added profile's evaluation has its own active candidate");
    assert_refused_per_evaluation(
        candidate(&pool, "candidate-added-again", "q00000000000000d4").await,
        "a second active candidate for the same evaluation is refused",
    );

    assert_refused_per_evaluation(
        membership(&pool, "membership-main-again", "candidate-whole", "").await,
        "a second latched main membership is refused",
    );
    membership(
        &pool,
        "membership-added",
        "candidate-added",
        "q00000000000000d4",
    )
    .await
    .expect("an added profile's evaluation latches its own membership");

    super::run_migrations(&pool, crate::MigrationMode::Apply)
        .await
        .expect("later startup must be idempotent");
    assert_rows_written_before_read_as_main(&pool, "after a second run").await;
    let active: i64 =
        sqlx::query_scalar("SELECT COUNT(*) FROM lifecycle_candidates WHERE rule_set_id = ?1")
            .bind(RULE)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!(active, 3, "a second run keeps every candidate");
}
