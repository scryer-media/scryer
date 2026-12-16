use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::AppResult;
use scryer_application::transcoding::executors::{ExecutorRef, TranscodeExecutorRepository};
use scryer_application::transcoding::ssh_hosts::executor::SshFfmpegProbe;
use scryer_application::transcoding::ssh_hosts::{
    MAX_SSH_HOSTS, TranscodeSshHost, limit_reached, name_taken, not_found,
};
use scryer_application::transcoding::storage_mappings::StorageMapping;
use scryer_application::transcoding::threads::ExecutorThreads;
use scryer_application::transcoding::workers::capabilities::WorkerCapabilities;

use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, StoreDatastore};

const SSH_HOST_COLUMNS: &str = "id, name, proxy_config_id, ffmpeg_path, scratch_dir, is_enabled, created_at, updated_at, cpu_threads, worker_path";

/// Host ids read per statement; [`MAX_SSH_HOSTS`] fits in one.
const PROBE_READ_CHUNK: usize = 500;

/// SSH transcode hosts, and the storage mappings of every transcode executor.
#[derive(Clone)]
pub struct TranscodeExecutorStore {
    datastore: StoreDatastore,
}

impl TranscodeExecutorStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl TranscodeExecutorRepository for TranscodeExecutorStore {
    async fn list_ssh_hosts(&self) -> AppResult<Vec<TranscodeSshHost>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SSH_HOST_COLUMNS} FROM transcode_ssh_hosts
                 ORDER BY LOWER(name) ASC, id ASC LIMIT {MAX_SSH_HOSTS}"
            ),
            &[],
        )
        .await?
        .iter()
        .map(row_to_ssh_host)
        .collect()
    }

    async fn get_ssh_host(&self, id: &str) -> AppResult<Option<TranscodeSshHost>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {SSH_HOST_COLUMNS} FROM transcode_ssh_hosts WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .as_ref()
        .map(row_to_ssh_host)
        .transpose()
    }

    async fn create_ssh_host(&self, host: TranscodeSshHost) -> AppResult<()> {
        SqlRuntime::run_in_transaction(&self.datastore, "create_transcode_ssh_host", move |tx| {
            let host = host.clone();
            Box::pin(async move {
                let count = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    "SELECT COUNT(*) AS hosts FROM transcode_ssh_hosts",
                    &[],
                )
                .await?
                .map(|row| row.i64("hosts"))
                .transpose()?
                .unwrap_or(0);
                if count.max(0) as usize >= MAX_SSH_HOSTS {
                    return Err(limit_reached());
                }
                ensure_unique_name(SqlExec::Tx(tx), &host.name, &host.id).await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    &format!(
                        "INSERT INTO transcode_ssh_hosts ({SSH_HOST_COLUMNS})
                         VALUES ({{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}})"
                    ),
                    &[
                        SqlArg::Text(host.id),
                        SqlArg::Text(host.name),
                        SqlArg::Text(host.proxy_config_id),
                        SqlArg::Text(host.ffmpeg_path),
                        SqlArg::Text(host.scratch_dir),
                        SqlArg::Bool(host.is_enabled),
                        SqlArg::Timestamp(host.created_at),
                        SqlArg::Timestamp(host.updated_at),
                        SqlArg::OptI32(host.cpu_threads.stored().map(i32::from)),
                        SqlArg::Text(host.worker_path),
                    ],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn update_ssh_host(&self, host: TranscodeSshHost) -> AppResult<()> {
        SqlRuntime::run_in_transaction(&self.datastore, "update_transcode_ssh_host", move |tx| {
            let host = host.clone();
            Box::pin(async move {
                ensure_unique_name(SqlExec::Tx(tx), &host.name, &host.id).await?;
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE transcode_ssh_hosts
                     SET name = {}, proxy_config_id = {}, ffmpeg_path = {}, scratch_dir = {},
                         is_enabled = {}, updated_at = {}, worker_path = {}
                     WHERE id = {}",
                    &[
                        SqlArg::Text(host.name),
                        SqlArg::Text(host.proxy_config_id),
                        SqlArg::Text(host.ffmpeg_path),
                        SqlArg::Text(host.scratch_dir),
                        SqlArg::Bool(host.is_enabled),
                        SqlArg::Timestamp(host.updated_at),
                        SqlArg::Text(host.worker_path),
                        SqlArg::Text(host.id.clone()),
                    ],
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&host.id));
                }
                Ok(())
            })
        })
        .await
    }

    async fn set_ssh_host_enabled(
        &self,
        id: &str,
        enabled: bool,
        at: DateTime<Utc>,
    ) -> AppResult<()> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "set_transcode_ssh_host_enabled",
            "UPDATE transcode_ssh_hosts SET is_enabled = {}, updated_at = {} WHERE id = {}",
            vec![
                SqlArg::Bool(enabled),
                SqlArg::Timestamp(at),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await?;
        if rows == 0 {
            return Err(not_found(id));
        }
        Ok(())
    }

    async fn set_ssh_host_cpu_threads(&self, id: &str, threads: ExecutorThreads) -> AppResult<()> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "set_transcode_ssh_host_cpu_threads",
            "UPDATE transcode_ssh_hosts SET cpu_threads = {} WHERE id = {}",
            vec![
                SqlArg::OptI32(threads.stored().map(i32::from)),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await?;
        if rows == 0 {
            return Err(not_found(id));
        }
        Ok(())
    }

    async fn remove_ssh_host(&self, id: &str) -> AppResult<()> {
        let id = id.to_string();
        SqlRuntime::run_in_transaction(&self.datastore, "remove_transcode_ssh_host", move |tx| {
            let id = id.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_storage_mappings
                     WHERE executor_kind = 'ssh_host' AND executor_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_ssh_host_probes WHERE ssh_host_id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                let rows = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM transcode_ssh_hosts WHERE id = {}",
                    &[SqlArg::Text(id.clone())],
                )
                .await?;
                if rows == 0 {
                    return Err(not_found(&id));
                }
                Ok(())
            })
        })
        .await
    }

    async fn ssh_host_names_using_proxy(
        &self,
        proxy_config_id: &str,
        enabled_only: bool,
    ) -> AppResult<Vec<String>> {
        let filter = if enabled_only {
            " AND is_enabled = {}"
        } else {
            ""
        };
        let mut args = vec![SqlArg::Text(proxy_config_id.to_string())];
        if enabled_only {
            args.push(SqlArg::Bool(true));
        }
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT name FROM transcode_ssh_hosts WHERE proxy_config_id = {{}}{filter}
                 ORDER BY LOWER(name) ASC, id ASC LIMIT {MAX_SSH_HOSTS}"
            ),
            &args,
        )
        .await?
        .iter()
        .map(|row| row.text("name"))
        .collect()
    }

    async fn storage_mappings(&self, executor: &ExecutorRef) -> AppResult<Vec<StorageMapping>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT scryer_prefix, host_prefix FROM transcode_storage_mappings
             WHERE executor_kind = {} AND executor_id = {}
             ORDER BY position ASC",
            &[
                SqlArg::Text(executor.kind_str().to_string()),
                SqlArg::Text(executor.id().to_string()),
            ],
        )
        .await?
        .iter()
        .map(|row| {
            Ok(StorageMapping {
                scryer_prefix: row.text("scryer_prefix")?,
                host_prefix: row.text("host_prefix")?,
            })
        })
        .collect()
    }

    async fn replace_storage_mappings(
        &self,
        executor: &ExecutorRef,
        mappings: Vec<StorageMapping>,
    ) -> AppResult<()> {
        let executor = executor.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_transcode_storage_mappings",
            move |tx| {
                let executor = executor.clone();
                let mappings = mappings.clone();
                Box::pin(async move {
                    // The executor's row is read inside the transaction, so a
                    // removal racing this write cannot leave mappings behind.
                    let (table, missing) = match &executor {
                        ExecutorRef::Worker(id) => (
                            "transcode_workers",
                            scryer_application::transcoding::workers::not_found(id),
                        ),
                        ExecutorRef::SshHost(id) => ("transcode_ssh_hosts", not_found(id)),
                        // The local ffmpeg reads sources where Scryer does.
                        ExecutorRef::LocalFfmpeg => {
                            return Err(
                                scryer_application::transcoding::local_ffmpeg::no_storage_mappings(
                                ),
                            );
                        }
                    };
                    let exists = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        &format!("SELECT id FROM {table} WHERE id = {{}}"),
                        &[SqlArg::Text(executor.id().to_string())],
                    )
                    .await?;
                    if exists.is_none() {
                        return Err(missing);
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM transcode_storage_mappings
                         WHERE executor_kind = {} AND executor_id = {}",
                        &[
                            SqlArg::Text(executor.kind_str().to_string()),
                            SqlArg::Text(executor.id().to_string()),
                        ],
                    )
                    .await?;
                    if mappings.is_empty() {
                        return Ok(());
                    }
                    // At most 64 mappings of five binds each: one statement,
                    // well inside either engine's bind limit.
                    let values = vec!["({}, {}, {}, {}, {})"; mappings.len()].join(", ");
                    let mut args = Vec::with_capacity(mappings.len() * 5);
                    for (position, mapping) in mappings.into_iter().enumerate() {
                        args.push(SqlArg::Text(executor.kind_str().to_string()));
                        args.push(SqlArg::Text(executor.id().to_string()));
                        args.push(SqlArg::I64(position as i64));
                        args.push(SqlArg::Text(mapping.scryer_prefix));
                        args.push(SqlArg::Text(mapping.host_prefix));
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!(
                            "INSERT INTO transcode_storage_mappings
                             (executor_kind, executor_id, position, scryer_prefix, host_prefix)
                             VALUES {values}"
                        ),
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn record_ssh_host_probe(&self, id: &str, probe: &SshFfmpegProbe) -> AppResult<()> {
        let id = id.to_string();
        let facts_json = probe.facts_json()?;
        let capabilities_json = probe.capabilities_json()?;
        let probe = probe.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_transcode_ssh_host_probe",
            move |tx| {
                let id = id.clone();
                let facts_json = facts_json.clone();
                let capabilities_json = capabilities_json.clone();
                let probe = probe.clone();
                Box::pin(async move {
                    // The host's row is read inside the transaction, so a removal
                    // racing this write cannot leave a probe behind.
                    let exists = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT id FROM transcode_ssh_hosts WHERE id = {}",
                        &[SqlArg::Text(id.clone())],
                    )
                    .await?;
                    if exists.is_none() {
                        return Err(not_found(&id));
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO transcode_ssh_host_probes
                         (ssh_host_id, probed_at, reason, message, probe_json,
                          capabilities_json)
                     VALUES ({}, {}, {}, {}, {}, {})
                     ON CONFLICT (ssh_host_id) DO UPDATE SET
                         probed_at = excluded.probed_at,
                         reason = excluded.reason,
                         message = excluded.message,
                         probe_json = excluded.probe_json,
                         capabilities_json = excluded.capabilities_json",
                        &[
                            SqlArg::Text(id),
                            SqlArg::Timestamp(probe.probed_at),
                            SqlArg::OptText(probe.reason),
                            SqlArg::OptText(probe.message),
                            SqlArg::Text(facts_json),
                            SqlArg::OptText(capabilities_json),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn ssh_host_probes(&self, ids: &[String]) -> AppResult<HashMap<String, SshFfmpegProbe>> {
        let mut found = HashMap::new();
        for chunk in ids.chunks(PROBE_READ_CHUNK) {
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT ssh_host_id, probed_at, reason, message, probe_json
                     FROM transcode_ssh_host_probes WHERE ssh_host_id IN ({placeholders})"
                ),
                &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
            )
            .await?;
            for row in &rows {
                found.insert(
                    row.text("ssh_host_id")?,
                    SshFfmpegProbe::from_stored(
                        row.timestamp("probed_at")?,
                        row.opt_text("reason")?,
                        row.opt_text("message")?,
                        &row.text("probe_json")?,
                    ),
                );
            }
        }
        Ok(found)
    }

    async fn ssh_host_probe_capabilities(
        &self,
        ids: &[String],
    ) -> AppResult<HashMap<String, WorkerCapabilities>> {
        let mut found = HashMap::new();
        for chunk in ids.chunks(PROBE_READ_CHUNK) {
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT ssh_host_id, capabilities_json
                     FROM transcode_ssh_host_probes
                     WHERE ssh_host_id IN ({placeholders}) AND capabilities_json IS NOT NULL"
                ),
                &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
            )
            .await?;
            for row in &rows {
                if let Some(capabilities) =
                    SshFfmpegProbe::capabilities_from_stored(&row.text("capabilities_json")?)
                {
                    found.insert(row.text("ssh_host_id")?, capabilities);
                }
            }
        }
        Ok(found)
    }
}

/// Names are unique ignoring case. The unique index is the backstop; this
/// check turns a collision into a refusal a client can act on.
async fn ensure_unique_name(exec: SqlExec<'_, '_>, name: &str, id: &str) -> AppResult<()> {
    let conflict = SqlRuntime::fetch_optional(
        exec,
        "SELECT id FROM transcode_ssh_hosts WHERE LOWER(name) = LOWER({}) AND id <> {}",
        &[SqlArg::Text(name.to_string()), SqlArg::Text(id.to_string())],
    )
    .await?;
    if conflict.is_some() {
        return Err(name_taken(name));
    }
    Ok(())
}

fn row_to_ssh_host(row: &SqlRow) -> AppResult<TranscodeSshHost> {
    Ok(TranscodeSshHost {
        id: row.text("id")?,
        name: row.text("name")?,
        proxy_config_id: row.text("proxy_config_id")?,
        ffmpeg_path: row.text("ffmpeg_path")?,
        worker_path: row.text("worker_path")?,
        scratch_dir: row.text("scratch_dir")?,
        is_enabled: row.bool("is_enabled")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
        cpu_threads: ExecutorThreads::from_stored(row.opt_i64("cpu_threads")?),
    })
}

#[cfg(test)]
mod tests;
