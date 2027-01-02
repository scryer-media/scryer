//! A library movie's production companies, as SMG returns them.

use std::collections::BTreeMap;

use scryer_application::{AppError, AppResult};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, SqlTx};

/// Owners read per statement once a list is too long for one.
const PRODUCTION_COMPANY_OWNER_CHUNK: usize = 900;

/// Replace a title's production companies with `companies`, in SMG's order.
/// An empty slice leaves it with none.
pub async fn replace_title_production_companies_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    companies: &[String],
) -> AppResult<()> {
    tx.execute(
        "DELETE FROM title_production_companies WHERE title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let mut rows = Vec::with_capacity(companies.len());
    for (sort_index, name) in companies.iter().enumerate() {
        let sort_index = i32::try_from(sort_index).map_err(|_| {
            AppError::Repository("production company index exceeds i32".to_string())
        })?;
        rows.push(vec![
            SqlArg::Text(title_id.to_string()),
            SqlArg::I32(sort_index),
            SqlArg::Text(name.clone()),
        ]);
    }
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO title_production_companies (title_id, sort_index, name)",
        3,
        rows,
        "",
    )
    .await?;
    Ok(())
}

/// The production companies of each title in `title_ids` that has any, in
/// SMG's order. A title with none, or that does not exist, is absent.
pub async fn load_title_production_companies(
    mut exec: SqlExec<'_, '_>,
    title_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<String>>> {
    let (title_ids, per_statement) = id_list_statements(
        title_ids,
        1,
        0,
        max_binds(&exec),
        PRODUCTION_COMPANY_OWNER_CHUNK,
    );
    let mut by_title = BTreeMap::new();
    for chunk in title_ids.chunks(per_statement) {
        let exec = match &mut exec {
            SqlExec::Target(target) => SqlExec::Target(*target),
            SqlExec::Tx(tx) => SqlExec::Tx(tx),
        };
        by_title.extend(load_chunk(exec, chunk).await?);
    }
    Ok(by_title)
}

async fn load_chunk(
    exec: SqlExec<'_, '_>,
    title_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<String>>> {
    if title_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    let placeholders = std::iter::repeat_n("{}", title_ids.len())
        .collect::<Vec<_>>()
        .join(", ");
    let sql = format!(
        "SELECT title_id, name
           FROM title_production_companies
          WHERE title_id IN ({placeholders})
          ORDER BY title_id, sort_index"
    );
    let args = title_ids
        .iter()
        .cloned()
        .map(SqlArg::Text)
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(exec, &sql, &args).await?;
    let mut by_title = BTreeMap::<String, Vec<String>>::new();
    for row in &rows {
        by_title
            .entry(row.text("title_id")?)
            .or_default()
            .push(row.text("name")?);
    }
    Ok(by_title)
}
