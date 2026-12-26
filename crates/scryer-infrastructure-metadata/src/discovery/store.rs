use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::{
    AppError, AppResult, CatalogDiscoveryCandidatesRecord, CatalogDiscoverySectionCandidatesRecord,
    ContentRating, DiscoveryCanonicalTagFilterOption, DiscoveryContextIncrementalCommit,
    DiscoveryContextSnapshotCommit, DiscoveryExternalIdRecord, DiscoveryFacetRecord,
    DiscoveryHomeCandidate, DiscoveryHomeFilterOptions, DiscoveryHomeFilters,
    DiscoveryHomeSectionCandidatesRecord, DiscoveryItemLibraryProvenanceRecord,
    DiscoveryItemRecord, DiscoveryItemRunKind, DiscoveryItemTargetRecord, DiscoveryItemsPageRecord,
    DiscoveryItemsStorageQuery, DiscoveryMatchedSubject, DiscoveryNeighborCacheRecord,
    DiscoveryNeighborItemRecord, DiscoveryPendingContextChangeRecord, DiscoveryProgrammeType,
    DiscoveryPruneReport, DiscoveryPublicFeedCommit, DiscoveryRelatedGroup, DiscoveryRelationKind,
    DiscoveryRelationSubtype, DiscoveryReleaseState, DiscoveryRepository, DiscoverySectionRecord,
    DiscoverySourceTagRecord, DiscoverySubmittedSubjectRecord, DiscoverySyncRunRecord,
    DiscoverySyncStateRecord, DiscoveryTopReason, DiscoveryValueField, LibraryGraphRunRecord,
    LibraryGraphSnapshotRecord, StoredDiscoveryItemRunKind, TitleRatingSummary,
    discovery_rank::DiscoveryRankComponent,
};
use scryer_infrastructure_sql::json::{decode_compressed_json, encode_compressed_json};
use serde_json::Value as JsonValue;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::time::Instant;
use tracing::debug;

use super::condition_sql::DISCOVERY_CONTENT_RATINGS;
use super::rank_blob::{
    MAX_BLOB_BYTES, RankBlobError, components_or_none, decode_rank_blob, encode_rank_blob,
};
use crate::media::canonical_tags::{
    load_discovery_title_metadata_ratings, load_discovery_title_metadata_tags,
    load_discovery_title_metadata_tags_in_category, replace_discovery_title_metadata_ratings_tx,
    replace_discovery_title_metadata_tags_tx,
};
use crate::queries::sql_runtime::{
    SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore, repo_err,
};
use crate::storage::sql::json::opt_json_text;
use scryer_infrastructure_library::media::title_content_ratings::{
    changed_content_ratings, load_content_ratings, write_content_ratings_tx,
};
use scryer_infrastructure_library::media::titles::store::TitleCatalogSqlDialect;

/// What one discovery neighbour cache row holds: the related titles, each
/// with its group id, and the groups.
#[derive(serde::Serialize, serde::Deserialize)]
struct DiscoveryNeighborCachePayload {
    items: Vec<DiscoveryNeighborCacheItem>,
    #[serde(default)]
    groups: Vec<DiscoveryRelatedGroup>,
    /// Absent on rows written before it was recorded, which read as not yet
    /// attempted.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    regroup_attempted: bool,
}

#[derive(serde::Serialize, serde::Deserialize)]
struct DiscoveryNeighborCacheItem {
    #[serde(flatten)]
    item: DiscoveryItemRecord,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    group_id: Option<i64>,
}

/// A neighbour cache row as stored. Rows written before grouping hold a bare
/// item array and read back ungrouped.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum StoredDiscoveryNeighborCachePayload {
    Grouped(DiscoveryNeighborCachePayload),
    Ungrouped(Vec<DiscoveryItemRecord>),
}

impl From<StoredDiscoveryNeighborCachePayload> for DiscoveryNeighborCachePayload {
    fn from(stored: StoredDiscoveryNeighborCachePayload) -> Self {
        match stored {
            StoredDiscoveryNeighborCachePayload::Grouped(payload) => payload,
            StoredDiscoveryNeighborCachePayload::Ungrouped(items) => Self {
                items: items
                    .into_iter()
                    .map(|item| DiscoveryNeighborCacheItem {
                        item,
                        group_id: None,
                    })
                    .collect(),
                groups: Vec::new(),
                regroup_attempted: false,
            },
        }
    }
}

const DISCOVERY_SYNC_STATE_COLUMNS: &str = "scope_key, last_success_generation_id,
    last_public_feed_generation_id, last_subject_fingerprint,
    last_context_snapshot_completed_at, last_incremental_reload_completed_at,
    last_public_feed_completed_at, dirty_since, dirty_reason_mask, bootstrap_started_at,
    bootstrap_quiet_until, next_context_snapshot_eligible_at,
    next_incremental_reload_eligible_at, next_public_feed_eligible_at, backoff_until,
    transient_failure_count,
    startup_jitter_seconds, context_jitter_seconds, incremental_reload_jitter_seconds,
    public_feed_jitter_seconds, last_seen_domain_event_sequence,
    inflight_context_snapshot_run_id, inflight_subject_fingerprint,
    inflight_domain_event_sequence, lease_owner_id, lease_expires_at, updated_at";

const DISCOVERY_SYNC_RUN_COLUMNS: &str = "id, kind, status, trigger_source, region, language,
    subject_count, subject_fingerprint, previous_subject_fingerprint, base_generation_id,
    changed_subject_count, affected_target_count, smg_request_id, smg_status,
    discovery_index_watermark, page_count, item_count, facet_count, acknowledged_at,
    error_text, started_at, completed_at,
    created_at, updated_at";

const DISCOVERY_INDEXED_TITLE_LIMIT: usize = 1_000;
/// Titles found through the library that are kept however many the public feed
/// brings, so a deep feed does not push the personalized pool out.
const DISCOVERY_CONTEXT_TITLE_RESERVE: usize = 625;
const TITLE_RECOMMENDATION_CARD_LIMIT: usize = 24;
const TITLE_RECOMMENDATION_PAYLOAD_VERSION: i32 = 1;

const PENDING_CONTEXT_CHANGE_COLUMNS: &str = "id, scope_key, subject_key, previous_subject_key,
    change_type, title_id, previous_title_id, library_facet, raw_subject_json,
    raw_previous_subject_json, first_seen_sequence, last_seen_sequence, first_seen_at,
    last_seen_at";

const SECTION_COLUMNS: &[&str] = &[
    "id",
    "run_id",
    "section_id",
    "section_type",
    "surface",
    "title",
    "sort_index",
    "created_at",
    "updated_at",
];

const ITEM_COLUMNS: &[&str] = &[
    "id",
    "run_id",
    "base_generation_id",
    "source_run_kind",
    "section_id",
    "sort_index",
    "target_key",
    "target_kind",
    "resolved",
    "resolved_title_id",
    "display_title",
    "original_title",
    "sort_title",
    "year",
    "poster_path",
    "poster_url",
    "background_url",
    "overview",
    "content_type",
    "original_language",
    "origin_country",
    "rating",
    "best_source",
    "source_count",
    "edge_count",
    "relation_count",
    "source_subject_count",
    "rank_score",
    "recommendation_score",
    "base_rank",
    "top_reason",
    "matched_subject_count",
    "tmdb_collection_id",
    "tmdb_collection_name",
    "owned_in_input",
    "tombstoned_by_run_id",
    "tombstoned_at",
    "created_at",
    "updated_at",
];

const TITLE_COLUMNS: &[&str] = &[
    "id",
    "target_key",
    "target_key_norm",
    "language",
    "target_kind",
    "resolved",
    "resolved_title_id",
    "display_title",
    "original_title",
    "sort_title",
    "year",
    "poster_path",
    "poster_url",
    "background_url",
    "overview",
    "content_type",
    "original_language",
    "origin_country",
    "is_adult",
    "affinity_signals_json",
    "tmdb_collection_id",
    "tmdb_collection_name",
    "created_at",
    "updated_at",
];

const OCCURRENCE_COLUMNS: &[&str] = &[
    "id",
    "run_id",
    "base_generation_id",
    "discovery_title_id",
    "source_run_kind",
    "section_id",
    "sort_index",
    "best_source",
    "source_count",
    "edge_count",
    "relation_count",
    "source_subject_count",
    "rank_score",
    "recommendation_score",
    "base_rank",
    "top_reason",
    "matched_subject_count",
    "owned_in_input",
    "tombstoned_by_run_id",
    "tombstoned_at",
    "created_at",
    "updated_at",
];

const FACET_COLUMNS: &[&str] = &[
    "run_id",
    "facet_name",
    "facet_value",
    "smg_count",
    "local_count",
];

#[derive(Clone)]
pub struct DiscoveryStore {
    datastore: StoreDatastore,
}

impl DiscoveryStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    pub(super) fn datastore(&self) -> &StoreDatastore {
        &self.datastore
    }
}

#[async_trait]
impl DiscoveryRepository for DiscoveryStore {
    async fn get_discovery_sync_state(
        &self,
        scope_key: &str,
    ) -> AppResult<Option<DiscoverySyncStateRecord>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!("SELECT {DISCOVERY_SYNC_STATE_COLUMNS} FROM discovery_sync_state WHERE scope_key = {{}}"),
            &[SqlArg::Text(scope_key.to_string())],
        )
        .await?;
        row.as_ref().map(sync_state_from_row).transpose()
    }

    async fn upsert_discovery_sync_state(&self, state: &DiscoverySyncStateRecord) -> AppResult<()> {
        let args = sync_state_args(state);
        SqlRuntime::execute_write(
            &self.datastore,
            "upsert_discovery_sync_state",
            &upsert_sql(
                "discovery_sync_state",
                &split_columns(DISCOVERY_SYNC_STATE_COLUMNS),
                &["scope_key"],
            ),
            args,
        )
        .await?;
        Ok(())
    }

    async fn discovery_run_matches_presentation(&self, run_id: &str) -> AppResult<bool> {
        // Compared in Rust with the same normalization as the commit guard, so
        // a run whose stored language differs only in case or padding is
        // judged identically by both.
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT p.language AS selected_language, p.revision AS selected_revision,
                    r.language AS run_language, r.presentation_revision AS run_revision
             FROM discovery_presentation_selection p
             JOIN discovery_sync_runs r ON r.id = {}
             WHERE p.scope_key = 'default'",
            &[SqlArg::Text(run_id.to_string())],
        )
        .await?;
        let Some(row) = row else {
            return Ok(true);
        };
        Ok(
            normalize_discovery_language(&row.text("selected_language")?)
                == normalize_discovery_language(&row.text("run_language")?)
                && row.i64("selected_revision")? == row.i64("run_revision")?,
        )
    }

    async fn refresh_discovery_presentation(
        &self,
        language: &str,
        now: DateTime<Utc>,
    ) -> AppResult<()> {
        let language = normalize_discovery_language(language);
        // The caller passes the cached metadata language. When the persisted
        // selection already matches, this is a single read and nothing is
        // written, so calling it at the start of every sync run is free.
        let persisted = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT language FROM discovery_presentation_selection WHERE scope_key = 'default'",
            &[],
        )
        .await?
        .map(|row| row.text("language"))
        .transpose()?;
        if persisted.as_deref() == Some(language.as_str()) {
            return Ok(());
        }
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "refresh_discovery_presentation",
            move |tx| {
                let language = language.clone();
                Box::pin(async move {
                    let changed = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO discovery_presentation_selection (scope_key, language, revision)
                         VALUES ('default', {}, 1)
                         ON CONFLICT(scope_key) DO UPDATE SET language = excluded.language,
                         revision = discovery_presentation_selection.revision + 1
                         WHERE discovery_presentation_selection.language <> excluded.language",
                        &[SqlArg::Text(language)],
                    )
                    .await?;
                    // A concurrent refresh already persisted this selection and
                    // invalidated the generations it superseded.
                    if changed == 0 {
                        return Ok(());
                    }
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE discovery_sync_state SET next_context_snapshot_eligible_at = {},
                         next_public_feed_eligible_at = {},
                         dirty_since = COALESCE(dirty_since, {}), dirty_reason_mask = dirty_reason_mask | 1
                         WHERE scope_key = 'default' AND (
                           NOT EXISTS (SELECT 1 FROM discovery_sync_runs r
                             JOIN discovery_presentation_selection p ON p.scope_key = 'default'
                             WHERE r.id = discovery_sync_state.last_success_generation_id
                               AND r.presentation_revision = p.revision AND r.language = p.language)
                           OR NOT EXISTS (SELECT 1 FROM discovery_sync_runs r
                             JOIN discovery_presentation_selection p ON p.scope_key = 'default'
                             WHERE r.id = discovery_sync_state.last_public_feed_generation_id
                               AND r.presentation_revision = p.revision AND r.language = p.language))",
                        &[
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                            SqlArg::Timestamp(now),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn try_acquire_discovery_sync_lease(
        &self,
        scope_key: &str,
        owner_id: &str,
        lease_expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "try_acquire_discovery_sync_lease",
            "INSERT INTO discovery_sync_state
                (scope_key, lease_owner_id, lease_expires_at, updated_at)
             VALUES ({}, {}, {}, {})
             ON CONFLICT(scope_key) DO UPDATE SET
                lease_owner_id = excluded.lease_owner_id,
                lease_expires_at = excluded.lease_expires_at,
                updated_at = excluded.updated_at
             WHERE discovery_sync_state.lease_owner_id IS NULL
                OR discovery_sync_state.lease_expires_at IS NULL
                OR discovery_sync_state.lease_expires_at <= {}
                OR discovery_sync_state.lease_owner_id = {}",
            vec![
                SqlArg::Text(scope_key.to_string()),
                SqlArg::Text(owner_id.to_string()),
                SqlArg::Timestamp(lease_expires_at),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
                SqlArg::Text(owner_id.to_string()),
            ],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn renew_discovery_sync_lease(
        &self,
        scope_key: &str,
        owner_id: &str,
        lease_expires_at: DateTime<Utc>,
        now: DateTime<Utc>,
    ) -> AppResult<bool> {
        let rows = SqlRuntime::execute_write(
            &self.datastore,
            "renew_discovery_sync_lease",
            "UPDATE discovery_sync_state
             SET lease_expires_at = {}, updated_at = {}
             WHERE scope_key = {} AND lease_owner_id = {}",
            vec![
                SqlArg::Timestamp(lease_expires_at),
                SqlArg::Timestamp(now),
                SqlArg::Text(scope_key.to_string()),
                SqlArg::Text(owner_id.to_string()),
            ],
        )
        .await?;
        Ok(rows > 0)
    }

    async fn release_discovery_sync_lease(
        &self,
        scope_key: &str,
        owner_id: &str,
        now: DateTime<Utc>,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "release_discovery_sync_lease",
            "UPDATE discovery_sync_state
             SET lease_owner_id = NULL, lease_expires_at = NULL, updated_at = {}
             WHERE scope_key = {} AND lease_owner_id = {}",
            vec![
                SqlArg::Timestamp(now),
                SqlArg::Text(scope_key.to_string()),
                SqlArg::Text(owner_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn get_discovery_sync_run(&self, id: &str) -> AppResult<Option<DiscoverySyncRunRecord>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT {DISCOVERY_SYNC_RUN_COLUMNS} FROM discovery_sync_runs WHERE id = {{}}"
            ),
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        row.as_ref().map(sync_run_from_row).transpose()
    }

    async fn list_recent_discovery_sync_runs(
        &self,
        limit: i64,
    ) -> AppResult<Vec<DiscoverySyncRunRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {DISCOVERY_SYNC_RUN_COLUMNS}
                 FROM discovery_sync_runs
                 ORDER BY COALESCE(completed_at, started_at, updated_at, created_at) DESC,
                          created_at DESC
                 LIMIT {{}}"
            ),
            &[SqlArg::I64(limit.clamp(1, 100))],
        )
        .await?;
        rows.iter().map(sync_run_from_row).collect()
    }

    async fn list_unacked_discovery_context_snapshot_runs(
        &self,
        limit: i64,
    ) -> AppResult<Vec<DiscoverySyncRunRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {DISCOVERY_SYNC_RUN_COLUMNS}
                 FROM discovery_sync_runs
                 WHERE kind = 'context_snapshot'
                   AND status IN ('complete', 'warning')
                   AND smg_request_id IS NOT NULL
                   AND acknowledged_at IS NULL
                 ORDER BY COALESCE(completed_at, updated_at, created_at) ASC,
                          created_at ASC
                 LIMIT {{}}"
            ),
            &[SqlArg::I64(limit.clamp(1, 100))],
        )
        .await?;
        rows.iter().map(sync_run_from_row).collect()
    }

    async fn upsert_discovery_sync_run(&self, run: &DiscoverySyncRunRecord) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "upsert_discovery_sync_run",
            &upsert_discovery_sync_run_sql(),
            sync_run_args(&self.datastore, run)?,
        )
        .await?;
        Ok(())
    }

    async fn commit_discovery_context_snapshot(
        &self,
        commit: &DiscoveryContextSnapshotCommit,
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        // Own the payload once; share it across SQLite busy-retries via Arc so the
        // retryable `Fn` closure does a cheap refcount bump instead of a whole-snapshot
        // deep clone on every attempt.
        let commit = std::sync::Arc::new(commit.clone());
        let content_ratings =
            changed_discovery_content_ratings(&datastore, &commit.items, &commit.run.language)
                .await?;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "commit_discovery_context_snapshot",
            move |tx| {
                let datastore = datastore.clone();
                let commit = std::sync::Arc::clone(&commit);
                let content_ratings = std::sync::Arc::clone(&content_ratings);
                Box::pin(async move {
                    upsert_sync_run_tx(tx, &datastore, &commit.run).await?;
                    upsert_sync_state_tx(tx, &commit.state).await?;
                    guard_discovery_presentation_tx(tx, &commit.run).await?;
                    delete_for_run_tx(tx, "discovery_submitted_subjects", &commit.run.id).await?;
                    delete_item_children_for_run_tx(tx, &commit.run.id).await?;
                    delete_for_run_tx(tx, "discovery_items", &commit.run.id).await?;
                    delete_for_run_tx(tx, "discovery_facets", &commit.run.id).await?;

                    for subject in &commit.submitted_subjects {
                        insert_submitted_subject_tx(tx, &datastore, subject).await?;
                    }
                    for item in &commit.items {
                        insert_item_tx(tx, &datastore, item, &commit.run.language).await?;
                    }
                    write_discovery_content_ratings_tx(tx, &content_ratings).await?;
                    insert_item_rank_blobs_tx(tx, &commit.items).await?;
                    delete_stale_discovery_title_children_tx(
                        tx,
                        &commit.run.id,
                        &commit.items,
                        &commit.run.language,
                        true,
                    )
                    .await?;
                    let facet_rows: Vec<Vec<SqlArg>> =
                        commit.facets.iter().map(facet_row).collect();
                    SqlRuntime::execute_batch_insert(
                        tx,
                        &insert_into_prefix("discovery_facets", FACET_COLUMNS),
                        FACET_COLUMNS.len(),
                        facet_rows,
                        "",
                    )
                    .await?;
                    if let Some(sequence) = commit.clear_pending_through_sequence {
                        clear_pending_discovery_context_changes_tx(
                            tx,
                            &commit.state.scope_key,
                            sequence,
                        )
                        .await?;
                    }

                    enforce_discovery_indexed_title_limit_tx(tx, &commit.state.scope_key).await?;

                    Ok(())
                })
            },
        )
        .await
    }

    async fn commit_discovery_context_incremental(
        &self,
        commit: &DiscoveryContextIncrementalCommit,
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        let mut commit = commit.clone();
        keep_measured_closeness(&datastore, &commit.run, &mut commit.items).await?;
        // Arc-share the payload across SQLite busy-retries.
        let commit = std::sync::Arc::new(commit);
        let content_ratings =
            changed_discovery_content_ratings(&datastore, &commit.items, &commit.run.language)
                .await?;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "commit_discovery_context_incremental",
            move |tx| {
                let datastore = datastore.clone();
                let commit = std::sync::Arc::clone(&commit);
                let content_ratings = std::sync::Arc::clone(&content_ratings);
                Box::pin(async move {
                    upsert_sync_run_tx(tx, &datastore, &commit.run).await?;
                    upsert_sync_state_tx(tx, &commit.state).await?;
                    guard_discovery_presentation_tx(tx, &commit.run).await?;
                    delete_item_children_for_run_tx(tx, &commit.run.id).await?;
                    delete_for_run_tx(tx, "discovery_items", &commit.run.id).await?;
                    tombstone_discovery_items_tx(
                        tx,
                        commit.run.base_generation_id.as_deref(),
                        &commit.tombstone_target_keys,
                        &commit.run.id,
                        commit.run.completed_at.unwrap_or(commit.run.updated_at),
                    )
                    .await?;
                    for item in &commit.items {
                        insert_item_tx(tx, &datastore, item, &commit.run.language).await?;
                    }
                    write_discovery_content_ratings_tx(tx, &content_ratings).await?;
                    insert_item_rank_blobs_tx(tx, &commit.items).await?;
                    delete_stale_discovery_title_children_tx(
                        tx,
                        &commit.run.id,
                        &commit.items,
                        &commit.run.language,
                        true,
                    )
                    .await?;
                    if let Some(sequence) = commit.clear_pending_through_sequence {
                        clear_pending_discovery_context_changes_tx(
                            tx,
                            &commit.state.scope_key,
                            sequence,
                        )
                        .await?;
                    }
                    enforce_discovery_indexed_title_limit_tx(tx, &commit.state.scope_key).await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn commit_discovery_public_feed(
        &self,
        commit: &DiscoveryPublicFeedCommit,
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        // Arc-share the payload across SQLite busy-retries.
        let commit = std::sync::Arc::new(commit.clone());
        let content_ratings =
            changed_discovery_content_ratings(&datastore, &commit.items, &commit.run.language)
                .await?;
        SqlRuntime::run_in_transaction(&self.datastore, "commit_discovery_public_feed", move |tx| {
            let datastore = datastore.clone();
            let commit = std::sync::Arc::clone(&commit);
            let content_ratings = std::sync::Arc::clone(&content_ratings);
            Box::pin(async move {
                upsert_sync_run_tx(tx, &datastore, &commit.run)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "upsert_sync_run",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                upsert_sync_state_tx(tx, &commit.state)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "upsert_sync_state",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                guard_discovery_presentation_tx(tx, &commit.run).await?;
                delete_for_run_tx(tx, "discovery_section_items", &commit.run.id)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "delete_section_items",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                delete_for_run_tx(tx, "discovery_sections", &commit.run.id)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "delete_sections",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                delete_item_children_for_run_tx(tx, &commit.run.id)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "delete_item_children",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                delete_for_run_tx(tx, "discovery_items", &commit.run.id)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "delete_items",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                for section in &commit.sections {
                    insert_section_tx(tx, &datastore, section)
                        .await
                        .inspect_err(|error| {
                            tracing::warn!(
                                run_id = %commit.run.id,
                                section_id = %section.section_id,
                                section_type = %section.section_type,
                                error = %error,
                                "failed to persist discovery public-feed section"
                            );
                        })?;
                }
                for item in &commit.items {
                    insert_item_tx(tx, &datastore, item, &commit.run.language)
                        .await
                        .inspect_err(|error| {
                            tracing::warn!(
                                run_id = %commit.run.id,
                                item_id = %item.id,
                                target_key = %item.target_key,
                                target_kind = %item.target_kind,
                                resolved_title_id = ?item.resolved_title_id,
                                section_id = ?item.section_id,
                                error = %error,
                                "failed to persist discovery public-feed item"
                            );
                        })?;
                }
                write_discovery_content_ratings_tx(tx, &content_ratings).await?;
                insert_item_rank_blobs_tx(tx, &commit.items)
                    .await
                    .inspect_err(|error| {
                        log_discovery_public_feed_persistence_failure(
                            "insert_rank_blobs",
                            commit.as_ref(),
                            error,
                        );
                    })?;
                delete_stale_discovery_title_children_tx(
                    tx,
                    &commit.run.id,
                    &commit.items,
                    &commit.run.language,
                    false,
                )
                .await?;
                enforce_discovery_indexed_title_limit_tx(tx, &commit.state.scope_key).await?;
                Ok(())
            })
        })
        .await
    }

    async fn replace_discovery_submitted_subjects(
        &self,
        run_id: &str,
        subjects: &[DiscoverySubmittedSubjectRecord],
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        let run_id = run_id.to_string();
        let subjects = subjects.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "replace_discovery_subjects", move |tx| {
            let datastore = datastore.clone();
            let run_id = run_id.clone();
            let subjects = subjects.clone();
            Box::pin(async move {
                delete_for_run_tx(tx, "discovery_submitted_subjects", &run_id).await?;
                for subject in &subjects {
                    insert_submitted_subject_tx(tx, &datastore, subject).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn list_discovery_submitted_subjects(
        &self,
        run_id: &str,
    ) -> AppResult<Vec<DiscoverySubmittedSubjectRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT run_id, subject_key, title_id, library_id, library_facet, title_kind, display_title,
                    external_ids_json, raw_subject_json
             FROM discovery_submitted_subjects
             WHERE run_id = {}
             ORDER BY subject_key ASC, library_id ASC, title_id ASC",
            &[SqlArg::Text(run_id.to_string())],
        )
        .await?;
        rows.iter().map(submitted_subject_from_row).collect()
    }

    async fn list_discovery_submitted_title_ids(
        &self,
        _run_id: &str,
        _library_ids: &[String],
    ) -> AppResult<Option<Vec<String>>> {
        // TitleStore::list_discovery_affinity_titles joins the run's
        // submitted subjects itself.
        Ok(None)
    }

    async fn list_discovery_submitted_subjects_for_keys(
        &self,
        run_id: &str,
        library_ids: &[String],
        subject_keys: &[String],
    ) -> AppResult<Vec<DiscoverySubmittedSubjectRecord>> {
        if library_ids.is_empty() || subject_keys.is_empty() {
            return Ok(Vec::new());
        }
        let json_values = match self.datastore {
            StoreDatastore::Sqlite { .. } => "SELECT value FROM json_each({})",
            StoreDatastore::Postgres { .. } => {
                "SELECT value FROM jsonb_array_elements_text(CAST({} AS JSONB)) AS values_list(value)"
            }
        };
        // Reads through idx_discovery_submitted_subjects_run_key, one probe
        // per requested key, so the cost follows the keys and not the run.
        let sql = format!(
            "SELECT run_id, subject_key, title_id, library_id, library_facet, title_kind, display_title,
                    external_ids_json, raw_subject_json
             FROM discovery_submitted_subjects
             WHERE run_id = {{}} AND subject_key IN ({json_values}) AND library_id IN ({json_values})
             ORDER BY subject_key ASC, library_id ASC, title_id ASC"
        );
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(run_id.to_string()),
                excluded_identity_keys_arg(subject_keys),
                excluded_identity_keys_arg(library_ids),
            ],
        )
        .await?;
        rows.iter().map(submitted_subject_from_row).collect()
    }

    async fn list_discovery_item_targets(
        &self,
        run_ids: &[String],
    ) -> AppResult<Vec<DiscoveryItemTargetRecord>> {
        if run_ids.is_empty() {
            return Ok(Vec::new());
        }
        // Two branches so each uses its own index; an item counts whether
        // the run wrote it or it carried over into that generation.
        let run_placeholders = placeholders(run_ids.len());
        let sql = format!(
            "SELECT t.target_key AS target_key, t.resolved_title_id AS resolved_title_id
             FROM discovery_items i
             JOIN discovery_titles t ON t.id = i.discovery_title_id
             WHERE i.base_generation_id IN ({run_placeholders})
             UNION
             SELECT t.target_key AS target_key, t.resolved_title_id AS resolved_title_id
             FROM discovery_items i
             JOIN discovery_titles t ON t.id = i.discovery_title_id
             WHERE i.run_id IN ({run_placeholders})"
        );
        let args = run_ids
            .iter()
            .chain(run_ids)
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        let mut targets = rows
            .iter()
            .map(|row| {
                Ok(DiscoveryItemTargetRecord {
                    target_key: row.text("target_key")?,
                    resolved_title_id: row.opt_text("resolved_title_id")?,
                })
            })
            .collect::<AppResult<Vec<_>>>()?;
        targets.sort();
        Ok(targets)
    }

    async fn upsert_pending_discovery_context_change(
        &self,
        change: &DiscoveryPendingContextChangeRecord,
    ) -> AppResult<()> {
        SqlRuntime::execute_write(
            &self.datastore,
            "upsert_pending_discovery_context_change",
            &upsert_pending_context_change_sql(),
            pending_context_change_args(&self.datastore, change)?,
        )
        .await?;
        Ok(())
    }

    async fn get_pending_discovery_context_change(
        &self,
        id: &str,
    ) -> AppResult<Option<DiscoveryPendingContextChangeRecord>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT {PENDING_CONTEXT_CHANGE_COLUMNS}
                 FROM discovery_pending_context_changes
                 WHERE id = {{}}"
            ),
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        row.as_ref()
            .map(pending_context_change_from_row)
            .transpose()
    }

    async fn delete_pending_discovery_context_change(&self, id: &str) -> AppResult<u64> {
        SqlRuntime::execute_write(
            &self.datastore,
            "delete_pending_discovery_context_change",
            "DELETE FROM discovery_pending_context_changes WHERE id = {}",
            vec![SqlArg::Text(id.to_string())],
        )
        .await
    }

    async fn list_all_pending_discovery_context_changes(
        &self,
        scope_key: &str,
    ) -> AppResult<Vec<DiscoveryPendingContextChangeRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {PENDING_CONTEXT_CHANGE_COLUMNS}
                 FROM discovery_pending_context_changes
                 WHERE scope_key = {{}}
                 ORDER BY last_seen_at ASC, id ASC"
            ),
            &[SqlArg::Text(scope_key.to_string())],
        )
        .await?;
        rows.iter().map(pending_context_change_from_row).collect()
    }

    async fn list_pending_discovery_context_changes(
        &self,
        scope_key: &str,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryPendingContextChangeRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {PENDING_CONTEXT_CHANGE_COLUMNS}
                 FROM discovery_pending_context_changes
                 WHERE scope_key = {{}}
                 ORDER BY last_seen_at ASC, id ASC
                 LIMIT {{}}"
            ),
            &[SqlArg::Text(scope_key.to_string()), SqlArg::I64(limit)],
        )
        .await?;
        rows.iter().map(pending_context_change_from_row).collect()
    }

    async fn count_pending_discovery_context_changes(&self, scope_key: &str) -> AppResult<i64> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT COUNT(*) AS pending_count FROM discovery_pending_context_changes WHERE scope_key = {}",
            &[SqlArg::Text(scope_key.to_string())],
        )
        .await?;

        row.as_ref().map_or(Ok(0), |row| row.i64("pending_count"))
    }

    async fn clear_pending_discovery_context_changes_through_sequence(
        &self,
        scope_key: &str,
        last_seen_sequence: i64,
    ) -> AppResult<u64> {
        SqlRuntime::execute_write(
            &self.datastore,
            "clear_pending_discovery_context_changes_through_sequence",
            "DELETE FROM discovery_pending_context_changes
             WHERE scope_key = {}
               AND last_seen_sequence IS NOT NULL
               AND last_seen_sequence <= {}",
            vec![
                SqlArg::Text(scope_key.to_string()),
                SqlArg::I64(last_seen_sequence),
            ],
        )
        .await
    }

    async fn replace_discovery_sections(
        &self,
        run_id: &str,
        sections: &[DiscoverySectionRecord],
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        let run_id = run_id.to_string();
        let sections = sections.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "replace_discovery_sections", move |tx| {
            let datastore = datastore.clone();
            let run_id = run_id.clone();
            let sections = sections.clone();
            Box::pin(async move {
                delete_for_run_tx(tx, "discovery_section_items", &run_id).await?;
                delete_for_run_tx(tx, "discovery_sections", &run_id).await?;
                for section in &sections {
                    insert_section_tx(tx, &datastore, section).await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn replace_discovery_items(
        &self,
        run_id: &str,
        items: &[DiscoveryItemRecord],
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        let language = discovery_run_language(&self.datastore, run_id)
            .await?
            .unwrap_or_else(|| "eng".to_string());
        let run_id = run_id.to_string();
        let items = items.to_vec();
        let content_ratings =
            changed_discovery_content_ratings(&datastore, &items, &language).await?;
        SqlRuntime::run_in_transaction(&self.datastore, "replace_discovery_items", move |tx| {
            let content_ratings = std::sync::Arc::clone(&content_ratings);
            let datastore = datastore.clone();
            let language = language.clone();
            let run_id = run_id.clone();
            let items = items.clone();
            Box::pin(async move {
                delete_item_children_for_run_tx(tx, &run_id).await?;
                delete_for_run_tx(tx, "discovery_items", &run_id).await?;
                for item in &items {
                    insert_item_tx(tx, &datastore, item, &language).await?;
                }
                write_discovery_content_ratings_tx(tx, &content_ratings).await?;
                insert_item_rank_blobs_tx(tx, &items).await?;
                Ok(())
            })
        })
        .await
    }

    async fn replace_discovery_facets(
        &self,
        run_id: &str,
        facets: &[DiscoveryFacetRecord],
    ) -> AppResult<()> {
        let run_id = run_id.to_string();
        let facets = facets.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "replace_discovery_facets", move |tx| {
            let run_id = run_id.clone();
            let facets = facets.clone();
            Box::pin(async move {
                delete_for_run_tx(tx, "discovery_facets", &run_id).await?;
                let facet_rows: Vec<Vec<SqlArg>> = facets.iter().map(facet_row).collect();
                SqlRuntime::execute_batch_insert(
                    tx,
                    &insert_into_prefix("discovery_facets", FACET_COLUMNS),
                    FACET_COLUMNS.len(),
                    facet_rows,
                    "",
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn list_discovery_sections(
        &self,
        run_id: &str,
        surface: Option<&str>,
    ) -> AppResult<Vec<DiscoverySectionRecord>> {
        let mut args = vec![SqlArg::Text(run_id.to_string())];
        let surface_clause = if let Some(surface) = surface {
            args.push(SqlArg::Text(surface.to_string()));
            " AND surface = {}"
        } else {
            ""
        };
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {}
                 FROM discovery_sections
                 WHERE run_id = {{}}{surface_clause}
                 ORDER BY sort_index ASC, section_id ASC",
                SECTION_COLUMNS.join(", ")
            ),
            &args,
        )
        .await?;
        rows.iter().map(section_from_row).collect()
    }

    async fn list_public_discovery_section_items(
        &self,
        run_id: &str,
        section_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit_per_section: i64,
    ) -> AppResult<Vec<DiscoveryHomeSectionCandidatesRecord>> {
        let sections = self.list_discovery_sections(run_id, Some("public")).await?;
        self.list_public_discovery_section_items_in(
            run_id,
            &sections,
            section_ids,
            allowed_media_kinds,
            include_unresolved,
            excluded_identity_keys,
            filters,
            limit_per_section,
        )
        .await
    }

    async fn list_public_discovery_section_items_in(
        &self,
        run_id: &str,
        public_sections: &[DiscoverySectionRecord],
        section_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit_per_section: i64,
    ) -> AppResult<Vec<DiscoveryHomeSectionCandidatesRecord>> {
        let mut sections = public_sections.to_vec();
        if !section_ids.is_empty() {
            sections.retain(|section| section_ids.contains(&section.section_id));
        }
        if sections.is_empty() {
            return Ok(Vec::new());
        }
        let rows = fetch_public_section_item_rows(
            &self.datastore,
            run_id,
            section_ids,
            allowed_media_kinds,
            include_unresolved,
            excluded_identity_keys,
            filters,
            limit_per_section.clamp(1, 2_500),
        )
        .await?;
        section_candidates_from_rows(&self.datastore, sections, rows).await
    }

    async fn list_personalized_discovery_home_items(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        include_owned: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryHomeCandidate>> {
        fetch_personalized_home_candidates(
            &self.datastore,
            run_id,
            readable_library_ids,
            allowed_media_kinds,
            include_unresolved,
            include_owned,
            excluded_identity_keys,
            filters,
            None,
            limit.clamp(1, 5_000),
        )
        .await
    }

    async fn list_personalized_complete_collection_items(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        excluded_identity_keys: &[String],
        filters: &DiscoveryHomeFilters,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryHomeCandidate>> {
        fetch_personalized_home_candidates(
            &self.datastore,
            run_id,
            readable_library_ids,
            allowed_media_kinds,
            include_unresolved,
            false,
            excluded_identity_keys,
            filters,
            Some(PersonalizedItemSubset::CompleteCollection),
            limit.clamp(1, 2_000),
        )
        .await
    }

    async fn list_personalized_discovery_facets(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        leave_out_adult: bool,
    ) -> AppResult<Vec<DiscoveryFacetRecord>> {
        fetch_personalized_facets(
            &self.datastore,
            run_id,
            readable_library_ids,
            allowed_media_kinds,
            include_unresolved,
            leave_out_adult,
        )
        .await
    }

    async fn list_discovery_home_top_rated_items(
        &self,
        public_run_id: Option<&str>,
        context_run_id: Option<&str>,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        owned_library_ids: &[String],
        excluded_identity_keys: &[String],
        include_unresolved: bool,
        filters: &DiscoveryHomeFilters,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryHomeCandidate>> {
        fetch_discovery_home_top_rated_candidates(
            &self.datastore,
            public_run_id,
            context_run_id,
            readable_library_ids,
            allowed_media_kinds,
            owned_library_ids,
            excluded_identity_keys,
            include_unresolved,
            filters,
            limit.clamp(1, 5_000),
        )
        .await
    }

    async fn hydrate_discovery_home_candidates(
        &self,
        candidates: &mut [DiscoveryHomeCandidate],
    ) -> AppResult<()> {
        hydrate_discovery_home_candidates(&self.datastore, candidates).await
    }

    async fn hydrate_discovery_home_hero(
        &self,
        candidate: &mut DiscoveryHomeCandidate,
    ) -> AppResult<()> {
        hydrate_discovery_home_hero(&self.datastore, candidate).await
    }

    async fn list_discovery_home_filter_options(
        &self,
        public_run_id: Option<&str>,
        context_run_id: Option<&str>,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        leave_out_adult: bool,
    ) -> AppResult<DiscoveryHomeFilterOptions> {
        fetch_discovery_home_filter_options(
            &self.datastore,
            public_run_id,
            context_run_id,
            readable_library_ids,
            allowed_media_kinds,
            include_unresolved,
            leave_out_adult,
        )
        .await
    }

    async fn list_discovery_value_options(
        &self,
        public_run_id: Option<&str>,
        context_run_id: Option<&str>,
        readable_library_ids: &[String],
        allowed_media_kinds: &[String],
        include_unresolved: bool,
        leave_out_adult: bool,
        field: DiscoveryValueField,
        limit: usize,
    ) -> AppResult<Vec<String>> {
        if allowed_media_kinds.is_empty() {
            return Ok(Vec::new());
        }
        let mut args = Vec::new();
        let branches = discovery_filter_option_title_branches(
            public_run_id,
            context_run_id,
            readable_library_ids,
            allowed_media_kinds,
            include_unresolved,
            leave_out_adult,
            &mut args,
        );
        if branches.is_empty() {
            return Ok(Vec::new());
        }
        let sql =
            super::condition_sql::value_options_sql(field, &branches.join("\nUNION\n"), limit);
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await?;
        rows.iter().map(|row| row.text("value")).collect()
    }

    async fn hydrate_catalog_discovery_items(
        &self,
        items: &mut [DiscoveryItemRecord],
    ) -> AppResult<()> {
        if items.is_empty() {
            return Ok(());
        }
        let started_at = Instant::now();
        let ids = items.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
        let rows = fetch_child_rows(
            &self.datastore,
            &format!(
                "SELECT {} FROM discovery_items i
                 JOIN discovery_titles t ON t.id = i.discovery_title_id
                 WHERE i.id IN ({{}})",
                discovery_item_projection(&self.datastore, "i", "t"),
            ),
            &ids,
        )
        .await?;
        let mut hydrated = rows
            .iter()
            .map(item_from_row)
            .collect::<AppResult<Vec<_>>>()?;
        let title_ids = discovery_title_ids_from_rows(&rows)?;
        hydrate_discovery_items(&self.datastore, &mut hydrated, &title_ids).await?;
        let mut by_id = hydrated
            .into_iter()
            .map(|item| (item.id.clone(), item))
            .collect::<HashMap<_, _>>();
        for item in items.iter_mut() {
            let replacement = by_id.remove(&item.id).ok_or_else(|| {
                AppError::Repository("selected discovery card disappeared during hydration".into())
            })?;
            if replacement.target_key != item.target_key {
                return Err(AppError::Repository(
                    "selected discovery card changed identity during hydration".into(),
                ));
            }
            *item = replacement;
        }
        debug!(
            operation = "catalog_discovery",
            stage = "selected_hydration",
            selected_item_count = items.len(),
            elapsed_ms = started_at.elapsed().as_millis(),
            "catalog discovery selected cards hydrated"
        );
        Ok(())
    }

    async fn list_catalog_public_discovery_items(
        &self,
        run_id: &str,
        owned_library_ids: &[String],
        excluded_identity_keys: &[String],
        media_kind: &str,
        include_unresolved: bool,
        leave_out_adult: bool,
        limit: i64,
    ) -> AppResult<CatalogDiscoveryCandidatesRecord> {
        fetch_catalog_public_items(
            &self.datastore,
            run_id,
            owned_library_ids,
            excluded_identity_keys,
            media_kind,
            include_unresolved,
            leave_out_adult,
            limit.clamp(1, 1_000),
        )
        .await
    }

    async fn list_catalog_public_discovery_sections(
        &self,
        run_id: &str,
        owned_library_ids: &[String],
        excluded_identity_keys: &[String],
        media_kind: &str,
        include_unresolved: bool,
        leave_out_adult: bool,
        limit_per_section: i64,
    ) -> AppResult<Vec<CatalogDiscoverySectionCandidatesRecord>> {
        fetch_catalog_public_sections(
            &self.datastore,
            run_id,
            owned_library_ids,
            excluded_identity_keys,
            media_kind,
            include_unresolved,
            leave_out_adult,
            limit_per_section.clamp(1, 1_000),
        )
        .await
    }

    async fn list_catalog_personalized_discovery_items(
        &self,
        run_id: &str,
        readable_library_ids: &[String],
        excluded_identity_keys: &[String],
        media_kind: &str,
        include_unresolved: bool,
        leave_out_adult: bool,
        limit: i64,
    ) -> AppResult<CatalogDiscoveryCandidatesRecord> {
        fetch_catalog_personalized_items(
            &self.datastore,
            run_id,
            readable_library_ids,
            excluded_identity_keys,
            media_kind,
            include_unresolved,
            leave_out_adult,
            limit.clamp(1, 1_000),
        )
        .await
    }

    async fn query_discovery_items(
        &self,
        query: &DiscoveryItemsStorageQuery,
    ) -> AppResult<DiscoveryItemsPageRecord> {
        query_discovery_items_page(&self.datastore, query).await
    }

    async fn discovery_item_rank_components(
        &self,
        item_id: &str,
    ) -> AppResult<Vec<DiscoveryRankComponent>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            // The size bound is checked in SQL so an oversized value is never
            // read into memory.
            &format!(
                "SELECT CASE WHEN LENGTH(components) <= {max} THEN components END AS components
                 FROM discovery_item_rank_blobs
                 WHERE item_id = {{}}",
                max = MAX_BLOB_BYTES
            ),
            &[SqlArg::Text(item_id.to_string())],
        )
        .await?;
        let Some(row) = rows.first() else {
            return Ok(Vec::new());
        };
        // A value over the bound comes back as NULL.
        let read = match row.opt_bytes("components")? {
            Some(blob) => decode_rank_blob(&blob),
            None => Err(RankBlobError::TooLarge),
        };
        Ok(components_or_none(item_id, read))
    }

    async fn query_discovery_items_uncounted(
        &self,
        query: &DiscoveryItemsStorageQuery,
    ) -> AppResult<Vec<DiscoveryItemRecord>> {
        let Some(sql) = build_discovery_items_sql(&self.datastore, query) else {
            return Ok(Vec::new());
        };
        let (page_sql, page_args) = discovery_items_page_sql(&self.datastore, query, sql);
        fetch_items_with_sql(&self.datastore, &page_sql, &page_args).await
    }

    async fn query_discovery_item_identity_keys(
        &self,
        query: &DiscoveryItemsStorageQuery,
    ) -> AppResult<Vec<String>> {
        let Some(sql) = build_discovery_items_sql(&self.datastore, query) else {
            return Ok(Vec::new());
        };
        let (page_sql, page_args) = discovery_items_page_sql(&self.datastore, query, sql);
        // The page's rows, unhydrated: the identity key reads only the row.
        SqlRuntime::fetch_all(self.datastore.read_exec(), &page_sql, &page_args)
            .await?
            .iter()
            .map(|row| {
                let item = item_from_row(row)?;
                Ok(if item.target_key.trim().is_empty() {
                    item.id
                } else {
                    item.target_key
                })
            })
            .collect()
    }

    async fn count_discovery_browse_labels(
        &self,
        query: &DiscoveryItemsStorageQuery,
        labels: &[(String, String)],
    ) -> AppResult<Vec<i64>> {
        if labels.is_empty() {
            return Ok(Vec::new());
        }
        let Some(mut sql) = build_discovery_items_sql(&self.datastore, query) else {
            return Ok(vec![0; labels.len()]);
        };
        let mut label_rows = Vec::new();
        for (index, (kind, label)) in labels.iter().enumerate() {
            for value in canonical_facet_filter_values(kind, std::slice::from_ref(label)) {
                label_rows.push("(CAST({} AS BIGINT), CAST({} AS TEXT), CAST({} AS TEXT))");
                sql.args.push(SqlArg::I64(index as i64));
                sql.args
                    .push(SqlArg::Text(kind.trim().to_ascii_lowercase()));
                sql.args.push(SqlArg::Text(value));
            }
        }
        if label_rows.is_empty() {
            return Ok(vec![0; labels.len()]);
        }
        // The pool is built once; each item's tags are then matched to the
        // labels by key and by name as two equality joins instead of one OR,
        // and an item counts once per label however many of its tags match.
        // SQLite's CROSS JOIN keeps that join order.
        let join = match &self.datastore {
            StoreDatastore::Sqlite { .. } => "CROSS JOIN",
            StoreDatastore::Postgres { .. } => "JOIN",
        };
        let matches = |tag_column: &str| {
            format!(
                "SELECT pool.id, labels.label_index
                 FROM pool
                 {join} discovery_title_metadata_tags tag
                     ON tag.discovery_title_id = pool.discovery_title_id
                 {join} requested_labels labels ON labels.category = LOWER(tag.category)
                     AND labels.value = LOWER(tag.{tag_column})"
            )
        };
        let statement = format!(
            "{}, pool AS MATERIALIZED (
                 SELECT id, discovery_title_id FROM deduped WHERE identity_rank = 1
             ),
             requested_labels(label_index, category, value) AS (VALUES {})
             SELECT matched.label_index, COUNT(DISTINCT matched.id) AS item_count
             FROM ({} UNION ALL {}) matched
             GROUP BY matched.label_index",
            sql.cte_sql,
            label_rows.join(", "),
            matches("tag_key"),
            matches("name"),
        );
        let rows = SqlRuntime::fetch_all(self.datastore.read_exec(), &statement, &sql.args).await?;
        let mut counts = vec![0; labels.len()];
        for row in rows {
            counts[row.i64("label_index")? as usize] = row.i64("item_count")?;
        }
        Ok(counts)
    }

    async fn replace_title_more_like_this_items(
        &self,
        title_id: &str,
        language: &str,
        items: &[DiscoveryItemRecord],
    ) -> AppResult<()> {
        let datastore = self.datastore.clone();
        let title_id = title_id.to_string();
        let language = normalize_discovery_language(language);
        let mut items = items
            .iter()
            .take(TITLE_RECOMMENDATION_CARD_LIMIT)
            .cloned()
            .collect::<Vec<_>>();
        enrich_recommendation_items_from_normalized(&datastore, &language, &mut items).await?;
        let content_ratings =
            changed_discovery_content_ratings(&datastore, &items, &language).await?;
        let items = std::sync::Arc::new(items);
        let card_payloads = std::sync::Arc::new(
            encode_title_recommendation_cards(std::sync::Arc::clone(&items)).await?,
        );
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_title_more_like_this_items",
            move |tx| {
                let title_id = title_id.clone();
                let language = language.clone();
                let items = std::sync::Arc::clone(&items);
                let card_payloads = std::sync::Arc::clone(&card_payloads);
                let content_ratings = std::sync::Arc::clone(&content_ratings);
                Box::pin(async move {
                    // Only the cards this title referenced a moment ago can be
                    // orphaned by this refresh: nothing else loses a reference
                    // here, and every card the inserts below touch gains one.
                    // Bounding the sweep to that set keeps the refresh O(k) in
                    // this title's rows instead of O(catalog) — a full-table
                    // anti-join per hydrated title is quadratic over a scan.
                    let previous_card_ids =
                        list_title_more_like_this_card_ids_tx(tx, &title_id).await?;
                    delete_title_more_like_this_items_tx(tx, &title_id).await?;
                    // Which discovery titles already exist is asked once for the
                    // whole batch instead of once per item. The loop only ever
                    // updates rows it finds, and never inserts a discovery title,
                    // so no iteration can change the answer for a later one --
                    // the membership this reads up front is the membership each
                    // per-item probe would have read. Every statement here is
                    // held under the single-writer gate, so the 23 probes this
                    // drops come straight off the window the refresh holds it.
                    let discovery_title_ids = items
                        .iter()
                        .map(|item| {
                            discovery_title_id_for(
                                &discovery_title_target_key_norm(item),
                                &normalize_discovery_language(&language),
                            )
                        })
                        .collect::<Vec<_>>();
                    let existing_discovery_title_ids =
                        existing_discovery_title_ids_tx(tx, &discovery_title_ids).await?;
                    for ((item, card_payload), discovery_title_id) in items
                        .iter()
                        .zip(card_payloads.iter())
                        .zip(&discovery_title_ids)
                    {
                        insert_title_more_like_this_item_tx(
                            tx,
                            &title_id,
                            item,
                            card_payload,
                            &language,
                            discovery_title_id,
                            existing_discovery_title_ids.contains(discovery_title_id),
                        )
                        .await?;
                    }
                    // A recommendation without a discovery title of its own
                    // keeps its ratings in the card alone.
                    let content_ratings = content_ratings
                        .iter()
                        .filter(|(id, _)| existing_discovery_title_ids.contains(id))
                        .map(|(id, ratings)| (id.clone(), ratings.as_slice()))
                        .collect::<Vec<_>>();
                    write_content_ratings_tx(tx, &DISCOVERY_CONTENT_RATINGS, &content_ratings)
                        .await?;
                    let deleted_card_ids =
                        delete_orphan_title_recommendation_cards_for_ids_tx(tx, &previous_card_ids)
                            .await?;
                    // A discovery title only becomes unreferenced when a card
                    // that was holding it alive just went away.
                    delete_unreferenced_discovery_titles_for_ids_tx(tx, &deleted_card_ids).await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_title_more_like_this_items(
        &self,
        title_id: &str,
        limit: i64,
    ) -> AppResult<Vec<DiscoveryItemRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT m.source_title_id, m.discovery_title_id, m.sort_index, m.rank_score,
                    m.best_source, m.source_count, m.edge_count, m.relation_count,
                    m.source_subject_count, m.created_at, m.updated_at,
                    c.payload_version, c.payload_blob
                 FROM title_more_like_this_items m
                 JOIN title_recommendation_cards c
                   ON c.discovery_title_id = m.discovery_title_id
                 WHERE m.source_title_id = {}
                 ORDER BY m.sort_index ASC,
                          COALESCE(m.rank_score, 0) DESC,
                          m.discovery_title_id ASC
                 LIMIT {}",
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::I64(limit.clamp(0, 100)),
            ],
        )
        .await?;
        let needs_legacy = rows
            .iter()
            .any(|row| row.opt_bytes("payload_blob").ok().flatten().is_none());
        let mut legacy_by_item_id = if needs_legacy {
            legacy_title_more_like_this_items(&self.datastore, title_id, limit)
                .await?
                .into_iter()
                .map(|item| (item.id.clone(), item))
                .collect::<HashMap<_, _>>()
        } else {
            HashMap::new()
        };

        let mut items = Vec::with_capacity(rows.len());
        for row in &rows {
            let item_id = format!(
                "{}:more-like-this:{}",
                row.text("source_title_id")?,
                row.text("discovery_title_id")?
            );
            let item =
                recommendation_item_from_row(row)?.or_else(|| legacy_by_item_id.remove(&item_id));
            if let Some(item) = item.filter(recommendation_item_is_displayable) {
                items.push(item);
            }
        }
        Ok(items)
    }

    async fn list_discovery_items_for_generation(
        &self,
        base_generation_id: &str,
    ) -> AppResult<Vec<DiscoveryItemRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &format!(
                "SELECT {}
                 FROM discovery_items i
                 JOIN discovery_titles t
                   ON t.id = i.discovery_title_id
                 WHERE i.base_generation_id = {{}}
                   AND i.tombstoned_at IS NULL
                 ORDER BY COALESCE(i.section_id, '') ASC,
                          i.sort_index ASC,
                          i.id ASC",
                discovery_item_projection(&self.datastore, "i", "t")
            ),
            &[SqlArg::Text(base_generation_id.to_string())],
        )
        .await?;
        let mut items = rows
            .iter()
            .map(item_from_row)
            .collect::<AppResult<Vec<_>>>()?;
        let title_ids = discovery_title_ids_from_rows(&rows)?;
        hydrate_discovery_items(&self.datastore, &mut items, &title_ids).await?;
        Ok(items)
    }

    async fn list_discovery_facets(&self, run_id: &str) -> AppResult<Vec<DiscoveryFacetRecord>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT run_id, facet_name, facet_value, smg_count, local_count
             FROM discovery_facets
             WHERE run_id = {}
             ORDER BY facet_name ASC, facet_value ASC",
            &[SqlArg::Text(run_id.to_string())],
        )
        .await?;
        rows.iter().map(facet_from_row).collect()
    }

    async fn record_failed_library_graph_run(&self, run: &LibraryGraphRunRecord) -> AppResult<()> {
        super::library_graph::record_failed_library_graph_run(&self.datastore, run).await
    }

    async fn commit_library_graph(&self, snapshot: &LibraryGraphSnapshotRecord) -> AppResult<()> {
        super::library_graph::commit_library_graph(&self.datastore, snapshot).await
    }

    async fn get_latest_library_graph(
        &self,
        facet: &str,
    ) -> AppResult<Option<LibraryGraphSnapshotRecord>> {
        super::library_graph::get_latest_library_graph(&self.datastore, facet).await
    }

    async fn get_latest_library_graph_generated_at(
        &self,
        facet: &str,
    ) -> AppResult<Option<Option<String>>> {
        super::library_graph::get_latest_library_graph_generated_at(&self.datastore, facet).await
    }

    async fn get_latest_library_graph_run(
        &self,
        facet: &str,
    ) -> AppResult<Option<LibraryGraphRunRecord>> {
        super::library_graph::get_latest_library_graph_run(&self.datastore, facet).await
    }

    async fn has_complete_library_graph(&self, facet: &str) -> AppResult<bool> {
        super::library_graph::has_complete_library_graph(&self.datastore, facet).await
    }

    async fn delete_library_graph_runs(&self, facet: &str) -> AppResult<()> {
        super::library_graph::delete_library_graph_runs(&self.datastore, facet).await
    }

    async fn get_discovery_neighbor_cache(
        &self,
        target_key: &str,
        language: &str,
    ) -> AppResult<Option<DiscoveryNeighborCacheRecord>> {
        let language = normalize_discovery_language(language);
        let Some(row) = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT payload_version, payload_blob, fetched_at
               FROM discovery_neighbor_cache
              WHERE target_key = {} AND language = {}",
            &[
                SqlArg::Text(target_key.to_string()),
                SqlArg::Text(language.clone()),
            ],
        )
        .await?
        else {
            return Ok(None);
        };
        // An entry this build cannot read is a miss, not an error: the next
        // fetch overwrites it.
        if row.i32("payload_version")? != TITLE_RECOMMENDATION_PAYLOAD_VERSION {
            return Ok(None);
        }
        let Some(payload_blob) = row.opt_bytes("payload_blob")? else {
            return Ok(None);
        };
        let payload =
            match decode_compressed_json::<StoredDiscoveryNeighborCachePayload>(&payload_blob) {
                Ok(payload) => DiscoveryNeighborCachePayload::from(payload),
                Err(error) => {
                    tracing::warn!(
                        target_key,
                        error = %error,
                        "skipping invalid discovery neighbor cache payload"
                    );
                    return Ok(None);
                }
            };
        Ok(Some(DiscoveryNeighborCacheRecord {
            target_key: target_key.to_string(),
            language,
            items: payload
                .items
                .into_iter()
                .filter(|cached| recommendation_item_is_displayable(&cached.item))
                .map(|cached| DiscoveryNeighborItemRecord {
                    item: cached.item,
                    group_id: cached.group_id,
                })
                .collect(),
            groups: payload.groups,
            fetched_at: row.timestamp("fetched_at")?,
            regroup_attempted: payload.regroup_attempted,
        }))
    }

    async fn replace_discovery_neighbor_cache(
        &self,
        record: &DiscoveryNeighborCacheRecord,
        expire_before: DateTime<Utc>,
    ) -> AppResult<()> {
        let language = normalize_discovery_language(&record.language);
        let kept = record
            .items
            .iter()
            .take(TITLE_RECOMMENDATION_CARD_LIMIT)
            .collect::<Vec<_>>();
        let mut items = kept
            .iter()
            .map(|neighbor| neighbor.item.clone())
            .collect::<Vec<_>>();
        enrich_recommendation_items_from_normalized(&self.datastore, &language, &mut items).await?;
        let payload = DiscoveryNeighborCachePayload {
            items: items
                .into_iter()
                .zip(kept)
                .map(|(item, neighbor)| DiscoveryNeighborCacheItem {
                    item,
                    group_id: neighbor.group_id,
                })
                .collect(),
            groups: record.groups.clone(),
            regroup_attempted: record.regroup_attempted,
        };
        let payload_blob = encode_compressed_json(&payload)?;
        let target_key = record.target_key.clone();
        let fetched_at = record.fetched_at;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "replace_discovery_neighbor_cache",
            move |tx| {
                let target_key = target_key.clone();
                let language = language.clone();
                let payload_blob = payload_blob.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM discovery_neighbor_cache WHERE fetched_at < {}",
                        &[SqlArg::Timestamp(expire_before)],
                    )
                    .await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO discovery_neighbor_cache
                            (target_key, language, payload_version, payload_blob, fetched_at)
                         VALUES ({}, {}, {}, {}, {})
                         ON CONFLICT(target_key, language) DO UPDATE SET
                            payload_version = excluded.payload_version,
                            payload_blob = excluded.payload_blob,
                            fetched_at = excluded.fetched_at",
                        &[
                            SqlArg::Text(target_key),
                            SqlArg::Text(language),
                            SqlArg::I32(TITLE_RECOMMENDATION_PAYLOAD_VERSION),
                            SqlArg::OptBytes(Some(payload_blob)),
                            SqlArg::Timestamp(fetched_at),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn prune_discovery_history(
        &self,
        scope_key: &str,
        retain_successful_per_kind: usize,
        diagnostic_cutoff: DateTime<Utc>,
    ) -> AppResult<DiscoveryPruneReport> {
        backfill_title_recommendation_cards(&self.datastore).await?;
        // Prune runs from the housekeeping job, NOT under the
        // discovery sync lease, so it can race a concurrent commit. The whole
        // candidate read + keep-set decision + delete loop now runs inside one
        // transaction. On SQLite `run_in_transaction` holds the app-wide writer
        // gate, so prune and every commit_discovery_* are strictly mutually
        // exclusive — the prune<->commit race cannot occur. On Postgres the
        // generation pointers are read inside the same transaction as the
        // deletes, and every active/inflight generation id is always added to
        // keep_ids, so an atomic generation swap is never torn: a run that is (or
        // becomes) the active generation is retained. Atomicity also means a
        // failed prune leaves history untouched instead of half-deleted.
        let scope_key = scope_key.to_string();
        let runs_deleted =
            SqlRuntime::run_in_transaction(&self.datastore, "prune_discovery_history", move |tx| {
                let scope_key = scope_key.clone();
                Box::pin(async move {
                    let rows = SqlRuntime::fetch_all(
                        SqlExec::Tx(tx),
                        "SELECT id, kind, status, base_generation_id, updated_at
                         FROM discovery_sync_runs
                         ORDER BY updated_at DESC, id DESC",
                        &[],
                    )
                    .await?;
                    let candidates = rows
                        .iter()
                        .map(discovery_run_prune_candidate_from_row)
                        .collect::<AppResult<Vec<_>>>()?;

                    // Read the live generation pointers inside the transaction so
                    // the keep-set reflects the freshest committed swap.
                    let state_row = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT last_success_generation_id,
                                last_public_feed_generation_id,
                                inflight_context_snapshot_run_id
                         FROM discovery_sync_state
                         WHERE scope_key = {}",
                        &[SqlArg::Text(scope_key.clone())],
                    )
                    .await?;

                    let mut keep_ids = HashSet::new();
                    let mut active_context_generation_id: Option<String> = None;
                    if let Some(row) = &state_row {
                        let last_success = row.opt_text("last_success_generation_id")?;
                        active_context_generation_id = last_success.clone();
                        keep_optional_id(&mut keep_ids, last_success.as_deref());
                        keep_optional_id(
                            &mut keep_ids,
                            row.opt_text("last_public_feed_generation_id")?.as_deref(),
                        );
                        keep_optional_id(
                            &mut keep_ids,
                            row.opt_text("inflight_context_snapshot_run_id")?.as_deref(),
                        );
                    }

                    if let Some(active_context_generation_id) =
                        active_context_generation_id.as_deref()
                    {
                        for candidate in &candidates {
                            if candidate.kind == "context_incremental"
                                && candidate.status == "complete"
                                && candidate.base_generation_id.as_deref()
                                    == Some(active_context_generation_id)
                            {
                                keep_ids.insert(candidate.id.clone());
                            }
                        }
                    }

                    // Runs already kept for pointers count against the per-kind
                    // budget exactly once: each is tallied here and skipped in
                    // the budget loop below, so the total successful runs kept
                    // per kind never depends on candidate ordering.
                    let mut retained_successful_by_kind = HashMap::<String, usize>::new();
                    for candidate in &candidates {
                        if keep_ids.contains(&candidate.id)
                            && discovery_run_status_is_successful(&candidate.status)
                        {
                            *retained_successful_by_kind
                                .entry(candidate.kind.clone())
                                .or_default() += 1;
                        }
                    }
                    for candidate in &candidates {
                        if discovery_run_status_is_successful(&candidate.status)
                            && !keep_ids.contains(&candidate.id)
                        {
                            let retained = retained_successful_by_kind
                                .entry(candidate.kind.clone())
                                .or_default();
                            if *retained < retain_successful_per_kind {
                                keep_ids.insert(candidate.id.clone());
                                *retained += 1;
                            }
                        }

                        if discovery_run_status_is_diagnostic(&candidate.status)
                            && candidate.updated_at >= diagnostic_cutoff
                        {
                            keep_ids.insert(candidate.id.clone());
                        }

                        if candidate.status == "running" {
                            keep_ids.insert(candidate.id.clone());
                        }
                    }

                    let mut runs_deleted = 0u64;
                    for candidate in &candidates {
                        if keep_ids.contains(&candidate.id) {
                            continue;
                        }
                        runs_deleted += SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "DELETE FROM discovery_sync_runs WHERE id = {}",
                            &[SqlArg::Text(candidate.id.clone())],
                        )
                        .await?;
                    }
                    enforce_discovery_indexed_title_limit_tx(tx, &scope_key).await?;
                    delete_orphan_title_recommendation_cards_tx(tx).await?;
                    delete_unreferenced_discovery_titles_tx(tx).await?;

                    Ok(runs_deleted)
                })
            })
            .await?;

        Ok(DiscoveryPruneReport { runs_deleted })
    }
}

struct DiscoveryRunPruneCandidate {
    id: String,
    kind: String,
    status: String,
    base_generation_id: Option<String>,
    updated_at: DateTime<Utc>,
}

fn discovery_run_prune_candidate_from_row(row: &SqlRow) -> AppResult<DiscoveryRunPruneCandidate> {
    Ok(DiscoveryRunPruneCandidate {
        id: row.text("id")?,
        kind: row.text("kind")?,
        status: row.text("status")?,
        base_generation_id: row.opt_text("base_generation_id")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn keep_optional_id(keep_ids: &mut HashSet<String>, id: Option<&str>) {
    if let Some(id) = id {
        keep_ids.insert(id.to_string());
    }
}

async fn enforce_discovery_indexed_title_limit_tx(
    tx: &mut SqlTx<'_>,
    scope_key: &str,
) -> AppResult<()> {
    let Some(state) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT last_success_generation_id, last_public_feed_generation_id
         FROM discovery_sync_state
         WHERE scope_key = {}",
        &[SqlArg::Text(scope_key.to_string())],
    )
    .await?
    else {
        return Ok(());
    };

    let context_run_id = state.opt_text("last_success_generation_id")?;
    let public_run_id = state.opt_text("last_public_feed_generation_id")?;
    let mut keep_title_ids = HashSet::new();

    if let Some(public_run_id) = public_run_id.as_deref() {
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            "SELECT DISTINCT discovery_title_id
             FROM discovery_items
             WHERE run_id = {}",
            &[SqlArg::Text(public_run_id.to_string())],
        )
        .await?
        {
            keep_title_ids.insert(row.text("discovery_title_id")?);
        }
    }

    let title_limit =
        DISCOVERY_INDEXED_TITLE_LIMIT.max(keep_title_ids.len() + DISCOVERY_CONTEXT_TITLE_RESERVE);
    if let Some(context_run_id) = context_run_id.as_deref() {
        let candidates = SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            "SELECT discovery_title_id,
                        MIN(CASE WHEN owned_in_input = FALSE THEN 0 ELSE 1 END) AS owned_rank,
                        MAX(COALESCE(rank_score, 0)) AS best_rank_score,
                        MAX(matched_subject_count) AS best_matched_subject_count,
                        MAX(COALESCE(source_count, 0)) AS best_source_count
                 FROM discovery_items
                 WHERE tombstoned_at IS NULL
                   AND (run_id = {} OR base_generation_id = {})
                 GROUP BY discovery_title_id
                 ORDER BY owned_rank ASC,
                          best_rank_score DESC,
                          best_matched_subject_count DESC,
                          best_source_count DESC,
                          discovery_title_id ASC",
            &[
                SqlArg::Text(context_run_id.to_string()),
                SqlArg::Text(context_run_id.to_string()),
            ],
        )
        .await?;
        for candidate in candidates {
            if keep_title_ids.len() >= title_limit {
                break;
            }
            keep_title_ids.insert(candidate.text("discovery_title_id")?);
        }
    }

    let mut active_args = Vec::new();
    let mut active_clauses = Vec::new();
    if let Some(public_run_id) = public_run_id.as_deref() {
        active_clauses.push("run_id = {}".to_string());
        active_args.push(SqlArg::Text(public_run_id.to_string()));
    }
    if let Some(context_run_id) = context_run_id.as_deref() {
        active_clauses.push("(run_id = {} OR base_generation_id = {})".to_string());
        active_args.push(SqlArg::Text(context_run_id.to_string()));
        active_args.push(SqlArg::Text(context_run_id.to_string()));
    }
    if active_clauses.is_empty() {
        return Ok(());
    }

    let active_rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &format!(
            "SELECT id, discovery_title_id
             FROM discovery_items
             WHERE {}",
            active_clauses.join(" OR ")
        ),
        &active_args,
    )
    .await?;
    let mut delete_item_ids = Vec::new();
    for row in active_rows {
        if !keep_title_ids.contains(&row.text("discovery_title_id")?) {
            delete_item_ids.push(row.text("id")?);
        }
    }
    for chunk in delete_item_ids.chunks(500) {
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "DELETE FROM discovery_items WHERE id IN ({})",
                placeholders(args.len())
            ),
            &args,
        )
        .await?;
    }
    delete_unreferenced_discovery_titles_tx(tx).await?;
    Ok(())
}

fn discovery_run_status_is_successful(status: &str) -> bool {
    status == "complete" || status == "warning"
}

fn discovery_run_status_is_diagnostic(status: &str) -> bool {
    status == "warning" || status == "failed" || status == "deferred" || status == "superseded"
}

fn split_columns(columns: &str) -> Vec<&str> {
    columns
        .split(',')
        .map(str::trim)
        .filter(|column| !column.is_empty())
        .collect()
}

fn placeholders(count: usize) -> String {
    Vec::from_fn(count, |_| "{}").join(", ")
}

/// Leading common table expression that exposes the caller's excluded
/// discovery identity keys as rows.
///
/// The exclusion list is derived in the application layer from every owned
/// title's external ids (with source/value alias and facet expansion), so a
/// 12k-title library produces tens of thousands of keys. Binding one
/// parameter per key blew past SQLite's 32,766 bound-variable ceiling and made
/// the catalog discovery query fail outright. Binding the whole list as a
/// single JSON array parameter keeps the statement at one bind no matter how
/// large the library grows, and `MATERIALIZED` makes the array expand once per
/// statement instead of once per candidate row.
///
/// The CTE always contains the same non-null strings the `NOT IN (...)` list
/// used to hold, so `NOT EXISTS` over it is an exact substitute: the compared
/// identity expression is built from `discovery_titles.target_key` and
/// `discovery_items.id`, both `NOT NULL`, so the `NOT IN` form could never
/// produce the `UNKNOWN` result that would distinguish the two.
fn excluded_identity_keys_cte(datastore: &StoreDatastore) -> &'static str {
    match datastore {
        StoreDatastore::Sqlite { .. } => {
            "excluded_identity_keys(identity_key) AS MATERIALIZED (
                SELECT value FROM json_each({}) AS excluded_identity
             )"
        }
        StoreDatastore::Postgres { .. } => {
            "excluded_identity_keys(identity_key) AS MATERIALIZED (
                SELECT excluded_identity.value
                FROM jsonb_array_elements_text(CAST({} AS JSONB)) AS excluded_identity(value)
             )"
        }
    }
}

/// Binds the exclusion list as one JSON array argument.
fn excluded_identity_keys_arg(excluded_identity_keys: &[String]) -> SqlArg {
    SqlArg::Json(JsonValue::Array(
        excluded_identity_keys
            .iter()
            .map(|key| JsonValue::String(key.clone()))
            .collect(),
    ))
}

/// Anti-join predicate replacing `<value_expression> NOT IN (<keys>)`.
fn excluded_identity_keys_clause(value_expression: &str) -> String {
    format!(
        "NOT EXISTS (
            SELECT 1
            FROM excluded_identity_keys excluded
            WHERE excluded.identity_key = {value_expression}
         )"
    )
}

/// The identity key of a discovery row `i` with its title row `t`, as the
/// exclusion lists name it.
const DISCOVERY_ROW_IDENTITY_KEY: &str =
    "CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END";

/// Renders the leading `WITH` fragment (including its trailing comma) for the
/// exclusion CTE, pushing the JSON argument at the head of `args` so it lines
/// up with the first `{}` in the rendered statement.
fn prepend_excluded_identity_keys_cte(
    datastore: &StoreDatastore,
    args: &mut Vec<SqlArg>,
    excluded_identity_keys: &[String],
) -> String {
    if excluded_identity_keys.is_empty() {
        return String::new();
    }
    args.insert(0, excluded_identity_keys_arg(excluded_identity_keys));
    format!("{},\n         ", excluded_identity_keys_cte(datastore))
}

fn source_identifier_title_clause(datastore: &StoreDatastore, value_expression: &str) -> String {
    match datastore {
        StoreDatastore::Sqlite { .. } => {
            let normalized = format!("LOWER(TRIM({value_expression}))");
            let first_colon = format!("INSTR({normalized}, ':')");
            let after_first = format!("SUBSTR({normalized}, {first_colon} + 1)");
            let second_colon = format!("INSTR({after_first}, ':')");
            let source_part = format!("SUBSTR({normalized}, 1, {first_colon} - 1)");
            let kind_part = format!("SUBSTR({after_first}, 1, {second_colon} - 1)");
            format!(
                "{first_colon} > 1
                 AND {second_colon} > 1
                 AND {source_part} GLOB '[a-z]*'
                 AND {source_part} NOT GLOB '*[^a-z0-9_+-]*'
                 AND {kind_part} NOT GLOB '*[^a-z0-9_+-]*'"
            )
        }
        StoreDatastore::Postgres { .. } => {
            format!("TRIM({value_expression}) ~* '^[a-z][a-z0-9_+-]*:[a-z0-9_+-]+:'")
        }
    }
}

fn numeric_title_clause(datastore: &StoreDatastore, value_expression: &str) -> String {
    match datastore {
        StoreDatastore::Sqlite { .. } => {
            let normalized = format!("TRIM({value_expression})");
            format!("{normalized} GLOB '[0-9]*' AND {normalized} NOT GLOB '*[^0-9]*'")
        }
        StoreDatastore::Postgres { .. } => {
            format!("TRIM({value_expression}) ~ '^[0-9]+$'")
        }
    }
}

fn useful_discovery_title_clause(datastore: &StoreDatastore, value_expression: &str) -> String {
    format!(
        "NULLIF(TRIM({value_expression}), '') IS NOT NULL
         AND NOT ({})
         AND NOT ({})",
        source_identifier_title_clause(datastore, value_expression),
        numeric_title_clause(datastore, value_expression)
    )
}

fn displayable_discovery_title_clause(datastore: &StoreDatastore, title_alias: &str) -> String {
    format!(
        "NULLIF(TRIM({title_alias}.poster_url), '') IS NOT NULL
         AND (({}) OR ({}) OR ({}))",
        useful_discovery_title_clause(datastore, &format!("{title_alias}.display_title")),
        useful_discovery_title_clause(datastore, &format!("{title_alias}.sort_title")),
        useful_discovery_title_clause(datastore, &format!("{title_alias}.original_title"))
    )
}

fn typed_null_rating_expression(datastore: &StoreDatastore) -> &'static str {
    match datastore {
        StoreDatastore::Sqlite { .. } => "CAST(NULL AS REAL) AS rating",
        StoreDatastore::Postgres { .. } => "CAST(NULL AS DOUBLE PRECISION) AS rating",
    }
}

/// A typed NULL float column. Postgres infers `text` for a bare `NULL` inside a
/// `UNION` branch, so every synthetic float column has to name its type.
fn typed_null_f64_expression(datastore: &StoreDatastore, alias: &str) -> String {
    match datastore {
        StoreDatastore::Sqlite { .. } => format!("CAST(NULL AS REAL) AS {alias}"),
        StoreDatastore::Postgres { .. } => format!("CAST(NULL AS DOUBLE PRECISION) AS {alias}"),
    }
}

/// A typed NULL top reason, for rows that never carry one.
fn typed_null_top_reason_expression(datastore: &StoreDatastore) -> &'static str {
    match datastore {
        StoreDatastore::Sqlite { .. } => "CAST(NULL AS INTEGER) AS top_reason",
        StoreDatastore::Postgres { .. } => "CAST(NULL AS SMALLINT) AS top_reason",
    }
}

fn discovery_item_projection(
    datastore: &StoreDatastore,
    item_alias: &str,
    title_alias: &str,
) -> String {
    discovery_item_projection_with_presentation(datastore, item_alias, title_alias, true)
}

fn discovery_home_candidate_projection(
    datastore: &StoreDatastore,
    item_alias: &str,
    title_alias: &str,
) -> String {
    format!(
        "{}, CASE WHEN NULLIF(TRIM({title_alias}.background_url), '') IS NULL THEN FALSE ELSE TRUE END AS has_hero_backdrop",
        discovery_item_projection_with_presentation(datastore, item_alias, title_alias, false)
    )
}

fn discovery_item_projection_with_presentation(
    datastore: &StoreDatastore,
    item_alias: &str,
    title_alias: &str,
    include_presentation: bool,
) -> String {
    let background_url = if include_presentation {
        format!("{title_alias}.background_url AS background_url")
    } else {
        "NULL AS background_url".to_string()
    };
    let overview = if include_presentation {
        format!("{title_alias}.overview AS overview")
    } else {
        "NULL AS overview".to_string()
    };
    [
        format!("{item_alias}.id AS id"),
        format!("{item_alias}.run_id AS run_id"),
        format!("{item_alias}.base_generation_id AS base_generation_id"),
        format!("{item_alias}.source_run_kind AS source_run_kind"),
        format!("{item_alias}.section_id AS section_id"),
        format!("{item_alias}.sort_index AS sort_index"),
        format!("{title_alias}.target_key AS target_key"),
        format!("{title_alias}.target_kind AS target_kind"),
        format!("{title_alias}.resolved AS resolved"),
        format!("{title_alias}.resolved_title_id AS resolved_title_id"),
        format!("{title_alias}.display_title AS display_title"),
        format!("{title_alias}.original_title AS original_title"),
        format!("{title_alias}.sort_title AS sort_title"),
        format!("{title_alias}.year AS year"),
        format!("{title_alias}.poster_path AS poster_path"),
        format!("{title_alias}.poster_url AS poster_url"),
        background_url,
        overview,
        format!("{title_alias}.content_type AS content_type"),
        format!("{title_alias}.original_language AS original_language"),
        format!("{title_alias}.origin_country AS origin_country"),
        format!("{title_alias}.is_adult AS is_adult"),
        format!("{title_alias}.affinity_signals_json AS affinity_signals_json"),
        typed_null_rating_expression(datastore).to_string(),
        format!("{item_alias}.best_source AS best_source"),
        format!("{item_alias}.source_count AS source_count"),
        format!("{item_alias}.edge_count AS edge_count"),
        format!("{item_alias}.relation_count AS relation_count"),
        format!("{item_alias}.source_subject_count AS source_subject_count"),
        format!("{item_alias}.rank_score AS rank_score"),
        format!("{item_alias}.recommendation_score AS recommendation_score"),
        format!("{item_alias}.base_rank AS base_rank"),
        format!("{item_alias}.top_reason AS top_reason"),
        format!("{item_alias}.matched_subject_count AS matched_subject_count"),
        format!("{title_alias}.tmdb_collection_id AS tmdb_collection_id"),
        format!("{title_alias}.tmdb_collection_name AS tmdb_collection_name"),
        format!("{item_alias}.owned_in_input AS owned_in_input"),
        format!("{item_alias}.tombstoned_by_run_id AS tombstoned_by_run_id"),
        format!("{item_alias}.tombstoned_at AS tombstoned_at"),
        format!("{item_alias}.created_at AS created_at"),
        format!("{item_alias}.updated_at AS updated_at"),
        format!("{item_alias}.discovery_title_id AS discovery_title_id"),
    ]
    .join(", ")
}

fn discovery_item_row_columns() -> String {
    format!(
        "{}, is_adult, affinity_signals_json, discovery_title_id",
        ITEM_COLUMNS.join(", ")
    )
}

fn discovery_home_candidate_row_columns() -> String {
    format!("{}, has_hero_backdrop", discovery_item_row_columns())
}

fn title_more_like_this_projection(datastore: &StoreDatastore) -> String {
    [
        "source_title_id || ':more-like-this:' || discovery_title_id AS id".to_string(),
        "source_title_id AS run_id".to_string(),
        "NULL AS base_generation_id".to_string(),
        "'title_more_like_this' AS source_run_kind".to_string(),
        "NULL AS section_id".to_string(),
        "title_more_like_this_items.sort_index AS sort_index".to_string(),
        "t.target_key AS target_key".to_string(),
        "t.target_kind AS target_kind".to_string(),
        "t.resolved AS resolved".to_string(),
        "t.resolved_title_id AS resolved_title_id".to_string(),
        "t.display_title AS display_title".to_string(),
        "t.original_title AS original_title".to_string(),
        "t.sort_title AS sort_title".to_string(),
        "t.year AS year".to_string(),
        "t.poster_path AS poster_path".to_string(),
        "t.poster_url AS poster_url".to_string(),
        "t.background_url AS background_url".to_string(),
        "t.overview AS overview".to_string(),
        "t.content_type AS content_type".to_string(),
        "t.original_language AS original_language".to_string(),
        "t.origin_country AS origin_country".to_string(),
        "t.is_adult AS is_adult".to_string(),
        "t.affinity_signals_json AS affinity_signals_json".to_string(),
        typed_null_rating_expression(datastore).to_string(),
        "title_more_like_this_items.best_source AS best_source".to_string(),
        "title_more_like_this_items.source_count AS source_count".to_string(),
        "title_more_like_this_items.edge_count AS edge_count".to_string(),
        "title_more_like_this_items.relation_count AS relation_count".to_string(),
        "title_more_like_this_items.source_subject_count AS source_subject_count".to_string(),
        "title_more_like_this_items.rank_score AS rank_score".to_string(),
        // More Like This is a per-title shelf, not a library-context rail: SMG
        // never reranked these rows against a context profile, so there is no
        // relevance score or base rank to project.
        typed_null_f64_expression(datastore, "recommendation_score"),
        typed_null_f64_expression(datastore, "base_rank"),
        typed_null_top_reason_expression(datastore).to_string(),
        "0 AS matched_subject_count".to_string(),
        "t.tmdb_collection_id AS tmdb_collection_id".to_string(),
        "t.tmdb_collection_name AS tmdb_collection_name".to_string(),
        "FALSE AS owned_in_input".to_string(),
        "NULL AS tombstoned_by_run_id".to_string(),
        "NULL AS tombstoned_at".to_string(),
        "title_more_like_this_items.created_at AS created_at".to_string(),
        "title_more_like_this_items.updated_at AS updated_at".to_string(),
        "t.id AS discovery_title_id".to_string(),
    ]
    .join(", ")
}

async fn legacy_title_more_like_this_items(
    datastore: &StoreDatastore,
    title_id: &str,
    limit: i64,
) -> AppResult<Vec<DiscoveryItemRecord>> {
    let rows = SqlRuntime::fetch_all(
        datastore.read_exec(),
        &format!(
            "SELECT {}
             FROM title_more_like_this_items
             JOIN discovery_titles t
               ON t.id = title_more_like_this_items.discovery_title_id
             WHERE source_title_id = {{}}
               AND EXISTS (
                   SELECT 1
                   FROM title_recommendation_cards c
                   WHERE c.discovery_title_id = title_more_like_this_items.discovery_title_id
                     AND c.payload_blob IS NULL
               )
               AND {}
             ORDER BY sort_index ASC,
                      COALESCE(rank_score, 0) DESC,
                      title_more_like_this_items.discovery_title_id ASC
             LIMIT {{}}",
            title_more_like_this_projection(datastore),
            displayable_discovery_title_clause(datastore, "t")
        ),
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::I64(limit.clamp(0, 100)),
        ],
    )
    .await?;
    let mut items = rows
        .iter()
        .map(item_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    let title_ids = discovery_title_ids_from_rows(&rows)?;
    hydrate_discovery_title_children(datastore, &mut items, &title_ids).await?;
    Ok(items)
}

async fn backfill_title_recommendation_cards(datastore: &StoreDatastore) -> AppResult<()> {
    // Only cards without a payload are backfilled; when there are none the
    // joined read below returns nothing.
    let pending = SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT 1 AS pending FROM title_recommendation_cards WHERE payload_blob IS NULL LIMIT 1",
        &[],
    )
    .await?;
    if pending.is_none() {
        return Ok(());
    }
    let rows = SqlRuntime::fetch_all(
        datastore.read_exec(),
        &format!(
            "SELECT {}
             FROM title_more_like_this_items
             JOIN discovery_titles t
               ON t.id = title_more_like_this_items.discovery_title_id
             WHERE EXISTS (
                 SELECT 1
                 FROM title_recommendation_cards c
                 WHERE c.discovery_title_id = title_more_like_this_items.discovery_title_id
                   AND c.payload_blob IS NULL
             )
             ORDER BY title_more_like_this_items.discovery_title_id ASC,
                      source_title_id ASC",
            title_more_like_this_projection(datastore)
        ),
        &[],
    )
    .await?;
    if rows.is_empty() {
        return Ok(());
    }

    // Only the first row of each discovery title becomes its card, and title
    // children are hydrated per title, so later rows need no hydration.
    let all_items = rows
        .iter()
        .map(item_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    let mut seen = HashSet::new();
    let (title_ids, mut items): (Vec<_>, Vec<_>) = discovery_title_ids_from_rows(&rows)?
        .into_iter()
        .zip(all_items)
        .filter(|(discovery_title_id, _)| seen.insert(discovery_title_id.clone()))
        .unzip();
    hydrate_discovery_title_children(datastore, &mut items, &title_ids).await?;

    let items = std::sync::Arc::new(items);
    let card_payloads = encode_title_recommendation_cards(std::sync::Arc::clone(&items)).await?;
    let cards = title_ids.into_iter().zip(card_payloads).collect::<Vec<_>>();
    let cards = std::sync::Arc::new(cards);
    SqlRuntime::run_in_transaction(
        datastore,
        "backfill_title_recommendation_cards",
        move |tx| {
            let items = std::sync::Arc::clone(&items);
            let cards = std::sync::Arc::clone(&cards);
            Box::pin(async move {
                for (item, (discovery_title_id, card_payload)) in items.iter().zip(cards.iter()) {
                    upsert_title_recommendation_card_tx(tx, discovery_title_id, item, card_payload)
                        .await?;
                }
                Ok(())
            })
        },
    )
    .await
}

/// The stored card payload of each item, in order. Serializing and
/// compressing is CPU work: it runs on the blocking pool, and before the
/// transaction that stores the cards rather than under the writer gate.
async fn encode_title_recommendation_cards(
    items: std::sync::Arc<Vec<DiscoveryItemRecord>>,
) -> AppResult<Vec<Vec<u8>>> {
    match tokio::task::spawn_blocking(move || {
        items
            .iter()
            .map(encode_compressed_json)
            .collect::<AppResult<Vec<_>>>()
    })
    .await
    {
        Ok(encoded) => encoded,
        Err(error) if error.is_panic() => std::panic::resume_unwind(error.into_panic()),
        Err(error) => Err(AppError::Repository(error.to_string())),
    }
}

async fn enrich_recommendation_items_from_normalized(
    datastore: &StoreDatastore,
    language: &str,
    items: &mut [DiscoveryItemRecord],
) -> AppResult<()> {
    if items.is_empty() {
        return Ok(());
    }
    let requested_title_ids = items
        .iter()
        .map(|item| {
            discovery_title_id_for(
                &discovery_title_target_key_norm(item),
                &normalize_discovery_language(language),
            )
        })
        .collect::<Vec<_>>();
    let rows = fetch_child_rows(
        datastore,
        &format!(
            "SELECT {}
             FROM discovery_items i
             JOIN discovery_titles t ON t.id = i.discovery_title_id
             WHERE i.discovery_title_id IN ({{}})
             ORDER BY i.updated_at DESC, i.id ASC",
            discovery_item_projection(datastore, "i", "t")
        ),
        &requested_title_ids,
    )
    .await?;
    if rows.is_empty() {
        return Ok(());
    }
    let mut normalized_items = rows
        .iter()
        .map(item_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    let normalized_title_ids = discovery_title_ids_from_rows(&rows)?;
    hydrate_discovery_title_children(datastore, &mut normalized_items, &normalized_title_ids)
        .await?;
    let mut normalized_by_title_id = HashMap::new();
    for (discovery_title_id, item) in normalized_title_ids.into_iter().zip(normalized_items) {
        normalized_by_title_id
            .entry(discovery_title_id)
            .or_insert(item);
    }
    for (item, discovery_title_id) in items.iter_mut().zip(requested_title_ids) {
        if let Some(normalized) = normalized_by_title_id.get(&discovery_title_id) {
            merge_recommendation_item_from_normalized(item, normalized);
        }
    }
    Ok(())
}

fn merge_recommendation_item_from_normalized(
    item: &mut DiscoveryItemRecord,
    normalized: &DiscoveryItemRecord,
) {
    if !useful_recommendation_title(&item.display_title) {
        item.display_title.clone_from(&normalized.display_title);
    }
    if item.target_kind.trim().is_empty() {
        item.target_kind.clone_from(&normalized.target_kind);
    }
    item.resolved |= normalized.resolved;
    fill_missing(&mut item.resolved_title_id, &normalized.resolved_title_id);
    fill_missing(&mut item.original_title, &normalized.original_title);
    fill_missing(&mut item.sort_title, &normalized.sort_title);
    fill_missing(&mut item.year, &normalized.year);
    fill_missing(&mut item.poster_path, &normalized.poster_path);
    fill_missing(&mut item.poster_url, &normalized.poster_url);
    fill_missing(&mut item.background_url, &normalized.background_url);
    fill_missing(&mut item.overview, &normalized.overview);
    fill_missing(&mut item.content_type, &normalized.content_type);
    fill_missing(&mut item.rating, &normalized.rating);
    fill_missing(&mut item.tmdb_collection_id, &normalized.tmdb_collection_id);
    fill_missing(
        &mut item.tmdb_collection_name,
        &normalized.tmdb_collection_name,
    );
    fill_missing(&mut item.studio_slug, &normalized.studio_slug);
    item.is_adult |= normalized.is_adult;
    fill_empty(&mut item.canonical_tags, &normalized.canonical_tags);
    fill_empty(&mut item.affinity_signals, &normalized.affinity_signals);
    fill_empty(&mut item.content_ratings, &normalized.content_ratings);
    fill_empty(&mut item.rating_sources, &normalized.rating_sources);
    fill_empty(&mut item.external_ratings, &normalized.external_ratings);
    fill_empty(&mut item.external_ids, &normalized.external_ids);
    fill_empty(&mut item.status_tags, &normalized.status_tags);
    fill_empty(&mut item.source_tags, &normalized.source_tags);
    fill_empty(&mut item.sources, &normalized.sources);
    fill_empty(&mut item.relation_types, &normalized.relation_types);
    fill_empty(&mut item.relation_subtypes, &normalized.relation_subtypes);
    fill_empty(&mut item.chart_signals, &normalized.chart_signals);
    fill_empty(&mut item.provider_signals, &normalized.provider_signals);
    fill_empty(&mut item.person_ids, &normalized.person_ids);
    fill_empty(&mut item.facet_terms, &normalized.facet_terms);
    fill_empty(&mut item.context_terms, &normalized.context_terms);
}

fn fill_missing<T: Clone>(target: &mut Option<T>, source: &Option<T>) {
    if target.is_none() {
        target.clone_from(source);
    }
}

fn fill_empty<T: Clone>(target: &mut Vec<T>, source: &[T]) {
    if target.is_empty() {
        target.extend_from_slice(source);
    }
}

fn recommendation_item_from_row(row: &SqlRow) -> AppResult<Option<DiscoveryItemRecord>> {
    let payload_version = row.i32("payload_version")?;
    if payload_version != TITLE_RECOMMENDATION_PAYLOAD_VERSION {
        tracing::warn!(
            discovery_title_id = %row.text("discovery_title_id")?,
            payload_version,
            "skipping recommendation card with unsupported payload version"
        );
        return Ok(None);
    }
    let Some(payload_blob) = row.opt_bytes("payload_blob")? else {
        return Ok(None);
    };
    let mut item = match decode_compressed_json::<DiscoveryItemRecord>(&payload_blob) {
        Ok(item) => item,
        Err(error) => {
            tracing::warn!(
                discovery_title_id = %row.text("discovery_title_id")?,
                error = %error,
                "skipping invalid recommendation card payload"
            );
            return Ok(None);
        }
    };
    let source_title_id = row.text("source_title_id")?;
    let discovery_title_id = row.text("discovery_title_id")?;
    item.id = format!("{source_title_id}:more-like-this:{discovery_title_id}");
    item.run_id = source_title_id;
    item.base_generation_id = None;
    item.source_run_kind = DiscoveryItemRunKind::TitleMoreLikeThis.into();
    item.section_id = None;
    item.sort_index = row.i32("sort_index")?;
    item.rank_score = row.opt_f64("rank_score")?;
    item.best_source = row.opt_text("best_source")?;
    item.source_count = row.opt_i32("source_count")?;
    item.edge_count = row.opt_i32("edge_count")?;
    item.relation_count = row.opt_i32("relation_count")?;
    item.source_subject_count = row.opt_i32("source_subject_count")?;
    item.matched_subject_count = 0;
    item.matched_subjects.clear();
    item.matched_subject_titles.clear();
    item.library_provenance.clear();
    item.owned_in_input = false;
    item.tombstoned_by_run_id = None;
    item.tombstoned_at = None;
    item.created_at = row.timestamp("created_at")?;
    item.updated_at = row.timestamp("updated_at")?;
    Ok(Some(item))
}

fn recommendation_item_is_displayable(item: &DiscoveryItemRecord) -> bool {
    !item
        .poster_url
        .as_deref()
        .unwrap_or_default()
        .trim()
        .is_empty()
        && [
            Some(item.display_title.as_str()),
            item.sort_title.as_deref(),
            item.original_title.as_deref(),
        ]
        .into_iter()
        .flatten()
        .any(useful_recommendation_title)
}

fn useful_recommendation_title(value: &str) -> bool {
    let value = value.trim();
    !value.is_empty()
        && !value.chars().all(|character| character.is_ascii_digit())
        && !recommendation_title_is_source_identifier(value)
}

fn recommendation_title_is_source_identifier(value: &str) -> bool {
    let normalized = value.trim().to_ascii_lowercase();
    let mut parts = normalized.split(':');
    let Some(source) = parts.next() else {
        return false;
    };
    let Some(kind) = parts.next() else {
        return false;
    };
    if parts.next().is_none()
        || !source.starts_with(|character: char| character.is_ascii_alphabetic())
    {
        return false;
    }
    let allowed = |character: char| {
        character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || matches!(character, '_' | '+' | '-')
    };
    source.chars().all(allowed) && !kind.is_empty() && kind.chars().all(allowed)
}

fn storage_text(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or_default()
        .to_string()
}

fn normalize_discovery_language(value: &str) -> String {
    let value = value.trim().to_ascii_lowercase();
    if value.is_empty() {
        "und".to_string()
    } else {
        value
    }
}

fn discovery_title_target_key_norm(item: &DiscoveryItemRecord) -> String {
    let target_key = item.target_key.trim().to_ascii_lowercase();
    if target_key.is_empty() {
        format!(
            "__scryer_occurrence:{}",
            item.id.trim().to_ascii_lowercase()
        )
    } else {
        target_key
    }
}

/// The `target_key_norm` every title row whose `target_key` equals `target_key`
/// carries, or `None` for a blank key (its rows are keyed by occurrence).
fn discovery_target_key_norm_for_key(target_key: &str) -> Option<String> {
    let norm = target_key.trim().to_ascii_lowercase();
    (!norm.is_empty()).then_some(norm)
}

fn discovery_title_id_for(target_key_norm: &str, language: &str) -> String {
    let digest = blake3::hash(format!("{language}\0{target_key_norm}").as_bytes());
    format!("discovery-title:{}", digest.to_hex())
}

fn empty_to_none(value: String) -> Option<String> {
    let value = value.trim().to_string();
    if value.is_empty() { None } else { Some(value) }
}

fn discovery_item_authoritative_media_kind(item: &DiscoveryItemRecord) -> Option<String> {
    normalized_discovery_media_kind(item.content_type.as_deref())
        .or_else(|| normalized_discovery_media_kind(Some(item.target_kind.as_str())))
        .map(str::to_string)
}

fn normalized_discovery_media_kind(value: Option<&str>) -> Option<&'static str> {
    let value = value?.trim().to_ascii_lowercase();
    scryer_application::facet_definitions()
        .iter()
        .map(|definition| definition.gateway_kind)
        .find(|kind| *kind == value)
}

#[derive(Clone, Copy)]
enum PersonalizedItemSubset {
    CompleteCollection,
}

struct DiscoveryItemsSql {
    cte_sql: String,
    args: Vec<SqlArg>,
}

#[allow(clippy::too_many_arguments)]
async fn fetch_public_section_item_rows(
    datastore: &StoreDatastore,
    run_id: &str,
    section_ids: &[String],
    allowed_media_kinds: &[String],
    include_unresolved: bool,
    excluded_identity_keys: &[String],
    filters: &DiscoveryHomeFilters,
    limit_per_section: i64,
) -> AppResult<Vec<SqlRow>> {
    if allowed_media_kinds.is_empty() {
        return Ok(Vec::new());
    }
    let resolved_clause = if include_unresolved {
        ""
    } else {
        " AND t.resolved = TRUE"
    };
    let mut args = vec![
        SqlArg::Text(run_id.to_string()),
        SqlArg::Text(run_id.to_string()),
    ];
    let mut media_kind_clauses = Vec::new();
    append_authoritative_media_kind_filter(
        &mut media_kind_clauses,
        &mut args,
        "t",
        allowed_media_kinds,
        filters.anime_films_as_movies,
    );
    let mut home_filter_clauses = Vec::new();
    append_discovery_home_filters(datastore, &mut home_filter_clauses, &mut args, filters);
    if !section_ids.is_empty() {
        home_filter_clauses.push(format!(
            "si.section_id IN ({})",
            placeholders(section_ids.len())
        ));
        args.extend(section_ids.iter().cloned().map(SqlArg::Text));
    }
    if !excluded_identity_keys.is_empty() {
        home_filter_clauses.push(excluded_identity_keys_clause(DISCOVERY_ROW_IDENTITY_KEY));
    }
    args.push(SqlArg::I64(limit_per_section));
    let leading_cte =
        prepend_excluded_identity_keys_cte(datastore, &mut args, excluded_identity_keys);
    SqlRuntime::fetch_all(
        datastore.read_exec(),
        &format!(
            "WITH {leading_cte}candidates AS (
                SELECT {}, si.section_id AS result_section_id, si.sort_index AS section_sort_index,
                       ROW_NUMBER() OVER (
                           PARTITION BY si.section_id,
                                        CASE WHEN TRIM(t.target_key) = '' THEN i.id ELSE t.target_key END
                           ORDER BY si.sort_index ASC, i.id ASC
                       ) AS identity_rank
                FROM discovery_section_items si
                JOIN discovery_sections s
                  ON s.run_id = si.run_id
                 AND s.section_id = si.section_id
                JOIN discovery_items i
                  ON i.id = si.item_id
                JOIN discovery_titles t
                  ON t.id = i.discovery_title_id
                WHERE si.run_id = {{}}
                  AND i.base_generation_id = {{}}
                  AND i.tombstoned_at IS NULL
                  AND i.owned_in_input = FALSE
                  AND s.surface = 'public'
                  AND UPPER(TRIM(s.section_type)) <> 'COMPLETE_THE_COLLECTION'
                  AND {}
                  AND {}
                  AND {}
                  {resolved_clause}
             ),
             deduped AS (
                SELECT * FROM candidates WHERE identity_rank = 1
             ),
             ranked AS (
                SELECT *,
                       ROW_NUMBER() OVER (
                           PARTITION BY result_section_id
                           ORDER BY section_sort_index ASC, id ASC
                       ) AS section_rank,
                       COUNT(*) OVER (PARTITION BY result_section_id) AS section_total_count
                FROM deduped
             )
             SELECT {}, result_section_id, section_total_count
             FROM ranked
             WHERE section_rank <= {{}}
            ORDER BY result_section_id ASC, section_rank ASC",
            discovery_home_candidate_projection(datastore, "i", "t"),
            displayable_discovery_title_clause(datastore, "t"),
            media_kind_clauses.join(" AND "),
            home_filter_clauses.join(" AND "),
            discovery_home_candidate_row_columns()
        ),
        &args,
    )
    .await
}

async fn section_candidates_from_rows(
    datastore: &StoreDatastore,
    sections: Vec<DiscoverySectionRecord>,
    rows: Vec<SqlRow>,
) -> AppResult<Vec<DiscoveryHomeSectionCandidatesRecord>> {
    let mut item_metadata = Vec::new();
    let mut candidates = Vec::new();
    for row in &rows {
        item_metadata.push((
            row.text("result_section_id")?,
            row.i64("section_total_count")?,
        ));
        candidates.push(home_candidate_from_row(row)?);
    }
    hydrate_discovery_home_candidate_ratings(datastore, &mut candidates).await?;
    hydrate_discovery_home_candidate_facts(datastore, &mut candidates).await?;

    let mut items_by_section = HashMap::<String, Vec<DiscoveryHomeCandidate>>::new();
    let mut totals_by_section = HashMap::<String, i64>::new();
    for (candidate, (section_id, total_count)) in candidates.into_iter().zip(item_metadata) {
        totals_by_section
            .entry(section_id.clone())
            .or_insert(total_count);
        items_by_section
            .entry(section_id)
            .or_default()
            .push(candidate);
    }

    Ok(sections
        .into_iter()
        .filter(|section| !discovery_section_type_is_complete(&section.section_type))
        .filter_map(|section| {
            let items = items_by_section.remove(&section.section_id)?;
            Some(DiscoveryHomeSectionCandidatesRecord {
                total_count: totals_by_section
                    .remove(&section.section_id)
                    .unwrap_or(items.len() as i64),
                section,
                items,
            })
        })
        .collect())
}

fn discovery_section_type_is_complete(section_type: &str) -> bool {
    section_type
        .trim()
        .eq_ignore_ascii_case("COMPLETE_THE_COLLECTION")
}

#[allow(clippy::too_many_arguments)]
async fn fetch_personalized_home_candidates(
    datastore: &StoreDatastore,
    run_id: &str,
    readable_library_ids: &[String],
    allowed_media_kinds: &[String],
    include_unresolved: bool,
    include_owned: bool,
    excluded_identity_keys: &[String],
    filters: &DiscoveryHomeFilters,
    subset: Option<PersonalizedItemSubset>,
    limit: i64,
) -> AppResult<Vec<DiscoveryHomeCandidate>> {
    if readable_library_ids.is_empty() || allowed_media_kinds.is_empty() {
        return Ok(Vec::new());
    }

    let (sql, args) = personalized_home_candidates_query(
        datastore,
        run_id,
        readable_library_ids,
        allowed_media_kinds,
        include_unresolved,
        include_owned,
        excluded_identity_keys,
        filters,
        subset,
        limit,
    );
    fetch_discovery_home_candidates_with_sql(datastore, &sql, &args).await
}

#[allow(clippy::too_many_arguments)]
fn personalized_home_candidates_query(
    datastore: &StoreDatastore,
    run_id: &str,
    readable_library_ids: &[String],
    allowed_media_kinds: &[String],
    include_unresolved: bool,
    include_owned: bool,
    excluded_identity_keys: &[String],
    filters: &DiscoveryHomeFilters,
    subset: Option<PersonalizedItemSubset>,
    limit: i64,
) -> (String, Vec<SqlArg>) {
    let mut args = vec![SqlArg::Text(run_id.to_string())];
    let mut clauses = vec![
        "i.base_generation_id = {}".to_string(),
        "i.tombstoned_at IS NULL".to_string(),
        displayable_discovery_title_clause(datastore, "t"),
    ];
    if !include_owned {
        clauses.push("i.owned_in_input = FALSE".to_string());
    }
    if !include_unresolved {
        clauses.push("t.resolved = TRUE".to_string());
    }
    append_authoritative_media_kind_filter(
        &mut clauses,
        &mut args,
        "t",
        allowed_media_kinds,
        filters.anime_films_as_movies,
    );
    clauses.push(library_provenance_exists_clause(
        "i",
        readable_library_ids,
        &mut args,
    ));
    append_discovery_home_filters(datastore, &mut clauses, &mut args, filters);
    if matches!(subset, Some(PersonalizedItemSubset::CompleteCollection)) {
        clauses.push(authoritative_media_kind_clause("t", "movie"));
        clauses.push(shared_collection_clause(
            "i",
            readable_library_ids,
            &mut args,
        ));
    }
    if !excluded_identity_keys.is_empty() {
        clauses.push(excluded_identity_keys_clause(DISCOVERY_ROW_IDENTITY_KEY));
    }
    args.push(SqlArg::I64(limit));
    let with_exclusions = if excluded_identity_keys.is_empty() {
        String::new()
    } else {
        args.insert(0, excluded_identity_keys_arg(excluded_identity_keys));
        format!("WITH {}\n         ", excluded_identity_keys_cte(datastore))
    };

    let sql = format!(
        "{with_exclusions}SELECT {}
         FROM discovery_items i
         JOIN discovery_titles t
           ON t.id = i.discovery_title_id
         WHERE {}
         ORDER BY COALESCE(i.recommendation_score, -999999999.0) DESC,
                  COALESCE(i.rank_score, -999999999.0) DESC,
                  i.sort_index ASC,
                  t.target_key ASC
         LIMIT {{}}",
        discovery_home_candidate_projection(datastore, "i", "t"),
        clauses.join(" AND ")
    );
    (sql, args)
}

#[allow(clippy::too_many_arguments)]
async fn fetch_discovery_home_top_rated_candidates(
    datastore: &StoreDatastore,
    public_run_id: Option<&str>,
    context_run_id: Option<&str>,
    readable_library_ids: &[String],
    allowed_media_kinds: &[String],
    owned_library_ids: &[String],
    excluded_identity_keys: &[String],
    include_unresolved: bool,
    filters: &DiscoveryHomeFilters,
    limit: i64,
) -> AppResult<Vec<DiscoveryHomeCandidate>> {
    if allowed_media_kinds.is_empty() {
        return Ok(Vec::new());
    }
    let mut args = Vec::new();
    let mut branches = Vec::new();

    if let Some(run_id) = public_run_id {
        let mut clauses = vec![
            "si.run_id = {}".to_string(),
            "i.base_generation_id = {}".to_string(),
            "i.tombstoned_at IS NULL".to_string(),
            "i.owned_in_input = FALSE".to_string(),
            "s.surface = 'public'".to_string(),
            "UPPER(TRIM(s.section_type)) <> 'COMPLETE_THE_COLLECTION'".to_string(),
            displayable_discovery_title_clause(datastore, "t"),
        ];
        args.push(SqlArg::Text(run_id.to_string()));
        args.push(SqlArg::Text(run_id.to_string()));
        append_authoritative_media_kind_filter(
            &mut clauses,
            &mut args,
            "t",
            allowed_media_kinds,
            filters.anime_films_as_movies,
        );
        if !include_unresolved {
            clauses.push("t.resolved = TRUE".to_string());
        }
        if !owned_library_ids.is_empty() {
            let placeholders = placeholders(owned_library_ids.len());
            args.extend(owned_library_ids.iter().cloned().map(SqlArg::Text));
            clauses.push(format!(
                "NOT EXISTS (
                    SELECT 1
                    FROM titles owned
                    WHERE owned.id = t.resolved_title_id
                      AND owned.library_id IN ({placeholders})
                 )"
            ));
        }
        if !excluded_identity_keys.is_empty() {
            clauses.push(excluded_identity_keys_clause(
                "CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END",
            ));
        }
        append_discovery_home_filters(datastore, &mut clauses, &mut args, filters);
        branches.push(format!(
            "SELECT {},
                    CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END AS identity_key,
                    (
                        SELECT MAX(CASE WHEN r.normalized <= 1.0 THEN r.normalized * 10.0 ELSE r.normalized END)
                        FROM discovery_title_metadata_external_ratings r
                        WHERE r.discovery_title_id = t.id
                          AND r.normalized IS NOT NULL
                          AND r.normalized > 0
                    ) AS external_rating_score,
                    (
                        SELECT MAX(COALESCE(r.votes, 0))
                        FROM discovery_title_metadata_external_ratings r
                        WHERE r.discovery_title_id = t.id
                          AND r.normalized IS NOT NULL
                          AND r.normalized > 0
                    ) AS external_rating_votes
             FROM discovery_section_items si
             JOIN discovery_sections s
               ON s.run_id = si.run_id
              AND s.section_id = si.section_id
             JOIN discovery_items i
               ON i.id = si.item_id
             JOIN discovery_titles t
               ON t.id = i.discovery_title_id
             WHERE {}",
            discovery_home_candidate_projection(datastore, "i", "t"),
            clauses.join(" AND ")
        ));
    }

    if let Some(run_id) = context_run_id.filter(|_| !readable_library_ids.is_empty()) {
        let mut clauses = vec![
            "i.base_generation_id = {}".to_string(),
            "i.tombstoned_at IS NULL".to_string(),
            "i.owned_in_input = FALSE".to_string(),
            displayable_discovery_title_clause(datastore, "t"),
        ];
        args.push(SqlArg::Text(run_id.to_string()));
        append_authoritative_media_kind_filter(
            &mut clauses,
            &mut args,
            "t",
            allowed_media_kinds,
            filters.anime_films_as_movies,
        );
        if !include_unresolved {
            clauses.push("t.resolved = TRUE".to_string());
        }
        clauses.push(library_provenance_exists_clause(
            "i",
            readable_library_ids,
            &mut args,
        ));
        if !owned_library_ids.is_empty() {
            let placeholders = placeholders(owned_library_ids.len());
            args.extend(owned_library_ids.iter().cloned().map(SqlArg::Text));
            clauses.push(format!(
                "NOT EXISTS (
                    SELECT 1
                    FROM titles owned
                    WHERE owned.id = t.resolved_title_id
                      AND owned.library_id IN ({placeholders})
                 )"
            ));
        }
        if !excluded_identity_keys.is_empty() {
            clauses.push(excluded_identity_keys_clause(
                "CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END",
            ));
        }
        append_discovery_home_filters(datastore, &mut clauses, &mut args, filters);
        branches.push(format!(
            "SELECT {},
                    CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END AS identity_key,
                    (
                        SELECT MAX(CASE WHEN r.normalized <= 1.0 THEN r.normalized * 10.0 ELSE r.normalized END)
                        FROM discovery_title_metadata_external_ratings r
                        WHERE r.discovery_title_id = t.id
                          AND r.normalized IS NOT NULL
                          AND r.normalized > 0
                    ) AS external_rating_score,
                    (
                        SELECT MAX(COALESCE(r.votes, 0))
                        FROM discovery_title_metadata_external_ratings r
                        WHERE r.discovery_title_id = t.id
                          AND r.normalized IS NOT NULL
                          AND r.normalized > 0
                    ) AS external_rating_votes
             FROM discovery_items i
             JOIN discovery_titles t
               ON t.id = i.discovery_title_id
             WHERE {}",
            discovery_home_candidate_projection(datastore, "i", "t"),
            clauses.join(" AND ")
        ));
    }

    if branches.is_empty() {
        return Ok(Vec::new());
    }

    args.push(SqlArg::I64(limit));
    let leading_cte =
        prepend_excluded_identity_keys_cte(datastore, &mut args, excluded_identity_keys);
    let sql = format!(
        "WITH {leading_cte}candidates AS (
            {}
         ),
         ranked AS (
            SELECT *,
                   COALESCE(
                       external_rating_score,
                       CASE
                           WHEN rating IS NULL THEN NULL
                           WHEN rating <= 1.0 THEN rating * 10.0
                           ELSE rating
                       END,
                       -1.0
                   ) AS effective_rating,
                   ROW_NUMBER() OVER (
                       PARTITION BY identity_key
                       ORDER BY
                           CASE WHEN external_rating_score IS NULL THEN 0 ELSE 1 END DESC,
                           COALESCE(external_rating_score, -1.0) DESC,
                           COALESCE(external_rating_votes, 0) DESC,
                           CASE
                               WHEN rating IS NULL THEN -1.0
                               WHEN rating <= 1.0 THEN rating * 10.0
                               ELSE rating
                           END DESC,
                           COALESCE(rank_score, -999999999.0) DESC,
                           source_count DESC,
                           target_key ASC,
                           id ASC
                   ) AS identity_rank
            FROM candidates
         )
         SELECT {}
         FROM ranked
         WHERE identity_rank = 1
         ORDER BY
             CASE WHEN external_rating_score IS NULL THEN 0 ELSE 1 END DESC,
             effective_rating DESC,
             COALESCE(external_rating_votes, 0) DESC,
             COALESCE(rank_score, -999999999.0) DESC,
             source_count DESC,
             target_key ASC,
             id ASC
         LIMIT {{}}",
        branches.join("\nUNION ALL\n"),
        discovery_home_candidate_row_columns()
    );
    fetch_discovery_home_rating_candidates_with_sql(datastore, &sql, &args).await
}

/// Leaves out the titles known to be adult (`t` is `discovery_titles`). The
/// flag is on a row every such read already joins by primary key.
const DISCOVERY_TITLE_NOT_ADULT: &str = "t.is_adult = FALSE";

/// One `SELECT DISTINCT i.discovery_title_id` per run the caller may read:
/// the unowned, live items of the public run and, with readable libraries,
/// of the context run. Joined with `UNION`, they are the titles filter
/// options list values from.
fn discovery_filter_option_title_branches(
    public_run_id: Option<&str>,
    context_run_id: Option<&str>,
    readable_library_ids: &[String],
    allowed_media_kinds: &[String],
    include_unresolved: bool,
    leave_out_adult: bool,
    args: &mut Vec<SqlArg>,
) -> Vec<String> {
    let mut branches = Vec::new();
    if let Some(run_id) = public_run_id {
        let mut clauses = vec![
            "i.base_generation_id = {}".to_string(),
            "i.tombstoned_at IS NULL".to_string(),
            "i.owned_in_input = FALSE".to_string(),
        ];
        args.push(SqlArg::Text(run_id.to_string()));
        if !include_unresolved {
            clauses.push("t.resolved = TRUE".to_string());
        }
        if leave_out_adult {
            clauses.push(DISCOVERY_TITLE_NOT_ADULT.to_string());
        }
        append_authoritative_media_kind_filter(&mut clauses, args, "t", allowed_media_kinds, false);
        branches.push(format!(
            "SELECT DISTINCT i.discovery_title_id
             FROM discovery_items i
             JOIN discovery_titles t
               ON t.id = i.discovery_title_id
             WHERE {}",
            clauses.join(" AND ")
        ));
    }
    if let Some(run_id) = context_run_id.filter(|_| !readable_library_ids.is_empty()) {
        let mut clauses = vec![
            "i.base_generation_id = {}".to_string(),
            "i.tombstoned_at IS NULL".to_string(),
            "i.owned_in_input = FALSE".to_string(),
        ];
        args.push(SqlArg::Text(run_id.to_string()));
        if !include_unresolved {
            clauses.push("t.resolved = TRUE".to_string());
        }
        if leave_out_adult {
            clauses.push(DISCOVERY_TITLE_NOT_ADULT.to_string());
        }
        append_authoritative_media_kind_filter(&mut clauses, args, "t", allowed_media_kinds, false);
        clauses.push(library_provenance_exists_clause(
            "i",
            readable_library_ids,
            args,
        ));
        branches.push(format!(
            "SELECT DISTINCT i.discovery_title_id
             FROM discovery_items i
             JOIN discovery_titles t
               ON t.id = i.discovery_title_id
             WHERE {}",
            clauses.join(" AND ")
        ));
    }
    branches
}

async fn fetch_discovery_home_filter_options(
    datastore: &StoreDatastore,
    public_run_id: Option<&str>,
    context_run_id: Option<&str>,
    readable_library_ids: &[String],
    allowed_media_kinds: &[String],
    include_unresolved: bool,
    leave_out_adult: bool,
) -> AppResult<DiscoveryHomeFilterOptions> {
    if allowed_media_kinds.is_empty() {
        return Ok(DiscoveryHomeFilterOptions::default());
    }
    let mut args = Vec::new();
    let branches = discovery_filter_option_title_branches(
        public_run_id,
        context_run_id,
        readable_library_ids,
        allowed_media_kinds,
        include_unresolved,
        leave_out_adult,
        &mut args,
    );
    if branches.is_empty() {
        return Ok(DiscoveryHomeFilterOptions::default());
    }
    let sql = format!(
        "WITH entitled_titles AS (
            {}
         ),
         options AS (
            -- Genres and themes in one pass over the tags; the kind is the
            -- lowercased category, which the filter limits to the two.
            SELECT LOWER(tag.category) AS option_kind, tag.tag_key AS option_key, tag.name AS option_name
            FROM discovery_title_metadata_tags tag
            JOIN entitled_titles entitled
              ON entitled.discovery_title_id = tag.discovery_title_id
            WHERE LOWER(tag.category) IN ('genre', 'theme')
              AND TRIM(tag.tag_key) <> ''
              AND TRIM(tag.name) <> ''
            UNION ALL
            SELECT 'studio' AS option_kind, term.term_value AS option_key, term.term_value AS option_name
            FROM discovery_title_terms term
            JOIN entitled_titles entitled
              ON entitled.discovery_title_id = term.discovery_title_id
            WHERE term.term_kind = 'studio'
              AND TRIM(term.term_value) <> ''
         ),
         deduped_options AS (
            SELECT option_kind,
                   MIN(option_key) AS option_key,
                   MIN(option_name) AS option_name
            FROM options
            GROUP BY option_kind,
                     CASE WHEN option_kind = 'studio' THEN LOWER(option_key) ELSE option_key END
         )
         SELECT option_kind, option_key, option_name
         FROM deduped_options
         ORDER BY option_kind ASC, LOWER(option_name) ASC, option_name ASC, option_key ASC",
        branches.join("\nUNION\n")
    );
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?;
    let mut options = DiscoveryHomeFilterOptions::default();
    for row in rows {
        match row.text("option_kind")?.as_str() {
            "genre" => options.genres.push(DiscoveryCanonicalTagFilterOption {
                key: row.text("option_key")?,
                name: row.text("option_name")?,
            }),
            "theme" => options.themes.push(DiscoveryCanonicalTagFilterOption {
                key: row.text("option_key")?,
                name: row.text("option_name")?,
            }),
            "studio" => options.studio_slugs.push(row.text("option_name")?),
            _ => {}
        }
    }
    Ok(options)
}

#[allow(clippy::too_many_arguments)]
async fn fetch_catalog_public_items(
    datastore: &StoreDatastore,
    run_id: &str,
    owned_library_ids: &[String],
    excluded_identity_keys: &[String],
    media_kind: &str,
    include_unresolved: bool,
    leave_out_adult: bool,
    limit: i64,
) -> AppResult<CatalogDiscoveryCandidatesRecord> {
    let resolved_clause = if include_unresolved {
        ""
    } else {
        " AND t.resolved = TRUE"
    };
    let adult_clause = if leave_out_adult {
        format!(" AND {DISCOVERY_TITLE_NOT_ADULT}")
    } else {
        String::new()
    };
    let mut args = vec![
        SqlArg::Text(run_id.to_string()),
        SqlArg::Text(run_id.to_string()),
    ];
    let owned_clause = if owned_library_ids.is_empty() {
        String::new()
    } else {
        let placeholders = placeholders(owned_library_ids.len());
        args.extend(owned_library_ids.iter().cloned().map(SqlArg::Text));
        format!(
            " AND NOT EXISTS (
                SELECT 1
                FROM titles owned
                WHERE owned.id = t.resolved_title_id
                  AND owned.library_id IN ({placeholders})
             )"
        )
    };
    let excluded_identity_clause = if excluded_identity_keys.is_empty() {
        String::new()
    } else {
        format!(
            " AND {}",
            excluded_identity_keys_clause(
                "CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END",
            )
        )
    };
    let leading_cte =
        prepend_excluded_identity_keys_cte(datastore, &mut args, excluded_identity_keys);
    let sql = format!(
        "WITH {leading_cte}candidates AS (
            SELECT {}, s.sort_index AS section_sort_index, si.sort_index AS section_item_sort_index,
                   ROW_NUMBER() OVER (
                       PARTITION BY CASE WHEN TRIM(t.target_key) = '' THEN i.id ELSE t.target_key END
                       ORDER BY s.sort_index ASC, si.sort_index ASC, i.id ASC
                   ) AS identity_rank
            FROM discovery_section_items si
            JOIN discovery_sections s
              ON s.run_id = si.run_id
             AND s.section_id = si.section_id
            JOIN discovery_items i
              ON i.id = si.item_id
            JOIN discovery_titles t
              ON t.id = i.discovery_title_id
            WHERE si.run_id = {{}}
              AND i.base_generation_id = {{}}
              AND i.tombstoned_at IS NULL
              AND i.owned_in_input = FALSE
              AND s.surface = 'public'
              AND UPPER(TRIM(s.section_type)) <> 'COMPLETE_THE_COLLECTION'
              AND {}
              AND {}
              {owned_clause}
              {excluded_identity_clause}
              {resolved_clause}
              {adult_clause}
         ),
         deduped AS (
            SELECT * FROM candidates WHERE identity_rank = 1
         ),
         ranked AS (
            SELECT *,
                   COUNT(*) OVER () AS total_count
            FROM deduped
         )
         SELECT {}, total_count
         FROM ranked
        ORDER BY section_sort_index ASC, section_item_sort_index ASC, id ASC
        LIMIT {{}}",
        discovery_item_projection(datastore, "i", "t"),
        authoritative_media_kind_clause("t", media_kind),
        displayable_discovery_title_clause(datastore, "t"),
        discovery_item_row_columns()
    );
    args.push(SqlArg::I64(limit));
    fetch_catalog_candidates_with_sql(datastore, &sql, &args, false).await
}

#[allow(clippy::too_many_arguments)]
async fn fetch_catalog_public_sections(
    datastore: &StoreDatastore,
    run_id: &str,
    owned_library_ids: &[String],
    excluded_identity_keys: &[String],
    media_kind: &str,
    include_unresolved: bool,
    leave_out_adult: bool,
    limit_per_section: i64,
) -> AppResult<Vec<CatalogDiscoverySectionCandidatesRecord>> {
    let resolved_clause = if include_unresolved {
        ""
    } else {
        " AND t.resolved = TRUE"
    };
    let adult_clause = if leave_out_adult {
        format!(" AND {DISCOVERY_TITLE_NOT_ADULT}")
    } else {
        String::new()
    };
    let mut args = vec![
        SqlArg::Text(run_id.to_string()),
        SqlArg::Text(run_id.to_string()),
    ];
    let owned_clause = if owned_library_ids.is_empty() {
        String::new()
    } else {
        let placeholders = placeholders(owned_library_ids.len());
        args.extend(owned_library_ids.iter().cloned().map(SqlArg::Text));
        format!(
            " AND NOT EXISTS (
                SELECT 1
                FROM titles owned
                WHERE owned.id = t.resolved_title_id
                  AND owned.library_id IN ({placeholders})
             )"
        )
    };
    let excluded_identity_clause = if excluded_identity_keys.is_empty() {
        String::new()
    } else {
        format!(
            " AND {}",
            excluded_identity_keys_clause(
                "CASE WHEN TRIM(t.target_key) = '' THEN LOWER(i.id) ELSE LOWER(TRIM(t.target_key)) END",
            )
        )
    };
    let leading_cte =
        prepend_excluded_identity_keys_cte(datastore, &mut args, excluded_identity_keys);
    let sql = format!(
        "WITH {leading_cte}candidates AS (
            SELECT {}, s.section_id AS result_section_id,
                   s.section_type AS result_section_type,
                   s.title AS result_section_title,
                   s.sort_index AS section_sort_index,
                   si.sort_index AS section_item_sort_index,
                   ROW_NUMBER() OVER (
                       PARTITION BY s.section_id,
                                    CASE WHEN TRIM(t.target_key) = '' THEN i.id ELSE t.target_key END
                       ORDER BY si.sort_index ASC, i.id ASC
                   ) AS identity_rank
            FROM discovery_section_items si
            JOIN discovery_sections s
              ON s.run_id = si.run_id
             AND s.section_id = si.section_id
            JOIN discovery_items i
              ON i.id = si.item_id
            JOIN discovery_titles t
              ON t.id = i.discovery_title_id
            WHERE si.run_id = {{}}
              AND i.base_generation_id = {{}}
              AND i.tombstoned_at IS NULL
              AND i.owned_in_input = FALSE
              AND s.surface = 'public'
              AND UPPER(TRIM(s.section_type)) <> 'COMPLETE_THE_COLLECTION'
              AND {}
              AND {}
              {owned_clause}
              {excluded_identity_clause}
              {resolved_clause}
              {adult_clause}
         ),
         deduped AS (
            SELECT * FROM candidates WHERE identity_rank = 1
         ),
         ranked AS (
            SELECT *,
                   ROW_NUMBER() OVER (
                       PARTITION BY result_section_id
                       ORDER BY section_sort_index ASC, section_item_sort_index ASC, id ASC
                   ) AS section_rank,
                   COUNT(*) OVER (PARTITION BY result_section_id) AS section_total_count
            FROM deduped
         )
         SELECT {}, result_section_id, result_section_type, result_section_title, section_total_count
         FROM ranked
         WHERE section_rank <= {{}}
        ORDER BY section_sort_index ASC, section_rank ASC, id ASC",
        discovery_item_projection_with_presentation(datastore, "i", "t", false),
        authoritative_media_kind_clause("t", media_kind),
        displayable_discovery_title_clause(datastore, "t"),
        discovery_item_row_columns()
    );
    args.push(SqlArg::I64(limit_per_section));
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?;
    let mut item_metadata = Vec::new();
    let mut items = Vec::new();
    for row in &rows {
        item_metadata.push((
            row.text("result_section_id")?,
            row.text("result_section_type")?,
            row.opt_text("result_section_title")?,
            row.i64("section_total_count")?,
        ));
        items.push(item_from_row(row)?);
    }
    let mut sections = Vec::<CatalogDiscoverySectionCandidatesRecord>::new();
    for (item, (section_id, section_type, title, total_count)) in
        items.into_iter().zip(item_metadata)
    {
        if let Some(section) = sections
            .last_mut()
            .filter(|section| section.section_id == section_id)
        {
            section.items.push(item);
        } else {
            sections.push(CatalogDiscoverySectionCandidatesRecord {
                section_id,
                section_type,
                title,
                total_count,
                items: vec![item],
            });
        }
    }
    Ok(sections)
}

#[allow(clippy::too_many_arguments)]
async fn fetch_catalog_personalized_items(
    datastore: &StoreDatastore,
    run_id: &str,
    readable_library_ids: &[String],
    excluded_identity_keys: &[String],
    media_kind: &str,
    include_unresolved: bool,
    leave_out_adult: bool,
    limit: i64,
) -> AppResult<CatalogDiscoveryCandidatesRecord> {
    if readable_library_ids.is_empty() {
        return Ok(CatalogDiscoveryCandidatesRecord {
            total_count: 0,
            items: Vec::new(),
        });
    }

    let mut args = vec![SqlArg::Text(run_id.to_string())];
    let mut clauses = vec![
        "i.base_generation_id = {}".to_string(),
        "i.tombstoned_at IS NULL".to_string(),
        "i.owned_in_input = FALSE".to_string(),
        authoritative_media_kind_clause("t", media_kind),
        displayable_discovery_title_clause(datastore, "t"),
    ];
    if !include_unresolved {
        clauses.push("t.resolved = TRUE".to_string());
    }
    if leave_out_adult {
        clauses.push(DISCOVERY_TITLE_NOT_ADULT.to_string());
    }
    clauses.push(library_provenance_exists_clause(
        "i",
        readable_library_ids,
        &mut args,
    ));
    if !excluded_identity_keys.is_empty() {
        clauses.push(excluded_identity_keys_clause(DISCOVERY_ROW_IDENTITY_KEY));
    }
    args.push(SqlArg::I64(limit));
    let leading_cte =
        prepend_excluded_identity_keys_cte(datastore, &mut args, excluded_identity_keys);

    let sql = format!(
        "WITH {leading_cte}candidates AS (
            SELECT {},
                   ROW_NUMBER() OVER (
                       PARTITION BY CASE WHEN TRIM(t.target_key) = '' THEN i.id ELSE t.target_key END
                       ORDER BY COALESCE(i.rank_score, -999999999.0) DESC,
                                COALESCE(t.sort_title, t.display_title) ASC,
                                t.target_key ASC
                   ) AS identity_rank
            FROM discovery_items i
            JOIN discovery_titles t
              ON t.id = i.discovery_title_id
            WHERE {}
         ),
         deduped AS (
            SELECT * FROM candidates WHERE identity_rank = 1
         ),
         ranked AS (
            SELECT *,
                   COUNT(*) OVER () AS total_count
            FROM deduped
         )
         SELECT {}, total_count
         FROM ranked
         ORDER BY COALESCE(rank_score, -999999999.0) DESC,
                  COALESCE(sort_title, display_title) ASC,
                  target_key ASC
        LIMIT {{}}",
        discovery_item_projection_with_presentation(datastore, "i", "t", false),
        clauses.join(" AND "),
        discovery_item_row_columns()
    );
    fetch_catalog_candidates_with_sql(datastore, &sql, &args, true).await
}

async fn fetch_catalog_candidates_with_sql(
    datastore: &StoreDatastore,
    sql: &str,
    args: &[SqlArg],
    selection_only: bool,
) -> AppResult<CatalogDiscoveryCandidatesRecord> {
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), sql, args).await?;
    let total_count = rows
        .first()
        .map(|row| row.i64("total_count"))
        .transpose()?
        .unwrap_or_default();
    let mut items = rows
        .iter()
        .map(item_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    let title_ids = discovery_title_ids_from_rows(&rows)?;
    if selection_only {
        hydrate_catalog_selection(datastore, &mut items, &title_ids).await?;
    } else {
        hydrate_discovery_items(datastore, &mut items, &title_ids).await?;
    }
    Ok(CatalogDiscoveryCandidatesRecord { total_count, items })
}

async fn hydrate_catalog_selection(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    title_ids: &[String],
) -> AppResult<()> {
    let mut title_indexes = HashMap::<String, Vec<usize>>::new();
    for (index, title_id) in title_ids.iter().enumerate() {
        title_indexes
            .entry(title_id.clone())
            .or_default()
            .push(index);
    }
    let unique_title_ids = title_indexes.keys().cloned().collect::<Vec<_>>();
    let tags = load_discovery_title_metadata_tags_in_category(
        datastore.read_exec(),
        &unique_title_ids,
        "genre",
    )
    .await?;
    for (title_id, tags) in tags {
        for index in title_indexes.get(&title_id).into_iter().flatten() {
            items[*index].canonical_tags = tags.clone();
        }
    }
    hydrate_title_terms(datastore, items, &unique_title_ids, &title_indexes).await?;
    let item_ids = items.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    let item_indexes = items
        .iter()
        .enumerate()
        .map(|(index, item)| (item.id.clone(), index))
        .collect();
    hydrate_item_subject_links(datastore, items, &item_ids, &item_indexes).await?;
    Ok(())
}

async fn fetch_personalized_facets(
    datastore: &StoreDatastore,
    run_id: &str,
    readable_library_ids: &[String],
    allowed_media_kinds: &[String],
    include_unresolved: bool,
    leave_out_adult: bool,
) -> AppResult<Vec<DiscoveryFacetRecord>> {
    if readable_library_ids.is_empty() || allowed_media_kinds.is_empty() {
        return Ok(Vec::new());
    }

    let mut item_args = vec![SqlArg::Text(run_id.to_string())];
    let mut item_clauses = vec![
        "i.base_generation_id = {}".to_string(),
        "i.tombstoned_at IS NULL".to_string(),
        "i.owned_in_input = FALSE".to_string(),
    ];
    item_clauses.push(library_provenance_exists_clause(
        "i",
        readable_library_ids,
        &mut item_args,
    ));

    let mut title_args = Vec::new();
    let mut title_clauses = vec![
        "t.term_kind = 'facet_term'".to_string(),
        "(LOWER(t.term_value) LIKE 'canonical:genre:%'
          OR LOWER(t.term_value) LIKE 'canonical:theme:%')"
            .to_string(),
    ];
    if !include_unresolved {
        title_clauses.push("dt.resolved = TRUE".to_string());
    }
    if leave_out_adult {
        title_clauses.push("dt.is_adult = FALSE".to_string());
    }
    append_authoritative_media_kind_filter(
        &mut title_clauses,
        &mut title_args,
        "dt",
        allowed_media_kinds,
        false,
    );
    let mut args = item_args;
    args.extend(title_args);

    // SQLite otherwise starts with every facet term, then repeatedly probes the
    // eligible item generation. Materializing the small eligible-item set and
    // using CROSS JOIN keeps the join item-driven without affecting Postgres.
    let sql = match datastore {
        StoreDatastore::Sqlite { .. } => format!(
            "WITH eligible_items AS MATERIALIZED (
                 SELECT i.id, i.discovery_title_id
                 FROM discovery_items i
                 WHERE {}
             )
             SELECT t.term_value AS facet_term,
                    COUNT(DISTINCT i.id) AS local_count
             FROM eligible_items i
             CROSS JOIN discovery_titles dt
             CROSS JOIN discovery_title_terms t
             WHERE dt.id = i.discovery_title_id
               AND t.discovery_title_id = dt.id
               AND {}
             GROUP BY t.term_value
             HAVING COUNT(DISTINCT i.id) > 0
             ORDER BY t.term_value ASC",
            item_clauses.join(" AND "),
            title_clauses.join(" AND "),
        ),
        StoreDatastore::Postgres { .. } => {
            let mut clauses = item_clauses;
            clauses.extend(title_clauses);
            format!(
                "SELECT t.term_value AS facet_term,
                        COUNT(DISTINCT i.id) AS local_count
                 FROM discovery_items i
                 JOIN discovery_titles dt
                   ON dt.id = i.discovery_title_id
                 JOIN discovery_title_terms t
                   ON t.discovery_title_id = dt.id
                 WHERE {}
                 GROUP BY t.term_value
                 HAVING COUNT(DISTINCT i.id) > 0
                 ORDER BY t.term_value ASC",
                clauses.join(" AND ")
            )
        }
    };
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?;
    rows.iter()
        .filter_map(|row| canonical_facet_from_row(run_id, row).transpose())
        .collect()
}

async fn query_discovery_items_page(
    datastore: &StoreDatastore,
    query: &DiscoveryItemsStorageQuery,
) -> AppResult<DiscoveryItemsPageRecord> {
    let Some(sql) = build_discovery_items_sql(datastore, query) else {
        return Ok(DiscoveryItemsPageRecord {
            items: Vec::new(),
            total_count: 0,
        });
    };

    let count_sql = format!(
        "{}
         SELECT COUNT(*) AS total_count
         FROM deduped
         WHERE identity_rank = 1",
        sql.cte_sql
    );
    let total_count = SqlRuntime::fetch_optional(datastore.read_exec(), &count_sql, &sql.args)
        .await?
        .map(|row| row.i64("total_count"))
        .transpose()?
        .unwrap_or_default();
    if total_count == 0 {
        return Ok(DiscoveryItemsPageRecord {
            items: Vec::new(),
            total_count,
        });
    }

    let (page_sql, page_args) = discovery_items_page_sql(datastore, query, sql);
    let items = fetch_items_with_sql(datastore, &page_sql, &page_args).await?;
    Ok(DiscoveryItemsPageRecord { items, total_count })
}

/// One page of the query's items, in browse order.
fn discovery_items_page_sql(
    datastore: &StoreDatastore,
    query: &DiscoveryItemsStorageQuery,
    sql: DiscoveryItemsSql,
) -> (String, Vec<SqlArg>) {
    let mut page_args = sql.args;
    let (ranking_cte, table, order) = discovery_browse_order_sql(datastore, query, &mut page_args);
    page_args.push(SqlArg::I64(query.limit as i64));
    page_args.push(SqlArg::I64(query.offset as i64));
    let page_sql = format!(
        "{}{ranking_cte}
         SELECT {}
         FROM {table}
         WHERE identity_rank = 1
         ORDER BY {order},
                  COALESCE(sort_title, display_title) ASC,
                  target_key ASC, id ASC
         LIMIT {{}}
         OFFSET {{}}",
        sql.cte_sql,
        discovery_item_row_columns()
    );
    (page_sql, page_args)
}

/// The same relevance precedence as the application's rail comparator, without
/// hydrating complete cards before pagination. General item queries keep their
/// original edge-score order when no browse sort was requested.
fn discovery_browse_order_sql(
    datastore: &StoreDatastore,
    query: &DiscoveryItemsStorageQuery,
    args: &mut Vec<SqlArg>,
) -> (String, &'static str, String) {
    use scryer_application::DiscoverySectionSort;
    let Some(sort) = query.sort else {
        return (
            String::new(),
            "deduped",
            "COALESCE(rank_score, -999999999.0) DESC".into(),
        );
    };
    let source_identity = rating_source_identity_sql("sources.source");
    let matched_count = if let Some(run) = &query.context_run_id {
        args.push(SqlArg::Text(run.clone()));
        args.push(excluded_identity_keys_arg(&query.readable_library_ids));
        // SQLite would otherwise read the run's every subject for each item;
        // its CROSS JOIN keeps the item's few links first, each probing the
        // subjects by run and key.
        let (libraries, subjects_join) = match datastore {
            StoreDatastore::Sqlite { .. } => ("SELECT value FROM json_each({})", "CROSS JOIN"),
            StoreDatastore::Postgres { .. } => (
                "SELECT value FROM jsonb_array_elements_text(CAST({} AS JSONB)) AS libraries(value)",
                "JOIN",
            ),
        };
        format!("(SELECT COUNT(*) FROM discovery_item_subject_links links
                  {subjects_join} discovery_submitted_subjects subjects ON subjects.subject_key = links.subject_key
                  WHERE links.item_id = deduped.id AND links.link_type = 'matched'
                    AND subjects.run_id = {{}} AND subjects.library_id IN ({libraries})
                    AND TRIM(COALESCE(subjects.display_title, '')) <> '')")
    } else {
        "0".to_string()
    };
    let cte = format!(", browse_ranked AS (
        SELECT deduped.*,
            {matched_count} AS browse_matched_count,
            (SELECT MAX(CASE WHEN r.normalized <= 1.0 THEN r.normalized * 10.0 ELSE r.normalized END)
             FROM discovery_title_metadata_external_ratings r
             WHERE r.discovery_title_id = deduped.discovery_title_id AND r.normalized > 0) AS browse_external_rating,
            COALESCE((SELECT MAX(COALESCE(r.votes, 0)) FROM discovery_title_metadata_external_ratings r
             WHERE r.discovery_title_id = deduped.discovery_title_id AND r.normalized > 0), 0) AS browse_rating_votes,
            COALESCE((SELECT CASE WHEN r.rating <= 1.0 THEN r.rating * 10.0 ELSE r.rating END
             FROM discovery_title_metadata_rating_summaries r WHERE r.discovery_title_id = deduped.discovery_title_id), 0) AS browse_summary_rating,
            (SELECT COUNT(DISTINCT {source_identity}) FROM (
                SELECT source FROM discovery_title_metadata_rating_sources WHERE discovery_title_id = deduped.discovery_title_id
                UNION SELECT source FROM discovery_title_metadata_external_ratings WHERE discovery_title_id = deduped.discovery_title_id
             ) sources WHERE TRIM(sources.source) <> '') AS browse_rating_sources
        FROM deduped WHERE identity_rank = 1
    )");
    let order = match sort {
        DiscoverySectionSort::Relevance => format!(
            "COALESCE(recommendation_score, 0.0) DESC, browse_matched_count DESC,
             CASE WHEN (browse_summary_rating > 0 OR browse_external_rating IS NOT NULL)
                  AND (browse_rating_sources >= {} OR browse_rating_votes >= {}) THEN 1 ELSE 0 END DESC,
             browse_external_rating DESC NULLS LAST, browse_rating_votes DESC, browse_summary_rating DESC,
             COALESCE(base_rank, 0.0) DESC, COALESCE(rank_score, 0.0) DESC, sort_index ASC",
            scryer_application::DISCOVERY_MIN_CREDIBLE_RATING_SOURCE_COUNT,
            scryer_application::DISCOVERY_CREDIBLE_RATING_MIN_VOTES,
        ),
        DiscoverySectionSort::Popularity => "COALESCE(base_rank, 0.0) DESC".into(),
        DiscoverySectionSort::Rating => "COALESCE(browse_external_rating, NULLIF(browse_summary_rating, 0)) DESC NULLS LAST".into(),
        DiscoverySectionSort::ReleaseDate => "year DESC NULLS LAST".into(),
        DiscoverySectionSort::Title => "LOWER(COALESCE(sort_title, display_title)) ASC".into(),
    };
    (cte, "browse_ranked", order)
}

fn build_discovery_items_sql(
    datastore: &StoreDatastore,
    query: &DiscoveryItemsStorageQuery,
) -> Option<DiscoveryItemsSql> {
    if query.allowed_media_kinds.is_empty() {
        return None;
    }

    let mut args = Vec::new();
    let mut sources = Vec::new();
    // The home filter bar reads the joined title row, so it narrows each
    // source where `t` is in scope rather than the projected union.
    let home_filter_clause = |args: &mut Vec<SqlArg>| {
        let mut clauses = Vec::new();
        append_discovery_home_filters(datastore, &mut clauses, args, &query.home_filters);
        if let Some((kind, label)) = &query.browse_label {
            append_canonical_facet_filter(&mut clauses, args, kind, std::slice::from_ref(label));
        }
        let mut clause = format!(" AND {}", clauses.join(" AND "));
        clause.push_str(&target_key_norm_pushdown_clause(
            datastore,
            args,
            &query.filters,
        ));
        clause
    };
    if let Some(context_run_id) = query.context_run_id.as_deref()
        && !query.readable_library_ids.is_empty()
    {
        let mut source_args = vec![SqlArg::Text(context_run_id.to_string())];
        let provenance_clause =
            library_provenance_exists_clause("i", &query.readable_library_ids, &mut source_args);
        let filter_clause = home_filter_clause(&mut source_args);
        args.extend(source_args);
        sources.push(format!(
            "SELECT {}, 0 AS source_priority
             FROM discovery_items i
             JOIN discovery_titles t
               ON t.id = i.discovery_title_id
             WHERE i.base_generation_id = {{}}
               AND i.tombstoned_at IS NULL
               AND {provenance_clause}{filter_clause}",
            discovery_item_projection(datastore, "i", "t")
        ));
    }
    if let Some(public_run_id) = query.public_run_id.as_deref() {
        args.push(SqlArg::Text(public_run_id.to_string()));
        let filter_clause = home_filter_clause(&mut args);
        sources.push(format!(
            "SELECT {}, 1 AS source_priority
             FROM discovery_items i
             JOIN discovery_titles t
               ON t.id = i.discovery_title_id
             WHERE i.base_generation_id = {{}}
               AND i.tombstoned_at IS NULL{filter_clause}",
            discovery_item_projection(datastore, "i", "t")
        ));
    }
    if sources.is_empty() {
        return None;
    }

    let mut clauses = Vec::new();
    append_authoritative_media_kind_filter(
        &mut clauses,
        &mut args,
        "i",
        &query.allowed_media_kinds,
        query.home_filters.anime_films_as_movies,
    );
    append_discovery_items_filters(&mut clauses, &mut args, &query.filters);
    if !query.excluded_identity_keys.is_empty() {
        clauses.push(excluded_identity_keys_clause("LOWER(TRIM(i.target_key))"));
    }
    let json_values = match datastore {
        StoreDatastore::Sqlite { .. } => "SELECT value FROM json_each({})",
        StoreDatastore::Postgres { .. } => {
            "SELECT value FROM jsonb_array_elements_text(CAST({} AS JSONB)) AS values_list(value)"
        }
    };
    if !query.excluded_title_ids.is_empty() {
        clauses.push(format!(
            "(i.resolved_title_id IS NULL OR i.resolved_title_id NOT IN ({json_values}))"
        ));
        args.push(excluded_identity_keys_arg(&query.excluded_title_ids));
    }
    if !query.requested_keys.is_empty() {
        // Target keys use source:kind:id; request identity uses the authoritative
        // media kind, so anime never collides with an unrelated movie or series.
        let identity = match datastore {
            StoreDatastore::Sqlite { .. } => {
                "LOWER(COALESCE(NULLIF(TRIM(i.content_type), ''), i.target_kind) || ':' || SUBSTR(i.target_key, 1, INSTR(i.target_key, ':') - 1) || ':' || SUBSTR(SUBSTR(i.target_key, INSTR(i.target_key, ':') + 1), INSTR(SUBSTR(i.target_key, INSTR(i.target_key, ':') + 1), ':') + 1))"
            }
            StoreDatastore::Postgres { .. } => {
                "LOWER(COALESCE(NULLIF(TRIM(i.content_type), ''), i.target_kind) || ':' || split_part(i.target_key, ':', 1) || ':' || substring(i.target_key FROM '^[^:]+:[^:]+:(.*)$'))"
            }
        };
        clauses.push(format!("COALESCE({identity}, '') NOT IN ({json_values})"));
        args.push(excluded_identity_keys_arg(&query.requested_keys));
    }
    let exclusion_cte =
        prepend_excluded_identity_keys_cte(datastore, &mut args, &query.excluded_identity_keys);
    let where_clause = if clauses.is_empty() {
        "1 = 1".to_string()
    } else {
        clauses.join(" AND ")
    };

    Some(DiscoveryItemsSql {
        cte_sql: format!(
            "WITH {exclusion_cte}visible AS (
                {}
             ),
             filtered AS (
                SELECT *
                FROM visible i
                WHERE {where_clause}
             ),
             deduped AS (
                SELECT *,
                       ROW_NUMBER() OVER (
                           PARTITION BY CASE WHEN TRIM(target_key) = '' THEN id ELSE target_key END
                           ORDER BY source_priority ASC,
                                    COALESCE(rank_score, -999999999.0) DESC,
                                    COALESCE(sort_title, display_title) ASC,
                                    target_key ASC, id ASC
                       ) AS identity_rank
                FROM filtered
             )",
            sources.join(" UNION ALL ")
        ),
        args,
    })
}

/// On SQLite, narrows each item source to the requested target keys through
/// the title's stored key norm, so a key lookup reads only that key's items.
/// `LOWER(i.target_key)` equal to a trimmed, lowercased key means the item key
/// has no surrounding whitespace and its ASCII lowercase is that key, which is
/// exactly the norm its title row was stored under. The `LOWER(i.target_key)`
/// filter stays applied afterwards. Postgres `LOWER` folds non-ASCII letters,
/// so it keeps the plain filter.
fn target_key_norm_pushdown_clause(
    datastore: &StoreDatastore,
    args: &mut Vec<SqlArg>,
    filters: &scryer_application::DiscoveryItemsQuery,
) -> String {
    if !matches!(datastore, StoreDatastore::Sqlite { .. }) {
        return String::new();
    }
    let target_keys = normalized_filter_values(&filters.target_keys);
    if target_keys.is_empty() {
        return String::new();
    }
    let placeholders = placeholders(target_keys.len());
    args.extend(target_keys.into_iter().map(SqlArg::Text));
    format!(" AND t.target_key_norm IN ({placeholders})")
}

fn append_discovery_home_filters(
    datastore: &StoreDatastore,
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
    filters: &DiscoveryHomeFilters,
) {
    let clause_count = clauses.len();
    append_authoritative_media_kind_filter(
        clauses,
        args,
        "t",
        &filters.content_types,
        filters.anime_films_as_movies,
    );
    if filters.leave_out_adult {
        clauses.push(DISCOVERY_TITLE_NOT_ADULT.to_string());
    }
    append_canonical_tag_key_filter(clauses, args, "genre", &filters.genre_tag_keys);
    append_canonical_tag_key_filter(clauses, args, "theme", &filters.theme_tag_keys);
    append_term_filter(clauses, args, "studio", &filters.studio_slugs);
    if let Some(minimum_year) = filters.minimum_year {
        clauses.push("(t.year IS NULL OR t.year >= {})".to_string());
        args.push(SqlArg::I32(minimum_year));
    }
    if let Some(maximum_year) = filters.maximum_year {
        clauses.push("(t.year IS NULL OR t.year <= {})".to_string());
        args.push(SqlArg::I32(maximum_year));
    }
    if let Some(minimum_rating) = filters.minimum_rating.filter(|value| value.is_finite()) {
        clauses.push(
            "COALESCE(
                (
                    SELECT MAX(CASE WHEN external.normalized <= 1.0
                                    THEN external.normalized * 10.0
                                    ELSE external.normalized END)
                    FROM discovery_title_metadata_external_ratings external
                    WHERE external.discovery_title_id = i.discovery_title_id
                      AND external.normalized IS NOT NULL
                      AND external.normalized > 0
                ),
                (
                    SELECT CASE WHEN rating_summary.rating <= 1.0
                                THEN rating_summary.rating * 10.0
                                ELSE rating_summary.rating END
                    FROM discovery_title_metadata_rating_summaries rating_summary
                    WHERE rating_summary.discovery_title_id = i.discovery_title_id
                )
             ) >= {}"
                .to_string(),
        );
        args.push(SqlArg::F64(minimum_rating));
    }
    super::condition_sql::push_discovery_condition_clauses(
        &filters.conditions,
        TitleCatalogSqlDialect::for_datastore(datastore),
        clauses,
        args,
    );
    if clauses.len() == clause_count {
        clauses.push("TRUE".to_string());
    }
}

fn append_discovery_items_filters(
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
    query: &scryer_application::DiscoveryItemsQuery,
) {
    if !query.include_owned {
        clauses.push("i.owned_in_input = FALSE".to_string());
    }
    if !query.include_unresolved {
        clauses.push("i.resolved = TRUE".to_string());
    }
    if let Some(query_text) = query
        .query
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        let pattern = escaped_like_pattern(query_text);
        let text_columns = [
            "i.display_title",
            "i.original_title",
            "i.sort_title",
            "i.overview",
            "i.tmdb_collection_name",
        ];
        clauses.push(format!(
            "({})",
            text_columns
                .iter()
                .map(|column| {
                    args.push(SqlArg::Text(pattern.clone()));
                    format!("LOWER(COALESCE({column}, '')) LIKE {{}} ESCAPE '\\'")
                })
                .collect::<Vec<_>>()
                .join(" OR ")
        ));
    }
    let target_keys = normalized_filter_values(&query.target_keys);
    if !target_keys.is_empty() {
        let placeholders = placeholders(target_keys.len());
        args.extend(target_keys.into_iter().map(SqlArg::Text));
        clauses.push(format!("LOWER(i.target_key) IN ({placeholders})"));
    }
    append_term_filter(clauses, args, "media_kind", &query.target_kinds);
    append_source_filter(clauses, args, &query.sources);
    append_term_filter(clauses, args, "relation_type", &query.relation_types);
    append_term_filter(clauses, args, "relation_subtype", &query.relation_subtypes);
    append_canonical_facet_filter(clauses, args, "genre", &query.genres);
    append_term_filter(clauses, args, "status_tag", &query.status_tags);
    append_term_filter(clauses, args, "facet_term", &query.facet_terms);
}

fn append_term_filter(
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
    term_kind: &str,
    filters: &[String],
) {
    let values = normalized_filter_values(filters);
    if values.is_empty() {
        return;
    }
    let placeholders = placeholders(values.len());
    args.extend(values.into_iter().map(SqlArg::Text));
    clauses.push(format!(
        "EXISTS (
            SELECT 1
            FROM discovery_title_terms t
            WHERE t.discovery_title_id = i.discovery_title_id
              AND t.term_kind = '{term_kind}'
              AND LOWER(t.term_value) IN ({placeholders})
         )"
    ));
}

fn append_canonical_tag_key_filter(
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
    category: &str,
    keys: &[String],
) {
    if keys.is_empty() {
        return;
    }
    let placeholders = placeholders(keys.len());
    args.push(SqlArg::Text(category.trim().to_ascii_lowercase()));
    args.extend(keys.iter().cloned().map(SqlArg::Text));
    clauses.push(format!(
        "EXISTS (
            SELECT 1
            FROM discovery_title_metadata_tags tag
            WHERE tag.discovery_title_id = i.discovery_title_id
              AND LOWER(tag.category) = {{}}
              AND tag.tag_key IN ({placeholders})
         )"
    ));
}

fn append_canonical_facet_filter(
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
    kind: &str,
    filters: &[String],
) {
    let values = canonical_facet_filter_values(kind, filters);
    if values.is_empty() {
        return;
    }
    let placeholders = placeholders(values.len());
    args.push(SqlArg::Text(kind.trim().to_ascii_lowercase()));
    args.extend(values.iter().cloned().map(SqlArg::Text));
    args.extend(values.into_iter().map(SqlArg::Text));
    clauses.push(format!(
        "EXISTS (
            SELECT 1
            FROM discovery_title_metadata_tags tag
            WHERE tag.discovery_title_id = i.discovery_title_id
              AND LOWER(tag.category) = {{}}
              AND (
                    LOWER(tag.tag_key) IN ({placeholders})
                    OR LOWER(tag.name) IN ({placeholders})
              )
         )"
    ));
}

fn canonical_facet_filter_values(kind: &str, filters: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut values = Vec::new();
    for filter in filters {
        let normalized = filter.trim().to_ascii_lowercase();
        if normalized.is_empty() {
            continue;
        }
        if seen.insert(normalized.clone()) {
            values.push(normalized.clone());
        }
        if normalized.starts_with(&format!("canonical:{kind}:")) {
            continue;
        }
        let parts = normalized
            .split(|character: char| !character.is_ascii_alphanumeric())
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>();
        if parts.is_empty() {
            continue;
        }
        for separator in ["_", "-", " "] {
            let value = format!("canonical:{kind}:{}", parts.join(separator));
            if seen.insert(value.clone()) {
                values.push(value);
            }
        }
    }
    values
}

fn append_source_filter(clauses: &mut Vec<String>, args: &mut Vec<SqlArg>, filters: &[String]) {
    let values = normalized_filter_values(filters);
    if values.is_empty() {
        return;
    }
    let best_source_placeholders = placeholders(values.len());
    args.extend(values.iter().cloned().map(SqlArg::Text));
    let source_term_placeholders = placeholders(values.len());
    args.extend(values.into_iter().map(SqlArg::Text));
    clauses.push(format!(
        "(LOWER(COALESCE(i.best_source, '')) IN ({best_source_placeholders})
          OR EXISTS (
            SELECT 1
            FROM discovery_title_terms t
            WHERE t.discovery_title_id = i.discovery_title_id
              AND t.term_kind = 'source'
              AND LOWER(t.term_value) IN ({source_term_placeholders})
          ))"
    ));
}

fn normalized_filter_values(values: &[String]) -> Vec<String> {
    let mut seen = HashSet::new();
    values
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .filter(|value| !value.is_empty() && seen.insert(value.clone()))
        .collect()
}

fn escaped_like_pattern(value: &str) -> String {
    let mut pattern = String::from("%");
    for character in value.trim().to_ascii_lowercase().chars() {
        if matches!(character, '\\' | '%' | '_') {
            pattern.push('\\');
        }
        pattern.push(character);
    }
    pattern.push('%');
    pattern
}

fn library_provenance_exists_clause(
    item_alias: &str,
    readable_library_ids: &[String],
    args: &mut Vec<SqlArg>,
) -> String {
    let placeholders = placeholders(readable_library_ids.len());
    args.extend(readable_library_ids.iter().cloned().map(SqlArg::Text));
    format!(
        "EXISTS (
            SELECT 1
            FROM discovery_item_library_provenance p
            WHERE p.item_id = {item_alias}.id
              AND p.library_id IN ({placeholders})
         )"
    )
}

fn authoritative_media_kind_clause(item_alias: &str, media_kind: &str) -> String {
    format!(
        "LOWER(COALESCE(NULLIF(TRIM({item_alias}.content_type), ''), {item_alias}.target_kind)) = '{media_kind}'"
    )
}

fn append_authoritative_media_kind_filter(
    clauses: &mut Vec<String>,
    args: &mut Vec<SqlArg>,
    item_alias: &str,
    media_kinds: &[String],
    anime_films_as_movies: bool,
) {
    let media_kinds = normalized_filter_values(media_kinds);
    if media_kinds.is_empty() {
        return;
    }
    let lists = |wanted: &str| media_kinds.iter().any(|media_kind| media_kind == wanted);
    let anime_films = anime_films_as_movies && lists("movie") && !lists("anime");
    let placeholders = placeholders(media_kinds.len());
    args.extend(media_kinds.into_iter().map(SqlArg::Text));
    let kind = format!(
        "LOWER(COALESCE(NULLIF(TRIM({item_alias}.content_type), ''), {item_alias}.target_kind))"
    );
    clauses.push(if anime_films {
        format!(
            "({kind} IN ({placeholders})
              OR ({kind} = 'anime' AND LOWER(TRIM({item_alias}.target_kind)) = 'movie'))"
        )
    } else {
        format!("{kind} IN ({placeholders})")
    });
}

/// The items that share a movie collection with a title of a readable library.
///
/// The gateway names the collection (`collection:tmdb:<id>`) only when a title
/// it was sent is in it, but merges that over everything the item matched. An
/// item that also matched a title outside the readable libraries is left out:
/// the shared collection may be that title's.
fn shared_collection_clause(
    item_alias: &str,
    readable_library_ids: &[String],
    args: &mut Vec<SqlArg>,
) -> String {
    let placeholders = placeholders(readable_library_ids.len());
    for _ in 0..2 {
        args.extend(readable_library_ids.iter().cloned().map(SqlArg::Text));
    }
    format!(
        "EXISTS (
            SELECT 1
            FROM discovery_title_terms t
            WHERE t.discovery_title_id = {item_alias}.discovery_title_id
              AND t.term_kind = 'relation_subtype'
              AND t.term_value LIKE 'collection:tmdb:_%'
         )
         AND NOT EXISTS (
            SELECT 1
            FROM discovery_item_library_provenance unread
            WHERE unread.item_id = {item_alias}.id
              AND unread.library_id <> ''
              AND unread.library_id NOT IN ({placeholders})
              AND NOT EXISTS (
                SELECT 1
                FROM discovery_item_library_provenance readable
                WHERE readable.item_id = unread.item_id
                  AND readable.subject_key = unread.subject_key
                  AND readable.library_id IN ({placeholders})
              )
         )"
    )
}

async fn fetch_items_with_sql(
    datastore: &StoreDatastore,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<DiscoveryItemRecord>> {
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), sql, args).await?;
    let mut items = rows
        .iter()
        .map(item_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    let title_ids = discovery_title_ids_from_rows(&rows)?;
    hydrate_discovery_items(datastore, &mut items, &title_ids).await?;
    Ok(items)
}

async fn fetch_discovery_home_candidates_with_sql(
    datastore: &StoreDatastore,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<DiscoveryHomeCandidate>> {
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), sql, args).await?;
    let mut candidates = rows
        .iter()
        .map(home_candidate_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    hydrate_discovery_home_candidate_selection(datastore, &mut candidates).await?;
    Ok(candidates)
}

async fn fetch_discovery_home_rating_candidates_with_sql(
    datastore: &StoreDatastore,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<DiscoveryHomeCandidate>> {
    let rows = SqlRuntime::fetch_all(datastore.read_exec(), sql, args).await?;
    let mut candidates = rows
        .iter()
        .map(home_candidate_from_row)
        .collect::<AppResult<Vec<_>>>()?;
    hydrate_discovery_home_candidate_ratings(datastore, &mut candidates).await?;
    hydrate_discovery_home_candidate_facts(datastore, &mut candidates).await?;
    Ok(candidates)
}

fn home_candidate_from_row(row: &SqlRow) -> AppResult<DiscoveryHomeCandidate> {
    Ok(DiscoveryHomeCandidate {
        item: item_from_row(row)?,
        discovery_title_id: row.text("discovery_title_id")?,
        matched_subjects: Vec::new(),
        affinity_terms: Vec::new(),
        relation_kinds: Vec::new(),
        relation_subtypes: Vec::new(),
        release_states: Vec::new(),
        programme_types: Vec::new(),
        has_hero_backdrop: row.bool("has_hero_backdrop")?,
        rating_source_count: 0,
        best_external_rating: None,
        best_external_rating_votes: 0,
    })
}

/// The kinds of term selection reads for a pool.
#[derive(Clone, Copy)]
enum SelectionTermKind {
    /// For affinity.
    FacetTerm,
    /// For what continues a watched title.
    RelationType,
    /// For what shares a collection with a library title.
    RelationSubtype,
    /// For whether the title is out yet.
    StatusTag,
}

impl SelectionTermKind {
    fn from_stored(value: &str) -> Option<Self> {
        match value {
            "facet_term" => Some(Self::FacetTerm),
            "relation_type" => Some(Self::RelationType),
            "relation_subtype" => Some(Self::RelationSubtype),
            "status_tag" => Some(Self::StatusTag),
            _ => None,
        }
    }

    /// Adds the term to every candidate in `indexes`, decoded where it has a
    /// type.
    fn record(self, value: &str, candidates: &mut [DiscoveryHomeCandidate], indexes: &[usize]) {
        for index in indexes {
            let candidate = &mut candidates[*index];
            match self {
                Self::FacetTerm => {
                    candidate
                        .programme_types
                        .extend(DiscoveryProgrammeType::from_facet_term(value));
                    candidate.affinity_terms.push(value.to_string());
                }
                Self::RelationType => candidate
                    .relation_kinds
                    .push(DiscoveryRelationKind::from_wire(value)),
                Self::RelationSubtype => candidate
                    .relation_subtypes
                    .push(DiscoveryRelationSubtype::from_wire(value)),
                Self::StatusTag => candidate
                    .release_states
                    .extend(DiscoveryReleaseState::from_wire(value)),
            }
        }
    }
}

/// The terms selection reads for a pool, one for each [`SelectionTermKind`].
/// One title and term kind at a time, in the order
/// `idx_discovery_title_terms_title` keeps them.
const HOME_CANDIDATE_SELECTION_TERMS_SQL: &str =
    "SELECT discovery_title_id, term_kind, term_value, sort_index
     FROM discovery_title_terms
     WHERE discovery_title_id IN ({})
       AND term_kind IN ('facet_term', 'relation_type', 'relation_subtype', 'status_tag')
     ORDER BY discovery_title_id ASC, term_kind ASC, sort_index ASC, term_value ASC";

async fn hydrate_discovery_home_candidate_selection(
    datastore: &StoreDatastore,
    candidates: &mut [DiscoveryHomeCandidate],
) -> AppResult<()> {
    if candidates.is_empty() {
        return Ok(());
    }
    hydrate_discovery_home_candidate_ratings(datastore, candidates).await?;
    let mut title_indexes = HashMap::<String, Vec<usize>>::new();
    let mut item_indexes = HashMap::<String, Vec<usize>>::new();
    for (index, candidate) in candidates.iter().enumerate() {
        title_indexes
            .entry(candidate.discovery_title_id.clone())
            .or_default()
            .push(index);
        item_indexes
            .entry(candidate.item.id.clone())
            .or_default()
            .push(index);
    }
    let mut title_ids = title_indexes.keys().cloned().collect::<Vec<_>>();
    title_ids.sort();
    let mut item_ids = item_indexes.keys().cloned().collect::<Vec<_>>();
    item_ids.sort();

    let term_rows =
        fetch_child_rows(datastore, HOME_CANDIDATE_SELECTION_TERMS_SQL, &title_ids).await?;
    for row in term_rows {
        let title_id = row.text("discovery_title_id")?;
        let Some(indexes) = title_indexes.get(&title_id) else {
            continue;
        };
        let term_value = row.text("term_value")?;
        let Some(kind) = SelectionTermKind::from_stored(&row.text("term_kind")?) else {
            continue;
        };
        kind.record(&term_value, candidates, indexes);
    }

    // Genre provenance for the corroboration gate. A canonical genre facet term
    // carries no confidence and no sources, so "Crime" asserted by a single
    // AniList tag is indistinguishable from "Crime" on a provider genre list
    // until the tag rows are read. Genres only: the theme rails do not gate on
    // corroboration, and loading every category here would multiply the
    // source/source-key joins across the whole pool for no gain.
    let genre_tags_by_title =
        load_discovery_title_metadata_tags_in_category(datastore.read_exec(), &title_ids, "genre")
            .await?;
    for (title_id, tags) in genre_tags_by_title {
        let Some(indexes) = title_indexes.get(&title_id) else {
            continue;
        };
        for index in indexes {
            candidates[*index].item.canonical_tags = tags.clone();
        }
    }

    let matched_rows = fetch_rows_for_ids(
        datastore,
        "SELECT item_id, subject_key, closeness
         FROM discovery_item_subject_links
         WHERE link_type = {}
           AND item_id IN ({ids})
         ORDER BY item_id ASC, sort_index ASC",
        &[DiscoverySubjectLinkType::Matched.sql_arg()],
        &item_ids,
    )
    .await?;
    for row in matched_rows {
        let item_id = row.text("item_id")?;
        let Some(indexes) = item_indexes.get(&item_id) else {
            continue;
        };
        let subject = DiscoveryMatchedSubject {
            key: row.text("subject_key")?,
            closeness: row.opt_f64("closeness")?,
        };
        for index in indexes {
            candidates[*index].matched_subjects.push(subject.clone());
        }
    }
    Ok(())
}

/// The terms a public or Top Rated candidate is screened by: what it is related
/// as, how far along its release is, and the genres that name a programme type.
/// Served by `idx_discovery_title_terms_title`.
fn home_candidate_fact_terms_sql() -> String {
    let programme_terms = DiscoveryProgrammeType::FACET_TERMS
        .map(|term| format!("'{term}'"))
        .join(", ");
    format!(
        "SELECT discovery_title_id, term_kind, term_value, sort_index
         FROM discovery_title_terms
         WHERE discovery_title_id IN ({{}})
           AND term_kind IN ('facet_term', 'relation_type', 'relation_subtype', 'status_tag')
           AND (term_kind <> 'facet_term' OR term_value IN ({programme_terms}))
         ORDER BY discovery_title_id ASC, term_kind ASC, sort_index ASC, term_value ASC"
    )
}

/// What candidates outside the personalized pool are screened by, which needs
/// a handful of their terms.
async fn hydrate_discovery_home_candidate_facts(
    datastore: &StoreDatastore,
    candidates: &mut [DiscoveryHomeCandidate],
) -> AppResult<()> {
    if candidates.is_empty() {
        return Ok(());
    }
    let mut title_indexes = HashMap::<String, Vec<usize>>::new();
    for (index, candidate) in candidates.iter().enumerate() {
        title_indexes
            .entry(candidate.discovery_title_id.clone())
            .or_default()
            .push(index);
    }
    let mut title_ids = title_indexes.keys().cloned().collect::<Vec<_>>();
    title_ids.sort();
    for row in fetch_child_rows(datastore, &home_candidate_fact_terms_sql(), &title_ids).await? {
        let title_id = row.text("discovery_title_id")?;
        let Some(indexes) = title_indexes.get(&title_id) else {
            continue;
        };
        let Some(kind) = SelectionTermKind::from_stored(&row.text("term_kind")?) else {
            continue;
        };
        let term_value = row.text("term_value")?;
        match kind {
            // Only some of a title's facets are read here, too few to rank by.
            SelectionTermKind::FacetTerm => {
                let programme_type = DiscoveryProgrammeType::from_facet_term(&term_value);
                for index in indexes {
                    candidates[*index].programme_types.extend(programme_type);
                }
            }
            SelectionTermKind::RelationType
            | SelectionTermKind::RelationSubtype
            | SelectionTermKind::StatusTag => kind.record(&term_value, candidates, indexes),
        }
    }
    Ok(())
}

async fn hydrate_discovery_home_candidate_ratings(
    datastore: &StoreDatastore,
    candidates: &mut [DiscoveryHomeCandidate],
) -> AppResult<()> {
    if candidates.is_empty() {
        return Ok(());
    }
    let mut title_indexes = HashMap::<String, Vec<usize>>::new();
    for (index, candidate) in candidates.iter().enumerate() {
        title_indexes
            .entry(candidate.discovery_title_id.clone())
            .or_default()
            .push(index);
    }
    let mut title_ids = title_indexes.keys().cloned().collect::<Vec<_>>();
    title_ids.sort();
    let source_identity = rating_source_identity_sql("sources.source");
    let rows = fetch_child_rows(
        datastore,
        &format!(
            "SELECT t.id AS discovery_title_id,
                    summary.rating AS rating,
                    COALESCE((
                        SELECT COUNT(DISTINCT {source_identity})
                        FROM (
                            SELECT source
                            FROM discovery_title_metadata_rating_sources
                            WHERE discovery_title_id = t.id
                            UNION
                            SELECT source
                            FROM discovery_title_metadata_external_ratings
                            WHERE discovery_title_id = t.id
                        ) sources
                        WHERE TRIM(sources.source) <> ''
                    ), 0) AS rating_source_count,
                    (
                        SELECT MAX(CASE WHEN external.normalized <= 1.0
                                        THEN external.normalized * 10.0
                                        ELSE external.normalized END)
                        FROM discovery_title_metadata_external_ratings external
                        WHERE external.discovery_title_id = t.id
                          AND external.normalized IS NOT NULL
                          AND external.normalized > 0
                    ) AS best_external_rating,
                    COALESCE((
                        SELECT MAX(COALESCE(external.votes, 0))
                        FROM discovery_title_metadata_external_ratings external
                        WHERE external.discovery_title_id = t.id
                          AND external.normalized IS NOT NULL
                          AND external.normalized > 0
                    ), 0) AS best_external_rating_votes
             FROM discovery_titles t
             LEFT JOIN discovery_title_metadata_rating_summaries summary
               ON summary.discovery_title_id = t.id
             WHERE t.id IN ({{}})"
        ),
        &title_ids,
    )
    .await?;
    for row in rows {
        let title_id = row.text("discovery_title_id")?;
        let Some(indexes) = title_indexes.get(&title_id) else {
            continue;
        };
        for index in indexes {
            candidates[*index].item.rating = row.opt_f64("rating")?;
            candidates[*index].rating_source_count = row.i64("rating_source_count")? as i32;
            candidates[*index].best_external_rating = row.opt_f64("best_external_rating")?;
            candidates[*index].best_external_rating_votes =
                row.i64("best_external_rating_votes")? as i32;
        }
    }
    Ok(())
}

fn rating_source_identity_sql(column: &str) -> String {
    let normalized = normalized_rating_source_sql(column);
    format!(
        "CASE {normalized}
            WHEN 'rottentomatoes' THEN 'tomatoes'
            WHEN 'audience' THEN 'tomatoes'
            WHEN 'popcorn' THEN 'tomatoes'
            WHEN 'popcornmeter' THEN 'tomatoes'
            WHEN 'mcuser' THEN 'metacritic'
            WHEN 'metacriticuser' THEN 'metacritic'
            WHEN 'themoviedb' THEN 'tmdb'
            WHEN 'thetvdb' THEN 'tvdb'
            WHEN 'myanimelist' THEN 'mal'
            WHEN 'myanimelistnet' THEN 'mal'
            ELSE {normalized}
         END"
    )
}

fn normalized_rating_source_sql(column: &str) -> String {
    format!(
        "LOWER(REPLACE(REPLACE(REPLACE(REPLACE(REPLACE({column}, ' ', ''), '.', ''), '-', ''), '_', ''), '/', ''))"
    )
}

async fn hydrate_discovery_home_candidates(
    datastore: &StoreDatastore,
    candidates: &mut [DiscoveryHomeCandidate],
) -> AppResult<()> {
    hydrate_discovery_home_candidates_with_counts(datastore, candidates)
        .await
        .map(|_| ())
}

async fn hydrate_discovery_home_hero(
    datastore: &StoreDatastore,
    candidate: &mut DiscoveryHomeCandidate,
) -> AppResult<()> {
    let started_at = Instant::now();
    let item_ids = [candidate.item.id.clone()];
    let rows = fetch_child_rows(
        datastore,
        "SELECT i.id, i.discovery_title_id, t.background_url, t.overview
         FROM discovery_items i
         JOIN discovery_titles t
           ON t.id = i.discovery_title_id
         WHERE i.id IN ({})",
        &item_ids,
    )
    .await?;
    let row = rows.first().ok_or_else(|| {
        AppError::Repository(format!(
            "selected discovery-home hero {} no longer exists",
            candidate.item.id
        ))
    })?;
    let discovery_title_id = row.text("discovery_title_id")?;
    if discovery_title_id != candidate.discovery_title_id {
        return Err(AppError::Repository(format!(
            "selected discovery-home hero {} changed titles during hydration",
            candidate.item.id
        )));
    }
    candidate.item.background_url = row.opt_text("background_url")?;
    candidate.item.overview = row.opt_text("overview")?;
    let title_ids = [candidate.discovery_title_id.clone()];
    let ratings = load_discovery_title_metadata_ratings(datastore.read_exec(), &title_ids).await?;
    if let Some(rating) = ratings.get(&candidate.discovery_title_id) {
        candidate.item.rating = rating.rating;
        candidate.item.rating_sources = rating.rating_sources.clone();
        candidate.item.external_ratings = rating.external_ratings.clone();
    }
    candidate.item.content_ratings = load_content_ratings(
        datastore.read_exec(),
        &DISCOVERY_CONTENT_RATINGS,
        &title_ids,
    )
    .await?
    .remove(&candidate.discovery_title_id)
    .unwrap_or_default();
    let mut tags = load_discovery_title_metadata_tags(datastore.read_exec(), &title_ids).await?;
    candidate.item.canonical_tags = tags
        .remove(&candidate.discovery_title_id)
        .unwrap_or_default()
        .into_iter()
        .filter(|tag| tag.category.eq_ignore_ascii_case("genre"))
        .collect();
    debug!(
        operation = "discovery_home",
        stage = "hero_presentation_hydration_children",
        selected_item_count = 1,
        selected_title_count = 1,
        canonical_tag_rows = candidate.item.canonical_tags.len(),
        title_term_rows = 0,
        rating_summary_rows = usize::from(candidate.item.rating.is_some()),
        rating_source_rows = candidate.item.rating_sources.len(),
        external_rating_rows = candidate.item.external_ratings.len(),
        elapsed_ms = started_at.elapsed().as_millis(),
        "discovery home hero presentation metadata hydrated"
    );
    Ok(())
}

async fn hydrate_discovery_home_candidates_with_counts(
    datastore: &StoreDatastore,
    candidates: &mut [DiscoveryHomeCandidate],
) -> AppResult<DiscoveryItemHydrationCounts> {
    if candidates.is_empty() {
        return Ok(DiscoveryItemHydrationCounts::default());
    }
    let started_at = Instant::now();
    let item_ids = candidates
        .iter()
        .map(|candidate| candidate.item.id.clone())
        .collect::<Vec<_>>();
    let resolved_title_rows = fetch_child_rows(
        datastore,
        "SELECT id, discovery_title_id
         FROM discovery_items
         WHERE id IN ({})",
        &item_ids,
    )
    .await?;
    let resolved_title_ids = resolved_title_rows
        .iter()
        .map(|row| Ok((row.text("id")?, row.text("discovery_title_id")?)))
        .collect::<AppResult<HashMap<_, _>>>()?;
    let item_title_ids = candidates
        .iter()
        .map(|candidate| {
            let resolved_title_id =
                resolved_title_ids.get(&candidate.item.id).ok_or_else(|| {
                    AppError::Repository(format!(
                        "selected discovery-home item {} no longer exists",
                        candidate.item.id
                    ))
                })?;
            if resolved_title_id != &candidate.discovery_title_id {
                return Err(AppError::Repository(format!(
                    "selected discovery-home item {} changed titles during hydration",
                    candidate.item.id
                )));
            }
            Ok(resolved_title_id.clone())
        })
        .collect::<AppResult<Vec<_>>>()?;
    let mut title_ids = item_title_ids.clone();
    title_ids.sort();
    title_ids.dedup();
    let mut items = candidates
        .iter()
        .map(|candidate| candidate.item.clone())
        .collect::<Vec<_>>();
    let hydration_counts =
        hydrate_discovery_items_with_counts(datastore, &mut items, &item_title_ids).await?;
    for (candidate, item) in candidates.iter_mut().zip(items) {
        candidate.item = item;
    }
    debug!(
        operation = "discovery_home",
        stage = "selected_hydration_children",
        selected_card_count = candidates.len(),
        selected_title_count = title_ids.len(),
        canonical_tag_rows = hydration_counts.canonical_tag_rows,
        title_term_rows = hydration_counts.title_term_rows,
        source_tag_rows = hydration_counts.source_tag_rows,
        source_tag_value_rows = hydration_counts.source_tag_value_rows,
        rating_summary_rows = hydration_counts.rating_summary_rows,
        rating_source_rows = hydration_counts.rating_source_rows,
        external_rating_rows = hydration_counts.external_rating_rows,
        external_id_rows = hydration_counts.external_id_rows,
        subject_link_rows = hydration_counts.subject_link_rows,
        library_provenance_rows = hydration_counts.library_provenance_rows,
        elapsed_ms = started_at.elapsed().as_millis(),
        "discovery home selected child metadata hydrated"
    );
    Ok(hydration_counts)
}

async fn discovery_run_language(
    datastore: &StoreDatastore,
    run_id: &str,
) -> AppResult<Option<String>> {
    SqlRuntime::fetch_optional(
        datastore.read_exec(),
        "SELECT language FROM discovery_sync_runs WHERE id = {}",
        &[SqlArg::Text(run_id.to_string())],
    )
    .await?
    .map(|row| row.text("language"))
    .transpose()
}

fn upsert_sql(table: &str, columns: &[&str], conflict_columns: &[&str]) -> String {
    let updates = columns
        .iter()
        .filter(|column| !conflict_columns.contains(column))
        .map(|column| format!("{column} = excluded.{column}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "INSERT INTO {table} ({}) VALUES ({})
         ON CONFLICT({}) DO UPDATE SET {updates}",
        columns.join(", "),
        placeholders(columns.len()),
        conflict_columns.join(", ")
    )
}

/// Upsert for `discovery_pending_context_changes`, resolving `title_id` through
/// `titles` instead of binding the raw id.
///
/// These rows are produced by replaying the *historical* domain-event log, so an
/// event legitimately names a title that no longer exists — a `title_deleted`
/// event always does, and an older `title_added`/`title_updated` event does once
/// that title is later removed. Sqlite declares
/// `title_id TEXT REFERENCES titles(id) ON DELETE SET NULL`, so binding a
/// dangling id raises `FOREIGN KEY constraint failed` (sqlite extended code 787)
/// and aborts the whole discovery sync. That is unrecoverable rather than
/// transient: the catch-up watermark (`last_seen_domain_event_sequence`) only
/// advances when the job succeeds, so the very next run replays the same event
/// and fails identically, freezing discovery indefinitely.
///
/// The `(SELECT id FROM titles WHERE id = {})` scalar subquery yields NULL when
/// the title is gone, which is exactly the value the declared
/// `ON DELETE SET NULL` would leave behind had the title been deleted a moment
/// later — so the column keeps its meaning ("the live title this change refers
/// to, if any") instead of dangling. The postgres schema declares the same
/// column with no foreign key at all, so resolving here also makes both backends
/// agree on that invariant. Resolution happens inside the write statement, so it
/// stays correct when a sqlite busy-retry re-runs the whole closure.
///
/// The id that was replayed is not lost: `title_context_change_record` derives
/// the row `id` (`{scope_key}:title:{title_id}`) from it before persistence, and
/// `coalesce_pending_context_change` carries it into `previous_title_id`, which
/// is deliberately declared without a foreign key.
fn upsert_pending_context_change_sql() -> String {
    let columns = split_columns(PENDING_CONTEXT_CHANGE_COLUMNS);
    let values = columns
        .iter()
        .map(|column| match *column {
            "title_id" => "(SELECT id FROM titles WHERE id = {})",
            _ => "{}",
        })
        .collect::<Vec<_>>()
        .join(", ");
    let updates = columns
        .iter()
        .filter(|column| **column != "id")
        .map(|column| format!("{column} = excluded.{column}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "INSERT INTO discovery_pending_context_changes ({}) VALUES ({values})
         ON CONFLICT(id) DO UPDATE SET {updates}",
        columns.join(", ")
    )
}

fn upsert_discovery_title_sql() -> String {
    format!(
        "INSERT INTO discovery_titles ({}) VALUES ({})
         ON CONFLICT(target_key_norm, language) DO UPDATE SET
            target_key = COALESCE(NULLIF(excluded.target_key, ''), discovery_titles.target_key),
            target_kind = COALESCE(NULLIF(excluded.target_kind, ''), discovery_titles.target_kind),
            resolved = CASE
                WHEN excluded.resolved THEN excluded.resolved
                ELSE discovery_titles.resolved
            END,
            resolved_title_id = COALESCE(
                NULLIF(excluded.resolved_title_id, ''),
                discovery_titles.resolved_title_id
            ),
            display_title = COALESCE(
                NULLIF(excluded.display_title, ''),
                discovery_titles.display_title
            ),
            original_title = COALESCE(
                NULLIF(excluded.original_title, ''),
                discovery_titles.original_title
            ),
            sort_title = COALESCE(NULLIF(excluded.sort_title, ''), discovery_titles.sort_title),
            year = COALESCE(excluded.year, discovery_titles.year),
            poster_path = COALESCE(NULLIF(excluded.poster_path, ''), discovery_titles.poster_path),
            poster_url = COALESCE(NULLIF(excluded.poster_url, ''), discovery_titles.poster_url),
            background_url = COALESCE(
                NULLIF(excluded.background_url, ''),
                discovery_titles.background_url
            ),
            overview = COALESCE(NULLIF(excluded.overview, ''), discovery_titles.overview),
            content_type = COALESCE(
                NULLIF(excluded.content_type, ''),
                discovery_titles.content_type
            ),
            original_language = COALESCE(
                NULLIF(excluded.original_language, ''),
                discovery_titles.original_language
            ),
            origin_country = COALESCE(
                NULLIF(excluded.origin_country, ''),
                discovery_titles.origin_country
            ),
            is_adult = excluded.is_adult,
            affinity_signals_json = excluded.affinity_signals_json,
            tmdb_collection_id = COALESCE(
                NULLIF(excluded.tmdb_collection_id, ''),
                discovery_titles.tmdb_collection_id
            ),
            tmdb_collection_name = COALESCE(
                NULLIF(excluded.tmdb_collection_name, ''),
                discovery_titles.tmdb_collection_name
            ),
            updated_at = excluded.updated_at",
        TITLE_COLUMNS.join(", "),
        placeholders(TITLE_COLUMNS.len())
    )
}

async fn delete_for_run_tx(tx: &mut SqlTx<'_>, table: &'static str, run_id: &str) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!("DELETE FROM {table} WHERE run_id = {{}}"),
        &[SqlArg::Text(run_id.to_string())],
    )
    .await?;
    Ok(())
}

async fn delete_item_children_for_run_tx(tx: &mut SqlTx<'_>, run_id: &str) -> AppResult<()> {
    for table in [
        "discovery_section_items",
        "discovery_item_subject_links",
        "discovery_item_library_provenance",
    ] {
        delete_for_run_tx(tx, table, run_id).await?;
    }
    Ok(())
}

async fn upsert_sync_state_tx(
    tx: &mut SqlTx<'_>,
    state: &DiscoverySyncStateRecord,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &upsert_sql(
            "discovery_sync_state",
            &split_columns(DISCOVERY_SYNC_STATE_COLUMNS),
            &["scope_key"],
        ),
        &sync_state_args(state),
    )
    .await?;
    Ok(())
}

fn upsert_discovery_sync_run_sql() -> String {
    let columns = split_columns(DISCOVERY_SYNC_RUN_COLUMNS);
    let updates = columns
        .iter()
        .filter(|column| **column != "id")
        .map(|column| format!("{column} = excluded.{column}"))
        .collect::<Vec<_>>()
        .join(", ");
    format!("INSERT INTO discovery_sync_runs ({DISCOVERY_SYNC_RUN_COLUMNS}, presentation_revision)
        VALUES ({}, COALESCE((SELECT revision FROM discovery_presentation_selection WHERE scope_key = 'default'), 0))
        ON CONFLICT(id) DO UPDATE SET {updates}", placeholders(columns.len()))
}

/// Refuse to publish a generation built for a superseded presentation.
///
/// Read-only: it runs after the commit has written its run and sync-state
/// rows, so the commit transaction already holds those row locks. A language
/// change bumps `discovery_presentation_selection` and then updates the same
/// `discovery_sync_state` row. On SQLite the two write transactions are
/// serialized outright. On PostgreSQL a bump that committed before this read
/// is visible to it (READ COMMITTED takes a fresh snapshot per statement), and
/// a bump still in flight blocks on the sync-state row until this commit ends
/// and then invalidates the generation just published.
async fn guard_discovery_presentation_tx(
    tx: &mut SqlTx<'_>,
    run: &DiscoverySyncRunRecord,
) -> AppResult<()> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT p.language AS selected_language, p.revision AS selected_revision,
                r.presentation_revision AS run_revision
         FROM discovery_presentation_selection p
         JOIN discovery_sync_runs r ON r.id = {}
         WHERE p.scope_key = 'default'",
        &[SqlArg::Text(run.id.clone())],
    )
    .await?;
    let Some(row) = row else {
        return Ok(());
    };
    let selected_language = normalize_discovery_language(&row.text("selected_language")?);
    let current = selected_language == normalize_discovery_language(&run.language)
        && row.i64("selected_revision")? == row.i64("run_revision")?;
    if current {
        Ok(())
    } else {
        Err(AppError::DiscoveryPresentationSuperseded {
            run_id: run.id.clone(),
        })
    }
}

async fn upsert_sync_run_tx(
    tx: &mut SqlTx<'_>,
    datastore: &StoreDatastore,
    run: &DiscoverySyncRunRecord,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &upsert_discovery_sync_run_sql(),
        &sync_run_args(datastore, run)?,
    )
    .await?;
    Ok(())
}

async fn tombstone_discovery_items_tx(
    tx: &mut SqlTx<'_>,
    base_generation_id: Option<&str>,
    target_keys: &[String],
    tombstone_run_id: &str,
    tombstoned_at: chrono::DateTime<chrono::Utc>,
) -> AppResult<()> {
    let Some(base_generation_id) = base_generation_id else {
        return Ok(());
    };
    for target_key in target_keys {
        let mut args = vec![
            SqlArg::Text(tombstone_run_id.to_string()),
            SqlArg::Timestamp(tombstoned_at),
            SqlArg::Timestamp(tombstoned_at),
            SqlArg::Text(base_generation_id.to_string()),
            SqlArg::Text(target_key.clone()),
        ];
        // A title row stores the normalised form of its non-blank target key,
        // so the key's norm finds the same rows through the unique key index
        // instead of scanning every title. Blank keys keep the plain match.
        let norm_clause = match discovery_target_key_norm_for_key(target_key) {
            Some(norm) => {
                args.push(SqlArg::Text(norm));
                " AND target_key_norm = {}"
            }
            None => "",
        };
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "UPDATE discovery_items
                 SET tombstoned_by_run_id = {{}}, tombstoned_at = {{}}, updated_at = {{}}
                 WHERE base_generation_id = {{}}
                   AND discovery_title_id IN (
                        SELECT id
                        FROM discovery_titles
                        WHERE target_key = {{}}{norm_clause}
                   )
                   AND tombstoned_at IS NULL"
            ),
            &args,
        )
        .await?;
    }
    Ok(())
}

async fn clear_pending_discovery_context_changes_tx(
    tx: &mut SqlTx<'_>,
    scope_key: &str,
    last_seen_sequence: i64,
) -> AppResult<u64> {
    let deleted = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM discovery_pending_context_changes
         WHERE scope_key = {}
           AND last_seen_sequence IS NOT NULL
           AND last_seen_sequence <= {}",
        &[
            SqlArg::Text(scope_key.to_string()),
            SqlArg::I64(last_seen_sequence),
        ],
    )
    .await?;
    Ok(deleted)
}

fn sync_state_args(state: &DiscoverySyncStateRecord) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(state.scope_key.clone()),
        SqlArg::OptText(state.last_success_generation_id.clone()),
        SqlArg::OptText(state.last_public_feed_generation_id.clone()),
        SqlArg::OptText(state.last_subject_fingerprint.clone()),
        SqlArg::OptTimestamp(state.last_context_snapshot_completed_at),
        SqlArg::OptTimestamp(state.last_incremental_reload_completed_at),
        SqlArg::OptTimestamp(state.last_public_feed_completed_at),
        SqlArg::OptTimestamp(state.dirty_since),
        SqlArg::I64(state.dirty_reason_mask),
        SqlArg::OptTimestamp(state.bootstrap_started_at),
        SqlArg::OptTimestamp(state.bootstrap_quiet_until),
        SqlArg::OptTimestamp(state.next_context_snapshot_eligible_at),
        SqlArg::OptTimestamp(state.next_incremental_reload_eligible_at),
        SqlArg::OptTimestamp(state.next_public_feed_eligible_at),
        SqlArg::OptTimestamp(state.backoff_until),
        SqlArg::I64(state.transient_failure_count),
        SqlArg::I64(state.startup_jitter_seconds),
        SqlArg::I64(state.context_jitter_seconds),
        SqlArg::I64(state.incremental_reload_jitter_seconds),
        SqlArg::I64(state.public_feed_jitter_seconds),
        SqlArg::OptI64(state.last_seen_domain_event_sequence),
        SqlArg::OptText(state.inflight_context_snapshot_run_id.clone()),
        SqlArg::OptText(state.inflight_subject_fingerprint.clone()),
        SqlArg::OptI64(state.inflight_domain_event_sequence),
        SqlArg::OptText(state.lease_owner_id.clone()),
        SqlArg::OptTimestamp(state.lease_expires_at),
        SqlArg::Timestamp(state.updated_at),
    ]
}

fn sync_state_from_row(row: &SqlRow) -> AppResult<DiscoverySyncStateRecord> {
    Ok(DiscoverySyncStateRecord {
        scope_key: row.text("scope_key")?,
        last_success_generation_id: row.opt_text("last_success_generation_id")?,
        last_public_feed_generation_id: row.opt_text("last_public_feed_generation_id")?,
        last_subject_fingerprint: row.opt_text("last_subject_fingerprint")?,
        last_context_snapshot_completed_at: row
            .opt_timestamp("last_context_snapshot_completed_at")?,
        last_incremental_reload_completed_at: row
            .opt_timestamp("last_incremental_reload_completed_at")?,
        last_public_feed_completed_at: row.opt_timestamp("last_public_feed_completed_at")?,
        dirty_since: row.opt_timestamp("dirty_since")?,
        dirty_reason_mask: row.i64("dirty_reason_mask")?,
        bootstrap_started_at: row.opt_timestamp("bootstrap_started_at")?,
        bootstrap_quiet_until: row.opt_timestamp("bootstrap_quiet_until")?,
        next_context_snapshot_eligible_at: row
            .opt_timestamp("next_context_snapshot_eligible_at")?,
        next_incremental_reload_eligible_at: row
            .opt_timestamp("next_incremental_reload_eligible_at")?,
        next_public_feed_eligible_at: row.opt_timestamp("next_public_feed_eligible_at")?,
        backoff_until: row.opt_timestamp("backoff_until")?,
        transient_failure_count: row.i64("transient_failure_count")?,
        startup_jitter_seconds: row.i64("startup_jitter_seconds")?,
        context_jitter_seconds: row.i64("context_jitter_seconds")?,
        incremental_reload_jitter_seconds: row.i64("incremental_reload_jitter_seconds")?,
        public_feed_jitter_seconds: row.i64("public_feed_jitter_seconds")?,
        last_seen_domain_event_sequence: row.opt_i64("last_seen_domain_event_sequence")?,
        inflight_context_snapshot_run_id: row.opt_text("inflight_context_snapshot_run_id")?,
        inflight_subject_fingerprint: row.opt_text("inflight_subject_fingerprint")?,
        inflight_domain_event_sequence: row.opt_i64("inflight_domain_event_sequence")?,
        lease_owner_id: row.opt_text("lease_owner_id")?,
        lease_expires_at: row.opt_timestamp("lease_expires_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn sync_run_args(
    _datastore: &StoreDatastore,
    run: &DiscoverySyncRunRecord,
) -> AppResult<Vec<SqlArg>> {
    Ok(vec![
        SqlArg::Text(run.id.clone()),
        SqlArg::Text(run.kind.clone()),
        SqlArg::Text(run.status.clone()),
        SqlArg::Text(run.trigger_source.clone()),
        SqlArg::Text(run.region.clone()),
        SqlArg::Text(run.language.clone()),
        SqlArg::I64(run.subject_count),
        SqlArg::OptText(run.subject_fingerprint.clone()),
        SqlArg::OptText(run.previous_subject_fingerprint.clone()),
        SqlArg::OptText(run.base_generation_id.clone()),
        SqlArg::I64(run.changed_subject_count),
        SqlArg::I64(run.affected_target_count),
        SqlArg::OptText(run.smg_request_id.clone()),
        SqlArg::OptText(run.smg_status.clone()),
        SqlArg::OptText(run.discovery_index_watermark.clone()),
        SqlArg::OptI32(run.page_count),
        SqlArg::OptI64(run.item_count),
        SqlArg::OptI64(run.facet_count),
        SqlArg::OptTimestamp(run.acknowledged_at),
        SqlArg::OptText(run.error_text.clone()),
        SqlArg::OptTimestamp(run.started_at),
        SqlArg::OptTimestamp(run.completed_at),
        SqlArg::Timestamp(run.created_at),
        SqlArg::Timestamp(run.updated_at),
    ])
}

fn sync_run_from_row(row: &SqlRow) -> AppResult<DiscoverySyncRunRecord> {
    Ok(DiscoverySyncRunRecord {
        id: row.text("id")?,
        kind: row.text("kind")?,
        status: row.text("status")?,
        trigger_source: row.text("trigger_source")?,
        region: row.text("region")?,
        language: row.text("language")?,
        subject_count: row.i64("subject_count")?,
        subject_fingerprint: row.opt_text("subject_fingerprint")?,
        previous_subject_fingerprint: row.opt_text("previous_subject_fingerprint")?,
        base_generation_id: row.opt_text("base_generation_id")?,
        changed_subject_count: row.i64("changed_subject_count")?,
        affected_target_count: row.i64("affected_target_count")?,
        smg_request_id: row.opt_text("smg_request_id")?,
        smg_status: row.opt_text("smg_status")?,
        discovery_index_watermark: row.opt_text("discovery_index_watermark")?,
        page_count: row.opt_i32("page_count")?,
        item_count: row.opt_i64("item_count")?,
        facet_count: row.opt_i64("facet_count")?,
        acknowledged_at: row.opt_timestamp("acknowledged_at")?,
        error_text: row.opt_text("error_text")?,
        started_at: row.opt_timestamp("started_at")?,
        completed_at: row.opt_timestamp("completed_at")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn pending_context_change_args(
    datastore: &StoreDatastore,
    change: &DiscoveryPendingContextChangeRecord,
) -> AppResult<Vec<SqlArg>> {
    Ok(vec![
        SqlArg::Text(change.id.clone()),
        SqlArg::Text(change.scope_key.clone()),
        SqlArg::OptText(change.subject_key.clone()),
        SqlArg::OptText(change.previous_subject_key.clone()),
        SqlArg::Text(change.change_type.clone()),
        SqlArg::OptText(change.title_id.clone()),
        SqlArg::OptText(change.previous_title_id.clone()),
        SqlArg::OptText(change.library_facet.clone()),
        opt_json_arg(datastore, change.raw_subject_json.as_deref())?,
        opt_json_arg(datastore, change.raw_previous_subject_json.as_deref())?,
        SqlArg::OptI64(change.first_seen_sequence),
        SqlArg::OptI64(change.last_seen_sequence),
        SqlArg::Timestamp(change.first_seen_at),
        SqlArg::Timestamp(change.last_seen_at),
    ])
}

fn pending_context_change_from_row(row: &SqlRow) -> AppResult<DiscoveryPendingContextChangeRecord> {
    Ok(DiscoveryPendingContextChangeRecord {
        id: row.text("id")?,
        scope_key: row.text("scope_key")?,
        subject_key: row.opt_text("subject_key")?,
        previous_subject_key: row.opt_text("previous_subject_key")?,
        change_type: row.text("change_type")?,
        title_id: row.opt_text("title_id")?,
        previous_title_id: row.opt_text("previous_title_id")?,
        library_facet: row.opt_text("library_facet")?,
        raw_subject_json: opt_json_text(row, "raw_subject_json")?,
        raw_previous_subject_json: opt_json_text(row, "raw_previous_subject_json")?,
        first_seen_sequence: row.opt_i64("first_seen_sequence")?,
        last_seen_sequence: row.opt_i64("last_seen_sequence")?,
        first_seen_at: row.timestamp("first_seen_at")?,
        last_seen_at: row.timestamp("last_seen_at")?,
    })
}

fn section_from_row(row: &SqlRow) -> AppResult<DiscoverySectionRecord> {
    Ok(DiscoverySectionRecord {
        id: row.text("id")?,
        run_id: row.text("run_id")?,
        section_id: row.text("section_id")?,
        section_type: row.text("section_type")?,
        surface: row.text("surface")?,
        title: row.text("title")?,
        sort_index: row.i32("sort_index")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn item_from_row(row: &SqlRow) -> AppResult<DiscoveryItemRecord> {
    Ok(DiscoveryItemRecord {
        id: row.text("id")?,
        run_id: row.text("run_id")?,
        base_generation_id: row.opt_text("base_generation_id")?,
        source_run_kind: StoredDiscoveryItemRunKind::parse(&row.text("source_run_kind")?),
        section_id: row.opt_text("section_id")?,
        sort_index: row.i32("sort_index")?,
        target_key: row.text("target_key")?,
        target_kind: row.text("target_kind")?,
        resolved: row.bool("resolved")?,
        resolved_title_id: row.opt_text("resolved_title_id")?,
        display_title: row.text("display_title")?,
        original_title: row.opt_text("original_title")?,
        sort_title: row.opt_text("sort_title")?,
        year: row.opt_i32("year")?,
        poster_path: row.opt_text("poster_path")?,
        poster_url: row.opt_text("poster_url")?,
        background_url: row.opt_text("background_url")?,
        overview: row.opt_text("overview")?,
        content_type: row.opt_text("content_type")?,
        original_language: row.opt_text("original_language")?,
        origin_country: row.opt_text("origin_country")?,
        canonical_tags: Vec::new(),
        affinity_signals: scryer_codec::json::from_str(&row.text("affinity_signals_json")?)
            .map_err(repo_err)?,
        is_adult: row.bool("is_adult")?,
        content_ratings: Vec::new(),
        rating: row.opt_f64("rating")?,
        rating_sources: Vec::new(),
        external_ratings: Vec::new(),
        external_ids: Vec::new(),
        status_tags: Vec::new(),
        source_tags: Vec::new(),
        sources: Vec::new(),
        best_source: row.opt_text("best_source")?,
        relation_types: Vec::new(),
        relation_subtypes: Vec::new(),
        chart_signals: Vec::new(),
        provider_signals: Vec::new(),
        rank_components: Vec::new(),
        top_reason: DiscoveryTopReason::from_stored(row.opt_i32("top_reason")?),
        source_count: row.opt_i32("source_count")?,
        edge_count: row.opt_i32("edge_count")?,
        relation_count: row.opt_i32("relation_count")?,
        source_subject_count: row.opt_i32("source_subject_count")?,
        rank_score: row.opt_f64("rank_score")?,
        recommendation_score: row.opt_f64("recommendation_score")?,
        base_rank: row.opt_f64("base_rank")?,
        matched_subjects: Vec::new(),
        matched_subject_titles: Vec::new(),
        matched_subject_count: row.i32("matched_subject_count")?,
        library_provenance: Vec::new(),
        tmdb_collection_id: row.opt_text("tmdb_collection_id")?,
        tmdb_collection_name: row.opt_text("tmdb_collection_name")?,
        owned_in_input: row.bool("owned_in_input")?,
        studio_slug: None,
        person_ids: Vec::new(),
        facet_terms: Vec::new(),
        context_terms: Vec::new(),
        change_subject_keys: Vec::new(),
        removed_subject_keys: Vec::new(),
        tombstoned_by_run_id: row.opt_text("tombstoned_by_run_id")?,
        tombstoned_at: row.opt_timestamp("tombstoned_at")?,
        created_at: row.timestamp("created_at")?,
        updated_at: row.timestamp("updated_at")?,
    })
}

fn facet_from_row(row: &SqlRow) -> AppResult<DiscoveryFacetRecord> {
    Ok(DiscoveryFacetRecord {
        run_id: row.text("run_id")?,
        facet_name: row.text("facet_name")?,
        facet_value: row.text("facet_value")?,
        smg_count: row.opt_i64("smg_count")?,
        local_count: row.opt_i64("local_count")?,
    })
}

fn canonical_facet_from_row(run_id: &str, row: &SqlRow) -> AppResult<Option<DiscoveryFacetRecord>> {
    let facet_term = row.text("facet_term")?;
    let Some((facet_name, facet_value)) = canonical_facet_display_value(&facet_term) else {
        return Ok(None);
    };
    Ok(Some(DiscoveryFacetRecord {
        run_id: run_id.to_string(),
        facet_name,
        facet_value,
        smg_count: None,
        local_count: row.opt_i64("local_count")?,
    }))
}

fn canonical_facet_display_value(value: &str) -> Option<(String, String)> {
    let value = value.trim();
    let mut parts = value.splitn(3, ':');
    if !parts.next()?.eq_ignore_ascii_case("canonical") {
        return None;
    }
    let kind = parts.next()?.trim();
    if !kind.eq_ignore_ascii_case("genre") && !kind.eq_ignore_ascii_case("theme") {
        return None;
    }
    let tail = parts.next()?.trim();
    if tail.is_empty() {
        return None;
    }
    Some((kind.to_ascii_lowercase(), canonical_label_from_slug(tail)))
}

fn canonical_label_from_slug(value: &str) -> String {
    value
        .split(|character: char| {
            character == '-' || character == '_' || character == ':' || character.is_whitespace()
        })
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut characters = part.chars();
            match characters.next() {
                Some(first) => {
                    let mut word = first.to_uppercase().collect::<String>();
                    word.extend(characters.flat_map(char::to_lowercase));
                    word
                }
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

async fn hydrate_discovery_items(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
) -> AppResult<()> {
    hydrate_discovery_items_with_counts(datastore, items, discovery_title_ids)
        .await
        .map(|_| ())
}

#[derive(Default)]
struct DiscoveryItemHydrationCounts {
    canonical_tag_rows: usize,
    title_term_rows: usize,
    source_tag_rows: usize,
    source_tag_value_rows: usize,
    rating_summary_rows: usize,
    rating_source_rows: usize,
    external_rating_rows: usize,
    external_id_rows: usize,
    subject_link_rows: usize,
    library_provenance_rows: usize,
}

async fn hydrate_discovery_items_with_counts(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
) -> AppResult<DiscoveryItemHydrationCounts> {
    if items.is_empty() {
        return Ok(DiscoveryItemHydrationCounts::default());
    }
    let item_ids = items.iter().map(|item| item.id.clone()).collect::<Vec<_>>();
    let mut item_indexes = HashMap::new();
    for (index, item) in items.iter().enumerate() {
        item_indexes.insert(item.id.clone(), index);
    }
    let mut counts =
        hydrate_discovery_title_children(datastore, items, discovery_title_ids).await?;
    counts.subject_link_rows =
        hydrate_item_subject_links(datastore, items, &item_ids, &item_indexes).await?;
    counts.library_provenance_rows =
        hydrate_item_library_provenance(datastore, items, &item_ids, &item_indexes).await?;
    Ok(counts)
}

fn discovery_title_ids_from_rows(rows: &[SqlRow]) -> AppResult<Vec<String>> {
    rows.iter()
        .map(|row| row.text("discovery_title_id"))
        .collect()
}

async fn hydrate_discovery_title_children(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
) -> AppResult<DiscoveryItemHydrationCounts> {
    if items.is_empty() {
        return Ok(DiscoveryItemHydrationCounts::default());
    }
    let mut title_indexes = HashMap::<String, Vec<usize>>::new();
    for (index, title_id) in discovery_title_ids.iter().enumerate() {
        if !title_id.trim().is_empty() {
            title_indexes
                .entry(title_id.clone())
                .or_default()
                .push(index);
        }
    }
    if title_indexes.is_empty() {
        return Ok(DiscoveryItemHydrationCounts::default());
    }
    let mut unique_title_ids = title_indexes.keys().cloned().collect::<Vec<_>>();
    unique_title_ids.sort();
    let canonical_tag_rows =
        hydrate_title_canonical_tags(datastore, items, &unique_title_ids, &title_indexes).await?;
    let title_term_rows =
        hydrate_title_terms(datastore, items, &unique_title_ids, &title_indexes).await?;
    let (source_tag_rows, source_tag_value_rows) =
        hydrate_title_source_tags(datastore, items, &unique_title_ids, &title_indexes).await?;
    let (rating_summary_rows, rating_source_rows, external_rating_rows) =
        hydrate_title_ratings(datastore, items, &unique_title_ids, &title_indexes).await?;
    hydrate_title_content_ratings(datastore, items, &unique_title_ids, &title_indexes).await?;
    let external_id_rows =
        hydrate_title_external_ids(datastore, items, &unique_title_ids, &title_indexes).await?;
    Ok(DiscoveryItemHydrationCounts {
        canonical_tag_rows,
        title_term_rows,
        source_tag_rows,
        source_tag_value_rows,
        rating_summary_rows,
        rating_source_rows,
        external_rating_rows,
        external_id_rows,
        ..DiscoveryItemHydrationCounts::default()
    })
}

async fn hydrate_title_canonical_tags(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
    title_indexes: &HashMap<String, Vec<usize>>,
) -> AppResult<usize> {
    let tags_by_title =
        load_discovery_title_metadata_tags(datastore.read_exec(), discovery_title_ids).await?;
    let row_count = tags_by_title.values().map(Vec::len).sum();
    for (discovery_title_id, tags) in tags_by_title {
        if tags.is_empty() {
            continue;
        }
        let Some(indexes) = title_indexes.get(&discovery_title_id) else {
            continue;
        };
        for index in indexes {
            items[*index].canonical_tags = tags.clone();
        }
    }
    Ok(row_count)
}

async fn hydrate_title_terms(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
    title_indexes: &HashMap<String, Vec<usize>>,
) -> AppResult<usize> {
    let rows = fetch_child_rows(
        datastore,
        "SELECT discovery_title_id, term_kind, term_category, term_value, sort_index
         FROM discovery_title_terms
         WHERE discovery_title_id IN ({})
         ORDER BY discovery_title_id ASC, term_kind ASC, sort_index ASC, term_value ASC",
        discovery_title_ids,
    )
    .await?;
    let row_count = rows.len();
    for row in rows {
        let discovery_title_id = row.text("discovery_title_id")?;
        let Some(indexes) = title_indexes.get(&discovery_title_id) else {
            continue;
        };
        let term_kind = row.text("term_kind")?;
        let term_value = row.text("term_value")?;
        for index in indexes {
            let item = &mut items[*index];
            match term_kind.as_str() {
                "status_tag" => item.status_tags.push(term_value.clone()),
                "source" => item.sources.push(term_value.clone()),
                "relation_type" => item.relation_types.push(term_value.clone()),
                "relation_subtype" => item.relation_subtypes.push(term_value.clone()),
                "chart_signal" => item.chart_signals.push(term_value.clone()),
                "provider_signal" => item.provider_signals.push(term_value.clone()),
                "facet_term" => item.facet_terms.push(term_value.clone()),
                "context_term" => item.context_terms.push(term_value.clone()),
                "studio" => item.studio_slug = Some(term_value.clone()),
                "person" => {
                    if let Ok(person_id) = term_value.parse::<i32>() {
                        item.person_ids.push(person_id);
                    }
                }
                _ => {}
            }
        }
    }
    Ok(row_count)
}

async fn hydrate_title_source_tags(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
    title_indexes: &HashMap<String, Vec<usize>>,
) -> AppResult<(usize, usize)> {
    let mut source_tag_indexes = HashMap::<(String, i32), Vec<(usize, usize)>>::new();
    let rows = fetch_child_rows(
        datastore,
        "SELECT discovery_title_id, category, name, sort_index
         FROM discovery_title_source_tags
         WHERE discovery_title_id IN ({})
         ORDER BY discovery_title_id ASC, sort_index ASC",
        discovery_title_ids,
    )
    .await?;
    let source_tag_row_count = rows.len();
    for row in rows {
        let discovery_title_id = row.text("discovery_title_id")?;
        let Some(indexes) = title_indexes.get(&discovery_title_id) else {
            continue;
        };
        let sort_index = row.i32("sort_index")?;
        let category = empty_to_none(row.text("category")?);
        let name = empty_to_none(row.text("name")?);
        let mut source_tag_item_indexes = Vec::new();
        for index in indexes {
            let source_tag_index = items[*index].source_tags.len();
            items[*index].source_tags.push(DiscoverySourceTagRecord {
                category: category.clone(),
                name: name.clone(),
                values: Vec::new(),
            });
            source_tag_item_indexes.push((*index, source_tag_index));
        }
        source_tag_indexes.insert((discovery_title_id, sort_index), source_tag_item_indexes);
    }

    let value_rows = fetch_child_rows(
        datastore,
        "SELECT discovery_title_id, source_tag_sort_index, source_tag_value, value_sort_index
         FROM discovery_title_source_tag_values
         WHERE discovery_title_id IN ({})
         ORDER BY discovery_title_id ASC, source_tag_sort_index ASC, value_sort_index ASC",
        discovery_title_ids,
    )
    .await?;
    let source_tag_value_row_count = value_rows.len();
    for row in value_rows {
        let discovery_title_id = row.text("discovery_title_id")?;
        let source_tag_sort_index = row.i32("source_tag_sort_index")?;
        let Some(source_tag_item_indexes) =
            source_tag_indexes.get(&(discovery_title_id, source_tag_sort_index))
        else {
            continue;
        };
        let source_tag_value = row.text("source_tag_value")?;
        for (item_index, source_tag_index) in source_tag_item_indexes {
            items[*item_index].source_tags[*source_tag_index]
                .values
                .push(source_tag_value.clone());
        }
    }
    Ok((source_tag_row_count, source_tag_value_row_count))
}

async fn hydrate_title_ratings(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
    title_indexes: &HashMap<String, Vec<usize>>,
) -> AppResult<(usize, usize, usize)> {
    let ratings_by_title =
        load_discovery_title_metadata_ratings(datastore.read_exec(), discovery_title_ids).await?;
    let rating_summary_rows = ratings_by_title.len();
    let rating_source_rows = ratings_by_title
        .values()
        .map(|ratings| ratings.rating_sources.len())
        .sum();
    let external_rating_rows = ratings_by_title
        .values()
        .map(|ratings| ratings.external_ratings.len())
        .sum();
    for (discovery_title_id, ratings) in ratings_by_title {
        let Some(indexes) = title_indexes.get(&discovery_title_id) else {
            continue;
        };
        for index in indexes {
            items[*index].rating = ratings.rating;
            items[*index].rating_sources = ratings.rating_sources.clone();
            items[*index].external_ratings = ratings.external_ratings.clone();
        }
    }
    Ok((
        rating_summary_rows,
        rating_source_rows,
        external_rating_rows,
    ))
}

async fn hydrate_title_content_ratings(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
    title_indexes: &HashMap<String, Vec<usize>>,
) -> AppResult<()> {
    let ratings_by_title = load_content_ratings(
        datastore.read_exec(),
        &DISCOVERY_CONTENT_RATINGS,
        discovery_title_ids,
    )
    .await?;
    for (discovery_title_id, ratings) in ratings_by_title {
        for index in title_indexes.get(&discovery_title_id).into_iter().flatten() {
            items[*index].content_ratings = ratings.clone();
        }
    }
    Ok(())
}

async fn hydrate_title_external_ids(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    discovery_title_ids: &[String],
    title_indexes: &HashMap<String, Vec<usize>>,
) -> AppResult<usize> {
    let rows = fetch_child_rows(
        datastore,
        "SELECT discovery_title_id, source, external_kind, external_id, external_key, sort_index
         FROM discovery_title_external_ids
         WHERE discovery_title_id IN ({})
         ORDER BY discovery_title_id ASC, sort_index ASC, source ASC, external_kind ASC",
        discovery_title_ids,
    )
    .await?;
    let row_count = rows.len();
    for row in rows {
        let discovery_title_id = row.text("discovery_title_id")?;
        let Some(indexes) = title_indexes.get(&discovery_title_id) else {
            continue;
        };
        let external_id = DiscoveryExternalIdRecord {
            source: row.text("source")?,
            kind: row.text("external_kind")?,
            id: row.text("external_id")?,
            key: row.text("external_key")?,
        };
        for index in indexes {
            items[*index].external_ids.push(external_id.clone());
        }
    }
    Ok(row_count)
}

/// How a library title is linked to a discovery item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum DiscoverySubjectLinkType {
    /// The title led to the item.
    Matched,
    /// The title's change made the gateway answer with the item.
    Change,
    /// The title left the library and no longer leads to the item.
    Removed,
}

impl DiscoverySubjectLinkType {
    const fn as_stored(self) -> &'static str {
        match self {
            Self::Matched => "matched",
            Self::Change => "change",
            Self::Removed => "removed",
        }
    }

    fn from_stored(value: &str) -> Option<Self> {
        match value {
            "matched" => Some(Self::Matched),
            "change" => Some(Self::Change),
            "removed" => Some(Self::Removed),
            _ => None,
        }
    }

    fn sql_arg(self) -> SqlArg {
        SqlArg::Text(self.as_stored().to_string())
    }
}

async fn hydrate_item_subject_links(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    item_ids: &[String],
    item_indexes: &HashMap<String, usize>,
) -> AppResult<usize> {
    let rows = fetch_child_rows(
        datastore,
        "SELECT item_id, link_type, subject_key, closeness
         FROM discovery_item_subject_links
         WHERE item_id IN ({})
         ORDER BY item_id ASC, link_type ASC, sort_index ASC",
        item_ids,
    )
    .await?;
    let row_count = rows.len();
    let mut unknown_link_rows = 0_usize;
    for row in rows {
        let item_id = row.text("item_id")?;
        let Some(index) = item_indexes.get(&item_id).copied() else {
            continue;
        };
        let Some(link_type) = DiscoverySubjectLinkType::from_stored(&row.text("link_type")?) else {
            unknown_link_rows += 1;
            continue;
        };
        let subject_key = row.text("subject_key")?;
        match link_type {
            DiscoverySubjectLinkType::Matched => {
                items[index].matched_subjects.push(DiscoveryMatchedSubject {
                    key: subject_key,
                    closeness: row.opt_f64("closeness")?,
                })
            }
            DiscoverySubjectLinkType::Change => {
                items[index].change_subject_keys.push(subject_key);
            }
            DiscoverySubjectLinkType::Removed => {
                items[index].removed_subject_keys.push(subject_key);
            }
        }
    }
    if unknown_link_rows > 0 {
        tracing::warn!(
            unknown_link_rows,
            "skipped discovery subject links of an unknown type"
        );
    }
    Ok(row_count)
}

async fn hydrate_item_library_provenance(
    datastore: &StoreDatastore,
    items: &mut [DiscoveryItemRecord],
    item_ids: &[String],
    item_indexes: &HashMap<String, usize>,
) -> AppResult<usize> {
    let rows = fetch_child_rows(
        datastore,
        "SELECT item_id, subject_key, title_id, library_id
         FROM discovery_item_library_provenance
         WHERE item_id IN ({})
         ORDER BY item_id ASC, subject_key ASC, library_id ASC, title_id ASC",
        item_ids,
    )
    .await?;
    let row_count = rows.len();
    for row in rows {
        let item_id = row.text("item_id")?;
        let Some(index) = item_indexes.get(&item_id).copied() else {
            continue;
        };
        items[index]
            .library_provenance
            .push(DiscoveryItemLibraryProvenanceRecord {
                subject_key: row.text("subject_key")?,
                title_id: empty_to_none(row.text("title_id")?),
                library_id: empty_to_none(row.text("library_id")?),
            });
    }
    Ok(row_count)
}

async fn fetch_child_rows(
    datastore: &StoreDatastore,
    sql_template: &str,
    item_ids: &[String],
) -> AppResult<Vec<SqlRow>> {
    fetch_rows_for_ids(
        datastore,
        &sql_template.replace("{}", "{ids}"),
        &[],
        item_ids,
    )
    .await
}

/// The rows of `sql_template`, whose one `{ids}` stands for the list of
/// `item_ids` and follows a `{}` for each of `leading_args`.
async fn fetch_rows_for_ids(
    datastore: &StoreDatastore,
    sql_template: &str,
    leading_args: &[SqlArg],
    item_ids: &[String],
) -> AppResult<Vec<SqlRow>> {
    // One statement whenever the ids fit the engine's bind ceiling. Above it
    // the ids are split, so every id's rows still come from one statement in
    // the template's order; callers group rows by id.
    let ceiling = match datastore {
        StoreDatastore::Sqlite { .. } => SQLITE_MAX_BIND_PARAMETERS,
        StoreDatastore::Postgres { .. } => POSTGRES_MAX_BIND_PARAMETERS,
    }
    .saturating_sub(leading_args.len())
    .max(1);
    let chunks = if item_ids.is_empty() {
        vec![item_ids]
    } else {
        item_ids.chunks(ceiling).collect()
    };
    let mut rows = Vec::new();
    for chunk in chunks {
        let sql = sql_template.replace("{ids}", &placeholders(chunk.len()));
        let args = leading_args
            .iter()
            .cloned()
            .chain(chunk.iter().cloned().map(SqlArg::Text))
            .collect::<Vec<_>>();
        rows.extend(SqlRuntime::fetch_all(datastore.read_exec(), &sql, &args).await?);
    }
    Ok(rows)
}

/// Bind ceiling of the bundled SQLite build (`SQLITE_MAX_VARIABLE_NUMBER`).
const SQLITE_MAX_BIND_PARAMETERS: usize = 32_766;
/// Bind ceiling of the Postgres wire protocol.
const POSTGRES_MAX_BIND_PARAMETERS: usize = 65_535;

fn submitted_subject_from_row(row: &SqlRow) -> AppResult<DiscoverySubmittedSubjectRecord> {
    Ok(DiscoverySubmittedSubjectRecord {
        run_id: row.text("run_id")?,
        subject_key: row.text("subject_key")?,
        title_id: row.opt_text("title_id")?,
        library_id: row.opt_text("library_id")?,
        library_facet: row.opt_text("library_facet")?,
        title_kind: row.opt_text("title_kind")?,
        display_title: row.opt_text("display_title")?,
        external_ids_json: json_text(row, "external_ids_json")?,
        raw_subject_json: json_text(row, "raw_subject_json")?,
    })
}

fn json_text(row: &SqlRow, column: &str) -> AppResult<String> {
    row.opt_json(column)?
        .map(|value| scryer_codec::json::to_string(&value).map_err(repo_err))
        .transpose()
        .map(|value| value.unwrap_or_else(|| JsonValue::Null.to_string()))
}

async fn insert_submitted_subject_tx(
    tx: &mut SqlTx<'_>,
    datastore: &StoreDatastore,
    subject: &DiscoverySubmittedSubjectRecord,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO discovery_submitted_subjects
         (run_id, subject_key, title_id, library_id, library_facet, title_kind, display_title,
          external_ids_json, raw_subject_json)
         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {})",
        &[
            SqlArg::Text(subject.run_id.clone()),
            SqlArg::Text(subject.subject_key.clone()),
            SqlArg::OptText(subject.title_id.clone()),
            SqlArg::OptText(subject.library_id.clone()),
            SqlArg::OptText(subject.library_facet.clone()),
            SqlArg::OptText(subject.title_kind.clone()),
            SqlArg::OptText(subject.display_title.clone()),
            json_arg(datastore, &subject.external_ids_json)?,
            json_arg(datastore, &subject.raw_subject_json)?,
        ],
    )
    .await?;
    Ok(())
}

async fn insert_section_tx(
    tx: &mut SqlTx<'_>,
    _datastore: &StoreDatastore,
    section: &DiscoverySectionRecord,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &insert_sql("discovery_sections", SECTION_COLUMNS),
        &[
            SqlArg::Text(section.id.clone()),
            SqlArg::Text(section.run_id.clone()),
            SqlArg::Text(section.section_id.clone()),
            SqlArg::Text(section.section_type.clone()),
            SqlArg::Text(section.surface.clone()),
            SqlArg::Text(section.title.clone()),
            SqlArg::I32(section.sort_index),
            SqlArg::Timestamp(section.created_at),
            SqlArg::Timestamp(section.updated_at),
        ],
    )
    .await?;
    Ok(())
}

fn log_discovery_public_feed_persistence_failure(
    operation: &'static str,
    commit: &DiscoveryPublicFeedCommit,
    error: &impl std::fmt::Display,
) {
    tracing::warn!(
        operation,
        run_id = %commit.run.id,
        scope_key = %commit.state.scope_key,
        section_count = commit.sections.len(),
        item_count = commit.items.len(),
        error = %error,
        "failed to persist discovery public feed"
    );
}

fn log_discovery_item_persistence_failure(
    operation: &'static str,
    item: &DiscoveryItemRecord,
    error: &impl std::fmt::Display,
) {
    tracing::warn!(
        operation,
        run_id = %item.run_id,
        item_id = %item.id,
        target_key = %item.target_key,
        target_kind = %item.target_kind,
        section_id = ?item.section_id,
        source_run_kind = %item.source_run_kind,
        error = %error,
        "failed to persist discovery item"
    );
}

async fn insert_item_tx(
    tx: &mut SqlTx<'_>,
    _datastore: &StoreDatastore,
    item: &DiscoveryItemRecord,
    language: &str,
) -> AppResult<()> {
    let discovery_title_id = upsert_discovery_title_tx(tx, item, language, true, true).await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &insert_sql("discovery_items", OCCURRENCE_COLUMNS),
        &occurrence_args(item, &discovery_title_id),
    )
    .await
    .inspect_err(|error| {
        log_discovery_item_persistence_failure("insert_discovery_item", item, error);
    })?;
    insert_item_children_tx(tx, item)
        .await
        .inspect_err(|error| {
            log_discovery_item_persistence_failure("insert_discovery_item_children", item, error);
        })?;
    Ok(())
}

async fn delete_title_more_like_this_items_tx(tx: &mut SqlTx<'_>, title_id: &str) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM title_more_like_this_items WHERE source_title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    Ok(())
}

/// How many ids one narrowed cleanup statement binds, matching the chunking
/// the discovery-item pruner already uses to stay under placeholder limits.
const CLEANUP_ID_CHUNK: usize = 500;

/// The distinct recommendation cards this title's rows point at right now.
///
/// Read before a refresh replaces those rows, so the orphan sweep afterwards
/// can be bounded to the only ids the refresh could have orphaned.
async fn list_title_more_like_this_card_ids_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
) -> AppResult<Vec<String>> {
    let rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT DISTINCT discovery_title_id
           FROM title_more_like_this_items
          WHERE source_title_id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| row.text("discovery_title_id"))
        .collect()
}

/// Same predicate as [`delete_orphan_title_recommendation_cards_tx`], narrowed
/// to `discovery_title_ids`. Returns the ids actually deleted so the caller can
/// narrow the discovery-title sweep to them in turn.
async fn delete_orphan_title_recommendation_cards_for_ids_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_ids: &[String],
) -> AppResult<Vec<String>> {
    let mut deleted = Vec::new();
    for chunk in discovery_title_ids.chunks(CLEANUP_ID_CHUNK) {
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT discovery_title_id
                   FROM title_recommendation_cards
                  WHERE discovery_title_id IN ({})
                    AND NOT EXISTS (
                       SELECT 1
                       FROM title_more_like_this_items m
                       WHERE m.discovery_title_id = title_recommendation_cards.discovery_title_id
                    )",
                placeholders(args.len())
            ),
            &args,
        )
        .await?;
        let orphans = rows
            .iter()
            .map(|row| row.text("discovery_title_id"))
            .collect::<AppResult<Vec<_>>>()?;
        if orphans.is_empty() {
            continue;
        }
        let delete_args = orphans
            .iter()
            .cloned()
            .map(SqlArg::Text)
            .collect::<Vec<_>>();
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "DELETE FROM title_recommendation_cards WHERE discovery_title_id IN ({})",
                placeholders(delete_args.len())
            ),
            &delete_args,
        )
        .await?;
        deleted.extend(orphans);
    }
    Ok(deleted)
}

/// Same predicate as [`delete_unreferenced_discovery_titles_tx`], narrowed to
/// `discovery_title_ids`.
async fn delete_unreferenced_discovery_titles_for_ids_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_ids: &[String],
) -> AppResult<()> {
    for chunk in discovery_title_ids.chunks(CLEANUP_ID_CHUNK) {
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            &format!(
                "DELETE FROM discovery_titles
                 WHERE id IN ({})
                 AND NOT EXISTS (
                    SELECT 1
                    FROM discovery_items i
                    WHERE i.discovery_title_id = discovery_titles.id
                 )
                 AND NOT EXISTS (
                    SELECT 1
                    FROM title_recommendation_cards c
                    WHERE c.discovery_title_id = discovery_titles.id
                      AND c.payload_blob IS NULL
                 )",
                placeholders(args.len())
            ),
            &args,
        )
        .await?;
    }
    Ok(())
}

async fn delete_unreferenced_discovery_titles_tx(tx: &mut SqlTx<'_>) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM discovery_titles
         WHERE NOT EXISTS (
            SELECT 1
            FROM discovery_items i
            WHERE i.discovery_title_id = discovery_titles.id
         )
         AND NOT EXISTS (
            SELECT 1
            FROM title_recommendation_cards c
            WHERE c.discovery_title_id = discovery_titles.id
              AND c.payload_blob IS NULL
         )",
        &[],
    )
    .await?;
    Ok(())
}

/// Delete the cards no title recommends any more.
///
/// A card is live while a `title_more_like_this_items` row points at it. It
/// carries its own payload, so it is meant to outlive its `discovery_titles`
/// row, which [`delete_unreferenced_discovery_titles_tx`] removes as soon as
/// the payload is stored. A missing discovery title is therefore no sign of an
/// orphan: deleting by it would take away recommendations that are still shown.
async fn delete_orphan_title_recommendation_cards_tx(tx: &mut SqlTx<'_>) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM title_recommendation_cards
         WHERE NOT EXISTS (
            SELECT 1
            FROM title_more_like_this_items m
            WHERE m.discovery_title_id = title_recommendation_cards.discovery_title_id
         )",
        &[],
    )
    .await?;
    Ok(())
}

async fn upsert_title_recommendation_card_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_id: &str,
    item: &DiscoveryItemRecord,
    // `encode_title_recommendation_cards` of `item`, made before the
    // transaction opened.
    payload_blob: &[u8],
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO title_recommendation_cards
         (discovery_title_id, payload_version, payload_blob, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {})
         ON CONFLICT(discovery_title_id) DO UPDATE SET
            payload_version = excluded.payload_version,
            payload_blob = excluded.payload_blob,
            updated_at = excluded.updated_at",
        &[
            SqlArg::Text(discovery_title_id.to_string()),
            SqlArg::I32(TITLE_RECOMMENDATION_PAYLOAD_VERSION),
            SqlArg::OptBytes(Some(payload_blob.to_vec())),
            SqlArg::Timestamp(item.created_at),
            SqlArg::Timestamp(item.updated_at),
        ],
    )
    .await?;
    Ok(())
}

/// The subset of `discovery_title_ids` that already have a `discovery_titles`
/// row, read in one statement for a whole recommendation batch.
async fn existing_discovery_title_ids_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_ids: &[String],
) -> AppResult<HashSet<String>> {
    let mut existing = HashSet::new();
    for chunk in discovery_title_ids.chunks(CLEANUP_ID_CHUNK) {
        let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let rows = SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT id FROM discovery_titles WHERE id IN ({})",
                placeholders(args.len())
            ),
            &args,
        )
        .await?;
        for row in &rows {
            existing.insert(row.text("id")?);
        }
    }
    Ok(existing)
}

async fn insert_title_more_like_this_item_tx(
    tx: &mut SqlTx<'_>,
    title_id: &str,
    item: &DiscoveryItemRecord,
    card_payload: &[u8],
    language: &str,
    discovery_title_id: &str,
    discovery_title_exists: bool,
) -> AppResult<()> {
    let discovery_title_id = discovery_title_id.to_string();
    if discovery_title_exists {
        upsert_discovery_title_tx(tx, item, language, false, false).await?;
    }
    upsert_title_recommendation_card_tx(tx, &discovery_title_id, item, card_payload).await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO title_more_like_this_items
         (source_title_id, discovery_title_id, sort_index, rank_score, best_source,
          source_count, edge_count, relation_count, source_subject_count, created_at, updated_at)
         VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})
         ON CONFLICT(source_title_id, discovery_title_id) DO UPDATE SET
            sort_index = excluded.sort_index,
            rank_score = excluded.rank_score,
            best_source = excluded.best_source,
            source_count = excluded.source_count,
            edge_count = excluded.edge_count,
            relation_count = excluded.relation_count,
            source_subject_count = excluded.source_subject_count,
            updated_at = excluded.updated_at",
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(discovery_title_id),
            SqlArg::I32(item.sort_index),
            SqlArg::OptF64(item.rank_score),
            SqlArg::OptText(item.best_source.clone()),
            SqlArg::OptI32(item.source_count),
            SqlArg::OptI32(item.edge_count),
            SqlArg::OptI32(item.relation_count),
            SqlArg::OptI32(item.source_subject_count),
            SqlArg::Timestamp(item.created_at),
            SqlArg::Timestamp(item.updated_at),
        ],
    )
    .await?;
    Ok(())
}

fn facet_row(facet: &DiscoveryFacetRecord) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(facet.run_id.clone()),
        SqlArg::Text(facet.facet_name.clone()),
        SqlArg::Text(facet.facet_value.clone()),
        SqlArg::OptI64(facet.smg_count),
        SqlArg::OptI64(facet.local_count),
    ]
}

fn insert_sql(table: &str, columns: &[&str]) -> String {
    format!(
        "INSERT INTO {table} ({}) VALUES ({})",
        columns.join(", "),
        placeholders(columns.len())
    )
}

/// Column-list prefix (`INSERT INTO t (a, b, c)`) for `execute_batch_insert`,
/// which supplies the multi-row `VALUES (..),(..)` tail itself.
fn insert_into_prefix(table: &str, columns: &[&str]) -> String {
    format!("INSERT INTO {table} ({})", columns.join(", "))
}

/// Content ratings to store, per discovery title.
type ContentRatingChanges = Vec<(String, Vec<ContentRating>)>;

/// The discovery titles of `items` whose stored content ratings differ from
/// the item's, read before the transaction that stores them opens. The last
/// item of a title decides, as it does for the title row.
async fn changed_discovery_content_ratings(
    datastore: &StoreDatastore,
    items: &[DiscoveryItemRecord],
    language: &str,
) -> AppResult<std::sync::Arc<ContentRatingChanges>> {
    let language = normalize_discovery_language(language);
    let wanted = items
        .iter()
        .map(|item| {
            (
                discovery_title_id_for(&discovery_title_target_key_norm(item), &language),
                item.content_ratings.as_slice(),
            )
        })
        .collect::<BTreeMap<_, _>>();
    let changed =
        changed_content_ratings(datastore.read_exec(), &DISCOVERY_CONTENT_RATINGS, &wanted).await?;
    Ok(std::sync::Arc::new(
        changed
            .into_iter()
            .map(|(discovery_title_id, ratings)| (discovery_title_id, ratings.to_vec()))
            .collect(),
    ))
}

/// The measured matches of a generation's current items for some titles.
/// Served by `idx_discovery_items_active_title` and
/// `idx_discovery_item_subject_links_item`.
const CURRENT_MEASURED_MATCHES_SQL: &str =
    "SELECT i.discovery_title_id, links.subject_key, links.closeness
     FROM discovery_items i
     JOIN discovery_item_subject_links links ON links.item_id = i.id
     WHERE links.link_type = {}
       AND links.closeness IS NOT NULL
       AND i.base_generation_id = {}
       AND i.tombstoned_at IS NULL
       AND i.discovery_title_id IN ({ids})
     ORDER BY i.updated_at ASC, i.id ASC";

/// Fills in the closeness an incremental answer did not measure from the items
/// it is about to supersede. The answer alone says which titles matched: a
/// match it no longer lists is not brought back, and a value it gives stands.
async fn keep_measured_closeness(
    datastore: &StoreDatastore,
    run: &DiscoverySyncRunRecord,
    items: &mut [DiscoveryItemRecord],
) -> AppResult<()> {
    let Some(base_generation_id) = run.base_generation_id.as_deref() else {
        return Ok(());
    };
    let language = normalize_discovery_language(&run.language);
    let unmeasured = items
        .iter_mut()
        .filter(|item| {
            item.matched_subjects
                .iter()
                .any(|subject| subject.closeness.is_none())
        })
        .map(|item| {
            let title_id =
                discovery_title_id_for(&discovery_title_target_key_norm(item), &language);
            (title_id, item)
        })
        .collect::<Vec<_>>();
    if unmeasured.is_empty() {
        return Ok(());
    }
    let title_ids = unmeasured
        .iter()
        .map(|(title_id, _)| title_id.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>();
    let rows = fetch_rows_for_ids(
        datastore,
        CURRENT_MEASURED_MATCHES_SQL,
        &[
            DiscoverySubjectLinkType::Matched.sql_arg(),
            SqlArg::Text(base_generation_id.to_string()),
        ],
        &title_ids,
    )
    .await?;
    let mut measured = HashMap::<String, HashMap<String, f64>>::new();
    for row in rows {
        let Some(closeness) = row.opt_f64("closeness")? else {
            continue;
        };
        measured
            .entry(row.text("discovery_title_id")?)
            .or_default()
            .insert(row.text("subject_key")?, closeness);
    }
    for (title_id, item) in unmeasured {
        let Some(measured) = measured.get(&title_id) else {
            continue;
        };
        for subject in &mut item.matched_subjects {
            if subject.closeness.is_none() {
                subject.closeness = measured.get(subject.key.trim()).copied();
            }
        }
    }
    Ok(())
}

/// Stores what [`changed_discovery_content_ratings`] found. The title rows
/// have to be written first.
async fn write_discovery_content_ratings_tx(
    tx: &mut SqlTx<'_>,
    changed: &[(String, Vec<ContentRating>)],
) -> AppResult<()> {
    write_content_ratings_tx(tx, &DISCOVERY_CONTENT_RATINGS, changed)
        .await
        .inspect_err(|error| {
            tracing::warn!(
                title_count = changed.len(),
                error = %error,
                "failed to persist discovery content ratings"
            );
        })
}

async fn upsert_discovery_title_tx(
    tx: &mut SqlTx<'_>,
    item: &DiscoveryItemRecord,
    language: &str,
    replace_canonical_tags: bool,
    replace_canonical_ratings: bool,
) -> AppResult<String> {
    let language = normalize_discovery_language(language);
    let target_key_norm = discovery_title_target_key_norm(item);
    let discovery_title_id = discovery_title_id_for(&target_key_norm, &language);
    let args = title_args(item, &discovery_title_id, &target_key_norm, &language)?;
    SqlRuntime::execute(SqlExec::Tx(tx), &upsert_discovery_title_sql(), &args)
        .await
        .inspect_err(|error| {
            log_discovery_item_persistence_failure("upsert_discovery_title", item, error);
        })?;
    if replace_canonical_tags {
        replace_discovery_title_metadata_tags_tx(tx, &discovery_title_id, &item.canonical_tags)
            .await
            .inspect_err(|error| {
                log_discovery_item_persistence_failure(
                    "replace_discovery_title_canonical_tags",
                    item,
                    error,
                );
            })?;
    }
    let ratings = TitleRatingSummary {
        rating: item.rating,
        rating_sources: item.rating_sources.clone(),
        external_ratings: item.external_ratings.clone(),
    };
    if replace_canonical_ratings
        || ratings.rating.is_some()
        || !ratings.rating_sources.is_empty()
        || !ratings.external_ratings.is_empty()
    {
        replace_discovery_title_metadata_ratings_tx(tx, &discovery_title_id, &ratings)
            .await
            .inspect_err(|error| {
                log_discovery_item_persistence_failure(
                    "replace_discovery_title_ratings",
                    item,
                    error,
                );
            })?;
    }
    insert_title_children_tx(tx, item, &discovery_title_id)
        .await
        .inspect_err(|error| {
            log_discovery_item_persistence_failure("insert_discovery_title_children", item, error);
        })?;
    Ok(discovery_title_id)
}

fn title_args(
    item: &DiscoveryItemRecord,
    discovery_title_id: &str,
    target_key_norm: &str,
    language: &str,
) -> AppResult<Vec<SqlArg>> {
    Ok(vec![
        SqlArg::Text(discovery_title_id.to_string()),
        SqlArg::Text(item.target_key.clone()),
        SqlArg::Text(target_key_norm.to_string()),
        SqlArg::Text(language.to_string()),
        SqlArg::Text(item.target_kind.clone()),
        SqlArg::Bool(item.resolved),
        SqlArg::OptText(item.resolved_title_id.clone()),
        SqlArg::Text(item.display_title.clone()),
        SqlArg::OptText(item.original_title.clone()),
        SqlArg::OptText(item.sort_title.clone()),
        SqlArg::OptI32(item.year),
        SqlArg::OptText(item.poster_path.clone()),
        SqlArg::OptText(item.poster_url.clone()),
        SqlArg::OptText(item.background_url.clone()),
        SqlArg::OptText(item.overview.clone()),
        SqlArg::OptText(item.content_type.clone()),
        SqlArg::OptText(item.original_language.clone()),
        SqlArg::OptText(item.origin_country.clone()),
        SqlArg::Bool(item.is_adult),
        SqlArg::Text(scryer_codec::json::to_string(&item.affinity_signals).map_err(repo_err)?),
        SqlArg::OptText(item.tmdb_collection_id.clone()),
        SqlArg::OptText(item.tmdb_collection_name.clone()),
        SqlArg::Timestamp(item.created_at),
        SqlArg::Timestamp(item.updated_at),
    ])
}

fn occurrence_args(item: &DiscoveryItemRecord, discovery_title_id: &str) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(item.id.clone()),
        SqlArg::Text(item.run_id.clone()),
        SqlArg::OptText(item.base_generation_id.clone()),
        SqlArg::Text(discovery_title_id.to_string()),
        SqlArg::Text(item.source_run_kind.code().to_string()),
        SqlArg::OptText(item.section_id.clone()),
        SqlArg::I32(item.sort_index),
        SqlArg::OptText(item.best_source.clone()),
        SqlArg::OptI32(item.source_count),
        SqlArg::OptI32(item.edge_count),
        SqlArg::OptI32(item.relation_count),
        SqlArg::OptI32(item.source_subject_count),
        SqlArg::OptF64(item.rank_score),
        SqlArg::OptF64(item.recommendation_score),
        SqlArg::OptF64(item.base_rank),
        SqlArg::OptI32(item.top_reason.map(|reason| i32::from(reason.code()))),
        SqlArg::I32(item.matched_subject_count),
        SqlArg::Bool(item.owned_in_input),
        SqlArg::OptText(item.tombstoned_by_run_id.clone()),
        SqlArg::OptTimestamp(item.tombstoned_at),
        SqlArg::Timestamp(item.created_at),
        SqlArg::Timestamp(item.updated_at),
    ]
}

async fn insert_item_children_tx(tx: &mut SqlTx<'_>, item: &DiscoveryItemRecord) -> AppResult<()> {
    if let Some(section_id) = item.section_id.as_deref() {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO discovery_section_items
             (run_id, section_id, item_id, sort_index)
             VALUES ({}, {}, {}, {})",
            &[
                SqlArg::Text(item.run_id.clone()),
                SqlArg::Text(section_id.to_string()),
                SqlArg::Text(item.id.clone()),
                SqlArg::I32(item.sort_index),
            ],
        )
        .await?;
    }

    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO discovery_item_subject_links \
         (item_id, run_id, link_type, subject_key, sort_index, closeness)",
        6,
        subject_link_rows(item),
        "ON CONFLICT DO NOTHING",
    )
    .await?;

    let provenance_rows: Vec<Vec<SqlArg>> = item
        .library_provenance
        .iter()
        .map(|provenance| library_provenance_row(item, provenance))
        .collect();
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO discovery_item_library_provenance \
         (item_id, run_id, subject_key, title_id, library_id)",
        5,
        provenance_rows,
        "ON CONFLICT DO NOTHING",
    )
    .await?;
    Ok(())
}

async fn insert_title_children_tx(
    tx: &mut SqlTx<'_>,
    item: &DiscoveryItemRecord,
    discovery_title_id: &str,
) -> AppResult<()> {
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "status_tag",
        None,
        &item.status_tags,
    )
    .await?;
    insert_title_terms_tx(tx, discovery_title_id, "source", None, &item.sources).await?;
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "relation_type",
        None,
        &item.relation_types,
    )
    .await?;
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "relation_subtype",
        None,
        &item.relation_subtypes,
    )
    .await?;
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "chart_signal",
        None,
        &item.chart_signals,
    )
    .await?;
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "provider_signal",
        None,
        &item.provider_signals,
    )
    .await?;
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "facet_term",
        None,
        &item.facet_terms,
    )
    .await?;
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "context_term",
        None,
        &item.context_terms,
    )
    .await?;
    if let Some(media_kind) = discovery_item_authoritative_media_kind(item) {
        insert_title_terms_tx(tx, discovery_title_id, "media_kind", None, &[media_kind]).await?;
    }
    // Project SMG studio_slug / person_ids into the reverse-indexed
    // terms table so "more from studio / person" lookups reuse the existing
    // idx_discovery_title_terms_kind_value index (zero schema migration).
    if let Some(studio_slug) = &item.studio_slug {
        insert_title_terms_tx(
            tx,
            discovery_title_id,
            "studio",
            None,
            std::slice::from_ref(studio_slug),
        )
        .await?;
    }
    if !item.person_ids.is_empty() {
        let person_values = item
            .person_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        insert_title_terms_tx(tx, discovery_title_id, "person", None, &person_values).await?;
    }
    for (index, source_tag) in item.source_tags.iter().enumerate() {
        insert_title_source_tag_tx(tx, discovery_title_id, source_tag, index as i32).await?;
    }
    for (index, external_id) in item.external_ids.iter().enumerate() {
        insert_title_external_id_tx(tx, discovery_title_id, external_id, index as i32).await?;
    }
    Ok(())
}

async fn insert_title_terms_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_id: &str,
    term_kind: &str,
    term_category: Option<&str>,
    values: &[String],
) -> AppResult<()> {
    // Accumulate one row per non-empty term, preserving the trim/skip-empty
    // rule and the original enumerate index as sort_index, then batch-insert.
    let mut rows: Vec<Vec<SqlArg>> = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        rows.push(vec![
            SqlArg::Text(discovery_title_id.to_string()),
            SqlArg::Text(term_kind.to_string()),
            SqlArg::Text(storage_text(term_category)),
            SqlArg::Text(value.to_string()),
            SqlArg::I32(index as i32),
        ]);
    }
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO discovery_title_terms \
         (discovery_title_id, term_kind, term_category, term_value, sort_index)",
        5,
        rows,
        "ON CONFLICT DO NOTHING",
    )
    .await?;
    Ok(())
}

async fn insert_title_source_tag_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_id: &str,
    source_tag: &DiscoverySourceTagRecord,
    index: i32,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO discovery_title_source_tags
         (discovery_title_id, category, name, sort_index)
         VALUES ({}, {}, {}, {})
         ON CONFLICT DO NOTHING",
        &[
            SqlArg::Text(discovery_title_id.to_string()),
            SqlArg::Text(storage_text(source_tag.category.as_deref())),
            SqlArg::Text(storage_text(source_tag.name.as_deref())),
            SqlArg::I32(index),
        ],
    )
    .await?;
    if let Some(name) = source_tag.name.as_deref() {
        insert_title_terms_tx(
            tx,
            discovery_title_id,
            "source_tag",
            source_tag.category.as_deref(),
            &[name.to_string()],
        )
        .await?;
    }
    insert_title_terms_tx(
        tx,
        discovery_title_id,
        "source_tag_value",
        source_tag.category.as_deref(),
        &source_tag.values,
    )
    .await?;
    // Accumulate one row per non-empty value (preserving the trim/skip-empty
    // rule and the original enumerate index as value_sort_index), then batch.
    let mut value_rows: Vec<Vec<SqlArg>> = Vec::with_capacity(source_tag.values.len());
    for (value_index, value) in source_tag.values.iter().enumerate() {
        let value = value.trim();
        if value.is_empty() {
            continue;
        }
        value_rows.push(vec![
            SqlArg::Text(discovery_title_id.to_string()),
            SqlArg::I32(index),
            SqlArg::Text(value.to_string()),
            SqlArg::I32(value_index as i32),
        ]);
    }
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO discovery_title_source_tag_values \
         (discovery_title_id, source_tag_sort_index, source_tag_value, value_sort_index)",
        4,
        value_rows,
        "ON CONFLICT DO NOTHING",
    )
    .await?;
    Ok(())
}

async fn insert_title_external_id_tx(
    tx: &mut SqlTx<'_>,
    discovery_title_id: &str,
    external_id: &DiscoveryExternalIdRecord,
    index: i32,
) -> AppResult<()> {
    let source = external_id.source.trim();
    let id = external_id.id.trim();
    let key = external_id.key.trim();
    let identity = if id.is_empty() { key } else { id };
    if source.is_empty() || identity.is_empty() {
        return Ok(());
    }
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO discovery_title_external_ids
         (discovery_title_id, source, external_kind, external_id, external_key, external_identity, sort_index)
         VALUES ({}, {}, {}, {}, {}, {}, {})
         ON CONFLICT(discovery_title_id, source, external_kind, external_identity)
         DO UPDATE SET
            sort_index = CASE
                WHEN discovery_title_external_ids.sort_index <= excluded.sort_index
                    THEN discovery_title_external_ids.sort_index
                ELSE excluded.sort_index
            END",
        &[
            SqlArg::Text(discovery_title_id.to_string()),
            SqlArg::Text(source.to_ascii_lowercase()),
            SqlArg::Text(external_id.kind.trim().to_ascii_lowercase()),
            SqlArg::Text(id.to_string()),
            SqlArg::Text(key.to_string()),
            SqlArg::Text(identity.to_string()),
            SqlArg::I32(index),
        ],
    )
    .await?;
    Ok(())
}

/// Term kinds whose rows a commit replaces. A kind missing from this list is
/// never removed, so a kind added to `insert_title_children_tx` without a
/// matching entry in `DiscoveryTitleChildKeys::add_item` is kept, not lost.
const DISCOVERY_REPLACED_TERM_KINDS: &[&str] = &[
    "status_tag",
    "source",
    "relation_type",
    "relation_subtype",
    "chart_signal",
    "provider_signal",
    "facet_term",
    "context_term",
    "media_kind",
    "studio",
    "person",
    "source_tag",
    "source_tag_value",
];

/// The child rows a commit's items give one discovery title, keyed as each
/// child table's unique constraint keys them, and the kinds the commit speaks
/// for. A kind the commit does not speak for keeps every row it has: a field
/// the payload leaves out means "unknown", not "none".
#[derive(Default)]
struct DiscoveryTitleChildKeys {
    /// Term kinds whose rows this commit replaces on this title. External ids
    /// are listed as `external_id`.
    authoritative: HashSet<&'static str>,
    /// (term_kind, term_category, term_value)
    terms: HashSet<(String, String, String)>,
    /// (sort_index, category, name)
    source_tags: HashSet<(i32, String, String)>,
    /// (source_tag_sort_index, source_tag_value)
    source_tag_values: HashSet<(i32, String)>,
    /// (source, external_kind, external_identity)
    external_ids: HashSet<(String, String, String)>,
}

impl DiscoveryTitleChildKeys {
    /// Adds the keys `insert_title_children_tx` writes for `item`, with the
    /// same trimming and skipping rules, and the kinds `item` speaks for.
    ///
    /// Every discovery feed selects status tags, sources, relation types and
    /// subtypes, chart and provider signals and source tags, so an empty list
    /// there means the title has none. Facet and context terms are selected
    /// only by the context snapshot and changes feeds (`context_fields`).
    /// Studio, people and media kind count only when the item carries a
    /// value, and external ids only when it carries at least one: no feed
    /// selects studio or people, and a title is never left without identity.
    fn add_item(&mut self, item: &DiscoveryItemRecord, context_fields: bool) {
        self.authoritative.extend([
            "status_tag",
            "source",
            "relation_type",
            "relation_subtype",
            "chart_signal",
            "provider_signal",
            "source_tag",
            "source_tag_value",
        ]);
        if context_fields {
            self.authoritative.extend(["facet_term", "context_term"]);
        }
        if discovery_item_authoritative_media_kind(item).is_some() {
            self.authoritative.insert("media_kind");
        }
        if item
            .studio_slug
            .as_deref()
            .is_some_and(|slug| !slug.trim().is_empty())
        {
            self.authoritative.insert("studio");
        }
        if !item.person_ids.is_empty() {
            self.authoritative.insert("person");
        }
        if item.external_ids.iter().any(|external_id| {
            !external_id.source.trim().is_empty()
                && !(external_id.id.trim().is_empty() && external_id.key.trim().is_empty())
        }) {
            self.authoritative.insert("external_id");
        }
        let mut add_terms = |kind: &str, category: Option<&str>, values: &[String]| {
            for value in values {
                let value = value.trim();
                if !value.is_empty() {
                    self.terms.insert((
                        kind.to_string(),
                        storage_text(category),
                        value.to_string(),
                    ));
                }
            }
        };
        add_terms("status_tag", None, &item.status_tags);
        add_terms("source", None, &item.sources);
        add_terms("relation_type", None, &item.relation_types);
        add_terms("relation_subtype", None, &item.relation_subtypes);
        add_terms("chart_signal", None, &item.chart_signals);
        add_terms("provider_signal", None, &item.provider_signals);
        add_terms("facet_term", None, &item.facet_terms);
        add_terms("context_term", None, &item.context_terms);
        if let Some(media_kind) = discovery_item_authoritative_media_kind(item) {
            add_terms("media_kind", None, &[media_kind]);
        }
        if let Some(studio_slug) = &item.studio_slug {
            add_terms("studio", None, std::slice::from_ref(studio_slug));
        }
        let person_values = item
            .person_ids
            .iter()
            .map(|id| id.to_string())
            .collect::<Vec<_>>();
        add_terms("person", None, &person_values);
        for source_tag in &item.source_tags {
            let category = source_tag.category.as_deref();
            if let Some(name) = source_tag.name.as_deref() {
                add_terms("source_tag", category, &[name.to_string()]);
            }
            add_terms("source_tag_value", category, &source_tag.values);
        }
        for (index, source_tag) in item.source_tags.iter().enumerate() {
            let index = index as i32;
            self.source_tags.insert((
                index,
                storage_text(source_tag.category.as_deref()),
                storage_text(source_tag.name.as_deref()),
            ));
            for value in &source_tag.values {
                let value = value.trim();
                if !value.is_empty() {
                    self.source_tag_values.insert((index, value.to_string()));
                }
            }
        }
        for external_id in &item.external_ids {
            let source = external_id.source.trim();
            let id = external_id.id.trim();
            let key = external_id.key.trim();
            let identity = if id.is_empty() { key } else { id };
            if source.is_empty() || identity.is_empty() {
                continue;
            }
            self.external_ids.insert((
                source.to_ascii_lowercase(),
                external_id.kind.trim().to_ascii_lowercase(),
                identity.to_string(),
            ));
        }
    }
}

/// Removes the child rows (terms, source tags, source tag values and external
/// ids) that titles written by this commit no longer have.
///
/// Only titles no other live owner references are touched. The live owners
/// of a discovery title are:
/// - an item, other than this commit's, of a run a sync state row points at
///   (active context, active public feed or in-flight snapshot), or of an
///   incremental run based on the active context run;
/// - an item whose run is not a recorded sync run (its owner is unknown);
/// - a "more like this" row of a library title.
///
/// Items of older generations that history retention still keeps are not
/// owners: no list reads them, and they hydrate from these same title rows.
/// Several owners can give one title different occurrence terms (sources,
/// chart signals and the like), and the rows are not stored per owner, so a
/// shared title keeps every row it has. Rows of titles this commit did not
/// write are never read or removed.
async fn delete_stale_discovery_title_children_tx(
    tx: &mut SqlTx<'_>,
    run_id: &str,
    items: &[DiscoveryItemRecord],
    language: &str,
    context_fields: bool,
) -> AppResult<()> {
    let language = normalize_discovery_language(language);
    let mut expected: std::collections::BTreeMap<String, DiscoveryTitleChildKeys> =
        std::collections::BTreeMap::new();
    for item in items {
        let title_id = discovery_title_id_for(&discovery_title_target_key_norm(item), &language);
        expected
            .entry(title_id)
            .or_default()
            .add_item(item, context_fields);
    }
    if expected.is_empty() {
        return Ok(());
    }

    let mut live_run_ids = Vec::new();
    let mut context_run_ids = Vec::new();
    for row in SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT last_success_generation_id, last_public_feed_generation_id,
                inflight_context_snapshot_run_id
         FROM discovery_sync_state",
        &[],
    )
    .await?
    {
        if let Some(context_run_id) = row.opt_text("last_success_generation_id")? {
            live_run_ids.push(context_run_id.clone());
            context_run_ids.push(context_run_id);
        }
        if let Some(public_run_id) = row.opt_text("last_public_feed_generation_id")? {
            live_run_ids.push(public_run_id);
        }
        if let Some(inflight_run_id) = row.opt_text("inflight_context_snapshot_run_id")? {
            live_run_ids.push(inflight_run_id);
        }
    }

    let mut owner_clauses =
        vec!["NOT EXISTS (SELECT 1 FROM discovery_sync_runs r WHERE r.id = i.run_id)".to_string()];
    if !live_run_ids.is_empty() {
        owner_clauses.push(format!(
            "i.run_id IN ({})",
            placeholders(live_run_ids.len())
        ));
    }
    if !context_run_ids.is_empty() {
        owner_clauses.push(format!(
            "i.base_generation_id IN ({})",
            placeholders(context_run_ids.len())
        ));
    }
    let owner_clause = owner_clauses.join(" OR ");
    let title_ids = expected.keys().cloned().collect::<Vec<_>>();
    let mut shared = HashSet::new();
    for chunk in title_ids.chunks(500) {
        let chunk_args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let mut args = chunk_args.clone();
        args.push(SqlArg::Text(run_id.to_string()));
        args.extend(live_run_ids.iter().cloned().map(SqlArg::Text));
        args.extend(context_run_ids.iter().cloned().map(SqlArg::Text));
        args.extend(chunk_args);
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT i.discovery_title_id AS discovery_title_id
                 FROM discovery_items i
                 WHERE i.discovery_title_id IN ({in_clause})
                   AND i.run_id <> {{}}
                   AND ({owner_clause})
                 UNION
                 SELECT m.discovery_title_id AS discovery_title_id
                 FROM title_more_like_this_items m
                 WHERE m.discovery_title_id IN ({in_clause})",
                in_clause = placeholders(chunk.len())
            ),
            &args,
        )
        .await?
        {
            shared.insert(row.text("discovery_title_id")?);
        }
    }
    let owned = title_ids
        .into_iter()
        .filter(|title_id| !shared.contains(title_id))
        .collect::<Vec<_>>();

    for chunk in owned.chunks(500) {
        let chunk_args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
        let in_clause = placeholders(chunk.len());

        let mut stale_terms = Vec::new();
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT discovery_title_id, term_kind, term_category, term_value
                 FROM discovery_title_terms
                 WHERE discovery_title_id IN ({in_clause})"
            ),
            &chunk_args,
        )
        .await?
        {
            let title_id = row.text("discovery_title_id")?;
            let key = (
                row.text("term_kind")?,
                row.text("term_category")?,
                row.text("term_value")?,
            );
            if DISCOVERY_REPLACED_TERM_KINDS.contains(&key.0.as_str())
                && expected.get(&title_id).is_some_and(|keys| {
                    keys.authoritative.contains(key.0.as_str()) && !keys.terms.contains(&key)
                })
            {
                stale_terms.push((title_id, key));
            }
        }
        delete_discovery_title_child_rows_tx(
            tx,
            "discovery_title_terms",
            &[
                "discovery_title_id",
                "term_kind",
                "term_category",
                "term_value",
            ],
            stale_terms
                .into_iter()
                .map(|(title_id, (kind, category, value))| {
                    vec![
                        SqlArg::Text(title_id),
                        SqlArg::Text(kind),
                        SqlArg::Text(category),
                        SqlArg::Text(value),
                    ]
                })
                .collect(),
        )
        .await?;

        let mut stale_source_tags = Vec::new();
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT discovery_title_id, sort_index, category, name
                 FROM discovery_title_source_tags
                 WHERE discovery_title_id IN ({in_clause})"
            ),
            &chunk_args,
        )
        .await?
        {
            let title_id = row.text("discovery_title_id")?;
            let key = (
                row.i32("sort_index")?,
                row.text("category")?,
                row.text("name")?,
            );
            if expected.get(&title_id).is_some_and(|keys| {
                keys.authoritative.contains("source_tag") && !keys.source_tags.contains(&key)
            }) {
                stale_source_tags.push((title_id, key));
            }
        }
        delete_discovery_title_child_rows_tx(
            tx,
            "discovery_title_source_tags",
            &["discovery_title_id", "sort_index", "category", "name"],
            stale_source_tags
                .into_iter()
                .map(|(title_id, (sort_index, category, name))| {
                    vec![
                        SqlArg::Text(title_id),
                        SqlArg::I32(sort_index),
                        SqlArg::Text(category),
                        SqlArg::Text(name),
                    ]
                })
                .collect(),
        )
        .await?;

        let mut stale_source_tag_values = Vec::new();
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT discovery_title_id, source_tag_sort_index, source_tag_value
                 FROM discovery_title_source_tag_values
                 WHERE discovery_title_id IN ({in_clause})"
            ),
            &chunk_args,
        )
        .await?
        {
            let title_id = row.text("discovery_title_id")?;
            let key = (
                row.i32("source_tag_sort_index")?,
                row.text("source_tag_value")?,
            );
            if expected.get(&title_id).is_some_and(|keys| {
                keys.authoritative.contains("source_tag_value")
                    && !keys.source_tag_values.contains(&key)
            }) {
                stale_source_tag_values.push((title_id, key));
            }
        }
        delete_discovery_title_child_rows_tx(
            tx,
            "discovery_title_source_tag_values",
            &[
                "discovery_title_id",
                "source_tag_sort_index",
                "source_tag_value",
            ],
            stale_source_tag_values
                .into_iter()
                .map(|(title_id, (sort_index, value))| {
                    vec![
                        SqlArg::Text(title_id),
                        SqlArg::I32(sort_index),
                        SqlArg::Text(value),
                    ]
                })
                .collect(),
        )
        .await?;

        let mut stale_external_ids = Vec::new();
        for row in SqlRuntime::fetch_all(
            SqlExec::Tx(tx),
            &format!(
                "SELECT discovery_title_id, source, external_kind, external_identity
                 FROM discovery_title_external_ids
                 WHERE discovery_title_id IN ({in_clause})"
            ),
            &chunk_args,
        )
        .await?
        {
            let title_id = row.text("discovery_title_id")?;
            let key = (
                row.text("source")?,
                row.text("external_kind")?,
                row.text("external_identity")?,
            );
            if expected.get(&title_id).is_some_and(|keys| {
                keys.authoritative.contains("external_id") && !keys.external_ids.contains(&key)
            }) {
                stale_external_ids.push((title_id, key));
            }
        }
        delete_discovery_title_child_rows_tx(
            tx,
            "discovery_title_external_ids",
            &[
                "discovery_title_id",
                "source",
                "external_kind",
                "external_identity",
            ],
            stale_external_ids
                .into_iter()
                .map(|(title_id, (source, kind, identity))| {
                    vec![
                        SqlArg::Text(title_id),
                        SqlArg::Text(source),
                        SqlArg::Text(kind),
                        SqlArg::Text(identity),
                    ]
                })
                .collect(),
        )
        .await?;
    }
    Ok(())
}

/// Deletes the rows of one discovery title child table whose `columns` equal
/// one of `rows`, a chunk of rows per statement. Each row gives every key
/// column of the table's unique constraint, so it names exactly one row.
async fn delete_discovery_title_child_rows_tx(
    tx: &mut SqlTx<'_>,
    table: &'static str,
    columns: &[&str],
    rows: Vec<Vec<SqlArg>>,
) -> AppResult<()> {
    const ROWS_PER_STATEMENT: usize = 200;
    let row_clause = format!(
        "({})",
        columns
            .iter()
            .map(|column| format!("{column} = {{}}"))
            .collect::<Vec<_>>()
            .join(" AND ")
    );
    for chunk in rows.chunks(ROWS_PER_STATEMENT) {
        let sql = format!(
            "DELETE FROM {table} WHERE {}",
            vec![row_clause.as_str(); chunk.len()].join(" OR ")
        );
        let args = chunk.iter().flatten().cloned().collect::<Vec<_>>();
        SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
    }
    Ok(())
}

/// Stores the packed rank components of a run's items in one batched insert
/// (the runtime splits it to stay inside the bind limits). Items with no
/// components get no row.
async fn insert_item_rank_blobs_tx(
    tx: &mut SqlTx<'_>,
    items: &[DiscoveryItemRecord],
) -> AppResult<()> {
    let mut rows = Vec::new();
    for item in items {
        if let Some(blob) =
            encode_rank_blob(&item.rank_components).map_err(rank_blob_write_error)?
        {
            rows.push(vec![
                SqlArg::Text(item.id.clone()),
                SqlArg::OptBytes(Some(blob)),
            ]);
        }
    }
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO discovery_item_rank_blobs (item_id, components)",
        2,
        rows,
        "ON CONFLICT (item_id) DO UPDATE SET components = excluded.components",
    )
    .await?;
    Ok(())
}

/// A run's blobs could not be packed; the write fails as a whole.
fn rank_blob_write_error(error: RankBlobError) -> AppError {
    AppError::Repository(error.to_string())
}

/// One row per non-empty subject key of `item`, under its position in its list.
/// Only a matched subject has a closeness.
fn subject_link_rows(item: &DiscoveryItemRecord) -> Vec<Vec<SqlArg>> {
    let matched = item
        .matched_subjects
        .iter()
        .enumerate()
        .map(|(index, subject)| {
            (
                DiscoverySubjectLinkType::Matched,
                index,
                subject.key.as_str(),
                subject.closeness,
            )
        });
    let changed = item
        .change_subject_keys
        .iter()
        .enumerate()
        .map(|(index, key)| (DiscoverySubjectLinkType::Change, index, key.as_str(), None));
    let removed = item
        .removed_subject_keys
        .iter()
        .enumerate()
        .map(|(index, key)| (DiscoverySubjectLinkType::Removed, index, key.as_str(), None));
    matched
        .chain(changed)
        .chain(removed)
        .filter_map(|(link_type, index, subject_key, closeness)| {
            let subject_key = subject_key.trim();
            (!subject_key.is_empty()).then(|| {
                vec![
                    SqlArg::Text(item.id.clone()),
                    SqlArg::Text(item.run_id.clone()),
                    link_type.sql_arg(),
                    SqlArg::Text(subject_key.to_string()),
                    SqlArg::I32(index as i32),
                    SqlArg::OptF64(closeness),
                ]
            })
        })
        .collect()
}

fn library_provenance_row(
    item: &DiscoveryItemRecord,
    provenance: &DiscoveryItemLibraryProvenanceRecord,
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(item.id.clone()),
        SqlArg::Text(item.run_id.clone()),
        SqlArg::Text(provenance.subject_key.clone()),
        SqlArg::Text(storage_text(provenance.title_id.as_deref())),
        SqlArg::Text(storage_text(provenance.library_id.as_deref())),
    ]
}

fn json_arg(datastore: &StoreDatastore, raw: &str) -> AppResult<SqlArg> {
    match datastore {
        StoreDatastore::Sqlite { .. } => Ok(SqlArg::Text(raw.to_string())),
        StoreDatastore::Postgres { .. } => scryer_codec::json::from_str::<JsonValue>(raw)
            .map(SqlArg::Json)
            .map_err(repo_err),
    }
}

fn opt_json_arg(datastore: &StoreDatastore, raw: Option<&str>) -> AppResult<SqlArg> {
    match (datastore, raw) {
        (StoreDatastore::Sqlite { .. }, Some(raw)) => Ok(SqlArg::OptText(Some(raw.to_string()))),
        (StoreDatastore::Sqlite { .. }, None) => Ok(SqlArg::OptText(None)),
        (StoreDatastore::Postgres { .. }, Some(raw)) => {
            scryer_codec::json::from_str::<JsonValue>(raw)
                .map(|value| SqlArg::OptJson(Some(value)))
                .map_err(repo_err)
        }
        (StoreDatastore::Postgres { .. }, None) => Ok(SqlArg::OptJson(None)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;
    use scryer_application::{
        AppError, DISCOVERY_DEFAULT_SCOPE_KEY, DiscoveryContentCertification,
        DiscoveryContentRating, DiscoveryItemsQuery, DiscoveryItemsStorageQuery,
        DiscoveryRankComponentKind, DiscoveryRankComponentSource, TitleExternalRating,
    };
    use scryer_domain::{CanonicalMediaTag, Id};
    use scryer_infrastructure_datastore::postgres::PostgresServices;
    use scryer_infrastructure_datastore::{MigrationMode, SqliteServices};
    use serde_json::json;
    use std::assert_matches;

    #[test]
    fn a_media_kind_is_one_the_gateway_uses_for_a_facet() {
        for (stored, kind) in [
            ("movie", Some("movie")),
            ("series", Some("series")),
            ("anime", Some("anime")),
            (" Anime ", Some("anime")),
            ("tv", None),
            ("", None),
        ] {
            assert_eq!(normalized_discovery_media_kind(Some(stored)), kind);
        }
        assert_eq!(normalized_discovery_media_kind(None), None);
    }

    fn canonical_genre_tags(labels: &[&str]) -> Vec<CanonicalMediaTag> {
        labels
            .iter()
            .map(|label| CanonicalMediaTag {
                affinity_signals: Vec::new(),
                key: format!(
                    "canonical:genre:{}",
                    label.trim().to_ascii_lowercase().replace(' ', "_")
                ),
                category: "genre".to_string(),
                name: (*label).to_string(),
                confidence: Some(1.0),
                sources: Vec::new(),
                source_tag_keys: Vec::new(),
                is_adult: false,
                is_spoiler: false,
            })
            .collect()
    }

    async fn discovery_title_tag_count(pool: &sqlx::SqlitePool, target_key_norm: &str) -> i64 {
        sqlx::query_scalar(
            "SELECT COUNT(*)
               FROM discovery_title_metadata_tags tags
               JOIN discovery_titles titles ON titles.id = tags.discovery_title_id
              WHERE titles.target_key_norm = ?",
        )
        .bind(target_key_norm)
        .fetch_one(pool)
        .await
        .expect("discovery title tag count should load")
    }

    async fn discovery_title_rating_row_count(
        pool: &sqlx::SqlitePool,
        target_key_norm: &str,
    ) -> i64 {
        sqlx::query_scalar(
            "SELECT
                (SELECT COUNT(*)
                   FROM discovery_title_metadata_rating_summaries ratings
                   JOIN discovery_titles titles ON titles.id = ratings.discovery_title_id
                  WHERE titles.target_key_norm = ?)
              + (SELECT COUNT(*)
                   FROM discovery_title_metadata_rating_sources ratings
                   JOIN discovery_titles titles ON titles.id = ratings.discovery_title_id
                  WHERE titles.target_key_norm = ?)
              + (SELECT COUNT(*)
                   FROM discovery_title_metadata_external_ratings ratings
                   JOIN discovery_titles titles ON titles.id = ratings.discovery_title_id
                  WHERE titles.target_key_norm = ?)",
        )
        .bind(target_key_norm)
        .bind(target_key_norm)
        .bind(target_key_norm)
        .fetch_one(pool)
        .await
        .expect("discovery title rating row count should load")
    }

    #[test]
    fn canonical_facet_filter_values_accepts_labels_and_terms() {
        let values = canonical_facet_filter_values(
            "genre",
            &[
                "Action".to_string(),
                "Science Fiction".to_string(),
                "canonical:genre:drama".to_string(),
            ],
        );

        assert!(values.contains(&"canonical:genre:action".to_string()));
        assert!(values.contains(&"canonical:genre:science_fiction".to_string()));
        assert!(values.contains(&"canonical:genre:science-fiction".to_string()));
        assert!(values.contains(&"canonical:genre:science fiction".to_string()));
        assert!(values.contains(&"canonical:genre:drama".to_string()));
    }

    async fn tombstone_fixture() -> (StoreDatastore, sqlx::SqlitePool) {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::raw_sql(
            "CREATE TABLE discovery_titles (id TEXT PRIMARY KEY, target_key TEXT NOT NULL,
                 target_key_norm TEXT NOT NULL, language TEXT NOT NULL,
                 UNIQUE (target_key_norm, language));
             CREATE TABLE discovery_items (id TEXT PRIMARY KEY, base_generation_id TEXT,
                 discovery_title_id TEXT, tombstoned_by_run_id TEXT, tombstoned_at TEXT,
                 updated_at TEXT);
             INSERT INTO discovery_titles VALUES
                 ('t-emberfall-eng', 'tmdb:movie:10', 'tmdb:movie:10', 'eng'),
                 ('t-emberfall-jpn', 'TMDB:Movie:10', 'tmdb:movie:10', 'jpn'),
                 ('t-cinderwake', 'TMDB:Movie:11', 'tmdb:movie:11', 'eng'),
                 ('t-ashgrove-blank', '', '__scryer_occurrence:item-blank', 'eng'),
                 ('t-ashgrove-space', '  ', '__scryer_occurrence:item-space', 'eng');
             INSERT INTO discovery_items VALUES
                 ('i1', 'base', 't-emberfall-eng', NULL, NULL, 'old'),
                 ('i2', 'base', 't-emberfall-jpn', NULL, NULL, 'old'),
                 ('i3', 'other', 't-emberfall-eng', NULL, NULL, 'old'),
                 ('i4', 'base', 't-cinderwake', NULL, NULL, 'old'),
                 ('i5', 'base', 't-cinderwake', 'earlier', 'earlier', 'old'),
                 ('i6', 'base', 't-ashgrove-blank', NULL, NULL, 'old'),
                 ('i7', 'base', 't-ashgrove-space', NULL, NULL, 'old');",
        )
        .execute(&pool)
        .await
        .unwrap();
        let datastore = StoreDatastore::sqlite(
            pool.clone(),
            std::sync::Arc::new(tokio::sync::Mutex::new(())),
        );
        (datastore, pool)
    }

    async fn tombstone_rows(pool: &sqlx::SqlitePool) -> Vec<(String, Option<String>, bool)> {
        sqlx::query_as(
            "SELECT id, tombstoned_by_run_id, updated_at <> 'old' FROM discovery_items ORDER BY id",
        )
        .fetch_all(pool)
        .await
        .unwrap()
    }

    #[tokio::test]
    async fn child_rows_above_the_bind_ceiling_match_one_statement_per_id() {
        let pool = sqlx::sqlite::SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .unwrap();
        sqlx::raw_sql(
            "CREATE TABLE child (item_id TEXT, value TEXT);
             INSERT INTO child VALUES ('ashgrove', 'b'), ('ashgrove', 'a'),
                 ('cinderwake', 'c'), ('emberfall', 'e'), ('unrequested', 'x');",
        )
        .execute(&pool)
        .await
        .unwrap();
        let datastore = StoreDatastore::sqlite(
            pool.clone(),
            std::sync::Arc::new(tokio::sync::Mutex::new(())),
        );
        let template = "SELECT item_id, value FROM child WHERE item_id IN ({})
                        ORDER BY item_id ASC, value ASC";
        let decode = |rows: Vec<SqlRow>| {
            rows.iter()
                .map(|row| (row.text("item_id").unwrap(), row.text("value").unwrap()))
                .collect::<Vec<_>>()
        };
        let small = ["emberfall", "ashgrove", "cinderwake"].map(String::from);
        let expected = vec![
            ("ashgrove".to_string(), "a".to_string()),
            ("ashgrove".to_string(), "b".to_string()),
            ("cinderwake".to_string(), "c".to_string()),
            ("emberfall".to_string(), "e".to_string()),
        ];
        assert_eq!(
            decode(
                fetch_child_rows(&datastore, template, &small)
                    .await
                    .unwrap()
            ),
            expected
        );
        // Requested ids straddle the ceiling; every id's rows stay together
        // and in the template's order.
        let mut large = Vec::from_fn(SQLITE_MAX_BIND_PARAMETERS - 1, |index| {
            format!("absent-{index}")
        });
        large.extend(small.iter().cloned());
        large.extend((0..100).map(|index| format!("absent-tail-{index}")));
        let mut rows = decode(
            fetch_child_rows(&datastore, template, &large)
                .await
                .unwrap(),
        );
        assert_eq!(rows[0], ("emberfall".to_string(), "e".to_string()));
        rows.sort();
        assert_eq!(rows, expected);
        assert!(decode(fetch_child_rows(&datastore, template, &[]).await.unwrap()).is_empty());
    }

    #[tokio::test]
    async fn tombstone_by_key_norm_marks_the_rows_the_plain_key_match_marked() {
        let keys = [
            "tmdb:movie:10",
            "TMDB:Movie:11",
            "tmdb:movie:11",
            " tmdb:movie:10 ",
            "",
            "  ",
            "tmdb:movie:missing",
        ];
        let at = chrono::DateTime::parse_from_rfc3339("2026-11-10T10:00:00-07:00")
            .unwrap()
            .with_timezone(&Utc);
        for key in keys {
            let (reference_store, reference) = tombstone_fixture().await;
            drop(reference_store);
            // The statement before the norm predicate was added.
            sqlx::query(
                "UPDATE discovery_items
                 SET tombstoned_by_run_id = ?, tombstoned_at = ?, updated_at = ?
                 WHERE base_generation_id = ?
                   AND discovery_title_id IN (
                        SELECT id FROM discovery_titles WHERE target_key = ?)
                   AND tombstoned_at IS NULL",
            )
            .bind("run")
            .bind(at)
            .bind(at)
            .bind("base")
            .bind(key)
            .execute(&reference)
            .await
            .unwrap();

            let (datastore, pool) = tombstone_fixture().await;
            let keys = vec![key.to_string()];
            SqlRuntime::run_in_transaction(&datastore, "tombstone_test", move |tx| {
                let keys = keys.clone();
                Box::pin(async move {
                    tombstone_discovery_items_tx(tx, Some("base"), &keys, "run", at).await
                })
            })
            .await
            .unwrap();
            assert_eq!(
                tombstone_rows(&pool).await,
                tombstone_rows(&reference).await,
                "{key:?}"
            );
        }

        let (_datastore, pool) = tombstone_fixture().await;
        let plan: Vec<(i64, i64, i64, String)> = sqlx::query_as(
            "EXPLAIN QUERY PLAN SELECT id FROM discovery_titles
             WHERE target_key = 'tmdb:movie:10' AND target_key_norm = 'tmdb:movie:10'",
        )
        .fetch_all(&pool)
        .await
        .unwrap();
        assert!(
            plan.iter().all(|row| !row.3.starts_with("SCAN")),
            "{plan:?}"
        );
    }

    fn sqlite_projection_datastore() -> StoreDatastore {
        StoreDatastore::Sqlite {
            pool: sqlx::SqlitePool::connect_lazy("sqlite::memory:")
                .expect("lazy sqlite pool should build"),
            writer_gate: std::sync::Arc::new(tokio::sync::Mutex::new(())),
        }
    }

    fn postgres_projection_datastore() -> StoreDatastore {
        StoreDatastore::Postgres {
            pool: sqlx::PgPool::connect_lazy("postgres://localhost/scryer")
                .expect("lazy postgres pool should build"),
        }
    }

    #[tokio::test]
    async fn title_more_like_this_projection_does_not_read_legacy_discovery_rating() {
        let sqlite = sqlite_projection_datastore();
        let postgres = postgres_projection_datastore();
        let sqlite_projection = title_more_like_this_projection(&sqlite);
        let postgres_projection = title_more_like_this_projection(&postgres);

        assert!(sqlite_projection.contains("CAST(NULL AS REAL) AS rating"));
        assert!(postgres_projection.contains("CAST(NULL AS DOUBLE PRECISION) AS rating"));
        assert!(!sqlite_projection.contains("t.rating AS rating"));
        assert!(!postgres_projection.contains("t.rating AS rating"));
    }

    #[tokio::test]
    async fn discovery_item_upsert_empty_canonical_tags_clear_existing_tags() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_canonical_tags_clear_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-canonical-tags-clear";

        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut item = discovery_prune_item(run_id, now);
        item.canonical_tags = canonical_genre_tags(&["Drama"]);
        store
            .replace_discovery_items(run_id, &[item.clone()])
            .await
            .expect("tagged item should upsert");
        assert_eq!(
            discovery_title_tag_count(&services.pool, "tmdb:movie:604").await,
            1
        );

        item.canonical_tags = Vec::new();
        store
            .replace_discovery_items(run_id, &[item])
            .await
            .expect("empty-tag item should upsert");
        assert_eq!(
            discovery_title_tag_count(&services.pool, "tmdb:movie:604").await,
            0
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_discovery_home_filter_options_deduplicate_by_exact_key() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_home_filter_options_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-discovery-home-filter-options";
        let library_id = "movie-library";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut first = discovery_prune_item(run_id, now);
        first.id = format!("{run_id}:first");
        first.target_key = "tmdb:movie:201".to_string();
        first.poster_url = Some("https://example.com/poster-201.jpg".to_string());
        first.canonical_tags = canonical_genre_tags(&["Drama"]);
        first.canonical_tags.push(CanonicalMediaTag {
            affinity_signals: Vec::new(),
            key: "canonical:theme:found-family".to_string(),
            category: "theme".to_string(),
            name: "Found Family".to_string(),
            confidence: Some(1.0),
            sources: Vec::new(),
            source_tag_keys: Vec::new(),
            is_adult: false,
            is_spoiler: false,
        });
        first.studio_slug = Some("A24".to_string());
        first.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
            subject_key: first.target_key.clone(),
            title_id: Some("library-title-201".to_string()),
            library_id: Some(library_id.to_string()),
        }];

        let mut second = first.clone();
        second.id = format!("{run_id}:second");
        second.target_key = "tmdb:movie:202".to_string();
        second.poster_url = Some("https://example.com/poster-202.jpg".to_string());
        second.canonical_tags[0].name = "drama".to_string();
        second.studio_slug = Some("a24".to_string());
        second.library_provenance[0].subject_key = second.target_key.clone();
        second.library_provenance[0].title_id = Some("library-title-202".to_string());

        let mut case_distinct = first.clone();
        case_distinct.id = format!("{run_id}:case-distinct");
        case_distinct.target_key = "tmdb:movie:203".to_string();
        case_distinct.canonical_tags[0].key = "Canonical:genre:drama".to_string();
        case_distinct.canonical_tags[0].name = "Drama Case Distinct".to_string();
        case_distinct.library_provenance[0].subject_key = case_distinct.target_key.clone();
        case_distinct.library_provenance[0].title_id = Some("library-title-203".to_string());

        // A category written in another case still counts as a theme.
        let mut upper_category = first.clone();
        upper_category.id = format!("{run_id}:upper-category");
        upper_category.target_key = "tmdb:movie:204".to_string();
        upper_category.canonical_tags.truncate(1);
        upper_category.canonical_tags[0].key = "canonical:theme:heist".to_string();
        upper_category.canonical_tags[0].category = "THEME".to_string();
        upper_category.canonical_tags[0].name = "Heist".to_string();
        upper_category.library_provenance[0].subject_key = upper_category.target_key.clone();
        upper_category.library_provenance[0].title_id = Some("library-title-204".to_string());

        store
            .replace_discovery_items(run_id, &[first, second, case_distinct, upper_category])
            .await
            .expect("items should upsert");

        let options = fetch_discovery_home_filter_options(
            &store.datastore,
            None,
            Some(run_id),
            &[library_id.to_string()],
            &["movie".to_string()],
            true,
            false,
        )
        .await
        .expect("filter options should load");

        assert_eq!(options.genres.len(), 2);
        assert_eq!(options.themes.len(), 2);
        assert!(
            options
                .themes
                .iter()
                .any(|theme| theme.key == "canonical:theme:heist" && theme.name == "Heist")
        );
        assert_eq!(options.studio_slugs.len(), 1);
        assert_eq!(options.genres[0].key, "canonical:genre:drama");
        assert_eq!(options.genres[0].name, "Drama");
        assert_eq!(options.genres[1].key, "Canonical:genre:drama");
        assert_eq!(options.genres[1].name, "Drama Case Distinct");
        assert_eq!(options.themes[0].key, "canonical:theme:found-family");
        assert_eq!(options.themes[0].name, "Found Family");
        assert_eq!(options.studio_slugs[0].to_ascii_lowercase(), "a24");

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_personalized_home_minimum_rating_uses_effective_rating() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_personalized_home_filters_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-personalized-home-filters";
        let library_id = "movie-library";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let tags = vec![
            CanonicalMediaTag {
                affinity_signals: Vec::new(),
                key: "canonical:genre:drama".to_string(),
                category: "genre".to_string(),
                name: "Drama".to_string(),
                confidence: Some(1.0),
                sources: Vec::new(),
                source_tag_keys: Vec::new(),
                is_adult: false,
                is_spoiler: false,
            },
            CanonicalMediaTag {
                affinity_signals: Vec::new(),
                key: "canonical:theme:noir".to_string(),
                category: "theme".to_string(),
                name: "Noir".to_string(),
                confidence: Some(1.0),
                sources: Vec::new(),
                source_tag_keys: Vec::new(),
                is_adult: false,
                is_spoiler: false,
            },
        ];
        let provenance = DiscoveryItemLibraryProvenanceRecord {
            subject_key: "tmdb:movie:100".to_string(),
            title_id: Some("library-title-100".to_string()),
            library_id: Some(library_id.to_string()),
        };
        let mut rated = discovery_prune_item(run_id, now);
        rated.id = format!("{run_id}:rated");
        rated.target_key = "tmdb:movie:100".to_string();
        rated.display_title = "Rated match".to_string();
        rated.sort_title = Some(rated.display_title.clone());
        rated.poster_url = Some("https://example.invalid/rated-match.jpg".to_string());
        rated.year = Some(2022);
        rated.rating = Some(9.5);
        rated.rank_score = Some(10.0);
        rated.canonical_tags = tags.clone();
        rated.relation_types = vec!["sequel".to_string()];
        rated.studio_slug = Some("a24".to_string());
        rated.library_provenance = vec![provenance.clone()];

        let mut external_high = rated.clone();
        external_high.id = format!("{run_id}:external-high");
        external_high.target_key = "tmdb:movie:101".to_string();
        external_high.display_title = "External high match".to_string();
        external_high.sort_title = Some(external_high.display_title.clone());
        external_high.year = None;
        external_high.rating = None;
        external_high.external_ratings = vec![TitleExternalRating {
            source: "trakt".to_string(),
            value: Some(9.0),
            score: None,
            normalized: 9.0,
            votes: Some(100),
            url: "https://trakt.tv/movies/external-high".to_string(),
        }];
        external_high.rank_score = Some(100.0);
        external_high.library_provenance[0].subject_key = "tmdb:movie:101".to_string();

        let mut external_low = external_high.clone();
        external_low.id = format!("{run_id}:external-low");
        external_low.target_key = "tmdb:movie:102".to_string();
        external_low.display_title = "External low match".to_string();
        external_low.sort_title = Some(external_low.display_title.clone());
        external_low.external_ratings[0].value = Some(7.5);
        external_low.external_ratings[0].normalized = 6.944_444_444_444_445;
        external_low.external_ratings[0].votes = Some(2);
        external_low.rank_score = Some(1_000.0);
        external_low.library_provenance[0].subject_key = "tmdb:movie:102".to_string();

        let mut unrated = rated.clone();
        unrated.id = format!("{run_id}:unrated");
        unrated.target_key = "tmdb:movie:103".to_string();
        unrated.display_title = "Unrated match".to_string();
        unrated.sort_title = Some(unrated.display_title.clone());
        unrated.year = None;
        unrated.rating = None;
        unrated.rank_score = Some(10_000.0);
        unrated.library_provenance[0].subject_key = "tmdb:movie:103".to_string();

        let mut excluded = rated.clone();
        excluded.id = format!("{run_id}:excluded");
        excluded.target_key = "tmdb:movie:104".to_string();
        excluded.display_title = "Wrong genre".to_string();
        excluded.sort_title = Some(excluded.display_title.clone());
        excluded.rank_score = Some(1_000.0);
        excluded.canonical_tags[0].key = "canonical:genre:comedy".to_string();
        excluded.canonical_tags[0].name = "Comedy".to_string();
        excluded.library_provenance[0].subject_key = "tmdb:movie:104".to_string();

        store
            .replace_discovery_items(
                run_id,
                &[rated, external_high, external_low, unrated, excluded],
            )
            .await
            .expect("items should upsert");

        let filters = DiscoveryHomeFilters {
            content_types: vec!["movie".to_string(), "series".to_string()],
            genre_tag_keys: vec![
                "canonical:genre:drama".to_string(),
                "canonical:genre:science-fiction".to_string(),
            ],
            theme_tag_keys: vec!["canonical:theme:noir".to_string()],
            studio_slugs: vec!["a24".to_string()],
            minimum_year: Some(2020),
            maximum_year: Some(2024),
            minimum_rating: Some(8.5),
            anime_films_as_movies: false,
            leave_out_adult: false,
            conditions: Default::default(),
        };
        let candidates = fetch_personalized_home_candidates(
            &store.datastore,
            run_id,
            &[library_id.to_string()],
            &["movie".to_string()],
            true,
            false,
            &[],
            &filters,
            None,
            25,
        )
        .await
        .expect("filtered candidates should load");

        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.item.target_key.as_str())
                .collect::<Vec<_>>(),
            vec!["tmdb:movie:101", "tmdb:movie:100"],
            "minimum rating must use the normalized external score before the blended rating"
        );

        let mut no_rating_filter = filters.clone();
        no_rating_filter.minimum_rating = None;
        let candidates_without_minimum = fetch_personalized_home_candidates(
            &store.datastore,
            run_id,
            &[library_id.to_string()],
            &["movie".to_string()],
            true,
            false,
            &[],
            &no_rating_filter,
            None,
            25,
        )
        .await
        .expect("unfiltered candidates should load");
        let candidate_keys_without_minimum = candidates_without_minimum
            .iter()
            .map(|candidate| candidate.item.target_key.as_str())
            .collect::<Vec<_>>();
        assert!(candidate_keys_without_minimum.contains(&"tmdb:movie:102"));
        assert!(candidate_keys_without_minimum.contains(&"tmdb:movie:103"));

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn anime_films_are_read_as_movies_only_when_asked() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_anime_films_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-anime-films";
        let library_id = "movie-library";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");
        let item = |target_key: &str, target_kind: &str, content_type: &str| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:{target_key}");
            item.target_key = target_key.to_string();
            item.target_kind = target_kind.to_string();
            item.content_type = Some(content_type.to_string());
            item.poster_url = Some("https://example.invalid/poster.jpg".to_string());
            item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                subject_key: "tmdb:movie:1".to_string(),
                title_id: Some("library-title-1".to_string()),
                library_id: Some(library_id.to_string()),
            }];
            item
        };
        store
            .replace_discovery_items(
                run_id,
                &[
                    item("tmdb:movie:200", "movie", "movie"),
                    item("tmdb:movie:201", "movie", "anime"),
                    item("tvdb:series:202", "series", "anime"),
                ],
            )
            .await
            .expect("items should upsert");

        for (anime_films_as_movies, kinds, chips, expected) in [
            (false, vec!["movie"], vec![], vec!["tmdb:movie:200"]),
            (
                true,
                vec!["movie"],
                vec![],
                vec!["tmdb:movie:200", "tmdb:movie:201"],
            ),
            (
                true,
                vec!["movie", "series"],
                vec!["movie"],
                vec!["tmdb:movie:200", "tmdb:movie:201"],
            ),
            (true, vec!["series"], vec![], vec![]),
        ] {
            let kinds = kinds.into_iter().map(str::to_string).collect::<Vec<_>>();
            let filters = DiscoveryHomeFilters {
                content_types: chips.into_iter().map(str::to_string).collect(),
                anime_films_as_movies,
                ..DiscoveryHomeFilters::default()
            };
            let home = store
                .list_personalized_discovery_home_items(
                    run_id,
                    &[library_id.to_string()],
                    &kinds,
                    true,
                    false,
                    &[],
                    &filters,
                    25,
                )
                .await
                .expect("home candidates should load");
            let page = store
                .query_discovery_items(&DiscoveryItemsStorageQuery {
                    context_run_id: Some(run_id.to_string()),
                    readable_library_ids: vec![library_id.to_string()],
                    allowed_media_kinds: kinds,
                    home_filters: filters,
                    filters: scryer_application::DiscoveryItemsQuery {
                        include_unresolved: true,
                        ..Default::default()
                    },
                    limit: 25,
                    ..DiscoveryItemsStorageQuery::default()
                })
                .await
                .expect("items should load");
            let sorted = |mut keys: Vec<String>| {
                keys.sort();
                keys
            };
            assert_eq!(
                sorted(
                    home.into_iter()
                        .map(|candidate| candidate.item.target_key)
                        .collect()
                ),
                expected
            );
            assert_eq!(
                sorted(page.items.into_iter().map(|item| item.target_key).collect()),
                expected
            );
        }

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn adult_titles_leave_every_suggestion_read_only_when_asked() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_adult_titles_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-adult-titles";
        let libraries = ["movie-library".to_string()];
        let kinds = ["movie".to_string()];
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");
        // Before the items: replacing sections clears the run's section members,
        // which the items' own section ids then fill.
        store
            .replace_discovery_sections(
                run_id,
                &[DiscoverySectionRecord {
                    id: format!("{run_id}:section:popular"),
                    run_id: run_id.to_string(),
                    section_id: "popular".to_string(),
                    section_type: "POPULAR".to_string(),
                    surface: "public".to_string(),
                    title: "Popular".to_string(),
                    sort_index: 0,
                    created_at: now,
                    updated_at: now,
                }],
            )
            .await
            .expect("section should upsert");
        let item = |target_key: &str, language: &str, is_adult: bool| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:{target_key}");
            item.target_key = target_key.to_string();
            item.is_adult = is_adult;
            item.section_id = Some("popular".to_string());
            item.original_language = Some(language.to_string());
            item.poster_url = Some("https://example.invalid/poster.jpg".to_string());
            item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                subject_key: "tmdb:movie:1".to_string(),
                title_id: Some("library-title-1".to_string()),
                library_id: Some(libraries[0].clone()),
            }];
            item
        };
        store
            .replace_discovery_items(
                run_id,
                &[
                    item("tmdb:movie:300", "en", false),
                    item("tmdb:movie:301", "fr", true),
                ],
            )
            .await
            .expect("items should upsert");

        for (leave_out_adult, expected, languages) in [
            (
                false,
                vec!["tmdb:movie:300", "tmdb:movie:301"],
                vec!["en", "fr"],
            ),
            (true, vec!["tmdb:movie:300"], vec!["en"]),
        ] {
            let filters = DiscoveryHomeFilters {
                leave_out_adult,
                ..DiscoveryHomeFilters::default()
            };
            let home = store
                .list_personalized_discovery_home_items(
                    run_id,
                    &libraries,
                    &kinds,
                    true,
                    false,
                    &[],
                    &filters,
                    25,
                )
                .await
                .expect("home candidates should load");
            let page = store
                .query_discovery_items(&DiscoveryItemsStorageQuery {
                    context_run_id: Some(run_id.to_string()),
                    readable_library_ids: libraries.to_vec(),
                    allowed_media_kinds: kinds.to_vec(),
                    home_filters: filters,
                    filters: scryer_application::DiscoveryItemsQuery {
                        include_unresolved: true,
                        ..Default::default()
                    },
                    limit: 25,
                    ..DiscoveryItemsStorageQuery::default()
                })
                .await
                .expect("items should load");
            let catalog = store
                .list_catalog_personalized_discovery_items(
                    run_id,
                    &libraries,
                    &[],
                    "movie",
                    true,
                    leave_out_adult,
                    25,
                )
                .await
                .expect("catalog items should load");
            let public_catalog = store
                .list_catalog_public_discovery_items(
                    run_id,
                    &[],
                    &[],
                    "movie",
                    true,
                    leave_out_adult,
                    25,
                )
                .await
                .expect("public catalog items should load");
            let mut values = store
                .list_discovery_value_options(
                    None,
                    Some(run_id),
                    &libraries,
                    &kinds,
                    true,
                    leave_out_adult,
                    scryer_application::DiscoveryValueField::OriginalLanguage,
                    25,
                )
                .await
                .expect("value options should load");
            values.sort();

            assert_eq!(page.total_count, expected.len() as i64);
            for (read, mut keys) in [
                (
                    "home candidates",
                    home.into_iter()
                        .map(|candidate| candidate.item.target_key)
                        .collect::<Vec<_>>(),
                ),
                (
                    "item page",
                    page.items.into_iter().map(|item| item.target_key).collect(),
                ),
                (
                    "personalized catalog",
                    catalog
                        .items
                        .into_iter()
                        .map(|item| item.target_key)
                        .collect(),
                ),
                (
                    "public catalog",
                    public_catalog
                        .items
                        .into_iter()
                        .map(|item| item.target_key)
                        .collect(),
                ),
            ] {
                keys.sort();
                assert_eq!(
                    keys, expected,
                    "{read}, leave_out_adult = {leave_out_adult}"
                );
            }
            assert_eq!(values, languages);
        }

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn discovery_item_upsert_empty_canonical_ratings_clear_existing_ratings() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_canonical_ratings_clear_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-canonical-ratings-clear";

        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut item = discovery_prune_item(run_id, now);
        item.rating = Some(7.5);
        item.rating_sources = vec!["tmdb".to_string()];
        item.external_ratings = vec![TitleExternalRating {
            source: "imdb".to_string(),
            value: Some(8.2),
            score: Some(82.0),
            normalized: 0.82,
            votes: Some(1234),
            url: "https://www.imdb.com/title/tt0000604/".to_string(),
        }];
        item.is_adult = true;
        item.content_ratings = vec![DiscoveryContentRating {
            country: "US".to_string(),
            certifications: vec![DiscoveryContentCertification {
                value: "R".to_string(),
                source: "tmdb".to_string(),
                release_type: Some(3),
            }],
            age_rating: Some(17),
            age_rating_source: Some("tmdb".to_string()),
        }];
        store
            .replace_discovery_items(run_id, &[item.clone()])
            .await
            .expect("rated item should upsert");
        assert_eq!(
            discovery_title_rating_row_count(&services.pool, "tmdb:movie:604").await,
            3
        );
        assert_eq!(
            stored_content_classification(&services.pool, "tmdb:movie:604").await,
            (
                1,
                vec![("US".to_string(), Some(17))],
                vec![("US".to_string(), "R".to_string(), Some(3))]
            )
        );

        item.rating = None;
        item.rating_sources.clear();
        item.external_ratings.clear();
        item.is_adult = false;
        item.content_ratings.clear();
        store
            .replace_discovery_items(run_id, &[item])
            .await
            .expect("empty-rating item should upsert");
        assert_eq!(
            discovery_title_rating_row_count(&services.pool, "tmdb:movie:604").await,
            0
        );
        assert_eq!(
            stored_content_classification(&services.pool, "tmdb:movie:604").await,
            (0, vec![], vec![])
        );

        let _ = std::fs::remove_file(db);
    }

    /// The rows of either content rating table written since the last call, as
    /// `(operation, title, country)`.
    async fn drain_rating_writes(pool: &sqlx::SqlitePool) -> Vec<(String, String, String)> {
        let writes = sqlx::query_as(
            "SELECT w.operation, t.target_key_norm, w.country
               FROM content_rating_writes w
               JOIN discovery_titles t ON t.id = w.discovery_title_id
              ORDER BY w.rowid",
        )
        .fetch_all(pool)
        .await
        .expect("recorded writes should load");
        sqlx::query("DELETE FROM content_rating_writes")
            .execute(pool)
            .await
            .expect("recorded writes should clear");
        writes
    }

    #[tokio::test]
    async fn a_refresh_writes_content_ratings_only_for_titles_whose_ratings_changed() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_content_rating_writes_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-content-rating-writes";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");
        sqlx::raw_sql(
            "CREATE TABLE content_rating_writes (operation TEXT, discovery_title_id TEXT, country TEXT);
             CREATE TRIGGER rating_insert AFTER INSERT ON discovery_title_content_ratings BEGIN
                 INSERT INTO content_rating_writes VALUES ('insert rating', NEW.discovery_title_id, NEW.country);
             END;
             CREATE TRIGGER rating_update AFTER UPDATE ON discovery_title_content_ratings BEGIN
                 INSERT INTO content_rating_writes VALUES ('update rating', NEW.discovery_title_id, NEW.country);
             END;
             CREATE TRIGGER rating_delete AFTER DELETE ON discovery_title_content_ratings BEGIN
                 INSERT INTO content_rating_writes VALUES ('delete rating', OLD.discovery_title_id, OLD.country);
             END;
             CREATE TRIGGER certification_insert AFTER INSERT ON discovery_title_content_certifications BEGIN
                 INSERT INTO content_rating_writes VALUES ('insert certification', NEW.discovery_title_id, NEW.country);
             END;",
        )
        .execute(&services.pool)
        .await
        .expect("write recorder should install");

        let rating = |country: &str, value: &str, age: i32| DiscoveryContentRating {
            country: country.to_string(),
            certifications: vec![DiscoveryContentCertification {
                value: value.to_string(),
                source: "tmdb".to_string(),
                release_type: Some(3),
            }],
            age_rating: Some(age),
            age_rating_source: None,
        };
        let mut first = discovery_prune_item(run_id, now);
        first.content_ratings = vec![rating("US", "R", 17)];
        let mut second = discovery_prune_item(run_id, now);
        second.id = "item-second".to_string();
        second.target_key = "tmdb:movie:605".to_string();
        second.content_ratings = vec![rating("GB", "15", 15)];
        let mut items = vec![first, second];
        let write = |operation: &str, target_key: &str, country: &str| {
            (
                operation.to_string(),
                target_key.to_string(),
                country.to_string(),
            )
        };

        store
            .replace_discovery_items(run_id, &items)
            .await
            .expect("items should store");
        assert_eq!(drain_rating_writes(&services.pool).await.len(), 4);

        items[0].overview = Some("Another overview".to_string());
        store
            .replace_discovery_items(run_id, &items)
            .await
            .expect("unchanged ratings should refresh");
        assert_eq!(drain_rating_writes(&services.pool).await, vec![]);

        items[1].content_ratings = vec![rating("GB", "18", 18)];
        store
            .replace_discovery_items(run_id, &items)
            .await
            .expect("a changed rating should refresh");
        assert_eq!(
            drain_rating_writes(&services.pool).await,
            vec![
                write("delete rating", "tmdb:movie:605", "GB"),
                write("insert rating", "tmdb:movie:605", "GB"),
                write("insert certification", "tmdb:movie:605", "GB"),
            ]
        );
        assert_eq!(
            stored_content_classification(&services.pool, "tmdb:movie:604").await,
            (
                0,
                vec![("US".to_string(), Some(17))],
                vec![("US".to_string(), "R".to_string(), Some(3))]
            )
        );
        assert_eq!(
            stored_content_classification(&services.pool, "tmdb:movie:605").await,
            (
                0,
                vec![("GB".to_string(), Some(18))],
                vec![("GB".to_string(), "18".to_string(), Some(3))]
            )
        );

        let _ = std::fs::remove_file(db);
    }

    /// `is_adult`, each rating's country and age, and each certification's
    /// country, value and release type, in stored order.
    async fn stored_content_classification(
        pool: &sqlx::SqlitePool,
        target_key: &str,
    ) -> (
        i64,
        Vec<(String, Option<i64>)>,
        Vec<(String, String, Option<i64>)>,
    ) {
        let is_adult =
            sqlx::query_scalar("SELECT is_adult FROM discovery_titles WHERE target_key_norm = ?")
                .bind(target_key)
                .fetch_one(pool)
                .await
                .expect("adult flag should load");
        let ratings = sqlx::query_as(
            "SELECT r.country, r.age_rating
               FROM discovery_title_content_ratings r
               JOIN discovery_titles t ON t.id = r.discovery_title_id
              WHERE t.target_key_norm = ?
              ORDER BY r.sort_index",
        )
        .bind(target_key)
        .fetch_all(pool)
        .await
        .expect("content ratings should load");
        let certifications = sqlx::query_as(
            "SELECT c.country, c.value, c.release_type
               FROM discovery_title_content_certifications c
               JOIN discovery_titles t ON t.id = c.discovery_title_id
              WHERE t.target_key_norm = ?
              ORDER BY c.sort_index, c.position",
        )
        .bind(target_key)
        .fetch_all(pool)
        .await
        .expect("certifications should load");
        (is_adult, ratings, certifications)
    }

    #[tokio::test]
    async fn discovery_item_projects_studio_slug_and_person_ids_into_terms() {
        // studio_slug + person_ids project into discovery_title_terms
        // (term_kind 'studio' / 'person') on write and hydrate back onto the item.
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_studio_person_terms_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-studio-person";

        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut item = discovery_prune_item(run_id, now);
        item.studio_slug = Some("a24".to_string());
        item.person_ids = vec![101, 202];
        store
            .replace_discovery_items(run_id, &[item])
            .await
            .expect("item should upsert");

        let studio_terms: Vec<String> = sqlx::query_scalar(
            "SELECT term_value FROM discovery_title_terms
              WHERE term_kind = 'studio' ORDER BY sort_index ASC",
        )
        .fetch_all(&services.pool)
        .await
        .expect("studio terms should load");
        assert_eq!(studio_terms, vec!["a24".to_string()]);

        let person_terms: Vec<String> = sqlx::query_scalar(
            "SELECT term_value FROM discovery_title_terms
              WHERE term_kind = 'person' ORDER BY sort_index ASC",
        )
        .fetch_all(&services.pool)
        .await
        .expect("person terms should load");
        assert_eq!(person_terms, vec!["101".to_string(), "202".to_string()]);

        let hydrated = store
            .list_discovery_items_for_generation(run_id)
            .await
            .expect("items should hydrate");
        assert_eq!(hydrated.len(), 1);
        assert_eq!(hydrated[0].studio_slug.as_deref(), Some("a24"));
        assert_eq!(hydrated[0].person_ids, vec![101, 202]);

        let _ = std::fs::remove_file(db);
    }

    #[test]
    fn canonical_facet_display_value_accepts_only_genre_and_theme_terms() {
        assert_eq!(
            canonical_facet_display_value("canonical:genre:science_fiction"),
            Some(("genre".to_string(), "Science Fiction".to_string()))
        );
        assert_eq!(
            canonical_facet_display_value("canonical:theme:psychological"),
            Some(("theme".to_string(), "Psychological".to_string()))
        );
        assert_eq!(canonical_facet_display_value("Drama"), None);
        assert_eq!(
            canonical_facet_display_value("mal:theme:psychological"),
            None
        );
        assert_eq!(canonical_facet_display_value("canonical:source:tmdb"), None);
    }

    #[tokio::test]
    async fn sqlite_public_sections_filter_identifier_only_discovery_titles() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_displayable_store_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-displayable";

        store
            .upsert_discovery_sync_run(&discovery_prune_run(run_id, "public_feed", "complete", now))
            .await
            .expect("run should upsert");
        store
            .replace_discovery_sections(
                run_id,
                &[DiscoverySectionRecord {
                    id: "section-row-displayable".to_string(),
                    run_id: run_id.to_string(),
                    section_id: "popular".to_string(),
                    section_type: "POPULAR_RIGHT_NOW".to_string(),
                    surface: "public".to_string(),
                    title: "Popular Right Now".to_string(),
                    sort_index: 0,
                    created_at: now,
                    updated_at: now,
                }],
            )
            .await
            .expect("section should replace");

        let make_item = |id: &str,
                         sort_index: i32,
                         target_key: &str,
                         display_title: &str,
                         sort_title: Option<&str>,
                         original_title: Option<&str>| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = id.to_string();
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
            item.section_id = Some("popular".to_string());
            item.sort_index = sort_index;
            item.target_key = target_key.to_string();
            item.target_kind = "movie".to_string();
            item.resolved = true;
            item.display_title = display_title.to_string();
            item.original_title = original_title.map(str::to_string);
            item.sort_title = sort_title.map(str::to_string);
            item.overview = Some("Card presentation is loaded only after selection.".to_string());
            item.poster_url = Some(format!("https://images.example.test/{id}.jpg"));
            item.content_type = Some("movie".to_string());
            item
        };
        let mut hidden_anime = make_item(
            "item-hidden-anime",
            -1,
            "anilist:anime:1",
            "Hidden Anime",
            Some("Hidden Anime"),
            None,
        );
        hidden_anime.target_kind = "series".to_string();
        hidden_anime.content_type = Some("anime".to_string());
        let mut unknown_content_type = make_item(
            "item-unknown-content-type",
            -2,
            "tmdb:movie:99",
            "Unknown Content Type",
            Some("Unknown Content Type"),
            None,
        );
        unknown_content_type.content_type = Some("documentary".to_string());
        let mut missing_poster = make_item(
            "item-missing-poster",
            -3,
            "tmdb:movie:98",
            "Missing Poster",
            Some("Missing Poster"),
            None,
        );
        missing_poster.poster_url = None;

        store
            .replace_discovery_items(
                run_id,
                &[
                    missing_poster,
                    unknown_content_type,
                    hidden_anime,
                    make_item(
                        "item-human-title",
                        0,
                        "tmdb:movie:1",
                        "Human Movie",
                        Some("Human Movie"),
                        None,
                    ),
                    make_item("item-blank-title", 1, "tvdb:movie:2", " ", None, None),
                    make_item(
                        "item-source-title",
                        2,
                        "tvdb:movie:3",
                        "tvdb:movie:3",
                        None,
                        None,
                    ),
                    make_item("item-numeric-title", 3, "tvdb:movie:4", "12345", None, None),
                    make_item(
                        "item-source-title-with-sort",
                        4,
                        "tvdb:movie:5",
                        "tvdb:movie:5",
                        Some("Recovered Sort Title"),
                        None,
                    ),
                ],
            )
            .await
            .expect("items should replace");

        let sections = store
            .list_public_discovery_section_items(
                run_id,
                &[],
                &["movie".to_string()],
                true,
                &[],
                &DiscoveryHomeFilters::default(),
                1,
            )
            .await
            .expect("public items should list");
        assert_eq!(sections.len(), 1);
        assert_eq!(sections[0].total_count, 2);
        let target_keys = sections[0]
            .items
            .iter()
            .map(|candidate| candidate.item.target_key.as_str())
            .collect::<Vec<_>>();
        assert_eq!(target_keys, vec!["tmdb:movie:1"]);

        // An excluded title gives its place to the next one.
        let sections = store
            .list_public_discovery_section_items(
                run_id,
                &[],
                &["movie".to_string()],
                true,
                &["tmdb:movie:1".to_string()],
                &DiscoveryHomeFilters::default(),
                1,
            )
            .await
            .expect("public items should list");
        assert_eq!(sections[0].total_count, 1);
        assert_eq!(sections[0].items[0].item.target_key, "tvdb:movie:5");

        let catalog_sections = store
            .list_catalog_public_discovery_sections(run_id, &[], &[], "movie", true, false, 10)
            .await
            .expect("catalog public sections should list");
        assert_eq!(catalog_sections.len(), 1);
        let catalog_target_keys = catalog_sections[0]
            .items
            .iter()
            .map(|item| item.target_key.as_str())
            .collect::<Vec<_>>();
        assert_eq!(catalog_target_keys, vec!["tmdb:movie:1", "tvdb:movie:5"]);

        let mut selected = catalog_sections[0].items[..1].to_vec();
        assert!(selected[0].overview.is_none());
        assert!(selected[0].external_ids.is_empty());
        store
            .hydrate_catalog_discovery_items(&mut selected)
            .await
            .unwrap();
        let full = store
            .list_discovery_items_for_generation(run_id)
            .await
            .unwrap();
        let expected = full.iter().find(|item| item.id == selected[0].id).unwrap();
        assert_eq!(
            serde_json::to_value(&selected[0]).unwrap(),
            serde_json::to_value(expected).unwrap()
        );
        assert!(selected[0].overview.is_some());

        let _ = std::fs::remove_file(db);
    }

    /// A 12k-title library expands to tens of thousands of excluded identity
    /// keys. Binding one parameter per key used to exceed SQLite's 32,766
    /// bound-variable ceiling and fail the whole catalog discovery query, so
    /// this asserts a very large list both succeeds and excludes exactly what
    /// the equivalent small list excludes.
    #[tokio::test]
    async fn sqlite_catalog_public_items_accept_oversized_exclusion_lists() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_exclusion_overflow_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-exclusion-overflow";

        store
            .upsert_discovery_sync_run(&discovery_prune_run(run_id, "public_feed", "complete", now))
            .await
            .expect("run should upsert");
        store
            .replace_discovery_sections(
                run_id,
                &[DiscoverySectionRecord {
                    id: "section-row-exclusion".to_string(),
                    run_id: run_id.to_string(),
                    section_id: "popular".to_string(),
                    section_type: "POPULAR_RIGHT_NOW".to_string(),
                    surface: "public".to_string(),
                    title: "Popular Right Now".to_string(),
                    sort_index: 0,
                    created_at: now,
                    updated_at: now,
                }],
            )
            .await
            .expect("section should replace");

        let make_item = |id: &str, sort_index: i32, target_key: &str, display_title: &str| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = id.to_string();
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
            item.section_id = Some("popular".to_string());
            item.sort_index = sort_index;
            item.target_key = target_key.to_string();
            item.target_kind = "movie".to_string();
            item.resolved = true;
            item.display_title = display_title.to_string();
            item.sort_title = Some(display_title.to_string());
            item.poster_url = Some(format!("https://images.example.test/{id}.jpg"));
            item.content_type = Some("movie".to_string());
            item
        };
        store
            .replace_discovery_items(
                run_id,
                &[
                    make_item("item-first", 0, "tmdb:movie:1", "First Movie"),
                    make_item("item-second", 1, "tmdb:movie:2", "Second Movie"),
                    make_item("item-third", 2, "tmdb:movie:3", "Third Movie"),
                ],
            )
            .await
            .expect("items should replace");

        let target_keys = |record: &CatalogDiscoveryCandidatesRecord| {
            record
                .items
                .iter()
                .map(|item| item.target_key.clone())
                .collect::<Vec<_>>()
        };

        let unfiltered = store
            .list_catalog_public_discovery_items(run_id, &[], &[], "movie", true, false, 10)
            .await
            .expect("unfiltered catalog items should list");
        assert_eq!(
            target_keys(&unfiltered),
            vec![
                "tmdb:movie:1".to_string(),
                "tmdb:movie:2".to_string(),
                "tmdb:movie:3".to_string(),
            ]
        );

        let small_exclusion = vec!["tmdb:movie:2".to_string()];
        // Comfortably past SQLite's 32,766 bound-variable limit.
        let mut large_exclusion = small_exclusion.clone();
        large_exclusion.extend((0..40_000).map(|index| format!("tmdb:movie:filler-{index}")));

        let small = store
            .list_catalog_public_discovery_items(
                run_id,
                &[],
                &small_exclusion,
                "movie",
                true,
                false,
                10,
            )
            .await
            .expect("small exclusion list should list");
        assert_eq!(
            target_keys(&small),
            vec!["tmdb:movie:1".to_string(), "tmdb:movie:3".to_string()]
        );

        let large = store
            .list_catalog_public_discovery_items(
                run_id,
                &[],
                &large_exclusion,
                "movie",
                true,
                false,
                10,
            )
            .await
            .expect("oversized exclusion list should list");
        assert_eq!(target_keys(&large), target_keys(&small));
        assert_eq!(large.total_count, small.total_count);

        let large_sections = store
            .list_catalog_public_discovery_sections(
                run_id,
                &[],
                &large_exclusion,
                "movie",
                true,
                false,
                10,
            )
            .await
            .expect("oversized exclusion list should list sections");
        assert_eq!(large_sections.len(), 1);
        assert_eq!(
            large_sections[0]
                .items
                .iter()
                .map(|item| item.target_key.clone())
                .collect::<Vec<_>>(),
            target_keys(&small)
        );

        let large_home = store
            .list_discovery_home_top_rated_items(
                Some(run_id),
                None,
                &[],
                &["movie".to_string()],
                &[],
                &large_exclusion,
                true,
                &DiscoveryHomeFilters::default(),
                10,
            )
            .await
            .expect("oversized exclusion list should list home top rated items");
        assert_eq!(
            large_home
                .iter()
                .map(|candidate| candidate.item.target_key.clone())
                .collect::<HashSet<_>>(),
            HashSet::from(["tmdb:movie:1".to_string(), "tmdb:movie:3".to_string()])
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_discovery_home_top_rated_projects_hero_backdrop() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_top_rated_backdrop_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-top-rated-backdrop";

        store
            .upsert_discovery_sync_run(&discovery_prune_run(run_id, "public_feed", "complete", now))
            .await
            .expect("run should upsert");
        store
            .replace_discovery_sections(
                run_id,
                &[DiscoverySectionRecord {
                    id: "section-row-top-rated-backdrop".to_string(),
                    run_id: run_id.to_string(),
                    section_id: "popular".to_string(),
                    section_type: "POPULAR_RIGHT_NOW".to_string(),
                    surface: "public".to_string(),
                    title: "Popular Right Now".to_string(),
                    sort_index: 0,
                    created_at: now,
                    updated_at: now,
                }],
            )
            .await
            .expect("section should replace");

        let mut item = discovery_prune_item(run_id, now);
        item.id = "item-top-rated-backdrop".to_string();
        item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
        item.section_id = Some("popular".to_string());
        item.target_key = "tmdb:movie:1001".to_string();
        item.resolved = true;
        item.display_title = "Backdrop Movie".to_string();
        item.sort_title = Some("Backdrop Movie".to_string());
        item.poster_url = Some("https://images.example.test/poster.jpg".to_string());
        item.background_url = Some("https://images.example.test/backdrop.jpg".to_string());
        store
            .replace_discovery_items(run_id, &[item])
            .await
            .expect("items should replace");

        let items = store
            .list_discovery_home_top_rated_items(
                Some(run_id),
                None,
                &[],
                &["movie".to_string()],
                &[],
                &[],
                true,
                &DiscoveryHomeFilters::default(),
                10,
            )
            .await
            .expect("top-rated items should list");

        assert_eq!(items.len(), 1);
        assert!(items[0].has_hero_backdrop);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_public_and_top_rated_candidates_carry_what_they_are_screened_by() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_candidate_facts_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-candidate-facts";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(run_id, "public_feed", "complete", now))
            .await
            .expect("run should upsert");
        store
            .replace_discovery_sections(
                run_id,
                &[DiscoverySectionRecord {
                    id: "section-row-candidate-facts".to_string(),
                    run_id: run_id.to_string(),
                    section_id: "popular".to_string(),
                    section_type: "POPULAR_RIGHT_NOW".to_string(),
                    surface: "public".to_string(),
                    title: "Popular Right Now".to_string(),
                    sort_index: 0,
                    created_at: now,
                    updated_at: now,
                }],
            )
            .await
            .expect("section should replace");
        let mut item = discovery_prune_item(run_id, now);
        item.id = "item-candidate-facts".to_string();
        item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
        item.section_id = Some("popular".to_string());
        item.target_key = "tmdb:movie:1002".to_string();
        item.resolved = true;
        item.display_title = "Screened Movie".to_string();
        item.sort_title = Some("Screened Movie".to_string());
        item.poster_url = Some("https://images.example.test/poster.jpg".to_string());
        item.status_tags = vec!["ended".to_string(), "a new status".to_string()];
        item.facet_terms = vec![
            "canonical:genre:drama".to_string(),
            "canonical:genre:soap".to_string(),
        ];
        item.relation_types = vec!["relation".to_string()];
        item.relation_subtypes = vec!["summary".to_string()];
        store
            .replace_discovery_items(run_id, &[item])
            .await
            .expect("items should replace");

        let mut sections = store
            .list_public_discovery_section_items(
                run_id,
                &[],
                &["movie".to_string()],
                true,
                &[],
                &DiscoveryHomeFilters::default(),
                10,
            )
            .await
            .expect("public items should list");
        let top_rated = store
            .list_discovery_home_top_rated_items(
                Some(run_id),
                None,
                &[],
                &["movie".to_string()],
                &[],
                &[],
                true,
                &DiscoveryHomeFilters::default(),
                10,
            )
            .await
            .expect("top-rated items should list");
        for candidates in [sections.remove(0).items, top_rated] {
            assert_eq!(candidates.len(), 1);
            assert_eq!(candidates[0].release_states, [DiscoveryReleaseState::Ended]);
            assert_eq!(
                candidates[0].programme_types,
                [DiscoveryProgrammeType::Soap]
            );
            assert_eq!(
                candidates[0].relation_subtypes,
                [DiscoveryRelationSubtype::Summary]
            );
            assert!(candidates[0].affinity_terms.is_empty());
        }

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn postgres_discovery_home_top_rated_accepts_typed_null_rating() -> AppResult<()> {
        let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        else {
            eprintln!(
                "skipping PostgreSQL discovery top-rated typed null test; SCRYER_TEST_POSTGRES_URL is not set"
            );
            return Ok(());
        };

        let admin_pool = sqlx::PgPool::connect(&raw_url).await.map_err(|error| {
            AppError::Repository(format!("failed to connect to postgres: {error}"))
        })?;
        let schema = format!(
            "scryer_test_{}_{}",
            std::process::id(),
            Id::new().0.replace('-', "_")
        );

        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to create test schema: {error}"))
            })?;

        let result = async {
            let mut url = url::Url::parse(&raw_url).map_err(|error| {
                AppError::Validation(format!("invalid postgres test URL: {error}"))
            })?;
            url.query_pairs_mut()
                .append_pair("options", &format!("-csearch_path={schema}"));
            let services =
                PostgresServices::new_with_mode(url.to_string(), MigrationMode::Apply).await?;
            let store = DiscoveryStore::new(services.datastore());
            let now = Utc::now();
            let run_id = "run-top-rated-typed-null";

            store
                .upsert_discovery_sync_run(&discovery_prune_run(
                    run_id,
                    "public_feed",
                    "complete",
                    now,
                ))
                .await?;
            store
                .replace_discovery_sections(
                    run_id,
                    &[DiscoverySectionRecord {
                        id: "section-row-top-rated".to_string(),
                        run_id: run_id.to_string(),
                        section_id: "popular".to_string(),
                        section_type: "POPULAR_RIGHT_NOW".to_string(),
                        surface: "public".to_string(),
                        title: "Popular Right Now".to_string(),
                        sort_index: 0,
                        created_at: now,
                        updated_at: now,
                    }],
                )
                .await?;

            let mut item = discovery_prune_item(run_id, now);
            item.id = "item-top-rated-typed-null".to_string();
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
            item.section_id = Some("popular".to_string());
            item.target_key = "tmdb:movie:1000".to_string();
            item.resolved = true;
            item.display_title = "Typed Null Movie".to_string();
            item.sort_title = Some("Typed Null Movie".to_string());
            item.poster_url = Some("https://example.test/typed-null.jpg".to_string());
            item.rating = None;
            item.external_ratings.clear();
            store.replace_discovery_items(run_id, &[item]).await?;

            let items = store
                .list_discovery_home_top_rated_items(
                    Some(run_id),
                    None,
                    &[],
                    &["movie".to_string()],
                    &[],
                    &[],
                    true,
                    &DiscoveryHomeFilters::default(),
                    10,
                )
                .await?;
            assert_eq!(items.len(), 1);
            assert_eq!(items[0].item.target_key, "tmdb:movie:1000");
            exercise_discovery_presentation_and_evidence(&store).await?;
            services.pool().close().await;
            Ok(())
        }
        .await;

        let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
            .execute(&admin_pool)
            .await;
        admin_pool.close().await;
        cleanup.map_err(|error| {
            AppError::Repository(format!("failed to drop test schema: {error}"))
        })?;
        result
    }

    #[tokio::test]
    async fn sqlite_discovery_conditions_narrow_on_stored_title_data() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_conditions_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        exercise_discovery_conditions(&store)
            .await
            .expect("conditions should narrow");
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn postgres_discovery_conditions_narrow_on_stored_title_data() -> AppResult<()> {
        let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        else {
            eprintln!(
                "skipping PostgreSQL discovery conditions test; SCRYER_TEST_POSTGRES_URL is not set"
            );
            return Ok(());
        };
        let admin_pool = sqlx::PgPool::connect(&raw_url).await.map_err(|error| {
            AppError::Repository(format!("failed to connect to postgres: {error}"))
        })?;
        let schema = format!(
            "scryer_test_{}_{}",
            std::process::id(),
            Id::new().0.replace('-', "_")
        );
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to create test schema: {error}"))
            })?;
        let result = async {
            let mut url = url::Url::parse(&raw_url).map_err(|error| {
                AppError::Validation(format!("invalid postgres test URL: {error}"))
            })?;
            url.query_pairs_mut()
                .append_pair("options", &format!("-csearch_path={schema}"));
            let services =
                PostgresServices::new_with_mode(url.to_string(), MigrationMode::Apply).await?;
            let store = DiscoveryStore::new(services.datastore());
            exercise_discovery_conditions(&store).await?;
            services.pool().close().await;
            Ok(())
        }
        .await;
        let cleanup = sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
            .execute(&admin_pool)
            .await;
        admin_pool.close().await;
        cleanup.map_err(|error| {
            AppError::Repository(format!("failed to drop test schema: {error}"))
        })?;
        result
    }

    /// Three movies in one context run: Alpha has every value, Bravo none,
    /// Charlie different ones. Each condition is checked with its negation,
    /// and Bravo shows how a missing value is read.
    async fn exercise_discovery_conditions(store: &DiscoveryStore) -> AppResult<()> {
        use scryer_application::{
            DiscoveryConditions, DiscoveryNumberCondition, DiscoveryNumberField,
            DiscoveryTextCondition, DiscoveryTextField, DiscoveryValueCondition,
            DiscoveryValueField, TitleCatalogNumberComparison, TitleCatalogRatingCondition,
            TitleCatalogTextOperator,
        };

        let now = Utc::now();
        let run_id = "run-discovery-conditions";
        let library_id = "movie-library";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await?;
        let tag = |key: &str, category: &str, name: &str| CanonicalMediaTag {
            affinity_signals: Vec::new(),
            key: key.to_string(),
            category: category.to_string(),
            name: name.to_string(),
            confidence: Some(1.0),
            sources: Vec::new(),
            source_tag_keys: Vec::new(),
            is_adult: false,
            is_spoiler: false,
        };
        let rating = |source: &str, normalized: f64| TitleExternalRating {
            source: source.to_string(),
            value: Some(normalized),
            score: None,
            normalized,
            votes: Some(500),
            url: String::new(),
        };
        let us_rating = |certification: &str| DiscoveryContentRating {
            country: "US".to_string(),
            certifications: vec![DiscoveryContentCertification {
                value: certification.to_string(),
                source: "tmdb".to_string(),
                release_type: None,
            }],
            age_rating: None,
            age_rating_source: None,
        };
        let item = |key: &str, title: &str| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:{key}");
            item.target_key = key.to_string();
            item.display_title = title.to_string();
            item.sort_title = Some(title.to_string());
            item.poster_url = Some(format!("https://example.invalid/{title}.jpg"));
            item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                subject_key: key.to_string(),
                title_id: Some(format!("library-title-{title}")),
                library_id: Some(library_id.to_string()),
            }];
            item
        };

        let mut alpha = item("tmdb:movie:901", "Alpha");
        alpha.original_title = Some("Alfa Original".to_string());
        alpha.original_language = Some("ja".to_string());
        alpha.origin_country = Some("JP".to_string());
        alpha.content_ratings = vec![DiscoveryContentRating {
            age_rating: Some(13),
            ..us_rating("PG-13")
        }];
        alpha.external_ratings = vec![rating("imdb", 8.0)];
        alpha.canonical_tags = vec![
            tag("canonical:genre:drama", "genre", "Drama"),
            tag("canonical:theme:noir", "theme", "Noir"),
        ];
        let mut bravo = item("tmdb:movie:902", "Bravo");
        bravo.canonical_tags = vec![tag("canonical:genre:drama", "genre", "Drama")];
        let mut charlie = item("tmdb:movie:903", "Charlie");
        charlie.original_title = Some("Charlie".to_string());
        charlie.original_language = Some("en".to_string());
        charlie.origin_country = Some("US".to_string());
        charlie.content_ratings = vec![
            DiscoveryContentRating {
                country: "GB".to_string(),
                age_rating: Some(15),
                ..us_rating("PG-13")
            },
            us_rating("R"),
        ];
        charlie.external_ratings = vec![rating("imdb", 6.0)];
        charlie.canonical_tags = vec![tag("canonical:genre:comedy", "genre", "Comedy")];
        store
            .replace_discovery_items(run_id, &[alpha, bravo, charlie])
            .await?;

        let matching = |conditions: DiscoveryConditions| async move {
            let filters = DiscoveryHomeFilters {
                conditions,
                ..DiscoveryHomeFilters::default()
            };
            let mut titles = fetch_personalized_home_candidates(
                &store.datastore,
                run_id,
                &[library_id.to_string()],
                &["movie".to_string()],
                true,
                false,
                &[],
                &filters,
                None,
                25,
            )
            .await?
            .into_iter()
            .map(|candidate| candidate.item.display_title)
            .collect::<Vec<_>>();
            titles.sort();
            AppResult::Ok(titles)
        };
        let value = |field, include: &[&str], exclude: &[&str]| DiscoveryConditions {
            values: vec![DiscoveryValueCondition {
                field,
                include: include.iter().map(|value| value.to_string()).collect(),
                exclude: exclude.iter().map(|value| value.to_string()).collect(),
            }],
            ..DiscoveryConditions::default()
        };
        let text = |field, operator, value: &str, negate| DiscoveryConditions {
            texts: vec![DiscoveryTextCondition {
                field,
                operator,
                value: value.to_string(),
                negate,
            }],
            ..DiscoveryConditions::default()
        };
        let at_least = |source: &str, bound: f64| TitleCatalogRatingCondition {
            source: source.to_string(),
            source_aliases: vec![source.to_string()],
            scale: 10.0,
            comparison: TitleCatalogNumberComparison::AtLeast(bound),
            minimum_votes: None,
        };

        assert_eq!(
            matching(DiscoveryConditions::default()).await?,
            ["Alpha", "Bravo", "Charlie"]
        );
        assert_eq!(
            matching(DiscoveryConditions {
                exclude_genre_tag_keys: vec!["canonical:genre:comedy".to_string()],
                ..DiscoveryConditions::default()
            })
            .await?,
            ["Alpha", "Bravo"]
        );
        assert_eq!(
            matching(DiscoveryConditions {
                exclude_theme_tag_keys: vec!["canonical:theme:noir".to_string()],
                ..DiscoveryConditions::default()
            })
            .await?,
            ["Bravo", "Charlie"]
        );

        let ratings =
            |conditions: Vec<TitleCatalogRatingCondition>, any, unrated| DiscoveryConditions {
                ratings: conditions,
                ratings_match_any: any,
                ratings_keep_unrated: unrated,
                ..DiscoveryConditions::default()
            };
        assert_eq!(
            matching(ratings(vec![at_least("imdb", 7.0)], false, false)).await?,
            ["Alpha"]
        );
        assert_eq!(
            matching(ratings(vec![at_least("imdb", 7.0)], false, true)).await?,
            ["Alpha", "Bravo"],
            "all-of keeps a title the source has not rated"
        );
        assert_eq!(
            matching(ratings(
                vec![at_least("imdb", 7.0), at_least("tmdb", 9.0)],
                true,
                true
            ))
            .await?,
            ["Alpha", "Bravo"],
            "any-of keeps an unrated title only when no listed source rates it"
        );

        let language = DiscoveryValueField::OriginalLanguage;
        assert_eq!(matching(value(language, &["JA"], &[])).await?, ["Alpha"]);
        assert_eq!(
            matching(value(language, &[], &["ja"])).await?,
            ["Bravo", "Charlie"],
            "excluding a language keeps a title without one"
        );
        let country = DiscoveryValueField::Country;
        assert_eq!(matching(value(country, &["us"], &[])).await?, ["Charlie"]);
        assert_eq!(
            matching(value(country, &[], &["US"])).await?,
            ["Alpha", "Bravo"]
        );
        let age = DiscoveryValueField::AgeRating;
        assert_eq!(
            matching(value(age, &["pg-13"], &[])).await?,
            ["Alpha"],
            "only the US certification counts"
        );
        assert_eq!(
            matching(value(age, &[], &["PG-13"])).await?,
            ["Bravo", "Charlie"]
        );

        let number = |field, comparison| DiscoveryConditions {
            numbers: vec![DiscoveryNumberCondition { field, comparison }],
            ..DiscoveryConditions::default()
        };
        assert_eq!(
            matching(number(
                DiscoveryNumberField::MinimumAge,
                TitleCatalogNumberComparison::AtLeast(14.0)
            ))
            .await?,
            ["Charlie"],
            "a US row without an age falls back to the first row with one"
        );
        assert_eq!(
            matching(number(
                DiscoveryNumberField::MinimumAge,
                TitleCatalogNumberComparison::AtMost(13.0)
            ))
            .await?,
            ["Alpha"],
            "a title without an age fails the condition"
        );
        assert_eq!(
            matching(number(
                DiscoveryNumberField::CertificationLevel,
                TitleCatalogNumberComparison::AtMost(2.0)
            ))
            .await?,
            ["Alpha"],
            "only the US certification has a level"
        );
        assert_eq!(
            matching(number(
                DiscoveryNumberField::CertificationLevel,
                TitleCatalogNumberComparison::Between(3.0, 4.0)
            ))
            .await?,
            ["Charlie"]
        );

        let title = DiscoveryTextField::Title;
        let original = DiscoveryTextField::OriginalTitle;
        assert_eq!(
            matching(text(
                title,
                TitleCatalogTextOperator::Contains,
                "RAV",
                false
            ))
            .await?,
            ["Bravo"]
        );
        assert_eq!(
            matching(text(title, TitleCatalogTextOperator::Contains, "rav", true)).await?,
            ["Alpha", "Charlie"]
        );
        assert_eq!(
            matching(text(
                original,
                TitleCatalogTextOperator::StartsWith,
                "alfa",
                false
            ))
            .await?,
            ["Alpha"]
        );
        assert_eq!(
            matching(text(
                original,
                TitleCatalogTextOperator::StartsWith,
                "alfa",
                true
            ))
            .await?,
            ["Bravo", "Charlie"],
            "a missing original title reads as empty"
        );
        assert_eq!(
            matching(text(
                original,
                TitleCatalogTextOperator::Equals,
                "50%",
                false
            ))
            .await?,
            Vec::<String>::new(),
            "wildcards match literally"
        );

        let options = |field| async move {
            store
                .list_discovery_value_options(
                    None,
                    Some(run_id),
                    &[library_id.to_string()],
                    &["movie".to_string()],
                    true,
                    false,
                    field,
                    2_000,
                )
                .await
        };
        assert_eq!(options(language).await?, ["en", "ja"]);
        assert_eq!(options(country).await?, ["JP", "US"]);
        assert_eq!(options(age).await?, ["PG-13", "R"]);
        assert!(
            store
                .list_discovery_value_options(
                    None,
                    Some(run_id),
                    &["another-library".to_string()],
                    &["movie".to_string()],
                    true,
                    false,
                    language,
                    2_000,
                )
                .await?
                .is_empty(),
            "options follow the caller's readable libraries"
        );
        Ok(())
    }

    async fn exercise_discovery_presentation_and_evidence(store: &DiscoveryStore) -> AppResult<()> {
        let now = Utc::now();
        store
            .upsert_discovery_sync_state(&DiscoverySyncStateRecord {
                updated_at: now,
                ..Default::default()
            })
            .await?;
        store.refresh_discovery_presentation("eng", now).await?;
        let old = discovery_prune_run("presentation-old", "public_feed", "complete", now);
        store.upsert_discovery_sync_run(&old).await?;
        let mut item = discovery_prune_item(&old.id, now);
        item.affinity_signals = vec![scryer_application::DiscoveryAffinitySignalRecord {
            affinity_key: "affinity:theme:friendship".to_string(),
            category: "theme".to_string(),
            tier: "strong".to_string(),
            confidence: 0.95,
            sources: vec!["anilist".to_string()],
            rail_eligible: true,
            ..Default::default()
        }];
        store
            .replace_discovery_items(&old.id, &[item.clone()])
            .await?;
        let rows = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT affinity_signals_json FROM discovery_titles WHERE target_key = {}",
            &[SqlArg::Text(item.target_key.clone())],
        )
        .await?;
        assert_eq!(rows.len(), 1);
        let signals: Vec<scryer_application::DiscoveryAffinitySignalRecord> =
            serde_json::from_str(&rows[0].text("affinity_signals_json")?).map_err(repo_err)?;
        assert_eq!(signals, item.affinity_signals);
        let owned_tag = scryer_domain::CanonicalMediaTag {
            key: "canonical:theme:friendship".into(),
            category: "theme".into(),
            name: "Friendship".into(),
            affinity_signals: signals.clone(),
            ..Default::default()
        };
        SqlRuntime::execute_write(&store.datastore, "owned-evidence-fixture",
            "INSERT INTO titles (id, library_id, name, name_normalized, facet, root_folder_id, created_at)
             VALUES ('owned-evidence', 'movie_default_library', 'Owned Evidence', 'owned evidence', 'movie', 'canonical_root_for_movie_default_library', {})",
            vec![SqlArg::Timestamp(now)]).await?;
        let written_tag = owned_tag.clone();
        SqlRuntime::run_in_transaction(&store.datastore, "owned-evidence-write", move |tx| {
            let tag = written_tag.clone();
            Box::pin(async move {
                crate::media::canonical_tags::replace_title_metadata_tags_tx(
                    tx,
                    "owned-evidence",
                    &[tag],
                )
                .await
            })
        })
        .await?;
        let owned = crate::media::canonical_tags::load_title_metadata_tags(
            store.datastore.read_exec(),
            &["owned-evidence".into()],
        )
        .await?;
        assert_eq!(owned.get("owned-evidence"), Some(&vec![owned_tag]));
        let mut previous = store.get_discovery_sync_state("default").await?.unwrap();
        previous.last_public_feed_generation_id = Some(old.id.clone());
        store
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: previous,
                run: old.clone(),
                sections: vec![],
                items: vec![item],
            })
            .await?;
        let mut scheduled = store.get_discovery_sync_state("default").await?.unwrap();
        let retry = now + chrono::Duration::hours(2);
        scheduled.next_public_feed_eligible_at = Some(retry);
        scheduled.next_context_snapshot_eligible_at = Some(retry);
        store.upsert_discovery_sync_state(&scheduled).await?;
        store
            .refresh_discovery_presentation("eng", now + chrono::Duration::minutes(5))
            .await?;
        let unchanged = store.get_discovery_sync_state("default").await?.unwrap();
        assert_eq!(unchanged.next_public_feed_eligible_at, Some(retry));
        assert_eq!(unchanged.next_context_snapshot_eligible_at, Some(retry));
        async fn selection_revision(store: &DiscoveryStore) -> AppResult<i64> {
            SqlRuntime::fetch_optional(
                store.datastore.read_exec(),
                "SELECT revision FROM discovery_presentation_selection WHERE scope_key = 'default'",
                &[],
            )
            .await?
            .expect("presentation selection row")
            .i64("revision")
        }
        fn assert_superseded(result: AppResult<()>, run_id: &str) {
            match result {
                Err(AppError::DiscoveryPresentationSuperseded { run_id: superseded }) => {
                    assert_eq!(superseded, run_id);
                }
                other => panic!("expected a superseded commit, got {other:?}"),
            }
        }
        // An unchanged selection is read-only: no revision bump and no
        // invalidation of the scheduled retries.
        assert_eq!(selection_revision(store).await?, 1);
        store.refresh_discovery_presentation("fra", now).await?;
        assert_eq!(selection_revision(store).await?, 2);
        let mut pending = store.get_discovery_sync_state("default").await?.unwrap();
        assert_eq!(pending.next_public_feed_eligible_at, Some(now));
        assert_eq!(pending.next_context_snapshot_eligible_at, Some(now));
        pending.next_public_feed_eligible_at = Some(retry);
        pending.next_context_snapshot_eligible_at = Some(retry);
        store.upsert_discovery_sync_state(&pending).await?;
        store
            .refresh_discovery_presentation("FRA ", now + chrono::Duration::minutes(5))
            .await?;
        assert_eq!(selection_revision(store).await?, 2);
        let pending = store.get_discovery_sync_state("default").await?.unwrap();
        assert_eq!(pending.next_public_feed_eligible_at, Some(retry));
        assert_eq!(pending.next_context_snapshot_eligible_at, Some(retry));
        assert!(!store.discovery_run_matches_presentation(&old.id).await?);
        let state = store.get_discovery_sync_state("default").await?.unwrap();
        assert_eq!(
            state.last_public_feed_generation_id.as_deref(),
            Some(old.id.as_str())
        );
        let restarted = DiscoveryStore::new(store.datastore.clone());
        assert!(
            !restarted
                .discovery_run_matches_presentation(&old.id)
                .await?
        );
        let stale = DiscoveryPublicFeedCommit {
            state: state.clone(),
            run: old.clone(),
            sections: vec![],
            items: vec![],
        };
        assert_superseded(store.commit_discovery_public_feed(&stale).await, &old.id);
        let mut current =
            discovery_prune_run("presentation-current", "public_feed", "complete", now);
        current.language = "fra".to_string();
        store.upsert_discovery_sync_run(&current).await?;
        let mut complete_state = state;
        complete_state.last_public_feed_generation_id = Some(current.id.clone());
        store
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: complete_state,
                run: current.clone(),
                sections: vec![],
                items: vec![],
            })
            .await?;
        assert_superseded(store.commit_discovery_public_feed(&stale).await, &old.id);
        assert_eq!(
            store
                .get_discovery_sync_state("default")
                .await?
                .unwrap()
                .last_public_feed_generation_id,
            Some(current.id.clone())
        );
        // Returning to the old language bumps the revision again, so neither
        // the older English run nor the French run built before the switch
        // can publish.
        restarted.refresh_discovery_presentation("eng", now).await?;
        assert_eq!(selection_revision(&restarted).await?, 3);
        assert!(
            !restarted
                .discovery_run_matches_presentation(&old.id)
                .await?
        );
        assert_superseded(
            restarted.commit_discovery_public_feed(&stale).await,
            &old.id,
        );
        // Same language as the new selection, but built under revision 2.
        let mut older_revision = current.clone();
        older_revision.language = "eng".to_string();
        assert_superseded(
            restarted
                .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                    state: restarted
                        .get_discovery_sync_state("default")
                        .await?
                        .unwrap(),
                    run: older_revision,
                    sections: vec![],
                    items: vec![],
                })
                .await,
            &current.id,
        );
        assert_eq!(
            restarted
                .get_discovery_sync_state("default")
                .await?
                .unwrap()
                .last_public_feed_generation_id,
            Some(current.id)
        );
        // A run whose stored language differs from the selection only in case
        // and padding is current for both the resume check and the commit
        // guard.
        let mut padded = discovery_prune_run("presentation-padded", "public_feed", "complete", now);
        padded.language = "ENG ".to_string();
        restarted.upsert_discovery_sync_run(&padded).await?;
        assert!(
            restarted
                .discovery_run_matches_presentation(&padded.id)
                .await?
        );
        let mut padded_state = restarted
            .get_discovery_sync_state("default")
            .await?
            .unwrap();
        padded_state.last_public_feed_generation_id = Some(padded.id.clone());
        restarted
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: padded_state,
                run: padded.clone(),
                sections: vec![],
                items: vec![],
            })
            .await?;
        assert_eq!(
            restarted
                .get_discovery_sync_state("default")
                .await?
                .unwrap()
                .last_public_feed_generation_id,
            Some(padded.id)
        );
        // Replay the actual additive migration over populated pre-evidence
        // tables. This shared fixture executes for both datastore engines.
        SqlRuntime::run_in_transaction(&store.datastore, "evidence-upgrade-fixture", |tx| {
            Box::pin(async move {
                for sql in [
                    "ALTER TABLE discovery_titles DROP COLUMN affinity_signals_json",
                    "ALTER TABLE title_metadata_tags DROP COLUMN affinity_signals_json",
                    "ALTER TABLE discovery_title_metadata_tags DROP COLUMN affinity_signals_json",
                    "ALTER TABLE discovery_sync_runs DROP COLUMN presentation_revision",
                    "DROP TABLE discovery_presentation_selection",
                    "UPDATE titles SET metadata_hydration_next_attempt_at = NULL WHERE id = 'owned-evidence'",
                ] {
                    SqlRuntime::execute(SqlExec::Tx(tx), sql, &[]).await?;
                }
                let sqlite = include_str!("../../../scryer/src/db/migrations/0262_discovery_affinity_evidence.sql");
                let postgres = include_str!("../../../scryer/src/db/postgres/migrations/0262_discovery_affinity_evidence.sql");
                assert_eq!(sqlite, postgres);
                for sql in sqlite.split(';').map(str::trim).filter(|sql| !sql.is_empty()) {
                    SqlRuntime::execute(SqlExec::Tx(tx), sql, &[]).await?;
                }
                let row = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT metadata_hydration_next_attempt_at FROM titles WHERE id = 'owned-evidence'", &[]).await?.unwrap();
                assert!(row.opt_timestamp("metadata_hydration_next_attempt_at")?.is_some());
                Ok(())
            })
        }).await?;
        let legacy = crate::media::canonical_tags::load_title_metadata_tags(
            store.datastore.read_exec(),
            &["owned-evidence".into()],
        )
        .await?;
        assert!(legacy["owned-evidence"][0].affinity_signals.is_empty());
        Ok(())
    }

    #[tokio::test]
    async fn sqlite_discovery_presentation_and_affinity_are_durable() -> AppResult<()> {
        let db = std::env::temp_dir().join(format!("discovery_presentation_{}.db", Id::new().0));
        let services = SqliteServices::new(db.to_string_lossy()).await?;
        exercise_discovery_presentation_and_evidence(&DiscoveryStore::new(services.datastore()))
            .await
    }

    #[tokio::test]
    async fn sqlite_store_round_trips_inflight_snapshot_and_discovery_lease() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_lease_store_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let lease_expires_at = now + chrono::Duration::minutes(30);

        let state = DiscoverySyncStateRecord {
            inflight_context_snapshot_run_id: Some("run-inflight".to_string()),
            lease_owner_id: Some("owner-a".to_string()),
            lease_expires_at: Some(lease_expires_at),
            transient_failure_count: 2,
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        store
            .upsert_discovery_sync_state(&state)
            .await
            .expect("state should upsert");

        let loaded_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("state should load")
            .expect("state should exist");
        assert_eq!(
            loaded_state.inflight_context_snapshot_run_id.as_deref(),
            Some("run-inflight")
        );
        assert_eq!(loaded_state.lease_owner_id.as_deref(), Some("owner-a"));
        assert!(loaded_state.lease_expires_at.is_some());
        assert_eq!(loaded_state.transient_failure_count, 2);

        assert!(
            !store
                .try_acquire_discovery_sync_lease(
                    DISCOVERY_DEFAULT_SCOPE_KEY,
                    "owner-b",
                    now + chrono::Duration::minutes(31),
                    now + chrono::Duration::minutes(1),
                )
                .await
                .expect("live lease should be checked"),
            "a different owner must not steal a live lease"
        );
        assert!(
            store
                .renew_discovery_sync_lease(
                    DISCOVERY_DEFAULT_SCOPE_KEY,
                    "owner-a",
                    now + chrono::Duration::minutes(45),
                    now + chrono::Duration::minutes(2),
                )
                .await
                .expect("lease should renew"),
            "current owner should renew the lease"
        );
        assert!(
            store
                .try_acquire_discovery_sync_lease(
                    DISCOVERY_DEFAULT_SCOPE_KEY,
                    "owner-b",
                    now + chrono::Duration::minutes(90),
                    now + chrono::Duration::minutes(60),
                )
                .await
                .expect("expired lease should be checked"),
            "expired leases can be stolen"
        );
        let stolen_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("state should load after steal")
            .expect("state should exist after steal");
        assert_eq!(stolen_state.lease_owner_id.as_deref(), Some("owner-b"));

        store
            .release_discovery_sync_lease(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                "owner-a",
                now + chrono::Duration::minutes(61),
            )
            .await
            .expect("wrong owner release should be harmless");
        let still_leased_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("state should load after wrong release")
            .expect("state should exist after wrong release");
        assert_eq!(
            still_leased_state.lease_owner_id.as_deref(),
            Some("owner-b")
        );

        store
            .release_discovery_sync_lease(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                "owner-b",
                now + chrono::Duration::minutes(62),
            )
            .await
            .expect("lease should release");
        let released_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("state should load after release")
            .expect("state should exist after release");
        assert!(released_state.lease_owner_id.is_none());
        assert!(released_state.lease_expires_at.is_none());
        assert_eq!(
            released_state.inflight_context_snapshot_run_id.as_deref(),
            Some("run-inflight")
        );
    }

    #[tokio::test]
    async fn sqlite_store_round_trips_state_run_and_pending_change() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_store_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();

        let state = DiscoverySyncStateRecord {
            dirty_since: Some(now),
            next_incremental_reload_eligible_at: Some(now),
            incremental_reload_jitter_seconds: 731,
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        store
            .upsert_discovery_sync_state(&state)
            .await
            .expect("state should upsert");

        let loaded_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("state should load")
            .expect("state should exist");
        assert_eq!(loaded_state.scope_key, DISCOVERY_DEFAULT_SCOPE_KEY);
        assert_eq!(loaded_state.incremental_reload_jitter_seconds, 731);
        assert!(loaded_state.next_incremental_reload_eligible_at.is_some());

        let run = DiscoverySyncRunRecord {
            id: "run-1".to_string(),
            kind: "context_incremental".to_string(),
            status: "complete".to_string(),
            trigger_source: "scheduled_incremental".to_string(),
            region: "US".to_string(),
            language: "eng".to_string(),
            subject_count: 1,
            subject_fingerprint: Some("fingerprint-current".to_string()),
            previous_subject_fingerprint: Some("fingerprint-previous".to_string()),
            base_generation_id: None,
            changed_subject_count: 1,
            affected_target_count: 1,
            smg_request_id: None,
            smg_status: Some("COMPLETE".to_string()),
            discovery_index_watermark: Some("watermark".to_string()),
            page_count: None,
            item_count: Some(0),
            facet_count: Some(0),
            acknowledged_at: None,
            error_text: None,
            started_at: Some(now),
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        };
        store
            .upsert_discovery_sync_run(&run)
            .await
            .expect("run should upsert");

        let loaded_run = store
            .get_discovery_sync_run("run-1")
            .await
            .expect("run should load")
            .expect("run should exist");
        assert_eq!(loaded_run.kind, "context_incremental");
        assert_eq!(loaded_run.smg_status.as_deref(), Some("COMPLETE"));
        assert!(loaded_run.acknowledged_at.is_none());
        let recent_runs = store
            .list_recent_discovery_sync_runs(5)
            .await
            .expect("recent runs should list");
        assert_eq!(recent_runs.len(), 1);
        assert_eq!(recent_runs[0].id, "run-1");

        store
            .replace_discovery_submitted_subjects(
                "run-1",
                &[
                    DiscoverySubmittedSubjectRecord {
                        run_id: "run-1".to_string(),
                        subject_key: "tvdb:series:1".to_string(),
                        title_id: None,
                        library_id: Some("series-library-a".to_string()),
                        library_facet: Some("series".to_string()),
                        title_kind: Some("series".to_string()),
                        display_title: Some("Example Series A".to_string()),
                        external_ids_json: json!([{"source": "tvdb", "value": "1"}]).to_string(),
                        raw_subject_json: json!({"key": "tvdb:series:1"}).to_string(),
                    },
                    DiscoverySubmittedSubjectRecord {
                        run_id: "run-1".to_string(),
                        subject_key: "tvdb:series:1".to_string(),
                        title_id: None,
                        library_id: Some("series-library-b".to_string()),
                        library_facet: Some("series".to_string()),
                        title_kind: Some("series".to_string()),
                        display_title: Some("Example Series B".to_string()),
                        external_ids_json: json!([{"source": "tvdb", "value": "1"}]).to_string(),
                        raw_subject_json: json!({"key": "tvdb:series:1"}).to_string(),
                    },
                ],
            )
            .await
            .expect("submitted subjects should replace");
        let read_subjects = store
            .list_discovery_submitted_subjects("run-1")
            .await
            .expect("submitted subjects should list");
        assert_eq!(read_subjects.len(), 2);
        assert_eq!(read_subjects[0].subject_key, "tvdb:series:1");
        assert_eq!(
            read_subjects[0].library_id.as_deref(),
            Some("series-library-a")
        );
        assert_eq!(
            read_subjects[1].library_id.as_deref(),
            Some("series-library-b")
        );
        let keyed = |library_ids: &[&str], keys: &[&str]| {
            let store = &store;
            let library_ids = library_ids
                .iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>();
            let keys = keys.iter().map(|key| key.to_string()).collect::<Vec<_>>();
            async move {
                store
                    .list_discovery_submitted_subjects_for_keys("run-1", &library_ids, &keys)
                    .await
                    .expect("keyed submitted subjects should list")
                    .into_iter()
                    .map(|subject| subject.display_title.unwrap_or_default())
                    .collect::<Vec<_>>()
            }
        };
        assert_eq!(
            keyed(
                &["series-library-b", "series-library-a"],
                &["tvdb:series:1"]
            )
            .await,
            ["Example Series A", "Example Series B"]
        );
        assert_eq!(
            keyed(
                &["series-library-b", "other-library"],
                &["tvdb:series:1", "tvdb:series:2"]
            )
            .await,
            ["Example Series B"]
        );
        assert!(
            keyed(&["series-library-a"], &["tvdb:series:2"])
                .await
                .is_empty()
        );
        assert!(keyed(&[], &["tvdb:series:1"]).await.is_empty());
        assert!(keyed(&["series-library-a"], &[]).await.is_empty());
        store
            .replace_discovery_sections(
                "run-1",
                &[DiscoverySectionRecord {
                    id: "section-row-1".to_string(),
                    run_id: "run-1".to_string(),
                    section_id: "for_you".to_string(),
                    section_type: "FOR_YOU".to_string(),
                    surface: "personalized".to_string(),
                    title: "For You".to_string(),
                    sort_index: 0,
                    created_at: now,
                    updated_at: now,
                }],
            )
            .await
            .expect("sections should replace");
        store
            .replace_discovery_items(
                "run-1",
                &[
                    DiscoveryItemRecord {
                        id: "item-row-1".to_string(),
                        run_id: "run-1".to_string(),
                        base_generation_id: Some("run-1".to_string()),
                        source_run_kind: DiscoveryItemRunKind::ContextIncremental.into(),
                        section_id: Some("for_you".to_string()),
                        sort_index: 0,
                        target_key: "tmdb:movie:10".to_string(),
                        target_kind: "movie".to_string(),
                        resolved: true,
                        resolved_title_id: None,
                        display_title: "Example Movie".to_string(),
                        original_title: None,
                        original_language: None,
                        origin_country: None,
                        sort_title: Some("Example Movie".to_string()),
                        year: Some(2026),
                        poster_path: None,
                        poster_url: None,
                        background_url: Some(
                            "https://images.example.test/movie-bg.jpg".to_string(),
                        ),
                        overview: Some("Rich canonical overview".to_string()),
                        content_type: Some(String::new()),
                        canonical_tags: canonical_genre_tags(&["Drama", "Drama"]),
                        affinity_signals: Vec::new(),
                        is_adult: true,
                        content_ratings: vec![DiscoveryContentRating {
                            country: "US".to_string(),
                            certifications: vec![DiscoveryContentCertification {
                                value: "PG-13".to_string(),
                                source: "tmdb".to_string(),
                                release_type: Some(3),
                            }],
                            age_rating: Some(13),
                            age_rating_source: Some("tmdb".to_string()),
                        }],
                        rating: Some(7.5),
                        rating_sources: vec!["tmdb".to_string(), "tmdb".to_string()],
                        external_ratings: vec![TitleExternalRating {
                            source: "imdb".to_string(),
                            value: Some(8.2),
                            score: Some(82.0),
                            normalized: 0.82,
                            votes: Some(1234),
                            url: "https://www.imdb.com/title/tt0000010/".to_string(),
                        }],
                        external_ids: vec![
                            DiscoveryExternalIdRecord {
                                source: "tmdb".to_string(),
                                kind: "movie".to_string(),
                                id: "10".to_string(),
                                key: "tmdb:movie:10".to_string(),
                            },
                            DiscoveryExternalIdRecord {
                                source: "tmdb".to_string(),
                                kind: "movie".to_string(),
                                id: "10".to_string(),
                                key: "tmdb:movie:alternate-10".to_string(),
                            },
                            DiscoveryExternalIdRecord {
                                source: "imdb".to_string(),
                                kind: "movie".to_string(),
                                id: "tt0000010".to_string(),
                                key: "imdb:movie:tt0000010".to_string(),
                            },
                        ],
                        status_tags: vec!["available".to_string()],
                        source_tags: vec![DiscoverySourceTagRecord {
                            category: Some("theme".to_string()),
                            name: Some("Isekai".to_string()),
                            values: vec![
                                "theme".to_string(),
                                "Isekai".to_string(),
                                "Isekai".to_string(),
                            ],
                        }],
                        sources: vec!["smg".to_string()],
                        best_source: None,
                        relation_types: Vec::new(),
                        relation_subtypes: Vec::new(),
                        chart_signals: vec!["trending".to_string()],
                        provider_signals: Vec::new(),
                        rank_components: vec![
                            DiscoveryRankComponent {
                                kind: DiscoveryRankComponentKind::RelatedEdge,
                                source: None,
                                value: 0.5,
                            },
                            DiscoveryRankComponent {
                                kind: DiscoveryRankComponentKind::Assertion,
                                source: Some(DiscoveryRankComponentSource::Trakt),
                                value: 0.25,
                            },
                        ],
                        top_reason: Some(DiscoveryTopReason::DirectRelation),
                        source_count: Some(1),
                        edge_count: Some(1),
                        relation_count: Some(0),
                        source_subject_count: Some(1),
                        rank_score: Some(0.42),
                        recommendation_score: None,
                        base_rank: None,
                        matched_subjects: vec![
                            DiscoveryMatchedSubject {
                                key: "tvdb:series:1".to_string(),
                                closeness: Some(0.8125),
                            },
                            DiscoveryMatchedSubject {
                                key: "tvdb:series:1".to_string(),
                                closeness: Some(0.25),
                            },
                            DiscoveryMatchedSubject::unmeasured("tvdb:series:2"),
                        ],
                        matched_subject_titles: vec!["Example Series".to_string()],
                        matched_subject_count: 1,
                        library_provenance: vec![
                            DiscoveryItemLibraryProvenanceRecord {
                                subject_key: "tvdb:series:1".to_string(),
                                title_id: None,
                                library_id: Some("series-library-a".to_string()),
                            },
                            DiscoveryItemLibraryProvenanceRecord {
                                subject_key: "tvdb:series:1".to_string(),
                                title_id: None,
                                library_id: Some("series-library-a".to_string()),
                            },
                        ],
                        tmdb_collection_id: None,
                        tmdb_collection_name: None,
                        owned_in_input: false,
                        studio_slug: None,
                        person_ids: Vec::new(),
                        facet_terms: vec![
                            "Drama".to_string(),
                            "canonical:genre:drama".to_string(),
                            "mal:theme:psychological".to_string(),
                            "canonical:theme:isekai".to_string(),
                        ],
                        context_terms: Vec::new(),
                        change_subject_keys: vec!["tvdb:series:1".to_string()],
                        removed_subject_keys: Vec::new(),
                        tombstoned_by_run_id: None,
                        tombstoned_at: None,
                        created_at: now,
                        updated_at: now,
                    },
                    DiscoveryItemRecord {
                        id: "item-row-raw-only".to_string(),
                        run_id: "run-1".to_string(),
                        base_generation_id: Some("run-1".to_string()),
                        source_run_kind: DiscoveryItemRunKind::ContextIncremental.into(),
                        section_id: None,
                        sort_index: 1,
                        target_key: "tvdb:series:2".to_string(),
                        target_kind: "series".to_string(),
                        resolved: true,
                        resolved_title_id: None,
                        display_title: "Raw Label Series".to_string(),
                        original_title: None,
                        original_language: None,
                        origin_country: None,
                        sort_title: Some("Raw Label Series".to_string()),
                        year: Some(2026),
                        poster_path: None,
                        poster_url: None,
                        background_url: None,
                        overview: None,
                        content_type: Some("series".to_string()),
                        canonical_tags: canonical_genre_tags(&["Drama"]),
                        affinity_signals: Vec::new(),
                        is_adult: false,
                        content_ratings: Vec::new(),
                        rating: None,
                        rating_sources: Vec::new(),
                        external_ratings: Vec::new(),
                        external_ids: Vec::new(),
                        status_tags: Vec::new(),
                        source_tags: Vec::new(),
                        sources: vec!["smg".to_string()],
                        best_source: None,
                        relation_types: Vec::new(),
                        relation_subtypes: Vec::new(),
                        chart_signals: Vec::new(),
                        provider_signals: Vec::new(),
                        rank_components: Vec::new(),
                        top_reason: None,
                        source_count: Some(1),
                        edge_count: Some(0),
                        relation_count: Some(0),
                        source_subject_count: Some(1),
                        rank_score: Some(0.1),
                        recommendation_score: None,
                        base_rank: None,
                        matched_subjects: vec![DiscoveryMatchedSubject::unmeasured(
                            "tvdb:series:1",
                        )],
                        matched_subject_titles: vec!["Example Series".to_string()],
                        matched_subject_count: 1,
                        library_provenance: vec![DiscoveryItemLibraryProvenanceRecord {
                            subject_key: "tvdb:series:1".to_string(),
                            title_id: None,
                            library_id: Some("series-library-a".to_string()),
                        }],
                        tmdb_collection_id: None,
                        tmdb_collection_name: None,
                        owned_in_input: false,
                        studio_slug: None,
                        person_ids: Vec::new(),
                        facet_terms: vec!["canonical:genre:drama".to_string()],
                        context_terms: Vec::new(),
                        change_subject_keys: Vec::new(),
                        removed_subject_keys: Vec::new(),
                        tombstoned_by_run_id: None,
                        tombstoned_at: None,
                        created_at: now,
                        updated_at: now,
                    },
                ],
            )
            .await
            .expect("items should replace");
        store
            .replace_discovery_facets(
                "run-1",
                &[DiscoveryFacetRecord {
                    run_id: "run-1".to_string(),
                    facet_name: "genre".to_string(),
                    facet_value: "Drama".to_string(),
                    smg_count: Some(1),
                    local_count: Some(1),
                }],
            )
            .await
            .expect("facets should replace");
        let read_sections = store
            .list_discovery_sections("run-1", Some("personalized"))
            .await
            .expect("sections should list");
        assert_eq!(read_sections.len(), 1);
        assert_eq!(read_sections[0].section_id, "for_you");
        let read_items = store
            .list_discovery_items_for_generation("run-1")
            .await
            .expect("items should list");
        assert_eq!(read_items.len(), 2);
        let read_item = read_items
            .iter()
            .find(|item| item.id == "item-row-1")
            .expect("canonical fixture item should round trip");
        assert_eq!(read_item.target_key, "tmdb:movie:10");
        assert_eq!(
            read_item.background_url.as_deref(),
            Some("https://images.example.test/movie-bg.jpg")
        );
        assert_eq!(
            read_item.overview.as_deref(),
            Some("Rich canonical overview")
        );
        assert_eq!(read_item.canonical_tags.len(), 1);
        assert_eq!(read_item.canonical_tags[0].category, "genre");
        assert_eq!(read_item.canonical_tags[0].name, "Drama");
        assert_eq!(read_item.rating_sources, vec!["tmdb".to_string()]);
        assert_eq!(read_item.external_ratings.len(), 1);
        assert_eq!(read_item.external_ratings[0].source, "imdb");
        assert_eq!(read_item.external_ratings[0].normalized, 0.82);
        assert_eq!(read_item.external_ratings[0].votes, Some(1234));
        assert_eq!(read_item.external_ids.len(), 2);
        assert_eq!(read_item.external_ids[0].source, "tmdb");
        assert_eq!(read_item.external_ids[0].kind, "movie");
        assert_eq!(read_item.external_ids[0].id, "10");
        assert_eq!(read_item.external_ids[0].key, "tmdb:movie:10");
        assert_eq!(read_item.external_ids[1].source, "imdb");
        assert_eq!(read_item.external_ids[1].id, "tt0000010");
        assert_eq!(read_item.source_tags.len(), 1);
        assert_eq!(
            read_item.source_tags[0].values,
            vec!["theme".to_string(), "Isekai".to_string()]
        );
        // List reads carry the top reason and never the components; the
        // one-item read returns them, and an item without any has none.
        assert!(
            read_items
                .iter()
                .all(|item| item.rank_components.is_empty())
        );
        assert_eq!(
            read_item.top_reason,
            Some(DiscoveryTopReason::DirectRelation)
        );
        assert_eq!(
            store
                .discovery_item_rank_components("item-row-1")
                .await
                .expect("rank components should read"),
            vec![
                DiscoveryRankComponent {
                    kind: DiscoveryRankComponentKind::RelatedEdge,
                    source: None,
                    value: 0.5,
                },
                DiscoveryRankComponent {
                    kind: DiscoveryRankComponentKind::Assertion,
                    source: Some(DiscoveryRankComponentSource::Trakt),
                    value: 0.25,
                },
            ]
        );
        assert!(
            store
                .discovery_item_rank_components("item-row-raw-only")
                .await
                .expect("rank components should read")
                .is_empty()
        );
        assert_eq!(
            read_items
                .iter()
                .find(|item| item.id == "item-row-raw-only")
                .and_then(|item| item.top_reason),
            None
        );
        // A blob in an unknown format, then one over the size bound: the
        // item reads as having no components and the query still answers.
        for blob in [vec![9_u8, 0], vec![1_u8; MAX_BLOB_BYTES + 1]] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO discovery_item_rank_blobs (item_id, components) VALUES ({}, {})
                 ON CONFLICT (item_id) DO UPDATE SET components = excluded.components",
                &[
                    SqlArg::Text("item-row-raw-only".to_string()),
                    SqlArg::OptBytes(Some(blob)),
                ],
            )
            .await
            .expect("fixture blob should store");
            assert!(
                store
                    .discovery_item_rank_components("item-row-raw-only")
                    .await
                    .expect("an unreadable blob should not fail the read")
                    .is_empty()
            );
        }
        // With the component blobs out of reach, list reads still answer
        // the same: they never query components.
        for (from, to) in [("discovery_item_rank_blobs", "fixture_hidden_rank_blobs")] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                &format!("ALTER TABLE {from} RENAME TO {to}"),
                &[],
            )
            .await
            .expect("component table should rename");
        }
        let hidden_read = store
            .list_discovery_items_for_generation("run-1")
            .await
            .expect("items should list without component tables");
        assert_eq!(hidden_read, read_items);
        for (from, to) in [("fixture_hidden_rank_blobs", "discovery_item_rank_blobs")] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                &format!("ALTER TABLE {from} RENAME TO {to}"),
                &[],
            )
            .await
            .expect("component table should rename back");
        }
        assert_eq!(
            read_item.matched_subjects,
            vec![
                DiscoveryMatchedSubject {
                    key: "tvdb:series:1".to_string(),
                    closeness: Some(0.8125),
                },
                DiscoveryMatchedSubject::unmeasured("tvdb:series:2"),
            ],
            "a repeated key keeps its first closeness and an unmeasured one stays unknown"
        );
        assert_eq!(read_item.change_subject_keys, vec!["tvdb:series:1"]);
        assert_eq!(read_item.library_provenance.len(), 1);
        assert_eq!(
            read_item.library_provenance[0].library_id.as_deref(),
            Some("series-library-a")
        );
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id, created_at
             )
             VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text("source-title-1".to_string()),
                SqlArg::Text("movie_default_library".to_string()),
                SqlArg::Text("Source Title".to_string()),
                SqlArg::Text("source title".to_string()),
                SqlArg::Text("movie".to_string()),
                SqlArg::Text("canonical_root_for_movie_default_library".to_string()),
                SqlArg::Timestamp(now),
            ],
        )
        .await
        .expect("source title should insert");
        let mut sparse_title_rec_item = (*read_item).clone();
        sparse_title_rec_item.poster_url =
            Some("https://images.example.test/movie-poster.jpg".to_string());
        sparse_title_rec_item.background_url = None;
        sparse_title_rec_item.overview = None;
        sparse_title_rec_item.rating = None;
        sparse_title_rec_item.canonical_tags.clear();
        sparse_title_rec_item.rating_sources.clear();
        sparse_title_rec_item.external_ratings.clear();
        sparse_title_rec_item.source_tags.clear();
        sparse_title_rec_item.facet_terms.clear();
        let mut invalid_identifier_rec_item = sparse_title_rec_item.clone();
        invalid_identifier_rec_item.id = "title-rec-invalid-identifier".to_string();
        invalid_identifier_rec_item.target_key = "tvdb:movie:".to_string();
        invalid_identifier_rec_item.display_title.clear();
        invalid_identifier_rec_item.original_title = None;
        invalid_identifier_rec_item.sort_title = None;
        invalid_identifier_rec_item.year = None;
        invalid_identifier_rec_item.poster_url = None;
        invalid_identifier_rec_item.background_url = None;
        invalid_identifier_rec_item.overview = None;
        invalid_identifier_rec_item.content_type = None;
        invalid_identifier_rec_item.external_ids.clear();
        let mut missing_poster_rec_item = sparse_title_rec_item.clone();
        missing_poster_rec_item.id = "title-rec-missing-poster".to_string();
        missing_poster_rec_item.target_key = "tmdb:movie:11".to_string();
        missing_poster_rec_item.display_title = "Missing Poster Recommendation".to_string();
        missing_poster_rec_item.sort_title = Some("Missing Poster Recommendation".to_string());
        missing_poster_rec_item.poster_url = None;
        store
            .replace_title_more_like_this_items(
                "source-title-1",
                "eng",
                &[
                    invalid_identifier_rec_item,
                    missing_poster_rec_item,
                    sparse_title_rec_item,
                ],
            )
            .await
            .expect("title recommendations should replace");
        let more_like_this = store
            .list_title_more_like_this_items("source-title-1", 10)
            .await
            .expect("title recommendations should list");
        assert_eq!(more_like_this.len(), 1);
        assert_eq!(more_like_this[0].target_key, "tmdb:movie:10");
        assert!(more_like_this[0].is_adult);
        assert_eq!(more_like_this[0].content_ratings.len(), 1);
        assert_eq!(more_like_this[0].content_ratings[0].country, "US");
        assert_eq!(
            more_like_this[0].content_ratings[0].certifications[0].value,
            "PG-13"
        );
        assert_eq!(
            more_like_this[0].background_url.as_deref(),
            Some("https://images.example.test/movie-bg.jpg")
        );
        assert_eq!(
            more_like_this[0].overview.as_deref(),
            Some("Rich canonical overview")
        );
        assert_eq!(more_like_this[0].canonical_tags.len(), 1);
        assert_eq!(more_like_this[0].canonical_tags[0].category, "genre");
        assert_eq!(more_like_this[0].canonical_tags[0].name, "Drama");
        assert_eq!(
            more_like_this[0].source_tags[0].values,
            vec!["theme".to_string(), "Isekai".to_string()]
        );
        assert_eq!(more_like_this[0].external_ratings.len(), 1);
        assert_eq!(more_like_this[0].external_ratings[0].source, "imdb");
        let discovery_title_rows = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT id
             FROM discovery_titles
             WHERE target_key_norm = {} AND language = {}
             ORDER BY id ASC",
            &[
                SqlArg::Text("tmdb:movie:10".to_string()),
                SqlArg::Text("eng".to_string()),
            ],
        )
        .await
        .expect("discovery title rows should query");
        assert_eq!(
            discovery_title_rows.len(),
            1,
            "snapshot occurrences and title recommendations should share one discovery title row"
        );
        let occurrence_title_id = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT discovery_title_id
             FROM discovery_items
             WHERE id = {}",
            &[SqlArg::Text("item-row-1".to_string())],
        )
        .await
        .expect("occurrence title id should query")
        .expect("occurrence title id should exist")
        .text("discovery_title_id")
        .expect("occurrence title id should read");
        let link_title_id = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT discovery_title_id
             FROM title_more_like_this_items
             WHERE source_title_id = {}",
            &[SqlArg::Text("source-title-1".to_string())],
        )
        .await
        .expect("link title id should query")
        .expect("link title id should exist")
        .text("discovery_title_id")
        .expect("link title id should read");
        assert_eq!(occurrence_title_id, link_title_id);
        let read_facets = store
            .list_discovery_facets("run-1")
            .await
            .expect("facets should list");
        assert_eq!(read_facets.len(), 1);
        assert_eq!(read_facets[0].facet_value, "Drama");
        let catalog_movie_candidates = store
            .list_catalog_personalized_discovery_items(
                "run-1",
                &["series-library-a".to_string()],
                &[],
                "movie",
                false,
                false,
                10,
            )
            .await
            .expect("catalog personalized candidates should apply provenance and media kind");
        assert_eq!(catalog_movie_candidates.total_count, 1);
        assert_eq!(catalog_movie_candidates.items[0].id, "item-row-1");
        let hidden_catalog_candidates = store
            .list_catalog_personalized_discovery_items(
                "run-1",
                &["series-library-b".to_string()],
                &[],
                "movie",
                false,
                false,
                10,
            )
            .await
            .expect("catalog personalized candidates should apply library scope");
        assert!(hidden_catalog_candidates.items.is_empty());
        let personalized_facets = store
            .list_personalized_discovery_facets(
                "run-1",
                &["series-library-a".to_string()],
                &["movie".to_string(), "series".to_string()],
                false,
                false,
            )
            .await
            .expect("personalized facets should list from canonical terms");
        assert_eq!(personalized_facets.len(), 2);
        assert!(
            personalized_facets
                .iter()
                .any(|facet| facet.facet_name == "genre"
                    && facet.facet_value == "Drama"
                    && facet.smg_count.is_none()
                    && facet.local_count == Some(2))
        );
        assert!(
            personalized_facets
                .iter()
                .any(|facet| facet.facet_name == "theme"
                    && facet.facet_value == "Isekai"
                    && facet.smg_count.is_none()
                    && facet.local_count == Some(1))
        );
        assert!(personalized_facets.iter().all(|facet| {
            facet.facet_value != "mal:theme:psychological" && facet.facet_value != "Drama:"
        }));
        let series_only_facets = store
            .list_personalized_discovery_facets(
                "run-1",
                &["series-library-a".to_string()],
                &["series".to_string()],
                false,
                false,
            )
            .await
            .expect("personalized facets should apply media-kind scope before counting");
        assert_eq!(series_only_facets.len(), 1);
        assert_eq!(series_only_facets[0].facet_name, "genre");
        assert_eq!(series_only_facets[0].facet_value, "Drama");
        assert_eq!(series_only_facets[0].local_count, Some(1));
        let hidden_library_facets = store
            .list_personalized_discovery_facets(
                "run-1",
                &["series-library-b".to_string()],
                &["movie".to_string(), "series".to_string()],
                false,
                false,
            )
            .await
            .expect("personalized facets should apply library provenance");
        assert!(hidden_library_facets.is_empty());
        let mut pagination_items = store
            .list_discovery_items_for_generation("run-1")
            .await
            .expect("discovery items should list before pagination setup");
        let movie_template = pagination_items
            .iter()
            .find(|item| item.target_key == "tmdb:movie:10")
            .expect("movie template should exist")
            .clone();
        let mut second_movie = movie_template.clone();
        second_movie.id = "item-row-movie-2".to_string();
        second_movie.target_key = "tmdb:movie:11".to_string();
        second_movie.display_title = "Second Movie".to_string();
        second_movie.sort_title = Some("Second Movie".to_string());
        second_movie.content_type = Some("movie".to_string());
        second_movie.rank_score = Some(0.2);
        second_movie.year = Some(2099);
        let mut unknown_content_type = movie_template;
        unknown_content_type.id = "item-row-unknown-kind".to_string();
        unknown_content_type.target_key = "tmdb:movie:12".to_string();
        unknown_content_type.display_title = "Unknown Kind".to_string();
        unknown_content_type.sort_title = Some("Unknown Kind".to_string());
        unknown_content_type.content_type = Some("documentary".to_string());
        unknown_content_type.rank_score = Some(100.0);
        pagination_items.extend([second_movie, unknown_content_type]);
        store
            .replace_discovery_items("run-1", &pagination_items)
            .await
            .expect("pagination items should replace");
        let movie_page = store
            .query_discovery_items(&DiscoveryItemsStorageQuery {
                context_run_id: Some("run-1".to_string()),
                public_run_id: None,
                readable_library_ids: vec!["series-library-a".to_string()],
                allowed_media_kinds: vec!["movie".to_string()],
                filters: DiscoveryItemsQuery {
                    target_kinds: vec!["movie".to_string()],
                    include_unresolved: false,
                    ..DiscoveryItemsQuery::default()
                },
                home_filters: DiscoveryHomeFilters::default(),
                limit: 1,
                offset: 0,
                ..DiscoveryItemsStorageQuery::default()
            })
            .await
            .expect("movie query should use normalized media kind");
        assert_eq!(movie_page.total_count, 2);
        assert_eq!(movie_page.items[0].target_key, "tmdb:movie:10");
        let second_movie_page = store
            .query_discovery_items(&DiscoveryItemsStorageQuery {
                context_run_id: Some("run-1".to_string()),
                public_run_id: None,
                readable_library_ids: vec!["series-library-a".to_string()],
                allowed_media_kinds: vec!["movie".to_string()],
                filters: DiscoveryItemsQuery {
                    target_kinds: vec!["movie".to_string()],
                    include_unresolved: false,
                    ..DiscoveryItemsQuery::default()
                },
                home_filters: DiscoveryHomeFilters::default(),
                limit: 1,
                offset: 1,
                ..DiscoveryItemsStorageQuery::default()
            })
            .await
            .expect("second movie page should preserve filtered pagination");
        assert_eq!(second_movie_page.total_count, 2);
        assert_eq!(second_movie_page.items[0].target_key, "tmdb:movie:11");
        let filtered_query = |home_filters: DiscoveryHomeFilters| DiscoveryItemsStorageQuery {
            context_run_id: Some("run-1".to_string()),
            public_run_id: None,
            readable_library_ids: vec!["series-library-a".to_string()],
            allowed_media_kinds: vec!["movie".to_string()],
            filters: DiscoveryItemsQuery {
                target_keys: vec!["tmdb:movie:10".to_string(), "tmdb:movie:11".to_string()],
                include_unresolved: false,
                ..DiscoveryItemsQuery::default()
            },
            home_filters,
            limit: 10,
            offset: 0,
            ..DiscoveryItemsStorageQuery::default()
        };
        let year_page = store
            .query_discovery_items(&filtered_query(DiscoveryHomeFilters {
                maximum_year: Some(2050),
                ..DiscoveryHomeFilters::default()
            }))
            .await
            .expect("home filters should narrow a target-key query");
        assert_eq!(
            year_page
                .items
                .iter()
                .map(|item| item.target_key.as_str())
                .collect::<Vec<_>>(),
            vec!["tmdb:movie:10"]
        );
        let chip_page = store
            .query_discovery_items(&filtered_query(DiscoveryHomeFilters {
                content_types: vec!["series".to_string()],
                ..DiscoveryHomeFilters::default()
            }))
            .await
            .expect("media-type chips should narrow a target-key query");
        assert_eq!(chip_page.total_count, 0);

        store
            .upsert_pending_discovery_context_change(&DiscoveryPendingContextChangeRecord {
                id: "snapshot-change-1".to_string(),
                scope_key: DISCOVERY_DEFAULT_SCOPE_KEY.to_string(),
                subject_key: Some("tmdb:movie:603".to_string()),
                previous_subject_key: None,
                change_type: "updated".to_string(),
                title_id: None,
                previous_title_id: None,
                library_facet: Some("movie".to_string()),
                raw_subject_json: Some(json!({"tmdbId": 603}).to_string()),
                raw_previous_subject_json: None,
                first_seen_sequence: Some(4),
                last_seen_sequence: Some(4),
                first_seen_at: now,
                last_seen_at: now,
            })
            .await
            .expect("snapshot pending change should upsert");
        assert_eq!(
            store
                .count_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY)
                .await
                .expect("pending changes should count"),
            1
        );

        let committed_state = DiscoverySyncStateRecord {
            last_success_generation_id: Some("run-2".to_string()),
            last_subject_fingerprint: Some("fingerprint-run-2".to_string()),
            last_context_snapshot_completed_at: Some(now),
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        let committed_run = DiscoverySyncRunRecord {
            id: "run-2".to_string(),
            kind: "context_snapshot".to_string(),
            status: "complete".to_string(),
            trigger_source: "scheduled_interval".to_string(),
            region: "US".to_string(),
            language: "eng".to_string(),
            subject_count: 1,
            subject_fingerprint: Some("fingerprint-run-2".to_string()),
            previous_subject_fingerprint: Some("fingerprint-current".to_string()),
            base_generation_id: None,
            changed_subject_count: 0,
            affected_target_count: 0,
            smg_request_id: Some("request-2".to_string()),
            smg_status: Some("COMPLETE".to_string()),
            discovery_index_watermark: Some("watermark-2".to_string()),
            page_count: Some(1),
            item_count: Some(0),
            facet_count: Some(0),
            acknowledged_at: None,
            error_text: None,
            started_at: Some(now),
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        };
        store
            .commit_discovery_context_snapshot(&DiscoveryContextSnapshotCommit {
                state: committed_state,
                run: committed_run,
                submitted_subjects: vec![DiscoverySubmittedSubjectRecord {
                    run_id: "run-2".to_string(),
                    subject_key: "tmdb:movie:603".to_string(),
                    title_id: None,
                    library_id: Some("movie-library".to_string()),
                    library_facet: Some("movie".to_string()),
                    title_kind: Some("movie".to_string()),
                    display_title: Some("Example Movie".to_string()),
                    external_ids_json: json!([{"source": "tmdb", "value": "603"}]).to_string(),
                    raw_subject_json: json!({"tmdbId": 603}).to_string(),
                }],
                items: Vec::new(),
                facets: Vec::new(),
                clear_pending_through_sequence: Some(4),
            })
            .await
            .expect("snapshot commit should be transactional");

        let active_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("committed state should load")
            .expect("committed state should exist");
        assert_eq!(
            active_state.last_success_generation_id.as_deref(),
            Some("run-2")
        );
        let committed_run = store
            .get_discovery_sync_run("run-2")
            .await
            .expect("committed run should load")
            .expect("committed run should exist");
        assert_eq!(committed_run.kind, "context_snapshot");
        assert_eq!(committed_run.smg_request_id.as_deref(), Some("request-2"));
        let unacked_runs = store
            .list_unacked_discovery_context_snapshot_runs(10)
            .await
            .expect("unacked context snapshot runs should list");
        assert_eq!(unacked_runs.len(), 1);
        assert_eq!(unacked_runs[0].id, "run-2");
        assert!(
            store
                .list_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY, 10)
                .await
                .expect("pending changes should list after snapshot")
                .is_empty()
        );
        assert_eq!(
            store
                .count_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY)
                .await
                .expect("pending changes should count after snapshot"),
            0
        );

        let incremental_state = DiscoverySyncStateRecord {
            last_success_generation_id: Some("run-2".to_string()),
            last_subject_fingerprint: Some("fingerprint-incremental".to_string()),
            last_context_snapshot_completed_at: Some(now),
            last_incremental_reload_completed_at: Some(now),
            last_seen_domain_event_sequence: Some(12),
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        let incremental_run = DiscoverySyncRunRecord {
            id: "run-3".to_string(),
            kind: "context_incremental".to_string(),
            status: "complete".to_string(),
            trigger_source: "scheduled_incremental".to_string(),
            region: "US".to_string(),
            language: "eng".to_string(),
            subject_count: 1,
            subject_fingerprint: Some("fingerprint-incremental".to_string()),
            previous_subject_fingerprint: Some("fingerprint-run-2".to_string()),
            base_generation_id: Some("run-2".to_string()),
            changed_subject_count: 1,
            affected_target_count: 1,
            smg_request_id: None,
            smg_status: Some("COMPLETE".to_string()),
            discovery_index_watermark: Some("watermark-3".to_string()),
            page_count: None,
            item_count: Some(0),
            facet_count: None,
            acknowledged_at: None,
            error_text: None,
            started_at: Some(now),
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        };
        store
            .commit_discovery_context_incremental(&DiscoveryContextIncrementalCommit {
                state: incremental_state,
                run: incremental_run,
                items: Vec::new(),
                tombstone_target_keys: vec!["tmdb:movie:10".to_string()],
                clear_pending_through_sequence: Some(12),
            })
            .await
            .expect("incremental commit should be transactional");
        let incremental_run = store
            .get_discovery_sync_run("run-3")
            .await
            .expect("incremental run should load")
            .expect("incremental run should exist");
        assert_eq!(incremental_run.kind, "context_incremental");
        let incremental_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("incremental state should load")
            .expect("incremental state should exist");
        assert_eq!(
            incremental_state.last_incremental_reload_completed_at,
            Some(now)
        );

        let public_state = DiscoverySyncStateRecord {
            last_success_generation_id: Some("run-2".to_string()),
            last_public_feed_generation_id: Some("run-4".to_string()),
            last_public_feed_completed_at: Some(now),
            updated_at: now,
            ..incremental_state.clone()
        };
        let public_run = DiscoverySyncRunRecord {
            id: "run-4".to_string(),
            kind: "public_feed".to_string(),
            status: "complete".to_string(),
            trigger_source: "scheduled_interval".to_string(),
            region: "US".to_string(),
            language: "eng".to_string(),
            subject_count: 0,
            subject_fingerprint: None,
            previous_subject_fingerprint: None,
            base_generation_id: None,
            changed_subject_count: 0,
            affected_target_count: 0,
            smg_request_id: None,
            smg_status: Some("COMPLETE".to_string()),
            discovery_index_watermark: None,
            page_count: Some(1),
            item_count: Some(0),
            facet_count: Some(0),
            acknowledged_at: None,
            error_text: None,
            started_at: Some(now),
            completed_at: Some(now),
            created_at: now,
            updated_at: now,
        };
        store
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: public_state,
                run: public_run,
                sections: Vec::new(),
                items: Vec::new(),
            })
            .await
            .expect("public feed commit should be transactional");
        let public_run = store
            .get_discovery_sync_run("run-4")
            .await
            .expect("public feed run should load")
            .expect("public feed run should exist");
        assert_eq!(public_run.kind, "public_feed");
        let public_state = store
            .get_discovery_sync_state(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("public feed state should load")
            .expect("public feed state should exist");
        assert_eq!(
            public_state.last_public_feed_generation_id.as_deref(),
            Some("run-4")
        );

        let change = DiscoveryPendingContextChangeRecord {
            id: "change-1".to_string(),
            scope_key: DISCOVERY_DEFAULT_SCOPE_KEY.to_string(),
            subject_key: Some("tvdb:series:1".to_string()),
            previous_subject_key: None,
            change_type: "added".to_string(),
            title_id: None,
            previous_title_id: None,
            library_facet: Some("series".to_string()),
            raw_subject_json: Some(json!({"key": "tvdb:series:1"}).to_string()),
            raw_previous_subject_json: None,
            first_seen_sequence: Some(10),
            last_seen_sequence: Some(12),
            first_seen_at: now,
            last_seen_at: now,
        };
        store
            .upsert_pending_discovery_context_change(&change)
            .await
            .expect("pending change should upsert");

        let pending = store
            .list_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY, 10)
            .await
            .expect("pending changes should list");
        assert_eq!(pending.len(), 1);
        assert_eq!(pending[0].change_type, "added");
        assert_eq!(
            pending[0].raw_subject_json.as_deref(),
            Some(r#"{"key":"tvdb:series:1"}"#)
        );

        let deleted = store
            .clear_pending_discovery_context_changes_through_sequence(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                12,
            )
            .await
            .expect("pending changes should clear");
        assert_eq!(deleted, 1);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_store_get_delete_and_list_all_pending_changes() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_pending_store_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let change = DiscoveryPendingContextChangeRecord {
            id: "change-1".to_string(),
            scope_key: DISCOVERY_DEFAULT_SCOPE_KEY.to_string(),
            subject_key: Some("tmdb:movie:603".to_string()),
            previous_subject_key: None,
            change_type: "updated".to_string(),
            title_id: None,
            previous_title_id: None,
            library_facet: Some("movie".to_string()),
            raw_subject_json: Some(json!({"tmdbId": 603}).to_string()),
            raw_previous_subject_json: None,
            first_seen_sequence: Some(10),
            last_seen_sequence: Some(12),
            first_seen_at: now,
            last_seen_at: now,
        };

        store
            .upsert_pending_discovery_context_change(&change)
            .await
            .expect("pending change should upsert");
        let loaded = store
            .get_pending_discovery_context_change("change-1")
            .await
            .expect("pending change should load")
            .expect("pending change should exist");
        assert_eq!(loaded.subject_key.as_deref(), Some("tmdb:movie:603"));
        assert_eq!(loaded.first_seen_sequence, Some(10));

        let all = store
            .list_all_pending_discovery_context_changes(DISCOVERY_DEFAULT_SCOPE_KEY)
            .await
            .expect("all pending changes should list");
        assert_eq!(all.len(), 1);
        assert_eq!(all[0].id, "change-1");

        assert_eq!(
            store
                .delete_pending_discovery_context_change("change-1")
                .await
                .expect("pending change should delete"),
            1
        );
        assert!(
            store
                .get_pending_discovery_context_change("change-1")
                .await
                .expect("pending change lookup should succeed")
                .is_none()
        );
        assert_eq!(
            store
                .delete_pending_discovery_context_change("change-1")
                .await
                .expect("missing pending change delete should be harmless"),
            0
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_store_round_trips_and_expires_discovery_neighbor_cache() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_neighbor_cache_{}.db",
            uuid::Uuid::new_v4()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let fetched_at = chrono::TimeZone::with_ymd_and_hms(&Utc, 2026, 1, 2, 0, 0, 0).unwrap();
        let items = (0..30)
            .map(|index| {
                let mut item = discovery_prune_item("neighbors", fetched_at);
                item.id = format!("neighbor-{index}");
                item.target_key = format!("tmdb:movie:{}", 30_000 + index);
                item.display_title = format!("Synthetic Neighbor {index}");
                item.sort_title = Some(item.display_title.clone());
                // Every other neighbour has no poster, so the read screens it out.
                item.poster_url =
                    (index % 2 == 0).then(|| format!("https://images.test/{index}.jpg"));
                item.sort_index = index;
                item
            })
            .collect::<Vec<_>>();
        let groups = vec![
            DiscoveryRelatedGroup {
                id: 0,
                label_key: Some("canonical:theme:heist".to_string()),
                label: "Heist".to_string(),
                medoid: "tmdb:movie:30000".to_string(),
                size: 15,
            },
            DiscoveryRelatedGroup {
                id: 1,
                label_key: None,
                label: "Synthetic Neighbor 1".to_string(),
                medoid: "tmdb:movie:30001".to_string(),
                size: 15,
            },
        ];
        let record = DiscoveryNeighborCacheRecord {
            target_key: "tmdb:movie:100".to_string(),
            language: "eng".to_string(),
            items: items
                .into_iter()
                .enumerate()
                .map(|(index, item)| DiscoveryNeighborItemRecord {
                    item,
                    // The last neighbours come back ungrouped.
                    group_id: (index < 6).then_some((index % 2) as i64),
                })
                .collect(),
            groups: groups.clone(),
            fetched_at,
            regroup_attempted: true,
        };
        store
            .replace_discovery_neighbor_cache(&record, fetched_at - chrono::Duration::hours(24))
            .await
            .expect("neighbor cache should store");

        let cached = store
            .get_discovery_neighbor_cache("tmdb:movie:100", "eng")
            .await
            .expect("neighbor cache should read")
            .expect("neighbor cache entry should exist");
        assert_eq!(cached.fetched_at, fetched_at);
        // Bounded to the card limit, then screened for displayable cards.
        assert_eq!(
            cached
                .items
                .iter()
                .map(|neighbor| neighbor.item.target_key.as_str())
                .collect::<Vec<_>>(),
            (0..TITLE_RECOMMENDATION_CARD_LIMIT)
                .filter(|index| index.is_multiple_of(2))
                .map(|index| format!("tmdb:movie:{}", 30_000 + index))
                .collect::<Vec<_>>()
        );
        // Each kept neighbour keeps its own group id, and the groups survive.
        assert_eq!(
            cached
                .items
                .iter()
                .map(|neighbor| neighbor.group_id)
                .collect::<Vec<_>>(),
            (0..TITLE_RECOMMENDATION_CARD_LIMIT)
                .filter(|index| index.is_multiple_of(2))
                .map(|index| (index < 6).then_some(0))
                .collect::<Vec<_>>()
        );
        assert_eq!(cached.groups, groups);
        assert!(cached.regroup_attempted);
        assert!(
            store
                .get_discovery_neighbor_cache("tmdb:movie:100", "deu")
                .await
                .expect("other language should read")
                .is_none()
        );

        // A later write for another anchor drops entries older than its cutoff
        // and leaves the fresh one alone.
        let later = fetched_at + chrono::Duration::hours(30);
        store
            .replace_discovery_neighbor_cache(
                &DiscoveryNeighborCacheRecord {
                    target_key: "tmdb:movie:200".to_string(),
                    language: "eng".to_string(),
                    items: Vec::new(),
                    groups: Vec::new(),
                    fetched_at: later,
                    regroup_attempted: false,
                },
                later - chrono::Duration::hours(24),
            )
            .await
            .expect("second neighbor cache entry should store");
        assert!(
            store
                .get_discovery_neighbor_cache("tmdb:movie:100", "eng")
                .await
                .expect("expired entry should read")
                .is_none()
        );
        assert!(
            !store
                .get_discovery_neighbor_cache("tmdb:movie:200", "eng")
                .await
                .expect("fresh entry should read")
                .expect("fresh entry should exist")
                .regroup_attempted
        );
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_store_reads_a_neighbor_cache_row_written_before_grouping() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_neighbor_cache_legacy_{}.db",
            uuid::Uuid::new_v4()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let fetched_at = chrono::TimeZone::with_ymd_and_hms(&Utc, 2026, 1, 2, 0, 0, 0).unwrap();
        let items = (0..3)
            .map(|index| {
                let mut item = discovery_prune_item("neighbors", fetched_at);
                item.id = format!("neighbor-{index}");
                item.target_key = format!("tmdb:movie:{}", 40_000 + index);
                item.display_title = format!("Synthetic Neighbor {index}");
                item.poster_url = Some(format!("https://images.test/{index}.jpg"));
                item.sort_index = index;
                item
            })
            .collect::<Vec<_>>();
        // The earlier payload: a bare array of item records.
        let payload_blob = encode_compressed_json(&items).expect("legacy payload should encode");
        SqlRuntime::execute_write(
            &store.datastore,
            "insert_legacy_discovery_neighbor_cache",
            "INSERT INTO discovery_neighbor_cache
                (target_key, language, payload_version, payload_blob, fetched_at)
             VALUES ({}, {}, {}, {}, {})",
            vec![
                SqlArg::Text("tmdb:movie:300".to_string()),
                SqlArg::Text("eng".to_string()),
                SqlArg::I32(TITLE_RECOMMENDATION_PAYLOAD_VERSION),
                SqlArg::OptBytes(Some(payload_blob)),
                SqlArg::Timestamp(fetched_at),
            ],
        )
        .await
        .expect("legacy row should insert");

        let cached = store
            .get_discovery_neighbor_cache("tmdb:movie:300", "eng")
            .await
            .expect("legacy row should read")
            .expect("legacy row should exist");
        assert_eq!(
            cached
                .items
                .iter()
                .map(|neighbor| (neighbor.item.target_key.as_str(), neighbor.group_id))
                .collect::<Vec<_>>(),
            vec![
                ("tmdb:movie:40000", None),
                ("tmdb:movie:40001", None),
                ("tmdb:movie:40002", None),
            ]
        );
        assert!(cached.groups.is_empty());
        assert!(!cached.regroup_attempted);
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_store_bounds_and_garbage_collects_recommendation_cards() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_recommendation_cards_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();

        for source_title_id in ["source-title-a", "source-title-b"] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO titles (
                    id, library_id, name, name_normalized, facet, root_folder_id, created_at
                 )
                 VALUES ({}, {}, {}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text("movie_default_library".to_string()),
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text("movie".to_string()),
                    SqlArg::Text("canonical_root_for_movie_default_library".to_string()),
                    SqlArg::Timestamp(now),
                ],
            )
            .await
            .expect("source title should insert");
        }

        let recommendations = (0..30)
            .map(|index| {
                let mut item = discovery_prune_item("recommendations", now);
                item.id = format!("recommendation-{index}");
                item.target_key = format!("tmdb:movie:{}", 20_000 + index);
                item.display_title = format!("Recommendation {index}");
                item.sort_title = Some(item.display_title.clone());
                item.poster_url = Some(format!("https://images.test/{index}.jpg"));
                item.sort_index = index;
                item
            })
            .collect::<Vec<_>>();
        store
            .replace_title_more_like_this_items("source-title-a", "eng", &recommendations)
            .await
            .expect("recommendations should replace");

        let edge_count = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM title_more_like_this_items",
            &[],
        )
        .await
        .expect("edge count should query")
        .expect("edge count should exist")
        .i64("count")
        .expect("edge count should parse");
        let card_count = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM title_recommendation_cards",
            &[],
        )
        .await
        .expect("card count should query")
        .expect("card count should exist")
        .i64("count")
        .expect("card count should parse");
        assert_eq!(edge_count, 24);
        assert_eq!(card_count, 24);

        store
            .replace_title_more_like_this_items("source-title-b", "eng", &recommendations[..12])
            .await
            .expect("shared recommendations should replace");
        store
            .replace_title_more_like_this_items("source-title-a", "eng", &[])
            .await
            .expect("source recommendations should clear");

        let remaining_cards = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM title_recommendation_cards",
            &[],
        )
        .await
        .expect("remaining card count should query")
        .expect("remaining card count should exist")
        .i64("count")
        .expect("remaining card count should parse");
        let normalized_titles = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM discovery_titles",
            &[],
        )
        .await
        .expect("normalized title count should query")
        .expect("normalized title count should exist")
        .i64("count")
        .expect("normalized title count should parse");
        assert_eq!(remaining_cards, 12);
        assert_eq!(normalized_titles, 0);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn pruning_removes_unrecommended_cards_and_keeps_live_ones_without_a_discovery_title() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_card_orphans_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();

        for source_title_id in ["title-removed", "title-kept"] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO titles (
                    id, library_id, name, name_normalized, facet, root_folder_id, created_at
                 )
                 VALUES ({}, 'movie_default_library', {}, {}, 'movie',
                         'canonical_root_for_movie_default_library', {})",
                &[
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Timestamp(now),
                ],
            )
            .await
            .expect("source title should insert");
        }
        let recommendations = (0..8)
            .map(|index| {
                let mut item = discovery_prune_item("recommendations", now);
                item.id = format!("recommendation-{index}");
                item.target_key = format!("tmdb:movie:{}", 30_000 + index);
                item.poster_url = Some(format!("https://images.test/{index}.jpg"));
                item.display_title = format!("Recommendation {index}");
                item.sort_title = Some(item.display_title.clone());
                item.sort_index = index;
                item
            })
            .collect::<Vec<_>>();
        // Cards 3 and 4 are recommended by both titles.
        store
            .replace_title_more_like_this_items("title-removed", "eng", &recommendations[..5])
            .await
            .expect("recommendations should store");
        store
            .replace_title_more_like_this_items("title-kept", "eng", &recommendations[3..])
            .await
            .expect("recommendations should store");

        let count = async |sql: &str| {
            SqlRuntime::fetch_optional(store.datastore.read_exec(), sql, &[])
                .await
                .expect("count should query")
                .expect("count should exist")
                .i64("count")
                .expect("count should parse")
        };
        const CARDS: &str = "SELECT COUNT(*) AS count FROM title_recommendation_cards";
        const WITHOUT_DISCOVERY_TITLE: &str = "SELECT COUNT(*) AS count
             FROM title_recommendation_cards c
             WHERE NOT EXISTS (
                 SELECT 1 FROM discovery_titles t WHERE t.id = c.discovery_title_id
             )";

        // Removing the title takes its memberships with it, not the cards.
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "DELETE FROM titles WHERE id = 'title-removed'",
            &[],
        )
        .await
        .expect("title should delete");
        assert_eq!(count(CARDS).await, 8);

        for _ in 0..2 {
            store
                .prune_discovery_history("default", 2, now)
                .await
                .expect("discovery history should prune");
            assert_eq!(count(CARDS).await, 5);
            assert_eq!(
                count(WITHOUT_DISCOVERY_TITLE).await,
                5,
                "live cards stand on their own payload"
            );
        }
        let shown = store
            .list_title_more_like_this_items("title-kept", 24)
            .await
            .expect("recommendations should list")
            .into_iter()
            .map(|item| item.display_title)
            .collect::<Vec<_>>();
        assert_eq!(
            shown,
            (3..8)
                .map(|index| format!("Recommendation {index}"))
                .collect::<Vec<_>>()
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_store_keeps_recommendation_card_bytes_when_encoded_ahead_of_the_write() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_recommendation_card_bytes_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();

        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id, created_at
             )
             VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text("card-bytes-source".to_string()),
                SqlArg::Text("movie_default_library".to_string()),
                SqlArg::Text("card-bytes-source".to_string()),
                SqlArg::Text("card-bytes-source".to_string()),
                SqlArg::Text("movie".to_string()),
                SqlArg::Text("canonical_root_for_movie_default_library".to_string()),
                SqlArg::Timestamp(now),
            ],
        )
        .await
        .expect("source title should insert");

        let recommendations = (0..6)
            .map(|index| {
                let mut item = discovery_prune_item("recommendations", now);
                item.id = format!("card-bytes-{index}");
                item.target_key = format!("tmdb:movie:{}", 61_000 + index);
                item.display_title = format!("Card Bytes {index}");
                item.sort_title = Some(item.display_title.clone());
                item.poster_url = Some(format!("https://images.test/card-bytes-{index}.jpg"));
                item.sort_index = index;
                item
            })
            .collect::<Vec<_>>();
        // No discovery title exists for these targets, so the items are
        // stored as given and each card must hold exactly their encoding.
        let mut expected = recommendations
            .iter()
            .map(|item| {
                (
                    discovery_title_id_for(
                        &discovery_title_target_key_norm(item),
                        &normalize_discovery_language("eng"),
                    ),
                    encode_compressed_json(item).expect("card should encode"),
                )
            })
            .collect::<Vec<_>>();
        expected.sort();

        store
            .replace_title_more_like_this_items("card-bytes-source", "eng", &recommendations)
            .await
            .expect("recommendations should replace");

        let stored = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT discovery_title_id, payload_blob
               FROM title_recommendation_cards
              ORDER BY discovery_title_id",
            &[],
        )
        .await
        .expect("cards should query")
        .iter()
        .map(|row| {
            (
                row.text("discovery_title_id").expect("card id should read"),
                row.opt_bytes("payload_blob")
                    .expect("card payload should read")
                    .expect("card payload should be stored"),
            )
        })
        .collect::<Vec<_>>();
        assert_eq!(stored, expected);

        let _ = std::fs::remove_file(db);
    }

    /// Every live recommendation card id, in a stable order.
    async fn card_keys(store: &DiscoveryStore) -> Vec<String> {
        let rows = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT discovery_title_id
               FROM title_recommendation_cards
              ORDER BY discovery_title_id",
            &[],
        )
        .await
        .expect("card ids should query");
        rows.iter()
            .map(|row| row.text("discovery_title_id").expect("card id should read"))
            .collect()
    }

    /// The card ids one source title's recommendation rows point at, sorted.
    async fn source_card_keys(store: &DiscoveryStore, source_title_id: &str) -> Vec<String> {
        let rows = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT DISTINCT discovery_title_id
               FROM title_more_like_this_items
              WHERE source_title_id = {}
              ORDER BY discovery_title_id",
            &[SqlArg::Text(source_title_id.to_string())],
        )
        .await
        .expect("source card ids should query");
        rows.iter()
            .map(|row| row.text("discovery_title_id").expect("card id should read"))
            .collect()
    }

    #[tokio::test]
    async fn sqlite_recommendation_refresh_collects_only_the_cards_it_orphaned() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_narrowed_recommendation_cleanup_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();

        for source_title_id in ["narrow-title-a", "narrow-title-b"] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO titles (
                    id, library_id, name, name_normalized, facet, root_folder_id, created_at
                 )
                 VALUES ({}, {}, {}, {}, {}, {}, {})",
                &[
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text("movie_default_library".to_string()),
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text(source_title_id.to_string()),
                    SqlArg::Text("movie".to_string()),
                    SqlArg::Text("canonical_root_for_movie_default_library".to_string()),
                    SqlArg::Timestamp(now),
                ],
            )
            .await
            .expect("source title should insert");
        }

        // Six recommendations: 0..3 are shared by both titles, 3..6 belong to
        // title A alone.
        let recommendations = (0..6)
            .map(|index| {
                let mut item = discovery_prune_item("recommendations", now);
                item.id = format!("narrow-recommendation-{index}");
                item.target_key = format!("tmdb:movie:{}", 30_000 + index);
                item.display_title = format!("Narrow Recommendation {index}");
                item.sort_title = Some(item.display_title.clone());
                item.sort_index = index;
                item
            })
            .collect::<Vec<_>>();

        store
            .replace_title_more_like_this_items("narrow-title-a", "eng", &recommendations)
            .await
            .expect("title A recommendations should replace");
        store
            .replace_title_more_like_this_items("narrow-title-b", "eng", &recommendations[..3])
            .await
            .expect("title B recommendations should replace");

        assert_eq!(card_keys(&store).await.len(), 6, "all six cards are live");
        let shared = source_card_keys(&store, "narrow-title-b").await;
        assert_eq!(shared.len(), 3, "title B holds the three shared cards");

        // Refreshing title A down to the shared three must drop exactly the
        // three cards only it referenced, and keep every shared one.
        store
            .replace_title_more_like_this_items("narrow-title-a", "eng", &recommendations[..3])
            .await
            .expect("title A recommendations should narrow");

        assert_eq!(
            card_keys(&store).await,
            shared,
            "shared cards survive and unshared cards are collected"
        );

        // The full-catalog sweep must find nothing left to do: the narrowed
        // cleanup is equivalent to it for this refresh.
        SqlRuntime::run_in_transaction(&store.datastore, "sweep", move |tx| {
            Box::pin(async move {
                delete_orphan_title_recommendation_cards_tx(tx).await?;
                delete_unreferenced_discovery_titles_tx(tx).await?;
                Ok(())
            })
        })
        .await
        .expect("full sweep should run");
        assert_eq!(
            card_keys(&store).await.len(),
            3,
            "a full sweep after the narrowed cleanup is a no-op"
        );

        // Clearing title B leaves the shared cards alive for title A.
        store
            .replace_title_more_like_this_items("narrow-title-b", "eng", &[])
            .await
            .expect("title B recommendations should clear");
        assert_eq!(
            card_keys(&store).await.len(),
            3,
            "a card another title still references is never collected"
        );

        // Clearing title A drops the rest, discovery titles included.
        store
            .replace_title_more_like_this_items("narrow-title-a", "eng", &[])
            .await
            .expect("title A recommendations should clear");
        assert!(card_keys(&store).await.is_empty());
        let normalized_titles = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM discovery_titles",
            &[],
        )
        .await
        .expect("normalized title count should query")
        .expect("normalized title count should exist")
        .i64("count")
        .expect("normalized title count should parse");
        assert_eq!(normalized_titles, 0);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_housekeeping_backfills_legacy_recommendation_cards_before_pruning() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_legacy_recommendation_cards_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let old_at = now - chrono::Duration::days(60);

        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                "legacy-run",
                "context_snapshot",
                "complete",
                old_at,
            ))
            .await
            .expect("legacy run should insert");
        let mut legacy_item = discovery_prune_item("legacy-run", old_at);
        legacy_item.poster_url = Some("https://images.test/legacy.jpg".to_string());
        legacy_item.display_title = "Legacy Recommendation".to_string();
        legacy_item.sort_title = Some(legacy_item.display_title.clone());
        store
            .replace_discovery_items("legacy-run", std::slice::from_ref(&legacy_item))
            .await
            .expect("legacy item should insert");
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id, created_at
             )
             VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text("legacy-source".to_string()),
                SqlArg::Text("movie_default_library".to_string()),
                SqlArg::Text("Legacy Source".to_string()),
                SqlArg::Text("legacy source".to_string()),
                SqlArg::Text("movie".to_string()),
                SqlArg::Text("canonical_root_for_movie_default_library".to_string()),
                SqlArg::Timestamp(old_at),
            ],
        )
        .await
        .expect("legacy source title should insert");
        let discovery_title_id = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT discovery_title_id FROM discovery_items WHERE id = {}",
            &[SqlArg::Text(legacy_item.id.clone())],
        )
        .await
        .expect("legacy title id should query")
        .expect("legacy title id should exist")
        .text("discovery_title_id")
        .expect("legacy title id should parse");
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO title_recommendation_cards
             (discovery_title_id, payload_version, payload_blob, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {})",
            &[
                SqlArg::Text(discovery_title_id.clone()),
                SqlArg::I32(TITLE_RECOMMENDATION_PAYLOAD_VERSION),
                SqlArg::OptBytes(None),
                SqlArg::Timestamp(old_at),
                SqlArg::Timestamp(old_at),
            ],
        )
        .await
        .expect("legacy card placeholder should insert");
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO title_more_like_this_items
             (source_title_id, discovery_title_id, sort_index, created_at, updated_at)
             VALUES ({}, {}, {}, {}, {})",
            &[
                SqlArg::Text("legacy-source".to_string()),
                SqlArg::Text(discovery_title_id),
                SqlArg::I32(0),
                SqlArg::Timestamp(old_at),
                SqlArg::Timestamp(old_at),
            ],
        )
        .await
        .expect("legacy edge should insert");

        let legacy_fallback = store
            .list_title_more_like_this_items("legacy-source", 10)
            .await
            .expect("legacy recommendation should use normalized fallback");
        assert_eq!(legacy_fallback.len(), 1);
        assert_eq!(legacy_fallback[0].display_title, "Legacy Recommendation");

        store
            .replace_title_more_like_this_items("unrelated-source", "eng", &[])
            .await
            .expect("unrelated refresh should preserve legacy placeholders");
        assert_eq!(
            store
                .list_title_more_like_this_items("legacy-source", 10)
                .await
                .expect("legacy fallback should survive normal repository cleanup")
                .len(),
            1
        );

        store
            .prune_discovery_history(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                0,
                now - chrono::Duration::days(30),
            )
            .await
            .expect("legacy history should prune after card backfill");
        let payload_present = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT payload_blob IS NOT NULL AS present FROM title_recommendation_cards",
            &[],
        )
        .await
        .expect("card payload should query")
        .expect("card payload should exist")
        .bool("present")
        .expect("card payload presence should parse");
        let normalized_title_count = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM discovery_titles",
            &[],
        )
        .await
        .expect("normalized title count should query")
        .expect("normalized title count should exist")
        .i64("count")
        .expect("normalized title count should parse");
        assert!(payload_present);
        assert_eq!(normalized_title_count, 0);
        assert_eq!(
            store
                .list_title_more_like_this_items("legacy-source", 10)
                .await
                .expect("backfilled recommendation should remain readable")
                .len(),
            1
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_context_commit_enforces_merged_indexed_title_limit() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_indexed_title_limit_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();

        let public_run_id = "public-active";
        let mut public_items = Vec::new();
        for index in 0..2 {
            let mut item = discovery_prune_item(public_run_id, now);
            item.id = format!("public-item-{index}");
            item.base_generation_id = None;
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
            item.target_key = format!("tmdb:movie:{}", 30_000 + index);
            item.display_title = format!("Public {index}");
            item.sort_title = Some(item.display_title.clone());
            public_items.push(item);
        }
        let public_state = DiscoverySyncStateRecord {
            last_public_feed_generation_id: Some(public_run_id.to_string()),
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        store
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: public_state,
                run: discovery_prune_run(public_run_id, "public_feed", "complete", now),
                sections: Vec::new(),
                items: public_items,
            })
            .await
            .expect("public feed should commit");

        let context_run_id = "context-active";
        let mut context_items = Vec::new();
        for index in 0..1_005 {
            let mut item = discovery_prune_item(context_run_id, now);
            item.id = format!("context-item-{index}");
            item.target_key = format!("tmdb:movie:{}", 40_000 + index);
            item.display_title = format!("Context {index}");
            item.sort_title = Some(item.display_title.clone());
            item.rank_score = Some(index as f64);
            item.sort_index = index;
            context_items.push(item);
        }
        let context_state = DiscoverySyncStateRecord {
            last_success_generation_id: Some(context_run_id.to_string()),
            last_public_feed_generation_id: Some(public_run_id.to_string()),
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        store
            .commit_discovery_context_snapshot(&DiscoveryContextSnapshotCommit {
                state: context_state,
                run: discovery_prune_run(context_run_id, "context_snapshot", "complete", now),
                submitted_subjects: Vec::new(),
                items: context_items,
                facets: Vec::new(),
                clear_pending_through_sequence: None,
            })
            .await
            .expect("context snapshot should commit");

        let counts = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(DISTINCT discovery_title_id) AS title_count,
                    SUM(CASE WHEN run_id = {} THEN 1 ELSE 0 END) AS public_count,
                    SUM(CASE WHEN run_id = {} THEN 1 ELSE 0 END) AS context_count
             FROM discovery_items",
            &[
                SqlArg::Text(public_run_id.to_string()),
                SqlArg::Text(context_run_id.to_string()),
            ],
        )
        .await
        .expect("active counts should query")
        .expect("active counts should exist");
        assert_eq!(counts.i64("title_count").expect("title count"), 1_000);
        assert_eq!(counts.i64("public_count").expect("public count"), 2);
        assert_eq!(counts.i64("context_count").expect("context count"), 998);

        let low_rank_exists = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT 1 AS present FROM discovery_items WHERE id = {}",
            &[SqlArg::Text("context-item-0".to_string())],
        )
        .await
        .expect("low-rank item should query")
        .is_some();
        let high_rank_exists = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT 1 AS present FROM discovery_items WHERE id = {}",
            &[SqlArg::Text("context-item-1004".to_string())],
        )
        .await
        .expect("high-rank item should query")
        .is_some();
        assert!(!low_rank_exists);
        assert!(high_rank_exists);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_deep_public_feed_leaves_room_for_context_titles() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_context_title_reserve_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let items = |run_id: &str, first_target: i64, count: i64| {
            (0..count)
                .map(|index| {
                    let mut item = discovery_prune_item(run_id, now);
                    item.id = format!("{run_id}-item-{index}");
                    item.target_key = format!("tmdb:movie:{}", first_target + index);
                    item.display_title = format!("{run_id} {index}");
                    item.sort_title = Some(item.display_title.clone());
                    item.rank_score = Some(index as f64);
                    item
                })
                .collect::<Vec<_>>()
        };

        let public_run_id = "public-deep";
        let mut public_items = items(public_run_id, 30_000, 500);
        for item in &mut public_items {
            item.base_generation_id = None;
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
        }
        store
            .commit_discovery_public_feed(&DiscoveryPublicFeedCommit {
                state: DiscoverySyncStateRecord {
                    last_public_feed_generation_id: Some(public_run_id.to_string()),
                    updated_at: now,
                    ..DiscoverySyncStateRecord::default()
                },
                run: discovery_prune_run(public_run_id, "public_feed", "complete", now),
                sections: Vec::new(),
                items: public_items,
            })
            .await
            .expect("public feed should commit");
        let context_run_id = "context-deep";
        store
            .commit_discovery_context_snapshot(&DiscoveryContextSnapshotCommit {
                state: DiscoverySyncStateRecord {
                    last_success_generation_id: Some(context_run_id.to_string()),
                    last_public_feed_generation_id: Some(public_run_id.to_string()),
                    updated_at: now,
                    ..DiscoverySyncStateRecord::default()
                },
                run: discovery_prune_run(context_run_id, "context_snapshot", "complete", now),
                submitted_subjects: Vec::new(),
                items: items(context_run_id, 40_000, 640),
                facets: Vec::new(),
                clear_pending_through_sequence: None,
            })
            .await
            .expect("context snapshot should commit");

        let counts = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT SUM(CASE WHEN run_id = {} THEN 1 ELSE 0 END) AS public_count,
                    SUM(CASE WHEN run_id = {} THEN 1 ELSE 0 END) AS context_count
             FROM discovery_items",
            &[
                SqlArg::Text(public_run_id.to_string()),
                SqlArg::Text(context_run_id.to_string()),
            ],
        )
        .await
        .expect("active counts should query")
        .expect("active counts should exist");
        assert_eq!(counts.i64("public_count").expect("public count"), 500);
        assert_eq!(
            counts.i64("context_count").expect("context count"),
            DISCOVERY_CONTEXT_TITLE_RESERVE as i64,
            "the best library titles stay beside a feed that nearly fills the limit"
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_commit_drops_child_rows_a_title_no_longer_has() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_stale_title_children_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let item = |run_id: &str, id: &str, target: u32, title: &str| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:{id}");
            item.source_run_kind = DiscoveryItemRunKind::PublicFeed.into();
            item.target_key = format!("tmdb:movie:{target}");
            item.display_title = title.to_string();
            item.sort_title = Some(title.to_string());
            item.facet_terms = vec!["movie".to_string()];
            item
        };
        let external_id = |source: &str, id: &str| DiscoveryExternalIdRecord {
            source: source.to_string(),
            kind: "movie".to_string(),
            id: id.to_string(),
            key: format!("{source}:movie:{id}"),
        };
        let source_tag = |name: &str, values: &[&str]| DiscoverySourceTagRecord {
            category: Some("genre".to_string()),
            name: Some(name.to_string()),
            values: values.iter().map(|value| value.to_string()).collect(),
        };
        let public_commit = |run_id: &str, context_run_id: &str, items| DiscoveryPublicFeedCommit {
            state: DiscoverySyncStateRecord {
                last_success_generation_id: Some(context_run_id.to_string()),
                last_public_feed_generation_id: Some(run_id.to_string()),
                updated_at: now,
                ..DiscoverySyncStateRecord::default()
            },
            run: discovery_prune_run(run_id, "public_feed", "complete", now),
            sections: Vec::new(),
            items,
        };

        // Ashgrove is also in the active context run, with its own chart signal.
        let mut context_ashgrove = item("context-one", "ashgrove", 51_003, "Ashgrove");
        context_ashgrove.source_run_kind = DiscoveryItemRunKind::ContextSnapshot.into();
        context_ashgrove.chart_signals = vec!["top_rated".to_string()];
        store
            .commit_discovery_context_snapshot(&DiscoveryContextSnapshotCommit {
                state: DiscoverySyncStateRecord {
                    last_success_generation_id: Some("context-one".to_string()),
                    updated_at: now,
                    ..DiscoverySyncStateRecord::default()
                },
                run: discovery_prune_run("context-one", "context_snapshot", "complete", now),
                submitted_subjects: Vec::new(),
                items: vec![context_ashgrove],
                facets: Vec::new(),
                clear_pending_through_sequence: None,
            })
            .await
            .expect("context snapshot should commit");

        let mut emberfall = item("public-one", "emberfall", 51_001, "Emberfall");
        emberfall.chart_signals = vec!["trending".to_string()];
        emberfall.status_tags = vec!["airing".to_string()];
        emberfall.sources = vec!["tmdb".to_string()];
        emberfall.studio_slug = Some("emberfall-studio".to_string());
        emberfall.person_ids = vec![51_001];
        emberfall.context_terms = vec!["slow-burn".to_string()];
        emberfall.external_ids = vec![external_id("tmdb", "51001"), external_id("imdb", "tt51001")];
        emberfall.source_tags = vec![source_tag("Drama", &["drama", "slow-burn"])];
        let mut cinderwake = item("public-one", "cinderwake", 51_002, "Cinderwake");
        cinderwake.chart_signals = vec!["trending".to_string()];
        cinderwake.studio_slug = Some("cinderwake-studio".to_string());
        cinderwake.external_ids = vec![external_id("imdb", "tt51002")];
        let mut ashgrove = item("public-one", "ashgrove", 51_003, "Ashgrove");
        ashgrove.chart_signals = vec!["trending".to_string()];
        let mut duskmere = item("public-one", "duskmere", 51_004, "Duskmere");
        duskmere.chart_signals = vec!["new_release".to_string()];
        let mut brindlemoor = item("public-one", "brindlemoor", 51_005, "Brindlemoor");
        brindlemoor.chart_signals = vec!["trending".to_string()];
        brindlemoor.status_tags = vec!["airing".to_string()];
        store
            .commit_discovery_public_feed(&public_commit(
                "public-one",
                "context-one",
                vec![
                    emberfall.clone(),
                    cinderwake.clone(),
                    ashgrove.clone(),
                    duskmere.clone(),
                    brindlemoor.clone(),
                ],
            ))
            .await
            .expect("first public feed should commit");
        // Brindlemoor is also a library title's "more like this" pick.
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO titles (
                id, library_id, name, name_normalized, facet, root_folder_id, created_at
             )
             VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text("library-ashgrove".to_string()),
                SqlArg::Text("movie_default_library".to_string()),
                SqlArg::Text("Ashgrove".to_string()),
                SqlArg::Text("ashgrove".to_string()),
                SqlArg::Text("movie".to_string()),
                SqlArg::Text("canonical_root_for_movie_default_library".to_string()),
                SqlArg::Timestamp(now),
            ],
        )
        .await
        .expect("library title should insert");
        let mut brindlemoor_pick = brindlemoor.clone();
        brindlemoor_pick.id = "title:library-ashgrove:more_like_this:item:0".to_string();
        brindlemoor_pick.run_id = "title:library-ashgrove:more_like_this".to_string();
        brindlemoor_pick.base_generation_id = None;
        brindlemoor_pick.source_run_kind = DiscoveryItemRunKind::TitleMoreLikeThis.into();
        store
            .replace_title_more_like_this_items("library-ashgrove", "eng", &[brindlemoor_pick])
            .await
            .expect("more like this should store");

        // The next feed: Emberfall leaves the chart, loses its status tag, its
        // source, its IMDb id and a source tag value, and carries no studio,
        // people or context terms at all. Cinderwake moves studio. Duskmere
        // shows up twice with two other chart signals, and Ashgrove and
        // Brindlemoor leave the chart.
        let mut emberfall = item("public-two", "emberfall", 51_001, "Emberfall");
        emberfall.external_ids = vec![external_id("tmdb", "51001")];
        emberfall.source_tags = vec![source_tag("Drama", &["drama"])];
        let mut cinderwake_again = cinderwake.clone();
        cinderwake_again.id = "public-two:cinderwake".to_string();
        cinderwake_again.run_id = "public-two".to_string();
        cinderwake_again.base_generation_id = Some("public-two".to_string());
        cinderwake_again.studio_slug = Some("cinderwake-pictures".to_string());
        let ashgrove = item("public-two", "ashgrove", 51_003, "Ashgrove");
        let mut duskmere_trending = item("public-two", "duskmere-a", 51_004, "Duskmere");
        duskmere_trending.chart_signals = vec!["trending".to_string()];
        let mut duskmere_top_rated = item("public-two", "duskmere-b", 51_004, "Duskmere");
        duskmere_top_rated.chart_signals = vec!["top_rated".to_string()];
        duskmere_top_rated.sort_index = 1;
        let brindlemoor = item("public-two", "brindlemoor", 51_005, "Brindlemoor");
        store
            .commit_discovery_public_feed(&public_commit(
                "public-two",
                "context-one",
                vec![
                    emberfall,
                    cinderwake_again,
                    ashgrove,
                    duskmere_trending,
                    duskmere_top_rated,
                    brindlemoor,
                ],
            ))
            .await
            .expect("second public feed should commit");

        let terms = |target: &'static str, kind: &'static str| {
            let store = &store;
            async move {
                SqlRuntime::fetch_all(
                    store.datastore.read_exec(),
                    "SELECT t.term_value
                     FROM discovery_title_terms t
                     JOIN discovery_titles d ON d.id = t.discovery_title_id
                     WHERE d.target_key_norm = {} AND t.term_kind = {}
                     ORDER BY t.term_value",
                    &[
                        SqlArg::Text(target.to_string()),
                        SqlArg::Text(kind.to_string()),
                    ],
                )
                .await
                .expect("terms should load")
                .iter()
                .map(|row| row.text("term_value").expect("term value"))
                .collect::<Vec<_>>()
            }
        };
        let strings = |values: &[&str]| values.iter().map(|v| v.to_string()).collect::<Vec<_>>();

        // Emberfall no longer matches the chart, status or source filters.
        assert!(terms("tmdb:movie:51001", "chart_signal").await.is_empty());
        assert!(terms("tmdb:movie:51001", "status_tag").await.is_empty());
        assert!(terms("tmdb:movie:51001", "source").await.is_empty());
        // A feed that leaves studio, people and context terms out says
        // nothing about them, so they stay.
        assert_eq!(
            terms("tmdb:movie:51001", "studio").await,
            strings(&["emberfall-studio"])
        );
        assert_eq!(
            terms("tmdb:movie:51001", "person").await,
            strings(&["51001"])
        );
        assert_eq!(
            terms("tmdb:movie:51001", "context_term").await,
            strings(&["slow-burn"])
        );
        assert_eq!(
            terms("tmdb:movie:51001", "facet_term").await,
            strings(&["movie"])
        );
        assert_eq!(
            terms("tmdb:movie:51001", "source_tag_value").await,
            strings(&["drama"])
        );
        let emberfall_ids = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT e.source
             FROM discovery_title_external_ids e
             JOIN discovery_titles d ON d.id = e.discovery_title_id
             WHERE d.target_key_norm = 'tmdb:movie:51001'",
            &[],
        )
        .await
        .expect("external ids should load");
        assert_eq!(emberfall_ids.len(), 1);
        assert_eq!(emberfall_ids[0].text("source").expect("source"), "tmdb");
        let emberfall_tag_values = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT v.source_tag_value
             FROM discovery_title_source_tag_values v
             JOIN discovery_titles d ON d.id = v.discovery_title_id
             WHERE d.target_key_norm = 'tmdb:movie:51001'",
            &[],
        )
        .await
        .expect("source tag values should load");
        assert_eq!(emberfall_tag_values.len(), 1);
        let hydrated = store
            .list_discovery_items_for_generation("public-two")
            .await
            .expect("public items should hydrate");
        let hydrated_emberfall = hydrated
            .iter()
            .find(|item| item.target_key == "tmdb:movie:51001")
            .expect("Emberfall should hydrate");
        assert!(hydrated_emberfall.chart_signals.is_empty());
        assert_eq!(
            hydrated_emberfall.studio_slug.as_deref(),
            Some("emberfall-studio")
        );

        // A title given a different studio swaps it; its unchanged rows stay.
        assert_eq!(
            terms("tmdb:movie:51002", "chart_signal").await,
            strings(&["trending"])
        );
        assert_eq!(
            terms("tmdb:movie:51002", "studio").await,
            strings(&["cinderwake-pictures"])
        );
        // A title a "more like this" row also holds keeps every row.
        assert_eq!(
            terms("tmdb:movie:51005", "chart_signal").await,
            strings(&["trending"])
        );
        assert_eq!(
            terms("tmdb:movie:51005", "status_tag").await,
            strings(&["airing"])
        );
        // Every occurrence in one commit counts, and an old signal goes.
        assert_eq!(
            terms("tmdb:movie:51004", "chart_signal").await,
            strings(&["top_rated", "trending"])
        );
        // A title the active context run also holds keeps its rows.
        assert_eq!(
            terms("tmdb:movie:51003", "chart_signal").await,
            strings(&["top_rated", "trending"])
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_store_prunes_discovery_history_with_retention_guards() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_prune_store_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let active_snapshot_at = now - chrono::Duration::days(10);
        let old_at = now - chrono::Duration::days(60);

        for run in [
            discovery_prune_run(
                "snapshot-active",
                "context_snapshot",
                "complete",
                active_snapshot_at,
            ),
            discovery_prune_run("snapshot-newer", "context_snapshot", "complete", now),
            discovery_prune_run("snapshot-pruned", "context_snapshot", "complete", old_at),
            discovery_prune_run("public-active", "public_feed", "complete", old_at),
            discovery_prune_run(
                "incremental-attached",
                "context_incremental",
                "complete",
                old_at,
            ),
            discovery_prune_run("deferred-old", "context_incremental", "deferred", old_at),
            discovery_prune_run("failed-recent", "context_incremental", "failed", now),
            discovery_prune_run("superseded-recent", "public_feed", "superseded", now),
            discovery_prune_run("superseded-old", "public_feed", "superseded", old_at),
            discovery_prune_run("running-old", "context_snapshot", "running", old_at),
        ] {
            let mut run = run;
            if run.id == "incremental-attached" {
                run.base_generation_id = Some("snapshot-active".to_string());
            }
            store
                .upsert_discovery_sync_run(&run)
                .await
                .expect("run should upsert");
        }
        store
            .upsert_discovery_sync_state(&DiscoverySyncStateRecord {
                last_success_generation_id: Some("snapshot-active".to_string()),
                last_public_feed_generation_id: Some("public-active".to_string()),
                updated_at: now,
                ..DiscoverySyncStateRecord::default()
            })
            .await
            .expect("state should upsert");
        store
            .replace_discovery_items(
                "snapshot-pruned",
                &[discovery_prune_item("snapshot-pruned", old_at)],
            )
            .await
            .expect("item should insert for pruned run");

        let report = store
            .prune_discovery_history(
                DISCOVERY_DEFAULT_SCOPE_KEY,
                2,
                now - chrono::Duration::days(30),
            )
            .await
            .expect("discovery history should prune");
        assert_eq!(report.runs_deleted, 3);

        for id in [
            "snapshot-active",
            "snapshot-newer",
            "public-active",
            "incremental-attached",
            "failed-recent",
            "superseded-recent",
            "running-old",
        ] {
            assert!(
                store
                    .get_discovery_sync_run(id)
                    .await
                    .expect("run lookup should succeed")
                    .is_some(),
                "{id} should be retained"
            );
        }
        for id in ["snapshot-pruned", "deferred-old", "superseded-old"] {
            assert!(
                store
                    .get_discovery_sync_run(id)
                    .await
                    .expect("run lookup should succeed")
                    .is_none(),
                "{id} should be pruned"
            );
        }
        let item_count = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT COUNT(*) AS count FROM discovery_items WHERE run_id = {}",
            &[SqlArg::Text("snapshot-pruned".to_string())],
        )
        .await
        .expect("item count should query")
        .expect("item count should return")
        .i64("count")
        .expect("item count should parse");
        assert_eq!(item_count, 0);

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn discovery_home_hydration_reads_terms_only_for_selected_candidates() {
        const CANDIDATE_COUNT: usize = 128;
        const SELECTED_COUNT: usize = 3;
        const TERMS_PER_TITLE: usize = 64;
        const TITLE_TERM_ROWS_PER_TITLE: usize = TERMS_PER_TITLE + 1; // authoritative media_kind

        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_home_selected_hydration_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-selected-home-hydration";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut all_candidates = Vec::with_capacity(CANDIDATE_COUNT);
        for index in 0..CANDIDATE_COUNT {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:item:{index}");
            item.target_key = format!("tmdb:movie:{}", 10_000 + index);
            item.display_title = format!("Candidate {index}");
            item.sort_title = Some(item.display_title.clone());
            item.sort_index = index as i32;
            item.context_terms = Vec::from_fn(TERMS_PER_TITLE, |term_index| {
                format!("term-{index}-{term_index}")
            });
            all_candidates.push(item);
        }
        store
            .replace_discovery_items(run_id, &all_candidates)
            .await
            .expect("candidates should upsert");

        let mut selected_candidates = Vec::with_capacity(SELECTED_COUNT);
        for mut item in all_candidates.into_iter().take(SELECTED_COUNT) {
            let discovery_title_id: String =
                sqlx::query_scalar("SELECT discovery_title_id FROM discovery_items WHERE id = ?")
                    .bind(&item.id)
                    .fetch_one(&services.pool)
                    .await
                    .expect("selected candidate title should resolve");
            item.context_terms.clear();
            selected_candidates.push(DiscoveryHomeCandidate {
                item,
                discovery_title_id,
                matched_subjects: Vec::new(),
                affinity_terms: Vec::new(),
                relation_kinds: Vec::new(),
                relation_subtypes: Vec::new(),
                release_states: Vec::new(),
                programme_types: Vec::new(),
                has_hero_backdrop: false,
                rating_source_count: 0,
                best_external_rating: None,
                best_external_rating_votes: 0,
            });
        }

        let counts = hydrate_discovery_home_candidates_with_counts(
            &store.datastore,
            &mut selected_candidates,
        )
        .await
        .expect("selected candidates should hydrate");

        assert_eq!(
            counts.title_term_rows,
            SELECTED_COUNT * TITLE_TERM_ROWS_PER_TITLE
        );
        assert!(
            selected_candidates
                .iter()
                .all(|candidate| candidate.item.context_terms.len() == TERMS_PER_TITLE)
        );

        let _ = std::fs::remove_file(db);
    }

    #[test]
    fn a_subject_link_type_survives_its_stored_code() {
        for (link_type, stored) in [
            (DiscoverySubjectLinkType::Matched, "matched"),
            (DiscoverySubjectLinkType::Change, "change"),
            (DiscoverySubjectLinkType::Removed, "removed"),
        ] {
            assert_eq!(link_type.as_stored(), stored);
            assert_eq!(
                DiscoverySubjectLinkType::from_stored(stored),
                Some(link_type)
            );
        }
        assert_eq!(DiscoverySubjectLinkType::from_stored("retired"), None);
    }

    #[tokio::test]
    async fn an_incremental_answer_keeps_the_closeness_it_did_not_measure() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_closeness_{}.db",
            uuid::Uuid::new_v4()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let state = DiscoverySyncStateRecord {
            last_success_generation_id: Some("base".to_string()),
            updated_at: now,
            ..DiscoverySyncStateRecord::default()
        };
        let subjects = |subjects: &[(&str, Option<f64>)]| {
            subjects
                .iter()
                .map(|(key, closeness)| DiscoveryMatchedSubject {
                    key: (*key).to_string(),
                    closeness: *closeness,
                })
                .collect::<Vec<_>>()
        };
        let item = |run_id: &str, target_key: &str, matched: &[(&str, Option<f64>)]| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:{target_key}");
            item.base_generation_id = Some("base".to_string());
            item.target_key = target_key.to_string();
            item.matched_subjects = subjects(matched);
            item
        };
        store
            .commit_discovery_context_snapshot(&DiscoveryContextSnapshotCommit {
                state: state.clone(),
                run: discovery_prune_run("base", "context_snapshot", "complete", now),
                submitted_subjects: Vec::new(),
                items: vec![
                    item(
                        "base",
                        "tmdb:movie:604",
                        &[
                            ("kept", Some(0.75)),
                            ("replaced", Some(0.5)),
                            ("gone", Some(0.9)),
                            ("never", None),
                        ],
                    ),
                    item("base", "tmdb:movie:605", &[("kept", None)]),
                ],
                facets: Vec::new(),
                clear_pending_through_sequence: None,
            })
            .await
            .expect("snapshot should commit");

        // The second answer supersedes the first, so a kept value has to have
        // been stored with the first to survive it.
        for (run_id, replaced) in [("first", Some(0.25)), ("second", None)] {
            let mut run = discovery_prune_run(run_id, "context_incremental", "complete", now);
            run.base_generation_id = Some("base".to_string());
            store
                .commit_discovery_context_incremental(&DiscoveryContextIncrementalCommit {
                    state: state.clone(),
                    run,
                    items: vec![
                        item(
                            run_id,
                            "tmdb:movie:604",
                            &[
                                ("added", None),
                                ("kept", None),
                                ("replaced", replaced),
                                ("never", None),
                            ],
                        ),
                        item(run_id, "tmdb:movie:605", &[("kept", None)]),
                    ],
                    tombstone_target_keys: vec![
                        "tmdb:movie:604".to_string(),
                        "tmdb:movie:605".to_string(),
                    ],
                    clear_pending_through_sequence: None,
                })
                .await
                .expect("incremental answer should commit");

            // A link type this version does not know is left out, not an error.
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO discovery_item_subject_links
                     (item_id, run_id, link_type, subject_key, sort_index)
                 VALUES ({}, {}, 'retired', 'unknown', 0)",
                &[
                    SqlArg::Text(format!("{run_id}:tmdb:movie:604")),
                    SqlArg::Text(run_id.to_string()),
                ],
            )
            .await
            .expect("a link of an unknown type should insert");

            let stored = store
                .list_discovery_items_for_generation("base")
                .await
                .expect("items should list");
            let matched = |target_key: &str| {
                stored
                    .iter()
                    .find(|item| item.id == format!("{run_id}:{target_key}"))
                    .expect("the answer's item should be stored")
                    .matched_subjects
                    .clone()
            };
            assert_eq!(
                matched("tmdb:movie:604"),
                subjects(&[
                    ("added", None),
                    ("kept", Some(0.75)),
                    ("replaced", Some(0.25)),
                    ("never", None),
                ]),
                "{run_id}"
            );
            assert_eq!(
                matched("tmdb:movie:605"),
                subjects(&[("kept", None)]),
                "another item's closeness to the same title says nothing about this one"
            );
        }

        let plan = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            &format!(
                "EXPLAIN QUERY PLAN {}",
                CURRENT_MEASURED_MATCHES_SQL.replace("{ids}", &placeholders(2))
            ),
            &[
                DiscoverySubjectLinkType::Matched.sql_arg(),
                SqlArg::Text("base".to_string()),
                SqlArg::Text("title-1".to_string()),
                SqlArg::Text("title-2".to_string()),
            ],
        )
        .await
        .expect("query plan")
        .iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect::<Vec<_>>();
        assert!(
            plan.iter().all(|step| !step.starts_with("SCAN")),
            "every table is reached through an index: {plan:?}"
        );
        drop(store);
        drop(services);
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_personalized_home_candidates_load_selection_signals() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_personalized_home_candidates_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-personalized-home-candidates";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut item = discovery_prune_item(run_id, now);
        item.id = format!("{run_id}:readable");
        item.target_key = "tmdb:movie:10".to_string();
        item.poster_url = Some("https://example.com/poster.jpg".to_string());
        item.facet_terms = vec!["canonical:genre:drama".to_string()];
        item.relation_types = vec!["sequel".to_string(), "co_watch".to_string()];
        item.status_tags = vec!["Ended".to_string(), "a new status".to_string()];
        let matched_subjects = vec![
            DiscoveryMatchedSubject::unmeasured("tmdb:movie:30"),
            DiscoveryMatchedSubject {
                key: "tmdb:movie:20".to_string(),
                closeness: Some(0.625),
            },
        ];
        item.matched_subjects = matched_subjects.clone();
        item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
            subject_key: "tmdb:movie:10".to_string(),
            title_id: Some("library-title-10".to_string()),
            library_id: Some("movie-library".to_string()),
        }];
        store
            .replace_discovery_items(run_id, &[item])
            .await
            .expect("item should upsert");

        let candidates = fetch_personalized_home_candidates(
            &store.datastore,
            run_id,
            &["movie-library".to_string()],
            &["movie".to_string()],
            true,
            false,
            &[],
            &DiscoveryHomeFilters::default(),
            None,
            18,
        )
        .await
        .expect("personalized home candidates should load");

        assert_eq!(candidates.len(), 1);
        assert_eq!(
            candidates[0].affinity_terms,
            vec!["canonical:genre:drama".to_string()]
        );
        assert_eq!(candidates[0].matched_subjects, matched_subjects);

        assert_eq!(
            candidates[0].relation_kinds,
            vec![
                DiscoveryRelationKind::Sequel,
                DiscoveryRelationKind::Unknown
            ]
        );
        assert_eq!(
            candidates[0].release_states,
            vec![DiscoveryReleaseState::Ended]
        );
        // One index range per title and term kind, not a scan of the terms.
        for sql in [
            HOME_CANDIDATE_SELECTION_TERMS_SQL.to_string(),
            home_candidate_fact_terms_sql(),
        ] {
            let plan = SqlRuntime::fetch_all(
                store.datastore.read_exec(),
                &format!("EXPLAIN QUERY PLAN {}", sql.replace("{}", "{}, {}")),
                &[
                    SqlArg::Text("title-1".to_string()),
                    SqlArg::Text("title-2".to_string()),
                ],
            )
            .await
            .expect("query plan")
            .iter()
            .map(|row| row.text("detail").expect("plan detail"))
            .collect::<Vec<_>>();
            assert!(
                plan.iter()
                    .any(|step| step.contains("(discovery_title_id=? AND term_kind=?")),
                "{plan:?}"
            );
        }

        let excluded = ["tmdb:movie:10".to_string()];
        let candidates = fetch_personalized_home_candidates(
            &store.datastore,
            run_id,
            &["movie-library".to_string()],
            &["movie".to_string()],
            true,
            false,
            &excluded,
            &DiscoveryHomeFilters::default(),
            None,
            18,
        )
        .await
        .expect("personalized home candidates should load");
        assert!(candidates.is_empty(), "an excluded title is not read");
        for (excluded, expected) in [(&[][..], 1), (&excluded[..], 0)] {
            let catalog = store
                .list_catalog_personalized_discovery_items(
                    run_id,
                    &["movie-library".to_string()],
                    excluded,
                    "movie",
                    true,
                    false,
                    18,
                )
                .await
                .expect("catalog candidates should load");
            assert_eq!(catalog.total_count, expected);
        }

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_complete_collection_needs_a_collection_a_readable_title_shares() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_complete_collection_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-complete-collection";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let provenance = |subject: &str, library: &str| DiscoveryItemLibraryProvenanceRecord {
            subject_key: format!("tmdb:movie:{subject}"),
            title_id: Some(format!("library-title-{subject}")),
            library_id: Some(library.to_string()),
        };
        let film = |id: usize, subtypes: &[&str], found_through: &[(&str, &str)]| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:{id}");
            item.target_key = format!("tmdb:movie:{id}");
            item.poster_url = Some("https://example.com/poster.jpg".to_string());
            item.relation_subtypes = subtypes.iter().map(|value| value.to_string()).collect();
            item.library_provenance = found_through
                .iter()
                .map(|(subject, library)| provenance(subject, library))
                .collect();
            item
        };
        let mut own_collection_only = film(103, &[], &[("1", "movies")]);
        own_collection_only.tmdb_collection_id = Some("77".to_string());
        let mut named_collection = film(104, &["franchise"], &[("1", "movies")]);
        named_collection.relation_types = vec!["collection".to_string()];
        store
            .replace_discovery_items(
                run_id,
                &[
                    film(101, &["collection:tmdb:77"], &[("1", "movies")]),
                    // The collection may be the unreadable title's.
                    film(
                        102,
                        &["collection:tmdb:77"],
                        &[("1", "movies"), ("2", "private")],
                    ),
                    own_collection_only,
                    named_collection,
                    // One title in both libraries is a readable title.
                    film(
                        105,
                        &["collection:tmdb:77"],
                        &[("1", "movies"), ("1", "private")],
                    ),
                ],
            )
            .await
            .expect("items should upsert");

        let listed = async |readable: &[&str]| {
            let readable = readable.iter().map(|id| id.to_string()).collect::<Vec<_>>();
            let mut keys = store
                .list_personalized_complete_collection_items(
                    run_id,
                    &readable,
                    &["movie".to_string()],
                    true,
                    &[],
                    &DiscoveryHomeFilters::default(),
                    18,
                )
                .await
                .expect("collection candidates should load")
                .into_iter()
                .map(|candidate| {
                    assert_eq!(
                        candidate.relation_subtypes,
                        [DiscoveryRelationSubtype::SharedTmdbCollection(
                            "77".to_string()
                        )]
                    );
                    candidate.item.target_key
                })
                .collect::<Vec<_>>();
            keys.sort();
            keys
        };
        assert_eq!(
            listed(&["movies"]).await,
            ["tmdb:movie:101", "tmdb:movie:105"]
        );
        assert_eq!(
            listed(&["movies", "private"]).await,
            ["tmdb:movie:101", "tmdb:movie:102", "tmdb:movie:105"]
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_personalized_facets_use_only_readable_library_items() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_personalized_facets_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-personalized-facets";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        let mut readable_item = discovery_prune_item(run_id, now);
        readable_item.id = format!("{run_id}:readable");
        readable_item.target_key = "tmdb:movie:10".to_string();
        readable_item.facet_terms = vec!["canonical:genre:drama".to_string()];
        readable_item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
            subject_key: "tmdb:movie:10".to_string(),
            title_id: Some("library-title-10".to_string()),
            library_id: Some("movie-library".to_string()),
        }];

        let mut unreadable_item = discovery_prune_item(run_id, now);
        unreadable_item.id = format!("{run_id}:unreadable");
        unreadable_item.target_key = "tmdb:movie:11".to_string();
        unreadable_item.facet_terms = vec!["canonical:genre:comedy".to_string()];
        unreadable_item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
            subject_key: "tmdb:movie:11".to_string(),
            title_id: Some("library-title-11".to_string()),
            library_id: Some("other-library".to_string()),
        }];

        store
            .replace_discovery_items(run_id, &[readable_item, unreadable_item])
            .await
            .expect("items should upsert");

        let facets = fetch_personalized_facets(
            &store.datastore,
            run_id,
            &["movie-library".to_string()],
            &["movie".to_string()],
            true,
            false,
        )
        .await
        .expect("facets should load");

        assert_eq!(facets.len(), 1);
        assert_eq!(facets[0].facet_name, "genre");
        assert_eq!(facets[0].facet_value, "Drama");
        assert_eq!(facets[0].local_count, Some(1));

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_personalized_home_candidates_order_by_recommendation_then_rank() {
        // The pool is loaded in relevance order, so the composer's own ordering
        // starts from SMG's blended score rather than from a single strong edge.
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_personalized_home_order_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-personalized-home-order";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");

        // (target, recommendation_score, rank_score, sort_index)
        let rows: [(&str, Option<f64>, Option<f64>, i32); 8] = [
            ("tmdb:movie:1", Some(0.10), Some(90.0), 0),
            ("tmdb:movie:2", Some(0.90), Some(1.0), 4),
            ("tmdb:movie:3", Some(0.50), Some(2.0), 3),
            ("tmdb:movie:4", Some(0.50), Some(9.0), 2),
            ("tmdb:movie:5", None, Some(50.0), 1),
            ("tmdb:movie:7", Some(0.50), Some(9.0), 1),
            ("tmdb:movie:6", Some(0.50), Some(9.0), 1),
            ("tmdb:movie:8", None, None, 0),
        ];
        let items = rows
            .iter()
            .map(|(target, recommendation, rank, sort_index)| {
                let mut item = discovery_prune_item(run_id, now);
                item.id = format!("{run_id}:{target}");
                item.target_key = (*target).to_string();
                item.sort_index = *sort_index;
                item.poster_url = Some("https://example.com/poster.jpg".to_string());
                item.recommendation_score = *recommendation;
                item.rank_score = *rank;
                item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                    subject_key: (*target).to_string(),
                    title_id: Some(format!("library-{target}")),
                    library_id: Some("movie-library".to_string()),
                }];
                item
            })
            .collect::<Vec<_>>();
        store
            .replace_discovery_items(run_id, &items)
            .await
            .expect("items should upsert");

        let candidates = fetch_personalized_home_candidates(
            &store.datastore,
            run_id,
            &["movie-library".to_string()],
            &["movie".to_string()],
            true,
            false,
            &[],
            &DiscoveryHomeFilters::default(),
            None,
            18,
        )
        .await
        .expect("personalized home candidates should load");

        assert_eq!(
            candidates
                .iter()
                .map(|candidate| candidate.item.target_key.as_str())
                .collect::<Vec<_>>(),
            vec![
                "tmdb:movie:2",
                "tmdb:movie:6",
                "tmdb:movie:7",
                "tmdb:movie:4",
                "tmdb:movie:3",
                "tmdb:movie:1",
                "tmdb:movie:5",
                "tmdb:movie:8",
            ],
            "relevance leads, rank_score breaks ties, sort_index breaks those, \
             and a missing recommendation score sorts last"
        );
        assert_eq!(candidates[0].item.recommendation_score, Some(0.90));

        let (sql, args) = personalized_home_candidates_query(
            &store.datastore,
            run_id,
            &["movie-library".to_string()],
            &["movie".to_string()],
            true,
            false,
            &[],
            &DiscoveryHomeFilters::default(),
            None,
            18,
        );
        let plan = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await
        .expect("personalized query plan should load")
        .into_iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect::<Vec<_>>();
        assert!(
            plan.iter()
                .any(|detail| detail.contains("idx_discovery_items_generation_relevance")),
            "the application query must use the null-safe generation index: {plan:?}"
        );
        assert!(
            !plan
                .iter()
                .any(|detail| detail == "USE TEMP B-TREE FOR ORDER BY"),
            "only the final title-key tie-breaker may need sorting: {plan:?}"
        );

        let _ = std::fs::remove_file(db);
    }

    async fn discovery_item_column_names(pool: &sqlx::SqlitePool) -> Vec<String> {
        sqlx::query_scalar("SELECT name FROM pragma_table_info('discovery_items')")
            .fetch_all(pool)
            .await
            .expect("discovery_items columns should load")
    }

    #[tokio::test]
    async fn sqlite_relevance_score_migration_applies_to_fresh_and_existing_databases() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_relevance_migration_{}.db",
            Utc::now().timestamp_micros()
        ));

        // Fresh install: the columns and the relevance index are simply there.
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let columns = discovery_item_column_names(&services.pool).await;
        assert!(
            columns
                .iter()
                .any(|column| column == "recommendation_score")
        );
        assert!(columns.iter().any(|column| column == "base_rank"));
        let index: Option<String> = sqlx::query_scalar(
            "SELECT name FROM sqlite_master
              WHERE type = 'index'
                AND name = 'idx_discovery_items_generation_recommendation'",
        )
        .fetch_optional(&services.pool)
        .await
        .expect("index lookup should succeed");
        assert_eq!(
            index.as_deref(),
            Some("idx_discovery_items_generation_recommendation")
        );

        // Existing install: rewind to the pre-0238 shape and reopen. The
        // migration has to be additive enough to run against a populated table.
        sqlx::query(
            "INSERT INTO discovery_sync_runs (id, kind, status, started_at, created_at, updated_at)
             VALUES ('legacy-run', 'context_snapshot', 'complete', datetime('now'), \
                     datetime('now'), datetime('now'))",
        )
        .execute(&services.pool)
        .await
        .ok();
        sqlx::query("DROP INDEX IF EXISTS idx_discovery_items_generation_recommendation")
            .execute(&services.pool)
            .await
            .expect("index drop should succeed");
        // Migration 0276 also indexes recommendation_score. Rewind that
        // dependent index before restoring the pre-0238 column layout.
        sqlx::query("DROP INDEX IF EXISTS idx_discovery_items_generation_relevance")
            .execute(&services.pool)
            .await
            .expect("dependent index drop should succeed");
        for statement in [
            "ALTER TABLE discovery_items DROP COLUMN recommendation_score",
            "ALTER TABLE discovery_items DROP COLUMN base_rank",
        ] {
            sqlx::query(statement)
                .execute(&services.pool)
                .await
                .expect("column drop should succeed");
        }
        sqlx::query("DELETE FROM _sqlx_migrations WHERE version IN (238, 276)")
            .execute(&services.pool)
            .await
            .expect("ledger rewind should succeed");
        let columns = discovery_item_column_names(&services.pool).await;
        assert!(
            !columns
                .iter()
                .any(|column| column == "recommendation_score")
        );
        drop(services);

        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should re-migrate an existing database");
        let columns = discovery_item_column_names(&services.pool).await;
        assert!(
            columns
                .iter()
                .any(|column| column == "recommendation_score")
                && columns.iter().any(|column| column == "base_rank"),
            "0238 must restore both columns on an existing database: {columns:?}"
        );
        let restored_indexes: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'index' AND name IN \
             ('idx_discovery_items_generation_recommendation', \
              'idx_discovery_items_generation_relevance')",
        )
        .fetch_one(&services.pool)
        .await
        .expect("restored index lookup should succeed");
        assert_eq!(
            restored_indexes, 2,
            "both dependent indexes must be restored"
        );

        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_discovery_browse_pages_the_combined_pool_without_recommendation_gates() {
        let db = std::env::temp_dir().join(format!("scryer_browse_{}.db", uuid::Uuid::new_v4()));
        let services = SqliteServices::new(db.to_string_lossy()).await.unwrap();
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        for (run, kind) in [
            ("browse-context", "context_snapshot"),
            ("browse-public", "public_feed"),
        ] {
            store
                .upsert_discovery_sync_run(&discovery_prune_run(run, kind, "complete", now))
                .await
                .unwrap();
            let indices = if run == "browse-context" {
                0..1105
            } else {
                1100..1110
            };
            let items = indices
                .map(|index| {
                    let mut item = discovery_prune_item(run, now);
                    item.id = format!("{run}-{index}");
                    item.target_key = format!("tmdb:movie:{index}");
                    item.display_title = format!("Browse {index:04}");
                    item.sort_title = Some(item.display_title.clone());
                    item.source_run_kind = StoredDiscoveryItemRunKind::parse(kind);
                    item.resolved = true;
                    item.canonical_tags = canonical_genre_tags(&["Drama"]);
                    if index % 2 == 0 {
                        let mut theme = canonical_genre_tags(&["Heist"]).remove(0);
                        theme.key = "canonical:theme:heist".into();
                        theme.category = "theme".into();
                        item.canonical_tags.push(theme);
                    }
                    // Membership must not depend on confidence, provenance of the
                    // genre, ratings, matched subjects, or recommendation strength.
                    for tag in &mut item.canonical_tags {
                        tag.confidence = None;
                        tag.sources.clear();
                    }
                    item.rank_score = None;
                    item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                        subject_key: "tmdb:movie:seed".into(),
                        title_id: None,
                        library_id: Some("browse-library".into()),
                    }];
                    item
                })
                .collect::<Vec<_>>();
            store.replace_discovery_items(run, &items).await.unwrap();
        }
        let mut query = DiscoveryItemsStorageQuery {
            context_run_id: Some("browse-context".into()),
            public_run_id: Some("browse-public".into()),
            readable_library_ids: vec!["browse-library".into()],
            allowed_media_kinds: vec!["movie".into()],
            browse_label: Some(("genre".into(), "drama".into())),
            limit: 73,
            sort: Some(scryer_application::DiscoverySectionSort::Title),
            ..Default::default()
        };
        let mut keys = Vec::new();
        loop {
            let page = store.query_discovery_items(&query).await.unwrap();
            assert_eq!(page.total_count, 1110);
            if page.items.is_empty() {
                break;
            }
            query.offset += page.items.len();
            keys.extend(page.items.into_iter().map(|item| item.target_key));
        }
        assert_eq!(keys.len(), 1110);
        assert_eq!(keys.iter().collect::<HashSet<_>>().len(), 1110);
        assert_eq!(keys[0], "tmdb:movie:0");
        query.offset = 0;
        let counts = store
            .count_discovery_browse_labels(
                &query,
                &[
                    ("genre".into(), "drama".into()),
                    ("genre".into(), "comedy".into()),
                ],
            )
            .await
            .unwrap();
        assert_eq!(counts, vec![1110, 0]);
        query.home_filters.genre_tag_keys = vec![
            "canonical:genre:comedy".into(),
            "canonical:genre:drama".into(),
        ];
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            1110,
            "genres are ORed"
        );
        query.home_filters.theme_tag_keys = vec!["canonical:theme:heist".into()];
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            555,
            "genre and theme filters intersect without affinity evidence"
        );
        query.home_filters = DiscoveryHomeFilters::default();
        let options = store
            .list_discovery_home_filter_options(
                Some("browse-public"),
                None,
                &[],
                &["movie".into()],
                false,
                false,
            )
            .await
            .unwrap();
        assert_eq!(
            options.genres.len(),
            1,
            "public pool tags do not require placement in a recommendation section"
        );
        assert_eq!(options.themes.len(), 1);
        for sort in [
            scryer_application::DiscoverySectionSort::Relevance,
            scryer_application::DiscoverySectionSort::Popularity,
            scryer_application::DiscoverySectionSort::Rating,
            scryer_application::DiscoverySectionSort::ReleaseDate,
            scryer_application::DiscoverySectionSort::Title,
        ] {
            query.sort = Some(sort);
            let first = store.query_discovery_items(&query).await.unwrap();
            let repeated = store.query_discovery_items(&query).await.unwrap();
            assert_eq!(first.total_count, 1110);
            assert_eq!(
                first.items.iter().map(|i| &i.id).collect::<Vec<_>>(),
                repeated.items.iter().map(|i| &i.id).collect::<Vec<_>>()
            );
            let uncounted = store.query_discovery_items_uncounted(&query).await.unwrap();
            assert_eq!(
                uncounted, first.items,
                "uncounted page matches the counted page"
            );
            let identity_keys = store
                .query_discovery_item_identity_keys(&query)
                .await
                .unwrap();
            assert_eq!(
                identity_keys,
                first
                    .items
                    .iter()
                    .map(|item| item.target_key.clone())
                    .collect::<Vec<_>>(),
                "identity keys follow the counted page's order"
            );
        }
        query.excluded_identity_keys = vec!["tmdb:movie:0".into()];
        query.requested_keys = vec!["movie:tmdb:1".into()];
        let page = store.query_discovery_items(&query).await.unwrap();
        assert_eq!(page.total_count, 1108);
        assert_eq!(page.items[0].target_key, "tmdb:movie:2");
        query.home_filters.genre_tag_keys = vec!["canonical:genre:comedy".into()];
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            0,
            "named label and sidebar must intersect"
        );
        query.home_filters = DiscoveryHomeFilters::default();
        query.readable_library_ids.clear();
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            10,
            "unreadable personalized rows stay private"
        );
        query.context_run_id = None;
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            10,
            "public-only browsing works"
        );
        query.allowed_media_kinds = vec!["series".into()];
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            0
        );
        query.context_run_id = Some("browse-context".into());
        query.readable_library_ids = vec!["browse-library".into()];
        query.allowed_media_kinds = vec!["movie".into()];
        query.excluded_identity_keys.clear();
        query.requested_keys.clear();
        sqlx::query(
            "UPDATE discovery_items SET owned_in_input = TRUE WHERE id = 'browse-context-0'",
        )
        .execute(&services.pool)
        .await
        .unwrap();
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            1109
        );
        query.filters.include_owned = true;
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            1110
        );
        sqlx::query(
            "UPDATE discovery_titles SET resolved = FALSE WHERE target_key = 'tmdb:movie:0'",
        )
        .execute(&services.pool)
        .await
        .unwrap();
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            1109
        );
        query.filters.include_unresolved = true;
        assert_eq!(
            store
                .query_discovery_items(&query)
                .await
                .unwrap()
                .total_count,
            1110
        );
        drop(store);
        drop(services);
        std::fs::remove_file(db).unwrap();
    }

    /// The label count as one OR join, kept to prove the split join counts
    /// the same items per label.
    async fn joined_reference_browse_label_counts(
        store: &DiscoveryStore,
        query: &DiscoveryItemsStorageQuery,
        labels: &[(String, String)],
    ) -> Vec<i64> {
        let mut sql = build_discovery_items_sql(&store.datastore, query).expect("pool sql");
        let mut label_rows = Vec::new();
        for (index, (kind, label)) in labels.iter().enumerate() {
            for value in canonical_facet_filter_values(kind, std::slice::from_ref(label)) {
                label_rows.push("(CAST({} AS BIGINT), CAST({} AS TEXT), CAST({} AS TEXT))");
                sql.args.push(SqlArg::I64(index as i64));
                sql.args
                    .push(SqlArg::Text(kind.trim().to_ascii_lowercase()));
                sql.args.push(SqlArg::Text(value));
            }
        }
        let statement = format!(
            "{}, requested_labels(label_index, category, value) AS (VALUES {})
             SELECT labels.label_index, COUNT(DISTINCT i.id) AS item_count
             FROM deduped i
             JOIN discovery_title_metadata_tags tag ON tag.discovery_title_id = i.discovery_title_id
             JOIN requested_labels labels ON labels.category = LOWER(tag.category)
                 AND (labels.value = LOWER(tag.tag_key) OR labels.value = LOWER(tag.name))
             WHERE i.identity_rank = 1
             GROUP BY labels.label_index",
            sql.cte_sql,
            label_rows.join(", ")
        );
        let rows = SqlRuntime::fetch_all(store.datastore.read_exec(), &statement, &sql.args)
            .await
            .expect("reference label counts");
        let mut counts = vec![0; labels.len()];
        for row in rows {
            counts[row.i64("label_index").unwrap() as usize] = row.i64("item_count").unwrap();
        }
        counts
    }

    #[tokio::test]
    async fn sqlite_browse_label_counts_match_the_joined_count() {
        let db =
            std::env::temp_dir().join(format!("scryer_label_count_{}.db", uuid::Uuid::new_v4()));
        let services = SqliteServices::new(db.to_string_lossy()).await.unwrap();
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let tag = |key: &str, category: &str, name: &str| {
            let mut tag = canonical_genre_tags(&[name]).remove(0);
            tag.key = key.to_string();
            tag.category = category.to_string();
            tag
        };
        for (run, kind, keys) in [
            (
                "labels-context",
                "context_snapshot",
                vec![
                    "tmdb:movie:1",
                    "tmdb:movie:2",
                    "tmdb:movie:3",
                    "tmdb:movie:4",
                    "tmdb:movie:5",
                ],
            ),
            (
                "labels-public",
                "public_feed",
                vec![
                    "tmdb:movie:2",
                    "TMDB:Movie:3",
                    "tmdb:movie:6",
                    "tmdb:movie:7",
                ],
            ),
        ] {
            store
                .upsert_discovery_sync_run(&discovery_prune_run(run, kind, "complete", now))
                .await
                .unwrap();
            let items = keys
                .into_iter()
                .enumerate()
                .map(|(index, key)| {
                    let mut item = discovery_prune_item(run, now);
                    item.id = format!("{run}-{index}");
                    item.target_key = key.to_string();
                    item.display_title = format!("Cinderwake {index:02}");
                    item.sort_title = Some(item.display_title.clone());
                    item.source_run_kind = StoredDiscoveryItemRunKind::parse(kind);
                    item.resolved = true;
                    item.rank_score = Some(index as f64);
                    item.canonical_tags = match index % 5 {
                        // Key and name both match: counted once.
                        0 => vec![tag("canonical:genre:drama", "Genre", "DRAMA")],
                        // Only the name matches.
                        1 => vec![
                            tag("custom:genre:x", "genre", "Drama"),
                            tag("canonical:theme:heist", "THEME", "Heist"),
                        ],
                        // Two tags match the same label, and one matches by key only.
                        2 => vec![
                            tag("canonical:genre:drama", "genre", "Stage"),
                            tag("custom:genre:y", "genre", "drama"),
                            tag("canonical:genre:comedy", "genre", "Comedy"),
                        ],
                        // Right value, wrong category.
                        3 => vec![tag("canonical:theme:drama", "theme", "Drama")],
                        _ => Vec::new(),
                    };
                    item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                        subject_key: "tmdb:movie:seed".into(),
                        title_id: None,
                        library_id: Some("labels-library".into()),
                    }];
                    item
                })
                .collect::<Vec<_>>();
            store.replace_discovery_items(run, &items).await.unwrap();
        }
        let labels: Vec<(String, String)> = vec![
            ("genre".into(), "drama".into()),
            ("genre".into(), "DRAMA".into()),
            ("genre".into(), "comedy".into()),
            ("theme".into(), "heist".into()),
            ("theme".into(), "drama".into()),
            ("genre".into(), "missing".into()),
        ];
        let base = DiscoveryItemsStorageQuery {
            context_run_id: Some("labels-context".into()),
            public_run_id: Some("labels-public".into()),
            readable_library_ids: vec!["labels-library".into()],
            allowed_media_kinds: vec!["movie".into()],
            limit: 1000,
            ..Default::default()
        };
        let mut queries = vec![base.clone()];
        let mut with_label = base.clone();
        with_label.browse_label = Some(("genre".into(), "drama".into()));
        queries.push(with_label);
        let mut context_only = base.clone();
        context_only.public_run_id = None;
        queries.push(context_only);
        let mut saw_counts = false;
        for query in &queries {
            let expected = joined_reference_browse_label_counts(&store, query, &labels).await;
            saw_counts |= expected.iter().any(|count| *count > 0);
            assert_eq!(
                store
                    .count_discovery_browse_labels(query, &labels)
                    .await
                    .unwrap(),
                expected,
                "{query:?}"
            );
        }
        assert!(saw_counts, "the fixture must produce non-zero counts");
        drop(store);
        drop(services);
        std::fs::remove_file(db).unwrap();
    }

    #[tokio::test]
    async fn sqlite_target_key_lookup_matches_filtering_the_whole_pool() {
        let db =
            std::env::temp_dir().join(format!("scryer_key_lookup_{}.db", uuid::Uuid::new_v4()));
        let services = SqliteServices::new(db.to_string_lossy()).await.unwrap();
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        for (run, kind, keys) in [
            (
                "lookup-context",
                "context_snapshot",
                vec![
                    "tmdb:movie:1",
                    "tmdb:movie:2",
                    "TMDB:Movie:3",
                    " tmdb:movie:4 ",
                    "",
                    "tmdb:movie:5",
                ],
            ),
            (
                "lookup-public",
                "public_feed",
                vec![
                    "tmdb:movie:2",
                    "tmdb:movie:3",
                    "Tmdb:Movie:5",
                    "",
                    "tmdb:movie:6",
                ],
            ),
        ] {
            store
                .upsert_discovery_sync_run(&discovery_prune_run(run, kind, "complete", now))
                .await
                .unwrap();
            let items = keys
                .into_iter()
                .enumerate()
                .map(|(index, key)| {
                    let mut item = discovery_prune_item(run, now);
                    item.id = format!("{run}-{index}");
                    item.target_key = key.to_string();
                    item.display_title = format!("Emberfall {index:02}");
                    item.sort_title = Some(item.display_title.clone());
                    item.source_run_kind = StoredDiscoveryItemRunKind::parse(kind);
                    item.resolved = !index.is_multiple_of(3);
                    item.rank_score = Some(index as f64);
                    item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                        subject_key: "tmdb:movie:seed".into(),
                        title_id: None,
                        library_id: Some("lookup-library".into()),
                    }];
                    item
                })
                .collect::<Vec<_>>();
            store.replace_discovery_items(run, &items).await.unwrap();
        }
        let base = DiscoveryItemsStorageQuery {
            context_run_id: Some("lookup-context".into()),
            public_run_id: Some("lookup-public".into()),
            readable_library_ids: vec!["lookup-library".into()],
            allowed_media_kinds: vec!["movie".into()],
            filters: DiscoveryItemsQuery {
                include_owned: true,
                include_public: true,
                ..DiscoveryItemsQuery::default()
            },
            limit: 1000,
            ..Default::default()
        };
        for include_unresolved in [true, false] {
            let mut whole_pool_query = base.clone();
            whole_pool_query.filters.include_unresolved = include_unresolved;
            let whole_pool = store
                .query_discovery_items(&whole_pool_query)
                .await
                .unwrap();
            assert!(whole_pool.total_count > 0);
            for requested in [
                vec!["tmdb:movie:1"],
                vec!["TMDB:MOVIE:3"],
                vec![" tmdb:movie:4 "],
                vec!["tmdb:movie:5", "tmdb:movie:2"],
                vec!["tmdb:movie:6", "tmdb:movie:missing"],
                vec!["tmdb:movie:missing"],
            ] {
                let wanted = requested
                    .iter()
                    .map(|key| key.trim().to_ascii_lowercase())
                    .collect::<Vec<_>>();
                // Every row of a dedupe partition shares its target key, so
                // filtering the deduped pool equals filtering before dedupe.
                let expected = whole_pool
                    .items
                    .iter()
                    .filter(|item| wanted.contains(&item.target_key.to_ascii_lowercase()))
                    .map(|item| item.id.clone())
                    .collect::<Vec<_>>();
                let mut query = whole_pool_query.clone();
                query.filters.target_keys = requested.iter().map(|key| key.to_string()).collect();
                let page = store.query_discovery_items(&query).await.unwrap();
                assert_eq!(
                    page.items
                        .iter()
                        .map(|item| item.id.clone())
                        .collect::<Vec<_>>(),
                    expected,
                    "{requested:?} {include_unresolved}"
                );
                assert_eq!(page.total_count as usize, expected.len());
            }
        }
        drop(services);
        let _ = std::fs::remove_file(db);
    }

    #[tokio::test]
    async fn sqlite_discovery_browse_relevance_preserves_recommendation_and_evidence_order() {
        let db =
            std::env::temp_dir().join(format!("scryer_browse_order_{}.db", uuid::Uuid::new_v4()));
        let services = SqliteServices::new(db.to_string_lossy()).await.unwrap();
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run = "browse-order";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .unwrap();
        let subjects = [("visible", "readable"), ("private", "hidden")].map(|(key, library)| {
            DiscoverySubmittedSubjectRecord {
                run_id: run.into(),
                subject_key: key.into(),
                title_id: None,
                library_id: Some(library.into()),
                library_facet: Some("movie".into()),
                title_kind: Some("movie".into()),
                display_title: Some(key.into()),
                external_ids_json: "[]".into(),
                raw_subject_json: "{}".into(),
            }
        });
        store
            .replace_discovery_submitted_subjects(run, &subjects)
            .await
            .unwrap();
        let ranks = [1.0, 10.0, 8.0, 9.0, 2.0, 20.0, 100.0, 0.0];
        let recommendations = [
            Some(0.9),
            Some(0.1),
            Some(0.5),
            Some(0.5),
            Some(0.5),
            Some(0.5),
            None,
            Some(0.0),
        ];
        let items = Vec::from_fn(8, |index| {
            let mut item = discovery_prune_item(run, now);
            item.id = format!("ordered-{index}");
            item.target_key = format!("tmdb:movie:{index}");
            item.resolved = true;
            item.rank_score = Some(ranks[index]);
            item.recommendation_score = recommendations[index];
            item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                subject_key: "visible".into(),
                title_id: None,
                library_id: Some("readable".into()),
            }];
            if index == 4 || index == 6 {
                item.matched_subjects = vec![DiscoveryMatchedSubject::unmeasured("visible")];
            }
            if index == 5 {
                item.matched_subjects = vec![DiscoveryMatchedSubject::unmeasured("private")];
                item.matched_subject_count = 100;
            }
            if index == 2 || index == 3 {
                item.external_ratings = vec![TitleExternalRating {
                    source: "imdb".into(),
                    value: Some(8.0),
                    score: Some(80.0),
                    normalized: 0.8,
                    votes: Some(if index == 2 { 25 } else { 1 }),
                    url: String::new(),
                }];
                item.base_rank = Some(if index == 2 { 1.0 } else { 100.0 });
            }
            item
        });
        store.replace_discovery_items(run, &items).await.unwrap();
        let mut query = DiscoveryItemsStorageQuery {
            context_run_id: Some(run.into()),
            readable_library_ids: vec!["readable".into()],
            allowed_media_kinds: vec!["movie".into()],
            sort: Some(scryer_application::DiscoverySectionSort::Relevance),
            limit: 2,
            ..Default::default()
        };
        let mut ids = Vec::new();
        for offset in [0, 2, 4, 6] {
            query.offset = offset;
            let page = store.query_discovery_items(&query).await.unwrap();
            assert_eq!(page.total_count, 8);
            ids.extend(page.items.into_iter().map(|item| item.id));
        }
        assert_eq!(
            ids,
            [0, 4, 2, 3, 5, 1, 6, 7].map(|index| format!("ordered-{index}"))
        );
        query.sort = None;
        query.offset = 0;
        query.limit = 8;
        let legacy = store.query_discovery_items(&query).await.unwrap();
        assert_eq!(
            legacy
                .items
                .into_iter()
                .map(|item| item.id)
                .collect::<Vec<_>>(),
            [6, 5, 1, 3, 2, 4, 0, 7].map(|index| format!("ordered-{index}")),
            "general item queries keep their existing order"
        );

        query.sort = Some(scryer_application::DiscoverySectionSort::Relevance);
        let (sql, args) = discovery_items_page_sql(
            &store.datastore,
            &query,
            build_discovery_items_sql(&store.datastore, &query).expect("browse sql"),
        );
        let plan = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            &args,
        )
        .await
        .expect("browse query plan should load")
        .into_iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect::<Vec<_>>();
        let links = plan
            .iter()
            .position(|detail| detail.starts_with("SEARCH links"));
        let subjects = plan
            .iter()
            .position(|detail| detail.starts_with("SEARCH subjects"));
        assert_matches!(
            (links, subjects), (Some(links), Some(subjects)) if links < subjects,
            "the matched count reads an item's links before the run's subjects: {plan:?}"
        );
        drop(store);
        drop(services);
        std::fs::remove_file(db).unwrap();
    }

    fn discovery_prune_run(
        id: &str,
        kind: &str,
        status: &str,
        observed_at: chrono::DateTime<Utc>,
    ) -> DiscoverySyncRunRecord {
        DiscoverySyncRunRecord {
            id: id.to_string(),
            kind: kind.to_string(),
            status: status.to_string(),
            trigger_source: "scheduled_interval".to_string(),
            region: "US".to_string(),
            language: "eng".to_string(),
            subject_count: 1,
            subject_fingerprint: Some(format!("{id}-fingerprint")),
            previous_subject_fingerprint: None,
            base_generation_id: None,
            changed_subject_count: 0,
            affected_target_count: 0,
            smg_request_id: None,
            smg_status: Some(status.to_string()),
            discovery_index_watermark: None,
            page_count: None,
            item_count: Some(0),
            facet_count: Some(0),
            acknowledged_at: None,
            error_text: None,
            started_at: Some(observed_at),
            completed_at: if status == "running" {
                None
            } else {
                Some(observed_at)
            },
            created_at: observed_at,
            updated_at: observed_at,
        }
    }

    fn discovery_prune_item(
        run_id: &str,
        observed_at: chrono::DateTime<Utc>,
    ) -> DiscoveryItemRecord {
        DiscoveryItemRecord {
            id: format!("{run_id}:item:tmdb:movie:604"),
            run_id: run_id.to_string(),
            base_generation_id: Some(run_id.to_string()),
            source_run_kind: DiscoveryItemRunKind::ContextSnapshot.into(),
            section_id: None,
            sort_index: 0,
            target_key: "tmdb:movie:604".to_string(),
            target_kind: "movie".to_string(),
            resolved: false,
            resolved_title_id: None,
            display_title: "Pruned Movie".to_string(),
            original_title: None,
            original_language: None,
            origin_country: None,
            sort_title: Some("Pruned Movie".to_string()),
            year: Some(2026),
            poster_path: None,
            poster_url: None,
            background_url: None,
            overview: None,
            content_type: Some("movie".to_string()),
            canonical_tags: Vec::new(),
            affinity_signals: Vec::new(),
            is_adult: false,
            content_ratings: Vec::new(),
            rating: None,
            rating_sources: Vec::new(),
            external_ratings: Vec::new(),
            external_ids: Vec::new(),
            status_tags: Vec::new(),
            source_tags: Vec::new(),
            sources: Vec::new(),
            best_source: None,
            relation_types: Vec::new(),
            relation_subtypes: Vec::new(),
            chart_signals: Vec::new(),
            provider_signals: Vec::new(),
            rank_components: Vec::new(),
            top_reason: None,
            source_count: Some(1),
            edge_count: Some(0),
            relation_count: Some(0),
            source_subject_count: Some(0),
            rank_score: Some(0.1),
            recommendation_score: None,
            base_rank: None,
            matched_subjects: Vec::new(),
            matched_subject_titles: Vec::new(),
            matched_subject_count: 0,
            library_provenance: Vec::new(),
            tmdb_collection_id: None,
            tmdb_collection_name: None,
            owned_in_input: false,
            studio_slug: None,
            person_ids: Vec::new(),
            facet_terms: Vec::new(),
            context_terms: Vec::new(),
            change_subject_keys: Vec::new(),
            removed_subject_keys: Vec::new(),
            tombstoned_by_run_id: None,
            tombstoned_at: None,
            created_at: observed_at,
            updated_at: observed_at,
        }
    }

    /// Wall-clock cost of loading the personalized home pool at a candidate
    /// ceiling. Ignored by default: it measures, it does not assert. Run it with
    /// `cargo nextest run --locked -p scryer-infrastructure-metadata
    /// --run-ignored only sqlite_personalized_home_pool_timing --no-capture`.
    #[tokio::test]
    #[ignore = "timing measurement, run on demand"]
    async fn sqlite_personalized_home_pool_timing() {
        let db = std::env::temp_dir().join(format!(
            "scryer_discovery_pool_timing_{}.db",
            Utc::now().timestamp_micros()
        ));
        let services = SqliteServices::new(db.to_string_lossy())
            .await
            .expect("sqlite services should initialize");
        let store = DiscoveryStore::new(services.datastore());
        let now = Utc::now();
        let run_id = "run-pool-timing";
        let library_id = "timing-library";
        store
            .upsert_discovery_sync_run(&discovery_prune_run(
                run_id,
                "context_snapshot",
                "complete",
                now,
            ))
            .await
            .expect("run should upsert");
        let genres = ["Crime", "Drama", "Comedy", "Thriller", "Fantasy", "Horror"];
        let items = Vec::from_fn(3_000usize, |index| {
            let mut item = discovery_prune_item(run_id, now);
            item.id = format!("{run_id}:item:{index}");
            item.target_key = format!("tmdb:movie:{}", 10_000 + index);
            item.display_title = format!("Pool title {index}");
            item.sort_title = Some(item.display_title.clone());
            item.poster_url = Some(format!("https://example.invalid/pool-{index}.jpg"));
            item.year = Some(1990 + (index % 30) as i32);
            item.rank_score = Some(5.0);
            item.recommendation_score = Some((3_000 - index) as f64);
            item.canonical_tags = canonical_genre_tags(&[
                genres[index % genres.len()],
                genres[(index / genres.len()) % genres.len()],
            ]);
            item.library_provenance = vec![DiscoveryItemLibraryProvenanceRecord {
                subject_key: format!("tmdb:movie:{}", 50_000 + index % 400),
                title_id: Some(format!("timing-title-{}", index % 400)),
                library_id: Some(library_id.to_string()),
            }];
            item
        });
        store
            .replace_discovery_items(run_id, &items)
            .await
            .expect("items should upsert");

        const ROUNDS: usize = 10;
        for limit in [1_000i64, 2_500] {
            let mut samples = Vec::with_capacity(ROUNDS);
            let mut loaded = 0;
            for _ in 0..ROUNDS {
                let started = Instant::now();
                let candidates = store
                    .list_personalized_discovery_home_items(
                        run_id,
                        &[library_id.to_string()],
                        &["movie".to_string()],
                        true,
                        false,
                        &[],
                        &DiscoveryHomeFilters::default(),
                        limit,
                    )
                    .await
                    .expect("pool should load");
                samples.push(started.elapsed());
                loaded = candidates.len();
            }
            samples.sort();
            println!(
                "personalized home pool: limit={limit} loaded={loaded} median={:?} max={:?}",
                samples[ROUNDS / 2],
                samples[ROUNDS - 1]
            );
        }

        let _ = std::fs::remove_file(db);
    }
}
