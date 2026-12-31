/// How long an item may sit in `Downloading` before its claim on an empty
/// scope stops suppressing background searches and falls back to the D18
/// pseudo-incumbent comparison. A healthy download finishes well inside this;
/// what exceeds it is the stalled-swarm shape that would otherwise freeze its
/// scope indefinitely, since a dead torrent never fails on its own.
pub(crate) const STALE_INITIAL_CLAIM_SECONDS: i64 = 24 * 60 * 60;

/// Snapshot of the download client's current queue and recent history,
/// fetched once per polling cycle to avoid repeated API calls.
#[derive(Clone)]
pub(crate) struct DownloadClientSnapshot {
    /// Lowercase title names of items currently queued or downloading.
    active_titles: std::collections::HashSet<String>,
    /// Download client item IDs of items currently queued/downloading.
    /// Used for episode-level dedup (check by submission ID, not title name).
    active_client_ids: std::collections::HashSet<String>,
    /// Raw native item ID counts for legacy rows that predate configured
    /// client IDs. Used only when the raw ID is unique in the snapshot.
    active_raw_item_id_counts: std::collections::HashMap<String, usize>,
    /// Active items that have been *downloading* longer than
    /// [`STALE_INITIAL_CLAIM_SECONDS`], by exact identity and by raw item id.
    ///
    /// A live download suppresses background searches for the empty scope it
    /// claims, but a claim this old is a stalled-swarm shape, not a claim — the
    /// scope falls back to the D18 pseudo-incumbent comparison so a strictly
    /// better release can still be acquired beside it. Only `Downloading`
    /// qualifies: `Queued`/`Paused`/`Warning` are operator-visible states with
    /// their own exits. Computed at snapshot build, where the full queue item
    /// (state and `queued_at`) is in hand; an item without a parseable
    /// `queued_at` never reads as stale, so clients that report no age keep
    /// the suppression.
    stale_downloading_client_ids: std::collections::HashSet<String>,
    stale_downloading_raw_item_ids: std::collections::HashSet<String>,
    /// Download client item IDs of items that completed successfully.
    completed_client_ids: std::collections::HashSet<String>,
    completed_raw_item_id_counts: std::collections::HashMap<String, usize>,
    /// Failed history items keyed by download client job ID (NZBGet NZBID,
    /// SABnzbd nzo_id, Weaver job UUID). Matched against `download_submissions`
    /// table to find which scryer title a failed download belongs to.
    failed_by_download_id: std::collections::HashMap<String, FailedDownloadSnapshot>,
    /// True when `list_queue()` errored while building this snapshot. An
    /// unobservable queue must be treated as "possibly active" for automatic
    /// grabs so a transient client outage cannot cause a blind double-submit
    /// (the Scryer-shaped analogue of Sonarr's download-client backoff).
    queue_listing_failed: bool,
    /// True when `list_history()` errored while building this snapshot. Failure
    /// detection reads only history, so an unobservable history simply yields
    /// no failures rather than acting on an empty map.
    history_listing_failed: bool,
    /// Download client IDs whose queue or history could not be read this
    /// cycle: the read errored, timed out, or was skipped during feedback
    /// backoff. A submission on such a client cannot be proven gone, so it
    /// keeps its claim on the scope until the client answers again or the
    /// tracked ledger settles it.
    unreadable_client_ids: std::collections::HashSet<String>,
}

/// Folds one leg's read report into the snapshot: every client that did not
/// answer is remembered, and a leg nobody answered is marked failed exactly
/// like a hard listing error. Returns the items that were read.
fn note_unreadable_clients(
    listing: crate::DownloadClientListing,
    leg: &'static str,
    unreadable_client_ids: &mut std::collections::HashSet<String>,
    listing_failed: &mut bool,
) -> Vec<scryer_domain::DownloadQueueItem> {
    if !listing.unreadable_client_ids.is_empty() {
        if listing.all_unreadable() {
            *listing_failed = true;
            warn!(
                leg,
                clients = ?listing.unreadable_client_ids,
                "download client snapshot: no download client answered; treating the listing as unobservable"
            );
        } else {
            warn!(
                leg,
                clients = ?listing.unreadable_client_ids,
                "download client snapshot: some download clients did not answer; their downloads keep their claims"
            );
        }
        unreadable_client_ids.extend(listing.unreadable_client_ids);
    }
    listing.items
}

fn download_client_item_identity(client_id: Option<&str>, item_id: &str) -> String {
    let client_id = client_id
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .unwrap_or("");
    if client_id.is_empty() {
        return item_id.to_string();
    }

    format!("{client_id}:{item_id}")
}
#[derive(Clone, Debug)]
pub(crate) struct FailedDownloadSnapshot {
    reason: String,
    download_client_item_id: String,
    client_id: String,
    client_name: Option<String>,
}
#[derive(Clone, Debug)]
pub(crate) struct DownloadFailureContext {
    pub wanted_item: Option<AcquisitionScopeState>,
    pub title_id: Option<String>,
    pub client_id: String,
    pub client_type: String,
    pub client_name: Option<String>,
    pub client_item_id: String,
    pub release_title: String,
    pub reason: String,
    pub skip_reacquire: bool,
    /// The blocklist entry's reason. `None` records the failure as one the
    /// download client reported; a failure Scryer's own import gate raised
    /// names itself here instead.
    pub blocklist_reason: Option<String>,
    /// The typed kind of failure, from [`crate::error_reasons::download_failure`],
    /// when Scryer classified it. `None` is a failure the client reported.
    pub failure_code: Option<crate::DownloadFailureReason>,
}
impl DownloadFailureContext {
    /// A release whose payload is itself bad is bad on every indexer that
    /// carries it, so its block names no indexer. Every other failure stays
    /// with the indexer that served it.
    fn blocks_every_indexer(&self) -> bool {
        self.failure_code == Some(crate::DownloadFailureReason::UnwantedExecutables)
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FailureHandlingOutcome {
    /// The failed release is blocklisted and its scope is `wanted` again under
    /// its existing coverage. The cursor walks the scope's saved search results
    /// (`try_saved_candidates`) before it would spend an indexer query; a scope
    /// whose saved results are exhausted simply stays converged.
    Reopened,
    /// The failed release was recorded and blocklisted, but no acquisition
    /// scope changed. Operator-queued and manual-replacement grabs are outside
    /// the automatic loop: they save no standby list, never change convergence
    /// coverage, and never re-open or walk a scope on client failure.
    RecordedOnly,
    RecordedNoReacquire,
    AlreadyHandled,
    /// No destructive cleanup may follow an unconfirmed blocklist write.
    RecordingFailed,
    /// No usable release identity exists; repeating the write cannot repair it.
    MissingBlocklistKey,
}
/// Result of walking a scope's saved search results, best first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum StandbyRecoveryOutcome {
    /// The next eligible saved result was grabbed; the scope is `grabbed`
    /// again. Returning the submitted scope lets the cursor suppress exactly
    /// the recovered pack's coverage without reparsing the saved release.
    Recovered { scope: SubmissionScope },
    /// Nothing was grabbed because the scope is already covered: a saved
    /// release is already active in a download client, or a release queued or
    /// grabbed for the scope is equal or better than the first saved result
    /// judged for it. Saved rows within a covered scope are then left alone,
    /// unjudged, and stay `Standby` for that release's failure; only rows that
    /// reach beyond every covered scope are still walked. Not a grab, and not
    /// counted as one. Sources whose artifact vanished earlier in the same
    /// walk are returned, as for `Exhausted`: their rows are expired and no
    /// later walk reports them again.
    Active {
        scope: SubmissionScope,
        stale_indexer_ids: Vec<String>,
    },
    /// The download client could not be consulted; the list is left intact for
    /// the next cycle. `refused` is set when a saved result was actually
    /// submitted and refused — an acquisition job counts that as a failed
    /// submission, exactly as it counts the same refusal on the search lane.
    Deferred {
        scope: Option<SubmissionScope>,
        refused: Option<super::pending::RefusedSubmission>,
    },
    /// A better saved result is still held by a delay profile. The promotion
    /// lane owns it, so this walk must not take a worse release.
    Parked { scope: Option<SubmissionScope> },
    /// Every saved result has been tried (or is no longer eligible). Sources
    /// whose artifact vanished are returned so the cursor can refresh only
    /// their coverage once.
    Exhausted { stale_indexer_ids: Vec<String> },
}

fn order_standby_releases(
    standby_releases: &mut [PendingRelease],
    season_pack_ids: &HashSet<String>,
    series_pack_ids: &HashSet<String>,
) {
    standby_releases.sort_by_key(|release| {
        // Episode rows always recover before packs. Among packs, whole-series
        // rows come before plain season packs so their persisted `added_at`
        // sequence remains the search rank they were saved with.
        let (group, score) = if series_pack_ids.contains(&release.id) {
            (1, 0)
        } else if season_pack_ids.contains(&release.id) {
            (2, release.release_score)
        } else {
            (0, release.release_score)
        };
        (
            group,
            std::cmp::Reverse(score),
            release.added_at.clone(),
            release.id.clone(),
        )
    });
}
/// Password failures retain the release and emit history without blocklisting it.
pub(crate) async fn record_password_retry_failure(
    app: &AppUseCase,
    td: &crate::tracked_downloads::TrackedDownload,
    failure: scryer_domain::DownloadPasswordFailure,
) -> AppResult<()> {
    let submission = app
        .services
        .workflow
        .download_submissions
        .find_by_canonical_download_id(&td.download_id)
        .await?
        .ok_or_else(|| AppError::not_found_reason(crate::AcquisitionReason::DownloadSubmissionNotFound, "download submission not found"))?;
    let attribution = resolve_failed_release_attribution(
        app,
        Some(&submission.title_id),
        Some(&submission),
        None,
        None,
    )
    .await;
    let title = attribution.title.as_ref();
    let payload = DomainEventPayload::DownloadFailed(DownloadFailedEventData {
        canonical_download_id: Some(td.download_id.to_string()),
        title: title.map(title_context_snapshot),
        source_title: Some(
            crate::import::archive_passwords::release_name_without_password(
                td.source_title
                    .as_deref()
                    .unwrap_or(&td.client_item.title_name),
            )
            .to_string(),
        ),
        source_hint: None,
        download_id: Some(td.client_item.download_client_item_id.clone()),
        client_id: Some(td.client_id.clone()),
        client_name: Some(td.client_item.client_name.clone()),
        client_type: Some(td.client_type.clone()),
        quality: None,
        reason: Some(failure.message().to_string()),
        reason_code: Some(failure.reason_code().to_string()),
        episode_ids: attribution.episode_ids,
        collection_id: attribution.collection_id,
    });
    app.append_domain_event(title_scoped_domain_event(
        Some(&submission.title_id),
        title,
        payload,
    ))
    .await?;
    Ok(())
}

// Canonical owner for all title-affecting failed release / blocklist side effects.
#[expect(
    clippy::too_many_arguments,
    reason = "failure recording persists the full release-attribution envelope for auditability"
)]
async fn record_failed_release_outcome(
    app: &AppUseCase,
    title_id: Option<&str>,
    attribution: &FailedReleaseAttribution,
    source_title: Option<String>,
    source_hint: Option<String>,
    // Both halves of the blocklist key: the indexer the release came from
    // (empty when unattributed) and the torrent's infohash when it had one.
    blocklist_indexer_id: String,
    blocklist_info_hash: Option<String>,
    download_id: Option<String>,
    client_id: Option<String>,
    client_name: Option<String>,
    client_type: Option<String>,
    quality: Option<String>,
    failure_reason: Option<String>,
    blocklist_reason: Option<String>,
    source_password: Option<String>,
    failure_code: Option<crate::DownloadFailureReason>,
) {
    let title_id = title_id.map(str::trim).filter(|id| !id.is_empty());
    let normalized_source_title = normalize_release_name(source_title.as_deref());
    let normalized_source_hint = normalize_release_attempt_hint(source_hint.as_deref());
    let normalized_client_id = normalized_non_empty_owned(client_id);
    let normalized_client_name = normalized_non_empty_owned(client_name);
    let normalized_client_type = normalized_non_empty_owned(client_type);

    let mut blocklist_persisted = false;
    if let Some(title_id) = title_id {
        let _ = app
            .services
            .workflow
            .release_attempts
            .record_release_attempt(
                Some(title_id.to_string()),
                normalized_source_hint.clone(),
                normalized_source_title.clone(),
                ReleaseDownloadAttemptOutcome::Failed,
                failure_reason.clone(),
                source_password,
            )
            .await;

        if let Some(reason) = blocklist_reason.clone()
            && let Some(release_name) = normalized_source_title.clone()
        {
            // `block` is idempotent against the schema, so a failure already
            // recorded by another path returns Ok(false) rather than
            // duplicating the row -- and that answer is what decides whether
            // the ReleaseBlocklisted event fires.
            match app
                .services
                .workflow
                .blocklist_repo
                .block(&NewBlocklistEntry {
                    title_id: title_id.to_string(),
                    release_name,
                    indexer_id: blocklist_indexer_id,
                    info_hash: blocklist_info_hash,
                    reason: Some(reason),
                })
                .await
            {
                Ok(written) => {
                    blocklist_persisted = written;
                }
                Err(error) => {
                    warn!(
                        title_id,
                        source_title = normalized_source_title.as_deref().unwrap_or(""),
                        error = %error,
                        "failed to persist blocklist entry for failed download"
                    );
                }
            }
        }
    }

    let title = attribution.title.as_ref();
    let title_snapshot = title.map(title_context_snapshot);
    let payload = DomainEventPayload::DownloadFailed(DownloadFailedEventData {
        canonical_download_id: None,
        title: title_snapshot.clone(),
        source_title: normalized_source_title.clone(),
        source_hint: normalized_source_hint.clone(),
        download_id: download_id.clone(),
        client_id: normalized_client_id.clone(),
        client_name: normalized_client_name.clone(),
        client_type: normalized_client_type.clone(),
        quality: quality.clone(),
        reason_code: failure_code.map(|reason| reason.code().to_string()),
        reason: failure_reason,
        episode_ids: attribution.episode_ids.clone(),
        collection_id: attribution.collection_id.clone(),
    });
    let _ = app
        .append_domain_event(title_scoped_domain_event(title_id, title, payload))
        .await;

    if blocklist_persisted && let Some(reason) = blocklist_reason {
        let payload = DomainEventPayload::ReleaseBlocklisted(ReleaseBlocklistedEventData {
            title: title_snapshot,
            source_title: normalized_source_title,
            source_hint: normalized_source_hint,
            download_id,
            client_id: normalized_client_id,
            client_name: normalized_client_name,
            client_type: normalized_client_type,
            quality,
            reason: Some(reason),
            episode_ids: attribution.episode_ids.clone(),
            collection_id: attribution.collection_id.clone(),
        });
        let _ = app
            .append_domain_event(title_scoped_domain_event(title_id, title, payload))
            .await;
    }
}
/// Record one completed client item in the snapshot's completed sets. Both the
/// queue listing (a finished item the client still shows) and the history
/// listing report completed items — often the same item — so the insert-guard
/// keeps the raw-id count a per-item count rather than a per-listing count.
fn note_completed_item(
    completed_client_ids: &mut std::collections::HashSet<String>,
    completed_raw_item_id_counts: &mut std::collections::HashMap<String, usize>,
    client_id: &str,
    download_client_item_id: &str,
) {
    if completed_client_ids.insert(download_client_item_identity(
        Some(client_id),
        download_client_item_id,
    )) {
        *completed_raw_item_id_counts
            .entry(download_client_item_id.to_string())
            .or_insert(0) += 1;
    }
}

/// A history-listed job that is still being worked on. Mirrors the queue leg's
/// live-claim set minus `ImportPending` (a history item awaiting import lists
/// as `Completed`), so a job the client reports from either listing claims its
/// scope the same way.
fn history_item_is_live_claim(state: DownloadQueueState) -> bool {
    matches!(
        state,
        DownloadQueueState::Queued
            | DownloadQueueState::Downloading
            | DownloadQueueState::Paused
            | DownloadQueueState::Verifying
            | DownloadQueueState::Repairing
            | DownloadQueueState::Extracting
            | DownloadQueueState::ImportPending
            | DownloadQueueState::Warning
    )
}

impl DownloadClientSnapshot {
    /// The clients' state as this cycle sees it, reusing the build another
    /// subject of the same cycle already paid for.
    ///
    /// Every search subject asks this question, and a walk over a large
    /// library has thousands of them: on the 12k-title load test the untouched
    /// version listed every client's queue plus a 100-slot history page about
    /// a hundred times a minute, roughly a megabyte of client traffic per
    /// minute describing a queue that had not changed between two seasons of
    /// the same show.
    ///
    /// Reuse is bounded by the two things that can make the answer wrong:
    ///
    /// * age — a snapshot past `CACHED_SUBMISSION_STATE_MAX_AGE` is never
    ///   handed out, the same bound the submission path already applies to its
    ///   own cached client state; and
    /// * events — every grab this process submits, and every download it sees
    ///   settle, drops the cache through
    ///   `DownloadSubmissionGuardTable::invalidate_client_snapshots` before
    ///   the next subject is evaluated.
    ///
    /// So a reused snapshot describes a queue that nothing has touched since
    /// it was read, which is exactly what a per-subject fetch guaranteed. The
    /// guard's conservative failure modes are untouched: an unreadable queue
    /// still reads as possibly-active, and it is cached in that state, so a
    /// client outage suppresses grabs for the rest of the cycle rather than
    /// being re-asked into an accidental "free".
    pub(crate) async fn fetch(app: &AppUseCase) -> Self {
        let guards = &app.runtime.acquisition.download_submission_guards;
        if let Some(cached) = guards.cached_acquisition_snapshot() {
            return (*cached).clone();
        }
        // Subjects that arrive together wait for one build instead of each
        // starting its own; the second check is what makes the wait worth
        // taking.
        let _build_guard = guards.acquire_acquisition_snapshot().await;
        if let Some(cached) = guards.cached_acquisition_snapshot() {
            return (*cached).clone();
        }
        loop {
            let generation = guards.client_snapshot_generation();
            let snapshot = std::sync::Arc::new(Self::build(app).await);
            if guards.store_acquisition_snapshot(generation, std::sync::Arc::clone(&snapshot)) {
                return (*snapshot).clone();
            }
            // A configuration change or submission retired the observations
            // while they were being read. Rebuild under the same build lock.
        }
    }

    async fn build(app: &AppUseCase) -> Self {
        let mut active_titles = std::collections::HashSet::new();
        let mut active_client_ids = std::collections::HashSet::new();
        let mut active_raw_item_id_counts = std::collections::HashMap::new();
        let mut stale_downloading_client_ids = std::collections::HashSet::new();
        let mut stale_downloading_raw_item_ids = std::collections::HashSet::new();
        let mut completed_client_ids = std::collections::HashSet::new();
        let mut completed_raw_item_id_counts = std::collections::HashMap::new();
        let mut failed_by_download_id = std::collections::HashMap::new();
        let mut queue_listing_failed = false;
        let mut history_listing_failed = false;
        let mut unreadable_client_ids = std::collections::HashSet::new();
        let now = chrono::Utc::now();

        // Fetch current queue
        match app
            .services
            .integrations
            .download_client
            .list_queue_with_read_report()
            .await
        {
            Ok(listing) => {
                let queue = note_unreadable_clients(
                    listing,
                    "queue",
                    &mut unreadable_client_ids,
                    &mut queue_listing_failed,
                );
                for item in &queue {
                    match item.state {
                        DownloadQueueState::Queued
                        | DownloadQueueState::Downloading
                        | DownloadQueueState::Paused
                        // Post-download client work (verify/repair/extract) and
                        // a completed download awaiting import are both live
                        // claims on their scope: the bytes exist and are on
                        // their way to becoming the file.
                        | DownloadQueueState::Verifying
                        | DownloadQueueState::Repairing
                        | DownloadQueueState::Extracting
                        | DownloadQueueState::ImportPending
                        // A warned download is live work the client is still
                        // holding, so the double-submit guard has to see it;
                        // otherwise an automatic search grabs a second copy
                        // behind a torrent that nothing will clean up.
                        | DownloadQueueState::Warning => {
                            active_titles.insert(item.title_name.to_ascii_lowercase());
                            active_client_ids.insert(download_client_item_identity(
                                Some(item.client_id.as_str()),
                                &item.download_client_item_id,
                            ));
                            *active_raw_item_id_counts
                                .entry(item.download_client_item_id.clone())
                                .or_insert(0) += 1;
                            if item.state == DownloadQueueState::Downloading
                                && item
                                    .queued_at
                                    .as_deref()
                                    .and_then(crate::quality_profile::parse_published_at)
                                    .is_some_and(|queued_at| {
                                        now.signed_duration_since(queued_at).num_seconds()
                                            >= STALE_INITIAL_CLAIM_SECONDS
                                    })
                            {
                                stale_downloading_client_ids.insert(
                                    download_client_item_identity(
                                        Some(item.client_id.as_str()),
                                        &item.download_client_item_id,
                                    ),
                                );
                                stale_downloading_raw_item_ids
                                    .insert(item.download_client_item_id.clone());
                            }
                        }
                        // A finished download still sitting in the client's
                        // queue view (Weaver holds items there until import
                        // removes them) is bytes on disk awaiting import — the
                        // double-submit guard must see it as a claim, not as
                        // "gone". History listing below also reports completed
                        // items; the insert-guard keeps the raw-id count a
                        // per-item count rather than a per-listing count.
                        DownloadQueueState::Completed => {
                            note_completed_item(
                                &mut completed_client_ids,
                                &mut completed_raw_item_id_counts,
                                &item.client_id,
                                &item.download_client_item_id,
                            );
                        }
                        _ => {}
                    }
                }
                if !active_titles.is_empty() {
                    // One line per snapshot build, which a walk does per
                    // cycle: a running count of the queue, not an event.
                    debug!(
                        active_count = active_titles.len(),
                        "download client snapshot: active queue items"
                    );
                }
            }
            Err(error) => {
                queue_listing_failed = true;
                warn!(
                    error = %error,
                    "download client snapshot: queue listing failed; treating queue as possibly-active to avoid blind double-submits"
                );
            }
        }

        // Fetch recent history — key by download client job ID (works across all
        // clients: NZBGet, SABnzbd, Weaver).
        match app
            .services
            .integrations
            .download_client
            .list_history_with_read_report()
            .await
        {
            Ok(listing) => {
                let history = note_unreadable_clients(
                    listing,
                    "history",
                    &mut unreadable_client_ids,
                    &mut history_listing_failed,
                );
                for item in &history {
                    if item.state == DownloadQueueState::Completed {
                        note_completed_item(
                            &mut completed_client_ids,
                            &mut completed_raw_item_id_counts,
                            &item.client_id,
                            &item.download_client_item_id,
                        );
                    } else if history_item_is_live_claim(item.state) {
                        // SABnzbd moves a job into *history* the moment the
                        // download finishes and post-processes it there
                        // (verify → repair → unpack → move). For those minutes
                        // the job is in neither the queue leg above nor the
                        // completed set, so this leg used to report the scope
                        // as free: every RSS pass in that window grabbed the
                        // same release again. Post-processing is a live claim.
                        active_titles.insert(item.title_name.to_ascii_lowercase());
                        active_client_ids.insert(download_client_item_identity(
                            Some(item.client_id.as_str()),
                            &item.download_client_item_id,
                        ));
                        *active_raw_item_id_counts
                            .entry(item.download_client_item_id.clone())
                            .or_insert(0) += 1;
                    } else if item.state == DownloadQueueState::Failed {
                        // `Warning` is not a failure: it stays out of this map
                        // so failure recovery never fires on a download the
                        // client can still finish.
                        let reason = item
                            .attention_reason
                            .as_deref()
                            .unwrap_or("unknown")
                            .to_ascii_uppercase();
                        failed_by_download_id.insert(
                            download_client_item_identity(
                                Some(item.client_id.as_str()),
                                &item.download_client_item_id,
                            ),
                            FailedDownloadSnapshot {
                                reason,
                                download_client_item_id: item.download_client_item_id.clone(),
                                client_id: item.client_id.clone(),
                                client_name: normalized_non_empty_owned(Some(
                                    item.client_name.clone(),
                                )),
                            },
                        );
                    }
                }
                if !failed_by_download_id.is_empty() {
                    debug!(
                        failed_count = failed_by_download_id.len(),
                        "download client snapshot: failed history items"
                    );
                }
            }
            Err(error) => {
                history_listing_failed = true;
                warn!(
                    error = %error,
                    "download client snapshot: history listing failed; failure detection is skipped this cycle"
                );
            }
        }

        Self {
            active_titles,
            active_client_ids,
            active_raw_item_id_counts,
            stale_downloading_client_ids,
            stale_downloading_raw_item_ids,
            completed_client_ids,
            completed_raw_item_id_counts,
            failed_by_download_id,
            queue_listing_failed,
            history_listing_failed,
            unreadable_client_ids,
        }
    }

    /// Whether the client holding this submission could not be read this
    /// cycle. A submission that names no client is judged against every
    /// client, so any unreadable client makes its absence unprovable.
    pub(crate) fn client_unreadable(&self, client_id: Option<&str>) -> bool {
        if self.queue_listing_failed || self.history_listing_failed {
            return true;
        }
        match client_id.map(str::trim).filter(|value| !value.is_empty()) {
            Some(client_id) => self.unreadable_client_ids.contains(client_id),
            None => !self.unreadable_client_ids.is_empty(),
        }
    }

    /// Returns true if a release with this title is currently
    /// queued/downloading, or if the queue could not be observed this cycle (an
    /// unknown queue is treated as possibly-active so automatic grabs skip/defer
    /// instead of double-submitting blind).
    pub(crate) fn is_active(&self, release_title: &str) -> bool {
        self.queue_listing_failed
            || self
                .active_titles
                .contains(&release_title.to_ascii_lowercase())
    }

    /// Whether a client that answered listed this release as active. Unlike
    /// [`Self::is_active`], an unreadable queue does not count as active.
    pub(crate) fn is_known_active(&self, release_title: &str) -> bool {
        self.active_titles
            .contains(&release_title.to_ascii_lowercase())
    }

    /// Whether the queue could not be listed while building this snapshot.
    /// Callers that would otherwise expire a release on an "already active"
    /// signal must instead defer, since the signal here is "unknown", not
    /// "confirmed active".
    pub(crate) fn queue_listing_failed(&self) -> bool {
        self.queue_listing_failed
    }

    /// Whether [`Self::failed_item`] can answer `Some` for any item.
    fn reports_failed_items(&self) -> bool {
        !self.history_listing_failed && !self.failed_by_download_id.is_empty()
    }

    /// Every client item id a submission can carry for [`Self::failed_item`]
    /// to answer for it. `failed_item` looks a submission up by its own item
    /// id and by `client:item`, so the item id is either a whole key of the
    /// failed map or what follows one of a key's colons. An item id may hold
    /// colons itself, so every such suffix is listed; the extra ones match no
    /// submission or one `failed_item` then turns down.
    fn failed_item_id_candidates(&self) -> Vec<String> {
        if self.history_listing_failed {
            return Vec::new();
        }
        let mut candidates = std::collections::BTreeSet::new();
        for key in self.failed_by_download_id.keys() {
            candidates.insert(key.clone());
            for (colon, _) in key.match_indices(':') {
                candidates.insert(key[colon + 1..].to_string());
            }
        }
        candidates.into_iter().collect()
    }

    /// If a download with this job ID failed in history with a blocklist-worthy
    /// reason, returns the failure snapshot.
    pub(crate) fn failed_item(
        &self,
        client_id: Option<&str>,
        download_client_item_id: &str,
    ) -> Option<&FailedDownloadSnapshot> {
        // Failure detection reads only history; if it could not be observed we
        // report no failures rather than acting on an incomplete map.
        if self.history_listing_failed {
            return None;
        }
        self.failed_by_download_id
            .get(&download_client_item_identity(
                client_id,
                download_client_item_id,
            ))
            .or_else(|| self.failed_by_download_id.get(download_client_item_id))
    }

    fn has_active_client_item(
        &self,
        client_id: Option<&str>,
        download_client_item_id: &str,
    ) -> bool {
        if self.queue_listing_failed {
            return true;
        }
        let exact_key = download_client_item_identity(client_id, download_client_item_id);
        self.active_client_ids.contains(&exact_key)
            || self.active_raw_item_id_counts.get(download_client_item_id) == Some(&1)
    }

    /// Whether this item's live claim has gone stale: still `Downloading`, but
    /// for longer than [`STALE_INITIAL_CLAIM_SECONDS`]. Mirrors
    /// `has_active_client_item`'s two-way identity match; a blind cycle is
    /// never stale (possibly-active must keep suppressing).
    pub(crate) fn active_downloading_is_stale(
        &self,
        client_id: Option<&str>,
        download_client_item_id: &str,
    ) -> bool {
        if self.client_unreadable(client_id) {
            return false;
        }
        let exact_key = download_client_item_identity(client_id, download_client_item_id);
        self.stale_downloading_client_ids.contains(&exact_key)
            || (self.active_raw_item_id_counts.get(download_client_item_id) == Some(&1)
                && self
                    .stale_downloading_raw_item_ids
                    .contains(download_client_item_id))
    }

    fn has_completed_client_item(
        &self,
        client_id: Option<&str>,
        download_client_item_id: &str,
    ) -> bool {
        let exact_key = download_client_item_identity(client_id, download_client_item_id);
        self.completed_client_ids.contains(&exact_key)
            || self
                .completed_raw_item_id_counts
                .get(download_client_item_id)
                == Some(&1)
    }
}
pub(crate) fn submission_is_active(
    submission: &DownloadSubmission,
    dl_snapshot: &DownloadClientSnapshot,
) -> bool {
    dl_snapshot.has_active_client_item(
        submission.download_client_id.as_deref(),
        &submission.download_client_item_id,
    )
}
/// Whether a submission is in flight for admission purposes (D18 liveness).
///
/// Sonarr's `QueueSpecification` boundary, stated once so the filter and its
/// tests cannot drift:
///
/// - `Downloading | ImportPending | Importing` — in the client, obviously live.
/// - `ImportBlocked` — **live**. The bytes exist and are a real claim on the
///   scope, so an equal or worse release must not be fetched beside them. A
///   *better* one still may, which is what makes a stuck import stop freezing
///   its scope permanently.
/// - `FailedPending` — **not** live, exactly as Sonarr excludes it, so a
///   replacement can be grabbed. The convergence lane keeps its own hard skip
///   for that state until the failure handler has run.
/// - `Imported | ImportedSeeding | Failed | Ignored` — over.
/// - No tracked row at all: fall back to what the client says.
pub(crate) fn submission_is_queued(
    tracked_state: Option<scryer_domain::TrackedDownloadState>,
    snapshot_active: bool,
) -> bool {
    use scryer_domain::TrackedDownloadState;
    match tracked_state {
        Some(
            TrackedDownloadState::Downloading
            | TrackedDownloadState::ImportPending
            | TrackedDownloadState::Importing
            | TrackedDownloadState::ImportBlocked,
        ) => true,
        Some(_) => false,
        None => snapshot_active,
    }
}

fn submission_is_completed(
    submission: &DownloadSubmission,
    dl_snapshot: &DownloadClientSnapshot,
) -> bool {
    dl_snapshot.has_completed_client_item(
        submission.download_client_id.as_deref(),
        &submission.download_client_item_id,
    )
}

/// The D18 liveness question for a submission with the snapshot in hand: does
/// this submission still hold a claim on its scope?
///
/// The tracked-state ledger is authoritative when it has an entry, but it can
/// lag a full import behind the client — the row often appears only when the
/// import finishes. Until then the client snapshot stands in, and a download
/// the client reports as *completed* is exactly as much a claim as one it is
/// still downloading: the bytes exist and are on their way to becoming the
/// file. Without the completed leg, every scope is unprotected for the whole
/// import window and an automatic search grabs a second copy beside it.
///
/// The same holds when the submission's client could not be read at all: the
/// aggregate router degrades a dead or backed-off client to an empty view, so
/// "not in the queue and not in history" is only evidence of absence when the
/// client actually answered. An unreadable client keeps its claims.
pub(crate) fn submission_is_live_claim(
    submission: &DownloadSubmission,
    tracked_state: Option<scryer_domain::TrackedDownloadState>,
    dl_snapshot: &DownloadClientSnapshot,
) -> bool {
    submission_is_queued(
        tracked_state,
        submission_is_active(submission, dl_snapshot)
            || submission_is_completed(submission, dl_snapshot)
            || dl_snapshot.client_unreadable(submission.download_client_id.as_deref())
            // A recent-history omission cannot retire a persisted claim. The
            // lifecycle owner records authoritative absence in the ledger.
            || tracked_state.is_none(),
    )
}
/// Check grabbed wanted items against the download client. If a grabbed
/// release has failed in the download client, blocklist it and re-queue the
/// wanted item for immediate re-search.
async fn check_grabbed_for_failures(app: &AppUseCase, dl_snapshot: &DownloadClientSnapshot) {
    // No failed client item this cycle: no grabbed row can match one.
    if !dl_snapshot.reports_failed_items() {
        debug!("check_grabbed_for_failures: no failed download client items");
        return;
    }
    // A grabbed scope can only match a failed item through a submission of
    // its own title that the snapshot reports as failed. Those submissions
    // are read by item id, and only their titles' grabbed scopes are checked.
    let submissions = match app
        .services
        .workflow
        .download_submissions
        .list_for_client_item_ids(&dl_snapshot.failed_item_id_candidates())
        .await
    {
        Ok(submissions) => submissions,
        Err(err) => {
            warn!(error = %err, "failed to list submissions of failed download client items");
            return;
        }
    };
    let mut submissions_by_title: HashMap<String, Vec<DownloadSubmission>> = HashMap::new();
    let mut title_ids = Vec::new();
    for submission in submissions {
        if dl_snapshot
            .failed_item(
                submission.download_client_id.as_deref(),
                &submission.download_client_item_id,
            )
            .is_none()
        {
            continue;
        }
        if !submissions_by_title.contains_key(&submission.title_id) {
            title_ids.push(submission.title_id.clone());
        }
        submissions_by_title
            .entry(submission.title_id.clone())
            .or_default()
            .push(submission);
    }
    if title_ids.is_empty() {
        debug!("check_grabbed_for_failures: no failed download client item has a submission");
        return;
    }
    let grabbed_items = match app
        .services
        .workflow
        .acquisition_scope_states
        .list_grabbed_acquisition_scopes_for_titles(&title_ids)
        .await
    {
        Ok(items) => items,
        Err(err) => {
            warn!(error = %err, "failed to list grabbed wanted items for failure check");
            return;
        }
    };
    if grabbed_items.is_empty() {
        debug!("check_grabbed_for_failures: no grabbed wanted items");
        return;
    }
    debug!(
        count = grabbed_items.len(),
        title_count = title_ids.len(),
        "check_grabbed_for_failures: checking grabbed wanted items against download client"
    );
    let episodes_by_title =
        load_collection_episodes_for_grabbed(app, &grabbed_items, &submissions_by_title).await;
    let mut processed_failed_submissions = HashSet::new();

    for item in &grabbed_items {
        // Extract the grabbed release title from the stored JSON (for logging/blocklist)
        let release_title = item
            .grabbed_release
            .as_deref()
            .and_then(|json| scryer_codec::json::from_str::<serde_json::Value>(json).ok())
            .and_then(|v| v.get("title").and_then(|t| t.as_str().map(String::from)))
            .unwrap_or_default();

        // Look up the download submission to find the download client job ID.
        // Match by job ID (works across all clients) instead of title name
        // (which gets sanitized differently by each client).
        let submissions = submissions_by_title
            .get(&item.title_id)
            .map_or_default(Vec::as_slice);

        let episode_collection_id = if item.episode_id.is_some()
            && submissions
                .iter()
                .any(|submission| matches!(&submission.scope, SubmissionScope::Collection { .. }))
        {
            let episodes = episodes_by_title
                .get(&item.title_id)
                .map_or_default(Vec::as_slice);
            item.episode_id.as_ref().and_then(|episode_id| {
                episodes
                    .iter()
                    .find(|episode| &episode.id == episode_id)
                    .and_then(|episode| episode.collection_id.as_deref())
            })
        } else {
            None
        };
        let preferred_release = normalize_release_name(Some(release_title.as_str()));
        let mut failed = submissions
            .iter()
            .filter(|submission| {
                // A download for another of the title's quality profiles
                // never fails this profile's scope.
                submission.profile_slot == item.profile_slot
                    && submission_blocks_wanted_item(submission, item, episode_collection_id)
            })
            .filter_map(|submission| {
                dl_snapshot
                    .failed_item(
                        submission.download_client_id.as_deref(),
                        &submission.download_client_item_id,
                    )
                    .map(|failed_item| (failed_item, submission))
            })
            .collect::<Vec<_>>();
        failed.sort_by_key(|(_, submission)| {
            preferred_release.is_none()
                || normalize_release_name(submission.source_title.as_deref()) != preferred_release
        });

        for (failed_item, submission) in failed {
            let failure_key = format!(
                "{}:{}:{}",
                submission.download_client_id.as_deref().unwrap_or(""),
                submission.download_client_type,
                submission.download_client_item_id
            );
            if !processed_failed_submissions.insert(failure_key.clone()) {
                debug!(
                    title_id = item.title_id.as_str(),
                    failure_key = failure_key.as_str(),
                    "skipping duplicate failed submission for covered grabbed set"
                );
                continue;
            }

            let release_title = submission
                .source_title
                .clone()
                .unwrap_or_else(|| release_title.clone());
            warn!(
                title_id = item.title_id.as_str(),
                release = release_title.as_str(),
                reason = failed_item.reason.as_str(),
                "grabbed release failed in download client"
            );

            let outcome = process_download_failure(
                app,
                DownloadFailureContext {
                    failure_code: None,
                    wanted_item: Some(item.clone()),
                    title_id: Some(item.title_id.clone()),
                    client_id: failed_item.client_id.clone(),
                    client_type: submission.download_client_type.clone(),
                    client_name: failed_item.client_name.clone(),
                    client_item_id: failed_item.download_client_item_id.clone(),
                    release_title: release_title.clone(),
                    reason: failed_item.reason.clone(),
                    blocklist_reason: None,
                    skip_reacquire: false,
                },
            )
            .await;
            if outcome != FailureHandlingOutcome::AlreadyHandled {
                break;
            }
        }
    }
}
/// The episodes of the titles whose grabbed episode scopes face a failed
/// collection submission, read in one call. A failed read leaves those titles
/// with no episodes to match, as a failed read of one title did.
async fn load_collection_episodes_for_grabbed(
    app: &AppUseCase,
    grabbed_items: &[AcquisitionScopeState],
    submissions_by_title: &HashMap<String, Vec<DownloadSubmission>>,
) -> HashMap<String, Vec<scryer_domain::Episode>> {
    let mut seen = HashSet::new();
    let mut episode_titles = Vec::new();
    for item in grabbed_items {
        if item.episode_id.is_none() || !seen.insert(item.title_id.as_str()) {
            continue;
        }
        let faces_collection = submissions_by_title
            .get(&item.title_id)
            .is_some_and(|submissions| {
                submissions.iter().any(|submission| {
                    matches!(&submission.scope, SubmissionScope::Collection { .. })
                })
            });
        if faces_collection {
            episode_titles.push(item.title_id.clone());
        }
    }
    let mut episodes_by_title: HashMap<String, Vec<scryer_domain::Episode>> = HashMap::new();
    if episode_titles.is_empty() {
        return episodes_by_title;
    }
    match app
        .services
        .catalog
        .shows
        .list_episodes_for_titles(&episode_titles)
        .await
    {
        Ok(episodes) => {
            for episode in episodes {
                episodes_by_title
                    .entry(episode.title_id.clone())
                    .or_default()
                    .push(episode);
            }
        }
        Err(err) => {
            warn!(
                error = %err,
                title_count = episode_titles.len(),
                "failed to list episodes while matching failed download submissions"
            );
        }
    }
    episodes_by_title
}
async fn find_failed_submission_for_download(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    context: &DownloadFailureContext,
) -> Option<DownloadSubmission> {
    app.services
        .workflow
        .download_submissions
        .find_by_client_item_id_for_download(
            canonical_download_id,
            &ClientJobLocator::new(
                Some(context.client_id.as_str()),
                &context.client_type,
                &context.client_item_id,
            ),
        )
        .await
        .ok()
        .flatten()
}
fn preferred_failed_release_title(
    context: &DownloadFailureContext,
    failed_submission: Option<&DownloadSubmission>,
) -> Option<String> {
    failed_submission
        .and_then(|submission| normalized_non_empty_owned(submission.source_title.clone()))
        .or_else(|| {
            // Client-echoed fallback only, never the grab-time name: SABnzbd
            // reports `<release>.nzb`, and a blocklist row keyed on that suffix
            // can never match a search-time candidate name.
            normalized_non_empty_owned(Some(strip_nzb_suffix(&context.release_title).to_string()))
        })
}

/// One trailing `.nzb`, ASCII case-insensitive, off a client-reported name.
fn strip_nzb_suffix(release_title: &str) -> &str {
    let trimmed = release_title.trim_end();
    trimmed
        .get(trimmed.len().saturating_sub(4)..)
        .filter(|suffix| suffix.eq_ignore_ascii_case(".nzb"))
        .map_or(trimmed, |_| &trimmed[..trimmed.len() - 4])
}
async fn resolve_failed_pack_episode_wanted_items(
    app: &AppUseCase,
    submission: &DownloadSubmission,
) -> AppResult<Vec<AcquisitionScopeState>> {
    let episode_ids: HashSet<String> = match &submission.scope {
        SubmissionScope::Collection { collection_id } => app
            .services
            .catalog
            .shows
            .list_episodes_for_collection(collection_id)
            .await?
            .into_iter()
            .map(|episode| episode.id)
            .collect(),
        SubmissionScope::EpisodeSet { episode_ids } => episode_ids.iter().cloned().collect(),
        _ => return Ok(Vec::new()),
    };

    if episode_ids.is_empty() {
        return Ok(Vec::new());
    }

    let wanted_items = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(&submission.title_id))
        .await?;

    let failed_release = normalize_release_name(submission.source_title.as_deref());
    Ok(wanted_items
        .into_iter()
        .filter(|item| {
            (item.status == AcquisitionScopeStatus::Wanted
                || (item.status == AcquisitionScopeStatus::Grabbed
                    && failed_release.as_ref().is_some_and(|failed_release| {
                        extract_grabbed_release_title(item.grabbed_release.as_deref())
                            .and_then(|grabbed_release| {
                                normalize_release_name(Some(grabbed_release.as_str()))
                            })
                            .as_ref()
                            == Some(failed_release)
                    })))
                && item.media_type == "episode"
                && item
                    .episode_id
                    .as_ref()
                    .is_some_and(|episode_id| episode_ids.contains(episode_id))
        })
        .collect())
}
/// Record a client-side failed download.
///
/// Automatic grabs re-open their existing scope coverage so the cursor can
/// walk saved candidates. Operator grabs are deliberately record-only: they
/// are outside the automatic acquisition loop and must not trigger recovery.
pub(crate) async fn process_download_failure(
    app: &AppUseCase,
    context: DownloadFailureContext,
) -> FailureHandlingOutcome {
    process_download_failure_for_download(app, None, context).await
}

pub(crate) async fn process_download_failure_for_download(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    context: DownloadFailureContext,
) -> FailureHandlingOutcome {
    process_download_failure_with_cleanup_intent(app, canonical_download_id, context, false).await
}

pub(crate) async fn process_download_failure_with_cleanup_intent(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    context: DownloadFailureContext,
    manual_cleanup: bool,
) -> FailureHandlingOutcome {
    let outcome =
        handle_download_failure_for_download(app, canonical_download_id, context, manual_cleanup)
            .await;
    if outcome == FailureHandlingOutcome::Reopened {
        app.runtime
            .acquisition
            .scope_reopened_since_walk
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    outcome
}

async fn handle_download_failure_for_download(
    app: &AppUseCase,
    canonical_download_id: Option<&scryer_domain::download_identity::DownloadId>,
    context: DownloadFailureContext,
    manual_cleanup: bool,
) -> FailureHandlingOutcome {
    let failed_submission =
        find_failed_submission_for_download(app, canonical_download_id, &context).await;
    if context.wanted_item.is_none() && failed_submission.is_none() {
        info!(
            client_id = context.client_id.as_str(),
            client_type = context.client_type.as_str(),
            download_client_item_id = context.client_item_id.as_str(),
            release_title = context.release_title.as_str(),
            "skipping automatic failed download handling without scryer grab history"
        );
        return if manual_cleanup {
            FailureHandlingOutcome::RecordingFailed
        } else {
            FailureHandlingOutcome::RecordedOnly
        };
    }

    let resolved_title_id = context
        .wanted_item
        .as_ref()
        .map(|item| item.title_id.clone())
        .or(context.title_id.clone())
        .or_else(|| {
            failed_submission
                .as_ref()
                .map(|submission| submission.title_id.clone())
        });
    let download_id = normalized_non_empty_owned(Some(context.client_item_id.clone()));
    let preferred_source_title =
        preferred_failed_release_title(&context, failed_submission.as_ref());
    let normalized_source_title = normalize_release_name(preferred_source_title.as_deref());
    if manual_cleanup
        && (resolved_title_id
            .as_deref()
            .is_none_or(|id| id.trim().is_empty())
            || normalized_source_title.is_none())
    {
        return FailureHandlingOutcome::MissingBlocklistKey;
    }
    let normalized_source_hint = resolved_failed_release_hint(failed_submission.as_ref());
    // Both halves of the blocklist key come off the submission: source_provider_id
    // has carried the indexer id since 0150, info_hash since 0192.
    let blocklist_indexer_id = if context.blocks_every_indexer() {
        String::new()
    } else {
        failed_submission
            .as_ref()
            .and_then(|submission| submission.source_provider_id.clone())
            .unwrap_or_default()
    };
    let blocklist_info_hash = failed_submission
        .as_ref()
        .and_then(|submission| submission.info_hash.clone());
    let quality = failed_submission
        .as_ref()
        .and_then(|submission| release_quality_hint(submission.source_title.as_deref()))
        .or_else(|| release_quality_hint(Some(context.release_title.as_str())));
    let release_title_for_matching = preferred_source_title
        .as_deref()
        .unwrap_or(context.release_title.as_str());
    let _failure_guard = app
        .runtime
        .acquisition
        .download_failure_guards
        .acquire_release_or_client_item(
            resolved_title_id.as_deref(),
            normalized_source_title.as_deref(),
            &context.client_id,
            &context.client_type,
            &context.client_item_id,
        )
        .await;

    let failure_already_recorded = if let Some(title_id) = resolved_title_id.as_deref() {
        match app
            .services
            .workflow
            .blocklist_repo
            .is_blocked(
                title_id,
                &blocklist_indexer_id,
                normalized_source_title.as_deref().unwrap_or_default(),
                blocklist_info_hash.as_deref(),
            )
            .await
        {
            Ok(true) => {
                info!(
                    title_id,
                    client_id = context.client_id.as_str(),
                    client_type = context.client_type.as_str(),
                    download_client_item_id = context.client_item_id.as_str(),
                    release_title = release_title_for_matching,
                    "skipping duplicate failed download handling; failure already recorded"
                );
                true
            }
            Ok(false) => false,
            Err(error) => {
                warn!(
                    title_id,
                    client_id = context.client_id.as_str(),
                    client_type = context.client_type.as_str(),
                    download_client_item_id = context.client_item_id.as_str(),
                    error = %error,
                    "failed to check for duplicate failed download blocklist entry"
                );
                false
            }
        }
    } else {
        false
    };

    if failure_already_recorded && !context.skip_reacquire && !manual_cleanup {
        return FailureHandlingOutcome::AlreadyHandled;
    }

    let operator_submission = failed_submission.as_ref().is_some_and(|submission| {
        submission.purpose.is_operator_queued() || submission.purpose.is_manual_replacement()
    });

    let failed_pack_items = if let Some(submission) = failed_submission.as_ref() {
        match resolve_failed_pack_episode_wanted_items(app, submission).await {
            Ok(items) if !items.is_empty() => Some(items),
            Ok(_) => None,
            Err(err) => {
                warn!(
                    title_id = submission.title_id.as_str(),
                    download_client_item_id = context.client_item_id.as_str(),
                    error = %err,
                    "failed to resolve wanted items for pack-scoped download failure"
                );
                None
            }
        }
    } else {
        None
    };

    let wanted_item = match context.wanted_item.clone() {
        Some(item) => Some(item),
        None if failed_pack_items.is_none() && failed_submission.is_some() => {
            resolve_failure_wanted_item(
                app,
                failed_submission.as_ref().expect("checked above"),
                release_title_for_matching,
            )
            .await
        }
        None => None,
    };
    let attribution = resolve_failed_release_attribution(
        app,
        resolved_title_id.as_deref(),
        failed_submission.as_ref(),
        wanted_item.as_ref(),
        failed_pack_items.as_deref(),
    )
    .await;

    let blocklist_reason = context
        .blocklist_reason
        .clone()
        .unwrap_or_else(|| format!("download client failure: {}", context.reason));

    let (outcome, failure_reason) = if operator_submission {
        (
            FailureHandlingOutcome::RecordedOnly,
            format!(
                "operator download failed for '{}': {}; recorded without automatic recovery",
                release_title_for_matching, context.reason
            ),
        )
    } else if context.skip_reacquire {
        if let Some(items) = failed_pack_items.as_ref() {
            let mut update_error = None;
            for item in items {
                if let Err(err) = mark_wanted_item_failed_without_reacquire(app, item).await {
                    update_error.get_or_insert_with(|| err.to_string());
                }
            }
            if let Some(err) = update_error {
                (
                    FailureHandlingOutcome::RecordedOnly,
                    format!(
                        "pack download failed for '{}': {}; failed to disable reacquisition: {}",
                        release_title_for_matching, context.reason, err
                    ),
                )
            } else {
                (
                    FailureHandlingOutcome::RecordedNoReacquire,
                    format!(
                        "pack download failed for '{}': {}; recorded failure without reacquisition",
                        release_title_for_matching, context.reason
                    ),
                )
            }
        } else if let Some(item) = wanted_item.as_ref() {
            match mark_wanted_item_failed_without_reacquire(app, item).await {
                Ok(()) => (
                    FailureHandlingOutcome::RecordedNoReacquire,
                    format!(
                        "download failed for '{}': {}; recorded failure without reacquisition",
                        release_title_for_matching, context.reason
                    ),
                ),
                Err(err) => (
                    FailureHandlingOutcome::RecordedOnly,
                    format!(
                        "download failed for '{}': {}; failed to disable reacquisition: {}",
                        release_title_for_matching, context.reason, err
                    ),
                ),
            }
        } else {
            (
                FailureHandlingOutcome::RecordedNoReacquire,
                format!(
                    "download failed: {} — {}; recorded failure without reacquisition",
                    release_title_for_matching, context.reason
                ),
            )
        }
    } else if failed_pack_items.is_some() {
        let message = format!(
            "pack download failed for '{}': {}; re-opened covered episodes under existing coverage",
            release_title_for_matching, context.reason
        );
        (FailureHandlingOutcome::Reopened, message)
    } else if wanted_item.is_some() {
        let failure_reason = format!(
            "download failed for '{}': {}; re-opened scope to try its saved search results",
            release_title_for_matching, context.reason
        );
        (FailureHandlingOutcome::Reopened, failure_reason)
    } else {
        (
            FailureHandlingOutcome::RecordedOnly,
            format!(
                "download failed: {} — {}",
                release_title_for_matching, context.reason
            ),
        )
    };

    if !failure_already_recorded {
        record_failed_release_outcome(
            app,
            resolved_title_id.as_deref(),
            &attribution,
            normalized_source_title.clone(),
            normalized_source_hint.clone(),
            blocklist_indexer_id.clone(),
            blocklist_info_hash.clone(),
            download_id.clone(),
            Some(context.client_id.clone()),
            context.client_name.clone(),
            Some(context.client_type.clone()),
            quality,
            Some(failure_reason),
            Some(blocklist_reason),
            None,
            context.failure_code,
        )
        .await;
    }

    if manual_cleanup {
        let confirmed = if let (Some(title_id), Some(release_name)) = (
            resolved_title_id.as_deref(),
            normalized_source_title.as_deref(),
        ) {
            app.services
                .workflow
                .blocklist_repo
                .is_blocked(
                    title_id,
                    &blocklist_indexer_id,
                    release_name,
                    blocklist_info_hash.as_deref(),
                )
                .await
                .unwrap_or(false)
        } else {
            false
        };
        if !confirmed {
            return FailureHandlingOutcome::RecordingFailed;
        }
    }

    // Manual blocklisting must be confirmed before reopening any scope: saved
    // candidates can be walked as soon as the wanted state changes. Keep the
    // existing coverage so a failure does not force another indexer search.
    if matches!(outcome, FailureHandlingOutcome::Reopened) {
        if let Some(items) = failed_pack_items.as_ref() {
            for item in items {
                app.reopen_wanted_scope_for_acquisition(item, CoverageReopen::Keep)
                    .await;
            }
            info!(
                title_id = resolved_title_id.as_deref().unwrap_or(""),
                affected_wanted_items = items.len(),
                release_title = release_title_for_matching,
                "re-opened covered episode scopes after failed pack download"
            );
        } else if let Some(item) = wanted_item.as_ref() {
            app.reopen_wanted_scope_for_acquisition(item, CoverageReopen::Keep)
                .await;
        }
    }

    if manual_cleanup {
        // The tracker persists the terminal state and explicit cleanup intent
        // together. Do not enqueue automatic cleanup before that durable write.
        return outcome;
    }

    // The client entry stays until terminal cleanup removes it, with its
    // payload, under the "Remove failed" policy. The tracked-state update
    // below schedules that durable cleanup.
    let _ = app
        .services
        .workflow
        .download_submissions
        .update_tracked_state(
            &ClientJobLocator::new(
                Some(context.client_id.as_str()),
                &context.client_type,
                &context.client_item_id,
            ),
            scryer_domain::TrackedDownloadState::Failed.as_str(),
        )
        .await;

    outcome
}
async fn resolve_failure_wanted_item(
    app: &AppUseCase,
    submission: &DownloadSubmission,
    release_title: &str,
) -> Option<AcquisitionScopeState> {
    let title_id = submission.title_id.trim();
    if title_id.is_empty() {
        return None;
    }

    let grabbed_items = app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids_without_decisions(&[title_id.to_string()])
        .await
        .ok()?
        .into_iter()
        .filter(|item| item.status == AcquisitionScopeStatus::Grabbed)
        .collect::<Vec<_>>();

    let failed_release = normalize_release_name(Some(release_title))?;
    grabbed_items.into_iter().find(|item| {
        let release_matches = extract_grabbed_release_title(item.grabbed_release.as_deref())
            .and_then(|grabbed_release| normalize_release_name(Some(grabbed_release.as_str())))
            .as_ref()
            == Some(&failed_release);
        release_matches && wanted_item_matches_single_scope(item, &submission.scope)
    })
}

/// Whether a wanted row is the one scope a single-scope submission claims.
/// Pack scopes (collection, episode set) cover several rows and never match.
fn wanted_item_matches_single_scope(item: &AcquisitionScopeState, scope: &SubmissionScope) -> bool {
    match scope {
        SubmissionScope::Title => item.episode_id.is_none() && item.series_movie_link_id.is_none(),
        SubmissionScope::Episode { episode_id } => item.episode_id.as_deref() == Some(episode_id),
        SubmissionScope::SeriesMovie {
            series_movie_link_id,
        } => item.series_movie_link_id.as_deref() == Some(series_movie_link_id),
        SubmissionScope::Collection { .. }
        | SubmissionScope::EpisodeSet { .. }
        | SubmissionScope::Orphan => false,
    }
}

/// How long a grab intent may stay unconfirmed before Scryer releases it.
///
/// A grab durably records its intent (an active client binding with no client
/// job yet) before it submits, and acceptance binds it as soon as the client
/// answers. The submit is bounded by the client's HTTP timeouts, well under a
/// minute, and a client that accepted but answered ambiguously lists the job
/// within the queue observer's binding window (the observer binds it from the
/// job's wire token on its next tick, and gives a submission 60 s to appear).
/// Fifteen minutes is far past both, so an intent still unbound by then was
/// never confirmed: the process died mid-submit, or the client answered
/// ambiguously and never listed the job. Left alone, one such row blocks every
/// move of its title and every later grab on it, permanently.
pub(crate) const UNCONFIRMED_GRAB_RELEASE_GRACE_MINUTES: i64 = 15;

/// Recent-activity rows read per client when checking unconfirmed grabs, the
/// same depth the submission path reads to judge an existing submission.
const UNCONFIRMED_GRAB_SNAPSHOT_ACTIVITY_LIMIT: usize = 100;

/// How far before a submission a filled history window must reach before it
/// proves the submission absent. A client's history clock is its own, so an
/// accepted job's row may carry a stamp a little earlier than Scryer's
/// `submitted_at`; the margin keeps clock skew from passing for coverage.
const UNCONFIRMED_GRAB_WINDOW_CLOCK_MARGIN_MINUTES: i64 = 60;

/// Release grab intents no download client ever confirmed.
///
/// An intent is old enough once it is past
/// [`UNCONFIRMED_GRAB_RELEASE_GRACE_MINUTES`], or as soon as it predates this
/// process: a submit the previous process started is no longer in flight. The
/// client snapshot is consulted first, and an intent whose wire token a client
/// lists is handed to the queue observer's own resolution, which binds the
/// unbound row to that job. Only when every client that could hold the intent
/// answered in full without listing it is the intent released: its binding is
/// ended (which stamps the download terminal), a failed-grab history entry is
/// written without blocklisting the release, which was never seen to fail, and
/// its wanted scope is re-opened under its existing coverage, as a failed grab
/// re-opens it.
pub(crate) async fn release_unconfirmed_grab_intents(app: &AppUseCase) {
    let now = Utc::now();
    let grace_cutoff = now - Duration::minutes(UNCONFIRMED_GRAB_RELEASE_GRACE_MINUTES);
    let submissions = &app.services.workflow.download_submissions;
    let mut candidates = match submissions
        .list_active_unbound_submitted_before(grace_cutoff)
        .await
    {
        Ok(rows) => rows
            .into_iter()
            .map(|row| (row, UnconfirmedGrabAge::PastGrace))
            .collect::<Vec<_>>(),
        Err(error) => {
            warn!(error = %error, "failed to list unconfirmed grab intents");
            return;
        }
    };
    let process_started_at = app.runtime.acquisition.process_started_at;
    if process_started_at > grace_cutoff {
        match submissions
            .list_active_unbound_submitted_before(process_started_at)
            .await
        {
            Ok(rows) => {
                for row in rows {
                    if !candidates.iter().any(|(candidate, _)| {
                        candidate.submission.download_id == row.submission.download_id
                    }) {
                        candidates.push((row, UnconfirmedGrabAge::BeforeRestart));
                    }
                }
            }
            Err(error) => {
                warn!(error = %error, "failed to list grab intents left by a previous process");
                return;
            }
        }
    }
    if candidates.is_empty() {
        return;
    }

    // A fresh read: this decides that a job is absent, so it must describe
    // the clients as they are now, every client type included.
    let snapshot = match app
        .services
        .integrations
        .download_client
        .list_snapshot_outcome_excluding_client_types(UNCONFIRMED_GRAB_SNAPSHOT_ACTIVITY_LIMIT, &[])
        .await
    {
        Ok(snapshot) => snapshot,
        Err(error) => {
            warn!(
                error = %error,
                unconfirmed = candidates.len(),
                "download clients could not be read; unconfirmed grab intents are kept"
            );
            return;
        }
    };
    let configs = match app
        .services
        .integrations
        .download_client_configs
        .list(None)
        .await
    {
        Ok(configs) => configs,
        Err(error) => {
            warn!(
                error = %error,
                "download client configs could not be read; unconfirmed grab intents are kept"
            );
            return;
        }
    };
    let configured_client_ids = configs
        .iter()
        .map(|config| config.id.clone())
        .collect::<HashSet<_>>();
    let enabled_client_ids = configs
        .iter()
        .filter(|config| config.is_enabled)
        .map(|config| config.id.clone())
        .collect::<Vec<_>>();

    for (intent, age) in candidates {
        let submission = &intent.submission;
        let listed = snapshot
            .items
            .iter()
            .filter(|item| {
                item.download_id
                    .as_deref()
                    .and_then(scryer_domain::download_identity::DownloadId::from_wire)
                    == Some(submission.download_id)
            })
            .map(crate::download_identity::observed_queue_item_job)
            .chain(
                snapshot
                    .completed_downloads
                    .iter()
                    .flat_map(|completed| completed.rows.iter())
                    .filter(|item| {
                        item.download_id
                            .as_deref()
                            .and_then(scryer_domain::download_identity::DownloadId::from_wire)
                            == Some(submission.download_id)
                    })
                    .map(crate::download_identity::observed_completed_job),
            )
            .collect::<Vec<_>>();
        if !listed.is_empty() {
            // The client holds the grab after all: bind it the way the queue
            // observer does, and never drop it.
            for observation in listed {
                crate::download_identity::resolve_observed_client_job(app, observation).await;
            }
            app.runtime
                .acquisition
                .invalidate_download_registry_observations();
            info!(
                title_id = submission.title_id.as_str(),
                download_id = %submission.download_id,
                "unconfirmed grab intent is listed by its download client; bound it to the job"
            );
            continue;
        }
        if !unconfirmed_grab_absence_is_proven(
            &intent,
            &snapshot,
            &configured_client_ids,
            &enabled_client_ids,
        ) {
            debug!(
                title_id = submission.title_id.as_str(),
                download_id = %submission.download_id,
                "a download client that could hold this unconfirmed grab did not answer in full; keeping it"
            );
            continue;
        }
        release_unconfirmed_grab_intent(app, submission, age).await;
    }
}

/// Why an unconfirmed grab intent is old enough to release.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum UnconfirmedGrabAge {
    PastGrace,
    BeforeRestart,
}

/// Whether the snapshot proves no client holds this intent: the client it was
/// sent to answered in full (or no longer exists), or, for an intent that
/// never learned its client, every enabled client answered in full.
///
/// "In full" means both reads succeeded and the history window covers the
/// submission. The queue is listed whole, but recent activity is bounded: a
/// client whose window filled the limit may hold the job in history older
/// than the rows it returned, so it covers the submission only when its
/// oldest returned row predates the submission by
/// [`UNCONFIRMED_GRAB_WINDOW_CLOCK_MARGIN_MINUTES`].
fn unconfirmed_grab_absence_is_proven(
    intent: &crate::UnconfirmedDownloadSubmission,
    snapshot: &crate::ports::DownloadClientSnapshotOutcome,
    configured_client_ids: &HashSet<String>,
    enabled_client_ids: &[String],
) -> bool {
    let answered_in_full = |client_id: &str| {
        snapshot.authoritative_client_ids.contains(client_id)
            && unconfirmed_grab_window_covers_submission(
                snapshot.saturated_activity_windows.get(client_id),
                intent.submitted_at,
            )
    };
    match intent
        .submission
        .download_client_id
        .as_deref()
        .map(str::trim)
        .filter(|client_id| !client_id.is_empty())
    {
        Some(client_id) => {
            answered_in_full(client_id) || !configured_client_ids.contains(client_id)
        }
        None => enabled_client_ids
            .iter()
            .all(|client_id| answered_in_full(client_id)),
    }
}

/// Whether one client's recent-activity window reaches back to a submission.
/// `saturated` is the client's entry in
/// [`crate::ports::DownloadClientSnapshotOutcome::saturated_activity_windows`]:
/// absent when the client returned fewer rows than the limit, which is its
/// whole history.
fn unconfirmed_grab_window_covers_submission(
    saturated: Option<&Option<DateTime<Utc>>>,
    submitted_at: Option<DateTime<Utc>>,
) -> bool {
    match saturated {
        None => true,
        Some(oldest) => match (*oldest, submitted_at) {
            (Some(oldest), Some(submitted_at)) => {
                oldest
                    < submitted_at - Duration::minutes(UNCONFIRMED_GRAB_WINDOW_CLOCK_MARGIN_MINUTES)
            }
            // A filled window of unknown age, or a submission of unknown
            // time, cannot show that the window reaches the submission.
            _ => false,
        },
    }
}

async fn release_unconfirmed_grab_intent(
    app: &AppUseCase,
    submission: &DownloadSubmission,
    age: UnconfirmedGrabAge,
) {
    let title_id = submission.title_id.as_str();
    match app
        .services
        .workflow
        .download_submissions
        .release_unconfirmed_submission(&submission.download_id)
        .await
    {
        // A job bound it between the snapshot and now; it is live after all.
        Ok(false) => return,
        Ok(true) => {}
        Err(error) => {
            warn!(
                title_id,
                download_id = %submission.download_id,
                error = %error,
                "failed to release an unconfirmed grab intent"
            );
            return;
        }
    }
    // As after a withdrawal: the ended binding retires memoized resolutions of
    // its id, and the title's cached submission state no longer describes it.
    app.runtime
        .acquisition
        .invalidate_download_registry_observations();
    app.runtime
        .acquisition
        .download_submission_guards
        .clear_title_state(title_id);

    let operator_submission =
        submission.purpose.is_operator_queued() || submission.purpose.is_manual_replacement();
    let wanted_items = if operator_submission {
        Vec::new()
    } else {
        unconfirmed_grab_wanted_items(app, submission).await
    };
    let pack_items = matches!(
        submission.scope,
        SubmissionScope::Collection { .. } | SubmissionScope::EpisodeSet { .. }
    )
    .then_some(wanted_items.as_slice());
    let attribution = resolve_failed_release_attribution(
        app,
        Some(title_id),
        Some(submission),
        if pack_items.is_some() {
            None
        } else {
            wanted_items.first()
        },
        pack_items,
    )
    .await;

    let unconfirmed = match age {
        UnconfirmedGrabAge::PastGrace => format!(
            "the download client never confirmed this grab (Scryer restarted or the client answered ambiguously); released after {UNCONFIRMED_GRAB_RELEASE_GRACE_MINUTES} minutes"
        ),
        UnconfirmedGrabAge::BeforeRestart => {
            "the download client never confirmed this grab before Scryer restarted; released"
                .to_string()
        }
    };
    let failure_reason = if wanted_items.is_empty() {
        unconfirmed
    } else {
        format!("{unconfirmed}; re-opened scope to try its saved search results")
    };
    record_failed_release_outcome(
        app,
        Some(title_id),
        &attribution,
        normalize_release_name(submission.source_title.as_deref()),
        resolved_failed_release_hint(Some(submission)),
        submission.source_provider_id.clone().unwrap_or_default(),
        submission.info_hash.clone(),
        None,
        submission.download_client_id.clone(),
        None,
        normalized_non_empty_owned(Some(submission.download_client_type.clone())),
        release_quality_hint(submission.source_title.as_deref()),
        Some(failure_reason),
        // Never confirmed as failed, so the release stays eligible.
        None,
        None,
        None,
    )
    .await;

    for item in &wanted_items {
        app.reopen_wanted_scope_for_acquisition(item, CoverageReopen::Keep)
            .await;
    }
    if !wanted_items.is_empty() {
        app.runtime
            .acquisition
            .scope_reopened_since_walk
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }
    info!(
        title_id,
        download_id = %submission.download_id,
        release_title = submission.source_title.as_deref().unwrap_or(""),
        reopened_scopes = wanted_items.len(),
        "released a grab intent no download client confirmed"
    );
}

/// The wanted rows an unconfirmed grab was meant to fill: rows still `wanted`
/// for its scope, or `grabbed` for this very release.
async fn unconfirmed_grab_wanted_items(
    app: &AppUseCase,
    submission: &DownloadSubmission,
) -> Vec<AcquisitionScopeState> {
    if matches!(
        submission.scope,
        SubmissionScope::Collection { .. } | SubmissionScope::EpisodeSet { .. }
    ) {
        return match resolve_failed_pack_episode_wanted_items(app, submission).await {
            Ok(items) => items,
            Err(error) => {
                warn!(
                    title_id = submission.title_id.as_str(),
                    error = %error,
                    "failed to resolve wanted items for an unconfirmed pack grab"
                );
                Vec::new()
            }
        };
    }
    let items = match app
        .services
        .workflow
        .acquisition_scope_states
        .list_acquisition_scope_states_for_title_ids_without_decisions(std::slice::from_ref(&submission.title_id))
        .await
    {
        Ok(items) => items,
        Err(error) => {
            warn!(
                title_id = submission.title_id.as_str(),
                error = %error,
                "failed to list wanted items for an unconfirmed grab"
            );
            return Vec::new();
        }
    };
    let release = normalize_release_name(submission.source_title.as_deref());
    items
        .into_iter()
        .filter(|item| {
            wanted_item_matches_single_scope(item, &submission.scope)
                && (item.status == AcquisitionScopeStatus::Wanted
                    || (item.status == AcquisitionScopeStatus::Grabbed
                        && release.is_some()
                        && extract_grabbed_release_title(item.grabbed_release.as_deref())
                            .and_then(|grabbed| normalize_release_name(Some(grabbed.as_str())))
                            == release))
        })
        .collect()
}

/// Drop saved search results whose scope no longer needs them.
///
/// A scope keeps its saved results while it is `wanted` (the cursor tries them
/// before spending an indexer query) or `grabbed` (they are the fallback if that
/// grab fails). Anything else — completed, paused, or removed — has no use for
/// them. There is deliberately no age or count limit: the whole ranked list is
/// kept until one of its releases lands or every one of them has been tried.
pub(crate) async fn prune_standby_candidates(app: &AppUseCase) {
    // Runs every poll tick, so it reads only ids and statuses: the distinct
    // wanted items that hold saved results, then those items' statuses in
    // primary-key batches. The saved rows themselves are never loaded here.
    let wanted_item_ids = match app
        .services
        .workflow
        .pending_releases
        .list_standby_wanted_item_ids()
        .await
    {
        Ok(ids) => ids,
        Err(error) => {
            warn!(error = %error, "failed to list scopes holding saved search results");
            return;
        }
    };

    for batch in wanted_item_ids.chunks(STANDBY_PRUNE_STATUS_BATCH) {
        let statuses = match app
            .services
            .workflow
            .acquisition_scope_states
            .list_acquisition_scope_statuses_by_ids(batch)
            .await
        {
            Ok(statuses) => statuses,
            Err(error) => {
                // Unknown is not unused: these scopes keep their saved
                // results until a later tick can read them.
                warn!(
                    error = %error,
                    scopes = batch.len(),
                    "failed to read scope statuses; their saved search results are kept"
                );
                continue;
            }
        };
        for wanted_item_id in batch {
            let still_useful = statuses.get(wanted_item_id).is_some_and(|status| {
                matches!(
                    status,
                    AcquisitionScopeStatus::Wanted | AcquisitionScopeStatus::Grabbed
                )
            });
            if !still_useful {
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .delete_standby_pending_releases_for_wanted_item(wanted_item_id)
                    .await;
            }
        }
    }
}

/// Scope statuses read per query while pruning saved search results.
const STANDBY_PRUNE_STATUS_BATCH: usize = 500;

/// Walk a scope's saved search results, best first, and grab the first one
/// that is still eligible.
///
/// Every row is re-judged now, not when it was saved: against the title's
/// blocklist, the download client's current queue, and — through
/// `try_grab_pending_release` — the swarm and admission policy. Rows that no
/// longer qualify are expired and skipped; the rows after a successful grab stay
/// `Standby`, so if that grab fails too the walk continues down the same list.
///
/// A row refused because a queued release already covers its scope marks that
/// scope covered. Later rows within a covered scope are skipped without being
/// claimed or judged, so a covered scope costs one judged row per cycle; a
/// row reaching beyond every covered scope (a pack with members still
/// missing) is judged as usual.
#[cfg(test)]
pub(crate) async fn try_saved_candidates(
    app: &AppUseCase,
    item: &AcquisitionScopeState,
    failed_release_title: Option<&str>,
    excluded_episode_ids: Option<&HashSet<String>>,
    dl_snapshot: &DownloadClientSnapshot,
    now: &DateTime<Utc>,
    initiated_by: &DomainEventActor,
) -> StandbyRecoveryOutcome {
    try_saved_candidates_with_trigger(
        app,
        item,
        SavedCandidateExclusions {
            failed_release_title,
            excluded_episode_ids,
        },
        dl_snapshot,
        now,
        initiated_by,
        super::pending::PendingGrabTrigger::Automatic,
    )
    .await
}

/// Releases and episode scopes the saved-candidate walk must leave alone.
pub(crate) struct SavedCandidateExclusions<'a> {
    pub failed_release_title: Option<&'a str>,
    pub excluded_episode_ids: Option<&'a HashSet<String>>,
}

#[cfg(test)]
pub(crate) async fn try_saved_candidates_with_trigger(
    app: &AppUseCase,
    item: &AcquisitionScopeState,
    exclusions: SavedCandidateExclusions<'_>,
    dl_snapshot: &DownloadClientSnapshot,
    now: &DateTime<Utc>,
    initiated_by: &DomainEventActor,
    trigger: super::pending::PendingGrabTrigger,
) -> StandbyRecoveryOutcome {
    try_saved_candidates_holding_releases(
        app,
        item,
        exclusions,
        dl_snapshot,
        now,
        initiated_by,
        trigger,
        None,
    )
    .await
}

/// [`try_saved_candidates_with_trigger`] inside a title's walk. `release_holds`
/// is `Some` for a title with an added quality profile: a saved release the
/// walk already submitted for another quality profile is passed over with the
/// hold recorded, and the release this walk grabs is held for `item`'s profile.
#[expect(
    clippy::too_many_arguments,
    reason = "the saved-candidate walk carries the walk's release holds beside its grab inputs"
)]
async fn try_saved_candidates_holding_releases(
    app: &AppUseCase,
    item: &AcquisitionScopeState,
    exclusions: SavedCandidateExclusions<'_>,
    dl_snapshot: &DownloadClientSnapshot,
    now: &DateTime<Utc>,
    initiated_by: &DomainEventActor,
    trigger: super::pending::PendingGrabTrigger,
    mut release_holds: Option<&mut ProfileReleaseHolds>,
) -> StandbyRecoveryOutcome {
    let SavedCandidateExclusions {
        failed_release_title,
        excluded_episode_ids,
    } = exclusions;
    // A waiting row is already the chosen best candidate. Never claim a
    // lower-ranked standby release while the delay-promotion lane owns it.
    // A row the client refused is not that lane's (see
    // `pending_release_claims_scope`): it is a saved result whose submission
    // the client turned away, so it is walked below with the standby rows —
    // submitted again, and counted if it is refused again.
    let (claimed, refused): (Vec<_>, Vec<_>) = app
        .services
        .workflow
        .pending_releases
        .list_pending_releases_for_wanted_item(&item.id)
        .await
        .unwrap_or_default()
        .into_iter()
        .partition(super::pending::pending_release_claims_scope);
    if !claimed.is_empty() {
        return StandbyRecoveryOutcome::Parked { scope: None };
    }

    let mut standby_releases = app
        .services
        .workflow
        .pending_releases
        .list_standby_pending_releases_for_wanted_item(&item.id)
        .await
        .unwrap_or_default();
    standby_releases.extend(refused);

    let mut season_pack_ids = HashSet::new();
    let mut series_pack_ids = HashSet::new();
    let mut standby_scopes = HashMap::new();
    // Title-wide standby rows only matter to an episode: movies and other
    // non-episode scopes cannot be covered by a sibling season pack, so avoid
    // the title-wide read and parse work entirely for them.
    if let Some(episode_id) = item.episode_id.as_deref() {
        let target_episode = app
            .services
            .catalog
            .shows
            .get_episode_by_id(episode_id)
            .await
            .ok()
            .flatten();
        // Season-pack rows belong to the anchor episode that found the pack,
        // but every covered episode must be able to continue that same ranked
        // list. Parse each title-wide standby row once, retaining its coverage
        // and pack classification for both the merge and ordering passes.
        let title = app
            .services
            .catalog
            .titles
            .get_by_id(&item.title_id)
            .await
            .ok()
            .flatten();
        if let (Some(target_episode), Some(title)) = (target_episode, title) {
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
            let parse_context = crate::release_parser::build_release_parse_context_for_title(
                &title,
                &catalog_episodes,
                Some(title.facet.as_str()),
            );
            let parse_coverage = |pending: &PendingRelease| {
                let parsed = crate::release_parser::parse_release_metadata_for_target(
                    &pending.release_title,
                    &parse_context,
                );
                let is_season_pack = parsed
                    .episode
                    .as_ref()
                    .is_some_and(|episode| episode.full_season);
                let is_series_pack = parsed
                    .episode
                    .as_ref()
                    .is_some_and(|episode| episode.is_series_pack);
                let coverage = crate::acquisition_coverage::resolve_release_coverage(
                    &parsed,
                    &catalog_episodes,
                    &catalog_collections,
                    None,
                );
                let covers_item = coverage.covers_episode(&target_episode);
                let scope = coverage.submission_scope_or(&item.submission_scope());
                (covers_item, is_season_pack, is_series_pack, scope)
            };

            let title_pending = app
                .services
                .workflow
                .pending_releases
                .list_pending_releases_for_title(&item.title_id)
                .await
                .unwrap_or_default();
            // Only a waiting release of the item's own quality profile holds
            // it: another profile's delay never parks this one.
            if let Some(scope) = title_pending
                .iter()
                .filter(|pending| pending.profile_slot == item.profile_slot)
                .find_map(|pending| {
                    let metadata = parse_coverage(pending);
                    (pending.status == PendingReleaseStatus::Waiting
                        && super::pending::pending_release_claims_scope(pending)
                        && pending.wanted_item_id != item.id
                        && metadata.0)
                        .then_some(metadata.3)
                })
            {
                return StandbyRecoveryOutcome::Parked { scope: Some(scope) };
            }

            let mut known_ids = standby_releases
                .iter()
                .map(|pending| pending.id.clone())
                .collect::<HashSet<_>>();
            let title_standby = app
                .services
                .workflow
                .pending_releases
                .list_standby_pending_releases_for_title(&item.title_id)
                .await
                .unwrap_or_default();
            let mut title_standby_metadata = std::collections::HashMap::new();
            // Another quality profile's saved results are that profile's to
            // walk; they are never recovered or retried under this one.
            for pending in title_standby
                .into_iter()
                .filter(|pending| pending.profile_slot == item.profile_slot)
            {
                let metadata = parse_coverage(&pending);
                standby_scopes.insert(pending.id.clone(), metadata.3.clone());
                let covers_item = metadata.0;
                title_standby_metadata.insert(pending.id.clone(), metadata);
                if known_ids.insert(pending.id.clone())
                    && pending.wanted_item_id != item.id
                    && covers_item
                {
                    standby_releases.push(pending);
                }
            }
            // Client-refused rows are `waiting`, not `standby`, so the
            // title-wide read above never saw them. Parse them the same way:
            // a refused pack keeps its own span for the covered-scope skip
            // rather than borrowing the walked episode's.
            for pending in &standby_releases {
                if title_standby_metadata.contains_key(&pending.id) {
                    continue;
                }
                let metadata = parse_coverage(pending);
                standby_scopes.insert(pending.id.clone(), metadata.3.clone());
                title_standby_metadata.insert(pending.id.clone(), metadata);
            }

            season_pack_ids.extend(
                standby_releases
                    .iter()
                    .filter(|pending| {
                        title_standby_metadata
                            .get(&pending.id)
                            .is_some_and(|metadata| metadata.1)
                    })
                    .map(|pending| pending.id.clone()),
            );
            series_pack_ids.extend(
                standby_releases
                    .iter()
                    .filter(|pending| {
                        title_standby_metadata
                            .get(&pending.id)
                            .is_some_and(|metadata| metadata.2)
                    })
                    .map(|pending| pending.id.clone()),
            );
        }
    }

    // A season pack is a whole-season acquisition. For an episode scope, all
    // single-episode and episode-set standby releases are exhausted first; only
    // then does the walk consider packs. Each partition keeps the canonical
    // persistence order (score descending, then oldest first).
    order_standby_releases(&mut standby_releases, &season_pack_ids, &series_pack_ids);
    // Standby candidates are re-checked against the per-title blocklist (the
    // single, removable exclusion source), never the failed-attempt history.
    let db_blocklist = app
        .load_title_release_blocklist_signatures(
            &item.title_id,
            standby_releases
                .iter()
                .map(|standby| (standby.release_title.as_str(), standby.info_hash.as_deref())),
        )
        .await;
    let mut stale_indexer_ids = HashSet::new();
    let mut covered_scopes: Vec<SubmissionScope> = Vec::new();
    // Indexers whose monthly limit refused a grab during this walk. Their
    // other saved results stay `Standby`, unclaimed and untried.
    let mut limit_refused_indexers: HashSet<String> = HashSet::new();
    // The title, read only when a release held for another quality profile
    // needs its refusal recorded.
    let mut held_title: Option<Option<Title>> = None;

    for standby in standby_releases {
        if standby
            .indexer_id
            .as_deref()
            .is_some_and(|id| limit_refused_indexers.contains(id))
        {
            continue;
        }
        // Already known to be at its limit: the saved result stays `Standby`
        // with no claim, no attempt and no restore.
        if let Some(indexer_id) = standby.indexer_id.as_ref()
            && app.indexer_monthly_grab_refused_now(Some(indexer_id))
        {
            limit_refused_indexers.insert(indexer_id.clone());
            continue;
        }
        // Already submitted for another quality profile in this walk: the
        // saved result stays `Standby`, unclaimed, and the hold is recorded.
        if release_holds.as_deref().is_some_and(|holds| {
            holds.release_held_for_other(&standby.release_title, &item.profile_slot)
        }) {
            if held_title.is_none() {
                held_title = Some(
                    app.services
                        .catalog
                        .titles
                        .get_by_id(&item.title_id)
                        .await
                        .ok()
                        .flatten(),
                );
            }
            if let Some(Some(title)) = held_title.as_ref() {
                record_pending_release_decision(
                    app,
                    item,
                    title,
                    &standby,
                    standby.release_score,
                    ReleaseAutoDecisionCode::HeldForOtherProfile,
                    None,
                    now,
                )
                .await;
            }
            debug!(
                title_id = item.title_id.as_str(),
                standby_release = standby.release_title.as_str(),
                "saved search result already submitted for another quality profile; trying the next one"
            );
            continue;
        }
        let standby_scope = standby_scopes
            .get(&standby.id)
            .cloned()
            .unwrap_or_else(|| item.submission_scope());
        // A series pack's span may be unresolved (it then carries the walked
        // item's scope) and can reach seasons no queued release covers, so it
        // is always judged.
        if !series_pack_ids.contains(&standby.id)
            && covered_scopes
                .iter()
                .any(|covered| standby_scope_within(&standby_scope, covered))
        {
            // A queued release already covers everything this row would
            // fetch. Leave it `Standby`, unclaimed and unjudged.
            continue;
        }
        if series_pack_ids.contains(&standby.id)
            && excluded_episode_ids.is_some_and(|excluded| {
                episode_ids_for_scope(&standby_scope)
                    .is_some_and(|episode_ids| episode_ids.iter().any(|id| excluded.contains(id)))
            })
        {
            // Keep the saved result for failure recovery, but never submit an
            // overlapping series pack while this cycle already owns a member.
            continue;
        }
        let mut effective_wanted = item.clone();
        effective_wanted.grabbed_release = None;
        effective_wanted.last_search_at = None;

        let blocklisted = crate::app_usecase_discovery::is_release_blocklisted(
            standby.indexer_id.as_deref(),
            &standby.release_title,
            standby.info_hash.as_deref(),
            &db_blocklist,
        );
        // A pinned route (an indexer-to-client mapping) names the one client
        // this release can reach. An unreadable queue then hides nothing worth
        // deferring for — there is no second client that could already hold it
        // — and parking here is what leaves the operator with no attempt row
        // explaining why the pinned client never ran. Let the grab reach the
        // router, which asks the pinned client and records its answer.
        let blind_queue = dl_snapshot.queue_listing_failed();
        let route_pinned = blind_queue
            && !blocklisted
            && app
                .release_route_is_pinned(standby.indexer_id.as_deref())
                .await;

        // A `standby` row that would come out of this pass still `standby` is
        // settled from reads before the claim, so a scope whose answer has not
        // changed costs no writes: a blocklisted row, a release the client
        // already holds, and a release a queued one covers. The claim is only
        // taken for a pass that acts on the row. A client-refused row is
        // `waiting` and leaves `standby` on every path, so it is claimed first
        // as before.
        let mut judged = None;
        if standby.status == PendingReleaseStatus::Standby {
            if blocklisted {
                continue;
            }
            if !blind_queue && dl_snapshot.is_active(&standby.release_title) {
                return StandbyRecoveryOutcome::Active {
                    scope: standby_scope,
                    stale_indexer_ids: stale_indexer_ids.into_iter().collect(),
                };
            }
            if !blind_queue || route_pinned {
                let judgement = app
                    .judge_pending_release(&effective_wanted, &standby, now, trigger)
                    .await;
                if let Ok(super::pending::PendingJudgement::Decided(
                    super::pending::PendingGrabOutcome::QueueCovered {
                        queued_release,
                        reason,
                        message,
                    },
                )) = &judgement
                {
                    log_saved_result_queue_covered(item, &standby, queued_release, reason, message);
                    covered_scopes.push(standby_scope);
                    continue;
                }
                judged = Some(judgement);
            }
        }

        // From the row's own status: a client-refused row arrives here still
        // `waiting`, and a stale expectation would skip it.
        let claimed = app
            .services
            .workflow
            .pending_releases
            .compare_and_set_pending_release_status(
                &standby.id,
                standby.status,
                PendingReleaseStatus::Processing,
                None,
            )
            .await
            .unwrap_or(false);
        if !claimed {
            continue;
        }

        if blocklisted {
            // A blocklist entry is removable, so it is not evidence the release
            // is bad — only that the operator does not want it now. Keep the row
            // walkable rather than burning the corpus behind it.
            let _ = app
                .services
                .workflow
                .pending_releases
                .update_pending_release_status(&standby.id, PendingReleaseStatus::Standby, None)
                .await;
            continue;
        }

        if blind_queue && !route_pinned {
            // Cannot confirm the release isn't already active; keep the standby
            // for a later cycle rather than expiring it on an unknown signal.
            info!(
                title_id = item.title_id.as_str(),
                standby_release = standby.release_title.as_str(),
                "standby reacquisition: queue listing failed, keeping release pending"
            );
            let _ = app
                .services
                .workflow
                .pending_releases
                .update_pending_release_status(&standby.id, PendingReleaseStatus::Standby, None)
                .await;
            return StandbyRecoveryOutcome::Deferred {
                scope: Some(standby_scope),
                refused: None,
            };
        }

        // `is_active` answers blind-true whenever the queue could not be read,
        // so only consult it when the listing was observable at all.
        if !blind_queue && dl_snapshot.is_active(&standby.release_title) {
            // The scope is covered for now, but that download can still fail.
            // Expiring the row here is what leaves the next failure with no
            // corpus to walk.
            let _ = app
                .services
                .workflow
                .pending_releases
                .update_pending_release_status(&standby.id, PendingReleaseStatus::Standby, None)
                .await;
            return StandbyRecoveryOutcome::Active {
                scope: standby_scope,
                stale_indexer_ids: stale_indexer_ids.into_iter().collect(),
            };
        }

        info!(
            title_id = item.title_id.as_str(),
            failed_release = ?failed_release_title,
            standby_release = standby.release_title.as_str(),
            "trying the next saved search result"
        );

        // Automatic: no operator asked for this release, so it is judged against
        // current policy the same way the delay-expiry promoter judges its rows.
        // Reacquiring into a swarm too small to finish would just fail again.
        // A row judged before its claim is not judged twice.
        let outcome = match judged {
            Some(Ok(super::pending::PendingJudgement::Decided(outcome))) => Ok(outcome),
            Some(Ok(super::pending::PendingJudgement::Admitted(admitted))) => {
                app.grab_admitted_pending_release(
                    &effective_wanted,
                    &standby,
                    now,
                    trigger,
                    *admitted,
                    initiated_by,
                )
                .await
            }
            Some(Err(error)) => Err(error),
            None => {
                app.try_grab_pending_release(
                    &effective_wanted,
                    &standby,
                    now,
                    trigger,
                    initiated_by,
                )
                .await
            }
        };
        match outcome {
            Ok(super::pending::PendingGrabOutcome::Grabbed { scope, .. }) => {
                let grabbed_at = now.to_rfc3339();
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(
                        &standby.id,
                        PendingReleaseStatus::Grabbed,
                        Some(&grabbed_at),
                    )
                    .await;
                if let Some(holds) = release_holds.as_deref_mut() {
                    holds.hold_release(&standby.release_title, &item.profile_slot);
                }

                // The remaining saved results stay `Standby`: if this grab fails
                // too, the next walk continues down the same list. The grab
                // itself recorded `ReleaseGrabbed`.

                return StandbyRecoveryOutcome::Recovered { scope };
            }
            Ok(
                outcome @ (super::pending::PendingGrabOutcome::Deferred
                | super::pending::PendingGrabOutcome::SubmitRefused(_)),
            ) => {
                let refused = match outcome {
                    super::pending::PendingGrabOutcome::SubmitRefused(refused) => Some(refused),
                    _ => None,
                };
                info!(
                    release = standby.release_title.as_str(),
                    "standby reacquisition: download client unavailable, keeping release pending"
                );
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(&standby.id, PendingReleaseStatus::Standby, None)
                    .await;
                return StandbyRecoveryOutcome::Deferred {
                    scope: Some(standby_scope),
                    refused,
                };
            }
            Ok(super::pending::PendingGrabOutcome::QueueCovered {
                queued_release,
                reason,
                message,
            }) => {
                // Nothing is fetched beside a release the client is still
                // working, and only a strict upgrade beside one it is not. This
                // one is neither, but it stays walkable: if the queued release fails,
                // it is the next saved result for the scope. Every later row
                // within this scope is skipped unjudged: a strict upgrade saved
                // below this row waits until the queued release leaves the
                // queue, rather than costing a claim, a submissions read and an
                // admission pass each cycle. Rows reaching beyond the scope are
                // still judged.
                log_saved_result_queue_covered(item, &standby, &queued_release, &reason, &message);
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(&standby.id, PendingReleaseStatus::Standby, None)
                    .await;
                covered_scopes.push(standby_scope);
            }
            Ok(super::pending::PendingGrabOutcome::IndexerLimitRefused) => {
                // The saved result is as good as it was; only its indexer is
                // at a monthly limit. Hand the claim back and try a saved
                // result from another indexer.
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(&standby.id, PendingReleaseStatus::Standby, None)
                    .await;
                if let Some(indexer_id) = standby.indexer_id.as_ref() {
                    limit_refused_indexers.insert(indexer_id.clone());
                }
            }
            Ok(super::pending::PendingGrabOutcome::Parked) => {
                return StandbyRecoveryOutcome::Parked {
                    scope: Some(standby_scope),
                };
            }
            Ok(super::pending::PendingGrabOutcome::SourceGone) => {
                if let Some(indexer_id) = standby.indexer_id.as_ref() {
                    stale_indexer_ids.insert(indexer_id.clone());
                }
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(&standby.id, PendingReleaseStatus::Expired, None)
                    .await;
            }
            Ok(super::pending::PendingGrabOutcome::Rejected) | Err(_) => {
                let _ = app
                    .services
                    .workflow
                    .pending_releases
                    .update_pending_release_status(&standby.id, PendingReleaseStatus::Expired, None)
                    .await;
            }
        }
    }

    let stale_indexer_ids = stale_indexer_ids.into_iter().collect();
    match covered_scopes.into_iter().next() {
        Some(scope) => StandbyRecoveryOutcome::Active {
            scope,
            stale_indexer_ids,
        },
        None => StandbyRecoveryOutcome::Exhausted { stale_indexer_ids },
    }
}

fn log_saved_result_queue_covered(
    item: &AcquisitionScopeState,
    standby: &PendingRelease,
    queued_release: &str,
    reason: &crate::admission::AdmissionRejectionReason,
    message: &str,
) {
    debug!(
        title_id = item.title_id.as_str(),
        standby_release = standby.release_title.as_str(),
        queued_release,
        reason = ?reason,
        reason_code = reason.reason_code().map(crate::GrabAdmissionReason::code),
        detail = message,
        "saved search result not grabbed: a queued release already covers this scope"
    );
}

/// Whether a saved row's scope fetches nothing beyond a scope a queued release
/// already covers. Decided from the scopes alone, with no catalog read: a
/// single episode is never broader than the season it was saved under, and an
/// episode set can span seasons so only a subset of a covered set counts. A
/// title-scoped row is refused by any equal-or-better queued release that
/// overlaps the title, whether or not that release covers every episode, so a
/// covered title scope hides only another title-scoped row. A row that is not
/// within is judged as usual, so an unknown pairing errs toward judging.
fn standby_scope_within(row: &SubmissionScope, covered: &SubmissionScope) -> bool {
    match covered {
        SubmissionScope::Title => row == covered,
        SubmissionScope::Collection { .. } => {
            matches!(row, SubmissionScope::Episode { .. }) || row == covered
        }
        SubmissionScope::EpisodeSet { episode_ids } => match row {
            SubmissionScope::Episode { episode_id } => episode_ids.contains(episode_id),
            SubmissionScope::EpisodeSet {
                episode_ids: row_ids,
            } => row_ids.iter().all(|id| episode_ids.contains(id)),
            _ => false,
        },
        SubmissionScope::Episode { episode_id } => match row {
            SubmissionScope::Episode { episode_id: row_id } => row_id == episode_id,
            SubmissionScope::EpisodeSet {
                episode_ids: row_ids,
            } => row_ids.iter().all(|id| id == episode_id),
            _ => false,
        },
        SubmissionScope::SeriesMovie { .. } | SubmissionScope::Orphan => row == covered,
    }
}

/// The standby row a ranked search result is parked as, so a later walk can
/// grab it without searching again.
fn standby_row(
    wanted_item_id: &str,
    title_id: &str,
    profile_slot: &scryer_domain::ProfileSlot,
    candidate: &IndexerSearchResult,
    source_hint_value: String,
    rank: usize,
    now: &DateTime<Utc>,
) -> PendingRelease {
    let candidate_score = candidate
        .quality_profile_decision
        .as_ref()
        .map_or_default(|decision| decision.preference_score);
    let scoring_log_json = candidate
        .quality_profile_decision
        .as_ref()
        .and_then(|decision| {
            scryer_codec::json::to_string(&crate::ReleaseDecisionExplanation::ScoringLog(
                decision
                    .scoring_log
                    .iter()
                    .map(crate::acquisition::decision_explanation::RecordedScoringEntry::of)
                    .collect(),
            ))
            .ok()
        });

    PendingRelease {
        http_release: candidate.http.as_deref().cloned(),
        id: Id::new().0,
        wanted_item_id: wanted_item_id.to_string(),
        title_id: title_id.to_string(),
        release_title: candidate.title.clone(),
        release_url: Some(source_hint_value),
        source_kind: candidate.source_kind,
        release_size_bytes: candidate.size_bytes,
        release_score: candidate_score,
        scoring_log_json,
        indexer_source: Some(candidate.source.clone()),
        indexer_id: candidate.indexer_id.clone(),
        release_guid: candidate.guid.clone(),
        added_at: (*now + chrono::Duration::microseconds(rank as i64))
            .to_rfc3339_opts(chrono::SecondsFormat::Nanos, true),
        last_observed_at: now.to_rfc3339(),
        delay_until: now.to_rfc3339(),
        status: PendingReleaseStatus::Standby,
        grabbed_at: None,
        source_password: crate::normalize_release_password(candidate.password_hint.as_deref()),
        published_at: candidate.published_at.clone(),
        info_hash: candidate
            .extra
            .get("info_hash")
            .and_then(|value| value.as_str())
            .map(str::to_string),
        seed_minimums: crate::ReleaseSeedMinimums::from_release_extra(&candidate.extra),
        seeders: crate::acquisition::seed_goals::seeders_from_extra(&candidate.extra),
        release_identity: String::new(),
        coverage_identity: String::new(),
        role: crate::types::PendingReleaseRole::Fallback,
        last_decision_code: None,
        release_age_unknown: false,
        release_listing_json: ReleaseListingSnapshot::json_for_candidate(candidate, *now),
        // The saved result belongs to the quality profile whose search found it.
        profile_slot: profile_slot.clone(),
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "standby candidate persistence carries the search context explicitly"
)]
async fn persist_standby_candidates<F>(
    app: &AppUseCase,
    item: &AcquisitionScopeState,
    title: &Title,
    results: &[IndexerSearchResult],
    start_index: usize,
    now: &DateTime<Utc>,
    failed_routes: &[DownloadRouteKey],
    db_blocklist: &crate::app_usecase_discovery::TitleReleaseBlocklistSignatures,
    include_candidate: F,
) -> bool
where
    F: Fn(&IndexerSearchResult) -> bool,
{
    let _ = app
        .services
        .workflow
        .pending_releases
        .delete_standby_pending_releases_for_wanted_item(&item.id)
        .await;

    let mut persisted = 0usize;
    let mut complete = true;
    let mut seen_source_hints = std::collections::HashSet::<String>::new();

    for (rank, candidate) in results.iter().enumerate().skip(start_index) {
        if !include_candidate(candidate) {
            continue;
        }
        let decision_code =
            effective_auto_decision_code_for_route(candidate, failed_routes, db_blocklist);
        // Transient holds are kept, not dropped. A delayed release becomes
        // grabbable when its window ends, an active one when that download
        // fails, and a route-unavailable one when the client comes back — none
        // of them is evidence about the release itself. Dropping them is how a
        // scope ends up converged with an empty corpus. A blocklisted release is
        // *not* here on purpose: the walk that just burned it, or the operator
        // who blocked it, means there is no reason to write the row fresh.
        if !decision_code.is_eligible()
            && !matches!(
                decision_code,
                ReleaseAutoDecisionCode::PendingDelay
                    | ReleaseAutoDecisionCode::AlreadyActive
                    | ReleaseAutoDecisionCode::DownloadClientUnavailable
            )
        {
            // No refusal ends the walk: a refused upgrade says nothing about
            // the candidates ranked below it (a PROPER passes the
            // upgrades-disabled guard that refuses a better tier above it, and
            // a related lower revision sorts level with an unrelated release
            // that is admitted).
            continue;
        }

        let source_hint = candidate
            .canonical_download_source()
            .map(|(source, _)| source);
        let Some(source_hint_value) = source_hint else {
            continue;
        };
        if !seen_source_hints.insert(source_hint_value.clone()) {
            continue;
        }

        let standby = standby_row(
            &item.id,
            &title.id,
            &item.profile_slot,
            candidate,
            source_hint_value,
            rank,
            now,
        );

        if app
            .services
            .workflow
            .pending_releases
            .insert_pending_release(&standby)
            .await
            .is_ok()
        {
            persisted += 1;
        } else {
            complete = false;
        }
    }

    if persisted > 0 {
        info!(
            wanted_item_id = item.id.as_str(),
            title_id = title.id.as_str(),
            standby_candidates = persisted,
            "persisted standby candidates for failed-download recovery"
        );
    }
    complete
}

#[cfg(all(test, unit_test_group = "5"))]
mod client_snapshot_tests {
    use super::*;

    fn snapshot(
        queue_listing_failed: bool,
        history_listing_failed: bool,
    ) -> DownloadClientSnapshot {
        DownloadClientSnapshot {
            active_titles: std::collections::HashSet::new(),
            active_client_ids: std::collections::HashSet::new(),
            active_raw_item_id_counts: std::collections::HashMap::new(),
            stale_downloading_client_ids: std::collections::HashSet::new(),
            stale_downloading_raw_item_ids: std::collections::HashSet::new(),
            completed_client_ids: std::collections::HashSet::new(),
            completed_raw_item_id_counts: std::collections::HashMap::new(),
            failed_by_download_id: std::collections::HashMap::new(),
            queue_listing_failed,
            history_listing_failed,
            unreadable_client_ids: std::collections::HashSet::new(),
        }
    }

    /// The grab-side double-submit guard matches the *release title string*,
    /// while import admission matches the *scope*. A second release for a scope
    /// another client already has queued therefore passes the grab guard and is
    /// then refused at import as `QueuedEqualOrBetter`.
    #[test]
    fn the_grab_guard_misses_a_different_release_for_an_already_queued_scope() {
        let mut snap = snapshot(false, false);
        // qBittorrent is holding this exact release for S01E01.
        snap.active_titles
            .insert("show.s01e01.720p.web-dl.av1-ntb".to_string());

        // The identical release is correctly recognised as active.
        assert!(
            snap.is_active("Show.S01E01.720p.WEB-DL.AV1-NTb"),
            "the same release title must be seen as already active"
        );

        // A DIFFERENT release for the SAME episode is not, so the grab proceeds
        // and SAB downloads a second copy of a scope that is already queued.
        assert!(
            !snap.is_active("Show.S01E01.1080p.WEB-DL.x264-GROUP"),
            "grab guard is title-string equality, so it cannot see that this \
             scope is already queued under another release name"
        );
    }

    /// SABnzbd post-processes in *history*: the job leaves the queue listing
    /// while it verifies, repairs, unpacks and moves. Each of those states is
    /// still a live claim on the scope; only a settled outcome is not.
    #[test]
    fn history_post_processing_states_are_live_claims() {
        for state in [
            DownloadQueueState::Queued,
            DownloadQueueState::Downloading,
            DownloadQueueState::Paused,
            DownloadQueueState::Verifying,
            DownloadQueueState::Repairing,
            DownloadQueueState::Extracting,
            DownloadQueueState::ImportPending,
            DownloadQueueState::Warning,
        ] {
            assert!(
                history_item_is_live_claim(state),
                "{state:?} in history is work the client is still doing"
            );
        }
        for state in [DownloadQueueState::Completed, DownloadQueueState::Failed] {
            assert!(
                !history_item_is_live_claim(state),
                "{state:?} is an outcome, recorded by the completed/failed sets instead"
            );
        }
    }

    #[test]
    fn a_parked_http_result_keeps_the_release_description_it_was_found_with() {
        let release = scryer_plugin_sdk::PluginHttpRelease {
            provider: "synthetic-provider".into(),
            item_id: "item-1".into(),
            page_url: "https://provider.invalid/watch/item-1".into(),
            ..Default::default()
        };
        let candidate = IndexerSearchResult {
            http: Some(Box::new(release.clone())),
            indexer_id: Some("indexer-http".into()),
            source: "synthetic".into(),
            title: "Synthetic.Show.S01E01.720p.WEB".into(),
            link: Some("https://provider.invalid/watch/item-1".into()),
            download_url: Some("https://provider.invalid/watch/item-1".into()),
            source_kind: None,
            size_bytes: None,
            published_at: None,
            thumbs_up: None,
            thumbs_down: None,
            indexer_languages: None,
            indexer_subtitles: None,
            indexer_grabs: None,
            password_hint: None,
            parsed_release_metadata: None,
            quality_profile_decision: None,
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
        };
        let row = standby_row(
            "wanted",
            "title",
            &scryer_domain::ProfileSlot::main(),
            &candidate,
            "https://provider.invalid/watch/item-1".into(),
            0,
            &Utc::now(),
        );
        assert_eq!(row.status, PendingReleaseStatus::Standby);
        assert_eq!(row.http_release, Some(release));

        let plain = IndexerSearchResult {
            http: None,
            ..candidate
        };
        let row = standby_row(
            "wanted",
            "title",
            &scryer_domain::ProfileSlot::main(),
            &plain,
            "https://x.invalid/a.nzb".into(),
            0,
            &Utc::now(),
        );
        assert_eq!(row.http_release, None);
    }

    fn standby(id: &str, score: i32, added_at: &str) -> PendingRelease {
        PendingRelease {
            http_release: None,
            id: id.to_string(),
            wanted_item_id: "wanted".to_string(),
            title_id: "title".to_string(),
            release_title: id.to_string(),
            release_url: None,
            source_kind: None,
            release_size_bytes: None,
            release_score: score,
            scoring_log_json: None,
            indexer_source: None,
            indexer_id: None,
            release_guid: None,
            added_at: added_at.to_string(),
            last_observed_at: added_at.to_string(),
            delay_until: added_at.to_string(),
            status: PendingReleaseStatus::Standby,
            grabbed_at: None,
            source_password: None,
            published_at: None,
            info_hash: None,
            seed_minimums: Default::default(),
            seeders: None,
            release_identity: id.to_string(),
            coverage_identity: "scope:wanted".to_string(),
            role: crate::types::PendingReleaseRole::Fallback,
            last_decision_code: None,
            release_age_unknown: false,
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    #[test]
    fn standby_order_tries_all_single_episode_rows_before_a_higher_scored_pack() {
        let mut standby = vec![
            standby("season-pack", 900, "2026-01-01T00:00:00Z"),
            standby("single-episode", 100, "2026-01-02T00:00:00Z"),
        ];
        let season_pack_ids = HashSet::from(["season-pack".to_string()]);

        order_standby_releases(&mut standby, &season_pack_ids, &HashSet::new());

        assert_eq!(
            standby
                .iter()
                .map(|pending| pending.id.as_str())
                .collect::<Vec<_>>(),
            vec!["single-episode", "season-pack"]
        );
    }

    #[test]
    fn series_pack_standby_order_preserves_persisted_search_rank() {
        let mut standby = vec![
            standby("rank-two", 900, "2026-01-01T00:00:00.000001000Z"),
            standby("rank-one", 100, "2026-01-01T00:00:00.000000000Z"),
        ];
        let pack_ids = HashSet::from(["rank-one".to_string(), "rank-two".to_string()]);

        order_standby_releases(&mut standby, &pack_ids, &pack_ids);

        assert_eq!(
            standby
                .iter()
                .map(|pending| pending.id.as_str())
                .collect::<Vec<_>>(),
            vec!["rank-one", "rank-two"]
        );
    }

    #[test]
    fn standby_order_is_total_for_mixed_plain_and_series_packs() {
        let mut standby = vec![
            standby("plain", 500, "2026-01-01T00:00:05Z"),
            standby("series-a", 100, "2026-01-01T00:00:00Z"),
            standby("series-b", 900, "2026-01-01T00:00:01Z"),
        ];
        let season_pack_ids = HashSet::from([
            "plain".to_string(),
            "series-a".to_string(),
            "series-b".to_string(),
        ]);
        let series_pack_ids = HashSet::from(["series-a".to_string(), "series-b".to_string()]);

        order_standby_releases(&mut standby, &season_pack_ids, &series_pack_ids);

        assert_eq!(
            standby
                .iter()
                .map(|pending| pending.id.as_str())
                .collect::<Vec<_>>(),
            vec!["series-a", "series-b", "plain"]
        );
    }

    #[test]
    fn standby_order_keeps_all_groups_ordered_in_a_large_mixed_list() {
        let mut standby = (0..8)
            .map(|index| {
                standby(
                    &format!("episode-{index}"),
                    index,
                    &format!("2026-01-01T00:00:{index:02}Z"),
                )
            })
            .chain((0..8).map(|index| {
                standby(
                    &format!("series-{index}"),
                    1000 - index,
                    &format!("2026-01-01T00:01:{index:02}Z"),
                )
            }))
            .chain((0..8).map(|index| {
                standby(
                    &format!("season-{index}"),
                    index,
                    &format!("2026-01-01T00:02:{index:02}Z"),
                )
            }))
            .collect::<Vec<_>>();
        standby.reverse();
        let season_pack_ids = (0..8)
            .map(|index| format!("series-{index}"))
            .chain((0..8).map(|index| format!("season-{index}")))
            .collect::<HashSet<_>>();
        let series_pack_ids = (0..8)
            .map(|index| format!("series-{index}"))
            .collect::<HashSet<_>>();

        order_standby_releases(&mut standby, &season_pack_ids, &series_pack_ids);

        let ids = standby
            .iter()
            .map(|pending| pending.id.as_str())
            .collect::<Vec<_>>();
        assert!(ids[..8].iter().all(|id| id.starts_with("episode-")));
        assert!(ids[8..16].iter().all(|id| id.starts_with("series-")));
        assert!(ids[16..].iter().all(|id| id.starts_with("season-")));
    }

    #[test]
    fn queue_listing_failure_treats_everything_as_active() {
        let snap = snapshot(true, false);
        assert!(snap.queue_listing_failed());
        // Any title / client item is treated as possibly-active so automatic
        // grabs skip/defer instead of double-submitting blind.
        assert!(snap.is_active("Some.Release.That.Is.Not.In.Any.Queue"));
        assert!(snap.has_active_client_item(Some("client-1"), "nzo_missing"));
        assert!(snap.has_active_client_item(None, "nzo_missing"));
    }

    #[test]
    fn observable_empty_queue_reports_nothing_active() {
        let snap = snapshot(false, false);
        assert!(!snap.queue_listing_failed());
        assert!(!snap.is_active("Some.Release"));
        assert!(!snap.has_active_client_item(Some("client-1"), "nzo_missing"));
    }

    #[test]
    fn history_listing_failure_reports_no_failures() {
        let mut snap = snapshot(false, true);
        snap.failed_by_download_id.insert(
            "client-1:nzo_1".to_string(),
            FailedDownloadSnapshot {
                reason: "MISSING ARTICLES".to_string(),
                download_client_item_id: "nzo_1".to_string(),
                client_id: "client-1".to_string(),
                client_name: None,
            },
        );
        // Even with a populated map, an unobservable history must not surface
        // failures (failure detection is skipped this cycle).
        assert!(snap.failed_item(Some("client-1"), "nzo_1").is_none());
        assert!(!snap.reports_failed_items());

        // With history observable, the same entry is reported.
        snap.history_listing_failed = false;
        assert!(snap.failed_item(Some("client-1"), "nzo_1").is_some());
        assert!(snap.reports_failed_items());
        assert!(!snapshot(false, false).reports_failed_items());
    }

    fn snapshot_with_failed(items: &[(&str, &str)]) -> DownloadClientSnapshot {
        let mut snap = snapshot(false, false);
        for (client_id, item_id) in items {
            snap.failed_by_download_id.insert(
                download_client_item_identity(Some(client_id), item_id),
                FailedDownloadSnapshot {
                    reason: "MISSING ARTICLES".to_string(),
                    download_client_item_id: (*item_id).to_string(),
                    client_id: (*client_id).to_string(),
                    client_name: None,
                },
            );
        }
        snap
    }

    /// Every submission `failed_item` answers for carries an item id the
    /// candidate list names, so reading submissions by those ids loses none.
    fn assert_candidates_cover_every_match(
        snap: &DownloadClientSnapshot,
        submissions: &[(Option<&str>, &str, bool)],
    ) {
        let candidates = snap.failed_item_id_candidates();
        for (client_id, item_id, fails) in submissions {
            assert_eq!(
                snap.failed_item(*client_id, item_id).is_some(),
                *fails,
                "{client_id:?} {item_id}"
            );
            if *fails {
                assert!(
                    candidates.iter().any(|candidate| candidate == item_id),
                    "{client_id:?} {item_id} is missing from {candidates:?}"
                );
            }
        }
    }

    #[test]
    fn failed_item_id_candidates_cover_an_item_id_that_holds_a_colon() {
        let snap = snapshot_with_failed(&[("client-1", "group:nzo_7"), ("a:b", "c")]);
        assert_candidates_cover_every_match(
            &snap,
            &[
                (Some("client-1"), "group:nzo_7", true),
                // A submission that names no client is found by its own id
                // when that id is the whole key.
                (None, "client-1:group:nzo_7", true),
                // `a` + `b:c` builds the key `a:b` + `c` built.
                (Some("a"), "b:c", true),
                (Some("a:b"), "c", true),
                (Some("client-2"), "group:nzo_7", false),
                (None, "nzo_7", false),
            ],
        );
        assert_eq!(
            snap.failed_item_id_candidates(),
            vec![
                "a:b:c".to_string(),
                "b:c".to_string(),
                "c".to_string(),
                "client-1:group:nzo_7".to_string(),
                "group:nzo_7".to_string(),
                "nzo_7".to_string(),
            ]
        );
    }

    #[test]
    fn failed_item_id_candidates_cover_a_failed_item_without_a_client_id() {
        // A history item with a blank client id is keyed by its bare item id.
        let snap = snapshot_with_failed(&[("", "bare_job"), ("  ", "padded_job")]);
        assert_candidates_cover_every_match(
            &snap,
            &[
                (None, "bare_job", true),
                (Some(""), "bare_job", true),
                // The bare key answers for a submission under any client.
                (Some("client-1"), "bare_job", true),
                (Some("client-1"), "padded_job", true),
                (None, "other_job", false),
            ],
        );
        assert_eq!(
            snap.failed_item_id_candidates(),
            vec!["bare_job".to_string(), "padded_job".to_string()]
        );
    }

    #[test]
    fn failed_item_id_candidates_are_empty_when_history_could_not_be_read() {
        let mut snap = snapshot_with_failed(&[("client-1", "nzo_1")]);
        snap.history_listing_failed = true;
        assert!(snap.failed_item_id_candidates().is_empty());
    }

    /// **D18 liveness.** Which tracked states make a submission a queued
    /// pseudo-incumbent, stated once so the filter and Sonarr's
    /// `QueueSpecification` cannot drift apart.
    #[test]
    fn queued_liveness_counts_held_imports_and_excludes_failures() {
        use scryer_domain::TrackedDownloadState as State;

        for state in [
            State::Downloading,
            State::ImportPending,
            State::Importing,
            // A held import is a real claim on the scope: an equal or worse
            // release must not be fetched beside it.
            State::ImportBlocked,
        ] {
            assert!(
                submission_is_queued(Some(state), false),
                "{state:?} must count as queued"
            );
        }

        // Sonarr skips `FailedPending` precisely so a replacement can be
        // grabbed while the failure handler runs.
        assert!(!submission_is_queued(Some(State::FailedPending), false));
        for state in [State::Imported, State::ImportedSeeding, State::Failed] {
            assert!(
                !submission_is_queued(Some(state), false),
                "{state:?} is over"
            );
        }

        // No tracked row: the client is the only witness.
        assert!(submission_is_queued(None, true));
        assert!(!submission_is_queued(None, false));
    }

    fn live_claim_submission(item_id: &str) -> DownloadSubmission {
        DownloadSubmission {
            download_id: scryer_domain::download_identity::DownloadId::new(),
            title_id: "title".to_string(),
            facet: "series".to_string(),
            download_client_id: Some("client-1".to_string()),
            download_client_type: "weaver".to_string(),
            download_client_item_id: item_id.to_string(),
            source_hint: None,
            source_provider_id: None,
            source_provider_name: None,
            source_kind: None,
            source_title: Some("Show.S01E01.1080p.WEB-DL-GROUP".to_string()),
            info_hash: None,
            release_size_bytes: None,
            request_signature: None,
            purpose: Default::default(),
            scope: SubmissionScope::Episode {
                episode_id: "ep-1".to_string(),
            },
            release_listing_json: None,
            profile_slot: scryer_domain::ProfileSlot::main(),
        }
    }

    /// A downloaded-but-not-yet-imported item is as much a claim on its scope
    /// as one still downloading. The tracked-state ledger often gains its row
    /// only when the import *finishes*, so for the whole import window the
    /// client snapshot is the only witness — and the client reports the item
    /// as completed, not active. Without the completed leg the scope sits
    /// unprotected for that window and an automatic search grabs a second
    /// copy beside the bytes already on disk.
    #[test]
    fn a_completed_unimported_download_is_a_live_claim() {
        let submission = live_claim_submission("11818");
        let mut snap = snapshot(false, false);

        // Recent listings cannot prove that an unseen item left the client.
        assert!(submission_is_live_claim(&submission, None, &snap));

        // Completed in the client, no tracked row yet: still a claim.
        snap.completed_client_ids
            .insert(download_client_item_identity(Some("client-1"), "11818"));
        assert!(submission_is_live_claim(&submission, None, &snap));

        // A terminal tracked state releases the claim regardless of the
        // client still listing the finished item.
        for state in [
            scryer_domain::TrackedDownloadState::Imported,
            scryer_domain::TrackedDownloadState::Failed,
        ] {
            assert!(!submission_is_live_claim(&submission, Some(state), &snap));
        }
    }

    /// The client-echoed fallback name must shed SABnzbd's `.nzb` suffix, or
    /// the blocklist row it keys can never match a search-time candidate.
    #[test]
    fn client_echoed_fallback_sheds_a_trailing_nzb_suffix() {
        assert_eq!(
            strip_nzb_suffix("Show.S01E01.1080p.WEB-DL.nzb"),
            "Show.S01E01.1080p.WEB-DL"
        );
        assert_eq!(
            strip_nzb_suffix("Show.S01E01.1080p.WEB-DL.NZB"),
            "Show.S01E01.1080p.WEB-DL"
        );
        // Only a suffix is shed, exactly once, and only when present.
        assert_eq!(
            strip_nzb_suffix("Show.S01E01.1080p.WEB-DL"),
            "Show.S01E01.1080p.WEB-DL"
        );
        assert_eq!(strip_nzb_suffix("Show.nzb.S01E01"), "Show.nzb.S01E01");
        assert_eq!(strip_nzb_suffix("Show.nzb.nzb"), "Show.nzb");
        assert_eq!(strip_nzb_suffix(".nzb"), "");
        assert_eq!(strip_nzb_suffix("nzb"), "nzb");
    }

    /// **Unreadable client.** The aggregate router degrades a dead client to
    /// an empty listing rather than an error. Neither an unreadable client
    /// nor an omission from recent history retires a persisted claim; the
    /// lifecycle ledger records authoritative resolution.
    #[test]
    fn a_submission_on_an_unreadable_client_keeps_its_claim() {
        use scryer_domain::TrackedDownloadState as State;

        let submission = live_claim_submission("nzo_1");
        let mut snap = snapshot(false, false);
        assert!(submission_is_live_claim(&submission, None, &snap));

        snap.unreadable_client_ids.insert("client-1".to_string());
        assert!(snap.client_unreadable(Some("client-1")));
        assert!(!snap.client_unreadable(Some("client-2")));
        // A submission that names no client is judged against every client.
        assert!(snap.client_unreadable(None));
        assert!(submission_is_live_claim(&submission, None, &snap));

        let mut other_client = live_claim_submission("nzo_2");
        other_client.download_client_id = Some("client-2".to_string());
        assert!(submission_is_live_claim(&other_client, None, &snap));
        assert!(!submission_is_live_claim(
            &other_client,
            Some(State::Failed),
            &snap
        ));

        // The tracked ledger still settles it: a terminal state releases the
        // claim even while the client stays unreadable.
        for state in [State::Imported, State::Failed, State::Ignored] {
            assert!(!submission_is_live_claim(&submission, Some(state), &snap));
        }
    }

    /// A leg nobody answered is as blind as a hard listing error; a leg some
    /// clients answered stays observable but remembers who did not.
    #[test]
    fn read_reports_fold_into_listing_failure_and_unreadable_clients() {
        fn listing(unreadable: &[&str], polled: usize) -> crate::DownloadClientListing {
            crate::DownloadClientListing {
                items: Vec::new(),
                unreadable_client_ids: unreadable.iter().map(|id| id.to_string()).collect(),
                polled_client_count: polled,
            }
        }

        let mut unreadable = std::collections::HashSet::new();
        let mut failed = false;
        let items = note_unreadable_clients(
            listing(&["sab"], 1),
            "history",
            &mut unreadable,
            &mut failed,
        );
        assert!(items.is_empty());
        assert!(failed, "a leg nobody answered is unobservable");
        assert!(unreadable.contains("sab"));

        let mut unreadable = std::collections::HashSet::new();
        let mut failed = false;
        note_unreadable_clients(listing(&["sab"], 2), "queue", &mut unreadable, &mut failed);
        assert!(!failed, "one answering client keeps the leg observable");
        assert!(unreadable.contains("sab"));

        let mut unreadable = std::collections::HashSet::new();
        let mut failed = false;
        note_unreadable_clients(listing(&[], 0), "queue", &mut unreadable, &mut failed);
        assert!(!failed, "no configured client is nothing to be blind about");
        assert!(unreadable.is_empty());
    }
}
