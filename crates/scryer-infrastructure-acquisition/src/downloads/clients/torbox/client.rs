//! The `torbox` download client: TorBox fetches the torrent or NZB, and
//! Scryer then downloads the finished files itself.
//!
//! A job passes through three phases. **Submit** records the intent, sends
//! the create, and records the TorBox id from the answer. **Remote** waits
//! for TorBox to hold the whole item, read by one poller per configuration
//! with one list call per item family per tick. **Fetch** plans the item's
//! video and subtitle files as a linked job on Scryer's own HTTP engine,
//! whose link source asks TorBox for a fresh signed link per transfer.
//!
//! Every phase reports the job under one stable id minted at submit. The
//! durable record ([`super::records`]) maps that id to the TorBox item and to
//! the engine job, and it is what lets a restart pick up any phase.
//!
//! Removal deletes exactly the TorBox item this client created, by the id
//! it recorded, and drops the engine job. Removal deletes no local file;
//! the files the engine wrote stay where they are.
//!
//! After the download directory changes, the old directory keeps only what
//! Scryer did not make there and the payloads of finished jobs still held.
//! The old records file, the old engine's queue and progress entries for
//! the carried jobs, and the `.part` files of jobs fetched again in the new
//! directory are removed by exact path, regular files only, and folders only
//! when they are empty afterwards.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use scryer_application::reason_codes::CarriedReason;
use scryer_application::{
    AppError, AppResult, ArtifactBytes, ClientJobLocator, DownloadClient, DownloadClientAddRequest,
    DownloadClientObservation, DownloadGrabResult, ResolvedDownloadArtifact,
    torbox_refusal::TorboxRefusal,
};
use scryer_domain::{
    ClientJobProtocol, CompletedDownload, DownloadClientConfig, DownloadQueueItem,
    DownloadQueueState, DownloadSeedingSnapshot, ProxyConfig,
};
use tokio::sync::{Notify, OnceCell, watch};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tracing::{debug, info, warn};

use super::api::{
    LIST_PAGE_SIZE, MAX_LIST_PAGES, TorboxApi, TorboxCreated, TorboxDownloadTarget, TorboxError,
    TorboxItem, TorboxItemKind, TorboxListQuery, TorboxListing, TorboxSeedPreference,
    TorboxTorrentCreate, TorboxTorrentSource, TorboxUsenetCreate, TorboxUsenetSource,
};
use super::budget::{TorboxBudgetLane, TorboxHourlyBudget, TorboxReservation};
use super::fetch::{self, FetchRefusal};
use super::records::{TorboxJobPhase, TorboxJobRecord, TorboxRecordStore};
use super::state::TorboxRemoteState;
use crate::downloads::clients::http::owned::{
    CONNECTIONS_PER_LINK, HttpClientSettings, HttpEngine, HttpJob, HttpJobState, HttpQueueDocument,
    HttpStateStore, LinkOutcome, LinkRequest, LinkSource, LinkedJobRequest, LiveSnapshot,
    MAX_RETAINED_FINISHED_JOBS, ResolvedLink, STATE_DIR_NAME, check_download_dir,
    completed_download_for, egress_for, egress_key, queue_item_for, remove_empty_dir,
    remove_job_partials, remove_regular_file, unused_job_folder,
};
use crate::downloads::clients::{
    MAX_NZB_BYTES, parse_download_client_config_json, read_config_bool, read_config_string,
};
use crate::error_reasons::HttpDownloadReason;

pub(crate) const CLIENT_TYPE: &str = "torbox";

/// How often the poller reads TorBox while a job waits on it.
pub(crate) const DEFAULT_POLL_INTERVAL: Duration = Duration::from_secs(15);
/// How often the poller reads TorBox while the only thing left to learn is
/// whether a finished torrent is still seeding.
pub(crate) const DEFAULT_SEED_POLL_INTERVAL: Duration = Duration::from_secs(5 * 60);
/// How long a create whose answer was lost may stay unmatched before the
/// job is failed as missing.
const SUBMIT_GRACE: chrono::Duration = chrono::Duration::minutes(2);
/// Single-item reads one poll makes at most for jobs the list did not
/// show. The rest are read on later ticks, in turn.
pub(crate) const MAX_ITEM_READS_PER_TICK: usize = 4;
/// Deletes of removed jobs' items one poll sends at most. The rest go on
/// later ticks, in turn.
pub(crate) const MAX_DELETES_PER_TICK: usize = 4;
/// Times in a row a finished job's fetch may fail to start for a reason no
/// error names before the job is failed. Failures that name a passing
/// condition (an unreachable directory, a full or stopping engine) are not
/// counted.
pub(crate) const MAX_FETCH_START_ATTEMPTS: u32 = 20;

/// The parsed `torbox` client configuration.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct TorboxSettings {
    token: String,
    pub http: HttpClientSettings,
    pub cached_only: bool,
}

impl std::fmt::Debug for TorboxSettings {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TorboxSettings")
            .field("token", &"<redacted>")
            .field("http", &self.http)
            .field("cached_only", &self.cached_only)
            .finish()
    }
}

impl TorboxSettings {
    pub(crate) fn from_config_json(raw: &str) -> AppResult<Self> {
        let config = parse_download_client_config_json(raw)?;
        let token =
            read_config_string(&config, &["api_key", "apiKey", "apikey"]).ok_or_else(|| {
                AppError::validation_refused(
                    TorboxRefusal::TokenRequired,
                    "the TorBox client needs a TorBox API token",
                )
            })?;
        Ok(Self {
            token,
            http: HttpClientSettings::from_config_json(raw)?,
            cached_only: read_config_bool(&config, &["cached_only", "cachedOnly"], false),
        })
    }

    pub(crate) fn token(&self) -> &str {
        &self.token
    }
}

// ---------------------------------------------------------------------------
// registry

static RUNTIMES: LazyLock<std::sync::Mutex<HashMap<String, Arc<TorboxRuntime>>>> =
    LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// The tasks of runtimes whose configuration was deleted, changed type or
/// moved its download directory, kept until they stop so a successor waits
/// for them before it reads what they wrote.
static RETIRED: LazyLock<std::sync::Mutex<HashMap<String, TaskTracker>>> =
    LazyLock::new(|| std::sync::Mutex::new(HashMap::new()));

/// Stop and drop the runtime of a configuration that was deleted or is no
/// longer a TorBox client. Its records, queue and files stay on disk.
pub(crate) fn forget_runtime(config_id: &str) {
    let forgotten = RUNTIMES
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .remove(config_id);
    let Some(runtime) = forgotten else {
        return;
    };
    runtime.begin_shutdown();
    info!(
        client_id = config_id,
        "TorBox client stopped for a removed configuration"
    );
    let mut retired = RETIRED.lock().unwrap_or_else(|p| p.into_inner());
    retired.retain(|_, tasks| !(tasks.is_closed() && tasks.is_empty()));
    retired.insert(config_id.to_string(), runtime.all_tasks());
}

/// Bring a running runtime in line with a saved configuration.
pub(crate) fn apply_saved_config(config: &DownloadClientConfig) {
    if !config.client_type.eq_ignore_ascii_case(CLIENT_TYPE) {
        forget_runtime(&config.id);
        return;
    }
    let runtime = RUNTIMES
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(&config.id)
        .cloned();
    if let Some(runtime) = runtime {
        runtime.set_enabled(config.is_enabled);
    }
}

/// The runtime for a configuration, created on first use. A changed
/// download directory replaces it; everything else applies in place.
fn runtime_for(
    config_id: &str,
    settings: &TorboxSettings,
    proxy_config: Option<&ProxyConfig>,
    http_client: reqwest::Client,
) -> AppResult<Arc<TorboxRuntime>> {
    let key = egress_key(proxy_config)?;
    let api = TorboxApi::new(http_client, settings.token());
    let current = RUNTIMES
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .get(config_id)
        .filter(|runtime| runtime.download_dir == settings.http.download_dir)
        .cloned();
    if let Some(runtime) = current {
        runtime.reconfigure(api, settings);
        if !runtime.engine.has_egress_key(&key) {
            runtime.engine.set_egress(egress_for(proxy_config)?, key);
        }
        return Ok(runtime);
    }
    let egress = egress_for(proxy_config)?;
    let mut runtimes = RUNTIMES.lock().unwrap_or_else(|p| p.into_inner());
    if let Some(runtime) = runtimes.get(config_id)
        && runtime.download_dir == settings.http.download_dir
    {
        runtime.reconfigure(api, settings);
        runtime.engine.set_egress(egress, key);
        return Ok(Arc::clone(runtime));
    }
    // A moved download directory takes the jobs with it: the successor reads
    // the predecessor's records once and keeps them at the new location.
    let mut carry_records_from = None;
    let predecessor = match runtimes.remove(config_id) {
        Some(predecessor) => {
            predecessor.begin_shutdown();
            carry_records_from = Some(predecessor.download_dir.clone());
            Some(predecessor.all_tasks())
        }
        None => RETIRED
            .lock()
            .unwrap_or_else(|p| p.into_inner())
            .remove(config_id),
    };
    let runtime = TorboxRuntime::new(
        RuntimeParts {
            client_id: config_id.to_string(),
            settings: settings.clone(),
            api,
            egress,
            egress_key: key,
            predecessor,
            carry_records_from,
            poll_interval: DEFAULT_POLL_INTERVAL,
            seed_poll_interval: DEFAULT_SEED_POLL_INTERVAL,
            budget: TorboxHourlyBudget::default(),
        },
        true,
    );
    runtimes.insert(config_id.to_string(), Arc::clone(&runtime));
    Ok(runtime)
}

// ---------------------------------------------------------------------------
// runtime

/// The shared, swappable API handle: the runtime and the engine's link
/// source read the same one, so a new token applies to both.
type SharedApi = Arc<std::sync::RwLock<TorboxApi>>;

fn current_api(api: &SharedApi) -> TorboxApi {
    api.read().unwrap_or_else(|p| p.into_inner()).clone()
}

pub(crate) struct RuntimeParts {
    pub client_id: String,
    pub settings: TorboxSettings,
    pub api: TorboxApi,
    pub egress: crate::downloads::clients::http::owned::Egress,
    pub egress_key: String,
    pub predecessor: Option<TaskTracker>,
    /// The download directory of the runtime this one replaces, when it
    /// differs: its records are carried to this runtime's directory.
    pub carry_records_from: Option<PathBuf>,
    pub poll_interval: Duration,
    pub seed_poll_interval: Duration,
    pub budget: TorboxHourlyBudget,
}

/// What the poller last read about one job's TorBox item. Kept in memory
/// only: it changes on every tick, and writing it would make an idle
/// download write.
#[derive(Clone, Debug)]
struct RemoteSnapshot {
    state: TorboxRemoteState,
    raw_state: Option<String>,
    progress: Option<f64>,
    size: Option<i64>,
    eta: Option<i64>,
    ratio: Option<f64>,
    private: Option<bool>,
    downloaded: bool,
}

impl RemoteSnapshot {
    fn of(item: &TorboxItem) -> Self {
        Self {
            state: TorboxRemoteState::parse(item.download_state.as_deref()),
            raw_state: item.download_state.clone(),
            progress: item.progress,
            size: item.size,
            eta: item.eta,
            ratio: item.ratio,
            private: item.private,
            downloaded: item.is_downloaded(),
        }
    }
}

#[derive(Default)]
struct RuntimeState {
    records: Vec<TorboxJobRecord>,
    snapshots: HashMap<String, RemoteSnapshot>,
    /// Records whose create is in flight in this process, which the poller
    /// must not treat as orphaned.
    in_flight: HashSet<String>,
    /// Finished torrents TorBox no longer seeds, or no longer holds, so the
    /// poller has nothing left to learn about them.
    seeding_ended: HashMap<String, SeedingEnd>,
    /// Finished torrents with no seed goal read once in this process for
    /// their privacy. One read is all they get, whatever it said.
    privacy_checked: HashSet<String>,
    /// Where the next poll starts among the jobs that need a single-item
    /// read, so every one is read in turn.
    read_cursor: usize,
    /// Where the next poll starts among the removed jobs whose item is still
    /// to be deleted.
    delete_cursor: usize,
    /// Fetch starts that failed in a row with no reason, per waiting job, in
    /// this process. A job's count goes when its fetch starts or it leaves
    /// [`TorboxJobPhase::Remote`].
    fetch_start_failures: HashMap<String, u32>,
}

impl RuntimeState {
    /// A torrent TorBox finished that the poller still reads: one that
    /// seeds to a goal, one with no goal whose privacy TorBox has not
    /// reported yet, or a private one with no goal until TorBox no longer
    /// holds it. It may be fetching or have failed after TorBox finished.
    fn reads_fetching(&self, record: &TorboxJobRecord) -> bool {
        record.torbox_finished()
            && !record.cancelled
            && (((record.watches_seeding() || record.holds_as_private())
                && !self.seeding_ended.contains_key(&record.id))
                || (record.awaits_privacy() && !self.privacy_checked.contains(&record.id)))
    }

    /// Whether the next poll lists TorBox for this job.
    fn waits_on_torbox(&self, record: &TorboxJobRecord) -> bool {
        match record.phase {
            TorboxJobPhase::Submitting => !self.in_flight.contains(&record.id),
            TorboxJobPhase::Remote => !record.cancelled,
            TorboxJobPhase::Fetching | TorboxJobPhase::Failed => self.reads_fetching(record),
        }
    }

    /// A removed job whose TorBox item is known and still to be deleted.
    fn awaits_delete(&self, record: &TorboxJobRecord) -> bool {
        record.cancelled && record.torbox_id.is_some() && !self.in_flight.contains(&record.id)
    }
}

/// One TorBox client configuration's long-lived state.
pub(crate) struct TorboxRuntime {
    pub(crate) client_id: String,
    pub(crate) download_dir: PathBuf,
    pub(crate) engine: Arc<HttpEngine>,
    api: SharedApi,
    cached_only: AtomicBool,
    enabled: AtomicBool,
    budget: TorboxHourlyBudget,
    store: TorboxRecordStore,
    state: tokio::sync::Mutex<RuntimeState>,
    /// Held by the one record writer.
    save_lock: tokio::sync::Mutex<()>,
    loaded: OnceCell<()>,
    predecessor: std::sync::Mutex<Option<TaskTracker>>,
    carry_records_from: std::sync::Mutex<Option<PathBuf>>,
    /// Set when TorBox asked for fewer requests: no poll starts before it.
    poll_not_before: std::sync::Mutex<Option<tokio::time::Instant>>,
    wake: Notify,
    parked: watch::Sender<bool>,
    poll_interval: Duration,
    seed_poll_interval: Duration,
    auto_poll: bool,
    poller_started: AtomicBool,
    shutdown: CancellationToken,
    tasks: TaskTracker,
    #[cfg(test)]
    record_writes: std::sync::atomic::AtomicU64,
    /// Holds the next fetch start between adding its engine job and
    /// recording it on the job.
    #[cfg(test)]
    fetch_attach_gate: std::sync::Mutex<Option<FetchAttachGate>>,
}

#[cfg(test)]
struct FetchAttachGate {
    reached: tokio::sync::oneshot::Sender<()>,
    release: tokio::sync::oneshot::Receiver<()>,
}

impl std::fmt::Debug for TorboxRuntime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TorboxRuntime")
            .field("client_id", &self.client_id)
            .field("download_dir", &self.download_dir)
            .finish_non_exhaustive()
    }
}

impl TorboxRuntime {
    /// A runtime. With `auto_poll` off the poller never runs on its own and
    /// a test drives it with [`Self::poll_once`].
    pub(crate) fn new(parts: RuntimeParts, auto_poll: bool) -> Arc<Self> {
        let api: SharedApi = Arc::new(std::sync::RwLock::new(parts.api));
        let links: Arc<dyn LinkSource> = Arc::new(TorboxLinks {
            api: Arc::clone(&api),
        });
        let download_dir = parts.settings.http.download_dir.clone();
        let download_dir_for_carry = download_dir.clone();
        let engine = HttpEngine::new_with_link_source(
            parts.client_id.clone(),
            download_dir.clone(),
            parts.settings.http.limits,
            parts.egress,
            parts.egress_key,
            parts.predecessor.clone(),
            Some(links),
        );
        Arc::new(Self {
            store: TorboxRecordStore::for_client(&download_dir, &parts.client_id),
            client_id: parts.client_id,
            download_dir,
            engine,
            api,
            cached_only: AtomicBool::new(parts.settings.cached_only),
            enabled: AtomicBool::new(true),
            budget: parts.budget,
            state: tokio::sync::Mutex::new(RuntimeState::default()),
            save_lock: tokio::sync::Mutex::new(()),
            loaded: OnceCell::new(),
            predecessor: std::sync::Mutex::new(parts.predecessor),
            carry_records_from: std::sync::Mutex::new(
                parts
                    .carry_records_from
                    .filter(|from| *from != download_dir_for_carry),
            ),
            poll_not_before: std::sync::Mutex::new(None),
            wake: Notify::new(),
            parked: watch::channel(false).0,
            poll_interval: parts.poll_interval,
            seed_poll_interval: parts.seed_poll_interval,
            auto_poll,
            poller_started: AtomicBool::new(false),
            shutdown: CancellationToken::new(),
            tasks: TaskTracker::new(),
            #[cfg(test)]
            record_writes: std::sync::atomic::AtomicU64::new(0),
            #[cfg(test)]
            fetch_attach_gate: std::sync::Mutex::new(None),
        })
    }

    fn api(&self) -> TorboxApi {
        current_api(&self.api)
    }

    fn reconfigure(&self, api: TorboxApi, settings: &TorboxSettings) {
        *self.api.write().unwrap_or_else(|p| p.into_inner()) = api;
        self.cached_only
            .store(settings.cached_only, Ordering::Release);
        self.engine.set_limits(settings.http.limits);
    }

    fn cached_only(&self) -> bool {
        self.cached_only.load(Ordering::Acquire)
    }

    pub(crate) fn set_enabled(self: &Arc<Self>, enabled: bool) {
        self.enabled.store(enabled, Ordering::Release);
        self.engine.set_enabled(enabled);
        self.wake.notify_one();
    }

    fn is_enabled(&self) -> bool {
        self.enabled.load(Ordering::Acquire)
    }

    fn begin_shutdown(&self) {
        self.shutdown.cancel();
        self.tasks.close();
        self.engine.begin_shutdown();
    }

    /// The runtime's own tasks and the engine's workers, as one tracker a
    /// successor can wait on.
    fn all_tasks(&self) -> TaskTracker {
        let combined = TaskTracker::new();
        let (own, workers) = (self.tasks.clone(), self.engine.workers());
        if tokio::runtime::Handle::try_current().is_ok() {
            combined.spawn(async move {
                own.wait().await;
                workers.wait().await;
            });
        }
        combined.close();
        combined
    }

    /// Stop the runtime the way a configuration change does, returning what
    /// a successor waits on.
    #[cfg(test)]
    pub(crate) fn retire(&self) -> TaskTracker {
        self.begin_shutdown();
        self.all_tasks()
    }

    /// Hold the next fetch start once its engine job is added and before
    /// the job records it. Returns a receiver that fires when the start is
    /// held, and the sender that lets it go on.
    #[cfg(test)]
    pub(crate) fn hold_next_fetch_attach(
        &self,
    ) -> (
        tokio::sync::oneshot::Receiver<()>,
        tokio::sync::oneshot::Sender<()>,
    ) {
        let (reached, reached_rx) = tokio::sync::oneshot::channel();
        let (release_tx, release) = tokio::sync::oneshot::channel();
        *self
            .fetch_attach_gate
            .lock()
            .unwrap_or_else(|p| p.into_inner()) = Some(FetchAttachGate { reached, release });
        (reached_rx, release_tx)
    }

    /// Records written since the runtime started.
    #[cfg(test)]
    pub(crate) fn record_writes(&self) -> u64 {
        self.record_writes.load(Ordering::Relaxed)
    }

    /// A receiver that is `true` while the poller is parked with nothing to
    /// wait for.
    #[cfg(test)]
    pub(crate) fn parked(&self) -> watch::Receiver<bool> {
        self.parked.subscribe()
    }

    /// Fetch starts that failed in a row with no reason for one job.
    #[cfg(test)]
    pub(crate) async fn fetch_start_failures(&self, id: &str) -> u32 {
        self.state
            .lock()
            .await
            .fetch_start_failures
            .get(id)
            .copied()
            .unwrap_or_default()
    }

    #[cfg(test)]
    pub(crate) async fn records(&self) -> Vec<TorboxJobRecord> {
        self.state.lock().await.records.clone()
    }

    #[cfg(test)]
    pub(crate) fn store(&self) -> &TorboxRecordStore {
        &self.store
    }

    /// Load the records once, after any predecessor has stopped writing,
    /// and start the poller when a job waits on TorBox.
    async fn ensure_loaded(self: &Arc<Self>) -> AppResult<()> {
        if self.shutdown.is_cancelled() {
            return Err(AppError::download_submit_unavailable(
                "the TorBox client's configuration changed; try again",
            ));
        }
        self.loaded
            .get_or_try_init(|| async {
                let predecessor = self
                    .predecessor
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .take();
                if let Some(predecessor) = predecessor {
                    predecessor.wait().await;
                }
                let mut records = self.store.load().await?;
                let carry_from = self
                    .carry_records_from
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .clone();
                // A restart in the same directory carries nothing away.
                let moved_from = carry_from
                    .clone()
                    .filter(|from| *from != self.download_dir);
                let carried_ids = match carry_from.as_ref() {
                    Some(from) => {
                        let previous = TorboxRecordStore::for_client(from, &self.client_id)
                            .load()
                            .await?;
                        carry_records(&mut records, previous)
                    }
                    None => HashSet::new(),
                };
                let carried = carried_ids.len();
                let mut moved = None;
                if carried > 0 {
                    let old = match moved_from.as_deref() {
                        Some(from) => Some(
                            self.take_finished_fetches(from, &mut records, &carried_ids)
                                .await?,
                        ),
                        None => None,
                    };
                    let refetched = self.refetch_carried(&mut records, &carried_ids).await?;
                    if !refetched.is_empty() {
                        info!(
                            client_id = self.client_id.as_str(),
                            refetched = refetched.len(),
                            "TorBox jobs whose fetch stayed in the old download directory are fetched again"
                        );
                    }
                    moved = moved_from.zip(old).map(|(from, old)| (from, old, refetched));
                }
                self.state.lock().await.records = records;
                if carried > 0 {
                    self.persist().await?;
                    info!(
                        client_id = self.client_id.as_str(),
                        carried, "TorBox jobs carried to the new download directory"
                    );
                }
                if let Some((from, old, refetched)) = moved {
                    self.clean_moved_directory(&from, old, &refetched).await;
                }
                self.carry_records_from
                    .lock()
                    .unwrap_or_else(|p| p.into_inner())
                    .take();
                Ok::<(), AppError>(())
            })
            .await?;
        self.engine.ensure_started().await?;
        self.start_poller();
        Ok(())
    }

    /// Mark the records whose fetch the engine finished, once, and write
    /// them only when one changed.
    async fn note_fetches_completed(&self, record_ids: &[&str]) -> AppResult<()> {
        if record_ids.is_empty() {
            return Ok(());
        }
        let changed = {
            let ids: HashSet<&str> = record_ids.iter().copied().collect();
            let mut state = self.state.lock().await;
            let mut changed = false;
            for record in state.records.iter_mut() {
                if !record.fetch_completed
                    && record.phase == TorboxJobPhase::Fetching
                    && ids.contains(record.id.as_str())
                {
                    record.fetch_completed = true;
                    changed = true;
                }
            }
            changed
        };
        if changed {
            self.persist().await?;
        }
        Ok(())
    }

    /// Send each carried job that was fetching back to TorBox's side when
    /// this directory's engine holds no job for it, so the poller fetches its
    /// files again here. A job whose fetch finished is never fetched again:
    /// it keeps its job folder in the old directory. Jobs that never moved
    /// are not looked at. Returns the engine job ids, in the old directory,
    /// of the jobs that went back.
    async fn refetch_carried(
        self: &Arc<Self>,
        records: &mut [TorboxJobRecord],
        carried_ids: &HashSet<String>,
    ) -> AppResult<Vec<String>> {
        let fetching: HashSet<String> = records
            .iter()
            .filter(|record| refetch_candidate(record, carried_ids))
            .filter_map(|record| record.engine_job_id.clone())
            .collect();
        let held: HashSet<String> = if fetching.is_empty() {
            HashSet::new()
        } else {
            self.engine.ensure_started().await?;
            self.engine
                .jobs_where(|job| fetching.contains(&job.id))
                .await?
                .into_iter()
                .map(|(job, _)| job.id)
                .collect()
        };
        let now = Utc::now();
        let mut refetched = Vec::new();
        for record in records.iter_mut() {
            if !refetch_candidate(record, carried_ids) {
                continue;
            }
            if record
                .engine_job_id
                .as_ref()
                .is_some_and(|id| held.contains(id))
            {
                continue;
            }
            record.phase = TorboxJobPhase::Remote;
            refetched.extend(record.engine_job_id.take());
            record.job_folder = None;
            record.updated_at = now;
        }
        Ok(refetched)
    }

    /// Read the old directory's engine queue once at a move. A carried job
    /// whose fetch finished there is marked finished, whatever its record
    /// said, and its engine job is taken over by this directory's engine, so
    /// it is still listed and its files are still reported where they are.
    /// An unreadable old queue is logged and taken as empty.
    async fn take_finished_fetches(
        self: &Arc<Self>,
        from: &Path,
        records: &mut [TorboxJobRecord],
        carried_ids: &HashSet<String>,
    ) -> AppResult<OldEngineQueue> {
        let store = HttpStateStore::for_client(from, &self.client_id);
        let document = match store.load().await {
            Ok(document) => Some(document),
            Err(error) => {
                warn!(
                    client_id = self.client_id.as_str(),
                    error = %error,
                    "the old download directory's HTTP queue could not be read; its jobs are left there"
                );
                None
            }
        };
        let mut moved = HashSet::new();
        let mut finished = Vec::new();
        if let Some(document) = document.as_ref() {
            let by_id: HashMap<&str, &HttpJob> = document
                .jobs
                .iter()
                .map(|job| (job.id.as_str(), job))
                .collect();
            for record in records.iter_mut() {
                if record.phase != TorboxJobPhase::Fetching || !carried_ids.contains(&record.id) {
                    continue;
                }
                let Some(job) = record.engine_job_id.as_deref().and_then(|id| by_id.get(id)) else {
                    continue;
                };
                moved.insert(job.id.clone());
                if job.state == HttpJobState::Completed {
                    record.fetch_completed = true;
                    finished.push((*job).clone());
                }
            }
        }
        if !finished.is_empty() {
            self.engine.adopt_finished(finished).await?;
        }
        Ok(OldEngineQueue {
            store,
            document,
            moved,
        })
    }

    /// Clean up what this client made in the download directory it moved
    /// from, once the carried records are written in the new one: the old
    /// records file, the old engine's entries and progress files for the
    /// moved jobs, the partial files (and then empty folders) of the jobs
    /// fetched again here, and the state folder when nothing is left in it.
    /// Finished files stay, and so does everything Scryer did not make. A
    /// failure is logged and changes nothing else.
    async fn clean_moved_directory(&self, from: &Path, old: OldEngineQueue, refetched: &[String]) {
        if let Some(document) = old.document.as_ref() {
            for job in document
                .jobs
                .iter()
                .filter(|job| refetched.contains(&job.id))
            {
                remove_job_partials(job, from).await;
            }
            old.store.forget_jobs(document, &old.moved).await;
        }
        let records = TorboxRecordStore::for_client(from, &self.client_id);
        if remove_regular_file(records.path()).await.is_ok() {
            remove_empty_dir(&from.join(STATE_DIR_NAME)).await;
        }
    }

    fn start_poller(self: &Arc<Self>) {
        if !self.auto_poll
            || self.shutdown.is_cancelled()
            || self.poller_started.swap(true, Ordering::AcqRel)
        {
            return;
        }
        let runtime = Arc::clone(self);
        self.tasks.spawn(async move { runtime.run_poller().await });
    }

    /// Write the records. One writer at a time, and the snapshot is taken
    /// after the writer's turn comes, so the last write holds the newest
    /// state.
    async fn persist(&self) -> AppResult<()> {
        let _turn = self.save_lock.lock().await;
        let snapshot = {
            let mut state = self.state.lock().await;
            prune_finished_records(&mut state.records);
            state.records.clone()
        };
        self.store.save(&snapshot).await?;
        #[cfg(test)]
        self.record_writes.fetch_add(1, Ordering::Relaxed);
        Ok(())
    }

    /// How long the poller waits before its next read, or `None` when
    /// nothing waits on TorBox and it should park.
    async fn next_wait(&self) -> Option<Duration> {
        if !self.is_enabled() {
            return None;
        }
        let state = self.state.lock().await;
        let mut seeding = false;
        for record in &state.records {
            match record.phase {
                TorboxJobPhase::Submitting | TorboxJobPhase::Remote => {
                    return Some(self.poll_interval);
                }
                _ if state.awaits_delete(record) => return Some(self.poll_interval),
                TorboxJobPhase::Fetching | TorboxJobPhase::Failed
                    if state.reads_fetching(record) =>
                {
                    seeding = true;
                }
                _ => {}
            }
        }
        seeding.then_some(self.seed_poll_interval)
    }

    /// When the next poll may start, given how long the poller would wait:
    /// never before a rate limit TorBox asked for has passed.
    fn poll_deadline(&self, soonest: tokio::time::Instant) -> tokio::time::Instant {
        match *self
            .poll_not_before
            .lock()
            .unwrap_or_else(|p| p.into_inner())
        {
            Some(not_before) => soonest.max(not_before),
            None => soonest,
        }
    }

    /// Push the next poll out when TorBox answered with a rate limit.
    /// Returns whether it did.
    fn note_rate_limit(&self, error: &TorboxError) -> bool {
        let TorboxError::RateLimited { retry_after, .. } = error else {
            return false;
        };
        let wait = retry_after.unwrap_or(super::api::TORBOX_DEFAULT_RATE_LIMIT_RETRY);
        let until = tokio::time::Instant::now() + wait;
        let mut not_before = self
            .poll_not_before
            .lock()
            .unwrap_or_else(|p| p.into_inner());
        *not_before = Some(not_before.map_or(until, |at| at.max(until)));
        true
    }

    #[cfg(test)]
    pub(crate) fn poll_not_before(&self) -> Option<tokio::time::Instant> {
        *self
            .poll_not_before
            .lock()
            .unwrap_or_else(|p| p.into_inner())
    }

    async fn run_poller(self: Arc<Self>) {
        let mut deadline: Option<tokio::time::Instant> = None;
        loop {
            let Some(wait) = self.next_wait().await else {
                deadline = None;
                self.parked.send_replace(true);
                tokio::select! {
                    _ = self.wake.notified() => {}
                    _ = self.shutdown.cancelled() => return,
                }
                self.parked.send_replace(false);
                continue;
            };
            let soonest = tokio::time::Instant::now() + wait;
            let at = self.poll_deadline(deadline.map_or(soonest, |at| at.min(soonest)));
            deadline = Some(at);
            tokio::select! {
                _ = tokio::time::sleep_until(at) => {
                    deadline = None;
                    if let Err(error) = self.poll_once().await {
                        warn!(
                            client_id = self.client_id.as_str(),
                            error = %error,
                            "TorBox poll failed; retrying on the next tick"
                        );
                    }
                }
                // A new job or a removal: work out the wait again.
                _ = self.wake.notified() => {}
                _ = self.shutdown.cancelled() => return,
            }
        }
    }

    /// One poll: one list call per item family something waits on, then
    /// every waiting job is brought up to date. Records are written only
    /// when a job changes. One family whose list fails, or one item that
    /// cannot be read, holds back only the jobs it concerns.
    pub(crate) async fn poll_once(self: &Arc<Self>) -> AppResult<()> {
        self.ensure_loaded().await?;
        let deletes_left = self.delete_cancelled(MAX_DELETES_PER_TICK).await;
        // Each family to list, and whether a lost create waits on it: such a
        // job is matched by name or hash anywhere in the account, so its
        // family is read in full rather than one page.
        let kinds = {
            let state = self.state.lock().await;
            let mut kinds: Vec<(TorboxItemKind, bool)> = Vec::new();
            for record in &state.records {
                if !state.waits_on_torbox(record) {
                    continue;
                }
                let lost_create = record.phase == TorboxJobPhase::Submitting
                    && !state.in_flight.contains(&record.id);
                match kinds.iter_mut().find(|(kind, _)| *kind == record.kind) {
                    Some((_, full)) => *full |= lost_create,
                    None => kinds.push((record.kind, lost_create)),
                }
            }
            kinds
        };
        if kinds.is_empty() {
            return Ok(());
        }
        let api = self.api();
        let mut listed: HashMap<TorboxItemKind, Vec<TorboxItem>> = HashMap::new();
        // Families whose full read stopped short of the whole account: an
        // item missing from them proves nothing.
        let mut truncated: HashSet<TorboxItemKind> = HashSet::new();
        for (kind, full) in kinds {
            let read = if full {
                api.list_all(kind, true, true).await.map(|listing| {
                    if listing.truncated {
                        truncated.insert(kind);
                    }
                    listing.items
                })
            } else {
                let query = TorboxListQuery {
                    bypass_cache: true,
                    ..TorboxListQuery::default()
                };
                api.list(kind, query).await.map(|page| page.items)
            };
            match read {
                Ok(items) => {
                    listed.insert(kind, items);
                }
                Err(error) => {
                    let limited = self.note_rate_limit(&error);
                    warn!(
                        client_id = self.client_id.as_str(),
                        kind = ?kind,
                        error = %error,
                        "TorBox list failed; its jobs wait for the next poll"
                    );
                    if limited {
                        break;
                    }
                }
            }
        }

        let index = ListedItems::new(&listed);

        // Items the list did not show are confirmed one by one before a job
        // is failed or its seeding is taken as ended; the list may be paged,
        // and otherwise this only happens to a job whose item vanished. A
        // few are read per poll, taking turns across polls.
        let missing: Vec<(TorboxItemKind, i64)> = {
            let mut state = self.state.lock().await;
            let waiting: Vec<(TorboxItemKind, i64)> = state
                .records
                .iter()
                .filter(|record| {
                    (record.phase == TorboxJobPhase::Remote && !record.cancelled)
                        || state.reads_fetching(record)
                })
                .filter_map(|record| Some((record.kind, record.torbox_id?)))
                .filter(|(kind, id)| index.missing(*kind, *id))
                .collect();
            if waiting.len() <= MAX_ITEM_READS_PER_TICK {
                waiting
            } else {
                let start = state.read_cursor % waiting.len();
                state.read_cursor = (start + MAX_ITEM_READS_PER_TICK) % waiting.len();
                waiting
                    .iter()
                    .cycle()
                    .skip(start)
                    .take(MAX_ITEM_READS_PER_TICK)
                    .copied()
                    .collect()
            }
        };
        let mut confirmed: HashMap<(TorboxItemKind, i64), Option<TorboxItem>> = HashMap::new();
        for (kind, id) in missing {
            match api.item(kind, id, true).await {
                Ok(item) => {
                    confirmed.insert((kind, id), item);
                }
                Err(error) => {
                    let limited = self.note_rate_limit(&error);
                    warn!(
                        client_id = self.client_id.as_str(),
                        torbox_id = id,
                        error = %error,
                        "TorBox item read failed; it is read again on a later poll"
                    );
                    if limited {
                        break;
                    }
                }
            }
        }
        // The item of a job, from the list or a single read: `None` when
        // this poll learned nothing about it, `Some(None)` when TorBox
        // confirmed it holds no such item.
        let lookup = |kind: TorboxItemKind, id: i64| -> Option<Option<&TorboxItem>> {
            if let Some(item) = index.get(kind, id)? {
                return Some(Some(item));
            }
            confirmed.get(&(kind, id)).map(Option::as_ref)
        };

        let now = Utc::now();
        let mut changed = false;
        let mut ready: Vec<(String, TorboxItem)> = Vec::new();
        {
            let mut state = self.state.lock().await;
            let RuntimeState {
                records,
                snapshots,
                in_flight,
                seeding_ended,
                privacy_checked,
                fetch_start_failures,
                ..
            } = &mut *state;
            let claimed: HashSet<(TorboxItemKind, i64)> = records
                .iter()
                .filter_map(|record| Some((record.kind, record.torbox_id?)))
                .collect();
            let mut newly_claimed: HashSet<(TorboxItemKind, i64)> = HashSet::new();
            let mut abandoned: Vec<String> = Vec::new();
            for record in records.iter_mut() {
                match record.phase {
                    TorboxJobPhase::Submitting if !in_flight.contains(&record.id) => {
                        let Some(items) = listed.get(&record.kind) else {
                            continue;
                        };
                        let found = match_submission(record, items, |id| {
                            claimed.contains(&(record.kind, id))
                                || newly_claimed.contains(&(record.kind, id))
                        });
                        if let Some(item) = found {
                            newly_claimed.insert((record.kind, item.id));
                            record.torbox_id = Some(item.id);
                            record.phase = TorboxJobPhase::Remote;
                            record.updated_at = now;
                            changed = true;
                            info!(
                                client_id = self.client_id.as_str(),
                                item_id = record.id.as_str(),
                                torbox_id = item.id,
                                "TorBox item found for a create whose answer was lost"
                            );
                        } else if truncated.contains(&record.kind) && !record.cancelled {
                            // The item may sit past what was read; the job
                            // waits for a listing that covers the account.
                            // A job the operator removed is settled as on a
                            // complete listing.
                            continue;
                        } else if now - record.created_at >= SUBMIT_GRACE {
                            if record.cancelled {
                                // Removed, and TorBox made nothing to delete.
                                abandoned.push(record.id.clone());
                            } else {
                                record.fail(
                                    TorboxRefusal::ItemMissing,
                                    "TorBox shows no item for this download; its create may not have arrived".into(),
                                    now,
                                );
                            }
                            changed = true;
                        }
                    }
                    TorboxJobPhase::Remote if !record.cancelled => {
                        let Some(torbox_id) = record.torbox_id else {
                            continue;
                        };
                        let Some(item) = lookup(record.kind, torbox_id) else {
                            continue;
                        };
                        let Some(item) = item else {
                            record.fail(
                                TorboxRefusal::ItemMissing,
                                format!("TorBox no longer holds item {torbox_id}"),
                                now,
                            );
                            snapshots.remove(&record.id);
                            changed = true;
                            continue;
                        };
                        let snapshot = RemoteSnapshot::of(item);
                        changed |= learn_privacy(record, &snapshot);
                        if snapshot.state == TorboxRemoteState::Failed && !snapshot.downloaded {
                            record.fail(
                                TorboxRefusal::RemoteFailed,
                                format!(
                                    "TorBox reports the download as {}",
                                    snapshot.raw_state.as_deref().unwrap_or("failed")
                                ),
                                now,
                            );
                            snapshots.remove(&record.id);
                            changed = true;
                            continue;
                        }
                        if snapshot.downloaded {
                            if record.remote_finished_at.is_none() {
                                record.remote_finished_at = Some(now);
                            }
                            ready.push((record.id.clone(), item.clone()));
                        }
                        snapshots.insert(record.id.clone(), snapshot);
                    }
                    TorboxJobPhase::Fetching | TorboxJobPhase::Failed => {
                        let seeds =
                            record.watches_seeding() && !seeding_ended.contains_key(&record.id);
                        let privacy =
                            record.awaits_privacy() && !privacy_checked.contains(&record.id);
                        // Held as private until TorBox no longer holds it.
                        let held =
                            record.holds_as_private() && !seeding_ended.contains_key(&record.id);
                        if record.cancelled || !(seeds || privacy || held) {
                            continue;
                        }
                        let Some(torbox_id) = record.torbox_id else {
                            continue;
                        };
                        let Some(item) = lookup(record.kind, torbox_id) else {
                            continue;
                        };
                        if privacy {
                            privacy_checked.insert(record.id.clone());
                        }
                        match item {
                            Some(item) => {
                                let snapshot = RemoteSnapshot::of(item);
                                changed |= learn_privacy(record, &snapshot);
                                // Watching ends only where TorBox will not
                                // seed again; a paused or checking torrent
                                // stays watched.
                                if seeds && snapshot.state.seeding_over() {
                                    seeding_ended.insert(record.id.clone(), SeedingEnd::Stopped);
                                }
                                snapshots.insert(record.id.clone(), snapshot);
                            }
                            // Confirmed gone by the single-item read.
                            None => {
                                seeding_ended.insert(record.id.clone(), SeedingEnd::Gone);
                            }
                        }
                    }
                    _ => {}
                }
            }
            if !abandoned.is_empty() {
                records.retain(|record| !abandoned.contains(&record.id));
            }
            if !fetch_start_failures.is_empty() {
                let remote: HashSet<&str> = records
                    .iter()
                    .filter(|record| record.phase == TorboxJobPhase::Remote)
                    .map(|record| record.id.as_str())
                    .collect();
                fetch_start_failures.retain(|id, _| remote.contains(id.as_str()));
            }
        }
        if changed {
            self.persist().await?;
        }
        // A removed job whose lost create was just found: delete its item.
        if deletes_left > 0 {
            self.delete_cancelled(deletes_left).await;
        }
        for (record_id, item) in ready {
            if let Err(error) = self.start_fetch(&record_id, &item).await {
                warn!(
                    client_id = self.client_id.as_str(),
                    item_id = record_id.as_str(),
                    error = %error,
                    "the fetch could not start; it is tried again on the next poll"
                );
                if error.reason().is_none() {
                    self.note_fetch_start_failure(&record_id, &error).await?;
                }
            }
        }
        Ok(())
    }

    /// Count a fetch start that failed with no reason, and fail the job once
    /// [`MAX_FETCH_START_ATTEMPTS`] have failed in a row.
    pub(crate) async fn note_fetch_start_failure(
        &self,
        record_id: &str,
        error: &AppError,
    ) -> AppResult<()> {
        let failures = {
            let mut state = self.state.lock().await;
            let failures = state
                .fetch_start_failures
                .entry(record_id.to_string())
                .or_insert(0);
            *failures += 1;
            *failures
        };
        if failures < MAX_FETCH_START_ATTEMPTS {
            return Ok(());
        }
        self.state
            .lock()
            .await
            .fetch_start_failures
            .remove(record_id);
        self.fail_record(
            record_id,
            HttpDownloadReason::DirectoryNotWritable.into(),
            format!(
                "the files could not be fetched into the download directory after {MAX_FETCH_START_ATTEMPTS} attempts: {error}"
            ),
        )
        .await
    }

    /// Delete the TorBox items of jobs removed while their create was in
    /// flight, now that their ids are known, and forget each job whose item
    /// is gone. At most `limit` deletes are sent, taking turns across calls;
    /// a rate limit ends the round. A delete that fails keeps its job for a
    /// later poll. Returns how many of `limit` are left, none after a rate
    /// limit.
    async fn delete_cancelled(&self, limit: usize) -> usize {
        let pending: Vec<(String, TorboxItemKind, i64)> = {
            let mut state = self.state.lock().await;
            let waiting: Vec<(String, TorboxItemKind, i64)> = state
                .records
                .iter()
                .filter(|record| state.awaits_delete(record))
                .filter_map(|record| Some((record.id.clone(), record.kind, record.torbox_id?)))
                .collect();
            if waiting.len() <= limit {
                waiting
            } else {
                let start = state.delete_cursor % waiting.len();
                state.delete_cursor = (start + limit) % waiting.len();
                waiting
                    .iter()
                    .cycle()
                    .skip(start)
                    .take(limit)
                    .cloned()
                    .collect()
            }
        };
        if pending.is_empty() {
            return limit;
        }
        let mut left = limit.saturating_sub(pending.len());
        let api = self.api();
        let mut deleted: Vec<String> = Vec::new();
        for (record_id, kind, torbox_id) in pending {
            match delete_or_confirm_gone(&api, kind, torbox_id).await {
                Ok(()) => deleted.push(record_id),
                Err(error) => {
                    let limited = self.note_rate_limit(&error);
                    warn!(
                        client_id = self.client_id.as_str(),
                        item_id = record_id.as_str(),
                        torbox_id,
                        error = %error,
                        "the TorBox item of a removed download could not be deleted yet"
                    );
                    if limited {
                        left = 0;
                        break;
                    }
                }
            }
        }
        if deleted.is_empty() {
            return left;
        }
        {
            let mut state = self.state.lock().await;
            state.records.retain(|record| !deleted.contains(&record.id));
            for id in &deleted {
                state.snapshots.remove(id);
            }
        }
        if let Err(error) = self.persist().await {
            warn!(
                client_id = self.client_id.as_str(),
                error = %error,
                "removed TorBox downloads could not be dropped from the records yet"
            );
        }
        left
    }

    /// Plan a finished item's files as an engine job. The job folder is
    /// recorded before the engine job is added, so a restart between the
    /// two finds that job again instead of adding a second one.
    async fn start_fetch(self: &Arc<Self>, record_id: &str, item: &TorboxItem) -> AppResult<()> {
        let Some(record) = self.record(record_id).await else {
            return Ok(());
        };
        let files = match fetch::plan_fetch(record.kind, item) {
            Ok(files) => files,
            Err(FetchRefusal { reason, message }) => {
                return self.fail_record(record_id, reason.into(), message).await;
            }
        };
        let job_folder = match record.job_folder.clone() {
            Some(folder) => folder,
            None => {
                let folder = self.choose_job_folder(&record).await?;
                let present = self
                    .update_record(record_id, |record| {
                        record.job_folder = Some(folder.clone());
                    })
                    .await?;
                if !present {
                    // Removed while its folder was chosen: nothing to fetch.
                    return Ok(());
                }
                folder
            }
        };
        let adopted = self
            .engine
            .jobs_where(|job| {
                job.output_basename == job_folder && job.download_id == record.download_id
            })
            .await?
            .into_iter()
            .next()
            .map(|(job, _)| job.id);
        let engine_job_id = match adopted {
            Some(id) => id,
            None => {
                let request = LinkedJobRequest {
                    download_id: record.download_id.clone(),
                    title_id: record.title_id.clone(),
                    title_name: record.title_name.clone(),
                    facet: record.facet.clone(),
                    release_name: record.release_name.clone(),
                    category: record.category.clone(),
                    job_folder: job_folder.clone(),
                    files,
                    expected_size_bytes: None,
                    expected_duration_seconds: None,
                    verify: Default::default(),
                    subtitle_required: false,
                };
                match self.engine.add_linked_job(request).await {
                    Ok(id) => id,
                    Err(error) if engine_refusal_is_transient(&error) => {
                        warn!(
                            client_id = self.client_id.as_str(),
                            item_id = record_id,
                            error = %error,
                            "the fetch could not start yet; it is tried again on the next poll"
                        );
                        if fetch_start_failure_counts(&error) {
                            return self.note_fetch_start_failure(record_id, &error).await;
                        }
                        return Ok(());
                    }
                    Err(error) => {
                        let reason = CarriedReason::of(&error)
                            .unwrap_or(TorboxRefusal::FilePathsUnusable.into());
                        return self.fail_record(record_id, reason, error.to_string()).await;
                    }
                }
            }
        };
        self.state
            .lock()
            .await
            .fetch_start_failures
            .remove(record_id);
        #[cfg(test)]
        {
            let gate = self
                .fetch_attach_gate
                .lock()
                .unwrap_or_else(|p| p.into_inner())
                .take();
            if let Some(gate) = gate {
                let _ = gate.reached.send(());
                let _ = gate.release.await;
            }
        }
        let now = Utc::now();
        let present = self
            .update_record(record_id, |record| {
                record.engine_job_id = Some(engine_job_id.clone());
                record.phase = TorboxJobPhase::Fetching;
                record.remote_finished_at.get_or_insert(now);
                record.updated_at = now;
            })
            .await?;
        if !present {
            // Removed while its engine job was added: no job points at that
            // engine job, so it goes too, by the engine's own removal.
            return match self.engine.remove(&engine_job_id, false).await {
                Ok(()) => Ok(()),
                Err(error) if is_engine_not_found(&error) => Ok(()),
                Err(error) => Err(error),
            };
        }
        info!(
            client_id = self.client_id.as_str(),
            item_id = record_id,
            "TorBox finished the download; fetching its files"
        );
        Ok(())
    }

    /// The release name as a folder no other job of this client uses.
    async fn choose_job_folder(self: &Arc<Self>, record: &TorboxJobRecord) -> AppResult<String> {
        let base = fetch::job_folder_for(&record.release_name);
        let prefix = base.to_lowercase();
        let mut taken: HashSet<String> = {
            let state = self.state.lock().await;
            state
                .records
                .iter()
                .filter(|other| other.id != record.id)
                .filter_map(|other| other.job_folder.as_deref())
                .map(str::to_lowercase)
                .collect()
        };
        taken.extend(
            self.engine
                .jobs_where(|job| job.output_basename.to_lowercase().starts_with(&prefix))
                .await?
                .into_iter()
                .map(|(job, _)| job.output_basename.to_lowercase()),
        );
        // The engine creates the job folder and the host later removes the
        // payload files in it as this job's, so a folder of that name that
        // another client sharing the directory made must never be used.
        // Nothing in hand says whether one exists: each candidate is probed
        // once, which is one probe per job when the fetch starts plus one per
        // name already taken on disk. An existing entry is left untouched.
        unused_job_folder(&self.download_dir, &base, taken).await
    }

    async fn record(&self, id: &str) -> Option<TorboxJobRecord> {
        self.state
            .lock()
            .await
            .records
            .iter()
            .find(|record| record.id == id)
            .cloned()
    }

    /// Change one job's record and persist it. Returns whether the job still
    /// exists; a removed job is left removed.
    async fn update_record(
        &self,
        id: &str,
        change: impl FnOnce(&mut TorboxJobRecord),
    ) -> AppResult<bool> {
        {
            let mut state = self.state.lock().await;
            let Some(record) = state.records.iter_mut().find(|record| record.id == id) else {
                return Ok(false);
            };
            change(record);
        }
        self.persist().await?;
        Ok(true)
    }

    async fn fail_record(&self, id: &str, reason: CarriedReason, message: String) -> AppResult<()> {
        warn!(
            client_id = self.client_id.as_str(),
            item_id = id,
            reason = reason.code(),
            "TorBox download failed: {message}"
        );
        let now = Utc::now();
        {
            let mut state = self.state.lock().await;
            state.snapshots.remove(id);
            if let Some(record) = state.records.iter_mut().find(|record| record.id == id) {
                record.fail(reason, message, now);
            }
        }
        self.persist().await
    }
}

/// Keep the newest failed jobs that hold nothing on TorBox within the
/// retention the HTTP engine applies to its finished jobs. A job whose
/// TorBox item may still exist is never dropped here: only its removal
/// deletes that item and forgets the job.
pub(crate) fn prune_finished_records(records: &mut Vec<TorboxJobRecord>) {
    let holds_nothing = |record: &TorboxJobRecord| {
        record.phase == TorboxJobPhase::Failed
            && (record.torbox_id.is_none()
                || record
                    .error_reason
                    .as_deref()
                    .and_then(TorboxRefusal::parse)
                    == Some(TorboxRefusal::ItemMissing))
    };
    let finished = records
        .iter()
        .filter(|record| holds_nothing(record))
        .count();
    if finished <= MAX_RETAINED_FINISHED_JOBS {
        return;
    }
    let mut by_age: Vec<(DateTime<Utc>, String)> = records
        .iter()
        .filter(|record| holds_nothing(record))
        .map(|record| (record.updated_at, record.id.clone()))
        .collect();
    by_age.sort();
    let drop: HashSet<String> = by_age
        .into_iter()
        .take(finished - MAX_RETAINED_FINISHED_JOBS)
        .map(|(_, id)| id)
        .collect();
    records.retain(|record| !drop.contains(&record.id));
}

/// Add a predecessor's records to the ones already at this location. The
/// predecessor's copy of a job wins; a job only this location knows is
/// kept. Returns how many records came from the predecessor.
/// The engine queue of the download directory a client moved from.
struct OldEngineQueue {
    store: HttpStateStore,
    document: Option<HttpQueueDocument>,
    /// Engine jobs of carried records that the old queue holds.
    moved: HashSet<String>,
}

/// A carried job still fetching when its directory changed.
fn refetch_candidate(record: &TorboxJobRecord, carried_ids: &HashSet<String>) -> bool {
    record.phase == TorboxJobPhase::Fetching
        && !record.fetch_completed
        && carried_ids.contains(&record.id)
}

fn carry_records(
    records: &mut Vec<TorboxJobRecord>,
    previous: Vec<TorboxJobRecord>,
) -> HashSet<String> {
    let mut carried = HashSet::with_capacity(previous.len());
    let mut position: HashMap<String, usize> = records
        .iter()
        .enumerate()
        .map(|(index, record)| (record.id.clone(), index))
        .collect();
    for record in previous {
        carried.insert(record.id.clone());
        match position.get(&record.id) {
            Some(&index) => records[index] = record,
            None => {
                position.insert(record.id.clone(), records.len());
                records.push(record);
            }
        }
    }
    carried
}

/// Record a torrent's privacy the first time TorBox reports it, and again
/// only if it changes. Returns whether the record changed.
fn learn_privacy(record: &mut TorboxJobRecord, snapshot: &RemoteSnapshot) -> bool {
    match snapshot.private {
        Some(private)
            if record.kind == TorboxItemKind::Torrent && record.private != Some(private) =>
        {
            record.private = Some(private);
            true
        }
        _ => false,
    }
}

/// Whether an item answers to the job's identity: the torrent's info hash
/// when it is known, otherwise the name the create sent.
fn matches_identity(record: &TorboxJobRecord, item: &TorboxItem) -> bool {
    match (record.kind, record.info_hash.as_deref()) {
        (TorboxItemKind::Torrent, Some(hash)) => item
            .hash
            .as_deref()
            .is_some_and(|candidate| candidate.eq_ignore_ascii_case(hash)),
        _ => item.name.as_deref() == Some(record.submitted_name.as_str()),
    }
}

/// The TorBox item a create whose answer was lost made: an item answering
/// to the job's identity that no other job holds and that the account did
/// not already have before the create. A match by name must be the only
/// one.
fn match_submission<'a>(
    record: &TorboxJobRecord,
    items: &'a [TorboxItem],
    claimed: impl Fn(i64) -> bool,
) -> Option<&'a TorboxItem> {
    let mut matches = items.iter().filter(|item| {
        !claimed(item.id)
            && !record.preexisting_ids.contains(&item.id)
            && matches_identity(record, item)
    });
    let first = matches.next()?;
    let by_hash = record.kind == TorboxItemKind::Torrent && record.info_hash.is_some();
    (by_hash || matches.next().is_none()).then_some(first)
}

/// Whether an engine refusal clears on its own, so the job stays with
/// TorBox and the fetch is tried again on a later tick: the engine is full
/// or shutting down, the download directory cannot be reached, or the
/// refusal names no permanent reason.
/// An engine refusal that names no condition that passes by itself: no
/// reason, and not a full or stopping engine.
pub(crate) fn fetch_start_failure_counts(error: &AppError) -> bool {
    error.reason().is_none()
        && !error.is_retryable_download_submit_failure()
        && !matches!(error, AppError::TemporaryUnavailable { .. })
}

/// Delete one item, or confirm it is gone. TorBox answers a second delete of
/// an item with a server fault rather than `ITEM_NOT_FOUND`, so after a
/// server fault one fresh read decides: no item means the delete is done.
/// Anything else returns the delete's own error.
async fn delete_or_confirm_gone(
    api: &TorboxApi,
    kind: TorboxItemKind,
    id: i64,
) -> Result<(), TorboxError> {
    let error = match api.delete(kind, id).await {
        Ok(()) => return Ok(()),
        Err(error) if error.is_item_not_found() => return Ok(()),
        Err(error) => error,
    };
    let server_fault = match &error {
        TorboxError::Refused {
            code: Some(code), ..
        } => code.is_server_fault(),
        TorboxError::Refused {
            code: None, status, ..
        } => *status >= 500,
        _ => false,
    };
    if server_fault && matches!(api.item(kind, id, true).await, Ok(None)) {
        return Ok(());
    }
    Err(error)
}

pub(crate) fn engine_refusal_is_transient(error: &AppError) -> bool {
    if error.is_retryable_download_submit_failure()
        || matches!(error, AppError::TemporaryUnavailable { .. })
    {
        return true;
    }
    match error.reason() {
        None => true,
        Some(reason) => match HttpDownloadReason::parse(reason) {
            Some(
                HttpDownloadReason::DirectoryUnreachable
                | HttpDownloadReason::DirectoryNotDirectory,
            ) => true,
            Some(
                HttpDownloadReason::BandwidthLimitNegative
                | HttpDownloadReason::SettingOutOfRange
                | HttpDownloadReason::AlreadySubmitted
                | HttpDownloadReason::DirectoryNotWritable
                | HttpDownloadReason::NotPausable
                | HttpDownloadReason::NotResumable
                | HttpDownloadReason::DirectoryRequired
                | HttpDownloadReason::DownloadNotFound
                | HttpDownloadReason::DirectoryNotAbsolute
                | HttpDownloadReason::QueueNotWritable
                | HttpDownloadReason::QueueUnreadable
                | HttpDownloadReason::OutputFilenameInvalid,
            ) => false,
            // A reason of another area.
            None => false,
        },
    }
}

// ---------------------------------------------------------------------------
// link source

/// Resolves a planned file to a fresh signed TorBox link, per transfer.
struct TorboxLinks {
    api: SharedApi,
}

// TorBox caps the connections one link may serve; the engine never opens
// more than one per link.
const _: () = assert!(CONNECTIONS_PER_LINK == 1);

#[async_trait]
impl LinkSource for TorboxLinks {
    async fn resolve(&self, request: &LinkRequest<'_>) -> LinkOutcome {
        debug!(
            engine_job_id = request.job_id,
            purpose = ?request.purpose,
            "requesting a TorBox download link"
        );
        let Some((kind, item_id, file_id)) = fetch::parse_link_key(request.key) else {
            return LinkOutcome::Refused {
                reason: TorboxRefusal::RemoteFailed.into(),
                message: "the file's TorBox reference is unreadable".to_string(),
            };
        };
        let api = current_api(&self.api);
        match api
            .request_download(kind, item_id, TorboxDownloadTarget::File(file_id))
            .await
        {
            Ok(link) => match reqwest::Url::parse(link.expose()) {
                Ok(url) => LinkOutcome::Ready(ResolvedLink::new(url)),
                Err(_) => LinkOutcome::Refused {
                    reason: TorboxRefusal::RemoteFailed.into(),
                    message: "TorBox answered with an unusable download link".to_string(),
                },
            },
            Err(error) => link_outcome_for(error),
        }
    }
}

fn link_outcome_for(error: TorboxError) -> LinkOutcome {
    let message = error.to_string();
    let transient_wait = match &error {
        TorboxError::RateLimited { retry_after, .. } => {
            Some(retry_after.unwrap_or(super::api::TORBOX_DEFAULT_RATE_LIMIT_RETRY))
        }
        TorboxError::Transport { .. } => Some(super::api::TORBOX_DEFAULT_SERVER_FAULT_RETRY),
        _ => None,
    };
    if let Some(wait) = transient_wait {
        return LinkOutcome::RetryAfter { wait, message };
    }
    match error.into_app_error() {
        AppError::TemporaryUnavailable { retry_after, .. } => LinkOutcome::RetryAfter {
            wait: retry_after.unwrap_or(super::api::TORBOX_DEFAULT_SERVER_FAULT_RETRY),
            message,
        },
        other => LinkOutcome::Refused {
            reason: CarriedReason::of(&other).unwrap_or(TorboxRefusal::RemoteFailed.into()),
            message,
        },
    }
}

// ---------------------------------------------------------------------------
// the client

/// The `torbox` download client for one configuration.
pub struct TorboxDownloadClient {
    runtime: Arc<TorboxRuntime>,
}

impl TorboxDownloadClient {
    pub(crate) fn for_config(
        config: &DownloadClientConfig,
        proxy_config: Option<&ProxyConfig>,
        http_client: reqwest::Client,
    ) -> AppResult<Self> {
        let settings = TorboxSettings::from_config_json(&config.config_json)?;
        let runtime = runtime_for(&config.id, &settings, proxy_config, http_client)?;
        runtime.set_enabled(config.is_enabled);
        Ok(Self { runtime })
    }

    #[cfg(test)]
    pub(crate) fn with_runtime(runtime: Arc<TorboxRuntime>) -> Self {
        Self { runtime }
    }

    /// Queue items for records, reading the engine once for every record
    /// in the fetch phase.
    async fn items_for(
        &self,
        records: Vec<TorboxJobRecord>,
        snapshots: &HashMap<String, RemoteSnapshot>,
        seeding_ended: &HashMap<String, SeedingEnd>,
        want: impl Fn(&TorboxJobRecord, Option<&HttpJob>) -> bool,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        let engine_ids: HashSet<&str> = records
            .iter()
            .filter(|record| record.phase == TorboxJobPhase::Fetching)
            .filter_map(|record| record.engine_job_id.as_deref())
            .collect();
        let jobs: HashMap<String, (HttpJob, Option<LiveSnapshot>)> = if engine_ids.is_empty() {
            HashMap::new()
        } else {
            self.runtime
                .engine
                .jobs_where(|job| engine_ids.contains(job.id.as_str()))
                .await?
                .into_iter()
                .map(|(job, live)| (job.id.clone(), (job, live)))
                .collect()
        };
        let mut items = Vec::new();
        for record in &records {
            let Some(engine) = shown_engine(record, |id| jobs.get(id)) else {
                continue;
            };
            if !want(record, engine.map(|(job, _)| job)) {
                continue;
            }
            items.push(queue_item(
                record,
                engine.map(|(job, live)| (job, *live)),
                snapshots.get(&record.id),
                seeding_ended.get(&record.id).copied(),
            ));
        }
        Ok(items)
    }

    async fn listing(
        &self,
        want: impl Fn(&TorboxJobRecord, Option<&HttpJob>) -> bool,
    ) -> AppResult<Vec<DownloadQueueItem>> {
        self.runtime.ensure_loaded().await?;
        let (records, snapshots, seeding_ended) = {
            let state = self.runtime.state.lock().await;
            (
                // A removed job still waiting for its create is gone to
                // everyone but the poller.
                state
                    .records
                    .iter()
                    .filter(|record| !record.cancelled)
                    .cloned()
                    .collect(),
                state.snapshots.clone(),
                state.seeding_ended.clone(),
            )
        };
        self.items_for(records, &snapshots, &seeding_ended, want)
            .await
    }

    /// The queue item for one job, reading only its record and its engine
    /// job; `None` when [`Self::listing`] would not show it either.
    async fn observe(&self, id: &str) -> AppResult<Option<DownloadQueueItem>> {
        self.runtime.ensure_loaded().await?;
        let (record, snapshot, seeding_ended) = {
            let state = self.runtime.state.lock().await;
            let Some(record) = state
                .records
                .iter()
                .find(|record| record.id == id && !record.cancelled)
            else {
                return Ok(None);
            };
            (
                record.clone(),
                state.snapshots.get(id).cloned(),
                state.seeding_ended.get(id).copied(),
            )
        };
        let job = match (record.phase, record.engine_job_id.as_deref()) {
            (TorboxJobPhase::Fetching, Some(engine_id)) => {
                self.runtime.engine.job_with_live(engine_id).await?
            }
            _ => None,
        };
        Ok(shown_engine(&record, |_| job.as_ref()).map(|engine| {
            queue_item(
                &record,
                engine.map(|(job, live)| (job, *live)),
                snapshot.as_ref(),
                seeding_ended,
            )
        }))
    }

    async fn submit(&self, request: &DownloadClientAddRequest) -> AppResult<DownloadGrabResult> {
        let runtime = &self.runtime;
        runtime.ensure_loaded().await?;
        let source = submission_source(request).await?;
        let cached_only = runtime.cached_only();
        let kind = source.kind();
        let lane = match kind {
            TorboxItemKind::Usenet => Some(TorboxBudgetLane::UsenetCreate),
            TorboxItemKind::Torrent if !cached_only => Some(TorboxBudgetLane::UncachedTorrent),
            TorboxItemKind::Torrent => None,
        };
        let mut reservation: Option<TorboxReservation> =
            lane.map(|lane| runtime.budget.reserve(lane)).transpose()?;
        // A create refused before TorBox accepted anything gives its slot back.
        let release = |reservation: &mut Option<TorboxReservation>| {
            if let Some(reservation) = reservation.take() {
                runtime.budget.release(reservation);
            }
        };
        if let Err(error) = check_download_dir(&runtime.download_dir).await {
            release(&mut reservation);
            return Err(error);
        }

        let now = Utc::now();
        let facet = request
            .search_facet
            .clone()
            .unwrap_or_else(|| request.title.facet.clone());
        let release_name = request
            .release_title_without_password()
            .or_else(|| request.source_title_without_password())
            .map(|name| name.trim().to_string())
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| request.title.name.clone());
        let mut record = TorboxJobRecord {
            id: uuid::Uuid::new_v4().to_string(),
            download_id: request
                .download_id
                .as_ref()
                .map(scryer_domain::download_identity::DownloadId::to_wire),
            title_id: request.title.id.clone(),
            title_name: request.title.name.clone(),
            facet: facet.as_str().to_string(),
            release_name: release_name.clone(),
            category: request
                .category
                .as_deref()
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string),
            kind,
            torbox_id: None,
            info_hash: source.info_hash(),
            submitted_name: release_name.clone(),
            preexisting_ids: Vec::new(),
            private: None,
            cancelled: false,
            phase: TorboxJobPhase::Submitting,
            job_folder: None,
            engine_job_id: None,
            fetch_completed: false,
            seed_goal_ratio: request.seed_goal_ratio,
            seed_goal_seconds: request.seed_goal_seconds,
            never_remove: request.seed_never_remove,
            created_at: now,
            updated_at: now,
            remote_finished_at: None,
            error: None,
            error_reason: None,
        };

        // What the account holds before the create. An item answering to
        // this job that is already there is never this job's: a torrent
        // TorBox already has and no job of this client holds is refused, and
        // no item listed here is ever adopted or deleted for this job.
        let api = runtime.api();
        let before = match api.list_all(kind, true, false).await {
            Ok(TorboxListing {
                past_cap_error: Some(error),
                ..
            }) => {
                // The account may hold no more than was read; the read that
                // would say so failed, and that failure is what is returned.
                runtime.note_rate_limit(&error);
                release(&mut reservation);
                return Err(error.into_app_error());
            }
            Ok(listing) if listing.truncated => {
                release(&mut reservation);
                return Err(account_too_large_refusal());
            }
            Ok(listing) => listing.items,
            Err(error) => {
                runtime.note_rate_limit(&error);
                release(&mut reservation);
                return Err(error.into_app_error());
            }
        };
        let held: HashSet<i64> = held_ids(&*runtime.state.lock().await, kind, None);
        if record.info_hash.is_some()
            && before
                .iter()
                .any(|item| matches_identity(&record, item) && !held.contains(&item.id))
        {
            release(&mut reservation);
            return Err(duplicate_item_refusal());
        }
        let listed_before: HashSet<i64> = before.iter().map(|item| item.id).collect();
        record.preexisting_ids = before
            .iter()
            .filter(|item| matches_identity(&record, item))
            .map(|item| item.id)
            .collect();
        drop(before);

        let record_id = record.id.clone();
        let info_hash = record.info_hash.clone();
        let seeds = record.asks_to_seed();
        {
            let mut state = runtime.state.lock().await;
            state.in_flight.insert(record_id.clone());
            state.records.push(record);
        }
        let _in_flight = InFlightGuard {
            runtime: Arc::clone(runtime),
            record_id: record_id.clone(),
        };
        if let Err(error) = runtime.persist().await {
            self.drop_record(&record_id).await;
            release(&mut reservation);
            return Err(error);
        }

        let outcome = match source {
            SubmissionSource::Torrent { source, .. } => {
                api.create_torrent(TorboxTorrentCreate {
                    source,
                    seed: seeds.then_some(TorboxSeedPreference::Seed),
                    allow_zip: false,
                    name: Some(release_name.clone()),
                    as_queued: None,
                    add_only_if_cached: cached_only,
                })
                .await
            }
            SubmissionSource::Usenet { bytes, file_name } => {
                api.create_usenet(TorboxUsenetCreate {
                    source: TorboxUsenetSource::File { file_name, bytes },
                    name: Some(release_name.clone()),
                    password: request.password_candidates().first().map(str::to_string),
                    post_processing: None,
                    as_queued: None,
                    add_only_if_cached: cached_only,
                })
                .await
            }
        };

        let created: TorboxCreated = match outcome {
            Ok(created) => {
                // TorBox does not count a torrent it already had cached.
                if kind == TorboxItemKind::Torrent && created.cached == Some(true) {
                    release(&mut reservation);
                }
                created
            }
            Err(error) if error.create_outcome_unknown() => {
                warn!(
                    client_id = runtime.client_id.as_str(),
                    item_id = record_id.as_str(),
                    error = %error,
                    "TorBox create answer was lost; looking for the item"
                );
                match self.reconcile(&record_id).await {
                    Some(item_id) => TorboxCreated {
                        id: item_id,
                        hash: None,
                        auth_id: None,
                        cached: None,
                    },
                    None => {
                        let cancelled = {
                            let mut state = runtime.state.lock().await;
                            state.in_flight.remove(&record_id);
                            state
                                .records
                                .iter()
                                .any(|record| record.id == record_id && record.cancelled)
                        };
                        runtime.wake.notify_one();
                        if cancelled {
                            return Err(removed_while_sending());
                        }
                        return Err(AppError::DownloadSubmitAmbiguous(format!(
                            "TorBox may or may not have accepted the download ({error}); Scryer keeps looking for it"
                        )));
                    }
                }
            }
            Err(error) => {
                runtime.note_rate_limit(&error);
                release(&mut reservation);
                self.drop_record(&record_id).await;
                return Err(error.into_app_error());
            }
        };
        // Only a torrent's `hash` is an info hash. A usenet create answers
        // with a hash of its own, which must never mark the job a torrent.
        let info_hash = info_hash.or_else(|| match kind {
            TorboxItemKind::Torrent => v1_info_hash(created.hash.as_deref()),
            TorboxItemKind::Usenet => None,
        });

        // An answer naming an item another job holds, or one the account
        // already had, is not this job's item: refuse the grab and leave
        // that item alone.
        let foreign = {
            let state = runtime.state.lock().await;
            held_ids(&state, kind, Some(&record_id)).contains(&created.id)
        } || listed_before.contains(&created.id);
        if foreign {
            warn!(
                client_id = runtime.client_id.as_str(),
                item_id = record_id.as_str(),
                torbox_id = created.id,
                "TorBox answered with an item this job did not create; it is left alone"
            );
            self.drop_record(&record_id).await;
            runtime.wake.notify_one();
            return Err(duplicate_item_refusal());
        }

        let cancelled = {
            let mut state = runtime.state.lock().await;
            state.in_flight.remove(&record_id);
            match state
                .records
                .iter_mut()
                .find(|record| record.id == record_id)
            {
                Some(record) => {
                    record.torbox_id = Some(created.id);
                    record.info_hash = info_hash.clone();
                    record.phase = TorboxJobPhase::Remote;
                    record.updated_at = Utc::now();
                    record.cancelled
                }
                None => false,
            }
        };
        if let Err(error) = runtime.persist().await {
            // The item exists on TorBox; the next write records it, and
            // until then a restart finds it as an unanswered create.
            warn!(
                client_id = runtime.client_id.as_str(),
                item_id = record_id.as_str(),
                error = %error,
                "the TorBox id could not be recorded yet"
            );
        }
        if cancelled {
            // Removed while the create was in flight: delete what this
            // create made. A delete that fails keeps the job for the poller.
            runtime.delete_cancelled(MAX_DELETES_PER_TICK).await;
            runtime.wake.notify_one();
            return Err(removed_while_sending());
        }
        runtime.wake.notify_one();
        info!(
            client_id = runtime.client_id.as_str(),
            item_id = record_id.as_str(),
            torbox_id = created.id,
            "download sent to TorBox"
        );
        Ok(DownloadGrabResult {
            job_id: record_id,
            client_id: None,
            client_type: CLIENT_TYPE.to_string(),
            info_hash,
            download_id: request.download_id,
            seed_goals: None,
            grabbed_file_names: Vec::new(),
        })
    }

    /// Look for the item a create whose answer was lost made.
    async fn reconcile(&self, record_id: &str) -> Option<i64> {
        let record = self.runtime.record(record_id).await?;
        let items = match self.runtime.api().list_all(record.kind, true, false).await {
            Ok(listing) => listing.items,
            Err(error) => {
                self.runtime.note_rate_limit(&error);
                return None;
            }
        };
        let claimed = held_ids(
            &*self.runtime.state.lock().await,
            record.kind,
            Some(record_id),
        );
        match_submission(&record, &items, |id| claimed.contains(&id)).map(|item| item.id)
    }

    /// Forget a record whose create never reached TorBox.
    async fn drop_record(&self, record_id: &str) {
        {
            let mut state = self.runtime.state.lock().await;
            state.in_flight.remove(record_id);
            state.records.retain(|record| record.id != record_id);
        }
        if let Err(error) = self.runtime.persist().await {
            warn!(
                client_id = self.runtime.client_id.as_str(),
                item_id = record_id,
                error = %error,
                "a refused TorBox download could not be dropped from the records"
            );
        }
    }
}

/// Takes a submit's record out of `in_flight` however the submit ends,
/// including when its future is dropped mid-create, and wakes the poller,
/// which then treats the record as a create whose answer was lost.
struct InFlightGuard {
    runtime: Arc<TorboxRuntime>,
    record_id: String,
}

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        // `Drop` cannot await the state lock. Take it when it is free;
        // otherwise hand the removal to a task.
        if let Ok(mut state) = self.runtime.state.try_lock() {
            state.in_flight.remove(&self.record_id);
            drop(state);
            self.runtime.wake.notify_one();
            return;
        }
        let Ok(handle) = tokio::runtime::Handle::try_current() else {
            // No runtime is left to run the poller; a restart starts with
            // nothing in flight.
            return;
        };
        let runtime = Arc::clone(&self.runtime);
        let record_id = std::mem::take(&mut self.record_id);
        handle.spawn(async move {
            runtime.state.lock().await.in_flight.remove(&record_id);
            runtime.wake.notify_one();
        });
    }
}

/// The TorBox ids of one family that this client's jobs hold, but for
/// `except`.
fn held_ids(state: &RuntimeState, kind: TorboxItemKind, except: Option<&str>) -> HashSet<i64> {
    state
        .records
        .iter()
        .filter(|record| record.kind == kind && Some(record.id.as_str()) != except)
        .filter_map(|record| record.torbox_id)
        .collect()
}

fn account_too_large_refusal() -> AppError {
    AppError::validation_refused(
        TorboxRefusal::AccountTooLarge,
        format!(
            "the TorBox account holds more than {} items of this kind, more than Scryer reads to check a new download against; remove some items in TorBox",
            MAX_LIST_PAGES * LIST_PAGE_SIZE as usize
        ),
    )
}

fn duplicate_item_refusal() -> AppError {
    AppError::validation_refused(
        TorboxRefusal::DuplicateItem,
        "TorBox already holds this download outside this grab; Scryer leaves that item alone",
    )
}

fn removed_while_sending() -> AppError {
    AppError::not_found_reason(
        TorboxRefusal::JobNotFound,
        "the download was removed while TorBox was accepting it",
    )
}

/// What a grab sends to TorBox.
enum SubmissionSource {
    Torrent {
        source: TorboxTorrentSource,
        info_hash: Option<String>,
    },
    Usenet {
        bytes: ArtifactBytes,
        file_name: String,
    },
}

impl SubmissionSource {
    fn kind(&self) -> TorboxItemKind {
        match self {
            Self::Torrent { .. } => TorboxItemKind::Torrent,
            Self::Usenet { .. } => TorboxItemKind::Usenet,
        }
    }

    fn info_hash(&self) -> Option<String> {
        match self {
            Self::Torrent { info_hash, .. } => info_hash.clone(),
            Self::Usenet { .. } => None,
        }
    }
}

fn v1_info_hash(raw: Option<&str>) -> Option<String> {
    scryer_application::normalize_torrent_info_hash(raw).filter(|hash| hash.len() == 40)
}

/// The torrent or NZB a grab carries, from bytes Scryer already holds.
/// Nothing here fetches an indexer URL.
async fn submission_source(request: &DownloadClientAddRequest) -> AppResult<SubmissionSource> {
    match &request.resolved_download_artifact {
        Some(ResolvedDownloadArtifact::Magnet {
            uri,
            info_hash_hint,
        }) => Ok(SubmissionSource::Torrent {
            info_hash: v1_info_hash(info_hash_hint.as_deref())
                .or_else(|| {
                    v1_info_hash(scryer_application::extract_magnet_info_hash(uri).as_deref())
                })
                .or_else(|| v1_info_hash(request.info_hash_hint.as_deref())),
            source: TorboxTorrentSource::Magnet(uri.clone()),
        }),
        Some(ResolvedDownloadArtifact::TorrentFile {
            bytes,
            file_name,
            info_hash_hint,
            ..
        }) => Ok(SubmissionSource::Torrent {
            info_hash: v1_info_hash(info_hash_hint.as_deref())
                .or_else(|| v1_info_hash(request.info_hash_hint.as_deref()))
                .or_else(|| {
                    v1_info_hash(
                        crate::indexers::artifact_transport::torrent_hash(bytes).as_deref(),
                    )
                }),
            source: TorboxTorrentSource::File {
                file_name: file_name
                    .clone()
                    .filter(|name| !name.trim().is_empty())
                    .unwrap_or_else(|| "release.torrent".to_string()),
                bytes: bytes.clone(),
            },
        }),
        Some(ResolvedDownloadArtifact::Nzb {
            bytes, file_name, ..
        }) => {
            check_nzb_size(bytes)?;
            let facet = request
                .search_facet
                .clone()
                .unwrap_or_else(|| request.title.facet.clone());
            let head = &bytes[..bytes.len().min(scryer_application::NZB_HEAD_PROBE_BYTES)];
            scryer_application::enforce_nzb_category_gate(head, &facet)?;
            Ok(SubmissionSource::Usenet {
                bytes: bytes.clone(),
                file_name: nzb_file_name(file_name.as_deref()),
            })
        }
        None => {
            if let Some(staged) = request.staged_nzb.as_ref() {
                let bytes =
                    crate::downloads::clients::router::read_staged_nzb_bytes(staged).await?;
                check_nzb_size(&bytes)?;
                return Ok(SubmissionSource::Usenet {
                    bytes: bytes.into(),
                    file_name: nzb_file_name(None),
                });
            }
            let hint = request
                .source_hint
                .as_deref()
                .map(str::trim)
                .filter(|hint| scryer_application::is_valid_magnet_uri(hint));
            if let Some(uri) = hint {
                return Ok(SubmissionSource::Torrent {
                    info_hash: v1_info_hash(
                        scryer_application::extract_magnet_info_hash(uri).as_deref(),
                    )
                    .or_else(|| v1_info_hash(request.info_hash_hint.as_deref())),
                    source: TorboxTorrentSource::Magnet(uri.to_string()),
                });
            }
            Err(AppError::validation_refused(
                TorboxRefusal::SourceMissing,
                "the TorBox client needs a magnet, a torrent file or an NZB; none was resolved",
            ))
        }
    }
}

fn check_nzb_size(bytes: &[u8]) -> AppResult<()> {
    if bytes.is_empty() {
        return Err(AppError::validation_refused(
            TorboxRefusal::InvalidNzb,
            "the NZB is empty",
        ));
    }
    if bytes.len() as u64 > MAX_NZB_BYTES {
        return Err(AppError::validation_refused(
            crate::error_reasons::NzbReason::ArtifactTooLarge,
            format!("the NZB is larger than {MAX_NZB_BYTES} bytes"),
        ));
    }
    Ok(())
}

/// One poll's listings, indexed by item id once per family so each waiting
/// job finds its item without scanning the list. A repeated id keeps its
/// first item, as a scan of the list would find it.
pub(super) struct ListedItems<'a> {
    by_kind: HashMap<TorboxItemKind, HashMap<i64, &'a TorboxItem>>,
}

impl<'a> ListedItems<'a> {
    pub(super) fn new(listed: &'a HashMap<TorboxItemKind, Vec<TorboxItem>>) -> Self {
        let by_kind = listed
            .iter()
            .map(|(kind, items)| {
                let mut by_id = HashMap::with_capacity(items.len());
                for item in items {
                    by_id.entry(item.id).or_insert(item);
                }
                (*kind, by_id)
            })
            .collect();
        Self { by_kind }
    }

    /// `None` when this poll did not list the family; otherwise the item
    /// the list showed, if any.
    pub(super) fn get(&self, kind: TorboxItemKind, id: i64) -> Option<Option<&'a TorboxItem>> {
        self.by_kind.get(&kind).map(|by_id| by_id.get(&id).copied())
    }

    /// Whether the family was listed and the item was not on it.
    pub(super) fn missing(&self, kind: TorboxItemKind, id: i64) -> bool {
        matches!(self.get(kind, id), Some(None))
    }
}

fn nzb_file_name(raw: Option<&str>) -> String {
    raw.map(str::trim)
        .filter(|name| !name.is_empty())
        .map(str::to_string)
        .unwrap_or_else(|| "release.nzb".to_string())
}

// ---------------------------------------------------------------------------
// reporting

/// What a job is shown with: `None` when it has nothing to show, otherwise
/// its engine job when it is in the fetch phase. `find` reads an engine job
/// by id.
fn shown_engine<'a>(
    record: &TorboxJobRecord,
    find: impl FnOnce(&str) -> Option<&'a (HttpJob, Option<LiveSnapshot>)>,
) -> Option<Option<&'a (HttpJob, Option<LiveSnapshot>)>> {
    match record.phase {
        TorboxJobPhase::Fetching => match record.engine_job_id.as_deref().and_then(find) {
            Some(found) => Some(Some(found)),
            // A finished fetch is shown from its record alone once the
            // engine has let its job go.
            None if record.fetch_completed => Some(None),
            // A fetch under way whose engine job is gone has nothing to show.
            None => None,
        },
        _ => Some(None),
    }
}

/// A finished fetch whose engine job is gone, from its record alone.
fn fetched_queue_item(
    record: &TorboxJobRecord,
    snapshot: Option<&RemoteSnapshot>,
) -> DownloadQueueItem {
    let mut item = remote_queue_item(record, snapshot);
    item.state = DownloadQueueState::Completed;
    item.progress_percent = 100;
    item.remaining_seconds = None;
    item.attention_required = false;
    item.attention_reason = None;
    item.attention_reason_code = None;
    item.tracked_status_messages = Vec::new();
    item
}

fn queue_item(
    record: &TorboxJobRecord,
    engine: Option<(&HttpJob, Option<LiveSnapshot>)>,
    snapshot: Option<&RemoteSnapshot>,
    seeding_ended: Option<SeedingEnd>,
) -> DownloadQueueItem {
    // Only a finished fetch reaches here in the fetch phase without its
    // engine job (see `shown_engine`).
    let local = engine.is_some() || record.phase == TorboxJobPhase::Fetching;
    let mut item = match engine {
        Some((job, live)) => queue_item_for(job, live, CLIENT_TYPE),
        None if local => fetched_queue_item(record, snapshot),
        None => remote_queue_item(record, snapshot),
    };
    item.progress_percent = overall_percent(local, item.progress_percent);
    let (supports_pause, supports_resume) =
        pause_capability(record, engine.map(|(job, _)| job.state));
    item.supports_pause = supports_pause;
    item.supports_resume = supports_resume;
    item.id = record.id.clone();
    item.download_client_item_id = record.id.clone();
    item.download_id = record.download_id.clone();
    item.queued_at = Some(record.created_at.to_rfc3339());
    item.client_job_protocol = Some(job_protocol(record.kind));
    if record.kind == TorboxItemKind::Torrent {
        item.seeding = Some(seeding_snapshot(
            record,
            engine.map(|(job, _)| job),
            snapshot,
            seeding_ended,
        ));
    }
    item
}

/// The protocol of a job, from the kind of TorBox item it created. TorBox
/// carries both, so each job states its own.
fn job_protocol(kind: TorboxItemKind) -> ClientJobProtocol {
    match kind {
        TorboxItemKind::Torrent => ClientJobProtocol::Torrent,
        TorboxItemKind::Usenet => ClientJobProtocol::Usenet,
    }
}

/// Whether `pause_queue_item` and `resume_queue_item` act on this job as it
/// stands: the local fetch pauses and resumes in the engine until it ends;
/// on TorBox's side a usenet download pauses and any item resumes, and
/// TorBox offers no pause for torrents.
fn pause_capability(record: &TorboxJobRecord, engine_state: Option<HttpJobState>) -> (bool, bool) {
    match (record.phase, record.torbox_id) {
        (TorboxJobPhase::Fetching, _) => {
            let open = engine_state.is_some_and(|state| !state.is_terminal());
            (open, open)
        }
        (TorboxJobPhase::Remote, Some(_)) => (record.kind == TorboxItemKind::Usenet, true),
        _ => (false, false),
    }
}

/// Why the poller stopped watching a finished torrent.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SeedingEnd {
    /// TorBox still holds the item and will not seed it again.
    Stopped,
    /// TorBox confirmed it holds the item no more.
    Gone,
}

/// One figure across both phases that never goes backwards: TorBox's own
/// download fills 0-49, the local fetch 50-99, and a finished fetch is 100.
/// `phase_percent` is the phase's own figure, 0-99 until the job completes.
fn overall_percent(fetching: bool, phase_percent: u8) -> u8 {
    match (fetching, phase_percent) {
        (true, 100..) => 100,
        (true, percent) => 50 + percent / 2,
        (false, percent) => percent.min(99) / 2,
    }
}

/// A job TorBox still works on, before any file is fetched.
fn remote_queue_item(
    record: &TorboxJobRecord,
    snapshot: Option<&RemoteSnapshot>,
) -> DownloadQueueItem {
    let failed = record.phase == TorboxJobPhase::Failed;
    let remote_state = snapshot.map(|snapshot| snapshot.state);
    let state = if failed {
        DownloadQueueState::Failed
    } else {
        match remote_state {
            None | Some(TorboxRemoteState::Queued) => DownloadQueueState::Queued,
            Some(TorboxRemoteState::Paused) => DownloadQueueState::Paused,
            Some(TorboxRemoteState::Stalled) => DownloadQueueState::Warning,
            Some(_) => DownloadQueueState::Downloading,
        }
    };
    let stalled = state == DownloadQueueState::Warning;
    let (attention_reason, attention_reason_code) = if failed {
        (record.error.clone(), record.error_reason.clone())
    } else if stalled {
        (
            Some("TorBox has no peers or sources to download this from".to_string()),
            Some(TorboxRefusal::Stalled.code().to_string()),
        )
    } else {
        (None, None)
    };
    let progress_percent = snapshot
        .and_then(|snapshot| snapshot.progress)
        .map(|progress| (progress * 100.0).floor().clamp(0.0, 99.0) as u8)
        .unwrap_or(0);
    DownloadQueueItem {
        post_processing_stage: None,
        supports_pause: true,
        supports_resume: true,
        client_job_protocol: Some(job_protocol(record.kind)),
        id: record.id.clone(),
        title_id: Some(record.title_id.clone()).filter(|id| !id.is_empty()),
        episode_id: None,
        title_name: record.title_name.clone(),
        facet: Some(record.facet.clone()).filter(|facet| !facet.is_empty()),
        category: record.category.clone(),
        client_id: String::new(),
        client_name: String::new(),
        client_type: CLIENT_TYPE.to_string(),
        state,
        progress_percent,
        import_transfer_phase: None,
        import_transfer_bytes: None,
        import_transfer_total_bytes: None,
        import_transfer_started_at: None,
        import_transfer_updated_at: None,
        size_bytes: snapshot.and_then(|snapshot| snapshot.size),
        downloaded_bytes: snapshot
            .filter(|snapshot| snapshot.state == TorboxRemoteState::Downloading)
            .and_then(|snapshot| Some(snapshot.progress? * snapshot.size? as f64))
            .filter(|bytes| *bytes >= 0.0)
            .map(|bytes| bytes as i64),
        remaining_seconds: snapshot
            .and_then(|snapshot| snapshot.eta)
            .filter(|eta| *eta > 0),
        queued_at: Some(record.created_at.to_rfc3339()),
        last_updated_at: Some(record.updated_at.to_rfc3339()),
        attention_required: failed || stalled,
        attention_reason: attention_reason.clone(),
        attention_reason_code,
        download_client_item_id: record.id.clone(),
        download_id: record.download_id.clone(),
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
        tracked_status_messages: if failed && record.error_reason.is_some() {
            attention_reason.into_iter().collect()
        } else {
            Vec::new()
        },
        tracked_match_type: None,
        tracked_import_retry_at: None,
        seeding: None,
        attention_declared_extent: None,
        attention_source_fault: None,
    }
}

/// TorBox seeds its own copy, so the local files are free to move once
/// fetched; only removing the TorBox item ends the seeding. A torrent with
/// no seed goal asked nothing of TorBox and may go once TorBox holds it,
/// as long as TorBox has said whether it is private (a private one is held
/// by the seeding gate); until then nobody knows. A torrent with a goal
/// may go once TorBox stops seeding. Either may go once TorBox confirms it
/// no longer holds the item.
fn seeding_snapshot(
    record: &TorboxJobRecord,
    engine: Option<&HttpJob>,
    snapshot: Option<&RemoteSnapshot>,
    seeding_ended: Option<SeedingEnd>,
) -> DownloadSeedingSnapshot {
    let downloaded =
        record.torbox_finished() || snapshot.is_some_and(|snapshot| snapshot.downloaded);
    let is_private = snapshot
        .and_then(|snapshot| snapshot.private)
        .or(record.private);
    // TorBox confirmed it holds the item no more, or the job failed before
    // TorBox finished it: nothing is seeded.
    let never_finished = record.phase == TorboxJobPhase::Failed && !record.torbox_finished();
    let can_remove = if seeding_ended.is_some() || never_finished {
        Some(true)
    } else if record.never_remove && !record.has_seed_goal() {
        // TorBox was asked to seed with no goal to reach: it keeps seeding,
        // so nothing TorBox reports would make it removable.
        downloaded.then_some(false)
    } else if !record.has_seed_goal() {
        is_private.and(downloaded.then_some(true))
    } else {
        snapshot
            .filter(|snapshot| snapshot.downloaded)
            .map(|snapshot| !snapshot.state.is_seeding())
    };
    DownloadSeedingSnapshot {
        can_remove,
        can_move_files: engine
            .map(|job| job.state == HttpJobState::Completed)
            .or(record.fetch_completed.then_some(true)),
        seed_ratio: snapshot.and_then(|snapshot| snapshot.ratio),
        seed_time_seconds: None,
        is_private,
        uploaded_bytes: None,
        completed_at: record
            .remote_finished_at
            .map(|at: DateTime<Utc>| at.to_rfc3339()),
        torrent_gone: seeding_ended == Some(SeedingEnd::Gone),
        seed_goal_ratio: record.seed_goal_ratio,
        seed_goal_seconds: record.seed_goal_seconds,
        never_remove: false,
    }
}

fn is_engine_not_found(error: &AppError) -> bool {
    HttpDownloadReason::of(error) == Some(HttpDownloadReason::DownloadNotFound)
}

#[async_trait]
impl DownloadClient for TorboxDownloadClient {
    async fn submit_download(
        &self,
        request: &DownloadClientAddRequest,
    ) -> AppResult<DownloadGrabResult> {
        self.submit(request).await
    }

    /// The host removes the fetched files itself; TorBox's copy goes with
    /// the item when the job is removed.
    fn supports_native_data_removal(&self) -> bool {
        false
    }

    /// The records are the client's complete account of its jobs, so a job
    /// missing from them is absent.
    async fn observe_download(
        &self,
        locator: &ClientJobLocator,
        _history_offset: usize,
    ) -> AppResult<DownloadClientObservation> {
        Ok(match self.observe(locator.item_id.as_str()).await? {
            Some(item) => DownloadClientObservation::Present(Box::new(item)),
            None => DownloadClientObservation::Absent,
        })
    }

    async fn list_queue(&self) -> AppResult<Vec<DownloadQueueItem>> {
        self.listing(|record, job| match record.phase {
            TorboxJobPhase::Submitting | TorboxJobPhase::Remote => true,
            TorboxJobPhase::Fetching => job.is_some_and(|job| !job.state.is_terminal()),
            TorboxJobPhase::Failed => false,
        })
        .await
    }

    async fn list_queue_for_title(&self, title_id: &str) -> AppResult<Vec<DownloadQueueItem>> {
        let mut items = self.list_queue().await?;
        items.retain(|item| item.title_id.as_deref() == Some(title_id));
        Ok(items)
    }

    async fn list_history(&self) -> AppResult<Vec<DownloadQueueItem>> {
        let mut items = self
            .listing(|record, job| match record.phase {
                TorboxJobPhase::Failed => true,
                TorboxJobPhase::Fetching => {
                    job.map_or(record.fetch_completed, |job| job.state.is_terminal())
                }
                _ => false,
            })
            .await?;
        items.sort_by(|a, b| b.last_updated_at.cmp(&a.last_updated_at));
        Ok(items)
    }

    async fn list_completed_downloads(&self) -> AppResult<Vec<CompletedDownload>> {
        self.runtime.ensure_loaded().await?;
        let fetching: HashMap<String, (String, TorboxItemKind)> = {
            let state = self.runtime.state.lock().await;
            state
                .records
                .iter()
                .filter(|record| record.phase == TorboxJobPhase::Fetching)
                .filter_map(|record| {
                    Some((
                        record.engine_job_id.clone()?,
                        (record.id.clone(), record.kind),
                    ))
                })
                .collect()
        };
        if fetching.is_empty() {
            return Ok(Vec::new());
        }
        let mut jobs: Vec<HttpJob> = self
            .runtime
            .engine
            .jobs_where(|job| {
                job.state == HttpJobState::Completed && fetching.contains_key(&job.id)
            })
            .await?
            .into_iter()
            .map(|(job, _)| job)
            .collect();
        jobs.sort_by_key(|job| std::cmp::Reverse(job.completed_at));
        let finished: Vec<&str> = jobs
            .iter()
            .filter_map(|job| fetching.get(&job.id).map(|(id, _)| id.as_str()))
            .collect();
        self.runtime.note_fetches_completed(&finished).await?;
        Ok(jobs
            .iter()
            .filter_map(|job| {
                let (id, kind) = fetching.get(&job.id)?;
                let mut completed = completed_download_for(job, CLIENT_TYPE)?;
                completed.download_client_item_id = id.clone();
                completed.client_job_protocol = Some(job_protocol(*kind));
                Some(completed)
            })
            .collect())
    }

    /// Pauses the local fetch while it runs, or a usenet download TorBox
    /// still works on. Nothing else can be paused: TorBox offers no pause
    /// for torrents, so a finished torrent it seeds cannot be stopped here.
    async fn pause_queue_item(&self, id: &str) -> AppResult<()> {
        let record = self.known_record(id).await?;
        let unsupported = || {
            AppError::validation_refused(
                TorboxRefusal::ActionUnsupported,
                "TorBox cannot pause this download at this stage",
            )
        };
        match (
            record.phase,
            record.engine_job_id.as_deref(),
            record.torbox_id,
        ) {
            (TorboxJobPhase::Fetching, _, _) if record.fetch_completed => Err(unsupported()),
            // A fetch that has ended, or that the engine has forgotten,
            // has nothing left to pause.
            (TorboxJobPhase::Fetching, Some(engine_id), _) => {
                self.runtime.engine.pause(engine_id).await.map_err(|error| {
                    if HttpDownloadReason::of(&error) == Some(HttpDownloadReason::NotPausable)
                        || is_engine_not_found(&error)
                    {
                        unsupported()
                    } else {
                        error
                    }
                })
            }
            (TorboxJobPhase::Remote, _, Some(torbox_id))
                if record.kind == TorboxItemKind::Usenet =>
            {
                self.runtime
                    .api()
                    .pause_usenet(torbox_id)
                    .await
                    .map_err(TorboxError::into_app_error)
            }
            _ => Err(unsupported()),
        }
    }

    async fn resume_queue_item(&self, id: &str) -> AppResult<()> {
        let record = self.known_record(id).await?;
        match (
            record.phase,
            record.engine_job_id.as_deref(),
            record.torbox_id,
        ) {
            (TorboxJobPhase::Fetching, Some(engine_id), _) => {
                self.runtime.engine.resume(engine_id).await
            }
            (TorboxJobPhase::Remote, _, Some(torbox_id)) => self
                .runtime
                .api()
                .resume(record.kind, torbox_id)
                .await
                .map_err(TorboxError::into_app_error),
            _ => Err(AppError::validation_refused(
                TorboxRefusal::ActionUnsupported,
                "TorBox cannot resume this download at this stage",
            )),
        }
    }

    /// Deletes the one TorBox item this job created, by the id recorded for
    /// it, then drops the job. The fetched files stay where they are;
    /// `remove_data` is not honored here.
    async fn delete_queue_item(
        &self,
        id: &str,
        _is_history: bool,
        _remove_data: bool,
    ) -> AppResult<()> {
        let record = self.known_record(id).await?;
        // A create that may still make an item: mark the job removed, and the
        // item is deleted once its id is known.
        if record.phase == TorboxJobPhase::Submitting {
            {
                let mut state = self.runtime.state.lock().await;
                if let Some(record) = state.records.iter_mut().find(|record| record.id == id) {
                    record.cancelled = true;
                    record.updated_at = Utc::now();
                }
            }
            self.runtime.persist().await?;
            self.runtime.wake.notify_one();
            return Ok(());
        }
        if let Some(torbox_id) = record.torbox_id {
            delete_or_confirm_gone(&self.runtime.api(), record.kind, torbox_id)
                .await
                .map_err(TorboxError::into_app_error)?;
        }
        if let Some(engine_id) = record.engine_job_id.as_deref() {
            match self.runtime.engine.remove(engine_id, false).await {
                Ok(()) => {}
                Err(error) if is_engine_not_found(&error) => {}
                Err(error) => return Err(error),
            }
        }
        {
            let mut state = self.runtime.state.lock().await;
            state.records.retain(|other| other.id != id);
            state.snapshots.remove(id);
            state.seeding_ended.remove(id);
        }
        self.runtime.persist().await?;
        self.runtime.wake.notify_one();
        Ok(())
    }

    fn reads_client_status(&self) -> bool {
        true
    }

    async fn get_client_status(&self) -> AppResult<scryer_application::DownloadClientStatus> {
        self.runtime.ensure_loaded().await?;
        Ok(scryer_application::DownloadClientStatus {
            version: None,
            is_localhost: Some(true),
            remote_output_roots: vec![self.runtime.download_dir.to_string_lossy().into_owned()],
            removes_completed_downloads: Some(false),
            sorting_mode: None,
            warnings: Vec::new(),
        })
    }

    async fn test_connection(&self) -> AppResult<String> {
        let api = self.runtime.api();
        let user = api.user_me().await.map_err(TorboxError::into_app_error)?;
        check_account_lists(&api).await?;
        check_download_dir(&self.runtime.download_dir).await?;
        self.runtime.engine.check_writable().await?;
        Ok(match user.plan {
            Some(plan) => format!("TorBox ({plan:?} plan)"),
            None => "TorBox".to_string(),
        })
    }
}

impl TorboxDownloadClient {
    async fn known_record(&self, id: &str) -> AppResult<TorboxJobRecord> {
        self.runtime.ensure_loaded().await?;
        self.runtime.record(id).await.ok_or_else(|| {
            AppError::not_found_reason(
                TorboxRefusal::JobNotFound,
                format!("the TorBox client has no download {id}"),
            )
        })
    }
}

/// The connection test for a configuration that may not be saved yet: the
/// token is accepted, the account may list its items, and the download
/// directory is usable.
pub(crate) async fn test_unsaved_config(
    config_json: &str,
    http_client: reqwest::Client,
) -> AppResult<()> {
    let settings = TorboxSettings::from_config_json(config_json)?;
    test_unsaved_config_with(config_json, TorboxApi::new(http_client, settings.token())).await
}

/// [`test_unsaved_config`] against a given API client.
pub(crate) async fn test_unsaved_config_with(config_json: &str, api: TorboxApi) -> AppResult<()> {
    crate::downloads::clients::http::owned::test_http_download_dir(config_json).await?;
    api.user_me().await.map_err(TorboxError::into_app_error)?;
    check_account_lists(&api).await
}

/// One item of the account's torrent list: an account whose plan lapsed
/// still answers `user/me`, and is refused here.
async fn check_account_lists(api: &TorboxApi) -> AppResult<()> {
    api.list(
        TorboxItemKind::Torrent,
        TorboxListQuery {
            limit: Some(1),
            ..TorboxListQuery::default()
        },
    )
    .await
    .map(|_| ())
    .map_err(TorboxError::into_app_error)
}
