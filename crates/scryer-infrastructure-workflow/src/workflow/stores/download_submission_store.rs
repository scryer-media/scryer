use super::*;

use async_trait::async_trait;
use chrono::Utc;
use scryer_application::{
    AppError, AppResult, CanonicalDownloadIdentityDisposition, ClientJobLocator, DownloadOrigin,
    DownloadStallRecord, DownloadSubmission, DownloadSubmissionActorSnapshot,
    DownloadSubmissionIdentity, DownloadSubmissionRepository, DownloadTitleReassignment,
    DownloadTitleReferences, GrabbedFileName, IdentityTrackedStateTarget, ImportBlockedSubmission,
    PersistedSeedGoals, SeedGoalResolutionSource, TerminalDownloadHistoryRow,
};
use scryer_domain::{Id, TrackedDownloadState, download_identity::DownloadId};

use super::unique_violation::run_in_transaction_retrying_unique_violation;
use crate::queries::sql_runtime::{SqlArg, SqlExec, SqlRow, SqlRuntime, SqlTx, StoreDatastore};

include!("download_cleanup.rs");
include!("download_password_retry.rs");

#[derive(Clone)]
pub struct DownloadSubmissionStore {
    datastore: StoreDatastore,
    encryption_key: std::sync::Arc<std::sync::RwLock<Option<crate::encryption::EncryptionKey>>>,
    password_retry_uncertain_timeout: chrono::Duration,
    password_retry_clock: std::sync::Arc<dyn Fn() -> chrono::DateTime<Utc> + Send + Sync>,
}

impl DownloadSubmissionStore {
    /// The clock password-retry claims are timed against.
    pub fn with_password_retry_clock(
        mut self,
        clock: impl Fn() -> chrono::DateTime<Utc> + Send + Sync + 'static,
    ) -> Self {
        self.password_retry_clock = std::sync::Arc::new(clock);
        self
    }

    pub fn new(datastore: StoreDatastore) -> Self {
        Self {
            datastore,
            encryption_key: Default::default(),
            password_retry_uncertain_timeout: PASSWORD_RETRY_UNCERTAIN_TIMEOUT,
            password_retry_clock: std::sync::Arc::new(Utc::now),
        }
    }

    /// How long a password retry whose dispatch outcome is unknown keeps
    /// refusing a replacement attempt.
    pub fn with_password_retry_uncertain_timeout(mut self, timeout: chrono::Duration) -> Self {
        self.password_retry_uncertain_timeout = timeout;
        self
    }

    pub fn with_encryption_key(
        mut self,
        key: std::sync::Arc<std::sync::RwLock<Option<crate::encryption::EncryptionKey>>>,
    ) -> Self {
        self.encryption_key = key;
        self
    }

    async fn find_by_canonical_download_id(
        &self,
        canonical_download_id: &DownloadId,
    ) -> AppResult<Option<DownloadSubmission>> {
        let sql = download_submission_select_sql(&self.datastore, "WHERE id = {} LIMIT 1");
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        row.map(|row| download_submission_from_row(&row))
            .transpose()
    }

    async fn active_binding_download_id(
        &self,
        locator: &ClientJobLocator,
    ) -> AppResult<Option<DownloadId>> {
        active_binding_download_id(self.datastore.read_exec(), locator).await
    }

    async fn get_seed_goals_by_canonical_download_id(
        &self,
        canonical_download_id: &DownloadId,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SEED_GOAL_COLUMNS}
                 FROM download_submissions
                 WHERE id = {{}}
                 LIMIT 1"
            ),
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        row.map(|row| seed_goals_from_row(&row))
            .transpose()
            .map(Option::flatten)
    }
}

/// The most grabs read back for one client job.
const SUBMISSIONS_PER_CLIENT_JOB: i64 = 200;

/// The item id is sought in `idx_download_client_bindings_active_native_item`,
/// whose predicate is the first two terms; the client columns are compared
/// after normalisation on the rows found.
const ACTIVE_BINDING_DOWNLOAD_ID_SQL: &str = "SELECT download_id
         FROM download_client_bindings
         WHERE ended_at IS NULL
           AND native_item_id IS NOT NULL
           AND COALESCE(client_config_id, '') = {}
           AND LOWER(TRIM(COALESCE(client_type_snapshot, ''))) = {}
           AND native_item_id = {}
         ORDER BY created_at, download_id
         LIMIT 1";

async fn active_binding_download_id(
    exec: SqlExec<'_, '_>,
    locator: &ClientJobLocator,
) -> AppResult<Option<DownloadId>> {
    let row = SqlRuntime::fetch_optional(
        exec,
        ACTIVE_BINDING_DOWNLOAD_ID_SQL,
        &[
            SqlArg::Text(locator.client_id.clone().unwrap_or_default()),
            SqlArg::Text(locator.client_type.clone()),
            SqlArg::Text(locator.item_id.clone()),
        ],
    )
    .await?;
    row.map(|row| {
        let value = row.text("download_id")?;
        DownloadId::parse(&value).ok_or_else(|| {
            AppError::Repository(format!(
                "active client binding has invalid download id {value:?}"
            ))
        })
    })
    .transpose()
}

/// What a locator claim records, which decides whether it may claim Scryer
/// provenance for the bound download.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum BindingClaim {
    /// An accepted Scryer submission under its pre-allocated id.
    Submission(DownloadId),
    /// Tracked state for a client job Scryer did not submit: the tracked-state
    /// stub writer, or the tracker's observation stub row, which brings the
    /// id it pre-allocated for an unbound locator.
    Observation(Option<DownloadId>),
    /// A terminal tracked state for a client job Scryer did not submit: the
    /// outcome of the job the tracker is settling, recorded right after its
    /// canonical state. It never marks a re-added job, so it never retires a
    /// terminal binding.
    ObservedOutcome,
}

impl BindingClaim {
    fn requested_download_id(self) -> Option<DownloadId> {
        match self {
            Self::Submission(download_id) => Some(download_id),
            Self::Observation(download_id) => download_id,
            Self::ObservedOutcome => None,
        }
    }

    fn claims_scryer_provenance(self) -> bool {
        matches!(self, Self::Submission(_))
    }

    fn may_retire_terminal_binding(self) -> bool {
        !matches!(self, Self::ObservedOutcome)
    }
}

/// Resolve a locator to its active canonical download, or bind a new canonical
/// row to it. A [`BindingClaim::Submission`] adopts an existing locator binding
/// and upgrades its parent to `scryer_submission`, or binds a new
/// `scryer_submission` parent under its id. A [`BindingClaim::Observation`]
/// or [`BindingClaim::ObservedOutcome`] adopts the binding without touching its
/// origin, or binds a new `foreign_observation` parent: observing a client job
/// must never turn a foreign download into a Scryer-owned one.
///
/// Adoption covers the live job: dedup-by-hash clients hand back the same
/// native job for a re-submitted release, and one active binding per locator is
/// the identity invariant. A binding whose download already reached a terminal
/// outcome is *not* live — the job left the client (or was deleted out from
/// under us) and only the binding row lagged behind. Adopting it would hand a
/// fresh grab a download id that already carries an import or failure history,
/// so the whole grab reads as already finished. Such a binding is ended here
/// and the claim proceeds as if the locator were unbound — for an accepted
/// grab whatever the parent's origin, for an observation only for foreign
/// parents (see below), and never for an observed outcome.
///
/// The read-then-insert is not atomic under a datastore with concurrent
/// writers: two claimants can both find the locator unbound (or both end the
/// same stale binding) and the loser's insert then hits the 0180 active-locator
/// unique index. Nothing is recovered here — the transaction is already lost.
/// Every public store method whose transaction reaches this helper is wrapped
/// in [`run_in_transaction_retrying_unique_violation`] instead, so the whole
/// method re-runs once in a fresh transaction and the first branch above adopts
/// the winner's committed binding through the ordinary path.
pub(super) async fn claim_or_create_binding_download_id_tx(
    tx: &mut SqlTx<'_>,
    locator: &ClientJobLocator,
    claim: BindingClaim,
) -> AppResult<DownloadId> {
    let requested_download_id = claim.requested_download_id();
    // Take the requested id's binding row before this claim writes anything,
    // and before the locator is looked up: an observer attaching that row
    // could otherwise commit between the lookup and the writes below.
    if let Some(download_id) = requested_download_id.as_ref() {
        lock_binding_row_tx(tx, download_id).await?;
    }
    if let Some(download_id) = active_binding_download_id(SqlExec::Tx(tx), locator).await? {
        // Re-claiming the same identity is not a stale adopt: there is no other
        // download's history to inherit, and the binding row is that identity's
        // own (`download_id` is the bindings primary key).
        let reclaims_bound_identity = requested_download_id == Some(download_id);
        // An observed outcome is the settling job's own terminal state, whose
        // canonical state was written first: the binding reads terminal
        // because of that very job, which is still in the client.
        let stale = !reclaims_bound_identity
            && claim.may_retire_terminal_binding()
            && bound_download_is_terminal_tx(tx, &download_id).await?
            // For an observation the guard is for foreign re-adds only. A
            // Scryer-owned binding ends through the queue-delete /
            // authoritative-absence lifecycle, and a duplicate terminal-state
            // write for a job that is still in the client must not detach it
            // from its submission and seed goals.
            && (claim.claims_scryer_provenance()
                || !bound_download_is_scryer_submission_tx(tx, &download_id).await?);
        if !stale {
            if claim.claims_scryer_provenance() {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE downloads
                     SET origin = 'scryer_submission'
                     WHERE id = {}",
                    &[SqlArg::Text(download_id.to_string())],
                )
                .await?;
            }
            return Ok(download_id);
        }
        end_binding_tx(tx, &download_id).await?;
    }

    let now = Utc::now();
    let download_id = requested_download_id.unwrap_or_else(DownloadId::new);
    if claim.claims_scryer_provenance() {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO downloads (id, origin, created_at)
             VALUES ({}, 'scryer_submission', {})
             ON CONFLICT(id) DO UPDATE SET origin = 'scryer_submission'",
            &[
                SqlArg::Text(download_id.to_string()),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    } else {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "INSERT INTO downloads (id, origin, created_at, first_observed_at, last_observed_at)
             VALUES ({}, 'foreign_observation', {}, {}, {})",
            &[
                SqlArg::Text(download_id.to_string()),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
                SqlArg::Timestamp(now),
            ],
        )
        .await?;
    }
    bind_download_to_locator_tx(tx, &download_id, locator, claim, now).await?;
    Ok(download_id)
}

/// Bind `download_id` to `locator`, the last step of
/// [`claim_or_create_binding_download_id_tx`] once it has decided the locator
/// is unbound.
async fn bind_download_to_locator_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
    locator: &ClientJobLocator,
    claim: BindingClaim,
    now: chrono::DateTime<Utc>,
) -> AppResult<()> {
    let client_name_snapshot = client_name_snapshot_tx(tx, locator).await?;
    // A grab records its intent under its pre-allocated id before submitting,
    // leaving an active binding with no client job yet. Acceptance binds that
    // row to the job instead of inserting a second binding for the id. The
    // download queue observer can bind the same row first, from the job's wire
    // token: a row it already bound to this very locator is this claim's
    // binding, not a conflict.
    if claim.claims_scryer_provenance() {
        let bound = SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE download_client_bindings
             SET client_config_id = {}, client_type_snapshot = {},
                 client_name_snapshot = {}, native_item_id = {}, last_seen_at = {}
             WHERE download_id = {}
               AND ended_at IS NULL
               AND (native_item_id IS NULL
                    OR (native_item_id = {}
                        AND COALESCE(client_config_id, '') = {}
                        AND LOWER(TRIM(COALESCE(client_type_snapshot, ''))) = {}))",
            &[
                SqlArg::OptText(locator.client_id.clone()),
                SqlArg::Text(locator.client_type.clone()),
                SqlArg::OptText(client_name_snapshot.clone()),
                SqlArg::Text(locator.item_id.clone()),
                SqlArg::Timestamp(now),
                SqlArg::Text(download_id.to_string()),
                SqlArg::Text(locator.item_id.clone()),
                SqlArg::Text(locator.client_id.clone().unwrap_or_default()),
                SqlArg::Text(locator.client_type.clone()),
            ],
        )
        .await?;
        if bound == 1 {
            return Ok(());
        }
    }
    let inserted = SqlRuntime::execute(
        SqlExec::Tx(tx),
        "INSERT INTO download_client_bindings (
            download_id, client_config_id, client_type_snapshot, client_name_snapshot,
            native_item_id, created_at, last_seen_at, ended_at
         ) VALUES ({}, {}, {}, {}, {}, {}, {}, NULL)
         ON CONFLICT(download_id) DO NOTHING",
        &[
            SqlArg::Text(download_id.to_string()),
            SqlArg::OptText(locator.client_id.clone()),
            SqlArg::Text(locator.client_type.clone()),
            SqlArg::OptText(client_name_snapshot),
            SqlArg::Text(locator.item_id.clone()),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    if inserted == 0 {
        resolve_existing_binding_row_tx(tx, download_id, locator).await?;
    }
    Ok(())
}

/// Lock a download's binding row for the rest of the transaction.
///
/// The download queue observer binds a grab's pending intent by updating its
/// binding row and only then touching the `downloads` row. A claim that wrote
/// `downloads` first and the binding second took the same two rows in the
/// opposite order, and on postgres the two transactions deadlocked. Locking
/// the binding first puts every writer of a canonical download in one order:
/// binding, then the rest. Sqlite's writer gate already serializes whole
/// transactions, and sqlite has no row locks to take.
async fn lock_binding_row_tx(tx: &mut SqlTx<'_>, download_id: &DownloadId) -> AppResult<()> {
    if !matches!(tx, SqlTx::Postgres(_)) {
        return Ok(());
    }
    SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT download_id
         FROM download_client_bindings
         WHERE download_id = {}
         FOR UPDATE",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?;
    Ok(())
}

/// Settle a binding insert that found the download's binding row already
/// present (`download_id` is the bindings primary key).
///
/// A row already bound to this locator is the claim's own binding and the
/// claim succeeds. Anything else — a row bound to a different client job, an
/// ended row, a row this claim could not bind — is a real conflict and fails
/// the claim with an error that says so, rather than with the raw
/// primary-key violation the insert used to raise.
async fn resolve_existing_binding_row_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
    locator: &ClientJobLocator,
) -> AppResult<()> {
    let row = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT client_config_id, client_type_snapshot, native_item_id, ended_at
         FROM download_client_bindings
         WHERE download_id = {}",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .ok_or_else(|| {
        AppError::Repository(format!(
            "canonical download binding {download_id} vanished while it was being claimed"
        ))
    })?;
    let client_config_id = row.opt_text("client_config_id")?.unwrap_or_default();
    let client_type = row
        .opt_text("client_type_snapshot")?
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let native_item_id = row.opt_text("native_item_id")?;
    let ended = row.opt_timestamp_text("ended_at")?.is_some();
    if !ended
        && native_item_id.as_deref() == Some(locator.item_id.as_str())
        && client_config_id == locator.client_id.clone().unwrap_or_default()
        && client_type == locator.client_type
    {
        return Ok(());
    }
    Err(AppError::Repository(format!(
        "canonical download {download_id} is already bound to another client job \
         (client {client_config_id:?}, type {client_type:?}, item {native_item_id:?}, \
         ended {ended}); cannot bind it to client {:?}, type {:?}, item {:?}",
        locator.client_id.as_deref().unwrap_or_default(),
        locator.client_type,
        locator.item_id,
    )))
}

/// Did this download already reach a terminal outcome?
///
/// Read from the same durable rows the tracking layer reconstructs state from
/// on first see (`TrackedDownloadService::reconstruct_state`): the canonical
/// identity state first, then the canonical submission's `tracked_state`.
/// Terminality itself is [`TrackedDownloadState::is_terminal`], so this cannot
/// drift into a parallel notion of "done".
async fn bound_download_is_terminal_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
) -> AppResult<bool> {
    let identity_state = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT tracked_state
         FROM download_identity_states
         WHERE canonical_download_id = {}
         ORDER BY updated_at DESC, id DESC
         LIMIT 1",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .map(|row| row.text("tracked_state"))
    .transpose()?;
    let tracked_state = match identity_state {
        Some(tracked_state) => Some(tracked_state),
        None => SqlRuntime::fetch_optional(
            SqlExec::Tx(tx),
            "SELECT tracked_state
             FROM download_submissions
             WHERE id = {}
             LIMIT 1",
            &[SqlArg::Text(download_id.to_string())],
        )
        .await?
        .map(|row| row.opt_text("tracked_state"))
        .transpose()?
        .flatten(),
    };
    Ok(tracked_state
        .as_deref()
        .and_then(TrackedDownloadState::from_str_opt)
        .is_some_and(TrackedDownloadState::is_terminal))
}

/// Is this download over for Scryer: it reached a terminal outcome, or it was
/// ended, as a removal or a later grab of the same client job does?
pub(super) async fn download_is_over_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
) -> AppResult<bool> {
    if bound_download_is_terminal_tx(tx, download_id).await? {
        return Ok(true);
    }
    Ok(SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT d.id
         FROM downloads d
         LEFT JOIN download_client_bindings b ON b.download_id = d.id
         WHERE d.id = {}
           AND (d.terminal_at IS NOT NULL OR b.ended_at IS NOT NULL)
         LIMIT 1",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .is_some())
}

/// Is the bound parent a Scryer-owned download rather than a foreign
/// observation? Only a [`BindingClaim::Observation`] asks.
async fn bound_download_is_scryer_submission_tx(
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
) -> AppResult<bool> {
    Ok(SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT origin
         FROM downloads
         WHERE id = {}
         LIMIT 1",
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .map(|row| row.text("origin"))
    .transpose()?
    .is_some_and(|origin| origin == "scryer_submission"))
}

/// End a binding inside the caller's transaction, with the same `ended_at`
/// mechanics as the registry store's `end_binding`.
async fn end_binding_tx(tx: &mut SqlTx<'_>, download_id: &DownloadId) -> AppResult<()> {
    let ended_at = Utc::now();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_client_bindings
         SET ended_at = {}
         WHERE download_id = {}
           AND ended_at IS NULL",
        &[
            SqlArg::Timestamp(ended_at),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    // A download whose binding ended is over, so it stamps `terminal_at` too —
    // the registry store's `end_binding` writes both, and a download that took
    // this exit instead was left looking open forever.
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE downloads
         SET terminal_at = {}
         WHERE id = {}
           AND terminal_at IS NULL",
        &[
            SqlArg::Timestamp(ended_at),
            SqlArg::Text(download_id.to_string()),
        ],
    )
    .await?;
    Ok(())
}

async fn client_name_snapshot_tx(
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

fn canonical_tracked_state_key(canonical_download_id: &DownloadId) -> String {
    format!("download:{canonical_download_id}")
}

/// How a write meets the identity state a download already has.
#[derive(Clone, Copy)]
pub(super) enum IdentityStateConflict {
    /// The write names the download's identity: every identity column moves.
    /// A write naming no download id keeps the one the row holds, so a state
    /// written without the submission's identity never erases it.
    ReplaceIdentity,
    /// The write moves only the state; the identity the row was created with
    /// stays.
    KeepIdentity,
}

/// One download's identity state, as an upsert writes it.
pub(super) struct IdentityStateWrite<'a> {
    pub(super) canonical_download_id: DownloadId,
    pub(super) download_id: Option<String>,
    pub(super) source: Option<&'a ClientJobLocator>,
    pub(super) tracked_state: &'a str,
    pub(super) reason: Option<String>,
    pub(super) detail: Option<String>,
    pub(super) conflict: IdentityStateConflict,
    pub(super) now: chrono::DateTime<Utc>,
    /// Also moves the submission row's `tracked_state` and `tracked_state_at`.
    pub(super) mirror_submission: bool,
}

/// The one upsert of `download_identity_states`, keyed by the download's
/// canonical identity key, with the client id normalized as every reader
/// compares it.
pub(super) async fn upsert_identity_state_tx(
    tx: &mut SqlTx<'_>,
    write: IdentityStateWrite<'_>,
) -> AppResult<()> {
    let now = write.now;
    let on_conflict = match write.conflict {
        IdentityStateConflict::ReplaceIdentity => {
            "canonical_download_id = excluded.canonical_download_id,
             download_id = COALESCE(excluded.download_id, download_identity_states.download_id),
             client_id = excluded.client_id,
             client_type = excluded.client_type,
             download_client_item_id = excluded.download_client_item_id,
             "
        }
        IdentityStateConflict::KeepIdentity => "",
    };
    let canonical_download_id = write.canonical_download_id.to_string();
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        &format!(
            "INSERT INTO download_identity_states
             (id, identity_key, canonical_download_id, download_id,
              client_id, client_type, download_client_item_id,
              tracked_state, reason, detail, created_at, updated_at)
             VALUES ({{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}}, {{}})
             ON CONFLICT(identity_key) DO UPDATE
             SET {on_conflict}tracked_state = excluded.tracked_state,
                 reason = excluded.reason,
                 detail = excluded.detail,
                 updated_at = excluded.updated_at"
        ),
        &[
            SqlArg::Text(Id::new().0),
            SqlArg::Text(canonical_tracked_state_key(&write.canonical_download_id)),
            SqlArg::Text(canonical_download_id.clone()),
            SqlArg::OptText(write.download_id),
            SqlArg::OptText(
                write
                    .source
                    .map(|source| normalize_download_client_id(source.client_id.as_deref())),
            ),
            SqlArg::OptText(write.source.map(|source| source.client_type.clone())),
            SqlArg::OptText(write.source.map(|source| source.item_id.clone())),
            SqlArg::Text(write.tracked_state.to_string()),
            SqlArg::OptText(write.reason),
            SqlArg::OptText(write.detail),
            SqlArg::Timestamp(now),
            SqlArg::Timestamp(now),
        ],
    )
    .await?;
    if write.mirror_submission {
        SqlRuntime::execute(
            SqlExec::Tx(tx),
            "UPDATE download_submissions SET tracked_state = {}, tracked_state_at = {} WHERE id = {}",
            &[
                SqlArg::Text(write.tracked_state.to_string()),
                SqlArg::Timestamp(now),
                SqlArg::Text(canonical_download_id),
            ],
        )
        .await?;
    }
    Ok(())
}

/// The latest identity state per client locator, for the locators `clauses`
/// matches.
fn identity_tracked_states_for_client_items_sql(clauses: &str) -> String {
    format!(
        "SELECT client_id, client_type, download_client_item_id, tracked_state
         FROM (
             SELECT states.client_id, states.client_type,
                    states.download_client_item_id, states.tracked_state,
                    states.updated_at, states.id AS state_id,
                    ROW_NUMBER() OVER (
                        PARTITION BY COALESCE(states.client_id, ''),
                                     states.client_type,
                                     states.download_client_item_id
                        ORDER BY submissions.submitted_at DESC, submissions.id DESC
                    ) AS row_number
             FROM download_identity_states states
             JOIN download_submissions submissions
               ON submissions.id = states.canonical_download_id
             WHERE {clauses}
         ) ranked
         WHERE row_number = 1
         ORDER BY updated_at ASC, state_id ASC"
    )
}

/// The same answer for submissions that never grew an identity state, read off
/// the submission's own legacy `tracked_state`.
fn legacy_submission_tracked_states_sql(clauses: &str) -> String {
    format!(
        "SELECT download_client_id, download_client_type, download_client_item_id,
                tracked_state
         FROM (
             SELECT download_client_id, download_client_type,
                    download_client_item_id, tracked_state,
                    ROW_NUMBER() OVER (
                        PARTITION BY COALESCE(download_client_id, ''),
                                     download_client_type,
                                     download_client_item_id
                        ORDER BY submitted_at DESC, id DESC
                    ) AS row_number
             FROM download_submissions
             WHERE tracked_state IS NOT NULL AND tracked_state <> ''
               AND ({clauses})
         ) ranked
         WHERE row_number = 1"
    )
}

/// A `WHERE` fragment matching a chunk of client locators that the planner can
/// search an index for.
///
/// One `OR`ed triple per locator — a client list runs to hundreds — left it
/// nothing to search on: the disjunction spans the whole table and
/// `COALESCE(client_id, '')` hides the column even where an index covers it, so
/// both locator lookups scanned. Grouping the chunk by client type and client
/// id gives each group an equality prefix with the item ids in an `IN` list,
/// which is the shape the `(client type, item id, client id)` indexes added in
/// migration 0243 answer.
///
/// The blank client id is spelled out rather than coalesced, and means exactly
/// what the coalesce meant: identity states hold NULL for a locator that named
/// no client, and the legacy submissions column defaults to `''`.
fn client_locator_chunk_predicate<'a>(
    locators: impl IntoIterator<Item = &'a ClientJobLocator>,
    client_type_column: &str,
    item_id_column: &str,
    client_id_column: &str,
    args: &mut Vec<SqlArg>,
) -> String {
    let mut groups: std::collections::BTreeMap<(String, String), Vec<String>> =
        std::collections::BTreeMap::new();
    for locator in locators {
        groups
            .entry((
                locator.client_type.clone(),
                normalize_download_client_id(locator.client_id.as_deref()),
            ))
            .or_default()
            .push(locator.item_id.clone());
    }
    groups
        .into_iter()
        .map(|((client_type, client_id), item_ids)| {
            args.push(SqlArg::Text(client_type));
            let item_placeholders = placeholders(item_ids.len());
            for item_id in item_ids {
                args.push(SqlArg::Text(item_id));
            }
            let client_id_clause = if client_id.is_empty() {
                format!("({client_id_column} IS NULL OR {client_id_column} = '')")
            } else {
                args.push(SqlArg::Text(client_id));
                format!("{client_id_column} = {{}}")
            };
            format!(
                "({client_type_column} = {{}} \
                 AND {item_id_column} IN ({item_placeholders}) \
                 AND {client_id_clause})"
            )
        })
        .collect::<Vec<_>>()
        .join(" OR ")
}

/// The durable tracked states that end a grab, spelled the way
/// [`TrackedDownloadState::as_str`] spells them.
///
/// [`TERMINAL_DOWNLOAD_HISTORY_SQL`] filters on exactly these, inline, so its
/// `LIMIT` cuts an already-filtered set;
/// `terminal_history_states_match_the_domain_definition` pins the list to
/// [`TrackedDownloadState::is_terminal`].
const TERMINAL_HISTORY_TRACKED_STATES: [&str; 4] =
    ["imported", "failed", "ignored", "import_dismissed"];

/// Durable download-history rows.
///
/// The terminal state is read the way `bound_download_is_terminal_tx` reads it:
/// the canonical identity state first, then the submission's own
/// `tracked_state`. Client identity prefers the canonical binding's snapshot and
/// falls back to the submission's legacy locator columns, so a row still names
/// its client after the binding was ended.
///
/// The latest identity state is resolved once, as a join onto the row the
/// correlated subquery picks, rather than once per projected column: three
/// copies of the same `ORDER BY ... LIMIT 1` ran for every download in the
/// table, each sorting its own matches.
/// `idx_download_identity_states_canonical_latest` (migration 0243) is what
/// makes that pick an index search instead of a sort.
///
/// The ordering stays a sort over the filtered set. `downloads.terminal_at`
/// leads the `last_state_at` COALESCE but nothing in the runtime ever writes
/// that column — it is only read — so there is no populated column an indexed
/// `ORDER BY` could be driven from.
static TERMINAL_DOWNLOAD_HISTORY_SQL: std::sync::LazyLock<String> =
    std::sync::LazyLock::new(|| {
        let states = TERMINAL_HISTORY_TRACKED_STATES
            .iter()
            .map(|state| format!("'{state}'"))
            .collect::<Vec<_>>()
            .join(", ");
        TERMINAL_DOWNLOAD_HISTORY_SQL_TEMPLATE.replace("{terminal_states}", &states)
    });

const TERMINAL_DOWNLOAD_HISTORY_SQL_TEMPLATE: &str = "SELECT * FROM (
                SELECT
                    d.id AS download_id,
                    d.origin AS origin,
                    COALESCE(st.tracked_state, s.tracked_state) AS tracked_state,
                    st.reason AS tracked_reason,
                    st.detail AS tracked_detail,
                    s.title_id AS title_id,
                    s.episode_id AS episode_id,
                    s.facet AS facet,
                    s.source_title AS source_title,
                    s.source_provider_name AS source_provider_name,
                    s.release_size_bytes AS size_bytes,
                    s.submitted_at AS submitted_at,
                    COALESCE(b.client_config_id, s.download_client_id) AS client_id,
                    COALESCE(b.client_type_snapshot, s.download_client_type) AS client_type,
                    COALESCE(b.client_name_snapshot, cl.name) AS client_name,
                    COALESCE(b.native_item_id, s.download_client_item_id)
                        AS download_client_item_id,
                    COALESCE(
                        d.terminal_at,
                        s.tracked_state_at,
                        b.last_seen_at,
                        d.last_observed_at,
                        d.created_at
                    ) AS last_state_at
                FROM downloads d
                LEFT JOIN download_submissions s ON s.id = d.id
                LEFT JOIN download_client_bindings b ON b.download_id = d.id
                LEFT JOIN download_clients cl
                       ON cl.id = COALESCE(b.client_config_id, s.download_client_id)
                LEFT JOIN download_identity_states st
                       ON st.id = (
                              SELECT latest.id
                                FROM download_identity_states latest
                               WHERE latest.canonical_download_id = d.id
                               ORDER BY latest.updated_at DESC, latest.id DESC
                               LIMIT 1
                          )
            ) terminal_downloads
            WHERE terminal_downloads.tracked_state IN ({terminal_states})
            ORDER BY terminal_downloads.last_state_at DESC, terminal_downloads.download_id
            LIMIT {}";

fn terminal_download_history_row_from_row(row: &SqlRow) -> AppResult<TerminalDownloadHistoryRow> {
    let raw_id = row.text("download_id")?;
    let download_id = DownloadId::parse(&raw_id).ok_or_else(|| {
        AppError::Repository(format!(
            "invalid canonical download id {raw_id:?} in download history projection"
        ))
    })?;
    let origin = match row.text("origin")?.as_str() {
        "foreign_observation" => DownloadOrigin::ForeignObservation,
        // `downloads.origin` is CHECK-constrained to the two known values, so a
        // history row never needs to fail the whole page over an unknown one.
        _ => DownloadOrigin::ScryerSubmission,
    };
    Ok(TerminalDownloadHistoryRow {
        download_id,
        origin,
        tracked_state: row.text("tracked_state")?,
        tracked_reason: blank_to_none(row.opt_text("tracked_reason")?),
        tracked_detail: blank_to_none(row.opt_text("tracked_detail")?),
        title_id: blank_to_none(row.opt_text("title_id")?),
        episode_id: blank_to_none(row.opt_text("episode_id")?),
        facet: blank_to_none(row.opt_text("facet")?),
        source_title: blank_to_none(row.opt_text("source_title")?),
        client_id: blank_to_none(row.opt_text("client_id")?),
        client_type: blank_to_none(row.opt_text("client_type")?),
        client_name: blank_to_none(row.opt_text("client_name")?),
        download_client_item_id: blank_to_none(row.opt_text("download_client_item_id")?),
        source_provider_name: blank_to_none(row.opt_text("source_provider_name")?),
        size_bytes: row.opt_i64("size_bytes")?,
        submitted_at: lenient_timestamp(row, "submitted_at")?,
        last_state_at: lenient_timestamp(row, "last_state_at")?,
    })
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// Timestamps here are sort values, never identity. A legacy row stored in a
/// form RFC3339 cannot read must not fail the whole history page, so an
/// unparseable value simply sorts as absent.
fn lenient_timestamp(
    row: &SqlRow,
    column: &str,
) -> AppResult<Option<chrono::DateTime<chrono::Utc>>> {
    Ok(row.opt_timestamp_text(column)?.and_then(|value| {
        chrono::DateTime::parse_from_rfc3339(value.trim())
            .ok()
            .map(|value| value.with_timezone(&Utc))
    }))
}

/// Is this bound download one nothing was submitted for: a client job that was
/// only observed, with no submission row, or with the tracker's title-less
/// stub that a grab for a title takes over?
async fn observed_download_is_unclaimed_tx(
    submission_sql: &str,
    tx: &mut SqlTx<'_>,
    download_id: &DownloadId,
    grab: &DownloadSubmission,
) -> AppResult<bool> {
    let owner = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        submission_sql,
        &[SqlArg::Text(download_id.to_string())],
    )
    .await?
    .map(|row| download_submission_from_row(&row))
    .transpose()?;
    Ok(match owner {
        None => true,
        Some(owner) => owner.is_observation_stub() && !grab.title_id.trim().is_empty(),
    })
}

async fn retain_adopted_passwords_tx(
    tx: &mut SqlTx<'_>,
    key: Option<&crate::encryption::EncryptionKey>,
    requested: &DownloadId,
    adopted: &DownloadId,
    title_id: &str,
) -> AppResult<()> {
    let source = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT password_candidates FROM download_submissions WHERE id = {} AND title_id = {}",
        &[
            SqlArg::Text(requested.to_string()),
            SqlArg::Text(title_id.to_string()),
        ],
    )
    .await?;
    let Some(encrypted) = source
        .map(|row| row.opt_text("password_candidates"))
        .transpose()?
        .flatten()
    else {
        return Ok(());
    };
    let destination = SqlRuntime::fetch_optional(
        SqlExec::Tx(tx),
        "SELECT password_candidates FROM download_submissions WHERE id = {} AND title_id = {}",
        &[
            SqlArg::Text(adopted.to_string()),
            SqlArg::Text(title_id.to_string()),
        ],
    )
    .await?;
    let Some(destination) = destination else {
        return Err(AppError::Repository(
            "cannot retain passwords for an unverified adopted download".into(),
        ));
    };
    let decode =
        |value: Option<String>| -> AppResult<scryer_application::DownloadPasswordCandidates> {
            crate::config_store::decrypt_optional_value(key, value, "download passwords", true)?
                .map(|value| {
                    scryer_codec::json::from_str(&value).map_err(|_| {
                        AppError::Repository("could not decode download passwords".into())
                    })
                })
                .transpose()
                .map(Option::unwrap_or_default)
        };
    let mut values = decode(destination.opt_text("password_candidates")?)?;
    values.extend(decode(Some(encrypted))?.iter().map(String::as_str));
    let json = scryer_codec::json::to_string(&values)
        .map_err(|_| AppError::Repository("could not encode download passwords".into()))?;
    let encrypted =
        crate::config_store::encrypt_optional_value(key, Some(&json), "download passwords", true)?;
    SqlRuntime::execute(
        SqlExec::Tx(tx),
        "UPDATE download_submissions SET password_candidates = {} WHERE id = {}",
        &[
            SqlArg::OptText(encrypted),
            SqlArg::Text(adopted.to_string()),
        ],
    )
    .await?;
    Ok(())
}

/// Submissions with a password retry pending. They are read from
/// `idx_download_submissions_password_retry`, which holds only those rows.
///
/// The binding's item id is compared with the submission's and nothing more:
/// the equality already excludes a null on either side. Adding an explicit
/// `IS NOT NULL` hands sqlite a range on the submission's item id, and it then
/// walks every submission that has one instead of the pending retries.
fn password_retry_recovery_submissions_sql(datastore: &StoreDatastore) -> String {
    download_submission_select_sql(
        datastore,
        "WHERE password_retry_state IS NOT NULL
             AND EXISTS (SELECT 1 FROM download_identity_states st
                 WHERE st.canonical_download_id = download_submissions.id AND st.reason = {})
             AND EXISTS (SELECT 1 FROM downloads d
                 WHERE d.id = download_submissions.id AND d.terminal_at IS NULL)
             AND EXISTS (SELECT 1 FROM download_client_bindings b
                 WHERE b.download_id = download_submissions.id AND b.ended_at IS NULL
                 AND b.client_config_id = download_submissions.download_client_id
                 AND b.client_type_snapshot = download_submissions.download_client_type
                 AND b.native_item_id = download_submissions.download_client_item_id)",
    )
}

/// Grab intents no client item id was ever stored for, oldest first. The
/// rows without an item id are sought through an index, never by scanning
/// the table.
fn active_unbound_submitted_before_sql(datastore: &StoreDatastore) -> String {
    download_submission_select_sql(
        datastore,
        "WHERE submitted_at < {}
               AND download_client_item_id IS NULL
               AND EXISTS (
                   SELECT 1
                     FROM download_client_bindings binding
                    WHERE binding.download_id = download_submissions.id
                      AND binding.native_item_id IS NULL
                      AND binding.ended_at IS NULL
               )
             ORDER BY submitted_at, id",
    )
    .replacen(
        "SELECT ",
        "SELECT download_submissions.submitted_at AS unconfirmed_submitted_at, ",
        1,
    )
}

/// The submissions with one of `count` client item ids, newest first. The
/// item-id index answers the filter; the order is a sort of the few matches.
fn submissions_for_client_item_ids_sql(datastore: &StoreDatastore, count: usize) -> String {
    download_submission_select_sql(
        datastore,
        &format!(
            "WHERE download_client_item_id IN ({})
             ORDER BY submitted_at DESC, id DESC",
            placeholders(count)
        ),
    )
    .replacen(
        "SELECT ",
        "SELECT download_submissions.submitted_at AS item_lookup_submitted_at, ",
        1,
    )
}

#[async_trait]
impl DownloadSubmissionRepository for DownloadSubmissionStore {
    async fn list_download_stall_records(
        &self,
        download_ids: &[DownloadId],
    ) -> AppResult<std::collections::HashMap<DownloadId, DownloadStallRecord>> {
        let mut records = std::collections::HashMap::new();
        for chunk in download_ids.chunks(DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE) {
            let sql = format!(
                "SELECT id, stalled_seconds, stalled_bytes_done
                   FROM download_submissions
                  WHERE id IN ({}) AND stalled_seconds IS NOT NULL",
                placeholders(chunk.len())
            );
            let args = chunk
                .iter()
                .map(|id| SqlArg::Text(id.to_string()))
                .collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                let id = row.text("id")?;
                let id = DownloadId::parse(&id).ok_or_else(|| {
                    AppError::Repository(format!("invalid canonical download ID {id}"))
                })?;
                if let (Some(stalled_seconds), Some(bytes_done)) = (
                    row.opt_i64("stalled_seconds")?,
                    row.opt_i64("stalled_bytes_done")?,
                ) {
                    records.insert(
                        id,
                        DownloadStallRecord {
                            stalled_seconds,
                            bytes_done,
                        },
                    );
                }
            }
        }
        Ok(records)
    }

    async fn save_download_stall_records(
        &self,
        records: &[(DownloadId, Option<DownloadStallRecord>)],
    ) -> AppResult<()> {
        if records.is_empty() {
            return Ok(());
        }
        let records = records.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "save_download_stall_records", move |tx| {
            let records = records.clone();
            Box::pin(async move {
                for (id, record) in records {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE download_submissions
                                SET stalled_seconds = {}, stalled_bytes_done = {}
                              WHERE id = {}",
                        &[
                            SqlArg::OptI64(record.map(|record| record.stalled_seconds)),
                            SqlArg::OptI64(record.map(|record| record.bytes_done)),
                            SqlArg::Text(id.to_string()),
                        ],
                    )
                    .await?;
                }
                Ok(())
            })
        })
        .await
    }

    async fn claim_password_retry(
        &self,
        claim: &DownloadPasswordRetryClaim,
        password: &str,
    ) -> AppResult<DownloadPasswordRetryClaimOutcome> {
        self.claim_remote_password_retry(claim, password).await
    }

    async fn finish_password_retry(
        &self,
        claim: &DownloadPasswordRetryClaim,
        outcome: &DownloadClientRetryOutcome,
    ) -> AppResult<()> {
        self.finish_remote_password_retry(claim, outcome).await
    }

    async fn password_retry_observation(
        &self,
        id: &DownloadId,
    ) -> AppResult<Option<DownloadPasswordRetryObservation>> {
        self.read_password_retry_observation(id).await
    }

    async fn confirm_password_retry_observation(
        &self,
        observation: &DownloadPasswordRetryObservation,
        state: scryer_domain::DownloadQueueState,
    ) -> AppResult<bool> {
        self.apply_password_retry_observation(observation, state)
            .await
    }

    async fn set_password_candidates(
        &self,
        id: &DownloadId,
        candidates: &scryer_application::DownloadPasswordCandidates,
    ) -> AppResult<()> {
        if candidates.is_empty() {
            return Ok(());
        }
        let key = crate::config_store::current_encryption_key(&self.encryption_key)?;
        let json = scryer_codec::json::to_string(candidates)
            .map_err(|_| AppError::Repository("could not encode download passwords".into()))?;
        let encrypted = crate::config_store::encrypt_optional_value(
            key.as_ref(),
            Some(&json),
            "download passwords",
            true,
        )?;
        let args = vec![SqlArg::OptText(encrypted), SqlArg::Text(id.to_string())];
        SqlRuntime::run_in_transaction(&self.datastore, "set_download_passwords", move |tx| {
            let args = args.clone();
            Box::pin(async move {
                if SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_submissions SET password_candidates = {} WHERE id = {}",
                    &args,
                )
                .await?
                    == 0
                {
                    return Err(AppError::not_found_reason(
                        crate::error_reasons::WorkflowStoreReason::DownloadSubmissionNotFound,
                        "download submission not found",
                    ));
                }
                Ok(())
            })
        })
        .await
    }

    async fn password_candidates(
        &self,
        id: &DownloadId,
    ) -> AppResult<scryer_application::DownloadPasswordCandidates> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT password_candidates FROM download_submissions WHERE id = {}",
            &[SqlArg::Text(id.to_string())],
        )
        .await?;
        let Some(row) = row else {
            return Ok(Default::default());
        };
        let key = crate::config_store::current_encryption_key(&self.encryption_key)?;
        let json = crate::config_store::decrypt_optional_value(
            key.as_ref(),
            row.opt_text("password_candidates")?,
            "download passwords",
            true,
        )?;
        json.map(|json| {
            scryer_codec::json::from_str(&json)
                .map_err(|_| AppError::Repository("could not decode download passwords".into()))
        })
        .transpose()
        .map(Option::unwrap_or_default)
    }

    fn supports_durable_download_cleanup(&self) -> bool {
        true
    }
    async fn has_pending_download_cleanup(&self, id: &DownloadId) -> AppResult<bool> {
        Ok(SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT id FROM downloads WHERE id = {} AND NOT EXISTS (
                SELECT 1 FROM download_cleanup c WHERE c.download_id = downloads.id AND c.status = 'completed')",
            &[SqlArg::Text(id.to_string())],
        ).await?.is_some())
    }
    async fn seed_download_cleanup(&self, limit: usize) -> AppResult<()> {
        self.seed_cleanup(limit).await
    }

    async fn set_download_cleanup_attribution(
        &self,
        id: &DownloadId,
        title_id: &str,
        facet: &str,
    ) -> AppResult<()> {
        let id = id.to_string();
        let title_id = title_id.trim().to_string();
        let facet = facet.trim().to_string();
        if title_id.is_empty() || facet.is_empty() {
            return Err(AppError::validation_refused(
                crate::error_reasons::WorkflowStoreReason::CleanupIdentityRequired,
                "manual cleanup requires title and facet",
            ));
        }
        SqlRuntime::run_in_transaction(&self.datastore, "attribute_download_cleanup", move |tx| {
            let args = vec![
                SqlArg::Text(title_id.clone()),
                SqlArg::Text(facet.clone()),
                SqlArg::Text(id.clone()),
            ];
            Box::pin(async move {
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_submissions SET title_id = {}, facet = {} WHERE id = {}",
                    &args,
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_cleanup SET title_id = {}, facet = {} WHERE download_id = {}",
                    &args,
                )
                .await?;
                // A row abandoned for lacking attribution now has it: reopen it
                // so the manual import's cleanup claim runs instead of finding
                // a settled row. Leases are untouched (only settled rows match).
                let now = Utc::now();
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_cleanup SET status = 'pending', outcome = NULL, last_error = NULL,
                     attempts = 0, next_attempt_at = {}, updated_at = {}
                     WHERE download_id = {} AND status = 'completed' AND outcome = 'cleanup_abandoned'",
                    &[SqlArg::Timestamp(now), SqlArg::Timestamp(now), args[2].clone()],
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn list_due_download_cleanup(
        &self,
        limit: usize,
    ) -> AppResult<Vec<DownloadCleanupRecord>> {
        self.due_cleanup(limit).await
    }

    async fn claim_download_cleanup(&self, id: &DownloadId) -> AppResult<DownloadCleanupClaim> {
        self.claim_cleanup(id).await
    }

    async fn checkpoint_download_cleanup_payload(
        &self,
        id: &DownloadId,
        checkpoint: &str,
    ) -> AppResult<()> {
        self.checkpoint_cleanup(id, checkpoint).await
    }

    async fn finish_download_cleanup(
        &self,
        id: &DownloadId,
        outcome: &str,
        complete: bool,
        retry_seconds: i64,
        history_offset: usize,
        error: Option<&str>,
    ) -> AppResult<()> {
        self.finish_cleanup(id, outcome, complete, retry_seconds, history_offset, error)
            .await
    }

    async fn abandon_title_download_cleanup(&self, ids: &[DownloadId]) -> AppResult<()> {
        let ids = ids.to_vec();
        SqlRuntime::run_in_transaction(&self.datastore, "abandon_title_download_cleanup", move |tx| {
            let ids = ids.clone();
            Box::pin(async move {
                for chunk in ids.chunks(256) {
                    let placeholders = vec!["{}"; chunk.len()].join(", ");
                    let query = format!("UPDATE download_cleanup SET status = 'completed', outcome = 'cleanup_abandoned', last_error = {{}}, history_offset = 0, next_attempt_at = {{}}, lease_until = NULL, updated_at = {{}} WHERE status != 'completed' AND download_id IN ({placeholders})");
                    let now = Utc::now();
                    let mut args = vec![SqlArg::Text("title deleted; the client entry is left for the operator".into()), SqlArg::Timestamp(now), SqlArg::Timestamp(now)];
                    args.extend(chunk.iter().map(|id| SqlArg::Text(id.to_string())));
                    SqlRuntime::execute(SqlExec::Tx(tx), &query, &args).await?;
                }
                Ok(())
            })
        }).await
    }

    async fn find_info_hash_for_title_release(
        &self,
        title_id: &str,
        normalized_release_name: &str,
    ) -> AppResult<Option<String>> {
        // The name comparison happens here rather than in SQL: SQLite's LOWER
        // is ASCII-only while Postgres' lower() is locale-aware, and the
        // blocklist key this feeds is normalized in Rust. Any matching
        // submission serves — one release name is one release is one hash.
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT source_title, info_hash
               FROM download_submissions
              WHERE title_id = {} AND info_hash IS NOT NULL AND source_title IS NOT NULL
              LIMIT 200",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        for row in rows {
            let source_title = row.opt_text("source_title")?;
            if scryer_application::normalize_release_name(source_title.as_deref())
                .is_some_and(|name| name == normalized_release_name)
            {
                return row.opt_text("info_hash");
            }
        }
        Ok(None)
    }

    async fn record_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        run_in_transaction_retrying_unique_violation(
            &self.datastore,
            "record_download_submission",
            move |tx| {
                let submission = submission.clone();
                Box::pin(async move {
                    record_download_submission_tx(tx, &submission).await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn record_ambiguous_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_ambiguous_download_submission",
            move |tx| {
                let submission = submission.clone();
                Box::pin(
                    async move { record_ambiguous_download_submission_tx(tx, &submission).await },
                )
            },
        )
        .await
    }

    async fn record_pending_submission(&self, submission: DownloadSubmission) -> AppResult<()> {
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_pending_download_submission",
            move |tx| {
                let submission = submission.clone();
                Box::pin(
                    async move { record_pending_download_submission_tx(tx, &submission).await },
                )
            },
        )
        .await
    }

    async fn withdraw_pending_submission(&self, download_id: &DownloadId) -> AppResult<()> {
        let download_id = *download_id;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "withdraw_pending_download_submission",
            move |tx| {
                Box::pin(
                    async move { withdraw_pending_download_submission_tx(tx, &download_id).await },
                )
            },
        )
        .await
    }

    async fn record_submission_with_identity(
        &self,
        submission: DownloadSubmission,
        submission_identity: DownloadSubmissionIdentity,
        seed_goals: Option<PersistedSeedGoals>,
    ) -> AppResult<CanonicalDownloadIdentityDisposition> {
        let requested_download_id = submission.download_id;
        let locator = ClientJobLocator::from_submission(&submission);
        let encryption_key = crate::config_store::current_encryption_key(&self.encryption_key)?;
        let submission_sql =
            download_submission_select_sql(&self.datastore, "WHERE id = {} LIMIT 1");
        run_in_transaction_retrying_unique_violation(
            &self.datastore,
            "record_download_submission_with_identity_disposition",
            move |tx| {
                let submission_sql = submission_sql.clone();
                let submission = submission.clone();
                let submission_identity = submission_identity.clone();
                let seed_goals = seed_goals.clone();
                let locator = locator.clone();
                let encryption_key = encryption_key.clone();
                Box::pin(async move {
                    let bound_elsewhere =
                        match active_binding_download_id(SqlExec::Tx(tx), &locator).await? {
                            Some(download_id)
                                if download_id != requested_download_id
                                    && !bound_download_is_terminal_tx(tx, &download_id).await? =>
                            {
                                Some(download_id)
                            }
                            _ => None,
                        };
                    // A job the queue check saw before its grab was recorded
                    // is bound to an observation no submission owns. It is
                    // this grab's job, so the grab is recorded under that id.
                    let claims_observed = match bound_elsewhere.as_ref() {
                        Some(download_id) => {
                            observed_download_is_unclaimed_tx(
                                &submission_sql,
                                tx,
                                download_id,
                                &submission,
                            )
                            .await?
                        }
                        None => false,
                    };
                    if let Some(download_id) = bound_elsewhere
                        && !claims_observed
                    {
                        retain_adopted_passwords_tx(
                            tx,
                            encryption_key.as_ref(),
                            &requested_download_id,
                            &download_id,
                            &submission.title_id,
                        )
                        .await?;
                        // The grab resolved to another download, so the intent
                        // it recorded under its own id describes nothing.
                        withdraw_pending_download_submission_tx(tx, &requested_download_id).await?;
                        return Ok(CanonicalDownloadIdentityDisposition::AdoptedExisting {
                            download_id,
                        });
                    }
                    // The requested id ends with its intent, so an identity
                    // that spells it follows the submission to the claimed id.
                    let submission_identity = match bound_elsewhere {
                        Some(download_id)
                            if submission_identity.download_id.as_deref()
                                == Some(requested_download_id.to_wire().as_str()) =>
                        {
                            DownloadSubmissionIdentity {
                                download_id: Some(download_id.to_wire()),
                            }
                        }
                        _ => submission_identity,
                    };
                    let effective_download_id = record_download_submission_with_identity_tx(
                        tx,
                        &submission,
                        &submission_identity,
                    )
                    .await?
                    .ok_or_else(|| {
                        AppError::Repository(format!(
                            "canonical submission {requested_download_id} was not persisted"
                        ))
                    })?;
                    if (claims_observed || effective_download_id == requested_download_id)
                        && let Some(goals) = seed_goals.as_ref()
                    {
                        SqlRuntime::execute(
                            SqlExec::Tx(tx),
                            "UPDATE download_submissions
                             SET seeding_profile_id = {}, seed_goal_ratio = {},
                                 seed_goal_seconds = {}, seed_never_remove = {},
                                 seed_goal_met_action = {}, seed_post_import_tracking = {},
                                 seed_goal_source = {}, seed_info_hash = {}
                             WHERE id = {}",
                            &[
                                SqlArg::OptText(goals.seeding_profile_id.clone()),
                                SqlArg::OptF64(goals.seed_goal_ratio),
                                SqlArg::OptI64(goals.seed_goal_seconds),
                                SqlArg::OptBool(Some(goals.never_remove)),
                                SqlArg::OptText(
                                    goals
                                        .goal_met_action
                                        .map(|action| action.as_str().to_string()),
                                ),
                                SqlArg::OptText(Some(
                                    goals.post_import_tracking.as_str().to_string(),
                                )),
                                SqlArg::OptText(Some(goals.resolution_source.as_str().to_string())),
                                SqlArg::OptText(normalized_info_hash(goals.info_hash.as_deref())),
                                SqlArg::Text(effective_download_id.to_string()),
                            ],
                        )
                        .await?;
                    }
                    Ok(if effective_download_id == requested_download_id {
                        CanonicalDownloadIdentityDisposition::Requested
                    } else {
                        retain_adopted_passwords_tx(
                            tx,
                            encryption_key.as_ref(),
                            &requested_download_id,
                            &effective_download_id,
                            &submission.title_id,
                        )
                        .await?;
                        withdraw_pending_download_submission_tx(tx, &requested_download_id).await?;
                        if claims_observed {
                            CanonicalDownloadIdentityDisposition::ClaimedObserved {
                                download_id: effective_download_id,
                            }
                        } else {
                            CanonicalDownloadIdentityDisposition::AdoptedExisting {
                                download_id: effective_download_id,
                            }
                        }
                    })
                })
            },
        )
        .await
    }

    async fn record_submission_identity(
        &self,
        identity: &ClientJobLocator,
        submission_identity: &DownloadSubmissionIdentity,
    ) -> AppResult<()> {
        let identity = identity.clone();
        let submission_identity = submission_identity.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_download_submission_identity",
            move |tx| {
                let identity = identity.clone();
                let submission_identity = submission_identity.clone();
                Box::pin(async move {
                    let Some(canonical_download_id) =
                        active_binding_download_id(SqlExec::Tx(tx), &identity).await?
                    else {
                        return Ok(());
                    };
                    record_download_submission_identity_tx(
                        tx,
                        &canonical_download_id,
                        &submission_identity,
                    )
                    .await
                })
            },
        )
        .await
    }

    async fn record_submission_actor_snapshot(
        &self,
        identity: &ClientJobLocator,
        actor: DownloadSubmissionActorSnapshot,
    ) -> AppResult<()> {
        let identity = identity.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_download_submission_actor_snapshot",
            move |tx| {
                let identity = identity.clone();
                let actor = actor.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE download_submissions
                         SET actor_kind = {},
                             actor_user_id = {},
                             actor_display_name = {}
                         WHERE download_client_type = {}
                           AND download_client_item_id = {}
                           AND download_client_id = {}",
                        &[
                            SqlArg::Text(actor.kind.as_str().to_string()),
                            SqlArg::OptText(actor.user_id),
                            SqlArg::Text(actor.display_name),
                            SqlArg::Text(identity.client_type),
                            SqlArg::Text(identity.item_id),
                            SqlArg::Text(normalize_download_client_id(
                                identity.client_id.as_deref(),
                            )),
                        ],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn get_submission_actor_snapshot(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmissionActorSnapshot>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT actor_kind, actor_user_id, actor_display_name
             FROM download_submissions
             WHERE download_client_type = {}
               AND download_client_item_id = {}
               AND download_client_id = {}
             ORDER BY submitted_at DESC, id DESC
             LIMIT 1",
            &[
                SqlArg::Text(identity.client_type.clone()),
                SqlArg::Text(identity.item_id.clone()),
                SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
            ],
        )
        .await?;
        row.map(|row| download_submission_actor_snapshot_from_row(&row))
            .transpose()
            .map(Option::flatten)
    }

    async fn find_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        let sql = download_submission_select_sql(
            &self.datastore,
            "WHERE download_client_type = {} AND download_client_item_id = {} AND download_client_id = {} ORDER BY submitted_at DESC, id DESC LIMIT 1",
        );
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(identity.client_type.clone()),
                SqlArg::Text(identity.item_id.clone()),
                SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
            ],
        )
        .await?;
        row.map(|row| download_submission_from_row(&row))
            .transpose()
    }

    async fn list_by_client_item_id(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<DownloadSubmission>> {
        let sql = download_submission_select_sql(
            &self.datastore,
            "WHERE download_client_type = {} AND download_client_item_id = {} AND download_client_id = {} ORDER BY submitted_at DESC, id DESC LIMIT {}",
        );
        fetch_download_submissions(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(identity.client_type.clone()),
                SqlArg::Text(identity.item_id.clone()),
                SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
                SqlArg::I64(SUBMISSIONS_PER_CLIENT_JOB),
            ],
        )
        .await
    }

    async fn find_by_client_item_id_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmission>> {
        let canonical_download_id = match canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match self.active_binding_download_id(identity).await? {
                Some(canonical_download_id) => canonical_download_id,
                None => return Ok(None),
            },
        };
        self.find_by_canonical_download_id(&canonical_download_id)
            .await
    }

    async fn find_by_canonical_download_id(
        &self,
        download_id: &DownloadId,
    ) -> AppResult<Option<DownloadSubmission>> {
        DownloadSubmissionStore::find_by_canonical_download_id(self, download_id).await
    }

    async fn list_by_download_id(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        let sql = download_submission_select_sql(
            &self.datastore,
            "WHERE download_client_type = {} AND download_client_id = {} AND download_id = {} AND download_client_item_id IS NOT NULL ORDER BY submitted_at DESC, id DESC",
        );
        fetch_download_submissions(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(client_type.trim().to_ascii_lowercase()),
                SqlArg::Text(normalize_download_client_id(client_id)),
                SqlArg::Text(download_id.trim().to_string()),
            ],
        )
        .await
    }

    async fn list_by_download_id_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        _client_id: Option<&str>,
        _client_type: &str,
        _download_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        let Some(canonical_download_id) = canonical_download_id else {
            return Ok(Vec::new());
        };
        Ok(self
            .find_by_canonical_download_id(canonical_download_id)
            .await?
            .into_iter()
            .collect())
    }

    async fn get_submission_identity(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<DownloadSubmissionIdentity>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT download_id
             FROM download_submissions
             WHERE download_client_type = {}
               AND download_client_item_id = {}
               AND download_client_id = {}
             ORDER BY submitted_at DESC, id DESC
             LIMIT 1",
            &[
                SqlArg::Text(identity.client_type.clone()),
                SqlArg::Text(identity.item_id.clone()),
                SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
            ],
        )
        .await?;
        row.map(|row| {
            Ok(DownloadSubmissionIdentity {
                download_id: row.opt_text("download_id")?,
            })
        })
        .transpose()
    }

    async fn record_identity_tracked_state(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
        _tracked_state: &str,
        _reason: Option<&str>,
        _detail: Option<&str>,
    ) -> AppResult<()> {
        Ok(())
    }

    async fn record_identity_tracked_state_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
        tracked_state: &str,
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<()> {
        let canonical_download_id = match canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match source_identity {
                Some(source_identity) => {
                    let Some(canonical_download_id) =
                        self.active_binding_download_id(source_identity).await?
                    else {
                        return Ok(());
                    };
                    canonical_download_id
                }
                None => return Ok(()),
            },
        };
        let canonical_id = canonical_download_id;
        let canonical_download_id = canonical_download_id.to_string();
        let identity = identity.clone();
        let source_identity = source_identity.cloned();
        let tracked_state = tracked_state.to_string();
        let reason = reason.map(str::to_string);
        let detail = detail.map(str::to_string);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "record_download_identity_tracked_state",
            move |tx| {
                let canonical_download_id = canonical_download_id.clone();
                let identity = identity.clone();
                let source_identity = source_identity.clone();
                let tracked_state = tracked_state.clone();
                let reason = reason.clone();
                let detail = detail.clone();
                Box::pin(async move {
                    super::import_store::guard_import_retry_tx(tx, &canonical_download_id).await?;
                    upsert_identity_state_tx(
                        tx,
                        IdentityStateWrite {
                            canonical_download_id: canonical_id,
                            download_id: identity.download_id,
                            source: source_identity.as_ref(),
                            tracked_state: &tracked_state,
                            reason,
                            detail,
                            conflict: IdentityStateConflict::ReplaceIdentity,
                            now: Utc::now(),
                            mirror_submission: false,
                        },
                    )
                    .await?;
                    enqueue_cleanup_tx(tx, &canonical_download_id, &tracked_state).await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn get_identity_tracked_state(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn get_identity_tracked_state_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        _identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let canonical_download_id = match canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match source_identity {
                Some(source_identity) => {
                    let Some(canonical_download_id) =
                        self.active_binding_download_id(source_identity).await?
                    else {
                        return Ok(None);
                    };
                    canonical_download_id
                }
                None => return Ok(None),
            },
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT tracked_state
             FROM download_identity_states
             WHERE canonical_download_id = {}
             ORDER BY updated_at DESC, id DESC
             LIMIT 1",
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        row.map(|row| row.text("tracked_state")).transpose()
    }

    async fn delete_identity_tracked_states_for_downloads(
        &self,
        download_ids: &[DownloadId],
    ) -> AppResult<u32> {
        let mut seen = std::collections::HashSet::with_capacity(download_ids.len());
        let download_ids: Vec<String> = download_ids
            .iter()
            .filter(|download_id| seen.insert(**download_id))
            .map(ToString::to_string)
            .collect();
        if download_ids.is_empty() {
            return Ok(0);
        }
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_download_identity_states_for_downloads",
            move |tx| {
                let download_ids = download_ids.clone();
                Box::pin(async move {
                    let mut deleted = 0u64;
                    for chunk in download_ids.chunks(DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE) {
                        let sql = format!(
                            "DELETE FROM download_identity_states
                             WHERE canonical_download_id IN ({})",
                            placeholders(chunk.len())
                        );
                        let args: Vec<SqlArg> = chunk.iter().cloned().map(SqlArg::Text).collect();
                        deleted += SqlRuntime::execute(SqlExec::Tx(tx), &sql, &args).await?;
                    }
                    Ok(u32::try_from(deleted).unwrap_or(u32::MAX))
                })
            },
        )
        .await
    }

    async fn get_identity_tracked_state_reason(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn get_identity_tracked_state_reason_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        _identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let canonical_download_id = match canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match source_identity {
                Some(source_identity) => {
                    let Some(canonical_download_id) =
                        self.active_binding_download_id(source_identity).await?
                    else {
                        return Ok(None);
                    };
                    canonical_download_id
                }
                None => return Ok(None),
            },
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT reason
             FROM download_identity_states
             WHERE canonical_download_id = {}
             ORDER BY updated_at DESC, id DESC
             LIMIT 1",
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        row.map(|row| row.opt_text("reason"))
            .transpose()
            .map(Option::flatten)
    }

    async fn get_identity_tracked_state_detail(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn get_identity_tracked_state_detail_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        _identity: &DownloadSubmissionIdentity,
        source_identity: Option<&ClientJobLocator>,
    ) -> AppResult<Option<String>> {
        let canonical_download_id = match canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match source_identity {
                Some(source_identity) => {
                    let Some(canonical_download_id) =
                        self.active_binding_download_id(source_identity).await?
                    else {
                        return Ok(None);
                    };
                    canonical_download_id
                }
                None => return Ok(None),
            },
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT detail
             FROM download_identity_states
             WHERE canonical_download_id = {}
             ORDER BY updated_at DESC, id DESC
             LIMIT 1",
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        row.map(|row| row.opt_text("detail"))
            .transpose()
            .map(Option::flatten)
    }

    async fn upsert_identity_tracked_state_returning_previous(
        &self,
        _identity: &DownloadSubmissionIdentity,
        _source_identity: Option<&ClientJobLocator>,
        _tracked_state: &str,
        _preserve_previous: &[&str],
        _reason: Option<&str>,
        _detail: Option<&str>,
    ) -> AppResult<Option<String>> {
        Ok(None)
    }

    async fn transition_client_presence(
        &self,
        transition: &scryer_application::ClientPresenceTransition,
    ) -> AppResult<bool> {
        let transition = transition.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "transition_client_presence", move |tx| {
            let transition = transition.clone();
            Box::pin(async move {
                let id = transition.download_id.to_string();
                super::import_store::guard_import_retry_tx(tx, &id).await?;
                let previous_row = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT tracked_state, reason FROM download_identity_states WHERE canonical_download_id = {} ORDER BY updated_at DESC, id DESC LIMIT 1",
                    &[SqlArg::Text(id.clone())]).await?;
                let previous = previous_row.as_ref().map(|row| row.text("tracked_state")).transpose()?;
                let previous_reason = previous_row.as_ref().map(|row| row.opt_text("reason")).transpose()?.flatten();
                // An `import_pending` row that only counts stalled passes is not
                // an import outcome, so it may still go missing.
                let counts_stalled_passes = transition.state == TrackedDownloadState::Missing
                    && previous.as_deref() == Some("import_pending")
                    && previous_reason.as_deref() == Some(scryer_application::STALLED_IMPORT_PASSES_TRACKED_STATE_REASON);
                // An import-blocked job its client and its files have both let
                // go of has nothing left to import, so it may go missing too.
                let present_state = |state: &str| {
                    matches!(state, "missing" | "downloading")
                        || (transition.release_import_blocked
                            && transition.state == TrackedDownloadState::Missing
                            && state == TrackedDownloadState::ImportBlocked.as_str())
                };
                if previous != transition.expected_state
                    || (previous.as_deref().is_some_and(|state| !present_state(state))
                        && !counts_stalled_passes) {
                    return Ok(false);
                }
                let submission = SqlRuntime::fetch_optional(SqlExec::Tx(tx),
                    "SELECT tracked_state FROM download_submissions WHERE id = {}",
                    &[SqlArg::Text(id.clone())]).await?;
                let Some(submission) = submission else { return Ok(false); };
                if submission.opt_text("tracked_state")?.as_deref()
                    .is_some_and(|state| !present_state(state)) {
                    return Ok(false);
                }
                if !matches!(transition.state, TrackedDownloadState::Missing | TrackedDownloadState::Downloading) {
                    return Err(AppError::Repository("invalid client presence transition".into()));
                }
                let now = Utc::now();
                upsert_identity_state_tx(tx, IdentityStateWrite {
                    canonical_download_id: transition.download_id,
                    download_id: transition.identity.download_id,
                    source: Some(&transition.source),
                    tracked_state: transition.state.as_str(),
                    reason: transition.reason,
                    detail: transition.detail,
                    conflict: IdentityStateConflict::KeepIdentity,
                    now,
                    mirror_submission: true,
                }).await?;
                for change in transition.scopes {
                    SqlRuntime::execute(SqlExec::Tx(tx),
                        "UPDATE wanted_items SET status = {}, grabbed_release = {}, updated_at = {}
                         WHERE id = {} AND status = {} AND COALESCE(grabbed_release, '') = {}",
                        &[SqlArg::Text(change.status.as_str().into()),
                          SqlArg::Text(change.grabbed_release), SqlArg::Timestamp(now), SqlArg::Text(change.previous.id),
                          SqlArg::Text(change.previous.status.as_str().into()),
                          SqlArg::Text(change.previous.grabbed_release.unwrap_or_default())]).await?;
                }
                Ok(true)
            })
        }).await
    }

    async fn upsert_identity_tracked_state_for_download_returning_previous(
        &self,
        target: IdentityTrackedStateTarget<'_>,
        tracked_state: &str,
        preserve_previous: &[&str],
        reason: Option<&str>,
        detail: Option<&str>,
    ) -> AppResult<Option<String>> {
        let canonical_download_id = match target.canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match target.source_identity {
                Some(source_identity) => {
                    let Some(canonical_download_id) =
                        self.active_binding_download_id(source_identity).await?
                    else {
                        return Ok(None);
                    };
                    canonical_download_id
                }
                None => return Ok(None),
            },
        };
        let canonical_id = canonical_download_id;
        let canonical_download_id = canonical_download_id.to_string();
        let identity = target.identity.clone();
        let source_identity = target.source_identity.cloned();
        let tracked_state = tracked_state.to_string();
        let preserve_previous = preserve_previous
            .iter()
            .map(|state| state.to_string())
            .collect::<Vec<_>>();
        let reason = reason.map(str::to_string);
        let detail = detail.map(str::to_string);
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "upsert_download_identity_tracked_state",
            move |tx| {
                let canonical_download_id = canonical_download_id.clone();
                let identity = identity.clone();
                let source_identity = source_identity.clone();
                let tracked_state = tracked_state.clone();
                let preserve_previous = preserve_previous.clone();
                let reason = reason.clone();
                let detail = detail.clone();
                Box::pin(async move {
                    super::import_store::guard_import_retry_tx(tx, &canonical_download_id).await?;
                    let previous = SqlRuntime::fetch_optional(
                        SqlExec::Tx(tx),
                        "SELECT tracked_state
                         FROM download_identity_states
                         WHERE canonical_download_id = {}
                         ORDER BY updated_at DESC, id DESC
                         LIMIT 1",
                        &[SqlArg::Text(canonical_download_id.clone())],
                    )
                    .await?
                    .map(|row| row.text("tracked_state"))
                    .transpose()?;
                    if let Some(previous) = previous.as_deref().filter(|previous| {
                        preserve_previous
                            .iter()
                            .any(|preserved| preserved == previous)
                    }) {
                        // The read and this early return share the transaction,
                        // so a terminal outcome can never be flipped by a
                        // concurrent ignore.
                        return Ok(Some(previous.to_string()));
                    }
                    upsert_identity_state_tx(
                        tx,
                        IdentityStateWrite {
                            canonical_download_id: canonical_id,
                            download_id: identity.download_id,
                            source: source_identity.as_ref(),
                            tracked_state: &tracked_state,
                            reason,
                            detail,
                            conflict: IdentityStateConflict::ReplaceIdentity,
                            now: Utc::now(),
                            mirror_submission: false,
                        },
                    )
                    .await?;
                    enqueue_cleanup_tx(tx, &canonical_download_id, &tracked_state).await?;
                    Ok(previous)
                })
            },
        )
        .await
    }

    async fn list_identity_tracked_states_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, String)>> {
        let chunks = chunk_download_submission_client_items(client_items);
        if chunks.is_empty() {
            return Ok(Vec::new());
        }

        let mut states = Vec::new();
        let mut known_identities = std::collections::HashSet::new();
        let key = |identity: &ClientJobLocator| {
            (
                normalize_download_client_id(identity.client_id.as_deref()),
                identity.client_type.clone(),
                identity.item_id.clone(),
            )
        };
        for chunk in chunks {
            let mut args = Vec::with_capacity(chunk.len() + 2);
            let clauses = client_locator_chunk_predicate(
                chunk.iter(),
                "states.client_type",
                "states.download_client_item_id",
                "states.client_id",
                &mut args,
            );
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &identity_tracked_states_for_client_items_sql(&clauses),
                &args,
            )
            .await?;
            for row in rows {
                states.push((
                    ClientJobLocator::new(
                        row.opt_text("client_id")?.as_deref(),
                        row.text("client_type")?,
                        row.text("download_client_item_id")?,
                    ),
                    row.text("tracked_state")?,
                ));
                known_identities.insert(key(&states.last().expect("just appended state").0));
            }

            // Submissions that pre-date identity states (or whose state row
            // was never written) still carry a legacy `tracked_state` on the
            // submission itself. Without it a settled legacy job reads as
            // "never tracked" and freezes its scope while absent.
            let missing: Vec<&ClientJobLocator> = chunk
                .iter()
                .filter(|identity| !known_identities.contains(&key(identity)))
                .collect();
            if missing.is_empty() {
                continue;
            }
            let mut args = Vec::with_capacity(missing.len() + 2);
            let clauses = client_locator_chunk_predicate(
                missing.iter().copied(),
                "download_client_type",
                "download_client_item_id",
                "download_client_id",
                &mut args,
            );
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &legacy_submission_tracked_states_sql(&clauses),
                &args,
            )
            .await?;
            for row in rows {
                states.push((
                    ClientJobLocator::new(
                        row.opt_text("download_client_id")?.as_deref(),
                        row.text("download_client_type")?,
                        row.text("download_client_item_id")?,
                    ),
                    row.text("tracked_state")?,
                ));
                known_identities.insert(key(&states.last().expect("just appended state").0));
            }
        }
        Ok(states)
    }

    async fn list_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<DownloadSubmission>> {
        let chunks = chunk_download_submission_client_items(client_items);
        if chunks.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for chunk in chunks {
            let mut args = Vec::with_capacity(chunk.len() * 3);
            let clauses = chunk
                .iter()
                .map(|identity| {
                    args.push(SqlArg::Text(identity.client_type.clone()));
                    args.push(SqlArg::Text(identity.item_id.clone()));
                    args.push(SqlArg::Text(normalize_download_client_id(
                        identity.client_id.as_deref(),
                    )));
                    "(download_client_type = {} AND download_client_item_id = {} AND download_client_id = {})"
                })
                .collect::<Vec<_>>()
                .join(" OR ");
            let sql = download_submission_select_sql(
                &self.datastore,
                &format!(
                    "JOIN (
                         SELECT id AS submission_id,
                                ROW_NUMBER() OVER (
                                    PARTITION BY download_client_id,
                                                 download_client_type,
                                                 download_client_item_id
                                    ORDER BY submitted_at DESC, id DESC
                                ) AS row_number
                         FROM download_submissions
                         WHERE {clauses}
                     ) ranked ON ranked.submission_id = download_submissions.id
                     WHERE ranked.row_number = 1"
                ),
            );
            out.extend(fetch_download_submissions(self.datastore.read_exec(), &sql, &args).await?);
        }
        Ok(out)
    }

    async fn list_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadSubmission>> {
        let sql = download_submission_select_sql(
            &self.datastore,
            "WHERE title_id = {} AND download_client_item_id IS NOT NULL",
        );
        fetch_download_submissions(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(title_id.to_string())],
        )
        .await
    }

    async fn list_for_titles(&self, title_ids: &[String]) -> AppResult<Vec<DownloadSubmission>> {
        let mut out = Vec::new();
        for chunk in title_ids.chunks(DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE) {
            let sql = download_submission_select_sql(
                &self.datastore,
                &format!(
                    "WHERE title_id IN ({}) AND download_client_item_id IS NOT NULL",
                    placeholders(chunk.len())
                ),
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            out.extend(fetch_download_submissions(self.datastore.read_exec(), &sql, &args).await?);
        }
        Ok(out)
    }

    async fn list_for_client_item_ids(
        &self,
        item_ids: &[String],
    ) -> AppResult<Vec<DownloadSubmission>> {
        // Distinct ids in byte order, so the statements and the rows they
        // return are the same however the caller listed them.
        let item_ids = item_ids.iter().collect::<std::collections::BTreeSet<_>>();
        let item_ids = item_ids.into_iter().cloned().collect::<Vec<_>>();
        let mut found = Vec::new();
        let mut statements = 0usize;
        for chunk in item_ids.chunks(DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE) {
            statements += 1;
            let sql = submissions_for_client_item_ids_sql(&self.datastore, chunk.len());
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            for row in SqlRuntime::fetch_all(self.datastore.read_exec(), &sql, &args).await? {
                found.push((
                    lenient_timestamp(&row, "item_lookup_submitted_at")?,
                    download_submission_from_row(&row)?,
                ));
            }
        }
        // One statement already answers newest first. Several each answer in
        // that order for their own ids, so their rows are merged into it.
        if statements > 1 {
            found.sort_by(|(left_at, left), (right_at, right)| {
                right_at.cmp(left_at).then_with(|| {
                    right
                        .download_id
                        .to_string()
                        .cmp(&left.download_id.to_string())
                })
            });
        }
        Ok(found
            .into_iter()
            .map(|(_, submission)| submission)
            .collect())
    }

    async fn list_password_retry_recovery_submissions(&self) -> AppResult<Vec<DownloadSubmission>> {
        let sql = password_retry_recovery_submissions_sql(&self.datastore);
        fetch_download_submissions(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(
                scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into(),
            )],
        )
        .await
    }

    async fn list_client_ids_with_live_downloads(&self) -> AppResult<Vec<String>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT DISTINCT client_config_id
             FROM download_client_bindings
             WHERE ended_at IS NULL
               AND client_config_id IS NOT NULL
               AND TRIM(client_config_id) <> ''",
            &[],
        )
        .await?;
        rows.iter()
            .map(|row| row.text("client_config_id"))
            .collect::<AppResult<Vec<_>>>()
    }

    async fn list_active_unbound_for_title(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<DownloadSubmission>> {
        let sql = download_submission_select_sql(
            &self.datastore,
            "WHERE title_id = {}
               AND download_client_item_id IS NULL
               AND EXISTS (
                   SELECT 1
                     FROM download_client_bindings binding
                    WHERE binding.download_id = download_submissions.id
                      AND binding.native_item_id IS NULL
                      AND binding.ended_at IS NULL
               )
             ORDER BY submitted_at, id",
        );
        fetch_download_submissions(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Text(title_id.to_string())],
        )
        .await
    }

    async fn list_active_unbound_for_titles(
        &self,
        title_ids: &[String],
    ) -> AppResult<Vec<DownloadSubmission>> {
        let mut out = Vec::new();
        for chunk in title_ids.chunks(DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE) {
            let sql = download_submission_select_sql(
                &self.datastore,
                &format!(
                    "WHERE title_id IN ({})
                       AND download_client_item_id IS NULL
                       AND EXISTS (
                           SELECT 1
                             FROM download_client_bindings binding
                            WHERE binding.download_id = download_submissions.id
                              AND binding.native_item_id IS NULL
                              AND binding.ended_at IS NULL
                       )
                     ORDER BY title_id, submitted_at, id",
                    placeholders(chunk.len())
                ),
            );
            let args = chunk.iter().cloned().map(SqlArg::Text).collect::<Vec<_>>();
            out.extend(fetch_download_submissions(self.datastore.read_exec(), &sql, &args).await?);
        }
        Ok(out)
    }

    async fn list_active_unbound_submitted_before(
        &self,
        submitted_before: chrono::DateTime<Utc>,
    ) -> AppResult<Vec<scryer_application::UnconfirmedDownloadSubmission>> {
        // The release path needs each intent's submission time to judge
        // whether a client's bounded history window reaches back to it.
        let sql = active_unbound_submitted_before_sql(&self.datastore);
        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[SqlArg::Timestamp(submitted_before)],
        )
        .await?
        .into_iter()
        .map(|row| {
            Ok(scryer_application::UnconfirmedDownloadSubmission {
                submission: download_submission_from_row(&row)?,
                submitted_at: lenient_timestamp(&row, "unconfirmed_submitted_at")?,
            })
        })
        .collect()
    }

    async fn release_unconfirmed_submission(&self, download_id: &DownloadId) -> AppResult<bool> {
        let download_id = *download_id;
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "release_unconfirmed_download_submission",
            move |tx| {
                Box::pin(async move {
                    let ended_at = Utc::now();
                    // Only an intent no client job has bound may be released;
                    // the observer binding it first keeps the download live.
                    let ended = SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE download_client_bindings
                         SET ended_at = {}
                         WHERE download_id = {}
                           AND native_item_id IS NULL
                           AND ended_at IS NULL",
                        &[
                            SqlArg::Timestamp(ended_at),
                            SqlArg::Text(download_id.to_string()),
                        ],
                    )
                    .await?;
                    if ended == 0 {
                        return Ok(false);
                    }
                    // Same exit as `end_binding_tx`: an ended download is over.
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "UPDATE downloads
                         SET terminal_at = {}
                         WHERE id = {}
                           AND terminal_at IS NULL",
                        &[
                            SqlArg::Timestamp(ended_at),
                            SqlArg::Text(download_id.to_string()),
                        ],
                    )
                    .await?;
                    Ok(true)
                })
            },
        )
        .await
    }

    async fn find_by_title_and_request_signature(
        &self,
        title_id: &str,
        request_signature: &str,
        purpose: scryer_application::DownloadSubmissionPurpose,
        scope: &scryer_application::SubmissionScope,
    ) -> AppResult<Option<DownloadSubmission>> {
        let recent_cutoff = Utc::now() - chrono::Duration::seconds(30);
        let sql = download_submission_select_sql(
            &self.datastore,
            "WHERE title_id = {} AND request_signature = {} AND purpose = {} AND download_client_item_id IS NOT NULL AND COALESCE(tracked_state, '') = '' AND submitted_at >= {} ORDER BY submitted_at DESC, id DESC",
        );
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(title_id.to_string()),
                SqlArg::Text(request_signature.to_string()),
                SqlArg::Text(purpose.as_str().to_string()),
                SqlArg::Timestamp(recent_cutoff),
            ],
        )
        .await?;
        for row in rows {
            let submission = download_submission_from_row(&row)?;
            if &submission.scope == scope {
                return Ok(Some(submission));
            }
        }
        Ok(None)
    }

    async fn delete_for_title(&self, title_id: &str) -> AppResult<()> {
        let title_id = title_id.to_string();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_download_submissions_for_title",
            move |tx| {
                let title_id = title_id.clone();
                Box::pin(async move {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM download_submission_episode_links
                         WHERE download_id IN (
                             SELECT id
                               FROM download_submissions
                              WHERE title_id = {}
                         )",
                        &[SqlArg::Text(title_id.clone())],
                    )
                    .await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM download_submissions WHERE title_id = {}",
                        &[SqlArg::Text(title_id)],
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_title_download_references(
        &self,
        title_id: &str,
    ) -> AppResult<Vec<DownloadTitleReferences>> {
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT id, episode_id, collection_id, series_movie_link_id
               FROM download_submissions
              WHERE title_id = {}
              ORDER BY id",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        let links = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            "SELECT link.download_id, link.episode_id
               FROM download_submission_episode_links link
               JOIN download_submissions submission ON submission.id = link.download_id
              WHERE submission.title_id = {}
              ORDER BY link.download_id, link.episode_id",
            &[SqlArg::Text(title_id.to_string())],
        )
        .await?;
        let mut episode_sets: std::collections::HashMap<String, Vec<String>> =
            std::collections::HashMap::new();
        for link in &links {
            let Some(episode_id) = opt_text_lenient(link, "episode_id")? else {
                continue;
            };
            episode_sets
                .entry(link.text("download_id")?)
                .or_default()
                .push(episode_id);
        }
        rows.iter()
            .map(|row| {
                let id = row.text("id")?;
                let download_id = DownloadId::parse(&id).ok_or_else(|| {
                    AppError::Repository(format!(
                        "invalid canonical download id {id:?} in download submission"
                    ))
                })?;
                let mut episode_set_ids = episode_sets.remove(&id).unwrap_or_default();
                episode_set_ids.sort();
                episode_set_ids.dedup();
                Ok(DownloadTitleReferences {
                    download_id,
                    episode_id: opt_text_lenient(row, "episode_id")?,
                    collection_id: opt_text_lenient(row, "collection_id")?,
                    series_movie_link_id: opt_text_lenient(row, "series_movie_link_id")?,
                    episode_set_ids,
                })
            })
            .collect()
    }

    async fn reassign_download_to_title(
        &self,
        reassignment: &DownloadTitleReassignment,
    ) -> AppResult<bool> {
        let reassignment = reassignment.clone();
        SqlRuntime::run_in_transaction(&self.datastore, "reassign_download_to_title", move |tx| {
            let reassignment = reassignment.clone();
            Box::pin(async move {
                let download_id = reassignment.references.download_id.to_string();
                let moved = SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_submissions
                            SET title_id = {}, facet = {}, episode_id = {},
                                collection_id = {}, series_movie_link_id = {}
                          WHERE id = {} AND title_id = {}",
                    &[
                        SqlArg::Text(reassignment.destination_title_id.clone()),
                        SqlArg::Text(reassignment.destination_facet.clone()),
                        SqlArg::OptText(reassignment.references.episode_id.clone()),
                        SqlArg::OptText(reassignment.references.collection_id.clone()),
                        SqlArg::OptText(reassignment.references.series_movie_link_id.clone()),
                        SqlArg::Text(download_id.clone()),
                        SqlArg::Text(reassignment.source_title_id.clone()),
                    ],
                )
                .await?;
                if moved == 0 {
                    return Ok(false);
                }
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM download_submission_episode_links WHERE download_id = {}",
                    &[SqlArg::Text(download_id.clone())],
                )
                .await?;
                for episode_id in &reassignment.references.episode_set_ids {
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO download_submission_episode_links (download_id, episode_id)
                             VALUES ({}, {})",
                        &[
                            SqlArg::Text(download_id.clone()),
                            SqlArg::Text(episode_id.clone()),
                        ],
                    )
                    .await?;
                }
                // Only the row this title's download owns: a cleanup row
                // attributed to any other title is not the merge's to move.
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "UPDATE download_cleanup
                            SET title_id = {}, facet = {}, updated_at = {}
                          WHERE download_id = {} AND title_id = {}",
                    &[
                        SqlArg::Text(reassignment.destination_title_id.clone()),
                        SqlArg::Text(reassignment.destination_facet.clone()),
                        SqlArg::Timestamp(Utc::now()),
                        SqlArg::Text(download_id),
                        SqlArg::Text(reassignment.source_title_id.clone()),
                    ],
                )
                .await?;
                Ok(true)
            })
        })
        .await
    }

    async fn delete_by_download_id(&self, download_id: &DownloadId) -> AppResult<()> {
        let id = *download_id;
        SqlRuntime::run_in_transaction(&self.datastore, "delete_canonical_submission", move |tx| {
            Box::pin(async move {
                // Explicit queue removal cancels local ownership even when a
                // password retry remains fenced. Unlike automatic retirement,
                // this operator action must recover an abandoned retry; the
                // terminal binding prevents late observations from reviving it.
                end_binding_tx(tx, &id).await?;
                let args = [SqlArg::Text(id.to_string())];
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM download_submission_episode_links WHERE download_id = {}",
                    &args,
                )
                .await?;
                SqlRuntime::execute(
                    SqlExec::Tx(tx),
                    "DELETE FROM download_submissions WHERE id = {}",
                    &args,
                )
                .await?;
                Ok(())
            })
        })
        .await
    }

    async fn delete_by_client_item_id(&self, identity: &ClientJobLocator) -> AppResult<()> {
        let identity = identity.clone();
        SqlRuntime::run_in_transaction(
            &self.datastore,
            "delete_download_submission_by_client_item_id",
            move |tx| {
                let identity = identity.clone();
                Box::pin(async move {
                    if let Some(download_id) =
                        active_binding_download_id(SqlExec::Tx(tx), &identity).await?
                    {
                        end_binding_tx(tx, &download_id).await?;
                    }
                    let normalized_client_id =
                        normalize_download_client_id(identity.client_id.as_deref());
                    let args = [
                        SqlArg::Text(normalized_client_id.clone()),
                        SqlArg::Text(identity.client_type.clone()),
                        SqlArg::Text(identity.item_id.clone()),
                    ];
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM download_submission_episode_links
                         WHERE download_id IN (
                             SELECT id
                               FROM download_submissions
                              WHERE download_client_id = {}
                                AND download_client_type = {}
                                AND download_client_item_id = {}
                         )",
                        &args,
                    )
                    .await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "DELETE FROM download_submissions
                         WHERE download_client_id = {}
                           AND download_client_type = {}
                           AND download_client_item_id = {}",
                        &args,
                    )
                    .await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_terminal_download_history_rows(
        &self,
        limit: usize,
    ) -> AppResult<Vec<TerminalDownloadHistoryRow>> {
        if limit == 0 {
            return Ok(Vec::new());
        }

        SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            TERMINAL_DOWNLOAD_HISTORY_SQL.as_str(),
            &[SqlArg::I64(limit as i64)],
        )
        .await?
        .into_iter()
        .map(|row| terminal_download_history_row_from_row(&row))
        .collect()
    }

    async fn update_tracked_state(
        &self,
        identity: &ClientJobLocator,
        tracked_state: &str,
    ) -> AppResult<()> {
        let identity = identity.clone();
        let tracked_state = tracked_state.to_string();
        // Only a job starting over (a non-terminal state) can be a re-add under
        // a finished job's native id; a terminal state settles the tracked job.
        let claim = if TrackedDownloadState::from_str_opt(&tracked_state)
            .is_some_and(TrackedDownloadState::is_terminal)
        {
            BindingClaim::ObservedOutcome
        } else {
            BindingClaim::Observation(None)
        };
        run_in_transaction_retrying_unique_violation(
            &self.datastore,
            "update_tracked_state",
            move |tx| {
                let identity = identity.clone();
                let tracked_state = tracked_state.clone();
                Box::pin(async move {
                    let canonical_download_id =
                        claim_or_create_binding_download_id_tx(tx, &identity, claim).await?;
                    super::import_store::guard_import_retry_tx(tx, &canonical_download_id.to_string()).await?;
                    SqlRuntime::execute(
                        SqlExec::Tx(tx),
                        "INSERT INTO download_submissions
                         (id, title_id, facet, download_client_id, download_client_type, download_client_item_id, source_hint, source_kind, source_title, request_signature, purpose, episode_id, collection_id, tracked_state, tracked_state_at)
                         VALUES ({}, '', '', {}, {}, {}, NULL, NULL, NULL, NULL, 'standard', NULL, NULL, {}, {})
                         ON CONFLICT(id) DO UPDATE
                         SET tracked_state = excluded.tracked_state,
                             tracked_state_at = excluded.tracked_state_at",
                        &[
                            SqlArg::Text(canonical_download_id.to_string()),
                            SqlArg::Text(normalize_download_client_id(
                                identity.client_id.as_deref(),
                            )),
                            SqlArg::Text(identity.client_type.clone()),
                            SqlArg::Text(identity.item_id.clone()),
                            SqlArg::Text(tracked_state.clone()),
                            SqlArg::Timestamp(Utc::now()),
                        ],
                    )
                    .await?;
                    enqueue_cleanup_tx(tx, &canonical_download_id.to_string(), &tracked_state).await?;
                    Ok(())
                })
            },
        )
        .await
    }

    async fn list_import_blocked_submissions(
        &self,
        after: Option<&DownloadId>,
        limit: usize,
    ) -> AppResult<Vec<ImportBlockedSubmission>> {
        if limit == 0 {
            return Ok(Vec::new());
        }
        // Served by idx_download_submissions_import_blocked; the folder comes
        // from the latest import request, through idx_imports_canonical_download_id.
        let output_dir = json_extract(
            &self.datastore,
            "imports.payload_json",
            "completed",
            "dest_dir",
        );
        let sql = format!(
            "SELECT s.id, s.download_client_id, s.download_client_type,
                    s.download_client_item_id,
                    (SELECT {output_dir} FROM imports
                     WHERE imports.canonical_download_id = s.id
                     ORDER BY imports.created_at DESC, imports.id DESC
                     LIMIT 1) AS output_dir
             FROM download_submissions s
             WHERE s.tracked_state = 'import_blocked' AND s.id > {{}}
             ORDER BY s.id
             LIMIT {{}}"
        );
        let rows = SqlRuntime::fetch_all(
            self.datastore.read_exec(),
            &sql,
            &[
                SqlArg::Text(after.map(ToString::to_string).unwrap_or_default()),
                SqlArg::I64(limit as i64),
            ],
        )
        .await?;
        let mut submissions = Vec::with_capacity(rows.len());
        for row in rows {
            let raw_id = row.text("id")?;
            let Some(download_id) = DownloadId::parse(&raw_id) else {
                continue;
            };
            let Some(item_id) = blank_to_none(row.opt_text("download_client_item_id")?) else {
                continue;
            };
            let client_id = row.text("download_client_id")?;
            submissions.push(ImportBlockedSubmission {
                download_id,
                source: ClientJobLocator::new(
                    Some(client_id.as_str()),
                    &row.text("download_client_type")?,
                    &item_id,
                ),
                output_dir: blank_to_none(row.opt_text("output_dir")?),
            });
        }
        Ok(submissions)
    }

    async fn get_tracked_state(&self, identity: &ClientJobLocator) -> AppResult<Option<String>> {
        let Some(canonical_download_id) = self.active_binding_download_id(identity).await? else {
            return Ok(None);
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            "SELECT tracked_state FROM download_submissions
             WHERE id = {}
             LIMIT 1",
            &[SqlArg::Text(canonical_download_id.to_string())],
        )
        .await?;
        row.map(|row| row.opt_text("tracked_state"))
            .transpose()
            .map(Option::flatten)
    }

    async fn record_grabbed_file_names(
        &self,
        canonical_download_id: &DownloadId,
        names: &[GrabbedFileName],
    ) -> AppResult<()> {
        if names.is_empty() {
            return Ok(());
        }
        let json = scryer_codec::json::to_string(names).map_err(|error| {
            AppError::Repository(format!("failed to encode grabbed file names: {error}"))
        })?;
        SqlRuntime::execute_write(
            &self.datastore,
            "record_grabbed_file_names",
            "UPDATE download_submissions SET grabbed_file_names_json = {} WHERE id = {}",
            vec![
                SqlArg::Text(json),
                SqlArg::Text(canonical_download_id.to_string()),
            ],
        )
        .await?;
        Ok(())
    }

    async fn grabbed_file_names(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Vec<GrabbedFileName>> {
        let row = match self.active_binding_download_id(identity).await? {
            Some(canonical_download_id) => SqlRuntime::fetch_optional(
                self.datastore.read_exec(),
                "SELECT grabbed_file_names_json FROM download_submissions WHERE id = {} LIMIT 1",
                &[SqlArg::Text(canonical_download_id.to_string())],
            )
            .await?,
            None => {
                SqlRuntime::fetch_optional(
                    self.datastore.read_exec(),
                    "SELECT grabbed_file_names_json
                     FROM download_submissions
                     WHERE download_client_type = {}
                       AND download_client_item_id = {}
                       AND download_client_id = {}
                     LIMIT 1",
                    &[
                        SqlArg::Text(identity.client_type.clone()),
                        SqlArg::Text(identity.item_id.clone()),
                        SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
                    ],
                )
                .await?
            }
        };
        let Some(json) = row
            .map(|row| row.opt_text("grabbed_file_names_json"))
            .transpose()?
            .flatten()
        else {
            return Ok(Vec::new());
        };
        // A record that does not decode is a lost hint, not a failed import.
        Ok(scryer_codec::json::from_str(&json).unwrap_or_default())
    }

    async fn get_seed_goals(
        &self,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SEED_GOAL_COLUMNS}
                 FROM download_submissions
                 WHERE download_client_type = {{}}
                   AND download_client_item_id = {{}}
                   AND download_client_id = {{}}
                 LIMIT 1"
            ),
            &[
                SqlArg::Text(identity.client_type.clone()),
                SqlArg::Text(identity.item_id.clone()),
                SqlArg::Text(normalize_download_client_id(identity.client_id.as_deref())),
            ],
        )
        .await?;
        row.map(|row| seed_goals_from_row(&row))
            .transpose()
            .map(Option::flatten)
    }

    async fn get_seed_goals_for_download(
        &self,
        canonical_download_id: Option<&DownloadId>,
        identity: &ClientJobLocator,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        let canonical_download_id = match canonical_download_id {
            Some(canonical_download_id) => *canonical_download_id,
            None => match self.active_binding_download_id(identity).await? {
                Some(canonical_download_id) => canonical_download_id,
                None => return Ok(None),
            },
        };
        self.get_seed_goals_by_canonical_download_id(&canonical_download_id)
            .await
    }

    async fn list_seed_goals_for_client_items(
        &self,
        client_items: &[ClientJobLocator],
    ) -> AppResult<Vec<(ClientJobLocator, PersistedSeedGoals)>> {
        let chunks = chunk_download_submission_client_items(client_items);
        if chunks.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = Vec::new();
        for chunk in chunks {
            let mut args = Vec::with_capacity(chunk.len() * 3);
            let clauses = chunk
                .iter()
                .map(|identity| {
                    args.push(SqlArg::Text(identity.client_type.clone()));
                    args.push(SqlArg::Text(identity.item_id.clone()));
                    args.push(SqlArg::Text(normalize_download_client_id(
                        identity.client_id.as_deref(),
                    )));
                    "(download_client_type = {} AND download_client_item_id = {} AND download_client_id = {})"
                })
                .collect::<Vec<_>>()
                .join(" OR ");
            let rows = SqlRuntime::fetch_all(
                self.datastore.read_exec(),
                &format!(
                    "WITH ranked AS (
                         SELECT download_client_id, download_client_type,
                                download_client_item_id, {SEED_GOAL_COLUMNS},
                                ROW_NUMBER() OVER (
                                    PARTITION BY download_client_id,
                                                 download_client_type,
                                                 download_client_item_id
                                    ORDER BY submitted_at DESC, id DESC
                                ) AS row_number
                         FROM download_submissions
                         WHERE {clauses}
                     )
                     SELECT download_client_id, download_client_type, download_client_item_id,
                            {SEED_GOAL_COLUMNS}
                     FROM ranked
                     WHERE row_number = 1"
                ),
                &args,
            )
            .await?;
            for row in rows {
                let Some(goals) = seed_goals_from_row(&row)? else {
                    continue;
                };
                let client_id = row.opt_text("download_client_id")?;
                out.push((
                    ClientJobLocator::new(
                        client_id.as_deref(),
                        &row.text("download_client_type")?,
                        &row.text("download_client_item_id")?,
                    ),
                    goals,
                ));
            }
        }
        Ok(out)
    }

    async fn find_seed_goals_by_info_hash(
        &self,
        info_hash: &str,
    ) -> AppResult<Option<PersistedSeedGoals>> {
        let Some(info_hash) = normalized_info_hash(Some(info_hash)) else {
            return Ok(None);
        };
        let row = SqlRuntime::fetch_optional(
            self.datastore.read_exec(),
            &format!(
                "SELECT {SEED_GOAL_COLUMNS}
                 FROM download_submissions
                 WHERE seed_info_hash = {{}}
                 ORDER BY submitted_at DESC
                 LIMIT 1"
            ),
            &[SqlArg::Text(info_hash)],
        )
        .await?;
        row.map(|row| seed_goals_from_row(&row))
            .transpose()
            .map(Option::flatten)
    }
}

const SEED_GOAL_COLUMNS: &str = "seeding_profile_id, seed_goal_ratio, seed_goal_seconds, \
     seed_never_remove, seed_goal_met_action, seed_post_import_tracking, seed_goal_source, \
     seed_info_hash";

/// Info hashes are compared case-insensitively across clients; store and look
/// them up in one canonical form.
fn normalized_info_hash(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(|value| value.to_ascii_lowercase())
}

/// `None` when the row predates any seeding resolution (or the grab resolved to
/// no profile at all), so callers can tell "not evaluated" from "evaluated to
/// nothing".
fn seed_goals_from_row(row: &SqlRow) -> AppResult<Option<PersistedSeedGoals>> {
    let Some(source) = row
        .opt_text("seed_goal_source")?
        .as_deref()
        .and_then(SeedGoalResolutionSource::parse)
    else {
        return Ok(None);
    };
    if source == SeedGoalResolutionSource::None {
        return Ok(None);
    }
    Ok(Some(PersistedSeedGoals {
        seeding_profile_id: row.opt_text("seeding_profile_id")?,
        seed_goal_ratio: row.opt_f64("seed_goal_ratio")?,
        seed_goal_seconds: row.opt_i64("seed_goal_seconds")?,
        never_remove: row.opt_bool("seed_never_remove")?.unwrap_or(false),
        goal_met_action: row
            .opt_text("seed_goal_met_action")?
            .as_deref()
            .and_then(scryer_domain::SeedGoalMetAction::parse),
        // Absent (rows written before migration 0166) or unparseable reads as
        // `Park`: Scryer keeps managing the torrent, which is the direction
        // that cannot lose a seeding obligation.
        post_import_tracking: row
            .opt_text("seed_post_import_tracking")?
            .as_deref()
            .and_then(scryer_domain::PostImportTracking::parse)
            .unwrap_or_default(),
        resolution_source: source,
        info_hash: row.opt_text("seed_info_hash")?,
    }))
}

#[cfg(test)]
mod password_reason_tests {
    use super::PasswordReason;

    /// The stored password reasons, byte for byte, each read back as itself;
    /// any other reason is none of them.
    #[test]
    fn password_reason_codes_are_the_stored_names_and_read_back() {
        for (reason, code) in [
            (PasswordReason::Retry, "download_password_retry"),
            (PasswordReason::Required, "archive_password_required"),
            (PasswordReason::Ambiguous, "archive_password_or_corruption"),
        ] {
            assert_eq!(reason.code(), code);
            assert_eq!(PasswordReason::parse(code), Some(reason));
        }
        for other in [
            "",
            "import_retry",
            "ARCHIVE_PASSWORD_REQUIRED",
            "archive_password",
        ] {
            assert_eq!(PasswordReason::parse(other), None, "{other:?}");
        }
    }
}

#[cfg(test)]
mod seed_goal_tests {
    use std::assert_matches;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    use scryer_application::{DownloadSubmissionPurpose, SubmissionScope};
    use sqlx::sqlite::SqlitePoolOptions;

    use super::*;
    use crate::workflow::stores::writer_transaction_recorder::WriterTransactionRecorder;

    async fn store() -> DownloadSubmissionStore {
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect("sqlite::memory:")
            .await
            .expect("in-memory sqlite should open");
        sqlx::query(
            "CREATE TABLE download_submissions (
                 id TEXT PRIMARY KEY,
                 title_id TEXT NOT NULL,
                 facet TEXT NOT NULL,
                 download_client_id TEXT NOT NULL DEFAULT '',
                 download_client_type TEXT NOT NULL,
                 download_client_item_id TEXT,
                 source_title TEXT,
                 info_hash TEXT,
                 release_size_bytes INTEGER,
                 release_listing_json TEXT,
                 password_candidates TEXT,
                 password_retry_state TEXT,
                 submitted_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now')),
                 collection_id TEXT,
                 tracked_state TEXT,
                 tracked_state_at TEXT,
                 source_hint TEXT,
                 source_provider_id TEXT,
                 source_provider_name TEXT,
                 source_kind TEXT,
                 request_signature TEXT,
                 episode_id TEXT,
                 download_id TEXT,
                 purpose TEXT NOT NULL DEFAULT 'standard',
                 series_movie_link_id TEXT,
                 profile_slot TEXT NOT NULL DEFAULT '',
                 actor_kind TEXT,
                 actor_user_id TEXT,
                 actor_display_name TEXT
             )",
        )
        .execute(&pool)
        .await
        .expect("submission table should be created");
        sqlx::query(
            "CREATE TABLE download_submission_episode_links (
                 download_id TEXT NOT NULL,
                 episode_id TEXT NOT NULL,
                 PRIMARY KEY (download_id, episode_id)
             )",
        )
        .execute(&pool)
        .await
        .expect("episode link table should be created");
        sqlx::query(
            "CREATE TABLE download_clients (
                 id TEXT PRIMARY KEY,
                 name TEXT NOT NULL,
                 client_type TEXT NOT NULL DEFAULT 'qbittorrent'
             );
             CREATE TABLE downloads (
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
             CREATE TABLE download_identity_states (
                 id TEXT PRIMARY KEY,
                 identity_key TEXT NOT NULL UNIQUE,
                 canonical_download_id TEXT,
                 download_id TEXT,
                 client_id TEXT,
                 client_type TEXT,
                 download_client_item_id TEXT,
                 tracked_state TEXT NOT NULL,
                 reason TEXT,
                 detail TEXT,
                 created_at TEXT NOT NULL,
                 updated_at TEXT NOT NULL
             );
             CREATE TABLE download_import_artifacts (
                 id TEXT PRIMARY KEY,
                 canonical_download_id TEXT
             );
             CREATE TABLE download_queue_commands (
                 id TEXT PRIMARY KEY,
                 canonical_download_id TEXT
             );
             CREATE TABLE imports (
                 id TEXT PRIMARY KEY,
                 source_client_id TEXT,
                 source_system TEXT NOT NULL DEFAULT '',
                 source_ref TEXT NOT NULL DEFAULT '',
                 canonical_download_id TEXT,
                 import_type TEXT NOT NULL DEFAULT 'movie_download',
                 payload_json TEXT NOT NULL DEFAULT '{}',
                 status TEXT NOT NULL DEFAULT 'completed'
             )",
        )
        .execute(&pool)
        .await
        .expect("canonical download fixture tables should be created");
        for statement in include_str!(
            "../../../../scryer/src/db/migrations/0164_download_submission_seed_goals.sql"
        )
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty())
        {
            sqlx::query(statement)
                .execute(&pool)
                .await
                .expect("seed goal migration should apply");
        }
        // 0166 also touches `seeding_profiles`, which this fixture does not
        // create; apply only its download-submission statements.
        for statement in include_str!(
            "../../../../scryer/src/db/migrations/0166_seeding_profile_post_import_tracking.sql"
        )
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty() && statement.contains("download_submissions"))
        {
            sqlx::query(statement)
                .execute(&pool)
                .await
                .expect("post-import tracking migration should apply");
        }
        sqlx::raw_sql(include_str!(
            "../../../../scryer/src/db/migrations/0211_durable_download_cleanup.sql"
        ))
        .execute(&pool)
        .await
        .expect("cleanup migration should apply");
        // The query-plan tests assert against the indexes this migration ships,
        // so the fixture takes them from the migration itself rather than
        // restating them.
        sqlx::raw_sql(include_str!(
            "../../../../scryer/src/db/migrations/0243_download_state_lookup_indexes.sql"
        ))
        .execute(&pool)
        .await
        .expect("download state lookup indexes should apply");
        // The cleanup seed indexes and watermark; this fixture has no title
        // search tables.
        for statement in include_str!(
            "../../../../scryer/src/db/migrations/0277_title_lookup_and_download_seed_indexes.sql"
        )
        .split(';')
        .map(str::trim)
        .filter(|statement| !statement.is_empty() && !statement.contains("title_search_terms"))
        {
            sqlx::query(statement)
                .execute(&pool)
                .await
                .expect("cleanup seed migration should apply");
        }
        sqlx::raw_sql(include_str!(
            "../../../../scryer/src/db/migrations/0292_download_submission_grabbed_file_names.sql"
        ))
        .execute(&pool)
        .await
        .expect("grabbed file names migration should apply");
        sqlx::raw_sql(include_str!(
            "../../../../scryer/src/db/migrations/0353_download_submissions_client_item_id_index.sql"
        ))
        .execute(&pool)
        .await
        .expect("client item id index migration should apply");
        sqlx::raw_sql(include_str!(
            "../../../../scryer/src/db/migrations/0398_download_submission_stall_record.sql"
        ))
        .execute(&pool)
        .await
        .expect("stall record migration should apply");
        // 0354 also treats tables this fixture does not hold; only its
        // statements for the two tables built above are applied. Comments go
        // first, because one of them holds a semicolon.
        let index_audit = include_str!("../../../../scryer/src/db/migrations/0354_index_audit.sql")
            .lines()
            .filter(|line| !line.trim_start().starts_with("--"))
            .collect::<Vec<_>>()
            .join("\n");
        for statement in index_audit.split(';').filter(|statement| {
            statement.contains("ON download_submissions ")
                || statement.contains("ON download_client_bindings ")
        }) {
            sqlx::query(sqlx::AssertSqlSafe(statement.to_string()))
                .execute(&pool)
                .await
                .expect("index audit migration should apply");
        }
        DownloadSubmissionStore::new(StoreDatastore::Sqlite {
            pool,
            writer_gate: Arc::new(tokio::sync::Mutex::new(())),
        })
    }

    fn identity() -> ClientJobLocator {
        ClientJobLocator::new(Some("primary"), "qbittorrent", "job-1")
    }

    fn submission(download_id: DownloadId, item_id: &str, title_id: &str) -> DownloadSubmission {
        DownloadSubmission {
            download_id,
            title_id: title_id.to_string(),
            facet: "series".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "qbittorrent".to_string(),
            download_client_item_id: item_id.to_string(),
            source_hint: Some(format!("https://indexer.invalid/{item_id}.torrent")),
            source_provider_id: Some("indexer-1".to_string()),
            source_provider_name: Some("Indexer".to_string()),
            source_kind: Some(scryer_application::DownloadSourceKind::TorrentFile),
            source_title: Some(format!("Release {item_id}")),
            info_hash: None,
            release_size_bytes: Some(123),
            request_signature: Some(format!("signature-{item_id}")),
            scope: SubmissionScope::Title,
            purpose: DownloadSubmissionPurpose::Standard,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    fn submission_identity(download_id: DownloadId) -> DownloadSubmissionIdentity {
        DownloadSubmissionIdentity {
            download_id: Some(download_id.to_wire()),
        }
    }

    fn goals(ratio: f64, info_hash: Option<&str>) -> PersistedSeedGoals {
        PersistedSeedGoals {
            seeding_profile_id: Some("profile-1".to_string()),
            seed_goal_ratio: Some(ratio),
            seed_goal_seconds: Some(7200),
            never_remove: true,
            goal_met_action: Some(scryer_domain::SeedGoalMetAction::StopSeeding),
            post_import_tracking: scryer_domain::PostImportTracking::HandOff,
            resolution_source: SeedGoalResolutionSource::Indexer,
            info_hash: info_hash.map(str::to_string),
        }
    }

    #[tokio::test]
    async fn password_candidates_survive_canonical_adoption_encrypted_and_restart() {
        let store = store().await;
        *store.encryption_key.write().unwrap() =
            Some(crate::encryption::EncryptionKey::from_bytes([19; 32]));
        let existing = DownloadId::new();
        let requested = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(existing, "same-job", "title-1"),
                submission_identity(existing),
                None,
            )
            .await
            .unwrap();
        let mut old = scryer_application::DownloadPasswordCandidates::default();
        old.push("synthetic existing");
        store
            .set_password_candidates(&existing, &old)
            .await
            .unwrap();
        let accepted = submission(requested, "same-job", "title-1");
        store
            .record_pending_submission(accepted.clone())
            .await
            .unwrap();
        let mut next = scryer_application::DownloadPasswordCandidates::default();
        next.push("synthetic existing");
        next.push(" synthetic header 密碼 ");
        store
            .set_password_candidates(&requested, &next)
            .await
            .unwrap();
        assert_eq!(
            store
                .record_submission_with_identity(accepted, submission_identity(requested), None)
                .await
                .unwrap(),
            CanonicalDownloadIdentityDisposition::AdoptedExisting {
                download_id: existing
            }
        );
        let row = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT password_candidates FROM download_submissions WHERE id = {}",
            &[SqlArg::Text(existing.to_string())],
        )
        .await
        .unwrap()
        .unwrap();
        let raw = row.text("password_candidates").unwrap();
        assert!(!raw.contains("synthetic"));
        let recovered = DownloadSubmissionStore::new(store.datastore.clone())
            .with_encryption_key(store.encryption_key.clone());
        assert_eq!(
            recovered.password_candidates(&existing).await.unwrap(),
            next
        );
        assert!(
            recovered
                .password_candidates(&requested)
                .await
                .unwrap()
                .is_empty()
        );
    }

    async fn password_retry_fixture(
        reason: Option<&str>,
    ) -> (DownloadSubmissionStore, DownloadPasswordRetryClaim) {
        let store = store().await;
        *store.encryption_key.write().unwrap() =
            Some(crate::encryption::EncryptionKey::from_bytes([23; 32]));
        let download_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(download_id, "job-1", "title-1"),
                submission_identity(download_id),
                None,
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&download_id),
                &submission_identity(download_id),
                Some(&identity()),
                "failed",
                reason,
                None,
            )
            .await
            .unwrap();
        (
            store,
            DownloadPasswordRetryClaim {
                download_id,
                authorized_title_id: "title-1".into(),
                source: identity(),
                attempt_id: "synthetic-attempt".into(),
            },
        )
    }

    #[tokio::test]
    async fn password_retry_retains_payload_and_fences_uncertain_dispatch_across_restart() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        assert_matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        assert!(store.due_cleanup(1).await.unwrap().is_empty());
        assert_eq!(
            store
                .claim_password_retry(&claim, " synthetic retry 密碼 ")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        assert_matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        store
            .finish_password_retry(&claim, &DownloadClientRetryOutcome::Uncertain)
            .await
            .unwrap();
        let recovered = DownloadSubmissionStore::new(store.datastore.clone())
            .with_encryption_key(store.encryption_key.clone());
        assert_eq!(
            recovered
                .claim_password_retry(&claim, "must-not-replace")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );
        assert_eq!(
            recovered
                .password_candidates(&claim.download_id)
                .await
                .unwrap()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            [" synthetic retry 密碼 "]
        );
        assert_matches!(
            recovered.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        assert!(
            recovered
                .record_identity_tracked_state_for_download(
                    Some(&claim.download_id),
                    &submission_identity(claim.download_id),
                    Some(&claim.source),
                    "failed",
                    None,
                    None
                )
                .await
                .is_err()
        );
    }

    #[tokio::test]
    async fn password_retry_with_unknown_outcome_is_replaceable_only_after_its_timeout() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-first")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        store
            .finish_password_retry(&claim, &DownloadClientRetryOutcome::Uncertain)
            .await
            .unwrap();
        let replacement = DownloadPasswordRetryClaim {
            attempt_id: "synthetic-replacement".into(),
            ..claim.clone()
        };

        // Inside the window the unknown outcome keeps fencing new attempts.
        let fenced = store
            .clone()
            .with_password_retry_uncertain_timeout(chrono::Duration::days(365));
        assert_eq!(
            fenced
                .claim_password_retry(&replacement, "synthetic-early")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );

        // Once expired, a new attempt replaces the claim in the same
        // transaction: cleanup stays fenced and nothing is released.
        let expired = store
            .clone()
            .with_password_retry_uncertain_timeout(chrono::Duration::zero());
        assert_eq!(
            expired
                .claim_password_retry(&replacement, "synthetic-second")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        assert_eq!(
            expired
                .password_candidates(&claim.download_id)
                .await
                .unwrap()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["synthetic-second", "synthetic-first"]
        );
        assert_matches!(
            expired.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        // The superseded attempt no longer owns the job.
        assert!(
            expired
                .finish_password_retry(&claim, &DownloadClientRetryOutcome::Refused)
                .await
                .is_err()
        );
        // A refusal of the replacement restores the original failure reason,
        // so the download is eligible for an ordinary retry again.
        expired
            .finish_password_retry(&replacement, &DownloadClientRetryOutcome::Refused)
            .await
            .unwrap();
        let ordinary = DownloadPasswordRetryClaim {
            attempt_id: "synthetic-ordinary".into(),
            ..claim.clone()
        };
        assert_eq!(
            fenced
                .claim_password_retry(&ordinary, "synthetic-third")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
    }

    fn manual_retry_clock(
        store: DownloadSubmissionStore,
        start: chrono::DateTime<Utc>,
    ) -> (
        DownloadSubmissionStore,
        std::sync::Arc<std::sync::Mutex<chrono::DateTime<Utc>>>,
    ) {
        let now = std::sync::Arc::new(std::sync::Mutex::new(start));
        let clock = now.clone();
        (
            store.with_password_retry_clock(move || *clock.lock().unwrap()),
            now,
        )
    }

    #[tokio::test]
    async fn password_retry_still_dispatching_is_never_replaced_while_its_request_can_run() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        let start = Utc::now();
        let (store, now) = manual_retry_clock(store, start);
        let store = store.with_password_retry_uncertain_timeout(chrono::Duration::zero());
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-first")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        let replacement = DownloadPasswordRetryClaim {
            attempt_id: "synthetic-replacement".into(),
            ..claim.clone()
        };
        let dispatch_bound = chrono::Duration::from_std(
            scryer_application::DOWNLOAD_PASSWORD_RETRY_DISPATCH_TIMEOUT,
        )
        .unwrap();

        // No finish was recorded, so the request may still be running: even a
        // zero replacement timeout does not let a new attempt in.
        *now.lock().unwrap() = start + dispatch_bound - chrono::Duration::seconds(1);
        assert_eq!(
            store
                .claim_password_retry(&replacement, "must-not-replace")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );

        // Past the dispatch bound the request cannot be running any more (the
        // process stopped before recording an outcome), so it may be replaced.
        *now.lock().unwrap() = start + dispatch_bound + chrono::Duration::seconds(1);
        assert_eq!(
            store
                .claim_password_retry(&replacement, "synthetic-second")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        assert_matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
    }

    #[tokio::test]
    async fn password_retry_finished_uncertain_is_replaced_only_after_its_timeout() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        let start = Utc::now();
        let (store, now) = manual_retry_clock(store, start);
        let store = store.with_password_retry_uncertain_timeout(chrono::Duration::minutes(10));
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-first")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        let finished = start + chrono::Duration::minutes(1);
        *now.lock().unwrap() = finished;
        store
            .finish_password_retry(&claim, &DownloadClientRetryOutcome::Uncertain)
            .await
            .unwrap();
        let replacement = DownloadPasswordRetryClaim {
            attempt_id: "synthetic-replacement".into(),
            ..claim.clone()
        };

        *now.lock().unwrap() =
            finished + chrono::Duration::minutes(10) - chrono::Duration::seconds(1);
        assert_eq!(
            store
                .claim_password_retry(&replacement, "must-not-replace")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );

        *now.lock().unwrap() = finished + chrono::Duration::minutes(10);
        assert_eq!(
            store
                .claim_password_retry(&replacement, "synthetic-second")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        assert_matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
    }

    #[tokio::test]
    async fn acknowledged_password_retry_never_times_out_into_a_replacement() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        let store = store.with_password_retry_uncertain_timeout(chrono::Duration::zero());
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-first")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        store
            .finish_password_retry(
                &claim,
                &DownloadClientRetryOutcome::Accepted {
                    item_id: claim.source.item_id.clone(),
                },
            )
            .await
            .unwrap();
        let replacement = DownloadPasswordRetryClaim {
            attempt_id: "synthetic-replacement".into(),
            ..claim.clone()
        };
        assert_eq!(
            store
                .claim_password_retry(&replacement, "must-not-replace")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );
        assert_eq!(
            store
                .password_candidates(&claim.download_id)
                .await
                .unwrap()
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["synthetic-first"]
        );
    }

    #[tokio::test]
    async fn password_retry_refuses_after_cleanup_claim_without_changing_passwords() {
        let (store, claim) = password_retry_fixture(None).await;
        assert!(!matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        ));
        // Cleanup may already have removed payload before reporting failure.
        // Releasing its lease must not make that download safe to retry.
        store
            .finish_download_cleanup(
                &claim.download_id,
                "failed",
                false,
                0,
                0,
                Some("synthetic cleanup failure"),
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&claim.download_id),
                &submission_identity(claim.download_id),
                Some(&claim.source),
                "failed",
                Some(DOWNLOAD_PASSWORD_REQUIRED_REASON),
                None,
            )
            .await
            .unwrap();
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-retry")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );
        assert!(
            store
                .password_candidates(&claim.download_id)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn password_retry_rejects_stale_title_authorization() {
        let (store, mut claim) =
            password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        claim.authorized_title_id = "unrelated-title".into();
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-retry")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );
        assert!(
            store
                .password_candidates(&claim.download_id)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn password_retry_acceptance_rebinds_only_its_canonical_download() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-retry")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        store
            .finish_password_retry(
                &claim,
                &DownloadClientRetryOutcome::Accepted {
                    item_id: "replacement-job".into(),
                },
            )
            .await
            .unwrap();
        assert_eq!(
            store
                .active_binding_download_id(&ClientJobLocator::new(
                    Some("primary"),
                    "qbittorrent",
                    "replacement-job"
                ))
                .await
                .unwrap(),
            Some(claim.download_id)
        );
        assert_eq!(
            store
                .active_binding_download_id(&claim.source)
                .await
                .unwrap(),
            None
        );
        assert_matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        assert_eq!(
            store
                .claim_password_retry(&claim, "must-not-run-twice")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );
    }

    #[tokio::test]
    async fn password_retry_never_adopts_another_download_from_a_retry_response() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        let other = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(other, "other-job", "title-2"),
                submission_identity(other),
                None,
            )
            .await
            .unwrap();
        assert_eq!(
            store
                .claim_password_retry(&claim, "synthetic-retry")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Claimed
        );
        assert!(
            store
                .finish_password_retry(
                    &claim,
                    &DownloadClientRetryOutcome::Accepted {
                        item_id: "other-job".into()
                    }
                )
                .await
                .is_err()
        );
        assert_eq!(
            store
                .active_binding_download_id(&claim.source)
                .await
                .unwrap(),
            Some(claim.download_id)
        );
        assert_eq!(
            store
                .claim_password_retry(&claim, "must-not-run-twice")
                .await
                .unwrap(),
            DownloadPasswordRetryClaimOutcome::Busy
        );
        assert_matches!(
            store.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
    }

    #[tokio::test]
    async fn password_retry_requires_fresh_progress_and_keeps_active_observation_fence() {
        use scryer_domain::DownloadQueueState;
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        store
            .claim_password_retry(&claim, "synthetic-retry")
            .await
            .unwrap();
        store
            .finish_password_retry(
                &claim,
                &DownloadClientRetryOutcome::Accepted {
                    item_id: claim.source.item_id.clone(),
                },
            )
            .await
            .unwrap();
        let recovered = DownloadSubmissionStore::new(store.datastore.clone())
            .with_encryption_key(store.encryption_key.clone());
        let pending = recovered
            .password_retry_observation(&claim.download_id)
            .await
            .unwrap()
            .unwrap();
        assert_eq!(pending.source, claim.source);
        assert!(!pending.confirmed);
        assert!(
            !recovered
                .confirm_password_retry_observation(&pending, DownloadQueueState::Failed)
                .await
                .unwrap()
        );
        assert!(
            recovered
                .record_identity_tracked_state_for_download(
                    Some(&claim.download_id),
                    &submission_identity(claim.download_id),
                    Some(&pending.source),
                    "failed",
                    Some(DOWNLOAD_PASSWORD_REQUIRED_REASON),
                    None
                )
                .await
                .is_err()
        );
        let mut unrelated = pending.clone();
        unrelated.source.item_id = "unrelated-job".into();
        assert!(
            !recovered
                .confirm_password_retry_observation(&unrelated, DownloadQueueState::Downloading)
                .await
                .unwrap()
        );
        assert!(
            recovered
                .confirm_password_retry_observation(&pending, DownloadQueueState::Extracting)
                .await
                .unwrap()
        );
        let confirmed = recovered
            .password_retry_observation(&claim.download_id)
            .await
            .unwrap()
            .unwrap();
        assert!(confirmed.confirmed);
        assert_matches!(
            recovered.claim_cleanup(&claim.download_id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        assert!(
            !recovered
                .confirm_password_retry_observation(&pending, DownloadQueueState::Completed)
                .await
                .unwrap()
        );
        assert!(
            recovered
                .confirm_password_retry_observation(&confirmed, DownloadQueueState::Downloading)
                .await
                .unwrap()
        );
        assert!(
            recovered
                .password_retry_observation(&claim.download_id)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            recovered
                .confirm_password_retry_observation(&confirmed, DownloadQueueState::Completed)
                .await
                .unwrap()
        );
        recovered
            .record_identity_tracked_state_for_download(
                Some(&claim.download_id),
                &submission_identity(claim.download_id),
                Some(&confirmed.source),
                "import_blocked",
                Some("after_import"),
                Some("synthetic import hold"),
            )
            .await
            .unwrap();
        assert!(
            recovered
                .confirm_password_retry_observation(&confirmed, DownloadQueueState::Completed)
                .await
                .unwrap()
        );
        let state = SqlRuntime::fetch_optional(
            recovered.datastore.read_exec(),
            "SELECT tracked_state, reason FROM download_identity_states WHERE identity_key = {}",
            &[SqlArg::Text(format!("download:{}", claim.download_id))],
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(state.text("tracked_state").unwrap(), "import_blocked");
        assert_eq!(state.text("reason").unwrap(), "after_import");
        assert!(
            recovered
                .password_retry_observation(&claim.download_id)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            recovered
                .confirm_password_retry_observation(&confirmed, DownloadQueueState::Failed)
                .await
                .unwrap()
        );
        assert!(
            recovered
                .password_retry_observation(&claim.download_id)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn password_retry_acknowledged_new_id_can_fail_before_first_progress_observation() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        store
            .claim_password_retry(&claim, "synthetic-retry")
            .await
            .unwrap();
        store
            .finish_password_retry(
                &claim,
                &DownloadClientRetryOutcome::Accepted {
                    item_id: "replacement-job".into(),
                },
            )
            .await
            .unwrap();
        let observation = store
            .password_retry_observation(&claim.download_id)
            .await
            .unwrap()
            .unwrap();
        assert!(!observation.confirmed);
        assert_eq!(observation.source.item_id, "replacement-job");
        assert!(
            store
                .confirm_password_retry_observation(
                    &observation,
                    scryer_domain::DownloadQueueState::Failed
                )
                .await
                .unwrap()
        );
        assert!(
            store
                .password_retry_observation(&claim.download_id)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn password_retry_late_acknowledgement_preserves_confirmed_import_state() {
        let (store, claim) = password_retry_fixture(Some(DOWNLOAD_PASSWORD_REQUIRED_REASON)).await;
        store
            .claim_password_retry(&claim, "synthetic-retry")
            .await
            .unwrap();
        let pending = store
            .password_retry_observation(&claim.download_id)
            .await
            .unwrap()
            .unwrap();
        assert!(
            store
                .confirm_password_retry_observation(
                    &pending,
                    scryer_domain::DownloadQueueState::Extracting
                )
                .await
                .unwrap()
        );
        store
            .record_identity_tracked_state_for_download(
                Some(&claim.download_id),
                &submission_identity(claim.download_id),
                Some(&claim.source),
                "importing",
                None,
                None,
            )
            .await
            .unwrap();
        store
            .finish_password_retry(
                &claim,
                &DownloadClientRetryOutcome::Accepted {
                    item_id: claim.source.item_id.clone(),
                },
            )
            .await
            .unwrap();
        store
            .finish_password_retry(&claim, &DownloadClientRetryOutcome::Refused)
            .await
            .unwrap();
        let state = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT tracked_state FROM download_identity_states WHERE identity_key = {}",
            &[SqlArg::Text(format!("download:{}", claim.download_id))],
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(state.text("tracked_state").unwrap(), "importing");
        let confirmed = store
            .password_retry_observation(&claim.download_id)
            .await
            .unwrap()
            .unwrap();
        assert!(confirmed.confirmed);
        store
            .record_identity_tracked_state_for_download(
                Some(&claim.download_id),
                &submission_identity(claim.download_id),
                Some(&claim.source),
                "imported",
                None,
                None,
            )
            .await
            .unwrap();
        assert!(
            store
                .password_retry_observation(&claim.download_id)
                .await
                .unwrap()
                .is_none()
        );
        assert!(
            !store
                .confirm_password_retry_observation(
                    &confirmed,
                    scryer_domain::DownloadQueueState::Failed
                )
                .await
                .unwrap()
        );
    }

    #[tokio::test]
    async fn live_download_clients_are_listed_until_their_binding_ends() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(download_id, "job-1", "title-1"),
                submission_identity(download_id),
                None,
            )
            .await
            .expect("submission should persist");

        assert_eq!(
            store
                .list_client_ids_with_live_downloads()
                .await
                .expect("live client ids should read"),
            vec!["primary".to_string()],
            "a live binding means the client still has a download in flight"
        );

        store
            .delete_by_client_item_id(&identity())
            .await
            .expect("submission should delete");

        assert!(
            store
                .list_client_ids_with_live_downloads()
                .await
                .expect("live client ids should read")
                .is_empty(),
            "an ended binding leaves no live download behind"
        );
    }

    #[tokio::test]
    async fn frozen_zero_ratio_survives_persistence_and_batch_loading() {
        let store = store().await;
        let download_id = DownloadId::new();
        let zero = PersistedSeedGoals {
            seed_goal_seconds: None,
            ..goals(0.0, None)
        };
        store
            .record_submission_with_identity(
                submission(download_id, "job-1", "title-1"),
                submission_identity(download_id),
                Some(zero.clone()),
            )
            .await
            .expect("zero ratio persists");
        assert_eq!(
            store
                .get_seed_goals_by_canonical_download_id(&download_id)
                .await
                .unwrap(),
            Some(zero.clone())
        );
        let loaded = store
            .list_seed_goals_for_client_items(&[identity()])
            .await
            .unwrap();
        assert_eq!(loaded.len(), 1);
        assert_eq!(loaded[0].1, zero);
        assert!(loaded[0].1.has_goals());
    }

    #[tokio::test]
    async fn stall_records_are_stored_and_cleared_without_touching_other_downloads() {
        let store = store().await;
        let (stalled, neighbour, plain) = (DownloadId::new(), DownloadId::new(), DownloadId::new());
        for (id, item) in [(stalled, "job-1"), (neighbour, "job-2"), (plain, "job-3")] {
            store
                .record_submission(submission(id, item, "title-1"))
                .await
                .expect("submission should persist");
        }
        let record = |stalled_seconds| DownloadStallRecord {
            stalled_seconds,
            bytes_done: 5_000_000_000,
        };
        store
            .save_download_stall_records(&[
                (stalled, Some(record(3600))),
                (neighbour, Some(record(7200))),
            ])
            .await
            .expect("records should store");
        assert_eq!(
            store
                .list_download_stall_records(&[stalled, neighbour, plain])
                .await
                .expect("records should load"),
            std::collections::HashMap::from([(stalled, record(3600)), (neighbour, record(7200)),])
        );

        store
            .save_download_stall_records(&[(stalled, None)])
            .await
            .expect("record should clear");
        assert_eq!(
            store
                .list_download_stall_records(&[stalled, neighbour, plain])
                .await
                .expect("records should load"),
            std::collections::HashMap::from([(neighbour, record(7200))])
        );
    }

    #[tokio::test]
    async fn seed_goals_load_in_one_batch_for_the_queue_projection() {
        let store = store().await;
        let first_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(first_id, "job-1", "title-1"),
                submission_identity(first_id),
                Some(goals(2.5, Some("ABCDEF0123456789ABCDEF0123456789ABCDEF01"))),
            )
            .await
            .expect("submission and seed goals should persist");
        let second_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(second_id, "job-2", "title-1"),
                submission_identity(second_id),
                Some(goals(1.25, None)),
            )
            .await
            .expect("submission and seed goals should persist");

        let loaded = store
            .list_seed_goals_for_client_items(&[
                identity(),
                ClientJobLocator::new(Some("primary"), "qbittorrent", "job-2"),
                // A row with no resolution at all must simply be absent, not a
                // default-valued entry that would read as "no goals resolved".
                ClientJobLocator::new(Some("primary"), "qbittorrent", "job-missing"),
            ])
            .await
            .expect("batch read should succeed");

        let mut by_item = loaded
            .into_iter()
            .map(|(identity, goals)| (identity.item_id, goals))
            .collect::<Vec<_>>();
        by_item.sort_by(|left, right| left.0.cmp(&right.0));
        assert_eq!(by_item.len(), 2);
        assert_eq!(by_item[0].0, "job-1");
        assert_eq!(by_item[0].1.seed_goal_ratio, Some(2.5));
        assert!(by_item[0].1.never_remove);
        assert_eq!(by_item[1].0, "job-2");
        assert_eq!(by_item[1].1.seed_goal_ratio, Some(1.25));
    }

    #[tokio::test]
    async fn active_locator_adopts_the_first_submission_without_replacing_frozen_seed_goals() {
        let store = store().await;
        let first_id = DownloadId::parse("00000000-0000-4000-8000-000000000001")
            .expect("first fixed download id should parse");
        let second_id = DownloadId::parse("00000000-0000-4000-8000-000000000002")
            .expect("second fixed download id should parse");
        let first_effective_download_id = store
            .record_submission_with_identity(
                submission(first_id, "job-1", "title-1"),
                submission_identity(first_id),
                Some(goals(1.0, None)),
            )
            .await
            .expect("first submission should persist");
        let second_effective_download_id = store
            .record_submission_with_identity(
                submission(second_id, "job-1", "title-2"),
                submission_identity(second_id),
                Some(goals(2.0, None)),
            )
            .await
            .expect("second submission should reuse the active binding");
        assert_eq!(
            first_effective_download_id,
            CanonicalDownloadIdentityDisposition::Requested
        );
        assert_eq!(
            second_effective_download_id,
            CanonicalDownloadIdentityDisposition::AdoptedExisting {
                download_id: first_id,
            }
        );

        store
            .record_identity_tracked_state_for_download(
                Some(&first_id),
                &DownloadSubmissionIdentity {
                    download_id: Some(format!("legacy-{first_id}")),
                },
                Some(&identity()),
                "new",
                None,
                None,
            )
            .await
            .expect("identity state should persist");

        let submissions = store
            .list_for_client_items(&[identity()])
            .await
            .expect("submission projection should load");
        assert_eq!(submissions.len(), 1);
        assert_eq!(submissions[0].download_id, first_id);

        let seed_goals = store
            .list_seed_goals_for_client_items(&[identity()])
            .await
            .expect("seed-goal projection should load");
        assert_eq!(seed_goals.len(), 1);
        assert_eq!(seed_goals[0].0, identity());
        assert_eq!(seed_goals[0].1.seed_goal_ratio, Some(1.0));

        let states = store
            .list_identity_tracked_states_for_client_items(&[identity()])
            .await
            .expect("tracked-state projection should load");
        assert_eq!(states, vec![(identity(), "new".to_string())]);
    }

    #[tokio::test]
    async fn password_retry_recovery_lists_only_owned_active_bindings() {
        let store = store().await;
        let active = DownloadId::new();
        let ended = DownloadId::new();
        let unrelated = DownloadId::new();
        let mismatched = DownloadId::new();
        for (id, job, fenced) in [
            (active, "active", true),
            (ended, "ended", true),
            (unrelated, "unrelated", false),
            (mismatched, "mismatched", true),
        ] {
            store
                .record_submission_with_identity(
                    submission(id, job, "retry-title"),
                    submission_identity(id),
                    None,
                )
                .await
                .unwrap();
            if fenced {
                SqlRuntime::execute(
                    store.datastore.read_exec(),
                    "UPDATE download_submissions SET password_retry_state = {} WHERE id = {}",
                    &[SqlArg::Text("{}".into()), SqlArg::Text(id.to_string())],
                )
                .await
                .unwrap();
                store
                    .record_identity_tracked_state_for_download(
                        Some(&id),
                        &submission_identity(id),
                        None,
                        "failed",
                        Some(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON),
                        None,
                    )
                    .await
                    .unwrap();
            }
        }
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_client_bindings SET ended_at = {} WHERE download_id = {}",
            &[
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Text(ended.to_string()),
            ],
        )
        .await
        .unwrap();
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_client_bindings SET native_item_id = {} WHERE download_id = {}",
            &[
                SqlArg::Text("foreign-item".into()),
                SqlArg::Text(mismatched.to_string()),
            ],
        )
        .await
        .unwrap();
        let rows = store
            .list_password_retry_recovery_submissions()
            .await
            .unwrap();
        assert_eq!(
            rows.iter().map(|row| row.download_id).collect::<Vec<_>>(),
            vec![active]
        );
        assert_eq!(rows[0].download_client_item_id, "active");
        store.delete_by_download_id(&active).await.unwrap();
        assert!(
            store
                .list_password_retry_recovery_submissions()
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn explicit_queue_removal_retires_password_retry_fenced_download() {
        let store = store().await;
        let id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(id, "job-1", "retry-title"),
                submission_identity(id),
                None,
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                None,
                "failed",
                Some(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON),
                None,
            )
            .await
            .unwrap();
        // Give the row the durable fence a real retry claim leaves behind.
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "UPDATE download_submissions SET password_retry_state = {} WHERE id = {}",
            &[
                SqlArg::Text(
                    serde_json::json!({
                        "previous_reason": scryer_application::DOWNLOAD_PASSWORD_REQUIRED_REASON,
                        "claimed_at": "2026-01-01T00:00:00Z",
                        "confirmed": false,
                    })
                    .to_string(),
                ),
                SqlArg::Text(id.to_string()),
            ],
        )
        .await
        .unwrap();
        store.delete_by_download_id(&id).await.unwrap();
        assert!(
            store
                .list_for_title("retry-title")
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            store
                .list_active_unbound_for_title("retry-title")
                .await
                .unwrap()
                .is_empty()
        );
        assert!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .unwrap()
                .is_none()
        );
        let terminal = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT id FROM downloads WHERE id = {} AND terminal_at IS NOT NULL",
            &[SqlArg::Text(id.to_string())],
        )
        .await
        .unwrap();
        assert!(
            terminal.is_some(),
            "late observations must not revive the removed retry"
        );
        // The old identity record is retained, but cannot fence any title once
        // its submission is gone and cannot resurrect its terminal binding.
        let retained = SqlRuntime::fetch_optional(store.datastore.read_exec(),
            "SELECT id FROM download_identity_states WHERE canonical_download_id = {} AND reason = {}",
            &[SqlArg::Text(id.to_string()), SqlArg::Text(scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into())]).await.unwrap();
        assert!(retained.is_some());
    }

    #[tokio::test]
    async fn delayed_canonical_delete_preserves_reused_locator() {
        let store = store().await;
        let old = DownloadId::new();
        let new = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(old, "job-1", "old-title"),
                submission_identity(old),
                None,
            )
            .await
            .unwrap();
        store.delete_by_download_id(&old).await.unwrap();
        store
            .record_submission_with_identity(
                submission(new, "job-1", "new-title"),
                submission_identity(new),
                None,
            )
            .await
            .unwrap();
        // A command completing after reuse must never follow the old locator.
        store.delete_by_download_id(&old).await.unwrap();
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .unwrap(),
            Some(new)
        );
        assert!(
            store
                .find_by_canonical_download_id(&new)
                .await
                .unwrap()
                .is_some()
        );
        assert!(
            store
                .find_by_canonical_download_id(&old)
                .await
                .unwrap()
                .is_none()
        );
    }

    #[tokio::test]
    async fn deleting_a_submission_releases_its_locator_for_a_fresh_identity() {
        let store = store().await;
        let first_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(first_id, "job-1", "title-1"),
                submission_identity(first_id),
                None,
            )
            .await
            .expect("first submission should persist");

        store
            .delete_by_client_item_id(&identity())
            .await
            .expect("authoritative absence should release the old locator");

        let second_id = DownloadId::new();
        let disposition = store
            .record_submission_with_identity(
                submission(second_id, "job-1", "title-1"),
                submission_identity(second_id),
                None,
            )
            .await
            .expect("fresh submission should claim the released locator");

        assert_eq!(disposition, CanonicalDownloadIdentityDisposition::Requested);
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .expect("active binding should load"),
            Some(second_id)
        );
        assert!(
            store
                .find_by_canonical_download_id(&first_id)
                .await
                .expect("old submission lookup should succeed")
                .is_none()
        );
    }

    #[tokio::test]
    async fn seed_goals_read_by_canonical_download_id() {
        let store = store().await;
        let canonical_download_id = DownloadId::new();
        let mut expected = goals(2.5, Some("ABCDEF0123456789ABCDEF0123456789ABCDEF01"));
        expected.info_hash = expected.info_hash.map(|hash| hash.to_ascii_lowercase());
        store
            .record_submission_with_identity(
                submission(canonical_download_id, "job-1", "title-1"),
                submission_identity(canonical_download_id),
                Some(expected.clone()),
            )
            .await
            .expect("submission and seed goals should persist");

        let loaded = store
            .get_seed_goals_for_download(Some(&canonical_download_id), &identity())
            .await
            .expect("canonical read should succeed");

        assert_eq!(loaded, Some(expected));
    }

    fn grabbed(name: &str) -> GrabbedFileName {
        serde_json::from_value(serde_json::json!({
            "name": name,
            "posted_size_bytes": 4096,
        }))
        .expect("grabbed name fixture should decode")
    }

    #[tokio::test]
    async fn grabbed_file_names_read_back_by_the_client_job() {
        let store = store().await;
        let canonical_download_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(canonical_download_id, "job-1", "title-1"),
                submission_identity(canonical_download_id),
                None,
            )
            .await
            .expect("submission should persist");
        let names = vec![grabbed(&format!("{}.mkv", "a".repeat(250)))];

        store
            .record_grabbed_file_names(&canonical_download_id, &[])
            .await
            .expect("recording no names should succeed");
        assert!(
            store
                .grabbed_file_names(&identity())
                .await
                .expect("read should succeed")
                .is_empty(),
            "a grab with no long names keeps nothing"
        );

        store
            .record_grabbed_file_names(&canonical_download_id, &names)
            .await
            .expect("names should persist");

        assert_eq!(
            store
                .grabbed_file_names(&identity())
                .await
                .expect("read should succeed"),
            names
        );
        assert!(
            store
                .grabbed_file_names(&ClientJobLocator::new(
                    Some("primary"),
                    "qbittorrent",
                    "job-2"
                ))
                .await
                .expect("read should succeed")
                .is_empty(),
            "another job never sees this grab's names"
        );
    }

    #[tokio::test]
    async fn grabbed_file_names_read_back_without_a_client_binding() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_submission(submission(download_id, "job-1", "title-1"))
            .await
            .expect("submission should persist");
        let names = vec![grabbed(&format!("{}.mkv", "b".repeat(250)))];
        store
            .record_grabbed_file_names(&download_id, &names)
            .await
            .expect("names should persist");

        assert_eq!(
            store
                .grabbed_file_names(&identity())
                .await
                .expect("read should succeed"),
            names
        );
    }

    fn ambiguous_submission(
        download_id: scryer_domain::download_identity::DownloadId,
    ) -> DownloadSubmission {
        DownloadSubmission {
            download_id,
            scope: SubmissionScope::Title,
            title_id: "title-ambiguous".to_string(),
            facet: "series".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "sabnzbd".to_string(),
            // `record_ambiguous_submission` deliberately persists NULL here.
            download_client_item_id: String::new(),
            source_hint: Some("https://indexer.invalid/release.nzb".to_string()),
            source_provider_id: Some("indexer-1".to_string()),
            source_provider_name: Some("Indexer".to_string()),
            source_kind: Some(scryer_application::DownloadSourceKind::NzbUrl),
            source_title: Some("Ambiguous Release".to_string()),
            info_hash: None,
            release_size_bytes: Some(123),
            request_signature: Some("ambiguous-signature".to_string()),
            purpose: DownloadSubmissionPurpose::Standard,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[tokio::test]
    async fn canonical_persistence_reports_adoption_without_overwriting_the_owner() {
        let store = store().await;
        let first_id = DownloadId::parse("00000000-0000-4000-8000-000000000001")
            .expect("first fixed download id should parse");
        let second_id = DownloadId::parse("00000000-0000-4000-8000-000000000002")
            .expect("second fixed download id should parse");
        let submission_identity = DownloadSubmissionIdentity {
            download_id: Some(first_id.to_wire()),
        };
        let mut first = ambiguous_submission(first_id);
        first.download_client_item_id = "existing-job".to_string();
        store
            .record_submission_with_identity(
                first.clone(),
                submission_identity.clone(),
                Some(goals(1.0, None)),
            )
            .await
            .expect("first submission should persist");
        let mut second = first;
        second.download_id = second_id;
        second.title_id = "different-title".to_string();

        let disposition = store
            .record_submission_with_identity(second, submission_identity, Some(goals(2.0, None)))
            .await
            .expect("canonical persistence should report the existing owner");

        assert_eq!(
            disposition,
            CanonicalDownloadIdentityDisposition::AdoptedExisting {
                download_id: first_id,
            }
        );
        let existing = store
            .find_by_canonical_download_id(&first_id)
            .await
            .expect("existing submission should load")
            .expect("existing submission should remain");
        assert_eq!(existing.title_id, "title-ambiguous");
        assert_eq!(
            store
                .get_seed_goals_by_canonical_download_id(&first_id)
                .await
                .expect("existing seed goals should load")
                .expect("existing seed goals should remain")
                .seed_goal_ratio,
            Some(1.0)
        );
        assert!(
            store
                .find_by_canonical_download_id(&second_id)
                .await
                .expect("requested identity lookup should succeed")
                .is_none()
        );
    }

    /// The intent a grab records before submitting: no client is known yet.
    fn pending_intent(download_id: DownloadId) -> DownloadSubmission {
        DownloadSubmission {
            download_client_id: None,
            download_client_type: String::new(),
            purpose: DownloadSubmissionPurpose::AdditionalFile,
            ..submission(download_id, "", "title-1")
        }
    }

    fn accepted(download_id: DownloadId) -> DownloadSubmission {
        DownloadSubmission {
            purpose: DownloadSubmissionPurpose::AdditionalFile,
            ..submission(download_id, "job-1", "title-1")
        }
    }

    async fn row_count(
        store: &DownloadSubmissionStore,
        table: &str,
        column: &str,
        id: DownloadId,
    ) -> usize {
        SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            &format!("SELECT 1 AS present FROM {table} WHERE {column} = {{}}"),
            &[SqlArg::Text(id.to_string())],
        )
        .await
        .expect("fixture rows should be readable")
        .len()
    }

    #[tokio::test]
    async fn batched_title_lookups_match_the_per_title_lookups_across_chunks() {
        let store = store().await;
        // Enough titles to cross a bind chunk, each with one accepted grab.
        let title_ids: Vec<String> = (0..=DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE)
            .map(|index| format!("batch-title-{index:04}"))
            .collect();
        for (index, title_id) in title_ids.iter().enumerate() {
            let download_id = DownloadId::new();
            store
                .record_submission_with_identity(
                    submission(download_id, &format!("batch-job-{index:04}"), title_id),
                    submission_identity(download_id),
                    None,
                )
                .await
                .expect("the grab should persist");
        }
        // One unconfirmed intent, on a title outside the batch and on one in it.
        let unbound_in_batch = DownloadId::new();
        store
            .record_pending_submission(DownloadSubmission {
                title_id: title_ids[3].clone(),
                ..pending_intent(unbound_in_batch)
            })
            .await
            .expect("the intent should persist");
        store
            .record_pending_submission(pending_intent(DownloadId::new()))
            .await
            .expect("the intent should persist");

        let batched = store
            .list_for_titles(&title_ids)
            .await
            .expect("batched submissions should list");
        assert_eq!(batched.len(), title_ids.len());
        for title_id in &title_ids {
            let single = store
                .list_for_title(title_id)
                .await
                .expect("per-title submissions should list");
            let from_batch: Vec<_> = batched
                .iter()
                .filter(|submission| &submission.title_id == title_id)
                .map(|submission| submission.download_id)
                .collect();
            assert_eq!(
                from_batch,
                single
                    .iter()
                    .map(|submission| submission.download_id)
                    .collect::<Vec<_>>()
            );
        }

        let unbound = store
            .list_active_unbound_for_titles(&title_ids)
            .await
            .expect("batched unbound intents should list");
        assert_eq!(
            unbound
                .iter()
                .map(|submission| (submission.title_id.clone(), submission.download_id))
                .collect::<Vec<_>>(),
            vec![(title_ids[3].clone(), unbound_in_batch)],
            "only the batch's own unconfirmed intent is listed"
        );
    }

    #[tokio::test]
    async fn an_accepted_grab_binds_the_intent_it_recorded_before_submitting() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");
        let intents = store
            .list_active_unbound_for_title("title-1")
            .await
            .expect("unbound intents should list");
        assert_eq!(intents.len(), 1);
        assert_eq!(
            intents[0].purpose,
            DownloadSubmissionPurpose::AdditionalFile
        );

        let disposition = store
            .record_submission_with_identity(
                accepted(download_id),
                submission_identity(download_id),
                None,
            )
            .await
            .expect("acceptance should complete the intent");

        assert_eq!(disposition, CanonicalDownloadIdentityDisposition::Requested);
        assert_eq!(
            row_count(
                &store,
                "download_client_bindings",
                "download_id",
                download_id
            )
            .await,
            1
        );
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .expect("active binding should load"),
            Some(download_id)
        );
        let recorded = store
            .find_by_canonical_download_id(&download_id)
            .await
            .expect("submission should load")
            .expect("the intent becomes the submission");
        assert_eq!(recorded.download_client_item_id, "job-1");
        assert_eq!(recorded.download_client_id.as_deref(), Some("primary"));
        assert_eq!(recorded.download_client_type, "qbittorrent");
        assert_eq!(recorded.purpose, DownloadSubmissionPurpose::AdditionalFile);
        assert!(
            store
                .list_active_unbound_for_title("title-1")
                .await
                .expect("unbound intents should list")
                .is_empty()
        );
    }

    /// The client took the job and the queue check recorded it before the
    /// grab was: the grab owns it, passwords and seed goals included, and
    /// leaves nothing behind that would hold its title.
    #[tokio::test]
    async fn a_grab_takes_over_its_job_seen_before_it_was_recorded() {
        let store = store().await;
        *store.encryption_key.write().unwrap() =
            Some(crate::encryption::EncryptionKey::from_bytes([19; 32]));
        let registry = super::super::DownloadRegistryStore::new(store.datastore.clone());
        let requested_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(requested_id))
            .await
            .expect("the intent should persist");
        let mut passwords = scryer_application::DownloadPasswordCandidates::default();
        passwords.push("synthetic header");
        store
            .set_password_candidates(&requested_id, &passwords)
            .await
            .expect("the intent keeps its passwords");
        let scryer_application::ObservationResolution::Resolved {
            download_id: observed_id,
            newly_foreign: true,
            ..
        } = scryer_application::DownloadRegistryRepository::resolve_observation(
            &registry,
            &scryer_application::ObservedClientJob {
                locator: ClientJobLocator::from_submission(&accepted(requested_id)),
                wire_token: None,
                observed_name: None,
                observed_at: Utc::now(),
            },
        )
        .await
        .expect("the queue check records the job")
        else {
            panic!("a job without a token is recorded as a foreign download");
        };

        let disposition = store
            .record_submission_with_identity(
                accepted(requested_id),
                submission_identity(requested_id),
                Some(goals(1.5, None)),
            )
            .await
            .expect("the accepted grab is recorded");

        assert_eq!(
            disposition,
            CanonicalDownloadIdentityDisposition::ClaimedObserved {
                download_id: observed_id,
            }
        );
        let recorded = store
            .find_by_canonical_download_id(&observed_id)
            .await
            .expect("submission should load")
            .expect("the grab is recorded under the observed id");
        assert_eq!(recorded.title_id, "title-1");
        assert_eq!(
            store.password_candidates(&observed_id).await.unwrap(),
            passwords
        );
        assert_eq!(
            store
                .get_seed_goals_by_canonical_download_id(&observed_id)
                .await
                .expect("seed goals should load")
                .and_then(|goals| goals.seed_goal_ratio),
            Some(1.5)
        );
        assert!(
            store
                .list_active_unbound_for_title("title-1")
                .await
                .expect("unbound intents should list")
                .is_empty()
        );
        assert_eq!(row_count(&store, "downloads", "id", requested_id).await, 0);
    }

    #[tokio::test]
    async fn a_grab_that_resolves_to_another_download_withdraws_its_own_intent() {
        let store = store().await;
        let existing_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(existing_id, "job-1", "title-1"),
                submission_identity(existing_id),
                None,
            )
            .await
            .expect("the existing download should persist");
        let requested_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(requested_id))
            .await
            .expect("the intent should persist");

        let disposition = store
            .record_submission_with_identity(
                accepted(requested_id),
                submission_identity(requested_id),
                None,
            )
            .await
            .expect("acceptance should resolve to the existing job");

        assert_eq!(
            disposition,
            CanonicalDownloadIdentityDisposition::AdoptedExisting {
                download_id: existing_id,
            }
        );
        assert!(
            store
                .list_active_unbound_for_title("title-1")
                .await
                .expect("unbound intents should list")
                .is_empty()
        );
        for (table, column) in [
            ("download_submissions", "id"),
            ("download_client_bindings", "download_id"),
            ("downloads", "id"),
        ] {
            assert_eq!(
                row_count(&store, table, column, requested_id).await,
                0,
                "{table}"
            );
        }
        assert_eq!(
            row_count(
                &store,
                "download_client_bindings",
                "download_id",
                existing_id
            )
            .await,
            1
        );
    }

    #[tokio::test]
    async fn withdrawing_removes_only_an_intent_no_client_job_has_bound() {
        let store = store().await;
        let refused_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(refused_id))
            .await
            .expect("the intent should persist");
        store
            .withdraw_pending_submission(&refused_id)
            .await
            .expect("a refused intent should withdraw");
        for (table, column) in [
            ("download_submissions", "id"),
            ("download_client_bindings", "download_id"),
            ("downloads", "id"),
        ] {
            assert_eq!(
                row_count(&store, table, column, refused_id).await,
                0,
                "{table}"
            );
        }

        let accepted_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(accepted_id))
            .await
            .expect("the intent should persist");
        store
            .record_submission_with_identity(
                accepted(accepted_id),
                submission_identity(accepted_id),
                None,
            )
            .await
            .expect("acceptance should complete the intent");
        store
            .withdraw_pending_submission(&accepted_id)
            .await
            .expect("withdrawing a bound intent is a no-op");
        assert!(
            store
                .find_by_canonical_download_id(&accepted_id)
                .await
                .expect("submission should load")
                .is_some()
        );
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .expect("active binding should load"),
            Some(accepted_id)
        );
    }

    /// The download queue observer resolving a job by the grab's wire token,
    /// the way it binds a pending intent before the client answers the submit.
    async fn observe_by_token(
        store: &DownloadSubmissionStore,
        download_id: DownloadId,
        item_id: &str,
    ) -> scryer_application::ObservationResolution {
        use scryer_application::DownloadRegistryRepository;
        super::super::DownloadRegistryStore::new(store.datastore.clone())
            .resolve_observation(&scryer_application::ObservedClientJob {
                locator: ClientJobLocator::new(Some("primary"), "qbittorrent", item_id),
                wire_token: Some(download_id.to_wire()),
                observed_name: Some("Release job-1".to_string()),
                observed_at: Utc::now(),
            })
            .await
            .expect("the observer should resolve the job")
    }

    async fn binding_native_item_id(
        store: &DownloadSubmissionStore,
        download_id: DownloadId,
    ) -> Option<String> {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT native_item_id FROM download_client_bindings WHERE download_id = {}",
            &[SqlArg::Text(download_id.to_string())],
        )
        .await
        .expect("binding should read")
        .expect("binding should exist")
        .opt_text("native_item_id")
        .expect("native item id should decode")
    }

    async fn backdate_submission(
        store: &DownloadSubmissionStore,
        download_id: DownloadId,
        submitted_at: chrono::DateTime<Utc>,
    ) {
        SqlRuntime::execute_write(
            &store.datastore,
            "backdate_fixture_submission",
            "UPDATE download_submissions SET submitted_at = {} WHERE id = {}",
            vec![
                SqlArg::Timestamp(submitted_at),
                SqlArg::Text(download_id.to_string()),
            ],
        )
        .await
        .expect("the fixture submission should backdate");
    }

    #[tokio::test]
    async fn unconfirmed_intents_list_across_titles_by_submission_age() {
        let store = store().await;
        let now = Utc::now();
        let stale_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(stale_id))
            .await
            .expect("the stale intent should persist");
        backdate_submission(&store, stale_id, now - chrono::Duration::hours(1)).await;
        let ambiguous_id = DownloadId::new();
        store
            .record_ambiguous_submission(submission(ambiguous_id, "", "title-2"))
            .await
            .expect("the ambiguous submit should persist");
        backdate_submission(&store, ambiguous_id, now - chrono::Duration::minutes(30)).await;
        let fresh_id = DownloadId::new();
        store
            .record_pending_submission(DownloadSubmission {
                title_id: "title-3".to_string(),
                ..pending_intent(fresh_id)
            })
            .await
            .expect("the fresh intent should persist");
        let accepted_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(accepted_id, "job-9", "title-1"),
                submission_identity(accepted_id),
                None,
            )
            .await
            .expect("the accepted grab should persist");
        backdate_submission(&store, accepted_id, now - chrono::Duration::hours(2)).await;

        let listed = store
            .list_active_unbound_submitted_before(now - chrono::Duration::minutes(15))
            .await
            .expect("unconfirmed intents should list")
            .into_iter()
            .map(|intent| {
                (
                    intent.submission.download_id,
                    intent.submission.title_id,
                    // Seconds behind `now`, rounded: storage precision varies.
                    intent
                        .submitted_at
                        .map(|at| ((now - at).num_milliseconds() as f64 / 1000.0).round() as i64),
                )
            })
            .collect::<Vec<_>>();

        assert_eq!(
            listed,
            vec![
                (stale_id, "title-1".to_string(), Some(3600)),
                (ambiguous_id, "title-2".to_string(), Some(1800)),
            ],
            "only unbound intents older than the cutoff list, oldest first, each with its submission time; a fresh intent and a bound grab do not"
        );
    }

    #[tokio::test]
    async fn releasing_an_unconfirmed_intent_ends_its_binding_and_stamps_the_download_terminal() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");

        assert!(
            store
                .release_unconfirmed_submission(&download_id)
                .await
                .expect("the release should succeed"),
            "an unbound intent is released"
        );

        assert!(
            store
                .list_active_unbound_for_title("title-1")
                .await
                .expect("unbound intents should list")
                .is_empty(),
            "a released intent no longer holds its title"
        );
        assert!(
            store
                .list_active_unbound_submitted_before(Utc::now() + chrono::Duration::minutes(1))
                .await
                .expect("unconfirmed intents should list")
                .is_empty()
        );
        let binding = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT ended_at FROM download_client_bindings WHERE download_id = {}",
            &[SqlArg::Text(download_id.to_string())],
        )
        .await
        .expect("binding should read")
        .expect("the ended binding is kept");
        assert!(
            binding
                .opt_text("ended_at")
                .expect("ended_at should decode")
                .is_some()
        );
        let download = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT terminal_at FROM downloads WHERE id = {}",
            &[SqlArg::Text(download_id.to_string())],
        )
        .await
        .expect("download should read")
        .expect("the download row is kept");
        assert!(
            download
                .opt_text("terminal_at")
                .expect("terminal_at should decode")
                .is_some(),
            "ending the binding finishes the download, as end_binding does"
        );
        assert!(
            !store
                .release_unconfirmed_submission(&download_id)
                .await
                .expect("a repeated release should succeed"),
            "a second release changes nothing"
        );
    }

    #[tokio::test]
    async fn an_intent_the_observer_bound_is_neither_unconfirmed_nor_released() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");
        backdate_submission(&store, download_id, Utc::now() - chrono::Duration::hours(1)).await;
        observe_by_token(&store, download_id, "job-1").await;

        assert!(
            store
                .list_active_unbound_submitted_before(Utc::now())
                .await
                .expect("unconfirmed intents should list")
                .is_empty(),
            "a bound intent is confirmed"
        );
        assert!(
            !store
                .release_unconfirmed_submission(&download_id)
                .await
                .expect("the release should succeed"),
            "a bound intent is never released"
        );
        assert_eq!(
            binding_native_item_id(&store, download_id).await.as_deref(),
            Some("job-1")
        );
    }

    #[tokio::test]
    async fn acceptance_after_the_observer_bound_the_intent_to_the_same_job_succeeds() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");
        assert_eq!(
            observe_by_token(&store, download_id, "job-1").await,
            scryer_application::ObservationResolution::Resolved {
                download_id,
                newly_foreign: false,
                attached: true,
            }
        );

        let disposition = store
            .record_submission_with_identity(
                accepted(download_id),
                submission_identity(download_id),
                None,
            )
            .await
            .expect("acceptance of the job the observer already bound should succeed");

        assert_eq!(disposition, CanonicalDownloadIdentityDisposition::Requested);
        assert_eq!(
            row_count(
                &store,
                "download_client_bindings",
                "download_id",
                download_id
            )
            .await,
            1
        );
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .expect("active binding should load"),
            Some(download_id)
        );
        let recorded = store
            .find_by_canonical_download_id(&download_id)
            .await
            .expect("submission should load")
            .expect("the intent becomes the submission");
        assert_eq!(recorded.download_client_item_id, "job-1");
        assert_eq!(recorded.purpose, DownloadSubmissionPurpose::AdditionalFile);
    }

    /// The observer bound the intent to one client job and the client then
    /// answered the submit with another. That is a genuine conflict: the claim
    /// fails and the observer's binding stands. Before the fix the same
    /// failure surfaced as a raw primary-key violation from the fallback
    /// insert (retried once, then returned); it now names the conflict.
    #[tokio::test]
    async fn acceptance_after_the_observer_bound_the_intent_to_another_job_fails() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");
        observe_by_token(&store, download_id, "job-observed").await;

        let error = store
            .record_submission_with_identity(
                accepted(download_id),
                submission_identity(download_id),
                None,
            )
            .await
            .expect_err("a binding held by another client job must not be overwritten");

        assert!(
            !super::super::unique_violation::is_unique_violation(&error),
            "the conflict should be reported, not raised as a key violation: {error}"
        );
        assert!(
            error
                .to_string()
                .contains("already bound to another client job"),
            "unexpected error: {error}"
        );
        assert_eq!(
            binding_native_item_id(&store, download_id).await.as_deref(),
            Some("job-observed")
        );
    }

    /// The race window the postgres lane hit: the observer commits its binding
    /// after the claim looked the locator up and found it unbound. Sqlite's
    /// writer gate cannot interleave the two, so the claim's binding step runs
    /// directly against a row the observer already bound.
    #[tokio::test]
    async fn binding_step_accepts_a_row_already_bound_to_the_same_locator() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");
        observe_by_token(&store, download_id, "job-1").await;

        for claim in [
            // Acceptance: the bind-the-intent update matches the bound row.
            BindingClaim::Submission(download_id),
            // No update step: the fallback insert finds the row and re-reads it.
            BindingClaim::Observation(Some(download_id)),
        ] {
            SqlRuntime::run_in_transaction(&store.datastore, "bind_step_test", move |tx| {
                Box::pin(async move {
                    bind_download_to_locator_tx(tx, &download_id, &identity(), claim, Utc::now())
                        .await
                })
            })
            .await
            .unwrap_or_else(|error| panic!("{claim:?} should bind the same locator: {error}"));
        }

        assert_eq!(
            row_count(
                &store,
                "download_client_bindings",
                "download_id",
                download_id
            )
            .await,
            1
        );
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &identity())
                .await
                .expect("active binding should load"),
            Some(download_id)
        );
    }

    #[tokio::test]
    async fn binding_step_fallback_insert_rejects_a_row_bound_to_another_locator() {
        let store = store().await;
        let download_id = DownloadId::new();
        store
            .record_pending_submission(pending_intent(download_id))
            .await
            .expect("the intent should persist");
        observe_by_token(&store, download_id, "job-observed").await;

        let error = SqlRuntime::run_in_transaction(&store.datastore, "bind_step_test", move |tx| {
            Box::pin(async move {
                bind_download_to_locator_tx(
                    tx,
                    &download_id,
                    &identity(),
                    BindingClaim::Observation(Some(download_id)),
                    Utc::now(),
                )
                .await
            })
        })
        .await
        .expect_err("a row bound to another job is a conflict");

        assert!(
            !super::super::unique_violation::is_unique_violation(&error),
            "the fallback insert must not raise a key violation: {error}"
        );
        assert_eq!(
            binding_native_item_id(&store, download_id).await.as_deref(),
            Some("job-observed")
        );
    }

    #[tokio::test]
    async fn ambiguous_submissions_are_unbound_durable_rows_and_hidden_from_legacy_readers() {
        let store = store().await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_clients (id, name) VALUES ({}, {})",
            &[
                SqlArg::Text("primary".to_string()),
                SqlArg::Text("Primary SAB".to_string()),
            ],
        )
        .await
        .expect("client fixture should insert");
        let first = scryer_domain::download_identity::DownloadId::parse(
            "00000000-0000-4000-8000-000000000001",
        )
        .expect("fixed UUID should parse");
        let second = scryer_domain::download_identity::DownloadId::parse(
            "00000000-0000-4000-8000-000000000002",
        )
        .expect("fixed UUID should parse");

        store
            .record_ambiguous_submission(ambiguous_submission(first))
            .await
            .expect("first ambiguous mutation should persist");
        store
            .record_ambiguous_submission(ambiguous_submission(first))
            .await
            .expect("retrying the same ambiguous mutation should be idempotent");
        store
            .record_ambiguous_submission(ambiguous_submission(second))
            .await
            .expect("a later ambiguous mutation must coexist");

        let rows = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT id, download_client_item_id FROM download_submissions
             WHERE title_id = {} ORDER BY id",
            &[SqlArg::Text("title-ambiguous".to_string())],
        )
        .await
        .expect("ambiguous rows should be readable directly");
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0].text("id").expect("first id"), first.to_string());
        assert_eq!(rows[1].text("id").expect("second id"), second.to_string());
        assert!(rows.iter().all(|row| {
            row.opt_text("download_client_item_id")
                .expect("nullable item id")
                .is_none()
        }));

        let bindings = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT download_id, client_config_id, client_type_snapshot,
                    client_name_snapshot, native_item_id, ended_at
             FROM download_client_bindings ORDER BY download_id",
            &[],
        )
        .await
        .expect("unbound bindings should persist with the rows");
        assert_eq!(bindings.len(), 2);
        for binding in &bindings {
            assert_eq!(
                binding.opt_text("client_config_id").expect("config"),
                Some("primary".to_string())
            );
            assert_eq!(
                binding.opt_text("client_type_snapshot").expect("type"),
                Some("sabnzbd".to_string())
            );
            assert_eq!(
                binding.opt_text("client_name_snapshot").expect("name"),
                Some("Primary SAB".to_string())
            );
            assert_eq!(binding.opt_text("native_item_id").expect("native id"), None);
            assert_eq!(binding.opt_text("ended_at").expect("ended at"), None);
        }
        let downloads = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT id, origin FROM downloads ORDER BY id",
            &[],
        )
        .await
        .expect("canonical downloads should persist with the rows");
        assert_eq!(downloads.len(), 2);
        assert!(
            downloads
                .iter()
                .all(|row| { row.text("origin").expect("origin") == "scryer_submission" })
        );

        assert!(
            store
                .list_for_title("title-ambiguous")
                .await
                .expect("legacy title reader should succeed")
                .is_empty()
        );
        let unresolved = store
            .list_active_unbound_for_title("title-ambiguous")
            .await
            .expect("canonical ambiguity reader should succeed");
        assert_eq!(unresolved.len(), 2);
        assert_eq!(unresolved[0].download_id, first);
        assert_eq!(unresolved[1].download_id, second);
        assert!(
            store
                .find_by_title_and_request_signature(
                    "title-ambiguous",
                    "ambiguous-signature",
                    DownloadSubmissionPurpose::Standard,
                    &SubmissionScope::Title,
                )
                .await
                .expect("legacy dedupe reader should succeed")
                .is_none()
        );
    }

    #[tokio::test]
    async fn accepted_sab_style_submission_keeps_its_preallocated_row_id() {
        let store = store().await;
        let download_id = scryer_domain::download_identity::DownloadId::parse(
            "00000000-0000-4000-8000-000000000003",
        )
        .expect("fixed UUID should parse");
        let mut submission = ambiguous_submission(download_id);
        submission.download_client_item_id = "SABnzbd_nzo_1".to_string();
        store
            .record_submission_with_identity(
                submission,
                DownloadSubmissionIdentity {
                    download_id: Some("SABnzbd_nzo_1".to_string()),
                },
                None,
            )
            .await
            .expect("accepted SAB-style submission should persist");
        let stored = store
            .find_by_client_item_id(&ClientJobLocator::new(
                Some("primary"),
                "sabnzbd",
                "SABnzbd_nzo_1",
            ))
            .await
            .expect("stored submission should load")
            .expect("accepted submission should be present");
        assert_eq!(stored.download_id, download_id);
    }

    #[tokio::test]
    async fn download_id_submission_lookup_reads_the_canonical_row() {
        let store = store().await;
        let canonical_download_id = DownloadId::new();
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                download_client_item_id, download_id
             ) VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text(canonical_download_id.to_string()),
                SqlArg::Text("title-canonical".to_string()),
                SqlArg::Text("series".to_string()),
                SqlArg::Text("primary".to_string()),
                SqlArg::Text("nzbget".to_string()),
                SqlArg::Text("canonical-bound-job".to_string()),
                SqlArg::Text("canonical-overloaded-id".to_string()),
            ],
        )
        .await
        .expect("canonical submission fixture should insert");

        let resolved = store
            .list_by_download_id_for_download(
                Some(&canonical_download_id),
                Some("primary"),
                "nzbget",
                "legacy-overloaded-id",
            )
            .await
            .expect("canonical-first lookup should succeed");

        assert_eq!(resolved.len(), 1);
        assert_eq!(resolved[0].download_id, canonical_download_id);
        assert_eq!(resolved[0].title_id, "title-canonical");
    }

    /// A torrent grabbed for two titles has the same client job id twice. The
    /// newest grab answers a read of one, in whatever order the rows were
    /// written, and grabs of the same instant are ordered by id.
    #[tokio::test]
    async fn a_client_job_grabbed_twice_reads_newest_grab_first() {
        const FIRST: &str = "00000000-0000-4000-8000-0000000000a1";
        const SECOND: &str = "00000000-0000-4000-8000-0000000000a2";
        const THIRD: &str = "00000000-0000-4000-8000-0000000000a3";
        const HASH: &str = "0123456789abcdef0123456789abcdef01234567";
        let rows = [
            (FIRST, "title-first", "2026-01-02T03:04:05Z"),
            (SECOND, "title-second", "2026-01-03T03:04:05Z"),
            (THIRD, "title-third", "2026-01-03T03:04:05Z"),
        ];
        let locator = ClientJobLocator::new(Some("primary"), "qbittorrent", HASH);
        for order in [[0, 1, 2], [2, 1, 0]] {
            let store = store().await;
            for (id, title_id, submitted_at) in order.map(|index| rows[index]) {
                SqlRuntime::execute(
                    store.datastore.read_exec(),
                    "INSERT INTO download_submissions (
                        id, title_id, facet, download_client_id, download_client_type,
                        download_client_item_id, download_id, submitted_at
                     ) VALUES ({}, {}, {}, {}, {}, {}, {}, {})",
                    &[
                        SqlArg::Text(id.to_string()),
                        SqlArg::Text(title_id.to_string()),
                        SqlArg::Text("movie".to_string()),
                        SqlArg::Text("primary".to_string()),
                        SqlArg::Text("qbittorrent".to_string()),
                        SqlArg::Text(HASH.to_string()),
                        SqlArg::Text(HASH.to_string()),
                        SqlArg::Text(submitted_at.to_string()),
                    ],
                )
                .await
                .expect("grab fixture should insert");
            }

            let listed = store
                .list_by_client_item_id(&locator)
                .await
                .expect("grabs should list");
            assert_eq!(
                listed
                    .iter()
                    .map(|submission| submission.title_id.as_str())
                    .collect::<Vec<_>>(),
                ["title-third", "title-second", "title-first"]
            );
            let newest = store
                .find_by_client_item_id(&locator)
                .await
                .expect("grab should load")
                .expect("grab should exist");
            assert_eq!(newest.title_id, "title-third");
        }
        let store = store().await;
        assert!(
            store
                .list_by_client_item_id(&locator)
                .await
                .expect("an unknown job lists")
                .is_empty()
        );
    }

    /// The import-rejection blocklist writer resolves the grab-time infohash
    /// through this lookup. The name comparison is Rust normalization, never
    /// SQL, so a differently-cased release title still matches — and a title
    /// with no matching submission degrades to `None`, a name-only block.
    #[tokio::test]
    async fn title_release_lookup_resolves_the_grab_time_infohash() {
        let store = store().await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_submissions (
                id, title_id, facet, download_client_id, download_client_type,
                source_title, info_hash
             ) VALUES ({}, {}, {}, {}, {}, {}, {})",
            &[
                SqlArg::Text("submission-hash".to_string()),
                SqlArg::Text("title-hash".to_string()),
                SqlArg::Text("series".to_string()),
                SqlArg::Text("primary".to_string()),
                SqlArg::Text("qbittorrent".to_string()),
                SqlArg::Text("Show.S01E01.1080p.WEB-DL".to_string()),
                SqlArg::Text("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa".to_string()),
            ],
        )
        .await
        .expect("submission fixture should insert");

        let matched = store
            .find_info_hash_for_title_release("title-hash", "show.s01e01.1080p.web-dl")
            .await
            .expect("lookup should succeed");
        assert_eq!(
            matched.as_deref(),
            Some("aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa")
        );

        let other_title = store
            .find_info_hash_for_title_release("title-other", "show.s01e01.1080p.web-dl")
            .await
            .expect("lookup should succeed");
        assert_eq!(other_title, None, "the hash is scoped to its title");

        let other_name = store
            .find_info_hash_for_title_release("title-hash", "other.release.name")
            .await
            .expect("lookup should succeed");
        assert_eq!(other_name, None, "an unmatched name is a name-only block");
    }

    #[tokio::test]
    async fn tracked_state_stub_creation_mints_registry_row_and_active_binding() {
        let store = store().await;
        let locator = ClientJobLocator::new(Some("primary"), "nzbget", "unseen-job");

        store
            .update_tracked_state(&locator, "ignored")
            .await
            .expect("tracked-state stub should persist");

        let row = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT d.id, d.origin, b.download_id AS binding_download_id, s.tracked_state
             FROM downloads d
             JOIN download_client_bindings b ON b.download_id = d.id
             JOIN download_submissions s ON s.id = d.id
             WHERE b.ended_at IS NULL
               AND COALESCE(b.client_config_id, '') = {}
               AND b.client_type_snapshot = {}
               AND b.native_item_id = {}",
            &[
                SqlArg::Text("primary".to_string()),
                SqlArg::Text("nzbget".to_string()),
                SqlArg::Text("unseen-job".to_string()),
            ],
        )
        .await
        .expect("registry row should load")
        .expect("registry row should exist");

        assert_eq!(row.text("origin").expect("origin"), "foreign_observation");
        assert_eq!(
            row.text("id").expect("download id"),
            row.text("binding_download_id")
                .expect("binding download id")
        );
        assert_eq!(row.text("tracked_state").expect("tracked state"), "ignored");
    }

    /// The row `TrackedDownloadService::resolve_title` records for an admitted
    /// client job with no Scryer submission.
    fn observation_stub(item_id: &str) -> DownloadSubmission {
        DownloadSubmission {
            download_id: DownloadId::new(),
            title_id: String::new(),
            facet: String::new(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "qbittorrent".to_string(),
            download_client_item_id: item_id.to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: None,
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Orphan,
            purpose: DownloadSubmissionPurpose::Standard,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    async fn download_origin(store: &DownloadSubmissionStore, download_id: &DownloadId) -> String {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT origin FROM downloads WHERE id = {}",
            &[SqlArg::Text(download_id.to_string())],
        )
        .await
        .expect("download should read")
        .expect("download should exist")
        .text("origin")
        .expect("origin should decode")
    }

    /// Poll-time observation binds a foreign job first; the tracker's stub row
    /// for it must adopt that identity without claiming Scryer provenance.
    #[tokio::test]
    async fn observation_stub_adopts_a_foreign_binding_without_claiming_scryer_provenance() {
        let store = store().await;
        let locator = ClientJobLocator::new(Some("primary"), "qbittorrent", "foreign-job");
        let foreign_download_id = DownloadId::new();
        insert_committed_winner(&store, &foreign_download_id, &locator).await;

        store
            .record_submission(observation_stub("foreign-job"))
            .await
            .expect("observation stub should persist");

        assert_eq!(
            download_origin(&store, &foreign_download_id).await,
            "foreign_observation"
        );
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &locator)
                .await
                .expect("active binding should load"),
            Some(foreign_download_id)
        );
        assert_eq!(count_rows(&store, "downloads").await, 1);
        assert_eq!(count_rows(&store, "download_client_bindings").await, 1);
        let stub = store
            .find_by_client_item_id(&locator)
            .await
            .expect("stub lookup should succeed")
            .expect("stub row should share the foreign identity");
        assert_eq!(stub.download_id, foreign_download_id);
        assert!(stub.title_id.is_empty());
    }

    #[tokio::test]
    async fn observation_stub_on_an_unbound_locator_mints_a_foreign_observation() {
        let store = store().await;
        let locator = ClientJobLocator::new(Some("primary"), "qbittorrent", "unseen-job");
        let stub = observation_stub("unseen-job");
        let stub_download_id = stub.download_id;

        store
            .record_submission(stub)
            .await
            .expect("observation stub should persist");

        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &locator)
                .await
                .expect("active binding should load"),
            Some(stub_download_id)
        );
        assert_eq!(
            download_origin(&store, &stub_download_id).await,
            "foreign_observation"
        );
        let first_observed_at = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT first_observed_at FROM downloads WHERE id = {}",
            &[SqlArg::Text(stub_download_id.to_string())],
        )
        .await
        .expect("download should read")
        .expect("download should exist")
        .opt_text("first_observed_at")
        .expect("first_observed_at should decode");
        assert!(first_observed_at.is_some());
    }

    /// The observation carve-out is the stub shape only: an orphan row that
    /// carries release metadata is Scryer's own interactive grab.
    #[tokio::test]
    async fn orphan_grab_with_release_metadata_still_claims_scryer_provenance() {
        let store = store().await;
        let locator = ClientJobLocator::new(Some("primary"), "qbittorrent", "grabbed-job");
        let bound_download_id = DownloadId::new();
        insert_committed_winner(&store, &bound_download_id, &locator).await;
        let mut orphan_grab = submission(DownloadId::new(), "grabbed-job", "");
        orphan_grab.scope = SubmissionScope::Orphan;
        orphan_grab.purpose = DownloadSubmissionPurpose::OperatorQueued;
        assert!(!orphan_grab.is_observation_stub());

        store
            .record_submission(orphan_grab)
            .await
            .expect("orphan grab should persist");

        assert_eq!(
            download_origin(&store, &bound_download_id).await,
            "scryer_submission"
        );
    }

    /// A manual import writes its title onto an unlinked grab's row, so the
    /// row then reads as title-scoped; its purpose still says it was grabbed
    /// without a title.
    #[tokio::test]
    async fn an_unlinked_grab_keeps_its_purpose_after_a_manual_import_attributes_it() {
        let store = store().await;
        let download_id = DownloadId::new();
        let mut unlinked = submission(download_id, "unlinked-job", "");
        unlinked.scope = SubmissionScope::Orphan;
        unlinked.purpose = DownloadSubmissionPurpose::OperatorUnlinked;
        store
            .record_submission(unlinked)
            .await
            .expect("unlinked grab should persist");

        store
            .set_download_cleanup_attribution(&download_id, "title-1", "series")
            .await
            .expect("attribute the manual import");

        let row = store
            .find_by_canonical_download_id(&download_id)
            .await
            .expect("read the row")
            .expect("row exists");
        assert_eq!(row.title_id, "title-1");
        assert_eq!(row.scope, SubmissionScope::Title);
        assert_eq!(row.purpose, DownloadSubmissionPurpose::OperatorUnlinked);
    }

    #[tokio::test]
    async fn failed_identity_state_uses_the_canonical_key_and_preserves_compatibility_columns() {
        let store = store().await;
        let canonical_download_id = DownloadId::new();
        let identity = DownloadSubmissionIdentity {
            download_id: Some("legacy-failure-id".to_string()),
        };
        let source_identity = ClientJobLocator::new(Some("primary"), "nzbget", "legacy-failed-job");

        store
            .record_identity_tracked_state_for_download(
                Some(&canonical_download_id),
                &identity,
                Some(&source_identity),
                "failed",
                Some("import_gate_rejected"),
                Some("failure detail"),
            )
            .await
            .expect("failed state should persist");

        let row = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT identity_key, canonical_download_id, download_id
             FROM download_identity_states
             LIMIT 1",
            &[],
        )
        .await
        .expect("failed state row should load")
        .expect("failed state row should exist");

        assert_eq!(
            row.text("identity_key").expect("canonical identity key"),
            format!("download:{canonical_download_id}")
        );
        assert_eq!(
            row.opt_text("canonical_download_id")
                .expect("canonical column"),
            Some(canonical_download_id.to_string())
        );
        assert_eq!(
            row.opt_text("download_id").expect("legacy download id"),
            Some("legacy-failure-id".to_string())
        );
    }

    #[tokio::test]
    async fn import_blocked_submissions_page_by_id_with_their_recorded_folder() {
        let store = store().await;
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "ALTER TABLE imports ADD COLUMN created_at TEXT",
            &[],
        )
        .await
        .unwrap();
        let mut ids = [DownloadId::new(), DownloadId::new(), DownloadId::new()];
        ids.sort_by_key(ToString::to_string);
        for (index, id) in ids.iter().enumerate() {
            store
                .record_submission(submission(*id, &format!("blocked-job-{index}"), "title-1"))
                .await
                .unwrap();
            let state = if index == 2 {
                "downloading"
            } else {
                "import_blocked"
            };
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "UPDATE download_submissions SET tracked_state = {} WHERE id = {}",
                &[SqlArg::Text(state.into()), SqlArg::Text(id.to_string())],
            )
            .await
            .unwrap();
        }
        for (import_id, created_at, dir) in [
            (
                "import-old",
                "2026-01-01T00:00:00Z",
                "/downloads/Fixture.Old",
            ),
            (
                "import-new",
                "2026-01-02T00:00:00Z",
                "/downloads/Fixture.Blocked.Job",
            ),
        ] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "INSERT INTO imports (id, canonical_download_id, payload_json, created_at)
                 VALUES ({}, {}, {}, {})",
                &[
                    SqlArg::Text(import_id.into()),
                    SqlArg::Text(ids[0].to_string()),
                    SqlArg::Text(serde_json::json!({"completed": {"dest_dir": dir}}).to_string()),
                    SqlArg::Text(created_at.into()),
                ],
            )
            .await
            .unwrap();
        }

        let listed = store
            .list_import_blocked_submissions(None, 10)
            .await
            .unwrap();
        assert_eq!(
            listed
                .iter()
                .map(|row| (row.download_id, row.output_dir.clone()))
                .collect::<Vec<_>>(),
            vec![
                (ids[0], Some("/downloads/Fixture.Blocked.Job".to_string())),
                (ids[1], None),
            ]
        );
        assert_eq!(listed[0].source.item_id, "blocked-job-0");
        let next = store
            .list_import_blocked_submissions(Some(&ids[0]), 1)
            .await
            .unwrap();
        assert_eq!(
            next.iter().map(|row| row.download_id).collect::<Vec<_>>(),
            vec![ids[1]]
        );
        assert!(
            store
                .list_import_blocked_submissions(Some(&ids[1]), 10)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn an_import_blocked_job_goes_missing_only_when_released() {
        use scryer_application::ClientPresenceTransition;
        let store = store().await;
        let id = DownloadId::new();
        let submission = submission(id, "blocked-job", "title-1");
        store.record_submission(submission.clone()).await.unwrap();
        let source = ClientJobLocator::from_submission(&submission);
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &DownloadSubmissionIdentity::default(),
                Some(&source),
                "import_blocked",
                None,
                None,
            )
            .await
            .unwrap();
        store
            .update_tracked_state(&source, "import_blocked")
            .await
            .unwrap();
        let mut transition = ClientPresenceTransition {
            download_id: id,
            source: source.clone(),
            identity: DownloadSubmissionIdentity::default(),
            expected_state: Some("import_blocked".into()),
            state: TrackedDownloadState::Missing,
            reason: Some("DOWNLOAD_CLIENT_ITEM_MISSING".into()),
            detail: Some("durable-event-intent".into()),
            scopes: Vec::new(),
            release_import_blocked: false,
        };
        assert!(!store.transition_client_presence(&transition).await.unwrap());
        assert_eq!(
            store.get_tracked_state(&source).await.unwrap().as_deref(),
            Some("import_blocked")
        );
        transition.release_import_blocked = true;
        assert!(store.transition_client_presence(&transition).await.unwrap());
        assert_eq!(
            store.get_tracked_state(&source).await.unwrap().as_deref(),
            Some("missing")
        );
    }

    #[tokio::test]
    async fn client_presence_transition_is_atomic_and_preserves_superseding_outcomes() {
        use scryer_application::{
            AcquisitionScopeState, AcquisitionScopeStatus, ClientPresenceScopeUpdate,
            ClientPresenceTransition,
        };
        let store = store().await;
        let id = DownloadId::new();
        let submission = submission(id, "presence-job", "title-1");
        store.record_submission(submission.clone()).await.unwrap();
        SqlRuntime::execute(store.datastore.read_exec(),
            "CREATE TABLE wanted_items (id TEXT PRIMARY KEY, status TEXT, grabbed_release TEXT CHECK(grabbed_release != 'reject'), updated_at TEXT)", &[]).await.unwrap();
        SqlRuntime::execute(store.datastore.read_exec(),
            "INSERT INTO wanted_items (id, status, grabbed_release) VALUES ('scope-1', 'grabbed', 'original')", &[]).await.unwrap();
        let previous = AcquisitionScopeState {
            id: "scope-1".into(),
            title_id: "title-1".into(),
            title_name: None,
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: None,
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: "movie".into(),
            status: AcquisitionScopeStatus::Grabbed,
            last_search_at: None,
            grabbed_release: Some("original".into()),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: Utc::now().to_rfc3339(),
            updated_at: Utc::now().to_rfc3339(),
        };
        let mut transition = ClientPresenceTransition {
            download_id: id,
            source: ClientJobLocator::from_submission(&submission),
            identity: DownloadSubmissionIdentity::default(),
            expected_state: None,
            state: TrackedDownloadState::Missing,
            reason: Some("DOWNLOAD_CLIENT_ITEM_MISSING".into()),
            detail: Some("durable-event-intent".into()),
            scopes: vec![ClientPresenceScopeUpdate {
                previous,
                status: AcquisitionScopeStatus::Wanted,
                grabbed_release: "reject".into(),
            }],
            release_import_blocked: false,
        };
        // A failed scope write cannot leave the canonical marker or submission half transitioned.
        assert!(store.transition_client_presence(&transition).await.is_err());
        assert_eq!(
            store
                .get_identity_tracked_state_for_download(
                    Some(&id),
                    &transition.identity,
                    Some(&transition.source)
                )
                .await
                .unwrap(),
            None
        );
        assert_eq!(
            store.get_tracked_state(&transition.source).await.unwrap(),
            None
        );
        transition.scopes[0].grabbed_release = "retained".into();
        assert!(store.transition_client_presence(&transition).await.unwrap());
        assert_eq!(
            store
                .get_tracked_state(&transition.source)
                .await
                .unwrap()
                .as_deref(),
            Some("missing")
        );
        let scope = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT status, grabbed_release FROM wanted_items WHERE id = 'scope-1'",
            &[],
        )
        .await
        .unwrap()
        .unwrap();
        assert_eq!(scope.text("status").unwrap(), "wanted");
        assert_eq!(scope.text("grabbed_release").unwrap(), "retained");
        transition.expected_state = Some("missing".into());
        transition.state = TrackedDownloadState::Downloading;
        transition.scopes[0].previous.status = AcquisitionScopeStatus::Wanted;
        transition.scopes[0].previous.grabbed_release = Some("retained".into());
        transition.scopes[0].status = AcquisitionScopeStatus::Grabbed;
        for protected in [
            "ignored",
            "imported",
            "failed",
            "import_pending",
            "importing",
            "import_blocked",
            "imported_seeding",
        ] {
            // An outcome wins after the observer read Missing, before it writes.
            store
                .record_identity_tracked_state_for_download(
                    Some(&id),
                    &transition.identity,
                    Some(&transition.source),
                    protected,
                    None,
                    None,
                )
                .await
                .unwrap();
            assert!(
                !store.transition_client_presence(&transition).await.unwrap(),
                "{protected}"
            );
            let scope = SqlRuntime::fetch_optional(
                store.datastore.read_exec(),
                "SELECT status FROM wanted_items WHERE id = 'scope-1'",
                &[],
            )
            .await
            .unwrap()
            .unwrap();
            assert_eq!(scope.text("status").unwrap(), "wanted");
            assert_eq!(
                store
                    .get_tracked_state(&transition.source)
                    .await
                    .unwrap()
                    .as_deref(),
                Some("missing")
            );
        }

        // A row that only counts stalled import passes is no outcome: the job
        // can still go missing from it, though it never reads as downloading.
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &transition.identity,
                Some(&transition.source),
                "import_pending",
                Some(scryer_application::STALLED_IMPORT_PASSES_TRACKED_STATE_REASON),
                Some("2"),
            )
            .await
            .unwrap();
        transition.expected_state = Some("import_pending".into());
        transition.scopes.clear();
        assert!(!store.transition_client_presence(&transition).await.unwrap());
        transition.state = TrackedDownloadState::Missing;
        assert!(store.transition_client_presence(&transition).await.unwrap());
        assert_eq!(
            store
                .get_identity_tracked_state_for_download(
                    Some(&id),
                    &transition.identity,
                    Some(&transition.source)
                )
                .await
                .unwrap()
                .as_deref(),
            Some("missing")
        );
    }

    #[tokio::test]
    async fn a_token_less_identity_state_round_trips_on_the_canonical_download_id() {
        // Plugin download clients omit the legacy wire token entirely. The row
        // is keyed by the canonical download id, so it is written with a NULL
        // `download_id` and still reads back on the restart path.
        let store = store().await;
        let canonical_download_id = DownloadId::new();
        let identity = DownloadSubmissionIdentity { download_id: None };
        let source_identity = ClientJobLocator::new(Some("primary"), "plugin", "plugin-job");

        store
            .record_identity_tracked_state_for_download(
                Some(&canonical_download_id),
                &identity,
                Some(&source_identity),
                "failed",
                Some("import_gate_rejected"),
                Some("failure detail"),
            )
            .await
            .expect("token-less state should persist");

        let row = SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            "SELECT identity_key, canonical_download_id, download_id
             FROM download_identity_states
             LIMIT 1",
            &[],
        )
        .await
        .expect("token-less state row should load")
        .expect("token-less state row should exist");
        assert_eq!(
            row.text("identity_key").expect("canonical identity key"),
            format!("download:{canonical_download_id}")
        );
        assert_eq!(
            row.opt_text("canonical_download_id")
                .expect("canonical column"),
            Some(canonical_download_id.to_string())
        );
        assert_eq!(
            row.opt_text("download_id").expect("legacy download id"),
            None
        );

        assert_eq!(
            store
                .get_identity_tracked_state_for_download(
                    Some(&canonical_download_id),
                    &identity,
                    Some(&source_identity),
                )
                .await
                .expect("token-less state should read back"),
            Some("failed".to_string())
        );
        assert_eq!(
            store
                .get_identity_tracked_state_reason_for_download(
                    Some(&canonical_download_id),
                    &identity,
                    Some(&source_identity),
                )
                .await
                .expect("token-less reason should read back"),
            Some("import_gate_rejected".to_string())
        );
        assert_eq!(
            store
                .get_identity_tracked_state_detail_for_download(
                    Some(&canonical_download_id),
                    &identity,
                    Some(&source_identity),
                )
                .await
                .expect("token-less detail should read back"),
            Some("failure detail".to_string())
        );
    }

    #[tokio::test]
    async fn deleting_identity_states_for_downloads_removes_only_those_downloads_rows() {
        let store = store().await;
        let retired = DownloadId::new();
        let kept = DownloadId::new();
        for (download_id, item_id) in [(retired, "retired-job"), (kept, "kept-job")] {
            store
                .record_identity_tracked_state_for_download(
                    Some(&download_id),
                    &submission_identity(download_id),
                    Some(&ClientJobLocator::new(
                        Some("primary"),
                        "qbittorrent",
                        item_id,
                    )),
                    "imported",
                    None,
                    None,
                )
                .await
                .expect("identity state should persist");
        }
        let state_for = |download_id: DownloadId| {
            let store = store.clone();
            async move {
                store
                    .get_identity_tracked_state_for_download(
                        Some(&download_id),
                        &submission_identity(download_id),
                        None,
                    )
                    .await
                    .expect("identity state should read")
            }
        };
        assert_eq!(state_for(retired).await.as_deref(), Some("imported"));

        let deleted = store
            .delete_identity_tracked_states_for_downloads(&[retired, retired])
            .await
            .expect("identity states should delete");

        assert_eq!(deleted, 1);
        assert_eq!(state_for(retired).await, None);
        assert_eq!(state_for(kept).await.as_deref(), Some("imported"));
        assert_eq!(count_rows(&store, "download_identity_states").await, 1);
        assert_eq!(
            store
                .delete_identity_tracked_states_for_downloads(&[])
                .await
                .expect("an empty set deletes nothing"),
            0
        );
    }

    /// Verbatim sqlite text for the 0180 active-locator index, as `repo_err`
    /// flattens sqlx failures into `AppError::Repository`.
    const ACTIVE_LOCATOR_VIOLATION: &str = "error returned from database: (code: 2067) UNIQUE \
         constraint failed: index 'idx_download_client_bindings_active_locator_unique'";
    const FOREIGN_KEY_VIOLATION: &str = "error returned from database: (code: 787) FOREIGN KEY \
         constraint failed";

    /// The 0180 index the claim's binding insert races on. The shared fixture
    /// omits it, so the retry tests add it verbatim.
    async fn create_active_locator_unique_index(store: &DownloadSubmissionStore) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "CREATE UNIQUE INDEX idx_download_client_bindings_active_locator_unique
                 ON download_client_bindings(client_config_id, client_type_snapshot, native_item_id)
                 WHERE native_item_id IS NOT NULL
                   AND ended_at IS NULL",
            &[],
        )
        .await
        .expect("active-locator unique index should be created");
    }

    async fn count_rows(store: &DownloadSubmissionStore, table: &str) -> i64 {
        SqlRuntime::fetch_optional(
            store.datastore.read_exec(),
            &format!("SELECT COUNT(*) AS row_count FROM {table}"),
            &[],
        )
        .await
        .expect("count should read")
        .expect("count should return a row")
        .i64("row_count")
        .expect("count should decode")
    }

    async fn insert_committed_winner(
        store: &DownloadSubmissionStore,
        download_id: &DownloadId,
        locator: &ClientJobLocator,
    ) {
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO downloads (id, origin, created_at) VALUES ({}, 'foreign_observation', {})",
            &[
                SqlArg::Text(download_id.to_string()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("winner download should insert");
        SqlRuntime::execute(
            store.datastore.read_exec(),
            "INSERT INTO download_client_bindings (
                download_id, client_config_id, client_type_snapshot, client_name_snapshot,
                native_item_id, created_at, last_seen_at, ended_at
             ) VALUES ({}, {}, {}, NULL, {}, {}, {}, NULL)",
            &[
                SqlArg::Text(download_id.to_string()),
                SqlArg::OptText(locator.client_id.clone()),
                SqlArg::Text(locator.client_type.clone()),
                SqlArg::Text(locator.item_id.clone()),
                SqlArg::Timestamp(Utc::now()),
                SqlArg::Timestamp(Utc::now()),
            ],
        )
        .await
        .expect("winner binding should insert");
    }

    /// The losing claimant's whole transaction is gone by the time the
    /// violation surfaces, so the wrapper must re-run the operation from the
    /// top rather than patch anything up in place.
    ///
    /// Sqlite serializes writers behind the store's writer gate, so the race
    /// cannot be lost there for real; the first attempt's failure is injected
    /// after a genuine claim so the rollback is observable.
    #[tokio::test]
    async fn a_claim_that_loses_the_locator_race_reruns_in_a_fresh_transaction() {
        let store = store().await;
        create_active_locator_unique_index(&store).await;
        let locator = ClientJobLocator::new(Some("primary"), "qbittorrent", "raced-job");
        let attempts = Arc::new(AtomicUsize::new(0));

        let claimed = run_in_transaction_retrying_unique_violation(
            &store.datastore,
            "claim_retry_test",
            |tx| {
                let locator = locator.clone();
                let attempts = Arc::clone(&attempts);
                Box::pin(async move {
                    let claimed = claim_or_create_binding_download_id_tx(
                        tx,
                        &locator,
                        BindingClaim::Observation(None),
                    )
                    .await?;
                    if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                        return Err(AppError::repository_failure(
                            scryer_application::RepositoryErrorKind::UniqueViolation,
                            ACTIVE_LOCATOR_VIOLATION.to_string(),
                        ));
                    }
                    Ok(claimed)
                })
            },
        )
        .await
        .expect("the retry should claim the locator");

        assert_eq!(attempts.load(Ordering::SeqCst), 2, "exactly one retry");
        // The losing attempt minted its own download and binding; both rolled
        // back, so only the retry's rows survive.
        assert_eq!(count_rows(&store, "downloads").await, 1);
        assert_eq!(count_rows(&store, "download_client_bindings").await, 1);
        assert_eq!(
            active_binding_download_id(store.datastore.read_exec(), &locator)
                .await
                .expect("active binding should load"),
            Some(claimed)
        );
    }

    /// The retry adopts the winner through the claim's ordinary
    /// already-bound-locator branch — there is no special-case recovery path,
    /// and no second identity is minted.
    #[tokio::test]
    async fn a_claim_retry_adopts_the_winner_that_committed_the_locator() {
        let store = store().await;
        create_active_locator_unique_index(&store).await;
        let locator = ClientJobLocator::new(Some("primary"), "qbittorrent", "raced-job");
        let winner = DownloadId::new();
        insert_committed_winner(&store, &winner, &locator).await;
        let attempts = Arc::new(AtomicUsize::new(0));

        let claimed = run_in_transaction_retrying_unique_violation(
            &store.datastore,
            "claim_retry_test",
            |tx| {
                let locator = locator.clone();
                let attempts = Arc::clone(&attempts);
                Box::pin(async move {
                    if attempts.fetch_add(1, Ordering::SeqCst) == 0 {
                        // This claimant read the locator as unbound before the
                        // winner committed, so its insert lost the race.
                        return Err(AppError::repository_failure(
                            scryer_application::RepositoryErrorKind::UniqueViolation,
                            ACTIVE_LOCATOR_VIOLATION.to_string(),
                        ));
                    }
                    claim_or_create_binding_download_id_tx(
                        tx,
                        &locator,
                        BindingClaim::Observation(None),
                    )
                    .await
                })
            },
        )
        .await
        .expect("the retry should adopt the winner");

        assert_eq!(attempts.load(Ordering::SeqCst), 2);
        assert_eq!(claimed, winner);
        assert_eq!(count_rows(&store, "downloads").await, 1);
        assert_eq!(count_rows(&store, "download_client_bindings").await, 1);
    }

    #[tokio::test]
    async fn a_second_unique_violation_surfaces_the_error_instead_of_spinning() {
        let store = store().await;
        let attempts = Arc::new(AtomicUsize::new(0));

        let error = run_in_transaction_retrying_unique_violation::<DownloadId, _>(
            &store.datastore,
            "claim_retry_test",
            |_tx| {
                let attempts = Arc::clone(&attempts);
                Box::pin(async move {
                    attempts.fetch_add(1, Ordering::SeqCst);
                    Err(AppError::repository_failure(
                        scryer_application::RepositoryErrorKind::UniqueViolation,
                        ACTIVE_LOCATOR_VIOLATION.to_string(),
                    ))
                })
            },
        )
        .await
        .expect_err("a persistent conflict must not be swallowed");

        assert_eq!(attempts.load(Ordering::SeqCst), 2, "exactly one retry");
        let (AppError::Repository(message) | AppError::RepositoryFailure { message, .. }) = error
        else {
            panic!("the original repository error should surface");
        };
        assert_eq!(message, ACTIVE_LOCATOR_VIOLATION);
    }

    #[tokio::test]
    async fn a_failure_that_is_not_a_unique_violation_is_never_retried() {
        let store = store().await;
        let attempts = Arc::new(AtomicUsize::new(0));

        let error = run_in_transaction_retrying_unique_violation::<DownloadId, _>(
            &store.datastore,
            "claim_retry_test",
            |_tx| {
                let attempts = Arc::clone(&attempts);
                Box::pin(async move {
                    attempts.fetch_add(1, Ordering::SeqCst);
                    // Deliberately not "database is locked": the sqlite busy
                    // retries inside `run_in_transaction` own that one.
                    Err(AppError::Repository(FOREIGN_KEY_VIOLATION.to_string()))
                })
            },
        )
        .await
        .expect_err("an unrelated failure must propagate");

        assert_eq!(attempts.load(Ordering::SeqCst), 1, "no retry");
        let (AppError::Repository(message) | AppError::RepositoryFailure { message, .. }) = error
        else {
            panic!("the original repository error should surface");
        };
        assert_eq!(message, FOREIGN_KEY_VIOLATION);
    }

    /// The history query inlines its terminal states so `LIMIT` cuts an
    /// already-filtered set. Every variant is listed here on purpose: a new
    /// `TrackedDownloadState` that is terminal has to be added to both this
    /// list and the SQL, and this test is what says so.
    #[test]
    fn terminal_history_states_match_the_domain_definition() {
        let mut expected = [
            TrackedDownloadState::Downloading,
            TrackedDownloadState::ImportPending,
            TrackedDownloadState::Importing,
            TrackedDownloadState::Imported,
            TrackedDownloadState::ImportedSeeding,
            TrackedDownloadState::ImportBlocked,
            TrackedDownloadState::FailedPending,
            TrackedDownloadState::Failed,
            TrackedDownloadState::ImportDismissed,
            TrackedDownloadState::Ignored,
        ]
        .into_iter()
        .filter(|state| state.is_terminal())
        .map(TrackedDownloadState::as_str)
        .collect::<Vec<_>>();
        expected.sort_unstable();

        let mut actual = TERMINAL_HISTORY_TRACKED_STATES.to_vec();
        actual.sort_unstable();
        assert_eq!(actual, expected);

        for state in TERMINAL_HISTORY_TRACKED_STATES {
            assert!(
                TERMINAL_DOWNLOAD_HISTORY_SQL.contains(&format!("'{state}'")),
                "the history query must filter on {state}"
            );
        }
    }

    #[tokio::test]
    async fn terminal_history_rows_project_finished_downloads_only() {
        let store = store().await;
        let imported_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(imported_id, "job-1", "title-1"),
                submission_identity(imported_id),
                None,
            )
            .await
            .expect("imported submission should persist");
        let live_id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(live_id, "job-2", "title-1"),
                submission_identity(live_id),
                None,
            )
            .await
            .expect("live submission should persist");

        store
            .update_tracked_state(
                &ClientJobLocator::new(Some("primary"), "qbittorrent", "job-1"),
                TrackedDownloadState::Imported.as_str(),
            )
            .await
            .expect("terminal state should persist");
        store
            .update_tracked_state(
                &ClientJobLocator::new(Some("primary"), "qbittorrent", "job-2"),
                TrackedDownloadState::Downloading.as_str(),
            )
            .await
            .expect("live state should persist");

        let rows = store
            .list_terminal_download_history_rows(50)
            .await
            .expect("terminal history rows should read");

        assert_eq!(
            rows.iter().map(|row| row.download_id).collect::<Vec<_>>(),
            vec![imported_id],
            "only the finished download is durable history"
        );
        let row = &rows[0];
        assert_eq!(row.tracked_state, TrackedDownloadState::Imported.as_str());
        assert_eq!(row.title_id.as_deref(), Some("title-1"));
        assert_eq!(row.download_client_item_id.as_deref(), Some("job-1"));
        assert_eq!(row.client_type.as_deref(), Some("qbittorrent"));
        assert_eq!(row.source_title.as_deref(), Some("Release job-1"));
        assert_eq!(row.size_bytes, Some(123));
    }

    #[tokio::test]
    async fn cleanup_resolves_only_unambiguous_legacy_clients_and_persists_the_binding() {
        for client_count in [0, 1, 2] {
            let store = store().await;
            let id = DownloadId::new();
            let mut legacy = submission(id, "legacy-job", "title-1");
            legacy.download_client_id = Some(String::new());
            store
                .record_submission_with_identity(legacy, submission_identity(id), None)
                .await
                .unwrap();
            // Model the legacy migration's canonical binding with no config ID.
            SqlRuntime::execute_write(&store.datastore, "test_legacy_binding",
                "INSERT INTO download_client_bindings (download_id, client_config_id, client_type_snapshot, native_item_id, created_at)
                 VALUES ({}, '', 'qbittorrent', 'legacy-job', {})",
                vec![SqlArg::Text(id.to_string()), SqlArg::Timestamp(Utc::now())]).await.unwrap();
            for n in 0..client_count {
                SqlRuntime::execute_write(&store.datastore, "test_client",
                    "INSERT INTO download_clients (id, name, client_type) VALUES ({}, {}, 'qbittorrent')",
                    vec![SqlArg::Text(format!("client-{n}")), SqlArg::Text(format!("Client {n}"))]).await.unwrap();
            }
            store
                .record_identity_tracked_state_for_download(
                    Some(&id),
                    &submission_identity(id),
                    Some(&ClientJobLocator::new(None, "qbittorrent", "legacy-job")),
                    "imported",
                    None,
                    None,
                )
                .await
                .unwrap();
            let DownloadCleanupClaim::Claimed(record) =
                store.claim_download_cleanup(&id).await.unwrap()
            else {
                panic!("legacy intent should remain durable even when ownership is ambiguous");
            };
            assert_eq!(
                record.client_id,
                if client_count == 1 { "client-0" } else { "" }
            );
            let binding = SqlRuntime::fetch_optional(
                store.datastore.read_exec(),
                "SELECT client_config_id FROM download_client_bindings WHERE download_id = {}",
                &[SqlArg::Text(id.to_string())],
            )
            .await
            .unwrap()
            .unwrap();
            assert_eq!(
                blank_to_none(binding.opt_text("client_config_id").unwrap()),
                (client_count == 1).then(|| "client-0".to_string())
            );
            // A row already enqueued by an older build must also heal on claim.
            if client_count == 1 {
                SqlRuntime::execute_write(&store.datastore, "test_old_intent",
                    "UPDATE download_cleanup SET client_id = '', lease_until = NULL WHERE download_id = {}",
                    vec![SqlArg::Text(id.to_string())]).await.unwrap();
                let reopened = DownloadSubmissionStore::new(store.datastore.clone());
                let DownloadCleanupClaim::Claimed(recovered) =
                    reopened.claim_download_cleanup(&id).await.unwrap()
                else {
                    panic!("claim");
                };
                assert_eq!(recovered.client_id, "client-0");
            }
        }
    }

    #[tokio::test]
    async fn abandoned_seeding_cleanup_is_never_due_or_claimed_again() {
        let store = store().await;
        let id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(id, "seeding-job", "title-1"),
                submission_identity(id),
                None,
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                Some(&identity()),
                "imported_seeding",
                None,
                None,
            )
            .await
            .unwrap();
        assert!(store.has_pending_download_cleanup(&id).await.unwrap());
        assert_eq!(store.list_due_download_cleanup(100).await.unwrap().len(), 1);

        store
            .finish_download_cleanup(&id, "cleanup_abandoned", true, 0, 0, Some("title deleted"))
            .await
            .unwrap();

        assert!(!store.has_pending_download_cleanup(&id).await.unwrap());
        store.seed_download_cleanup(100).await.unwrap();
        assert!(
            store
                .list_due_download_cleanup(100)
                .await
                .unwrap()
                .is_empty()
        );
        match store.claim_download_cleanup(&id).await.unwrap() {
            DownloadCleanupClaim::Settled { outcome } => assert_eq!(outcome, "cleanup_abandoned"),
            _ => panic!("a settled cleanup row must not be claimed again"),
        }
    }

    #[tokio::test]
    async fn reassigning_a_download_moves_its_submission_links_and_pending_cleanup() {
        let store = store().await;
        let moved = DownloadId::new();
        let bystander = DownloadId::new();
        let mut moved_submission = submission(moved, "job-moved", "title-source");
        moved_submission.scope = SubmissionScope::EpisodeSet {
            episode_ids: vec![
                "source-episode-1".to_string(),
                "source-episode-2".to_string(),
            ],
        };
        let mut bystander_submission = submission(bystander, "job-bystander", "title-bystander");
        bystander_submission.scope = SubmissionScope::Episode {
            episode_id: "bystander-episode-1".to_string(),
        };
        for (download_id, item_id, submission) in [
            (moved, "job-moved", moved_submission),
            (bystander, "job-bystander", bystander_submission),
        ] {
            store
                .record_submission_with_identity(submission, submission_identity(download_id), None)
                .await
                .unwrap();
            store
                .record_identity_tracked_state_for_download(
                    Some(&download_id),
                    &submission_identity(download_id),
                    Some(&ClientJobLocator::new(
                        Some("primary"),
                        "qbittorrent",
                        item_id,
                    )),
                    "imported_seeding",
                    None,
                    None,
                )
                .await
                .unwrap();
            assert!(
                store
                    .has_pending_download_cleanup(&download_id)
                    .await
                    .unwrap()
            );
        }

        let references = store
            .list_title_download_references("title-source")
            .await
            .unwrap();
        assert_eq!(
            references,
            vec![DownloadTitleReferences {
                download_id: moved,
                episode_id: None,
                collection_id: None,
                series_movie_link_id: None,
                episode_set_ids: vec![
                    "source-episode-1".to_string(),
                    "source-episode-2".to_string(),
                ],
            }]
        );

        let reassignment = DownloadTitleReassignment {
            source_title_id: "title-source".to_string(),
            destination_title_id: "title-destination".to_string(),
            destination_facet: "anime".to_string(),
            references: DownloadTitleReferences {
                episode_set_ids: vec![
                    "destination-episode-1".to_string(),
                    "destination-episode-2".to_string(),
                ],
                ..references[0].clone()
            },
        };
        assert!(
            store
                .reassign_download_to_title(&reassignment)
                .await
                .unwrap()
        );
        // The submission now belongs to the destination, so a repeated move
        // from the source finds nothing to change.
        assert!(
            !store
                .reassign_download_to_title(&reassignment)
                .await
                .unwrap()
        );

        assert!(
            store
                .list_for_title("title-source")
                .await
                .unwrap()
                .is_empty()
        );
        let destination = store.list_for_title("title-destination").await.unwrap();
        assert_eq!(destination.len(), 1);
        assert_eq!(destination[0].download_id, moved);
        assert_eq!(destination[0].facet, "anime");
        assert_eq!(
            destination[0].scope,
            SubmissionScope::EpisodeSet {
                episode_ids: vec![
                    "destination-episode-1".to_string(),
                    "destination-episode-2".to_string(),
                ],
            }
        );

        // The cleanup row is still pending, now attributed to the destination.
        assert!(store.has_pending_download_cleanup(&moved).await.unwrap());
        match store.claim_download_cleanup(&moved).await.unwrap() {
            DownloadCleanupClaim::Claimed(record) => {
                assert_eq!(record.title_id.as_deref(), Some("title-destination"));
                assert_eq!(record.facet.as_deref(), Some("anime"));
                assert_eq!(record.item_id, "job-moved");
            }
            _ => panic!("the moved download's cleanup must still be claimable"),
        }

        // Another title's download is untouched.
        assert_eq!(
            store
                .list_title_download_references("title-bystander")
                .await
                .unwrap(),
            vec![DownloadTitleReferences {
                download_id: bystander,
                episode_id: Some("bystander-episode-1".to_string()),
                collection_id: None,
                series_movie_link_id: None,
                episode_set_ids: Vec::new(),
            }]
        );
        match store.claim_download_cleanup(&bystander).await.unwrap() {
            DownloadCleanupClaim::Claimed(record) => {
                assert_eq!(record.title_id.as_deref(), Some("title-bystander"));
                assert_eq!(record.facet.as_deref(), Some("series"));
            }
            _ => panic!("another title's cleanup must stay pending"),
        }
    }

    #[tokio::test]
    async fn attribution_reopens_an_abandoned_cleanup_row() {
        let store = store().await;
        let id = DownloadId::new();
        let mut orphan = submission(id, "job-1", " ");
        orphan.facet.clear();
        store
            .record_submission_with_identity(orphan, submission_identity(id), None)
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                Some(&identity()),
                "imported",
                None,
                None,
            )
            .await
            .unwrap();
        let DownloadCleanupClaim::Claimed(_) = store.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("bound orphan must receive cleanup intent");
        };
        store
            .finish_download_cleanup(&id, "cleanup_abandoned", true, 0, 0, Some("unattributed"))
            .await
            .unwrap();
        assert_matches!(
            store.claim_download_cleanup(&id).await.unwrap(),
            DownloadCleanupClaim::Settled { .. }
        );
        store
            .set_download_cleanup_attribution(&id, "chosen-title", "movie")
            .await
            .unwrap();
        let DownloadCleanupClaim::Claimed(reopened) =
            store.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("attribution must reopen an abandoned row");
        };
        assert_eq!(reopened.title_id.as_deref(), Some("chosen-title"));
        assert_eq!(reopened.facet.as_deref(), Some("movie"));
        assert_eq!(reopened.attempts, 1);
    }

    #[tokio::test]
    async fn cleanup_preserves_manual_orphan_attribution_and_ignored_intents() {
        for state in ["imported", "ignored"] {
            let store = store().await;
            let id = DownloadId::new();
            let mut orphan = submission(id, "job-1", " ");
            orphan.facet.clear();
            store
                .record_submission_with_identity(orphan, submission_identity(id), None)
                .await
                .unwrap();
            if state == "imported" {
                store
                    .set_download_cleanup_attribution(&id, "chosen-title", "movie")
                    .await
                    .unwrap();
            }
            store
                .record_identity_tracked_state_for_download(
                    Some(&id),
                    &submission_identity(id),
                    Some(&identity()),
                    state,
                    None,
                    None,
                )
                .await
                .unwrap();
            let DownloadCleanupClaim::Claimed(record) =
                store.claim_download_cleanup(&id).await.unwrap()
            else {
                panic!("bound orphan must receive cleanup intent");
            };
            assert_eq!(record.tracked_state, state);
            if state == "imported" {
                assert_eq!(record.title_id.as_deref(), Some("chosen-title"));
                assert_eq!(record.facet.as_deref(), Some("movie"));
            } else {
                assert!(record.title_id.is_none());
                assert!(record.facet.is_none());
            }
            SqlRuntime::execute_write(
                &store.datastore,
                "test_legacy_cleanup",
                "DELETE FROM download_cleanup WHERE download_id = {}",
                vec![SqlArg::Text(id.to_string())],
            )
            .await
            .unwrap();
            let reopened = DownloadSubmissionStore::new(store.datastore.clone());
            reopened.seed_download_cleanup(100).await.unwrap();
            assert_eq!(
                reopened.list_due_download_cleanup(100).await.unwrap().len(),
                1
            );
        }
    }

    #[tokio::test]
    async fn cleanup_replays_settled_outcomes_after_restart() {
        for outcome in [
            "policy_retained",
            "handed_off",
            "seeding_entry_kept",
            "stalled_entry_kept",
        ] {
            let store = store().await;
            let id = DownloadId::new();
            store
                .record_submission_with_identity(
                    submission(id, "job-1", "title-1"),
                    submission_identity(id),
                    None,
                )
                .await
                .unwrap();
            store
                .record_identity_tracked_state_for_download(
                    Some(&id),
                    &submission_identity(id),
                    Some(&identity()),
                    "imported",
                    None,
                    None,
                )
                .await
                .unwrap();
            store
                .finish_download_cleanup(&id, outcome, true, 0, 0, None)
                .await
                .unwrap();
            let reopened = DownloadSubmissionStore::new(store.datastore.clone());
            assert_matches!(
                reopened.claim_download_cleanup(&id).await.unwrap(),
                DownloadCleanupClaim::Settled { outcome: saved } if saved == outcome
            );
            assert!(
                reopened
                    .list_due_download_cleanup(100)
                    .await
                    .unwrap()
                    .is_empty()
            );
        }
    }

    // A claim carries the delay a directly preceding retryable failure was
    // given, so the next failure can back off further; any other outcome in
    // between starts the ladder again.
    #[tokio::test]
    async fn claim_carries_the_previous_failure_retry_delay() {
        let store = store().await;
        let id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(id, "job-backoff", "title-1"),
                submission_identity(id),
                None,
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                Some(&identity()),
                "imported",
                None,
                None,
            )
            .await
            .unwrap();
        // Brings the row due again while keeping the delay it was given.
        async fn make_due(store: &DownloadSubmissionStore, id: DownloadId, delay: i64) {
            let finished = Utc::now() - chrono::Duration::seconds(delay + 60);
            SqlRuntime::execute_write(
                &store.datastore,
                "test_make_cleanup_due",
                "UPDATE download_cleanup SET updated_at = {}, next_attempt_at = {} WHERE download_id = {}",
                vec![
                    SqlArg::Timestamp(finished),
                    SqlArg::Timestamp(finished + chrono::Duration::seconds(delay)),
                    SqlArg::Text(id.to_string()),
                ],
            )
            .await
            .unwrap();
        }
        let DownloadCleanupClaim::Claimed(first) = store.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("cleanup must be claimed");
        };
        assert_eq!(first.previous_failure_retry_seconds, None);
        store
            .finish_download_cleanup(
                &id,
                "cleanup_failed",
                false,
                3_600,
                0,
                Some("client offline"),
            )
            .await
            .unwrap();
        make_due(&store, id, 3_600).await;
        let DownloadCleanupClaim::Claimed(retry) = store.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("the failed cleanup must be claimable once due");
        };
        assert_eq!(retry.previous_failure_retry_seconds, Some(3_600));
        store
            .finish_download_cleanup(&id, "seeding_hold", false, 300, 0, None)
            .await
            .unwrap();
        make_due(&store, id, 300).await;
        let DownloadCleanupClaim::Claimed(after_hold) =
            store.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("the held cleanup must be claimable once due");
        };
        assert_eq!(after_hold.previous_failure_retry_seconds, None);
    }

    #[tokio::test]
    async fn cleanup_intent_survives_retry_and_keeps_import_history() {
        let store = store().await;
        let id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(id, "job-1", "title-1"),
                submission_identity(id),
                None,
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                Some(&identity()),
                "imported",
                None,
                None,
            )
            .await
            .unwrap();
        let due = store.list_due_download_cleanup(100).await.unwrap();
        assert_eq!(due.len(), 1);
        assert_eq!(due[0].download_id, id);
        assert!(store.has_pending_download_cleanup(&id).await.unwrap());
        let DownloadCleanupClaim::Claimed(first) = store.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("cleanup must be claimed");
        };
        assert_eq!(first.attempts, 1);
        assert_matches!(
            store.claim_download_cleanup(&id).await.unwrap(),
            DownloadCleanupClaim::Deferred
        );
        store
            .checkpoint_download_cleanup_payload(&id, r#"{"payload_removed":true}"#)
            .await
            .unwrap();
        store
            .finish_download_cleanup(&id, "entry_failed", false, 0, 300, Some("client offline"))
            .await
            .unwrap();
        // Recreate the store over the same datastore, as after restarting its owner.
        let reopened = DownloadSubmissionStore::new(store.datastore.clone());
        let DownloadCleanupClaim::Claimed(retry) =
            reopened.claim_download_cleanup(&id).await.unwrap()
        else {
            panic!("retry must remain durable");
        };
        assert_eq!(retry.attempts, 2);
        assert_eq!(retry.history_offset, 300);
        assert_eq!(
            retry.payload_checkpoint.as_deref(),
            Some(r#"{"payload_removed":true}"#)
        );
        assert_eq!(retry.title_id.as_deref(), Some("title-1"));
        assert_eq!(
            reopened
                .list_terminal_download_history_rows(10)
                .await
                .unwrap()[0]
                .tracked_state,
            "imported"
        );
        reopened
            .finish_download_cleanup(&id, "removed", true, 0, 0, None)
            .await
            .unwrap();
        reopened.seed_download_cleanup(100).await.unwrap();
        assert!(!reopened.has_pending_download_cleanup(&id).await.unwrap());
        assert!(
            reopened
                .list_due_download_cleanup(100)
                .await
                .unwrap()
                .is_empty()
        );
    }

    /// A terminal download that lost its cleanup intent, with every change
    /// timestamp the seed reads pinned to `changed_at`.
    async fn missed_terminal_download(
        store: &DownloadSubmissionStore,
        item_id: &str,
        changed_at: chrono::DateTime<Utc>,
    ) -> DownloadId {
        let id = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(id, item_id, "title-1"),
                submission_identity(id),
                None,
            )
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                Some(&ClientJobLocator::new(
                    Some("primary"),
                    "qbittorrent",
                    item_id,
                )),
                "imported",
                None,
                None,
            )
            .await
            .unwrap();
        for sql in [
            "DELETE FROM download_cleanup WHERE download_id = {}",
            "UPDATE downloads SET created_at = {} WHERE id = {}",
            "UPDATE download_identity_states SET updated_at = {} WHERE canonical_download_id = {}",
            "UPDATE download_submissions SET tracked_state_at = {} WHERE id = {}",
        ] {
            let args = if sql.starts_with("DELETE") {
                vec![SqlArg::Text(id.to_string())]
            } else {
                vec![SqlArg::Timestamp(changed_at), SqlArg::Text(id.to_string())]
            };
            SqlRuntime::execute_write(&store.datastore, "missed_cleanup_fixture", sql, args)
                .await
                .unwrap();
        }
        id
    }

    async fn set_cleanup_seed_watermark(
        store: &DownloadSubmissionStore,
        changed_through: chrono::DateTime<Utc>,
        full_scan_at: chrono::DateTime<Utc>,
    ) {
        SqlRuntime::execute_write(
            &store.datastore,
            "cleanup_seed_watermark_fixture",
            "INSERT INTO download_cleanup_seed_state (id, changed_through, full_scan_at)
             VALUES (1, {}, {})
             ON CONFLICT(id) DO UPDATE SET changed_through = excluded.changed_through,
                 full_scan_at = excluded.full_scan_at",
            vec![
                SqlArg::Timestamp(changed_through),
                SqlArg::Timestamp(full_scan_at),
            ],
        )
        .await
        .unwrap();
    }

    async fn seeded_cleanup_ids(store: &DownloadSubmissionStore) -> Vec<DownloadId> {
        let mut ids = store
            .list_due_download_cleanup(100)
            .await
            .unwrap()
            .into_iter()
            .map(|record| record.download_id)
            .collect::<Vec<_>>();
        ids.sort_by_key(|id| id.to_string());
        ids
    }

    fn sorted(mut ids: Vec<DownloadId>) -> Vec<DownloadId> {
        ids.sort_by_key(|id| id.to_string());
        ids
    }

    #[tokio::test]
    async fn cleanup_seed_without_a_watermark_seeds_everything_already_eligible() {
        let store = store().await;
        let long_ago = Utc::now() - chrono::Duration::days(30);
        let first = missed_terminal_download(&store, "old-a", long_ago).await;
        let second = missed_terminal_download(&store, "old-b", long_ago).await;
        assert!(store.cleanup_seed_watermark().await.unwrap().is_none());

        store.seed_download_cleanup(100).await.unwrap();

        assert_eq!(
            seeded_cleanup_ids(&store).await,
            sorted(vec![first, second])
        );
        let watermark = store
            .cleanup_seed_watermark()
            .await
            .unwrap()
            .expect("a drained full pass records its watermark");
        assert_eq!(watermark.changed_through, watermark.full_scan_at);
    }

    #[tokio::test]
    async fn cleanup_seed_watermark_narrows_the_scan_but_seeds_later_changes() {
        let store = store().await;
        let now = Utc::now();
        let watermark = now - chrono::Duration::minutes(1);
        set_cleanup_seed_watermark(&store, watermark, watermark).await;
        // Unchanged since well before the watermark and its overlap.
        let untouched =
            missed_terminal_download(&store, "untouched", watermark - chrono::Duration::hours(1))
                .await;
        // Changed after the watermark.
        let changed = missed_terminal_download(&store, "changed", now).await;

        store.seed_download_cleanup(100).await.unwrap();
        assert_eq!(
            seeded_cleanup_ids(&store).await,
            vec![changed],
            "a narrowed pass examines only downloads changed since the watermark"
        );
        let advanced = store.cleanup_seed_watermark().await.unwrap().unwrap();
        assert!(advanced.changed_through >= now);
        assert_eq!(
            advanced.full_scan_at, watermark,
            "a narrowed pass is not a full pass"
        );

        // Once the full pass is stale the next seed reads every download.
        set_cleanup_seed_watermark(
            &store,
            advanced.changed_through,
            now - CLEANUP_SEED_FULL_SCAN_INTERVAL - chrono::Duration::minutes(1),
        )
        .await;
        store.seed_download_cleanup(100).await.unwrap();
        assert_eq!(
            seeded_cleanup_ids(&store).await,
            sorted(vec![untouched, changed])
        );
    }

    #[tokio::test]
    async fn cleanup_seed_overlap_covers_a_change_stamped_just_before_the_watermark() {
        let store = store().await;
        let watermark = Utc::now() - chrono::Duration::minutes(1);
        set_cleanup_seed_watermark(&store, watermark, watermark).await;
        let in_overlap = missed_terminal_download(
            &store,
            "in-overlap",
            watermark - CLEANUP_SEED_CHANGE_OVERLAP + chrono::Duration::seconds(30),
        )
        .await;
        let before_overlap = missed_terminal_download(
            &store,
            "before-overlap",
            watermark - CLEANUP_SEED_CHANGE_OVERLAP - chrono::Duration::minutes(1),
        )
        .await;

        store.seed_download_cleanup(100).await.unwrap();

        let seeded = seeded_cleanup_ids(&store).await;
        assert_eq!(seeded, vec![in_overlap]);
        assert!(!seeded.contains(&before_overlap));
    }

    #[tokio::test]
    async fn cleanup_seed_watermark_holds_until_a_pass_drains_its_candidates() {
        let store = store().await;
        let long_ago = Utc::now() - chrono::Duration::days(30);
        for index in 0..3 {
            missed_terminal_download(&store, &format!("page-{index}"), long_ago).await;
        }
        store.seed_download_cleanup(2).await.unwrap();
        assert_eq!(seeded_cleanup_ids(&store).await.len(), 2);
        assert!(
            store.cleanup_seed_watermark().await.unwrap().is_none(),
            "a full page may have left eligible rows behind"
        );
        store.seed_download_cleanup(2).await.unwrap();
        assert_eq!(seeded_cleanup_ids(&store).await.len(), 3);
        assert!(store.cleanup_seed_watermark().await.unwrap().is_some());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cleanup_seed_idle_narrowed_pass_takes_no_writer_transaction() {
        let store = store().await;
        let watermark = Utc::now() - chrono::Duration::minutes(1);
        set_cleanup_seed_watermark(&store, watermark, watermark).await;
        let stored = store.cleanup_seed_watermark().await.unwrap().unwrap();

        let recorder = WriterTransactionRecorder::default();
        {
            let _recording = metrics::set_default_local_recorder(&recorder);
            store.seed_download_cleanup(100).await.unwrap();
            store.seed_download_cleanup(100).await.unwrap();
        }
        assert!(seeded_cleanup_ids(&store).await.is_empty());
        assert_eq!(recorder.count("advance_download_cleanup_seed"), 0);
        assert_eq!(recorder.count("seed_download_cleanup"), 0);
        let idle = store.cleanup_seed_watermark().await.unwrap().unwrap();
        assert_eq!(
            idle.changed_through, stored.changed_through,
            "a narrowed pass that seeds nothing leaves its change bound alone"
        );
        assert_eq!(idle.full_scan_at, stored.full_scan_at);

        // A pass with work seeds and records its advance as before.
        let changed = missed_terminal_download(&store, "emberfall", Utc::now()).await;
        let before_work = Utc::now();
        let recorder = WriterTransactionRecorder::default();
        {
            let _recording = metrics::set_default_local_recorder(&recorder);
            store.seed_download_cleanup(100).await.unwrap();
        }
        assert_eq!(seeded_cleanup_ids(&store).await, vec![changed]);
        assert_eq!(recorder.count("seed_download_cleanup"), 1);
        assert_eq!(recorder.count("advance_download_cleanup_seed"), 1);
        let advanced = store.cleanup_seed_watermark().await.unwrap().unwrap();
        assert!(
            advanced.changed_through >= before_work,
            "a narrowed pass that seeds records the instant it started"
        );
        assert_eq!(advanced.full_scan_at, stored.full_scan_at);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cleanup_seed_full_pass_records_itself_even_when_it_seeds_nothing() {
        let store = store().await;
        let watermark = Utc::now() - chrono::Duration::minutes(1);
        let stale_full =
            Utc::now() - CLEANUP_SEED_FULL_SCAN_INTERVAL - chrono::Duration::minutes(1);
        set_cleanup_seed_watermark(&store, watermark, stale_full).await;
        let before = Utc::now();

        let recorder = WriterTransactionRecorder::default();
        {
            let _recording = metrics::set_default_local_recorder(&recorder);
            store.seed_download_cleanup(100).await.unwrap();
        }
        assert_eq!(recorder.count("advance_download_cleanup_seed"), 1);
        let full = store.cleanup_seed_watermark().await.unwrap().unwrap();
        assert!(full.full_scan_at >= before);
        assert_eq!(full.changed_through, full.full_scan_at);
    }

    #[test]
    fn cleanup_seed_falls_back_to_a_full_pass_when_the_watermark_is_not_trustworthy() {
        let now = Utc::now();
        let fresh = CleanupSeedWatermark {
            changed_through: now - chrono::Duration::minutes(1),
            full_scan_at: now - chrono::Duration::minutes(1),
        };
        assert_eq!(
            cleanup_seed_since(Some(&fresh), now),
            Some(fresh.changed_through - CLEANUP_SEED_CHANGE_OVERLAP)
        );
        assert_eq!(cleanup_seed_since(None, now), None);
        for watermark in [
            CleanupSeedWatermark {
                changed_through: now,
                full_scan_at: now - CLEANUP_SEED_FULL_SCAN_INTERVAL,
            },
            CleanupSeedWatermark {
                changed_through: now + chrono::Duration::minutes(1),
                full_scan_at: now,
            },
            CleanupSeedWatermark {
                changed_through: now,
                full_scan_at: now + chrono::Duration::minutes(1),
            },
        ] {
            assert_eq!(cleanup_seed_since(Some(&watermark), now), None);
        }
    }

    /// The selection before the latest identity state became a join: the same
    /// subquery written out twice.
    const CORRELATED_CLEANUP_SEED_SQL: &str = "SELECT d.id, COALESCE(
            (SELECT st.tracked_state FROM download_identity_states st
             WHERE st.canonical_download_id = d.id ORDER BY st.updated_at DESC, st.id DESC LIMIT 1),
            s.tracked_state) AS tracked_state
         FROM downloads d JOIN download_submissions s ON s.id = d.id
         LEFT JOIN download_client_bindings b ON b.download_id = d.id
         WHERE NOT EXISTS (SELECT 1 FROM download_cleanup c WHERE c.download_id = d.id)
           AND TRIM(COALESCE(b.native_item_id, s.download_client_item_id, '')) <> ''
           AND COALESCE(
            (SELECT st.tracked_state FROM download_identity_states st
             WHERE st.canonical_download_id = d.id ORDER BY st.updated_at DESC, st.id DESC LIMIT 1),
            s.tracked_state) IN ('imported', 'imported_seeding', 'failed', 'ignored')
         ORDER BY d.created_at, d.id LIMIT {}";

    #[tokio::test]
    async fn cleanup_seed_join_selects_exactly_what_the_correlated_query_did() {
        let store = store().await;
        let submission_states = [
            None,
            Some("imported"),
            Some("downloading"),
            Some("failed"),
            Some("ignored"),
            Some("imported_seeding"),
        ];
        let state_values = ["imported", "downloading", "failed", "queued", "ignored"];
        let base = Utc::now() - chrono::Duration::days(10);
        for index in 0..240usize {
            let id = DownloadId::new();
            let created_at = base + chrono::Duration::minutes((index % 17) as i64);
            let item = match index % 4 {
                0 => "NULL".to_string(),
                1 => "'  '".to_string(),
                _ => format!("'item-{index}'"),
            };
            let tracked = submission_states[index % submission_states.len()]
                .map_or("NULL".to_string(), |state| format!("'{state}'"));
            SqlRuntime::execute_write(
                &store.datastore,
                "seed_equivalence_fixture",
                "INSERT INTO downloads (id, origin, created_at) VALUES ({}, 'scryer_submission', {})",
                vec![SqlArg::Text(id.to_string()), SqlArg::Timestamp(created_at)],
            )
            .await
            .unwrap();
            SqlRuntime::execute_write(
                &store.datastore,
                "seed_equivalence_fixture",
                &format!(
                    "INSERT INTO download_submissions
                     (id, title_id, facet, download_client_type, download_client_item_id, tracked_state)
                     VALUES ({{}}, 'title-1', 'series', 'qbittorrent', {item}, {tracked})"
                ),
                vec![SqlArg::Text(id.to_string())],
            )
            .await
            .unwrap();
            if !index.is_multiple_of(3) {
                let native = match index % 5 {
                    0 => "NULL".to_string(),
                    1 => "''".to_string(),
                    _ => format!("'native-{index}'"),
                };
                SqlRuntime::execute_write(
                    &store.datastore,
                    "seed_equivalence_fixture",
                    &format!(
                        "INSERT INTO download_client_bindings (download_id, native_item_id, created_at)
                         VALUES ({{}}, {native}, {{}})"
                    ),
                    vec![SqlArg::Text(id.to_string()), SqlArg::Timestamp(created_at)],
                )
                .await
                .unwrap();
            }
            // Zero to three identity states, some sharing an updated_at so
            // the id tie-breaker decides.
            for state in 0..(index % 4) {
                let updated_at = base + chrono::Duration::hours(((index + state) % 3) as i64);
                SqlRuntime::execute_write(
                    &store.datastore,
                    "seed_equivalence_fixture",
                    "INSERT INTO download_identity_states
                     (id, identity_key, canonical_download_id, tracked_state, created_at, updated_at)
                     VALUES ({}, {}, {}, {}, {}, {})",
                    vec![
                        SqlArg::Text(format!("state-{index}-{state}")),
                        SqlArg::Text(format!("key-{index}-{state}")),
                        SqlArg::Text(id.to_string()),
                        SqlArg::Text(state_values[(index * 7 + state) % state_values.len()].into()),
                        SqlArg::Timestamp(updated_at),
                        SqlArg::Timestamp(updated_at),
                    ],
                )
                .await
                .unwrap();
            }
            if index.is_multiple_of(5) {
                SqlRuntime::execute_write(
                    &store.datastore,
                    "seed_equivalence_fixture",
                    "INSERT INTO download_cleanup
                     (download_id, client_id, client_type, item_id, tracked_state,
                      next_attempt_at, created_at, updated_at)
                     VALUES ({}, '', 'qbittorrent', 'x', 'imported', {}, {}, {})",
                    vec![
                        SqlArg::Text(id.to_string()),
                        SqlArg::Timestamp(created_at),
                        SqlArg::Timestamp(created_at),
                        SqlArg::Timestamp(created_at),
                    ],
                )
                .await
                .unwrap();
            }
        }

        let selection = |rows: Vec<SqlRow>| {
            rows.iter()
                .map(|row| {
                    (
                        row.text("id").unwrap(),
                        row.opt_text("tracked_state").unwrap(),
                    )
                })
                .collect::<Vec<_>>()
        };
        let mut compared = 0;
        for limit in [1i64, 7, 100, 1000] {
            let correlated = selection(
                SqlRuntime::fetch_all(
                    store.datastore.read_exec(),
                    CORRELATED_CLEANUP_SEED_SQL,
                    &[SqlArg::I64(limit)],
                )
                .await
                .unwrap(),
            );
            let joined = selection(
                SqlRuntime::fetch_all(
                    store.datastore.read_exec(),
                    &cleanup_seed_sql(false),
                    &[SqlArg::I64(limit)],
                )
                .await
                .unwrap(),
            );
            assert_eq!(joined, correlated, "limit {limit}");
            // Bounded below every fixture timestamp, the narrowed read is the
            // full one.
            let since = base - chrono::Duration::days(1);
            let narrowed = selection(
                SqlRuntime::fetch_all(
                    store.datastore.read_exec(),
                    &cleanup_seed_sql(true),
                    &[
                        SqlArg::Timestamp(since),
                        SqlArg::Timestamp(since),
                        SqlArg::Timestamp(since),
                        SqlArg::I64(limit),
                    ],
                )
                .await
                .unwrap(),
            );
            assert_eq!(narrowed, correlated, "limit {limit}");
            compared = correlated.len();
        }
        assert!(
            compared > 20,
            "the fixture must exercise the selection: {compared}"
        );
    }

    #[tokio::test]
    async fn cleanup_backfill_progresses_beyond_recent_history_and_excludes_incomplete_imports() {
        let store = store().await;
        for index in 0..105 {
            let id = DownloadId::new();
            store
                .record_submission_with_identity(
                    submission(id, &format!("old-{index}"), "title-1"),
                    submission_identity(id),
                    None,
                )
                .await
                .unwrap();
            // Simulate legacy terminal rows predating the cleanup migration.
            SqlRuntime::execute_write(
                &store.datastore,
                "legacy_fixture",
                "UPDATE download_submissions SET tracked_state = 'imported' WHERE id = {}",
                vec![SqlArg::Text(id.to_string())],
            )
            .await
            .unwrap();
            assert!(store.has_pending_download_cleanup(&id).await.unwrap());
        }
        let live = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(live, "incomplete", "title-1"),
                submission_identity(live),
                None,
            )
            .await
            .unwrap();
        store.seed_download_cleanup(100).await.unwrap();
        let first = store.list_due_download_cleanup(200).await.unwrap();
        assert_eq!(first.len(), 100);
        for record in first {
            store
                .finish_download_cleanup(&record.download_id, "removed", true, 0, 0, None)
                .await
                .unwrap();
        }
        store.seed_download_cleanup(100).await.unwrap();
        let remainder = store.list_due_download_cleanup(100).await.unwrap();
        assert_eq!(remainder.len(), 5);
        assert!(remainder.iter().all(|record| record.download_id != live));
    }

    #[tokio::test]
    async fn download_enrichment_chunked_states_match_individual_lookups() {
        let store = store().await;
        let mut expected = std::collections::HashMap::new();
        let mut requested = Vec::new();
        for (index, client) in [None, Some("primary"), Some("other-client")]
            .into_iter()
            .enumerate()
        {
            let id = DownloadId::new();
            let mut row = submission(id, "shared-native-id", "title-1");
            row.download_client_id = client.map(str::to_string);
            store.record_submission(row).await.unwrap();
            let locator = ClientJobLocator::new(client, "qbittorrent", "shared-native-id");
            if index == 1 {
                SqlRuntime::execute_write(
                    &store.datastore,
                    "legacy_fixture",
                    "UPDATE download_submissions SET tracked_state = 'imported' WHERE id = {}",
                    vec![SqlArg::Text(id.to_string())],
                )
                .await
                .unwrap();
            } else {
                store
                    .record_identity_tracked_state_for_download(
                        Some(&id),
                        &submission_identity(id),
                        Some(&locator),
                        "downloading",
                        None,
                        None,
                    )
                    .await
                    .unwrap();
            }
            expected.extend(
                store
                    .list_identity_tracked_states_for_client_items(std::slice::from_ref(&locator))
                    .await
                    .unwrap(),
            );
            requested.push(locator);
            for n in 0..DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE + 1 {
                requested.push(ClientJobLocator::new(
                    client,
                    "qbittorrent",
                    format!("missing-{index}-{n}"),
                ));
            }
        }
        let actual = store
            .list_identity_tracked_states_for_client_items(&requested)
            .await
            .unwrap();
        assert_eq!(actual.len(), 3);
        assert_eq!(
            actual
                .into_iter()
                .collect::<std::collections::HashMap<_, _>>(),
            expected
        );
    }

    #[tokio::test]
    async fn legacy_submission_tracked_state_backfills_a_missing_identity_state() {
        let store = store().await;
        let legacy = DownloadId::new();
        store
            .record_submission(submission(legacy, "legacy-job", "title-1"))
            .await
            .unwrap();
        // A row from before identity states existed: its only tracked state
        // lives on the submission itself.
        SqlRuntime::execute_write(
            &store.datastore,
            "legacy_fixture",
            "UPDATE download_submissions SET tracked_state = 'imported' WHERE id = {}",
            vec![SqlArg::Text(legacy.to_string())],
        )
        .await
        .unwrap();
        let modern = DownloadId::new();
        store
            .record_submission_with_identity(
                submission(modern, "modern-job", "title-1"),
                submission_identity(modern),
                None,
            )
            .await
            .unwrap();
        let modern_locator = ClientJobLocator::new(Some("primary"), "qbittorrent", "modern-job");
        store
            .record_identity_tracked_state_for_download(
                Some(&modern),
                &submission_identity(modern),
                Some(&modern_locator),
                "downloading",
                None,
                None,
            )
            .await
            .unwrap();

        let mut states = store
            .list_identity_tracked_states_for_client_items(&[
                ClientJobLocator::new(Some("primary"), "qbittorrent", "legacy-job"),
                modern_locator.clone(),
                ClientJobLocator::new(Some("primary"), "qbittorrent", "never-seen"),
            ])
            .await
            .unwrap();
        states.sort_by(|left, right| left.0.item_id.cmp(&right.0.item_id));
        assert_eq!(
            states,
            vec![
                (
                    ClientJobLocator::new(Some("primary"), "qbittorrent", "legacy-job"),
                    "imported".to_string()
                ),
                (modern_locator, "downloading".to_string()),
            ]
        );
    }

    #[tokio::test]
    async fn dismissed_import_survives_repository_reopen_without_enqueuing_cleanup() {
        let store = store().await;
        let id = DownloadId::new();
        let item = submission(id, "dismissed-job", "title-1");
        let locator = ClientJobLocator::from_submission(&item);
        let identity = submission_identity(id);
        store
            .record_submission_with_identity(item, identity.clone(), None)
            .await
            .unwrap();
        store
            .upsert_identity_tracked_state_for_download_returning_previous(
                IdentityTrackedStateTarget {
                    canonical_download_id: Some(&id),
                    identity: &identity,
                    source_identity: Some(&locator),
                },
                "import_dismissed",
                &["imported", "failed", "ignored"],
                None,
                None,
            )
            .await
            .unwrap();
        let reopened = DownloadSubmissionStore::new(store.datastore.clone());
        assert_eq!(
            reopened
                .get_identity_tracked_state_for_download(Some(&id), &identity, Some(&locator))
                .await
                .unwrap()
                .as_deref(),
            Some("import_dismissed")
        );
        assert!(
            reopened
                .list_due_download_cleanup(100)
                .await
                .unwrap()
                .is_empty()
        );
        // has_pending_download_cleanup means "not yet cleaned", even for an
        // active grab. Assert actual cleanup scheduling instead of completion.
        reopened.seed_download_cleanup(100).await.unwrap();
        assert!(
            SqlRuntime::fetch_optional(
                reopened.datastore.read_exec(),
                "SELECT download_id FROM download_cleanup WHERE download_id = {}",
                &[SqlArg::Text(id.to_string())],
            )
            .await
            .unwrap()
            .is_none()
        );
        let history = reopened
            .list_terminal_download_history_rows(100)
            .await
            .unwrap();
        assert!(
            history
                .iter()
                .any(|row| row.download_id == id && row.tracked_state == "import_dismissed")
        );
        // Resume is another durable state transition, not an import completion.
        reopened
            .record_identity_tracked_state_for_download(
                Some(&id),
                &identity,
                Some(&locator),
                "downloading",
                None,
                None,
            )
            .await
            .unwrap();
        assert_eq!(
            reopened
                .get_identity_tracked_state_for_download(Some(&id), &identity, Some(&locator))
                .await
                .unwrap()
                .as_deref(),
            Some("downloading")
        );
        assert!(
            reopened
                .list_due_download_cleanup(100)
                .await
                .unwrap()
                .is_empty()
        );
    }

    #[tokio::test]
    async fn cleanup_due_work_is_fair_and_a_restart_recovers_an_expired_lease() {
        let store = store().await;
        let mut rare_id = None;
        for index in 0..105 {
            let id = DownloadId::new();
            let mut item = submission(id, &format!("fair-{index}"), "title-1");
            if index == 104 {
                item.download_client_id = Some("secondary".into());
                rare_id = Some(id);
            }
            let locator = ClientJobLocator::from_submission(&item);
            store
                .record_submission_with_identity(item, submission_identity(id), None)
                .await
                .unwrap();
            store
                .update_tracked_state(&locator, "imported")
                .await
                .unwrap();
        }
        let rare_id = rare_id.unwrap();
        let due = store.list_due_download_cleanup(1000).await.unwrap();
        assert_eq!(due.len(), 100);
        assert!(
            due.iter()
                .take(2)
                .any(|record| record.download_id == rare_id)
        );
        assert_matches!(
            store.claim_download_cleanup(&rare_id).await.unwrap(),
            DownloadCleanupClaim::Claimed(_)
        );
        SqlRuntime::execute_write(
            &store.datastore,
            "expire_cleanup_fixture_lease",
            "UPDATE download_cleanup SET lease_until = {} WHERE download_id = {}",
            vec![
                SqlArg::Timestamp(Utc::now() - chrono::Duration::seconds(1)),
                SqlArg::Text(rare_id.to_string()),
            ],
        )
        .await
        .unwrap();
        let reopened = DownloadSubmissionStore::new(store.datastore.clone());
        let DownloadCleanupClaim::Claimed(retry) =
            reopened.claim_download_cleanup(&rare_id).await.unwrap()
        else {
            panic!("expired worker lease must recover");
        };
        assert_eq!(retry.attempts, 2);
    }

    /// `EXPLAIN QUERY PLAN` detail lines for one of the production queries.
    ///
    /// The plans are sqlite's; the fixture is an in-memory sqlite database, so
    /// nothing here runs against postgres, whose planner answers its own way.
    async fn query_plan(
        store: &DownloadSubmissionStore,
        sql: &str,
        args: &[SqlArg],
    ) -> Vec<String> {
        SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            &format!("EXPLAIN QUERY PLAN {sql}"),
            args,
        )
        .await
        .expect("query plan should read")
        .iter()
        .map(|row| row.text("detail").expect("plan detail"))
        .collect()
    }

    /// The history projection used to re-run the same "latest identity state"
    /// pick once per projected column, each sorting its own matches, for every
    /// download in the table.
    #[tokio::test]
    async fn terminal_history_finds_the_latest_identity_state_without_sorting() {
        let store = store().await;
        let plan = query_plan(
            &store,
            TERMINAL_DOWNLOAD_HISTORY_SQL.as_str(),
            &[SqlArg::I64(50)],
        )
        .await;

        assert!(
            plan.iter().any(|line| line.contains("SEARCH latest")
                && line.contains("idx_download_identity_states_canonical_latest")),
            "the latest identity state must be an index search: {plan:#?}"
        );
        assert!(
            !plan.iter().any(|line| line.starts_with("SCAN latest")),
            "the latest identity state must never be scanned for: {plan:#?}"
        );
        assert_eq!(
            plan.iter()
                .filter(|line| line.contains("TEMP B-TREE"))
                .count(),
            1,
            "only the final ordering may sort; the state pick must not: {plan:#?}"
        );
    }

    /// Both halves of the batch locator lookup used to scan their whole table:
    /// no index covered `download_client_item_id`, and the client id was hidden
    /// inside a `COALESCE`.
    #[tokio::test]
    async fn client_item_state_lookups_search_the_locator_indexes() {
        let store = store().await;
        let locators = [
            ClientJobLocator::new(Some("primary"), "qbittorrent", "job-1"),
            ClientJobLocator::new(Some("primary"), "qbittorrent", "job-2"),
            ClientJobLocator::new(None, "sabnzbd", "job-3"),
        ];

        let mut args = Vec::new();
        let clauses = client_locator_chunk_predicate(
            locators.iter(),
            "states.client_type",
            "states.download_client_item_id",
            "states.client_id",
            &mut args,
        );
        let plan = query_plan(
            &store,
            &identity_tracked_states_for_client_items_sql(&clauses),
            &args,
        )
        .await;
        assert!(
            plan.iter().any(|line| line.contains("SEARCH states")
                && line.contains("idx_download_identity_states_client_item")),
            "identity states must be searched by locator: {plan:#?}"
        );
        assert!(
            !plan.iter().any(|line| line.starts_with("SCAN states")),
            "identity states must never be scanned: {plan:#?}"
        );

        let mut args = Vec::new();
        let clauses = client_locator_chunk_predicate(
            locators.iter(),
            "download_client_type",
            "download_client_item_id",
            "download_client_id",
            &mut args,
        );
        let plan = query_plan(
            &store,
            &legacy_submission_tracked_states_sql(&clauses),
            &args,
        )
        .await;
        assert!(
            plan.iter().any(
                |line| line.starts_with("SEARCH download_submissions USING INDEX ")
                    && line.contains(" idx_download_submissions_client_item (")
            ),
            "the legacy fallback must be searched by locator: {plan:#?}"
        );
        assert!(
            !plan
                .iter()
                .any(|line| line.starts_with("SCAN download_submissions")),
            "the legacy fallback must never scan the submissions table: {plan:#?}"
        );
    }

    /// The locator indexes production keeps on the bindings table, which the
    /// shared fixture leaves out. A plan is only evidence with them present.
    async fn add_binding_locator_indexes(store: &DownloadSubmissionStore) {
        for sql in [
            "CREATE INDEX IF NOT EXISTS idx_download_client_bindings_locator
                 ON download_client_bindings(client_config_id, client_type_snapshot, native_item_id)",
            "CREATE UNIQUE INDEX IF NOT EXISTS idx_download_client_bindings_active_locator_unique
                 ON download_client_bindings(client_config_id, client_type_snapshot, native_item_id)
                 WHERE native_item_id IS NOT NULL AND ended_at IS NULL",
        ] {
            SqlRuntime::execute(store.datastore.read_exec(), sql, &[])
                .await
                .expect("binding locator index should be created");
        }
    }

    #[tokio::test]
    async fn an_active_binding_is_sought_by_its_native_item_id() {
        let store = store().await;
        add_binding_locator_indexes(&store).await;
        let args = [
            SqlArg::Text("primary".to_string()),
            SqlArg::Text("sabnzbd".to_string()),
            SqlArg::Text("job-a".to_string()),
        ];
        let plan = query_plan(&store, ACTIVE_BINDING_DOWNLOAD_ID_SQL, &args).await;
        assert!(
            plan.iter().any(|line| line
                == "SEARCH download_client_bindings USING INDEX \
                    idx_download_client_bindings_active_native_item (native_item_id=?)"),
            "an active binding must be sought by item id: {plan:#?}"
        );
        assert!(
            !plan.iter().any(|line| line.starts_with("SCAN")),
            "the bindings table must not be scanned: {plan:#?}"
        );
    }

    /// The rows that have no item id are sought through the item id index
    /// and sorted, so only the intents without an item id are read.
    #[tokio::test]
    async fn unconfirmed_intents_are_sought_without_scanning_the_submissions() {
        let store = store().await;
        add_binding_locator_indexes(&store).await;
        let sql = active_unbound_submitted_before_sql(&store.datastore);
        let plan = query_plan(&store, &sql, &[SqlArg::Timestamp(Utc::now())]).await;
        assert!(
            plan.iter().any(|line| line
                == "SEARCH download_submissions USING INDEX \
                    idx_download_submissions_client_item_id (download_client_item_id=?)"),
            "unconfirmed intents must be sought through an index: {plan:#?}"
        );
        assert!(
            !plan
                .iter()
                .any(|line| line.starts_with("SCAN download_submissions")),
            "the submissions table must not be scanned: {plan:#?}"
        );
    }

    #[tokio::test]
    async fn pending_password_retries_are_read_from_their_partial_index() {
        let store = store().await;
        add_binding_locator_indexes(&store).await;
        let sql = password_retry_recovery_submissions_sql(&store.datastore);
        let args = [SqlArg::Text(
            scryer_application::DOWNLOAD_PASSWORD_RETRY_REASON.into(),
        )];
        let plan = query_plan(&store, &sql, &args).await;
        assert!(
            plan.iter().any(|line| line
                == "SCAN download_submissions USING INDEX idx_download_submissions_password_retry"),
            "only the submissions with a retry pending may be read: {plan:#?}"
        );
    }

    #[tokio::test]
    async fn submissions_by_client_item_id_are_found_through_the_item_id_index() {
        let store = store().await;
        let sql = submissions_for_client_item_ids_sql(&store.datastore, 3);
        let args = ["job-a", "job-b", "job-c"]
            .map(|id| SqlArg::Text(id.to_string()))
            .to_vec();
        let plan = query_plan(&store, &sql, &args).await;
        assert!(
            plan.iter().any(
                |line| line.starts_with("SEARCH download_submissions USING INDEX ")
                    && line.contains(" idx_download_submissions_client_item_id (")
            ),
            "submissions must be searched by item id: {plan:#?}"
        );
        assert!(
            !plan
                .iter()
                .any(|line| line.starts_with("SCAN download_submissions")),
            "the submissions table must never be scanned: {plan:#?}"
        );
    }

    /// The facet is stored as written, so one this version does not know is
    /// read back as unreadable with its text kept.
    #[tokio::test]
    async fn a_submission_facet_is_stored_and_read_back_as_written() {
        use scryer_application::RecordedFacet;
        use scryer_domain::MediaFacet;

        let store = store().await;
        for (index, (text, recorded)) in [
            ("movie", RecordedFacet::Known(MediaFacet::Movie)),
            ("series", RecordedFacet::Known(MediaFacet::Series)),
            ("anime", RecordedFacet::Known(MediaFacet::Anime)),
            (
                "audiobook",
                RecordedFacet::Unreadable("audiobook".to_string()),
            ),
            ("", RecordedFacet::Missing),
        ]
        .into_iter()
        .enumerate()
        {
            let download_id = DownloadId::new();
            let item_id = format!("facet-job-{index}");
            store
                .record_submission_with_identity(
                    DownloadSubmission {
                        facet: text.to_string(),
                        ..submission(download_id, &item_id, "facet-title")
                    },
                    submission_identity(download_id),
                    None,
                )
                .await
                .expect("the grab should persist");
            let read = store
                .list_for_client_item_ids(&[item_id])
                .await
                .expect("submissions should list by item id");
            assert_eq!(read.len(), 1);
            assert_eq!(read[0].facet, text);
            assert_eq!(read[0].recorded_facet(), recorded);
        }
    }

    #[tokio::test]
    async fn submissions_by_client_item_id_match_the_title_reads_past_a_bind_chunk() {
        let store = store().await;
        // The same item id under two clients and two titles, an item id with
        // a colon, and one more title than a chunk holds.
        let mut seeded = vec![
            ("shared-job".to_string(), Some("primary"), "item-title-a"),
            ("shared-job".to_string(), Some("secondary"), "item-title-b"),
            ("colon:job".to_string(), None, "item-title-a"),
            (
                "unrequested-job".to_string(),
                Some("primary"),
                "item-title-a",
            ),
        ];
        for index in 0..=DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE {
            seeded.push((
                format!("chunk-job-{index:04}"),
                Some("primary"),
                "item-title-c",
            ));
        }
        for (item_id, client_id, title_id) in &seeded {
            let download_id = DownloadId::new();
            store
                .record_submission_with_identity(
                    DownloadSubmission {
                        download_client_id: client_id.map(str::to_string),
                        ..submission(download_id, item_id, title_id)
                    },
                    submission_identity(download_id),
                    None,
                )
                .await
                .expect("the grab should persist");
        }
        // An unconfirmed intent has no item id and is never returned.
        store
            .record_pending_submission(pending_intent(DownloadId::new()))
            .await
            .expect("the intent should persist");

        let mut requested = seeded
            .iter()
            .map(|(item_id, _, _)| item_id.clone())
            .filter(|item_id| item_id != "unrequested-job")
            .collect::<Vec<_>>();
        requested.push("job-without-a-submission".to_string());
        requested.push("shared-job".to_string());
        assert!(requested.len() > DOWNLOAD_SUBMISSION_BATCH_LOOKUP_CHUNK_SIZE);

        // The requested ids need two statements, and the last of them holds
        // both the newest and the oldest submission.
        for (item_id, submitted_at) in [
            ("shared-job", "2031-06-01T00:00:00Z"),
            ("colon:job", "2001-06-01T00:00:00Z"),
        ] {
            SqlRuntime::execute(
                store.datastore.read_exec(),
                "UPDATE download_submissions SET submitted_at = {}
                  WHERE download_client_item_id = {}",
                &[
                    SqlArg::Text(submitted_at.to_string()),
                    SqlArg::Text(item_id.to_string()),
                ],
            )
            .await
            .expect("submission time should update");
        }

        let read = store
            .list_for_client_item_ids(&requested)
            .await
            .expect("submissions should list by item id");
        let newest_first = SqlRuntime::fetch_all(
            store.datastore.read_exec(),
            "SELECT id FROM download_submissions
              WHERE download_client_item_id IS NOT NULL
                AND download_client_item_id <> 'unrequested-job'
              ORDER BY submitted_at DESC, id DESC",
            &[],
        )
        .await
        .expect("ordered ids should read")
        .iter()
        .map(|row| row.text("id").expect("id column"))
        .collect::<Vec<_>>();
        assert_eq!(
            read.iter()
                .map(|submission| submission.download_id.to_string())
                .collect::<Vec<_>>(),
            newest_first,
            "rows of every statement are merged into one newest-first order"
        );
        assert_eq!(read[0].download_client_item_id, "shared-job");
        assert_eq!(
            read.last().map(|row| row.download_client_item_id.as_str()),
            Some("colon:job")
        );
        let key = |submission: &DownloadSubmission| {
            (
                submission.download_client_item_id.clone(),
                submission.download_client_id.clone(),
                submission.title_id.clone(),
                submission.download_id.to_string(),
            )
        };
        let mut actual = read.iter().map(key).collect::<Vec<_>>();
        actual.sort();

        // The same rows, picked out of the per-title read the check used.
        let mut expected = Vec::new();
        for title_id in ["item-title-a", "item-title-b", "item-title-c"] {
            for submission in store.list_for_title(title_id).await.expect("title read") {
                if requested.contains(&submission.download_client_item_id) {
                    expected.push(key(&submission));
                }
            }
        }
        expected.sort();
        assert_eq!(actual, expected);
        assert_eq!(actual.len(), seeded.len() - 1);

        // The answer does not depend on how the caller ordered the ids.
        requested.reverse();
        let again = store
            .list_for_client_item_ids(&requested)
            .await
            .expect("submissions should list by item id");
        assert_eq!(
            again.iter().map(key).collect::<Vec<_>>(),
            read.iter().map(key).collect::<Vec<_>>()
        );
        assert!(
            store
                .list_for_client_item_ids(&[])
                .await
                .expect("an empty list reads nothing")
                .is_empty()
        );
    }

    /// A locator that names no client matches the rows stored with a NULL
    /// client id as well as the ones stored blank, which is what the
    /// `COALESCE(client_id, '')` the predicate replaced did.
    #[tokio::test]
    async fn a_client_less_locator_still_matches_its_identity_state() {
        let store = store().await;
        let id = DownloadId::new();
        let mut legacy = submission(id, "legacy-job", "title-1");
        legacy.download_client_id = Some(String::new());
        store
            .record_submission_with_identity(legacy, submission_identity(id), None)
            .await
            .unwrap();
        store
            .record_identity_tracked_state_for_download(
                Some(&id),
                &submission_identity(id),
                Some(&ClientJobLocator::new(None, "qbittorrent", "legacy-job")),
                "imported",
                None,
                None,
            )
            .await
            .unwrap();

        let states = store
            .list_identity_tracked_states_for_client_items(&[ClientJobLocator::new(
                None,
                "qbittorrent",
                "legacy-job",
            )])
            .await
            .unwrap();

        assert_eq!(
            states,
            vec![(
                ClientJobLocator::new(None, "qbittorrent", "legacy-job"),
                "imported".to_string()
            )]
        );
    }

    #[tokio::test]
    async fn a_zero_limit_reads_nothing() {
        let store = store().await;
        assert!(
            store
                .list_terminal_download_history_rows(0)
                .await
                .expect("a zero limit should not error")
                .is_empty()
        );
    }

    #[test]
    fn password_retry_state_reads_released_documents_and_keeps_its_fields() {
        let claim = DownloadPasswordRetryClaim {
            download_id: DownloadId::new(),
            authorized_title_id: "synthetic-title".into(),
            source: identity(),
            attempt_id: "synthetic-attempt".into(),
        };
        let claim_json = scryer_codec::json::to_string(&claim).unwrap();
        // The shape the claim step has always written, plus the markers later
        // steps add.
        let stored = format!(
            r#"{{"claim":{claim_json},"previous_reason":"synthetic-reason","claimed_at":"2026-01-02T03:04:05+00:00","dispatch_finished_at":"2026-01-02T03:10:00+00:00","confirmed":true,"accepted_item_id":"job-2"}}"#
        );
        let state = super::PasswordRetryState::decode(&stored).unwrap();
        assert_eq!(state.claim.attempt_id, "synthetic-attempt");
        assert_eq!(state.claim.source, identity());
        assert_eq!(state.previous_reason.as_deref(), Some("synthetic-reason"));
        assert_eq!(
            state.claimed_at.as_deref(),
            Some("2026-01-02T03:04:05+00:00")
        );
        assert_eq!(
            state.dispatch_finished_at.as_deref(),
            Some("2026-01-02T03:10:00+00:00")
        );
        assert!(state.confirmed());
        assert_eq!(state.accepted_item_id.as_deref(), Some("job-2"));

        // A fresh claim writes only the claim fields; absent markers stay absent.
        let fresh = super::PasswordRetryState {
            claim,
            previous_reason: Some("synthetic-reason".into()),
            claimed_at: Some("2026-01-02T03:04:05+00:00".into()),
            confirmed: None,
            accepted_item_id: None,
            dispatch_finished_at: None,
        }
        .encode()
        .unwrap();
        assert_eq!(
            fresh,
            format!(
                r#"{{"claim":{claim_json},"previous_reason":"synthetic-reason","claimed_at":"2026-01-02T03:04:05+00:00"}}"#
            )
        );
        let reread = super::PasswordRetryState::decode(&fresh).unwrap();
        assert!(!reread.confirmed());
        assert!(reread.accepted_item_id.is_none());
        assert!(reread.dispatch_finished_at.is_none());

        assert!(super::PasswordRetryState::decode("{}").is_err());
    }
}
