use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, RULE_SET_HISTORY_SOURCES_KEPT, RuleSetHistoryAction, RuleSetHistoryChange,
    RuleSetRepository,
};
use scryer_domain::{
    Id, RuleDisabledReason, RuleEvaluationPhase, RulePackInstallation, RulePackMember, RuleSet,
    StoredFacets, UnreadableRuleParts,
};
use scryer_infrastructure_sql::compressed_blob::{RULE_SOURCE_MAX_BYTES, compress_text};
use std::sync::Arc;

use crate::queries::sql_runtime::{
    SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore, repo_err,
};
use crate::storage::sql::json::{canonical_json_text, json_text_or, opt_json_text};

#[derive(Clone)]
pub struct RuleSetStore {
    datastore: StoreDatastore,
}

impl RuleSetStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }
}

#[async_trait]
impl RuleSetRepository for RuleSetStore {
    async fn list_rule_sets(&self) -> AppResult<Vec<RuleSet>> {
        let sql =
            format!("SELECT {RULE_SET_COLUMNS} FROM rule_sets ORDER BY priority DESC, name ASC");
        fetch_rule_sets(self.datastore.read_exec(), &sql, &[]).await
    }

    async fn list_enabled_rule_sets(&self) -> AppResult<Vec<RuleSet>> {
        let sql = format!(
            "SELECT {RULE_SET_COLUMNS} FROM rule_sets WHERE enabled = {{}} ORDER BY priority DESC, name ASC"
        );
        let mut rule_sets =
            fetch_rule_sets(self.datastore.read_exec(), &sql, &[SqlArg::Bool(true)]).await?;
        // Reading a row can turn its rule off.
        rule_sets.retain(|rule_set| rule_set.enabled);
        Ok(rule_sets)
    }

    async fn get_rule_set(&self, id: &str) -> AppResult<Option<RuleSet>> {
        let sql = format!("SELECT {RULE_SET_COLUMNS} FROM rule_sets WHERE id = {{}}");
        fetch_optional_rule_set(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(id.to_string())],
        )
        .await
    }

    async fn create_rule_set(&self, rule_set: &RuleSet) -> AppResult<()> {
        let args = rule_set_args(rule_set)?;
        execute_write(
            &self.datastore,
            "create_rule_set",
            "INSERT INTO rule_sets
                (id, name, description, rego_source, enabled, priority,
                 applied_facets, created_at, updated_at, is_managed, managed_key,
                 managed_tag_filter, evaluation_phase, exclusive_group, disabled_reason, disabled_reason_code,
                 facet_scope)
             VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})",
            args,
        )
        .await
    }

    async fn update_rule_set(&self, rule_set: &RuleSet) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "update_rule_set",
            UPDATE_RULE_SET_SQL,
            update_rule_set_args(rule_set)?,
        )
        .await
    }

    async fn get_rule_set_builder_model(&self, id: &str) -> AppResult<Option<String>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT builder_model_json FROM rule_sets WHERE id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        match row {
            Some(row) => row.opt_text("builder_model_json"),
            None => Ok(None),
        }
    }

    async fn create_rule_set_with_builder_model(
        &self,
        rule_set: &RuleSet,
        builder_model: Option<&str>,
    ) -> AppResult<()> {
        let args = rule_set_args(rule_set)?;
        let builder_args = builder_model_args(&rule_set.id, builder_model);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "create_rule_set_with_builder_model",
            move |tx| {
                let args = args.clone();
                let builder_args = builder_args.clone();
                Box::pin(async move {
                    SqlRuntime::execute(SqlExec::Tx(tx), INSERT_RULE_SET_SQL, &args).await?;
                    SqlRuntime::execute(SqlExec::Tx(tx), SET_BUILDER_MODEL_SQL, &builder_args)
                        .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn update_rule_set_with_builder_model(
        &self,
        rule_set: &RuleSet,
        builder_model: Option<&str>,
    ) -> AppResult<()> {
        let args = update_rule_set_args(rule_set)?;
        let builder_args = builder_model_args(&rule_set.id, builder_model);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "update_rule_set_with_builder_model",
            move |tx| {
                let args = args.clone();
                let builder_args = builder_args.clone();
                Box::pin(async move {
                    SqlRuntime::execute(SqlExec::Tx(tx), UPDATE_RULE_SET_SQL, &args).await?;
                    SqlRuntime::execute(SqlExec::Tx(tx), SET_BUILDER_MODEL_SQL, &builder_args)
                        .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn delete_rule_set(&self, id: &str) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "delete_rule_set",
            "DELETE FROM rule_sets WHERE id = {}",
            vec![SqlArg::Text(id.to_string())],
        )
        .await
    }

    async fn record_rule_set_history(
        &self,
        rule_set_id: &str,
        action: RuleSetHistoryAction,
        rego_source: Option<&str>,
        actor_id: Option<&str>,
    ) -> AppResult<()> {
        let history = history_rows(&[RuleSetHistoryChange {
            rule_set_id: rule_set_id.to_string(),
            action,
            rego_source: rego_source.map(str::to_string),
            actor_id: actor_id.map(str::to_string),
        }])
        .await?;
        SqlRuntime::run_in_transaction(&self.datastore, "record_rule_set_history", move |tx| {
            let history = history.clone();
            Box::pin(async move { insert_rule_set_history(tx, &history).await })
        })
        .await
    }

    async fn get_rule_set_by_managed_key(&self, key: &str) -> AppResult<Option<RuleSet>> {
        let sql =
            format!("SELECT {RULE_SET_COLUMNS} FROM rule_sets WHERE managed_key = {{}} LIMIT 1");
        fetch_optional_rule_set(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(key.to_string())],
        )
        .await
    }

    async fn delete_rule_set_by_managed_key(&self, key: &str) -> AppResult<()> {
        execute_write(
            &self.datastore,
            "delete_rule_set_by_managed_key",
            "DELETE FROM rule_sets WHERE managed_key = {}",
            vec![SqlArg::Text(key.to_string())],
        )
        .await
    }

    async fn list_rule_sets_by_managed_key_prefix(&self, prefix: &str) -> AppResult<Vec<RuleSet>> {
        let pattern = format!("{prefix}%");
        let sql = format!(
            "SELECT {RULE_SET_COLUMNS}
               FROM rule_sets
              WHERE managed_key LIKE {{}}
              ORDER BY managed_key"
        );
        fetch_rule_sets(self.datastore.read_exec(), &sql, &[SqlArg::Text(pattern)]).await
    }

    async fn list_rule_set_names(&self) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT name FROM rule_sets",
            &[],
        )
        .await?;
        rows.iter().map(|row| row.text("name")).collect()
    }

    async fn create_rule_sets(
        &self,
        rule_sets: &[RuleSet],
        history: &[RuleSetHistoryChange],
    ) -> AppResult<()> {
        let rows: Arc<[Vec<SqlArg>]> = rule_sets
            .iter()
            .map(rule_set_args)
            .collect::<AppResult<Vec<_>>>()?
            .into();
        let history = history_rows(history).await?;
        SqlRuntime::run_in_transaction(&self.datastore, "create_rule_sets", move |tx| {
            let rows = rows.clone();
            let history = history.clone();
            Box::pin(async move {
                for args in rows.iter() {
                    SqlRuntime::execute(SqlExec::Tx(tx), INSERT_RULE_SET_SQL, args).await?;
                }
                insert_rule_set_history(tx, &history).await?;
                Ok(())
            })
        })
        .await
    }

    async fn list_rule_pack_installations(&self) -> AppResult<Vec<RulePackInstallation>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT pack_id, name, version, digest, customizable, auto_update, revision, last_updated, last_error
               FROM rule_pack_installations ORDER BY name ASC, pack_id ASC",
            &[],
        )
        .await?;
        let mut installations = Vec::with_capacity(rows.len());
        for row in rows {
            installations.push(row_to_rule_pack_installation(&self.datastore, &row).await?);
        }
        Ok(installations)
    }

    async fn get_rule_pack_installation(
        &self,
        pack_id: &str,
    ) -> AppResult<Option<RulePackInstallation>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT pack_id, name, version, digest, customizable, auto_update, revision, last_updated, last_error
               FROM rule_pack_installations WHERE pack_id = {}",
            &[SqlArg::Text(pack_id.to_string())],
        )
        .await?;
        match row {
            Some(row) => row_to_rule_pack_installation(&self.datastore, &row)
                .await
                .map(Some),
            None => Ok(None),
        }
    }

    async fn find_rule_pack_installation_by_rule_set_id(
        &self,
        rule_set_id: &str,
    ) -> AppResult<Option<RulePackInstallation>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT i.pack_id, i.name, i.version, i.digest, i.customizable, i.auto_update, i.revision,
                    i.last_updated, i.last_error
               FROM rule_pack_installations i
               JOIN rule_pack_members m ON m.pack_id = i.pack_id
              WHERE m.rule_set_id = {}",
            &[SqlArg::Text(rule_set_id.to_string())],
        )
        .await?;
        match row {
            Some(row) => row_to_rule_pack_installation(&self.datastore, &row)
                .await
                .map(Some),
            None => Ok(None),
        }
    }

    async fn apply_rule_pack_installation(
        &self,
        installation: &RulePackInstallation,
        expected_revision: Option<i64>,
        changed_rule_sets: &[RuleSet],
        history: &[RuleSetHistoryChange],
    ) -> AppResult<bool> {
        let installation = installation.clone();
        let changed_rule_sets: Arc<[RuleSet]> = changed_rule_sets.into();
        let history = history_rows(history).await?;
        SqlRuntime::run_in_transaction(&self.datastore, "apply_rule_pack_installation", move |tx| {
            let installation = installation.clone();
            let changed_rule_sets = changed_rule_sets.clone();
            let history = history.clone();
            Box::pin(async move {
                let install_args = rule_pack_installation_args(&installation);
                let applied = match expected_revision {
                    Some(expected_revision) => SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE rule_pack_installations
                            SET name = {}, version = {}, digest = {}, customizable = {}, auto_update = {},
                                revision = {}, last_updated = {}, last_error = {}
                          WHERE pack_id = {} AND revision = {}",
                        &[
                            install_args[1].clone(), install_args[2].clone(), install_args[3].clone(),
                            install_args[4].clone(), install_args[5].clone(), install_args[6].clone(),
                            install_args[7].clone(), install_args[8].clone(), install_args[0].clone(), SqlArg::I64(expected_revision),
                        ],
                    ).await?,
                    None => SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO rule_pack_installations
                            (pack_id, name, version, digest, customizable, auto_update, revision, last_updated, last_error)
                         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}) ON CONFLICT(pack_id) DO NOTHING",
                        &install_args,
                    ).await?,
                };
                if applied != 1 {
                    return Ok(false);
                }
                if expected_revision.is_none() {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM rule_pack_dismissals WHERE pack_id = {}",
                        &[install_args[0].clone()],
                    )
                    .await?;
                }

                // Members reference rule rows. Write rule rows first so a
                // first install never violates that foreign key.
                for rule_set in changed_rule_sets.iter() {
                    SqlRuntime::execute(SqlExec::Tx(tx), UPSERT_RULE_SET_SQL, &rule_set_args(rule_set)?).await?;
                }
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE rule_pack_members SET removed = {} WHERE pack_id = {}",
                    &[SqlArg::Bool(true), SqlArg::Text(installation.pack_id.clone())],
                ).await?;
                for member in &installation.members {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO rule_pack_members (pack_id, template_id, rule_set_id, removed)
                         VALUES ({}, {}, {}, {})
                         ON CONFLICT(pack_id, template_id) DO UPDATE
                            SET rule_set_id = excluded.rule_set_id, removed = excluded.removed",
                        &rule_pack_member_args(&installation.pack_id, member),
                    ).await?;
                }
                insert_rule_set_history(tx, &history).await?;
                Ok(true)
            })
        }).await
    }

    async fn uninstall_rule_pack(
        &self,
        pack_id: &str,
        expected_revision: i64,
        history: &[RuleSetHistoryChange],
    ) -> AppResult<bool> {
        let pack_id = pack_id.to_string();
        let history = history_rows(history).await?;
        SqlRuntime::run_in_transaction(&self.datastore, "uninstall_rule_pack", move |tx| {
            let pack_id = pack_id.clone();
            let history = history.clone();
            Box::pin(async move {
                let claimed = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE rule_pack_installations SET revision = revision
                      WHERE pack_id = {} AND revision = {}",
                    &[
                        SqlArg::Text(pack_id.clone()),
                        SqlArg::I64(expected_revision),
                    ],
                )
                .await?;
                if claimed != 1 {
                    return Ok(false);
                }
                insert_rule_set_history(tx, &history).await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM rule_sets WHERE id IN
                        (SELECT rule_set_id FROM rule_pack_members WHERE pack_id = {})",
                    &[SqlArg::Text(pack_id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM rule_pack_installations WHERE pack_id = {}",
                    &[SqlArg::Text(pack_id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "INSERT INTO rule_pack_dismissals (pack_id) VALUES ({})
                     ON CONFLICT(pack_id) DO NOTHING",
                    &[SqlArg::Text(pack_id)],
                )
                .await?;
                Ok(true)
            })
        })
        .await
    }

    async fn is_rule_pack_dismissed(&self, pack_id: &str) -> AppResult<bool> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT 1 FROM rule_pack_dismissals WHERE pack_id = {}",
            &[SqlArg::Text(pack_id.to_string())],
        )
        .await?;
        Ok(row.is_some())
    }

    async fn copy_rule_pack_rule_set_to_custom(
        &self,
        pack_id: &str,
        source_rule_set_id: &str,
        custom_rule_set: &RuleSet,
        expected_revision: i64,
        history: &[RuleSetHistoryChange],
    ) -> AppResult<bool> {
        if custom_rule_set.is_managed {
            return Err(AppError::validation_refused(
                crate::error_reasons::CONFIGURATION_RULE_COPY_SOURCE_NOT_USER_RULE,
                "copied rule sets must be ordinary user rules".to_string(),
            ));
        }
        let pack_id = pack_id.to_string();
        let source_rule_set_id = source_rule_set_id.to_string();
        let custom_rule_set = custom_rule_set.clone();
        let history = history_rows(history).await?;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "copy_rule_pack_rule_set_to_custom",
            move |tx| {
                let pack_id = pack_id.clone();
                let source_rule_set_id = source_rule_set_id.clone();
                let custom_rule_set = custom_rule_set.clone();
                let history = history.clone();
                Box::pin(async move {
                    let updated = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE rule_pack_installations
                        SET revision = revision + 1, last_updated = {}
                      WHERE pack_id = {} AND revision = {}",
                        &[
                            SqlArg::Timestamp(Utc::now()),
                            SqlArg::Text(pack_id.clone()),
                            SqlArg::I64(expected_revision),
                        ],
                    )
                    .await?;
                    if updated != 1 {
                        return Ok(false);
                    }
                    let disabled = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE rule_sets SET enabled = {}, updated_at = {}
                      WHERE id = {} AND EXISTS (
                          SELECT 1 FROM rule_pack_members
                           WHERE pack_id = {} AND rule_set_id = {}
                      )",
                        &[
                            SqlArg::Bool(false),
                            SqlArg::Timestamp(Utc::now()),
                            SqlArg::Text(source_rule_set_id.clone()),
                            SqlArg::Text(pack_id),
                            SqlArg::Text(source_rule_set_id),
                        ],
                    )
                    .await?;
                    if disabled != 1 {
                        return Err(AppError::validation_refused(
                            crate::error_reasons::CONFIGURATION_RULE_PACK_OWNERSHIP_MISMATCH,
                            "rule set is not owned by the requested pack".to_string(),
                        ));
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        INSERT_RULE_SET_SQL,
                        &rule_set_args(&custom_rule_set)?,
                    )
                    .await?;
                    insert_rule_set_history(tx, &history).await?;
                    Ok(true)
                })
            },
        )
        .await
    }
}

const RULE_SET_COLUMNS: &str = "id, name, description, rego_source, enabled, priority,
    applied_facets, created_at, updated_at, is_managed, managed_key, managed_tag_filter,
    evaluation_phase, exclusive_group, disabled_reason, disabled_reason_code, facet_scope";

const UPSERT_RULE_SET_SQL: &str = "INSERT INTO rule_sets
    (id, name, description, rego_source, enabled, priority, applied_facets, created_at,
     updated_at, is_managed, managed_key, managed_tag_filter, evaluation_phase,
     exclusive_group, disabled_reason, disabled_reason_code, facet_scope)
 VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
 ON CONFLICT(id) DO UPDATE SET
    name = excluded.name, description = excluded.description, rego_source = excluded.rego_source,
    enabled = excluded.enabled, priority = excluded.priority, applied_facets = excluded.applied_facets,
    updated_at = excluded.updated_at, is_managed = excluded.is_managed,
    managed_key = excluded.managed_key, managed_tag_filter = excluded.managed_tag_filter,
    evaluation_phase = excluded.evaluation_phase, exclusive_group = excluded.exclusive_group,
    disabled_reason = excluded.disabled_reason, disabled_reason_code = excluded.disabled_reason_code,
    facet_scope = excluded.facet_scope";

const INSERT_RULE_SET_SQL: &str = "INSERT INTO rule_sets
    (id, name, description, rego_source, enabled, priority, applied_facets, created_at,
     updated_at, is_managed, managed_key, managed_tag_filter, evaluation_phase,
     exclusive_group, disabled_reason, disabled_reason_code, facet_scope)
 VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})";

const UPDATE_RULE_SET_SQL: &str = "UPDATE rule_sets
    SET name = {}, description = {}, rego_source = {}, enabled = {},
        priority = {}, applied_facets = {}, updated_at = {},
        is_managed = {}, managed_key = {}, managed_tag_filter = {},
        evaluation_phase = {}, exclusive_group = {}, disabled_reason = {}, disabled_reason_code = {},
        facet_scope = {}
  WHERE id = {}";

/// The builder document is written on its own statement so every other
/// write of a rule row, pack installs included, leaves it untouched.
const SET_BUILDER_MODEL_SQL: &str = "UPDATE rule_sets SET builder_model_json = {} WHERE id = {}";

fn update_rule_set_args(rule_set: &RuleSet) -> AppResult<Vec<SqlArg>> {
    let args = rule_set_args(rule_set)?;
    Ok(vec![
        args[1].clone(),
        args[2].clone(),
        args[3].clone(),
        args[4].clone(),
        args[5].clone(),
        args[6].clone(),
        args[8].clone(),
        args[9].clone(),
        args[10].clone(),
        args[11].clone(),
        args[12].clone(),
        args[13].clone(),
        args[14].clone(),
        args[15].clone(),
        args[16].clone(),
        args[0].clone(),
    ])
}

fn builder_model_args(rule_set_id: &str, builder_model: Option<&str>) -> Vec<SqlArg> {
    vec![
        SqlArg::OptText(builder_model.map(str::to_string)),
        SqlArg::Text(rule_set_id.to_string()),
    ]
}

async fn fetch_rule_sets(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<RuleSet>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .iter()
        .map(row_to_rule_set)
        .collect()
}

async fn fetch_optional_rule_set(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Option<RuleSet>> {
    SqlRuntime::fetch_optional(exec, sql, args)
        .await?
        .as_ref()
        .map(row_to_rule_set)
        .transpose()
}

async fn execute_write(
    datastore: &StoreDatastore,
    op_name: &'static str,
    sql: &'static str,
    args: Vec<SqlArg>,
) -> AppResult<()> {
    SqlRuntime::run_in_transaction(datastore, op_name, move |tx| {
        let args = args.clone();
        Box::pin(async move {
            SqlRuntime::execute(SqlExec::Tx(tx), sql, &args).await?;
            Ok(())
        })
    })
    .await
}

/// The row to store. What reading the row could not use goes back as it was,
/// the status included, so a build that can use it finds it unchanged.
fn rule_set_args(rule_set: &RuleSet) -> AppResult<Vec<SqlArg>> {
    let status = rule_set.stored_status();
    Ok(vec![
        SqlArg::Text(rule_set.id.clone()),
        SqlArg::Text(rule_set.name.clone()),
        SqlArg::Text(rule_set.description.clone()),
        SqlArg::Text(rule_set.rego_source.clone()),
        SqlArg::Bool(status.enabled),
        SqlArg::I32(rule_set.priority),
        SqlArg::Text(rule_set.applied_facets.to_json().map_err(repo_err)?),
        SqlArg::Timestamp(rule_set.created_at),
        SqlArg::Timestamp(rule_set.updated_at),
        SqlArg::Bool(rule_set.is_managed),
        SqlArg::OptText(rule_set.managed_key.clone()),
        managed_tag_filter_arg(rule_set)?,
        SqlArg::Text(
            rule_set
                .unreadable
                .evaluation_phase
                .clone()
                .unwrap_or_else(|| rule_set.evaluation_phase.as_storage_str().to_string()),
        ),
        SqlArg::OptText(rule_set.exclusive_group.clone()),
        SqlArg::OptText(status.disabled_reason),
        SqlArg::OptText(
            status
                .disabled_reason_code
                .as_ref()
                .map(|reason| reason.code().to_string()),
        ),
        facet_scope_arg(&rule_set.facet_scope)?,
    ])
}

/// Stored as a JSON text array, or SQL NULL when the pack is unfiltered. A
/// filter that could not be read is written back as it was.
fn managed_tag_filter_arg(rule_set: &RuleSet) -> AppResult<SqlArg> {
    if let Some(stored) = &rule_set.unreadable.managed_tag_filter {
        return Ok(SqlArg::OptText(Some(stored.clone())));
    }
    match &rule_set.managed_tag_filter {
        Some(tags) => canonical_json_text(&tags).map(|json| SqlArg::OptText(Some(json))),
        None => Ok(SqlArg::OptText(None)),
    }
}

/// Stored as a JSON array of facet codes, or SQL NULL when the rule is not
/// narrowed. The list holds at most one entry per facet, is always read with
/// its rule and is never filtered on.
fn facet_scope_arg(facets: &StoredFacets) -> AppResult<SqlArg> {
    if facets.is_empty() {
        return Ok(SqlArg::OptText(None));
    }
    facets
        .to_json()
        .map(|json| SqlArg::OptText(Some(json)))
        .map_err(repo_err)
}

/// A rule whose facets, tag filter or evaluation phase cannot be read comes
/// back off, with a typed reason, and the other rules load as usual. The row
/// itself is left alone: reading writes nothing.
fn row_to_rule_set(row: &SqlRow) -> AppResult<RuleSet> {
    let mut unreadable = UnreadableRuleParts::default();
    let managed_tag_filter = match opt_json_text(row, "managed_tag_filter")? {
        Some(raw) => match scryer_codec::json::from_str::<Vec<String>>(&raw) {
            Ok(tags) => Some(tags).filter(|tags| !tags.is_empty()),
            // Reading no filter here would apply the rule to titles the
            // operator left out.
            Err(_) => {
                unreadable.managed_tag_filter = Some(raw);
                None
            }
        },
        None => None,
    };
    let phase = row.text("evaluation_phase")?;
    let evaluation_phase = RuleEvaluationPhase::from_storage_str(&phase).unwrap_or_else(|| {
        unreadable.evaluation_phase = Some(phase);
        RuleEvaluationPhase::default()
    });
    let mut rule_set = RuleSet {
        id: row.text("id")?,
        name: row.text("name")?,
        description: row.text("description")?,
        rego_source: row.text("rego_source")?,
        enabled: row.bool("enabled")?,
        priority: row.i32("priority")?,
        evaluation_phase,
        exclusive_group: row.opt_text("exclusive_group")?,
        disabled_reason: row.opt_text("disabled_reason")?,
        disabled_reason_code: row
            .opt_text("disabled_reason_code")?
            .map(RuleDisabledReason::from_stored),
        applied_facets: StoredFacets::from_json(&json_text_or(row, "applied_facets", "[]")?),
        facet_scope: opt_json_text(row, "facet_scope")?
            .map_or_default(|raw| StoredFacets::from_json(&raw)),
        created_at: row.timestamp_or_now("created_at")?,
        updated_at: row.timestamp_or_now("updated_at")?,
        is_managed: row.bool("is_managed")?,
        managed_key: row.opt_text("managed_key")?,
        managed_tag_filter,
        unreadable,
    };
    rule_set.settle();
    Ok(rule_set)
}

fn rule_pack_installation_args(installation: &RulePackInstallation) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(installation.pack_id.clone()),
        SqlArg::Text(installation.name.clone()),
        SqlArg::Text(installation.version.clone()),
        SqlArg::Text(installation.digest.clone()),
        SqlArg::Bool(installation.customizable),
        SqlArg::Bool(installation.auto_update),
        SqlArg::I64(installation.revision),
        SqlArg::Timestamp(installation.last_updated),
        SqlArg::OptText(installation.last_error.clone()),
    ]
}

fn rule_pack_member_args(pack_id: &str, member: &RulePackMember) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(pack_id.to_string()),
        SqlArg::Text(member.template_id.clone()),
        SqlArg::Text(member.rule_set_id.clone()),
        SqlArg::Bool(member.removed),
    ]
}

async fn row_to_rule_pack_installation(
    datastore: &StoreDatastore,
    row: &SqlRow,
) -> AppResult<RulePackInstallation> {
    let pack_id = row.text("pack_id")?;
    let member_rows = SqlRuntime::fetch_all(
        datastore.read_exec(),
        "SELECT template_id, rule_set_id, removed FROM rule_pack_members
          WHERE pack_id = {} ORDER BY template_id ASC",
        &[SqlArg::Text(pack_id.clone())],
    )
    .await?;
    let members = member_rows
        .iter()
        .map(|member| {
            Ok(RulePackMember {
                template_id: member.text("template_id")?,
                rule_set_id: member.text("rule_set_id")?,
                removed: member.bool("removed")?,
            })
        })
        .collect::<AppResult<Vec<_>>>()?;
    Ok(RulePackInstallation {
        pack_id,
        name: row.text("name")?,
        version: row.text("version")?,
        digest: row.text("digest")?,
        customizable: row.bool("customizable")?,
        auto_update: row.bool("auto_update")?,
        revision: row.i64("revision")?,
        last_updated: row.timestamp_or_now("last_updated")?,
        last_error: row.opt_text("last_error")?,
        members,
    })
}

/// One history row ready to write, its source already compressed.
struct HistoryRow {
    rule_set_id: String,
    action: RuleSetHistoryAction,
    actor_id: Option<String>,
    source: Option<HistorySource>,
}

struct HistorySource {
    /// The source as the migration to `rule_set_history_sources` copied it.
    plain: Vec<u8>,
    compressed: Vec<u8>,
}

/// Compresses the sources of `history` off the async runtime, before any
/// transaction opens.
async fn history_rows(history: &[RuleSetHistoryChange]) -> AppResult<Arc<[HistoryRow]>> {
    let history = history.to_vec();
    tokio::task::spawn_blocking(move || {
        history
            .into_iter()
            .map(|change| {
                let source = change
                    .rego_source
                    .map(|source| {
                        Ok::<_, AppError>(HistorySource {
                            compressed: compress_text(&source, RULE_SOURCE_MAX_BYTES)?,
                            plain: source.into_bytes(),
                        })
                    })
                    .transpose()?;
                Ok(HistoryRow {
                    rule_set_id: change.rule_set_id,
                    action: change.action,
                    actor_id: change.actor_id,
                    source,
                })
            })
            .collect()
    })
    .await
    .map_err(|error| AppError::Repository(format!("rule history compression failed: {error}")))?
}

/// Holds when the newest source kept for a rule set is not the one given, in
/// either stored form. Takes the compressed bytes, the plain bytes and the
/// rule set id.
const NEWEST_SOURCE_DIFFERS: &str = "NOT EXISTS (
    SELECT 1 FROM rule_set_history_sources newest
     WHERE newest.source IN ({}, {})
       AND newest.history_id = (
            SELECT history.id
              FROM rule_set_history history
              JOIN rule_set_history_sources kept ON kept.history_id = history.id
             WHERE history.rule_set_id = {}
             ORDER BY history.created_at DESC, history.id DESC
             LIMIT 1))";

/// Records `history` in order. A source is stored only when it differs from
/// the rule set's newest one, and an action that records a new source writes
/// nothing without it. The rule set keeps its newest
/// [`RULE_SET_HISTORY_SOURCES_KEPT`] sources.
async fn insert_rule_set_history(tx: &mut SqlTx<'_>, history: &[HistoryRow]) -> AppResult<()> {
    for row in history {
        let id = Id::new().0;
        let rule_set_id = SqlArg::Text(row.rule_set_id.clone());
        let row_args = [
            SqlArg::Text(id.clone()),
            rule_set_id.clone(),
            SqlArg::Text(row.action.as_str().to_string()),
            SqlArg::OptText(row.actor_id.clone()),
            SqlArg::Timestamp(Utc::now()),
        ];
        let Some(source) = &row.source else {
            insert_history_row(tx, &row_args).await?;
            continue;
        };
        if !row.action.records_new_source() {
            insert_history_row(tx, &row_args).await?;
        }
        let differs_args = [
            SqlArg::OptBytes(Some(source.compressed.clone())),
            SqlArg::OptBytes(Some(source.plain.clone())),
            rule_set_id.clone(),
        ];
        if row.action.records_new_source() {
            let written = SqlRuntime::execute(
                SqlExec::Tx(tx),
                &format!(
                    "INSERT INTO rule_set_history (id, rule_set_id, action, actor_id, created_at)
                     SELECT {{}}, {{}}, {{}}, {{}}, {{}} WHERE {NEWEST_SOURCE_DIFFERS}"
                ),
                &[row_args.as_slice(), differs_args.as_slice()].concat(),
            )
            .await?;
            if written == 0 {
                continue;
            }
        }
        let stored = SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "INSERT INTO rule_set_history_sources (history_id, source)
                 SELECT {{}}, {{}} WHERE {NEWEST_SOURCE_DIFFERS}"
            ),
            &[
                [SqlArg::Text(id), differs_args[0].clone()].as_slice(),
                differs_args.as_slice(),
            ]
            .concat(),
        )
        .await?;
        if stored > 0 {
            prune_rule_set_history_sources(tx, rule_set_id).await?;
        }
    }
    Ok(())
}

async fn insert_history_row(tx: &mut SqlTx<'_>, args: &[SqlArg]) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO rule_set_history (id, rule_set_id, action, actor_id, created_at)
         VALUES ({}, {}, {}, {}, {})",
        args,
    )
    .await
    .map(|_| ())
}

/// Drops the sources of one rule set beyond its newest
/// [`RULE_SET_HISTORY_SOURCES_KEPT`]. The history rows stay.
async fn prune_rule_set_history_sources(tx: &mut SqlTx<'_>, rule_set_id: SqlArg) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM rule_set_history_sources
          WHERE history_id IN (SELECT id FROM rule_set_history WHERE rule_set_id = {})
            AND history_id NOT IN (
                SELECT history.id
                  FROM rule_set_history history
                  JOIN rule_set_history_sources kept ON kept.history_id = history.id
                 WHERE history.rule_set_id = {}
                 ORDER BY history.created_at DESC, history.id DESC
                 LIMIT {})",
        &[
            rule_set_id.clone(),
            rule_set_id,
            SqlArg::I64(RULE_SET_HISTORY_SOURCES_KEPT as i64),
        ],
    )
    .await
    .map(|_| ())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use chrono::Utc;
    use scryer_domain::{MediaFacet, RuleFacetReach, StoredRuleStatus};
    use scryer_infrastructure_sql::compressed_blob::{decompress_text, is_compressed_text};
    use sqlx::sqlite::{SqlitePool, SqlitePoolOptions};

    use super::*;

    const RULE_SET_MIGRATIONS: &[&str] = &[
        include_str!("../../../scryer/src/db/migrations/0029_rule_sets.sql"),
        include_str!("../../../scryer/src/db/migrations/0060_managed_rule_sets.sql"),
        include_str!("../../../scryer/src/db/migrations/0149_rule_set_managed_tag_filter.sql"),
        include_str!("../../../scryer/src/db/migrations/0225_tracked_rule_packs.sql"),
        include_str!("../../../scryer/src/db/migrations/0239_rule_pack_customizable.sql"),
        include_str!("../../../scryer/src/db/migrations/0397_rule_set_history_sources.sql"),
        include_str!("../../../scryer/src/db/migrations/0400_rule_set_facet_scope.sql"),
    ];
    const METADATA_MIGRATION: &str =
        include_str!("../../../scryer/src/db/migrations/0228_rule_set_evaluation_metadata.sql");

    async fn apply_migration(pool: &SqlitePool, migration: &'static str) {
        for statement in migration
            .split(';')
            .map(str::trim)
            .filter(|sql| !sql.is_empty())
        {
            sqlx::query(statement)
                .execute(pool)
                .await
                .expect("rule-set migration should apply");
        }
    }

    async fn store(with_metadata: bool) -> (RuleSetStore, SqlitePool) {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        for migration in RULE_SET_MIGRATIONS {
            apply_migration(&pool, migration).await;
        }
        apply_migration(
            &pool,
            crate::release_migration::section("rule_pack_dismissals"),
        )
        .await;
        // This isolated fixture builds only rule tables. Include the rule-side
        // column from 0312 without requiring unrelated indexer tables.
        sqlx::query("ALTER TABLE rule_sets ADD COLUMN disabled_reason_code TEXT")
            .execute(&pool)
            .await
            .expect("reason-code fixture column should exist");
        if with_metadata {
            apply_migration(&pool, METADATA_MIGRATION).await;
        }
        (
            RuleSetStore::new(StoreDatastore::sqlite(
                pool.clone(),
                Arc::new(tokio::sync::Mutex::new(())),
            )),
            pool,
        )
    }

    fn rule_set(source: &str) -> RuleSet {
        let now = Utc::now();
        RuleSet {
            disabled_reason_code: Some(RuleDisabledReason::InputRetired),
            id: "rule-1".to_string(),
            name: "Managed rule".to_string(),
            description: "metadata fixture".to_string(),
            rego_source: source.to_string(),
            enabled: false,
            priority: 7,
            evaluation_phase: RuleEvaluationPhase::Baseline,
            exclusive_group: Some("locale".to_string()),
            disabled_reason: Some("retired input.release.guide_facts".to_string()),
            applied_facets: StoredFacets::from_iter([MediaFacet::Movie]),
            created_at: now,
            updated_at: now,
            is_managed: true,
            managed_key: Some("trash-guides:locale:fixture".to_string()),
            managed_tag_filter: Some(vec!["fr".to_string()]),
            facet_scope: StoredFacets::from_iter([MediaFacet::Movie]),
            unreadable: UnreadableRuleParts::default(),
        }
    }

    fn installation(revision: i64) -> RulePackInstallation {
        RulePackInstallation {
            pack_id: "pack-1".to_string(),
            name: "Fixture pack".to_string(),
            version: "1.0.0".to_string(),
            digest: "sha256:fixture".to_string(),
            customizable: false,
            auto_update: true,
            revision,
            last_updated: Utc::now(),
            last_error: None,
            members: vec![RulePackMember {
                template_id: "template-1".to_string(),
                rule_set_id: "rule-1".to_string(),
                removed: false,
            }],
        }
    }

    #[tokio::test]
    async fn sqlite_uninstall_dismisses_pack_until_installed_again() {
        let (store, _pool) = store(true).await;
        let rule = rule_set("package scryer.rules.user.rule_1\nscore_entry[\"v1\"] := 1");
        let install = |store: &RuleSetStore| {
            let rule = rule.clone();
            let store = store.clone();
            async move {
                store
                    .apply_rule_pack_installation(&installation(1), None, &[rule], &[])
                    .await
                    .expect("pack install should persist")
            }
        };
        assert!(install(&store).await);
        assert!(!store.is_rule_pack_dismissed("pack-1").await.unwrap());

        assert!(store.uninstall_rule_pack("pack-1", 1, &[]).await.unwrap());
        assert!(store.is_rule_pack_dismissed("pack-1").await.unwrap());
        assert!(!store.is_rule_pack_dismissed("pack-2").await.unwrap());
        assert!(store.get_rule_set("rule-1").await.unwrap().is_none());

        // A stale uninstall changes nothing.
        assert!(install(&store).await);
        assert!(!store.is_rule_pack_dismissed("pack-1").await.unwrap());
        assert!(!store.uninstall_rule_pack("pack-1", 9, &[]).await.unwrap());
        assert!(!store.is_rule_pack_dismissed("pack-1").await.unwrap());
        assert!(
            store
                .get_rule_pack_installation("pack-1")
                .await
                .unwrap()
                .is_some()
        );
    }

    #[tokio::test]
    async fn an_empty_scope_or_tag_filter_does_not_narrow() {
        let (store, pool) = store(true).await;
        let mut rule = rule_set("package scryer.rules.user.rule_1");
        rule.facet_scope = StoredFacets::default();
        rule.managed_tag_filter = None;
        store.create_rule_set(&rule).await.expect("rule is stored");
        for empty in [None, Some(""), Some("[]")] {
            sqlx::query("UPDATE rule_sets SET managed_tag_filter = ?1, facet_scope = ?1")
                .bind(empty)
                .execute(&pool)
                .await
                .expect("fixture columns are written");
            let read = store.get_rule_set(&rule.id).await.expect("rule reads");
            assert_eq!(read, Some(rule.clone()), "{empty:?}");
        }
    }

    /// One unreadable value in any column that says where a rule applies turns
    /// that rule off. The other rules load, and no save of the rule loses the
    /// value or the status stored beside it.
    #[tokio::test]
    async fn a_rule_with_an_unreadable_part_is_off_and_the_others_load() {
        for (column, stored, code) in [
            ("applied_facets", r#"["unknown"]"#, "RULE_FACETS_UNREADABLE"),
            ("applied_facets", r#"[7]"#, "RULE_FACETS_UNREADABLE"),
            ("applied_facets", r#"["movie""#, "RULE_FACETS_UNREADABLE"),
            ("applied_facets", r#"{"a":1}"#, "RULE_FACETS_UNREADABLE"),
            ("applied_facets", "null", "RULE_FACETS_UNREADABLE"),
            ("facet_scope", r#"["unknown"]"#, "RULE_FACETS_UNREADABLE"),
            ("facet_scope", "null", "RULE_FACETS_UNREADABLE"),
            (
                "managed_tag_filter",
                r#"{"tag":"fr"}"#,
                "RULE_TAG_FILTER_UNREADABLE",
            ),
            ("managed_tag_filter", "[1]", "RULE_TAG_FILTER_UNREADABLE"),
            (
                "managed_tag_filter",
                "[\"fr\"",
                "RULE_TAG_FILTER_UNREADABLE",
            ),
            ("managed_tag_filter", "null", "RULE_TAG_FILTER_UNREADABLE"),
            (
                "evaluation_phase",
                "future_phase",
                "RULE_EVALUATION_PHASE_UNREADABLE",
            ),
        ] {
            let case = format!("{column} = {stored}");
            let (store, pool) = store(true).await;
            let mut rule = rule_set("package scryer.rules.user.rule_1");
            rule.enabled = true;
            rule.disabled_reason = None;
            rule.disabled_reason_code = None;
            store.create_rule_set(&rule).await.expect("rule is stored");
            let mut other = rule.clone();
            other.id = "rule-2".into();
            other.managed_key = None;
            store.create_rule_set(&other).await.expect("rule is stored");
            sqlx::query(sqlx::AssertSqlSafe(format!(
                "UPDATE rule_sets SET {column} = ? WHERE id = 'rule-1'"
            )))
            .bind(stored)
            .execute(&pool)
            .await
            .expect("fixture value is written");

            let all = store.list_rule_sets().await.expect("the list loads");
            assert_eq!(all.len(), 2, "{case}");
            let enabled = store.list_enabled_rule_sets().await.expect("rules read");
            assert_eq!(enabled, [other], "{case}");

            let read = store.get_rule_set("rule-1").await.unwrap().unwrap();
            assert!(!read.enabled, "{case}");
            assert_eq!(read.facet_reach(), RuleFacetReach::Nowhere, "{case}");
            assert!(read.disabled_reason.is_some(), "{case}");
            let read_code = read.disabled_reason_code.as_ref().map(|it| it.code());
            assert_eq!(read_code, Some(code), "{case}");

            let mut renamed = read.clone();
            renamed.name = "Renamed".into();
            store.update_rule_set(&renamed).await.expect("rule updates");
            let row: (String, bool, Option<String>, Option<String>) =
                sqlx::query_as(sqlx::AssertSqlSafe(format!(
                    "SELECT {column}, enabled, disabled_reason, disabled_reason_code
                       FROM rule_sets WHERE id = 'rule-1'"
                )))
                .fetch_one(&pool)
                .await
                .expect("row reads");
            assert_eq!(row, (stored.to_string(), true, None, None), "{case}");
        }
    }

    #[tokio::test]
    async fn an_unreadable_rule_already_off_for_a_reason_keeps_showing_it() {
        let (store, pool) = store(true).await;
        let rule = rule_set("package scryer.rules.user.rule_1");
        store.create_rule_set(&rule).await.expect("rule is stored");
        sqlx::query("UPDATE rule_sets SET applied_facets = 'null'")
            .execute(&pool)
            .await
            .expect("fixture facets are written");
        let read = store.get_rule_set(&rule.id).await.unwrap().unwrap();
        assert_eq!(read.facet_reach(), RuleFacetReach::Nowhere);
        assert_eq!(
            read.stored_status(),
            StoredRuleStatus {
                enabled: false,
                disabled_reason: rule.disabled_reason,
                disabled_reason_code: rule.disabled_reason_code,
            }
        );
        assert_eq!(
            read.disabled_reason_code,
            Some(RuleDisabledReason::InputRetired)
        );
    }

    /// The rule as read once its stored facet list holds `stored`, with the
    /// ids of the rules offered for evaluation.
    async fn read_with_stored_facets(stored: &str) -> (RuleSet, Vec<String>) {
        let (store, pool) = store(true).await;
        let mut rule = rule_set("package scryer.rules.user.rule_1");
        rule.enabled = true;
        rule.disabled_reason = None;
        rule.disabled_reason_code = None;
        rule.facet_scope = StoredFacets::default();
        store.create_rule_set(&rule).await.expect("rule is stored");
        sqlx::query("UPDATE rule_sets SET applied_facets = ?")
            .bind(stored)
            .execute(&pool)
            .await
            .expect("fixture facets are written");
        let read = store
            .get_rule_set(&rule.id)
            .await
            .expect("rule reads")
            .expect("rule exists");
        let evaluated = store
            .list_enabled_rule_sets()
            .await
            .expect("enabled rules read")
            .into_iter()
            .map(|rule| rule.id)
            .collect();
        let (facets, enabled): (String, bool) =
            sqlx::query_as("SELECT applied_facets, enabled FROM rule_sets")
                .fetch_one(&pool)
                .await
                .expect("row reads");
        assert_eq!((facets.as_str(), enabled), (stored, true), "a read wrote");
        (read, evaluated)
    }

    #[tokio::test]
    async fn an_unknown_stored_facet_is_kept_and_does_not_stop_the_rule() {
        for stored in [
            r#"["unknown","movie"]"#,
            r#"["movie",7,null]"#,
            r#"["movie"]"#,
        ] {
            let (rule, evaluated) = read_with_stored_facets(stored).await;
            assert_eq!(
                rule.facet_reach(),
                RuleFacetReach::Only(vec![MediaFacet::Movie]),
                "{stored}"
            );
            assert_eq!(rule.applied_facets.to_json().unwrap(), stored);
            assert!(rule.enabled, "{stored}");
            assert_eq!(rule.disabled_reason_code, None, "{stored}");
            assert_eq!(evaluated, ["rule-1"], "{stored}");
        }
    }

    #[tokio::test]
    async fn an_empty_stored_facet_list_still_means_every_facet() {
        let (rule, evaluated) = read_with_stored_facets("[]").await;
        assert!(rule.enabled);
        assert_eq!(rule.facet_reach(), RuleFacetReach::Every);
        assert_eq!(evaluated, ["rule-1"]);
    }

    #[tokio::test]
    async fn a_stored_disabled_reason_code_is_kept_whether_known_or_not() {
        let (store, pool) = store(true).await;
        let rule = rule_set("package scryer.rules.user.rule_1");
        store.create_rule_set(&rule).await.expect("rule is stored");
        for (stored, expected) in [
            (None, None),
            (
                Some("RULE_INPUT_RETIRED"),
                Some(RuleDisabledReason::InputRetired),
            ),
            (
                Some("RULE_SOMETHING_NEW"),
                Some(RuleDisabledReason::Unrecognized(
                    "RULE_SOMETHING_NEW".into(),
                )),
            ),
        ] {
            sqlx::query("UPDATE rule_sets SET disabled_reason_code = ?")
                .bind(stored)
                .execute(&pool)
                .await
                .expect("fixture code is written");
            let read = store.get_rule_set(&rule.id).await.unwrap().unwrap();
            assert_eq!(read.disabled_reason_code, expected);
            assert_eq!(read.disabled_reason, rule.disabled_reason);

            store.update_rule_set(&read).await.expect("rule updates");
            let kept: Option<String> =
                sqlx::query_scalar("SELECT disabled_reason_code FROM rule_sets")
                    .fetch_one(&pool)
                    .await
                    .expect("row reads");
            assert_eq!(kept.as_deref(), stored);
        }
    }

    #[tokio::test]
    async fn sqlite_rule_set_metadata_round_trips_through_tracked_pack_apply() {
        let (store, pool) = store(true).await;
        let source_v1 = "package scryer.rules.user.rule_1\nscore_entry[\"v1\"] := 1";
        let initial = rule_set(source_v1);
        assert!(
            store
                .apply_rule_pack_installation(
                    &installation(1),
                    None,
                    std::slice::from_ref(&initial),
                    &[RuleSetHistoryChange {
                        rule_set_id: initial.id.clone(),
                        action: RuleSetHistoryAction::Created,
                        rego_source: Some(source_v1.to_string()),
                        actor_id: Some("system".to_string()),
                    }],
                )
                .await
                .expect("pack install should persist")
        );

        let persisted = store
            .get_rule_set(&initial.id)
            .await
            .expect("rule lookup should succeed")
            .expect("rule should exist");
        assert_eq!(persisted, initial);

        let source_v2 = "package scryer.rules.user.rule_1\nscore_entry[\"v2\"] := 2";
        let mut updated = initial.clone();
        updated.rego_source = source_v2.to_string();
        updated.disabled_reason = None;
        updated.disabled_reason_code = None;
        updated.updated_at = Utc::now();
        assert!(
            store
                .apply_rule_pack_installation(
                    &installation(2),
                    Some(1),
                    std::slice::from_ref(&updated),
                    &[RuleSetHistoryChange {
                        rule_set_id: updated.id.clone(),
                        action: RuleSetHistoryAction::Updated,
                        rego_source: Some(source_v2.to_string()),
                        actor_id: Some("system".to_string()),
                    }],
                )
                .await
                .expect("pack update should persist")
        );

        assert_eq!(
            store
                .get_rule_set(&updated.id)
                .await
                .expect("rule lookup should succeed"),
            Some(updated),
        );
        assert_eq!(
            history(&pool, "rule-1").await,
            vec![
                (RuleSetHistoryAction::Created, Some(source_v1.to_string())),
                (RuleSetHistoryAction::Updated, Some(source_v2.to_string())),
            ]
        );
    }

    /// A rule set's history, oldest first, with each row's stored source.
    async fn history(
        pool: &SqlitePool,
        rule_set_id: &str,
    ) -> Vec<(RuleSetHistoryAction, Option<String>)> {
        sqlx::query_as::<_, (String, Option<Vec<u8>>)>(
            "SELECT h.action, s.source
               FROM rule_set_history h
               LEFT JOIN rule_set_history_sources s ON s.history_id = h.id
              WHERE h.rule_set_id = ? ORDER BY h.created_at, h.id",
        )
        .bind(rule_set_id)
        .fetch_all(pool)
        .await
        .expect("history should load")
        .into_iter()
        .map(|(action, source)| {
            (
                RuleSetHistoryAction::parse(&action).expect("a known action"),
                source.map(|source| {
                    decompress_text(&source, RULE_SOURCE_MAX_BYTES).expect("source decodes")
                }),
            )
        })
        .collect()
    }

    /// Seeds one history row at a fixed time before any row a test writes.
    async fn seed_history(pool: &SqlitePool, id: &str, rule_set_id: &str, day: u32, plain: &str) {
        sqlx::query(
            "INSERT INTO rule_set_history (id, rule_set_id, action, created_at)
             VALUES (?, ?, 'rule_pack_updated', ?)",
        )
        .bind(id)
        .bind(rule_set_id)
        .bind(format!("2026-01-{day:02}T00:00:00+00:00"))
        .execute(pool)
        .await
        .expect("history row should seed");
        sqlx::query("INSERT INTO rule_set_history_sources (history_id, source) VALUES (?, ?)")
            .bind(id)
            .bind(plain.as_bytes())
            .execute(pool)
            .await
            .expect("history source should seed");
    }

    #[test]
    fn every_history_action_has_its_own_code() {
        for action in RuleSetHistoryAction::ALL {
            assert_eq!(RuleSetHistoryAction::parse(action.as_str()), Some(action));
        }
        assert_eq!(RuleSetHistoryAction::parse("not_an_action"), None);
    }

    #[tokio::test]
    async fn sqlite_history_keeps_the_newest_three_sources_of_each_rule_set() {
        let (store, pool) = store(true).await;
        for (day, source) in [(1, "one"), (2, "two"), (3, "three")] {
            seed_history(&pool, &format!("a-{day}"), "rule-a", day, source).await;
            seed_history(&pool, &format!("b-{day}"), "rule-b", day, source).await;
        }

        store
            .record_rule_set_history(
                "rule-a",
                RuleSetHistoryAction::RulePackUpdated,
                Some("four"),
                None,
            )
            .await
            .expect("history should record");

        let updated = RuleSetHistoryAction::RulePackUpdated;
        assert_eq!(
            history(&pool, "rule-a").await,
            vec![
                (updated, None),
                (updated, Some("two".to_string())),
                (updated, Some("three".to_string())),
                (updated, Some("four".to_string())),
            ],
            "the oldest row stays without its source"
        );
        assert_eq!(
            history(&pool, "rule-b").await,
            vec![
                (updated, Some("one".to_string())),
                (updated, Some("two".to_string())),
                (updated, Some("three".to_string())),
            ],
            "another rule set is untouched"
        );
        let newest: Vec<u8> = sqlx::query_scalar(
            "SELECT s.source FROM rule_set_history_sources s
               JOIN rule_set_history h ON h.id = s.history_id
              WHERE h.rule_set_id = 'rule-a' ORDER BY h.created_at DESC LIMIT 1",
        )
        .fetch_one(&pool)
        .await
        .expect("newest source");
        assert!(is_compressed_text(&newest));
    }

    #[tokio::test]
    async fn sqlite_an_unchanged_source_records_no_update_but_keeps_other_actions() {
        let (store, pool) = store(true).await;
        // The newest source is still in the plain form the migration copies.
        seed_history(&pool, "a-1", "rule-a", 1, "same").await;
        let record = async |action, source| {
            store
                .record_rule_set_history("rule-a", action, source, None)
                .await
                .expect("history should record");
        };
        record(RuleSetHistoryAction::Updated, Some("same")).await;
        record(RuleSetHistoryAction::RulePackUpdated, Some("same")).await;
        let seeded = (
            RuleSetHistoryAction::RulePackUpdated,
            Some("same".to_string()),
        );
        assert_eq!(history(&pool, "rule-a").await, vec![seeded.clone()]);

        record(RuleSetHistoryAction::RulePackAdopted, Some("same")).await;
        record(RuleSetHistoryAction::Disabled, None).await;
        record(RuleSetHistoryAction::Updated, Some("new")).await;
        // Now the newest source is compressed.
        record(RuleSetHistoryAction::Updated, Some("new")).await;
        // Going back to an older source is a change.
        record(RuleSetHistoryAction::Updated, Some("same")).await;
        assert_eq!(
            history(&pool, "rule-a").await,
            vec![
                seeded,
                (RuleSetHistoryAction::RulePackAdopted, None),
                (RuleSetHistoryAction::Disabled, None),
                (RuleSetHistoryAction::Updated, Some("new".to_string())),
                (RuleSetHistoryAction::Updated, Some("same".to_string())),
            ]
        );
    }

    #[tokio::test]
    async fn sqlite_0228_defaults_old_rows() {
        let (store, pool) = store(false).await;
        let now = Utc::now().to_rfc3339();
        sqlx::query(
            "INSERT INTO rule_sets
             (id, name, description, rego_source, enabled, priority, applied_facets,
              created_at, updated_at, is_managed, managed_key, managed_tag_filter)
             VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
        )
        .bind("old-rule")
        .bind("Old rule")
        .bind("")
        .bind("package scryer.rules.user.old_rule")
        .bind(true)
        .bind(0_i32)
        .bind("[]")
        .bind(&now)
        .bind(&now)
        .bind(false)
        .bind(Option::<String>::None)
        .bind(Option::<String>::None)
        .execute(&pool)
        .await
        .expect("pre-metadata row should insert");

        apply_migration(&pool, METADATA_MIGRATION).await;
        let old = store
            .get_rule_set("old-rule")
            .await
            .expect("old row should load after migration")
            .expect("old row should exist");
        assert_eq!(old.evaluation_phase, RuleEvaluationPhase::Additional);
        assert_eq!(old.exclusive_group, None);
        assert_eq!(old.disabled_reason, None);
    }
}
