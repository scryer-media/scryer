//! Content ratings as SMG returns them: a library title's, and the row form
//! a discovery title's share.

use std::collections::BTreeMap;

use chrono::Utc;
use scryer_application::{AppResult, ContentCertification, ContentRating};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::media::titles::store::catalog_conditions::{ContentRatingTables, TITLE_CONTENT_RATINGS};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx};

/// Owners read per statement once a list is too long for one.
const CONTENT_RATING_OWNER_CHUNK: usize = 900;

/// Replace a title's content ratings with `ratings`, in SMG's order, and
/// record that they are stored. An empty slice stores that it has none.
pub async fn replace_title_content_ratings_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    ratings: &[ContentRating],
) -> AppResult<()> {
    replace_content_ratings_tx(tx, &TITLE_CONTENT_RATINGS, title_id, ratings).await?;
    tx.execute(
        "UPDATE titles SET content_ratings_stored_at = {} WHERE id = {}",
        &[
            SqlArg::Timestamp(Utc::now()),
            SqlArg::Text(title_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// Remove a title's content ratings and mark them not stored, so they read as
/// unknown until the title is hydrated again.
pub async fn clear_title_content_ratings_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<()> {
    delete_content_ratings_tx(tx, &TITLE_CONTENT_RATINGS, title_id).await?;
    tx.execute(
        "UPDATE titles SET content_ratings_stored_at = NULL WHERE id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

/// Make `ratings` the stored content ratings of `owner_id`, in their order.
/// Ratings that are already stored so are left alone.
pub async fn replace_content_ratings_tx(
    tx: &mut SqlTx<'_>,
    tables: &ContentRatingTables,
    owner_id: &str,
    ratings: &[ContentRating],
) -> AppResult<()> {
    let stored = load_content_ratings(SqlExec::Tx(tx), tables, &[owner_id.to_string()]).await?;
    if stored.get(owner_id).map_or(&[][..], Vec::as_slice) == ratings {
        return Ok(());
    }
    delete_content_ratings_tx(tx, tables, owner_id).await?;
    let mut rating_rows = Vec::with_capacity(ratings.len());
    let mut certification_rows = Vec::new();
    for (sort_index, rating) in ratings.iter().enumerate() {
        rating_rows.push(vec![
            SqlArg::Text(owner_id.to_string()),
            SqlArg::I32(sort_index as i32),
            SqlArg::Text(rating.country.clone()),
            SqlArg::OptI32(rating.age_rating),
            SqlArg::OptText(rating.age_rating_source.clone()),
        ]);
        for (position, certification) in rating.certifications.iter().enumerate() {
            certification_rows.push(vec![
                SqlArg::Text(owner_id.to_string()),
                SqlArg::I32(sort_index as i32),
                SqlArg::I32(position as i32),
                SqlArg::Text(rating.country.clone()),
                SqlArg::Text(certification.value.clone()),
                SqlArg::Text(certification.source.clone()),
                SqlArg::OptI32(certification.release_type),
            ]);
        }
    }
    let ContentRatingTables {
        ratings: rating_table,
        certifications: certification_table,
        owner_column,
        ..
    } = tables;
    SqlRuntime::execute_batch_insert(
        tx,
        &format!(
            "INSERT INTO {rating_table} (
                {owner_column}, sort_index, country, age_rating, age_rating_source
             )"
        ),
        5,
        rating_rows,
        "",
    )
    .await?;
    SqlRuntime::execute_batch_insert(
        tx,
        &format!(
            "INSERT INTO {certification_table} (
                {owner_column}, sort_index, position, country, value, source, release_type
             )"
        ),
        7,
        certification_rows,
        "",
    )
    .await?;
    Ok(())
}

/// The certifications go with their ratings through the cascade.
async fn delete_content_ratings_tx(
    tx: &mut SqlTx<'_>,
    tables: &ContentRatingTables,
    owner_id: &str,
) -> AppResult<()> {
    tx.execute(
        &format!(
            "DELETE FROM {} WHERE {} = {{}}",
            tables.ratings, tables.owner_column
        ),
        &[SqlArg::Text(owner_id.to_string())],
    )
    .await?;
    Ok(())
}

/// The stored content ratings of each owner in `owner_ids`, in their order.
/// An owner with none is absent.
pub async fn load_content_ratings(
    mut exec: SqlExec<'_, '_>,
    tables: &ContentRatingTables,
    owner_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<ContentRating>>> {
    let (owner_ids, per_statement) = id_list_statements(
        owner_ids,
        1,
        0,
        max_binds(&exec),
        CONTENT_RATING_OWNER_CHUNK,
    );
    let mut by_owner = BTreeMap::new();
    for chunk in owner_ids.chunks(per_statement) {
        let exec = match &mut exec {
            SqlExec::Target(target) => SqlExec::Target(*target),
            SqlExec::Tx(tx) => SqlExec::Tx(tx),
        };
        let ContentRatingTables {
            ratings,
            certifications,
            owner_column,
            ..
        } = tables;
        let sql = format!(
            "SELECT r.{owner_column} AS owner_id, {RATING_COLUMNS}
               FROM {ratings} r
               LEFT JOIN {certifications} c
                 ON c.{owner_column} = r.{owner_column} AND c.sort_index = r.sort_index
              WHERE r.{owner_column} IN ({})
              ORDER BY r.{owner_column}, r.sort_index, c.position",
            id_placeholders(chunk.len())
        );
        by_owner.extend(fetch_ratings(exec, &sql, chunk).await?);
    }
    Ok(by_owner)
}

/// What [`fetch_ratings`] reads of a rating `r` and its certification `c`.
const RATING_COLUMNS: &str = "r.sort_index, r.country, r.age_rating, r.age_rating_source,
                c.position, c.value, c.source, c.release_type";

fn id_placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

/// Runs a query giving one row per certification, one row for a rating with
/// none and one row for an owner with no rating, in order, and gathers them.
async fn fetch_ratings(
    exec: SqlExec<'_, '_>,
    sql: &str,
    owner_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<ContentRating>>> {
    let args = owner_ids
        .iter()
        .cloned()
        .map(SqlArg::Text)
        .collect::<Vec<_>>();
    let rows = SqlRuntime::fetch_all(exec, sql, &args).await?;
    let mut by_owner = BTreeMap::<String, Vec<ContentRating>>::new();
    // The rating the previous row belonged to.
    let mut previous: Option<(String, i32)> = None;
    for row in &rows {
        let owner_id = row.text("owner_id")?;
        let ratings = by_owner.entry(owner_id.clone()).or_default();
        let Some(country) = row.opt_text("country")? else {
            continue;
        };
        let rating_key = (owner_id, row.i32("sort_index")?);
        if previous.as_ref() != Some(&rating_key) {
            ratings.push(ContentRating {
                country,
                certifications: Vec::new(),
                age_rating: row.opt_i32("age_rating")?,
                age_rating_source: row.opt_text("age_rating_source")?,
            });
            previous = Some(rating_key);
        }
        if let (Some(rating), Some(certification)) =
            (ratings.last_mut(), certification_from_row(row)?)
        {
            rating.certifications.push(certification);
        }
    }
    Ok(by_owner)
}

fn certification_from_row(row: &SqlRow) -> AppResult<Option<ContentCertification>> {
    if row.opt_i32("position")?.is_none() {
        return Ok(None);
    }
    Ok(Some(ContentCertification {
        value: row.text("value")?,
        source: row.text("source")?,
        release_type: row.opt_i32("release_type")?,
    }))
}

/// The stored content ratings of each title in `title_ids`, in SMG's order.
/// A title whose ratings are stored maps to them, an empty list included; a
/// title whose ratings are not stored, or that does not exist, is absent.
pub async fn load_title_content_ratings(
    mut exec: SqlExec<'_, '_>,
    title_ids: &[String],
) -> AppResult<BTreeMap<String, Vec<ContentRating>>> {
    let (title_ids, per_statement) = id_list_statements(
        title_ids,
        1,
        0,
        max_binds(&exec),
        CONTENT_RATING_OWNER_CHUNK,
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
) -> AppResult<BTreeMap<String, Vec<ContentRating>>> {
    if title_ids.is_empty() {
        return Ok(BTreeMap::new());
    }
    // One row per certification, one for a rating with none, and one with no
    // rating for a title whose stored set is empty.
    let sql = format!(
        "SELECT t.id AS owner_id, {RATING_COLUMNS}
           FROM titles t
           LEFT JOIN title_content_ratings r ON r.title_id = t.id
           LEFT JOIN title_content_certifications c
             ON c.title_id = r.title_id AND c.sort_index = r.sort_index
          WHERE t.id IN ({})
            AND t.content_ratings_stored_at IS NOT NULL
          ORDER BY t.id, r.sort_index, c.position",
        id_placeholders(title_ids.len())
    );
    fetch_ratings(exec, &sql, title_ids).await
}
