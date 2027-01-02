/// Scheduler value hint for a hot acquisition target (recent air/release/add):
/// high value so the scope is processed promptly and keeps admitting
/// even while the account's API quota is under pressure. Equals the neutral
/// baseline, so hot work is never shed by the low-value pressure gate.
const BACKGROUND_HOT_TARGET_VALUE: f64 = 1.0;

/// Scheduler value hint for a cold acquisition target (long-tail / upgrades):
/// low value so the quota-pressure gate drains it first,
/// yielding shared account quota to RSS polls and hot acquisition. Above the
/// absolute `LOW_VALUE_BACKGROUND_THRESHOLD` floor, so a cold scope still
/// admits when quota is healthy — it only defers once quota tightens.
const BACKGROUND_COLD_TARGET_VALUE: f64 = 0.25;

/// How many indexer searches one title may issue in one background walk.
///
/// The walk's time budget alone cannot keep a walk light: several titles run
/// at once, and a long-running series with dozens of uncovered episodes keeps
/// its slot searching for as long as it has scopes left, one search per
/// scope, each fanned out across every indexer the scope still needs. This
/// bound caps what any one title spends per walk; a title that reaches it
/// stops at its next stage and the next walk resumes it from the first scope
/// it did not reach, so a large backlog is eaten a slice at a time.
///
/// The walk's time budget is the primary bound; this one is generous on
/// purpose. One hundred and twenty still walks a title missing a hundred
/// episodes in one pass (a series pack, its season packs and one search per
/// episode), which the walk has to manage once per walk interval, and leaves
/// room for an ordinary title many times over. Only a title missing more than
/// that is spread over several walks.
pub(crate) const BACKGROUND_TITLE_WALK_QUERY_BUDGET: usize = 120;

/// How far apart two instances' lifecycle evaluation passes can drift. Much
/// smaller than the eight-hour cadence on purpose: the jitter is there to keep
/// a fleet from sweeping in lockstep, not to postpone the first pass.
const LIFECYCLE_EVALUATION_JITTER_WINDOW: std::time::Duration =
    std::time::Duration::from_mins(30);

/// Same rationale again for the media-server signal sweep. The
/// jitter matters more here than for the local passes: every instance in a
/// fleet would otherwise hit the same Jellyfin server at the same moment.
const MEDIA_SERVER_SIGNAL_SYNC_JITTER_WINDOW: std::time::Duration =
    std::time::Duration::from_mins(30);

/// The list sweep's first run lands in this window after its startup delay,
/// so a fleet restarted together does not fetch the same provider at once.
const LIST_SYNC_JITTER_WINDOW: std::time::Duration = std::time::Duration::from_mins(5);

#[derive(Debug, Clone, Copy)]
struct BackgroundAcquisitionSettings {
    max_scopes_per_cycle: usize,
    walk_intensity: crate::acquisition::walk_intensity::AcquisitionWalkIntensity,
}

impl AppUseCase {
    async fn background_acquisition_settings(&self) -> AppResult<BackgroundAcquisitionSettings> {
        let max_scopes_per_cycle = self
            .read_setting_i64_value(
                crate::acquisition::convergence::ACQUISITION_LONG_TAIL_BACKFILL_MAX_SCOPES_PER_CYCLE_KEY,
                None,
            )
            .await?
            .filter(|value| *value > 0)
            .unwrap_or(
                crate::acquisition::convergence::DEFAULT_LONG_TAIL_BACKFILL_MAX_SCOPES_PER_CYCLE,
            ) as usize;
        Ok(BackgroundAcquisitionSettings {
            max_scopes_per_cycle,
            walk_intensity: self.acquisition_walk_intensity().await?,
        })
    }
}

async fn blocked_acquisition_facets_after_quiet_wait(app: &AppUseCase) -> Vec<MediaFacet> {
    let blocked_facets = app
        .runtime
        .library
        .library_scan_tracker
        .active_facets()
        .await;
    if blocked_facets.is_empty() {
        observe_scan_blocked_facets(app, &[]);
        return Vec::new();
    }

    metrics::counter!("scryer_background_acquisition_scan_owned_yields_total").increment(1);
    debug!(
        blocked_facets = ?active_scan_facet_labels(&blocked_facets),
        wait_secs = ACQUISITION_SCAN_QUIET_WAIT.as_secs(),
        "background acquisition: yielding while library scan owns active facet"
    );

    let _ = tokio::time::timeout(
        ACQUISITION_SCAN_QUIET_WAIT,
        app.runtime
            .library
            .library_scan_tracker
            .wait_for_active_facets_change(&blocked_facets),
    )
    .await;

    let blocked_facets = app
        .runtime
        .library
        .library_scan_tracker
        .active_facets()
        .await;

    for (facet, consecutive_cycles) in observe_scan_blocked_facets(app, &blocked_facets) {
        info!(
            facet = facet.as_str(),
            consecutive_cycles,
            "background acquisition: deferring due wanted items for actively scanning facet"
        );
    }

    blocked_facets
}

fn observe_scan_blocked_facets(app: &AppUseCase, blocked: &[MediaFacet]) -> Vec<(MediaFacet, u32)> {
    match app.runtime.acquisition.scan_blocked_facet_streaks.lock() {
        Ok(mut streaks) => streaks.observe(blocked),
        Err(poisoned) => poisoned.into_inner().observe(blocked),
    }
}

/// How many consecutive background cycles each facet has been deferred behind
/// an active library scan. A facet's count resets the first cycle it is free.
#[derive(Debug, Default)]
pub(crate) struct ScanBlockedFacetStreaks {
    streaks: HashMap<MediaFacet, u32>,
}

impl ScanBlockedFacetStreaks {
    /// Records one cycle's blocked facets and returns each with its streak,
    /// including this cycle. Facets absent from `blocked` are reset.
    pub(crate) fn observe(&mut self, blocked: &[MediaFacet]) -> Vec<(MediaFacet, u32)> {
        self.streaks.retain(|facet, _| blocked.contains(facet));
        let mut observed: Vec<(MediaFacet, u32)> = Vec::with_capacity(blocked.len());
        for facet in blocked {
            if observed.iter().any(|(seen, _)| seen == facet) {
                continue;
            }
            let streak = self.streaks.entry(facet.clone()).or_insert(0);
            *streak = streak.saturating_add(1);
            observed.push((facet.clone(), *streak));
        }
        observed
    }
}
/// Run one background acquisition cycle: recover failed downloads, derive the
/// missing-media target set, rotate the cursor, and process at most four titles
/// concurrently. Fingerprinted convergence coverage only decides which indexer
/// corpus searches may be skipped; it is not the activity being scheduled.
/// The floor under a deferred-work re-arm. A cooldown that has just expired
/// must not turn the poller into a busy loop.
const DEFERRED_RETRY_MIN_DELAY: std::time::Duration = std::time::Duration::from_secs(1);

/// What one convergence cycle did, for the poller and the summary line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct BackgroundAcquisitionCycleOutcome {
    pub titles_walked: usize,
    pub targets_derived: usize,
    /// Scopes the scheduler pre-skip declined because every uncovered indexer
    /// was cooling down or quota-spent. Only this half can re-arm the poller,
    /// and only when the snapshot named an instant the cooldown lifts at.
    pub deferred_scopes: usize,
    /// Titles this cycle stepped over because an interactive walk held them.
    ///
    /// Telemetry only: it deliberately does *not* re-arm the retry timer. An
    /// interactive walk over a large title runs for minutes, so a re-arm here
    /// would run a full convergence cycle every re-arm interval for the whole
    /// job — each one advancing the cold cursor and spending indexer evaluation
    /// budget. The job does not wake the poller when it releases the lock
    /// either (see [`run_interactive_title_acquisition_walk`]): the cursor
    /// comes back to the title on the next walk.
    pub skipped_locked_titles: usize,
    /// The soonest a cooling host is expected back, when the scheduler snapshot
    /// named one. An exhausted quota carries no instant at all, and an untimed
    /// deferral waits for the poller's own tick rather than guessing.
    pub retry_after: Option<std::time::Duration>,
    /// Whether the pass went on to walk, whatever pass it was started as: a
    /// failure-check pass walks when failure handling re-opened a scope. The
    /// walk cadence measures its idle gap from the end of any walk.
    pub walked: bool,
    /// Titles this walk stopped before their last scope, for the deadline or
    /// for their search budget. The next walk resumes each of them.
    pub titles_stopped_midway: usize,
    /// Indexer searches the walk issued across all of its titles.
    pub indexer_queries: usize,
    /// Why the walk stopped short of its selection, if it did.
    pub stop: Option<WalkStopReason>,
}

/// Why a background walk, or one title inside it, stopped before the end of
/// its work.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WalkStopReason {
    /// RSS was admitted; finish current queries and leave the remaining work.
    RssPriority,
    /// The walk's time budget ran out.
    Deadline,
    /// A title spent [`BACKGROUND_TITLE_WALK_QUERY_BUDGET`] searches.
    QueryBudget,
}

impl WalkStopReason {
    fn as_str(self) -> &'static str {
        match self {
            Self::RssPriority => "rss_priority",
            Self::Deadline => "deadline",
            Self::QueryBudget => "query_budget",
        }
    }

    /// The stop that describes a walk two stops happened in: running out of
    /// time ends the whole walk, a spent search budget only ends one title.
    fn combine(current: Option<Self>, next: Self) -> Option<Self> {
        match current {
            Some(Self::RssPriority) => Some(Self::RssPriority),
            Some(Self::Deadline) => Some(Self::Deadline),
            _ => Some(next),
        }
    }
}

impl BackgroundAcquisitionCycleOutcome {
    /// The delay before the poller runs another cycle for this one's deferred
    /// scopes, or `None` to wait for the next tick.
    ///
    /// A re-arm is only worth anything if it *beats* the tick, so it is offered
    /// only when the cycle deferred scopes, the snapshot named a recovery
    /// instant, and that instant falls inside `poll_interval`. The interval is
    /// therefore the natural bound — there is no separate cap — and
    /// [`DEFERRED_RETRY_MIN_DELAY`] is the floor that stops a just-lifted
    /// cooldown spinning the loop. An untimed deferral (an exhausted quota)
    /// waits for the tick.
    pub(crate) fn deferred_retry_delay(
        self,
        poll_interval: std::time::Duration,
    ) -> Option<std::time::Duration> {
        if self.deferred_scopes == 0 {
            return None;
        }
        self.retry_after
            .filter(|retry_after| *retry_after < poll_interval)
            .map(|retry_after| retry_after.max(DEFERRED_RETRY_MIN_DELAY))
    }
}

/// How long one walk may run. Once it has run that long the cycle starts no
/// further title, the titles in flight stop at their next stage, and the
/// rotation cursor is left on the first scope the walk did not reach.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum WalkBudget {
    /// No bound.
    #[cfg_attr(not(test), allow(dead_code))]
    Unbounded,
    /// A fixed length, whatever the intensity.
    #[cfg_attr(not(test), allow(dead_code))]
    Fixed(std::time::Duration),
    /// The poller's walk: the intensity's share of wall time, given the rest
    /// the cadence takes after every walk.
    Share { rest: std::time::Duration },
}

impl WalkBudget {
    fn slice(
        self,
        intensity: crate::acquisition::walk_intensity::AcquisitionWalkIntensity,
    ) -> Option<std::time::Duration> {
        match self {
            Self::Unbounded => None,
            Self::Fixed(budget) => Some(budget),
            Self::Share { rest } => Some(intensity.walk_slice(rest)),
        }
    }
}

/// When each lane of one walk has to stop.
///
/// Hot scopes are walked first and may use the slice up to the cold tail's
/// reserve; the cold long tail then gets at most
/// [`COLD_SUB_SLICE_PERCENT`](crate::acquisition::walk_intensity::COLD_SUB_SLICE_PERCENT)
/// of the slice, counted from its first title, and never past the slice's end.
/// A walk with no cold targets gives the hot lane the whole slice.
#[derive(Debug)]
struct WalkDeadlines {
    end: Option<tokio::time::Instant>,
    hot: Option<tokio::time::Instant>,
    cold_sub_slice: Option<std::time::Duration>,
    cold: std::sync::OnceLock<Option<tokio::time::Instant>>,
}

impl WalkDeadlines {
    fn new(
        started: tokio::time::Instant,
        slice: Option<std::time::Duration>,
        has_cold_targets: bool,
    ) -> Self {
        let cold_sub_slice = slice
            .map(|slice| slice * crate::acquisition::walk_intensity::COLD_SUB_SLICE_PERCENT / 100);
        let end = slice.map(|slice| started + slice);
        let hot = match (end, cold_sub_slice) {
            (Some(end), Some(reserve)) if has_cold_targets => Some(end - reserve),
            _ => end,
        };
        Self {
            end,
            hot,
            cold_sub_slice,
            cold: std::sync::OnceLock::new(),
        }
    }

    #[cfg(test)]
    fn unbounded() -> Self {
        Self::new(tokio::time::Instant::now(), None, false)
    }

    /// The deadline a title in `hot`'s lane walks under. The cold lane's
    /// clock starts with the first cold title that asks.
    fn for_lane(&self, hot: bool) -> Option<tokio::time::Instant> {
        if hot {
            return self.hot;
        }
        *self
            .cold
            .get_or_init(|| match (self.end, self.cold_sub_slice) {
                (Some(end), Some(sub_slice)) => {
                    Some(end.min(tokio::time::Instant::now() + sub_slice))
                }
                _ => None,
            })
    }

    /// Whether `hot`'s lane has run out of time, without starting the cold
    /// lane's clock.
    fn lane_passed(&self, hot: bool) -> bool {
        if hot {
            return deadline_passed(self.hot);
        }
        match self.cold.get() {
            Some(cold) => deadline_passed(*cold),
            None => deadline_passed(self.end),
        }
    }
}

async fn run_background_acquisition_cycle(
    app: &AppUseCase,
    pass: BackgroundAcquisitionPass,
    budget: WalkBudget,
) -> BackgroundAcquisitionCycleOutcome {
    let started = tokio::time::Instant::now();
    let blocked_facets = blocked_acquisition_facets_after_quiet_wait(app).await;
    run_background_acquisition_cycle_with_blocked_facets(
        app,
        &blocked_facets,
        pass,
        started,
        budget,
    )
    .await
}

pub(crate) async fn run_background_acquisition_cycle_with_blocked_facets(
    app: &AppUseCase,
    blocked_facets: &[MediaFacet],
    pass: BackgroundAcquisitionPass,
    started: tokio::time::Instant,
    budget: WalkBudget,
) -> BackgroundAcquisitionCycleOutcome {
    let cycle_started = std::time::Instant::now();
    prune_standby_candidates(app).await;

    // Failed downloads first: each failure blocklists its release and re-opens
    // its scope under the existing coverage, so this cycle's derivation already
    // sees it — and the scope's saved search results are tried below before
    // any indexer is queried.
    let dl_snapshot = DownloadClientSnapshot::fetch(app).await;
    check_grabbed_for_failures(app, &dl_snapshot).await;
    // Grabs no client ever confirmed are the other half of failure handling:
    // released, they re-open their scope for this same pass.
    release_unconfirmed_grab_intents(app).await;
    // Between walks the tick stops here, unless failure handling (this pass's
    // or the download lifecycle's since the last walk) re-opened a scope: that
    // scope's saved results are tried now, as they were before the walk had
    // its own cadence. The walk never runs on its own: it always follows a
    // fetch and failure check in the same pass, so it decides on a snapshot
    // exactly as fresh as it did before the split.
    // A pass inside the walk cadence's idle gap leaves a re-opened scope for
    // the first walk after it rather than walking now.
    if pass == BackgroundAcquisitionPass::FailureCheckWalkHeld {
        return BackgroundAcquisitionCycleOutcome::default();
    }
    let Some(rss_yield) = app.runtime.acquisition.walk_priority.begin_background() else {
        return BackgroundAcquisitionCycleOutcome::default();
    };
    let scope_reopened = app
        .runtime
        .acquisition
        .scope_reopened_since_walk
        .swap(false, std::sync::atomic::Ordering::SeqCst);
    if pass == BackgroundAcquisitionPass::FailureCheckOnly && !scope_reopened {
        return BackgroundAcquisitionCycleOutcome::default();
    }

    let now = Utc::now();
    let settings = match app.background_acquisition_settings().await {
        Ok(settings) => settings,
        Err(err) => {
            warn!(error = %err, "failed to load background acquisition settings, skipping cycle");
            return BackgroundAcquisitionCycleOutcome::default();
        }
    };

    // Derivation is the expensive half of this cycle: the missing-scope
    // anti-join walks every monitored episode in the catalog, and at library
    // scale that is a multi-second read on every tick — taken here while a
    // library scan is writing. Nothing downstream can act on a target without
    // a download client, so the gate that would have thrown the whole set away
    // runs before the set is built.
    if !has_enabled_download_clients(app).await {
        debug!("background acquisition: no enabled download clients configured, skipping cycle");
        metrics::counter!(
            "scryer_background_acquisition_cycles_total",
            "outcome" => "no_clients",
        )
        .increment(1);
        return BackgroundAcquisitionCycleOutcome::default();
    }

    let walk_cpu_started = crate::acquisition::walk_metrics::process_cpu_seconds();
    let targets_timer = crate::acquisition::walk_metrics::SectionTimer::start(
        crate::acquisition::walk_metrics::WalkSection::Targets,
    );
    // The set is held between walks and patched on change; a walk with
    // nothing changed since the last one reads nothing to obtain it.
    // A facet turned off for the instance is frozen: its titles stay in the
    // catalog but no search runs for them. A failed read freezes nothing.
    let mut walk_blocked_facets = blocked_facets.to_vec();
    for facet in app.disabled_facets().await.unwrap_or_default() {
        if !walk_blocked_facets.contains(&facet) {
            walk_blocked_facets.push(facet);
        }
    }
    let services = &app.runtime.jobs.service_tracker;
    let walk_targets = match app.walk_targets(&now, &walk_blocked_facets).await {
        Ok(targets) => targets,
        Err(err) => {
            warn!(error = %err, "failed to derive acquisition targets");
            services.failing(ServiceKey::WantedWalk, &err.to_string(), None);
            return BackgroundAcquisitionCycleOutcome::default();
        }
    };
    let targets = walk_targets.as_slice();
    drop(targets_timer);
    if targets.is_empty() {
        services.idle(ServiceKey::WantedWalk, None);
        return BackgroundAcquisitionCycleOutcome::default();
    }

    // A large backlog turns `normal` quiet; the walk reads its slice, its
    // concurrency and its cold page depth from what it actually runs at.
    let intensity = settings.walk_intensity.effective(targets.len());
    app.runtime
        .acquisition
        .walk_intensity
        .store(intensity.to_index(), std::sync::atomic::Ordering::Relaxed);
    let deadlines = WalkDeadlines::new(
        started,
        budget.slice(intensity),
        targets.iter().any(|target| !target.is_hot),
    );
    let deadline = deadlines.end;

    let hot_resume = app.background_acquisition_hot_resume_position().await;
    let resume = app.background_acquisition_resume_position().await;
    let max_scopes = settings.max_scopes_per_cycle.max(1);
    let scan_limit = max_scopes.saturating_mul(intensity.scan_top_up_factor());

    // Scheduler availability, resolved once per cycle for the pre-skip.
    let availability = app.scheduler_availability().await;
    let indexer_hosts = app.indexer_scheduler_destination_keys().await;

    let cycle = Arc::new(BackgroundAcquisitionCycleCoordinator::default());

    // The batch is what the cycle may *spend*. A title whose walk spent
    // nothing gives its scopes back, and the cycle selects that many more from
    // where the cursors stopped, so scopes with nothing to do cannot use up the
    // batch ahead of scopes that have. The walk is the only judge of whether a
    // scope had anything to do.
    let carried_scope_keys = std::mem::take(
        &mut *app
            .runtime
            .acquisition
            .interrupted_walk_scope_keys
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    let mut walked = targets
        .iter()
        .enumerate()
        .filter(|(_, target)| carried_scope_keys.contains(&target.scope_key))
        .map(|(index, _)| index)
        .collect::<HashSet<_>>();
    let mut hot_cursor = hot_resume;
    let mut cursor = resume;
    let mut budget = max_scopes;
    let mut titles_walked = 0usize;
    let mut skipped_locked_titles = 0usize;
    let mut titles_stopped_midway = 0usize;
    let mut indexer_queries = 0usize;
    let mut stop: Option<WalkStopReason> = None;
    // The walk's run, recorded once a title of the walk has searched. A walk
    // that searches nothing records no run. Its cancel stops the walk where
    // an RSS sync would.
    let mut walk_run = WantedWalkRun::new(rss_yield.clone());
    let mut walk_working = false;
    while budget > 0 {
        if rss_yield.is_cancelled() {
            if titles_walked == 0 {
                app.runtime
                    .acquisition
                    .interrupted_walk_scope_keys
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .extend(carried_scope_keys);
            }
            stop = WalkStopReason::combine(stop, WalkStopReason::RssPriority);
            break;
        }
        if titles_walked > 0 && deadline_passed(deadline) {
            stop = WalkStopReason::combine(stop, WalkStopReason::Deadline);
            break;
        }
        let selection_timer = crate::acquisition::walk_metrics::SectionTimer::start(
            crate::acquisition::walk_metrics::WalkSection::BatchSelection,
        );
        let selection = crate::acquisition::targets::select_background_acquisition_batch(
            targets,
            hot_cursor.as_deref(),
            cursor.as_deref(),
            budget.min(scan_limit.saturating_sub(walked.len())),
            &walked,
        );
        app.store_background_acquisition_hot_resume_position(
            hot_cursor.as_deref(),
            selection.hot_resume_after.as_deref(),
        )
        .await;
        app.store_background_acquisition_resume_position(
            cursor.as_deref(),
            selection.resume_after.as_deref(),
        )
        .await;
        drop(selection_timer);
        let (hot_cursor_before, cursor_before) = (hot_cursor.take(), cursor.take());
        hot_cursor = selection.hot_resume_after;
        cursor = selection.resume_after;
        if selection.indices.is_empty() {
            break;
        }
        if !walk_working {
            // Working from the first selection; the run comes with a search.
            walk_working = true;
            services.working(ServiceKey::WantedWalk, None);
        }
        walked.extend(selection.indices.iter().copied());

        debug!(
            target_count = targets.len(),
            selected_count = selection.indices.len(),
            walked_count = walked.len(),
            "background acquisition cycle: evaluating missing scopes"
        );
        let Some(round) = walk_selected_scopes(
            app,
            targets,
            &selection.indices,
            &now,
            &availability,
            &indexer_hosts,
            &cycle,
            &dl_snapshot,
            &deadlines,
            intensity.title_concurrency(),
            titles_walked,
            &rss_yield,
            &mut walk_run,
        )
        .await
        else {
            break;
        };
        titles_walked += round.titles_walked;
        skipped_locked_titles += round.skipped_locked_titles;
        titles_stopped_midway += round.titles_stopped_midway;
        indexer_queries += round.indexer_queries;
        if let Some(run) = walk_run.handle.as_mut() {
            run.show_progress(JobRunProgress {
                done: Some(titles_walked as i64),
                unit: Some(JobProgressUnit::Titles),
                ..JobRunProgress::default()
            })
            .await;
        }
        if !round.undispatched.is_empty() {
            // The cursors already moved past this whole selection; put them
            // back on the first scope the walk did not reach so the next cycle
            // continues from there instead of skipping it for a full rotation.
            // A title stopped mid-way leaves its remaining scopes here too, so
            // the next cycle resumes it at its first unwalked scope.
            let rewound_hot = rewound_lane_cursor(
                targets,
                &selection.indices,
                &round.undispatched,
                true,
                hot_cursor_before.as_deref(),
                hot_cursor.as_deref(),
            );
            let rewound_cold = rewound_lane_cursor(
                targets,
                &selection.indices,
                &round.undispatched,
                false,
                cursor_before.as_deref(),
                cursor.as_deref(),
            );
            app.store_background_acquisition_hot_resume_position(
                hot_cursor.as_deref(),
                rewound_hot.as_deref(),
            )
            .await;
            app.store_background_acquisition_resume_position(
                cursor.as_deref(),
                rewound_cold.as_deref(),
            )
            .await;
            let mut carried = carried_scope_keys;
            carried.extend(
                selection
                    .indices
                    .iter()
                    .filter(|index| !round.undispatched.contains(index))
                    .map(|index| targets[*index].scope_key.clone()),
            );
            *app.runtime
                .acquisition
                .interrupted_walk_scope_keys
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner) = carried;
            stop = WalkStopReason::combine(stop, round.stop.unwrap_or(WalkStopReason::Deadline));
            break;
        }
        // Indexers that are cooling down or out of quota defer every scope
        // that needs them; selecting more scopes would only defer those too.
        if cycle.deferred_scopes() > 0 {
            break;
        }
        budget = round.unspent_scopes;
    }

    let deferred_scopes = cycle.deferred_scopes();
    let outcome = BackgroundAcquisitionCycleOutcome {
        titles_walked,
        targets_derived: targets.len(),
        deferred_scopes,
        skipped_locked_titles,
        retry_after: (deferred_scopes > 0)
            .then(|| availability.earliest_recovery_in(&now))
            .flatten(),
        walked: true,
        titles_stopped_midway,
        indexer_queries,
        stop,
    };
    end_wanted_walk_run(app, walk_run.handle, titles_walked, indexer_queries).await;
    metrics::histogram!(crate::acquisition::walk_metrics::WALK_SECONDS)
        .record(cycle_started.elapsed().as_secs_f64());
    if let (Some(started), Some(ended)) = (
        walk_cpu_started,
        crate::acquisition::walk_metrics::process_cpu_seconds(),
    ) {
        metrics::histogram!(crate::acquisition::walk_metrics::WALK_PROCESS_CPU_SECONDS)
            .record((ended - started).max(0.0));
    }
    // One INFO line per walk, worded for why it ended.
    let stop_reason = stop.map_or("none", WalkStopReason::as_str);
    let elapsed_secs = cycle_started.elapsed().as_secs();
    match stop {
        Some(WalkStopReason::RssPriority) => debug!(
            titles_walked,
            indexer_queries, "background acquisition cycle yielded to RSS"
        ),
        Some(WalkStopReason::Deadline) => info!(
            titles_walked,
            titles_stopped_midway,
            indexer_queries,
            elapsed_secs,
            stop_reason,
            intensity = intensity.as_str(),
            "background acquisition walk reached its time budget; the next cycle continues from its cursor"
        ),
        Some(WalkStopReason::QueryBudget) => info!(
            titles_walked,
            titles_stopped_midway,
            indexer_queries,
            elapsed_secs,
            stop_reason,
            "background acquisition walk stopped a title at its search budget; the next cycle continues from its cursor"
        ),
        None => info!(
            titles_walked,
            titles_stopped_midway,
            indexer_queries,
            elapsed_secs,
            stop_reason,
            intensity = intensity.as_str(),
            "background acquisition walk finished its selection"
        ),
    }
    // One line per cycle, above the per-title summaries.
    tracing::debug!(
        titles_walked = outcome.titles_walked,
        targets_derived = outcome.targets_derived,
        target_source = walk_targets.read.as_str(),
        intensity = intensity.as_str(),
        selected_scopes = walked.len(),
        deferred_scopes = outcome.deferred_scopes,
        skipped_locked_titles = outcome.skipped_locked_titles,
        elapsed_ms = cycle_started.elapsed().as_millis() as u64,
        "background acquisition cycle complete"
    );
    outcome
}

/// The wanted walk's run, started by the walk's first search.
struct WantedWalkRun {
    cancellation: tokio_util::sync::CancellationToken,
    /// Set once the walk searched, whether or not the run could be recorded.
    started: bool,
    handle: Option<JobRunHandle>,
}

impl WantedWalkRun {
    fn new(cancellation: tokio_util::sync::CancellationToken) -> Self {
        Self {
            cancellation,
            started: false,
            handle: None,
        }
    }

    /// A title of the walk issued searches: record the walk's run, once.
    async fn searched(&mut self, app: &AppUseCase) {
        if self.started {
            return;
        }
        self.started = true;
        self.handle = crate::jobs::services::start_service_run(
            app,
            ServiceKey::WantedWalk,
            JobKey::WantedWalk,
            JobTriggerSource::SystemInternal,
            Some(self.cancellation.clone()),
        )
        .await;
    }
}

/// End the walk's run, if it had one, and leave the service idle. A walk
/// whose cancel was asked for ends cancelled; one that yielded to an RSS sync
/// ends completed, as the next walk continues from its cursor.
async fn end_wanted_walk_run(
    app: &AppUseCase,
    run: Option<JobRunHandle>,
    titles_walked: usize,
    indexer_queries: usize,
) {
    let services = &app.runtime.jobs.service_tracker;
    let Some(run) = run else {
        services.idle(ServiceKey::WantedWalk, None);
        return;
    };
    let summary_text = Some(format!(
        "walked {titles_walked} titles with {indexer_queries} searches"
    ));
    let outcome = if run.is_cancel_requested() {
        JobRunOutcome::Cancelled {
            summary_text,
            summary_json: None,
        }
    } else {
        JobRunOutcome::Finished {
            summary_text,
            summary_json: None,
            library_scan_progress: None,
            status: None,
        }
    };
    crate::jobs::services::finish_service_run(Some(run), outcome).await;
    services.finished(ServiceKey::WantedWalk, None);
}

/// What walking one selection of scopes did.
#[derive(Default)]
struct SelectedScopesWalk {
    titles_walked: usize,
    skipped_locked_titles: usize,
    /// Selected scopes whose title's walk spent nothing (see
    /// [`TitleWalkStats::spent_nothing`]). A title the walk could not run for
    /// — held by an interactive walk, or failed — gives none back.
    unspent_scopes: usize,
    /// Selected scopes the walk did not reach: their title was never started
    /// because the cycle ran out of time first, or their title stopped before
    /// them (see [`TitleWalkStats::unwalked_target_indices`]).
    undispatched: HashSet<usize>,
    /// Titles that stopped before their last scope.
    titles_stopped_midway: usize,
    /// Indexer searches the selection's titles issued.
    indexer_queries: usize,
    /// Why the selection was cut short, if it was.
    stop: Option<WalkStopReason>,
}

fn deadline_passed(deadline: Option<tokio::time::Instant>) -> bool {
    deadline.is_some_and(|deadline| tokio::time::Instant::now() >= deadline)
}

/// A lane's rotation cursor after a walk stopped early: back where the
/// selection started (`before`) when the walk left any of that lane's selected
/// scopes unstarted, otherwise where the selection left it (`after`). The
/// scopes the walk did reach are carried to the next cycle as already walked,
/// so it continues with the rest rather than repeating them.
fn rewound_lane_cursor(
    targets: &[crate::acquisition::targets::AcquisitionTarget],
    selected: &[usize],
    undispatched: &HashSet<usize>,
    hot: bool,
    before: Option<&str>,
    after: Option<&str>,
) -> Option<String> {
    if selected
        .iter()
        .any(|index| targets[*index].is_hot == hot && undispatched.contains(index))
    {
        before.map(str::to_string)
    } else {
        after.map(str::to_string)
    }
}

/// Walk the selected scopes, at most `title_limit` titles at a time, each
/// under its lane's deadline. `None` when the selected titles could not be
/// loaded.
#[expect(
    clippy::too_many_arguments,
    reason = "the dispatch carries the cycle-wide acquisition inputs"
)]
async fn walk_selected_scopes(
    app: &AppUseCase,
    targets: &[crate::acquisition::targets::AcquisitionTarget],
    indices: &[usize],
    now: &DateTime<Utc>,
    availability: &crate::acquisition::convergence::SchedulerAvailability,
    indexer_hosts: &HashMap<String, String>,
    cycle: &Arc<BackgroundAcquisitionCycleCoordinator>,
    dl_snapshot: &DownloadClientSnapshot,
    deadlines: &WalkDeadlines,
    title_limit: usize,
    titles_walked_before: usize,
    rss_yield: &tokio_util::sync::CancellationToken,
    walk_run: &mut WantedWalkRun,
) -> Option<SelectedScopesWalk> {
    let title_limit = title_limit.max(1);
    // Count selected episode scopes per (title, quality profile, season). Season pack
    // search is only worthwhile when >= 2 episodes from the same season are in
    // this cycle — mirroring Sonarr's "count > 1 missing" rule before issuing a
    // SeasonSearchCriteria.
    let mut season_due_counts: std::collections::HashMap<(String, u32), usize> =
        std::collections::HashMap::new();
    for index in indices {
        let target = &targets[*index];
        if target.media_type == "episode"
            && let Some(sn) = target.season_number.as_deref()
            && let Ok(n) = sn.parse::<u32>()
            && n > 0
        {
            *season_due_counts
                .entry((profile_title_key(&target.title_id, &target.profile_slot), n))
                .or_insert(0) += 1;
        }
    }

    let mut ready_titles = build_background_acquisition_title_work(targets, indices, None);
    let title_ids = ready_titles
        .iter()
        .map(|work| work.title_id.clone())
        .collect::<Vec<_>>();
    let titles_by_id = match app.services.catalog.titles.get_by_ids(&title_ids).await {
        Ok(titles) => titles
            .into_iter()
            .map(|title| (title.id.clone(), title))
            .collect::<HashMap<_, _>>(),
        Err(error) => {
            warn!(error = %error, "background acquisition: failed to load selected titles");
            return None;
        }
    };
    // The quality profiles of every title this cycle walks for an added
    // profile, read in one batch rather than once per title.
    let added_profile_title_ids = ready_titles
        .iter()
        .filter(|work| {
            work.ready
                .iter()
                .any(|item| !targets[item.target_index].profile_slot.is_main())
        })
        .map(|work| work.title_id.clone())
        .collect::<Vec<_>>();
    let mut profile_slots_by_title = if added_profile_title_ids.is_empty() {
        HashMap::new()
    } else {
        app.services
            .library
            .quality_profile_slots
            .effective_profile_slots_for_titles(&added_profile_title_ids)
            .await
            .unwrap_or_else(|error| {
                warn!(
                    error = %error,
                    "background acquisition: failed to read added quality profiles"
                );
                HashMap::new()
            })
    };
    let mut in_flight = FuturesUnordered::new();
    // Walks that ended while a write of this loop was awaited.
    let mut finished = VecDeque::new();
    let mut round = SelectedScopesWalk::default();
    let season_due_counts = &season_due_counts;

    debug!(
        selected_count = indices.len(),
        title_count = ready_titles.len(),
        title_limit,
        "background acquisition cycle: dispatching title work"
    );

    let title_is_hot = |work: &BackgroundAcquisitionTitleWork| {
        work.ready.iter().any(|work| {
            targets
                .get(work.target_index)
                .is_some_and(|target| target.is_hot)
        })
    };
    let mut dispatched = 0usize;
    let mut out_of_time = false;
    // Titles whose lane ran out of time while the other lane still had some;
    // they go back on the cursor with the titles never reached.
    let mut lane_expired = VecDeque::new();
    loop {
        while in_flight.len() < title_limit {
            // The budget is checked here between titles, and again inside each
            // title between its stages. A cycle always walks at least one
            // title so it cannot stall.
            let walked_any = titles_walked_before + dispatched > 0;
            if walked_any && deadline_passed(deadlines.end) {
                out_of_time = true;
            }
            if out_of_time || rss_yield.is_cancelled() {
                break;
            }
            let Some(title_work) = ready_titles.pop_front() else {
                break;
            };
            let hot = title_is_hot(&title_work);
            if walked_any && deadlines.lane_passed(hot) {
                lane_expired.push_back(title_work);
                continue;
            }
            let deadline = deadlines.for_lane(hot);
            let Some(title) = titles_by_id.get(&title_work.title_id).cloned() else {
                warn!(
                    title_id = title_work.title_id.as_str(),
                    "background acquisition target references missing title"
                );
                continue;
            };
            // A title an operator's interactive walk holds is skipped, not
            // waited on: the cycle has other titles to get through and the
            // cursor comes back to this one on the next walk. The skip is
            // counted for telemetry but does not re-arm the retry timer, and
            // the job does not wake the poller when it releases the lock: a
            // cycle that followed an operator's season or episode search would
            // walk the whole title straight after it, and the operator asked
            // for one season. The reverse holds too: an operator's walk that
            // arrives while this cycle holds the title cancels `yield_token`,
            // and the walk hands the title over at its next stage.
            let Some((walk_guard, yield_token)) = app
                .runtime
                .acquisition
                .title_walk_locks
                .try_acquire_background(&title_work.title_id)
                .await
            else {
                round.skipped_locked_titles += 1;
                debug!(
                    title_id = title_work.title_id.as_str(),
                    "background acquisition: an interactive walk holds this title, skipping"
                );
                continue;
            };
            if rss_yield.is_cancelled() {
                ready_titles.push_front(title_work);
                break;
            }
            let cycle = Arc::clone(cycle);
            let scope_count = title_work
                .ready
                .iter()
                .filter(|work| matches!(work.kind, BackgroundAcquisitionWorkKind::Scope))
                .count();
            debug!(
                title_id = title_work.title_id.as_str(),
                queued_titles = ready_titles.len(),
                active_titles = in_flight.len() + 1,
                "background acquisition title work started"
            );
            dispatched += 1;
            let profile_slots = profile_slots_by_title.remove(&title_work.title_id);
            in_flight.push(async move {
                let _walk_guard = walk_guard;
                let title_id = title_work.title_id.clone();
                let result = process_background_acquisition_title(
                    app,
                    title,
                    title_work,
                    targets,
                    now,
                    availability,
                    indexer_hosts,
                    &cycle,
                    season_due_counts,
                    dl_snapshot,
                    TitleWalkOptions {
                        rss_yield: Some(rss_yield.clone()),
                        profile_slots,
                        ..TitleWalkOptions::background(yield_token.clone(), deadline)
                    },
                    |_, _| {},
                )
                .await;
                (title_id, scope_count, result, yield_token.is_cancelled())
            });
        }

        let next = match finished.pop_front() {
            Some(next) => Some(next),
            None => in_flight.next().await,
        };
        let Some((title_id, scope_count, result, yielded)) = next else {
            break;
        };
        round.titles_walked += 1;
        if let Ok(stats) = &result {
            round.indexer_queries += stats.queries;
            if stats.queries > 0 {
                // Starting the run is a write; the other walks in flight
                // may hold the writer gate, so they stay polled meanwhile.
                crate::helpers::while_polling_all(
                    walk_run.searched(app),
                    &mut in_flight,
                    &mut finished,
                )
                .await;
            }
        }
        if yielded {
            // The operator's walk now owns the title; whatever this walk left
            // undone is neither a failure nor unspent work to top the batch up
            // with. The job wakes the poller when it lets go, and the cursor
            // finds the title again.
            debug!(
                title_id = title_id.as_str(),
                "background acquisition: yielded the title to an interactive walk"
            );
            metrics::counter!("scryer_background_acquisition_title_work_total", "outcome" => "yielded")
                .increment(1);
            continue;
        }
        if let Ok(stats) = &result
            && let Some(title_stop) = stats.stopped
        {
            // The title walked part of its selection; the rest goes back on
            // the cursor with the titles the cycle never started.
            debug!(
                title_id = title_id.as_str(),
                stop_reason = title_stop.as_str(),
                queries = stats.queries,
                unwalked_scopes = stats.unwalked_target_indices.len(),
                "background acquisition: title stopped before its last scope"
            );
            round.titles_stopped_midway += 1;
            round.stop = WalkStopReason::combine(round.stop, title_stop);
            round
                .undispatched
                .extend(stats.unwalked_target_indices.iter().copied());
        } else if result.as_ref().is_ok_and(TitleWalkStats::spent_nothing) {
            round.unspent_scopes += scope_count;
        }
        if let Err(err) = result {
            warn!(
                title_id = title_id.as_str(),
                error = %err,
                "failed to process background acquisition title"
            );
            metrics::counter!("scryer_background_acquisition_title_work_total", "outcome" => "failed")
                .increment(1);
        } else {
            metrics::counter!("scryer_background_acquisition_title_work_total", "outcome" => "completed")
                .increment(1);
        }
    }

    ready_titles.extend(lane_expired);
    if !ready_titles.is_empty() {
        let unreached = ready_titles
            .iter()
            .map(|work| work.title_id.as_str())
            .collect::<HashSet<_>>();
        round.undispatched.extend(
            indices
                .iter()
                .copied()
                .filter(|index| unreached.contains(targets[*index].title_id.as_str())),
        );
        round.stop = WalkStopReason::combine(
            round.stop,
            if rss_yield.is_cancelled() {
                WalkStopReason::RssPriority
            } else {
                WalkStopReason::Deadline
            },
        );
    }
    Some(round)
}

/// Submissions whose deferral was already logged at info. A submission
/// defers every scope it covers on every walk until its state is known, so
/// only the first deferral is worth an info line. Bounded: the set starts
/// over once it holds this many.
const LOGGED_DEFERRALS_CAP: usize = 4_096;
static LOGGED_DEFERRALS: std::sync::LazyLock<
    std::sync::Mutex<HashSet<scryer_domain::download_identity::DownloadId>>,
> = std::sync::LazyLock::new(Default::default);

fn first_deferral_of(download_id: scryer_domain::download_identity::DownloadId) -> bool {
    let mut logged = LOGGED_DEFERRALS
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    if logged.len() >= LOGGED_DEFERRALS_CAP && !logged.contains(&download_id) {
        logged.clear();
    }
    logged.insert(download_id)
}

/// Whether an in-flight submission should stop this scope being searched again.
///
/// `scope_is_occupied` says whether a primary file already sits in the scope. It
/// separates the two cases the last clause cares about: a completed download for
/// an *empty* scope is still on its way to becoming a file, so searching again
/// would duplicate it; a completed download for an *occupied* scope has already
/// resolved one way or the other, and an upgrade search may proceed.
///
/// This used to read `wanted_items.current_score.is_none()` — a score standing in
/// for "has anything landed here", which is the only honest thing that column
/// ever said, and only in one of its five states.
fn submission_blocks_search_for_wanted_item(
    submission: &DownloadSubmission,
    item: &AcquisitionScopeState,
    episode_collection_id: Option<&str>,
    dl_snapshot: &DownloadClientSnapshot,
    tracked_state: Option<scryer_domain::TrackedDownloadState>,
    scope_is_occupied: bool,
) -> bool {
    // A download for another of the title's quality profiles never holds
    // this profile's scope.
    if submission.profile_slot != item.profile_slot
        || !submission_blocks_wanted_item(submission, item, episode_collection_id)
    {
        return false;
    }

    if matches!(
        tracked_state,
        Some(
            scryer_domain::TrackedDownloadState::Failed
                | scryer_domain::TrackedDownloadState::Missing
        )
    ) {
        return false;
    }

    // **A failure the handler has not processed yet.** The scope is about to be
    // reopened or blocklisted by `handle_failed_downloads`; searching it now
    // races that, and the release it would find is very likely the one that just
    // failed. Sonarr excludes `FailedPending` from `QueueSpecification` for the
    // same reason — it wants the failure resolved first, not the scope frozen.
    if tracked_state
        .is_some_and(|state| matches!(state, scryer_domain::TrackedDownloadState::FailedPending))
    {
        return true;
    }

    // An unobservable queue reads as "possibly active" everywhere else too
    // (`DownloadClientSnapshot::is_active`); with no way to build honest queued
    // pseudo-incumbents, the old whole-scope skip is the safe answer.
    //
    // A settled import that has not yet reached the catalog only holds the
    // scope while the client is unreadable: during an outage the entry may
    // still be there and must not be replaced. Once the client answers and the
    // entry is simply gone, the import is history and the scope is free.
    let client_unreadable = dl_snapshot.client_unreadable(submission.download_client_id.as_deref());
    if (client_unreadable
        || (!submission_is_active(submission, dl_snapshot)
            && !submission_is_completed(submission, dl_snapshot)))
        && (!tracked_state.is_some_and(|state| state.is_import_settled())
            || (client_unreadable
                && !scope_is_occupied
                && tracked_state.is_some_and(|state| state.counts_as_imported())))
    {
        if first_deferral_of(submission.download_id) {
            tracing::info!(
                client_id = ?submission.download_client_id,
                download_id = %submission.download_id,
                title_id = %item.title_id,
                "client state unknown; acquisition deferred"
            );
        } else {
            tracing::debug!(
                client_id = ?submission.download_client_id,
                download_id = %submission.download_id,
                title_id = %item.title_id,
                "client state unknown; acquisition deferred"
            );
        }
        return true;
    }

    // An initial acquisition already claiming an empty scope must finish (or
    // fail authoritatively) before another corpus search is admitted. This is
    // especially important for a season/title pack: its submission covers the
    // child episodes across later scheduler cycles, after the cycle-local pack
    // proposal is gone. Occupied scopes retain queued-pseudo-incumbent behavior
    // so genuine upgrade searches can still compare against an in-flight grab.
    //
    // One escape: a claim still `Downloading` past the staleness bound is a
    // stalled swarm, not a claim — a dead torrent never fails on its own, and
    // without this the scope would freeze until an operator noticed. The scope
    // re-enters the D18 comparison (Sonarr's `QueueSpecification` shape), so
    // only a strictly better release is grabbed beside the stall.
    let tracked_submission_is_live = tracked_state.is_some_and(|state| {
        matches!(
            state,
            scryer_domain::TrackedDownloadState::Downloading
                | scryer_domain::TrackedDownloadState::ImportPending
                | scryer_domain::TrackedDownloadState::Importing
                | scryer_domain::TrackedDownloadState::ImportBlocked
        )
    });
    if !scope_is_occupied
        && !dl_snapshot.active_downloading_is_stale(
            submission.download_client_id.as_deref(),
            &submission.download_client_item_id,
        )
        && (tracked_submission_is_live || submission_is_active(submission, dl_snapshot))
    {
        return true;
    }

    // A completed download for a scope with nothing in it is on its way to
    // becoming that file. Searching again would fetch the same episode twice,
    // and there is nothing queued left to compare against — it has left the
    // queue. For an *occupied* scope the download has already resolved one way
    // or the other and an upgrade search may proceed.
    submission_is_completed(submission, dl_snapshot) && !scope_is_occupied
}

impl AppUseCase {
    /// Indexer pages one background search reads per pass, from its lane's
    /// value hint: a hot scope reads the full depth, a cold one the depth of
    /// the intensity the walk runs at.
    pub(crate) fn background_pages_per_pass(&self, background_value: f64) -> u32 {
        if background_value >= BACKGROUND_HOT_TARGET_VALUE {
            crate::acquisition::walk_intensity::HOT_PAGES_PER_PASS
        } else {
            self.current_walk_intensity().cold_pages_per_pass().max(1)
        }
    }

    /// Search results one background search scores, from its lane's value
    /// hint: a hot scope scores everything it found, a cold one at most the
    /// cap of the intensity the walk runs at.
    pub(crate) fn background_evaluation_cap(&self, background_value: f64) -> Option<usize> {
        (background_value < BACKGROUND_HOT_TARGET_VALUE)
            .then(|| self.current_walk_intensity().evaluated_results_per_search())
    }

    fn current_walk_intensity(
        &self,
    ) -> crate::acquisition::walk_intensity::AcquisitionWalkIntensity {
        crate::acquisition::walk_intensity::AcquisitionWalkIntensity::from_index(
            self.runtime
                .acquisition
                .walk_intensity
                .load(std::sync::atomic::Ordering::Relaxed),
        )
    }
}

impl AppUseCase {
    /// One convergence cycle, returning what it walked so a test can assert on
    /// the deferral counters the poller re-arms from.
    #[cfg(test)]
    pub(crate) async fn run_background_acquisition_cycle_once(
        &self,
    ) -> BackgroundAcquisitionCycleOutcome {
        run_background_acquisition_cycle(
            self,
            BackgroundAcquisitionPass::Full,
            WalkBudget::Unbounded,
        )
        .await
    }

    /// One full cycle under a fixed walk budget.
    #[cfg(test)]
    pub(crate) async fn run_background_acquisition_cycle_with_budget_once(
        &self,
        budget: std::time::Duration,
    ) -> BackgroundAcquisitionCycleOutcome {
        run_background_acquisition_cycle(
            self,
            BackgroundAcquisitionPass::Full,
            WalkBudget::Fixed(budget),
        )
        .await
    }

    /// One pass of the given kind, so a test can show what the tick between
    /// walks does and does not touch.
    #[cfg(test)]
    pub(crate) async fn run_background_acquisition_pass_once(
        &self,
        pass: BackgroundAcquisitionPass,
    ) -> BackgroundAcquisitionCycleOutcome {
        run_background_acquisition_cycle(self, pass, WalkBudget::Unbounded).await
    }
}

#[derive(Default)]
struct BackgroundAcquisitionCycleCoordinator {
    state: Mutex<BackgroundAcquisitionCycleState>,
}

/// A title's key in the walk state for one of its quality profiles. Main keeps
/// the bare title id, so a title with main alone is keyed as it always was; an
/// added quality profile's packs, attempts and season candidates live under
/// their own key and never stand in for main's, nor main's for theirs.
fn profile_title_key(title_id: &str, profile_slot: &scryer_domain::ProfileSlot) -> String {
    profile_slot.scope_key(title_id)
}

#[derive(Default)]
struct BackgroundAcquisitionCycleState {
    /// Keyed by [`profile_title_key`].
    attempted_titles: HashSet<String>,
    /// Each quality profile owns its own copy of an episode, so a grab claims
    /// the episode for its own profile only.
    claimed_episode_ids: HashMap<scryer_domain::ProfileSlot, HashSet<String>>,
    /// Season keys below are `(profile_title_key, season)`.
    season_pack_attempted: HashSet<(String, u32)>,
    season_pack_grabbed: HashSet<(String, u32)>,
    season_pack_viable: HashSet<(String, u32)>,
    /// Episode-shaped releases a season query surfaced, scored under the
    /// quality profile of the key. Merged into the episode scope's own
    /// results — never a substitute for its query.
    season_candidates: HashMap<(String, u32), Vec<IndexerSearchResult>>,
    grabbed_urls: HashSet<String>,
    attempted_urls_by_route: Vec<(DownloadRouteKey, String)>,
    failed_routes: Vec<DownloadRouteKey>,
    /// Indexers whose monthly limit refused a grab in this cycle. Their
    /// remaining candidates are passed over without another attempt; the
    /// releases themselves stay eligible.
    limit_refused_indexers: HashSet<String>,
    /// Scopes this cycle declined to search because every uncovered indexer was
    /// cooling down or quota-spent. Work the cycle *wanted* to do and will do
    /// as soon as the condition lifts, so a cooldown that expires inside the
    /// poll interval re-arms the poller instead of leaving the scope idle for
    /// the rest of the tick.
    deferred_scopes: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SubmissionClaim {
    Granted,
    AlreadySubmitted,
    AlreadyAttempted,
    RouteUnavailable,
}

impl BackgroundAcquisitionCycleCoordinator {
    fn lock(&self) -> std::sync::MutexGuard<'_, BackgroundAcquisitionCycleState> {
        self.state
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }

    fn claimed_episode_ids(&self, profile_slot: &scryer_domain::ProfileSlot) -> HashSet<String> {
        self.lock()
            .claimed_episode_ids
            .get(profile_slot)
            .cloned()
            .unwrap_or_default()
    }

    fn record_deferred_scope(&self) {
        self.lock().deferred_scopes += 1;
    }

    fn deferred_scopes(&self) -> usize {
        self.lock().deferred_scopes
    }

    fn is_episode_claimed(&self, profile_slot: &scryer_domain::ProfileSlot, episode_id: &str) -> bool {
        self.lock()
            .claimed_episode_ids
            .get(profile_slot)
            .is_some_and(|claimed| claimed.contains(episode_id))
    }

    fn claim_episode_ids<I>(&self, profile_slot: &scryer_domain::ProfileSlot, episode_ids: I)
    where
        I: IntoIterator<Item = String>,
    {
        let mut state = self.lock();
        match state.claimed_episode_ids.get_mut(profile_slot) {
            Some(claimed) => claimed.extend(episode_ids),
            None => {
                state
                    .claimed_episode_ids
                    .insert(profile_slot.clone(), episode_ids.into_iter().collect());
            }
        }
    }

    fn begin_title_pack(&self, title_id: &str) -> bool {
        self.lock().attempted_titles.insert(title_id.to_string())
    }

    fn complete_title_pack_stage(&self, title_id: &str) {
        self.lock().attempted_titles.insert(title_id.to_string());
    }

    fn begin_season_pack(&self, key: &(String, u32)) -> bool {
        self.lock().season_pack_attempted.insert(key.clone())
    }

    fn complete_season_pack_stage(&self, key: &(String, u32)) {
        self.lock().season_pack_attempted.insert(key.clone());
    }

    fn cache_season_candidates(
        &self,
        key: &(String, u32),
        candidates: impl IntoIterator<Item = IndexerSearchResult>,
    ) {
        let mut state = self.lock();
        let cached = state.season_candidates.entry(key.clone()).or_default();
        for candidate in candidates {
            let duplicate = cached
                .iter()
                .any(|existing| same_indexer_release(existing, &candidate));
            if !duplicate {
                cached.push(candidate);
            }
        }
    }

    fn season_candidates(&self, key: &(String, u32)) -> Vec<IndexerSearchResult> {
        self.lock()
            .season_candidates
            .get(key)
            .cloned()
            .unwrap_or_default()
    }

    fn season_pack_grabbed(&self, key: &(String, u32)) -> bool {
        self.lock().season_pack_grabbed.contains(key)
    }

    fn season_pack_viable(&self, key: &(String, u32)) -> bool {
        self.lock().season_pack_viable.contains(key)
    }

    fn mark_season_pack_grabbed(&self, key: &(String, u32)) {
        let mut state = self.lock();
        state.season_pack_grabbed.insert(key.clone());
        state.season_pack_viable.insert(key.clone());
    }

    fn mark_season_pack_viable(&self, key: &(String, u32)) {
        self.lock().season_pack_viable.insert(key.clone());
    }

    fn clear_season_pack_viable(&self, key: &(String, u32)) {
        self.lock().season_pack_viable.remove(key);
    }

    fn failed_routes(&self) -> Vec<DownloadRouteKey> {
        self.lock().failed_routes.clone()
    }

    fn indexer_limit_refused(&self, indexer_id: Option<&str>) -> bool {
        indexer_id.is_some_and(|id| self.lock().limit_refused_indexers.contains(id))
    }

    fn mark_indexer_limit_refused(&self, indexer_id: Option<&str>) {
        if let Some(id) = indexer_id {
            self.lock().limit_refused_indexers.insert(id.to_string());
        }
    }

    fn mark_failed_route(&self, route: DownloadRouteKey) {
        let mut state = self.lock();
        if !state.failed_routes.contains(&route) {
            state.failed_routes.push(route);
        }
    }

    fn claim_submission(&self, route: DownloadRouteKey, url: &str) -> SubmissionClaim {
        let mut state = self.lock();
        if state.failed_routes.contains(&route) {
            return SubmissionClaim::RouteUnavailable;
        }
        if state.grabbed_urls.contains(url) {
            return SubmissionClaim::AlreadySubmitted;
        }
        let attempted = (route, url.to_string());
        if state.attempted_urls_by_route.contains(&attempted) {
            return SubmissionClaim::AlreadyAttempted;
        }
        state.attempted_urls_by_route.push(attempted);
        SubmissionClaim::Granted
    }

    fn mark_submitted(&self, url: &str) {
        self.lock().grabbed_urls.insert(url.to_string());
    }
}

/// A grab one stage of a title's walk *would* make, held back so the title is
/// arbitrated once instead of the first stage to reach a submission winning by
/// arrival order.
///
/// Proposals are title-local — the walk that builds them is strictly sequential
/// and lives in a single future — so they are owned by
/// `process_background_acquisition_title` and never enter the cycle
/// coordinator, which is cross-title state.
struct GrabProposal {
    stage: BackgroundAcquisitionWorkKind,
    /// The quality profile the proposal grabs for. Episodes are owned per
    /// quality profile, so proposals of different profiles never conflict
    /// over an episode; they only never submit the same release twice.
    profile_slot: scryer_domain::ProfileSlot,
    /// The episodes this proposal may claim, sorted and deduped.
    ///
    /// It must never under-state what the stage can actually take — a set that
    /// does lets two lanes grab the same episode. Over-stating it only defers a
    /// scope, because the greedy pass re-tests against the episodes a winner
    /// *actually* claimed: a proposal set aside here still gets its turn when
    /// the winner took less than it could have, or took nothing at all.
    ///
    /// Each stage supplies the narrowest set that satisfies that: the season
    /// pack its whole season, an episode-evidence proposal the union over its
    /// eligible candidates, and the series pack only its *best* candidate's
    /// coverage — its runner-ups are saved against other anchors and are
    /// deliberately left for those scopes to pick up.
    episode_ids: Vec<String>,
    /// The `(profile_title_key, season)` a pack proposal speaks for.
    ///
    /// A season pack covers its season whether or not the catalog gave the
    /// episodes a collection to resolve through — and when it did not,
    /// `episode_ids` is empty. This is the same suppression
    /// `mark_season_pack_grabbed` used to provide the moment the pack was
    /// submitted; the submission now happens too late to protect the walk.
    season_key: Option<(String, u32)>,
    /// Best-first: the walk the inline site used to run, relocated.
    ///
    /// The *whole* ranked list, not just the submittable rows — the standby
    /// persistence the commit performs indexes into it.
    ranked_candidates: Vec<IndexerSearchResult>,
    /// Indices into `ranked_candidates`, best-first, of the rows the stage-time
    /// evaluation found submittable.
    eligible: Vec<usize>,
    commit: GrabProposalCommit,
}

enum GrabProposalCommit {
    /// Reachable only if the series-pack lane is ever deferred — it commits
    /// inline today, for the reasons on [`try_series_pack_for_title`]. The arm
    /// is kept so that flipping the lane is a matter of pushing the proposal
    /// instead of committing it.
    SeriesPack(Box<SeriesPackCommit>),
    SeasonPack(Box<SeasonPackCommit>),
    /// A covered episode scope's in-hand evidence (Phase B): candidates a
    /// season query already surfaced, ranked but never searched for.
    EpisodeEvidence(Box<EpisodeEvidenceCommit>),
}

struct SeriesPackCommit {
    anchors: HashMap<String, AcquisitionScopeState>,
    episodes: Vec<Episode>,
    blocklist: crate::app_usecase_discovery::TitleReleaseBlocklistSignatures,
}

struct SeasonPackCommit {
    season: u32,
    season_key: (String, u32),
    item: AcquisitionScopeState,
    episode: Option<Episode>,
    /// The proposal's declared season-wide episode set, unioned into the
    /// commit's actual claims so a grab claims exactly what was declared even
    /// when the submission scope resolves narrower (no collection row).
    season_episode_ids: Vec<String>,
}

struct EpisodeEvidenceCommit {
    context: ScopeGrabContext,
    blocklist: crate::app_usecase_discovery::TitleReleaseBlocklistSignatures,
}

/// Everything the episode-scope submission walk needs that is not the candidate
/// list itself. Owned, because the walk now runs after the stage that built it
/// has returned.
struct ScopeGrabContext {
    item: AcquisitionScopeState,
    episode: Option<Episode>,
    media_type: String,
    download_category: String,
    /// `None` for a scope that recorded no coverage; the ambiguous-submit
    /// re-open has nothing to prune in that case.
    convergence_scope_key: Option<String>,
}

/// What the episode-scope submission walk did, from the caller's point of view.
enum ScopeGrabOutcome {
    /// A release was submitted (or the submit was ambiguous, or a conflicting
    /// submission already existed). The scope's saved list was handled by the
    /// walk itself, so retention must not run over it.
    Settled { claimed_episode_ids: Vec<String> },
    /// Every candidate was tried and none was grabbed. The scope keeps its
    /// ranked remainder through standby retention.
    Exhausted,
}

impl GrabProposal {
    fn covers_episode(&self, episode_id: &str) -> bool {
        self.episode_ids.iter().any(|id| id == episode_id)
    }

    fn owns_season(&self, season_key: &(String, u32)) -> bool {
        self.season_key.as_ref() == Some(season_key)
    }

    /// The candidate whose release worth stands for the whole proposal.
    fn best_candidate(&self) -> Option<&IndexerSearchResult> {
        self.eligible
            .first()
            .and_then(|index| self.ranked_candidates.get(*index))
    }
}

/// Arbitration order for two held-back proposals.
///
/// `RankHead::compare` is the half of the search comparator that reads off a
/// scored result alone — allowed, tier, revision, score — so it is the only part
/// that means anything *between* two searches. The listing tie-breakers below it
/// (indexer priority, seeders, age) order rows within one query and would be
/// comparing unrelated things here.
///
/// **At equal worth, the widest cover wins.** Scores tie constantly: a season
/// pack and the episodes inside it are usually the same group at the same
/// quality. Whoever sorts first then takes the episodes and the other proposal
/// is set aside for conflicting — so the tie used to be settled by the order the
/// walk happened to build its proposals in, and one pack grab became several
/// episode grabs. Sonarr prefers the pack when it covers the wanted episodes; so
/// do we, but only on a true tie — a strictly better-ranked episode release
/// still wins outright.
///
/// Coverage is counted in episode ids, so a season pack whose season had no
/// collection to resolve (empty `episode_ids`) claims nothing extra here rather
/// than displacing episodes it cannot be shown to cover.
fn compare_grab_proposal_worth(
    left_best: Option<&IndexerSearchResult>,
    left_coverage: usize,
    right_best: Option<&IndexerSearchResult>,
    right_coverage: usize,
) -> std::cmp::Ordering {
    match (left_best, right_best) {
        (Some(left), Some(right)) => crate::acquisition::scoring::RankHead::compare(left, right),
        // A proposal with no candidate cannot win; it sorts last rather than
        // being dropped, so nothing it still owes gets skipped.
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    }
    .then_with(|| right_coverage.cmp(&left_coverage))
}

/// Arbitrate this title's held-back grabs and commit the winners.
///
/// Best-first by release worth, greedy on episode conflicts: a proposal whose
/// episodes are already claimed — by an earlier cycle, another title, or a
/// winner committed moments ago — is set aside. Conflicts are tested against
/// what has actually been claimed rather than what the winners declared, so a
/// winner that grabbed less than its candidate list could have (or grabbed
/// nothing at all, every submit having failed) hands the next-best proposal for
/// those episodes its turn.
///
/// Returns `(committed, set_aside)` for the walk's summary line; a proposal
/// whose submissions all failed is folded into `stats` as a failed work item,
/// which is what an interactive job's terminal status reads.
#[expect(
    clippy::too_many_arguments,
    reason = "arbitration uses the same explicit cycle inputs as the title walk"
)]
async fn arbitrate_and_commit_title_grabs(
    app: &AppUseCase,
    title: &Title,
    mut proposals: Vec<GrabProposal>,
    mut release_holds: Option<ProfileReleaseHolds>,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    dl_snapshot: &DownloadClientSnapshot,
    now: &DateTime<Utc>,
    stats: &mut TitleWalkStats,
    cancellation: &tokio_util::sync::CancellationToken,
    initiated_by: &DomainEventActor,
    automatic: bool,
) -> (usize, usize) {
    if proposals.is_empty() {
        return (0, 0);
    }

    // Each quality profile is arbitrated on its own, main first: its proposals
    // are ranked among themselves exactly as if it were the title's only
    // profile. Profiles only meet over a release both would submit, which
    // goes to the profile arbitrated first, or to the profile that already
    // grabbed it in this walk (`release_holds`, kept only for a title with an
    // added quality profile).
    proposals.sort_by(|left, right| {
        (!left.profile_slot.is_main())
            .cmp(&!right.profile_slot.is_main())
            .then_with(|| left.profile_slot.as_str().cmp(right.profile_slot.as_str()))
            .then_with(|| {
                compare_grab_proposal_worth(
                    left.best_candidate(),
                    left.episode_ids.len(),
                    right.best_candidate(),
                    right.episode_ids.len(),
                )
            })
    });

    // The proposals are grouped by profile, so the claim set is read once per
    // profile, when its group starts.
    let mut claimed_profile: Option<scryer_domain::ProfileSlot> = None;
    let mut claimed = HashSet::new();
    let mut committed = 0usize;
    let mut set_aside = 0usize;
    for proposal in proposals {
        // An operator who cancels their own search wants nothing more grabbed.
        // A background walk's token only says that an operator wants the title:
        // the walk stops searching, but it still submits what it found. Its
        // queries are already recorded as coverage, so a proposal dropped here
        // would not be found again by the next cycle.
        if !automatic && cancellation.is_cancelled() {
            set_aside += 1;
            continue;
        }
        if claimed_profile.as_ref() != Some(&proposal.profile_slot) {
            claimed = cycle.claimed_episode_ids(&proposal.profile_slot);
            claimed_profile = Some(proposal.profile_slot.clone());
        }
        if proposal
            .episode_ids
            .iter()
            .any(|episode_id| claimed.contains(episode_id))
        {
            set_aside += 1;
            debug!(
                title_id = title.id.as_str(),
                stage = ?proposal.stage,
                episode_count = proposal.episode_ids.len(),
                "grab arbitration: proposal set aside, its episodes are already claimed"
            );
            continue;
        }

        let mut failures = GrabFailureTally::default();
        let profile_slot = proposal.profile_slot.clone();
        let grabbed = commit_grab_proposal(
            app,
            title,
            proposal,
            cycle,
            dl_snapshot,
            now,
            &mut failures,
            initiated_by,
            automatic,
            release_holds.as_mut(),
        )
        .await;
        stats.record_grab_failures(failures);
        if !grabbed.is_empty() {
            committed += 1;
            cycle.claim_episode_ids(&profile_slot, grabbed.iter().cloned());
            claimed.extend(grabbed);
        }
    }
    (committed, set_aside)
}

/// The releases one title's walk has submitted, by the quality profile each
/// went to, so a release two profiles both accept is fetched once.
#[derive(Default)]
struct ProfileReleaseHolds {
    by_release: HashMap<u64, scryer_domain::ProfileSlot>,
}

impl ProfileReleaseHolds {
    /// Whether `candidate` already went to a quality profile other than
    /// `profile_slot` in this walk.
    fn held_for_other(
        &self,
        candidate: &IndexerSearchResult,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> bool {
        self.release_held_for_other(&candidate.title, profile_slot)
    }

    /// [`Self::held_for_other`] by release name.
    fn release_held_for_other(
        &self,
        release_title: &str,
        profile_slot: &scryer_domain::ProfileSlot,
    ) -> bool {
        crate::admission::release_key(release_title)
            .and_then(|key| self.by_release.get(&key))
            .is_some_and(|holder| holder != profile_slot)
    }

    fn hold(&mut self, candidate: &IndexerSearchResult, profile_slot: &scryer_domain::ProfileSlot) {
        self.hold_release(&candidate.title, profile_slot);
    }

    /// [`Self::hold`] by release name.
    fn hold_release(&mut self, release_title: &str, profile_slot: &scryer_domain::ProfileSlot) {
        if let Some(key) = crate::admission::release_key(release_title) {
            self.by_release
                .entry(key)
                .or_insert_with(|| profile_slot.clone());
        }
    }
}

/// Refuse `candidate` for `item`'s quality profile when this title's walk
/// already submitted it for another one, recording the refusal under the
/// reason the search lanes give for the same hold. `true` means skip it.
async fn refuse_release_held_for_other_profile(
    app: &AppUseCase,
    title: &Title,
    item: &AcquisitionScopeState,
    candidate: &IndexerSearchResult,
    holds: Option<&ProfileReleaseHolds>,
    now: &DateTime<Utc>,
) -> bool {
    if !holds.is_some_and(|holds| holds.held_for_other(candidate, &item.profile_slot)) {
        return false;
    }
    record_release_decisions(
        app,
        item,
        title,
        &[(candidate, ReleaseAutoDecisionCode::HeldForOtherProfile, None)],
        now,
    )
    .await;
    debug!(
        title_id = title.id.as_str(),
        release = candidate.title.as_str(),
        "release already submitted for another quality profile; trying the next candidate"
    );
    true
}

/// Run one proposal's submission walk. Returns the episodes it actually claimed,
/// and records into `failures` whether its submissions ended in a failure-class
/// error — the proposal is one work item however many candidates it burned.
#[expect(
    clippy::too_many_arguments,
    reason = "a proposal commit carries the cycle inputs plus its failure tally and initiator"
)]
async fn commit_grab_proposal(
    app: &AppUseCase,
    title: &Title,
    proposal: GrabProposal,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    dl_snapshot: &DownloadClientSnapshot,
    now: &DateTime<Utc>,
    failures: &mut GrabFailureTally,
    initiated_by: &DomainEventActor,
    automatic: bool,
    mut release_holds: Option<&mut ProfileReleaseHolds>,
) -> Vec<String> {
    let GrabProposal {
        stage,
        profile_slot,
        ranked_candidates,
        eligible,
        commit,
        ..
    } = proposal;
    match commit {
        GrabProposalCommit::SeriesPack(commit) => {
            match commit_series_pack_proposal(
                app,
                title,
                &ranked_candidates,
                &commit,
                &profile_slot,
                cycle,
                dl_snapshot,
                now,
                initiated_by,
                automatic,
                release_holds.as_deref_mut(),
            )
            .await
            {
                Ok(episode_ids) => episode_ids,
                Err(error) => {
                    failures.record(&error);
                    warn!(
                        title_id = title.id.as_str(),
                        error = %error,
                        "series-pack grab commit failed"
                    );
                    Vec::new()
                }
            }
        }
        GrabProposalCommit::SeasonPack(commit) => {
            match commit_season_pack_proposal(
                app,
                title,
                &ranked_candidates,
                &eligible,
                &commit,
                cycle,
                now,
                failures,
                initiated_by,
                automatic,
                release_holds.as_deref_mut(),
            )
            .await
            {
                Ok(episode_ids) => episode_ids,
                Err(error) => {
                    failures.record(&error);
                    warn!(
                        title_id = title.id.as_str(),
                        error = %error,
                        "season-pack grab commit failed"
                    );
                    Vec::new()
                }
            }
        }
        GrabProposalCommit::EpisodeEvidence(commit) => {
            let EpisodeEvidenceCommit {
                mut context,
                blocklist,
            } = *commit;
            let mut failed_routes = cycle.failed_routes();
            match commit_scope_grab(
                app,
                title,
                &mut context,
                &ranked_candidates,
                &eligible,
                &mut failed_routes,
                &blocklist,
                cycle,
                now,
                failures,
                initiated_by,
                automatic,
                release_holds,
            )
            .await
            {
                Ok(ScopeGrabOutcome::Settled {
                    claimed_episode_ids,
                }) => claimed_episode_ids,
                // In-hand evidence that could not be grabbed leaves no trace:
                // the scope ran no query, recorded no coverage and saved no
                // standby list, so it is still a target next cycle.
                Ok(ScopeGrabOutcome::Exhausted) => Vec::new(),
                Err(error) => {
                    failures.record(&error);
                    warn!(
                        title_id = title.id.as_str(),
                        stage = ?stage,
                        error = %error,
                        "episode-evidence grab commit failed"
                    );
                    Vec::new()
                }
            }
        }
    }
}

#[derive(Clone, Debug)]
enum BackgroundAcquisitionWorkKind {
    TitlePack,
    SeasonPack { season: u32 },
    Scope,
}

/// Who asked for a title's staged walk.
///
/// The stages, the proposal set and the arbitration are identical either way —
/// that is the point of running one walk for both callers. The intent only
/// decides which of the *economy* gates apply: the ones that exist so a machine
/// sweep does not spend indexer budget re-asking questions it already has
/// answers to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AcquisitionWalkIntent {
    /// The convergence cycle. A converged scope rides RSS instead of searching,
    /// and a scope whose every uncovered indexer is cooling down or quota-spent
    /// is pre-skipped rather than handed to the scheduler.
    Background,
    /// An operator asked for this title now. Coverage is still *recorded* — the
    /// walk really did run those queries — but it is not *read* as a reason to
    /// skip, and the scheduler is left to admit or defer each query itself
    /// rather than the walk pre-skipping on its behalf. Searches run in the
    /// interactive lane (no background candidate value), which is what bypasses
    /// destination cooldown and corpus reuse.
    Interactive,
}

impl AcquisitionWalkIntent {
    fn is_interactive(self) -> bool {
        matches!(self, Self::Interactive)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Background => "background",
            Self::Interactive => "interactive",
        }
    }

    /// The candidate-value hint a search issued under this intent carries.
    /// The two background values double as the lane marker
    /// [`AppUseCase::background_pages_per_pass`] reads.
    ///
    /// `None` is the operator lane: the search client admits it through the
    /// interactive semaphore, skips the background corpus reuse, and the
    /// scheduler bypasses destination cooldown for it.
    fn background_value(
        self,
        target: &crate::acquisition::targets::AcquisitionTarget,
    ) -> Option<f64> {
        match self {
            Self::Interactive => None,
            Self::Background => Some(if target.is_hot {
                BACKGROUND_HOT_TARGET_VALUE
            } else {
                BACKGROUND_COLD_TARGET_VALUE
            }),
        }
    }
}

/// The walk-wide inputs one title's staged walk runs under.
#[derive(Clone)]
pub(crate) struct TitleWalkOptions {
    intent: AcquisitionWalkIntent,
    /// Restrict the walk to one season. `None` walks the whole title.
    season_filter: Option<u32>,
    /// Cancelled by the operator's job, or — for the background cycle — by an
    /// operator's walk that wants this title (see `AcquisitionTitleWalkLocks`),
    /// so the two paths use one code path.
    cancellation: tokio_util::sync::CancellationToken,
    /// Cooperative RSS yield, never passed to in-flight HTTP or grab work.
    rss_yield: Option<tokio_util::sync::CancellationToken>,
    /// Who the walk's grabs are recorded against on their grab events. This is
    /// attribution only: the walk authorizes nothing, and whoever asked for it
    /// was authorized before it started. The background cycle and searches run
    /// as the system execution actor record the system.
    initiated_by: DomainEventActor,
    /// The background cycle's time budget. Once it has passed the walk starts
    /// no further stage; the stage in flight finishes. `None` for an
    /// interactive walk, which the operator asked to run to the end.
    deadline: Option<tokio::time::Instant>,
    /// How many indexer searches the walk may issue before it stops at its
    /// next stage. `None` for an interactive walk.
    query_budget: Option<usize>,
    /// The title's quality profiles when the cycle already read them in its
    /// batch. `None` leaves the walk to read them once if it needs them.
    profile_slots: Option<Vec<scryer_domain::EffectiveProfileSlot>>,
}

impl TitleWalkOptions {
    fn background(
        yield_token: tokio_util::sync::CancellationToken,
        deadline: Option<tokio::time::Instant>,
    ) -> Self {
        Self {
            intent: AcquisitionWalkIntent::Background,
            season_filter: None,
            cancellation: yield_token,
            rss_yield: None,
            initiated_by: DomainEventActor::system(),
            deadline,
            query_budget: Some(BACKGROUND_TITLE_WALK_QUERY_BUDGET),
            profile_slots: None,
        }
    }

    /// Why the walk should start no further stage, given what it has spent.
    fn stop_reason(&self, stats: &TitleWalkStats) -> Option<WalkStopReason> {
        if self
            .rss_yield
            .as_ref()
            .is_some_and(|token| token.is_cancelled())
        {
            return Some(WalkStopReason::RssPriority);
        }
        if deadline_passed(self.deadline) {
            return Some(WalkStopReason::Deadline);
        }
        self.query_budget
            .is_some_and(|budget| stats.queries >= budget)
            .then_some(WalkStopReason::QueryBudget)
    }

    /// The search token for a query this walk issues.
    fn search_cancellation(&self) -> tokio_util::sync::CancellationToken {
        self.cancellation.clone()
    }
}

/// What one title's walk did, for the summary line and the job's progress.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct TitleWalkStats {
    /// Work items processed: pack stages plus episode scopes.
    pub stages: usize,
    /// Indexer queries this walk issued. A stage that rode cached coverage,
    /// replayed a saved candidate list or was pre-skipped issues none.
    pub queries: usize,
    /// Grabs committed during the walk itself — the saved-candidate replays,
    /// the series-pack lane and the uncovered episode scopes.
    pub inline_grabs: usize,
    /// Proposals held back for the end-of-walk arbitration.
    pub proposals: usize,
    /// Proposals the arbitration committed.
    pub committed: usize,
    /// Proposals the arbitration set aside because their episodes were already
    /// claimed.
    pub set_aside: usize,
    /// Work items whose submission attempts all ended in a failure-class error
    /// — one per episode scope or committed proposal, however many candidates
    /// it burned through.
    ///
    /// This is what a job's terminal status is computed from, so the
    /// classification is the same one the flat per-scope path uses
    /// (`scope_search_error_is_failure`): a stage that found nothing, or found
    /// nothing auto-eligible, ran a complete search and is not a failure.
    pub failed: usize,
    /// Whether any of those failures was a retryable download-submission
    /// failure — a mapped client that is disabled or unreachable. It fails a
    /// job outright rather than warning, because nothing the operator asked for
    /// could even be attempted.
    pub submit_unavailable: bool,
    /// Why the walk stopped before its last stage, when the background
    /// cycle's deadline or the title's search budget cut it short.
    pub stopped: Option<WalkStopReason>,
    /// The episode or movie scopes a stopped walk never reached, as indices
    /// into the cycle's targets. The cycle puts them back on its cursor.
    pub unwalked_target_indices: Vec<usize>,
}

/// What one work item's submission attempts amounted to.
///
/// A work item may try several candidates; only the item as a whole counts, so
/// this is folded once at the end rather than incremented per candidate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct GrabFailureTally {
    /// A submit or dispatch error of failure class was observed.
    failed: bool,
    /// At least one of them was a retryable download-submission failure.
    submit_unavailable: bool,
}

impl GrabFailureTally {
    fn record(&mut self, error: &AppError) {
        if !crate::acquisition::wanted_views::scope_search_error_is_failure(error) {
            return;
        }
        self.failed = true;
        self.submit_unavailable |= error.is_retryable_download_submit_failure();
    }

    /// A saved search result the download client refused. It is kept for when
    /// the client recovers, but the submission itself failed, and a submit error
    /// is always of failure class.
    fn record_refused_submission(&mut self, refused: super::pending::RefusedSubmission) {
        self.failed = true;
        self.submit_unavailable |= refused.submit_unavailable;
    }
}

impl TitleWalkStats {
    /// Whether the walk ended without an indexer query, a grab, a proposal or
    /// a failed submission: every stage stopped at a gate.
    fn spent_nothing(&self) -> bool {
        self.queries == 0
            && self.inline_grabs == 0
            && self.proposals == 0
            && self.committed == 0
            && self.failed == 0
    }

    /// Fold one work item's submission attempts into the walk's counters.
    fn record_grab_failures(&mut self, tally: GrabFailureTally) {
        if tally.failed {
            self.failed += 1;
        }
        self.submit_unavailable |= tally.submit_unavailable;
    }
}

/// The mutable state one title's walk carries between its stages: the proposals
/// held for arbitration and the counters behind the summary line.
///
/// Deliberately not in the cycle coordinator: the walk is strictly sequential
/// inside one future, so this needs no locking, and none of it means anything
/// to another title.
struct TitleWalkSession {
    options: TitleWalkOptions,
    search: crate::catalog::release_search::WalkSearchContext,
    proposals: Vec<GrabProposal>,
    stats: TitleWalkStats,
    /// Indexer answers this walk already holds per scope (the scope key
    /// without its profile suffix). `Some` only for a title with an added
    /// quality profile: each profile of a scope then asks an indexer at most
    /// once per walk and scores the shared answers under its own profile.
    shared_scope_searches: Option<HashMap<String, SharedScopeSearch>>,
    /// Releases this walk submitted, by the quality profile each went to.
    /// `Some` only for a title with an added quality profile.
    release_holds: Option<ProfileReleaseHolds>,
}

/// One scope's indexer answers, shared by the title's quality profiles within
/// a walk.
#[derive(Default)]
struct SharedScopeSearch {
    raw_results: Vec<IndexerSearchResult>,
    /// Indexers a profile of the scope already asked in this walk, whether
    /// they answered or not: none is asked twice.
    searched_indexer_ids: HashSet<String>,
    /// Indexers that answered completely; only these count as covered.
    complete_indexer_ids: HashSet<String>,
    unsupported_indexer_ids: HashSet<String>,
    /// What each asked indexer's answer was missing, kept so a profile
    /// answered from the shared search reports the same as the one that ran
    /// it.
    unroutable_by_indexer: HashMap<String, crate::catalog::release_search::UnroutableReleaseCounts>,
    quota_exhausted_by_indexer: HashMap<String, usize>,
    incomplete_indexer_reasons:
        HashMap<String, crate::catalog::release_search::IncompleteIndexerReason>,
    sent_indexer_ids: HashSet<String>,
    search_session_id: Option<String>,
    /// Indexers whose search in this walk was finalized. Each profile's own
    /// search adds the indexers it asked, so a later profile judges only the
    /// searches behind the answers it reuses.
    finalized_indexer_ids: HashSet<String>,
    /// The localized names each indexer was not asked because the profile
    /// searching it was already satisfied. A later profile that is not asks
    /// only these.
    skipped_localized_by_indexer: HashMap<String, Vec<String>>,
}

impl TitleWalkSession {
    fn new(options: TitleWalkOptions) -> Self {
        Self {
            options,
            search: Default::default(),
            proposals: Vec::new(),
            stats: TitleWalkStats::default(),
            shared_scope_searches: None,
            release_holds: None,
        }
    }

    fn intent(&self) -> AcquisitionWalkIntent {
        self.options.intent
    }

    /// Records whether the search this profile ran for a shared scope was
    /// finalized, so a profile answered from it later knows whether its own
    /// coverage may stand.
    fn mark_shared_finalized(&mut self, stage: &StageSearch, finalized: bool) {
        if stage.fresh_search_session_id.is_none() || !finalized {
            return;
        }
        if let Some(shared) = stage
            .shared_base
            .as_ref()
            .and_then(|base| self.shared_scope_searches.as_mut()?.get_mut(base))
        {
            shared
                .finalized_indexer_ids
                .extend(stage.fresh_indexer_ids.iter().cloned());
        }
    }
}

/// One stage's scored answers for one quality profile.
struct StageSearch {
    outcome: crate::catalog::release_search::ScoredSearchOutcome,
    /// The search session this profile ran itself; `None` when every indexer
    /// was answered from another profile's search in this walk.
    fresh_search_session_id: Option<String>,
    /// Whether every other profile's search this stage reused was finalized.
    shared_finalized: bool,
    /// The indexers this profile asked itself in this stage.
    fresh_indexer_ids: HashSet<String>,
    /// The scope key without its profile suffix, when answers are shared.
    shared_base: Option<String>,
}

/// Searches one stage for one quality profile. On a title with an added
/// quality profile the stage's indexer answers are shared by scope: an indexer
/// another profile already asked in this walk is not asked again, and its raw
/// answers are scored under this profile instead. On any other title this is
/// one plain scored search of `indexers`.
///
/// Returns `None` when nothing was asked and nothing was shared.
#[expect(
    clippy::too_many_arguments,
    reason = "the stage search threads the walk session alongside the subject and its scope"
)]
async fn search_stage_sharing_answers(
    app: &AppUseCase,
    session: &mut TitleWalkSession,
    search_title: &Title,
    subject: &crate::acquisition_release_search::ResolvedReleaseSearchSubject,
    caller_label: &str,
    indexers: &HashSet<String>,
    convergence_scope_key: Option<&str>,
    link_coverage_scope: bool,
    background_value: Option<f64>,
    now: &DateTime<Utc>,
) -> AppResult<Option<StageSearch>> {
    let shared_base = session
        .shared_scope_searches
        .as_ref()
        .and(convergence_scope_key)
        .map(|key| scryer_domain::ProfileSlot::split_scope_key(key).0.to_string());
    let (to_query, reuses_shared) = match shared_base
        .as_ref()
        .and_then(|base| session.shared_scope_searches.as_ref()?.get(base))
    {
        Some(shared) => (
            indexers
                .iter()
                .filter(|indexer_id| !shared.searched_indexer_ids.contains(*indexer_id))
                .cloned()
                .collect::<HashSet<_>>(),
            indexers
                .iter()
                .any(|indexer_id| shared.searched_indexer_ids.contains(indexer_id)),
        ),
        None => (indexers.clone(), false),
    };
    let mut search_outcome = if to_query.is_empty() {
        None
    } else {
        if shared_base.is_some() {
            session.search.captured_raw_results = Some(Vec::new());
        }
        session.stats.queries += 1;
        let search_timer = crate::acquisition::walk_metrics::SectionTimer::start(
            crate::acquisition::walk_metrics::WalkSection::ScopeSearch,
        );
        let outcome = match app
            .search_and_score_subject_with_context(
                search_title,
                subject,
                caller_label,
                SearchMode::Auto,
                session.options.search_cancellation(),
                Some(to_query.clone()),
                background_value,
                *now,
                &mut session.search,
            )
            .await
        {
            Ok(outcome) => outcome,
            Err(err) => {
                session.search.captured_raw_results = None;
                session.search.skipped_localized_names = None;
                return Err(err);
            }
        };
        drop(search_timer);
        if link_coverage_scope && let Some(scope_key) = convergence_scope_key {
            app.link_search_session_coverage_scope(&outcome.search_session_id, scope_key)
                .await;
        }
        Some(outcome)
    };
    let fresh_search_session_id = search_outcome
        .as_ref()
        .map(|outcome| outcome.search_session_id.clone());
    let mut shared_finalized = true;
    if let Some(base) = shared_base.as_ref() {
        let captured = session
            .search
            .captured_raw_results
            .take()
            .unwrap_or_default();
        let skipped_localized = session
            .search
            .skipped_localized_names
            .take()
            .unwrap_or_default();
        let shared = session
            .shared_scope_searches
            .get_or_insert_with(HashMap::new)
            .entry(base.clone())
            .or_default();
        if let Some(outcome) = search_outcome.as_ref() {
            shared.raw_results.extend(captured);
            shared.searched_indexer_ids.extend(to_query.iter().cloned());
            shared
                .complete_indexer_ids
                .extend(outcome.complete_indexer_ids.iter().cloned());
            shared
                .unsupported_indexer_ids
                .extend(outcome.unsupported_indexer_ids.iter().cloned());
            shared.unroutable_by_indexer.extend(
                outcome
                    .unroutable_by_indexer
                    .iter()
                    .map(|(id, counts)| (id.clone(), counts.clone())),
            );
            shared.quota_exhausted_by_indexer.extend(
                outcome
                    .quota_exhausted_by_indexer
                    .iter()
                    .map(|(id, count)| (id.clone(), *count)),
            );
            shared.incomplete_indexer_reasons.extend(
                outcome
                    .incomplete_indexer_reasons
                    .iter()
                    .map(|(id, reason)| (id.clone(), reason.clone())),
            );
            shared
                .sent_indexer_ids
                .extend(outcome.searched_indexer_ids.iter().cloned());
            shared.search_session_id = Some(outcome.search_session_id.clone());
            for indexer_id in &to_query {
                if skipped_localized.is_empty() {
                    shared.skipped_localized_by_indexer.remove(indexer_id);
                } else {
                    shared
                        .skipped_localized_by_indexer
                        .insert(indexer_id.clone(), skipped_localized.clone());
                }
            }
        }
        if reuses_shared {
            shared_finalized = indexers
                .iter()
                .filter(|indexer_id| {
                    !to_query.contains(*indexer_id)
                        && shared.searched_indexer_ids.contains(*indexer_id)
                })
                .all(|indexer_id| shared.finalized_indexer_ids.contains(indexer_id));
            let raw_results = shared
                .raw_results
                .iter()
                .filter(|result| {
                    result
                        .indexer_id
                        .as_ref()
                        .is_some_and(|indexer_id| indexers.contains(indexer_id))
                })
                .cloned()
                .collect::<Vec<_>>();
            let in_scope = |ids: &HashSet<String>| {
                ids.iter()
                    .filter(|indexer_id| indexers.contains(*indexer_id))
                    .cloned()
                    .collect::<Vec<_>>()
            };
            let complete_indexer_ids = in_scope(&shared.complete_indexer_ids);
            let unsupported_indexer_ids = in_scope(&shared.unsupported_indexer_ids);
            fn in_scope_map<V: Clone>(
                map: &HashMap<String, V>,
                keep: impl Fn(&String) -> bool,
            ) -> HashMap<String, V> {
                map.iter()
                    .filter(|(indexer_id, _)| keep(indexer_id))
                    .map(|(indexer_id, value)| (indexer_id.clone(), value.clone()))
                    .collect()
            }
            let keep = |indexer_id: &String| indexers.contains(indexer_id);
            let unroutable_by_indexer = in_scope_map(&shared.unroutable_by_indexer, keep);
            let quota_exhausted_by_indexer = in_scope_map(&shared.quota_exhausted_by_indexer, keep);
            let incomplete_indexer_reasons = in_scope_map(&shared.incomplete_indexer_reasons, keep);
            let searched_indexer_ids = in_scope(&shared.sent_indexer_ids)
                .into_iter()
                .collect::<HashSet<_>>();
            let search_session_id = shared.search_session_id.clone().unwrap_or_default();
            let results = app
                .score_shared_scope_results(
                    search_title,
                    subject,
                    raw_results,
                    SearchMode::Auto,
                    background_value,
                    *now,
                    &mut session.search,
                )
                .await?;
            search_outcome = Some(crate::catalog::release_search::ScoredSearchOutcome {
                results,
                unroutable_by_indexer,
                quota_exhausted_by_indexer,
                complete_indexer_ids,
                unsupported_indexer_ids,
                incomplete_indexer_reasons,
                searched_indexer_ids,
                search_session_id,
            });
            // The profile that asked a reused indexer may have stopped before
            // its localized names because it was satisfied. This profile asks
            // that indexer only those names, and only while it is not.
            let mut skipped_groups =
                std::collections::BTreeMap::<Vec<String>, HashSet<String>>::new();
            for indexer_id in indexers.iter().filter(|id| !to_query.contains(*id)) {
                if let Some(names) = shared
                    .skipped_localized_by_indexer
                    .get(indexer_id)
                    .filter(|names| !names.is_empty())
                {
                    skipped_groups
                        .entry(names.clone())
                        .or_default()
                        .insert(indexer_id.clone());
                }
            }
            if let Some(outcome) = search_outcome.as_mut()
                && !skipped_groups.is_empty()
            {
                let cancel_token = session.options.search_cancellation();
                for (names, group) in skipped_groups {
                    session.search.captured_raw_results = Some(Vec::new());
                    let rounds = app
                        .run_localized_search_rounds(
                            search_title,
                            subject,
                            caller_label,
                            SearchMode::Auto,
                            &cancel_token,
                            Some(group.clone()),
                            background_value,
                            *now,
                            &mut session.search,
                            names,
                            outcome,
                        )
                        .await;
                    let captured = session
                        .search
                        .captured_raw_results
                        .take()
                        .unwrap_or_default();
                    let rounds = rounds?;
                    if rounds.rounds_run > 0 {
                        session.stats.queries += 1;
                    }
                    shared.raw_results.extend(captured);
                    for indexer_id in &group {
                        if rounds.skipped_names.is_empty() {
                            shared.skipped_localized_by_indexer.remove(indexer_id);
                        } else {
                            shared
                                .skipped_localized_by_indexer
                                .insert(indexer_id.clone(), rounds.skipped_names.clone());
                        }
                        if !outcome.complete_indexer_ids.contains(indexer_id) {
                            shared.complete_indexer_ids.remove(indexer_id);
                        }
                        if !outcome.unsupported_indexer_ids.contains(indexer_id) {
                            shared.unsupported_indexer_ids.remove(indexer_id);
                        }
                        if let Some(reason) = outcome.incomplete_indexer_reasons.get(indexer_id) {
                            shared
                                .incomplete_indexer_reasons
                                .insert(indexer_id.clone(), reason.clone());
                        }
                        if outcome.searched_indexer_ids.contains(indexer_id) {
                            shared.sent_indexer_ids.insert(indexer_id.clone());
                        }
                        if let Some(counts) = outcome.unroutable_by_indexer.get(indexer_id) {
                            shared
                                .unroutable_by_indexer
                                .insert(indexer_id.clone(), counts.clone());
                        }
                        if let Some(count) = outcome.quota_exhausted_by_indexer.get(indexer_id) {
                            shared
                                .quota_exhausted_by_indexer
                                .insert(indexer_id.clone(), *count);
                        }
                    }
                }
                outcome
                    .results
                    .sort_by(crate::catalog::release_search::compare_release_search_results);
            }
        }
    }
    Ok(search_outcome.map(|outcome| StageSearch {
        outcome,
        fresh_search_session_id,
        shared_finalized,
        fresh_indexer_ids: to_query,
        shared_base,
    }))
}

/// [`AppUseCase::search_and_evaluate_subject_with_context`] for a stage whose
/// answers are shared between the title's quality profiles: search through
/// [`search_stage_sharing_answers`], evaluate under the subject's profile,
/// finalize this profile's own search and record coverage when every search
/// behind the answers was finalized.
#[expect(
    clippy::too_many_arguments,
    reason = "the stage search threads the walk session alongside the subject and its scope"
)]
async fn evaluate_stage_sharing_answers(
    app: &AppUseCase,
    session: &mut TitleWalkSession,
    search_title: &Title,
    subject: &crate::acquisition_release_search::ResolvedReleaseSearchSubject,
    caller_label: &str,
    indexers: &HashSet<String>,
    convergence_scope_key: &str,
    background_value: Option<f64>,
    now: &DateTime<Utc>,
) -> AppResult<Vec<IndexerSearchResult>> {
    let Some(mut stage) = search_stage_sharing_answers(
        app,
        session,
        search_title,
        subject,
        caller_label,
        indexers,
        Some(convergence_scope_key),
        background_value.is_some(),
        background_value,
        now,
    )
    .await?
    else {
        return Ok(Vec::new());
    };
    let walk_reads = session.search.reads.clone();
    let local_reads = crate::acquisition::title_reads::TitleCatalogReads::new(&search_title.id);
    let results = app
        .evaluate_search_results_for_subject_with_reads(
            search_title,
            subject,
            std::mem::take(&mut stage.outcome.results),
            background_value.is_none(),
            walk_reads.as_deref().unwrap_or(&local_reads),
        )
        .await?;
    let finalized = match stage.fresh_search_session_id.as_deref() {
        Some(search_session_id) => {
            app.finalize_evaluated_search_session_or_warn(
                search_session_id,
                &results,
                &search_title.id,
            )
            .await
        }
        None => true,
    };
    session.mark_shared_finalized(&stage, finalized);
    if finalized && stage.shared_finalized {
        app.record_search_coverage(
            search_title,
            subject,
            &stage.outcome.complete_indexer_ids,
            &stage.outcome.unsupported_indexer_ids,
        )
        .await;
    }
    Ok(results)
}

#[derive(Clone, Debug)]
struct BackgroundAcquisitionWork {
    target_index: usize,
    kind: BackgroundAcquisitionWorkKind,
}

#[derive(Debug)]
struct BackgroundAcquisitionTitleWork {
    title_id: String,
    ready: VecDeque<BackgroundAcquisitionWork>,
}

/// Order a title's selected targets for the walk: `(season, episode)`
/// ascending, unnumbered last, stable among equals.
///
/// Derived order is the datastore's, and `list_missing_scope_candidates` orders
/// episodes by their random-UUID id — so a 226-episode series walked in derived
/// order reaches the episode an operator is waiting for at a random position.
/// Sorting costs nothing here and makes the walk (and its time-to-first-grab)
/// predictable. It changes only the order; the selected set is untouched.
fn sort_title_work_indices(
    targets: &[crate::acquisition::targets::AcquisitionTarget],
    indices: &mut [usize],
) {
    indices
        .sort_by_key(|index| crate::acquisition::targets::scope_walk_order_key(&targets[*index]));
}

/// A target's season number, when it names a real season (0 is the specials /
/// series-movie bucket and has no season pack of its own).
fn packable_season_for_target(
    target: &crate::acquisition::targets::AcquisitionTarget,
) -> Option<u32> {
    target
        .season_number
        .as_deref()
        .and_then(|value| value.trim().parse::<u32>().ok())
        .filter(|season| *season > 0)
}

/// Build the per-title ready queues: pack stages first, then episode scopes.
///
/// `season_filter` restricts a walk to one season — the shape an operator's
/// season-scoped request asks for. The title-pack stage is dropped in that
/// case: a whole-series release answers for seasons the request never asked
/// about, and committing one would grab far more than was requested.
fn build_background_acquisition_title_work(
    targets: &[crate::acquisition::targets::AcquisitionTarget],
    selected_indices: &[usize],
    season_filter: Option<u32>,
) -> VecDeque<BackgroundAcquisitionTitleWork> {
    let mut title_order = Vec::new();
    let mut indices_by_title = HashMap::<String, Vec<usize>>::new();
    for &target_index in selected_indices {
        if let Some(season) = season_filter
            && targets[target_index]
                .season_number
                .as_deref()
                .and_then(|value| value.trim().parse::<u32>().ok())
                != Some(season)
        {
            continue;
        }
        let title_id = targets[target_index].title_id.clone();
        if !indices_by_title.contains_key(&title_id) {
            title_order.push(title_id.clone());
        }
        indices_by_title
            .entry(title_id)
            .or_default()
            .push(target_index);
    }

    title_order
        .into_iter()
        .filter_map(|title_id| {
            let mut indices = indices_by_title.remove(&title_id)?;
            sort_title_work_indices(targets, &mut indices);
            let mut ready = VecDeque::new();
            let episode_indices = indices
                .iter()
                .copied()
                .filter(|index| targets[*index].media_type == "episode")
                .collect::<Vec<_>>();
            // The title-pack stage doubles as the pack stage for its anchor's
            // season, so the remaining season packs are the seasons it did not
            // already speak for — emitted in ascending season order because
            // `episode_indices` is sorted. Each quality profile has its own
            // title-pack and season-pack stages, anchored on its own first
            // episode scope; a title with main alone has exactly one of each.
            let mut title_pack_indices = Vec::<usize>::new();
            if season_filter.is_none() {
                for &target_index in &episode_indices {
                    let profile_slot = &targets[target_index].profile_slot;
                    if !title_pack_indices
                        .iter()
                        .any(|index| targets[*index].profile_slot == *profile_slot)
                    {
                        title_pack_indices.push(target_index);
                    }
                }
            }
            for &title_pack_index in &title_pack_indices {
                ready.push_back(BackgroundAcquisitionWork {
                    target_index: title_pack_index,
                    kind: BackgroundAcquisitionWorkKind::TitlePack,
                });
            }
            let mut seen_seasons = HashSet::new();
            for target_index in episode_indices {
                let Some(season) = packable_season_for_target(&targets[target_index]) else {
                    continue;
                };
                if !seen_seasons.insert((&targets[target_index].profile_slot, season))
                    || title_pack_indices.contains(&target_index)
                {
                    continue;
                }
                ready.push_back(BackgroundAcquisitionWork {
                    target_index,
                    kind: BackgroundAcquisitionWorkKind::SeasonPack { season },
                });
            }
            ready.extend(
                indices
                    .into_iter()
                    .map(|target_index| BackgroundAcquisitionWork {
                        target_index,
                        kind: BackgroundAcquisitionWorkKind::Scope,
                    }),
            );
            Some(BackgroundAcquisitionTitleWork { title_id, ready })
        })
        .collect()
}

fn episode_ids_for_scope(scope: &SubmissionScope) -> Option<&[String]> {
    match scope {
        SubmissionScope::EpisodeSet { episode_ids } => Some(episode_ids),
        _ => None,
    }
}

async fn recovered_scope_episode_ids(app: &AppUseCase, scope: &SubmissionScope) -> Vec<String> {
    match scope {
        SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
        SubmissionScope::Episode { episode_id } => vec![episode_id.clone()],
        SubmissionScope::Collection { collection_id } => match app
            .services
            .catalog
            .shows
            .list_episodes_for_collection(collection_id)
            .await
        {
            Ok(episodes) => episodes.into_iter().map(|episode| episode.id).collect(),
            Err(error) => {
                warn!(
                    collection_id,
                    error = %error,
                    "series-pack search: failed to expand recovered collection coverage"
                );
                Vec::new()
            }
        },
        SubmissionScope::Title | SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan => {
            Vec::new()
        }
    }
}

/// Put back a standby list that a replacement write cleared but did not
/// refill. `persist_standby_candidates` deletes before it inserts, so every
/// caller that can fail partway needs this.
async fn restore_standby_releases(
    app: &AppUseCase,
    anchor: &AcquisitionScopeState,
    standby_releases: &[PendingRelease],
) {
    let _ = app
        .services
        .workflow
        .pending_releases
        .delete_standby_pending_releases_for_wanted_item(&anchor.id)
        .await;
    for standby in standby_releases {
        if let Err(error) = app
            .services
            .workflow
            .pending_releases
            .insert_pending_release(standby)
            .await
        {
            warn!(
                wanted_item_id = anchor.id.as_str(),
                release = standby.release_title.as_str(),
                error = %error,
                "failed to restore standby candidate"
            );
        }
    }
}

/// Two results that are the same posting from the same indexer.
fn same_indexer_release(left: &IndexerSearchResult, right: &IndexerSearchResult) -> bool {
    left.indexer_id == right.indexer_id && left.guid == right.guid && left.title == right.title
}

fn is_series_pack_candidate(candidate: &IndexerSearchResult) -> bool {
    candidate
        .parsed_release_metadata
        .as_ref()
        .and_then(|parsed| parsed.episode.as_ref())
        .is_some_and(|episode| episode.is_series_pack)
}

/// One title lookup for a whole-series or multi-season release, planned and
/// committed back to back.
///
/// **This lane still commits inline, and deliberately so.** Its runner-ups are
/// persisted against their own anchors the moment a pack is grabbed, and the
/// sibling episode scopes later in the same walk pick a *disjoint* pack up
/// through their saved-candidate walks — which only works because the winner
/// has already claimed its episodes by then. Holding the grab back until the
/// end of the walk would leave those scopes with nothing saved to find, and
/// nothing claimed to exclude the overlapping runner-up by. The lane also runs
/// before any season query, so at the point it decides there is no in-hand
/// episode evidence for it to be ranked against anyway.
///
/// The split into [`plan_series_pack_for_title`] and
/// [`commit_series_pack_proposal`] is kept: deferring this lane later is a
/// matter of moving the second call, not of taking the function apart again.
#[expect(
    clippy::too_many_arguments,
    reason = "the one-shot title lookup needs the cycle search state"
)]
async fn try_series_pack_for_title(
    app: &AppUseCase,
    title: &Title,
    search_title: &Title,
    target: &crate::acquisition::targets::AcquisitionTarget,
    now: &DateTime<Utc>,
    availability: &crate::acquisition::convergence::SchedulerAvailability,
    indexer_hosts: &HashMap<String, String>,
    dl_snapshot: &DownloadClientSnapshot,
    submissions: &[DownloadSubmission],
    tracked_states: &HashMap<
        crate::contracts::ClientJobLocator,
        scryer_domain::TrackedDownloadState,
    >,
    claimed_episode_ids: &HashSet<String>,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    session: &mut TitleWalkSession,
    reads: &crate::acquisition::title_reads::TitleCatalogReads,
    convergence_inputs: &crate::acquisition::convergence::ConvergenceInputMemo,
) -> AppResult<Option<Vec<String>>> {
    let Some(proposal) = plan_series_pack_for_title(
        app,
        title,
        search_title,
        target,
        *now,
        availability,
        indexer_hosts,
        dl_snapshot,
        submissions,
        tracked_states,
        claimed_episode_ids,
        session,
        reads,
        convergence_inputs,
    )
    .await?
    else {
        return Ok(None);
    };
    let GrabProposalCommit::SeriesPack(commit) = &proposal.commit else {
        return Ok(None);
    };
    // The series-pack lane's submissions run inside the standby-recovery walk,
    // which reports an exhausted list rather than the submit error behind it —
    // so this lane contributes no failure count. Every other stage does, and an
    // interactive job that could not submit anywhere sees it from those.
    let episode_ids = commit_series_pack_proposal(
        app,
        title,
        &proposal.ranked_candidates,
        commit,
        &target.profile_slot,
        cycle,
        dl_snapshot,
        now,
        &session.options.initiated_by,
        !session.options.intent.is_interactive(),
        session.release_holds.as_mut(),
    )
    .await?;
    Ok((!episode_ids.is_empty()).then_some(episode_ids))
}

/// Search for a whole-series or multi-season release and, if one qualifies,
/// describe it as a proposal.
///
/// Everything that is a fact about what the indexers hold happens here — the
/// query, the evaluation, the anchor resolution and the coverage record. Only
/// the submission walk is left to the commit half.
#[expect(
    clippy::too_many_arguments,
    reason = "the one-shot title lookup needs the cycle search state"
)]
async fn plan_series_pack_for_title(
    app: &AppUseCase,
    title: &Title,
    search_title: &Title,
    target: &crate::acquisition::targets::AcquisitionTarget,
    now: DateTime<Utc>,
    availability: &crate::acquisition::convergence::SchedulerAvailability,
    indexer_hosts: &HashMap<String, String>,
    dl_snapshot: &DownloadClientSnapshot,
    submissions: &[DownloadSubmission],
    tracked_states: &HashMap<
        crate::contracts::ClientJobLocator,
        scryer_domain::TrackedDownloadState,
    >,
    claimed_episode_ids: &HashSet<String>,
    session: &mut TitleWalkSession,
    reads: &crate::acquisition::title_reads::TitleCatalogReads,
    convergence_inputs: &crate::acquisition::convergence::ConvergenceInputMemo,
) -> AppResult<Option<GrabProposal>> {
    let mut title_subject = app
        .resolve_release_search_subject_for_title(search_title)
        .await?;
    title_subject.submission_scope = SubmissionScope::Title;
    title_subject.profile_slot = target.profile_slot.clone();
    let episodes = match reads.episodes(app).await {
        Ok(episodes) => episodes,
        Err(error) => {
            warn!(
                title_id = title.id.as_str(),
                error = %error,
                "series-pack search: failed to load episodes"
            );
            return Ok(None);
        }
    };
    // Each quality profile judges the title pack alone: only that profile's
    // own files and downloads own an episode.
    let mut owned_episode_ids = match reads.primary_file_cutoffs(app).await {
        Ok(files) => files
            .iter()
            .filter(|file| file.profile_slot == target.profile_slot)
            .filter_map(|file| file.episode_id.clone())
            .collect::<HashSet<_>>(),
        Err(error) => {
            warn!(
                title_id = title.id.as_str(),
                error = %error,
                "series-pack search: failed to load media ownership"
            );
            return Ok(None);
        }
    };
    owned_episode_ids.extend(
        crate::acquisition_coverage::in_flight_series_pack_episode_ids(
            &episodes,
            &target.profile_slot,
            submissions,
            tracked_states,
            dl_snapshot,
        ),
    );
    let eligible_collection_ids =
        crate::acquisition_coverage::eligible_series_pack_collection_ids(&episodes);
    let missing_count = crate::acquisition_coverage::eligible_missing_series_pack_episode_count(
        &episodes,
        &owned_episode_ids,
    );
    // Nothing missing fails every minimum, so it never pays the profile read.
    if eligible_collection_ids.is_empty() || missing_count == 0 {
        return Ok(None);
    }
    let pack_thresholds = match app
        .pack_thresholds_for_walk(
            search_title,
            Some(title_subject.category.as_str()),
            &target.profile_slot,
            convergence_inputs,
        )
        .await
    {
        Ok(thresholds) => thresholds,
        Err(error) => {
            warn!(
                title_id = title.id.as_str(),
                error = %error,
                "series-pack search: failed to resolve quality profile"
            );
            return Ok(None);
        }
    };
    if missing_count < pack_thresholds.min_missing_episodes_for_pack as usize
        || !crate::acquisition_coverage::title_series_pack_missing_ratio_qualifies(
            &episodes,
            &owned_episode_ids,
            pack_thresholds.min_missing_percent_for_series_pack,
        )
    {
        return Ok(None);
    }

    let Some(convergence) = app
        .resolve_series_pack_convergence(search_title, &title_subject, &eligible_collection_ids)
        .await
    else {
        return Ok(None);
    };
    let uncovered = match app
        .uncovered_indexers_for_scope(
            &convergence.scope_key,
            &convergence.facet,
            &convergence.fingerprint,
            &convergence.routed_indexer_ids,
        )
        .await
    {
        Ok(uncovered) => uncovered,
        Err(error) => {
            warn!(
                title_id = title.id.as_str(),
                scope_key = convergence.scope_key.as_str(),
                error = %error,
                "series-pack search: failed to read set coverage; searching all routed indexers"
            );
            convergence.routed_indexer_ids.clone()
        }
    };
    // An interactive walk reads neither gate: the operator asked for this title
    // now, so a converged set is re-asked and admission is left to the
    // scheduler, which bypasses destination cooldown for the interactive lane.
    let intent = session.intent();
    let searchable = if intent.is_interactive() {
        convergence.routed_indexer_ids.clone()
    } else {
        let holds = if uncovered.is_empty() {
            HashMap::new()
        } else {
            app.contained_indexer_holds(
                &convergence.scope_key,
                title_subject.search_facet.as_str(),
                &uncovered,
                now,
            )
            .await
        };
        let uncovered = uncovered
            .into_iter()
            .filter(|indexer_id| !holds.contains_key(indexer_id))
            .collect::<Vec<_>>();
        if uncovered.is_empty()
            || !uncovered.iter().any(|indexer_id| {
                availability.indexer_available(
                    indexer_hosts.get(indexer_id).map(String::as_str),
                    indexer_id,
                )
            })
        {
            return Ok(None);
        }
        uncovered
    };
    if searchable.is_empty() {
        return Ok(None);
    }
    let Some(mut stage) = search_stage_sharing_answers(
        app,
        session,
        search_title,
        &title_subject,
        "background_acquisition_series_pack",
        &searchable.into_iter().collect(),
        Some(convergence.scope_key.as_str()),
        true,
        intent.background_value(target),
        &now,
    )
    .await?
    else {
        return Ok(None);
    };

    let (evaluated_candidates, qualifying_collection_ids) = evaluate_series_pack_candidates(
        app,
        title,
        &title_subject,
        std::mem::take(&mut stage.outcome.results),
        &episodes,
        &owned_episode_ids,
        claimed_episode_ids,
        reads,
        !session.options.intent.is_interactive(),
        convergence.min_missing_percent_for_series_pack,
    )
    .await?;
    // A set answered only from another quality profile's search finalizes
    // nothing of its own; its coverage stands on that search's finalization.
    let finalized = match stage.fresh_search_session_id.as_deref() {
        Some(search_session_id) => {
            app.finalize_evaluated_search_session_or_warn(
                search_session_id,
                &evaluated_candidates,
                &title.id,
            )
            .await
        }
        None => true,
    };
    session.mark_shared_finalized(&stage, finalized);
    let session_finalized = finalized && stage.shared_finalized;

    if evaluated_candidates.is_empty() {
        if session_finalized {
            record_series_pack_search_coverage(
                app,
                &convergence,
                &target.profile_slot,
                &stage.outcome.complete_indexer_ids,
                &stage.outcome.unsupported_indexer_ids,
                &qualifying_collection_ids,
            )
            .await;
        }
        return Ok(None);
    }

    let anchors = series_pack_candidate_anchors(
        app,
        title,
        &target.profile_slot,
        &evaluated_candidates,
        &episodes,
    )
    .await?;
    if session_finalized {
        record_series_pack_search_coverage(
            app,
            &convergence,
            &target.profile_slot,
            &stage.outcome.complete_indexer_ids,
            &stage.outcome.unsupported_indexer_ids,
            &qualifying_collection_ids,
        )
        .await;
    }
    let blocklist = app
        .load_title_release_blocklist_signatures(
            &title.id,
            crate::app_usecase_discovery::search_result_blocklist_keys(&evaluated_candidates),
        )
        .await;

    // Only the *best* candidate's coverage here, not the union across the list.
    //
    // The runner-ups are not this proposal's fallbacks in the usual sense:
    // `persist_series_pack_runner_ups` saves each against its own anchor, and a
    // later episode scope picks a disjoint one up through its saved-candidate
    // walk — that is how two non-overlapping packs are grabbed in one cycle.
    // Declaring the union would suppress exactly those scopes.
    let episode_ids = match evaluated_candidates
        .first()
        .and_then(|candidate| candidate.parsed_release_metadata.as_ref())
    {
        Some(parsed) => {
            let scope =
                crate::acquisition_coverage::resolve_release_coverage(parsed, &episodes, &[], None)
                    .submission_scope();
            let mut episode_ids = recovered_scope_episode_ids(app, &scope).await;
            episode_ids.sort();
            episode_ids.dedup();
            episode_ids
        }
        None => Vec::new(),
    };

    // `evaluate_series_pack_candidates` has already dropped everything the
    // walk would refuse, so the whole ranked list is submittable.
    let eligible = (0..evaluated_candidates.len()).collect();

    Ok(Some(GrabProposal {
        stage: BackgroundAcquisitionWorkKind::TitlePack,
        profile_slot: target.profile_slot.clone(),
        episode_ids,
        season_key: None,
        ranked_candidates: evaluated_candidates,
        eligible,
        commit: GrabProposalCommit::SeriesPack(Box::new(SeriesPackCommit {
            anchors,
            episodes: episodes.to_vec(),
            blocklist,
        })),
    }))
}

/// Submit the winning series-pack proposal, walking its ranked list exactly as
/// the inline lookup used to. Returns the episodes the grab covers.
#[expect(
    clippy::too_many_arguments,
    reason = "the series-pack submission carries the cycle inputs plus its initiator"
)]
async fn commit_series_pack_proposal(
    app: &AppUseCase,
    title: &Title,
    evaluated_candidates: &[IndexerSearchResult],
    commit: &SeriesPackCommit,
    profile_slot: &scryer_domain::ProfileSlot,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    dl_snapshot: &DownloadClientSnapshot,
    now: &DateTime<Utc>,
    initiated_by: &DomainEventActor,
    automatic: bool,
    mut release_holds: Option<&mut ProfileReleaseHolds>,
) -> AppResult<Vec<String>> {
    let SeriesPackCommit {
        anchors,
        episodes,
        blocklist,
    } = commit;
    let failed_routes = cycle.failed_routes();
    let claimed_episode_ids = &cycle.claimed_episode_ids(profile_slot);
    let failed_routes = failed_routes.as_slice();

    for (candidate_index, candidate) in evaluated_candidates.iter().enumerate() {
        let key = crate::app_usecase_discovery::release_search_key(candidate);
        let Some(anchor) = anchors.get(&key) else {
            continue;
        };
        if refuse_release_held_for_other_profile(
            app,
            title,
            anchor,
            candidate,
            release_holds.as_deref(),
            now,
        )
        .await
        {
            continue;
        }
        let preserved_standby = match app
            .services
            .workflow
            .pending_releases
            .list_standby_pending_releases_for_wanted_item(&anchor.id)
            .await
        {
            Ok(standby) => standby,
            Err(error) => {
                warn!(
                    wanted_item_id = anchor.id.as_str(),
                    error = %error,
                    "series-pack search: failed to snapshot anchor standby candidates"
                );
                continue;
            }
        };
        if !persist_standby_candidates(
            app,
            anchor,
            title,
            evaluated_candidates,
            candidate_index,
            now,
            failed_routes,
            blocklist,
            |saved| crate::app_usecase_discovery::release_search_key(saved) == key,
        )
        .await
        {
            restore_standby_releases(app, anchor, &preserved_standby).await;
            continue;
        }

        let Some(candidate_scope) = candidate.parsed_release_metadata.as_ref().map(|parsed| {
            crate::acquisition_coverage::resolve_release_coverage(parsed, episodes, &[], None)
                .submission_scope()
        }) else {
            warn!(
                release = candidate.title.as_str(),
                "series-pack search: evaluated candidate lost parsed metadata"
            );
            restore_standby_releases(app, anchor, &preserved_standby).await;
            continue;
        };
        if let Err(error) = app
            .ensure_acquisition_scope_unpaused(&title.id, &candidate_scope)
            .await
        {
            restore_standby_releases(app, anchor, &preserved_standby).await;
            return Err(error);
        }
        let outcome = try_saved_candidates_holding_releases(
            app,
            anchor,
            SavedCandidateExclusions {
                failed_release_title: None,
                excluded_episode_ids: Some(claimed_episode_ids),
            },
            dl_snapshot,
            now,
            initiated_by,
            if automatic {
                super::pending::PendingGrabTrigger::Automatic
            } else {
                super::pending::PendingGrabTrigger::InteractiveSearch
            },
            release_holds.as_deref_mut(),
        )
        .await;
        let (scope, standby_start, recovered) = match outcome {
            StandbyRecoveryOutcome::Recovered { scope } => (Some(scope), candidate_index + 1, true),
            StandbyRecoveryOutcome::Active { scope, .. } => {
                (Some(scope), candidate_index + 1, false)
            }
            StandbyRecoveryOutcome::Deferred { scope, .. } => (scope, candidate_index, false),
            StandbyRecoveryOutcome::Parked { scope } => {
                let candidate_is_parked = scope.as_ref() == Some(&candidate_scope);
                (
                    scope,
                    if candidate_is_parked {
                        candidate_index + 1
                    } else {
                        candidate_index
                    },
                    false,
                )
            }
            StandbyRecoveryOutcome::Exhausted { .. } => {
                restore_standby_releases(app, anchor, &preserved_standby).await;
                continue;
            }
        };
        if recovered {
            persist_series_pack_runner_ups(
                app,
                title,
                evaluated_candidates,
                standby_start,
                anchors,
                now,
                failed_routes,
                blocklist,
            )
            .await;
        } else {
            restore_standby_releases(app, anchor, &preserved_standby).await;
        }
        return Ok(match scope {
            Some(scope) => recovered_scope_episode_ids(app, &scope).await,
            None => Vec::new(),
        });
    }

    Ok(Vec::new())
}

/// Submit the winning season-pack proposal, walking its ranked list exactly as
/// the inline season stage used to. Returns the episodes the grab covers.
#[expect(
    clippy::too_many_arguments,
    reason = "the relocated pack submission carries the cycle inputs plus its failure tally"
)]
async fn commit_season_pack_proposal(
    app: &AppUseCase,
    title: &Title,
    pack_results: &[IndexerSearchResult],
    eligible: &[usize],
    commit: &SeasonPackCommit,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    now: &DateTime<Utc>,
    failures: &mut GrabFailureTally,
    initiated_by: &DomainEventActor,
    automatic: bool,
    mut release_holds: Option<&mut ProfileReleaseHolds>,
) -> AppResult<Vec<String>> {
    let season_num = commit.season;
    let season_key = commit.season_key.clone();
    let item = &commit.item;
    let episode = &commit.episode;
    let mut failed_routes = cycle.failed_routes();

    'season_pack_candidates: for best_pack_index in eligible.iter().copied() {
        let best_pack = &pack_results[best_pack_index];
        let pack_route = DownloadRouteKey::for_candidate(best_pack)
            .expect("candidate route key always exists, including unknown source kind");
        if failed_routes.contains(&pack_route) {
            continue;
        }
        if cycle.indexer_limit_refused(best_pack.indexer_id.as_deref()) {
            continue;
        }
        if refuse_release_held_for_other_profile(
            app,
            title,
            item,
            best_pack,
            release_holds.as_deref(),
            now,
        )
        .await
        {
            continue;
        }
        let pack_url = best_pack
            .canonical_download_source()
            .map(|(source, _)| source);
        let url_str = pack_url.as_deref().unwrap_or("").to_string();
        if !url_str.is_empty()
            && matches!(
                cycle.claim_submission(pack_route.clone(), &url_str),
                SubmissionClaim::Granted
            )
        {
            let download_cat = app.derive_download_category(&title.facet).await;
            let is_recent = app.is_recent_for_queue_priority(
                best_pack
                    .published_at
                    .as_deref()
                    .or(episode.as_ref().and_then(|item| item.air_date.as_deref()))
                    .or(title.first_aired.as_deref())
                    .or(title.digital_release_date.as_deref()),
            );
            let pack_title = Some(best_pack.title.clone());
            let pack_hint = normalize_release_attempt_hint(pack_url.as_deref());
            let pack_title_norm = normalize_release_name(pack_title.as_deref());
            let pack_password = normalize_release_password(best_pack.password_hint.as_deref());
            let request_signature = normalize_release_selection_signature(
                pack_url.as_deref(),
                pack_title.as_deref(),
                best_pack.source_kind,
            );
            let info_hash_hint = best_pack.info_hash().map(str::to_string);
            let seed_minimums = crate::ReleaseSeedMinimums::from_release_extra(&best_pack.extra);
            let download_id = scryer_domain::download_identity::DownloadId::new();
            let submission_scope =
                collection_download_submission_scope_for_wanted_item(item, episode.as_ref());
            app.ensure_acquisition_scope_unpaused(&title.id, &submission_scope)
                .await?;

            let release_listing_json = ReleaseListingSnapshot::json_for_candidate(best_pack, *now);
            let canonical_result = app
                .submit_canonical_download(CanonicalDownloadSubmissionIntent {
                    automatic,
                    http_release: best_pack.http.as_deref().cloned(),
                    request: DownloadClientAddRequest {
                        http: None,
                        title: title.clone(),
                        search_facet: None,
                        purpose: crate::DownloadSubmissionPurpose::Standard,
                        download_id: Some(download_id),
                        source_hint: pack_url.clone(),
                        staged_nzb: None,
                        resolved_download_artifact: None,
                        source_kind: best_pack.source_kind,
                        source_title: pack_title.clone(),
                        source_password: pack_password.clone(),
                        category: Some(download_cat),
                        queue_priority: None,
                        download_directory: None,
                        release_title: Some(best_pack.title.clone()),
                        indexer_name: Some(best_pack.source.clone()),
                        indexer_id: best_pack.indexer_id.clone(),
                        info_hash_hint: info_hash_hint.clone(),
                        seed_goal_ratio: None,
                        seed_goal_seconds: None,
                        seed_never_remove: false,
                        tracker_min_seed_ratio: seed_minimums.min_seed_ratio,
                        tracker_min_seed_time_minutes: seed_minimums.min_seed_time_minutes,
                        season_pack_seed_ratio: seed_minimums.season_pack_seed_ratio,
                        season_pack_seed_time_minutes: seed_minimums.season_pack_seed_time_minutes,
                        is_recent,
                        season_pack: Some(true),
                        pinned_download_client_id: None,
                    },
                    scope: submission_scope.clone(),
                    conflict_policy: SubmissionConflictPolicy::Skip,
                    request_signature: request_signature.clone(),
                    source_provider_name: Some(best_pack.source.clone()),
                    release_size_bytes: best_pack.size_bytes,
                    release_listing_json: release_listing_json.clone(),
                    profile_slot: item.profile_slot.clone(),
                })
                .await;

            let grab_indexer = app
                .grab_indexer_name(
                    best_pack.indexer_id.as_deref(),
                    Some(best_pack.source.as_str()),
                )
                .await;
            record_grab_submission_outcome(
                GrabTrigger::SeasonPack,
                &title.facet,
                grab_indexer.as_deref(),
                &canonical_result,
            );

            let canonical_submission = match canonical_result {
                Ok(CanonicalDownloadSubmissionOutcome::Accepted(submission)) => Ok(submission),
                Ok(
                    CanonicalDownloadSubmissionOutcome::Conflict(_)
                    | CanonicalDownloadSubmissionOutcome::Deferred,
                ) => {
                    break 'season_pack_candidates;
                }
                Ok(CanonicalDownloadSubmissionOutcome::HeldForOtherProfile) => {
                    record_release_decisions(
                        app,
                        item,
                        title,
                        &[(
                            best_pack,
                            ReleaseAutoDecisionCode::HeldForOtherProfile,
                            None,
                        )],
                        now,
                    )
                    .await;
                    continue 'season_pack_candidates;
                }
                Err(error) => Err(error),
            };

            match canonical_submission {
                Ok(canonical_submission) => {
                    let newly_submitted = canonical_submission.newly_submitted;
                    let grab = canonical_submission.grab;
                    let download_job_id = grab.job_id.clone();
                    if newly_submitted {
                        app.record_indexer_grab(
                            best_pack.indexer_id.as_deref(),
                            grab_indexer.as_deref(),
                        );
                    }
                    cycle.mark_submitted(&url_str);
                    cycle.mark_season_pack_grabbed(&season_key);
                    if let Some(holds) = release_holds.as_deref_mut() {
                        holds.hold(best_pack, &item.profile_slot);
                    }
                    let _ = app
                        .services
                        .workflow
                        .release_attempts
                        .record_release_attempt(
                            Some(title.id.clone()),
                            pack_hint,
                            pack_title_norm,
                            ReleaseDownloadAttemptOutcome::Success,
                            None,
                            pack_password,
                        )
                        .await;
                    let mut grabbed_episode_ids = match &submission_scope {
                        SubmissionScope::Episode { episode_id } => {
                            vec![episode_id.clone()]
                        }
                        SubmissionScope::EpisodeSet { episode_ids } => episode_ids.clone(),
                        SubmissionScope::Collection { collection_id } => app
                            .services
                            .catalog
                            .shows
                            .list_episodes_for_collection(collection_id)
                            .await
                            .map_or_default(|episodes| {
                                episodes.into_iter().map(|episode| episode.id).collect()
                            }),
                        SubmissionScope::Title
                        | SubmissionScope::SeriesMovie { .. }
                        | SubmissionScope::Orphan => Vec::new(),
                    };
                    // Claim what was declared: the arbitration's conflict test
                    // reads these actual claims, and a claim narrower than the
                    // season-wide declaration would let a covered episode
                    // proposal commit on top of this pack.
                    grabbed_episode_ids.extend(commit.season_episode_ids.iter().cloned());
                    grabbed_episode_ids.sort();
                    grabbed_episode_ids.dedup();
                    let covered_wanted_item_ids = app
                        .covered_wanted_item_ids_for_submission_scope(
                            &title.id,
                            &submission_scope,
                            &item.profile_slot,
                            &item.id,
                        )
                        .await?;
                    let grabbed_json = serde_json::json!({
                        "title": best_pack.title,
                        "score": best_pack
                            .quality_profile_decision
                            .as_ref()
                            .map_or_default(|decision| decision.preference_score),
                        "grabbed_at": now.to_rfc3339(),
                    "download_id": grab.download_id,
                        "season_pack": true,
                        "source_provider": best_pack.source.clone(),
                        "release_listing_json": release_listing_json,
                    })
                    .to_string();
                    app.services
                        .workflow
                        .acquisition_state
                        .commit_successful_grab(&SuccessfulGrabCommit {
                            wanted_item_id: item.id.clone(),
                            covered_wanted_item_ids,
                            grabbed_release: grabbed_json,
                            last_search_at: Some(now.to_rfc3339()),
                            grabbed_pending_release_id: None,
                            grabbed_at: Some(now.to_rfc3339()),
                        })
                        .await?;
                    let pack_blocklist = app
                        .load_title_release_blocklist_signatures(
                            &title.id,
                            crate::app_usecase_discovery::search_result_blocklist_keys(
                                pack_results,
                            ),
                        )
                        .await;
                    persist_standby_candidates(
                        app,
                        item,
                        title,
                        pack_results,
                        best_pack_index + 1,
                        now,
                        &failed_routes,
                        &pack_blocklist,
                        |candidate| candidate_is_season_pack_for_season(candidate, season_num),
                    )
                    .await;
                    let pack_score = best_pack
                        .quality_profile_decision
                        .as_ref()
                        .map_or_default(|d| d.preference_score);
                    let mut grab_meta = HashMap::new();
                    grab_meta.insert("title_name".to_string(), serde_json::json!(title.name));
                    grab_meta.insert(
                        "release_title".to_string(),
                        serde_json::json!(best_pack.title),
                    );
                    grab_meta.insert("indexer".to_string(), serde_json::json!(best_pack.source));
                    grab_meta.insert("score".to_string(), serde_json::json!(pack_score));
                    let release_facts = app
                        .grabbed_release_facts(
                            &best_pack.title,
                            best_pack.parsed_release_metadata.as_deref(),
                            best_pack.size_bytes,
                            best_pack.source_kind,
                            grab_indexer.clone(),
                            grab.client_id.as_deref(),
                        )
                        .await
                        .with_scoring(crate::quality::grab_scoring::from_listing(
                            best_pack.release_listing_json.as_deref(),
                        ));
                    let _ = app
                        .append_domain_event(new_title_domain_event(
                            initiated_by.clone(),
                            title,
                            DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                                title: title_context_snapshot(title),
                                source_title: Some(best_pack.title.clone()),
                                source_hint: Some(best_pack.source.clone()),
                                source_provider: Some(best_pack.source.clone()),
                                download_id: Some(download_job_id),
                                episode_ids: grabbed_episode_ids.clone(),
                                release_facts: Some(release_facts),
                                profile_slot: item.profile_slot.clone(),
                            }),
                        ))
                        .await;
                    info!(
                        title = title.name.as_str(),
                        season = season_num,
                        release = best_pack.title.as_str(),
                        "season pack grabbed; skipping individual episode searches for this season"
                    );
                    return Ok(grabbed_episode_ids);
                }
                Err(err) if err.is_indexer_monthly_limit_refusal() => {
                    // Nothing was sent, so this says nothing about the pack:
                    // no attempt row, no blocklist entry, no failed job. The
                    // indexer's other packs are passed over for the rest of
                    // the cycle and the next candidate is tried.
                    cycle.mark_indexer_limit_refused(best_pack.indexer_id.as_deref());
                    info!(
                        title = title.name.as_str(),
                        season = season_num,
                        indexer_id = ?best_pack.indexer_id,
                        reason = err.reason().unwrap_or_default(),
                        "season pack grab refused by the indexer's monthly limit; trying other indexers"
                    );
                }
                Err(err) => {
                    let submit_unavailable = is_download_submit_unavailable_error(&err);
                    let ambiguous = err.is_download_submit_ambiguous();
                    // An ambiguous submit may well have been accepted, so it is
                    // not counted against the job; every other shape is.
                    if !ambiguous {
                        failures.record(&err);
                    }
                    if submit_unavailable && !failed_routes.contains(&pack_route) {
                        failed_routes.push(pack_route.clone());
                        cycle.mark_failed_route(pack_route.clone());
                    }
                    if ambiguous {
                        cycle.mark_submitted(&url_str);
                        cycle.mark_season_pack_viable(&season_key);
                    } else if !submit_unavailable {
                        cycle.clear_season_pack_viable(&season_key);
                    }
                    warn!(
                        title = title.name.as_str(),
                        season = season_num,
                        error = %err,
                        retry_alternate_route = submit_unavailable,
                        "season pack grab failed"
                    );
                    // Transient (client unavailable) and ambiguous
                    // (request may have been accepted) submits are
                    // deferred: Pending attempt, never blocklisted.
                    // Only a definitive failure burns the pack.
                    let source_gone = err.is_download_source_gone();
                    let defer = submit_unavailable || ambiguous || source_gone;
                    let _ = app
                        .services
                        .workflow
                        .release_attempts
                        .record_release_attempt(
                            Some(title.id.clone()),
                            pack_hint.clone(),
                            pack_title_norm.clone(),
                            if defer {
                                ReleaseDownloadAttemptOutcome::Pending
                            } else {
                                ReleaseDownloadAttemptOutcome::Failed
                            },
                            Some(err.to_string()),
                            pack_password,
                        )
                        .await;
                    if !defer
                        && let Some(release_name) = pack_title_norm
                        && let Err(error) = app
                            .services
                            .workflow
                            .blocklist_repo
                            .block(&NewBlocklistEntry {
                                title_id: title.id.clone(),
                                release_name,
                                indexer_id: best_pack.indexer_id.clone().unwrap_or_default(),
                                info_hash: best_pack.info_hash().map(str::to_string),
                                reason: Some(format!("season pack grab failed: {err}")),
                            })
                            .await
                    {
                        warn!(
                            error = %error,
                            title_id = title.id.as_str(),
                            release = best_pack.title.as_str(),
                            "failed to persist blocklist entry for failed season pack grab"
                        );
                    }
                    if !submit_unavailable {
                        break 'season_pack_candidates;
                    }
                }
            }
        }
    }

    Ok(Vec::new())
}

#[expect(
    clippy::too_many_arguments,
    reason = "pack evaluation weighs the candidates against the episode, owned and claimed sets of one title"
)]
async fn evaluate_series_pack_candidates(
    app: &AppUseCase,
    title: &Title,
    title_subject: &crate::acquisition_release_search::ResolvedReleaseSearchSubject,
    candidates: Vec<IndexerSearchResult>,
    episodes: &[Episode],
    owned_episode_ids: &HashSet<String>,
    claimed_episode_ids: &HashSet<String>,
    reads: &crate::acquisition::title_reads::TitleCatalogReads,
    automatic: bool,
    min_missing_percent: u32,
) -> AppResult<(Vec<IndexerSearchResult>, HashSet<String>)> {
    let mut groups = HashMap::<Vec<String>, Vec<(usize, IndexerSearchResult)>>::new();
    let mut collection_ids = HashSet::new();

    for (rank, candidate) in candidates.into_iter().enumerate() {
        if !is_series_pack_candidate(&candidate) {
            continue;
        }
        let Some(parsed) = candidate.parsed_release_metadata.as_ref() else {
            continue;
        };
        if !crate::acquisition_coverage::series_pack_missing_ratio_qualifies(
            parsed,
            episodes,
            owned_episode_ids,
            min_missing_percent,
        ) {
            continue;
        }

        collection_ids.extend(crate::acquisition_coverage::series_pack_collection_ids(
            parsed, episodes,
        ));
        let scope =
            crate::acquisition_coverage::resolve_release_coverage(parsed, episodes, &[], None)
                .submission_scope();
        let Some(mut episode_ids) = episode_ids_for_scope(&scope).map(<[String]>::to_vec) else {
            continue;
        };
        episode_ids.sort();
        episode_ids.dedup();
        if episode_ids
            .iter()
            .any(|episode_id| claimed_episode_ids.contains(episode_id))
        {
            continue;
        }
        groups
            .entry(episode_ids)
            .or_default()
            .push((rank, candidate));
    }

    let mut evaluated = Vec::new();
    for (episode_ids, ranked_candidates) in groups {
        let mut ranks_by_key = HashMap::new();
        let mut candidates = Vec::with_capacity(ranked_candidates.len());
        for (rank, candidate) in ranked_candidates {
            ranks_by_key.insert(
                crate::app_usecase_discovery::release_search_key(&candidate),
                rank,
            );
            candidates.push(candidate);
        }

        let mut scoped_subject = title_subject.clone();
        scoped_subject.submission_scope = SubmissionScope::EpisodeSet { episode_ids };
        for candidate in app
            .evaluate_search_results_for_subject_with_missing_history(
                title,
                &scoped_subject,
                candidates,
                false,
                reads,
                automatic,
            )
            .await?
        {
            let key = crate::app_usecase_discovery::release_search_key(&candidate);
            if let Some(rank) = ranks_by_key.remove(&key) {
                evaluated.push((rank, candidate));
            }
        }
    }

    evaluated.sort_by_key(|(rank, _)| *rank);
    Ok((
        evaluated
            .into_iter()
            .filter(|(_, candidate)| {
                matches!(
                    annotated_auto_decision_code(candidate),
                    ReleaseAutoDecisionCode::Eligible
                        | ReleaseAutoDecisionCode::PendingDelay
                        | ReleaseAutoDecisionCode::AlreadyActive
                )
            })
            .map(|(_, candidate)| candidate)
            .collect(),
        collection_ids,
    ))
}

async fn series_pack_candidate_anchors(
    app: &AppUseCase,
    title: &Title,
    profile_slot: &scryer_domain::ProfileSlot,
    candidates: &[IndexerSearchResult],
    episodes: &[Episode],
) -> AppResult<HashMap<String, AcquisitionScopeState>> {
    let states = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(&title.id))
        .await?;
    // Anchors are the pack's quality profile's own episode scopes.
    let mut states_by_episode = states
        .into_iter()
        .filter(|state| state.profile_slot == *profile_slot)
        .filter_map(|state| {
            state
                .episode_id
                .clone()
                .map(|episode_id| (episode_id, state))
        })
        .collect::<HashMap<_, _>>();
    let mut anchors = HashMap::new();

    for candidate in candidates {
        let Some(parsed) = candidate.parsed_release_metadata.as_ref() else {
            continue;
        };
        let scope =
            crate::acquisition_coverage::resolve_release_coverage(parsed, episodes, &[], None)
                .submission_scope();
        let Some(anchor_episode_id) =
            episode_ids_for_scope(&scope).and_then(|episode_ids| episode_ids.first())
        else {
            continue;
        };
        let anchor = if let Some(anchor) = states_by_episode.get(anchor_episode_id).cloned() {
            anchor
        } else {
            let Some(anchor_episode) = episodes
                .iter()
                .find(|episode| episode.id == *anchor_episode_id)
            else {
                continue;
            };
            let mut anchor = app.new_wanted_state_view(
                title,
                "episode",
                Some(anchor_episode.id.clone()),
                anchor_episode.collection_id.clone(),
                None,
                anchor_episode.season_number.clone(),
            );
            anchor.profile_slot = profile_slot.clone();
            anchor.id = app
                .services
                .workflow
                .acquisition_scope_states
                .ensure_acquisition_scope_state(&anchor)
                .await?;
            states_by_episode.insert(anchor_episode.id.clone(), anchor.clone());
            anchor
        };
        anchors.insert(
            crate::app_usecase_discovery::release_search_key(candidate),
            anchor,
        );
    }

    Ok(anchors)
}

#[expect(
    clippy::too_many_arguments,
    reason = "series-pack runner-ups retain their exact covered anchor and global rank"
)]
async fn persist_series_pack_runner_ups(
    app: &AppUseCase,
    title: &Title,
    candidates: &[IndexerSearchResult],
    start_index: usize,
    anchors: &HashMap<String, AcquisitionScopeState>,
    now: &DateTime<Utc>,
    failed_routes: &[DownloadRouteKey],
    blocklist: &crate::app_usecase_discovery::TitleReleaseBlocklistSignatures,
) {
    let mut anchor_ids = candidates
        .iter()
        .skip(start_index)
        .filter_map(|candidate| {
            anchors.get(&crate::app_usecase_discovery::release_search_key(candidate))
        })
        .map(|anchor| anchor.id.clone())
        .collect::<Vec<_>>();
    anchor_ids.sort();
    anchor_ids.dedup();

    for anchor_id in anchor_ids {
        let Some(anchor) = anchors.values().find(|anchor| anchor.id == anchor_id) else {
            continue;
        };
        persist_standby_candidates(
            app,
            anchor,
            title,
            candidates,
            start_index,
            now,
            failed_routes,
            blocklist,
            |candidate| {
                anchors
                    .get(&crate::app_usecase_discovery::release_search_key(candidate))
                    .is_some_and(|candidate_anchor| candidate_anchor.id == anchor_id)
            },
        )
        .await;
    }
}

async fn record_series_pack_search_coverage(
    app: &AppUseCase,
    convergence: &crate::acquisition::convergence::ScopeConvergence,
    profile_slot: &scryer_domain::ProfileSlot,
    fired_indexer_ids: &[String],
    unsupported_indexer_ids: &[String],
    collection_ids: &HashSet<String>,
) {
    app.record_convergence_coverage(convergence, fired_indexer_ids, unsupported_indexer_ids)
        .await;
    for collection_id in collection_ids {
        let Some(scope_key) =
            crate::acquisition::convergence::series_pack_collection_scope_key(collection_id)
        else {
            continue;
        };
        let mut collection_convergence = convergence.clone();
        collection_convergence.scope_key = profile_slot.scope_key(&scope_key);
        app.record_convergence_coverage(
            &collection_convergence,
            fired_indexer_ids,
            unsupported_indexer_ids,
        )
        .await;
    }
}

/// The coverage keys a title walk's gates will ask about: each stage's own
/// scope, and the season collection its pack stage converges on.
fn walk_coverage_scope_keys(
    title_work: &BackgroundAcquisitionTitleWork,
    targets: &[crate::acquisition::targets::AcquisitionTarget],
    context: &BackgroundAcquisitionTitleContext,
) -> Vec<String> {
    let mut keys = Vec::new();
    for work in &title_work.ready {
        let target = &targets[work.target_index];
        keys.push(target.scope_key.clone());
        let collection_id = target.collection_id.as_deref().or_else(|| {
            target
                .episode_id
                .as_deref()
                .and_then(|episode_id| context.episodes_by_id.get(episode_id))
                .and_then(|episode| episode.collection_id.as_deref())
        });
        if let Some(key) = collection_id.and_then(|collection_id| {
            crate::acquisition::convergence::convergence_scope_key(
                &SubmissionScope::Collection {
                    collection_id: collection_id.to_string(),
                },
                &target.title_id,
            )
        }) {
            keys.push(target.profile_slot.scope_key(&key));
        }
    }
    keys
}

struct BackgroundAcquisitionTitleContext {
    title: scryer_domain::Title,
    episodes_by_id: HashMap<String, scryer_domain::Episode>,
    /// The title's catalog and media-file reads for the length of this walk.
    /// Every due scope of the title is evaluated against the same rows, so
    /// they are read once per walk rather than once per scope.
    reads: Arc<crate::acquisition::title_reads::TitleCatalogReads>,
    submissions: Vec<DownloadSubmission>,
    tracked_states:
        HashMap<crate::contracts::ClientJobLocator, scryer_domain::TrackedDownloadState>,
    /// The title-level convergence inputs (required audio languages, routed
    /// indexers) for the length of this walk. Every stage resolves its
    /// convergence coordinates before the coverage gate, and most stages stop
    /// there, so these are read once per walk rather than once per stage.
    convergence_inputs: crate::acquisition::convergence::ConvergenceInputMemo,
}

impl BackgroundAcquisitionTitleContext {
    async fn load(app: &AppUseCase, title: scryer_domain::Title) -> AppResult<Self> {
        let episodes = app
            .services
            .catalog
            .shows
            .list_episodes_for_title(&title.id)
            .await?;
        let submission_guard = app
            .runtime
            .acquisition
            .download_submission_guards
            .acquire_title(&title.id)
            .await;
        let submissions = app
            .services
            .workflow
            .download_submissions
            .list_for_title(&title.id)
            .await?;
        if app
            .services
            .workflow
            .download_submissions
            .list_active_unbound_for_title(&title.id)
            .await?
            .is_empty()
        {
            app.runtime
                .acquisition
                .download_submission_guards
                .prime_title_state(&title.id, submissions.clone(), episodes.clone());
        } else {
            app.runtime
                .acquisition
                .download_submission_guards
                .clear_title_state(&title.id);
        }
        drop(submission_guard);
        let submission_identities = submissions
            .iter()
            .map(crate::contracts::ClientJobLocator::from_submission)
            .collect::<Vec<_>>();
        let tracked_states = app
            .services
            .workflow
            .download_submissions
            .list_identity_tracked_states_for_client_items(&submission_identities)
            .await?
            .into_iter()
            .filter_map(|(identity, state)| {
                scryer_domain::TrackedDownloadState::from_str_opt(&state)
                    .map(|state| (identity, state))
            })
            .collect();

        let reads =
            crate::acquisition::title_reads::TitleCatalogReads::with_episodes(&title.id, episodes);
        let episodes_by_id = reads
            .episodes(app)
            .await?
            .iter()
            .map(|episode| (episode.id.clone(), episode.clone()))
            .collect();
        Ok(Self {
            title,
            episodes_by_id,
            reads: Arc::new(reads),
            submissions,
            tracked_states,
            convergence_inputs: Default::default(),
        })
    }
}

/// Walk one title through the staged acquisition pipeline: the title-pack
/// stage, then each season's pack stage, then the episode scopes — in that
/// order and in `(season, episode)` order within the scopes.
///
/// `options.intent` decides which economy gates apply (see
/// [`AcquisitionWalkIntent`]); everything else — the stages, the proposals, the
/// end-of-walk arbitration — is identical for both callers. `on_stage` is
/// invoked after each work item so an interactive job can report progress at
/// stage-and-scope granularity.
#[expect(
    clippy::too_many_arguments,
    reason = "one title coordinator owns the cycle-wide acquisition inputs"
)]
async fn process_background_acquisition_title<F>(
    app: &AppUseCase,
    title: scryer_domain::Title,
    mut title_work: BackgroundAcquisitionTitleWork,
    targets: &[crate::acquisition::targets::AcquisitionTarget],
    now: &DateTime<Utc>,
    availability: &crate::acquisition::convergence::SchedulerAvailability,
    indexer_hosts: &HashMap<String, String>,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    season_due_counts: &HashMap<(String, u32), usize>,
    dl_snapshot: &DownloadClientSnapshot,
    options: TitleWalkOptions,
    mut on_stage: F,
) -> AppResult<TitleWalkStats>
where
    F: FnMut(&BackgroundAcquisitionWorkKind, &crate::acquisition::targets::AcquisitionTarget),
{
    let started = std::time::Instant::now();
    let intent = options.intent;
    let mut options = options;
    let context = BackgroundAcquisitionTitleContext::load(app, title).await?;
    if let Some(slots) = options.profile_slots.take() {
        context
            .convergence_inputs
            .seed_profile_slots(&context.title.id, slots.clone());
        context.reads.seed_effective_profile_slots(slots);
    }
    if !intent.is_interactive() {
        // Only the machine sweep reads coverage, and most of its stages stop at
        // the gate: read every stage's receipts in one round-trip.
        app.load_walk_coverage(
            &context.convergence_inputs,
            walk_coverage_scope_keys(&title_work, targets, &context),
        )
        .await;
    }
    let mut session = TitleWalkSession::new(options);
    if title_work
        .ready
        .iter()
        .any(|work| !targets[work.target_index].profile_slot.is_main())
    {
        session.shared_scope_searches = Some(HashMap::new());
        session.release_holds = Some(ProfileReleaseHolds::default());
    }
    session.search.reads = Some(Arc::clone(&context.reads));
    session.search.rss_yield = session.options.rss_yield.clone();
    // A title stops for the cycle's deadline or its own search budget only
    // after it has walked a scope, so a resumed title always gets further than
    // its pack stages and the backlog keeps moving.
    let mut scopes_walked = 0usize;

    while let Some(work) = title_work.ready.pop_front() {
        if session.options.cancellation.is_cancelled() {
            debug!(
                title_id = title_work.title_id.as_str(),
                "acquisition title walk cancelled"
            );
            break;
        }
        if (scopes_walked > 0
            || session
                .options
                .rss_yield
                .as_ref()
                .is_some_and(|token| token.is_cancelled()))
            && let Some(stop) = session.options.stop_reason(&session.stats)
        {
            // In-flight work has finished; nothing further is admitted. The
            // scopes left in the queue go back on the cycle's cursor.
            title_work.ready.push_front(work);
            session.stats.unwalked_target_indices = title_work
                .ready
                .iter()
                .filter(|work| matches!(work.kind, BackgroundAcquisitionWorkKind::Scope))
                .map(|work| work.target_index)
                .collect();
            session.stats.stopped = Some(stop);
            break;
        }
        let target = &targets[work.target_index];
        let pack_stage_only = !matches!(work.kind, BackgroundAcquisitionWorkKind::Scope);
        debug!(
            title_id = title_work.title_id.as_str(),
            scope_key = target.scope_key.as_str(),
            work = ?work.kind,
            "background acquisition target work started"
        );
        if let Err(error) = process_single_target(
            app,
            target,
            now,
            availability,
            indexer_hosts,
            cycle,
            season_due_counts,
            dl_snapshot,
            &context,
            pack_stage_only,
            &mut session,
        )
        .await
        {
            if error.is_canceled() && session.options.cancellation.is_cancelled() {
                // The query this stage was waiting on was cut short by the
                // walk's own cancellation; the loop stops at the top.
                debug!(
                    scope_key = target.scope_key.as_str(),
                    title_id = target.title_id.as_str(),
                    "acquisition title walk cancelled during a stage"
                );
                continue;
            }
            warn!(
                scope_key = target.scope_key.as_str(),
                title_id = target.title_id.as_str(),
                error = %error,
                "failed to process background acquisition target"
            );
            metrics::counter!("scryer_background_acquisition_target_work_total", "outcome" => "failed")
                .increment(1);
        } else {
            metrics::counter!("scryer_background_acquisition_target_work_total", "outcome" => "completed")
                .increment(1);
        }

        if session.search.interrupted {
            title_work.ready.push_front(work);
            session.stats.unwalked_target_indices = title_work
                .ready
                .iter()
                .filter(|work| matches!(work.kind, BackgroundAcquisitionWorkKind::Scope))
                .map(|work| work.target_index)
                .collect();
            session.stats.stopped = Some(WalkStopReason::RssPriority);
            break;
        }

        match work.kind {
            BackgroundAcquisitionWorkKind::TitlePack => {
                let title_key = profile_title_key(&title_work.title_id, &target.profile_slot);
                cycle.complete_title_pack_stage(&title_key);
                if let Some(season) = target
                    .season_number
                    .as_deref()
                    .and_then(|value| value.parse::<u32>().ok())
                {
                    cycle.complete_season_pack_stage(&(title_key, season));
                }
            }
            BackgroundAcquisitionWorkKind::SeasonPack { season } => {
                cycle.complete_season_pack_stage(&(
                    profile_title_key(&title_work.title_id, &target.profile_slot),
                    season,
                ));
            }
            BackgroundAcquisitionWorkKind::Scope => scopes_walked += 1,
        }

        session.stats.stages += 1;
        on_stage(&work.kind, target);
        if session
            .stats
            .stages
            .is_multiple_of(ACQUISITION_SLICE_YIELD_INTERVAL)
        {
            tokio::task::yield_now().await;
        }
    }

    // Every stage has had its say; the arbitration point is the end of the
    // sequential walk, in the same future that built the proposals.
    let proposals = std::mem::take(&mut session.proposals);
    session.stats.proposals = proposals.len();
    let mut stats = std::mem::take(&mut session.stats);
    let (committed, set_aside) = arbitrate_and_commit_title_grabs(
        app,
        &context.title,
        proposals,
        session.release_holds.take(),
        cycle,
        dl_snapshot,
        now,
        &mut stats,
        &session.options.cancellation,
        &session.options.initiated_by,
        !session.options.intent.is_interactive(),
    )
    .await;
    session.stats = stats;
    session.stats.committed = committed;
    session.stats.set_aside = set_aside;

    // One line per title walk. The debug! lines above narrate the steps; this
    // is the shape of the whole pass, which is what an operator reading a slow
    // cycle actually needs.
    tracing::debug!(
        title_id = context.title.id.as_str(),
        title_name = context.title.name.as_str(),
        intent = intent.as_str(),
        season_filter = session.options.season_filter,
        stages = session.stats.stages,
        queries = session.stats.queries,
        inline_grabs = session.stats.inline_grabs,
        proposals = session.stats.proposals,
        committed = session.stats.committed,
        set_aside = session.stats.set_aside,
        failed = session.stats.failed,
        stopped = session.stats.stopped.map(WalkStopReason::as_str),
        unwalked_scopes = session.stats.unwalked_target_indices.len(),
        elapsed_ms = started.elapsed().as_millis() as u64,
        "acquisition title walk complete"
    );

    Ok(session.stats)
}

/// One step of an interactive title walk, for the job's progress rows.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct AcquisitionWalkProgress {
    /// Work items in this walk: pack stages plus episode scopes. Known before
    /// the first stage runs, so the job's total is right from the start.
    pub total: usize,
    /// Work items finished.
    pub processed: usize,
    /// What the walk is on — `"Series pack"`, `"Season 2 pack"`, `"S02E05"`.
    pub stage_label: String,
}

/// A human label for one work item, for the job's `current_title` field.
fn acquisition_walk_stage_label(
    title_name: &str,
    kind: &BackgroundAcquisitionWorkKind,
    target: &crate::acquisition::targets::AcquisitionTarget,
) -> String {
    match kind {
        BackgroundAcquisitionWorkKind::TitlePack => format!("{title_name} — series pack"),
        BackgroundAcquisitionWorkKind::SeasonPack { season } => {
            format!("{title_name} — season {season} pack")
        }
        BackgroundAcquisitionWorkKind::Scope => match (
            target.season_number.as_deref(),
            target.episode_number.as_deref(),
        ) {
            (Some(season), Some(episode)) => format!("{title_name} — S{season}E{episode}"),
            (Some(season), None) => format!("{title_name} — season {season}"),
            _ => title_name.to_string(),
        },
    }
}

/// Run one title — optionally one season of it — through the same staged walk
/// the convergence cycle runs, under interactive intent.
///
/// This is the whole point of the intent split: an operator's title-scoped
/// search used to expand to one `queue_best_release` per missing episode, which
/// resolves an episode subject only. It grabbed S01E01 in milliseconds without
/// ever asking whether a season or series pack existed — the exact invariant the
/// background walk's stage order protects — and then spent minutes on the rest
/// of the season one episode at a time. Running the staged walk instead keeps
/// one rule for both callers: every pack proposal exists before any episode
/// scope runs, and the arbitration at the end of the walk decides between them.
///
/// `scope_keys` is the set the *request* resolved to. It has to be applied here
/// rather than re-derived, because a request narrows by wanted kind, facet,
/// library and season, and the derivation does not: a "search cutoff-unmet for
/// this title" request that walked every derived target would search the
/// title's missing scopes too. The pack stages are then built from the
/// restricted set, so they speak only for scopes the request asked about.
/// `None` walks everything derived for the title.
///
/// The per-title walk lock is taken by *waiting*, unlike the cycle's
/// `try_acquire`: the operator asked for this title, and a pass over it is
/// bounded — but only in the sense that it finishes. A cycle pass over a
/// several-hundred-episode title with inline episode queries can take minutes,
/// so the wait is reported as its own progress step rather than pretending to be
/// instant. Holding the lock is what lets this walk use its own coordinator —
/// two walks over one title would each hold their own claim set and could both
/// commit a pack.
#[cfg(test)]
pub(crate) async fn run_interactive_title_acquisition_walk<F>(
    app: &AppUseCase,
    title_id: &str,
    season_filter: Option<u32>,
    scope_keys: Option<&HashSet<String>>,
    cancellation: tokio_util::sync::CancellationToken,
    on_progress: F,
) -> AppResult<TitleWalkStats>
where
    F: FnMut(AcquisitionWalkProgress),
{
    run_interactive_title_acquisition_walk_with_monitoring(
        app,
        title_id,
        season_filter,
        scope_keys,
        true,
        DomainEventActor::system(),
        cancellation,
        on_progress,
    )
    .await
}

#[allow(clippy::too_many_arguments)]
pub(crate) async fn run_interactive_title_acquisition_walk_with_monitoring<F>(
    app: &AppUseCase,
    title_id: &str,
    season_filter: Option<u32>,
    scope_keys: Option<&HashSet<String>>,
    respect_title_monitoring: bool,
    initiated_by: DomainEventActor,
    cancellation: tokio_util::sync::CancellationToken,
    mut on_progress: F,
) -> AppResult<TitleWalkStats>
where
    F: FnMut(AcquisitionWalkProgress),
{
    if !respect_title_monitoring {
        if app.location_owned_title_ids().await?.contains(title_id) {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::TitleBeingMovedSearchUnavailable,
                "This title is being moved. Search is available when the move finishes.",
            ));
        }
        let excluded = app.non_wanted_state_scope_keys().await?;
        if scope_keys
            .is_some_and(|keys| !keys.is_empty() && keys.iter().all(|key| excluded.contains(key)))
        {
            return Err(AppError::validation_refused(
                crate::AcquisitionReason::MatchingEpisodesPausedAlreadyDownloading,
                "The matching episodes are paused or already downloading. Resume paused acquisition or wait for the download to finish.",
            ));
        }
    }
    let title = app
        .services
        .catalog
        .titles
        .get_by_id(title_id)
        .await?
        .ok_or_else(|| {
            AppError::not_found_reason(
                crate::CatalogReason::TitleNotFound,
                format!("title {title_id}"),
            )
        })?;

    let now = Utc::now();
    let targets = app
        .derive_acquisition_targets_for_search(&now, Some(title_id), respect_title_monitoring)
        .await?
        .into_iter()
        .filter(|target| target.title_id == title_id)
        .filter(|target| scope_keys.is_none_or(|keys| keys.contains(target.scope_key.as_str())))
        .collect::<Vec<_>>();
    if targets.is_empty() {
        return Ok(TitleWalkStats::default());
    }
    let indices = (0..targets.len()).collect::<Vec<_>>();
    let mut ready_titles =
        build_background_acquisition_title_work(&targets, &indices, season_filter);
    let Some(title_work) = ready_titles.pop_front() else {
        return Ok(TitleWalkStats::default());
    };

    // Same rule as the cycle's: a season pack is only worth a query when the
    // season has more than one episode in the walk (Sonarr's "count > 1
    // missing" before a SeasonSearchCriteria). Counted over this walk's own
    // scopes rather than a cycle batch.
    let mut season_due_counts: HashMap<(String, u32), usize> = HashMap::new();
    for work in &title_work.ready {
        let target = &targets[work.target_index];
        if matches!(work.kind, BackgroundAcquisitionWorkKind::Scope)
            && target.media_type == "episode"
            && let Some(season) = packable_season_for_target(target)
        {
            *season_due_counts
                .entry((profile_title_key(&target.title_id, &target.profile_slot), season))
                .or_insert(0) += 1;
        }
    }

    let total = title_work.ready.len();
    on_progress(AcquisitionWalkProgress {
        total,
        processed: 0,
        stage_label: title.name.clone(),
    });

    // Take the title from a cycle pass that holds it: `acquire` tells the
    // background walk to yield, and it stops at its next stage. That is still
    // a wait — an in-flight query has to be cut short first — so a job that is
    // going to wait says so instead of showing an idle bar.
    let walk_guard = match app
        .runtime
        .acquisition
        .title_walk_locks
        .try_acquire(title_id)
        .await
    {
        Some(guard) => guard,
        None => {
            on_progress(AcquisitionWalkProgress {
                total,
                processed: 0,
                stage_label: format!(
                    "{} — waiting for the background acquisition walk of this title to hand it over",
                    title.name
                ),
            });
            tokio::select! {
                biased;
                _ = cancellation.cancelled() => return Ok(TitleWalkStats::default()),
                guard = app.runtime.acquisition.title_walk_locks.acquire(title_id) => guard,
            }
        }
    };
    // Held to the end of the walk and simply dropped. Releasing it does not
    // wake the convergence poller: a woken cycle runs a full, gap-exempt walk
    // with no season filter, and when its batch lands on this title — likely,
    // since the cycle skipped the title while the job held it — it searches
    // every missing season right after the operator asked for one. The cycle
    // skipped the title without re-arming its retry timer, and its cursor comes
    // back to the title on the next walk.
    let _walk_guard = walk_guard;
    if cancellation.is_cancelled() {
        return Ok(TitleWalkStats::default());
    }

    // The title lock may have been held for an entire background search. Do
    // not spend queries on a plan whose scopes were paused while we waited.
    let excluded = app.non_wanted_state_scope_keys().await?;
    if targets
        .iter()
        .all(|target| excluded.contains(&target.scope_key))
    {
        return Err(AppError::validation_refused(
            crate::AcquisitionReason::MatchingEpisodesPausedAlreadyDownloading,
            "The matching episodes are paused or already downloading. Resume paused acquisition or wait for the download to finish.",
        ));
    }
    if app.location_owned_title_ids().await?.contains(title_id) {
        return Err(AppError::validation_refused(
            crate::AcquisitionReason::TitleBeingMovedSearchUnavailable,
            "This title is being moved. Search is available when the move finishes.",
        ));
    }

    // Resolved but not read by an interactive walk (see `AcquisitionWalkIntent`);
    // the walk shares one code path with the cycle, so the input still has to
    // exist.
    let availability = app.scheduler_availability().await;
    let indexer_hosts = app.indexer_scheduler_destination_keys().await;
    let dl_snapshot = DownloadClientSnapshot::fetch(app).await;
    let cycle = BackgroundAcquisitionCycleCoordinator::default();

    let title_name = title.name.clone();
    let mut processed = 0usize;
    process_background_acquisition_title(
        app,
        title,
        title_work,
        &targets,
        &now,
        &availability,
        &indexer_hosts,
        &cycle,
        &season_due_counts,
        &dl_snapshot,
        TitleWalkOptions {
            intent: AcquisitionWalkIntent::Interactive,
            season_filter,
            cancellation,
            rss_yield: None,
            initiated_by,
            deadline: None,
            query_budget: None,
            profile_slots: None,
        },
        |kind, target| {
            processed += 1;
            on_progress(AcquisitionWalkProgress {
                total,
                processed,
                stage_label: acquisition_walk_stage_label(&title_name, kind, target),
            });
        },
    )
    .await
}

/// A saved result whose source vanished was expired by the walk, and no later
/// walk reports it again. Drop that indexer's coverage for the scope so the next
/// cycle re-queries it, whatever else the walk concluded.
async fn prune_stale_standby_coverage(
    app: &AppUseCase,
    title: &Title,
    item: &AcquisitionScopeState,
    episode: Option<&Episode>,
    context: &BackgroundAcquisitionTitleContext,
    stale_indexer_ids: &[String],
) {
    let search_title = app
        .release_search_title_for_wanted_item(title, item, episode, Some(&context.reads))
        .await;
    let pending_subject = match app
        .resolve_pending_release_search_subject_for_wanted_item(
            title,
            &search_title,
            item,
            episode,
            Some(&context.reads),
        )
        .await
    {
        Ok(pending_subject) => pending_subject,
        Err(error) => {
            warn!(
                title_id = title.id.as_str(),
                error = %error,
                "background acquisition: could not resolve the search subject; leaving stale standby coverage for a later cycle"
            );
            return;
        }
    };
    let Some(convergence) = app
        .resolve_scope_convergence_memoized(
            &search_title,
            pending_subject.for_convergence(),
            &context.convergence_inputs,
        )
        .await
    else {
        return;
    };
    info!(
        title_id = title.id.as_str(),
        scope_key = convergence.scope_key.as_str(),
        stale_indexer_ids = ?stale_indexer_ids,
        "background acquisition: pruned stale standby coverage; the next cycle will refresh these indexers"
    );
    for indexer_id in stale_indexer_ids {
        app.prune_scope_key_coverage(&convergence.scope_key, Some(indexer_id))
            .await;
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "target processing coordinates shared acquisition state across a title pass"
)]
async fn process_single_target(
    app: &AppUseCase,
    target: &crate::acquisition::targets::AcquisitionTarget,
    now: &DateTime<Utc>,
    availability: &crate::acquisition::convergence::SchedulerAvailability,
    indexer_hosts: &std::collections::HashMap<String, String>,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    season_due_counts: &std::collections::HashMap<(String, u32), usize>,
    dl_snapshot: &DownloadClientSnapshot,
    context: &BackgroundAcquisitionTitleContext,
    pack_stage_only: bool,
    session: &mut TitleWalkSession,
) -> AppResult<()> {
    let title = &context.title;
    let intent = session.intent();

    // Load episode data for episode-scoped targets
    let episode = if target.media_type == "episode" {
        target
            .episode_id
            .as_deref()
            .and_then(|episode_id| context.episodes_by_id.get(episode_id))
            .cloned()
    } else {
        None
    };
    let effective_collection_id = target
        .collection_id
        .clone()
        .or_else(|| episode.as_ref().and_then(|ep| ep.collection_id.clone()));
    // Episode claims and pack proposals belong to the target's own quality
    // profile: each profile owns its own copy of an episode, so another
    // profile's grab never makes this one skip an episode or a pack.
    let profile_slot = &target.profile_slot;
    if episode
        .as_ref()
        .is_some_and(|episode| cycle.is_episode_claimed(profile_slot, &episode.id))
    {
        return Ok(());
    }
    // A pack this title's walk already proposed covers these episodes. Nothing
    // here may spend an indexer query on them: until the pack has been
    // arbitrated it is still the presumptive grab, and the old code reached this
    // point only after the pack had already been submitted and claimed them.
    let proposed_season_key = episode.as_ref().and_then(|episode| {
        episode
            .season_number
            .as_deref()
            .and_then(|season| season.parse::<u32>().ok())
            .map(|season| (profile_title_key(&title.id, profile_slot), season))
    });
    let covered_by_proposed_pack = episode.as_ref().is_some_and(|episode| {
        session.proposals.iter().any(|held| {
            held.profile_slot == *profile_slot
                && (held.covers_episode(&episode.id)
                    || proposed_season_key
                        .as_ref()
                        .is_some_and(|season_key| held.owns_season(season_key)))
        })
    });

    // The scope's acquisition-state row, or an unpersisted view when nothing
    // has happened to the scope yet — persisted the moment it is actually
    // searched, so decisions and grabs have their anchor.
    let mut item = match app
        .find_wanted_state_for_scope_in_slot(
            &target.title_id,
            target.episode_id.as_deref(),
            target.collection_id.as_deref(),
            target.series_movie_link_id.as_deref(),
            &target.profile_slot,
        )
        .await
    {
        Ok(Some(row)) => row,
        Ok(None) => {
            let mut view = app.new_wanted_state_view(
                title,
                &target.media_type,
                target.episode_id.clone(),
                effective_collection_id.clone(),
                target.series_movie_link_id.clone(),
                target.season_number.clone(),
            );
            view.profile_slot = target.profile_slot.clone();
            view
        }
        Err(err) => {
            warn!(
                scope_key = target.scope_key.as_str(),
                error = %err,
                "failed to load acquisition state for target"
            );
            return Ok(());
        }
    };
    let item = &mut item;
    if item.status == AcquisitionScopeStatus::Paused {
        return Err(AppError::validation_refused(
            crate::AcquisitionReason::PausedWhileSearchWaiting,
            "Acquisition was paused while this search was waiting. Resume it before searching.",
        ));
    }

    // Item-aware gate: skip only when an active/recent submission blocks this
    // wanted item, not every sibling episode on the same title.
    let submissions = &context.submissions;
    let tracked_states = &context.tracked_states;
    let episode_collection_id = episode_collection_id_for_wanted_item(item, episode.as_ref());

    let has_blocking_download_submission = submissions.iter().any(|submission| {
        let identity = crate::contracts::ClientJobLocator::from_submission(submission);
        submission_blocks_search_for_wanted_item(
            submission,
            item,
            episode_collection_id.as_deref(),
            dl_snapshot,
            tracked_states.get(&identity).copied(),
            target.occupied,
        )
    });

    if has_blocking_download_submission {
        tracing::debug!(
            title = title.name.as_str(),
            media_type = item.media_type.as_str(),
            episode_id = item.episode_id.as_deref(),
            collection_id = episode_collection_id
                .as_deref()
                .or(item.collection_id.as_deref()),
            "skipping search — download for this wanted item is already active or completed"
        );
        return Ok(());
    }

    if covered_by_proposed_pack {
        // A pack stage is the *only* thing that can already cover these
        // episodes here, and its search ran before this one would have. Two
        // rules follow.
        //
        // **Economy.** No query is spent to find out whether the pack should
        // win: a comparison never justifies a dispatch, and today's code spends
        // nothing at all once a pack has taken the episodes. That also rules
        // out the saved-standby walk, which grabs as it goes — the waiting lane
        // and the arbitration must never both hold a claim on one release.
        //
        // **Default.** With no evidence already in hand, the pack wins
        // unopposed, which is exactly what happens today.
        if pack_stage_only {
            return Ok(());
        }
        return propose_covered_episode_evidence(
            app,
            target,
            context,
            item,
            episode.as_ref(),
            cycle,
            session,
        )
        .await;
    }

    // Saved search results first: a failure never costs an indexer query. A
    // `wanted` scope that still holds ranked results from its last search —
    // the remainder after a grab that later failed — walks them in order,
    // re-judged against the blocklist, the swarm and admission. Only an
    // exhausted list (or a scope that never saved one) reaches the convergence
    // gate below.
    let claimed_episode_ids = cycle.claimed_episode_ids(profile_slot);
    let stale_standby_indexer_ids = if item.status == AcquisitionScopeStatus::Wanted
        && !item.id.is_empty()
    {
        match try_saved_candidates_holding_releases(
            app,
            item,
            SavedCandidateExclusions {
                failed_release_title: None,
                excluded_episode_ids: Some(&claimed_episode_ids),
            },
            dl_snapshot,
            now,
            &session.options.initiated_by,
            if session.options.intent.is_interactive() {
                super::pending::PendingGrabTrigger::InteractiveSearch
            } else {
                super::pending::PendingGrabTrigger::Automatic
            },
            session.release_holds.as_mut(),
        )
        .await
        {
            ref outcome @ (StandbyRecoveryOutcome::Recovered { ref scope }
            | StandbyRecoveryOutcome::Active { ref scope, .. }) => {
                if let StandbyRecoveryOutcome::Active {
                    stale_indexer_ids, ..
                } = outcome
                    && !stale_indexer_ids.is_empty()
                {
                    prune_stale_standby_coverage(
                        app,
                        title,
                        item,
                        episode.as_ref(),
                        context,
                        stale_indexer_ids,
                    )
                    .await;
                }
                // Both leave the scope covered for this cycle, so both claim its
                // episodes and skip the indexer query. Only `Recovered` is a grab:
                // `Active` means a release already in the client (or queued for
                // the scope and at least as good) covers it.
                if let Some(episode_ids) = episode_ids_for_scope(scope) {
                    cycle.claim_episode_ids(profile_slot, episode_ids.iter().cloned());
                }
                if let SubmissionScope::Collection { collection_id } = scope {
                    if let Ok(episodes) = context
                        .reads
                        .episodes_for_collection(app, collection_id)
                        .await
                    {
                        cycle.claim_episode_ids(
                            profile_slot,
                            episodes.iter().map(|episode| episode.id.clone()),
                        );
                    }
                    if let Some(season) = target
                        .season_number
                        .as_deref()
                        .or(episode
                            .as_ref()
                            .and_then(|episode| episode.season_number.as_deref()))
                        .and_then(|season| season.parse::<u32>().ok())
                    {
                        cycle.mark_season_pack_grabbed(&(
                            profile_title_key(&title.id, profile_slot),
                            season,
                        ));
                    }
                }
                if matches!(outcome, StandbyRecoveryOutcome::Recovered { .. }) {
                    session.stats.inline_grabs += 1;
                    info!(
                        title = title.name.as_str(),
                        scope_key = target.scope_key.as_str(),
                        "grabbed the next saved search result; no indexer query spent"
                    );
                } else {
                    debug!(
                        title = title.name.as_str(),
                        scope_key = target.scope_key.as_str(),
                        "saved search results kept: a release in the download client already covers this scope"
                    );
                }
                return Ok(());
            }
            StandbyRecoveryOutcome::Deferred { refused, .. } => {
                tracing::debug!(
                    title = title.name.as_str(),
                    scope_key = target.scope_key.as_str(),
                    "saved search result kept pending until the download client recovers"
                );
                // A refused saved result is a failed submission, counted like
                // the same refusal on the search lane. Only the episode's own
                // `Scope` stage counts it: every pack stage's anchor has one,
                // so the scope counts once however many stages walked it.
                if let Some(refused) = refused
                    && !pack_stage_only
                {
                    let mut tally = GrabFailureTally::default();
                    tally.record_refused_submission(refused);
                    session.stats.record_grab_failures(tally);
                }
                return Ok(());
            }
            StandbyRecoveryOutcome::Parked { .. } => {
                tracing::debug!(
                    title = title.name.as_str(),
                    scope_key = target.scope_key.as_str(),
                    "best saved search result is held by its delay profile"
                );
                return Ok(());
            }
            StandbyRecoveryOutcome::Exhausted { stale_indexer_ids } => stale_indexer_ids,
        }
    } else {
        Vec::new()
    };

    // Exhausting saved results is a recovery action, not a new search. Preserve
    // that contract before either the title or episode lane spends an indexer
    // query.
    if !stale_standby_indexer_ids.is_empty() {
        prune_stale_standby_coverage(
            app,
            title,
            item,
            episode.as_ref(),
            context,
            &stale_standby_indexer_ids,
        )
        .await;
        return Ok(());
    }

    let search_title = app
        .release_search_title_for_wanted_item(title, item, episode.as_ref(), Some(&context.reads))
        .await;

    // The title-match evidence is finished only once this stage is known to
    // search: a covered stage never reads it.
    let pending_subject = app
        .resolve_pending_release_search_subject_for_wanted_item(
            title,
            &search_title,
            item,
            episode.as_ref(),
            Some(&context.reads),
        )
        .await?;
    // Season-pack shaping only, so season 0 is excluded: the specials season is
    // not a pack an indexer publishes, and `{title} S00` is not a query worth
    // spending. The subject keeps its `Some(0)` for the acceptance veto.
    let search_season = pending_subject
        .for_convergence()
        .season
        .filter(|season| *season > 0);

    // One title lookup per cycle discovers a qualifying whole-series or
    // multi-season release before the established season and episode paths.
    // A season-scoped walk skips it: a whole-series release answers for seasons
    // the operator never asked about.
    if target.media_type == "episode"
        && crate::facet_definition(&title.facet).has_episodes
        && session.options.season_filter.is_none()
        && let Some(target_episode) = episode.as_ref()
        && cycle.begin_title_pack(&profile_title_key(&title.id, profile_slot))
    {
        let claimed_episode_ids = cycle.claimed_episode_ids(profile_slot);
        match try_series_pack_for_title(
            app,
            title,
            &search_title,
            target,
            now,
            availability,
            indexer_hosts,
            dl_snapshot,
            submissions,
            tracked_states,
            &claimed_episode_ids,
            cycle,
            session,
            &context.reads,
            &context.convergence_inputs,
        )
        .await
        {
            Ok(Some(episode_ids)) => {
                session.stats.inline_grabs += 1;
                let claims_target = episode_ids.contains(&target_episode.id);
                cycle.claim_episode_ids(profile_slot, episode_ids);
                if claims_target {
                    return Ok(());
                }
            }
            Ok(None) => {}
            Err(error) => {
                warn!(
                    title_id = title.id.as_str(),
                    error = %error,
                    "series-pack title search failed"
                );
            }
        }
    }

    // Pack stages own distinct fingerprints; only the later scope stage may be
    // short-circuited by episode/title coverage.
    let (uncovered, convergence_scope_key) = if pack_stage_only {
        (HashSet::new(), None)
    } else {
        let Some(convergence) = app
            .resolve_scope_convergence_memoized(
                &search_title,
                pending_subject.for_convergence(),
                &context.convergence_inputs,
            )
            .await
        else {
            debug!(
                title_id = title.id.as_str(),
                scope_key = target.scope_key.as_str(),
                "background acquisition: scope has no routed indexers, skipping"
            );
            return Ok(());
        };
        let uncovered = match app
            .uncovered_indexers_for_scope_memoized(&convergence, &context.convergence_inputs)
            .await
        {
            Ok(uncovered) => uncovered,
            Err(err) => {
                warn!(
                    scope_key = convergence.scope_key.as_str(),
                    error = %err,
                    "failed to read scope coverage; searching all routed indexers"
                );
                convergence.routed_indexer_ids.clone()
            }
        };
        // Both gates below are economy gates for the machine sweep, and an
        // interactive walk reads neither: the operator asked for this scope
        // now, so a converged scope is re-searched against every routed indexer
        // and admission is the scheduler's call, not a pre-skip here. Coverage
        // is still *recorded* below — the queries really did run.
        if intent.is_interactive() {
            let routed = convergence
                .routed_indexer_ids
                .iter()
                .cloned()
                .collect::<HashSet<_>>();
            if routed.is_empty() {
                return Ok(());
            }
            (routed, Some(convergence.scope_key))
        } else {
            if uncovered.is_empty() {
                debug!(
                    title_id = title.id.as_str(),
                    title_name = title.name.as_str(),
                    media_type = target.media_type.as_str(),
                    "background acquisition: scope converged across routed indexers, riding RSS"
                );
                return Ok(());
            }
            // Contained pre-skip: an uncovered indexer whose last background
            // search here hit the provider's own limit waits out its backoff.
            // It stays uncovered, but asking it sooner repeats the same capped
            // answer. This is not a deferral: the poller must not re-arm for
            // it, and the cycle keeps selecting other scopes. An indexer
            // learned to carry nothing for this facet is held the same way
            // until its suppression ends.
            let holds = app
                .contained_indexer_holds(
                    &convergence.scope_key,
                    pending_subject.for_convergence().search_facet.as_str(),
                    &uncovered,
                    *now,
                )
                .await;
            let uncovered = uncovered
                .into_iter()
                .filter(|indexer_id| !holds.contains_key(indexer_id))
                .collect::<Vec<_>>();
            if uncovered.is_empty() {
                debug!(
                    title_id = title.id.as_str(),
                    scope_key = target.scope_key.as_str(),
                    held_until = ?holds.values().min(),
                    "background acquisition: every uncovered indexer is contained and not yet due, skipping scope"
                );
                return Ok(());
            }
            // Scheduler pre-skip: every uncovered indexer is cooling down or quota
            // exhausted — spend nothing; the scope stays a target and the cursor
            // returns to it once the scheduler frees capacity. The cycle counts it
            // so the poller can re-arm sooner than the next full tick.
            if !uncovered.iter().any(|indexer_id| {
                availability.indexer_available(
                    indexer_hosts.get(indexer_id).map(String::as_str),
                    indexer_id,
                )
            }) {
                cycle.record_deferred_scope();
                debug!(
                    title_id = title.id.as_str(),
                    scope_key = target.scope_key.as_str(),
                    uncovered_count = uncovered.len(),
                    "background acquisition: uncovered indexers unavailable this cycle, deferring scope"
                );
                return Ok(());
            }
            (uncovered.into_iter().collect(), Some(convergence.scope_key))
        }
    };

    // The scope is about to be searched — its state row exists from here on,
    // so release decisions and grabs have their anchor.
    item.id = app
        .services
        .workflow
        .acquisition_scope_states
        .ensure_acquisition_scope_state(item)
        .await?;
    let mut failed_routes = cycle.failed_routes();

    // Derive the download client category separately — search_category ("series")
    // is for Newznab query type, download_category ("series") is for NZBGet routing.
    //
    // ── Season pack priority ──────────────────────────────────────────────────
    // For episode wanted items, try a season pack search first. Season packs are
    // a first-class release type on Usenet and are more efficient than individual
    // episodes. Individual episode searches only run if no season pack was found
    // this cycle for this (title, season).
    if target.media_type == "episode"
        && let Some(season_num) = search_season
    {
        let season_key = (profile_title_key(&title.id, profile_slot), season_num);

        // Only attempt a season pack search when at least the quality profile's
        // pack minimum of this season's episodes are due this cycle (default 2,
        // mirroring Sonarr: count > 1 missing → SeasonSearchCriteria).
        let due_count = season_due_counts.get(&season_key).copied().unwrap_or(0);
        let season_pack_due = due_count > 0
            && match app
                .pack_thresholds_for_walk(
                    &search_title,
                    Some(pending_subject.for_convergence().category.as_str()),
                    profile_slot,
                    &context.convergence_inputs,
                )
                .await
            {
                Ok(thresholds) => due_count >= thresholds.min_missing_episodes_for_pack as usize,
                Err(error) => {
                    warn!(
                        title_id = title.id.as_str(),
                        season = season_num,
                        error = %error,
                        "season-pack search: failed to resolve quality profile; searching episodes"
                    );
                    false
                }
            };

        if season_pack_due && cycle.begin_season_pack(&season_key) {
            let recent_failed_seasons =
                load_recent_failed_season_pack_seasons_for_title(app, &title.id, now).await;

            if recent_failed_seasons.contains(&season_num) {
                tracing::debug!(
                    title = title.name.as_str(),
                    season = season_num,
                    cooldown_minutes = FAILED_GRAB_RESEARCH_COOLDOWN_MINUTES,
                    "skipping season-pack search after recent failed season-pack attempt"
                );
            } else {
                // Load season episodes for runtime scoring and upgrade checking.
                let season_episodes = if let Some(ref coll_id) = effective_collection_id {
                    context
                        .reads
                        .episodes_for_collection(app, coll_id)
                        .await
                        .unwrap_or_default()
                } else {
                    Arc::default()
                };

                // Calculate total season runtime for accurate size scoring.
                // A 10-episode × 24-min season should expect ~10× a single episode's size.
                let pack_runtime = crate::acquisition::release_search::season_pack_runtime_minutes(
                    title,
                    season_episodes.len(),
                );

                let pack_subject = app
                    .resolve_release_search_subject_for_season_pack(
                        &search_title,
                        item,
                        episode.as_ref(),
                        season_num,
                        pack_runtime,
                        Some(&context.reads),
                    )
                    .await?;

                // The pack is its own convergence unit: a
                // converged pack scope rides RSS, an unconverged one is searched
                // against its uncovered subset.
                let mut pack_scope = None;
                let pack_uncovered = match app
                    .resolve_scope_convergence_memoized(
                        &search_title,
                        pack_subject.for_convergence(),
                        &context.convergence_inputs,
                    )
                    .await
                {
                    Some(pack_convergence) => {
                        // Kept only where the pack's answers are shared
                        // between the title's quality profiles.
                        if session.shared_scope_searches.is_some() {
                            pack_scope = Some((
                                pack_convergence.scope_key.clone(),
                                pack_convergence.routed_indexer_ids.clone(),
                            ));
                        }
                        match app
                            .uncovered_indexers_for_scope_memoized(
                                &pack_convergence,
                                &context.convergence_inputs,
                            )
                            .await
                        {
                            // A contained indexer waits out its backoff here
                            // too; it is left out of the pack question until
                            // it is due.
                            Ok(uncovered) if !intent.is_interactive() && !uncovered.is_empty() => {
                                let holds = app
                                    .contained_indexer_holds(
                                        &pack_convergence.scope_key,
                                        pack_subject.for_convergence().search_facet.as_str(),
                                        &uncovered,
                                        *now,
                                    )
                                    .await;
                                Some(
                                    uncovered
                                        .into_iter()
                                        .filter(|indexer_id| !holds.contains_key(indexer_id))
                                        .collect::<Vec<_>>(),
                                )
                            }
                            Ok(uncovered) => Some(uncovered),
                            Err(_) => None,
                        }
                    }
                    None => None,
                };
                // An interactive walk does not read the pack scope's coverage:
                // the operator asked for this season now, so the pack question
                // is re-asked across every routed indexer.
                let pack_converged = !intent.is_interactive()
                    && pack_uncovered
                        .as_ref()
                        .is_some_and(|uncovered| uncovered.is_empty());
                let pack_restriction = (!intent.is_interactive())
                    .then_some(pack_uncovered)
                    .flatten();
                let pack_results = if pack_converged {
                    debug!(
                        title_id = title.id.as_str(),
                        season = season_num,
                        "season pack scope converged, riding RSS"
                    );
                    Vec::new()
                } else if let Some((pack_scope_key, routed_indexer_ids)) = pack_scope {
                    // Every quality profile of the title asks the season
                    // question; each indexer answers it once per walk.
                    let pack_subject = pack_subject.resolve(app).await?;
                    let indexers = pack_restriction
                        .unwrap_or(routed_indexer_ids)
                        .into_iter()
                        .collect::<HashSet<_>>();
                    match evaluate_stage_sharing_answers(
                        app,
                        session,
                        &search_title,
                        &pack_subject,
                        "background_acquisition_season_pack",
                        &indexers,
                        &pack_scope_key,
                        intent.background_value(target),
                        now,
                    )
                    .await
                    {
                        Ok(results) => results,
                        Err(err) => {
                            warn!(
                                title_id = title.id.as_str(),
                                season = season_num,
                                error = %err,
                                "season pack search failed"
                            );
                            Vec::new()
                        }
                    }
                } else {
                    let pack_subject = pack_subject.resolve(app).await?;
                    session.stats.queries += 1;
                    match app
                        .search_and_evaluate_subject_with_context(
                            &search_title,
                            &pack_subject,
                            "background_acquisition_season_pack",
                            SearchMode::Auto,
                            session.options.search_cancellation(),
                            pack_restriction.map(|uncovered| uncovered.into_iter().collect()),
                            // The pack shares the target's recency lane;
                            // an interactive walk takes the operator lane.
                            intent.background_value(target),
                            *now,
                            &mut session.search,
                        )
                        .await
                    {
                        Ok(outcome) => outcome.results,
                        Err(err) => {
                            warn!(
                                title_id = title.id.as_str(),
                                season = season_num,
                                error = %err,
                                "season pack search failed"
                            );
                            Vec::new()
                        }
                    }
                };

                // The season query can surface episode-shaped releases the
                // narrower episode query never returns. Keep them for the
                // episode scopes; only the *substitution* was the defect.
                cycle.cache_season_candidates(
                    &season_key,
                    pack_results
                        .iter()
                        .filter(|candidate| {
                            !candidate_is_season_pack_for_season(candidate, season_num)
                        })
                        .cloned(),
                );

                let pack_decisions = pack_results
                    .iter()
                    .filter(|candidate| candidate_is_season_pack_for_season(candidate, season_num))
                    // Recorded before any gate ran for these packs, so there is
                    // no bar to name.
                    .map(|candidate| (candidate, annotated_auto_decision_code(candidate), None))
                    .collect::<Vec<_>>();
                record_release_decisions(app, item, title, &pack_decisions, now).await;
                for (_, decision_code, _) in pack_decisions {
                    // `AlreadyActive` only. That pack is already downloading,
                    // so searching its episodes would duplicate it. `PendingDelay`
                    // means the delay profile chose to *wait* — not that the pack
                    // won — and suppressing the episode lane for the whole delay
                    // window is a decision the profile never made. The delayed
                    // pack still parks in `pending_releases` and is re-judged
                    // against whatever lands meanwhile when the window expires.
                    if matches!(decision_code, ReleaseAutoDecisionCode::AlreadyActive) {
                        cycle.mark_season_pack_viable(&season_key);
                    }
                }

                // The submission walk is held back so the pack is ranked
                // against whatever else this title's walk turns up. Everything
                // above stays: the query, the decision rows, and the
                // `AlreadyActive` suppression are facts about the world, not
                // preferences waiting on an arbitration.
                let eligible = pack_results
                    .iter()
                    .enumerate()
                    .filter(|(_, candidate)| {
                        candidate_is_season_pack_for_season(candidate, season_num)
                            && candidate.auto_eligible == Some(true)
                    })
                    .map(|(index, _)| index)
                    .collect::<Vec<_>>();
                if !eligible.is_empty() {
                    let mut episode_ids = recovered_scope_episode_ids(
                        app,
                        &collection_download_submission_scope_for_wanted_item(
                            item,
                            episode.as_ref(),
                        ),
                    )
                    .await;
                    // A season pack speaks for its whole season, collection row
                    // or not. The submission scope alone under-states that when
                    // the catalog gave the season no collection to resolve
                    // through — and an under-stated set is the one thing the
                    // proposal invariant forbids: the arbitration's conflict
                    // test could then commit a covered episode grab alongside
                    // the pack.
                    episode_ids.extend(
                        context
                            .episodes_by_id
                            .values()
                            .filter(|episode| {
                                episode
                                    .season_number
                                    .as_deref()
                                    .and_then(|season| season.parse::<u32>().ok())
                                    == Some(season_num)
                            })
                            .map(|episode| episode.id.clone()),
                    );
                    episode_ids.sort();
                    episode_ids.dedup();
                    session.proposals.push(GrabProposal {
                        stage: BackgroundAcquisitionWorkKind::SeasonPack { season: season_num },
                        profile_slot: profile_slot.clone(),
                        episode_ids: episode_ids.clone(),
                        season_key: Some(season_key.clone()),
                        ranked_candidates: pack_results,
                        eligible,
                        commit: GrabProposalCommit::SeasonPack(Box::new(SeasonPackCommit {
                            season: season_num,
                            season_key: season_key.clone(),
                            item: item.clone(),
                            episode: episode.clone(),
                            season_episode_ids: episode_ids,
                        })),
                    });
                }
            }
        }

        // If a season pack was grabbed or remains viable this cycle (by this
        // item or an earlier item for the same season), skip the individual
        // episode search unless the pack submission definitively failed.
        if cycle.season_pack_grabbed(&season_key) {
            return Ok(());
        }
        if cycle.season_pack_viable(&season_key) {
            tracing::debug!(
                title = title.name.as_str(),
                season = season_num,
                "season pack candidate found; skipping individual episode search for this cycle"
            );
            return Ok(());
        }
    }
    // ── End season pack priority ──────────────────────────────────────────────
    if pack_stage_only {
        return Ok(());
    }
    // Uses the per-facet default download category; the selected client's
    // explicit routing category overrides this inside the router.
    let download_cat = app.derive_download_category(&title.facet).await;

    if pending_subject.for_convergence().queries.is_empty() {
        tracing::debug!(
            title_id = title.id.as_str(),
            title_name = title.name.as_str(),
            media_type = item.media_type.as_str(),
            "background acquisition: no search queries built, skipping"
        );
        return Ok(());
    }
    let subject = pending_subject.resolve(app).await?;

    debug!(
        title_id = title.id.as_str(),
        title_name = title.name.as_str(),
        queries = ?subject.queries,
        imdb_id = subject.imdb_id.as_deref().unwrap_or(""),
        tvdb_id = subject.tvdb_id.as_deref().unwrap_or(""),
        category = subject.category.as_str(),
        "background acquisition: searching indexers"
    );

    // Anything this scope's season query already surfaced, restricted to the
    // indexers this scope still needs. It is *added* to the episode query's own
    // results, not used in place of them: substituting converged the scope on a
    // query it never ran.
    let season_extras = search_season
        .map_or_default(|season| {
            cycle.season_candidates(&(profile_title_key(&title.id, profile_slot), season))
        })
        .into_iter()
        .filter(|candidate| {
            candidate
                .indexer_id
                .as_ref()
                .is_some_and(|indexer_id| uncovered.contains(indexer_id))
        })
        .collect::<Vec<_>>();

    // A title with an added quality profile shares each scope's indexer
    // answers between its profiles: an indexer another profile of this scope
    // already asked in this walk is not asked again, and its answers are
    // scored under this profile instead.
    let mut stage = match search_stage_sharing_answers(
        app,
        session,
        &search_title,
        &subject,
        "background_acquisition",
        &uncovered,
        convergence_scope_key.as_deref(),
        true,
        intent.background_value(target),
        now,
    )
    .await
    {
        Ok(Some(stage)) => stage,
        Ok(None) => return Ok(()),
        Err(err) => {
            warn!(
                title_id = title.id.as_str(),
                error = %err,
                "background search failed"
            );
            return Ok(());
        }
    };
    let fresh_search_session_id = stage.fresh_search_session_id.clone();
    let shared_finalized = stage.shared_finalized;
    let mut scored = std::mem::take(&mut stage.outcome.results);
    for candidate in season_extras {
        if !scored
            .iter()
            .any(|existing| same_indexer_release(existing, &candidate))
        {
            scored.push(candidate);
        }
    }
    // One evaluation over the union, so the merged rows are ranked by the same
    // comparator as the rest rather than appended past it.
    let evaluation_timer = crate::acquisition::walk_metrics::SectionTimer::start(
        crate::acquisition::walk_metrics::WalkSection::Evaluation,
    );
    let results = app
        .evaluate_search_results_for_subject_with_missing_history(
            &search_title,
            &subject,
            scored,
            false,
            &context.reads,
            !session.options.intent.is_interactive(),
        )
        .await?;
    drop(evaluation_timer);
    let learning_timer = crate::acquisition::walk_metrics::SectionTimer::start(
        crate::acquisition::walk_metrics::WalkSection::LearningWrites,
    );
    // A finalize failure withholds coverage (the scope re-searches next cycle)
    // but never the grab walk below: these are live results in hand, and
    // retention bookkeeping does not outrank acquiring with them.
    // A scope answered only from another profile's search finalizes nothing
    // of its own; its coverage stands on that search's finalization.
    let finalized = match fresh_search_session_id.as_deref() {
        Some(search_session_id) => {
            app.finalize_evaluated_search_session_or_warn(search_session_id, &results, &title.id)
                .await
        }
        None => true,
    };
    session.mark_shared_finalized(&stage, finalized);
    if finalized && shared_finalized {
        app.record_search_coverage(
            &search_title,
            &subject,
            &stage.outcome.complete_indexer_ids,
            &stage.outcome.unsupported_indexer_ids,
        )
        .await;
    }

    // Cooldown state, not cadence: the upgrade policy and failed-grab handling
    // read when this scope last actually searched.
    let _ = app
        .services
        .workflow
        .acquisition_scope_states
        .record_acquisition_scope_search_attempt(&item.id, &now.to_rfc3339())
        .await;
    drop(learning_timer);

    if results.is_empty() {
        debug!(
            title_id = title.id.as_str(),
            title_name = title.name.as_str(),
            "background acquisition: search returned 0 results"
        );
        return Ok(());
    }

    debug!(
        title_id = title.id.as_str(),
        title_name = title.name.as_str(),
        result_count = results.len(),
        "background acquisition: evaluating candidates"
    );

    // Load the per-title blocklist (covers post-import failures like fake/non-video
    // files, in addition to the download-client snapshot checked below). It is the
    // single, removable exclusion source; the failed-attempt log never gates.
    let db_blocklist = app
        .load_title_release_blocklist_signatures(
            &title.id,
            crate::app_usecase_discovery::search_result_blocklist_keys(&results),
        )
        .await;
    let existing_files = context
        .reads
        .primary_file_cutoffs(app)
        .await
        .unwrap_or_default();
    let cutoff_scope = app.cutoff_scope_for(&subject.submission_scope).await;

    let upgrade_context = match app
        .resolve_upgrade_context_for_scope_in_slot(
            &search_title,
            Some(subject.category.as_str()),
            &existing_files,
            &cutoff_scope,
            &item.profile_slot,
            Some(&context.reads),
        )
        .await
    {
        Ok(context) => context,
        Err(error) => {
            warn!(
                title_id = title.id.as_str(),
                error = %error,
                "background acquisition: failed to resolve quality profile; skipping target"
            );
            return Ok(());
        }
    };
    let profile = &upgrade_context.profile;

    // The bar the gate compares against, resolved once for the whole loop so the
    // decision log records the file that actually decided each candidate rather
    // than a number remembered on the scope row — and so the cutoff check below
    // can ask about the *score* half of the cutoff, not just the quality half.
    let admission = {
        let scoring_context = app
            .resolve_canonical_scoring_context(title, profile)
            .await
            .for_profile_slot(item.profile_slot.clone());
        app.admission_subject_for_scope_with_reads(
            title,
            &item.submission_scope(),
            &scoring_context,
            title.runtime_minutes,
            crate::quality::canonical_context::SubjectIntent::Grab,
            &context.reads,
        )
        .await
    };
    let incumbent_bar = admission.best_score();

    // The one place a scope-level cutoff short-circuit survives (D15).
    //
    // Its siblings in the RSS and pending lanes are gone: the cutoff is now a
    // candidate-aware gate (`cutoff_refusal`) so a PROPER can still reach a
    // scope that has otherwise finished. Active search deliberately does not
    // get that escape — Sonarr's `ProperSpecification` accepts only on the feed
    // lane, so an at-cutoff scope reached by active search stops here.
    //
    // **Both halves of the cutoff**, as Sonarr reads it: the quality has
    // arrived *and* the bar has reached `cutoff_score`. Gating on the quality
    // alone abandoned every target `derive_format_cutoff_targets` produces —
    // quality at cutoff, score below it — which is exactly the population D19
    // exists to re-search.
    //
    // It is *not* a pre-search return, despite where it sits: the indexer query
    // already ran above. What it saves is the candidate loop — one decision row
    // per result plus the grab attempts.
    //
    // A scope whose file still lacks a wanted audio language is not finished:
    // its candidates were already judged by the per-candidate cutoff gate,
    // which refuses all but a language improvement, so the loop runs.
    if crate::acquisition_release_search::incumbent_at_cutoff(
        upgrade_context.cutoff_reached,
        &admission,
        profile.criteria.cutoff_score,
        &profile.criteria.decision_pipeline,
    ) && !crate::acquisition_release_search::scope_still_wants_language(
        &admission,
        &profile.criteria.decision_pipeline,
    ) {
        tracing::debug!(
            title_id = title.id.as_str(),
            cutoff = profile.criteria.cutoff_tier.as_deref().unwrap_or(""),
            cutoff_score = profile.criteria.cutoff_score,
            "cutoff reached, skipping upgrade"
        );
        return Ok(());
    }
    let delay_profiles = app.load_delay_profiles().await;

    // ── Candidate fallthrough loop ──────────────────────────────────────────
    // Iterate ranked candidates (sorted by preference_score DESC).  If a grab
    // fails, try the next candidate instead of re-searching from scratch next
    // cycle.  Mirrors Sonarr's ProcessDownloadDecisions loop.
    let mut had_allowed_candidate = false;
    let mut had_quality_allowed_candidate = false;
    let mut skipped_for_failed = false;
    let mut skipped_for_title_mismatch = false;
    // Park the best ambiguous candidate before a higher-ranked eligible release
    // can return from the loop. Otherwise the pending-review side effect depends
    // on incidental candidate ordering.
    let mut parked_ambiguous_identity = false;
    // When the parked candidate already carries its decision's annotation,
    // its review text is the explanation its decision row records, so that
    // explanation is built once and serves both.
    let mut parked_review_explanation = None;
    if let Some((candidate_index, candidate)) = results.iter().enumerate().find(|(_, candidate)| {
        candidate
            .quality_profile_decision
            .as_ref()
            .is_some_and(|decision| decision.allowed)
            && matches!(
                effective_auto_decision_code_for_route(candidate, &failed_routes, &db_blocklist),
                ReleaseAutoDecisionCode::AmbiguousIdentity
            )
    }) {
        parked_ambiguous_identity = true;
        let candidate_score = candidate
            .quality_profile_decision
            .as_ref()
            .map_or_default(|decision| decision.preference_score);
        let shared = candidate_carries_auto_decision(
            candidate,
            ReleaseAutoDecisionCode::AmbiguousIdentity,
        )
        .then(|| {
            release_decision_explanation_for(
                candidate,
                ReleaseAutoDecisionCode::AmbiguousIdentity,
            )
        });
        let review_explanation = match &shared {
            Some(explanation) => scryer_codec::json::to_string(explanation).ok(),
            None => serialize_decision_explanation(candidate),
        };
        app.park_pending_release_for_review(
            item,
            title,
            candidate,
            candidate_score,
            review_explanation,
            *now,
        )
        .await;
        parked_review_explanation = shared.map(|explanation| (candidate_index, explanation));
    }
    let mut eligible: Vec<usize> = Vec::new();
    let mut next_pending_role = PendingReleaseRole::Primary;

    // Every candidate's decision row is written in one batch; the events, the
    // review park and the pending holds then follow in ranked order.
    let candidate_decisions = results
        .iter()
        .map(|candidate| {
            if candidate_quality_allowed(candidate) {
                (
                    candidate,
                    effective_auto_decision_code_for_route(
                        candidate,
                        &failed_routes,
                        &db_blocklist,
                    ),
                    incumbent_bar,
                )
            } else {
                // Blocked on quality alone: admission never looked at an incumbent.
                (candidate, ReleaseAutoDecisionCode::QualityBlocked, None)
            }
        })
        .collect::<Vec<_>>();
    let explained_decisions = candidate_decisions
        .iter()
        .enumerate()
        .map(|(candidate_index, &(candidate, decision_code, incumbent_bar))| {
            let explanation = match parked_review_explanation.take_if(|(parked_index, _)| {
                *parked_index == candidate_index
                    && decision_code == ReleaseAutoDecisionCode::AmbiguousIdentity
            }) {
                Some((_, explanation)) => explanation,
                None => release_decision_explanation_for(candidate, decision_code),
            };
            ExplainedReleaseDecision {
                candidate,
                decision_code,
                incumbent_bar,
                explanation,
            }
        })
        .collect();
    let decision_outcomes =
        record_explained_release_decisions(app, item, title, explained_decisions, now).await;

    for (candidate_index, &(candidate, decision_code, _)) in
        candidate_decisions.iter().enumerate()
    {
        let is_allowed = candidate_quality_allowed(candidate);
        let recorded = decision_outcomes
            .get(candidate_index)
            .copied()
            .unwrap_or(ReleaseDecisionOutcome::Unknown);
        if !is_allowed {
            // A feed that repeats the same release every cycle would otherwise
            // repeat its rejection every cycle too — 80 identical rows a
            // minute on the load test, all of them the same catalogue of
            // Pokémon releases refused for the same reason. The first refusal
            // is the fact; a verdict that has not changed is not one.
            if recorded.is_new_signal() {
                app.emit_acquisition_candidate_rejected_event(
                    None,
                    title,
                    candidate.title.clone(),
                    decision_code.as_str().to_string(),
                )
                .await;
            }
            continue;
        }

        had_quality_allowed_candidate = true;

        let candidate_score = candidate
            .quality_profile_decision
            .as_ref()
            .map_or_default(|d| d.preference_score);

        if !matches!(
            decision_code,
            ReleaseAutoDecisionCode::TitleMismatch
                | ReleaseAutoDecisionCode::EpisodeMismatch
                | ReleaseAutoDecisionCode::CategoryMismatch
                | ReleaseAutoDecisionCode::AmbiguousIdentity
        ) {
            had_allowed_candidate = true;
        }
        if matches!(
            decision_code,
            ReleaseAutoDecisionCode::TitleMismatch
                | ReleaseAutoDecisionCode::EpisodeMismatch
                | ReleaseAutoDecisionCode::CategoryMismatch
                | ReleaseAutoDecisionCode::AmbiguousIdentity
        ) {
            skipped_for_title_mismatch = true;
        }
        if matches!(decision_code, ReleaseAutoDecisionCode::DbBlocklisted) {
            skipped_for_failed = true;
        }

        if !decision_code.is_eligible() {
            // Same rule as the quality-blocked arm above: the rejection is
            // told once per (scope, release, verdict), and again when the
            // verdict changes, because the decision code is part of the
            // ledger identity this asked.
            if recorded.is_new_signal() {
                app.emit_acquisition_candidate_rejected_event(
                    None,
                    title,
                    candidate.title.clone(),
                    decision_code.as_str().to_string(),
                )
                .await;
            }
            // No refusal ends the walk. A refused upgrade says nothing about
            // the candidates ranked below it: a related lower revision sorts
            // level with an unrelated release yet is refused while the
            // unrelated one is admitted, and a PROPER passes the
            // upgrades-disabled guard that refuses a better tier ranked
            // above it. The cutoff is candidate-aware for the same reason.
            if matches!(decision_code, ReleaseAutoDecisionCode::AmbiguousIdentity)
                && !parked_ambiguous_identity
            {
                parked_ambiguous_identity = true;
                app.park_pending_release_for_review(
                    item,
                    title,
                    candidate,
                    candidate_score,
                    serialize_decision_explanation(candidate),
                    *now,
                )
                .await;
                // Keep walking the ranked list: a lower-scored candidate that
                // does present a disambiguator is still grabbable this cycle.
                continue;
            }
            if matches!(
                decision_code,
                ReleaseAutoDecisionCode::PendingDelay
                    | ReleaseAutoDecisionCode::MinimumAge
                    | ReleaseAutoDecisionCode::ReleaseAgeUnknown
            ) {
                let scoring_json = candidate.quality_profile_decision.as_ref().map(|decision| {
                    scryer_codec::json::to_string(
                        &decision
                            .scoring_log
                            .iter()
                            .map(|entry| serde_json::json!({"code": entry.code, "delta": entry.delta, "kind": entry.kind}))
                            .collect::<Vec<_>>(),
                    )
                    .unwrap_or_default()
                });

                let canonical_source = candidate.canonical_download_source();
                let parsed_published_at = candidate
                    .published_at
                    .as_deref()
                    .and_then(crate::quality_profile::parse_published_at);
                let normalized_published_at =
                    parsed_published_at.map(|published_at| published_at.to_rfc3339());
                let delay = automatic_candidate_delay_decision(
                    candidate,
                    &search_title,
                    &admission,
                    profile,
                    &delay_profiles,
                    false,
                    None,
                    now,
                );
                let eligible_at =
                    if matches!(decision_code, ReleaseAutoDecisionCode::ReleaseAgeUnknown) {
                        crate::delay_profile::resolve_delay_profile(
                            &delay_profiles,
                            &search_title.legacy_tag_bag(),
                            &search_title.facet,
                            &search_title.library_id,
                        )
                        .map(|profile| {
                            profile.release_age_unknown_escalation_deadline(
                                candidate.source_kind,
                                *now,
                            )
                        })
                        .unwrap_or(*now)
                    } else {
                        delay
                            .and_then(|decision| decision.eligible_at)
                            .unwrap_or(*now)
                    };
                let pending = PendingRelease {
                    http_release: candidate.http.as_deref().cloned(),
                    id: Id::new().0,
                    wanted_item_id: item.id.clone(),
                    title_id: title.id.clone(),
                    release_title: candidate.title.clone(),
                    release_url: canonical_source.as_ref().map(|(source, _)| source.clone()),
                    source_kind: canonical_source
                        .as_ref()
                        .map(|(_, kind)| *kind)
                        .or(candidate.source_kind),
                    release_size_bytes: candidate.size_bytes,
                    release_score: candidate_score,
                    scoring_log_json: scoring_json,
                    indexer_source: Some(candidate.source.clone()),
                    indexer_id: candidate.indexer_id.clone(),
                    release_guid: candidate.guid.clone(),
                    added_at: now.to_rfc3339(),
                    last_observed_at: now.to_rfc3339(),
                    delay_until: eligible_at.to_rfc3339(),
                    status: PendingReleaseStatus::Waiting,
                    grabbed_at: None,
                    source_password: crate::normalize_release_password(
                        candidate.password_hint.as_deref(),
                    ),
                    published_at: normalized_published_at,
                    info_hash: candidate
                        .extra
                        .get("info_hash")
                        .and_then(serde_json::Value::as_str)
                        .map(str::to_string),
                    seed_minimums: crate::ReleaseSeedMinimums::from_release_extra(&candidate.extra),
                    seeders: crate::acquisition::seed_goals::seeders_from_extra(&candidate.extra),
                    release_identity: String::new(),
                    coverage_identity: String::new(),
                    role: next_pending_role,
                    last_decision_code: Some(decision_code.as_str().to_string()),
                    release_age_unknown: matches!(
                        decision_code,
                        ReleaseAutoDecisionCode::ReleaseAgeUnknown
                    ),
                    release_listing_json: ReleaseListingSnapshot::json_for_candidate(
                        candidate, *now,
                    ),
                    profile_slot: item.profile_slot.clone(),
                };
                let observation = PendingReleaseObservation::derived(&pending, next_pending_role);
                match app
                    .insert_pending_release_observation(&pending, &observation)
                    .await
                {
                    Ok(_) => {
                        // Later scopes of this walk hold it for their own
                        // quality profiles without reading the queue again.
                        context.reads.note_pending_release(&pending).await;
                        next_pending_role = PendingReleaseRole::Fallback;
                    }
                    Err(error) => {
                        warn!(
                            error = %error,
                            title = title.name.as_str(),
                            release = candidate.title.as_str(),
                            decision = decision_code.as_str(),
                            "pending release: failed to persist automatic search hold"
                        );
                    }
                }
            }
            continue;
        }

        // The submission itself is deferred: this walk decides *whether* the
        // candidate may be grabbed, and arbitration decides which of the
        // title's stages actually spends the grab.
        eligible.push(candidate_index);
    }
    // ── End candidate fallthrough loop ───────────────────────────────────────

    // No pack proposal covers this scope — every pack stage for the title was
    // planned before any scope stage ran, so nothing can start covering it
    // now — which leaves this grab with nobody to be arbitrated against. It
    // commits in place, exactly where it always did.
    let mut grab_context = ScopeGrabContext {
        item: item.clone(),
        episode: episode.clone(),
        media_type: target.media_type.clone(),
        download_category: download_cat.clone(),
        convergence_scope_key: convergence_scope_key.clone(),
    };
    let mut grab_failures = GrabFailureTally::default();
    let scope_grab = commit_scope_grab(
        app,
        title,
        &mut grab_context,
        &results,
        &eligible,
        &mut failed_routes,
        &db_blocklist,
        cycle,
        now,
        &mut grab_failures,
        &session.options.initiated_by,
        !session.options.intent.is_interactive(),
        session.release_holds.as_mut(),
    )
    .await;
    // Counted before the `?`: a scope whose submissions failed is a failed work
    // item whether or not the commit itself then errored out.
    session.stats.record_grab_failures(grab_failures);
    if let ScopeGrabOutcome::Settled {
        claimed_episode_ids,
    } = scope_grab?
    {
        // Claimed even though no sibling scope can want these episodes: the
        // pack proposals held back for the end of the walk are committed *after*
        // this, and their overlap guard reads the claim set. Claims are kept
        // per quality profile: one profile's grab never makes another skip an
        // episode or drop a season pack.
        session.stats.inline_grabs += 1;
        cycle.claim_episode_ids(&item.profile_slot, claimed_episode_ids);
        return Ok(());
    }

    // All candidates exhausted without a successful grab.
    if !eligible.is_empty() {
        warn!(
            title = title.name.as_str(),
            attempts = eligible.len(),
            "all grab attempts failed, re-queuing for next cycle"
        );
    } else if had_allowed_candidate && skipped_for_failed {
        warn!(
            title_id = title.id.as_str(),
            title_name = title.name.as_str(),
            "background acquisition: no suitable candidates found after skipping blocklisted or active releases"
        );
    } else if had_allowed_candidate {
        debug!(
            title_id = title.id.as_str(),
            title_name = title.name.as_str(),
            "background acquisition: all allowed candidates were already active or had negative scores"
        );
    } else if had_quality_allowed_candidate && skipped_for_title_mismatch {
        debug!(
            title_id = title.id.as_str(),
            title_name = title.name.as_str(),
            result_count = results.len(),
            "background acquisition: quality-allowed candidates were rejected by title matching"
        );
    } else {
        debug!(
            title_id = title.id.as_str(),
            title_name = title.name.as_str(),
            result_count = results.len(),
            "background acquisition: no allowed candidates found (all blocked by quality profile)"
        );
    }

    // No grab this cycle. Coverage was recorded when the search returned, so
    // the cursor will not re-search these indexers — retain the ranked
    // remainder as standby and the next cycle replays it without an indexer
    // query. Without this the scope is converged with no corpus behind it, and
    // acquisition stops for it until the long-tail backstop, an RSS hit, or an
    // operator trigger.
    //
    // A partial write is the same failure one step later: `persist_standby_candidates`
    // clears the existing list before inserting, so a `false` return can leave
    // fewer rows than it removed. Drop the coverage in that case and let the
    // cursor come back.
    let preserved_standby = match app
        .services
        .workflow
        .pending_releases
        .list_standby_pending_releases_for_wanted_item(&item.id)
        .await
    {
        Ok(preserved) => preserved,
        Err(error) => {
            // `persist_standby_candidates` clears before it writes, so a list we
            // could not snapshot is a list we must not touch.
            warn!(
                wanted_item_id = item.id.as_str(),
                error = %error,
                "failed to snapshot standby candidates; leaving the saved list untouched"
            );
            return Ok(());
        }
    };
    // The walk above parks delayed and age-held candidates as `Waiting`. A
    // second `Standby` row for one of those would give two lanes a claim on the
    // same release: the standby walk re-parks its copy as `Waiting` too, and the
    // delay promoter then has two rows to grab. Ambiguous-identity parks are
    // `NeedsReview` and are never grabbed automatically, so they need no
    // exclusion — which is what makes this waiting-only listing the right one.
    let waiting_urls = match app
        .services
        .workflow
        .pending_releases
        .list_pending_releases_for_wanted_item(&item.id)
        .await
    {
        Ok(waiting) => waiting
            .into_iter()
            .filter_map(|release| release.release_url)
            .collect::<HashSet<String>>(),
        Err(error) => {
            warn!(
                wanted_item_id = item.id.as_str(),
                error = %error,
                "failed to read waiting pending releases; leaving the saved standby list untouched"
            );
            return Ok(());
        }
    };
    // Re-read the blocklist: a definitive grab failure in the walk above wrote
    // entries the loop's snapshot predates, and retaining a release this cycle
    // just burned would hand the next walk a row it must immediately skip.
    let retention_blocklist = app
        .load_title_release_blocklist_signatures(
            &title.id,
            crate::app_usecase_discovery::search_result_blocklist_keys(&results),
        )
        .await;
    let retention_complete = persist_standby_candidates(
        app,
        item,
        title,
        &results,
        0,
        now,
        &failed_routes,
        &retention_blocklist,
        |candidate| {
            candidate
                .canonical_download_source()
                .is_some_and(|(source, _)| !waiting_urls.contains(&source))
        },
    )
    .await;
    // `persist_standby_candidates` clears before it inserts, so both an empty
    // list and an incomplete write mean the scope may now hold less than it did.
    // Neither may leave it converged with nothing to walk.
    let retained_standby = app
        .services
        .workflow
        .pending_releases
        .list_standby_pending_releases_for_wanted_item(&item.id)
        .await
        .unwrap_or_default();
    if !retention_complete || retained_standby.is_empty() {
        if !preserved_standby.is_empty() {
            // An upgrade search that rejects everything must not cost the scope
            // the corpus its last search earned.
            restore_standby_releases(app, item, &preserved_standby).await;
        } else if let Some(scope_key) = convergence_scope_key.as_deref()
            && !retention_complete
        {
            warn!(
                title_id = title.id.as_str(),
                scope_key,
                "standby retention failed with nothing to fall back on; re-opening scope coverage"
            );
            app.prune_scope_key_coverage(scope_key, None).await;
        }
        // A complete write with nothing worth keeping is a scope with no
        // acceptable release. It stays converged, or it re-searches forever.
    }

    Ok(())
}

/// Build an episode-scope proposal out of evidence already in hand, for a scope
/// a proposed pack covers.
///
/// The free evidence is what a season query for this title already surfaced
/// this cycle: episode-shaped rows the narrower episode query never returns,
/// cached on the coordinator. Re-ranking them costs nothing, and it is the only
/// way an episode can outbid the pack without a query being spent to find out.
///
/// The scope neither records nor consumes convergence coverage here — it ran no
/// query — so it remains a target for a later cycle if the pack wins, and its
/// saved standby list is left exactly as the pack-covered scope found it.
async fn propose_covered_episode_evidence(
    app: &AppUseCase,
    target: &crate::acquisition::targets::AcquisitionTarget,
    context: &BackgroundAcquisitionTitleContext,
    item: &AcquisitionScopeState,
    episode: Option<&Episode>,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    session: &mut TitleWalkSession,
) -> AppResult<()> {
    let title = &context.title;
    let Some(season) = episode
        .and_then(|episode| episode.season_number.as_deref())
        .and_then(|season| season.parse::<u32>().ok())
    else {
        return Ok(());
    };
    let extras = cycle.season_candidates(&(profile_title_key(&title.id, &item.profile_slot), season));
    if extras.is_empty() {
        return Ok(());
    }

    let search_title = app
        .release_search_title_for_wanted_item(title, item, episode, Some(&context.reads))
        .await;
    let subject = app
        .resolve_release_search_subject_for_wanted_item(title, &search_title, item, episode)
        .await?;
    // One evaluation, the same one the live path runs, so a pack and an episode
    // are compared on scores produced by the same comparator.
    let results = app
        .evaluate_search_results_for_subject_with_missing_history(
            &search_title,
            &subject,
            extras,
            false,
            &context.reads,
            !session.options.intent.is_interactive(),
        )
        .await?;

    let failed_routes = cycle.failed_routes();
    let db_blocklist = app
        .load_title_release_blocklist_signatures(
            &title.id,
            crate::app_usecase_discovery::search_result_blocklist_keys(&results),
        )
        .await;
    let eligible = results
        .iter()
        .enumerate()
        .filter(|(_, candidate)| {
            candidate
                .quality_profile_decision
                .as_ref()
                .is_some_and(|decision| decision.allowed)
                && effective_auto_decision_code_for_route(candidate, &failed_routes, &db_blocklist)
                    .is_eligible()
        })
        .map(|(index, _)| index)
        .collect::<Vec<_>>();
    if eligible.is_empty() {
        return Ok(());
    }

    let catalog_episodes = context
        .episodes_by_id
        .values()
        .cloned()
        .collect::<Vec<Episode>>();
    let catalog_collections = context.reads.collections(app).await.unwrap_or_default();
    let mut episode_ids = Vec::new();
    for index in &eligible {
        let candidate = &results[*index];
        let scope = match candidate.parsed_release_metadata.as_ref() {
            Some(parsed) => crate::acquisition_coverage::resolve_release_coverage(
                parsed,
                &catalog_episodes,
                &catalog_collections,
                episode,
            )
            .submission_scope_or(&direct_download_submission_scope_for_wanted_item(
                item, episode,
            )),
            None => direct_download_submission_scope_for_wanted_item(item, episode),
        };
        episode_ids.extend(recovered_scope_episode_ids(app, &scope).await);
    }
    episode_ids.sort();
    episode_ids.dedup();

    session.proposals.push(GrabProposal {
        stage: BackgroundAcquisitionWorkKind::Scope,
        profile_slot: item.profile_slot.clone(),
        episode_ids,
        season_key: None,
        ranked_candidates: results,
        eligible,
        commit: GrabProposalCommit::EpisodeEvidence(Box::new(EpisodeEvidenceCommit {
            context: ScopeGrabContext {
                item: item.clone(),
                episode: episode.cloned(),
                media_type: target.media_type.clone(),
                download_category: app.derive_download_category(&title.facet).await,
                convergence_scope_key: None,
            },
            blocklist: db_blocklist,
        })),
    });
    Ok(())
}

/// The next-run time advertised for the RSS job.
///
/// The worker wakes on its tick, so the scheduled time it publishes has to be
/// that same tick rather than a period of its own.
fn rss_sync_next_run_delta(tick: std::time::Duration) -> chrono::Duration {
    chrono::Duration::from_std(tick).unwrap_or_else(|_| chrono::Duration::minutes(5))
}

/// Walk an episode scope's eligible candidates, best-first, and submit the
/// first one the download client accepts.
///
/// Relocated wholesale from the inline scope stage so a proposal that wins
/// arbitration commits through exactly the machinery that used to run in place:
/// the cycle-wide submission claim, the failed-route suppression, the blocklist
/// write on a definitive failure, and the walk to the next candidate.
#[expect(
    clippy::too_many_arguments,
    reason = "the relocated submission walk carries the scope context explicitly"
)]
async fn commit_scope_grab(
    app: &AppUseCase,
    title: &Title,
    context: &mut ScopeGrabContext,
    results: &[IndexerSearchResult],
    eligible: &[usize],
    failed_routes: &mut Vec<DownloadRouteKey>,
    db_blocklist: &crate::app_usecase_discovery::TitleReleaseBlocklistSignatures,
    cycle: &BackgroundAcquisitionCycleCoordinator,
    now: &DateTime<Utc>,
    failures: &mut GrabFailureTally,
    initiated_by: &DomainEventActor,
    automatic: bool,
    mut release_holds: Option<&mut ProfileReleaseHolds>,
) -> AppResult<ScopeGrabOutcome> {
    // A proposal built from in-hand evidence never reached the inline
    // `ensure_acquisition_scope_state`, and a grab needs its anchor row.
    if context.item.id.is_empty() {
        context.item.id = app
            .services
            .workflow
            .acquisition_scope_states
            .ensure_acquisition_scope_state(&context.item)
            .await?;
    }
    let item = &context.item;
    let episode = &context.episode;
    let mut grab_attempts: usize = 0;

    for candidate_index in eligible.iter().copied() {
        let candidate = &results[candidate_index];
        let candidate_score = candidate
            .quality_profile_decision
            .as_ref()
            .map_or_default(|decision| decision.preference_score);

        // An indexer whose monthly limit already refused a grab this cycle
        // is passed over without spending one of the attempts. So is one
        // already known to be at its limit, before anything is written.
        if cycle.indexer_limit_refused(candidate.indexer_id.as_deref()) {
            continue;
        }
        if app.indexer_monthly_grab_refused_now(candidate.indexer_id.as_deref()) {
            cycle.mark_indexer_limit_refused(candidate.indexer_id.as_deref());
            continue;
        }
        if refuse_release_held_for_other_profile(
            app,
            title,
            item,
            candidate,
            release_holds.as_deref(),
            now,
        )
        .await
        {
            continue;
        }

        // ── Grab attempt ────────────────────────────────────────────────────
        grab_attempts += 1;
        if grab_attempts > 10 {
            warn!(
                title = title.name.as_str(),
                "reached max grab attempts (10), deferring to next cycle"
            );
            break;
        }

        // Submit to download client
        let canonical_source = candidate.canonical_download_source();
        let source_hint = canonical_source.as_ref().map(|(source, _)| source.clone());

        // Successful or ambiguous submissions stay globally deduplicated, but
        // a failed URL is suppressed only within its source/indexer route.
        if let Some(url) = source_hint.as_deref() {
            let route = DownloadRouteKey::for_candidate(candidate)
                .expect("candidate route key always exists, including unknown source kind");
            match cycle.claim_submission(route, url) {
                SubmissionClaim::Granted => {}
                SubmissionClaim::AlreadySubmitted => {
                    tracing::debug!(
                        title = title.name.as_str(),
                        release = candidate.title.as_str(),
                        "skipping duplicate release already submitted this cycle"
                    );
                    continue;
                }
                SubmissionClaim::AlreadyAttempted | SubmissionClaim::RouteUnavailable => {
                    tracing::debug!(
                        title = title.name.as_str(),
                        release = candidate.title.as_str(),
                        indexer_id = ?candidate.indexer_id,
                        source_kind = ?candidate.source_kind,
                        "skipping duplicate release already attempted or unavailable this cycle"
                    );
                    continue;
                }
            }
        }

        let source_title = Some(candidate.title.clone());
        let canonical_source_kind = canonical_source
            .as_ref()
            .map(|(_, kind)| *kind)
            .or(candidate.source_kind);
        let source_hint_for_attempt = normalize_release_attempt_hint(source_hint.as_deref());
        let source_title_for_attempt = normalize_release_name(source_title.as_deref());
        let source_password = normalize_release_password(candidate.password_hint.as_deref());
        let request_signature = normalize_release_selection_signature(
            source_hint.as_deref(),
            source_title.as_deref(),
            canonical_source_kind,
        );

        let _ = app
            .services
            .workflow
            .release_attempts
            .record_release_attempt(
                Some(title.id.clone()),
                source_hint_for_attempt.clone(),
                source_title_for_attempt.clone(),
                ReleaseDownloadAttemptOutcome::Pending,
                None,
                source_password.clone(),
            )
            .await;

        let is_recent = app.is_recent_for_queue_priority(
            candidate
                .published_at
                .as_deref()
                .or(episode.as_ref().and_then(|item| item.air_date.as_deref()))
                .or(title.first_aired.as_deref())
                .or(title.digital_release_date.as_deref()),
        );

        info!(
            title = title.name.as_str(),
            release = candidate.title.as_str(),
            score = candidate_score,
            // Re-read rather than carried from the evaluation: a route another
            // candidate burned moments ago is part of why this one is next.
            decision =
                effective_auto_decision_code_for_route(candidate, failed_routes, db_blocklist)
                    .as_str(),
            attempt = grab_attempts,
            "auto-grabbing release"
        );

        let info_hash_hint = candidate.info_hash().map(str::to_string);
        let seed_minimums = crate::ReleaseSeedMinimums::from_release_extra(&candidate.extra);
        // This path used to hardcode `season_pack: false`; the scored candidate
        // already carries a parse, so the seeding resolver can see a real pack.
        let is_season_pack = candidate
            .parsed_release_metadata
            .as_ref()
            .and_then(|parsed| parsed.episode.as_ref())
            .is_some_and(|episode| episode.full_season);
        let download_id = scryer_domain::download_identity::DownloadId::new();
        let submission_scope = if let Some(parsed) = candidate.parsed_release_metadata.as_ref() {
            let catalog_episodes = app
                .services
                .catalog
                .shows
                .list_episodes_for_title(&title.id)
                .await
                .unwrap_or_default();
            let catalog_collections = app
                .services
                .catalog
                .shows
                .list_collections_for_title(&title.id)
                .await
                .unwrap_or_default();
            crate::acquisition_coverage::resolve_release_coverage(
                parsed,
                &catalog_episodes,
                &catalog_collections,
                episode.as_ref(),
            )
            .submission_scope_or(&direct_download_submission_scope_for_wanted_item(
                item,
                episode.as_ref(),
            ))
        } else {
            direct_download_submission_scope_for_wanted_item(item, episode.as_ref())
        };
        app.ensure_acquisition_scope_unpaused(&title.id, &submission_scope)
            .await?;

        let release_listing_json = ReleaseListingSnapshot::json_for_candidate(candidate, *now);
        let canonical_result = app
            .submit_canonical_download(CanonicalDownloadSubmissionIntent {
                automatic,
                http_release: candidate.http.as_deref().cloned(),
                request: DownloadClientAddRequest {
                    http: None,
                    title: title.clone(),
                    search_facet: (context.media_type == "series_movie")
                        .then_some(MediaFacet::Movie),
                    purpose: crate::DownloadSubmissionPurpose::Standard,
                    download_id: Some(download_id),
                    source_hint: source_hint.clone(),
                    staged_nzb: None,
                    resolved_download_artifact: None,
                    source_kind: canonical_source_kind,
                    source_title: source_title.clone(),
                    source_password: source_password.clone(),
                    category: Some(context.download_category.clone()),
                    queue_priority: None,
                    download_directory: None,
                    release_title: Some(candidate.title.clone()),
                    indexer_name: Some(candidate.source.clone()),
                    indexer_id: candidate.indexer_id.clone(),
                    info_hash_hint: info_hash_hint.clone(),
                    seed_goal_ratio: None,
                    seed_goal_seconds: None,
                    seed_never_remove: false,
                    tracker_min_seed_ratio: seed_minimums.min_seed_ratio,
                    tracker_min_seed_time_minutes: seed_minimums.min_seed_time_minutes,
                    season_pack_seed_ratio: seed_minimums.season_pack_seed_ratio,
                    season_pack_seed_time_minutes: seed_minimums.season_pack_seed_time_minutes,
                    is_recent,
                    season_pack: Some(is_season_pack),
                    pinned_download_client_id: None,
                },
                scope: submission_scope.clone(),
                conflict_policy: SubmissionConflictPolicy::Skip,
                request_signature: request_signature.clone(),
                source_provider_name: Some(candidate.source.clone()),
                release_size_bytes: candidate.size_bytes,
                release_listing_json: release_listing_json.clone(),
                profile_slot: item.profile_slot.clone(),
            })
            .await;

        let grab_indexer = app
            .grab_indexer_name(
                candidate.indexer_id.as_deref(),
                Some(candidate.source.as_str()),
            )
            .await;
        record_grab_submission_outcome(
            GrabTrigger::Auto,
            &title.facet,
            grab_indexer.as_deref(),
            &canonical_result,
        );

        let canonical_submission = match canonical_result {
            Ok(CanonicalDownloadSubmissionOutcome::Accepted(submission)) => Ok(submission),
            Ok(CanonicalDownloadSubmissionOutcome::Deferred) => {
                return Ok(ScopeGrabOutcome::Exhausted);
            }
            Ok(CanonicalDownloadSubmissionOutcome::Conflict(_)) => {
                // A submission for this release already exists: the scope is
                // spoken for, and its saved list was handled when that grab ran.
                return Ok(ScopeGrabOutcome::Settled {
                    claimed_episode_ids: recovered_scope_episode_ids(app, &submission_scope).await,
                });
            }
            Ok(CanonicalDownloadSubmissionOutcome::HeldForOtherProfile) => {
                // Another quality profile's download of this release is not
                // this profile's grab: record the hold, take the next one.
                record_release_decisions(
                    app,
                    item,
                    title,
                    &[(
                        candidate,
                        ReleaseAutoDecisionCode::HeldForOtherProfile,
                        None,
                    )],
                    now,
                )
                .await;
                continue;
            }
            Err(error) => Err(error),
        };

        match canonical_submission {
            Ok(canonical_submission) => {
                let newly_submitted = canonical_submission.newly_submitted;
                let grab = canonical_submission.grab;
                // ── Success ─────────────────────────────────────────────────
                if let Some(url) = source_hint.as_deref() {
                    cycle.mark_submitted(url);
                }
                if let Some(holds) = release_holds.as_deref_mut() {
                    holds.hold(candidate, &item.profile_slot);
                }
                if newly_submitted {
                    app.record_indexer_grab(
                        candidate.indexer_id.as_deref(),
                        grab_indexer.as_deref(),
                    );
                }
                let _ = app
                    .services
                    .workflow
                    .release_attempts
                    .record_release_attempt(
                        Some(title.id.clone()),
                        source_hint_for_attempt.clone(),
                        source_title_for_attempt.clone(),
                        ReleaseDownloadAttemptOutcome::Success,
                        None,
                        source_password.clone(),
                    )
                    .await;

                // Record title history: Grabbed
                // Record download submission for auto-import matching
                let grabbed_json = serde_json::json!({
                    "title": candidate.title,
                    "score": candidate_score,
                    "grabbed_at": now.to_rfc3339(),
                    "download_id": grab.download_id,
                    "source_provider": candidate.source.clone(),
                    "release_listing_json": release_listing_json,
                })
                .to_string();
                let download_job_id = grab.job_id.clone();
                let covered_wanted_item_ids = app
                    .covered_wanted_item_ids_for_submission_scope(
                        &title.id,
                        &submission_scope,
                        &item.profile_slot,
                        &item.id,
                    )
                    .await?;

                app.services
                    .workflow
                    .acquisition_state
                    .commit_successful_grab(&SuccessfulGrabCommit {
                        wanted_item_id: item.id.clone(),
                        covered_wanted_item_ids,
                        grabbed_release: grabbed_json,
                        last_search_at: Some(now.to_rfc3339()),
                        grabbed_pending_release_id: None,
                        grabbed_at: Some(now.to_rfc3339()),
                    })
                    .await?;
                persist_standby_candidates(
                    app,
                    item,
                    title,
                    results,
                    candidate_index + 1,
                    now,
                    failed_routes,
                    db_blocklist,
                    |_| true,
                )
                .await;

                let release_facts = app
                    .grabbed_release_facts(
                        &candidate.title,
                        candidate.parsed_release_metadata.as_deref(),
                        candidate.size_bytes,
                        canonical_source_kind,
                        grab_indexer.clone(),
                        grab.client_id.as_deref(),
                    )
                    .await
                    .with_scoring(crate::quality::grab_scoring::from_listing(
                        candidate.release_listing_json.as_deref(),
                    ));
                let _ = app
                    .append_domain_event(new_title_domain_event(
                        initiated_by.clone(),
                        title,
                        DomainEventPayload::ReleaseGrabbed(ReleaseGrabbedEventData {
                            title: title_context_snapshot(title),
                            source_title: Some(candidate.title.clone()),
                            source_hint: Some(candidate.source.clone()),
                            source_provider: Some(candidate.source.clone()),
                            download_id: Some(download_job_id),
                            episode_ids: item.episode_id.iter().cloned().collect(),
                            release_facts: Some(release_facts),
                            profile_slot: item.profile_slot.clone(),
                        }),
                    ))
                    .await;

                return Ok(ScopeGrabOutcome::Settled {
                    claimed_episode_ids: recovered_scope_episode_ids(app, &submission_scope).await,
                });
            }
            Err(err) => {
                if err.is_download_submit_ambiguous() {
                    if let Some(url) = source_hint.as_deref() {
                        cycle.mark_submitted(url);
                    }
                    warn!(
                        title = title.name.as_str(),
                        release = candidate.title.as_str(),
                        attempt = grab_attempts,
                        error = %err,
                        "download submission result is ambiguous; re-opening scope without blocklisting or failover"
                    );

                    if let Some(scope_key) = context.convergence_scope_key.as_deref() {
                        app.prune_scope_key_coverage(scope_key, candidate.indexer_id.as_deref())
                            .await;
                    }

                    // The request may have been accepted. Treat the episodes as
                    // taken so no other proposal grabs them behind it.
                    return Ok(ScopeGrabOutcome::Settled {
                        claimed_episode_ids: recovered_scope_episode_ids(app, &submission_scope)
                            .await,
                    });
                }

                if err.is_indexer_monthly_limit_refusal() {
                    // Nothing was sent, so this says nothing about the
                    // release: no failed attempt, no blocklist entry, no
                    // failed job, and the attempt is handed back so a capped
                    // indexer cannot use up the cap.
                    cycle.mark_indexer_limit_refused(candidate.indexer_id.as_deref());
                    grab_attempts -= 1;
                    info!(
                        title = title.name.as_str(),
                        release = candidate.title.as_str(),
                        indexer_id = ?candidate.indexer_id,
                        reason = err.reason().unwrap_or_default(),
                        "grab refused by the indexer's monthly limit; trying other indexers"
                    );
                    continue;
                }

                // ── Grab failed — try next candidate ────────────────────────
                // The scope as a whole counts once, however many candidates it
                // walks; an ambiguous submit returned above and never lands here.
                failures.record(&err);
                warn!(
                    title = title.name.as_str(),
                    release = candidate.title.as_str(),
                    attempt = grab_attempts,
                    error = %err,
                    "grab failed, trying next candidate"
                );

                let failure_reason = format!(
                    "grab failed for '{}' (attempt {}/10, trying next): {}",
                    candidate.title, grab_attempts, err
                );
                let source_gone = err.is_download_source_gone();
                let submit_unavailable = is_download_submit_unavailable_error(&err) || source_gone;

                if source_gone {
                    info!(
                        release = candidate.title.as_str(),
                        "download source gone; leaving it unblocked outside standby recovery"
                    );
                }

                if submit_unavailable {
                    let _ = app
                        .services
                        .workflow
                        .release_attempts
                        .record_release_attempt(
                            Some(title.id.clone()),
                            source_hint_for_attempt.clone(),
                            source_title_for_attempt.clone(),
                            ReleaseDownloadAttemptOutcome::Pending,
                            Some(failure_reason.clone()),
                            source_password.clone(),
                        )
                        .await;
                } else {
                    let attribution = FailedReleaseAttribution {
                        title: Some(title.clone()),
                        episode_ids: item.episode_id.iter().cloned().collect(),
                        collection_id: item.collection_id.clone(),
                    };
                    let candidate_source_hint = candidate
                        .canonical_download_source()
                        .map(|(source, _)| source)
                        .unwrap_or_else(|| candidate.source.clone());
                    let quality = candidate
                        .parsed_release_metadata
                        .as_ref()
                        .and_then(|parsed| parsed.quality.clone())
                        .or_else(|| release_quality_hint(Some(candidate.title.as_str())));

                    // A definitive grab failure burns the release for this title:
                    // the per-title blocklist entry is what search-time exclusion
                    // consults (and what the operator can remove); the Failed
                    // attempt is the audit record. Transient failures never
                    // reach here (Pending above).
                    record_failed_release_outcome(
                        app,
                        Some(title.id.as_str()),
                        &attribution,
                        Some(candidate.title.clone()),
                        Some(candidate_source_hint),
                        candidate.indexer_id.clone().unwrap_or_default(),
                        candidate.info_hash().map(str::to_string),
                        None,
                        None,
                        None,
                        None,
                        quality,
                        Some(failure_reason),
                        Some(format!("grab failed: {err}")),
                        source_password.clone(),
                        None,
                    )
                    .await;
                }

                // If download-client submit is unavailable, suppress only this
                // source/indexer route for the remainder of this cycle.
                if submit_unavailable
                    && let Some(route) = DownloadRouteKey::for_candidate(candidate)
                {
                    if !failed_routes.contains(&route) {
                        failed_routes.push(route.clone());
                        cycle.mark_failed_route(route.clone());
                    }
                    info!(
                        source_kind = ?route.source_kind,
                        indexer_id = ?route.indexer_id,
                        "download client submit unavailable for route, skipping remaining candidates on this route"
                    );
                }

                // CONTINUE — try the next candidate
            }
        }
    }

    Ok(ScopeGrabOutcome::Exhausted)
}

/// The pending deferred-work deadline after a cycle: the earlier of what is
/// already armed and what this cycle asks for, so repeated cycles coalesce onto
/// one timer instead of stacking.
///
/// `poll_interval` is the bound: a re-arm that would not land before the next
/// tick is not worth running an extra cycle for. `not_before` is what is left
/// of the walk cadence's idle gap: a re-arm inside it could only run a held
/// pass, so the delay is raised to it, and one raised past the tick is left
/// to the tick. That keeps a deferral from buying the walk more than its
/// time share.
fn arm_deferred_acquisition_retry(
    outcome: BackgroundAcquisitionCycleOutcome,
    armed: Option<tokio::time::Instant>,
    poll_interval: std::time::Duration,
    not_before: std::time::Duration,
) -> Option<tokio::time::Instant> {
    let Some(delay) = outcome
        .deferred_retry_delay(poll_interval)
        .map(|delay| delay.max(not_before))
        .filter(|delay| not_before.is_zero() || *delay < poll_interval)
    else {
        return armed;
    };
    let deadline = tokio::time::Instant::now() + delay;
    debug!(
        deferred_scopes = outcome.deferred_scopes,
        delay_ms = delay.as_millis() as u64,
        "background acquisition: re-arming after deferred work"
    );
    Some(armed.map_or(deadline, |armed| armed.min(deadline)))
}

/// How much of a background acquisition cycle one trigger runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BackgroundAcquisitionPass {
    /// Read the download clients and handle failed grabs, then stop.
    FailureCheckOnly,
    /// The failure check, while the walk is held back: inside the idle gap
    /// after a walk, or while an RSS sync runs. Unlike [`Self::FailureCheckOnly`]
    /// it does not walk for a re-opened scope; that waits for the next walk.
    FailureCheckWalkHeld,
    /// The failure check, then the catalog scan, batch selection and walk.
    Full,
}

/// What started a background acquisition cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum BackgroundAcquisitionTrigger {
    PollTick,
    Wake,
    DeferredRetry,
}

/// Puts the title walk on its own, slower cadence without moving the failure
/// check off the poll tick.
///
/// The poll tick keeps its period and runs the failure check every time, as it
/// always has; the walk rides on every Nth tick, where N ticks cover the walk
/// interval. Riding on the tick instead of a timer of its own keeps the failure
/// check at exactly the instants it ran before, and means every walk decides
/// on the download-client snapshot its own pass just read. A walk the interval
/// cannot express (walk shorter than poll) runs on every tick.
///
/// A wake or a deferred-work re-arm walks at once, as before, and restarts the
/// count: it has just done what the next scheduled walk would have done.
///
/// A tick between walks also walks when failure handling has re-opened a
/// scope since the last walk (see `scope_reopened_since_walk`); that decision
/// is made inside the pass and does not move this count.
///
/// A scheduled walk, and a deferred-work re-arm, never start inside the idle
/// gap: the walk interval, floored at the poll interval, measured from the end
/// of the last walk. A walk that overran its budget still leaves the machine
/// that long before the next one. A wake is exempt from the gap: something
/// just changed (a title was added, a profile or a setting moved), and the
/// operator expects that to be acted on now, not after the rest. No walk,
/// whatever asks for it, starts while an RSS sync runs. A walk held back runs
/// on the first tick after the hold lifts.
#[derive(Debug)]
struct AcquisitionWalkCadence {
    poll_period: std::time::Duration,
    walk_period: std::time::Duration,
    ticks_per_walk: u64,
    ticks_since_walk: u64,
    /// Deferred work whose cooldown lifts after the next tick but before the
    /// next scheduled walk. The first tick at or after it walks, so the scope
    /// is not left waiting for the rest of the walk interval. Shorter
    /// deferrals keep their exact re-arm timer, which runs a full pass. Both
    /// still wait out the idle gap.
    walk_retry_at: Option<tokio::time::Instant>,
    /// When the last walk ended; the idle gap is measured from here.
    last_walk_ended_at: Option<tokio::time::Instant>,
    /// A walk was asked for while it was held back, so the first tick after
    /// the hold lifts walks.
    walk_held: bool,
}

impl AcquisitionWalkCadence {
    fn new(poll_period: std::time::Duration, walk_period: std::time::Duration) -> Self {
        let mut cadence = Self {
            poll_period,
            walk_period,
            ticks_per_walk: 1,
            ticks_since_walk: 0,
            walk_retry_at: None,
            last_walk_ended_at: None,
            walk_held: false,
        };
        cadence.set_walk_period(walk_period);
        cadence
    }

    /// Apply a changed walk interval without a restart. Ticks already counted
    /// since the last walk still count, so shortening the interval past them
    /// walks on the next tick.
    fn set_walk_period(&mut self, walk_period: std::time::Duration) {
        let poll_secs = self.poll_period.as_secs().max(1);
        let walk_secs = walk_period.as_secs().max(1);
        self.walk_period = walk_period;
        self.ticks_per_walk = walk_secs.div_ceil(poll_secs).max(1);
    }

    /// The shortest rest between the end of one walk and the start of the next.
    fn min_walk_gap(&self) -> std::time::Duration {
        self.walk_period.max(self.poll_period)
    }

    /// What is left of the idle gap at `now`; zero outside it.
    fn walk_gap_remaining(&self, now: tokio::time::Instant) -> std::time::Duration {
        self.last_walk_ended_at
            .map_or(std::time::Duration::ZERO, |ended| {
                self.min_walk_gap()
                    .saturating_sub(now.saturating_duration_since(ended))
            })
    }

    fn in_walk_gap(&self, now: tokio::time::Instant) -> bool {
        self.last_walk_ended_at
            .is_some_and(|ended| now.saturating_duration_since(ended) < self.min_walk_gap())
    }

    #[cfg(test)]
    fn pass_for(
        &mut self,
        trigger: BackgroundAcquisitionTrigger,
        now: tokio::time::Instant,
    ) -> BackgroundAcquisitionPass {
        self.pass_for_beside_rss(trigger, now, false)
    }

    /// The pass `trigger` runs. `rss_running` holds every walk back; the idle
    /// gap holds back all but a wake.
    fn pass_for_beside_rss(
        &mut self,
        trigger: BackgroundAcquisitionTrigger,
        now: tokio::time::Instant,
        rss_running: bool,
    ) -> BackgroundAcquisitionPass {
        let wants_walk = match trigger {
            BackgroundAcquisitionTrigger::Wake | BackgroundAcquisitionTrigger::DeferredRetry => {
                true
            }
            BackgroundAcquisitionTrigger::PollTick => {
                self.ticks_since_walk = self.ticks_since_walk.saturating_add(1);
                let retry_due = self.walk_retry_at.is_some_and(|at| at <= now);
                self.ticks_since_walk >= self.ticks_per_walk || retry_due || self.walk_held
            }
        };
        let exempt_from_gap = trigger == BackgroundAcquisitionTrigger::Wake;
        let held = rss_running || (!exempt_from_gap && self.in_walk_gap(now));
        match (wants_walk, held) {
            (true, false) => {
                self.walk_held = false;
                BackgroundAcquisitionPass::Full
            }
            (true, true) => {
                self.walk_held = true;
                BackgroundAcquisitionPass::FailureCheckWalkHeld
            }
            (false, true) => BackgroundAcquisitionPass::FailureCheckWalkHeld,
            (false, false) => BackgroundAcquisitionPass::FailureCheckOnly,
        }
    }

    /// Record a finished pass. Only a walk moves the cadence.
    fn record(
        &mut self,
        pass: BackgroundAcquisitionPass,
        outcome: BackgroundAcquisitionCycleOutcome,
        now: tokio::time::Instant,
    ) {
        if pass == BackgroundAcquisitionPass::Full || outcome.walked {
            self.last_walk_ended_at = Some(now);
        }
        if pass != BackgroundAcquisitionPass::Full {
            return;
        }
        self.ticks_since_walk = 0;
        self.walk_retry_at = outcome
            .deferred_retry_delay(self.walk_period)
            .filter(|delay| *delay >= self.poll_period)
            .map(|delay| now + delay);
    }
}

/// Whether a settings broadcast may have changed `key`. A lagged receiver
/// missed some broadcasts, so it has to assume the key changed.
fn settings_change_may_touch(
    changed: &Result<Vec<String>, tokio::sync::broadcast::error::RecvError>,
    key: &str,
) -> bool {
    match changed {
        Ok(keys) => keys.iter().any(|changed_key| changed_key == key),
        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => true,
        Err(tokio::sync::broadcast::error::RecvError::Closed) => false,
    }
}

/// Whether `SCRYER_BACKGROUND_ACQUISITION` leaves background acquisition on.
/// Unset means on.
fn background_acquisition_env_allows(value: Option<&str>) -> bool {
    value.is_none_or(|value| {
        !matches!(
            value.trim().to_lowercase().as_str(),
            "false" | "0" | "no" | "off"
        )
    })
}

/// Start the run-once legacy convergence seed in the background. The seed
/// records when it ran and returns early afterwards, so a repeat is harmless.
fn spawn_legacy_convergence_seed(app: &AppUseCase) {
    let app = app.clone();
    tokio::spawn(async move {
        app.seed_convergence_from_legacy_history().await;
    });
}

/// Advertise or clear the next run of the jobs that only exist for
/// acquisition. With acquisition off they are not scheduled, so the jobs view
/// shows no next run for them; every other scheduled job keeps running.
async fn advertise_acquisition_job_schedule(
    app: &AppUseCase,
    acquisition_enabled: bool,
    rss_sync_tick: std::time::Duration,
) {
    if acquisition_enabled {
        app.advertise_job_next_run_at(
            JobKey::RssSync,
            Utc::now() + rss_sync_next_run_delta(rss_sync_tick),
        )
        .await;
    } else {
        app.clear_job_next_run_at(JobKey::RssSync).await;
        app.clear_job_next_run_at(JobKey::PendingReleaseProcessing)
            .await;
    }
}

/// When to look at the parked announcements again, advertised as the job's
/// next run. `None` with none parked: the job is then not scheduled at all.
async fn arm_parked_announcement_check(app: &AppUseCase) -> Option<tokio::time::Instant> {
    let now = Utc::now();
    let next = match app.next_parked_announcement_check(now).await {
        Ok(next) => next,
        Err(error) => {
            warn!(error = %error, "failed to read the parked announcements; looking again later");
            Some(now + crate::acquisition::rss::external::PARKED_ANNOUNCEMENT_RECHECK)
        }
    };
    let Some(next) = next else {
        app.clear_job_next_run_at(JobKey::PendingReleaseProcessing)
            .await;
        return None;
    };
    app.advertise_job_next_run_at(JobKey::PendingReleaseProcessing, next)
        .await;
    Some(tokio::time::Instant::now() + (next - now).to_std().unwrap_or_default())
}

/// The background acquisition cycle's task name; one cycle runs at a time no
/// matter which trigger started it.
const BACKGROUND_ACQUISITION_CYCLE_TASK: &str = "background_acquisition_cycle";

/// The parked announcement pass's task name.
const PENDING_RELEASES_TASK: &str = "pending_releases";

/// The scheduled RSS sync's task name. A walk does not start while it runs.
const RSS_SYNC_TASK: &str = "rss_sync";

/// How often the scheduler loop checks its in-flight jobs against their
/// overdue budgets.
const SCHEDULED_TASK_WATCHDOG_PERIOD: std::time::Duration = std::time::Duration::from_mins(1);

/// The shortest overdue budget any scheduled job gets, so a job on a
/// one-minute cadence is not reported for an ordinary slow run.
const SCHEDULED_TASK_MIN_OVERDUE_BUDGET: std::time::Duration =
    std::time::Duration::from_mins(10);

/// A job is overdue once it is still running when its next run is due: its
/// cadence, floored at [`SCHEDULED_TASK_MIN_OVERDUE_BUDGET`].
pub(crate) fn scheduled_task_overdue_budget(cadence: std::time::Duration) -> std::time::Duration {
    cadence.max(SCHEDULED_TASK_MIN_OVERDUE_BUDGET)
}

/// One admitted scheduled job, as the scheduler loop sees it.
#[derive(Debug)]
struct InFlightScheduledTask {
    name: &'static str,
    started_at: tokio::time::Instant,
    overdue_after: std::time::Duration,
    /// Whole budgets elapsed at the last overdue report; zero until the first.
    reported_budgets: u32,
}

/// A scheduled job's task that has finished, panicked included.
#[derive(Debug)]
struct ScheduledTaskCompletion<T> {
    name: &'static str,
    elapsed: std::time::Duration,
    result: Result<T, tokio::task::JoinError>,
}

/// A job the watchdog found still running past its budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct OverdueScheduledTask {
    name: &'static str,
    elapsed: std::time::Duration,
    overdue_after: std::time::Duration,
}

/// Runs every scheduled job in its own task so the scheduler loop only
/// schedules, reaps and watches: a slow job never holds up another job's tick.
///
/// Admission is single-flight per task name. A tick that lands while that
/// job's previous run is still going is skipped, not queued, and counted.
/// The owner reaps completions with [`Self::join_next`] and, at shutdown,
/// drains admitted work to completion so a job settles its durable state.
///
/// The watchdog only reports. It never aborts a job: stopping work in the
/// middle of persisting it is not a decision the scheduler makes.
struct ScheduledTaskSupervisor<T> {
    tasks: tokio::task::JoinSet<T>,
    in_flight: HashMap<tokio::task::Id, InFlightScheduledTask>,
}

impl<T: Send + 'static> ScheduledTaskSupervisor<T> {
    fn new() -> Self {
        Self {
            tasks: tokio::task::JoinSet::new(),
            in_flight: HashMap::new(),
        }
    }

    fn is_empty(&self) -> bool {
        self.tasks.is_empty()
    }

    fn is_running(&self, name: &str) -> bool {
        self.in_flight.values().any(|task| task.name == name)
    }

    /// Record a tick that was not admitted because the job is still running.
    fn note_skipped(&self, name: &'static str) {
        debug!(
            task = name,
            "scheduled task still running; skipping the overlapping run"
        );
        metrics::counter!("scryer_task_skipped_overlapping_total", "task" => name).increment(1);
    }

    /// Start `task` unless a run of `name` is already in flight. Returns
    /// whether it was admitted; a refused task is dropped without running.
    fn try_spawn(
        &mut self,
        name: &'static str,
        overdue_after: std::time::Duration,
        task: impl std::future::Future<Output = T> + Send + 'static,
    ) -> bool {
        if self.is_running(name) {
            self.note_skipped(name);
            return false;
        }
        let id = self.tasks.spawn(task).id();
        self.in_flight.insert(
            id,
            InFlightScheduledTask {
                name,
                started_at: tokio::time::Instant::now(),
                overdue_after,
                reported_budgets: 0,
            },
        );
        true
    }

    /// The next job to finish, with its name. `None` once nothing is in flight.
    async fn join_next(&mut self) -> Option<ScheduledTaskCompletion<T>> {
        let (id, result) = match self.tasks.join_next_with_id().await? {
            Ok((id, output)) => (id, Ok(output)),
            Err(error) => (error.id(), Err(error)),
        };
        let (name, elapsed) = self
            .in_flight
            .remove(&id)
            .map_or(("unknown", std::time::Duration::ZERO), |task| {
                (task.name, task.started_at.elapsed())
            });
        metrics::gauge!("scryer_task_running_seconds", "task" => name).set(0.0);
        Some(ScheduledTaskCompletion {
            name,
            elapsed,
            result,
        })
    }

    /// Report every job running past its budget. A job is reported when it
    /// first crosses its budget and again each further budget it runs, so a
    /// stuck job stays visible without a warning on every check.
    fn report_overdue(&mut self, now: tokio::time::Instant) -> Vec<OverdueScheduledTask> {
        let mut overdue = Vec::new();
        for task in self.in_flight.values_mut() {
            let elapsed = now.saturating_duration_since(task.started_at);
            metrics::gauge!("scryer_task_running_seconds", "task" => task.name)
                .set(elapsed.as_secs_f64());
            let budget_secs = task.overdue_after.as_secs_f64().max(1.0);
            let budgets = (elapsed.as_secs_f64() / budget_secs).floor() as u32;
            if budgets <= task.reported_budgets {
                continue;
            }
            if task.reported_budgets == 0 {
                metrics::counter!("scryer_task_overdue_total", "task" => task.name).increment(1);
            }
            task.reported_budgets = budgets;
            warn!(
                task = task.name,
                elapsed_secs = elapsed.as_secs(),
                overdue_after_secs = task.overdue_after.as_secs(),
                "scheduled task is still running past its overdue budget"
            );
            overdue.push(OverdueScheduledTask {
                name: task.name,
                elapsed,
                overdue_after: task.overdue_after,
            });
        }
        overdue
    }
}

/// Admit one background acquisition pass, of whichever variant the cadence
/// picks for `trigger`. Every variant runs under the one task name, so a
/// failure check and a walk never overlap; a trigger that finds a pass running
/// is skipped, not queued. `run` receives the pass and the overdue budget the
/// supervisor reports against, which the walk also stops at.
fn admit_background_acquisition_pass<T, Fut>(
    supervisor: &mut ScheduledTaskSupervisor<T>,
    walk_cadence: &mut AcquisitionWalkCadence,
    trigger: BackgroundAcquisitionTrigger,
    run: impl FnOnce(BackgroundAcquisitionPass, std::time::Duration) -> Fut,
) -> Option<(BackgroundAcquisitionTrigger, BackgroundAcquisitionPass)>
where
    T: Send + 'static,
    Fut: std::future::Future<Output = T> + Send + 'static,
{
    if supervisor.is_running(BACKGROUND_ACQUISITION_CYCLE_TASK) {
        supervisor.note_skipped(BACKGROUND_ACQUISITION_CYCLE_TASK);
        return None;
    }
    // RSS runs through this supervisor too, so whether it is running is known
    // here for free; the walk yields the indexers to it.
    let rss_running = supervisor.is_running(RSS_SYNC_TASK);
    let pass = walk_cadence.pass_for_beside_rss(trigger, tokio::time::Instant::now(), rss_running);
    let budget = scheduled_task_overdue_budget(walk_cadence.walk_period);
    supervisor
        .try_spawn(BACKGROUND_ACQUISITION_CYCLE_TASK, budget, run(pass, budget))
        .then_some((trigger, pass))
}

pub async fn start_background_acquisition_poller(
    app: AppUseCase,
    token: tokio_util::sync::CancellationToken,
) {
    // Both switches turn off acquisition only. This loop also owns the
    // maintenance jobs (plugin catalog refresh, staged NZB prune,
    // housekeeping, health checks, Prowlarr sync, list sync and the rest), so
    // it keeps running with acquisition off.
    let env_allows_acquisition = background_acquisition_env_allows(
        std::env::var("SCRYER_BACKGROUND_ACQUISITION")
            .ok()
            .as_deref(),
    );
    if !env_allows_acquisition {
        info!(
            "background acquisition is disabled (SCRYER_BACKGROUND_ACQUISITION=false); scheduled maintenance jobs still run"
        );
    }

    let settings = match app.acquisition_settings().await {
        Ok(settings) => settings,
        Err(err) => {
            warn!(error = %err, "failed to load acquisition settings, using defaults");
            crate::AcquisitionSettings {
                enabled: true,
                poll_interval_seconds:
                    crate::settings::runtime::DEFAULT_ACQUISITION_POLL_INTERVAL_SECONDS,
                walk_interval_seconds:
                    crate::settings::runtime::DEFAULT_ACQUISITION_WALK_INTERVAL_SECONDS,
                walk_intensity:
                    crate::acquisition::walk_intensity::AcquisitionWalkIntensity::default(),
                long_tail_backfill_max_scopes_per_cycle:
                    crate::acquisition::convergence::DEFAULT_LONG_TAIL_BACKFILL_MAX_SCOPES_PER_CYCLE
                        as i32,
                long_tail_reconverge_days: 0,
                stalled_torrent_recovery_enabled: false,
                stalled_torrent_timeout_hours:
                    crate::settings::runtime::DEFAULT_STALLED_TORRENT_TIMEOUT_HOURS,
            }
        }
    };

    let mut acquisition_enabled = env_allows_acquisition && settings.enabled;
    if env_allows_acquisition && !settings.enabled {
        info!(
            "background acquisition is disabled (acquisition.enabled != true); scheduled maintenance jobs still run"
        );
    }

    info!(acquisition_enabled, "background acquisition poller started");
    app.runtime
        .jobs
        .service_tracker
        .register(ServiceKey::WantedWalk);
    app.runtime
        .jobs
        .service_tracker
        .register(ServiceKey::JobScheduler);

    // Run-once cutover seed: recently-searched legacy scopes
    // start converged so first boot does not re-sweep the back-catalog.
    // Spawned so startup stays non-blocking; the cycle racing the seed is
    // harmless (either path only causes a safe converge). With acquisition
    // off it waits until acquisition is turned on.
    if acquisition_enabled {
        spawn_legacy_convergence_seed(&app);
    }

    // Run initial health checks after a short delay to let services initialize
    {
        let app = app.clone();
        tokio::spawn(async move {
            tokio::time::sleep(std::time::Duration::from_secs(30)).await;
            if let Err(error) = app
                .run_scheduled_job_now(JobKey::HealthChecks, JobTriggerSource::ScheduledStartup)
                .await
            {
                warn!(error = %error, "initial health checks failed");
            }
        });
    }

    // Refresh managed Prowlarr children as soon as the app is up so startup
    // picks up upstream indexer/config changes without waiting for the first
    // 5-minute interval.
    {
        let app = app.clone();
        tokio::spawn(async move {
            if let Err(error) = app
                .run_scheduled_job_now(JobKey::ProwlarrSync, JobTriggerSource::ScheduledStartup)
                .await
            {
                warn!(error = %error, "initial Prowlarr sync failed");
            }
        });
    }
    {
        let app = app.clone();
        tokio::spawn(async move {
            let actor = crate::identity::scryer_caller();
            if let Err(error) = app.refresh_enabled_direct_nab_caps_snapshots(&actor).await {
                warn!(error = %error, "initial direct indexer caps refresh failed");
            }
        });
    }

    app.advertise_job_next_run_at(
        JobKey::PluginRegistryRefresh,
        Utc::now() + chrono::Duration::hours(1),
    )
    .await;
    app.advertise_job_next_run_at(
        JobKey::HealthChecks,
        Utc::now() + chrono::Duration::seconds(30),
    )
    .await;
    app.advertise_job_next_run_at(
        JobKey::StagedNzbPrune,
        Utc::now() + chrono::Duration::hours(1),
    )
    .await;
    app.advertise_job_next_run_at(
        JobKey::FullHashBackfill,
        Utc::now() + chrono::Duration::minutes(15),
    )
    .await;
    app.advertise_job_next_run_at(
        JobKey::Housekeeping,
        Utc::now() + chrono::Duration::hours(24),
    )
    .await;
    app.advertise_job_next_run_at(
        JobKey::ProwlarrSync,
        Utc::now() + chrono::Duration::minutes(5),
    )
    .await;
    // The advertised next run has to follow the worker tick: a fixed minute
    // here made the jobs view promise a sweep four minutes before the worker
    // would actually wake for it.
    let rss_sync_tick = crate::acquisition::rss::rss_sync_tick_period();
    if acquisition_enabled {
        advertise_acquisition_job_schedule(&app, true, rss_sync_tick).await;
    }

    // Lifecycle evaluation runs on an eight-hour
    // cadence, offset by a per-instance jitter so a fleet of instances does not
    // sweep their libraries in lockstep. The jitter window is deliberately much
    // smaller than the cadence: it exists to spread load, not to delay the
    // first pass by most of a working day. The job itself re-reads the instance
    // gate at the start of every run, so an operator arming or disarming
    // evaluation never has to restart Scryer.
    let lifecycle_evaluation_cadence = std::time::Duration::from_secs(
        crate::jobs::LIFECYCLE_RULE_EVALUATION_INTERVAL_SECONDS as u64,
    );
    let lifecycle_evaluation_offset = match app.discovery_scheduler_seed().await {
        Ok(seed) => crate::scheduler::stable_jitter_offset(
            &seed,
            // Stable jitter seed, not a name: changing it moves every instance's offset.
            "maintenance_rule_evaluation",
            "global",
            LIFECYCLE_EVALUATION_JITTER_WINDOW,
        ),
        Err(error) => {
            warn!(error = %error, "could not resolve the scheduler seed; lifecycle evaluation runs unjittered");
            std::time::Duration::ZERO
        }
    };
    app.advertise_job_next_run_at(
        JobKey::LifecycleRuleEvaluation,
        Utc::now()
            + chrono::Duration::from_std(lifecycle_evaluation_offset)
                .unwrap_or_else(|_| chrono::Duration::zero()),
    )
    .await;

    let media_server_signal_cadence = std::time::Duration::from_secs(
        crate::jobs::MEDIA_SERVER_SIGNAL_SYNC_INTERVAL_SECONDS as u64,
    );
    let media_server_signal_offset = match app.discovery_scheduler_seed().await {
        Ok(seed) => crate::scheduler::stable_jitter_offset(
            &seed,
            "media_server_signal_sync",
            "global",
            MEDIA_SERVER_SIGNAL_SYNC_JITTER_WINDOW,
        ),
        Err(error) => {
            warn!(error = %error, "could not resolve the scheduler seed; media-server signal sync runs unjittered");
            std::time::Duration::ZERO
        }
    };
    app.advertise_job_next_run_at(
        JobKey::MediaServerSignalSync,
        Utc::now()
            + chrono::Duration::from_std(media_server_signal_offset)
                .unwrap_or_else(|_| chrono::Duration::zero()),
    )
    .await;

    let list_sync_cadence =
        std::time::Duration::from_secs(crate::jobs::LIST_SYNC_INTERVAL_SECONDS as u64);
    let list_sync_offset = std::time::Duration::from_secs(
        crate::jobs::LIST_SYNC_INITIAL_DELAY_SECONDS as u64,
    ) + match app.discovery_scheduler_seed().await {
        Ok(seed) => crate::scheduler::stable_jitter_offset(
            &seed,
            "list_sync",
            "global",
            LIST_SYNC_JITTER_WINDOW,
        ),
        Err(error) => {
            warn!(error = %error, "could not resolve the scheduler seed; list sync runs unjittered");
            std::time::Duration::ZERO
        }
    };
    app.advertise_job_next_run_at(
        JobKey::ListSync,
        Utc::now()
            + chrono::Duration::from_std(list_sync_offset)
                .unwrap_or_else(|_| chrono::Duration::zero()),
    )
    .await;

    let acquisition_poll_period =
        std::time::Duration::from_secs(settings.poll_interval_seconds.max(1) as u64);
    let mut poll_interval = new_skip_interval(acquisition_poll_period);
    let mut walk_cadence = AcquisitionWalkCadence::new(
        acquisition_poll_period,
        std::time::Duration::from_secs(settings.walk_interval_seconds.max(1) as u64),
    );
    let mut registry_refresh_interval = tokio::time::interval(std::time::Duration::from_hours(1));
    let mut health_check_interval = tokio::time::interval(std::time::Duration::from_hours(6));
    let mut staged_nzb_prune_interval = tokio::time::interval(std::time::Duration::from_hours(1));
    let mut housekeeping_interval = tokio::time::interval(std::time::Duration::from_hours(24));
    let mut prowlarr_sync_interval = tokio::time::interval(std::time::Duration::from_mins(5));
    let mut direct_indexer_caps_interval =
        tokio::time::interval(std::time::Duration::from_hours(24));
    // Not a fixed period: the worker only *considers* RSS on a tick, so a
    // cadence shorter than its tick could never take effect. The cadence knob
    // therefore pulls the tick down with it, and the tick knob moves it
    // directly.
    let mut rss_sync_interval = tokio::time::interval(rss_sync_tick);
    let mut lifecycle_evaluation_interval = tokio::time::interval_at(
        tokio::time::Instant::now() + lifecycle_evaluation_offset,
        lifecycle_evaluation_cadence,
    );
    lifecycle_evaluation_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut media_server_signal_interval = tokio::time::interval_at(
        tokio::time::Instant::now() + media_server_signal_offset,
        media_server_signal_cadence,
    );
    let mut list_sync_interval = tokio::time::interval_at(
        tokio::time::Instant::now() + list_sync_offset,
        list_sync_cadence,
    );
    list_sync_interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut watchdog_interval = new_skip_interval(SCHEDULED_TASK_WATCHDOG_PERIOD);

    // Consume immediate intervals.
    poll_interval.tick().await;
    registry_refresh_interval.tick().await;
    health_check_interval.tick().await;
    staged_nzb_prune_interval.tick().await;
    housekeeping_interval.tick().await;
    prowlarr_sync_interval.tick().await;
    direct_indexer_caps_interval.tick().await;
    rss_sync_interval.tick().await;
    watchdog_interval.tick().await;

    {
        let app = app.clone();
        let token = token.child_token();
        tokio::spawn(async move {
            run_discovery_sync_worker(app, token).await;
        });
    }
    {
        let app = app.clone();
        let token = token.child_token();
        tokio::spawn(async move {
            crate::lifecycle_rules::playback_watch::run_lifecycle_playback_watcher(app, token)
                .await;
        });
    }

    // A process that died mid-grab left intents no client confirmed. They
    // predate this process, so they are released now rather than a poll
    // interval (or a grace period) from now; the release is idempotent, so a
    // poll tick that overlaps it settles nothing twice.
    {
        let app = app.clone();
        tokio::spawn(async move {
            release_unconfirmed_grab_intents(&app).await;
        });
    }

    let wake = app.runtime.acquisition.acquisition_wake.clone();
    // Armed only while an external announcement is parked. One whose delay ran
    // out while Scryer was down is due shortly after start, not a recheck away.
    let parked_announcement_wake = app.runtime.acquisition.parked_announcement_wake.clone();
    let mut parked_announcement_at = arm_parked_announcement_check(&app)
        .await
        .map(|at| at.min(tokio::time::Instant::now() + std::time::Duration::from_mins(1)));
    // The walk interval and the stored acquisition switch apply without a
    // restart. The poll interval, and so the failure check's cadence, is
    // still read once at startup.
    let mut settings_changed = app.runtime.events.settings_changed_broadcast.subscribe();

    /// Run a scheduled task inside a spawned task to isolate panics.
    /// If the task panics, the error is logged, the scheduler loop continues,
    /// and the caller gets `None` instead of the task's output.
    ///
    /// The supervisor runs this wrapper as the job's detached task, so the
    /// metrics below are recorded when the job itself finishes. The inner
    /// spawn also means the job body is never aborted if the supervisor is
    /// dropped: it detaches and runs to completion.
    async fn run_task<T: Send + 'static>(
        task_name: &'static str,
        fut: impl std::future::Future<Output = T> + Send + 'static,
    ) -> Option<T> {
        let t = std::time::Instant::now();
        let outcome = tokio::spawn(fut).await;
        // Freshness: a counter that stops moving is indistinguishable from a
        // scrape that never happened, so record *when* the task last ran at
        // all (panic included) and, separately, when it last got through its
        // body. The task future is `()`-typed, so returning at all is the only
        // success signal available here.
        let now = crate::metrics_support::unix_seconds(Utc::now());
        metrics::gauge!(
            crate::metrics_support::TASK_LAST_RUN_TIMESTAMP_SECONDS,
            "task" => task_name
        )
        .set(now);
        let output = match outcome {
            Ok(output) => {
                metrics::gauge!(
                    crate::metrics_support::TASK_LAST_SUCCESS_TIMESTAMP_SECONDS,
                    "task" => task_name
                )
                .set(now);
                Some(output)
            }
            Err(e) => {
                tracing::error!(
                    task = task_name,
                    error = %e,
                    "CRITICAL: scheduled task panicked — scheduler continues but this task failed"
                );
                metrics::counter!("scryer_task_panics_total", "task" => task_name).increment(1);
                None
            }
        };
        metrics::counter!("scryer_task_runs_total", "task" => task_name).increment(1);
        metrics::histogram!("scryer_task_duration_seconds", "task" => task_name)
            .record(t.elapsed().as_secs_f64());
        output
    }

    /// What a scheduled job's detached task hands back to the loop: the cycle
    /// outcome for the acquisition cycle, `None` for every other job and for
    /// a cycle that panicked.
    type ScheduledJobOutput = Option<BackgroundAcquisitionCycleOutcome>;

    /// Admit one interval job as its own detached task. A tick that lands
    /// while the job is still running is skipped; the job advertised its next
    /// run when the running pass started, and that time has now passed, so
    /// the next real chance — one cadence out — is advertised instead.
    async fn admit_scheduled_job<Job>(
        app: &AppUseCase,
        supervisor: &mut ScheduledTaskSupervisor<ScheduledJobOutput>,
        task_name: &'static str,
        cadence: std::time::Duration,
        next_run: Option<(JobKey, chrono::Duration)>,
        job: impl FnOnce(AppUseCase) -> Job,
    ) where
        Job: std::future::Future<Output = ()> + Send + 'static,
    {
        let job = job(app.clone());
        let admitted = supervisor.try_spawn(
            task_name,
            scheduled_task_overdue_budget(cadence),
            async move {
                run_task(task_name, job).await;
                None
            },
        );
        if !admitted && let Some((job_key, next_run_in)) = next_run {
            app.advertise_job_next_run_at(job_key, Utc::now() + next_run_in)
                .await;
        }
    }

    /// Start one convergence cycle as its own detached task through the
    /// panic-isolating wrapper. Its outcome comes back through the
    /// supervisor so the loop can record the walk and re-arm on deferred
    /// work; a cycle that panicked reports the default outcome — nothing
    /// deferred — so a panicking cycle cannot drive a retry loop.
    ///
    /// Returns the trigger and pass the loop needs when the cycle finishes,
    /// or `None` when a cycle is already running and this one was skipped.
    fn spawn_acquisition_cycle(
        app: &AppUseCase,
        supervisor: &mut ScheduledTaskSupervisor<ScheduledJobOutput>,
        walk_cadence: &mut AcquisitionWalkCadence,
        trigger: BackgroundAcquisitionTrigger,
    ) -> Option<(BackgroundAcquisitionTrigger, BackgroundAcquisitionPass)> {
        let app = app.clone();
        // The walk's slice is its intensity's share of walking plus the idle
        // gap the cadence rests after it.
        let rest = walk_cadence.min_walk_gap();
        let services = app.runtime.jobs.service_tracker.clone();
        let admitted =
            admit_background_acquisition_pass(supervisor, walk_cadence, trigger, |pass, _| {
                run_task(BACKGROUND_ACQUISITION_CYCLE_TASK, async move {
                    run_background_acquisition_cycle(&app, pass, WalkBudget::Share { rest }).await
                })
            });
        // A walk that was due but held back (an RSS sync, or the rest after
        // the last walk) waits; the first tick after the hold walks.
        if admitted.is_some() && walk_cadence.walk_held {
            let gap_ends = tokio::time::Instant::now()
                + walk_cadence.walk_gap_remaining(tokio::time::Instant::now());
            services.waiting(
                ServiceKey::WantedWalk,
                crate::jobs::services::wall_clock_at(gap_ends),
            );
        }
        admitted
    }

    let mut supervisor = ScheduledTaskSupervisor::<ScheduledJobOutput>::new();
    // The running cycle's trigger and pass, held until it finishes. A wake or
    // a deferred-work deadline that arrives meanwhile is not dropped: its
    // select arm waits, and it runs as soon as the cycle finishes, exactly as
    // it did when the loop itself was busy running the cycle.
    let mut acquisition_cycle: Option<(BackgroundAcquisitionTrigger, BackgroundAcquisitionPass)> =
        None;

    // Bounded re-arm for a scope whose every uncovered indexer was cooling
    // down: the cooldown lifts on its own and re-arms nothing, so without this
    // the scope waits out the full tick. Only a cooldown that expires *inside*
    // the poll interval arms it — an untimed deferral (an exhausted quota) and
    // a title an interactive walk holds both wait for the tick, the latter
    // until the next walk, since the job does not wake the poller when it
    // releases the lock. One pending deadline at a time, and floored so a
    // condition that has just lifted cannot spin the loop.
    let mut deferred_retry_at: Option<tokio::time::Instant> = None;

    loop {
        // Recreated each iteration from an absolute deadline, so re-entering
        // the select never pushes the re-arm further out.
        let deferred_retry_deadline = deferred_retry_at
            .unwrap_or_else(|| tokio::time::Instant::now() + std::time::Duration::from_hours(1));
        let parked_announcement_deadline = parked_announcement_at
            .unwrap_or_else(|| tokio::time::Instant::now() + std::time::Duration::from_hours(1));
        tokio::select! {
            _ = token.cancelled() => {
                info!("background acquisition poller shutting down");
                break;
            }
            Some(completion) = supervisor.join_next(), if !supervisor.is_empty() => {
                // Each of these can change which announcements are parked.
                if matches!(
                    completion.name,
                    PENDING_RELEASES_TASK | RSS_SYNC_TASK | BACKGROUND_ACQUISITION_CYCLE_TASK
                ) {
                    parked_announcement_wake.notify_one();
                }
                if completion.name == BACKGROUND_ACQUISITION_CYCLE_TASK
                    && let Some((trigger, pass)) = acquisition_cycle.take()
                {
                    let outcome = completion.result.ok().flatten().unwrap_or_default();
                    walk_cadence.record(pass, outcome, tokio::time::Instant::now());
                    // A deferred-work cycle drops the deadline that fired it
                    // rather than carrying it forward, so a cycle that clears
                    // the deferral disarms the timer entirely.
                    let armed = match trigger {
                        BackgroundAcquisitionTrigger::DeferredRetry => None,
                        BackgroundAcquisitionTrigger::Wake
                        | BackgroundAcquisitionTrigger::PollTick => deferred_retry_at,
                    };
                    let now = tokio::time::Instant::now();
                    deferred_retry_at = arm_deferred_acquisition_retry(
                        outcome,
                        armed,
                        acquisition_poll_period,
                        walk_cadence.walk_gap_remaining(now),
                    );
                } else if let Err(error) = completion.result {
                    warn!(
                        task = completion.name,
                        elapsed_secs = completion.elapsed.as_secs(),
                        %error,
                        "scheduled task worker failed"
                    );
                }
            }
            _ = watchdog_interval.tick(), if !supervisor.is_empty() => {
                supervisor.report_overdue(tokio::time::Instant::now());
            }
            _ = wake.notified(), if acquisition_enabled && acquisition_cycle.is_none() => {
                acquisition_cycle = spawn_acquisition_cycle(
                    &app,
                    &mut supervisor,
                    &mut walk_cadence,
                    BackgroundAcquisitionTrigger::Wake,
                );
            }
            _ = poll_interval.tick() => {
                // A tick during a running cycle is skipped and counted; only an
                // admitted cycle moves the walk count.
                if acquisition_enabled && let Some(cycle) = spawn_acquisition_cycle(
                    &app,
                    &mut supervisor,
                    &mut walk_cadence,
                    BackgroundAcquisitionTrigger::PollTick,
                ) {
                    acquisition_cycle = Some(cycle);
                }
            }
            _ = tokio::time::sleep_until(deferred_retry_deadline), if acquisition_enabled && deferred_retry_at.is_some() && acquisition_cycle.is_none() => {
                acquisition_cycle = spawn_acquisition_cycle(
                    &app,
                    &mut supervisor,
                    &mut walk_cadence,
                    BackgroundAcquisitionTrigger::DeferredRetry,
                );
            }
            changed = settings_changed.recv() => {
                // Every settings writer reaches this broadcast, including the
                // ones that do not go through `publish_settings_changed`.
                if crate::acquisition::target_cache::settings_change_may_move_targets(&changed) {
                    app.runtime.acquisition.target_cache.mark_everything();
                }
                let walk_changed = settings_change_may_touch(
                    &changed,
                    crate::settings::runtime::ACQUISITION_WALK_INTERVAL_SECONDS_KEY,
                );
                // The environment switch is read once; only the stored
                // setting can turn acquisition back on while running.
                let enabled_changed = env_allows_acquisition
                    && settings_change_may_touch(
                        &changed,
                        crate::settings::runtime::ACQUISITION_ENABLED_KEY,
                    );
                if walk_changed || enabled_changed {
                    match app.acquisition_settings().await {
                        Ok(settings) => {
                            if walk_changed {
                                walk_cadence.set_walk_period(std::time::Duration::from_secs(
                                    settings.walk_interval_seconds.max(1) as u64,
                                ));
                            }
                            if enabled_changed && settings.enabled != acquisition_enabled {
                                acquisition_enabled = settings.enabled;
                                info!(acquisition_enabled, "background acquisition switched");
                                if acquisition_enabled {
                                    // Their ticks went unpolled while off;
                                    // restart them so missed ticks do not
                                    // fire back to back.
                                    rss_sync_interval.reset();
                                    parked_announcement_wake.notify_one();
                                    // A no-op once seeded, so an instance
                                    // started with acquisition off still gets
                                    // its seed before the first walk.
                                    spawn_legacy_convergence_seed(&app);
                                }
                                advertise_acquisition_job_schedule(
                                    &app,
                                    acquisition_enabled,
                                    rss_sync_tick,
                                )
                                .await;
                            }
                        }
                        Err(error) => {
                            warn!(error = %error, "failed to reload the acquisition settings");
                        }
                    }
                }
            }
            _ = registry_refresh_interval.tick() => {
                admit_scheduled_job(&app, &mut supervisor, "registry_refresh", std::time::Duration::from_hours(1), Some((JobKey::PluginRegistryRefresh, chrono::Duration::hours(1))), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::PluginRegistryRefresh,
                        Utc::now() + chrono::Duration::hours(1),
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::PluginRegistryRefresh, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "periodic plugin registry refresh failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "registry_refresh").increment(1);
                    }
                }).await;
            }
            _ = health_check_interval.tick() => {
                admit_scheduled_job(&app, &mut supervisor, "health_check", std::time::Duration::from_hours(6), Some((JobKey::HealthChecks, chrono::Duration::hours(6))), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::HealthChecks,
                        Utc::now() + chrono::Duration::hours(6),
                    ).await;
                    if let Err(err) = app.run_scheduled_job_now(JobKey::HealthChecks, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %err, "periodic health checks failed");
                    }
                }).await;
            }
            _ = staged_nzb_prune_interval.tick() => {
                admit_scheduled_job(&app, &mut supervisor, "staged_nzb_prune", std::time::Duration::from_hours(1), Some((JobKey::StagedNzbPrune, chrono::Duration::hours(1))), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::StagedNzbPrune,
                        Utc::now() + chrono::Duration::hours(1),
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::StagedNzbPrune, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "periodic staged nzb prune failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "staged_nzb_prune").increment(1);
                    }
                }).await;
            }
            _ = housekeeping_interval.tick() => {
                admit_scheduled_job(&app, &mut supervisor, "housekeeping", std::time::Duration::from_hours(24), Some((JobKey::Housekeeping, chrono::Duration::hours(24))), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::Housekeeping,
                        Utc::now() + chrono::Duration::hours(24),
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::Housekeeping, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "periodic housekeeping failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "housekeeping").increment(1);
                    }
                }).await;
            }
            _ = parked_announcement_wake.notified(), if acquisition_enabled => {
                parked_announcement_at = arm_parked_announcement_check(&app).await;
            }
            _ = tokio::time::sleep_until(parked_announcement_deadline), if acquisition_enabled && parked_announcement_at.is_some() => {
                // The pass re-arms this when it ends.
                parked_announcement_at = None;
                admit_scheduled_job(&app, &mut supervisor, PENDING_RELEASES_TASK, crate::acquisition::rss::external::PARKED_ANNOUNCEMENT_RECHECK, None, move |app| async move {
                    if let Err(e) = app.run_scheduled_job_now(JobKey::PendingReleaseProcessing, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "pending release processor failed");
                        metrics::counter!("scryer_task_errors_total", "task" => PENDING_RELEASES_TASK).increment(1);
                    }
                }).await;
            }
            _ = prowlarr_sync_interval.tick() => {
                admit_scheduled_job(&app, &mut supervisor, "prowlarr_sync", std::time::Duration::from_mins(5), Some((JobKey::ProwlarrSync, chrono::Duration::minutes(5))), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::ProwlarrSync,
                        Utc::now() + chrono::Duration::minutes(5),
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::ProwlarrSync, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "periodic Prowlarr sync failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "prowlarr_sync").increment(1);
                    }
                }).await;
            }
            _ = direct_indexer_caps_interval.tick() => {
                admit_scheduled_job(&app, &mut supervisor, "direct_indexer_caps", std::time::Duration::from_hours(24), None, move |app| async move {
                    let actor = crate::identity::scryer_caller();
                    if let Err(error) = app.refresh_enabled_direct_nab_caps_snapshots(&actor).await {
                        warn!(error = %error, "periodic direct indexer caps refresh failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "direct_indexer_caps").increment(1);
                    }
                }).await;
            }
            _ = lifecycle_evaluation_interval.tick() => {
                let cadence = lifecycle_evaluation_cadence;
                let next_run_in =
                    chrono::Duration::from_std(cadence).unwrap_or_else(|_| chrono::Duration::hours(8));
                admit_scheduled_job(&app, &mut supervisor, "lifecycle_rule_evaluation", cadence, Some((JobKey::LifecycleRuleEvaluation, next_run_in)), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::LifecycleRuleEvaluation,
                        Utc::now() + next_run_in,
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::LifecycleRuleEvaluation, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "scheduled lifecycle rule evaluation failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "lifecycle_rule_evaluation").increment(1);
                    }
                }).await;
            }
            _ = media_server_signal_interval.tick() => {
                let cadence = media_server_signal_cadence;
                let next_run_in =
                    chrono::Duration::from_std(cadence).unwrap_or_else(|_| chrono::Duration::hours(6));
                admit_scheduled_job(&app, &mut supervisor, "media_server_signal_sync", cadence, Some((JobKey::MediaServerSignalSync, next_run_in)), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::MediaServerSignalSync,
                        Utc::now() + next_run_in,
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::MediaServerSignalSync, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "scheduled media-server signal sync failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "media_server_signal_sync").increment(1);
                    }
                }).await;
            }
            _ = list_sync_interval.tick() => {
                let cadence = list_sync_cadence;
                let next_run_in =
                    chrono::Duration::from_std(cadence).unwrap_or_else(|_| chrono::Duration::minutes(15));
                admit_scheduled_job(&app, &mut supervisor, "list_sync", cadence, Some((JobKey::ListSync, next_run_in)), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::ListSync,
                        Utc::now() + next_run_in,
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::ListSync, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "scheduled list sync failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "list_sync").increment(1);
                    }
                }).await;
            }
            _ = rss_sync_interval.tick(), if acquisition_enabled => {
                let next_run_in = rss_sync_next_run_delta(rss_sync_tick);
                admit_scheduled_job(&app, &mut supervisor, RSS_SYNC_TASK, rss_sync_tick, Some((JobKey::RssSync, next_run_in)), move |app| async move {
                    app.advertise_job_next_run_at(
                        JobKey::RssSync,
                        Utc::now() + next_run_in,
                    ).await;
                    if let Err(e) = app.run_scheduled_job_now(JobKey::RssSync, JobTriggerSource::ScheduledInterval).await {
                        warn!(error = %e, "periodic RSS sync failed");
                        metrics::counter!("scryer_task_errors_total", "task" => "rss_sync").increment(1);
                    }
                }).await;
            }
        }
    }
    // Stop admitting jobs at shutdown, but let every admitted job settle its
    // durable state instead of detaching it from the scheduler lifecycle.
    if !supervisor.is_empty() {
        info!(
            in_flight = supervisor.in_flight.len(),
            "background acquisition poller waiting for running scheduled tasks"
        );
    }
    while let Some(completion) = supervisor.join_next().await {
        if let Err(error) = completion.result {
            warn!(
                task = completion.name,
                %error,
                "scheduled task worker failed during shutdown"
            );
        }
    }
}

async fn run_discovery_sync_worker(app: AppUseCase, token: tokio_util::sync::CancellationToken) {
    // The acquisition poller spawns this worker, so awaiting the startup pass here
    // keeps service startup nonblocking while preventing overlapping discovery runs.
    let discovery_sync_wake = app.runtime.jobs.discovery_sync_wake.clone();
    let mut delay = tokio::select! {
        _ = token.cancelled() => return,
        delay = run_discovery_sync_once(&app, JobTriggerSource::ScheduledStartup) => delay,
    };

    loop {
        tokio::select! {
            _ = token.cancelled() => return,
            _ = tokio::time::sleep(delay) => {}
            _ = discovery_sync_wake.notified() => {}
        }

        if let Some(next_run_at) = app
            .runtime
            .jobs
            .job_run_tracker
            .next_run_at(JobKey::DiscoverySync)
            .await
            && next_run_at > Utc::now()
        {
            delay = discovery_sync_delay_until(next_run_at);
            continue;
        }

        delay = run_discovery_sync_once(&app, JobTriggerSource::ScheduledInterval).await;
    }
}

async fn run_discovery_sync_once(
    app: &AppUseCase,
    trigger_source: JobTriggerSource,
) -> std::time::Duration {
    let started = std::time::Instant::now();
    if let Err(error) = app
        .run_scheduled_job_now(JobKey::DiscoverySync, trigger_source)
        .await
    {
        warn!(
            error = %error,
            trigger_source = trigger_source.as_str(),
            "discovery sync failed"
        );
        metrics::counter!("scryer_task_errors_total", "task" => "discovery_sync").increment(1);
    }
    metrics::counter!("scryer_task_runs_total", "task" => "discovery_sync").increment(1);
    metrics::histogram!("scryer_task_duration_seconds", "task" => "discovery_sync")
        .record(started.elapsed().as_secs_f64());

    app.runtime
        .jobs
        .job_run_tracker
        .next_run_at(JobKey::DiscoverySync)
        .await
        .map(discovery_sync_delay_until)
        .unwrap_or_else(|| std::time::Duration::from_hours(24))
}

fn discovery_sync_delay_until(next_run_at: DateTime<Utc>) -> std::time::Duration {
    (next_run_at - Utc::now())
        .to_std()
        .ok()
        .filter(|delay| *delay >= std::time::Duration::from_mins(1))
        .unwrap_or_else(|| std::time::Duration::from_mins(1))
}

#[cfg(all(test, unit_test_group = "5"))]
mod task_runner_tests {
    use super::*;
    use crate::acquisition::targets::AcquisitionTarget;
    use std::assert_matches;

    #[tokio::test]
    async fn scheduled_evaluation_dispatch_is_nonblocking_and_single_flight() {
        let mut tasks = ScheduledTaskSupervisor::<()>::new();
        let budget = scheduled_task_overdue_budget(secs(60));
        let (started, started_rx) = tokio::sync::oneshot::channel();
        let (finish, finish_rx) = tokio::sync::oneshot::channel();
        assert!(
            tasks.try_spawn("lifecycle_rule_evaluation", budget, async move {
                started.send(()).unwrap();
                finish_rx.await.unwrap();
            })
        );
        started_rx.await.unwrap();
        assert!(
            !tasks.try_spawn("lifecycle_rule_evaluation", budget, async {
                panic!("a second tick must not queue another evaluation");
            })
        );
        // Unrelated work remains schedulable while evaluation is held.
        let unrelated = tokio::spawn(async { 42 });
        assert_eq!(unrelated.await.unwrap(), 42);
        assert!(tasks.tasks.try_join_next().is_none());
        finish.send(()).unwrap();
        let done = tasks.join_next().await.unwrap();
        assert_eq!(done.name, "lifecycle_rule_evaluation");
        done.result.unwrap();
        assert!(tasks.try_spawn("lifecycle_rule_evaluation", budget, async {}));
        tasks.join_next().await.unwrap().result.unwrap();
        assert!(tasks.is_empty());
    }

    /// Bound for a test whose every wait is on a condition: with the clock
    /// paused it only fires if that condition never comes, failing the test
    /// instead of hanging it.
    const SUPERVISOR_TEST_BOUND: std::time::Duration =
        std::time::Duration::from_hours(24 * 7);

    /// The value of a `task`-labelled counter in a debugging snapshot.
    fn task_counter(
        snapshotter: &metrics_util::debugging::Snapshotter,
        name: &str,
        task: &str,
    ) -> Option<u64> {
        snapshotter
            .snapshot()
            .into_vec()
            .into_iter()
            .find_map(|(key, _, _, value)| {
                let key = key.key();
                let labelled = key
                    .labels()
                    .any(|label| label.key() == "task" && label.value() == task);
                match value {
                    metrics_util::debugging::DebugValue::Counter(count)
                        if key.name() == name && labelled =>
                    {
                        Some(count)
                    }
                    _ => None,
                }
            })
    }

    #[tokio::test(start_paused = true)]
    async fn a_held_job_does_not_stop_a_sibling_interval_from_running() {
        tokio::time::timeout(SUPERVISOR_TEST_BOUND, async {
            let mut supervisor = ScheduledTaskSupervisor::<()>::new();
            let budget = scheduled_task_overdue_budget(secs(60));
            let (held_started, held_started_rx) = tokio::sync::oneshot::channel();
            let (release_held, held) = tokio::sync::oneshot::channel::<()>();
            assert!(supervisor.try_spawn("rss_sync", budget, async move {
                held_started.send(()).unwrap();
                let _ = held.await;
            }));
            held_started_rx.await.unwrap();

            // A sibling on its own interval keeps firing and finishing while
            // the held job never returns.
            let mut sibling_interval = tokio::time::interval(secs(60));
            sibling_interval.tick().await;
            let sibling_runs = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let mut sibling_completions = 0;
            while sibling_completions < 3 {
                tokio::select! {
                    biased;
                    Some(done) = supervisor.join_next(), if !supervisor.is_empty() => {
                        assert_eq!(done.name, "pending_releases", "the held job must not finish");
                        done.result.unwrap();
                        sibling_completions += 1;
                    }
                    _ = sibling_interval.tick() => {
                        let runs = Arc::clone(&sibling_runs);
                        assert!(supervisor.try_spawn("pending_releases", budget, async move {
                            runs.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        }));
                    }
                }
            }
            assert_eq!(sibling_runs.load(std::sync::atomic::Ordering::SeqCst), 3);
            assert!(supervisor.is_running("rss_sync"));

            release_held.send(()).unwrap();
            let done = supervisor.join_next().await.unwrap();
            assert_eq!(done.name, "rss_sync");
            done.result.unwrap();
            assert!(supervisor.is_empty());
        })
        .await
        .expect("sibling runs must complete while the held job is pending");
    }

    #[tokio::test(start_paused = true)]
    async fn a_tick_during_a_running_job_is_skipped_not_duplicated() {
        use metrics_util::debugging::DebuggingRecorder;

        tokio::time::timeout(SUPERVISOR_TEST_BOUND, async {
            let mut supervisor = ScheduledTaskSupervisor::<()>::new();
            let budget = scheduled_task_overdue_budget(secs(15 * 60));
            let starts = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            let (release, held) = tokio::sync::oneshot::channel::<()>();
            let (started, started_rx) = tokio::sync::oneshot::channel();
            let first_starts = Arc::clone(&starts);
            assert!(supervisor.try_spawn("rss_sync", budget, async move {
                first_starts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                started.send(()).unwrap();
                let _ = held.await;
            }));
            started_rx.await.unwrap();

            let recorder = DebuggingRecorder::new();
            let snapshotter = recorder.snapshotter();
            let admitted = metrics::with_local_recorder(&recorder, || {
                let overlapping_starts = Arc::clone(&starts);
                supervisor.try_spawn("rss_sync", budget, async move {
                    overlapping_starts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                })
            });
            assert!(!admitted, "an overlapping tick must not start a second run");
            assert_eq!(supervisor.in_flight.len(), 1);
            assert_eq!(
                task_counter(
                    &snapshotter,
                    "scryer_task_skipped_overlapping_total",
                    "rss_sync"
                ),
                Some(1)
            );

            release.send(()).unwrap();
            let done = supervisor.join_next().await.unwrap();
            assert_eq!(done.name, "rss_sync");
            done.result.unwrap();
            assert!(supervisor.is_empty());
            // The refused body was dropped, never run.
            assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 1);

            // Once the run has finished the next tick is admitted again.
            let next_starts = Arc::clone(&starts);
            assert!(supervisor.try_spawn("rss_sync", budget, async move {
                next_starts.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            }));
            supervisor.join_next().await.unwrap().result.unwrap();
            assert_eq!(starts.load(std::sync::atomic::Ordering::SeqCst), 2);
        })
        .await
        .expect("the held run must finish once released");
    }

    #[tokio::test(start_paused = true)]
    async fn supervisor_admits_one_background_acquisition_pass_whatever_its_variant() {
        use BackgroundAcquisitionPass::{FailureCheckWalkHeld, Full};
        use BackgroundAcquisitionTrigger::{DeferredRetry, PollTick, Wake};

        tokio::time::timeout(SUPERVISOR_TEST_BOUND, async {
            let mut supervisor = ScheduledTaskSupervisor::<()>::new();
            let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
            let (release, held) = tokio::sync::oneshot::channel::<()>();
            let first = admit_background_acquisition_pass(
                &mut supervisor,
                &mut cadence,
                Wake,
                |pass, budget| {
                    assert_eq!(pass, Full);
                    assert_eq!(budget, scheduled_task_overdue_budget(secs(300)));
                    async move {
                        let _ = held.await;
                    }
                },
            );
            assert_eq!(first, Some((Wake, Full)));

            // A failure-check tick and a deferred retry both find the walk
            // running and are dropped without building their pass at all.
            let built = Arc::new(std::sync::atomic::AtomicUsize::new(0));
            for trigger in [PollTick, DeferredRetry] {
                let built = Arc::clone(&built);
                let refused = admit_background_acquisition_pass(
                    &mut supervisor,
                    &mut cadence,
                    trigger,
                    move |_, _| {
                        built.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                        async {}
                    },
                );
                assert_eq!(refused, None);
            }
            assert_eq!(built.load(std::sync::atomic::Ordering::SeqCst), 0);

            release.send(()).unwrap();
            let done = supervisor.join_next().await.unwrap();
            assert_eq!(done.name, BACKGROUND_ACQUISITION_CYCLE_TASK);
            cadence.record(
                Full,
                BackgroundAcquisitionCycleOutcome::default(),
                tokio::time::Instant::now(),
            );

            // With the walk finished the next tick runs, as a failure check
            // inside the walk's idle gap.
            let next = admit_background_acquisition_pass(
                &mut supervisor,
                &mut cadence,
                PollTick,
                |_, _| async {},
            );
            assert_eq!(next, Some((PollTick, FailureCheckWalkHeld)));
            supervisor.join_next().await.unwrap().result.unwrap();
        })
        .await
        .expect("the held pass must finish once released");
    }

    #[tokio::test(start_paused = true)]
    async fn the_watchdog_reports_an_overdue_job_without_stopping_it() {
        use metrics_util::debugging::DebuggingRecorder;

        tokio::time::timeout(SUPERVISOR_TEST_BOUND, async {
            let mut supervisor = ScheduledTaskSupervisor::<u32>::new();
            // A one-minute job is floored to the minimum budget.
            let budget = scheduled_task_overdue_budget(secs(60));
            assert_eq!(budget, SCHEDULED_TASK_MIN_OVERDUE_BUDGET);
            assert_eq!(
                scheduled_task_overdue_budget(secs(6 * 3600)),
                secs(6 * 3600)
            );
            let (release, held) = tokio::sync::oneshot::channel::<()>();
            let (started, started_rx) = tokio::sync::oneshot::channel();
            let started_at = tokio::time::Instant::now();
            assert!(supervisor.try_spawn("rss_sync", budget, async move {
                started.send(()).unwrap();
                let _ = held.await;
                7
            }));
            started_rx.await.unwrap();
            assert_eq!(tokio::time::Instant::now(), started_at);

            // Inside its budget: nothing to report.
            tokio::time::advance(budget - secs(1)).await;
            assert!(
                supervisor
                    .report_overdue(tokio::time::Instant::now())
                    .is_empty()
            );

            // Past it: reported once, by name, with how long it has run.
            tokio::time::advance(secs(2)).await;
            let recorder = DebuggingRecorder::new();
            let snapshotter = recorder.snapshotter();
            let overdue = metrics::with_local_recorder(&recorder, || {
                supervisor.report_overdue(tokio::time::Instant::now())
            });
            assert_eq!(
                overdue,
                vec![OverdueScheduledTask {
                    name: "rss_sync",
                    elapsed: tokio::time::Instant::now() - started_at,
                    overdue_after: budget,
                }]
            );
            assert_eq!(
                task_counter(&snapshotter, "scryer_task_overdue_total", "rss_sync"),
                Some(1)
            );

            // Not again on every check, only once per further budget.
            tokio::time::advance(SCHEDULED_TASK_WATCHDOG_PERIOD).await;
            assert!(
                supervisor
                    .report_overdue(tokio::time::Instant::now())
                    .is_empty()
            );
            tokio::time::advance(budget).await;
            let again = supervisor.report_overdue(tokio::time::Instant::now());
            assert_eq!(again.len(), 1);
            assert_eq!(again[0].name, "rss_sync");

            // Reporting never stopped the job: it still finishes with its output.
            assert!(supervisor.is_running("rss_sync"));
            release.send(()).unwrap();
            let done = supervisor.join_next().await.unwrap();
            assert_eq!(done.name, "rss_sync");
            assert_eq!(done.result.unwrap(), 7);
            assert!(
                supervisor
                    .report_overdue(tokio::time::Instant::now())
                    .is_empty()
            );
        })
        .await
        .expect("the watched job must finish once released");
    }

    fn secs(value: u64) -> std::time::Duration {
        std::time::Duration::from_secs(value)
    }

    /// Drive `ticks` poll ticks, recording each pass, and return the passes.
    fn drive_poll_ticks(
        cadence: &mut AcquisitionWalkCadence,
        start: tokio::time::Instant,
        poll: std::time::Duration,
        ticks: u32,
    ) -> Vec<BackgroundAcquisitionPass> {
        (1..=ticks)
            .map(|tick| {
                let now = start + poll * tick;
                let pass = cadence.pass_for(BackgroundAcquisitionTrigger::PollTick, now);
                cadence.record(pass, BackgroundAcquisitionCycleOutcome::default(), now);
                pass
            })
            .collect()
    }

    #[test]
    fn default_cadence_checks_failures_every_tick_and_walks_every_fifth() {
        use BackgroundAcquisitionPass::{
            FailureCheckOnly as Check, FailureCheckWalkHeld as Held, Full,
        };
        let poll = secs(crate::settings::runtime::DEFAULT_ACQUISITION_POLL_INTERVAL_SECONDS as u64);
        let walk = secs(crate::settings::runtime::DEFAULT_ACQUISITION_WALK_INTERVAL_SECONDS as u64);
        assert_eq!((poll, walk), (secs(60), secs(300)));
        let mut cadence = AcquisitionWalkCadence::new(poll, walk);

        let passes = drive_poll_ticks(&mut cadence, tokio::time::Instant::now(), poll, 10);

        // Every tick runs the failure check (every kind of pass does); only
        // every fifth one goes on to walk. The ticks inside the idle gap after
        // a walk hold back a walk for a re-opened scope too.
        assert_eq!(
            passes,
            vec![
                Check, Check, Check, Check, Full, Held, Held, Held, Held, Full
            ]
        );
    }

    #[test]
    fn equal_intervals_walk_on_every_tick_like_the_single_cadence_did() {
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(60));
        let passes = drive_poll_ticks(&mut cadence, tokio::time::Instant::now(), secs(60), 4);
        assert!(
            passes
                .iter()
                .all(|pass| *pass == BackgroundAcquisitionPass::Full)
        );

        // A walk interval shorter than the poll interval cannot beat the tick.
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(20));
        let passes = drive_poll_ticks(&mut cadence, tokio::time::Instant::now(), secs(60), 3);
        assert!(
            passes
                .iter()
                .all(|pass| *pass == BackgroundAcquisitionPass::Full)
        );
    }

    #[test]
    fn a_walk_interval_that_is_not_a_multiple_rounds_up_to_the_next_tick() {
        use BackgroundAcquisitionPass::{
            FailureCheckOnly as Check, FailureCheckWalkHeld as Held, Full,
        };
        let mut cadence = AcquisitionWalkCadence::new(secs(30), secs(100));
        let passes = drive_poll_ticks(&mut cadence, tokio::time::Instant::now(), secs(30), 8);
        assert_eq!(
            passes,
            vec![Check, Check, Check, Full, Held, Held, Held, Full]
        );
    }

    #[test]
    fn a_wake_walks_at_once_and_restarts_the_walk_count() {
        use BackgroundAcquisitionPass::{
            FailureCheckOnly as Check, FailureCheckWalkHeld as Held, Full,
        };
        let start = tokio::time::Instant::now();
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
        assert_eq!(
            drive_poll_ticks(&mut cadence, start, secs(60), 2),
            vec![Check, Check]
        );

        // Two ticks into the interval, a wake does not wait for the fifth.
        let woken_at = start + secs(150);
        let pass = cadence.pass_for(BackgroundAcquisitionTrigger::Wake, woken_at);
        assert_eq!(pass, Full);
        cadence.record(pass, BackgroundAcquisitionCycleOutcome::default(), woken_at);

        // The walk it ran restarts the count and opens the idle gap. The fifth
        // tick after it still falls inside the gap, so its walk is held to the
        // first tick past the gap.
        assert_eq!(
            drive_poll_ticks(&mut cadence, start + secs(120), secs(60), 6),
            vec![Held, Held, Held, Held, Held, Full]
        );

        // A wake right after a walk walks again; a deferred retry right after
        // that waits out the gap, and the first tick after it walks for it.
        let walked_at = start + secs(480);
        let woken_at = walked_at + secs(1);
        let pass = cadence.pass_for(BackgroundAcquisitionTrigger::Wake, woken_at);
        assert_eq!(pass, Full);
        cadence.record(pass, BackgroundAcquisitionCycleOutcome::default(), woken_at);
        assert_eq!(
            cadence.pass_for(
                BackgroundAcquisitionTrigger::DeferredRetry,
                woken_at + secs(1)
            ),
            Held
        );
        assert_eq!(
            cadence.pass_for(BackgroundAcquisitionTrigger::PollTick, woken_at + secs(60)),
            Held
        );
        assert_eq!(
            cadence.pass_for(BackgroundAcquisitionTrigger::PollTick, woken_at + secs(300)),
            Full
        );
    }

    /// The gap is measured from the end of the last walk, not its start: a walk
    /// that ran far past its budget still leaves the machine a full gap before
    /// the next scheduled or re-armed one.
    #[test]
    fn the_idle_gap_holds_the_next_walk_back_after_an_overrun() {
        use BackgroundAcquisitionPass::{FailureCheckWalkHeld as Held, Full};
        use BackgroundAcquisitionTrigger::{DeferredRetry, PollTick, Wake};
        let start = tokio::time::Instant::now();
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
        assert_eq!(cadence.pass_for(Wake, start), Full);
        // The walk overran: it ends forty minutes after it started, by which
        // time its own interval has long passed.
        let ended = start + secs(2400);
        cadence.record(
            Full,
            BackgroundAcquisitionCycleOutcome {
                walked: true,
                ..BackgroundAcquisitionCycleOutcome::default()
            },
            ended,
        );

        // A deferred retry and every tick of the gap run the failure check
        // only.
        assert_eq!(cadence.pass_for(DeferredRetry, ended + secs(5)), Held);
        for tick in 1..=4 {
            assert_eq!(
                cadence.pass_for(PollTick, ended + secs(60) * tick),
                Held,
                "tick {tick} is inside the gap"
            );
        }
        // One second short of the gap is still inside it.
        assert_eq!(cadence.pass_for(PollTick, ended + secs(299)), Held);
        // The first tick at the gap's end walks.
        assert_eq!(cadence.pass_for(PollTick, ended + secs(300)), Full);
    }

    /// A wake is what a title add, a profile change or a settings change
    /// sends, so it walks straight through the idle gap. The walk it starts
    /// restarts the gap for the scheduled cadence behind it.
    #[test]
    fn a_wake_walks_inside_the_idle_gap() {
        use BackgroundAcquisitionPass::{
            FailureCheckOnly as Check, FailureCheckWalkHeld as Held, Full,
        };
        use BackgroundAcquisitionTrigger::{DeferredRetry, PollTick, Wake};
        let start = tokio::time::Instant::now();
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
        let walked = BackgroundAcquisitionCycleOutcome {
            walked: true,
            ..BackgroundAcquisitionCycleOutcome::default()
        };
        assert_eq!(cadence.pass_for(Wake, start), Full);
        cadence.record(Full, walked, start);

        // Deep inside the gap the tick and a re-arm are held, the wake is not.
        assert_eq!(cadence.pass_for(PollTick, start + secs(60)), Held);
        assert_eq!(cadence.pass_for(DeferredRetry, start + secs(90)), Held);
        assert_eq!(cadence.pass_for(Wake, start + secs(120)), Full);
        cadence.record(Full, walked, start + secs(130));

        // The wake's walk is the new gap start: the tick that would have
        // ended the first gap is still inside the second, and the one past
        // the second gap is free but not yet due.
        assert_eq!(cadence.pass_for(PollTick, start + secs(300)), Held);
        assert_eq!(cadence.pass_for(PollTick, start + secs(430)), Check);
    }

    /// A walk does not start while the scheduled RSS sync runs, and the first
    /// tick after it walks instead.
    #[tokio::test(start_paused = true)]
    async fn a_walk_waits_for_a_running_rss_sync() {
        use BackgroundAcquisitionPass::{FailureCheckWalkHeld as Held, Full};
        use BackgroundAcquisitionTrigger::{PollTick, Wake};

        tokio::time::timeout(SUPERVISOR_TEST_BOUND, async {
            let mut supervisor = ScheduledTaskSupervisor::<()>::new();
            let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
            let (release, held) = tokio::sync::oneshot::channel::<()>();
            assert!(supervisor.try_spawn(
                RSS_SYNC_TASK,
                scheduled_task_overdue_budget(secs(60)),
                async move {
                    let _ = held.await;
                },
            ));

            let wake = admit_background_acquisition_pass(
                &mut supervisor,
                &mut cadence,
                Wake,
                |_, _| async {},
            );
            assert_eq!(wake, Some((Wake, Held)));
            supervisor.join_next().await.unwrap().result.unwrap();
            assert!(supervisor.is_running(RSS_SYNC_TASK));

            release.send(()).unwrap();
            let done = supervisor.join_next().await.unwrap();
            assert_eq!(done.name, RSS_SYNC_TASK);

            tokio::time::advance(secs(60)).await;
            let tick = admit_background_acquisition_pass(
                &mut supervisor,
                &mut cadence,
                PollTick,
                |_, _| async {},
            );
            assert_eq!(
                tick,
                Some((PollTick, Full)),
                "the held walk runs once RSS is done"
            );
            supervisor.join_next().await.unwrap().result.unwrap();
        })
        .await
        .expect("the held RSS sync must finish once released");
    }

    #[test]
    fn deferred_work_lifting_inside_the_idle_gap_walks_when_the_gap_ends() {
        use BackgroundAcquisitionPass::{FailureCheckWalkHeld as Held, Full};
        let start = tokio::time::Instant::now();
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
        let walked_at = start;
        cadence.record(
            Full,
            BackgroundAcquisitionCycleOutcome {
                deferred_scopes: 1,
                retry_after: Some(secs(90)),
                ..BackgroundAcquisitionCycleOutcome::default()
            },
            walked_at,
        );
        // 60 s: still cooling. 120 s: lifted at 90 s, but the walk that
        // deferred it ended only two minutes ago, so the retry waits out the
        // idle gap and the first tick past it walks.
        assert_eq!(
            drive_poll_ticks(&mut cadence, start, secs(60), 5),
            vec![Held, Held, Held, Held, Full]
        );
        // That walk found nothing deferred, so the retry is spent.
        assert_eq!(
            drive_poll_ticks(&mut cadence, start + secs(300), secs(60), 5),
            vec![Held, Held, Held, Held, Full]
        );

        // A deferral shorter than the tick is left to the exact re-arm timer,
        // and one past the walk interval waits for the walk.
        for retry_after in [secs(20), secs(400)] {
            let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
            cadence.record(
                Full,
                BackgroundAcquisitionCycleOutcome {
                    deferred_scopes: 1,
                    retry_after: Some(retry_after),
                    ..BackgroundAcquisitionCycleOutcome::default()
                },
                start,
            );
            assert_eq!(cadence.walk_retry_at, None, "retry_after = {retry_after:?}");
        }
    }

    #[test]
    fn a_changed_walk_interval_applies_to_the_running_cadence() {
        use BackgroundAcquisitionPass::{
            FailureCheckOnly as Check, FailureCheckWalkHeld as Held, Full,
        };
        let start = tokio::time::Instant::now();
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
        assert_eq!(
            drive_poll_ticks(&mut cadence, start, secs(60), 2),
            vec![Check, Check]
        );

        // Two ticks already counted: a one-minute walk walks on the next tick.
        cadence.set_walk_period(secs(60));
        assert_eq!(
            drive_poll_ticks(&mut cadence, start + secs(120), secs(60), 3),
            vec![Full, Full, Full]
        );

        // The longer interval lengthens the idle gap with it.
        cadence.set_walk_period(secs(180));
        assert_eq!(
            drive_poll_ticks(&mut cadence, start + secs(300), secs(60), 3),
            vec![Held, Held, Full]
        );

        let key = crate::settings::runtime::ACQUISITION_WALK_INTERVAL_SECONDS_KEY;
        assert!(settings_change_may_touch(&Ok(vec![key.to_string()]), key));
        assert!(!settings_change_may_touch(
            &Ok(vec!["acquisition.poll_interval_seconds".to_string()]),
            key
        ));
        assert!(settings_change_may_touch(
            &Err(tokio::sync::broadcast::error::RecvError::Lagged(1)),
            key
        ));
    }

    #[test]
    fn the_acquisition_switch_follows_the_stored_setting_and_the_environment() {
        let key = crate::settings::runtime::ACQUISITION_ENABLED_KEY;
        // The settings save broadcasts the enabled key, so the poller can
        // follow the switch without a restart.
        assert!(settings_change_may_touch(&Ok(vec![key.to_string()]), key));
        assert!(!settings_change_may_touch(
            &Ok(vec![
                crate::settings::runtime::ACQUISITION_WALK_INTERVAL_SECONDS_KEY.to_string()
            ]),
            key
        ));
        assert!(!settings_change_may_touch(
            &Err(tokio::sync::broadcast::error::RecvError::Closed),
            key
        ));

        assert!(background_acquisition_env_allows(None));
        assert!(background_acquisition_env_allows(Some("true")));
        assert!(background_acquisition_env_allows(Some("1")));
        for off in ["false", "0", "no", "off", "OFF", " False "] {
            assert!(!background_acquisition_env_allows(Some(off)), "{off:?}");
        }
    }

    #[test]
    fn a_failure_check_pass_leaves_the_walk_cadence_alone() {
        let start = tokio::time::Instant::now();
        let mut cadence = AcquisitionWalkCadence::new(secs(60), secs(300));
        let pass = cadence.pass_for(BackgroundAcquisitionTrigger::PollTick, start + secs(60));
        assert_eq!(pass, BackgroundAcquisitionPass::FailureCheckOnly);
        cadence.record(
            pass,
            BackgroundAcquisitionCycleOutcome {
                deferred_scopes: 3,
                retry_after: Some(secs(90)),
                ..BackgroundAcquisitionCycleOutcome::default()
            },
            start + secs(60),
        );
        assert_eq!(cadence.ticks_since_walk, 1);
        assert_eq!(cadence.walk_retry_at, None);
    }

    #[tokio::test]
    async fn failed_scheduled_evaluation_can_be_reaped_and_restarted() {
        let mut tasks = ScheduledTaskSupervisor::<()>::new();
        let budget = scheduled_task_overdue_budget(secs(60));
        assert!(
            tasks.try_spawn("lifecycle_rule_evaluation", budget, async {
                panic!("synthetic evaluation failure");
            })
        );
        let failed = tasks.join_next().await.unwrap();
        // The panic still releases the job's slot under its own name.
        assert_eq!(failed.name, "lifecycle_rule_evaluation");
        assert!(failed.result.unwrap_err().is_panic());
        assert!(tasks.try_spawn("lifecycle_rule_evaluation", budget, async {}));
        tasks.join_next().await.unwrap().result.unwrap();
    }

    #[test]
    fn non_metadata_scheduled_job_intervals_remain_unchanged() {
        assert_eq!(JobKey::RssSync.interval_seconds(), Some(15 * 60));
        assert_eq!(
            JobKey::PluginRegistryRefresh.interval_seconds(),
            Some(60 * 60)
        );
        assert_eq!(JobKey::HealthChecks.interval_seconds(), Some(6 * 60 * 60));
        assert_eq!(JobKey::StagedNzbPrune.interval_seconds(), Some(60 * 60));
    }

    #[test]
    fn discovery_sync_delay_until_clamps_stale_times() {
        let stale = Utc::now() - chrono::Duration::minutes(5);
        assert_eq!(
            discovery_sync_delay_until(stale),
            std::time::Duration::from_mins(1)
        );
    }

    fn wanted_episode_item(
        title_id: &str,
        title_name: &str,
        episode_number: u32,
    ) -> AcquisitionScopeState {
        AcquisitionScopeState {
            id: format!("{title_id}-e{episode_number}"),
            title_id: title_id.to_string(),
            title_name: Some(title_name.to_string()),
            title_slug: None,
            title_facet: None,
            library_id: None,
            library_name: None,
            library_slug: None,
            episode_id: Some(format!("{title_id}-episode-{episode_number}")),
            collection_id: None,
            series_movie_link_id: None,
            season_number: Some("1".to_string()),
            episode_number: Some(episode_number.to_string()),
            media_type: "episode".to_string(),
            last_search_at: None,
            status: AcquisitionScopeStatus::Wanted,
            grabbed_release: None,
            landed_bar: None,
            latest_release_decision: None,
            mismatch_recovery_eligible: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
            created_at: "2024-01-01T00:00:00Z".to_string(),
            updated_at: "2024-01-01T00:00:00Z".to_string(),
        }
    }

    fn episode_submission(title_id: &str, episode_id: &str, job_id: &str) -> DownloadSubmission {
        DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: title_id.to_string(),
            purpose: DownloadSubmissionPurpose::Standard,
            facet: "series".to_string(),
            download_client_id: Some("primary".to_string()),
            download_client_type: "nzbget".to_string(),
            download_client_item_id: job_id.to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: Some(DownloadSourceKind::NzbUrl),
            source_title: Some("Bluey.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            scope: SubmissionScope::Episode {
                episode_id: episode_id.to_string(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    fn snapshot_with_job(job_id: &str, completed: bool) -> DownloadClientSnapshot {
        let key = download_client_item_identity(Some("primary"), job_id);
        let mut snapshot = DownloadClientSnapshot {
            active_titles: Default::default(),
            active_client_ids: Default::default(),
            active_raw_item_id_counts: Default::default(),
            stale_downloading_client_ids: Default::default(),
            stale_downloading_raw_item_ids: Default::default(),
            completed_client_ids: Default::default(),
            completed_raw_item_id_counts: Default::default(),
            failed_by_download_id: Default::default(),
            queue_listing_failed: false,
            history_listing_failed: false,
            unreadable_client_ids: Default::default(),
        };
        if completed {
            snapshot.completed_client_ids.insert(key);
        } else {
            snapshot.active_client_ids.insert(key);
        }
        snapshot
    }

    /// The queue could not be listed at all this cycle.
    fn blind_queue_snapshot() -> DownloadClientSnapshot {
        DownloadClientSnapshot {
            active_titles: Default::default(),
            active_client_ids: Default::default(),
            active_raw_item_id_counts: Default::default(),
            stale_downloading_client_ids: Default::default(),
            stale_downloading_raw_item_ids: Default::default(),
            completed_client_ids: Default::default(),
            completed_raw_item_id_counts: Default::default(),
            failed_by_download_id: Default::default(),
            queue_listing_failed: true,
            history_listing_failed: false,
            unreadable_client_ids: Default::default(),
        }
    }

    fn pack_episode(id: &str, number: &str) -> scryer_domain::Episode {
        scryer_domain::Episode {
            layout: None,
            id: id.to_string(),
            title_id: "title-bluey".to_string(),
            collection_id: Some("season-1".to_string()),
            episode_type: scryer_domain::EpisodeType::Standard,
            episode_number: Some(number.to_string()),
            season_number: Some("1".to_string()),
            episode_label: None,
            title: None,
            air_date: None,
            duration_seconds: Some(1_500),
            has_multi_audio: false,
            has_subtitle: false,
            is_filler: false,
            is_recap: false,
            absolute_number: None,
            contiguous_absolute_number: None,
            overview: None,
            tvdb_id: None,
            tmdb_id: None,
            image_url: None,
            monitored: true,
            created_at: chrono::Utc::now(),
        }
    }

    /// A download in flight for one quality profile covers that profile's
    /// episodes only: another profile's season pack still counts them missing.
    #[test]
    fn an_added_profile_download_in_flight_covers_only_its_own_profile() {
        let added =
            scryer_domain::ProfileSlot::parse_added("q0123456789abcdef").expect("added key");
        let episodes = vec![pack_episode("ep-1", "1"), pack_episode("ep-2", "2")];
        let mut submission = episode_submission("title-bluey", "ep-1", "job-added");
        submission.profile_slot = added.clone();
        let snapshot = snapshot_with_job("job-added", false);
        let tracked = HashMap::new();
        let submissions = vec![submission];

        let for_main = crate::acquisition_coverage::in_flight_series_pack_episode_ids(
            &episodes,
            &scryer_domain::ProfileSlot::main(),
            &submissions,
            &tracked,
            &snapshot,
        );
        let for_added = crate::acquisition_coverage::in_flight_series_pack_episode_ids(
            &episodes,
            &added,
            &submissions,
            &tracked,
            &snapshot,
        );

        assert!(for_main.is_empty(), "{for_main:?}");
        assert_eq!(
            for_added,
            std::collections::HashSet::from(["ep-1".to_string()])
        );
    }

    #[test]
    fn completed_submission_blocks_initial_wanted_search() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-baseline");
        let snapshot = snapshot_with_job("job-baseline", true);

        // Nothing occupies the scope yet, so the finished download is still on
        // its way to becoming a file: searching again would duplicate it.
        assert!(submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            None,
            false,
        ));
    }

    #[test]
    fn history_outage_and_recent_history_omission_preserve_unresolved_claims() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let submission = episode_submission(
            &item.title_id,
            item.episode_id.as_deref().unwrap(),
            "job-old",
        );
        let mut snapshot = snapshot_with_job("another-job", false);
        for occupied in [false, true] {
            assert!(submission_blocks_search_for_wanted_item(
                &submission,
                &item,
                None,
                &snapshot,
                None,
                occupied
            ));
            snapshot.history_listing_failed = true;
            assert!(submission_blocks_search_for_wanted_item(
                &submission,
                &item,
                None,
                &snapshot,
                Some(scryer_domain::TrackedDownloadState::Downloading),
                occupied
            ));
        }
        let unrelated = wanted_episode_item("another-title", "Another", 1);
        assert!(
            submission_blocks_search_for_wanted_item(
                &submission,
                &item,
                None,
                &snapshot,
                Some(scryer_domain::TrackedDownloadState::Imported),
                false,
            ),
            "an import awaiting catalog visibility must not be replaced during an outage"
        );
        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &unrelated,
            None,
            &snapshot,
            None,
            false
        ));
    }

    /// The outage hold above is only an outage hold: once the client answers
    /// and the imported job is simply gone from it, the import is history and
    /// an empty scope is free to search again.
    #[test]
    fn a_settled_import_absent_from_a_readable_client_frees_its_empty_scope() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let submission = episode_submission(
            &item.title_id,
            item.episode_id.as_deref().unwrap(),
            "job-old",
        );
        let snapshot = snapshot_with_job("another-job", false);
        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            Some(scryer_domain::TrackedDownloadState::Imported),
            false,
        ));
        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            Some(scryer_domain::TrackedDownloadState::ImportedSeeding),
            false,
        ));
    }

    #[test]
    fn failed_submission_does_not_block_completed_initial_wanted_search() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-failed");
        let snapshot = snapshot_with_job("job-failed", true);

        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            Some(scryer_domain::TrackedDownloadState::Failed),
            false,
        ));
    }

    #[test]
    fn completed_submission_does_not_block_upgrade_search() {
        let mut item = wanted_episode_item("title-bluey", "Bluey", 1);
        item.grabbed_release = Some("Bluey.S01E01.720p.WEB-DL.AV1.AAC2.0-NTb".to_string());
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-baseline");
        let snapshot = snapshot_with_job("job-baseline", true);

        // A file already occupies the scope, so this download has resolved one
        // way or the other and an upgrade search may proceed.
        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            None,
            true,
        ));
    }

    /// An active initial acquisition owns an empty scope. Episode search must
    /// wait for the existing download or pack to resolve.
    #[test]
    fn an_active_submission_blocks_an_empty_scope() {
        let item = wanted_episode_item("title-synthetic", "Synthetic Show", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-upgrade");
        let snapshot = snapshot_with_job("job-upgrade", false);

        assert!(submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            None,
            false,
        ));
    }

    /// Import-blocked media still owns an empty scope until an operator resolves
    /// or removes that manual import.
    #[test]
    fn an_import_blocked_submission_blocks_an_empty_scope() {
        let item = wanted_episode_item("title-synthetic", "Synthetic Show", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-blocked");
        let snapshot = snapshot_with_job("job-blocked", true);

        assert!(submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            Some(scryer_domain::TrackedDownloadState::ImportBlocked),
            false,
        ));
    }

    /// A claim still `Downloading` past the staleness bound stops suppressing
    /// its empty scope: a dead swarm never fails on its own, and without the
    /// escape the scope froze until an operator noticed. The scope falls back
    /// to the D18 pseudo-incumbent comparison; a fresh download keeps the
    /// suppression, and so does a stale one on a blind cycle.
    #[test]
    fn a_stale_downloading_claim_stops_blocking_its_empty_scope() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-stalled");

        // Fresh active download: suppressed, exactly the new rule.
        let fresh = snapshot_with_job("job-stalled", false);
        assert!(submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &fresh,
            Some(scryer_domain::TrackedDownloadState::Downloading),
            false,
        ));

        // The same download past the staleness bound: back to D18 comparison.
        let mut stale = snapshot_with_job("job-stalled", false);
        stale
            .stale_downloading_client_ids
            .insert(download_client_item_identity(
                Some("primary"),
                "job-stalled",
            ));
        stale
            .stale_downloading_raw_item_ids
            .insert("job-stalled".to_string());
        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &stale,
            Some(scryer_domain::TrackedDownloadState::Downloading),
            false,
        ));

        // An occupied scope was never suppressed and stays comparison-based.
        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &stale,
            Some(scryer_domain::TrackedDownloadState::Downloading),
            true,
        ));
    }

    /// The two cases that still hard-skip: a failure the handler has not
    /// processed yet (Sonarr excludes `FailedPending` from its queue spec for
    /// the same reason), and a queue that could not be listed at all — with no
    /// way to build honest pseudo-incumbents, the old whole-scope skip is the
    /// safe answer.
    #[test]
    fn a_failed_pending_submission_and_a_blind_queue_still_hard_skip() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-failed");
        let snapshot = snapshot_with_job("job-failed", true);

        assert!(submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            Some(scryer_domain::TrackedDownloadState::FailedPending),
            true,
        ));

        let blind = blind_queue_snapshot();
        assert!(submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &blind,
            None,
            true,
        ));
    }

    #[test]
    fn terminal_imported_state_preserves_normal_upgrade_search() {
        let item = wanted_episode_item("title-bluey", "Bluey", 1);
        let episode_id = item.episode_id.as_deref().expect("episode id");
        let submission = episode_submission(&item.title_id, episode_id, "job-imported");
        let snapshot = snapshot_with_job("job-imported", true);

        assert!(!submission_blocks_search_for_wanted_item(
            &submission,
            &item,
            None,
            &snapshot,
            Some(scryer_domain::TrackedDownloadState::Imported),
            true,
        ));
    }

    fn background_acquisition_episode_target(
        title_id: &str,
        season: u32,
        episode: u32,
    ) -> AcquisitionTarget {
        AcquisitionTarget {
            scope_key: format!("{title_id}-s{season}-e{episode}"),
            title_id: title_id.to_string(),
            library_id: "library".to_string(),
            facet: MediaFacet::Series,
            media_type: "episode".to_string(),
            episode_id: Some(format!("{title_id}-s{season}-e{episode}")),
            collection_id: Some(format!("{title_id}-s{season}")),
            series_movie_link_id: None,
            season_number: Some(season.to_string()),
            episode_number: Some(episode.to_string()),
            is_hot: false,
            hot_by_air_date: false,
            occupied: false,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn background_acquisition_title_queue_enforces_pack_first_order() {
        let targets = vec![
            background_acquisition_episode_target("synthetic-title", 1, 1),
            background_acquisition_episode_target("synthetic-title", 1, 2),
            background_acquisition_episode_target("synthetic-title", 2, 1),
            background_acquisition_episode_target("synthetic-title", 2, 2),
        ];
        let ready_titles = build_background_acquisition_title_work(&targets, &[0, 1, 2, 3], None);

        assert_eq!(ready_titles.len(), 1);
        let title_work = ready_titles.front().expect("title work");
        assert_eq!(
            title_work
                .ready
                .iter()
                .map(|work| work.target_index)
                .collect::<Vec<_>>(),
            vec![0, 2, 0, 1, 2, 3]
        );
        assert_matches!(
            title_work.ready[0].kind,
            BackgroundAcquisitionWorkKind::TitlePack
        );
        assert_matches!(
            title_work.ready[1].kind,
            BackgroundAcquisitionWorkKind::SeasonPack { season: 2 }
        );
        assert!(
            title_work
                .ready
                .iter()
                .skip(2)
                .all(|work| matches!(&work.kind, BackgroundAcquisitionWorkKind::Scope))
        );
    }

    #[test]
    fn background_acquisition_title_queue_walks_seasons_and_episodes_in_ascending_order() {
        // Derived order is the datastore's (episode rows come back ordered by
        // random UUID), so the queue has to impose the order itself.
        let targets = vec![
            background_acquisition_episode_target("synthetic-title", 2, 10),
            background_acquisition_episode_target("synthetic-title", 1, 2),
            background_acquisition_episode_target("synthetic-title", 3, 1),
            background_acquisition_episode_target("synthetic-title", 1, 1),
            background_acquisition_episode_target("synthetic-title", 2, 2),
        ];
        let ready_titles =
            build_background_acquisition_title_work(&targets, &[0, 1, 2, 3, 4], None);

        let title_work = ready_titles.front().expect("title work");
        let scope_order = title_work
            .ready
            .iter()
            .filter(|work| matches!(work.kind, BackgroundAcquisitionWorkKind::Scope))
            .map(|work| {
                (
                    targets[work.target_index].season_number.clone(),
                    targets[work.target_index].episode_number.clone(),
                )
            })
            .collect::<Vec<_>>();
        assert_eq!(
            scope_order,
            vec![
                (Some("1".to_string()), Some("1".to_string())),
                (Some("1".to_string()), Some("2".to_string())),
                (Some("2".to_string()), Some("2".to_string())),
                (Some("2".to_string()), Some("10".to_string())),
                (Some("3".to_string()), Some("1".to_string())),
            ]
        );

        let pack_seasons = title_work
            .ready
            .iter()
            .filter_map(|work| match work.kind {
                BackgroundAcquisitionWorkKind::SeasonPack { season } => Some(season),
                _ => None,
            })
            .collect::<Vec<_>>();
        // Season 1's pack is the title-pack stage's anchor, so it is not
        // repeated; the rest run in ascending season order.
        assert_eq!(pack_seasons, vec![2, 3]);
    }

    #[test]
    fn background_acquisition_title_queue_keeps_unnumbered_scopes_last() {
        let mut unnumbered = background_acquisition_episode_target("synthetic-title", 1, 1);
        unnumbered.scope_key = "synthetic-title-special".to_string();
        unnumbered.season_number = None;
        unnumbered.episode_number = None;
        let targets = vec![
            unnumbered,
            background_acquisition_episode_target("synthetic-title", 1, 1),
        ];
        let ready_titles = build_background_acquisition_title_work(&targets, &[0, 1], None);

        let title_work = ready_titles.front().expect("title work");
        let scope_indices = title_work
            .ready
            .iter()
            .filter(|work| matches!(work.kind, BackgroundAcquisitionWorkKind::Scope))
            .map(|work| work.target_index)
            .collect::<Vec<_>>();
        assert_eq!(scope_indices, vec![1, 0]);
    }

    #[test]
    fn season_scoped_title_queue_drops_the_title_pack_stage_and_other_seasons() {
        let targets = vec![
            background_acquisition_episode_target("synthetic-title", 1, 1),
            background_acquisition_episode_target("synthetic-title", 2, 2),
            background_acquisition_episode_target("synthetic-title", 2, 1),
        ];
        let ready_titles = build_background_acquisition_title_work(&targets, &[0, 1, 2], Some(2));

        let title_work = ready_titles.front().expect("title work");
        let kinds = title_work
            .ready
            .iter()
            .map(|work| (work.kind.clone(), work.target_index))
            .collect::<Vec<_>>();
        assert!(
            !kinds
                .iter()
                .any(|(kind, _)| matches!(kind, BackgroundAcquisitionWorkKind::TitlePack)),
            "a season-scoped walk must not grab a whole-series pack: {kinds:?}"
        );
        assert_matches!(
            kinds[0],
            (BackgroundAcquisitionWorkKind::SeasonPack { season: 2 }, 2)
        );
        assert_eq!(
            kinds
                .iter()
                .skip(1)
                .map(|(_, index)| *index)
                .collect::<Vec<_>>(),
            vec![2, 1],
            "only season 2 scopes, in episode order"
        );
    }

    #[test]
    fn specials_scoped_title_queue_keeps_episode_searches_without_pack_stages() {
        let targets = vec![
            background_acquisition_episode_target("synthetic-title", 1, 1),
            background_acquisition_episode_target("synthetic-title", 0, 2),
            background_acquisition_episode_target("synthetic-title", 0, 1),
        ];
        let ready_titles = build_background_acquisition_title_work(&targets, &[0, 1, 2], Some(0));
        let title_work = ready_titles
            .front()
            .expect("specials must remain searchable");
        assert!(
            title_work
                .ready
                .iter()
                .all(|work| matches!(work.kind, BackgroundAcquisitionWorkKind::Scope))
        );
        assert_eq!(
            title_work
                .ready
                .iter()
                .map(|work| work.target_index)
                .collect::<Vec<_>>(),
            vec![2, 1]
        );
    }

    #[tokio::test(start_paused = true)]
    async fn deferred_retry_arms_only_a_timed_cooldown_and_coalesces_onto_one_deadline() {
        const POLL: std::time::Duration = std::time::Duration::from_mins(1);

        assert!(
            arm_deferred_acquisition_retry(
                BackgroundAcquisitionCycleOutcome::default(),
                None,
                POLL,
                std::time::Duration::ZERO,
            )
            .is_none(),
            "a cycle with nothing deferred must not arm a timer"
        );

        // An untimed deferral — an exhausted quota carries no recovery instant —
        // waits for the poller's own tick rather than guessing at a delay.
        assert!(
            arm_deferred_acquisition_retry(
                BackgroundAcquisitionCycleOutcome {
                    deferred_scopes: 1,
                    retry_after: None,
                    ..BackgroundAcquisitionCycleOutcome::default()
                },
                None,
                POLL,
                std::time::Duration::ZERO,
            )
            .is_none(),
            "an untimed deferral waits for the tick"
        );

        // A title an interactive walk holds is not deferred work at all: the job
        // wakes the poller when it releases the lock, so a multi-minute walk
        // cannot drive a cycle every retry interval for its whole length.
        assert!(
            arm_deferred_acquisition_retry(
                BackgroundAcquisitionCycleOutcome {
                    skipped_locked_titles: 3,
                    retry_after: Some(std::time::Duration::from_secs(5)),
                    ..BackgroundAcquisitionCycleOutcome::default()
                },
                None,
                POLL,
                std::time::Duration::ZERO,
            )
            .is_none(),
            "a title-lock skip must not arm a timer"
        );

        // A cooldown that outlasts the poll interval is left to the tick: an
        // extra cycle that lands after the tick buys nothing.
        assert!(
            arm_deferred_acquisition_retry(
                BackgroundAcquisitionCycleOutcome {
                    deferred_scopes: 1,
                    retry_after: Some(std::time::Duration::from_mins(10)),
                    ..BackgroundAcquisitionCycleOutcome::default()
                },
                None,
                POLL,
                std::time::Duration::ZERO,
            )
            .is_none(),
            "a cooldown longer than the poll interval is the tick's job"
        );

        let now = tokio::time::Instant::now();
        let armed = arm_deferred_acquisition_retry(
            BackgroundAcquisitionCycleOutcome {
                deferred_scopes: 1,
                retry_after: Some(std::time::Duration::from_secs(20)),
                ..BackgroundAcquisitionCycleOutcome::default()
            },
            None,
            POLL,
            std::time::Duration::ZERO,
        )
        .expect("a cooldown inside the poll interval arms a retry");
        assert_eq!(armed - now, std::time::Duration::from_secs(20));

        // A cooldown that has all but expired is raised to the floor, so the
        // loop can never spin.
        let floored = arm_deferred_acquisition_retry(
            BackgroundAcquisitionCycleOutcome {
                deferred_scopes: 1,
                retry_after: Some(std::time::Duration::from_millis(5)),
                ..BackgroundAcquisitionCycleOutcome::default()
            },
            None,
            POLL,
            std::time::Duration::ZERO,
        )
        .expect("armed");
        assert_eq!(floored - now, DEFERRED_RETRY_MIN_DELAY);

        // Coalescing: an already-armed earlier deadline wins over a later one,
        // so repeated cycles keep exactly one pending timer.
        let coalesced = arm_deferred_acquisition_retry(
            BackgroundAcquisitionCycleOutcome {
                deferred_scopes: 1,
                retry_after: Some(std::time::Duration::from_secs(20)),
                ..BackgroundAcquisitionCycleOutcome::default()
            },
            Some(floored),
            POLL,
            std::time::Duration::ZERO,
        )
        .expect("armed");
        assert_eq!(coalesced, floored);

        // A cycle that defers nothing leaves an armed deadline alone.
        assert_eq!(
            arm_deferred_acquisition_retry(
                BackgroundAcquisitionCycleOutcome::default(),
                Some(floored),
                POLL,
                std::time::Duration::ZERO,
            ),
            Some(floored)
        );

        // Inside the walk's idle gap the re-arm waits the gap out, and one
        // the gap pushes past the tick is left to the tick: a deferral never
        // buys the walk more than its time share.
        let deferred = BackgroundAcquisitionCycleOutcome {
            deferred_scopes: 1,
            retry_after: Some(std::time::Duration::from_secs(20)),
            ..BackgroundAcquisitionCycleOutcome::default()
        };
        let raised = arm_deferred_acquisition_retry(
            deferred,
            None,
            POLL,
            std::time::Duration::from_secs(45),
        )
        .expect("a gap shorter than the tick still arms");
        assert_eq!(raised - now, std::time::Duration::from_secs(45));
        assert_eq!(
            arm_deferred_acquisition_retry(
                deferred,
                None,
                POLL,
                std::time::Duration::from_mins(4),
            ),
            None,
            "a gap longer than the tick leaves the deferral to the cadence"
        );
    }

    #[test]
    fn background_acquisition_submission_claims_are_atomic_and_route_scoped() {
        let cycle = BackgroundAcquisitionCycleCoordinator::default();
        let route = DownloadRouteKey {
            source_kind: Some(DownloadSourceKind::NzbUrl),
            indexer_id: Some("indexer-a".to_string()),
        };

        assert_eq!(
            cycle.claim_submission(route.clone(), "https://indexer.example/a"),
            SubmissionClaim::Granted
        );
        assert_eq!(
            cycle.claim_submission(route.clone(), "https://indexer.example/a"),
            SubmissionClaim::AlreadyAttempted
        );
        cycle.mark_submitted("https://indexer.example/a");
        assert_eq!(
            cycle.claim_submission(route.clone(), "https://indexer.example/a"),
            SubmissionClaim::AlreadySubmitted
        );
        cycle.mark_failed_route(route.clone());
        assert_eq!(
            cycle.claim_submission(route, "https://indexer.example/b"),
            SubmissionClaim::RouteUnavailable
        );
    }

    #[test]
    fn poisoned_background_acquisition_state_remains_recoverable() {
        let cycle = Arc::new(BackgroundAcquisitionCycleCoordinator::default());
        let poisoned = Arc::clone(&cycle);
        assert!(
            std::thread::spawn(move || {
                let _guard = poisoned.state.lock().expect("test lock");
                panic!("poison the test lock");
            })
            .join()
            .is_err()
        );

        assert_eq!(
            cycle.claim_submission(
                DownloadRouteKey {
                    source_kind: Some(DownloadSourceKind::NzbUrl),
                    indexer_id: Some("indexer-a".to_string()),
                },
                "https://indexer.example/a",
            ),
            SubmissionClaim::Granted
        );
    }

    /// Hot scopes take the slice up to the cold tail's reserve; the cold
    /// tail's clock starts with its first title and never runs past the
    /// slice.
    #[tokio::test(start_paused = true)]
    async fn the_cold_tail_gets_its_sub_slice_after_the_hot_lane() {
        let secs = std::time::Duration::from_secs;
        let started = tokio::time::Instant::now();
        let slice = secs(100);
        let deadlines = WalkDeadlines::new(started, Some(slice), true);
        assert_eq!(deadlines.end, Some(started + slice));
        assert_eq!(deadlines.for_lane(true), Some(started + secs(75)));

        tokio::time::advance(secs(10)).await;
        assert!(!deadlines.lane_passed(false));
        assert_eq!(deadlines.for_lane(false), Some(started + secs(35)));
        tokio::time::advance(secs(30)).await;
        assert!(deadlines.lane_passed(false), "the cold sub-slice is spent");
        assert!(!deadlines.lane_passed(true), "the hot lane still has time");

        let late = WalkDeadlines::new(started, Some(slice), true);
        tokio::time::advance(secs(50)).await;
        assert_eq!(late.for_lane(false), Some(started + slice));

        assert_eq!(
            WalkDeadlines::new(started, Some(slice), false).for_lane(true),
            Some(started + slice),
            "with no cold targets the hot lane has the whole slice"
        );
        let unbounded = WalkDeadlines::unbounded();
        assert_eq!(unbounded.for_lane(true), None);
        assert_eq!(unbounded.for_lane(false), None);
        assert!(!unbounded.lane_passed(false));
    }

    fn arbitration_candidate(
        release_title: &str,
        decision: Option<crate::QualityProfileDecision>,
    ) -> IndexerSearchResult {
        IndexerSearchResult {
            http: None,
            indexer_id: None,
            source: "synthetic-indexer".to_string(),
            title: release_title.to_string(),
            link: None,
            download_url: None,
            source_kind: None,
            size_bytes: None,
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: Some(Box::new(crate::parse_release_metadata(release_title))),
            quality_profile_decision: decision,
            extra: Default::default(),
            response_attributes: Default::default(),
            guid: None,
            info_url: None,
            provenance: None,
            candidate_token: None,
            queue_scope: None,
            coverage_scope: None,
            auto_eligible: None,
            auto_decision_code: None,
            auto_decision_summary: None,
            release_listing_json: None,
        }
    }

    /// Three proposals of equal worth — E01, E02 and the pack that contains
    /// them — offered to arbitration in the order the walk built them. The pack
    /// covers two wanted episodes to their one, so it sorts first and the greedy
    /// pass commits it; the episode proposals then conflict on episodes the pack
    /// just claimed and are set aside.
    #[test]
    fn a_season_pack_outranks_the_episodes_it_covers_at_equal_worth() {
        let first_episode = arbitration_candidate("Synthetic.Show.S01E01.1080p.WEB-DL-GRP", None);
        let second_episode = arbitration_candidate("Synthetic.Show.S01E02.1080p.WEB-DL-GRP", None);
        let pack = arbitration_candidate("Synthetic.Show.S01.1080p.WEB-DL-GRP", None);
        // (best candidate, episodes covered), episodes first as the walk offers them.
        let mut proposals = [
            (&first_episode, 1usize),
            (&second_episode, 1usize),
            (&pack, 2usize),
        ];
        proposals.sort_by(|(left, left_coverage), (right, right_coverage)| {
            compare_grab_proposal_worth(Some(left), *left_coverage, Some(right), *right_coverage)
        });
        // The greedy pass commits the head and sets aside everything that
        // conflicts with what it claimed, so ordering is the whole decision:
        // the pack first means the pack grabbed and both episodes set aside.
        assert_eq!(
            proposals
                .iter()
                .map(|(candidate, _)| candidate.title.as_str())
                .collect::<Vec<_>>(),
            vec![
                "Synthetic.Show.S01.1080p.WEB-DL-GRP",
                "Synthetic.Show.S01E01.1080p.WEB-DL-GRP",
                "Synthetic.Show.S01E02.1080p.WEB-DL-GRP",
            ],
        );
    }

    /// A strictly better episode release is not a tie, so the widest-cover rule
    /// never reaches it: the episode still wins outright.
    #[test]
    fn a_better_ranked_episode_release_still_outranks_a_wider_pack() {
        let better = arbitration_candidate(
            "Synthetic.Show.S01E01.1080p.WEB-DL-GRP",
            Some(crate::QualityProfileDecision {
                release_score: 1_000,
                scoring_log: Vec::new(),
                allowed: true,
                block_codes: Vec::new(),
                preference_score: 1_000,
                tier_index: Some(0),
                size_fit_penalty: 0,
                revision_preference: 0,
                language: Default::default(),
                decision_pipeline: Default::default(),
                decided_by: None,
            }),
        );
        let pack = arbitration_candidate(
            "Synthetic.Show.S01.720p.WEB-DL-GRP",
            Some(crate::QualityProfileDecision {
                release_score: 500,
                scoring_log: Vec::new(),
                allowed: true,
                block_codes: Vec::new(),
                preference_score: 500,
                tier_index: Some(3),
                size_fit_penalty: 0,
                revision_preference: 0,
                language: Default::default(),
                decision_pipeline: Default::default(),
                decided_by: None,
            }),
        );
        assert_eq!(
            compare_grab_proposal_worth(Some(&better), 1, Some(&pack), 2),
            std::cmp::Ordering::Less,
        );
    }
}
