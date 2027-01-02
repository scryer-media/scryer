use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum ProviderCatalogFamily {
    Subtitle,
    Notification,
    Indexer,
    DownloadClient,
    ArchiveExtractor,
}

impl ProviderCatalogFamily {
    pub const fn all() -> [Self; 5] {
        [
            Self::Subtitle,
            Self::Notification,
            Self::Indexer,
            Self::DownloadClient,
            Self::ArchiveExtractor,
        ]
    }

    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Subtitle => "subtitle",
            Self::Notification => "notification",
            Self::Indexer => "indexer",
            Self::DownloadClient => "download_client",
            Self::ArchiveExtractor => "archive_extractor",
        }
    }
}

#[derive(Clone)]
pub struct AppRuntimeEventState {
    pub domain_event_broadcast: broadcast::Sender<i64>,
    /// Wake-only high-water hints for the notification dispatcher. Send-side filtering keeps
    /// operational bursts from waking it, while persisted filtered replay remains authoritative.
    pub notification_event_broadcast: broadcast::Sender<i64>,
    pub import_history_broadcast: broadcast::Sender<()>,
    pub indexers_changed_broadcast: broadcast::Sender<()>,
    pub provider_catalog_changed_broadcast: broadcast::Sender<Vec<ProviderCatalogFamily>>,
    pub settings_changed_broadcast: broadcast::Sender<Vec<String>>,
    /// An optical import whose state changed, with who may see it. Lossy:
    /// a receiver that lags reads the row again.
    pub optical_import_changed_broadcast: broadcast::Sender<crate::optical::OpticalImportChanged>,
}

#[derive(Clone)]
pub struct AppRuntimeCatalogState {
    /// Serializes profile validation/reference writes with catalog removal for
    /// all `AppUseCase` clones sharing this runtime. This does not coordinate
    /// separate processes or replicas; multi-process profile mutations require
    /// a shared database advisory/transaction lock before they are supported.
    pub quality_profile_reference_lock: Arc<tokio::sync::Mutex<()>>,
    /// Bumped by every catalog write that can change a name, alias, tagged
    /// alias, facet, year, external id or monitored flag.
    ///
    /// Title resolution reads the persisted projection and so needs no
    /// invalidation of its own; this counter survives for the one consumer
    /// that still asks "has the catalog changed since I last resolved this?" —
    /// the tracked-download sweep, which re-resolves an unmatched download
    /// when the answer is yes.
    pub(crate) catalog_generation: Arc<std::sync::atomic::AtomicU64>,
    /// Library affinity profiles, keyed by the datastore's affinity revision.
    pub(crate) discovery_affinity_cache: crate::discovery::DiscoveryAffinityCache,
    pub poster_wake: Arc<tokio::sync::Notify>,
    pub fanart_wake: Arc<tokio::sync::Notify>,
    pub(crate) title_hydration_wake: Arc<tokio::sync::Notify>,
    /// Per-title exclusion between concurrent hydrations of the same title,
    /// and between a hydration and an artwork pick, reset or gone mark of it.
    /// See [`TitleHydrationLocks`].
    pub(crate) title_hydration_locks: TitleHydrationLocks,
    pub(crate) title_artwork_gone_reports: crate::catalog::title_artwork::TitleArtworkGoneReports,
    pub(crate) title_recommendation_refresh_queue:
        Arc<tokio::sync::Mutex<crate::catalog_workflow::TitleRecommendationRefreshQueue>>,
    pub(crate) title_recommendation_refresh_wake: Arc<tokio::sync::Notify>,
    pub(crate) artwork_job_start_lock: Arc<tokio::sync::Mutex<()>>,
    pub(crate) artwork_shutdown: tokio_util::sync::CancellationToken,
    pub(crate) artwork_job_state:
        Arc<tokio::sync::RwLock<crate::catalog::title_images::ArtworkJobState>>,
    pub title_image_maintenance_lock: Arc<tokio::sync::RwLock<()>>,
    pub title_image_cache_clear_scheduled: Arc<std::sync::atomic::AtomicBool>,
    /// Test seam: times the hydration worker yielded to a scan-owned facet,
    /// mirroring `scryer_title_metadata_hydration_scan_owned_yields_total`.
    #[cfg(test)]
    pub(crate) title_hydration_scan_yields: Arc<std::sync::atomic::AtomicUsize>,
}

pub const DOWNLOAD_QUEUE_SNAPSHOT_STALE_AFTER: chrono::Duration = chrono::Duration::seconds(30);
pub const DOWNLOAD_QUEUE_SNAPSHOT_COALESCE_WINDOW: std::time::Duration =
    std::time::Duration::from_millis(300);

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DownloadQueueSync {
    pub revision: u64,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct DownloadQueueSnapshot {
    pub items: Arc<[DownloadQueueItem]>,
    pub revision: u64,
    pub updated_at: Option<DateTime<Utc>>,
    pub ready: bool,
    pub refresh_error: Option<Arc<str>>,
}

impl DownloadQueueSnapshot {
    pub fn stale_at(&self, now: DateTime<Utc>) -> bool {
        !self.ready
            || self.refresh_error.is_some()
            || self.updated_at.is_none_or(|updated_at| {
                now.signed_duration_since(updated_at) > DOWNLOAD_QUEUE_SNAPSHOT_STALE_AFTER
            })
    }
}

#[derive(Debug)]
pub(crate) struct DownloadQueueReadModel {
    pub(crate) revision: u64,
    pub(crate) items: Arc<[DownloadQueueItem]>,
    pub(crate) title_library_ids: Arc<HashMap<String, String>>,
    pub(crate) orderings:
        tokio::sync::RwLock<HashMap<crate::types::DownloadHistorySort, Arc<[usize]>>>,
    pub(crate) legacy_ordering: tokio::sync::OnceCell<Arc<[usize]>>,
}

impl DownloadQueueReadModel {
    pub(crate) fn new(
        revision: u64,
        items: Arc<[DownloadQueueItem]>,
        title_library_ids: HashMap<String, String>,
    ) -> Self {
        Self {
            revision,
            items,
            title_library_ids: Arc::new(title_library_ids),
            orderings: tokio::sync::RwLock::new(HashMap::new()),
            legacy_ordering: tokio::sync::OnceCell::new(),
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct DownloadQueueReadModelCache {
    pub(crate) current: Arc<tokio::sync::RwLock<Option<Arc<DownloadQueueReadModel>>>>,
    pub(crate) build_lock: Arc<tokio::sync::Mutex<()>>,
    /// Set when the last build found no durable password-retry recovery rows.
    /// A new fence is only written by a retry claim, which invalidates this
    /// cache, so native-revision-only rebuilds skip the submission query until
    /// then. A non-empty result is never reused: the poller can retire those
    /// rows (terminal download, ended binding) without invalidating.
    pub(crate) password_retry_recovery_known_empty: Arc<std::sync::atomic::AtomicBool>,
}

struct PendingDownloadQueueSnapshot {
    items: Vec<DownloadQueueItem>,
    positions: HashMap<(String, String), usize>,
    updated_at: DateTime<Utc>,
    clear_refresh_error: bool,
}

pub(crate) const DOWNLOAD_QUEUE_ITEMS: &str = "scryer_download_queue_items";
pub(crate) const DOWNLOAD_QUEUE_SNAPSHOT_ITEMS: &str = "scryer_download_queue_snapshot_items";
pub(crate) const DOWNLOAD_QUEUE_READ_MODEL_TOTAL: &str = "scryer_download_queue_read_model_total";
pub(crate) const DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL: &str =
    "scryer_download_queue_snapshot_refresh_total";
pub(crate) const DOWNLOAD_QUEUE_SNAPSHOT_UPDATED_TIMESTAMP_SECONDS: &str =
    "scryer_download_queue_snapshot_updated_timestamp_seconds";
pub(crate) const DOWNLOAD_QUEUE_SNAPSHOT_AGE_SECONDS: &str =
    "scryer_download_queue_snapshot_age_seconds";
pub(crate) const DOWNLOAD_QUEUE_REVISION_NOTIFICATIONS_TOTAL: &str =
    "scryer_download_queue_revision_notifications_total";
pub(crate) const DOWNLOAD_QUEUE_SNAPSHOT_READY_TOTAL: &str =
    "scryer_download_queue_snapshot_ready_total";
pub(crate) const DOWNLOAD_QUEUE_PAGE_DURATION_SECONDS: &str =
    "scryer_download_queue_page_duration_seconds";
pub(crate) const DOWNLOAD_QUEUE_REFRESH_DURATION_SECONDS: &str =
    "scryer_download_queue_refresh_duration_seconds";
pub(crate) const DOWNLOAD_QUEUE_POLL_CYCLE_DURATION_SECONDS: &str =
    "scryer_download_queue_poll_cycle_duration_seconds";
pub(crate) const DOWNLOAD_QUEUE_LEGACY_SUBSCRIPTIONS: &str =
    "scryer_download_queue_legacy_subscriptions";

/// Registers HELP/UNIT metadata for the download-queue read-model families.
///
/// Public because the binary's metrics setup calls it once at startup, so the
/// scrape surface is self-describing even before the first poll has run. The
/// per-download-client families live in the router crate and are described by
/// `scryer_infrastructure_acquisition::describe_download_client_router_metrics`.
pub fn describe_download_queue_metrics() {
    metrics::describe_counter!(
        "scryer_download_enrichment_cache_total",
        "Stable enrichment cache lookups and evictions, by result."
    );
    metrics::describe_counter!(
        "scryer_download_enrichment_batch_total",
        "Enrichment repository batch operations, by lookup family."
    );
    metrics::describe_gauge!(
        "scryer_download_enrichment_cache_entries",
        "Retained stable enrichment cache entries."
    );
    metrics::describe_gauge!(
        "scryer_download_enrichment_cache_bytes",
        metrics::Unit::Bytes,
        "Accounted retained enrichment keys, values and entry overhead."
    );
    metrics::describe_gauge!(
        DOWNLOAD_QUEUE_ITEMS,
        "Download-queue items currently projected, by queue state."
    );
    metrics::describe_counter!(
        DOWNLOAD_QUEUE_READ_MODEL_TOTAL,
        "Download-queue read-model lookups, by whether the cached projection was reused (`hit`) \
         or rebuilt (`miss`)."
    );
    metrics::describe_gauge!(
        DOWNLOAD_QUEUE_SNAPSHOT_ITEMS,
        "Download-queue items in the most recently staged snapshot."
    );
    metrics::describe_counter!(
        DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
        "Download-queue snapshot refreshes, by result: `success` (every polled client answered), \
         `partial` (the snapshot was staged while at least one client read had failed) or \
         `error` (no client read succeeded)."
    );
    metrics::describe_gauge!(
        DOWNLOAD_QUEUE_SNAPSHOT_UPDATED_TIMESTAMP_SECONDS,
        metrics::Unit::Seconds,
        "Unix timestamp of the download-queue snapshot currently served, set on every commit."
    );
    metrics::describe_gauge!(
        DOWNLOAD_QUEUE_SNAPSHOT_AGE_SECONDS,
        metrics::Unit::Seconds,
        "Age of the download-queue snapshot currently served, refreshed once per poller tick \
         (it moves whether or not anyone is looking at the queue page)."
    );
    metrics::describe_counter!(
        DOWNLOAD_QUEUE_REVISION_NOTIFICATIONS_TOTAL,
        "Download-queue revision notifications broadcast to subscribers."
    );
    metrics::describe_counter!(
        DOWNLOAD_QUEUE_SNAPSHOT_READY_TOTAL,
        "Download-queue page queries served, by whether the snapshot had ever been committed \
         (`ready`)."
    );
    metrics::describe_histogram!(
        DOWNLOAD_QUEUE_PAGE_DURATION_SECONDS,
        metrics::Unit::Seconds,
        "Time to render one download-queue page from the in-memory read model."
    );
    metrics::describe_histogram!(
        DOWNLOAD_QUEUE_REFRESH_DURATION_SECONDS,
        metrics::Unit::Seconds,
        "Time spent processing a collected download-client snapshot, excluding the client reads."
    );
    metrics::describe_histogram!(
        DOWNLOAD_QUEUE_POLL_CYCLE_DURATION_SECONDS,
        metrics::Unit::Seconds,
        "Wall time of one download-queue poller tick: every client read plus the processing that \
         follows it."
    );
    metrics::describe_gauge!(
        DOWNLOAD_QUEUE_LEGACY_SUBSCRIPTIONS,
        "Open legacy download-queue broadcast subscriptions."
    );
}

#[derive(Clone)]
pub struct DownloadQueueSnapshotCache {
    state: Arc<tokio::sync::RwLock<DownloadQueueSnapshot>>,
    pending: Arc<tokio::sync::Mutex<Option<PendingDownloadQueueSnapshot>>>,
    commit_scheduled: Arc<std::sync::atomic::AtomicBool>,
    sync_tx: tokio::sync::watch::Sender<DownloadQueueSync>,
}

impl Default for DownloadQueueSnapshotCache {
    fn default() -> Self {
        let sync = DownloadQueueSync {
            revision: 0,
            updated_at: None,
        };
        let (sync_tx, _) = tokio::sync::watch::channel(sync);
        Self {
            state: Arc::new(tokio::sync::RwLock::new(DownloadQueueSnapshot {
                items: Arc::from(Vec::<DownloadQueueItem>::new()),
                revision: 0,
                updated_at: None,
                ready: false,
                refresh_error: None,
            })),
            pending: Arc::new(tokio::sync::Mutex::new(None)),
            commit_scheduled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            sync_tx,
        }
    }
}

impl DownloadQueueSnapshotCache {
    pub async fn snapshot(&self) -> DownloadQueueSnapshot {
        self.state.read().await.clone()
    }

    pub fn subscribe(&self) -> tokio::sync::watch::Receiver<DownloadQueueSync> {
        self.sync_tx.subscribe()
    }

    pub async fn stage_success(&self, items: Vec<DownloadQueueItem>) {
        self.stage_snapshot(items, true).await;
    }

    pub async fn stage_partial_success(&self, items: Vec<DownloadQueueItem>) {
        self.stage_snapshot(items, false).await;
    }

    async fn stage_snapshot(&self, items: Vec<DownloadQueueItem>, clear_refresh_error: bool) {
        let (items, positions) = index_download_queue_items(items);
        let item_count = items.len();
        *self.pending.lock().await = Some(PendingDownloadQueueSnapshot {
            items,
            positions,
            updated_at: Utc::now(),
            clear_refresh_error,
        });
        metrics::gauge!(DOWNLOAD_QUEUE_SNAPSHOT_ITEMS).set(item_count as f64);
        // A partial stage keeps the previous refresh error standing: the poller
        // saw *some* clients, not all of them. Reporting that as `success`
        // made a degraded fleet look healthy on the dashboard.
        metrics::counter!(
            DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
            "result" => if clear_refresh_error { "success" } else { "partial" }
        )
        .increment(1);
        self.schedule_commit();
    }

    pub async fn stage_upserts(&self, items: Vec<DownloadQueueItem>) {
        if items.is_empty() {
            return;
        }
        let mut pending = self.pending.lock().await;
        if pending.is_none() {
            let (items, positions) =
                index_download_queue_items(self.state.read().await.items.to_vec());
            *pending = Some(PendingDownloadQueueSnapshot {
                items,
                positions,
                updated_at: Utc::now(),
                clear_refresh_error: false,
            });
        }
        let snapshot = pending.as_mut().expect("pending snapshot initialized");
        for item in items {
            let key = download_queue_cache_identity(&item);
            if let Some(index) = snapshot.positions.get(&key).copied() {
                snapshot.items[index] = item;
            } else {
                snapshot.positions.insert(key, snapshot.items.len());
                snapshot.items.push(item);
            }
        }
        snapshot.updated_at = Utc::now();
        drop(pending);
        self.schedule_commit();
    }

    pub async fn stage_remove(
        &self,
        client_id: Option<&str>,
        client_type: &str,
        download_client_item_id: &str,
    ) {
        let client = client_id
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .unwrap_or_else(|| client_type.trim())
            .to_ascii_lowercase();
        let key = (client, download_client_item_id.to_string());
        let mut pending = self.pending.lock().await;
        let initialized = pending.is_none();
        if initialized {
            let (items, positions) =
                index_download_queue_items(self.state.read().await.items.to_vec());
            *pending = Some(PendingDownloadQueueSnapshot {
                items,
                positions,
                updated_at: Utc::now(),
                clear_refresh_error: false,
            });
        }
        let snapshot = pending.as_mut().expect("pending snapshot initialized");
        let previous_len = snapshot.items.len();
        snapshot
            .items
            .retain(|item| download_queue_cache_identity(item) != key);
        if snapshot.items.len() == previous_len {
            if initialized {
                *pending = None;
            }
            return;
        }
        snapshot.positions = snapshot
            .items
            .iter()
            .enumerate()
            .map(|(index, item)| (download_queue_cache_identity(item), index))
            .collect();
        snapshot.updated_at = Utc::now();
        drop(pending);
        self.schedule_commit();
    }

    /// Stage `item` in place of the row it names, after `merge` has read
    /// that row as it is staged now (`None` when there is none) into it.
    pub async fn stage_upsert_over(
        &self,
        mut item: DownloadQueueItem,
        merge: impl FnOnce(Option<&DownloadQueueItem>, &mut DownloadQueueItem),
    ) {
        let mut pending = self.pending.lock().await;
        if pending.is_none() {
            let (items, positions) =
                index_download_queue_items(self.state.read().await.items.to_vec());
            *pending = Some(PendingDownloadQueueSnapshot {
                items,
                positions,
                updated_at: Utc::now(),
                clear_refresh_error: false,
            });
        }
        let snapshot = pending.as_mut().expect("pending snapshot initialized");
        let key = download_queue_cache_identity(&item);
        let index = snapshot.positions.get(&key).copied();
        merge(index.map(|index| &snapshot.items[index]), &mut item);
        if let Some(index) = index {
            snapshot.items[index] = item;
        } else {
            snapshot.positions.insert(key, snapshot.items.len());
            snapshot.items.push(item);
        }
        snapshot.updated_at = Utc::now();
        drop(pending);
        self.schedule_commit();
    }

    pub async fn stage_import_record(
        &self,
        record: &scryer_domain::ImportRecord,
        overlay: crate::integration::workflow::ImportRecordResultOverlay,
    ) {
        // An already-imported skip is a finished import: its note is not an
        // import problem, so the row carries no error for it.
        let error_message = overlay.queue_error_message();
        let error_code = error_message.as_ref().and(overlay.error_code);
        let crate::integration::workflow::ImportRecordResultOverlay {
            reason_code,
            declared_extent,
            source_fault,
            skip_reason,
            ..
        } = overlay;
        let mut pending = self.pending.lock().await;
        if pending.is_none() {
            let (items, positions) =
                index_download_queue_items(self.state.read().await.items.to_vec());
            *pending = Some(PendingDownloadQueueSnapshot {
                items,
                positions,
                updated_at: Utc::now(),
                clear_refresh_error: false,
            });
        }
        let snapshot = pending.as_mut().expect("pending snapshot initialized");
        let Some(item) = snapshot.items.iter_mut().find(|item| {
            item.download_client_item_id == record.source_ref
                && record.source_client_id.as_deref().map_or_else(
                    || item.client_type.eq_ignore_ascii_case(&record.source_system),
                    |client_id| item.client_id.eq_ignore_ascii_case(client_id),
                )
        }) else {
            return;
        };

        if item.attention_reason_code.as_deref().is_some_and(|code| {
            crate::import::attention_code::is_import_attention_code(code)
                || crate::MediaReason::parse(code)
                    == Some(crate::MediaReason::ProbeContainerTruncated)
        }) {
            item.attention_reason = None;
            item.attention_reason_code = None;
            item.attention_declared_extent = None;
        }
        // Any earlier fault was this record's own, or the tracker's before the
        // import ran; the record now says whether one is left.
        item.attention_source_fault = None;
        item.import_status = Some(record.status);
        item.import_type = Some(record.import_type);
        item.import_error_code = error_code;
        item.import_error_message = error_message.clone();
        if error_message.is_some() {
            item.attention_reason = error_message;
            item.attention_reason_code = Some(reason_code.unwrap_or_else(|| {
                use crate::import::attention_code::{
                    ImportResultAttentionCode, import_result_attention_code,
                };
                import_result_attention_code(error_code, skip_reason.as_ref())
                    .unwrap_or(ImportResultAttentionCode::Failed)
                    .as_str()
                    .to_string()
            }));
            item.attention_declared_extent = declared_extent;
            item.attention_source_fault = source_fault;
        }
        item.import_transfer_phase = record.import_transfer_phase;
        item.import_transfer_bytes = record.import_transfer_bytes;
        item.import_transfer_total_bytes = record.import_transfer_total_bytes;
        item.import_transfer_started_at = record.import_transfer_started_at.clone();
        item.import_transfer_updated_at = record.import_transfer_updated_at.clone();
        item.imported_at = record
            .finished_at
            .clone()
            .or_else(|| Some(record.updated_at.clone()));
        // The row now shows the import's result: whether it asks for the
        // operator follows from that, not from the row it was before.
        crate::integration::workflow::refresh_download_queue_item_attention(item);
        snapshot.updated_at = Utc::now();
        drop(pending);
        self.schedule_commit();
    }

    pub async fn mark_refresh_failed(&self, error: impl Into<String>) {
        let error = error.into();
        let mut state = self.state.write().await;
        let changed = state.refresh_error.as_deref() != Some(error.as_str());
        if !changed {
            drop(state);
            metrics::counter!(DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL, "result" => "error")
                .increment(1);
            return;
        }
        state.revision = state.revision.saturating_add(1);
        state.refresh_error = Some(Arc::from(error));
        let sync = DownloadQueueSync {
            revision: state.revision,
            updated_at: state.updated_at,
        };
        drop(state);
        self.sync_tx.send_replace(sync);
        metrics::counter!("scryer_download_queue_snapshot_refresh_total", "result" => "error")
            .increment(1);
    }

    fn schedule_commit(&self) {
        use std::sync::atomic::Ordering;

        if self
            .commit_scheduled
            .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
            .is_err()
        {
            return;
        }
        let cache = self.clone();
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(DOWNLOAD_QUEUE_SNAPSHOT_COALESCE_WINDOW).await;
                cache.commit_pending().await;
                cache.commit_scheduled.store(false, Ordering::Release);

                if cache.pending.lock().await.is_none()
                    || cache
                        .commit_scheduled
                        .compare_exchange(false, true, Ordering::AcqRel, Ordering::Acquire)
                        .is_err()
                {
                    break;
                }
            }
        });
    }

    /// Test seam: commits whatever is staged right now instead of waiting out
    /// the coalesce window, so a test can read its own staged snapshot without
    /// racing the spawned commit timer.
    #[cfg(test)]
    pub(crate) async fn commit_pending_for_test(&self) {
        self.commit_pending().await;
    }

    async fn commit_pending(&self) {
        let Some(pending) = self.pending.lock().await.take() else {
            return;
        };
        let mut state = self.state.write().await;
        let items_changed = state.items.as_ref() != pending.items.as_slice();
        let readiness_changed = !state.ready;
        let error_changed = pending.clear_refresh_error && state.refresh_error.is_some();
        let changed = items_changed || readiness_changed || error_changed;
        if items_changed {
            state.items = Arc::from(pending.items);
        }
        state.updated_at = Some(pending.updated_at);
        // Freshness is published from the commit, not from a page query: a
        // gauge only a viewer moves freezes exactly when a stale snapshot most
        // needs to be visible. Scrapers derive age as `time() - this`.
        metrics::gauge!(DOWNLOAD_QUEUE_SNAPSHOT_UPDATED_TIMESTAMP_SECONDS)
            .set(pending.updated_at.timestamp_millis() as f64 / 1_000.0);
        state.ready = true;
        if pending.clear_refresh_error {
            state.refresh_error = None;
        }
        if !changed {
            return;
        }
        state.revision = state.revision.saturating_add(1);
        let sync = DownloadQueueSync {
            revision: state.revision,
            updated_at: state.updated_at,
        };
        drop(state);
        self.sync_tx.send_replace(sync);
        metrics::counter!(DOWNLOAD_QUEUE_REVISION_NOTIFICATIONS_TOTAL).increment(1);
    }
}

fn download_queue_cache_identity(item: &DownloadQueueItem) -> (String, String) {
    let client = if item.client_id.trim().is_empty() {
        item.client_type.trim()
    } else {
        item.client_id.trim()
    };
    (
        client.to_ascii_lowercase(),
        item.download_client_item_id.clone(),
    )
}

fn index_download_queue_items(
    items: Vec<DownloadQueueItem>,
) -> (Vec<DownloadQueueItem>, HashMap<(String, String), usize>) {
    let mut deduped = Vec::with_capacity(items.len());
    let mut positions = HashMap::with_capacity(items.len());
    for item in items {
        let key = download_queue_cache_identity(&item);
        if let Some(index) = positions.get(&key).copied() {
            deduped[index] = item;
        } else {
            positions.insert(key, deduped.len());
            deduped.push(item);
        }
    }
    (deduped, positions)
}

#[cfg(all(test, unit_test_group = "5"))]
mod download_queue_snapshot_cache_tests {
    use super::*;
    use metrics::with_local_recorder;
    use metrics_util::debugging::{DebugValue, DebuggingRecorder, Snapshotter};
    use std::collections::BTreeMap;

    /// Runs `body` on a private current-thread runtime with a thread-local
    /// recorder installed, so the emitted series are observable without ever
    /// installing a global recorder (which would make tests order-dependent).
    fn with_recorded_metrics<T>(
        body: impl FnOnce(&tokio::runtime::Runtime) -> T,
    ) -> (T, Snapshotter) {
        let recorder = DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_time()
            .build()
            .expect("current-thread runtime");
        let value = with_local_recorder(&recorder, || body(&runtime));
        (value, snapshotter)
    }

    fn labels_of(key: &metrics::Key) -> BTreeMap<String, String> {
        key.labels()
            .map(|label| (label.key().to_string(), label.value().to_string()))
            .collect()
    }

    /// One snapshot per test: `Snapshotter::snapshot` drains counter deltas, so
    /// calling it once per assertion would report every series after the first
    /// as zero.
    type RecordedSeries = Vec<(String, BTreeMap<String, String>, DebugValue)>;

    fn recorded(snapshotter: &Snapshotter) -> RecordedSeries {
        snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .map(|(key, _unit, _description, value)| {
                (key.key().name().to_string(), labels_of(key.key()), value)
            })
            .collect()
    }

    fn counter_value(
        recorded: &RecordedSeries,
        name: &str,
        labels: &[(&str, &str)],
    ) -> Option<u64> {
        let expected = labels
            .iter()
            .map(|(key, value)| ((*key).to_string(), (*value).to_string()))
            .collect::<BTreeMap<_, _>>();
        recorded
            .iter()
            .find_map(|(series_name, series_labels, value)| match value {
                DebugValue::Counter(count) if series_name == name && *series_labels == expected => {
                    Some(*count)
                }
                _ => None,
            })
    }

    fn gauge_value(recorded: &RecordedSeries, name: &str) -> Option<f64> {
        recorded
            .iter()
            .find_map(|(series_name, _labels, value)| match value {
                DebugValue::Gauge(inner) if series_name == name => Some(**inner),
                _ => None,
            })
    }

    fn item(index: usize) -> DownloadQueueItem {
        let id = format!("item-{index}");
        DownloadQueueItem {
            post_processing_stage: None,
            supports_pause: true,
            supports_resume: true,
            client_job_protocol: None,
            id: id.clone(),
            title_id: None,
            episode_id: None,
            title_name: format!("Episode {index}"),
            facet: None,
            category: None,
            client_id: "client-1".to_string(),
            client_name: "qBittorrent".to_string(),
            client_type: "qbittorrent".to_string(),
            state: DownloadQueueState::Downloading,
            progress_percent: (index % 100) as u8,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            size_bytes: Some(index as i64),
            downloaded_bytes: None,
            remaining_seconds: None,
            queued_at: None,
            last_updated_at: None,
            attention_required: false,
            attention_reason_code: None,
            attention_reason: None,
            download_client_item_id: id,
            download_id: None,
            import_status: None,
            import_type: None,
            import_error_code: None,
            import_error_message: None,
            imported_at: None,
            delete_status: None,
            delete_error_message: None,
            is_scryer_origin: true,
            source_provider: None,
            tracked_state: None,
            tracked_status: None,
            tracked_status_messages: Vec::new(),
            tracked_match_type: None,
            tracked_import_retry_at: None,
            seeding: None,
            attention_declared_extent: None,
            attention_source_fault: None,
        }
    }

    #[tokio::test]
    async fn cold_cache_is_not_ready_and_is_stale() {
        let snapshot = DownloadQueueSnapshotCache::default().snapshot().await;
        assert!(!snapshot.ready);
        assert!(snapshot.stale_at(Utc::now()));
        assert_eq!(snapshot.revision, 0);
        assert!(snapshot.items.is_empty());
    }

    #[tokio::test]
    async fn cache_handles_zero_to_three_thousand_items() {
        for count in [0, 100, 1_000, 3_000] {
            let cache = DownloadQueueSnapshotCache::default();
            cache.stage_success(Vec::from_fn(count, item)).await;
            cache.commit_pending().await;
            let snapshot = cache.snapshot().await;
            assert_eq!(snapshot.items.len(), count);
            assert_eq!(snapshot.revision, 1);
            assert!(snapshot.ready);
            assert!(!snapshot.stale_at(Utc::now()));
        }
    }

    // Paused clock: the burst is staged without the runtime ever idling, so
    // virtual time cannot reach the coalesce window until the burst is done.
    #[tokio::test(start_paused = true)]
    async fn one_thousand_item_burst_commits_one_revision_and_deduplicates() {
        let cache = DownloadQueueSnapshotCache::default();
        for index in 0..1_000 {
            cache.stage_upserts(vec![item(index)]).await;
        }
        cache.stage_upserts(vec![item(999)]).await;
        tokio::time::sleep(
            DOWNLOAD_QUEUE_SNAPSHOT_COALESCE_WINDOW + std::time::Duration::from_millis(50),
        )
        .await;

        let snapshot = cache.snapshot().await;
        assert_eq!(snapshot.revision, 1);
        assert_eq!(snapshot.items.len(), 1_000);
    }

    #[tokio::test]
    async fn import_record_updates_a_cached_completed_item_without_a_client_refresh() {
        let cache = DownloadQueueSnapshotCache::default();
        let mut blocked = item(1);
        blocked.state = DownloadQueueState::Completed;
        blocked.tracked_state = Some(scryer_domain::TrackedDownloadState::ImportBlocked);
        blocked.tracked_status_messages = vec!["needs manual import".to_string()];
        cache.stage_success(vec![blocked]).await;
        cache.commit_pending().await;

        let record = scryer_domain::ImportRecord {
            id: "import-1".to_string(),
            source_client_id: Some("client-1".to_string()),
            source_system: "qbittorrent".to_string(),
            source_ref: "item-1".to_string(),
            import_type: scryer_domain::ImportType::ManualImport,
            status: scryer_domain::ImportStatus::Pending,
            payload_json: "{}".to_string(),
            result_json: None,
            download_id: None,
            import_transfer_phase: None,
            import_transfer_bytes: None,
            import_transfer_total_bytes: None,
            import_transfer_started_at: None,
            import_transfer_updated_at: None,
            started_at: None,
            finished_at: None,
            created_at: "2026-08-27T01:48:38Z".to_string(),
            updated_at: "2026-08-27T01:48:38Z".to_string(),
        };

        cache.stage_import_record(&record, Default::default()).await;
        cache.commit_pending().await;

        let snapshot = cache.snapshot().await;
        assert_eq!(snapshot.revision, 2);
        assert_eq!(
            snapshot.items[0].import_status,
            Some(scryer_domain::ImportStatus::Pending)
        );
        assert_eq!(
            snapshot.items[0].tracked_state,
            Some(scryer_domain::TrackedDownloadState::ImportBlocked)
        );
    }

    #[tokio::test]
    async fn failed_refresh_retains_last_successful_snapshot_and_marks_it_stale() {
        let cache = DownloadQueueSnapshotCache::default();
        cache.stage_success(Vec::from_fn(100, item)).await;
        cache.commit_pending().await;
        cache.mark_refresh_failed("client unavailable").await;
        cache.stage_partial_success(Vec::from_fn(50, item)).await;
        cache.commit_pending().await;

        let snapshot = cache.snapshot().await;
        assert_eq!(snapshot.items.len(), 50);
        assert_eq!(snapshot.revision, 3);
        assert!(snapshot.ready);
        assert!(snapshot.stale_at(Utc::now()));
        assert_eq!(
            snapshot.refresh_error.as_deref(),
            Some("client unavailable")
        );
    }

    #[tokio::test]
    async fn identical_polls_and_failures_do_not_advance_revision_but_recovery_does() {
        let cache = DownloadQueueSnapshotCache::default();
        let items = Vec::from_fn(100, item);
        cache.stage_success(items.clone()).await;
        cache.commit_pending().await;
        assert_eq!(cache.snapshot().await.revision, 1);

        cache.stage_success(items.clone()).await;
        cache.commit_pending().await;
        assert_eq!(cache.snapshot().await.revision, 1);

        cache.mark_refresh_failed("client unavailable").await;
        assert_eq!(cache.snapshot().await.revision, 2);
        cache.mark_refresh_failed("client unavailable").await;
        assert_eq!(cache.snapshot().await.revision, 2);

        cache.stage_success(items).await;
        cache.commit_pending().await;
        let recovered = cache.snapshot().await;
        assert_eq!(recovered.revision, 3);
        assert!(recovered.refresh_error.is_none());
        assert!(!recovered.stale_at(Utc::now()));
    }

    #[test]
    fn partial_staging_is_reported_as_partial_not_success() {
        let ((), snapshotter) = with_recorded_metrics(|runtime| {
            runtime.block_on(async {
                let cache = DownloadQueueSnapshotCache::default();
                cache.stage_success(vec![item(1)]).await;
                cache.stage_partial_success(vec![item(2)]).await;
                cache.mark_refresh_failed("client unavailable").await;
            });
        });

        let recorded = recorded(&snapshotter);
        assert_eq!(
            counter_value(
                &recorded,
                DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
                &[("result", "success")]
            ),
            Some(1),
            "a full refresh is the only thing that may count as success"
        );
        assert_eq!(
            counter_value(
                &recorded,
                DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
                &[("result", "partial")]
            ),
            Some(1)
        );
        assert_eq!(
            counter_value(
                &recorded,
                DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
                &[("result", "error")]
            ),
            Some(1)
        );
    }

    #[test]
    fn commit_publishes_the_snapshot_updated_timestamp() {
        let (expected, snapshotter) = with_recorded_metrics(|runtime| {
            runtime.block_on(async {
                let cache = DownloadQueueSnapshotCache::default();
                cache.stage_success(vec![item(1)]).await;
                let staged_at = cache
                    .pending
                    .lock()
                    .await
                    .as_ref()
                    .map(|pending| pending.updated_at)
                    .expect("a staged snapshot is pending");
                cache.commit_pending().await;
                assert_eq!(cache.snapshot().await.updated_at, Some(staged_at));
                staged_at
            })
        });

        assert_eq!(
            gauge_value(
                &recorded(&snapshotter),
                DOWNLOAD_QUEUE_SNAPSHOT_UPDATED_TIMESTAMP_SECONDS
            ),
            Some(expected.timestamp_millis() as f64 / 1_000.0),
            "freshness must be published by the commit, not by a page query"
        );
    }

    #[test]
    fn describe_download_queue_metrics_registers_every_family() {
        let recorder = DebuggingRecorder::new();
        let snapshotter = recorder.snapshotter();
        with_local_recorder(&recorder, || {
            describe_download_queue_metrics();
            // Descriptions alone are not "seen" metrics, so touch each family.
            for family in [
                DOWNLOAD_QUEUE_ITEMS,
                DOWNLOAD_QUEUE_SNAPSHOT_ITEMS,
                DOWNLOAD_QUEUE_SNAPSHOT_UPDATED_TIMESTAMP_SECONDS,
                DOWNLOAD_QUEUE_SNAPSHOT_AGE_SECONDS,
                DOWNLOAD_QUEUE_LEGACY_SUBSCRIPTIONS,
            ] {
                metrics::gauge!(family).set(0.0);
            }
            for family in [
                DOWNLOAD_QUEUE_READ_MODEL_TOTAL,
                DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
                DOWNLOAD_QUEUE_REVISION_NOTIFICATIONS_TOTAL,
                DOWNLOAD_QUEUE_SNAPSHOT_READY_TOTAL,
            ] {
                metrics::counter!(family).increment(0);
            }
            for family in [
                DOWNLOAD_QUEUE_PAGE_DURATION_SECONDS,
                DOWNLOAD_QUEUE_REFRESH_DURATION_SECONDS,
                DOWNLOAD_QUEUE_POLL_CYCLE_DURATION_SECONDS,
            ] {
                metrics::histogram!(family).record(0.0);
            }
        });

        let described = snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .filter_map(|(key, _unit, description, _value)| {
                description.map(|description| (key.key().name().to_string(), description))
            })
            .map(|(name, _)| name)
            .collect::<std::collections::BTreeSet<_>>();

        for family in [
            DOWNLOAD_QUEUE_ITEMS,
            DOWNLOAD_QUEUE_READ_MODEL_TOTAL,
            DOWNLOAD_QUEUE_SNAPSHOT_ITEMS,
            DOWNLOAD_QUEUE_SNAPSHOT_REFRESH_TOTAL,
            DOWNLOAD_QUEUE_SNAPSHOT_UPDATED_TIMESTAMP_SECONDS,
            DOWNLOAD_QUEUE_SNAPSHOT_AGE_SECONDS,
            DOWNLOAD_QUEUE_REVISION_NOTIFICATIONS_TOTAL,
            DOWNLOAD_QUEUE_SNAPSHOT_READY_TOTAL,
            DOWNLOAD_QUEUE_PAGE_DURATION_SECONDS,
            DOWNLOAD_QUEUE_REFRESH_DURATION_SECONDS,
            DOWNLOAD_QUEUE_POLL_CYCLE_DURATION_SECONDS,
            DOWNLOAD_QUEUE_LEGACY_SUBSCRIPTIONS,
        ] {
            assert!(described.contains(family), "missing HELP for {family}");
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct CachedWantedProjection {
    pub generation: u64,
    pub time_bucket: Option<i64>,
    pub rows: Arc<[crate::acquisition::wanted_views::WantedScopeView]>,
}

/// Every cutoff-unmet item of the instance, unfiltered, as of one projection
/// generation. The Upgrades page and the Wanted badge filter and slice this
/// instead of recomputing it per request.
#[derive(Clone, Debug)]
pub(crate) struct CachedCutoffUnmetItems {
    pub generation: u64,
    pub items: Arc<[crate::types::CutoffUnmetItem]>,
}

#[derive(Clone)]
pub struct AppRuntimeAcquisitionState {
    pub(crate) titles_in_deletion: Arc<std::sync::RwLock<HashSet<String>>>,
    pub acquisition_wake: Arc<tokio::sync::Notify>,
    /// Signalled when an external announcement may have been parked, and when
    /// a pass over the parked ones ends, so the scheduler works out when the
    /// next one comes due instead of polling for it.
    pub(crate) parked_announcement_wake: Arc<tokio::sync::Notify>,
    /// Signalled when a queue delete is queued, so the delete poller runs it
    /// without polling the command table while nothing is queued.
    pub(crate) download_delete_wake: Arc<tokio::sync::Notify>,
    /// Set when failure handling re-opens a scope; the next background pass
    /// walks even if its own walk is not due, so the scope's saved results are
    /// tried on the next poll tick, as they were before the walk had a cadence
    /// of its own. Cleared when a walk starts.
    pub(crate) scope_reopened_since_walk: Arc<std::sync::atomic::AtomicBool>,
    /// When this process built its runtime. A grab intent submitted before it
    /// was recorded by a process that no longer exists, so no submit is still
    /// in flight for it: the unconfirmed-grab release does not wait out its
    /// grace period for such an intent.
    pub(crate) process_started_at: chrono::DateTime<chrono::Utc>,
    pub download_submission_guards: DownloadSubmissionGuardTable,
    pub download_failure_guards: DownloadFailureGuardTable,
    /// Per-title exclusion between the background convergence walk and an
    /// operator's title-scoped acquisition-search walk. See
    /// [`AcquisitionTitleWalkLocks`] for why the two callers take it
    /// differently.
    pub(crate) title_walk_locks: AcquisitionTitleWalkLocks,
    pub(crate) walk_priority: AcquisitionWalkPriority,
    /// Consecutive background cycles each facet was deferred behind an active
    /// library scan, reported so a starved facet is visible in the logs.
    pub(crate) scan_blocked_facet_streaks:
        Arc<std::sync::Mutex<crate::acquisition::workflow::ScanBlockedFacetStreaks>>,
    /// Scopes a background walk already walked in the batch it was walking
    /// when it ran out of time. The durable rotation cursors are put back to
    /// the start of that batch, and the next cycle skips these so it carries
    /// on with the rest. Kept in memory on purpose: after a restart the batch
    /// is simply walked again, which coverage makes cheap.
    pub(crate) interrupted_walk_scope_keys: Arc<std::sync::Mutex<HashSet<String>>>,
    pub(crate) release_candidate_passwords:
        Arc<std::sync::Mutex<HashMap<String, ReleaseCandidatePasswordTicket>>>,
    pub(crate) release_candidate_listings: Arc<std::sync::Mutex<ReleaseCandidateListingTickets>>,
    pub(crate) rss_seen_guids: Arc<tokio::sync::RwLock<crate::acquisition::rss::RssSeenGuids>>,
    pub(crate) rss_unprocessed_titles:
        Arc<std::sync::Mutex<crate::acquisition::rss::RssUnprocessedTitles>>,
    pub rss_unknown_age_last_warned_at:
        Arc<tokio::sync::RwLock<HashMap<String, chrono::DateTime<chrono::Utc>>>>,
    pub tracked_download_handle: Option<tracked_downloads::TrackedDownloadHandle>,
    pub tracked_download_snapshot:
        Arc<tokio::sync::RwLock<HashMap<String, tracked_downloads::TrackedDownloadQueueMetadata>>>,
    pub download_queue_snapshot: DownloadQueueSnapshotCache,
    pub(crate) download_queue_read_model: DownloadQueueReadModelCache,
    pub(crate) wanted_projection_generation: Arc<std::sync::atomic::AtomicU64>,
    /// Bumped whenever the canonical download registry is structurally
    /// mutated (a binding created, attached or ended).
    ///
    /// The download-queue poller memoizes the identity resolution of the
    /// completed-history rows it re-reads every tick. Those resolutions are a
    /// pure function of the observed locator/token and the registry's binding
    /// state, so a generation bump is the one signal that can make a memoized
    /// row's answer wrong (a `Resolved` row whose binding has since ended must
    /// not keep resolving). Bumping invalidates the whole memo; in steady
    /// state (history unchanged, nothing grabbed or imported) nothing bumps.
    pub(crate) download_registry_generation: Arc<std::sync::atomic::AtomicU64>,
    pub(crate) download_enrichment:
        Arc<crate::integration::download_enrichment::DownloadEnrichmentCache>,
    /// Process-wide memo of client-observation identity resolutions, shared by
    /// the queue-enrichment and tracked-download paths. See
    /// [`crate::download_identity::ObservationResolutionCache`].
    pub(crate) download_observation_resolutions:
        Arc<tokio::sync::Mutex<crate::download_identity::ObservationResolutionCache>>,
    /// Conflicting observations this process has already warned about.
    ///
    /// A conflict is a standing state, not an event: the same client row
    /// conflicts on every tick until something writes the registry. The memo
    /// keeps that cheap, but a generation bump — which any grab causes — clears
    /// the memo and would otherwise re-warn every conflicting row. Keyed on the
    /// conflict itself (locator, token, held binding) so a *different* conflict
    /// still warns, and so a conflict that recurs unchanged does not.
    pub(crate) warned_download_identity_conflicts: Arc<
        tokio::sync::Mutex<std::collections::HashSet<crate::download_identity::ConflictWarningKey>>,
    >,
    pub(crate) wanted_projection_cache:
        Arc<tokio::sync::RwLock<HashMap<crate::types::WantedKind, CachedWantedProjection>>>,
    pub(crate) wanted_projection_build_lock: Arc<tokio::sync::Mutex<()>>,
    /// Retired by the same generation as `wanted_projection_cache` and built
    /// under `wanted_projection_build_lock`.
    pub(crate) cutoff_unmet_items_cache: Arc<tokio::sync::RwLock<Option<CachedCutoffUnmetItems>>>,
    pub(crate) download_client_category_admission: DownloadClientCategorySnapshotStore,
    /// In-memory registry of interactive release-search jobs (hotfix 0.17.1),
    /// keyed by job id. Ephemeral by design — see
    /// `catalog::interactive_release_search` for the eviction rules.
    pub(crate) interactive_release_searches: Arc<
        Mutex<
            HashMap<
                String,
                crate::catalog::interactive_release_search::InteractiveReleaseSearchJobEntry,
            >,
        >,
    >,
    pub(crate) raw_search_budget:
        Arc<crate::catalog::interactive_release_search::memory::RawSearchBudget>,
    /// Landed bars the background cutoff pass already derived, keyed by every
    /// input of the derivation. See [`crate::quality::landed_bar_memo`].
    pub(crate) landed_bar_memo: Arc<crate::quality::landed_bar_memo::LandedBarMemo>,
    /// The background walk's target set, kept between walks and patched on
    /// change. See [`crate::acquisition::target_cache`].
    pub(crate) target_cache: Arc<crate::acquisition::target_cache::AcquisitionTargetCache>,
    /// The added quality profile keys libraries hold, read once and kept
    /// until a library's added profiles change.
    pub(crate) added_profile_keys: Arc<crate::acquisition::targets::AddedProfileKeysCache>,
    /// The intensity the latest background walk runs at, after auto-quiet,
    /// as [`crate::acquisition::walk_intensity::AcquisitionWalkIntensity::to_index`].
    /// Only background searches read it; one walk runs at a time.
    pub(crate) walk_intensity: Arc<std::sync::atomic::AtomicU8>,
}

impl AppRuntimeAcquisitionState {
    pub(crate) fn invalidate_wanted_projection_cache(&self) {
        self.wanted_projection_generation
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }

    /// Current registry generation. Memoized observation resolutions are only
    /// reusable while this is unchanged.
    pub(crate) fn download_registry_generation(&self) -> u64 {
        self.download_registry_generation
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// Records a structural registry mutation, retiring every memoized
    /// observation resolution.
    pub(crate) fn invalidate_download_registry_observations(&self) {
        self.download_registry_generation
            .fetch_add(1, std::sync::atomic::Ordering::AcqRel);
    }
}

#[derive(Clone, Default)]
pub struct DownloadClientCategoryAdmissionSnapshot {
    pub(crate) default_categories: HashSet<String>,
    pub(crate) categories_by_client: HashMap<String, HashSet<String>>,
    pub(crate) feedback_categories_by_client: HashMap<String, Vec<String>>,
}

impl DownloadClientCategoryAdmissionSnapshot {
    pub fn from_feedback_categories(
        feedback_categories_by_client: HashMap<String, Vec<String>>,
    ) -> Self {
        Self {
            feedback_categories_by_client,
            ..Self::default()
        }
    }

    pub fn feedback_scope_for_client(&self, client_id: &str) -> DownloadClientFeedbackScope {
        DownloadClientFeedbackScope {
            categories: self
                .feedback_categories_by_client
                .get(client_id)
                .cloned()
                .unwrap_or_default(),
        }
    }
}

#[derive(Clone, Default)]
pub struct DownloadClientCategorySnapshotStore {
    inner: Arc<tokio::sync::RwLock<Option<Arc<DownloadClientCategoryAdmissionSnapshot>>>>,
}

impl DownloadClientCategorySnapshotStore {
    pub async fn snapshot(&self) -> Option<Arc<DownloadClientCategoryAdmissionSnapshot>> {
        self.inner.read().await.clone()
    }

    pub async fn replace(&self, snapshot: DownloadClientCategoryAdmissionSnapshot) {
        *self.inner.write().await = Some(Arc::new(snapshot));
    }
}

pub(crate) fn normalize_download_client_category(category: &str) -> String {
    category.trim().to_ascii_lowercase()
}

impl DownloadClientCategoryAdmissionSnapshot {
    pub(crate) fn knows_category(&self, category: &str) -> bool {
        let category = normalize_download_client_category(category);
        !category.is_empty()
            && (self.default_categories.contains(&category)
                || self
                    .categories_by_client
                    .values()
                    .any(|categories| categories.contains(&category)))
    }

    /// Whether this client's *effective* categories cover `category`.
    ///
    /// The effective set is the one the server-side feedback filter uses
    /// (`feedback_scope_for_client`), so the categories Scryer asks the client
    /// about and the categories Scryer adopts rows from cannot drift apart.
    ///
    /// Three shapes mean "unfiltered", and all keep the pre-scoping behaviour
    /// of adopting everything the client lists:
    /// * no entry at all — the operator configured no categories for this
    ///   client, so nothing distinguishes Scryer's work from theirs;
    /// * an entry holding the empty-string marker — the client still holds a
    ///   live download whose grab-time category this instance cannot name;
    /// * a row that reports no category — a client that does not file its work
    ///   by category (a bridged Weaver row carries none) says nothing that
    ///   could place the row outside Scryer's scope, and a silent client must
    ///   not lose its rows. Placing such a row is the pre-existing admission
    ///   gate's job, not this one's.
    pub(crate) fn client_categories_cover(&self, client_id: &str, category: Option<&str>) -> bool {
        let client_id = client_id.trim();
        let Some(categories) = self
            .feedback_categories_by_client
            .get(client_id)
            .filter(|categories| !categories.is_empty())
        else {
            return true;
        };
        if categories.iter().any(|category| category.trim().is_empty()) {
            return true;
        }
        let Some(category) = category
            .map(normalize_download_client_category)
            .filter(|category| !category.is_empty())
        else {
            return true;
        };
        categories
            .iter()
            .any(|configured| normalize_download_client_category(configured) == category)
    }
}

/// Whether a client row Scryer never submitted may be adopted into the
/// download registry (a `downloads` row plus an active binding).
///
/// Every tick reads the client's queue plus its newest history rows, and a
/// client shared with the operator's own work (a "music" category, say) hands
/// Scryer hundreds of rows it will never touch. Adopting them minted a
/// permanent identity and a never-ending binding each. A row outside the
/// categories this client feeds Scryer is therefore left alone entirely.
///
/// Rows Scryer submitted are never filtered: their identity is Scryer's own,
/// whatever category the client reports for them.
pub(crate) fn foreign_observation_is_in_client_scope(
    has_scryer_submission: bool,
    client_id: &str,
    category: Option<&str>,
    snapshot: Option<&DownloadClientCategoryAdmissionSnapshot>,
) -> bool {
    has_scryer_submission
        // Admission that is not loaded yet is not proof of anything, so the
        // pre-scoping behaviour stands until it is.
        || snapshot.is_none_or(|snapshot| snapshot.client_categories_cover(client_id, category))
}

pub(crate) fn download_observation_is_admitted(
    has_scryer_submission: bool,
    category: Option<&str>,
    snapshot: Option<&DownloadClientCategoryAdmissionSnapshot>,
) -> bool {
    has_scryer_submission
        || category
            .and_then(|category| {
                let category = category.trim();
                (!category.is_empty()).then_some(category)
            })
            .zip(snapshot)
            .is_some_and(|(category, snapshot)| snapshot.knows_category(category))
}

/// Whether a completed download declares itself another manager's work: the
/// `drone` parameter Sonarr/Radarr stamp on their own grabs.
pub(crate) fn completed_download_claims_external_manager(
    completed: &scryer_domain::CompletedDownload,
) -> bool {
    completed
        .parameters
        .iter()
        .any(|(key, _)| key.trim().eq_ignore_ascii_case("drone"))
}

/// The one admission decision for a completed download entering any Scryer
/// surface (automatic import, manual-import source lookup, retained manual
/// source), so the tracked check, the manual-import resolvers, and the queue
/// filter cannot disagree about it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum CompletedDownloadAdmission {
    Admitted,
    /// Claimed by another manager (`drone` parameter) and not a Scryer grab.
    ExternalManager,
    /// A downloader observation whose category Scryer never configured (or
    /// blank), or admission is not ready yet.
    NotAdmitted {
        category: Option<String>,
        admission_snapshot_missing: bool,
    },
}

impl AppUseCase {
    /// `fallback_category` is the queue item's category when the completed
    /// history entry carries none.
    pub(crate) async fn completed_download_admission(
        &self,
        has_scryer_submission: bool,
        completed: &scryer_domain::CompletedDownload,
        fallback_category: Option<&str>,
    ) -> CompletedDownloadAdmission {
        if has_scryer_submission {
            return CompletedDownloadAdmission::Admitted;
        }
        if completed_download_claims_external_manager(completed) {
            return CompletedDownloadAdmission::ExternalManager;
        }
        let category = completed
            .category
            .as_deref()
            .or(fallback_category)
            .map(str::trim)
            .filter(|category| !category.is_empty());
        let snapshot = self.download_client_category_admission_snapshot().await;
        if download_observation_is_admitted(false, category, snapshot.as_deref()) {
            CompletedDownloadAdmission::Admitted
        } else {
            CompletedDownloadAdmission::NotAdmitted {
                category: category.map(str::to_string),
                admission_snapshot_missing: snapshot.is_none(),
            }
        }
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod download_client_category_admission_tests {
    use super::*;

    fn snapshot() -> DownloadClientCategoryAdmissionSnapshot {
        DownloadClientCategoryAdmissionSnapshot {
            default_categories: HashSet::from(["movie".to_string()]),
            categories_by_client: HashMap::from([(
                "client-2".to_string(),
                HashSet::from(["series".to_string()]),
            )]),
            feedback_categories_by_client: HashMap::new(),
        }
    }

    #[test]
    fn foreign_rows_are_adopted_only_inside_their_clients_effective_categories() {
        let snapshot =
            DownloadClientCategoryAdmissionSnapshot::from_feedback_categories(HashMap::from([
                (
                    "shared-sab".to_string(),
                    vec!["Series-HD".to_string(), "Movies".to_string()],
                ),
                // The "live download this instance cannot name" marker.
                (
                    "mid-routing-change".to_string(),
                    vec![String::new(), "Series-HD".to_string()],
                ),
            ]));
        let in_scope = |client_id: &str, category: Option<&str>| {
            foreign_observation_is_in_client_scope(false, client_id, category, Some(&snapshot))
        };

        assert!(in_scope("shared-sab", Some("series-hd")));
        assert!(in_scope("shared-sab", Some(" Movies ")));
        assert!(!in_scope("shared-sab", Some("music")));
        // A row that reports no category says nothing that could place it
        // outside Scryer's scope, so it is left alone.
        assert!(in_scope("shared-sab", None));
        assert!(in_scope("shared-sab", Some("  ")));

        // A client with nothing configured stays unfiltered, and so does one
        // still holding a download whose grab-time category is unknown.
        assert!(in_scope("unconfigured", Some("music")));
        assert!(in_scope("unconfigured", None));
        assert!(in_scope("mid-routing-change", Some("music")));

        // Scryer's own rows are never filtered, and neither is a client whose
        // admission has not loaded yet.
        assert!(foreign_observation_is_in_client_scope(
            true,
            "shared-sab",
            Some("music"),
            Some(&snapshot)
        ));
        assert!(foreign_observation_is_in_client_scope(
            false,
            "shared-sab",
            Some("music"),
            None
        ));
    }

    #[tokio::test]
    async fn feedback_scopes_are_case_preserving_client_specific_and_atomically_replaceable() {
        let store = DownloadClientCategorySnapshotStore::default();
        store
            .replace(
                DownloadClientCategoryAdmissionSnapshot::from_feedback_categories(HashMap::from([
                    (
                        "qbit".to_string(),
                        vec!["Movies".to_string(), "TV / Anime".to_string()],
                    ),
                    ("other".to_string(), vec!["Series-HD".to_string()]),
                ])),
            )
            .await;

        let first = store.snapshot().await.expect("first snapshot");
        assert_eq!(
            first.feedback_scope_for_client("qbit").categories,
            vec!["Movies", "TV / Anime"]
        );
        assert_eq!(
            first.feedback_scope_for_client("other").categories,
            vec!["Series-HD"]
        );
        assert!(
            first
                .feedback_scope_for_client("missing")
                .categories
                .is_empty()
        );

        store
            .replace(
                DownloadClientCategoryAdmissionSnapshot::from_feedback_categories(HashMap::from([
                    ("qbit".to_string(), vec!["Movies-4K".to_string()]),
                ])),
            )
            .await;
        let second = store.snapshot().await.expect("replacement snapshot");
        assert_eq!(
            second.feedback_scope_for_client("qbit").categories,
            vec!["Movies-4K"]
        );
        assert_eq!(
            first.feedback_scope_for_client("qbit").categories,
            vec!["Movies", "TV / Anime"]
        );
    }

    #[test]
    fn tracked_submissions_bypass_category_admission() {
        assert!(download_observation_is_admitted(true, None, None));
        assert!(download_observation_is_admitted(
            true,
            Some("unknown"),
            Some(&snapshot())
        ));
    }

    #[test]
    fn observations_require_a_normalized_known_category() {
        let snapshot = snapshot();
        assert!(download_observation_is_admitted(
            false,
            Some("  MoViE "),
            Some(&snapshot)
        ));
        assert!(download_observation_is_admitted(
            false,
            Some("SERIES"),
            Some(&snapshot)
        ));
        assert!(!download_observation_is_admitted(
            false,
            Some("unknown"),
            Some(&snapshot)
        ));
        assert!(!download_observation_is_admitted(
            false,
            None,
            Some(&snapshot)
        ));
        assert!(!download_observation_is_admitted(
            false,
            Some("movie"),
            None
        ));
    }
}

pub(crate) struct ReleaseCandidatePasswordTicket {
    pub actor_id: String,
    pub title_id: String,
    pub scope_kind: String,
    pub scope_id: Option<String>,
    pub source_hint: String,
    pub source_title: String,
    pub password: String,
    pub expires_at: DateTime<Utc>,
}

/// The listing a signed search candidate was offered with, kept server-side
/// so the token stays small. Bound to the same claims as the token.
pub(crate) struct ReleaseCandidateListingTicket {
    pub actor_id: String,
    pub title_id: String,
    pub scope_kind: String,
    pub scope_id: Option<String>,
    pub source_hint: String,
    pub source_title: String,
    pub listing: crate::quality::release_listing::ReleaseListingSnapshot,
    pub http_release: Option<scryer_plugin_sdk::PluginHttpRelease>,
    pub expires_at: DateTime<Utc>,
}

/// One ticket per offered search result, so the store is capped and evicts
/// the oldest ticket first. A lost ticket only costs the grab its snapshot.
#[derive(Default)]
pub(crate) struct ReleaseCandidateListingTickets {
    entries: HashMap<String, ReleaseCandidateListingTicket>,
    order: std::collections::VecDeque<String>,
}

impl ReleaseCandidateListingTickets {
    pub(crate) const MAX_ENTRIES: usize = 4096;

    pub(crate) fn insert(
        &mut self,
        reference: String,
        ticket: ReleaseCandidateListingTicket,
        now: DateTime<Utc>,
        max_entries: usize,
    ) {
        // Expired tickets can never be read again, so they go on every insert
        // rather than lingering until the store fills.
        let before = self.entries.len();
        self.entries.retain(|_, ticket| ticket.expires_at > now);
        if self.entries.len() != before {
            self.order
                .retain(|reference| self.entries.contains_key(reference));
        }
        // Second line of defence: a store full of live tickets drops the
        // oldest.
        let mut evicted = 0usize;
        while self.entries.len() >= max_entries.max(1) {
            let Some(oldest) = self.order.pop_front() else {
                break;
            };
            if self.entries.remove(&oldest).is_some() {
                evicted += 1;
            }
        }
        if evicted > 0 {
            tracing::debug!(
                evicted,
                max_entries,
                "release candidate listing tickets at capacity; evicted unexpired tickets, whose grabs will record no listing"
            );
        }
        if self.entries.insert(reference.clone(), ticket).is_none() {
            self.order.push_back(reference);
        }
    }

    pub(crate) fn get(
        &self,
        reference: &str,
        now: DateTime<Utc>,
    ) -> Option<&ReleaseCandidateListingTicket> {
        self.entries
            .get(reference)
            .filter(|ticket| ticket.expires_at > now)
    }

    #[cfg(test)]
    pub(crate) fn contains(&self, reference: &str) -> bool {
        self.entries.contains_key(reference)
    }

    #[cfg(test)]
    pub(crate) fn len(&self) -> usize {
        self.entries.len()
    }

    #[cfg(test)]
    pub(crate) fn order_len(&self) -> usize {
        self.order.len()
    }

    #[cfg(test)]
    pub(crate) fn clear(&mut self) {
        self.entries.clear();
        self.order.clear();
    }
}

const MAX_CONCURRENT_ARCHIVE_EXTRACTIONS: usize = 1;
const MAX_CONCURRENT_IMPORT_PREPARATIONS: usize = 8;
const MAX_CONCURRENT_IMPORT_FINALIZATIONS: usize = 8;

/// Import permits are taken in one order: source, preparation, destination,
/// finalization. A path that already holds a preparation permit may only try
/// the source, never wait for it. An import releases its preparation permit
/// before it waits for archive extraction and takes it again afterwards, and
/// no holder of the extraction permit waits for any other import permit.
/// The in-memory identity of a download's source permit. Never stored or
/// hashed, so it is the parts themselves rather than an encoding of them.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
struct SourcePermitKey {
    client_id: String,
    client_type: String,
    download_client_item_id: String,
}

#[derive(Clone)]
pub(crate) struct ImportExecutionCoordinator {
    pub(crate) retry_recovery_cursor:
        Arc<tokio::sync::Mutex<Option<scryer_domain::download_identity::DownloadId>>>,
    source_permits: Arc<
        tokio::sync::Mutex<
            std::collections::HashMap<SourcePermitKey, std::sync::Weak<tokio::sync::Mutex<()>>>,
        >,
    >,

    destination_permits: Arc<
        tokio::sync::Mutex<
            std::collections::HashMap<String, std::sync::Weak<tokio::sync::Mutex<()>>>,
        >,
    >,
    preparation_permit: Arc<tokio::sync::Semaphore>,
    finalization_permit: Arc<tokio::sync::Semaphore>,
    archive_extraction_permit: Arc<tokio::sync::Semaphore>,
}

impl Default for ImportExecutionCoordinator {
    fn default() -> Self {
        Self {
            retry_recovery_cursor: Arc::new(tokio::sync::Mutex::new(None)),
            source_permits: Arc::new(tokio::sync::Mutex::new(std::collections::HashMap::new())),
            destination_permits: Arc::new(
                tokio::sync::Mutex::new(std::collections::HashMap::new()),
            ),
            preparation_permit: Arc::new(tokio::sync::Semaphore::new(
                MAX_CONCURRENT_IMPORT_PREPARATIONS,
            )),
            finalization_permit: Arc::new(tokio::sync::Semaphore::new(
                MAX_CONCURRENT_IMPORT_FINALIZATIONS,
            )),
            archive_extraction_permit: Arc::new(tokio::sync::Semaphore::new(
                MAX_CONCURRENT_ARCHIVE_EXTRACTIONS,
            )),
        }
    }
}

impl ImportExecutionCoordinator {
    pub(crate) async fn try_acquire_source(
        &self,
        completed: &scryer_domain::CompletedDownload,
    ) -> Option<tokio::sync::OwnedMutexGuard<()>> {
        self.source_permit(
            &completed.client_id,
            &completed.client_type,
            &completed.download_client_item_id,
        )
        .await
        .try_lock_owned()
        .ok()
    }

    /// Waits for the download's source permit, the one an automatic import
    /// takes, and only then for a preparation permit. Holding nothing while
    /// it waits for the source keeps it from starving the automatic import
    /// that holds the source and still needs a preparation permit.
    pub(crate) async fn acquire_source_then_preparation(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> (
        tokio::sync::OwnedMutexGuard<()>,
        tokio::sync::OwnedSemaphorePermit,
    ) {
        let source = self
            .source_permit(client_id, client_type, download_client_item_id)
            .await
            .lock_owned()
            .await;
        (source, self.acquire_preparation().await)
    }

    /// Whether an import holds the download's source permit right now. A
    /// snapshot for refusing early: the import that runs later still takes
    /// the permit itself.
    pub(crate) async fn source_is_held(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> bool {
        self.source_permit(client_id, client_type, download_client_item_id)
            .await
            .try_lock()
            .is_err()
    }

    /// Both import paths name a download the same way here: the client type
    /// in lower case, and all three parts without surrounding whitespace.
    async fn source_permit(
        &self,
        client_id: &str,
        client_type: &str,
        download_client_item_id: &str,
    ) -> Arc<tokio::sync::Mutex<()>> {
        let key = SourcePermitKey {
            client_id: client_id.trim().to_string(),
            client_type: client_type.trim().to_ascii_lowercase(),
            download_client_item_id: download_client_item_id.trim().to_string(),
        };
        let mut permits = self.source_permits.lock().await;
        permits.retain(|_, permit| permit.strong_count() > 0);
        match permits.get(&key).and_then(std::sync::Weak::upgrade) {
            Some(permit) => permit,
            None => {
                let permit = Arc::new(tokio::sync::Mutex::new(()));
                permits.insert(key, Arc::downgrade(&permit));
                permit
            }
        }
    }

    pub(crate) async fn acquire_destination(
        &self,
        destination: &std::path::Path,
    ) -> tokio::sync::OwnedMutexGuard<()> {
        self.destination_permit(destination)
            .await
            .lock_owned()
            .await
    }

    pub(crate) async fn try_acquire_destination(
        &self,
        destination: &std::path::Path,
    ) -> Option<tokio::sync::OwnedMutexGuard<()>> {
        self.destination_permit(destination)
            .await
            .try_lock_owned()
            .ok()
    }

    async fn destination_permit(
        &self,
        destination: &std::path::Path,
    ) -> Arc<tokio::sync::Mutex<()>> {
        let stored_destination = crate::stored_paths::path_to_stored_string(destination);
        let key = crate::stored_paths::path_identity_key(&stored_destination)
            .unwrap_or(stored_destination);
        {
            let mut permits = self.destination_permits.lock().await;
            permits.retain(|_, permit| permit.strong_count() > 0);
            if let Some(permit) = permits.get(&key).and_then(std::sync::Weak::upgrade) {
                permit
            } else {
                let permit = Arc::new(tokio::sync::Mutex::new(()));
                permits.insert(key, Arc::downgrade(&permit));
                permit
            }
        }
    }

    pub(crate) async fn acquire_preparation(&self) -> tokio::sync::OwnedSemaphorePermit {
        self.preparation_permit
            .clone()
            .acquire_owned()
            .await
            .expect("import preparation semaphore is never closed")
    }

    pub(crate) fn try_acquire_preparation(&self) -> Option<tokio::sync::OwnedSemaphorePermit> {
        self.preparation_permit.clone().try_acquire_owned().ok()
    }

    pub(crate) fn has_foreground_work(&self) -> bool {
        self.preparation_permit.available_permits() < MAX_CONCURRENT_IMPORT_PREPARATIONS
            || self.finalization_permit.available_permits() < MAX_CONCURRENT_IMPORT_FINALIZATIONS
    }

    pub(crate) async fn acquire_finalization(&self) -> tokio::sync::OwnedSemaphorePermit {
        self.finalization_permit
            .clone()
            .acquire_owned()
            .await
            .expect("import finalization semaphore is never closed")
    }

    pub(crate) async fn acquire_archive_extraction(&self) -> tokio::sync::OwnedSemaphorePermit {
        self.archive_extraction_permit
            .clone()
            .acquire_owned()
            .await
            .expect("archive extraction semaphore is never closed")
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod import_execution_coordinator_tests {
    use super::{
        ImportExecutionCoordinator, MAX_CONCURRENT_IMPORT_FINALIZATIONS,
        MAX_CONCURRENT_IMPORT_PREPARATIONS,
    };
    use crate::test_wait::within_deadline;

    /// Polls a pinned acquisition once. The acquisitions are wrapped in
    /// `unconstrained`, so `Pending` can only mean the waiter is parked on the
    /// permit the test holds, never on an exhausted cooperative budget.
    macro_rules! assert_parked {
        ($future:expr, $message:expr) => {
            assert!(futures_util::poll!($future.as_mut()).is_pending(), $message)
        };
    }

    fn completed_download(
        client_type: &str,
        client_id: &str,
        download_client_item_id: &str,
    ) -> scryer_domain::CompletedDownload {
        serde_json::from_value(serde_json::json!({
            "client_type": client_type,
            "client_id": client_id,
            "download_client_item_id": download_client_item_id,
            "name": "Synthetic.Release",
            "dest_dir": "/downloads/Synthetic.Release",
            "parameters": [],
        }))
        .expect("completed download")
    }

    #[tokio::test]
    async fn a_waiting_source_import_and_an_automatic_one_never_overlap() {
        let coordinator = ImportExecutionCoordinator::default();
        let mut completed = completed_download("weaver", "client-1", "job-1");

        // An automatic import holds the source: the manual one waits for it.
        let automatic = coordinator
            .try_acquire_source(&completed)
            .await
            .expect("the source is free");
        let mut manual = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_source_then_preparation("client-1", "weaver", "job-1")
        ));
        assert_parked!(manual, "a manual import must wait for the automatic one");
        drop(automatic);
        let manual = within_deadline("the manual import to take the source", manual).await;

        // While the manual import runs, the automatic re-attempt is refused.
        assert!(coordinator.try_acquire_source(&completed).await.is_none());
        completed.download_client_item_id = "job-2".to_string();
        assert!(
            coordinator.try_acquire_source(&completed).await.is_some(),
            "another download's source is not held"
        );
        drop(manual);
        completed.download_client_item_id = "job-1".to_string();
        assert!(coordinator.try_acquire_source(&completed).await.is_some());
    }

    #[tokio::test]
    async fn a_source_waiter_holds_no_preparation_permit() {
        let coordinator = ImportExecutionCoordinator::default();

        // Every preparation permit belongs to an automatic import that holds
        // its own source, the way the automatic path takes them.
        let mut automatic = Vec::new();
        for index in 0..MAX_CONCURRENT_IMPORT_PREPARATIONS {
            let completed = completed_download("weaver", "client-1", &format!("job-{index}"));
            let source = coordinator
                .try_acquire_source(&completed)
                .await
                .expect("the source is free");
            automatic.push((source, coordinator.acquire_preparation().await));
        }

        // A manual import of the first download waits for its source.
        let mut manual = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_source_then_preparation("client-1", "weaver", "job-0")
        ));
        assert_parked!(manual, "a manual import must wait for the automatic one");

        // A preparation permit another import frees must not be queued for
        // the manual import while it still waits for the source.
        let (_last_source, last_preparation) = automatic.pop().expect("an automatic import");
        drop(last_preparation);
        assert_parked!(manual, "the manual import still waits for its source");
        let other = coordinator.try_acquire_preparation();
        assert!(
            other.is_some(),
            "a waiting manual import must not take a preparation permit"
        );

        // Once the source and a preparation permit are free, it runs.
        drop(other);
        let (first_source, first_preparation) = automatic.remove(0);
        drop(first_source);
        drop(first_preparation);
        let _manual = within_deadline("the manual import to take both permits", manual).await;
    }

    #[tokio::test]
    async fn source_permits_ignore_client_type_case_and_surrounding_whitespace() {
        let coordinator = ImportExecutionCoordinator::default();
        let automatic = coordinator
            .try_acquire_source(&completed_download("weaver", "client-1", "job-1"))
            .await
            .expect("the source is free");

        for (client_type, client_id, item_id) in [
            ("Weaver", "client-1", "job-1"),
            (" weaver ", " client-1 ", " job-1 "),
        ] {
            assert!(
                coordinator
                    .try_acquire_source(&completed_download(client_type, client_id, item_id))
                    .await
                    .is_none(),
                "{client_type:?} must contend for the held source"
            );
            let mut manual = std::pin::pin!(tokio::task::unconstrained(
                coordinator.acquire_source_then_preparation(client_id, client_type, item_id)
            ));
            assert_parked!(manual, "a manual import must wait for the same source");
        }
        drop(automatic);
        let _manual = within_deadline(
            "the manual import to take the source",
            coordinator.acquire_source_then_preparation("client-1", "Weaver", "job-1"),
        )
        .await;
    }

    #[tokio::test]
    async fn serializes_only_matching_import_destinations() {
        let coordinator = ImportExecutionCoordinator::default();
        let first = coordinator
            .acquire_destination(std::path::Path::new("library/movie.mkv"))
            .await;
        let mut waiting = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_destination(std::path::Path::new("library/movie.mkv"))
        ));

        assert_parked!(waiting, "a matching destination must wait");
        let other = within_deadline(
            "a different destination to acquire without waiting",
            coordinator.acquire_destination(std::path::Path::new("library/other.mkv")),
        )
        .await;
        drop(other);

        drop(first);
        within_deadline(
            "the matching destination to acquire after finalization",
            waiting,
        )
        .await;
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn serializes_windows_case_and_separator_variants() {
        let coordinator = ImportExecutionCoordinator::default();
        let first = coordinator
            .acquire_destination(std::path::Path::new(r"C:\Media\Show\Episode.mkv"))
            .await;
        let mut waiting = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_destination(std::path::Path::new("c:/media/show/episode.mkv"))
        ));

        assert_parked!(waiting, "a path variant must share the destination permit");
        drop(first);
        within_deadline(
            "the Windows path variant to acquire the shared destination permit",
            waiting,
        )
        .await;
    }

    #[tokio::test]
    async fn preparation_and_finalization_have_independent_eight_task_limits() {
        let coordinator = ImportExecutionCoordinator::default();
        let mut preparations = Vec::new();
        let mut finalizations = Vec::new();
        for _ in 0..MAX_CONCURRENT_IMPORT_PREPARATIONS {
            preparations.push(coordinator.acquire_preparation().await);
        }
        for _ in 0..MAX_CONCURRENT_IMPORT_FINALIZATIONS {
            finalizations.push(coordinator.acquire_finalization().await);
        }

        let mut waiting_preparation = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_preparation()
        ));
        let mut waiting_finalization = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_finalization()
        ));
        assert_parked!(
            waiting_preparation,
            "a ninth preparation must wait for a permit"
        );
        assert_parked!(
            waiting_finalization,
            "a ninth finalization must wait for a permit"
        );

        drop(preparations.pop());
        drop(finalizations.pop());
        let preparation = within_deadline(
            "the preparation waiter to start after one preparation finishes",
            waiting_preparation,
        )
        .await;
        let finalization = within_deadline(
            "the finalization waiter to start after one finalization finishes",
            waiting_finalization,
        )
        .await;
        drop(preparation);
        drop(finalization);
    }

    #[tokio::test]
    async fn permits_only_one_archive_extraction_at_a_time() {
        let coordinator = ImportExecutionCoordinator::default();
        let first = coordinator.acquire_archive_extraction().await;
        let mut waiting = std::pin::pin!(tokio::task::unconstrained(
            coordinator.acquire_archive_extraction()
        ));

        assert_parked!(waiting, "a second extraction must wait");

        drop(first);
        let second = within_deadline(
            "the second extraction to acquire after the first completes",
            waiting,
        )
        .await;
        drop(second);
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ActiveImportStreamPhase {
    Queued,
    Extracting,
    Placing,
    Copying,
    Verifying,
    Finalizing,
}

impl ActiveImportStreamPhase {
    pub const fn cancellable(self) -> bool {
        matches!(self, Self::Queued | Self::Copying)
    }

    /// The stable phase code a job run's progress carries.
    pub const fn code(self) -> &'static str {
        match self {
            Self::Queued => "QUEUED",
            Self::Extracting => "EXTRACTING",
            Self::Placing => "PLACING",
            Self::Copying => "COPYING",
            Self::Verifying => "VERIFYING",
            Self::Finalizing => "FINALIZING",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ActiveImportStream {
    pub id: String,
    pub import_id: String,
    pub library_id: String,
    pub facet: scryer_domain::MediaFacet,
    pub source_path: String,
    pub destination_path: String,
    pub phase: ActiveImportStreamPhase,
    pub bytes: u64,
    pub total_bytes: u64,
    pub queued_at: DateTime<Utc>,
    pub started_at: Option<DateTime<Utc>>,
    pub updated_at: DateTime<Utc>,
    pub cancellation_requested: bool,
}

impl ActiveImportStream {
    pub const fn cancellable(&self) -> bool {
        self.phase.cancellable() && !self.cancellation_requested
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ActiveImportStreamSync {
    pub revision: u64,
    pub updated_at: Option<DateTime<Utc>>,
}

#[derive(Clone, Debug)]
pub struct ImportCancellation {
    cancelled: Arc<std::sync::atomic::AtomicBool>,
    notify: Arc<tokio::sync::Notify>,
}

impl ImportCancellation {
    fn new() -> Self {
        Self {
            cancelled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
            notify: Arc::new(tokio::sync::Notify::new()),
        }
    }

    pub fn cancel(&self) {
        self.cancelled
            .store(true, std::sync::atomic::Ordering::Release);
        self.notify.notify_waiters();
    }

    pub fn is_cancelled(&self) -> bool {
        self.cancelled.load(std::sync::atomic::Ordering::Acquire)
    }

    pub async fn cancelled(&self) {
        loop {
            let notified = self.notify.notified();
            if self.is_cancelled() {
                return;
            }
            notified.await;
        }
    }
}

#[derive(Clone)]
pub struct ActiveImportStreamHandle {
    tracker: ActiveImportStreamTracker,
    id: String,
    cancellation: ImportCancellation,
}

impl ActiveImportStreamHandle {
    pub fn cancellation_token(&self) -> ImportCancellation {
        self.cancellation.clone()
    }

    pub async fn mark_placing(&self) {
        self.tracker
            .update_phase(&self.id, ActiveImportStreamPhase::Placing)
            .await;
    }

    pub async fn mark_extracting(&self) {
        self.tracker
            .update_phase(&self.id, ActiveImportStreamPhase::Extracting)
            .await;
    }

    pub async fn mark_copying(&self) {
        self.tracker
            .update_phase(&self.id, ActiveImportStreamPhase::Copying)
            .await;
    }

    pub async fn mark_finalizing(&self) {
        self.tracker
            .update_phase(&self.id, ActiveImportStreamPhase::Finalizing)
            .await;
    }

    pub async fn update_transfer(
        &self,
        phase: scryer_domain::ImportTransferPhase,
        bytes: u64,
        total_bytes: u64,
    ) {
        let phase = match phase {
            scryer_domain::ImportTransferPhase::Extracting => ActiveImportStreamPhase::Extracting,
            scryer_domain::ImportTransferPhase::Waiting => ActiveImportStreamPhase::Queued,
            scryer_domain::ImportTransferPhase::Copying => ActiveImportStreamPhase::Copying,
            scryer_domain::ImportTransferPhase::Verifying => ActiveImportStreamPhase::Verifying,
            scryer_domain::ImportTransferPhase::Finalizing => ActiveImportStreamPhase::Finalizing,
        };
        self.tracker
            .update_transfer(&self.id, phase, bytes, total_bytes)
            .await;
    }

    /// Whether the stream ever left its queued point. A stream that never
    /// did placed nothing, so a cancel leaves nothing of its own to clear.
    pub async fn started(&self) -> bool {
        self.tracker.started(&self.id).await
    }

    pub async fn finish(&self) {
        self.tracker.remove(&self.id).await;
    }
}

struct ActiveImportStreamEntry {
    stream: ActiveImportStream,
    cancellation: ImportCancellation,
    /// Set once the stream reaches any phase past `Queued`, and kept when a
    /// later wait reports it queued again.
    started: bool,
}

#[derive(Default)]
struct ActiveImportStreamState {
    streams: HashMap<String, ActiveImportStreamEntry>,
    revision: u64,
    last_published_bytes: HashMap<String, u64>,
    last_published_at: HashMap<String, std::time::Instant>,
    /// The job run of each import that runs as one, by import id.
    import_runs: HashMap<String, ImportRunLink>,
    /// Imports closed without a run: every stream they start begins
    /// cancelled, until the closing forgets them.
    closed_imports: std::collections::HashSet<String>,
}

/// An import's job run, as its streams see it.
struct ImportRunLink {
    run_id: String,
    job_runs: crate::JobRunTracker,
    /// Set once the run's cancel was accepted: every stream of the import
    /// still to come starts cancelled, so it stops at its queued point.
    cancel_requested: bool,
    /// Bytes done and bytes in total of the import's streams that ended.
    settled_bytes: u64,
    settled_total_bytes: u64,
    /// Phase of the stream that reported last.
    last_phase: Option<ActiveImportStreamPhase>,
}

impl ImportRunLink {
    /// The import's progress: its ended streams with the live ones given.
    fn progress(&self, live: (u64, u64)) -> crate::JobRunProgress {
        let to_i64 = |value: u64| i64::try_from(value).unwrap_or(i64::MAX);
        let done = self.settled_bytes.saturating_add(live.0);
        let total = self.settled_total_bytes.saturating_add(live.1);
        let total = (total > 0).then(|| to_i64(total));
        crate::JobRunProgress {
            done: total.map(|_| to_i64(done)),
            total,
            unit: total.map(|_| crate::JobProgressUnit::Bytes),
            phase: self.last_phase.map(|phase| phase.code().to_string()),
            ..crate::JobRunProgress::default()
        }
    }
}

/// Progress of a stream's import run, taken under the tracker lock and
/// handed to the run after it is released.
type ImportRunProgressUpdate = (crate::JobRunTracker, String, crate::JobRunProgress);

#[derive(Clone)]
pub struct ActiveImportStreamTracker {
    state: Arc<tokio::sync::Mutex<ActiveImportStreamState>>,
    sync_tx: tokio::sync::watch::Sender<ActiveImportStreamSync>,
    next_id: Arc<std::sync::atomic::AtomicU64>,
}

impl Default for ActiveImportStreamTracker {
    fn default() -> Self {
        let (sync_tx, _) = tokio::sync::watch::channel(ActiveImportStreamSync {
            revision: 0,
            updated_at: None,
        });
        Self {
            state: Arc::new(tokio::sync::Mutex::new(ActiveImportStreamState::default())),
            sync_tx,
            next_id: Arc::new(std::sync::atomic::AtomicU64::new(1)),
        }
    }
}

impl ActiveImportStreamTracker {
    pub async fn register(
        &self,
        import_id: &str,
        library_id: &str,
        facet: scryer_domain::MediaFacet,
        source_path: &std::path::Path,
        destination_path: &std::path::Path,
    ) -> ActiveImportStreamHandle {
        let id = format!(
            "import-stream-{}",
            self.next_id
                .fetch_add(1, std::sync::atomic::Ordering::Relaxed)
        );
        let cancellation = ImportCancellation::new();
        let now = Utc::now();
        let stream = ActiveImportStream {
            id: id.clone(),
            import_id: import_id.to_string(),
            library_id: library_id.to_string(),
            facet,
            source_path: source_path.to_string_lossy().into_owned(),
            destination_path: destination_path.to_string_lossy().into_owned(),
            phase: ActiveImportStreamPhase::Queued,
            bytes: 0,
            total_bytes: 0,
            queued_at: now,
            started_at: None,
            updated_at: now,
            cancellation_requested: false,
        };
        let mut state = self.state.lock().await;
        let mut stream = stream;
        if state.closed_imports.contains(import_id)
            || state
                .import_runs
                .get(import_id)
                .is_some_and(|link| link.cancel_requested)
        {
            // The import's run was cancelled: this stream stops at its
            // queued point, where a cancelled stream already stops.
            stream.cancellation_requested = true;
            cancellation.cancel();
        }
        state.streams.insert(
            id.clone(),
            ActiveImportStreamEntry {
                stream,
                cancellation: cancellation.clone(),
                started: false,
            },
        );
        Self::publish(&mut state, &self.sync_tx);
        ActiveImportStreamHandle {
            tracker: self.clone(),
            id,
            cancellation,
        }
    }

    pub async fn snapshot(&self) -> Vec<ActiveImportStream> {
        let state = self.state.lock().await;
        let mut streams = state
            .streams
            .values()
            .map(|entry| entry.stream.clone())
            .collect::<Vec<_>>();
        streams.sort_by_key(|stream| stream.queued_at);
        streams
    }

    pub async fn get(&self, id: &str) -> Option<ActiveImportStream> {
        self.state
            .lock()
            .await
            .streams
            .get(id)
            .map(|entry| entry.stream.clone())
    }

    pub fn subscribe(&self) -> tokio::sync::watch::Receiver<ActiveImportStreamSync> {
        self.sync_tx.subscribe()
    }

    pub async fn request_cancel(&self, id: &str) -> Option<ImportCancellation> {
        let mut state = self.state.lock().await;
        let entry = state.streams.get_mut(id)?;
        if !entry.stream.cancellable() {
            return None;
        }
        entry.stream.cancellation_requested = true;
        entry.stream.updated_at = Utc::now();
        let cancellation = entry.cancellation.clone();
        Self::publish(&mut state, &self.sync_tx);
        cancellation.cancel();
        Some(cancellation)
    }

    async fn started(&self, id: &str) -> bool {
        self.state
            .lock()
            .await
            .streams
            .get(id)
            .is_some_and(|entry| entry.started)
    }

    async fn update_phase(&self, id: &str, phase: ActiveImportStreamPhase) {
        let mut state = self.state.lock().await;
        let Some(entry) = state.streams.get_mut(id) else {
            return;
        };
        entry.started |= phase != ActiveImportStreamPhase::Queued;
        let stream = &mut entry.stream;
        if stream.phase == phase {
            return;
        }
        stream.phase = phase;
        stream.started_at.get_or_insert_with(Utc::now);
        stream.updated_at = Utc::now();
        Self::publish(&mut state, &self.sync_tx);
        let run_progress = Self::run_progress(&mut state, id);
        drop(state);
        Self::report_run_progress(run_progress).await;
    }

    async fn update_transfer(
        &self,
        id: &str,
        phase: ActiveImportStreamPhase,
        bytes: u64,
        total_bytes: u64,
    ) {
        let mut state = self.state.lock().await;
        let Some(entry) = state.streams.get_mut(id) else {
            return;
        };
        entry.started |= phase != ActiveImportStreamPhase::Queued;
        let stream = &mut entry.stream;
        let phase_changed = stream.phase != phase;
        stream.phase = phase;
        stream.started_at.get_or_insert_with(Utc::now);
        stream.bytes = bytes;
        stream.total_bytes = total_bytes;
        stream.updated_at = Utc::now();
        let now = std::time::Instant::now();
        let last_bytes = state.last_published_bytes.get(id).copied().unwrap_or(0);
        let should_publish = phase_changed
            || bytes == 0
            || (total_bytes > 0 && bytes >= total_bytes)
            || bytes.saturating_sub(last_bytes) >= 64 * 1024 * 1024
            || state
                .last_published_at
                .get(id)
                .is_none_or(|last| now.duration_since(*last) >= std::time::Duration::from_secs(1));
        if should_publish {
            state.last_published_bytes.insert(id.to_string(), bytes);
            state.last_published_at.insert(id.to_string(), now);
            Self::publish(&mut state, &self.sync_tx);
            // The run hears the stream at the stream's own publish rate.
            let run_progress = Self::run_progress(&mut state, id);
            drop(state);
            Self::report_run_progress(run_progress).await;
        }
    }

    /// Link an import to the job run it runs as, so its streams report to
    /// the run and the run's cancel reaches them.
    pub(crate) async fn attach_import_run(
        &self,
        import_id: &str,
        run_id: &str,
        job_runs: crate::JobRunTracker,
    ) {
        self.state.lock().await.import_runs.insert(
            import_id.to_string(),
            ImportRunLink {
                run_id: run_id.to_string(),
                job_runs,
                cancel_requested: false,
                settled_bytes: 0,
                settled_total_bytes: 0,
                last_phase: None,
            },
        );
    }

    /// Forget the import's run once it has ended, and give back the run's
    /// last progress, for the run's end to store.
    pub(crate) async fn detach_import_run(&self, import_id: &str) -> crate::JobRunProgress {
        let mut state = self.state.lock().await;
        let live = Self::live_import_bytes(&state, import_id);
        state
            .import_runs
            .remove(import_id)
            .map(|link| link.progress(live))
            .unwrap_or_default()
    }

    /// Bytes done and bytes in total of the import's streams still running.
    fn live_import_bytes(state: &ActiveImportStreamState, import_id: &str) -> (u64, u64) {
        state
            .streams
            .values()
            .filter(|entry| entry.stream.import_id == import_id)
            .fold((0u64, 0u64), |(done, total), entry| {
                (
                    done.saturating_add(entry.stream.bytes),
                    total.saturating_add(entry.stream.total_bytes),
                )
            })
    }

    /// Cancel an import from its run: every stream of the import at a point
    /// where it can stop is cancelled, as `request_cancel` cancels one, and
    /// every stream the import starts afterwards begins cancelled. Streams
    /// past their last stop point finish. Returns how many were cancelled.
    pub(crate) async fn cancel_import(&self, import_id: &str) -> usize {
        let mut state = self.state.lock().await;
        if let Some(link) = state.import_runs.get_mut(import_id) {
            link.cancel_requested = true;
        }
        let now = Utc::now();
        let mut cancelled = Vec::new();
        for entry in state.streams.values_mut() {
            if entry.stream.import_id == import_id && entry.stream.cancellable() {
                entry.stream.cancellation_requested = true;
                entry.stream.updated_at = now;
                cancelled.push(entry.cancellation.clone());
            }
        }
        if !cancelled.is_empty() {
            Self::publish(&mut state, &self.sync_tx);
        }
        drop(state);
        for cancellation in &cancelled {
            cancellation.cancel();
        }
        cancelled.len()
    }

    /// Close an import that runs without a job run, as an optical import's
    /// cancel does: its streams are cancelled as [`Self::cancel_import`]
    /// cancels them, and every stream it starts until
    /// [`Self::forget_closed_import`] begins cancelled.
    pub(crate) async fn close_import(&self, import_id: &str) -> usize {
        self.state
            .lock()
            .await
            .closed_imports
            .insert(import_id.to_string());
        self.cancel_import(import_id).await
    }

    /// Forget a closed import once nothing of it can start a stream.
    pub(crate) async fn forget_closed_import(&self, import_id: &str) {
        self.state.lock().await.closed_imports.remove(import_id);
    }

    /// The progress of the reporting stream's import run: bytes across all
    /// of the import's streams, in the phase of the stream that reported.
    fn run_progress(
        state: &mut ActiveImportStreamState,
        stream_id: &str,
    ) -> Option<ImportRunProgressUpdate> {
        let stream = &state.streams.get(stream_id)?.stream;
        let (import_id, phase) = (stream.import_id.clone(), stream.phase);
        if !state.import_runs.contains_key(&import_id) {
            return None;
        }
        let live = Self::live_import_bytes(state, &import_id);
        let link = state.import_runs.get_mut(&import_id)?;
        link.last_phase = Some(phase);
        Some((
            link.job_runs.clone(),
            link.run_id.clone(),
            link.progress(live),
        ))
    }

    async fn report_run_progress(update: Option<ImportRunProgressUpdate>) {
        if let Some((job_runs, run_id, progress)) = update {
            job_runs.set_progress(&run_id, progress).await;
        }
    }

    async fn remove(&self, id: &str) {
        let mut state = self.state.lock().await;
        let Some(entry) = state.streams.remove(id) else {
            return;
        };
        // An ended stream's bytes stay in its import run's progress.
        if let Some(link) = state.import_runs.get_mut(&entry.stream.import_id) {
            link.settled_bytes = link.settled_bytes.saturating_add(entry.stream.bytes);
            link.settled_total_bytes = link
                .settled_total_bytes
                .saturating_add(entry.stream.total_bytes);
        }
        state.last_published_bytes.remove(id);
        state.last_published_at.remove(id);
        Self::publish(&mut state, &self.sync_tx);
    }

    fn publish(
        state: &mut ActiveImportStreamState,
        sync_tx: &tokio::sync::watch::Sender<ActiveImportStreamSync>,
    ) {
        state.revision = state.revision.wrapping_add(1);
        sync_tx.send_replace(ActiveImportStreamSync {
            revision: state.revision,
            updated_at: Some(Utc::now()),
        });
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod active_import_stream_tracker_tests {
    use super::{ActiveImportStreamPhase, ActiveImportStreamTracker};
    use scryer_domain::MediaFacet;
    use std::path::Path;

    #[tokio::test]
    async fn tracks_real_operations_and_cancels_the_shared_execution_token() {
        let tracker = ActiveImportStreamTracker::default();
        let handle = tracker
            .register(
                "import-1",
                "library-1",
                MediaFacet::Movie,
                Path::new("/downloads/source.mkv"),
                Path::new("/library/destination.mkv"),
            )
            .await;

        let queued = tracker.snapshot().await;
        assert_eq!(queued.len(), 1);
        assert_eq!(queued[0].phase, ActiveImportStreamPhase::Queued);
        assert!(queued[0].cancellable());

        handle.mark_copying().await;
        let copying = tracker.snapshot().await;
        assert_eq!(copying[0].phase, ActiveImportStreamPhase::Copying);

        let cancellation = tracker
            .request_cancel(&copying[0].id)
            .await
            .expect("copying operation should be cancellable");
        assert!(cancellation.is_cancelled());
        assert!(handle.cancellation_token().is_cancelled());
        assert!(tracker.snapshot().await[0].cancellation_requested);

        handle.finish().await;
        assert!(tracker.snapshot().await.is_empty());
    }
}

#[derive(Clone)]
pub struct AppRuntimeImportState {
    pub(crate) execution_coordinator: ImportExecutionCoordinator,
    pub active_streams: ActiveImportStreamTracker,
    pub external_import_warmup_orchestrator: ExternalImportMonitorWarmupOrchestrator,
    pub external_import_apply_lock: Arc<tokio::sync::Mutex<()>>,
    pub(crate) source_import: Arc<crate::source_import::SourceImportRuntime>,
    pub(crate) rule_import: Arc<crate::rule_import::RuleImportRuntime>,
    pub external_import_source_chunk_cleanup_done: Arc<tokio::sync::Mutex<bool>>,
    /// Whether an import still keeps monitoring for a series without episodes;
    /// `None` until it is read, and after a kept entry was removed. It only
    /// saves reads: `true` with nothing kept costs one per hydrated series.
    pub(crate) kept_series_monitoring: Arc<tokio::sync::Mutex<Option<bool>>>,
    pub(crate) same_path_upgrade_guard_lock: Arc<tokio::sync::Mutex<()>>,
    pub(crate) archive_extractions_in_flight:
        crate::import::archive_extraction::ArchiveExtractionsInFlight,
    pub(crate) archive_workspace_upkeep: crate::import::archive_extraction::ArchiveWorkspaceUpkeep,
    /// The optical inspections a task of this process is running now, by id.
    pub(crate) optical_inspections: Arc<std::sync::Mutex<HashSet<String>>>,
    /// Ends the scan of an import's disc for MakeMKV's titles, by import.
    pub(crate) optical_title_scans:
        Arc<std::sync::Mutex<HashMap<String, tokio_util::sync::CancellationToken>>>,
    /// The menu fetches this process runs, by import.
    pub(crate) optical_menu_fetches: Arc<crate::optical::early_menu::MenuFetches>,
    /// Held while a read's scratch space is checked and reserved.
    pub(crate) optical_reservations: Arc<tokio::sync::Mutex<()>>,
    /// Each optical import's lock over its titles.
    pub(crate) optical_import_locks: Arc<crate::optical::ImportLocks>,
    /// The starts of optical imports that wait for their disc's scan.
    pub(crate) optical_starts_waiting: Arc<crate::optical::StartsWaiting>,
    /// The operator's key files as workers are told of them, read once and
    /// read again after each change; held while one is added or removed.
    pub(crate) optical_key_files:
        Arc<tokio::sync::Mutex<Option<Arc<Vec<scryer_transcode_link::keys::KeyFile>>>>>,
    /// Held through one key file upload, from its count check to its row, so
    /// uploads never stage more files than the count allows.
    pub(crate) optical_key_file_upload: Arc<tokio::sync::Mutex<()>>,
    /// Whether disc import is on and the workers Scryer reads no disc on,
    /// as key file fetches check them: read once and read again after
    /// each change of the optical settings; held while one is stored.
    pub(crate) optical_key_access:
        Arc<tokio::sync::Mutex<Option<Arc<crate::optical::settings::OpticalKeyAccess>>>>,
    /// The operator's MakeMKV registration key as workers are handed it:
    /// read once and read again after each change; held while one is stored.
    pub(crate) optical_makemkv_key:
        Arc<tokio::sync::Mutex<crate::optical::makemkv_key::KeptMakeMkvKey>>,
    /// Optical previews waiting or running, and the kept menus' indexes.
    pub(crate) optical_previews: Arc<crate::optical::previews::OpticalPreviews>,
}

#[derive(Clone)]
pub struct AppRuntimeLibraryState {
    pub library_scan_tracker: LibraryScanTracker,
    pub library_scan_cancellation_tokens:
        Arc<Mutex<HashMap<String, tokio_util::sync::CancellationToken>>>,
    pub library_scan_title_walk_limit: Arc<Semaphore>,
    pub library_scan_analysis_limit: Arc<Semaphore>,
    pub(crate) media_analysis_refresh_lock: Arc<tokio::sync::Mutex<()>>,
    /// In-process fast path for the location ownership guard (FR-084, D7).
    pub location_ownership: crate::location::ownership_guard::LocationOwnershipRegistry,
    /// Which location operations have a runner alive in this process, so a
    /// resume can never start a second one over live checkpoints (FR-033).
    pub location_runners: crate::location::ownership_guard::LocationRunnerRegistry,
    /// Composed discovery section lists for paging past the first page.
    pub(crate) discovery_section_cache: Arc<crate::discovery::DiscoverySectionCache>,
    /// The gateway's latest answers for opened discovery titles.
    pub(crate) discovery_title_panel_cache: Arc<crate::discovery::DiscoveryTitlePanelCache>,
    /// Previewed root-move plans a confirmation may reuse instead of walking
    /// every title folder again.
    pub(crate) location_plan_cache: Arc<
        crate::location::plan_cache::LocationPlanCache<
            crate::location::operations::CachedRootMovePlan,
        >,
    >,
}

#[derive(Clone)]
pub struct AppRuntimeJobState {
    pub(crate) score_refresh: Arc<crate::quality::evaluations::ScoreRefreshRuntime>,
    pub job_run_tracker: JobRunTracker,
    /// The loops that run for the life of the process, in memory.
    pub service_tracker: crate::ServiceTracker,
    pub(crate) full_hash_start_lock: Arc<tokio::sync::Mutex<()>>,
    pub(crate) full_hash_execution_lock: Arc<tokio::sync::Mutex<()>>,
    /// Image maintenance queues FIFO; hash backfill only tries immediate admission.
    pub(crate) background_disk_maintenance: Arc<tokio::sync::Mutex<()>>,
    pub(crate) full_hash_shutdown: tokio_util::sync::CancellationToken,
    /// Bumped whenever a library's full-hash backfill setting changes, so a
    /// run in progress drops the page it holds and asks the queue again.
    pub(crate) full_hash_library_generation: Arc<std::sync::atomic::AtomicU64>,
    pub discovery_sync_wake: Arc<tokio::sync::Notify>,
    pub backup_execution_guards: BackupExecutionGuardTable,
    pub interactive_operation_guards: InteractiveOperationGuardTable,
    pub title_deletion_lock: Arc<tokio::sync::Mutex<()>>,
    /// Serializes destructive whole-system maintenance such as restore and
    /// application upgrades for the lifetime of the operation.
    pub system_maintenance_lock: Arc<tokio::sync::Mutex<()>>,
    pub restore: Arc<crate::RestoreCoordinator>,
    /// The executable host installs this callback once it has assembled its
    /// restart controller.
    pub application_upgrade_restart:
        Arc<std::sync::RwLock<Option<crate::application_upgrade::ApplicationUpgradeRestartHandle>>>,
    /// Overrides the staged-bundle signature check for a macOS application
    /// bundle upgrade. Only the promotion tests set this; a shipped build
    /// leaves it empty and runs the real `codesign`.
    #[cfg(not(windows))]
    pub application_upgrade_bundle_signature_check:
        Arc<std::sync::RwLock<Option<application_updater::macos_bundle::BundleSignatureCheck>>>,
    /// Single-flight guard for the interactive acquisition-search job — mirrors `title_deletion_lock`.
    pub acquisition_search_lock: Arc<tokio::sync::Mutex<()>>,
    /// Serializes the same-item check and run start of single-item
    /// acquisition searches, so one item is never searched twice at once.
    pub(crate) acquisition_search_start_lock: Arc<tokio::sync::Mutex<()>>,
    /// In-memory schedule of enabled scheduled scripts; the jobs query reads
    /// each script's next run from it.
    pub custom_job_scheduler: crate::scripts::scheduler::CustomJobScheduler,
    /// Serializes the overlap check and run start for scheduled scripts.
    pub(crate) custom_job_start_lock: Arc<tokio::sync::Mutex<()>>,
    /// When this process started. A lifecycle execution lease last
    /// touched before it belongs to a worker that no longer exists.
    pub(crate) process_started_at: chrono::DateTime<chrono::Utc>,
    /// Cancelled at shutdown; every running script (scheduled, manual or
    /// post-import) is asked to exit and then killed when it fires.
    pub(crate) script_shutdown: tokio_util::sync::CancellationToken,
    /// Every script run in flight, so shutdown can wait for them to end.
    pub(crate) script_runs: tokio_util::task::TaskTracker,
}

#[derive(Clone)]
pub struct AppRuntimeHealthState {
    pub results: Arc<tokio::sync::RwLock<Vec<HealthCheckResult>>>,
    /// The canonical free-space owner: every capacity figure Scryer reads
    /// comes through it. Request rules read its cache and never call a share
    /// while the requester waits.
    pub(crate) storage_capacity: crate::disk::capacity::StorageCapacity,
}

#[derive(Clone)]
pub struct AppRuntimePluginState {
    pub(crate) settings_write_lock: Arc<tokio::sync::Mutex<()>>,
    pub plugin_operation_guards: PluginOperationGuardTable,
    pub plugin_install_orchestrator: PluginInstallOrchestrator,
    pub(crate) compatibility_blockers:
        Arc<tokio::sync::RwLock<HashMap<String, crate::PluginBlocker>>>,
    pub(crate) dynamic_config_fields_cache:
        Arc<crate::integration::dynamic_config_fields::DynamicConfigFieldsCache>,
    /// Subtitle provider configs whose circuit opened in the last subtitle
    /// search cycle. The next cycle gives each one a single try: a failure
    /// opens it again at once, a success clears it. In memory on purpose; a
    /// restart simply gives every provider a fresh start.
    pub(crate) subtitle_providers_on_probation: Arc<std::sync::Mutex<HashSet<String>>>,
    /// Rung when titles are marked for the stored missing-subtitle list to be
    /// worked out again, or a rebuild of it is asked for.
    pub(crate) subtitle_missing_wake: Arc<tokio::sync::Notify>,
    /// Rung when a missing row is written that OCR is to serve now.
    pub(crate) subtitle_ocr_wake: Arc<tokio::sync::Notify>,
    /// One subtitle generation at a time across the whole process: the
    /// manual action, the immediate lane and the nightly run share it.
    pub(crate) subtitle_generation_permit: Arc<tokio::sync::Semaphore>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RuntimePerformanceClass {
    Slow,
    Fast,
}

impl std::fmt::Display for RuntimePerformanceClass {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Slow => f.write_str("slow"),
            Self::Fast => f.write_str("fast"),
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RuntimePerformanceSnapshot {
    pub cpu_class: RuntimePerformanceClass,
    pub config_io_class: RuntimePerformanceClass,
    pub cpu_probe_elapsed_ms: Option<u64>,
    pub config_io_probe_elapsed_ms: Option<u64>,
}

impl RuntimePerformanceSnapshot {
    pub fn slow() -> Self {
        Self {
            cpu_class: RuntimePerformanceClass::Slow,
            config_io_class: RuntimePerformanceClass::Slow,
            cpu_probe_elapsed_ms: None,
            config_io_probe_elapsed_ms: None,
        }
    }
}

#[derive(Clone)]
pub struct AppRuntimeEnvironmentState {
    pub build_lane: BinaryLane,
    pub build_class: BinaryClass,
    pub(crate) supported_plugin_required_features: Arc<HashSet<String>>,
    pub(crate) config_dir: Arc<PathBuf>,
    pub(crate) performance_snapshot: Arc<OnceCell<RuntimePerformanceSnapshot>>,
    fixed_now: Arc<std::sync::RwLock<Option<DateTime<Utc>>>>,
    /// The host turned transcoding off with `SCRYER_DISABLE_TRANSCODING`,
    /// read once at startup. Nothing saved overrides it.
    pub(crate) transcoding_disabled_by_environment: bool,
}

impl AppRuntimeEnvironmentState {
    pub fn new<I, S>(
        build_lane: BinaryLane,
        config_dir: impl Into<PathBuf>,
        supported_plugin_required_features: I,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            build_lane,
            build_class: build_lane.binary_class(),
            supported_plugin_required_features: normalize_supported_plugin_required_features(
                supported_plugin_required_features,
            ),
            config_dir: Arc::new(config_dir.into()),
            performance_snapshot: Arc::new(OnceCell::new()),
            fixed_now: Arc::new(std::sync::RwLock::new(None)),
            transcoding_disabled_by_environment: false,
        }
    }

    pub(crate) fn now(&self) -> DateTime<Utc> {
        self.fixed_now
            .read()
            .ok()
            .and_then(|guard| *guard)
            .unwrap_or_else(Utc::now)
    }

    pub fn set_fixed_now_for_tests(&self, now: Option<DateTime<Utc>>) {
        if let Ok(mut guard) = self.fixed_now.write() {
            *guard = now;
        }
    }
}

pub(super) fn normalize_supported_plugin_required_features<I, S>(
    features: I,
) -> Arc<HashSet<String>>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
{
    Arc::new(
        features
            .into_iter()
            .map(Into::into)
            .map(|feature| feature.trim().to_ascii_lowercase())
            .filter(|feature| !feature.is_empty())
            .collect::<HashSet<_>>(),
    )
}

#[derive(Clone)]
pub struct AppRuntimeIntegrationState {
    pub(crate) routing_settings_write_lock: Arc<tokio::sync::Mutex<()>>,
    pub managed_indexer_sync_lock: Arc<tokio::sync::Mutex<()>>,
    /// Managed children whose caps a pass asked for and did not get, so the
    /// next passes wait before asking again. In memory on purpose: a restart
    /// simply asks once more.
    pub(crate) managed_caps_unanswered:
        Arc<crate::integration::indexer_caps_cache::UnansweredCapsRequests>,
    pub(crate) navigation_badge_facts: NavigationBadgeFactsCache,
    /// The lifecycle executor's playback picture, kept for one pass.
    pub(crate) lifecycle_playback: crate::lifecycle_rules::LifecyclePlaybackCache,
    /// How far linked users are seen playing each series now. In memory only.
    pub(crate) lifecycle_live_reach: crate::lifecycle_rules::live_reach::LifecycleLiveReach,
    /// The enabled rules that read watch progress, for the playback watcher.
    pub(crate) lifecycle_progress_rules:
        crate::lifecycle_rules::playback_watch::LifecycleProgressRuleCache,
    /// The rule and title evaluations the playback watcher still owes.
    pub(crate) lifecycle_playback_pending:
        crate::lifecycle_rules::playback_watch::LifecyclePlaybackPending,
}

/// The unfiltered facts behind the navigation badges.
///
/// The badge query is polled every 30 seconds by every open tab, and answering
/// it from the durable stores put five reads (three of them unbounded) on that
/// path. These are the same facts, counted off that path and filtered per actor
/// in memory: counts are kept per library so an actor still sees only the
/// libraries they hold the permission on.
///
/// Split in two because the halves move at different rates. The attention list
/// follows the download queue and is recounted from the in-memory read model
/// whenever a snapshot lands; the durable half costs store reads and is
/// recounted on the refresh interval only, so a busy queue cannot turn every
/// progress tick into an archive scan.
#[derive(Clone, Debug, Default)]
pub(crate) struct NavigationBadgeFacts {
    pub(crate) durable: Arc<NavigationBadgeDurableFacts>,
    /// One entry per download-import row needing attention: the library its
    /// title belongs to, or `None` for a row with no title an operator can be
    /// scoped by (operational history).
    pub(crate) import_attention: Vec<Option<String>>,
}

/// The half of the badge facts that only a store can answer.
///
/// Each field is refreshed independently: a section whose read fails keeps the
/// value it last had rather than blanking the badge or holding up the sections
/// that did answer.
#[derive(Clone, Debug, Default)]
pub(crate) struct NavigationBadgeDurableFacts {
    /// The libraries a permission check may resolve against, in catalog order
    /// — the same candidate list `authorized_library_ids` builds, including its
    /// stand-in defaults for an install with no library rows yet.
    pub(crate) candidate_library_ids: Vec<String>,
    /// Pending imports that need an operator, per library.
    pub(crate) pending_imports: HashMap<String, crate::types::PendingImportCounts>,
    /// Pending media requests per library.
    pub(crate) media_requests: HashMap<String, crate::types::MediaRequestCounts>,
    pub(crate) plugin_update_count: i64,
    pub(crate) plugin_blocked_count: i64,
}

#[derive(Clone, Default)]
pub(crate) struct NavigationBadgeFactsCache {
    pub(crate) current: Arc<tokio::sync::RwLock<Option<Arc<NavigationBadgeFacts>>>>,
    pub(crate) build_lock: Arc<tokio::sync::Mutex<()>>,
    /// Which durable sections are mid-failure, so a store that stays down is
    /// logged once per streak instead of once per refresh.
    pub(crate) failing_sections:
        Arc<tokio::sync::Mutex<HashSet<crate::services::NavigationBadgeSection>>>,
    /// Bumped by every library or root change that recounts the library
    /// sections itself, so a refresh that counted before the change cannot
    /// publish its older numbers over the newer ones.
    pub(crate) library_sections_generation: Arc<std::sync::atomic::AtomicU64>,
}

/// The independently refreshed sections of the durable badge facts.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum NavigationBadgeSection {
    Libraries,
    PendingImports,
    MediaRequests,
    Plugins,
}

impl NavigationBadgeSection {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Libraries => "libraries",
            Self::PendingImports => "pending imports",
            Self::MediaRequests => "media requests",
            Self::Plugins => "plugins",
        }
    }
}

#[derive(Clone)]
pub struct AppRuntimeSecurityState {
    pub(crate) default_admin_disabled: Arc<std::sync::atomic::AtomicBool>,
    pub(super) recovery_admin_login_enabled: Arc<std::sync::atomic::AtomicBool>,
    pub(crate) trusted_proxies: crate::rate_limit_proxy_policy::TrustedProxyRuntime,
    pub(crate) public_url: crate::public_url::PublicUrlRuntime,
    pub(crate) local_trust: crate::local_trust::LocalTrustRuntime,
    pub(crate) service_settings_lock: Arc<tokio::sync::Mutex<()>>,
    pub(crate) connection_revocation: crate::identity::ConnectionRevocation,
    pub(crate) oidc: crate::identity::oidc::OidcRuntime,
}

#[derive(Clone)]
pub struct AppRuntimeState {
    pub environment: AppRuntimeEnvironmentState,
    pub security: AppRuntimeSecurityState,
    pub events: AppRuntimeEventState,
    pub catalog: AppRuntimeCatalogState,
    pub acquisition: AppRuntimeAcquisitionState,
    pub imports: AppRuntimeImportState,
    pub library: AppRuntimeLibraryState,
    pub jobs: AppRuntimeJobState,
    pub health: AppRuntimeHealthState,
    pub plugins: AppRuntimePluginState,
    pub integrations: AppRuntimeIntegrationState,
}

impl AppRuntimeState {
    pub fn new<I, S>(
        build_lane: BinaryLane,
        config_dir: impl Into<PathBuf>,
        supported_plugin_required_features: I,
    ) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        let (domain_event_tx, _domain_event_rx) = broadcast::channel(256);
        // Match the main domain-event buffer so short notification bursts can queue wake hints
        // while the dispatcher catches up from persisted offsets.
        let (notification_event_tx, _notification_event_rx) = broadcast::channel(256);
        let (import_history_tx, _) = broadcast::channel::<()>(16);
        let (indexers_changed_tx, _) = broadcast::channel::<()>(16);
        let (provider_catalog_changed_tx, _) = broadcast::channel::<Vec<ProviderCatalogFamily>>(16);
        let (settings_changed_tx, _) = broadcast::channel::<Vec<String>>(16);
        let (optical_import_changed_tx, _) =
            broadcast::channel::<crate::optical::OpticalImportChanged>(64);

        Self {
            environment: AppRuntimeEnvironmentState::new(
                build_lane,
                config_dir,
                supported_plugin_required_features,
            ),
            security: AppRuntimeSecurityState {
                default_admin_disabled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                recovery_admin_login_enabled: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                trusted_proxies: Default::default(),
                public_url: Default::default(),
                local_trust: Default::default(),
                service_settings_lock: Default::default(),
                connection_revocation: Default::default(),
                oidc: Default::default(),
            },
            events: AppRuntimeEventState {
                domain_event_broadcast: domain_event_tx,
                notification_event_broadcast: notification_event_tx,
                import_history_broadcast: import_history_tx,
                indexers_changed_broadcast: indexers_changed_tx,
                provider_catalog_changed_broadcast: provider_catalog_changed_tx,
                settings_changed_broadcast: settings_changed_tx,
                optical_import_changed_broadcast: optical_import_changed_tx,
            },
            catalog: AppRuntimeCatalogState {
                quality_profile_reference_lock: Arc::new(tokio::sync::Mutex::new(())),
                catalog_generation: Arc::new(std::sync::atomic::AtomicU64::new(0)),
                discovery_affinity_cache: Default::default(),
                poster_wake: Arc::new(tokio::sync::Notify::new()),
                fanart_wake: Arc::new(tokio::sync::Notify::new()),
                title_hydration_wake: Arc::new(tokio::sync::Notify::new()),
                title_hydration_locks: TitleHydrationLocks::default(),
                title_artwork_gone_reports: Default::default(),
                title_recommendation_refresh_queue: Arc::new(tokio::sync::Mutex::new(
                    crate::catalog_workflow::TitleRecommendationRefreshQueue::default(),
                )),
                title_recommendation_refresh_wake: Arc::new(tokio::sync::Notify::new()),
                artwork_job_start_lock: Arc::new(tokio::sync::Mutex::new(())),
                artwork_shutdown: tokio_util::sync::CancellationToken::new(),
                artwork_job_state: Arc::new(tokio::sync::RwLock::new(
                    crate::catalog::title_images::ArtworkJobState::Waiting(
                        crate::JobWaitReason::NightlyWindow,
                    ),
                )),
                title_image_maintenance_lock: Arc::new(tokio::sync::RwLock::new(())),
                title_image_cache_clear_scheduled: Arc::new(std::sync::atomic::AtomicBool::new(
                    false,
                )),
                #[cfg(test)]
                title_hydration_scan_yields: Arc::new(std::sync::atomic::AtomicUsize::new(0)),
            },
            acquisition: AppRuntimeAcquisitionState {
                titles_in_deletion: Arc::default(),
                acquisition_wake: Arc::new(tokio::sync::Notify::new()),
                parked_announcement_wake: Arc::new(tokio::sync::Notify::new()),
                download_delete_wake: Arc::new(tokio::sync::Notify::new()),
                scope_reopened_since_walk: Arc::new(std::sync::atomic::AtomicBool::new(false)),
                process_started_at: chrono::Utc::now(),
                download_submission_guards: DownloadSubmissionGuardTable::default(),
                download_failure_guards: DownloadFailureGuardTable::default(),
                title_walk_locks: AcquisitionTitleWalkLocks::default(),
                walk_priority: AcquisitionWalkPriority::default(),
                scan_blocked_facet_streaks: Arc::default(),
                interrupted_walk_scope_keys: Arc::default(),
                release_candidate_passwords: Arc::new(std::sync::Mutex::new(HashMap::new())),
                release_candidate_listings: Arc::new(std::sync::Mutex::new(
                    ReleaseCandidateListingTickets::default(),
                )),
                rss_seen_guids: Arc::default(),
                rss_unprocessed_titles: Arc::default(),
                rss_unknown_age_last_warned_at: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
                tracked_download_handle: None,
                tracked_download_snapshot: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
                download_queue_snapshot: DownloadQueueSnapshotCache::default(),
                download_queue_read_model: DownloadQueueReadModelCache::default(),
                wanted_projection_generation: Arc::new(std::sync::atomic::AtomicU64::new(1)),
                download_registry_generation: Arc::new(std::sync::atomic::AtomicU64::new(1)),
                download_enrichment: Arc::default(),
                download_observation_resolutions: Arc::new(tokio::sync::Mutex::new(
                    Default::default(),
                )),
                warned_download_identity_conflicts: Arc::new(tokio::sync::Mutex::new(
                    Default::default(),
                )),
                wanted_projection_cache: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
                wanted_projection_build_lock: Arc::new(tokio::sync::Mutex::new(())),
                cutoff_unmet_items_cache: Arc::new(tokio::sync::RwLock::new(None)),
                download_client_category_admission: DownloadClientCategorySnapshotStore::default(),
                interactive_release_searches: Arc::new(Mutex::new(HashMap::new())),
                raw_search_budget: Arc::default(),
                landed_bar_memo: Arc::default(),
                target_cache: Arc::default(),
                added_profile_keys: Arc::default(),
                walk_intensity: Arc::new(std::sync::atomic::AtomicU8::new(
                    crate::acquisition::walk_intensity::AcquisitionWalkIntensity::default()
                        .to_index(),
                )),
            },
            imports: AppRuntimeImportState {
                execution_coordinator: ImportExecutionCoordinator::default(),
                active_streams: ActiveImportStreamTracker::default(),
                external_import_warmup_orchestrator:
                    ExternalImportMonitorWarmupOrchestrator::default(),
                external_import_apply_lock: Arc::new(tokio::sync::Mutex::new(())),
                source_import: Default::default(),
                rule_import: Default::default(),
                external_import_source_chunk_cleanup_done: Arc::new(tokio::sync::Mutex::new(false)),
                kept_series_monitoring: Arc::default(),
                same_path_upgrade_guard_lock: Arc::new(tokio::sync::Mutex::new(())),
                archive_extractions_in_flight: Default::default(),
                archive_workspace_upkeep: Default::default(),
                optical_inspections: Default::default(),
                optical_title_scans: Default::default(),
                optical_menu_fetches: Arc::default(),
                optical_reservations: Default::default(),
                optical_import_locks: Default::default(),
                optical_starts_waiting: Default::default(),
                optical_key_files: Default::default(),
                optical_key_file_upload: Default::default(),
                optical_key_access: Default::default(),
                optical_makemkv_key: Default::default(),
                optical_previews: Default::default(),
            },
            library: AppRuntimeLibraryState {
                library_scan_tracker: LibraryScanTracker::new(),
                library_scan_cancellation_tokens: Arc::new(Mutex::new(HashMap::new())),
                library_scan_title_walk_limit: Arc::new(Semaphore::new(
                    LIBRARY_SCAN_GLOBAL_TITLE_WALK_CONCURRENCY,
                )),
                library_scan_analysis_limit: Arc::new(Semaphore::new(
                    GLOBAL_LIBRARY_SCAN_ANALYSIS_CONCURRENCY,
                )),
                media_analysis_refresh_lock: Arc::new(tokio::sync::Mutex::new(())),
                location_ownership:
                    crate::location::ownership_guard::LocationOwnershipRegistry::new(),
                location_runners: crate::location::ownership_guard::LocationRunnerRegistry::new(),
                discovery_section_cache: Arc::default(),
                discovery_title_panel_cache: Arc::default(),
                location_plan_cache: Arc::default(),
            },
            jobs: AppRuntimeJobState {
                job_run_tracker: JobRunTracker::new(),
                service_tracker: crate::ServiceTracker::new(),
                full_hash_start_lock: Arc::new(tokio::sync::Mutex::new(())),
                full_hash_execution_lock: Arc::new(tokio::sync::Mutex::new(())),
                background_disk_maintenance: Arc::new(tokio::sync::Mutex::new(())),
                full_hash_shutdown: tokio_util::sync::CancellationToken::new(),
                full_hash_library_generation: Arc::default(),
                discovery_sync_wake: Arc::new(tokio::sync::Notify::new()),
                backup_execution_guards: BackupExecutionGuardTable::default(),
                interactive_operation_guards: InteractiveOperationGuardTable::default(),
                title_deletion_lock: Arc::new(tokio::sync::Mutex::new(())),
                system_maintenance_lock: Arc::new(tokio::sync::Mutex::new(())),
                restore: Arc::new(crate::RestoreCoordinator::default()),
                application_upgrade_restart: Arc::new(std::sync::RwLock::new(None)),
                #[cfg(not(windows))]
                application_upgrade_bundle_signature_check: Arc::new(std::sync::RwLock::new(None)),
                acquisition_search_lock: Arc::new(tokio::sync::Mutex::new(())),
                acquisition_search_start_lock: Arc::new(tokio::sync::Mutex::new(())),
                score_refresh: Arc::new(crate::quality::evaluations::ScoreRefreshRuntime::default()),
                custom_job_scheduler: crate::scripts::scheduler::CustomJobScheduler::default(),
                custom_job_start_lock: Arc::new(tokio::sync::Mutex::new(())),
                process_started_at: chrono::Utc::now(),
                script_shutdown: tokio_util::sync::CancellationToken::new(),
                script_runs: tokio_util::task::TaskTracker::new(),
            },
            health: AppRuntimeHealthState {
                results: Arc::new(tokio::sync::RwLock::new(Vec::new())),
                storage_capacity: crate::disk::capacity::StorageCapacity::process(),
            },
            plugins: AppRuntimePluginState {
                settings_write_lock: Arc::new(tokio::sync::Mutex::new(())),
                plugin_operation_guards: PluginOperationGuardTable::default(),
                plugin_install_orchestrator: PluginInstallOrchestrator::default(),
                compatibility_blockers: Arc::new(tokio::sync::RwLock::new(HashMap::new())),
                dynamic_config_fields_cache: Arc::default(),
                subtitle_providers_on_probation: Arc::default(),
                subtitle_missing_wake: Arc::default(),
                subtitle_ocr_wake: Arc::default(),
                subtitle_generation_permit: Arc::new(tokio::sync::Semaphore::new(1)),
            },
            integrations: AppRuntimeIntegrationState {
                routing_settings_write_lock: Default::default(),
                managed_indexer_sync_lock: Arc::new(tokio::sync::Mutex::new(())),
                managed_caps_unanswered: Arc::default(),
                navigation_badge_facts: NavigationBadgeFactsCache::default(),
                lifecycle_playback: Default::default(),
                lifecycle_live_reach: Default::default(),
                lifecycle_progress_rules: Default::default(),
                lifecycle_playback_pending: Default::default(),
            },
        }
    }
}

impl Default for AppRuntimeState {
    fn default() -> Self {
        Self::new(
            BinaryLane::Portable,
            PathBuf::from("."),
            Vec::<String>::new(),
        )
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod system_maintenance_coordinator_tests {
    use super::AppRuntimeState;

    #[tokio::test]
    async fn upgrade_and_restore_share_one_nonblocking_maintenance_guard() {
        let runtime = AppRuntimeState::default();
        let upgrade_guard = runtime
            .jobs
            .system_maintenance_lock
            .clone()
            .try_lock_owned()
            .expect("upgrade should acquire idle coordinator");
        assert!(
            runtime
                .jobs
                .system_maintenance_lock
                .clone()
                .try_lock_owned()
                .is_err(),
            "restore must be rejected while an upgrade owns maintenance"
        );
        drop(upgrade_guard);
        let restore_guard = runtime
            .jobs
            .system_maintenance_lock
            .clone()
            .try_lock_owned()
            .expect("restore should acquire after upgrade releases coordinator");
        assert!(
            runtime
                .jobs
                .system_maintenance_lock
                .clone()
                .try_lock_owned()
                .is_err(),
            "upgrade must be rejected while a restore owns maintenance"
        );
        drop(restore_guard);
    }
}
