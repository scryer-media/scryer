//! Subscriptions, their routing cards, and their sync runs.
//!
//! Routes live in a child table keyed by (subscription, kind) and are replaced
//! wholesale on every update: a subscription has at most one card per kind, so
//! "replace all" is the only write that cannot leave a stale card behind.

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::lists::refusal::{ListReason, refused};
use scryer_application::lists::{ListSubscriptionQuery, ListSubscriptionRepository};
use scryer_application::{AppError, AppResult};
use scryer_domain::{
    ListCounts, ListMode, ListOnLeave, ListRoute, ListScope, ListSource, ListSourceOrigin,
    ListSubscription, ListSyncRun, ListSyncRunOutcome, ListSyncState, ListSyncStatus, MediaFacet,
};
use std::collections::HashMap;

use super::{ListStore, json_arg, json_column, parse_or_repo_err, placeholders};
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx};

const SUBSCRIPTION_COLUMNS: &str = "id, scope, owner_user_id, provider, source_type,
    source_params_json, source_origin, chart_key, chart_scope, name, provider_url, kinds_json,
    enabled, mode, filters_json, max_per_sync, on_leave, interval_seconds, credential_id,
    sync_state, last_sync_at, next_sync_at, error_message, error_at, paused_until,
    fetch_fingerprint, count_total, count_in_library, count_added, count_requested, count_held,
    count_filtered, count_excluded, count_unresolved, created_at, updated_at";

const ROUTE_COLUMNS: &str = "subscription_id, kind, library_id, quality_profile_id,
    root_folder_id, monitor_type, min_availability, use_season_folders, release_numbering,
    tags_json, required_audio_languages_json, preferred_audio_languages_json";

const RUN_COLUMNS: &str =
    "id, subscription_id, job_run_id, started_at, finished_at, outcome, counts_json, error_message";

#[async_trait]
impl ListSubscriptionRepository for ListStore {
    async fn vocabulary_cache(
        &self,
    ) -> AppResult<Option<scryer_application::lists::vocabulary::VocabularySnapshot>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT version, payload_json, checked_at, jitter_seconds FROM canonical_tag_vocabulary_cache WHERE id = 'canonical'",
            &[],
        ).await?;
        row.map(|row| {
            Ok(scryer_application::lists::vocabulary::VocabularySnapshot {
                version: row.text("version")?,
                entries: super::jsonb_column(&row, "payload_json", "[]")?,
                checked_at: row.timestamp("checked_at")?,
                jitter_seconds: row.i64("jitter_seconds")?,
            })
        })
        .transpose()
    }

    async fn save_vocabulary_cache(
        &self,
        snapshot: &scryer_application::lists::vocabulary::VocabularySnapshot,
        unchanged: bool,
    ) -> AppResult<()> {
        let (sql, args) = if unchanged {
            (
                "UPDATE canonical_tag_vocabulary_cache SET checked_at = {} WHERE id = 'canonical' AND version = {}",
                vec![
                    SqlArg::Timestamp(snapshot.checked_at),
                    SqlArg::Text(snapshot.version.clone()),
                ],
            )
        } else {
            (
                "INSERT INTO canonical_tag_vocabulary_cache (id, version, payload_json, checked_at, jitter_seconds) VALUES ('canonical', {}, {}, {}, {}) ON CONFLICT (id) DO UPDATE SET version = excluded.version, payload_json = excluded.payload_json, checked_at = excluded.checked_at, jitter_seconds = excluded.jitter_seconds",
                vec![
                    SqlArg::Text(snapshot.version.clone()),
                    super::jsonb_arg(&snapshot.entries)?,
                    SqlArg::Timestamp(snapshot.checked_at),
                    SqlArg::I64(snapshot.jitter_seconds),
                ],
            )
        };
        let changed =
            SqlRuntime::execute_write(&self.datastore, "save_canonical_vocabulary", sql, args)
                .await?;
        if changed != 1 {
            return Err(AppError::Repository(
                "canonical vocabulary cache changed during refresh".into(),
            ));
        }
        Ok(())
    }

    async fn create(&self, subscription: ListSubscription) -> AppResult<ListSubscription> {
        let insert_args = subscription_insert_args(&subscription)?;
        let route_rows = route_rows(&subscription)?;
        let public_source = match subscription.scope {
            ListScope::Public => Some(vec![
                SqlArg::Text(subscription.source.provider.clone()),
                SqlArg::Text(subscription.source.source_type.clone()),
                json_arg(&subscription.source.params)?,
            ]),
            ListScope::Personal => None,
        };
        SqlRuntime::run_in_transaction(&self.datastore, "create_list_subscription", move |tx| {
            let insert_args = insert_args.clone();
            let route_rows = route_rows.clone();
            let subscription = subscription.clone();
            let public_source = public_source.clone();
            Box::pin(async move {
                if let Some(source) = public_source
                    && public_source_followed_tx(tx, &source).await?
                {
                    return Err(refused(
                        ListReason::AlreadyFollowed,
                        "this list is already followed",
                    ));
                }
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    &format!(
                        "INSERT INTO list_subscriptions ({SUBSCRIPTION_COLUMNS})
                         VALUES ({})",
                        placeholders(SUBSCRIPTION_WIDTH)
                    ),
                    &insert_args,
                )
                .await?;
                replace_routes_tx(tx, &subscription.id, route_rows).await?;
                Ok(subscription)
            })
        })
        .await
    }

    async fn update(&self, subscription: ListSubscription) -> AppResult<ListSubscription> {
        let args = vec![
            SqlArg::Text(subscription.name.clone()),
            SqlArg::OptText(subscription.provider_url.clone()),
            json_arg(&subscription.kinds)?,
            SqlArg::Bool(subscription.enabled),
            SqlArg::Text(subscription.mode.as_str().to_string()),
            json_arg(&subscription.filters)?,
            SqlArg::OptI64(subscription.max_per_sync.map(i64::from)),
            SqlArg::Text(subscription.on_leave.as_str().to_string()),
            SqlArg::I64(subscription.interval_seconds),
            SqlArg::OptText(subscription.credential_id.clone()),
            SqlArg::Text(subscription.source.source_type.clone()),
            json_arg(&subscription.source.params)?,
            SqlArg::Timestamp(subscription.updated_at),
            SqlArg::Text(subscription.id.clone()),
        ];
        let route_rows = route_rows(&subscription)?;
        SqlRuntime::run_in_transaction(&self.datastore, "update_list_subscription", move |tx| {
            let args = args.clone();
            let route_rows = route_rows.clone();
            let subscription = subscription.clone();
            Box::pin(async move {
                let changed = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE list_subscriptions
                        SET name = {}, provider_url = {}, kinds_json = {}, enabled = {},
                            mode = {}, filters_json = {}, max_per_sync = {}, on_leave = {},
                            interval_seconds = {}, credential_id = {}, source_type = {},
                            source_params_json = {}, updated_at = {}
                      WHERE id = {}",
                    &args,
                )
                .await?;
                if changed == 0 {
                    return Err(AppError::not_found_reason(
                        crate::error_reasons::ListStoreReason::SubscriptionNotFound,
                        format!("list subscription {}", subscription.id),
                    ));
                }
                replace_routes_tx(tx, &subscription.id, route_rows).await?;
                load_subscription_tx(tx, &subscription.id)
                    .await?
                    .ok_or_else(|| {
                        AppError::not_found_reason(
                            crate::error_reasons::ListStoreReason::SubscriptionNotFound,
                            format!("list subscription {}", subscription.id),
                        )
                    })
            })
        })
        .await
    }

    async fn get_by_id(&self, id: &str) -> AppResult<Option<ListSubscription>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!("SELECT {SUBSCRIPTION_COLUMNS} FROM list_subscriptions WHERE id = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        let mut subscriptions = self.hydrate_subscriptions(rows).await?;
        Ok(subscriptions.pop())
    }

    async fn get_by_ids(&self, ids: &[String]) -> AppResult<Vec<ListSubscription>> {
        let mut subscriptions = Vec::with_capacity(ids.len());
        // One statement for a page of ids; a longer list is split to stay
        // under the bind limits.
        for chunk in ids.chunks(SUBSCRIPTION_ID_CHUNK) {
            let placeholders = std::iter::repeat_n("{}", chunk.len())
                .collect::<Vec<_>>()
                .join(", ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "SELECT {SUBSCRIPTION_COLUMNS} FROM list_subscriptions WHERE id IN ({placeholders})"
                ),
                &chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>(),
            )
            .await?;
            subscriptions.extend(self.hydrate_subscriptions(rows).await?);
        }
        Ok(subscriptions)
    }

    async fn list(&self, query: ListSubscriptionQuery) -> AppResult<Vec<ListSubscription>> {
        let mut clauses = Vec::new();
        let mut args = Vec::new();
        if let Some(scope) = query.scope {
            clauses.push("scope = {}");
            args.push(SqlArg::Text(scope.as_str().to_string()));
        }
        if let Some(owner) = query.owner_user_id {
            clauses.push("owner_user_id = {}");
            args.push(SqlArg::Text(owner));
        }
        if let Some(provider) = query.provider {
            clauses.push("provider = {}");
            args.push(SqlArg::Text(provider));
        }
        if let Some(enabled) = query.enabled {
            clauses.push("enabled = {}");
            args.push(SqlArg::Bool(enabled));
        }
        let where_clause = if clauses.is_empty() {
            String::new()
        } else {
            format!(" WHERE {}", clauses.join(" AND "))
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SUBSCRIPTION_COLUMNS} FROM list_subscriptions{where_clause}
                  ORDER BY created_at, id"
            ),
            &args,
        )
        .await?;
        self.hydrate_subscriptions(rows).await
    }

    async fn list_due(&self, now: DateTime<Utc>, limit: usize) -> AppResult<Vec<ListSubscription>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SUBSCRIPTION_COLUMNS} FROM list_subscriptions
                  WHERE enabled = {{}}
                    AND (next_sync_at IS NULL OR next_sync_at <= {{}})
                    AND (paused_until IS NULL OR paused_until <= {{}})
                  ORDER BY next_sync_at, created_at, id
                  LIMIT {{}}"
            ),
            &[
                SqlArg::Bool(true),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?;
        self.hydrate_subscriptions(rows).await
    }

    async fn has_due(&self, now: DateTime<Utc>) -> AppResult<bool> {
        Ok(SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT 1 AS due FROM list_subscriptions
              WHERE enabled = {}
                AND (next_sync_at IS NULL OR next_sync_at <= {})
                AND (paused_until IS NULL OR paused_until <= {})
              LIMIT 1",
            &[
                SqlArg::Bool(true),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?
        .is_some())
    }

    async fn record_sync(
        &self,
        id: &str,
        sync: &ListSyncStatus,
        counts: &ListCounts,
    ) -> AppResult<()> {
        let mut args = sync_status_args(sync, counts);
        args.push(SqlArg::Text(id.to_string()));
        let changed =
            SqlRuntime::execute_write(&self.datastore, "record_list_sync", RECORD_SYNC_SQL, args)
                .await?;
        if changed == 0 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::ListStoreReason::SubscriptionNotFound,
                format!("list subscription {id}"),
            ));
        }
        Ok(())
    }

    async fn record_sync_outcome(
        &self,
        id: &str,
        read: &ListSyncStatus,
        sync: &ListSyncStatus,
        counts: &ListCounts,
    ) -> AppResult<()> {
        let id = id.to_string();
        let read_next_at = read.next_at;
        let sync = sync.clone();
        let counts = *counts;
        SqlRuntime::run_in_transaction(&self.datastore, "record_list_sync_outcome", move |tx| {
            let id = id.clone();
            let mut sync = sync.clone();
            Box::pin(async move {
                let lock = match tx {
                    SqlTx::Postgres(_) => " FOR UPDATE",
                    SqlTx::Sqlite(_) => "",
                };
                let row = SqlRuntime::fetch_optional(
                    SqlExec::Tx(tx),
                    &format!(
                        "SELECT next_sync_at, fetch_fingerprint FROM list_subscriptions
                          WHERE id = {{}}{lock}"
                    ),
                    &[SqlArg::Text(id.clone())],
                )
                .await?
                .ok_or_else(|| {
                    AppError::not_found_reason(
                        crate::error_reasons::ListStoreReason::SubscriptionNotFound,
                        format!("list subscription {id}"),
                    )
                })?;
                let stored_next_at = row.opt_timestamp("next_sync_at")?;
                if stored_next_at != read_next_at {
                    // A sync was asked for while this one ran; keep it.
                    sync.next_at = stored_next_at;
                    sync.fetch_fingerprint = row.opt_text("fetch_fingerprint")?;
                }
                let mut args = sync_status_args(&sync, &counts);
                args.push(SqlArg::Text(id));
                SqlRuntime::execute(SqlExec::Tx(tx), RECORD_SYNC_SQL, &args).await?;
                Ok(())
            })
        })
        .await
    }

    async fn delete(&self, id: &str) -> AppResult<()> {
        let changed = SqlRuntime::execute_write(
            &self.datastore,
            "delete_list_subscription",
            "DELETE FROM list_subscriptions WHERE id = {}",
            vec![SqlArg::Text(id.to_string())],
        )
        .await?;
        if changed == 0 {
            return Err(AppError::not_found_reason(
                crate::error_reasons::ListStoreReason::SubscriptionNotFound,
                format!("list subscription {id}"),
            ));
        }
        Ok(())
    }

    async fn record_sync_run(&self, run: ListSyncRun) -> AppResult<ListSyncRun> {
        let args = vec![
            SqlArg::Text(run.id.clone()),
            SqlArg::Text(run.subscription_id.clone()),
            SqlArg::OptText(run.job_run_id.clone()),
            SqlArg::Timestamp(run.started_at),
            SqlArg::OptTimestamp(run.finished_at),
            SqlArg::Text(run.outcome.as_str().to_string()),
            json_arg(&run.counts)?,
            SqlArg::OptText(run.error_message.clone()),
        ];
        SqlRuntime::execute_write(
            &self.datastore,
            "record_list_sync_run",
            &format!(
                "INSERT INTO list_sync_runs ({RUN_COLUMNS}) VALUES ({})
                 ON CONFLICT (id) DO UPDATE SET
                     finished_at = excluded.finished_at,
                     outcome = excluded.outcome,
                     counts_json = excluded.counts_json,
                     error_message = excluded.error_message",
                placeholders(8)
            ),
            args,
        )
        .await?;
        Ok(run)
    }

    async fn list_sync_runs(
        &self,
        subscription_id: &str,
        limit: usize,
    ) -> AppResult<Vec<ListSyncRun>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {RUN_COLUMNS} FROM list_sync_runs
                  WHERE subscription_id = {{}}
                  ORDER BY started_at DESC, id DESC
                  LIMIT {{}}"
            ),
            &[
                SqlArg::Text(subscription_id.to_string()),
                SqlArg::I64(i64::try_from(limit).unwrap_or(i64::MAX)),
            ],
        )
        .await?;
        rows.iter().map(row_to_run).collect()
    }

    async fn delete_sync_runs_older_than(&self, cutoff: DateTime<Utc>) -> AppResult<u32> {
        let deleted = SqlRuntime::execute_write(
            &self.datastore,
            "delete_expired_list_sync_runs",
            "DELETE FROM list_sync_runs WHERE started_at < {}",
            vec![SqlArg::Timestamp(cutoff)],
        )
        .await?;
        u32::try_from(deleted).map_err(|_| {
            AppError::Repository("deleted list sync run count exceeds u32 range".to_string())
        })
    }
}

impl ListStore {
    /// Attach routes to a page of subscription rows with one child read.
    async fn hydrate_subscriptions(&self, rows: Vec<SqlRow>) -> AppResult<Vec<ListSubscription>> {
        let mut subscriptions = rows
            .iter()
            .map(row_to_subscription)
            .collect::<AppResult<Vec<_>>>()?;
        if subscriptions.is_empty() {
            return Ok(subscriptions);
        }
        let ids: Vec<SqlArg> = subscriptions
            .iter()
            .map(|subscription| SqlArg::Text(subscription.id.clone()))
            .collect();
        let route_rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {ROUTE_COLUMNS} FROM list_subscription_routes
                  WHERE subscription_id IN ({})
                  ORDER BY subscription_id, kind",
                placeholders(ids.len())
            ),
            &ids,
        )
        .await?;
        let mut routes_by_subscription: HashMap<String, Vec<ListRoute>> = HashMap::new();
        for row in &route_rows {
            let subscription_id = row.text("subscription_id")?;
            routes_by_subscription
                .entry(subscription_id)
                .or_default()
                .push(row_to_route(row)?);
        }
        for subscription in &mut subscriptions {
            subscription.routes = routes_by_subscription
                .remove(&subscription.id)
                .unwrap_or_default();
        }
        Ok(subscriptions)
    }
}

/// Subscription ids bound per statement of a read by ids.
const SUBSCRIPTION_ID_CHUNK: usize = 10_000;

const SUBSCRIPTION_WIDTH: usize = 36;

fn count_arg(value: u64) -> SqlArg {
    SqlArg::I64(i64::try_from(value).unwrap_or(i64::MAX))
}

fn count_from(row: &SqlRow, column: &str) -> AppResult<u64> {
    Ok(row.i64(column)?.max(0) as u64)
}

// `updated_at` is the last settings edit. The sync engine compares it with
// `last_sync_at` to spot an edit it has not processed yet, so a sync must not
// move it.
const RECORD_SYNC_SQL: &str = "UPDATE list_subscriptions
    SET sync_state = {}, last_sync_at = {}, next_sync_at = {}, error_message = {},
        error_at = {}, paused_until = {}, fetch_fingerprint = {},
        count_total = {}, count_in_library = {}, count_added = {},
        count_requested = {}, count_held = {}, count_filtered = {},
        count_excluded = {}, count_unresolved = {}
  WHERE id = {}";

/// The arguments of [`RECORD_SYNC_SQL`] before the trailing id.
fn sync_status_args(sync: &ListSyncStatus, counts: &ListCounts) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(sync.state.as_str().to_string()),
        SqlArg::OptTimestamp(sync.last_at),
        SqlArg::OptTimestamp(sync.next_at),
        SqlArg::OptText(sync.error_message.clone()),
        SqlArg::OptTimestamp(sync.error_at),
        SqlArg::OptTimestamp(sync.paused_until),
        SqlArg::OptText(sync.fetch_fingerprint.clone()),
        count_arg(counts.total),
        count_arg(counts.in_library),
        count_arg(counts.added),
        count_arg(counts.requested),
        count_arg(counts.held),
        count_arg(counts.filtered),
        count_arg(counts.excluded),
        count_arg(counts.unresolved),
    ]
}

/// Arbitrary key of the transaction-scoped Postgres lock that serializes
/// new public follows, so two concurrent follows of one source cannot both
/// pass the check below.
const PUBLIC_FOLLOW_LOCK_KEY: i64 = 0x6c69_7374_666f_6c6c;

/// Whether a public subscription already follows the source `(provider,
/// source_type, params_json)`. On SQLite the writer gate already serializes
/// this transaction with every other write; on Postgres a transaction-scoped
/// advisory lock does, held until the insert that follows commits.
async fn public_source_followed_tx(tx: &mut SqlTx<'_>, source: &[SqlArg]) -> AppResult<bool> {
    if let SqlTx::Postgres(_) = tx {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "SELECT pg_advisory_xact_lock({})",
            &[SqlArg::I64(PUBLIC_FOLLOW_LOCK_KEY)],
        )
        .await?;
    }
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT id FROM list_subscriptions
          WHERE scope = 'public' AND provider = {} AND source_type = {}
            AND source_params_json = {}
          LIMIT 1",
        source,
    )
    .await?;
    Ok(row.is_some())
}

fn subscription_insert_args(subscription: &ListSubscription) -> AppResult<Vec<SqlArg>> {
    let (chart_key, chart_scope) = match &subscription.source.origin {
        ListSourceOrigin::SmgChart { chart_key, scope } => {
            (Some(chart_key.clone()), Some(scope.clone()))
        }
        ListSourceOrigin::ProviderFetch => (None, None),
    };
    let sync = &subscription.sync;
    let counts = &subscription.counts;
    Ok(vec![
        SqlArg::Text(subscription.id.clone()),
        SqlArg::Text(subscription.scope.as_str().to_string()),
        SqlArg::Text(subscription.owner_user_id.clone()),
        SqlArg::Text(subscription.source.provider.clone()),
        SqlArg::Text(subscription.source.source_type.clone()),
        json_arg(&subscription.source.params)?,
        SqlArg::Text(subscription.source.origin.as_str().to_string()),
        SqlArg::OptText(chart_key),
        SqlArg::OptText(chart_scope),
        SqlArg::Text(subscription.name.clone()),
        SqlArg::OptText(subscription.provider_url.clone()),
        json_arg(&subscription.kinds)?,
        SqlArg::Bool(subscription.enabled),
        SqlArg::Text(subscription.mode.as_str().to_string()),
        json_arg(&subscription.filters)?,
        SqlArg::OptI64(subscription.max_per_sync.map(i64::from)),
        SqlArg::Text(subscription.on_leave.as_str().to_string()),
        SqlArg::I64(subscription.interval_seconds),
        SqlArg::OptText(subscription.credential_id.clone()),
        SqlArg::Text(sync.state.as_str().to_string()),
        SqlArg::OptTimestamp(sync.last_at),
        SqlArg::OptTimestamp(sync.next_at),
        SqlArg::OptText(sync.error_message.clone()),
        SqlArg::OptTimestamp(sync.error_at),
        SqlArg::OptTimestamp(sync.paused_until),
        SqlArg::OptText(sync.fetch_fingerprint.clone()),
        count_arg(counts.total),
        count_arg(counts.in_library),
        count_arg(counts.added),
        count_arg(counts.requested),
        count_arg(counts.held),
        count_arg(counts.filtered),
        count_arg(counts.excluded),
        count_arg(counts.unresolved),
        SqlArg::Timestamp(subscription.created_at),
        SqlArg::Timestamp(subscription.updated_at),
    ])
}

fn route_rows(subscription: &ListSubscription) -> AppResult<Vec<Vec<SqlArg>>> {
    subscription
        .routes
        .iter()
        .map(|route| {
            Ok(vec![
                SqlArg::Text(subscription.id.clone()),
                SqlArg::Text(route.kind.as_str().to_string()),
                SqlArg::Text(route.library_id.clone()),
                SqlArg::OptText(route.quality_profile_id.clone()),
                SqlArg::OptText(route.root_folder_id.clone()),
                SqlArg::Text(route.monitor_type.clone()),
                SqlArg::OptText(route.min_availability.clone()),
                SqlArg::OptBool(route.use_season_folders),
                SqlArg::OptText(route.release_numbering.clone()),
                json_arg(&route.tags)?,
                optional_json_arg(route.required_audio_languages.as_ref())?,
                optional_json_arg(route.preferred_audio_languages.as_ref())?,
            ])
        })
        .collect()
}

async fn replace_routes_tx(
    tx: &mut SqlTx<'_>,
    subscription_id: &str,
    rows: Vec<Vec<SqlArg>>,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM list_subscription_routes WHERE subscription_id = {}",
        &[SqlArg::Text(subscription_id.to_string())],
    )
    .await?;
    if rows.is_empty() {
        return Ok(());
    }
    SqlRuntime::execute_batch_insert(
        tx,
        &format!("INSERT INTO list_subscription_routes ({ROUTE_COLUMNS})"),
        12,
        rows,
        "",
    )
    .await?;
    Ok(())
}

async fn load_subscription_tx(tx: &mut SqlTx<'_>, id: &str) -> AppResult<Option<ListSubscription>> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!("SELECT {SUBSCRIPTION_COLUMNS} FROM list_subscriptions WHERE id = {{}}"),
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    let Some(row) = row else {
        return Ok(None);
    };
    let mut subscription = row_to_subscription(&row)?;
    let route_rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT {ROUTE_COLUMNS} FROM list_subscription_routes
              WHERE subscription_id = {{}} ORDER BY kind"
        ),
        &[SqlArg::Text(id.to_string())],
    )
    .await?;
    subscription.routes = route_rows
        .iter()
        .map(row_to_route)
        .collect::<AppResult<Vec<_>>>()?;
    Ok(Some(subscription))
}

fn row_to_subscription(row: &SqlRow) -> AppResult<ListSubscription> {
    let origin = match row.text("source_origin")?.as_str() {
        "smg_chart" => ListSourceOrigin::SmgChart {
            chart_key: row.opt_text("chart_key")?.unwrap_or_default(),
            scope: row.opt_text("chart_scope")?.unwrap_or_default(),
        },
        "provider_fetch" => ListSourceOrigin::ProviderFetch,
        other => {
            return Err(AppError::Repository(format!(
                "unknown source_origin value '{other}'"
            )));
        }
    };
    Ok(ListSubscription {
        id: row.text("id")?,
        scope: parse_or_repo_err("scope", &row.text("scope")?, ListScope::parse)?,
        owner_user_id: row.text("owner_user_id")?,
        source: ListSource {
            provider: row.text("provider")?,
            source_type: row.text("source_type")?,
            params: json_column(row, "source_params_json", "{}")?,
            origin,
        },
        name: row.text("name")?,
        provider_url: row.opt_text("provider_url")?,
        kinds: json_column(row, "kinds_json", "[]")?,
        enabled: row.bool("enabled")?,
        mode: parse_or_repo_err("mode", &row.text("mode")?, ListMode::parse)?,
        routes: Vec::new(),
        filters: json_column(row, "filters_json", "[]")?,
        max_per_sync: row
            .opt_i64("max_per_sync")?
            .and_then(|value| u32::try_from(value).ok()),
        on_leave: parse_or_repo_err("on_leave", &row.text("on_leave")?, ListOnLeave::parse)?,
        interval_seconds: row.i64("interval_seconds")?,
        sync: ListSyncStatus {
            state: parse_or_repo_err("sync_state", &row.text("sync_state")?, ListSyncState::parse)?,
            last_at: row.opt_timestamp("last_sync_at")?,
            next_at: row.opt_timestamp("next_sync_at")?,
            error_message: row.opt_text("error_message")?,
            error_at: row.opt_timestamp("error_at")?,
            paused_until: row.opt_timestamp("paused_until")?,
            fetch_fingerprint: row.opt_text("fetch_fingerprint")?,
        },
        counts: ListCounts {
            total: count_from(row, "count_total")?,
            in_library: count_from(row, "count_in_library")?,
            added: count_from(row, "count_added")?,
            requested: count_from(row, "count_requested")?,
            held: count_from(row, "count_held")?,
            filtered: count_from(row, "count_filtered")?,
            excluded: count_from(row, "count_excluded")?,
            unresolved: count_from(row, "count_unresolved")?,
        },
        credential_id: row.opt_text("credential_id")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn row_to_route(row: &SqlRow) -> AppResult<ListRoute> {
    Ok(ListRoute {
        kind: parse_or_repo_err("kind", &row.text("kind")?, MediaFacet::parse)?,
        library_id: row.text("library_id")?,
        quality_profile_id: row.opt_text("quality_profile_id")?,
        root_folder_id: row.opt_text("root_folder_id")?,
        monitor_type: row.text("monitor_type")?,
        min_availability: row.opt_text("min_availability")?,
        use_season_folders: row.opt_bool("use_season_folders")?,
        release_numbering: row.opt_text("release_numbering")?,
        tags: json_column(row, "tags_json", "[]")?,
        required_audio_languages: json_column(row, "required_audio_languages_json", "null")?,
        preferred_audio_languages: json_column(row, "preferred_audio_languages_json", "null")?,
    })
}

/// A JSON column that is NULL when the route leaves the setting to inherit.
fn optional_json_arg<T: serde::Serialize>(value: Option<&T>) -> AppResult<SqlArg> {
    match value {
        Some(value) => json_arg(value),
        None => Ok(SqlArg::OptText(None)),
    }
}

fn row_to_run(row: &SqlRow) -> AppResult<ListSyncRun> {
    Ok(ListSyncRun {
        id: row.text("id")?,
        subscription_id: row.text("subscription_id")?,
        job_run_id: row.opt_text("job_run_id")?,
        started_at: row.timestamp("started_at")?,
        finished_at: row.opt_timestamp("finished_at")?,
        outcome: parse_or_repo_err("outcome", &row.text("outcome")?, ListSyncRunOutcome::parse)?,
        counts: json_column(row, "counts_json", "{}")?,
        error_message: row.opt_text("error_message")?,
    })
}
