use async_trait::async_trait;
use chrono::{DateTime, Duration, Utc};
use scryer_application::{
    AppError, AppResult, ClientJobLocator, DownloadClientBindingRecord, DownloadOrigin,
    DownloadRecord, DownloadRegistryRepository, ObservationResolution, ObservationTouch,
    ObservedClientJob,
};
use scryer_domain::download_identity::DownloadId;

use super::normalize_download_client_id;
use super::unique_violation::is_unique_violation;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

#[derive(Clone)]
pub struct DownloadRegistryStore {
    datastore: StoreDatastore,
}

struct ObservationState {
    first_observed_at: Option<DateTime<Utc>>,
    last_observed_at: Option<DateTime<Utc>>,
    /// The download's end marker. See `DownloadRecord::terminal_at`: it is the
    /// difference between "Scryer is done with this download" and "Scryer lost
    /// the binding while the job is still live in a client".
    terminal_at: Option<DateTime<Utc>>,
}

struct ActiveObservationBinding {
    binding: DownloadClientBindingRecord,
    state: ObservationState,
}

impl DownloadRegistryStore {
    pub fn new(datastore: StoreDatastore) -> Self {
        Self { datastore }
    }

    async fn resolve_observation_attempt(
        &self,
        observation: &ObservedClientJob,
    ) -> AppResult<ObservationResolution> {
        let observation = observation.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "resolve_download_observation", move |tx| {
            let observation = observation.clone();
            Box::pin(async move { resolve_observation_tx(tx, &observation).await })
        })
        .await
    }

    /// Insert-or-load recovery for a first observation that lost the race for
    /// its locator.
    ///
    /// The attempt's transaction is already gone: a failed statement poisons a
    /// postgres transaction, and `run_in_transaction` propagates the error
    /// without committing, so the whole attempt (including its `downloads`
    /// insert) has rolled back and nothing can be salvaged in place. Recovery
    /// therefore runs in a *fresh* transaction that simply re-reads the active
    /// binding the winner committed — the winner is durable by the time the
    /// loser's unique violation surfaces, so a single retry is enough.
    ///
    /// `conflict` is the original unique violation and is returned unchanged
    /// when no winner is visible, so a genuine constraint failure is never
    /// swallowed or turned into an invented identity.
    async fn converge_on_locator_winner(
        &self,
        observation: &ObservedClientJob,
        conflict: AppError,
    ) -> AppResult<ObservationResolution> {
        let locator = observation.locator.clone();
        let observation = observation.clone();
        let resolution = SqlRuntime::run_in_transaction(
            &self.datastore,
            "converge_download_observation_on_locator_winner",
            move |tx| {
                let observation = observation.clone();
                Box::pin(async move {
                    let token_id = wire_token_id(&observation);
                    resolve_against_active_locator_tx(tx, &observation, token_id).await
                })
            },
        )
        .await?;
        let Some(resolution) = resolution else {
            return Err(conflict);
        };
        tracing::debug!(
            client_id = locator.client_id.as_deref().unwrap_or_default(),
            client_type = %locator.client_type,
            item_id = %locator.item_id,
            resolution = ?resolution,
            "converged a racing first observation onto the locator's committed winner"
        );
        Ok(resolution)
    }
}

#[async_trait]
impl DownloadRegistryRepository for DownloadRegistryStore {
    async fn resolve_observation(
        &self,
        observation: &ObservedClientJob,
    ) -> AppResult<ObservationResolution> {
        match self.resolve_observation_attempt(observation).await {
            // A concurrent writer committed this locator's active binding
            // between the pre-insert re-check and the insert, so the insert hit
            // the active-locator unique index (or, for a token-bearing first
            // sighting of an already-adopted token, the `downloads` primary
            // key). Converge on the winner instead of failing the cycle. On
            // sqlite the writer gate serializes transactions, so this arm is
            // unreachable there.
            Err(error) if is_unique_violation(&error) => {
                self.converge_on_locator_winner(observation, error).await
            }
            result => result,
        }
    }

    async fn load_download(&self, id: &DownloadId) -> AppResult<Option<DownloadRecord>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id, origin, created_at, first_observed_at, last_observed_at, terminal_at
             FROM downloads
             WHERE id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .map(download_from_row)
        .transpose()
    }

    async fn load_binding(
        &self,
        id: &DownloadId,
    ) -> AppResult<Option<DownloadClientBindingRecord>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                    native_item_id, created_at, last_seen_at, ended_at
             FROM download_client_bindings
             WHERE download_id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await?
        .map(binding_from_row)
        .transpose()
    }

    async fn ended_bindings(&self, ids: &[DownloadId]) -> AppResult<Vec<DownloadId>> {
        let mut ended = Vec::new();
        for chunk in ids.chunks(256) {
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let query = format!(
                "SELECT download_id FROM download_client_bindings WHERE ended_at IS NOT NULL AND download_id IN ({placeholders})"
            );
            let args = chunk
                .iter()
                .map(|id| SqlArg::Text(id.to_string()))
                .collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &query, &args).await? {
                ended.push(download_id_from_column(&row, "download_id")?);
            }
        }
        Ok(ended)
    }

    async fn find_active_binding_by_locator(
        &self,
        locator: &ClientJobLocator,
    ) -> AppResult<Option<DownloadClientBindingRecord>> {
        SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                    native_item_id, created_at, last_seen_at, ended_at
             FROM download_client_bindings
             WHERE ended_at IS NULL
               AND native_item_id IS NOT NULL
               AND LOWER(TRIM(COALESCE(client_type_snapshot, ''))) = {}
               AND native_item_id = {}
               AND COALESCE(client_config_id, '') = {}
             ORDER BY created_at, download_id
             LIMIT 1",
            &[
                SqlArg::Text(locator.client_type.clone()),
                SqlArg::Text(locator.item_id.clone()),
                SqlArg::Text(locator.client_id.clone().unwrap_or_default()),
            ],
        )
        .await?
        .map(binding_from_row)
        .transpose()
    }

    async fn list_never_observed_submission_bindings(
        &self,
        created_before: DateTime<Utc>,
    ) -> AppResult<Vec<DownloadClientBindingRecord>> {
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT b.download_id, b.client_config_id, b.client_type_snapshot,
                    b.client_name_snapshot, b.native_item_id, b.created_at, b.last_seen_at,
                    b.ended_at
             FROM download_client_bindings b
             JOIN downloads d ON d.id = b.download_id
             WHERE b.ended_at IS NULL
               AND b.native_item_id IS NOT NULL
               AND b.created_at < {}
               AND d.origin = 'scryer_submission'
               AND (d.first_observed_at IS NULL OR EXISTS (
                   SELECT 1 FROM download_identity_states st
                   WHERE st.canonical_download_id = d.id AND st.tracked_state = 'missing'
               ))
               AND d.terminal_at IS NULL
             ORDER BY b.created_at, b.download_id",
            &[SqlArg::Timestamp(created_before)],
        )
        .await?
        .into_iter()
        .map(binding_from_row)
        .collect()
    }

    async fn move_submission_binding(
        &self,
        id: &DownloadId,
        submitted: &ClientJobLocator,
        listed: &ClientJobLocator,
    ) -> AppResult<bool> {
        if self.find_active_binding_by_locator(listed).await?.is_some() {
            return Ok(false);
        }
        let id = id.to_string();
        let submitted = submitted.item_id.clone();
        let listed = listed.item_id.clone();
        let moved = SqlRuntime::run_in_transaction(
            &self.datastore,
            "move_download_submission_binding",
            move |tx| {
                let (id, submitted, listed) = (id.clone(), submitted.clone(), listed.clone());
                Box::pin(async move {
                    let moved = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE download_client_bindings
                            SET native_item_id = {}
                          WHERE download_id = {}
                            AND native_item_id = {}
                            AND ended_at IS NULL",
                        &[
                            SqlArg::Text(listed.clone()),
                            SqlArg::Text(id.clone()),
                            SqlArg::Text(submitted.clone()),
                        ],
                    )
                    .await?;
                    if moved == 0 {
                        return Ok(false);
                    }
                    for statement in [
                        "UPDATE download_submissions
                            SET download_client_item_id = {}
                          WHERE id = {}
                            AND download_client_item_id = {}",
                        "UPDATE download_identity_states
                            SET download_client_item_id = {}
                          WHERE canonical_download_id = {}
                            AND download_client_item_id = {}",
                    ] {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            statement,
                            &[
                                SqlArg::Text(listed.clone()),
                                SqlArg::Text(id.clone()),
                                SqlArg::Text(submitted.clone()),
                            ],
                        )
                        .await?;
                    }
                    Ok(true)
                })
            },
        )
        .await;
        match moved {
            // Another writer bound the listed job first: it is that download's.
            Err(error) if is_unique_violation(&error) => Ok(false),
            moved => moved,
        }
    }

    /// Write every due freshness refresh in ONE transaction.
    ///
    /// Callers reach this only for downloads whose identity they already
    /// resolved and whose 60 s throttle has lapsed, so the batch is the whole
    /// cost of keeping `last_seen_at`/`last_observed_at` current for a client
    /// tick — instead of a `resolve_observation` transaction per row per tick
    /// that mostly decided to write nothing.
    async fn touch_observations(&self, touches: &[ObservationTouch]) -> AppResult<()> {
        if touches.is_empty() {
            return Ok(());
        }
        let touches = touches.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "touch_download_observations", move |tx| {
            let touches = touches.clone();
            Box::pin(async move {
                for touch in touches {
                    touch_observation_timestamps_tx(tx, touch.download_id, touch.observed_at)
                        .await?;
                }
                Ok(())
            })
        })
        .await
    }

    /// End a binding and finish the download it belonged to.
    ///
    /// Every caller reaches here because Scryer is *done* with the download: a
    /// completed queue or history delete
    /// (`integration::download_queue_commands`), an explicit operator ignore
    /// (`integration::workflow::tracked_commands`),
    /// or a stale binding proven by a completed delete
    /// (`download_identity::heal_binding_after_completed_delete`). So the
    /// download is marked terminal in the same transaction.
    ///
    /// This is load-bearing for the observation resolver: an ended binding on a
    /// *non-terminal* download is rebound onto whichever client reports the job
    /// next. Without the terminal marker written here, a listing that predates
    /// one of those deletes would rebind the item and undo the delete.
    async fn end_binding(&self, id: &DownloadId) -> AppResult<()> {
        self.end_bindings(&[*id]).await
    }

    async fn bindings_have_password_retry(&self, ids: &[DownloadId]) -> AppResult<bool> {
        for chunk in ids.chunks(256) {
            let placeholders = vec!["{}"; chunk.len()].join(", ");
            let mut args = chunk
                .iter()
                .map(|id| SqlArg::Text(id.to_string()))
                .collect::<Vec<_>>();
            args.push(SqlArg::Text(
                scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into(),
            ));
            if SqlRuntime::fetch_optional(self.datastore.read_exec(),
                &format!("SELECT id FROM download_identity_states WHERE canonical_download_id IN ({placeholders}) AND reason = {{}} AND EXISTS (SELECT 1 FROM download_client_bindings b WHERE b.download_id = download_identity_states.canonical_download_id AND b.ended_at IS NULL) LIMIT 1"),
                &args).await?.is_some() {
                return Ok(true);
            }
        }
        Ok(false)
    }

    async fn end_bindings(&self, ids: &[DownloadId]) -> AppResult<()> {
        self.end_bindings_in_transaction(ids, false).await
    }

    async fn end_bindings_for_deleted_title(&self, ids: &[DownloadId]) -> AppResult<()> {
        self.end_bindings_in_transaction(ids, true).await
    }
}

impl DownloadRegistryStore {
    /// End each binding and mark its download terminal under the retry lock.
    /// A pending password retry preserves the binding unless
    /// `retire_password_retries` is set, in which case the retry fence and the
    /// submission's stored retry state are removed in the same transaction.
    async fn end_bindings_in_transaction(
        &self,
        ids: &[DownloadId],
        retire_password_retries: bool,
    ) -> AppResult<()> {
        let mut ids = ids.iter().map(ToString::to_string).collect::<Vec<_>>();
        // Acquire per-download locks in a stable order across concurrent batches.
        ids.sort_unstable();
        ids.dedup();
        SqlRuntime::run_in_transaction(&self.datastore, "end_download_client_binding", move |tx| {
            let ids = ids.clone();
            Box::pin(async move {
                for id in ids {
                super::import_store::lock_retry_download(tx, &id).await?;
                if retire_password_retries {
                    SqlRuntime::execute(SqlExec::Tx(tx),
                        "DELETE FROM download_identity_states WHERE canonical_download_id = {} AND reason = {}",
                        &[SqlArg::Text(id.clone()), SqlArg::Text(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into())]).await?;
                    SqlRuntime::execute(SqlExec::Tx(tx),
                        "UPDATE download_submissions SET password_retry_state = NULL WHERE id = {}",
                        &[SqlArg::Text(id.clone())]).await?;
                }
                if SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT id FROM download_identity_states WHERE canonical_download_id = {} AND reason = {} AND EXISTS (SELECT 1 FROM download_client_bindings b WHERE b.download_id = download_identity_states.canonical_download_id AND b.ended_at IS NULL) LIMIT 1",
                    &[SqlArg::Text(id.clone()), SqlArg::Text(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into())]).await?.is_some() {
                    return Err(AppError::validation_refused(crate::error_reasons::WorkflowStoreReason::PasswordRetryAwaitingReconciliation, "password retry is awaiting reconciliation; binding preserved"));
                }
                let ended_at = Utc::now();
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_client_bindings
                     SET ended_at = {}
                     WHERE download_id = {}
                       AND ended_at IS NULL",
                    &[SqlArg::Timestamp(ended_at), SqlArg::Text(id.clone())],
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE downloads
                     SET terminal_at = {}
                     WHERE id = {}
                       AND terminal_at IS NULL",
                    &[SqlArg::Timestamp(ended_at), SqlArg::Text(id)],
                )
                .await?;
                }
                Ok(())
            })
        })
        .await
    }
}

async fn resolve_observation_tx(
    tx: &mut SqlTx<'_>,
    observation: &ObservedClientJob,
) -> AppResult<ObservationResolution> {
    let token_id = wire_token_id(observation);
    if let Some(resolution) = resolve_against_active_locator_tx(tx, observation, token_id).await? {
        return Ok(resolution);
    }

    if let Some(token_id) = token_id {
        if let Some(state) = observation_state_for_download_tx(tx, token_id).await? {
            let mut attached = false;
            let binding = match binding_for_download_tx(tx, token_id).await? {
                // An unbound binding may only adopt an observation from the
                // client it was submitted to; a mismatch falls through to the
                // catch-all conflict arm below instead of writing a binding
                // that mixes one client's config with another's native item.
                Some(binding)
                    if binding.ended_at.is_none()
                        && binding.native_item_id.is_none()
                        && unbound_binding_accepts_locator(&binding, &observation.locator) =>
                {
                    attach_unbound_binding_tx(tx, token_id, observation).await?;
                    attached = true;
                    Some(binding)
                }
                Some(binding) if binding_matches_locator(&binding, &observation.locator) => {
                    Some(binding)
                }
                // An ended binding is the end of a *binding*, not necessarily
                // the end of the download. `terminal_at` is the marker that
                // tells the two apart.
                //
                // Terminal: Scryer finished with this download — a completed
                // queue or history delete, a removal from the client, or the
                // deletion of the client config that owned it. Re-observing it
                // must not resurrect it, exactly as Sonarr's terminal history
                // states (Imported/Failed/Ignored) make later polls leave the
                // item alone.
                //
                // Not terminal: the binding was lost while the job is still
                // live in a client — the client config was re-created under a
                // new id, a backup predating the delete was restored, or
                // migration 0242 ended an unattributable binding. Sonarr keys
                // purely on the download id and re-tracks the item under
                // whichever client reports it, so the same canonical download
                // is re-pointed at the observing client here. The locator is
                // free: `resolve_against_active_locator_tx` above returned
                // `None`, so no active binding claims it, and the active-locator
                // unique index backstops a concurrent writer.
                Some(binding) if binding.ended_at.is_some() => {
                    if state.terminal_at.is_some() {
                        return Ok(ObservationResolution::BindingAlreadyEnded);
                    }
                    rebind_ended_binding_tx(tx, token_id, observation).await?;
                    touch_observation_tx(tx, token_id, observation).await?;
                    return Ok(ObservationResolution::Rebound {
                        download_id: token_id,
                    });
                }
                Some(binding) if binding.ended_at.is_none() && binding.native_item_id.is_some() => {
                    return Ok(locator_conflict(token_id, binding.download_id));
                }
                Some(binding) => {
                    return Ok(locator_conflict(token_id, binding.download_id));
                }
                None => {
                    create_bound_binding_tx(tx, token_id, observation).await?;
                    attached = true;
                    None
                }
            };
            if attached {
                touch_observation_tx(tx, token_id, observation).await?;
            } else if let Some(binding) = binding {
                touch_observation_if_stale_tx(tx, token_id, &state, &binding, observation).await?;
            }
            return Ok(ObservationResolution::Resolved {
                download_id: token_id,
                newly_foreign: false,
                attached: true,
            });
        }

        return create_token_observation_tx(tx, observation, token_id).await;
    }

    let candidates = ambiguous_submission_candidates_tx(tx, observation).await?;
    if let [download_id] = candidates.as_slice() {
        attach_unbound_binding_tx(tx, *download_id, observation).await?;
        touch_observation_tx(tx, *download_id, observation).await?;
        return Ok(ObservationResolution::Resolved {
            download_id: *download_id,
            newly_foreign: false,
            attached: true,
        });
    }

    // The active-locator unique index (0180) backstops this, but re-check in
    // this transaction so serialized-writer engines converge without erroring.
    if let Some(active_binding) =
        active_observation_binding_by_locator_tx(tx, &observation.locator).await?
    {
        let ActiveObservationBinding { binding, state } = active_binding;
        touch_observation_if_stale_tx(tx, binding.download_id, &state, &binding, observation)
            .await?;
        return Ok(ObservationResolution::Resolved {
            download_id: binding.download_id,
            newly_foreign: false,
            attached: false,
        });
    }

    // A tokenless observation of a native item Scryer has already finished
    // with is the same item still sitting in the client, not a new download.
    // The ended binding is the durable record of that decision (a queue or
    // history delete, an import, a failure), the way Sonarr's latest
    // download-history row for the client's native id makes later polls skip
    // an Ignored, Imported or Failed item instead of re-tracking it. Minting a
    // foreign identity here would give one locator two canonical downloads —
    // the poll whose listing predates a history delete resolves after the
    // binding ended and used to do exactly that. A genuine re-grab is
    // unaffected: its submission binding is resolved by the arms above before
    // this check is reached.
    if ended_binding_exists_by_locator_tx(tx, &observation.locator).await? {
        return Ok(ObservationResolution::BindingAlreadyEnded);
    }

    let download_id = DownloadId::new();
    create_foreign_observation_tx(tx, download_id, observation).await?;
    Ok(ObservationResolution::Resolved {
        download_id,
        newly_foreign: true,
        attached: false,
    })
}

/// Record the first sighting of a token that had no `downloads` row when
/// [`resolve_observation_tx`] looked it up.
///
/// The writer gate serializes SQLite writers, but a datastore with concurrent
/// writers can commit the token's own download and binding (the grab that
/// minted the token) between that lookup and this insert. The locator is
/// re-checked with the same step that opens [`resolve_observation_tx`], so a
/// binding that belongs to this token resolves to it and only a binding held
/// by a different download is a conflict.
async fn create_token_observation_tx(
    tx: &mut SqlTx<'_>,
    observation: &ObservedClientJob,
    token_id: DownloadId,
) -> AppResult<ObservationResolution> {
    if let Some(resolution) =
        resolve_against_active_locator_tx(tx, observation, Some(token_id)).await?
    {
        return Ok(resolution);
    }
    create_foreign_observation_tx(tx, token_id, observation).await?;
    Ok(ObservationResolution::Resolved {
        download_id: token_id,
        newly_foreign: true,
        attached: false,
    })
}

fn wire_token_id(observation: &ObservedClientJob) -> Option<DownloadId> {
    observation
        .wire_token
        .as_deref()
        .and_then(DownloadId::from_wire)
}

/// Resolve an observation against the active binding that already owns its
/// locator, or `None` when no such binding exists.
///
/// This is both the first step of [`resolve_observation_tx`] and the whole of
/// the insert-or-load recovery: a loser of the active-locator race re-runs
/// exactly this step in a fresh transaction and lands on the winner.
async fn resolve_against_active_locator_tx(
    tx: &mut SqlTx<'_>,
    observation: &ObservedClientJob,
    token_id: Option<DownloadId>,
) -> AppResult<Option<ObservationResolution>> {
    let Some(ActiveObservationBinding { binding, state }) =
        active_observation_binding_by_locator_tx(tx, &observation.locator).await?
    else {
        return Ok(None);
    };
    if let Some(token_id) = token_id
        && token_id != binding.download_id
    {
        return Ok(Some(locator_conflict(token_id, binding.download_id)));
    }
    touch_observation_if_stale_tx(tx, binding.download_id, &state, &binding, observation).await?;
    Ok(Some(ObservationResolution::Resolved {
        download_id: binding.download_id,
        newly_foreign: false,
        attached: false,
    }))
}

async fn active_observation_binding_by_locator_tx(
    tx: &mut SqlTx<'_>,
    locator: &ClientJobLocator,
) -> AppResult<Option<ActiveObservationBinding>> {
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT b.download_id, b.client_config_id, b.client_type_snapshot, b.client_name_snapshot,
                b.native_item_id, b.created_at, b.last_seen_at, b.ended_at,
                d.first_observed_at, d.last_observed_at, d.terminal_at
         FROM download_client_bindings b
         JOIN downloads d ON d.id = b.download_id
         WHERE b.ended_at IS NULL
           AND b.native_item_id IS NOT NULL
           AND COALESCE(b.client_config_id, '') = {}
           AND LOWER(TRIM(COALESCE(b.client_type_snapshot, ''))) = {}
           AND b.native_item_id = {}
         ORDER BY b.created_at, b.download_id
         LIMIT 1",
        &[
            SqlArg::Text(locator.client_id.clone().unwrap_or_default()),
            SqlArg::Text(locator.client_type.clone()),
            SqlArg::Text(locator.item_id.clone()),
        ],
    )
    .await?
    .map(|row| {
        Ok(ActiveObservationBinding {
            state: ObservationState {
                first_observed_at: optional_timestamp_from_row(&row, "first_observed_at")?,
                last_observed_at: optional_timestamp_from_row(&row, "last_observed_at")?,
                terminal_at: optional_timestamp_from_row(&row, "terminal_at")?,
            },
            binding: binding_from_row(row)?,
        })
    })
    .transpose()
}

/// Whether any ended binding names this locator's configured client and
/// native item. Compared the way `active_observation_binding_by_locator_tx`
/// compares them, so the two lookups agree on which bindings belong to a
/// locator.
async fn ended_binding_exists_by_locator_tx(
    tx: &mut SqlTx<'_>,
    locator: &ClientJobLocator,
) -> AppResult<bool> {
    Ok(SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT download_id
         FROM download_client_bindings
         WHERE ended_at IS NOT NULL
           AND native_item_id IS NOT NULL
           AND COALESCE(client_config_id, '') = {}
           AND LOWER(TRIM(COALESCE(client_type_snapshot, ''))) = {}
           AND native_item_id = {}
         ORDER BY ended_at DESC, download_id
         LIMIT 1",
        &[
            SqlArg::Text(locator.client_id.clone().unwrap_or_default()),
            SqlArg::Text(locator.client_type.clone()),
            SqlArg::Text(locator.item_id.clone()),
        ],
    )
    .await?
    .is_some())
}

async fn binding_for_download_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
) -> AppResult<Option<DownloadClientBindingRecord>> {
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at, last_seen_at, ended_at
         FROM download_client_bindings
         WHERE download_id = {}",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .map(binding_from_row)
    .transpose()
}

async fn observation_state_for_download_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
) -> AppResult<Option<ObservationState>> {
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT first_observed_at, last_observed_at, terminal_at
         FROM downloads
         WHERE id = {}",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .map(|row| {
        Ok(ObservationState {
            first_observed_at: optional_timestamp_from_row(&row, "first_observed_at")?,
            last_observed_at: optional_timestamp_from_row(&row, "last_observed_at")?,
            terminal_at: optional_timestamp_from_row(&row, "terminal_at")?,
        })
    })
    .transpose()
}

async fn ambiguous_submission_candidates_tx(
    tx: &mut SqlTx<'_>,
    observation: &ObservedClientJob,
) -> AppResult<Vec<DownloadId>> {
    let Some(observed_name) = normalized_observed_name(observation.observed_name.as_deref()) else {
        return Ok(Vec::new());
    };
    let rows = SqlRuntime::fetch_all(
        SqlExec::Tx(tx),
        "SELECT b.download_id
         FROM download_client_bindings b
         JOIN download_submissions s ON s.id = b.download_id
         WHERE b.ended_at IS NULL
           AND b.native_item_id IS NULL
           AND COALESCE(b.client_config_id, '') = {}
           AND LOWER(TRIM(COALESCE(b.client_type_snapshot, ''))) = {}
           AND s.download_client_item_id IS NULL
           AND LOWER(TRIM(COALESCE(s.source_title, ''))) = {}
         ORDER BY b.created_at, b.download_id
         LIMIT 2",
        &[
            SqlArg::Text(observation.locator.client_id.clone().unwrap_or_default()),
            SqlArg::Text(observation.locator.client_type.clone()),
            SqlArg::Text(observed_name),
        ],
    )
    .await?;
    rows.into_iter()
        .map(|row| download_id_from_column(&row, "download_id"))
        .collect()
}

async fn attach_unbound_binding_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    observation: &ObservedClientJob,
) -> AppResult<()> {
    // Callers gate this on the binding's configured client either matching the
    // observation or being blank, so the fills below can only ever complete a
    // legacy binding that never captured its client identity.
    let client_name_snapshot = observed_client_name_snapshot_tx(tx, &observation.locator).await?;
    let rows_affected = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_client_bindings
         SET client_config_id = CASE
                 WHEN TRIM(COALESCE(client_config_id, '')) = '' THEN {}
                 ELSE client_config_id
             END,
             client_type_snapshot = CASE
                 WHEN TRIM(COALESCE(client_type_snapshot, '')) = '' THEN {}
                 ELSE client_type_snapshot
             END,
             client_name_snapshot = CASE
                 WHEN TRIM(COALESCE(client_name_snapshot, '')) = '' THEN {}
                 ELSE client_name_snapshot
             END,
             native_item_id = {}
         WHERE download_id = {}
           AND native_item_id IS NULL
           AND ended_at IS NULL",
        &[
            SqlArg::OptText(observation.locator.client_id.clone()),
            SqlArg::Text(observation.locator.client_type.clone()),
            SqlArg::OptText(client_name_snapshot),
            SqlArg::Text(observation.locator.item_id.clone()),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    if rows_affected != 1 {
        return Err(AppError::Repository(format!(
            "canonical download binding {download_id} was no longer an active unbound binding"
        )));
    }

    // The canonical binding is authoritative, but compatibility readers still
    // select the locator columns from download_submissions. Fill them in the
    // same transaction so an ambiguity that later reconciles immediately
    // participates in normal title/signature conflict checks.
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_submissions
            SET download_client_id = {},
                download_client_type = {},
                download_client_item_id = {}
          WHERE id = {}
            AND download_client_item_id IS NULL",
        &[
            SqlArg::Text(normalize_download_client_id(
                observation.locator.client_id.as_deref(),
            )),
            SqlArg::Text(observation.locator.client_type.clone()),
            SqlArg::Text(observation.locator.item_id.clone()),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

async fn create_foreign_observation_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    observation: &ObservedClientJob,
) -> AppResult<()> {
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO downloads (id, origin, created_at, first_observed_at, last_observed_at)
         VALUES ({}, 'foreign_observation', {}, {}, {})",
        &[
            SqlArg::Text(download_id.to_string()),
            SqlArg::Timestamp(observation.observed_at),
            SqlArg::Timestamp(observation.observed_at),
            SqlArg::Timestamp(observation.observed_at),
        ],
    )
    .await?;
    create_bound_binding_tx(tx, download_id, observation).await
}

/// Re-activate an ended binding onto the client that is reporting the job now.
///
/// `download_client_bindings.download_id` is the primary key, so a canonical
/// download has exactly one binding row and a rebind is an update in place
/// rather than a second row. The whole locator is re-pointed — a re-created
/// client config has a new id, and may even have a different name — and
/// `ended_at` is cleared, which is what makes the row active again.
///
/// Callers must have established that no active binding holds the locator. The
/// active-locator unique index (0180) is the backstop for a concurrent writer
/// that claims it in between; `resolve_observation` converges that loser onto
/// the winner.
async fn rebind_ended_binding_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    observation: &ObservedClientJob,
) -> AppResult<()> {
    let client_name_snapshot = observed_client_name_snapshot_tx(tx, &observation.locator).await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_client_bindings
            SET client_config_id = {},
                client_type_snapshot = {},
                client_name_snapshot = {},
                native_item_id = {},
                last_seen_at = {},
                ended_at = NULL
          WHERE download_id = {}
            AND ended_at IS NOT NULL",
        &[
            SqlArg::OptText(observation.locator.client_id.clone()),
            SqlArg::Text(observation.locator.client_type.clone()),
            SqlArg::OptText(client_name_snapshot),
            SqlArg::Text(observation.locator.item_id.clone()),
            SqlArg::Timestamp(observation.observed_at),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

async fn create_bound_binding_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    observation: &ObservedClientJob,
) -> AppResult<()> {
    let client_name_snapshot = observed_client_name_snapshot_tx(tx, &observation.locator).await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at, last_seen_at, ended_at
         ) VALUES ({}, {}, {}, {}, {}, {}, {}, NULL)",
        &[
            SqlArg::Text(download_id.to_string()),
            SqlArg::OptText(observation.locator.client_id.clone()),
            SqlArg::Text(observation.locator.client_type.clone()),
            SqlArg::OptText(client_name_snapshot),
            SqlArg::Text(observation.locator.item_id.clone()),
            SqlArg::Timestamp(observation.observed_at),
            SqlArg::Timestamp(observation.observed_at),
        ],
    )
    .await?;
    Ok(())
}

/// Mirrors `client_name_snapshot_tx` in the submission store: prefer the
/// configured client's display name and fall back to the client type, so an
/// observation-created binding carries the same snapshot a submission would.
async fn observed_client_name_snapshot_tx(
    tx: &mut SqlTx<'_>,
    locator: &ClientJobLocator,
) -> AppResult<Option<String>> {
    let configured_name = match locator.client_id.as_deref() {
        Some(client_id) if !client_id.trim().is_empty() => SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            "SELECT name FROM download_clients WHERE id = {} LIMIT 1",
            &[SqlArg::Text(client_id.to_string())],
        )
        .await?
        .map(|row| row.text("name"))
        .transpose()?,
        _ => None,
    };
    Ok(configured_name
        .or_else(|| (!locator.client_type.trim().is_empty()).then(|| locator.client_type.clone())))
}

async fn touch_observation_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    observation: &ObservedClientJob,
) -> AppResult<()> {
    touch_observation_timestamps_tx(tx, download_id, observation.observed_at).await
}

async fn touch_observation_timestamps_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    observed_at: DateTime<Utc>,
) -> AppResult<()> {
    // Binding row first, then `downloads`: the one order every writer of a
    // canonical download takes its rows in. A grab claim locks the binding
    // before it writes `downloads`, so touching `downloads` first here could
    // deadlock against it on postgres.
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_client_bindings
         SET last_seen_at = CASE
                 WHEN last_seen_at IS NULL OR last_seen_at < {} THEN {}
                 ELSE last_seen_at
             END
         WHERE download_id = {}",
        &[
            SqlArg::Timestamp(observed_at),
            SqlArg::Timestamp(observed_at),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE downloads
         SET first_observed_at = COALESCE(first_observed_at, {}),
             last_observed_at = CASE
                 WHEN last_observed_at IS NULL OR last_observed_at < {} THEN {}
                 ELSE last_observed_at
             END
         WHERE id = {}",
        &[
            SqlArg::Timestamp(observed_at),
            SqlArg::Timestamp(observed_at),
            SqlArg::Timestamp(observed_at),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

async fn touch_observation_if_stale_tx(
    tx: &mut SqlTx<'_>,
    download_id: DownloadId,
    state: &ObservationState,
    binding: &DownloadClientBindingRecord,
    observation: &ObservedClientJob,
) -> AppResult<()> {
    if observation_timestamp_write_required(state, binding, observation.observed_at) {
        touch_observation_tx(tx, download_id, observation).await?;
    }
    Ok(())
}

fn observation_timestamp_write_required(
    state: &ObservationState,
    binding: &DownloadClientBindingRecord,
    observed_at: DateTime<Utc>,
) -> bool {
    state.first_observed_at.is_none()
        || state.last_observed_at.is_none()
        || binding.last_seen_at.is_none_or(|last_seen_at| {
            observed_at.signed_duration_since(last_seen_at) > Duration::seconds(60)
        })
}

fn normalized_observed_name(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
}

fn binding_matches_locator(
    binding: &DownloadClientBindingRecord,
    locator: &ClientJobLocator,
) -> bool {
    binding.ended_at.is_none() && binding_locator_fields_match(binding, locator)
}

fn binding_locator_fields_match(
    binding: &DownloadClientBindingRecord,
    locator: &ClientJobLocator,
) -> bool {
    binding.client_config_id.as_deref().map(str::trim) == locator.client_id.as_deref()
        && binding
            .client_type_snapshot
            .as_deref()
            .map(|value| value.trim().to_ascii_lowercase())
            .as_deref()
            == Some(locator.client_type.as_str())
        && binding.native_item_id.as_deref().map(str::trim) == Some(locator.item_id.as_str())
}

/// Whether an active, still-unbound binding may adopt this observation.
///
/// Configured-client identity is compared the same way `binding_matches_locator`
/// compares it: trimmed and case-sensitive for the config id, trimmed and
/// case-insensitive for the client type. A blank (NULL or empty) column is
/// treated as "never captured" — legacy bindings predate client capture, so they
/// accept the observation and adopt the observed client instead of blocking.
fn unbound_binding_accepts_locator(
    binding: &DownloadClientBindingRecord,
    locator: &ClientJobLocator,
) -> bool {
    let config_matches = match blank_as_absent(binding.client_config_id.as_deref()) {
        None => true,
        Some(config_id) => Some(config_id) == blank_as_absent(locator.client_id.as_deref()),
    };
    let type_matches = match blank_as_absent(binding.client_type_snapshot.as_deref()) {
        None => true,
        Some(client_type) => client_type.eq_ignore_ascii_case(locator.client_type.trim()),
    };
    config_matches && type_matches
}

fn blank_as_absent(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn locator_conflict(
    token_id: DownloadId,
    binding_download_id: DownloadId,
) -> ObservationResolution {
    ObservationResolution::Conflict {
        token_id,
        binding_download_id,
    }
}

fn download_from_row(row: SqlRow) -> AppResult<DownloadRecord> {
    let id = download_id_from_column(&row, "id")?;
    let origin = match row.text("origin")?.as_str() {
        "scryer_submission" => DownloadOrigin::ScryerSubmission,
        "foreign_observation" => DownloadOrigin::ForeignObservation,
        value => {
            return Err(AppError::Repository(format!(
                "invalid canonical download origin {value:?} for download {id}"
            )));
        }
    };
    Ok(DownloadRecord {
        id,
        origin,
        created_at: timestamp_from_row(&row, "created_at")?,
        first_observed_at: optional_timestamp_from_row(&row, "first_observed_at")?,
        last_observed_at: optional_timestamp_from_row(&row, "last_observed_at")?,
        terminal_at: optional_timestamp_from_row(&row, "terminal_at")?,
    })
}

fn binding_from_row(row: SqlRow) -> AppResult<DownloadClientBindingRecord> {
    Ok(DownloadClientBindingRecord {
        download_id: download_id_from_column(&row, "download_id")?,
        client_config_id: row.opt_text("client_config_id")?,
        client_type_snapshot: row.opt_text("client_type_snapshot")?,
        client_name_snapshot: row.opt_text("client_name_snapshot")?,
        native_item_id: row.opt_text("native_item_id")?,
        created_at: timestamp_from_row(&row, "created_at")?,
        last_seen_at: optional_timestamp_from_row(&row, "last_seen_at")?,
        ended_at: optional_timestamp_from_row(&row, "ended_at")?,
    })
}

fn download_id_from_column(row: &SqlRow, column: &str) -> AppResult<DownloadId> {
    let value = row.text(column)?;
    DownloadId::parse(&value).ok_or_else(|| {
        AppError::Repository(format!(
            "invalid canonical download id {value:?} in {column}"
        ))
    })
}

fn timestamp_from_row(row: &SqlRow, column: &str) -> AppResult<DateTime<Utc>> {
    parse_stored_timestamp(&row.timestamp_text(column)?, column)
}

fn optional_timestamp_from_row(row: &SqlRow, column: &str) -> AppResult<Option<DateTime<Utc>>> {
    row.opt_timestamp_text(column)?
        .map(|value| parse_stored_timestamp(&value, column))
        .transpose()
}

fn parse_stored_timestamp(value: &str, column: &str) -> AppResult<DateTime<Utc>> {
    // 0179's hook writes RFC3339 offsets, while legacy-copied SQLite timestamps
    // use strftime's `...Z` form; RFC3339 parsing deliberately accepts both.
    DateTime::parse_from_rfc3339(value)
        .map(|value| value.with_timezone(&Utc))
        .map_err(|error| {
            AppError::Repository(format!(
                "invalid canonical download timestamp {value:?} in {column}: {error}"
            ))
        })
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;

    const FIRST_ID: &str = "00000000-0000-4000-8000-000000000001";
    const SECOND_ID: &str = "00000000-0000-4000-8000-000000000002";
    const CREATED_AT: &str = "2026-08-24T12:34:56Z";

    async fn store() -> DownloadRegistryStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        sqlx::query(
            "CREATE TABLE downloads (
                 id TEXT PRIMARY KEY,
                 origin TEXT NOT NULL,
                 created_at TEXT NOT NULL,
                 first_observed_at TEXT,
                 last_observed_at TEXT,
                 terminal_at TEXT
             );
             CREATE TABLE download_client_bindings (
                 download_id TEXT PRIMARY KEY,
                 client_config_id TEXT,
                 client_type_snapshot TEXT,
                 client_name_snapshot TEXT,
                 native_item_id TEXT,
                 created_at TEXT NOT NULL,
                 last_seen_at TEXT,
                 ended_at TEXT
             );
             CREATE TABLE download_submissions (
                 id TEXT PRIMARY KEY,
                 download_client_id TEXT NOT NULL DEFAULT '',
                 download_client_type TEXT NOT NULL,
                 download_client_item_id TEXT,
                 source_title TEXT,
                 download_id TEXT,
                 password_retry_state TEXT
             );
             CREATE TABLE download_identity_states (
                 id TEXT,
                 canonical_download_id TEXT,
                 tracked_state TEXT,
                 reason TEXT
             );
             CREATE TABLE download_clients (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 client_type TEXT NOT NULL DEFAULT ''
             )",
        )
        .execute(&pool)
        .await
        .expect("canonical tables should be created");
        DownloadRegistryStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    async fn insert_download(
        store: &DownloadRegistryStore,
        id: &str,
        origin: &str,
        first_observed_at: Option<&str>,
    ) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO downloads (id, origin, created_at, first_observed_at)
             VALUES ({}, {}, {}, {})",
            &[
                SqlArg::Text(id.to_string()),
                SqlArg::Text(origin.to_string()),
                SqlArg::Text(CREATED_AT.to_string()),
                SqlArg::OptText(first_observed_at.map(str::to_string)),
            ],
        )
        .await
        .expect("download should insert");
    }

    async fn insert_binding(
        store: &DownloadRegistryStore,
        id: &str,
        config_id: Option<&str>,
        native_item_id: Option<&str>,
        ended_at: Option<&str>,
    ) {
        insert_binding_with_client(
            store,
            id,
            config_id,
            Some("qbittorrent"),
            Some("Primary"),
            native_item_id,
            ended_at,
        )
        .await;
    }

    async fn insert_binding_with_client(
        store: &DownloadRegistryStore,
        id: &str,
        config_id: Option<&str>,
        client_type: Option<&str>,
        client_name: Option<&str>,
        native_item_id: Option<&str>,
        ended_at: Option<&str>,
    ) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_client_bindings (
                download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at, ended_at
             ) VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(id.to_string()),
                SqlArg::OptText(config_id.map(str::to_string)),
                SqlArg::OptText(client_type.map(str::to_string)),
                SqlArg::OptText(client_name.map(str::to_string)),
                SqlArg::OptText(native_item_id.map(str::to_string)),
                SqlArg::Text(CREATED_AT.to_string()),
                SqlArg::OptText(ended_at.map(str::to_string)),
            ],
        )
        .await
        .expect("binding should insert");
    }

    /// Stand in for whatever finished the download — an import, a failure, a
    /// completed delete, or the deletion of its client config.
    async fn mark_download_terminal(store: &DownloadRegistryStore, id: &str) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE downloads SET terminal_at = {} WHERE id = {}",
            &[
                SqlArg::Text(CREATED_AT.to_string()),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await
        .expect("download should terminalise");
    }

    async fn insert_download_client(store: &DownloadRegistryStore, id: &str, name: &str) {
        insert_download_client_of_type(store, id, name, "qbittorrent").await;
    }

    async fn insert_download_client_of_type(
        store: &DownloadRegistryStore,
        id: &str,
        name: &str,
        client_type: &str,
    ) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_clients (id, name, client_type) VALUES ({}, {}, {})",
            &[
                SqlArg::Text(id.to_string()),
                SqlArg::Text(name.to_string()),
                SqlArg::Text(client_type.to_string()),
            ],
        )
        .await
        .expect("download client should insert");
    }
    async fn insert_ambiguous_submission(
        store: &DownloadRegistryStore,
        id: &str,
        source_title: &str,
    ) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_submissions (
                id, download_client_id, download_client_type, download_client_item_id,
                source_title, download_id
             ) VALUES ({}, 'client-1', 'qbittorrent', NULL, {}, {})",
            &[
                SqlArg::Text(id.to_string()),
                SqlArg::Text(source_title.to_string()),
                SqlArg::Text(DownloadId::parse(id).unwrap().to_wire()),
            ],
        )
        .await
        .expect("ambiguous submission should insert");
    }

    fn observation(
        native_item_id: &str,
        wire_token: Option<&str>,
        observed_name: Option<&str>,
        observed_at: &str,
    ) -> ObservedClientJob {
        ObservedClientJob {
            locator: ClientJobLocator::new(Some("client-1"), "qBittorrent", native_item_id),
            wire_token: wire_token.map(str::to_string),
            observed_name: observed_name.map(str::to_string),
            observed_at: DateTime::parse_from_rfc3339(observed_at)
                .unwrap()
                .with_timezone(&Utc),
        }
    }

    fn wire(id: &str) -> String {
        DownloadId::parse(id).unwrap().to_wire()
    }

    const DOWNLOAD_COLUMNS: &[&str] = &[
        "id",
        "origin",
        "created_at",
        "first_observed_at",
        "last_observed_at",
        "terminal_at",
    ];
    const BINDING_COLUMNS: &[&str] = &[
        "download_id",
        "client_config_id",
        "client_type_snapshot",
        "client_name_snapshot",
        "native_item_id",
        "created_at",
        "last_seen_at",
        "ended_at",
    ];

    /// Per-column `typeof()` plus the hex of the raw stored bytes.
    ///
    /// The decoded-struct comparisons the conflict tests already make cannot
    /// see a write that round-trips back to the same value: a timestamp
    /// rewritten in another textual form parses identically, and a column
    /// retyped (TEXT to BLOB, or to a NULL the decoder maps to `None`) can too.
    /// `hex(CAST(col AS BLOB))` is byte-exact, and the explicit `<null>` marker
    /// keeps SQL NULL distinct from an empty string.
    fn raw_column_projection(columns: &[&str]) -> String {
        columns
            .iter()
            .map(|column| {
                // `hex(NULL)` is the empty string in sqlite, which is exactly
                // what an empty TEXT column hexes to, so NULL gets its own
                // marker rather than relying on `typeof` alone.
                format!(
                    "typeof({column}) AS {column}_type, \
                     CASE WHEN {column} IS NULL THEN '<null>' \
                          ELSE hex(CAST({column} AS BLOB)) END AS {column}_bytes"
                )
            })
            .collect::<Vec<_>>()
            .join(", ")
    }

    async fn raw_table_snapshot(
        store: &DownloadRegistryStore,
        table: &str,
        key_column: &str,
        key: &str,
        columns: &[&str],
    ) -> Vec<(String, String)> {
        let sql = format!(
            "SELECT {} FROM {table} WHERE {key_column} = {{}}",
            raw_column_projection(columns)
        );
        let Some(row) = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(key.to_string())],
        )
        .await
        .expect("raw snapshot should read") else {
            return vec![(format!("{table}[{key}]"), "<absent>".to_string())];
        };
        columns
            .iter()
            .flat_map(|column| {
                [
                    (
                        format!("{table}.{column}.type"),
                        row.text(&format!("{column}_type"))
                            .expect("column type should decode"),
                    ),
                    (
                        format!("{table}.{column}.bytes"),
                        row.text(&format!("{column}_bytes"))
                            .expect("column bytes should decode"),
                    ),
                ]
            })
            .collect()
    }

    /// Byte-level snapshot of one canonical identity: its `downloads` row and
    /// its `download_client_bindings` row.
    async fn raw_identity_snapshot(
        store: &DownloadRegistryStore,
        id: &str,
    ) -> Vec<(String, String)> {
        let mut snapshot = raw_table_snapshot(store, "downloads", "id", id, DOWNLOAD_COLUMNS).await;
        snapshot.extend(
            raw_table_snapshot(
                store,
                "download_client_bindings",
                "download_id",
                id,
                BINDING_COLUMNS,
            )
            .await,
        );
        snapshot
    }

    /// Guards the guard: a snapshot that could not see a write would make the
    /// conflict tests above pass vacuously.
    #[tokio::test]
    async fn the_raw_snapshot_sees_writes_that_survive_a_struct_comparison() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        let before = raw_identity_snapshot(&store, FIRST_ID).await;
        assert_eq!(
            before.len(),
            (DOWNLOAD_COLUMNS.len() + BINDING_COLUMNS.len()) * 2,
            "every column contributes a type and a bytes entry"
        );

        // A trailing space the decoder would keep, but a `.trim()`-based
        // comparison would not.
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_client_bindings
             SET client_name_snapshot = 'Primary '
             WHERE download_id = {}",
            &[SqlArg::Text(FIRST_ID.to_string())],
        )
        .await
        .expect("binding should update");
        let after_edit = raw_identity_snapshot(&store, FIRST_ID).await;
        assert_ne!(after_edit, before);

        // NULL and the empty string hex to the same bytes; the marker keeps
        // them apart.
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_client_bindings
             SET client_name_snapshot = NULL
             WHERE download_id = {}",
            &[SqlArg::Text(FIRST_ID.to_string())],
        )
        .await
        .expect("binding should null out");
        let after_null = raw_identity_snapshot(&store, FIRST_ID).await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_client_bindings
             SET client_name_snapshot = ''
             WHERE download_id = {}",
            &[SqlArg::Text(FIRST_ID.to_string())],
        )
        .await
        .expect("binding should blank out");
        assert_ne!(raw_identity_snapshot(&store, FIRST_ID).await, after_null);
    }

    #[tokio::test]
    async fn loads_canonical_rows_and_reports_absence() {
        let store = store().await;
        let first_id = DownloadId::parse(FIRST_ID).unwrap();
        assert_eq!(store.load_download(&first_id).await.unwrap(), None);
        assert_eq!(store.load_binding(&first_id).await.unwrap(), None);

        insert_download(
            &store,
            FIRST_ID,
            "scryer_submission",
            Some("2026-08-24T06:34:56-06:00"),
        )
        .await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;

        let download = store
            .load_download(&first_id)
            .await
            .unwrap()
            .expect("download should load");
        assert_eq!(download.origin, DownloadOrigin::ScryerSubmission);
        assert_eq!(download.first_observed_at.unwrap(), download.created_at);
        let binding = store
            .load_binding(&first_id)
            .await
            .unwrap()
            .expect("binding should load");
        assert_eq!(binding.client_name_snapshot.as_deref(), Some("Primary"));
        assert_eq!(binding.native_item_id.as_deref(), Some("job-1"));
    }

    #[tokio::test]
    async fn active_locator_lookup_excludes_ended_and_null_native_items() {
        let store = store().await;
        for id in [FIRST_ID, SECOND_ID, "00000000-0000-4000-8000-000000000003"] {
            insert_download(&store, id, "scryer_submission", None).await;
        }
        insert_binding(
            &store,
            "00000000-0000-4000-8000-000000000003",
            Some("client-1"),
            None,
            None,
        )
        .await;
        insert_binding(
            &store,
            SECOND_ID,
            Some("client-1"),
            Some("job-1"),
            Some(CREATED_AT),
        )
        .await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;

        let found = store
            .find_active_binding_by_locator(&ClientJobLocator::new(
                Some("client-1"),
                "qbittorrent",
                "job-1",
            ))
            .await
            .unwrap()
            .expect("active binding should load");
        assert_eq!(found.download_id, DownloadId::parse(FIRST_ID).unwrap());
    }

    #[tokio::test]
    async fn never_observed_listing_holds_only_unlisted_live_submissions_past_the_cutoff() {
        const THIRD_ID: &str = "00000000-0000-4000-8000-000000000003";
        const FOURTH_ID: &str = "00000000-0000-4000-8000-000000000004";
        let store = store().await;
        // The one the listing is for: submitted, still bound, never listed.
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        // A submission a listing has carried belongs to the tracker's prune.
        insert_download(&store, SECOND_ID, "scryer_submission", Some(CREATED_AT)).await;
        insert_binding(&store, SECOND_ID, Some("client-1"), Some("job-2"), None).await;
        // A foreign row is not Scryer's to settle here.
        insert_download(&store, THIRD_ID, "foreign_observation", None).await;
        insert_binding(&store, THIRD_ID, Some("client-1"), Some("job-3"), None).await;
        // An ended binding has nothing left to end.
        insert_download(&store, FOURTH_ID, "scryer_submission", None).await;
        insert_binding(
            &store,
            FOURTH_ID,
            Some("client-1"),
            Some("job-4"),
            Some(CREATED_AT),
        )
        .await;

        let after_creation = "2026-08-24T12:40:00Z".parse::<DateTime<Utc>>().unwrap();
        let listed = store
            .list_never_observed_submission_bindings(after_creation)
            .await
            .unwrap();
        assert_eq!(
            listed
                .iter()
                .map(|binding| binding.download_id.to_string())
                .collect::<Vec<_>>(),
            vec![FIRST_ID.to_string()]
        );

        // A previously observed missing attempt remains recoverable after a
        // restart, including retries of partially persisted scope transitions.
        SqlRuntime::execute(store.datastore.read_exec(),
            "INSERT INTO download_identity_states (canonical_download_id, tracked_state) VALUES ({}, {})",
            &[SqlArg::Text(SECOND_ID.into()), SqlArg::Text("missing".into())])
            .await.unwrap();
        let mut recovering = store
            .list_never_observed_submission_bindings(after_creation)
            .await
            .unwrap()
            .into_iter()
            .map(|binding| binding.download_id.to_string())
            .collect::<Vec<_>>();
        recovering.sort();
        assert_eq!(
            recovering,
            vec![FIRST_ID.to_string(), SECOND_ID.to_string()]
        );

        // Still inside the grace window: the cutoff precedes the submission.
        let before_creation = "2026-08-24T12:30:00Z".parse::<DateTime<Utc>>().unwrap();
        assert!(
            store
                .list_never_observed_submission_bindings(before_creation)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn known_token_with_matching_ended_binding_skips_without_writes() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        store.end_binding(&id).await.unwrap();
        let before = raw_identity_snapshot(&store, FIRST_ID).await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::BindingAlreadyEnded
        );
        assert_eq!(raw_identity_snapshot(&store, FIRST_ID).await, before);
    }

    #[tokio::test]
    async fn ending_a_binding_marks_the_download_terminal() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        assert!(
            store
                .load_download(&id)
                .await
                .unwrap()
                .unwrap()
                .terminal_at
                .is_none(),
            "a live download must not start terminal"
        );

        store.end_binding(&id).await.unwrap();

        assert!(
            store
                .load_download(&id)
                .await
                .unwrap()
                .unwrap()
                .terminal_at
                .is_some(),
            "every end_binding caller is a terminal event, so the download is finished with it"
        );
    }

    #[tokio::test]
    async fn password_retry_fence_does_not_block_already_retired_binding() {
        let store = store().await;
        let ended = DownloadId::parse(FIRST_ID).unwrap();
        let absent = DownloadId::parse(SECOND_ID).unwrap();
        for id in [FIRST_ID, SECOND_ID] {
            insert_download(&store, id, "scryer_submission", None).await;
            SqlRuntime::execute(store.datastore.read_exec(),
                "INSERT INTO download_identity_states (canonical_download_id, reason) VALUES ({}, {})",
                &[SqlArg::Text(id.into()), SqlArg::Text(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into())]).await.unwrap();
        }
        insert_binding(
            &store,
            FIRST_ID,
            Some("deleted-client"),
            Some("old-job"),
            None,
        )
        .await;
        let retired_at = Utc::now();
        // The config-deletion transaction already retired this client's binding
        // and terminalized its download; a leftover retry row cannot revive it.
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_client_bindings SET ended_at = {} WHERE download_id = {}",
            &[SqlArg::Timestamp(retired_at), SqlArg::Text(FIRST_ID.into())],
        )
        .await
        .unwrap();
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE downloads SET terminal_at = {} WHERE id = {}",
            &[SqlArg::Timestamp(retired_at), SqlArg::Text(FIRST_ID.into())],
        )
        .await
        .unwrap();
        let terminal_before = store
            .load_download(&ended)
            .await
            .unwrap()
            .unwrap()
            .terminal_at;
        assert!(
            !store
                .bindings_have_password_retry(&[ended, absent])
                .await
                .unwrap()
        );
        store.end_binding(&ended).await.unwrap();
        store.end_binding(&absent).await.unwrap();
        assert_eq!(
            store
                .load_download(&ended)
                .await
                .unwrap()
                .unwrap()
                .terminal_at,
            terminal_before
        );
        assert!(
            store
                .load_binding(&ended)
                .await
                .unwrap()
                .unwrap()
                .ended_at
                .is_some()
        );
        assert!(store.load_binding(&absent).await.unwrap().is_none());
    }

    #[tokio::test]
    async fn title_delete_binding_batch_is_atomic_and_reconciles_only_ended_ids() {
        let store = store().await;
        let first = DownloadId::parse(FIRST_ID).unwrap();
        let second = DownloadId::parse(SECOND_ID).unwrap();
        for (id, job) in [(FIRST_ID, "job-1"), (SECOND_ID, "job-2")] {
            insert_download(&store, id, "scryer_submission", None).await;
            insert_binding(&store, id, Some("client-1"), Some(job), None).await;
        }
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_identity_states (canonical_download_id, reason) VALUES ({}, {})",
            &[
                SqlArg::Text(SECOND_ID.into()),
                SqlArg::Text(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into()),
            ],
        )
        .await
        .unwrap();
        assert!(!store.bindings_have_password_retry(&[]).await.unwrap());
        assert!(!store.bindings_have_password_retry(&[first]).await.unwrap());
        assert!(
            store
                .bindings_have_password_retry(&[first, second])
                .await
                .unwrap()
        );
        // Reporting the fence retires neither binding.
        assert!(
            store
                .ended_bindings(&[first, second])
                .await
                .unwrap()
                .is_empty()
        );
        assert!(store.end_bindings(&[first, second]).await.is_err());
        assert!(
            store
                .ended_bindings(&[first, second])
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .load_download(&first)
                .await
                .unwrap()
                .unwrap()
                .terminal_at
                .is_none()
        );
        store.end_bindings(&[first]).await.unwrap();
        assert_eq!(
            store.ended_bindings(&[first, second]).await.unwrap(),
            vec![first]
        );
        assert!(
            store
                .load_binding(&second)
                .await
                .unwrap()
                .unwrap()
                .ended_at
                .is_none()
        );
    }

    #[tokio::test]
    async fn deleted_title_retirement_removes_password_retry_fence_and_ends_binding() {
        let store = store().await;
        let deleted = DownloadId::parse(FIRST_ID).unwrap();
        let other = DownloadId::parse(SECOND_ID).unwrap();
        for (id, job) in [(FIRST_ID, "job-1"), (SECOND_ID, "job-2")] {
            insert_download(&store, id, "scryer_submission", None).await;
            insert_binding(&store, id, Some("client-1"), Some(job), None).await;
            for reason in [
                scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON,
                "synthetic_other_reason",
            ] {
                SqlRuntime::execute(
                    store.datastore.read_exec(),
                    "INSERT INTO download_identity_states (canonical_download_id, reason) VALUES ({}, {})",
                    &[SqlArg::Text(id.into()), SqlArg::Text(reason.into())],
                )
                .await
                .unwrap();
            }
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO download_submissions (id, download_client_type, password_retry_state)
                 VALUES ({}, 'sabnzbd', {})",
                &[
                    SqlArg::Text(id.into()),
                    SqlArg::Text(r#"{"claimed_at":"2026-01-01T00:00:00Z"}"#.into()),
                ],
            )
            .await
            .unwrap();
        }

        store
            .end_bindings_for_deleted_title(&[deleted])
            .await
            .unwrap();

        assert_eq!(
            store.ended_bindings(&[deleted, other]).await.unwrap(),
            vec![deleted]
        );
        assert!(
            store
                .load_download(&deleted)
                .await
                .unwrap()
                .unwrap()
                .terminal_at
                .is_some()
        );
        assert!(
            !store
                .bindings_have_password_retry(&[deleted])
                .await
                .unwrap()
        );
        let reasons_of = |id: &'static str| {
            let store = &store;
            async move {
                let rows = SqlRuntime::fetch_all(
                    store.datastore.read_exec(),
                    "SELECT reason FROM download_identity_states WHERE canonical_download_id = {} ORDER BY reason",
                    &[SqlArg::Text(id.into())],
                )
                .await
                .unwrap();
                rows.iter()
                    .map(|row| row.text("reason").unwrap())
                    .collect::<Vec<_>>()
            }
        };
        // Only the retry fence goes; other markers are the caller's to remove.
        assert_eq!(reasons_of(FIRST_ID).await, vec!["synthetic_other_reason"]);
        let retry_state_of = |id: &'static str| {
            let store = &store;
            async move {
                SqlRuntime::fetch_optional(
                    store.datastore.read_exec(),
                    "SELECT password_retry_state FROM download_submissions WHERE id = {}",
                    &[SqlArg::Text(id.into())],
                )
                .await
                .unwrap()
                .unwrap()
                .opt_text("password_retry_state")
                .unwrap()
            }
        };
        assert_eq!(retry_state_of(FIRST_ID).await, None);

        // Another title's fenced download keeps its fence, state and binding.
        assert!(store.bindings_have_password_retry(&[other]).await.unwrap());
        assert_eq!(
            reasons_of(SECOND_ID).await,
            vec![
                scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON,
                "synthetic_other_reason"
            ]
        );
        assert!(retry_state_of(SECOND_ID).await.is_some());
        assert!(
            store
                .load_binding(&other)
                .await
                .unwrap()
                .unwrap()
                .ended_at
                .is_none()
        );
        // Ordinary retirement still preserves a fenced binding.
        assert!(store.end_bindings(&[other]).await.is_err());
    }

    #[tokio::test]
    async fn password_retry_claim_prevents_binding_retirement_until_settled() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_identity_states (canonical_download_id, reason) VALUES ({}, {})",
            &[
                SqlArg::Text(FIRST_ID.into()),
                SqlArg::Text(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into()),
            ],
        )
        .await
        .unwrap();
        assert!(store.end_binding(&id).await.is_err());
        assert!(
            store
                .load_binding(&id)
                .await
                .unwrap()
                .unwrap()
                .ended_at
                .is_none()
        );
        assert!(
            store
                .load_download(&id)
                .await
                .unwrap()
                .unwrap()
                .terminal_at
                .is_none()
        );
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_identity_states SET reason = NULL WHERE canonical_download_id = {}",
            &[SqlArg::Text(FIRST_ID.into())],
        )
        .await
        .unwrap();
        store.end_binding(&id).await.unwrap();
        assert!(
            store
                .load_binding(&id)
                .await
                .unwrap()
                .unwrap()
                .ended_at
                .is_some()
        );
    }

    #[tokio::test]
    async fn ended_binding_on_a_terminal_download_skips_without_writes() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(
            &store,
            FIRST_ID,
            Some("client-gone"),
            Some("job-1"),
            Some(CREATED_AT),
        )
        .await;
        mark_download_terminal(&store, FIRST_ID).await;
        let before = raw_identity_snapshot(&store, FIRST_ID).await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::BindingAlreadyEnded
        );
        assert_eq!(
            raw_identity_snapshot(&store, FIRST_ID).await,
            before,
            "a finished download must never be resurrected by a re-observation"
        );
    }

    /// The load-test shape: the client config was deleted and re-created under
    /// a new id, so the ended binding names a config that no longer exists
    /// while the job is still live in the same client. Before this rebind the
    /// pair resolved to `Conflict { token_id: T, binding_download_id: T }` — a
    /// download conflicting with itself — on every poll, forever.
    #[tokio::test]
    async fn ended_binding_on_a_live_download_rebinds_onto_the_observing_client() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(
            &store,
            FIRST_ID,
            Some("client-gone"),
            Some("job-1"),
            Some(CREATED_AT),
        )
        .await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Rebound {
                download_id: DownloadId::parse(FIRST_ID).unwrap(),
            }
        );

        let binding = store
            .find_active_binding_by_locator(&ClientJobLocator::new(
                Some("client-1"),
                "qBittorrent",
                "job-1",
            ))
            .await
            .unwrap()
            .expect("the rebound binding should be active under the observing client");
        assert_eq!(binding.download_id, DownloadId::parse(FIRST_ID).unwrap());
        assert_eq!(binding.client_config_id.as_deref(), Some("client-1"));
        assert!(binding.ended_at.is_none());
        assert_eq!(
            store
                .load_download(&DownloadId::parse(FIRST_ID).unwrap())
                .await
                .unwrap()
                .unwrap()
                .terminal_at,
            None,
            "a rebind must not finish the download"
        );
    }

    #[tokio::test]
    async fn ended_binding_under_a_different_client_type_rebinds() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding_with_client(
            &store,
            FIRST_ID,
            Some("client-1"),
            Some("nzbget"),
            Some("Old"),
            Some("job-1"),
            Some(CREATED_AT),
        )
        .await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Rebound {
                download_id: DownloadId::parse(FIRST_ID).unwrap(),
            }
        );
        let binding = store
            .load_binding(&DownloadId::parse(FIRST_ID).unwrap())
            .await
            .unwrap()
            .unwrap();
        // `ClientJobLocator::new` normalizes the client type, so the rebound
        // snapshot carries the normalized form rather than the stale "nzbget".
        assert_eq!(binding.client_type_snapshot.as_deref(), Some("qbittorrent"));
        assert!(binding.ended_at.is_none());
    }

    #[tokio::test]
    async fn ended_binding_on_the_same_locator_rebinds_when_the_download_is_live() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(
            &store,
            FIRST_ID,
            Some("client-1"),
            Some("job-1"),
            Some(CREATED_AT),
        )
        .await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Rebound {
                download_id: DownloadId::parse(FIRST_ID).unwrap(),
            }
        );
    }

    /// The locator is the scarce resource: a rebind may only take one that is
    /// free. Another download holding it actively is a real conflict, and stays
    /// one.
    #[tokio::test]
    async fn ended_binding_conflicts_when_another_active_binding_holds_the_locator() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(
            &store,
            FIRST_ID,
            Some("client-1"),
            Some("job-1"),
            Some(CREATED_AT),
        )
        .await;
        insert_download(&store, SECOND_ID, "foreign_observation", None).await;
        insert_binding(&store, SECOND_ID, Some("client-1"), Some("job-1"), None).await;
        let before = raw_identity_snapshot(&store, FIRST_ID).await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Conflict {
                token_id: DownloadId::parse(FIRST_ID).unwrap(),
                binding_download_id: DownloadId::parse(SECOND_ID).unwrap(),
            }
        );
        assert_eq!(raw_identity_snapshot(&store, FIRST_ID).await, before);
    }

    /// Runs the token's first-sighting insert against whatever the store holds
    /// now, standing in for a concurrent grab that committed after the by-token
    /// lookup missed.
    async fn create_token_observation(
        store: &DownloadRegistryStore,
        observation: &ObservedClientJob,
    ) -> ObservationResolution {
        let observation = observation.clone();
        SqlRuntime::run_in_transaction(&store.datastore, "test_create_token_observation", {
            move |tx| {
                let observation = observation.clone();
                Box::pin(async move {
                    let token_id =
                        wire_token_id(&observation).expect("observation carries a token");
                    create_token_observation_tx(tx, &observation, token_id).await
                })
            }
        })
        .await
        .expect("first-sighting insert should run")
    }

    #[tokio::test]
    async fn first_sighting_resolves_to_its_own_binding_committed_after_the_lookup() {
        let store = store().await;
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;

        let resolution = create_token_observation(
            &store,
            &observation(
                "job-1",
                Some(&wire(FIRST_ID)),
                Some("release"),
                "2026-08-24T13:00:00Z",
            ),
        )
        .await;

        assert_eq!(
            resolution,
            ObservationResolution::Resolved {
                download_id: DownloadId::parse(FIRST_ID).unwrap(),
                newly_foreign: false,
                attached: false,
            }
        );
        let download = store
            .load_download(&DownloadId::parse(FIRST_ID).unwrap())
            .await
            .unwrap()
            .expect("the grab's download row stays");
        assert_eq!(download.origin, DownloadOrigin::ScryerSubmission);
    }

    #[tokio::test]
    async fn first_sighting_conflicts_with_another_downloads_binding_committed_after_the_lookup() {
        let store = store().await;
        insert_download(&store, SECOND_ID, "foreign_observation", None).await;
        insert_binding(&store, SECOND_ID, Some("client-1"), Some("job-1"), None).await;

        let resolution = create_token_observation(
            &store,
            &observation(
                "job-1",
                Some(&wire(FIRST_ID)),
                Some("release"),
                "2026-08-24T13:00:00Z",
            ),
        )
        .await;

        assert_eq!(
            resolution,
            ObservationResolution::Conflict {
                token_id: DownloadId::parse(FIRST_ID).unwrap(),
                binding_download_id: DownloadId::parse(SECOND_ID).unwrap(),
            }
        );
        assert_eq!(
            raw_identity_snapshot(&store, FIRST_ID).await,
            vec![
                (
                    "downloads[".to_string() + FIRST_ID + "]",
                    "<absent>".to_string()
                ),
                (
                    "download_client_bindings[".to_string() + FIRST_ID + "]",
                    "<absent>".to_string()
                ),
            ]
        );
    }

    #[tokio::test]
    async fn ending_a_binding_is_idempotent() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "foreign_observation", None).await;
        insert_binding(&store, FIRST_ID, None, Some("job-1"), None).await;

        store.end_binding(&id).await.unwrap();
        let first_end = store.load_binding(&id).await.unwrap().unwrap().ended_at;
        assert!(first_end.is_some());
        store.end_binding(&id).await.unwrap();
        assert_eq!(
            store.load_binding(&id).await.unwrap().unwrap().ended_at,
            first_end
        );
    }

    #[tokio::test]
    async fn known_token_with_matching_locator_throttles_observation_timestamp_writes() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;

        let first = observation(
            "job-1",
            Some(&wire(FIRST_ID)),
            Some("release"),
            "2026-08-24T13:00:00Z",
        );
        assert_eq!(
            store.resolve_observation(&first).await.unwrap(),
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: false,
                attached: false,
            }
        );
        let first_download = store.load_download(&id).await.unwrap().unwrap();
        let first_binding = store.load_binding(&id).await.unwrap().unwrap();
        assert_eq!(
            first_download.first_observed_at,
            Some(
                DateTime::parse_from_rfc3339("2026-08-24T13:00:00Z")
                    .unwrap()
                    .into()
            )
        );
        assert_eq!(
            first_download.last_observed_at,
            first_download.first_observed_at
        );
        assert_eq!(first_binding.last_seen_at, first_download.first_observed_at);

        let immediate = observation(
            "job-1",
            Some(&wire(FIRST_ID)),
            Some("release"),
            "2026-08-24T13:00:01Z",
        );
        store.resolve_observation(&immediate).await.unwrap();
        let immediate_download = store.load_download(&id).await.unwrap().unwrap();
        let immediate_binding = store.load_binding(&id).await.unwrap().unwrap();
        assert_eq!(
            immediate_download.last_observed_at,
            first_download.last_observed_at
        );
        assert_eq!(immediate_binding.last_seen_at, first_binding.last_seen_at);

        let later = observation(
            "job-1",
            Some(&wire(FIRST_ID)),
            Some("release"),
            "2026-08-24T13:01:01Z",
        );
        store.resolve_observation(&later).await.unwrap();
        let later_download = store.load_download(&id).await.unwrap().unwrap();
        let later_binding = store.load_binding(&id).await.unwrap().unwrap();
        assert_eq!(
            later_download.first_observed_at,
            first_download.first_observed_at
        );
        assert_eq!(
            later_download.last_observed_at,
            Some(
                DateTime::parse_from_rfc3339("2026-08-24T13:01:01Z")
                    .unwrap()
                    .into()
            )
        );
        assert_eq!(later_binding.last_seen_at, later_download.last_observed_at);
    }

    /// The batched touch is what keeps memoized rows fresh.
    ///
    /// Callers that serve a row's identity from their observation memo never
    /// enter a resolution transaction, so this is the only writer of those
    /// rows' `last_observed_at`/`last_seen_at` — and it must write every due
    /// row, not just the first, in one transaction.
    #[tokio::test]
    async fn batched_touch_refreshes_every_due_observation_in_one_transaction() {
        let store = store().await;
        let first = DownloadId::parse(FIRST_ID).unwrap();
        let second = DownloadId::parse(SECOND_ID).unwrap();
        for id in [FIRST_ID, SECOND_ID] {
            insert_download(&store, id, "foreign_observation", None).await;
        }
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        insert_binding(&store, SECOND_ID, Some("client-1"), Some("job-2"), None).await;

        let observed_at: DateTime<Utc> = DateTime::parse_from_rfc3339("2026-08-24T13:00:00Z")
            .unwrap()
            .into();
        store
            .touch_observations(&[
                ObservationTouch {
                    download_id: first,
                    observed_at,
                },
                ObservationTouch {
                    download_id: second,
                    observed_at,
                },
            ])
            .await
            .unwrap();

        for id in [first, second] {
            let download = store.load_download(&id).await.unwrap().unwrap();
            let binding = store.load_binding(&id).await.unwrap().unwrap();
            assert_eq!(download.first_observed_at, Some(observed_at));
            assert_eq!(download.last_observed_at, Some(observed_at));
            assert_eq!(binding.last_seen_at, Some(observed_at));
        }

        // An older sighting never walks the timestamps backwards.
        let earlier: DateTime<Utc> = DateTime::parse_from_rfc3339("2026-08-24T12:00:00Z")
            .unwrap()
            .into();
        store
            .touch_observations(&[ObservationTouch {
                download_id: first,
                observed_at: earlier,
            }])
            .await
            .unwrap();
        let download = store.load_download(&first).await.unwrap().unwrap();
        assert_eq!(download.last_observed_at, Some(observed_at));
        assert_eq!(
            store
                .load_binding(&first)
                .await
                .unwrap()
                .unwrap()
                .last_seen_at,
            Some(observed_at)
        );

        // An empty batch is a no-op, not a transaction.
        store.touch_observations(&[]).await.unwrap();
    }

    #[tokio::test]
    async fn known_token_attaches_its_single_unbound_binding() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), None, None).await;

        let resolution = store
            .resolve_observation(&observation(
                "job-1",
                Some(&wire(FIRST_ID)),
                Some("different name"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap();

        assert_eq!(
            resolution,
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: false,
                attached: true,
            }
        );
        let binding = store.load_binding(&id).await.unwrap().unwrap();
        assert_eq!(binding.native_item_id.as_deref(), Some("job-1"));
        assert_eq!(binding.client_type_snapshot.as_deref(), Some("qbittorrent"));
        assert_eq!(binding.client_config_id.as_deref(), Some("client-1"));
        assert_eq!(binding.client_name_snapshot.as_deref(), Some("Primary"));
    }

    #[tokio::test]
    async fn known_token_refuses_to_attach_another_clients_unbound_binding() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-2"), None, None).await;
        let before_download = store.load_download(&id).await.unwrap();
        let before_binding = store.load_binding(&id).await.unwrap();
        let before_bytes = raw_identity_snapshot(&store, FIRST_ID).await;

        let resolution = store
            .resolve_observation(&observation(
                "job-1",
                Some(&wire(FIRST_ID)),
                Some("release"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap();

        assert_eq!(
            resolution,
            ObservationResolution::Conflict {
                token_id: id,
                binding_download_id: id,
            }
        );
        assert_eq!(store.load_download(&id).await.unwrap(), before_download);
        assert_eq!(store.load_binding(&id).await.unwrap(), before_binding);
        assert_eq!(raw_identity_snapshot(&store, FIRST_ID).await, before_bytes);
        assert_eq!(
            store
                .load_binding(&id)
                .await
                .unwrap()
                .unwrap()
                .native_item_id,
            None
        );
    }

    #[tokio::test]
    async fn known_token_refuses_to_attach_an_unbound_binding_of_another_client_type() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding_with_client(
            &store,
            FIRST_ID,
            Some("client-1"),
            Some("SABnzbd"),
            Some("Primary"),
            None,
            None,
        )
        .await;
        let before_binding = store.load_binding(&id).await.unwrap();
        let before_bytes = raw_identity_snapshot(&store, FIRST_ID).await;

        let resolution = store
            .resolve_observation(&observation(
                "job-1",
                Some(&wire(FIRST_ID)),
                Some("release"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap();

        assert_eq!(
            resolution,
            ObservationResolution::Conflict {
                token_id: id,
                binding_download_id: id,
            }
        );
        assert_eq!(store.load_binding(&id).await.unwrap(), before_binding);
        assert_eq!(raw_identity_snapshot(&store, FIRST_ID).await, before_bytes);
    }

    #[tokio::test]
    async fn known_token_attaches_a_case_insensitively_matching_client_type() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding_with_client(
            &store,
            FIRST_ID,
            Some("client-1"),
            Some(" qBittorrent "),
            Some("Primary"),
            None,
            None,
        )
        .await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: false,
                attached: true,
            }
        );
        let binding = store.load_binding(&id).await.unwrap().unwrap();
        assert_eq!(binding.native_item_id.as_deref(), Some("job-1"));
        assert_eq!(
            binding.client_type_snapshot.as_deref(),
            Some(" qBittorrent ")
        );
    }

    #[tokio::test]
    async fn known_token_lets_a_legacy_unbound_binding_adopt_the_observed_client() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding_with_client(&store, FIRST_ID, None, None, None, None, None).await;
        insert_download_client(&store, "client-1", "Primary Client").await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: false,
                attached: true,
            }
        );
        let binding = store.load_binding(&id).await.unwrap().unwrap();
        assert_eq!(binding.client_config_id.as_deref(), Some("client-1"));
        assert_eq!(binding.client_type_snapshot.as_deref(), Some("qbittorrent"));
        assert_eq!(
            binding.client_name_snapshot.as_deref(),
            Some("Primary Client")
        );
        assert_eq!(binding.native_item_id.as_deref(), Some("job-1"));
    }

    #[tokio::test]
    async fn foreign_observations_snapshot_the_configured_client_name() {
        let store = store().await;
        insert_download_client(&store, "client-1", "Primary Client").await;

        let ObservationResolution::Resolved { download_id, .. } = store
            .resolve_observation(&observation(
                "job-1",
                None,
                Some("release"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap()
        else {
            panic!("unbound observation should resolve");
        };

        let binding = store.load_binding(&download_id).await.unwrap().unwrap();
        assert_eq!(
            binding.client_name_snapshot.as_deref(),
            Some("Primary Client")
        );
        assert_eq!(binding.client_type_snapshot.as_deref(), Some("qbittorrent"));
    }

    #[tokio::test]
    async fn known_token_with_different_active_locator_reports_conflict_without_writes() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("other-job"), None).await;
        let before_download = store.load_download(&id).await.unwrap();
        let before_binding = store.load_binding(&id).await.unwrap();
        let before_bytes = raw_identity_snapshot(&store, FIRST_ID).await;

        let resolution = store
            .resolve_observation(&observation(
                "job-1",
                Some(&wire(FIRST_ID)),
                None,
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap();

        assert_eq!(
            resolution,
            ObservationResolution::Conflict {
                token_id: id,
                binding_download_id: id,
            }
        );
        assert_eq!(store.load_download(&id).await.unwrap(), before_download);
        assert_eq!(store.load_binding(&id).await.unwrap(), before_binding);
        assert_eq!(raw_identity_snapshot(&store, FIRST_ID).await, before_bytes);
    }

    #[tokio::test]
    async fn unknown_valid_token_is_adopted_as_foreign_with_its_exact_id() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: true,
                attached: false,
            }
        );
        assert_eq!(
            store.load_download(&id).await.unwrap().unwrap().origin,
            DownloadOrigin::ForeignObservation
        );
        assert_eq!(
            store
                .load_binding(&id)
                .await
                .unwrap()
                .unwrap()
                .native_item_id
                .as_deref(),
            Some("job-1")
        );
    }

    #[tokio::test]
    async fn malformed_wire_token_is_treated_as_absent() {
        let store = store().await;

        let ObservationResolution::Resolved {
            download_id,
            newly_foreign,
            attached,
        } = store
            .resolve_observation(&observation(
                "job-1",
                Some("SABnzbd_nzo_not_a_canonical_token"),
                Some("release"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap()
        else {
            panic!("malformed token observation should resolve");
        };

        assert!(newly_foreign);
        assert!(!attached);
        assert!(store.load_download(&download_id).await.unwrap().is_some());
    }

    #[tokio::test]
    async fn no_token_with_matching_ended_binding_skips_without_writes() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        store.end_binding(&id).await.unwrap();
        let before = raw_identity_snapshot(&store, FIRST_ID).await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    None,
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::BindingAlreadyEnded
        );
        assert_eq!(raw_identity_snapshot(&store, FIRST_ID).await, before);
        assert!(
            store
                .find_active_binding_by_locator(&ClientJobLocator::new(
                    Some("client-1"),
                    "qBittorrent",
                    "job-1",
                ))
                .await
                .unwrap()
                .is_none(),
            "a skipped observation must not mint a second canonical download"
        );
    }

    #[tokio::test]
    async fn no_token_with_an_ended_binding_still_attaches_a_newer_submission() {
        let store = store().await;
        let ended = DownloadId::parse(FIRST_ID).unwrap();
        let regrab = DownloadId::parse(SECOND_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        store.end_binding(&ended).await.unwrap();
        insert_download(&store, SECOND_ID, "scryer_submission", None).await;
        insert_binding(&store, SECOND_ID, Some("client-1"), None, None).await;
        insert_ambiguous_submission(&store, SECOND_ID, "Paper Lantern").await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    None,
                    Some("paper lantern"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Resolved {
                download_id: regrab,
                newly_foreign: false,
                attached: true,
            }
        );
    }

    #[tokio::test]
    async fn no_token_ignores_an_ended_binding_of_another_client() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-2"), Some("job-1"), None).await;
        store.end_binding(&id).await.unwrap();

        let ObservationResolution::Resolved { newly_foreign, .. } = store
            .resolve_observation(&observation(
                "job-1",
                None,
                Some("release"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap()
        else {
            panic!("another client's ended binding must not block adoption");
        };
        assert!(newly_foreign);
    }

    #[tokio::test]
    async fn no_token_and_no_ambiguous_candidate_creates_a_foreign_download() {
        let store = store().await;

        let ObservationResolution::Resolved {
            download_id,
            newly_foreign,
            attached,
        } = store
            .resolve_observation(&observation(
                "job-1",
                None,
                Some("release"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap()
        else {
            panic!("unbound observation should resolve");
        };

        assert!(newly_foreign);
        assert!(!attached);
        assert_eq!(
            store
                .load_binding(&download_id)
                .await
                .unwrap()
                .unwrap()
                .native_item_id
                .as_deref(),
            Some("job-1")
        );
    }

    #[tokio::test]
    async fn no_token_uses_the_existing_active_locator() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    None,
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: false,
                attached: false,
            }
        );
    }

    #[tokio::test]
    async fn no_token_attaches_exactly_one_matching_ambiguous_submission() {
        let store = store().await;
        let id = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), None, None).await;
        insert_ambiguous_submission(&store, FIRST_ID, "  Paper Lantern  ").await;

        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    None,
                    Some("paper lantern"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap(),
            ObservationResolution::Resolved {
                download_id: id,
                newly_foreign: false,
                attached: true,
            }
        );
        assert_eq!(
            store
                .load_binding(&id)
                .await
                .unwrap()
                .unwrap()
                .native_item_id
                .as_deref(),
            Some("job-1")
        );
        let submission = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT download_client_id, download_client_type, download_client_item_id
               FROM download_submissions
              WHERE id = {}",
            &[SqlArg::Text(FIRST_ID.to_string())],
        )
        .await
        .expect("submission locator should load")
        .expect("ambiguous submission should remain");
        assert_eq!(
            submission.text("download_client_id").expect("client id"),
            "client-1"
        );
        assert_eq!(
            submission
                .text("download_client_type")
                .expect("client type"),
            "qbittorrent"
        );
        assert_eq!(
            submission
                .text("download_client_item_id")
                .expect("client item id"),
            "job-1"
        );
    }

    #[tokio::test]
    async fn ambiguous_name_collision_falls_through_to_a_foreign_download() {
        let store = store().await;
        for id in [FIRST_ID, SECOND_ID] {
            insert_download(&store, id, "scryer_submission", None).await;
            insert_binding(&store, id, Some("client-1"), None, None).await;
            insert_ambiguous_submission(&store, id, "Paper Lantern").await;
        }

        let resolution = store
            .resolve_observation(&observation(
                "job-1",
                None,
                Some("paper lantern"),
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap();

        let ObservationResolution::Resolved {
            download_id,
            newly_foreign,
            attached,
        } = resolution
        else {
            panic!("ambiguous collision should create a foreign observation");
        };
        assert!(newly_foreign);
        assert!(!attached);
        assert_ne!(download_id, DownloadId::parse(FIRST_ID).unwrap());
        assert_ne!(download_id, DownloadId::parse(SECOND_ID).unwrap());
        assert_eq!(
            store
                .load_binding(&DownloadId::parse(FIRST_ID).unwrap())
                .await
                .unwrap()
                .unwrap()
                .native_item_id,
            None
        );
    }

    #[tokio::test]
    async fn conflicting_token_and_active_locator_reports_conflict_without_writes() {
        let store = store().await;
        let first = DownloadId::parse(FIRST_ID).unwrap();
        let second = DownloadId::parse(SECOND_ID).unwrap();
        insert_download(&store, FIRST_ID, "scryer_submission", None).await;
        insert_download(&store, SECOND_ID, "scryer_submission", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        insert_binding(&store, SECOND_ID, Some("client-1"), Some("other-job"), None).await;
        let before_first = store.load_download(&first).await.unwrap();
        let before_second = store.load_download(&second).await.unwrap();
        // Both identities are involved — the token's and the locator owner's —
        // so neither may be touched on the way out.
        let before_first_bytes = raw_identity_snapshot(&store, FIRST_ID).await;
        let before_second_bytes = raw_identity_snapshot(&store, SECOND_ID).await;

        let resolution = store
            .resolve_observation(&observation(
                "job-1",
                Some(&wire(SECOND_ID)),
                None,
                "2026-08-24T13:00:00Z",
            ))
            .await
            .unwrap();

        assert_eq!(
            resolution,
            ObservationResolution::Conflict {
                token_id: second,
                binding_download_id: first,
            }
        );
        assert_eq!(store.load_download(&first).await.unwrap(), before_first);
        assert_eq!(store.load_download(&second).await.unwrap(), before_second);
        assert_eq!(
            raw_identity_snapshot(&store, FIRST_ID).await,
            before_first_bytes
        );
        assert_eq!(
            raw_identity_snapshot(&store, SECOND_ID).await,
            before_second_bytes
        );
    }

    #[tokio::test]
    async fn concurrent_unseen_locator_resolutions_converge_on_one_foreign_download() {
        let store = store().await;
        let first_store = store.clone();
        let second_store = store.clone();
        let first = tokio::spawn(async move {
            first_store
                .resolve_observation(&observation(
                    "job-1",
                    None,
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await
                .unwrap()
        });
        let second = tokio::spawn(async move {
            second_store
                .resolve_observation(&observation(
                    "job-1",
                    None,
                    Some("release"),
                    "2026-08-24T13:00:01Z",
                ))
                .await
                .unwrap()
        });

        let (first, second) = tokio::join!(first, second);
        let first = first.unwrap();
        let ObservationResolution::Resolved {
            download_id: first_id,
            ..
        } = first
        else {
            panic!("first concurrent observation should resolve");
        };
        let second = second.unwrap();
        let ObservationResolution::Resolved {
            download_id: second_id,
            ..
        } = second
        else {
            panic!("second concurrent observation should resolve");
        };
        assert_eq!(first_id, second_id);
        assert!(store.load_download(&first_id).await.unwrap().is_some());
    }

    /// Verbatim sqlite and postgres unique-violation texts, as `repo_err`
    /// flattens them into `AppError::Repository`.
    const SQLITE_UNIQUE_VIOLATION: &str = "error returned from database: (code: 2067) UNIQUE \
         constraint failed: index 'idx_download_client_bindings_active_locator_unique'";
    const POSTGRES_UNIQUE_VIOLATION: &str = "error returned from database: duplicate key value \
         violates unique constraint \"idx_download_client_bindings_active_locator_unique\"";

    #[test]
    fn unique_violation_matcher_accepts_both_dialects_and_rejects_other_failures() {
        for message in [
            SQLITE_UNIQUE_VIOLATION,
            POSTGRES_UNIQUE_VIOLATION,
            "error returned from database: (code: 1555) UNIQUE constraint failed: downloads.id",
            "error returned from database: duplicate key value violates unique constraint \
             \"downloads_pkey\"",
        ] {
            assert!(
                is_unique_violation(&AppError::repository_failure(
                    scryer_application::RepositoryErrorKind::UniqueViolation,
                    message.to_string()
                )),
                "expected unique violation: {message}"
            );
        }

        for error in [
            AppError::Repository(
                "error returned from database: (code: 5) database is locked".to_string(),
            ),
            AppError::Repository(
                "error returned from database: insert or update on table \
                 \"download_client_bindings\" violates foreign key constraint"
                    .to_string(),
            ),
            // Only repository errors carry datastore text; a validation error
            // that happens to quote one must not trigger the recovery path.
            AppError::Validation(SQLITE_UNIQUE_VIOLATION.to_string()),
        ] {
            assert!(!is_unique_violation(&error), "unexpected match: {error:?}");
        }
    }

    #[tokio::test]
    async fn locator_conflict_recovery_converges_on_the_committed_winner() {
        let store = store().await;
        let winner = DownloadId::parse(FIRST_ID).unwrap();
        insert_download(&store, FIRST_ID, "foreign_observation", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;

        let resolution = store
            .converge_on_locator_winner(
                &observation("job-1", None, Some("release"), "2026-08-24T13:00:00Z"),
                AppError::repository_failure(
                    scryer_application::RepositoryErrorKind::UniqueViolation,
                    POSTGRES_UNIQUE_VIOLATION.to_string(),
                ),
            )
            .await
            .expect("recovery should converge on the winner");

        assert_eq!(
            resolution,
            ObservationResolution::Resolved {
                download_id: winner,
                newly_foreign: false,
                attached: false,
            }
        );
        // The loser still records the sighting against the winner's identity.
        let download = store.load_download(&winner).await.unwrap().unwrap();
        assert_eq!(
            download.last_observed_at,
            Some(
                DateTime::parse_from_rfc3339("2026-08-24T13:00:00Z")
                    .unwrap()
                    .into()
            )
        );
        assert_eq!(
            store
                .load_binding(&winner)
                .await
                .unwrap()
                .unwrap()
                .last_seen_at,
            download.last_observed_at
        );
    }

    #[tokio::test]
    async fn locator_conflict_recovery_reports_a_token_mismatch_as_conflict() {
        let store = store().await;
        let winner = DownloadId::parse(FIRST_ID).unwrap();
        let token = DownloadId::parse(SECOND_ID).unwrap();
        insert_download(&store, FIRST_ID, "foreign_observation", None).await;
        insert_binding(&store, FIRST_ID, Some("client-1"), Some("job-1"), None).await;
        let before_download = store.load_download(&winner).await.unwrap();

        let resolution = store
            .converge_on_locator_winner(
                &observation(
                    "job-1",
                    Some(&wire(SECOND_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ),
                AppError::repository_failure(
                    scryer_application::RepositoryErrorKind::UniqueViolation,
                    POSTGRES_UNIQUE_VIOLATION.to_string(),
                ),
            )
            .await
            .expect("recovery should classify the mismatch");

        assert_eq!(
            resolution,
            ObservationResolution::Conflict {
                token_id: token,
                binding_download_id: winner,
            }
        );
        assert_eq!(store.load_download(&winner).await.unwrap(), before_download);
    }

    #[tokio::test]
    async fn locator_conflict_recovery_surfaces_the_original_error_without_a_winner() {
        let store = store().await;

        let error = store
            .converge_on_locator_winner(
                &observation("job-1", None, Some("release"), "2026-08-24T13:00:00Z"),
                AppError::repository_failure(
                    scryer_application::RepositoryErrorKind::UniqueViolation,
                    POSTGRES_UNIQUE_VIOLATION.to_string(),
                ),
            )
            .await
            .expect_err("recovery must not invent an identity");

        let (AppError::Repository(message) | AppError::RepositoryFailure { message, .. }) = error
        else {
            panic!("recovery should surface the original repository error");
        };
        assert_eq!(message, POSTGRES_UNIQUE_VIOLATION);
        // Nothing was written on the way out.
        assert_eq!(
            store
                .find_active_binding_by_locator(&ClientJobLocator::new(
                    Some("client-1"),
                    "qbittorrent",
                    "job-1",
                ))
                .await
                .unwrap(),
            None
        );
    }
    /// Mirrors the canonical postgres DDL from migrations 0179/0180 — including
    /// the active-locator partial unique index that concurrent first
    /// observations race on.
    const POSTGRES_CANONICAL_SCHEMA: &[&str] = &[
        "CREATE TABLE downloads (
             id TEXT PRIMARY KEY,
             origin TEXT NOT NULL CHECK (origin IN ('scryer_submission', 'foreign_observation')),
             created_at TIMESTAMP WITH TIME ZONE NOT NULL,
             first_observed_at TIMESTAMP WITH TIME ZONE,
             last_observed_at TIMESTAMP WITH TIME ZONE,
             terminal_at TIMESTAMP WITH TIME ZONE
         )",
        "CREATE TABLE download_client_bindings (
             download_id TEXT PRIMARY KEY REFERENCES downloads(id),
             client_config_id TEXT,
             client_type_snapshot TEXT,
             client_name_snapshot TEXT,
             native_item_id TEXT,
             created_at TIMESTAMP WITH TIME ZONE NOT NULL,
             last_seen_at TIMESTAMP WITH TIME ZONE,
             ended_at TIMESTAMP WITH TIME ZONE
         )",
        "CREATE UNIQUE INDEX idx_download_client_bindings_active_locator_unique
             ON download_client_bindings(client_config_id, client_type_snapshot, native_item_id)
             WHERE native_item_id IS NOT NULL
               AND ended_at IS NULL",
        "CREATE TABLE download_submissions (
             id TEXT PRIMARY KEY,
             download_client_id TEXT NOT NULL DEFAULT '',
             download_client_type TEXT NOT NULL,
             download_client_item_id TEXT,
             source_title TEXT,
             download_id TEXT
         )",
        "CREATE TABLE download_clients (
             id TEXT PRIMARY KEY,
             name TEXT NOT NULL,
             client_type TEXT NOT NULL DEFAULT ''
         )",
    ];

    const POSTGRES_CONCURRENT_OBSERVERS: usize = 6;

    /// Live-postgres counterpart to
    /// `concurrent_unseen_locator_resolutions_converge_on_one_foreign_download`.
    /// Sqlite serializes writers behind the store's writer gate, so only
    /// postgres can actually lose the active-locator race; this test is skipped
    /// unless `SCRYER_TEST_POSTGRES_URL` names a reachable server.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn postgres_concurrent_first_observations_converge_on_one_download() -> AppResult<()> {
        let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        else {
            eprintln!(
                "skipping PostgreSQL observation convergence test; SCRYER_TEST_POSTGRES_URL is not set"
            );
            return Ok(());
        };

        let admin_pool = sqlx::PgPool::connect(&raw_url).await.map_err(|error| {
            AppError::Repository(format!("failed to connect to postgres: {error}"))
        })?;
        let schema = format!(
            "scryer_test_{}_{}",
            std::process::id(),
            scryer_domain::Id::new().0.replace('-', "_")
        );
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to create test schema: {error}"))
            })?;

        let result = postgres_convergence_case(&raw_url, &schema).await;

        sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to drop test schema {schema}: {error}"))
            })?;
        result
    }

    async fn postgres_convergence_case(raw_url: &str, schema: &str) -> AppResult<()> {
        // Same shape `url::Url::append_pair` produces for the datastore crate's
        // PostgreSQL tests, without pulling `url` into this crate.
        let separator = if raw_url.contains('?') { '&' } else { '?' };
        let schema_url = format!("{raw_url}{separator}options=-csearch_path%3D{schema}");
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(POSTGRES_CONCURRENT_OBSERVERS as u32 + 2)
            .connect(&schema_url)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to connect with search_path: {error}"))
            })?;

        for statement in POSTGRES_CANONICAL_SCHEMA {
            sqlx::query(sqlx::AssertSqlSafe(*statement))
                .execute(&pool)
                .await
                .map_err(|error| {
                    AppError::Repository(format!("failed to create canonical schema: {error}"))
                })?;
        }

        let store = DownloadRegistryStore::new(StoreDatastore::Postgres { pool: pool.clone() });
        let mut tasks = tokio::task::JoinSet::new();
        for _ in 0..POSTGRES_CONCURRENT_OBSERVERS {
            let store = store.clone();
            tasks.spawn(async move {
                store
                    .resolve_observation(&observation(
                        "job-1",
                        None,
                        Some("release"),
                        "2026-08-24T13:00:00Z",
                    ))
                    .await
            });
        }

        let mut resolved: Vec<DownloadId> = Vec::new();
        let mut newly_foreign_count = 0usize;
        while let Some(joined) = tasks.join_next().await {
            let resolution = joined
                .map_err(|error| AppError::Repository(error.to_string()))?
                .map_err(|error| {
                    AppError::Repository(format!("concurrent observation failed: {error}"))
                })?;
            let ObservationResolution::Resolved {
                download_id,
                newly_foreign,
                ..
            } = resolution
            else {
                return Err(AppError::Repository(format!(
                    "concurrent observation should resolve, got {resolution:?}"
                )));
            };
            if newly_foreign {
                newly_foreign_count += 1;
            }
            resolved.push(download_id);
        }

        let winner = resolved[0];
        assert!(
            resolved.iter().all(|id| *id == winner),
            "concurrent observations diverged: {resolved:?}"
        );
        assert_eq!(newly_foreign_count, 1, "exactly one writer may adopt");
        assert_eq!(
            store.load_download(&winner).await?.map(|row| row.origin),
            Some(DownloadOrigin::ForeignObservation)
        );

        let downloads: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM downloads")
            .fetch_one(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        let bindings: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM download_client_bindings")
            .fetch_one(&pool)
            .await
            .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(downloads, 1, "losing transactions must roll back fully");
        assert_eq!(bindings, 1);
        Ok(())
    }

    /// Postgres counterpart of the three ended-binding outcomes covered on
    /// sqlite above: terminal downloads skip, live downloads rebind, and a
    /// locator another active binding holds still conflicts. The timestamp
    /// columns are real `TIMESTAMP WITH TIME ZONE` here rather than sqlite
    /// TEXT, which is what the `ended_at IS NOT NULL` / `terminal_at IS NULL`
    /// predicates ride on. Skipped unless `SCRYER_TEST_POSTGRES_URL` names a
    /// reachable server.
    #[tokio::test]
    async fn postgres_ended_binding_skips_rebinds_or_conflicts() -> AppResult<()> {
        let Some(raw_url) = std::env::var("SCRYER_TEST_POSTGRES_URL")
            .ok()
            .map(|value| value.trim().to_string())
            .filter(|value| !value.is_empty())
        else {
            eprintln!(
                "skipping PostgreSQL ended-binding test; SCRYER_TEST_POSTGRES_URL is not set"
            );
            return Ok(());
        };

        let admin_pool = sqlx::PgPool::connect(&raw_url).await.map_err(|error| {
            AppError::Repository(format!("failed to connect to postgres: {error}"))
        })?;
        let schema = format!(
            "scryer_test_{}_{}",
            std::process::id(),
            scryer_domain::Id::new().0.replace('-', "_")
        );
        sqlx::query(sqlx::AssertSqlSafe(format!("CREATE SCHEMA {schema}")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to create test schema: {error}"))
            })?;

        let result = postgres_ended_binding_case(&raw_url, &schema).await;

        sqlx::query(sqlx::AssertSqlSafe(format!("DROP SCHEMA {schema} CASCADE")))
            .execute(&admin_pool)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to drop test schema {schema}: {error}"))
            })?;
        result
    }

    async fn postgres_ended_binding_case(raw_url: &str, schema: &str) -> AppResult<()> {
        let separator = if raw_url.contains('?') { '&' } else { '?' };
        let schema_url = format!("{raw_url}{separator}options=-csearch_path%3D{schema}");
        let pool = sqlx::postgres::PgPoolOptions::new()
            .max_connections(4)
            .connect(&schema_url)
            .await
            .map_err(|error| {
                AppError::Repository(format!("failed to connect with search_path: {error}"))
            })?;
        for statement in POSTGRES_CANONICAL_SCHEMA {
            sqlx::query(sqlx::AssertSqlSafe(*statement))
                .execute(&pool)
                .await
                .map_err(|error| {
                    AppError::Repository(format!("failed to create canonical schema: {error}"))
                })?;
        }
        let store = DownloadRegistryStore::new(StoreDatastore::Postgres { pool: pool.clone() });

        let seed = |id: &'static str, item: &'static str, terminal: bool| {
            let pool = pool.clone();
            async move {
                sqlx::query(
                    "INSERT INTO downloads (id, origin, created_at, terminal_at)
                     VALUES ($1, 'scryer_submission', NOW(), CASE WHEN $2 THEN NOW() END)",
                )
                .bind(id)
                .bind(terminal)
                .execute(&pool)
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
                sqlx::query(
                    "INSERT INTO download_client_bindings (
                         download_id, client_config_id, client_type_snapshot,
                         native_item_id, created_at, ended_at)
                     VALUES ($1, 'client-gone', 'qbittorrent', $2, NOW(), NOW())",
                )
                .bind(id)
                .bind(item)
                .execute(&pool)
                .await
                .map_err(|error| AppError::Repository(error.to_string()))?;
                Ok::<(), AppError>(())
            }
        };

        // Terminal download: skip.
        seed(FIRST_ID, "job-1", true).await?;
        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-1",
                    Some(&wire(FIRST_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await?,
            ObservationResolution::BindingAlreadyEnded
        );

        // Live download on a free locator: rebind.
        seed(SECOND_ID, "job-2", false).await?;
        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-2",
                    Some(&wire(SECOND_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await?,
            ObservationResolution::Rebound {
                download_id: DownloadId::parse(SECOND_ID).unwrap(),
            }
        );
        let rebound = store
            .find_active_binding_by_locator(&ClientJobLocator::new(
                Some("client-1"),
                "qBittorrent",
                "job-2",
            ))
            .await?
            .expect("the rebound binding should be active under the observing client");
        assert_eq!(rebound.download_id, DownloadId::parse(SECOND_ID).unwrap());
        assert_eq!(rebound.client_config_id.as_deref(), Some("client-1"));

        // Live download whose locator another active binding holds: conflict.
        const THIRD_ID: &str = "00000000-0000-4000-8000-000000000003";
        const FOURTH_ID: &str = "00000000-0000-4000-8000-000000000004";
        seed(THIRD_ID, "job-3", false).await?;
        sqlx::query(
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ($1, 'foreign_observation', NOW())",
        )
        .bind(FOURTH_ID)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        sqlx::query(
            "INSERT INTO download_client_bindings (
                 download_id, client_config_id, client_type_snapshot,
                 native_item_id, created_at)
             VALUES ($1, 'client-1', 'qbittorrent', 'job-3', NOW())",
        )
        .bind(FOURTH_ID)
        .execute(&pool)
        .await
        .map_err(|error| AppError::Repository(error.to_string()))?;
        assert_eq!(
            store
                .resolve_observation(&observation(
                    "job-3",
                    Some(&wire(THIRD_ID)),
                    Some("release"),
                    "2026-08-24T13:00:00Z",
                ))
                .await?,
            ObservationResolution::Conflict {
                token_id: DownloadId::parse(THIRD_ID).unwrap(),
                binding_download_id: DownloadId::parse(FOURTH_ID).unwrap(),
            }
        );
        Ok(())
    }
}
