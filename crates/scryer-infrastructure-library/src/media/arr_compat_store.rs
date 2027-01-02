//! Persistence for the Sonarr/Radarr compatibility API: the integer id map
//! (`arr_compat_ids`), the commands clients started (`arr_compat_commands` and
//! their runs in `arr_compat_command_runs`), and the narrow catalog reads its
//! endpoints emit.
//!
//! Every read selects only the emitted columns and is served by an index:
//! `arr_compat_ids` by its `(kind, scryer_id)` unique key one way and its
//! primary key the other, a command and its runs by their primary keys, `media_files` by `idx_media_files_title_path` or its
//! primary key, `episodes` by `idx_episodes_title`, and `file_episode_map` by
//! its `(file_id, episode_id)` primary key or `idx_file_episode_map_episode`.

use std::collections::{HashMap, HashSet};

use async_trait::async_trait;
use scryer_application::arr_compat::{
    ArrCommandRecord, ArrCommandRunRow, ArrCompatEpisodeLink, ArrCompatEpisodeRow,
    ArrCompatFileRow, ArrCompatRepository, ArrEpisodeLinkScope, ArrHistoryGrabRecord,
    ArrHistoryQuery, ArrHistoryRows, ArrIdKind,
};

use scryer_application::{AppError, AppResult, JobRunStatus};

use crate::media::id_list_statements::{id_list_statements, max_binds};
use crate::media::search::media_file_store::live_media_file_predicate_for;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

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

    /// Rows of `sql` for every id in `ids`, where `sql` holds `{ids}` for the
    /// id placeholders and `prefix` binds before them. A list that fits one
    /// statement is one statement.
    async fn fetch_for_ids(
        &self,
        sql: &str,
        prefix: &[SqlArg],
        ids: &[String],
    ) -> AppResult<Vec<SqlRow>> {
        let limit = max_binds(&self.datastore.read_exec());
        let (ids, per_statement) =
            id_list_statements(ids, 1, prefix.len(), limit, chunk_for(limit, prefix.len()));
        let mut rows = Vec::new();
        for chunk in ids.chunks(per_statement) {
            if chunk.is_empty() {
                continue;
            }
            let statement = sql.replace("{ids}", &placeholders(chunk.len()));
            let mut args = prefix.to_vec();
            args.extend(chunk.iter().cloned().map(SqlArg::Text));
            rows.extend(
                SqlRuntime::fetch_all(self.datastore.read_exec(), &statement, &args).await?,
            );
        }
        Ok(rows)
    }

    fn file_columns() -> &'static str {
        "mf.id, mf.title_id, mf.file_path, mf.size_bytes, mf.role, mf.created_at"
    }
}

/// Selects the commands none of whose job runs remain. Each probe goes
/// through primary keys: the command's runs by `command_id`, then each run in
/// `workflow_operations` by id.
pub(crate) const ORPHANED_COMMAND_PREDICATE: &str = "NOT EXISTS (
    SELECT 1 FROM arr_compat_command_runs r
      JOIN workflow_operations wo ON wo.id = r.run_id
     WHERE r.command_id = arr_compat_commands.id)";

/// Selects the run rows of commands that are gone, by the primary key of
/// `arr_compat_commands`.
pub(crate) const ORPHANED_COMMAND_RUN_PREDICATE: &str = "NOT EXISTS (
    SELECT 1 FROM arr_compat_commands c WHERE c.id = arr_compat_command_runs.command_id)";

/// Selects the ids of grabs and failed downloads whose submission is gone.
/// The `(kind, scryer_id)` unique key serves the walk by kind, and each
/// probe goes through the primary key of `download_submissions`.
pub(crate) const ORPHANED_SUBMISSION_HISTORY_ID_PREDICATE: &str =
    "kind IN ('history_grab', 'history_failed') AND NOT EXISTS (
    SELECT 1 FROM download_submissions s WHERE s.id = arr_compat_ids.scryer_id)";

/// Selects the ids of imports whose import artifact is gone, the same way
/// through the primary key of `download_import_artifacts`.
pub(crate) const ORPHANED_IMPORT_HISTORY_ID_PREDICATE: &str =
    "kind = 'history_import' AND NOT EXISTS (
    SELECT 1 FROM download_import_artifacts a WHERE a.id = arr_compat_ids.scryer_id)";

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

fn episode_row(row: &SqlRow) -> AppResult<ArrCompatEpisodeRow> {
    Ok(ArrCompatEpisodeRow {
        id: row.text("id")?,
        title_id: row.text("title_id")?,
        season_number: row.opt_text("season_number")?,
        episode_number: row.opt_text("episode_number")?,
        monitored: row.bool("monitored")?,
    })
}

const EPISODE_COLUMNS: &str = "id, title_id, season_number, episode_number, monitored";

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

    async fn scryer_ids(
        &self,
        kind: ArrIdKind,
        arr_ids: &[i64],
    ) -> AppResult<HashMap<i64, String>> {
        let mut distinct = arr_ids.to_vec();
        distinct.sort_unstable();
        distinct.dedup();
        let limit = max_binds(&self.datastore.read_exec());
        let mut found = HashMap::with_capacity(distinct.len());
        for chunk in distinct.chunks(chunk_for(limit, 1)) {
            let sql = format!(
                "SELECT id, scryer_id FROM arr_compat_ids WHERE kind = {{}} AND id IN ({})",
                placeholders(chunk.len())
            );
            let mut args = Vec::with_capacity(chunk.len() + 1);
            args.push(SqlArg::Text(kind.as_str().to_owned()));
            args.extend(chunk.iter().copied().map(SqlArg::I64));
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                found.insert(row.i64("id")?, row.text("scryer_id")?);
            }
        }
        Ok(found)
    }

    async fn episodes_by_ids(&self, episode_ids: &[String]) -> AppResult<Vec<ArrCompatEpisodeRow>> {
        self.fetch_for_ids(
            &format!("SELECT {EPISODE_COLUMNS} FROM episodes WHERE id IN ({{ids}})"),
            &[],
            episode_ids,
        )
        .await?
        .iter()
        .map(episode_row)
        .collect()
    }

    async fn create_command(&self, actor_user_id: &str, run_ids: &[String]) -> AppResult<i64> {
        let actor_user_id = actor_user_id.to_owned();
        let run_ids = run_ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "arr_compat_create_command", move |tx| {
            let actor_user_id = actor_user_id.clone();
            let run_ids = run_ids.clone();
            Box::pin(async move {
                let id = SqlRuntime::fetch_all(
                    SqlExec::Tx(tx),
                    "INSERT INTO arr_compat_commands (actor_user_id) VALUES ({}) RETURNING id",
                    &[SqlArg::Text(actor_user_id)],
                )
                .await?
                .first()
                .map(|row| row.i64("id"))
                .transpose()?
                .ok_or_else(|| {
                    scryer_application::AppError::Repository(
                        "inserting an Arr compatibility command returned no id".into(),
                    )
                })?;
                let rows: Vec<Vec<SqlArg>> = run_ids
                    .into_iter()
                    .enumerate()
                    .map(|(position, run_id)| {
                        vec![
                            SqlArg::I64(id),
                            SqlArg::I64(position as i64),
                            SqlArg::Text(run_id),
                        ]
                    })
                    .collect();
                SqlRuntime::execute_batch_insert(
                    tx,
                    "INSERT INTO arr_compat_command_runs (command_id, position, run_id)",
                    3,
                    rows,
                    "",
                )
                .await?;
                Ok(id)
            })
        })
        .await
    }

    async fn command(&self, arr_id: i64) -> AppResult<Option<ArrCommandRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT c.actor_user_id, r.run_id
               FROM arr_compat_commands c
               LEFT JOIN arr_compat_command_runs r ON r.command_id = c.id
              WHERE c.id = {}
              ORDER BY r.position",
            &[SqlArg::I64(arr_id)],
        )
        .await?;
        let Some(first) = rows.first() else {
            return Ok(None);
        };
        let actor_user_id = first.text("actor_user_id")?;
        let mut run_ids = Vec::with_capacity(rows.len());
        for row in &rows {
            if let Some(run_id) = row.opt_text("run_id")? {
                run_ids.push(run_id);
            }
        }
        Ok(Some(ArrCommandRecord {
            actor_user_id,
            run_ids,
        }))
    }

    async fn command_runs(&self, run_ids: &[String]) -> AppResult<Vec<ArrCommandRunRow>> {
        self.fetch_for_ids(
            "SELECT id, status, actor_user_id, created_at, started_at, completed_at,
                    CAST(progress_json AS TEXT) AS progress_json
               FROM workflow_operations WHERE id IN ({ids})",
            &[],
            run_ids,
        )
        .await?
        .iter()
        .map(|row| {
            Ok(ArrCommandRunRow {
                id: row.text("id")?,
                status: run_status(&row.text("status")?)?,
                actor_user_id: row.opt_text("actor_user_id")?,
                created_at: row.timestamp_text("created_at")?,
                started_at: row.opt_timestamp_text("started_at")?,
                completed_at: row.opt_timestamp_text("completed_at")?,
                progress_json: row.opt_text("progress_json")?,
            })
        })
        .collect()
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

    async fn live_files(&self, file_ids: &[String]) -> AppResult<Vec<ArrCompatFileRow>> {
        self.fetch_for_ids(
            &format!(
                "SELECT {} FROM media_files mf WHERE mf.id IN ({{ids}}) AND {}",
                Self::file_columns(),
                live_media_file_predicate_for(&self.datastore, "mf")
            ),
            &[],
            file_ids,
        )
        .await?
        .iter()
        .map(file_row)
        .collect()
    }

    async fn title_episodes(&self, title_id: &str) -> AppResult<Vec<ArrCompatEpisodeRow>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!("SELECT {EPISODE_COLUMNS} FROM episodes WHERE title_id = {{}}"),
            &[SqlArg::Text(title_id.to_owned())],
        )
        .await?
        .iter()
        .map(episode_row)
        .collect()
    }

    async fn episode_links(
        &self,
        scope: ArrEpisodeLinkScope<'_>,
    ) -> AppResult<Vec<ArrCompatEpisodeLink>> {
        let select = |filter: &str| {
            format!(
                "SELECT fem.file_id, fem.episode_id, fem.role, e.season_number
                   FROM file_episode_map fem
                   JOIN episodes e ON e.id = fem.episode_id
                   JOIN media_files mf ON mf.id = fem.file_id
                  WHERE {filter} AND {}",
                live_media_file_predicate_for(&self.datastore, "mf")
            )
        };
        let rows = match scope {
            ArrEpisodeLinkScope::Title(id) => {
                SqlRuntime::fetch_all(
                    self.datastore.read_exec(),
                    &select("e.title_id = {}"),
                    &[SqlArg::Text(id.to_owned())],
                )
                .await?
            }
            ArrEpisodeLinkScope::File(id) => {
                SqlRuntime::fetch_all(
                    self.datastore.read_exec(),
                    &select("fem.file_id = {}"),
                    &[SqlArg::Text(id.to_owned())],
                )
                .await?
            }
            ArrEpisodeLinkScope::Episodes(ids) => {
                self.fetch_for_ids(&select("fem.episode_id IN ({ids})"), &[], ids)
                    .await?
            }
        };
        rows.iter()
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

    async fn history_page(&self, query: &ArrHistoryQuery) -> AppResult<ArrHistoryRows> {
        crate::media::arr_compat_history::history_page(&self.datastore, query).await
    }

    async fn history_record_id(&self, arr_id: i64) -> AppResult<Option<(ArrIdKind, String)>> {
        let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT kind, scryer_id FROM arr_compat_ids WHERE id = {}",
            &[SqlArg::I64(arr_id)],
        )
        .await?
        else {
            return Ok(None);
        };
        let kind = row.text("kind")?;
        let Some(kind) = ArrIdKind::HISTORY
            .into_iter()
            .find(|history| history.as_str() == kind)
        else {
            return Ok(None);
        };
        Ok(Some((kind, row.text("scryer_id")?)))
    }

    async fn history_grab(
        &self,
        kind: ArrIdKind,
        scryer_id: &str,
    ) -> AppResult<Option<ArrHistoryGrabRecord>> {
        crate::media::arr_compat_history::history_grab(&self.datastore, kind, scryer_id).await
    }

    async fn arr_id_records_after(
        &self,
        kind: ArrIdKind,
        after: Option<&str>,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        let limit = i64::try_from(limit).unwrap_or(i64::MAX);
        let kind = SqlArg::Text(kind.as_str().to_owned());
        let rows = match after {
            Some(after) => {
                SqlRuntime::fetch_all(
                    self.datastore.read_exec(),
                    ARR_ID_RECORDS_AFTER_SQL,
                    &[kind, SqlArg::Text(after.to_owned()), SqlArg::I64(limit)],
                )
                .await?
            }
            None => {
                SqlRuntime::fetch_all(
                    self.datastore.read_exec(),
                    ARR_ID_RECORDS_FIRST_SQL,
                    &[kind, SqlArg::I64(limit)],
                )
                .await?
            }
        };
        rows.iter().map(|row| row.text("scryer_id")).collect()
    }

    async fn delete_arr_ids(&self, kind: ArrIdKind, scryer_ids: &[String]) -> AppResult<u64> {
        if scryer_ids.is_empty() {
            return Ok(0);
        }
        let limit = max_binds(&self.datastore.read_exec());
        let (ids, per_statement) = id_list_statements(scryer_ids, 1, 1, limit, chunk_for(limit, 1));
        let statements: Vec<(String, Vec<SqlArg>)> = ids
            .chunks(per_statement)
            .filter(|chunk| !chunk.is_empty())
            .map(|chunk| {
                let sql = format!(
                    "DELETE FROM arr_compat_ids WHERE kind = {{}} AND scryer_id IN ({})",
                    placeholders(chunk.len())
                );
                let mut args = Vec::with_capacity(chunk.len() + 1);
                args.push(SqlArg::Text(kind.as_str().to_owned()));
                args.extend(chunk.iter().cloned().map(SqlArg::Text));
                (sql, args)
            })
            .collect();
        SqlRuntime::run_in_transaction(&self.datastore, "arr_compat_delete_ids", move |tx| {
            let statements = statements.clone();
            Box::pin(async move {
                let mut deleted = 0;
                for (sql, args) in &statements {
                    deleted += tx.execute(sql, args).await?;
                }
                Ok(deleted)
            })
        })
        .await
    }
}

/// The first records of a kind that hold an Arr id, by the `(kind,
/// scryer_id)` unique key.
pub(crate) const ARR_ID_RECORDS_FIRST_SQL: &str =
    "SELECT scryer_id FROM arr_compat_ids WHERE kind = {} ORDER BY scryer_id LIMIT {}";

/// The records of a kind after one, by the same key.
pub(crate) const ARR_ID_RECORDS_AFTER_SQL: &str = "SELECT scryer_id FROM arr_compat_ids
  WHERE kind = {} AND scryer_id > {} ORDER BY scryer_id LIMIT {}";

/// A stored run status, refused when it is none Scryer writes.
fn run_status(stored: &str) -> AppResult<JobRunStatus> {
    JobRunStatus::parse(stored)
        .ok_or_else(|| AppError::Repository(format!("unknown workflow run status {stored:?}")))
}

#[cfg(test)]
#[path = "arr_compat_store_tests.rs"]
mod tests;
