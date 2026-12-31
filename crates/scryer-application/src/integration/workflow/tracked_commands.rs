const TRACKED_DOWNLOAD_SNAPSHOT_READ_BUDGET: Duration = Duration::from_millis(25);
const TRACKED_DOWNLOAD_FAILED_WORKER_LIMIT: usize = 4;
const DOWNLOAD_QUEUE_POLL_INTERVAL: Duration = Duration::from_secs(10);
/// Poll cadence for download-queue snapshots.
///
/// Every tick collects queue AND recent history together, so this is also the
/// worst-case detection latency for a completion. There is no longer a separate
/// history cadence to tune — history is not a slower reconciliation pass, it is
/// half of the primary read.
///
/// Defaults to `DOWNLOAD_QUEUE_POLL_INTERVAL`. The
/// `SCRYER_DOWNLOAD_QUEUE_POLL_INTERVAL_SECS` environment variable exists solely so
/// the e2e harness can shrink the interval; production leaves it unset and keeps
/// the default, so production timing is unchanged. Resolved once and cached for the
/// process lifetime rather than re-read on every poll tick.
fn download_queue_poll_interval() -> Duration {
    static CACHED: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *CACHED.get_or_init(|| {
        let raw = std::env::var("SCRYER_DOWNLOAD_QUEUE_POLL_INTERVAL_SECS").ok();
        parse_poll_secs(raw.as_deref(), DOWNLOAD_QUEUE_POLL_INTERVAL)
    })
}

/// Parse a poll-interval override expressed in whole seconds.
///
/// Returns `default` when `raw` is unset, blank, unparsable, or zero so that a
/// missing or malformed override never alters production timing; the minimum
/// honored override is one second.
pub(crate) fn parse_poll_secs(raw: Option<&str>, default: Duration) -> Duration {
    raw.map(str::trim)
        .filter(|value| !value.is_empty())
        .and_then(|value| value.parse::<u64>().ok())
        .filter(|secs| *secs >= 1)
        .map(Duration::from_secs)
        .unwrap_or(default)
}

#[derive(Clone, Debug)]
pub struct DownloadQueuePollerOptions {
    pub interval: Duration,
    /// Client types excluded for the poller's whole lifetime.
    pub excluded_client_types: Vec<String>,
    /// Client types excluded only while a realtime bridge covers them.
    ///
    /// Read fresh on every tick so the bridge supervisor can flip coverage at
    /// runtime — the fix for bridge eligibility being frozen at boot. An
    /// unwired handle is empty and changes nothing.
    pub bridged_client_types: crate::tracked_downloads::BridgedClientTypesHandle,
}

impl Default for DownloadQueuePollerOptions {
    fn default() -> Self {
        Self {
            interval: download_queue_poll_interval(),
            excluded_client_types: Vec::new(),
            bridged_client_types: crate::tracked_downloads::BridgedClientTypesHandle::new(),
        }
    }
}

/// The static and bridge-covered exclusions, merged and deduplicated.
fn effective_excluded_client_types(
    static_excluded: &[String],
    bridged: &crate::tracked_downloads::BridgedClientTypesHandle,
) -> Vec<String> {
    let mut merged = static_excluded.to_vec();
    for client_type in bridged.snapshot() {
        if !merged.contains(&client_type) {
            merged.push(client_type);
        }
    }
    merged
}

/// Rows waiting for background work, addressed by canonical `DownloadId`.
///
/// The tracked id string is not unique, so the queue carries cache keys; the
/// in-flight set stays keyed by id string because operator commands arrive
/// with nothing else.
struct TrackedDownloadWorkDrain {
    pending_ids: std::collections::VecDeque<scryer_domain::download_identity::DownloadId>,
    attempted_ids: HashSet<scryer_domain::download_identity::DownloadId>,
    completed_lookup: crate::completed_download_handler::CompletedDownloadLookup,
}

impl TrackedDownloadWorkDrain {
    fn empty() -> Self {
        Self {
            pending_ids: std::collections::VecDeque::new(),
            attempted_ids: HashSet::new(),
            completed_lookup: crate::completed_download_handler::CompletedDownloadLookup::default(),
        }
    }

    fn new(
        ids: Vec<scryer_domain::download_identity::DownloadId>,
        completed_lookup: crate::completed_download_handler::CompletedDownloadLookup,
    ) -> Self {
        Self {
            pending_ids: ids.into(),
            attempted_ids: HashSet::new(),
            completed_lookup,
        }
    }

    fn has_pending(&self) -> bool {
        !self.pending_ids.is_empty()
    }
}

struct TrackedDownloadRuntimeState {
    tracker: crate::tracked_downloads::TrackedDownloadService,
    previous_items_by_projection:
        HashMap<DownloadQueueProjectionSource, HashMap<String, DownloadQueueItem>>,
    tracked_work_in_flight: HashSet<String>,
    deferred_work_results: Vec<TrackedDownloadBackgroundWorkResult>,
    reconciled_registry_generation: Option<u64>,
    reconciled_tracker_ids: HashSet<scryer_domain::download_identity::DownloadId>,
    tracked_work_drain: TrackedDownloadWorkDrain,
    /// Identity resolutions for the completed-history rows this poller keeps
    /// re-reading. Held across ticks and retired by registry changes.
    completed_download_resolutions:
        crate::completed_download_handler::CompletedDownloadResolutionCache,
}

enum TrackedDownloadBackgroundWorkEvent {
    Finished(TrackedDownloadBackgroundWorkResult),
}

impl TrackedDownloadRuntimeState {
    fn new() -> Self {
        Self {
            tracker: crate::tracked_downloads::TrackedDownloadService::new(),
            previous_items_by_projection: HashMap::new(),
            tracked_work_in_flight: HashSet::new(),
            deferred_work_results: Vec::new(),
            reconciled_registry_generation: None,
            reconciled_tracker_ids: HashSet::new(),
            tracked_work_drain: TrackedDownloadWorkDrain::empty(),
            completed_download_resolutions: Default::default(),
        }
    }
}

async fn reconcile_retired_tracked_downloads(
    app: &AppUseCase,
    runtime: &mut TrackedDownloadRuntimeState,
) {
    let generation = app.runtime.acquisition.download_registry_generation();
    let mut current_ids = runtime
        .tracker
        .get_all()
        .iter()
        .map(|row| row.download_id)
        .collect::<HashSet<_>>();
    if runtime.reconciled_registry_generation == Some(generation)
        && current_ids == runtime.reconciled_tracker_ids
    {
        return;
    }
    // Forget notifications are lossy; durable bindings remain authoritative.
    // Newly observed IDs also need a check, even at an unchanged generation.
    let ids = current_ids.iter().copied().collect::<Vec<_>>();
    match app
        .services
        .workflow
        .download_registry
        .ended_bindings(&ids)
        .await
    {
        Ok(ended) => {
            for id in ended {
                runtime.tracker.stop_tracking_download(id);
                current_ids.remove(&id);
            }
            runtime.reconciled_registry_generation = Some(generation);
            runtime.reconciled_tracker_ids = current_ids;
        }
        Err(error) => {
            // Preserve observations and completed work. Dispatch still checks
            // each worker's durable ownership, and the next tick retries this read.
            tracing::warn!(%error, "cannot reconcile retired downloads; retrying next refresh");
        }
    }
}

enum TrackedDownloadSnapshotPrune {
    GlobalExcludingClientTypes,
    Scope(crate::tracked_downloads::TrackedDownloadSnapshotScope),
    None,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum DownloadQueueProjectionSource {
    Poller,
    AuthoritativeBridge {
        client_type: String,
        client_id: Option<String>,
    },
}

enum TrackedDownloadSnapshotProjection {
    Publish {
        source: DownloadQueueProjectionSource,
    },
    UpsertOnly,
}

enum TrackedDownloadSnapshotDispatch {
    AllTrackable,
    Seen {
        completed_lookup: crate::completed_download_handler::CompletedDownloadLookup,
    },
}

async fn publish_download_queue_source_projection(
    app: &AppUseCase,
    runtime: &mut TrackedDownloadRuntimeState,
    source: DownloadQueueProjectionSource,
    items: &[DownloadQueueItem],
) {
    let authoritative_refresh = matches!(&source, DownloadQueueProjectionSource::Poller);
    let next_items = items
        .iter()
        .cloned()
        .map(|item| (download_queue_projection_key(&item), item))
        .collect::<HashMap<_, _>>();
    runtime
        .previous_items_by_projection
        .insert(source, next_items);
    let reconciled = overlay_tracked_download_activity_items(
        &runtime.tracker,
        runtime
            .previous_items_by_projection
            .values()
            .flat_map(|projection| projection.values().cloned())
            .collect(),
    );
    if authoritative_refresh {
        app.runtime
            .acquisition
            .download_queue_snapshot
            .stage_success(reconciled)
            .await;
    } else {
        app.runtime
            .acquisition
            .download_queue_snapshot
            .stage_partial_success(reconciled)
            .await;
    }
}

fn remove_ended_bridge_projections(
    runtime: &mut TrackedDownloadRuntimeState,
    active_bridged_client_types: &[String],
    static_excluded_client_types: &[String],
) {
    let active = active_bridged_client_types
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .collect::<HashSet<_>>();
    let permanently_external = static_excluded_client_types
        .iter()
        .map(|value| value.trim().to_ascii_lowercase())
        .collect::<HashSet<_>>();
    runtime.previous_items_by_projection.retain(|source, _| {
        let DownloadQueueProjectionSource::AuthoritativeBridge { client_type, .. } = source else {
            return true;
        };
        active.contains(client_type) || permanently_external.contains(client_type)
    });
}

fn apply_tracked_download_queue_metadata(
    item: &mut DownloadQueueItem,
    tracked: &TrackedDownloadQueueMetadata,
) {
    item.tracked_state = Some(tracked.state);
    item.tracked_status = Some(tracked.status);
    item.tracked_status_messages.clone_from(&tracked.status_messages);
    if let Some(stalled) = tracked.stalled.as_ref() {
        item.attention_reason = Some(stalled.text().to_string());
        item.attention_reason_code = Some(stalled.code().code().to_string());
    }
    if tracked.source_fault.is_some() {
        item.attention_source_fault = tracked.source_fault;
    } else if item.import_error_message.is_none() {
        // The path answers again: only an import's own failure keeps one.
        item.attention_source_fault = None;
    }
    item.tracked_match_type = Some(tracked.match_type);
    item.tracked_import_retry_at = tracked.import_retry_at.map(|at| at.to_rfc3339());
    apply_running_import_wait(item, tracked);
    if let Some(source_title) = tracked
        .source_title
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        item.title_name = source_title.to_string();
    }
    if item.title_id.is_none() && tracked.title_id.is_some() {
        item.title_id.clone_from(&tracked.title_id);
    }
    if item.facet.is_none() {
        item.facet = tracked.facet.to_stored();
    }
    // Same rule the tracker itself uses when a refresh arrives without one: a
    // known observation is better than none, and a present one always wins.
    // Without this a held torrent whose live row came back framed as a
    // completed download would show no seeding progress even though the gate
    // is acting on an observation it has.
    if item.seeding.is_none() && tracked.client_item.seeding.is_some() {
        item.seeding.clone_from(&tracked.client_item.seeding);
    }
}
/// Names the wait for another import of the client job by its code, and takes
/// it back once the wait is over. An import's own error keeps its reason.
fn apply_running_import_wait(item: &mut DownloadQueueItem, tracked: &TrackedDownloadQueueMetadata) {
    const WAITING: crate::ImportReason = crate::ImportReason::DownloadAlreadyBeingImported;
    if tracked.waits_for_running_import {
        item.attention_reason_code = Some(WAITING.code().to_string());
        item.attention_reason = tracked.status_messages.first().cloned();
        item.attention_declared_extent = None;
        item.attention_source_fault = None;
    } else if item.import_error_message.is_none()
        && item.attention_reason_code
            .as_deref()
            .and_then(crate::ImportReason::parse)
            == Some(WAITING)
    {
        item.attention_reason_code = None;
        item.attention_reason = None;
    }
}

fn apply_tracked_download_activity_projection(
    item: &mut DownloadQueueItem,
    tracked: &TrackedDownloadQueueMetadata,
) {
    apply_tracked_download_queue_metadata(item, tracked);
    if item.client_id.trim().is_empty() && !tracked.client_id.trim().is_empty() {
        item.client_id.clone_from(&tracked.client_id);
    }
    if item.client_type.trim().is_empty() && !tracked.client_type.trim().is_empty() {
        item.client_type.clone_from(&tracked.client_type);
    }
    match tracked.state {
        // `ImportedSeeding` projects exactly like `Imported`: the files are in
        // the library. It differs only in that the client entry is still
        // there, seeding, and has not been released yet.
        TrackedDownloadState::Imported | TrackedDownloadState::ImportedSeeding => {
            // A settled import reads as finished — unless the client is
            // reporting a live problem with an entry it is still holding. A
            // torrent that errors while seeding out its goal has to keep its
            // warning and its message instead of being repainted healthy;
            // `import_status` stays `Completed` either way, so nothing
            // re-imports it and the seeding gate keeps whatever hold it has.
            if item.state != DownloadQueueState::Warning {
                item.state = DownloadQueueState::Completed;
            }
            item.progress_percent = 100;
            item.remaining_seconds = Some(0);
            item.import_status = Some(ImportStatus::Completed);
            if item.imported_at.is_none() {
                item.imported_at = item.last_updated_at.clone();
            }
        }
        TrackedDownloadState::Failed => {
            item.state = DownloadQueueState::Failed;
            item.progress_percent = 100;
            item.remaining_seconds = Some(0);
            item.attention_required = true;
            if item.import_status.is_none() {
                item.import_status = Some(ImportStatus::Failed);
            }
        }
        TrackedDownloadState::ImportPending => {
            item.state = DownloadQueueState::ImportPending;
            item.progress_percent = 100;
            item.remaining_seconds = Some(0);
        }
        TrackedDownloadState::Importing => {
            item.state = DownloadQueueState::Completed;
            item.progress_percent = 100;
            item.remaining_seconds = Some(0);
            item.import_status = Some(match item.import_status {
                Some(ImportStatus::Processing) => ImportStatus::Processing,
                _ => ImportStatus::Running,
            });
        }
        TrackedDownloadState::ImportBlocked => {
            item.state = DownloadQueueState::Completed;
            item.progress_percent = 100;
            item.remaining_seconds = Some(0);
            // A disc title whose copy is queued or running is held only
            // until that copy ends: it stays an import in progress, and asks
            // nothing of the operator.
            let copying_disc = waits_for_disc_copy(item);
            item.attention_required = !copying_disc;
            // The block is authoritative over any *finished automatic* import
            // record (a stale Failed/Skipped/Completed must not repaint the
            // row), but a manual import the operator just queued or that is
            // copying right now is live state the row has to show: keeping it
            // is what turns the display into the active import state, greys
            // the actions, and lets the transfer phase render. Dropping it
            // left blocked rows fully interactive while a manual import was in
            // flight.
            //
            // A *finished* manual import is kept for the same reason. The
            // operator asked for that import against this exact download after
            // the block was decided, so its outcome is newer than the block
            // and is the only record of what went wrong; the tracker itself
            // never learns of it. Clearing it was what left a failed manual
            // import invisible everywhere: the row went back to the original
            // block message with `importStatus: null`.
            //
            // An automatic import left pending by a block is not waiting on
            // anything: a retry moves the download out of the block first,
            // and nothing else picks it up again on its own. Showing it as
            // pending hid the block and its reason, so the row shows the
            // block instead, whatever status the block carries: a block
            // restored after a restart reads as a warning.
            let stopped_automatic_import = item.import_status == Some(ImportStatus::Pending)
                && item
                    .import_type
                    .is_some_and(|import_type| import_type != ImportType::ManualImport);
            let keep_import_status = copying_disc
                || (matches!(
                item.import_status,
                Some(ImportStatus::Pending | ImportStatus::Running | ImportStatus::Processing)
            ) && !stopped_automatic_import)
                || (item.import_type == Some(ImportType::ManualImport)
                && matches!(
                    item.import_status,
                    Some(ImportStatus::Failed | ImportStatus::Skipped)
                ));
            if !keep_import_status {
                item.import_status = None;
                item.import_type = None;
            }
        }
        TrackedDownloadState::Missing => {
            item.state = DownloadQueueState::Warning;
        }
        TrackedDownloadState::Downloading
        | TrackedDownloadState::FailedPending
        | TrackedDownloadState::Ignored
        | TrackedDownloadState::ImportDismissed => {}
    }
}
fn tracked_download_queue_snapshot(item: &TrackedDownload) -> TrackedDownloadQueueMetadata {
    TrackedDownloadQueueMetadata::from(item)
}
/// A tracked download's queue row, laid over the row the queue holds when it
/// is staged.
struct TrackedActivityItem(TrackedDownloadQueueMetadata);

impl TrackedActivityItem {
    /// The row from the tracker alone.
    fn queue_item(&self) -> DownloadQueueItem {
        let mut item = self.0.client_item.clone();
        apply_tracked_download_activity_projection(&mut item, &self.0);
        item
    }

    /// The row from the tracker over `staged`, the row the queue holds: an
    /// import's stored result reaches the queue when it is written, and the
    /// tracker never holds it. The poll lays the tracker over a row read with
    /// that result in the same order, so the row published now is the row the
    /// next poll publishes.
    fn queue_item_over(&self, staged: Option<&DownloadQueueItem>) -> DownloadQueueItem {
        let mut item = self.0.client_item.clone();
        if let Some(staged) = staged {
            carry_stored_import_result(staged, &mut item);
            refresh_download_queue_item_attention(&mut item);
        }
        apply_tracked_download_activity_projection(&mut item, &self.0);
        item
    }
}

/// Carry onto `item` the finished import `staged` shows from its stored
/// record. A record names its import type, and the tracker's projection only
/// ever clears that; a running import's status is the tracker's own, so only
/// a finished one is carried.
fn carry_stored_import_result(staged: &DownloadQueueItem, item: &mut DownloadQueueItem) {
    let finished = matches!(
        staged.import_status,
        Some(ImportStatus::Completed | ImportStatus::Failed | ImportStatus::Skipped)
    );
    if !finished || staged.import_type.is_none() || item.import_type.is_some() {
        return;
    }
    item.import_status = staged.import_status;
    item.import_type = staged.import_type;
    item.import_transfer_phase = staged.import_transfer_phase;
    item.import_transfer_bytes = staged.import_transfer_bytes;
    item.import_transfer_total_bytes = staged.import_transfer_total_bytes;
    item.import_transfer_started_at.clone_from(&staged.import_transfer_started_at);
    item.import_transfer_updated_at.clone_from(&staged.import_transfer_updated_at);
    item.imported_at.clone_from(&staged.imported_at);
    if staged.import_error_message.is_some() {
        item.import_error_code = staged.import_error_code;
        item.import_error_message.clone_from(&staged.import_error_message);
        item.attention_reason.clone_from(&staged.attention_reason);
        item.attention_reason_code.clone_from(&staged.attention_reason_code);
        item.attention_declared_extent.clone_from(&staged.attention_declared_extent);
        item.attention_source_fault = staged.attention_source_fault;
    }
}

fn tracked_download_activity_queue_item(item: &TrackedDownload) -> TrackedActivityItem {
    TrackedActivityItem(tracked_download_queue_snapshot(item))
}
fn overlay_tracked_download_activity_items(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    items: Vec<DownloadQueueItem>,
) -> Vec<DownloadQueueItem> {
    let mut items = dedupe_download_queue_items(items);
    let mut positions = items
        .iter()
        .enumerate()
        .map(|(index, item)| (download_queue_projection_key(item), index))
        .collect::<HashMap<_, _>>();

    for tracked in tracker
        .get_all()
        .into_iter()
        .filter(|tracked| tracked.is_trackable)
    {
        let metadata = tracked_download_queue_snapshot(tracked);
        let mut projected = metadata.client_item.clone();
        apply_tracked_download_activity_projection(&mut projected, &metadata);
        let key = download_queue_projection_key(&projected);
        if let Some(index) = positions.get(&key).copied() {
            apply_tracked_download_activity_projection(&mut items[index], &metadata);
            continue;
        }

        let Some(item) = synthetic_tracked_snapshot_queue_item(&metadata, None) else {
            continue;
        };
        positions.insert(download_queue_projection_key(&item), items.len());
        items.push(item);
    }

    items
}
async fn publish_runtime_tracked_download_and_activity_item(
    app: &AppUseCase,
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    item: Option<TrackedActivityItem>,
) {
    publish_runtime_tracked_download_snapshot_cache(app, tracker).await;
    if let Some(activity) = item {
        // Keyed as the poll keys it, by the projected row.
        let base = activity.queue_item();
        app.runtime
            .acquisition
            .download_queue_snapshot
            .stage_upsert_over(base, |staged, item| {
                *item = activity.queue_item_over(staged);
            })
            .await;
    }
}
impl AppUseCase {
    /// Change Scryer's import tracking only. Never dispatch a client command or release acquisition claims.
    pub async fn set_tracked_download_import_dismissed(
        &self, actor: &User, client_id: Option<&str>, client_type: &str,
        download_client_item_id: &str, expected_download_id: &str, dismissed: bool,
    ) -> AppResult<()> {
        self.require_download_item_permission(actor, client_id, Some(client_type),
            download_client_item_id, scryer_domain::LibraryPermission::ResolveImports).await?;
        let handle = self.runtime.acquisition.tracked_download_handle.as_ref()
            .ok_or_else(|| AppError::Repository("tracked download service unavailable".into()))?;
        handle.set_import_tracking_dismissed(crate::tracked_downloads::tracked_download_id(
            client_id, client_type, download_client_item_id), expected_download_id.to_string(), dismissed).await
    }

    pub async fn ignore_tracked_download(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<()> {
        self.require_download_item_permission(
            actor,
            client_id,
            Some(client_type),
            download_client_item_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        let source_identity =
            ClientJobLocator::new(client_id, client_type, download_client_item_id);
        self.require_ignorable_source(&source_identity).await?;
        let tracked_id = crate::tracked_downloads::tracked_download_id(
            client_id,
            client_type,
            download_client_item_id,
        );

        let Some(handle) = self.runtime.acquisition.tracked_download_handle.as_ref() else {
            return match finalize_scryer_download_ignored(
                self,
                crate::domain_events::DomainEventActor::from(actor),
                source_identity,
            )
            .await?
            {
                FinalizeIgnoredOutcome::Finalized => Ok(()),
                FinalizeIgnoredOutcome::PreservedTerminal(state) => {
                    Err(preserved_terminal_ignore_error(&state))
                }
                FinalizeIgnoredOutcome::NoSubmission => Err(AppError::Repository(
                    "tracked download service unavailable".into(),
                )),
            };
        };

        match handle.ignore(tracked_id).await {
            Ok(()) => Ok(()),
            Err(error @ (AppError::NotFound(_) | AppError::NotFoundReason { .. })) => {
                match finalize_scryer_download_ignored(
                    self,
                    crate::domain_events::DomainEventActor::from(actor),
                    source_identity,
                )
                .await?
                {
                    FinalizeIgnoredOutcome::Finalized => Ok(()),
                    FinalizeIgnoredOutcome::PreservedTerminal(state) => {
                        Err(preserved_terminal_ignore_error(&state))
                    }
                    FinalizeIgnoredOutcome::NoSubmission => Err(error),
                }
            }
            Err(error) => Err(error),
        }
    }
}

/// Outcome of durably finalizing a download as ignored.
pub(crate) enum FinalizeIgnoredOutcome {
    /// The download is durably ignored (now, or already was).
    Finalized,
    /// The download already reached a terminal outcome; it was left as-is.
    PreservedTerminal(String),
    /// No scryer submission exists for this identity; nothing durable to write.
    NoSubmission,
}

fn preserved_terminal_ignore_error(state: &str) -> AppError {
    AppError::validation_refused(crate::IntegrationReason::DownloadAlreadyResolved, format!(
        "download already resolved as {state}; nothing to ignore"
    ))
}

pub(crate) async fn finalize_scryer_download_ignored(
    app: &AppUseCase,
    actor: crate::domain_events::DomainEventActor,
    source_identity: ClientJobLocator,
) -> AppResult<FinalizeIgnoredOutcome> {
    finalize_scryer_download_ignored_for_download(app, actor, None, source_identity).await
}

fn same_client_item(left: &ClientJobLocator, right: &ClientJobLocator) -> bool {
    normalized_download_client_id(left.client_id.as_deref())
        == normalized_download_client_id(right.client_id.as_deref())
        && left.client_type.eq_ignore_ascii_case(&right.client_type)
        && left.item_id == right.item_id
}

/// The newest submission for a client item, whether or not its binding is
/// still open: the same one the queue row was attributed from.
async fn latest_submission_for_client_item(
    app: &AppUseCase,
    source_identity: &ClientJobLocator,
) -> AppResult<Option<crate::DownloadSubmission>> {
    Ok(app
        .services
        .workflow
        .download_submissions
        .list_for_client_items(std::slice::from_ref(source_identity))
        .await?
        .into_iter()
        .find(|submission| {
            same_client_item(
                &ClientJobLocator::from_submission(submission),
                source_identity,
            )
        }))
}

/// The durable tracked state the queue row reads for a client item.
async fn latest_tracked_state_for_client_item(
    app: &AppUseCase,
    source_identity: &ClientJobLocator,
) -> AppResult<Option<String>> {
    Ok(app
        .services
        .workflow
        .download_submissions
        .list_identity_tracked_states_for_client_items(std::slice::from_ref(source_identity))
        .await?
        .into_iter()
        .find(|(locator, _)| same_client_item(locator, source_identity))
        .map(|(_, state)| state))
}

pub(crate) async fn finalize_scryer_download_ignored_for_download(
    app: &AppUseCase,
    actor: crate::domain_events::DomainEventActor,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    source_identity: ClientJobLocator,
) -> AppResult<FinalizeIgnoredOutcome> {
    let ignored = scryer_domain::TrackedDownloadState::Ignored.as_str();
    if let Err(error) = app
        .services
        .workflow
        .imports
        .delete_manual_import_selections_for_source(&source_identity)
        .await
    {
        tracing::warn!(
            client_type = %source_identity.client_type,
            download_client_item_id = %source_identity.item_id,
            error = %error,
            "failed to remove terminal manual import source"
        );
    }
    // A download that already reached a terminal outcome keeps it: a later
    // delete of the client entry is cleanup, not a change of outcome.
    let preserved_states = [
        scryer_domain::TrackedDownloadState::Imported.as_str(),
        scryer_domain::TrackedDownloadState::Failed.as_str(),
    ];

    let submission_repository = &app.services.workflow.download_submissions;
    let (submission, binding_closed) = match submission_repository
        .find_by_client_item_id_for_download(canonical_download_id, &source_identity)
        .await?
    {
        Some(submission) => (submission, false),
        // A download Scryer already settled has no open client binding, but
        // its client entry (and so its queue row) can outlive that. The row is
        // drawn from the latest submission for the client item, so the ignore
        // settles that same submission.
        None if canonical_download_id.is_none() => {
            match latest_submission_for_client_item(app, &source_identity).await? {
                Some(submission) => (submission, true),
                None => return Ok(FinalizeIgnoredOutcome::NoSubmission),
            }
        }
        None => return Ok(FinalizeIgnoredOutcome::NoSubmission),
    };
    if submission.title_id.trim().is_empty() {
        return Ok(FinalizeIgnoredOutcome::NoSubmission);
    }
    // With the binding closed nothing resolves the canonical id from the
    // client item any more, so every write below names it.
    let canonical_download_id =
        canonical_download_id.or(binding_closed.then_some(&submission.download_id));
    let incident_download_id = canonical_download_id
        .cloned()
        .or(Some(submission.download_id));

    let current_state = if binding_closed {
        // Read this submission's own outcome first: a client that reuses an
        // item id lists an older grab's state for the same item. The per-item
        // read only covers a submission that predates identity states.
        match submission_repository
            .get_identity_tracked_state_for_download(
                Some(&submission.download_id),
                &crate::DownloadSubmissionIdentity::default(),
                Some(&source_identity),
            )
            .await?
        {
            Some(state) => Some(state),
            None => latest_tracked_state_for_client_item(app, &source_identity).await?,
        }
    } else {
        submission_repository
            .get_tracked_state(&source_identity)
            .await?
    };
    match current_state.as_deref() {
        Some(state) if state == ignored => {
            crate::import_checks::retire_space_blocks(
                app,
                &source_identity,
                incident_download_id.as_ref(),
            )
            .await;
            return Ok(FinalizeIgnoredOutcome::Finalized);
        }
        Some(state) if preserved_states.contains(&state) => {
            return Ok(FinalizeIgnoredOutcome::PreservedTerminal(state.to_string()));
        }
        _ => {}
    }

    // The durable identity-state row is keyed by the canonical download id, and
    // since 0184 its legacy wire token is optional — so a token-less (plugin)
    // item gets a row just like a token-bearing one. The wire token is only
    // carried along as a compatibility column when the legacy tuple still
    // resolves one; its absence must not skip the durable write, or the item
    // re-enters processing on the first see after a restart.
    //
    // The store resolves the canonical id itself when the caller has none (from
    // the locator's active binding) and reports `None` without writing when
    // nothing is resolvable — for such a submission the legacy
    // `download_submissions` state read above stays the durability and
    // idempotency guard, exactly as it was before download-id identity rows.
    let submission_identity = submission_repository
        .get_submission_identity(&source_identity)
        .await?
        .unwrap_or_default();
    let previous = submission_repository
        .upsert_identity_tracked_state_for_download_returning_previous(
            crate::IdentityTrackedStateTarget {
                canonical_download_id,
                identity: &submission_identity,
                source_identity: Some(&source_identity),
            },
            ignored,
            &preserved_states,
            None,
            None,
        )
        .await?;
    // The store resolves the binding itself and may retire a stale terminal one
    // and mint its replacement inside that transaction. Only a state that
    // actually moved can have done so: an upsert that found the identity
    // already in the state we are writing changed nothing, and bumping there
    // would retire the poller's memo on every tick that re-ignores a row.
    if previous.as_deref() != Some(ignored) {
        app.runtime
            .acquisition
            .invalidate_download_registry_observations();
    }
    let mut identity_already_ignored = false;
    match previous.as_deref() {
        Some(state) if preserved_states.contains(&state) => {
            return Ok(FinalizeIgnoredOutcome::PreservedTerminal(state.to_string()));
        }
        Some(state) if state == ignored => identity_already_ignored = true,
        _ => {}
    }

    // The legacy column lives on whichever submission the open binding names;
    // with none open, writing it would bind a new placeholder download to this
    // client item. The identity state above is what a closed one is read by.
    if !binding_closed {
        submission_repository
            .update_tracked_state(&source_identity, ignored)
            .await?;
    }

    crate::import_checks::retire_space_blocks(app, &source_identity, incident_download_id.as_ref())
        .await;
    if identity_already_ignored {
        // Healed the submission row for an identity that was already ignored;
        // the audit event was emitted when the identity row transitioned.
        return Ok(FinalizeIgnoredOutcome::Finalized);
    }

    // This submission just settled, and only a tracked terminal *transition*
    // tells the submission guard so. An operator delete (the delete poller), an
    // operator ignore, and a download that vanished from its client all end a
    // submission through here without ever taking that path, leaving the
    // guard's accepted-submission state and the two client snapshots
    // describing a download the client no longer has — which refused the next
    // queue for the same scope as a phantom, non-replaceable conflict for the
    // rest of the 30s window. Placed after the already-ignored return above, so
    // it fires on the transition only and a re-ignoring tick still leaves the
    // caches alone.
    app.runtime
        .acquisition
        .download_submission_guards
        .forget_settled_download(&submission.title_id);

    reopen_scopes_released_by_ignored_submission(app, &submission).await;

    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&submission.title_id)
        .await?;
    let source_provider = crate::integration::workflow::source_provider_label(
        submission.source_provider_name.as_deref(),
        submission.source_hint.as_deref(),
    );
    let payload = scryer_domain::DomainEventPayload::DownloadIgnored(
        scryer_domain::DownloadIgnoredEventData {
            title: title
                .as_ref()
                .map(crate::domain_events::title_context_snapshot),
            download_client_item_id: source_identity.item_id.clone(),
            client_id: source_identity.client_id.clone(),
            client_type: Some(source_identity.client_type.clone()),
            source_provider,
            source_title: submission.source_title.clone(),
        },
    );
    let event = if let Some(title) = title.as_ref() {
        crate::domain_events::new_title_domain_event(actor, title, payload)
    } else {
        crate::domain_events::new_global_domain_event(actor, payload)
    };
    app.append_domain_event(event).await?;
    Ok(FinalizeIgnoredOutcome::Finalized)
}

/// The scope rows an operator remove or ignore releases: rows this submission
/// covers that still say `grabbed` for *this* release. A row grabbed for a
/// different release belongs to that other download and is left alone; a row
/// whose recorded grab cannot be read is released, because holding it would
/// hold it forever now that the claim has no expiry of its own.
pub(crate) fn scope_rows_released_by_ignored_submission<'a>(
    submission: &crate::DownloadSubmission,
    rows: &'a [crate::AcquisitionScopeState],
    episodes: &[scryer_domain::Episode],
) -> Vec<&'a crate::AcquisitionScopeState> {
    let ignored_key = submission
        .source_title
        .as_deref()
        .and_then(crate::admission::release_key);
    rows.iter()
        .filter(|row| {
            if row.status != crate::AcquisitionScopeStatus::Grabbed {
                // An explicit ignore can also resolve a missing attempt's
                // recent-history guard, but never another attempt's claim.
                return row.status == crate::AcquisitionScopeStatus::Wanted
                    && row
                        .grabbed_release
                        .as_deref()
                        .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
                        .and_then(|value| value.get("missing_download_id").cloned())
                        == Some(serde_json::json!(submission.download_id));
            }
            let episode_collection_id = row.episode_id.as_ref().and_then(|episode_id| {
                episodes
                    .iter()
                    .find(|episode| &episode.id == episode_id)
                    .and_then(|episode| episode.collection_id.as_deref())
            });
            if row.profile_slot != submission.profile_slot
                || !crate::acquisition_workflow::submission_blocks_wanted_item(
                    submission,
                    row,
                    episode_collection_id,
                )
            {
                return false;
            }
            if let Some(recorded_id) = row
                .grabbed_release
                .as_deref()
                .and_then(|raw| scryer_codec::json::from_str::<serde_json::Value>(raw).ok())
                .and_then(|value| {
                    value
                        .get("download_id")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_owned)
                })
            {
                return recorded_id == submission.download_id.to_string();
            }
            let recorded_key = crate::quality::canonical_context::grabbed_release_record(row)
                .and_then(|record| crate::admission::release_key(&record.title));
            match (ignored_key, recorded_key) {
                (Some(ignored), Some(recorded)) => ignored == recorded,
                _ => true,
            }
        })
        .collect()
}

/// An operator remove or ignore ends a download without an outcome, so the
/// scopes it was claiming must stop saying `grabbed` for it. The scope row's
/// claim never expires on its own; this transition is its release valve. The
/// scope re-opens with its coverage pruned so it is searched again instead of
/// waiting on a download nobody will finish.
async fn reopen_scopes_released_by_ignored_submission(
    app: &AppUseCase,
    submission: &crate::DownloadSubmission,
) {
    let rows = match app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(&submission.title_id))
        .await
    {
        Ok(rows) => rows,
        Err(error) => {
            tracing::warn!(
                error = %error,
                title_id = %submission.title_id,
                download_id = %submission.download_id,
                "failed to load scope rows while releasing an ignored download's claims"
            );
            return;
        }
    };
    if rows.is_empty() {
        return;
    }
    let episodes = if rows.iter().any(|row| row.episode_id.is_some()) {
        app.services
            .catalog
            .shows
            .list_episodes_for_title(&submission.title_id)
            .await
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    for row in scope_rows_released_by_ignored_submission(submission, &rows, &episodes) {
        app.reopen_wanted_scope_for_acquisition(
            row,
            crate::acquisition::convergence::CoverageReopen::All,
        )
        .await;
        tracing::info!(
            wanted_item_id = %row.id,
            title_id = %submission.title_id,
            download_id = %submission.download_id,
            release = ?submission.source_title,
            "re-opened scope after an operator removed or ignored its download"
        );
    }
}
impl AppUseCase {
    pub async fn mark_tracked_download_failed(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        skip_reacquire: bool,
    ) -> AppResult<()> {
        self.require_download_item_permission(
            actor,
            client_id,
            Some(client_type),
            download_client_item_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        self.require_download_item_permission(
            actor,
            client_id,
            Some(client_type),
            download_client_item_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let handle = self
            .runtime
            .acquisition
            .tracked_download_handle
            .as_ref()
            .ok_or_else(|| AppError::Repository("tracked download service unavailable".into()))?;
        handle
            .mark_failed(
                crate::tracked_downloads::tracked_download_id(
                    client_id,
                    client_type,
                    download_client_item_id,
                ),
                skip_reacquire,
            )
            .await?;
        Ok(())
    }
}
impl AppUseCase {
    /// Runs the download's automatic import now instead of waiting out its
    /// retry backoff. Refused with
    /// `INTEGRATION_TRACKED_DOWNLOAD_NOT_WAITING_FOR_IMPORT_RETRY` unless the
    /// queue offers it, and with `IMPORT_DOWNLOAD_ALREADY_BEING_IMPORTED`
    /// while another import holds the download's source.
    pub async fn retry_tracked_download_import(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
    ) -> AppResult<()> {
        self.require_download_item_permission(
            actor,
            client_id,
            Some(client_type),
            download_client_item_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        self.require_import_retry_waiting_source(&ClientJobLocator::new(
            client_id,
            client_type,
            download_client_item_id,
        ))
        .await?;
        let handle = self
            .runtime
            .acquisition
            .tracked_download_handle
            .as_ref()
            .ok_or_else(|| AppError::Repository("tracked download service unavailable".into()))?;
        handle
            .retry_import(crate::tracked_downloads::tracked_download_id(
                client_id,
                client_type,
                download_client_item_id,
            ))
            .await?;
        Ok(())
    }
}
impl AppUseCase {
    pub async fn assign_tracked_download_title(
        &self,
        actor: &User,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
        title_id: &str,
        scope: SubmissionScope,
    ) -> AppResult<()> {
        let title = self
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .ok_or_else(|| AppError::not_found_reason(crate::CatalogReason::TitleNotFound, format!("title {title_id}")))?;
        self.require_library_permission(
            actor,
            &title.library_id,
            scryer_domain::LibraryPermission::ResolveImports,
        )
        .await?;
        let submission = DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title.id.clone(),
            purpose: crate::DownloadSubmissionPurpose::Standard,
            facet: title.facet.as_str().to_string(),
            download_client_id: client_id.map(str::to_string),
            download_client_type: client_type.to_string(),
            download_client_item_id: download_client_item_id.to_string(),
            // Operator-driven, so there is no announced size.
            release_size_bytes: None,
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            // Filled from the existing row by the assignment command: the
            // grab-time indexer release name survives a reassignment.
            source_title: None,
            info_hash: None,
            request_signature: None,
            scope,
            // Filled from the existing row by the assignment command, like
            // the release name.
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        };
        let actor_snapshot = crate::domain_events::DomainEventActor::from(actor)
            .into_download_submission_actor_snapshot();
        let handle = self
            .runtime
            .acquisition
            .tracked_download_handle
            .as_ref()
            .ok_or_else(|| AppError::Repository("tracked download service unavailable".into()))?;
        handle
            .assign_title(
                crate::tracked_downloads::tracked_download_id(
                    client_id,
                    client_type,
                    download_client_item_id,
                ),
                title,
                submission,
                actor_snapshot,
            )
            .await?;
        Ok(())
    }
}

/// Whether the 24 h client-warning timeout may fail this download.
///
/// **A torrent warning is never auto-failed** — Sonarr parity, and the reason
/// is hit-and-run: a completed torrent can sit in `Warning` on a recoverable
/// client condition (disk, permissions, a tracker hiccup), and manufacturing a
/// `Failed` here removes its client entry through a path the seeding gate
/// never sees — bypassing the private rail for exactly the torrents that have
/// no profile to protect them. The gate holds on *unknown*; a timeout that
/// fails on unknown is the opposite rule, and 8 of 13 clients cannot report
/// privateness at all. The warning stays visible for the operator, who can
/// resolve or replace the download; Sonarr's `FailedDownloadService` acts only
/// on `Failed`/`IsEncrypted` and lets warnings persist the same way.
///
/// Usenet clients keep the timeout: no seeding obligation exists, and a stuck
/// usenet download is exactly what failed-download handling is for. For NZBGet
/// the resulting cleanup still revalidates the history row before any native
/// delete, so a retained warning is failed in Scryer without touching its
/// payload. Anything that is not a warned, Scryer-origin download is
/// irrelevant and reports `true` (the tracker then ignores it on its own
/// checks).
pub(crate) fn warning_timeout_applies(
    app: &AppUseCase,
    td: &crate::tracked_downloads::TrackedDownload,
) -> bool {
    if td.client_item.state != scryer_domain::DownloadQueueState::Warning
        || !td.client_item.is_scryer_origin
    {
        return true;
    }
    !crate::seeding_gate::download_job_is_torrent(app, &td.client_type, td.job_protocol)
}

#[expect(
    clippy::too_many_arguments,
    reason = "snapshot processing owns tracker, dispatch, projection, and source-specific pruning"
)]
async fn process_tracked_download_snapshot(
    app: &AppUseCase,
    actor: &User,
    runtime: &mut TrackedDownloadRuntimeState,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    mut items: Vec<DownloadQueueItem>,
    completed_download_lookup: Option<crate::completed_download_handler::CompletedDownloadLookup>,
    prune: TrackedDownloadSnapshotPrune,
    projection: TrackedDownloadSnapshotProjection,
    dispatch: TrackedDownloadSnapshotDispatch,
    emit_metrics: bool,
    excluded_client_type_refs: &[&str],
    authoritative_client_ids: Option<&HashSet<String>>,
    snapshot_label: &'static str,
    enrichment: &mut DownloadEnrichmentPass,
) {
    let cycle_started_at = Instant::now();

    let listed = items
        .iter()
        .map(download_queue_item_source_identity)
        .collect::<Vec<_>>();
    crate::download_handoff::link_handed_off_submissions(app, &listed).await;
    enrich_download_queue_items_from_submissions_with_original_identities(
        app, &mut items, None, enrichment,
    )
    .await;
    drop_rows_outside_download_client_adoption_scope(app, &mut items, snapshot_label).await;
    if let TrackedDownloadSnapshotProjection::Publish { source } = &projection {
        // Poller items already carry import-record state (the poller loads
        // them through `enrich_download_queue_items`). Bridged clients (Weaver)
        // do not: their rows arrive straight from the subscription, so a manual
        // import the operator queued against a blocked download stayed
        // invisible and the row stayed fully interactive. Overlay the same
        // import/delete state here so every source renders the same way.
        if matches!(
            source,
            DownloadQueueProjectionSource::AuthoritativeBridge { .. }
        ) {
            enrich_queue_item_import_states(app, &mut items).await;
        }
        publish_download_queue_source_projection(app, runtime, source.clone(), &items).await;
    }

    let mut seen_ids = HashSet::new();
    let mut seen_download_ids = HashSet::new();
    let mut seen_order = Vec::new();

    // Phase 1: Refresh — track each item and run checks.
    //
    // Every lookup after `track()` goes through the `DownloadId` it resolved
    // the item to. The tracked id string is not unique — a deleted title's
    // settled row and a re-grab of the same torrent share one info-hash id
    // string — so a string lookup here could inspect or advance the sibling
    // instead of the row this item just refreshed.
    let title_matcher = app.new_title_matcher();
    for item in items.iter() {
        let id = tracked_download_id_for_item(item);
        seen_ids.insert(id.clone());

        let Some(outcome) = runtime
            .tracker
            .track_with_origin(
                app,
                item.clone(),
                enrichment.origin_is_unknown(item),
                &title_matcher,
            )
            .await
        else {
            continue;
        };
        let download_id = outcome.download_id;
        if seen_download_ids.insert(download_id) {
            seen_order.push(download_id);
        }

        if let Some(td) = runtime.tracker.get_by_download_id(download_id)
            && outcome.newly_tracked
        {
            if td.state.is_terminal() || is_history_download_state(&td.client_item.state) {
                tracing::debug!(
                    id = %td.id,
                    state = ?td.state,
                    client_state = ?td.client_item.state,
                    match_type = ?td.match_type,
                    title_id = ?td.title_id,
                    client_title_name = %td.client_item.title_name,
                    "tracked: new background download"
                )
            } else {
                tracing::info!(
                    id = %td.id,
                    state = ?td.state,
                    client_state = ?td.client_item.state,
                    match_type = ?td.match_type,
                    title_id = ?td.title_id,
                    client_title_name = %td.client_item.title_name,
                    "tracked: new download"
                )
            }
        }

        let warning_timeout_applies = match runtime.tracker.get_by_download_id(download_id) {
            Some(td) => warning_timeout_applies(app, td),
            None => true,
        };
        if runtime.tracker.fail_persistent_warning_for_download(
            download_id,
            Utc::now(),
            warning_timeout_applies,
        ) {
            tracing::info!(
                id = %id,
                "tracked: client warning persisted for 24h; queueing failed-download handling"
            );
        }

        if let Some(td) = runtime.tracker.get_mut_by_download_id(download_id)
            && matches!(
                td.state,
                TrackedDownloadState::Downloading
                    | TrackedDownloadState::ImportPending
                    | TrackedDownloadState::ImportBlocked
            )
        {
            let state_before = td.state;
            crate::failed_download_handler::check(td);
            if td.state != TrackedDownloadState::FailedPending {
                crate::completed_download_handler::check_with_lookup(
                    app,
                    td,
                    completed_download_lookup.as_ref(),
                )
                .await;
            }
            if td.state != state_before {
                tracing::info!(
                    id = %id,
                    from = ?state_before,
                    to = ?td.state,
                    "tracked: state transition after check"
                );
            }
        }
    }

    // Only downloads whose client answered are in `seen_order`, so one whose
    // client is down keeps its clock as it was.
    crate::integration::stall_clock::observe_stalled_torrents(
        app,
        &mut runtime.tracker,
        &seen_order,
        cycle_started_at,
    )
    .await;

    reconcile_retired_tracked_downloads(app, runtime).await;

    // Phase 1 served most rows from the observation memo, so the binding
    // freshness writes those rows came due for are written here as one
    // transaction rather than one per row inside a resolution transaction.
    crate::download_identity::flush_shared_observation_touches(app).await;

    // A definitive refusal can clear its durable claim after the native job
    // disappears. Keep ambiguous claims visible, clear only settled holds.
    runtime.tracker.reconcile_password_retry_holds(app).await;

    let full_authoritative_listing = matches!(
        prune,
        TrackedDownloadSnapshotPrune::GlobalExcludingClientTypes
    );
    let unavailable_sources = match prune {
        TrackedDownloadSnapshotPrune::GlobalExcludingClientTypes => runtime
            .tracker
            .update_trackable_excluding_client_types_for_authoritative_clients(
                &seen_ids,
                excluded_client_type_refs,
                authoritative_client_ids,
            ),
        TrackedDownloadSnapshotPrune::Scope(scope) => runtime
            .tracker
            .update_trackable_for_scope_for_authoritative_clients(
                &seen_ids,
                &scope,
                authoritative_client_ids,
            ),
        TrackedDownloadSnapshotPrune::None => Vec::new(),
    };

    // The loop below changes only fields of cached entries, never which
    // entries exist, so one lookup built up front gives every iteration the
    // same first match a scan of the cache would.
    let cached_ids_by_source = if unavailable_sources.is_empty() {
        HashMap::new()
    } else {
        first_tracked_download_id_by_source(runtime.tracker.get_all())
    };
    let mut left_client = Vec::new();
    for source_identity in unavailable_sources {
        let recorded = drop_source_removed_from_client(app, &source_identity).await;
        if recorded
            && let Some(key) =
                crate::import::archive_extraction::DownloadExtractionKey::for_source(&source_identity)
        {
            left_client.push(key);
        }
        let cached_id = cached_ids_by_source.get(&source_identity).copied();
        if let Some(tracked) = cached_id.and_then(|id| runtime.tracker.get_mut_by_download_id(id)) {
            if !recorded {
                // Retry the transition on the next authoritative observation.
                tracked.is_trackable = true;
            } else if tracked.state == TrackedDownloadState::Downloading {
                tracked.state = TrackedDownloadState::Missing;
            }
        }
    }
    release_absent_import_blocked_downloads(app, runtime, &mut left_client).await;
    // A download gone from its client has ended: its archive workspace goes a
    // day later.
    crate::import::archive_extraction::settle_download_extractions(app, &left_client).await;

    if full_authoritative_listing && let Some(authoritative_client_ids) = authoritative_client_ids {
        drop_submissions_never_listed_by_client(
            app,
            &items,
            authoritative_client_ids,
            excluded_client_type_refs,
        )
        .await;
        release_untracked_import_blocked_submissions(
            app,
            runtime,
            &items,
            authoritative_client_ids,
            excluded_client_type_refs,
        )
        .await;
    }

    reconcile_terminal_tracked_downloads(app, &mut runtime.tracker).await;
    publish_runtime_tracked_download_snapshot_cache(app, &runtime.tracker).await;

    // Phase 2: Dispatch — import pending and failed items.
    let mut published_after_dispatch = false;
    {
        match dispatch {
            TrackedDownloadSnapshotDispatch::AllTrackable => {
                let trackable_ids = trackable_ids_excluding_client_types(
                    &runtime.tracker,
                    excluded_client_type_refs,
                );
                runtime.tracked_work_drain = build_tracked_download_work_drain(
                    app,
                    &runtime.tracker,
                    &runtime.tracked_work_in_flight,
                    &trackable_ids,
                    excluded_client_type_refs,
                )
                .await;
            }
            TrackedDownloadSnapshotDispatch::Seen { completed_lookup } => {
                let trackable_ids = seen_order
                    .iter()
                    .filter(|download_id| {
                        runtime
                            .tracker
                            .get_by_download_id(**download_id)
                            .is_some_and(|td| {
                                td.is_trackable
                                    && !td.state.is_terminal()
                                    && match td.state {
                                        TrackedDownloadState::FailedPending => true,
                                        TrackedDownloadState::ImportPending => {
                                            !td.waiting_for_completed_history
                                                && completed_lookup.matches_tracked_download(td)
                                        }
                                        _ => false,
                                    }
                            })
                    })
                    .cloned()
                    .collect();
                runtime.tracked_work_drain =
                    TrackedDownloadWorkDrain::new(trackable_ids, completed_lookup);
            }
        }

        while runtime.tracked_work_drain.has_pending()
            && try_dispatch_next_tracked_download_background_work(
                app,
                actor,
                &mut runtime.tracker,
                &mut runtime.tracked_work_in_flight,
                result_tx,
                &mut runtime.tracked_work_drain,
            )
        {
            published_after_dispatch = true;
        }
    }

    if published_after_dispatch {
        publish_runtime_tracked_download_snapshot_cache(app, &runtime.tracker).await;
    }

    // The runtime tracker owns import workflow state. Overlay it after checks
    // and dispatch so the cache receives the latest state, including
    // source-missing rows that still require operator action.
    items = overlay_tracked_download_activity_items(&runtime.tracker, items);

    if emit_metrics {
        // Emit download queue gauge by state.
        let mut counts = [0u64; 10];
        for item in &items {
            match item.state {
                scryer_domain::DownloadQueueState::Queued => counts[0] += 1,
                scryer_domain::DownloadQueueState::Downloading => counts[1] += 1,
                scryer_domain::DownloadQueueState::Paused => counts[2] += 1,
                scryer_domain::DownloadQueueState::Completed => counts[3] += 1,
                scryer_domain::DownloadQueueState::ImportPending => counts[4] += 1,
                scryer_domain::DownloadQueueState::Failed => counts[5] += 1,
                scryer_domain::DownloadQueueState::Verifying => counts[6] += 1,
                scryer_domain::DownloadQueueState::Repairing => counts[7] += 1,
                scryer_domain::DownloadQueueState::Extracting => counts[8] += 1,
                scryer_domain::DownloadQueueState::Warning => counts[9] += 1,
            }
        }
        let labels = [
            "queued",
            "downloading",
            "paused",
            "completed",
            "import_pending",
            "failed",
            "verifying",
            "repairing",
            "extracting",
            "warning",
        ];
        for (label, &count) in labels.iter().zip(&counts) {
            metrics::gauge!(crate::services::DOWNLOAD_QUEUE_ITEMS, "state" => *label)
                .set(count as f64);
        }
    }

    app.runtime
        .acquisition
        .download_queue_snapshot
        .stage_upserts(items.clone())
        .await;

    metrics::histogram!("scryer_download_queue_refresh_duration_seconds")
        .record(cycle_started_at.elapsed().as_secs_f64());

    tracing::debug!(
        elapsed_ms = cycle_started_at.elapsed().as_millis() as u64,
        item_count = items.len(),
        tracked_count = runtime.tracker.get_all().len(),
        active_workers = runtime.tracked_work_in_flight.len(),
        snapshot = snapshot_label,
        "download queue poller cycle completed"
    );
}

/// Record one refresh outcome per enabled download client.
///
/// Sonarr's `DownloadMonitoringService` calls `RecordSuccess` / `RecordFailure`
/// on `DownloadClientStatusService` once per client per refresh, and the
/// escalation ladder in the repository turns repeated failures into a disabled
/// window. A client that answered both of its reads this tick is in
/// `authoritative_client_ids`; one that was asked and errored is in
/// `failed_client_ids`. A client in neither set was not consulted this tick —
/// excluded by type (bridged realtime clients) or skipped by the router's
/// feedback backoff — so it is not judged: without this, a client in the
/// router's short backoff would climb the escalation ladder once per tick
/// without a single new observation of it.
pub(crate) async fn record_download_client_refresh_outcomes(
    app: &AppUseCase,
    authoritative_client_ids: &std::collections::HashSet<String>,
    failed_client_ids: &std::collections::HashSet<String>,
    excluded_client_types: &[&str],
) {
    let configs = match app
        .services
        .integrations
        .download_client_configs
        .list(None)
        .await
    {
        Ok(configs) => configs,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "download client configs could not be read; per-client status not recorded"
            );
            return;
        }
    };

    let now = chrono::Utc::now();
    let status = &app.services.integrations.download_client_status;
    for config in configs.into_iter().filter(|config| config.is_enabled) {
        if excluded_client_types
            .iter()
            .any(|client_type| config.client_type.eq_ignore_ascii_case(client_type.trim()))
        {
            continue;
        }

        let outcome = if authoritative_client_ids.contains(&config.id) {
            status.record_success(&config.id).await
        } else if failed_client_ids.contains(&config.id) {
            status.record_failure(&config.id, now).await.map(|_| ())
        } else {
            continue;
        };
        if let Err(error) = outcome {
            tracing::warn!(
                client_id = config.id.as_str(),
                error = %error,
                "failed to record download client refresh status"
            );
        }
    }
}

/// Drop client rows Scryer never submitted that sit outside the categories
/// their client feeds Scryer.
///
/// Tracking a row resolves it, and resolving a foreign row adopts it: one
/// permanent `downloads` row and one never-ending binding each, every tick,
/// for work Scryer will never touch. A client with no configured categories is
/// unfiltered and keeps listing everything, as before.
async fn drop_rows_outside_download_client_adoption_scope(
    app: &AppUseCase,
    items: &mut Vec<DownloadQueueItem>,
    snapshot_label: &'static str,
) {
    if items.is_empty() {
        return;
    }
    let Some(scope) = app.download_client_category_admission_snapshot().await else {
        return;
    };
    let before = items.len();
    items.retain(|item| {
        crate::download_identity::queue_item_is_in_adoption_scope(item, Some(scope.as_ref()))
    });
    let dropped = before - items.len();
    if dropped > 0 {
        tracing::debug!(
            snapshot = snapshot_label,
            dropped,
            "skipped client rows outside the categories their download client feeds Scryer"
        );
    }
}

/// Sonarr removes missing jobs from tracking without inventing an operator
/// ignore or a failure. Keep our durable identity so a later observation can
/// resume it, and retain grab history for automatic admission.
pub(crate) async fn drop_source_removed_from_client(
    app: &AppUseCase,
    locator: &crate::ClientJobLocator,
) -> bool {
    drop_source_removed_from_client_with_output(app, locator, false).await
}

/// As [`drop_source_removed_from_client`], for a job whose own files are
/// known to be gone as well. An import-blocked job then has nothing left to
/// import or to retry, so it takes the same exit as any vanished job instead
/// of holding its scope for good. While its files may still exist it is kept,
/// so an operator can still fix and retry the import.
pub(crate) async fn drop_source_removed_from_client_with_output(
    app: &AppUseCase,
    locator: &crate::ClientJobLocator,
    blocked_output_gone: bool,
) -> bool {
    if let Err(error) = record_missing_client_download(app, locator, blocked_output_gone).await {
        tracing::warn!(error = %error, item_id = %locator.item_id,
            "failed to record client download absence; retaining its acquisition claim");
        return false;
    }
    true
}

async fn record_missing_client_download(
    app: &AppUseCase,
    locator: &crate::ClientJobLocator,
    blocked_output_gone: bool,
) -> AppResult<()> {
    let Some(binding) = app
        .services
        .workflow
        .download_registry
        .find_active_binding_by_locator(locator)
        .await?
    else {
        return Ok(());
    };
    let repository = &app.services.workflow.download_submissions;
    if repository
        .password_retry_observation(&binding.download_id)
        .await?
        .is_some()
    {
        return Ok(());
    }
    let Some(submission) = repository
        .find_by_client_item_id_for_download(Some(&binding.download_id), locator)
        .await?
    else {
        // Foreign observations have no accepted submission or recent-grab
        // claim. Retain their existing binding-retirement behavior.
        app.services
            .workflow
            .download_registry
            .end_binding(&binding.download_id)
            .await?;
        app.runtime
            .acquisition
            .invalidate_download_registry_observations();
        return Ok(());
    };
    if submission.is_observation_stub() {
        app.services
            .workflow
            .download_registry
            .end_binding(&binding.download_id)
            .await?;
        app.runtime
            .acquisition
            .invalidate_download_registry_observations();
        return Ok(());
    }
    let _title_guard = app
        .runtime
        .acquisition
        .download_submission_guards
        .acquire_title(&submission.title_id)
        .await;
    let identity = repository
        .get_submission_identity(locator)
        .await?
        .unwrap_or_default();
    let preserved = [
        "imported",
        "imported_seeding",
        "failed",
        "failed_pending",
        "ignored",
        "importing",
        "import_pending",
        "import_blocked",
    ];
    let existing = repository
        .get_identity_tracked_state_for_download(
            Some(&binding.download_id),
            &identity,
            Some(locator),
        )
        .await?;
    // An `import_pending` row that only carries the stalled-pass count records
    // a counter, not an import outcome: the dropped job still goes missing.
    let existing_counts_stalled_passes = existing.as_deref()
        == Some(TrackedDownloadState::ImportPending.as_str())
        && repository
            .get_identity_tracked_state_reason_for_download(
                Some(&binding.download_id),
                &identity,
                Some(locator),
            )
            .await?
            .as_deref()
            == Some(crate::STALLED_IMPORT_PASSES_TRACKED_STATE_REASON);
    let is_preserved = |state: &str| {
        preserved.contains(&state)
            && !(blocked_output_gone && state == TrackedDownloadState::ImportBlocked.as_str())
    };
    let submission_state = repository.get_tracked_state(locator).await?;
    if existing
        .as_deref()
        .is_some_and(|state| is_preserved(state) && !existing_counts_stalled_passes)
        || submission_state.as_deref().is_some_and(is_preserved)
    {
        if existing
            .as_deref()
            .or(submission_state.as_deref())
            .and_then(TrackedDownloadState::from_str_opt)
            .is_some_and(TrackedDownloadState::is_terminal)
        {
            app.services
                .workflow
                .download_registry
                .end_binding(&binding.download_id)
                .await?;
            app.runtime
                .acquisition
                .invalidate_download_registry_observations();
        }
        return Ok(());
    }
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(&submission.title_id)
        .await?;
    let payload = scryer_domain::DomainEventPayload::DownloadMissing(
        scryer_domain::DownloadMissingEventData {
            title: title
                .as_ref()
                .map(crate::domain_events::title_context_snapshot),
            download_id: binding.download_id,
            download_client_item_id: locator.item_id.clone(),
            client_id: locator.client_id.clone(),
            client_type: Some(locator.client_type.clone()),
            source_title: submission.source_title.clone(),
            grabbed_at: binding.created_at,
            reason: scryer_domain::download_reason::CLIENT_ITEM_MISSING.into(),
        },
    );
    let actor = crate::domain_events::DomainEventActor::system();
    let event = match title.as_ref() {
        Some(title) => crate::domain_events::new_title_domain_event(actor, title, payload),
        None => crate::domain_events::new_global_domain_event(actor, payload),
    };
    // Retrying event delivery reuses the durable intent, including on restart.
    let previous = existing;
    let event = if previous.as_deref() == Some("missing") {
        let detail = repository
            .get_identity_tracked_state_detail_for_download(
                Some(&binding.download_id),
                &identity,
                Some(locator),
            )
            .await?
            .ok_or_else(|| {
                AppError::Repository("missing download has no durable event intent".into())
            })?;
        scryer_codec::json::from_str(&detail).map_err(|error| AppError::Repository(error.to_string()))?
    } else {
        event
    };
    let detail =
        scryer_codec::json::to_string(&event).map_err(|error| AppError::Repository(error.to_string()))?;
    let mut scopes = Vec::new();
    let rows = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(&submission.title_id))
        .await?;
    let episodes = if rows.iter().any(|row| row.episode_id.is_some()) {
        app.services
            .catalog
            .shows
            .list_episodes_for_title(&submission.title_id)
            .await?
    } else {
        Vec::new()
    };
    for row in scope_rows_released_by_ignored_submission(&submission, &rows, &episodes) {
        if row.status != crate::AcquisitionScopeStatus::Grabbed {
            continue;
        }
        let mut record: serde_json::Value = match row.grabbed_release.as_deref() {
            Some(raw) => scryer_codec::json::from_str(raw)
                .map_err(|error| AppError::Repository(error.to_string()))?,
            None => {
                serde_json::json!({"title": submission.source_title, "grabbed_at": binding.created_at})
            }
        };
        record["missing_download_id"] = serde_json::json!(binding.download_id);
        if record.get("grabbed_at").is_none() {
            record["grabbed_at"] = serde_json::json!(binding.created_at);
        }
        scopes.push(crate::ClientPresenceScopeUpdate {
            previous: row.clone(),
            status: crate::AcquisitionScopeStatus::Wanted,
            grabbed_release: record.to_string(),
        });
    }
    if !repository
        .transition_client_presence(&crate::ClientPresenceTransition {
            download_id: binding.download_id,
            source: locator.clone(),
            identity,
            expected_state: previous.clone(),
            state: TrackedDownloadState::Missing,
            reason: Some(scryer_domain::download_reason::CLIENT_ITEM_MISSING.into()),
            detail: Some(detail),
            scopes,
            release_import_blocked: blocked_output_gone,
        })
        .await?
    {
        return Ok(());
    }
    let stored = app.services.events.domain_events.append_once(event).await?;
    if previous.as_deref() != Some("missing") {
        app.publish_stored_domain_event(&stored).await;
    }
    // Also repair runtime admission after a partial transition. Missing must
    // never keep the accepted-job lock once its durable history is available.
    app.runtime
        .acquisition
        .download_submission_guards
        .release_missing_claim(&submission.title_id, binding.download_id);
    app.runtime
        .acquisition
        .invalidate_download_registry_observations();
    Ok(())
}

/// The folder an import-blocked job left its files in, as its client last
/// reported it.
fn import_blocked_output_dir(
    tracked: &crate::tracked_downloads::TrackedDownload,
) -> Option<String> {
    if tracked.state != TrackedDownloadState::ImportBlocked {
        return None;
    }
    tracked
        .completed_source
        .as_ref()
        .map(|completed| completed.dest_dir.clone())
}

/// Whether a job's folder is known to be gone. Two filesystem reads: one
/// entry of the parent folder, then the job folder itself.
///
/// A folder that is a URL (a debrid or other remote client) is never called
/// gone, and neither is one whose parent cannot be read or lists nothing: a
/// share that is not mounted shows an empty or missing parent, and every
/// job folder under it would look gone. A probe that cannot tell (an
/// unreachable share, a permission error) is not "gone" either.
pub(crate) async fn output_dir_is_gone(dir: &str) -> bool {
    let dir = dir.trim();
    if dir.is_empty() || dir.contains("://") {
        return false;
    }
    let path = std::path::Path::new(dir);
    let Some(parent) = path.parent().filter(|parent| !parent.as_os_str().is_empty()) else {
        return false;
    };
    let disk = crate::disk::Disk::process();
    if !matches!(disk.has_entries(parent.to_path_buf()).await, Ok(true)) {
        return false;
    }
    disk.follow(path.to_path_buf()).await.exists() == Some(false)
}

/// The one exit an import-blocked download takes once its client and its
/// files have both let go of it: the exit of any download that vanished from
/// its client. Returns whether the download is now recorded missing.
async fn release_vanished_import_blocked(
    app: &AppUseCase,
    source: &crate::ClientJobLocator,
) -> bool {
    if !drop_source_removed_from_client_with_output(app, source, true).await {
        return false;
    }
    matches!(
        app.services
            .workflow
            .download_submissions
            .get_tracked_state(source)
            .await,
        Ok(Some(state)) if state == TrackedDownloadState::Missing.as_str()
    )
}

/// Import-blocked downloads the tracker holds that an authoritative listing
/// stopped carrying. Each is checked once per absence: at most two
/// filesystem reads per such download. One whose folder is gone takes the
/// vanished-download exit; one whose files may remain stays import-blocked.
async fn release_absent_import_blocked_downloads(
    app: &AppUseCase,
    runtime: &mut TrackedDownloadRuntimeState,
    left_client: &mut Vec<crate::import::archive_extraction::DownloadExtractionKey>,
) {
    for download_id in runtime.tracker.take_absent_import_blocked() {
        let Some(tracked) = runtime.tracker.get_by_download_id(download_id) else {
            continue;
        };
        let Some(dir) = import_blocked_output_dir(tracked) else {
            continue;
        };
        let source = crate::ClientJobLocator::new(
            Some(tracked.client_id.as_str()),
            &tracked.client_type,
            &tracked.client_item.download_client_item_id,
        );
        if !output_dir_is_gone(&dir).await {
            continue;
        }
        if !release_vanished_import_blocked(app, &source).await {
            // Check it again on the next authoritative listing.
            runtime.tracker.forget_import_blocked_absence(download_id);
            continue;
        }
        if let Some(key) =
            crate::import::archive_extraction::DownloadExtractionKey::for_source(&source)
        {
            left_client.push(key);
        }
        if let Some(tracked) = runtime.tracker.get_mut_by_download_id(download_id) {
            tracked.state = TrackedDownloadState::Missing;
            tracked.is_trackable = false;
        }
    }
}

/// Stored import-blocked submissions the tracker does not hold, such as one
/// whose job left its client while Scryer was down.
///
/// One bounded read per full listing, paged by download id so every row is
/// reached in turn. A row whose client answered this listing in full without
/// it, and whose import request recorded a folder, has that folder checked at
/// most once per [`TrackedDownloadService::IMPORT_BLOCKED_RECHECK_INTERVAL`]:
/// at most two filesystem reads each time. A gone folder takes the
/// vanished-download exit. A row with no recorded folder is left alone.
///
/// When a whole sweep meets no row it may act on later, the next listing does
/// not read the rows again until the tracker lets go of a download that is not
/// settled.
///
/// [`TrackedDownloadService::IMPORT_BLOCKED_RECHECK_INTERVAL`]: crate::tracked_downloads::TrackedDownloadService::IMPORT_BLOCKED_RECHECK_INTERVAL
async fn release_untracked_import_blocked_submissions(
    app: &AppUseCase,
    runtime: &mut TrackedDownloadRuntimeState,
    items: &[DownloadQueueItem],
    authoritative_client_ids: &HashSet<String>,
    excluded_client_types: &[&str],
) {
    if authoritative_client_ids.is_empty() {
        return;
    }
    let limit = crate::IMPORT_BLOCKED_SUBMISSIONS_PER_PASS;
    let after = runtime.tracker.import_blocked_sweep_after;
    if after.is_none() {
        if runtime.tracker.import_blocked_sweep_idle {
            return;
        }
        runtime.tracker.import_blocked_sweep_pending = Some(false);
    }
    let submissions = match app
        .services
        .workflow
        .download_submissions
        .list_import_blocked_submissions(after.as_ref(), limit)
        .await
    {
        Ok(submissions) => submissions,
        Err(error) => {
            tracing::warn!(error = %error, "failed to list import-blocked submissions");
            return;
        }
    };
    let sweep_complete = submissions.len() < limit;
    runtime.tracker.import_blocked_sweep_after = if sweep_complete {
        None
    } else {
        submissions.last().map(|submission| submission.download_id)
    };
    let listed_jobs = items
        .iter()
        .map(|item| listed_job_key(&item.client_id, &item.download_client_item_id))
        .collect::<HashSet<_>>();
    let now = Utc::now();
    let recheck = crate::tracked_downloads::TrackedDownloadService::IMPORT_BLOCKED_RECHECK_INTERVAL;
    let mut left_client = Vec::new();
    let mut without_folder = 0usize;
    // Whether this page holds a row a later sweep may act on.
    let mut left_to_check = false;
    for submission in submissions {
        // Never acted on: no client to answer for it, a client type left
        // out, or a download the tracker holds (it rings the sweep if it
        // lets go of one still import-blocked).
        let Some(client_id) = submission.source.client_id.as_deref() else {
            continue;
        };
        if crate::tracked_downloads::tracked_client_type_is_excluded(
            &submission.source.client_type,
            excluded_client_types,
        ) || listed_jobs.contains(&listed_job_key(client_id, &submission.source.item_id))
            || runtime
                .tracker
                .get_by_download_id(submission.download_id)
                .is_some()
        {
            continue;
        }
        let Some(dir) = submission.output_dir.as_deref() else {
            without_folder += 1;
            continue;
        };
        if !authoritative_client_ids.contains(client_id)
            || runtime
                .tracker
                .untracked_import_blocked_checked
                .get(&submission.download_id)
                .is_some_and(|checked_at| now - *checked_at < recheck)
        {
            left_to_check = true;
            continue;
        }
        let checked = &mut runtime.tracker.untracked_import_blocked_checked;
        if checked.len()
            >= crate::tracked_downloads::TrackedDownloadService::UNTRACKED_IMPORT_BLOCKED_CHECKED_CAP
        {
            checked.retain(|_, checked_at| now - *checked_at < recheck);
            if checked.len()
                >= crate::tracked_downloads::TrackedDownloadService::UNTRACKED_IMPORT_BLOCKED_CHECKED_CAP
            {
                checked.clear();
            }
        }
        checked.insert(submission.download_id, now);
        if !(output_dir_is_gone(dir).await
            && release_vanished_import_blocked(app, &submission.source).await)
        {
            left_to_check = true;
            continue;
        }
        if let Some(key) =
            crate::import::archive_extraction::DownloadExtractionKey::for_source(&submission.source)
        {
            left_client.push(key);
        }
    }
    if let Some(pending) = runtime.tracker.import_blocked_sweep_pending.as_mut() {
        *pending |= left_to_check;
    }
    if sweep_complete {
        runtime.tracker.import_blocked_sweep_idle =
            runtime.tracker.import_blocked_sweep_pending.take() == Some(false);
    }
    if without_folder > 0 {
        tracing::debug!(
            count = without_folder,
            "import-blocked downloads gone from their client record no folder to check; left as they are"
        );
    }
    crate::import::archive_extraction::settle_download_extractions(app, &left_client).await;
}

/// Runs one full poller listing through the tracked-download pipeline, the
/// way the poller does after both reads of every client in
/// `authoritative_client_ids` succeeded, and hands the tracker back.
#[cfg(test)]
pub(crate) async fn run_full_listing_for_tests(
    app: &AppUseCase,
    actor: &User,
    tracker: crate::tracked_downloads::TrackedDownloadService,
    items: Vec<DownloadQueueItem>,
    authoritative_client_ids: &HashSet<String>,
) -> crate::tracked_downloads::TrackedDownloadService {
    let mut runtime = TrackedDownloadRuntimeState::new();
    runtime.tracker = tracker;
    let (result_tx, _result_rx) = tokio::sync::mpsc::unbounded_channel();
    let mut enrichment = DownloadEnrichmentPass::default();
    process_tracked_download_snapshot(
        app,
        actor,
        &mut runtime,
        &result_tx,
        items,
        None,
        TrackedDownloadSnapshotPrune::GlobalExcludingClientTypes,
        TrackedDownloadSnapshotProjection::UpsertOnly,
        TrackedDownloadSnapshotDispatch::Seen {
            completed_lookup: Default::default(),
        },
        false,
        &[],
        Some(authoritative_client_ids),
        "test",
        &mut enrichment,
    )
    .await;
    runtime.tracker
}

/// How long a submitted job may go unlisted before its absence is believed.
///
/// A client does not always list a job the instant it accepts it — SABnzbd is
/// still fetching the NZB, qBittorrent is still resolving a magnet — so a
/// submission gets this long to show up once before "never listed" means gone.
const NEVER_LISTED_SUBMISSION_GRACE_SECS: i64 = 60;

/// How long a grab handed to another program may wait for its download.
///
/// A Blackhole client lists only finished downloads: until the program that
/// took the NZB or torrent has finished, nothing of the grab is in the watch
/// folder, and a listing without it says nothing. The short grace would call
/// every such grab gone while it downloads, and the title would be grabbed
/// again. This bound only ends a grab whose download never arrived, so its
/// title can be searched for again; it is far longer than a download takes.
const HANDED_OFF_SUBMISSION_GRACE_DAYS: i64 = 7;

/// A job its client dropped before Scryer ever saw it is gone too.
///
/// The prune above only knows jobs the tracker has tracked, and the tracker
/// only tracks what a listing carried. A submission the client stopped listing
/// before the first poll was never tracked, so nothing ended its binding and
/// its scope stayed claimed indefinitely. The durable registry knows which
/// submissions no listing has ever carried; once the grace has passed and
/// their client has answered a full listing without them, they take the same
/// exit as every other vanished job.
async fn drop_submissions_never_listed_by_client(
    app: &AppUseCase,
    items: &[DownloadQueueItem],
    authoritative_client_ids: &HashSet<String>,
    excluded_client_types: &[&str],
) {
    let now = chrono::Utc::now();
    let created_before = now - chrono::Duration::seconds(NEVER_LISTED_SUBMISSION_GRACE_SECS);
    let handed_off_created_before = now - chrono::Duration::days(HANDED_OFF_SUBMISSION_GRACE_DAYS);
    let bindings = match app
        .services
        .workflow
        .download_registry
        .list_never_observed_submission_bindings(created_before)
        .await
    {
        Ok(bindings) => bindings,
        Err(error) => {
            tracing::warn!(
                error = %error,
                "failed to list submissions their client never listed"
            );
            return;
        }
    };
    let listed_jobs = items
        .iter()
        .map(|item| listed_job_key(&item.client_id, &item.download_client_item_id))
        .collect::<HashSet<_>>();
    for locator in never_listed_submission_locators(
        &bindings,
        &listed_jobs,
        authoritative_client_ids,
        excluded_client_types,
        handed_off_created_before,
    ) {
        drop_source_removed_from_client(app, &locator).await;
    }
}

/// The never-observed bindings this listing is entitled to call gone: their
/// client answered in full, its type is polled here, and the listing in hand
/// does not carry the job after all. A grab handed to another program is not
/// expected in a listing until its download has finished, so it is called
/// gone only when it was made before `handed_off_created_before`.
fn never_listed_submission_locators(
    bindings: &[crate::DownloadClientBindingRecord],
    listed_jobs: &HashSet<(String, String)>,
    authoritative_client_ids: &HashSet<String>,
    excluded_client_types: &[&str],
    handed_off_created_before: chrono::DateTime<chrono::Utc>,
) -> Vec<crate::ClientJobLocator> {
    bindings
        .iter()
        .filter_map(|binding| {
            let client_id = binding.client_config_id.as_deref()?;
            let client_type = binding.client_type_snapshot.as_deref()?;
            let item_id = binding.native_item_id.as_deref()?;
            if !authoritative_client_ids.contains(client_id)
                || crate::tracked_downloads::tracked_client_type_is_excluded(
                    client_type,
                    excluded_client_types,
                )
                || listed_jobs.contains(&listed_job_key(client_id, item_id))
                || (crate::download_handoff::client_type_is_handed_off(client_type)
                    && binding.created_at >= handed_off_created_before)
            {
                return None;
            }
            Some(crate::ClientJobLocator::new(
                Some(client_id),
                client_type,
                item_id,
            ))
        })
        .collect()
}

/// Clients do not agree with themselves on the casing of a native id (a
/// qBittorrent hash comes back in either), so a listed job is keyed without it.
fn listed_job_key(client_id: &str, item_id: &str) -> (String, String) {
    (
        client_id.trim().to_string(),
        item_id.trim().to_ascii_lowercase(),
    )
}

fn tracked_download_snapshot_projection_key(
    scope: &crate::tracked_downloads::TrackedDownloadSnapshotScope,
) -> Option<DownloadQueueProjectionSource> {
    match scope {
        crate::tracked_downloads::TrackedDownloadSnapshotScope::AuthoritativeForClient {
            client_id,
            client_type,
        } => Some(DownloadQueueProjectionSource::AuthoritativeBridge {
            client_type: client_type.trim().to_ascii_lowercase(),
            client_id: client_id
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(ToOwned::to_owned),
        }),
        crate::tracked_downloads::TrackedDownloadSnapshotScope::Delta => None,
    }
}

async fn process_external_tracked_download_snapshot_update(
    app: &AppUseCase,
    actor: &User,
    runtime: &mut TrackedDownloadRuntimeState,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    update: crate::tracked_downloads::TrackedDownloadSnapshotUpdate,
    excluded_client_type_refs: &[&str],
) {
    let crate::tracked_downloads::TrackedDownloadSnapshotUpdate {
        scope,
        items,
        completed_downloads,
        actor_id: _,
    } = update;
    let completed_lookup =
        crate::completed_download_handler::CompletedDownloadLookup::from_recent_downloads(
            completed_downloads,
        );
    let projection_key = tracked_download_snapshot_projection_key(&scope);
    let prune = match scope.clone() {
        crate::tracked_downloads::TrackedDownloadSnapshotScope::AuthoritativeForClient {
            ..
        } => TrackedDownloadSnapshotPrune::Scope(scope),
        crate::tracked_downloads::TrackedDownloadSnapshotScope::Delta => {
            TrackedDownloadSnapshotPrune::None
        }
    };
    let authoritative_client_ids = match &prune {
        TrackedDownloadSnapshotPrune::Scope(
            crate::tracked_downloads::TrackedDownloadSnapshotScope::AuthoritativeForClient {
                client_id: Some(client_id),
                ..
            },
        ) => Some(HashSet::from([client_id.clone()])),
        _ => None,
    };
    let projection = match projection_key {
        Some(source) => TrackedDownloadSnapshotProjection::Publish { source },
        None => TrackedDownloadSnapshotProjection::UpsertOnly,
    };
    let emit_metrics = matches!(
        &projection,
        TrackedDownloadSnapshotProjection::Publish { .. }
    );
    let dispatch = TrackedDownloadSnapshotDispatch::Seen {
        completed_lookup: completed_lookup.clone(),
    };

    process_tracked_download_snapshot(
        app,
        actor,
        runtime,
        result_tx,
        items,
        Some(completed_lookup),
        prune,
        projection,
        dispatch,
        emit_metrics,
        excluded_client_type_refs,
        authoritative_client_ids.as_ref(),
        "external",
        &mut DownloadEnrichmentPass::default(),
    )
    .await;
}

#[expect(
    clippy::too_many_arguments,
    reason = "collection shares the poller's command and runtime state"
)]
async fn await_snapshot_servicing_commands<T>(
    app: &AppUseCase,
    actor: &User,
    runtime: &mut TrackedDownloadRuntimeState,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    command_rx: &mut tokio::sync::mpsc::Receiver<crate::tracked_downloads::TrackedDownloadCommand>,
    commands_open: &mut bool,
    token: &tokio_util::sync::CancellationToken,
    collection: impl std::future::Future<Output = T>,
) -> Option<T> {
    tokio::pin!(collection);
    let mut collected = None;
    loop {
        if let Some(result) = collected.take() {
            return Some(result);
        }
        tokio::select! {
            biased;
            _ = token.cancelled() => return None,
            command = command_rx.recv(), if *commands_open => {
                match command {
                    // A command writes; the collection stays polled
                    // meanwhile, so a write of its own never waits on it.
                    Some(command) => crate::helpers::while_polling(
                        handle_tracked_download_command(
                            app, actor, &mut runtime.tracker, &mut runtime.tracked_work_in_flight,
                            result_tx, command,
                        ),
                        collection.as_mut(),
                        &mut collected,
                    ).await,
                    None => *commands_open = false,
                }
            }
            result = &mut collection => return Some(result),
        }
    }
}

/// One provider-catalog notice: when archive extractors may have changed, the
/// downloads waiting for one go back to the ordinary import. False once the
/// channel has closed.
pub(crate) async fn handle_provider_catalog_change(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    changed: Result<Vec<crate::ProviderCatalogFamily>, tokio::sync::broadcast::error::RecvError>,
) -> bool {
    use tokio::sync::broadcast::error::RecvError;
    let archive_extractors_changed = match changed {
        Ok(families) => families.contains(&crate::ProviderCatalogFamily::ArchiveExtractor),
        // A missed change may have been an extractor.
        Err(RecvError::Lagged(_)) => true,
        Err(RecvError::Closed) => return false,
    };
    if archive_extractors_changed && tracker.reopen_downloads_awaiting_archive_extractor() > 0 {
        tracing::info!("archive extractors changed; reopened downloads waiting for one");
        crate::tracked_downloads::publish_runtime_tracked_download_snapshot_cache(app, tracker)
            .await;
    }
    true
}

pub async fn start_download_queue_poller(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
    command_rx: tokio::sync::mpsc::Receiver<crate::tracked_downloads::TrackedDownloadCommand>,
) {
    let (_snapshot_tx, snapshot_rx) =
        tokio::sync::mpsc::channel::<crate::tracked_downloads::TrackedDownloadSnapshotUpdate>(1);
    start_download_queue_poller_with_options(
        app,
        token,
        command_rx,
        snapshot_rx,
        DownloadQueuePollerOptions::default(),
    )
    .await;
}

pub async fn start_download_queue_poller_with_options(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
    mut command_rx: tokio::sync::mpsc::Receiver<crate::tracked_downloads::TrackedDownloadCommand>,
    mut snapshot_rx: tokio::sync::mpsc::Receiver<
        crate::tracked_downloads::TrackedDownloadSnapshotUpdate,
    >,
    options: DownloadQueuePollerOptions,
) {
    use crate::tracked_downloads::publish_runtime_tracked_download_snapshot_cache;

    let actor = crate::identity::scryer_caller();

    let mut runtime = TrackedDownloadRuntimeState::new();
    let (tracked_work_result_tx, mut tracked_work_result_rx) =
        tokio::sync::mpsc::unbounded_channel::<TrackedDownloadBackgroundWorkEvent>();

    // Exclusions are re-derived at every use instead of once at startup: the
    // bridged set changes at runtime as the bridge supervisor starts and stops
    // realtime coverage for clients.
    let static_excluded_client_types = options.excluded_client_types.clone();
    let bridged_client_types = options.bridged_client_types.clone();
    tracing::info!(
        interval_secs = options.interval.as_secs(),
        excluded_client_types = ?static_excluded_client_types,
        bridged_client_types = ?bridged_client_types.snapshot(),
        "download queue poller started (tracked downloads enabled)"
    );
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(crate::ServiceKey::DownloadQueue);
    let mut interval = tokio::time::interval(options.interval);
    let mut commands_open = true;
    let mut snapshots_open = true;
    let mut provider_catalog_rx = app
        .runtime
        .events
        .provider_catalog_changed_broadcast
        .subscribe();
    let mut provider_catalog_open = true;
    loop {
        tokio::select! {
            _ = token.cancelled() => {
                tracing::info!("download queue poller shutting down");
                break;
            }
            changed = provider_catalog_rx.recv(), if provider_catalog_open => {
                provider_catalog_open =
                    handle_provider_catalog_change(&app, &mut runtime.tracker, changed).await;
            }
            maybe_command = command_rx.recv(), if commands_open => {
                match maybe_command {
                    Some(command) => {
                        handle_tracked_download_command(
                            &app,
                            &actor,
                            &mut runtime.tracker,
                            &mut runtime.tracked_work_in_flight,
                            &tracked_work_result_tx,
                            command,
                        )
                        .await;
                    }
                    None => {
                        commands_open = false;
                    }
                }
            }
            maybe_snapshot = snapshot_rx.recv(), if snapshots_open => {
                match maybe_snapshot {
                    Some(update) => {
                        let effective_excluded = effective_excluded_client_types(
                            &static_excluded_client_types,
                            &bridged_client_types,
                        );
                        let excluded_client_type_refs = effective_excluded
                            .iter()
                            .map(String::as_str)
                            .collect::<Vec<_>>();
                        process_external_tracked_download_snapshot_update(
                            &app,
                            &actor,
                            &mut runtime,
                            &tracked_work_result_tx,
                            update,
                            &excluded_client_type_refs,
                        )
                        .await;
                    }
                    None => {
                        snapshots_open = false;
                    }
                }
            }
            maybe_result = tracked_work_result_rx.recv(), if !runtime.tracked_work_in_flight.is_empty() => {
                if let Some(event) = maybe_result {
                    match event {
                        TrackedDownloadBackgroundWorkEvent::Finished(result) => {
                            if let Some(result) = handle_tracked_download_background_work_result(
                                &app,
                                &mut runtime.tracker,
                                &mut runtime.tracked_work_in_flight,
                                result,
                            )
                            .await {
                                runtime.deferred_work_results.push(result);
                            }
                            let mut dispatched = false;
                            while try_dispatch_next_tracked_download_background_work(
                                &app,
                                &actor,
                                &mut runtime.tracker,
                                &mut runtime.tracked_work_in_flight,
                                &tracked_work_result_tx,
                                &mut runtime.tracked_work_drain,
                            ) {
                                dispatched = true;
                            }
                            if dispatched {
                                publish_runtime_tracked_download_snapshot_cache(&app, &runtime.tracker).await;
                            }
                        }
                    }
                }
            }
            _ = interval.tick() => {
                retry_deferred_tracked_download_work_results(&app, &mut runtime).await;
                crate::import_workflow::schedule_import_retry_recovery(&app);
                let active_bridged_client_types = bridged_client_types.snapshot();
                remove_ended_bridge_projections(
                    &mut runtime,
                    &active_bridged_client_types,
                    &static_excluded_client_types,
                );
                let effective_excluded = effective_excluded_client_types(
                    &static_excluded_client_types,
                    &bridged_client_types,
                );
                let excluded_client_type_refs = effective_excluded
                    .iter()
                    .map(String::as_str)
                    .collect::<Vec<_>>();
                // Queue AND recent history, every tick.
                //
                // A download client's queue only shows work IN FLIGHT, so a
                // completion is a queue-ABSENCE event — and absence is not
                // observable. Recent history is where completions actually
                // appear. Sampling history on its own slower window meant most
                // ticks were structurally incapable of seeing a completion:
                // anything that finished between two history reads was
                // stranded, and the faster the client (weaver finishes small
                // jobs in ~200ms; nzbget in ~1s) the more likely that was.
                // Reading both together on one cadence is what Sonarr does,
                // and it makes the tick self-sufficient rather than a
                // best-effort sighting that history occasionally repairs.
                let client_refresh_started_at = Instant::now();
                let mut enrichment = DownloadEnrichmentPass::default();
                let collection = app.collect_download_snapshot_with_enrichment(
                    true, true, false, &excluded_client_type_refs, &mut enrichment,
                );
                let Some(collected) = await_snapshot_servicing_commands(
                    &app, &actor, &mut runtime, &tracked_work_result_tx,
                    &mut command_rx, &mut commands_open, &token, collection,
                ).await else { return; };
                // Process healthy client results even when unrelated grabs or
                // completions changed the registry during collection. Canonical
                // binding reconciliation excludes retired entries individually.
                let (snapshot, collection_error) = match collected {
                    Ok(snapshot) => (snapshot, None),
                    Err(error) => {
                        tracing::warn!(error = %error, "download queue poll collected no client snapshot");
                        (
                            crate::ports::DownloadClientSnapshotOutcome::default(),
                            Some(error.to_string()),
                        )
                    }
                };
                if !snapshot.any_client_read_succeeded {
                    let error = collection_error.unwrap_or_else(|| {
                        "all included download clients failed their queue/activity reads".to_string()
                    });
                    services.failing(crate::ServiceKey::DownloadQueue, &error, None);
                    app.runtime
                        .acquisition
                        .download_queue_snapshot
                        .mark_refresh_failed(error)
                        .await;
                } else {
                    services.idle(crate::ServiceKey::DownloadQueue, None);
                }
                // Freshness is republished every tick, viewer or not: this is
                // the age of the snapshot currently being served, sampled at a
                // known cadence instead of whenever someone opens the queue.
                metrics::gauge!(crate::services::DOWNLOAD_QUEUE_SNAPSHOT_AGE_SECONDS).set(
                    app.runtime
                        .acquisition
                        .download_queue_snapshot
                        .snapshot()
                        .await
                        .updated_at
                        .map_or_default(|updated_at| {
                            chrono::Utc::now()
                                .signed_duration_since(updated_at)
                                .num_milliseconds()
                                .max(0) as f64
                                / 1_000.0
                        }),
                );
                let crate::ports::DownloadClientSnapshotOutcome {
                    items,
                    completed_downloads,
                    authoritative_client_ids,
                    failed_client_ids,
                    ..
                } = snapshot;
                record_download_client_refresh_outcomes(
                    &app,
                    &authoritative_client_ids,
                    &failed_client_ids,
                    &excluded_client_type_refs,
                )
                .await;
                let completed_download_lookup =
                    crate::completed_download_handler::load_completed_download_lookup_for_items_excluding_client_types(
                        &app,
                        &items,
                        DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT,
                        &excluded_client_type_refs,
                        crate::completed_download_handler::CompletedDownloadLookupCycle {
                            resolutions: Some(&mut runtime.completed_download_resolutions),
                            prefetched: completed_downloads.as_ref(),
                        },
                    )
                    .await;
                process_tracked_download_snapshot(
                    &app,
                    &actor,
                    &mut runtime,
                    &tracked_work_result_tx,
                    items,
                    completed_download_lookup,
                    TrackedDownloadSnapshotPrune::GlobalExcludingClientTypes,
                    TrackedDownloadSnapshotProjection::Publish {
                        source: DownloadQueueProjectionSource::Poller,
                    },
                    TrackedDownloadSnapshotDispatch::AllTrackable,
                    true,
                    &excluded_client_type_refs,
                    Some(&authoritative_client_ids),
                    "poller",
                    &mut enrichment,
                )
                .await;
                // Whole-tick wall time. Per-client refresh timing is labelled
                // and emitted by the router seam
                // (`scryer_download_client_refresh_duration_seconds`).
                metrics::histogram!(crate::services::DOWNLOAD_QUEUE_POLL_CYCLE_DURATION_SECONDS)
                    .record(client_refresh_started_at.elapsed().as_secs_f64());
                try_dispatch_excluded_completed_history_retry(
                    &app,
                    &actor,
                    &mut runtime,
                    &tracked_work_result_tx,
                    &excluded_client_type_refs,
                )
                .await;
            }
        }
    }
}

/// Resolve an operator command's id string to the cached row it means,
/// returning that row's id string and its `DownloadId`.
///
/// The id string is not unique, so the row is chosen by
/// `TrackedDownloadService::resolve_cached_download_id`, which prefers a row
/// that is not import-settled over a deleted title's settled sibling.
/// Does a dismiss or resume request still name this row's download?
///
/// The web sends the queue item's `downloadId`: the grab's wire token, the bare
/// id from a history row, or the client's own token such as a torrent info
/// hash. Any of those that resolves to this row's download is the same grab.
fn import_tracking_request_names_download(
    requested: &str,
    download_id: scryer_domain::download_identity::DownloadId,
    observed_client_token: Option<&str>,
) -> bool {
    use scryer_domain::download_identity::DownloadId;
    let requested = requested.trim();
    if requested.is_empty() {
        return false;
    }
    if DownloadId::from_wire(requested).or_else(|| DownloadId::parse(requested))
        == Some(download_id)
    {
        return true;
    }
    observed_client_token.is_some_and(|token| token.trim() == requested)
}

fn resolve_tracked_command_download(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    requested_id: &str,
) -> Option<(String, scryer_domain::download_identity::DownloadId)> {
    let download_id = tracker.resolve_cached_download_id(requested_id)?;
    tracker
        .get_by_download_id(download_id)
        .map(|tracked| (tracked.id.clone(), download_id))
}

/// Resolve a history-retry command to its row. The retry holds the canonical
/// `DownloadId` it claimed, and that is the whole answer, so Begin, Publish
/// and Finish of one retry always address the same row. There is no fallback
/// to the id string: it is shared by every row of the same client item, and
/// picking one of them would be picking a sibling at random.
fn resolve_history_retry_target(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
) -> Option<(String, scryer_domain::download_identity::DownloadId)> {
    tracker
        .get_by_download_id(download_id)
        .map(|tracked| (tracked.id.clone(), download_id))
}

/// Resolve a manual-import command to the row it names.
///
/// A supplied canonical `DownloadId` is the whole answer: when it is cached
/// that row is the target, and when it is not there is no target. Falling
/// back to the id string would pick whichever row shares it, and a deleted
/// title's settled row can share it with the live one, so a proven import of
/// one could mark the other Imported. The string path is only for callers
/// that carry no canonical id.
fn resolve_tracked_command_target_for_download(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    requested_id: &str,
) -> (String, Option<scryer_domain::download_identity::DownloadId>) {
    if let Some(canonical_download_id) = canonical_download_id {
        return match tracker.get_by_download_id(*canonical_download_id) {
            Some(tracked) => (tracked.id.clone(), Some(tracked.download_id)),
            None => (requested_id.to_string(), None),
        };
    }
    match resolve_tracked_command_download(tracker, requested_id) {
        Some((id, download_id)) => (id, Some(download_id)),
        None => (requested_id.to_string(), None),
    }
}
pub(crate) async fn assign_tracked_download_title_command(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
    requested_id: String,
    title: scryer_domain::Title,
    mut submission: DownloadSubmission,
    actor_snapshot: crate::DownloadSubmissionActorSnapshot,
) -> AppResult<()> {
    let Some((id, download_id)) = resolve_tracked_command_download(tracker, &requested_id) else {
        return Err(AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!(
            "tracked download {requested_id}"
        )));
    };
    if tracked_work_in_flight.contains(&id) {
        return Err(AppError::validation_refused(crate::IntegrationReason::TrackedDownloadBusyProcessing, format!(
            "tracked download {requested_id} is busy processing"
        )));
    }

    // An assignment is an operator's explicit identity for the download and is
    // recorded like a grab (the store reads any titled row back as a Scryer
    // submission anyway). It names the requested scope, and it must not throw
    // away the grab-time indexer release name or listing snapshot — those are
    // still the best release evidence for parsing and scoring, whatever title
    // it lands in.
    let source_identity = ClientJobLocator::from_submission(&submission);
    let missing_source_title = submission
        .source_title
        .as_deref()
        .is_none_or(|value| value.trim().is_empty());
    if (missing_source_title || submission.release_listing_json.is_none())
        && let Some(existing) =
            submission_owning_client_job(app, Some(&download_id), &source_identity).await?
    {
        if missing_source_title {
            submission.source_title = existing
                .source_title
                .filter(|value| !value.trim().is_empty());
        }
        if submission.release_listing_json.is_none() {
            submission.release_listing_json = existing.release_listing_json;
        }
    }
    app.services
        .workflow
        .download_submissions
        .record_submission(submission)
        .await?;
    app.runtime
        .acquisition
        .invalidate_download_registry_observations();
    if let Err(error) = app
        .services
        .workflow
        .download_submissions
        .record_submission_actor_snapshot(&source_identity, actor_snapshot)
        .await
    {
        tracing::warn!(
            error = %error,
            client_id = ?source_identity.client_id,
            client_type = %source_identity.client_type,
            download_client_item_id = %source_identity.item_id,
            "download_submission_actor_snapshot_persistence_failed"
        );
    }

    let tracked = tracker
        .get_mut_by_download_id(download_id)
        .expect("serialized tracked download disappeared during title assignment");
    crate::tracked_downloads::assign_title_to_tracked_download(app, tracked, &title).await;
    let activity_item = tracked_download_activity_queue_item(tracked);
    publish_runtime_tracked_download_and_activity_item(app, tracker, Some(activity_item)).await;
    Ok(())
}

/// Run one tracked-download command against `tracker` with no work in flight.
#[cfg(test)]
pub(crate) async fn run_tracked_download_command_for_tests(
    app: &AppUseCase,
    actor: &User,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    command: crate::tracked_downloads::TrackedDownloadCommand,
) {
    let mut in_flight = HashSet::new();
    let (work_tx, _work_rx) = tokio::sync::mpsc::unbounded_channel();
    handle_tracked_download_command(app, actor, tracker, &mut in_flight, &work_tx, command).await;
}

async fn handle_tracked_download_command(
    app: &AppUseCase,
    actor: &User,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &mut HashSet<String>,
    tracked_work_result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    command: crate::tracked_downloads::TrackedDownloadCommand,
) {
    use crate::tracked_downloads::TrackedDownloadCommand;
    use scryer_domain::{TrackedDownloadState, TrackedDownloadStatus};

    match command {
        TrackedDownloadCommand::BeginHistoryRetry {
            id,
            download_id,
            reply,
        } => {
            let target = resolve_history_retry_target(tracker, download_id);
            let id = target.as_ref().map_or(id, |(id, _)| id.clone());
            if tracked_work_in_flight.contains(&id) {
                let _ = reply.send(Err(AppError::validation_refused(crate::IntegrationReason::DownloadAlreadyBeingProcessed, "this download is already being processed")));
                return;
            }
            let snapshot = target
                .and_then(|(_, download_id)| tracker.get_by_download_id(download_id))
                .cloned();
            if snapshot.is_some() {
                tracked_work_in_flight.insert(id.clone());
            }
            if reply.send(Ok(snapshot)).is_err() {
                tracked_work_in_flight.remove(&id);
            }
        }
        TrackedDownloadCommand::PublishHistoryRetry {
            id: _,
            download_id,
            reply,
        } => {
            let target = resolve_history_retry_target(tracker, download_id)
                .map(|(_, download_id)| download_id);
            if let Some(td) =
                target.and_then(|download_id| tracker.get_mut_by_download_id(download_id))
            {
                td.reset_for_import_retry();
                td.state = TrackedDownloadState::Importing;
                td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from("Retrying import from the completed source")];
            }
            let item = target
                .and_then(|download_id| tracker.get_by_download_id(download_id))
                .map(tracked_download_activity_queue_item);
            publish_runtime_tracked_download_and_activity_item(app, tracker, item).await;
            let _ = reply.send(Ok(()));
        }
        TrackedDownloadCommand::FinishHistoryRetry {
            id,
            download_id,
            finished,
            reply,
        } => {
            let target = resolve_history_retry_target(tracker, download_id);
            let target_download_id = target.as_ref().map(|(_, download_id)| *download_id);
            tracked_work_in_flight.remove(&target.map_or(id, |(id, _)| id));
            if let Some(finished) = finished {
                if let Some(td) = target_download_id
                    .and_then(|download_id| tracker.get_mut_by_download_id(download_id))
                {
                    merge_tracked_download_background_work_state(td, *finished);
                }
                let item = target_download_id
                    .and_then(|download_id| tracker.get_by_download_id(download_id))
                    .map(tracked_download_activity_queue_item);
                publish_runtime_tracked_download_and_activity_item(app, tracker, item).await;
            }
            let _ = reply.send(Ok(()));
        }
        TrackedDownloadCommand::ReconcileManualImport {
            id,
            canonical_download_id,
            files_imported_this_pass,
            expected_mapping_count,
            reply,
        } => {
            let requested_id = id;
            let (id, target) = resolve_tracked_command_target_for_download(
                tracker,
                canonical_download_id.as_ref(),
                &requested_id,
            );
            if target.is_some() && tracked_work_in_flight.contains(&id) {
                let _ = reply.send(Err(AppError::validation_refused(crate::IntegrationReason::TrackedDownloadBusyProcessing, format!(
                    "tracked download {requested_id} is busy processing"
                ))));
                return;
            }
            let mut activity_item = None;
            let result = async {
                let tracked = target
                    .and_then(|download_id| tracker.get_by_download_id(download_id))
                    .cloned()
                    .ok_or_else(|| {
                        AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!("tracked download {requested_id}"))
                    })?;
                if !crate::completed_download_handler::verify_manual_import(
                    app,
                    &tracked,
                    files_imported_this_pass,
                    expected_mapping_count,
                )
                .await?
                {
                    // Verification says the download is not fully imported, so
                    // the block stands. What must not stand is the message
                    // that put it there: the operator just watched files land
                    // and has to be told why the download is still blocked
                    // instead of reading the original pre-import complaint
                    // again. Verification semantics are untouched.
                    if files_imported_this_pass > 0 {
                        tracing::warn!(
                            id = %id,
                            files_imported_this_pass,
                            expected_mapping_count,
                            "manual import moved files but the download did not verify as complete"
                        );
                        if let Some(td) = tracker.get_mut_by_download_id(tracked.download_id) {
                            td.status = TrackedDownloadStatus::Warning;
                            td.status_messages = vec![crate::tracked_downloads::TrackedStatusMessage::from(format!(
                                "manual import moved {files_imported_this_pass} file(s) but the download could not be verified complete; review it manually"
                            ))];
                            activity_item = Some(tracked_download_activity_queue_item(td));
                        }
                    }
                    return Ok(false);
                }

                let download_id = tracked.download_id;
                let td = tracker
                    .get_mut_by_download_id(download_id)
                    .expect("serialized tracked download disappeared after import verification");
                td.state = TrackedDownloadState::Imported;
                td.status = TrackedDownloadStatus::Ok;
                td.status_messages.clear();
                activity_item = Some(tracked_download_activity_queue_item(td));
                tracker
                    .persist_terminal_state_by_download_id(
                        app,
                        download_id,
                        TrackedDownloadState::Imported,
                    )
                    .await;
                finalize_tracked_terminal_state_for_download(
                    app,
                    tracker,
                    download_id,
                    TrackedDownloadState::Imported,
                )
                .await;
                Ok(true)
            }
            .await;
            if matches!(result, Ok(true)) || activity_item.is_some() {
                publish_runtime_tracked_download_and_activity_item(app, tracker, activity_item)
                    .await;
            }
            let _ = reply.send(result);
        }
        TrackedDownloadCommand::MarkImported {
            id,
            canonical_download_id,
            reply,
        } => {
            let requested_id = id;
            let (id, target) = resolve_tracked_command_target_for_download(
                tracker,
                canonical_download_id.as_ref(),
                &requested_id,
            );
            if target.is_some() && tracked_work_in_flight.contains(&id) {
                let _ = reply.send(Err(AppError::validation_refused(crate::IntegrationReason::TrackedDownloadBusyProcessing, format!(
                    "tracked download {requested_id} is busy processing"
                ))));
                return;
            }
            let mut activity_item = None;
            let result = if let Some(download_id) = target
                && let Some(td) = tracker.get_mut_by_download_id(download_id)
            {
                td.state = TrackedDownloadState::Imported;
                td.status = TrackedDownloadStatus::Ok;
                td.status_messages.clear();
                activity_item = Some(tracked_download_activity_queue_item(td));
                tracker
                    .persist_terminal_state_by_download_id(
                        app,
                        download_id,
                        TrackedDownloadState::Imported,
                    )
                    .await;
                finalize_tracked_terminal_state_for_download(
                    app,
                    tracker,
                    download_id,
                    TrackedDownloadState::Imported,
                )
                .await;
                Ok(())
            } else {
                Err(AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!(
                    "tracked download {requested_id}"
                )))
            };
            if result.is_ok() {
                publish_runtime_tracked_download_and_activity_item(app, tracker, activity_item)
                    .await;
            }
            let _ = reply.send(result);
        }
        TrackedDownloadCommand::ReleaseHeldImport {
            id,
            canonical_download_id,
            verification,
            reply,
        } => {
            use crate::tracked_downloads::HeldImportReleaseSettlement;
            let requested_id = id;
            let (id, target) = resolve_tracked_command_target_for_download(
                tracker,
                canonical_download_id.as_ref(),
                &requested_id,
            );
            if target.is_some() && tracked_work_in_flight.contains(&id) {
                let _ = reply.send(Err(AppError::validation_refused(crate::IntegrationReason::TrackedDownloadBusyProcessing, format!(
                    "tracked download {requested_id} is busy processing"
                ))));
                return;
            }
            let Some(download_id) =
                target.filter(|download_id| tracker.get_by_download_id(*download_id).is_some())
            else {
                let _ = reply.send(Err(AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!(
                    "tracked download {requested_id}"
                ))));
                return;
            };
            // Only a download the hold itself blocked is settled here. Any
            // other state belongs to the workflow that put it there.
            let blocked_on_hold = tracker.get_by_download_id(download_id).is_some_and(|td| {
                td.state == TrackedDownloadState::ImportBlocked
                    && td.status_messages.iter().any(|message| {
                        message.kind == crate::tracked_downloads::TrackedStatusMessageKind::SceneSubtitlePending
                    })
            });
            if !blocked_on_hold {
                let _ = reply.send(Ok(HeldImportReleaseSettlement::Unchanged));
                return;
            }
            let Some(td) = tracker.get_mut_by_download_id(download_id) else {
                let _ = reply.send(Err(AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!(
                    "tracked download {requested_id}"
                ))));
                return;
            };
            let verdict = match crate::completed_download_handler::settle_released_import_hold(
                app,
                td,
                verification,
            )
            .await
            {
                Ok(verdict) => verdict,
                Err(error) => {
                    // Not settled: the download stays blocked on the hold's
                    // warning and nothing is cleaned up. The download is
                    // tracked, so a missing record met while settling must
                    // not read as an untracked download: the release stays
                    // resumable.
                    let error = match error {
                        AppError::NotFound(message) | AppError::NotFoundReason { message, .. } => AppError::validation_refused(crate::IntegrationReason::HeldSourcesCouldNotSettled, format!(
                            "held sources could not be settled: {message}"
                        )),
                        other => other,
                    };
                    let _ = reply.send(Err(error));
                    return;
                }
            };
            use crate::completed_download_handler::ReleasedHoldVerdict;
            let imported = verdict == ReleasedHoldVerdict::Imported;
            let activity_item = Some(tracked_download_activity_queue_item(td));
            if imported {
                tracker
                    .persist_terminal_state_by_download_id(
                        app,
                        download_id,
                        TrackedDownloadState::Imported,
                    )
                    .await;
                finalize_tracked_terminal_state_for_download(
                    app,
                    tracker,
                    download_id,
                    TrackedDownloadState::Imported,
                )
                .await;
            } else if verdict == ReleasedHoldVerdict::Unproven {
                // Still an operator decision point, now for a different
                // reason: record it durably so a restart shows why the
                // download stays blocked rather than the released hold.
                crate::tracked_downloads::persist_import_blocked_state_marker(
                    app,
                    td,
                    crate::tracked_downloads::ImportBlockedReason::AfterImport,
                    td.status_messages.first().map(|message| message.text.as_str()),
                )
                .await;
            }
            publish_runtime_tracked_download_and_activity_item(app, tracker, activity_item).await;
            let _ = reply.send(Ok(match verdict {
                ReleasedHoldVerdict::Imported => HeldImportReleaseSettlement::Imported,
                ReleasedHoldVerdict::AwaitingImport => HeldImportReleaseSettlement::AwaitingImport,
                ReleasedHoldVerdict::Unproven => HeldImportReleaseSettlement::Unproven,
            }));
        }
        TrackedDownloadCommand::MarkImportedIfAwaitingImport {
            source_identity: _,
            canonical_download_id,
            record_completed_at,
            proven_by_placement,
            reply,
        } => {
            use crate::tracked_downloads::{
                ManualImportRecoveryOutcome, ManualImportRecoveryVerdict,
                manual_import_recovery_verdict, placed_import_recovery_verdict,
            };

            // Only the canonical download the record names can be recovered;
            // the locator alone cannot tell a re-grab from the settled row of
            // a deleted title.
            let Some(download_id) = canonical_download_id
                .filter(|download_id| tracker.get_by_download_id(*download_id).is_some())
            else {
                let _ = reply.send(Ok(ManualImportRecoveryOutcome::Untracked));
                return;
            };
            if tracker
                .get_by_download_id(download_id)
                .is_some_and(|tracked| tracked_work_in_flight.contains(&tracked.id))
            {
                let _ = reply.send(Ok(ManualImportRecoveryOutcome::Busy));
                return;
            }
            let Some(tracked) = tracker.get_mut_by_download_id(download_id) else {
                let _ = reply.send(Ok(ManualImportRecoveryOutcome::Untracked));
                return;
            };
            // A stale record must never terminalize a fresh download that
            // merely reuses the item id (see `manual_import_recovery_verdict`),
            // and an already-imported download is reported as unchanged so the
            // caller does not keep acting on it every tick.
            let verdict = if proven_by_placement {
                placed_import_recovery_verdict(tracked, record_completed_at)
            } else {
                manual_import_recovery_verdict(tracked, record_completed_at)
            };
            if verdict != ManualImportRecoveryVerdict::MarkImported
            {
                let _ = reply.send(Ok(ManualImportRecoveryOutcome::Unchanged));
                return;
            }

            tracked.state = TrackedDownloadState::Imported;
            tracked.status = TrackedDownloadStatus::Ok;
            tracked.status_messages.clear();
            let activity_item = Some(tracked_download_activity_queue_item(tracked));
            tracker
                .persist_terminal_state_by_download_id(
                    app,
                    download_id,
                    TrackedDownloadState::Imported,
                )
                .await;
            finalize_tracked_terminal_state_for_download(
                app,
                tracker,
                download_id,
                TrackedDownloadState::Imported,
            )
            .await;
            publish_runtime_tracked_download_and_activity_item(app, tracker, activity_item).await;
            let _ = reply.send(Ok(ManualImportRecoveryOutcome::Marked));
        }
        TrackedDownloadCommand::SetImportTrackingDismissed { id, expected_download_id, dismissed, reply } => {
            let result = async {
                let (runtime_id, download_id) = resolve_tracked_command_download(tracker, &id)
                    .ok_or_else(|| AppError::not_found_reason(
                        crate::IntegrationReason::TrackedDownloadNotFound,
                        format!("tracked download {id}")))?;
                let tracked = tracker.get_by_download_id(download_id)
                    .expect("resolved tracked download disappeared").clone();
                if !import_tracking_request_names_download(
                    &expected_download_id, download_id,
                    tracked.client_item.download_id.as_deref())
                {
                    return Err(AppError::validation_refused(
                        crate::IntegrationReason::ImportTrackingDownloadChanged,
                        "The client item now belongs to a different download"));
                }
                if tracked_work_in_flight.contains(&runtime_id)
                    || tracked.state == TrackedDownloadState::Importing
                    || crate::import_workflow::find_active_manual_import_for_source(app,
                        Some(&tracked.client_id), &tracked.client_type,
                        &tracked.client_item.download_client_item_id).await?.is_some()
                {
                    return Err(AppError::validation_refused(
                        crate::IntegrationReason::TrackedDownloadBusyProcessing,
                        "Import work is active for this source"));
                }
                // Resume restores the block it dismissed. The blocked-row checks
                // then run as before, including the guards that keep an assigned
                // title or a post-import block out of automatic import.
                let next = if dismissed {
                    TrackedDownloadState::ImportDismissed
                } else {
                    TrackedDownloadState::ImportBlocked
                };
                if tracked.state == next {
                    return Ok(None);
                }
                let expected = if dismissed { TrackedDownloadState::ImportBlocked }
                    else { TrackedDownloadState::ImportDismissed };
                if tracked.state != expected {
                    return Err(AppError::validation_refused(
                        crate::IntegrationReason::ImportTrackingStateNotEligible,
                        "Only a blocked import can be dismissed, and only a dismissed import can be resumed"));
                }
                let source = tracked_download_source_identity(&tracked);
                let repository = &app.services.workflow.download_submissions;
                let identity = if let Some(source) = &source {
                    repository.get_submission_identity(source).await?.unwrap_or_default()
                } else { Default::default() };
                // Use the canonical grab id: another grab with the same torrent hash
                // must never inherit this operator decision. No cleanup/ignore finalizer,
                // reacquisition, client commands, or import completion is performed here.
                let preserved = ["imported", "imported_seeding", "failed", "ignored"];
                // Keep the block's reason and detail on both sides of a dismissal,
                // so a restart or a resume still knows why the import was blocked.
                let reason = repository.get_identity_tracked_state_reason_for_download(
                    Some(&download_id), &identity, source.as_ref()).await?;
                let detail = repository.get_identity_tracked_state_detail_for_download(
                    Some(&download_id), &identity, source.as_ref()).await?;
                let previous = repository.upsert_identity_tracked_state_for_download_returning_previous(
                    crate::IdentityTrackedStateTarget {
                        canonical_download_id: Some(&download_id), identity: &identity,
                        source_identity: source.as_ref(),
                    }, next.as_str(), &preserved, reason.as_deref(), detail.as_deref()).await?;
                if previous.as_deref().is_some_and(|state| preserved.contains(&state)) {
                    return Err(AppError::validation_refused(
                        crate::IntegrationReason::ImportTrackingAlreadyResolved,
                        "The download has already been resolved"));
                }
                // The canonical identity marker is the authoritative durable write.
                // Do not separately update the legacy locator row: that would make
                // dismissal a partial two-transaction mutation and could touch a re-grab.
                app.runtime.acquisition.invalidate_download_registry_observations();
                let td = tracker.get_mut_by_download_id(download_id)
                    .expect("serialized tracked download disappeared");
                // Only the state changes. The status, its messages and the retry
                // bookkeeping stay, so a resumed row is exactly the row that was
                // blocked, with its warning back in view.
                td.state = next;
                let activity_item = tracked_download_activity_queue_item(td);
                app.emit_download_queue_item_command_issued_event(actor, id.clone(),
                    if dismissed { scryer_domain::DownloadQueueCommandAction::DismissImportWarning }
                    else { scryer_domain::DownloadQueueCommandAction::ResumeImportTracking }).await;
                Ok(Some(activity_item))
            }.await;
            match result {
                Ok(item) => {
                    publish_runtime_tracked_download_and_activity_item(app, tracker, item).await;
                    let _ = reply.send(Ok(()));
                }
                Err(error) => { let _ = reply.send(Err(error)); }
            }
        }
        TrackedDownloadCommand::Ignore { id, reply } => {
            let requested_id = id;
            let target = resolve_tracked_command_download(tracker, &requested_id);
            if let Some((id, _)) = &target
                && tracked_work_in_flight.contains(id)
            {
                let _ = reply.send(Err(AppError::validation_refused(crate::IntegrationReason::TrackedDownloadBusyProcessing, format!(
                    "tracked download {requested_id} is busy processing"
                ))));
                return;
            }
            let tracked =
                target.and_then(|(_, download_id)| tracker.get_by_download_id(download_id));
            let tracked = tracked.map(|tracked| {
                (
                    tracked.download_id,
                    tracked_download_source_identity(tracked),
                )
            });
            let mut activity_item = None;
            let result = async {
                let Some((download_id, source_identity)) = tracked else {
                    return Err(AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!(
                        "tracked download {requested_id}"
                    )));
                };
                if let Some(source_identity) = source_identity {
                    match finalize_scryer_download_ignored(
                        app,
                        crate::domain_events::DomainEventActor::from(actor),
                        source_identity,
                    )
                    .await?
                    {
                        FinalizeIgnoredOutcome::Finalized
                        | FinalizeIgnoredOutcome::NoSubmission => {}
                        FinalizeIgnoredOutcome::PreservedTerminal(state) => {
                            return Err(preserved_terminal_ignore_error(&state));
                        }
                    }
                }
                let td = tracker
                    .get_mut_by_download_id(download_id)
                    .expect("serialized tracked download disappeared while ignoring");
                td.state = TrackedDownloadState::Ignored;
                td.status = TrackedDownloadStatus::Ok;
                td.status_messages.clear();
                activity_item = Some(tracked_download_activity_queue_item(td));
                tracker
                    .persist_terminal_state_by_download_id(
                        app,
                        download_id,
                        TrackedDownloadState::Ignored,
                    )
                    .await;
                finalize_tracked_terminal_state_for_download(
                    app,
                    tracker,
                    download_id,
                    TrackedDownloadState::Ignored,
                )
                .await;
                Ok(())
            }
            .await;
            if result.is_ok() {
                publish_runtime_tracked_download_and_activity_item(app, tracker, activity_item)
                    .await;
            }
            let _ = reply.send(result);
        }
        TrackedDownloadCommand::Forget { id, reply } => {
            if let Some((_, download_id)) = resolve_tracked_command_download(tracker, &id) {
                tracker.stop_tracking_download(download_id);
            }
            publish_runtime_tracked_download_snapshot_cache(app, tracker).await;
            let _ = reply.send(Ok(()));
        }
        TrackedDownloadCommand::ForgetMany {
            title_ids,
            download_ids,
        } => {
            app.runtime
                .acquisition
                .invalidate_download_registry_observations();
            let title_ids = title_ids.into_iter().collect::<HashSet<_>>();
            let download_ids = download_ids.into_iter().collect::<HashSet<_>>();
            let removed = tracker
                .get_all()
                .into_iter()
                .filter(|tracked| {
                    tracked
                        .title_id
                        .as_ref()
                        .is_some_and(|id| title_ids.contains(id))
                        || download_ids.contains(&tracked.download_id)
                })
                .map(|tracked| tracked.download_id)
                .collect::<Vec<_>>();
            for id in &removed {
                tracker.stop_tracking_download(*id);
            }
            if !removed.is_empty() {
                publish_runtime_tracked_download_snapshot_cache(app, tracker).await;
            }
        }
        TrackedDownloadCommand::ForgetForTitle {
            title_id,
            download_ids,
            reply,
        } => {
            let removed = tracker.forget_for_title(&title_id, &download_ids);
            publish_runtime_tracked_download_snapshot_cache(app, tracker).await;
            let _ = reply.send(Ok(removed));
        }
        TrackedDownloadCommand::ReassignTitle {
            from_title_id,
            to_title_id,
            facet,
            download_ids,
            reply,
        } => {
            let reassigned = tracker.reassign_title(
                &from_title_id,
                &to_title_id,
                facet.as_deref(),
                &download_ids,
            );
            publish_runtime_tracked_download_snapshot_cache(app, tracker).await;
            let _ = reply.send(Ok(reassigned));
        }
        TrackedDownloadCommand::MarkFailed {
            id,
            skip_reacquire,
            reply,
        } => {
            let requested_id = id;
            let target = resolve_tracked_command_download(tracker, &requested_id);
            if let Some((id, _)) = &target
                && tracked_work_in_flight.contains(id)
            {
                let _ = reply.send(Err(AppError::validation_refused(
                    crate::IntegrationReason::TrackedDownloadBusyProcessing,
                    format!("tracked download {requested_id} is busy processing"),
                )));
                return;
            }
            let Some(tracked) = target
                .and_then(|(_, download_id)| tracker.get_by_download_id(download_id))
                .cloned()
            else {
                let _ = reply.send(Err(AppError::not_found_reason(
                    crate::IntegrationReason::TrackedDownloadNotFound,
                    format!("tracked download {requested_id}"),
                )));
                return;
            };
            // A grab history that could not be read is not a missing one: the
            // refusal below tells the operator the history does not exist.
            let has_grabbed_submission =
                match crate::failed_download_handler::tracked_download_grabbed_submission_lookup(
                    app, &tracked,
                )
                .await
                {
                    Ok(found) => found,
                    Err(error) => {
                        tracing::warn!(
                            download_id = %tracked.download_id,
                            error = %error,
                            "could not read grab history for a manual failure request"
                        );
                        let _ = reply.send(Err(AppError::Repository(
                            "could not read this download's grab history; download preserved"
                                .into(),
                        )));
                        return;
                    }
                };
            if !has_grabbed_submission {
                let _ = reply.send(Err(AppError::validation_refused(
                    crate::IntegrationReason::DownloadNotGrabbed,
                    "This download has no verified Scryer grab history. It was not blocklisted or deleted, and no replacement search was requested.",
                )));
                return;
            }
            if !crate::tracked_downloads::persist_tracked_download_state_marker(
                app,
                &tracked,
                TrackedDownloadState::FailedPending,
                Some(if skip_reacquire {
                    crate::tracked_downloads::TrackedFailureReason::ManualCleanupNoReacquire.code()
                } else {
                    crate::tracked_downloads::TrackedFailureReason::ManualCleanup.code()
                }),
                None,
            )
            .await
            {
                let _ = reply.send(Err(AppError::Repository(
                    "could not persist manual blocklist request; download preserved".into(),
                )));
                return;
            }
            let result = if let Some(td) = tracker.get_mut_by_download_id(tracked.download_id) {
                td.state = TrackedDownloadState::FailedPending;
                td.status = TrackedDownloadStatus::Error;
                td.status_messages.clear();
                td.skip_reacquire_on_failure = skip_reacquire;
                td.manual_failure_cleanup = true;
                td.blocklist_confirmation_failed = false;
                let completed_lookup =
                    crate::completed_download_handler::CompletedDownloadLookup::default();
                let _ = try_dispatch_tracked_download_background_work(
                    app,
                    actor,
                    tracker,
                    tracked_work_in_flight,
                    tracked_work_result_tx,
                    tracked.download_id,
                    &completed_lookup,
                );
                Ok(())
            } else {
                Err(AppError::not_found_reason(
                    crate::IntegrationReason::TrackedDownloadNotFound,
                    format!("tracked download {requested_id}"),
                ))
            };
            if result.is_ok() {
                let activity_item = tracker
                    .get_by_download_id(tracked.download_id)
                    .map(tracked_download_activity_queue_item);
                publish_runtime_tracked_download_and_activity_item(app, tracker, activity_item)
                    .await;
            }
            let _ = reply.send(result);
        }
        TrackedDownloadCommand::RetryImport { id, reply } => {
            let requested_id = id;
            let target = resolve_tracked_command_download(tracker, &requested_id);
            if let Some((id, _)) = &target
                && tracked_work_in_flight.contains(id)
            {
                let _ = reply.send(Err(AppError::validation_refused(crate::IntegrationReason::TrackedDownloadBusyProcessing, format!(
                    "tracked download {requested_id} is busy processing"
                ))));
                return;
            }
            let Some(td) = target
                .and_then(|(_, download_id)| tracker.get_by_download_id(download_id))
                .cloned()
            else {
                let _ = reply.send(Err(AppError::not_found_reason(crate::IntegrationReason::TrackedDownloadNotFound, format!(
                    "tracked download {requested_id}"
                ))));
                return;
            };
            if td.state == TrackedDownloadState::ImportPending && td.import_retry_at().is_some() {
                let result = retry_waiting_tracked_import_now(app, tracker, &td).await;
                let _ = reply.send(result);
                return;
            }
            if td.state == TrackedDownloadState::ImportBlocked && td.source_fault().is_some() {
                match crate::import_workflow::tracked_import_record(app, &td).await {
                    // An attempt is on record, and its own retry repeats it.
                    Ok(Some(_)) => {}
                    Ok(None) => {
                        let result = recheck_blocked_import_source(app, tracker, &td).await;
                        let _ = reply.send(result);
                        return;
                    }
                    Err(error) => {
                        let _ = reply.send(Err(error));
                        return;
                    }
                }
            }
            let app = app.clone();
            let actor = actor.clone();
            // Execute outside the command loop: the common retry path reserves this tracker.
            tokio::spawn(async move {
                let result = crate::import_workflow::retry_tracked_import(&app, &actor, &td).await;
                let _ = reply.send(result.map(|_| ()));
            });
        }
        TrackedDownloadCommand::AssignTitle {
            id,
            title,
            submission,
            actor_snapshot,
            reply,
        } => {
            let result = assign_tracked_download_title_command(
                app,
                tracker,
                tracked_work_in_flight,
                id,
                *title,
                *submission,
                actor_snapshot,
            )
            .await;
            let _ = reply.send(result);
        }
        TrackedDownloadCommand::CompletedSource { identity, reply } => {
            let _ = reply.send(tracker.completed_source_for_identity(&identity));
        }
        TrackedDownloadCommand::Snapshot { ids, reply } => {
            let snapshot = ids
                .into_iter()
                .filter_map(|id| {
                    tracker
                        .resolve_cached_download_id(&id)
                        .and_then(|download_id| tracker.get_by_download_id(download_id))
                        .map(|tracked| (id, tracked_download_queue_snapshot(tracked)))
                })
                .collect();
            let _ = reply.send(snapshot);
        }
        TrackedDownloadCommand::UntrackedExtractions { keys, reply } => {
            let _ = reply.send(tracker.untracked_extraction_keys(keys));
        }
    }
}
/// Ends the retry backoff of an automatic import so the next tracker pass
/// runs it, the way the automatic re-attempt would have once the backoff ran
/// out. Like the operator's retry of a blocked import, this resets the
/// stalled-pass count and the backoff delay: an attempt that fails again
/// starts the backoff from its first step.
///
/// Nothing is queued: the pass dispatches the import as it dispatches any
/// other, taking a preparation permit and then trying the source. While
/// another import holds the source this refuses, and if one takes it before
/// the pass runs, that pass is refused by the source permit and goes back
/// into the backoff.
async fn retry_waiting_tracked_import_now(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    td: &TrackedDownload,
) -> AppResult<()> {
    restart_tracked_import(app, tracker, td, TrackedDownloadState::ImportPending).await
}

/// Sends a download blocked before any import ran, because its source could
/// not be read, back to the completed-path check. The next tracker pass reads
/// the source again: a cause that is gone lets the import run, one that is
/// still there blocks it again.
async fn recheck_blocked_import_source(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    td: &TrackedDownload,
) -> AppResult<()> {
    restart_tracked_import(app, tracker, td, TrackedDownloadState::Downloading).await
}

/// Resets a download's automatic import and starts it again from
/// `restart_at`, unless another import holds its source.
async fn restart_tracked_import(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    td: &TrackedDownload,
    restart_at: TrackedDownloadState,
) -> AppResult<()> {
    if app
        .runtime
        .imports
        .execution_coordinator
        .source_is_held(
            &td.client_id,
            &td.client_type,
            &td.client_item.download_client_item_id,
        )
        .await
    {
        return Err(AppError::validation_refused(
            crate::ImportReason::DownloadAlreadyBeingImported,
            "this download is already being imported",
        ));
    }
    let Some(live) = tracker.get_mut_by_download_id(td.download_id) else {
        return Err(AppError::not_found_reason(
            crate::IntegrationReason::TrackedDownloadNotFound,
            format!("tracked download {}", td.id),
        ));
    };
    let had_stalled_passes = live.stalled_import_passes > 0;
    live.reset_for_import_retry();
    live.state = restart_at;
    // The count survives a restart only through its persisted copy, so the
    // reset is written too. One write, and only when there was a count.
    if had_stalled_passes {
        crate::tracked_downloads::persist_stalled_import_passes(app, live).await;
    }
    let item = tracker
        .get_by_download_id(td.download_id)
        .map(tracked_download_activity_queue_item);
    publish_runtime_tracked_download_and_activity_item(app, tracker, item).await;
    Ok(())
}

fn prepare_tracked_download_background_work_dispatch(
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
) -> Option<(TrackedDownloadBackgroundWorkKind, TrackedDownload)> {
    let td = tracker.get_mut_by_download_id(download_id)?;
    match td.state {
        TrackedDownloadState::ImportPending => {
            if td.waiting_for_completed_history {
                return None;
            }
            if td.import_retry_deferred(chrono::Utc::now()) {
                return None;
            }
            Some((TrackedDownloadBackgroundWorkKind::Import, td.clone()))
        }
        TrackedDownloadState::FailedPending => {
            Some((TrackedDownloadBackgroundWorkKind::Failed, td.clone()))
        }
        _ => None,
    }
}

fn trackable_import_work_completed_lookup_items(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
    trackable_ids: &[scryer_domain::download_identity::DownloadId],
) -> Vec<DownloadQueueItem> {
    let now = chrono::Utc::now();
    trackable_ids
        .iter()
        .filter_map(|download_id| {
            tracker.get_by_download_id(*download_id).and_then(|td| {
                if !tracked_work_in_flight.contains(&td.id)
                    && td.state == TrackedDownloadState::ImportPending
                    && !td.import_retry_deferred(now)
                {
                    Some(td.client_item.clone())
                } else {
                    None
                }
            })
        })
        .collect()
}

fn trackable_ids_excluding_client_types(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    excluded_client_types: &[&str],
) -> Vec<scryer_domain::download_identity::DownloadId> {
    tracker
        .get_all()
        .into_iter()
        .filter(|td| td.is_trackable && !td.state.is_terminal())
        .filter(|td| {
            !crate::tracked_downloads::tracked_client_type_is_excluded(
                &td.client_type,
                excluded_client_types,
            )
        })
        .map(|td| td.download_id)
        .collect()
}

fn excluded_completed_history_retry_items(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
    excluded_client_types: &[&str],
) -> Vec<(
    scryer_domain::download_identity::DownloadId,
    String,
    DownloadQueueItem,
)> {
    tracker
        .get_all()
        .into_iter()
        .filter(|td| td.is_trackable)
        .filter(|td| td.client_item.state == scryer_domain::DownloadQueueState::Completed)
        .filter(|td| excluded_completed_history_retry_candidate(td))
        .filter(|td| !td.import_attempted)
        .filter(|td| !tracked_work_in_flight.contains(&td.id))
        .filter(|td| {
            crate::tracked_downloads::tracked_client_type_is_excluded(
                &td.client_type,
                excluded_client_types,
            )
        })
        .map(|td| (td.download_id, td.id.clone(), td.client_item.clone()))
        .collect()
}

fn excluded_completed_history_retry_candidate(
    td: &crate::tracked_downloads::TrackedDownload,
) -> bool {
    (td.state == TrackedDownloadState::ImportPending && td.waiting_for_completed_history)
        || (td.state == TrackedDownloadState::Downloading && td.path_missing_since.is_some())
}

fn tracked_download_ready_for_retry_dispatch(
    td: &crate::tracked_downloads::TrackedDownload,
    now: chrono::DateTime<chrono::Utc>,
) -> bool {
    td.is_trackable
        && td.state == TrackedDownloadState::ImportPending
        && !td.waiting_for_completed_history
        && !td.import_attempted
        && !td.import_retry_deferred(now)
}

struct TrackedDownloadHistoryRetryDrain {
    drain: TrackedDownloadWorkDrain,
    revalidated: bool,
}

async fn build_excluded_completed_history_retry_drain(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
    excluded_client_types: &[&str],
) -> TrackedDownloadHistoryRetryDrain {
    let retry_items = excluded_completed_history_retry_items(
        tracker,
        tracked_work_in_flight,
        excluded_client_types,
    );
    if retry_items.is_empty() {
        return TrackedDownloadHistoryRetryDrain {
            drain: TrackedDownloadWorkDrain::empty(),
            revalidated: false,
        };
    }

    let lookup_items = retry_items
        .iter()
        .map(|(_, _, item)| item.clone())
        .collect::<Vec<_>>();
    let mut completed_lookup =
        crate::completed_download_handler::load_completed_download_lookup_for_tracked_client_items_excluding_client_types(
            app,
            &lookup_items,
            DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT,
            &[],
        )
        .await
        .unwrap_or_default();
    let mut retry_ids = Vec::new();
    let mut revalidated = false;

    // A long-stuck item can age out of the recent window and would otherwise
    // never match again. This used to be handled by asking the client for each
    // missing row individually — but for nzbget that "targeted" lookup is a
    // full history fetch (its API has no id filter), so a cycle cost one whole
    // history download PER STUCK ITEM, sequentially. Worse, the rows were
    // already in hand: the batch load above fetches the client's history in
    // full and then TRUNCATES to the recent limit, so the per-item calls were
    // re-downloading rows this function had just discarded.
    //
    // The population that triggers it is exactly the population that grows when
    // completions are being missed, so it degraded precisely when it was most
    // needed: slower fetches, feedback timeouts, client backoff, more stranded
    // items. One widened batch refresh, at most once per cycle, replaces all of
    // it — bounded work regardless of how many items are stuck.
    if retry_items.iter().any(|(download_id, _, _)| {
        !tracker
            .get_by_download_id(*download_id)
            .is_some_and(|td| completed_lookup.matches_tracked_download(td))
    }) {
        let widened =
            crate::completed_download_handler::load_completed_download_lookup_for_tracked_client_items_excluding_client_types(
                app,
                &lookup_items,
                DOWNLOAD_QUEUE_STUCK_COMPLETED_LOOKUP_LIMIT,
                &[],
            )
            .await;
        if let Some(widened) = widened {
            completed_lookup.merge(widened);
        }
    }

    for (download_id, id, item) in retry_items {
        let has_completed_history = tracker
            .get_by_download_id(download_id)
            .is_some_and(|td| completed_lookup.matches_tracked_download(td));
        if !has_completed_history {
            tracing::debug!(
                id = %id,
                client_type = %item.client_type,
                "no completed history for stuck download; will retry next cycle"
            );
            continue;
        }

        if let Some(td) = tracker.get_mut_by_download_id(download_id) {
            if td.waiting_for_completed_history && td.state == TrackedDownloadState::ImportPending {
                td.state = TrackedDownloadState::Downloading;
            }
            crate::completed_download_handler::check_with_lookup(app, td, Some(&completed_lookup))
                .await;
            revalidated = true;
        }

        let now = chrono::Utc::now();
        if tracker.get_by_download_id(download_id).is_some_and(|td| {
            tracked_download_ready_for_retry_dispatch(td, now)
                && completed_lookup.matches_tracked_download(td)
        }) {
            retry_ids.push(download_id);
        }
    }

    TrackedDownloadHistoryRetryDrain {
        drain: TrackedDownloadWorkDrain::new(retry_ids, completed_lookup),
        revalidated,
    }
}

async fn try_dispatch_excluded_completed_history_retry(
    app: &AppUseCase,
    actor: &User,
    runtime: &mut TrackedDownloadRuntimeState,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    excluded_client_types: &[&str],
) {
    if excluded_client_types.is_empty() || runtime.tracked_work_drain.has_pending() {
        return;
    }

    let retry_drain = build_excluded_completed_history_retry_drain(
        app,
        &mut runtime.tracker,
        &runtime.tracked_work_in_flight,
        excluded_client_types,
    )
    .await;
    let revalidated = retry_drain.revalidated;
    runtime.tracked_work_drain = retry_drain.drain;

    let mut dispatched = false;
    while try_dispatch_next_tracked_download_background_work(
        app,
        actor,
        &mut runtime.tracker,
        &mut runtime.tracked_work_in_flight,
        result_tx,
        &mut runtime.tracked_work_drain,
    ) {
        dispatched = true;
    }
    if dispatched || revalidated {
        publish_runtime_tracked_download_snapshot_cache(app, &runtime.tracker).await;
    }
}

async fn build_tracked_download_work_drain(
    app: &AppUseCase,
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
    trackable_ids: &[scryer_domain::download_identity::DownloadId],
    excluded_client_type_refs: &[&str],
) -> TrackedDownloadWorkDrain {
    let import_lookup_items = trackable_import_work_completed_lookup_items(
        tracker,
        tracked_work_in_flight,
        trackable_ids,
    );
    let completed_lookup = if !import_lookup_items.is_empty() {
        crate::completed_download_handler::load_completed_download_lookup_for_tracked_client_items_excluding_client_types(
            app,
            &import_lookup_items,
            DOWNLOAD_QUEUE_RECENT_COMPLETED_LIMIT,
            excluded_client_type_refs,
        )
        .await
        .unwrap_or_default()
    } else {
        crate::completed_download_handler::CompletedDownloadLookup::default()
    };

    TrackedDownloadWorkDrain::new(trackable_ids.to_vec(), completed_lookup)
}

fn prepare_next_tracked_download_background_work_dispatch(
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
    drain: &mut TrackedDownloadWorkDrain,
) -> Option<(
    scryer_domain::download_identity::DownloadId,
    TrackedDownloadBackgroundWorkKind,
    TrackedDownload,
)> {
    let mut remaining = drain.pending_ids.len();
    while remaining > 0 {
        remaining -= 1;
        let download_id = drain.pending_ids.pop_front()?;
        if drain.attempted_ids.contains(&download_id) {
            continue;
        }
        if tracker
            .get_by_download_id(download_id)
            .is_some_and(|tracked| tracked_work_in_flight.contains(&tracked.id))
        {
            continue;
        }
        if let Some((kind, tracked)) =
            prepare_tracked_download_background_work_dispatch(tracker, download_id)
        {
            if kind == TrackedDownloadBackgroundWorkKind::Failed
                && failed_tracked_download_work_count(tracker, tracked_work_in_flight)
                    >= TRACKED_DOWNLOAD_FAILED_WORKER_LIMIT
            {
                drain.pending_ids.push_back(download_id);
                continue;
            }
            drain.attempted_ids.insert(download_id);
            return Some((download_id, kind, tracked));
        }
        drain.attempted_ids.insert(download_id);
    }

    None
}

fn failed_tracked_download_work_count(
    tracker: &crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &HashSet<String>,
) -> usize {
    tracked_work_in_flight
        .iter()
        .filter(|id| {
            tracker
                .find(id)
                .is_some_and(|tracked| tracked.state == TrackedDownloadState::FailedPending)
        })
        .count()
}

fn try_dispatch_next_tracked_download_background_work(
    app: &AppUseCase,
    actor: &User,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &mut HashSet<String>,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    drain: &mut TrackedDownloadWorkDrain,
) -> bool {
    let Some((download_id, kind, mut tracked)) =
        prepare_next_tracked_download_background_work_dispatch(
            tracker,
            tracked_work_in_flight,
            drain,
        )
    else {
        return false;
    };

    if tracked
        .title_id
        .as_deref()
        .is_some_and(|id| app.title_is_being_deleted(id))
    {
        return false;
    }

    let preparation_permit = if kind == TrackedDownloadBackgroundWorkKind::Import {
        let Some(permit) = app
            .runtime
            .imports
            .execution_coordinator
            .try_acquire_preparation()
        else {
            drain.attempted_ids.remove(&download_id);
            drain.pending_ids.push_front(download_id);
            return false;
        };
        if let Some(live) = tracker.get_mut_by_download_id(download_id) {
            crate::completed_download_handler::mark_importing(live);
            tracked = live.clone();
        }
        Some(permit)
    } else {
        None
    };

    dispatch_prepared_tracked_download_background_work(
        app,
        actor,
        tracked_work_in_flight,
        result_tx,
        kind,
        tracked,
        drain.completed_lookup.clone(),
        preparation_permit,
    );
    true
}

fn try_dispatch_tracked_download_background_work(
    app: &AppUseCase,
    actor: &User,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &mut HashSet<String>,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    download_id: scryer_domain::download_identity::DownloadId,
    completed_lookup: &crate::completed_download_handler::CompletedDownloadLookup,
) -> bool {
    if tracker
        .get_by_download_id(download_id)
        .is_some_and(|tracked| tracked_work_in_flight.contains(&tracked.id))
    {
        return false;
    }

    let Some((kind, mut tracked)) =
        prepare_tracked_download_background_work_dispatch(tracker, download_id)
    else {
        return false;
    };
    if kind == TrackedDownloadBackgroundWorkKind::Failed
        && failed_tracked_download_work_count(tracker, tracked_work_in_flight)
            >= TRACKED_DOWNLOAD_FAILED_WORKER_LIMIT
    {
        return false;
    }

    if tracked
        .title_id
        .as_deref()
        .is_some_and(|id| app.title_is_being_deleted(id))
    {
        return false;
    }

    let preparation_permit = if kind == TrackedDownloadBackgroundWorkKind::Import {
        let Some(permit) = app
            .runtime
            .imports
            .execution_coordinator
            .try_acquire_preparation()
        else {
            return false;
        };
        if let Some(live) = tracker.get_mut_by_download_id(download_id) {
            crate::completed_download_handler::mark_importing(live);
            tracked = live.clone();
        }
        Some(permit)
    } else {
        None
    };

    dispatch_prepared_tracked_download_background_work(
        app,
        actor,
        tracked_work_in_flight,
        result_tx,
        kind,
        tracked,
        completed_lookup.clone(),
        preparation_permit,
    );
    true
}

#[expect(
    clippy::too_many_arguments,
    reason = "dispatch wiring carries state needed by both manual and drain dispatch paths"
)]
fn dispatch_prepared_tracked_download_background_work(
    app: &AppUseCase,
    actor: &User,
    tracked_work_in_flight: &mut HashSet<String>,
    result_tx: &tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    kind: TrackedDownloadBackgroundWorkKind,
    tracked: TrackedDownload,
    completed_lookup: crate::completed_download_handler::CompletedDownloadLookup,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
) {
    let id = tracked.id.as_str();
    tracing::debug!(
        id = %id,
        work = kind.as_str(),
        active_workers = tracked_work_in_flight.len() + 1,
        failed_worker_limit = TRACKED_DOWNLOAD_FAILED_WORKER_LIMIT,
        "tracked: dispatched background work"
    );
    tracked_work_in_flight.insert(id.to_string());
    dispatch_tracked_download_background_work(
        app.clone(),
        actor.clone(),
        tracked,
        kind,
        result_tx.clone(),
        completed_lookup,
        preparation_permit,
    );
}
async fn tracked_work_is_retired(app: &AppUseCase, tracked: &TrackedDownload) -> AppResult<bool> {
    if let Some(title_id) = tracked.title_id.as_deref()
        && app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await?
            .is_none()
    {
        return Ok(true);
    }
    Ok(app
        .services
        .workflow
        .download_registry
        .load_binding(&tracked.download_id)
        .await?
        .is_some_and(|binding| binding.ended_at.is_some()))
}

fn dispatch_tracked_download_background_work(
    app: AppUseCase,
    actor: User,
    tracked: crate::tracked_downloads::TrackedDownload,
    kind: TrackedDownloadBackgroundWorkKind,
    result_tx: tokio::sync::mpsc::UnboundedSender<TrackedDownloadBackgroundWorkEvent>,
    completed_lookup: crate::completed_download_handler::CompletedDownloadLookup,
    preparation_permit: Option<tokio::sync::OwnedSemaphorePermit>,
) {
    tokio::spawn(async move {
        let started_at = Instant::now();
        let tracked_id = tracked.id.clone();
        let tracked_download_id = tracked.download_id;
        let worker = std::panic::AssertUnwindSafe(async move {
            let mut tracked = tracked;
            if tracked.title_id.as_deref().is_some_and(|id| app.title_is_being_deleted(id)) {
                if kind == TrackedDownloadBackgroundWorkKind::Import {
                    tracked.state = TrackedDownloadState::ImportPending;
                }
                return tracked;
            }
            // A queued drain item may predate deletion even when the forget
            // command could not be delivered. Recheck before starting work.
            match tracked_work_is_retired(&app, &tracked).await {
                Ok(true) => {
                    tracked.state = TrackedDownloadState::Ignored;
                    return tracked;
                }
                Err(error) => {
                    tracing::warn!(%error, download_id = %tracked.download_id, "cannot verify download ownership before background work");
                    if kind == TrackedDownloadBackgroundWorkKind::Import {
                        tracked.state = TrackedDownloadState::ImportPending;
                    }
                    return tracked;
                }
                Ok(false) => {}
            }

            match kind {
                TrackedDownloadBackgroundWorkKind::Import => {
                    let preparation_permit = preparation_permit
                        .expect("import dispatch requires a preparation permit");
                    let _ = crate::completed_download_handler::import_with_lookup_and_preparation_permit(
                        &app,
                        &actor,
                        &mut tracked,
                        &completed_lookup,
                        preparation_permit,
                    )
                    .await;
                }
                TrackedDownloadBackgroundWorkKind::Failed => {
                    crate::failed_download_handler::process_failed(&app, &mut tracked).await;
                }
            }

            tracked
        })
        .catch_unwind()
        .await;

        let outcome = match worker {
            Ok(tracked) => {
                tracing::debug!(
                    id = %tracked.id,
                    work = kind.as_str(),
                    elapsed_ms = started_at.elapsed().as_millis() as u64,
                    final_state = tracked.state.as_str(),
                    "tracked: background work completed"
                );
                Ok(tracked)
            }
            Err(_) => {
                let message = format!(
                    "tracked {} worker panicked before completion",
                    kind.as_str()
                );
                tracing::error!(
                    id = %tracked_id,
                    work = kind.as_str(),
                    elapsed_ms = started_at.elapsed().as_millis() as u64,
                    "tracked: background work crashed"
                );
                Err(message)
            }
        };
        let elapsed = started_at.elapsed();
        if result_tx
            .send(TrackedDownloadBackgroundWorkEvent::Finished(
                TrackedDownloadBackgroundWorkResult {
                    download_id: tracked_download_id,
                    id: tracked_id,
                    kind,
                    outcome,
                    elapsed,
                },
            ))
            .is_err()
        {
            tracing::debug!(
                work = kind.as_str(),
                "tracked background work result dropped after poller shutdown"
            );
        }
    });
}
async fn retry_deferred_tracked_download_work_results(
    app: &AppUseCase,
    runtime: &mut TrackedDownloadRuntimeState,
) {
    // Retain the finished work while ownership reads are unavailable. Keeping
    // its in-flight reservation prevents another worker from repeating it.
    for result in std::mem::take(&mut runtime.deferred_work_results) {
        if let Some(result) = handle_tracked_download_background_work_result(
            app,
            &mut runtime.tracker,
            &mut runtime.tracked_work_in_flight,
            result,
        )
        .await
        {
            runtime.deferred_work_results.push(result);
        }
    }
}

async fn handle_tracked_download_background_work_result(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    tracked_work_in_flight: &mut HashSet<String>,
    result: TrackedDownloadBackgroundWorkResult,
) -> Option<TrackedDownloadBackgroundWorkResult> {
    if let Some(tracked) = tracker.get_by_download_id(result.download_id) {
        match tracked_work_is_retired(app, tracked).await {
            Ok(true) => {
                tracked_work_in_flight.remove(&result.id);
                tracker.stop_tracking_download(result.download_id);
                crate::tracked_downloads::publish_runtime_tracked_download_snapshot_cache(
                    app, tracker,
                )
                .await;
                return None;
            }
            Err(error) => {
                tracing::warn!(%error, "cannot verify ownership of completed background work");
                return Some(result);
            }
            Ok(false) => {}
        }
    }
    tracked_work_in_flight.remove(&result.id);
    let Some(tracked) = tracker.get_mut_by_download_id(result.download_id) else {
        tracing::debug!(
            id = %result.id,
            work = result.kind.as_str(),
            elapsed_ms = result.elapsed.as_millis() as u64,
            "tracked background work finished after tracker entry disappeared"
        );
        return None;
    };

    let stalled_passes_before = tracked.stalled_import_passes;
    let state = match result.outcome {
        Ok(finished) => {
            merge_tracked_download_background_work_state(tracked, finished);
            tracked.state
        }
        Err(message) => {
            tracked.status = TrackedDownloadStatus::Error;
            tracked.status_messages.clear();
            tracked.status_messages.push(crate::tracked_downloads::TrackedStatusMessage::from(message));
            match result.kind {
                TrackedDownloadBackgroundWorkKind::Import => {
                    tracked.import_attempted = true;
                    tracked.state = TrackedDownloadState::ImportBlocked;
                    TrackedDownloadState::ImportBlocked
                }
                TrackedDownloadBackgroundWorkKind::Failed => {
                    // A failed worker has not confirmed the blocklist write.
                    // Keep explicit destructive requests pending for retry.
                    tracked.state = if tracked.manual_failure_cleanup {
                        TrackedDownloadState::FailedPending
                    } else {
                        TrackedDownloadState::Failed
                    };
                    tracked.state
                }
            }
        }
    };
    let download_id = tracked.download_id;
    let activity_item = tracked_download_activity_queue_item(tracked);

    if state.is_terminal() {
        tracing::info!(
            id = %result.id,
            state = state.as_str(),
            work = result.kind.as_str(),
            "tracked: persisting worker terminal state"
        );
        let persisted = tracker
            .persist_terminal_state_by_download_id(app, download_id, state)
            .await;
        if persisted {
            finalize_tracked_terminal_state_for_download(app, tracker, download_id, state).await;
        }
    } else if state == TrackedDownloadState::ImportBlocked
        && result.kind == TrackedDownloadBackgroundWorkKind::Import
        && let Some(td) = tracker.get_by_download_id(download_id)
    {
        // A rejected import is an operator decision point; record it durably
        // so restarts don't erase it and reconciliation doesn't re-offer it.
        crate::tracked_downloads::persist_import_blocked_state_marker(
            app,
            td,
            crate::tracked_downloads::ImportBlockedReason::after_import(td),
            td.status_messages.first().map(|message| message.text.as_str()),
        )
        .await;
    } else if state == TrackedDownloadState::ImportPending
        && result.kind == TrackedDownloadBackgroundWorkKind::Import
        && let Some(td) = tracker.get_by_download_id(download_id)
        && td.stalled_import_passes != stalled_passes_before
    {
        // Only a pass that changed the count writes, so the limit holds
        // across a restart without an idle write per poll.
        crate::tracked_downloads::persist_stalled_import_passes(app, td).await;
    }

    publish_runtime_tracked_download_and_activity_item(app, tracker, Some(activity_item)).await;
    None
}
/// Why a terminal settle is running.
///
/// A settled row that is still present in the client is re-created and
/// re-offered to the gate on **every** poll — that re-offering is what
/// eventually releases a parked torrent, but it also means an unguarded
/// lifecycle event would be recorded once per tick forever. Lifecycle history
/// therefore belongs to the transition, not to the re-offer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum TerminalSettleTrigger {
    /// The row just reached this terminal state (an import finished, or an
    /// operator marked/ignored it).
    Transition,
    /// The reconcile tick re-offering an already-settled row.
    Reconcile,
}

/// Test entry point by tracked id string: settles the first row carrying `id`.
/// Production callers address the row by `DownloadId`
/// ([`finalize_tracked_terminal_state_for_download`]), because the id string
/// is not unique across canonical downloads.
#[cfg(test)]
pub(crate) async fn finalize_tracked_terminal_state(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    id: &str,
    state: TrackedDownloadState,
) {
    let Some(download_id) = tracker.find(id).map(|tracked| tracked.download_id) else {
        return;
    };
    finalize_tracked_terminal_state_for_download(app, tracker, download_id, state).await;
}

pub(crate) async fn finalize_tracked_terminal_state_for_download(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
    state: TrackedDownloadState,
) {
    finalize_tracked_terminal_state_for_download_with(
        app,
        tracker,
        download_id,
        state,
        TerminalSettleTrigger::Transition,
        None,
    )
    .await;
}

/// Test entry point by tracked id string for
/// [`finalize_tracked_terminal_state_for_download_with`].
#[cfg(test)]
pub(crate) async fn finalize_tracked_terminal_state_with(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    id: &str,
    state: TrackedDownloadState,
    trigger: TerminalSettleTrigger,
    cache: Option<&crate::import::import::TerminalCleanupTickCache>,
) {
    let Some(download_id) = tracker.find(id).map(|tracked| tracked.download_id) else {
        return;
    };
    finalize_tracked_terminal_state_for_download_with(
        app,
        tracker,
        download_id,
        state,
        trigger,
        cache,
    )
    .await;
}

/// As `finalize_tracked_terminal_state_for_download`, reusing the reconcile
/// tick's shared reads. One-off callers (commands, recovery) pass `None` and
/// take the per-row path.
pub(crate) async fn finalize_tracked_terminal_state_for_download_with(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
    state: TrackedDownloadState,
    trigger: TerminalSettleTrigger,
    cache: Option<&crate::import::import::TerminalCleanupTickCache>,
) {
    let Some(td) = tracker.get_by_download_id(download_id) else {
        return;
    };

    // Dismissal must never reach the cleanup gate, including on reconcile/restart.
    if state == TrackedDownloadState::ImportDismissed { return; }

    // The settled download must stop conflicting new submissions for its
    // scope: the submission guard's 30s caches still hold it as accepted and
    // the cached client snapshot predates this transition, which would turn an
    // upgrade queued in that window into a phantom non-replaceable conflict.
    // Only the transition invalidates — reconcile re-offers a held row every
    // poll and would otherwise empty the caches on every tick.
    if trigger == TerminalSettleTrigger::Transition
        && let Some(title_id) = td.title_id.as_deref()
    {
        app.runtime
            .acquisition
            .download_submission_guards
            .forget_settled_download(title_id);
    }

    let cleanup = crate::import::import::reconcile_terminal_download_cleanup_for_tracked(
        app, td, state, cache,
    )
    .await;

    apply_terminal_cleanup_outcome(app, tracker, download_id, state, trigger, cleanup).await;
}

async fn apply_terminal_cleanup_outcome(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
    state: TrackedDownloadState,
    trigger: TerminalSettleTrigger,
    cleanup: crate::import::import::TerminalDownloadCleanup,
) {
    if cleanup.outcome == crate::import::import::TerminalDownloadCleanupOutcome::HeldForSeeding {
        if state == TrackedDownloadState::Failed
            && tracker
                .get_by_download_id(download_id)
                .is_some_and(|tracked| {
                    tracked.burned_by_import_gate
                        || crate::integration::stall_clock::failed_by_stall(tracked)
                })
        {
            // Keep the burned release, or the stalled one that finished since,
            // visibly failed while its torrent remains under the same seeding
            // obligation as an imported download; it deliberately records no
            // seeding history while it is held. Neither was imported, so
            // neither may graduate to it.
            const HELD_BURNED_TORRENT_MESSAGE: &str = "Kept in the download client until its seeding goal is met; the entry and its data are removed then.";
            if let Some(tracked) = tracker.get_mut_by_download_id(download_id)
                && !tracked
                    .status_messages
                    .iter()
                    .any(|message| message.kind == crate::tracked_downloads::TrackedStatusMessageKind::SeedingHold)
            {
                tracked
                    .status_messages
                    .push(crate::tracked_downloads::TrackedStatusMessage::new(crate::tracked_downloads::TrackedStatusMessageKind::SeedingHold, HELD_BURNED_TORRENT_MESSAGE));
            }
            return;
        }
        // Only the transition *into* the hold is history. A held torrent is
        // re-offered to the gate on every poll, and one event per tick would
        // bury the feed under the same fact.
        if state != TrackedDownloadState::ImportedSeeding
            && let Some(report) = cleanup.seeding
            && let Some(td) = tracker.get_by_download_id(download_id)
        {
            record_seeding_started_event(app, td, report).await;
        }
        park_tracked_download_in_imported_seeding(app, tracker, download_id).await;
        return;
    }

    if crate::import::import::terminal_download_cleanup_is_complete(cleanup.outcome) {
        // Closes the retention window this row's `seeding_started` opened. A
        // torrent that was never held has no window to close, so it gets no
        // seeding history — with one exception: a post-import handoff is a
        // one-shot fact ("Scryer stopped managing this torrent") that has to be
        // recorded even though nothing was ever retained. It is recorded only
        // on the transition, because a handed-off entry stays in the client and
        // is re-offered to the gate on every subsequent poll.
        let records_seeding_history = state == TrackedDownloadState::ImportedSeeding
            || (cleanup.outcome
                == crate::import::import::TerminalDownloadCleanupOutcome::HandedOff
                && trigger == TerminalSettleTrigger::Transition);
        if records_seeding_history && let Some(td) = tracker.get_by_download_id(download_id) {
            record_seeding_completed_event(app, td, cleanup.seeding).await;
        }
        // A held torrent that has now discharged its obligation graduates to
        // the real terminal state before it stops being tracked, so restart
        // recovery reads `imported`, not `imported_seeding`.
        if state == TrackedDownloadState::ImportedSeeding {
            promote_imported_seeding_to_imported(app, tracker, download_id).await;
        }
        if cleanup.outcome == crate::import::import::TerminalDownloadCleanupOutcome::StalledEntryKept
            && let Some(td) = tracker.get_mut_by_download_id(download_id)
            && !td.status_messages.iter().any(|message| {
                message.kind == crate::tracked_downloads::TrackedStatusMessageKind::StalledEntryKept
            })
        {
            const STALLED_ENTRY_KEPT_MESSAGE: &str = "This torrent stopped downloading and never finished. It stays in the download client with its partial data because its seeding profile never removes or the client reports it as private. Remove it there yourself if you no longer want it.";
            td.status_messages
                .push(crate::tracked_downloads::TrackedStatusMessage::new(
                    crate::tracked_downloads::TrackedStatusMessageKind::StalledEntryKept,
                    STALLED_ENTRY_KEPT_MESSAGE,
                ));
        }
        // An entry cleanup deliberately left in the client is not gone, so the
        // row cannot be forgotten: nothing else would notice the operator
        // removing it later, and its binding and `terminal_at` would stay open
        // forever. Keep it tracked and non-actionable — `Imported` is terminal,
        // so it is never re-offered for import — and let the absence prune end
        // the binding when the client stops listing it.
        //
        // Torrent clients only. A Usenet client's history is a rolling window:
        // an imported job leaving it is the window scrolling, not the operator
        // removing anything, and treating that as absence would end bindings on
        // a timer and churn the identity rows behind them.
        if crate::import::import::terminal_download_cleanup_leaves_entry_in_client(cleanup.outcome)
            && let Some(td) = tracker.get_mut_by_download_id(download_id)
            && crate::seeding_gate::download_job_is_torrent(app, &td.client_type, td.job_protocol)
        {
            td.completed_source = None;
            td.retained_in_client_after_cleanup = true;
            return;
        }
        tracker.stop_tracking_download(download_id);
    } else if let Some(td) = tracker.get_mut_by_download_id(download_id) {
        td.completed_source = None;
    }
}

/// The title and provider label both seeding events carry.
async fn seeding_event_context(
    app: &AppUseCase,
    tracked: &TrackedDownload,
) -> (Option<scryer_domain::Title>, Option<String>) {
    let title = match tracked.title_id.as_deref() {
        Some(title_id) => app
            .services
            .catalog
            .titles
            .get_by_id(title_id)
            .await
            .ok()
            .flatten(),
        None => None,
    };
    let source_provider =
        crate::integration::workflow::source_provider_label(tracked.indexer.as_deref(), None);
    (title, source_provider)
}

/// Record that a torrent was imported and its client entry is being retained
/// while it seeds — the event that opens the retention window.
async fn record_seeding_started_event(
    app: &AppUseCase,
    tracked: &TrackedDownload,
    report: crate::import::import::SeedingGateReport,
) {
    let (title, source_provider) = seeding_event_context(app, tracked).await;
    let payload =
        scryer_domain::DomainEventPayload::SeedingStarted(scryer_domain::SeedingStartedEventData {
            title: title
                .as_ref()
                .map(crate::domain_events::title_context_snapshot),
            download_client_item_id: tracked.client_item.download_client_item_id.clone(),
            client_id: (!tracked.client_id.trim().is_empty()).then(|| tracked.client_id.clone()),
            client_type: Some(tracked.client_type.clone()),
            source_provider,
            source_title: tracked.source_title.clone(),
            reason: report.reason.to_string(),
            seed_ratio: report.seed_ratio,
            seed_time_seconds: report.seed_time_seconds,
        });
    append_seeding_event(app, title.as_ref(), payload).await;
}

/// Record that the seeding obligation was discharged and what the gate did with
/// the client entry — the event that closes the retention window.
///
/// The report is absent when the gate never ran for this settle (the operator
/// turned `remove_completed` off while the torrent was parked); the window
/// still closes, with nothing removed.
async fn record_seeding_completed_event(
    app: &AppUseCase,
    tracked: &TrackedDownload,
    report: Option<crate::import::import::SeedingGateReport>,
) {
    let (title, source_provider) = seeding_event_context(app, tracked).await;
    let action = report
        .and_then(|report| report.action)
        .unwrap_or(crate::import::import::SeedingReleaseAction::Kept);
    let payload = scryer_domain::DomainEventPayload::SeedingCompleted(
        scryer_domain::SeedingCompletedEventData {
            title: title
                .as_ref()
                .map(crate::domain_events::title_context_snapshot),
            download_client_item_id: tracked.client_item.download_client_item_id.clone(),
            client_id: (!tracked.client_id.trim().is_empty()).then(|| tracked.client_id.clone()),
            client_type: Some(tracked.client_type.clone()),
            source_provider,
            source_title: tracked.source_title.clone(),
            action: action.as_str().to_string(),
            reason: report
                .map(|report| report.reason.to_string())
                .unwrap_or_else(|| "removal_not_configured".to_string()),
            seed_ratio: report.and_then(|report| report.seed_ratio),
            seed_time_seconds: report.and_then(|report| report.seed_time_seconds),
        },
    );
    append_seeding_event(app, title.as_ref(), payload).await;
}

/// A failed append must never disturb the seeding lifecycle: the events are a
/// record of what happened, not part of the decision.
async fn append_seeding_event(
    app: &AppUseCase,
    title: Option<&scryer_domain::Title>,
    payload: scryer_domain::DomainEventPayload,
) {
    // The poller acts on its own; there is no operator behind a seeding
    // transition, the same way there is none behind an automatic import.
    let actor = crate::DomainEventActor::system();
    let event = match title {
        Some(title) => crate::domain_events::new_title_domain_event(actor, title, payload),
        None => crate::domain_events::new_global_domain_event(actor, payload),
    };
    if let Err(error) = app.append_domain_event(event).await {
        tracing::warn!(error = %error, "failed to record a seeding history event");
    }
}

/// Park an imported-but-still-seeding torrent. The row stays in the tracker
/// (and therefore in the queue) and re-enters the gate on the next poll.
async fn park_tracked_download_in_imported_seeding(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
) {
    let Some(td) = tracker.get_mut_by_download_id(download_id) else {
        return;
    };
    if td.state == TrackedDownloadState::ImportedSeeding {
        // Already parked; re-persisting on every poll would be a write per
        // tick per held torrent for no new information.
        return;
    }
    td.state = TrackedDownloadState::ImportedSeeding;
    td.status = TrackedDownloadStatus::Ok;
    td.status_messages.clear();
    let snapshot = td.clone();
    tracing::info!(
        id = %snapshot.id,
        client_id = snapshot.client_id.as_str(),
        client_type = snapshot.client_type.as_str(),
        "tracked: imported, holding the client entry until the seeding goal is met"
    );
    crate::tracked_downloads::persist_tracked_download_state_marker(
        app,
        &snapshot,
        TrackedDownloadState::ImportedSeeding,
        Some("imported_seeding"),
        None,
    )
    .await;
}

async fn promote_imported_seeding_to_imported(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
    download_id: scryer_domain::download_identity::DownloadId,
) {
    let Some(td) = tracker.get_mut_by_download_id(download_id) else {
        return;
    };
    td.state = TrackedDownloadState::Imported;
    td.status = TrackedDownloadStatus::Ok;
    td.status_messages.clear();
    tracker
        .persist_terminal_state_by_download_id(app, download_id, TrackedDownloadState::Imported)
        .await;
}
pub(crate) async fn reconcile_terminal_tracked_downloads(
    app: &AppUseCase,
    tracker: &mut crate::tracked_downloads::TrackedDownloadService,
) {
    // Canonical DownloadId is the attempt boundary. A retained client item can
    // be grabbed again for the same title; its earlier attempt must never
    // settle the new one. Repeated observations already share one cache row.
    if app
        .services
        .workflow
        .download_submissions
        .supports_durable_download_cleanup()
    {
        use futures_util::StreamExt;
        let repository = &app.services.workflow.download_submissions;
        if let Err(error) = repository.seed_download_cleanup(100).await {
            tracing::warn!(error = %error, "failed to discover durable cleanup work");
            return;
        }
        let candidates = match repository.list_due_download_cleanup(100).await {
            Ok(candidates) => candidates,
            Err(error) => {
                tracing::warn!(error = %error, "failed to load durable cleanup work");
                return;
            }
        };
        // Drain every claim before applying any outcome. Claims and outcome
        // writes share one writer gate, and the gate hands itself to the next
        // waiter in line. Applying an outcome while the other claims sit in
        // the stream unpolled would queue that write behind a claim nobody
        // polls, and no write anywhere would ever get the gate again.
        let results: Vec<_> = futures_util::stream::iter(candidates).map(|candidate| async move {
            match repository.claim_download_cleanup(&candidate.download_id).await {
                Ok(crate::DownloadCleanupClaim::Claimed(record)) =>
                    crate::import::import::run_claimed_download_cleanup(app, *record, None).await,
                Ok(_) => None,
                Err(error) => {
                    tracing::warn!(download_id = %candidate.download_id, error = %error, "failed to claim cleanup");
                    None
                }
            }
        }).buffer_unordered(4).collect().await;
        // One line per tick that did work, instead of one per row: an upgrade
        // backfills every historical terminal download through here.
        let mut settled: std::collections::BTreeMap<String, usize> =
            std::collections::BTreeMap::new();
        let mut pending = 0usize;
        for result in results {
            if result.is_none() {
                pending += 1;
            }
            if let Some((download_id, tracked, cleanup)) = result {
                *settled.entry(format!("{:?}", cleanup.outcome)).or_default() += 1;
                let state = if let Some(tracked) = tracked {
                    let state = tracked.state;
                    // Re-seats the rebuild only into an empty slot; a live poller
                    // entry for this canonical download keeps its own id and
                    // flags. Either way the outcome is applied to the row cached
                    // under this claim's `DownloadId`.
                    tracker.restore_cleanup_download(tracked);
                    state
                } else if let Some(tracked) = tracker.get_by_download_id(download_id) {
                    tracked.state
                } else {
                    continue;
                };
                apply_terminal_cleanup_outcome(
                    app,
                    tracker,
                    download_id,
                    state,
                    TerminalSettleTrigger::Reconcile,
                    cleanup,
                )
                .await;
            }
        }
        if !settled.is_empty() || pending > 0 {
            tracing::info!(settled = ?settled, pending, "durable download cleanup tick");
        }
        // A retained entry can be rediscovered after its intent completed.
        // Replay that result without rerunning policy or client mutations.
        let retained: Vec<_> = tracker
            .get_all()
            .into_iter()
            .filter(|tracked| {
                tracked.state.is_import_settled() && !tracked.retained_in_client_after_cleanup
            })
            .map(|tracked| (tracked.download_id, tracked.state))
            .collect();
        for (download_id, state) in retained {
            if matches!(
                repository.has_pending_download_cleanup(&download_id).await,
                Ok(false)
            ) {
                finalize_tracked_terminal_state_for_download_with(
                    app,
                    tracker,
                    download_id,
                    state,
                    TerminalSettleTrigger::Reconcile,
                    None,
                )
                .await;
            }
        }
        return;
    }

    // `ImportedSeeding` is not terminal, but it has to be re-offered to the
    // gate on every poll — that re-evaluation is what eventually releases the
    // torrent once its goal is met. A row the gate already released and left in
    // the client is done with the gate; it stays tracked only so its absence is
    // noticed.
    let settled: Vec<&TrackedDownload> = tracker
        .get_all()
        .into_iter()
        .filter(|tracked| {
            tracked.state.is_import_settled() && !tracked.retained_in_client_after_cleanup
        })
        .collect();
    if settled.is_empty() {
        return;
    }

    let terminal_ids: Vec<(
        scryer_domain::download_identity::DownloadId,
        TrackedDownloadState,
    )> = settled
        .iter()
        .map(|tracked| (tracked.download_id, tracked.state))
        .collect();
    // Every settled row is re-offered to the gate below, and each one used to
    // pay for its own seed-goal query, title lookup and routing-entry read.
    // One batched prefetch up front, then memoized reads for the rest — held
    // torrents are the common case, so this is a per-tick cost that would
    // otherwise scale with the seeding backlog.
    let identities: Vec<crate::ClientJobLocator> = settled
        .iter()
        .filter_map(|tracked| tracked_download_source_identity(tracked))
        .collect();
    let cache = crate::import::import::TerminalCleanupTickCache::prefetch(app, &identities).await;

    for (download_id, state) in terminal_ids {
        finalize_tracked_terminal_state_for_download_with(
            app,
            tracker,
            download_id,
            state,
            TerminalSettleTrigger::Reconcile,
            Some(&cache),
        )
        .await;
    }
}

pub(crate) fn tracked_download_source_identity(tracked: &TrackedDownload) -> Option<crate::ClientJobLocator> {
    let client_type = tracked.client_type.trim();
    let item_id = tracked.client_item.download_client_item_id.trim();
    if client_type.is_empty() || item_id.is_empty() {
        return None;
    }
    Some(crate::ClientJobLocator::new(
        Some(tracked.client_id.as_str()),
        client_type,
        item_id,
    ))
}

/// The id of the first cached download, in the order given, that carries
/// each source identity: what a `find` over the same entries returns for it.
pub(crate) fn first_tracked_download_id_by_source<'a>(
    tracked: impl IntoIterator<Item = &'a TrackedDownload>,
) -> HashMap<crate::ClientJobLocator, scryer_domain::download_identity::DownloadId> {
    let mut by_source = HashMap::new();
    for tracked in tracked {
        if let Some(source) = tracked_download_source_identity(tracked) {
            by_source.entry(source).or_insert(tracked.download_id);
        }
    }
    by_source
}

#[cfg(all(test, unit_test_group = "8"))]
mod bridged_exclusion_tests {
    use super::{
        DownloadQueueProjectionSource, TrackedDownloadRuntimeState,
        effective_excluded_client_types, remove_ended_bridge_projections,
    };
    use crate::tracked_downloads::BridgedClientTypesHandle;

    #[test]
    fn an_unwired_handle_changes_nothing() {
        let handle = BridgedClientTypesHandle::new();
        let static_excluded = vec!["sabnzbd".to_string()];
        assert_eq!(
            effective_excluded_client_types(&static_excluded, &handle),
            vec!["sabnzbd".to_string()]
        );
        assert_eq!(
            effective_excluded_client_types(&[], &handle),
            Vec::<String>::new()
        );
    }

    #[test]
    fn bridge_coverage_is_visible_on_the_next_read() {
        // The whole point of the handle: coverage set AFTER the poller starts
        // must still take effect — the old Vec was frozen at construction.
        let handle = BridgedClientTypesHandle::new();
        assert_eq!(
            effective_excluded_client_types(&[], &handle),
            Vec::<String>::new()
        );

        handle.set(vec!["weaver".to_string()]);
        assert_eq!(
            effective_excluded_client_types(&[], &handle),
            vec!["weaver".to_string()]
        );

        handle.clear();
        assert_eq!(
            effective_excluded_client_types(&[], &handle),
            Vec::<String>::new()
        );
    }

    #[test]
    fn static_and_bridged_exclusions_merge_without_duplicates() {
        let handle = BridgedClientTypesHandle::new();
        handle.set(vec!["weaver".to_string(), "sabnzbd".to_string()]);
        let static_excluded = vec!["sabnzbd".to_string()];
        assert_eq!(
            effective_excluded_client_types(&static_excluded, &handle),
            vec!["sabnzbd".to_string(), "weaver".to_string()]
        );
    }

    #[test]
    fn clones_of_the_handle_share_one_underlying_set() {
        // The supervisor writes through its clone; the poller reads its own.
        let writer = BridgedClientTypesHandle::new();
        let reader = writer.clone();
        writer.set(vec!["weaver".to_string()]);
        assert_eq!(reader.snapshot(), vec!["weaver".to_string()]);
    }

    #[test]
    fn ended_bridge_projection_is_removed_before_fallback_poll_reconciliation() {
        let mut runtime = TrackedDownloadRuntimeState::new();
        runtime.previous_items_by_projection.insert(
            DownloadQueueProjectionSource::AuthoritativeBridge {
                client_type: "weaver".to_string(),
                client_id: Some("bridge-1".to_string()),
            },
            Default::default(),
        );
        runtime.previous_items_by_projection.insert(
            DownloadQueueProjectionSource::AuthoritativeBridge {
                client_type: "sabnzbd".to_string(),
                client_id: Some("external-1".to_string()),
            },
            Default::default(),
        );

        remove_ended_bridge_projections(&mut runtime, &[], &["sabnzbd".to_string()]);

        assert!(!runtime.previous_items_by_projection.keys().any(|source| {
            matches!(
                source,
                DownloadQueueProjectionSource::AuthoritativeBridge { client_type, .. }
                    if client_type == "weaver"
            )
        }));
        assert!(runtime.previous_items_by_projection.keys().any(|source| {
            matches!(
                source,
                DownloadQueueProjectionSource::AuthoritativeBridge { client_type, .. }
                    if client_type == "sabnzbd"
            )
        }));
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod poll_interval_tests {
    use super::parse_poll_secs;
    use std::time::Duration;

    const DEFAULT: Duration = Duration::from_secs(10);

    #[test]
    fn unset_override_falls_back_to_default() {
        assert_eq!(parse_poll_secs(None, DEFAULT), DEFAULT);
    }

    #[test]
    fn blank_override_falls_back_to_default() {
        assert_eq!(parse_poll_secs(Some(""), DEFAULT), DEFAULT);
        assert_eq!(parse_poll_secs(Some("   "), DEFAULT), DEFAULT);
    }

    #[test]
    fn unparsable_override_falls_back_to_default() {
        assert_eq!(parse_poll_secs(Some("abc"), DEFAULT), DEFAULT);
        assert_eq!(parse_poll_secs(Some("1.5"), DEFAULT), DEFAULT);
        assert_eq!(parse_poll_secs(Some("-1"), DEFAULT), DEFAULT);
    }

    #[test]
    fn zero_override_falls_back_to_default() {
        assert_eq!(parse_poll_secs(Some("0"), DEFAULT), DEFAULT);
    }

    #[test]
    fn valid_override_is_honored() {
        assert_eq!(parse_poll_secs(Some("1"), DEFAULT), Duration::from_secs(1));
        assert_eq!(parse_poll_secs(Some("5"), DEFAULT), Duration::from_secs(5));
    }

    #[test]
    fn surrounding_whitespace_is_trimmed() {
        assert_eq!(
            parse_poll_secs(Some("  3  "), DEFAULT),
            Duration::from_secs(3)
        );
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod ignored_submission_scope_release_tests {
    use super::scope_rows_released_by_ignored_submission;
    use crate::{
        AcquisitionScopeState, AcquisitionScopeStatus, DownloadSubmission, SubmissionScope,
    };

    const SPHD: &str = "Desert.Warrior.2025.1080p.BluRay.DD+5.1.x264-SPHD";
    const REMUX: &str = "Desert.Warrior.2025.1080p.BluRay.REMUX.AVC.DTS-HD.MA.5.1-GRP";

    fn ignored_submission(
        source_title: Option<&str>,
        scope: SubmissionScope,
    ) -> DownloadSubmission {
        DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title-1".to_string(),
            purpose: Default::default(),
            facet: "movie".to_string(),
            download_client_id: Some("sab".to_string()),
            download_client_type: "sabnzbd".to_string(),
            download_client_item_id: "nzo_1".to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: source_title.map(str::to_string),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    fn row(
        id: &str,
        status: AcquisitionScopeStatus,
        grabbed_release: Option<&str>,
        episode_id: Option<&str>,
    ) -> AcquisitionScopeState {
        AcquisitionScopeState {
            id: id.to_string(),
            title_id: "title-1".to_string(),
            title_name: None,
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: episode_id.map(str::to_string),
            collection_id: None,
            series_movie_link_id: None,
            season_number: None,
            episode_number: None,
            media_type: if episode_id.is_some() {
                "episode"
            } else {
                "movie"
            }
            .to_string(),
            last_search_at: None,
            status,
            grabbed_release: grabbed_release.map(str::to_string),
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: "2026-08-29T14:00:00Z".to_string(),
            updated_at: "2026-08-29T14:42:00Z".to_string(),
        }
    }

    fn grabbed(title: &str) -> String {
        format!(r#"{{"title":"{title}","score":400,"grabbed_at":"2026-08-29T14:42:00Z"}}"#)
    }

    fn released_ids(
        submission: &DownloadSubmission,
        rows: &[AcquisitionScopeState],
    ) -> Vec<String> {
        scope_rows_released_by_ignored_submission(submission, rows, &[])
            .into_iter()
            .map(|row| row.id.clone())
            .collect()
    }

    /// The scope row's claim has no clock, so an operator remove or ignore is
    /// what releases it: the row grabbed for this release goes back to wanted.
    /// Case and separator differences between the submission's release name
    /// and the row's recorded grab fold away.
    #[test]
    fn an_ignored_download_releases_the_row_grabbed_for_its_release() {
        let submission = ignored_submission(
            Some("desert warrior 2025 1080p bluray dd+5 1 x264-sphd"),
            SubmissionScope::Title,
        );
        let rows = vec![row(
            "scope-1",
            AcquisitionScopeStatus::Grabbed,
            Some(&grabbed(SPHD)),
            None,
        )];
        assert_eq!(
            released_ids(&submission, &rows),
            vec!["scope-1".to_string()]
        );
    }

    /// A row grabbed for a *different* release belongs to that other download
    /// (a replacement grabbed after this one) and must stay claimed.
    #[test]
    fn a_row_grabbed_for_another_release_stays_claimed() {
        let submission = ignored_submission(Some(SPHD), SubmissionScope::Title);
        let rows = vec![row(
            "scope-1",
            AcquisitionScopeStatus::Grabbed,
            Some(&grabbed(REMUX)),
            None,
        )];
        assert!(released_ids(&submission, &rows).is_empty());
    }

    /// Only a `grabbed` row is released: a completed scope already has its
    /// file, a wanted one has nothing to release.
    #[test]
    fn only_grabbed_rows_are_released() {
        let submission = ignored_submission(Some(SPHD), SubmissionScope::Title);
        for status in [
            AcquisitionScopeStatus::Wanted,
            AcquisitionScopeStatus::Paused,
            AcquisitionScopeStatus::Completed,
        ] {
            let rows = vec![row("scope-1", status, Some(&grabbed(SPHD)), None)];
            assert!(released_ids(&submission, &rows).is_empty(), "{status:?}");
        }
    }

    /// When the release cannot be compared (no recorded grab, or a submission
    /// with no release name) the row is released rather than held forever.
    #[test]
    fn an_unreadable_comparison_releases_rather_than_holds() {
        let rows = vec![row("scope-1", AcquisitionScopeStatus::Grabbed, None, None)];
        let submission = ignored_submission(Some(SPHD), SubmissionScope::Title);
        assert_eq!(
            released_ids(&submission, &rows),
            vec!["scope-1".to_string()]
        );

        let rows = vec![row(
            "scope-1",
            AcquisitionScopeStatus::Grabbed,
            Some(&grabbed(REMUX)),
            None,
        )];
        let submission = ignored_submission(None, SubmissionScope::Title);
        assert_eq!(
            released_ids(&submission, &rows),
            vec!["scope-1".to_string()]
        );
    }

    /// Scope membership still applies: an episode download releases its own
    /// episode's row and leaves its siblings alone.
    #[test]
    fn an_episode_download_releases_only_its_own_episode_row() {
        let submission = ignored_submission(
            Some("Show.S01E01.1080p.WEB-DL-GRP"),
            SubmissionScope::Episode {
                episode_id: "ep-1".to_string(),
            },
        );
        let rows = vec![
            row(
                "scope-ep-1",
                AcquisitionScopeStatus::Grabbed,
                Some(&grabbed("Show.S01E01.1080p.WEB-DL-GRP")),
                Some("ep-1"),
            ),
            row(
                "scope-ep-2",
                AcquisitionScopeStatus::Grabbed,
                Some(&grabbed("Show.S01E02.1080p.WEB-DL-GRP")),
                Some("ep-2"),
            ),
        ];
        assert_eq!(
            released_ids(&submission, &rows),
            vec!["scope-ep-1".to_string()]
        );
    }
}

#[cfg(all(test, unit_test_group = "8"))]
mod never_listed_submission_tests {
    use std::collections::HashSet;

    use super::{
        HANDED_OFF_SUBMISSION_GRACE_DAYS, listed_job_key, never_listed_submission_locators,
    };
    use crate::DownloadClientBindingRecord;

    fn binding(client_id: &str, client_type: &str, item_id: &str) -> DownloadClientBindingRecord {
        DownloadClientBindingRecord {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            client_config_id: Some(client_id.to_string()),
            client_type_snapshot: Some(client_type.to_string()),
            client_name_snapshot: None,
            native_item_id: Some(item_id.to_string()),
            created_at: chrono::Utc::now(),
            last_seen_at: None,
            ended_at: None,
        }
    }

    fn week_ago() -> chrono::DateTime<chrono::Utc> {
        chrono::Utc::now() - chrono::Duration::days(HANDED_OFF_SUBMISSION_GRACE_DAYS)
    }

    fn clients(ids: &[&str]) -> HashSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn a_submission_its_answering_client_never_listed_is_gone() {
        let gone = never_listed_submission_locators(
            &[binding("qbit", "qbittorrent", "ABCDEF")],
            &HashSet::new(),
            &clients(&["qbit"]),
            &[],
            week_ago(),
        );
        assert_eq!(gone.len(), 1);
        assert_eq!(gone[0].client_id.as_deref(), Some("qbit"));
        assert_eq!(gone[0].client_type, "qbittorrent");
        assert_eq!(gone[0].item_id, "ABCDEF");
    }

    #[test]
    fn silence_and_other_pollers_are_not_absence() {
        let bindings = [
            // Its client did not answer this tick: an outage ends nothing.
            binding("sab", "sabnzbd", "nzo_1"),
            // A bridged client type is not this poller's to judge.
            binding("weaver", "weaver", "job-1"),
            // The listing in hand carries it after all, in the other casing.
            binding("qbit", "qbittorrent", "ABCDEF"),
        ];
        let listed = HashSet::from([listed_job_key("qbit", "abcdef")]);
        assert!(
            never_listed_submission_locators(
                &bindings,
                &listed,
                &clients(&["qbit", "weaver"]),
                &["weaver"],
                week_ago(),
            )
            .is_empty()
        );
    }

    #[test]
    fn a_handed_off_grab_waits_for_its_download() {
        let waiting = [
            binding("nzb-hole", "usenet-blackhole", "/hole/Release.nzb"),
            binding("torrent-hole", "torrent-blackhole", "/hole/Release.torrent"),
        ];
        let answering = clients(&["nzb-hole", "torrent-hole"]);
        // Still downloading in the other program: no listing carries it yet.
        assert!(
            never_listed_submission_locators(
                &waiting,
                &HashSet::new(),
                &answering,
                &[],
                week_ago(),
            )
            .is_empty()
        );

        // A grab whose download never arrived is let go in the end.
        let mut abandoned = waiting.to_vec();
        for binding in &mut abandoned {
            binding.created_at = week_ago() - chrono::Duration::seconds(1);
        }
        let gone = never_listed_submission_locators(
            &abandoned,
            &HashSet::new(),
            &answering,
            &[],
            week_ago(),
        );
        assert_eq!(gone.len(), 2);
    }
}
