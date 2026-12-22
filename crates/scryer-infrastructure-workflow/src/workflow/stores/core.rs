use std::collections::HashSet;

use chrono::{DateTime, Utc};
use scryer_application::{
    AcquisitionScopeStatus, AppError, AppResult, ClientJobLocator, DownloadQueueCommandRecord,
    DownloadSubmission, DownloadSubmissionActorSnapshot, DownloadSubmissionIdentity,
    ExternalImportMonitorSnapshotChunk, ExternalImportMonitorSnapshotEntryKind, ImportArtifact,
    JobKey, JobProgressUnit, JobRunActivity, JobRunProgress, JobRunRecord, JobRunStatus,
    JobRunSubject, JobRunsOn, JobTriggerSource, PendingReleaseStatus, SubmissionScope,
    SuccessfulGrabCommit, TitleHistoryConditions, TitleHistoryTitleScope, TitleSqlPredicate,
    WorkflowOperationInfo,
};
use scryer_domain::download_identity::DownloadId;
use scryer_domain::{
    DomainEvent, DomainEventActorKind, DomainEventFilter, DomainEventStream, DomainEventType,
    DownloadQueueCommandAction, DownloadQueueDeleteStatus, Id, ImportRecord, ImportSkipReason,
    ImportStatus, ImportTransferPhase, ImportType, MediaFacet, MediaFileDeletedReason,
    NewDomainEvent, TitleHistoryEventType,
};
use scryer_infrastructure_sql::domain_event_payload::{
    DomainEventPayloadEncoder, decode_domain_event_payload, derive_domain_event_projections,
};
use serde_json::Value as JsonValue;
use sqlx::{Row, types::Json};

use crate::queries::sql_runtime::{
    SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore, TitleSqlCondition, repo_err,
};
use crate::types::WorkflowOperationRecord;
use scryer_application::transcoding::jobs::{facts_from_stored, facts_to_stored};

use super::download_submission_store::{
    BindingClaim, claim_or_create_binding_download_id_tx, download_is_over_tx,
};

pub const DOMAIN_EVENT_COLUMNS: &str = "sequence, event_id, occurred_at, actor_kind, actor_user_id, actor_display_name, title_id, facet, correlation_id, causation_id, schema_version, stream_kind, stream_id, event_type, payload_json, import_status, media_file_delete_reason, download_id";
/// Every column of a stored event except its payload.
const DOMAIN_EVENT_ENVELOPE_COLUMNS: &str = "sequence, event_id, occurred_at, actor_kind, actor_user_id, actor_display_name, title_id, facet, correlation_id, causation_id, schema_version, stream_kind, stream_id";
/// The insert half of an append. Both append paths bolt `RETURNING
/// {DOMAIN_EVENT_ENVELOPE_COLUMNS}` onto it so the stored row — above all the
/// generated `sequence` — comes back from the insert instead of a follow-up
/// `SELECT`.
const APPEND_DOMAIN_EVENT_INSERT_SQL: &str = "INSERT INTO domain_events (
            event_id, occurred_at, actor_kind, actor_user_id, actor_display_name,
            title_id, facet, correlation_id, causation_id, schema_version,
            stream_kind, stream_id, event_type, payload_json, import_status,
            media_file_delete_reason, download_id, import_skip_reason,
            media_request_id
         ) VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})";
pub const DOWNLOAD_SUBMISSION_COLUMNS: &str = "id, title_id, facet, download_client_id, download_client_type, download_client_item_id, source_hint, source_provider_id, source_provider_name, source_kind, source_title, info_hash, release_size_bytes, release_listing_json, request_signature, purpose, episode_id, collection_id, series_movie_link_id, profile_slot";
pub const IMPORT_COLUMNS: &str = "id, source_client_id, source_system, source_ref, import_type, status, payload_json, result_json, download_id, import_transfer_phase, import_transfer_bytes, import_transfer_total_bytes, import_transfer_started_at, import_transfer_updated_at, started_at, finished_at, created_at, updated_at";
pub const DOWNLOAD_QUEUE_COMMAND_COLUMNS: &str = "id, action, canonical_download_id, client_id, client_type, download_client_item_id, is_history, remove_data, status, error_text, requested_by_user_id, started_at, finished_at, created_at, updated_at";

#[derive(Clone)]
pub struct NewWorkflowOperation {
    pub operation_type: String,
    pub status: String,
    pub job_key: Option<String>,
    pub trigger_source: Option<String>,
    pub actor_user_id: Option<String>,
    pub progress_json: Option<String>,
    pub summary_json: Option<String>,
    pub summary_text: Option<String>,
    pub error_text: Option<String>,
    pub started_at: Option<String>,
    pub completed_at: Option<String>,
    pub activity: JobRunActivity,
}

pub async fn append_domain_events(
    datastore: &StoreDatastore,
    events: Vec<NewDomainEvent>,
) -> AppResult<Vec<DomainEvent>> {
    append_domain_events_with_replay(datastore, events, false).await
}

pub async fn append_domain_events_once(
    datastore: &StoreDatastore,
    events: Vec<NewDomainEvent>,
) -> AppResult<Vec<DomainEvent>> {
    append_domain_events_with_replay(datastore, events, true).await
}

async fn append_domain_events_with_replay(
    datastore: &StoreDatastore,
    events: Vec<NewDomainEvent>,
    allow_replay: bool,
) -> AppResult<Vec<DomainEvent>> {
    // Serializing and compressing payloads is the expensive part of an
    // append, so it happens before the writer gate is taken. The transaction
    // only binds the prepared values, and a busy retry reuses them.
    let prepared: std::sync::Arc<[PreparedDomainEvent]> =
        prepare_domain_events(events).await?.into();
    SqlRuntime::run_in_transaction(datastore, "append_domain_events", move |tx| {
        let prepared = std::sync::Arc::clone(&prepared);
        Box::pin(async move {
            let mut out = Vec::with_capacity(prepared.len());
            for event in prepared.iter() {
                // `ON CONFLICT DO NOTHING` returns no row for an event that is
                // already stored, so the replay path still reads that one back.
                let stored = match insert_prepared_domain_event_tx(tx, event, allow_replay).await? {
                    Some(stored) => stored,
                    None => fetch_domain_event_by_event_id(SqlExec::Tx(tx), &event.event_id)
                        .await?
                        .ok_or_else(|| {
                            AppError::Repository("failed to reload inserted domain event".into())
                        })?,
                };
                out.push(stored);
            }
            Ok(out)
        })
    })
    .await
}

pub async fn append_domain_event_tx(
    tx: &mut SqlTx<'_>,
    event: NewDomainEvent,
) -> AppResult<DomainEvent> {
    let prepared = prepare_domain_event(&event)?;
    append_prepared_domain_event_tx(tx, &prepared).await
}

/// Appends an event prepared with [`prepare_domain_event`]. A caller that
/// holds the event before it opens its transaction prepares it there, so the
/// transaction only binds and inserts.
pub async fn append_prepared_domain_event_tx(
    tx: &mut SqlTx<'_>,
    event: &PreparedDomainEvent,
) -> AppResult<DomainEvent> {
    insert_prepared_domain_event_tx(tx, event, false)
        .await?
        .ok_or_else(|| AppError::Repository("failed to reload inserted domain event".into()))
}

/// One domain event ready to store: the values its insert binds, and the
/// payload as a read of the stored row returns it.
pub struct PreparedDomainEvent {
    event_id: String,
    insert_args: Vec<SqlArg>,
    /// Deserialized from the JSON the stored bytes decode to, not copied from
    /// the input: JSON text does not promise to round-trip every value, and an
    /// append must return what a later read returns.
    stored_payload: scryer_domain::DomainEventPayload,
}

/// Batches up to this size are prepared on the calling task. Nearly every
/// append carries one event, and a hand-off to the blocking pool costs more
/// than serializing and compressing a few small payloads.
const DOMAIN_EVENT_PREPARE_INLINE_MAX: usize = 16;

/// Events prepared per blocking call for a larger batch. Bounding the call
/// keeps one batch from holding a blocking thread for its whole length.
const DOMAIN_EVENT_PREPARE_CHUNK: usize = 256;

/// Prepares every event, in order, with one zstd context per run. The first
/// event that cannot be prepared fails the batch, as it always has.
async fn prepare_domain_events(events: Vec<NewDomainEvent>) -> AppResult<Vec<PreparedDomainEvent>> {
    if events.len() <= DOMAIN_EVENT_PREPARE_INLINE_MAX {
        let mut encoder = DomainEventPayloadEncoder::new();
        return events
            .iter()
            .map(|event| prepare_domain_event_with(event, &mut encoder))
            .collect();
    }
    let mut prepared = Vec::with_capacity(events.len());
    let mut remaining = events.into_iter();
    loop {
        let chunk = remaining
            .by_ref()
            .take(DOMAIN_EVENT_PREPARE_CHUNK)
            .collect::<Vec<_>>();
        if chunk.is_empty() {
            return Ok(prepared);
        }
        let chunk_prepared = tokio::task::spawn_blocking(move || {
            let mut encoder = DomainEventPayloadEncoder::new();
            chunk
                .iter()
                .map(|event| prepare_domain_event_with(event, &mut encoder))
                .collect::<AppResult<Vec<_>>>()
        })
        .await
        .map_err(|error| {
            AppError::Repository(format!("domain event preparation task failed: {error}"))
        })??;
        prepared.extend(chunk_prepared);
    }
}

pub fn prepare_domain_event(event: &NewDomainEvent) -> AppResult<PreparedDomainEvent> {
    prepare_domain_event_with(event, &mut DomainEventPayloadEncoder::new())
}

/// The payload is serialized to a value once; its compact bytes are written
/// once and compressed through `encoder`, and the stored payload is read back
/// from that same value whenever a parse of the bytes would read it unchanged.
fn prepare_domain_event_with(
    event: &NewDomainEvent,
    encoder: &mut DomainEventPayloadEncoder,
) -> AppResult<PreparedDomainEvent> {
    let payload = serde_json::to_value(&event.payload).map_err(repo_err)?;
    let event_type = event.payload.event_type().as_str();
    let projections = derive_domain_event_projections(event_type, &payload);
    let (encoded_payload, stored_json) =
        encoder.encode_with_stored_json(payload).map_err(|error| {
            AppError::Repository(format!(
                "failed to encode domain event {} ({event_type}): {error}",
                event.event_id
            ))
        })?;
    let stored_payload = serde_json::from_value(stored_json).map_err(|error| {
        AppError::Repository(format!(
            "failed to deserialize domain event {} ({event_type}): {error}",
            event.event_id
        ))
    })?;
    Ok(PreparedDomainEvent {
        event_id: event.event_id.clone(),
        insert_args: vec![
            SqlArg::Text(event.event_id.clone()),
            SqlArg::Timestamp(event.occurred_at),
            SqlArg::Text(event.actor_kind.as_str().to_string()),
            SqlArg::OptText(event.actor_user_id.clone()),
            SqlArg::Text(event.actor_display_name.clone()),
            SqlArg::OptText(event.title_id.clone()),
            SqlArg::OptText(event.facet.as_ref().map(|facet| facet.as_str().to_string())),
            SqlArg::OptText(event.correlation_id.clone()),
            SqlArg::OptText(event.causation_id.clone()),
            SqlArg::I32(event.schema_version),
            SqlArg::Text(event.stream.kind().to_string()),
            SqlArg::OptText(event.stream.identifier().map(str::to_string)),
            SqlArg::Text(event_type.to_string()),
            SqlArg::OptBytes(Some(encoded_payload)),
            SqlArg::OptText(projections.import_status),
            SqlArg::OptText(projections.media_file_delete_reason),
            SqlArg::OptText(projections.download_id),
            SqlArg::OptText(projections.import_skip_reason),
            SqlArg::OptText(projections.media_request_id),
        ],
        stored_payload,
    })
}

/// Inserts a prepared event and returns it as stored, or `None` when
/// `allow_replay` met an event that is already stored. The envelope comes
/// back from the insert, above all the generated `sequence`; the payload is
/// the prepared one, so the bytes just written are not decoded again inside
/// the transaction.
async fn insert_prepared_domain_event_tx(
    tx: &mut SqlTx<'_>,
    event: &PreparedDomainEvent,
    allow_replay: bool,
) -> AppResult<Option<DomainEvent>> {
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &[
            APPEND_DOMAIN_EVENT_INSERT_SQL,
            if allow_replay {
                " ON CONFLICT(event_id) DO NOTHING"
            } else {
                ""
            },
            " RETURNING ",
            DOMAIN_EVENT_ENVELOPE_COLUMNS,
        ]
        .concat(),
        &event.insert_args,
    )
    .await?
    .map(|row| domain_event_from_envelope_row(&row, event.stored_payload.clone()))
    .transpose()
}

/// Moves one wanted item to a status. Binds: status, last search
/// (timestamp text), grabbed release, updated at, id.
pub const UPDATE_WANTED_ITEM_STATUS_SQL: &str = "UPDATE wanted_items
    SET status = {}, last_search_at = {}, grabbed_release = {}, updated_at = {}
    WHERE id = {}";

/// Moves one pending release to a status. Binds: status, grabbed at
/// (timestamp text), id.
pub const UPDATE_PENDING_RELEASE_STATUS_SQL: &str =
    "UPDATE pending_releases SET status = {}, grabbed_at = {} WHERE id = {}";

/// [`UPDATE_PENDING_RELEASE_STATUS_SQL`] only while the release is still in
/// the expected status. Binds: status, grabbed at, id, expected status.
pub const COMPARE_AND_SET_PENDING_RELEASE_STATUS_SQL: &str =
    "UPDATE pending_releases SET status = {}, grabbed_at = {} WHERE id = {} AND status = {}";

pub async fn commit_successful_grab_tx(
    tx: &mut SqlTx<'_>,
    commit: &SuccessfulGrabCommit,
) -> AppResult<()> {
    let mut wanted_item_ids = commit.covered_wanted_item_ids.clone();
    if !wanted_item_ids
        .iter()
        .any(|id| id == &commit.wanted_item_id)
    {
        wanted_item_ids.push(commit.wanted_item_id.clone());
    }
    wanted_item_ids.sort();
    wanted_item_ids.dedup();

    for wanted_item_id in &wanted_item_ids {
        let last_search_at = tx.opt_timestamp_text_arg(commit.last_search_at.as_deref())?;
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            UPDATE_WANTED_ITEM_STATUS_SQL,
            &[
                SqlArg::Text(AcquisitionScopeStatus::Grabbed.as_str().to_string()),
                last_search_at,
                SqlArg::Text(commit.grabbed_release.clone()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(wanted_item_id.clone()),
            ],
        )
        .await?;
    }

    if let Some(pending_release_id) = commit.grabbed_pending_release_id.as_deref() {
        let grabbed_at = tx.opt_timestamp_text_arg(commit.grabbed_at.as_deref())?;
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            UPDATE_PENDING_RELEASE_STATUS_SQL,
            &[
                SqlArg::Text(PendingReleaseStatus::Grabbed.as_str().to_string()),
                grabbed_at,
                SqlArg::Text(pending_release_id.to_string()),
            ],
        )
        .await?;
    }

    for wanted_item_id in &wanted_item_ids {
        match commit.grabbed_pending_release_id.as_deref() {
            Some(except_id) => {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE pending_releases
                     SET status = 'superseded'
                     WHERE wanted_item_id = {}
                       AND id != {}
                       AND status = 'waiting'",
                    &[
                        SqlArg::Text(wanted_item_id.clone()),
                        SqlArg::Text(except_id.to_string()),
                    ],
                )
                .await?;
            }
            None => {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE pending_releases
                     SET status = 'superseded'
                     WHERE wanted_item_id = {}
                       AND status = 'waiting'",
                    &[SqlArg::Text(wanted_item_id.clone())],
                )
                .await?;
            }
        }
    }
    Ok(())
}

pub async fn record_download_submission_tx(
    tx: &mut SqlTx<'_>,
    submission: &DownloadSubmission,
) -> AppResult<Option<DownloadId>> {
    record_download_submission_tx_inner(tx, submission).await
}

async fn ensure_submission_download_tx(
    tx: &mut SqlTx<'_>,
    submission: &DownloadSubmission,
    origin: &str,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO downloads (id, origin, created_at)
         VALUES ({}, {}, {})
         ON CONFLICT(id) DO NOTHING",
        &[
            SqlArg::Text(submission.download_id.to_string()),
            SqlArg::Text(origin.to_string()),
            SqlArg::Timestamp(Utc::now()),
        ],
    )
    .await?;
    Ok(())
}

/// The columns a recorded submission writes, in the order of
/// [`download_submission_insert_args`].
const DOWNLOAD_SUBMISSION_INSERT_COLUMNS: &str = "id, title_id, facet, download_client_id,
    download_client_type, download_client_item_id, source_hint, source_provider_id,
    source_provider_name, source_kind, source_title, info_hash, release_size_bytes,
    release_listing_json, request_signature, purpose, episode_id, collection_id,
    series_movie_link_id, profile_slot";
const DOWNLOAD_SUBMISSION_INSERT_VALUES: &str =
    "{}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}";

/// The binds for [`DOWNLOAD_SUBMISSION_INSERT_COLUMNS`]: the client item and
/// the scope (episode, collection, series-movie link) come from the caller.
fn download_submission_insert_args(
    submission: &DownloadSubmission,
    download_client_id: String,
    download_client_item_id: SqlArg,
    (episode_id, collection_id, series_movie_link_id): (Option<&str>, Option<&str>, Option<&str>),
) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(submission.download_id.to_string()),
        SqlArg::Text(submission.title_id.clone()),
        SqlArg::Text(submission.facet.clone()),
        SqlArg::Text(download_client_id),
        SqlArg::Text(submission.download_client_type.clone()),
        download_client_item_id,
        SqlArg::OptText(submission.source_hint.clone()),
        SqlArg::OptText(submission.source_provider_id.clone()),
        SqlArg::OptText(submission.source_provider_name.clone()),
        SqlArg::OptText(
            submission
                .source_kind
                .map(|value| value.as_str().to_string()),
        ),
        SqlArg::OptText(submission.source_title.clone()),
        SqlArg::OptText(submission.info_hash.clone()),
        SqlArg::OptI64(submission.release_size_bytes),
        SqlArg::OptText(submission.release_listing_json.clone()),
        SqlArg::OptText(submission.request_signature.clone()),
        SqlArg::Text(submission.purpose.as_str().to_string()),
        SqlArg::OptText(episode_id.map(str::to_string)),
        SqlArg::OptText(collection_id.map(str::to_string)),
        SqlArg::OptText(series_movie_link_id.map(str::to_string)),
        SqlArg::Text(submission.profile_slot.as_str().to_string()),
    ]
}

/// Persist a submit whose HTTP request may have reached the client but whose
/// response never supplied a native client item identifier. The row remains
/// deliberately unbound so legacy tuple readers cannot mistake it for a
/// tracked client job. Over a grab's pending intent it only fills in the
/// client the error named, which the intent could not know.
pub async fn record_ambiguous_download_submission_tx(
    tx: &mut SqlTx<'_>,
    submission: &DownloadSubmission,
) -> AppResult<()> {
    let download_client_id = normalize_download_client_id(submission.download_client_id.as_deref());
    let canonical_id = submission.download_id.to_string();
    let client_config_id = submission
        .download_client_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let client_type_snapshot = (!submission.download_client_type.trim().is_empty())
        .then(|| submission.download_client_type.clone());
    let client_name_snapshot = if let Some(client_config_id) = client_config_id.as_deref() {
        SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            "SELECT name FROM download_clients WHERE id = {} LIMIT 1",
            &[SqlArg::Text(client_config_id.to_string())],
        )
        .await?
        .map(|row| row.text("name"))
        .transpose()?
        .or_else(|| client_type_snapshot.clone())
    } else {
        client_type_snapshot.clone()
    };
    let now = Utc::now();
    let origin = if submission.title_id.trim().is_empty() {
        "foreign_observation"
    } else {
        "scryer_submission"
    };

    ensure_submission_download_tx(tx, submission, origin).await?;

    let mut args = download_submission_insert_args(
        submission,
        download_client_id,
        SqlArg::OptText(None),
        (None, None, None),
    );
    args.push(SqlArg::OptText(Some(submission.download_id.to_wire())));
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "INSERT INTO download_submissions ({DOWNLOAD_SUBMISSION_INSERT_COLUMNS}, download_id)
             VALUES ({DOWNLOAD_SUBMISSION_INSERT_VALUES}, {{}})
             ON CONFLICT(id) DO UPDATE
         SET download_client_id = CASE
                 WHEN TRIM(COALESCE(download_submissions.download_client_id, '')) = ''
                 THEN excluded.download_client_id
                 ELSE download_submissions.download_client_id
             END,
             download_client_type = CASE
                 WHEN TRIM(COALESCE(download_submissions.download_client_type, '')) = ''
                 THEN excluded.download_client_type
                 ELSE download_submissions.download_client_type
             END
         WHERE download_submissions.download_client_item_id IS NULL"
        ),
        &args,
    )
    .await?;

    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO download_client_bindings
         (download_id, client_config_id, client_type_snapshot, client_name_snapshot,
          native_item_id, created_at, ended_at)
         VALUES ({}, {}, {}, {}, {}, {}, {})
         ON CONFLICT(download_id) DO UPDATE
         SET client_config_id = CASE
                 WHEN TRIM(COALESCE(download_client_bindings.client_config_id, '')) = ''
                 THEN excluded.client_config_id
                 ELSE download_client_bindings.client_config_id
             END,
             client_type_snapshot = CASE
                 WHEN TRIM(COALESCE(download_client_bindings.client_type_snapshot, '')) = ''
                 THEN excluded.client_type_snapshot
                 ELSE download_client_bindings.client_type_snapshot
             END,
             client_name_snapshot = CASE
                 WHEN TRIM(COALESCE(download_client_bindings.client_name_snapshot, '')) = ''
                 THEN excluded.client_name_snapshot
                 ELSE download_client_bindings.client_name_snapshot
             END
         WHERE download_client_bindings.native_item_id IS NULL
           AND download_client_bindings.ended_at IS NULL",
        &[
            SqlArg::Text(canonical_id),
            SqlArg::OptText(client_config_id),
            SqlArg::OptText(client_type_snapshot),
            SqlArg::OptText(client_name_snapshot),
            SqlArg::OptText(None),
            SqlArg::Timestamp(now),
            SqlArg::OptTimestamp(None),
        ],
    )
    .await?;
    Ok(())
}

/// Persist a grab's intent before its mutation reaches any client: the same
/// unbound row an ambiguous submit leaves, plus the grab's scope, so a client
/// job that finishes before the client answers already resolves to its title,
/// purpose and scope. Acceptance binds and completes this row; a definitive
/// refusal withdraws it through [`withdraw_pending_download_submission_tx`].
pub async fn record_pending_download_submission_tx(
    tx: &mut SqlTx<'_>,
    submission: &DownloadSubmission,
) -> AppResult<()> {
    record_ambiguous_download_submission_tx(tx, submission).await?;
    let (episode_id, collection_id, series_movie_link_id) =
        persisted_submission_scope(&submission.scope);
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_submissions
         SET episode_id = {}, collection_id = {}, series_movie_link_id = {}
         WHERE id = {}
           AND download_client_item_id IS NULL",
        &[
            SqlArg::OptText(episode_id.map(str::to_string)),
            SqlArg::OptText(collection_id.map(str::to_string)),
            SqlArg::OptText(series_movie_link_id.map(str::to_string)),
            SqlArg::Text(submission.download_id.to_string()),
        ],
    )
    .await?;
    replace_download_submission_episode_links_tx(
        tx,
        &submission.download_id,
        persisted_episode_set_ids(&submission.scope),
    )
    .await
}

/// Remove a pending intent no client job ever bound: its submission row (and
/// with it the episode links), its unbound binding, and the canonical row when
/// nothing else refers to it. An intent whose binding a client job already
/// claimed is left alone — the client holds that download after all.
pub async fn withdraw_pending_download_submission_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
) -> AppResult<()> {
    let id = download_id.to_string();
    let unbound = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT download_id
         FROM download_client_bindings
         WHERE download_id = {}
           AND native_item_id IS NULL
           AND ended_at IS NULL",
        &[SqlArg::Text(id.clone())],
    )
    .await?
    .is_some();
    if !unbound {
        return Ok(());
    }
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM download_submissions
         WHERE id = {}
           AND download_client_item_id IS NULL",
        &[SqlArg::Text(id.clone())],
    )
    .await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM download_client_bindings
         WHERE download_id = {}
           AND native_item_id IS NULL
           AND ended_at IS NULL",
        &[SqlArg::Text(id.clone())],
    )
    .await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM downloads
         WHERE id = {}
           AND NOT EXISTS (SELECT 1 FROM download_submissions WHERE id = {})
           AND NOT EXISTS (SELECT 1 FROM download_client_bindings WHERE download_id = {})
           AND NOT EXISTS (
               SELECT 1 FROM download_identity_states WHERE canonical_download_id = {}
           )
           AND NOT EXISTS (
               SELECT 1 FROM download_import_artifacts WHERE canonical_download_id = {}
           )
           AND NOT EXISTS (
               SELECT 1 FROM download_queue_commands WHERE canonical_download_id = {}
           )
           AND NOT EXISTS (SELECT 1 FROM imports WHERE canonical_download_id = {})",
        &std::array::from_fn::<_, 7, _>(|_| SqlArg::Text(id.clone())),
    )
    .await?;
    Ok(())
}

async fn record_download_submission_tx_inner(
    tx: &mut SqlTx<'_>,
    submission: &DownloadSubmission,
) -> AppResult<Option<DownloadId>> {
    let mut submission = submission.clone();
    let download_client_id = normalize_download_client_id(submission.download_client_id.as_deref());
    if !download_client_id.is_empty()
        && !submission.download_client_type.trim().is_empty()
        && !submission.download_client_item_id.trim().is_empty()
    {
        let locator = ClientJobLocator::from_submission(&submission);
        // The tracker's observation stub adopts the job's binding like any
        // recording, but it is not a Scryer submission and must leave a foreign
        // download foreign.
        let claim = if submission.is_observation_stub() {
            BindingClaim::Observation(Some(submission.download_id))
        } else {
            BindingClaim::Submission(submission.download_id)
        };
        submission.download_id =
            claim_or_create_binding_download_id_tx(tx, &locator, claim).await?;
    }
    let (episode_id, collection_id, series_movie_link_id) =
        persisted_submission_scope(&submission.scope);
    let is_orphan = matches!(&submission.scope, SubmissionScope::Orphan)
        && submission.title_id.trim().is_empty();
    ensure_submission_download_tx(
        tx,
        &submission,
        if is_orphan {
            "foreign_observation"
        } else {
            "scryer_submission"
        },
    )
    .await?;
    let conflict_clause = if is_orphan {
        "ON CONFLICT(id) DO NOTHING"
    } else {
        // A pending intent carries no client item yet: acceptance supplies it.
        // A row that already names its client job keeps it.
        "ON CONFLICT(id) DO UPDATE
         SET download_client_id = CASE
                 WHEN download_submissions.download_client_item_id IS NULL
                  AND TRIM(excluded.download_client_item_id) <> ''
                 THEN excluded.download_client_id
                 ELSE download_submissions.download_client_id
             END,
             download_client_type = CASE
                 WHEN download_submissions.download_client_item_id IS NULL
                  AND TRIM(excluded.download_client_item_id) <> ''
                 THEN excluded.download_client_type
                 ELSE download_submissions.download_client_type
             END,
             download_client_item_id = CASE
                 WHEN download_submissions.download_client_item_id IS NULL
                  AND TRIM(excluded.download_client_item_id) <> ''
                 THEN excluded.download_client_item_id
                 ELSE download_submissions.download_client_item_id
             END,
             title_id = excluded.title_id,
             facet = excluded.facet,
             source_hint = excluded.source_hint,
             source_provider_id = excluded.source_provider_id,
             source_provider_name = excluded.source_provider_name,
             source_kind = excluded.source_kind,
             source_title = excluded.source_title,
             info_hash = excluded.info_hash,
             release_size_bytes = excluded.release_size_bytes,
             release_listing_json = excluded.release_listing_json,
             request_signature = excluded.request_signature,
             purpose = excluded.purpose,
             episode_id = excluded.episode_id,
             collection_id = excluded.collection_id,
             series_movie_link_id = excluded.series_movie_link_id"
    };
    let rows_affected = SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "INSERT INTO download_submissions ({DOWNLOAD_SUBMISSION_INSERT_COLUMNS})
             VALUES ({DOWNLOAD_SUBMISSION_INSERT_VALUES}) {conflict_clause}"
        ),
        &download_submission_insert_args(
            &submission,
            download_client_id,
            SqlArg::Text(submission.download_client_item_id.clone()),
            (episode_id, collection_id, series_movie_link_id),
        ),
    )
    .await?;
    if rows_affected == 0 {
        return Ok(None);
    }
    replace_download_submission_episode_links_tx(
        tx,
        &submission.download_id,
        persisted_episode_set_ids(&submission.scope),
    )
    .await?;
    Ok(Some(submission.download_id))
}

pub async fn record_download_submission_identity_tx(
    tx: &mut SqlTx<'_>,
    canonical_download_id: &DownloadId,
    submission_identity: &DownloadSubmissionIdentity,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_submissions
         SET tracked_state = CASE
                 WHEN COALESCE(download_id, '') != COALESCE({}, '')
                 THEN NULL
                 ELSE tracked_state
             END,
             tracked_state_at = CASE
                 WHEN COALESCE(download_id, '') != COALESCE({}, '')
                 THEN NULL
                 ELSE tracked_state_at
             END,
             download_id = {}
         WHERE id = {}",
        &[
            SqlArg::OptText(submission_identity.download_id.clone()),
            SqlArg::OptText(submission_identity.download_id.clone()),
            SqlArg::OptText(submission_identity.download_id.clone()),
            SqlArg::Text(canonical_download_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

pub async fn record_download_submission_with_identity_tx(
    tx: &mut SqlTx<'_>,
    submission: &DownloadSubmission,
    submission_identity: &DownloadSubmissionIdentity,
) -> AppResult<Option<DownloadId>> {
    let Some(effective_download_id) = record_download_submission_tx_inner(tx, submission).await?
    else {
        return Ok(None);
    };
    record_download_submission_identity_tx(tx, &effective_download_id, submission_identity).await?;
    Ok(Some(effective_download_id))
}

pub async fn replace_download_submission_episode_links_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
    episode_ids: &[String],
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "DELETE FROM download_submission_episode_links
         WHERE download_id = {}",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?;
    let download_id = download_id.to_string();
    SqlRuntime::execute_batch_insert(
        tx,
        "INSERT INTO download_submission_episode_links (download_id, episode_id)",
        2,
        episode_ids
            .iter()
            .map(|episode_id| {
                vec![
                    SqlArg::Text(download_id.clone()),
                    SqlArg::Text(episode_id.clone()),
                ]
            })
            .collect(),
        "ON CONFLICT DO NOTHING",
    )
    .await?;
    Ok(())
}

pub async fn queue_import_request(
    datastore: &StoreDatastore,
    source_identity: ClientJobLocator,
    import_type: String,
    payload_json: String,
) -> AppResult<String> {
    queue_import_request_with_identity(datastore, source_identity, import_type, payload_json, None)
        .await
}

pub async fn queue_import_request_with_identity(
    datastore: &StoreDatastore,
    source_identity: ClientJobLocator,
    import_type: String,
    payload_json: String,
    submission_identity: Option<DownloadSubmissionIdentity>,
) -> AppResult<String> {
    queue_import_request_with_identity_for_download(
        datastore,
        source_identity,
        import_type,
        payload_json,
        submission_identity,
        None,
    )
    .await
}

pub async fn queue_import_request_with_identity_for_download(
    datastore: &StoreDatastore,
    source_identity: ClientJobLocator,
    import_type: String,
    payload_json: String,
    submission_identity: Option<DownloadSubmissionIdentity>,
    canonical_download_id: Option<&DownloadId>,
) -> AppResult<String> {
    let normalized_client_id = source_identity
        .client_id
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let lookup_client_id = normalized_client_id.as_deref().unwrap_or("").to_string();
    let is_rename = ImportType::parse(&import_type).is_some_and(|kind| kind.is_rename());
    let rename_plan_json = is_rename.then_some(payload_json.clone());
    let payload_arg = json_arg_for_datastore(datastore, Some(&payload_json))?;
    let rename_arg = json_arg_for_datastore(datastore, rename_plan_json.as_deref())?;
    let result_arg = json_arg_for_datastore(datastore, None::<&str>)?;
    let download_id = submission_identity
        .as_ref()
        .and_then(|identity| identity.download_id.as_deref())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string);
    let canonical_download_id = canonical_download_id.map(ToString::to_string);
    let has_download_id = download_id.is_some();
    let id = Id::new().0;
    let now = Utc::now();

    SqlRuntime::run_in_transaction(datastore, "create_import_request", move |tx| {
        let source_identity = source_identity.clone();
        let import_type = import_type.clone();
        let normalized_client_id = normalized_client_id.clone();
        let lookup_client_id = lookup_client_id.clone();
        let mut payload_arg = payload_arg.clone();
        let mut payload_json = payload_json.clone();
        let rename_arg = rename_arg.clone();
        let result_arg = result_arg.clone();
        let download_id = download_id.clone();
        let canonical_download_id = canonical_download_id.clone();
        let has_download_id = has_download_id;
        let id = id.clone();
        Box::pin(async move {
            let source_system = source_identity.client_type.clone();
            let source_ref = source_identity.item_id.clone();
            let import_type_key = import_type;
            let is_manual_pick =
                ImportType::parse(&import_type_key) == Some(ImportType::ManualImport);
            let disc_pick =
                is_manual_pick && scryer_application::manual_pick_payload_is_disc(&payload_json);
            let insert_args = |payload_arg: SqlArg| {
                [
                    SqlArg::Text(id.clone()),
                    SqlArg::OptText(normalized_client_id.clone()),
                    SqlArg::Text(source_system.clone()),
                    SqlArg::Text(source_ref.clone()),
                    SqlArg::Text(import_type_key.clone()),
                    SqlArg::Text(ImportStatus::Pending.as_str().to_string()),
                    payload_arg,
                    rename_arg.clone(),
                    result_arg.clone(),
                    SqlArg::OptText(download_id.clone()),
                    SqlArg::OptText(canonical_download_id.clone()),
                    SqlArg::OptTimestamp(None),
                    SqlArg::OptTimestamp(None),
                    SqlArg::Timestamp(now),
                    SqlArg::Timestamp(now),
                ]
            };
            if has_download_id {
                let insert_sql = import_request_insert_active_download_id_sql(tx);
                // An insert that lands on nothing met an active import another
                // writer committed since the read, so that one is decided too.
                for _ in 0..ACTIVE_IMPORT_INSERT_ATTEMPTS {
                    match reuse_active_import_tx(
                        tx,
                        normalized_client_id.as_deref(),
                        &source_system,
                        download_id.as_deref(),
                        canonical_download_id.as_deref(),
                        &import_type_key,
                        &payload_json,
                        now,
                    )
                    .await?
                    {
                        ActiveImportSlot::Taken(existing_id) => return Ok(existing_id),
                        ActiveImportSlot::Free { settled } => {
                            // What earlier imports knew about the job's files
                            // must outlive their records.
                            let mut others = vec![settled];
                            others.extend(
                                finished_imports_of_other_downloads_tx(
                                    tx,
                                    &lookup_client_id,
                                    &source_system,
                                    &source_ref,
                                    canonical_download_id.as_deref(),
                                )
                                .await?,
                            );
                            if let Some(payload) = payload_keeping_file_marks(
                                None,
                                &others,
                                &payload_json,
                            )? {
                                payload_arg = json_arg_for_tx(tx, Some(&payload))?;
                                payload_json = payload;
                            }
                        }
                    }
                    let written = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &insert_sql,
                        &insert_args(payload_arg.clone()),
                    )
                    .await?;
                    if written > 0 {
                        return Ok(id);
                    }
                }
                return Err(AppError::Repository(
                    "failed to reload durable import".into(),
                ));
            }
            let import_sql = {
                // The upsert replaces the payload of the import it lands on.
                // That the download's file is the library file is evidence
                // that outlives a requeue: the client must still never
                // remove its data.
                let previous = previous_unbound_import_tx(
                    tx,
                    &lookup_client_id,
                    &source_system,
                    &source_ref,
                    &import_type_key,
                )
                .await?;
                // A manual pick of a disc download is decided here, on the
                // row it would land on and with that row locked, so two picks
                // queued at once cannot both land: a disc import that placed
                // its file is never reopened, and one that waits for its
                // copy takes no other pick.
                if is_manual_pick
                    && let Some(previous) = previous.as_ref()
                    && let Some(refusal) = scryer_application::disc_pick_refusal(
                        previous.status,
                        previous.payload_json.as_deref(),
                        previous.result_json.as_deref(),
                        disc_pick,
                    )
                {
                    return Err(refusal);
                }
                // Likewise an ordinary pick: the one already queued answers
                // with its import, which keeps running as it is, and another
                // one is refused instead of overwriting it.
                if is_manual_pick
                    && let Some(previous) = previous.as_ref()
                    && scryer_application::manual_pick_payload_is_queued(
                        previous.status,
                        previous.payload_json.as_deref(),
                        previous.result_json.as_deref(),
                        &payload_json,
                    )?
                {
                    fill_missing_canonical_download_id_tx(
                        tx,
                        &previous.id,
                        canonical_download_id.as_deref(),
                    )
                    .await?;
                    return Ok(previous.id.clone());
                }
                // A manual pick and a request that names no download take
                // nothing from the job's other imports.
                let finished = if is_manual_pick || canonical_download_id.is_none() {
                    Vec::new()
                } else {
                    finished_imports_of_other_downloads_tx(
                        tx,
                        &lookup_client_id,
                        &source_system,
                        &source_ref,
                        canonical_download_id.as_deref(),
                    )
                    .await?
                };
                if let Some(payload) =
                    payload_keeping_file_marks(previous.as_ref(), &finished, &payload_json)?
                {
                    payload_arg = json_arg_for_tx(tx, Some(&payload))?;
                }
                if is_manual_pick && previous.is_none() {
                    // No import to lock yet: a manual pick inserts one or,
                    // when another pick inserted it first, is decided below.
                    format!("{} ON CONFLICT DO NOTHING", import_request_insert_sql())
                } else {
                    import_request_upsert_sql(tx)
                }
            };
            let written =
                SqlRuntime::execute(SqlExec::Tx(tx), &import_sql, &insert_args(payload_arg))
                    .await?;
            if written == 0 && is_manual_pick && !disc_pick {
                // Another pick inserted the import first, and is committed.
                let first = previous_unbound_import_tx(
                    tx,
                    &lookup_client_id,
                    &source_system,
                    &source_ref,
                    &import_type_key,
                )
                .await?
                .ok_or_else(|| AppError::Repository("failed to reload persisted import".into()))?;
                return if scryer_application::manual_pick_payload_is_queued(
                    first.status,
                    first.payload_json.as_deref(),
                    first.result_json.as_deref(),
                    &payload_json,
                )? {
                    Ok(first.id)
                } else {
                    Err(scryer_application::manual_import_other_pick_queued())
                };
            }
            if written == 0 && is_manual_pick {
                return Err(AppError::validation_refused(
                    scryer_application::error_reasons::import::DISC_OTHER_TITLE_QUEUED,
                    "Another title of this download is already being turned into a movie file for this import. This pick was not used: wait for that copy to finish, or cancel it, then pick again.",
                ));
            }

            let row = SqlRuntime::fetch_optional(
                SqlExec::Tx(tx),
                "SELECT id FROM imports
                 WHERE COALESCE(source_client_id, '') = {}
                   AND source_system = {}
                   AND source_ref = {}
                   AND import_type = {}
                 LIMIT 1",
                &[
                    SqlArg::Text(lookup_client_id),
                    SqlArg::Text(source_system),
                    SqlArg::Text(source_ref),
                    SqlArg::Text(import_type_key),
                ],
            )
            .await?
            .ok_or_else(|| AppError::Repository("failed to reload persisted import".into()))?;
            row.text("id")
        })
    })
    .await
}

/// The import a queued one replaces, as the transaction reads it.
struct PreviousImport {
    id: String,
    status: ImportStatus,
    payload_json: Option<String>,
    result_json: Option<String>,
}

/// Read the import an unbound upsert of this source and type lands on. On
/// Postgres the row is locked until the transaction ends, so a second queue
/// of the same import waits and then reads what the first one wrote; SQLite
/// runs one writer at a time.
async fn previous_unbound_import_tx(
    tx: &mut SqlTx<'_>,
    source_client_id: &str,
    source_system: &str,
    source_ref: &str,
    import_type: &str,
) -> AppResult<Option<PreviousImport>> {
    let lock = if matches!(tx, SqlTx::Postgres(_)) {
        " FOR UPDATE"
    } else {
        ""
    };
    let sql = format!(
        "SELECT id, status, payload_json, result_json FROM imports
         WHERE COALESCE(source_client_id, '') = {{}}
           AND source_system = {{}}
           AND source_ref = {{}}
           AND import_type = {{}}
           AND download_id IS NULL
         LIMIT 1{lock}"
    );
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &sql,
        &[
            SqlArg::Text(source_client_id.to_string()),
            SqlArg::Text(source_system.to_string()),
            SqlArg::Text(source_ref.to_string()),
            SqlArg::Text(import_type.to_string()),
        ],
    )
    .await?
    else {
        return Ok(None);
    };
    let status = row.text("status")?;
    Ok(Some(PreviousImport {
        id: row.text("id")?,
        status: ImportStatus::parse(&status)
            .ok_or_else(|| AppError::Repository(format!("unknown import status {status:?}")))?,
        payload_json: json_text_from_row(&row, "payload_json")?,
        result_json: json_text_from_row(&row, "result_json")?,
    }))
}

/// The payloads of the finished imports a client job has under other downloads,
/// or under none. Served by `idx_imports_source_identity` and not limited: a
/// mark left out would release files it keeps, and a client job has a handful
/// of imports.
pub(super) const FINISHED_IMPORTS_OF_OTHER_DOWNLOADS_SQL: &str = "SELECT payload_json FROM imports
     WHERE COALESCE(source_client_id, '') = {} AND source_system = {} AND source_ref = {}
       AND status IN ('completed', 'failed', 'skipped')
       AND (canonical_download_id IS NULL OR canonical_download_id <> {})";

/// Read [`FINISHED_IMPORTS_OF_OTHER_DOWNLOADS_SQL`]. A request that names no
/// download cannot be told apart from any of them, so it reads them all.
async fn finished_imports_of_other_downloads_tx(
    tx: &mut SqlTx<'_>,
    source_client_id: &str,
    source_system: &str,
    source_ref: &str,
    canonical_download_id: Option<&str>,
) -> AppResult<Vec<Option<String>>> {
    SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        FINISHED_IMPORTS_OF_OTHER_DOWNLOADS_SQL,
        &[
            SqlArg::Text(source_client_id.to_string()),
            SqlArg::Text(source_system.to_string()),
            SqlArg::Text(source_ref.to_string()),
            SqlArg::Text(canonical_download_id.unwrap_or_default().to_string()),
        ],
    )
    .await?
    .iter()
    .map(|row| json_text_from_row(row, "payload_json"))
    .collect()
}

/// What import payloads say about the files of a client job.
#[derive(Default)]
struct FileMarks {
    library_holds: bool,
    unsettled: Vec<scryer_application::UnsettledLibraryFile>,
    unsettled_seen: HashSet<scryer_application::UnsettledLibraryFile>,
    /// The import itself keeps a disc download.
    disc_kept: bool,
    /// Another import of the client job keeps one.
    job_keeps_disc: bool,
}

impl FileMarks {
    /// Add one payload's marks but its own disc one. Marks only ever add up.
    fn add(&mut self, payload: &JsonValue) {
        self.library_holds |=
            payload[scryer_application::LIBRARY_HOLDS_PAYLOAD_KEY].as_bool() == Some(true);
        for file in scryer_application::UnsettledLibraryFile::from_payload(payload) {
            if self.unsettled_seen.insert(file.clone()) {
                self.unsettled.push(file);
            }
        }
        self.job_keeps_disc |= scryer_application::client_job_keeps_disc(payload);
    }

    fn is_empty(&self) -> bool {
        !self.library_holds && self.unsettled.is_empty() && !self.disc_kept && !self.job_keeps_disc
    }
}

/// The new payload with the marks earlier imports left on the job's files:
/// that the library holds the download's file, the library files a cleanup
/// must still settle, and that a disc download is kept. `previous` is the same
/// import, queued again: a disc import stays one. `others` are imports of the
/// job's other downloads: their disc copy keeps the data but does not make the
/// new import a disc import. `None` when there is nothing to carry. A payload
/// that does not read could carry the disc mark, so the download is kept.
fn payload_keeping_file_marks(
    previous: Option<&PreviousImport>,
    others: &[Option<String>],
    payload_json: &str,
) -> AppResult<Option<String>> {
    let read = |json: &str| serde_json::from_str::<JsonValue>(json).ok();
    let mut marks = FileMarks::default();
    if let Some(json) = previous.and_then(|previous| previous.payload_json.as_deref()) {
        match read(json) {
            Some(payload) => {
                marks.add(&payload);
                // A requeue holds a disc download again, even one let go.
                marks.disc_kept |= payload[scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY]
                    .as_bool()
                    == Some(true);
            }
            None => marks.disc_kept = true,
        }
    }
    for json in others.iter().flatten() {
        match read(json) {
            Some(payload) => {
                marks.add(&payload);
                marks.job_keeps_disc |= scryer_application::disc_download_held(&payload);
            }
            None => marks.job_keeps_disc = true,
        }
    }
    if marks.is_empty() {
        return Ok(None);
    }
    let mut payload: JsonValue = serde_json::from_str(payload_json)
        .map_err(|_| AppError::Repository("import payload is unavailable".into()))?;
    marks.add(&payload);
    let object = payload
        .as_object_mut()
        .ok_or_else(|| AppError::Repository("invalid import payload".into()))?;
    if marks.library_holds {
        object.insert(
            scryer_application::LIBRARY_HOLDS_PAYLOAD_KEY.into(),
            JsonValue::Bool(true),
        );
    }
    if !marks.unsettled.is_empty() {
        object.insert(
            scryer_application::LIBRARY_FILE_UNSETTLED_PAYLOAD_KEY.into(),
            serde_json::to_value(&marks.unsettled)
                .map_err(|error| AppError::Repository(error.to_string()))?,
        );
    }
    if marks.disc_kept {
        object.insert(
            scryer_application::DISC_DOWNLOAD_KEPT_PAYLOAD_KEY.into(),
            JsonValue::Bool(true),
        );
    }
    if marks.job_keeps_disc {
        object.insert(
            scryer_application::CLIENT_JOB_KEEPS_DISC_PAYLOAD_KEY.into(),
            JsonValue::Bool(true),
        );
    }
    serde_json::to_string(&payload)
        .map(Some)
        .map_err(|error| AppError::Repository(error.to_string()))
}

/// Gives the import `id` the download's canonical id when it has none. An
/// id it already holds is never replaced. One write, and only when an id is
/// supplied.
async fn fill_missing_canonical_download_id_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
    canonical_download_id: Option<&str>,
) -> AppResult<()> {
    let Some(canonical_download_id) = canonical_download_id else {
        return Ok(());
    };
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE imports SET canonical_download_id = {}
         WHERE id = {} AND canonical_download_id IS NULL",
        &[
            SqlArg::Text(canonical_download_id.to_string()),
            SqlArg::Text(id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// How often a queued import by download id is tried: each insert that lands
/// on nothing met an import another writer had just committed.
const ACTIVE_IMPORT_INSERT_ATTEMPTS: usize = 3;

/// Where a queued import by download id goes.
enum ActiveImportSlot {
    /// Onto the active import with this id.
    Taken(String),
    /// Into a record of its own. `settled` is the payload of the import of
    /// another download that was ended to make room.
    Free { settled: Option<String> },
}

/// The active import a request by download id lands on, if any.
///
/// A client that names its jobs by content, as a torrent hash does, runs two
/// grabs under one download id, so the active import found by it can belong
/// to another download. The canonical id tells them apart. An import of
/// another download that is over is settled here, with its payload kept, and
/// makes room, unless a worker still runs it; any other one refuses the request
/// until it finishes.
async fn reuse_active_import_tx(
    tx: &mut SqlTx<'_>,
    source_client_id: Option<&str>,
    source_system: &str,
    download_id: Option<&str>,
    canonical_download_id: Option<&str>,
    import_type: &str,
    payload_json: &str,
    now: DateTime<Utc>,
) -> AppResult<ActiveImportSlot> {
    let Some(active) =
        find_active_import_by_download_id_tx(tx, source_client_id, source_system, download_id)
            .await?
    else {
        return Ok(ActiveImportSlot::Free { settled: None });
    };
    let other_download = match (&active.canonical_download_id, canonical_download_id) {
        (Some(held), Some(requested)) if held != requested => held,
        (None, Some(requested)) => {
            take_unnamed_import_tx(tx, &active.id, requested, import_type, payload_json).await?;
            return Ok(ActiveImportSlot::Taken(active.id));
        }
        _ => return Ok(ActiveImportSlot::Taken(active.id)),
    };
    let settled = match DownloadId::parse(other_download) {
        Some(other_download) if download_is_over_tx(tx, &other_download).await? => {
            settle_import_of_ended_download_tx(tx, &active.id, now).await?
        }
        _ => None,
    };
    if settled.is_none() {
        return Err(AppError::validation_refused(
            scryer_application::error_reasons::import::DOWNLOAD_ALREADY_BEING_IMPORTED,
            "another download of the same client job is still being imported",
        ));
    }
    Ok(ActiveImportSlot::Free { settled })
}

/// Gives the active import `id`, queued before its download had an id, to the
/// download that asks for it now. One that waits also takes the request, which
/// may name another title; one that runs keeps the request it started with.
async fn take_unnamed_import_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
    canonical_download_id: &str,
    import_type: &str,
    payload_json: &str,
) -> AppResult<()> {
    fill_missing_canonical_download_id_tx(tx, id, Some(canonical_download_id)).await?;
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT payload_json, result_json FROM imports WHERE id = {} AND status = 'pending'",
        &[SqlArg::Text(id.to_string())],
    )
    .await?
    else {
        return Ok(());
    };
    let waiting = PreviousImport {
        id: id.to_string(),
        status: ImportStatus::Pending,
        payload_json: json_text_from_row(&row, "payload_json")?,
        result_json: json_text_from_row(&row, "result_json")?,
    };
    let kept = payload_keeping_file_marks(Some(&waiting), &[], payload_json)?;
    let mut payload = kept.unwrap_or_else(|| payload_json.to_string());
    // It is still the same import, so a hold on its own sources stays.
    let held: Option<JsonValue> = waiting
        .payload_json
        .as_deref()
        .and_then(|json| serde_json::from_str(json).ok())
        .filter(|held: &JsonValue| held["archive_processing_pending"] == true);
    if let Some(held) = held
        && let Ok(mut value) = serde_json::from_str::<JsonValue>(&payload)
        && let Some(object) = value.as_object_mut()
    {
        for key in [
            "archive_processing_pending",
            scryer_application::ARCHIVE_HOLD_REASON_PAYLOAD_KEY,
        ] {
            if let Some(entry) = held.get(key) {
                object.insert(key.into(), entry.clone());
            }
        }
        payload = value.to_string();
    }
    let payload_arg = json_arg_for_tx(tx, Some(&payload))?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE imports SET import_type = {}, payload_json = {}
         WHERE id = {} AND status = 'pending'",
        &[
            SqlArg::Text(import_type.to_string()),
            payload_arg,
            SqlArg::Text(id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// The import `{}` when nothing works on it: it waits, or it ran and was cut
/// off, having written nothing since `{}` with no import retry (`{}`) being
/// recovered for its download.
const IDLE_ACTIVE_IMPORT_FILTER: &str = "id = {} AND (status = 'pending'
     OR (status IN ('running', 'processing') AND updated_at < {}
         AND NOT EXISTS (SELECT 1 FROM download_identity_states st
             WHERE st.canonical_download_id = imports.canonical_download_id
               AND st.reason = {})))";

/// End an import whose download is over and which nothing works on, the way
/// expiry ends one. Its payload is untouched; the answer carries it, with the
/// library-holds mark added when the last attempt left that open, for the
/// import that takes its place. `None` when a worker may still run it.
async fn settle_import_of_ended_download_tx(
    tx: &mut SqlTx<'_>,
    id: &str,
    now: DateTime<Utc>,
) -> AppResult<Option<String>> {
    let cut_off =
        now - chrono::Duration::seconds(scryer_application::IMPORT_STALE_RECOVERY_SECONDS);
    let filter_args = || {
        [
            SqlArg::Text(id.to_string()),
            SqlArg::Timestamp(cut_off),
            SqlArg::Text(scryer_application::IMPORT_RETRY_TRACKED_STATE_REASON.into()),
        ]
    };
    let Some(record) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &format!("SELECT {IMPORT_COLUMNS} FROM imports WHERE {IDLE_ACTIVE_IMPORT_FILTER}"),
        &filter_args(),
    )
    .await?
    .map(|row| import_record_from_row(&row))
    .transpose()?
    else {
        return Ok(None);
    };
    let ended = scryer_application::ended_import(&record, now)
        .map_err(|error| AppError::Repository(error.to_string()))?;
    let result_arg = json_arg_for_tx(tx, Some(&ended.result_json))?;
    let mut args = vec![
        SqlArg::Text(ImportStatus::Failed.as_str().into()),
        result_arg,
        SqlArg::Timestamp(now),
        SqlArg::Timestamp(now),
    ];
    args.extend(filter_args());
    let written = SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "UPDATE imports
             SET status = {{}}, result_json = {{}}, import_transfer_phase = NULL,
                 finished_at = {{}}, updated_at = {{}}
             WHERE {IDLE_ACTIVE_IMPORT_FILTER}"
        ),
        &args,
    )
    .await?;
    if written == 0 {
        return Ok(None);
    }
    let mut payload_json = record.payload_json;
    if let Ok(mut payload) = serde_json::from_str::<JsonValue>(&payload_json)
        && let Some(object) = payload.as_object_mut()
    {
        if ended.library_may_hold_payload {
            object.insert(
                scryer_application::LIBRARY_HOLDS_PAYLOAD_KEY.into(),
                JsonValue::Bool(true),
            );
        }
        payload_json = payload.to_string();
    }
    Ok(Some(payload_json))
}

/// An active import found by its download id.
struct ActiveImport {
    id: String,
    canonical_download_id: Option<String>,
}

/// On Postgres the row is locked until the transaction ends, so an import that
/// starts running meanwhile is not settled under it; SQLite runs one writer at
/// a time.
async fn find_active_import_by_download_id_tx(
    tx: &mut SqlTx<'_>,
    source_client_id: Option<&str>,
    source_system: &str,
    download_id: Option<&str>,
) -> AppResult<Option<ActiveImport>> {
    let Some(download_id) = download_id.map(str::trim).filter(|value| !value.is_empty()) else {
        return Ok(None);
    };

    let lock = if matches!(tx, SqlTx::Postgres(_)) {
        " FOR UPDATE"
    } else {
        ""
    };
    let sql = format!(
        "SELECT id, canonical_download_id
         FROM imports
         WHERE status IN ('pending', 'running', 'processing')
           AND COALESCE(source_client_id, '') = {{}}
           AND source_system = {{}}
           AND download_id = {{}}
         ORDER BY updated_at DESC, created_at DESC, id DESC
         LIMIT 1{lock}"
    );
    let Some(row) = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        &sql,
        &[
            SqlArg::Text(source_client_id.unwrap_or("").to_string()),
            SqlArg::Text(source_system.to_string()),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?
    else {
        return Ok(None);
    };
    Ok(Some(ActiveImport {
        id: row.text("id")?,
        canonical_download_id: row.opt_text("canonical_download_id")?,
    }))
}

pub fn import_request_insert_sql() -> String {
    "INSERT INTO imports
     (id, source_client_id, source_system, source_ref, import_type, status, payload_json, rename_plan_json, result_json, download_id, canonical_download_id, started_at, finished_at, created_at, updated_at)
     VALUES ({}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {}, {})"
        .to_string()
}

pub fn import_request_insert_active_download_id_sql(tx: &SqlTx<'_>) -> String {
    let conflict_clause = match tx {
        SqlTx::Sqlite(_) => "ON CONFLICT DO NOTHING",
        SqlTx::Postgres(_) => {
            "ON CONFLICT ((COALESCE(source_client_id, '')), source_system, download_id)
             WHERE download_id IS NOT NULL AND status IN ('pending', 'running', 'processing')
             DO NOTHING"
        }
    };

    format!("{} {conflict_clause}", import_request_insert_sql())
}

pub fn import_request_upsert_sql(tx: &SqlTx<'_>) -> String {
    import_request_upsert_sql_for_backend(matches!(tx, SqlTx::Postgres(_)))
}

fn import_request_upsert_sql_for_backend(is_postgres: bool) -> String {
    let conflict_clause = import_request_upsert_conflict_clause(is_postgres);

    format!(
        "{} {conflict_clause} SET
            source_client_id = excluded.source_client_id,
            status = excluded.status,
            payload_json = excluded.payload_json,
            rename_plan_json = excluded.rename_plan_json,
            result_json = NULL,
            download_id = excluded.download_id,
            canonical_download_id = COALESCE(excluded.canonical_download_id, imports.canonical_download_id),
            import_transfer_phase = NULL,
            import_transfer_bytes = NULL,
            import_transfer_total_bytes = NULL,
            import_transfer_started_at = NULL,
            import_transfer_updated_at = NULL,
            started_at = NULL,
            finished_at = NULL,
            updated_at = excluded.updated_at",
        import_request_insert_sql()
    )
}

fn import_request_upsert_conflict_clause(is_postgres: bool) -> &'static str {
    if is_postgres {
        "ON CONFLICT ((COALESCE(source_client_id, '')), source_system, source_ref, import_type) WHERE download_id IS NULL DO UPDATE"
    } else {
        "ON CONFLICT DO UPDATE"
    }
}

pub async fn recover_stale_processing_imports(
    datastore: &StoreDatastore,
    import_type: Option<ImportType>,
    stale_seconds: i64,
) -> AppResult<u64> {
    let now = Utc::now();
    let cutoff = now - chrono::Duration::seconds(stale_seconds);
    let mut args = vec![
        json_arg_for_datastore(datastore, Some("{\"error\":\"stale processing recovery\"}"))?,
        SqlArg::Timestamp(now),
        SqlArg::Timestamp(now),
    ];
    let type_filter = if let Some(import_type) = import_type {
        args.push(SqlArg::Text(import_type.as_str().to_string()));
        "AND import_type = {}"
    } else {
        "AND import_type != 'manual_import'"
    };
    args.push(SqlArg::Timestamp(cutoff));
    let rows = execute_write(
        datastore,
        "recover_stale_processing_imports",
        format!(
            "UPDATE imports
             SET status = 'failed',
                 result_json = {{}},
                 finished_at = {{}},
                 updated_at = {{}}
             WHERE status = 'processing'
               {type_filter}
               AND updated_at < {{}}
               AND NOT EXISTS (SELECT 1 FROM download_identity_states st
                   WHERE st.canonical_download_id = imports.canonical_download_id
                     AND st.reason = 'import_retry_recovery')"
        ),
        args,
    )
    .await?;
    Ok(rows)
}

/// Boot-time reconciliation for persisted job runs whose worker died mid-flight.
///
/// Invariant: a `workflow_operations` row in a non-terminal state (`queued`,
/// `running`, `discovering`, `paused`, `cancelling`) is only advanced by the in-process worker that owns
/// it. That worker lives in memory, so once the process restarts it is gone and
/// the run can never reach a terminal state on its own — it is unfinishable.
/// Left alone it would poll as "running" forever (the jobs UI and the
/// acquisition-search view both surface these), so at boot we fail them and
/// clear `progress_json` so any state derived from it (e.g. the
/// acquisition-search view) falls back to the now-terminal `failed` status.
/// Every status a run can hold before it ends, as a quoted SQL list.
pub fn active_job_run_status_list() -> String {
    JobRunStatus::ACTIVE
        .iter()
        .map(|status| format!("'{}'", status.as_str()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// The most spared run ids bound in one statement. A longer list is
/// matched in Rust against the ids of the active runs, which are then
/// failed in chunks of this size, in one transaction.
pub const RECONCILE_SPARED_CHUNK: usize = 500;

pub async fn reconcile_interrupted_job_runs(
    datastore: &StoreDatastore,
    excluded_run_ids: &[String],
) -> AppResult<u64> {
    reconcile_interrupted_job_runs_in_chunks(datastore, excluded_run_ids, RECONCILE_SPARED_CHUNK)
        .await
}

/// [`reconcile_interrupted_job_runs`] with the chunk size given, so a test
/// can pass the long-list path with a short list.
pub async fn reconcile_interrupted_job_runs_in_chunks(
    datastore: &StoreDatastore,
    excluded_run_ids: &[String],
    chunk: usize,
) -> AppResult<u64> {
    let chunk = chunk.max(1);
    let now = Utc::now();
    let active = active_job_run_status_list();
    let fail = format!(
        "UPDATE workflow_operations
         SET status = '{}',
             progress_json = CASE WHEN job_key IN ('source_import', 'external_rule_import') THEN progress_json ELSE NULL END,
             error_text = 'interrupted by restart',
             completed_at = {{}},
             updated_at = {{}}
         WHERE job_key IS NOT NULL
           AND status IN ({active})",
        JobRunStatus::Failed.as_str(),
    );
    let rows = if excluded_run_ids.len() <= chunk {
        let excluded_clause = if excluded_run_ids.is_empty() {
            String::new()
        } else {
            format!(" AND id NOT IN ({})", placeholders(excluded_run_ids.len()))
        };
        let mut args = vec![SqlArg::Timestamp(now), SqlArg::Timestamp(now)];
        args.extend(excluded_run_ids.iter().cloned().map(SqlArg::Text));
        execute_write(
            datastore,
            "reconcile_interrupted_job_runs",
            format!("{fail}{excluded_clause}"),
            args,
        )
        .await?
    } else {
        let spared: HashSet<String> = excluded_run_ids.iter().cloned().collect();
        let read = format!(
            "SELECT id FROM workflow_operations
             WHERE job_key IS NOT NULL
               AND status IN ({active})"
        );
        SqlRuntime::run_in_transaction(datastore, "reconcile_interrupted_job_runs", move |tx| {
            let spared = spared.clone();
            let read = read.clone();
            let fail = fail.clone();
            Box::pin(async move {
                let mut ended = Vec::new();
                for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &read, &[]).await? {
                    let id = row.text("id")?;
                    if !spared.contains(&id) {
                        ended.push(id);
                    }
                }
                let mut rows = 0;
                for ids in ended.chunks(chunk) {
                    let mut args = vec![SqlArg::Timestamp(now), SqlArg::Timestamp(now)];
                    args.extend(ids.iter().cloned().map(SqlArg::Text));
                    rows += SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!("{fail} AND id IN ({})", placeholders(ids.len())),
                        &args,
                    )
                    .await?;
                }
                Ok(rows)
            })
        })
        .await?
    };
    // A rule import's connection never outlives its run; one stopped by the
    // restart must not keep it, and a kept input would also block retention.
    execute_write(
        datastore,
        "purge_interrupted_rule_import_inputs",
        format!(
            "UPDATE workflow_private_inputs
             SET input_encrypted = NULL
             WHERE input_encrypted IS NOT NULL
               AND run_id IN (
                   SELECT id FROM workflow_operations
                   WHERE job_key = 'external_rule_import'
                     AND status NOT IN ({active})
               )",
        ),
        Vec::new(),
    )
    .await?;
    Ok(rows)
}

pub async fn create_workflow_operation(
    datastore: &StoreDatastore,
    operation: NewWorkflowOperation,
) -> AppResult<WorkflowOperationRecord> {
    let progress_arg = json_arg_for_datastore(datastore, operation.progress_json.as_deref())?;
    let summary_arg = json_arg_for_datastore(datastore, operation.summary_json.as_deref())?;
    let id = Id::new().0;
    let now = Utc::now();
    SqlRuntime::run_in_transaction(datastore, "create_workflow_operation", move |tx| {
        let id = id.clone();
        let operation = operation.clone();
        let progress_arg = progress_arg.clone();
        let summary_arg = summary_arg.clone();
        Box::pin(async move {
            insert_workflow_operation_tx(
                tx,
                WorkflowOperationInsert {
                    id: id.clone(),
                    operation_type: operation.operation_type,
                    status: operation.status,
                    job_key: operation.job_key,
                    trigger_source: operation.trigger_source,
                    actor_user_id: operation.actor_user_id,
                    progress_json: progress_arg,
                    summary_json: summary_arg,
                    summary_text: operation.summary_text,
                    error_text: operation.error_text,
                    started_at: opt_timestamp_arg(operation.started_at.as_deref())
                        .or_timestamp(now),
                    completed_at: opt_timestamp_arg(operation.completed_at.as_deref()),
                    created_at: SqlArg::Timestamp(now),
                    updated_at: SqlArg::Timestamp(now),
                    activity: operation.activity,
                },
            )
            .await?;
            fetch_optional_workflow_operation(SqlExec::Tx(tx), &id)
                .await?
                .ok_or_else(|| AppError::Repository("failed to reload workflow operation".into()))
        })
    })
    .await
}

/// Rows written by one multi-row insert: 28 binds each, far below both
/// engines' bind limits.
const WORKFLOW_OPERATION_INSERT_CHUNK: usize = 500;

/// Create many operations, each with the id it names, in one transaction:
/// one multi-row insert and one read back per chunk, never one per row.
/// Returned in the order given.
pub async fn create_workflow_operations(
    datastore: &StoreDatastore,
    operations: Vec<(String, NewWorkflowOperation)>,
) -> AppResult<Vec<WorkflowOperationRecord>> {
    if operations.is_empty() {
        return Ok(Vec::new());
    }
    let now = Utc::now();
    let mut rows = Vec::with_capacity(operations.len());
    for (id, operation) in operations {
        rows.push(WorkflowOperationInsert {
            id,
            progress_json: json_arg_for_datastore(datastore, operation.progress_json.as_deref())?,
            summary_json: json_arg_for_datastore(datastore, operation.summary_json.as_deref())?,
            operation_type: operation.operation_type,
            status: operation.status,
            job_key: operation.job_key,
            trigger_source: operation.trigger_source,
            actor_user_id: operation.actor_user_id,
            summary_text: operation.summary_text,
            error_text: operation.error_text,
            started_at: opt_timestamp_arg(operation.started_at.as_deref()).or_timestamp(now),
            completed_at: opt_timestamp_arg(operation.completed_at.as_deref()),
            created_at: SqlArg::Timestamp(now),
            updated_at: SqlArg::Timestamp(now),
            activity: operation.activity,
        });
    }
    let ids: Vec<String> = rows.iter().map(|row| row.id.clone()).collect();
    let mut records =
        SqlRuntime::run_in_transaction(datastore, "create_workflow_operations", move |tx| {
            let rows = rows.clone();
            Box::pin(async move {
                let mut rows = rows.into_iter().peekable();
                let mut records = Vec::new();
                while rows.peek().is_some() {
                    let chunk: Vec<WorkflowOperationInsert> = rows
                        .by_ref()
                        .take(WORKFLOW_OPERATION_INSERT_CHUNK)
                        .collect();
                    let chunk_ids: Vec<SqlArg> = chunk
                        .iter()
                        .map(|row| SqlArg::Text(row.id.clone()))
                        .collect();
                    let values = std::iter::repeat_n(
                        format!("({})", placeholders(WORKFLOW_OPERATION_COLUMNS)),
                        chunk.len(),
                    )
                    .collect::<Vec<_>>()
                    .join(", ");
                    let args: Vec<SqlArg> = chunk
                        .into_iter()
                        .flat_map(workflow_operation_args)
                        .collect();
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        &format!("{WORKFLOW_OPERATION_INSERT} VALUES {values}"),
                        &args,
                    )
                    .await?;
                    let read = format!(
                        "SELECT * FROM workflow_operations WHERE id IN ({})",
                        placeholders(chunk_ids.len())
                    );
                    for row in SqlRuntime::fetch_all(SqlExec::Tx(tx), &read, &chunk_ids).await? {
                        records.push(workflow_operation_from_row(&row)?);
                    }
                }
                Ok(records)
            })
        })
        .await?;
    let order: std::collections::HashMap<&str, usize> = ids
        .iter()
        .enumerate()
        .map(|(index, id)| (id.as_str(), index))
        .collect();
    records.sort_by_key(|record| order.get(record.id.as_str()).copied());
    if records.len() != ids.len() {
        return Err(AppError::Repository(
            "failed to reload workflow operations".into(),
        ));
    }
    Ok(records)
}

const WORKFLOW_OPERATION_COLUMNS: usize = 30;
const WORKFLOW_OPERATION_INSERT: &str = "INSERT INTO workflow_operations
         (id, operation_type, status, job_key, trigger_source, actor_user_id,
          progress_json, summary_json, summary_text, error_text, started_at,
          completed_at, created_at, updated_at, trigger_ref_id, runs_on_worker,
          outcome_reason, title_id, collection_id, episode_id, release_id,
          media_file_id, progress_done, progress_total, progress_unit,
          progress_rate, progress_estimated_finish_at, progress_phase,
          outcome_facts_json, transcode_job_id)";

/// One row's binds, in [`WORKFLOW_OPERATION_INSERT`]'s column order.
fn workflow_operation_args(row: WorkflowOperationInsert) -> Vec<SqlArg> {
    vec![
        SqlArg::Text(row.id),
        SqlArg::Text(row.operation_type),
        SqlArg::Text(row.status),
        SqlArg::OptText(row.job_key),
        SqlArg::OptText(row.trigger_source),
        SqlArg::OptText(row.actor_user_id),
        row.progress_json,
        row.summary_json,
        SqlArg::OptText(row.summary_text),
        SqlArg::OptText(row.error_text),
        row.started_at,
        row.completed_at,
        row.created_at,
        row.updated_at,
        SqlArg::OptText(row.activity.trigger_ref_id),
        SqlArg::OptText(row.activity.runs_on.worker().map(str::to_owned)),
        SqlArg::OptText(row.activity.outcome_reason),
        SqlArg::OptText(row.activity.subject.title_id),
        SqlArg::OptText(row.activity.subject.collection_id),
        SqlArg::OptText(row.activity.subject.episode_id),
        SqlArg::OptText(row.activity.subject.release_id),
        SqlArg::OptText(row.activity.subject.media_file_id),
        SqlArg::OptI64(row.activity.progress.done),
        SqlArg::OptI64(row.activity.progress.total),
        SqlArg::OptText(
            row.activity
                .progress
                .unit
                .map(|unit| unit.as_str().to_owned()),
        ),
        SqlArg::OptF64(row.activity.progress.rate),
        SqlArg::OptTimestamp(row.activity.progress.estimated_finish_at),
        SqlArg::OptText(row.activity.progress.phase),
        SqlArg::OptText(facts_to_stored(&row.activity.outcome_facts)),
        SqlArg::OptText(row.activity.transcode_job_id),
    ]
}

/// A `workflow_operations` row as it is first written. Timestamps and JSON
/// arrive as bound arguments, already in the datastore's form.
#[derive(Clone)]
pub struct WorkflowOperationInsert {
    pub id: String,
    pub operation_type: String,
    pub status: String,
    pub job_key: Option<String>,
    pub trigger_source: Option<String>,
    pub actor_user_id: Option<String>,
    pub progress_json: SqlArg,
    pub summary_json: SqlArg,
    pub summary_text: Option<String>,
    pub error_text: Option<String>,
    pub started_at: SqlArg,
    pub completed_at: SqlArg,
    pub created_at: SqlArg,
    pub updated_at: SqlArg,
    pub activity: JobRunActivity,
}

pub async fn insert_workflow_operation_tx(
    tx: &mut SqlTx<'_>,
    row: WorkflowOperationInsert,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "{WORKFLOW_OPERATION_INSERT} VALUES ({})",
            placeholders(WORKFLOW_OPERATION_COLUMNS)
        ),
        &workflow_operation_args(row),
    )
    .await?;
    Ok(())
}

trait SqlArgExt {
    fn or_timestamp(self, fallback: DateTime<Utc>) -> SqlArg;
}

impl SqlArgExt for SqlArg {
    fn or_timestamp(self, fallback: DateTime<Utc>) -> SqlArg {
        match self {
            SqlArg::OptTimestamp(None) => SqlArg::Timestamp(fallback),
            other => other,
        }
    }
}

pub fn build_domain_event_list_sql(filter: &DomainEventFilter) -> (String, Vec<SqlArg>) {
    let limit = if filter.limit == 0 {
        100
    } else {
        filter.limit.min(500)
    };
    let mut where_clauses = Vec::new();
    let mut args = Vec::new();
    // A read by request key names its event type too, and the planner would
    // otherwise walk every event of that type in sequence order instead of
    // seeking the few with these keys. The concatenation leaves the type test
    // exact while keeping it from choosing the index.
    let keyed_by_request = filter
        .media_request_ids
        .as_ref()
        .is_some_and(|keys| !keys.request_ids.is_empty() || keys.and_removed);
    if let Some(event_types) = filter.event_types.as_ref()
        && !event_types.is_empty()
    {
        where_clauses.push(format!(
            "{} IN ({})",
            if keyed_by_request {
                "event_type || ''"
            } else {
                "event_type"
            },
            placeholders(event_types.len())
        ));
        args.extend(
            event_types
                .iter()
                .map(|event_type| SqlArg::Text(event_type.as_str().to_string())),
        );
    }
    if let Some(title_id) = filter.title_id.as_ref() {
        where_clauses.push("title_id = {}".to_string());
        args.push(SqlArg::Text(title_id.clone()));
    }
    if let Some(facet) = filter.facet.as_ref() {
        where_clauses.push("facet = {}".to_string());
        args.push(SqlArg::Text(facet.as_str().to_string()));
    }
    if let Some(stream_id) = filter.stream_id.as_ref() {
        where_clauses.push("stream_id = {}".to_string());
        args.push(SqlArg::Text(stream_id.clone()));
    }
    if let Some(keys) = filter.media_request_ids.as_ref() {
        let named = (!keys.request_ids.is_empty()).then(|| {
            format!(
                "media_request_id IN ({})",
                placeholders(keys.request_ids.len())
            )
        });
        // A removed request is one whose key no stored request has. The
        // leading test keeps the whole read on the index of request keys,
        // which holds submissions only.
        const REMOVED: &str = "NOT EXISTS (SELECT 1 FROM media_requests \
             WHERE media_requests.id = domain_events.media_request_id)";
        where_clauses.push(match (named, keys.and_removed) {
            (None, false) => "1 = 0".to_string(),
            (Some(named), false) => named,
            (None, true) => format!("media_request_id IS NOT NULL AND {REMOVED}"),
            (Some(named), true) => {
                format!("media_request_id IS NOT NULL AND ({named} OR {REMOVED})")
            }
        });
        args.extend(keys.request_ids.iter().cloned().map(SqlArg::Text));
    }
    if let Some(after_sequence) = filter.after_sequence {
        where_clauses.push("sequence > {}".to_string());
        args.push(SqlArg::I64(after_sequence));
    }
    if let Some(before_sequence) = filter.before_sequence {
        where_clauses.push("sequence < {}".to_string());
        args.push(SqlArg::I64(before_sequence));
    }
    let where_sql = if where_clauses.is_empty() {
        String::new()
    } else {
        format!(" WHERE {}", where_clauses.join(" AND "))
    };
    let order = if filter.after_sequence.is_some() && filter.before_sequence.is_none() {
        "ASC"
    } else {
        "DESC"
    };
    // Removed requests are found by passing over the request keys, and the
    // rows kept are then sorted. Ordering by the bare column would instead
    // invite a walk of every event in sequence order; the unary plus leaves
    // the order the same and takes that choice away.
    let order_by = if filter
        .media_request_ids
        .as_ref()
        .is_some_and(|keys| keys.and_removed)
    {
        "+sequence"
    } else {
        "sequence"
    };
    args.push(SqlArg::I64(limit as i64));
    (
        format!(
            "SELECT {DOMAIN_EVENT_COLUMNS} FROM domain_events{where_sql} ORDER BY {order_by} {order} LIMIT {{}}"
        ),
        args,
    )
}

/// Keeps a post-download rule's refusal out of a status filter; binds the
/// rule-blocked skip reason.
const NOT_RULE_REJECTION_SQL: &str = "(import_skip_reason IS NULL OR import_skip_reason <> {})";

pub fn build_title_history_filter_sql(
    datastore: &StoreDatastore,
    event_types: Option<&[TitleHistoryEventType]>,
    title_scope: Option<TitleHistoryTitleScope<'_>>,
    include_titleless: bool,
    download_id: Option<&str>,
    conditions: &TitleHistoryConditions,
) -> (String, Vec<SqlArg>) {
    // No `title_id IS NOT NULL` here. A row with no `title_id` is not a
    // malformed row, it is an event with no catalog title behind it: FR-026
    // says an unlinked grab is "recorded as history against the release and
    // indexer, with no catalog title behind it". Excluding it unconditionally
    // deleted it in SQL before the projection ever saw it, so the unfiltered
    // History page could not show it however the projection behaved. Title
    // scoping is `title_scope` below, and `title_id = {}` / `IN (...)` already
    // excludes NULLs on its own - which is exactly right, since a row with no
    // catalog title can never satisfy a title-scoped filter.
    let mut clauses: Vec<String> = Vec::new();
    let mut args = Vec::new();
    match event_types {
        None => {
            clauses.push(format!(
                "event_type IN ({})",
                placeholders(TITLE_HISTORY_PAGE_DOMAIN_EVENT_TYPES.len())
            ));
            args.extend(
                TITLE_HISTORY_PAGE_DOMAIN_EVENT_TYPES
                    .iter()
                    .map(|event_type| SqlArg::Text(event_type.as_str().to_string())),
            );
        }
        Some([]) => clauses.push("1 = 0".to_string()),
        Some(event_types) => {
            let mut parts = Vec::new();
            for (part, part_args) in title_history_event_type_parts(event_types) {
                parts.push(part);
                args.extend(part_args);
            }
            clauses.push(format!("({})", parts.join(" OR ")));
        }
    }
    let (scope_clauses, scope_args) = title_history_scope_clauses(
        title_scope,
        include_titleless,
        download_id,
        conditions,
        matches!(datastore, StoreDatastore::Postgres { .. }),
    );
    clauses.extend(scope_clauses);
    args.extend(scope_args);
    // Every `event_types` arm pushes a clause, so this is never empty today;
    // emit no WHERE at all rather than a dangling one if that ever changes.
    if clauses.is_empty() {
        return (String::new(), args);
    }
    (format!(" WHERE {}", clauses.join(" AND ")), args)
}

/// One predicate per requested history type, each with its own binds in
/// placeholder order. Distinct types never match the same event.
fn title_history_event_type_parts(
    event_types: &[TitleHistoryEventType],
) -> Vec<(String, Vec<SqlArg>)> {
    let mut out = Vec::new();
    for event_type in event_types {
        let mut parts: Vec<String> = Vec::new();
        let mut args = Vec::new();
        match event_type {
            TitleHistoryEventType::Requested => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaRequestSubmitted.as_str().into(),
                ));
            }
            TitleHistoryEventType::Grabbed => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::ReleaseGrabbed.as_str().into(),
                ));
            }
            TitleHistoryEventType::DownloadFailed => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::DownloadFailed.as_str().into(),
                ));
            }
            TitleHistoryEventType::Blocklisted => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::ReleaseBlocklisted.as_str().into(),
                ));
            }
            TitleHistoryEventType::Scanned => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileAnalyzed.as_str().into(),
                ));
            }
            TitleHistoryEventType::Imported => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::ImportCompleted.as_str().into(),
                ));
            }
            // A rule's refusal is its own history type, so it is
            // excluded from the failed and skipped filters it would
            // otherwise fall under by status.
            TitleHistoryEventType::ImportFailed => {
                parts.push(format!(
                    "(event_type = {{}} AND import_status = {{}} AND {NOT_RULE_REJECTION_SQL})"
                ));
                args.push(SqlArg::Text(
                    DomainEventType::ImportRejected.as_str().into(),
                ));
                args.push(SqlArg::Text(ImportStatus::Failed.as_str().into()));
                args.push(SqlArg::Text(
                    ImportSkipReason::PostDownloadRuleBlocked.as_str().into(),
                ));
            }
            TitleHistoryEventType::ImportSkipped => {
                parts.push(format!(
                    "(event_type = {{}} AND import_status = {{}} AND {NOT_RULE_REJECTION_SQL})"
                ));
                args.push(SqlArg::Text(
                    DomainEventType::ImportRejected.as_str().into(),
                ));
                args.push(SqlArg::Text(ImportStatus::Skipped.as_str().into()));
                args.push(SqlArg::Text(
                    ImportSkipReason::PostDownloadRuleBlocked.as_str().into(),
                ));
            }
            TitleHistoryEventType::ImportRejectedByRule => {
                parts.push(
                    "(event_type = {} AND import_status IN ({}, {}) AND import_skip_reason = {})"
                        .to_string(),
                );
                args.push(SqlArg::Text(
                    DomainEventType::ImportRejected.as_str().into(),
                ));
                args.push(SqlArg::Text(ImportStatus::Failed.as_str().into()));
                args.push(SqlArg::Text(ImportStatus::Skipped.as_str().into()));
                args.push(SqlArg::Text(
                    ImportSkipReason::PostDownloadRuleBlocked.as_str().into(),
                ));
            }
            TitleHistoryEventType::FileUpgraded => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileUpgraded.as_str().into(),
                ));
            }
            TitleHistoryEventType::FileRecycled => {
                parts.push("(event_type = {} AND media_file_delete_reason = {})".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileDeleted.as_str().into(),
                ));
                args.push(SqlArg::Text(
                    MediaFileDeletedReason::UpgradeCleanup.as_str().into(),
                ));
            }
            TitleHistoryEventType::FileDeleted => {
                parts.push("(event_type = {} AND (media_file_delete_reason IS NULL OR media_file_delete_reason <> {}))".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileDeleted.as_str().into(),
                ));
                args.push(SqlArg::Text(
                    MediaFileDeletedReason::UpgradeCleanup.as_str().into(),
                ));
            }
            TitleHistoryEventType::FileRestored => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileRestored.as_str().into(),
                ));
            }
            TitleHistoryEventType::FileRenamed => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileRenamed.as_str().into(),
                ));
            }
            TitleHistoryEventType::Rematched => {
                parts.push("event_type IN ({}, {})".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::TitleRematched.as_str().into(),
                ));
                args.push(SqlArg::Text(
                    DomainEventType::MediaFileReassigned.as_str().into(),
                ));
            }
            TitleHistoryEventType::TitleMoved => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(DomainEventType::TitleMoved.as_str().into()));
            }
            TitleHistoryEventType::SeedingStarted => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::SeedingStarted.as_str().into(),
                ));
            }
            TitleHistoryEventType::SeedingCompleted => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::SeedingCompleted.as_str().into(),
                ));
            }
            TitleHistoryEventType::SubtitleDownloaded => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::SubtitleDownloaded.as_str().into(),
                ));
            }
            TitleHistoryEventType::SubtitleFailed => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::SubtitleSearchFailed.as_str().into(),
                ));
            }
            TitleHistoryEventType::SubtitleDeleted => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::SubtitleDeleted.as_str().into(),
                ));
            }
            TitleHistoryEventType::SubtitleBlocklisted => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::SubtitleBlocklisted.as_str().into(),
                ));
            }
            TitleHistoryEventType::MarkedBad => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::MediaIssueApproved.as_str().into(),
                ));
            }
            TitleHistoryEventType::DownloadMissing => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::DownloadMissing.as_str().into(),
                ));
            }
            TitleHistoryEventType::DownloadIgnored => {
                parts.push("event_type = {}".to_string());
                args.push(SqlArg::Text(
                    DomainEventType::DownloadIgnored.as_str().into(),
                ));
            }
            // No `DomainEventType::DownloadCompleted` exists and no
            // projection ever produces this history type, so nothing
            // is stored that could match: a never-match clause is the
            // correct filter, not a bug. Give it a real event type
            // here if one is ever recorded.
            TitleHistoryEventType::DownloadCompleted => parts.push("1 = 0".to_string()),
        }
        out.extend(parts.pop().map(|part| (part, args)));
    }
    out
}

/// The title-scope, download and condition clauses of a title-history read,
/// with their binds in placeholder order. The conditions are tests on the
/// rows the event-type and title indexes walk.
/// Title ids past this many are bound as one JSON array, so a scope of any
/// size stays inside the bind limits.
const TITLE_HISTORY_INLINE_TITLE_IDS: usize = 500;

fn title_history_scope_clauses(
    title_scope: Option<TitleHistoryTitleScope<'_>>,
    include_titleless: bool,
    download_id: Option<&str>,
    conditions: &TitleHistoryConditions,
    postgres: bool,
) -> (Vec<String>, Vec<SqlArg>) {
    let mut clauses: Vec<String> = Vec::new();
    let mut args = Vec::new();
    if let Some(title_scope) = title_scope {
        // `include_titleless` widens a title scope to also admit rows with no
        // catalog title. It is set when the scope is the caller's library
        // authorization rather than a title the user picked: an unlinked grab
        // (FR-026) belongs to no title and no library, so a library-derived
        // `title_id IN (...)` would drop it every time, which is what kept
        // unlinked grabs off /activity/history even once the projection kept
        // them. A user-chosen title or title search never sets it.
        let scope = match title_scope {
            TitleHistoryTitleScope::Titles([]) | TitleHistoryTitleScope::Libraries([]) => {
                "1 = 0".to_string()
            }
            TitleHistoryTitleScope::Titles([title_id]) => {
                args.push(SqlArg::Text(title_id.clone()));
                "title_id = {}".to_string()
            }
            TitleHistoryTitleScope::Titles(title_ids)
                if title_ids.len() <= TITLE_HISTORY_INLINE_TITLE_IDS =>
            {
                args.extend(title_ids.iter().cloned().map(SqlArg::Text));
                format!("title_id IN ({})", placeholders(title_ids.len()))
            }
            TitleHistoryTitleScope::Titles(title_ids) => {
                args.push(SqlArg::Json(serde_json::Value::Array(
                    title_ids
                        .iter()
                        .cloned()
                        .map(serde_json::Value::String)
                        .collect(),
                )));
                if postgres {
                    "title_id IN (SELECT scope_title.value \
                     FROM jsonb_array_elements_text(CAST({} AS JSONB)) AS scope_title(value))"
                        .to_string()
                } else {
                    "title_id IN (SELECT value FROM json_each({}))".to_string()
                }
            }
            // The library's titles are resolved in the statement: the binds
            // stay one per library however large the catalog is.
            TitleHistoryTitleScope::Libraries(library_ids) => {
                args.extend(library_ids.iter().cloned().map(SqlArg::Text));
                format!(
                    "title_id IN (SELECT id FROM titles WHERE library_id IN ({}))",
                    placeholders(library_ids.len())
                )
            }
            // The title store's catalog predicate, tested in the statement:
            // the matching titles are never listed or bound.
            TitleHistoryTitleScope::Matching(predicate) => match title_condition(predicate) {
                Some(condition) => {
                    args.extend(condition.args.iter().cloned());
                    format!(
                        "title_id IN (SELECT titles.id FROM titles WHERE {})",
                        condition.sql
                    )
                }
                None => "1 = 0".to_string(),
            },
        };
        if include_titleless {
            clauses.push(format!("({scope} OR title_id IS NULL)"));
        } else {
            clauses.push(scope);
        }
    }
    if let Some(download_id) = download_id {
        clauses.push("download_id = {}".to_string());
        args.push(SqlArg::Text(download_id.to_string()));
    }
    let mut range = Vec::new();
    if let Some(from) = conditions.occurred_from {
        range.push("occurred_at >= {}");
        args.push(SqlArg::Timestamp(from));
    }
    if let Some(until) = conditions.occurred_until {
        range.push("occurred_at < {}");
        args.push(SqlArg::Timestamp(until));
    }
    if !range.is_empty() {
        let range = range.join(" AND ");
        clauses.push(if conditions.occurred_negate {
            format!("NOT ({range})")
        } else {
            format!("({range})")
        });
    }
    if !conditions.actor_kinds.is_empty() {
        clauses.push(format!(
            "actor_kind IN ({})",
            placeholders(conditions.actor_kinds.len())
        ));
        args.extend(
            conditions
                .actor_kinds
                .iter()
                .map(|kind| SqlArg::Text(kind.as_str().to_string())),
        );
    }
    if !conditions.exclude_actor_kinds.is_empty() {
        clauses.push(format!(
            "actor_kind NOT IN ({})",
            placeholders(conditions.exclude_actor_kinds.len())
        ));
        args.extend(
            conditions
                .exclude_actor_kinds
                .iter()
                .map(|kind| SqlArg::Text(kind.as_str().to_string())),
        );
    }
    (clauses, args)
}

/// The condition a title store compiled, or `None` for a predicate from a
/// store of another kind, which matches nothing rather than everything.
fn title_condition(predicate: &TitleSqlPredicate) -> Option<&TitleSqlCondition> {
    let condition = predicate.downcast_ref::<TitleSqlCondition>();
    debug_assert!(
        condition.is_some(),
        "a title predicate reached the SQL history read from another store"
    );
    condition
}

/// Name of the shared set of matching titles in a merged page read.
const MERGED_PAGE_MATCHING_TITLES: &str = "history_matching_titles";

/// The title-history page read as one bounded newest-first walk per history
/// type, merged, for the pages where that returns the same rows as
/// [`build_title_history_filter_sql`] with `ORDER BY sequence DESC LIMIT
/// page_size OFFSET offset`.
///
/// A predicate naming several event types cannot be answered in sequence
/// order from the per-type index, so SQLite collects and sorts every match
/// before the limit applies. Each branch here names one history type, stops
/// after `offset + page_size` rows, and the merge keeps the newest of those.
/// The branches are disjoint, so nothing is returned twice.
///
/// `None` leaves the page to the single statement: a page scoped to chosen
/// titles or to one download is narrowed by that scope first, and a page of
/// one history type is already a single ordered walk.
pub fn build_title_history_merged_page_sql(
    event_types: Option<&[TitleHistoryEventType]>,
    title_scope: Option<TitleHistoryTitleScope<'_>>,
    include_titleless: bool,
    download_id: Option<&str>,
    conditions: &TitleHistoryConditions,
    page_size: usize,
    offset: usize,
) -> Option<(String, Vec<SqlArg>)> {
    if download_id.is_some()
        || matches!(
            title_scope,
            Some(TitleHistoryTitleScope::Titles(_) | TitleHistoryTitleScope::Libraries([]))
        )
    {
        return None;
    }
    let parts = match event_types {
        None => TITLE_HISTORY_PAGE_DOMAIN_EVENT_TYPES
            .iter()
            .map(|event_type| {
                (
                    "event_type = {}".to_string(),
                    vec![SqlArg::Text(event_type.as_str().to_string())],
                )
            })
            .collect::<Vec<_>>(),
        Some(event_types) => {
            let mut distinct: Vec<TitleHistoryEventType> = Vec::new();
            for event_type in event_types {
                if !distinct.contains(event_type) {
                    distinct.push(*event_type);
                }
            }
            title_history_event_type_parts(&distinct)
        }
    };
    if parts.len() < 2 {
        return None;
    }
    let branch_limit = i64::try_from(offset.saturating_add(page_size)).unwrap_or(i64::MAX);
    let mut args = Vec::new();
    // A catalog predicate is tested once for the whole read: its matching
    // titles are a set every branch shares, not a subquery per branch.
    let mut with_sql = String::new();
    let mut matching_scope = None;
    let mut branch_scope = title_scope;
    if let Some(TitleHistoryTitleScope::Matching(predicate)) = title_scope {
        let scope = match title_condition(predicate) {
            Some(condition) => {
                with_sql = format!(
                    "WITH {MERGED_PAGE_MATCHING_TITLES} AS (SELECT titles.id FROM titles WHERE {}) ",
                    condition.sql
                );
                args.extend(condition.args.iter().cloned());
                format!("title_id IN (SELECT id FROM {MERGED_PAGE_MATCHING_TITLES})")
            }
            None => "1 = 0".to_string(),
        };
        matching_scope = Some(if include_titleless {
            format!("({scope} OR title_id IS NULL)")
        } else {
            scope
        });
        branch_scope = None;
    }
    let mut branches = Vec::with_capacity(parts.len());
    for (index, (part, part_args)) in parts.into_iter().enumerate() {
        let (mut scope_clauses, scope_args) =
            // A title list never reaches this read, so the id-list form does
            // not matter here.
            title_history_scope_clauses(branch_scope, include_titleless, None, conditions, false);
        scope_clauses.extend(matching_scope.clone());
        let mut predicate = part;
        for clause in scope_clauses {
            predicate.push_str(" AND ");
            predicate.push_str(&clause);
        }
        args.extend(part_args);
        args.extend(scope_args);
        args.push(SqlArg::I64(branch_limit));
        branches.push(format!(
            "SELECT * FROM (SELECT {DOMAIN_EVENT_COLUMNS} FROM domain_events WHERE {predicate} ORDER BY sequence DESC LIMIT {{}}) AS history_type_{index}"
        ));
    }
    args.push(SqlArg::I64(page_size as i64));
    args.push(SqlArg::I64(offset as i64));
    Some((
        format!(
            "{with_sql}SELECT * FROM ({}) AS history_page ORDER BY sequence DESC LIMIT {{}} OFFSET {{}}",
            branches.join(" UNION ALL ")
        ),
        args,
    ))
}

/// Domain event types counted by the dashboard activity aggregate, in the
/// order their placeholders are bound.
pub const DASHBOARD_ACTIVITY_DOMAIN_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::ReleaseGrabbed,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::ImportCompleted,
    DomainEventType::ImportRejected,
    DomainEventType::DownloadFailed,
];

/// Build the grouped `COUNT(*)` that powers the dashboard activity tiles.
///
/// One statement covers both windows: the `window_key` projection buckets each
/// row into `current` (`>= current_start`) or `previous`, and the grouping keys
/// are the event type plus the import status extracted from the payload, which
/// is what separates a failed import from a skipped one. Library scoping is a
/// join onto `titles` rather than an `IN` list of title ids, so the bind count
/// stays proportional to the number of libraries instead of the catalog size.
///
/// Callers must reject an empty `library_ids` before calling: an empty `IN ()`
/// list is not valid SQL on either dialect.
pub fn build_dashboard_activity_stats_sql(
    _datastore: &StoreDatastore,
    library_ids: &[String],
    previous_start: DateTime<Utc>,
    current_start: DateTime<Utc>,
    current_end: DateTime<Utc>,
) -> (String, Vec<SqlArg>) {
    let mut args = vec![SqlArg::Timestamp(current_start)];
    args.push(SqlArg::Timestamp(previous_start));
    args.push(SqlArg::Timestamp(current_end));
    args.extend(
        DASHBOARD_ACTIVITY_DOMAIN_EVENT_TYPES
            .iter()
            .map(|event_type| SqlArg::Text(event_type.as_str().to_string())),
    );
    args.push(SqlArg::Text(
        DomainEventType::ImportRejected.as_str().into(),
    ));
    args.push(SqlArg::Text(ImportStatus::Failed.as_str().into()));
    args.extend(library_ids.iter().cloned().map(SqlArg::Text));

    let sql = format!(
        "SELECT
             CASE WHEN domain_events.occurred_at >= {{}} THEN 'current' ELSE 'previous' END AS window_key,
             domain_events.event_type AS event_type,
             domain_events.import_status AS import_status,
             COUNT(*) AS event_count
           FROM domain_events
           JOIN titles ON titles.id = domain_events.title_id
          WHERE domain_events.occurred_at >= {{}}
            AND domain_events.occurred_at < {{}}
            AND domain_events.event_type IN ({event_type_placeholders})
            AND (domain_events.event_type <> {{}} OR domain_events.import_status = {{}})
            AND titles.library_id IN ({library_placeholders})
          GROUP BY window_key, event_type, import_status",
        event_type_placeholders = placeholders(DASHBOARD_ACTIVITY_DOMAIN_EVENT_TYPES.len()),
        library_placeholders = placeholders(library_ids.len()),
    );
    (sql, args)
}

pub const TITLE_HISTORY_PAGE_DOMAIN_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::TitleMoved,
    DomainEventType::TitleRematched,
    DomainEventType::MediaFileReassigned,
    DomainEventType::ReleaseGrabbed,
    DomainEventType::ImportCompleted,
    DomainEventType::ImportRejected,
    DomainEventType::DownloadFailed,
    DomainEventType::DownloadIgnored,
    DomainEventType::DownloadMissing,
    DomainEventType::ReleaseBlocklisted,
    DomainEventType::MediaFileAnalyzed,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileRestored,
    DomainEventType::MediaFileRenamed,
    DomainEventType::SeedingStarted,
    DomainEventType::SeedingCompleted,
];

pub fn json_extract(datastore: &StoreDatastore, column: &str, first: &str, second: &str) -> String {
    match datastore {
        StoreDatastore::Sqlite { .. } => format!("json_extract({column}, '$.{first}.{second}')"),
        StoreDatastore::Postgres { .. } => format!("{column} #>> '{{{first},{second}}}'"),
    }
}

pub fn download_submission_select_sql(datastore: &StoreDatastore, suffix: &str) -> String {
    let episode_set = match datastore {
        StoreDatastore::Sqlite { .. } => {
            "(SELECT group_concat(link.episode_id, char(31))
                FROM download_submission_episode_links link
               WHERE link.download_id = download_submissions.id)"
        }
        StoreDatastore::Postgres { .. } => {
            "(SELECT string_agg(link.episode_id, chr(31))
                FROM download_submission_episode_links link
               WHERE link.download_id = download_submissions.id)"
        }
    };
    format!(
        "SELECT {DOWNLOAD_SUBMISSION_COLUMNS}, {episode_set} AS episode_set_ids FROM download_submissions {suffix}"
    )
}

pub async fn fetch_domain_events(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<DomainEvent>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .into_iter()
        .map(|row| domain_event_from_row(&row))
        .collect()
}

pub async fn fetch_domain_event_by_event_id(
    exec: SqlExec<'_, '_>,
    event_id: &str,
) -> AppResult<Option<DomainEvent>> {
    SqlRuntime::fetch_optional(
        exec,
        &format!("SELECT {DOMAIN_EVENT_COLUMNS} FROM domain_events WHERE event_id = {{}}"),
        &[SqlArg::Text(event_id.to_string())],
    )
    .await?
    .map(|row| domain_event_from_row(&row))
    .transpose()
}

pub async fn fetch_download_submissions(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<DownloadSubmission>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .into_iter()
        .map(|row| download_submission_from_row(&row))
        .collect()
}

pub async fn fetch_imports(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<ImportRecord>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await?
        .into_iter()
        .map(|row| import_record_from_row(&row))
        .collect()
}

pub async fn fetch_snapshot_chunks(
    exec: SqlExec<'_, '_>,
    sql: &str,
    args: &[SqlArg],
) -> AppResult<Vec<ExternalImportMonitorSnapshotChunk>> {
    SqlRuntime::fetch_all(exec, sql, args)
        .await
        .map_err(map_snapshot_chunk_error)?
        .into_iter()
        .map(|row| snapshot_chunk_from_row(&row))
        .collect()
}

pub async fn fetch_delete_commands(
    exec: SqlExec<'_, '_>,
    suffix: &str,
    args: &[SqlArg],
) -> AppResult<Vec<DownloadQueueCommandRecord>> {
    SqlRuntime::fetch_all(
        exec,
        &format!("SELECT {DOWNLOAD_QUEUE_COMMAND_COLUMNS} FROM download_queue_commands {suffix}"),
        args,
    )
    .await?
    .into_iter()
    .map(|row| download_queue_command_from_row(&row))
    .collect()
}

pub async fn fetch_optional_delete_command(
    exec: SqlExec<'_, '_>,
    suffix: &str,
    args: &[SqlArg],
) -> AppResult<Option<DownloadQueueCommandRecord>> {
    SqlRuntime::fetch_optional(
        exec,
        &format!("SELECT {DOWNLOAD_QUEUE_COMMAND_COLUMNS} FROM download_queue_commands {suffix}"),
        args,
    )
    .await?
    .map(|row| download_queue_command_from_row(&row))
    .transpose()
}

pub async fn fetch_optional_workflow_operation(
    exec: SqlExec<'_, '_>,
    id: &str,
) -> AppResult<Option<WorkflowOperationRecord>> {
    SqlRuntime::fetch_optional(
        exec,
        "SELECT * FROM workflow_operations WHERE id = {}",
        &[SqlArg::Text(id.to_string())],
    )
    .await?
    .map(|row| workflow_operation_from_row(&row))
    .transpose()
}

pub fn domain_event_from_row(row: &SqlRow) -> AppResult<DomainEvent> {
    let event_id = row.text("event_id")?;
    let event_type = row.text("event_type")?;
    let encoded_payload = row.opt_bytes("payload_json")?.ok_or_else(|| {
        AppError::Repository(format!(
            "domain event {event_id} ({event_type}) payload is null"
        ))
    })?;
    let decoded_payload = decode_domain_event_payload(&encoded_payload).map_err(|error| {
        AppError::Repository(format!(
            "failed to decode domain event {event_id} ({event_type}): {error}"
        ))
    })?;
    let payload = serde_json::from_value(decoded_payload).map_err(|error| {
        AppError::Repository(format!(
            "failed to deserialize domain event {event_id} ({event_type}): {error}"
        ))
    })?;
    domain_event_from_envelope_row(row, payload)
}

/// Builds an event from a row's envelope columns and an already decoded
/// payload.
fn domain_event_from_envelope_row(
    row: &SqlRow,
    payload: scryer_domain::DomainEventPayload,
) -> AppResult<DomainEvent> {
    let stream_kind = row.text("stream_kind")?;
    Ok(DomainEvent {
        sequence: row.i64("sequence")?,
        event_id: row.text("event_id")?,
        occurred_at: row.timestamp("occurred_at")?,
        actor_kind: DomainEventActorKind::parse(row.text("actor_kind")?.as_str())
            .unwrap_or(DomainEventActorKind::System),
        actor_user_id: row.opt_text("actor_user_id")?,
        actor_display_name: row.text("actor_display_name")?,
        title_id: row.opt_text("title_id")?,
        facet: row
            .opt_text("facet")?
            .as_deref()
            .and_then(MediaFacet::parse),
        correlation_id: row.opt_text("correlation_id")?,
        causation_id: row.opt_text("causation_id")?,
        schema_version: row.i32("schema_version")?,
        stream: stream_from_parts(&stream_kind, row.opt_text("stream_id")?)?,
        payload,
    })
}

pub fn stream_from_parts(kind: &str, identifier: Option<String>) -> AppResult<DomainEventStream> {
    match kind {
        "global" => Ok(DomainEventStream::Global),
        "user" => identifier
            .filter(|id| !id.is_empty())
            .map(|user_id| DomainEventStream::User { user_id })
            .ok_or_else(|| AppError::Repository("domain event missing user stream id".into())),
        "title" => identifier
            .map(|title_id| DomainEventStream::Title { title_id })
            .ok_or_else(|| AppError::Repository("domain event missing title stream id".into())),
        "library_scan" => identifier
            .map(|session_id| DomainEventStream::LibraryScan { session_id })
            .ok_or_else(|| {
                AppError::Repository("domain event missing library scan stream id".into())
            }),
        "job_run" => identifier
            .map(|run_id| DomainEventStream::JobRun { run_id })
            .ok_or_else(|| AppError::Repository("domain event missing job run stream id".into())),
        "download_queue_item" => identifier
            .map(|item_id| DomainEventStream::DownloadQueueItem { item_id })
            .ok_or_else(|| {
                AppError::Repository("domain event missing download queue item stream id".into())
            }),
        other => Err(AppError::Repository(format!(
            "unknown domain event stream kind: {other}"
        ))),
    }
}

pub fn download_submission_from_row(row: &SqlRow) -> AppResult<DownloadSubmission> {
    let download_id = row.text("id")?;
    let download_id = DownloadId::parse(&download_id).ok_or_else(|| {
        AppError::Repository(format!(
            "invalid canonical download id {download_id:?} in download submission"
        ))
    })?;
    let title_id = row.text("title_id")?;
    let episode_id = opt_text_lenient(row, "episode_id")?;
    let collection_id = opt_text_lenient(row, "collection_id")?;
    let series_movie_link_id = opt_text_lenient(row, "series_movie_link_id")?;
    let episode_set_ids = opt_text_lenient(row, "episode_set_ids")?.map(|raw| {
        raw.split('\u{1f}')
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string)
            .collect::<Vec<_>>()
    });
    let source_kind = row
        .opt_text("source_kind")?
        .as_deref()
        .and_then(scryer_application::DownloadSourceKind::parse);
    Ok(DownloadSubmission {
        download_id,
        scope: SubmissionScope::from_persisted(
            &title_id,
            episode_id,
            collection_id,
            series_movie_link_id,
            episode_set_ids,
        ),
        title_id,
        facet: row.text("facet")?,
        download_client_id: row
            .opt_text("download_client_id")?
            .filter(|value| !value.trim().is_empty()),
        download_client_type: row.text("download_client_type")?,
        download_client_item_id: row.text("download_client_item_id")?,
        source_hint: row.opt_text("source_hint")?,
        source_provider_id: row.opt_text("source_provider_id")?,
        source_provider_name: row.opt_text("source_provider_name")?,
        source_kind,
        source_title: row.opt_text("source_title")?,
        info_hash: row.opt_text("info_hash")?,
        release_size_bytes: row.opt_i64("release_size_bytes")?,
        release_listing_json: row.opt_text("release_listing_json")?,
        request_signature: row.opt_text("request_signature")?,
        purpose: row
            .opt_text("purpose")?
            .as_deref()
            .map_or_default(scryer_application::DownloadSubmissionPurpose::from_label),
        // Rows read through a column list without the key are main's.
        profile_slot: opt_text_lenient(row, "profile_slot")?
            .map(scryer_domain::ProfileSlot::from_stored)
            .unwrap_or_else(scryer_domain::ProfileSlot::main),
    })
}

pub fn download_submission_actor_snapshot_from_row(
    row: &SqlRow,
) -> AppResult<Option<DownloadSubmissionActorSnapshot>> {
    let Some(kind_raw) = row.opt_text("actor_kind")? else {
        return Ok(None);
    };
    let kind = DomainEventActorKind::parse(kind_raw.as_str()).unwrap_or(DomainEventActorKind::User);
    let display_name = row
        .opt_text("actor_display_name")?
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| {
            row.opt_text("actor_user_id")
                .ok()
                .flatten()
                .unwrap_or_else(|| kind.as_str().to_string())
        });
    Ok(Some(DownloadSubmissionActorSnapshot {
        kind,
        user_id: row.opt_text("actor_user_id")?,
        display_name,
    }))
}

pub fn import_record_from_row(row: &SqlRow) -> AppResult<ImportRecord> {
    let import_type_raw = row.text("import_type")?;
    let status_raw = row.text("status")?;
    Ok(ImportRecord {
        id: row.text("id")?,
        source_client_id: row
            .opt_text("source_client_id")?
            .filter(|value| !value.trim().is_empty()),
        source_system: row.text("source_system")?,
        source_ref: row.text("source_ref")?,
        import_type: ImportType::parse(&import_type_raw).ok_or_else(|| {
            AppError::Repository(format!("unknown import_type: {import_type_raw}"))
        })?,
        status: ImportStatus::parse(&status_raw).unwrap_or_default(),
        payload_json: json_text_from_row(row, "payload_json")?.unwrap_or_default(),
        result_json: json_text_from_row(row, "result_json")?,
        download_id: row.opt_text("download_id")?,
        import_transfer_phase: row
            .opt_text("import_transfer_phase")?
            .as_deref()
            .and_then(ImportTransferPhase::parse),
        import_transfer_bytes: row.opt_i64("import_transfer_bytes")?,
        import_transfer_total_bytes: row.opt_i64("import_transfer_total_bytes")?,
        import_transfer_started_at: row.opt_timestamp_text("import_transfer_started_at")?,
        import_transfer_updated_at: row.opt_timestamp_text("import_transfer_updated_at")?,
        started_at: row.opt_timestamp_text("started_at")?,
        finished_at: row.opt_timestamp_text("finished_at")?,
        created_at: row.timestamp_text("created_at")?,
        updated_at: row.timestamp_text("updated_at")?,
    })
}

pub fn import_artifact_from_row(row: &SqlRow) -> AppResult<ImportArtifact> {
    Ok(ImportArtifact {
        id: row.text("id")?,
        source_client_id: row
            .opt_text("source_client_id")?
            .filter(|value| !value.trim().is_empty()),
        source_system: row.text("source_system")?,
        source_ref: row.text("source_ref")?,
        import_id: row.opt_text("import_id")?,
        relative_path: row.opt_text("relative_path")?,
        workspace_relative_path: row.opt_text("workspace_relative_path")?,
        normalized_file_name: row.text("normalized_file_name")?,
        media_kind: row.text("media_kind")?,
        title_id: row.opt_text("title_id")?,
        episode_id: row.opt_text("episode_id")?,
        season_number: row.opt_i32("season_number")?,
        episode_number: row.opt_i32("episode_number")?,
        result: row.text("result")?,
        reason_code: row.opt_text("reason_code")?,
        imported_media_file_id: row.opt_text("imported_media_file_id")?,
        created_at: row.timestamp("created_at")?,
    })
}

pub fn snapshot_chunk_from_row(row: &SqlRow) -> AppResult<ExternalImportMonitorSnapshotChunk> {
    let facet_raw = row.text("facet")?;
    let entry_kind_raw = row.text("entry_kind")?;
    Ok(ExternalImportMonitorSnapshotChunk {
        session_id: row.text("session_id")?,
        facet: MediaFacet::parse(&facet_raw).ok_or_else(|| {
            AppError::Repository(format!("invalid monitor snapshot chunk facet: {facet_raw}"))
        })?,
        entry_kind: ExternalImportMonitorSnapshotEntryKind::parse(&entry_kind_raw).ok_or_else(
            || {
                AppError::Repository(format!(
                    "invalid monitor snapshot chunk entry kind: {entry_kind_raw}"
                ))
            },
        )?,
        chunk_index: row.i32("chunk_index")?,
        payload_ndjson: row.text("payload_ndjson")?,
        created_at: row.timestamp_text("created_at")?,
    })
}

pub fn download_queue_command_from_row(row: &SqlRow) -> AppResult<DownloadQueueCommandRecord> {
    let action = row.text("action")?;
    let status = row.text("status")?;
    Ok(DownloadQueueCommandRecord {
        id: row.text("id")?,
        action: DownloadQueueCommandAction::parse(&action).ok_or_else(|| {
            AppError::Repository(format!("unknown download queue action: {action}"))
        })?,
        canonical_download_id: row
            .opt_text("canonical_download_id")?
            .as_deref()
            .and_then(DownloadId::parse),
        client_id: row
            .opt_text("client_id")?
            .filter(|value| !value.trim().is_empty()),
        client_type: row.text("client_type")?,
        download_client_item_id: row.text("download_client_item_id")?,
        is_history: row.bool("is_history")?,
        remove_data: row.bool("remove_data")?,
        status: DownloadQueueDeleteStatus::parse(&status).ok_or_else(|| {
            AppError::Repository(format!("unknown download queue command status: {status}"))
        })?,
        error_text: row.opt_text("error_text")?,
        requested_by_user_id: row.opt_text("requested_by_user_id")?,
        started_at: row.opt_timestamp_text("started_at")?,
        finished_at: row.opt_timestamp_text("finished_at")?,
        created_at: row.timestamp_text("created_at")?,
        updated_at: row.timestamp_text("updated_at")?,
    })
}

pub fn workflow_operation_from_row(row: &SqlRow) -> AppResult<WorkflowOperationRecord> {
    Ok(WorkflowOperationRecord {
        id: row.text("id")?,
        operation_type: row.text("operation_type")?,
        status: row.text("status")?,
        job_key: row.opt_text("job_key")?,
        trigger_source: row.opt_text("trigger_source")?,
        actor_user_id: row.opt_text("actor_user_id")?,
        title_id: row.opt_text("title_id")?,
        collection_id: row.opt_text("collection_id")?,
        episode_id: row.opt_text("episode_id")?,
        release_id: row.opt_text("release_id")?,
        media_file_id: row.opt_text("media_file_id")?,
        external_reference: row.opt_text("external_reference")?,
        progress_json: json_text_from_row(row, "progress_json")?,
        summary_json: json_text_from_row(row, "summary_json")?,
        summary_text: row.opt_text("summary_text")?,
        error_text: row.opt_text("error_text")?,
        started_at: row.opt_timestamp_text("started_at")?,
        completed_at: row.opt_timestamp_text("completed_at")?,
        created_at: row.timestamp_text("created_at")?,
        updated_at: row.timestamp_text("updated_at")?,
        trigger_ref_id: row.opt_text("trigger_ref_id")?,
        runs_on_worker: row.opt_text("runs_on_worker")?,
        outcome_reason: row.opt_text("outcome_reason")?,
        outcome_facts_json: row.opt_text("outcome_facts_json")?,
        transcode_job_id: row.opt_text("transcode_job_id")?,
        progress_done: row.opt_i64("progress_done")?,
        progress_total: row.opt_i64("progress_total")?,
        progress_unit: row.opt_text("progress_unit")?,
        progress_rate: row.opt_f64("progress_rate")?,
        progress_estimated_finish_at: row.opt_timestamp_text("progress_estimated_finish_at")?,
        progress_phase: row.opt_text("progress_phase")?,
    })
}

pub fn job_run_record_from_workflow(record: WorkflowOperationRecord) -> AppResult<JobRunRecord> {
    let job_key = record
        .job_key
        .as_deref()
        .and_then(JobKey::parse)
        .ok_or_else(|| AppError::Repository("workflow operation missing valid job_key".into()))?;
    let trigger_source = record
        .trigger_source
        .as_deref()
        .and_then(JobTriggerSource::parse)
        .ok_or_else(|| {
            AppError::Repository("workflow operation missing valid trigger_source".into())
        })?;
    let status = JobRunStatus::parse(&record.status)
        .ok_or_else(|| AppError::Repository("workflow operation missing valid status".into()))?;
    Ok(JobRunRecord {
        id: record.id,
        job_key,
        operation_type: record.operation_type,
        status,
        trigger_source,
        actor_user_id: record.actor_user_id,
        progress_json: record.progress_json,
        summary_json: record.summary_json,
        summary_text: record.summary_text,
        error_text: record.error_text,
        started_at: parse_datetime_or_now(record.started_at.as_deref()),
        completed_at: record
            .completed_at
            .as_deref()
            .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            .map(|value| value.with_timezone(&Utc)),
        created_at: parse_datetime_or_now(Some(&record.created_at)),
        updated_at: parse_datetime_or_now(Some(&record.updated_at)),
        activity: JobRunActivity {
            trigger_ref_id: record.trigger_ref_id,
            runs_on: JobRunsOn::from_worker(record.runs_on_worker),
            subject: JobRunSubject {
                title_id: record.title_id,
                collection_id: record.collection_id,
                episode_id: record.episode_id,
                release_id: record.release_id,
                media_file_id: record.media_file_id,
            },
            progress: JobRunProgress {
                done: record.progress_done,
                total: record.progress_total,
                // An unknown unit reads as none rather than failing the run.
                unit: record
                    .progress_unit
                    .as_deref()
                    .and_then(JobProgressUnit::parse),
                rate: record.progress_rate,
                estimated_finish_at: record
                    .progress_estimated_finish_at
                    .as_deref()
                    .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
                    .map(|value| value.with_timezone(&Utc)),
                phase: record.progress_phase,
            },
            outcome_reason: record.outcome_reason,
            outcome_facts: facts_from_stored(record.outcome_facts_json.as_deref()),
            queue: None,
            source_read: None,
            transcode_job_id: record.transcode_job_id,
        },
    })
}

pub fn workflow_operation_info(record: WorkflowOperationRecord) -> WorkflowOperationInfo {
    WorkflowOperationInfo {
        id: record.id,
        operation_type: record.operation_type,
        status: record.status,
        actor_user_id: record.actor_user_id,
        progress_json: record.progress_json,
        started_at: record.started_at,
        completed_at: record.completed_at,
        created_at: record.created_at,
        updated_at: record.updated_at,
    }
}

pub async fn execute_write(
    datastore: &StoreDatastore,
    op_name: &'static str,
    sql: String,
    args: Vec<SqlArg>,
) -> AppResult<u64> {
    SqlRuntime::run_in_transaction(datastore, op_name, move |tx| {
        let sql = sql.clone();
        let args = args.clone();
        Box::pin(async move { SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await })
    })
    .await
}

pub async fn update_delete_command_status(
    datastore: &StoreDatastore,
    id: &str,
    status: DownloadQueueDeleteStatus,
    error_text: Option<&str>,
) -> AppResult<()> {
    let now = Utc::now();
    let started_at = match status {
        DownloadQueueDeleteStatus::Running => Some(now),
        _ => None,
    };
    let finished_at = match status {
        DownloadQueueDeleteStatus::Completed | DownloadQueueDeleteStatus::Failed => Some(now),
        _ => None,
    };
    execute_write(
        datastore,
        "update_delete_download_command_status",
        "UPDATE download_queue_commands
         SET status = {},
             error_text = {},
             started_at = COALESCE({}, started_at),
             finished_at = {},
             updated_at = {}
         WHERE id = {}"
            .to_string(),
        vec![
            SqlArg::Text(status.as_str().to_string()),
            SqlArg::OptText(error_text.map(str::to_string)),
            SqlArg::OptTimestamp(started_at),
            SqlArg::OptTimestamp(finished_at),
            SqlArg::Timestamp(now),
            SqlArg::Text(id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

pub fn persisted_submission_scope(
    scope: &SubmissionScope,
) -> (Option<&str>, Option<&str>, Option<&str>) {
    (
        scope.persisted_episode_id(),
        scope.persisted_collection_id(),
        scope.persisted_series_movie_link_id(),
    )
}

pub fn persisted_episode_set_ids(scope: &SubmissionScope) -> &[String] {
    match scope {
        SubmissionScope::EpisodeSet { episode_ids } => episode_ids.as_slice(),
        _ => &[],
    }
}

pub(crate) const DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE: usize = 400;

pub fn chunk_download_submission_client_items(
    client_items: &[ClientJobLocator],
) -> Vec<Vec<ClientJobLocator>> {
    let deduped = dedupe_identities(client_items);
    deduped
        .chunks(DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE)
        .map(|chunk| chunk.to_vec())
        .collect()
}

pub fn dedupe_identities(identities: &[ClientJobLocator]) -> Vec<ClientJobLocator> {
    let mut seen = HashSet::with_capacity(identities.len());
    let mut deduped = Vec::with_capacity(identities.len());
    for identity in identities {
        if seen.insert((
            normalize_download_client_id(identity.client_id.as_deref()),
            identity.client_type.clone(),
            identity.item_id.clone(),
        )) {
            deduped.push(identity.clone());
        }
    }
    deduped
}

pub fn normalize_download_client_id(value: Option<&str>) -> String {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("")
        .to_string()
}

pub fn placeholders(count: usize) -> String {
    std::iter::repeat_n("{}", count)
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn json_arg_for_datastore(
    datastore: &StoreDatastore,
    value: Option<&str>,
) -> AppResult<SqlArg> {
    match datastore {
        StoreDatastore::Sqlite { .. } => Ok(SqlArg::OptText(value.map(str::to_string))),
        StoreDatastore::Postgres { .. } => value
            .map(postgres_json_value)
            .transpose()
            .map(SqlArg::OptJson),
    }
}

pub fn json_arg_for_tx(tx: &SqlTx<'_>, value: Option<&str>) -> AppResult<SqlArg> {
    match tx {
        SqlTx::Sqlite(_) => Ok(SqlArg::OptText(value.map(str::to_string))),
        SqlTx::Postgres(_) => value
            .map(postgres_json_value)
            .transpose()
            .map(SqlArg::OptJson),
    }
}

pub fn postgres_json_value(value: &str) -> AppResult<JsonValue> {
    Ok(serde_json::from_str(value).unwrap_or_else(|_| JsonValue::String(value.to_string())))
}

pub fn json_from_row(row: &SqlRow, column: &str) -> AppResult<JsonValue> {
    match row {
        SqlRow::Sqlite(row) => {
            let raw: String = row.try_get(column).map_err(repo_err)?;
            serde_json::from_str(&raw).map_err(repo_err)
        }
        SqlRow::Postgres(row) => {
            let raw: Json<JsonValue> = row.try_get(column).map_err(repo_err)?;
            Ok(raw.0)
        }
    }
}

pub fn json_text_from_row(row: &SqlRow, column: &str) -> AppResult<Option<String>> {
    match row {
        SqlRow::Sqlite(row) => row.try_get(column).map_err(repo_err),
        SqlRow::Postgres(row) => {
            let raw: Option<Json<JsonValue>> = row.try_get(column).map_err(repo_err)?;
            Ok(raw.map(|value| json_value_as_string(value.0)))
        }
    }
}

pub fn json_value_as_string(value: JsonValue) -> String {
    match value {
        JsonValue::String(value) => value,
        value => value.to_string(),
    }
}

pub fn opt_text_lenient(row: &SqlRow, column: &str) -> AppResult<Option<String>> {
    match row {
        SqlRow::Sqlite(row) => Ok(row.try_get::<Option<String>, _>(column).ok().flatten()),
        SqlRow::Postgres(row) => Ok(row.try_get::<Option<String>, _>(column).ok().flatten()),
    }
}

pub fn opt_timestamp_arg(value: Option<&str>) -> SqlArg {
    SqlArg::OptTimestamp(
        value
            .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
            .map(|value| value.with_timezone(&Utc)),
    )
}

pub fn parse_datetime_or_now(value: Option<&str>) -> DateTime<Utc> {
    value
        .and_then(|value| chrono::DateTime::parse_from_rfc3339(value).ok())
        .map(|value| value.with_timezone(&Utc))
        .unwrap_or_else(Utc::now)
}

pub fn map_snapshot_chunk_error(error: AppError) -> AppError {
    if error.repository_kind() == Some(scryer_application::RepositoryErrorKind::MissingTable) {
        return AppError::Repository(
            "database is missing external_import_monitor_snapshot_chunks; restart with a build that includes migration 0117_external_import_monitor_snapshot_chunks and let migrations complete".into(),
        );
    }
    error
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn domain_event_list_sql_pushes_down_event_type_filter() {
        let (sql, args) = build_domain_event_list_sql(&DomainEventFilter {
            after_sequence: Some(42),
            event_types: Some(vec![
                DomainEventType::TitleAdded,
                DomainEventType::ImportCompleted,
            ]),
            limit: 100,
            ..DomainEventFilter::default()
        });

        assert!(sql.contains("event_type IN ({}, {})"));
        assert!(sql.contains("sequence > {}"));
        assert!(sql.contains("ORDER BY sequence ASC"));
        assert_eq!(args.len(), 4);
    }

    #[test]
    fn postgres_import_request_upsert_qualifies_target_canonical_download_id() {
        let sql = import_request_upsert_sql_for_backend(true);

        assert!(sql.contains(
            "canonical_download_id = COALESCE(excluded.canonical_download_id, imports.canonical_download_id)"
        ));
    }
}

#[cfg(test)]
#[path = "import_row_per_download_tests.rs"]
mod import_row_per_download_tests;
