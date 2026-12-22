//! A title's child rows: its labels, search languages and search aliases, and
//! a series movie's labels.
//!
//! A full title save states these lists, but most saves change none of them,
//! so each list is compared with what is stored and written only when it
//! differs.

use scryer_application::AppResult;
use scryer_domain::Title;

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, SqlTx};

/// Rows per multi-row statement: under SQLite's 500-term compound select
/// limit and well under either engine's bind limit.
const ROWS_PER_STATEMENT: usize = 200;

/// What a label write does with a label the registry does not define.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MissingLabels<'a> {
    /// The operator supplied these labels in this write, so one of them that
    /// is missing is registered and nothing they wrote is lost. Any other
    /// label of the write is treated as [`Self::LeaveOut`] treats it.
    Register(&'a [String]),
    /// The labels were read from storage. One that is missing was deleted
    /// from the registry since, and is left out.
    LeaveOut,
}

/// The owner a set of labels belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LabelOwner {
    Title,
    SeriesMovieLink,
}

impl LabelOwner {
    const fn table(self) -> &'static str {
        match self {
            Self::Title => "title_tags",
            Self::SeriesMovieLink => "series_movie_link_tags",
        }
    }

    const fn owner_column(self) -> &'static str {
        match self {
            Self::Title => "title_id",
            Self::SeriesMovieLink => "series_movie_link_id",
        }
    }
}

/// Restate one title's label, search language and search alias rows from
/// `title`.
pub(super) async fn replace_title_settings_rows_tx(
    tx: &mut SqlTx<'_>,
    title: &Title,
    missing_labels: MissingLabels<'_>,
) -> AppResult<()> {
    replace_labels_tx(
        tx,
        LabelOwner::Title,
        &title.id,
        &title.tags,
        missing_labels,
    )
    .await?;
    replace_ordered_values_tx(
        tx,
        "title_search_languages",
        "language",
        &title.id,
        title
            .options
            .search_languages
            .as_deref()
            .unwrap_or_default(),
    )
    .await?;
    replace_ordered_values_tx(
        tx,
        "title_search_aliases",
        "alias",
        &title.id,
        &title.options.search_aliases,
    )
    .await
}

/// Make one owner's labels `labels`, in order, the first of a repeated label
/// kept.
pub(crate) async fn replace_labels_tx(
    tx: &mut SqlTx<'_>,
    owner: LabelOwner,
    owner_id: &str,
    labels: &[String],
    missing_labels: MissingLabels<'_>,
) -> AppResult<()> {
    let table = owner.table();
    let owner_column = owner.owner_column();
    let mut seen = std::collections::HashSet::with_capacity(labels.len());
    let labels: Vec<&str> = labels
        .iter()
        .map(String::as_str)
        .filter(|label| seen.insert(*label))
        .collect();

    // Freshness check on the rows about to be written.
    let stored = stored_values_tx(
        tx,
        &format!(
            "SELECT title_tag_definitions.label AS value
               FROM {table}
               JOIN title_tag_definitions ON title_tag_definitions.id = {table}.tag_id
              WHERE {table}.{owner_column} = {{}}
              ORDER BY {table}.position"
        ),
        owner_id,
    )
    .await?;
    if stored == labels {
        return Ok(());
    }
    if !stored.is_empty() {
        delete_owner_rows_tx(tx, table, owner_column, owner_id).await?;
    }
    let supplied: std::collections::HashSet<&str> = match missing_labels {
        MissingLabels::Register(supplied) => supplied.iter().map(String::as_str).collect(),
        MissingLabels::LeaveOut => std::collections::HashSet::new(),
    };
    for (chunk_index, chunk) in labels.chunks(ROWS_PER_STATEMENT).enumerate() {
        let registered: Vec<&str> = chunk
            .iter()
            .copied()
            .filter(|label| supplied.contains(label))
            .collect();
        if !registered.is_empty() {
            let (sql, args) = label_registration_insert(&registered);
            tx.execute(&sql, &args).await?;
        }
        let (sql, args) = label_membership_insert(
            table,
            owner_column,
            owner_id,
            chunk_index * ROWS_PER_STATEMENT,
            chunk,
        );
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

async fn replace_ordered_values_tx(
    tx: &mut SqlTx<'_>,
    table: &str,
    value_column: &str,
    title_id: &str,
    values: &[String],
) -> AppResult<()> {
    // Freshness check on the rows about to be written.
    let stored = stored_values_tx(
        tx,
        &format!(
            "SELECT {value_column} AS value FROM {table} WHERE title_id = {{}} ORDER BY position"
        ),
        title_id,
    )
    .await?;
    if stored == values {
        return Ok(());
    }
    if !stored.is_empty() {
        delete_owner_rows_tx(tx, table, "title_id", title_id).await?;
    }
    for (chunk_index, chunk) in values.chunks(ROWS_PER_STATEMENT).enumerate() {
        let (sql, args) = ordered_value_rows_insert(
            table,
            value_column,
            title_id,
            chunk_index * ROWS_PER_STATEMENT,
            chunk,
        );
        tx.execute(&sql, &args).await?;
    }
    Ok(())
}

async fn stored_values_tx(tx: &mut SqlTx<'_>, sql: &str, owner_id: &str) -> AppResult<Vec<String>> {
    SqlRuntime::fetch_all(SqlExec::Tx(tx), sql, &[SqlArg::Text(owner_id.to_owned())])
        .await?
        .iter()
        .map(|row| row.text("value"))
        .collect()
}

async fn delete_owner_rows_tx(
    tx: &mut SqlTx<'_>,
    table: &str,
    owner_column: &str,
    owner_id: &str,
) -> AppResult<()> {
    tx.execute(
        &format!("DELETE FROM {table} WHERE {owner_column} = {{}}"),
        &[SqlArg::Text(owner_id.to_owned())],
    )
    .await?;
    Ok(())
}

/// One insert registering the labels the registry does not hold yet. Labels
/// the API accepts are already registered and this writes nothing for them.
fn label_registration_insert(labels: &[&str]) -> (String, Vec<SqlArg>) {
    let mut sql = String::from("INSERT INTO title_tag_definitions (id, label) VALUES ");
    let mut args = Vec::with_capacity(labels.len() * 2);
    for (index, label) in labels.iter().enumerate() {
        if index > 0 {
            sql.push_str(", ");
        }
        sql.push_str("({}, {})");
        args.push(SqlArg::Text(scryer_domain::Id::new().0));
        args.push(SqlArg::Text((*label).to_owned()));
    }
    sql.push_str(" ON CONFLICT (label) DO NOTHING");
    (sql, args)
}

/// One insert storing `labels` as an owner's memberships, each joined to its
/// registry row by label and placed at its index after `first_position`.
fn label_membership_insert(
    table: &str,
    owner_column: &str,
    owner_id: &str,
    first_position: usize,
    labels: &[&str],
) -> (String, Vec<SqlArg>) {
    let mut sql = format!("INSERT INTO {table} ({owner_column}, tag_id, position) ");
    let mut args = Vec::with_capacity(labels.len() * 3);
    for (index, label) in labels.iter().enumerate() {
        if index > 0 {
            sql.push_str(" UNION ALL ");
        }
        sql.push_str("SELECT {}, id, {} FROM title_tag_definitions WHERE label = {}");
        args.push(SqlArg::Text(owner_id.to_owned()));
        args.push(SqlArg::I64((first_position + index) as i64));
        args.push(SqlArg::Text((*label).to_owned()));
    }
    (sql, args)
}

/// One insert storing `values` as a title's ordered list rows, the first at
/// `first_position`.
fn ordered_value_rows_insert(
    table: &str,
    value_column: &str,
    title_id: &str,
    first_position: usize,
    values: &[String],
) -> (String, Vec<SqlArg>) {
    let mut sql = format!("INSERT INTO {table} (title_id, position, {value_column}) VALUES ");
    let mut args = Vec::with_capacity(values.len() * 3);
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            sql.push_str(", ");
        }
        sql.push_str("({}, {}, {})");
        args.push(SqlArg::Text(title_id.to_owned()));
        args.push(SqlArg::I64((first_position + index) as i64));
        args.push(SqlArg::Text(value.clone()));
    }
    (sql, args)
}

#[cfg(test)]
#[path = "settings_rows_tests.rs"]
mod tests;
