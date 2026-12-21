//! Persistence for the US7 merge engine: the read phase and the one
//! transaction that repoints, unions, and retires.
//!
//! Dual-engine through [`SqlRuntime`], following the `location_operation_store`
//! precedent. Every statement here is written to render identically on sqlite
//! and postgres — no engine-conditional SQL.
//!
//! # The transaction, and why its order is forced
//!
//! | Step | What | Why it must be here |
//! |---|---|---|
//! | 1 | `media_files` → `file_episode_map` → `file_series_movie_link_map` | `media_files` CASCADEs from `titles`; repointing it is what saves every file-keyed child from step 3's cascade. `file_episode_map` CASCADEs from `media_files` **and** `episodes`, so the episode side must be remapped while both sets of episodes still exist. |
//! | 2 | `history_events` + `domain_events` | `history_events.title_id` is `ON DELETE SET NULL`, so an un-repointed row survives step 3 with no title at all. |
//! | 3 | `DELETE FROM titles` | Everything else recorded against the source title goes with it, by cascade or through the ordinary title-delete path the caller runs afterwards. |
//!
//! The destination title's own rows are never rewritten: it wins everything
//! except the two things above (FR-063).

use async_trait::async_trait;
use scryer_application::location::merge::MergedMediaRole;
use scryer_application::location::merge::engine::{
    EPISODE_BEARING_EVENT_TYPES, MergeCatalogSnapshot, MergeOutcome, MergePlan,
    TitleMergeRepository,
};
use scryer_application::location::merge::map::{
    CollectionIdentityFacts, EpisodeIdentityFacts, MergeIdentityMap, SeriesMovieLinkIdentityFacts,
};
use scryer_application::location::merge::roles::{FileEpisodeRoleRow, TitleSlotFileRow};
use scryer_application::{AppError, AppResult};
use scryer_domain::{CollectionType, EpisodeType};
use serde_json::Value;
use std::collections::BTreeSet;
use std::sync::Arc;

use crate::media::monitor_selections::{
    OWNER_KIND_TITLE, count_monitor_selection_rows,
    count_monitor_selections_for_requests_created_title, delete_monitor_selection_tx,
    delete_monitor_selections_for_requests_created_title_tx,
};
use crate::media::shows::bridge_cache::AnimeNumberingBridgeCache;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};
use scryer_infrastructure_sql::domain_event_payload::{
    DomainEventPayloadEncoder, decode_domain_event_payload,
};

/// Operation states a location operation can no longer be resumed from, so an
/// operation in one of them cannot hold the source title any more.
const TERMINAL_OPERATION_STATES: &str = "'completed', 'completed_with_warnings', 'canceled',
    'failed'";

/// Checkpoint states that mean the operation still intends to process the
/// title.
const LIVE_CHECKPOINT_STATES: &str = "'pending', 'moving', 'verifying', 'reconciling',
    'cleaning_up'";

/// `download_submissions.tracked_state` values that still hold a claim on the
/// title — the SQL form of `submission_is_queued`.
const LIVE_TRACKED_STATES: &str = "'downloading', 'import_pending', 'importing', 'import_blocked'";

/// Direct source-title rows that retire with the source, counted once for the
/// preview's single "source records dropped" figure. Media files and history
/// are not here: they are the two things the merge carries. Nor are the
/// blocklist and media issues: they carry with the files they mark (see
/// [`carry_blocklist_and_media_issues`]).
///
/// `download_submissions` is not here either. The source title's downloads
/// are handed to the destination after this transaction commits, by the
/// retirement step that also owns their client bindings, tracked state and
/// pending cleanup; a download it cannot hand over retires there, exactly as
/// a deleted title's does.
const DROPPED_TITLE_TABLES: &[(&str, &str)] = &[
    ("wanted_items", "title_id"),
    ("download_import_artifacts", "title_id"),
    ("subtitle_downloads", "title_id"),
    ("workflow_operations", "title_id"),
    ("release_download_attempts", "title_id"),
    ("post_processing_script_runs", "title_id"),
    ("media_requests", "created_title_id"),
    ("indexer_search_learning", "title_id"),
    ("discovery_titles", "resolved_title_id"),
    ("discovery_item_library_provenance", "title_id"),
    ("discovery_submitted_subjects", "title_id"),
    ("discovery_pending_context_changes", "title_id"),
    ("location_operation_verifications", "title_id"),
    ("manual_import_selections", "title_id"),
    ("pending_releases", "title_id"),
    ("release_decisions", "title_id"),
    ("title_search_terms", "title_id"),
    ("title_external_ids", "title_id"),
    ("lifecycle_rule_exclusions", "title_id"),
    ("media_server_user_media_signals", "scryer_title_id"),
    ("library_scan_unmatched_items", "title_id"),
];

/// The one dropped table whose rows belong to an *operation* rather than to
/// the title. The operation performing the merge still needs its own rows
/// there — its cleanup step reads them to decide which verified sources it may
/// drop — so they are neither counted nor deleted as source records.
const OPERATION_VERIFICATIONS_TABLE: &str = "location_operation_verifications";

/// The candidates of the source's manual-import selections. The table has no
/// foreign key to its selection, so the merge deletes them with the
/// selections, as every other selection delete does.
const MANUAL_IMPORT_SELECTION_CANDIDATES_TABLE: &str = "manual_import_selection_candidates";

/// Lifecycle action evidence belongs to a candidate. Delete its leaf rows
/// before the candidate so the preview and outcome both account for every
/// retired audit row, instead of hiding them behind the candidate cascade.
const DROPPED_CANDIDATE_CHILD_TABLES: &[&str] = &[
    "lifecycle_action_step_attempts",
    "lifecycle_action_job_receipts",
    "lifecycle_action_steps",
    "lifecycle_sequence_terminal_memberships",
    "lifecycle_action_runs",
];

#[derive(Clone)]
pub struct TitleMergeStore {
    datastore: StoreDatastore,
    /// Retiring the source title cascades its numbering bridge row away, so
    /// the merge drops the source from the show store's bridge cache.
    anime_numbering_bridge_cache: Option<Arc<AnimeNumberingBridgeCache>>,
}

impl TitleMergeStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            anime_numbering_bridge_cache: None,
        }
    }

    pub fn with_anime_numbering_bridge_cache(
        mut self,
        cache: Arc<AnimeNumberingBridgeCache>,
    ) -> Self {
        self.anime_numbering_bridge_cache = Some(cache);
        self
    }
}

#[async_trait]
impl TitleMergeRepository for TitleMergeStore {
    async fn load_merge_snapshot(
        &self,
        source_title_id: &str,
        destination_title_id: &str,
        current_operation_id: Option<&str>,
    ) -> AppResult<MergeCatalogSnapshot> {
        let exec = || self.datastore.read_exec();

        let source_shape = load_title_shape(exec(), source_title_id).await?;
        let destination_shape = load_title_shape(exec(), destination_title_id).await?;
        let TitleShape {
            library_id: source_library_id,
            ..
        } = source_shape;
        let TitleShape {
            library_id: destination_library_id,
            name: destination_title_name,
        } = destination_shape;

        let (history_episode_ids, history_collection_ids) =
            load_history_payload_ids(exec(), source_title_id).await?;

        let mut dropped_record_count = 0i64;
        for (table, column) in DROPPED_TITLE_TABLES {
            dropped_record_count += if *table == OPERATION_VERIFICATIONS_TABLE {
                count_verifications_of_other_operations(
                    exec(),
                    source_title_id,
                    current_operation_id,
                )
                .await?
            } else {
                count_rows(exec(), table, column, source_title_id).await?
            };
        }
        dropped_record_count +=
            count_manual_import_selection_candidates(exec(), source_title_id).await?;
        dropped_record_count +=
            count_rows(exec(), "lifecycle_candidates", "title_id", source_title_id).await?;
        for table in DROPPED_CANDIDATE_CHILD_TABLES {
            dropped_record_count += count_candidate_rows(exec(), table, source_title_id).await?;
        }
        // The selections of the source and of the requests that created it
        // retire with them.
        dropped_record_count +=
            count_monitor_selections_for_requests_created_title(exec(), source_title_id).await?;
        dropped_record_count +=
            count_monitor_selection_rows(exec(), OWNER_KIND_TITLE, source_title_id).await?;

        Ok(MergeCatalogSnapshot {
            current_operation_id: current_operation_id.map(str::to_string),
            source_title_id: source_title_id.to_string(),
            destination_title_id: destination_title_id.to_string(),
            destination_title_name,
            source_library_id,
            destination_library_id,
            source_episodes: load_episodes(exec(), source_title_id).await?,
            destination_episodes: load_episodes(exec(), destination_title_id).await?,
            source_collections: load_collections(exec(), source_title_id).await?,
            destination_collections: load_collections(exec(), destination_title_id).await?,
            source_links: load_links(exec(), source_title_id).await?,
            destination_links: load_links(exec(), destination_title_id).await?,
            source_file_episode_rows: load_file_episode_rows(exec(), source_title_id).await?,
            destination_file_episode_rows: load_file_episode_rows(exec(), destination_title_id)
                .await?,
            source_title_slot_files: load_title_slot_files(exec(), source_title_id).await?,
            destination_title_slot_primaries: load_title_slot_files(exec(), destination_title_id)
                .await?
                .into_iter()
                .filter(|file| file.role == MergedMediaRole::Primary)
                .map(|file| file.profile_slot)
                .collect(),
            destination_profile_slots: load_title_profile_slots(exec(), destination_title_id)
                .await?,
            source_media_file_names: load_media_file_names(exec(), source_title_id).await?,
            source_file_link_ids: load_file_link_ids(exec(), source_title_id).await?,
            history_episode_ids,
            history_collection_ids,
            media_file_count: count_rows(exec(), "media_files", "title_id", source_title_id)
                .await?,
            history_row_count: count_history_rows(exec(), source_title_id).await?,
            dropped_record_count,
            resumable_operations_holding_source: load_resumable_operations(
                exec(),
                source_title_id,
                current_operation_id,
            )
            .await?,
            unconsumed_manual_import_selections: load_unconsumed_manual_import_selections(
                exec(),
                source_title_id,
            )
            .await?,
            active_acquisition_work: load_active_acquisition_work(exec(), source_title_id).await?,
        })
    }

    async fn execute_title_merge(&self, plan: &MergePlan) -> AppResult<MergeOutcome> {
        if plan.is_blocked() {
            return Err(AppError::validation_refused(
                crate::error_reasons::MEDIA_TITLE_MERGE_BLOCKED,
                plan.summary
                    .blocked_reason()
                    .unwrap_or_else(|| "the merge is blocked".to_string()),
            ));
        }
        let map = plan.require_identity_map()?.clone();
        let source_title_id = map.source_title_id.clone();
        let plan = plan.clone();

        // The merge retires the source title row; the set of folder owners can change.
        let scope = crate::media::titles::store::TitleFolderWriteScope::marked();
        let result =
            SqlRuntime::run_in_transaction(&self.datastore, "execute_title_merge", move |tx| {
                let plan = plan.clone();
                let map = map.clone();
                Box::pin(async move {
                    let mut outcome = MergeOutcome {
                        source_title_id: map.source_title_id.clone(),
                        destination_title_id: map.destination_title_id.clone(),
                        ..MergeOutcome::default()
                    };
                    repoint_media_files(tx, &plan, &map, &mut outcome).await?;
                    carry_history(tx, &map, &mut outcome).await?;
                    carry_blocklist_and_media_issues(tx, &map, &mut outcome).await?;
                    // Move protection and its history before retiring the source.
                    // Producer identity, state and lease deadlines remain intact.
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE lifecycle_claims
                        SET title_id = {},
                            library_id = (SELECT library_id FROM titles WHERE id = {})
                      WHERE title_id = {}",
                        &[
                            SqlArg::Text(map.destination_title_id.clone()),
                            SqlArg::Text(map.destination_title_id.clone()),
                            SqlArg::Text(map.source_title_id.clone()),
                        ],
                    )
                    .await?;
                    purge_title_dependent_records(
                        tx,
                        &map,
                        plan.current_operation_id.as_deref(),
                        &mut outcome,
                    )
                    .await?;
                    retire_source_title(tx, &map, &mut outcome).await?;
                    Ok(outcome)
                })
            })
            .await;
        drop(scope);
        // The destination keeps its own bridge; only the source's row goes.
        if let Some(cache) = &self.anime_numbering_bridge_cache {
            cache.invalidate(&source_title_id);
        }
        result
    }
}

// ---------------------------------------------------------------------------
// The read phase
// ---------------------------------------------------------------------------

/// The one `titles` row the read phase needs from each side of a merge.
struct TitleShape {
    library_id: Option<String>,
    /// The catalog's spelling of the title, for the FR-071 summary.
    name: Option<String>,
}

async fn load_title_shape(exec: SqlExec<'_, '_>, title_id: &str) -> AppResult<TitleShape> {
    let row = SqlRuntime::fetch_optional(
        exec,
        "SELECT library_id, name FROM titles WHERE id = {}",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?
    .ok_or_else(|| {
        AppError::not_found_reason(
            crate::error_reasons::TITLE_NOT_FOUND,
            format!("title {title_id} not found"),
        )
    })?;
    Ok(TitleShape {
        library_id: row.opt_text("library_id")?,
        name: row
            .opt_text("name")?
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty()),
    })
}

async fn load_episodes(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<Vec<EpisodeIdentityFacts>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT id, episode_type, season_number, episode_number, absolute_number, collection_id
           FROM episodes WHERE title_id = {} ORDER BY id",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(EpisodeIdentityFacts {
                id: row.text("id")?,
                episode_type: EpisodeType::parse(row.text("episode_type")?.as_str())
                    .unwrap_or_default(),
                season_number: row.opt_text("season_number")?,
                episode_number: row.opt_text("episode_number")?,
                absolute_number: row.opt_text("absolute_number")?,
                collection_id: row.opt_text("collection_id")?,
            })
        })
        .collect()
}

async fn load_collections(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<Vec<CollectionIdentityFacts>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT id, collection_type, collection_index FROM collections
          WHERE title_id = {} ORDER BY id",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(CollectionIdentityFacts {
                id: row.text("id")?,
                collection_type: CollectionType::parse(row.text("collection_type")?.as_str())
                    .unwrap_or_default(),
                collection_index: row.text("collection_index")?,
            })
        })
        .collect()
}

async fn load_links(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<Vec<SeriesMovieLinkIdentityFacts>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT id, movie_entity_id, legacy_collection_id FROM series_movie_links
          WHERE series_title_id = {} ORDER BY id",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(SeriesMovieLinkIdentityFacts {
                id: row.text("id")?,
                movie_entity_id: row.text("movie_entity_id")?,
                legacy_collection_id: row.opt_text("legacy_collection_id")?,
            })
        })
        .collect()
}

async fn load_file_episode_rows(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<Vec<FileEpisodeRoleRow>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT map.file_id, map.episode_id, map.role, map.is_filler, file.profile_slot
           FROM file_episode_map AS map
           INNER JOIN media_files AS file ON file.id = map.file_id
          WHERE file.title_id = {}
          ORDER BY map.file_id, map.episode_id",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(FileEpisodeRoleRow {
                file_id: row.text("file_id")?,
                episode_id: row.text("episode_id")?,
                role: if row.text("role")? == MergedMediaRole::Primary.as_str() {
                    MergedMediaRole::Primary
                } else {
                    MergedMediaRole::Additional
                },
                is_filler: row.opt_bool("is_filler")?.unwrap_or(false),
                profile_slot: scryer_domain::ProfileSlot::from_stored(row.text("profile_slot")?),
            })
        })
        .collect()
}

/// The added quality profiles the title acquires for, from its library's
/// list and its own choices. Main is always implied and never listed.
async fn load_title_profile_slots(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<BTreeSet<scryer_domain::ProfileSlot>> {
    Ok(
        super::profile_slot_store::load_effective_profile_slots_for_title(exec, title_id)
            .await?
            .into_iter()
            .map(|slot| slot.profile_slot())
            .filter(|profile_slot| !profile_slot.is_main())
            .collect(),
    )
}

/// Media files that hang off the title itself rather than off an episode: a
/// movie's file, or a title-level extra. `media_files.role` is the whole story
/// for those, because `file_episode_map` says nothing about them.
async fn load_title_slot_files(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<Vec<TitleSlotFileRow>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT file.id AS file_id, file.role AS role, file.profile_slot
           FROM media_files AS file
          WHERE file.title_id = {}
            AND NOT EXISTS (SELECT 1 FROM file_episode_map AS map WHERE map.file_id = file.id)
          ORDER BY file.id",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    rows.iter()
        .map(|row| {
            Ok(TitleSlotFileRow {
                file_id: row.text("file_id")?,
                role: if row.opt_text("role")?.as_deref() == Some(MergedMediaRole::Primary.as_str())
                {
                    MergedMediaRole::Primary
                } else {
                    MergedMediaRole::Additional
                },
                profile_slot: scryer_domain::ProfileSlot::from_stored(row.text("profile_slot")?),
            })
        })
        .collect()
}

/// The name on disk of every source media file, keyed by id, so the FR-070
/// preview can say which file a role change is about.
async fn load_media_file_names(
    exec: SqlExec<'_, '_>,
    title_id: &str,
) -> AppResult<std::collections::BTreeMap<String, String>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT id, file_path FROM media_files WHERE title_id = {} ORDER BY id",
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?;
    let mut names = std::collections::BTreeMap::new();
    for row in &rows {
        let id = row.text("id")?;
        let Some(path) = row.opt_text("file_path")? else {
            continue;
        };
        if let Some(name) = std::path::Path::new(&path)
            .file_name()
            .and_then(|name| name.to_str())
            .filter(|name| !name.is_empty())
        {
            names.insert(id, name.to_string());
        }
    }
    Ok(names)
}

/// The source series-movie links a source media file is attached to. Only these
/// have to map: a link nothing points at retires with the title.
async fn load_file_link_ids(
    exec: SqlExec<'_, '_>,
    source_title_id: &str,
) -> AppResult<BTreeSet<String>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT DISTINCT map.series_movie_link_id AS link_id
           FROM file_series_movie_link_map AS map
           INNER JOIN media_files AS file ON file.id = map.file_id
          WHERE file.title_id = {}",
        &[SqlArg::Text(source_title_id.to_string())],
    )
    .await?;
    rows.iter().map(|row| row.text("link_id")).collect()
}

/// The episode and collection ids that live inside the compressed history
/// payloads the merge carries. Only the event types that carry
/// `$.data.episode_ids[]` are decoded, so the cost is bounded to a minority of a
/// long-lived title's events.
async fn load_history_payload_ids(
    exec: SqlExec<'_, '_>,
    source_title_id: &str,
) -> AppResult<(BTreeSet<String>, BTreeSet<String>)> {
    let rows = SqlRuntime::fetch_all(
        exec,
        &domain_event_payload_select(),
        &[
            SqlArg::Text(source_title_id.to_string()),
            SqlArg::Text(source_title_id.to_string()),
        ],
    )
    .await?;
    let mut episodes = BTreeSet::new();
    let mut collections = BTreeSet::new();
    for row in &rows {
        let Some(payload) = decode_payload(row)? else {
            continue;
        };
        let Some(data) = payload.get("data") else {
            continue;
        };
        if let Some(values) = data.get("episode_ids").and_then(Value::as_array) {
            episodes.extend(values.iter().filter_map(Value::as_str).map(str::to_string));
        }
        if let Some(collection_id) = data.get("collection_id").and_then(Value::as_str) {
            collections.insert(collection_id.to_string());
        }
    }
    Ok((episodes, collections))
}

fn domain_event_payload_select() -> String {
    let types = EPISODE_BEARING_EVENT_TYPES
        .iter()
        .map(|value| format!("'{value}'"))
        .collect::<Vec<_>>()
        .join(", ");
    format!(
        "SELECT sequence, event_id, event_type, payload_json FROM domain_events
          WHERE event_type IN ({types})
            AND (title_id = {{}} OR (stream_kind = 'title' AND stream_id = {{}}))
          ORDER BY sequence"
    )
}

fn decode_payload(row: &SqlRow) -> AppResult<Option<Value>> {
    let Some(encoded) = row.opt_bytes("payload_json")? else {
        return Ok(None);
    };
    decode_domain_event_payload(&encoded)
        .map(Some)
        .map_err(|error| {
            AppError::Repository(format!(
                "failed to decode domain event {}: {error}",
                row.text("event_id").unwrap_or_default()
            ))
        })
}

/// Verification rows recorded against the source title by operations other
/// than the one performing the merge — the only ones a merge retires.
async fn count_verifications_of_other_operations(
    exec: SqlExec<'_, '_>,
    title_id: &str,
    current_operation_id: Option<&str>,
) -> AppResult<i64> {
    let row = SqlRuntime::fetch_optional(
        exec,
        &format!(
            "SELECT COUNT(*) AS row_count FROM {OPERATION_VERIFICATIONS_TABLE}
              WHERE title_id = {{}} AND operation_id <> {{}}"
        ),
        &[
            SqlArg::Text(title_id.to_string()),
            SqlArg::Text(current_operation_id.unwrap_or("").to_string()),
        ],
    )
    .await?
    .ok_or_else(|| {
        AppError::Repository(format!("missing count for {OPERATION_VERIFICATIONS_TABLE}"))
    })?;
    row.i64("row_count")
}

async fn count_rows(
    exec: SqlExec<'_, '_>,
    table: &str,
    column: &str,
    title_id: &str,
) -> AppResult<i64> {
    let row = SqlRuntime::fetch_optional(
        exec,
        &format!("SELECT COUNT(*) AS row_count FROM {table} WHERE {column} = {{}}"),
        &[SqlArg::Text(title_id.to_string())],
    )
    .await?
    .ok_or_else(|| AppError::Repository(format!("missing count for {table}")))?;
    row.i64("row_count")
}

async fn count_manual_import_selection_candidates(
    exec: SqlExec<'_, '_>,
    source_title_id: &str,
) -> AppResult<i64> {
    let row = SqlRuntime::fetch_optional(
        exec,
        &format!(
            "SELECT COUNT(*) AS row_count FROM {MANUAL_IMPORT_SELECTION_CANDIDATES_TABLE}
              WHERE selection_id IN (
                  SELECT id FROM manual_import_selections WHERE title_id = {{}}
              )"
        ),
        &[SqlArg::Text(source_title_id.to_string())],
    )
    .await?
    .ok_or_else(|| {
        AppError::Repository(format!(
            "missing count for {MANUAL_IMPORT_SELECTION_CANDIDATES_TABLE}"
        ))
    })?;
    row.i64("row_count")
}

async fn count_candidate_rows(
    exec: SqlExec<'_, '_>,
    table: &str,
    source_title_id: &str,
) -> AppResult<i64> {
    let row = SqlRuntime::fetch_optional(
        exec,
        &format!(
            "SELECT COUNT(*) AS row_count FROM {table}
              WHERE candidate_id IN (
                  SELECT id FROM lifecycle_candidates WHERE title_id = {{}}
              )"
        ),
        &[SqlArg::Text(source_title_id.to_string())],
    )
    .await?
    .ok_or_else(|| AppError::Repository(format!("missing count for {table}")))?;
    row.i64("row_count")
}

async fn count_history_rows(exec: SqlExec<'_, '_>, source_title_id: &str) -> AppResult<i64> {
    let row = SqlRuntime::fetch_optional(
        exec,
        "SELECT (SELECT COUNT(*) FROM history_events WHERE title_id = {})
              + (SELECT COUNT(*) FROM domain_events
                  WHERE title_id = {} OR (stream_kind = 'title' AND stream_id = {}))
                AS row_count",
        &[
            SqlArg::Text(source_title_id.to_string()),
            SqlArg::Text(source_title_id.to_string()),
            SqlArg::Text(source_title_id.to_string()),
        ],
    )
    .await?
    .ok_or_else(|| AppError::Repository("missing history count".to_string()))?;
    row.i64("row_count")
}

/// Any *other* non-terminal operation that still claims the source title,
/// through the ownership registry or through a checkpoint it has not finished.
async fn load_resumable_operations(
    exec: SqlExec<'_, '_>,
    source_title_id: &str,
    current_operation_id: Option<&str>,
) -> AppResult<Vec<String>> {
    let excluded = current_operation_id.unwrap_or("").to_string();
    let rows = SqlRuntime::fetch_all(
        exec,
        &format!(
            "SELECT DISTINCT operation.id AS operation_id
               FROM location_operations AS operation
              WHERE operation.state NOT IN ({TERMINAL_OPERATION_STATES})
                AND operation.id <> {{}}
                AND (
                    EXISTS (
                        SELECT 1 FROM location_operation_owned_entities AS owned
                         WHERE owned.operation_id = operation.id
                           AND owned.entity_type = 'title'
                           AND owned.entity_id = {{}}
                           AND owned.released_at IS NULL)
                    OR EXISTS (
                        SELECT 1 FROM location_operation_title_checkpoints AS checkpoint
                         WHERE checkpoint.operation_id = operation.id
                           AND checkpoint.title_id = {{}}
                           AND checkpoint.state IN ({LIVE_CHECKPOINT_STATES}))
                )
              ORDER BY operation.id"
        ),
        &[
            SqlArg::Text(excluded),
            SqlArg::Text(source_title_id.to_string()),
            SqlArg::Text(source_title_id.to_string()),
        ],
    )
    .await?;
    rows.iter().map(|row| row.text("operation_id")).collect()
}

async fn load_unconsumed_manual_import_selections(
    exec: SqlExec<'_, '_>,
    source_title_id: &str,
) -> AppResult<Vec<String>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        "SELECT id FROM manual_import_selections
          WHERE title_id = {} AND consumed_at IS NULL ORDER BY id",
        &[SqlArg::Text(source_title_id.to_string())],
    )
    .await?;
    rows.iter().map(|row| row.text("id")).collect()
}

/// FR-086 for the merge: a download the source title still holds. The durable
/// tracked-state ledger is what is consulted, plus a submission Scryer has
/// accepted but not yet bound to a client item — just as much an in-flight claim
/// as one that is downloading.
async fn load_active_acquisition_work(
    exec: SqlExec<'_, '_>,
    source_title_id: &str,
) -> AppResult<Vec<String>> {
    let rows = SqlRuntime::fetch_all(
        exec,
        &format!(
            "SELECT id FROM download_submissions
              WHERE title_id = {{}}
                AND (tracked_state IN ({LIVE_TRACKED_STATES})
                     OR (COALESCE(tracked_state, '') = ''
                         AND download_client_item_id IS NULL
                         AND EXISTS (SELECT 1 FROM download_client_bindings AS binding
                                      WHERE binding.download_id = download_submissions.id
                                        AND binding.native_item_id IS NULL
                                        AND binding.ended_at IS NULL)))
              ORDER BY id"
        ),
        &[SqlArg::Text(source_title_id.to_string())],
    )
    .await?;
    rows.iter().map(|row| row.text("id")).collect()
}

// ---------------------------------------------------------------------------
// The transaction
// ---------------------------------------------------------------------------

fn record(outcome: &mut MergeOutcome, key: &str, rows: u64) {
    if rows > 0 {
        *outcome.rows_affected.entry(key.to_string()).or_default() += rows;
    }
}

/// Step 1. Repointing `media_files` is what saves the source's files — and every
/// file-keyed child — from step 3's cascade; `file_episode_map` has to be
/// remapped in the same step because it CASCADEs from `episodes` too.
async fn repoint_media_files(
    tx: &mut SqlTx<'_>,
    plan: &MergePlan,
    map: &MergeIdentityMap,
    outcome: &mut MergeOutcome,
) -> AppResult<()> {
    let moved = tx
        .execute(
            "UPDATE media_files SET title_id = {} WHERE title_id = {}",
            &[
                SqlArg::Text(map.destination_title_id.clone()),
                SqlArg::Text(map.source_title_id.clone()),
            ],
        )
        .await?;
    record(outcome, "files:media_files", moved);

    // Delete exactly the source rows the role plan replaces, then write the
    // resolved rows. The insert is deliberately *not* `ON CONFLICT DO NOTHING`:
    // `idx_file_episode_map_one_primary_per_episode` is the mechanical
    // enforcement point for FR-068/070, and a resolution bug must fail loudly
    // rather than silently drop a row.
    for row in &plan.source_file_episode_rows {
        let removed = tx
            .execute(
                "DELETE FROM file_episode_map WHERE file_id = {} AND episode_id = {}",
                &[
                    SqlArg::Text(row.file_id.clone()),
                    SqlArg::Text(row.episode_id.clone()),
                ],
            )
            .await?;
        record(outcome, "files:file_episode_map_removed", removed);
    }
    for row in &plan.role_plan.rows {
        let inserted = tx
            .execute(
                "INSERT INTO file_episode_map (file_id, episode_id, role, is_filler, profile_slot)
                 VALUES ({}, {}, {}, {},
                         COALESCE((SELECT profile_slot FROM media_files WHERE id = {}), ''))",
                &[
                    SqlArg::Text(row.file_id.clone()),
                    SqlArg::Text(row.episode_id.clone()),
                    SqlArg::Text(row.role.as_str().to_string()),
                    SqlArg::Bool(row.is_filler),
                    SqlArg::Text(row.file_id.clone()),
                ],
            )
            .await?;
        record(outcome, "files:file_episode_map", inserted);
    }

    // FR-068 for the title's own slot: a movie file arriving beside a
    // destination primary becomes an additional.
    for row in &plan.role_plan.title_slot_rows {
        let updated = tx
            .execute(
                "UPDATE media_files SET role = {} WHERE id = {}",
                &[
                    SqlArg::Text(row.role.as_str().to_string()),
                    SqlArg::Text(row.file_id.clone()),
                ],
            )
            .await?;
        record(outcome, "files:media_files_role", updated);
    }

    // `series_movie_links` rows themselves die with the source title; what has
    // to survive is the file→link mapping. The pre-delete is the `ON CONFLICT
    // DO NOTHING` for the `(file_id, series_movie_link_id)` primary key.
    for (source_link, destination_link) in &map.series_movie_links {
        let collapsed = tx
            .execute(
                "DELETE FROM file_series_movie_link_map
                  WHERE series_movie_link_id = {}
                    AND file_id IN (SELECT file_id FROM file_series_movie_link_map
                                     WHERE series_movie_link_id = {})",
                &[
                    SqlArg::Text(source_link.clone()),
                    SqlArg::Text(destination_link.clone()),
                ],
            )
            .await?;
        record(
            outcome,
            "files:file_series_movie_link_map_collapsed",
            collapsed,
        );
        let repointed = tx
            .execute(
                "UPDATE file_series_movie_link_map SET series_movie_link_id = {}
                  WHERE series_movie_link_id = {}",
                &[
                    SqlArg::Text(destination_link.clone()),
                    SqlArg::Text(source_link.clone()),
                ],
            )
            .await?;
        record(outcome, "files:file_series_movie_link_map", repointed);
    }
    // `UNIQUE(legacy_collection_id)`: the source link is about to be deleted, so
    // this is defensive — it keeps the invariant true for the whole window in
    // which both links exist.
    for source_link in &map.legacy_collection_ids_to_clear {
        tx.execute(
            "UPDATE series_movie_links SET legacy_collection_id = NULL WHERE id = {}",
            &[SqlArg::Text(source_link.clone())],
        )
        .await?;
    }

    Ok(())
}

/// Step 2. History follows the content: `history_events.title_id` and
/// `domain_events`' `title_id` / title `stream_id` are rewritten for every row,
/// so the merged title's Activity feed stays whole. Payloads are decompressed,
/// remapped, and recompressed only for the event types that carry
/// `$.data.episode_ids[]`, which is the minority of rows.
/// `TitleContextSnapshot`, embedded in nearly every payload, holds no title id
/// and is never touched.
async fn carry_history(
    tx: &mut SqlTx<'_>,
    map: &MergeIdentityMap,
    outcome: &mut MergeOutcome,
) -> AppResult<()> {
    let rows = tx
        .execute(
            "UPDATE history_events SET title_id = {} WHERE title_id = {}",
            &[
                SqlArg::Text(map.destination_title_id.clone()),
                SqlArg::Text(map.source_title_id.clone()),
            ],
        )
        .await?;
    record(outcome, "history:history_events", rows);

    let rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        &domain_event_payload_select(),
        &[
            SqlArg::Text(map.source_title_id.clone()),
            SqlArg::Text(map.source_title_id.clone()),
        ],
    )
    .await?;

    // One zstd context for the run: each payload still encodes to exactly the
    // bytes `encode_domain_event_payload` produces for it alone.
    let mut encoder = DomainEventPayloadEncoder::new();
    let mut rewrites = Vec::new();
    for row in &rows {
        let Some(mut payload) = decode_payload(row)? else {
            continue;
        };
        if !remap_payload_ids(&mut payload, map) {
            continue;
        }
        let encoded = encoder.encode(&payload).map_err(|error| {
            AppError::Repository(format!(
                "failed to re-encode domain event {}: {error}",
                row.text("event_id").unwrap_or_default()
            ))
        })?;
        rewrites.push((row.i64("sequence")?, encoded));
    }
    for (sequence, encoded) in rewrites {
        tx.execute(
            "UPDATE domain_events SET payload_json = {} WHERE sequence = {}",
            &[SqlArg::OptBytes(Some(encoded)), SqlArg::I64(sequence)],
        )
        .await?;
        outcome.domain_event_payloads_rewritten += 1;
    }

    let rows = tx
        .execute(
            "UPDATE domain_events SET title_id = {} WHERE title_id = {}",
            &[
                SqlArg::Text(map.destination_title_id.clone()),
                SqlArg::Text(map.source_title_id.clone()),
            ],
        )
        .await?;
    record(outcome, "history:domain_events_title", rows);
    let rows = tx
        .execute(
            "UPDATE domain_events SET stream_id = {}
              WHERE stream_kind = 'title' AND stream_id = {}",
            &[
                SqlArg::Text(map.destination_title_id.clone()),
                SqlArg::Text(map.source_title_id.clone()),
            ],
        )
        .await?;
    record(outcome, "history:domain_events_stream", rows);
    Ok(())
}

/// Whether blocklist row `d` holds an identity of blocklist row `s` that one
/// of the blocklist's unique indexes keeps to one row per title: the info
/// hash, the indexer and release name of a row without one, or the content
/// identity. Plain `=` matches those indexes, which treat NULLs as distinct.
fn blocklist_identity_match(s: &str, d: &str) -> String {
    format!(
        "({} OR {})",
        blocklist_release_match(s, d),
        blocklist_content_match(s, d)
    )
}

/// `d` holds the release identity of `s`: its info hash, or its indexer and
/// release name when neither row has a hash.
fn blocklist_release_match(s: &str, d: &str) -> String {
    format!(
        "(({s}.info_hash IS NOT NULL AND {d}.info_hash = {s}.info_hash)
          OR ({s}.info_hash IS NULL AND {s}.release_name IS NOT NULL
              AND {d}.info_hash IS NULL AND {d}.release_name IS NOT NULL
              AND {d}.indexer_id = {s}.indexer_id
              AND {d}.normalized_release_name = {s}.normalized_release_name))"
    )
}

/// `d` holds the content identity of `s`.
fn blocklist_content_match(s: &str, d: &str) -> String {
    format!(
        "({s}.content_sample_blake3 IS NOT NULL
          AND {d}.content_sample_blake3 = {s}.content_sample_blake3
          AND {d}.content_scheme = {s}.content_scheme
          AND {d}.content_size_bytes = {s}.content_size_bytes
          AND {d}.content_sample_bytes = {s}.content_sample_bytes)"
    )
}

/// Carry the source title's blocklist and media issues to the destination,
/// so a merge keeps bad-file marks, the import content gate and the reports
/// behind them. Runs before the source title retires: `blocklist` cascades
/// from `titles`, and the bad-file marks on `media_files` and `media_issues`
/// are `ON DELETE SET NULL`.
///
/// A source row holding an identity the destination already holds cannot
/// move without breaking a unique index. Its partner is the destination row
/// holding its content identity when there is one, so the gate and marks land
/// where the content is, and otherwise the row holding its release identity;
/// each index keeps one such row per title, so the choice does not depend on
/// row ids. The partner takes the
/// source row's content identity when it has none and no destination row
/// holds it. Then each colliding row keeps whatever identity the destination
/// still lacks:
///
/// - content no destination row holds: the row moves as a content row, with
///   the release identity the destination already holds cleared, and keeps
///   its own gate, marks and reports;
/// - a release the destination lacks, with content it holds: marks and
///   reports point at the partner, the partner's gate turns on when the
///   source row's was on (never off), and the row moves as a release-only
///   row;
/// - nothing the destination lacks: marks, reports and gate go to the
///   partner as above, and the row is dropped.
///
/// Every other source row moves as it is.
async fn carry_blocklist_and_media_issues(
    tx: &mut SqlTx<'_>,
    map: &MergeIdentityMap,
    outcome: &mut MergeOutcome,
) -> AppResult<()> {
    let source = || SqlArg::Text(map.source_title_id.clone());
    let destination = || SqlArg::Text(map.destination_title_id.clone());
    let colliding = format!(
        "SELECT s.id FROM blocklist s
          WHERE s.title_id = {{}}
            AND EXISTS (SELECT 1 FROM blocklist d WHERE d.title_id = {{}} AND {})",
        blocklist_identity_match("s", "d")
    );
    // The partner of source row `s`: the destination row holding its
    // content, else the one holding its release. Binds the destination twice.
    let partner_of = |s: &str| {
        format!(
            "COALESCE((SELECT MIN(pd.id) FROM blocklist pd
                        WHERE pd.title_id = {{}} AND {}),
                      (SELECT MIN(pd.id) FROM blocklist pd
                        WHERE pd.title_id = {{}} AND {}))",
            blocklist_content_match(s, "pd"),
            blocklist_release_match(s, "pd")
        )
    };
    let partner_of_referenced = |column: &str| {
        format!(
            "SELECT {} FROM blocklist s WHERE s.id = {column}",
            partner_of("s")
        )
    };

    // `blocklist.id` below is the row being updated: every inner read of the
    // table is aliased.
    let is_partner_of_s = format!("blocklist.id = {}", partner_of("s"));
    // The source row whose content identity the partner takes.
    let identity_donor = format!(
        "(SELECT MIN(s.id) FROM blocklist s
           WHERE s.title_id = {{}} AND s.content_sample_blake3 IS NOT NULL
             AND {is_partner_of_s}
             AND NOT EXISTS (SELECT 1 FROM blocklist hd
                              WHERE hd.title_id = {{}}
                                AND hd.content_sample_blake3 = s.content_sample_blake3
                                AND hd.content_scheme = s.content_scheme
                                AND hd.content_size_bytes = s.content_size_bytes
                                AND hd.content_sample_bytes = s.content_sample_bytes))"
    );
    let donor_column = |column: &str| {
        format!("(SELECT c.{column} FROM blocklist c WHERE c.id = {identity_donor})")
    };
    let donor_args = || [source(), destination(), destination(), destination()];
    let mut args = Vec::new();
    for _ in 0..4 {
        args.extend(donor_args());
    }
    args.push(destination());
    args.extend(donor_args());
    let rows = tx
        .execute(
            &format!(
                "UPDATE blocklist
                    SET content_scheme = {},
                        content_size_bytes = {},
                        content_sample_bytes = {},
                        content_sample_blake3 = {}
                  WHERE title_id = {{}} AND content_sample_blake3 IS NULL
                    AND {identity_donor} IS NOT NULL",
                donor_column("content_scheme"),
                donor_column("content_size_bytes"),
                donor_column("content_sample_bytes"),
                donor_column("content_sample_blake3"),
            ),
            &args,
        )
        .await?;
    record(outcome, "blocklist:content_identities", rows);

    // A row whose content no destination row holds survives as a content
    // row. Its release identity is on the destination already, so clearing
    // it keeps the row clear of the release and hash indexes; it then no
    // longer collides and moves below with its own gate, marks and reports.
    let rows = tx
        .execute(
            &format!(
                "UPDATE blocklist
                    SET info_hash = NULL, release_name = NULL,
                        normalized_release_name = '', indexer_id = ''
                  WHERE title_id = {{}} AND content_sample_blake3 IS NOT NULL
                    AND NOT EXISTS (SELECT 1 FROM blocklist hc
                                     WHERE hc.title_id = {{}} AND {})
                    AND EXISTS (SELECT 1 FROM blocklist hr
                                 WHERE hr.title_id = {{}} AND {})",
                blocklist_content_match("blocklist", "hc"),
                blocklist_release_match("blocklist", "hr"),
            ),
            &[source(), destination(), destination()],
        )
        .await?;
    record(outcome, "blocklist:content_rows_kept", rows);

    let rows = tx
        .execute(
            &format!(
                "UPDATE media_files
                    SET bad_file_blocklist_id = ({})
                  WHERE bad_file_blocklist_id IN ({colliding})",
                partner_of_referenced("media_files.bad_file_blocklist_id")
            ),
            &[destination(), destination(), source(), destination()],
        )
        .await?;
    record(outcome, "blocklist:media_files_marks", rows);
    let rows = tx
        .execute(
            &format!(
                "UPDATE media_issues
                    SET blocklist_id = ({})
                  WHERE blocklist_id IN ({colliding})",
                partner_of_referenced("media_issues.blocklist_id")
            ),
            &[destination(), destination(), source(), destination()],
        )
        .await?;
    record(outcome, "blocklist:media_issues_links", rows);

    let rows = tx
        .execute(
            &format!(
                "UPDATE blocklist SET content_blocks_imports = {{}}
                  WHERE title_id = {{}} AND content_blocks_imports = {{}}
                    AND EXISTS (SELECT 1 FROM blocklist s
                                 WHERE s.title_id = {{}} AND s.content_blocks_imports = {{}}
                                   AND {is_partner_of_s})"
            ),
            &[
                SqlArg::Bool(true),
                destination(),
                SqlArg::Bool(false),
                source(),
                SqlArg::Bool(true),
                destination(),
                destination(),
            ],
        )
        .await?;
    record(outcome, "blocklist:import_gates", rows);

    // A row whose content the destination holds but whose release it lacks
    // keeps the release as a release-only row; its content and gate went to
    // the partner above. It then no longer collides and moves below.
    let rows = tx
        .execute(
            &format!(
                "UPDATE blocklist
                    SET content_scheme = NULL, content_size_bytes = NULL,
                        content_sample_bytes = NULL, content_sample_blake3 = NULL,
                        content_blocks_imports = {{}}
                  WHERE title_id = {{}} AND content_sample_blake3 IS NOT NULL
                    AND (info_hash IS NOT NULL OR release_name IS NOT NULL)
                    AND EXISTS (SELECT 1 FROM blocklist hc
                                 WHERE hc.title_id = {{}} AND {})
                    AND NOT EXISTS (SELECT 1 FROM blocklist hr
                                     WHERE hr.title_id = {{}} AND {})",
                blocklist_content_match("blocklist", "hc"),
                blocklist_release_match("blocklist", "hr"),
            ),
            &[SqlArg::Bool(false), source(), destination(), destination()],
        )
        .await?;
    record(outcome, "blocklist:release_rows_kept", rows);

    let rows = tx
        .execute(
            &format!(
                "DELETE FROM blocklist
                  WHERE title_id = {{}}
                    AND EXISTS (SELECT 1 FROM blocklist d WHERE d.title_id = {{}} AND {})",
                blocklist_identity_match("blocklist", "d")
            ),
            &[source(), destination()],
        )
        .await?;
    record(outcome, "blocklist:collapsed", rows);
    let rows = tx
        .execute(
            "UPDATE blocklist SET title_id = {} WHERE title_id = {}",
            &[destination(), source()],
        )
        .await?;
    record(outcome, "blocklist:blocklist", rows);

    // The source's reports: their episode and film-link ids move through the
    // merge's maps, and only a report whose ids changed is rewritten.
    let issues = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT id, affected_episode_ids_json, affected_series_movie_link_ids_json
           FROM media_issues WHERE title_id = {}",
        &[source()],
    )
    .await?;
    // A report's episode ids are kept sorted and distinct, which is how its
    // file's episodes are compared with them later; the destination ids are
    // put back in that order.
    let remap = |json: &str, ids: &std::collections::BTreeMap<String, String>, sorted: bool| {
        let Ok(mut values) = scryer_codec::json::from_str::<Vec<String>>(json) else {
            return None;
        };
        let mut changed = false;
        for value in &mut values {
            if let Some(destination) = ids.get(value.as_str()) {
                *value = destination.clone();
                changed = true;
            }
        }
        if changed && sorted {
            values.sort_unstable();
            values.dedup();
        }
        changed.then(|| scryer_codec::json::to_string(&values).unwrap_or_else(|_| json.to_string()))
    };
    let mut rewritten = 0u64;
    for issue in &issues {
        let episodes = issue.text("affected_episode_ids_json")?;
        let links = issue.text("affected_series_movie_link_ids_json")?;
        let new_episodes = remap(&episodes, &map.episodes, true);
        let new_links = remap(&links, &map.series_movie_links, false);
        if new_episodes.is_none() && new_links.is_none() {
            continue;
        }
        rewritten += tx
            .execute(
                "UPDATE media_issues
                    SET affected_episode_ids_json = {}, affected_series_movie_link_ids_json = {}
                  WHERE id = {}",
                &[
                    SqlArg::Text(new_episodes.unwrap_or(episodes)),
                    SqlArg::Text(new_links.unwrap_or(links)),
                    SqlArg::Text(issue.text("id")?),
                ],
            )
            .await?;
    }
    record(outcome, "media_issues:affected_ids", rewritten);
    let rows = tx
        .execute(
            "UPDATE media_issues
                SET title_id = {},
                    library_id = COALESCE((SELECT library_id FROM titles WHERE id = {}),
                                          library_id)
              WHERE title_id = {}",
            &[destination(), destination(), source()],
        )
        .await?;
    record(outcome, "media_issues:media_issues", rows);
    Ok(())
}

/// Remap the identity-bearing fields inside one decoded payload. Returns
/// whether anything changed, so an untouched event is not re-encoded.
///
/// `collection_id` rides along with `episode_ids` because it is in the same
/// payloads and its ids move in the same map. File ids are deliberately
/// untouched: `media_files.id` is stable across a merge.
fn remap_payload_ids(payload: &mut Value, map: &MergeIdentityMap) -> bool {
    let Some(data) = payload.get_mut("data").and_then(Value::as_object_mut) else {
        return false;
    };
    let mut changed = false;
    if let Some(Value::Array(values)) = data.get_mut("episode_ids") {
        for value in values.iter_mut() {
            let Some(current) = value.as_str() else {
                continue;
            };
            if let Some(destination) = map.episodes.get(current) {
                *value = Value::String(destination.clone());
                changed = true;
            }
        }
    }
    if let Some(value) = data.get_mut("collection_id")
        && let Some(current) = value.as_str()
        && let Some(destination) = map.collections.get(current)
    {
        *value = Value::String(destination.clone());
        changed = true;
    }
    changed
}

/// Retire every source-title record that is deliberately dropped by a merge.
/// The candidate graph is removed from leaf to root, preserving exact preview
/// and outcome counts for lifecycle action evidence despite its cascades.
async fn purge_title_dependent_records(
    tx: &mut SqlTx<'_>,
    map: &MergeIdentityMap,
    current_operation_id: Option<&str>,
    outcome: &mut MergeOutcome,
) -> AppResult<()> {
    // The source's media requests retire below, and their monitor selections
    // have no foreign key to go with them.
    let removed =
        delete_monitor_selections_for_requests_created_title_tx(tx, &map.source_title_id).await?;
    record(outcome, "retire:monitor_selections_media_request", removed);
    // The source's manual-import selections retire below, and their candidates
    // have no foreign key to go with them.
    let removed = tx
        .execute(
            &format!(
                "DELETE FROM {MANUAL_IMPORT_SELECTION_CANDIDATES_TABLE}
                  WHERE selection_id IN (
                      SELECT id FROM manual_import_selections WHERE title_id = {{}}
                  )"
            ),
            &[SqlArg::Text(map.source_title_id.clone())],
        )
        .await?;
    record(
        outcome,
        &format!("retire:{MANUAL_IMPORT_SELECTION_CANDIDATES_TABLE}"),
        removed,
    );
    for (table, column) in DROPPED_TITLE_TABLES {
        let removed = if *table == OPERATION_VERIFICATIONS_TABLE {
            // The merging operation's own proofs stay: its cleanup step, which
            // runs after this transaction, drops a source copy only when it
            // finds the row that verified it.
            tx.execute(
                &format!("DELETE FROM {table} WHERE {column} = {{}} AND operation_id <> {{}}"),
                &[
                    SqlArg::Text(map.source_title_id.clone()),
                    SqlArg::Text(current_operation_id.unwrap_or("").to_string()),
                ],
            )
            .await?
        } else {
            tx.execute(
                &format!("DELETE FROM {table} WHERE {column} = {{}}"),
                &[SqlArg::Text(map.source_title_id.clone())],
            )
            .await?
        };
        record(outcome, &format!("retire:{table}"), removed);
    }
    for table in DROPPED_CANDIDATE_CHILD_TABLES {
        let removed = tx
            .execute(
                &format!(
                    "DELETE FROM {table}
                      WHERE candidate_id IN (
                          SELECT id FROM lifecycle_candidates WHERE title_id = {{}}
                      )"
                ),
                &[SqlArg::Text(map.source_title_id.clone())],
            )
            .await?;
        record(outcome, &format!("retire:{table}"), removed);
    }
    let removed = tx
        .execute(
            "DELETE FROM lifecycle_candidates WHERE title_id = {}",
            &[SqlArg::Text(map.source_title_id.clone())],
        )
        .await?;
    record(outcome, "retire:lifecycle_candidates", removed);
    Ok(())
}

/// Step 3. The source title row goes after its logical dependents have retired,
/// and any remaining foreign-key dependents go with it.
async fn retire_source_title(
    tx: &mut SqlTx<'_>,
    map: &MergeIdentityMap,
    outcome: &mut MergeOutcome,
) -> AppResult<()> {
    // `monitor_selections` has no foreign key to the title, so its rows are
    // cleared the way a title delete clears them.
    let removed = delete_monitor_selection_tx(tx, OWNER_KIND_TITLE, &map.source_title_id).await?;
    record(outcome, "retire:monitor_selections_title", removed);
    let removed = tx
        .execute(
            "DELETE FROM titles WHERE id = {}",
            &[SqlArg::Text(map.source_title_id.clone())],
        )
        .await?;
    if removed == 0 {
        return Err(AppError::Repository(format!(
            "source title {} was already gone",
            map.source_title_id
        )));
    }
    record(outcome, "retire:titles", removed);
    Ok(())
}

#[cfg(test)]
mod tests;
