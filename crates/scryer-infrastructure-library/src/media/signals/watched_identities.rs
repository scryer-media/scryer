//! Storage for what each participant finished, by metadata-source id.

use std::collections::HashMap;
use std::sync::Arc;

use chrono::{DateTime, Utc};
use scryer_application::media_server_signals::{
    StoredWatchedIdentity, WatchedDiscoveryIdentities, WatchedIdentity, WatchedIdentityKey,
    WatchedIdentitySource, WatchedMediaKind, changed_watched_identities,
};
use scryer_application::{AppError, AppResult};

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const ROW_WIDTH: usize = 9;

/// Both reads walk `idx_media_server_watched_identities_user` from the newest
/// play backwards and never touch the table.
const WATCHED_MOVIES_SQL: &str = "SELECT media_kind, source, external_id
       FROM media_server_watched_identities
      WHERE scryer_user_id = {} AND media_kind = {}
      ORDER BY last_played_at DESC NULLS LAST, source, external_id
      LIMIT {}";
const WATCHED_SERIES_SQL: &str = "SELECT media_kind, source, external_id
       FROM media_server_watched_identities
      WHERE scryer_user_id = {} AND media_kind = {} AND finished_items >= {}
      ORDER BY last_played_at DESC NULLS LAST, source, external_id
      LIMIT {}";

fn text(value: &str) -> SqlArg {
    SqlArg::Text(value.to_string())
}

fn row_limit(limit: usize) -> SqlArg {
    SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX))
}

fn identity_key(row: &SqlRow) -> AppResult<WatchedIdentityKey> {
    let unknown =
        |column: &str| AppError::Repository(format!("a watched identity has an unknown {column}"));
    Ok(WatchedIdentityKey {
        kind: WatchedMediaKind::parse_storage(&row.text("media_kind")?)
            .ok_or_else(|| unknown("media kind"))?,
        source: WatchedIdentitySource::parse_storage(&row.text("source")?)
            .ok_or_else(|| unknown("source"))?,
        external_id: row.text("external_id")?,
    })
}

async fn stored_identities(
    datastore: &StoreDatastore,
    connection_id: &str,
    external_user_id: &str,
) -> AppResult<HashMap<WatchedIdentityKey, StoredWatchedIdentity>> {
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT media_kind, source, external_id, scryer_user_id, finished_items,
                last_played_at, last_seen_at
           FROM media_server_watched_identities
          WHERE connection_id = {} AND external_user_id = {}",
        &[text(connection_id), text(external_user_id)],
    )
    .await?
    .iter()
    .map(|row| {
        let key = identity_key(row)?;
        Ok((
            key.clone(),
            StoredWatchedIdentity {
                identity: WatchedIdentity {
                    key,
                    finished_items: row.i64("finished_items")?,
                    last_played_at: row.opt_timestamp("last_played_at")?,
                },
                scryer_user_id: row.text("scryer_user_id")?,
                last_seen_at: row.timestamp("last_seen_at")?,
            },
        ))
    })
    .collect()
}

pub(super) async fn merge(
    datastore: &StoreDatastore,
    connection_id: &str,
    external_user_id: &str,
    scryer_user_id: &str,
    seen: &[WatchedIdentity],
    seen_at: DateTime<Utc>,
) -> AppResult<u64> {
    if seen.is_empty() {
        return Ok(0);
    }
    let stored = stored_identities(datastore, connection_id, external_user_id).await?;
    let changed = changed_watched_identities(&stored, seen, scryer_user_id, seen_at);
    if changed.is_empty() {
        return Ok(0);
    }
    let written = changed.len() as u64;
    let connection_id: Arc<str> = connection_id.into();
    let external_user_id: Arc<str> = external_user_id.into();
    let changed = Arc::new(changed);
    SqlRuntime::run_in_transaction(datastore, "merge_watched_identities", move |tx| {
        let connection_id = Arc::clone(&connection_id);
        let external_user_id = Arc::clone(&external_user_id);
        let changed = Arc::clone(&changed);
        Box::pin(async move {
            let rows = changed
                .iter()
                .map(|row| {
                    vec![
                        text(&connection_id),
                        text(&external_user_id),
                        text(row.identity.key.kind.as_storage_str()),
                        text(row.identity.key.source.as_storage_str()),
                        text(&row.identity.key.external_id),
                        text(&row.scryer_user_id),
                        SqlArg::I64(row.identity.finished_items),
                        SqlArg::OptTimestamp(row.identity.last_played_at),
                        SqlArg::Timestamp(row.last_seen_at),
                    ]
                })
                .collect();
            SqlRuntime::execute_batch_insert(
                tx,
                "INSERT INTO media_server_watched_identities (
                    connection_id, external_user_id, media_kind, source, external_id,
                    scryer_user_id, finished_items, last_played_at, last_seen_at)",
                ROW_WIDTH,
                rows,
                " ON CONFLICT (connection_id, external_user_id, media_kind, source, external_id)
                  DO UPDATE SET
                    scryer_user_id = excluded.scryer_user_id,
                    finished_items = excluded.finished_items,
                    last_played_at = excluded.last_played_at,
                    last_seen_at = excluded.last_seen_at",
            )
            .await?;
            Ok(())
        })
    })
    .await?;
    Ok(written)
}

pub(super) async fn prune(
    datastore: &StoreDatastore,
    unseen_since: DateTime<Utc>,
) -> AppResult<u64> {
    let expired = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT external_id FROM media_server_watched_identities
          WHERE last_seen_at < {} LIMIT 1",
        &[SqlArg::Timestamp(unseen_since)],
    )
    .await?;
    if expired.is_none() {
        return Ok(0);
    }
    SqlRuntime::execute_write(
        datastore,
        "prune_watched_identities",
        "DELETE FROM media_server_watched_identities WHERE last_seen_at < {}",
        vec![SqlArg::Timestamp(unseen_since)],
    )
    .await
}

pub(super) async fn for_discovery(
    datastore: &StoreDatastore,
    scryer_user_id: &str,
    movie_limit: usize,
    min_finished_episodes: i64,
    series_limit: usize,
) -> AppResult<WatchedDiscoveryIdentities> {
    let movies = SqlRuntime::fetch_all(
        datastore.read_exec(),
        WATCHED_MOVIES_SQL,
        &[
            text(scryer_user_id),
            text(WatchedMediaKind::Movie.as_storage_str()),
            row_limit(movie_limit),
        ],
    )
    .await?;
    let series = SqlRuntime::fetch_all(
        datastore.read_exec(),
        WATCHED_SERIES_SQL,
        &[
            text(scryer_user_id),
            text(WatchedMediaKind::Series.as_storage_str()),
            SqlArg::I64(min_finished_episodes),
            row_limit(series_limit),
        ],
    )
    .await?;
    Ok(WatchedDiscoveryIdentities {
        movies: movies.iter().map(identity_key).collect::<AppResult<_>>()?,
        series: series.iter().map(identity_key).collect::<AppResult<_>>()?,
    })
}

#[cfg(test)]
#[path = "watched_identities_tests.rs"]
mod tests;
