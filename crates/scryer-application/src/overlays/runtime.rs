use std::collections::BTreeSet;
use std::time::Duration;

use chrono::{DateTime, Local, TimeDelta, TimeZone, Utc};
use scryer_domain::{DomainEvent, DomainEventFilter, DomainEventPayload, DomainEventType};
use tokio_util::sync::CancellationToken;

use crate::catalog::title_images::next_artwork_window;
use crate::jobs::services::{finish_service_run, start_service_run, wall_clock_at};
use crate::{
    AppUseCase, JobKey, JobRunOutcome, JobRunStatus, JobTriggerSource, ServiceKey, ServiceTracker,
};

pub(crate) const POSTER_OVERLAY_SUBSCRIBER: &str = "poster_overlays";
const OVERLAY_EVENT_BATCH_LIMIT: usize = 500;
const OVERLAY_EVENT_RETRY_DELAY: Duration = Duration::from_secs(30);

/// Events after which a title's badges or existence may have changed. Probe
/// data lands with `MediaFileAnalyzed`, not with the import itself. A
/// lifecycle deletion date that moved, appeared or went away, and the local
/// midnight that moves every countdown on, change the countdown badge. A
/// presented poster that changed is the image the overlay is drawn on.
const POSTER_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::MediaFileAnalyzed,
    DomainEventType::MediaFileImported,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileDeleted,
    DomainEventType::MediaFileRestored,
    DomainEventType::TitleDeleted,
    DomainEventType::LifecycleDeletionDatesChanged,
    DomainEventType::TitleArtworkChanged,
];

/// Events after which an episode of the named title may have gained a
/// file, so may now want its master: an import, a file found by a
/// scan, an upgrade, a restore from the recycle bin, and a file moved to
/// other episodes.
const MASTER_EVENT_TYPES: &[DomainEventType] = &[
    DomainEventType::ImportCompleted,
    DomainEventType::MediaFileAnalyzed,
    DomainEventType::MediaFileUpgraded,
    DomainEventType::MediaFileRestored,
    DomainEventType::MediaFileReassigned,
];

/// Every event the worker reads: those of posters and of masters.
fn overlay_event_types() -> Vec<DomainEventType> {
    let mut types = POSTER_EVENT_TYPES.to_vec();
    for event_type in MASTER_EVENT_TYPES {
        if !types.contains(event_type) {
            types.push(*event_type);
        }
    }
    types
}

/// The posters a batch of events asks to be brought up to date.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct OverlayEventScope {
    /// Titles named by an event.
    pub(crate) titles: BTreeSet<String>,
    /// Libraries whose every title is checked: a deletion-date change that
    /// named its library but not its titles.
    pub(crate) libraries: BTreeSet<String>,
    /// Every title: a deletion-date change that named no library.
    pub(crate) everything: bool,
    /// Titles whose episodes' masters are asked for. Kept apart from the
    /// posters' titles: an event that changes no poster draws none.
    pub(crate) master_titles: BTreeSet<String>,
    /// Titles some of whose files were removed: masters of their episodes
    /// left with no file go. The catalog decides, not the event.
    pub(crate) cleanup_titles: BTreeSet<String>,
    /// Titles deleted: their master files go.
    pub(crate) deleted_titles: BTreeSet<String>,
}

impl OverlayEventScope {
    pub(crate) fn add(&mut self, event: &DomainEvent) {
        self.add_payload(event.title_id.as_deref(), &event.payload);
    }

    fn add_payload(&mut self, title_id: Option<&str>, payload: &DomainEventPayload) {
        let event_type = payload.event_type();
        self.add_master_title(title_id, event_type);
        if !POSTER_EVENT_TYPES.contains(&event_type) {
            return;
        }
        match payload {
            DomainEventPayload::LifecycleDeletionDatesChanged(data) => {
                if !data.title_ids.is_empty() {
                    self.titles.extend(data.title_ids.iter().cloned());
                } else if let Some(library_id) = &data.library_id {
                    self.libraries.insert(library_id.clone());
                } else {
                    self.everything = true;
                }
            }
            // Overlays are drawn on the poster only; a new background
            // changes none of them.
            DomainEventPayload::TitleArtworkChanged(data) => {
                if data.kind == crate::TitleImageKind::Poster.as_str() {
                    self.titles.insert(data.title_id.clone());
                }
            }
            _ => {
                if let Some(title_id) = title_id {
                    self.titles.insert(title_id.to_string());
                }
            }
        }
    }

    fn add_master_title(&mut self, title_id: Option<&str>, event_type: DomainEventType) {
        let Some(title_id) = title_id else {
            return;
        };
        if MASTER_EVENT_TYPES.contains(&event_type) {
            self.master_titles.insert(title_id.to_string());
        }
        match event_type {
            DomainEventType::MediaFileDeleted => {
                self.cleanup_titles.insert(title_id.to_string());
            }
            DomainEventType::TitleDeleted => {
                self.deleted_titles.insert(title_id.to_string());
            }
            _ => {}
        }
    }

    fn has_poster_work(&self) -> bool {
        !self.titles.is_empty() || !self.libraries.is_empty() || self.everything
    }
}

/// Where the worker reads the event log from. The durable offset moves only
/// past events the worker acted on; this one also moves, in memory, past
/// events it has no use for, so a wake after other work does not re-read
/// that work's events.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct OverlayEventCursor {
    /// The next read starts after this sequence.
    offset: i64,
    /// The highest sequence announced as committed.
    high_water: i64,
    /// Whether a committed sequence implies every lower one is settled.
    in_order: bool,
}

impl OverlayEventCursor {
    fn new(offset: i64, in_order: bool) -> Self {
        Self {
            offset,
            high_water: offset,
            in_order,
        }
    }

    /// Note a committed sequence. Returns whether it lies past the offset.
    fn observe(&mut self, committed: i64) -> bool {
        self.high_water = self.high_water.max(committed);
        committed > self.offset
    }

    /// The high water a drain starting now may skip to once it reads
    /// nothing more. Only sequences announced before the drain's reads
    /// count: one announced during the drain may follow an event it missed.
    fn start_drain(&self) -> i64 {
        self.high_water
    }

    /// Record a drain that read every overlay event after the offset up to
    /// `drained_to` and then found none. Where sequences commit in order,
    /// nothing at or below `known` can still appear, so the offset moves
    /// past it too. Elsewhere a lower sequence may still commit, so the
    /// offset stays at the last event read.
    fn drained(&mut self, drained_to: i64, known: i64) {
        self.offset = if self.in_order {
            drained_to.max(known)
        } else {
            drained_to
        };
    }
}

/// Rebuild posters on import, analysis, upgrade and delete events, and run a
/// slow library-wide reconcile as a safety net (it is also the only way new
/// upstream artwork is noticed, since image refreshes emit no event). The
/// scheduled reconcile runs only in the nightly artwork window; a requested
/// rebuild runs at once.
pub async fn start_poster_overlay_worker(app: AppUseCase, token: CancellationToken) {
    let Some(overlays) = app.poster_overlays().cloned() else {
        return;
    };
    let repository = overlays.repository.clone();
    let events = app.services.events.domain_events.clone();
    let mut event_rx = app.runtime.events.domain_event_broadcast.subscribe();
    let services = app.runtime.jobs.service_tracker.clone();
    services.register(ServiceKey::PosterOverlays);

    let settings = repository.get_settings().await.unwrap_or_default();
    if let Err(error) = overlays.ensure_default_templates().await {
        tracing::warn!(%error, "failed to store the default overlay templates");
    }
    if let Err(error) = overlays.refresh_enabled_flag().await {
        tracing::warn!(%error, "failed to read poster overlay libraries");
    }

    // A fresh install starts at the head of the log: the nightly reconcile
    // covers everything that happened before.
    let last_sequence = match events
        .get_subscriber_offset(POSTER_OVERLAY_SUBSCRIBER)
        .await
    {
        Ok(0) => match events.latest_sequence().await {
            Ok(latest) => {
                let _ = events
                    .set_subscriber_offset(POSTER_OVERLAY_SUBSCRIBER, latest)
                    .await;
                latest
            }
            Err(_) => 0,
        },
        Ok(sequence) => sequence,
        Err(error) => {
            tracing::warn!(%error, "failed to load poster overlay event offset; starting at 0");
            0
        }
    };

    // Episode masters are fetched beside this loop, never inside it. The
    // loop stops with the worker.
    let masters_token = token.child_token();
    let _stop_masters = masters_token.clone().drop_guard();
    tokio::spawn(run_episode_masters(app.clone(), masters_token));

    let mut cursor = OverlayEventCursor::new(last_sequence, events.sequences_commit_in_order());
    let mut reconcile_every = Duration::from_secs(settings.reconcile_interval_seconds);
    // Never on startup: the first pass waits for the nightly window.
    let mut next_reconcile = next_reconcile_instant(&app, None);
    services.set_next_wake(ServiceKey::PosterOverlays, wall_clock_at(next_reconcile));
    advertise_next_pass(&app, next_reconcile).await;
    let mut poll_events = true;

    loop {
        if poll_events {
            let known = cursor.start_drain();
            let offset = cursor.offset;
            match drain_overlay_events(&app, offset).await {
                Ok(sequence) => {
                    cursor.drained(sequence, known);
                    poll_events = false;
                    // Events read past the offset are ones the worker acted on.
                    if sequence > offset {
                        services
                            .finished(ServiceKey::PosterOverlays, wall_clock_at(next_reconcile));
                    } else {
                        services.idle(ServiceKey::PosterOverlays, wall_clock_at(next_reconcile));
                    }
                }
                Err(error) => {
                    tracing::warn!(%error, "poster overlay event poll failed; will retry");
                    services.failing(
                        ServiceKey::PosterOverlays,
                        &error.to_string(),
                        wall_clock_at(tokio::time::Instant::now() + OVERLAY_EVENT_RETRY_DELAY),
                    );
                }
            }
        }

        let retry_at = poll_events.then(|| tokio::time::Instant::now() + OVERLAY_EVENT_RETRY_DELAY);
        // Plex changes held back by a maintenance window run when it ends.
        let plex_resume_at = overlays
            .plex_resume_at()
            .map(tokio::time::Instant::from_std);
        tokio::select! {
            _ = token.cancelled() => return,
            _ = tokio::time::sleep_until(next_reconcile) => {
                let mut pass = start_pass_run(&app, JobTriggerSource::ScheduledInterval).await;
                if pass.is_none() {
                    // The jobs view shows this visit in place of a run.
                    app.runtime
                        .jobs
                        .job_run_tracker
                        .record_idle_check(
                            JobKey::PosterOverlayReconcile,
                            app.runtime.environment.now(),
                        )
                        .await;
                }
                let reconciled = reconcile(&app, &mut pass).await;
                let collections = sync_collections(&app).await;
                if let Ok(settings) = repository.get_settings().await {
                    reconcile_every = Duration::from_secs(settings.reconcile_interval_seconds);
                }
                next_reconcile = next_reconcile_instant(&app, Some(reconcile_every));
                advertise_next_pass(&app, next_reconcile).await;
                end_pass_run(&services, pass, reconciled, collections, wall_clock_at(next_reconcile)).await;
            }
            _ = overlays.collections_wake.notified() => {
                services.working(ServiceKey::PosterOverlays, None);
                let _ = sync_collections(&app).await;
                services.finished(ServiceKey::PosterOverlays, wall_clock_at(next_reconcile));
            }
            _ = overlays.wake.notified() => {
                // A library-wide pass is recorded as a run, as a scheduled
                // one is. A pass over titles a scan asked for shows the
                // worker working, in memory only. A wake with nothing asked
                // runs neither and changes nothing.
                let library_wide = async {
                    let mut pass = start_pass_run(&app, JobTriggerSource::SystemInternal).await;
                    let reconciled = reconcile(&app, &mut pass).await;
                    // Run by hand, the safety-net check does all a scheduled
                    // one does.
                    let by_hand = pass.as_ref().is_some_and(|run| {
                        run.record().trigger_source == JobTriggerSource::Manual
                    });
                    let collections = if by_hand {
                        sync_collections(&app).await
                    } else {
                        None
                    };
                    end_pass_run(&services, pass, reconciled, collections, wall_clock_at(next_reconcile)).await;
                };
                let titles_ran = std::sync::atomic::AtomicBool::new(false);
                let titles_pass = || {
                    titles_ran.store(true, std::sync::atomic::Ordering::Relaxed);
                    services.working(ServiceKey::PosterOverlays, None);
                    app.overlay_pass()
                };
                if let Some(summary) = overlays
                    .run_requested_pass(library_wide, titles_pass)
                    .await
                    && summary.items.badged > 0
                {
                    tracing::info!(
                        badged = summary.items.badged,
                        "pushed season and episode images of the titles asked for"
                    );
                }
                if titles_ran.load(std::sync::atomic::Ordering::Relaxed) {
                    services.finished(ServiceKey::PosterOverlays, wall_clock_at(next_reconcile));
                }
            }
            result = event_rx.recv() => match result {
                Ok(high_water) => poll_events = cursor.observe(high_water) || poll_events,
                Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => poll_events = true,
                Err(tokio::sync::broadcast::error::RecvError::Closed) => return,
            },
            _ = async {
                match plex_resume_at {
                    Some(deadline) => tokio::time::sleep_until(deadline).await,
                    None => std::future::pending::<()>().await,
                }
            } => {
                overlays.take_plex_resume_at();
                let mut pass = start_pass_run(&app, JobTriggerSource::SystemInternal).await;
                let reconciled = reconcile(&app, &mut pass).await;
                let collections = sync_collections(&app).await;
                end_pass_run(&services, pass, reconciled, collections, wall_clock_at(next_reconcile)).await;
            }
            _ = async {
                match retry_at {
                    Some(deadline) => tokio::time::sleep_until(deadline).await,
                    None => std::future::pending::<()>().await,
                }
            } => {}
        }
    }
}

/// When the next scheduled library-wide pass starts: inside the nightly
/// artwork window only, and no sooner than `every` after the last one. With
/// no last pass (startup) it is the next opening of the window, never now, so
/// a restart renders nothing on its own.
pub(crate) fn next_reconcile_at<T: TimeZone>(
    now: &DateTime<T>,
    every: Option<Duration>,
) -> Option<DateTime<Utc>> {
    match every {
        None => next_artwork_window(now, false),
        Some(every) => {
            let earliest = now.clone() + TimeDelta::from_std(every).ok()?;
            next_artwork_window(&earliest, true)
        }
    }
}

fn next_reconcile_instant(app: &AppUseCase, every: Option<Duration>) -> tokio::time::Instant {
    let now = app.runtime.environment.now().with_timezone(&Local);
    let wait = next_reconcile_at(&now, every)
        .and_then(|at| (at - now.with_timezone(&Utc)).to_std().ok())
        // A window that cannot be placed (a time zone with no valid hour for
        // days) is tried again a day later rather than run now.
        .unwrap_or(Duration::from_secs(24 * 60 * 60));
    tokio::time::Instant::now() + wait
}

/// Show the next scheduled pass on the jobs page. In memory only.
async fn advertise_next_pass(app: &AppUseCase, next_reconcile: tokio::time::Instant) {
    if let Some(at) = wall_clock_at(next_reconcile) {
        app.advertise_job_next_run_at(JobKey::PosterOverlayReconcile, at)
            .await;
    }
}

/// Why a library-wide pass failed: its error text and reason code.
pub(crate) struct PassFailure {
    pub(crate) error_text: String,
    pub(crate) reason: crate::reason_codes::CarriedReason,
}

/// One library-wide pass, leaving out facets turned off for the instance,
/// shown on `run` as it goes. Returns what it did, or why it failed.
async fn reconcile(
    app: &AppUseCase,
    run: &mut Option<crate::JobRunHandle>,
) -> Result<String, PassFailure> {
    let reconciling = app.reconcile_poster_overlays();
    let result = match (run.as_mut(), app.poster_overlays()) {
        (Some(handle), Some(overlays)) => {
            follow_pass(handle, overlays.subscribe_pass(), reconciling).await
        }
        _ => reconciling.await,
    };
    match result {
        Ok(summary) => Ok(format!(
            "rendered {}, unchanged {}, failed {}",
            summary.rendered, summary.unchanged, summary.failed
        )),
        Err(error) => {
            tracing::warn!(%error, "poster overlay reconcile failed");
            Err(PassFailure {
                error_text: error.to_string(),
                reason: crate::jobs::image_runs::failure_reason(&error),
            })
        }
    }
}

/// The episode master loop, stopping with `token`.
pub(crate) async fn run_episode_masters(app: AppUseCase, token: CancellationToken) {
    let Some(overlays) = app.poster_overlays().cloned() else {
        return;
    };
    overlays
        .run_episode_master_loop(
            || async {
                let pass = app.overlay_pass().await?;
                Ok(super::EpisodeMasterContext::of(&pass))
            },
            token.cancelled(),
        )
        .await;
}

/// The run's progress for a pass's counts.
fn pass_progress(pass: &super::PosterOverlayPassProgress) -> crate::JobRunProgress {
    crate::jobs::image_runs::progress(
        pass.processed as u64,
        Some(pass.total as u64),
        crate::JobProgressUnit::Titles,
        crate::jobs::image_runs::ImageJobPhase::Rendering,
    )
}

/// Await `work`, a library-wide pass, and show its counts on `handle` each
/// time they change. The handle stores them at a bounded rate; a pass that
/// ends cleanly holds its last counts for the run's end.
pub(crate) async fn follow_pass<T, E>(
    handle: &mut crate::JobRunHandle,
    mut pass: tokio::sync::watch::Receiver<super::PosterOverlayPassProgress>,
    work: impl std::future::Future<Output = Result<T, E>>,
) -> Result<T, E> {
    tokio::pin!(work);
    let mut following = true;
    loop {
        tokio::select! {
            biased;
            result = &mut work => {
                // Every pass that ends cleanly started its counts afresh, so
                // the counts it leaves are its own.
                if result.is_ok() {
                    handle.set_final_progress(pass_progress(&pass.borrow()));
                }
                return result;
            }
            changed = pass.changed(), if following => {
                if changed.is_err() {
                    following = false;
                    continue;
                }
                let current = pass.borrow_and_update().clone();
                if !current.running {
                    continue;
                }
                let progress = pass_progress(&current);
                if handle.record().activity.progress == progress {
                    continue;
                }
                // Storing the progress waits for the writer gate, which the
                // pass may hold between two statements of a transaction. The
                // pass is polled meanwhile, or neither ever finishes and every
                // write in the process waits behind them.
                let ended = {
                    let store = handle.set_progress(progress);
                    tokio::pin!(store);
                    tokio::select! {
                        biased;
                        () = &mut store => None,
                        result = &mut work => Some(result),
                    }
                };
                if let Some(result) = ended {
                    if result.is_ok() {
                        handle.set_final_progress(pass_progress(&pass.borrow()));
                    }
                    return result;
                }
            }
        }
    }
}

/// Mirror switched-on public lists into their Plex collections. Returns the
/// failure, if it failed.
async fn sync_collections(app: &AppUseCase) -> Option<String> {
    match app.sync_plex_list_collections().await {
        Ok(_) => None,
        Err(error) => {
            tracing::warn!(%error, "Plex list collection sync failed");
            Some(error.to_string())
        }
    }
}

/// Whether a library-wide pass may have anything to do: a library has
/// poster or episode overlays, posters show deletion dates, a title still shows an overlay its
/// library no longer has or carries a countdown alone, or a list is mirrored
/// into a Plex collection. Bounded reads only. It decides whether the pass
/// is recorded as a run, never whether the pass runs.
async fn overlay_pass_may_have_work(app: &AppUseCase) -> bool {
    let Some(overlays) = app.poster_overlays() else {
        return false;
    };
    if overlays
        .any_library_enabled
        .load(std::sync::atomic::Ordering::Relaxed)
        || overlays
            .any_episodes_enabled
            .load(std::sync::atomic::Ordering::Relaxed)
    {
        return true;
    }
    // A read that fails counts as work, so a failing pass is still shown.
    if app
        .posters_show_lifecycle_deletion_dates()
        .await
        .unwrap_or(true)
    {
        return true;
    }
    let repository = &overlays.repository;
    if repository
        .list_titles_to_unpresent(None, 1)
        .await
        .map_or(true, |page| !page.is_empty())
    {
        return true;
    }
    if repository
        .list_countdown_only_title_ids(None, None, 1)
        .await
        .map_or(true, |page| !page.is_empty())
    {
        return true;
    }
    repository
        .list_plex_collection_lists()
        .await
        .map_or(true, |lists| lists.iter().any(|list| list.enabled))
}

/// Register a library-wide pass as a run, when it may have work; a pass with
/// nothing to do runs the same way but records no run. A run an operator
/// started by hand is taken over instead, work or not. The pass has no point
/// it can stop at, so the run is not cancellable.
pub(crate) async fn start_pass_run(
    app: &AppUseCase,
    trigger_source: JobTriggerSource,
) -> Option<crate::JobRunHandle> {
    if let Some(handle) = match app.poster_overlays() {
        Some(overlays) => overlays.take_requested_run().await,
        None => None,
    } {
        app.runtime
            .jobs
            .service_tracker
            .working(ServiceKey::PosterOverlays, Some(handle.id()));
        return Some(handle);
    }
    if !overlay_pass_may_have_work(app).await {
        return None;
    }
    start_service_run(
        app,
        ServiceKey::PosterOverlays,
        JobKey::PosterOverlayReconcile,
        trigger_source,
        None,
    )
    .await
}

/// End a library-wide pass's run with its outcome and leave the worker idle
/// until `next_wake_at`. A failed pass fails the run; a pass whose Plex
/// collection sync failed after it ends with a warning.
pub(crate) async fn end_pass_run(
    services: &ServiceTracker,
    mut run: Option<crate::JobRunHandle>,
    reconciled: Result<String, PassFailure>,
    collections_failure: Option<String>,
    next_wake_at: Option<DateTime<Utc>>,
) {
    let outcome_reason = match &reconciled {
        Err(failure) => Some(failure.reason),
        Ok(_) => collections_failure
            .is_some()
            .then_some(crate::ImageJobReason::CollectionSyncFailed.into()),
    };
    if let (Some(handle), Some(reason)) = (run.as_mut(), outcome_reason) {
        crate::jobs::image_runs::record_outcome_reason(handle, reason).await;
    }
    let (outcome, failure) = match reconciled {
        Err(PassFailure { error_text, .. }) => (
            JobRunOutcome::Failed {
                error_text: error_text.clone(),
            },
            Some(error_text),
        ),
        Ok(summary_text) => (
            JobRunOutcome::Finished {
                summary_text: Some(summary_text),
                summary_json: None,
                library_scan_progress: None,
                status: Some(if collections_failure.is_some() {
                    JobRunStatus::Warning
                } else {
                    JobRunStatus::Completed
                }),
            },
            collections_failure,
        ),
    };
    finish_service_run(run, outcome).await;
    match failure {
        Some(error) => services.failing(ServiceKey::PosterOverlays, &error, next_wake_at),
        None => services.finished(ServiceKey::PosterOverlays, next_wake_at),
    }
}

/// Process every overlay-relevant event after `after_sequence`, advancing
/// the durable offset batch by batch. Returns the new offset.
pub async fn drain_overlay_events(
    app: &AppUseCase,
    mut after_sequence: i64,
) -> crate::AppResult<i64> {
    let events = app.services.events.domain_events.clone();
    let mut pass: Option<super::OverlayPass> = None;
    loop {
        let batch = events
            .list(&DomainEventFilter {
                event_types: Some(overlay_event_types()),
                after_sequence: Some(after_sequence),
                limit: OVERLAY_EVENT_BATCH_LIMIT,
                ..DomainEventFilter::default()
            })
            .await?;
        let Some(last) = batch.last().map(|event| event.sequence) else {
            return Ok(after_sequence);
        };
        let mut scope = OverlayEventScope::default();
        for event in &batch {
            scope.add(event);
        }
        if let Some(overlays) = app.poster_overlays()
            && !scope.master_titles.is_empty()
        {
            // An episode of these titles may have gained a file:
            // keep its still. The master loop fetches it, so poster work for
            // this and later events never waits on the network.
            let titles: Vec<String> = scope.master_titles.iter().cloned().collect();
            overlays.request_episode_masters(super::EpisodeMasterScope::Titles(&titles));
        }
        if let Some(overlays) = app.poster_overlays() {
            // Masters of episodes that lost their file, and the files of
            // deleted titles, are cleared by the master loop.
            if !scope.cleanup_titles.is_empty() {
                let titles: Vec<String> = scope.cleanup_titles.iter().cloned().collect();
                overlays.request_episode_master_cleanup(super::EpisodeMasterCleanup::FilesRemoved(
                    &titles,
                ));
            }
            if !scope.deleted_titles.is_empty() {
                let titles: Vec<String> = scope.deleted_titles.iter().cloned().collect();
                overlays.request_episode_master_cleanup(
                    super::EpisodeMasterCleanup::TitlesDeleted(&titles),
                );
            }
        }
        if scope.has_poster_work()
            && let Some(overlays) = app.poster_overlays()
        {
            if pass.is_none() {
                pass = Some(app.overlay_pass().await?);
            }
            let pass = pass.as_ref().expect("pass read above");
            if scope.everything {
                // A library-wide pass covers every title named as well.
                overlays.request_pass();
            } else {
                let titles: Vec<String> = scope.titles.into_iter().collect();
                let mut summary = overlays.process_titles_in(titles, pass).await;
                for library_id in &scope.libraries {
                    summary.merge(overlays.process_library_titles(library_id, pass).await?);
                }
                if summary.rendered > 0 {
                    tracing::info!(
                        rendered = summary.rendered,
                        "rebuilt poster overlays after media or lifecycle changes"
                    );
                }
            }
        }
        events
            .set_subscriber_offset(POSTER_OVERLAY_SUBSCRIBER, last)
            .await?;
        after_sequence = last;
    }
}

#[cfg(all(test, unit_test_group = "6"))]
mod tests {
    use scryer_domain::LifecycleDeletionDatesChangedEventData;

    use super::*;

    fn dates_changed(library_id: Option<&str>, title_ids: &[&str]) -> DomainEventPayload {
        DomainEventPayload::LifecycleDeletionDatesChanged(LifecycleDeletionDatesChangedEventData {
            library_id: library_id.map(str::to_string),
            title_ids: title_ids.iter().map(|id| id.to_string()).collect(),
        })
    }

    fn set(ids: &[&str]) -> BTreeSet<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    #[test]
    fn named_titles_rebuild_only_those_titles() {
        let mut scope = OverlayEventScope::default();
        scope.add_payload(
            None,
            &dates_changed(Some("library-1"), &["title-1", "title-2"]),
        );
        assert_eq!(
            scope,
            OverlayEventScope {
                titles: set(&["title-1", "title-2"]),
                ..OverlayEventScope::default()
            }
        );
    }

    /// A newly presented poster redraws its title; a new background does
    /// not, since overlays are drawn on posters only.
    #[test]
    fn changed_poster_artwork_redraws_only_that_title() {
        let artwork = |title_id: &str, kind: &str| {
            DomainEventPayload::TitleArtworkChanged(scryer_domain::TitleArtworkChangedEventData {
                title_id: title_id.to_string(),
                kind: kind.to_string(),
            })
        };
        let mut scope = OverlayEventScope::default();
        scope.add_payload(None, &artwork("title-background", "fanart"));
        assert!(!scope.has_poster_work());
        scope.add_payload(None, &artwork("title-poster", "poster"));
        assert_eq!(
            scope,
            OverlayEventScope {
                titles: set(&["title-poster"]),
                ..OverlayEventScope::default()
            }
        );
        assert!(POSTER_EVENT_TYPES.contains(&DomainEventType::TitleArtworkChanged));
    }

    #[test]
    fn a_library_without_titles_rebuilds_that_library() {
        let mut scope = OverlayEventScope::default();
        scope.add_payload(None, &dates_changed(Some("library-1"), &[]));
        assert_eq!(
            scope,
            OverlayEventScope {
                libraries: set(&["library-1"]),
                ..OverlayEventScope::default()
            }
        );
    }

    #[test]
    fn no_library_rebuilds_everything() {
        let mut scope = OverlayEventScope::default();
        assert!(!scope.has_poster_work());
        scope.add_payload(None, &dates_changed(None, &[]));
        assert!(scope.everything);
        assert!(scope.titles.is_empty() && scope.libraries.is_empty());
        assert!(scope.has_poster_work());
        assert!(scope.master_titles.is_empty());
    }

    #[test]
    fn file_events_ask_for_masters_apart_from_posters() {
        let mut scope = OverlayEventScope::default();
        for (title_id, event_type) in [
            ("imported", DomainEventType::ImportCompleted),
            ("analyzed", DomainEventType::MediaFileAnalyzed),
            ("upgraded", DomainEventType::MediaFileUpgraded),
            ("restored", DomainEventType::MediaFileRestored),
            ("reassigned", DomainEventType::MediaFileReassigned),
            ("deleted", DomainEventType::MediaFileDeleted),
            ("gone", DomainEventType::TitleDeleted),
        ] {
            scope.add_master_title(Some(title_id), event_type);
        }
        scope.add_master_title(None, DomainEventType::ImportCompleted);
        assert_eq!(
            scope.master_titles,
            set(&["analyzed", "imported", "reassigned", "restored", "upgraded"])
        );
        // A removed file and a deleted title ask for a cleanup instead.
        assert_eq!(scope.cleanup_titles, set(&["deleted"]));
        assert_eq!(scope.deleted_titles, set(&["gone"]));
        // Asking for masters draws no poster.
        assert!(!scope.has_poster_work());
        // The worker reads every event either side acts on, once each.
        let types = overlay_event_types();
        for event_type in POSTER_EVENT_TYPES.iter().chain(MASTER_EVENT_TYPES) {
            assert_eq!(types.iter().filter(|t| *t == event_type).count(), 1);
        }
    }

    /// An event log whose commits the test controls. Sequences are drawn
    /// when an event is appended and become readable only once committed.
    #[derive(Default)]
    struct EventLog {
        events: Vec<(i64, bool, bool)>,
        handled: Vec<i64>,
    }

    impl EventLog {
        /// Draw the next sequence for an event, uncommitted.
        fn append(&mut self, overlay: bool) -> i64 {
            let sequence = self.events.len() as i64 + 1;
            self.events.push((sequence, overlay, false));
            sequence
        }

        /// Commit an event and return what the broadcast would carry.
        fn commit(&mut self, sequence: i64) -> i64 {
            self.events[sequence as usize - 1].2 = true;
            sequence
        }

        /// The worker's drain: every committed overlay event after the
        /// offset, then the last one read.
        fn drain(&mut self, after: i64) -> i64 {
            let mut last = after;
            for &(sequence, overlay, committed) in &self.events {
                if sequence > after && overlay && committed {
                    self.handled.push(sequence);
                    last = sequence;
                }
            }
            last
        }

        /// One wake of the worker loop after `announced` was broadcast.
        fn wake(&mut self, cursor: &mut OverlayEventCursor, announced: i64) {
            if cursor.observe(announced) {
                let known = cursor.start_drain();
                let drained_to = self.drain(cursor.offset);
                cursor.drained(drained_to, known);
            }
        }
    }

    #[test]
    fn noise_moves_the_offset_where_sequences_commit_in_order() {
        let mut log = EventLog::default();
        let mut cursor = OverlayEventCursor::new(0, true);
        let overlay = log.append(true);
        let announced = log.commit(overlay);
        log.wake(&mut cursor, announced);
        assert_eq!(cursor.offset, overlay);

        let mut last_noise = 0;
        for _ in 0..5 {
            last_noise = log.append(false);
            let announced = log.commit(last_noise);
            log.wake(&mut cursor, announced);
        }
        assert_eq!(cursor.offset, last_noise);
        assert_eq!(log.handled, vec![overlay]);

        let next = log.append(true);
        let announced = log.commit(next);
        log.wake(&mut cursor, announced);
        assert_eq!(log.handled, vec![overlay, next]);
    }

    #[test]
    fn noise_leaves_the_offset_where_sequences_commit_out_of_order() {
        let mut log = EventLog::default();
        let mut cursor = OverlayEventCursor::new(0, false);
        // An overlay event draws its sequence, then noise drawn after it
        // commits first.
        let overlay = log.append(true);
        let noise = log.append(false);
        let announced = log.commit(noise);
        log.wake(&mut cursor, announced);
        assert_eq!(cursor.offset, 0);
        assert!(log.handled.is_empty());

        let announced = log.commit(overlay);
        log.wake(&mut cursor, announced);
        assert_eq!(log.handled, vec![overlay]);
        assert_eq!(cursor.offset, overlay);
    }

    #[test]
    fn a_sequence_announced_during_a_drain_is_not_skipped_to() {
        let mut log = EventLog::default();
        let mut cursor = OverlayEventCursor::new(0, true);
        let noise = log.append(false);
        let announced = log.commit(noise);
        assert!(cursor.observe(announced));
        let known = cursor.start_drain();
        let drained_to = log.drain(cursor.offset);

        // While the drain runs, an overlay event commits after its read and
        // noise after that is announced before the drain is recorded.
        let overlay = log.append(true);
        log.commit(overlay);
        let later_noise = log.append(false);
        let announced_during = log.commit(later_noise);
        cursor.observe(announced_during);
        cursor.drained(drained_to, known);
        assert_eq!(cursor.offset, noise);

        // The broadcast received during the drain still asks for a read.
        assert!(cursor.high_water > cursor.offset);
        let known = cursor.start_drain();
        let drained_to = log.drain(cursor.offset);
        cursor.drained(drained_to, known);
        assert_eq!(log.handled, vec![overlay]);
        assert_eq!(cursor.offset, later_noise);
    }

    #[test]
    fn a_lagged_receive_reads_without_moving_the_high_water() {
        let mut log = EventLog::default();
        let mut cursor = OverlayEventCursor::new(0, true);
        let overlay = log.append(true);
        log.commit(overlay);
        let noise = log.append(false);
        log.commit(noise);
        // A lagged receive carries no sequence: the worker drains, but has
        // nothing announced to skip to beyond what it reads.
        let known = cursor.start_drain();
        let drained_to = log.drain(cursor.offset);
        cursor.drained(drained_to, known);
        assert_eq!(log.handled, vec![overlay]);
        assert_eq!(cursor.offset, overlay);
    }

    fn at(hour: u32, minute: u32) -> DateTime<chrono::FixedOffset> {
        chrono::FixedOffset::west_opt(7 * 3600)
            .unwrap()
            .with_ymd_and_hms(2026, 12, 3, hour, minute, 0)
            .unwrap()
    }

    #[test]
    fn startup_waits_for_the_next_nightly_window() {
        // Started in the afternoon: tonight's opening.
        assert_eq!(
            next_reconcile_at(&at(13, 0), None),
            Some(at(3, 0).with_timezone(&Utc) + TimeDelta::days(1))
        );
        // Started inside the window: still not now, but the next night.
        assert_eq!(
            next_reconcile_at(&at(4, 30), None),
            Some(at(3, 0).with_timezone(&Utc) + TimeDelta::days(1))
        );
    }

    #[test]
    fn later_passes_stay_inside_the_window() {
        // An interval that still lands inside the window runs then.
        assert_eq!(
            next_reconcile_at(&at(3, 0), Some(Duration::from_secs(3600))),
            Some(at(4, 0).with_timezone(&Utc))
        );
        // One that lands past it waits for the next night.
        assert_eq!(
            next_reconcile_at(&at(3, 0), Some(Duration::from_secs(6 * 3600))),
            Some(at(3, 0).with_timezone(&Utc) + TimeDelta::days(1))
        );
    }

    #[test]
    fn shapes_in_one_batch_add_up() {
        let mut scope = OverlayEventScope::default();
        scope.add_payload(None, &dates_changed(Some("library-1"), &["title-1"]));
        scope.add_payload(None, &dates_changed(Some("library-2"), &[]));
        scope.add_payload(
            None,
            &dates_changed(Some("library-1"), &["title-1", "title-3"]),
        );
        assert_eq!(
            scope,
            OverlayEventScope {
                titles: set(&["title-1", "title-3"]),
                libraries: set(&["library-2"]),
                everything: false,
                ..OverlayEventScope::default()
            }
        );
    }
}
