//! JSON columns whose contents move to rows of their own.
//!
//! - 0405 `title_content_ratings.certifications_json` becomes
//!   `title_content_certifications`.
//! - 0406 `discovery_titles.content_ratings_json` becomes
//!   `discovery_title_content_ratings` and
//!   `discovery_title_content_certifications`.
//! - 0407 `indexer_facet_learning.empty_title_ids` becomes
//!   `indexer_facet_learning_titles`.
//! - 0408 `indexer_api_clients.protocols_json` becomes the bit set in the
//!   `protocols` column beside it.
//!
//! Source rows are read in key order, a batch at a time, and written with
//! multi-row statements, so no table is loaded into memory and no write runs
//! per row. Each migration runs in its own transaction: a kill rolls it back
//! and the next start runs it again from the beginning. The old columns are
//! left exactly as they were.
//!
//! A document is read entry by entry, the way the SQL that walked it did: one
//! that is not the expected JSON shape holds nothing, and an entry of another
//! shape is left out. Neither fails the upgrade; both are counted and logged.

use std::collections::{BTreeMap, HashSet};

use scryer_application::AppResult;
use scryer_application::indexer_clients::IndexerClientProtocol;
use scryer_codec::json::lenient::{
    Array, List, NumberText, OptionalObject, OwnedScalar, Scalar, TextRule,
};
use serde::Deserialize;
use serde::de::value::{Error as TextError, StrDeserializer};
use sqlx::Row;

use super::MigrationProgress;
use super::title_tag_bag_split::{SplitTx, Val, repo_err};

/// Source rows read per batch.
const SOURCE_BATCH: i64 = 500;

/// One JSON column; one migration each.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JsonColumn {
    TitleCertifications,
    DiscoveryContentRatings,
    FacetLearningTitles,
    ClientProtocols,
}

/// The column a migration hook id converts, if it is one of these.
pub fn column_for_hook_id(hook_id: &str) -> Option<JsonColumn> {
    Some(match hook_id {
        "convert_title_content_certifications" => JsonColumn::TitleCertifications,
        "convert_discovery_content_ratings" => JsonColumn::DiscoveryContentRatings,
        "convert_facet_learning_titles" => JsonColumn::FacetLearningTitles,
        "convert_indexer_client_protocols" => JsonColumn::ClientProtocols,
        _ => return None,
    })
}

/// What a conversion read and what it left out.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct JsonColumnCounts {
    pub source_rows: u64,
    /// Documents that are not the JSON shape the column holds.
    pub malformed_documents: u64,
    /// Entries inside a readable document that are not of the shape it holds.
    pub skipped_entries: u64,
}

/// One source row: its key and its document.
struct SourceRow {
    /// The first key column.
    owner: String,
    /// The second key column where it is text, or the text the rows carry.
    part: String,
    /// The second key column where it is a number.
    part_index: i64,
    document: Option<String>,
}

impl JsonColumn {
    fn source_table(self) -> &'static str {
        match self {
            Self::TitleCertifications => "title_content_ratings",
            Self::DiscoveryContentRatings => "discovery_titles",
            Self::FacetLearningTitles => "indexer_facet_learning",
            Self::ClientProtocols => "indexer_api_clients",
        }
    }

    /// The next batch after the key bound first, in key order.
    fn batch_sql(self, tx: &SplitTx<'_, '_>) -> String {
        let bind = |index| tx.placeholder(index);
        match self {
            Self::TitleCertifications => format!(
                "SELECT title_id AS owner, country AS part,
                        CAST(sort_index AS BIGINT) AS part_index,
                        certifications_json AS document
                   FROM title_content_ratings
                  WHERE (title_id, sort_index) > ({}, {})
                  ORDER BY title_id, title_content_ratings.sort_index
                  LIMIT {}",
                bind(1),
                bind(2),
                bind(3)
            ),
            Self::DiscoveryContentRatings => format!(
                "SELECT id AS owner, '' AS part, CAST(0 AS BIGINT) AS part_index,
                        content_ratings_json AS document
                   FROM discovery_titles
                  WHERE id > {}
                  ORDER BY id
                  LIMIT {}",
                bind(1),
                bind(2)
            ),
            Self::FacetLearningTitles => format!(
                "SELECT indexer_id AS owner, facet AS part, CAST(0 AS BIGINT) AS part_index,
                        empty_title_ids AS document
                   FROM indexer_facet_learning
                  WHERE (indexer_id, facet) > ({}, {})
                  ORDER BY indexer_id, facet
                  LIMIT {}",
                bind(1),
                bind(2),
                bind(3)
            ),
            Self::ClientProtocols => format!(
                "SELECT id AS owner, '' AS part, CAST(0 AS BIGINT) AS part_index,
                        protocols_json AS document
                   FROM indexer_api_clients
                  WHERE id > {}
                  ORDER BY id
                  LIMIT {}",
                bind(1),
                bind(2)
            ),
        }
    }

    /// The binds of [`Self::batch_sql`] for the rows after `after`.
    fn batch_binds(self, after: Option<&SourceRow>) -> Vec<Bind> {
        let owner = Bind::Text(after.map(|row| row.owner.clone()).unwrap_or_default());
        match self {
            Self::TitleCertifications => vec![
                owner,
                Bind::I64(after.map_or(i64::from(i32::MIN), |row| row.part_index)),
                Bind::I64(SOURCE_BATCH),
            ],
            Self::FacetLearningTitles => vec![
                owner,
                Bind::Text(after.map(|row| row.part.clone()).unwrap_or_default()),
                Bind::I64(SOURCE_BATCH),
            ],
            Self::DiscoveryContentRatings | Self::ClientProtocols => {
                vec![owner, Bind::I64(SOURCE_BATCH)]
            }
        }
    }
}

enum Bind {
    Text(String),
    I64(i64),
}

/// Fetches one batch. The statement is this file's own text; every stored
/// value is bound.
async fn source_batch(
    tx: &mut SplitTx<'_, '_>,
    sql: String,
    binds: Vec<Bind>,
) -> AppResult<Vec<SourceRow>> {
    macro_rules! fetch {
        ($tx:expr) => {{
            let mut query = sqlx::query(sqlx::AssertSqlSafe(sql));
            for bind in binds {
                query = match bind {
                    Bind::Text(text) => query.bind(text),
                    Bind::I64(number) => query.bind(number),
                };
            }
            query
                .fetch_all(&mut ***$tx)
                .await
                .map_err(repo_err)?
                .iter()
                .map(|row| {
                    Ok(SourceRow {
                        owner: row.try_get("owner").map_err(repo_err)?,
                        part: row.try_get("part").map_err(repo_err)?,
                        part_index: row.try_get("part_index").map_err(repo_err)?,
                        document: row.try_get("document").map_err(repo_err)?,
                    })
                })
                .collect()
        }};
    }
    match tx {
        SplitTx::Sqlite(tx) => fetch!(tx),
        SplitTx::Postgres(tx) => fetch!(tx),
    }
}

pub async fn convert_json_column_sqlite(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    column: JsonColumn,
    progress: &MigrationProgress,
) -> AppResult<JsonColumnCounts> {
    convert_json_column(&mut SplitTx::Sqlite(tx), column, progress).await
}

pub async fn convert_json_column_postgres(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    column: JsonColumn,
    progress: &MigrationProgress,
) -> AppResult<JsonColumnCounts> {
    convert_json_column(&mut SplitTx::Postgres(tx), column, progress).await
}

async fn convert_json_column(
    tx: &mut SplitTx<'_, '_>,
    column: JsonColumn,
    progress: &MigrationProgress,
) -> AppResult<JsonColumnCounts> {
    let mut counts = JsonColumnCounts::default();
    let total = tx.count(column.source_table()).await?;
    progress.begin_rows(usize::try_from(total).unwrap_or(usize::MAX));
    let mut after: Option<SourceRow> = None;
    loop {
        let sql = column.batch_sql(tx);
        let batch = source_batch(tx, sql, column.batch_binds(after.as_ref())).await?;
        if batch.is_empty() {
            break;
        }
        let batch_len = batch.len();
        counts.source_rows += batch_len as u64;
        match column {
            JsonColumn::TitleCertifications => {
                write_title_certifications(tx, &batch, &mut counts).await?;
            }
            JsonColumn::DiscoveryContentRatings => {
                write_discovery_content_ratings(tx, &batch, &mut counts).await?;
            }
            JsonColumn::FacetLearningTitles => {
                write_facet_learning_titles(tx, &batch, &mut counts).await?;
            }
            JsonColumn::ClientProtocols => {
                write_client_protocols(tx, &batch, &mut counts).await?;
            }
        }
        after = batch.into_iter().last();
        progress.advance_rows(batch_len);
    }
    tracing::info!(
        table = column.source_table(),
        source_rows = counts.source_rows,
        malformed_documents = counts.malformed_documents,
        skipped_entries = counts.skipped_entries,
        "JSON column converted"
    );
    Ok(counts)
}

scryer_codec::lenient_object! {
    /// One certification as the old documents hold it.
    struct StoredCertification (exact) {
        value: OwnedScalar = "value",
        source: OwnedScalar = "source",
        release_type: OwnedScalar = "release_type",
    }
}

scryer_codec::lenient_object! {
    /// One country's content rating as the old documents hold it.
    struct StoredContentRating (exact) {
        country: OwnedScalar = "country",
        age_rating: OwnedScalar = "age_rating",
        age_rating_source: OwnedScalar = "age_rating_source",
        certifications: List<OptionalObject<StoredCertification>> = "certifications",
    }
}

/// The entries of a document that should be a JSON array. NULL and blank text
/// are an empty one.
fn array_entries<'a, T: Deserialize<'a>>(
    document: Option<&'a str>,
    counts: &mut JsonColumnCounts,
) -> Vec<T> {
    let text = document.unwrap_or_default().trim();
    if text.is_empty() {
        return Vec::new();
    }
    match scryer_codec::json::from_str::<Array<T>>(text) {
        Ok(Array::Items(entries)) => entries,
        Ok(Array::Absent | Array::Other) | Err(_) => {
            counts.malformed_documents += 1;
            Vec::new()
        }
    }
}

/// Text as both databases can hold it: Postgres refuses a NUL, so it is
/// dropped.
fn stored_text(text: &str) -> String {
    text.replace('\0', "")
}

/// A JSON scalar as the text SQL read from it.
fn scalar_text(value: &OwnedScalar) -> String {
    value
        .0
        .text(TextRule::StringOrNumber(NumberText::Json))
        .map(|text| stored_text(&text))
        .unwrap_or_default()
}

fn whole_number(value: &OwnedScalar) -> Option<i64> {
    value
        .0
        .as_i64()
        .filter(|number| i32::try_from(*number).is_ok())
}

fn position(index: usize) -> i64 {
    i64::try_from(index).unwrap_or(i64::MAX)
}

/// The rows of one country's certifications, `[position, country, value,
/// source, release_type]`, each at its place in the document.
fn certification_rows(
    entries: &[OptionalObject<StoredCertification>],
    country: &str,
    counts: &mut JsonColumnCounts,
) -> Vec<Vec<Val>> {
    let mut rows = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let OptionalObject(Some(certification)) = entry else {
            counts.skipped_entries += 1;
            continue;
        };
        rows.push(vec![
            Val::I64(position(index)),
            Val::Text(Some(country.to_owned())),
            Val::Text(Some(scalar_text(&certification.value))),
            Val::Text(Some(scalar_text(&certification.source))),
            Val::OptI64(whole_number(&certification.release_type)),
        ]);
    }
    rows
}

const CERTIFICATION_COLUMNS: [&str; 5] = ["position", "country", "value", "source", "release_type"];

async fn write_title_certifications(
    tx: &mut SplitTx<'_, '_>,
    batch: &[SourceRow],
    counts: &mut JsonColumnCounts,
) -> AppResult<()> {
    let mut rows = Vec::new();
    for source in batch {
        let entries = array_entries(source.document.as_deref(), counts);
        for certification in certification_rows(&entries, &source.part, counts) {
            let mut row = vec![
                Val::Text(Some(source.owner.clone())),
                Val::I64(source.part_index),
            ];
            row.extend(certification);
            rows.push(row);
        }
    }
    let mut columns = vec!["title_id", "sort_index"];
    columns.extend(CERTIFICATION_COLUMNS);
    tx.insert_rows("title_content_certifications", &columns, rows, "")
        .await
}

async fn write_discovery_content_ratings(
    tx: &mut SplitTx<'_, '_>,
    batch: &[SourceRow],
    counts: &mut JsonColumnCounts,
) -> AppResult<()> {
    let mut ratings = Vec::new();
    let mut certifications = Vec::new();
    for source in batch {
        let entries = array_entries::<OptionalObject<StoredContentRating>>(
            source.document.as_deref(),
            counts,
        );
        for (index, entry) in entries.iter().enumerate() {
            let OptionalObject(Some(rating)) = entry else {
                counts.skipped_entries += 1;
                continue;
            };
            let country = scalar_text(&rating.country);
            ratings.push(vec![
                Val::Text(Some(source.owner.clone())),
                Val::I64(position(index)),
                Val::Text(Some(country.clone())),
                Val::OptI64(whole_number(&rating.age_rating)),
                Val::Text(rating.age_rating_source.0.as_str().map(stored_text)),
            ]);
            for certification in certification_rows(&rating.certifications.0, &country, counts) {
                let mut row = vec![
                    Val::Text(Some(source.owner.clone())),
                    Val::I64(position(index)),
                ];
                row.extend(certification);
                certifications.push(row);
            }
        }
    }
    tx.insert_rows(
        "discovery_title_content_ratings",
        &[
            "discovery_title_id",
            "sort_index",
            "country",
            "age_rating",
            "age_rating_source",
        ],
        ratings,
        "",
    )
    .await?;
    let mut columns = vec!["discovery_title_id", "sort_index"];
    columns.extend(CERTIFICATION_COLUMNS);
    tx.insert_rows(
        "discovery_title_content_certifications",
        &columns,
        certifications,
        "",
    )
    .await
}

/// Titles stay in their order, oldest first; one listed twice keeps its first
/// place.
async fn write_facet_learning_titles(
    tx: &mut SplitTx<'_, '_>,
    batch: &[SourceRow],
    counts: &mut JsonColumnCounts,
) -> AppResult<()> {
    let mut rows = Vec::new();
    for source in batch {
        let mut seen = HashSet::new();
        for entry in array_entries::<Scalar<'_>>(source.document.as_deref(), counts) {
            let Some(title_id) = entry.as_str().map(str::to_owned) else {
                counts.skipped_entries += 1;
                continue;
            };
            let place = position(seen.len());
            if !seen.insert(title_id.clone()) {
                counts.skipped_entries += 1;
                continue;
            }
            rows.push(vec![
                Val::Text(Some(source.owner.clone())),
                Val::Text(Some(source.part.clone())),
                Val::Text(Some(title_id)),
                Val::I64(place),
            ]);
        }
    }
    tx.insert_rows(
        "indexer_facet_learning_titles",
        &["indexer_id", "facet", "title_id", "position"],
        rows,
        "",
    )
    .await
}

/// The protocol a stored name is, read by the type's own names.
fn protocol_from_text(text: &str) -> Option<IndexerClientProtocol> {
    IndexerClientProtocol::deserialize(StrDeserializer::<TextError>::new(text)).ok()
}

/// One statement per distinct set in the batch. A client with none keeps the
/// column's default.
async fn write_client_protocols(
    tx: &mut SplitTx<'_, '_>,
    batch: &[SourceRow],
    counts: &mut JsonColumnCounts,
) -> AppResult<()> {
    let mut clients_by_bits = BTreeMap::<i64, Vec<&str>>::new();
    for source in batch {
        let mut protocols = Vec::new();
        for entry in array_entries::<Scalar<'_>>(source.document.as_deref(), counts) {
            match entry.as_str().and_then(protocol_from_text) {
                Some(protocol) => protocols.push(protocol),
                None => counts.skipped_entries += 1,
            }
        }
        let bits = IndexerClientProtocol::to_bits(&protocols);
        if bits != 0 {
            clients_by_bits.entry(bits).or_default().push(&source.owner);
        }
    }
    for (bits, clients) in clients_by_bits {
        let holders = (2..clients.len() + 2)
            .map(|index| tx.placeholder(index))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "UPDATE indexer_api_clients SET protocols = {} WHERE id IN ({holders})",
            tx.placeholder(1)
        );
        let mut values = vec![Val::I64(bits)];
        values.extend(
            clients
                .into_iter()
                .map(|client| Val::Text(Some(client.to_owned()))),
        );
        tx.execute(sql, values).await?;
    }
    Ok(())
}

#[cfg(test)]
#[path = "json_column_rows_tests.rs"]
mod tests;
