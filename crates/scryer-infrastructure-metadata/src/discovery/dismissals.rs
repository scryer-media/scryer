//! Storage for the titles each user marked as not interested.

use std::sync::Arc;

use async_trait::async_trait;
use scryer_application::{
    AppError, AppResult, DiscoveryDismissalPage, DiscoveryDismissalRecord,
    DiscoveryDismissalRepository,
};
use scryer_domain::MediaFacet;

use super::store::DiscoveryStore;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime};

const DISMISSAL_COLUMNS: usize = 6;

fn text(value: &str) -> SqlArg {
    SqlArg::Text(value.to_string())
}

fn dismissal_from_row(row: &SqlRow) -> AppResult<DiscoveryDismissalRecord> {
    let facet = row.text("facet")?;
    Ok(DiscoveryDismissalRecord {
        target_key: row.text("target_key")?,
        facet: MediaFacet::parse(&facet).ok_or_else(|| {
            AppError::Repository("a dismissed discovery title has an unknown facet".to_string())
        })?,
        display_title: row.text("display_title")?,
        year: row.opt_i32("year")?,
        dismissed_at: row.timestamp("dismissed_at")?,
    })
}

#[async_trait]
impl DiscoveryDismissalRepository for DiscoveryStore {
    async fn dismiss_discovery_titles(
        &self,
        user_id: &str,
        dismissals: &[DiscoveryDismissalRecord],
        keep: i64,
    ) -> AppResult<()> {
        let user_id: Arc<str> = user_id.into();
        let dismissals = Arc::new(dismissals.to_vec());
        SqlRuntime::run_in_transaction(self.datastore(), "dismiss_discovery_titles", move |tx| {
            let user_id = Arc::clone(&user_id);
            let dismissals = Arc::clone(&dismissals);
            Box::pin(async move {
                let rows = dismissals
                    .iter()
                    .map(|dismissal| {
                        vec![
                            text(&user_id),
                            text(&dismissal.target_key),
                            text(dismissal.facet.as_str()),
                            text(&dismissal.display_title),
                            SqlArg::OptI32(dismissal.year),
                            SqlArg::Timestamp(dismissal.dismissed_at),
                        ]
                    })
                    .collect();
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO user_discovery_dismissals (
                        user_id, target_key, facet, display_title, year, dismissed_at)",
                    DISMISSAL_COLUMNS,
                    rows,
                    " ON CONFLICT (user_id, target_key) DO UPDATE SET
                        facet = excluded.facet,
                        display_title = excluded.display_title,
                        year = excluded.year,
                        dismissed_at = excluded.dismissed_at",
                )
                .await?;
                // One call adds far fewer rows than the user keeps, so what is
                // past the newest `keep` fits one more read of that size.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM user_discovery_dismissals
                     WHERE user_id = {}
                       AND target_key IN (
                           SELECT target_key
                           FROM user_discovery_dismissals
                           WHERE user_id = {}
                           ORDER BY dismissed_at DESC, target_key
                           LIMIT {} OFFSET {}
                       )",
                    &[
                        text(&user_id),
                        text(&user_id),
                        SqlArg::I64(keep),
                        SqlArg::I64(keep),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn restore_discovery_titles(
        &self,
        user_id: &str,
        target_keys: &[String],
    ) -> AppResult<u64> {
        if target_keys.is_empty() {
            return Ok(0);
        }
        let mut args = vec![text(user_id)];
        args.extend(target_keys.iter().map(|key| text(key)));
        SqlRuntime::execute_write(
            self.datastore(),
            "restore_discovery_titles",
            &format!(
                "DELETE FROM user_discovery_dismissals
                 WHERE user_id = {{}} AND target_key IN ({})",
                vec!["{}"; target_keys.len()].join(", ")
            ),
            args,
        )
        .await
    }

    async fn restore_all_discovery_titles(&self, user_id: &str) -> AppResult<u64> {
        SqlRuntime::execute_write(
            self.datastore(),
            "restore_all_discovery_titles",
            "DELETE FROM user_discovery_dismissals WHERE user_id = {}",
            vec![text(user_id)],
        )
        .await
    }

    async fn list_dismissed_discovery_titles(
        &self,
        user_id: &str,
        limit: i64,
        offset: i64,
    ) -> AppResult<DiscoveryDismissalPage> {
        let total_count = SqlRuntime::fetch_optional(
            self.datastore().read_exec(),
            "SELECT COUNT(*) AS total_count FROM user_discovery_dismissals WHERE user_id = {}",
            &[text(user_id)],
        )
        .await?
        .map(|row| row.i64("total_count"))
        .transpose()?
        .unwrap_or_default();
        let items = SqlRuntime::fetch_all(
            self.datastore().read_exec(),
            "SELECT target_key, facet, display_title, year, dismissed_at
             FROM user_discovery_dismissals
             WHERE user_id = {}
             ORDER BY dismissed_at DESC, target_key
             LIMIT {} OFFSET {}",
            &[text(user_id), SqlArg::I64(limit), SqlArg::I64(offset)],
        )
        .await?
        .iter()
        .map(dismissal_from_row)
        .collect::<AppResult<Vec<_>>>()?;
        Ok(DiscoveryDismissalPage { total_count, items })
    }

    async fn dismissed_discovery_target_keys(
        &self,
        user_id: &str,
        limit: i64,
    ) -> AppResult<Vec<String>> {
        SqlRuntime::fetch_all(
            self.datastore().read_exec(),
            "SELECT target_key
             FROM user_discovery_dismissals
             WHERE user_id = {}
             ORDER BY dismissed_at DESC, target_key
             LIMIT {}",
            &[text(user_id), SqlArg::I64(limit)],
        )
        .await?
        .iter()
        .map(|row| row.text("target_key"))
        .collect()
    }
}

#[cfg(test)]
#[path = "dismissals_tests.rs"]
mod tests;
