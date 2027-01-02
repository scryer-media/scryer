//! Instance-level list exclusions and the external ids they match on.
//!
//! Ids live in a child table so a match is an indexed lookup on (source,
//! value) rather than a scan of JSON, and so one exclusion can carry every id
//! the request pipeline knows for the title. Each id keeps the entity kind it
//! names (`''` when unknown); a kinded id matches only ids of the same kind or
//! with no kind.

use async_trait::async_trait;
use scryer_application::lists::ListExclusionRepository;
use scryer_application::{AppError, AppResult};
use scryer_domain::{ExternalId, ListExclusion, ListExclusionScope, MediaFacet};
use std::collections::HashMap;

use super::{ListStore, parse_or_repo_err, placeholders};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime};

const EXCLUSION_COLUMNS: &str =
    "id, kind, display_title, year, scope, subscription_id, created_by_user_id, created_at";

#[async_trait]
impl ListExclusionRepository for ListStore {
    async fn create(&self, exclusion: ListExclusion) -> AppResult<ListExclusion> {
        let args = vec![
            SqlArg::Text(exclusion.id.clone()),
            SqlArg::Text(exclusion.kind.as_str().to_string()),
            SqlArg::Text(exclusion.display_title.clone()),
            SqlArg::OptI32(exclusion.year),
            SqlArg::Text(exclusion.scope.as_str().to_string()),
            SqlArg::OptText(exclusion.scope.subscription_id().map(str::to_string)),
            SqlArg::OptText(exclusion.created_by_user_id.clone()),
            SqlArg::Timestamp(exclusion.created_at),
        ];
        let id_rows: Vec<Vec<SqlArg>> = dedupe_ids(&exclusion.external_ids)
            .into_iter()
            .map(|(source, kind, value)| {
                vec![
                    SqlArg::Text(exclusion.id.clone()),
                    SqlArg::Text(source),
                    SqlArg::Text(value),
                    SqlArg::Text(kind),
                ]
            })
            .collect();
        SqlRuntime::run_in_transaction(&self.datastore, "create_list_exclusion", move |tx| {
            let args = args.clone();
            let id_rows = id_rows.clone();
            let exclusion = exclusion.clone();
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    &format!(
                        "INSERT INTO list_exclusions ({EXCLUSION_COLUMNS}) VALUES ({})",
                        placeholders(8)
                    ),
                    &args,
                )
                .await?;
                if !id_rows.is_empty() {
                    SqlRuntime::execute_batch_insert(
                        tx,
                        "INSERT INTO list_exclusion_external_ids (exclusion_id, source, value, external_kind)",
                        4,
                        id_rows,
                        "",
                    )
                    .await?;
                }
                Ok(exclusion)
            })
        })
        .await
    }

    async fn create_many(&self, exclusions: Vec<ListExclusion>) -> AppResult<()> {
        if exclusions.is_empty() {
            return Ok(());
        }
        let mut exclusion_rows = Vec::with_capacity(exclusions.len());
        let mut id_rows = Vec::new();
        for exclusion in &exclusions {
            exclusion_rows.push(vec![
                SqlArg::Text(exclusion.id.clone()),
                SqlArg::Text(exclusion.kind.as_str().to_string()),
                SqlArg::Text(exclusion.display_title.clone()),
                SqlArg::OptI32(exclusion.year),
                SqlArg::Text(exclusion.scope.as_str().to_string()),
                SqlArg::OptText(exclusion.scope.subscription_id().map(str::to_string)),
                SqlArg::OptText(exclusion.created_by_user_id.clone()),
                SqlArg::Timestamp(exclusion.created_at),
            ]);
            for (source, kind, value) in dedupe_ids(&exclusion.external_ids) {
                id_rows.push(vec![
                    SqlArg::Text(exclusion.id.clone()),
                    SqlArg::Text(source),
                    SqlArg::Text(value),
                    SqlArg::Text(kind),
                ]);
            }
        }
        SqlRuntime::run_in_transaction(&self.datastore, "create_list_exclusions", move |tx| {
            let exclusion_rows = exclusion_rows.clone();
            let id_rows = id_rows.clone();
            Box::pin(async move {
                SqlRuntime::execute_batch_insert(
                    tx,
                    &format!("INSERT INTO list_exclusions ({EXCLUSION_COLUMNS})"),
                    8,
                    exclusion_rows,
                    "",
                )
                .await?;
                if !id_rows.is_empty() {
                    SqlRuntime::execute_batch_insert(
                        tx,
                        "INSERT INTO list_exclusion_external_ids (exclusion_id, source, value, external_kind)",
                        4,
                        id_rows,
                        "",
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<ListExclusion>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!("SELECT {EXCLUSION_COLUMNS} FROM list_exclusions WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        Ok(self.hydrate_exclusions(rows).await?.pop())
    }

    async fn list(&self) -> AppResult<Vec<ListExclusion>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {EXCLUSION_COLUMNS} FROM list_exclusions
                  ORDER BY CASE scope WHEN 'all_lists' THEN 0 ELSE 1 END, created_at DESC, id"
            ),
            &[],
        )
        .await?;
        self.hydrate_exclusions(rows).await
    }

    async fn find_matching(
        &self,
        kind: MediaFacet,
        external_ids: &[ExternalId],
        subscription_id: Option<&str>,
    ) -> AppResult<Vec<ListExclusion>> {
        let ids = dedupe_ids(external_ids);
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let mut args = vec![SqlArg::Text(kind.as_str().to_string())];
        let id_predicates: Vec<&str> = ids
            .iter()
            .map(|(source, kind, value)| {
                args.push(SqlArg::Text(source.clone()));
                args.push(SqlArg::Text(value.clone()));
                if kind.is_empty() {
                    "(LOWER(x.source) = {} AND LOWER(x.value) = {})"
                } else {
                    args.push(SqlArg::Text(kind.clone()));
                    "(LOWER(x.source) = {} AND LOWER(x.value) = {}
                      AND (x.external_kind = '' OR x.external_kind = {}))"
                }
            })
            .collect();
        let scope_clause = match subscription_id {
            Some(subscription_id) => {
                args.push(SqlArg::Text(subscription_id.to_string()));
                "(e.scope = 'all_lists' OR e.subscription_id = {})"
            }
            None => "e.scope = 'all_lists'",
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT DISTINCT e.id, e.kind, e.display_title, e.year, e.scope,
                        e.subscription_id, e.created_by_user_id, e.created_at
                   FROM list_exclusions e
                   JOIN list_exclusion_external_ids x ON x.exclusion_id = e.id
                  WHERE e.kind = {{}}
                    AND ({})
                    AND {scope_clause}
                  ORDER BY e.created_at, e.id",
                id_predicates.join(" OR ")
            ),
            &args,
        )
        .await?;
        self.hydrate_exclusions(rows).await
    }

    /// An exact match on `(source, value)`, served by
    /// `idx_list_exclusion_external_ids_lookup`. Equivalent to
    /// [`Self::find_matching`]'s `LOWER()` form because every stored id is
    /// lowercased on write.
    async fn any_matching(
        &self,
        kind: MediaFacet,
        external_ids: &[ExternalId],
        subscription_id: Option<&str>,
    ) -> AppResult<bool> {
        let ids = dedupe_ids(external_ids);
        if ids.is_empty() {
            return Ok(false);
        }
        let mut args = vec![SqlArg::Text(kind.as_str().to_string())];
        let id_predicates: Vec<&str> = ids
            .iter()
            .map(|(source, kind, value)| {
                args.push(SqlArg::Text(source.clone()));
                args.push(SqlArg::Text(value.clone()));
                if kind.is_empty() {
                    "(x.source = {} AND x.value = {})"
                } else {
                    args.push(SqlArg::Text(kind.clone()));
                    "(x.source = {} AND x.value = {}
                      AND (x.external_kind = '' OR x.external_kind = {}))"
                }
            })
            .collect();
        let scope_clause = match subscription_id {
            Some(subscription_id) => {
                args.push(SqlArg::Text(subscription_id.to_string()));
                "(e.scope = 'all_lists' OR e.subscription_id = {})"
            }
            None => "e.scope = 'all_lists'",
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT 1 AS matched
                   FROM list_exclusions e
                   JOIN list_exclusion_external_ids x ON x.exclusion_id = e.id
                  WHERE e.kind = {{}}
                    AND ({})
                    AND {scope_clause}
                  LIMIT 1",
                id_predicates.join(" OR ")
            ),
            &args,
        )
        .await?;
        Ok(row.is_some())
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let changed = SqlRuntime::execute_write(
            &self.datastore,
            "delete_list_exclusion",
            "DELETE FROM list_exclusions WHERE id = {}",
            vec![SqlArg::Text(id.to_string())],
        )
        .await?;
        if changed == 0 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::ListStoreReason::ExclusionNotFound,
                format!("list exclusion {id}"),
            ));
        }
        Ok(())
    }
}

impl ListStore {
    async fn hydrate_exclusions(&self, rows: Vec<SqlRow>) -> AppResult<Vec<ListExclusion>> {
        let mut exclusions = rows
            .iter()
            .map(row_to_exclusion)
            .collect::<AppResult<Vec<_>>>()?;
        if exclusions.is_empty() {
            return Ok(exclusions);
        }
        let ids: Vec<SqlArg> = exclusions
            .iter()
            .map(|exclusion| SqlArg::Text(exclusion.id.clone()))
            .collect();
        let id_rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT exclusion_id, source, value, external_kind FROM list_exclusion_external_ids
                  WHERE exclusion_id IN ({})
                  ORDER BY exclusion_id, source, value",
                placeholders(ids.len())
            ),
            &ids,
        )
        .await?;
        let mut by_exclusion: HashMap<String, Vec<ExternalId>> = HashMap::new();
        for row in &id_rows {
            by_exclusion
                .entry(row.text("exclusion_id")?)
                .or_default()
                .push(ExternalId::with_kind(
                    row.text("source")?,
                    row.text("external_kind")?,
                    row.text("value")?,
                ));
        }
        for exclusion in &mut exclusions {
            exclusion.external_ids = by_exclusion.remove(&exclusion.id).unwrap_or_default();
        }
        Ok(exclusions)
    }
}

/// Lower-cased (source, kind, value) triples, one per (source, value); blank
/// ids are dropped. `kind` is `""` when unknown. When the same (source, value)
/// arrives with and without a kind, the first kinded one is kept, since it is
/// the more specific identity.
fn dedupe_ids(external_ids: &[ExternalId]) -> Vec<(String, String, String)> {
    let mut out: Vec<(String, String, String)> = Vec::new();
    for id in external_ids {
        let source = id.source.trim().to_ascii_lowercase();
        let value = id.value.trim().to_ascii_lowercase();
        if source.is_empty() || value.is_empty() {
            continue;
        }
        let kind = id.normalized_kind().unwrap_or_default();
        match out
            .iter_mut()
            .find(|(seen_source, _, seen_value)| *seen_source == source && *seen_value == value)
        {
            Some(existing) => {
                if existing.1.is_empty() {
                    existing.1 = kind;
                }
            }
            None => out.push((source, kind, value)),
        }
    }
    out
}

fn row_to_exclusion(row: &SqlRow) -> AppResult<ListExclusion> {
    let scope = match row.text("scope")?.as_str() {
        "all_lists" => ListExclusionScope::AllLists,
        "list" => ListExclusionScope::List {
            subscription_id: row.opt_text("subscription_id")?.unwrap_or_default(),
        },
        other => {
            return Err(AppError::Repository(format!(
                "unknown exclusion scope value '{other}'"
            )));
        }
    };
    Ok(ListExclusion {
        id: row.text("id")?,
        kind: parse_or_repo_err("kind", &row.text("kind")?, MediaFacet::parse)?,
        external_ids: Vec::new(),
        display_title: row.text("display_title")?,
        year: row.opt_i32("year")?,
        scope,
        created_by_user_id: row.opt_text("created_by_user_id")?,
        created_at: row.timestamp("created_at")?,
    })
}
