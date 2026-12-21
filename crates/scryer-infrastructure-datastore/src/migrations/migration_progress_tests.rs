//! The migration runner counts what it applies, so the upgrade screen can show
//! how far an upgrade has got.

use sqlx::SqlitePool;

use super::{
    MigrationHookContext, MigrationProgress, MigrationProgressSnapshot, MigrationStage,
    RowProgress, embedded_catalog,
};
use crate::MigrationMode;

fn between_steps(completed: usize, total: usize) -> MigrationProgressSnapshot {
    MigrationProgressSnapshot {
        stage: MigrationStage::Schema,
        completed,
        total,
        current: None,
        rows: None,
    }
}

async fn pool_at_version(version: i64) -> SqlitePool {
    let pool = sqlx::sqlite::SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .expect("in-memory SQLite should open");
    super::replay_source_catalog_for_fresh_install(&pool, Some(version), true)
        .await
        .expect("pre-upgrade migration fixture should apply");
    pool
}

async fn run_with_progress(pool: &SqlitePool, progress: &MigrationProgress) {
    super::run_migrations_with_hook_context(
        pool,
        MigrationMode::Apply,
        MigrationHookContext {
            progress: progress.clone(),
            ..MigrationHookContext::default()
        },
    )
    .await
    .expect("migrations should apply");
}

#[tokio::test]
async fn upgrade_counts_every_pending_migration() {
    let catalog = embedded_catalog().expect("embedded catalog");
    let from_version = catalog.max_version() - 3;
    let expected = catalog
        .migrations
        .iter()
        .filter(|migration| migration.version > from_version)
        .count();
    assert!(expected > 0, "the fixture must leave migrations pending");

    let pool = pool_at_version(from_version).await;
    let progress = MigrationProgress::default();
    assert_eq!(
        progress.snapshot(),
        None,
        "nothing is counted before the run"
    );

    run_with_progress(&pool, &progress).await;
    assert_eq!(progress.snapshot(), Some(between_steps(expected, expected)));
}

#[tokio::test]
async fn up_to_date_database_reports_no_progress() {
    let catalog = embedded_catalog().expect("embedded catalog");
    let pool = pool_at_version(catalog.max_version()).await;
    let progress = MigrationProgress::default();

    run_with_progress(&pool, &progress).await;
    assert_eq!(progress.snapshot(), None);
}

#[test]
fn clones_share_state_and_never_report_past_the_total() {
    let reader = MigrationProgress::default();
    let writer = reader.clone();
    writer.begin(MigrationStage::Schema, 2);
    assert_eq!(reader.snapshot(), Some(between_steps(0, 2)));

    writer.begin_step("title labels");
    writer.begin_rows(10);
    writer.advance_rows(7);
    assert_eq!(
        reader.snapshot(),
        Some(MigrationProgressSnapshot {
            current: Some("title labels".to_owned()),
            rows: Some(RowProgress {
                completed: 7,
                total: 10,
            }),
            ..between_steps(0, 2)
        })
    );
    writer.advance_rows(7);
    assert_eq!(
        reader.snapshot().and_then(|snapshot| snapshot.rows),
        Some(RowProgress {
            completed: 10,
            total: 10,
        })
    );

    writer.complete_step();
    assert_eq!(reader.snapshot(), Some(between_steps(1, 2)));
    writer.complete_step();
    writer.complete_step();
    assert_eq!(reader.snapshot(), Some(between_steps(2, 2)));
}

#[test]
fn a_stage_or_step_with_nothing_to_do_reports_nothing() {
    let progress = MigrationProgress::default();
    progress.begin(MigrationStage::Schema, 1);
    progress.begin_step("title labels");
    progress.begin_rows(0);
    assert_eq!(progress.snapshot().and_then(|snapshot| snapshot.rows), None);

    progress.begin(MigrationStage::Application, 0);
    assert_eq!(progress.snapshot(), None);
}
