//! Services: the loops that run for the life of the process. Each one has a
//! state held in memory only (idle, working, waiting or failing), when it
//! last did work, when it next wakes on its own, its last error, and the run
//! it is working on. Nothing here is stored, and a call that changes nothing
//! announces nothing, so a loop that finds nothing to do on a tick costs no
//! write and no event. A discrete piece of work a loop does registers as a
//! job run; the service only points at it.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use chrono::{DateTime, Utc};
use tokio::sync::broadcast;

/// A loop that runs for the life of the process.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ServiceKey {
    /// The background wanted walk: failure checks and searches for wanted
    /// items.
    WantedWalk,
    /// Title metadata hydration from the metadata gateway.
    TitleHydration,
    /// The poster overlay worker.
    PosterOverlays,
    /// Media-server playback reconciliation.
    MediaServerPlayback,
    /// Polls the download clients for queue and history.
    DownloadQueue,
    /// Keeps the realtime bridge to a primary Weaver client.
    WeaverBridge,
    /// Starts the built-in scheduled jobs when they are due.
    JobScheduler,
    /// Starts the background library refreshes when they are due.
    LibraryRefresh,
    /// Starts artwork encoding in its nightly window.
    ArtworkSchedule,
    /// Starts the full-hash backfill in its window.
    FullHashBackfill,
    /// Starts the subtitle search when it is due.
    SubtitleSchedule,
    /// Starts the automatic backup when it is due.
    AutoBackupSchedule,
    /// Starts the nightly image subtitle OCR when it is due.
    SubtitleOcrSchedule,
    /// Starts scheduled user scripts.
    CustomJobSchedule,
    /// Runs queued manual imports.
    ManualImports,
    /// Runs queued removals from download clients.
    DownloadDeletes,
    /// Delivers notifications for new events.
    Notifications,
    /// Keeps the navigation badge counts current.
    NavigationBadges,
    /// Samples free space on the library roots.
    StorageCapacity,
    /// Checks playback for lifecycle rules.
    LifecyclePlaybackWatch,
    /// Watches the async runtime and the database pool.
    RuntimeHealth,
    /// Saves image sources and trims the image cache.
    ImageCache,
}

impl ServiceKey {
    pub const ALL: [Self; 22] = [
        Self::WantedWalk,
        Self::TitleHydration,
        Self::PosterOverlays,
        Self::MediaServerPlayback,
        Self::DownloadQueue,
        Self::WeaverBridge,
        Self::JobScheduler,
        Self::LibraryRefresh,
        Self::ArtworkSchedule,
        Self::FullHashBackfill,
        Self::SubtitleSchedule,
        Self::AutoBackupSchedule,
        Self::SubtitleOcrSchedule,
        Self::CustomJobSchedule,
        Self::ManualImports,
        Self::DownloadDeletes,
        Self::Notifications,
        Self::NavigationBadges,
        Self::StorageCapacity,
        Self::LifecyclePlaybackWatch,
        Self::RuntimeHealth,
        Self::ImageCache,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::WantedWalk => "wanted_walk",
            Self::TitleHydration => "title_hydration",
            Self::PosterOverlays => "poster_overlays",
            Self::MediaServerPlayback => "media_server_playback",
            Self::DownloadQueue => "download_queue",
            Self::WeaverBridge => "weaver_bridge",
            Self::JobScheduler => "job_scheduler",
            Self::LibraryRefresh => "library_refresh",
            Self::ArtworkSchedule => "artwork_schedule",
            Self::FullHashBackfill => "full_hash_backfill",
            Self::SubtitleSchedule => "subtitle_schedule",
            Self::AutoBackupSchedule => "auto_backup_schedule",
            Self::SubtitleOcrSchedule => "subtitle_ocr_schedule",
            Self::CustomJobSchedule => "custom_job_schedule",
            Self::ManualImports => "manual_imports",
            Self::DownloadDeletes => "download_deletes",
            Self::Notifications => "notifications",
            Self::NavigationBadges => "navigation_badges",
            Self::StorageCapacity => "storage_capacity",
            Self::LifecyclePlaybackWatch => "lifecycle_playback_watch",
            Self::RuntimeHealth => "runtime_health",
            Self::ImageCache => "image_cache",
        }
    }
}

/// What a service is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ServiceState {
    /// Nothing to do; it waits for a signal or its next wake.
    Idle,
    /// Doing work now.
    Working,
    /// Has work but is held back (a library scan owns the facet, an RSS sync
    /// is running, or the rest after the last pass has not passed).
    Waiting,
    /// Its last attempt failed; it tries again at its next wake.
    Failing,
}

impl ServiceState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Working => "working",
            Self::Waiting => "waiting",
            Self::Failing => "failing",
        }
    }
}

/// One service as clients see it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ServiceStatus {
    pub key: ServiceKey,
    pub state: ServiceState,
    /// When it last started or finished a piece of work.
    pub last_activity_at: Option<DateTime<Utc>>,
    /// When it next wakes on its own, where that time is known. A loop that
    /// also wakes on a signal may wake sooner.
    pub next_wake_at: Option<DateTime<Utc>>,
    /// The last failure, while it is failing.
    pub last_error: Option<String>,
    /// The run it is working on, when that work registered as a run.
    pub active_run_id: Option<String>,
}

impl ServiceStatus {
    fn new(key: ServiceKey) -> Self {
        Self {
            key,
            state: ServiceState::Idle,
            last_activity_at: None,
            next_wake_at: None,
            last_error: None,
            active_run_id: None,
        }
    }
}

/// The services of this process, in memory.
#[derive(Clone)]
pub struct ServiceTracker {
    services: Arc<Mutex<BTreeMap<ServiceKey, ServiceStatus>>>,
    /// Workers in flight of services that several workers share. Taken
    /// before `services`, never after it.
    shared: Arc<Mutex<BTreeMap<ServiceKey, SharedWork>>>,
    broadcast: broadcast::Sender<ServiceStatus>,
}

/// The workers of a shared service that are working, and the last failure
/// among those that ended since it was last idle.
#[derive(Default)]
struct SharedWork {
    workers: usize,
    error: Option<String>,
}

impl Default for ServiceTracker {
    fn default() -> Self {
        Self::new()
    }
}

impl ServiceTracker {
    pub fn new() -> Self {
        let (broadcast, _) = broadcast::channel(64);
        Self {
            services: Arc::new(Mutex::new(BTreeMap::new())),
            shared: Arc::new(Mutex::new(BTreeMap::new())),
            broadcast,
        }
    }

    /// Every service that has started, in key order.
    pub fn list(&self) -> Vec<ServiceStatus> {
        self.lock().values().cloned().collect()
    }

    pub fn get(&self, key: ServiceKey) -> Option<ServiceStatus> {
        self.lock().get(&key).cloned()
    }

    /// Changes to any service, one status per change.
    pub fn subscribe(&self) -> broadcast::Receiver<ServiceStatus> {
        self.broadcast.subscribe()
    }

    /// Catch up a subscriber that lagged: drop the changes still queued for
    /// it, which all came before this read, and hand back every service as
    /// it is now. Sent in place of the skipped changes, this leaves the
    /// subscriber with the current state of every service.
    pub fn resync_after_lag(
        &self,
        receiver: &mut broadcast::Receiver<ServiceStatus>,
    ) -> Vec<ServiceStatus> {
        while let Ok(_) | Err(broadcast::error::TryRecvError::Lagged(_)) = receiver.try_recv() {}
        self.list()
    }

    /// Enter a service when its loop starts. It starts idle.
    pub fn register(&self, key: ServiceKey) {
        self.update(key, |_| {});
    }

    /// The service started a piece of work, registered as `run_id` when it
    /// has one.
    pub fn working(&self, key: ServiceKey, run_id: Option<&str>) {
        let now = Utc::now();
        self.update(key, |status| {
            status.state = ServiceState::Working;
            status.last_activity_at = Some(now);
            status.next_wake_at = None;
            status.last_error = None;
            status.active_run_id = run_id.map(str::to_string);
        });
    }

    /// The service finished a piece of work and is idle until `next_wake_at`
    /// or a signal.
    pub fn finished(&self, key: ServiceKey, next_wake_at: Option<DateTime<Utc>>) {
        let now = Utc::now();
        self.update(key, |status| {
            status.state = ServiceState::Idle;
            status.last_activity_at = Some(now);
            status.next_wake_at = next_wake_at;
            status.last_error = None;
            status.active_run_id = None;
        });
    }

    /// The service is doing work that registers no run, such as a poll with
    /// work in hand. Changes nothing while it is already working, so a loop
    /// that stays busy costs one announcement, not one per tick.
    pub fn busy(&self, key: ServiceKey) {
        let now = Utc::now();
        self.update(key, |status| {
            if status.state == ServiceState::Working && status.active_run_id.is_none() {
                return;
            }
            status.state = ServiceState::Working;
            status.last_activity_at = Some(now);
            status.next_wake_at = None;
            status.last_error = None;
            status.active_run_id = None;
        });
    }

    /// A scheduler is idle until `next_wake_at`. Unlike [`Self::idle`] it
    /// also moves the wake of a service that is already idle, which a
    /// scheduler does once per schedule change, not per tick.
    pub fn scheduled(&self, key: ServiceKey, next_wake_at: Option<DateTime<Utc>>) {
        self.update(key, |status| {
            if status.state != ServiceState::Idle {
                status.state = ServiceState::Idle;
                status.last_error = None;
                status.active_run_id = None;
            }
            status.next_wake_at = next_wake_at;
        });
    }

    /// The service found nothing to do. Changes nothing unless it was in
    /// another state, so an idle tick costs nothing.
    pub fn idle(&self, key: ServiceKey, next_wake_at: Option<DateTime<Utc>>) {
        self.transition(key, ServiceState::Idle, None, next_wake_at);
    }

    /// The service has work but is held back until `next_wake_at` or a
    /// signal. Changes nothing while it is already waiting.
    pub fn waiting(&self, key: ServiceKey, next_wake_at: Option<DateTime<Utc>>) {
        self.transition(key, ServiceState::Waiting, None, next_wake_at);
    }

    /// The service's last attempt failed. Changes nothing while it is already
    /// failing with the same error, so a retry that fails again the same way
    /// costs nothing.
    pub fn failing(&self, key: ServiceKey, error: &str, next_wake_at: Option<DateTime<Utc>>) {
        self.transition(
            key,
            ServiceState::Failing,
            Some(error.to_string()),
            next_wake_at,
        );
    }

    /// One of the workers of a service that several workers share started a
    /// piece of work. The service is working while any of them is.
    pub fn shared_busy(&self, key: ServiceKey) {
        let mut shared = self.lock_shared();
        let work = shared.entry(key).or_default();
        if work.workers == 0 {
            work.error = None;
        }
        work.workers += 1;
        self.busy(key);
    }

    /// One of the workers of a shared service ended its piece of work, with
    /// its error when it failed. The service turns idle, or failing with the
    /// last error among them, only once none of them is working.
    pub fn shared_done(&self, key: ServiceKey, error: Option<&str>) {
        let mut shared = self.lock_shared();
        let work = shared.entry(key).or_default();
        work.workers = work.workers.saturating_sub(1);
        if let Some(error) = error {
            work.error = Some(error.to_string());
        }
        if work.workers > 0 {
            return;
        }
        match work.error.take() {
            Some(error) => self.failing(key, &error, None),
            None => self.finished(key, None),
        }
    }

    /// Move the service's own next wake, leaving its state alone.
    pub fn set_next_wake(&self, key: ServiceKey, next_wake_at: Option<DateTime<Utc>>) {
        self.update(key, |status| status.next_wake_at = next_wake_at);
    }

    fn transition(
        &self,
        key: ServiceKey,
        state: ServiceState,
        last_error: Option<String>,
        next_wake_at: Option<DateTime<Utc>>,
    ) {
        self.update(key, |status| {
            if status.state == state && status.last_error == last_error {
                return;
            }
            status.state = state;
            status.last_error = last_error;
            status.next_wake_at = next_wake_at;
            status.active_run_id = None;
        });
    }

    fn update(&self, key: ServiceKey, change: impl FnOnce(&mut ServiceStatus)) {
        let changed = {
            let mut services = self.lock();
            let mut inserted = false;
            let status = services.entry(key).or_insert_with(|| {
                inserted = true;
                ServiceStatus::new(key)
            });
            let before = status.clone();
            change(status);
            (inserted || *status != before).then(|| status.clone())
        };
        if let Some(status) = changed {
            let _ = self.broadcast.send(status);
        }
    }

    fn lock_shared(&self) -> std::sync::MutexGuard<'_, BTreeMap<ServiceKey, SharedWork>> {
        self.shared
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, BTreeMap<ServiceKey, ServiceStatus>> {
        self.services
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }
}

/// Register a run for a piece of work a service is about to do, and mark the
/// service working on it. `cancellation` is the token the work already stops
/// at; work without one is not cancellable. The work runs the same way when
/// the run cannot be stored, so a failure here is logged and yields no run.
pub(crate) async fn start_service_run(
    app: &crate::AppUseCase,
    service: ServiceKey,
    job_key: crate::JobKey,
    trigger_source: crate::JobTriggerSource,
    cancellation: Option<tokio_util::sync::CancellationToken>,
) -> Option<crate::JobRunHandle> {
    let mut registration = crate::JobRunRegistration::new(
        job_key,
        trigger_source,
        crate::domain_events::DomainEventActor::system(),
    );
    if let Some(token) = cancellation {
        registration = registration.cancellation(token).cancellable();
    }
    let tracker = &app.runtime.jobs.service_tracker;
    match app.register_job_run(registration).await {
        Ok(handle) => {
            tracker.working(service, Some(handle.id()));
            Some(handle)
        }
        Err(error) => {
            tracing::warn!(
                service = service.as_str(),
                job_key = job_key.as_str(),
                %error,
                "could not record the service's job run"
            );
            tracker.working(service, None);
            None
        }
    }
}

/// End a service's run with its outcome.
pub(crate) async fn finish_service_run(
    handle: Option<crate::JobRunHandle>,
    outcome: crate::JobRunOutcome,
) {
    let Some(handle) = handle else {
        return;
    };
    let run_id = handle.id().to_string();
    if let Err(error) = handle.finish(outcome).await {
        tracing::warn!(%run_id, %error, "could not end the service's job run");
    }
}

/// Convert a monotonic deadline to the wall-clock time clients are shown.
pub(crate) fn wall_clock_at(deadline: tokio::time::Instant) -> Option<DateTime<Utc>> {
    let wait = deadline.saturating_duration_since(tokio::time::Instant::now());
    chrono::Duration::from_std(wait)
        .ok()
        .map(|wait| Utc::now() + wait)
}

#[cfg(all(test, unit_test_group = "1"))]
mod tests {
    use super::*;

    fn drain(receiver: &mut broadcast::Receiver<ServiceStatus>) -> Vec<ServiceStatus> {
        let mut seen = Vec::new();
        while let Ok(status) = receiver.try_recv() {
            seen.push(status);
        }
        seen
    }

    #[test]
    fn a_call_that_changes_nothing_announces_nothing() {
        let tracker = ServiceTracker::new();
        let mut receiver = tracker.subscribe();
        tracker.register(ServiceKey::TitleHydration);
        assert_eq!(drain(&mut receiver).len(), 1);

        // Idle ticks of an idle service.
        for _ in 0..3 {
            tracker.idle(ServiceKey::TitleHydration, None);
        }
        tracker.register(ServiceKey::TitleHydration);
        assert!(drain(&mut receiver).is_empty());

        // A failure is announced once, however often it repeats.
        for _ in 0..3 {
            tracker.failing(ServiceKey::TitleHydration, "gateway down", None);
        }
        let seen = drain(&mut receiver);
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].state, ServiceState::Failing);
        assert_eq!(seen[0].last_error.as_deref(), Some("gateway down"));

        // A different failure, and the way back to idle, are announced.
        tracker.failing(ServiceKey::TitleHydration, "store down", None);
        tracker.idle(ServiceKey::TitleHydration, None);
        let seen = drain(&mut receiver);
        assert_eq!(
            seen.iter().map(|status| status.state).collect::<Vec<_>>(),
            vec![ServiceState::Failing, ServiceState::Idle]
        );
        assert_eq!(seen[1].last_error, None);
    }

    #[test]
    fn work_points_at_its_run_and_records_the_activity() {
        let tracker = ServiceTracker::new();
        tracker.register(ServiceKey::WantedWalk);
        tracker.working(ServiceKey::WantedWalk, Some("run-synthetic"));
        let working = tracker.get(ServiceKey::WantedWalk).unwrap();
        assert_eq!(working.state, ServiceState::Working);
        assert_eq!(working.active_run_id.as_deref(), Some("run-synthetic"));
        assert!(working.last_activity_at.is_some());

        let wake = Utc::now() + chrono::Duration::minutes(5);
        tracker.finished(ServiceKey::WantedWalk, Some(wake));
        let finished = tracker.get(ServiceKey::WantedWalk).unwrap();
        assert_eq!(finished.state, ServiceState::Idle);
        assert_eq!(finished.active_run_id, None);
        assert_eq!(finished.next_wake_at, Some(wake));
        assert!(finished.last_activity_at >= working.last_activity_at);
    }

    #[test]
    fn a_busy_poller_and_a_scheduler_announce_changes_only() {
        let tracker = ServiceTracker::new();
        tracker.register(ServiceKey::ManualImports);
        let mut receiver = tracker.subscribe();
        for _ in 0..3 {
            tracker.busy(ServiceKey::ManualImports);
        }
        tracker.idle(ServiceKey::ManualImports, None);
        tracker.idle(ServiceKey::ManualImports, None);
        let seen = drain(&mut receiver);
        assert_eq!(
            seen.iter().map(|status| status.state).collect::<Vec<_>>(),
            vec![ServiceState::Working, ServiceState::Idle]
        );
        assert!(seen[0].last_activity_at.is_some());

        tracker.register(ServiceKey::AutoBackupSchedule);
        drain(&mut receiver);
        let wake = Utc::now() + chrono::Duration::hours(6);
        tracker.scheduled(ServiceKey::AutoBackupSchedule, Some(wake));
        tracker.scheduled(ServiceKey::AutoBackupSchedule, Some(wake));
        let seen = drain(&mut receiver);
        assert_eq!(seen.len(), 1);
        assert_eq!(seen[0].state, ServiceState::Idle);
        assert_eq!(seen[0].next_wake_at, Some(wake));
    }

    #[test]
    fn a_lagged_subscriber_resyncs_to_every_service_as_it_is_now() {
        let tracker = ServiceTracker::new();
        let mut receiver = tracker.subscribe();
        tracker.register(ServiceKey::TitleHydration);
        // More changes than the channel holds, none of them read.
        for round in 0..40 {
            tracker.working(ServiceKey::WantedWalk, Some(&format!("run-{round}")));
            tracker.finished(ServiceKey::WantedWalk, None);
        }
        tracker.working(ServiceKey::WantedWalk, Some("run-last"));
        assert!(matches!(
            receiver.try_recv(),
            Err(broadcast::error::TryRecvError::Lagged(_))
        ));

        let resync = tracker.resync_after_lag(&mut receiver);
        assert_eq!(resync, tracker.list());
        assert_eq!(
            tracker
                .get(ServiceKey::WantedWalk)
                .and_then(|status| status.active_run_id),
            Some("run-last".to_string())
        );
        assert!(
            drain(&mut receiver).is_empty(),
            "the stale queued changes are dropped"
        );
    }

    #[test]
    fn a_shared_service_stays_working_until_its_last_worker_ends() {
        let tracker = ServiceTracker::new();
        tracker.register(ServiceKey::LibraryRefresh);
        let mut receiver = tracker.subscribe();
        tracker.shared_busy(ServiceKey::LibraryRefresh);
        tracker.shared_busy(ServiceKey::LibraryRefresh);
        tracker.shared_busy(ServiceKey::LibraryRefresh);

        // Two of three end, one of them failing: still working.
        tracker.shared_done(ServiceKey::LibraryRefresh, None);
        tracker.shared_done(ServiceKey::LibraryRefresh, Some("store down"));
        let state = tracker.get(ServiceKey::LibraryRefresh).unwrap();
        assert_eq!(state.state, ServiceState::Working);

        // The last one ends: failing with the error seen in the round.
        tracker.shared_done(ServiceKey::LibraryRefresh, None);
        let seen = drain(&mut receiver);
        assert_eq!(
            seen.iter().map(|status| status.state).collect::<Vec<_>>(),
            vec![ServiceState::Working, ServiceState::Failing]
        );
        assert_eq!(seen[1].last_error.as_deref(), Some("store down"));

        // A clean round after it ends idle; the old error is gone.
        tracker.shared_busy(ServiceKey::LibraryRefresh);
        tracker.shared_done(ServiceKey::LibraryRefresh, None);
        let state = tracker.get(ServiceKey::LibraryRefresh).unwrap();
        assert_eq!(state.state, ServiceState::Idle);
        assert_eq!(state.last_error, None);
    }

    #[test]
    fn services_list_in_key_order() {
        let tracker = ServiceTracker::new();
        for key in ServiceKey::ALL.into_iter().rev() {
            tracker.register(key);
        }
        assert_eq!(
            tracker
                .list()
                .into_iter()
                .map(|status| status.key)
                .collect::<Vec<_>>(),
            ServiceKey::ALL.to_vec()
        );
    }
}
