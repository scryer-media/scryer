//! Persistence for the Sonarr/Radarr compatibility API: the integer id map
//! (`arr_compat_ids`) and the narrow catalog reads its endpoints emit.
//!
//! Every read selects only the emitted columns and is served by an index:
//! `arr_compat_ids` by its `(kind, scryer_id)` unique key one way and its
//! primary key the other, `media_files` by `idx_media_files_title_path` or its
//! primary key, `episodes` by `idx_episodes_title`, and `file_episode_map` by
//! its `(file_id, episode_id)` primary key or `idx_file_episode_map_episode`.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use scryer_application::AppResult;
use scryer_application::arr_compat::{
    ArrCompatEpisodeLink, ArrCompatEpisodeRow, ArrCompatFileRow, ArrCompatRepository,
    ArrEpisodeLinkScope, ArrIdKind,
};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::media::search::media_file_store::live_media_file_predicate_for;
use crate::queries::sql_runtime::{SqlArg, SqlRow, SqlRuntime, StoreDatastore};

/// Ids per statement once a list is too long for one statement.
const ID_CHUNK: usize = 500;

#[derive(Clone)]
pub struct ArrCompatStore {
    datastore: StoreDatastore,
}

impl ArrCompatStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    async fn allocated(
        &self,
        kind: ArrIdKind,
        scryer_ids: &[String],
    ) -> AppResult<HashMap<String, i64>> {
        let limit = max_binds(&self.datastore.read_exec());
        let (ids, per_statement) = id_list_statements(scryer_ids, 1, 1, limit, chunk_for(limit, 1));
        let mut found = HashMap::with_capacity(ids.len());
        for chunk in ids.chunks(per_statement) {
            if chunk.is_empty() {
                continue;
            }
            let sql = format!(
                "SELECT id, scryer_id FROM arr_compat_ids WHERE kind = {{}} AND scryer_id IN ({})",
                placeholders(chunk.len())
            );
            let mut args = Vec::with_capacity(chunk.len() + 1);
            args.push(SqlArg::Text(kind.as_str().to_owned()));
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                found.insert(row.text("scryer_id")?, row.i64("id")?);
            }
        }
        Ok(found)
    }

    fn file_columns() -> &'static str {
        "mf.id, mf.title_id, mf.file_path, mf.size_bytes, mf.role, mf.created_at"
    }
}

/// Ids per statement for a split list: [`ID_CHUNK`], or fewer when the
/// engine's bind limit leaves less room beside `other_binds`.
fn chunk_for(max_binds: usize, other_binds: usize) -> usize {
    ID_CHUNK.min(max_binds.saturating_sub(other_binds)).max(1)
}

fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

fn file_row(row: &SqlRow) -> AppResult<ArrCompatFileRow> {
    Ok(ArrCompatFileRow {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        path: row.text("file_path")?,
        size_bytes: row.i64("size_bytes")?,
        primary: row.text("role")? != "additional",
        created_at: row.timestamp_text("created_at")?,
    })
}

#[async_trait]
impl ArrCompatRepository for ArrCompatStore {
    async fn arr_ids(
        &self,
        kind: ArrIdKind,
        scryer_ids: &[String],
    ) -> AppResult<HashMap<String, i64>> {
        if scryer_ids.is_empty() {
            return Ok(HashMap::new());
        }
        let mut found = self.allocated(kind, scryer_ids).await?;
        let mut seen = HashSet::new();
        let missing: Vec<String> = scryer_ids
            .iter()
            .filter(|id| !found.contains_key(*id) && seen.insert(id.as_str()))
            .cloned()
            .collect();
        if missing.is_empty() {
            return Ok(found);
        }
        // One multi-row insert per chunk, in the caller's order, so a page of
        // new records gets ascending ids. A concurrent allocation of the same
        // record is absorbed by the unique key; the read below sees whichever
        // id won.
        let rows: Vec<Vec<SqlArg>> = missing
            .iter()
            .map(|id| {
                vec![
                    SqlArg::Text(kind.as_str().to_owned()),
                    SqlArg::Text(id.clone()),
                ]
            })
            .collect();
        SqlRuntime::run_in_transaction(&self.datastore, "arr_compat_allocate_ids", move |tx| {
            let rows = rows.clone();
            Box::pin(async move {
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO arr_compat_ids (kind, scryer_id)",
                    2,
                    rows,
                    "ON CONFLICT (kind, scryer_id) DO NOTHING",
                )
                .await
            })
        })
        .await?;
        found.extend(self.allocated(kind, &missing).await?);
        Ok(found)
    }

    async fn scryer_id(&self, kind: ArrIdKind, arr_id: i64) -> AppResult<Option<String>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT scryer_id FROM arr_compat_ids WHERE id = {} AND kind = {}",
            &[SqlArg::I64(arr_id), SqlArg::Text(kind.as_str().to_owned())],
        )
        .await?
        .map(|row| row.text("scryer_id"))
        .transpose()
    }

    async fn live_files_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<ArrCompatFileRow>> {
        let limit = max_binds(&self.datastore.read_exec());
        let (ids, per_statement) = id_list_statements(title_ids, 1, 0, limit, chunk_for(limit, 0));
        let live = live_media_file_predicate_for(&self.datastore, "mf");
        let mut files = Vec::new();
        for chunk in ids.chunks(per_statement) {
            if chunk.is_empty() {
                continue;
            }
            let sql = format!(
                "SELECT {} FROM media_files mf WHERE mf.title_id IN ({}) AND {live}",
                Self::file_columns(),
                placeholders(chunk.len())
            );
            let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                files.push(file_row(&row)?);
            }
        }
        Ok(files)
    }

    async fn live_file(&self, file_id: &str) -> AppResult<Option<ArrCompatFileRow>> {
        let sql = format!(
            "SELECT {} FROM media_files mf WHERE mf.id = {{}} AND {}",
            Self::file_columns(),
            live_media_file_predicate_for(&self.datastore, "mf")
        );
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(file_id.to_owned())],
        )
        .await?
        .as_ref()
        .map(file_row)
        .transpose()
    }

    async fn title_episodes(&self, title_id: &str) -> AppResult<Vec<ArrCompatEpisodeRow>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, season_number, episode_number, monitored FROM episodes WHERE title_id = {}",
            &[SqlArg::Text(title_id.to_owned())],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(ArrCompatEpisodeRow {
                id: row.text("id")?,
                season_number: row.opt_text("season_number")?,
                episode_number: row.opt_text("episode_number")?,
                monitored: row.bool("monitored")?,
            })
        })
        .collect()
    }

    async fn episode_links(
        &self,
        scope: ArrEpisodeLinkScope<'_>,
    ) -> AppResult<Vec<ArrCompatEpisodeLink>> {
        let (filter, id) = match scope {
            ArrEpisodeLinkScope::Title(id) => ("e.title_id = {}", id),
            ArrEpisodeLinkScope::File(id) => ("fem.file_id = {}", id),
        };
        let sql = format!(
            "SELECT fem.file_id, fem.episode_id, fem.role, e.season_number
               FROM file_episode_map fem
               JOIN episodes e ON e.id = fem.episode_id
               JOIN media_files mf ON mf.id = fem.file_id
              WHERE {filter} AND {}",
            live_media_file_predicate_for(&self.datastore, "mf")
        );
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(id.to_owned())],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(ArrCompatEpisodeLink {
                file_id: row.text("file_id")?,
                episode_id: row.text("episode_id")?,
                primary: row.text("role")? == "primary",
                season_number: row.opt_text("season_number")?,
            })
        })
        .collect()
    }
}

#[cfg(test)]
#[path = "arr_compat_store_tests.rs"]
mod tests;
