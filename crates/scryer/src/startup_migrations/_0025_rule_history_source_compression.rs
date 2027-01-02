//! Compresses the rule sources that schema migration 0397 copied into
//! `rule_set_history_sources` as plain UTF-8 bytes. It is the pass of
//! [`super::_0020_payload_blob_compression`] over one more table: background,
//! batched, and continued on the next start when interrupted.

use std::ops::ControlFlow;

use scryer_infrastructure_sql::compressed_blob::RULE_SOURCE_MAX_BYTES;
use scryer_infrastructure_sql::runtime::StoreDatastore;

use super::_0020_payload_blob_compression::{DEFAULT_LIMITS, PayloadTable, run_tables};

pub(crate) const ID: &str = "0025_rule_history_source_compression";
pub(crate) const DESCRIPTION: &str = "compress rule history sources stored as plain bytes";

const TABLES: [PayloadTable; 1] = [PayloadTable {
    name: "rule_set_history_sources",
    key: "history_id",
    payload: "source",
    max_bytes: RULE_SOURCE_MAX_BYTES,
}];

pub(crate) async fn migrate(datastore: &StoreDatastore) -> Result<(), String> {
    run_tables(datastore, &TABLES, DEFAULT_LIMITS, |_| async {
        ControlFlow::Continue(())
    })
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use super::*;
    use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};
    use scryer_infrastructure_sql::compressed_blob::{decompress_text, is_compressed_text};

    #[tokio::test]
    async fn the_pass_compresses_every_plain_source_and_keeps_every_value() {
        let temp = tempfile::tempdir().expect("tempdir");
        let services = SqliteServices::new_with_mode(
            temp.path().join("scryer.db").to_string_lossy().to_string(),
            MigrationMode::Apply,
        )
        .await
        .expect("sqlite services");
        let pool = services.pool().clone();
        // Applying the schema may record history of its own; the pass is
        // judged on these rows.
        let source = |index: usize| format!("package synthetic\n# {}", "x".repeat(index * 500));
        for index in 0..5 {
            let id = format!("synthetic-{index}");
            sqlx::query(
                "INSERT INTO rule_set_history (id, rule_set_id, action, created_at)
                 VALUES (?1, 'synthetic', 'rule_pack_updated', '2026-01-01T00:00:00Z')",
            )
            .bind(&id)
            .execute(&pool)
            .await
            .expect("history fixture");
            sqlx::query(
                "INSERT INTO rule_set_history_sources (history_id, source) VALUES (?1, ?2)",
            )
            .bind(&id)
            .bind(source(index).into_bytes())
            .execute(&pool)
            .await
            .expect("source fixture");
        }

        migrate(&services.datastore()).await.expect("pass");

        let stored: Vec<Vec<u8>> = sqlx::query_scalar(
            "SELECT source FROM rule_set_history_sources
              WHERE history_id LIKE 'synthetic-%' ORDER BY history_id",
        )
        .fetch_all(&pool)
        .await
        .expect("read sources");
        assert_eq!(stored.len(), 5);
        for (index, bytes) in stored.iter().enumerate() {
            assert!(is_compressed_text(bytes));
            assert_eq!(
                decompress_text(bytes, RULE_SOURCE_MAX_BYTES).expect("decodes"),
                source(index)
            );
        }
    }
}
