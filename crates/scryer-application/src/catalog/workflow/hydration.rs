pub(crate) const HYDRATION_BULK_BATCH_SIZE: usize = 20;
pub(crate) const TITLE_MORE_LIKE_THIS_HYDRATION_LIMIT: usize = 24;
pub(crate) const TITLE_MORE_LIKE_THIS_BACKGROUND_REFRESH_HOURS: i64 = 24;
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HydrationCompletionOptions {
    sync_wanted_after_completion: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HydrationSource {
    BackgroundDue,
    LibraryScanFull,
    LibraryScanAdditive,
    Interactive,
    Maintenance,
}
impl HydrationSource {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Self::BackgroundDue => "background_due",
            Self::LibraryScanFull => "library_scan_full",
            Self::LibraryScanAdditive => "library_scan_additive",
            Self::Interactive => "interactive",
            Self::Maintenance => "maintenance",
        }
    }

    fn refresh_recommendations_inline(&self) -> bool {
        matches!(self, Self::Maintenance)
    }

    /// Whether someone is waiting for the result, which puts its
    /// recommendations refresh ahead of the background ones.
    fn is_interactive(&self) -> bool {
        match self {
            Self::Interactive => true,
            Self::BackgroundDue
            | Self::LibraryScanFull
            | Self::LibraryScanAdditive
            | Self::Maintenance => false,
        }
    }
}

const TITLE_RECOMMENDATION_REFRESH_WORKER_COUNT: usize = 2;

/// The least time between two background recommendations batches, across all
/// workers. A batch is one gateway request for up to
/// [`crate::TITLE_RECOMMENDATIONS_BATCH_SIZE`] titles. The gateway refills ten
/// requests a second; two a second leave most of that for the matching and
/// hydration an import waits for, and give the next batch time to fill.
const TITLE_RECOMMENDATION_BACKGROUND_BATCH_INTERVAL: Duration = Duration::from_millis(500);

fn title_more_like_this_refresh_due(
    now: chrono::DateTime<chrono::Utc>,
    refreshed_at: Option<chrono::DateTime<chrono::Utc>>,
) -> bool {
    refreshed_at.is_none_or(|refreshed_at| {
        now.signed_duration_since(refreshed_at)
            >= chrono::Duration::hours(TITLE_MORE_LIKE_THIS_BACKGROUND_REFRESH_HOURS)
    })
}

pub(crate) struct TitleRecommendationRefreshJob {
    title: Title,
    external_ids: Vec<scryer_domain::ExternalId>,
    seeded_more_like_this: Vec<crate::DiscoveryTitle>,
    source: HydrationSource,
    queued_at: Instant,
}

impl TitleRecommendationRefreshJob {
    fn new(
        title: Title,
        external_ids: Vec<scryer_domain::ExternalId>,
        seeded_more_like_this: Vec<crate::DiscoveryTitle>,
        source: HydrationSource,
    ) -> Self {
        Self {
            title,
            external_ids,
            seeded_more_like_this,
            source,
            queued_at: Instant::now(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum TitleRecommendationRefreshEnqueueOutcome {
    Queued,
    ReplacedPending,
    QueuedAfterInFlight,
    SkippedInFlight,
}

/// How soon a pending refresh runs. Declared in the order the lanes are served.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum TitleRecommendationRefreshLane {
    /// Someone is waiting for the result.
    Interactive,
    /// The recommendations are already in hand, so no gateway request is made.
    Seeded,
    /// Background work, sent to the gateway in batches spaced by
    /// [`TITLE_RECOMMENDATION_BACKGROUND_BATCH_INTERVAL`].
    Paced,
}

impl TitleRecommendationRefreshLane {
    fn of(job: &TitleRecommendationRefreshJob) -> Self {
        if job.source.is_interactive() {
            Self::Interactive
        } else if job.seeded_more_like_this.is_empty() {
            Self::Paced
        } else {
            Self::Seeded
        }
    }
}

/// Place in the queue: the lane, then first come first served within it.
type TitleRecommendationRefreshOrder = (TitleRecommendationRefreshLane, u64);

struct PendingTitleRecommendationRefresh {
    order: TitleRecommendationRefreshOrder,
    job: TitleRecommendationRefreshJob,
}

/// What a worker took from the queue; every title in it is in flight.
enum TitleRecommendationRefreshWork {
    /// An interactive or seeded job, run by itself.
    Single(Box<TitleRecommendationRefreshJob>),
    /// Paced jobs that share one gateway request: at least one, at most
    /// [`crate::TITLE_RECOMMENDATIONS_BATCH_SIZE`].
    Batch(Vec<TitleRecommendationRefreshJob>),
}

/// What a worker does next.
enum TitleRecommendationRefreshNext {
    Run(TitleRecommendationRefreshWork),
    /// Only paced jobs are ready, and the next batch may not start before this.
    WaitUntil(tokio::time::Instant),
    Idle,
}

#[derive(Default)]
pub(crate) struct TitleRecommendationRefreshQueue {
    pending_order: BTreeMap<TitleRecommendationRefreshOrder, String>,
    pending: HashMap<String, PendingTitleRecommendationRefresh>,
    in_flight: HashSet<String>,
    next_sequence: u64,
    /// When the next paced batch may start; `None` before the first one.
    next_paced_slot: Option<tokio::time::Instant>,
    workers_started: bool,
}

impl TitleRecommendationRefreshQueue {
    fn mark_workers_started(&mut self) -> bool {
        if self.workers_started {
            false
        } else {
            self.workers_started = true;
            true
        }
    }

    /// Queues the job, replacing one already pending for the same title. The
    /// replacement keeps the place in the queue unless its lane changes. A
    /// title someone is waiting for stays in the interactive lane.
    fn enqueue(
        &mut self,
        job: TitleRecommendationRefreshJob,
    ) -> TitleRecommendationRefreshEnqueueOutcome {
        let title_id = job.title.id.clone();
        let previous = self.pending.get(&title_id).map(|pending| pending.order);
        let lane = match previous {
            Some((TitleRecommendationRefreshLane::Interactive, _)) => {
                TitleRecommendationRefreshLane::Interactive
            }
            Some(_) | None => TitleRecommendationRefreshLane::of(&job),
        };
        let order = match previous {
            Some(order) if order.0 == lane => order,
            Some(_) | None => {
                if let Some(order) = previous {
                    self.pending_order.remove(&order);
                }
                let order = (lane, self.next_sequence);
                self.next_sequence = self.next_sequence.wrapping_add(1);
                self.pending_order.insert(order, title_id.clone());
                order
            }
        };
        self.pending.insert(
            title_id.clone(),
            PendingTitleRecommendationRefresh { order, job },
        );

        if previous.is_some() {
            TitleRecommendationRefreshEnqueueOutcome::ReplacedPending
        } else if self.in_flight.contains(&title_id) {
            TitleRecommendationRefreshEnqueueOutcome::QueuedAfterInFlight
        } else {
            TitleRecommendationRefreshEnqueueOutcome::Queued
        }
    }

    /// Enqueues like [`Self::enqueue`], except that a title whose refresh is
    /// already running and has nothing pending gets no follow-up run.
    fn enqueue_unless_in_flight(
        &mut self,
        job: TitleRecommendationRefreshJob,
    ) -> TitleRecommendationRefreshEnqueueOutcome {
        if self.in_flight.contains(&job.title.id) && !self.pending.contains_key(&job.title.id) {
            return TitleRecommendationRefreshEnqueueOutcome::SkippedInFlight;
        }
        self.enqueue(job)
    }

    /// Takes the next work that may start at `now`. Paced jobs are taken as a
    /// batch, which reserves its slot as it is taken; before the slot is due
    /// they stay in the queue.
    fn take_next(&mut self, now: tokio::time::Instant) -> TitleRecommendationRefreshNext {
        if let Some(job) = self.take_unpaced() {
            return TitleRecommendationRefreshNext::Run(TitleRecommendationRefreshWork::Single(job));
        }
        let orders = self
            .ready_orders()
            .take(crate::TITLE_RECOMMENDATIONS_BATCH_SIZE)
            .collect::<Vec<_>>();
        if orders.is_empty() {
            return TitleRecommendationRefreshNext::Idle;
        }
        if let Some(slot) = self.next_paced_slot.filter(|slot| *slot > now) {
            return TitleRecommendationRefreshNext::WaitUntil(slot);
        }
        self.reserve_paced_slot(now);
        TitleRecommendationRefreshNext::Run(TitleRecommendationRefreshWork::Batch(
            orders
                .into_iter()
                .filter_map(|order| self.take(order))
                .collect(),
        ))
    }

    /// Takes the next interactive or seeded job, which never waits for a slot.
    fn take_unpaced(&mut self) -> Option<Box<TitleRecommendationRefreshJob>> {
        let order = self
            .ready_orders()
            .next()
            .filter(|(lane, _)| *lane != TitleRecommendationRefreshLane::Paced)?;
        self.take(order).map(Box::new)
    }

    /// The pending jobs that may run, in order. Skips the titles in flight, at
    /// most one batch per worker.
    fn ready_orders(&self) -> impl Iterator<Item = TitleRecommendationRefreshOrder> + '_ {
        self.pending_order
            .iter()
            .filter(|(_, title_id)| !self.in_flight.contains(*title_id))
            .map(|(order, _)| *order)
    }

    /// Moves one pending job in flight.
    fn take(
        &mut self,
        order: TitleRecommendationRefreshOrder,
    ) -> Option<TitleRecommendationRefreshJob> {
        let title_id = self.pending_order.remove(&order)?;
        let (title_id, pending) = self.pending.remove_entry(&title_id)?;
        self.in_flight.insert(title_id);
        Some(pending.job)
    }

    /// Reserves the next free slot for a paced request and returns it; it is
    /// `now` when no earlier request is too close.
    fn reserve_paced_slot(&mut self, now: tokio::time::Instant) -> tokio::time::Instant {
        let slot = self.next_paced_slot.map_or(now, |slot| slot.max(now));
        self.next_paced_slot = Some(slot + TITLE_RECOMMENDATION_BACKGROUND_BATCH_INTERVAL);
        slot
    }

    fn complete(&mut self, title_id: &str) {
        self.in_flight.remove(title_id);
    }

    fn has_pending(&self) -> bool {
        !self.pending.is_empty()
    }
}

/// Waits for the next work a worker may run; `None` once workers shut down.
///
/// A paced batch is not taken until its slot is due, so a worker waiting for
/// one holds no job. The wait ends when the queue is woken, and an interactive or
/// seeded job that arrives meanwhile is taken at once.
async fn next_title_recommendation_refresh_work(
    queue: &tokio::sync::Mutex<TitleRecommendationRefreshQueue>,
    wake: &tokio::sync::Notify,
    shutdown: &tokio_util::sync::CancellationToken,
) -> Option<TitleRecommendationRefreshWork> {
    loop {
        if shutdown.is_cancelled() {
            return None;
        }
        let next = queue.lock().await.take_next(tokio::time::Instant::now());
        match next {
            TitleRecommendationRefreshNext::Run(work) => return Some(work),
            TitleRecommendationRefreshNext::WaitUntil(slot) => {
                tokio::select! {
                    _ = shutdown.cancelled() => return None,
                    _ = wake.notified() => {},
                    _ = tokio::time::sleep_until(slot) => {},
                }
            }
            TitleRecommendationRefreshNext::Idle => {
                tokio::select! {
                    _ = shutdown.cancelled() => return None,
                    _ = wake.notified() => {},
                }
            }
        }
    }
}

/// Whether the requests of a single-title refresh wait for the paced slots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum TitleRecommendationRequestPacing {
    Unpaced,
    Paced,
}

/// What the gateway is asked about a title, with the keys that name the title
/// itself; `None` when it has no id the gateway could look up.
fn title_recommendations_refresh_subject(
    title: &Title,
    external_ids: &[scryer_domain::ExternalId],
    source: HydrationSource,
) -> Option<(crate::DiscoverySubjectInput, Vec<String>)> {
    let subject = crate::discovery::title_recommendations_subject(title, external_ids);
    if subject.is_none() {
        debug!(
            hydration_source = source.as_str(),
            facet = title.facet.as_str(),
            title_id = %title.id,
            "skipping title recommendations refresh: title has no recommendation subject ids"
        );
    }
    subject
}

fn title_more_like_this_input(
    subject: crate::DiscoverySubjectInput,
    language: &str,
) -> crate::TitleRecommendationsInput {
    crate::TitleRecommendationsInput {
        subject,
        query: String::new(),
        limit: TITLE_MORE_LIKE_THIS_HYDRATION_LIMIT as i32,
        language: language.to_string(),
        include_unresolved: true,
        relation: None,
    }
}

#[derive(Clone)]
pub(crate) struct HydrationTarget {
    pub(crate) title: Title,
    pub(crate) requested_tvdb_id: Option<i64>,
    pub(crate) requested_movie_ref: Option<MovieTitleRef>,
    pub(crate) sync_wanted_after_completion: bool,
    pub(crate) source: HydrationSource,
}
#[derive(Default)]
pub(crate) struct HydrationBatchOutcome {
    pub(crate) hydrated_titles: HashMap<String, Title>,
    pub(crate) failed_titles: HydrationFailures,
}

/// A hydration failure retains its repository classification through batching.
#[derive(Clone, Debug)]
pub(crate) struct HydrationFailure {
    pub(crate) message: String,
    pub(crate) repository_kind: Option<crate::RepositoryErrorKind>,
    /// Set when SMG said why an anime-only series has no metadata.
    pub(crate) anime_series: Option<AnimeSeriesReason>,
}
impl HydrationFailure {
    /// The reason to come back later, when SMG has the series but not its
    /// metadata yet. Such a title is waiting, not broken.
    pub(crate) fn waiting(&self) -> Option<AnimeSeriesReason> {
        self.anime_series.filter(|reason| reason.is_waiting())
    }

    pub(crate) fn into_app_error(self) -> AppError {
        if let Some(reason) = self.anime_series {
            return reason.refusal_with(self.message);
        }
        match self.repository_kind {
            Some(kind) => AppError::repository_failure(kind, self.message),
            None => AppError::Repository(self.message),
        }
    }
}
impl From<String> for HydrationFailure {
    fn from(message: String) -> Self {
        Self {
            message,
            repository_kind: None,
            anime_series: None,
        }
    }
}
impl From<AppError> for HydrationFailure {
    fn from(error: AppError) -> Self {
        Self {
            repository_kind: error.repository_kind(),
            anime_series: AnimeSeriesReason::of(&error),
            message: error.to_string(),
        }
    }
}
impl std::ops::Deref for HydrationFailure {
    type Target = str;
    fn deref(&self) -> &str {
        &self.message
    }
}
impl std::fmt::Display for HydrationFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        self.message.fmt(f)
    }
}
#[derive(Debug, Default)]
pub(crate) struct HydrationFailures(HashMap<String, HydrationFailure>);
impl HydrationFailures {
    fn insert(
        &mut self,
        title_id: String,
        failure: impl Into<HydrationFailure>,
    ) -> Option<HydrationFailure> {
        self.0.insert(title_id, failure.into())
    }
}
impl std::ops::Deref for HydrationFailures {
    type Target = HashMap<String, HydrationFailure>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}
impl std::ops::DerefMut for HydrationFailures {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}
impl IntoIterator for HydrationFailures {
    type Item = (String, HydrationFailure);
    type IntoIter = std::collections::hash_map::IntoIter<String, HydrationFailure>;
    fn into_iter(self) -> Self::IntoIter {
        self.0.into_iter()
    }
}

/// Serializes every library layout write with the saves that change Library
/// numbering, so a layout planned under one setting is never written after
/// the setting changed. Held only for the short read-plan-write of one title.
pub(crate) fn library_layout_write_lock() -> &'static tokio::sync::Mutex<()> {
    static LAYOUT_WRITES: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    &LAYOUT_WRITES
}

pub(crate) fn is_non_retryable_hydration_failure(failure: &HydrationFailure) -> bool {
    failure.repository_kind == Some(crate::RepositoryErrorKind::TitleExternalIdConflict)
        || failure
            .anime_series
            .is_some_and(|reason| !reason.is_waiting())
}

/// Derive a numbering bridge from the episode orders TVDB publishes.
///
/// The catalog follows the `official` order, so that is always the left side of
/// the join. The right side is whichever alternate order the title's setting
/// pins; on `auto` it is `alternate` if TVDB has one and `dvd` otherwise, which
/// is the order release groups are far more likely to have numbered by.
/// Returns `None` whenever no alternate order disagrees with the official one.
fn numbering_bridge_from_orders(
    orders: &[scryer_domain::EpisodeOrderSet],
    preference: scryer_domain::ReleaseNumbering,
) -> Option<scryer_domain::AnimeNumberingBridge> {
    use scryer_domain::NumberingBridgeSource;

    let entries_for = |season_type: &str| {
        orders
            .iter()
            .find(|order| order.season_type == season_type)
            .map(|order| order.entries.as_slice())
    };
    let official = entries_for("official")?;
    let candidates: &[(&str, NumberingBridgeSource)] = match preference.forced_season_type() {
        Some("dvd") => &[("dvd", NumberingBridgeSource::TvdbDvd)],
        Some(_) => &[("alternate", NumberingBridgeSource::TvdbAlternate)],
        None => &[
            ("alternate", NumberingBridgeSource::TvdbAlternate),
            ("dvd", NumberingBridgeSource::TvdbDvd),
        ],
    };
    candidates.iter().find_map(|(season_type, source)| {
        scryer_domain::numbering_bridge_from_episode_orders(
            official,
            entries_for(season_type)?,
            *source,
        )
    })
}

impl AppUseCase {
    async fn emit_hydration_started(&self, title: &Title) {
        self.emit_metadata_hydration_updated_event(title, MetadataHydrationState::Started, None)
            .await;
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod location_lock_tests {
    use super::*;

    #[tokio::test]
    async fn location_locked_hydration_propagates_deferral_without_marking_metadata_complete() {
        let (app, user) = crate::lib_tests::bootstrap();
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Locked Hydration".into(),
                    facet: MediaFacet::Series,
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        let before = title.metadata_fetched_at;
        app.runtime.library.location_ownership.claim_all(
            "move",
            &[crate::location::ownership_guard::OwnedEntity::Title(
                title.id.clone(),
            )],
        );
        let result = app
            .apply_hydration_result(
                title.clone(),
                super::super::HydrationResult::default(),
                HydrationSource::BackgroundDue,
            )
            .await;
        assert!(matches!(result, Err(AppError::LocationOperationBusy(_))));
        let current = app.get_title(&user, &title.id).await.unwrap().unwrap();
        assert_eq!(current.metadata_fetched_at, before);
    }
}

#[cfg(all(test, unit_test_group = "5"))]
mod title_recommendation_refresh_queue_tests {
    use super::*;
    use chrono::Utc;

    fn queue_title(id: &str, name: &str) -> Title {
        Title {
            options: Default::default(),
            anime_facts: Default::default(),
            id: id.to_string(),
            library_id: scryer_domain::default_library_id_for_facet(&MediaFacet::Movie),
            name: name.to_string(),
            facet: MediaFacet::Movie,
            monitored: true,
            tags: Vec::new(),
            canonical_tags: vec![],
            external_ids: Vec::new(),
            root_folder_id: "root".to_string(),
            created_by: None,
            created_at: Utc::now(),
            year: None,
            overview: None,
            poster_url: None,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: None,
            catalog_sort_key: name.to_string(),
            slug: None,
            imdb_id: None,
            runtime_minutes: None,
            popularity: None,
            content_status: None,
            language: None,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: Vec::new(),
            tagged_aliases: Vec::new(),
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: None,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        }
    }

    fn job(id: &str, name: &str) -> TitleRecommendationRefreshJob {
        TitleRecommendationRefreshJob::new(
            queue_title(id, name),
            Vec::new(),
            Vec::new(),
            HydrationSource::BackgroundDue,
        )
    }

    fn interactive_job(id: &str, name: &str) -> TitleRecommendationRefreshJob {
        TitleRecommendationRefreshJob {
            source: HydrationSource::Interactive,
            ..job(id, name)
        }
    }

    fn seeded_job(id: &str, name: &str) -> TitleRecommendationRefreshJob {
        TitleRecommendationRefreshJob {
            seeded_more_like_this: vec![crate::DiscoveryTitle::default()],
            ..job(id, name)
        }
    }

    fn work_jobs(work: TitleRecommendationRefreshWork) -> Vec<TitleRecommendationRefreshJob> {
        match work {
            TitleRecommendationRefreshWork::Single(job) => vec![*job],
            TitleRecommendationRefreshWork::Batch(jobs) => jobs,
        }
    }

    fn work_names(work: TitleRecommendationRefreshWork) -> Vec<String> {
        work_jobs(work)
            .into_iter()
            .map(|job| job.title.name)
            .collect()
    }

    /// The names of the next work once any wait for a slot is over; empty when
    /// nothing is ready.
    fn take_work(queue: &mut TitleRecommendationRefreshQueue) -> Vec<String> {
        let now = tokio::time::Instant::now();
        let now = queue.next_paced_slot.map_or(now, |slot| slot.max(now));
        match queue.take_next(now) {
            TitleRecommendationRefreshNext::Run(work) => work_names(work),
            TitleRecommendationRefreshNext::WaitUntil(_) | TitleRecommendationRefreshNext::Idle => {
                Vec::new()
            }
        }
    }

    fn take_names(queue: &mut TitleRecommendationRefreshQueue) -> Vec<String> {
        std::iter::from_fn(|| Some(take_work(queue)).filter(|names| !names.is_empty()))
            .flatten()
            .collect()
    }

    #[test]
    fn a_paced_batch_takes_the_ready_background_jobs_in_order() {
        let batch_size = crate::TITLE_RECOMMENDATIONS_BATCH_SIZE;
        let mut queue = TitleRecommendationRefreshQueue::default();
        queue.enqueue(job("running", "Running"));
        assert_eq!(take_work(&mut queue), ["Running"]);

        // A follow-up of a running title waits; the batch goes on without it.
        queue.enqueue(job("running", "Running Follow Up"));
        let names = (0..batch_size + 2)
            .map(|index| format!("Background {index}"))
            .collect::<Vec<_>>();
        for name in &names {
            queue.enqueue(job(name, name));
        }
        queue.enqueue(seeded_job("seeded", "Seeded"));
        queue.enqueue(interactive_job("opened", "Opened"));

        assert_eq!(take_work(&mut queue), ["Opened"]);
        assert_eq!(take_work(&mut queue), ["Seeded"]);
        assert_eq!(take_work(&mut queue), names[..batch_size]);
        assert!(
            names[..batch_size]
                .iter()
                .all(|name| queue.in_flight.contains(name))
        );
        queue.complete("running");
        let mut rest = vec!["Running Follow Up".to_string()];
        rest.extend_from_slice(&names[batch_size..]);
        assert_eq!(take_work(&mut queue), rest);
        assert!(take_work(&mut queue).is_empty());
        assert!(queue.pending_order.is_empty());
    }

    #[test]
    fn a_retrying_worker_takes_only_jobs_that_need_no_slot() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        queue.enqueue(job("title-1", "Emberfall"));
        queue.enqueue(seeded_job("title-2", "Cinderwake"));
        queue.enqueue(interactive_job("title-3", "Ashgrove"));

        let taken = std::iter::from_fn(|| queue.take_unpaced())
            .map(|job| job.title.name)
            .collect::<Vec<_>>();
        assert_eq!(taken, ["Ashgrove", "Cinderwake"]);
        assert!(queue.has_pending());
    }

    #[test]
    fn interactive_jobs_are_taken_before_background_jobs() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        queue.enqueue(job("title-1", "Background One"));
        queue.enqueue(interactive_job("title-2", "Opened First"));
        queue.enqueue(job("title-3", "Background Two"));
        queue.enqueue(interactive_job("title-4", "Opened Second"));

        assert_eq!(
            take_names(&mut queue),
            [
                "Opened First",
                "Opened Second",
                "Background One",
                "Background Two"
            ]
        );
        assert!(queue.pending_order.is_empty());
    }

    #[test]
    fn an_interactive_replacement_moves_a_pending_job_to_the_front() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        queue.enqueue(job("title-1", "Emberfall"));
        queue.enqueue(job("title-2", "Cinderwake"));
        assert_eq!(
            queue.enqueue(interactive_job("title-2", "Cinderwake Opened")),
            TitleRecommendationRefreshEnqueueOutcome::ReplacedPending
        );
        // A background replacement takes the payload, not the place.
        queue.enqueue(job("title-2", "Cinderwake Hydrated"));

        assert_eq!(
            take_names(&mut queue),
            ["Cinderwake Hydrated", "Emberfall"]
        );
        assert!(queue.pending_order.is_empty());
    }

    /// Takes work the way a worker does until the queue is empty and reports
    /// when each piece started.
    async fn started_after(
        queue: &tokio::sync::Mutex<TitleRecommendationRefreshQueue>,
    ) -> Vec<(Vec<String>, Duration)> {
        let wake = tokio::sync::Notify::new();
        let shutdown = tokio_util::sync::CancellationToken::new();
        let start = tokio::time::Instant::now();
        let mut started = Vec::new();
        while queue.lock().await.has_pending() {
            let work = next_title_recommendation_refresh_work(queue, &wake, &shutdown)
                .await
                .expect("queued work");
            let elapsed = start.elapsed();
            let mut names = Vec::new();
            for job in work_jobs(work) {
                queue.lock().await.complete(&job.title.id);
                names.push(job.title.name);
            }
            started.push((names, elapsed));
        }
        started
    }

    #[tokio::test(start_paused = true)]
    async fn only_background_batches_are_spaced() {
        let queue = tokio::sync::Mutex::new(TitleRecommendationRefreshQueue::default());
        let background = (0..45)
            .map(|index| format!("Background {index}"))
            .collect::<Vec<_>>();
        {
            let mut queue = queue.lock().await;
            for name in &background {
                queue.enqueue(job(name, name));
            }
            for name in ["Seeded One", "Seeded Two"] {
                queue.enqueue(seeded_job(name, name));
            }
            for name in ["Opened One", "Opened Two"] {
                queue.enqueue(interactive_job(name, name));
            }
        }

        let mut expected = ["Opened One", "Opened Two", "Seeded One", "Seeded Two"]
            .map(|name| (vec![name.to_string()], Duration::ZERO))
            .to_vec();
        for (range, after_ms) in [
            (0..10, 0),
            (10..20, 500),
            (20..30, 1_000),
            (30..40, 1_500),
            (40..45, 2_000),
        ] {
            expected.push((background[range].to_vec(), Duration::from_millis(after_ms)));
        }
        assert_eq!(started_after(&queue).await, expected);
    }

    #[tokio::test(start_paused = true)]
    async fn a_worker_waiting_for_a_slot_takes_an_interactive_job_at_once() {
        let queue = tokio::sync::Mutex::new(TitleRecommendationRefreshQueue::default());
        let wake = tokio::sync::Notify::new();
        let shutdown = tokio_util::sync::CancellationToken::new();
        {
            let mut queue = queue.lock().await;
            queue.enqueue(job("title-1", "Emberfall"));
        }
        let start = tokio::time::Instant::now();
        next_title_recommendation_refresh_work(&queue, &wake, &shutdown)
            .await
            .expect("first background job");
        queue.lock().await.enqueue(job("title-2", "Cinderwake"));

        // The join polls the worker first, so it waits for the second slot
        // before the interactive job arrives.
        let (next, ()) = tokio::join!(
            biased;
            next_title_recommendation_refresh_work(&queue, &wake, &shutdown),
            async {
                queue
                    .lock()
                    .await
                    .enqueue(interactive_job("title-3", "Ashgrove"));
                wake.notify_one();
            }
        );
        assert_eq!(work_names(next.expect("interactive job")), ["Ashgrove"]);
        assert_eq!(start.elapsed(), Duration::ZERO);

        // Shutdown ends the wait for a slot, too.
        let (next, ()) = tokio::join!(
            biased;
            next_title_recommendation_refresh_work(&queue, &wake, &shutdown),
            async { shutdown.cancel() }
        );
        assert!(next.is_none());
        assert_eq!(start.elapsed(), Duration::ZERO);
    }

    #[tokio::test(start_paused = true)]
    async fn a_retry_reserves_its_own_slot() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        let now = tokio::time::Instant::now();
        let interval = TITLE_RECOMMENDATION_BACKGROUND_BATCH_INTERVAL;
        assert_eq!(queue.reserve_paced_slot(now), now);
        assert_eq!(queue.reserve_paced_slot(now), now + interval);

        queue.enqueue(job("title-1", "Emberfall"));
        assert!(matches!(
            queue.take_next(now),
            TitleRecommendationRefreshNext::WaitUntil(slot) if slot == now + interval * 2
        ));
    }

    #[test]
    fn queue_replaces_pending_refresh_with_newest_payload() {
        let mut queue = TitleRecommendationRefreshQueue::default();

        assert_eq!(
            queue.enqueue(job("title-1", "Old")),
            TitleRecommendationRefreshEnqueueOutcome::Queued
        );
        assert_eq!(
            queue.enqueue(job("title-1", "New")),
            TitleRecommendationRefreshEnqueueOutcome::ReplacedPending
        );

        assert_eq!(take_work(&mut queue), ["New"]);
        assert!(take_work(&mut queue).is_empty());
    }

    #[test]
    fn queue_preserves_follow_up_refresh_for_in_flight_title() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        queue.enqueue(job("title-1", "Initial"));
        assert_eq!(take_work(&mut queue), ["Initial"]);

        assert_eq!(
            queue.enqueue(job("title-1", "Follow Up")),
            TitleRecommendationRefreshEnqueueOutcome::QueuedAfterInFlight
        );
        assert!(
            take_work(&mut queue).is_empty(),
            "same title must not run concurrently"
        );

        queue.complete("title-1");
        assert_eq!(take_work(&mut queue), ["Follow Up"]);
    }

    #[test]
    fn due_check_queues_no_follow_up_for_a_running_title() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        assert_eq!(
            queue.enqueue_unless_in_flight(job("title-1", "Emberfall")),
            TitleRecommendationRefreshEnqueueOutcome::Queued
        );
        assert_eq!(take_work(&mut queue), ["Emberfall"]);

        assert_eq!(
            queue.enqueue_unless_in_flight(job("title-1", "Emberfall Again")),
            TitleRecommendationRefreshEnqueueOutcome::SkippedInFlight
        );
        assert!(!queue.has_pending());
        // Another title still queues while the first one runs.
        assert_eq!(
            queue.enqueue_unless_in_flight(job("title-2", "Cinderwake")),
            TitleRecommendationRefreshEnqueueOutcome::Queued
        );
        queue.complete("title-1");
        assert_eq!(take_work(&mut queue), ["Cinderwake"]);
        assert!(take_work(&mut queue).is_empty());

        // Once the run completes, the title queues again.
        queue.complete("title-2");
        assert_eq!(
            queue.enqueue_unless_in_flight(job("title-1", "Emberfall Later")),
            TitleRecommendationRefreshEnqueueOutcome::Queued
        );
    }

    #[test]
    fn due_check_keeps_replacing_a_pending_follow_up() {
        let mut queue = TitleRecommendationRefreshQueue::default();
        queue.enqueue(job("title-1", "Ashgrove"));
        assert_eq!(take_work(&mut queue), ["Ashgrove"]);
        // A follow-up queued by hydration while the title runs is kept, and a
        // due check replaces it as it always has.
        assert_eq!(
            queue.enqueue(job("title-1", "Ashgrove Hydrated")),
            TitleRecommendationRefreshEnqueueOutcome::QueuedAfterInFlight
        );
        assert_eq!(
            queue.enqueue_unless_in_flight(job("title-1", "Ashgrove Due")),
            TitleRecommendationRefreshEnqueueOutcome::ReplacedPending
        );
        queue.complete("title-1");
        assert_eq!(take_work(&mut queue), ["Ashgrove Due"]);
    }

    #[test]
    fn title_more_like_this_refresh_due_after_twenty_four_hours() {
        let now = Utc::now();

        assert!(title_more_like_this_refresh_due(now, None));
        assert!(!title_more_like_this_refresh_due(
            now,
            Some(now - chrono::Duration::hours(23))
        ));
        assert!(title_more_like_this_refresh_due(
            now,
            Some(now - chrono::Duration::hours(24))
        ));
    }
}
impl AppUseCase {
    async fn emit_hydration_failed(&self, title: &Title, reason: &str) {
        self.emit_metadata_hydration_updated_event(
            title,
            MetadataHydrationState::Failed,
            Some(reason.to_string()),
        )
        .await;
    }
}
impl AppUseCase {
    #[cfg(test)]
    pub(crate) async fn create_title_without_hydration(
        &self,
        actor: &User,
        request: NewTitle,
    ) -> AppResult<CreateTitleOutcome> {
        let library_id = scryer_domain::default_library_id_for_facet(&request.facet);
        self.create_title_without_hydration_with_options_patch_in_library(
            actor,
            request,
            library_id,
            TitleOptionsPatch::default(),
        )
        .await
    }

    #[cfg(test)]
    pub(crate) async fn create_title_without_hydration_in_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
    ) -> AppResult<CreateTitleOutcome> {
        self.create_title_without_hydration_with_options_patch_in_library(
            actor,
            request,
            library_id,
            TitleOptionsPatch::default(),
        )
        .await
    }

    pub(crate) async fn create_title_without_hydration_with_options_patch_in_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
        options_patch: TitleOptionsPatch,
    ) -> AppResult<CreateTitleOutcome> {
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        self.create_title_without_hydration_with_options_patch_after_library_authorization(
            actor,
            request,
            library_id,
            options_patch,
        )
        .await
    }
}
impl AppUseCase {
    pub(crate) async fn new_title_for_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
    ) -> AppResult<Title> {
        if request.name.trim().is_empty() {
            return Err(AppError::validation_refused(
                crate::CatalogReason::TitleNameRequired,
                "title name is required",
            ));
        }
        let root_folder_id = self
            .resolve_title_root_folder_id_for_library(
                &library_id,
                request.root_folder_id.as_deref(),
            )
            .await?;

        let name = request.name.trim().to_string();
        let tags = normalize_tags(&request.tags);
        let mut options = request.options;
        self.canonicalize_title_quality_profile_id(&mut options.quality_profile_id)
            .await?;
        // Recorded by the store only.
        options.library_layout_applied = false;
        Ok(Title {
            id: Id::new().0,
            library_id: library_id.clone(),
            name,
            facet: request.facet,
            monitored: request.monitored,
            tags,
            options,
            anime_facts: scryer_domain::AnimeFacts::default(),
            canonical_tags: vec![],
            external_ids: sanitize_ids(request.external_ids),
            root_folder_id,
            created_by: Some(actor.id.clone()),
            created_at: Utc::now(),
            year: request.year,
            overview: request.overview,
            poster_url: request.poster_url,
            poster_source_url: None,
            background_url: None,
            background_source_url: None,
            sort_title: request.sort_title,
            // Recomputed by the title store on every write from (name, metadata_language); left
            // empty here because metadata_language is not yet known at creation, and the store —
            // not this struct field — is the source of truth for the persisted key.
            catalog_sort_key: String::new(),
            slug: request.slug,
            imdb_id: None,
            runtime_minutes: request.runtime_minutes,
            popularity: None,
            content_status: request.content_status,
            language: request.language,
            first_aired: None,
            network: None,
            studio: None,
            country: None,
            aliases: vec![],
            tagged_aliases: vec![],
            metadata_language: None,
            metadata_fetched_at: None,
            min_availability: request.min_availability,
            digital_release_date: None,
            movie_release_dates: None,
            folder_path: None,
        })
    }

    pub(crate) async fn create_title_without_hydration_after_library_authorization(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
    ) -> AppResult<CreateTitleOutcome> {
        self.create_title_without_hydration_with_options_patch_after_library_authorization(
            actor,
            request,
            library_id,
            TitleOptionsPatch::default(),
        )
        .await
    }

    pub(crate) async fn create_title_without_hydration_with_options_patch_after_library_authorization(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
        options_patch: TitleOptionsPatch,
    ) -> AppResult<CreateTitleOutcome> {
        let _profile_reference_guard = self
            .runtime
            .catalog
            .quality_profile_reference_lock
            .lock()
            .await;
        self.create_title_without_hydration_with_options_patch_after_library_authorization_lock_held(
            actor,
            request,
            library_id,
            options_patch,
        )
        .await
    }

    pub(crate) async fn create_title_without_hydration_with_options_patch_after_library_authorization_lock_held(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
        options_patch: TitleOptionsPatch,
    ) -> AppResult<CreateTitleOutcome> {
        // Refused before anything is created, so a bad language leaves no title.
        let options_patch = crate::validated_title_audio_patch(options_patch)?;
        let title = self
            .new_title_for_library(actor, request, library_id)
            .await?;

        // A re-add that sets Library numbering on an existing title is a
        // setting change: it waits for layout writes in flight, the store
        // clears the layout when it leaves Community, and Community is laid
        // out below.
        let layout_writes = if options_patch.library_numbering.is_some() {
            Some(library_layout_write_lock().lock().await)
        } else {
            None
        };
        let created = self
            .services
            .catalog
            .titles
            .create_or_get_existing_with_options_patch(title, options_patch.clone())
            .await?;
        drop(layout_writes);
        if created.reused_existing
            && options_patch.library_numbering.is_some()
            && let Err(error) = self
                .reconcile_library_layout_after_setting_change(&created.title, false)
                .await
        {
            warn!(
                title_id = %created.title.id,
                error = %error,
                "failed to write the community library layout after a library numbering change"
            );
        }
        // Must land before the caller notifies the hydration worker: season and
        // episode monitoring is decided from this selection.
        self.apply_title_monitor_selection_patch(&created.title, &options_patch)
            .await?;
        // Likewise before the first search, which reads these overrides.
        self.store_new_title_audio_language_overrides(
            &created,
            &options_patch,
            Some(actor.id.clone()),
        )
        .await;
        if !created.reused_existing {
            // A brand new title is a new matcher identity. Done here as well
            // as through `TitleAdded` so the guarantee does not depend on the
            // event append succeeding. A reused row changed no matcher input.
            self.invalidate_monitored_title_matcher().await;
            self.append_domain_event(new_title_domain_event(
                actor,
                &created.title,
                DomainEventPayload::TitleAdded(TitleAddedEventData {
                    title: title_context_snapshot(&created.title),
                }),
            ))
            .await?;
        }

        Ok(created)
    }

    pub(crate) async fn create_title_without_hydration_and_bind_pending_import_in_library(
        &self,
        actor: &User,
        request: NewTitle,
        library_id: String,
        pending_import_id: &str,
    ) -> AppResult<CreateTitleOutcome> {
        self.require_library_permission(
            actor,
            &library_id,
            scryer_domain::LibraryPermission::ManageTitles,
        )
        .await?;
        let _profile_reference_guard = self
            .runtime
            .catalog
            .quality_profile_reference_lock
            .lock()
            .await;
        let title = self
            .new_title_for_library(actor, request, library_id)
            .await?;
        let created = self
            .services
            .catalog
            .titles
            .create_or_get_existing_and_bind_pending_import(title, pending_import_id)
            .await?;
        if !created.reused_existing {
            // A brand new title is a new matcher identity. Done here as well
            // as through `TitleAdded` so the guarantee does not depend on the
            // event append succeeding. A reused row changed no matcher input.
            self.invalidate_monitored_title_matcher().await;
            self.append_domain_event(new_title_domain_event(
                actor,
                &created.title,
                DomainEventPayload::TitleAdded(TitleAddedEventData {
                    title: title_context_snapshot(&created.title),
                }),
            ))
            .await?;
        }

        Ok(created)
    }
}
impl AppUseCase {
    async fn complete_title_hydration(&self, title: &Title, options: HydrationCompletionOptions) {
        debug!(
            title_id = %title.id,
            title_name = %title.name,
            facet = %title.facet.as_str(),
            metadata_fetched = title.metadata_fetched_at.is_some(),
            sync_wanted_after_completion = options.sync_wanted_after_completion,
            "complete_title_hydration invoked"
        );

        if title.metadata_fetched_at.is_some() {
            self.notify_title_image_wakes(title);
            // Completed and TitleUpdated land in one commit, in that order.
            self.emit_title_activity_events(vec![
                crate::events::activity_api::metadata_hydration_updated_domain_event(
                    title,
                    MetadataHydrationState::Completed,
                    None,
                ),
                crate::events::activity_api::title_updated_domain_event(None, title),
            ])
            .await;
            if options.sync_wanted_after_completion {
                sync_wanted_after_hydration(self, title).await;
            }
        } else {
            debug!(
                title_id = %title.id,
                title_name = %title.name,
                "complete_title_hydration missing persisted metadata"
            );
            self.emit_hydration_failed(title, "metadata could not be persisted")
                .await;
        }
    }
}

/// One lane's claim on a title's hydration persistence.
enum TitleHydrationClaim {
    /// This lane owns the title until the guard drops. `title` is the row as it
    /// stands right now, re-read under the lock, so the result is applied to
    /// current state rather than to the struct the lane queued.
    Claimed {
        _guard: tokio::sync::OwnedMutexGuard<()>,
        title: Title,
    },
    /// Another lane hydrated this title while we waited. The caller only wanted
    /// an unhydrated title hydrated, and it now is; its work is done.
    AlreadyHydrated(Title),
}

impl AppUseCase {
    /// Take the title's hydration lock and decide whether there is still work.
    ///
    /// Only a lane that queued an *unhydrated* title short-circuits: a refresh
    /// or a language change deliberately re-hydrates a title that already has
    /// `metadata_fetched_at`, and must not be skipped.
    async fn claim_title_hydration(&self, title: &Title) -> TitleHydrationClaim {
        let wanted_first_hydration = title.metadata_fetched_at.is_none();
        let guard = self
            .runtime
            .catalog
            .title_hydration_locks
            .acquire(&title.id)
            .await;
        let current = self
            .services
            .catalog
            .titles
            .get_by_id(&title.id)
            .await
            .ok()
            .flatten()
            .unwrap_or_else(|| title.clone());
        if wanted_first_hydration && current.metadata_fetched_at.is_some() {
            debug!(
                title_id = %current.id,
                "title hydration: another lane hydrated this title while we waited"
            );
            return TitleHydrationClaim::AlreadyHydrated(current);
        }
        TitleHydrationClaim::Claimed {
            _guard: guard,
            title: current,
        }
    }

    /// Persist a series hydration result and read the row back, serialized
    /// against every other hydration of the same title.
    ///
    /// `redirects` are the SMG title redirects the fetch followed; when one
    /// moved the title's stored SMG id, the new id is persisted with its
    /// predecessor, exactly as a movie hydration does.
    async fn persist_series_hydration(
        &self,
        target: HydrationTarget,
        result: super::HydrationResult,
        redirects: &[(i64, i64)],
    ) -> AppResult<Title> {
        let (_guard, title) = match self.claim_title_hydration(&target.title).await {
            TitleHydrationClaim::Claimed { _guard, title } => (_guard, title),
            TitleHydrationClaim::AlreadyHydrated(title) => return Ok(title),
        };
        let series_smg_id = result.raw_series.as_ref().and_then(|series| series.smg_id);
        let redirected_from = redirected_smg_id(&title, series_smg_id, redirects);
        let hydrated = self
            .apply_hydration_result(title, result, target.source)
            .await?;
        // The episodes exist from here on, and nothing has searched for them.
        // While an import's choices for them are not in place, nothing should.
        let kept_monitoring_settled = hydrated.metadata_fetched_at.is_none()
            || self.apply_kept_series_monitoring(&hydrated).await;
        if let (Some(series_smg_id), Some(redirected_from)) = (series_smg_id, redirected_from) {
            match self
                .services
                .catalog
                .titles
                .persist_smg_id(&hydrated.id, series_smg_id, Some(redirected_from))
                .await
            {
                // An SMG id is an external id the matcher indexes.
                Ok(()) => self.invalidate_monitored_title_matcher().await,
                Err(error) => {
                    warn!(
                        title_id = %hydrated.id,
                        smg_id = series_smg_id,
                        redirected_from,
                        error = %error,
                        "failed to persist redirected series SMG title id"
                    );
                }
            }
        }
        self.complete_title_hydration(
            &hydrated,
            HydrationCompletionOptions {
                sync_wanted_after_completion: target.sync_wanted_after_completion
                    && kept_monitoring_settled,
            },
        )
        .await;
        Ok(self
            .services
            .catalog
            .titles
            .get_by_id(&hydrated.id)
            .await?
            .unwrap_or(hydrated))
    }

    async fn complete_movie_hydration(
        &self,
        target: &HydrationTarget,
        movie: MovieMetadata,
        language: &str,
        redirects: &[(i64, i64)],
    ) -> AppResult<Title> {
        let (_guard, current_title) = match self.claim_title_hydration(&target.title).await {
            TitleHydrationClaim::Claimed { _guard, title } => (_guard, title),
            TitleHydrationClaim::AlreadyHydrated(title) => return Ok(title),
        };
        let target = &HydrationTarget {
            title: current_title,
            ..target.clone()
        };
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_HYDRATION_ENTRY,
                &target.title.id,
            )
            .await?;
        let movie_smg_id = movie.smg_id;
        let redirected_from = redirected_smg_id(&target.title, movie_smg_id, redirects);
        let result = super::movie_to_hydration_result(movie, language);
        let hydrated = self
            .apply_hydration_result(target.title.clone(), result, target.source)
            .await?;

        if let (Some(movie_smg_id), Some(redirected_from)) = (movie_smg_id, redirected_from) {
            match self
                .services
                .catalog
                .titles
                .persist_smg_id(&hydrated.id, movie_smg_id, Some(redirected_from))
                .await
            {
                // An SMG id is an external id the matcher indexes.
                Ok(()) => self.invalidate_monitored_title_matcher().await,
                Err(error) => {
                    warn!(
                        title_id = %hydrated.id,
                        smg_id = movie_smg_id,
                        redirected_from,
                        error = %error,
                        "failed to persist redirected movie SMG title id"
                    );
                }
            }
        }

        self.complete_title_hydration(
            &hydrated,
            HydrationCompletionOptions {
                sync_wanted_after_completion: target.sync_wanted_after_completion,
            },
        )
        .await;
        self.services
            .catalog
            .titles
            .get_by_id(&hydrated.id)
            .await
            .map(|title| title.unwrap_or(hydrated))
    }
}
/// The stored SMG id a hydration's redirect moved away from, if any: the
/// title's current SMG id, when the gateway redirected exactly it to the id
/// the fetched payload now carries.
fn redirected_smg_id(
    title: &Title,
    fetched_smg_id: Option<i64>,
    redirects: &[(i64, i64)],
) -> Option<i64> {
    extract_smg_id(title).filter(|stored_smg_id| {
        fetched_smg_id.is_some_and(|fetched_smg_id| fetched_smg_id != *stored_smg_id)
            && redirects
                .iter()
                .any(|(from, to)| *from == *stored_smg_id && Some(*to) == fetched_smg_id)
    })
}

/// The ids a series (or anime) hydration target is fetched by.
///
/// A requested TVDB id (a rematch onto a new series) wins: the stored SMG,
/// TMDB and IMDb ids may belong to the old identity, so they are only kept when
/// they already describe the requested TVDB series.
pub(crate) fn series_hydration_ref(target: &HydrationTarget) -> Option<SeriesTitleRef> {
    let stored = series_title_ref(&target.title);
    match target.requested_tvdb_id {
        Some(requested) => match stored {
            Some(reference) if reference.tvdb_id == Some(requested) => Some(reference),
            _ => Some(SeriesTitleRef {
                tvdb_id: Some(requested),
                ..Default::default()
            }),
        },
        None => stored,
    }
}

const SERIES_METADATA_MISSING_TITLE: &str = "series metadata response missing title";

/// Whether a hydration may find that SMG has no metadata for the title yet.
/// Its Started row is written once the metadata is there, so a title that waits
/// is not shown as one being refreshed.
fn hydration_may_wait(target: &HydrationTarget) -> bool {
    match crate::facet_definition(&target.title.facet).metadata_entity {
        crate::MetadataEntity::Movie => false,
        crate::MetadataEntity::Series => {
            series_hydration_ref(target).is_some_and(|reference| reference.may_await_gateway())
        }
    }
}

/// The failure reported for a series SMG's title surface does not have.
/// `reason` is SMG's own answer for the ref, when it gave one.
pub(crate) fn series_missing_from_gateway(
    reference: &SeriesTitleRef,
    reason: Option<crate::TitleResolutionReason>,
) -> AppError {
    if let Some(reason) =
        reason.and_then(|reason| AnimeSeriesReason::from_resolution(reference, reason))
    {
        return reason.refusal();
    }
    match reference.smg_id {
        Some(smg_id) => AppError::not_found_reason(
            crate::CatalogReason::SmgNoSeriesNotFound,
            format!("{SERIES_METADATA_MISSING_TITLE}: SMG has no series for title id {smg_id}"),
        ),
        None => AppError::not_found_reason(
            crate::CatalogReason::SmgNoSeriesNotFound,
            format!(
                "{SERIES_METADATA_MISSING_TITLE}: SMG could not resolve the series from its external ids"
            ),
        ),
    }
}

/// Fetch one series by its identity through SMG's title surface: by SMG title
/// id, or by resolving the ref's provider ids (TVDB, TMDB, IMDb, or the anime
/// catalogues') to one when it has none. There is no legacy TVDB-keyed path for
/// series; SMG is always the latest release, so a series the title surface
/// cannot reach is a failure.
///
/// Returns the series and the SMG redirects its fetch followed.
pub(crate) async fn fetch_series_by_ref(
    gateway: &dyn MetadataGateway,
    series_ref: &SeriesTitleRef,
    language: &str,
    include_episodes: bool,
    include_episode_orders: bool,
) -> AppResult<(SeriesMetadata, Vec<(i64, i64)>)> {
    let mut result = gateway
        .get_series_titles(
            std::slice::from_ref(series_ref),
            language,
            include_episodes,
            include_episode_orders,
        )
        .await?;
    result
        .by_ref_index
        .remove(&0)
        .map(|series| (series, result.redirects))
        .ok_or_else(|| {
            series_missing_from_gateway(series_ref, result.unresolved_reasons.get(&0).copied())
        })
}

impl AppUseCase {
    pub(crate) async fn hydrate_titles_bulk_cancellable(
        &self,
        targets: Vec<HydrationTarget>,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> AppResult<HydrationBatchOutcome> {
        let mut targets_by_language = HashMap::<String, Vec<HydrationTarget>>::new();
        let titles = targets
            .iter()
            .map(|target| target.title.clone())
            .collect::<Vec<_>>();
        let effective_languages = self.resolve_metadata_languages_for_titles(&titles).await;
        for target in targets {
            let language = effective_languages
                .get(&target.title.id)
                .cloned()
                .unwrap_or_else(|| "eng".to_string());
            targets_by_language
                .entry(language)
                .or_default()
                .push(target);
        }
        let mut outcome = HydrationBatchOutcome::default();
        let hydration_started_at = Instant::now();

        'languages: for (language, targets) in targets_by_language {
            for chunk in targets.chunks(HYDRATION_BULK_BATCH_SIZE) {
                if crate::library::library::library_scan_cancel_requested(cancel_token) {
                    break 'languages;
                }
                let chunk_started_at = Instant::now();
                let chunk_len = chunk.len();
                let hydrated_before = outcome.hydrated_titles.len();
                let failed_before = outcome.failed_titles.len();
                let mut movie_targets = Vec::new();
                let mut series_targets = Vec::new();

                // The chunk's Started rows land in one commit, in chunk order,
                // before any other event for these titles.
                self.emit_title_activity_events(
                    chunk
                        .iter()
                        .filter(|target| !hydration_may_wait(target))
                        .map(|target| {
                            crate::events::activity_api::metadata_hydration_updated_domain_event(
                                &target.title,
                                MetadataHydrationState::Started,
                                None,
                            )
                        })
                        .collect(),
                )
                .await;

                for target in chunk.iter().cloned() {
                    match crate::facet_definition(&target.title.facet).metadata_entity {
                        crate::MetadataEntity::Movie => {
                            let movie_ref = target
                                .requested_movie_ref
                                .clone()
                                .or_else(|| movie_title_ref(&target.title));
                            let Some(movie_ref) = movie_ref else {
                                self.emit_hydration_failed(
                                    &target.title,
                                    "no movie external id found",
                                )
                                .await;
                                outcome.failed_titles.insert(
                                    target.title.id.clone(),
                                    "no movie external id found".to_string(),
                                );
                                continue;
                            };
                            movie_targets.push((target, movie_ref));
                        }
                        crate::MetadataEntity::Series => {
                            let Some(series_ref) = series_hydration_ref(&target) else {
                                self.emit_hydration_failed(
                                    &target.title,
                                    "no tvdb external id found",
                                )
                                .await;
                                outcome.failed_titles.insert(
                                    target.title.id.clone(),
                                    "no tvdb external id found".to_string(),
                                );
                                continue;
                            };
                            series_targets.push((target, series_ref));
                        }
                    }
                }

                let movie_count = movie_targets.len();
                let series_count = series_targets.len();

                if !movie_targets.is_empty() {
                    let refs = movie_targets
                        .iter()
                        .map(|(_, movie_ref)| movie_ref.clone())
                        .collect::<Vec<_>>();
                    let library_ids = movie_targets
                        .iter()
                        .map(|(target, _)| target.title.library_id.as_str())
                        .collect::<Vec<_>>();
                    let movie_result = await_cancellable(
                        cancel_token,
                        self.get_movie_titles_for_library_release_markets(
                            &refs,
                            &library_ids,
                            &language,
                        ),
                    )
                    .await;
                    let Some(movie_result) = movie_result else {
                        break 'languages;
                    };

                    match movie_result {
                        Ok(movie_result) => {
                            for (ref_index, (target, _)) in movie_targets.iter().enumerate() {
                                if crate::library::library::library_scan_cancel_requested(
                                    cancel_token,
                                ) {
                                    break 'languages;
                                }
                                let title_id = target.title.id.clone();
                                let Some(movie) = movie_result.by_ref_index.get(&ref_index) else {
                                    self.emit_hydration_failed(
                                        &target.title,
                                        "bulk metadata response missing title",
                                    )
                                    .await;
                                    outcome.failed_titles.insert(
                                        title_id,
                                        "bulk metadata response missing title".to_string(),
                                    );
                                    continue;
                                };
                                let refreshed = self
                                    .complete_movie_hydration(
                                        target,
                                        movie.clone(),
                                        &language,
                                        &movie_result.redirects,
                                    )
                                    .await?;
                                if refreshed.metadata_fetched_at.is_some() {
                                    outcome
                                        .hydrated_titles
                                        .insert(refreshed.id.clone(), refreshed);
                                } else {
                                    outcome.failed_titles.insert(
                                        title_id,
                                        "metadata could not be persisted".to_string(),
                                    );
                                }
                            }
                        }
                        Err(error) => {
                            let reason = error.to_string();
                            for (target, _) in &movie_targets {
                                self.emit_hydration_failed(&target.title, &reason).await;
                                outcome
                                    .failed_titles
                                    .insert(target.title.id.clone(), error.clone());
                            }
                        }
                    }
                }

                if !series_targets.is_empty() {
                    let Some(series_by_target) = self
                        .fetch_series_for_bulk_hydration(&series_targets, &language, cancel_token)
                        .await
                    else {
                        break 'languages;
                    };
                    let series_items = series_by_target
                        .iter()
                        .filter_map(|fetched| fetched.as_ref().ok().map(|(series, _)| series))
                        .collect::<Vec<_>>();
                    let movie_metadata = if series_items.is_empty() {
                        Some(Ok(HashMap::new()))
                    } else {
                        await_cancellable(
                            cancel_token,
                            crate::catalog::facets::handler::hydrate_referenced_movie_metadata(
                                self.services.library.metadata_gateway.as_ref(),
                                &series_items,
                                &language,
                            ),
                        )
                        .await
                    };
                    let Some(movie_metadata) = movie_metadata else {
                        break 'languages;
                    };
                    let movie_metadata = movie_metadata
                        .inspect_err(|error| {
                            warn!(error = %error, "linked movie metadata hydration failed");
                        })
                        .unwrap_or_default();
                    for ((target, _), fetched) in series_targets.into_iter().zip(series_by_target) {
                        if crate::library::library::library_scan_cancel_requested(cancel_token) {
                            break 'languages;
                        }
                        let title_id = target.title.id.clone();
                        let title_facet = target.title.facet.clone();
                        let title_source = target.source;
                        let (series, redirects) = match fetched {
                            Ok(fetched) => fetched,
                            Err(failure) if failure.waiting().is_some() => {
                                debug!(
                                    hydration_source = title_source.as_str(),
                                    facet = title_facet.as_str(),
                                    title_id = %title_id,
                                    reason = %failure,
                                    "title hydration is waiting for the metadata gateway"
                                );
                                outcome.failed_titles.insert(title_id, failure);
                                continue;
                            }
                            Err(reason) => {
                                warn!(
                                    hydration_source = title_source.as_str(),
                                    facet = title_facet.as_str(),
                                    title_id = %title_id,
                                    reason = %reason,
                                    "title hydration failed during bulk series lookup"
                                );
                                self.emit_hydration_failed(&target.title, &reason).await;
                                outcome.failed_titles.insert(title_id, reason);
                                continue;
                            }
                        };
                        if hydration_may_wait(&target) {
                            self.emit_hydration_started(&target.title).await;
                        }
                        let mut result = super::series_to_hydration_result(series, &language);
                        result.movie_metadata = movie_metadata.clone();
                        let refreshed = match self
                            .persist_series_hydration(target, result, &redirects)
                            .await
                        {
                            Ok(refreshed) => refreshed,
                            Err(error) => {
                                outcome.failed_titles.insert(title_id, error);
                                continue;
                            }
                        };
                        if refreshed.metadata_fetched_at.is_some() {
                            outcome
                                .hydrated_titles
                                .insert(refreshed.id.clone(), refreshed);
                        } else {
                            outcome
                                .failed_titles
                                .insert(title_id, "metadata could not be persisted".to_string());
                        }
                    }
                }

                info!(
                    target_count = chunk_len,
                    movie_count,
                    series_count,
                    hydrated_delta = outcome.hydrated_titles.len() - hydrated_before,
                    failed_delta = outcome.failed_titles.len() - failed_before,
                    elapsed_ms = chunk_started_at.elapsed().as_millis(),
                    total_elapsed_ms = hydration_started_at.elapsed().as_millis(),
                    "metadata hydration chunk complete"
                );
            }
        }

        Ok(outcome)
    }
}
impl AppUseCase {
    pub(crate) async fn hydrate_title_single_apq(
        &self,
        target: HydrationTarget,
    ) -> AppResult<Title> {
        let language = self
            .resolve_metadata_language_for_title(&target.title)
            .await;
        self.hydrate_title_single_apq_with_language(target, &language)
            .await
    }

    pub(crate) async fn hydrate_title_single_apq_with_language(
        &self,
        target: HydrationTarget,
        language: &str,
    ) -> AppResult<Title> {
        let may_wait = hydration_may_wait(&target);
        if !may_wait {
            self.emit_hydration_started(&target.title).await;
        }
        match crate::facet_definition(&target.title.facet).metadata_entity {
            crate::MetadataEntity::Movie => {
                let movie_ref = target
                    .requested_movie_ref
                    .clone()
                    .or_else(|| movie_title_ref(&target.title))
                    .ok_or_else(|| {
                        AppError::Repository("no movie external id found".to_string())
                    })?;
                let result = self
                    .get_movie_titles_for_library_release_markets(
                        std::slice::from_ref(&movie_ref),
                        &[target.title.library_id.as_str()],
                        language,
                    )
                    .await?;
                let movie = result.by_ref_index.get(&0).cloned().ok_or_else(|| {
                    AppError::not_found_reason(crate::CatalogReason::MovieMetadataResponseMissingTitleNotFound, "movie metadata response missing title".to_string())
                })?;
                let redirects = result.redirects;
                let refreshed = self
                    .complete_movie_hydration(&target, movie, language, &redirects)
                    .await?;
                if refreshed.metadata_fetched_at.is_some() {
                    Ok(refreshed)
                } else {
                    Err(AppError::Repository(
                        "metadata could not be persisted".to_string(),
                    ))
                }
            }
            crate::MetadataEntity::Series => {
                let series_ref = series_hydration_ref(&target)
                    .ok_or_else(|| AppError::Repository("no tvdb external id found".to_string()))?;
                let (series, redirects) = self
                    .fetch_series_for_single_hydration(&series_ref, language)
                    .await?;
                if may_wait {
                    self.emit_hydration_started(&target.title).await;
                }
                let result = super::series_to_hydration_result(series, language);
                let refreshed = self
                    .persist_series_hydration(target, result, &redirects)
                    .await?;
                if refreshed.metadata_fetched_at.is_some() {
                    Ok(refreshed)
                } else {
                    Err(AppError::Repository(
                        "metadata could not be persisted".to_string(),
                    ))
                }
            }
        }
    }

    /// Fetch one series for hydration through SMG's title surface (by SMG title
    /// id, resolving provider ids when the title has none yet), with episodes
    /// and episode orders.
    async fn fetch_series_for_single_hydration(
        &self,
        series_ref: &SeriesTitleRef,
        language: &str,
    ) -> AppResult<(SeriesMetadata, Vec<(i64, i64)>)> {
        fetch_series_by_ref(
            self.services.library.metadata_gateway.as_ref(),
            series_ref,
            language,
            true,
            true,
        )
        .await
    }

    /// Fetch a bulk chunk's series, one entry per target in order: the series
    /// and the SMG redirects its fetch followed, or the failure reason.
    ///
    /// Same routing as [`Self::fetch_series_for_single_hydration`], except that
    /// episode orders are requested only for the titles whose episodes follow
    /// one, in a request of their own; the numbering-bridge bookkeeping relies
    /// on the others carrying none. `None` means the scan was cancelled.
    async fn fetch_series_for_bulk_hydration(
        &self,
        series_targets: &[(HydrationTarget, SeriesTitleRef)],
        language: &str,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> Option<Vec<Result<(SeriesMetadata, Vec<(i64, i64)>), HydrationFailure>>> {
        let (with_orders, without_orders): (Vec<usize>, Vec<usize>) = (0..series_targets.len())
            .partition(|index| {
                episode_order::pinned_row_order(&series_targets[*index].0.title).is_some()
            });
        let mut fetched = Vec::with_capacity(series_targets.len());
        for (indexes, orders) in [(without_orders, false), (with_orders, true)] {
            if indexes.is_empty() {
                continue;
            }
            let refs = indexes
                .iter()
                .map(|index| series_targets[*index].1.clone())
                .collect::<Vec<_>>();
            let series = self
                .fetch_series_refs_for_bulk_hydration(&refs, language, orders, cancel_token)
                .await?;
            fetched.extend(indexes.into_iter().zip(series));
        }
        fetched.sort_by_key(|(index, _)| *index);
        Some(fetched.into_iter().map(|(_, series)| series).collect())
    }

    async fn fetch_series_refs_for_bulk_hydration(
        &self,
        refs: &[SeriesTitleRef],
        language: &str,
        include_episode_orders: bool,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> Option<Vec<Result<(SeriesMetadata, Vec<(i64, i64)>), HydrationFailure>>> {
        const MISSING: &str = "bulk metadata response missing title";
        let gateway = &self.services.library.metadata_gateway;

        match await_cancellable(
            cancel_token,
            gateway.get_series_titles(refs, language, true, include_episode_orders),
        )
        .await?
        {
            Ok(mut result) => Some(
                refs.iter()
                    .enumerate()
                    .map(|(index, series_ref)| {
                        if let Some(series) = result.by_ref_index.remove(&index) {
                            return Ok((series, result.redirects.clone()));
                        }
                        let reason = result.unresolved_reasons.get(&index).and_then(|reason| {
                            AnimeSeriesReason::from_resolution(series_ref, *reason)
                        });
                        Err(match reason {
                            Some(reason) => HydrationFailure::from(reason.refusal()),
                            None => HydrationFailure::from(MISSING.to_string()),
                        })
                    })
                    .collect(),
            ),
            Err(error) => {
                let failure = HydrationFailure::from(error);
                Some(refs.iter().map(|_| Err(failure.clone())).collect())
            }
        }
    }

    pub(crate) async fn hydrate_titles_bulk(
        &self,
        targets: Vec<HydrationTarget>,
    ) -> AppResult<HydrationBatchOutcome> {
        self.hydrate_titles_bulk_cancellable(targets, None).await
    }
}
impl AppUseCase {
    /// Store (or clear) the release-numbering bridge for a title.
    ///
    /// Unconditional: the bridge is a snapshot of an upstream dataset, so every
    /// hydration replaces it wholesale rather than merging — a season that the
    /// upstream order dropped must disappear here too, and `None` clears the row.
    ///
    /// Two datasets can supply one. Under `auto`, SMG's AniBridge community
    /// layout wins where it exists (anime, unchanged from before); otherwise a
    /// bridge is derived from the alternate — or failing that the DVD — episode
    /// order TVDB publishes, whenever that order numbers the series differently
    /// from the official one the catalog follows. The title's
    /// `release_numbering` setting overrides both: `official` stores nothing at
    /// all, and `alternate`/`dvd` store only the TVDB order they name, even for
    /// an anime title SMG supplies a community bridge for. A title whose
    /// episode rows follow the pinned order has nothing to translate and is
    /// not brought here.
    ///
    /// One exception to "unconditional". Bulk hydration asks for episode
    /// orders only for a title whose rows follow one, so every other title
    /// arrives here from it with none — which
    /// is indistinguishable, from inside this function, from a single-title
    /// hydration that asked for orders and found no differing alternate one.
    /// Clearing on the first reading would delete a TVDB-derived bridge on
    /// every bulk sweep and restore it on the next single-title hydration, so
    /// no orders at all plus a stored TVDB-sourced row means "orders were not
    /// fetched": leave the row alone. The same holds for a pinned order even when
    /// SMG supplied a community bridge, since the pin never reads that one. An
    /// `Official` pin still clears it, an anime community bridge is still
    /// cleared when SMG stops supplying one, and a hydration that did carry
    /// orders still clears a row whose alternate order no longer differs.
    pub(crate) async fn replace_numbering_bridge_after_hydration(
        &self,
        title: &Title,
        bridge: Option<&scryer_domain::AnimeNumberingBridge>,
        episode_orders: &[scryer_domain::EpisodeOrderSet],
    ) {
        use scryer_domain::ReleaseNumbering;

        let preference = title.options.effective_release_numbering();
        let pinned = preference.forced_season_type().is_some();
        if preference != ReleaseNumbering::Official
            && (bridge.is_none() || pinned)
            && episode_orders.is_empty()
            && self
                .stored_bridge_is_admitted_tvdb_order(&title.id, preference)
                .await
        {
            debug!(
                title_id = %title.id,
                "hydration carried no episode orders; keeping the stored TVDB numbering bridge"
            );
            return;
        }
        let derived;
        let bridge = match preference {
            ReleaseNumbering::Official => None,
            ReleaseNumbering::Auto if bridge.is_some() => bridge,
            ReleaseNumbering::Auto | ReleaseNumbering::Alternate | ReleaseNumbering::Dvd => {
                derived = numbering_bridge_from_orders(episode_orders, preference);
                derived.as_ref()
            }
        };
        if let Err(error) = self
            .services
            .catalog
            .shows
            .replace_anime_numbering_bridge(&title.id, bridge)
            .await
        {
            warn!(
                title_id = %title.id,
                error = %error,
                "failed to persist release numbering bridge"
            );
            return;
        }
        // A cour's own name reaches the matcher only through the bridge
        // (`title_with_bridge_cour_titles`), so replacing the bridge changes
        // the names the cached matcher was built over.
        self.invalidate_monitored_title_matcher().await;
        if let Some(bridge) = bridge {
            debug!(
                title_id = %title.id,
                generated_on = %bridge.generated_on,
                source = bridge.source.as_str(),
                bridge_seasons = bridge.seasons.len(),
                corroborating_order = bridge.corroborating_order.as_deref().unwrap_or("none"),
                "stored release numbering bridge"
            );
        }
    }

    /// Whether the catalog already holds a bridge this instance derived from a
    /// TVDB episode order that `preference` still reads. A read failure answers
    /// `false`, which falls through to the ordinary replace path rather than
    /// preserving a row we cannot see.
    async fn stored_bridge_is_admitted_tvdb_order(
        &self,
        title_id: &str,
        preference: scryer_domain::ReleaseNumbering,
    ) -> bool {
        self.services
            .catalog
            .shows
            .get_anime_numbering_bridge(title_id)
            .await
            .unwrap_or_default()
            .is_some_and(|stored| {
                stored.source.is_tvdb_alternate_order()
                    && preference.admits_bridge_source(stored.source)
            })
    }

    /// Bring the stored bridge in line with a `release_numbering` setting the
    /// operator just changed. A row the new setting does not read is cleared at
    /// once, so nothing trusts it while the rebuild runs; then, unless the
    /// title is now pinned to `official`, a single-title hydration — the only
    /// kind that fetches TVDB episode orders for any title — rebuilds the
    /// bridge in the background. A failed rebuild is logged and left to the
    /// next hydration.
    ///
    /// The same hydration moves the episode rows to the order the new setting
    /// pins, or back to the official one, so leaving a pinned order always
    /// runs it.
    pub(crate) async fn reconcile_numbering_bridge_after_setting_change(
        &self,
        title: &Title,
        previous: scryer_domain::ReleaseNumbering,
    ) {
        let preference = title.options.effective_release_numbering();
        let shows = &self.services.catalog.shows;
        let stored_bridge = shows.get_anime_numbering_bridge(&title.id).await;
        let rows_may_be_renumbered = match self
            .confirm_followed_order(title, previous, &stored_bridge)
            .await
        {
            Ok(followed) => followed.is_some(),
            Err(error) => {
                warn!(
                    title_id = %title.id,
                    error = %error,
                    "failed to read the episode order a series follows after a release numbering change"
                );
                true
            }
        };
        match stored_bridge {
            Ok(Some(stored)) if !preference.admits_bridge_source(stored.source) => {
                if let Err(error) = self
                    .services
                    .catalog
                    .shows
                    .replace_anime_numbering_bridge(&title.id, None)
                    .await
                {
                    warn!(
                        title_id = %title.id,
                        error = %error,
                        "failed to clear a numbering bridge the new release numbering setting does not read"
                    );
                } else {
                    // Cour names just left the catalog; see
                    // `replace_numbering_bridge_after_hydration`.
                    self.invalidate_monitored_title_matcher().await;
                }
            }
            Ok(_) => {}
            Err(error) => {
                warn!(
                    title_id = %title.id,
                    error = %error,
                    "failed to read the numbering bridge after a release numbering change"
                );
            }
        }
        if (preference == scryer_domain::ReleaseNumbering::Official && !rows_may_be_renumbered)
            || series_title_ref(title).is_none()
        {
            return;
        }
        let app = self.clone();
        let target = HydrationTarget {
            title: title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: false,
            source: HydrationSource::Interactive,
        };
        self.restore_coordinator().spawn_task(async move {
            let title_id = target.title.id.clone();
            if let Err(error) = app.hydrate_title_single_apq(target).await {
                warn!(
                    title_id = %title_id,
                    error = %error,
                    "failed to rebuild the numbering bridge after a release numbering change"
                );
            }
        });
    }

    /// The order the title's rows follow while its setting leaves `previous`.
    ///
    /// A restore drops the record of it, and without one the next hydration
    /// would take the rows for official and rewrite them by number. A title
    /// that was pinned and stores no bridge is therefore recorded as following
    /// the pin again; where its rows are official after all, moving them back
    /// changes nothing, because rows are matched by episode id.
    async fn confirm_followed_order(
        &self,
        title: &Title,
        previous: scryer_domain::ReleaseNumbering,
        stored_bridge: &AppResult<Option<scryer_domain::AnimeNumberingBridge>>,
    ) -> AppResult<Option<scryer_domain::NumberingBridgeSource>> {
        let shows = &self.services.catalog.shows;
        let followed = shows.get_followed_episode_order(&title.id).await?;
        if followed.is_some() || !matches!(stored_bridge, Ok(None)) {
            return Ok(followed);
        }
        let Some(order) = previous.pinned_order() else {
            return Ok(None);
        };
        shows.set_followed_episode_order(&title.id, order).await?;
        Ok(Some(order))
    }

    /// Lay out a title set to Library numbering = Community from the bridge
    /// this hydration carried. The bridge comes from the hydration result,
    /// single-title or bulk, and never from the stored bridge row, which
    /// follows Release numbering. A title on the default does nothing here.
    /// A failure is logged and left to the next hydration.
    pub(crate) async fn write_library_layout_after_hydration(
        &self,
        title: &Title,
        bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    ) {
        if title.options.effective_library_numbering() != scryer_domain::LibraryNumbering::Community
        {
            return;
        }
        if let Err(error) = self.write_community_layout(title, bridge).await {
            warn!(
                title_id = %title.id,
                error = %error,
                "failed to write the community library layout"
            );
        }
    }

    /// Bring the episode layout in line with a `library_numbering` setting the
    /// operator just changed. Leaving Community clears the layout in the
    /// transaction that saves the setting, so it needs a hydration here only
    /// when a pinned release order then numbers the episodes. Community
    /// writes the layout at once from the stored bridge when that is the
    /// community bridge SMG numbered; otherwise a single-title hydration in
    /// the background writes it, unless `hydration_queued` says the caller
    /// already started one. A failure to read the stored bridge or write the
    /// layout is returned, so a caller about to record that the files follow
    /// the layout can stop instead.
    pub(crate) async fn reconcile_library_layout_after_setting_change(
        &self,
        title: &Title,
        hydration_queued: bool,
    ) -> AppResult<()> {
        use scryer_domain::{LibraryNumbering, NumberingBridgeSource};
        if title.options.effective_library_numbering() != LibraryNumbering::Community {
            if episode_order::pinned_row_order(title).is_some() && !hydration_queued {
                self.hydrate_after_library_numbering_change(title);
            }
            return Ok(());
        }
        let stored = self
            .services
            .catalog
            .shows
            .get_anime_numbering_bridge(&title.id)
            .await?
            .filter(|bridge| {
                bridge.source == NumberingBridgeSource::AnimeCommunity
                    && bridge.has_community_layout()
            });
        if let Some(bridge) = stored {
            return self.write_community_layout(title, Some(&bridge)).await;
        }
        if !hydration_queued {
            self.hydrate_after_library_numbering_change(title);
        }
        Ok(())
    }

    fn hydrate_after_library_numbering_change(&self, title: &Title) {
        if series_title_ref(title).is_none() {
            return;
        }
        let app = self.clone();
        let target = HydrationTarget {
            title: title.clone(),
            requested_tvdb_id: None,
            requested_movie_ref: None,
            sync_wanted_after_completion: false,
            source: HydrationSource::Interactive,
        };
        self.restore_coordinator().spawn_task(async move {
            let title_id = target.title.id.clone();
            if let Err(error) = app.hydrate_title_single_apq(target).await {
                warn!(
                    title_id = %title_id,
                    error = %error,
                    "failed to hydrate after a library numbering change"
                );
            }
        });
    }

    /// Write the layout for the Library numbering just saved on `title`
    /// before recording that its files follow it. This is the only layout
    /// write for that save. On failure the numbering `previous` held is put
    /// back, so the title is left as it was, and the call is refused with
    /// `LIBRARY_LAYOUT_NOT_WRITTEN`; when putting it back fails too, it is
    /// refused with `LIBRARY_NUMBERING_RESTORE_FAILED` instead.
    pub(crate) async fn require_library_layout_written(
        &self,
        actor: impl Into<crate::DomainEventActor>,
        title: &Title,
        previous: &Title,
    ) -> AppResult<()> {
        let Err(error) = self
            .reconcile_library_layout_after_setting_change(title, false)
            .await
        else {
            return Ok(());
        };
        let refusal = library_layout_not_written(title, &error);
        self.restore_library_numbering(actor, previous).await?;
        Err(refusal)
    }

    /// Put back the Library numbering `previous` held, and its record that
    /// the files follow the layout, after a layout write failed. Only the
    /// numbering tag changes; any other tag saved since is kept. A restore
    /// records the title update like the save it undoes; a failed one is
    /// refused with `LIBRARY_NUMBERING_RESTORE_FAILED`.
    async fn restore_library_numbering(
        &self,
        actor: impl Into<crate::DomainEventActor>,
        previous: &Title,
    ) -> AppResult<()> {
        let numbering = previous.options.library_numbering;
        let titles = &self.services.catalog.titles;
        let restored = async {
            let layout_writes = library_layout_write_lock().lock().await;
            if titles.get_by_id(&previous.id).await?.is_none() {
                return Ok(None);
            }
            let settings = scryer_domain::TitleSettingsPatch {
                library_numbering: Some(numbering),
                ..Default::default()
            };
            // The switch allowance: the files are still named for `previous`.
            let restored = titles
                .update_metadata_for_numbering_switch(
                    &previous.id,
                    None,
                    None,
                    Some(settings),
                    None,
                )
                .await?;
            drop(layout_writes);
            AppResult::Ok(Some(restored))
        }
        .await;
        self.invalidate_monitored_title_matcher().await;
        match restored {
            Ok(Some(mut restored)) => {
                // The numbering is back; a failure to put back the record
                // that the files follow it leaves the record off, which only
                // makes matching and renames more careful.
                if previous.options.library_layout_applied {
                    match titles.set_library_layout_applied(&previous.id).await {
                        Ok(true) => {
                            if let Ok(Some(reread)) = titles.get_by_id(&previous.id).await {
                                restored = reread;
                            }
                        }
                        Ok(false) => {}
                        Err(error) => warn!(
                            title_id = %previous.id,
                            error = %error,
                            "restored the library numbering but not the record that the files follow its layout"
                        ),
                    }
                }
                self.emit_title_updated_activity(actor, &restored).await;
                Ok(())
            }
            Ok(None) => Ok(()),
            Err(error) => {
                warn!(
                    title_id = %previous.id,
                    error = %error,
                    "failed to restore the library numbering after its layout could not be written"
                );
                Err(AppError::validation_refused(
                    crate::LibraryReason::NumberingRestoreFailed,
                    "the library numbering was changed, but its episode layout could not be written and the previous numbering could not be put back; no file moved",
                ))
            }
        }
    }

    /// Write the community layout `bridge` gives the title's episodes,
    /// freezing each entry's season the first time it is laid out. Only what
    /// differs from the stored rows is written; an unchanged layout writes
    /// nothing.
    ///
    /// Runs under [`library_layout_write_lock`] and re-reads the title's
    /// setting first, so a hydration that started before a switch away from
    /// Community never writes a layout after the switch cleared it. Without a
    /// community bridge to read, the stored layout is left as it is: frozen
    /// seasons never shift because SMG served nothing this time.
    async fn write_community_layout(
        &self,
        title: &Title,
        bridge: Option<&scryer_domain::AnimeNumberingBridge>,
    ) -> AppResult<()> {
        let Some(bridge) = bridge.filter(|bridge| !bridge.source.is_tvdb_alternate_order()) else {
            return Ok(());
        };
        let _layout_writes = library_layout_write_lock().lock().await;
        let Some(current) = self.services.catalog.titles.get_by_id(&title.id).await? else {
            return Ok(());
        };
        if current.options.effective_library_numbering()
            != scryer_domain::LibraryNumbering::Community
        {
            return Ok(());
        }
        let numbering = scryer_domain::LibraryNumbering::Community.as_str();
        let shows = &self.services.catalog.shows;
        let episodes = shows.list_episodes_for_title(&title.id).await?;
        let frozen = shows
            .list_layout_season_assignments(&title.id, numbering)
            .await?;
        let planned = episodes
            .iter()
            .map(|episode| scryer_domain::CommunityLayoutEpisode {
                id: &episode.id,
                season_number: episode.season_number.as_deref(),
                episode_number: episode.episode_number.as_deref(),
            })
            .collect::<Vec<_>>();
        let mut plan = scryer_domain::plan_community_layout(Some(bridge), &planned, &frozen);
        for drift in &plan.drift {
            // The frozen season stays; the folder already exists under it.
            warn!(
                title_id = %title.id,
                entry_key = %drift.entry_key,
                frozen_season = drift.frozen_season_number,
                served_season = drift.served_season_number,
                "a frozen community season differs from the season SMG now serves"
            );
        }
        let writes = episodes
            .iter()
            .filter_map(|episode| {
                let layout = plan.layouts.remove(&episode.id).flatten();
                (episode.layout != layout).then(|| crate::EpisodeLayoutWrite {
                    episode_id: episode.id.clone(),
                    entry_key: layout
                        .as_ref()
                        .and_then(|_| plan.episode_entry_keys.get(&episode.id).cloned()),
                    layout,
                })
            })
            .collect::<Vec<_>>();
        if writes.is_empty() && plan.new_assignments.is_empty() && plan.rekeyed.is_empty() {
            return Ok(());
        }
        shows
            .apply_episode_layouts(
                &title.id,
                numbering,
                &plan.rekeyed,
                &plan.new_assignments,
                &writes,
            )
            .await?;
        debug!(
            title_id = %title.id,
            episodes_written = writes.len(),
            seasons_frozen = plan.new_assignments.len(),
            seasons_rekeyed = plan.rekeyed.len(),
            "wrote the community library layout"
        );
        Ok(())
    }

    /// The episode layouts saving `numbering` on `title` would leave, computed
    /// in memory from the stored bridge, episodes and frozen seasons, exactly
    /// as the save and [`Self::write_community_layout`] would write them.
    /// Official leaves no layout. Community without a stored community bridge
    /// keeps the stored layout, as the save does until hydration serves one.
    /// Writes nothing.
    pub(crate) async fn proposed_library_layouts(
        &self,
        title: &Title,
        numbering: scryer_domain::LibraryNumbering,
    ) -> AppResult<crate::library::rename::ProposedEpisodeLayouts> {
        use scryer_domain::{LibraryNumbering, NumberingBridgeSource};
        if numbering != LibraryNumbering::Community {
            return Ok(Default::default());
        }
        let shows = &self.services.catalog.shows;
        let episodes = shows.list_episodes_for_title(&title.id).await?;
        let bridge = shows
            .get_anime_numbering_bridge(&title.id)
            .await?
            .filter(|bridge| {
                bridge.source == NumberingBridgeSource::AnimeCommunity
                    && bridge.has_community_layout()
                    && !bridge.source.is_tvdb_alternate_order()
            });
        let Some(bridge) = bridge else {
            return Ok(episodes
                .into_iter()
                .map(|episode| (episode.id, episode.layout))
                .collect());
        };
        let frozen = shows
            .list_layout_season_assignments(&title.id, numbering.as_str())
            .await?;
        let planned = episodes
            .iter()
            .map(|episode| scryer_domain::CommunityLayoutEpisode {
                id: &episode.id,
                season_number: episode.season_number.as_deref(),
                episode_number: episode.episode_number.as_deref(),
            })
            .collect::<Vec<_>>();
        Ok(scryer_domain::plan_community_layout(Some(&bridge), &planned, &frozen).layouts)
    }

    /// Whether the title keeps frozen community seasons, which keeps its
    /// community layout available even after SMG stops numbering any entry.
    /// A failed read answers yes, so the choice is never withdrawn by mistake.
    async fn title_holds_frozen_community_layout(&self, title_id: &str) -> bool {
        match self
            .services
            .catalog
            .shows
            .list_layout_season_assignments(
                title_id,
                scryer_domain::LibraryNumbering::Community.as_str(),
            )
            .await
        {
            Ok(frozen) => !frozen.is_empty(),
            Err(error) => {
                warn!(
                    title_id = %title_id,
                    error = %error,
                    "failed to read the frozen community seasons"
                );
                true
            }
        }
    }

    /// Apply a [`HydrationResult`] to a title: persist metadata, create
    /// seasons/episodes, and enrich with anime mapping data.
    async fn apply_hydration_result(
        &self,
        title: Title,
        result: super::HydrationResult,
        source: HydrationSource,
    ) -> AppResult<Title> {
        let _location_guard = self
            .acquire_location_title_mutation(
                &crate::location::ownership_guard::TITLE_HYDRATION_ENTRY,
                &title.id,
            )
            .await?;
        let has_episodes = self
            .facet_registry
            .get(&title.facet)
            .is_some_and(|h| h.has_episodes());

        if has_episodes {
            debug!(
                hydration_source = source.as_str(),
                facet = title.facet.as_str(),
                title_id = %title.id,
                seasons = result.seasons.len(),
                episodes = result.episodes.len(),
                "received series metadata from gateway"
            );
        }

        let mut metadata_update = result.metadata_update;

        // Anime facts from the primary mapping; a fact it lacks keeps the
        // stored one.
        if let Some(primary) =
            crate::catalog::facets::handler::primary_anime_mapping(&result.anime_mappings)
        {
            metadata_update.anime_facts = scryer_domain::AnimeFacts {
                mal_score: primary.score.filter(|score| score.is_finite()),
                media_type: scryer_domain::AnimeMediaType::from_provider(&primary.anime_media_type),
                status: scryer_domain::AnimeStatus::from_provider(&primary.status),
            };
        }
        // Whether a community layout exists is read off the bridge this
        // hydration carried, so the Library numbering choice can be offered
        // whatever Release numbering did to the stored bridge row. Frozen
        // seasons keep it available after SMG stops numbering the entries:
        // the library is still laid out by them.
        if has_episodes {
            if result
                .anime_numbering_bridge
                .as_ref()
                .is_some_and(scryer_domain::AnimeNumberingBridge::has_community_layout)
            {
                metadata_update.community_layout_available = Some(true);
            } else if title.options.community_layout_available
                && !self.title_holds_frozen_community_layout(&title.id).await
            {
                metadata_update.community_layout_available = Some(false);
            }
        }
        let recommendation_external_ids =
            crate::catalog::facets::handler::external_ids_from_hydration_metadata(
                title.external_ids.clone(),
                &metadata_update,
            );
        let movie_availability_metadata_changed = crate::facet_definition(&title.facet).has_release_windows
            && (metadata_update
                .movie_release_dates
                .as_ref()
                .is_some_and(|dates| title.movie_release_dates.as_ref() != Some(dates))
                || metadata_update
                    .digital_release_date
                    .as_ref()
                    .is_some_and(|date| title.digital_release_date.as_ref() != Some(date))
                || metadata_update
                    .first_aired
                    .as_ref()
                    .is_some_and(|date| title.first_aired.as_ref() != Some(date)));
        let persistence_started_at = Instant::now();

        let title = match self
            .services
            .catalog
            .titles
            .update_title_hydrated_metadata(&title.id, metadata_update)
            .await
        {
            Ok(updated) => {
                // Hydration is the main writer of names, aliases, year and
                // external ids; without this the matcher would keep serving
                // pre-hydration identities until some other write dirtied it.
                self.invalidate_monitored_title_matcher().await;
                self.runtime
                    .acquisition
                    .target_cache
                    .mark_title(&updated.id);
                // The missing-subtitle list sorts by name; hydration reports
                // no event of its own for a rename.
                if updated.name != title.name {
                    self.mark_subtitle_missing_titles(std::slice::from_ref(&updated.id))
                        .await;
                }
                if movie_availability_metadata_changed {
                    self.runtime.acquisition.acquisition_wake.notify_one();
                }
                // A settings change may have queued a refresh while this
                // request was in flight. The metadata write clears retry
                // state, so restore it after persisting an old-market result.
                if crate::facet_definition(&updated.facet).has_release_windows
                    && let Some(dates) = updated.movie_release_dates.as_ref()
                    && !dates.market.eq_ignore_ascii_case(
                        &self
                            .movie_availability_settings_for_library(&updated.library_id)
                            .await?
                            .release_market,
                    )
                {
                    self.services
                        .catalog
                        .titles
                        .mark_title_metadata_hydration_due_now(&updated.id)
                        .await?;
                    self.runtime.catalog.title_hydration_wake.notify_one();
                }
                updated
            }
            Err(err) => {
                warn!(
                    hydration_source = source.as_str(),
                    facet = title.facet.as_str(),
                    title_id = %title.id,
                    error = %err,
                    "failed to persist metadata"
                );
                // A deterministic failure is reported to the caller so the
                // retry scheduler can stop instead of replaying the identical
                // write; transient failures keep today's tolerant behaviour
                // and continue with the pre-hydration title.
                if err.repository_kind()
                    == Some(crate::RepositoryErrorKind::TitleExternalIdConflict)
                {
                    return Err(err);
                }
                title
            }
        };

        let pinned_order = episode_order::pinned_row_order(&title);
        let followed_order = if has_episodes {
            self.services
                .catalog
                .shows
                .get_followed_episode_order(&title.id)
                .await?
        } else {
            None
        };
        let row_numbering = episode_order::row_numbering(
            pinned_order,
            followed_order,
            &result.episode_orders,
            &result.seasons,
            &result.episodes,
        );
        match &row_numbering {
            episode_order::RowNumbering::Unknown => {
                debug!(
                    title_id = %title.id,
                    "hydration carried no episode orders; keeping the episodes of the pinned order"
                );
            }
            episode_order::RowNumbering::Pinned {
                order,
                seasons,
                episodes,
            } => {
                let created_unmonitored = self
                    .switch_episode_order(
                        &title,
                        followed_order,
                        Some(*order),
                        episodes,
                        &result.episodes,
                        &result.episode_orders,
                    )
                    .await?;
                self.create_series_catalog(
                    &title,
                    SeriesCatalogMetadata {
                        seasons,
                        episodes,
                        official_episodes: Some(&result.episodes),
                        created_unmonitored: &created_unmonitored,
                        anime_mappings: &result.anime_mappings,
                        anime_movies: &result.anime_movies,
                        movie_metadata: &result.movie_metadata,
                    },
                )
                .await;
            }
            episode_order::RowNumbering::Official => {
                let created_unmonitored = if result.episodes.is_empty() {
                    HashSet::new()
                } else {
                    self.switch_episode_order(
                        &title,
                        followed_order,
                        None,
                        &result.episodes,
                        &result.episodes,
                        &result.episode_orders,
                    )
                    .await?
                };
                // Rows still in another order are not rewritten by official
                // number.
                let rows_are_official = followed_order.is_none() || !result.episodes.is_empty();
                if rows_are_official && !(result.seasons.is_empty() && result.episodes.is_empty())
                {
                    self.create_series_catalog(
                        &title,
                        SeriesCatalogMetadata {
                            seasons: &result.seasons,
                            episodes: &result.episodes,
                            official_episodes: None,
                            created_unmonitored: &created_unmonitored,
                            anime_mappings: &result.anime_mappings,
                            anime_movies: &result.anime_movies,
                            movie_metadata: &result.movie_metadata,
                        },
                    )
                    .await;
                }
                if rows_are_official {
                    self.replace_numbering_bridge_after_hydration(
                        &title,
                        result.anime_numbering_bridge.as_ref(),
                        &result.episode_orders,
                    )
                    .await;
                }
            }
        }
        if has_episodes {
            self.write_library_layout_after_hydration(
                &title,
                result.anime_numbering_bridge.as_ref(),
            )
            .await;
        }

        tracing::debug!(
            hydration_source = source.as_str(),
            facet = title.facet.as_str(),
            title_id = %title.id,
            seasons = result.seasons.len(),
            episodes = result.episodes.len(),
            elapsed_ms = persistence_started_at.elapsed().as_millis(),
            "metadata hydration persistence complete"
        );

        self.refresh_or_queue_title_more_like_this_after_hydration(
            &title,
            &recommendation_external_ids,
            &result.more_like_this,
            source,
        )
        .await;

        if title
            .poster_url
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            self.runtime.catalog.poster_wake.notify_one();
        }
        if title
            .background_url
            .as_ref()
            .is_some_and(|value| !value.trim().is_empty())
        {
            self.runtime.catalog.fanart_wake.notify_one();
        }

        Ok(title)
    }

    async fn refresh_or_queue_title_more_like_this_after_hydration(
        &self,
        title: &Title,
        external_ids: &[scryer_domain::ExternalId],
        seeded_more_like_this: &[crate::DiscoveryTitle],
        source: HydrationSource,
    ) {
        if source.refresh_recommendations_inline() {
            let started_at = Instant::now();
            if let Err(err) = self
                .refresh_title_more_like_this_after_hydration_once(
                    title,
                    external_ids,
                    seeded_more_like_this,
                    source,
                )
                .await
            {
                warn!(
                    hydration_source = source.as_str(),
                    facet = title.facet.as_str(),
                    title_id = %title.id,
                    error = %err,
                    elapsed_ms = started_at.elapsed().as_millis(),
                    "failed to refresh title recommendations inline; keeping existing recommendations"
                );
            }
            return;
        }

        self.queue_title_more_like_this_refresh(
            title,
            external_ids,
            seeded_more_like_this,
            source,
            false,
        )
        .await;
    }

    /// Queues a background refresh and wakes a worker. With
    /// `skip_if_in_flight`, a title whose refresh is already running gets no
    /// follow-up run. Returns whether a run was queued.
    async fn queue_title_more_like_this_refresh(
        &self,
        title: &Title,
        external_ids: &[scryer_domain::ExternalId],
        seeded_more_like_this: &[crate::DiscoveryTitle],
        source: HydrationSource,
        skip_if_in_flight: bool,
    ) -> bool {
        self.ensure_title_recommendation_refresh_workers_started()
            .await;
        let job = TitleRecommendationRefreshJob::new(
            title.clone(),
            external_ids.to_vec(),
            seeded_more_like_this.to_vec(),
            source,
        );
        let outcome = {
            let mut queue = self
                .runtime
                .catalog
                .title_recommendation_refresh_queue
                .lock()
                .await;
            if skip_if_in_flight {
                queue.enqueue_unless_in_flight(job)
            } else {
                queue.enqueue(job)
            }
        };

        match outcome {
            TitleRecommendationRefreshEnqueueOutcome::Queued => tracing::debug!(
                hydration_source = source.as_str(),
                facet = title.facet.as_str(),
                title_id = %title.id,
                seeded_count = seeded_more_like_this.len(),
                "queued title recommendations refresh after hydration"
            ),
            TitleRecommendationRefreshEnqueueOutcome::ReplacedPending => debug!(
                hydration_source = source.as_str(),
                facet = title.facet.as_str(),
                title_id = %title.id,
                seeded_count = seeded_more_like_this.len(),
                "coalesced pending title recommendations refresh after hydration"
            ),
            TitleRecommendationRefreshEnqueueOutcome::QueuedAfterInFlight => debug!(
                hydration_source = source.as_str(),
                facet = title.facet.as_str(),
                title_id = %title.id,
                seeded_count = seeded_more_like_this.len(),
                "queued follow-up title recommendations refresh after in-flight refresh"
            ),
            TitleRecommendationRefreshEnqueueOutcome::SkippedInFlight => {
                debug!(
                    hydration_source = source.as_str(),
                    facet = title.facet.as_str(),
                    title_id = %title.id,
                    "title recommendations refresh already running; no follow-up queued"
                );
                return false;
            }
        }
        self.runtime
            .catalog
            .title_recommendation_refresh_wake
            .notify_one();
        true
    }

    pub(crate) async fn queue_title_more_like_this_refresh_if_due(
        &self,
        title: &Title,
        source: HydrationSource,
    ) -> AppResult<bool> {
        if crate::discovery::title_recommendations_subject(title, &[]).is_none() {
            debug!(
                hydration_source = source.as_str(),
                facet = title.facet.as_str(),
                title_id = %title.id,
                "skipping background title recommendations freshness check: title has no recommendation subject ids"
            );
            return Ok(false);
        }

        let existing = self
            .services
            .library
            .discovery
            .list_title_more_like_this_items(&title.id, 1)
            .await?;
        let now = self.runtime.environment.now();
        // A successful zero-result refresh intentionally stores no marker row;
        // those titles stay due so sparse SMG recommendation coverage can fill
        // in as upstream discovery data improves.
        let due =
            title_more_like_this_refresh_due(now, existing.first().map(|item| item.updated_at));
        if !due {
            return Ok(false);
        }

        if source.refresh_recommendations_inline() {
            self.refresh_or_queue_title_more_like_this_after_hydration(title, &[], &[], source)
                .await;
            return Ok(true);
        }
        // A refresh already running for this title answers this check too.
        Ok(self
            .queue_title_more_like_this_refresh(title, &[], &[], source, true)
            .await)
    }

    async fn ensure_title_recommendation_refresh_workers_started(&self) {
        let should_start = {
            let mut queue = self
                .runtime
                .catalog
                .title_recommendation_refresh_queue
                .lock()
                .await;
            queue.mark_workers_started()
        };
        if !should_start {
            return;
        }

        for worker_index in 0..TITLE_RECOMMENDATION_REFRESH_WORKER_COUNT {
            let app = self.clone();
            self.restore_coordinator().spawn_task(async move {
                app.run_title_recommendation_refresh_worker(worker_index)
                    .await;
            });
        }
    }

    async fn run_title_recommendation_refresh_worker(&self, worker_index: usize) {
        while let Some(work) = next_title_recommendation_refresh_work(
            &self.runtime.catalog.title_recommendation_refresh_queue,
            &self.runtime.catalog.title_recommendation_refresh_wake,
            &self.restore_coordinator().shutdown_workers,
        )
        .await
        {
            match work {
                TitleRecommendationRefreshWork::Single(job) => {
                    self.run_and_complete_title_recommendation_refresh(
                        *job,
                        TitleRecommendationRequestPacing::Unpaced,
                        worker_index,
                    )
                    .await;
                }
                TitleRecommendationRefreshWork::Batch(jobs) => {
                    self.run_title_recommendation_refresh_batch(jobs, worker_index)
                        .await;
                }
            }
        }
    }

    /// Runs one job by itself and settles it in the queue, however it ends.
    async fn run_and_complete_title_recommendation_refresh(
        &self,
        job: TitleRecommendationRefreshJob,
        pacing: TitleRecommendationRequestPacing,
        worker_index: usize,
    ) {
        let title_id = job.title.id.clone();
        self.run_queued_title_more_like_this_refresh(job, pacing, worker_index)
            .await;
        self.complete_title_recommendation_refresh(&title_id).await;
    }

    /// Settles one title in the queue and wakes a worker for what is pending.
    async fn complete_title_recommendation_refresh(&self, title_id: &str) {
        let has_pending = {
            let mut queue = self
                .runtime
                .catalog
                .title_recommendation_refresh_queue
                .lock()
                .await;
            queue.complete(title_id);
            queue.has_pending()
        };
        if has_pending {
            self.runtime
                .catalog
                .title_recommendation_refresh_wake
                .notify_one();
        }
    }

    /// Refreshes the titles of one paced batch with one gateway request. A
    /// title the batch could not refresh is run by itself, so one bad subject
    /// does not cost the others their recommendations. Every job is settled in
    /// the queue exactly once.
    async fn run_title_recommendation_refresh_batch(
        &self,
        jobs: Vec<TitleRecommendationRefreshJob>,
        worker_index: usize,
    ) {
        let started_at = Instant::now();
        let language = self.metadata_language().await;
        let mut inputs = Vec::with_capacity(jobs.len());
        let mut requested = Vec::with_capacity(jobs.len());
        for job in jobs {
            let Some((subject, source_target_keys)) =
                title_recommendations_refresh_subject(&job.title, &job.external_ids, job.source)
            else {
                self.complete_title_recommendation_refresh(&job.title.id)
                    .await;
                continue;
            };
            inputs.push(title_more_like_this_input(subject, &language));
            requested.push((job, source_target_keys));
        }
        if requested.is_empty() {
            return;
        }

        let answers = self
            .services
            .library
            .metadata_gateway
            .title_recommendations_batch(&inputs)
            .await;
        let mut retry = Vec::new();
        match answers {
            Ok(answers) if answers.len() == requested.len() => {
                for ((job, source_target_keys), answer) in requested.into_iter().zip(answers) {
                    let stored = self
                        .store_title_more_like_this(
                            &job.title.id,
                            &source_target_keys,
                            &answer.results,
                            &language,
                        )
                        .await;
                    match stored {
                        Ok(()) => {
                            debug!(
                                hydration_source = job.source.as_str(),
                                facet = job.title.facet.as_str(),
                                title_id = %job.title.id,
                                worker_index,
                                elapsed_ms = job.queued_at.elapsed().as_millis(),
                                "completed batched title recommendations refresh"
                            );
                            self.complete_title_recommendation_refresh(&job.title.id)
                                .await;
                        }
                        Err(error) => {
                            warn!(
                                hydration_source = job.source.as_str(),
                                facet = job.title.facet.as_str(),
                                title_id = %job.title.id,
                                worker_index,
                                error = %error,
                                "storing batched title recommendations failed; retrying the title by itself"
                            );
                            retry.push(job);
                        }
                    }
                }
            }
            Ok(answers) => {
                warn!(
                    worker_index,
                    requested = requested.len(),
                    answered = answers.len(),
                    "title recommendations batch answered the wrong number of titles; retrying each by itself"
                );
                retry.extend(requested.into_iter().map(|(job, _)| job));
            }
            Err(error) => {
                warn!(
                    worker_index,
                    titles = requested.len(),
                    error = %error,
                    elapsed_ms = started_at.elapsed().as_millis(),
                    "title recommendations batch failed; retrying each title by itself"
                );
                retry.extend(requested.into_iter().map(|(job, _)| job));
            }
        }

        for job in retry {
            // Retrying a whole batch takes a while; whoever opens a title
            // meanwhile does not wait for it.
            while let Some(waiting) = self.take_unpaced_title_recommendation_refresh().await {
                self.run_and_complete_title_recommendation_refresh(
                    *waiting,
                    TitleRecommendationRequestPacing::Unpaced,
                    worker_index,
                )
                .await;
            }
            self.run_and_complete_title_recommendation_refresh(
                job,
                TitleRecommendationRequestPacing::Paced,
                worker_index,
            )
            .await;
        }
    }

    /// The next job that needs no slot; `None` once workers shut down.
    async fn take_unpaced_title_recommendation_refresh(
        &self,
    ) -> Option<Box<TitleRecommendationRefreshJob>> {
        if self.restore_coordinator().shutdown_workers.is_cancelled() {
            return None;
        }
        self.runtime
            .catalog
            .title_recommendation_refresh_queue
            .lock()
            .await
            .take_unpaced()
    }

    async fn run_queued_title_more_like_this_refresh(
        &self,
        job: TitleRecommendationRefreshJob,
        pacing: TitleRecommendationRequestPacing,
        worker_index: usize,
    ) {
        let TitleRecommendationRefreshJob {
            title,
            external_ids,
            seeded_more_like_this,
            source,
            queued_at,
        } = job;

        let mut last_error = None;
        for attempt in 1_u32..=3 {
            // Every attempt is a gateway request of its own, so a paced job
            // waits for a slot each time.
            if pacing == TitleRecommendationRequestPacing::Paced {
                let slot = self
                    .runtime
                    .catalog
                    .title_recommendation_refresh_queue
                    .lock()
                    .await
                    .reserve_paced_slot(tokio::time::Instant::now());
                tokio::select! {
                    biased;
                    _ = self.restore_coordinator().shutdown_workers.cancelled() => return,
                    _ = tokio::time::sleep_until(slot) => {},
                }
            }
            let attempt_started_at = Instant::now();
            match self
                .refresh_title_more_like_this_after_hydration_once(
                    &title,
                    &external_ids,
                    &seeded_more_like_this,
                    source,
                )
                .await
            {
                Ok(()) => {
                    tracing::debug!(
                        hydration_source = source.as_str(),
                        facet = title.facet.as_str(),
                        title_id = %title.id,
                        worker_index,
                        attempts = attempt,
                        elapsed_ms = queued_at.elapsed().as_millis(),
                        attempt_elapsed_ms = attempt_started_at.elapsed().as_millis(),
                        "completed queued title recommendations refresh"
                    );
                    return;
                }
                Err(err) => {
                    let error = err.to_string();
                    warn!(
                        hydration_source = source.as_str(),
                        facet = title.facet.as_str(),
                        title_id = %title.id,
                        worker_index,
                        attempt,
                        error = %error,
                        attempt_elapsed_ms = attempt_started_at.elapsed().as_millis(),
                        "queued title recommendations refresh attempt failed"
                    );
                    last_error = Some(error);
                    if attempt < 3 {
                        tokio::time::sleep(Duration::from_secs(1 << (attempt - 1))).await;
                    }
                }
            }
        }

        warn!(
            hydration_source = source.as_str(),
            facet = title.facet.as_str(),
            title_id = %title.id,
            worker_index,
            attempts = 3,
            error = %last_error.unwrap_or_else(|| "unknown error".to_string()),
            elapsed_ms = queued_at.elapsed().as_millis(),
            "queued title recommendations refresh exhausted retries"
        );
    }

    async fn refresh_title_more_like_this_after_hydration_once(
        &self,
        title: &Title,
        external_ids: &[scryer_domain::ExternalId],
        seeded_more_like_this: &[crate::DiscoveryTitle],
        source: HydrationSource,
    ) -> AppResult<()> {
        let Some((subject, source_target_keys)) =
            title_recommendations_refresh_subject(title, external_ids, source)
        else {
            return Ok(());
        };

        let language = self.metadata_language().await;
        if !seeded_more_like_this.is_empty() {
            return self
                .store_title_more_like_this(
                    &title.id,
                    &source_target_keys,
                    seeded_more_like_this,
                    &language,
                )
                .await;
        }
        let answer = self
            .services
            .library
            .metadata_gateway
            .title_recommendations(&title_more_like_this_input(subject, &language))
            .await?;
        self.store_title_more_like_this(
            &title.id,
            &source_target_keys,
            &answer.results,
            &language,
        )
        .await
    }

    /// Replaces the stored recommendations of one title.
    async fn store_title_more_like_this(
        &self,
        title_id: &str,
        source_target_keys: &[String],
        recommendations: &[crate::DiscoveryTitle],
        language: &str,
    ) -> AppResult<()> {
        let now = self.runtime.environment.now();
        let records = crate::discovery::title_more_like_this_item_records(
            title_id,
            source_target_keys,
            recommendations,
            TITLE_MORE_LIKE_THIS_HYDRATION_LIMIT,
            now,
        )?;

        // Per-title work, so it stays out of the log at INFO. The store write
        // holds the single writer for its whole transaction; when it grows with
        // the catalog this histogram is what shows it, without a scan's worth of
        // log lines.
        let write_started_at = Instant::now();
        let outcome = self
            .services
            .library
            .discovery
            .replace_title_more_like_this_items(title_id, language, &records)
            .await;
        metrics::histogram!(
            "scryer_title_recommendations_store_duration_seconds",
            "outcome" => if outcome.is_ok() { "ok" } else { "error" },
        )
        .record(write_started_at.elapsed().as_secs_f64());
        metrics::histogram!("scryer_title_recommendations_card_count").record(records.len() as f64);
        outcome?;

        Ok(())
    }
}
impl AppUseCase {
    pub async fn hydrate_all_titles_for_current_language(&self) -> AppResult<u32> {
        const HYDRATE_ALL_TITLES_BATCH_SIZE: usize = 100;

        let mut refreshed = 0_u32;
        let mut after_id = None;
        loop {
            let titles = self
                .services
                .catalog
                .titles
                .list_page_after_id(after_id.clone(), HYDRATE_ALL_TITLES_BATCH_SIZE)
                .await?;
            if titles.is_empty() {
                break;
            }
            after_id = titles.last().map(|title| title.id.clone());
            refreshed += titles.len() as u32;
            let targets = titles
                .into_iter()
                .map(|title| HydrationTarget {
                    title,
                    requested_tvdb_id: None,
                    requested_movie_ref: None,
                    sync_wanted_after_completion: false,
                    source: HydrationSource::Maintenance,
                })
                .collect::<Vec<_>>();
            let _ = self.hydrate_titles_bulk(targets).await?;
            debug!(
                refreshed_titles = refreshed,
                batch_size = HYDRATE_ALL_TITLES_BATCH_SIZE,
                "metadata rehydration processed title batch"
            );
        }
        Ok(refreshed)
    }
}
impl AppUseCase {
    pub async fn rehydrate_all_metadata(&self, actor: &User, language: &str) -> AppResult<u64> {
        self.require_app_permission(actor, scryer_domain::AppPermission::ManageCatalogSettings)
            .await?;

        let language = crate::normalize_metadata_language_code(language).ok_or_else(|| {
            AppError::validation_refused(
                crate::CatalogReason::MetadataLanguageInvalid,
                format!(
                    "metadata language must be one of {}",
                    crate::metadata_language_choices()
                ),
            )
        })?;

        self.services
            .config
            .settings
            .upsert_setting_json(
                SETTINGS_SCOPE_SYSTEM,
                METADATA_LANGUAGE_KEY,
                None,
                scryer_codec::json::to_string(&language)
                    .map_err(|error| AppError::Repository(error.to_string()))?,
                "rehydrate_metadata",
                Some(actor.id.clone()),
            )
            .await?;

        let cleared = self
            .services
            .catalog
            .titles
            .clear_metadata_language_for_all()
            .await?;
        // `metadata_language` is the language the matcher tags every untagged
        // name with, so clearing it catalog-wide reshapes every identity.
        self.invalidate_monitored_title_matcher().await;
        let discovery_app = self.clone();
        let discovery_language = language.clone();
        self.restore_coordinator().spawn_task(async move {
            match discovery_app
                .refresh_public_discovery_feed_now(JobTriggerSource::SystemInternal)
                .await
            {
                Ok(()) => {
                    info!(
                        language = %discovery_language,
                        "public discovery feed refreshed after metadata language change"
                    );
                }
                Err(error) => {
                    warn!(
                        error = %error,
                        language = %discovery_language,
                        "public discovery feed refresh failed after metadata language change"
                    );
                }
            }
        });
        let app = self.clone();
        self.restore_coordinator().spawn_task(async move {
            match app.hydrate_all_titles_for_current_language().await {
                Ok(refreshed) => {
                    info!(
                        language = %language,
                        titles_cleared = cleared,
                        titles_refreshed = refreshed,
                        "metadata rehydration completed"
                    );
                }
                Err(error) => {
                    warn!(
                        error = %error,
                        language = %language,
                        titles_cleared = cleared,
                        "metadata rehydration failed"
                    );
                }
            }
        });

        Ok(cleared)
    }
}
/// After successful hydration, sync wanted items for monitored titles.
async fn sync_wanted_after_hydration(app: &AppUseCase, title: &scryer_domain::Title) {
    if title.monitored && title.metadata_fetched_at.is_some() {
        app.sync_title_for_immediate_acquisition(title).await;
    }
}

#[cfg(test)]
mod numbering_bridge_from_orders_tests {
    use super::numbering_bridge_from_orders;
    use scryer_domain::{
        EpisodeOrderEntry, EpisodeOrderSet, NumberingBridgeSource, ReleaseNumbering,
    };

    fn entry(tvdb_id: i64, episode_number: i32, name: &str) -> EpisodeOrderEntry {
        EpisodeOrderEntry {
            tvdb_id,
            season_number: Some(1),
            episode_number: Some(episode_number),
            absolute_number: None,
            contiguous_absolute_number: None,
            name: name.to_string(),
            ..Default::default()
        }
    }

    /// Official 1..=3, alternate the same three episodes shifted by one, dvd the
    /// same three shifted by two, so the two alternate readings are telling
    /// apart by the offset they produce.
    pub(super) fn orders() -> Vec<EpisodeOrderSet> {
        vec![
            EpisodeOrderSet {
                season_type: "official".into(),
                entries: vec![
                    entry(9001, 1, "Lantern Pass"),
                    entry(9002, 2, "Salt Marsh Relay"),
                    entry(9003, 3, "Quarry Signal Tower"),
                ],
            },
            EpisodeOrderSet {
                season_type: "alternate".into(),
                entries: vec![
                    entry(9001, 2, "Lantern Pass"),
                    entry(9002, 3, "Salt Marsh Relay"),
                    entry(9003, 4, "Quarry Signal Tower"),
                ],
            },
            EpisodeOrderSet {
                season_type: "dvd".into(),
                entries: vec![
                    entry(9001, 3, "Lantern Pass"),
                    entry(9002, 4, "Salt Marsh Relay"),
                    entry(9003, 5, "Quarry Signal Tower"),
                ],
            },
        ]
    }

    fn first_offset(bridge: &scryer_domain::AnimeNumberingBridge) -> i32 {
        let season = &bridge.seasons[0];
        let range = &season.ranges[0];
        range.community_episode_start - range.tvdb_episode_start
    }

    #[cfg_attr(unit_test_group = "5", test)]
    fn auto_prefers_the_alternate_order_over_the_dvd_one() {
        let bridge = numbering_bridge_from_orders(&orders(), ReleaseNumbering::Auto)
            .expect("an alternate order should build a bridge");
        assert_eq!(bridge.source, NumberingBridgeSource::TvdbAlternate);
        assert_eq!(first_offset(&bridge), 1);
    }

    #[cfg_attr(unit_test_group = "5", test)]
    fn pinning_the_dvd_order_skips_the_alternate_one() {
        let bridge = numbering_bridge_from_orders(&orders(), ReleaseNumbering::Dvd)
            .expect("a dvd order should build a bridge");
        assert_eq!(bridge.source, NumberingBridgeSource::TvdbDvd);
        assert_eq!(first_offset(&bridge), 2);
    }

    #[cfg_attr(unit_test_group = "5", test)]
    fn pinning_the_alternate_order_never_falls_back_to_dvd() {
        let orders = vec![
            orders().swap_remove(0),
            EpisodeOrderSet {
                season_type: "dvd".into(),
                entries: vec![entry(9001, 3, "Lantern Pass")],
            },
        ];
        assert!(numbering_bridge_from_orders(&orders, ReleaseNumbering::Alternate).is_none());
    }

    #[cfg_attr(unit_test_group = "5", test)]
    fn orders_without_an_official_set_build_nothing() {
        let orders = vec![orders().swap_remove(1)];
        assert!(numbering_bridge_from_orders(&orders, ReleaseNumbering::Auto).is_none());
    }
}

/// Bulk hydration never asks SMG for episode orders, so it reaches the bridge
/// replacement with none. These cover the three readings of "no orders": keep a
/// TVDB-derived row, still honour an `Official` pin, and still clear an anime
/// community row SMG has stopped supplying.
#[cfg(all(test, unit_test_group = "5"))]
mod numbering_bridge_replacement_tests {
    use crate::lib_tests::bootstrap;
    use futures_util::FutureExt;
    use scryer_domain::{
        AnimeCommunitySeason, AnimeCommunitySeasonRange, AnimeNumberingBridge, MediaFacet,
        MovieReleaseDates, NewTitle, NumberingBridgeSource, ReleaseNumbering,
    };

    fn bridge(source: NumberingBridgeSource) -> AnimeNumberingBridge {
        AnimeNumberingBridge {
            source,
            generated_on: "fixture".into(),
            corroborating_order: None,
            seasons: vec![AnimeCommunitySeason {
                index: 1,
                ranges: vec![AnimeCommunitySeasonRange {
                    community_episode_start: 2,
                    community_episode_end: Some(30),
                    tvdb_season: 1,
                    tvdb_episode_start: 1,
                    tvdb_episode_end: Some(29),
                }],
                ..Default::default()
            }],
        }
    }

    #[tokio::test]
    async fn persisting_revised_movie_release_dates_wakes_acquisition() {
        let (app, user) = bootstrap();
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Revised Release Schedule".into(),
                    facet: MediaFacet::Movie,
                    monitored: true,
                    ..Default::default()
                },
            )
            .await
            .expect("create movie title");
        let _ = app
            .runtime
            .acquisition
            .acquisition_wake
            .notified()
            .now_or_never();

        let hydrated = app
            .apply_hydration_result(
                title,
                crate::catalog::facets::handler::HydrationResult {
                    metadata_update: crate::TitleMetadataUpdate {
                        metadata_fetched_at: Some("2026-10-06T00:00:00Z".into()),
                        movie_release_dates: Some(MovieReleaseDates {
                            market: "US".into(),
                            fetched: true,
                            theatrical_dates: vec!["2026-02-01".into()],
                            digital_dates: vec!["2026-11-01".into()],
                            physical_dates: vec!["2026-11-15".into()],
                            ..Default::default()
                        }),
                        ..Default::default()
                    },
                    ..Default::default()
                },
                super::HydrationSource::Interactive,
            )
            .await
            .expect("persist revised movie dates");
        assert!(hydrated.movie_release_dates.is_some());
        assert!(
            app.runtime
                .acquisition
                .acquisition_wake
                .notified()
                .now_or_never()
                .is_some(),
            "persisted availability changes must wake the acquisition scheduler"
        );
    }

    /// The preserve case: an ordinary bulk sweep must leave a TVDB-derived row
    /// exactly where it is, or every sweep would delete the numbering the
    /// import and search lanes depend on.
    #[tokio::test]
    async fn a_bulk_hydration_without_orders_keeps_a_tvdb_sourced_bridge() {
        let (app, user) = bootstrap();
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Harbor Kiln".into(),
                    facet: MediaFacet::Series,
                    ..Default::default()
                },
            )
            .await
            .expect("create the series title");
        app.services
            .catalog
            .shows
            .replace_anime_numbering_bridge(
                &title.id,
                Some(&bridge(NumberingBridgeSource::TvdbAlternate)),
            )
            .await
            .expect("store the derived bridge");

        app.replace_numbering_bridge_after_hydration(&title, None, &[])
            .await;

        let stored = app
            .services
            .catalog
            .shows
            .get_anime_numbering_bridge(&title.id)
            .await
            .expect("read the bridge back");
        assert_eq!(
            stored.map(|stored| stored.source),
            Some(NumberingBridgeSource::TvdbAlternate),
            "a sweep that fetched no orders must not delete the derived bridge"
        );
    }

    /// Pinning a title back to the official order is an operator decision, and
    /// it clears the row even on a sweep that carried no orders.
    #[tokio::test]
    async fn an_official_pin_still_clears_a_tvdb_sourced_bridge() {
        let (app, user) = bootstrap();
        let mut title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Salt Marsh Relay".into(),
                    facet: MediaFacet::Series,
                    ..Default::default()
                },
            )
            .await
            .expect("create the series title");
        app.services
            .catalog
            .shows
            .replace_anime_numbering_bridge(
                &title.id,
                Some(&bridge(NumberingBridgeSource::TvdbDvd)),
            )
            .await
            .expect("store the derived bridge");
        title.options.release_numbering = Some(ReleaseNumbering::Official);

        app.replace_numbering_bridge_after_hydration(&title, None, &[])
            .await;

        assert!(
            app.services
                .catalog
                .shows
                .get_anime_numbering_bridge(&title.id)
                .await
                .expect("read the bridge back")
                .is_none(),
            "an official pin must clear the derived bridge"
        );
    }

    /// The anime lane is untouched: SMG owning the bridge means SMG dropping it
    /// clears the row, exactly as before this change.
    #[tokio::test]
    async fn an_anime_community_bridge_is_still_cleared_when_smg_stops_supplying_one() {
        let (app, user) = bootstrap();
        let title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Quarry Signal Tower".into(),
                    facet: MediaFacet::Anime,
                    ..Default::default()
                },
            )
            .await
            .expect("create the anime title");
        app.services
            .catalog
            .shows
            .replace_anime_numbering_bridge(
                &title.id,
                Some(&bridge(NumberingBridgeSource::AnimeCommunity)),
            )
            .await
            .expect("store the community bridge");

        app.replace_numbering_bridge_after_hydration(&title, None, &[])
            .await;

        assert!(
            app.services
                .catalog
                .shows
                .get_anime_numbering_bridge(&title.id)
                .await
                .expect("read the bridge back")
                .is_none(),
            "a community bridge SMG no longer supplies must be cleared"
        );
    }

    async fn stored_source(
        app: &crate::AppUseCase,
        title_id: &str,
    ) -> Option<NumberingBridgeSource> {
        app.services
            .catalog
            .shows
            .get_anime_numbering_bridge(title_id)
            .await
            .expect("read the bridge back")
            .map(|stored| stored.source)
    }

    /// A pinned TVDB order is the operator's explicit choice, so it beats the
    /// community bridge SMG supplies for an anime title.
    #[tokio::test]
    async fn a_pinned_order_beats_the_anime_community_bridge() {
        let (app, user) = bootstrap();
        let mut title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Lantern Pass Choir".into(),
                    facet: MediaFacet::Anime,
                    ..Default::default()
                },
            )
            .await
            .expect("create the anime title");
        title.options.release_numbering = Some(ReleaseNumbering::Dvd);

        app.replace_numbering_bridge_after_hydration(
            &title,
            Some(&bridge(NumberingBridgeSource::AnimeCommunity)),
            &super::numbering_bridge_from_orders_tests::orders(),
        )
        .await;

        assert_eq!(
            stored_source(&app, &title.id).await,
            Some(NumberingBridgeSource::TvdbDvd),
            "the pinned dvd order must be stored, not the community bridge"
        );
    }

    /// A bulk sweep carries the community bridge but no orders; for a pinned
    /// title that must not overwrite the TVDB row the pin reads.
    #[tokio::test]
    async fn a_bulk_hydration_keeps_a_pinned_tvdb_bridge_over_the_community_one() {
        let (app, user) = bootstrap();
        let mut title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Ferrous Delta Watch".into(),
                    facet: MediaFacet::Anime,
                    ..Default::default()
                },
            )
            .await
            .expect("create the anime title");
        app.services
            .catalog
            .shows
            .replace_anime_numbering_bridge(
                &title.id,
                Some(&bridge(NumberingBridgeSource::TvdbAlternate)),
            )
            .await
            .expect("store the derived bridge");
        title.options.release_numbering = Some(ReleaseNumbering::Alternate);

        app.replace_numbering_bridge_after_hydration(
            &title,
            Some(&bridge(NumberingBridgeSource::AnimeCommunity)),
            &[],
        )
        .await;

        assert_eq!(
            stored_source(&app, &title.id).await,
            Some(NumberingBridgeSource::TvdbAlternate)
        );
    }

    /// Changing the setting clears a bridge built for a different order at
    /// once, and keeps one the new setting still reads.
    #[tokio::test]
    async fn a_numbering_setting_change_clears_only_a_bridge_the_new_setting_does_not_read() {
        let (app, user) = bootstrap();
        let mut title = app
            .add_title(
                &user,
                NewTitle {
                    name: "Copper Weir Lights".into(),
                    facet: MediaFacet::Series,
                    ..Default::default()
                },
            )
            .await
            .expect("create the series title");
        app.services
            .catalog
            .shows
            .replace_anime_numbering_bridge(
                &title.id,
                Some(&bridge(NumberingBridgeSource::TvdbAlternate)),
            )
            .await
            .expect("store the derived bridge");

        title.options.release_numbering = Some(ReleaseNumbering::Alternate);
        app.reconcile_numbering_bridge_after_setting_change(&title, ReleaseNumbering::Auto)
            .await;
        assert_eq!(
            stored_source(&app, &title.id).await,
            Some(NumberingBridgeSource::TvdbAlternate),
            "an alternate pin still reads the alternate bridge"
        );

        title.options.release_numbering = Some(ReleaseNumbering::Dvd);
        app.reconcile_numbering_bridge_after_setting_change(&title, ReleaseNumbering::Auto)
            .await;
        assert_eq!(
            stored_source(&app, &title.id).await,
            None,
            "a dvd pin must not keep reading the alternate bridge"
        );
    }
}

/// The refusal for a layout that could not be written, logging the cause.
pub(crate) fn library_layout_not_written(title: &Title, error: &AppError) -> AppError {
    warn!(
        title_id = %title.id,
        error = %error,
        "failed to write the community library layout"
    );
    AppError::validation_refused(
        crate::LibraryReason::LayoutNotWritten,
        "the episode layout for this library numbering could not be written; the numbering and the files were left as they are",
    )
}
