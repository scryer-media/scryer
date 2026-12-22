//! The store side of import expiry: which pending automatic imports wait on a
//! download Scryer no longer tracks, and marking them failed.

use std::collections::HashSet;

use chrono::{DateTime, Utc};
use scryer_application::{
    AppError, AppResult, DOWNLOAD_PASSWORD_RETRY_REASON, ExpiredImport,
    IMPORT_RETRY_TRACKED_STATE_REASON, ImportExpiryCutoffs, PendingImportCursor,
    UntrackedPendingImports,
};
use scryer_domain::{ImportStatus, ImportType, TrackedDownloadState};

use super::core::{IMPORT_COLUMNS, import_record_from_row, json_arg_for_tx, placeholders};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRuntime, StoreDatastore};

/// The most imports one page reads.
const MAX_PAGE: usize = 500;

/// The tables [`untracked_filter`] judges, for the import `i`.
const UNTRACKED_FROM: &str = "imports i
    JOIN downloads d ON d.id = i.canonical_download_id
    LEFT JOIN download_client_bindings b ON b.download_id = d.id";

/// What makes a pending automatic import's download no longer tracked.
///
/// Every job a client lists has its binding's `last_seen_at` refreshed. So a
/// download is gone when Scryer ended it, or when it was not seen since the
/// cutoff and one of these explains why: a client listing was found to lack
/// it, its client is no longer configured, or its client has listed other
/// jobs since. A client that merely does not answer proves nothing.
///
/// The import is kept while its download has a cleanup or a retry in progress,
/// and while the download is blocked and waits for the operator. An import
/// with no download id is not matched, as nothing can be proven for it.
fn untracked_filter(cutoffs: &ImportExpiryCutoffs) -> (&'static str, Vec<SqlArg>) {
    (
        "i.status = {}
         AND i.import_type IN ({}, {})
         AND i.updated_at < {}
         AND NOT EXISTS (SELECT 1 FROM download_cleanup c
             WHERE c.download_id = d.id AND c.status <> 'completed')
         AND NOT EXISTS (SELECT 1 FROM download_identity_states fence
             WHERE fence.canonical_download_id = d.id AND fence.reason IN ({}, {}))
         AND COALESCE((SELECT st.tracked_state FROM download_identity_states st
             WHERE st.canonical_download_id = d.id
             ORDER BY st.updated_at DESC, st.id DESC LIMIT 1), '') <> {}
         AND (d.terminal_at IS NOT NULL
             OR b.ended_at IS NOT NULL
             OR ((b.download_id IS NULL OR COALESCE(b.last_seen_at, b.created_at) < {})
                 AND (COALESCE((SELECT st.tracked_state FROM download_identity_states st
                         WHERE st.canonical_download_id = d.id
                         ORDER BY st.updated_at DESC, st.id DESC LIMIT 1), '') = {}
                     OR (COALESCE(b.client_config_id, i.source_client_id, '') <> ''
                         AND (NOT EXISTS (SELECT 1 FROM download_clients client
                                 WHERE client.id = COALESCE(b.client_config_id, i.source_client_id))
                             OR COALESCE(b.client_config_id, i.source_client_id) IN (
                                 SELECT seen.client_config_id FROM download_client_bindings seen
                                 WHERE seen.client_config_id IS NOT NULL
                                   AND seen.last_seen_at >= {}))))))",
        vec![
            SqlArg::Text(ImportStatus::Pending.as_str().into()),
            SqlArg::Text(ImportType::MovieDownload.as_str().into()),
            SqlArg::Text(ImportType::SeriesDownload.as_str().into()),
            SqlArg::Timestamp(cutoffs.untouched_since),
            SqlArg::Text(IMPORT_RETRY_TRACKED_STATE_REASON.into()),
            SqlArg::Text(DOWNLOAD_PASSWORD_RETRY_REASON.into()),
            SqlArg::Text(TrackedDownloadState::ImportBlocked.as_str().into()),
            SqlArg::Timestamp(cutoffs.untouched_since),
            SqlArg::Text(TrackedDownloadState::Missing.as_str().into()),
            SqlArg::Timestamp(cutoffs.client_answered_since),
        ],
    )
}

/// The page query and its arguments. Both engines read it off
/// `idx_imports_status_updated_at`.
fn page_query(
    datastore: &StoreDatastore,
    cutoffs: &ImportExpiryCutoffs,
    after: Option<&PendingImportCursor>,
    limit: usize,
) -> AppResult<(String, Vec<SqlArg>)> {
    let (filter, mut args) = untracked_filter(cutoffs);
    let mut from_cursor = "";
    if let Some(after) = after {
        from_cursor = "AND i.updated_at >= {} AND (i.updated_at > {} OR i.id > {})";
        let at = cursor_arg(datastore, after)?;
        args.extend([at.clone(), at, SqlArg::Text(after.import_id.clone())]);
    }
    args.push(SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)));
    let columns = IMPORT_COLUMNS
        .split(',')
        .map(|column| format!("i.{}", column.trim()))
        .collect::<Vec<_>>()
        .join(", ");
    Ok((
        format!(
            "SELECT {columns}, i.canonical_download_id AS expiry_download_id
             FROM {UNTRACKED_FROM}
             WHERE {filter} {from_cursor}
             ORDER BY i.updated_at, i.id LIMIT {{}}"
        ),
        args,
    ))
}

/// SQLite compares the stored text, which older rows wrote in another form, so
/// the cursor goes back exactly as it was read.
fn cursor_arg(datastore: &StoreDatastore, after: &PendingImportCursor) -> AppResult<SqlArg> {
    match datastore {
        StoreDatastore::Sqlite { .. } => Ok(SqlArg::Text(after.updated_at.clone())),
        StoreDatastore::Postgres { .. } => DateTime::parse_from_rfc3339(&after.updated_at)
            .map(|at| SqlArg::Timestamp(at.with_timezone(&Utc)))
            .map_err(|error| AppError::Repository(format!("invalid import cursor: {error}"))),
    }
}

pub(super) async fn list_untracked_pending_imports(
    datastore: &StoreDatastore,
    cutoffs: &ImportExpiryCutoffs,
    after: Option<&PendingImportCursor>,
    limit: usize,
) -> AppResult<UntrackedPendingImports> {
    let limit = limit.clamp(1, MAX_PAGE);
    let (sql, args) = page_query(datastore, cutoffs, after, limit)?;
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?;
    let mut candidates = Vec::with_capacity(rows.len());
    for row in &rows {
        candidates.push((
            row.text("expiry_download_id")?,
            import_record_from_row(row)?,
        ));
    }
    let next_after = (rows.len() == limit)
        .then(|| candidates.last())
        .flatten()
        .map(|(_, last)| PendingImportCursor {
            updated_at: last.updated_at.clone(),
            import_id: last.id.clone(),
        });
    let held = downloads_with_held_sources(
        datastore,
        candidates
            .iter()
            .map(|(download, _)| download.clone())
            .collect(),
    )
    .await?;
    Ok(UntrackedPendingImports {
        imports: candidates
            .into_iter()
            .filter(|(download, _)| !held.contains(download))
            .map(|(_, record)| record)
            .collect(),
        next_after,
    })
}

/// Of `downloads`, those an import still holds the sources of. A payload that
/// cannot be read counts as holding them.
async fn downloads_with_held_sources(
    datastore: &StoreDatastore,
    downloads: HashSet<String>,
) -> AppResult<HashSet<String>> {
    if downloads.is_empty() {
        return Ok(HashSet::new());
    }
    let sql = format!(
        "SELECT canonical_download_id, payload_json FROM imports
         WHERE canonical_download_id IN ({})",
        placeholders(downloads.len())
    );
    let args: Vec<SqlArg> = downloads.into_iter().map(SqlArg::Text).collect();
    let mut held = HashSet::new();
    for row in SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await? {
        if super::import_store::archive_import_has_pending_sources(&row).unwrap_or(true) {
            held.insert(row.text("canonical_download_id")?);
        }
    }
    Ok(held)
}

pub(super) async fn expire_untracked_pending_imports(
    datastore: &StoreDatastore,
    cutoffs: &ImportExpiryCutoffs,
    expired: &[ExpiredImport],
) -> AppResult<u64> {
    if expired.is_empty() {
        return Ok(0);
    }
    let cutoffs = *cutoffs;
    let expired = expired.to_vec();
    SqlRuntime::run_in_transaction(datastore, "expire_pending_imports", move |tx| {
        let expired = expired.clone();
        Box::pin(async move {
            let now = Utc::now();
            let (filter, filter_args) = untracked_filter(&cutoffs);
            // The status and age are repeated on the row being written, so a
            // writer that got to it first wins.
            let sql = format!(
                "UPDATE imports
                 SET status = {{}}, result_json = {{}}, import_transfer_phase = NULL,
                     finished_at = {{}}, updated_at = {{}}
                 WHERE id = {{}} AND status = {{}} AND updated_at < {{}}
                   AND EXISTS (SELECT 1 FROM {UNTRACKED_FROM}
                       WHERE i.id = imports.id AND {filter})"
            );
            let mut changed = 0;
            for import in expired {
                let mut args = vec![
                    SqlArg::Text(ImportStatus::Failed.as_str().into()),
                    json_arg_for_tx(tx, Some(&import.result_json))?,
                    SqlArg::Timestamp(now),
                    SqlArg::Timestamp(now),
                    SqlArg::Text(import.import_id),
                    SqlArg::Text(ImportStatus::Pending.as_str().into()),
                    SqlArg::Timestamp(cutoffs.untouched_since),
                ];
                args.extend(filter_args.iter().cloned());
                changed += SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
            }
            Ok(changed)
        })
    })
    .await
}

#[cfg(test)]
#[path = "import_expiry_tests.rs"]
mod tests;
